//! The zk factor for the same request DAG the enclave attests: real SP1 proofs, no TEE.
//!
//! A job proves each node of a request in order, compressed. A node's children are earlier
//! nodes' or the peers' compressed proofs, given to its prover as deferred proofs in the order
//! the node names them. Programs, inputs and the children's order are exactly those of the
//! enclave's request; only how a child's claim is backed differs. A Groth16 root (feature
//! `groth16`) is then wrapped with SP1's shrink and wrap provers and its Groth16 prover, as SP1's
//! own Groth16 step does, once the prover has exited: SP1's CUDA server keeps about 10 GB of host
//! memory pinned for its traces while it runs its own Groth16 step, which then needs more than
//! 30 GB of host memory.
//!
//! Each job runs in a process of its own (`prove-job`), killed with its process group, the CUDA
//! prover's server included, at a deadline: SP1's prover may hang on an execution it cannot
//! prove. A job whose prover does not start, as when the server is not listening yet within the
//! client's one second, is run again. Proofs are kept in a cache by what they prove (program,
//! inputs, children, mode), so that a child shared by several cases is proven once. Every proof
//! is checked in this process against SP1's own setup and verifier ([`Light`]), whatever the
//! cache holds.
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use sha2::{Digest as _, Sha256};
use sp1_sdk::{
    Elf, HashableKey, LightProver, ProveRequest, Prover, ProverClient, ProvingKey, SP1Proof,
    SP1ProofMode, SP1ProofWithPublicValues, SP1Stdin, SP1VerificationError, SP1VerifyingKey,
};
use std::{
    collections::HashMap,
    fmt, fs,
    os::unix::process::{CommandExt as _, ExitStatusExt as _},
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};
use zkvm_tee_protocol::ChildRef;
use zkvm_tee_sp1::{AttestRequest, Node, ProgramVKey, claim_digest, public_values_digest};
use zkvm_tee_types::Digest;

/// The proof of a job's root. Every other node is compressed, as deferred proofs must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Compressed,
    Groth16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProverKind {
    Cpu,
    Cuda,
}

/// A proof in the cache and the verifying key its prover set up.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofFile {
    pub proof: PathBuf,
    pub vk: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct Job {
    request: AttestRequest,
    /// The compressed proofs that back the request's peers' claims, in request order.
    peers: Vec<ProofFile>,
    root: Mode,
    prover: ProverKind,
    cache: PathBuf,
    report: PathBuf,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Report {
    /// The prover started and set up every program.
    ready: bool,
    /// The nodes attempted, in request order, compressed. The job stops at the first that the
    /// prover cannot prove.
    nodes: Vec<NodeReport>,
    /// The root's Groth16 proof, if the job's mode is Groth16 and every node was proven.
    groth16: Option<NodeReport>,
}

#[derive(Debug, Serialize, Deserialize)]
struct NodeReport {
    mode: Mode,
    cached: bool,
    elapsed_ms: u64,
    result: Result<ProofFile, String>,
}

/// SP1's own setup and verifier, in this process: the reference for the enclave's verifying keys
/// and for every proof.
pub struct Light {
    runtime: tokio::runtime::Runtime,
    prover: LightProver,
    keys: Mutex<HashMap<[u8; 32], SP1VerifyingKey>>,
}

impl Light {
    pub fn new() -> Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        let prover = runtime.block_on(ProverClient::builder().light().build());
        Ok(Self {
            runtime,
            prover,
            keys: Mutex::default(),
        })
    }

    /// The verifying key SP1's prover sets up for `elf`.
    pub fn vk(&self, elf: &[u8]) -> Result<SP1VerifyingKey> {
        let digest: [u8; 32] = Sha256::digest(elf).into();
        if let Some(vk) = self.keys.lock().expect("not poisoned").get(&digest) {
            return Ok(vk.clone());
        }
        let pk = self
            .runtime
            .block_on(self.prover.setup(Elf::Dynamic(elf.into())))?;
        let vk = pk.verifying_key().clone();
        self.keys
            .lock()
            .expect("not poisoned")
            .insert(digest, vk.clone());
        Ok(vk)
    }

    /// SP1's verification, with exit code 0.
    pub fn verify(
        &self,
        proof: &SP1ProofWithPublicValues,
        vk: &SP1VerifyingKey,
    ) -> Result<(), SP1VerificationError> {
        self.prover.verify(proof, vk, None)
    }
}

/// A node's proof, checked by [`Light`].
#[derive(Clone)]
pub struct ProvenNode {
    pub file: ProofFile,
    pub proof: SP1ProofWithPublicValues,
    pub program_vkey: ProgramVKey,
    pub claim_digest: Digest,
    pub mode: Mode,
    pub cached: bool,
    pub elapsed: Duration,
}

impl ProvenNode {
    pub fn public_values(&self) -> &[u8] {
        self.proof.public_values.as_slice()
    }
}

pub struct Proven {
    /// In request order; the root is last.
    pub nodes: Vec<ProvenNode>,
    /// The proofs that backed the peers' claims, in request order.
    pub peers: Vec<ProvenNode>,
    pub elapsed: Duration,
}

impl Proven {
    pub fn root(&self) -> &ProvenNode {
        self.nodes.last().expect("a request has a root")
    }
}

/// The zk factor refuses a node: no proof, or a proof that SP1's verifier rejects. The original
/// error is kept, so that a negative case shows why.
#[derive(Debug)]
pub enum Refusal {
    /// The prover returned an error.
    Prove { node: usize, error: String },
    /// The job process ended without a result for the node; `timed_out` if it was killed at its
    /// deadline.
    Stopped {
        node: usize,
        timed_out: bool,
        how: String,
    },
    /// SP1's verifier rejects the proof made, for its exit code or its public values.
    Verify { node: usize, error: String },
}

impl Refusal {
    /// The same refusal, about node `index`.
    fn at(self, index: usize) -> Self {
        match self {
            Self::Prove { error, .. } => Self::Prove { node: index, error },
            Self::Stopped { timed_out, how, .. } => Self::Stopped {
                node: index,
                timed_out,
                how,
            },
            Self::Verify { error, .. } => Self::Verify { node: index, error },
        }
    }

    pub const fn node(&self) -> usize {
        match self {
            Self::Prove { node, .. } | Self::Stopped { node, .. } | Self::Verify { node, .. } => {
                *node
            }
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Prove { node, error } => write!(f, "node {node}: the prover fails: {error}"),
            Self::Stopped { node, how, .. } => write!(f, "node {node}: no proof: {how}"),
            Self::Verify { node, error } => {
                write!(f, "node {node}: SP1's verifier rejects the proof: {error}")
            }
        }
    }
}

/// Why SP1 refuses a node that must not be proven. Only this cause counts as SP1's refusal: a
/// prover that fails for another reason, such as its server's, has refused nothing.
#[derive(Clone, Copy, Debug)]
pub enum Expected {
    /// SP1's verifier rejects the proof made, with this error.
    Verifier(&'static str),
    /// An assertion of the recursion program that compresses the node's proof fails, so there is
    /// no proof. The program checks an equality by dividing the difference by zero, which its
    /// executor refuses unless the difference is zero; the prover's log shows the division, and
    /// the prover then finds no proof to return.
    Assertion,
    /// The proof of a shard fails SP1's constraint check on every try, as the prover's log shows,
    /// and the prover never answers: the job is killed at its deadline.
    Constraints,
}

impl Expected {
    /// The cause of `refusal`, if it is this refusal: SP1's verifier's error, or the text of the
    /// job's prover log `log` that gives the cause.
    pub fn cause<'a>(self, refusal: &'a Refusal, log: &'a str) -> Option<&'a str> {
        match (self, refusal) {
            (Self::Verifier(reason), Refusal::Verify { error, .. }) => {
                (error == reason).then_some(error.as_str())
            }
            (Self::Assertion, Refusal::Prove { error, .. })
                if error.contains("artifact not found") =>
            {
                line_from(log, "fatal error: attempted to perform base field division")
            }
            (
                Self::Constraints,
                Refusal::Stopped {
                    timed_out: true, ..
                },
            ) if log.contains("exhausted its retry budget") => {
                line_from(log, "invalid shard proof: constraints check failed")
            }
            _ => None,
        }
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Verifier(error) => write!(f, "SP1's verifier rejects the proof: {error}"),
            Self::Assertion => f.write_str("an assertion of SP1's recursion program fails"),
            Self::Constraints => f.write_str(
                "a shard's proof fails SP1's constraint check, and the prover never answers",
            ),
        }
    }
}

/// The text of `log` from `phrase` to the end of its line, if `log` has it.
fn line_from<'a>(log: &'a str, phrase: &str) -> Option<&'a str> {
    log[log.find(phrase)?..].lines().next()
}

/// The prover's log in a job's directory, of the job's last attempt.
const LOG: &str = "prover.log";

pub struct Zk {
    pub prover: ProverKind,
    pub out: PathBuf,
}

impl Zk {
    fn cache(&self) -> PathBuf {
        self.out.join("cache")
    }

    fn job(&self, title: &str) -> PathBuf {
        self.out.join("jobs").join(title)
    }

    /// The prover's log of the job `title`, from its last attempt.
    pub fn log(&self, title: &str) -> PathBuf {
        self.job(title).join(LOG)
    }

    /// Prove `request` as the enclave resolves it, with `peers` backing its peers' claims.
    /// `Ok(Err(_))` is the zk factor's refusal; `Err(_)` is a failure of the job itself, such as
    /// a prover that cannot start, which a negative case must not count as a refusal.
    pub fn prove(
        &self,
        light: &Light,
        title: &str,
        request: &AttestRequest,
        peers: &[ProvenNode],
        root: Mode,
        deadline: Duration,
    ) -> Result<Result<Proven, Refusal>> {
        let dir = self.job(title);
        fs::create_dir_all(&dir)?;
        fs::create_dir_all(self.cache())?;
        let job = Job {
            request: request.clone(),
            peers: peers.iter().map(|peer| peer.file.clone()).collect(),
            root,
            prover: self.prover,
            cache: self.cache(),
            report: dir.join("report.json"),
        };
        let started = Instant::now();
        let (status, report) = run(title, &dir, &job, deadline)?;
        let elapsed = started.elapsed();
        let log = self.log(title);
        let stopped = || stopped(status, deadline);
        let timed_out = status.is_none();
        let failed = status.is_none_or(|status| !status.success());
        let mut nodes = match proven(light, title, request, &report.nodes)? {
            Ok(nodes) => nodes,
            Err(refusal) => return Ok(Err(refusal)),
        };
        if nodes.len() < request.nodes.len() {
            ensure!(
                failed,
                "{title}: the job ended after {} of {} nodes; see {}",
                nodes.len(),
                request.nodes.len(),
                log.display()
            );
            return Ok(Err(Refusal::Stopped {
                node: nodes.len(),
                timed_out,
                how: stopped(),
            }));
        }
        if root == Mode::Groth16 {
            let index = request.nodes.len() - 1;
            let Some(entry) = &report.groth16 else {
                ensure!(
                    failed,
                    "{title}: the job ended without a Groth16 proof; see {}",
                    log.display()
                );
                return Ok(Err(Refusal::Stopped {
                    node: index,
                    timed_out,
                    how: format!("no Groth16 proof: {}", stopped()),
                }));
            };
            let groth16 = proven(light, title, request, std::slice::from_ref(entry))?;
            // The root's Groth16 proof in place of its compressed proof.
            match groth16.map(|mut proven| proven.pop()) {
                Ok(Some(node)) => nodes[index] = node,
                Ok(None) => bail!("{title}: no Groth16 proof"),
                Err(refusal) => return Ok(Err(refusal.at(index))),
            }
        }
        Ok(Ok(Proven {
            nodes,
            peers: peers.to_vec(),
            elapsed,
        }))
    }
}

/// Run `job` in `dir`, again while its prover does not start, up to three times.
fn run(
    title: &str,
    dir: &Path,
    job: &Job,
    deadline: Duration,
) -> Result<(Option<ExitStatus>, Report)> {
    if job.report.exists() {
        fs::remove_file(&job.report)?;
    }
    let job_path = dir.join("job.bin");
    fs::write(&job_path, bincode::serialize(job)?)?;
    let log = dir.join(LOG);
    let mut attempt = 1;
    loop {
        let status = run_process(&job_path, &log, deadline)?;
        let report: Report = match fs::read(&job.report) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(_) => Report::default(),
        };
        if report.ready {
            return Ok((status, report));
        }
        ensure!(
            attempt < 3,
            "{title}: the prover did not start ({}); see {}",
            stopped(status, deadline),
            log.display()
        );
        println!(
            "  {title}: the prover did not start ({}); again",
            stopped(status, deadline)
        );
        attempt += 1;
        std::thread::sleep(Duration::from_secs(5));
    }
}

/// The proofs of `entries`, the first nodes of `request` (or its root's Groth16 proof), each
/// checked by [`check`]; the zk factor's refusal at the first that has none or fails.
fn proven(
    light: &Light,
    title: &str,
    request: &AttestRequest,
    entries: &[NodeReport],
) -> Result<Result<Vec<ProvenNode>, Refusal>> {
    let mut nodes = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        // The root's Groth16 proof is checked alone; its program is the root's.
        let node = if entry.mode == Mode::Groth16 {
            request.nodes.len() - 1
        } else {
            index
        };
        let file = match &entry.result {
            Ok(file) => file,
            Err(error) => {
                return Ok(Err(Refusal::Prove {
                    node,
                    error: error.clone(),
                }));
            }
        };
        let elf = &request.programs[request.nodes[node].program as usize].0;
        match check(light, elf, file, entry)
            .with_context(|| format!("{title}: node {node}, {:?}", entry.mode))?
        {
            Ok(proven) => nodes.push(proven),
            Err(error) => return Ok(Err(Refusal::Verify { node, error })),
        }
    }
    Ok(Ok(nodes))
}

/// Run the job in `job` in a new process group, logging to `log`; `None` if it was killed at the
/// deadline. Returns once nothing of the group is left, such as the CUDA prover's server.
fn run_process(job: &Path, log: &Path, deadline: Duration) -> Result<Option<ExitStatus>> {
    let log = fs::File::create(log)?;
    let started = Instant::now();
    let mut child = Command::new(std::env::current_exe()?)
        .arg("prove-job")
        .arg(job)
        // SP1's logger in the job writes nothing unless `RUST_LOG` names a level, and the causes
        // that `Expected` looks for are the prover's errors.
        .env(
            "RUST_LOG",
            std::env::var_os("RUST_LOG").unwrap_or_else(|| "error".into()),
        )
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .process_group(0)
        .spawn()?;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }
        if started.elapsed() > deadline {
            kill_group(child.id());
            child.wait()?;
            break None;
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    kill_group(child.id());
    wait_for(|| group_processes(child.id()).is_empty());
    Ok(status)
}

/// Wait up to a minute for `done`.
fn wait_for(done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() && started.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// The names of the live processes in process group `group`, from `/proc`.
fn group_processes(group: u32) -> Vec<String> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| {
            // `pid (comm) state ppid pgrp ...`; the name may hold spaces and parentheses.
            let stat = fs::read_to_string(entry.ok()?.path().join("stat")).ok()?;
            let (name, rest) = stat.split_once(" (")?.1.rsplit_once(") ")?;
            let mut fields = rest.split(' ');
            let state = fields.next()?;
            let pgrp: u32 = fields.nth(1)?.parse().ok()?;
            (pgrp == group && state != "Z" && state != "X").then(|| name.to_owned())
        })
        .collect()
}

fn stopped(status: Option<ExitStatus>, deadline: Duration) -> String {
    match status {
        None => format!("killed at the deadline of {deadline:.0?}"),
        Some(status) => match status.signal() {
            Some(signal) => format!("the job process was killed by signal {signal}"),
            None => format!("the job process exited with {status}"),
        },
    }
}

/// Kill the process group that `prove` started its job in (the group's ID is the job's).
fn kill_group(id: u32) {
    // `kill` reports a group that has already exited; there is nothing left to do then.
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{id}")])
        .stderr(Stdio::null())
        .status();
}

/// A node's proof, checked against SP1's own setup and verifier. `Ok(Err(_))` is SP1's
/// verifier's rejection.
fn check(
    light: &Light,
    elf: &[u8],
    file: &ProofFile,
    entry: &NodeReport,
) -> Result<Result<ProvenNode, String>> {
    let proof = SP1ProofWithPublicValues::load(&file.proof)?;
    let vk = light.vk(elf)?;
    let proved: SP1VerifyingKey = bincode::deserialize(&fs::read(&file.vk)?)?;
    ensure!(
        proved.bytes32() == vk.bytes32(),
        "the prover's verifying key {} is not SP1's setup's {}",
        proved.bytes32(),
        vk.bytes32()
    );
    if let Err(error) = light.verify(&proof, &vk) {
        return Ok(Err(error.to_string()));
    }
    let program_vkey =
        ProgramVKey::from_words(vk.hash_u32()).context("a verifying key's digest packs")?;
    Ok(Ok(ProvenNode {
        file: file.clone(),
        claim_digest: claim_digest(
            program_vkey,
            public_values_digest(proof.public_values.as_slice()),
        ),
        proof,
        program_vkey,
        mode: entry.mode,
        cached: entry.cached,
        elapsed: Duration::from_millis(entry.elapsed_ms),
    }))
}

/// What a node's proof proves: its program, inputs and mode, and what backs each child.
fn cache_key(elf: &[u8], stdin: &[ByteBuf], children: &[[u8; 32]], mode: Mode) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"zkvm-tee-sp1-difftest proof v1");
    hash.update(Sha256::digest(elf));
    hash.update((stdin.len() as u64).to_le_bytes());
    for buffer in stdin {
        hash.update((buffer.len() as u64).to_le_bytes());
        hash.update(buffer);
    }
    hash.update((children.len() as u64).to_le_bytes());
    for child in children {
        hash.update(child);
    }
    hash.update(match mode {
        Mode::Compressed => b"compressed".as_slice(),
        Mode::Groth16 => b"groth16".as_slice(),
    });
    hash.finalize().into()
}

/// The `prove-job` command: run the job in `path`, writing its report as it goes.
pub fn run_job(path: &Path) -> Result<()> {
    let job: Job = bincode::deserialize(&fs::read(path)?)?;
    sp1_sdk::utils::setup_logger();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        // The prover, and with it the CUDA server, is dropped before a Groth16 root is wrapped.
        let (mut report, root) = match job.prover {
            ProverKind::Cpu => {
                prove_nodes(&ProverClient::builder().cpu().build().await, &job).await?
            }
            ProverKind::Cuda => {
                prove_nodes(&ProverClient::builder().cuda().build().await, &job).await?
            }
        };
        let Some((root, key)) = root.filter(|_| job.root == Mode::Groth16) else {
            return Ok(());
        };
        wait_for(|| {
            !group_processes(std::process::id())
                .iter()
                .any(|name| name == "sp1-gpu-server")
        });
        let file = ProofFile {
            proof: job.cache.join(format!("{}.proof", hex::encode(key))),
            vk: job.cache.join(format!("{}.vk", hex::encode(key))),
        };
        let started = Instant::now();
        let cached = file.proof.is_file() && file.vk.is_file();
        let result = if cached {
            Ok(file)
        } else {
            crate::wrap::groth16(&root, file).await?
        };
        eprintln!(
            "zkvm-tee-sp1-difftest: root: Groth16, cached {cached}, proven {}",
            result.is_ok()
        );
        report.groth16 = Some(NodeReport {
            mode: Mode::Groth16,
            cached,
            elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            result,
        });
        write_report(&job.report, &report)
    })
}

fn write_report(path: &Path, report: &Report) -> Result<()> {
    let partial = path.with_extension("partial");
    fs::write(&partial, serde_json::to_vec_pretty(report)?)?;
    Ok(fs::rename(partial, path)?)
}

/// Prove every node compressed. Returns the report and, if every node was proven, the root's
/// proof with the cache key of its Groth16 proof.
async fn prove_nodes<P: Prover>(
    client: &P,
    job: &Job,
) -> Result<(Report, Option<(ProofFile, [u8; 32])>)> {
    let mut keys = Vec::new();
    for program in &job.request.programs {
        let pk = client
            .setup(Elf::Dynamic(program.0.clone().into()))
            .await
            .map_err(|error| anyhow!("setup: {error}"))?;
        keys.push(pk);
    }
    let mut report = Report {
        ready: true,
        ..Report::default()
    };
    write_report(&job.report, &report)?;

    let peers = job
        .peers
        .iter()
        .map(|file| Ok((Sha256::digest(fs::read(&file.proof)?).into(), file.clone())))
        .collect::<Result<Vec<([u8; 32], ProofFile)>>>()?;
    let mut done: Vec<([u8; 32], ProofFile)> = Vec::new();
    let mut groth16 = None;
    for (index, node) in job.request.nodes.iter().enumerate() {
        let mode = Mode::Compressed;
        let children: Vec<&([u8; 32], ProofFile)> = node
            .children
            .iter()
            .map(|child| match *child {
                ChildRef::Node(j) => &done[j as usize],
                ChildRef::Peer(k) => &peers[k as usize],
            })
            .collect();
        let child_keys: Vec<[u8; 32]> = children.iter().map(|(key, _)| *key).collect();
        let elf = &job.request.programs[node.program as usize].0;
        let key = cache_key(elf, &node.stdin, &child_keys, mode);
        groth16 = Some(cache_key(elf, &node.stdin, &child_keys, Mode::Groth16));
        let file = ProofFile {
            proof: job.cache.join(format!("{}.proof", hex::encode(key))),
            vk: job.cache.join(format!("{}.vk", hex::encode(key))),
        };
        let started = Instant::now();
        let cached = file.proof.is_file() && file.vk.is_file();
        let result = if cached {
            Ok(file)
        } else {
            let files: Vec<&ProofFile> = children.iter().map(|(_, file)| file).collect();
            prove_node(
                client,
                &keys[node.program as usize],
                node,
                &files,
                mode,
                file,
            )
            .await?
        };
        eprintln!(
            "zkvm-tee-sp1-difftest: node {index}: {mode:?}, cached {cached}, proven {}",
            result.is_ok()
        );
        report.nodes.push(NodeReport {
            mode,
            cached,
            elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            result: result.clone(),
        });
        write_report(&job.report, &report)?;
        match result {
            Ok(file) => done.push((key, file)),
            Err(_) => return Ok((report, None)),
        }
    }
    let root = done.pop().map(|(_, file)| file);
    Ok((report, root.zip(groth16)))
}

/// Prove one node with its children's proofs as deferred proofs, in order. `Ok(Err(_))` is the
/// prover's error.
async fn prove_node<P: Prover>(
    client: &P,
    pk: &P::ProvingKey,
    node: &Node,
    children: &[&ProofFile],
    mode: Mode,
    file: ProofFile,
) -> Result<Result<ProofFile, String>> {
    let mut stdin = SP1Stdin::new();
    for buffer in &node.stdin {
        stdin.write_slice(buffer);
    }
    for child in children {
        let proof = SP1ProofWithPublicValues::load(&child.proof)?;
        let vk: SP1VerifyingKey = bincode::deserialize(&fs::read(&child.vk)?)?;
        let SP1Proof::Compressed(reduce) = proof.proof else {
            bail!("a child's proof is not compressed");
        };
        stdin.write_proof(*reduce, vk.vk);
    }
    ensure!(mode == Mode::Compressed, "nodes are proven compressed");
    let proof = match client.prove(pk, stdin).mode(SP1ProofMode::Compressed).await {
        Ok(proof) => proof,
        Err(error) => return Ok(Err(error.to_string())),
    };
    // Into the cache only once complete: a job killed while saving leaves no entry.
    let partial = file.proof.with_extension("partial");
    proof.save(&partial)?;
    fs::write(&file.vk, bincode::serialize(pk.verifying_key())?)?;
    fs::rename(&partial, &file.proof)?;
    Ok(Ok(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The error that SP1's CUDA client returns when the server's task for a proof failed.
    const NOT_FOUND: &str =
        "CudaClientError: The server returned an internal error \n artifact not found";

    /// A prover's log in which an assertion of the recursion program fails, colored as SP1's
    /// logger writes it.
    const ASSERTION: &str = "Running sp1-gpu-server 6.10.0 with device 0\n\
        \x1b[2m2026-11-19T08:35:55.061449Z\x1b[0m \x1b[31mERROR\x1b[0m \
        \x1b[2msp1_prover::worker::node::full::init\x1b[0m\x1b[2m:\x1b[0m task failed with fatal \
        error: attempted to perform base field division 1768063862/0\n\
        \tin instruction BaseAluInstr {\n";

    /// A prover's log in which a shard's proof fails the constraint check on every try.
    const CONSTRAINTS: &str = "Running sp1-gpu-server 6.10.0 with device 0\n\
        ERROR sp1_prover::worker::node::full::init: task failed with retryable error: shard \
        verification failed: invalid shard proof: constraints check failed: inconsistency of \
        proof with evaluation claim\n\
        ERROR sp1_prover::worker::node::full::init: task TaskId(\"local_worker_01\") exhausted its \
        retry budget, failing it\n";

    fn prove(error: &str) -> Refusal {
        Refusal::Prove {
            node: 0,
            error: error.into(),
        }
    }

    fn stopped(timed_out: bool) -> Refusal {
        Refusal::Stopped {
            node: 0,
            timed_out,
            how: String::new(),
        }
    }

    #[test]
    fn verifier_refusal_requires_matching_verifier_error() {
        let exit_code = Expected::Verifier("Unexpected exit code: 1");
        let verify = |error: &str| Refusal::Verify {
            node: 0,
            error: error.into(),
        };
        assert_eq!(
            exit_code.cause(&verify("Unexpected exit code: 1"), ""),
            Some("Unexpected exit code: 1")
        );
        assert_eq!(exit_code.cause(&verify("Invalid public values"), ""), None);
        assert_eq!(exit_code.cause(&prove("Unexpected exit code: 1"), ""), None);
    }

    #[test]
    fn assertion_failure_requires_logged_division_by_zero() {
        assert_eq!(
            Expected::Assertion.cause(&prove(NOT_FOUND), ASSERTION),
            Some("fatal error: attempted to perform base field division 1768063862/0")
        );
        // The server's internal error, or one that the log does not explain, is no refusal.
        let internal = "CudaClientError: The server returned an internal error \n connection reset";
        assert_eq!(Expected::Assertion.cause(&prove(internal), ASSERTION), None);
        let started = "Running sp1-gpu-server 6.10.0 with device 0\n";
        assert_eq!(Expected::Assertion.cause(&prove(NOT_FOUND), started), None);
        assert_eq!(Expected::Assertion.cause(&stopped(true), ASSERTION), None);
    }

    #[test]
    fn constraint_failure_requires_timeout_and_matching_log() {
        assert_eq!(
            Expected::Constraints.cause(&stopped(true), CONSTRAINTS),
            Some(
                "invalid shard proof: constraints check failed: inconsistency of proof with \
                 evaluation claim"
            )
        );
        // A job that ended by itself, or a deadline that the log does not explain, is no refusal.
        assert_eq!(
            Expected::Constraints.cause(&stopped(false), CONSTRAINTS),
            None
        );
        let started = "Running sp1-gpu-server 6.10.0 with device 0\n";
        assert_eq!(Expected::Constraints.cause(&stopped(true), started), None);
        let retried = CONSTRAINTS.lines().take(2).collect::<Vec<_>>().join("\n");
        assert_eq!(Expected::Constraints.cause(&stopped(true), &retried), None);
        assert_eq!(
            Expected::Constraints.cause(&prove(NOT_FOUND), CONSTRAINTS),
            None
        );
    }
}
