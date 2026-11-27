//! `zkvm-tee nitro sealing` and `nitro init --kms`: enclave keys sealed with a data key of a KMS
//! key that the enclave creates, which only enclaves of the same image can use, and only for
//! the key's account.
//!
//! The enclave reaches KMS through a vsock port of its parent, which `init` relays to the
//! region's KMS endpoint while it boots the enclave (or a `vsock-proxy`, with
//! `--external-proxy`). Its requests are signed with the AWS credentials of this process's
//! environment, or else of the instance's IAM role (`IMDSv2`), or by a `sealing signer`. Either
//! signs only what is for an enclave of the images that `--measurement` names, in the account of
//! the credentials and the region: the credentials may reach other KMS keys, and the enclave at
//! an address is not known before it has booted. The credentials need IAM permission for
//! kms:CreateKey and kms:TagResource, and for kms:GenerateDataKey and kms:Decrypt on the keys
//! tagged zkvm-tee=sealing. The enclave gives its KMS key a policy that cannot change.
use crate::{
    files::{same_file, taken, write_new},
    nitro::{Client, address, eif_pcrs, measurement_digest},
    now_ms,
    output::{Output, Written},
    verifiers,
};
use anyhow::{Context as _, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use clap::{Args, Subcommand};
use std::{
    ffi::OsString,
    fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
};
use zkvm_tee_attest::{NO_EXPIRY, Policy, Verifiers};
use zkvm_tee_host::{
    kms::{
        Signing, Subject, instance_account, instance_credentials, remote_signer, serve_signer, sign,
    },
    relay,
};
use zkvm_tee_kms::{
    KeyArn, Location, Operation, is_region,
    json::parse_unique,
    policy::{described_signer, key_description, key_policy},
    sigv4::Credentials,
};
use zkvm_tee_protocol::{Booted, KmsRequest, SealedKey, Sealing};
use zkvm_tee_types::{Address, Evidence, Measurement, MeasurementDigest, PlatformKind, ReportData};

/// What `init` and `serve` say on their standard error once they have signed the creation of
/// a KMS key: this, then the address of the signing key that the KMS key is for.
pub const SIGNED_CREATION: &str = "signed the creation of a KMS key for the signing key ";
/// What they say once a request for a data key that they signed names the KMS key that the
/// enclave created: this, then the signing key's address, `: ` and the KMS key's ARN.
pub const NAMED_KEY: &str = "the enclave names the KMS key that it created for ";
/// How far an enclave's clock may be from this machine's (seconds).
const CLOCK_MARGIN_S: u64 = 60;
/// How long after its beginning a boot still has a request signed (seconds). An enclave asks
/// KMS for its new key's data key for some ten seconds at most; whoever kept a boot open for
/// longer could name what another boot made meanwhile.
const BOOT_LIMIT_S: u64 = 120;
/// What goes with the error of an enclave that booted while nothing was kept of its answer.
const UNKEPT: &str = "the enclave booted, and nothing was kept of its answer: terminate the \
                      enclave";

/// When a command turned to the enclave that it boots, by this machine's clock (Unix seconds).
/// A caller takes it before the enclave says anything, so that the enclave's pace moves none
/// of the boot's bounds: how long its requests are signed, and how old a KMS key or a
/// generation document of the boot can be.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Began(u64);

impl Began {
    pub(crate) fn now() -> Result<Self> {
        Ok(Self(now_ms()? / 1000))
    }

    /// Whether the boot can still start at `now_s`: its requests are signed for
    /// [`BOOT_LIMIT_S`] from its beginning, and what came before the enclave is told to boot
    /// may take half of them. An enclave that was told nothing can be booted by another
    /// command, and one whose requests are refused cannot.
    fn starts(self, now_s: u64) -> Result<()> {
        let passed_s = now_s.saturating_sub(self.0);
        ensure!(
            passed_s <= BOOT_LIMIT_S / 2,
            "the enclave was not told to boot: {passed_s} seconds passed before its boot could \
             start, of the {BOOT_LIMIT_S} in which a boot's KMS requests are signed. Run the \
             command again"
        );
        Ok(())
    }
}

#[derive(Debug, Args)]
pub struct KmsOpts {
    /// Seal the enclave's key with AWS KMS, in this region: if `--sealed FILE` does not exist,
    /// the enclave generates a key, creates a KMS key of its own for it, in the account of the
    /// credentials that sign its requests, and seals the key there; if the file exists, the
    /// enclave restores that key and returns its generation document. It needs `--measurement`:
    /// the requests are signed only for an enclave of that image.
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

    /// Who signs the enclave's KMS requests, and the account and region that they are signed
    /// for: the `sealing signer` at `--signer`, or this process with its credentials, for an
    /// enclave of `measurement`. The account is that of the credentials, whatever a sealed
    /// key's file says: a new KMS key is created there, and no other account's key is used.
    fn signing(&self, region: &str, measurement: MeasurementDigest) -> Result<(Location, Signing)> {
        let (location, sign): (Location, Signing) = if let Some(address) = &self.signer {
            let (location, sign) = remote_signer(address.clone())?;
            (location, Box::new(sign))
        } else {
            let signer = LocalSigner::new(region, vec![measurement])?;
            let location = signer.location.clone();
            let sign = move |request: &KmsRequest| signer.sign(request).map(|(headers, _)| headers);
            (location, Box::new(sign))
        };
        ensure!(
            location.region() == region,
            "--kms names the region {region}, and the KMS requests are signed for {}",
            location.region()
        );
        Ok((location, sign))
    }

    /// `init --kms REGION`: boot the enclave at `address` with its key sealed or restored, in
    /// a boot that `began` when the caller turned to the enclave. The enclave's KMS requests
    /// are signed only for an enclave of `measurement`. The caller has checked the file that
    /// it writes the generation document to ([`Self::check_document`]).
    pub(crate) fn init(
        &self,
        address: &str,
        client: &mut Client,
        region: &str,
        measurement: MeasurementDigest,
        began: Began,
        out: &mut Output,
    ) -> Result<Evidence> {
        let file = self.sealed.as_deref().context("no --sealed")?;
        // A name that leads to no file, as a link to a missing one does, fails to read here: the
        // enclave would make a key that could not be written under that name.
        let sealed = if taken(file)? {
            let bytes = fs::read(file).with_context(|| format!("read {}", file.display()))?;
            Some(postcard::from_bytes::<SealedKey>(&bytes)?)
        } else {
            None
        };
        let (location, mut sign) = self.signing(region, measurement)?;
        if let Some(sealed) = &sealed {
            ensure!(
                KeyArn::parse(&sealed.key_arn)?.location() == &location,
                "the KMS key of {} is of another account or region than the KMS requests are \
                 signed for",
                file.display()
            );
        }
        let mut boot = Boot::new(sealed.as_ref(), began.0);
        // A restored key comes back with the generation document of its file.
        let restored = sealed.as_ref().map(|sealed| sealed.document.clone());
        let endpoint = format!("{}:443", location.endpoint());
        let sealing = Sealing {
            account: location.account().to_owned(),
            region: location.region().to_owned(),
            proxy_port: self.proxy_port,
            sealed,
        };
        let mut signing = |request: &KmsRequest| {
            let now_s = now_ms().map_err(|error| error.to_string())? / 1000;
            boot.expects(request, now_s)?;
            let signature = sign(request);
            if signature.is_ok() {
                boot.signed(request);
            }
            signature
        };
        began.starts(now_ms()? / 1000)?;
        let start = || client.init_sealed(Some(sealing), &mut signing);
        let booted = match self.relay(address)? {
            Some(port) => relay::while_relaying(&port, &endpoint, start),
            None => start(),
        };
        // What a boot that ends here may have left in KMS goes with its error.
        let left = |error: anyhow::Error, boot: &Boot| match boot.left() {
            Some(left) => error.context(left),
            None => error,
        };
        let booted = booted.map_err(|error| left(error.into(), &boot))?;
        keep(file, &boot, &booted, restored.as_ref(), measurement, out)
            .map_err(|error| left(error.context(UNKEPT), &boot))?;
        Ok(booted.document)
    }
}

/// Keep what a booted enclave answered: write a new sealed key to `file`, if the boot bears it
/// out, or see that a key was restored with `restored`, the generation document of its file.
fn keep(
    file: &Path,
    boot: &Boot,
    booted: &Booted,
    restored: Option<&Evidence>,
    measurement: MeasurementDigest,
    out: &mut Output,
) -> Result<()> {
    match (&booted.sealed, restored) {
        (Some(sealed), None) => {
            let key = boot.sealed(
                sealed,
                &booted.document,
                measurement,
                &verifiers(false),
                now_ms()?,
            )?;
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
                        "sealed      a new key, written to {}, under the KMS key {key}, as the \
                         enclave named it",
                        file.display()
                    )
                },
            )
        }
        (None, Some(document)) => {
            ensure!(
                booted.document == *document,
                "the enclave restored a key with another generation document than its file's"
            );
            out.put("sealed", serde_json::json!({"restored": file}), || {
                format!("sealed      restored from {}", file.display())
            })
        }
        _ => bail!("the enclave did not seal or restore a key as asked"),
    }
}

/// One boot's dealings with KMS, as the host sees them: which requests the boot makes, and
/// what those that were signed say of the KMS key that the enclave creates for a new signing
/// key. The host reads none of KMS's answers, so what the requests name is the word of whoever
/// sent them: a generation document of this boot bears out the signing key ([`Self::sealed`]),
/// and nothing here the KMS key, which `sealing delete-kms-key` checks against what KMS holds.
struct Boot {
    /// The KMS key and the wrapped data key of the sealed key to restore, as the enclave's
    /// request names them (`KeyId`, `CiphertextBlob`); none for a boot that seals a new key.
    restoring: Option<(String, String)>,
    /// When the boot began (Unix seconds): see [`Began`].
    began_s: u64,
    /// The signing key that the creation that was signed names, in its description.
    signer: Option<Address>,
    /// The KMS key that the first request for a data key after it names.
    key: Option<KeyArn>,
}

impl Boot {
    fn new(sealed: Option<&SealedKey>, began_s: u64) -> Self {
        Self {
            restoring: sealed.map(|key| (key.key_arn.clone(), STANDARD.encode(&key.data_key))),
            began_s,
            signer: None,
            key: None,
        }
    }

    /// Whether `request`, at `now_s`, is one that this boot makes: a boot that restores a key
    /// only has that key's data key unwrapped, and one that seals a new key creates one KMS
    /// key and then takes data keys of one key, the first that a signed request named.
    /// Nothing else is signed for the boot, whatever its enclave asks, and nothing once the
    /// boot has been open for longer than a boot takes.
    fn expects(&self, request: &KmsRequest, now_s: u64) -> Result<(), String> {
        if now_s > self.began_s + BOOT_LIMIT_S {
            return Err(
                "the boot has been open for too long: nothing more is signed for it".into(),
            );
        }
        let operation = request.operation.as_str();
        let body = parse_unique(&request.body).map_err(|error| error.to_string())?;
        let Some((key, data_key)) = &self.restoring else {
            let refused = if operation == Operation::CreateKey.name() {
                self.signer
                    .is_some()
                    .then_some("the boot's KMS key is created already")
            } else if operation == Operation::GenerateDataKey.name() {
                match (&self.signer, &self.key) {
                    (None, _) => Some("no KMS key was created in this boot"),
                    (_, Some(named)) if body["KeyId"] != named.as_str() => {
                        Some("the boot's data keys are of the KMS key that it named first")
                    }
                    _ => None,
                }
            } else {
                Some("a boot that seals a new key has no data key to unwrap")
            };
            return refused.map_or(Ok(()), |why| Err(why.into()));
        };
        if operation == Operation::Decrypt.name()
            && body["KeyId"] == *key
            && body["CiphertextBlob"] == *data_key
        {
            Ok(())
        } else {
            Err("a boot that restores a key only has that key's data key unwrapped".into())
        }
    }

    /// Note `request`, which was signed, and say what it says of a new KMS key, and since when
    /// KMS can have created that key: a command that is stopped says nothing more.
    fn signed(&mut self, request: &KmsRequest) {
        if self.restoring.is_some() {
            return;
        }
        let Ok(body) = serde_json::from_slice::<serde_json::Value>(&request.body) else {
            return;
        };
        if request.operation == Operation::CreateKey.name() {
            if let Some(signer) = body["Description"].as_str().and_then(described_signer) {
                eprintln!("{SIGNED_CREATION}0x{}", hex::encode(signer));
                eprintln!(
                    "the boot began at {0} (Unix seconds): if it writes no sealed key, delete \
                     a KMS key that it leaves only with `sealing delete-kms-key \
                     --created-since {0}`",
                    self.began_s
                );
                (self.signer, self.key) = (Some(signer), None);
            }
        } else if let (Some(signer), None) = (self.signer, &self.key)
            && request.operation == Operation::GenerateDataKey.name()
            && let Some(key) = body["KeyId"]
                .as_str()
                .and_then(|arn| KeyArn::parse(arn).ok())
        {
            eprintln!("{NAMED_KEY}0x{}: {key}", hex::encode(signer));
            self.key = Some(key);
        }
    }

    /// The KMS key of `sealed`, a new sealed key that the enclave answered with beside the
    /// generation `document`, if both are what this boot made, as far as the host can tell:
    /// the sealed key holds that document, its KMS key is the one that the signed requests
    /// named, and the document, which `verifiers` verify at `now_ms`, is a sealed key's of an
    /// enclave of `measurement`, for the signing key that the KMS key was created for, and
    /// issued while the boot was open, up to the clocks. An answer made of the public document
    /// and the KMS key of a signing key in use shows this only if that key was sealed during
    /// this boot. That the KMS key is the signing key's own remains the word of the requests:
    /// `sealing delete-kms-key` checks it against what KMS holds.
    fn sealed(
        &self,
        sealed: &SealedKey,
        document: &Evidence,
        measurement: MeasurementDigest,
        verifiers: &Verifiers,
        now_ms: u64,
    ) -> Result<KeyArn> {
        ensure!(
            sealed.document == *document,
            "the enclave's sealed key holds another generation document than the enclave \
             answered with"
        );
        let key = KeyArn::parse(&sealed.key_arn)?;
        ensure!(
            self.key.as_ref() == Some(&key),
            "the enclave's sealed key names {key}, which is not the KMS key of the requests \
             that were signed for it"
        );
        let policy = Policy {
            measurements: [measurement].into(),
            max_age_ms: NO_EXPIRY,
            sealed_keys: true,
        };
        // The enclave's clock may be a little ahead of this machine's, or behind it.
        let admitted = policy
            .admit(verifiers, document, now_ms + CLOCK_MARGIN_S * 1000)
            .context("the sealed key's generation document")?;
        ensure!(
            admitted.sealed && Some(admitted.address) == self.signer,
            "the generation document is not a sealed key's, of the signing key that the KMS \
             key was created for"
        );
        let issued_s = admitted.issued_at_ms / 1000;
        ensure!(
            issued_s + CLOCK_MARGIN_S >= self.began_s
                && issued_s <= self.began_s + BOOT_LIMIT_S + CLOCK_MARGIN_S,
            "the sealed key's generation document was issued at {issued_s} (Unix seconds), not \
             during this boot, which began at {} by this machine's clock",
            self.began_s
        );
        Ok(key)
    }

    /// What a boot that wrote no sealed key may have left in KMS, and what to do about it.
    /// The key and the signing key are those that the requests named, so the command deletes
    /// only a key that KMS created since the boot began: a key in use for longer is older,
    /// and no request is signed for a boot that is kept open.
    fn left(&self) -> Option<String> {
        let signer = format!("0x{}", hex::encode(self.signer?));
        let since = self.began_s;
        Some(match &self.key {
            Some(key) => format!(
                "the enclave's requests named {key} as the KMS key that it created for the \
                 signing key {signer}, and no sealed key was written for it: if this boot \
                 created the key, schedule its deletion (zkvm-tee nitro sealing delete-kms-key \
                 {key} --signer {signer} --created-since {since})"
            ),
            None => format!(
                "the creation of a KMS key for the signing key {signer} was signed, and no \
                 request named the key: if KMS created it, it is described {:?} and was \
                 created just now; find it and schedule its deletion (zkvm-tee nitro sealing \
                 delete-kms-key ARN --signer {signer} --created-since {since})",
                key_description(&self.signer?)
            ),
        })
    }
}

/// What signs an enclave's KMS requests in this process: its AWS credentials, for their account
/// and a region, and for the enclaves of some images alone. `init` and `sealing signer` sign
/// through it, so that neither signs for an enclave that nobody named.
struct LocalSigner {
    credentials: Credentials,
    location: Location,
    images: Images,
}

impl LocalSigner {
    /// The credentials of this process and their account, for the enclaves of `measurements`
    /// in `region`, whose documents verify under the AWS Nitro root.
    fn new(region: &str, measurements: Vec<MeasurementDigest>) -> Result<Self> {
        let (credentials, account) = signing_identity(region)?;
        Self::of(credentials, &account, region, measurements)
    }

    /// `credentials` of `account`, for the enclaves of `measurements` in `region`, whose
    /// documents verify under the AWS Nitro root.
    fn of(
        credentials: Credentials,
        account: &str,
        region: &str,
        measurements: Vec<MeasurementDigest>,
    ) -> Result<Self> {
        Ok(Self {
            credentials,
            location: Location::new(account, region)?,
            images: Images::new(verifiers(false), measurements),
        })
    }

    /// The signed headers of `request`, and the measurement of the enclaves that it is for.
    fn sign(
        &self,
        request: &KmsRequest,
    ) -> Result<(Vec<(String, String)>, MeasurementDigest), String> {
        sign(&self.credentials, &self.location, request, |subject| {
            self.images.allow(subject)
        })
    }
}

/// The images whose enclaves have their KMS requests signed, and how their documents verify.
struct Images {
    verifiers: Verifiers,
    measurements: Vec<MeasurementDigest>,
}

impl Images {
    const fn new(verifiers: Verifiers, measurements: Vec<MeasurementDigest>) -> Self {
        Self {
            verifiers,
            measurements,
        }
    }

    /// The measurement of the enclaves that a request is for, by its `subject`, if it is one
    /// of these images. The creation of a key is for the image whose PCR0–2 the key's policy
    /// names. A request for a data key is for the enclave that its recipient's document
    /// attests, under the verifiers' root: KMS encrypts its answer to the key in that document,
    /// whatever the enclave, so credentials that signed for any document would have the data
    /// keys of every KMS key that they may use opened for an enclave of the sender's making.
    fn allow(&self, subject: &Subject) -> Result<MeasurementDigest, String> {
        let image = match subject {
            Subject::Image([pcr0, pcr1, pcr2]) => {
                let (pcr0, pcr1, pcr2) = (*pcr0, *pcr1, *pcr2);
                Measurement::Nitro { pcr0, pcr1, pcr2 }.digest()
            }
            Subject::Recipient(document) => {
                let document = STANDARD
                    .decode(document)
                    .map_err(|_| "the recipient's document is not base64")?;
                let evidence = Evidence {
                    kind: PlatformKind::Nitro,
                    document,
                };
                let verified = self
                    .verifiers
                    .verify(&evidence)
                    .map_err(|error| format!("the recipient's document: {error}"))?;
                if verified.report_data != ReportData::kms_request() {
                    return Err("the recipient's document is not a KMS request's".into());
                }
                verified.measurement.digest()
            }
        };
        if self.measurements.contains(&image) {
            Ok(image)
        } else {
            Err(format!(
                "the request is for an enclave of the measurement {image}, which no \
                 --measurement names"
            ))
        }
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
    /// Schedule the deletion of the KMS key that an enclave created for a signing key.
    DeleteKmsKey {
        arn: String,
        /// The address of the signing key, from your own records: the KMS key's description
        /// must name it as an enclave names the signing key that it creates a KMS key for.
        /// Nobody can change that description, the deletion cannot be cancelled, and a sealed
        /// key's file does not prove which KMS key is its own.
        #[arg(long, value_name = "ADDRESS", value_parser = address)]
        signer: Address,
        /// Delete the key only if KMS created it at this time or later (Unix seconds): the
        /// key that a failed boot left was created after the boot began, and a key in use for
        /// longer was not. Lower it if this machine's clock was ahead of KMS's.
        #[arg(long, value_name = "SECONDS")]
        created_since: Option<u64>,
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
        /// a data key is signed only with an enclave of it as the recipient. Repeat it for
        /// more images.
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
            Self::DeleteKmsKey {
                arn,
                signer,
                created_since,
                days,
            } => {
                let arn = KeyArn::parse(&arn)?;
                let held = aws(
                    &[
                        "kms",
                        "describe-key",
                        "--key-id",
                        arn.as_str(),
                        "--query",
                        "KeyMetadata.[Description,CreationDate]",
                        "--output",
                        "json",
                    ],
                    Some(arn.location().region()),
                )?;
                let held = serde_json::from_str(&held).context("aws kms describe-key")?;
                created_for(&arn, &held, &signer, created_since)?;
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
                let signer = LocalSigner::new(&region, measurement)?;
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
                serve_signer(&listener, &signer.location, |request| {
                    let answer = signer.sign(request);
                    // The request is the peer's text: printed as string literals.
                    match &answer {
                        Ok((_, image)) => {
                            eprintln!("signed {:?} for an enclave of {image}", request.operation);
                        }
                        Err(error) => eprintln!("refused {:?}: {error:?}", request.operation),
                    }
                    answer.map(|(headers, _)| headers)
                })?;
                Ok(())
            }
        }
    }
}

/// Whether `held`, the description and the creation time that KMS holds of the key `arn`, are
/// those of a KMS key that an enclave created for the signing key of `signer`, since `since`
/// (Unix seconds) if that is given. The description says what the key's creator wrote: it
/// shows that the key is not another signing key's, not who created it.
fn created_for(
    arn: &KeyArn,
    held: &serde_json::Value,
    signer: &Address,
    since: Option<u64>,
) -> Result<()> {
    let expected = key_description(signer);
    let described = held[0].as_str().unwrap_or_default();
    ensure!(
        described == expected,
        "{arn} is described {described:?}, not {expected:?}: it is not a KMS key that names \
         that signing key"
    );
    if let Some(since) = since {
        let created = unix_seconds(&held[1])
            .with_context(|| format!("{arn}: its creation time, {}, is not a time", held[1]))?;
        ensure!(
            created >= i64::try_from(since)?,
            "{arn} was created at {created} (Unix seconds), before {since}: it is not a key \
             that was created since then"
        );
    }
    Ok(())
}

/// The Unix time, in seconds, of a time as the AWS CLI prints it: seconds, or a date and a time
/// with their offset from UTC (ISO 8601), by its version and settings.
fn unix_seconds(time: &serde_json::Value) -> Option<i64> {
    let text = match time {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Number(number) => number.to_string(),
        _ => return None,
    };
    let Some((date, clock)) = text.split_once('T') else {
        return text.split('.').next()?.parse().ok();
    };
    let [year, month, day] = numbers(date, '-')?;
    // The offset from UTC: `Z`, or hours and minutes ahead of it or behind.
    let (clock, offset) = if let Some(clock) = clock.strip_suffix('Z') {
        (clock, 0)
    } else {
        let (clock, zone) = clock.split_at(clock.rfind(['+', '-'])?);
        let [ahead, more] = numbers(&zone[1..], ':')?;
        if !(0..24).contains(&ahead) || !(0..60).contains(&more) {
            return None;
        }
        let offset = ahead * 3600 + more * 60;
        let behind = zone.starts_with('-');
        (clock, if behind { -offset } else { offset })
    };
    let [hour, minute, second] = numbers(clock.split('.').next()?, ':')?;
    let dated =
        (1970..10_000).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day);
    let timed = (0..24).contains(&hour) && (0..60).contains(&minute) && (0..=60).contains(&second);
    if !dated || !timed {
        return None;
    }
    // Days from the civil date (H. Hinnant, "chrono-Compatible Low-Level Date Algorithms").
    let year = if month <= 2 { year - 1 } else { year };
    let shifted = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted + 2) / 5 + day - 1;
    let year_of_era = year.rem_euclid(400);
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let since_1970 = year.div_euclid(400) * 146_097 + day_of_era - 719_468;
    Some(since_1970 * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// The `N` numbers that `separator` separates in `text`.
fn numbers<const N: usize>(text: &str, separator: char) -> Option<[i64; N]> {
    let mut parsed = [0; N];
    let mut parts = text.split(separator);
    for slot in &mut parsed {
        *slot = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(parsed)
}

/// The AWS credentials that sign an enclave's KMS requests here, and their account: those of
/// the environment, with the account that STS gives for them, or else those of the instance's
/// role, with its account. A new KMS key's policy names the account, and a key created in
/// another one would answer to nobody: nobody could delete it.
fn signing_identity(region: &str) -> Result<(Credentials, String)> {
    if let Some(credentials) = Credentials::from_env() {
        ensure!(is_region(region), "{region:?} is not an AWS region");
        let sts = caller_identity(
            &credentials,
            region,
            std::env::vars_os().map(|(name, _)| name),
        );
        let account = stdout(sts, "sts get-caller-identity")
            .context("the account of the environment's AWS credentials")?;
        return Ok((credentials, account));
    }
    let credentials = instance_credentials()
        .map_err(anyhow::Error::msg)
        .context("no AWS credentials in the environment or from the instance role")?;
    let account = instance_account()
        .map_err(anyhow::Error::msg)
        .context("the account of the instance's role")?;
    Ok((credentials, account))
}

/// `aws sts get-caller-identity` for `credentials` alone, at the STS endpoint of `region`. Of
/// the caller's AWS configuration it takes nothing, neither `inherited`, the variables of this
/// process, nor a configuration file: another profile, credential source or endpoint, such as a
/// development one, would answer with another account than the credentials sign for.
fn caller_identity(
    credentials: &Credentials,
    region: &str,
    inherited: impl Iterator<Item = OsString>,
) -> Command {
    let mut sts = Command::new("aws");
    for name in inherited {
        if name.to_string_lossy().starts_with("AWS_") {
            sts.env_remove(name);
        }
    }
    sts.env("AWS_ACCESS_KEY_ID", &credentials.access_key_id)
        .env("AWS_SECRET_ACCESS_KEY", &credentials.secret_access_key)
        .env("AWS_CONFIG_FILE", "/dev/null")
        .env("AWS_SHARED_CREDENTIALS_FILE", "/dev/null")
        .env("AWS_EC2_METADATA_DISABLED", "true");
    if let Some(token) = &credentials.session_token {
        sts.env("AWS_SESSION_TOKEN", token);
    }
    sts.args(["sts", "get-caller-identity", "--region", region])
        .arg("--endpoint-url")
        .arg(format!("https://sts.{region}.amazonaws.com"))
        .args(["--query", "Account", "--output", "text"]);
    sts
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

    const ACCOUNT: &str = "123456789012";
    const KEY: &str = "arn:aws:kms:us-east-1:123456789012:key/1234abcd";
    const SIGNER: Address = [0x11; 20];

    fn credentials(session_token: Option<&str>) -> Credentials {
        Credentials {
            access_key_id: "AKIDEXAMPLE".into(),
            secret_access_key: "secret".into(),
            session_token: session_token.map(str::to_owned),
        }
    }

    fn request(operation: &str, body: &serde_json::Value) -> KmsRequest {
        KmsRequest {
            operation: operation.into(),
            region: "us-east-1".into(),
            body: serde_json::to_vec(body).unwrap(),
        }
    }

    /// The creation of the KMS key of `SIGNER`, as an enclave of the image `pcrs` asks for it.
    fn creation(pcrs: [&[u8; 48]; 3]) -> KmsRequest {
        let body = serde_json::json!({
            "Policy": key_policy(ACCOUNT, pcrs).to_string(),
            "BypassPolicyLockoutSafetyCheck": true,
            "KeySpec": "SYMMETRIC_DEFAULT",
            "KeyUsage": "ENCRYPT_DECRYPT",
            "Origin": "AWS_KMS",
            "MultiRegion": false,
            "Description": key_description(&SIGNER),
            "Tags": [{"TagKey": "zkvm-tee", "TagValue": "sealing"}],
        });
        request("CreateKey", &body)
    }

    /// An enclave's request for a data key of `key`, with `document` as its recipient's.
    fn data_key(operation: &str, key: &str, document: &[u8]) -> KmsRequest {
        let mut body = serde_json::json!({
            "KeyId": key,
            "EncryptionContext": {"zkvm-tee": "sealing"},
            "Recipient": {
                "KeyEncryptionAlgorithm": "RSAES_OAEP_SHA_256",
                "AttestationDocument": STANDARD.encode(document),
            },
        });
        if operation == "Decrypt" {
            body["CiphertextBlob"] = "Y3Q=".into();
        } else {
            body["KeySpec"] = "AES_256".into();
        }
        request(operation, &body)
    }

    /// What `init` and `sealing signer` sign through, but for the enclaves of `measurements`
    /// whose documents verify under the simulation root.
    fn simulated(measurements: &[&Measurement]) -> LocalSigner {
        LocalSigner {
            credentials: credentials(None),
            location: Location::new(ACCOUNT, "us-east-1").unwrap(),
            images: Images::new(
                verifiers(true),
                measurements.iter().map(|image| image.digest()).collect(),
            ),
        }
    }

    /// The image that `signer` signs `request` for.
    fn image(signer: &LocalSigner, request: &KmsRequest) -> Result<MeasurementDigest, String> {
        signer.sign(request).map(|(_, image)| image)
    }

    #[test]
    fn requests_are_signed_only_for_an_enclave_of_a_named_image() {
        let platform = SimulatedNsm::new(SimulatedNsm::pcrs("zkvm-tee-cli signer"), Clock::System);
        let measurement = platform.measurement().unwrap();
        let Measurement::Nitro { pcr0, pcr1, pcr2 } = &measurement else {
            unreachable!()
        };
        let debug = Measurement::Nitro {
            pcr0: [0; 48],
            pcr1: [0; 48],
            pcr2: [0; 48],
        };
        let recipient =
            |report_data: &ReportData| platform.attest(report_data, &[0x30; 294]).unwrap().document;
        let kms_request = recipient(&ReportData::kms_request());
        let requests = [
            creation([pcr0, pcr1, pcr2]),
            data_key("GenerateDataKey", KEY, &kms_request),
            data_key("Decrypt", KEY, &kms_request),
        ];
        let named = simulated(&[&debug, &measurement]);
        for request in &requests {
            // The creation of a key is for the image of its policy's registers, and a data key
            // for the enclave of its recipient's document.
            assert_eq!(image(&named, request), Ok(measurement.digest()));
            // Nothing is signed for an enclave of an image that is not named.
            assert!(
                image(&simulated(&[&debug]), request).is_err(),
                "{request:?}"
            );
            assert!(image(&simulated(&[]), request).is_err(), "{request:?}");
        }
        // This process, as `init` and `sealing signer` make their signer, verifies a recipient's
        // document under the AWS Nitro root, and the document must be a KMS request's.
        let here = LocalSigner::of(
            credentials(None),
            ACCOUNT,
            "us-east-1",
            vec![measurement.digest()],
        )
        .unwrap();
        assert_eq!(image(&here, &requests[0]), Ok(measurement.digest()));
        let key_document = recipient(&ReportData::key_document([7; 20]));
        for operation in ["GenerateDataKey", "Decrypt"] {
            assert!(image(&here, &data_key(operation, KEY, &kms_request)).is_err());
            assert!(image(&named, &data_key(operation, KEY, &key_document)).is_err());
            assert!(image(&named, &data_key(operation, KEY, b"no document")).is_err());
        }
        // A debug enclave's key is one of the image of zero registers.
        let zero = creation([&[0; 48], &[0; 48], &[0; 48]]);
        assert_eq!(image(&named, &zero), Ok(debug.digest()));
        assert!(image(&simulated(&[&measurement]), &zero).is_err());
    }

    /// A sealed key under `key`, with the data key `ct` that `data_key` writes as a
    /// ciphertext, and with `document`.
    fn sealed_key(key: &str, document: &Evidence) -> SealedKey {
        SealedKey {
            key_arn: key.into(),
            data_key: b"ct".to_vec(),
            key: Vec::new(),
            document: document.clone(),
        }
    }

    /// No document: what a test that reads none stores.
    fn no_document() -> Evidence {
        Evidence {
            kind: PlatformKind::Nitro,
            document: Vec::new(),
        }
    }

    const OTHER_KEY: &str = "arn:aws:kms:us-east-1:123456789012:key/other";

    #[test]
    fn a_boot_has_only_its_own_requests_signed() {
        let create = creation([&[1; 48], &[2; 48], &[3; 48]]);
        let requests = [
            create.clone(),
            data_key("GenerateDataKey", KEY, b"document"),
            data_key("GenerateDataKey", OTHER_KEY, b"document"),
            data_key("Decrypt", KEY, b"document"),
        ];
        let expected = |boot: &Boot| -> Vec<bool> {
            requests
                .iter()
                .map(|request| boot.expects(request, 0).is_ok())
                .collect()
        };
        // A boot that seals a new key creates one KMS key, then takes data keys of the key
        // that a signed request named first, and has nothing unwrapped.
        let mut sealing = Boot::new(None, 0);
        assert_eq!(expected(&sealing), [true, false, false, false]);
        sealing.signed(&create);
        assert_eq!(expected(&sealing), [false, true, true, false]);
        sealing.signed(&requests[1]);
        assert_eq!(expected(&sealing), [false, true, false, false]);
        // A boot that restores a key only has that key's data key unwrapped: not the data key
        // of another KMS key, nor another data key of that key.
        let sealed = sealed_key(KEY, &no_document());
        let restoring = Boot::new(Some(&sealed), 0);
        assert_eq!(expected(&restoring), [false, false, false, true]);
        assert!(
            restoring
                .expects(&data_key("Decrypt", OTHER_KEY, b"document"), 0)
                .is_err()
        );
        let of_another = SealedKey {
            data_key: b"another".to_vec(),
            ..sealed
        };
        assert!(
            Boot::new(Some(&of_another), 0)
                .expects(&requests[3], 0)
                .is_err()
        );
        // A boot whose preparations took the time of its requests does not start.
        let began = Began(1000);
        assert!(began.starts(999).is_ok());
        assert!(began.starts(1000 + BOOT_LIMIT_S / 2).is_ok());
        let late = began.starts(1001 + BOOT_LIMIT_S / 2).unwrap_err();
        assert!(late.to_string().contains("was not told to boot"), "{late}");
        // Nothing is signed for a boot that is kept open for longer than a boot takes.
        let open = Boot::new(None, 1000);
        assert!(open.expects(&create, 1000 + BOOT_LIMIT_S).is_ok());
        assert!(open.expects(&create, 1001 + BOOT_LIMIT_S).is_err());
        let open = Boot::new(Some(&sealed_key(KEY, &no_document())), 1000);
        assert!(open.expects(&requests[3], 1000 + BOOT_LIMIT_S).is_ok());
        assert!(open.expects(&requests[3], 1001 + BOOT_LIMIT_S).is_err());
    }

    #[test]
    fn a_boots_signed_requests_name_the_kms_key_that_its_enclave_creates() {
        let create = creation([&[1; 48], &[2; 48], &[3; 48]]);
        let first = data_key("GenerateDataKey", KEY, b"document");
        let mut boot = Boot::new(None, 1_800_000_000);
        assert_eq!(boot.left(), None);
        // A data key names no new key before a creation was signed.
        boot.signed(&first);
        assert_eq!((boot.signer, boot.key.clone()), (None, None));
        // After the creation, a key may exist that no request has named yet. The command that
        // deletes it takes only a key that KMS created since the boot began.
        boot.signed(&create);
        assert_eq!(boot.signer, Some(SIGNER));
        let left = boot.left().unwrap();
        let since =
            "--signer 0x1111111111111111111111111111111111111111 --created-since 1800000000";
        assert!(left.contains(&key_description(&SIGNER)), "{left}");
        assert!(
            left.contains(&format!("delete-kms-key ARN {since}")),
            "{left}"
        );
        // The first data key after it names the key, and a later one does not rename it.
        boot.signed(&first);
        boot.signed(&data_key("GenerateDataKey", OTHER_KEY, b"document"));
        assert_eq!(boot.key, Some(KeyArn::parse(KEY).unwrap()));
        let left = boot.left().unwrap();
        assert!(
            left.contains(&format!("delete-kms-key {KEY} {since}")),
            "{left}"
        );
        // A boot that restores a key creates none.
        let mut restoring = Boot::new(Some(&sealed_key(KEY, &no_document())), 1_800_000_000);
        restoring.signed(&create);
        restoring.signed(&first);
        assert_eq!((restoring.signer, restoring.key.clone()), (None, None));
        assert_eq!(restoring.left(), None);
    }

    #[test]
    fn the_command_that_a_failed_boot_gives_is_one_of_this_command_line() {
        use clap::Parser as _;

        let mut boot = Boot::new(None, 1_800_000_000);
        boot.signed(&creation([&[1; 48], &[2; 48], &[3; 48]]));
        for named in [false, true] {
            if named {
                boot.signed(&data_key("GenerateDataKey", KEY, b"document"));
            }
            let left = boot.left().unwrap();
            let (_, command) = left.rsplit_once("(zkvm-tee ").unwrap();
            let command = command.strip_suffix(')').unwrap();
            assert_eq!(command.contains(" ARN "), !named, "{command}");
            let line = command.replace(" ARN ", &format!(" {KEY} "));
            let parsed =
                crate::Cli::try_parse_from(["zkvm-tee"].into_iter().chain(line.split(' ')));
            assert!(parsed.is_ok(), "{line}: {parsed:?}");
        }
    }

    #[test]
    fn a_new_sealed_key_is_written_only_as_what_its_boot_made() {
        const BEGAN_S: u64 = 1_800_000_000;
        const NOW_MS: u64 = BEGAN_S * 1000 + 2000;
        let platform = SimulatedNsm::new(
            SimulatedNsm::pcrs("zkvm-tee-cli sealed"),
            Clock::manual(BEGAN_S * 1000 - 3_600_000),
        );
        let measurement = platform.measurement().unwrap().digest();
        let simulated = verifiers(true);
        let mut boot = Boot::new(None, BEGAN_S);
        boot.signed(&creation([&[1; 48], &[2; 48], &[3; 48]]));
        boot.signed(&data_key("GenerateDataKey", KEY, b"document"));
        // A sealed key's document of that signing key, as the platform's clock stands.
        let issue = || {
            platform
                .attest(&ReportData::sealed_key_document(SIGNER), &[])
                .unwrap()
        };
        let made = |boot: &Boot, key: &str, held: &Evidence, document: &Evidence, image| {
            boot.sealed(&sealed_key(key, held), document, image, &simulated, NOW_MS)
        };
        // An hour before the boot: what anyone may hold of a key in use. Then just outside
        // what the clocks may differ by, and just inside it.
        let earlier = issue();
        platform.advance(3_600_000 - 61_000);
        let before = issue();
        platform.advance(2000);
        let within = issue();
        platform.advance(60_000);
        let document = issue();
        let unsealed = platform
            .attest(&ReportData::key_document(SIGNER), &[])
            .unwrap();
        let of_another = platform
            .attest(&ReportData::sealed_key_document([0x22; 20]), &[])
            .unwrap();
        // And after this machine's now, inside what the clocks may differ by and outside it.
        platform.advance(60_000);
        let ahead = issue();
        platform.advance(2000);
        let later = issue();
        for accepted in [&document, &within, &ahead] {
            let key = made(&boot, KEY, accepted, accepted, measurement).unwrap();
            assert_eq!(key.as_str(), KEY);
        }
        for refused in [&earlier, &before, &later, &unsealed, &of_another] {
            assert!(made(&boot, KEY, refused, refused, measurement).is_err());
        }
        // The sealed key holds the document that was checked, and is under the KMS key that
        // the signed requests named; the document is one of the image, under the root.
        assert!(made(&boot, KEY, &earlier, &document, measurement).is_err());
        assert!(made(&boot, OTHER_KEY, &document, &document, measurement).is_err());
        let debug = Measurement::Nitro {
            pcr0: [0; 48],
            pcr1: [0; 48],
            pcr2: [0; 48],
        };
        assert!(made(&boot, KEY, &document, &document, debug.digest()).is_err());
        let sealed = sealed_key(KEY, &document);
        assert!(
            boot.sealed(&sealed, &document, measurement, &verifiers(false), NOW_MS)
                .is_err()
        );
        // Nothing bears out a sealed key whose KMS key no signed request named.
        let unnamed = Boot::new(None, BEGAN_S);
        assert!(made(&unnamed, KEY, &document, &document, measurement).is_err());
        // Nor a document that was issued after the boot could still have a request signed:
        // what another boot made while this one was kept open.
        platform.advance((BOOT_LIMIT_S + CLOCK_MARGIN_S) * 1000 - 64_000);
        let last = issue();
        platform.advance(2000);
        let after = issue();
        let much_later = (BEGAN_S + 600) * 1000;
        let sealed = |document: &Evidence| {
            boot.sealed(
                &sealed_key(KEY, document),
                document,
                measurement,
                &simulated,
                much_later,
            )
        };
        assert!(sealed(&last).is_ok());
        assert!(sealed(&after).is_err());
    }

    #[test]
    fn the_account_is_asked_of_sts_for_the_credentials_alone() {
        let inherited = || {
            [
                "AWS_PROFILE",
                "AWS_ENDPOINT_URL",
                "AWS_ENDPOINT_URL_STS",
                "AWS_CONFIG_FILE",
                "AWS_ROLE_ARN",
                "AWS_SESSION_TOKEN",
                "HOME",
                "PATH",
            ]
            .map(OsString::from)
            .into_iter()
        };
        let environment = |command: &Command| -> Vec<(String, Option<String>)> {
            let text = |value: &std::ffi::OsStr| value.to_str().unwrap().to_owned();
            let mut variables: Vec<_> = command
                .get_envs()
                .map(|(name, value)| (text(name), value.map(text)))
                .collect();
            variables.sort();
            variables
        };
        let set = |name: &str, value: &str| (name.to_owned(), Some(value.to_owned()));
        let unset = |name: &str| (name.to_owned(), None);
        let sts = caller_identity(&credentials(Some("session")), "us-east-1", inherited());
        // Nothing of the AWS configuration around it is left: a profile, a role or an endpoint
        // of the environment or of a file would answer for another account.
        assert_eq!(
            environment(&sts),
            [
                set("AWS_ACCESS_KEY_ID", "AKIDEXAMPLE"),
                set("AWS_CONFIG_FILE", "/dev/null"),
                set("AWS_EC2_METADATA_DISABLED", "true"),
                unset("AWS_ENDPOINT_URL"),
                unset("AWS_ENDPOINT_URL_STS"),
                unset("AWS_PROFILE"),
                unset("AWS_ROLE_ARN"),
                set("AWS_SECRET_ACCESS_KEY", "secret"),
                set("AWS_SESSION_TOKEN", "session"),
                set("AWS_SHARED_CREDENTIALS_FILE", "/dev/null"),
            ]
        );
        let arguments: Vec<_> = sts
            .get_args()
            .map(|argument| argument.to_str().unwrap())
            .collect();
        assert_eq!(
            arguments,
            [
                "sts",
                "get-caller-identity",
                "--region",
                "us-east-1",
                "--endpoint-url",
                "https://sts.us-east-1.amazonaws.com",
                "--query",
                "Account",
                "--output",
                "text",
            ]
        );
        // Long-term credentials have no session token, whatever the environment holds.
        let sts = caller_identity(&credentials(None), "us-east-1", inherited());
        assert!(environment(&sts).contains(&unset("AWS_SESSION_TOKEN")));
    }

    #[test]
    fn a_kms_key_is_deleted_only_as_one_that_names_its_signing_key() {
        use serde_json::json;

        let arn = KeyArn::parse(KEY).unwrap();
        let description = key_description(&SIGNER);
        let held = json!([description, "2026-11-28T01:07:11.411000+09:00"]);
        assert!(created_for(&arn, &held, &SIGNER, None).is_ok());
        // A key that a failed boot left is no older than the boot: one in use for longer is.
        assert!(created_for(&arn, &held, &SIGNER, Some(1_795_795_631)).is_ok());
        assert!(created_for(&arn, &held, &SIGNER, Some(1_795_795_632)).is_err());
        assert!(created_for(&arn, &json!([description, null]), &SIGNER, Some(0)).is_err());
        let of_another = key_description(&[0x22; 20]);
        for described in [
            json!(""),
            json!(null),
            json!("zkvm-tee sealing key"),
            json!(of_another),
        ] {
            let held = json!([described, 1_795_795_631.411]);
            assert!(created_for(&arn, &held, &SIGNER, None).is_err(), "{held}");
        }
    }

    #[test]
    fn the_times_of_the_aws_cli_are_read_in_either_form() {
        use serde_json::json;

        for (time, seconds) in [
            (json!("2026-11-28T01:07:11.411000+09:00"), 1_795_795_631),
            (json!("2026-11-27T16:07:11Z"), 1_795_795_631),
            (json!("2026-11-27T11:07:11.5-05:00"), 1_795_795_631),
            (json!(1_795_795_631.411), 1_795_795_631),
            (json!(1_795_795_631), 1_795_795_631),
            (json!("1970-01-01T00:00:00+00:00"), 0),
            (json!("2024-02-29T23:59:59+00:00"), 1_709_251_199),
            (json!("2100-03-01T00:00:00Z"), 4_107_542_400),
        ] {
            assert_eq!(unix_seconds(&time), Some(seconds), "{time}");
        }
        for time in [
            json!(null),
            json!("yesterday"),
            json!("2026-11-27T16:07Z"),
            json!("2026-11-27T16:07:11"),
            json!("2026-13-27T16:07:11Z"),
            json!("2026-11-27T25:07:11Z"),
            json!("2026-11-27T16:07:11+99:00"),
            json!("99999999999999999-11-27T16:07:11Z"),
            json!("2026-11-27T16:07:11+9223372036854775807:00"),
        ] {
            assert_eq!(unix_seconds(&time), None, "{time}");
        }
    }
}
