//! zkvm-tee's documents from an enclave of the EIF of measurement `981f743a…` (protocol 5), taken
//! on EC2 (us-east-1): the generation document that `init --document` wrote, a key document that
//! names the key's address after its kind; and the generation document of a key that an enclave
//! of the EIF of measurement `f965b28b…` sealed with KMS (`init --kms`), a sealed key's document.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use zkvm_tee_attest::{
    AdmissionError, EvidenceError, EvidenceVerifier, NO_EXPIRY, Policy, Verifiers,
};
use zkvm_tee_nitro::{NitroVerifier, document};
use zkvm_tee_registry_model::{RegisterError, Registry};
use zkvm_tee_types::{
    Evidence, Measurement, MeasurementDigest, PlatformKind, ReportData, VerifiedEvidence,
};

const GENERATION: &[u8] = include_bytes!("data/nitro-generation.cbor");
/// The generation document of a debug enclave of the same EIF (`nitro-cli run-enclave
/// --debug-mode`).
const DEBUG_GENERATION: &[u8] = include_bytes!("data/nitro-debug-generation.cbor");
const DEBUG_SIGNER: &str = "d8c2309a592a4362cf0e655951ad143b92bbc7a4";
/// `Measurement::Nitro` of three zero PCRs, the contract tests' `Fixtures.DEBUG_MEASUREMENT`.
const DEBUG_MEASUREMENT: &str = "32eb126dc2f652c267e5be3d6cfaf673791c8941a7c48b330033f0d8e8ce1e7e";
const MEASUREMENT: &str = "981f743a6964afc1fa2a0b66992113411afe7406c82a7ca3d793adc359e3c84b";
const SIGNER: &str = "a416c7f667da77be90357b1e41c2a5f0496e12fc";
/// The generation document's timestamp, 12:59:20.890Z.
const GENERATED_MS: u64 = 1_795_784_360_890;
/// Its leaf's `notAfter`, 15:59:20Z. The NSM made the leaf at the enclave's first document, which
/// the enclave takes for its clock when it starts, before `init`.
const LEAF_NOT_AFTER_MS: u64 = 1_795_795_160_000;
/// The generation document of a key that its enclave sealed, under a KMS key that it created.
const SEALED_GENERATION: &[u8] = include_bytes!("data/nitro-sealed-generation.cbor");
const SEALED_MEASUREMENT: &str = "f965b28b640c547dc82a619b8ab089420feb37c46cce4a4ff25028dd73c35bc4";
const SEALED_SIGNER: &str = "94dd48f9cb0a038c898bced53296258b88dbf276";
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
        accept_kms_sealed_keys: false,
    }
}

#[test]
fn generation_document_binds_signer_and_measurement() {
    let verifiers = Verifiers::default().with(NitroVerifier::default());
    let generation = nitro(GENERATION);
    // Verified at its issue time, the document admits the key after its leaf expired, for the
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
fn kms_sealed_document_identifies_signer_and_sealing_method() {
    let verifiers = Verifiers::default().with(NitroVerifier::default());
    let sealed = nitro(SEALED_GENERATION);
    // The report data names the signer by its address after the kind of a sealed key's document.
    let verified = document::verify(SEALED_GENERATION).unwrap().document;
    let issued = verified.timestamp_ms;
    let address = hex::decode(SEALED_SIGNER).unwrap().try_into().unwrap();
    assert_eq!(
        (verified.user_data, verified.public_key),
        (Some(ReportData::kms_sealed_key_document(address).0), None)
    );
    // A policy admits the key only if sealed keys count for it, and as a sealed key.
    let refusing = Policy {
        measurements: [MeasurementDigest::from(bytes32(SEALED_MEASUREMENT))].into(),
        ..policy()
    };
    assert_eq!(
        refusing.admit(&verifiers, &sealed, issued + 1),
        Err(AdmissionError::KmsSealedKey)
    );
    let accepting = Policy {
        accept_kms_sealed_keys: true,
        ..refusing
    };
    let signer = accepting.admit(&verifiers, &sealed, issued + 1).unwrap();
    assert_eq!(
        (hex::encode(signer.address).as_str(), signer.kms_sealed),
        (SEALED_SIGNER, true)
    );
    // A key that stays in its enclave is admitted as such, where sealed keys count too.
    let either = Policy {
        accept_kms_sealed_keys: true,
        ..policy()
    };
    let unsealed = either.admit(&verifiers, &nitro(GENERATION), GENERATED_MS + 1);
    assert!(!unsealed.unwrap().kms_sealed);
}

#[test]
fn nitro_validator_registers_the_key_only_while_its_certificates_are_valid() {
    struct CountingVerifier(Arc<AtomicUsize>);

    impl EvidenceVerifier for CountingVerifier {
        fn kind(&self) -> PlatformKind {
            PlatformKind::Nitro
        }

        fn verify(&self, evidence: &Evidence) -> Result<VerifiedEvidence, EvidenceError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            NitroVerifier::default().verify(evidence)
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
    // `ZkvmTeeNitroValidatorRegistry` checks the chain at the block's time: until the leaf expires.
    let nitro_validator = || registry().checking_certificates_at_registration();
    assert_eq!(
        nitro_validator().register(&generation, LEAF_NOT_AFTER_MS),
        Ok(signer)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    // The certificate check still precedes measurement admission, as in that registry.
    let mut disallowed = nitro_validator();
    disallowed.disallow_measurement(MeasurementDigest::from(bytes32(MEASUREMENT)));
    assert_eq!(
        disallowed.register(&generation, LEAF_NOT_AFTER_MS + 1_000),
        Err(RegisterError::CertificateExpired {
            not_after_ms: LEAF_NOT_AFTER_MS,
            now_ms: LEAF_NOT_AFTER_MS + 1_000
        })
    );
    // Registrars verify the chain at the document's time, so the key registers for its lifetime.
    assert_eq!(
        registry().register(&generation, LEAF_NOT_AFTER_MS + 1_000),
        Ok(signer)
    );
}

#[test]
fn debug_enclave_reports_zero_pcrs() {
    let verifiers = Verifiers::default().with(NitroVerifier::default());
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
