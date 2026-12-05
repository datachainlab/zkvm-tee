//! Process protections installed before opening the NSM, accepting requests or obtaining a key.
use anyhow::{Context, Result};
use rustix::{
    io::Errno,
    process::{
        DumpableBehavior, Resource, Rlimit, SpeculationFeature, SpeculationFeatureControl,
        control_speculative_feature, set_dumpable_behavior, setrlimit,
    },
};
use std::io::{self, Write};

/// Disable process core dumps and, where the kernel leaves it to the process, indirect branch
/// speculation, and keep panic payloads and backtraces off the console. The coordinator calls this
/// first, on its only thread: the threads and workers that it starts later inherit the speculation
/// control. Failure stops startup. This does not redact ordinary application output or handle OOM.
/// # Errors
/// A protection could not be installed.
pub fn harden() -> Result<()> {
    set_dumpable_behavior(DumpableBehavior::NotDumpable)
        .context("disable the coordinator's core dumps")?;
    setrlimit(
        Resource::Core,
        Rlimit {
            current: Some(0),
            maximum: Some(0),
        },
    )
    .context("set the coordinator's core-file limit to zero")?;
    disable_indirect_branch_speculation()
        .context("disable the coordinator's indirect branch speculation")?;
    std::panic::set_hook(Box::new(|_| {
        let _ = io::stderr().lock().write_all(b"enclave panic\n");
    }));
    Ok(())
}

/// Disable the calling thread's indirect branch speculation for good where the kernel leaves it
/// to the process (`PR_SPEC_FORCE_DISABLE`), as it does by default: the kernel then flushes the
/// branch predictors when it switches between this process and another, and keeps the sibling
/// hardware thread from steering this one's predictions while it runs, each where the processor
/// supports it. A worker taken over by its Guest then cannot steer the coordinator's indirect
/// branches toward code that leaks its key (Spectre v2 between processes). A kernel that applies
/// neither protection returns `EPERM` (for each: not needed, not supported, or off in the
/// kernel's configuration or command line), one without the control `ENODEV` or `EINVAL`, and the
/// coordinator goes on with the kernel's settings.
fn disable_indirect_branch_speculation() -> rustix::io::Result<()> {
    match control_speculative_feature(
        SpeculationFeature::IndirectBranchSpeculation,
        SpeculationFeatureControl::FORCE_DISABLE,
    ) {
        Ok(()) | Err(Errno::PERM | Errno::NODEV | Errno::INVAL) => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::process::{dumpable_behavior, getrlimit};
    use std::process::Command;

    /// The calling thread's indirect branch speculation, as its `status` shows it: the test
    /// harness runs a test on a thread of its own, and the control is a thread's.
    fn speculation() -> String {
        let status = std::fs::read_to_string("/proc/thread-self/status").unwrap();
        let speculation = status
            .lines()
            .find_map(|line| line.strip_prefix("SpeculationIndirectBranch:"))
            .unwrap();
        speculation.trim().to_owned()
    }

    #[test]
    fn harden_disables_dumps_and_speculation_and_hides_panic_details() {
        const CHILD: &str = "ZKVM_TEE_TEST_STARTUP_CHILD";
        if std::env::var_os(CHILD).is_some() {
            harden().unwrap();
            assert_eq!(dumpable_behavior().unwrap(), DumpableBehavior::NotDumpable);
            let limits = getrlimit(Resource::Core);
            assert_eq!((limits.current, limits.maximum), (Some(0), Some(0)));
            // Off for good where the kernel leaves it to the process ("conditional").
            let speculation = speculation();
            assert!(
                !speculation.starts_with("conditional")
                    || speculation == "conditional force disabled",
                "{speculation}"
            );
            assert!(std::panic::catch_unwind(|| panic!("test-secret-panic-payload")).is_err());
            return;
        }
        assert_ne!(
            speculation(),
            "conditional force disabled",
            "the child would inherit the control: the test cannot tell"
        );
        // The hard limit and panic hook are process-wide, and the speculation control lasts:
        // isolate them from the test harness.
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "startup::tests::harden_disables_dumps_and_speculation_and_hides_panic_details",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .env("RUST_BACKTRACE", "full")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stderr, b"enclave panic\n");
    }
}
