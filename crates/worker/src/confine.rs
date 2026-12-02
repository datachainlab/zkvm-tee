//! Linux confinement of a worker: resource limits and seccomp filters. Nitro enclaves and TDX
//! or SEV-SNP guests all run Linux.
use crate::Confinement;
use std::io;

/// Mark the calling process for the kernel's OOM killer, which, when the machine's RAM runs out,
/// ends a marked process before any unmarked one, the coordinator among them, whatever their
/// sizes, and of marked processes the largest first (`oom_score_adj` 1000). A worker calls this
/// before it confines itself, while it can open a file.
/// # Errors
/// The score could not be set; the worker must not go on.
#[cfg(target_os = "linux")]
pub fn prefer_for_oom_killer() -> io::Result<()> {
    std::fs::write("/proc/self/oom_score_adj", "1000")
}

/// Confine the calling process for good. A worker calls this before it reads its job, while it
/// has a single thread, so later threads inherit the filters.
///
/// - Limits: `confinement`'s CPU time and data size, if it has one; no file growth, no core
///   dump, no file descriptor beyond stdin, stdout and stderr.
/// - Seccomp kills the process on any system call but the few the executor makes once confined:
///   no file, socket, process, signal to another process or executable memory. The executor
///   needs threads (a segment thread per execution), so `clone` is allowed for threads only.
///   It reads the wall clock and the monotonic clock, so `clock_gettime` is allowed for those
///   two only.
/// # Errors
/// A limit or a filter could not be set; the worker must not go on.
#[cfg(target_os = "linux")]
pub fn confine(confinement: Confinement) -> io::Result<()> {
    use rustix::process::{Resource, Rlimit, setrlimit};
    use seccompiler::{BpfProgram, SeccompAction, SeccompFilter, TargetArch};

    let data = confinement.data_bytes.map(|bytes| (Resource::Data, bytes));
    for (resource, limit) in [
        (Resource::Cpu, confinement.cpu_seconds),
        (Resource::Fsize, 0),
        (Resource::Core, 0),
        (Resource::Nofile, 3),
    ]
    .into_iter()
    .chain(data)
    {
        setrlimit(
            resource,
            Rlimit {
                current: Some(limit),
                maximum: Some(limit),
            },
        )?;
    }
    let arch = TargetArch::try_from(std::env::consts::ARCH).map_err(io::Error::other)?;
    // `clone3` passes its flags behind a pointer, which a filter cannot read. It fails with
    // ENOSYS instead, and glibc falls back to `clone`, whose flags the allowlist checks. The
    // allowlist itself lets `clone3` through: the stricter result of the two filters applies.
    let no_clone3 = SeccompFilter::new(
        [(libc::SYS_clone3, Vec::new())].into(),
        SeccompAction::Allow,
        SeccompAction::Errno(libc::ENOSYS.unsigned_abs()),
        arch,
    );
    let allowlist = SeccompFilter::new(
        rules()?,
        SeccompAction::KillProcess,
        SeccompAction::Allow,
        arch,
    );
    for filter in [no_clone3, allowlist] {
        let filter: BpfProgram = filter
            .and_then(TryInto::try_into)
            .map_err(io::Error::other)?;
        seccompiler::apply_filter(&filter).map_err(io::Error::other)?;
    }
    Ok(())
}

/// The system calls a confined worker makes, found by tracing it on the test Guests and on an
/// application's Guests: reading the job, allocating, the executor's segment thread, writing the
/// outcome and exiting. Mappings never become executable, `clone` only makes threads, and
/// `tgkill` only reaches this process, so that `abort` (on an allocation failure) ends it with
/// `SIGABRT`.
///
/// The executor reads the wall clock and the monotonic clock. The vDSO answers those two
/// without a system call where it can read the kernel's clock, and makes the call where it
/// cannot. Only the two are allowed: a worker runs on either kind of kernel clock, and the
/// call tells it no other clock, such as the CPU time of another process.
#[cfg(target_os = "linux")]
fn rules() -> io::Result<std::collections::BTreeMap<i64, Vec<seccompiler::SeccompRule>>> {
    use seccompiler::{SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompRule};

    let rule = |arg, op, value| {
        SeccompCondition::new(arg, SeccompCmpArgLen::Dword, op, value)
            .and_then(|condition| SeccompRule::new(vec![condition]))
            .map_err(io::Error::other)
    };
    let flags = |arg, mask: libc::c_int, value: libc::c_int| {
        rule(
            arg,
            SeccompCmpOp::MaskedEq(mask.unsigned_abs().into()),
            value.unsigned_abs().into(),
        )
    };
    // `prot` is the third argument of both `mmap` and `mprotect`.
    let not_executable = flags(2, libc::PROT_EXEC, 0)?;
    let thread = flags(0, libc::CLONE_THREAD, libc::CLONE_THREAD)?;
    let this_process = rule(0, SeccompCmpOp::Eq, std::process::id().into())?;
    let clock = |clock: libc::clockid_t| rule(0, SeccompCmpOp::Eq, clock.unsigned_abs().into());
    let mut rules: std::collections::BTreeMap<_, _> = [
        libc::SYS_read,
        libc::SYS_write,
        libc::SYS_brk,
        libc::SYS_munmap,
        libc::SYS_mremap,
        libc::SYS_madvise,
        libc::SYS_futex,
        libc::SYS_getrandom,
        libc::SYS_clone3,
        libc::SYS_rseq,
        libc::SYS_set_robust_list,
        libc::SYS_getpid,
        libc::SYS_gettid,
        libc::SYS_sched_getaffinity,
        libc::SYS_sigaltstack,
        libc::SYS_rt_sigaction,
        libc::SYS_rt_sigprocmask,
        libc::SYS_rt_sigreturn,
        libc::SYS_exit,
        libc::SYS_exit_group,
    ]
    .into_iter()
    .map(|call| (call, Vec::new()))
    .collect();
    rules.insert(libc::SYS_mmap, vec![not_executable.clone()]);
    rules.insert(libc::SYS_mprotect, vec![not_executable]);
    rules.insert(libc::SYS_clone, vec![thread]);
    rules.insert(libc::SYS_tgkill, vec![this_process]);
    rules.insert(
        libc::SYS_clock_gettime,
        vec![clock(libc::CLOCK_REALTIME)?, clock(libc::CLOCK_MONOTONIC)?],
    );
    Ok(rules)
}

/// # Errors
/// Always: marking a process for the OOM killer needs Linux.
#[cfg(not(target_os = "linux"))]
pub fn prefer_for_oom_killer() -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "marking a process for the OOM killer needs Linux",
    ))
}

/// # Errors
/// Always: confinement needs Linux.
#[cfg(not(target_os = "linux"))]
pub fn confine(_: Confinement) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "worker confinement needs Linux",
    ))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use rustix::time::{ClockId, clock_gettime};
    use seccompiler::{
        BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
        SeccompRule, TargetArch,
    };
    use std::{
        collections::BTreeMap,
        os::unix::process::ExitStatusExt,
        process::{Command, Stdio},
        thread,
    };

    const CALL: &str = "ZKVM_TEE_CONFINED_CALL";

    /// A filter of a test's own, which answers `action` to `calls` and allows every other call.
    fn answer(calls: BTreeMap<i64, Vec<SeccompRule>>, action: SeccompAction) {
        let arch = TargetArch::try_from(std::env::consts::ARCH).unwrap();
        let filter: BpfProgram = SeccompFilter::new(calls, SeccompAction::Allow, action, arch)
            .unwrap()
            .try_into()
            .unwrap();
        seccompiler::apply_filter(&filter).unwrap();
    }

    /// Makes rustix read every clock by system call, as a process does where the vDSO cannot
    /// read the kernel's clock. Where it can, the vDSO answers the wall and the monotonic clock
    /// itself, and such a read does not meet the worker's filter. rustix asks the vDSO only
    /// where it finds one, in the auxiliary vector, which it reads with `prctl` or from a file.
    fn clocks_by_system_call() {
        const PR_GET_AUXV: u32 = 0x4155_5856;
        #[cfg(target_arch = "x86_64")]
        const OPEN: [i64; 2] = [libc::SYS_open, libc::SYS_openat];
        #[cfg(not(target_arch = "x86_64"))]
        const OPEN: [i64; 1] = [libc::SYS_openat];
        let auxv = SeccompCondition::new(
            0,
            SeccompCmpArgLen::Dword,
            SeccompCmpOp::Eq,
            PR_GET_AUXV.into(),
        )
        .and_then(|condition| SeccompRule::new(vec![condition]))
        .unwrap();
        let calls = OPEN
            .into_iter()
            .map(|call| (call, Vec::new()))
            .chain([(libc::SYS_prctl, vec![auxv])])
            .collect();
        answer(calls, SeccompAction::Errno(libc::EPERM.unsigned_abs()));
        // rustix looks for the vDSO at its first read.
        let _ = clock_gettime(ClockId::Monotonic);
    }

    /// Confines this test process, makes one call and exits before the test harness goes on.
    /// Runs only as the child of the tests below.
    #[test]
    fn confined_call() {
        let Some(call) = std::env::var_os(CALL) else {
            return;
        };
        let call = call.to_str().unwrap();
        // Before the filter, which refuses `getppid` too: the call it stops must be the one tested.
        let parent = i32::try_from(std::os::unix::process::parent_id()).unwrap();
        if call.ends_with("clock") {
            clocks_by_system_call();
        }
        if call == "wait" {
            prefer_for_oom_killer().unwrap();
        }
        if call == "any-clock" {
            // The clock tests' control: no confinement, and a filter that refuses the call
            // whatever the clock.
            answer(
                BTreeMap::from([(libc::SYS_clock_gettime, Vec::new())]),
                SeccompAction::KillProcess,
            );
        } else {
            confine(Confinement {
                cpu_seconds: 30,
                data_bytes: (call == "limited").then_some(64 << 20),
            })
            .unwrap();
        }
        let allocate = |bytes: usize| {
            let bytes = std::hint::black_box(bytes);
            std::hint::black_box(Vec::<u8>::with_capacity(bytes)).capacity() >= bytes
        };
        let made = match call {
            "thread" => thread::scope(|scope| scope.spawn(|| true).join().unwrap()),
            "open" => std::fs::File::open("/etc/hostname").is_ok(),
            "socket" => std::net::TcpListener::bind("127.0.0.1:0").is_ok(),
            "process" => Command::new("/bin/true").status().is_ok(),
            // More than any address space holds: the mapping fails, and Rust aborts.
            "huge" => allocate(1 << 50),
            // 128 MiB, beyond a data limit of 64 MiB, or with no data limit.
            "limited" | "unlimited" => allocate(128 << 20),
            // Signal 0 only tests whether the parent exists.
            "signal" => {
                rustix::process::test_kill_process(rustix::process::Pid::from_raw(parent).unwrap())
                    .is_ok()
            }
            // System calls, after `clocks_by_system_call`: the two clocks that the worker's
            // filter allows, and one that it does not.
            "any-clock" | "clock" => [ClockId::Realtime, ClockId::Monotonic]
                .map(clock_gettime)
                .iter()
                .all(|time| time.tv_sec >= 0),
            "cpu-clock" => clock_gettime(ClockId::ProcessCPUTime).tv_sec >= 0,
            // Waits for its input to close, while the test reads its OOM score.
            "wait" => std::io::Read::read_to_end(&mut std::io::stdin(), &mut Vec::new()).is_ok(),
            other => panic!("unknown call {other}"),
        };
        std::process::exit(i32::from(!made));
    }

    /// With no environment, as `Worker` starts a worker: with `RUST_BACKTRACE`, as CI sets it, an
    /// allocation failure would print a backtrace, whose symbols need files the filter refuses.
    fn confined(call: &str) -> std::process::ExitStatus {
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "confine::tests::confined_call",
                "--test-threads=1",
            ])
            .env_clear()
            .env(CALL, call)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
    }

    #[test]
    fn threads_are_allowed() {
        assert!(confined("thread").success());
    }

    /// A refused allocation ends the process with `SIGABRT`, not with a seccomp kill (`SIGSYS`):
    /// the failed mapping, the message and `abort` are allowed.
    #[test]
    fn allocation_failure_aborts_worker() {
        assert_eq!(confined("huge").signal(), Some(libc::SIGABRT));
    }

    #[test]
    fn worker_enforces_optional_data_limit() {
        assert_eq!(confined("limited").signal(), Some(libc::SIGABRT));
        assert!(confined("unlimited").success());
    }

    #[test]
    fn forbidden_calls_kill_the_process() {
        for call in ["open", "socket", "process", "signal", "cpu-clock"] {
            assert_eq!(confined(call).signal(), Some(libc::SIGSYS), "{call}");
        }
    }

    /// When the RAM runs out, the kernel's OOM killer ends a worker before the process that
    /// started it, whatever their sizes: a worker marks itself for it before it confines itself.
    #[test]
    fn worker_marks_itself_for_oom_killer() {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "confine::tests::confined_call",
                "--test-threads=1",
            ])
            .env_clear()
            .env(CALL, "wait")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        // The child sets its score and confines itself, as a worker does, then waits; until it
        // sets its score, the score is this process's.
        let score = format!("/proc/{}/oom_score_adj", child.id());
        let mut adjusted = false;
        for _ in 0..500 {
            if std::fs::read_to_string(&score).is_ok_and(|value| value.trim() == "1000") {
                adjusted = true;
                break;
            }
            thread::sleep(std::time::Duration::from_millis(10));
        }
        drop(child.stdin.take());
        assert!(child.wait().unwrap().success());
        assert!(adjusted);
    }

    /// The reads are system calls: a filter that refuses the call kills the process that makes
    /// them. The worker's filter lets the same reads through.
    #[test]
    fn wall_and_monotonic_clocks_are_read_by_system_call() {
        assert_eq!(confined("any-clock").signal(), Some(libc::SIGSYS));
        assert!(confined("clock").success());
    }
}
