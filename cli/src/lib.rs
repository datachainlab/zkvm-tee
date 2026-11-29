//! Command-line tools for enclave operations and onchain receipt verification:
//! - [`nitro`]: zkvm-tee enclaves on AWS Nitro Enclaves, from their parent instance, and simulated
//!   ones on any machine (`nitro simulate-enclave`); the measurement of an EIF; and the KMS key
//!   that seals enclave keys.
//! - `ethereum` (default feature, for deployers, registrars and the policy roles): deployment,
//!   key registration, registry policy, and seals verified onchain.
//! - `nitro serve` (default feature `serve`, for an enclave's parent instance): the host server.
//!
//! Disabling default features builds only the other Nitro operations.
//!
//! Both zkVMs' enclaves and verifiers are supported. Every command that depends on the zkVM
//! requires it, `--zkvm risc0` or `--zkvm sp1` ([`Zkvm`]): no command picks one by default.
//! Each zkVM's verifier is deployed on a registry of its own.
//!
//! A simulated enclave makes Nitro documents under a simulation root whose key is public, so they
//! prove nothing: anyone can make one, with any PCRs. Only `--simulation` verifies documents
//! under that root for development. In production, `--scheme registrar` trusts the registrar to
//! verify every document under the AWS Nitro root. Likewise, only
//! `--deploy-mock-zk-verifier` deploys a mock ZK verifier.
#[allow(clippy::all, clippy::pedantic)]
#[cfg(feature = "ethereum")]
#[path = "bindings.rs"]
pub mod contracts;
#[cfg(feature = "ethereum")]
pub mod ethereum;
mod files;
pub mod nitro;
mod output;
#[cfg(feature = "ethereum")]
pub mod register;
pub mod sealing;
#[cfg(feature = "serve")]
pub mod serve;

use anyhow::{Context as _, Result};
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use zkvm_tee_attest::Verifiers;
use zkvm_tee_nitro::{NitroVerifier, SimulatedNitroVerifier, document::Root};

#[derive(Debug, Parser)]
#[command(
    name = "zkvm-tee",
    version,
    about = "zkvm-tee: zkVM receipts signed in a TEE"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// zkvm-tee enclaves on AWS Nitro Enclaves, or simulated, and their KMS sealing.
    #[command(subcommand)]
    Nitro(nitro::NitroCommand),
    /// The registry and verifier contracts.
    #[cfg(feature = "ethereum")]
    #[command(subcommand)]
    Ethereum(ethereum::EthereumCommand),
}

impl Cli {
    /// # Errors
    /// The command failed.
    #[cfg(feature = "ethereum")]
    pub async fn run(self) -> Result<()> {
        match self.command {
            Command::Nitro(command) => command.run(),
            Command::Ethereum(command) => command.run().await,
        }
    }

    /// # Errors
    /// The Nitro command failed.
    #[cfg(not(feature = "ethereum"))]
    pub fn run(self) -> Result<()> {
        let Command::Nitro(command) = self.command;
        command.run()
    }
}

/// The zkVM of an enclave, of a statement, or of the verifiers to deploy: `--zkvm`, which has no
/// default, so that an operation for one zkVM never goes to the other's by omission. The
/// commands that do not depend on the zkVM do not take it: the enclave's own (`init`,
/// `identity`, `status` and the sealing) and the registry's, which checks measurements, not
/// zkVMs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize)]
pub enum Zkvm {
    #[value(name = "risc0")]
    #[serde(rename = "risc0")]
    Risc0,
    #[value(name = "sp1")]
    #[serde(rename = "sp1")]
    Sp1,
}

/// The root that Nitro documents verify under: the AWS Nitro root, or with `--simulation` the
/// simulation root.
pub(crate) const fn root(simulation: bool) -> Root {
    if simulation {
        Root::Simulation
    } else {
        Root::Aws
    }
}

/// The verifier of Nitro documents under [`root`].
pub(crate) fn verifiers(simulation: bool) -> Verifiers {
    if root(simulation) == Root::Simulation {
        Verifiers::default().with(SimulatedNitroVerifier)
    } else {
        Verifiers::default().with(NitroVerifier)
    }
}

/// The time (Unix milliseconds).
pub(crate) fn now_ms() -> Result<u64> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("the clock is before 1970")?;
    Ok(u64::try_from(elapsed.as_millis())?)
}

#[cfg(test)]
mod tests {
    use super::{Cli, Command, root};
    use clap::{CommandFactory, Parser, error::ErrorKind};
    use zkvm_tee_nitro::document::Root;

    fn parses(line: &str, expected: bool) {
        let parsed = Cli::try_parse_from(["zkvm-tee"].into_iter().chain(line.split(' ')));
        assert_eq!(parsed.is_ok(), expected, "{line}: {parsed:?}");
    }

    #[test]
    fn cli_definition_passes_clap_checks() {
        Cli::command().debug_assert();
    }

    #[test]
    fn commands_follow_the_ethereum_feature() {
        let simulated = format!(
            "nitro identity document.cbor --measurement {} --simulation",
            "00".repeat(32)
        );
        for line in [
            "nitro simulate-enclave --zkvm risc0",
            "nitro simulate-enclave --zkvm sp1",
            "nitro simulate-enclave --zkvm risc0 --boot --document D",
            simulated.as_str(),
            "nitro init vsock:16:5005 --document D --kms REGION --sealed FILE --proxy-port 8001",
            "nitro init vsock:16:5005 --document D --kms REGION --sealed FILE --external-proxy",
            "nitro sealing delete-kms-key arn:aws:kms:us-east-1:123456789012:key/1234abcd --signer 0x0000000000000000000000000000000000000002",
            "nitro sealing delete-kms-key arn:aws:kms:us-east-1:123456789012:key/1234abcd --signer 0x0000000000000000000000000000000000000002 --created-since 1800000000 --days 30",
            "nitro sealing signer 127.0.0.1:7000 --region REGION --measurement 0000000000000000000000000000000000000000000000000000000000000000",
            "nitro identity document.cbor --measurement 0000000000000000000000000000000000000000000000000000000000000000",
            "nitro identity --sealed sealed.bin --json",
            "nitro status vsock:16:5005",
            "nitro measurement describe-eif.json",
            "nitro attest --zkvm risc0 vsock:16:5005 guest.elf --stdin input.bin",
            "nitro attest --zkvm sp1 vsock:16:5005 guest.elf --stdin a.bin --stdin b.bin",
            "nitro attest --zkvm risc0 vsock:16:5005 guest.elf --json",
            "nitro init vsock:16:5005 --document D --json",
            "nitro attest --zkvm sp1 vsock:16:5005 guest.elf --signer 0x0000000000000000000000000000000000000002",
            "nitro status vsock:16:5005 --json",
        ] {
            parses(line, true);
        }
        let registry = "--registry=0x0000000000000000000000000000000000000001";
        let address = "0x0000000000000000000000000000000000000002";
        let word = format!("0x{}", "00".repeat(32));
        let deploy = "ethereum deploy --private-key=01";
        for line in [
            format!("{deploy} --zkvm risc0 --scheme registrar --zk-verifier {address}"),
            format!("{deploy} --zkvm risc0 --scheme nitro-validator --zk-verifier {address}"),
            format!("{deploy} --zkvm sp1 --zk-verifier {address}"),
            format!(
                "ethereum verify --zkvm risc0 --verifier {address} --image-id {word} --journal \
                 0x01 --seal 0x02"
            ),
            format!(
                "ethereum verify --zkvm sp1 --verifier {address} --program-vkey {word} \
                 --public-values 0x01 --seal 0x02"
            ),
            format!(
                "ethereum register --private-key=01 {registry} --scheme registrar document.cbor"
            ),
            format!(
                "ethereum register --private-key=01 {registry} --scheme nitro-validator document.cbor"
            ),
            format!("{deploy} --zkvm risc0 --deploy-mock-zk-verifier"),
            format!("{deploy} --zkvm sp1 --deploy-mock-zk-verifier"),
            format!(
                "ethereum allow-measurement --private-key=01 {registry} --document F --simulation"
            ),
            format!("ethereum register --private-key=01 {registry} --simulation F"),
        ] {
            parses(&line, cfg!(feature = "ethereum"));
        }
    }

    #[test]
    fn sealing_needs_the_image_that_the_credentials_serve() {
        // Before it connects: the enclave at the address would have its KMS requests signed.
        let line = "nitro init vsock:16:5005 --document D --kms us-east-1 --sealed FILE";
        let cli = Cli::try_parse_from(["zkvm-tee"].into_iter().chain(line.split(' '))).unwrap();
        let error = match cli.command {
            Command::Nitro(command) => command.run().unwrap_err(),
            #[cfg(feature = "ethereum")]
            Command::Ethereum(_) => unreachable!(),
        };
        assert!(
            error.to_string().contains("--kms needs --measurement"),
            "{error:#}"
        );
    }

    #[test]
    fn simulation_refuses_all_sealing_options() {
        let check = |command: &str| {
            let line = format!("{command} --simulation");
            parses(&line, true);
            for option in [
                "--kms REGION",
                "--sealed FILE",
                "--signer ADDRESS",
                "--external-proxy",
                "--proxy-port 8000",
            ] {
                parses(&format!("{line} {option}"), false);
            }
        };
        check("nitro init 127.0.0.1:5005 --document D");
        #[cfg(feature = "serve")]
        check(&format!(
            "nitro serve 127.0.0.1:5005 --document D --programs P --zkvm risc0 --measurement {}",
            "00".repeat(32)
        ));
    }

    #[test]
    fn only_kms_init_can_create_a_sealed_key() {
        let init = "nitro init vsock:16:5005 --document D";
        let create = "--create-sealed-key";
        parses(&format!("{init} {create}"), false);
        parses(&format!("{init} --simulation {create}"), false);
        parses(&format!("{init} --kms REGION {create}"), false);
        parses(&format!("{init} --sealed F {create}"), false);
        parses(&format!("{init} --sealed F --kms REGION {create}"), true);
        parses(
            &format!("{init} --sealed F --kms REGION {create} --simulation"),
            false,
        );
        #[cfg(feature = "serve")]
        {
            let serve = format!(
                "nitro serve vsock:16:5005 --document D --programs P --zkvm risc0 --measurement {} \
                 --sealed F --kms REGION",
                "00".repeat(32)
            );
            parses(&serve, true);
            parses(&format!("{serve} {create}"), false);
        }
    }

    #[test]
    fn json_takes_only_the_file_names_that_it_can_print() {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt as _};

        // Before it connects: a sealed key written under such a name could not be reported.
        let unprintable = OsString::from_vec(b"file-\xff".to_vec());
        let digest = "00".repeat(32);
        for line in [
            "nitro init 127.0.0.1:0 --json --document".to_owned(),
            format!(
                "nitro init 127.0.0.1:0 --json --document D --kms us-east-1 \
                 --measurement {digest} --sealed"
            ),
        ] {
            let line = ["zkvm-tee"].into_iter().chain(line.split(' '));
            let line = line.map(OsString::from).chain([unprintable.clone()]);
            let cli = Cli::try_parse_from(line).unwrap();
            let error = match cli.command {
                Command::Nitro(command) => command.run().unwrap_err(),
                #[cfg(feature = "ethereum")]
                Command::Ethereum(_) => unreachable!(),
            };
            assert!(error.to_string().contains("is not UTF-8"), "{error:#}");
        }
    }

    #[test]
    fn flags_that_would_do_nothing_are_refused() {
        for line in [
            "nitro init 127.0.0.1:5005 --document D --kms REGION --sealed FILE --simulation",
            "nitro init 127.0.0.1:5005",
            "nitro identity",
            "nitro identity document.cbor --sealed sealed.bin",
            "nitro simulate-enclave --zkvm risc0 --boot",
            "nitro simulate-enclave --zkvm risc0 --document D",
            "nitro attest --zkvm risc0 127.0.0.1:5005 guest.elf --signer 0x01",
            "ethereum allow-measurement --private-key=01 --registry=0x0000000000000000000000000000000000000001 --eif F --simulation",
            "ethereum deploy --private-key=01 --zkvm risc0 --zk-verifier=0x0000000000000000000000000000000000000001 --deploy-mock-zk-verifier",
            "nitro init 127.0.0.1:5005 --document D --proxy-port 8001",
            "nitro init vsock:16:5005 --document D --external-proxy",
            "nitro init 127.0.0.1:5005 --document D --sealed FILE",
            "nitro attest --zkvm zisk 127.0.0.1:5005 guest.elf",
            "nitro sealing delete-kms-key arn:aws:kms:us-east-1:123456789012:key/1234abcd",
        ] {
            parses(line, false);
        }
        // A statement of both zkVMs, half of one, none, or the other zkVM's.
        let verifier = "--verifier 0x0000000000000000000000000000000000000001 --seal 0x00";
        let word = "00".repeat(32);
        for zkvm in ["risc0", "sp1"] {
            for statement in [
                format!(
                    "--image-id {word} --journal 0x00 --program-vkey {word} --public-values 0x00"
                ),
                format!("--program-vkey {word}"),
                format!("--image-id {word} --public-values 0x00"),
                String::new(),
            ] {
                parses(
                    format!("ethereum verify --zkvm {zkvm} {verifier} {statement}").trim_end(),
                    false,
                );
            }
        }
        parses(
            &format!(
                "ethereum verify --zkvm risc0 {verifier} --program-vkey {word} --public-values 0x00"
            ),
            false,
        );
        parses(
            &format!("ethereum verify --zkvm sp1 {verifier} --image-id {word} --journal 0x00"),
            false,
        );
    }

    #[test]
    fn every_command_that_depends_on_the_zkvm_requires_it() {
        let word = "00".repeat(32);
        for (command, rest, enabled) in [
            ("nitro attest", "127.0.0.1:5005 guest.elf".to_owned(), true),
            ("nitro simulate-enclave", String::new(), true),
            (
                "ethereum deploy",
                "--private-key=01 --deploy-mock-zk-verifier".to_owned(),
                cfg!(feature = "ethereum"),
            ),
            (
                "ethereum verify",
                format!(
                    "--verifier 0x0000000000000000000000000000000000000001 --seal 0x00 \
                     --image-id {word} --journal 0x00"
                ),
                cfg!(feature = "ethereum"),
            ),
        ] {
            parses(format!("{command} --zkvm risc0 {rest}").trim_end(), enabled);
            let line = format!("zkvm-tee {command} {rest}");
            let error = Cli::try_parse_from(line.split_whitespace()).unwrap_err();
            if enabled {
                assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument, "{line}");
                assert!(error.to_string().contains("--zkvm"), "{line}: {error}");
            }
        }
    }

    #[test]
    fn attest_accepts_an_optional_data_limit() {
        let limit = |line: &str| {
            let command = Cli::try_parse_from(["zkvm-tee"].into_iter().chain(line.split(' ')));
            let Command::Nitro(crate::nitro::NitroCommand::Attest(attest)) =
                command.unwrap().command
            else {
                panic!("expected attest");
            };
            attest.max_data_bytes
        };
        for zkvm in ["risc0", "sp1"] {
            let line = format!("nitro attest --zkvm {zkvm} 127.0.0.1:5005 guest.elf");
            assert_eq!(limit(&line), None);
            let limited = format!("{line} --max-data-bytes 268435456");
            assert_eq!(limit(&limited), Some(256 << 20));
        }
    }

    /// A caller that builds a `Deploy` itself is held to the command line's choice of exactly one
    /// ZK verifier.
    #[cfg(feature = "ethereum")]
    #[test]
    fn deploy_takes_exactly_one_zk_verifier_from_any_caller() {
        let line =
            "zkvm-tee ethereum deploy --private-key=01 --zkvm risc0 --deploy-mock-zk-verifier";
        let Command::Ethereum(crate::ethereum::EthereumCommand::Deploy(mut deploy)) =
            Cli::try_parse_from(line.split_whitespace())
                .unwrap()
                .command
        else {
            panic!("expected deploy");
        };
        deploy.check().unwrap();
        deploy.deploy_mock_zk_verifier = false;
        assert!(deploy.check().is_err(), "no ZK verifier");
        deploy.zk_verifier = Some(alloy::primitives::Address::with_last_byte(1));
        deploy.check().unwrap();
        deploy.deploy_mock_zk_verifier = true;
        assert!(deploy.check().is_err(), "both");
    }

    #[test]
    fn each_zkvm_takes_only_its_own_options() {
        // An execution of `attest` or `serve`, with its standard inputs, arguments and variables.
        let job = |stdin: usize, args: &[&str], env: &[&str]| crate::nitro::Job {
            label: "guest".into(),
            elf: Vec::new().into(),
            stdin: vec![Vec::new(); stdin],
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
            env: env
                .iter()
                .map(|name| ((*name).to_owned(), "1".to_owned()))
                .collect(),
            max_data_bytes: None,
            max_cycles: None,
            peers: Vec::new(),
            claim_document: false,
        };
        job(1, &["1"], &["A"]).risc0().unwrap();
        job(2, &[], &[]).sp1().unwrap();
        assert!(job(2, &[], &[]).risc0().is_err());
        assert!(job(1, &["1"], &[]).sp1().is_err());
        assert!(job(1, &[], &["A"]).sp1().is_err());

        #[cfg(feature = "ethereum")]
        {
            let deploy = |line: &str| {
                let line = format!("zkvm-tee ethereum deploy --private-key=01 {line}");
                let command = Cli::try_parse_from(line.split_whitespace());
                let Command::Ethereum(crate::ethereum::EthereumCommand::Deploy(deploy)) =
                    command.unwrap().command
                else {
                    panic!("expected deploy");
                };
                deploy.check()
            };
            let address = "0x0000000000000000000000000000000000000001";
            // The same options name either zkVM's ZK verifier.
            for zkvm in ["risc0", "sp1"] {
                deploy(&format!("--zkvm {zkvm} --zk-verifier {address}")).unwrap();
                deploy(&format!("--zkvm {zkvm} --deploy-mock-zk-verifier")).unwrap();
            }
            let line = format!("--zkvm risc0 --zk-verifier {address} --nitro-validator {address}");
            assert!(deploy(&line).is_err(), "{line}");
            let parses = |line: &str| {
                Cli::try_parse_from(format!("zkvm-tee ethereum {line}").split_whitespace()).is_ok()
            };
            let deploying = "deploy --private-key=01 --zkvm risc0 --deploy-mock-zk-verifier";
            let setting = format!("set-max-age --private-key=01 --registry {address}");
            for accepted in [
                format!("{deploying} --max-age-ms 1"),
                format!("{deploying} --no-key-expiry"),
                format!("{setting} 1"),
                format!("{setting} --no-key-expiry"),
            ] {
                assert!(parses(&accepted), "{accepted}");
            }
            for refused in [
                format!("{deploying} --max-age-ms 0"),
                format!("{deploying} --max-age-ms 1 --no-key-expiry"),
                setting.clone(),
                format!("{setting} 0"),
                format!("{setting} 1 --no-key-expiry"),
            ] {
                assert!(!parses(&refused), "{refused}");
            }
            // A ZK verifier is required, and only one.
            for refused in [
                "deploy --private-key=01 --zkvm risc0".to_owned(),
                format!("{deploying} --zk-verifier {address}"),
            ] {
                assert!(!parses(&refused), "{refused}");
            }
        }
    }

    #[test]
    fn each_zkvm_simulates_its_own_enclave() {
        let binary = |line: &str| {
            let command = Cli::try_parse_from(["zkvm-tee"].into_iter().chain(line.split(' ')));
            let Command::Nitro(crate::nitro::NitroCommand::SimulateEnclave(simulate)) =
                command.unwrap().command
            else {
                panic!("expected simulate-enclave");
            };
            simulate.binary()
        };
        assert_eq!(
            binary("nitro simulate-enclave --zkvm risc0"),
            std::path::Path::new("target/risc0-simulation/release/zkvm-tee-risc0-nitro-enclave")
        );
        assert_eq!(
            binary("nitro simulate-enclave --zkvm sp1"),
            std::path::Path::new("target/sp1-simulation/release/zkvm-tee-sp1-nitro-enclave")
        );
        assert_eq!(
            binary("nitro simulate-enclave --zkvm sp1 --enclave-binary enclave"),
            std::path::Path::new("enclave")
        );
    }

    #[test]
    fn measurement_parser_requires_exactly_32_hex_bytes() {
        for digest in [
            "a1".repeat(32),
            format!("0x{}", "A1".repeat(32)),
            format!("0X{}", "A1".repeat(32)),
        ] {
            let cli = Cli::try_parse_from([
                "zkvm-tee",
                "nitro",
                "identity",
                "document.cbor",
                "--measurement",
                &digest,
            ])
            .unwrap();
            let Command::Nitro(crate::nitro::NitroCommand::Identity(identity)) = cli.command else {
                panic!("expected identity");
            };
            assert_eq!(identity.check.measurement.unwrap().0, [0xa1; 32]);
        }
        for digest in [
            "00".repeat(31),
            "00".repeat(33),
            "gg".repeat(32),
            "0".repeat(63),
        ] {
            parses(
                &format!("nitro identity document.cbor --measurement {digest}"),
                false,
            );
        }
    }

    #[test]
    fn simulation_trust_requires_an_explicit_choice() {
        let simulation = |line: &str| {
            let command = Cli::try_parse_from(["zkvm-tee"].into_iter().chain(line.split(' ')));
            let Command::Nitro(crate::nitro::NitroCommand::Identity(identity)) =
                command.unwrap().command
            else {
                panic!("expected identity");
            };
            identity.check.simulation
        };
        assert!(!simulation("nitro identity document.cbor"));
        assert!(simulation("nitro identity document.cbor --simulation"));
        assert!(matches!(root(false), Root::Aws));
        assert!(matches!(root(true), Root::Simulation));
    }
}
