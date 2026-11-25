//! `zkvm-tee nitro sealing` and `nitro init --kms`: enclave keys sealed with a data key of a KMS
//! key, which only enclaves of the same image can use, and only for the key's account.
//!
//! The enclave reaches KMS through a vsock port of its parent, which `init` relays to the key's
//! KMS endpoint while it boots the enclave (or a `vsock-proxy`, with `--external-proxy`). Its
//! requests are signed with the AWS credentials of this process's environment, or else of the
//! instance's IAM role (`IMDSv2`), or by a `sealing signer`, which signs only the enclave's
//! requests on its key. The signer needs
//! IAM permission for kms:DescribeKey, kms:GetKeyPolicy, kms:GenerateDataKey and kms:Decrypt on
//! the key, e.g. on keys tagged zkvm-tee=sealing. The required KMS policy is immutable: a rejected
//! key cannot be made compatible by changing its policy.
use crate::{
    files::{same_file, taken, write_new},
    nitro::{Client, eif_pcrs},
    output::{Output, Written},
};
use anyhow::{Context as _, Result, bail, ensure};
use clap::{Args, Subcommand};
use std::{
    fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
};
use zkvm_tee_host::{
    kms::{Signing, credentials, remote_signer, serve_signer, sign},
    relay,
};
use zkvm_tee_kms::{
    KeyArn,
    policy::{KEY_TAG, KeyMetadata, POLICY_ID, check_metadata, check_policy, key_policy},
};
use zkvm_tee_protocol::{SealedKey, Sealing};
use zkvm_tee_types::Evidence;

#[derive(Debug, Args)]
pub struct KmsOpts {
    /// Seal the enclave's key with a data key of this KMS key: if `--sealed FILE` does not
    /// exist, the enclave generates a key and seals it there; if it does, the enclave restores
    /// that key and returns its generation document.
    #[arg(
        long,
        value_name = "ARN",
        requires = "sealed",
        conflicts_with = "simulation"
    )]
    pub kms: Option<String>,
    /// The sealed key.
    #[arg(long, value_name = "FILE", requires = "kms")]
    pub sealed: Option<PathBuf>,
    /// The parent's vsock port for the enclave's KMS connections, which this process relays to
    /// the key's KMS endpoint while it boots the enclave.
    #[arg(long, default_value_t = 8000, requires = "kms")]
    pub proxy_port: u32,
    /// A `vsock-proxy` on the parent already relays the port to KMS: do not relay it here.
    #[arg(long, requires = "kms")]
    pub external_proxy: bool,
    /// Have the `sealing signer` at ADDRESS sign the enclave's KMS requests, instead of this
    /// process with its AWS credentials.
    #[arg(long, value_name = "ADDRESS", requires = "kms")]
    pub signer: Option<String>,
}

impl KmsOpts {
    /// Refuse `--sealed` and `--document` that name one file: the generation document written over
    /// the sealed key would leave nothing to restore the key from.
    pub(crate) fn check_document(&self, document: &Path) -> Result<()> {
        if let Some(sealed) = self.sealed.as_deref() {
            ensure!(
                !same_file(sealed, document)?,
                "--sealed and --document name the same file, {}: give each its own",
                sealed.display()
            );
        }
        Ok(())
    }

    /// `init --kms ARN`: boot the enclave at `address` with its key sealed or restored, for a
    /// generation document that the caller writes to `document`.
    pub(crate) fn init(
        &self,
        address: &str,
        client: &mut Client,
        arn: &str,
        document: &Path,
        out: &mut Output,
    ) -> Result<Evidence> {
        let file = self.sealed.as_deref().context("no --sealed")?;
        self.check_document(document)?;
        let arn = KeyArn::parse(arn)?;
        // A name that leads to no file, as a link to a missing one does, fails to read here: the
        // enclave would make a key that could not be written under that name.
        let sealed = if taken(file)? {
            let bytes = fs::read(file).with_context(|| format!("read {}", file.display()))?;
            Some(postcard::from_bytes::<SealedKey>(&bytes)?)
        } else {
            None
        };
        let restoring = sealed.is_some();
        let endpoint = format!("{}:443", arn.endpoint());
        let sealing = Sealing {
            key_arn: arn.to_string(),
            proxy_port: self.proxy_port,
            sealed,
        };
        let mut sign: Signing = if let Some(address) = &self.signer {
            Box::new(remote_signer(address.clone())?)
        } else {
            let credentials = aws_credentials()?;
            Box::new(move |request| sign(&credentials, &arn, request))
        };
        let boot = || client.init_sealed(Some(sealing), &mut *sign);
        let booted = match self.relay(address)? {
            Some(port) => relay::while_relaying(&port, &endpoint, boot),
            None => boot(),
        }?;
        match (&booted.sealed, restoring) {
            (Some(sealed), false) => {
                let sealed = postcard::to_allocvec(sealed)?;
                write_new(file, &sealed)?;
                let written = Written {
                    file,
                    bytes: sealed.len(),
                };
                out.put("sealed", serde_json::json!({"new": written}), || {
                    format!("sealed      a new key, written to {}", file.display())
                })?;
            }
            (None, true) => out.put("sealed", serde_json::json!({"restored": file}), || {
                format!("sealed      restored from {}", file.display())
            })?,
            _ => bail!("the enclave did not seal or restore a key as asked"),
        }
        Ok(booted.document)
    }
}

impl KmsOpts {
    /// The parent's port to relay for the enclave at `address`, a Nitro enclave's `vsock:CID:PORT`,
    /// unless a `vsock-proxy` relays it. An enclave reached over TCP has its own way to KMS.
    #[cfg(target_os = "linux")]
    fn relay(&self, address: &str) -> Result<Option<relay::VsockPort>> {
        let Some(enclave) = address.strip_prefix("vsock:") else {
            return Ok(None);
        };
        if self.external_proxy {
            return Ok(None);
        }
        let cid = enclave
            .split_once(':')
            .and_then(|(cid, _)| cid.parse().ok())
            .with_context(|| format!("vsock address `{enclave}` is not CID:PORT"))?;
        relay::VsockPort::bind(self.proxy_port, cid)
            .map(Some)
            .with_context(|| {
                format!(
                    "cannot listen on the parent's vsock port {} for the enclave's KMS connections; \
                     if a vsock-proxy serves it, pass --external-proxy",
                    self.proxy_port
                )
            })
    }

    #[cfg(not(target_os = "linux"))]
    fn relay(&self, address: &str) -> Result<Option<std::net::TcpListener>> {
        ensure!(
            !address.starts_with("vsock:") || self.external_proxy,
            "relaying the enclave's KMS connections needs Linux; pass --external-proxy"
        );
        Ok(None)
    }
}

#[derive(Debug, Subcommand)]
pub enum SealingCommand {
    /// Print the key policy that enclaves of an EIF require, for a key in ACCOUNT.
    Policy {
        account: String,
        /// The output of `nitro-cli build-enclave` or `nitro-cli describe-eif`, in JSON.
        eif: PathBuf,
    },
    /// Create a KMS key with that policy through the AWS CLI, in the CLI's account, tagged
    /// zkvm-tee=sealing, and check the key as an enclave will: its metadata, and the policy that
    /// KMS stores.
    CreateKmsKey {
        /// The output of `nitro-cli build-enclave` or `nitro-cli describe-eif`, in JSON.
        eif: PathBuf,
        #[arg(long)]
        region: Option<String>,
        #[arg(long, default_value = "zkvm-tee sealing key")]
        description: String,
        /// Write the key's ARN to FILE.
        #[arg(long, value_name = "FILE")]
        output: Option<PathBuf>,
    },
    /// Schedule a key's deletion.
    DeleteKmsKey {
        arn: String,
        /// The days until KMS deletes it.
        #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(u32).range(7..=30))]
        days: u32,
    },
    /// Sign the KMS requests of enclaves on ARN, for `init --signer ADDRESS`, with this
    /// process's AWS credentials.
    Signer {
        /// The loopback address to listen on: the port has no authentication, so reach it
        /// through a tunnel such as SSH.
        listen: String,
        arn: String,
    },
}

impl SealingCommand {
    /// # Errors
    /// The command failed.
    pub fn run(self) -> Result<()> {
        match self {
            Self::Policy { account, eif } => {
                let policy = policy(&account, &eif)?;
                println!("{}", serde_json::to_string_pretty(&policy)?);
                Ok(())
            }
            Self::CreateKmsKey {
                eif,
                region,
                description,
                output,
            } => create_key(&eif, region.as_deref(), &description, output.as_deref()),
            Self::DeleteKmsKey { arn, days } => {
                let arn = KeyArn::parse(&arn)?;
                let deletion = aws(
                    &[
                        "kms",
                        "schedule-key-deletion",
                        "--key-id",
                        arn.as_str(),
                        "--pending-window-in-days",
                        &days.to_string(),
                        "--query",
                        "DeletionDate",
                        "--output",
                        "text",
                    ],
                    Some(arn.region()),
                )?;
                println!("{arn} is deleted on {deletion}");
                Ok(())
            }
            Self::Signer { listen, arn } => {
                let arn = KeyArn::parse(&arn)?;
                let credentials = aws_credentials()?;
                let listener = TcpListener::bind(&listen)?;
                ensure!(
                    listener.local_addr()?.ip().is_loopback(),
                    "listen on a loopback address, and reach it through a tunnel: the port has \
                     no authentication"
                );
                eprintln!(
                    "signing KMS requests on {arn} at {}",
                    listener.local_addr()?
                );
                serve_signer(&listener, &arn, &credentials)?;
                Ok(())
            }
        }
    }
}

fn aws_credentials() -> Result<zkvm_tee_kms::sigv4::Credentials> {
    credentials()
        .map_err(anyhow::Error::msg)
        .context("no AWS credentials in the environment or from the instance role")
}

/// The key policy that an enclave of this EIF requires, for a key in `account`.
fn policy(account: &str, eif: &Path) -> Result<serde_json::Value> {
    let pcrs = eif_pcrs(eif)?;
    Ok(key_policy(account, [&pcrs[0], &pcrs[1], &pcrs[2]]))
}

/// A KMS key with the policy an enclave of this EIF requires, created with it in one call, then
/// checked as the enclave will check it.
fn create_key(
    eif: &Path,
    region: Option<&str>,
    description: &str,
    output: Option<&Path>,
) -> Result<()> {
    let account = aws(
        &[
            "sts",
            "get-caller-identity",
            "--query",
            "Account",
            "--output",
            "text",
        ],
        region,
    )?;
    let policy = policy(&account, eif)?;
    let tag = format!("TagKey={},TagValue={}", KEY_TAG.0, KEY_TAG.1);
    let created: serde_json::Value = serde_json::from_str(&aws(
        &[
            "kms",
            "create-key",
            "--key-spec",
            "SYMMETRIC_DEFAULT",
            "--key-usage",
            "ENCRYPT_DECRYPT",
            "--origin",
            "AWS_KMS",
            "--no-multi-region",
            "--description",
            description,
            "--policy",
            &serde_json::to_string(&policy)?,
            "--bypass-policy-lockout-safety-check",
            "--tags",
            &tag,
            "--output",
            "json",
        ],
        region,
    )?)?;
    let arn = created["KeyMetadata"]["Arn"]
        .as_str()
        .context("create-key returned no ARN")?;
    println!("KMS key {arn} (policy {POLICY_ID})");
    if let Some(file) = output {
        fs::write(file, arn)?;
    }
    let arn = KeyArn::parse(arn)?;
    let metadata: KeyMetadata = serde_json::from_value(created["KeyMetadata"].clone())?;
    check_metadata(&metadata)?;
    let stored = aws(
        &[
            "kms",
            "get-key-policy",
            "--key-id",
            arn.as_str(),
            "--policy-name",
            "default",
            "--query",
            "Policy",
            "--output",
            "text",
        ],
        Some(arn.region()),
    )?;
    check_policy(&stored, &policy).with_context(|| {
        format!("{arn} cannot seal keys; its policy cannot change, so delete it (delete-kms-key)")
    })?;
    println!("checked as an enclave of this EIF will check it");
    Ok(())
}

/// Run the AWS CLI, in `region` if given; its standard output.
fn aws(args: &[&str], region: Option<&str>) -> Result<String> {
    let mut command = Command::new("aws");
    command.args(args);
    if let Some(region) = region {
        command.args(["--region", region]);
    }
    let output = command.output().context("cannot run the AWS CLI")?;
    ensure!(
        output.status.success(),
        "aws {}: {}",
        args[..2].join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
