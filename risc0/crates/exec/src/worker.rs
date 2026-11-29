//! Executions in confined worker processes: the RISC Zero job that a coordinator sends to a
//! `zkvm_tee_worker::Worker`, and, with the `worker` feature, the worker binary's entry point.
#[cfg(feature = "worker")]
use crate::InProcess;
use crate::{Backend, Observation};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[cfg(feature = "worker")]
use std::process::ExitCode;
use zkvm_tee_risc0_core::{BackendError, Bounds, NodeInput, Program};
use zkvm_tee_types::Digest;
use zkvm_tee_worker::Worker;

/// One execution, as the coordinator sends it.
#[derive(Serialize, Deserialize)]
struct Job {
    #[serde(with = "serde_bytes")]
    binary: Vec<u8>,
    #[serde(with = "serde_bytes")]
    stdin: Vec<u8>,
    args: Vec<String>,
    env: Vec<(String, String)>,
    resolved: BTreeSet<Digest>,
    bounds: Bounds,
}

/// Each execution in a new process of the worker binary, whose `main` calls `run`.
impl Backend for Worker {
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        resolved: &BTreeSet<Digest>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError> {
        let job = Job {
            binary: program.binary.clone(),
            stdin: input.stdin.to_vec(),
            args: input.args.to_vec(),
            env: input.env.to_vec(),
            resolved: resolved.clone(),
            bounds: *bounds,
        };
        let observation = self.run_job(job, bounds.data_bytes).map_err(BackendError)?;
        accept(observation, bounds)
    }
}

/// An observation whose captures fit `bounds`. The worker is not trusted to have kept them.
fn accept(observation: Observation, bounds: &Bounds) -> Result<Observation, BackendError> {
    if [&observation.stdout, &observation.stderr]
        .iter()
        .any(|capture| capture.len() > bounds.capture_bytes)
    {
        return Err(BackendError(
            "the worker returned more output than its bound".into(),
        ));
    }
    Ok(observation)
}

/// The worker binary's `main`. `args` follow the program name, as [`Worker`] passes them.
///
/// The process confines itself, reads one job from stdin, executes it with [`InProcess`] and
/// writes the outcome to stdout (`zkvm_tee_worker::run`, which lists the exit codes).
#[cfg(feature = "worker")]
pub fn run(args: &[String]) -> ExitCode {
    zkvm_tee_worker::run(args, |job: Job| {
        let input = NodeInput {
            stdin: &job.stdin,
            args: &job.args,
            env: &job.env,
        };
        InProcess::execute_binary(&job.binary, &input, &job.resolved, &job.bounds)
            .map_err(|error| error.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use risc0_zkvm::{ExitCode, ReceiptClaim, sha::Digest};
    use zkvm_tee_protocol::write_frame;
    use zkvm_tee_risc0_core::Stats;

    /// `message` as a frame between the coordinator and its worker.
    fn encode<T: Serialize>(message: &T) -> Vec<u8> {
        let mut frame = Vec::new();
        write_frame(&mut frame, message, u32::MAX).unwrap();
        frame
    }

    fn bounds() -> Bounds {
        Bounds {
            user_cycles: 1 << 26,
            segments: 128,
            segment_po2: 20,
            capture_bytes: 64 << 10,
            data_bytes: None,
        }
    }

    /// The worker sets its data limit before it reads its job, so the job does not carry it.
    #[test]
    fn worker_job_encoding_excludes_data_limit() {
        let limited = Bounds {
            data_bytes: Some(64 << 20),
            ..bounds()
        };
        assert_eq!(encode(&limited), encode(&bounds()));
    }

    #[test]
    fn captures_beyond_the_bound_are_refused() {
        let bounds = Bounds {
            user_cycles: 1,
            segments: 1,
            segment_po2: 16,
            capture_bytes: 3,
            data_bytes: None,
        };
        let observation = Observation {
            exit_code: ExitCode::Halted(0),
            pre_state: Digest::ZERO,
            input: Digest::ZERO,
            journal: None,
            recorded: Vec::new(),
            claim: ReceiptClaim::ok(Digest::ZERO, Vec::new()),
            committed_output: None,
            stats: Stats::default(),
            stdout: b"four".to_vec(),
            stderr: Vec::new(),
        };
        assert_eq!(
            accept(observation, &bounds).unwrap_err().0,
            "the worker returned more output than its bound"
        );
    }
}
