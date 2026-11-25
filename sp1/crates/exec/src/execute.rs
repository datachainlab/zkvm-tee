//! In-process SP1 execution, enabled by the `execute` feature.
use crate::{Backend, program::parse};
use sp1_core_executor::{
    CommitmentCall, MinimalExecutorEnum, OutputConsumers, take_commitment_calls,
    with_output_consumers,
};
use std::{
    any::Any,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
    time::Instant,
};
use tokio::sync::watch;
use zkvm_tee_sp1_core::{
    BackendError, Bounds, Commitments, NodeInput, Observation, Program, Stats,
};

/// The SP1 fork's portable minimal executor, in the calling thread.
///
/// The executor has the node's input buffers, a Guest memory limit and an instruction limit,
/// and no proof input, hook registry, profiler or trace. Hooks are the executor's built-in
/// ones; what they answer is a witness, which a proof does not constrain either. The latest
/// 2 KiB of Guest stdout and stderr are kept and nothing is printed.
///
/// Some executor paths panic on malformed Guest syscalls. A panic is caught and reported as a
/// failed execution. An allocation the Guest makes the host attempt, such as a huge write,
/// aborts the process instead: untrusted Guests belong in a worker process.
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
        bounds: &Bounds,
    ) -> Result<Observation, BackendError> {
        catch_unwind(AssertUnwindSafe(|| {
            observe(program.elf(), input, bounds).map_err(BackendError)
        }))
        .unwrap_or_else(|payload| {
            Err(BackendError(format!(
                "the executor panicked: {}",
                panic_message(payload.as_ref())
            )))
        })
    }
}

/// Execute `elf`, as a worker does for its job too.
pub(crate) fn observe(
    elf: &[u8],
    input: &NodeInput<'_>,
    bounds: &Bounds,
) -> Result<Observation, String> {
    let started = Instant::now();
    // The coordinator checked the program before it derived the verifying key; this parse is
    // the executor's own, of the same bytes.
    let program = Arc::new(parse(elf, bounds.image_bytes).map_err(|error| error.to_string())?);
    let (stdout, stdout_snapshot) = watch::channel(String::new());
    let (stderr, stderr_snapshot) = watch::channel(String::new());
    let consumers = OutputConsumers {
        stdout: Some(stdout),
        stderr: Some(stderr),
    };
    drop(take_commitment_calls());
    let executed = with_output_consumers(&consumers, || {
        let mut executor =
            MinimalExecutorEnum::new_with_limit(program, false, None, Some(bounds.memory_bytes));
        executor.set_max_instructions(Some(bounds.instructions));
        for buffer in input.stdin {
            executor.with_input(buffer);
        }
        while executor
            .try_execute_chunk()
            .map_err(|error| format!("execution: {error}"))?
            .is_some()
        {}
        if !executor.is_done() {
            return Err("the program did not halt".to_owned());
        }
        Ok(executor)
    });
    let calls = take_commitment_calls();
    let executor = executed?;
    let public_values_len = executor.public_values_stream().len();
    if public_values_len > bounds.public_values_bytes {
        return Err(format!(
            "{} bytes of public values, more than {}",
            public_values_len, bounds.public_values_bytes
        ));
    }
    let exit_code = executor.exit_code();
    let digest_words = executor.public_value_digest();
    let cycles = executor.global_clk();
    let public_values = executor.into_public_values_stream();
    let mut commitments = Commitments::default();
    for call in calls {
        match call {
            CommitmentCall::Commit { index, word } => {
                commitments.public_values.record(index, word);
            }
            CommitmentCall::CommitDeferredProofs { index, word } => {
                commitments.deferred_proofs.record(index, word);
            }
        }
    }
    let snapshot = |receiver: &watch::Receiver<String>| receiver.borrow().clone();
    Ok(Observation {
        exit_code,
        public_values,
        digest_words,
        commitments,
        stats: Stats {
            cycles,
            elapsed: started.elapsed(),
        },
        stdout: snapshot(&stdout_snapshot),
        stderr: snapshot(&stderr_snapshot),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sp1_core_executor::{ExecutionError, Instruction, Opcode, SyscallCode};

    const ECALL: Instruction = Instruction::new(Opcode::ECALL, 0, 0, 0, false, false);

    /// Tiny programs make the executor's counters observable without a Guest build or setup.
    fn run_instructions(
        instructions: Vec<Instruction>,
        limit: u64,
    ) -> Result<MinimalExecutorEnum, ExecutionError> {
        let program = Arc::new(sp1_core_executor::Program::new(instructions, 32, 32));
        let mut executor = MinimalExecutorEnum::new_with_limit(program, false, None, Some(1 << 20));
        executor.set_max_instructions(Some(limit));
        while executor.try_execute_chunk()?.is_some() {}
        Ok(executor)
    }

    #[test]
    fn the_instruction_allowance_includes_the_halting_instruction() {
        // Registers start at zero, so ECALL halts. The preceding instruction does no work.
        let instructions = vec![Instruction::new(Opcode::ADDI, 6, 0, 7, false, true), ECALL];
        assert!(matches!(
            run_instructions(instructions.clone(), 1),
            Err(ExecutionError::ExceededCycleLimit(1))
        ));
        let executor = run_instructions(instructions, 2).unwrap();
        assert!(executor.is_done());
        assert_eq!(executor.global_clk(), 2);
    }

    #[test]
    fn unconstrained_instructions_spend_the_allowance_but_not_the_global_clock() {
        let instructions = vec![
            Instruction::new(
                Opcode::ADDI,
                5,
                0,
                u64::from(SyscallCode::ENTER_UNCONSTRAINED as u32),
                false,
                true,
            ),
            ECALL,
            // ENTER returns 1; EXIT restores this point with 0, so the second branch skips.
            Instruction::new(Opcode::BEQ, 5, 0, 16, false, true),
            Instruction::new(Opcode::ADDI, 6, 0, 7, false, true),
            Instruction::new(
                Opcode::ADDI,
                5,
                0,
                u64::from(SyscallCode::EXIT_UNCONSTRAINED as u32),
                false,
                true,
            ),
            ECALL,
            Instruction::new(Opcode::ADDI, 5, 0, 0, false, true),
            ECALL,
        ];
        // Nine instructions execute; the branch executes twice. Four run unconstrained.
        assert!(matches!(
            run_instructions(instructions.clone(), 8),
            Err(ExecutionError::ExceededCycleLimit(8))
        ));
        let executor = run_instructions(instructions.clone(), 9).unwrap();
        assert!(executor.is_done());
        assert_eq!(executor.global_clk(), 5);

        let mut looping = instructions;
        looping[3] = Instruction::new(Opcode::JAL, 0, 0, 0, true, true);
        assert!(matches!(
            run_instructions(looping, 100),
            Err(ExecutionError::ExceededCycleLimit(100))
        ));
    }

    #[test]
    fn a_panic_payload_gives_its_message() {
        let payload = catch_unwind(|| panic!("boom")).unwrap_err();
        assert_eq!(panic_message(payload.as_ref()), "boom");
        let payload = catch_unwind(|| panic!("{}", String::from("formatted"))).unwrap_err();
        assert_eq!(panic_message(payload.as_ref()), "formatted");
    }
}
