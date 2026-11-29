//! `zkvm-tee nitro`: a zkvm-tee enclave, from the host. ADDRESS is HOST:PORT, or vsock:CID:PORT for
//! a Nitro enclave from its parent instance; a simulated enclave (`simulate-enclave`) listens on
//! TCP. `attest`, `serve` and `simulate-enclave` require the enclave's zkVM (`--zkvm`); the other
//! commands are the same for both and do not take it.
use crate::{
    Zkvm, now_ms,
    output::{Output, Written, yes},
    sealing::{Began, KmsOpts, SealingCommand},
    verifiers,
};
use anyhow::{Context as _, Result, anyhow, bail, ensure};
use clap::{Args, Subcommand};
use serde::de::DeserializeOwned;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use std::{os::unix::process::CommandExt as _, process::Command};
use zkvm_tee_attest::{NO_EXPIRY, Policy, key_document};
use zkvm_tee_host::{Connection, Stream};
use zkvm_tee_kms::KeyArn;
use zkvm_tee_protocol::{PeerClaim, SealedKey};
use zkvm_tee_risc0::{Execution, Risc0, Tree, journal_digest, ok_claim_digest};
use zkvm_tee_sp1::{Sp1, Statement, claim_digest, public_values_digest};
use zkvm_tee_types::{
    Address, Digest, Evidence, Measurement, MeasurementDigest, PeerTimes, PlatformKind, TeeReceipt,
};

/// A client of a zkvm-tee enclave, which attests RISC Zero executions. The commands other than
/// `attest` take it for an enclave of either zkVM: their messages do not depend on the zkVM.
pub(crate) type Client = zkvm_tee_host::Client<Stream<Connection>, Risc0>;

/// A client of an SP1 enclave, for `attest --zkvm sp1`.
pub(crate) type Sp1Client = zkvm_tee_host::Client<Stream<Connection>, Sp1>;

#[derive(Debug, Subcommand)]
pub enum NitroCommand {
    /// Boot a waiting enclave and save its generation document. With `--kms`, restore the
    /// sealed key, or create one with `--create-sealed-key`.
    Init(Init),
    /// An enclave's identity, from its generation document: its measurement, its key, and
    /// whether the enclave sealed the key with AWS KMS, verified under the AWS Nitro root, and
    /// with `--measurement` admitted. It needs no enclave.
    Identity(Identity),
    /// A running enclave's status.
    Status {
        /// HOST:PORT, or vsock:CID:PORT.
        address: String,
        /// Print one JSON object.
        #[arg(long)]
        json: bool,
    },
    /// Run a program in the enclave and print the receipt of its claim.
    Attest(Attest),
    /// Serve the enclave over HTTP, as its host: its identity, its status, and executions of
    /// the programs this server allows, under the limits it gives them.
    #[cfg(feature = "serve")]
    Serve(crate::serve::Serve),
    /// The measurement digest of an EIF, from the output of `nitro-cli build-enclave` or
    /// `nitro-cli describe-eif`.
    Measurement {
        /// The output of nitro-cli, in JSON.
        eif: PathBuf,
    },
    /// Run a simulated enclave on this machine, as a development enclave: the zkvm-tee runtime on a
    /// simulated NSM, served over TCP. Its documents are Nitro documents under the simulation
    /// root, which prove nothing; verify them with `--simulation`.
    SimulateEnclave(SimulateEnclave),
    /// KMS sealing of enclave keys: the key policy of an image's KMS keys, a signer of its
    /// enclaves' KMS requests, and the deletion of a KMS key.
    #[command(subcommand)]
    Sealing(SealingCommand),
}

impl NitroCommand {
    /// # Errors
    /// The command failed.
    pub fn run(self) -> Result<()> {
        match self {
            Self::Init(init) => init.run(),
            Self::Identity(identity) => identity.run(),
            Self::Status { address, json } => {
                let status = Client::open(&address)?.status()?;
                if json {
                    println!("{}", serde_json::to_string_pretty(&status)?);
                } else {
                    println!("{status:?}");
                }
                Ok(())
            }
            Self::Attest(attest) => attest.run(),
            #[cfg(feature = "serve")]
            Self::Serve(serve) => serve.run(),
            Self::Measurement { eif } => {
                let [pcr0, pcr1, pcr2] = eif_pcrs(&eif)?;
                println!("{}", Measurement::Nitro { pcr0, pcr1, pcr2 }.digest());
                Ok(())
            }
            Self::SimulateEnclave(simulate) => simulate.run(),
            Self::Sealing(sealing) => sealing.run(),
        }
    }
}

/// How `init` and `identity` check a generation document.
#[derive(Debug, Args)]
pub struct Check {
    /// Admit the key: the document must also name this measurement digest. Its age is the
    /// registry's to judge. `init --kms` needs it, and has the enclave's KMS requests signed
    /// only for an enclave of this image.
    #[arg(long, value_parser = measurement_digest)]
    pub measurement: Option<MeasurementDigest>,
    /// The enclave is simulated: verify its document under the simulation root instead of the
    /// AWS Nitro root.
    #[arg(long)]
    pub simulation: bool,
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}

impl Check {
    /// Verify a generation document and print the identity it attests: the enclave's
    /// measurement, its key's address and whether it sealed that key with KMS.
    /// With `--measurement`, also admit the key.
    fn report(&self, document: &Evidence, out: &mut Output) -> Result<()> {
        let verifiers = verifiers(self.simulation);
        let admitted = if let Some(measurement) = self.measurement {
            Some(image_policy(measurement).admit(&verifiers, document, now_ms()?)?)
        } else {
            None
        };
        let (measurement, signer, kms_sealed, issued) = if let Some(signer) = &admitted {
            (
                signer.measurement,
                signer.address,
                signer.kms_sealed,
                signer.issued_at_ms,
            )
        } else {
            let verified = verifiers
                .verify(document)
                .map_err(|error| anyhow!("the generation document: {error}"))?;
            let key = key_document(&verified.report_data)
                .map_err(|error| anyhow!("the generation document: {error}"))?;
            (
                verified.measurement.digest(),
                key.signer,
                key.kms_sealed,
                verified.issued_at_ms,
            )
        };
        let measurement = measurement.to_string();
        out.put("measurement", &measurement, || {
            format!("measurement {measurement}")
        })?;
        let signer = format!("0x{}", hex::encode(signer));
        out.put("signer", &signer, || format!("signer      {signer}"))?;
        out.put("kms_sealed", kms_sealed, || {
            format!("kms_sealed  {}", yes(kms_sealed))
        })?;
        out.put("issued_at_ms", issued, || {
            format!("issued      at {issued} ms")
        })?;
        let Some(signer) = admitted else {
            eprintln!("the key is not admitted; pass --measurement to admit it");
            return Ok(());
        };
        let admitted = json!({
            "simulated": self.simulation,
            "issued_at_ms": signer.issued_at_ms,
        });
        out.put("admitted", admitted, || {
            format!(
                "admitted    {} document issued at {} ms",
                if self.simulation {
                    "a simulated"
                } else {
                    "a Nitro"
                },
                signer.issued_at_ms
            )
        })
    }
}

#[derive(Debug, Args)]
pub struct Init {
    /// HOST:PORT, or vsock:CID:PORT for a Nitro enclave from its parent instance.
    pub address: String,
    /// Write the enclave's generation document to FILE: its identity, for `identity` and
    /// `ethereum register`. Keep it: the enclave does not serve it again.
    #[arg(long, value_name = "FILE")]
    pub document: PathBuf,
    #[command(flatten)]
    pub check: Check,
    #[command(flatten)]
    pub sealing: KmsOpts,
    /// Create a signing key and its KMS key. The destination given by `--sealed` must be unused.
    #[arg(long, requires = "sealed", conflicts_with = "simulation")]
    pub create_sealed_key: bool,
}

impl Init {
    fn run(&self) -> Result<()> {
        // With `--kms`, the image whose enclaves have their KMS requests signed: the enclave
        // at the address is not known before it has booted.
        let sealing = if self.sealing.kms.is_some() {
            Some(self.check.measurement.context(
                "--kms needs --measurement: the enclave's KMS requests are signed only for \
                 an enclave of that image",
            )?)
        } else {
            None
        };
        self.sealing.check_document(&self.document)?;
        // With `--json` the files' names are part of the output: found unfit before the
        // enclave boots, not after.
        let named = [Some(&self.document), self.sealing.sealed.as_ref()];
        for file in named.into_iter().flatten() {
            ensure!(
                !self.check.json || file.to_str().is_some(),
                "{} is not UTF-8, which --json prints",
                file.display()
            );
        }
        let began = Began::now()?;
        let mut client = Client::open(&self.address)?;
        let mut out = Output::new(self.check.json);
        let file = &self.document;
        let address = &self.address;
        let document = match sealing {
            Some(measurement) => self.sealing.init(
                address,
                &mut client,
                self.create_sealed_key,
                measurement,
                began,
                &mut out,
            )?,
            None => client.init()?,
        };
        crate::files::write_replacing(file, &document.document)?
            .warn("the generation document", file);
        let bytes = document.document.len();
        out.put("document", Written { file, bytes }, || {
            format!("document    {bytes} bytes, written to {}", file.display())
        })?;
        self.check.report(&document, &mut out)?;
        out.finish()
    }
}

#[derive(Debug, Args)]
pub struct Identity {
    /// The enclave's generation document, as `init --document` writes it.
    #[arg(required_unless_present = "sealed", conflicts_with = "sealed")]
    pub document: Option<PathBuf>,
    /// The sealed key that `init --create-sealed-key` writes, which holds the key's generation
    /// document and names a KMS key as the one that the enclave created for it.
    #[arg(long, value_name = "FILE")]
    pub sealed: Option<PathBuf>,
    #[command(flatten)]
    pub check: Check,
}

impl Identity {
    fn run(&self) -> Result<()> {
        let mut out = Output::new(self.check.json);
        let document = match (&self.document, &self.sealed) {
            (Some(file), _) => Evidence {
                kind: PlatformKind::Nitro,
                document: read(file)?,
            },
            (None, Some(file)) => {
                let sealed = read_sealed(file)?;
                // The file's word, which no document attests: `sealing delete-kms-key` checks
                // it against what KMS holds.
                let key = KeyArn::parse(&sealed.key_arn)
                    .with_context(|| format!("{}: the sealed key's KMS key", file.display()))?;
                out.put("kms_key", key.as_str(), || {
                    format!("KMS key     {key}, as the file names it")
                })?;
                sealed.document
            }
            (None, None) => bail!("give a generation document or --sealed"),
        };
        self.check.report(&document, &mut out)?;
        out.finish()
    }
}

#[derive(Debug, Args)]
pub struct Attest {
    /// HOST:PORT, or vsock:CID:PORT.
    pub address: String,
    /// The program: an ELF of the enclave's zkVM.
    pub program: PathBuf,
    /// The enclave's zkVM.
    #[arg(long, value_enum)]
    pub zkvm: Zkvm,
    /// The program's standard input. An SP1 program takes one buffer per `sp1_zkvm::io::read`:
    /// repeat `--stdin` for each, in order.
    #[arg(long, value_name = "FILE")]
    pub stdin: Vec<PathBuf>,
    /// An argument of the program (RISC Zero).
    #[arg(long = "arg", value_name = "VALUE")]
    pub args: Vec<String>,
    /// An environment variable of the program (RISC Zero).
    #[arg(long = "env", value_name = "NAME=VALUE", value_parser = environment)]
    pub env: Vec<(String, String)>,
    /// The data limit (`RLIMIT_DATA`) of the worker that executes the program, in bytes: an
    /// execution that needs more fails without a receipt. Without it, the execution may use
    /// the RAM the enclave has free. Set it for a program you do not vouch for.
    #[arg(long, value_name = "BYTES")]
    pub max_data_bytes: Option<u64>,
    /// A peer's claim, as `--peer-claim` writes it, which the program asks for with
    /// `env::verify` (RISC Zero) or `verify_sp1_proof` (SP1), in order.
    #[arg(long, value_name = "FILE")]
    pub peer: Vec<PathBuf>,
    /// Write the claim document, which attests the claim without a key.
    #[arg(long, value_name = "FILE")]
    pub claim_document: Option<PathBuf>,
    /// Write the claim as a parent in another enclave takes it with `--peer`: the claim
    /// document, the claim digest and the peer time.
    #[arg(long, value_name = "FILE")]
    pub peer_claim: Option<PathBuf>,
    /// The key that must sign the receipt, as `identity` names it; the receipt names its signer
    /// either way.
    #[arg(long, value_name = "ADDRESS", value_parser = address)]
    pub signer: Option<Address>,
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}

impl Attest {
    fn run(self) -> Result<()> {
        let job = self.job()?;
        match self.zkvm {
            Zkvm::Risc0 => self.risc0(job),
            Zkvm::Sp1 => self.sp1(job),
        }
    }

    /// The execution that the options give, with its files read.
    fn job(&self) -> Result<Job> {
        let peers = self
            .peer
            .iter()
            .map(|file| Ok((file.display().to_string(), read(file)?)))
            .collect::<Result<_>>()?;
        Ok(Job {
            label: self.program.display().to_string(),
            elf: read(&self.program)?.into(),
            stdin: self
                .stdin
                .iter()
                .map(|file| read(file))
                .collect::<Result<_>>()?,
            args: self.args.clone(),
            env: self.env.clone(),
            max_data_bytes: self.max_data_bytes,
            max_cycles: None,
            peers,
            claim_document: self.claim_document.is_some() || self.peer_claim.is_some(),
        })
    }

    fn risc0(self, job: Job) -> Result<()> {
        let request = job.risc0()?;
        let attested = Client::open(&self.address)?.attest(request)?;
        let checked = check_risc0(&attested, self.signer)?;
        let mut out = Output::new(self.json);
        self.write(
            attested.claim_document.as_ref(),
            || attested.peer_claim(),
            &mut out,
        )?;
        print_risc0(&attested, &checked, &mut out)?;
        unadmitted();
        out.finish()
    }

    fn sp1(self, job: Job) -> Result<()> {
        let request = job.sp1()?;
        let attested = Sp1Client::open(&self.address)?.attest(request)?;
        let checked = check_sp1(&attested, self.signer)?;
        let mut out = Output::new(self.json);
        self.write(
            attested.claim_document.as_ref(),
            || attested.peer_claim(),
            &mut out,
        )?;
        print_sp1(&attested, &checked, &mut out)?;
        unadmitted();
        out.finish()
    }

    /// Write the files that `--peer-claim` and `--claim-document` ask for, of an answer whose
    /// receipt is checked: one that fails the check must leave an earlier answer's files as
    /// they are. A peer claim is written in the form that a parent of the same zkVM reads with
    /// `--peer`.
    fn write<C: serde::Serialize>(
        &self,
        claim_document: Option<&Evidence>,
        peer_claim: impl FnOnce() -> Option<C>,
        out: &mut Output,
    ) -> Result<()> {
        if let Some(file) = &self.peer_claim {
            let claim = postcard::to_allocvec(
                &peer_claim().context("the enclave returned no claim document")?,
            )?;
            fs::write(file, &claim)?;
            let written = Written {
                file,
                bytes: claim.len(),
            };
            out.put("peer_claim", written, || {
                format!("peer claim, for a parent, written to {}", file.display())
            })?;
        }
        if let Some(file) = &self.claim_document {
            let document = claim_document.context("the enclave returned no claim document")?;
            fs::write(file, &document.document)?;
            let bytes = document.document.len();
            out.put("claim_document", Written { file, bytes }, || {
                format!(
                    "claim document, {bytes} bytes, written to {}",
                    file.display()
                )
            })?;
        }
        Ok(())
    }
}

/// An execution to attest: `attest` reads it from files, `serve` from a request.
#[derive(Debug)]
pub(crate) struct Job {
    pub label: String,
    pub elf: Arc<[u8]>,
    /// RISC Zero: at most one standard input; SP1: one buffer per `sp1_zkvm::io::read`.
    pub stdin: Vec<Vec<u8>>,
    /// RISC Zero's arguments and environment.
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub max_data_bytes: Option<u64>,
    /// RISC Zero user cycles or SP1 instructions, including unconstrained execution.
    pub max_cycles: Option<u64>,
    /// Each peer's label and its claim, as `--peer-claim` writes it.
    pub peers: Vec<(String, Vec<u8>)>,
    /// Answer with the claim document, which a peer claim includes.
    pub claim_document: bool,
}

impl Job {
    /// The request of a RISC Zero program.
    /// # Errors
    /// More than one standard input, or a peer claim that is not RISC Zero's.
    pub(crate) fn risc0(self) -> Result<zkvm_tee_risc0::AttestRequest> {
        ensure!(
            self.stdin.len() <= 1,
            "a RISC Zero program has one standard input"
        );
        let stdin = self.stdin.into_iter().next().unwrap_or_default();
        let mut execution = Execution::new(self.label, self.elf, stdin);
        execution.args = self.args;
        execution.env = self.env;
        execution.max_data_bytes = self.max_data_bytes;
        execution.max_user_cycles = self.max_cycles;
        for (label, claim) in self.peers {
            let claim = decode_peer_claim(&claim).with_context(|| label.clone())?;
            execution = execution.child(Tree::Peer { label, claim });
        }
        let mut request = execution.flatten().request;
        request.claim_document = self.claim_document;
        Ok(request)
    }

    /// The request of an SP1 program.
    /// # Errors
    /// Arguments or environment, which only RISC Zero takes, or a peer claim that is not SP1's.
    pub(crate) fn sp1(self) -> Result<zkvm_tee_sp1::AttestRequest> {
        ensure!(
            self.args.is_empty() && self.env.is_empty(),
            "args and env are RISC Zero's: an SP1 program reads only its stdin"
        );
        let mut execution = zkvm_tee_sp1::Execution::new(self.label, self.elf, self.stdin);
        execution.max_data_bytes = self.max_data_bytes;
        execution.max_cycles = self.max_cycles;
        for (label, claim) in self.peers {
            let (claim, statement): (PeerClaim, Statement) =
                decode_peer_claim(&claim).with_context(|| label.clone())?;
            execution = execution.child(zkvm_tee_sp1::Tree::Peer {
                label,
                claim,
                statement,
            });
        }
        let mut request = execution.flatten().request;
        request.claim_document = self.claim_document;
        Ok(request)
    }
}

pub(crate) fn read(file: &Path) -> Result<Vec<u8>> {
    fs::read(file).with_context(|| format!("read {}", file.display()))
}

pub(crate) fn read_sealed(file: &Path) -> Result<SealedKey> {
    postcard::from_bytes(&read(file)?)
        .with_context(|| format!("{} is not a sealed key", file.display()))
}

/// The host admits either kind of key for its image. Expiry is the registry's to enforce.
pub(crate) fn image_policy(measurement: MeasurementDigest) -> Policy {
    Policy {
        measurements: [measurement].into(),
        max_age_ms: NO_EXPIRY,
        accept_kms_sealed_keys: true,
    }
}

/// A peer claim from the bytes that `--peer-claim` writes: RISC Zero's is the claim, SP1's the
/// claim and its statement.
fn decode_peer_claim<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let not = "not a peer claim of this zkVM";
    let (claim, rest) = postcard::take_from_bytes(bytes).context(not)?;
    ensure!(rest.is_empty(), not);
    Ok(claim)
}

/// Check a RISC Zero answer's receipt, with `expected` its signer, and print its statement,
/// receipt and node reports.
#[cfg(feature = "serve")]
pub(crate) fn report_risc0(
    attested: &zkvm_tee_risc0::Attested,
    expected: Option<Address>,
    out: &mut Output,
) -> Result<()> {
    print_risc0(attested, &check_risc0(attested, expected)?, out)
}

/// Check that a RISC Zero answer's receipt is of the claim that its statement gives, and with
/// `expected` signed by that key.
fn check_risc0(attested: &zkvm_tee_risc0::Attested, expected: Option<Address>) -> Result<Checked> {
    let claim = ok_claim_digest(attested.image_id, journal_digest(&attested.journal));
    check(&attested.receipt, claim, expected)
}

/// Print a RISC Zero answer whose receipt is checked: its statement, receipt and node reports.
fn print_risc0(
    attested: &zkvm_tee_risc0::Attested,
    checked: &Checked,
    out: &mut Output,
) -> Result<()> {
    let image = attested.image_id.to_string();
    out.put("image_id", &image, || format!("image   {image}"))?;
    let journal = hex::encode(&attested.journal);
    out.put("journal", &journal, || format!("journal {journal}"))?;
    print_receipt(&attested.receipt, checked, out)?;
    let nodes: Vec<_> = attested
        .nodes
        .iter()
        .map(|node| {
            json!({
                "image_id": node.image_id.to_string(),
                "user_cycles": node.user_cycles,
                "total_cycles": node.total_cycles,
                "segments": node.segments,
                "elapsed_us": node.elapsed_us,
            })
        })
        .collect();
    out.put("nodes", nodes, || {
        let lines: Vec<_> = attested
            .nodes
            .iter()
            .map(|node| {
                format!(
                    "node    image {} user {} / total {} cycles, {} segment(s), {} us",
                    node.image_id,
                    node.user_cycles,
                    node.total_cycles,
                    node.segments,
                    node.elapsed_us
                )
            })
            .collect();
        lines.join("\n")
    })?;
    Ok(())
}

/// Check an SP1 answer's receipt, with `expected` its signer, and print its statement, receipt
/// and node reports.
#[cfg(feature = "serve")]
pub(crate) fn report_sp1(
    attested: &zkvm_tee_sp1::Attested,
    expected: Option<Address>,
    out: &mut Output,
) -> Result<()> {
    print_sp1(attested, &check_sp1(attested, expected)?, out)
}

/// Check that an SP1 answer's receipt is of the claim that its statement gives, and with
/// `expected` signed by that key.
fn check_sp1(attested: &zkvm_tee_sp1::Attested, expected: Option<Address>) -> Result<Checked> {
    let values = public_values_digest(&attested.public_values);
    let claim = claim_digest(attested.program_vkey, values);
    check(&attested.receipt, claim, expected)
}

/// Print an SP1 answer whose receipt is checked: its statement, receipt and node reports.
fn print_sp1(attested: &zkvm_tee_sp1::Attested, checked: &Checked, out: &mut Output) -> Result<()> {
    let vkey = attested.program_vkey.to_string();
    out.put("program_vkey", &vkey, || format!("vkey    {vkey}"))?;
    let public_values = hex::encode(&attested.public_values);
    out.put("public_values", &public_values, || {
        format!("values  {public_values}")
    })?;
    print_receipt(&attested.receipt, checked, out)?;
    let nodes: Vec<_> = attested
        .nodes
        .iter()
        .map(|node| {
            json!({
                "program_vkey": node.program_vkey.to_string(),
                "vkey_cached": node.vkey_cached,
                "cycles": node.cycles,
                "verified": node.verified,
                "elapsed_us": node.elapsed_us,
            })
        })
        .collect();
    out.put("nodes", nodes, || {
        let lines: Vec<_> = attested
            .nodes
            .iter()
            .map(|node| {
                format!(
                    "node    vkey {}{} {} cycles, {} proof(s) verified, {} us",
                    node.program_vkey,
                    if node.vkey_cached { " (cached)" } else { "" },
                    node.cycles,
                    node.verified,
                    node.elapsed_us
                )
            })
            .collect();
        lines.join("\n")
    })?;
    Ok(())
}

/// A receipt that is of its answer's claim: that claim, and the key that signed it.
struct Checked {
    claim: Digest,
    signer: Address,
}

/// Check that the receipt is of `claim`, and with `expected` signed by that key. Nothing of an
/// answer is printed or written before this.
fn check(receipt: &TeeReceipt, claim: Digest, expected: Option<Address>) -> Result<Checked> {
    ensure!(receipt.claim_digest == claim, "receipt for another claim");
    let signer = receipt.signer()?;
    if let Some(expected) = expected {
        ensure!(
            signer == expected,
            "receipt signed by 0x{}, not by --signer 0x{}",
            hex::encode(signer),
            hex::encode(expected)
        );
    }
    Ok(Checked { claim, signer })
}

/// Print a checked receipt: its claim, peer time, seal and signer.
fn print_receipt(receipt: &TeeReceipt, checked: &Checked, out: &mut Output) -> Result<()> {
    let claim = checked.claim.to_string();
    out.put("claim", &claim, || format!("claim   {claim}"))?;
    let peers = receipt.peers;
    if peers != PeerTimes::NONE {
        let times = json!({
            "oldest_evidence_ms": peers.oldest_evidence_ms,
        });
        out.put("peers", times, || {
            format!(
                "peers   oldest claim document {} ms",
                peers.oldest_evidence_ms
            )
        })?;
    }
    let seal = format!("0x{}", hex::encode(receipt.seal(&[])));
    out.put("seal", &seal, || format!("seal    {seal}"))?;
    let signer = format!("0x{}", hex::encode(checked.signer));
    out.put("signer", &signer, || format!("signer  {signer}"))
}

fn unadmitted() {
    eprintln!(
        "the signer is not admitted here: check its generation document with `identity \
         --measurement`, or onchain"
    );
}

pub(crate) fn address(address: &str) -> Result<Address> {
    let mut bytes = [0; 20];
    let hex = address
        .strip_prefix("0x")
        .or_else(|| address.strip_prefix("0X"))
        .unwrap_or(address);
    hex::decode_to_slice(hex, &mut bytes)?;
    Ok(bytes)
}

#[derive(Debug, Args)]
pub struct SimulateEnclave {
    /// The address to listen on: the ADDRESS of the other commands.
    #[arg(long, default_value = "127.0.0.1:5005")]
    pub listen: String,
    /// The enclave's zkVM, which chooses the default `--enclave-binary`.
    #[arg(long, value_enum)]
    pub zkvm: Zkvm,
    /// Run each execution in a new, confined process of this worker binary
    /// (`zkvm-tee-risc0-worker`, or SP1's `zkvm-tee-sp1-worker`), instead of in the enclave's own
    /// process.
    #[arg(long, value_name = "PATH")]
    pub worker: Option<PathBuf>,
    /// Boot at once, instead of waiting for `init`, and write the generation document to
    /// `--document`, which `init` would write.
    #[arg(long, requires = "document")]
    pub boot: bool,
    /// With `--boot`, where to write the generation document.
    #[arg(long, value_name = "FILE", requires = "boot")]
    pub document: Option<PathBuf>,
    /// The development enclave built by `make simulation`. By default, in the zkvm-tee checkout of
    /// the working directory: `target/risc0-simulation/release/zkvm-tee-risc0-nitro-enclave`, or
    /// for SP1 `target/sp1-simulation/release/zkvm-tee-sp1-nitro-enclave`.
    #[arg(long, value_name = "PATH")]
    pub enclave_binary: Option<PathBuf>,
}

impl SimulateEnclave {
    /// The development enclave to run.
    #[must_use]
    pub fn binary(&self) -> PathBuf {
        self.enclave_binary.clone().unwrap_or_else(|| {
            PathBuf::from(match self.zkvm {
                Zkvm::Risc0 => "target/risc0-simulation/release/zkvm-tee-risc0-nitro-enclave",
                Zkvm::Sp1 => "target/sp1-simulation/release/zkvm-tee-sp1-nitro-enclave",
            })
        })
    }

    fn run(&self) -> Result<()> {
        let binary = self.binary();
        ensure!(
            binary.is_file(),
            "{} not found: build it with `make simulation` in the zkvm-tee checkout",
            binary.display()
        );
        let mut command = Command::new(&binary);
        command.args(["--listen", &self.listen]);
        if let Some(worker) = &self.worker {
            command.arg("--worker").arg(worker);
        }
        if let (true, Some(document)) = (self.boot, &self.document) {
            command.arg("--boot").arg("--document").arg(document);
        }
        // Become the enclave, so that a signal to this process reaches it, and keep the keys of
        // this process's environment from it.
        Err(command.env_clear().exec()).with_context(|| format!("run {}", binary.display()))
    }
}

/// PCR0 to PCR2 of an EIF, from nitro-cli's `Measurements`.
/// # Errors
/// The file is not nitro-cli's output, or a PCR is not 48 bytes.
pub fn eif_pcrs(path: &std::path::Path) -> Result<[[u8; 48]; 3]> {
    let json: serde_json::Value = serde_json::from_slice(
        &fs::read(path).with_context(|| format!("read {}", path.display()))?,
    )?;
    let pcr = |name: &str| -> Result<[u8; 48]> {
        let hex = json["Measurements"][name]
            .as_str()
            .with_context(|| format!("{}: no Measurements.{name}", path.display()))?;
        hex::decode(hex)?
            .try_into()
            .ok()
            .with_context(|| format!("{name} is not 48 bytes"))
    };
    Ok([pcr("PCR0")?, pcr("PCR1")?, pcr("PCR2")?])
}

pub(crate) fn measurement_digest(digest: &str) -> Result<MeasurementDigest> {
    let mut bytes = [0; 32];
    let hex = digest
        .strip_prefix("0x")
        .or_else(|| digest.strip_prefix("0X"))
        .unwrap_or(digest);
    hex::decode_to_slice(hex, &mut bytes)?;
    Ok(MeasurementDigest::from(bytes))
}

fn environment(variable: &str) -> Result<(String, String)> {
    let (name, value) = variable.split_once('=').context("NAME=VALUE")?;
    Ok((name.into(), value.into()))
}
