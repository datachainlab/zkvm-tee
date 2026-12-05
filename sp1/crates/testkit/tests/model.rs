//! The models of zkvm-tee's SP1 verifiers, on a registry of a simulated enclave's key. The
//! contracts are compared with them on a chain in `contracts/integration`.
use k256::ecdsa::SigningKey;
use zkvm_tee_attest::{Platform, Policy, Verifiers};
use zkvm_tee_nitro::{
    NitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_registry_model::Registry;
use zkvm_tee_sp1::{ProgramVKey, claim_digest, public_values_digest};
use zkvm_tee_sp1_testkit::model::{
    InnerVerifier, MockSp1Verifier, TeeVerifier, VerifyError, ZkvmTeeVerifier,
};
use zkvm_tee_types::{PeerTimes, ReceiptError, ReportData, TeeReceipt, address};

const NOW_MS: u64 = 1_800_000_000_000;
const VKEY: ProgramVKey = ProgramVKey([3; 32]);
const VALUES: &[u8] = b"public values";
const INNER: MockSp1Verifier = MockSp1Verifier { selector: [0; 4] };

fn registered(key: &SigningKey) -> Registry {
    let platform = SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-sp1 onchain"),
        Clock::manual(NOW_MS),
    );
    let evidence = platform
        .attest(&ReportData::key_document(address(key.verifying_key())), &[])
        .unwrap();
    let policy = Policy {
        measurements: [platform.measurement().unwrap().digest()].into(),
        max_age_ms: 60_000,
        accept_kms_sealed_keys: false,
    };
    let mut registry = Registry::new(
        policy,
        Verifiers::default().with(NitroVerifier::simulated()),
    )
    .unwrap();
    registry.register(&evidence, NOW_MS).unwrap();
    registry
}

/// The TEE seal of `key` over the claim that the program of `vkey` committed `public_values`.
fn seal(key: &SigningKey, vkey: ProgramVKey, public_values: &[u8]) -> Vec<u8> {
    let claim = claim_digest(vkey, public_values_digest(public_values));
    TeeReceipt::sign(key, claim, PeerTimes::NONE).seal(&[])
}

/// The address a seal recovers for a claim other than the one it signs.
fn recovered(seal: &[u8], vkey: ProgramVKey, public_values: &[u8]) -> [u8; 20] {
    let claim = claim_digest(vkey, public_values_digest(public_values));
    TeeReceipt::from_seal(seal, claim)
        .unwrap()
        .0
        .signer()
        .unwrap()
}

#[test]
fn tee_verification_requires_registered_signature_on_statement() {
    let enclave = SigningKey::from_bytes(&[7; 32].into()).unwrap();
    let stranger = SigningKey::from_bytes(&[8; 32].into()).unwrap();
    let registry = registered(&enclave);
    let tee = TeeVerifier {
        registry: &registry,
    };
    let valid = seal(&enclave, VKEY, VALUES);
    let other_vkey = ProgramVKey([4; 32]);
    assert_eq!(
        tee.verify_proof(VKEY, VALUES, &valid, NOW_MS),
        Ok(address(enclave.verifying_key()))
    );
    // Another program or other public values is another claim: the seal recovers another key.
    assert_eq!(
        tee.verify_proof(other_vkey, VALUES, &valid, NOW_MS),
        Err(VerifyError::InactiveSigner(recovered(
            &valid, other_vkey, VALUES
        )))
    );
    assert_eq!(
        tee.verify_proof(VKEY, b"other", &valid, NOW_MS),
        Err(VerifyError::InactiveSigner(recovered(
            &valid, VKEY, b"other"
        )))
    );
    assert_eq!(
        tee.verify_proof(VKEY, VALUES, &seal(&stranger, VKEY, VALUES), NOW_MS),
        Err(VerifyError::InactiveSigner(address(
            stranger.verifying_key()
        )))
    );
    // An SP1 proof after the seal is not for this verifier.
    let both = [valid, INNER.proof(VKEY, VALUES)].concat();
    assert_eq!(
        tee.verify_proof(VKEY, VALUES, &both, NOW_MS),
        Err(VerifyError::TrailingSeal)
    );
}

#[test]
fn combined_verifier_requires_both_factors_for_same_statement() {
    let enclave = SigningKey::from_bytes(&[7; 32].into()).unwrap();
    let registry = registered(&enclave);
    let zkvm_tee = ZkvmTeeVerifier {
        registry: &registry,
        inner: INNER,
    };
    let tee = seal(&enclave, VKEY, VALUES);
    let proof = INNER.proof(VKEY, VALUES);
    assert_eq!(INNER.verify_proof(VKEY, VALUES, &proof), Ok(()));
    assert_eq!(
        zkvm_tee.verify_proof(VKEY, VALUES, &[&tee[..], &proof].concat(), NOW_MS),
        Ok(address(enclave.verifying_key()))
    );
    let inner = |result| matches!(result, Err(VerifyError::Inner(_)));
    // The TEE seal alone, or with the proof of other public values or of another program.
    assert!(inner(zkvm_tee.verify_proof(VKEY, VALUES, &tee, NOW_MS)));
    for other in [
        INNER.proof(VKEY, b"other"),
        INNER.proof(ProgramVKey([4; 32]), VALUES),
        [&[1, 0, 0, 0], &proof[4..]].concat(),
    ] {
        assert!(inner(zkvm_tee.verify_proof(
            VKEY,
            VALUES,
            &[&tee[..], &other].concat(),
            NOW_MS
        )));
    }
    // The enclave's seal of other public values, with the proof of these.
    let other = seal(&enclave, VKEY, b"other");
    assert!(inner(zkvm_tee.verify_proof(
        VKEY,
        b"other",
        &[&other[..], &proof].concat(),
        NOW_MS
    )));
    // The proof alone: there is no TEE seal.
    let padded = [&proof[..], &[0; 17]].concat();
    assert_eq!(
        zkvm_tee.verify_proof(VKEY, VALUES, &padded, NOW_MS),
        Err(VerifyError::Seal(ReceiptError::Selector))
    );
    assert_eq!(
        zkvm_tee.verify_proof(VKEY, VALUES, &proof, NOW_MS),
        Err(VerifyError::Seal(ReceiptError::SealLength))
    );
}

#[test]
fn receipts_stop_with_their_key() {
    let enclave = SigningKey::from_bytes(&[7; 32].into()).unwrap();
    let mut registry = registered(&enclave);
    let tee = seal(&enclave, VKEY, VALUES);
    let both = [&tee[..], &INNER.proof(VKEY, VALUES)].concat();
    let signer = address(enclave.verifying_key());
    let check = |registry: &Registry, now_ms| {
        (
            TeeVerifier { registry }.verify_proof(VKEY, VALUES, &tee, now_ms),
            ZkvmTeeVerifier {
                registry,
                inner: INNER,
            }
            .verify_proof(VKEY, VALUES, &both, now_ms),
        )
    };
    assert_eq!(check(&registry, NOW_MS), (Ok(signer), Ok(signer)));
    let expired = Err(VerifyError::InactiveSigner(signer));
    assert_eq!(
        check(&registry, NOW_MS + 60_000),
        (expired.clone(), expired.clone())
    );
    registry.revoke(&[signer]);
    assert_eq!(check(&registry, NOW_MS), (expired.clone(), expired));
}
