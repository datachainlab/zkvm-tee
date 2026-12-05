//! The zkvm-tee enclave for AWS Nitro: the NSM platform, a confined worker process per execution,
//! and vsock to the parent instance.
//!
//! Its arguments are the image's command, so PCR2 measures them with the binaries. It waits for
//! the parent's `Init`, and only then obtains its key: generated, or, with KMS sealing,
//! generated and sealed under a KMS key that the enclave creates, or restored from a sealed key.
//! KMS requests go over this enclave's TLS through the parent's vsock proxy, and the parent
//! signs them on the `Init` connection.
//! Peers' claim documents are verified under the root of this enclave's own NSM documents, which
//! on Nitro is the AWS Nitro root, and must name this enclave's measurement. The enclave names
//! no root, and takes none from its parent. Output goes to the console, which only a debug
//! enclave shows.
use anyhow::{Context, Result, bail};
use std::{io, path::PathBuf, sync::Arc};
use vsock::{VMADDR_CID_ANY, VsockListener, VsockStream};
use zkvm_tee_attest::{Ephemeral, Verifiers};
use zkvm_tee_enclave::server::Config as ServerConfig;
use zkvm_tee_enclave::{Config, Enclave, Listener, PendingInit, TCP_TIMEOUT, await_init, serve};
use zkvm_tee_kms::{Connect, Kms, KmsKeys, Location, Operation, Signer};
use zkvm_tee_nitro::{NitroVerifier, NsmPlatform};
use zkvm_tee_protocol::{Engine, KmsRequest, Zkvm};
use zkvm_tee_worker::Worker;

/// The parent instance, from inside a Nitro enclave.
const PARENT_CID: u32 = 3;

fn usage(name: &str) -> String {
    format!(
        "usage: {name} --port PORT --worker PATH
  --port    vsock port to listen on
  --worker  the worker binary: each execution runs in a new, confined process of it"
    )
}

struct Options {
    port: u32,
    worker: PathBuf,
}

fn options(name: &str) -> Result<Options> {
    let (mut port, mut worker) = (None, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => port = Some(args.next().with_context(|| usage(name))?.parse()?),
            "--worker" => worker = Some(args.next().with_context(|| usage(name))?.into()),
            _ => bail!("{}", usage(name)),
        }
    }
    Ok(Options {
        port: port.with_context(|| usage(name))?,
        worker: worker.with_context(|| usage(name))?,
    })
}

/// Connections from the parent instance.
struct Vsock(VsockListener);

impl Listener for Vsock {
    type Stream = VsockStream;

    fn accept(&self) -> io::Result<VsockStream> {
        // Set CLOEXEC atomically with accept: another thread may start a worker at any time.
        let stream = VsockStream::from(rustix::net::accept_with(
            &self.0,
            rustix::net::SocketFlags::CLOEXEC,
        )?);
        stream.set_read_timeout(Some(TCP_TIMEOUT))?;
        stream.set_write_timeout(Some(TCP_TIMEOUT))?;
        Ok(stream)
    }
}

/// The parent signs KMS requests, on the `Init` connection.
struct Parent<'a, Z: Zkvm>(&'a mut PendingInit<VsockStream, Z>);

impl<Z: Zkvm> Signer for Parent<'_, Z> {
    fn sign(
        &mut self,
        operation: Operation,
        region: &str,
        body: &[u8],
    ) -> Result<Vec<(String, String)>, String> {
        self.0.sign(KmsRequest {
            operation: operation.name().into(),
            region: region.into(),
            body: body.to_vec(),
        })
    }
}

/// The parent's vsock proxy to the KMS endpoint.
struct Proxy(u32);

impl Connect for Proxy {
    type Stream = VsockStream;

    fn connect(&self) -> io::Result<VsockStream> {
        let stream = VsockStream::connect_with_cid_port(PARENT_CID, self.0)?;
        stream.set_read_timeout(Some(TCP_TIMEOUT))?;
        stream.set_write_timeout(Some(TCP_TIMEOUT))?;
        Ok(stream)
    }
}

/// Run the enclave of the program `name` until its listener fails. `engine` makes the zkVM's
/// engine on the `--worker` binary, once the parent's `Init` has come; if it fails, `Init` is
/// refused.
/// # Errors
/// The arguments are bad, or the platform, the listener, `Init`, the engine or the boot failed.
pub fn run<E: Engine + 'static>(
    name: &str,
    engine: impl FnOnce(Worker) -> Result<E>,
) -> Result<()> {
    crate::startup::harden()?;
    let options = options(name)?;
    // One clock for the runtime and for the KMS client: the platform's.
    let platform = Arc::new(NsmPlatform::open()?);
    let root = platform.root().clone();
    println!("NSM root {}", hex::encode(root.sha256()));
    let verifiers = Verifiers::default().with(NitroVerifier::new(root));
    let config = Config::default();
    let server = ServerConfig::default();
    let listener = Vsock(VsockListener::bind_with_cid_port(
        VMADDR_CID_ANY,
        options.port,
    )?);
    println!("listening on vsock port {}, waiting for Init", options.port);
    let mut pending = await_init::<E::Zkvm, _>(&listener, server)?;
    let engine = match engine(Worker::new(&options.worker)) {
        Ok(engine) => engine,
        Err(error) => {
            pending.refuse(&format!("{error:#}"))?;
            return Err(error);
        }
    };
    let (booted, sealed) = match pending.sealing.take() {
        None => (
            Enclave::boot(platform, verifiers, engine, &mut Ephemeral, config),
            None,
        ),
        Some(sealing) => {
            let location = match Location::new(&sealing.account, &sealing.region) {
                Ok(location) => location,
                Err(error) => {
                    pending.refuse(&error.to_string())?;
                    bail!("{error}");
                }
            };
            let kms = Kms::new(
                location,
                Parent(&mut pending),
                Proxy(sealing.proxy_port),
                platform.clone(),
            );
            let mut keys = KmsKeys::new(kms, sealing.sealed);
            let booted = Enclave::boot(platform, verifiers, engine, &mut keys, config);
            (booted, keys.take_generated())
        }
    };
    let enclave = crate::answer_boot(pending, booted, sealed)?;
    println!("signer 0x{}", hex::encode(enclave.signer()));
    serve(&Arc::new(enclave), &listener, server)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::{
            fd::{AsRawFd, OwnedFd},
            linux::net::SocketAddrExt,
            unix::net::{SocketAddr, UnixListener, UnixStream},
        },
        process::Command,
    };

    #[test]
    fn accepted_connection_is_closed_on_exec() {
        const CHILD_FD: &str = "ZKVM_TEE_TEST_ACCEPTED_FD";
        const CHILD_SOCKET: &str = "ZKVM_TEE_TEST_ACCEPTED_SOCKET";
        if let Some(fd) = std::env::var_os(CHILD_FD) {
            let path = PathBuf::from("/proc/self/fd").join(fd);
            let expected = PathBuf::from(std::env::var_os(CHILD_SOCKET).unwrap());
            assert_ne!(std::fs::read_link(path).ok(), Some(expected));
            return;
        }
        // Exercise the actual accept path with an AF_UNIX socket so CI needs no Nitro device.
        // accept4 and the close-on-exec flag have the same semantics for both socket families.
        let address =
            SocketAddr::from_abstract_name(format!("zkvm-tee-accept-{}", std::process::id()))
                .unwrap();
        let listener = UnixListener::bind_addr(&address).unwrap();
        let listener = Vsock(VsockListener::from(OwnedFd::from(listener)));
        let _peer = UnixStream::connect_addr(&address).unwrap();
        let accepted = listener.accept().unwrap();
        assert!(
            rustix::io::fcntl_getfd(&accepted)
                .unwrap()
                .contains(rustix::io::FdFlags::CLOEXEC)
        );
        let fd = accepted.as_raw_fd().to_string();
        let socket = std::fs::read_link(PathBuf::from("/proc/self/fd").join(&fd)).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "nitro::tests::accepted_connection_is_closed_on_exec",
                "--nocapture",
            ])
            .env(CHILD_FD, fd)
            .env(CHILD_SOCKET, socket)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}
