//! zkvm-tee's documents from an enclave of the EIF of measurement `a475fc3f…` (protocol 5), taken
//! on EC2 (us-east-1): the generation document that `init --document` wrote, a key document that
//! names the key's address after its kind, and the claim document of the leaf Guest's claim
//! (`attest --claim-document`).
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use zkvm_tee_attest::{
    AdmissionError, ClaimCheckError, EvidenceError, EvidenceVerifier, NO_EXPIRY, Policy, Verifiers,
    verify_claim_document,
};
use zkvm_tee_nitro::{NitroVerifier, document};
use zkvm_tee_registry_model::{RegisterError, Registry};
use zkvm_tee_types::{
    Digest, Evidence, Measurement, MeasurementDigest, PeerTimes, PlatformKind, ReportData,
    VerifiedEvidence,
};

const GENERATION: &[u8] = include_bytes!("data/nitro-generation.cbor");
const CLAIM: &[u8] = include_bytes!("data/nitro-claim.cbor");
/// The generation document of a debug enclave of the same EIF (`nitro-cli run-enclave
/// --debug-mode`).
const DEBUG_GENERATION: &[u8] = include_bytes!("data/nitro-debug-generation.cbor");
const DEBUG_SIGNER: &str = "033bc28f4b539f03eefcf5c866929414220bea8a";
/// `Measurement::Nitro` of three zero PCRs, the registry's `DEBUG_MEASUREMENT`.
const DEBUG_MEASUREMENT: &str = "32eb126dc2f652c267e5be3d6cfaf673791c8941a7c48b330033f0d8e8ce1e7e";
const MEASUREMENT: &str = "a475fc3f0e27ac5d40c609affa125d9fdcb8023048b2c6ac58f13613da33e7bc";
const SIGNER: &str = "ac22812942f5768b830e02d0e232861e41b12742";
/// The generation document's timestamp, 12:50:35.375Z.
const GENERATED_MS: u64 = 1_795_697_435_375;
/// Its leaf's `notAfter`, 15:50:34Z. The NSM made the leaf at the enclave's first document, which
/// the enclave takes for its clock when it starts, before `init`.
const LEAF_NOT_AFTER_MS: u64 = 1_795_708_234_000;
/// The leaf Guest's claim: `ReceiptClaim::ok` of its image ID and journal, which `zkvm-tee-risc0`'s
/// tests compute from them.
const CLAIM_DIGEST: &str = "8d23e45f7e0e4ee9d33661b27b7f9a10655f61e030050e6ee4b270eaf8e92205";
const DAY_MS: u64 = 86_400_000;

fn bytes32(hex: &str) -> [u8; 32] {
    hex::decode(hex).unwrap().try_into().unwrap()
}

fn nitro(document: &[u8]) -> Evidence {
    Evidence {
        kind: PlatformKind::Nitro,
        document: document.to_vec(),
    }
}

/// A key lifetime of a day.
fn policy() -> Policy {
    Policy {
        measurements: [MeasurementDigest::from(bytes32(MEASUREMENT))].into(),
        max_age_ms: DAY_MS,
    }
}

#[test]
fn the_generation_document_binds_the_key() {
    let verifiers = Verifiers::default().with(NitroVerifier);
    let generation = nitro(GENERATION);
    // Judged at its issue time, the document admits the key after its leaf expired, for the
    // key lifetime.
    let not_after = document::verify(GENERATION).unwrap().not_after_ms;
    assert_eq!(not_after, LEAF_NOT_AFTER_MS);
    let signer = policy()
        .admit(&verifiers, &generation, LEAF_NOT_AFTER_MS + 1)
        .unwrap();
    assert_eq!(
        (hex::encode(signer.address).as_str(), signer.kind),
        (SIGNER, PlatformKind::Nitro)
    );
    assert_eq!(
        (signer.issued_at_ms, signer.expires_at_ms),
        (GENERATED_MS, GENERATED_MS + DAY_MS)
    );
    // The report data names the signer by its address after the kind of a key document, and the
    // document has no `public_key`.
    let verified = document::verify(GENERATION).unwrap().document;
    let address = hex::decode(SIGNER).unwrap().try_into().unwrap();
    assert_eq!(
        (verified.user_data, verified.public_key),
        (Some(ReportData::key_document(address).0), None)
    );
    // The enclave locks no user PCR: the document carries PCR0 to PCR15 only.
    assert_eq!(verified.pcrs.keys().copied().max(), Some(15));

    let elsewhere = Policy {
        measurements: [MeasurementDigest::from([0; 32])].into(),
        ..policy()
    };
    assert!(matches!(
        elsewhere.admit(&verifiers, &generation, GENERATED_MS + 1),
        Err(AdmissionError::Measurement(_))
    ));
    // A document issued after now is the policy's to refuse, after the measurement as the
    // registry does.
    assert_eq!(
        policy().admit(&verifiers, &generation, GENERATED_MS - 1),
        Err(AdmissionError::Future {
            issued_at_ms: GENERATED_MS,
            now_ms: GENERATED_MS - 1
        })
    );
    // Without expiry, the key outlives its certificates for good.
    let forever = Policy {
        max_age_ms: NO_EXPIRY,
        ..policy()
    };
    let admitted = forever
        .admit(&verifiers, &generation, LEAF_NOT_AFTER_MS + 1)
        .unwrap();
    assert_eq!(admitted.expires_at_ms, NO_EXPIRY);
}

#[test]
fn with_scheme_c_the_key_registers_only_while_its_certificates_are_valid() {
    struct CountingVerifier(Arc<AtomicUsize>);

    impl EvidenceVerifier for CountingVerifier {
        fn kind(&self) -> PlatformKind {
            PlatformKind::Nitro
        }

        fn verify(&self, evidence: &Evidence) -> Result<VerifiedEvidence, EvidenceError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            NitroVerifier.verify(evidence)
        }
    }

    let generation = nitro(GENERATION);
    let calls = Arc::new(AtomicUsize::new(0));
    let registry = || {
        Registry::new(
            policy(),
            Verifiers::default().with(CountingVerifier(Arc::clone(&calls))),
        )
        .unwrap()
    };
    let signer: [u8; 20] = hex::decode(SIGNER).unwrap().try_into().unwrap();
    // `ZkvmTeeNitroValidatorRegistry` checks the chain at the block's time: until the leaf ends.
    let nitro_validator = || registry().checking_certificates_at_registration();
    assert_eq!(
        nitro_validator().register(&generation, LEAF_NOT_AFTER_MS),
        Ok(signer)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    // The certificate check still precedes measurement admission, as in scheme C.
    let mut disallowed = nitro_validator();
    disallowed.disallow_measurement(MeasurementDigest::from(bytes32(MEASUREMENT)));
    assert_eq!(
        disallowed.register(&generation, LEAF_NOT_AFTER_MS + 1_000),
        Err(RegisterError::CertificateExpired {
            not_after_ms: LEAF_NOT_AFTER_MS,
            now_ms: LEAF_NOT_AFTER_MS + 1_000
        })
    );
    // Registrars judge the chain at the document's time, so the key registers for its lifetime.
    assert_eq!(
        registry().register(&generation, LEAF_NOT_AFTER_MS + 1_000),
        Ok(signer)
    );
}

#[test]
fn the_claim_document_attests_the_leaf_claim_without_a_key() {
    let verifiers = Verifiers::default().with(NitroVerifier);
    let claim = nitro(CLAIM);
    let verified = document::verify(CLAIM).unwrap().document;
    assert_eq!(verified.public_key, None);
    let issued = verified.timestamp_ms;
    let claim_digest = Digest::from(bytes32(CLAIM_DIGEST));
    let admitted = verify_claim_document(
        &claim,
        claim_digest,
        PeerTimes::NONE,
        &verifiers,
        &policy(),
        issued + 1,
    )
    .unwrap();
    assert_eq!(admitted.claim_digest.to_string(), CLAIM_DIGEST);
    assert_eq!(
        (admitted.issued_at_ms, admitted.peers),
        (issued, PeerTimes::NONE)
    );
    // The document binds this claim and this peer time only.
    for (claim_digest, peers) in [
        (Digest::ZERO, PeerTimes::NONE),
        (
            claim_digest,
            PeerTimes {
                oldest_evidence_ms: issued,
            },
        ),
    ] {
        assert!(matches!(
            verify_claim_document(
                &claim,
                claim_digest,
                peers,
                &verifiers,
                &policy(),
                issued + 1
            ),
            Err(ClaimCheckError::Admission(AdmissionError::ClaimBinding))
        ));
    }
}

#[test]
fn a_debug_enclave_has_the_zero_measurement() {
    let verifiers = Verifiers::default().with(NitroVerifier);
    let debug = nitro(DEBUG_GENERATION);
    let verified = verifiers.verify(&debug).unwrap();
    let zero = Measurement::Nitro {
        pcr0: [0; 48],
        pcr1: [0; 48],
        pcr2: [0; 48],
    };
    // Debug mode zeroes PCR0 to PCR2, whatever the image.
    assert_eq!(verified.measurement, zero);
    assert_eq!(zero.digest().to_string(), DEBUG_MEASUREMENT);
    // Like the registry, a policy admits it by the debug measurement alone.
    let issued = document::parse(DEBUG_GENERATION).unwrap().timestamp_ms;
    assert_eq!(
        policy().admit(&verifiers, &debug, issued + 1),
        Err(AdmissionError::Measurement(zero.digest()))
    );
    let debugging = Policy {
        measurements: [zero.digest()].into(),
        ..policy()
    };
    let signer = debugging.admit(&verifiers, &debug, issued + 1).unwrap();
    assert_eq!(hex::encode(signer.address), DEBUG_SIGNER);
}
