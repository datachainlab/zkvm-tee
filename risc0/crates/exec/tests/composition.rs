//! Compositions on the enclave runtime with RISC Zero's engine and a simulated platform, verified
//! through the models of the verifier contracts (`zkvm_tee_risc0_testkit::model`). Requires the
//! test Guest build records (see `zkvm-tee-risc0-testkit`):
//! `cargo test --manifest-path risc0/Cargo.toml -p zkvm-tee-risc0-exec --features execute -- --include-ignored`.
use risc0_zkvm::{ReceiptClaim, compute_image_id, sha::Digestible};
use std::sync::Arc;
use zkvm_tee_attest::{AdmissionError, Ephemeral, EvidenceError, Platform, Policy, Verifiers};
use zkvm_tee_enclave::{Config, Enclave};
use zkvm_tee_nitro::{
    NitroVerifier, SimulatedNitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{ErrorCode, ErrorReport};
use zkvm_tee_registry_model::{RegisterError, Registry};
use zkvm_tee_risc0::{
    Attested, Execution, Tree, journal_digest, ok_claim_digest, verify_claim_document,
};
use zkvm_tee_risc0_core::{Engine, Limits};
use zkvm_tee_risc0_exec::{InProcess, ReleaseAdapter, from_risc0, to_risc0};
use zkvm_tee_risc0_testkit::model::{MockRisc0Verifier, TeeVerifier, VerifyError, ZkvmTeeVerifier};
use zkvm_tee_risc0_testkit::{Guests, Tail, compose, compose_journal, leaf, leaf_target, nested};
use zkvm_tee_types::{Address, Digest, Evidence, NO_PEERS};

const NOW_MS: u64 = 1_800_000_000_000;
/// How long the registry accepts evidence: the signer's and its peers'.
const SIGNER_TTL_MS: u64 = 24 * 60 * 60 * 1_000;
const MINUTE_MS: u64 = 60 * 1_000;
/// Stands in for the RISC Zero Groth16 seal; no proof is generated here.
const INNER: MockRisc0Verifier = MockRisc0Verifier { selector: [0; 4] };

type Sim = Arc<SimulatedNsm>;
type TestEnclave = Enclave<Sim, Engine<ReleaseAdapter<InProcess>>>;

fn simulated(build: &str) -> Sim {
    Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs(build),
        Clock::manual(NOW_MS),
    ))
}

fn boot(platform: &Sim) -> (TestEnclave, Evidence) {
    Enclave::boot(
        Arc::clone(platform),
        Verifiers::default().with(SimulatedNitroVerifier),
        Engine::new(ReleaseAdapter(InProcess), Limits::default()),
        &mut Ephemeral,
        Config::default(),
    )
    .expect("boot")
}

/// RISC Zero's own `ReceiptClaim::ok(image_id, journal).digest()`.
fn risc0_ok_claim(image_id: Digest, journal: Vec<u8>) -> Digest {
    from_risc0(ReceiptClaim::ok(to_risc0(image_id), journal).digest())
}

fn attest(enclave: &TestEnclave, execution: &Execution) -> Result<Attested, ErrorReport> {
    enclave.attest(&execution.flatten().request)
}

/// Attest and take the root's claim document too, as for a parent in another enclave.
fn attest_for_peer(enclave: &TestEnclave, execution: &Execution) -> Attested {
    let mut request = execution.flatten().request;
    request.claim_document = true;
    enclave.attest(&request).expect("attested")
}

fn policy(platform: &Sim) -> Policy {
    Policy {
        measurements: [platform.measurement().unwrap().digest()].into(),
        max_age_ms: SIGNER_TTL_MS,
    }
}

fn registered(platform: &Sim, documents: &[&Evidence]) -> Registry {
    let mut registry = Registry::new(
        policy(platform),
        Verifiers::default().with(SimulatedNitroVerifier),
    )
    .unwrap();
    for document in documents {
        registry.register(document, platform.now_ms()).unwrap();
    }
    registry
}

/// The two-factor seal (TEE receipt with the mock RISC Zero seal), verified exactly as
/// `verify(seal, image, sha256(journal))` is called onchain.
fn submit(
    registry: &Registry,
    attested: &Attested,
    image: Digest,
    now_ms: u64,
) -> Result<Address, VerifyError> {
    let journal = journal_digest(&attested.journal);
    let seal = attested
        .receipt
        .seal(&INNER.seal(&ok_claim_digest(image, journal)));
    ZkvmTeeVerifier {
        registry,
        inner: INNER,
    }
    .verify(&seal, image, journal, now_ms)
}

fn peer(label: &str, attested: &Attested) -> Tree {
    Tree::Peer {
        label: label.into(),
        claim: attested.peer_claim().expect("a claim document"),
    }
}

fn refused(result: Result<Attested, ErrorReport>, code: ErrorCode) -> ErrorReport {
    match result {
        Err(report) if report.code == code => report,
        other => panic!("expected a {code:?} error, got {other:?}"),
    }
}

#[test]
#[ignore = "requires the test Guest build records"]
fn image_id_is_derived_from_the_executed_program() {
    let guests = Guests::load();
    let platform = simulated("a");
    let (enclave, _) = boot(&platform);
    let attested = attest(&enclave, &leaf(&guests, "leaf", 1, b"m")).unwrap();
    assert_eq!(attested.image_id, guests.leaf.image_id);
    assert_eq!(
        attested.image_id,
        from_risc0(compute_image_id(&guests.leaf.program).unwrap())
    );
    assert_eq!(attested.journal, leaf_target(&[1; 32], b"m"));
    // The leaf used the keccak accelerator: the executor closed its root assumption.
    let node = &attested.nodes[0];
    assert_eq!((node.assumptions_recorded, node.assumptions_closed), (1, 0));
    assert_eq!(attested.receipt.signer(), Ok(enclave.signer()));
}

#[test]
#[ignore = "requires the test Guest build records"]
fn nested_composition_signs_the_risc0_claim() {
    let guests = Guests::load();
    let platform = simulated("a");
    let (enclave, document) = boot(&platform);
    let registry = registered(&platform, &[&document]);
    let (request, journal) = nested(&guests);
    let attested = attest(&enclave, &request).unwrap();
    assert_eq!(attested.journal, journal);
    assert_eq!(
        attested.receipt.claim_digest,
        risc0_ok_claim(guests.compose.image_id, journal)
    );
    assert_eq!(attested.nodes.len(), 4);
    assert_eq!(
        submit(
            &registry,
            &attested,
            guests.compose.image_id,
            platform.now_ms()
        ),
        Ok(enclave.signer())
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn peer_claims_aggregate_without_reexecution() {
    let guests = Guests::load();
    let platform = simulated("a");
    let ((a, a_document), (b, b_document)) = (boot(&platform), boot(&platform));
    let registry = registered(&platform, &[&a_document, &b_document]);
    let mut items = Vec::new();
    let mut peers = Vec::new();
    for secret in [3, 4] {
        let requirement = vec![(guests.leaf.image_id, leaf_target(&[secret; 32], b"item"))];
        let item = attest_for_peer(
            &a,
            &compose(
                &guests,
                "item",
                &requirement,
                Tail::None,
                vec![Tree::Execute(leaf(&guests, "leaf", secret, b"item"))],
            ),
        );
        items.push((guests.compose.image_id, item.journal.clone()));
        peers.push(peer("item", &item));
    }
    let batch = attest(&b, &compose(&guests, "batch", &items, Tail::None, peers)).unwrap();
    assert_eq!(batch.journal, compose_journal(&items));
    // B executed only the batch; both items came as A's claim documents, which rely on no peer.
    assert_eq!(batch.nodes.len(), 1);
    assert_eq!(batch.nodes[0].assumptions_closed, 2);
    assert_eq!(batch.receipt.peers.oldest_evidence_ms, NOW_MS);
    assert_eq!(batch.claim_document, None);
    assert_eq!(
        submit(
            &registry,
            &batch,
            guests.compose.image_id,
            platform.now_ms()
        ),
        Ok(b.signer())
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_root_claim_document_checks_offchain_without_a_key() {
    let guests = Guests::load();
    let platform = simulated("a");
    let (enclave, _) = boot(&platform);
    let attested = attest_for_peer(&enclave, &leaf(&guests, "leaf", 1, b"a"));
    let document = attested.claim_document.as_ref().unwrap();
    let verifiers = Verifiers::default().with(SimulatedNitroVerifier);
    let policy = policy(&platform);
    let check = |journal: &[u8]| {
        verify_claim_document(
            document,
            attested.image_id,
            journal,
            attested.receipt.peers,
            &verifiers,
            &policy,
            platform.now_ms(),
        )
    };
    assert_eq!(
        check(&attested.journal).unwrap().claim_digest,
        attested.receipt.claim_digest
    );
    let mut other = attested.journal.clone();
    other[0] ^= 1;
    assert!(check(&other).is_err());
    // Without the request's option, no document is taken.
    let plain = attest(&enclave, &leaf(&guests, "leaf", 1, b"a")).unwrap();
    assert_eq!(plain.claim_document, None);
    assert_eq!(plain.peer_claim(), None);
}

#[test]
#[ignore = "requires the test Guest build records"]
fn an_execution_error_is_not_signed() {
    let guests = Guests::load();
    let platform = simulated("a");
    let (enclave, _) = boot(&platform);
    // The parent fails after one successful child, preserving the nonzero node in its report.
    let request = compose(
        &guests,
        "root",
        &[
            (guests.leaf.image_id, leaf_target(&[1; 32], b"a")),
            (guests.leaf.image_id, leaf_target(&[2; 32], b"b")),
        ],
        Tail::None,
        vec![Tree::Execute(leaf(&guests, "leaf", 1, b"a"))],
    );
    let report = refused(attest(&enclave, &request), ErrorCode::Execution);
    assert_eq!(report.node, Some(1));
    assert!(
        report
            .message
            .contains("no receipt found to resolve assumption"),
        "{report}"
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_claim_error_is_not_signed() {
    let guests = Guests::load();
    let platform = simulated("a");
    let (enclave, _) = boot(&platform);
    let report = refused(
        attest(
            &enclave,
            &compose(&guests, "root", &[], Tail::Exit(3), Vec::new()),
        ),
        ErrorCode::Claim,
    );
    assert_eq!(report.node, Some(0));
    assert!(report.message.contains("Halted(3)"), "{report}");
}

#[test]
#[ignore = "requires the test Guest build records"]
fn receipts_carry_the_oldest_peer_document_to_their_verifier() {
    let guests = Guests::load();
    let platform = simulated("a");
    // Claim documents taken when each claim is attested: A's at NOW_MS, B's ten minutes later.
    let (a, a_document) = boot(&platform);
    let journal = leaf_target(&[1; 32], b"a");
    let item = attest_for_peer(&a, &leaf(&guests, "leaf", 1, b"a"));
    assert_eq!(item.receipt.peers.oldest_evidence_ms, NO_PEERS);
    platform.advance(10 * MINUTE_MS);
    let (b, b_document) = boot(&platform);
    let items = [(guests.leaf.image_id, journal)];
    let batch = attest_for_peer(
        &b,
        &compose(
            &guests,
            "batch",
            &items,
            Tail::None,
            vec![peer("leaf", &item)],
        ),
    );
    assert_eq!(batch.receipt.peers.oldest_evidence_ms, NOW_MS);
    platform.advance(10 * MINUTE_MS);
    let (c, c_document) = boot(&platform);
    let registry = registered(&platform, &[&a_document, &b_document, &c_document]);
    // C relies on B's document (NOW_MS + 10 minutes) and, through it, on A's.
    let batches = [(guests.compose.image_id, batch.journal.clone())];
    let top = attest(
        &c,
        &compose(
            &guests,
            "top",
            &batches,
            Tail::None,
            vec![peer("batch", &batch)],
        ),
    )
    .unwrap();
    assert_eq!(top.receipt.peers.oldest_evidence_ms, NOW_MS);

    // C's own evidence admits it until NOW_MS + 20 minutes + SIGNER_TTL_MS, but A's document,
    // which the claim relies on, only until NOW_MS + SIGNER_TTL_MS.
    let image = guests.compose.image_id;
    let expiry = NOW_MS + SIGNER_TTL_MS;
    assert_eq!(submit(&registry, &top, image, expiry - 1), Ok(c.signer()));
    assert_eq!(
        submit(&registry, &top, image, expiry),
        Err(VerifyError::InactiveSigner(c.signer()))
    );
    let own = attest(&c, &leaf(&guests, "leaf", 1, b"a")).unwrap();
    assert_eq!(
        submit(&registry, &own, guests.leaf.image_id, expiry),
        Ok(c.signer())
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn verifier_requires_both_factors_over_the_same_claim() {
    let guests = Guests::load();
    let platform = simulated("a");
    let ((a, a_document), (unregistered, _)) = (boot(&platform), boot(&platform));
    let registry = registered(&platform, &[&a_document]);
    let now = platform.now_ms();
    let image = guests.leaf.image_id;
    let attested = attest(&a, &leaf(&guests, "leaf", 1, b"a")).unwrap();
    assert_eq!(submit(&registry, &attested, image, now), Ok(a.signer()));

    let mut tampered = attested.clone();
    tampered.journal[0] ^= 1;
    assert!(matches!(
        submit(&registry, &tampered, image, now),
        Err(VerifyError::InactiveSigner(_))
    ));
    assert!(matches!(
        submit(&registry, &attested, guests.compose.image_id, now),
        Err(VerifyError::InactiveSigner(_))
    ));
    let other = attest(&unregistered, &leaf(&guests, "leaf", 1, b"a")).unwrap();
    assert_eq!(
        submit(&registry, &other, image, now),
        Err(VerifyError::InactiveSigner(unregistered.signer()))
    );
    assert!(matches!(
        submit(&registry, &attested, image, now + SIGNER_TTL_MS),
        Err(VerifyError::InactiveSigner(_))
    ));
    // The RISC Zero seal must be for the same claim.
    let journal = journal_digest(&attested.journal);
    let wrong_inner = attested
        .receipt
        .seal(&INNER.seal(&ok_claim_digest(guests.compose.image_id, journal)));
    assert!(matches!(
        ZkvmTeeVerifier {
            registry: &registry,
            inner: INNER
        }
        .verify(&wrong_inner, image, journal, now),
        Err(VerifyError::Inner(_))
    ));
    // The TEE-only verifier takes the bare TEE seal.
    let tee_only = TeeVerifier {
        registry: &registry,
    };
    assert_eq!(
        tee_only.verify(&attested.receipt.seal(&[]), image, journal, now),
        Ok(a.signer())
    );
    assert_eq!(
        tee_only.verify(&wrong_inner, image, journal, now),
        Err(VerifyError::TrailingSeal)
    );

    // Verifiers of real enclaves trust the AWS Nitro root only, not the simulation root.
    assert!(matches!(
        Registry::new(policy(&platform), Verifiers::default().with(NitroVerifier))
            .unwrap()
            .register(&a_document, now),
        Err(RegisterError::Admission(AdmissionError::Evidence(EvidenceError::Certificate(error))))
            if error.contains("AWS Nitro root")
    ));
}

#[test]
#[ignore = "requires the test Guest build records"]
fn revoking_a_key_stops_its_receipts_only() {
    let guests = Guests::load();
    let platform = simulated("a");
    let ((a, a_document), (b, b_document)) = (boot(&platform), boot(&platform));
    let mut registry = registered(&platform, &[&a_document, &b_document]);
    let now = platform.now_ms();
    let image = guests.leaf.image_id;
    let [from_a, from_b] =
        [&a, &b].map(|enclave| attest(enclave, &leaf(&guests, "leaf", 1, b"a")).unwrap());
    assert_eq!(submit(&registry, &from_b, image, now), Ok(b.signer()));

    // A revoked key stops at once, whatever its lifetime; the other keys go on.
    registry.revoke(&[b.signer()]);
    assert_eq!(
        submit(&registry, &from_b, image, now),
        Err(VerifyError::InactiveSigner(b.signer()))
    );
    assert_eq!(submit(&registry, &from_a, image, now), Ok(a.signer()));
    // It never registers again.
    assert_eq!(
        registry.register(&b_document, now),
        Err(RegisterError::Revoked(b.signer()))
    );
}
