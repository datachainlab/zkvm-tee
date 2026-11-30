//! RISC Zero's Nitro enclave: `zkvm_tee_coordinator` with RISC Zero's engine, whose adapter runs
//! each execution in a worker.
use zkvm_tee_risc0_core::{Engine, Limits};
use zkvm_tee_risc0_exec::ReleaseAdapter;

fn main() -> anyhow::Result<()> {
    zkvm_tee_coordinator::nitro::run("zkvm-tee-risc0-nitro-enclave", |worker| {
        Ok(Engine::new(ReleaseAdapter(worker), Limits::default()))
    })
}
