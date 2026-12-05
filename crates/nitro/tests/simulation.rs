//! Simulated Nitro enclaves: their documents are Nitro documents under the simulation root, which
//! only the simulated verifier trusts; and zkvm-tee's policy, receipts and models of the
//! contracts, run on them.
use ciborium::Value;
use k256::ecdsa::SigningKey;
use zkvm_tee_attest::{
    AdmissionError, ClaimCheckError, EvidenceError, EvidenceVerifier, NO_EXPIRY, Platform, Policy,
    ReceiptCheckError, Verifiers, verify_claim_document, verify_receipt,
};
use zkvm_tee_nitro::{
    NitroVerifier,
    document::{self, DocumentError, Root},
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_registry_model::{InvalidMaxAge, RegisterError, Registry};
use zkvm_tee_types::{Digest, Evidence, Measurement, PeerTimes, ReportData, TeeReceipt, address};

const NOW: u64 = 1_800_000_000_000;
const HOUR_MS: u64 = 3_600_000;
/// Real documents of a zkvm-tee enclave, under the AWS Nitro root: a key document and a claim
/// document.
const GENERATION: &[u8] = include_bytes!("data/nitro-generation.cbor");
const CLAIM: &[u8] = include_bytes!("data/nitro-claim.cbor");

fn platform(build: &str) -> SimulatedNsm {
    SimulatedNsm::new(SimulatedNsm::pcrs(build), Clock::manual(NOW))
}

fn evidence(platform: &SimulatedNsm, key_byte: u8) -> Evidence {
    let key = SigningKey::from_bytes(&[key_byte; 32].into()).unwrap();
    platform
        .attest(&ReportData::key_document(address(key.verifying_key())), &[])
        .unwrap()
}

fn verifiers() -> Verifiers {
    Verifiers::default().with(NitroVerifier::simulated())
}

fn policy(platform: &SimulatedNsm) -> Policy {
    Policy {
        measurements: [platform.measurement().unwrap().digest()].into(),
        max_age_ms: 1_000,
        accept_kms_sealed_keys: false,
    }
}

#[test]
fn documents_are_nitro_documents_under_the_simulation_root() {
    let platform = platform("a");
    let document = evidence(&platform, 5).document;
    // The envelope the NSM writes, up to the payload.
    assert_eq!(document[..7], [0x84, 0x44, 0xa1, 0x01, 0x38, 0x22, 0xa0]);
    let verified = document::verify_under(&document, Root::SIMULATION).unwrap();
    assert_eq!(verified.document.timestamp_ms, NOW);
    assert_eq!(verified.not_after_ms, (NOW / 1000) * 1000 + 3 * HOUR_MS);
    let [pcr0, pcr1, pcr2] = SimulatedNsm::pcrs("a");
    assert_eq!(
        (
            verified.document.pcrs[&0],
            verified.document.pcrs[&1],
            verified.document.pcrs[&2]
        ),
        (pcr0, pcr1, pcr2)
    );
    assert_eq!(verified.document.pcrs.len(), 16);
    assert_eq!(
        zkvm_tee_nitro::evidence_under(&document, Root::SIMULATION)
            .unwrap()
            .measurement,
        Measurement::Nitro { pcr0, pcr1, pcr2 }
    );

    // Each root admits only its own documents.
    assert_eq!(
        document::verify(&document),
        Err(DocumentError::Root(Root::AWS))
    );
    assert_eq!(
        document::verify_under(GENERATION, Root::SIMULATION),
        Err(DocumentError::Root(Root::SIMULATION))
    );
    assert!(document::verify(GENERATION).is_ok());
}

/// The first byte of a document's payload, and its fields in order, each with the kind of its
/// value.
fn shape(document: &[u8]) -> (u8, Vec<(String, &'static str)>) {
    let decode = |bytes: &[u8]| ciborium::from_reader::<Value, _>(bytes).unwrap();
    let Value::Array(parts) = decode(document) else {
        panic!("not an array")
    };
    let Some(Value::Bytes(payload)) = parts.get(2) else {
        panic!("no payload")
    };
    let Value::Map(fields) = decode(payload) else {
        panic!("not a map")
    };
    let kind = |value: &Value| match value {
        Value::Null => "null",
        Value::Bytes(_) => "bytes",
        Value::Text(_) => "text",
        Value::Integer(_) => "integer",
        Value::Map(_) => "map",
        Value::Array(_) => "array",
        _ => "other",
    };
    let fields = fields
        .iter()
        .map(|(name, value)| (name.as_text().unwrap().to_owned(), kind(value)))
        .collect();
    (payload[0], fields)
}

#[test]
fn documents_are_encoded_as_the_nsm_encodes_them() {
    let platform = platform("a");
    let claim = ReportData::claim(&Digest::ZERO, PeerTimes::NONE);
    let claim = platform.attest(&claim, &[]).unwrap().document;
    // An indefinite-length map of the same fields in the same order, null where unset.
    assert_eq!(shape(&evidence(&platform, 5).document), shape(GENERATION));
    assert_eq!(shape(&claim), shape(CLAIM));
    assert_eq!(shape(CLAIM).0, 0xbf);
}

#[test]
fn document_without_report_data_or_key_has_neither() {
    // An enclave reads the NSM's time from such a document.
    let document = platform("a").attest(&ReportData(Vec::new()), &[]).unwrap();
    let document = document::parse(&document.document).unwrap();
    assert_eq!(
        (document.user_data, document.public_key, document.nonce),
        (None, None, None)
    );
}

#[test]
fn simulated_leaf_is_renewed_after_three_hours() {
    let platform = platform("a");
    let not_after = |platform: &SimulatedNsm| {
        document::verify_under(&evidence(platform, 5).document, Root::SIMULATION)
            .unwrap()
            .not_after_ms
    };
    let first = not_after(&platform);
    platform.advance(3 * HOUR_MS);
    assert_eq!(not_after(&platform), first, "the same leaf until it ends");
    platform.advance(1_000);
    assert_eq!(not_after(&platform), first + 3 * HOUR_MS + 1_000);
}

#[test]
fn admits_only_matching_live_documents() {
    let platform = platform("a");
    let verifiers = verifiers();
    let policy = policy(&platform);
    let document = evidence(&platform, 5);
    let signer = policy.admit(&verifiers, &document, NOW).unwrap();
    let key = SigningKey::from_bytes(&[5; 32].into()).unwrap();
    assert_eq!(signer.address, address(key.verifying_key()));
    assert_eq!(
        (signer.issued_at_ms, signer.expires_at_ms),
        (NOW, NOW + 1_000)
    );
    assert!(matches!(
        policy.admit(&verifiers, &document, NOW + 1_000),
        Err(AdmissionError::Expired { .. })
    ));
    assert!(matches!(
        policy.admit(&verifiers, &document, NOW - 1),
        Err(AdmissionError::Future { .. })
    ));
    // Verifiers of real enclaves refuse it, and the default policy admits nothing.
    let production = Verifiers::default().with(NitroVerifier::default());
    assert!(matches!(
        policy.admit(&production, &document, NOW),
        Err(AdmissionError::Evidence(EvidenceError::Certificate(error)))
            if error.contains("AWS Nitro root")
    ));
    assert!(matches!(
        Policy::default().admit(&verifiers, &document, NOW),
        Err(AdmissionError::Measurement(_))
    ));

    let other = self::platform("b");
    assert!(matches!(
        policy.admit(&verifiers, &evidence(&other, 5), NOW),
        Err(AdmissionError::Measurement(_))
    ));
    // A debug enclave has PCR0 to PCR2 of zeros, whatever its build: it is admitted only by
    // that measurement.
    let debug = self::platform("a").with_debug(true);
    let zeros = Measurement::Nitro {
        pcr0: [0; 48],
        pcr1: [0; 48],
        pcr2: [0; 48],
    };
    assert_eq!(debug.measurement().unwrap(), zeros);
    let zero = zeros.digest();
    assert_eq!(
        policy.admit(&verifiers, &evidence(&debug, 5), NOW),
        Err(AdmissionError::Measurement(zero))
    );
    let debugging = Policy {
        measurements: [zero].into(),
        ..policy.clone()
    };
    assert!(
        debugging
            .admit(&verifiers, &evidence(&debug, 5), NOW)
            .is_ok()
    );
    // Only a key document admits a key: not a claim document, a KMS request's, or report data of
    // another kind, or of none (zero), with an address.
    let with_kind = |kind| ReportData([&[kind][..], &signer.address].concat());
    for report_data in [
        ReportData::claim(&Digest::ZERO, PeerTimes::NONE),
        ReportData::kms_request(),
        with_kind(ReportData::CLAIM_DOCUMENT),
        with_kind(ReportData::KMS_REQUEST),
        with_kind(0),
    ] {
        assert_eq!(
            policy.admit(
                &verifiers,
                &platform.attest(&report_data, &[]).unwrap(),
                NOW
            ),
            Err(AdmissionError::Binding)
        );
    }
    // A key document names its signer by the 20 bytes after its kind, which the document's key
    // field does not replace: not by nothing, fewer or more bytes, or the zero address, which no
    // signature recovers.
    let key_document = ReportData::key_document(signer.address).0;
    for report_data in [
        ReportData(key_document[..1].to_vec()),
        ReportData(key_document[..20].to_vec()),
        ReportData([&key_document[..], &[0]].concat()),
        ReportData::key_document([0; 20]),
    ] {
        let document = platform.attest(&report_data, &signer.address).unwrap();
        assert_eq!(
            policy.admit(&verifiers, &document, NOW),
            Err(AdmissionError::NoSigner)
        );
    }
    assert!(matches!(
        policy.admit(&Verifiers::default(), &document, NOW),
        Err(AdmissionError::Evidence(EvidenceError::UnknownKind(_)))
    ));
}

#[test]
fn kms_sealed_key_admission_requires_policy_opt_in() {
    let platform = platform("a");
    let verifiers = verifiers();
    let policy = policy(&platform);
    let signer = [5; 20];
    let sealed = platform
        .attest(&ReportData::kms_sealed_key_document(signer), &[])
        .unwrap();
    assert_eq!(
        policy.admit(&verifiers, &sealed, NOW),
        Err(AdmissionError::KmsSealedKey)
    );
    let sealing = Policy {
        accept_kms_sealed_keys: true,
        ..policy.clone()
    };
    let admitted = sealing.admit(&verifiers, &sealed, NOW).unwrap();
    assert_eq!((admitted.address, admitted.kms_sealed), (signer, true));
    // A key that stays in its enclave is admitted either way, and as such.
    let unsealed = evidence(&platform, 5);
    for either in [&policy, &sealing] {
        assert!(!either.admit(&verifiers, &unsealed, NOW).unwrap().kms_sealed);
    }
    // The signer is checked before the sealing, and the time after it.
    let no_signer = platform
        .attest(&ReportData::kms_sealed_key_document([0; 20]), &[])
        .unwrap();
    assert_eq!(
        policy.admit(&verifiers, &no_signer, NOW),
        Err(AdmissionError::NoSigner)
    );
    assert_eq!(
        policy.admit(&verifiers, &sealed, NOW - 1),
        Err(AdmissionError::KmsSealedKey)
    );
    assert!(matches!(
        sealing.admit(&verifiers, &sealed, NOW - 1),
        Err(AdmissionError::Future { .. })
    ));
}

#[test]
fn tampered_documents_are_rejected() {
    let document = evidence(&platform("a"), 5);
    let length = document.document.len();
    for offset in [20, 200, 1_000, length - 120, length - 1] {
        let mut tampered = document.clone();
        tampered.document[offset] ^= 1;
        assert!(
            NitroVerifier::simulated().verify(&tampered).is_err(),
            "offset {offset}"
        );
    }
    let mut short = document;
    short.document.pop();
    assert!(matches!(
        NitroVerifier::simulated().verify(&short),
        Err(EvidenceError::Format(_))
    ));
}

#[test]
fn receipts_are_as_fresh_as_their_oldest_peer_evidence() {
    let platform = platform("a");
    let policy = policy(&platform);
    let signer = policy
        .admit(&verifiers(), &evidence(&platform, 5), NOW)
        .unwrap();
    let key = SigningKey::from_bytes(&[5; 32].into()).unwrap();
    let claim = Digest::from([7; 32]);
    let peers = |oldest_evidence_ms| PeerTimes { oldest_evidence_ms };
    let check = |policy: &Policy, peers: PeerTimes| {
        let receipt = TeeReceipt::sign(&key, claim, peers);
        verify_receipt(&receipt, claim, &signer, policy, NOW + 1)
    };
    assert_eq!(check(&policy, PeerTimes::NONE), Ok(()));
    assert_eq!(
        check(&policy, peers(NOW + 1 - policy.max_age_ms + 1)),
        Ok(())
    );
    let stale = peers(NOW + 1 - policy.max_age_ms);
    assert_eq!(
        check(&policy, stale),
        Err(ReceiptCheckError::StalePeers {
            peers: stale,
            now_ms: NOW + 1,
        })
    );
    // Without expiry, peer evidence of any age counts.
    let forever = Policy {
        max_age_ms: NO_EXPIRY,
        ..policy.clone()
    };
    assert_eq!(check(&forever, peers(0)), Ok(()));
}

#[test]
fn cached_signer_requires_current_measurement_approval() {
    let platform = platform("a");
    let mut policy = policy(&platform);
    let signer = policy
        .admit(&verifiers(), &evidence(&platform, 5), NOW)
        .unwrap();
    let key = SigningKey::from_bytes(&[5; 32].into()).unwrap();
    let claim = Digest::from([7; 32]);
    let receipt = TeeReceipt::sign(&key, claim, PeerTimes::NONE);
    let check = |policy: &Policy, now_ms| verify_receipt(&receipt, claim, &signer, policy, now_ms);
    assert_eq!(check(&policy, NOW), Ok(()));
    // The receipt is checked against the claim the caller expects, not the one it names.
    assert_eq!(
        verify_receipt(&receipt, Digest::from([8; 32]), &signer, &policy, NOW),
        Err(ReceiptCheckError::Claim {
            expected: Digest::from([8; 32]),
            signed: claim,
        })
    );
    policy.measurements.remove(&signer.measurement);
    assert_eq!(check(&policy, NOW), Err(ReceiptCheckError::Inactive));
    // An unrelated allowed image does not admit the cached key.
    policy
        .measurements
        .insert(self::platform("b").measurement().unwrap().digest());
    assert_eq!(check(&policy, NOW), Err(ReceiptCheckError::Inactive));
    policy.measurements.insert(signer.measurement);
    assert_eq!(check(&policy, NOW), Ok(()));
    assert_eq!(
        check(&policy, signer.expires_at_ms),
        Err(ReceiptCheckError::Inactive)
    );
}

#[test]
fn claim_documents_admit_exactly_the_claim_they_bind() {
    let platform = platform("a");
    let verifiers = verifiers();
    let policy = policy(&platform);
    let claim = Digest::from([7; 32]);
    let peers = PeerTimes {
        oldest_evidence_ms: NOW - 10,
    };
    let document = |claim: &Digest, peers: PeerTimes| {
        platform
            .attest(&ReportData::claim(claim, peers), &[])
            .unwrap()
    };
    let attested = document(&claim, peers);
    let admitted = policy
        .admit_claim(&verifiers, &attested, claim, peers, NOW)
        .unwrap();
    assert_eq!((admitted.claim_digest, admitted.issued_at_ms), (claim, NOW));
    // A claim that relies on this one relies on its document too, and on what it relies on.
    assert_eq!(admitted.times(), peers);
    assert_eq!(
        verify_claim_document(&attested, claim, peers, &verifiers, &policy, NOW),
        Ok(admitted)
    );

    // The document binds the claim and the peer time; nothing else passes.
    let other_claim = Digest::from([8; 32]);
    let newer = PeerTimes {
        oldest_evidence_ms: NOW,
    };
    let longer = ReportData([ReportData::claim(&claim, peers).0, vec![0]].concat());
    let longer = platform.attest(&longer, &[]).unwrap();
    for (document, claim, peers) in [
        (&attested, other_claim, peers),
        (&attested, claim, newer),
        // A key document is not a claim document, nor is a claim document's report data with a
        // byte more.
        (&evidence(&platform, 5), claim, peers),
        (&longer, claim, peers),
    ] {
        assert_eq!(
            policy.admit_claim(&verifiers, document, claim, peers, NOW),
            Err(AdmissionError::ClaimBinding)
        );
    }
    // Claim documents pass the measurement and lifetime rules of any document.
    let foreign = self::platform("b")
        .attest(&ReportData::claim(&claim, peers), &[])
        .unwrap();
    assert!(matches!(
        policy.admit_claim(&verifiers, &foreign, claim, peers, NOW),
        Err(AdmissionError::Measurement(_))
    ));
    assert!(matches!(
        policy.admit_claim(&verifiers, &attested, claim, peers, NOW + 1_000),
        Err(AdmissionError::Expired { .. })
    ));
    // Offchain, the peer evidence the claim relies on must be fresh as well.
    assert_eq!(
        verify_claim_document(&attested, claim, peers, &verifiers, &policy, NOW + 990),
        Err(ClaimCheckError::StalePeers {
            peers,
            now_ms: NOW + 990,
        })
    );
}

fn registry(platform: &SimulatedNsm) -> Registry {
    Registry::new(policy(platform), verifiers()).unwrap()
}

#[test]
fn registry_rejects_zero_key_lifetime() {
    let platform = platform("a");
    let zero = Policy {
        max_age_ms: 0,
        ..policy(&platform)
    };
    assert!(matches!(
        Registry::new(zero, verifiers()),
        Err(InvalidMaxAge)
    ));
    let mut registry = registry(&platform);
    assert_eq!(registry.set_max_age(0), Err(InvalidMaxAge));
    assert_eq!(registry.set_max_age(NO_EXPIRY), Ok(()));
}

#[test]
fn registration_fixes_key_expiry_and_rejects_duplicates() {
    let platform = platform("a");
    let mut registry = registry(&platform);
    let key = SigningKey::from_bytes(&[5; 32].into()).unwrap();
    let signer = address(key.verifying_key());
    let document = |platform: &SimulatedNsm, key: &SigningKey| {
        platform
            .attest(&ReportData::key_document(address(key.verifying_key())), &[])
            .unwrap()
    };
    let first = document(&platform, &key);
    assert_eq!(registry.register(&first, NOW), Ok(signer));
    // A key registers once: the same document again is refused, and so is a later one.
    platform.advance(10);
    for again in [first.clone(), document(&platform, &key)] {
        assert_eq!(
            registry.register(&again, NOW + 10),
            Err(RegisterError::AlreadyRegistered(signer))
        );
    }

    // A new key lifetime applies to keys registered from then on, and at once to the peer
    // evidence of every receipt.
    registry.set_max_age(5_000).unwrap();
    let other = SigningKey::from_bytes(&[6; 32].into()).unwrap();
    let other_signer = registry
        .register(&document(&platform, &other), NOW + 10)
        .unwrap();
    let receipt = |key: &SigningKey| TeeReceipt::sign(key, Digest::ZERO, PeerTimes::NONE);
    assert_eq!(receipt(&other).signer(), Ok(other_signer));
    let active = |signer, peers, now| registry.is_active(signer, peers, now);
    let none = PeerTimes::NONE;
    assert!(active(&signer, none, NOW + 999) && !active(&signer, none, NOW + 1_000));
    assert!(active(&other_signer, none, NOW + 5_009) && !active(&other_signer, none, NOW + 5_010));
    // Peer evidence counts under the current lifetime, whichever signer relies on it.
    let peers = PeerTimes {
        oldest_evidence_ms: NOW - 4_500,
    };
    assert!(active(&signer, peers, NOW + 499) && !active(&signer, peers, NOW + 500));
    registry.set_max_age(1_000).unwrap();
    assert!(!registry.is_active(&other_signer, peers, NOW + 10));
    assert!(registry.is_active(&other_signer, none, NOW + 10));
}

#[test]
fn revocation_disables_signers_and_blocks_registration() {
    let platform = platform("a");
    let mut registry = registry(&platform);
    let [registered, other, unregistered] =
        [5, 6, 7].map(|byte| SigningKey::from_bytes(&[byte; 32].into()).unwrap());
    let document = |key: &SigningKey| {
        platform
            .attest(&ReportData::key_document(address(key.verifying_key())), &[])
            .unwrap()
    };
    let signer = registry.register(&document(&registered), NOW).unwrap();
    let other = registry.register(&document(&other), NOW).unwrap();
    let none = PeerTimes::NONE;
    assert!(registry.is_active(&signer, none, NOW));

    // A registered key is deactivated at once; a key not registered yet is refused when it comes.
    let later = address(unregistered.verifying_key());
    registry.revoke(&[signer, later]);
    assert!(!registry.is_active(&signer, none, NOW));
    assert!(registry.is_active(&other, none, NOW));
    assert_eq!(
        registry.register(&document(&unregistered), NOW),
        Err(RegisterError::Revoked(later))
    );
    // A revoked key never registers again: it is refused as revoked, not as already registered.
    assert_eq!(
        registry.register(&document(&registered), NOW),
        Err(RegisterError::Revoked(signer))
    );
}

#[test]
fn disallowing_a_measurement_deactivates_its_registered_keys() {
    let first = platform("a");
    let second = platform("b");
    let measurement = first.measurement().unwrap().digest();
    let other_measurement = second.measurement().unwrap().digest();
    let mut registry = registry(&first);
    registry.allow_measurement(other_measurement);
    let documents = [
        evidence(&first, 5),
        evidence(&first, 6),
        evidence(&second, 7),
    ];
    let signers = documents
        .each_ref()
        .map(|doc| registry.register(doc, NOW).unwrap());
    let original = signers.map(|signer| registry.signer(&signer).unwrap().clone());
    assert_eq!(original[0].measurement, measurement);
    assert_eq!(original[1].measurement, measurement);
    assert_eq!(original[2].measurement, other_measurement);

    registry.disallow_measurement(measurement);
    assert_eq!(
        signers.map(|signer| registry.is_active(&signer, PeerTimes::NONE, NOW)),
        [false, false, true]
    );
    assert_eq!(
        registry.register(&evidence(&first, 8), NOW),
        Err(RegisterError::Admission(AdmissionError::Measurement(
            measurement
        )))
    );
    for (signer, expected) in signers.iter().zip(&original) {
        assert_eq!(registry.signer(signer), Some(expected));
    }

    // Reallowing does not undo a key's permanent revocation or reset its lifetime.
    registry.revoke(&[signers[1]]);
    registry.allow_measurement(measurement);
    assert_eq!(
        signers.map(|signer| registry.is_active(&signer, PeerTimes::NONE, NOW)),
        [true, false, true]
    );
    assert_eq!(
        registry.register(&documents[0], NOW),
        Err(RegisterError::AlreadyRegistered(signers[0]))
    );
    assert_eq!(
        registry.register(&documents[1], NOW),
        Err(RegisterError::Revoked(signers[1]))
    );
    registry.disallow_measurement(measurement);
    registry.allow_measurement(measurement);
    assert_eq!(
        signers.map(|signer| registry.is_active(&signer, PeerTimes::NONE, NOW + 1_000)),
        [false; 3]
    );
    assert!(!registry.is_active(&[0; 20], PeerTimes::NONE, NOW));
}
