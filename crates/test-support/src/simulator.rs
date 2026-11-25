//! Process and socket setup shared by the two real-coordinator simulation test suites.
use std::{
    io::{self, BufRead, BufReader, Read},
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Duration,
};

/// The binary that the environment variable `variable` names, or else the one at `fallback`.
/// # Panics
/// If no file is there.
#[must_use]
pub fn binary(variable: &str, fallback: &str) -> PathBuf {
    let binary = std::env::var_os(variable).map_or_else(|| PathBuf::from(fallback), PathBuf::from);
    assert!(
        binary.is_file(),
        "binary not found at {}; build the simulation and worker test binaries with make test, \
         or set {variable}",
        binary.display()
    );
    binary
}

/// Stop the simulator and its output reader even when an assertion or socket operation fails.
pub struct Simulator {
    child: Child,
    output: Option<JoinHandle<()>>,
}

impl Drop for Simulator {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(output) = self.output.take() {
            let _ = output.join();
        }
    }
}

/// Start `executable` as a simulator on a free local port, and wait for the address that it
/// announces.
/// # Panics
/// If the simulator does not start, or does not announce a listener within `timeout`.
#[must_use]
pub fn start(executable: &Path, timeout: Duration) -> (Simulator, SocketAddr) {
    let mut command = Command::new(executable);
    // Both enclaves refuse their VM's environment variables.
    command
        .args(["--listen", "127.0.0.1:0"])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    let mut simulator = Simulator {
        child: command.spawn().expect("start simulation binary"),
        output: None,
    };
    let stdout = simulator.child.stdout.take().expect("simulator stdout");
    let (sender, receiver) = mpsc::channel();
    simulator.output = Some(thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let listening = loop {
            let mut line = String::new();
            match reader.by_ref().take(4097).read_line(&mut line) {
                Ok(0) => break Err("simulator exited before announcing its listener".to_owned()),
                Ok(_) if line.len() > 4096 || !line.ends_with('\n') => {
                    break Err(
                        "simulator emitted an oversized or incomplete startup line".to_owned()
                    );
                }
                Ok(_) => {
                    if let Some(listen) = line.trim().strip_prefix("listening on ") {
                        break listen
                            .parse::<SocketAddr>()
                            .map_err(|error| format!("listener address: {error}"));
                    }
                }
                Err(error) => break Err(format!("read simulator stdout: {error}")),
            }
        };
        let _ = sender.send(listening);
        let _ = io::copy(&mut reader, &mut io::sink());
    }));
    let address = receiver
        .recv_timeout(timeout)
        .expect("simulator did not announce a listener before the deadline")
        .expect("simulator startup failed");
    (simulator, address)
}

/// Connect to a simulator, with `timeout` for the connection and for each read and write.
/// # Panics
/// If the connection fails.
#[must_use]
pub fn connect(address: SocketAddr, timeout: Duration) -> TcpStream {
    let stream = TcpStream::connect_timeout(&address, timeout).expect("connect to simulator");
    stream.set_read_timeout(Some(timeout)).unwrap();
    stream.set_write_timeout(Some(timeout)).unwrap();
    stream.set_nodelay(true).unwrap();
    stream
}
