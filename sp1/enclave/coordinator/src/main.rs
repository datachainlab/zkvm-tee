//! SP1's Nitro enclave: `zkvm_tee_coordinator` with SP1's engine, whose adapter derives each
//! program's verifying key with SP1's core setup and runs each execution in a worker. The `sim`
//! feature builds the TCP development simulator instead.
use zkvm_tee_sp1_core::{Engine, Limits};
use zkvm_tee_sp1_exec::{Backend, CoreSetup, ReleaseAdapter};

fn engine<B: Backend>(backend: B) -> anyhow::Result<Engine<ReleaseAdapter<B>>> {
    Ok(Engine::new(
        ReleaseAdapter::new(backend, CoreSetup::new()?),
        Limits::default(),
    ))
}

#[cfg(not(feature = "sim"))]
fn main() -> anyhow::Result<()> {
    zkvm_tee_coordinator::nitro::run("zkvm-tee-sp1-nitro-enclave", engine)
}

#[cfg(feature = "sim")]
fn main() -> anyhow::Result<()> {
    // Stands in for the measurement of an enclave image.
    let identity = concat!("zkvm-tee-sp1-nitro-enclave/sim/", env!("CARGO_PKG_VERSION"));
    zkvm_tee_coordinator::sim::run("zkvm-tee-sp1-nitro-enclave", identity, engine, || {
        engine(zkvm_tee_sp1_exec::InProcess)
    })
}
