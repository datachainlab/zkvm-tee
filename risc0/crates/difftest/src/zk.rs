//! The RISC Zero factor for the same composition tree: real proofs, no TEE.
//!
//! Each child is proven to a succinct receipt first and supplied to its parent as a receipt
//! assumption, which the prover's `resolve` program removes. Programs and inputs are exactly
//! those the enclave executes; only the resolver differs.
use anyhow::{Context, Result, bail, ensure};
use risc0_zkvm::{
    Assumption, AssumptionReceipt, ExecutorEnv, ExecutorImpl, InnerReceipt, ProverOpts, Receipt,
    VerifierContext, get_prover_server,
    sha::{Digest, Digestible},
};
use std::{
    collections::BTreeMap,
    fmt,
    time::{Duration, Instant},
};
use zkvm_tee_risc0::{Execution, Tree};
use zkvm_tee_risc0_core::Limits;
use zkvm_tee_risc0_exec::{load_program, to_risc0};

/// The stage at which a case fails: execution, child resolution, proving, or verification, which
/// refuses a proven receipt whose claim is not `ok`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Execution,
    Resolution,
    Proving,
    Verify,
}

/// Retains the original error so negative cases cannot mistake an unrelated failure for the
/// expected rejection. The label also distinguishes a child failure from the parent case.
#[derive(Debug)]
pub struct StageError {
    pub stage: Stage,
    pub label: String,
    source: anyhow::Error,
}

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {:?}: {}", self.label, self.stage, self.source)
    }
}

impl std::error::Error for StageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

fn at_stage<T>(result: Result<T>, stage: Stage, label: &str) -> Result<T> {
    result.map_err(|source| {
        StageError {
            stage,
            label: label.to_owned(),
            source,
        }
        .into()
    })
}

#[derive(Clone, Debug)]
pub struct ProofReport {
    pub label: String,
    pub image_id: Digest,
    pub claim_digest: Digest,
    pub kind: &'static str,
    pub segments: usize,
    pub total_cycles: u64,
    pub elapsed: Duration,
    /// Explicit proof-side replacements of `verify_assumption2` entries at this node.
    pub resolved_assumptions: usize,
}

#[derive(Debug)]
pub struct Proven {
    pub image_id: Digest,
    pub receipt: Receipt,
    /// Children before parents, like the request DAG.
    pub nodes: Vec<ProofReport>,
    /// Total explicit proof-side replacements over the tree (zero for stock proving).
    pub resolved_assumptions: usize,
}

/// Prove `execution`, compressing the root to Groth16 when `groth16` is set.
/// # Errors
/// Peers' claims (no zk counterpart), proving errors, or a receipt that does not verify
/// unconditionally for the program's image ID.
pub fn prove(execution: &Execution, groth16: bool) -> Result<Proven> {
    prove_with(execution, groth16, Limits::default().segment_po2, false)
}

/// The same proving path with a chosen segment limit. The optional resolver is test-only:
/// it supplies already verified child proofs to exactly matching root-zero unresolved entries,
/// without changing declarations, Guest output, or any segment. Run with it disabled first to
/// distinguish stock API acceptance from the validity of the public claim.
pub fn prove_with(
    execution: &Execution,
    groth16: bool,
    segment_po2: u32,
    resolve_recorded_children: bool,
) -> Result<Proven> {
    let mut nodes = Vec::new();
    let receipt = prove_node(
        execution,
        groth16,
        segment_po2,
        resolve_recorded_children,
        &mut nodes,
    )?;
    Ok(Proven {
        image_id: nodes.last().context("root")?.image_id,
        receipt,
        resolved_assumptions: nodes.iter().map(|node| node.resolved_assumptions).sum(),
        nodes,
    })
}

fn prove_node(
    execution: &Execution,
    groth16: bool,
    segment_po2: u32,
    resolve_recorded_children: bool,
    nodes: &mut Vec<ProofReport>,
) -> Result<Receipt> {
    let mut receipts = Vec::new();
    for child in &execution.children {
        let Tree::Execute(child) = child else {
            bail!(
                "{}: a peer TEE receipt cannot resolve a zk assumption",
                execution.label
            );
        };
        let receipt = prove_node(child, false, segment_po2, resolve_recorded_children, nodes)?;
        let image_id = nodes.last().context("child proof report")?.image_id;
        receipts.push((image_id, receipt));
    }
    let limits = Limits::default();
    // The same `ProgramBinary` the enclave executes, user ELFs wrapped the same way.
    let program = at_stage(
        load_program(&execution.program, limits.max_image_bytes).map_err(Into::into),
        Stage::Execution,
        &execution.label,
    )?;
    let mut builder = ExecutorEnv::builder();
    builder
        .stdin(execution.stdin.as_slice())
        .args(&execution.args)
        .segment_limit_po2(segment_po2)
        .session_limit(Some(limits.max_user_cycles_per_node));
    for (name, value) in &execution.env {
        builder.env_var(name, value);
    }
    for (_, receipt) in &receipts {
        builder.add_assumption(receipt.clone());
    }
    let env = at_stage(builder.build(), Stage::Execution, &execution.label)?;
    let options = if groth16 {
        ProverOpts::groth16()
    } else {
        ProverOpts::succinct()
    }
    .with_dev_mode(false);

    let started = Instant::now();
    // LocalProver does exactly these two steps internally. Keeping their boundary visible
    // prevents a negative test from passing merely because proof generation could not start.
    let mut session = at_stage(
        ExecutorImpl::from_elf(env, &program.binary).and_then(|mut executor| executor.run()),
        Stage::Execution,
        &execution.label,
    )?;
    let resolved_assumptions = if resolve_recorded_children {
        at_stage(
            resolve_children(&mut session.assumptions, &receipts),
            Stage::Resolution,
            &execution.label,
        )?
    } else {
        0
    };
    let context = VerifierContext::default().with_dev_mode(false);
    let info = at_stage(
        get_prover_server(&options).and_then(|prover| prover.prove_session(&context, &session)),
        Stage::Proving,
        &execution.label,
    )?;
    let elapsed = started.elapsed();
    // Unconditional: `verify` rejects receipts with unresolved assumptions.
    at_stage(
        info.receipt
            .verify(to_risc0(program.image_id))
            .map_err(Into::into),
        Stage::Verify,
        &execution.label,
    )?;
    let kind = match &info.receipt.inner {
        InnerReceipt::Succinct(_) => "succinct",
        InnerReceipt::Groth16(_) => "groth16",
        _ => "other",
    };
    ensure!(
        kind == if groth16 { "groth16" } else { "succinct" },
        "{}: unexpected receipt kind",
        execution.label
    );
    nodes.push(ProofReport {
        label: execution.label.clone(),
        image_id: to_risc0(program.image_id),
        claim_digest: info.receipt.claim()?.digest(),
        kind,
        segments: info.stats.segments,
        total_cycles: info.stats.total_cycles,
        elapsed,
        resolved_assumptions,
    });
    Ok(info.receipt)
}

fn resolvable_claim(declared: &Assumption, receipt: &AssumptionReceipt) -> Option<Digest> {
    match receipt {
        AssumptionReceipt::Unresolved(matched)
            if declared == matched && declared.control_root == Digest::ZERO =>
        {
            Some(declared.claim)
        }
        _ => None,
    }
}

/// Test-only proof plumbing for `verify_assumption2`. All children are verified against their
/// actual program image before any entry is changed. Unknown claims, aliases, nonzero roots
/// and already-proven entries are left alone for the prover to judge.
fn resolve_children(
    assumptions: &mut [(Assumption, AssumptionReceipt)],
    children: &[(Digest, Receipt)],
) -> Result<usize> {
    let mut verified = BTreeMap::new();
    for (image, receipt) in children {
        receipt
            .verify(*image)
            .context("verify child before resolution")?;
        verified.insert(receipt.claim()?.digest(), receipt);
    }
    let mut replaced = 0;
    for (declared, receipt) in assumptions {
        if let Some(child) =
            resolvable_claim(declared, receipt).and_then(|claim| verified.get(&claim))
        {
            *receipt = (*child).clone().into();
            replaced += 1;
        }
    }
    Ok(replaced)
}

#[cfg(test)]
mod tests {
    use super::*;
    use risc0_zkvm::{Assumption, AssumptionReceipt, FakeReceipt, ReceiptClaim};

    #[test]
    fn child_resolution_requires_an_exact_zero_root_declaration() {
        let declared = Assumption {
            claim: Digest::from([1; 32]),
            control_root: Digest::ZERO,
        };
        let exact = AssumptionReceipt::Unresolved(declared.clone());
        assert_eq!(resolvable_claim(&declared, &exact), Some(declared.claim));
        let other_root = Assumption {
            control_root: Digest::from([2; 32]),
            ..declared.clone()
        };
        let alias = AssumptionReceipt::Unresolved(other_root.clone());
        assert_eq!(resolvable_claim(&declared, &alias), None);
        assert_eq!(resolvable_claim(&other_root, &alias), None);
        let other_claim = AssumptionReceipt::Unresolved(Assumption {
            claim: Digest::from([3; 32]),
            ..declared.clone()
        });
        assert_eq!(resolvable_claim(&declared, &other_claim), None);
    }

    #[test]
    fn child_resolution_refuses_unverified_receipts_before_replacing_entries() {
        let image = Digest::from([1; 32]);
        let journal = b"child".to_vec();
        let claim = ReceiptClaim::ok(image, journal.clone());
        let declared = Assumption {
            claim: claim.digest(),
            control_root: Digest::ZERO,
        };
        let mut assumptions = vec![(
            declared.clone(),
            AssumptionReceipt::Unresolved(declared.clone()),
        )];
        let fake = Receipt::new(FakeReceipt::new(claim).into(), journal);
        assert!(resolve_children(&mut assumptions, &[(image, fake)]).is_err());
        assert_eq!(
            resolvable_claim(&assumptions[0].0, &assumptions[0].1),
            Some(declared.claim)
        );
    }

    #[test]
    fn stage_errors_preserve_the_failure_stage_and_source() {
        let error = at_stage::<()>(
            Err(anyhow::anyhow!("specific cause")),
            Stage::Proving,
            "parent",
        )
        .unwrap_err();
        let stage = error.downcast_ref::<StageError>().unwrap();
        assert_eq!(stage.stage, Stage::Proving);
        assert_eq!(stage.label, "parent");
        assert_eq!(error.root_cause().to_string(), "specific cause");
    }
}
