use super::*;
use rustix::{
    io::Errno,
    process::{Pid, Signal, WaitOptions, kill_process, waitpid},
};
use std::{
    fmt::Write,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

struct FailingThreads {
    at: usize,
    panic: bool,
    calls: usize,
    completed: Arc<AtomicUsize>,
}

impl FailingThreads {
    fn new(at: usize, panic: bool) -> Self {
        Self {
            at,
            panic,
            calls: 0,
            completed: Arc::default(),
        }
    }
}

impl Spawn for FailingThreads {
    fn spawn<F>(&mut self, name: &'static str, task: F) -> io::Result<JoinHandle<()>>
    where
        F: FnOnce() + Send + 'static,
    {
        self.calls += 1;
        if self.calls == self.at {
            assert!(!self.panic, "injected thread-creation panic");
            return Err(io::Error::other("injected thread-creation failure"));
        }
        let completed = Arc::clone(&self.completed);
        let (started, waiting) = mpsc::channel();
        let handle = Threads.spawn(name, move || {
            started.send(()).unwrap();
            task();
            completed.fetch_add(1, Ordering::SeqCst);
        })?;
        waiting.recv_timeout(Duration::from_secs(5)).unwrap();
        Ok(handle)
    }
}

/// Larger than a pipe buffer. The sleeping child never reads its stdin.
fn job() -> Vec<u8> {
    vec![0; 1 << 20]
}

/// What these workers answer, if they answer.
type Answer = Result<(), String>;

fn child(command: &mut Command) -> (Process, Pid) {
    let process = Process::new(
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let pid = Pid::from_raw(i32::try_from(process.child.id()).unwrap()).unwrap();
    (process, pid)
}

fn sleeping_child() -> (Process, Pid) {
    // Bound the lifetime even if a regression bypasses cleanup.
    child(Command::new("/bin/sleep").arg("10"))
}

fn assert_reaped(pid: Pid) {
    let result = waitpid(Some(pid), WaitOptions::NOHANG);
    if matches!(result, Ok(None)) {
        // Do not leave a live child behind when this regression test fails.
        let _ = kill_process(pid, Signal::KILL);
        let _ = waitpid(Some(pid), WaitOptions::empty());
    }
    assert!(
        matches!(result, Err(Errno::CHILD)),
        "worker was not already reaped: {result:?}"
    );
}

fn next_exchange_works(threads: &mut FailingThreads) {
    // A well-formed worker error proves a subsequent exchange reaches the response path.
    // Guest execution success is covered separately by the worker integration tests.
    let expected: Outcome<()> = Err("worker response".into());
    let mut frame = Vec::new();
    write_frame(&mut frame, &expected, DEFAULT_MAX_FRAME).unwrap();
    let mut escaped = String::new();
    for byte in frame {
        write!(escaped, "\\{byte:03o}").unwrap();
    }
    let (process, pid) = child(Command::new("/usr/bin/printf").arg(escaped));
    let answer: Answer = exchange(process, job(), Duration::from_secs(5), threads);
    assert_reaped(pid);
    assert_eq!(answer.unwrap_err(), "worker response");
}

#[test]
fn thread_creation_errors_reap_the_worker_and_join_started_threads() {
    for at in [1, 2] {
        let (process, pid) = sleeping_child();
        let mut threads = FailingThreads::new(at, false);
        let answer: Answer = exchange(process, job(), Duration::from_secs(5), &mut threads);
        assert_reaped(pid);
        assert!(
            answer
                .unwrap_err()
                .contains("injected thread-creation failure")
        );
        assert_eq!(threads.completed.load(Ordering::SeqCst), at - 1);
        next_exchange_works(&mut threads);
        assert_eq!(threads.completed.load(Ordering::SeqCst), at + 1);
    }
}

#[test]
fn unwinding_reaps_the_worker_and_joins_started_threads() {
    for at in [1, 2] {
        let (process, pid) = sleeping_child();
        let mut threads = FailingThreads::new(at, true);
        let result = catch_unwind(AssertUnwindSafe(|| -> Answer {
            exchange(process, job(), Duration::from_secs(5), &mut threads)
        }));
        assert_reaped(pid);
        assert!(result.is_err());
        assert_eq!(threads.completed.load(Ordering::SeqCst), at - 1);
        next_exchange_works(&mut threads);
        assert_eq!(threads.completed.load(Ordering::SeqCst), at + 1);
    }
}

#[test]
fn a_timeout_reaps_the_worker_and_joins_both_threads() {
    let (process, pid) = sleeping_child();
    let mut threads = FailingThreads::new(0, false);
    let answer: Answer = exchange(process, job(), Duration::from_millis(20), &mut threads);
    assert_reaped(pid);
    assert!(answer.unwrap_err().contains("deadline"));
    assert_eq!(threads.completed.load(Ordering::SeqCst), 2);
    next_exchange_works(&mut threads);
    assert_eq!(threads.completed.load(Ordering::SeqCst), 4);
}

#[test]
fn anything_but_a_worker_outcome_is_an_error() {
    for (binary, expected) in [
        // Echo prints its confinement arguments instead of a frame; false sends no output.
        ("/bin/echo", "without an outcome"),
        ("/bin/false", "without an outcome"),
        ("/nonexistent/worker", "cannot start the worker"),
    ] {
        let answer: Result<u8, String> = Worker::new(binary).run_job(1_u8, None);
        let error = answer.unwrap_err();
        assert!(error.contains(expected), "{binary}: {error}");
    }
}

#[test]
fn the_confinement_reaches_the_worker_through_its_arguments() {
    for confinement in [
        Confinement {
            cpu_seconds: 300,
            data_bytes: None,
        },
        Confinement {
            cpu_seconds: 1,
            data_bytes: Some(64 << 20),
        },
    ] {
        assert_eq!(Confinement::parse(&confinement.args()), Some(confinement));
    }
    let args = |args: &[&str]| args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
    for wrong in [
        args(&[]),
        args(&["--cpu-seconds"]),
        args(&["--cpu-seconds", "x"]),
        args(&["--data-bytes", "1", "--cpu-seconds", "1"]),
        args(&["--cpu-seconds", "1", "--data-bytes", "x"]),
        args(&["--cpu-seconds", "1", "--memory-bytes", "1"]),
        args(&["--cpu-seconds", "1", "--data-bytes"]),
    ] {
        assert_eq!(Confinement::parse(&wrong), None, "{wrong:?}");
    }
}
