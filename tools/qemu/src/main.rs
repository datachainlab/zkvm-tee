//! Test tools that run an enclave's EIF in QEMU, which has no NSM that signs for the AWS Nitro
//! root. The EIF is the one that Nitro runs; what differs is outside it:
//!
//! - `eif` takes from an EIF what QEMU boots: the kernel, its command line and the initrd.
//! - `nsm` is the enclave's NSM, a vhost-user device. It reports the PCRs of the EIF that it is
//!   given, and signs documents under the simulation root, which prove nothing: only a
//!   verifier that is told to trust that root accepts them.
//! - `run` boots an EIF in QEMU with that NSM and the rest of what an enclave finds around it,
//!   and gives the enclave's port a TCP address.
mod device;
mod eif;
mod launch;
mod nsm;

use eif::Eif;
use nsm::Nsm;
use std::{env, fs, path::Path, process::ExitCode};

const USAGE: &str = "usage:
  zkvm-tee-qemu run EIF DIRECTORY [OPTIONS]
      Run the EIF's enclave in QEMU, in DIRECTORY, until QEMU ends. Its documents are under the
      simulation root. The enclave's console goes to DIRECTORY/console.log.
        --listen ADDRESS   the TCP address for the enclave's port (127.0.0.1:0: any free port)
        --vsock PROGRAM    vhost-device-vsock, built by vsock/build.sh (vhost-device-vsock)
        --qemu PROGRAM     QEMU (qemu-system-x86_64)
        --accel kvm|tcg    (kvm if this user can open /dev/kvm)
        --memory MIB       (4096)
        --cpus NUMBER      (2)
        --fault FAULT      for a test of what the enclave does then: nsm-errors (its NSM answers
                           every request with an error), unlocked-pcrs (its NSM has locked no
                           PCR), broken-signatures (its NSM's documents do not verify) or
                           virtio-rng (a second hardware RNG, which its kernel must not take)
  zkvm-tee-qemu eif EIF DIRECTORY
      Write the EIF's kernel, cmdline and initrd into DIRECTORY, and print its PCRs.
  zkvm-tee-qemu nsm EIF SOCKET
      Serve the NSM of the EIF's enclave at a vhost-user socket.";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let done = match arguments.as_slice() {
        ["run", eif, directory, options @ ..] => launch::Options::parse(eif, directory, options)
            .and_then(|options| launch::run(&options)),
        ["eif", eif, directory] => parts(Path::new(eif), Path::new(directory)),
        ["nsm", eif, socket] => Eif::read(Path::new(eif))
            .and_then(|eif| device::serve(Path::new(socket), Nsm::new(eif.pcrs()))),
        _ => Err(USAGE.to_owned()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Write what QEMU boots of `eif` into `directory`, and print PCR0 to PCR2 where `nitro-cli`
/// puts them in its description of an EIF.
fn parts(eif: &Path, directory: &Path) -> Result<(), String> {
    let eif = Eif::read(eif)?;
    let files = [
        ("kernel", &eif.kernel),
        ("cmdline", &eif.cmdline),
        ("initrd", &eif.initrd()),
    ];
    for (name, contents) in files {
        let path = directory.join(name);
        fs::write(&path, contents).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    let [pcr0, pcr1, pcr2] = eif.pcrs().map(hex::encode);
    println!(
        "{{\"Measurements\": {{\"PCR0\": \"{pcr0}\", \"PCR1\": \"{pcr1}\", \"PCR2\": \"{pcr2}\"}}}}"
    );
    Ok(())
}
