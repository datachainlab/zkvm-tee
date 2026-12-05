//! Each execution in a new, confined process: the [`Worker`] client, for any zkVM.
//!
//! The `runtime` feature adds the worker's `run` entry point and its confinement.
//!
//! The coordinator keeps the key, the checks and the signature; a worker only runs the executor
//! on one job. It confines itself before it reads the job, so the Guest arrives after the
//! confinement. A worker taken over through an executor flaw can still lie about
//! its own execution, but it holds no key and sees no other execution.
//!
//! What a job is, and what the worker answers, is the zkVM's: its crate defines both and the
//! executor that turns one into the other (for RISC Zero, `zkvm-tee-risc0-exec`).
use serde::{Serialize, de::DeserializeOwned};
#[cfg(feature = "runtime")]
use std::process::ExitCode;
use std::{
    io,
    path::PathBuf,
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc::{self, RecvTimeoutError},
    thread::{self, JoinHandle},
    time::Duration,
};
use zkvm_tee_protocol::{DEFAULT_MAX_FRAME, read_frame, write_frame};

#[cfg(feature = "runtime")]
mod confine;

#[cfg(feature = "runtime")]
pub use confine::confine;

#[cfg(all(test, feature = "runtime", target_os = "linux"))]
mod tests;

/// Limits a worker sets on itself before it reads its job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Confinement {
    /// `RLIMIT_CPU`, in seconds.
    pub cpu_seconds: u64,
    /// `RLIMIT_DATA`, the heap and private writable mappings, in bytes, if the request sets
    /// one for the execution. Without it the worker may use the RAM the enclave has free: the
    /// host sizes the enclave and the requests it sends at once (`docs/NITRO.md`, "Worker
    /// memory").
    pub data_bytes: Option<u64>,
}

impl Confinement {
    fn args(self) -> Vec<String> {
        let mut args = vec!["--cpu-seconds".into(), self.cpu_seconds.to_string()];
        if let Some(bytes) = self.data_bytes {
            args.extend(["--data-bytes".into(), bytes.to_string()]);
        }
        args
    }

    #[cfg(feature = "runtime")]
    fn parse(args: &[String]) -> Option<Self> {
        let (cpu, data) = match args {
            [cpu_flag, cpu] if cpu_flag == "--cpu-seconds" => (cpu, None),
            [cpu_flag, cpu, data_flag, data]
                if cpu_flag == "--cpu-seconds" && data_flag == "--data-bytes" =>
            {
                (cpu, Some(data))
            }
            _ => return None,
        };
        Some(Self {
            cpu_seconds: cpu.parse().ok()?,
            data_bytes: data.map(|bytes| bytes.parse()).transpose().ok()?,
        })
    }
}

/// What a worker sends back: the executor's outcome, or its error.
type Outcome<O> = Result<O, String>;

/// Owns a child from spawn until it is reaped, including during an unwind. IPC threads must
/// finish before the caller releases the execution's resources. Abort and SIGKILL do not run
/// destructors.
struct Process {
    child: Child,
    writer: Option<JoinHandle<()>>,
    reader: Option<JoinHandle<()>>,
    reaped: bool,
}

impl Process {
    fn new(child: Child) -> Self {
        Self {
            child,
            writer: None,
            reader: None,
            reaped: false,
        }
    }

    fn finish(&mut self) -> io::Result<ExitStatus> {
        if !self.reaped {
            let _ = self.child.kill();
        }
        // Child::wait caches the status once reaped. Keep cleanup armed if waiting fails.
        let status = self.child.wait();
        self.reaped = status.is_ok();
        // Killing the worker closes its pipes, including when only one thread was started.
        for handle in [&mut self.writer, &mut self.reader] {
            if let Some(handle) = handle.take() {
                let _ = handle.join();
            }
        }
        status
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// A private injection point for thread-creation failures; production always uses Builder.
trait Spawn {
    fn spawn<F>(&mut self, name: &'static str, task: F) -> io::Result<JoinHandle<()>>
    where
        F: FnOnce() + Send + 'static;
}

struct Threads;

impl Spawn for Threads {
    fn spawn<F>(&mut self, name: &'static str, task: F) -> io::Result<JoinHandle<()>>
    where
        F: FnOnce() + Send + 'static,
    {
        thread::Builder::new().name(name.into()).spawn(task)
    }
}

/// Runs each execution in a new process of the worker binary, whose `main` calls `run`.
///
/// The process gets an empty environment, pipes for stdin and stdout, and no stderr. Past the
/// deadline it is killed; it is killed after its outcome in any case. Errors and unwinding also
/// kill and reap the child and join every IPC thread that was started.
#[derive(Clone, Debug)]
pub struct Worker {
    binary: PathBuf,
    cpu_seconds: u64,
    timeout: Duration,
}

impl Worker {
    /// A worker with 300 s of CPU and of wall-clock time per execution.
    #[must_use]
    pub fn new(binary: impl Into<PathBuf>) -> Self {
        Self::with_limits(binary, 300, Duration::from_secs(300))
    }

    /// `cpu_seconds` is each execution's `RLIMIT_CPU`, and `timeout` the maximum wait for an
    /// outcome once the IPC threads are started.
    #[must_use]
    pub fn with_limits(binary: impl Into<PathBuf>, cpu_seconds: u64, timeout: Duration) -> Self {
        Self {
            binary: binary.into(),
            cpu_seconds,
            timeout,
        }
    }
}

impl Worker {
    /// Execute `job` in a new process of the worker binary and return its outcome, which the
    /// caller must not trust further than the executor. `data_bytes` is the execution's
    /// `RLIMIT_DATA`, if it has one ([`Confinement::data_bytes`]).
    /// # Errors
    /// The worker did not start, ended without an outcome or ran past its deadline, or the
    /// executor failed; the message says which.
    pub fn run_job<J, O>(&self, job: J, data_bytes: Option<u64>) -> Result<O, String>
    where
        J: Serialize + Send + 'static,
        O: DeserializeOwned + Send + 'static,
    {
        let confinement = Confinement {
            cpu_seconds: self.cpu_seconds,
            data_bytes,
        };
        let child = Command::new(&self.binary)
            .args(confinement.args())
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| {
                format!("cannot start the worker {}: {error}", self.binary.display())
            })?;
        exchange(Process::new(child), job, self.timeout, &mut Threads)
    }
}

fn exchange<J, O>(
    mut process: Process,
    job: J,
    timeout: Duration,
    threads: &mut impl Spawn,
) -> Result<O, String>
where
    J: Serialize + Send + 'static,
    O: DeserializeOwned + Send + 'static,
{
    let (Some(mut stdin), Some(mut stdout)) =
        (process.child.stdin.take(), process.child.stdout.take())
    else {
        return Err("the worker has no pipes".into());
    };
    // The job is written and the outcome read on their own threads, so the deadline also
    // covers a worker that stops reading or never answers.
    let (sender, receiver) = mpsc::channel();
    process.writer = Some(
        threads
            .spawn("worker-write", move || {
                let _ = write_frame(&mut stdin, &job, DEFAULT_MAX_FRAME);
            })
            .map_err(|error| format!("cannot start the worker writer: {error}"))?,
    );
    process.reader = Some(
        threads
            .spawn("worker-read", move || {
                let _ = sender.send(read_frame::<_, Outcome<O>>(&mut stdout, DEFAULT_MAX_FRAME));
            })
            .map_err(|error| format!("cannot start the worker reader: {error}"))?,
    );
    let outcome = receiver.recv_timeout(timeout);
    let status = process
        .finish()
        .map_or_else(|error| error.to_string(), |status| status.to_string());
    match outcome {
        Ok(Ok(Some(outcome))) => outcome,
        Ok(Ok(None)) | Err(RecvTimeoutError::Disconnected) => {
            Err(format!("the worker ended without an outcome ({status})"))
        }
        Ok(Err(error)) => Err(format!(
            "the worker ended without an outcome ({status}): {error}"
        )),
        Err(RecvTimeoutError::Timeout) => Err(format!(
            "the worker ran past its {} s deadline and was killed",
            timeout.as_secs_f64()
        )),
    }
}

/// The worker binary's `main`. `args` follow the program name, as [`Worker`] passes them.
///
/// The process marks itself for the OOM killer, confines itself, reads one job from stdin,
/// executes it with `execute` and writes the outcome to stdout. Any exit code other than success
/// means no outcome was written: 2 for bad arguments, 3 when marking itself for the OOM killer or
/// confining itself failed, 4 for an unreadable job and 5 when the outcome could not be written.
#[cfg(feature = "runtime")]
pub fn run<J, O>(args: &[String], execute: impl FnOnce(J) -> Result<O, String>) -> ExitCode
where
    J: DeserializeOwned,
    O: Serialize,
{
    let Some(confinement) = Confinement::parse(args) else {
        return ExitCode::from(2);
    };
    if confine::prefer_for_oom_killer().is_err() || confine(confinement).is_err() {
        return ExitCode::from(3);
    }
    let Ok(Some(job)) = read_frame::<_, J>(&mut io::stdin().lock(), DEFAULT_MAX_FRAME) else {
        return ExitCode::from(4);
    };
    let outcome: Outcome<O> = execute(job);
    if write_frame(&mut io::stdout().lock(), &outcome, DEFAULT_MAX_FRAME).is_err() {
        return ExitCode::from(5);
    }
    ExitCode::SUCCESS
}
