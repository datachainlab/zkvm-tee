//! Frame server: one thread per connection, requests on a connection answered in order. Before
//! boot, [`await_init`] waits for the host's `Init`, which says how to seal the key.
use crate::Enclave;
use zkvm_tee_attest::Platform;
use zkvm_tee_protocol::{
    Booted, DEFAULT_MAX_FRAME, Engine, ErrorCode, ErrorReport, FrameError, KmsRequest,
    PROTOCOL_VERSION, Request, Response, Sealing, Zkvm, read_frame, write_frame,
};

use std::{
    io::{self, Read, Write},
    marker::PhantomData,
    net::{TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

/// Bounds on frame I/O and open connections, shared by Init and the running server.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub max_frame: u32,
    /// Open connections at once; more are closed on accept.
    pub max_connections: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_frame: DEFAULT_MAX_FRAME,
            max_connections: 64,
        }
    }
}

/// Where host connections come from: vsock on Nitro, TCP on VM TEEs and in simulation.
pub trait Listener: Send + 'static {
    type Stream: Read + Write + Send + 'static;

    /// # Errors
    /// The listener failed; serving stops.
    fn accept(&self) -> io::Result<Self::Stream>;
}

/// A connection that sends nothing, or reads no response, for this long is closed. Execution
/// time does not count: the server neither reads nor writes while it executes.
pub const TCP_TIMEOUT: Duration = Duration::from_secs(300);

impl Listener for TcpListener {
    type Stream = TcpStream;

    fn accept(&self) -> io::Result<TcpStream> {
        let (stream, _) = Self::accept(self)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(TCP_TIMEOUT))?;
        stream.set_write_timeout(Some(TCP_TIMEOUT))?;
        Ok(stream)
    }
}

/// Serve until the listener fails. At most `config.max_connections` connections are open at once;
/// further connections are closed on accept.
/// # Errors
/// The listener's accept error.
pub fn serve<P, E, L>(enclave: &Arc<Enclave<P, E>>, listener: &L, config: Config) -> io::Result<()>
where
    P: Platform,
    E: Engine + 'static,
    L: Listener,
{
    let open = Arc::new(AtomicUsize::new(0));
    loop {
        let stream = listener.accept()?;
        let Some(guard) = Open::acquire(&open, config.max_connections) else {
            drop(stream);
            continue;
        };
        let enclave = Arc::clone(enclave);
        thread::spawn(move || {
            // Errors, and even panics, end only this connection; the guard frees its place.
            let _guard = guard;
            let _ = connection(&enclave, stream, config.max_frame);
        });
    }
}

/// One open connection, counted until dropped.
struct Open(Arc<AtomicUsize>);

impl Open {
    // `try_update` is this method's name from Rust 1.95, above the minimum that the package
    // declares.
    #[allow(deprecated)]
    fn acquire(open: &Arc<AtomicUsize>, max: usize) -> Option<Self> {
        open.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |count| {
            (count < max).then_some(count + 1)
        })
        .ok()
        .map(|_| Self(Arc::clone(open)))
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A connection that sent `Init`, waiting for the booted enclave's answer. `Z` is the zkVM of
/// the enclave's protocol.
pub struct PendingInit<S, Z> {
    /// How to seal the key, if at all.
    pub sealing: Option<Sealing>,
    stream: S,
    max_frame: u32,
    zkvm: PhantomData<Z>,
}

impl<S: Read + Write, Z: Zkvm> PendingInit<S, Z> {
    /// Have the host sign a KMS request, on the `Init` connection.
    /// # Errors
    /// The connection fails, or the host does not sign.
    pub fn sign(&mut self, request: KmsRequest) -> Result<Vec<(String, String)>, String> {
        write_frame(
            &mut self.stream,
            &Response::<Z>::Sign(request),
            self.max_frame,
        )
        .map_err(|error| error.to_string())?;
        match read_frame::<_, Request<Z>>(&mut self.stream, self.max_frame) {
            Ok(Some(Request::Signed { headers })) if !headers.is_empty() => Ok(headers),
            Ok(Some(Request::Signed { .. })) => Err("the host did not sign the request".into()),
            Ok(Some(_)) => Err("the host answered a KMS request with another request".into()),
            Ok(None) => Err("the host closed the connection".into()),
            Err(error) => Err(error.to_string()),
        }
    }

    /// Answer `Init` with the prepared boot payload or error.
    /// # Errors
    /// The connection failed.
    pub fn answer(mut self, booted: Result<Booted, ErrorReport>) -> Result<(), FrameError> {
        let response: Response<Z> = match booted {
            Ok(booted) => Response::Booted(Box::new(booted)),
            Err(error) => Response::Error(error),
        };
        write_frame(&mut self.stream, &response, self.max_frame)
    }

    /// Refuse `Init` without booting, e.g. a sealing this enclave cannot do.
    /// # Errors
    /// The connection failed.
    pub fn refuse(mut self, reason: &str) -> Result<(), FrameError> {
        let response = Response::<Z>::Error(ErrorReport::new(ErrorCode::Request, None, reason));
        write_frame(&mut self.stream, &response, self.max_frame)
    }
}

/// Before boot, wait for `Init`. The enclave has no key yet, so every other request is
/// refused. One connection is served at a time: only the host talks to a booting
/// enclave, and a host that stalls only delays its own enclave.
/// # Errors
/// The listener's accept error.
pub fn await_init<Z: Zkvm, L: Listener>(
    listener: &L,
    config: Config,
) -> io::Result<PendingInit<L::Stream, Z>> {
    let max_frame = config.max_frame;
    loop {
        let mut stream = listener.accept()?;
        loop {
            let refusal: Response<Z> = match read_frame::<_, Request<Z>>(&mut stream, max_frame) {
                Ok(Some(Request::Init { protocol, sealing })) if protocol == PROTOCOL_VERSION => {
                    return Ok(PendingInit {
                        sealing,
                        stream,
                        max_frame,
                        zkvm: PhantomData,
                    });
                }
                Ok(Some(Request::Init { protocol, .. } | Request::Status { protocol }))
                    if protocol != PROTOCOL_VERSION =>
                {
                    Response::Error(ErrorReport::new(
                        ErrorCode::Protocol,
                        None,
                        &format!(
                            "protocol {protocol} is not supported; this enclave speaks {PROTOCOL_VERSION}"
                        ),
                    ))
                }
                Ok(Some(_)) => Response::Error(ErrorReport::new(
                    ErrorCode::Protocol,
                    None,
                    "the enclave waits for Init",
                )),
                Ok(None) | Err(FrameError::Io(_)) => break,
                Err(error) => {
                    let _ = write_frame(&mut stream, &protocol_error::<Z>(&error), max_frame);
                    break;
                }
            };
            if write_frame(&mut stream, &refusal, max_frame).is_err() {
                break;
            }
        }
    }
}

fn protocol_error<Z: Zkvm>(error: &FrameError) -> Response<Z> {
    Response::Error(ErrorReport::new(
        ErrorCode::Protocol,
        None,
        &error.to_string(),
    ))
}

fn connection<P: Platform, E: Engine, S: Read + Write>(
    enclave: &Enclave<P, E>,
    mut stream: S,
    max: u32,
) -> Result<(), FrameError> {
    loop {
        let request = match read_frame::<_, Request<E::Zkvm>>(&mut stream, max) {
            Ok(Some(request)) => request,
            Ok(None) => return Ok(()),
            Err(error @ FrameError::Io(_)) => return Err(error),
            // The stream may hold the rest of a bad frame: answer, then close.
            Err(error) => {
                let _ = write_frame(&mut stream, &protocol_error::<E::Zkvm>(&error), max);
                return Err(error);
            }
        };
        match write_frame(&mut stream, &enclave.handle(request), max) {
            Err(error @ FrameError::TooLarge { .. }) => {
                write_frame(&mut stream, &protocol_error::<E::Zkvm>(&error), max)?;
            }
            result => result?,
        }
    }
}
