//! Executions in confined worker processes: the SP1 job that a coordinator sends to a
//! `zkvm_tee_worker::Worker`, and, with the `worker` feature, the worker binary's entry point.
use crate::Backend;
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
#[cfg(feature = "worker")]
use std::process::ExitCode;
use zkvm_tee_sp1_core::{BackendError, Bounds, NodeInput, Observation, Program};
use zkvm_tee_worker::Worker;

/// Bytes of each of stdout and stderr that the executor keeps.
const OUTPUT_BYTES: usize = 2 << 10;

/// One execution, as the coordinator sends it: the ELF whose verifying key the coordinator
/// derived, which the worker parses and executes itself.
#[derive(Serialize, Deserialize)]
struct Job {
    #[serde(with = "serde_bytes")]
    elf: Vec<u8>,
    stdin: Vec<ByteBuf>,
    bounds: Bounds,
}

/// Each execution in a new process of the worker binary, whose `main` calls `run`.
impl Backend for Worker {
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError> {
        let job = Job {
            elf: program.elf().to_vec(),
            stdin: input.stdin.to_vec(),
            bounds: *bounds,
        };
        let observation = self.run_job(job, bounds.data_bytes).map_err(BackendError)?;
        accept(observation, bounds)
    }
}

/// An observation within `bounds`. The worker is not trusted to have kept them.
fn accept(observation: Observation, bounds: &Bounds) -> Result<Observation, BackendError> {
    if observation.public_values.len() > bounds.public_values_bytes {
        return Err(BackendError(
            "the worker returned more public values than its bound".into(),
        ));
    }
    if [&observation.stdout, &observation.stderr]
        .iter()
        .any(|output| output.len() > OUTPUT_BYTES)
    {
        return Err(BackendError(
            "the worker returned more output than the executor keeps".into(),
        ));
    }
    Ok(observation)
}

/// The worker binary's `main`. `args` follow the program name, as [`Worker`] passes them.
///
/// The process confines itself, reads one job from stdin, executes it with the in-process
/// executor and writes the outcome to stdout (`zkvm_tee_worker::run`, which lists the exit codes).
#[cfg(feature = "worker")]
pub fn run(args: &[String]) -> ExitCode {
    zkvm_tee_worker::run(args, |job: Job| {
        crate::execute::observe(&job.elf, &NodeInput { stdin: &job.stdin }, &job.bounds)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use zkvm_tee_protocol::write_frame;
    use zkvm_tee_sp1_core::{Commitments, Stats};

    /// `message` as a frame between the coordinator and its worker.
    fn encode<T: Serialize>(message: &T) -> Vec<u8> {
        let mut frame = Vec::new();
        write_frame(&mut frame, message, u32::MAX).unwrap();
        frame
    }

    fn bounds() -> Bounds {
        Bounds {
            image_bytes: 256 << 20,
            instructions: 1 << 28,
            memory_bytes: 1 << 30,
            public_values_bytes: 1 << 20,
            data_bytes: None,
        }
    }

    fn observation() -> Observation {
        let mut commitments = Commitments::default();
        commitments.public_values.record(0, 7);
        commitments.public_values.record(1, 8);
        commitments.public_values.record(1, 9);
        commitments.deferred_proofs.record(9, 1);
        Observation {
            exit_code: 0,
            public_values: b"public values".to_vec(),
            digest_words: [1, 2, 3, 4, 5, 6, 7, 8],
            commitments,
            stats: Stats {
                cycles: 70_000,
                elapsed: Duration::from_micros(1_234_567),
            },
            stdout: "printed".into(),
            stderr: String::new(),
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
    fn observations_beyond_the_bounds_are_refused() {
        let mut public = observation();
        public.public_values = vec![0; 5];
        let bounds = Bounds {
            public_values_bytes: 4,
            ..bounds()
        };
        assert_eq!(
            accept(public, &bounds).unwrap_err().0,
            "the worker returned more public values than its bound"
        );
        let mut printed = observation();
        printed.stderr = "x".repeat(OUTPUT_BYTES + 1);
        assert_eq!(
            accept(printed, &super::tests::bounds()).unwrap_err().0,
            "the worker returned more output than the executor keeps"
        );
    }
}
