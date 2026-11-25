//! Development enclave: the zkvm-tee runtime on a simulated NSM, served over TCP.
//!
//! Prints `listening on ADDRESS` once it accepts connections. Like a Nitro enclave, it waits for
//! the host's `Init`, unless `--boot` says not to: then it writes its generation document to the
//! `--document` file, which the host would otherwise have from `Init`. Its documents are Nitro documents under the
//! simulation root, whose key is public, so verifiers of real enclaves (the AWS Nitro root)
//! reject them; it trusts only the simulation root for peers. Every instance of the same build
//! and executor has the same simulated PCR0 to PCR2, so instances accept each other's claim
//! documents as peers.
use anyhow::{Context, Result, bail};
use std::{
    io::{self, Write},
    net::TcpListener,
    path::PathBuf,
    sync::Arc,
};
use zkvm_tee_attest::{Ephemeral, Verifiers};
use zkvm_tee_enclave::server::Config as ServerConfig;
use zkvm_tee_enclave::{Config, Enclave, await_init, serve};
use zkvm_tee_nitro::{
    SimulatedNitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::Engine;
use zkvm_tee_worker::Worker;

fn usage(name: &str) -> String {
    format!(
        "usage: {name} (sim build) [--listen ADDRESS] [--worker PATH] [--boot --document FILE]
  --listen    default 127.0.0.1:0 (an ephemeral port)
  --worker    the worker binary: each execution runs in a new, confined process of it
              (default: in this process)
  --boot      boot at once, instead of waiting for the host's Init
  --document  with --boot, where to write the generation document"
    )
}

struct Options {
    listen: String,
    worker: Option<PathBuf>,
    /// `--boot`, with the `--document` file.
    boot: Option<PathBuf>,
}

fn options(name: &str) -> Result<Options> {
    let mut options = Options {
        listen: "127.0.0.1:0".into(),
        worker: None,
        boot: None,
    };
    let (mut boot, mut document) = (false, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--listen" => options.listen = args.next().with_context(|| usage(name))?,
            "--worker" => options.worker = Some(args.next().with_context(|| usage(name))?.into()),
            "--boot" => boot = true,
            "--document" => document = Some(args.next().with_context(|| usage(name))?.into()),
            _ => bail!("{}", usage(name)),
        }
    }
    options.boot = match (boot, document) {
        (true, Some(document)) => Some(document),
        (false, None) => None,
        _ => bail!("{}", usage(name)),
    };
    Ok(options)
}

/// Run the simulator of the program `name` until its listener fails. `identity` stands in for
/// the measurement of an enclave image (the program and its executor): the simulated PCRs are
/// its digests. `worker` makes the zkVM's engine on the `--worker` binary, `in_process` the one
/// that executes in this process when there is none.
/// # Errors
/// Bad arguments, the listener, `Init`, the engine or the boot failed.
pub fn run<W, I>(
    name: &str,
    identity: &str,
    worker: impl FnOnce(Worker) -> Result<W>,
    in_process: impl FnOnce() -> Result<I>,
) -> Result<()>
where
    W: Engine + 'static,
    I: Engine<Zkvm = W::Zkvm> + 'static,
{
    let options = options(name)?;
    if let Some(binary) = &options.worker {
        println!("executor worker {}", binary.display());
        serve_with(|| worker(Worker::new(binary)), identity, &options)
    } else {
        println!("executor in-process");
        serve_with(in_process, identity, &options)
    }
}

fn serve_with<E: Engine + 'static>(
    engine: impl FnOnce() -> Result<E>,
    identity: &str,
    options: &Options,
) -> Result<()> {
    let platform = SimulatedNsm::new(SimulatedNsm::pcrs(identity), Clock::System);
    let verifiers = Verifiers::default().with(SimulatedNitroVerifier);
    let config = Config::default();
    let server = ServerConfig::default();
    let listener = TcpListener::bind(&options.listen)?;
    let mut stdout = io::stdout();
    writeln!(stdout, "listening on {}", listener.local_addr()?)?;
    stdout.flush()?;
    let pending = if options.boot.is_some() {
        None
    } else {
        let pending = await_init::<E::Zkvm, _>(&listener, server)?;
        if pending.sealing.is_some() {
            pending.refuse("a simulated enclave cannot seal keys with KMS")?;
            bail!("Init asked for KMS sealing");
        }
        Some(pending)
    };
    let engine = match engine() {
        Ok(engine) => engine,
        Err(error) => {
            if let Some(pending) = pending {
                pending.refuse(&format!("{error:#}"))?;
            }
            return Err(error);
        }
    };
    let booted = Enclave::boot(platform, verifiers, engine, &mut Ephemeral, config);
    let enclave = if let Some(pending) = pending {
        crate::answer_boot(pending, booted, None)?
    } else {
        let (enclave, evidence) = booted?;
        if let Some(document) = &options.boot {
            std::fs::write(document, &evidence.document)
                .with_context(|| format!("write {}", document.display()))?;
            writeln!(stdout, "document {}", document.display())?;
        }
        enclave
    };
    writeln!(stdout, "signer 0x{}", hex::encode(enclave.signer()))?;
    writeln!(stdout, "measurement {}", enclave.measurement().digest())?;
    stdout.flush()?;
    serve(&Arc::new(enclave), &listener, server)?;
    Ok(())
}
