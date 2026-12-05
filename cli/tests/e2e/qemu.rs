//! On this machine: each zkVM's EIF, the image that Nitro runs, as an enclave in QEMU, which
//! `zkvm-tee-qemu` (`tools/qemu`) runs with a simulated NSM. Their documents verify under the
//! simulation root only. Each enclave runs in a container of the tools' image, `zkvm-tee-qemu` or
//! the one that `ZKVM_TEE_QEMU_IMAGE` names, or, with that variable empty, on locally built tools.
//! `make e2e` builds the EIFs and the image and runs these tests; CI runs them after `make test`.
//!
//! An enclave of RISC Zero's EIF also meets faults around it (`zkvm-tee-qemu run --fault`): it
//! stops when its NSM fails, and its kernel takes no hardware RNG but its NSM's. Both zkVMs'
//! enclaves take their NSM with the same code (`zkvm_tee_nitro::NsmPlatform`) and have the same
//! kernel, so one EIF serves.
use crate::support::{
    Enclave, Platform, Process, Run, STARTUP, Zkvm, enclaves, host_server, located,
};
use std::{
    ffi::{OsStr, OsString},
    fs,
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[test]
#[ignore = "needs the EIFs, the QEMU tools' image, the test Guests and anvil: make e2e"]
fn risc0_enclaves_boot_attest_compose_and_verify_onchain() {
    enclaves_of(Zkvm::Risc0);
}

#[test]
#[ignore = "needs the EIFs, the QEMU tools' image, the test Guests and anvil: make e2e"]
fn sp1_enclaves_boot_attest_compose_and_verify_onchain() {
    enclaves_of(Zkvm::Sp1);
}

#[test]
#[ignore = "needs the EIFs, the QEMU tools' image, the test Guests and anvil: make e2e"]
fn risc0_server_boots_and_limits_guest_execution() {
    serve(Zkvm::Risc0);
}

#[test]
#[ignore = "needs the EIFs, the QEMU tools' image, the test Guests and anvil: make e2e"]
fn sp1_server_boots_and_limits_guest_execution() {
    serve(Zkvm::Sp1);
}

#[test]
#[ignore = "needs RISC Zero's EIF and the QEMU tools' image: make e2e"]
fn risc0_enclave_stops_when_its_nsm_fails() {
    let (run, image) = Image::new(Zkvm::Risc0, "failing-nsm");
    for (fault, reason) in [
        // The NSM's own answer: the driver says `InternalError` when the device fails.
        ("nsm-errors", "NSM: InvalidArgument"),
        ("unlocked-pcrs", "PCR0 is not locked"),
        (
            "broken-signatures",
            "NSM document: the Nitro document signature does not verify",
        ),
    ] {
        image.stops(&run, fault, reason);
    }
}

/// The kernel has no driver for a second hardware RNG, so the enclave, which makes no key unless
/// the kernel's RNG is the NSM's, makes its key as it would without one.
#[test]
#[ignore = "needs RISC Zero's EIF and the QEMU tools' image: make e2e"]
fn risc0_enclave_takes_no_rng_but_its_nsm() {
    let (run, image) = Image::new(Zkvm::Risc0, "virtio-rng");
    let enclave = image.start_with(&run, "enclave", Some("virtio-rng"));
    run.ok(&[
        "nitro",
        "init",
        enclave.address.as_str(),
        "--document",
        "generation.cbor",
        "--simulation",
    ]);
    assert!(run.dir.join("generation.cbor").exists());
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
            "eif",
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

    /// A new enclave of the image, in a directory of its own, once it is waiting for `Init`.
    fn start(&self, run: &Run, label: &str) -> Enclave {
        self.start_with(run, label, None)
    }

    /// [`Self::start`], with `fault` around the enclave.
    fn start_with(&self, run: &Run, label: &str, fault: Option<&str>) -> Enclave {
        let enclave = Enclave::qemu(self.launch(run, label, fault));
        // The port accepts connections before the enclave has booted.
        let deadline = Instant::now() + STARTUP;
        loop {
            let status = run.cli(&["nitro", "status", &enclave.address]);
            let stderr = String::from_utf8_lossy(&status.stderr);
            if stderr.contains("waiting for Init") {
                return enclave;
            }
            assert!(
                Instant::now() < deadline,
                "the enclave {label} did not wait for Init within {STARTUP:?}: {stderr}"
            );
            thread::sleep(Duration::from_millis(200));
        }
    }

    /// An enclave of the image, with `fault` around it, that stops before it listens for its
    /// host, and says why on its console: `Error: platform: REASON`.
    fn stops(&self, run: &Run, fault: &str, reason: &str) {
        let _launched = self.launch(run, fault, Some(fault));
        let console = run.dir.join(fault).join("console.log");
        let stopped = format!("Error: platform: {reason}");
        let deadline = Instant::now() + STARTUP;
        loop {
            let said = fs::read(&console).unwrap_or_default();
            let said = String::from_utf8_lossy(&said);
            if said.contains(&stopped) {
                assert!(!said.contains("listening on vsock port"), "{said}");
                return;
            }
            assert!(
                Instant::now() < deadline,
                "the enclave with {fault} did not stop within {STARTUP:?}: {said}"
            );
            thread::sleep(Duration::from_millis(200));
        }
    }

    /// `zkvm-tee-qemu run` of the image in the directory `label`, with `fault` around the
    /// enclave, once its address accepts connections.
    fn launch(&self, run: &Run, label: &str, fault: Option<&str>) -> Process {
        let directory = run.dir.join(label);
        let log = run.dir.join(format!("{label}.log"));
        let mut process = match tools_image() {
            Some(image) => contained(&image, &self.eif, &directory, fault, &log),
            None => built(&self.eif, &directory, fault, &log),
        };
        process.address = process.after("listening on ");
        process
    }
}

/// The tools' image that this machine has: `ZKVM_TEE_QEMU_IMAGE`, or `zkvm-tee-qemu` without it.
/// None if the variable is empty, for locally built tools.
fn tools_image() -> Option<OsString> {
    let image = std::env::var_os("ZKVM_TEE_QEMU_IMAGE").unwrap_or_else(|| "zkvm-tee-qemu".into());
    if image.is_empty() {
        return None;
    }
    let name = image.to_string_lossy();
    // The image holds its own tools and QEMU: a variable that names others would go unheeded.
    for variable in ["ZKVM_TEE_QEMU_TOOL", "ZKVM_TEE_QEMU_VSOCK", "ZKVM_TEE_QEMU"] {
        assert!(
            std::env::var_os(variable).is_none(),
            "{variable} is for locally built tools, not for the image {name}: \
             set ZKVM_TEE_QEMU_IMAGE empty to run them"
        );
    }
    let inspected = Command::new("docker")
        .args(["image", "inspect", "--format", "{{.Id}}"])
        .arg(&image)
        .output()
        .unwrap_or_else(|error| panic!("docker: {error}"));
    assert!(
        inspected.status.success(),
        "{}: build the image with make qemu-image ZKVM_TEE_QEMU_IMAGE={name}, or set \
         ZKVM_TEE_QEMU_IMAGE empty to run locally built tools",
        String::from_utf8_lossy(&inspected.stderr).trim()
    );
    Some(image)
}

/// `zkvm-tee-qemu run` of `eif` in `directory`, with locally built tools.
fn built(eif: &Path, directory: &Path, fault: Option<&str>, log: &Path) -> Process {
    let mut command = Command::new(file(
        "ZKVM_TEE_QEMU_TOOL",
        "tools/qemu/target/release/zkvm-tee-qemu",
        "qemu-tools",
    ));
    command
        .arg("run")
        .arg(eif)
        .arg(directory)
        .args(["--listen", "127.0.0.1:0", "--vsock"])
        .arg(file(
            "ZKVM_TEE_QEMU_VSOCK",
            "tools/qemu/target/vsock/vhost-device-vsock",
            "qemu-tools",
        ));
    // A QEMU other than the one on this machine's path.
    if let Some(qemu) = std::env::var_os("ZKVM_TEE_QEMU") {
        command.arg("--qemu").arg(qemu);
    }
    command.args(fault.into_iter().flat_map(|fault| ["--fault", fault]));
    Process::spawn_group(command, log)
}

/// [`built`], in a container of `image`, which this machine has: as this user, on this machine's
/// network, with the EIF's directory and the parent of `directory` at the same paths, and with
/// KVM where this user can open `/dev/kvm`, as the tools take it here.
fn contained(
    image: &OsStr,
    eif: &Path,
    directory: &Path,
    fault: Option<&str>,
    log: &Path,
) -> Process {
    // No other container's name, even one that an interrupted run left.
    static CONTAINERS: AtomicUsize = AtomicUsize::new(0);
    let name = format!(
        "zkvm-tee-e2e-{}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        CONTAINERS.fetch_add(1, Ordering::Relaxed)
    );
    // A path through `..` or a link would pass, in the container, through directories that it
    // does not have.
    let canonical = |path: &Path| {
        fs::canonicalize(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    };
    let eif = canonical(eif);
    let parent = canonical(directory.parent().unwrap());
    let id = |option: &str| {
        let output = Command::new("id").arg(option).output().unwrap();
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    let mut command = Command::new("docker");
    command
        .args(["run", "--rm", "--pull", "never", "--name", &name])
        .args(["--network", "host"])
        .args(["--user", &format!("{}:{}", id("-u"), id("-g"))])
        .arg("--volume")
        .arg(format!("{0}:{0}:ro", eif.parent().unwrap().display()))
        .arg("--volume")
        .arg(format!("{0}:{0}", parent.display()));
    if fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/kvm")
        .is_ok()
    {
        let group = fs::metadata("/dev/kvm").unwrap().gid().to_string();
        command.args(["--device", "/dev/kvm", "--group-add", &group]);
    }
    command
        .arg(image)
        .arg("run")
        .arg(&eif)
        .arg(parent.join(directory.file_name().unwrap()))
        .args(["--listen", "127.0.0.1:0"])
        .args(fault.into_iter().flat_map(|fault| ["--fault", fault]));
    Process::spawn_container(command, log, &name)
}

/// The file that `variable` names, or `fallback` in the repository, which `make TARGET` builds.
fn file(variable: &str, fallback: &str, target: &str) -> PathBuf {
    let path = located(variable, fallback);
    assert!(
        path.is_file(),
        "{} not found: build it with make {target}, or set {variable}",
        path.display()
    );
    path
}
