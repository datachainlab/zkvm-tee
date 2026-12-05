//! Differential test of the two factors on the zkvm-tee test Guests. Accepted claims must agree
//! node by node. Negative cases distinguish execution checks, proof generation, and canonical
//! receipt verification; `zk-edge` also exercises explicit proof-side assumption resolution.
//! No dev mode.
//!
//! Use a release build. `zk-compare` compresses one root to Groth16, which needs Docker, or a
//! GPU with the `cuda` feature. Its statement and seal are written to
//! `target/risc0-difftest/fixtures/nested.json`; the Foundry tests of `Risc0ZkvmTeeVerifier`
//! verify a copy of it with RISC Zero's Solidity verifier.
mod diagnostics;
mod edge;
mod zk;

use anyhow::{Context, Result, bail, ensure};
use risc0_zkvm::{
    Assumption, ExecutorEnv, ExecutorImpl, Groth16Receipt, Groth16ReceiptVerifierParameters,
    InnerReceipt, MaybePruned, NullSegmentRef, ReceiptClaim, VerifierContext, sha::Digestible,
};
use std::{path::PathBuf, sync::Arc, time::Instant};
use zk::{Proven, Stage};
use zkvm_tee_attest::{Ephemeral, Platform, Policy, Verifiers};
use zkvm_tee_enclave::{Config, Enclave};
use zkvm_tee_nitro::{
    NitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::ErrorCode;
use zkvm_tee_registry_model::Registry;
use zkvm_tee_risc0::{Attested, Flattened, Tree, journal_digest};
use zkvm_tee_risc0_core::{Engine, Limits};
use zkvm_tee_risc0_exec::{InProcess, ReleaseAdapter, from_risc0, to_risc0};
use zkvm_tee_risc0_testkit::model::{InnerVerifier, VerifyError, ZkvmTeeVerifier};
use zkvm_tee_risc0_testkit::{
    Bypass, Guests, Probe, Tail, bypass, compose, compose_journal, guest_dir, items, nested, probe,
};
use zkvm_tee_types::{Digest, Evidence};

const USAGE: &str = "usage:
  zkvm-tee-risc0-difftest zk-compare   # nested tree and peer aggregation; root to Groth16 (Docker)
  zkvm-tee-risc0-difftest zk-bypass    # Guests that build their output outside env, or alias the keccak root
  zkvm-tee-risc0-difftest zk-edge      # ISA, memory, segments, manual output, keccak batches, assumptions
ZKVM_TEE_RISC0_TEST_GUESTS overrides the Guest record directory.";

type SimEnclave = Enclave<Arc<SimulatedNsm>, Engine<ReleaseAdapter<InProcess>>>;

/// Rust counterpart of `RiscZeroGroth16Verifier`: `seal = selector4 || groth16Seal`, with
/// `selector = bytes4(verifierParametersDigest)`.
#[derive(Clone, Debug, Default)]
struct Groth16Risc0Verifier {
    parameters: Groth16ReceiptVerifierParameters,
}

impl Groth16Risc0Verifier {
    fn selector(&self) -> [u8; 4] {
        self.parameters.digest().as_bytes()[..4]
            .try_into()
            .expect("4 bytes")
    }

    fn seal(&self, receipt: &Groth16Receipt<ReceiptClaim>) -> Vec<u8> {
        [&self.selector()[..], &receipt.seal].concat()
    }
}

impl InnerVerifier for Groth16Risc0Verifier {
    fn verify_integrity(&self, seal: &[u8], claim_digest: &Digest) -> Result<(), String> {
        let proof = seal
            .strip_prefix(&self.selector()[..])
            .ok_or("wrong Groth16 verifier selector")?;
        let context =
            VerifierContext::default().with_groth16_verifier_parameters(self.parameters.clone());
        Groth16Receipt::<ReceiptClaim>::new(
            proof.to_vec(),
            MaybePruned::Pruned(to_risc0(*claim_digest)),
            self.parameters.digest(),
        )
        .verify_integrity_with_context(&context)
        .map_err(|error| error.to_string())
    }
}

fn short(digest: &impl AsRef<[u8]>) -> String {
    hex::encode(&digest.as_ref()[..6])
}

fn boot(platform: &Arc<SimulatedNsm>) -> Result<(SimEnclave, Evidence)> {
    Ok(Enclave::boot(
        Arc::clone(platform),
        Verifiers::default().with(NitroVerifier::simulated()),
        Engine::new(ReleaseAdapter(InProcess), Limits::default()),
        &mut Ephemeral,
        Config::default(),
    )?)
}

/// Every node and peer the TEE used must have the claim the prover produced for the same
/// label, and the roots must agree.
fn compare(title: &str, flat: &Flattened, tee: &Attested, zk: &Proven) -> Result<()> {
    ensure!(
        tee.image_id == from_risc0(zk.image_id),
        "{title}: image IDs differ"
    );
    ensure!(
        tee.journal == zk.receipt.journal.bytes,
        "{title}: journals differ"
    );
    ensure!(
        tee.receipt.claim_digest == from_risc0(zk.receipt.claim()?.digest()),
        "{title}: claims differ"
    );
    println!(
        "{title}: TEE and zk authenticate the same claim {}",
        tee.receipt.claim_digest
    );
    let zk_node = |label: &str| {
        zk.nodes
            .iter()
            .find(|proof| proof.label == label)
            .with_context(|| format!("{title}: no zk node {label}"))
    };
    let tee_nodes = flat
        .node_labels
        .iter()
        .zip(&tee.nodes)
        .map(|(label, node)| (label, "executed", node.claim_digest));
    // The enclave admitted each peer's claim only as its claim document binds it.
    let tee_peers = flat
        .peer_labels
        .iter()
        .zip(&flat.request.peers)
        .map(|(label, peer)| (label, "peer claim", peer.claim_digest));
    for (label, kind, claim) in tee_nodes.chain(tee_peers) {
        let proof = zk_node(label)?;
        ensure!(
            from_risc0(proof.claim_digest) == claim,
            "{title}: {label} claims differ"
        );
        println!(
            "  {label}: image {}… claim {}… | TEE {kind} | zk {} {} segment(s) {} cycles {:.1?}",
            short(&proof.image_id),
            short(&claim),
            proof.kind,
            proof.segments,
            proof.total_cycles,
            proof.elapsed,
        );
    }
    Ok(())
}

fn zk_compare(guests: &Guests) -> Result<()> {
    let platform = Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-difftest"),
        Clock::System,
    ));
    let ((a, a_document), (b, b_document)) = (boot(&platform)?, boot(&platform)?);
    let mut registry = Registry::new(
        Policy {
            measurements: [platform.measurement()?.digest()].into(),
            max_age_ms: 24 * 60 * 60 * 1_000,
            accept_kms_sealed_keys: false,
        },
        Verifiers::default().with(NitroVerifier::simulated()),
    )?;
    for document in [&a_document, &b_document] {
        registry.register(document, platform.now_ms())?;
    }
    let groth16 = Groth16Risc0Verifier::default();
    println!(
        "RISC Zero Groth16 verifier selector 0x{}",
        hex::encode(groth16.selector())
    );
    let verifier = ZkvmTeeVerifier {
        registry: &registry,
        inner: groth16.clone(),
    };

    // (a) TEE resolves children by execution; zk by succinct child receipts, root to Groth16.
    let (request, _) = nested(guests);
    let flat = request.flatten();
    let tee = a.attest(&flat.request)?;
    let zk = zk::prove(&request, true)?;
    compare("nested", &flat, &tee, &zk)?;
    let InnerReceipt::Groth16(proof) = &zk.receipt.inner else {
        bail!("root receipt is not Groth16");
    };
    let journal = journal_digest(&tee.journal);
    let seal = tee.receipt.seal(&groth16.seal(proof));
    let signer = verifier.verify(&seal, guests.compose.image_id, journal, platform.now_ms())?;
    println!(
        "verify(seal, image, sha256(journal)) accepted: TEE 0x{} AND Groth16 ({}-byte seal)",
        hex::encode(signer),
        seal.len()
    );
    let path = fixture(
        "nested",
        guests.compose.image_id,
        &tee.journal,
        &groth16.seal(proof),
    )?;
    println!("Groth16 root written to {}", path.display());

    // (b) B aggregates A's claim documents; zk aggregates separately proven items.
    let items = items(guests);
    let mut requirements = Vec::new();
    let mut peers = Vec::new();
    for item in &items {
        let mut request = item.flatten().request;
        request.claim_document = true;
        let attested = a.attest(&request)?;
        let claim = attested
            .peer_claim()
            .context("the enclave returned no claim document")?;
        requirements.push((guests.compose.image_id, attested.journal));
        peers.push(Tree::Peer {
            label: item.label.clone(),
            claim,
        });
    }
    let batch = compose(guests, "batch", &requirements, Tail::None, peers);
    let flat = batch.flatten();
    let tee_batch = b.attest(&flat.request)?;
    ensure!(
        tee_batch.journal == compose_journal(&requirements),
        "batch journal"
    );
    let zk_batch = compose(
        guests,
        "batch",
        &requirements,
        Tail::None,
        items.into_iter().map(Tree::Execute).collect(),
    );
    compare(
        "aggregation",
        &flat,
        &tee_batch,
        &zk::prove(&zk_batch, false)?,
    )?;

    // Neither factor alone suffices: B's signature with the nested Groth16 proof.
    let mixed = tee_batch.receipt.seal(&groth16.seal(proof));
    let now = platform.now_ms();
    let batch_journal = journal_digest(&tee_batch.journal);
    match verifier.verify(&mixed, guests.compose.image_id, batch_journal, now) {
        Err(VerifyError::Inner(error)) => {
            println!("TEE-only (Groth16 for another claim) rejected: {error}");
        }
        other => bail!("TEE-only seal was not rejected: {other:?}"),
    }
    match verifier.verify(&mixed, guests.compose.image_id, journal, now) {
        Err(VerifyError::InactiveSigner(_)) => {
            println!("Groth16-only (TEE signature for another claim) rejected");
        }
        other => bail!("Groth16-only seal was not rejected: {other:?}"),
    }
    Ok(())
}

/// Write a Groth16 root's statement and seal for the Foundry tests.
fn fixture(name: &str, image_id: Digest, journal: &[u8], seal: &[u8]) -> Result<PathBuf> {
    let dir = PathBuf::from("target/risc0-difftest/fixtures");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{name}.json"));
    let json = format!(
        "{{\n  \"source\": \"zkvm-tee-risc0-difftest zk-compare: RISC Zero 3.1.0, RiscZeroGroth16Verifier \
         3.1.0\",\n  \"imageId\": \"0x{}\",\n  \"journal\": \"0x{}\",\n  \"seal\": \"0x{}\"\n}}\n",
        hex::encode(image_id.as_bytes()),
        hex::encode(journal),
        hex::encode(seal),
    );
    std::fs::write(&path, json)?;
    Ok(path)
}

/// A Guest whose output bypasses `env`: the enclave and the prover must accept and refuse
/// the same executions.
fn zk_bypass(guests: &Guests) -> Result<()> {
    let platform = Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-difftest"),
        Clock::System,
    ));
    let (enclave, _) = boot(&platform)?;
    let journal = b"pay:mallory".to_vec();
    // Each case is honest, or names the stage and the message of its proof's failure: a prover
    // that cannot start, or fails for another reason, is no refusal.
    let claim_differs = Some((Stage::Proving, "claim digest does not match"));
    let modes = [
        ("commit", Bypass::Commit(journal.clone()), None),
        (
            "unhashed-journal",
            Bypass::UnhashedJournal(journal.clone()),
            claim_differs,
        ),
        (
            "unlisted-assumption",
            Bypass::UnlistedAssumption(Digest::from([0x5a; 32]), journal),
            claim_differs,
        ),
    ];
    let mut cases: Vec<_> = modes
        .iter()
        .map(|(label, mode, refusal)| (*label, bypass(guests, label, mode), *refusal))
        .collect();
    // A Guest that also declares its own keccak root under control root 0.
    let data = b"alias".to_vec();
    let root = keccak_root(guests, &data)?;
    cases.push((
        "keccak",
        probe(guests, "keccak", &Probe::Keccak(data.clone())),
        None,
    ));
    cases.push((
        "keccak-alias",
        probe(
            guests,
            "keccak-alias",
            &Probe::Alias {
                claim: from_risc0(root.claim),
                control_root: from_risc0(root.control_root),
                data,
            },
        ),
        Some((
            Stage::Proving,
            "receipt was produced for a version of the verifier",
        )),
    ));
    for (label, execution, refusal) in &cases {
        let flat = execution.flatten();
        let started = Instant::now();
        let zk = zk::prove(execution, false);
        let elapsed = started.elapsed();
        match (enclave.attest(&flat.request), zk, *refusal) {
            (Ok(tee), Ok(zk), None) => compare(label, &flat, &tee, &zk)?,
            (Err(tee), Err(zk), Some((stage, message))) if tee.code == ErrorCode::Claim => {
                edge::proof_failure(&zk, stage, label, message)
                    .with_context(|| format!("{label}: the proof fails in another way"))?;
                println!("{label}: both factors refuse");
                println!("    TEE: {tee}");
                println!("    zk ({elapsed:.1?}): {zk:#}");
            }
            (tee, zk, _) => bail!(
                "{label}: TEE {:?} and zk {:?} disagree",
                tee.map(|tee| tee.receipt.claim_digest),
                zk.map(|zk| zk.image_id)
            ),
        }
    }
    Ok(())
}

/// The keccak root of one batch of `data`, as the executor records it.
fn keccak_root(guests: &Guests, data: &[u8]) -> Result<Assumption> {
    let execution = probe(guests, "keccak", &Probe::Keccak(data.to_vec()));
    let env = ExecutorEnv::builder()
        .write_slice(&execution.stdin)
        .build()?;
    let session = ExecutorImpl::from_elf(env, &execution.program)?
        .run_with_callback(|_| Ok(Box::new(NullSegmentRef)))?;
    ensure!(session.assumptions.len() == 1, "one keccak batch");
    Ok(session.assumptions[0].0.clone())
}

fn main() -> Result<()> {
    let command = std::env::args().nth(1).unwrap_or_default();
    let directory = || println!("test Guests from {}", guest_dir().display());
    // Each command loads the Guests that it runs: `zk-edge` needs the edge Guest alone.
    let guests = || {
        directory();
        Guests::load()
    };
    match command.as_str() {
        "zk-compare" => zk_compare(&guests()),
        "zk-bypass" => zk_bypass(&guests()),
        "zk-edge" => {
            directory();
            edge::run()
        }
        _ => bail!("{USAGE}"),
    }
}
