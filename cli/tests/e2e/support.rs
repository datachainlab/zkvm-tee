//! What both platforms share: the zkVMs' Guests and inputs, the processes and enclaves a test
//! starts, the commands it runs in its directory, and the flows that both run.
use alloy::primitives::keccak256;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    ffi::OsStr,
    fs,
    io::{self, Read, Write as _},
    net::TcpStream,
    os::unix::process::CommandExt as _,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::OnceLock,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use zkvm_tee_attest::Platform as _;
use zkvm_tee_cli::sealing::{NAMED_KEY as CREATED, SIGNED_CREATION as CREATION};
use zkvm_tee_nitro::{
    document,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{PeerClaim, SealedKey};
use zkvm_tee_types::ReportData;

/// The private key of Anvil's first account.
const KEY: &str = "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
/// The server's bearer token.
const TOKEN: &str = "e2e-token";
/// How long a process or an enclave may take to start, and a command to end.
pub const STARTUP: Duration = Duration::from_secs(120);
const COMMAND: Duration = Duration::from_secs(600);
/// The clock of an enclave in QEMU is its simulated NSM's, the system clock, which a machine's
/// NTP client may step back by a second or two, and enclaves and hosts refuse a document issued
/// after their current time, as they must. So a document is admitted, and a peer claim composed
/// on, once it is older than such a step.
const CLOCK_STEP: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug)]
pub enum Zkvm {
    Risc0,
    Sp1,
}

impl Zkvm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Risc0 => "risc0",
            Self::Sp1 => "sp1",
        }
    }

    /// A test Guest's ELF, from `make test-guests`.
    pub fn guest(self, name: &str) -> PathBuf {
        let (variable, directory, prefix) = match self {
            Self::Risc0 => (
                "ZKVM_TEE_RISC0_TEST_GUESTS",
                "target/risc0-test-guests",
                "zkvm-tee-risc0-test",
            ),
            Self::Sp1 => (
                "ZKVM_TEE_SP1_TEST_GUESTS",
                "target/sp1-test-guests",
                "zkvm-tee-sp1-test",
            ),
        };
        let elf = located(variable, directory).join(format!("{prefix}-{name}.elf"));
        assert!(
            elf.is_file(),
            "{} not found: run make test-guests, or set {variable}",
            elf.display()
        );
        elf
    }

    /// The leaf's standard input: RISC Zero's leaf reads a secret and a message, SP1's a
    /// message.
    pub fn leaf_stdin(self, message: &[u8]) -> Vec<Vec<u8>> {
        match self {
            Self::Risc0 => vec![[&[7; 32][..], message].concat()],
            Self::Sp1 => vec![message.to_vec()],
        }
    }

    /// The leaf's public output for `message`, with the secret that [`Self::leaf_stdin`]
    /// gives RISC Zero's: its journal is `keccak256(keccak256(secret) || message)`, and SP1's
    /// public values are `message || fnv1a64(message)`.
    fn leaf_output(self, message: &[u8]) -> Vec<u8> {
        match self {
            Self::Risc0 => {
                let secret = keccak256([7_u8; 32]);
                keccak256([secret.as_slice(), message].concat()).to_vec()
            }
            Self::Sp1 => {
                let mut hash = 0xcbf2_9ce4_8422_2325_u64;
                for byte in message {
                    hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
                }
                [message, &hash.to_le_bytes()].concat()
            }
        }
    }

    /// The program and the public output that an attested execution's answer names.
    fn statement_of(self, attested: &Value) -> (Vec<u8>, Vec<u8>) {
        let (program, output) = match self {
            Self::Risc0 => ("image_id", "journal"),
            Self::Sp1 => ("program_vkey", "public_values"),
        };
        (hex_field(attested, program), hex_field(attested, output))
    }

    /// The compose Guest's input, which asks for one statement: the leaf's, or with `other`,
    /// the leaf's program with other output.
    fn compose_stdin(self, leaf: &Value, other: bool) -> Vec<Vec<u8>> {
        let (_, mut output) = self.statement_of(leaf);
        if other {
            *output.last_mut().unwrap() ^= 1;
        }
        match self {
            // mode8 || count16 || image32 || len32 || journal, big-endian.
            Self::Risc0 => {
                let mut stdin = vec![0, 0, 1];
                stdin.extend(hex_field(leaf, "image_id"));
                stdin.extend(u32::try_from(output.len()).unwrap().to_be_bytes());
                stdin.extend(output);
                vec![stdin]
            }
            // Two buffers in bincode: Vec<[u32; 8]> and Vec<Vec<u8>>.
            Self::Sp1 => {
                let vkey =
                    zkvm_tee_sp1::ProgramVKey(hex_field(leaf, "program_vkey").try_into().unwrap());
                let mut words = 1_u64.to_le_bytes().to_vec();
                for word in vkey.words().unwrap() {
                    words.extend(word.to_le_bytes());
                }
                let mut values = 1_u64.to_le_bytes().to_vec();
                values.extend(u64::try_from(output.len()).unwrap().to_le_bytes());
                values.extend(output);
                vec![words, values]
            }
        }
    }

    /// The probe Guest's input that needs more data than `probe_limit` gives its worker: RISC
    /// Zero's memory mode on 8192 pages, SP1's scatter mode on 64 regions of 2 MiB.
    fn probe_stdin(self) -> Vec<Vec<u8>> {
        match self {
            Self::Risc0 => vec![[&[3][..], &8192_u32.to_be_bytes()].concat()],
            Self::Sp1 => vec![[&[1][..], &64_u64.to_be_bytes()].concat()],
        }
    }

    fn probe_limit(self) -> u64 {
        match self {
            Self::Risc0 => 16 << 20,
            Self::Sp1 => 256 << 20,
        }
    }

    /// Why an enclave refuses a composition whose statement no peer claim shows.
    fn unbacked(self) -> &'static str {
        match self {
            Self::Risc0 => "no receipt found to resolve assumption",
            Self::Sp1 => "is not the children's chain",
        }
    }

    /// Why the zkvm-tee verifier refuses the enclave's seal without a proof: RISC Zero's mock ZK
    /// verifier reverts with no reason.
    fn unproven(self) -> &'static str {
        match self {
            Self::Risc0 => "reverted",
            Self::Sp1 => "VerificationFailed",
        }
    }

    /// The statement of an attested execution, as `ethereum verify` takes it.
    fn statement(self, attested: &Value) -> Vec<String> {
        let (program, output) = match self {
            Self::Risc0 => (["--image-id", "image_id"], ["--journal", "journal"]),
            Self::Sp1 => (
                ["--program-vkey", "program_vkey"],
                ["--public-values", "public_values"],
            ),
        };
        [program, output]
            .into_iter()
            .flat_map(|[flag, field]| [flag.to_owned(), string(&attested[field])])
            .collect()
    }

    /// The mock verifier's proof of an attested execution: `0x00000000 || claim` for RISC Zero,
    /// `0x00000000 || programVKey || sha256(publicValues)` for SP1.
    fn mock_proof(self, attested: &Value) -> String {
        match self {
            Self::Risc0 => format!("00000000{}", string(&attested["claim"])),
            Self::Sp1 => {
                let values = hex_field(attested, "public_values");
                format!(
                    "00000000{}{}",
                    hex::encode(hex_field(attested, "program_vkey")),
                    hex::encode(zkvm_tee_sp1::public_values_digest(&values).as_bytes())
                )
            }
        }
    }
}

/// Where the enclaves run.
#[derive(Clone, Debug)]
pub enum Platform {
    /// Enclaves in QEMU, of the EIFs, with a simulated NSM: their documents verify under the
    /// simulation root.
    Qemu,
    /// Nitro enclaves, whose documents verify under the AWS Nitro root. Sealing uses this region.
    Nitro { region: String },
}

impl Platform {
    fn name(&self) -> &'static str {
        match self {
            Self::Qemu => "qemu",
            Self::Nitro { .. } => "nitro",
        }
    }
}

/// A running enclave: one in QEMU, killed with what runs it when this is dropped, or a Nitro
/// enclave, terminated by its ID.
pub struct Enclave {
    pub address: String,
    running: Running,
}

enum Running {
    /// Held to be killed when the enclave is dropped.
    Qemu {
        _process: Process,
    },
    Nitro(String),
}

impl Enclave {
    pub fn qemu(process: Process) -> Self {
        Self {
            address: process.address.clone(),
            running: Running::Qemu { _process: process },
        }
    }

    pub fn nitro(id: String, address: String) -> Self {
        Self {
            address,
            running: Running::Nitro(id),
        }
    }
}

impl Drop for Enclave {
    fn drop(&mut self) {
        if let Running::Nitro(id) = &self.running {
            let output = nitro_cli(&["terminate-enclave", "--enclave-id", id]);
            if !output.status.success() {
                eprintln!(
                    "cannot terminate the enclave {id}: terminate it by its ID: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }
}

/// `nitro-cli ARGS`, within `COMMAND`.
pub fn nitro_cli<S: AsRef<OsStr>>(args: &[S]) -> Output {
    let mut command = Command::new("nitro-cli");
    command.args(args);
    within(command, COMMAND, None)
}

/// One test's directory, where its commands run, on its platform.
pub struct Run {
    pub zkvm: Zkvm,
    pub platform: Platform,
    pub dir: PathBuf,
}

const KEYS_LEFT: &str = "kms-keys-left.txt";

/// A creation and the subsequent key name must appear in the same command log.
#[derive(Debug, Default, PartialEq, Eq)]
struct KmsKeys {
    created: Vec<(String, String)>,
    unnamed: Vec<String>,
    /// Named keys with no preceding signed creation for the signer.
    unrecorded: Vec<(String, String)>,
}

impl KmsKeys {
    /// An interrupted command can leave an incomplete final line.
    fn of<'a>(logs: impl IntoIterator<Item = &'a str>) -> Self {
        let mut keys = Self::default();
        for log in logs {
            let mut unnamed = Vec::new();
            let whole = log.rsplit_once('\n').map_or("", |(lines, _)| lines);
            for line in whole.lines() {
                if let Some(signer) = line.strip_prefix(CREATION) {
                    unnamed.push(signer.trim().to_owned());
                } else if let Some(named) = line.strip_prefix(CREATED)
                    && let Some((signer, key)) = named.trim().split_once(": ")
                {
                    let named = (key.to_owned(), signer.to_owned());
                    match unnamed.iter().position(|unnamed| unnamed == signer) {
                        Some(creation) => {
                            unnamed.remove(creation);
                            keys.created.push(named);
                        }
                        None => keys.unrecorded.push(named),
                    }
                }
            }
            keys.unnamed.append(&mut unnamed);
        }
        keys
    }
}

/// A named run directory must also be new, so an interrupted run retains its logs.
fn run_directory() -> &'static Path {
    static RUN: OnceLock<PathBuf> = OnceLock::new();
    RUN.get_or_init(|| {
        let dir = std::env::var_os("ZKVM_TEE_E2E_RUN_DIR").map_or_else(
            || {
                let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("e2e");
                fs::create_dir_all(&base).unwrap();
                let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                base.join(format!("run-{}-{}", now.as_nanos(), std::process::id()))
            },
            PathBuf::from,
        );
        assert!(dir.is_absolute(), "test run directory must be absolute");
        fs::create_dir(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
        dir
    })
}

/// Read every log before deleting any keys. A surviving child still holds its log's shared lock.
fn logs(dir: &Path) -> io::Result<Vec<String>> {
    let mut logs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "log") {
            let mut log = fs::OpenOptions::new().read(true).write(true).open(&path)?;
            log.try_lock().map_err(|error| {
                io::Error::other(format!(
                    "cannot lock {} for cleanup: {error}",
                    path.display()
                ))
            })?;
            let mut bytes = Vec::new();
            log.read_to_end(&mut bytes)?;
            logs.push(String::from_utf8_lossy(&bytes).into_owned());
        }
    }
    Ok(logs)
}

fn sealed(dir: &Path) -> io::Result<Option<SealedKey>> {
    match fs::read(dir.join("sealed.bin")) {
        Ok(sealed) => postcard::from_bytes(&sealed).map(Some).map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidData, format!("sealed.bin: {error}"))
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

type Delete<'a> = &'a mut dyn FnMut(&str, &str) -> Result<(), String>;

/// Schedule deletion only for keys this test recorded as created. List its outstanding keys
/// beside the original logs.
fn settle(dir: &Path, mut delete: Option<Delete<'_>>) -> io::Result<()> {
    let logs = logs(dir)?;
    let sealed = sealed(dir)?;
    let keys = KmsKeys::of(logs.iter().map(String::as_str));
    let (mut left, mut wrong) = (Vec::new(), Vec::new());
    for (key, signer) in &keys.created {
        match delete.as_mut().map(|delete| delete(key, signer)) {
            Some(Ok(())) => {}
            Some(Err(error)) => {
                left.push(format!("{key} of {signer}"));
                wrong.push(format!("the KMS key {key} of {signer} is left: {error}"));
            }
            None => left.push(format!("{key} of {signer}")),
        }
    }
    for signer in &keys.unnamed {
        left.push(format!("a key of {signer}, if KMS created it"));
        wrong.push(format!(
            "the creation of a KMS key of {signer} was signed, and no request named the key"
        ));
    }
    for (key, signer) in &keys.unrecorded {
        left.push(format!(
            "{key} of {signer}, named with no record of its creation"
        ));
        wrong.push(format!(
            "a line names the KMS key {key} of {signer}, and none says that its creation was \
             signed"
        ));
    }
    if let Some(sealed) = sealed
        && keys.created.iter().all(|(key, _)| *key != sealed.key_arn)
    {
        left.push(format!("{}, which sealed.bin names", sealed.key_arn));
        wrong.push(format!(
            "sealed.bin names the KMS key {}, which no command named as created",
            sealed.key_arn
        ));
    }
    let pending = dir.join("kms-keys-left.tmp");
    let mut file = fs::File::create_new(&pending)?;
    for line in left {
        writeln!(file, "{line}")?;
    }
    file.sync_all()?;
    fs::rename(pending, dir.join(KEYS_LEFT))?;
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(io::Error::other(wrong.join("; ")))
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        if !self.nitro() {
            return;
        }
        let mut delete = |key: &str, signer: &str| {
            let output = self.cli(&[
                "nitro",
                "sealing",
                "delete-kms-key",
                key,
                "--signer",
                signer,
            ]);
            if output.status.success() {
                Ok(())
            } else {
                Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
            }
        };
        let keep = std::env::var_os("ZKVM_TEE_NITRO_KEEP_KMS_KEYS").is_some();
        if let Err(error) = settle(&self.dir, if keep { None } else { Some(&mut delete) }) {
            let message = format!("KMS cleanup in {}: {error}", self.dir.display());
            if thread::panicking() {
                eprintln!("{message}");
            } else {
                panic!("{message}");
            }
        }
    }
}

impl Run {
    pub fn new(zkvm: Zkvm, platform: Platform, name: &str) -> Self {
        let dir = run_directory().join(format!("{}-{}-{name}", platform.name(), zkvm.name()));
        fs::create_dir(&dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
        Self {
            zkvm,
            platform,
            dir,
        }
    }

    fn nitro(&self) -> bool {
        matches!(self.platform, Platform::Nitro { .. })
    }

    /// The option that verifies this platform's documents: `--simulation`, or none for the AWS
    /// Nitro root.
    fn root(&self) -> Vec<&'static str> {
        match self.platform {
            Platform::Qemu => vec!["--simulation"],
            Platform::Nitro { .. } => vec![],
        }
    }

    /// Wait, where the NSM is simulated, until `CLOCK_STEP` has passed since `issued`.
    fn settled(&self, issued: Instant) {
        if let Platform::Qemu = self.platform {
            thread::sleep(CLOCK_STEP.saturating_sub(issued.elapsed()));
        }
    }

    pub fn write(&self, name: &str, contents: &[u8]) -> String {
        fs::write(self.dir.join(name), contents).unwrap();
        name.to_owned()
    }

    pub fn read(&self, name: &str) -> Vec<u8> {
        fs::read(self.dir.join(name)).unwrap()
    }

    /// The KMS key that the sealed key in `name` names: the one its enclave created for it.
    pub fn sealed_under(&self, name: &str) -> String {
        postcard::from_bytes::<SealedKey>(&self.read(name))
            .unwrap()
            .key_arn
    }

    /// `zkvm-tee ARGS` in the directory, within `COMMAND`. What it says on its standard error
    /// goes to `commands.log` as it says it: there a command names the KMS key that its enclave
    /// created, even if the command, or the test, is stopped before its end.
    pub fn cli<S: AsRef<OsStr>>(&self, args: &[S]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_zkvm-tee"));
        command
            .args(args)
            .current_dir(&self.dir)
            .env("ZKVM_TEE_PRIVATE_KEY", KEY)
            .env("NO_COLOR", "1");
        within(command, COMMAND, Some(&self.dir.join("commands.log")))
    }

    /// The standard output of `zkvm-tee ARGS`, which must succeed.
    pub fn ok<S: AsRef<OsStr>>(&self, args: &[S]) -> String {
        let output = self.cli(args);
        assert!(output.status.success(), "{}", described(args, &output));
        String::from_utf8(output.stdout).unwrap()
    }

    /// The JSON object that `zkvm-tee ARGS` prints.
    pub fn json<S: AsRef<OsStr>>(&self, args: &[S]) -> Value {
        let stdout = self.ok(args);
        serde_json::from_str(&stdout).unwrap_or_else(|error| panic!("{error}: {stdout}"))
    }

    /// `zkvm-tee ARGS` fails, saying `reason`.
    pub fn refused<S: AsRef<OsStr>>(&self, args: &[S], reason: &str) {
        let output = self.cli(args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && stderr.contains(reason),
            "expected a failure saying `{reason}`: {}",
            described(args, &output)
        );
    }

    /// `nitro init` boots the waiting enclave and keeps its generation document in `document`,
    /// which `identity` verifies and admits by its measurement, and the other root refuses; the
    /// measurement and the signer. A Nitro host admits the key at once (`init --measurement`);
    /// the host of an enclave in QEMU, once the document is older than a clock step.
    pub fn boot_and_admit(
        &self,
        enclave: &Enclave,
        document: &str,
        measurement: Option<&str>,
    ) -> (String, String) {
        let address = enclave.address.as_str();
        self.refused(
            &["nitro", "status", address],
            "the enclave is waiting for Init",
        );
        let mut init = vec!["nitro", "init", address, "--document", document, "--json"];
        init.extend(self.root());
        if let (true, Some(measurement)) = (self.nitro(), measurement) {
            init.extend(["--measurement", measurement]);
        }
        let booted = self.json(&init);
        let issued = Instant::now();
        assert_eq!(booted["document"]["file"], document, "{booted}");
        assert_eq!(booted["kms_sealed"], false, "{booted}");
        assert_eq!(booted["admitted"].is_object(), self.nitro(), "{booted}");
        let (found, signer) = (string(&booted["measurement"]), string(&booted["signer"]));
        if let Some(measurement) = measurement {
            assert_eq!(found, measurement);
        }
        self.refused(
            &["nitro", "init", address, "--document", "again.cbor"],
            "the enclave is already running",
        );
        self.settled(issued);
        let mut identity = vec![
            "nitro",
            "identity",
            document,
            "--measurement",
            found.as_str(),
            "--json",
        ];
        identity.extend(self.root());
        let identity = self.json(&identity);
        assert_eq!(identity["signer"], signer, "{identity}");
        assert_eq!(
            identity["admitted"]["simulated"],
            !self.nitro(),
            "{identity}"
        );
        // Each root refuses the other's documents.
        let mut other_root = vec!["nitro", "identity", document];
        if self.nitro() {
            other_root.push("--simulation");
            self.refused(&other_root, "simulation root");
        } else {
            self.refused(&other_root, "AWS Nitro root");
        }
        let other = "00".repeat(32);
        let mut args = vec!["nitro", "identity", document, "--measurement", &other];
        args.extend(self.root());
        self.refused(&args, "is not allowed");
        (found, signer)
    }

    /// `nitro attest ADDRESS PROGRAM --stdin ...` with `extra`, its inputs in files named by
    /// `label`.
    fn attest_args(
        &self,
        enclave: &Enclave,
        program: &str,
        label: &str,
        stdin: &[Vec<u8>],
        extra: &[&str],
    ) -> Vec<String> {
        let mut args = [
            "nitro",
            "attest",
            "--zkvm",
            self.zkvm.name(),
            &enclave.address,
        ]
        .map(str::to_owned)
        .to_vec();
        args.push(self.zkvm.guest(program).to_str().unwrap().to_owned());
        for (i, buffer) in stdin.iter().enumerate() {
            args.push("--stdin".into());
            args.push(self.write(&format!("{label}-{i}.bin"), buffer));
        }
        args.extend(extra.iter().map(|arg| (*arg).to_owned()));
        args
    }

    pub fn attest(
        &self,
        enclave: &Enclave,
        program: &str,
        label: &str,
        stdin: &[Vec<u8>],
        extra: &[&str],
    ) -> Value {
        let mut args = self.attest_args(enclave, program, label, stdin, extra);
        args.push("--json".into());
        self.json(&args)
    }

    /// The enclave signs with the key of `signer` now: a leaf whose public output carries a
    /// value that nobody knew before. A receipt names a program and its public output, not an
    /// input or a time, so one that the key signed earlier, as `earlier`, shows no such thing:
    /// it is of another output.
    pub fn signs_anew(&self, enclave: &Enclave, signer: &str, earlier: &Value) {
        let challenge = challenge();
        let stdin = self.zkvm.leaf_stdin(&challenge);
        let extra = ["--signer", signer];
        let answer = self.attest(enclave, "leaf", "challenge", &stdin, &extra);
        self.carries(&answer, &challenge, signer, earlier);
    }

    /// `answer` is of the leaf, with the output that it has for `challenge`, by `signer`:
    /// which `earlier`, of the same program and key, is not.
    fn carries(&self, answer: &Value, challenge: &[u8], signer: &str, earlier: &Value) {
        let (program, output) = self.zkvm.statement_of(answer);
        assert_eq!(output, self.zkvm.leaf_output(challenge), "{answer}");
        assert_eq!(answer["signer"], signer, "{answer}");
        let (same, before) = self.zkvm.statement_of(earlier);
        assert_eq!(program, same, "{answer}");
        assert_ne!(output, before, "{earlier}");
    }

    /// A leaf signed by `signer`, with its claim document and its peer claim in `leaf.peer`.
    fn leaf(&self, enclave: &Enclave, signer: &str) -> Value {
        let stdin = self.zkvm.leaf_stdin(b"hello from the e2e");
        let extra = [
            "--signer",
            signer,
            "--claim-document",
            "leaf-claim.cbor",
            "--peer-claim",
            "leaf.peer",
        ];
        let leaf = self.attest(enclave, "leaf", "leaf", &stdin, &extra);
        assert_eq!(leaf["signer"], signer, "{leaf}");
        assert_eq!(leaf["peer_claim"]["file"], "leaf.peer", "{leaf}");
        assert!(leaf.get("peers").is_none(), "{leaf}");
        // An answer of another key is refused before any of it is printed or written: the
        // files of an earlier answer stay as they are.
        let other = format!("0x{}", "00".repeat(19) + "01");
        let kept = b"an earlier answer's";
        let files = [
            self.write("kept.peer", kept),
            self.write("kept-claim.cbor", kept),
        ];
        let extra = [
            "--signer",
            other.as_str(),
            "--peer-claim",
            files[0].as_str(),
            "--claim-document",
            files[1].as_str(),
        ];
        let args = self.attest_args(enclave, "leaf", "leaf", &stdin, &extra);
        let output = self.cli(&args);
        assert!(
            !output.status.success()
                && String::from_utf8_lossy(&output.stderr).contains("not by --signer")
                && output.stdout.is_empty(),
            "expected a refusal that prints nothing of the answer: {}",
            described(&args, &output)
        );
        for file in &files {
            assert_eq!(self.read(file), kept, "{file}");
        }
        if let Zkvm::Sp1 = self.zkvm {
            let args = self.attest_args(enclave, "leaf", "leaf", &stdin, &["--arg", "x"]);
            self.refused(&args, "RISC Zero's");
        }
        leaf
    }

    /// The compose Guest in another enclave, on the leaf's peer claim; a statement that the peer
    /// claim does not show, or no peer, is refused.
    fn compose(&self, enclave: &Enclave, leaf: &Value) -> Value {
        let stdin = self.zkvm.compose_stdin(leaf, false);
        let compose = self.attest(
            enclave,
            "compose",
            "compose",
            &stdin,
            &["--peer", "leaf.peer"],
        );
        assert!(compose["peers"]["oldest_evidence_ms"].is_u64(), "{compose}");
        let other = self.zkvm.compose_stdin(leaf, true);
        let args = self.attest_args(
            enclave,
            "compose",
            "other",
            &other,
            &["--peer", "leaf.peer"],
        );
        self.refused(&args, self.zkvm.unbacked());
        let args = self.attest_args(enclave, "compose", "alone", &stdin, &[]);
        self.refused(&args, self.zkvm.unbacked());
        if self.nitro() {
            // An enclave verifies a peer under the root of its own NSM's documents, which on
            // Nitro is the AWS Nitro root: it refuses the same claim of the same image under
            // the simulation root, where anyone signs.
            self.write(
                "simulated.peer",
                &under_simulation_root(&self.read("leaf.peer")),
            );
            let simulated = ["--peer", "simulated.peer"];
            let args = self.attest_args(enclave, "compose", "simulated", &stdin, &simulated);
            self.refused(&args, "the root of this enclave's NSM");
        }
        compose
    }

    /// The probe's worker ends without an outcome under the node's data limit, and the same
    /// execution passes without one.
    fn data_limit(&self, enclave: &Enclave) {
        let stdin = self.zkvm.probe_stdin();
        let limit = self.zkvm.probe_limit().to_string();
        let args = self.attest_args(
            enclave,
            "probe",
            "probe",
            &stdin,
            &["--max-data-bytes", &limit],
        );
        self.refused(&args, "SIGABRT");
        self.attest(enclave, "probe", "probe", &stdin, &[]);
    }

    /// The enclaves' keys register by their generation documents on a new registry of each
    /// scheme (the `NitroValidator`'s only takes Nitro documents), and the seals of the leaf and of
    /// its composition verify with the mock's proof; the composition's TEE seal alone does not.
    fn onchain(&self, documents: &[&str], leaf: &Value, compose: &Value) {
        let mut anvil = Command::new("anvil");
        anvil.args(["--port", "0", "--hardfork", "prague"]);
        let mut anvil = Process::spawn(anvil, &self.dir.join("anvil.log"));
        let rpc = format!("http://{}", anvil.after("Listening on "));
        let schemes: &[&str] = if self.nitro() {
            &["registrar", "nitro-validator"]
        } else {
            &["registrar"]
        };
        for scheme in schemes {
            self.registry(&rpc, scheme, documents, leaf, compose);
        }
    }

    fn registry(&self, rpc: &str, scheme: &str, documents: &[&str], leaf: &Value, compose: &Value) {
        let deployment = self.json(&[
            "ethereum",
            "deploy",
            "--rpc-url",
            rpc,
            "--zkvm",
            self.zkvm.name(),
            "--scheme",
            scheme,
            "--deploy-mock-zk-verifier",
            "--json",
        ]);
        let [registry, verifier] =
            ["registry", "zkvm_tee_verifier"].map(|field| string(&deployment[field]));
        let verify = |statement: &Value, seal: String| {
            let mut args = ["ethereum", "verify", "--rpc-url", rpc, "--zkvm"]
                .map(str::to_owned)
                .to_vec();
            args.extend([
                self.zkvm.name().into(),
                "--verifier".into(),
                verifier.clone(),
            ]);
            args.extend(self.zkvm.statement(statement));
            args.extend(["--seal".into(), seal]);
            args
        };
        let seal = |attested: &Value| string(&attested["seal"]);
        // An execution's TEE seal followed by the mock ZK verifier's proof of `statement`.
        let proven =
            |attested: &Value, statement: &Value| seal(attested) + &self.zkvm.mock_proof(statement);
        // Before its key registers, the leaf's seal does not verify.
        self.refused(&verify(leaf, proven(leaf, leaf)), "InactiveSigner");
        let on_registry = ["--rpc-url", rpc, "--registry", &registry];
        let mut args = vec!["ethereum", "allow-measurement"];
        if self.nitro() {
            args.extend(["--eif", "describe-eif.json"]);
        } else {
            args.extend(["--document", documents[0], "--simulation"]);
        }
        args.extend(on_registry);
        self.ok(&args);
        if self.nitro() && scheme == "registrar" {
            // The registrar verifies under the root it is told: the simulation root refuses an
            // AWS document.
            let mut args = vec!["ethereum", "register", documents[0], "--simulation"];
            args.extend(on_registry);
            self.refused(&args, "simulation root");
        }
        for document in documents {
            let mut args = vec!["ethereum", "register", document, "--scheme", scheme];
            args.extend(on_registry);
            args.extend(self.root());
            self.ok(&args);
        }
        self.ok(&verify(leaf, proven(leaf, leaf)));
        self.ok(&verify(compose, proven(compose, compose)));
        // The TEE seal alone.
        self.refused(&verify(compose, seal(compose)), self.zkvm.unproven());
        // A seal holds only for its own statement: for another, it names another signer.
        self.refused(&verify(leaf, proven(compose, leaf)), "InactiveSigner");
    }

    /// A sealed key's `document` registers on a new registry of each scheme, and not on one
    /// deployed with `--no-kms-sealed-keys`, which allows its measurement too.
    pub fn sealed_key_onchain(&self, document: &str) {
        let mut anvil = Command::new("anvil");
        anvil.args(["--port", "0", "--hardfork", "prague"]);
        let mut anvil = Process::spawn(anvil, &self.dir.join("anvil.log"));
        let rpc = format!("http://{}", anvil.after("Listening on "));
        for scheme in ["registrar", "nitro-validator"] {
            for accepted in [true, false] {
                let mut deploy = vec!["ethereum", "deploy", "--rpc-url", &rpc, "--zkvm"];
                deploy.extend([self.zkvm.name(), "--scheme", scheme]);
                deploy.extend(["--deploy-mock-zk-verifier", "--json"]);
                if !accepted {
                    deploy.push("--no-kms-sealed-keys");
                }
                let deployment = self.json(&deploy);
                assert_eq!(
                    deployment["accept_kms_sealed_keys"], accepted,
                    "{deployment}"
                );
                let registry = string(&deployment["registry"]);
                let on_registry = ["--rpc-url", &rpc, "--registry", &registry];
                let mut allow = vec!["ethereum", "allow-measurement", "--eif"];
                allow.push("describe-eif.json");
                allow.extend(on_registry);
                self.ok(&allow);
                let mut register = vec!["ethereum", "register", document, "--scheme", scheme];
                register.extend(on_registry);
                if accepted {
                    assert!(self.ok(&register).contains("kms_sealed  yes"));
                } else {
                    self.refused(&register, "registers no KMS-sealed key");
                }
            }
        }
    }

    /// `nitro serve` for the enclave, with its generation document in `generation.cbor`, and on
    /// Nitro its key sealed in `sealed.bin`.
    fn serve_args(&self, enclave: &Enclave, measurement: &str, programs: &str) -> Vec<String> {
        let mut args = [
            "nitro",
            "serve",
            &enclave.address,
            "--zkvm",
            self.zkvm.name(),
            "--measurement",
            measurement,
            "--programs",
            programs,
            "--document",
            "generation.cbor",
            "--token-file",
            "tokens",
        ]
        .map(str::to_owned)
        .to_vec();
        args.extend(self.root().into_iter().map(str::to_owned));
        if let Platform::Nitro { region } = &self.platform {
            args.extend([
                "--kms".into(),
                region.clone(),
                "--sealed".into(),
                "sealed.bin".into(),
            ]);
        }
        args
    }

    fn serve(&self, label: &str, args: &[String]) -> Process {
        let mut command = Command::new(env!("CARGO_BIN_EXE_zkvm-tee"));
        command
            .current_dir(&self.dir)
            .args(args)
            .args(["--listen", "127.0.0.1:0"])
            .env("NO_COLOR", "1");
        let mut process = Process::spawn(command, &self.dir.join(format!("{label}.log")));
        process.address = process.after("listening on ");
        process
    }

    /// The server's identity of the enclave, which only token holders get: the kept generation
    /// document, which `identity` verifies; its signer.
    fn served_identity(&self, server: &str, measurement: &str) -> String {
        let (code, _) = http(server, "GET", "/health", None, None);
        assert_eq!(code, 200);
        for token in [None, Some("another")] {
            let (code, answer) = http(server, "GET", "/v1/identity", token, None);
            assert_eq!(code, 401, "{answer}");
        }
        let (code, identity) = http(server, "GET", "/v1/identity", Some(TOKEN), None);
        assert_eq!(code, 200, "{identity}");
        assert_eq!(identity["measurement"], measurement, "{identity}");
        assert_eq!(
            STANDARD.decode(string(&identity["document"])).unwrap(),
            self.read("generation.cbor")
        );
        let mut args = vec![
            "nitro",
            "identity",
            "generation.cbor",
            "--measurement",
            measurement,
            "--json",
        ];
        args.extend(self.root());
        let verified = self.json(&args);
        assert_eq!(verified["signer"], identity["signer"], "{verified}");
        assert_eq!(identity["kms_sealed"], self.nitro(), "{identity}");
        assert_eq!(verified["kms_sealed"], self.nitro(), "{verified}");
        string(&identity["signer"])
    }

    /// Exercise the server's execution API and return the attested leaf for the restoration check.
    fn served_executions(&self, server: &str, enclave: &Enclave, signer: &str) -> Value {
        let (code, status) = http(server, "GET", "/v1/status", Some(TOKEN), None);
        assert_eq!(code, 200, "{status}");
        assert_eq!(status["enclave"]["protocol"], 5, "{status}");
        assert_eq!(status["max_concurrent"], 1, "{status}");
        let post = |body: &Value| http(server, "POST", "/v1/attest", Some(TOKEN), Some(body));

        let stdin = self.zkvm.leaf_stdin(b"hello from the e2e");
        let body = json!({"program": "leaf", "stdin": encoded(&stdin), "claim_document": true});
        let (code, leaf) = post(&body);
        let issued = Instant::now();
        assert_eq!(code, 200, "{leaf}");
        assert_eq!(leaf["signer"], signer, "{leaf}");
        assert!(leaf["claim_document"].is_string(), "{leaf}");
        // The enclave signs the claim of the same execution for the command line.
        let attested = self.attest(enclave, "leaf", "leaf", &stdin, &["--signer", signer]);
        assert_eq!(attested["claim"], leaf["claim"]);

        let compose = self.zkvm.compose_stdin(&leaf, false);
        let peers = [string(&leaf["peer_claim"])];
        self.settled(issued);
        let (code, answer) =
            post(&json!({"program": "compose", "stdin": encoded(&compose), "peers": peers}));
        assert_eq!(code, 200, "{answer}");
        assert!(answer["peers"].is_object(), "{answer}");

        let (code, answer) =
            post(&json!({"program": "probe", "stdin": encoded(&self.zkvm.probe_stdin())}));
        assert_eq!(code, 422, "{answer}");
        assert!(string(&answer["error"]).contains("SIGABRT"), "{answer}");
        let (code, answer) = post(&json!({"program": "other"}));
        assert_eq!(code, 400, "{answer}");
        let elf = STANDARD.encode(fs::read(self.zkvm.guest("leaf")).unwrap());
        let (code, answer) = post(&json!({"program": {"elf": elf}, "stdin": encoded(&stdin)}));
        assert_eq!(code, 400, "{answer}");
        leaf
    }

    /// An ELF of a request, which the server runs only with `untrusted`: the same claim as the
    /// named leaf's.
    fn served_elf(&self, server: &str, claim: &Value, signer: &str) {
        let stdin = encoded(&self.zkvm.leaf_stdin(b"hello from the e2e"));
        let elf = STANDARD.encode(fs::read(self.zkvm.guest("leaf")).unwrap());
        let body = json!({"program": {"elf": elf}, "stdin": stdin});
        let (code, answer) = http(server, "POST", "/v1/attest", Some(TOKEN), Some(&body));
        assert_eq!(code, 200, "{answer}");
        assert_eq!(
            (&answer["claim"], &answer["signer"]),
            (claim, &signer.into())
        );
        let named = json!({"program": "leaf", "stdin": stdin});
        let (code, answer) = http(server, "POST", "/v1/attest", Some(TOKEN), Some(&named));
        assert_eq!(code, 400, "{answer}");
    }
}

/// Two enclaves of one image, one after the other, which `start` starts: the first boots on
/// `init`, is admitted by its measurement, attests a leaf and stops a worker at its node's data
/// limit; the second composes on the leaf's peer claim; and both keys register on Anvil, where
/// their seals verify. `measurement` is the image's, if known.
pub fn enclaves(run: &Run, measurement: Option<&str>, start: impl Fn(&str) -> Enclave) {
    let first = start("first");
    let (measurement, signer) = run.boot_and_admit(&first, "first.cbor", measurement);
    let leaf = run.leaf(&first, &signer);
    let issued = Instant::now();
    run.signs_anew(&first, &signer, &leaf);
    run.data_limit(&first);
    let status = run.json(&["nitro", "status", &first.address, "--json"]);
    assert_eq!(status["protocol"], 5, "{status}");
    assert_eq!(status["failed"], 1, "{status}");
    drop(first);

    let second = start("second");
    // A missing backup must stop a handoff before the signing service is contacted.
    run.refused(
        &[
            "nitro",
            "init",
            &second.address,
            "--document",
            "second.cbor",
            "--measurement",
            &measurement,
            "--kms",
            "us-east-1",
            "--sealed",
            "missing.bin",
            "--signer",
            "127.0.0.1:0",
        ],
        "read missing.bin",
    );
    let (same, other) = run.boot_and_admit(&second, "second.cbor", Some(&measurement));
    assert_eq!(same, measurement);
    assert_ne!(other, signer);
    run.settled(issued);
    let compose = run.compose(&second, &leaf);
    drop(second);

    run.onchain(&["first.cbor", "second.cbor"], &leaf, &compose);
}

/// Serve a waiting enclave, attach again after a server restart and, on Nitro, restore the
/// same sealed key after replacing the enclave.
pub fn host_server(run: &Run, measurement: &str, start: impl Fn(&str) -> Enclave) {
    let enclave = start("enclave");
    let guest = |name| run.zkvm.guest(name).to_str().unwrap().to_owned();
    let limit = run.zkvm.probe_limit();
    run.write(
        "programs.json",
        &serde_json::to_vec(&json!({"programs": [
            {"name": "leaf", "elf": guest("leaf")},
            {"name": "compose", "elf": guest("compose")},
            {"name": "probe", "elf": guest("probe"), "max_data_bytes": limit},
        ]}))
        .unwrap(),
    );
    run.write(
        "untrusted.json",
        &serde_json::to_vec(&json!({
            "programs": [],
            "untrusted": {"max_data_bytes": 1_u64 << 30, "max_cycles": 100_000_000},
        }))
        .unwrap(),
    );
    run.write("tokens", format!("{TOKEN}\n").as_bytes());
    // Without tokens, the server listens on a loopback address only.
    let programs = run.serve_args(&enclave, measurement, "programs.json");
    let mut open = programs.clone();
    open.retain(|arg| !["--token-file", "tokens"].contains(&arg.as_str()));
    open.extend(["--listen".into(), "0.0.0.0:0".into()]);
    run.refused(&open, "loopback address only");

    let server = run.serve("first", &programs);
    // It booted the enclave before it listened.
    run.settled(Instant::now());
    let signer = run.served_identity(&server.address, measurement);
    let leaf = run.served_executions(&server.address, &enclave, &signer);
    drop(server);
    if run.nitro() {
        // The sealed key holds the same identity, and names its KMS key.
        let sealed = run.json(&[
            "nitro",
            "identity",
            "--sealed",
            "sealed.bin",
            "--measurement",
            measurement,
            "--json",
        ]);
        assert_eq!(sealed["signer"], signer, "{sealed}");
        assert_eq!(
            sealed["kms_key"],
            run.sealed_under("sealed.bin"),
            "{sealed}"
        );
    }

    // A server serves only an enclave of its measurement.
    let other = "00".repeat(32);
    run.refused(
        &run.serve_args(&enclave, &other, "programs.json"),
        "is not allowed",
    );
    // Restarted, it takes the running enclave's identity from the kept document; with
    // `untrusted`, it runs the ELF of a request, under those limits.
    let args = run.serve_args(&enclave, measurement, "untrusted.json");
    let server = run.serve("second", &args);
    assert_eq!(run.served_identity(&server.address, measurement), signer);
    run.served_elf(&server.address, &leaf["claim"], &signer);
    // The server reports an enclave that stopped, at its next check.
    drop(enclave);
    let stopped = Instant::now();
    while http(&server.address, "GET", "/health", None, None).0 != 503 {
        assert!(
            stopped.elapsed() < Duration::from_secs(30),
            "/health stays 200"
        );
        thread::sleep(Duration::from_millis(100));
    }
    drop(server);

    if run.nitro() {
        // A new enclave, booted by a server with the sealed key: the same key and document.
        let kept = run.read("generation.cbor");
        fs::remove_file(run.dir.join("generation.cbor")).unwrap();
        let enclave = start("restored");
        let args = run.serve_args(&enclave, measurement, "programs.json");
        let server = run.serve("restored", &args);
        assert_eq!(run.served_identity(&server.address, measurement), signer);
        assert_eq!(run.read("generation.cbor"), kept);
        let challenge = challenge();
        let stdin = encoded(&run.zkvm.leaf_stdin(&challenge));
        let body = json!({"program": "leaf", "stdin": stdin});
        let (code, anew) = http(
            &server.address,
            "POST",
            "/v1/attest",
            Some(TOKEN),
            Some(&body),
        );
        assert_eq!(code, 200, "{anew}");
        run.carries(&anew, &challenge, &signer, &leaf);
    }
}

/// A process this test started, killed when it is dropped, whose output lines it reads.
pub struct Process {
    child: Child,
    /// The process leads a group of its own, which is killed with it.
    group: bool,
    /// The container that the process runs, which is removed with it.
    container: Option<String>,
    log: PathBuf,
    /// The length of the log when the process started: what it says comes after.
    before: usize,
    /// The address it listens on, once known.
    pub address: String,
}

fn appended(log: &Path) -> fs::File {
    let file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .unwrap_or_else(|error| panic!("{}: {error}", log.display()));
    file.lock_shared().unwrap();
    file
}

impl Process {
    /// Start `command`, which writes its standard output and error to `log`.
    pub fn spawn(command: Command, log: &Path) -> Self {
        Self::start(command, log, false)
    }

    /// [`Self::spawn`], for a command that starts processes of its own and does not outlive
    /// them: it leads a new process group, and the whole group is killed when this is dropped.
    pub fn spawn_group(mut command: Command, log: &Path) -> Self {
        command.process_group(0);
        Self::start(command, log, true)
    }

    /// [`Self::spawn`], for `docker run` of the container `name`, which does not end with
    /// `docker run`: the container is removed when this is dropped.
    pub fn spawn_container(command: Command, log: &Path, name: &str) -> Self {
        let mut process = Self::start(command, log, false);
        process.container = Some(name.to_owned());
        process
    }

    fn start(mut command: Command, log: &Path, group: bool) -> Self {
        let said = appended(log);
        let before = usize::try_from(said.metadata().unwrap().len()).unwrap();
        let child = command
            .stdin(Stdio::null())
            .stdout(said.try_clone().unwrap())
            .stderr(said)
            .spawn()
            .unwrap_or_else(|error| panic!("cannot start {command:?}: {error}"));
        Self {
            child,
            group,
            container: None,
            log: log.to_owned(),
            before,
            address: String::new(),
        }
    }

    /// The word after `marker` in the first line that has it, within `STARTUP`.
    pub fn after(&mut self, marker: &str) -> String {
        let deadline = Instant::now() + STARTUP;
        loop {
            // The look at the process comes first: once it has ended, all it said is there.
            let ended = self.child.try_wait().unwrap().is_some();
            let said = fs::read(&self.log).unwrap_or_default();
            let said = String::from_utf8_lossy(said.get(self.before..).unwrap_or_default());
            // While it runs, the process may be in the middle of its last line.
            let lines = match said.rsplit_once('\n') {
                Some((lines, _)) if !ended => lines,
                None if !ended => "",
                _ => &said,
            };
            for line in lines.lines() {
                if let Some((_, rest)) = without_escapes(line).split_once(marker) {
                    return rest
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                }
            }
            assert!(
                !ended && Instant::now() < deadline,
                "no `{marker}` from the process: {said}"
            );
            thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if let Some(container) = &self.container {
            // `--force` kills a container that runs.
            let _ = Command::new("docker")
                .args(["rm", "--force", container])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        if self.group {
            // The group's ID is its leader's process ID; `kill` takes a group as a negative ID.
            let _ = Command::new("kill")
                .args(["-KILL", "--", &format!("-{}", self.child.id())])
                .status();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Run `command` to its end, killing it after `limit`. With `log`, the command writes its
/// standard error there, after what the file holds: a command that is killed, here or with
/// the test, leaves there what it had said.
fn within(mut command: Command, limit: Duration, log: Option<&Path>) -> Output {
    let described = format!("{command:?}");
    command.stdin(Stdio::null()).stdout(Stdio::piped());
    let log = log.map(|log| {
        let said = appended(log);
        let before = said.metadata().unwrap().len();
        command.stderr(said);
        (log, before)
    });
    if log.is_none() {
        command.stderr(Stdio::piped());
    }
    let mut child = command
        .spawn()
        .unwrap_or_else(|error| panic!("cannot start {described}: {error}"));
    drop(command);
    let all = |mut stream: Box<dyn Read + Send>| {
        thread::spawn(move || {
            let mut said = Vec::new();
            let _ = stream.read_to_end(&mut said);
            said
        })
    };
    let stdout = all(Box::new(child.stdout.take().unwrap()));
    let piped = child.stderr.take().map(|stderr| all(Box::new(stderr)));
    let deadline = Instant::now() + limit;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{described} did not end within {limit:?}");
        }
        thread::sleep(Duration::from_millis(20));
    };
    let stderr = match (log, piped) {
        (Some((log, before)), _) => {
            let said = fs::read(log).unwrap();
            said[usize::try_from(before).unwrap()..].to_vec()
        }
        (None, Some(piped)) => piped.join().unwrap(),
        (None, None) => Vec::new(),
    };
    Output {
        status,
        stdout: stdout.join().unwrap(),
        stderr,
    }
}

/// One HTTP/1.1 request; the answer's status and its JSON body (`null` if it has none).
fn http(
    address: &str,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&Value>,
) -> (u16, Value) {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(COMMAND)).unwrap();
    let body = body.map(Value::to_string).unwrap_or_default();
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n",
        body.len()
    );
    if let Some(token) = token {
        request.extend(["Authorization: Bearer ", token, "\r\n"]);
    }
    request += "\r\n";
    request += &body;
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (head, rest) = response.split_once("\r\n\r\n").unwrap();
    let code = head.split_whitespace().nth(1).unwrap().parse().unwrap();
    let body = if head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        dechunked(rest)
    } else {
        rest.to_owned()
    };
    (code, serde_json::from_str(&body).unwrap_or(Value::Null))
}

fn dechunked(mut rest: &str) -> String {
    let mut body = String::new();
    loop {
        let (size, after) = rest.split_once("\r\n").unwrap();
        let size = usize::from_str_radix(size.trim(), 16).unwrap();
        if size == 0 {
            return body;
        }
        body += &after[..size];
        rest = &after[size + 2..];
    }
}

/// A peer claim that `--peer-claim` wrote, with its claim document made anew under the
/// simulation root: the same PCRs and report data. SP1's statement follows the claim.
fn under_simulation_root(claim: &[u8]) -> Vec<u8> {
    let (mut claim, statement): (PeerClaim, &[u8]) = postcard::take_from_bytes(claim).unwrap();
    let real = document::parse(&claim.document.document).unwrap();
    let nsm = SimulatedNsm::new([0, 1, 2].map(|pcr| real.pcrs[&pcr]), Clock::System);
    claim.document = nsm
        .attest(&ReportData(real.user_data.unwrap()), &[])
        .unwrap();
    [postcard::to_allocvec(&claim).unwrap(), statement.to_vec()].concat()
}

/// `VARIABLE` or, without it, the path in the zkvm-tee checkout.
pub fn located(variable: &str, fallback: &str) -> PathBuf {
    std::env::var_os(variable).map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(fallback)
        },
        PathBuf::from,
    )
}

pub fn string(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_else(|| panic!("not a string: {value}"))
        .to_owned()
}

fn hex_field(value: &Value, field: &str) -> Vec<u8> {
    let text = string(&value[field]);
    hex::decode(text.strip_prefix("0x").unwrap_or(&text)).unwrap()
}

/// A value that nobody knew before.
fn challenge() -> Vec<u8> {
    let mut value = vec![0; 32];
    fs::File::open("/dev/urandom")
        .and_then(|mut random| random.read_exact(&mut value))
        .unwrap();
    value
}

fn encoded(buffers: &[Vec<u8>]) -> Vec<String> {
    buffers
        .iter()
        .map(|buffer| STANDARD.encode(buffer))
        .collect()
}

fn without_escapes(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn described<S: AsRef<OsStr>>(args: &[S], output: &Output) -> String {
    let args: Vec<_> = args
        .iter()
        .map(|arg| arg.as_ref().to_string_lossy().into_owned())
        .collect();
    format!(
        "zkvm-tee {}: {}\nstdout: {}\nstderr: {}",
        args.join(" "),
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn scratch(name: &str) -> PathBuf {
    let dir = run_directory().join(format!("support-{name}"));
    fs::create_dir(&dir).unwrap();
    dir
}

#[test]
fn kms_key_records_pair_creation_and_key_name_per_command() {
    let log = format!(
        "{CREATION}0xaa\n{CREATED}0xaa: arn:a\nnot signing the KMS \"Decrypt\" request\n\
         {CREATION}0xbb\n{CREATION}0xcc\nError: the boot failed\n{CREATED}0xcc: arn:c\n"
    );
    let named = |key: &str, signer: &str| (key.to_owned(), signer.to_owned());
    assert_eq!(
        KmsKeys::of([log.as_str()]),
        KmsKeys {
            created: vec![named("arn:a", "0xaa"), named("arn:c", "0xcc")],
            unnamed: vec!["0xbb".to_owned()],
            unrecorded: Vec::new(),
        }
    );
    // A restoration creates no key.
    assert_eq!(
        KmsKeys::of(["sealed      restored from sealed.bin, as the enclave answered\n"]),
        KmsKeys::default()
    );
    // A key that is named with no line of its creation before it is not one that the test
    // created, as far as its record goes; nor is what another line only quotes.
    let partial = format!(
        "{CREATED}0xdd: arn:d\n{CREATION}0xee\n{CREATED}0xff: arn:f\n\
         the log said: {CREATION}0x11\n  {CREATED}0x11: arn:1\n"
    );
    assert_eq!(
        KmsKeys::of([partial.as_str()]),
        KmsKeys {
            created: Vec::new(),
            unnamed: vec!["0xee".to_owned()],
            unrecorded: vec![named("arn:d", "0xdd"), named("arn:f", "0xff")],
        }
    );
    // Each log is a record of its own: a key that one names is not the one whose creation
    // another shows. A line that its command did not end names nothing, nor does it join the
    // next log's first line.
    let creation =
        format!("{CREATION}0xaa\n{CREATED}0xaa: arn:a\n{CREATION}0xbb\n{CREATED}0xbb: arn");
    let naming = format!(":b\n{CREATED}0xbb: arn:c\n{CREATION}0xcc");
    assert_eq!(
        KmsKeys::of([creation.as_str(), naming.as_str()]),
        KmsKeys {
            created: vec![named("arn:a", "0xaa")],
            unnamed: vec!["0xbb".to_owned()],
            unrecorded: vec![named("arn:c", "0xbb")],
        }
    );
}

#[test]
fn cleanup_records_only_this_tests_keys() {
    let dir = scratch("cleanup");
    let log =
        format!("{CREATION}0xaa\n{CREATED}0xaa: first\n{CREATION}0xbb\n{CREATED}0xbb: second\n");
    fs::write(dir.join("commands.log"), &log).unwrap();
    let mut deleted = Vec::new();
    let mut delete = |key: &str, signer: &str| {
        deleted.push((key.to_owned(), signer.to_owned()));
        if key == "second" {
            Err("denied".to_owned())
        } else {
            Ok(())
        }
    };
    assert!(settle(&dir, Some(&mut delete)).is_err());
    assert_eq!(
        deleted,
        [
            ("first".to_owned(), "0xaa".to_owned()),
            ("second".to_owned(), "0xbb".to_owned())
        ]
    );
    assert_eq!(
        fs::read_to_string(dir.join(KEYS_LEFT)).unwrap(),
        "second of 0xbb\n"
    );

    let kept = scratch("keep");
    fs::write(kept.join("commands.log"), &log).unwrap();
    settle(&kept, None).unwrap();
    assert_eq!(
        fs::read_to_string(kept.join(KEYS_LEFT)).unwrap(),
        "first of 0xaa\nsecond of 0xbb\n"
    );

    let other = scratch("other");
    settle(&other, None).unwrap();
    assert_eq!(fs::read_to_string(other.join(KEYS_LEFT)).unwrap(), "");
    assert_eq!(fs::read_to_string(dir.join("commands.log")).unwrap(), log);
}

#[test]
fn incomplete_records_leave_keys_for_the_operator() {
    let dir = scratch("incomplete");
    fs::write(
        dir.join("commands.log"),
        format!("{CREATION}0xaa\n{CREATED}0xbb: other\n"),
    )
    .unwrap();
    let sealed = SealedKey {
        key_arn: "foreign".to_owned(),
        data_key: Vec::new(),
        key: Vec::new(),
        document: zkvm_tee_types::Evidence {
            kind: zkvm_tee_types::PlatformKind::Nitro,
            document: Vec::new(),
        },
    };
    fs::write(
        dir.join("sealed.bin"),
        postcard::to_allocvec(&sealed).unwrap(),
    )
    .unwrap();
    let mut delete =
        |_: &str, _: &str| -> Result<(), String> { panic!("no key has a matching creation") };
    assert!(settle(&dir, Some(&mut delete)).is_err());
    let left = fs::read_to_string(dir.join(KEYS_LEFT)).unwrap();
    assert!(
        left.contains("a key of 0xaa")
            && left.contains("other of 0xbb")
            && left.contains("foreign"),
        "{left}"
    );
}

#[test]
fn cleanup_requires_complete_readable_records() {
    let dir = scratch("unread");
    let log = dir.join("commands.log");
    let mut writer = appended(&log);
    writeln!(writer, "{CREATION}0xaa\n{CREATED}0xaa: first").unwrap();
    let mut delete = |_: &str, _: &str| -> Result<(), String> { panic!("records are incomplete") };
    assert!(settle(&dir, Some(&mut delete)).is_err());
    assert!(!dir.join(KEYS_LEFT).exists());
    drop(writer);
    fs::write(dir.join("sealed.bin"), b"invalid").unwrap();
    assert!(settle(&dir, Some(&mut delete)).is_err());
    assert!(!dir.join(KEYS_LEFT).exists());
    assert!(fs::read_to_string(log).unwrap().contains("first"));
}

#[test]
fn process_output_skips_earlier_log_entries() {
    let log = scratch("process").join("server.log");
    fs::write(&log, "listening on earlier\n").unwrap();
    let mut command = Command::new("sh");
    command.args(["-c", "echo listening on later"]);
    let mut process = Process::spawn(command, &log);
    assert_eq!(process.after("listening on "), "later");
}

#[test]
fn timed_out_command_retains_stderr() {
    let log = scratch("stopped").join("commands.log");
    let stopped = std::panic::catch_unwind(|| {
        let mut command = Command::new("sh");
        command.args(["-c", "echo said >&2; exec sleep 30"]);
        within(command, Duration::from_millis(500), Some(&log))
    });
    assert!(stopped.is_err());
    assert_eq!(fs::read_to_string(&log).unwrap(), "said\n");
}
