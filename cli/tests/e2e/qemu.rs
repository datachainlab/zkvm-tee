//! On this machine: each zkVM's EIF, the image that Nitro runs, as an enclave in QEMU, which
//! `zkvm-tee-qemu` (`tools/qemu`) runs with a simulated NSM. Their documents verify under the
//! simulation root only. `make e2e` builds the EIFs and the tools and runs these tests; CI runs
//! them after `make test`.
use crate::support::{
    Enclave, Platform, Process, Run, STARTUP, Zkvm, enclaves, host_server, located,
};
use std::{
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
#[ignore = "needs the EIFs, QEMU and its tools, the test Guests and anvil: make e2e"]
fn risc0_enclaves_boot_attest_compose_and_verify_onchain() {
    enclaves_of(Zkvm::Risc0);
}

#[test]
#[ignore = "needs the EIFs, QEMU and its tools, the test Guests and anvil: make e2e"]
fn sp1_enclaves_boot_attest_compose_and_verify_onchain() {
    enclaves_of(Zkvm::Sp1);
}

#[test]
#[ignore = "needs the EIFs, QEMU and its tools, the test Guests and anvil: make e2e"]
fn risc0_server_boots_and_limits_guest_execution() {
    serve(Zkvm::Risc0);
}

#[test]
#[ignore = "needs the EIFs, QEMU and its tools, the test Guests and anvil: make e2e"]
fn sp1_server_boots_and_limits_guest_execution() {
    serve(Zkvm::Sp1);
}

fn enclaves_of(zkvm: Zkvm) {
    let (run, image) = Image::new(zkvm, "enclaves");
    enclaves(&run, Some(&image.measurement), |label| {
        image.start(&run, label)
    });
}

fn serve(zkvm: Zkvm) {
    let (run, image) = Image::new(zkvm, "serve");
    host_server(&run, &image.measurement, |label| image.start(&run, label));
}

/// A zkVM's EIF, and the measurement that nitro-cli's description of it gives.
struct Image {
    eif: PathBuf,
    measurement: String,
}

impl Image {
    /// The zkVM's EIF, which `make eif` builds with its description beside it, for a new test
    /// directory `name`. The enclaves must report the description's measurement: their NSM
    /// takes its own from the EIF.
    fn new(zkvm: Zkvm, name: &str) -> (Run, Self) {
        let eif = file(
            &format!("ZKVM_TEE_QEMU_{}_EIF", zkvm.name().to_uppercase()),
            &format!("nitro/build/{}/zkvm-tee-nitro-enclave.eif", zkvm.name()),
        );
        let described = eif.with_file_name("describe-eif.json");
        let run = Run::new(zkvm, Platform::Qemu, name);
        let measurement = run.ok(&["nitro", "measurement", described.to_str().unwrap()]);
        let image = Self {
            eif,
            measurement: measurement.trim().to_owned(),
        };
        (run, image)
    }

    /// A new enclave of the image, in a directory of its own, once it waits for `init`.
    fn start(&self, run: &Run, label: &str) -> Enclave {
        let mut command = Command::new(file(
            "ZKVM_TEE_QEMU_TOOL",
            "tools/qemu/target/release/zkvm-tee-qemu",
        ));
        command
            .arg("run")
            .arg(&self.eif)
            .arg(run.dir.join(label))
            .args(["--listen", "127.0.0.1:0", "--vsock"])
            .arg(file(
                "ZKVM_TEE_QEMU_VSOCK",
                "tools/qemu/target/vsock/vhost-device-vsock",
            ));
        // Another QEMU than the one of this machine's path, or a program that runs one.
        if let Some(qemu) = std::env::var_os("ZKVM_TEE_QEMU") {
            command.arg("--qemu").arg(qemu);
        }
        let mut process = Process::spawn_group(command, &run.dir.join(format!("{label}.log")));
        process.address = process.after("listening on ");
        let enclave = Enclave::qemu(process);
        // The port takes connections before the enclave has booted.
        let deadline = Instant::now() + STARTUP;
        loop {
            let status = run.cli(&["nitro", "status", &enclave.address]);
            let stderr = String::from_utf8_lossy(&status.stderr);
            if stderr.contains("waits for Init") {
                return enclave;
            }
            assert!(
                Instant::now() < deadline,
                "the enclave {label} did not wait for Init within {STARTUP:?}: {stderr}"
            );
            thread::sleep(Duration::from_millis(200));
        }
    }
}

fn file(variable: &str, fallback: &str) -> PathBuf {
    let path = located(variable, fallback);
    assert!(
        path.is_file(),
        "{} not found: build it with make e2e, or set {variable}",
        path.display()
    );
    path
}
