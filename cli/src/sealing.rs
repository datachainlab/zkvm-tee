//! `zkvm-tee nitro sealing` and `nitro init --kms`: enclave keys sealed with a data key of a KMS
//! key that the enclave creates, which only enclaves of the same image can use, and only for
//! the key's account.
//!
//! The enclave reaches KMS through a vsock port of its parent, which `init` relays to the
//! region's KMS endpoint while it boots the enclave (or a `vsock-proxy`, with
//! `--external-proxy`). Its requests are signed with the AWS credentials of this process's
//! environment, or else of the instance's IAM role (`IMDSv2`), or by a `sealing signer`, which
//! signs only the requests of an enclave of its images, in its account and region. The signer
//! needs IAM permission for kms:CreateKey and kms:TagResource, and for kms:GenerateDataKey and
//! kms:Decrypt on the keys tagged zkvm-tee=sealing. The enclave gives its KMS key a policy that
//! cannot change.
use crate::{
    files::{same_file, taken, write_new},
    nitro::{Client, eif_pcrs, measurement_digest},
    output::{Output, Written},
    verifiers,
};
use anyhow::{Context as _, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use clap::{Args, Subcommand};
use std::{
    fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
};
use zkvm_tee_attest::Verifiers;
use zkvm_tee_host::{
    kms::{Signing, credentials, instance_account, remote_signer, serve_signer, sign},
    relay,
};
use zkvm_tee_kms::{
    KeyArn, Location, Operation,
    policy::{key_policy, sealing_policy_pcrs},
    sigv4::Credentials,
};
use zkvm_tee_protocol::{KmsRequest, SealedKey, Sealing};
use zkvm_tee_types::{Evidence, Measurement, MeasurementDigest, PlatformKind, ReportData};

#[derive(Debug, Args)]
pub struct KmsOpts {
    /// Seal the enclave's key with AWS KMS, in this region: if `--sealed FILE` does not exist,
    /// the enclave generates a key, creates a KMS key of its own for it, in the account of the
    /// credentials that sign its requests, and seals the key there; if the file exists, the
    /// enclave restores that key and returns its generation document.
    #[arg(
        long,
        value_name = "REGION",
        requires = "sealed",
        conflicts_with = "simulation"
    )]
    pub kms: Option<String>,
    /// The sealed key.
    #[arg(long, value_name = "FILE", requires = "kms")]
    pub sealed: Option<PathBuf>,
    /// The parent's vsock port for the enclave's KMS connections, which this process relays to
    /// the region's KMS endpoint while it boots the enclave.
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

    /// `init --kms REGION`: boot the enclave at `address` with its key sealed or restored, for
    /// a generation document that the caller writes to `document`.
    pub(crate) fn init(
        &self,
        address: &str,
        client: &mut Client,
        region: &str,
        document: &Path,
        out: &mut Output,
    ) -> Result<Evidence> {
        let file = self.sealed.as_deref().context("no --sealed")?;
        self.check_document(document)?;
        // A name that leads to no file, as a link to a missing one does, fails to read here: the
        // enclave would make a key that could not be written under that name.
        let sealed = if taken(file)? {
            let bytes = fs::read(file).with_context(|| format!("read {}", file.display()))?;
            Some(postcard::from_bytes::<SealedKey>(&bytes)?)
        } else {
            None
        };
        // A sealed key names its KMS key, and so its account. A new key's KMS key is created in
        // the account of the credentials that sign.
        let of_sealed = sealed
            .as_ref()
            .map(|sealed| KeyArn::parse(&sealed.key_arn).map(|arn| arn.location().clone()))
            .transpose()?;
        let (location, mut sign): (Location, Signing) = if let Some(address) = &self.signer {
            let (location, sign) = remote_signer(address.clone())?;
            (location, Box::new(sign))
        } else {
            let credentials = aws_credentials()?;
            let location = match &of_sealed {
                Some(location) => location.clone(),
                None => Location::new(&account()?, region)?,
            };
            let place = location.clone();
            (
                location,
                Box::new(move |request| sign(&credentials, &place, request)),
            )
        };
        ensure!(
            location.region() == region,
            "--kms names the region {region}, and the KMS requests are signed for {}",
            location.region()
        );
        ensure!(
            of_sealed.as_ref().is_none_or(|sealed| sealed == &location),
            "the KMS key of {} is of another account or region than the KMS requests are signed for",
            file.display()
        );
        let restoring = sealed.is_some();
        let endpoint = format!("{}:443", location.endpoint());
        let sealing = Sealing {
            account: location.account().to_owned(),
            region: location.region().to_owned(),
            proxy_port: self.proxy_port,
            sealed,
        };
        // The KMS key that the enclave creates, as its request for a data key first names it,
        // signed or not: a boot that stops after that leaves the key behind, so it is said at
        // once.
        let mut created: Option<KeyArn> = None;
        let mut signing = |request: &KmsRequest| {
            if created.is_none() && request.operation == Operation::GenerateDataKey.name() {
                created = serde_json::from_slice::<serde_json::Value>(&request.body)
                    .ok()
                    .and_then(|body| KeyArn::parse(body["KeyId"].as_str()?).ok());
                if let Some(key) = &created {
                    eprintln!("the enclave created the KMS key {key}");
                }
            }
            sign(request)
        };
        let boot = || client.init_sealed(Some(sealing), &mut signing);
        let booted = match self.relay(address)? {
            Some(port) => relay::while_relaying(&port, &endpoint, boot),
            None => boot(),
        };
        let booted = match (booted, created) {
            (Ok(booted), _) => booted,
            (Err(error), None) => return Err(error.into()),
            (Err(error), Some(key)) => {
                return Err(anyhow::Error::from(error).context(format!(
                    "the boot failed after the enclave created the KMS key {key}: schedule the \
                     key's deletion (zkvm-tee nitro sealing delete-kms-key {key})"
                )));
            }
        };
        match (&booted.sealed, restoring) {
            (Some(sealed), false) => {
                let key = KeyArn::parse(&sealed.key_arn)?;
                let bytes = postcard::to_allocvec(sealed)?;
                write_new(file, &bytes)?;
                let written = Written {
                    file,
                    bytes: bytes.len(),
                };
                out.put(
                    "sealed",
                    serde_json::json!({"new": written, "kms_key": key.as_str()}),
                    || {
                        format!(
                            "sealed      a new key, written to {}, under the new KMS key {key}",
                            file.display()
                        )
                    },
                )?;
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
    /// Print the key policy that an enclave of an EIF gives the KMS keys it creates in ACCOUNT.
    Policy {
        account: String,
        /// The output of `nitro-cli build-enclave` or `nitro-cli describe-eif`, in JSON.
        eif: PathBuf,
    },
    /// Schedule a key's deletion.
    DeleteKmsKey {
        arn: String,
        /// The days until KMS deletes it.
        #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(u32).range(7..=30))]
        days: u32,
    },
    /// Sign the KMS requests of an image's enclaves in REGION, for `init --signer ADDRESS`,
    /// with this process's AWS credentials, in their account.
    Signer {
        /// The loopback address to listen on: the port has no authentication, so reach it
        /// through a tunnel such as SSH.
        listen: String,
        #[arg(long)]
        region: String,
        /// The measurement digest of the enclaves to sign for, as `nitro measurement` prints
        /// it: a KMS key is created only with the key policy of that image, and a request for
        /// a data key is signed only for an enclave that attests it. Repeat it for more images.
        #[arg(long, required = true, value_parser = measurement_digest)]
        measurement: Vec<MeasurementDigest>,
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
                    Some(arn.location().region()),
                )?;
                println!("{arn} is deleted on {deletion}");
                Ok(())
            }
            Self::Signer {
                listen,
                region,
                measurement,
            } => {
                let credentials = aws_credentials()?;
                let location = Location::new(&account()?, &region)?;
                let verifiers = verifiers(false);
                let listener = TcpListener::bind(&listen)?;
                ensure!(
                    listener.local_addr()?.ip().is_loopback(),
                    "listen on a loopback address, and reach it through a tunnel: the port has \
                     no authentication"
                );
                eprintln!(
                    "signing the KMS requests of enclaves in {region} at {}",
                    listener.local_addr()?
                );
                serve_signer(&listener, &location, |request| {
                    let signed = sign(&credentials, &location, request).and_then(|signature| {
                        let image = image_of(request, location.account(), &verifiers)?;
                        if measurement.contains(&image) {
                            Ok((signature, image))
                        } else {
                            Err(format!(
                                "the request is for an enclave of the measurement {image}, \
                                 which no --measurement names"
                            ))
                        }
                    });
                    // The request is the peer's text: printed as string literals.
                    match &signed {
                        Ok((_, image)) => {
                            eprintln!("signed {:?} for an enclave of {image}", request.operation);
                        }
                        Err(error) => eprintln!("refused {:?}: {error:?}", request.operation),
                    }
                    signed.map(|(signature, _)| signature)
                })?;
                Ok(())
            }
        }
    }
}

/// The measurement of the enclaves that `request`, one that [`sign`] signs for `account`, is
/// for. The creation of a key is for the image whose PCR0–2 the key's policy names. A request
/// for a data key is for the enclave that its recipient's document attests, under the root of
/// `verifiers`: KMS encrypts its answer to the key in that document, whatever the enclave, so a
/// signer that took any document would have the data keys of every KMS key that its
/// credentials may use opened for an enclave of its peer's making.
fn image_of(
    request: &KmsRequest,
    account: &str,
    verifiers: &Verifiers,
) -> Result<MeasurementDigest, String> {
    let body: serde_json::Value =
        serde_json::from_slice(&request.body).map_err(|error| error.to_string())?;
    if request.operation == Operation::CreateKey.name() {
        let policy = body["Policy"]
            .as_str()
            .ok_or("the request has no key policy")?;
        let [pcr0, pcr1, pcr2] =
            sealing_policy_pcrs(policy, account).map_err(|error| error.to_string())?;
        return Ok(Measurement::Nitro { pcr0, pcr1, pcr2 }.digest());
    }
    let document = body["Recipient"]["AttestationDocument"]
        .as_str()
        .and_then(|document| STANDARD.decode(document).ok())
        .ok_or("the request names no recipient's document")?;
    let evidence = Evidence {
        kind: PlatformKind::Nitro,
        document,
    };
    let verified = verifiers
        .verify(&evidence)
        .map_err(|error| format!("the recipient's document: {error}"))?;
    if verified.report_data != ReportData::kms_request() {
        return Err("the recipient's document is not a KMS request's".into());
    }
    Ok(verified.measurement.digest())
}

fn aws_credentials() -> Result<Credentials> {
    credentials()
        .map_err(anyhow::Error::msg)
        .context("no AWS credentials in the environment or from the instance role")
}

/// The AWS account of the credentials that [`aws_credentials`] gives: the AWS CLI's answer for
/// those of the environment, or else the account of the instance's role. A new KMS key's policy
/// names the account, and a key created in another one would answer to nobody.
fn account() -> Result<String> {
    if Credentials::from_env().is_some() {
        let mut sts = Command::new("aws");
        // The environment's credentials, as this process signs with them, and no profile's.
        sts.env_remove("AWS_PROFILE")
            .env_remove("AWS_DEFAULT_PROFILE")
            .args(["sts", "get-caller-identity", "--query", "Account"])
            .args(["--output", "text"]);
        return stdout(sts, "sts get-caller-identity")
            .context("the account of the environment's AWS credentials");
    }
    instance_account()
        .map_err(anyhow::Error::msg)
        .context("the account of the instance's role")
}

/// The key policy that an enclave of this EIF gives the KMS keys it creates in `account`.
fn policy(account: &str, eif: &Path) -> Result<serde_json::Value> {
    let pcrs = eif_pcrs(eif)?;
    Ok(key_policy(account, [&pcrs[0], &pcrs[1], &pcrs[2]]))
}

/// Run the AWS CLI, in `region` if given; its standard output.
fn aws(args: &[&str], region: Option<&str>) -> Result<String> {
    let mut command = Command::new("aws");
    command.args(args);
    if let Some(region) = region {
        command.args(["--region", region]);
    }
    stdout(command, &args[..2].join(" "))
}

/// The standard output of the AWS CLI's `command`, which `what` names in an error.
fn stdout(mut command: Command, what: &str) -> Result<String> {
    let output = command.output().context("cannot run the AWS CLI")?;
    ensure!(
        output.status.success(),
        "aws {what}: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zkvm_tee_attest::Platform as _;
    use zkvm_tee_nitro::sim::{Clock, SimulatedNsm};

    #[test]
    fn a_signer_knows_the_image_that_a_request_is_for() {
        const ACCOUNT: &str = "123456789012";
        let platform = SimulatedNsm::new(SimulatedNsm::pcrs("zkvm-tee-cli signer"), Clock::System);
        let measurement = platform.measurement().unwrap();
        let simulated = verifiers(true);
        let data_key = |operation: &str, report_data: &ReportData| {
            let recipient = platform.attest(report_data, &[0x30; 294]).unwrap();
            let document = STANDARD.encode(recipient.document);
            let body = serde_json::json!({"Recipient": {"AttestationDocument": document}});
            KmsRequest {
                operation: operation.into(),
                region: "us-east-1".into(),
                body: serde_json::to_vec(&body).unwrap(),
            }
        };
        // A data key is for the enclave of its recipient's document, a KMS request's, under the
        // signer's root.
        for operation in ["GenerateDataKey", "Decrypt"] {
            let request = data_key(operation, &ReportData::kms_request());
            assert_eq!(
                image_of(&request, ACCOUNT, &simulated),
                Ok(measurement.digest())
            );
            assert!(image_of(&request, ACCOUNT, &verifiers(false)).is_err());
        }
        let key_document = data_key("Decrypt", &ReportData::key_document([7; 20]));
        assert!(image_of(&key_document, ACCOUNT, &simulated).is_err());
        let with = |operation: &str, body: serde_json::Value| KmsRequest {
            operation: operation.into(),
            region: "us-east-1".into(),
            body: serde_json::to_vec(&body).unwrap(),
        };
        assert!(image_of(&with("Decrypt", serde_json::json!({})), ACCOUNT, &simulated).is_err());
        // A new key is for the image of its policy's registers, in the signer's account.
        let Measurement::Nitro { pcr0, pcr1, pcr2 } = &measurement else {
            unreachable!()
        };
        let policy = key_policy(ACCOUNT, [pcr0, pcr1, pcr2]).to_string();
        let create = with("CreateKey", serde_json::json!({"Policy": policy}));
        assert_eq!(
            image_of(&create, ACCOUNT, &simulated),
            Ok(measurement.digest())
        );
        assert!(image_of(&create, "210987654321", &simulated).is_err());
        let other = key_policy(ACCOUNT, [&[0; 48], &[0; 48], &[0; 48]]).to_string();
        let debug = with("CreateKey", serde_json::json!({"Policy": other}));
        assert_ne!(
            image_of(&debug, ACCOUNT, &simulated),
            Ok(measurement.digest())
        );
        assert!(
            image_of(
                &with("CreateKey", serde_json::json!({})),
                ACCOUNT,
                &simulated
            )
            .is_err()
        );
    }
}
