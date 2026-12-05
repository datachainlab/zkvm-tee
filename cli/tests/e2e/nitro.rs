//! On a Nitro instance: enclaves of each zkVM's EIF, which `nitro-cli` runs one at a time and
//! terminates by their IDs, with their documents under the AWS Nitro root and their keys sealed
//! under KMS keys that the enclaves create, through the command line's own relay (no
//! `vsock-proxy`). `make nitro-e2e` runs these tests one at a time, with:
//!
//! - `ZKVM_TEE_NITRO_RISC0_EIF` and `ZKVM_TEE_NITRO_SP1_EIF`: the EIFs;
//! - `ZKVM_TEE_NITRO_KMS_REGION`: the region of the KMS keys;
//! - optionally `ZKVM_TEE_NITRO_CID` (16), `ZKVM_TEE_NITRO_MEMORY_MIB` (4096) and
//!   `ZKVM_TEE_NITRO_CPUS` (2), for `nitro-cli run-enclave`;
//! - the test Guests, as for the tests in QEMU, and Foundry's `anvil`.
//!
//! The instance's role signs the enclaves' KMS requests: the instance needs no credentials. A
//! test whose enclave creates a KMS key schedules that key's deletion with the AWS CLI when it
//! ends, after it has read the key's description: the role needs `kms:DescribeKey` and
//! `kms:ScheduleKeyDeletion` for that, besides what sealing needs. With
//! `ZKVM_TEE_NITRO_KEEP_KMS_KEYS` set, the tests leave the keys. Each test lists outstanding
//! keys in its own `kms-keys-left.txt`. If it is interrupted, reconcile KMS with its original logs.
//! Runs have separate directories under Cargo's `tmp/e2e`, or use an unused absolute path
//! specified by `ZKVM_TEE_E2E_RUN_DIR`.
use crate::support::{
    Enclave, Platform, Process, Run, STARTUP, Zkvm, enclaves, host_server, nitro_cli, string,
};
use serde_json::Value;
use std::{
    path::PathBuf,
    process::Command,
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};
use zkvm_tee_cli::sealing::SIGNED_CREATION;
use zkvm_tee_protocol::SealedKey;

/// The enclave's port, which its EIF fixes.
const PORT: u32 = 5005;

/// An instance has room for one enclave at its CID: the tests take turns.
static ENCLAVES: Mutex<()> = Mutex::new(());

#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn risc0_enclaves_admit_attest_compose_and_verify_onchain() {
    enclaves_of(Zkvm::Risc0);
}

#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn sp1_enclaves_admit_attest_compose_and_verify_onchain() {
    enclaves_of(Zkvm::Sp1);
}

#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn risc0_keys_seal_restore_and_refuse_tampered_files() {
    sealing(Zkvm::Risc0);
}

#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn sp1_keys_seal_restore_and_refuse_tampered_files() {
    sealing(Zkvm::Sp1);
}

#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn risc0_server_restores_and_serves() {
    serve(Zkvm::Risc0);
}

#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn sp1_server_restores_and_serves() {
    serve(Zkvm::Sp1);
}

/// An enclave of each EIF is refused the key that the other EIF's enclave sealed: the policy of
/// that key's KMS key, which its enclave gave it, opens the data key for its own EIF alone.
#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn sealed_key_opens_only_for_its_own_eif() {
    let _turn = turn();
    let images = [Zkvm::Risc0, Zkvm::Sp1].map(|zkvm| Image::new(zkvm, "cross"));
    for (run, image) in &images {
        let enclave = image.start(run, "seal");
        let sealed = run.json(&image.create(&enclave, "sealed.bin", "seal.cbor"));
        assert!(sealed["sealed"]["new"].is_object(), "{sealed}");
    }
    for (i, (run, image)) in images.iter().enumerate() {
        let (other_run, _) = &images[1 - i];
        let theirs = other_run.read("sealed.bin");
        let file = run.write("theirs.bin", &theirs);
        let enclave = image.start(run, "their-file");
        run.refused(
            &image.init(&enclave, &file, "their-file.cbor"),
            "is not allowed",
        );
        // Admit this image's document to exercise KMS's policy on the other image's key.
        let mut key: SealedKey = postcard::from_bytes(&theirs).unwrap();
        key.document.document = run.read("seal.cbor");
        let file = run.write("their-key.bin", &postcard::to_allocvec(&key).unwrap());
        run.refused(
            &image.init(&enclave, &file, "their-key.cbor"),
            "AccessDeniedException",
        );
        drop(enclave);
        assert_eq!(run.read("theirs.bin"), theirs);
    }
}

/// `init --kms` signs nothing for an enclave of an image that `--measurement` does not name: an
/// enclave of each EIF, booted with the other EIF's measurement, has no KMS key created. Nor
/// does `init` pass the enclave's requests to a signer elsewhere: the signer, which signs for
/// the measurement that `init` names and so would refuse them itself, is asked nothing.
#[test]
#[ignore = "needs a Nitro instance and the EIFs: make nitro-e2e"]
fn nothing_is_signed_for_an_enclave_of_another_image() {
    let _turn = turn();
    let images = [Zkvm::Risc0, Zkvm::Sp1].map(|zkvm| Image::new(zkvm, "other-image"));
    for (i, (run, image)) in images.iter().enumerate() {
        let (_, other) = &images[1 - i];
        let signing = image.signer(run, "signer", &[other.measurement.as_str()]);
        for signer in [None, Some(&signing.address)] {
            let enclave = image.start(run, "other");
            let mut init = image.create(&enclave, "sealed.bin", "generation.cbor");
            let named = init.iter().position(|arg| arg == "--measurement").unwrap() + 1;
            init[named].clone_from(&other.measurement);
            if let Some(address) = signer {
                init.extend(["--signer".to_owned(), address.clone()]);
            }
            run.refused(&init, "which no --measurement names");
            drop(enclave);
            assert!(!run.dir.join("sealed.bin").exists());
        }
        let said = String::from_utf8(run.read("commands.log")).unwrap();
        assert!(!said.contains(SIGNED_CREATION), "{said}");
        // The signer says what it signs and what it refuses: it was asked nothing.
        drop(signing);
        let asked = String::from_utf8(run.read("signer.log")).unwrap();
        assert!(
            !asked.contains("signed \"") && !asked.contains("refused \""),
            "{asked}"
        );
    }
}

fn enclaves_of(zkvm: Zkvm) {
    let _turn = turn();
    let (run, image) = Image::new(zkvm, "enclaves");
    enclaves(&run, Some(&image.measurement), |label| {
        image.start(&run, label)
    });
}

fn serve(zkvm: Zkvm) {
    let _turn = turn();
    let (run, image) = Image::new(zkvm, "serve");
    let enclave = image.start(&run, "create");
    run.ok(&image.create(&enclave, "sealed.bin", "created.cbor"));
    drop(enclave);
    host_server(&run, &image.measurement, |label| image.start(&run, label));
    assert_eq!(run.read("generation.cbor"), run.read("created.cbor"));
}

/// An enclave seals a new key under a KMS key that it creates, and its generation document
/// says that the key is sealed; a new enclave restores the same key and generation document,
/// and leaves the file as it is, with its requests signed here or by a signer elsewhere; one
/// bit changed in each part of the file is refused: by KMS in the data key, by AES-GCM in the
/// key, by its verification in the document. The document registers only where a registry
/// accepts sealed keys.
fn sealing(zkvm: Zkvm) {
    let _turn = turn();
    let (run, image) = Image::new(zkvm, "sealing");
    let stdin = zkvm.leaf_stdin(b"hello from the e2e");
    let enclave = image.start(&run, "seal");
    let sealed = run.json(&image.create(&enclave, "sealed.bin", "seal.cbor"));
    assert_eq!(sealed["sealed"]["new"]["file"], "sealed.bin", "{sealed}");
    assert_eq!(sealed["sealed"]["kms_key"], run.sealed_under("sealed.bin"));
    assert_eq!(sealed["kms_sealed"], true, "{sealed}");
    let signer = string(&sealed["signer"]);
    let before = run.attest(&enclave, "leaf", "leaf", &stdin, &["--signer", &signer]);
    drop(enclave);
    let original = run.read("sealed.bin");

    let backup = run.write("handoff.bin", &original);
    let signing = image.signer(&run, "signer", &[image.measurement.as_str()]);
    for (label, signed_at) in [
        ("restore", None),
        ("restore-signed", Some(&signing.address)),
    ] {
        let document = format!("{label}.cbor");
        let enclave = image.start(&run, label);
        let mut init = image.init(&enclave, &backup, &document);
        if let Some(address) = signed_at {
            let mut duplicate = image.create(&enclave, &backup, &document);
            duplicate.extend(["--signer".into(), "127.0.0.1:0".into()]);
            run.refused(&duplicate, "already exists");
            init.extend(["--signer".into(), address.clone()]);
        }
        let restored = run.json(&init);
        assert_eq!(restored["sealed"]["restored"], backup, "{restored}");
        assert_eq!(restored["signer"], signer, "{restored}");
        assert_eq!(restored["kms_sealed"], true, "{restored}");
        assert_eq!(run.read(&document), run.read("seal.cbor"));
        assert_eq!(run.read(&backup), original);
        run.signs_anew(&enclave, &signer, &before);
    }
    // The signer says what it signed: the unwrapping, for an enclave of the image.
    drop(signing);
    let asked = String::from_utf8(run.read("signer.log")).unwrap();
    let unwrapped = format!("signed \"Decrypt\" for an enclave of {}", image.measurement);
    assert!(asked.contains(&unwrapped), "{asked}");

    for (part, reason) in [
        ("data_key", "InvalidCiphertextException"),
        ("key", "the sealed key does not open under its data key"),
        ("document", "the generation document of the sealed key"),
    ] {
        let file = run.write(&format!("tampered-{part}.bin"), &tampered(&original, part));
        let enclave = image.start(&run, &format!("tampered-{part}"));
        run.refused(&image.init(&enclave, &file, "tampered.cbor"), reason);
    }
    run.sealed_key_onchain("seal.cbor");
}

/// The sealed key with bit 0 of the middle byte of `part` changed.
fn tampered(sealed: &[u8], part: &str) -> Vec<u8> {
    let mut key: SealedKey = postcard::from_bytes(sealed).unwrap();
    let bytes = match part {
        "data_key" => &mut key.data_key,
        "key" => &mut key.key,
        _ => &mut key.document.document,
    };
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    postcard::to_allocvec(&key).unwrap()
}

fn turn() -> MutexGuard<'static, ()> {
    ENCLAVES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A zkVM's EIF on this instance, and the region of its enclaves' KMS keys.
struct Image {
    eif: PathBuf,
    region: String,
    measurement: String,
}

impl Image {
    /// The zkVM's EIF and the KMS region, from the environment, for a new test directory `name`,
    /// with the EIF's description in its `describe-eif.json`.
    fn new(zkvm: Zkvm, name: &str) -> (Run, Self) {
        let eif = PathBuf::from(required(&format!("{}_EIF", zkvm.name().to_uppercase())));
        let region = required("KMS_REGION");
        let platform = Platform::Nitro {
            region: region.clone(),
        };
        let run = Run::new(zkvm, platform, name);
        let described = nitro_cli(&["describe-eif", "--eif-path", eif.to_str().unwrap()]);
        assert!(
            described.status.success(),
            "nitro-cli describe-eif {}: {}",
            eif.display(),
            String::from_utf8_lossy(&described.stderr)
        );
        run.write("describe-eif.json", &described.stdout);
        let measurement = run.ok(&["nitro", "measurement", "describe-eif.json"]);
        let image = Self {
            eif,
            region,
            measurement: measurement.trim().to_owned(),
        };
        (run, image)
    }

    /// A new enclave of the image, once it is waiting for `Init`.
    fn start(&self, run: &Run, label: &str) -> Enclave {
        let [cid, memory, cpus] = [
            ("ZKVM_TEE_NITRO_CID", "16"),
            ("ZKVM_TEE_NITRO_MEMORY_MIB", "4096"),
            ("ZKVM_TEE_NITRO_CPUS", "2"),
        ]
        .map(|(variable, default)| std::env::var(variable).unwrap_or_else(|_| default.into()));
        let started = nitro_cli(&[
            "run-enclave",
            "--eif-path",
            self.eif.to_str().unwrap(),
            "--cpu-count",
            &cpus,
            "--memory",
            &memory,
            "--enclave-cid",
            &cid,
        ]);
        assert!(
            started.status.success(),
            "nitro-cli run-enclave: {}",
            String::from_utf8_lossy(&started.stderr)
        );
        run.write(&format!("{label}-enclave.json"), &started.stdout);
        let description: Value = serde_json::from_slice(&started.stdout).unwrap();
        let id = string(&description["EnclaveID"]);
        let enclave = Enclave::nitro(id.clone(), format!("vsock:{cid}:{PORT}"));
        let deadline = Instant::now() + STARTUP;
        loop {
            let status = run.cli(&["nitro", "status", &enclave.address]);
            let stderr = String::from_utf8_lossy(&status.stderr);
            if stderr.contains("waiting for Init") {
                return enclave;
            }
            assert!(
                Instant::now() < deadline,
                "the enclave {id} did not wait for Init within {STARTUP:?}: {stderr}"
            );
            thread::sleep(Duration::from_secs(1));
        }
    }

    /// A `sealing signer` on this instance for the enclaves of `measurements`, with the
    /// instance role's credentials: what a parent without credentials reaches on another
    /// machine, at the address that `init --signer` takes.
    fn signer(&self, run: &Run, label: &str, measurements: &[&str]) -> Process {
        let mut command = Command::new(env!("CARGO_BIN_EXE_zkvm-tee"));
        command
            .current_dir(&run.dir)
            .args(["nitro", "sealing", "signer", "127.0.0.1:0"])
            .args(["--region", &self.region])
            .env("NO_COLOR", "1");
        for &measurement in measurements {
            command.args(["--measurement", measurement]);
        }
        let mut process = Process::spawn(command, &run.dir.join(format!("{label}.log")));
        process.address = process.after(" at ");
        process
    }

    /// Restore the key from `sealed`.
    fn init(&self, enclave: &Enclave, sealed: &str, document: &str) -> Vec<String> {
        [
            "nitro",
            "init",
            &enclave.address,
            "--measurement",
            &self.measurement,
            "--kms",
            &self.region,
            "--sealed",
            sealed,
            "--document",
            document,
            "--json",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn create(&self, enclave: &Enclave, sealed: &str, document: &str) -> Vec<String> {
        let mut args = self.init(enclave, sealed, document);
        args.push("--create-sealed-key".into());
        args
    }
}

/// `ZKVM_TEE_NITRO_NAME`, which `make nitro-e2e` needs.
fn required(name: &str) -> String {
    let variable = format!("ZKVM_TEE_NITRO_{name}");
    std::env::var(&variable).unwrap_or_else(|_| {
        panic!("set {variable}: these tests run on a Nitro instance (make nitro-e2e)")
    })
}
