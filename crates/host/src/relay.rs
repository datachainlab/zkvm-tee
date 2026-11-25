//! The enclave's way to KMS. A Nitro enclave has no network: it opens its TLS connections to KMS
//! through a vsock port of its parent. [`while_relaying`] carries them to the KMS endpoint of the
//! key's region while the host boots the enclave, as AWS's `vsock-proxy` does, so that no separate
//! proxy has to run. It sees only the TLS records that the enclave exchanges with KMS: the enclave
//! checks KMS's certificate and terminates TLS itself.
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs},
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

/// Connections relayed at once; further ones are closed.
const CONNECTIONS: usize = 16;
/// How often the relay looks for a new connection, or for the end of the work.
const POLL: Duration = Duration::from_millis(20);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// A byte stream that the relay reads and writes from two threads, and closes.
pub trait Duplex: Read + Write + Send + Sized + 'static {
    /// # Errors
    /// The stream could not be cloned.
    fn try_clone(&self) -> io::Result<Self>;
    /// # Errors
    /// The stream could not be shut down.
    fn shutdown(&self, how: Shutdown) -> io::Result<()>;
}

impl Duplex for TcpStream {
    fn try_clone(&self) -> io::Result<Self> {
        Self::try_clone(self)
    }

    fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        Self::shutdown(self, how)
    }
}

#[cfg(target_os = "linux")]
impl Duplex for vsock::VsockStream {
    fn try_clone(&self) -> io::Result<Self> {
        Self::try_clone(self)
    }

    fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        Self::shutdown(self, how)
    }
}

/// Where the enclave's connections arrive.
pub trait Incoming: Sync {
    type Stream: Duplex;
    /// A waiting connection, or `None` if none waits; never blocks. A connection from a peer
    /// other than the enclave is refused here.
    /// # Errors
    /// The listener failed.
    fn poll(&self) -> io::Result<Option<Self::Stream>>;
}

/// The parent's vsock port, for one enclave.
#[cfg(target_os = "linux")]
pub struct VsockPort {
    listener: vsock::VsockListener,
    enclave: u32,
}

#[cfg(target_os = "linux")]
impl VsockPort {
    /// Listen on `port` of the parent for the enclave of CID `enclave`.
    /// # Errors
    /// The port could not be bound, for example because a `vsock-proxy` listens on it.
    pub fn bind(port: u32, enclave: u32) -> io::Result<Self> {
        let listener = vsock::VsockListener::bind_with_cid_port(vsock::VMADDR_CID_ANY, port)?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener, enclave })
    }
}

#[cfg(target_os = "linux")]
impl Incoming for VsockPort {
    type Stream = vsock::VsockStream;

    fn poll(&self) -> io::Result<Option<Self::Stream>> {
        loop {
            match self.listener.accept() {
                Ok((stream, peer)) if peer.cid() == self.enclave => {
                    stream.set_nonblocking(false)?;
                    return Ok(Some(stream));
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(None),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }
}

/// A TCP listener stands for the enclave's port in tests.
impl Incoming for TcpListener {
    type Stream = TcpStream;

    fn poll(&self) -> io::Result<Option<Self::Stream>> {
        self.set_nonblocking(true)?;
        match self.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false)?;
                Ok(Some(stream))
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

/// Run `work` while relaying each connection from `incoming` to `upstream` (`HOST:PORT`, the
/// KMS endpoint and port 443), and return what it returns. When `work` returns or panics, the
/// relay stops and closes every connection it relays.
///
/// Up to 16 connections are relayed at once. A connection that the upstream does not take is
/// closed.
pub fn while_relaying<I: Incoming, T>(incoming: &I, upstream: &str, work: impl FnOnce() -> T) -> T {
    let relay = Relay {
        stop: AtomicBool::new(false),
        open: Mutex::new(Open::default()),
    };
    thread::scope(|scope| {
        // The scope waits for the relay's threads, which run until the relay stops.
        let _stop = Stop(&relay);
        scope.spawn(|| relay.accept(scope, incoming, upstream));
        work()
    })
}

/// Stops the relay when dropped, however the work ends.
struct Stop<'a>(&'a Relay);

impl Drop for Stop<'_> {
    fn drop(&mut self) {
        self.0.stop();
    }
}

/// Clones of the open connections' streams, to close them when the relay stops.
#[derive(Default)]
struct Open {
    next: u64,
    streams: HashMap<u64, Box<dyn FnOnce() + Send>>,
}

struct Relay {
    stop: AtomicBool,
    open: Mutex<Open>,
}

impl Relay {
    fn accept<'scope, I: Incoming>(
        &'scope self,
        scope: &'scope thread::Scope<'scope, '_>,
        incoming: &'scope I,
        upstream: &'scope str,
    ) {
        while !self.stop.load(Ordering::Acquire) {
            match incoming.poll() {
                Ok(Some(enclave)) => {
                    if let Some(id) = self.register(&enclave) {
                        scope.spawn(move || {
                            relay_one(enclave, upstream, |kms| self.add(id, kms));
                            self.remove(id);
                        });
                    }
                }
                Ok(None) => thread::sleep(POLL),
                Err(_) => return,
            }
        }
    }

    /// Track a new connection, unless the relay stops or has too many: then close it.
    fn register<S: Duplex>(&self, enclave: &S) -> Option<u64> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let clone = enclave.try_clone().ok();
        let (Some(clone), false, true) = (
            clone,
            self.stop.load(Ordering::Acquire),
            open.streams.len() < CONNECTIONS,
        ) else {
            let _ = enclave.shutdown(Shutdown::Both);
            return None;
        };
        let id = open.next;
        open.next += 1;
        open.streams.insert(
            id,
            Box::new(move || {
                let _ = clone.shutdown(Shutdown::Both);
            }),
        );
        Some(id)
    }

    /// Track the upstream half of connection `id` too; false if the relay stopped meanwhile.
    fn add(&self, id: u64, kms: &TcpStream) -> bool {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let (Some(previous), Ok(clone)) = (open.streams.remove(&id), kms.try_clone()) else {
            return false;
        };
        open.streams.insert(
            id,
            Box::new(move || {
                previous();
                let _ = clone.shutdown(Shutdown::Both);
            }),
        );
        true
    }

    fn remove(&self, id: u64) {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.streams.remove(&id);
    }

    /// Stop accepting and close every open connection, so that their threads end.
    fn stop(&self) {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        self.stop.store(true, Ordering::Release);
        for (_, close) in open.streams.drain() {
            close();
        }
    }
}

/// Carry one connection both ways until either side ends it. `track` registers the upstream
/// connection; it returns false if the relay stopped first.
fn relay_one<S: Duplex>(enclave: S, upstream: &str, track: impl FnOnce(&TcpStream) -> bool) {
    let Ok(kms) = connect(upstream) else {
        let _ = enclave.shutdown(Shutdown::Both);
        return;
    };
    let (Ok(mut from_enclave), Ok(mut to_kms), true) =
        (enclave.try_clone(), kms.try_clone(), track(&kms))
    else {
        let _ = enclave.shutdown(Shutdown::Both);
        let _ = kms.shutdown(Shutdown::Both);
        return;
    };
    let (mut to_enclave, mut from_kms) = (enclave, kms);
    thread::scope(|scope| {
        scope.spawn(|| {
            let _ = io::copy(&mut from_enclave, &mut to_kms);
            let _ = to_kms.shutdown(Shutdown::Write);
        });
        let _ = io::copy(&mut from_kms, &mut to_enclave);
        let _ = to_enclave.shutdown(Shutdown::Write);
    });
}

fn connect(upstream: &str) -> io::Result<TcpStream> {
    let mut last = io::Error::new(io::ErrorKind::NotFound, format!("{upstream}: no address"));
    for address in upstream.to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(error) => last = error,
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::BufRead as _, net::SocketAddr, panic, sync::mpsc};

    /// An upstream that answers each line with the line reversed, until the client closes.
    fn upstream() -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let stream = stream.unwrap();
                thread::spawn(move || {
                    let mut writer = stream.try_clone().unwrap();
                    for line in io::BufReader::new(stream).lines() {
                        let reversed: String = line.unwrap().chars().rev().collect();
                        writeln!(writer, "{reversed}").unwrap();
                    }
                });
            }
        });
        address
    }

    fn exchange(stream: &mut TcpStream, line: &str) -> String {
        writeln!(stream, "{line}").unwrap();
        let mut answer = String::new();
        io::BufReader::new(stream.try_clone().unwrap())
            .read_line(&mut answer)
            .unwrap();
        answer.trim_end().to_owned()
    }

    #[test]
    fn connections_are_carried_both_ways_while_the_work_runs() {
        let upstream = upstream().to_string();
        let port = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = port.local_addr().unwrap();
        let answers = while_relaying(&port, &upstream, || {
            let mut first = TcpStream::connect(address).unwrap();
            let mut second = TcpStream::connect(address).unwrap();
            [
                exchange(&mut first, "kms"),
                exchange(&mut second, "tls"),
                exchange(&mut first, "again"),
            ]
        });
        assert_eq!(answers, ["smk", "slt", "niaga"]);
    }

    #[test]
    fn the_relay_closes_its_connections_when_the_work_ends() {
        let upstream = upstream().to_string();
        let port = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = port.local_addr().unwrap();
        let mut open = while_relaying(&port, &upstream, || {
            let mut stream = TcpStream::connect(address).unwrap();
            assert_eq!(exchange(&mut stream, "open"), "nepo");
            stream
        });
        // The relay closed the connection, so the stream reads its end.
        let mut rest = Vec::new();
        open.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        assert_eq!(open.read_to_end(&mut rest).unwrap(), 0);
    }

    #[test]
    fn a_panic_in_the_work_stops_the_relay() {
        let (ended, end) = mpsc::channel();
        thread::spawn(move || {
            let port = TcpListener::bind("127.0.0.1:0").unwrap();
            let outcome = panic::catch_unwind(|| {
                while_relaying::<_, ()>(&port, "127.0.0.1:9", || panic!("the work failed"));
            });
            ended.send(outcome.is_err()).unwrap();
        });
        // A relay that does not stop keeps the work's panic from returning.
        assert_eq!(end.recv_timeout(Duration::from_secs(5)), Ok(true));
    }

    #[test]
    fn a_connection_the_upstream_refuses_is_closed() {
        // A port that nothing listens on.
        let closed = TcpListener::bind("127.0.0.1:0").unwrap();
        let upstream = closed.local_addr().unwrap().to_string();
        drop(closed);
        let port = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = port.local_addr().unwrap();
        let read = while_relaying(&port, &upstream, || {
            let mut stream = TcpStream::connect(address).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut rest = Vec::new();
            stream.read_to_end(&mut rest).map(|_| rest.len())
        });
        assert_eq!(read.unwrap(), 0);
    }
}
