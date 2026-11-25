//! Separate execution diagnostics for segment and keccak-batch coverage.
//!
//! A coprocessor callback consumes proof requests instead of leaving them in the session.
//! Such a session does not perform the normal keccak assumption closure, so its claim must
//! never be used as the TEE or proof oracle. The regular paths run without this callback.
use anyhow::{Context, Result, ensure};
use risc0_zkvm::{
    CoprocessorCallback, ExecutorEnv, ExecutorImpl, NullSegmentRef, ProveKeccakRequest,
};
use zkvm_tee_risc0::Execution;
use zkvm_tee_risc0_core::Limits;
use zkvm_tee_risc0_exec::load_program;

struct KeccakBatches<'a>(&'a mut Vec<usize>);

impl CoprocessorCallback for KeccakBatches<'_> {
    fn prove_keccak(&mut self, request: ProveKeccakRequest) -> Result<()> {
        ensure!(
            request.po2 == 17,
            "unexpected keccak batch po2: {}",
            request.po2
        );
        self.0.push(request.input.len());
        Ok(())
    }
}

/// Check that a childless execution actually exercises the requested boundaries.
/// Returns the segment count for comparisons between runs with different segment limits.
///
/// Only batch sizes, segment indices and the presence of the final output commitment are
/// observed here. In particular, the diagnostic session's claim is never inspected.
pub fn inspect(
    execution: &Execution,
    segment_po2: u32,
    min_segments: usize,
    expected_keccak_batches: Option<&[usize]>,
) -> Result<usize> {
    ensure!(
        execution.children.is_empty(),
        "diagnostics require a childless execution"
    );
    let limits = Limits::default();
    let program = load_program(&execution.program, limits.max_image_bytes)?;
    let mut batches = Vec::new();
    let mut committed = Vec::new();
    let session = {
        let mut builder = ExecutorEnv::builder();
        builder
            .stdin(execution.stdin.as_slice())
            .args(&execution.args)
            .segment_limit_po2(segment_po2)
            .session_limit(Some(
                execution
                    .max_user_cycles
                    .unwrap_or(limits.max_user_cycles_per_node)
                    .min(limits.max_user_cycles_per_node),
            ));
        for (name, value) in &execution.env {
            builder.env_var(name, value);
        }
        if expected_keccak_batches.is_some() {
            builder.coprocessor_callback(KeccakBatches(&mut batches));
        }
        let env = builder.build()?;
        let mut executor = ExecutorImpl::from_elf(env, &program.binary)?;
        executor.run_with_callback(|segment| {
            ensure!(
                usize::try_from(segment.index)? == committed.len(),
                "nonsequential segment index: {} after {} segments",
                segment.index,
                committed.len()
            );
            ensure!(
                segment.po2() <= usize::try_from(segment_po2)?,
                "segment exceeds configured po2"
            );
            committed.push(segment.committed_output().is_some());
            Ok(Box::new(NullSegmentRef))
        })?
    };
    ensure!(
        session.segments.len() == committed.len(),
        "segment count mismatch"
    );
    ensure!(
        committed.len() >= min_segments,
        "{}: expected at least {min_segments} segments, observed {}",
        execution.label,
        committed.len()
    );
    let (last, earlier) = committed
        .split_last()
        .context("execution produced no segments")?;
    ensure!(*last, "final segment did not commit an output");
    ensure!(
        earlier.iter().all(|has_output| !has_output),
        "an intermediate segment committed an output"
    );
    if let Some(expected) = expected_keccak_batches {
        ensure!(
            batches == expected,
            "{}: keccak batches {batches:?}, expected {expected:?}",
            execution.label
        );
        println!("{}: keccak batch sizes {batches:?}", execution.label);
    }
    println!(
        "{}: {} segments at po2 {segment_po2}, only the final segment commits output",
        execution.label,
        committed.len()
    );
    Ok(committed.len())
}
