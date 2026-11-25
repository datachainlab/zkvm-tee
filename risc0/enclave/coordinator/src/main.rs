//! RISC Zero's Nitro enclave: `zkvm_tee_coordinator` with RISC Zero's engine, whose adapter runs
//! each execution in a worker. The `sim` feature builds the TCP development simulator instead.
use zkvm_tee_risc0_core::{Engine, Limits};
use zkvm_tee_risc0_exec::ReleaseAdapter;

#[cfg(not(feature = "sim"))]
fn main() -> anyhow::Result<()> {
    zkvm_tee_coordinator::nitro::run("zkvm-tee-risc0-nitro-enclave", |worker| {
        Ok(Engine::new(ReleaseAdapter(worker), Limits::default()))
    })
}

#[cfg(feature = "sim")]
fn main() -> anyhow::Result<()> {
    // Stands in for the measurement of an enclave image.
    let identity = concat!(
        "zkvm-tee-risc0-nitro-enclave/sim/",
        env!("CARGO_PKG_VERSION")
    );
    zkvm_tee_coordinator::sim::run(
        "zkvm-tee-risc0-nitro-enclave",
        identity,
        |worker| Ok(Engine::new(ReleaseAdapter(worker), Limits::default())),
        || {
            Ok(Engine::new(
                ReleaseAdapter(zkvm_tee_risc0_exec::InProcess),
                Limits::default(),
            ))
        },
    )
}
