//! On this machine: simulated enclaves of both zkVMs, with the workers and simulation enclaves
//! that `make test` builds, which `nitro simulate-enclave` runs. Their documents verify under
//! the simulation root only. `make e2e` runs these tests; CI runs it after `make test`.
use crate::support::{Enclave, Platform, Process, Run, Zkvm, enclaves, host_server, located};
use std::{path::PathBuf, process::Command};

#[test]
#[ignore = "needs the simulation enclaves, workers, test Guests and anvil: make e2e"]
fn risc0_enclaves_boot_attest_compose_and_verify_onchain() {
    let run = Run::new(Zkvm::Risc0, Platform::Simulated, "enclaves");
    enclaves(&run, None, |label| {
        Enclave::simulated(simulator(&run, label, None))
    });
}

#[test]
#[ignore = "needs the simulation enclaves, workers, test Guests and anvil: make e2e"]
fn sp1_enclaves_boot_attest_compose_and_verify_onchain() {
    let run = Run::new(Zkvm::Sp1, Platform::Simulated, "enclaves");
    enclaves(&run, None, |label| {
        Enclave::simulated(simulator(&run, label, None))
    });
}

#[test]
#[ignore = "needs the simulation enclaves, workers, test Guests and anvil: make e2e"]
fn the_host_server_boots_serves_and_limits_a_risc0_enclave() {
    serve(Zkvm::Risc0);
}

#[test]
#[ignore = "needs the simulation enclaves, workers, test Guests and anvil: make e2e"]
fn the_host_server_boots_serves_and_limits_an_sp1_enclave() {
    serve(Zkvm::Sp1);
}

fn serve(zkvm: Zkvm) {
    let run = Run::new(zkvm, Platform::Simulated, "serve");
    // Every simulated enclave of the build has its measurement; one that boots at once prints
    // it.
    let mut measured = simulator(&run, "measured", Some("measured.cbor"));
    let measurement = measured.after("measurement ");
    drop(measured);
    host_server(&run, &measurement, |label| {
        Enclave::simulated(simulator(&run, label, None))
    });
}

/// A simulated enclave with confined workers, waiting for `init`, or booted at once with its
/// generation document in `boot`.
fn simulator(run: &Run, label: &str, boot: Option<&str>) -> Process {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zkvm-tee"));
    command
        .current_dir(&run.dir)
        .args(["nitro", "simulate-enclave", "--zkvm", run.zkvm.name()])
        .args(["--listen", "127.0.0.1:0", "--worker"])
        .arg(worker(run.zkvm))
        .arg("--enclave-binary")
        .arg(enclave(run.zkvm));
    if let Some(document) = boot {
        command.args(["--boot", "--document", document]);
    }
    let mut process = Process::spawn(command, &run.dir.join(format!("{label}.log")));
    process.address = process.after("listening on ");
    process
}

/// The simulation enclave that `make test` builds.
fn enclave(zkvm: Zkvm) -> PathBuf {
    match zkvm {
        Zkvm::Risc0 => file(
            "ZKVM_TEE_RISC0_SIM_BIN",
            "target/risc0-simulation/debug/zkvm-tee-risc0-nitro-enclave",
        ),
        Zkvm::Sp1 => file(
            "ZKVM_TEE_SP1_SIM_BIN",
            "target/sp1-simulation/debug/zkvm-tee-sp1-nitro-enclave",
        ),
    }
}

/// The worker binary that `make test` builds.
fn worker(zkvm: Zkvm) -> PathBuf {
    match zkvm {
        Zkvm::Risc0 => file(
            "ZKVM_TEE_RISC0_WORKER_BIN",
            "risc0/enclave/target/debug/zkvm-tee-risc0-worker",
        ),
        Zkvm::Sp1 => file(
            "ZKVM_TEE_SP1_WORKER_BIN",
            "sp1/enclave/target/debug/zkvm-tee-sp1-worker",
        ),
    }
}

fn file(variable: &str, fallback: &str) -> PathBuf {
    let path = located(variable, fallback);
    assert!(
        path.is_file(),
        "{} not found: build it with make test, or set {variable}",
        path.display()
    );
    path
}
