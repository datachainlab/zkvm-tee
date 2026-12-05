//! The zkvm-tee contracts on Anvil against the Rust rules they implement:
//! - zkvm-tee's own Nitro documents register exactly as `Policy::admit` admits them, and are
//!   refused for the same reasons, including a document of protocol 2, with 64 bytes of report
//!   data, and a KMS-sealed key's document where the policy rejects such keys;
//! - `Risc0TeeVerifier` and `Risc0ZkvmTeeVerifier` accept and refuse seals exactly as the
//!   Rust models `TeeVerifier` and `ZkvmTeeVerifier` do, for the same key and time, including
//!   receipts that rely on older peer evidence, under a key lifetime and without expiry, and after
//!   the key is revoked or its measurement is disallowed;
//! - so do SP1's, `Sp1TeeVerifier` and `Sp1ZkvmTeeVerifier` against `zkvm_tee_sp1_testkit::model`,
//!   on the same registry and the same seals over SP1 claims.
use alloy_primitives::{Address, B256, Bytes, FixedBytes};
use alloy_sol_types::{SolCall, SolConstructor, SolError, SolEvent, sol};
use k256::ecdsa::{Signature, SigningKey};
use serde_json::Value;
use zkvm_tee_attest::{
    AdmissionError, EvidenceError, NO_EXPIRY, Platform, Policy, Signer, Verifiers,
};
use zkvm_tee_contracts_integration::{
    Anvil, GENERATION, HELLO, KMS_SEALED_GENERATION, PROBE, annotated, artifact, bytes, re_encoded,
};
use zkvm_tee_nitro::{
    NitroVerifier, document,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_registry_model::{InvalidMaxAge, RegisterError, Registry};
use zkvm_tee_risc0::ok_claim_digest;
use zkvm_tee_risc0_testkit::model::{MockRisc0Verifier, TeeVerifier, VerifyError, ZkvmTeeVerifier};
use zkvm_tee_sp1::{ProgramVKey, claim_digest, public_values_digest};
use zkvm_tee_sp1_testkit::model::{
    MockSp1Verifier, TeeVerifier as Sp1TeeModel, VerifyError as Sp1VerifyError,
    ZkvmTeeVerifier as Sp1ZkvmTeeModel,
};
use zkvm_tee_types::{
    Digest, Evidence, Measurement, MeasurementDigest, PeerTimes, PlatformKind, ReceiptError,
    ReportData, TeeReceipt, address,
};

sol! {
    // `ZkvmTeeTrustedRegistrarRegistry`: the abstract registry's interface, and the registrar role.
    contract ZkvmTeeRegistry {
        constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_);
        function ACCEPTS_KMS_SEALED_KEYS() external view returns (bool);
        function POLICY_ROLE() external view returns (bytes32);
        function REGISTRAR_ROLE() external view returns (bytes32);
        function grantRole(bytes32 role, address account) external;
        function allowMeasurement(bytes pcr0, bytes pcr1, bytes pcr2) external returns (bytes32);
        function disallowMeasurement(bytes32 measurement) external;
        function register(bytes document, bytes proof) external returns (address);
        function REVOKER_ROLE() external view returns (bytes32);
        function revoke(address[] signers_) external;
        function setMaxAge(uint64 maxAgeMs_) external;
        function isActive(address signer, uint64 peersOldestMs) external view returns (bool);
        function signers(address signer)
            external view returns (bytes32 measurement, uint64 expiresAtMs, bool revoked);
        event SignerRegistered(
            address indexed signer,
            bytes32 indexed measurement,
            uint64 issuedAtMs,
            bytes document
        );
        error InvalidMaxAge();
        error MeasurementNotAllowed(bytes32 measurement);
        error NoSigner();
        error BindingMismatch();
        error KmsSealedKeyNotAccepted();
        error IssuedInFuture(uint64 issuedAtMs, uint256 nowMs);
        error Expired(uint64 expiresAtMs, uint256 nowMs);
        error AlreadyRegistered(address signer);
        error Revoked(address signer);
    }

    contract Risc0TeeVerifier {
        constructor(address registry_);
        function verify(bytes seal, bytes32 imageId, bytes32 journalDigest) external view;
    }

    contract Risc0ZkvmTeeVerifier {
        constructor(address registry_, address inner_);
        function verify(bytes seal, bytes32 imageId, bytes32 journalDigest) external view;
    }

    contract RiscZeroMockVerifier {
        constructor(bytes4 selector);
        error SelectorMismatch(bytes4 received, bytes4 expected);
        error VerificationFailed();
    }

    contract Sp1TeeVerifier {
        constructor(address registry_);
        function verifyProof(bytes32 programVKey, bytes publicValues, bytes proofBytes)
            external view;
    }

    contract Sp1ZkvmTeeVerifier {
        constructor(address registry_, address inner_);
        function verifyProof(bytes32 programVKey, bytes publicValues, bytes proofBytes)
            external view;
    }

    // `MockSp1Verifier`, zkvm-tee's test verifier; its errors are `RiscZeroMockVerifier`'s.
    contract MockSp1Contract {
        constructor(bytes4 selector);
    }

    library NitroDocument {
        error MalformedDocument(uint8 reason);
    }

    library ZkvmTeeReceipt {
        error SealLength();
        error SealSelector(bytes4 selector);
        error TrailingSeal();
        error InactiveSigner(address signer);
    }

    library ECDSA {
        error ECDSAInvalidSignature();
        error ECDSAInvalidSignatureS(bytes32 s);
    }
}

const MINUTE_MS: u64 = 60_000;
const HOUR_MS: u64 = 60 * MINUTE_MS;
const IMAGE: [u8; 32] = [7; 32];
const JOURNAL_DIGEST: [u8; 32] = [8; 32];
/// The SP1 statement that the enclave signs.
const PROGRAM_VKEY: ProgramVKey = ProgramVKey([3; 32]);
const PUBLIC_VALUES: &[u8] = b"public values";
/// `NitroDocument.Reason.NotNsmEnvelope`; Foundry's `test_RejectsBrokenEnvelopes` pins it.
const NOT_NSM_ENVELOPE: u8 = 1;
/// `NitroDocument.Reason.NoUserData`; Foundry's `test_RejectsPayloadsZkvmTeeCannotRead` pins it.
const NO_USER_DATA: u8 = 24;
/// `NitroDocument.Reason.ReservedArgument`, of an indefinite-length string; Foundry's
/// `test_RejectsBrokenEnvelopes` pins it.
const RESERVED_ARGUMENT: u8 = 28;

/// The registry on a fresh chain, which registers no KMS-sealed key unless [`Deployment::deploy`]
/// says so. The first account deploys and holds every role.
struct Deployment {
    chain: Anvil,
    admin: [u8; 20],
    registry: [u8; 20],
    /// The time of the last block, in seconds.
    now: u64,
}

impl Deployment {
    fn new(now: u64, max_age_ms: u64) -> Self {
        Self::deploy(now, max_age_ms, false)
    }

    fn deploy(now: u64, max_age_ms: u64, accept_kms_sealed_keys: bool) -> Self {
        let chain = Anvil::new();
        let admin = chain.accounts()[0];
        let registry = chain.deploy(
            now,
            admin,
            &artifact(
                "ZkvmTeeTrustedRegistrarRegistry.sol",
                "ZkvmTeeTrustedRegistrarRegistry",
            ),
            &ZkvmTeeRegistry::constructorCall::new((
                Address::from(admin),
                max_age_ms,
                accept_kms_sealed_keys,
            ))
            .abi_encode(),
        );
        let mut deployment = Self {
            chain,
            admin,
            registry,
            now,
        };
        for role in [
            ZkvmTeeRegistry::POLICY_ROLECall {}.abi_encode(),
            ZkvmTeeRegistry::REGISTRAR_ROLECall {}.abi_encode(),
            ZkvmTeeRegistry::REVOKER_ROLECall {}.abi_encode(),
        ] {
            let role = B256::from_slice(&deployment.view(registry, &role));
            deployment.transact(
                registry,
                &ZkvmTeeRegistry::grantRoleCall::new((role, Address::from(admin))).abi_encode(),
            );
        }
        deployment
    }

    fn view(&self, to: [u8; 20], input: &[u8]) -> Vec<u8> {
        self.chain
            .call(self.admin, to, input)
            .expect("view call reverted")
    }

    /// Mine a transaction one second after the last block.
    fn transact(&mut self, to: [u8; 20], input: &[u8]) -> Value {
        self.now += 1;
        self.chain.send_at(self.now, self.admin, Some(to), input)
    }

    /// Mine an empty block at `seconds`, the time of later calls.
    fn advance(&mut self, seconds: u64) {
        assert!(seconds > self.now, "time only moves forward");
        self.now = seconds;
        self.chain.mine_at(seconds);
    }

    /// `revoke(signers)`.
    fn revoke(&mut self, signers: &[[u8; 20]]) {
        let signers = signers.iter().copied().map(Address::from).collect();
        let call = ZkvmTeeRegistry::revokeCall::new((signers,));
        self.transact(self.registry, &call.abi_encode());
    }

    /// Allow `document`'s measurement.
    fn allow(&mut self, document: &[u8]) {
        let [pcr0, pcr1, pcr2] = pcrs(document);
        let call = ZkvmTeeRegistry::allowMeasurementCall::new((
            Bytes::from(pcr0.to_vec()),
            Bytes::from(pcr1.to_vec()),
            Bytes::from(pcr2.to_vec()),
        ));
        self.transact(self.registry, &call.abi_encode());
    }

    fn disallow(&mut self, measurement: MeasurementDigest) {
        let call =
            ZkvmTeeRegistry::disallowMeasurementCall::new((B256::from(*measurement.as_bytes()),));
        self.transact(self.registry, &call.abi_encode());
    }

    /// A registrar's submission: the document, with an empty proof.
    fn register_call(document: &[u8]) -> Vec<u8> {
        ZkvmTeeRegistry::registerCall::new((Bytes::from(document.to_vec()), Bytes::new()))
            .abi_encode()
    }

    /// The registration of `document` at the current time, without committing it: the
    /// registered signer, or the revert data.
    fn try_register(&self, document: &[u8]) -> Result<Vec<u8>, Vec<u8>> {
        self.chain
            .call(self.admin, self.registry, &Self::register_call(document))
    }

    fn signer(&self, signer: [u8; 20]) -> ZkvmTeeRegistry::signersReturn {
        let call = ZkvmTeeRegistry::signersCall::new((Address::from(signer),));
        ZkvmTeeRegistry::signersCall::abi_decode_returns(
            &self.view(self.registry, &call.abi_encode()),
        )
        .unwrap()
    }

    fn is_active(&self, signer: [u8; 20], peers: PeerTimes) -> bool {
        let call =
            ZkvmTeeRegistry::isActiveCall::new((Address::from(signer), peers.oldest_evidence_ms));
        ZkvmTeeRegistry::isActiveCall::abi_decode_returns(
            &self.view(self.registry, &call.abi_encode()),
        )
        .unwrap()
    }

    fn expires_at_ms(&self, signer: [u8; 20]) -> u64 {
        self.signer(signer).expiresAtMs
    }

    fn verify(&self, verifier: [u8; 20], seal: &[u8], journal_digest: [u8; 32]) -> Outcome {
        let call = Risc0TeeVerifier::verifyCall::new((
            Bytes::from(seal.to_vec()),
            B256::from(IMAGE),
            B256::from(journal_digest),
        ));
        Outcome::of_revert(self.chain.call(self.admin, verifier, &call.abi_encode()))
    }

    /// `verifyProof(PROGRAM_VKEY, public_values, proof_bytes)` of an SP1 verifier.
    fn verify_sp1(&self, verifier: [u8; 20], proof_bytes: &[u8], public_values: &[u8]) -> Outcome {
        let call = Sp1TeeVerifier::verifyProofCall::new((
            B256::from(PROGRAM_VKEY.0),
            Bytes::from(public_values.to_vec()),
            Bytes::from(proof_bytes.to_vec()),
        ));
        Outcome::of_revert(self.chain.call(self.admin, verifier, &call.abi_encode()))
    }

    /// `Sp1TeeVerifier`'s outcome for `seal` now, which must be its model's on `model`.
    fn check_sp1_tee(
        &self,
        verifier: [u8; 20],
        model: &Registry,
        name: &str,
        seal: &[u8],
        values: &[u8],
    ) -> Outcome {
        let chain = self.verify_sp1(verifier, seal, values);
        let verifier = Sp1TeeModel { registry: model };
        let result = verifier.verify_proof(PROGRAM_VKEY, values, seal, self.now * 1000);
        assert_eq!(
            chain,
            Outcome::of_sp1_model(&result),
            "Sp1TeeVerifier: {name} at {}",
            self.now
        );
        chain
    }

    /// `Sp1ZkvmTeeVerifier`'s outcome for `seal` and `PUBLIC_VALUES` now, with the mock SP1
    /// verifier, which must be its model's on `model`.
    fn check_sp1_zkvm_tee(
        &self,
        verifier: [u8; 20],
        model: &Registry,
        name: &str,
        seal: &[u8],
    ) -> Outcome {
        let chain = self.verify_sp1(verifier, seal, PUBLIC_VALUES);
        let verifier = Sp1ZkvmTeeModel {
            registry: model,
            inner: MockSp1Verifier { selector: [0; 4] },
        };
        let result = verifier.verify_proof(PROGRAM_VKEY, PUBLIC_VALUES, seal, self.now * 1000);
        assert_eq!(
            chain,
            Outcome::of_sp1_model(&result),
            "Sp1ZkvmTeeVerifier: {name} at {}",
            self.now
        );
        chain
    }
}

/// Both zkVMs' verifiers, deployed only for seal tests, with mock ZK verifiers (selector 0).
struct VerifierContracts {
    tee: [u8; 20],
    zkvm_tee: [u8; 20],
    sp1_tee: [u8; 20],
    sp1_zkvm_tee: [u8; 20],
}

impl VerifierContracts {
    fn new(deployment: &mut Deployment) -> Self {
        let registry = Address::from(deployment.registry);
        let mut deploy = |file, name, constructor: &[u8]| {
            deployment.now += 1;
            deployment.chain.deploy(
                deployment.now,
                deployment.admin,
                &artifact(file, name),
                constructor,
            )
        };
        let tee = deploy(
            "Risc0TeeVerifier.sol",
            "Risc0TeeVerifier",
            &Risc0TeeVerifier::constructorCall::new((registry,)).abi_encode(),
        );
        let mock = deploy(
            "RiscZeroMockVerifier.sol",
            "RiscZeroMockVerifier",
            &RiscZeroMockVerifier::constructorCall::new((FixedBytes([0; 4]),)).abi_encode(),
        );
        let zkvm_tee = deploy(
            "Risc0ZkvmTeeVerifier.sol",
            "Risc0ZkvmTeeVerifier",
            &Risc0ZkvmTeeVerifier::constructorCall::new((registry, Address::from(mock)))
                .abi_encode(),
        );
        let sp1_tee = deploy(
            "Sp1TeeVerifier.sol",
            "Sp1TeeVerifier",
            &Sp1TeeVerifier::constructorCall::new((registry,)).abi_encode(),
        );
        let sp1_mock = deploy(
            "MockSp1Verifier.sol",
            "MockSp1Verifier",
            &MockSp1Contract::constructorCall::new((FixedBytes([0; 4]),)).abi_encode(),
        );
        let sp1_zkvm_tee = deploy(
            "Sp1ZkvmTeeVerifier.sol",
            "Sp1ZkvmTeeVerifier",
            &Sp1ZkvmTeeVerifier::constructorCall::new((registry, Address::from(sp1_mock)))
                .abi_encode(),
        );
        Self {
            tee,
            zkvm_tee,
            sp1_tee,
            sp1_zkvm_tee,
        }
    }
}

fn pcrs(document: &[u8]) -> [[u8; 48]; 3] {
    let pcrs = document::parse(document).unwrap().pcrs;
    [pcrs[&0], pcrs[&1], pcrs[&2]]
}

fn measurement(document: &[u8]) -> Measurement {
    let [pcr0, pcr1, pcr2] = pcrs(document);
    Measurement::Nitro { pcr0, pcr1, pcr2 }
}

fn issued_ms(document: &[u8]) -> u64 {
    document::parse(document).unwrap().timestamp_ms
}

/// Admits `document`'s measurement.
fn nitro_policy(document: &[u8], max_age_ms: u64) -> Policy {
    Policy {
        measurements: [measurement(document).digest()].into(),
        max_age_ms,
        accept_kms_sealed_keys: false,
    }
}

fn admit(policy: &Policy, document: &[u8], now_ms: u64) -> Result<Signer, AdmissionError> {
    let evidence = Evidence {
        kind: PlatformKind::Nitro,
        document: document.to_vec(),
    };
    policy.admit(
        &Verifiers::default().with(NitroVerifier::default()),
        &evidence,
        now_ms,
    )
}

#[test]
fn zkvm_tee_documents_register_as_the_policy_admits_them() {
    // Ten seconds after the document was issued, at a whole second.
    let now = issued_ms(GENERATION) / 1000 + 10;
    let policy = nitro_policy(GENERATION, HOUR_MS);
    let mut deployment = Deployment::new(now - 100, HOUR_MS);
    deployment.allow(GENERATION);
    deployment.advance(now);
    let expected = admit(&policy, GENERATION, (deployment.now + 1) * 1000).unwrap();
    // What a registrar submits after verifying the document offchain.
    let receipt = deployment.transact(deployment.registry, &Deployment::register_call(GENERATION));
    let log = &receipt["logs"][0];
    let topics: Vec<B256> = log["topics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|topic| B256::from_slice(&bytes(topic)))
        .collect();
    let event =
        ZkvmTeeRegistry::SignerRegistered::decode_raw_log(topics, &bytes(&log["data"])).unwrap();
    assert_eq!(event.signer, Address::from(expected.address));
    assert_eq!(
        event.measurement,
        B256::from(*expected.measurement.as_bytes())
    );
    assert_eq!(event.issuedAtMs, expected.issued_at_ms);
    assert_eq!(
        event.document.as_ref(),
        GENERATION,
        "the document is emitted as submitted"
    );

    let stored = deployment.signer(expected.address);
    assert_eq!(
        (stored.expiresAtMs, stored.revoked, stored.measurement),
        (
            expected.expires_at_ms,
            false,
            B256::from(*expected.measurement.as_bytes())
        )
    );
    assert!(deployment.is_active(expected.address, PeerTimes::NONE));

    // A key registers once: the same document again is refused, as in the Rust model.
    let revert = deployment.try_register(GENERATION).unwrap_err();
    assert_eq!(
        ZkvmTeeRegistry::AlreadyRegistered::abi_decode(&revert)
            .unwrap()
            .signer,
        Address::from(expected.address)
    );
    let mut model =
        Registry::new(policy, Verifiers::default().with(NitroVerifier::default())).unwrap();
    let evidence = Evidence {
        kind: PlatformKind::Nitro,
        document: GENERATION.to_vec(),
    };
    assert_eq!(
        model.register(&evidence, deployment.now * 1000),
        Ok(expected.address)
    );
    assert_eq!(
        model.register(&evidence, deployment.now * 1000),
        Err(RegisterError::AlreadyRegistered(expected.address))
    );
}

#[test]
fn zkvm_tee_documents_are_refused_as_the_policy_refuses_them() {
    let issued = issued_ms(GENERATION);
    let mut deployment = Deployment::new(issued / 1000 - 600, 5_000);
    let pcrs = pcrs(GENERATION);
    let digest = measurement(GENERATION).digest();
    let policy = nitro_policy(GENERATION, 5_000);

    // Within the leaf certificate's validity, but a minute before the document was issued.
    deployment.advance(issued / 1000 - 60);
    let now_ms = deployment.now * 1000;
    let revert = deployment.try_register(GENERATION).unwrap_err();
    assert_eq!(
        ZkvmTeeRegistry::MeasurementNotAllowed::abi_decode(&revert)
            .unwrap()
            .measurement,
        B256::from(digest.0)
    );
    let unlisted = Policy {
        measurements: [].into(),
        ..policy.clone()
    };
    assert_eq!(
        admit(&unlisted, GENERATION, now_ms),
        Err(AdmissionError::Measurement(digest))
    );

    let call = ZkvmTeeRegistry::allowMeasurementCall::new((
        Bytes::from(pcrs[0].to_vec()),
        Bytes::from(pcrs[1].to_vec()),
        Bytes::from(pcrs[2].to_vec()),
    ));
    deployment.transact(deployment.registry, &call.abi_encode());
    deployment.advance(issued / 1000 - 60 + 2);
    let now_ms = deployment.now * 1000;
    let revert = deployment.try_register(GENERATION).unwrap_err();
    let future = ZkvmTeeRegistry::IssuedInFuture::abi_decode(&revert).unwrap();
    assert_eq!(
        (future.issuedAtMs, future.nowMs),
        (issued, now_ms.try_into().unwrap())
    );
    assert_eq!(
        admit(&policy, GENERATION, now_ms),
        Err(AdmissionError::Future {
            issued_at_ms: issued,
            now_ms
        })
    );

    // A minute after the document was issued; the policy admits its key for five seconds.
    deployment.advance(issued / 1000 + 60);
    let now_ms = deployment.now * 1000;
    let revert = deployment.try_register(GENERATION).unwrap_err();
    let expired = ZkvmTeeRegistry::Expired::abi_decode(&revert).unwrap();
    assert_eq!(
        (expired.expiresAtMs, expired.nowMs),
        (issued + 5_000, now_ms.try_into().unwrap())
    );
    assert_eq!(
        admit(&policy, GENERATION, now_ms),
        Err(AdmissionError::Expired {
            expires_at_ms: issued + 5_000,
            now_ms
        })
    );
}

#[test]
fn only_the_address_after_the_kind_registers_as_the_policy_admits_it() {
    let issued_ms = issued_ms(HELLO);
    let platform = SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-contracts-integration"),
        Clock::manual(issued_ms),
    );
    let (signer, other) = ([7; 20], [8; 20]);
    let now = issued_ms / 1000 + 10;
    let mut deployment = Deployment::new(now - 100, HOUR_MS);
    let policy = Policy {
        measurements: [platform.measurement().unwrap().digest()].into(),
        max_age_ms: HOUR_MS,
        accept_kms_sealed_keys: false,
    };
    let verifiers = Verifiers::default().with(NitroVerifier::simulated());
    // The signer is the address after the kind, whatever the document's key field holds.
    let key_document = platform
        .attest(&ReportData::key_document(signer), &other)
        .unwrap();
    deployment.allow(&key_document.document);
    deployment.advance(now);
    let registered = deployment.try_register(&key_document.document).unwrap();
    assert_eq!(&registered[12..], &signer[..]);
    assert_eq!(
        policy
            .admit(&verifiers, &key_document, now * 1000)
            .map(|admitted| admitted.address),
        Ok(signer)
    );

    let rsa = [0x30; 294];
    let no_signer = (
        ZkvmTeeRegistry::NoSigner::SELECTOR,
        AdmissionError::NoSigner,
    );
    let binding = (
        ZkvmTeeRegistry::BindingMismatch::SELECTOR,
        AdmissionError::Binding,
    );
    // Refused for the signer: a key document's kind with the zero address, which no signature
    // recovers, with no address, though the key field holds one, or with a byte fewer or more.
    // Refused for the kind, which comes first: another kind with an address, a claim document and
    // a KMS request's.
    let key_document = ReportData::key_document(signer).0;
    for (report_data, key_field, (selector, refusal)) in [
        (
            ReportData::key_document([0; 20]),
            &[][..],
            no_signer.clone(),
        ),
        (
            ReportData(vec![ReportData::KEY_DOCUMENT]),
            &signer[..],
            no_signer.clone(),
        ),
        (
            ReportData(key_document[..20].to_vec()),
            &[][..],
            no_signer.clone(),
        ),
        (
            ReportData([&key_document[..], &[0]].concat()),
            &[][..],
            no_signer,
        ),
        (
            ReportData([&[ReportData::CLAIM_DOCUMENT][..], &signer].concat()),
            &[][..],
            binding.clone(),
        ),
        (
            ReportData::claim(&Digest::ZERO, PeerTimes::NONE),
            &[][..],
            binding.clone(),
        ),
        (ReportData::kms_request(), &rsa[..], binding),
    ] {
        let evidence = platform.attest(&report_data, key_field).unwrap();
        assert_eq!(
            deployment.try_register(&evidence.document),
            Err(selector.to_vec())
        );
        assert_eq!(
            policy.admit(&verifiers, &evidence, now * 1000),
            Err(refusal)
        );
    }
}

#[test]
fn kms_sealed_key_fixture_registers_as_the_policy_admits_it() {
    // Ten seconds after the document was issued, at a whole second.
    let now = issued_ms(KMS_SEALED_GENERATION) / 1000 + 10;
    for accept_kms_sealed_keys in [false, true] {
        let policy = Policy {
            accept_kms_sealed_keys,
            ..nitro_policy(KMS_SEALED_GENERATION, HOUR_MS)
        };
        let mut deployment = Deployment::deploy(now - 100, HOUR_MS, accept_kms_sealed_keys);
        deployment.allow(KMS_SEALED_GENERATION);
        deployment.advance(now);
        let admitted = admit(&policy, KMS_SEALED_GENERATION, deployment.now * 1000);
        let registered = deployment.try_register(KMS_SEALED_GENERATION);
        if accept_kms_sealed_keys {
            let admitted = admitted.unwrap();
            assert!(admitted.kms_sealed);
            assert_eq!(&registered.unwrap()[12..], &admitted.address[..]);
        } else {
            assert_eq!(
                registered,
                Err(ZkvmTeeRegistry::KmsSealedKeyNotAccepted::SELECTOR.to_vec())
            );
            assert_eq!(admitted, Err(AdmissionError::KmsSealedKey));
        }
    }
}

/// The registry checks the image before checking whether it accepts KMS-sealed keys.
#[test]
fn measurement_check_precedes_kms_sealed_key_policy() {
    let issued_ms = issued_ms(HELLO);
    let platform = SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-contracts-integration"),
        Clock::manual(issued_ms),
    );
    let measurement = platform.measurement().unwrap().digest();
    let now = issued_ms / 1000 + 10;
    let verifiers = Verifiers::default().with(NitroVerifier::simulated());
    let sealed = platform
        .attest(&ReportData::kms_sealed_key_document([7; 20]), &[])
        .unwrap();
    for accept_kms_sealed_keys in [false, true] {
        let mut deployment = Deployment::deploy(now - 100, HOUR_MS, accept_kms_sealed_keys);
        deployment.advance(now);
        let revert = deployment.try_register(&sealed.document).unwrap_err();
        let refused = ZkvmTeeRegistry::MeasurementNotAllowed::abi_decode(&revert).unwrap();
        assert_eq!(refused.measurement, B256::from(measurement.0));
        let policy = Policy {
            measurements: [].into(),
            max_age_ms: HOUR_MS,
            accept_kms_sealed_keys,
        };
        assert_eq!(
            policy.admit(&verifiers, &sealed, now * 1000),
            Err(AdmissionError::Measurement(measurement))
        );
    }
}

#[test]
fn kms_sealed_keys_register_as_the_policy_admits_them() {
    let issued_ms = issued_ms(HELLO);
    let platform = SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-contracts-integration"),
        Clock::manual(issued_ms),
    );
    let (signer, other) = ([7; 20], [8; 20]);
    let now = issued_ms / 1000 + 10;
    let verifiers = Verifiers::default().with(NitroVerifier::simulated());
    let sealed = platform
        .attest(&ReportData::kms_sealed_key_document(signer), &[])
        .unwrap();
    let unsealed = platform
        .attest(&ReportData::key_document(other), &[])
        .unwrap();
    let no_signer = platform
        .attest(&ReportData::kms_sealed_key_document([0; 20]), &[])
        .unwrap();
    // A KMS-sealed key's document must contain the 20-byte signing address after the kind byte.
    let no_address = platform
        .attest(
            &ReportData([&[ReportData::KMS_SEALED_KEY_DOCUMENT][..], &[1; 40]].concat()),
            &[],
        )
        .unwrap();
    // Issued an hour after the others.
    platform.advance(HOUR_MS);
    let later = platform
        .attest(&ReportData::kms_sealed_key_document(signer), &[])
        .unwrap();
    let selector = |revert: Result<Vec<u8>, Vec<u8>>| revert.unwrap_err()[..4].to_vec();
    for accept_kms_sealed_keys in [false, true] {
        let mut deployment = Deployment::deploy(now - 100, HOUR_MS, accept_kms_sealed_keys);
        let accepts = ZkvmTeeRegistry::ACCEPTS_KMS_SEALED_KEYSCall {}.abi_encode();
        let accepts = ZkvmTeeRegistry::ACCEPTS_KMS_SEALED_KEYSCall::abi_decode_returns(
            &deployment.view(deployment.registry, &accepts),
        )
        .unwrap();
        assert_eq!(accepts, accept_kms_sealed_keys);
        let policy = Policy {
            measurements: [platform.measurement().unwrap().digest()].into(),
            max_age_ms: HOUR_MS,
            accept_kms_sealed_keys,
        };
        deployment.allow(&sealed.document);
        deployment.advance(now);
        let admits = |evidence: &Evidence| policy.admit(&verifiers, evidence, now * 1000);
        // A key that stays in its enclave registers either way.
        let registered = deployment.try_register(&unsealed.document).unwrap();
        assert_eq!(&registered[12..], &other[..]);
        let admitted = admits(&unsealed).unwrap();
        assert_eq!((admitted.address, admitted.kms_sealed), (other, false));
        // The signer is checked first, and the time last.
        for evidence in [&no_signer, &no_address] {
            assert_eq!(
                selector(deployment.try_register(&evidence.document)),
                ZkvmTeeRegistry::NoSigner::SELECTOR
            );
            assert_eq!(admits(evidence), Err(AdmissionError::NoSigner));
        }
        if accept_kms_sealed_keys {
            let registered = deployment.try_register(&sealed.document).unwrap();
            assert_eq!(&registered[12..], &signer[..]);
            let admitted = admits(&sealed).unwrap();
            assert_eq!((admitted.address, admitted.kms_sealed), (signer, true));
            assert_eq!(
                selector(deployment.try_register(&later.document)),
                ZkvmTeeRegistry::IssuedInFuture::SELECTOR
            );
            assert!(matches!(admits(&later), Err(AdmissionError::Future { .. })));
        } else {
            for evidence in [&sealed, &later] {
                assert_eq!(
                    selector(deployment.try_register(&evidence.document)),
                    ZkvmTeeRegistry::KmsSealedKeyNotAccepted::SELECTOR
                );
                assert_eq!(admits(evidence), Err(AdmissionError::KmsSealedKey));
            }
        }
    }
}

#[test]
fn registry_and_policy_reject_missing_report_data() {
    let issued = issued_ms(PROBE);
    let mut deployment = Deployment::new(issued / 1000 - 100, HOUR_MS);
    deployment.allow(PROBE);
    deployment.advance(issued / 1000 + 10);
    let revert = deployment.try_register(PROBE).unwrap_err();
    assert_eq!(
        NitroDocument::MalformedDocument::abi_decode(&revert)
            .unwrap()
            .reason,
        NO_USER_DATA
    );
    assert_eq!(
        admit(&nitro_policy(PROBE, HOUR_MS), PROBE, deployment.now * 1000),
        Err(AdmissionError::Evidence(EvidenceError::Format(
            "`user_data` is missing".into()
        )))
    );
}

#[test]
fn documents_of_protocol_2_are_refused_as_the_policy_refuses_them() {
    // HELLO's report data is 64 bytes, a key binding and a challenge, whose first byte is not a
    // zkvm-tee kind.
    let issued = issued_ms(HELLO);
    let mut deployment = Deployment::new(issued / 1000 - 100, HOUR_MS);
    deployment.allow(HELLO);
    deployment.advance(issued / 1000 + 10);
    let revert = deployment.try_register(HELLO).unwrap_err();
    ZkvmTeeRegistry::BindingMismatch::abi_decode(&revert).unwrap();
    assert_eq!(
        admit(&nitro_policy(HELLO, HOUR_MS), HELLO, deployment.now * 1000),
        Err(AdmissionError::Binding)
    );
}

#[test]
fn only_the_envelope_the_nsm_writes_registers() {
    // Something in the unprotected header, which is not signed; the tag 18, which AWS's
    // specification allows, changes nothing.
    let issued = issued_ms(GENERATION);
    let policy = nitro_policy(GENERATION, HOUR_MS);
    let mut deployment = Deployment::new(issued / 1000 - 100, HOUR_MS);
    deployment.allow(GENERATION);
    deployment.advance(issued / 1000 + 10);
    let now_ms = deployment.now * 1000;
    let annotated = annotated(GENERATION);
    let revert = deployment.try_register(&annotated).unwrap_err();
    assert_eq!(
        NitroDocument::MalformedDocument::abi_decode(&revert)
            .unwrap()
            .reason,
        NOT_NSM_ENVELOPE
    );
    assert!(matches!(
        admit(&policy, &annotated, now_ms),
        Err(AdmissionError::Evidence(EvidenceError::Format(error))) if error.contains("envelope")
    ));
    let tagged = [&[0xd2], GENERATION].concat();
    let signer = deployment.try_register(&tagged).unwrap();
    assert_eq!(
        &signer[12..],
        &admit(&policy, &tagged, now_ms).unwrap().address[..]
    );

    // The payload or the signature with its length in more bytes than needed, or of an indefinite
    // length: the same CBOR, which registers in neither.
    let reasons = [
        NOT_NSM_ENVELOPE,
        NOT_NSM_ENVELOPE,
        RESERVED_ARGUMENT,
        RESERVED_ARGUMENT,
    ];
    for (document, reason) in re_encoded(GENERATION).iter().zip(reasons) {
        let revert = deployment.try_register(document).unwrap_err();
        assert_eq!(
            NitroDocument::MalformedDocument::abi_decode(&revert)
                .unwrap()
                .reason,
            reason
        );
        assert!(matches!(
            admit(&policy, document, now_ms),
            Err(AdmissionError::Evidence(EvidenceError::Format(error))) if error.contains("envelope")
        ));
    }
}

/// What a verifier decided, comparable between the Rust models and the contracts.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    Accepted,
    SealLength,
    Selector,
    /// Not a valid signature, or `v` is not 27 or 28.
    Signature,
    HighS,
    TrailingSeal,
    InactiveSigner([u8; 20]),
    /// The zkVM's factor refused its seal.
    Inner,
}

impl Outcome {
    fn of_seal(error: ReceiptError) -> Self {
        match error {
            ReceiptError::SealLength => Self::SealLength,
            ReceiptError::Selector => Self::Selector,
            ReceiptError::Signature | ReceiptError::RecoveryId => Self::Signature,
            ReceiptError::HighS => Self::HighS,
        }
    }

    fn of_model(result: &Result<[u8; 20], VerifyError>) -> Self {
        match result {
            Ok(_) => Self::Accepted,
            Err(VerifyError::Seal(error)) => Self::of_seal(*error),
            Err(VerifyError::TrailingSeal) => Self::TrailingSeal,
            Err(VerifyError::InactiveSigner(signer)) => Self::InactiveSigner(*signer),
            Err(VerifyError::Inner(_)) => Self::Inner,
        }
    }

    fn of_sp1_model(result: &Result<[u8; 20], Sp1VerifyError>) -> Self {
        match result {
            Ok(_) => Self::Accepted,
            Err(Sp1VerifyError::Seal(error)) => Self::of_seal(*error),
            Err(Sp1VerifyError::TrailingSeal) => Self::TrailingSeal,
            Err(Sp1VerifyError::InactiveSigner(signer)) => Self::InactiveSigner(*signer),
            Err(Sp1VerifyError::Inner(_)) => Self::Inner,
        }
    }

    fn of_revert(result: Result<Vec<u8>, Vec<u8>>) -> Self {
        let Err(revert) = result else {
            return Self::Accepted;
        };
        if ZkvmTeeReceipt::SealLength::abi_decode(&revert).is_ok() {
            Self::SealLength
        } else if ZkvmTeeReceipt::SealSelector::abi_decode(&revert).is_ok() {
            Self::Selector
        } else if ECDSA::ECDSAInvalidSignature::abi_decode(&revert).is_ok() {
            Self::Signature
        } else if ECDSA::ECDSAInvalidSignatureS::abi_decode(&revert).is_ok() {
            Self::HighS
        } else if ZkvmTeeReceipt::TrailingSeal::abi_decode(&revert).is_ok() {
            Self::TrailingSeal
        } else if let Ok(error) = ZkvmTeeReceipt::InactiveSigner::abi_decode(&revert) {
            Self::InactiveSigner(error.signer.into())
        } else if revert.is_empty()
            || RiscZeroMockVerifier::VerificationFailed::abi_decode(&revert).is_ok()
            || RiscZeroMockVerifier::SelectorMismatch::abi_decode(&revert).is_ok()
        {
            Self::Inner
        } else {
            panic!("unexpected revert data {revert:02x?}")
        }
    }
}

/// One enclave key, registered with the same simulated Nitro document on chain, by the registrar,
/// and in the Rust model, which verifies it under the simulation root: with the same issue time,
/// key lifetime `k` and expiry.
struct Registered {
    deployment: Deployment,
    verifiers: VerifierContracts,
    model: Registry,
    issued_ms: u64,
    evidence: Evidence,
}

fn register_everywhere(enclave: &SigningKey, k: u64) -> Registered {
    let signer = address(enclave.verifying_key());
    let issued_ms = issued_ms(HELLO);
    let platform = SimulatedNsm::new(
        SimulatedNsm::pcrs("zkvm-tee-contracts-integration"),
        Clock::manual(issued_ms),
    );
    let evidence = platform
        .attest(&ReportData::key_document(signer), &[])
        .unwrap();

    // On chain: the registrar submits the document.
    let now = issued_ms / 1000 + 10;
    let mut deployment = Deployment::new(now - 100, k);
    let verifiers = VerifierContracts::new(&mut deployment);
    deployment.allow(&evidence.document);
    deployment.advance(now);
    deployment.transact(
        deployment.registry,
        &Deployment::register_call(&evidence.document),
    );

    // In the Rust model.
    let policy = Policy {
        measurements: [platform.measurement().unwrap().digest()].into(),
        max_age_ms: k,
        accept_kms_sealed_keys: false,
    };
    let mut model = Registry::new(
        policy,
        Verifiers::default().with(NitroVerifier::simulated()),
    )
    .unwrap();
    assert_eq!(model.register(&evidence, now * 1000), Ok(signer));
    assert!(deployment.is_active(signer, PeerTimes::NONE));
    assert_eq!(
        model.signer(&signer).map(|known| known.expires_at_ms),
        Some(deployment.expires_at_ms(signer))
    );
    assert_eq!(
        deployment.signer(signer).measurement,
        B256::from(*model.signer(&signer).unwrap().measurement.as_bytes())
    );
    Registered {
        deployment,
        verifiers,
        model,
        issued_ms,
        evidence,
    }
}

/// `seal` with the signature changed by `edit`.
fn resigned(seal: &[u8], edit: impl FnOnce(&mut [u8; 65])) -> Vec<u8> {
    let mut signature: [u8; 65] = seal[12..77].try_into().unwrap();
    edit(&mut signature);
    [&seal[..12], &signature[..], &seal[77..]].concat()
}

/// The same signature in high-S form: `(r, n - s)` with the other recovery byte.
fn high_s(seal: &[u8]) -> Vec<u8> {
    resigned(seal, |signature| {
        let (r, s) = Signature::from_slice(&signature[..64])
            .unwrap()
            .split_scalars();
        let high = Signature::from_scalars(r, -*s).unwrap();
        signature[..64].copy_from_slice(&high.to_bytes());
        signature[64] = 55 - signature[64];
    })
}

/// The SP1 claim of `PROGRAM_VKEY` and `public_values`.
fn sp1_claim(public_values: &[u8]) -> Digest {
    claim_digest(PROGRAM_VKEY, public_values_digest(public_values))
}

/// TEE-only seals, each with the statement to verify it for (a journal digest, or SP1 public
/// values): one the enclave signed for `claim`, which states `statement`, one breaking each rule,
/// and the same seal for `other`.
fn tee_cases<S: Copy>(
    enclave: &SigningKey,
    stranger: &SigningKey,
    claim: Digest,
    [statement, other]: [S; 2],
) -> Vec<(&'static str, Vec<u8>, S)> {
    let valid = TeeReceipt::sign(enclave, claim, PeerTimes::NONE).seal(&[]);
    let mut selector = valid.clone();
    selector[0] ^= 1;
    vec![
        ("valid", valid.clone(), statement),
        ("short", valid[..76].to_vec(), statement),
        ("selector", selector, statement),
        ("trailing", [&valid[..], &[0]].concat(), statement),
        ("high S", high_s(&valid), statement),
        ("v = 29", resigned(&valid, |sig| sig[64] = 29), statement),
        ("zero", resigned(&valid, |sig| sig[..64].fill(0)), statement),
        (
            "stranger",
            TeeReceipt::sign(stranger, claim, PeerTimes::NONE).seal(&[]),
            statement,
        ),
        ("other statement", valid, other),
    ]
}

/// The same cases, plus a signed peer time, its expiry and an attempt to remove it.
fn tee_cases_with_peers<S: Copy>(
    enclave: &SigningKey,
    stranger: &SigningKey,
    claim: Digest,
    [peers, stale]: [PeerTimes; 2],
    statements: [S; 2],
) -> Vec<(&'static str, Vec<u8>, S)> {
    let mut cases = tee_cases(enclave, stranger, claim, statements);
    let statement = statements[0];
    let peer_seal = TeeReceipt::sign(enclave, claim, peers).seal(&[]);
    cases.extend([
        ("peers", peer_seal.clone(), statement),
        (
            "stale peers",
            TeeReceipt::sign(enclave, claim, stale).seal(&[]),
            statement,
        ),
        // The peer time is signed: claiming no peers recovers another address.
        (
            "rejuvenated",
            [
                &peer_seal[..4],
                &PeerTimes::NONE.to_be_bytes(),
                &peer_seal[12..],
            ]
            .concat(),
            statement,
        ),
    ]);
    cases
}

/// Seals for a zkvm-tee verifier: a TEE seal for `claim`, then a ZK proof. Of the mock ZK
/// verifier's (selector 0) proofs, `inner` shows the claim's statement, `other` another statement,
/// and `foreign` is for another verifier.
fn zkvm_tee_cases(
    enclave: &SigningKey,
    stranger: &SigningKey,
    claim: Digest,
    [inner, other, foreign]: [&[u8]; 3],
    peers: PeerTimes,
) -> Vec<(&'static str, Vec<u8>)> {
    let tee = TeeReceipt::sign(enclave, claim, PeerTimes::NONE).seal(&[]);
    vec![
        ("both", [&tee[..], inner].concat()),
        ("TEE only", tee.clone()),
        ("inner of another statement", [&tee[..], other].concat()),
        ("inner for another verifier", [&tee[..], foreign].concat()),
        (
            "stranger",
            [
                &TeeReceipt::sign(stranger, claim, PeerTimes::NONE).seal(&[])[..],
                inner,
            ]
            .concat(),
        ),
        ("high S", [&high_s(&tee)[..], inner].concat()),
        (
            "peers",
            [
                &TeeReceipt::sign(enclave, claim, peers).seal(&[])[..],
                inner,
            ]
            .concat(),
        ),
    ]
}

/// The zkvm-tee verifiers' cases of each zkVM, for its mock ZK verifier.
fn risc0_zkvm_tee_cases(
    enclave: &SigningKey,
    stranger: &SigningKey,
    peers: PeerTimes,
) -> Vec<(&'static str, Vec<u8>)> {
    let inner = MockRisc0Verifier { selector: [0; 4] };
    let claim = ok_claim_digest(Digest::from(IMAGE), Digest::from(JOURNAL_DIGEST));
    let other = ok_claim_digest(Digest::from(IMAGE), Digest::from([9; 32]));
    let foreign = [&[1, 0, 0, 0][..], claim.as_bytes()].concat();
    let proofs = [&inner.seal(&claim)[..], &inner.seal(&other), &foreign];
    zkvm_tee_cases(enclave, stranger, claim, proofs, peers)
}

fn sp1_zkvm_tee_cases(
    enclave: &SigningKey,
    stranger: &SigningKey,
    peers: PeerTimes,
) -> Vec<(&'static str, Vec<u8>)> {
    let inner = MockSp1Verifier { selector: [0; 4] };
    let proof = inner.proof(PROGRAM_VKEY, PUBLIC_VALUES);
    let other = inner.proof(PROGRAM_VKEY, b"other public values");
    let foreign = [&[1, 0, 0, 0][..], &proof[4..]].concat();
    let proofs = [&proof[..], &other, &foreign];
    zkvm_tee_cases(enclave, stranger, sp1_claim(PUBLIC_VALUES), proofs, peers)
}

/// TEE-only seals of each zkVM's claim.
fn risc0_tee_cases(
    enclave: &SigningKey,
    stranger: &SigningKey,
    times: [PeerTimes; 2],
) -> Vec<(&'static str, Vec<u8>, [u8; 32])> {
    let claim = ok_claim_digest(Digest::from(IMAGE), Digest::from(JOURNAL_DIGEST));
    tee_cases_with_peers(enclave, stranger, claim, times, [JOURNAL_DIGEST, [9; 32]])
}

fn sp1_tee_cases(
    enclave: &SigningKey,
    stranger: &SigningKey,
    times: [PeerTimes; 2],
) -> Vec<(&'static str, Vec<u8>, &'static [u8])> {
    let claim = sp1_claim(PUBLIC_VALUES);
    let statements = [PUBLIC_VALUES, b"other public values"];
    tee_cases_with_peers(enclave, stranger, claim, times, statements)
}

#[test]
fn seals_are_verified_as_the_rust_verifiers_verify_them() {
    let enclave = SigningKey::from_bytes(&[7; 32].into()).unwrap();
    let stranger = SigningKey::from_bytes(&[8; 32].into()).unwrap();
    let Registered {
        mut deployment,
        verifiers,
        model,
        issued_ms,
        ..
    } = register_everywhere(&enclave, HOUR_MS);
    // Peer evidence ten minutes older than the key's, and older than the key lifetime.
    let issued = |oldest_evidence_ms| PeerTimes { oldest_evidence_ms };
    let times = [
        issued(issued_ms - 10 * MINUTE_MS),
        issued(issued_ms - HOUR_MS),
    ];
    let tee_cases = risc0_tee_cases(&enclave, &stranger, times);
    let zkvm_tee_cases = risc0_zkvm_tee_cases(&enclave, &stranger, times[0]);
    let sp1_tee_cases = sp1_tee_cases(&enclave, &stranger, times);
    let sp1_zkvm_tee_cases = sp1_zkvm_tee_cases(&enclave, &stranger, times[0]);
    let tee = TeeVerifier { registry: &model };
    let zkvm_tee = ZkvmTeeVerifier {
        registry: &model,
        inner: MockRisc0Verifier { selector: [0; 4] },
    };
    let image = Digest::from(IMAGE);
    let mut kinds = std::collections::HashSet::new();
    let mut sp1_kinds = std::collections::HashSet::new();
    let mut peers = Vec::new();
    let mut sp1_peers = Vec::new();

    // While the key and the peer evidence are fresh, once only the key is, and after both.
    for at in [
        deployment.now + 10,
        (issued_ms + 55 * MINUTE_MS) / 1000,
        (issued_ms + HOUR_MS) / 1000 + 10,
    ] {
        deployment.advance(at);
        let now_ms = at * 1000;
        for (name, seal, journal) in &tee_cases {
            let model = Outcome::of_model(&tee.verify(seal, image, Digest::from(*journal), now_ms));
            let chain = deployment.verify(verifiers.tee, seal, *journal);
            assert_eq!(chain, model, "Risc0TeeVerifier: {name} at {at}");
            kinds.insert(std::mem::discriminant(&chain));
            if ["valid", "peers", "stale peers"].contains(name) {
                peers.push((*name, chain));
            }
        }
        for (name, seal) in &zkvm_tee_cases {
            let model = Outcome::of_model(&zkvm_tee.verify(
                seal,
                image,
                Digest::from(JOURNAL_DIGEST),
                now_ms,
            ));
            let chain = deployment.verify(verifiers.zkvm_tee, seal, JOURNAL_DIGEST);
            assert_eq!(chain, model, "Risc0ZkvmTeeVerifier: {name} at {at}");
            kinds.insert(std::mem::discriminant(&chain));
        }
        for (name, seal, values) in &sp1_tee_cases {
            let chain = deployment.check_sp1_tee(verifiers.sp1_tee, &model, name, seal, values);
            sp1_kinds.insert(std::mem::discriminant(&chain));
            if ["valid", "peers", "stale peers"].contains(name) {
                sp1_peers.push((*name, chain));
            }
        }
        for (name, seal) in &sp1_zkvm_tee_cases {
            let chain = deployment.check_sp1_zkvm_tee(verifiers.sp1_zkvm_tee, &model, name, seal);
            sp1_kinds.insert(std::mem::discriminant(&chain));
        }
    }
    // Acceptance and all seven kinds of refusal came up, for each zkVM.
    assert_eq!(kinds.len(), 8);
    assert_eq!(sp1_kinds.len(), 8);
    // SP1's verifiers follow the same peer time.
    assert_eq!(sp1_peers, peers);
    // A receipt is as fresh as the oldest evidence it relies on.
    let inactive = Outcome::InactiveSigner(address(enclave.verifying_key()));
    let accepted = Outcome::Accepted;
    assert_eq!(
        peers,
        [
            ("valid", accepted.clone()),
            ("peers", accepted.clone()),
            ("stale peers", inactive.clone()),
            ("valid", accepted),
            ("peers", inactive.clone()),
            ("stale peers", inactive.clone()),
            ("valid", inactive.clone()),
            ("peers", inactive.clone()),
            ("stale peers", inactive),
        ]
    );
}

#[test]
fn seals_stay_valid_without_expiry_as_in_the_rust_verifiers() {
    let enclave = SigningKey::from_bytes(&[7; 32].into()).unwrap();
    let stranger = SigningKey::from_bytes(&[8; 32].into()).unwrap();
    let Registered {
        mut deployment,
        verifiers,
        mut model,
        issued_ms,
        ..
    } = register_everywhere(&enclave, NO_EXPIRY);
    let signer = address(enclave.verifying_key());
    assert_eq!(deployment.expires_at_ms(signer), NO_EXPIRY);
    // Peer evidence of any age is accepted.
    let times = [
        PeerTimes {
            oldest_evidence_ms: issued_ms,
        },
        PeerTimes {
            oldest_evidence_ms: 0,
        },
    ];
    let cases = risc0_tee_cases(&enclave, &stranger, times);
    let sp1_cases = sp1_tee_cases(&enclave, &stranger, times);
    let tee = TeeVerifier { registry: &model };
    let image = Digest::from(IMAGE);
    let mut outcomes = Vec::new();
    let mut sp1_outcomes = Vec::new();
    // The key's seals of the statement, whose verdicts depend on its age, at once and long after
    // the certificates of every document expired. The other seals never reach the key:
    // `seals_are_verified_as_the_rust_verifiers_verify_them` verifies them.
    let aging = ["valid", "peers", "stale peers"];
    for at in [deployment.now + 10, issued_ms / 1000 + 10 * 365 * 86_400] {
        deployment.advance(at);
        for (name, seal, journal) in cases.iter().filter(|(name, ..)| aging.contains(name)) {
            let expected =
                Outcome::of_model(&tee.verify(seal, image, Digest::from(*journal), at * 1000));
            let chain = deployment.verify(verifiers.tee, seal, *journal);
            assert_eq!(chain, expected, "Risc0TeeVerifier: {name} at {at}");
            outcomes.push((*name, chain));
        }
        for (name, seal, values) in sp1_cases.iter().filter(|(name, ..)| aging.contains(name)) {
            let chain = deployment.check_sp1_tee(verifiers.sp1_tee, &model, name, seal, values);
            sp1_outcomes.push((*name, chain));
        }
    }
    assert_eq!(sp1_outcomes, outcomes);
    assert_eq!(outcomes.len(), 6);
    assert!(
        outcomes
            .iter()
            .all(|(_, chain)| *chain == Outcome::Accepted)
    );

    // Neither takes a key lifetime of zero, which would expire every key as it registers.
    let zero = ZkvmTeeRegistry::setMaxAgeCall::new((0,)).abi_encode();
    let revert = deployment
        .chain
        .call(deployment.admin, deployment.registry, &zero)
        .unwrap_err();
    ZkvmTeeRegistry::InvalidMaxAge::abi_decode(&revert).unwrap();
    assert_eq!(model.set_max_age(0), Err(InvalidMaxAge));
}

#[test]
fn revoking_a_key_stops_every_seal_as_in_the_rust_verifiers() {
    let enclave = SigningKey::from_bytes(&[7; 32].into()).unwrap();
    let Registered {
        mut deployment,
        verifiers,
        mut model,
        evidence,
        ..
    } = register_everywhere(&enclave, HOUR_MS);
    // The key's seals of each zkVM's statement. The other seals never reach the key:
    // `seals_are_verified_as_the_rust_verifiers_verify_them` verifies them.
    let valid = TeeReceipt::sign(
        &enclave,
        ok_claim_digest(IMAGE.into(), JOURNAL_DIGEST.into()),
        PeerTimes::NONE,
    )
    .seal(&[]);
    let sp1_valid = TeeReceipt::sign(&enclave, sp1_claim(PUBLIC_VALUES), PeerTimes::NONE).seal(&[]);
    let image = Digest::from(IMAGE);
    let journal = Digest::from(JOURNAL_DIGEST);
    let now_ms = (deployment.now + 1) * 1000;
    let before = TeeVerifier { registry: &model }.verify(&valid, image, journal, now_ms);
    assert_eq!(
        deployment.verify(verifiers.tee, &valid, JOURNAL_DIGEST),
        Outcome::of_model(&before)
    );
    assert_eq!(Outcome::of_model(&before), Outcome::Accepted);
    assert_eq!(
        deployment.check_sp1_tee(
            verifiers.sp1_tee,
            &model,
            "valid",
            &sp1_valid,
            PUBLIC_VALUES
        ),
        Outcome::Accepted
    );

    let signer = address(enclave.verifying_key());
    deployment.revoke(&[signer]);
    model.revoke(&[signer]);
    let now_ms = deployment.now * 1000;
    let after = TeeVerifier { registry: &model }.verify(&valid, image, journal, now_ms);
    let chain = deployment.verify(verifiers.tee, &valid, JOURNAL_DIGEST);
    assert_eq!(chain, Outcome::of_model(&after));
    assert_ne!(chain, Outcome::Accepted);
    assert_ne!(
        deployment.check_sp1_tee(
            verifiers.sp1_tee,
            &model,
            "valid",
            &sp1_valid,
            PUBLIC_VALUES
        ),
        Outcome::Accepted
    );
    // The key never registers again, on the chain as in the model.
    let revert = deployment.try_register(&evidence.document).unwrap_err();
    assert_eq!(
        ZkvmTeeRegistry::Revoked::abi_decode(&revert)
            .unwrap()
            .signer,
        Address::from(signer)
    );
    assert_eq!(
        model.register(&evidence, now_ms),
        Err(RegisterError::Revoked(signer))
    );
}

/// Whether each key's receipts are accepted, by each verifier and its model: of the RISC Zero
/// claim and of the SP1 claim, alone and with the mock ZK proof.
fn assert_receipt_acceptance(
    deployment: &Deployment,
    verifiers: &VerifierContracts,
    model: &Registry,
    keys: &[SigningKey],
    expected: &[bool],
) {
    assert_eq!(keys.len(), expected.len());
    let inner = MockRisc0Verifier { selector: [0; 4] };
    let sp1_inner = MockSp1Verifier { selector: [0; 4] };
    let tee = TeeVerifier { registry: model };
    let zkvm_tee = ZkvmTeeVerifier {
        registry: model,
        inner,
    };
    let claim = ok_claim_digest(IMAGE.into(), JOURNAL_DIGEST.into());
    for (key, &accepted) in keys.iter().zip(expected) {
        let receipt = TeeReceipt::sign(key, claim, PeerTimes::NONE);
        let sp1_receipt = TeeReceipt::sign(key, sp1_claim(PUBLIC_VALUES), PeerTimes::NONE);
        let signer = receipt.signer().unwrap();
        let now_ms = deployment.now * 1000;
        assert_eq!(deployment.is_active(signer, receipt.peers), accepted);
        assert_eq!(model.is_active(&signer, receipt.peers, now_ms), accepted);
        let expected = if accepted {
            Outcome::Accepted
        } else {
            Outcome::InactiveSigner(signer)
        };
        let seal = receipt.seal(&[]);
        let combined = receipt.seal(&inner.seal(&receipt.claim_digest));
        for (verifier, seal, result) in [
            (
                verifiers.tee,
                &seal,
                tee.verify(&seal, IMAGE.into(), JOURNAL_DIGEST.into(), now_ms),
            ),
            (
                verifiers.zkvm_tee,
                &combined,
                zkvm_tee.verify(&combined, IMAGE.into(), JOURNAL_DIGEST.into(), now_ms),
            ),
        ] {
            assert_eq!(Outcome::of_model(&result), expected);
            assert_eq!(deployment.verify(verifier, seal, JOURNAL_DIGEST), expected);
        }
        let seal = sp1_receipt.seal(&[]);
        let combined = sp1_receipt.seal(&sp1_inner.proof(PROGRAM_VKEY, PUBLIC_VALUES));
        assert_eq!(
            deployment.check_sp1_tee(verifiers.sp1_tee, model, "TEE", &seal, PUBLIC_VALUES),
            expected
        );
        assert_eq!(
            deployment.check_sp1_zkvm_tee(verifiers.sp1_zkvm_tee, model, "both", &combined),
            expected
        );
    }
}

#[test]
fn measurement_policy_changes_apply_to_existing_seals_as_in_the_rust_verifiers() {
    let keys = [7, 8, 9].map(|byte| SigningKey::from_bytes(&[byte; 32].into()).unwrap());
    let Registered {
        mut deployment,
        verifiers,
        mut model,
        issued_ms,
        evidence,
    } = register_everywhere(&keys[0], HOUR_MS);
    let digest = measurement(&evidence.document).digest();
    let original = model
        .signer(&address(keys[0].verifying_key()))
        .unwrap()
        .clone();
    // Two keys share the first measurement; a third belongs to a separately allowed image.
    for (key, pcrs) in keys[1..].iter().zip([
        pcrs(&evidence.document),
        SimulatedNsm::pcrs("zkvm-tee-contracts-integration-other"),
    ]) {
        let platform = SimulatedNsm::new(pcrs, Clock::manual(issued_ms));
        let signer = address(key.verifying_key());
        let document = platform
            .attest(&ReportData::key_document(signer), &[])
            .unwrap();
        let measurement = platform.measurement().unwrap().digest();
        deployment.allow(&document.document);
        model.allow_measurement(measurement);
        deployment.transact(
            deployment.registry,
            &Deployment::register_call(&document.document),
        );
        assert_eq!(model.register(&document, deployment.now * 1000), Ok(signer));
        assert_eq!(
            deployment.signer(signer).measurement,
            B256::from(*measurement.as_bytes())
        );
    }
    assert_receipt_acceptance(&deployment, &verifiers, &model, &keys, &[true; 3]);

    deployment.disallow(digest);
    model.disallow_measurement(digest);
    assert_receipt_acceptance(
        &deployment,
        &verifiers,
        &model,
        &keys,
        &[false, false, true],
    );
    let revert = deployment.try_register(&evidence.document).unwrap_err();
    assert_eq!(
        ZkvmTeeRegistry::MeasurementNotAllowed::abi_decode(&revert)
            .unwrap()
            .measurement,
        B256::from(*digest.as_bytes())
    );
    assert_eq!(
        model.register(&evidence, deployment.now * 1000),
        Err(RegisterError::Admission(AdmissionError::Measurement(
            digest
        )))
    );

    let revoked = address(keys[1].verifying_key());
    deployment.revoke(&[revoked]);
    model.revoke(&[revoked]);
    deployment.allow(&evidence.document);
    model.allow_measurement(digest);
    assert_receipt_acceptance(&deployment, &verifiers, &model, &keys, &[true, false, true]);
    assert_eq!(model.signer(&original.address), Some(&original));
    assert_eq!(
        deployment.signer(original.address).expiresAtMs,
        original.expires_at_ms
    );
    assert!(deployment.signer(revoked).revoked);

    deployment.advance((issued_ms + HOUR_MS) / 1000 + 1);
    deployment.disallow(digest);
    model.disallow_measurement(digest);
    deployment.allow(&evidence.document);
    model.allow_measurement(digest);
    assert_receipt_acceptance(&deployment, &verifiers, &model, &keys, &[false; 3]);
}
