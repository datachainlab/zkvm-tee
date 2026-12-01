//! Runs an EIF as an enclave in QEMU, with what a Nitro enclave finds around it:
//!
//! - its NSM ([`crate::device`]);
//! - its vsock, which rust-vmm's vhost-device-vsock carries between the enclave and Unix
//!   sockets here;
//! - its parent instance at CID 3, which answers the heartbeat of the enclave's init;
//! - and a TCP port here for the enclave's own port, so that a host reaches the enclave over TCP.
//!
//! Everything runs in one directory, where the enclave's console goes to `console.log`. The
//! processes that this one starts end with QEMU; whoever stops this one earlier kills its
//! process group.
//!
//! Without KVM, the enclave's kernel measures its TSC against the PIT, in a few milliseconds
//! that must pass undisturbed, and one that could not does not boot: the enclave is then booted
//! again.
//!
//! For tests of what an enclave does when something around it fails, a [`Fault`] can be put
//! there.
use crate::{
    device,
    eif::Eif,
    nsm::{self, Nsm},
};
use std::{
    env, fs,
    io::{self, Read as _, Write as _},
    net::{Shutdown, TcpListener, TcpStream},
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf, absolute},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// The port of the enclave's server, which the image's command names.
const ENCLAVE_PORT: u32 = 5005;
/// Where an enclave's init tells its parent instance that it has booted.
const HEARTBEAT_PORT: u32 = 9000;
/// The enclave's CID: any but the parent's, 3.
const ENCLAVE_CID: u32 = 16;
/// The vsock backend's Unix socket. A connection to it reaches a port of the enclave after
/// `CONNECT PORT`; a connection of the enclave to its parent's port PORT comes to the Unix
/// socket of this name with `_PORT` after it.
const VSOCK: &str = "vm.sock";
/// The vhost-user socket of the vsock device. The NSM's has a name for each boot.
const VSOCK_DEVICE: &str = "vhost.sock";
const CONSOLE: &str = "console.log";
/// How long the devices' sockets may take to appear.
const STARTUP: Duration = Duration::from_secs(10);
/// How many times an enclave is booted whose kernel cannot measure its TSC.
const BOOTS: usize = 5;
/// What the enclave's kernel says once it has measured its TSC, and once it could not: among
/// the first lines of its console, of which this much is read for them.
const MEASURED: &str = "tsc: Detected ";
const UNMEASURED: &str = "could not calculate TSC khz";
const FIRST_LINES: usize = 1 << 16;

/// What fails around an enclave, for a test of what it does then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Its NSM fails so.
    Nsm(nsm::Fault),
    /// A second hardware RNG, a virtio device. The enclave's kernel has its driver, and takes it
    /// as it boots, before init loads the NSM's driver.
    VirtioRng,
}

impl Fault {
    fn named(name: &str) -> Result<Self, String> {
        Ok(match name {
            "nsm-errors" => Self::Nsm(nsm::Fault::Errors),
            "unlocked-pcrs" => Self::Nsm(nsm::Fault::UnlockedPcrs),
            "broken-signatures" => Self::Nsm(nsm::Fault::BrokenSignatures),
            "virtio-rng" => Self::VirtioRng,
            _ => {
                return Err(format!(
                    "--fault takes nsm-errors, unlocked-pcrs, broken-signatures or virtio-rng, \
                     not {name}"
                ));
            }
        })
    }
}

pub struct Options {
    eif: PathBuf,
    directory: PathBuf,
    /// The TCP address that stands for the enclave's port.
    listen: String,
    /// The programs: vhost-device-vsock, which takes CID 3 for the host, and QEMU.
    vsock: PathBuf,
    qemu: PathBuf,
    kvm: bool,
    memory_mib: u32,
    cpus: u32,
    fault: Option<Fault>,
}

impl Options {
    /// # Errors
    /// An unknown option, or a value that an option does not take.
    pub fn parse(eif: &str, directory: &str, rest: &[&str]) -> Result<Self, String> {
        let mut options = Self {
            eif: located(eif)?,
            directory: PathBuf::from(directory),
            listen: "127.0.0.1:0".to_owned(),
            vsock: PathBuf::from("vhost-device-vsock"),
            qemu: PathBuf::from("qemu-system-x86_64"),
            kvm: fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open("/dev/kvm")
                .is_ok(),
            memory_mib: 4096,
            cpus: 2,
            fault: None,
        };
        let number = |value: &str| {
            value
                .parse::<u32>()
                .map_err(|_| format!("{value} is not a number"))
        };
        let mut rest = rest.iter();
        while let Some(name) = rest.next() {
            let value = rest.next().ok_or_else(|| format!("{name} takes a value"))?;
            match *name {
                "--listen" => (*value).clone_into(&mut options.listen),
                "--vsock" => options.vsock = program(value)?,
                "--qemu" => options.qemu = program(value)?,
                "--accel" => {
                    options.kvm = match *value {
                        "kvm" => true,
                        "tcg" => false,
                        _ => return Err(format!("--accel takes kvm or tcg, not {value}")),
                    }
                }
                "--memory" => options.memory_mib = number(value)?,
                "--cpus" => options.cpus = number(value)?,
                "--fault" => options.fault = Some(Fault::named(value)?),
                _ => return Err(format!("unknown option {name}")),
            }
        }
        Ok(options)
    }
}

/// A path that still names its file after this process changes its directory.
fn located(path: &str) -> Result<PathBuf, String> {
    absolute(path).map_err(|error| format!("{path}: {error}"))
}

/// A program: a path, or a name to look up as the shell does.
fn program(name: &str) -> Result<PathBuf, String> {
    if name.contains('/') {
        located(name)
    } else {
        Ok(PathBuf::from(name))
    }
}

/// A process that ends when this value goes.
struct Stopped(Child);

impl Drop for Stopped {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Boot the EIF and serve its enclave until QEMU ends. It says `listening on ADDRESS` once
/// the TCP address of the enclave's port takes connections, which the enclave answers when it
/// waits for them.
/// # Errors
/// The EIF or a program cannot be used, QEMU fails, or the enclave's kernel does not boot.
pub fn run(options: &Options) -> Result<(), String> {
    let failed = |what: &str, error: &dyn std::fmt::Display| format!("{what}: {error}");
    let eif = Eif::read(&options.eif)?;
    let directory = &options.directory;
    fs::create_dir_all(directory)
        .and_then(|()| env::set_current_dir(directory))
        .map_err(|error| failed(&directory.display().to_string(), &error))?;
    // A Unix socket's path is at most 107 bytes. From here, every file has a relative name in
    // the directory, where this process and the ones that it starts run.
    let heartbeat_socket = format!("{VSOCK}_{HEARTBEAT_PORT}");
    removed(&[heartbeat_socket.as_str()])?;
    for (name, contents) in [("kernel", &eif.kernel), ("initrd", &eif.initrd())] {
        fs::write(name, contents).map_err(|error| failed(name, &error))?;
    }
    let cmdline = String::from_utf8(eif.cmdline.clone())
        .map_err(|error| failed("the EIF's command line", &error))?;
    let nsm_device = generic_device(&options.qemu)?;

    let heartbeat =
        UnixListener::bind(&heartbeat_socket).map_err(|error| failed(&heartbeat_socket, &error))?;
    thread::spawn(move || heartbeats(&heartbeat));
    let listener =
        TcpListener::bind(&options.listen).map_err(|error| failed(&options.listen, &error))?;
    let address = listener
        .local_addr()
        .map_err(|error| failed(&options.listen, &error))?;
    println!("listening on {address}");
    thread::spawn(move || {
        for client in listener.incoming().flatten() {
            // A connection that the enclave does not take, as before it has booted, just ends.
            thread::spawn(move || relay(client));
        }
    });

    let unmeasured = "the enclave's kernel could not measure its TSC";
    for boots in 1.. {
        if boot(options, &eif, &cmdline, nsm_device, boots)? {
            break;
        }
        if boots == BOOTS {
            return Err(format!(
                "{unmeasured} in {BOOTS} boots: is this machine busy?"
            ));
        }
        eprintln!("{unmeasured}: booting the enclave again");
    }
    Ok(())
}

/// Remove what an earlier run or boot left of `files`.
fn removed(files: &[&str]) -> Result<(), String> {
    for stale in files {
        match fs::remove_file(stale) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(format!("{stale}: {error}"));
            }
            _ => {}
        }
    }
    Ok(())
}

/// The boot of this number of the enclave, with its devices, until QEMU ends. It is false, and
/// QEMU is stopped, if the enclave's kernel says that it could not measure its TSC.
fn boot(
    options: &Options,
    eif: &Eif,
    cmdline: &str,
    nsm_device: &str,
    number: usize,
) -> Result<bool, String> {
    let failed =
        |what: &Path, error: &dyn std::fmt::Display| format!("{}: {error}", what.display());
    // The NSM of a boot removes its socket once its QEMU has gone, which can be after the next
    // boot has begun: each boot's NSM has a socket of its own name.
    let nsm_socket = format!("nsm.{number}.sock");
    removed(&[VSOCK, VSOCK_DEVICE, nsm_socket.as_str(), CONSOLE])?;
    let nsm = match options.fault {
        Some(Fault::Nsm(fault)) => Nsm::new(eif.pcrs()).failing(fault),
        _ => Nsm::new(eif.pcrs()),
    };
    let socket = PathBuf::from(&nsm_socket);
    thread::spawn(move || {
        if let Err(error) = device::serve(&socket, nsm) {
            eprintln!("the NSM: {error}");
        }
    });
    let vm = format!("guest-cid={ENCLAVE_CID},uds-path={VSOCK},socket={VSOCK_DEVICE}");
    let mut vsock = Command::new(&options.vsock)
        .args(["--vm", vm.as_str()])
        .stdin(Stdio::null())
        .spawn()
        .map(Stopped)
        .map_err(|error| failed(&options.vsock, &error))?;
    let started = Instant::now();
    while !(Path::new(&nsm_socket).exists() && Path::new(VSOCK_DEVICE).exists()) {
        if let Ok(Some(status)) = vsock.0.try_wait() {
            return Err(format!("{} ended: {status}", options.vsock.display()));
        }
        if started.elapsed() > STARTUP {
            return Err("the devices' sockets did not appear".to_owned());
        }
        thread::sleep(Duration::from_millis(20));
    }

    let mut qemu = Command::new(&options.qemu)
        .args(machine(options, cmdline, nsm_device, &nsm_socket))
        .stdin(Stdio::piped())
        .spawn()
        .map(Stopped)
        .map_err(|error| failed(&options.qemu, &error))?;
    // QEMU reads nothing from its input. The pipe closes when this boot or this process ends,
    // however it ends: a program that runs QEMU elsewhere, as in a container, can stop it then.
    let _open = qemu.0.stdin.take();
    let status = loop {
        if let Some(status) = qemu
            .0
            .try_wait()
            .map_err(|error| failed(&options.qemu, &error))?
        {
            break status;
        }
        let console = fs::read(CONSOLE).unwrap_or_default();
        match measured(&console) {
            Some(false) => return Ok(false),
            None if console.len() < FIRST_LINES => thread::sleep(Duration::from_millis(50)),
            // It has measured its TSC, or it is a kernel of other words.
            _ => {
                break qemu
                    .0
                    .wait()
                    .map_err(|error| failed(&options.qemu, &error))?;
            }
        }
    };
    if status.success() {
        Ok(true)
    } else {
        Err(format!("{} ended: {status}", options.qemu.display()))
    }
}

/// Whether the enclave's kernel has measured its TSC, once its console tells.
fn measured(console: &[u8]) -> Option<bool> {
    let console = String::from_utf8_lossy(console);
    if console.contains(UNMEASURED) {
        Some(false)
    } else if console.contains(MEASURED) {
        Some(true)
    } else {
        None
    }
}

/// QEMU's vhost-user device that takes any virtio device ID. QEMU has renamed it.
fn generic_device(qemu: &Path) -> Result<&'static str, String> {
    let output = Command::new(qemu)
        .args(["-device", "help"])
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("{}: {error}", qemu.display()))?;
    let devices = String::from_utf8_lossy(&output.stdout);
    ["vhost-user-test-device", "vhost-user-device"]
        .into_iter()
        .find(|name| devices.contains(&format!("name \"{name}\"")))
        .ok_or_else(|| format!("{} has no vhost-user device of any ID", qemu.display()))
}

/// QEMU's arguments: a microvm, whose devices are virtio-mmio devices as a Nitro enclave's are,
/// with the NSM and the vsock, and the memory shared with their vhost-user backends.
fn machine(options: &Options, cmdline: &str, nsm_device: &str, nsm_socket: &str) -> Vec<String> {
    let (memory, cpus) = (options.memory_mib, options.cpus);
    // Without KVM's clock, the enclave's kernel takes the TSC for unstable and keeps its time
    // in jiffies, which fall behind while the emulated processor is busy. The enclave's clock
    // runs on the kernel's between its readings of the NSM's, so it would lag the NSM's, and
    // the enclave would take a new document of a peer for one of the future. `tsc=reliable`
    // lets the kernel take the TSC, which QEMU derives from this machine's clock.
    let (accelerator, cpu, clock) = if options.kvm {
        ("kvm", "host", "")
    } else {
        ("tcg", "max", " tsc=reliable")
    };
    let mut arguments = Vec::new();
    let mut add = |words: &[&str]| arguments.extend(words.iter().map(|word| (*word).to_owned()));
    add(&["-M", "microvm,pcie=off,acpi=off,memory-backend=memory"]);
    add(&[
        "-object",
        &format!("memory-backend-memfd,id=memory,size={memory}M,share=on"),
    ]);
    add(&["-accel", accelerator, "-cpu", cpu]);
    add(&["-smp", &cpus.to_string(), "-m", &memory.to_string()]);
    add(&["-kernel", "kernel", "-initrd", "initrd"]);
    add(&["-append", &format!("{cmdline}{clock}")]);
    add(&["-chardev", &format!("socket,id=nsm,path={nsm_socket}")]);
    add(&[
        "-device",
        &format!(
            "{nsm_device},chardev=nsm,virtio-id={},num_vqs=1",
            device::VIRTIO_ID
        ),
    ]);
    add(&["-chardev", &format!("socket,id=vsock,path={VSOCK_DEVICE}")]);
    add(&["-device", "vhost-user-vsock-device,chardev=vsock"]);
    if options.fault == Some(Fault::VirtioRng) {
        add(&["-device", "virtio-rng-device"]);
    }
    add(&["-nic", "none", "-display", "none", "-monitor", "none"]);
    add(&["-serial", &format!("file:{CONSOLE}"), "-no-reboot"]);
    arguments
}

/// The parent's side of the heartbeat: an enclave's init sends one byte and waits for the same.
fn heartbeats(listener: &UnixListener) {
    for mut connection in listener.incoming().flatten() {
        let mut byte = [0];
        if connection.read_exact(&mut byte).is_ok() {
            let _ = connection.write_all(&byte);
        }
    }
}

/// Carry one TCP connection to the enclave's port and back, until both sides have closed.
fn relay(client: TcpStream) -> io::Result<()> {
    let mut enclave = UnixStream::connect(VSOCK)?;
    enclave.write_all(format!("CONNECT {ENCLAVE_PORT}\n").as_bytes())?;
    // The backend answers `OK` and a port in one line, and closes instead if the enclave
    // refuses.
    let (mut answer, mut byte) = (Vec::new(), [0]);
    while byte[0] != b'\n' && answer.len() < 32 {
        enclave.read_exact(&mut byte)?;
        answer.push(byte[0]);
    }
    if !answer.starts_with(b"OK ") {
        return Err(io::Error::other("the vsock backend refused"));
    }
    let (mut from_enclave, mut to_client) = (enclave.try_clone()?, client.try_clone()?);
    let back = thread::spawn(move || {
        let _ = io::copy(&mut from_enclave, &mut to_client);
        let _ = to_client.shutdown(Shutdown::Write);
    });
    let (mut client, mut enclave) = (client, enclave);
    let _ = io::copy(&mut client, &mut enclave);
    let _ = enclave.shutdown(Shutdown::Write);
    let _ = back.join();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options() {
        let options = Options::parse(
            "image.eif",
            "run",
            &[
                "--listen",
                "127.0.0.1:5005",
                "--accel",
                "tcg",
                "--cpus",
                "4",
                "--qemu",
                "bin/qemu",
            ],
        )
        .unwrap();
        assert!(options.eif.is_absolute() && options.eif.ends_with("image.eif"));
        assert!(options.qemu.is_absolute() && options.qemu.ends_with("bin/qemu"));
        assert_eq!(options.vsock, Path::new("vhost-device-vsock"));
        assert_eq!(
            (options.listen.as_str(), options.cpus),
            ("127.0.0.1:5005", 4)
        );
        let arguments = machine(
            &options,
            "console=ttyS0",
            "vhost-user-test-device",
            "nsm.1.sock",
        );
        assert!(arguments.contains(&"console=ttyS0 tsc=reliable".to_owned()));
        assert!(arguments.contains(&"socket,id=nsm,path=nsm.1.sock".to_owned()));
        assert!(
            arguments
                .contains(&"vhost-user-test-device,chardev=nsm,virtio-id=33,num_vqs=1".to_owned())
        );
        let rng = "virtio-rng-device".to_owned();
        assert!(options.fault.is_none() && !arguments.contains(&rng));
        for (name, fault) in [
            ("nsm-errors", Fault::Nsm(nsm::Fault::Errors)),
            ("unlocked-pcrs", Fault::Nsm(nsm::Fault::UnlockedPcrs)),
            (
                "broken-signatures",
                Fault::Nsm(nsm::Fault::BrokenSignatures),
            ),
            ("virtio-rng", Fault::VirtioRng),
        ] {
            let failing = Options::parse("image.eif", "run", &["--fault", name]).unwrap();
            assert_eq!(failing.fault, Some(fault));
            let arguments = machine(&failing, "", "vhost-user-test-device", "nsm.1.sock");
            assert_eq!(arguments.contains(&rng), fault == Fault::VirtioRng);
        }
        for refused in [
            &["--accel", "xen"][..],
            &["--cpus"],
            &["--other", "1"],
            &["--fault", "other"],
        ] {
            assert!(Options::parse("image.eif", "run", refused).is_err());
        }
    }

    #[test]
    fn console_tells_whether_kernel_measured_tsc() {
        let early = "[    0.000000] tsc: Fast TSC calibration failed\n\
                     [    0.000000] tsc: Unable to calibrate against PIT\n";
        assert_eq!(measured(early.as_bytes()), None);
        let booting = format!("{early}[    0.000000] tsc: Detected 2649.785 MHz processor\n");
        assert_eq!(measured(booting.as_bytes()), Some(true));
        let stuck = format!(
            "{early}[    0.000000] tsc: Marking TSC unstable due to could not calculate TSC khz\n"
        );
        assert_eq!(measured(stuck.as_bytes()), Some(false));
        assert_eq!(measured(&[0xff, b'\n']), None);
    }
}
