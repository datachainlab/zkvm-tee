//! `ZkvmTeeNitroValidatorRegistry` on Anvil against the Rust model: the
//! contracts of base/nitro-validator, deployed from their own build, verify zkvm-tee's own
//! generation document and its certificate chain onchain, and the key registers exactly as
//! `Registry::checking_certificates_at_registration` registers it: while the chain is valid at the
//! block's time, not after its leaf expired. The hints come from nitro-validator's collector, run
//! in `eth_call`, and every one equals what `zkvm-tee-p384-hints`, which the command line uses,
//! computes for the same signature.
use alloy_primitives::{Address, B256, Bytes, keccak256};
use alloy_sol_types::{Revert, SolCall, SolConstructor, SolError, sol};
use zkvm_tee_attest::{AdmissionError, EvidenceError, Policy, Verifiers};
use zkvm_tee_cli::register::Chain;
use zkvm_tee_contracts_integration::{Anvil, GENERATION, annotated, artifact, re_encoded};
use zkvm_tee_nitro::{NitroVerifier, document};
use zkvm_tee_registry_model::{RegisterError, Registry};
use zkvm_tee_types::{Evidence, Measurement, PeerTimes, PlatformKind};

sol! {
    contract ZkvmTeeNitroValidatorRegistry {
        constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_, address validator);
        function POLICY_ROLE() external view returns (bytes32);
        function grantRole(bytes32 role, address account) external;
        function allowMeasurement(bytes pcr0, bytes pcr1, bytes pcr2) external returns (bytes32);
        function disallowMeasurement(bytes32 measurement) external;
        function register(bytes document, bytes proof) external returns (address);
        function signers(address signer)
            external view returns (bytes32 measurement, uint64 expiresAtMs, bool revoked);
        function isActive(address signer, uint64 peersOldestMs) external view returns (bool);
    }

    contract CertManager {
        struct VerifiedCert {
            bool ca;
            uint64 notAfter;
            int64 maxPathLen;
            bytes32 subjectHash;
            bytes pubKey;
        }
        constructor(address p384Verifier_, address initialOwner, address initialRevoker);
        function verifyCACertWithHints(bytes cert, bytes32 parentCertHash, bytes signatureHints)
            external returns (bytes32 certHash);
        function verifyClientCertWithHints(bytes cert, bytes32 parentCertHash, bytes signatureHints)
            external returns (VerifiedCert verifiedCert);
        function loadVerified(bytes32 certHash) external view returns (VerifiedCert cert);
    }

    // `NitroValidator`, and the test build's `NitroValidatorParser`, which adds `sha384`.
    contract NitroValidatorParser {
        constructor(address certManager_, address p384Verifier_);
        function decodeAttestationTbs(bytes attestation)
            external pure returns (bytes attestationTbs, bytes signature);
        function sha384(bytes data) external pure returns (bytes);
    }

    library NitroDocument {
        error MalformedDocument(uint8 reason);
    }

    contract P384HintCollector {
        function collectCertSignatureHints(bytes certificate, bytes parentPubKey)
            external returns (bytes hints);
        function collectVerifyHints(bytes hash, bytes signature, bytes pubKey)
            external returns (bytes hints);
    }
}

const DAY_MS: u64 = 24 * 60 * 60 * 1_000;
/// `NitroDocument.Reason.NotNsmEnvelope`.
const NOT_NSM_ENVELOPE: u8 = 1;

/// nitro-validator's contracts, its hint collector and the registry on a fresh chain, from
/// `start` (seconds). The first account deploys them and holds every role.
struct Deployment {
    chain: Anvil,
    admin: [u8; 20],
    cert_manager: [u8; 20],
    parser: [u8; 20],
    collector: [u8; 20],
    registry: [u8; 20],
    /// The time of the last block, in seconds.
    now: u64,
}

impl Deployment {
    fn new(start: u64, max_age_ms: u64) -> Self {
        let chain = Anvil::new();
        let admin = chain.accounts()[0];
        let at = |offset: u64| start + offset;
        let p384 = chain.deploy(
            at(0),
            admin,
            &artifact("P384Verifier.sol", "P384Verifier"),
            &[],
        );
        let cert_manager = chain.deploy(
            at(1),
            admin,
            &artifact("CertManager.sol", "CertManager"),
            &CertManager::constructorCall::new((
                Address::from(p384),
                Address::from(admin),
                Address::from(admin),
            ))
            .abi_encode(),
        );
        let validator_args = NitroValidatorParser::constructorCall::new((
            Address::from(cert_manager),
            Address::from(p384),
        ))
        .abi_encode();
        let validator = chain.deploy(
            at(2),
            admin,
            &artifact("NitroValidator.sol", "NitroValidator"),
            &validator_args,
        );
        let parser = chain.deploy(
            at(3),
            admin,
            &artifact("NitroValidatorBuild.sol", "NitroValidatorParser"),
            &validator_args,
        );
        let collector = chain.deploy(
            at(4),
            admin,
            &artifact("HintedNitroTestHelpers.sol", "P384HintCollector"),
            &[],
        );
        let registry = chain.deploy(
            at(5),
            admin,
            &artifact(
                "ZkvmTeeNitroValidatorRegistry.sol",
                "ZkvmTeeNitroValidatorRegistry",
            ),
            &ZkvmTeeNitroValidatorRegistry::constructorCall::new((
                Address::from(admin),
                max_age_ms,
                false,
                Address::from(validator),
            ))
            .abi_encode(),
        );
        let mut deployment = Self {
            chain,
            admin,
            cert_manager,
            parser,
            collector,
            registry,
            now: at(5),
        };
        let role = B256::from_slice(&deployment.view(
            registry,
            &ZkvmTeeNitroValidatorRegistry::POLICY_ROLECall {}.abi_encode(),
        ));
        deployment.transact(
            registry,
            &ZkvmTeeNitroValidatorRegistry::grantRoleCall::new((role, Address::from(admin)))
                .abi_encode(),
        );
        deployment
    }

    fn view(&self, to: [u8; 20], input: &[u8]) -> Vec<u8> {
        self.chain
            .call(self.admin, to, input)
            .expect("call reverted")
    }

    /// Mine a transaction one second after the last block.
    fn transact(&mut self, to: [u8; 20], input: &[u8]) {
        self.now += 1;
        self.chain.send_at(self.now, self.admin, Some(to), input);
    }

    /// Mine an empty block at `seconds`, the time of later calls.
    fn advance(&mut self, seconds: u64) {
        assert!(seconds > self.now, "time only moves forward");
        self.now = seconds;
        self.chain.mine_at(seconds);
    }

    fn allow(&mut self, document: &[u8]) {
        let [pcr0, pcr1, pcr2] = pcrs(document);
        let call = ZkvmTeeNitroValidatorRegistry::allowMeasurementCall::new((
            Bytes::from(pcr0.to_vec()),
            Bytes::from(pcr1.to_vec()),
            Bytes::from(pcr2.to_vec()),
        ));
        self.transact(self.registry, &call.abi_encode());
    }

    /// Cache `document`'s certificate chain in `CertManager`, as a submitter does before it
    /// registers, and return the hints for the document's signature.
    fn cache_chain(&mut self, document: &[u8]) -> Vec<u8> {
        let Chain {
            cabundle,
            leaf: certificate,
        } = Chain::of(document).unwrap();
        // The root is pinned; the CAs below it follow, then the leaf. Each transaction caches its
        // certificate, so the same call after it returns the result without verifying it again.
        let mut parent = keccak256(&cabundle[0]);
        for ca in cabundle[1..].iter().cloned() {
            let hints = self.cert_hints(&ca, parent);
            let call = CertManager::verifyCACertWithHintsCall::new((
                Bytes::from(ca),
                parent,
                Bytes::from(hints),
            ))
            .abi_encode();
            self.transact(self.cert_manager, &call);
            parent = B256::from_slice(&self.view(self.cert_manager, &call));
        }
        let hints = self.cert_hints(&certificate, parent);
        let call = CertManager::verifyClientCertWithHintsCall::new((
            Bytes::from(certificate),
            parent,
            Bytes::from(hints),
        ))
        .abi_encode();
        self.transact(self.cert_manager, &call);
        let leaf = CertManager::verifyClientCertWithHintsCall::abi_decode_returns(
            &self.view(self.cert_manager, &call),
        )
        .unwrap();

        let decoded = NitroValidatorParser::decodeAttestationTbsCall::abi_decode_returns(
            &self.view(
                self.parser,
                &NitroValidatorParser::decodeAttestationTbsCall::new((Bytes::from(
                    document.to_vec(),
                ),))
                .abi_encode(),
            ),
        )
        .unwrap();
        let hash = NitroValidatorParser::sha384Call::abi_decode_returns(&self.view(
            self.parser,
            &NitroValidatorParser::sha384Call::new((decoded.attestationTbs,)).abi_encode(),
        ))
        .unwrap();
        let hints = P384HintCollector::collectVerifyHintsCall::abi_decode_returns(
            &self.view(
                self.collector,
                &P384HintCollector::collectVerifyHintsCall::new((
                    hash.clone(),
                    decoded.signature.clone(),
                    leaf.pubKey.clone(),
                ))
                .abi_encode(),
            ),
        )
        .unwrap()
        .to_vec();
        assert_eq!(
            zkvm_tee_p384_hints::signature(&hash, &decoded.signature, &leaf.pubKey).unwrap(),
            hints
        );
        hints
    }

    /// The hints for `certificate`'s signature by the cached certificate `parent`.
    fn cert_hints(&self, certificate: &[u8], parent: B256) -> Vec<u8> {
        let parent_key = CertManager::loadVerifiedCall::abi_decode_returns(&self.view(
            self.cert_manager,
            &CertManager::loadVerifiedCall::new((parent,)).abi_encode(),
        ))
        .unwrap()
        .pubKey;
        let hints = P384HintCollector::collectCertSignatureHintsCall::abi_decode_returns(
            &self.view(
                self.collector,
                &P384HintCollector::collectCertSignatureHintsCall::new((
                    Bytes::from(certificate.to_vec()),
                    parent_key.clone(),
                ))
                .abi_encode(),
            ),
        )
        .unwrap()
        .to_vec();
        assert_eq!(
            zkvm_tee_p384_hints::certificate(certificate, &parent_key).unwrap(),
            hints
        );
        hints
    }

    fn register_call(document: &[u8], hints: &[u8]) -> Vec<u8> {
        ZkvmTeeNitroValidatorRegistry::registerCall::new((
            Bytes::from(document.to_vec()),
            Bytes::from(hints.to_vec()),
        ))
        .abi_encode()
    }

    /// The registration at the last block's time, without committing it: the registered signer,
    /// or the revert data.
    fn try_register(&self, document: &[u8], hints: &[u8]) -> Result<Vec<u8>, Vec<u8>> {
        self.chain.call(
            self.admin,
            self.registry,
            &Self::register_call(document, hints),
        )
    }

    fn signer(&self, signer: [u8; 20]) -> ZkvmTeeNitroValidatorRegistry::signersReturn {
        ZkvmTeeNitroValidatorRegistry::signersCall::abi_decode_returns(&self.view(
            self.registry,
            &ZkvmTeeNitroValidatorRegistry::signersCall::new((Address::from(signer),)).abi_encode(),
        ))
        .unwrap()
    }

    fn is_active(&self, signer: [u8; 20]) -> bool {
        let call =
            ZkvmTeeNitroValidatorRegistry::isActiveCall::new((Address::from(signer), u64::MAX));
        ZkvmTeeNitroValidatorRegistry::isActiveCall::abi_decode_returns(
            &self.view(self.registry, &call.abi_encode()),
        )
        .unwrap()
    }
}

fn pcrs(document: &[u8]) -> [[u8; 48]; 3] {
    let pcrs = document::parse(document).unwrap().pcrs;
    [pcrs[&0], pcrs[&1], pcrs[&2]]
}

/// The `nitro-validator` scheme in the model, with a key lifetime of a day.
fn model() -> Registry {
    let [pcr0, pcr1, pcr2] = pcrs(GENERATION);
    let policy = Policy {
        measurements: [Measurement::Nitro { pcr0, pcr1, pcr2 }.digest()].into(),
        max_age_ms: DAY_MS,
        accept_kms_sealed_keys: false,
    };
    Registry::new(policy, Verifiers::default().with(NitroVerifier::default()))
        .unwrap()
        .checking_certificates_at_registration()
}

fn evidence() -> Evidence {
    nitro(GENERATION)
}

fn nitro(document: &[u8]) -> Evidence {
    Evidence {
        kind: PlatformKind::Nitro,
        document: document.to_vec(),
    }
}

#[test]
fn zkvm_tee_documents_register_onchain_as_the_model_registers_them() {
    let issued_ms = document::parse(GENERATION).unwrap().timestamp_ms;
    let mut deployment = Deployment::new(issued_ms / 1000 - 100, DAY_MS);
    deployment.allow(GENERATION);
    deployment.advance(issued_ms / 1000 + 10);
    let hints = deployment.cache_chain(GENERATION);
    let call = Deployment::register_call(GENERATION, &hints);
    let signer = deployment.view(deployment.registry, &call);
    deployment.transact(deployment.registry, &call);

    let mut model = model();
    let expected = model.register(&evidence(), deployment.now * 1000).unwrap();
    assert_eq!(&signer[12..], &expected[..]);
    let known = model.signer(&expected).unwrap().clone();
    let stored = deployment.signer(expected);
    assert_eq!(
        (stored.expiresAtMs, stored.revoked, stored.measurement),
        (
            known.expires_at_ms,
            false,
            B256::from(*known.measurement.as_bytes())
        )
    );
    assert!(deployment.is_active(expected));
    let disallow =
        ZkvmTeeNitroValidatorRegistry::disallowMeasurementCall::new((stored.measurement,));
    deployment.transact(deployment.registry, &disallow.abi_encode());
    model.disallow_measurement(known.measurement);
    assert!(!deployment.is_active(expected));
    assert!(!model.is_active(&expected, PeerTimes::NONE, deployment.now * 1000));
    deployment.allow(GENERATION);
    model.allow_measurement(known.measurement);
    assert!(deployment.is_active(expected));
    assert!(model.is_active(&expected, PeerTimes::NONE, deployment.now * 1000));
    assert_eq!(deployment.signer(expected).expiresAtMs, known.expires_at_ms);
}

#[test]
fn registration_fails_onchain_and_in_the_model_after_the_leaf_expires() {
    let issued_ms = document::parse(GENERATION).unwrap().timestamp_ms;
    let not_after_ms = document::verify(GENERATION).unwrap().not_after_ms;
    let mut deployment = Deployment::new(issued_ms / 1000 - 100, DAY_MS);
    deployment.allow(GENERATION);
    deployment.advance(issued_ms / 1000 + 10);
    let hints = deployment.cache_chain(GENERATION);

    // Until the leaf's last second, both register; then neither, within the key lifetime.
    deployment.advance(not_after_ms / 1000);
    assert!(deployment.try_register(GENERATION, &hints).is_ok());
    assert!(model().register(&evidence(), deployment.now * 1000).is_ok());
    deployment.advance(not_after_ms / 1000 + 1);
    let revert = deployment.try_register(GENERATION, &hints).unwrap_err();
    assert_eq!(Revert::abi_decode(&revert).unwrap().reason, "cert expired");
    assert_eq!(
        model().register(&evidence(), deployment.now * 1000),
        Err(RegisterError::CertificateExpired {
            not_after_ms,
            now_ms: deployment.now * 1000
        })
    );
}

#[test]
fn only_the_envelope_the_nsm_writes_registers() {
    let issued_ms = document::parse(GENERATION).unwrap().timestamp_ms;
    let mut deployment = Deployment::new(issued_ms / 1000 - 100, DAY_MS);
    deployment.allow(GENERATION);
    deployment.advance(issued_ms / 1000 + 10);
    let hints = deployment.cache_chain(GENERATION);
    let now_ms = deployment.now * 1000;

    // Something in the unprotected header, which is not signed: the validator verifies the same
    // bytes as for the document itself, but neither the registry nor the model accepts it.
    let annotated = annotated(GENERATION);
    let to_be_signed = |document: &[u8]| {
        deployment.view(
            deployment.parser,
            &NitroValidatorParser::decodeAttestationTbsCall::new((Bytes::from(document.to_vec()),))
                .abi_encode(),
        )
    };
    assert_eq!(to_be_signed(&annotated), to_be_signed(GENERATION));
    let revert = deployment.try_register(&annotated, &hints).unwrap_err();
    assert_eq!(
        NitroDocument::MalformedDocument::abi_decode(&revert)
            .unwrap()
            .reason,
        NOT_NSM_ENVELOPE
    );
    assert!(matches!(
        model().register(&nitro(&annotated), now_ms),
        Err(RegisterError::Admission(AdmissionError::Evidence(EvidenceError::Format(error))))
            if error.contains("envelope")
    ));

    // The tag 18, which AWS's specification allows, registers in both.
    let tagged = [&[0xd2], GENERATION].concat();
    let signer = deployment.try_register(&tagged, &hints).unwrap();
    assert_eq!(
        &signer[12..],
        &model().register(&nitro(&tagged), now_ms).unwrap()[..]
    );

    // The payload or the signature with its length in more bytes than needed, or of an indefinite
    // length: the same CBOR. The validator verifies the signature over the payload's length as
    // the document writes it, and takes no indefinite length, but it takes the signature's longer
    // length, which the registry refuses. The model refuses them all.
    let [
        long_payload,
        long_signature,
        chunked_payload,
        chunked_signature,
    ] = re_encoded(GENERATION);
    assert_ne!(to_be_signed(&long_payload), to_be_signed(GENERATION));
    assert_eq!(to_be_signed(&long_signature), to_be_signed(GENERATION));
    let revert = deployment
        .try_register(&long_signature, &hints)
        .unwrap_err();
    assert_eq!(
        NitroDocument::MalformedDocument::abi_decode(&revert)
            .unwrap()
            .reason,
        NOT_NSM_ENVELOPE
    );
    for document in [&long_payload, &chunked_payload, &chunked_signature] {
        assert!(deployment.try_register(document, &hints).is_err());
    }
    for document in [
        long_payload,
        long_signature,
        chunked_payload,
        chunked_signature,
    ] {
        assert!(matches!(
            model().register(&nitro(&document), now_ms),
            Err(RegisterError::Admission(AdmissionError::Evidence(EvidenceError::Format(error))))
                if error.contains("envelope")
        ));
    }
}
