//! A client for zkvm-tee enclaves of any zkVM.
use crate::kms::Signature;
use std::{
    fmt,
    io::{self, Read, Write},
    marker::PhantomData,
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};
use zkvm_tee_protocol::{
    Booted, DEFAULT_MAX_FRAME, ErrorReport, FrameError, KmsRequest, PROTOCOL_VERSION, Request,
    Response, Sealing, StatusInfo, Zkvm, read_frame, write_frame,
};
use zkvm_tee_types::Evidence;

#[derive(Debug)]
pub enum ClientError {
    Io(std::io::Error),
    Frame(FrameError),
    /// The enclave closed the connection without answering.
    Closed,
    /// The enclave refused or failed the request.
    Enclave(ErrorReport),
    /// The enclave answered with another kind of response.
    Unexpected(&'static str),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "connect: {error}"),
            Self::Frame(error) => write!(f, "{error}"),
            Self::Closed => f.write_str("the enclave closed the connection"),
            Self::Enclave(report) => write!(f, "enclave: {report}"),
            Self::Unexpected(expected) => write!(f, "expected the {expected} response"),
        }
    }
}

impl std::error::Error for ClientError {}

impl From<FrameError> for ClientError {
    fn from(error: FrameError) -> Self {
        Self::Frame(error)
    }
}

/// Carries one request to an enclave of the zkVM `Z` and its response back.
pub trait Transport<Z: Zkvm> {
    /// # Errors
    /// Transport failures; an enclave error is a successful [`Response::Error`].
    fn call(&mut self, request: Request<Z>) -> Result<Response<Z>, ClientError>;
}

/// A framed byte stream: TCP, or vsock on Nitro.
pub struct Stream<S> {
    stream: S,
    max_frame: u32,
}

impl<S: Read + Write> Stream<S> {
    pub const fn new(stream: S, max_frame: u32) -> Self {
        Self { stream, max_frame }
    }
}

impl<S: Read + Write, Z: Zkvm> Transport<Z> for Stream<S> {
    fn call(&mut self, request: Request<Z>) -> Result<Response<Z>, ClientError> {
        write_frame(&mut self.stream, &request, self.max_frame)?;
        read_frame(&mut self.stream, self.max_frame)?.ok_or(ClientError::Closed)
    }
}

/// A client of an enclave of the zkVM `Z`, such as `zkvm_tee_risc0::Risc0`.
pub struct Client<T, Z> {
    transport: T,
    zkvm: PhantomData<Z>,
}

impl<Z: Zkvm> Client<Stream<TcpStream>, Z> {
    /// # Errors
    /// The connection fails.
    pub fn connect(address: impl ToSocketAddrs) -> Result<Self, ClientError> {
        let stream = TcpStream::connect(address).map_err(ClientError::Io)?;
        stream.set_nodelay(true).map_err(ClientError::Io)?;
        Ok(Self::new(Stream::new(stream, DEFAULT_MAX_FRAME)))
    }
}

/// A connection to an enclave: TCP, or vsock from a Nitro enclave's parent instance.
pub enum Connection {
    Tcp(TcpStream),
    #[cfg(target_os = "linux")]
    Vsock(vsock::VsockStream),
}

impl Connection {
    /// `address` is `vsock:CID:PORT` or a TCP `HOST:PORT`.
    fn open(address: &str) -> Result<Self, ClientError> {
        if let Some(vsock) = address.strip_prefix("vsock:") {
            return vsock_connect(vsock);
        }
        let stream = TcpStream::connect(address).map_err(ClientError::Io)?;
        stream.set_nodelay(true).map_err(ClientError::Io)?;
        Ok(Self::Tcp(stream))
    }

    /// Make each read and write fail after `timeout`.
    fn set_timeout(&self, timeout: Duration) -> io::Result<()> {
        match self {
            Self::Tcp(stream) => {
                stream.set_read_timeout(Some(timeout))?;
                stream.set_write_timeout(Some(timeout))
            }
            #[cfg(target_os = "linux")]
            Self::Vsock(stream) => {
                stream.set_read_timeout(Some(timeout))?;
                stream.set_write_timeout(Some(timeout))
            }
        }
    }
}

impl Read for Connection {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(stream) => stream.read(buf),
            #[cfg(target_os = "linux")]
            Self::Vsock(stream) => stream.read(buf),
        }
    }
}

impl Write for Connection {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(stream) => stream.write(buf),
            #[cfg(target_os = "linux")]
            Self::Vsock(stream) => stream.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Tcp(stream) => stream.flush(),
            #[cfg(target_os = "linux")]
            Self::Vsock(stream) => stream.flush(),
        }
    }
}

impl<Z: Zkvm> Client<Stream<Connection>, Z> {
    /// `address` is `vsock:CID:PORT` (a Nitro enclave, from its parent instance) or a TCP
    /// `HOST:PORT`.
    /// # Errors
    /// The address is malformed or the connection fails.
    pub fn open(address: &str) -> Result<Self, ClientError> {
        Ok(Self::new(Stream::new(
            Connection::open(address)?,
            DEFAULT_MAX_FRAME,
        )))
    }

    /// [`Client::open`], for a caller that must not wait for a silent enclave: each read and write
    /// of the connection fails after `timeout`.
    /// # Errors
    /// The address is malformed or the connection fails.
    pub fn open_with_timeout(address: &str, timeout: Duration) -> Result<Self, ClientError> {
        let connection = Connection::open(address)?;
        connection.set_timeout(timeout).map_err(ClientError::Io)?;
        Ok(Self::new(Stream::new(connection, DEFAULT_MAX_FRAME)))
    }
}

#[cfg(target_os = "linux")]
fn vsock_connect(address: &str) -> Result<Connection, ClientError> {
    let malformed = || {
        ClientError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("vsock address `{address}` is not CID:PORT"),
        ))
    };
    let (cid, port) = address.split_once(':').ok_or_else(malformed)?;
    let (cid, port) = (
        cid.parse().map_err(|_| malformed())?,
        port.parse().map_err(|_| malformed())?,
    );
    vsock::VsockStream::connect_with_cid_port(cid, port)
        .map(Connection::Vsock)
        .map_err(ClientError::Io)
}

#[cfg(not(target_os = "linux"))]
fn vsock_connect(_: &str) -> Result<Connection, ClientError> {
    Err(ClientError::Io(io::Error::new(
        io::ErrorKind::Unsupported,
        "vsock needs Linux",
    )))
}

impl<Z: Zkvm, T: Transport<Z>> Client<T, Z> {
    pub const fn new(transport: T) -> Self {
        Self {
            transport,
            zkvm: PhantomData,
        }
    }

    fn call(&mut self, request: Request<Z>) -> Result<Response<Z>, ClientError> {
        match self.transport.call(request)? {
            Response::Error(report) => Err(ClientError::Enclave(report)),
            response => Ok(response),
        }
    }

    /// Boot a waiting enclave with an ephemeral key, and return its generation document for the
    /// host to keep: the enclave does not serve it again.
    /// # Errors
    /// Transport or enclave errors, including an enclave that is already running or speaks
    /// another protocol.
    pub fn init(&mut self) -> Result<Evidence, ClientError> {
        let booted = self.init_sealed(None, &mut |_| Err("no KMS sealing was requested".into()))?;
        Ok(booted.document)
    }

    /// Boot a waiting enclave with, if given, a KMS sealing of its key: `sign`
    /// signs the enclave's KMS requests (`SigV4`). A generated key comes back sealed, for the
    /// host to store and pass to later boots.
    /// # Errors
    /// Transport or enclave errors, including an enclave that is already running or speaks
    /// another protocol.
    pub fn init_sealed(
        &mut self,
        sealing: Option<Sealing>,
        sign: &mut dyn FnMut(&KmsRequest) -> Signature,
    ) -> Result<Booted, ClientError> {
        let mut request = Request::Init {
            protocol: PROTOCOL_VERSION,
            sealing,
        };
        loop {
            match self.call(request)? {
                Response::Booted(booted) => return Ok(*booted),
                Response::Sign(kms) => {
                    let headers = sign(&kms).unwrap_or_else(|error| {
                        // The request is the enclave's text: printed as string literals. It
                        // is printed if it can be: the enclave is refused either way.
                        let _ = writeln!(
                            io::stderr(),
                            "not signing the KMS {:?} request: {error:?}",
                            kms.operation
                        );
                        Vec::new()
                    });
                    request = Request::Signed { headers };
                }
                _ => return Err(ClientError::Unexpected("booted")),
            }
        }
    }

    /// # Errors
    /// Transport or enclave errors; [`ClientError::Enclave`] names the node that failed, when the
    /// error is about one.
    pub fn attest(&mut self, request: Z::Attest) -> Result<Z::Attested, ClientError> {
        match self.call(Request::Attest(Box::new(request)))? {
            Response::Attested(attested) => Ok(*attested),
            _ => Err(ClientError::Unexpected("attested")),
        }
    }

    /// The protocol check, then the enclave's load and counters.
    /// # Errors
    /// Transport or enclave errors, including an enclave that is waiting for `Init` or speaks
    /// another protocol.
    pub fn status(&mut self) -> Result<StatusInfo, ClientError> {
        match self.call(Request::Status {
            protocol: PROTOCOL_VERSION,
        })? {
            Response::Status(status) => Ok(status),
            _ => Err(ClientError::Unexpected("status")),
        }
    }
}
