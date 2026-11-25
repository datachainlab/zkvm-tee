//! Process protections installed before opening NSM, accepting requests or obtaining a key.
use anyhow::{Context, Result};
use rustix::process::{DumpableBehavior, Resource, Rlimit, set_dumpable_behavior, setrlimit};
use std::io::{self, Write};

/// Disable process core dumps and keep panic payloads and backtraces off the console.
/// Failure stops startup. This does not redact ordinary application output or handle OOM.
/// # Errors
/// A protection could not be installed.
pub fn harden() -> Result<()> {
    set_dumpable_behavior(DumpableBehavior::NotDumpable)
        .context("disable coordinator core dumps")?;
    setrlimit(
        Resource::Core,
        Rlimit {
            current: Some(0),
            maximum: Some(0),
        },
    )
    .context("disable the coordinator core-file limit")?;
    std::panic::set_hook(Box::new(|_| {
        let _ = io::stderr().lock().write_all(b"enclave panic\n");
    }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::process::{dumpable_behavior, getrlimit};
    use std::process::Command;

    #[test]
    fn production_disables_dumps_and_hides_panic_details() {
        const CHILD: &str = "ZKVM_TEE_TEST_STARTUP_CHILD";
        if std::env::var_os(CHILD).is_some() {
            harden().unwrap();
            assert_eq!(dumpable_behavior().unwrap(), DumpableBehavior::NotDumpable);
            let limits = getrlimit(Resource::Core);
            assert_eq!((limits.current, limits.maximum), (Some(0), Some(0)));
            assert!(std::panic::catch_unwind(|| panic!("test-secret-panic-payload")).is_err());
            return;
        }
        // The hard limit and panic hook are process-wide: isolate them from the test harness.
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "startup::tests::production_disables_dumps_and_hides_panic_details",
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
