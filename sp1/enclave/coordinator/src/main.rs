//! SP1's Nitro enclave: `zkvm_tee_coordinator` with SP1's engine, whose adapter derives each
//! program's verifying key with SP1's core setup and runs each execution in a worker.
use zkvm_tee_sp1_core::{Engine, Limits};
use zkvm_tee_sp1_exec::{Backend, CoreSetup, ReleaseAdapter};

fn engine<B: Backend>(backend: B) -> anyhow::Result<Engine<ReleaseAdapter<B>>> {
    Ok(Engine::new(
        ReleaseAdapter::new(backend, CoreSetup::new()?),
        Limits::default(),
    ))
}

fn main() -> anyhow::Result<()> {
    zkvm_tee_coordinator::nitro::run("zkvm-tee-sp1-nitro-enclave", engine)
}
