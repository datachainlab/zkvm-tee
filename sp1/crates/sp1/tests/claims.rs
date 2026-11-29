//! The claims zkvm-tee signs for SP1, and the offchain checks that recompute them from a program's
//! verifying key and public values.
use k256::ecdsa::SigningKey;
use zkvm_tee_attest::Verifiers;
use zkvm_tee_attest::{
    AdmissionError, ClaimCheckError, Platform, Policy, ReceiptCheckError, Signer,
};
use zkvm_tee_nitro::{
    SimulatedNitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_sp1::{
    ProgramVKey, Statement, claim_digest, public_values_digest, verify_claim_document,
    verify_receipt,
};
use zkvm_tee_types::{
    Evidence, MeasurementDigest, PeerTimes, PlatformKind, ReportData, TeeReceipt, address,
};

const VKEY: ProgramVKey = ProgramVKey([3; 32]);

fn signer(key: &SigningKey, measurement: MeasurementDigest) -> Signer {
    Signer {
        measurement,
        address: address(key.verifying_key()),
        kms_sealed: false,
        kind: PlatformKind::Nitro,
        issued_at_ms: 0,
        expires_at_ms: 100,
    }
}

#[test]
fn a_receipt_checks_against_the_claim_of_its_key_and_public_values() {
    let key = SigningKey::from_bytes(&[5; 32].into()).unwrap();
    let measurement = MeasurementDigest::from([1; 32]);
    let policy = Policy {
        measurements: [measurement].into(),
        max_age_ms: 100,
        accept_kms_sealed_keys: false,
    };
    let claim = claim_digest(VKEY, public_values_digest(b"public values"));
    let receipt = TeeReceipt::sign(&key, claim, PeerTimes::NONE);
    let signer = signer(&key, measurement);
    assert_eq!(
        verify_receipt(&receipt, VKEY, b"public values", &signer, &policy, 1),
        Ok(())
    );
    // Other public values or another program is another claim, whatever the receipt names.
    for (vkey, public_values) in [
        (VKEY, &b"other"[..]),
        (ProgramVKey([4; 32]), b"public values"),
    ] {
        assert_eq!(
            verify_receipt(&receipt, vkey, public_values, &signer, &policy, 1),
            Err(ReceiptCheckError::Claim {
                expected: claim_digest(vkey, public_values_digest(public_values)),
                signed: claim,
            })
        );
    }
}

#[test]
fn a_claim_document_checks_against_the_claim_of_its_key_and_public_values() {
    let nsm = SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-sp1 claims"),
        Clock::manual(1_000),
    );
    let statement = Statement {
        program_vkey: VKEY,
        public_values_digest: public_values_digest(b"public values"),
    };
    let document: Evidence = nsm
        .attest(
            &ReportData::claim(&statement.claim_digest(), PeerTimes::NONE),
            &[],
        )
        .unwrap();
    let verifiers = Verifiers::default().with(SimulatedNitroVerifier);
    let policy = Policy {
        measurements: [nsm.measurement().unwrap().digest()].into(),
        max_age_ms: 60_000,
        accept_kms_sealed_keys: false,
    };
    let check = |vkey, public_values: &[u8]| {
        verify_claim_document(
            &document,
            vkey,
            public_values,
            PeerTimes::NONE,
            &verifiers,
            &policy,
            1_001,
        )
    };
    assert_eq!(
        check(VKEY, b"public values").unwrap().claim_digest,
        statement.claim_digest()
    );
    for (vkey, public_values) in [
        (VKEY, &b"other"[..]),
        (ProgramVKey([4; 32]), b"public values"),
    ] {
        assert!(matches!(
            check(vkey, public_values),
            Err(ClaimCheckError::Admission(AdmissionError::ClaimBinding))
        ));
    }
}
