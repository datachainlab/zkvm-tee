//! Boundary cases with independent journal oracles and explicit failure stages.
//! `make test` runs the executor corpus; `zk-edge` additionally generates real proofs.
use crate::{
    diagnostics,
    zk::{self, Stage, StageError},
};
use anyhow::{Context, Result, bail, ensure};
use risc0_zkvm::{
    Assumption, Assumptions, MaybePruned, Output, ReceiptClaim, SuccinctReceiptVerifierParameters,
    sha::{Digest, Digestible},
};
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};
use zkvm_tee_risc0::{Execution, Tree, journal_digest};
use zkvm_tee_risc0_core::{
    BackendError, Bounds, CheckError, Engine, ExecError, Limits, NodeInput, Program, Resolved,
};
use zkvm_tee_risc0_exec::{Backend, InProcess, Observation, ReleaseAdapter, from_risc0, to_risc0};
use zkvm_tee_risc0_testkit::{Artifact, guest_dir};
use zkvm_tee_types::keccak256;

#[derive(Clone, Copy, Debug)]
enum Refusal {
    /// The executor fails, and its error says this.
    Execution(&'static str),
    Output,
    NoJournal,
    Exit,
    Unresolved,
}

#[derive(Clone, Copy)]
enum Proof {
    Accept,
    Reject(Stage, &'static str),
    /// Stock proving fails; explicit composition with independently verified children succeeds.
    ResolveChildren(usize),
}

struct Case {
    execution: Execution,
    journal: Vec<u8>,
    declared: Vec<Assumption>,
    refusal: Option<Refusal>,
    proof: Proof,
    output_matches: bool,
    segment_po2: u32,
    min_segments: u64,
    /// One keccak assumption: false = single batch root, true = union root.
    keccak_union: Option<bool>,
    keccak_batches: Option<Vec<usize>>,
}

impl Case {
    fn new(guest: &Artifact, name: &str, stdin: Vec<u8>, journal: Vec<u8>) -> Self {
        Self {
            execution: Execution::new(name, guest.program.clone(), stdin),
            journal,
            declared: Vec::new(),
            refusal: None,
            proof: Proof::Accept,
            output_matches: true,
            segment_po2: 20,
            min_segments: 1,
            keccak_union: None,
            keccak_batches: None,
        }
    }
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// A host arithmetic oracle, deliberately separate from Guest inline assembly.
#[allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn arithmetic(a: u32, b: u32) -> [u32; 15] {
    let (signed_a, signed_b) = (i64::from(a as i32), i64::from(b as i32));
    let quotient = if b == 0 { -1 } else { signed_a / signed_b };
    let remainder = if b == 0 {
        signed_a
    } else {
        signed_a % signed_b
    };
    [
        a.wrapping_add(b),
        a.wrapping_sub(b),
        a.wrapping_mul(b),
        ((signed_a * signed_b) >> 32) as u32,
        ((signed_a * i64::from(b)) >> 32) as u32,
        ((u64::from(a) * u64::from(b)) >> 32) as u32,
        quotient as u32,
        a.checked_div(b).unwrap_or(u32::MAX),
        remainder as u32,
        a.checked_rem(b).unwrap_or(a),
        a.wrapping_shl(b),
        a.wrapping_shr(b),
        (a as i32).wrapping_shr(b) as u32,
        u32::from(signed_a < signed_b),
        u32::from(a < b),
    ]
}

fn manual(guest: &Artifact, name: &str, variant: u8, journal: &[u8]) -> Case {
    Case::new(
        guest,
        name,
        [&[2, variant][..], journal].concat(),
        journal.to_vec(),
    )
}

/// The Poseidon2 digest of the field elements `0..16`, a test vector of RISC Zero.
const POSEIDON2_OF_SIXTEEN_ELEMENTS: [u32; 8] = [
    1_749_308_481,
    879_447_913,
    499_502_012,
    1_842_374_203,
    1_869_354_733,
    71_489_094,
    19_273_002,
    690_566_044,
];

fn machine_cases(guest: &Artifact) -> Vec<Case> {
    let mut cases = Vec::new();
    let operands = [0, 1, u32::MAX, 0x8000_0000, 0x7fff_ffff, 31, 32, 33];
    let mut stdin = vec![0];
    let mut journal = Vec::new();
    for a in operands {
        for b in operands {
            stdin.extend(words(&[a, b]));
            journal.extend(words(&arithmetic(a, b)));
        }
    }
    cases.push(Case::new(guest, "rv32im-edges", stdin, journal));
    cases.push(Case::new(
        guest,
        "memory-page-edges",
        vec![1],
        words(&[
            0xffff_ff80,
            0x80,
            0xffff_80ff,
            0x80ff,
            0xffff_80ff,
            0x80ff,
            0x80ff_7f01,
            0x7f01_80ff,
            0xffff_ff80,
            0x80,
            0xff80_7f01,
            0x7f01_8001,
        ]),
    ));
    // The same instruction stream and journal at two split boundaries.
    let iterations = 9_000_u32;
    let expected = (0..iterations).fold(0_u32, |value, _| {
        value.wrapping_mul(1_664_525).wrapping_add(1_013_904_223)
    });
    for po2 in [14, 16] {
        let mut case = Case::new(
            guest,
            &format!("segments-{po2}"),
            [&[5][..], &iterations.to_be_bytes()].concat(),
            words(&[expected]),
        );
        case.segment_po2 = po2;
        case.min_segments = if po2 == 14 { 2 } else { 1 };
        cases.push(case);
    }
    cases.push(manual(guest, "manual-empty-journal", 0, b""));
    for variant in 0..=3 {
        let mut case = manual(
            guest,
            &format!("manual-halt-{variant}"),
            variant,
            b"manual-journal",
        );
        match variant {
            1 => {
                case.refusal = Some(Refusal::Output);
                case.proof = Proof::Reject(Stage::Proving, "claim digest does not match");
                case.output_matches = false;
            }
            2 => {
                case.refusal = Some(Refusal::NoJournal);
                case.proof = Proof::Reject(Stage::Verify, "claim digest");
                case.output_matches = false;
            }
            3 => {
                case.refusal = Some(Refusal::Exit);
                case.proof = Proof::Reject(Stage::Verify, "claim digest");
            }
            _ => {}
        }
        cases.push(case);
    }
    // The library's modular subtraction makes one bigint2 call. The circuit proves the call only
    // if its values satisfy the blob's verify program, which `rhs > lhs + modulus` does not.
    // RISC Zero v3.1.0's executor completes that call with a wrong difference; the pinned fork's
    // executor refuses it, as proving does.
    let modsub = |name: &str, [lhs, rhs, modulus]: [u32; 3], difference: Option<u32>| {
        let wide = |value: u32| words(&[value, 0, 0, 0, 0, 0, 0, 0]);
        let stdin = [&[6][..], &wide(lhs), &wide(rhs), &wide(modulus)].concat();
        Case::new(guest, name, stdin, difference.map(wide).unwrap_or_default())
    };
    cases.push(modsub("bigint2-modsub", [4, 7, 5], Some(2)));
    let mut case = modsub("bigint2-modsub-unprovable", [0, 5, 3], None);
    case.refusal = Some(Refusal::Execution("bad carry"));
    case.proof = Proof::Reject(Stage::Execution, "bad carry");
    cases.push(case);
    // The Poseidon2 ecall on the field elements 0..16, with its addresses in bytes, as the
    // circuit reads them. RISC Zero v3.1.0's executor reads them in words, so that no proof of
    // a call exists there; the pinned fork's executor reads bytes. It refuses a count of zero,
    // which the circuit takes for no call at all, and what the circuit does not prove: a
    // reserved bit in the count register and an address that is not word aligned.
    cases.push(Case::new(
        guest,
        "poseidon2",
        vec![7, 0],
        words(&POSEIDON2_OF_SIXTEEN_ELEMENTS),
    ));
    for (variant, name, message) in [
        (1, "poseidon2-zero-count", "count is zero"),
        (2, "poseidon2-reserved-bit", "reserved bits set"),
        (3, "poseidon2-unaligned", "is an unaligned address"),
    ] {
        let mut case = Case::new(guest, name, vec![7, variant], Vec::new());
        case.refusal = Some(Refusal::Execution(message));
        case.proof = Proof::Reject(Stage::Execution, message);
        cases.push(case);
    }
    cases
}

fn corpus() -> Result<Vec<Case>> {
    let guest = &Artifact::load(&guest_dir(), "zkvm-tee-risc0-test-edge")?;
    let mut cases = machine_cases(guest);
    // Default keccak po2=17: floor(2^17 / 200) = 655 permutations per batch.
    // One Keccak256 hash takes floor(bytes/136)+1 permutations, including padding.
    for (len, union) in [(89_079_u32, false), (89_080, true), (178_160, true)] {
        let input: Vec<u8> = (0..len).map(|i| u8::try_from(i % 251).unwrap()).collect();
        let mut case = Case::new(
            guest,
            &format!("keccak-{len}"),
            [&[4][..], &len.to_be_bytes()].concat(),
            keccak256(&[&input]).to_vec(),
        );
        case.keccak_union = Some(union);
        case.keccak_batches = Some(match len {
            89_079 => vec![655],
            89_080 => vec![655, 1],
            178_160 => vec![655, 655, 1],
            _ => unreachable!(),
        });
        cases.push(case);
    }

    let child_a = manual(guest, "child-a", 0, b"child-a");
    let child_b = manual(guest, "child-b", 0, b"child-b");
    let image_id = to_risc0(guest.image_id);
    let claim_a = ReceiptClaim::ok(image_id, child_a.journal).digest();
    let claim_b = ReceiptClaim::ok(image_id, child_b.journal).digest();
    for api in [0, 1] {
        for (name, claims, root, with_children) in [
            (
                "ordered-duplicates",
                vec![claim_a, claim_b, claim_a],
                Digest::ZERO,
                true,
            ),
            ("reordered", vec![claim_b, claim_a], Digest::ZERO, true),
            (
                "missing",
                vec![Digest::new([0x5555; 8])],
                Digest::ZERO,
                false,
            ),
            ("wrong-root", vec![claim_a], Digest::new([0x7777; 8]), true),
        ] {
            let count = u32::try_from(claims.len())?;
            let mut stdin = [&[3, api][..], &count.to_be_bytes()].concat();
            for claim in &claims {
                stdin.extend_from_slice(claim.as_bytes());
                stdin.extend_from_slice(root.as_bytes());
            }
            let mut case = Case::new(
                guest,
                &format!("assumption{api}-{name}"),
                stdin,
                b"assumptions".to_vec(),
            );
            case.declared = claims
                .iter()
                .rev()
                .map(|claim| Assumption {
                    claim: *claim,
                    control_root: root,
                })
                .collect();
            if with_children {
                case.execution.children = vec![
                    Tree::Execute(child_a.execution.clone()),
                    Tree::Execute(child_b.execution.clone()),
                ];
            }
            if name == "missing" || name == "wrong-root" {
                if api == 0 {
                    case.refusal = Some(Refusal::Execution("no receipt found"));
                    case.proof = Proof::Reject(Stage::Execution, "no receipt found");
                } else {
                    case.refusal = Some(Refusal::Unresolved);
                    case.proof = Proof::Reject(
                        Stage::Proving,
                        "no receipt available for unresolved assumption",
                    );
                }
            } else if api == 1 {
                case.proof = Proof::ResolveChildren(claims.len());
            }
            cases.push(case);
        }
    }
    Ok(cases)
}

fn output_digest(observation: &Observation) -> Option<Digest> {
    observation.journal.as_ref().map(|journal| {
        Output {
            journal: MaybePruned::Pruned(to_risc0(journal_digest(journal))),
            assumptions: Assumptions(
                observation
                    .recorded
                    .iter()
                    .map(|entry| entry.declared.clone().into())
                    .collect(),
            )
            .into(),
        }
        .digest()
    })
}

/// [`InProcess`], keeping every observation, in the order the engine executes the nodes: the
/// children first, the root last.
struct Recording(Arc<Mutex<Vec<Observation>>>);

impl Backend for Recording {
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        resolved: &BTreeSet<zkvm_tee_types::Digest>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError> {
        let observation = InProcess.execute(program, input, resolved, bounds)?;
        self.0.lock().unwrap().push(observation.clone());
        Ok(observation)
    }
}

/// The root's observation against the case's independent expectations.
fn observe(case: &Case, observation: &Observation) -> Result<()> {
    let commitment_matches = observation.committed_output.is_some()
        && observation.committed_output == output_digest(observation);
    if !matches!(case.refusal, Some(Refusal::NoJournal)) {
        ensure!(
            observation.journal.as_ref() == Some(&case.journal),
            "observed journal differs from oracle"
        );
    }
    ensure!(
        commitment_matches == case.output_matches,
        "Guest commitment comparison differs"
    );
    if let Some(union) = case.keccak_union {
        ensure!(
            observation.recorded.len() == 1,
            "one committed keccak root required"
        );
        let root = observation.recorded[0].declared.control_root;
        ensure!(root != Digest::ZERO, "keccak must not use root zero");
        ensure!(
            (root == SuccinctReceiptVerifierParameters::default().control_root) == union,
            "unexpected single-batch/union control root"
        );
    } else {
        let actual: Vec<_> = observation
            .recorded
            .iter()
            .map(|entry| entry.declared.clone())
            .collect();
        ensure!(
            actual == case.declared,
            "declared assumption order or multiplicity differs"
        );
    }
    Ok(())
}

fn execute(case: &Case) -> Result<Option<Resolved>> {
    if case.segment_po2 != 20 || case.keccak_batches.is_some() {
        diagnostics::inspect(
            &case.execution,
            case.segment_po2,
            usize::try_from(case.min_segments)?,
            case.keccak_batches.as_deref(),
        )?;
    }
    let executed = Arc::new(Mutex::new(Vec::new()));
    let engine = Engine::new(
        ReleaseAdapter(Recording(Arc::clone(&executed))),
        Limits {
            segment_po2: case.segment_po2,
            ..Limits::default()
        },
    );
    let flat = case.execution.flatten();
    let actual = engine.resolve(&engine.validate(&flat.request)?, &[]);
    // No final Guest commitment exists for an executor failure.
    if !matches!(case.refusal, Some(Refusal::Execution(_))) {
        let executed = executed.lock().unwrap();
        ensure!(
            executed.len() == flat.request.nodes.len(),
            "the root did not execute: {actual:?}"
        );
        observe(case, executed.last().context("root")?)
            .context("commitment and declaration checks")?;
    }
    match (case.refusal, actual) {
        (None, Ok(resolved)) => {
            ensure!(
                resolved.journal == case.journal,
                "journal differs from independent host oracle"
            );
            ensure!(
                resolved.claim_digest
                    == from_risc0(
                        ReceiptClaim::ok(to_risc0(resolved.image_id), case.journal.clone())
                            .digest()
                    ),
                "canonical claim differs"
            );
            let root = resolved.nodes.last().context("root")?;
            ensure!(
                root.stats.segments >= case.min_segments,
                "required segment split did not happen"
            );
            ensure!(
                root.assumptions_closed == case.declared.len(),
                "wrong number of closed assumptions"
            );
            Ok(Some(resolved))
        }
        (Some(expected), Err(error))
            if error.node() == Some(flat.request.nodes.len() - 1)
                && refusal_matches(expected, &error) =>
        {
            Ok(None)
        }
        (expected, actual) => bail!("expected TEE refusal {expected:?}, got {actual:?}"),
    }
}

fn refusal_matches(expected: Refusal, actual: &ExecError) -> bool {
    match (expected, actual) {
        (Refusal::Execution(message), ExecError::Execution { error, .. }) => {
            error.0.contains(message)
        }
        (
            Refusal::Output,
            ExecError::Check {
                error: CheckError::Output { .. },
                ..
            },
        )
        | (
            Refusal::NoJournal,
            ExecError::Check {
                error: CheckError::NoJournal,
                ..
            },
        )
        | (
            Refusal::Exit,
            ExecError::Check {
                error: CheckError::Exit(_),
                ..
            },
        )
        | (
            Refusal::Unresolved,
            ExecError::Check {
                error: CheckError::Unresolved(_),
                ..
            },
        ) => true,
        _ => false,
    }
}

pub(crate) fn proof_failure(
    error: &anyhow::Error,
    stage: Stage,
    label: &str,
    message: &str,
) -> Result<()> {
    let classified = error
        .downcast_ref::<StageError>()
        .context("unclassified proof failure")?;
    ensure!(
        classified.stage == stage,
        "expected {stage:?}, got {error:#}"
    );
    ensure!(
        classified.label == label,
        "failure belongs to another node: {error:#}"
    );
    ensure!(
        format!("{error:#}").contains(message),
        "expected {message:?}, got {error:#}"
    );
    Ok(())
}

fn compare(case: &Case, tee: &Resolved, proof: &zk::Proven) -> Result<()> {
    ensure!(
        from_risc0(proof.image_id) == tee.image_id,
        "image IDs differ"
    );
    ensure!(
        proof.receipt.journal.bytes == case.journal,
        "proof journal differs from oracle"
    );
    ensure!(
        from_risc0(proof.receipt.claim()?.digest()) == tee.claim_digest,
        "root claims differ"
    );
    ensure!(proof.nodes.len() == tee.nodes.len(), "node counts differ");
    for (proven, checked) in proof.nodes.iter().zip(&tee.nodes) {
        ensure!(
            from_risc0(proven.claim_digest) == checked.claim_digest
                && from_risc0(proven.image_id) == checked.image_id,
            "child or parent claim differs: {}",
            proven.label
        );
        ensure!(
            u64::try_from(proven.segments)? == checked.stats.segments,
            "segment counts differ"
        );
    }
    Ok(())
}

fn check_split(
    previous: &mut Option<(zkvm_tee_types::Digest, u64)>,
    case: &Case,
    tee: Option<&Resolved>,
) -> Result<()> {
    if case.segment_po2 == 20 {
        return Ok(());
    }
    let tee = tee.context("split case must succeed")?;
    let count = tee.nodes.last().context("root")?.stats.segments;
    if let Some((claim, earlier_count)) = previous {
        ensure!(*claim == tee.claim_digest, "segment size changed the claim");
        ensure!(
            *earlier_count > count,
            "larger segment size did not reduce splits"
        );
    }
    *previous = Some((tee.claim_digest, count));
    Ok(())
}

pub fn run() -> Result<()> {
    let cases = corpus()?;
    let mut split = None;
    for case in &cases {
        let label = &case.execution.label;
        println!("{label}: checking execution and independent journal oracle");
        let tee = execute(case).with_context(|| label.clone())?;
        check_split(&mut split, case, tee.as_ref())?;
        let stock = zk::prove_with(&case.execution, false, case.segment_po2, false);
        match case.proof {
            Proof::Accept => {
                let proof = stock.with_context(|| label.clone())?;
                compare(case, tee.as_ref().context("TEE acceptance")?, &proof)?;
                ensure!(
                    proof.resolved_assumptions == 0,
                    "stock path changed assumptions"
                );
                println!(
                    "{label}: matching claim {} ({} segments)",
                    tee.as_ref().unwrap().claim_digest,
                    proof.nodes.last().unwrap().segments
                );
            }
            Proof::Reject(stage, message) => {
                let error = stock.err().context("proof unexpectedly accepted")?;
                proof_failure(&error, stage, label, message).with_context(|| label.clone())?;
                ensure!(tee.is_none(), "TEE unexpectedly accepted");
                println!("{label}: expected TEE refusal and proof {stage:?} refusal");
            }
            Proof::ResolveChildren(expected) => {
                let error = stock
                    .err()
                    .context("stock prover unexpectedly resolved verify_assumption2")?;
                proof_failure(
                    &error,
                    Stage::Proving,
                    label,
                    "no receipt available for unresolved assumption",
                )?;
                let explicit = zk::prove_with(&case.execution, false, case.segment_po2, true)?;
                ensure!(
                    explicit.resolved_assumptions == expected,
                    "wrong number of explicit child resolutions"
                );
                compare(case, tee.as_ref().context("TEE acceptance")?, &explicit)?;
                println!(
                    "{label}: stock API refusal; {expected} verified child resolutions yield matching claim {}",
                    tee.as_ref().unwrap().claim_digest
                );
            }
        }
    }
    println!("zk-edge: {} cases passed", cases.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_oracle_covers_division_overflow_zero_and_shift_masking() {
        let overflow = arithmetic(0x8000_0000, u32::MAX);
        assert_eq!((overflow[6], overflow[8]), (0x8000_0000, 0));
        let zero = arithmetic(0x8000_0000, 0);
        assert_eq!(
            &zero[6..10],
            &[u32::MAX, u32::MAX, 0x8000_0000, 0x8000_0000]
        );
        assert_eq!(&arithmetic(0x8000_0001, 32)[10..13], &[0x8000_0001; 3]);
        assert_eq!(&arithmetic(u32::MAX, 2)[3..6], &[u32::MAX, u32::MAX, 1]);
    }

    #[test]
    fn arbitrary_prover_errors_are_not_expected_rejections() {
        assert!(
            proof_failure(
                &anyhow::anyhow!("CUDA unavailable"),
                Stage::Proving,
                "root",
                "verify segment"
            )
            .is_err()
        );
    }

    #[test]
    #[ignore = "requires the edge Guest build record"]
    fn edge_corpus_has_expected_commitments_and_execution_outcomes() {
        let mut split = None;
        for case in corpus().unwrap() {
            let tee = execute(&case)
                .unwrap_or_else(|error| panic!("{}: {error:#}", case.execution.label));
            check_split(&mut split, &case, tee.as_ref()).unwrap();
        }
    }
}
