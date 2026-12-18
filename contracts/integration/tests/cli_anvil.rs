//! The `ethereum` commands on Anvil, parsed from their command lines:
//! - a simulated enclave's key registers via a registrar, in a registry for development, and its
//!   seals verify until its measurement is disallowed, the registry paused, or its key revoked;
//!   a simulated document registers only under the simulation root, and only via a registrar;
//! - KMS-sealed keys register unless the registry was deployed with `--no-kms-sealed-keys`;
//! - SP1's zkvm-tee verifier, deployed with a registry of its own, takes the seals of SP1's
//!   simulated enclave and not of RISC Zero's, whose verifier does not take SP1's; it takes only
//!   SP1's Groth16 verifier as its ZK verifier, and then the difftest's real Groth16 proofs;
//! - RISC Zero's zkvm-tee verifier takes only RISC Zero's Groth16 verifier 3.2.0 as its ZK
//!   verifier, and then the difftest's real Groth16 proof;
//! - zkvm-tee's own generation document registers in a `ZkvmTeeNitroValidatorRegistry` over
//!   base/nitro-validator's contracts, and in a `ZkvmTeeTrustedRegistrarRegistry`. In the
//!   former, no certificate is cached for a key that the registry would refuse.
use alloy::{
    network::TransactionBuilder as _,
    node_bindings::{Anvil, AnvilInstance},
    primitives::{Address, B256, b256},
    providers::{Provider as _, ProviderBuilder},
    rpc::types::TransactionRequest,
};
use clap::Parser;
use k256::ecdsa::SigningKey;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
use zkvm_tee_attest::{NO_EXPIRY, Platform};
use zkvm_tee_cli::{
    Cli, Command, Zkvm,
    contracts::{
        cert_manager::CertManager, zkvm_tee_nitro_validator_registry::ZkvmTeeNitroValidatorRegistry,
    },
    ethereum::{Deployment, EthereumCommand},
    register::{Chain, KeyDocument, Registered, Step, cache_key},
};
use zkvm_tee_contracts_integration::{artifact, bytes};
use zkvm_tee_nitro::{
    document::Root,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_risc0::{journal_digest, ok_claim_digest};
use zkvm_tee_sp1::{GROTH16_VERIFIER_HASH, ProgramVKey, claim_digest, public_values_digest};
use zkvm_tee_types::{Digest, Measurement, PeerTimes, ReportData, TeeReceipt, address};

const GENERATION: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../crates/nitro/tests/data/nitro-generation.cbor"
);
/// The generation document of a signing key sealed with KMS.
const KMS_SEALED_GENERATION: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../crates/nitro/tests/data/nitro-sealed-generation.cbor"
);
/// A claim document of the same enclave, which names no key.
const CLAIM: &[u8] = include_bytes!("../../../crates/nitro/tests/data/nitro-claim.cbor");
/// The key lifetime of a registry deployed without `--max-age-ms`: 30 days.
const KEY_LIFETIME_MS: u64 = 30 * 86_400_000;
/// EIP-7825's limit on one transaction.
const TX_CAP: u64 = 16_777_216;

/// Anvil on Prague, at `timestamp` (seconds) or the time.
fn anvil(timestamp: Option<u64>) -> AnvilInstance {
    let mut anvil = Anvil::new().args(["--hardfork", "prague"]);
    if let Some(timestamp) = timestamp {
        anvil = anvil.args(["--timestamp", &timestamp.to_string()]);
    }
    anvil.spawn()
}

/// Anvil ten seconds after the generation document was issued, while its leaf is valid.
fn anvil_at_generation() -> AnvilInstance {
    let document = std::fs::read(GENERATION).unwrap();
    let issued_ms = KeyDocument::verify(&document, Root::AWS)
        .unwrap()
        .issued_at_ms;
    anvil(Some(issued_ms / 1000 + 10))
}

/// `zkvm-tee ethereum COMMAND ARGS` on `anvil`, sent from its account `sender`, if any.
fn ethereum(
    anvil: &AnvilInstance,
    sender: Option<usize>,
    command: &str,
    args: &[&str],
) -> EthereumCommand {
    let url = anvil.endpoint();
    let mut line = vec!["zkvm-tee", "ethereum", command, "--rpc-url", &url];
    let key = sender.map(|index| hex::encode(anvil.keys()[index].to_bytes()));
    if let Some(key) = &key {
        line.extend(["--private-key", key]);
    }
    line.extend(args);
    match Cli::try_parse_from(line).unwrap().command {
        Command::Ethereum(command) => command,
        Command::Nitro(_) => unreachable!(),
    }
}

async fn deploy(anvil: &AnvilInstance, args: &[&str]) -> Deployment {
    try_deploy(anvil, args).await.unwrap()
}

/// `deploy` from the first account, or its error.
async fn try_deploy(anvil: &AnvilInstance, args: &[&str]) -> anyhow::Result<Deployment> {
    match ethereum(anvil, Some(0), "deploy", args) {
        EthereumCommand::Deploy(deploy) => deploy.run().await,
        _ => unreachable!(),
    }
}

/// `allow-measurement` from the first account, or its error.
async fn allow(anvil: &AnvilInstance, args: &[&str]) -> anyhow::Result<Measurement> {
    match ethereum(anvil, Some(0), "allow-measurement", args) {
        EthereumCommand::AllowMeasurement(allow) => allow.run().await,
        _ => unreachable!(),
    }
}

/// `register` from account `sender`, or its error.
async fn register(
    anvil: &AnvilInstance,
    sender: usize,
    args: &[&str],
) -> anyhow::Result<Registered> {
    match ethereum(anvil, Some(sender), "register", args) {
        EthereumCommand::Register(register) => register.run().await,
        _ => unreachable!(),
    }
}

/// `verify`, or its error.
async fn verify(anvil: &AnvilInstance, args: &[&str]) -> anyhow::Result<()> {
    match ethereum(anvil, None, "verify", args) {
        EthereumCommand::Verify(verify) => verify.run().await,
        _ => unreachable!(),
    }
}

/// A new file of this test run: tests run at once.
fn file(name: &str, contents: &[u8]) -> PathBuf {
    static FILES: AtomicUsize = AtomicUsize::new(0);
    let index = FILES.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "zkvm-tee-cli-{}-{index}-{name}",
        std::process::id()
    ));
    std::fs::write(&path, contents).unwrap();
    path
}

/// A simulated enclave's key registered under the `registrar` scheme, with its verifiers.
struct Simulated {
    deployment: Deployment,
    key: SigningKey,
    registered: Registered,
    /// The generation document.
    document: PathBuf,
}

/// A RISC Zero enclave's, with a `Risc0ZkvmTeeVerifier` whose ZK verifier is a mock.
async fn simulated(anvil: &AnvilInstance) -> Simulated {
    simulated_with(
        anvil,
        &["--zkvm", "risc0", "--deploy-mock-zk-verifier"],
        "zkvm-tee-cli test",
        7,
    )
    .await
}

/// The key `[secret; 32]` of a simulated enclave of image `identity`, in a registry that
/// `deploy ARGS` deploys.
async fn simulated_with(
    anvil: &AnvilInstance,
    args: &[&str],
    identity: &str,
    secret: u8,
) -> Simulated {
    let deployment = deploy(anvil, args).await;
    let registry = deployment.registry.to_string();
    let (key, registered, document, issued_ms) =
        register_simulated(anvil, &registry, identity, secret).await;
    // Registered at once, in the second of its generation.
    assert_eq!(registered.expires_at_ms, issued_ms + KEY_LIFETIME_MS);
    Simulated {
        deployment,
        key,
        registered,
        document,
    }
}

/// The key `[secret; 32]` of a simulated enclave of image `identity`, registered in `registry`:
/// the key, its registration, its generation document and the document's issue time.
async fn register_simulated(
    anvil: &AnvilInstance,
    registry: &str,
    identity: &str,
    secret: u8,
) -> (SigningKey, Registered, PathBuf, u64) {
    let platform = SimulatedNsm::new(SimulatedNsm::pcrs(identity), Clock::System);
    let key = SigningKey::from_bytes(&[secret; 32].into()).unwrap();
    let evidence = platform
        .attest(&ReportData::key_document(address(key.verifying_key())), &[])
        .unwrap();
    let document = file("simulated.cbor", &evidence.document);
    let path = document.to_str().unwrap();
    let args = ["--registry", registry, "--document", path, "--simulation"];
    let allowed = allow(anvil, &args).await.unwrap();
    assert_eq!(allowed, platform.measurement().unwrap());
    let args = ["--registry", registry, "--simulation", path];
    let registered = register(anvil, 0, &args).await.unwrap();
    assert_eq!(registered.signer.0.0, address(key.verifying_key()));
    assert!(!registered.kms_sealed);
    let issued_ms = zkvm_tee_nitro::document::parse(&evidence.document)
        .unwrap()
        .timestamp_ms;
    (key, registered, document, issued_ms)
}

#[tokio::test]
async fn deploy_and_set_max_age_control_key_lifetime() {
    let anvil = anvil(None);
    let identity = "zkvm-tee-cli key lifetime";
    let args = [
        "--zkvm",
        "risc0",
        "--deploy-mock-zk-verifier",
        "--no-key-expiry",
    ];
    let deployment = deploy(&anvil, &args).await;
    let registry = deployment.registry.to_string();
    let (_, forever, ..) = register_simulated(&anvil, &registry, identity, 9).await;
    assert_eq!(forever.expires_at_ms, NO_EXPIRY);
    let signer = forever.signer.to_string();
    let EthereumCommand::Signer(query) =
        ethereum(&anvil, None, "signer", &["--registry", &registry, &signer])
    else {
        unreachable!()
    };
    let state = query.run().await.unwrap();
    assert!(state.active, "{state}");
    assert!(state.to_string().contains("expires never"), "{state}");

    // A lifetime applies to the keys registered after it is set, and so does its removal.
    let set = async |lifetime: &str| {
        let args = ["--registry", &registry, lifetime];
        let command = ethereum(&anvil, Some(0), "set-max-age", &args);
        command.run().await.unwrap();
    };
    set("60000").await;
    let (_, finite, _, issued_ms) = register_simulated(&anvil, &registry, identity, 10).await;
    assert_eq!(finite.expires_at_ms, issued_ms + 60_000);
    set("--no-key-expiry").await;
    let (_, again, ..) = register_simulated(&anvil, &registry, identity, 11).await;
    assert_eq!(again.expires_at_ms, NO_EXPIRY);
}

#[tokio::test]
async fn registrar_applies_kms_sealed_key_policy() {
    let anvil = anvil(None);
    let platform = SimulatedNsm::new(SimulatedNsm::pcrs("zkvm-tee-cli sealed key"), Clock::System);
    let signer = [7; 20];
    let evidence = platform
        .attest(&ReportData::kms_sealed_key_document(signer), &[])
        .unwrap();
    let document = file("sealed-key.cbor", &evidence.document);
    let path = document.to_str().unwrap();
    for accepted in [true, false] {
        let mut args = vec!["--zkvm", "risc0", "--deploy-mock-zk-verifier"];
        if !accepted {
            args.push("--no-kms-sealed-keys");
        }
        let deployment = deploy(&anvil, &args).await;
        assert_eq!(deployment.accept_kms_sealed_keys, accepted);
        let registry = deployment.registry.to_string();
        let args = ["--registry", &registry, "--document", path, "--simulation"];
        allow(&anvil, &args).await.unwrap();
        let args = ["--registry", &registry, "--simulation", path];
        let registered = register(&anvil, 0, &args).await;
        if accepted {
            let registered = registered.unwrap();
            assert_eq!(registered.signer.0.0, signer);
            assert!(registered.kms_sealed);
        } else {
            let error = format!("{:#}", registered.unwrap_err());
            assert!(error.contains("registers no KMS-sealed key"), "{error}");
        }
    }
}

#[tokio::test]
async fn simulated_documents_register_only_under_the_simulation_root_via_a_registrar() {
    let anvil = anvil(None);
    let Simulated {
        deployment,
        key,
        document,
        ..
    } = simulated(&anvil).await;
    let registry = deployment.registry.to_string();
    let document = document.to_str().unwrap();
    let args = ["--registry", &registry, "--document", document];
    let refused = allow(&anvil, &args).await.unwrap_err();
    assert!(
        format!("{refused:#}").contains("AWS Nitro root"),
        "{refused:#}"
    );
    for (args, error) in [
        (vec![document], "AWS Nitro root"),
        (
            vec![document, "--simulation", "--scheme", "nitro-validator"],
            "--simulation requires --scheme registrar",
        ),
    ] {
        let mut line = vec!["--registry", &registry];
        line.extend(args);
        let refused = register(&anvil, 0, &line).await.unwrap_err();
        assert!(format!("{refused:#}").contains(error), "{refused:#}");
    }

    // A debug enclave's all-zero PCRs are allowed only with `--debug`.
    let debug = SimulatedNsm::new(SimulatedNsm::pcrs("zkvm-tee-cli test"), Clock::System)
        .with_debug(true)
        .attest(&ReportData::key_document(address(key.verifying_key())), &[])
        .unwrap();
    let debug = file("debug.cbor", &debug.document);
    let mut args = vec![
        "--registry",
        &registry,
        "--document",
        debug.to_str().unwrap(),
        "--simulation",
    ];
    let refused = allow(&anvil, &args).await.unwrap_err();
    assert!(refused.to_string().contains("--debug"), "{refused}");
    args.push("--debug");
    let zero = [0; 48];
    let allowed = allow(&anvil, &args).await.unwrap();
    assert_eq!(
        allowed,
        Measurement::Nitro {
            pcr0: zero,
            pcr1: zero,
            pcr2: zero
        }
    );
}

#[tokio::test]
async fn seal_verification_respects_measurement_pause_and_revocation() {
    let anvil = anvil(None);
    let Simulated {
        deployment,
        key,
        registered,
        document,
    } = simulated(&anvil).await;
    let registry = deployment.registry.to_string();
    let generation =
        KeyDocument::verify(&std::fs::read(&document).unwrap(), Root::SIMULATION).unwrap();
    let measurement = generation.measurement.to_string();

    // Its seal verifies with the mock ZK verifier's seal of the same claim, and not alone.
    let (image, journal) = (Digest::from([3; 32]), b"journal".to_vec());
    let claim = ok_claim_digest(image, journal_digest(&journal));
    let seal = TeeReceipt::sign(&key, claim, PeerTimes::NONE).seal(&[]);
    let and_seal = [&seal[..], &[0; 4], claim.as_bytes()].concat();
    let [image, journal, seal, and_seal] =
        [&image.as_bytes()[..], &journal, &seal, &and_seal].map(hex::encode);
    let verifier = deployment.zkvm_tee_verifier.to_string();
    let check = async |verifier: &str, seal: &str| {
        let mut args = vec!["--zkvm", "risc0", "--verifier", verifier, "--seal", seal];
        args.extend(["--image-id", &image, "--journal", &journal]);
        verify(&anvil, &args).await
    };
    check(&verifier, &and_seal).await.unwrap();
    let refused = check(&verifier, &seal).await.unwrap_err();
    assert!(refused.to_string().contains("reverted"), "{refused}");
    // An address without code, or another contract, returns nothing too, as an accepting
    // verifier does.
    for other in ["0x000000000000000000000000000000000000dEaD", &registry] {
        let refused = check(other, &and_seal).await.unwrap_err();
        assert!(
            refused.to_string().contains("not a zkvm-tee verifier"),
            "{refused}"
        );
    }

    // Changes to the measurement policy also affect already registered keys and existing seals.
    let signer = registered.signer.to_string();
    let state = async || match ethereum(&anvil, None, "signer", &["--registry", &registry, &signer])
    {
        EthereumCommand::Signer(query) => query.run().await.unwrap(),
        _ => unreachable!(),
    };
    let initial = state().await;
    assert!(initial.active && initial.measurement_allowed);
    assert_eq!(initial.measurement.0, *generation.measurement.as_bytes());
    assert!(initial.to_string().contains(&measurement));
    let admin = async |command: &str, args: &[&str]| {
        let mut line = vec!["--registry", &registry];
        line.extend(args);
        ethereum(&anvil, Some(0), command, &line)
            .run()
            .await
            .unwrap();
    };
    admin("disallow-measurement", &[&measurement]).await;
    let disallowed = state().await;
    assert!(!disallowed.active && !disallowed.measurement_allowed && !disallowed.revoked);
    assert_eq!(disallowed.measurement, initial.measurement);
    assert_eq!(disallowed.expires_at_ms, initial.expires_at_ms);
    let refused = check(&verifier, &and_seal).await.unwrap_err();
    assert!(refused.to_string().contains("InactiveSigner"), "{refused}");
    let allow_args = [
        "--registry",
        &registry,
        "--document",
        document.to_str().unwrap(),
        "--simulation",
    ];
    allow(&anvil, &allow_args).await.unwrap();
    let restored = state().await;
    assert!(restored.active && restored.measurement_allowed);
    assert_eq!(restored.expires_at_ms, initial.expires_at_ms);
    check(&verifier, &and_seal).await.unwrap();

    // Paused, then revoked: its seals stop.
    admin("pause", &[]).await;
    let paused = state().await;
    assert!(paused.paused && !paused.active);
    let refused = check(&verifier, &and_seal).await.unwrap_err();
    assert!(refused.to_string().contains("InactiveSigner"), "{refused}");
    admin("unpause", &[]).await;
    assert!(state().await.active);
    admin("revoke", &[&signer]).await;
    let revoked = state().await;
    assert!(revoked.revoked && !revoked.active);
    assert!(check(&verifier, &and_seal).await.is_err());
    admin("disallow-measurement", &[&measurement]).await;
    allow(&anvil, &allow_args).await.unwrap();
    let still_revoked = state().await;
    assert!(still_revoked.measurement_allowed && still_revoked.revoked && !still_revoked.active);
    assert!(check(&verifier, &and_seal).await.is_err());
}

#[tokio::test]
async fn verify_refuses_a_verifier_of_the_tee_receipt_alone() {
    let anvil = anvil(None);
    let Simulated {
        deployment, key, ..
    } = simulated(&anvil).await;
    let (image, journal) = (Digest::from([3; 32]), b"journal".to_vec());
    let claim = ok_claim_digest(image, journal_digest(&journal));
    let seal = TeeReceipt::sign(&key, claim, PeerTimes::NONE).seal(&[]);
    // The contracts still provide a verifier of the TEE receipt alone, which would accept this
    // seal: it has `REGISTRY()`, but no `INNER()`.
    let code = bytes(&artifact("Risc0TeeVerifier.sol", "Risc0TeeVerifier")["bytecode"]["object"]);
    let registry = deployment.registry.into_word();
    let tee_alone = create(&anvil, [&code[..], &registry[..]].concat())
        .await
        .to_string();
    let [image, journal, seal] = [&image.as_bytes()[..], &journal, &seal].map(hex::encode);
    let args = [
        "--zkvm",
        "risc0",
        "--verifier",
        &tee_alone,
        "--seal",
        &seal,
        "--image-id",
        &image,
        "--journal",
        &journal,
    ];
    refused(verify(&anvil, &args).await, "not a zkvm-tee verifier");
}

/// A transaction to an address without code succeeds and changes nothing: the commands that
/// change a registry refuse an address that does not answer as one, and an endpoint of a chain
/// other than `--chain-id`.
#[tokio::test]
async fn registry_commands_refuse_another_address_or_chain() {
    let anvil = anvil(None);
    let deployment = deploy(&anvil, &["--zkvm", "risc0", "--deploy-mock-zk-verifier"]).await;
    let registry = deployment.registry.to_string();
    let chain = anvil.chain_id();
    let (chain_id, other_chain) = (chain.to_string(), (chain + 1).to_string());
    let pause = async |args: &[&str]| ethereum(&anvil, Some(0), "pause", args).run().await;
    let dead = "0x000000000000000000000000000000000000dEaD";
    let registry_paused =
        async || match ethereum(&anvil, None, "signer", &["--registry", &registry, dead]) {
            EthereumCommand::Signer(query) => query.run().await.unwrap().paused,
            _ => unreachable!(),
        };
    refused(
        pause(&["--registry", dead]).await,
        "is not a zkvm-tee registry",
    );
    let line = ["--registry", &registry, "--chain-id", &other_chain];
    let expected = format!("serves chain {chain}, not --chain-id {other_chain}");
    refused(pause(&line).await, &expected);
    assert!(!registry_paused().await);
    pause(&["--registry", &registry, "--chain-id", &chain_id])
        .await
        .unwrap();
    assert!(registry_paused().await);
}

/// `verify` of an SP1 statement: its program key, public values and seal.
async fn verify_sp1(
    anvil: &AnvilInstance,
    verifier: Address,
    program_vkey: ProgramVKey,
    public_values: &[u8],
    seal: &[u8],
) -> anyhow::Result<()> {
    let args = [
        "--zkvm",
        "sp1",
        "--verifier",
        &verifier.to_string(),
        "--program-vkey",
        &hex::encode(program_vkey.0),
        "--public-values",
        &hex::encode(public_values),
        "--seal",
        &hex::encode(seal),
    ];
    verify(anvil, &args).await
}

/// The TEE seal of `key` over the claim of an SP1 statement.
fn sp1_seal(key: &SigningKey, program_vkey: ProgramVKey, public_values: &[u8]) -> Vec<u8> {
    let claim = claim_digest(program_vkey, public_values_digest(public_values));
    TeeReceipt::sign(key, claim, PeerTimes::NONE).seal(&[])
}

/// `result` is an error whose message contains `expected`.
fn refused<T: std::fmt::Debug>(result: anyhow::Result<T>, expected: &str) {
    let error = result.unwrap_err();
    assert!(format!("{error:#}").contains(expected), "{error:#}");
}

#[tokio::test]
async fn sp1s_zkvm_tee_verifier_takes_only_sp1s_enclaves_in_a_registry_of_its_own() {
    let anvil = anvil(None);
    let risc0 = simulated(&anvil).await;
    let sp1_args = ["--zkvm", "sp1", "--deploy-mock-zk-verifier"];
    let sp1 = simulated_with(&anvil, &sp1_args, "zkvm-tee-cli sp1 test", 8).await;
    let deployment = &sp1.deployment;
    assert_eq!(deployment.zkvm, Zkvm::Sp1);
    assert!(deployment.zk_verifier_mock);
    assert_ne!(deployment.registry, risc0.deployment.registry);
    let verifier = deployment.zkvm_tee_verifier;
    let printed = deployment.to_string();
    assert!(printed.starts_with("ZkvmTeeTrustedRegistrarRegistry "));
    assert!(printed.contains("Sp1ZkvmTeeVerifier") && printed.contains("MockSp1Verifier"));

    // The enclave's seal of a statement verifies with the mock's proof of it, and neither alone
    // nor with a proof of another statement.
    let (vkey, values) = (ProgramVKey([3; 32]), b"public values".as_slice());
    let seal = sp1_seal(&sp1.key, vkey, values);
    let proof = |values: &[u8]| {
        [
            &[0; 4][..],
            &vkey.0,
            public_values_digest(values).as_bytes(),
        ]
        .concat()
    };
    let and_seal = [&seal[..], &proof(values)].concat();
    verify_sp1(&anvil, verifier, vkey, values, &and_seal)
        .await
        .unwrap();
    let check = |verifier, seal: Vec<u8>| {
        let anvil = &anvil;
        async move { verify_sp1(anvil, verifier, vkey, values, &seal).await }
    };
    refused(check(verifier, seal.clone()).await, "VerificationFailed");
    let other = [&seal[..], &proof(b"other")].concat();
    refused(check(verifier, other).await, "VerificationFailed");
    // Another statement, another claim: the seal recovers another key.
    let another = [&seal[..], &proof(b"other")].concat();
    refused(
        verify_sp1(&anvil, verifier, vkey, b"other", &another).await,
        "InactiveSigner",
    );

    // Each registry holds its own zkVM's enclave: neither enclave's key signs for the other
    // zkVM's verifier.
    let rz_seal = [&sp1_seal(&risc0.key, vkey, values)[..], &proof(values)].concat();
    refused(check(verifier, rz_seal).await, "InactiveSigner");
    let (image, journal) = (Digest::from([3; 32]), b"journal".to_vec());
    let claim = ok_claim_digest(image, journal_digest(&journal));
    let foreign = TeeReceipt::sign(&sp1.key, claim, PeerTimes::NONE).seal(&[]);
    let foreign = [&foreign[..], &[0; 4], claim.as_bytes()].concat();
    let args = [
        "--zkvm",
        "risc0",
        "--verifier",
        &risc0.deployment.zkvm_tee_verifier.to_string(),
        "--image-id",
        &hex::encode(image.as_bytes()),
        "--journal",
        &hex::encode(&journal),
        "--seal",
        &hex::encode(&foreign),
    ];
    refused(verify(&anvil, &args).await, "InactiveSigner");
    // A RISC Zero verifier has no `verifyProof`.
    assert!(
        check(risc0.deployment.zkvm_tee_verifier, and_seal)
            .await
            .is_err()
    );
}

/// A statement and proof of the SP1 difftest's real Groth16 root
/// (`contracts/test/fixtures/sp1-groth16`).
fn fixture(name: &str) -> (ProgramVKey, Vec<u8>, Vec<u8>) {
    let path = format!(
        "{}/../test/fixtures/sp1-groth16/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let vkey = bytes(&json["programVKey"]).try_into().unwrap();
    (
        ProgramVKey(vkey),
        bytes(&json["publicValues"]),
        bytes(&json["proofBytes"]),
    )
}

/// The contract that `code`, its creation code and constructor arguments, creates when the first
/// account sends it.
async fn create(anvil: &AnvilInstance, code: Vec<u8>) -> Address {
    let provider = ProviderBuilder::new().connect_http(anvil.endpoint_url());
    let creation = TransactionRequest::default()
        .from(anvil.addresses()[0])
        .with_deploy_code(code);
    let receipt = provider
        .send_transaction(creation)
        .await
        .unwrap()
        .get_receipt()
        .await
        .unwrap();
    receipt.contract_address.unwrap()
}

#[tokio::test]
async fn sp1s_zkvm_tee_verifier_takes_only_sp1s_groth16_verifier_and_its_proofs() {
    let anvil = anvil(None);
    // SP1's Groth16 verifier of the circuit v6.1.0, from the Foundry build.
    let code = bytes(&artifact("SP1VerifierGroth16.sol", "SP1Verifier")["bytecode"]["object"]);
    let groth16 = create(&anvil, code).await.to_string();

    // Nothing is deployed for another ZK verifier: an address without code, another verifier,
    // such as zkvm-tee's `Sp1TeeVerifier`, whose `VERIFIER_HASH` is zkvm-tee's, or one with the
    // release's `VERIFIER_HASH` that has no vk root, or whose proofs must carry another.
    let code = bytes(&artifact("Sp1TeeVerifier.sol", "Sp1TeeVerifier")["bytecode"]["object"]);
    let registry = Address::ZERO.into_word();
    let tee = create(&anvil, [&code[..], &registry[..]].concat()).await;
    let hash = B256::from(GROTH16_VERIFIER_HASH);
    let code = bytes(
        &artifact("Sp1VerifierWithoutVkRoot.sol", "Sp1VerifierWithoutVkRoot")["bytecode"]["object"],
    );
    let without_root = create(&anvil, [&code[..], &hash[..]].concat()).await;
    let code = bytes(
        &artifact(
            "Sp1VerifierOfOtherCircuits.sol",
            "Sp1VerifierOfOtherCircuits",
        )["bytecode"]["object"],
    );
    let other_root = B256::repeat_byte(1);
    let other_circuits = create(&anvil, [&code[..], &hash[..], &other_root[..]].concat()).await;
    let provider = ProviderBuilder::new().connect_http(anvil.endpoint_url());
    let nonce = provider
        .get_transaction_count(anvil.addresses()[0])
        .await
        .unwrap();
    for (zk_verifier, expected) in [
        (
            "0x000000000000000000000000000000000000dEaD",
            "gave no VERIFIER_HASH",
        ),
        (&tee.to_string(), "is not SP1's Groth16 verifier"),
        (&without_root.to_string(), "gave no VK_ROOT"),
        (&other_circuits.to_string(), "its VK_ROOT is"),
    ] {
        let args = ["--zkvm", "sp1", "--zk-verifier", zk_verifier];
        refused(try_deploy(&anvil, &args).await, expected);
    }
    let sent = provider
        .get_transaction_count(anvil.addresses()[0])
        .await
        .unwrap();
    assert_eq!(sent, nonce);

    let args = ["--zkvm", "sp1", "--zk-verifier", &groth16];
    let sp1 = simulated_with(&anvil, &args, "zkvm-tee-cli sp1 test", 8).await;
    assert!(!sp1.deployment.zk_verifier_mock);
    assert!(sp1.deployment.to_string().contains("SP1VerifierGroth16"));
    let verifier = sp1.deployment.zkvm_tee_verifier;
    let (leaf_vkey, leaf_values, leaf_proof) = fixture("leaf");
    let (nested_vkey, nested_values, nested_proof) = fixture("nested");
    for (vkey, values, proof) in [
        (leaf_vkey, &leaf_values, &leaf_proof),
        (nested_vkey, &nested_values, &nested_proof),
    ] {
        let both = [&sp1_seal(&sp1.key, vkey, values)[..], proof].concat();
        verify_sp1(&anvil, verifier, vkey, values, &both)
            .await
            .unwrap();
    }
    // The leaf's statement with the nested root's proof, and the leaf's proof under a seal of
    // other public values.
    let seal = sp1_seal(&sp1.key, leaf_vkey, &leaf_values);
    let mixed = [&seal[..], &nested_proof].concat();
    refused(
        verify_sp1(&anvil, verifier, leaf_vkey, &leaf_values, &mixed).await,
        "ProofInvalid",
    );
    let other = [&sp1_seal(&sp1.key, leaf_vkey, b"other")[..], &leaf_proof].concat();
    refused(
        verify_sp1(&anvil, verifier, leaf_vkey, b"other", &other).await,
        "ProofInvalid",
    );
    // The proof alone.
    refused(
        verify_sp1(&anvil, verifier, leaf_vkey, &leaf_values, &leaf_proof).await,
        "SealSelector",
    );
}

/// RISC Zero's `RiscZeroGroth16Verifier` 3.2.0 from the Foundry build, deployed with this control
/// root and BN254 control ID.
async fn risc0_groth16(
    anvil: &AnvilInstance,
    control_root: B256,
    bn254_control_id: B256,
) -> String {
    let code = bytes(
        &artifact("RiscZeroGroth16Verifier.sol", "RiscZeroGroth16Verifier")["bytecode"]["object"],
    );
    let code = [&code[..], &control_root[..], &bn254_control_id[..]].concat();
    create(anvil, code).await.to_string()
}

/// The image ID, journal and seal of the RISC Zero difftest's real Groth16 root
/// (`contracts/test/fixtures/risc0-groth16`).
fn risc0_fixture(name: &str) -> (Digest, Vec<u8>, Vec<u8>) {
    let path = format!(
        "{}/../test/fixtures/risc0-groth16/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let image: [u8; 32] = bytes(&json["imageId"]).try_into().unwrap();
    (
        Digest::from(image),
        bytes(&json["journal"]),
        bytes(&json["seal"]),
    )
}

/// `verify` of a RISC Zero statement: its image ID, journal and seal.
async fn verify_risc0(
    anvil: &AnvilInstance,
    verifier: Address,
    image: Digest,
    journal: &[u8],
    seal: &[u8],
) -> anyhow::Result<()> {
    let args = [
        "--zkvm",
        "risc0",
        "--verifier",
        &verifier.to_string(),
        "--image-id",
        &hex::encode(image.as_bytes()),
        "--journal",
        &hex::encode(journal),
        "--seal",
        &hex::encode(seal),
    ];
    verify(anvil, &args).await
}

#[tokio::test]
async fn risc0s_zkvm_tee_verifier_takes_only_risc_zeros_groth16_verifier_and_its_proofs() {
    let anvil = anvil(None);
    // With `ControlID.sol` of risc0-ethereum v3.2.0, and with 3.1.0's control root and BN254
    // control ID, which give another selector.
    let groth16 = risc0_groth16(
        &anvil,
        b256!("361e9e5b78c94f38bce5bb51b4c8c0464ade2e6b1a57500bb857a33443d0d775"),
        b256!("069736019ab50c2bf9a78b88153699c17a334997fa665f1cfd9fc8853dcf901b"),
    )
    .await;
    let other = risc0_groth16(
        &anvil,
        b256!("e6feef13db7aed4a731c7b0852de1f5c89b137726073f625d05333184d3a551d"),
        b256!("0ac2eaf9d5ae64ffb75c4747fde32456e9ee6db3b32350cb2a0614ba91d081de"),
    )
    .await;

    // Nothing is deployed for another ZK verifier: an address without code, or the Groth16
    // verifier of other parameters.
    let provider = ProviderBuilder::new().connect_http(anvil.endpoint_url());
    let nonce = provider
        .get_transaction_count(anvil.addresses()[0])
        .await
        .unwrap();
    for (zk_verifier, expected) in [
        (
            "0x000000000000000000000000000000000000dEaD",
            "gave no SELECTOR",
        ),
        (
            &other,
            "is not RISC Zero's Groth16 verifier of the enclave's release",
        ),
    ] {
        let args = ["--zkvm", "risc0", "--zk-verifier", zk_verifier];
        refused(try_deploy(&anvil, &args).await, expected);
    }
    let sent = provider
        .get_transaction_count(anvil.addresses()[0])
        .await
        .unwrap();
    assert_eq!(sent, nonce);

    // The difftest's Groth16 root with the TEE seal of a simulated enclave of the zkvm-tee
    // verifier's registry; the proof verifies no other claim.
    let args = ["--zkvm", "risc0", "--zk-verifier", &groth16];
    let risc0 = simulated_with(&anvil, &args, "zkvm-tee-cli risc0 test", 9).await;
    assert!(
        risc0
            .deployment
            .to_string()
            .contains("RiscZeroGroth16Verifier")
    );
    let verifier = risc0.deployment.zkvm_tee_verifier;
    let (image, journal, proof) = risc0_fixture("nested");
    let tee = |journal: &[u8]| {
        let claim = ok_claim_digest(image, journal_digest(journal));
        TeeReceipt::sign(&risc0.key, claim, PeerTimes::NONE).seal(&[])
    };
    let both = [&tee(&journal)[..], &proof].concat();
    verify_risc0(&anvil, verifier, image, &journal, &both)
        .await
        .unwrap();
    let other = [&tee(b"other")[..], &proof].concat();
    refused(
        verify_risc0(&anvil, verifier, image, b"other", &other).await,
        "VerificationFailed",
    );
}

#[tokio::test]
async fn nitro_validator_registration_caches_the_certificate_chain() {
    let anvil = anvil_at_generation();
    let args = [
        "--zkvm",
        "risc0",
        "--deploy-mock-zk-verifier",
        "--scheme",
        "nitro-validator",
    ];
    let deployment = deploy(&anvil, &args).await;
    let registry = deployment.registry.to_string();
    allow(&anvil, &["--registry", &registry, "--document", GENERATION])
        .await
        .unwrap();

    // Any sender: the second account caches the chain and registers.
    let args = [
        "--registry",
        &registry,
        "--scheme",
        "nitro-validator",
        GENERATION,
    ];
    let registered = register(&anvil, 1, &args).await.unwrap();
    let document = std::fs::read(GENERATION).unwrap();
    let key = KeyDocument::verify(&document, Root::AWS).unwrap();
    assert_eq!(registered.signer, key.signer);
    assert_eq!(registered.expires_at_ms, key.issued_at_ms + KEY_LIFETIME_MS);
    // Every CA below the root, then the leaf, then the registration, each within one
    // transaction's limit.
    let chain = Chain::of(&document).unwrap();
    let mut steps: Vec<Step> = (1..chain.cabundle.len()).map(Step::CacheCa).collect();
    steps.extend([Step::CacheLeaf, Step::Register]);
    let sent: Vec<Step> = registered
        .transactions
        .iter()
        .map(|(step, _)| *step)
        .collect();
    assert_eq!(sent, steps);
    assert!(
        registered
            .transactions
            .iter()
            .all(|(_, sent)| sent.gas_used <= TX_CAP)
    );
    // `CertManager` holds each certificate under the key the command looks it up by.
    let provider = ProviderBuilder::new().connect_http(anvil.endpoint_url());
    let registry_contract = ZkvmTeeNitroValidatorRegistry::new(deployment.registry, &provider);
    let cert_manager = CertManager::new(
        registry_contract.CERT_MANAGER().call().await.unwrap(),
        &provider,
    );
    for certificate in chain.cabundle[1..].iter().chain([&chain.leaf]) {
        let key = cache_key(certificate).unwrap();
        let cached = cert_manager.loadVerified(key).call().await.unwrap();
        assert_eq!(cached.pubKey.len(), 96);
    }

    // Again: the key is known, so nothing is sent.
    let error = register(&anvil, 1, &args).await.unwrap_err();
    assert!(
        format!("{error:#}").contains("already registered"),
        "{error:#}"
    );
}

#[tokio::test]
async fn no_certificate_is_paid_for_a_key_the_registry_refuses() {
    let anvil = anvil_at_generation();
    let args = [
        "--zkvm",
        "risc0",
        "--deploy-mock-zk-verifier",
        "--scheme",
        "nitro-validator",
    ];
    let deployment = deploy(&anvil, &args).await;
    let registry = deployment.registry.to_string();
    let args = [
        "--registry",
        &registry,
        "--scheme",
        "nitro-validator",
        GENERATION,
    ];
    let refused = async || format!("{:#}", register(&anvil, 1, &args).await.unwrap_err());
    // The measurement is not allowed yet; then the key is revoked.
    let error = refused().await;
    assert!(error.contains("does not allow the measurement"), "{error}");
    allow(&anvil, &["--registry", &registry, "--document", GENERATION])
        .await
        .unwrap();
    let document = std::fs::read(GENERATION).unwrap();
    let signer = KeyDocument::verify(&document, Root::AWS)
        .unwrap()
        .signer
        .to_string();
    ethereum(
        &anvil,
        Some(0),
        "revoke",
        &["--registry", &registry, &signer],
    )
    .run()
    .await
    .unwrap();
    let error = refused().await;
    assert!(error.contains("is revoked"), "{error}");

    let provider = ProviderBuilder::new().connect_http(anvil.endpoint_url());
    let registry_contract = ZkvmTeeNitroValidatorRegistry::new(deployment.registry, &provider);
    let cert_manager = CertManager::new(
        registry_contract.CERT_MANAGER().call().await.unwrap(),
        &provider,
    );
    let chain = Chain::of(&document).unwrap();
    for certificate in chain.cabundle[1..].iter().chain([&chain.leaf]) {
        let key = cache_key(certificate).unwrap();
        let cached = cert_manager.loadVerified(key).call().await.unwrap();
        assert!(cached.pubKey.is_empty());
    }
}

#[tokio::test]
async fn nitro_validator_checks_kms_sealed_key_policy_before_caching() {
    let document = std::fs::read(KMS_SEALED_GENERATION).unwrap();
    let key = KeyDocument::verify(&document, Root::AWS).unwrap();
    assert!(key.kms_sealed);
    // Ten seconds after the document was issued, while its leaf is valid.
    let anvil = anvil(Some(key.issued_at_ms / 1000 + 10));
    let mut scheme = vec![
        "--zkvm",
        "risc0",
        "--deploy-mock-zk-verifier",
        "--scheme",
        "nitro-validator",
    ];
    let accepting = deploy(&anvil, &scheme).await;
    scheme.push("--no-kms-sealed-keys");
    let refusing = deploy(&anvil, &scheme).await;
    let provider = ProviderBuilder::new().connect_http(anvil.endpoint_url());
    let chain = Chain::of(&document).unwrap();
    for (deployment, accepted) in [(&refusing, false), (&accepting, true)] {
        let registry = deployment.registry.to_string();
        let args = ["--registry", &registry, "--document", KMS_SEALED_GENERATION];
        allow(&anvil, &args).await.unwrap();
        let args = [
            "--registry",
            &registry,
            "--scheme",
            "nitro-validator",
            KMS_SEALED_GENERATION,
        ];
        let registered = register(&anvil, 1, &args).await;
        let contract = ZkvmTeeNitroValidatorRegistry::new(deployment.registry, &provider);
        let cert_manager =
            CertManager::new(contract.CERT_MANAGER().call().await.unwrap(), &provider);
        let leaf = cache_key(&chain.leaf).unwrap();
        let cached = cert_manager.loadVerified(leaf).call().await.unwrap();
        if accepted {
            let registered = registered.unwrap();
            assert_eq!(registered.signer, key.signer);
            assert!(registered.kms_sealed);
            assert_eq!(cached.pubKey.len(), 96);
        } else {
            // Refused before any certificate is paid for.
            let error = format!("{:#}", registered.unwrap_err());
            assert!(error.contains("registers no KMS-sealed key"), "{error}");
            assert!(cached.pubKey.is_empty());
        }
    }
}

#[tokio::test]
async fn registration_requires_registrar_role() {
    let anvil = anvil_at_generation();
    let deployment = deploy(&anvil, &["--zkvm", "risc0", "--deploy-mock-zk-verifier"]).await;
    let registry = deployment.registry.to_string();
    allow(&anvil, &["--registry", &registry, "--document", GENERATION])
        .await
        .unwrap();

    // A sender without `REGISTRAR_ROLE` is refused, until it is granted the role.
    let args = ["--registry", &registry, GENERATION];
    let error = register(&anvil, 1, &args).await.unwrap_err();
    assert!(
        format!("{error:#}").contains("AccessControlUnauthorizedAccount"),
        "{error:#}"
    );
    let other = anvil.addresses()[1].to_string();
    ethereum(
        &anvil,
        Some(0),
        "grant-role",
        &["--registry", &registry, "registrar", &other],
    )
    .run()
    .await
    .unwrap();
    let registered = register(&anvil, 1, &args).await.unwrap();
    let document = std::fs::read(GENERATION).unwrap();
    let key = KeyDocument::verify(&document, Root::AWS).unwrap();
    assert_eq!(registered.signer, key.signer);
    assert_eq!(registered.expires_at_ms, key.issued_at_ms + KEY_LIFETIME_MS);
    assert_eq!(registered.transactions.len(), 1);
    assert_eq!(registered.transactions[0].0, Step::Register);
}

#[test]
fn only_key_documents_register() {
    let error = KeyDocument::verify(CLAIM, Root::AWS).unwrap_err();
    assert!(error.to_string().contains("not a key document"), "{error}");
    let chain = Chain::of(CLAIM).unwrap();
    assert_eq!(chain.cabundle[0], zkvm_tee_nitro::document::AWS_NITRO_ROOT);
}
