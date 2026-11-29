//! In-process RISC Zero execution, enabled by the `execute` feature.
use crate::{Backend, Observation, Recorded, digest::to_risc0};
use anyhow::{Context, ensure};
use risc0_zkvm::{
    Assumption, AssumptionReceipt, ExecutorEnv, ExecutorImpl, MaybePruned, NullSegmentRef, Session,
    sha::{Digest, Digestible},
};
use std::{
    any::Any,
    collections::BTreeSet,
    io::{self, Write},
    panic::{AssertUnwindSafe, catch_unwind},
    time::Instant,
};
use zkvm_tee_risc0_core::{BackendError, Bounds, NodeInput, Program, Stats};

/// The risc0 fork's `ExecutorImpl`, in the calling thread.
///
/// The environment has only the request's stdin, arguments and variables, the claims of the
/// node's children, captured stdout and stderr, and the cycle limits. No input digest,
/// coprocessor or I/O callback, trace, profiler, segment path, `PoVW` job, proven receipt or
/// further file descriptor is set.
///
/// Some executor paths panic on malformed Guest syscalls. A panic is caught and reported as a
/// failed execution; everything the executor built is dropped with it. This needs the unwinding
/// panic strategy.
#[derive(Clone, Copy, Debug, Default)]
pub struct InProcess;

fn panic_message(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("unknown panic")
}

impl Backend for InProcess {
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        resolved: &BTreeSet<zkvm_tee_types::Digest>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError> {
        Self::execute_binary(&program.binary, input, resolved, bounds)
    }
}

impl InProcess {
    pub(crate) fn execute_binary(
        binary: &[u8],
        input: &NodeInput<'_>,
        resolved: &BTreeSet<zkvm_tee_types::Digest>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError> {
        catch_unwind(AssertUnwindSafe(|| {
            observe(binary, input, resolved, bounds)
                .map_err(|error| BackendError(format!("{error:#}")))
        }))
        .unwrap_or_else(|payload| {
            Err(BackendError(format!(
                "the executor panicked: {}",
                panic_message(payload.as_ref())
            )))
        })
    }
}

fn observe(
    binary: &[u8],
    input: &NodeInput<'_>,
    resolved: &BTreeSet<zkvm_tee_types::Digest>,
    bounds: &Bounds,
) -> anyhow::Result<Observation> {
    let started = Instant::now();
    let mut stdout = Capture::new(bounds.capture_bytes);
    let mut stderr = Capture::new(bounds.capture_bytes);
    let (session, committed_output) =
        run(binary, input, resolved, bounds, &mut stdout, &mut stderr)?;
    let mut claim = session.claim()?;
    // The journal goes to the coordinator once: the claim keeps its digest, which is all that
    // the claim's digest hashes.
    if let MaybePruned::Value(Some(output)) = &mut claim.output {
        output.journal = MaybePruned::Pruned(output.journal.digest());
    }
    Ok(Observation {
        exit_code: session.exit_code,
        pre_state: session.pre_state.digest(),
        input: session.input,
        journal: session.journal.map(|journal| journal.bytes),
        recorded: session
            .assumptions
            .iter()
            .map(|(declared, receipt)| Recorded {
                declared: declared.clone(),
                matched: match receipt {
                    AssumptionReceipt::Unresolved(matched) => Some(matched.clone()),
                    AssumptionReceipt::Proven(_) => None,
                },
            })
            .collect(),
        claim,
        committed_output,
        stats: Stats {
            user_cycles: session.user_cycles,
            paging_cycles: session.paging_cycles,
            total_cycles: session.total_cycles,
            segments: session.segments.len() as u64,
            elapsed: started.elapsed(),
        },
        stdout: stdout.bytes,
        stderr: stderr.bytes,
    })
}

/// Returns the session and its final output commitment; every segment is dropped as it comes.
fn run(
    binary: &[u8],
    input: &NodeInput<'_>,
    resolved: &BTreeSet<zkvm_tee_types::Digest>,
    bounds: &Bounds,
    stdout: &mut Capture,
    stderr: &mut Capture,
) -> anyhow::Result<(Session, Option<Digest>)> {
    let mut builder = ExecutorEnv::builder();
    builder
        .stdin(input.stdin)
        .args(input.args)
        .segment_limit_po2(bounds.segment_po2)
        .session_limit(Some(bounds.user_cycles))
        .stdout(stdout)
        .stderr(stderr);
    for (name, value) in input.env {
        builder.env_var(name, value);
    }
    for claim in resolved {
        builder.add_assumption(Assumption {
            claim: to_risc0(*claim),
            control_root: Digest::ZERO,
        });
    }
    let env = builder.build()?;
    let mut executor = ExecutorImpl::from_elf(env, binary)?;
    let mut committed_output = None;
    let mut segments = 0_u64;
    let session = executor
        .run_with_callback(|segment| {
            segments += 1;
            ensure!(
                segments <= bounds.segments,
                "segment limit exceeded: more than {} segments of 2^{} cycles",
                bounds.segments,
                bounds.segment_po2
            );
            committed_output = segment.committed_output();
            Ok(Box::new(NullSegmentRef))
        })
        .context("execution")?;
    Ok((session, committed_output))
}

/// Bounded capture of a Guest output stream (stdout, or stderr; `sys_log` goes to stdout).
///
/// A write past the limit fails, and with it the execution. The executor streams each write
/// from Guest memory into this writer, so failing also bounds what one syscall copies: a Guest
/// cannot make the host copy gigabytes for a few cycles.
struct Capture {
    bytes: Vec<u8>,
    limit: usize,
}

impl Capture {
    const fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
        }
    }
}

impl Write for Capture {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(io::Error::other(format!(
                "Guest output exceeds the {}-byte limit",
                self.limit
            )));
        }
        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_fails_past_its_limit() {
        let mut capture = Capture::new(4);
        assert_eq!(capture.write(b"abc").unwrap(), 3);
        assert!(capture.write(b"de").is_err());
        assert_eq!(capture.write(b"d").unwrap(), 1);
        assert_eq!(capture.bytes, b"abcd");
    }

    #[test]
    fn panic_message_handles_borrowed_and_owned_strings() {
        let payload = catch_unwind(|| panic!("boom")).unwrap_err();
        assert_eq!(panic_message(payload.as_ref()), "boom");
        let payload = catch_unwind(|| panic!("{}", String::from("formatted"))).unwrap_err();
        assert_eq!(panic_message(payload.as_ref()), "formatted");
    }
}
