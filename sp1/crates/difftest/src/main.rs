//! Differential test of the two factors on SP1's test Guests: the enclave's claims against real
//! SP1 proofs of the same requests. The verifying keys the enclave derives must be SP1's setup's,
//! accepted claims must agree node by node, and the enclave and SP1 must refuse the same
//! executions at the case's root, and SP1 must refuse them for the cause that the case expects.
//! No mock proofs.
//!
//! The zk side ([`zk`]) proves each request DAG in a process of its own: with SP1's CUDA prover
//! by default (SP1's `sp1-gpu-server`, which the SDK downloads for its version on first use), or
//! with `--cpu`, which is much slower. Groth16 roots (feature `groth16`) are wrapped after the
//! prover has exited ([`wrap`]); SP1's Groth16 circuit is downloaded for the first one. Use a
//! release build.
//!
//! A Groth16 root goes through the models of the onchain verifiers, `zkvm_tee_sp1_testkit::model`,
//! with the model of SP1's Solidity Groth16 verifier ([`groth16`]) as the zkvm-tee verifier's SP1
//! factor. Its statement and proof are written to `OUT/fixtures/NAME.json`; the Foundry tests of
//! `Sp1ZkvmTeeVerifier` verify a copy of each with SP1's own Solidity verifier.
mod groth16;
mod wrap;
mod zk;

use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_bytes::ByteBuf;
use sp1_sdk::HashableKey as _;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
use zk::{Expected, Light, Mode, Proven, ProvenNode, ProverKind, Zk};
use zkvm_tee_attest::{Ephemeral, Platform as _, Policy, Verifiers};
use zkvm_tee_enclave::{Config, Enclave};
use zkvm_tee_nitro::{
    NitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{ChildRef, ErrorCode};
use zkvm_tee_registry_model::Registry;
use zkvm_tee_sp1::{
    Attested, Execution, Flattened, Node, ProgramVKey, RequestBuilder, Tree, verify_receipt,
};
use zkvm_tee_sp1_core::{Engine, Limits};
use zkvm_tee_sp1_exec::{CoreSetup, InProcess, ReleaseAdapter, load_program};
use zkvm_tee_sp1_testkit::model::{TeeVerifier, VerifyError, ZkvmTeeVerifier};
use zkvm_tee_sp1_testkit::{
    BYPASS, Bypass, COMPOSE, Guests, LEAF, bypass_stdin, compose_stdin, compose_values, guest_dir,
    leaf, leaf_values,
};
use zkvm_tee_types::{ReceiptError, TeeReceipt};

const USAGE: &str = "usage: zkvm-tee-sp1-difftest [OPTIONS] COMMAND
  vkeys                # each Guest's verifying key: the enclave's derivation matches SP1's setup
  zk-compare           # a leaf and a nested composition to Groth16, an aggregation of peers' claims
  zk-bypass [CASE...]  # bypasses and wrong compositions: both factors refuse, SP1 for the cause
                       # each case expects; only the cases named, if any
options:
  --cpu                    SP1's CPU prover instead of its CUDA prover
  --out DIR                jobs, logs and a cache of proofs (default target/sp1-difftest)
  --timeout SECS           deadline of a job that must prove (default 3600)
  --refusal-timeout SECS   deadline of a job that must not prove (default 600; raise it with
                           --cpu)
  --no-groth16             prove zk-compare's roots compressed only, as a build without the
                           `groth16` feature must
ZKVM_TEE_SP1_TEST_GUESTS overrides the Guest record directory. A job's RUST_LOG is `error` unless
set: zk-bypass reads the causes of refusals in the prover's errors.";

type SimEnclave = Enclave<Arc<SimulatedNsm>, Engine<ReleaseAdapter<InProcess>>>;

struct Options {
    command: String,
    /// The `zk-bypass` cases named.
    cases: Vec<String>,
    prover: ProverKind,
    out: PathBuf,
    timeout: Duration,
    refusal_timeout: Duration,
    groth16: bool,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self> {
        let mut options = Self {
            command: String::new(),
            cases: Vec::new(),
            prover: ProverKind::Cuda,
            out: PathBuf::from("target/sp1-difftest"),
            timeout: Duration::from_secs(3600),
            refusal_timeout: Duration::from_secs(600),
            groth16: true,
        };
        let mut args = args.iter();
        let secs = |value: Option<&String>| -> Result<Duration> {
            Ok(Duration::from_secs(
                value.context(USAGE)?.parse().context("seconds")?,
            ))
        };
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--cpu" => options.prover = ProverKind::Cpu,
                "--out" => options.out = args.next().context(USAGE)?.into(),
                "--timeout" => options.timeout = secs(args.next())?,
                "--refusal-timeout" => options.refusal_timeout = secs(args.next())?,
                "--no-groth16" => options.groth16 = false,
                command if options.command.is_empty() && !command.starts_with('-') => {
                    options.command = command.into();
                }
                case if options.command == "zk-bypass" && !case.starts_with('-') => {
                    options.cases.push(case.into());
                }
                other => bail!("unexpected {other}\n{USAGE}"),
            }
        }
        Ok(options)
    }
}

/// What every command shares: the Guests, SP1's own setup and verifier, and the zk side.
struct Run {
    guests: Guests,
    light: Light,
    zk: Zk,
    timeout: Duration,
    refusal_timeout: Duration,
    /// The proof of `zk-compare`'s leaf and nested roots.
    root: Mode,
    /// The `zk-bypass` cases to run; every case if none.
    cases: Vec<String>,
}

impl Run {
    /// Prove a request that the zk factor must accept.
    fn prove(
        &self,
        title: &str,
        flat: &Flattened,
        peers: &[ProvenNode],
        root: Mode,
    ) -> Result<Proven> {
        match self
            .zk
            .prove(&self.light, title, &flat.request, peers, root, self.timeout)?
        {
            Ok(proven) => Ok(proven),
            Err(refusal) => bail!("{title}: the zk factor refuses an honest request: {refusal}"),
        }
    }

    /// Write a Groth16 root's statement and proof for the Foundry tests.
    fn fixture(
        &self,
        title: &str,
        program_vkey: ProgramVKey,
        public_values: &[u8],
        proof: &[u8],
    ) -> Result<PathBuf> {
        let dir = self.zk.out.join("fixtures");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{title}.json"));
        let fixture = serde_json::json!({
            "source": "zkvm-tee-sp1-difftest zk-compare: SP1 6.10.0, Groth16 circuit v6.1.0",
            "programVKey": program_vkey.to_string(),
            "publicValues": format!("0x{}", hex::encode(public_values)),
            "proofBytes": format!("0x{}", hex::encode(proof)),
        });
        std::fs::write(&path, serde_json::to_string_pretty(&fixture)? + "\n")?;
        Ok(path)
    }

    /// The Guests' verifying keys' digest words, as a parent names them, from SP1's setup.
    fn keys(&self) -> Result<Keys> {
        Ok(Keys {
            leaf: self.light.vk(&self.guests.leaf)?.hash_u32(),
            compose: self.light.vk(&self.guests.compose)?.hash_u32(),
        })
    }
}

#[derive(Clone, Copy)]
struct Keys {
    leaf: [u32; 8],
    compose: [u32; 8],
}

/// Simulated enclaves of one measurement, and the registry of their keys.
struct Tee {
    platform: Arc<SimulatedNsm>,
    policy: Policy,
    registry: Registry,
}

impl Tee {
    fn new() -> Result<Self> {
        let platform = Arc::new(SimulatedNsm::new(
            SimulatedNsm::pcrs("zkvm-tee-sp1-difftest"),
            Clock::System,
        ));
        let policy = Policy {
            measurements: [platform.measurement()?.digest()].into(),
            max_age_ms: 24 * 60 * 60 * 1_000,
            accept_kms_sealed_keys: false,
        };
        let registry = Registry::new(
            policy.clone(),
            Verifiers::default().with(NitroVerifier::simulated()),
        )?;
        Ok(Self {
            platform,
            policy,
            registry,
        })
    }

    fn boot(&mut self) -> Result<SimEnclave> {
        let (enclave, document) = Enclave::boot(
            Arc::clone(&self.platform),
            Verifiers::default().with(NitroVerifier::simulated()),
            Engine::new(
                ReleaseAdapter::new(InProcess, CoreSetup::new()?),
                Limits::default(),
            ),
            &mut Ephemeral,
            Config::default(),
        )?;
        self.registry.register(&document, self.platform.now_ms())?;
        Ok(enclave)
    }

    /// The TEE factor: `receipt` is a registered signer's receipt for the claim that the
    /// program of `program_vkey` committed `public_values`.
    fn verify(
        &self,
        enclave: &SimEnclave,
        receipt: &TeeReceipt,
        program_vkey: ProgramVKey,
        public_values: &[u8],
    ) -> Result<()> {
        let signer = self
            .registry
            .signer(&enclave.signer())
            .context("the enclave's key is registered")?;
        Ok(verify_receipt(
            receipt,
            program_vkey,
            public_values,
            signer,
            &self.policy,
            self.platform.now_ms(),
        )?)
    }
}

fn short(bytes: &impl AsRef<[u8]>) -> String {
    hex::encode(&bytes.as_ref()[..6])
}

/// Every node and peer the enclave used must have the claim of the proof for the same
/// node, and the roots must agree.
fn compare(title: &str, flat: &Flattened, tee: &Attested, zk: &Proven) -> Result<()> {
    let root = zk.root();
    ensure!(
        tee.program_vkey == root.program_vkey,
        "{title}: verifying keys differ"
    );
    ensure!(
        tee.public_values == root.public_values(),
        "{title}: public values differ"
    );
    ensure!(
        tee.receipt.claim_digest == root.claim_digest,
        "{title}: claims differ"
    );
    println!(
        "{title}: TEE and zk authenticate the same claim {} ({:.1?} for the zk side)",
        tee.receipt.claim_digest, zk.elapsed
    );
    for ((label, node), proof) in flat.node_labels.iter().zip(&tee.nodes).zip(&zk.nodes) {
        ensure!(
            node.claim_digest == proof.claim_digest,
            "{title}: {label}: claims differ"
        );
        ensure!(
            node.program_vkey == proof.program_vkey,
            "{title}: {label}: verifying keys differ"
        );
        println!(
            "  {label}: vkey {}… claim {}… | TEE executed, {} cycles, {} verified | zk {:?}{} {:.1?}",
            short(&node.program_vkey.0),
            short(&node.claim_digest),
            node.cycles,
            node.verified,
            proof.mode,
            if proof.cached { ", cached" } else { "" },
            proof.elapsed,
        );
    }
    // The enclave admitted each peer's claim only as its claim document binds it.
    let peers = flat.peer_labels.iter().zip(&flat.request.peers);
    for ((label, peer), proof) in peers.zip(&zk.peers) {
        ensure!(
            peer.claim_digest == proof.claim_digest,
            "{title}: {label}: claims differ"
        );
        println!(
            "  {label}: claim {}… | TEE peer claim | zk {:?} proof",
            short(&peer.claim_digest),
            proof.mode
        );
    }
    Ok(())
}

/// The enclave's receipt and the root's Groth16 proof each verify the same statement, and the
/// models of the onchain verifiers accept them: the TEE seal alone, and the TEE seal followed by
/// the Groth16 proof. A compressed root was checked by SP1's verifier when it was proven.
fn both_factors(
    title: &str,
    run: &Run,
    tee: &Tee,
    enclave: &SimEnclave,
    attested: &Attested,
    zk: &Proven,
) -> Result<()> {
    let (program_vkey, public_values) = (attested.program_vkey, &attested.public_values[..]);
    tee.verify(enclave, &attested.receipt, program_vkey, public_values)?;
    let now_ms = tee.platform.now_ms();
    let seal = attested.receipt.seal(&[]);
    let signer = TeeVerifier {
        registry: &tee.registry,
    }
    .verify_proof(program_vkey, public_values, &seal, now_ms)
    .map_err(|error| anyhow!("{title}: the TEE verifier rejects the receipt: {error}"))?;
    ensure!(signer == enclave.signer(), "{title}: another signer");
    if zk.root().mode != Mode::Groth16 {
        println!(
            "{title}: the TEE receipt verifies the statement of the compressed proof (no Groth16)"
        );
        return Ok(());
    }
    let proof = zk.root().proof.bytes();
    groth16::verify(&program_vkey, public_values, &proof)
        .map_err(|error| anyhow!("{title}: the Groth16 verifier rejects the proof: {error}"))?;
    ZkvmTeeVerifier {
        registry: &tee.registry,
        inner: groth16::Groth16,
    }
    .verify_proof(
        program_vkey,
        public_values,
        &attested.receipt.seal(&proof),
        now_ms,
    )
    .map_err(|error| anyhow!("{title}: the zkvm-tee verifier rejects both factors: {error}"))?;
    let fixture = run.fixture(title, program_vkey, public_values, &proof)?;
    println!(
        "{title}: the TEE receipt and the Groth16 proof ({} bytes) verify the same statement, \
         alone and together; {}",
        proof.len(),
        fixture.display()
    );
    Ok(())
}

/// The models of the onchain verifiers refuse seals that mix the two roots' factors: each factor
/// binds its own statement.
fn mixed_seals(
    tee: &Tee,
    (leaf, leaf_zk): (&Attested, &Proven),
    (nested, nested_zk): (&Attested, &Proven),
) -> Result<()> {
    let and = ZkvmTeeVerifier {
        registry: &tee.registry,
        inner: groth16::Groth16,
    };
    let now_ms = tee.platform.now_ms();
    let (vkey, values) = (leaf.program_vkey, &leaf.public_values[..]);
    let (leaf_proof, nested_proof) = (leaf_zk.root().proof.bytes(), nested_zk.root().proof.bytes());
    let cases = [
        // The leaf's receipt with the nested root's proof.
        ("the nested root's proof", leaf.receipt.seal(&nested_proof)),
        // The nested root's receipt with the leaf's proof.
        (
            "the nested root's receipt",
            nested.receipt.seal(&leaf_proof),
        ),
        ("the proof alone", leaf_proof.clone()),
    ];
    let results = cases
        .each_ref()
        .map(|(_, seal)| and.verify_proof(vkey, values, seal, now_ms));
    for ((label, _), result) in cases.iter().zip(&results) {
        match result {
            Ok(signer) => println!(
                "  the leaf's statement with {label}: accepted, 0x{}",
                hex::encode(signer)
            ),
            Err(error) => println!("  the leaf's statement with {label}: refused, {error}"),
        }
    }
    ensure!(
        matches!(
            &results,
            [
                Err(VerifyError::Inner(_)),
                Err(VerifyError::InactiveSigner(_)),
                Err(VerifyError::Seal(ReceiptError::Selector)),
            ]
        ),
        "the zkvm-tee verifier accepts or misjudges a mixed seal"
    );
    let trailing = TeeVerifier {
        registry: &tee.registry,
    }
    .verify_proof(vkey, values, &leaf.receipt.seal(&leaf_proof), now_ms);
    ensure!(
        trailing == Err(VerifyError::TrailingSeal),
        "the TEE verifier takes a seal with a proof: {trailing:?}"
    );
    Ok(())
}

/// A compose node over `children`, which verifies the claims `verified`.
fn compose_node(
    builder: &mut RequestBuilder,
    guests: &Guests,
    label: &str,
    verified: &[([u32; 8], Vec<u8>)],
    children: Vec<ChildRef>,
) -> ChildRef {
    let program = builder.program(&guests.compose);
    builder.node(
        label,
        Node {
            program,
            stdin: compose_stdin(verified)
                .into_iter()
                .map(ByteBuf::from)
                .collect(),
            children,
            max_cycles: None,
            max_data_bytes: None,
        },
    )
}

/// `outer ⊢ [inner ⊢ [A, B, A], C]`: the children in order, one node named twice, and a
/// composition of compositions.
fn nested(guests: &Guests, keys: Keys) -> Flattened {
    let mut builder = RequestBuilder::default();
    let a = builder.execution(&leaf(guests, "A", b"child A"));
    let b = builder.execution(&leaf(guests, "B", b"child B"));
    let inner = [
        (keys.leaf, leaf_values(b"child A")),
        (keys.leaf, leaf_values(b"child B")),
        (keys.leaf, leaf_values(b"child A")),
    ];
    let inner_node = compose_node(&mut builder, guests, "inner", &inner, vec![a, b, a]);
    let c = builder.execution(&leaf(guests, "C", b"child C"));
    let outer = [
        (keys.compose, compose_values(&inner)),
        (keys.leaf, leaf_values(b"child C")),
    ];
    compose_node(&mut builder, guests, "outer", &outer, vec![inner_node, c]);
    builder.finish()
}

/// A compose node that verifies the leaves of `verified`, over executed leaves of `children`.
fn composition(
    guests: &Guests,
    keys: Keys,
    label: &str,
    verified: &[&[u8]],
    children: &[&[u8]],
) -> Flattened {
    let mut builder = RequestBuilder::default();
    let children = children
        .iter()
        .map(|message| builder.execution(&leaf(guests, &String::from_utf8_lossy(message), message)))
        .collect();
    let verified: Vec<([u32; 8], Vec<u8>)> = verified
        .iter()
        .map(|message| (keys.leaf, leaf_values(message)))
        .collect();
    compose_node(&mut builder, guests, label, &verified, children);
    builder.finish()
}

fn vkeys(run: &Run) -> Result<()> {
    let setup = CoreSetup::new()?;
    let limits = Limits::default();
    for (name, elf) in [
        (LEAF, &run.guests.leaf),
        (BYPASS, &run.guests.bypass),
        (COMPOSE, &run.guests.compose),
    ] {
        let started = Instant::now();
        let program = load_program(elf, limits.max_image_bytes, &setup)?;
        let derived = started.elapsed();
        let started = Instant::now();
        let vk = run.light.vk(elf)?;
        let reference = started.elapsed();
        ensure!(
            program.vk_words() == vk.hash_u32(),
            "{name}: the verifying key's digest words differ"
        );
        ensure!(
            program.vkey().to_string() == vk.bytes32(),
            "{name}: programVKey {} differs from SP1's {}",
            program.vkey(),
            vk.bytes32()
        );
        println!(
            "{name}: programVKey {} (the enclave's derivation {derived:.1?}, SP1's setup {reference:.1?})",
            program.vkey()
        );
    }
    Ok(())
}

fn zk_compare(run: &Run) -> Result<()> {
    let mut tee = Tee::new()?;
    let (a, b) = (tee.boot()?, tee.boot()?);
    let keys = run.keys()?;
    println!(
        "SP1 Groth16 verifier selector 0x{}",
        hex::encode(groth16::selector())
    );

    // (a) A leaf, to Groth16.
    let flat = leaf(&run.guests, "leaf", b"hello").flatten();
    let leaf_tee = a.attest(&flat.request)?;
    let leaf_zk = run.prove("compare-leaf", &flat, &[], run.root)?;
    compare("leaf", &flat, &leaf_tee, &leaf_zk)?;
    both_factors("leaf", run, &tee, &a, &leaf_tee, &leaf_zk)?;

    // (b) A nested composition with a child named twice, to Groth16.
    let flat = nested(&run.guests, keys);
    let nested_tee = a.attest(&flat.request)?;
    let nested_zk = run.prove("compare-nested", &flat, &[], run.root)?;
    compare("nested", &flat, &nested_tee, &nested_zk)?;
    both_factors("nested", run, &tee, &a, &nested_tee, &nested_zk)?;

    // Each factor binds its own statement: neither verifies the other root's.
    ensure!(
        tee.verify(
            &a,
            &nested_tee.receipt,
            leaf_tee.program_vkey,
            &leaf_tee.public_values
        )
        .is_err(),
        "the nested receipt verifies the leaf's statement"
    );
    if run.root == Mode::Groth16 {
        mixed_seals(&tee, (&leaf_tee, &leaf_zk), (&nested_tee, &nested_zk))?;
    }
    println!("each root's receipt and proof fail to verify against the other root's statement");

    // (c) B aggregates A's claim documents; the zk side backs them with the items' proofs.
    let mut peers = Vec::new();
    let mut proofs = Vec::new();
    let mut verified = Vec::new();
    for (label, message) in [("item X", b"item X"), ("item Y", b"item Y")] {
        let mut flat = leaf(&run.guests, label, message).flatten();
        flat.request.claim_document = true;
        let attested = a.attest(&flat.request)?;
        let (claim, statement) = attested
            .peer_claim()
            .context("the enclave returned no claim document")?;
        peers.push(Tree::Peer {
            label: label.into(),
            claim,
            statement,
        });
        let title = format!("compare-{}", label.replace(' ', "-"));
        let proven = run.prove(&title, &flat, &[], Mode::Compressed)?;
        compare(label, &flat, &attested, &proven)?;
        proofs.push(proven.root().clone());
        verified.push((keys.leaf, leaf_values(message)));
    }
    let flat = Execution::new(
        "batch",
        Arc::clone(&run.guests.compose),
        compose_stdin(&verified),
    )
    .children(peers)
    .flatten();
    let batch_tee = b.attest(&flat.request)?;
    ensure!(
        batch_tee.public_values == compose_values(&verified),
        "batch public values"
    );
    let batch_zk = run.prove("compare-aggregation", &flat, &proofs, Mode::Compressed)?;
    compare("aggregation", &flat, &batch_tee, &batch_zk)
}

/// A `zk-bypass` case: its label, its request, and why SP1 refuses its root, unless it is honest.
type Case = (&'static str, Flattened, Option<Expected>);

/// The `zk-bypass` cases that `run` names, or all.
fn bypass_cases(run: &Run) -> Result<Vec<Case>> {
    let keys = run.keys()?;
    let bypass = |mode| {
        Execution::new(
            "bypass",
            Arc::clone(&run.guests.bypass),
            bypass_stdin(mode, b"pay:mallory"),
        )
        .flatten()
    };
    let public_values = Some(Expected::Verifier("Invalid public values"));
    // A deferred-proofs digest that the root did not commit, or that is not the chain of the
    // proofs given in its place, fails the recursion program's checks of the root's shards.
    let assertion = Some(Expected::Assertion);
    let mut cases = vec![
        ("honest", bypass(Bypass::Honest), None),
        (
            "panic",
            bypass(Bypass::Panic),
            Some(Expected::Verifier("Unexpected exit code: 1")),
        ),
        ("raw-write", bypass(Bypass::RawWrite), public_values),
        (
            "unconstrained",
            bypass(Bypass::Unconstrained),
            public_values,
        ),
        // No proof of a shard satisfies the constraints of a word committed with two values.
        (
            "recommit",
            bypass(Bypass::Recommit),
            Some(Expected::Constraints),
        ),
        ("no-deferred", bypass(Bypass::NoDeferred), assertion),
    ];
    let (a, b, c): (&[u8], &[u8], &[u8]) = (b"child A", b"child B", b"child C");
    for (label, verified, children, refusal) in [
        ("in-order", vec![a, b], vec![a, b], None),
        ("reversed", vec![a, b], vec![b, a], assertion),
        ("missing", vec![a, b], vec![a], assertion),
        ("other", vec![a, b], vec![a, c], assertion),
        ("extra", vec![a, b], vec![a, b, b], assertion),
        ("none", vec![a, b], vec![], assertion),
        ("twice-backed-once", vec![a, a], vec![a], assertion),
    ] {
        let flat = composition(&run.guests, keys, label, &verified, &children);
        cases.push((label, flat, refusal));
    }
    for name in &run.cases {
        ensure!(
            cases.iter().any(|(label, ..)| label == name),
            "zk-bypass has no case {name}"
        );
    }
    cases.retain(|(label, ..)| run.cases.is_empty() || run.cases.iter().any(|name| name == label));
    Ok(cases)
}

/// Executions that a proof cannot show, beside the same Guests' honest executions: the enclave
/// must refuse them as claims, and SP1 must refuse them at the case's root for the cause the
/// case expects. A refusal for another cause, such as a failure of the prover's server, fails the
/// test once every case has run.
fn zk_bypass(run: &Run) -> Result<()> {
    let mut tee = Tee::new()?;
    let enclave = tee.boot()?;
    let (mut agreed, mut refused, mut otherwise) = (0, 0, Vec::new());
    for (label, flat, expected) in &bypass_cases(run)? {
        let title = format!("bypass-{label}");
        let deadline = if expected.is_some() {
            run.refusal_timeout
        } else {
            run.timeout
        };
        let tee_result = enclave.attest(&flat.request);
        let zk = run.zk.prove(
            &run.light,
            &title,
            &flat.request,
            &[],
            Mode::Compressed,
            deadline,
        )?;
        let root = flat.request.nodes.len() - 1;
        match (tee_result, zk, expected) {
            (Ok(attested), Ok(proven), None) => {
                compare(label, flat, &attested, &proven)?;
                agreed += 1;
            }
            (Err(error), Err(refusal), Some(expected))
                if error.code == ErrorCode::Claim
                    && error.node == u32::try_from(root).ok()
                    && refusal.node() == root =>
            {
                println!("{label}: both factors refuse");
                println!("    TEE: {error}");
                println!("    zk: {refusal}");
                let log = run.zk.log(&title);
                let text = String::from_utf8_lossy(&std::fs::read(&log)?).into_owned();
                if let Some(cause) = expected.cause(&refusal, &text) {
                    println!("    cause: {cause}");
                    refused += 1;
                } else {
                    println!("    not as expected: {expected}; see {}", log.display());
                    otherwise.push(*label);
                }
            }
            (tee, zk, _) => bail!(
                "{label}: the factors disagree: TEE {:?}, zk {:?}",
                tee.map(|attested| attested.receipt.claim_digest),
                zk.map(|proven| proven.root().claim_digest)
                    .map_err(|refusal| refusal.to_string())
            ),
        }
    }
    println!(
        "{agreed} honest cases agree; of the cases both factors refuse, SP1 refuses {refused} for \
         the cause expected and {} otherwise",
        otherwise.len()
    );
    ensure!(
        otherwise.is_empty(),
        "SP1 refuses {} otherwise than expected",
        otherwise.join(", ")
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("prove-job") {
        return zk::run_job(Path::new(args.get(1).context("prove-job FILE")?));
    }
    let options = Options::parse(&args)?;
    ensure!(
        !options.groth16 || cfg!(feature = "groth16") || options.command != "zk-compare",
        "Groth16 roots need the `groth16` feature; or pass --no-groth16"
    );
    println!("test Guests from {}", guest_dir().display());
    let run = Run {
        guests: Guests::load(),
        light: Light::new()?,
        zk: Zk {
            prover: options.prover,
            out: options.out,
        },
        timeout: options.timeout,
        refusal_timeout: options.refusal_timeout,
        root: if options.groth16 {
            Mode::Groth16
        } else {
            Mode::Compressed
        },
        cases: options.cases,
    };
    match options.command.as_str() {
        "vkeys" => vkeys(&run),
        "zk-compare" => zk_compare(&run),
        "zk-bypass" => zk_bypass(&run),
        _ => bail!("{USAGE}"),
    }
}
