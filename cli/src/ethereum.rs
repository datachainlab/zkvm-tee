//! Deploy and operate the registry and verifier contracts using generated ABI bindings.
//!
//! `deploy` gives the sender every role of the new registry: the admin, `POLICY_ROLE`,
//! `PAUSER_ROLE`, `REVOKER_ROLE` and, with `--scheme registrar`, `REGISTRAR_ROLE`. Hand them to
//! other accounts with `grant-role` and `revoke-role`. Each command prints its result on the
//! standard output, and logs its transactions to the standard error.
//!
//! `deploy` deploys the zkvm-tee verifier of the zkVM it is given (`--zkvm`, required) with a new
//! registry, so that each zkVM's verifier has a registry of its own, which allows only that zkVM's
//! measurements: a verifier then relies only on the images whose receipts it accepts. `verify`
//! requires the zkVM of its statement too. The registry's commands take a registry of either zkVM.
//!
//! A command that changes a registry asks `--registry` for its key lifetime first, and reads the
//! state that it asked for after its transaction: a transaction to an address without code, as
//! on a chain where the registry is not, succeeds and changes nothing. Only `--chain-id` tells
//! the registry apart from one at the same address on another chain.
use crate::contracts::{
    mock_sp1_verifier::MockSp1Verifier::{self, MockSp1VerifierErrors},
    risc_zero_mock_verifier::RiscZeroMockVerifier::{self, RiscZeroMockVerifierErrors},
};
use crate::{
    Zkvm,
    contracts::{
        cert_manager::CertManager::{self, CertManagerErrors},
        nitro_validator::NitroValidator,
        p384_verifier::P384Verifier,
        risc0_zkvm_tee_verifier::Risc0ZkvmTeeVerifier::{self, Risc0ZkvmTeeVerifierErrors},
        sp1_zkvm_tee_verifier::Sp1ZkvmTeeVerifier,
        zkvm_tee_nitro_validator_registry::ZkvmTeeNitroValidatorRegistry,
        zkvm_tee_registry::ZkvmTeeRegistry::{self, ZkvmTeeRegistryInstance},
        zkvm_tee_trusted_registrar_registry::ZkvmTeeTrustedRegistrarRegistry::{
            self, ZkvmTeeTrustedRegistrarRegistryErrors,
        },
    },
    nitro::eif_pcrs,
    output::yes,
    register::{Registered, register_by_registrar, register_with_nitro_validator},
    root,
};
use alloy::primitives::FixedBytes;
use alloy::{
    contract::{CallBuilder, CallDecoder},
    network::EthereumWallet,
    primitives::{Address, B256, Bytes, TxHash},
    providers::{
        Provider, ProviderBuilder, WalletProvider,
        fillers::{BlobGasFiller, CachedNonceManager, ChainIdFiller, GasFiller, NonceFiller},
    },
    signers::local::{MnemonicBuilder, PrivateKeySigner, coins_bip39::English},
    sol_types::{Revert, SolError, SolInterface},
};
use anyhow::{Context as _, Result, anyhow, bail, ensure};
use clap::{ArgGroup, Args, Subcommand, ValueEnum};
use serde::Serialize;
use std::{fmt, path::PathBuf, str::FromStr};
use zkvm_tee_attest::NO_EXPIRY;
use zkvm_tee_risc0::{GROTH16_SELECTOR, journal_digest};
use zkvm_tee_sp1::{GROTH16_VERIFIER_HASH, GROTH16_VK_ROOT};
use zkvm_tee_types::{Measurement, NO_PEERS};

/// The key lifetime of a new registry, unless `--max-age-ms` or `--no-key-expiry` says otherwise:
/// 30 days.
const DEFAULT_MAX_AGE_MS: u64 = 30 * 24 * 60 * 60 * 1_000;

alloy::sol! {
    /// The errors of SP1's `SP1VerifierGroth16` v6.1.0 and of its gnark verifier.
    #[derive(Debug)]
    interface Sp1Groth16Errors {
        error WrongVerifierSelector(bytes4 received, bytes4 expected);
        error InvalidExitCode();
        error InvalidProof();
        error InvalidVkRoot();
        error PublicInputNotInField();
        error ProofInvalid();
    }

    /// An SP1 verifier that names the hash of its verifying key and the root of the recursion
    /// verifying keys that its proofs must carry, as `SP1VerifierGroth16` does.
    #[sol(rpc)]
    interface Sp1VerifierWithHash {
        function VERIFIER_HASH() external pure returns (bytes32);
        function VK_ROOT() external pure returns (bytes32);
    }
}

#[derive(Debug, Subcommand)]
pub enum EthereumCommand {
    /// Deploy a registry and one zkVM's zkvm-tee verifier, which uses that registry and the zkVM's
    /// ZK verifier: a `Risc0ZkvmTeeVerifier` with RISC Zero's Groth16 verifier, or an
    /// `Sp1ZkvmTeeVerifier` with SP1's. The sender gets every role of the registry.
    Deploy(Deploy),
    /// Register an enclave's signing key by its generation document (`nitro init
    /// --document FILE`).
    Register(Register),
    /// Allow a measurement's documents to register keys and its unexpired, unrevoked keys to
    /// become active (`POLICY_ROLE`).
    AllowMeasurement(AllowMeasurement),
    /// Refuse a measurement's documents and deactivate all its registered keys until it is
    /// allowed again (`POLICY_ROLE`).
    DisallowMeasurement {
        #[command(flatten)]
        tx: RegistryTx,
        /// The measurement digest, as `nitro measurement` prints it.
        measurement: B256,
    },
    /// Set the key lifetime of keys registered from now on, and of the peer evidence of every
    /// receipt (`POLICY_ROLE`).
    SetMaxAge {
        #[command(flatten)]
        tx: RegistryTx,
        /// In milliseconds, at least 1.
        #[arg(
            required_unless_present = "no_key_expiry",
            value_parser = clap::value_parser!(u64).range(1..),
        )]
        max_age_ms: Option<u64>,
        /// Keys registered from now on never expire, and neither does peer evidence.
        #[arg(long, conflicts_with = "max_age_ms")]
        no_key_expiry: bool,
    },
    /// Revoke keys, registered or not: they are never active again (`REVOKER_ROLE`).
    Revoke {
        #[command(flatten)]
        tx: RegistryTx,
        #[arg(required = true)]
        signers: Vec<Address>,
    },
    /// Stop registration and acceptance at once (`PAUSER_ROLE`).
    Pause(RegistryTx),
    /// Resume registration and acceptance: unexpired, unrevoked keys of allowed measurements
    /// are active again (`POLICY_ROLE`).
    Unpause(RegistryTx),
    /// Grant a role of the registry (its admin).
    GrantRole(RoleChange),
    /// Revoke a role of the registry (its admin).
    RevokeRole(RoleChange),
    /// A key's state in the registry.
    Signer(Signer),
    /// Verify a seal with a zkvm-tee verifier (`Risc0ZkvmTeeVerifier` or `Sp1ZkvmTeeVerifier`)
    /// in a read-only call.
    Verify(Verify),
}

impl EthereumCommand {
    /// # Errors
    /// The command failed.
    pub async fn run(self) -> Result<()> {
        match self {
            Self::Deploy(deploy) => {
                let deployment = deploy.run().await?;
                if deploy.json {
                    println!("{}", serde_json::to_string(&deployment)?);
                } else {
                    print!("{deployment}");
                }
            }
            Self::Register(register) => {
                let registered = register.run().await?;
                println!("signer      {}", registered.signer);
                println!("kms_sealed  {}", yes(registered.kms_sealed));
                println!("expires     {}", expires(registered.expires_at_ms));
            }
            Self::AllowMeasurement(allow) => {
                println!("allowed {}", allow.run().await?.digest());
            }
            Self::DisallowMeasurement { tx, measurement } => {
                let contract = tx.contract().await?;
                let call = contract.disallowMeasurement(measurement);
                tx.sender.send("disallowMeasurement", call).await?;
                ensure!(
                    !contract.isMeasurementAllowed(measurement).call().await?,
                    "the registry still allows {measurement}"
                );
            }
            Self::SetMaxAge {
                tx,
                max_age_ms,
                no_key_expiry,
            } => {
                let max_age_ms = if no_key_expiry {
                    NO_EXPIRY
                } else {
                    max_age_ms.context("name a key lifetime, or --no-key-expiry")?
                };
                let contract = tx.contract().await?;
                tx.sender
                    .send("setMaxAge", contract.setMaxAge(max_age_ms))
                    .await?;
                let set = contract.maxAgeMs().call().await?;
                ensure!(
                    set == max_age_ms,
                    "the registry's key lifetime is {set} ms, not {max_age_ms} ms"
                );
            }
            Self::Revoke { tx, signers } => {
                let contract = tx.contract().await?;
                tx.sender
                    .send("revoke", contract.revoke(signers.clone()))
                    .await?;
                for signer in signers {
                    ensure!(
                        contract.signers(signer).call().await?.revoked,
                        "the registry has not revoked {signer}"
                    );
                }
            }
            Self::Pause(tx) => {
                let contract = tx.contract().await?;
                tx.sender.send("pause", contract.pause()).await?;
                ensure!(
                    contract.paused().call().await?,
                    "the registry is not paused"
                );
            }
            Self::Unpause(tx) => {
                let contract = tx.contract().await?;
                tx.sender.send("unpause", contract.unpause()).await?;
                ensure!(
                    !contract.paused().call().await?,
                    "the registry is still paused"
                );
            }
            Self::GrantRole(change) => change.run(true).await?,
            Self::RevokeRole(change) => change.run(false).await?,
            Self::Signer(query) => print!("{}", query.run().await?),
            Self::Verify(verify) => {
                verify.run().await?;
                println!("accepted");
            }
        }
        Ok(())
    }
}

#[derive(Debug, Args)]
pub struct EthereumOpts {
    /// URL of the Ethereum RPC endpoint.
    #[arg(long, default_value = "http://localhost:8545")]
    pub rpc_url: String,
    /// The chain that the RPC endpoint must serve, and for which transactions are signed. Without
    /// it, the endpoint is trusted to serve the intended chain: another chain may hold a contract
    /// at the same address.
    #[arg(long, value_name = "ID")]
    pub chain_id: Option<u64>,
}

impl EthereumOpts {
    async fn provider(&self) -> Result<impl Provider + Clone> {
        let provider = ProviderBuilder::new().connect_http(self.rpc_url.parse()?);
        self.check_chain(&provider).await?;
        Ok(provider)
    }

    /// Refuse an endpoint of a chain other than `--chain-id`, before any other call.
    async fn check_chain(&self, provider: &impl Provider) -> Result<()> {
        if let Some(expected) = self.chain_id {
            let chain_id = provider
                .get_chain_id()
                .await
                .context("ask the RPC endpoint for its chain")?;
            ensure!(
                chain_id == expected,
                "the RPC endpoint serves chain {chain_id}, not --chain-id {expected}"
            );
        }
        Ok(())
    }
}

/// The sender's key. Prefer the environment variables to the arguments, which other users of the
/// machine may see.
#[derive(Args)]
#[command(group(
    ArgGroup::new("wallet_source")
        .args(["mnemonic", "private_key"])
        .required(true)
        .multiple(false)
))]
pub struct WalletOpts {
    /// Mnemonic of the sender.
    #[arg(long, env = "ZKVM_TEE_MNEMONIC", hide_env_values = true)]
    pub mnemonic: Option<String>,
    /// Index of the sender's key in the mnemonic.
    #[arg(long, default_value_t = 0)]
    pub mnemonic_index: u32,
    /// Private key of the sender (hex).
    #[arg(long, env = "ZKVM_TEE_PRIVATE_KEY", hide_env_values = true)]
    pub private_key: Option<String>,
}

/// Without the secrets.
impl fmt::Debug for WalletOpts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WalletOpts")
            .field("mnemonic", &self.mnemonic.as_ref().map(|_| "…"))
            .field("mnemonic_index", &self.mnemonic_index)
            .field("private_key", &self.private_key.as_ref().map(|_| "…"))
            .finish()
    }
}

impl WalletOpts {
    fn wallet(&self) -> Result<EthereumWallet> {
        if let Some(phrase) = self.mnemonic.as_deref() {
            let signer = MnemonicBuilder::<English>::default()
                .phrase(phrase)
                .index(self.mnemonic_index)?
                .build()?;
            return Ok(EthereumWallet::from(signer));
        }
        let key = self
            .private_key
            .as_deref()
            .ok_or_else(|| anyhow!("no wallet source provided"))?;
        let signer = PrivateKeySigner::from_str(key.strip_prefix("0x").unwrap_or(key))?;
        Ok(EthereumWallet::from(signer))
    }
}

/// Who sends transactions, and where.
#[derive(Debug, Args)]
pub struct Sender {
    #[command(flatten)]
    pub ethereum: EthereumOpts,
    #[command(flatten)]
    pub wallet: WalletOpts,
    /// Confirmations to wait for after each transaction.
    #[arg(long, default_value_t = 1)]
    pub required_confirmations: u64,
}

impl Sender {
    /// The provider of the recommended fillers, but whose transactions carry the chain ID of
    /// `--chain-id` when given: the recommended filler asks the endpoint again when it fills the
    /// first transaction, and the endpoint may serve another chain by then.
    fn connect(&self) -> Result<impl Provider + WalletProvider + Clone> {
        Ok(ProviderBuilder::new()
            .disable_recommended_fillers()
            .filler(GasFiller)
            .filler(BlobGasFiller::default())
            .filler(NonceFiller::<CachedNonceManager>::default())
            .filler(ChainIdFiller::new(self.ethereum.chain_id))
            .wallet(self.wallet.wallet()?)
            .connect_http(self.ethereum.rpc_url.parse()?))
    }

    async fn provider(&self) -> Result<impl Provider + WalletProvider + Clone> {
        let provider = self.connect()?;
        self.ethereum.check_chain(&provider).await?;
        Ok(provider)
    }

    async fn send<P: Provider, D: CallDecoder>(
        &self,
        what: &str,
        call: CallBuilder<P, D>,
    ) -> Result<Sent> {
        send(what, call, self.required_confirmations).await
    }
}

/// A transaction to a registry.
#[derive(Debug, Args)]
pub struct RegistryTx {
    #[command(flatten)]
    pub sender: Sender,
    /// The registry's address.
    #[arg(long)]
    pub registry: Address,
}

impl RegistryTx {
    /// The sender's provider, once `--registry` answers as a registry: a transaction to an address
    /// without code, as on a chain where the registry is not, succeeds and changes nothing.
    async fn provider(&self) -> Result<impl Provider + WalletProvider + Clone> {
        let provider = self.sender.provider().await?;
        ZkvmTeeRegistry::new(self.registry, &provider)
            .maxAgeMs()
            .call()
            .await
            .map_err(|_| anyhow!("--registry {} is not a zkvm-tee registry", self.registry))?;
        Ok(provider)
    }

    /// The registry's functions that every scheme has.
    async fn contract(
        &self,
    ) -> Result<ZkvmTeeRegistryInstance<impl Provider + WalletProvider + Clone>> {
        Ok(ZkvmTeeRegistry::new(self.registry, self.provider().await?))
    }
}

/// The authentication method fixed when a registry is deployed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scheme {
    /// `ZkvmTeeTrustedRegistrarRegistry` trusts the registrar to verify documents offchain
    /// under the AWS Nitro root.
    Registrar,
    /// `ZkvmTeeNitroValidatorRegistry`: base/nitro-validator verifies documents onchain, under
    /// the AWS Nitro root.
    NitroValidator,
}

#[derive(Debug, Args)]
#[command(group(
    ArgGroup::new("zk")
        .args(["zk_verifier", "deploy_mock_zk_verifier"])
        .required(true)
))]
pub struct Deploy {
    #[command(flatten)]
    pub sender: Sender,
    /// The zkVM whose verifier to deploy. Each zkVM's verifier needs a registry of its own, which
    /// allows only that zkVM's measurements.
    #[arg(long, value_enum)]
    pub zkvm: Zkvm,
    /// How the registry authenticates documents.
    #[arg(long, value_enum, default_value_t = Scheme::Registrar)]
    pub scheme: Scheme,
    #[command(flatten)]
    pub key_lifetime: KeyLifetime,
    /// Register only keys that never leave their enclave. By default the registry also accepts
    /// keys sealed with AWS KMS (`nitro init --kms`). This choice is fixed at deployment.
    #[arg(long)]
    pub no_kms_sealed_keys: bool,
    /// With `--scheme nitro-validator`: an existing `NitroValidator`, instead of a new one with
    /// its `CertManager` and `P384Verifier`.
    #[arg(long, value_name = "ADDRESS")]
    pub nitro_validator: Option<Address>,
    /// The ZK verifier that the zkvm-tee verifier asks to verify the zkVM's proof: RISC Zero's
    /// `RiscZeroGroth16Verifier` of the enclave's RISC Zero release, or SP1's `SP1VerifierGroth16`
    /// of the enclave's SP1 release. Never a `RiscZeroVerifierRouter` or an `SP1VerifierGateway`,
    /// whose routes may change.
    #[arg(long, value_name = "ADDRESS")]
    pub zk_verifier: Option<Address>,
    /// Deploy a mock ZK verifier instead, whose proofs anyone can make: for development only.
    /// RISC Zero's `RiscZeroMockVerifier` accepts the seal `0x00000000 || claimDigest`, the
    /// digest of the receipt claim, and SP1's `MockSp1Verifier` the proof
    /// `0x00000000 || programVKey || sha256(publicValues)`.
    #[arg(long)]
    pub deploy_mock_zk_verifier: bool,
    /// Print the addresses as JSON.
    #[arg(long)]
    pub json: bool,
}

/// How long the keys of a new registry are valid.
#[derive(Debug, Args)]
pub struct KeyLifetime {
    /// The key lifetime: how long a key's generation document is valid after its issue time, in
    /// milliseconds, at least 1.
    #[arg(
        long,
        default_value_t = DEFAULT_MAX_AGE_MS,
        value_parser = clap::value_parser!(u64).range(1..),
    )]
    pub max_age_ms: u64,
    /// Keys never expire: they stop only when revoked, when their measurement is disallowed, or
    /// while the registry is paused.
    #[arg(long, conflicts_with = "max_age_ms")]
    pub no_key_expiry: bool,
}

impl KeyLifetime {
    /// The registry's `maxAgeMs`.
    const fn max_age_ms(&self) -> u64 {
        if self.no_key_expiry {
            NO_EXPIRY
        } else {
            self.max_age_ms
        }
    }
}

/// The deployed contracts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Deployment {
    /// The zkVM of the verifier.
    pub zkvm: Zkvm,
    pub scheme: Scheme,
    pub registry: Address,
    /// The registry registers the keys that enclaves sealed with AWS KMS.
    pub accept_kms_sealed_keys: bool,
    /// `Risc0ZkvmTeeVerifier` or `Sp1ZkvmTeeVerifier`, which applications call: it requires both
    /// a TEE receipt and a zkVM proof of the same claim.
    pub zkvm_tee_verifier: Address,
    /// The ZK verifier that the zkvm-tee verifier asks to verify the proof.
    pub zk_verifier: Address,
    /// The ZK verifier is a mock, whose proofs anyone can make.
    pub zk_verifier_mock: bool,
    pub nitro_validator: Option<Address>,
}

impl fmt::Display for Deployment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let registry = match self.scheme {
            Scheme::Registrar => "ZkvmTeeTrustedRegistrarRegistry",
            Scheme::NitroValidator => "ZkvmTeeNitroValidatorRegistry",
        };
        let (zkvm_tee_verifier, zk_verifier) = match (self.zkvm, self.zk_verifier_mock) {
            (Zkvm::Risc0, false) => ("Risc0ZkvmTeeVerifier", "RiscZeroGroth16Verifier"),
            (Zkvm::Risc0, true) => ("Risc0ZkvmTeeVerifier", "RiscZeroMockVerifier"),
            (Zkvm::Sp1, false) => ("Sp1ZkvmTeeVerifier", "SP1VerifierGroth16"),
            (Zkvm::Sp1, true) => ("Sp1ZkvmTeeVerifier", "MockSp1Verifier"),
        };
        writeln!(f, "{registry:<31} {}", self.registry)?;
        writeln!(
            f,
            "{:<31} {}",
            "KMS-sealed keys",
            if self.accept_kms_sealed_keys {
                "registered"
            } else {
                "not registered"
            }
        )?;
        writeln!(f, "{zkvm_tee_verifier:<31} {}", self.zkvm_tee_verifier)?;
        writeln!(f, "{zk_verifier:<31} {}", self.zk_verifier)?;
        if let Some(validator) = self.nitro_validator {
            writeln!(f, "{:<31} {validator}", "NitroValidator")?;
        }
        Ok(())
    }
}

impl Deploy {
    /// The options that go together, as the command line requires them of a `Deploy` that a
    /// caller builds itself.
    /// # Errors
    /// Not exactly one of `--zk-verifier` and `--deploy-mock-zk-verifier`, or `--nitro-validator`
    /// without `--scheme nitro-validator`.
    pub fn check(&self) -> Result<()> {
        ensure!(
            self.zk_verifier.is_some() != self.deploy_mock_zk_verifier,
            "give exactly one of --zk-verifier and --deploy-mock-zk-verifier"
        );
        ensure!(
            self.nitro_validator.is_none() || self.scheme == Scheme::NitroValidator,
            "--nitro-validator is for --scheme nitro-validator"
        );
        Ok(())
    }

    /// # Errors
    /// The options do not go together ([`Deploy::check`]), `--zk-verifier` is not the zkVM's
    /// Groth16 verifier of the enclave's release, or a deployment or a role grant failed.
    pub async fn run(&self) -> Result<Deployment> {
        self.check()?;
        let provider = self.sender.provider().await?;
        // Before any transaction, so that nothing is deployed for a wrong ZK verifier.
        if let Some(zk_verifier) = self.zk_verifier {
            match self.zkvm {
                Zkvm::Risc0 => check_risc0_groth16(&provider, zk_verifier).await?,
                Zkvm::Sp1 => check_sp1_groth16(&provider, zk_verifier).await?,
            }
        }
        let (registry, nitro_validator) = self.registry(&provider).await?;
        let (zk_verifier, zk_verifier_mock) = match self.zk_verifier {
            Some(zk_verifier) => (zk_verifier, false),
            None => (self.mock_zk_verifier(&provider).await?, true),
        };
        let zkvm_tee_verifier = self
            .zkvm_tee_verifier(&provider, registry, zk_verifier)
            .await?;
        Ok(Deployment {
            zkvm: self.zkvm,
            scheme: self.scheme,
            registry,
            accept_kms_sealed_keys: !self.no_kms_sealed_keys,
            zkvm_tee_verifier,
            zk_verifier,
            zk_verifier_mock,
            nitro_validator,
        })
    }

    /// Deploy the contract that `builder` creates.
    async fn create<P: Provider, D: CallDecoder>(
        &self,
        name: &str,
        builder: CallBuilder<P, D>,
    ) -> Result<Address> {
        self.sender
            .send(name, builder)
            .await?
            .contract
            .with_context(|| format!("{name}: no contract address"))
    }

    /// Deploy the registry, and its `NitroValidator` unless `--nitro-validator` names one, and
    /// grant the sender every role of the registry.
    async fn registry(
        &self,
        provider: &(impl Provider + WalletProvider),
    ) -> Result<(Address, Option<Address>)> {
        let sender = provider.default_signer_address();
        let max_age_ms = self.key_lifetime.max_age_ms();
        let accept_kms_sealed_keys = !self.no_kms_sealed_keys;
        let (registry, nitro_validator) = match self.scheme {
            Scheme::Registrar => {
                let builder = ZkvmTeeTrustedRegistrarRegistry::deploy_builder(
                    provider,
                    sender,
                    max_age_ms,
                    accept_kms_sealed_keys,
                );
                (
                    self.create("ZkvmTeeTrustedRegistrarRegistry", builder)
                        .await?,
                    None,
                )
            }
            Scheme::NitroValidator => {
                let validator = if let Some(validator) = self.nitro_validator {
                    validator
                } else {
                    let builder = P384Verifier::deploy_builder(provider);
                    let p384 = self.create("P384Verifier", builder).await?;
                    let builder = CertManager::deploy_builder(provider, p384, sender, sender);
                    let cert_manager = self.create("CertManager", builder).await?;
                    let builder = NitroValidator::deploy_builder(provider, cert_manager, p384);
                    self.create("NitroValidator", builder).await?
                };
                let builder = ZkvmTeeNitroValidatorRegistry::deploy_builder(
                    provider,
                    sender,
                    max_age_ms,
                    accept_kms_sealed_keys,
                    validator,
                );
                let registry = self
                    .create("ZkvmTeeNitroValidatorRegistry", builder)
                    .await?;
                (registry, Some(validator))
            }
        };

        let contract = ZkvmTeeRegistry::new(registry, provider);
        let mut roles = vec![
            contract.POLICY_ROLE().call().await?,
            contract.PAUSER_ROLE().call().await?,
            contract.REVOKER_ROLE().call().await?,
        ];
        if self.scheme == Scheme::Registrar {
            let registrar = ZkvmTeeTrustedRegistrarRegistry::new(registry, provider);
            roles.push(registrar.REGISTRAR_ROLE().call().await?);
        }
        for role in roles {
            self.sender
                .send("grantRole", contract.grantRole(role, sender))
                .await?;
        }
        Ok((registry, nitro_validator))
    }

    /// Deploy the zkVM's mock ZK verifier.
    async fn mock_zk_verifier(&self, provider: &impl Provider) -> Result<Address> {
        match self.zkvm {
            Zkvm::Risc0 => {
                let builder = RiscZeroMockVerifier::deploy_builder(provider, FixedBytes([0; 4]));
                self.create("RiscZeroMockVerifier", builder).await
            }
            Zkvm::Sp1 => {
                let builder = MockSp1Verifier::deploy_builder(provider, FixedBytes([0; 4]));
                self.create("MockSp1Verifier", builder).await
            }
        }
    }

    /// Deploy the zkVM's zkvm-tee verifier with `registry` and `zk_verifier`.
    async fn zkvm_tee_verifier(
        &self,
        provider: &impl Provider,
        registry: Address,
        zk_verifier: Address,
    ) -> Result<Address> {
        match self.zkvm {
            Zkvm::Risc0 => {
                let builder = Risc0ZkvmTeeVerifier::deploy_builder(provider, registry, zk_verifier);
                self.create("Risc0ZkvmTeeVerifier", builder).await
            }
            Zkvm::Sp1 => {
                let builder = Sp1ZkvmTeeVerifier::deploy_builder(provider, registry, zk_verifier);
                self.create("Sp1ZkvmTeeVerifier", builder).await
            }
        }
    }
}

/// A ZK verifier that gave no value of `getter`, which `whose` Groth16 verifier has. The call's
/// error tells a contract without the getter, or an address without code, from a chain that did
/// not answer.
fn no_getter(
    zk_verifier: Address,
    getter: &str,
    whose: &str,
    error: &alloy::contract::Error,
) -> anyhow::Error {
    anyhow!(
        "--zk-verifier {zk_verifier} gave no {getter}, which {whose} Groth16 verifier has: {error}"
    )
}

/// Refuse a RISC Zero ZK verifier other than RISC Zero's Groth16 verifier of the enclave's
/// release, whose selector the prover's seals begin with: a router has no `SELECTOR`, and
/// another verifier, such as an earlier Groth16 verifier or a mock, has another.
/// This catches a wrong address, not a contract made to answer this selector.
async fn check_risc0_groth16(provider: &impl Provider, zk_verifier: Address) -> Result<()> {
    // `RiscZeroMockVerifier` has the `SELECTOR()` of every `IRiscZeroSelectable`.
    let selector = RiscZeroMockVerifier::new(zk_verifier, provider)
        .SELECTOR()
        .call()
        .await
        .map_err(|error| no_getter(zk_verifier, "SELECTOR", "RISC Zero's", &error))?;
    let expected = FixedBytes(GROTH16_SELECTOR);
    ensure!(
        selector == expected,
        "--zk-verifier {zk_verifier} is not RISC Zero's Groth16 verifier of the enclave's \
         release: its SELECTOR is {selector}, not {expected}"
    );
    Ok(())
}

/// Refuse an SP1 ZK verifier other than SP1's Groth16 verifier of the enclave's release: a
/// gateway has no `VERIFIER_HASH`, and another verifier, such as zkvm-tee's TEE verifier or the
/// Groth16 verifier of other circuits, has another hash or another `VK_ROOT`.
/// This catches a wrong address, not a contract made to answer these values.
async fn check_sp1_groth16(provider: &impl Provider, zk_verifier: Address) -> Result<()> {
    let verifier = Sp1VerifierWithHash::new(zk_verifier, provider);
    let hash = verifier
        .VERIFIER_HASH()
        .call()
        .await
        .map_err(|error| no_getter(zk_verifier, "VERIFIER_HASH", "SP1's", &error))?;
    let expected = B256::from(GROTH16_VERIFIER_HASH);
    ensure!(
        hash == expected,
        "--zk-verifier {zk_verifier} is not SP1's Groth16 verifier of the enclave's release: its \
         VERIFIER_HASH is {hash}, not {expected}"
    );
    let root = verifier
        .VK_ROOT()
        .call()
        .await
        .map_err(|error| no_getter(zk_verifier, "VK_ROOT", "SP1's", &error))?;
    let expected = B256::from(GROTH16_VK_ROOT);
    ensure!(
        root == expected,
        "--zk-verifier {zk_verifier} is not SP1's Groth16 verifier of the enclave's release: its \
         VK_ROOT is {root}, not {expected}"
    );
    Ok(())
}

#[derive(Debug, Args)]
pub struct Register {
    #[command(flatten)]
    pub tx: RegistryTx,
    /// The registry's scheme.
    #[arg(long, value_enum, default_value_t = Scheme::Registrar)]
    pub scheme: Scheme,
    /// The document is a simulated enclave's: verify it under the simulation root, whose key is
    /// public, instead of the AWS Nitro root. Only for a registry for development: the registry
    /// trusts its registrar to verify every document under the AWS Nitro root.
    #[arg(long)]
    pub simulation: bool,
    /// The generation document, as `nitro init --document FILE` writes it.
    pub document: PathBuf,
}

impl Register {
    /// # Errors
    /// The document does not verify, or the registration failed.
    pub async fn run(&self) -> Result<Registered> {
        let document = std::fs::read(&self.document)
            .with_context(|| format!("read {}", self.document.display()))?;
        let provider = self.tx.provider().await?;
        let confirmations = self.tx.sender.required_confirmations;
        match self.scheme {
            Scheme::Registrar => {
                register_by_registrar(
                    &provider,
                    self.tx.registry,
                    &document,
                    root(self.simulation),
                    confirmations,
                )
                .await
            }
            Scheme::NitroValidator => {
                ensure!(
                    !self.simulation,
                    "--simulation requires --scheme registrar: the Nitro validator verifies \
                     documents under the AWS Nitro root"
                );
                register_with_nitro_validator(&provider, self.tx.registry, &document, confirmations)
                    .await
            }
        }
    }
}

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("source").args(["eif", "document"]).required(true)))]
pub struct AllowMeasurement {
    #[command(flatten)]
    pub tx: RegistryTx,
    /// The EIF's measurement: the output of `nitro-cli build-enclave` or `nitro-cli
    /// describe-eif`, in JSON.
    #[arg(long, value_name = "FILE")]
    pub eif: Option<PathBuf>,
    /// The measurement in an enclave's document, which must verify under the AWS Nitro root.
    #[arg(long, value_name = "FILE")]
    pub document: Option<PathBuf>,
    /// The document is a simulated enclave's: verify it under the simulation root, whose key is
    /// public, instead of the AWS Nitro root. Anyone can make such a document, with any PCRs:
    /// allow its measurement only in a registry for development.
    #[arg(long, conflicts_with = "eif")]
    pub simulation: bool,
    /// Allow the all-zero PCRs of debug enclaves, whatever their image, whose memory the host
    /// can read: for development only.
    #[arg(long)]
    pub debug: bool,
}

impl AllowMeasurement {
    /// The PCRs to allow.
    fn pcrs(&self) -> Result<[[u8; 48]; 3]> {
        if let Some(eif) = &self.eif {
            return eif_pcrs(eif);
        }
        let file = self.document.as_ref().context("no --eif or --document")?;
        let document = std::fs::read(file).with_context(|| format!("read {}", file.display()))?;
        let evidence = zkvm_tee_nitro::evidence_under(&document, root(self.simulation))
            .map_err(|error| anyhow!("{}: {error}", file.display()))?;
        let Measurement::Nitro { pcr0, pcr1, pcr2 } = evidence.measurement else {
            bail!("{}: not a Nitro measurement", file.display());
        };
        Ok([pcr0, pcr1, pcr2])
    }

    /// # Errors
    /// The PCRs cannot be read, are a debug enclave's without `--debug`, or the transaction
    /// failed.
    pub async fn run(&self) -> Result<Measurement> {
        let [pcr0, pcr1, pcr2] = self.pcrs()?;
        ensure!(
            self.debug || [pcr0, pcr1, pcr2] != [[0; 48]; 3],
            "all-zero PCRs allow every debug enclave, whatever its image: pass --debug to allow \
             them, for development only"
        );
        let contract = self.tx.contract().await?;
        let call = contract.allowMeasurement(
            Bytes::copy_from_slice(&pcr0),
            Bytes::copy_from_slice(&pcr1),
            Bytes::copy_from_slice(&pcr2),
        );
        self.tx.sender.send("allowMeasurement", call).await?;
        let measurement = Measurement::Nitro { pcr0, pcr1, pcr2 };
        let digest = B256::from(measurement.digest().0);
        ensure!(
            contract.isMeasurementAllowed(digest).call().await?,
            "the registry does not allow {digest}"
        );
        Ok(measurement)
    }
}

/// A role of the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Role {
    /// Grants and revokes the roles.
    Admin,
    /// Allows and disallows measurements, sets the key lifetime, and unpauses.
    Policy,
    Pauser,
    Revoker,
    /// Verifies documents offchain and registers their keys with `--scheme registrar`.
    Registrar,
}

#[derive(Debug, Args)]
pub struct RoleChange {
    #[command(flatten)]
    pub tx: RegistryTx,
    #[arg(value_enum)]
    pub role: Role,
    pub account: Address,
}

impl RoleChange {
    async fn run(&self, grant: bool) -> Result<()> {
        let registry = self.tx.contract().await?;
        let role = match self.role {
            Role::Admin => registry.DEFAULT_ADMIN_ROLE().call().await?,
            Role::Policy => registry.POLICY_ROLE().call().await?,
            Role::Pauser => registry.PAUSER_ROLE().call().await?,
            Role::Revoker => registry.REVOKER_ROLE().call().await?,
            Role::Registrar => {
                ZkvmTeeTrustedRegistrarRegistry::new(self.tx.registry, registry.provider())
                    .REGISTRAR_ROLE()
                    .call()
                    .await?
            }
        };
        if grant {
            let call = registry.grantRole(role, self.account);
            self.tx.sender.send("grantRole", call).await?;
        } else {
            let call = registry.revokeRole(role, self.account);
            self.tx.sender.send("revokeRole", call).await?;
        }
        let holds = registry.hasRole(role, self.account).call().await?;
        ensure!(
            holds == grant,
            "{} {} the {:?} role",
            self.account,
            if holds {
                "still holds"
            } else {
                "does not hold"
            },
            self.role
        );
        Ok(())
    }
}

/// A key's state in a registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent registry flags can hold simultaneously; active is their combined verdict"
)]
pub struct SignerState {
    /// The generating enclave's measurement; zero for a key that never registered.
    pub measurement: B256,
    /// Zero for a key that never registered.
    pub expires_at_ms: u64,
    pub revoked: bool,
    /// The registry's current policy for this measurement.
    pub measurement_allowed: bool,
    pub paused: bool,
    /// Whether a receipt of the key that relies on no peer is accepted at the latest block.
    pub active: bool,
}

impl fmt::Display for SignerState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.expires_at_ms == 0 {
            writeln!(f, "registered no")?;
        } else {
            writeln!(f, "registered yes, expires {}", expires(self.expires_at_ms))?;
            writeln!(f, "measurement {}", self.measurement)?;
            writeln!(f, "measurement allowed {}", yes(self.measurement_allowed))?;
        }
        writeln!(f, "revoked    {}", yes(self.revoked))?;
        writeln!(f, "paused     {}", yes(self.paused))?;
        writeln!(f, "active     {}", yes(self.active))
    }
}

/// When a key expires, as a registry records it.
fn expires(expires_at_ms: u64) -> String {
    if expires_at_ms == NO_EXPIRY {
        "never".to_owned()
    } else {
        format!("at {expires_at_ms} ms")
    }
}

#[derive(Debug, Args)]
pub struct Signer {
    #[command(flatten)]
    pub ethereum: EthereumOpts,
    /// The registry's address.
    #[arg(long)]
    pub registry: Address,
    pub signer: Address,
}

impl Signer {
    /// # Errors
    /// A call failed.
    pub async fn run(&self) -> Result<SignerState> {
        let registry = ZkvmTeeRegistry::new(self.registry, self.ethereum.provider().await?);
        let known = registry.signers(self.signer).call().await?;
        let active = registry.isActive(self.signer, NO_PEERS);
        Ok(SignerState {
            measurement: known.measurement,
            expires_at_ms: known.expiresAtMs,
            revoked: known.revoked,
            measurement_allowed: registry
                .isMeasurementAllowed(known.measurement)
                .call()
                .await?,
            paused: registry.paused().call().await?,
            active: active.call().await?,
        })
    }
}

/// The statement of the zkVM: RISC Zero's (`--image-id` and `--journal`) or SP1's
/// (`--program-vkey` and `--public-values`), which must match `--zkvm`.
#[derive(Debug, Args)]
#[command(group(ArgGroup::new("statement").args(["image_id", "program_vkey"])))]
pub struct Verify {
    #[command(flatten)]
    pub ethereum: EthereumOpts,
    /// The zkVM of the statement and of the verifier.
    #[arg(long, value_enum)]
    pub zkvm: Zkvm,
    /// The zkvm-tee verifier: `Risc0ZkvmTeeVerifier` for RISC Zero, `Sp1ZkvmTeeVerifier` for SP1.
    #[arg(long)]
    pub verifier: Address,
    /// The RISC Zero program's image ID, as `nitro attest --zkvm risc0` prints it.
    #[arg(long, requires = "journal", required_if_eq("zkvm", "risc0"))]
    pub image_id: Option<B256>,
    /// The journal, in hex, as `nitro attest --zkvm risc0` prints it.
    #[arg(long, requires = "image_id")]
    pub journal: Option<Bytes>,
    /// The SP1 program's verifying key, as `nitro attest --zkvm sp1` prints it.
    #[arg(long, requires = "public_values", required_if_eq("zkvm", "sp1"))]
    pub program_vkey: Option<B256>,
    /// The public values, in hex, as `nitro attest --zkvm sp1` prints them.
    #[arg(long, requires = "program_vkey")]
    pub public_values: Option<Bytes>,
    /// The TEE seal, as `nitro attest` prints it, followed by the zkVM's proof.
    #[arg(long)]
    pub seal: Bytes,
}

impl Verify {
    /// # Errors
    /// The address is not a zkvm-tee verifier, the verifier refuses the seal, or the call failed.
    pub async fn run(&self) -> Result<()> {
        let provider = self.ethereum.provider().await?;
        // A verifier returns nothing when it accepts, as does an address without code or with a
        // fallback that accepts any call: ask for the verifier's registry and ZK verifier first.
        // Every zkvm-tee verifier has both; a verifier of the TEE receipt alone has no `INNER()`.
        let verifier = Risc0ZkvmTeeVerifier::new(self.verifier, &provider);
        let (registry, inner) = (
            verifier.REGISTRY().call().await,
            verifier.INNER().call().await,
        );
        ensure!(
            registry.is_ok() && inner.is_ok(),
            "{} is not a zkvm-tee verifier",
            self.verifier
        );
        match (
            self.zkvm,
            self.image_id,
            &self.journal,
            self.program_vkey,
            &self.public_values,
        ) {
            (Zkvm::Risc0, Some(image_id), Some(journal), None, None) => {
                let journal = B256::from_slice(journal_digest(journal).as_bytes());
                Risc0ZkvmTeeVerifier::new(self.verifier, &provider)
                    .verify(self.seal.clone(), image_id, journal)
                    .call()
                    .await
                    .map_err(|error| explain("verify", &error))?;
            }
            (Zkvm::Sp1, None, None, Some(program_vkey), Some(public_values)) => {
                Sp1ZkvmTeeVerifier::new(self.verifier, &provider)
                    .verifyProof(program_vkey, public_values.clone(), self.seal.clone())
                    .call()
                    .await
                    .map_err(|error| explain("verifyProof", &error))?;
            }
            _ => bail!(
                "give --zkvm risc0 with --image-id and --journal, or --zkvm sp1 with \
                 --program-vkey and --public-values"
            ),
        }
        Ok(())
    }
}

/// A mined transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sent {
    pub hash: TxHash,
    pub gas_used: u64,
    /// The contract it created.
    pub contract: Option<Address>,
}

/// Send `call`, wait for `confirmations`, require that it succeeded, and log it to the standard
/// error.
pub(crate) async fn send<P: Provider, D: CallDecoder>(
    what: impl fmt::Display,
    call: CallBuilder<P, D>,
    confirmations: u64,
) -> Result<Sent> {
    let receipt = call
        .send()
        .await
        .map_err(|error| explain(&what, &error))?
        .with_required_confirmations(confirmations)
        .get_receipt()
        .await
        .with_context(|| format!("{what}: wait for the receipt"))?;
    let hash = receipt.transaction_hash;
    ensure!(receipt.status(), "{what}: transaction {hash} reverted");
    eprintln!("{:<31} {hash} (gas {})", what.to_string(), receipt.gas_used);
    Ok(Sent {
        hash,
        gas_used: receipt.gas_used,
        contract: receipt.contract_address,
    })
}

/// The reason a call reverted, decoded where the contracts declare it: the trusted registrar
/// registry's errors include those of every registry, and `Risc0ZkvmTeeVerifier`'s those of
/// SP1's zkvm-tee verifier, which shares the seal's errors. SP1's Groth16 verifier and the mock
/// SP1 verifier declare their own, and RISC Zero's mock verifier those of its Groth16 verifier.
fn explain(what: impl fmt::Display, error: &alloy::contract::Error) -> anyhow::Error {
    let Some(data) = error.as_revert_data() else {
        return anyhow!("{what}: {error}");
    };
    let reason = Revert::abi_decode(&data)
        .map(|revert| revert.reason)
        .or_else(|_| {
            ZkvmTeeTrustedRegistrarRegistryErrors::abi_decode(&data).map(|e| format!("{e:?}"))
        })
        .or_else(|_| CertManagerErrors::abi_decode(&data).map(|e| format!("{e:?}")))
        .or_else(|_| Risc0ZkvmTeeVerifierErrors::abi_decode(&data).map(|e| format!("{e:?}")))
        .or_else(|_| {
            Sp1Groth16Errors::Sp1Groth16ErrorsErrors::abi_decode(&data).map(|e| format!("{e:?}"))
        });
    let reason = reason
        .or_else(|_| MockSp1VerifierErrors::abi_decode(&data).map(|e| format!("{e:?}")))
        .or_else(|_| RiscZeroMockVerifierErrors::abi_decode(&data).map(|e| format!("{e:?}")));
    let reason = reason.unwrap_or_else(|_| alloy::hex::encode_prefixed(&data));
    anyhow!("{what}: reverted: {reason}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Command};
    use alloy::{
        consensus::{Transaction as _, TxEnvelope},
        eips::Decodable2718 as _,
        network::TransactionBuilder as _,
        rpc::types::TransactionRequest,
    };
    use clap::Parser as _;
    use serde_json::{Value, json};
    use std::{
        io::{BufRead as _, BufReader, Read as _, Write as _},
        net::{TcpListener, TcpStream},
    };

    const KEY: &str = "0x0000000000000000000000000000000000000000000000000000000000000001";

    /// `ethereum pause`, of the registry at address 1 and from `KEY`, with `options`.
    fn pause(options: &str) -> EthereumCommand {
        let registry = Address::with_last_byte(1);
        let line =
            format!("zkvm-tee ethereum pause --private-key {KEY} --registry {registry} {options}");
        match Cli::try_parse_from(line.split_whitespace())
            .unwrap()
            .command
        {
            Command::Ethereum(command) => command,
            Command::Nitro(_) => unreachable!(),
        }
    }

    /// The JSON body of the HTTP request on `stream`.
    fn request(stream: &TcpStream) -> Value {
        let mut reader = BufReader::new(stream);
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    /// Answer `request` on `stream` with `result`, and close the connection.
    fn respond(mut stream: &TcpStream, request: &Value, result: &Value) {
        let body = json!({"jsonrpc": "2.0", "id": request["id"], "result": result}).to_string();
        write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
             connection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    }

    /// With `--chain-id`, a transaction is signed for that chain, and the endpoint is not asked
    /// for its chain again: it might serve another one by then, as this endpoint says it does.
    #[tokio::test]
    async fn transactions_carry_the_chain_of_chain_id() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        // The raw transaction that it receives; any call other than `eth_sendRawTransaction` and
        // `eth_chainId` fails the test.
        let endpoint = std::thread::spawn(move || {
            for stream in listener.incoming() {
                let stream = stream.unwrap();
                let request = request(&stream);
                let (result, raw) = match request["method"].as_str().unwrap() {
                    "eth_chainId" => (json!("0x63"), None),
                    "eth_sendRawTransaction" => {
                        let raw = request["params"][0].as_str().unwrap().to_owned();
                        (json!(format!("0x{}", "11".repeat(32))), Some(raw))
                    }
                    other => panic!("{other} was asked"),
                };
                respond(&stream, &request, &result);
                if let Some(raw) = raw {
                    return raw;
                }
            }
            unreachable!()
        });
        let EthereumCommand::Pause(tx) = pause(&format!("--rpc-url {url} --chain-id 7")) else {
            unreachable!()
        };
        let provider = tx.sender.connect().unwrap();
        let transaction = TransactionRequest::default()
            .with_to(Address::ZERO)
            .with_nonce(0)
            .with_gas_limit(21_000)
            .with_max_fee_per_gas(1)
            .with_max_priority_fee_per_gas(1);
        let sent = provider.send_transaction(transaction).await.unwrap();
        assert_eq!(*sent.tx_hash(), B256::repeat_byte(0x11));
        let raw = alloy::hex::decode(endpoint.join().unwrap()).unwrap();
        let signed = TxEnvelope::decode_2718(&mut raw.as_slice()).unwrap();
        assert_eq!(signed.chain_id(), Some(7));
    }

    /// An endpoint of another chain stops the command before anything else is asked, and the
    /// command's own error names the two chains, not the RPC URL, which may carry a key.
    #[tokio::test]
    async fn chain_mismatch_reports_ids_without_exposing_rpc_url() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/v2/secret?key=secret",
            listener.local_addr().unwrap()
        );
        let endpoint = std::thread::spawn(move || {
            let stream = listener.incoming().next().unwrap().unwrap();
            let request = request(&stream);
            assert_eq!(request["method"], "eth_chainId");
            respond(&stream, &request, &json!("0x63"));
        });
        let error = pause(&format!("--rpc-url {url} --chain-id 7"))
            .run()
            .await
            .unwrap_err();
        let shown = format!("{error:?}");
        assert!(
            shown.contains("the RPC endpoint serves chain 99, not --chain-id 7"),
            "{shown}"
        );
        assert!(!shown.contains("secret"), "{shown}");
        // Only now: a command that failed before it asked would leave the endpoint waiting.
        endpoint.join().unwrap();
    }
}
