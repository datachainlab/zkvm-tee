//! KMS sealing and restoration for Nitro enclaves. The host relays KMS traffic and has
//! requests signed for the configured image, either locally or through a `sealing signer`.
use crate::{
    files::{Published, SealedKeyCreation, same_file, taken},
    nitro::{Client, address, eif_pcrs, image_policy, measurement_digest, read_sealed},
    now_ms,
    output::{Output, Written},
    verifiers,
};
use anyhow::{Context as _, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use clap::{Args, Subcommand};
use std::{
    ffi::OsString,
    fs, io,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use zkvm_tee_attest::{Signer, Verifiers};
use zkvm_tee_host::{
    kms::{
        Signature, Signing, Subject, instance_account, instance_credentials, remote_signer,
        serve_signer, sign, subject_of,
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
/// How long after its beginning a boot still has a request signed. An enclave asks KMS for its
/// new key's data key for some ten seconds at most; whoever kept a boot open for longer could
/// name what another boot made meanwhile.
const BOOT_LIMIT: Duration = Duration::from_secs(120);
/// What goes with the error of an enclave that booted while nothing was kept of its answer.
const UNKEPT: &str = "the enclave booted, and nothing was kept of its answer: terminate the \
                      enclave";

/// When a command turned to the enclave that it boots. A caller takes it before the enclave
/// says anything, so that the enclave's pace moves none of the boot's bounds: how long its
/// requests are signed, and how old a KMS key or a generation document of the boot can be.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Began {
    /// By this machine's clock (Unix seconds), to compare with what KMS and the enclave date.
    unix_s: u64,
    /// On a clock that only goes forward, to tell how long the boot has been open: this
    /// machine's clock may be set back meanwhile.
    at: Instant,
}

impl Began {
    pub(crate) fn now() -> Result<Self> {
        Ok(Self {
            unix_s: now_ms()? / 1000,
            at: Instant::now(),
        })
    }
}

/// Whether a boot that has been `open` so long can still start: its requests are signed for
/// [`BOOT_LIMIT`] from its beginning, and what came before the enclave is told to boot may take
/// half of that. An enclave that was told nothing can be booted by another command, and one
/// whose requests are refused cannot.
fn startable(open: Duration) -> Result<()> {
    ensure!(
        open <= BOOT_LIMIT / 2,
        "the enclave was not told to boot: {} seconds passed before its boot could start, of \
         the {} in which a boot's KMS requests are signed. Run the command again",
        open.as_secs(),
        BOOT_LIMIT.as_secs()
    );
    Ok(())
}

#[derive(Debug, Args)]
#[group(conflicts_with = "simulation")]
pub struct KmsOpts {
    /// Use AWS KMS in REGION for an enclave of `--measurement`. Restore an existing sealed key
    /// or, unless `--restore-signer` is given, seal a new signing key under a new KMS key.
    #[arg(long, value_name = "REGION", requires = "sealed")]
    pub kms: Option<String>,
    /// The sealed key.
    #[arg(long, value_name = "FILE", requires = "kms")]
    pub sealed: Option<PathBuf>,
    /// Require an existing sealed key whose generation document names this signing address.
    #[arg(long, value_name = "SIGNER", value_parser = address, requires = "sealed")]
    pub restore_signer: Option<Address>,
    /// The parent's vsock port for the enclave's KMS connections, which this process relays to
    /// the region's KMS endpoint while it boots the enclave.
    #[arg(long, default_value_t = 8000, requires = "kms")]
    pub proxy_port: u32,
    /// A `vsock-proxy` on the parent already relays the port to KMS: do not relay it here.
    #[arg(long, requires = "kms")]
    pub external_proxy: bool,
    /// Have the `sealing signer` at ADDRESS sign the enclave's KMS requests, instead of this
    /// process with its AWS credentials. The signer signs for the images that it was started
    /// for, and is passed only the requests of an enclave of `--measurement`.
    #[arg(long, value_name = "ADDRESS", requires = "kms")]
    pub signer: Option<String>,
}

impl KmsOpts {
    /// Writing the generation document must preserve the sealed key and its recovery files.
    pub(crate) fn check_document(&self, document: &Path) -> Result<()> {
        if let Some(sealed) = self.sealed.as_deref() {
            ensure!(
                !same_file(sealed, document)?,
                "--sealed and --document name the same file, {}: give each its own",
                sealed.display()
            );
            for path in [
                SealedKeyCreation::lock_path(sealed),
                SealedKeyCreation::pending_path(sealed),
            ] {
                ensure!(
                    !same_file(&path, document)?,
                    "--document names {}, which is reserved for sealing",
                    path.display()
                );
            }
        }
        Ok(())
    }

    /// Bind local or remote signing to this image and the credentials' account and region.
    fn signing(&self, region: &str, measurement: MeasurementDigest) -> Result<(Location, Signing)> {
        let (location, sign): (Location, Signing) = if let Some(address) = &self.signer {
            let (location, sign) = remote_signer(address.clone())?;
            // The signer signs for the images that it was started for, which may be more.
            let images = Images::new(verifiers(false), vec![measurement]);
            (location.clone(), Box::new(passing(images, location, sign)))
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

    fn key_to_restore(
        &self,
        file: &Path,
        measurement: MeasurementDigest,
        now_ms: u64,
    ) -> Result<Option<SealedKey>> {
        if !taken(file)? {
            ensure!(
                self.restore_signer.is_none(),
                "--restore-signer needs an existing sealed key at {}",
                file.display()
            );
            return Ok(None);
        }
        let key = read_sealed(file)?;
        if self.restore_signer.is_some() {
            self.check_restore(&key.document, measurement, now_ms)?;
        }
        Ok(Some(key))
    }

    pub(crate) fn check_restore(
        &self,
        document: &Evidence,
        measurement: MeasurementDigest,
        now_ms: u64,
    ) -> Result<()> {
        let signer = sealed_signer(document, measurement, &verifiers(false), now_ms)?;
        if let Some(expected) = self.restore_signer {
            ensure!(
                signer.address == expected,
                "the sealed key names signer 0x{}, expected 0x{} from --restore-signer",
                hex::encode(signer.address),
                hex::encode(expected)
            );
        }
        Ok(())
    }

    /// Boot an enclave, signing its KMS requests for `measurement`.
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
        let sealed = self.key_to_restore(file, measurement, now_ms()?)?;
        let creation = if sealed.is_none() {
            Some(SealedKeyCreation::acquire(file)?)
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
        let mut boot = Boot::new(sealed.as_ref(), began.unix_s);
        boot.creation = creation.map(|creation| (creation, location.clone()));
        // A restored key comes back with the generation document of its file.
        let restored = sealed.as_ref().map(|sealed| sealed.document.clone());
        let endpoint = format!("{}:443", location.endpoint());
        let sealing = Sealing {
            account: location.account().to_owned(),
            region: location.region().to_owned(),
            proxy_port: self.proxy_port,
            sealed,
        };
        let mut signing = |request: &KmsRequest| boot.sign(request, began.at.elapsed(), &mut sign);
        startable(began.at.elapsed())?;
        let start = || client.init_sealed(Some(sealing), &mut signing);
        let booted = match self.relay(address)? {
            Some(port) => relay::while_relaying(&port, &endpoint, start),
            None => start(),
        };
        // What a boot that ends here may have left in KMS goes with its error.
        let booted = booted.map_err(|error| boot.failed(error.into()))?;
        let restored = restored.as_ref();
        let now = now_ms().map_err(|error| boot.failed(error.context(UNKEPT)))?;
        let kept = keep(
            &boot,
            &booted,
            restored,
            measurement,
            &verifiers(false),
            now,
        )?;
        // The key is kept: nothing that fails from here on is a reason to delete its KMS key.
        kept.report(file, out)?;
        Ok(booted.document)
    }
}

/// Write `line` to the standard error, under its lock: a line of the record of a boot's KMS
/// key is not written into a line that another thread writes there.
fn note(line: &str) -> io::Result<()> {
    line_to(&io::stderr().lock(), line)
}

/// Write `line` to the descriptor `to`, as to a file and in one write, unless the system cuts
/// it short: the line stays whole in a file that another stream is appended to as well. The
/// standard error is written to so, and not through the standard library's `stderr`, which
/// reports a write that its descriptor refuses, as one that is open for reading alone does,
/// as done: the record of a boot's KMS key is not to be taken for written when it is not.
fn line_to(to: &impl std::os::fd::AsFd, line: &str) -> io::Result<()> {
    use std::io::Write as _;
    let mut file = fs::File::from(to.as_fd().try_clone_to_owned()?);
    file.write_all(format!("{line}\n").as_bytes())
}

/// What `--json` says of a new sealed key.
#[derive(serde::Serialize)]
struct NewKey<'a> {
    new: Written<'a>,
    kms_key: &'a str,
}

/// What `--json` says of a restored key.
#[derive(serde::Serialize)]
struct RestoredKey<'a> {
    restored: &'a Path,
}

/// What `init` kept of a booted enclave's answer.
#[derive(Debug)]
enum Kept {
    /// A new sealed key of so many bytes, in the file, under the KMS key that the enclave
    /// named.
    New {
        key: KeyArn,
        bytes: usize,
        published: Published,
    },
    /// Nothing new: the enclave answered as one that restored the file's key.
    Restored,
}

impl Kept {
    /// Say what was kept of the answer, in `file`.
    fn report(self, file: &Path, out: &mut Output) -> Result<()> {
        match self {
            Self::New {
                key,
                bytes,
                published,
            } => {
                published.warn("the sealed key, whose KMS key is in use,", file);
                let new = NewKey {
                    new: Written { file, bytes },
                    kms_key: key.as_str(),
                };
                out.put("sealed", new, || {
                    format!(
                        "sealed      a new key, written to {}, under the KMS key {key}, as the \
                         enclave named it",
                        file.display()
                    )
                })
            }
            Self::Restored => out.put("sealed", RestoredKey { restored: file }, || {
                format!(
                    "sealed      restored from {}, as the enclave answered",
                    file.display()
                )
            }),
        }
    }
}

/// Validate the boot's answer before saving a new key or reporting a restoration.
fn keep(
    boot: &Boot,
    booted: &Booted,
    restored: Option<&Evidence>,
    measurement: MeasurementDigest,
    verifiers: &Verifiers,
    now_ms: u64,
) -> Result<Kept> {
    let unkept = |error: anyhow::Error| boot.failed(error.context(UNKEPT));
    match (&booted.sealed, restored) {
        (Some(sealed), None) => {
            let key = boot
                .sealed(sealed, &booted.document, measurement, verifiers, now_ms)
                .map_err(unkept)?;
            let bytes = postcard::to_allocvec(sealed).map_err(|err| unkept(err.into()))?;
            let (creation, _) = boot
                .creation
                .as_ref()
                .context("missing lock for a new sealed key")?;
            let file = creation.path();
            let published = creation.publish(&bytes).with_context(|| {
                format!(
                    "keep KMS key {key} in use until you check {} and {}. The boot record is in {}",
                    file.display(),
                    SealedKeyCreation::pending_path(file).display(),
                    SealedKeyCreation::lock_path(file).display()
                )
            })?;
            // Publication succeeded even if stderr has closed.
            let _ = (boot.note)(&format!(
                "wrote the sealed key to {}: its KMS key, {key}, is in use",
                file.display()
            ));
            Ok(Kept::New {
                key,
                bytes: bytes.len(),
                published,
            })
        }
        (None, Some(held)) => {
            boot.restored(held, &booted.document, measurement, verifiers, now_ms)
                .map_err(unkept)?;
            Ok(Kept::Restored)
        }
        _ => Err(unkept(anyhow::anyhow!(
            "the enclave did not seal or restore a key as asked"
        ))),
    }
}

/// `sign`, for the requests of an enclave of `images` alone, in `location`: any other request
/// is refused here, and is not passed to `sign`.
fn passing(
    images: Images,
    location: Location,
    mut sign: impl FnMut(&KmsRequest) -> Signature,
) -> impl FnMut(&KmsRequest) -> Signature {
    move |request| {
        images.allow(&subject_of(&location, request)?)?;
        sign(request)
    }
}

/// One boot's dealings with KMS, as the host sees them: which requests the boot makes, and
/// what those that were signed say of the KMS key that the enclave creates for a new signing
/// key. The host reads none of KMS's answers, so what the requests name is the word of whoever
/// sent them: a generation document of this boot bears out the signing key ([`Self::sealed`]),
/// and nothing here the KMS key, which `sealing delete-kms-key` checks against what KMS holds.
struct Boot {
    /// Held for a new key until its sealed file is durable.
    creation: Option<(SealedKeyCreation, Location)>,
    /// The KMS key and the wrapped data key of the sealed key to restore, as the enclave's
    /// request names them (`KeyId`, `CiphertextBlob`); none for a boot that seals a new key.
    restoring: Option<(String, String)>,
    /// When the boot began (Unix seconds): see [`Began`].
    began_s: u64,
    /// The signing key that the creation that was signed names, in its description.
    signer: Option<Address>,
    /// The KMS key that the first request for a data key after it names.
    key: Option<KeyArn>,
    /// Whether the unwrapping of the data key to restore was signed.
    unwrapped: bool,
    /// Where the boot's record of its KMS key goes, a line at a time: the standard error.
    note: fn(&str) -> io::Result<()>,
}

impl Boot {
    fn new(sealed: Option<&SealedKey>, began_s: u64) -> Self {
        Self {
            creation: None,
            restoring: sealed.map(|key| (key.key_arn.clone(), STANDARD.encode(&key.data_key))),
            began_s,
            signer: None,
            key: None,
            unwrapped: false,
            note,
        }
    }

    /// Have `sign` sign `request`, if it is one that this boot makes, `open` so long. The
    /// signature is returned only once what the request says of a new KMS key is on the boot's
    /// record: whoever is handed it has KMS create the key, or name it.
    fn sign(
        &mut self,
        request: &KmsRequest,
        open: Duration,
        sign: impl FnOnce(&KmsRequest) -> Signature,
    ) -> Signature {
        self.expects(request, open)?;
        let signature = sign(request)?;
        self.signed(request)?;
        Ok(signature)
    }

    /// Whether `request` is one that this boot makes, `open` so long: a boot that restores a
    /// key only has that key's data key unwrapped, and one that seals a new key creates one
    /// KMS key and then takes data keys of one key, the first that a signed request named.
    /// Nothing else is signed for the boot, whatever its enclave asks, and nothing once the
    /// boot has been open for longer than a boot takes.
    fn expects(&self, request: &KmsRequest, open: Duration) -> Result<(), String> {
        if open > BOOT_LIMIT {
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

    /// Note `request`, which was signed, and put on record what it says of a new KMS key, and
    /// since when KMS can have created that key: a command that is stopped says nothing more.
    /// An error means that the record could not be written, and the signature is not to be
    /// returned: no key is created, or named, that the record does not show.
    fn signed(&mut self, request: &KmsRequest) -> Result<(), String> {
        if self.restoring.is_some() {
            self.unwrapped |= request.operation == Operation::Decrypt.name();
            return Ok(());
        }
        let body: serde_json::Value =
            serde_json::from_slice(&request.body).map_err(|error| error.to_string())?;
        let note = self.note;
        let record = |line: String| {
            note(&line).map_err(|error| {
                format!(
                    "the boot's record of its KMS key could not be written to the standard \
                     error ({error}): the signature is not returned"
                )
            })
        };
        let recovery_error = |error| {
            format!(
                "could not persist the KMS recovery record ({error}): the signature is not returned"
            )
        };
        if request.operation == Operation::CreateKey.name() {
            let signer = body["Description"]
                .as_str()
                .and_then(described_signer)
                .ok_or("cannot record the signer from the CreateKey description")?;
            let address = hex::encode(signer);
            record(format!("{SIGNED_CREATION}0x{address}"))?;
            record(format!(
                "the boot began at {0} (Unix seconds): if it writes no sealed key, delete \
                 a KMS key that it leaves only once no other boot of yours that seals a \
                 new key is running and no sealed key of yours names the key, and only \
                 with `sealing delete-kms-key --created-since {0}`",
                self.began_s
            ))?;
            if let Some((creation, location)) = &self.creation {
                creation
                    .record(&format!(
                        "account={} region={} signer=0x{address} created_since={}",
                        location.account(),
                        location.region(),
                        self.began_s
                    ))
                    .map_err(recovery_error)?;
            }
            (self.signer, self.key) = (Some(signer), None);
        } else if let (Some(signer), None) = (self.signer, &self.key)
            && request.operation == Operation::GenerateDataKey.name()
        {
            let key = body["KeyId"]
                .as_str()
                .and_then(|arn| KeyArn::parse(arn).ok())
                .ok_or("cannot record the KMS key from GenerateDataKey")?;
            record(format!("{NAMED_KEY}0x{}: {key}", hex::encode(signer)))?;
            if let Some((creation, _)) = &self.creation {
                creation
                    .record(&format!("kms_key={key}"))
                    .map_err(recovery_error)?;
            }
            self.key = Some(key);
        }
        Ok(())
    }

    /// Bind the returned file and its document to this boot's signed requests and time window.
    /// Only KMS can confirm the association between its key and the signing address at cleanup.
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
        let admitted = sealed_signer(document, measurement, verifiers, ahead(now_ms))?;
        ensure!(
            Some(admitted.address) == self.signer,
            "the generation document names another signer than the KMS key's creation did"
        );
        let issued_s = admitted.issued_at_ms / 1000;
        ensure!(
            issued_s + CLOCK_MARGIN_S >= self.began_s
                && issued_s <= self.began_s + BOOT_LIMIT.as_secs() + CLOCK_MARGIN_S,
            "the sealed key's generation document was issued at {issued_s} (Unix seconds), not \
             during this boot, which began at {} by this machine's clock",
            self.began_s
        );
        Ok(key)
    }

    /// Require a signed unwrap and the original generation document.
    fn restored(
        &self,
        held: &Evidence,
        answered: &Evidence,
        measurement: MeasurementDigest,
        verifiers: &Verifiers,
        now_ms: u64,
    ) -> Result<()> {
        ensure!(
            self.unwrapped,
            "the enclave answered as one that restored a key, and had no data key unwrapped"
        );
        ensure!(
            answered == held,
            "the enclave restored a key with another generation document than its file's"
        );
        sealed_signer(held, measurement, verifiers, ahead(now_ms))?;
        Ok(())
    }

    /// `error`, with what the boot that ends with it may have left in KMS.
    fn failed(&self, error: anyhow::Error) -> anyhow::Error {
        match self.left() {
            Some(left) => error.context(left),
            None => error,
        }
    }

    /// What a boot that wrote no sealed key may have left in KMS, and what to do about it.
    /// The key and the signing key are those that the requests named, so the command deletes
    /// only a key that KMS created since the boot began: a key in use for longer is older,
    /// and no request is signed for a boot that is kept open. A key that another boot sealed
    /// under meanwhile is as young, and a sealed key of the operator's names it, once that
    /// boot has ended: the message says to wait for the other boots and then to look, since
    /// nothing here tells such a key from this boot's.
    fn left(&self) -> Option<String> {
        let signer = format!("0x{}", hex::encode(self.signer?));
        let since = self.began_s;
        Some(match &self.key {
            Some(key) => format!(
                "the enclave's requests named {key} as the KMS key that it created for the \
                 signing key {signer}, and this boot wrote no sealed key for it. A KMS key \
                 that a sealed key of yours names is in use, whatever a boot's requests say, \
                 and a boot writes its sealed key only at its end: once no other boot of \
                 yours that seals a new key is running, and if no sealed key names this one \
                 (zkvm-tee nitro identity --sealed FILE), schedule its deletion (zkvm-tee \
                 nitro sealing delete-kms-key {key} --signer {signer} --created-since {since})"
            ),
            None => format!(
                "the creation of a KMS key for the signing key {signer} was signed, and no \
                 request named the key. If KMS created it, it is described {:?} and was \
                 created since {since} (Unix seconds), and nothing else tells it from another \
                 key of that description. A KMS key that a sealed key of yours names is in \
                 use (zkvm-tee nitro identity --sealed FILE), and a boot writes its sealed \
                 key only at its end: once no other boot of yours that seals a new key is \
                 running, schedule the deletion only of one that no sealed key names \
                 (zkvm-tee nitro sealing delete-kms-key ARN --signer {signer} --created-since \
                 {since})",
                key_description(&self.signer?)
            ),
        })
    }
}

fn sealed_signer(
    document: &Evidence,
    measurement: MeasurementDigest,
    verifiers: &Verifiers,
    now_ms: u64,
) -> Result<Signer> {
    let signer = image_policy(measurement)
        .admit(verifiers, document, now_ms)
        .context("the generation document of the sealed key")?;
    ensure!(
        signer.kms_sealed,
        "the generation document does not identify a KMS-sealed key"
    );
    Ok(signer)
}

/// `now_ms` with what an enclave's clock may be ahead of this machine's.
const fn ahead(now_ms: u64) -> u64 {
    now_ms.saturating_add(CLOCK_MARGIN_S * 1000)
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
    if text.contains('T') {
        let date = chrono::DateTime::parse_from_rfc3339(&text).ok()?;
        return (chrono::Datelike::year(&date) >= 1970)
            .then(|| date.timestamp_millis().div_euclid(1000));
    }
    let seconds = if let Some((seconds, fraction)) = text.split_once('.') {
        if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        seconds
    } else {
        &text
    };
    if !seconds.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    seconds.parse().ok()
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
pub(crate) mod tests {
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

    pub(crate) fn restore_fixture() -> (SealedKey, Signer) {
        let document = Evidence {
            kind: PlatformKind::Nitro,
            document: include_bytes!("../../crates/nitro/tests/data/nitro-sealed-generation.cbor")
                .to_vec(),
        };
        let verified = verifiers(false).verify(&document).unwrap();
        let signer = image_policy(verified.measurement.digest())
            .admit(&verifiers(false), &document, verified.issued_at_ms)
            .unwrap();
        (sealed_key(KEY, &document), signer)
    }

    #[test]
    fn pinned_restore_requires_matching_signer_and_image() {
        let (sealed, signer) = restore_fixture();
        let image = signer.measurement;
        let now = signer.issued_at_ms;
        let path = std::env::temp_dir().join(format!("zkvm-tee-restore-{}", std::process::id()));
        let _ = fs::remove_file(&path);
        let mut options = KmsOpts {
            kms: Some("us-east-1".into()),
            sealed: Some(path.clone()),
            restore_signer: None,
            proxy_port: 8000,
            external_proxy: false,
            signer: None,
        };
        for reserved in [
            SealedKeyCreation::lock_path(&path),
            SealedKeyCreation::pending_path(&path),
        ] {
            assert!(options.check_document(&reserved).is_err());
        }
        assert_eq!(options.key_to_restore(&path, image, now).unwrap(), None);
        options.restore_signer = Some(signer.address);
        assert!(options.key_to_restore(&path, image, now).is_err());
        fs::write(&path, postcard::to_allocvec(&sealed).unwrap()).unwrap();
        assert_eq!(
            options.key_to_restore(&path, image, now).unwrap(),
            Some(sealed)
        );
        assert!(options.key_to_restore(&path, [0; 32].into(), now).is_err());
        options.restore_signer = Some([0; 20]);
        assert!(options.key_to_restore(&path, image, now).is_err());
        fs::remove_file(path).unwrap();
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
    fn boot_restricts_kms_requests_by_mode_and_elapsed_time() {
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
                .map(|request| boot.expects(request, Duration::ZERO).is_ok())
                .collect()
        };
        // A boot that seals a new key creates one KMS key, then takes data keys of the key
        // that a signed request named first, and has nothing unwrapped.
        let mut sealing = Boot::new(None, 0);
        assert_eq!(expected(&sealing), [true, false, false, false]);
        sealing.signed(&create).unwrap();
        assert_eq!(expected(&sealing), [false, true, true, false]);
        sealing.signed(&requests[1]).unwrap();
        assert_eq!(expected(&sealing), [false, true, false, false]);
        // A boot that restores a key only has that key's data key unwrapped: not the data key
        // of another KMS key, nor another data key of that key.
        let sealed = sealed_key(KEY, &no_document());
        let restoring = Boot::new(Some(&sealed), 0);
        assert_eq!(expected(&restoring), [false, false, false, true]);
        assert!(
            restoring
                .expects(&data_key("Decrypt", OTHER_KEY, b"document"), Duration::ZERO)
                .is_err()
        );
        let of_another = SealedKey {
            data_key: b"another".to_vec(),
            ..sealed
        };
        assert!(
            Boot::new(Some(&of_another), 0)
                .expects(&requests[3], Duration::ZERO)
                .is_err()
        );
        // A boot whose preparations took the time of its requests does not start.
        let second = Duration::from_secs(1);
        assert!(startable(BOOT_LIMIT / 2).is_ok());
        let late = startable(BOOT_LIMIT / 2 + second).unwrap_err();
        assert!(late.to_string().contains("was not told to boot"), "{late}");
        // Nothing is signed for a boot that is kept open for longer than a boot takes, by the
        // time that passed and whatever this machine's clock says: it may have been set back.
        for began_s in [0, 1000, u64::MAX / 2] {
            let open = Boot::new(None, began_s);
            assert!(open.expects(&create, BOOT_LIMIT).is_ok());
            assert!(open.expects(&create, BOOT_LIMIT + second).is_err());
            let open = Boot::new(Some(&sealed_key(KEY, &no_document())), began_s);
            assert!(open.expects(&requests[3], BOOT_LIMIT).is_ok());
            assert!(open.expects(&requests[3], BOOT_LIMIT + second).is_err());
        }
    }

    #[test]
    fn boot_tracks_created_kms_key_from_signed_requests() {
        let create = creation([&[1; 48], &[2; 48], &[3; 48]]);
        let first = data_key("GenerateDataKey", KEY, b"document");
        let mut boot = Boot::new(None, 1_800_000_000);
        assert_eq!(boot.left(), None);
        // A data key names no new key before a creation was signed.
        boot.signed(&first).unwrap();
        assert_eq!((boot.signer, boot.key.clone()), (None, None));
        // After the creation, a key may exist that no request has named yet. The command that
        // deletes it takes only a key that KMS created since the boot began.
        boot.signed(&create).unwrap();
        assert_eq!(boot.signer, Some(SIGNER));
        let left = boot.left().unwrap();
        let since =
            "--signer 0x1111111111111111111111111111111111111111 --created-since 1800000000";
        assert!(left.contains(&key_description(&SIGNER)), "{left}");
        assert!(
            left.contains(&format!("delete-kms-key ARN {since}")),
            "{left}"
        );
        // Either message says how to tell a key in use: a sealed key names it, once the boot
        // that writes that sealed key has ended.
        let in_use = |left: &str| {
            left.contains("identity --sealed FILE")
                && left.contains("once no other boot of yours that seals a new key is running")
        };
        assert!(in_use(&left), "{left}");
        // The first data key after it names the key, and a later one does not rename it.
        boot.signed(&first).unwrap();
        let other = data_key("GenerateDataKey", OTHER_KEY, b"document");
        boot.signed(&other).unwrap();
        assert_eq!(boot.key, Some(KeyArn::parse(KEY).unwrap()));
        let left = boot.left().unwrap();
        assert!(
            left.contains(&format!("delete-kms-key {KEY} {since}")),
            "{left}"
        );
        assert!(in_use(&left), "{left}");
        // A boot that restores a key creates none, and has had a data key unwrapped only once
        // that was signed.
        let mut restoring = Boot::new(Some(&sealed_key(KEY, &no_document())), 1_800_000_000);
        restoring.signed(&create).unwrap();
        restoring.signed(&first).unwrap();
        assert_eq!((restoring.signer, restoring.key.clone()), (None, None));
        assert_eq!(restoring.left(), None);
        assert!(!restoring.unwrapped);
        let unwrap = data_key("Decrypt", KEY, b"document");
        restoring.signed(&unwrap).unwrap();
        assert!(restoring.unwrapped);
    }

    thread_local! {
        /// What a boot of this test put on record.
        static RECORD: std::cell::RefCell<Vec<String>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    /// A record that takes no line, as a standard error that nobody reads any more.
    fn unwritten(_: &str) -> io::Result<()> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    #[test]
    fn boot_records_kms_requests_before_releasing_signatures() {
        let create = creation([&[1; 48], &[2; 48], &[3; 48]]);
        let first = data_key("GenerateDataKey", KEY, b"document");
        let signatures = std::cell::Cell::new(0);
        let sign = |_: &KmsRequest| -> Signature {
            signatures.set(signatures.get() + 1);
            Ok(vec![("authorization".to_owned(), "signed".to_owned())])
        };
        // A record that keeps its lines for the test.
        let recorded = |line: &str| -> io::Result<()> {
            RECORD.with_borrow_mut(|record| record.push(line.to_owned()));
            Ok(())
        };
        let mut boot = Boot::new(None, 1_800_000_000);
        // A request that the boot does not make is not signed.
        assert!(boot.sign(&first, Duration::ZERO, sign).is_err());
        assert_eq!(signatures.get(), 0);
        // The creation is signed, and its signature stays here if the record cannot be
        // written: no key is created that the record does not show, and the boot left none.
        boot.note = unwritten;
        let error = boot.sign(&create, Duration::ZERO, sign).unwrap_err();
        assert!(error.contains("is not returned"), "{error}");
        assert_eq!(
            (signatures.get(), boot.signer, boot.left()),
            (1, None, None)
        );
        // With the record written, the signature is returned: after the line that says whose
        // key is created, and the one that says since when.
        boot.note = recorded;
        assert!(boot.sign(&create, Duration::ZERO, sign).is_ok());
        let signer = "0x1111111111111111111111111111111111111111";
        RECORD.with_borrow(|record| {
            assert_eq!(record.len(), 2, "{record:?}");
            assert_eq!(record[0], format!("{SIGNED_CREATION}{signer}"));
            let since = record[1].contains("--created-since 1800000000");
            let once = "once no other boot of yours that seals a new key is running";
            assert!(since && record[1].contains(once), "{record:?}");
        });
        // Nor is the signature of the request that names the key returned without its line:
        // the key stays one that no request named.
        boot.note = unwritten;
        assert!(boot.sign(&first, Duration::ZERO, sign).is_err());
        assert_eq!((signatures.get(), boot.key.clone()), (3, None));
        let left = boot.left().unwrap();
        assert!(left.contains("no request named the key"), "{left}");
        boot.note = recorded;
        assert!(boot.sign(&first, Duration::ZERO, sign).is_ok());
        RECORD.with_borrow(|record| {
            assert_eq!(record[2..], [format!("{NAMED_KEY}{signer}: {KEY}")]);
        });
        assert_eq!(boot.key, Some(KeyArn::parse(KEY).unwrap()));
    }

    #[test]
    fn boot_persists_kms_identity_before_releasing_signatures() {
        let directory =
            std::env::temp_dir().join(format!("zkvm-tee-sealing-{}-recovery", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join("key");
        let record = SealedKeyCreation::lock_path(&file);
        let mut boot = Boot::new(None, 1_800_000_000);
        boot.creation = Some((
            SealedKeyCreation::acquire(&file).unwrap(),
            Location::new(ACCOUNT, "us-east-1").unwrap(),
        ));
        let sign = |_: &KmsRequest| Ok(Vec::new());
        let missing_signer = request("CreateKey", &serde_json::json!({}));
        assert!(boot.sign(&missing_signer, Duration::ZERO, sign).is_err());
        assert_eq!(fs::read(&record).unwrap(), b"");

        let create = creation([&[1; 48], &[2; 48], &[3; 48]]);
        boot.sign(&create, Duration::ZERO, sign).unwrap();
        let intent = format!(
            "account={ACCOUNT} region=us-east-1 signer=0x{} created_since=1800000000\n",
            hex::encode(SIGNER)
        );
        assert_eq!(fs::read_to_string(&record).unwrap(), intent);

        let first = data_key("GenerateDataKey", KEY, b"document");
        boot.sign(&first, Duration::ZERO, sign).unwrap();
        boot.sign(&first, Duration::ZERO, sign).unwrap();
        drop(boot);
        assert_eq!(
            fs::read_to_string(&record).unwrap(),
            format!("{intent}kms_key={KEY}\n")
        );
        assert!(SealedKeyCreation::acquire(&file).is_err());
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn log_write_propagates_descriptor_errors() {
        let directory =
            std::env::temp_dir().join(format!("zkvm-tee-sealing-{}-line", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join("record");
        line_to(&fs::File::create(&file).unwrap(), "a line").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"a line\n");
        // A descriptor that is open for reading alone, as a standard error can be: the
        // standard library's `stderr` takes such a write for done.
        assert!(line_to(&fs::File::open(&file).unwrap(), "another").is_err());
        assert_eq!(fs::read(&file).unwrap(), b"a line\n");
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn failed_boot_reports_parseable_cleanup_command() {
        use clap::Parser as _;

        let mut boot = Boot::new(None, 1_800_000_000);
        boot.signed(&creation([&[1; 48], &[2; 48], &[3; 48]]))
            .unwrap();
        for named in [false, true] {
            if named {
                boot.signed(&data_key("GenerateDataKey", KEY, b"document"))
                    .unwrap();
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
    fn new_sealed_key_must_match_boot_requests_and_document() {
        const BEGAN_S: u64 = 1_800_000_000;
        const NOW_MS: u64 = BEGAN_S * 1000 + 2000;
        let platform = SimulatedNsm::new(
            SimulatedNsm::pcrs("zkvm-tee-cli sealed"),
            Clock::manual(BEGAN_S * 1000 - 3_600_000),
        );
        let measurement = platform.measurement().unwrap().digest();
        let simulated = verifiers(true);
        let mut boot = Boot::new(None, BEGAN_S);
        boot.signed(&creation([&[1; 48], &[2; 48], &[3; 48]]))
            .unwrap();
        boot.signed(&data_key("GenerateDataKey", KEY, b"document"))
            .unwrap();
        // A sealed key's document of that signing key, as the platform's clock stands.
        let issue = || {
            platform
                .attest(&ReportData::kms_sealed_key_document(SIGNER), &[])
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
            .attest(&ReportData::kms_sealed_key_document([0x22; 20]), &[])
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
        platform.advance((BOOT_LIMIT.as_secs() + CLOCK_MARGIN_S) * 1000 - 64_000);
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
    fn boot_validates_sealing_and_restoration_before_reporting_success() {
        const BEGAN_S: u64 = 1_800_000_000;
        const NOW_MS: u64 = BEGAN_S * 1000 + 2000;
        let platform = SimulatedNsm::new(
            SimulatedNsm::pcrs("zkvm-tee-cli kept"),
            Clock::manual(BEGAN_S * 1000),
        );
        let measurement = platform.measurement().unwrap().digest();
        let simulated = verifiers(true);
        let attest = |report_data: &ReportData| platform.attest(report_data, &[]).unwrap();
        let document = attest(&ReportData::kms_sealed_key_document(SIGNER));
        let unsealed = attest(&ReportData::key_document(SIGNER));
        let directory =
            std::env::temp_dir().join(format!("zkvm-tee-sealing-{}-kept", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let file = directory.join("sealed.bin");
        let kept = |boot: &Boot, booted: &Booted, restored: Option<&Evidence>| {
            keep(boot, booted, restored, measurement, &simulated, NOW_MS)
        };
        let answer = |document: &Evidence, sealed: Option<SealedKey>| Booted {
            document: document.clone(),
            sealed,
        };

        // A new sealed key that the boot bears out is written, under the key that was named.
        let mut sealing = Boot::new(None, BEGAN_S);
        sealing.creation = Some((
            SealedKeyCreation::acquire(&file).unwrap(),
            KeyArn::parse(KEY).unwrap().location().clone(),
        ));
        sealing
            .signed(&creation([&[1; 48], &[2; 48], &[3; 48]]))
            .unwrap();
        sealing
            .signed(&data_key("GenerateDataKey", KEY, b"document"))
            .unwrap();
        let sealed = sealed_key(KEY, &document);
        let new = answer(&document, Some(sealed.clone()));
        // One that it does not bear out leaves no file.
        let other = answer(&document, Some(sealed_key(OTHER_KEY, &document)));
        let rejected = format!("{:#}", kept(&sealing, &other, None).unwrap_err());
        assert!(
            rejected.contains(UNKEPT) && rejected.contains("delete-kms-key"),
            "{rejected}"
        );
        assert!(!file.exists());
        // It is written whether or not that can be said: no signature waits for that line.
        sealing.note = unwritten;
        let written = kept(&sealing, &new, None).unwrap();
        assert!(
            matches!(&written, Kept::New { key, published: Published::Synced, .. } if key.as_str() == KEY),
            "{written:?}"
        );
        let stored = postcard::from_bytes::<SealedKey>(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(stored, sealed);
        // A sealed key that is not written is an error, and the file there stays.
        let collision = format!("{:#}", kept(&sealing, &new, None).unwrap_err());
        assert!(
            collision.contains("keep KMS key") && collision.contains("sealed.bin.pending"),
            "{collision}"
        );
        assert!(!collision.contains("delete-kms-key"), "{collision}");
        assert_eq!(
            fs::read(&file).unwrap(),
            postcard::to_allocvec(&sealed).unwrap()
        );

        // An enclave restored the file's key, as far as the host can tell, once the unwrapping
        // of the file's data key was signed for it and it answers with the file's document.
        let mut restoring = Boot::new(Some(&sealed), BEGAN_S);
        let same = answer(&document, None);
        assert!(kept(&restoring, &same, Some(&document)).is_err());
        restoring
            .signed(&data_key("Decrypt", KEY, b"document"))
            .unwrap();
        let restored = kept(&restoring, &same, Some(&document)).unwrap();
        assert!(matches!(restored, Kept::Restored), "{restored:?}");
        assert!(kept(&restoring, &answer(&unsealed, None), Some(&document)).is_err());
        // The file's document is a sealed key's, of the image.
        let plain = sealed_key(KEY, &unsealed);
        let mut of_a_plain_key = Boot::new(Some(&plain), BEGAN_S);
        of_a_plain_key
            .signed(&data_key("Decrypt", KEY, b"document"))
            .unwrap();
        assert!(kept(&of_a_plain_key, &answer(&unsealed, None), Some(&unsealed)).is_err());
        let debug = Measurement::Nitro {
            pcr0: [0; 48],
            pcr1: [0; 48],
            pcr2: [0; 48],
        };
        assert!(
            restoring
                .restored(&document, &document, debug.digest(), &simulated, NOW_MS)
                .is_err()
        );
        let aws = verifiers(false);
        assert!(
            restoring
                .restored(&document, &document, measurement, &aws, NOW_MS)
                .is_err()
        );
        // A new key where one was to be restored, or none where one was to be sealed, is
        // neither.
        assert!(kept(&restoring, &new, Some(&document)).is_err());
        assert!(kept(&sealing, &same, None).is_err());
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn what_was_kept_is_reported_in_the_form_that_scripts_read() {
        let file = Path::new("sealed.bin");
        let reported = |kept: Kept| {
            let mut out = Output::new(true);
            kept.report(file, &mut out).unwrap();
            serde_json::Value::Object(out.into_object().unwrap())
        };
        let new = Kept::New {
            key: KeyArn::parse(KEY).unwrap(),
            bytes: 3,
            published: Published::Synced,
        };
        let expected = serde_json::json!({
            "sealed": {"new": {"file": "sealed.bin", "bytes": 3}, "kms_key": KEY}
        });
        assert_eq!(reported(new), expected);
        let expected = serde_json::json!({"sealed": {"restored": "sealed.bin"}});
        assert_eq!(reported(Kept::Restored), expected);
    }

    #[test]
    fn remote_signer_receives_only_requests_for_the_named_image() {
        let platform = SimulatedNsm::new(SimulatedNsm::pcrs("zkvm-tee-cli passed"), Clock::System);
        let measurement = platform.measurement().unwrap();
        let Measurement::Nitro { pcr0, pcr1, pcr2 } = &measurement else {
            unreachable!()
        };
        let recipient = platform
            .attest(&ReportData::kms_request(), &[0x30; 294])
            .unwrap()
            .document;
        let requests = [
            creation([pcr0, pcr1, pcr2]),
            data_key("GenerateDataKey", KEY, &recipient),
            data_key("Decrypt", KEY, &recipient),
        ];
        let location = Location::new(ACCOUNT, "us-east-1").unwrap();
        // A signer that signs whatever it is passed, as one started for more images would.
        let passed = std::cell::RefCell::new(Vec::new());
        let signer = |request: &KmsRequest| {
            passed.borrow_mut().push(request.operation.clone());
            Ok(Vec::new())
        };
        let named = Images::new(verifiers(true), vec![measurement.digest()]);
        let mut sign = passing(named, location.clone(), signer);
        for request in &requests {
            assert!(sign(request).is_ok(), "{request:?}");
        }
        assert_eq!(
            *passed.borrow(),
            ["CreateKey", "GenerateDataKey", "Decrypt"]
        );
        // The requests of an enclave of another image, and what no enclave asks, stay here.
        let other = Images::new(verifiers(true), vec![MeasurementDigest([0x44; 32])]);
        let mut sign = passing(other, location.clone(), signer);
        for request in &requests {
            assert!(sign(request).is_err(), "{request:?}");
        }
        let named = Images::new(verifiers(true), vec![measurement.digest()]);
        let mut sign = passing(named, location, signer);
        let unasked = request("DescribeKey", &serde_json::json!({"KeyId": KEY}));
        assert!(sign(&unasked).is_err());
        assert_eq!(passed.borrow().len(), 3);
    }

    #[test]
    fn init_passes_a_signer_elsewhere_only_the_requests_of_its_measurement() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let (passed, received) = std::sync::mpsc::channel();
        // A signer that signs whatever it is passed, as one started for more images would.
        std::thread::spawn(move || {
            let location = Location::new(ACCOUNT, "us-east-1").unwrap();
            serve_signer(&listener, &location, |request| {
                passed.send(request.operation.clone()).unwrap();
                Ok(Vec::new())
            })
        });
        let named = Measurement::Nitro {
            pcr0: [1; 48],
            pcr1: [2; 48],
            pcr2: [3; 48],
        };
        let options = KmsOpts {
            kms: Some("us-east-1".into()),
            sealed: None,
            restore_signer: None,
            proxy_port: 8000,
            external_proxy: false,
            signer: Some(address),
        };
        // As `init --kms --signer ADDRESS` makes its signer.
        let (location, mut sign) = options.signing("us-east-1", named.digest()).unwrap();
        assert_eq!(location, Location::new(ACCOUNT, "us-east-1").unwrap());
        assert!(sign(&creation([&[1; 48], &[2; 48], &[3; 48]])).is_ok());
        // The creation of a key of another image stays here.
        let other = sign(&creation([&[4; 48], &[2; 48], &[3; 48]])).unwrap_err();
        assert!(other.contains("which no --measurement names"), "{other}");
        drop(sign);
        assert_eq!(received.try_iter().collect::<Vec<_>>(), ["CreateKey"]);
        // The signer signs for its own region, which `--kms` is to name.
        assert!(options.signing("eu-west-1", named.digest()).is_err());
    }

    #[test]
    fn sts_account_lookup_uses_only_signing_credentials() {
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
    fn kms_deletion_checks_signer_and_creation_time() {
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
    fn aws_timestamps_accept_rfc3339_and_unix_seconds() {
        use serde_json::json;

        for (time, seconds) in [
            (json!("2026-11-28T01:07:11.411000+09:00"), 1_795_795_631),
            (json!("2026-11-27T16:07:11Z"), 1_795_795_631),
            (json!("2026-11-27T11:07:11.5-05:00"), 1_795_795_631),
            (json!(1_795_795_631.411), 1_795_795_631),
            (json!(1_795_795_631), 1_795_795_631),
            (json!("1970-01-01T00:00:00+00:00"), 0),
            (json!("2016-12-31T23:59:60Z"), 1_483_228_800),
            (json!("2024-02-29T23:59:59+00:00"), 1_709_251_199),
            (json!("2100-03-01T00:00:00Z"), 4_107_542_400),
            (json!("2000-02-29T00:00:00Z"), 951_782_400),
            (json!("2026-04-30T00:00:00Z"), 1_777_507_200),
            (json!("2026-12-31T23:59:59.999999Z"), 1_798_761_599),
        ] {
            assert_eq!(unix_seconds(&time), Some(seconds), "{time}");
        }
        for time in [
            json!(null),
            json!("yesterday"),
            json!("1969-12-31T23:59:59Z"),
            json!("2026-11-27T16:07Z"),
            json!("2026-11-27T16:07:11"),
            json!("2026-13-27T16:07:11Z"),
            json!("2026-11-27T25:07:11Z"),
            json!("2026-11-27T16:07:11+99:00"),
            json!("99999999999999999-11-27T16:07:11Z"),
            json!("2026-11-27T16:07:11+9223372036854775807:00"),
            // A day that the month does not have is not the next month's.
            json!("2026-02-29T00:00:00Z"),
            json!("2100-02-29T00:00:00Z"),
            json!("2026-04-31T00:00:00Z"),
            json!("2026-11-00T00:00:00Z"),
            // What stands for a number is digits alone.
            json!("2026-11-27T16:07:11.4x1Z"),
            json!("2026-11-27T16:07:11.Z"),
            json!("2026-+11-27T16:07:11Z"),
            json!("2026-11-27T16:07:+11Z"),
            json!("1795795631.x"),
            json!("+1795795631"),
            json!(-1),
        ] {
            assert_eq!(unix_seconds(&time), None, "{time}");
        }
    }
}
