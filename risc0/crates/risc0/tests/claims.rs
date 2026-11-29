//! The claims zkvm-tee signs for RISC Zero, and the offchain checks that recompute them.
use k256::ecdsa::SigningKey;
use zkvm_tee_attest::{ClaimCheckError, Policy, ReceiptCheckError, Signer, Verifiers};
use zkvm_tee_protocol::{FrameError, read_frame, write_frame};
use zkvm_tee_risc0::{
    AttestRequest, Node, Request, caps, journal_digest, ok_claim_digest, verify_claim_document,
    verify_receipt,
};
use zkvm_tee_types::{
    Digest, Evidence, MeasurementDigest, PeerTimes, PlatformKind, TeeReceipt, address,
};

fn bytes32(hex: &str) -> [u8; 32] {
    hex::decode(hex).unwrap().try_into().unwrap()
}

/// The leaf and compose Guests of the EC2 documents in `zkvm-tee-nitro`'s tests (measurement
/// `981f743a…`): their image IDs and journals, and the claims those documents bind.
const LEAF_IMAGE: &str = "0185ec702fea3cc04de4dd7aa28337ed62d85422d7b337c672215d9b0de19c21";
const LEAF_JOURNAL: &str = "d52fad4a48611758968e0b0bd1a1e137d00b51466e26f6993af5c5b3318ac82f";
const LEAF_CLAIM: &str = "8d23e45f7e0e4ee9d33661b27b7f9a10655f61e030050e6ee4b270eaf8e92205";
const COMPOSE_IMAGE: &str = "accc00c28082b9864ac64e798828fec85eb8a51ee8b4f1d1ba9e7c8da6d82169";
/// One requirement: the leaf image and the SHA-256 of the leaf journal.
const COMPOSE_JOURNAL: &str = "00010185ec702fea3cc04de4dd7aa28337ed62d85422d7b337c672215d9b0de19c2136d80986dc534036ebfb38a02144863c7d5ba86fe8ec7f4d66ce91f7bf1bac16";
const COMPOSE_CLAIM: &str = "46c6b15ea2853cc33fc2bd654b15ebbe636a61863e6ce5e83f89f1e8780accd0";
const LEAF_DOCUMENT: &[u8] = include_bytes!("../../../../crates/nitro/tests/data/nitro-claim.cbor");
const MEASUREMENT: &str = "981f743a6964afc1fa2a0b66992113411afe7406c82a7ca3d793adc359e3c84b";

#[test]
fn the_claims_of_the_ec2_documents_are_ok_claims_of_their_guests() {
    for (image, journal, claim) in [
        (LEAF_IMAGE, LEAF_JOURNAL, LEAF_CLAIM),
        (COMPOSE_IMAGE, COMPOSE_JOURNAL, COMPOSE_CLAIM),
    ] {
        let (image, journal) = (Digest::from(bytes32(image)), hex::decode(journal).unwrap());
        let digest = ok_claim_digest(image, journal_digest(&journal));
        assert_eq!(digest.to_string(), claim);
    }
}

#[test]
fn a_claim_document_checks_against_the_claim_of_its_image_and_journal() {
    let verifiers = Verifiers::default().with(zkvm_tee_nitro::NitroVerifier);
    let document = Evidence {
        kind: PlatformKind::Nitro,
        document: LEAF_DOCUMENT.to_vec(),
    };
    let issued = zkvm_tee_nitro::document::verify(LEAF_DOCUMENT)
        .unwrap()
        .document
        .timestamp_ms;
    let policy = Policy {
        measurements: [MeasurementDigest::from(bytes32(MEASUREMENT))].into(),
        max_age_ms: 86_400_000,
        accept_kms_sealed_keys: false,
    };
    let (image, journal) = (
        Digest::from(bytes32(LEAF_IMAGE)),
        hex::decode(LEAF_JOURNAL).unwrap(),
    );
    let check = |image, journal: &[u8]| {
        verify_claim_document(
            &document,
            image,
            journal,
            PeerTimes::NONE,
            &verifiers,
            &policy,
            issued + 1,
        )
    };
    assert_eq!(
        check(image, &journal).unwrap().claim_digest.to_string(),
        LEAF_CLAIM
    );
    for (image, journal) in [
        (image, &[][..]),
        (Digest::from(bytes32(COMPOSE_IMAGE)), &journal[..]),
    ] {
        assert!(matches!(
            check(image, journal),
            Err(ClaimCheckError::Admission(
                zkvm_tee_attest::AdmissionError::ClaimBinding
            ))
        ));
    }
}

#[test]
fn a_receipt_checks_against_the_claim_of_its_image_and_journal() {
    let key = SigningKey::from_bytes(&[5; 32].into()).unwrap();
    let measurement = MeasurementDigest::from([1; 32]);
    let signer = Signer {
        measurement,
        address: address(key.verifying_key()),
        kms_sealed: false,
        kind: PlatformKind::Nitro,
        issued_at_ms: 0,
        expires_at_ms: 100,
    };
    let policy = Policy {
        measurements: [measurement].into(),
        max_age_ms: 100,
        accept_kms_sealed_keys: false,
    };
    let (image, journal) = (Digest::from([7; 32]), b"journal");
    let claim = ok_claim_digest(image, journal_digest(journal));
    let receipt = TeeReceipt::sign(&key, claim, PeerTimes::NONE);
    assert_eq!(
        verify_receipt(&receipt, image, journal, &signer, &policy, 1),
        Ok(())
    );
    // Another journal or image is another claim, whatever the receipt names.
    for (image, journal) in [(image, &b"other"[..]), (Digest::from([8; 32]), journal)] {
        assert_eq!(
            verify_receipt(&receipt, image, journal, &signer, &policy, 1),
            Err(ReceiptCheckError::Claim {
                expected: ok_claim_digest(image, journal_digest(journal)),
                signed: claim,
            })
        );
    }
}

#[test]
fn node_arguments_over_their_cap_are_refused_while_decoding() {
    let args = |count| {
        Request::Attest(Box::new(AttestRequest {
            nodes: vec![Node {
                args: vec![String::new(); count],
                ..Node::default()
            }],
            ..AttestRequest::default()
        }))
    };
    let mut wire = Vec::new();
    write_frame(&mut wire, &args(caps::ARGS + 1), u32::MAX).unwrap();
    assert!(matches!(
        read_frame::<_, Request>(&mut wire.as_slice(), u32::MAX),
        Err(FrameError::Decode(_))
    ));
    let mut wire = Vec::new();
    write_frame(&mut wire, &args(caps::ARGS), u32::MAX).unwrap();
    assert_eq!(
        read_frame::<_, Request>(&mut wire.as_slice(), u32::MAX).unwrap(),
        Some(args(caps::ARGS))
    );
}
