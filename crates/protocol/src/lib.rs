//! Messages between a zkvm-tee host and its enclave, and their framing, for any zkVM.
//!
//! A frame is a `u32` big-endian payload length followed by a postcard payload. The reader
//! compares the length with its limit before reading, grows its buffer only as bytes arrive,
//! and rejects trailing bytes. Nothing here is trusted by the enclave: it validates every
//! request and derives every claim itself. A client recomputes the claim of a response from what
//! the response reports (for RISC Zero, the image ID and journal); node reports are unsigned
//! diagnostics.
//!
//! Every message is the same for every zkVM but the payloads of [`Request::Attest`] and
//! [`Response::Attested`], which a [`Zkvm`] names. A zkVM's crate defines them from the parts
//! here ([`Program`], [`PeerClaim`], [`ChildRef`]) and implements [`Engine`], through which
//! the enclave runtime resolves its requests.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fmt,
    io::{self, Read, Write},
};
pub use zkvm_tee_types::SealedKey;
use zkvm_tee_types::{Digest, Evidence, PeerTimes, TeeReceipt};

/// Wire protocol version required by `Init` and `Status`.
pub const PROTOCOL_VERSION: u16 = 5;
/// Default frame limit, checked before reading the payload.
pub const DEFAULT_MAX_FRAME: u32 = 128 << 20;
/// Bytes of an [`ErrorReport::new`] message before it is cut.
pub const MAX_ERROR_MESSAGE: usize = 4096;

/// Hard caps on the collections of a request, enforced while decoding. Decoded values are
/// larger than their encoding (an empty string is one byte on the wire and 24 in memory), so
/// without caps a frame could expand many times over before validation. Each zkVM's validation
/// applies the configured, usually lower, limits afterwards; its own collections have caps of
/// their own.
pub mod caps {
    pub const PROGRAMS: usize = 64;
    pub const PEERS: usize = 1024;
    pub const NODES: usize = 1024;
    pub const CHILDREN: usize = 1024;
    /// Headers of a signed KMS request. The enclave's KMS client accepts six, each once.
    pub const HEADERS: usize = 16;
}

/// Deserialize a sequence of at most `N` elements; longer sequences fail before their
/// elements are decoded when the format announces the length, as postcard does. Use it with
/// `#[serde(deserialize_with = "zkvm_tee_protocol::bounded::deserialize::<_, _, { N }>")]`.
pub mod bounded {
    use serde::{
        Deserialize, Deserializer,
        de::{Error, SeqAccess, Visitor},
    };
    use std::{fmt, marker::PhantomData};

    struct Bounded<T, const N: usize>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>, const N: usize> Visitor<'de> for Bounded<T, N> {
        type Value = Vec<T>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a sequence of at most {N} elements")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T>, A::Error> {
            let hint = seq.size_hint().unwrap_or(0);
            if hint > N {
                return Err(A::Error::invalid_length(hint, &self));
            }
            let mut out = Vec::with_capacity(hint);
            while let Some(element) = seq.next_element()? {
                if out.len() == N {
                    return Err(A::Error::invalid_length(N + 1, &self));
                }
                out.push(element);
            }
            Ok(out)
        }
    }

    /// # Errors
    /// Sequences longer than `N`, and whatever the elements' decoding returns.
    pub fn deserialize<'de, D, T, const N: usize>(deserializer: D) -> Result<Vec<T>, D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de>,
    {
        deserializer.deserialize_seq(Bounded::<T, N>(PhantomData))
    }
}

/// The zkVM whose executions an enclave attests: what its [`Request::Attest`] carries and what
/// its [`Response::Attested`] returns. A zkVM's crate implements it on a marker type, and the
/// rest of the protocol is the same for every zkVM.
pub trait Zkvm: Clone + Copy + fmt::Debug + PartialEq + Eq + Send + Sync + 'static {
    type Attest: Attest;
    type Attested: Clone + fmt::Debug + PartialEq + Eq + Serialize + DeserializeOwned + Send;
}

/// What the enclave runtime reads from a zkVM's `Attest` request; the rest is the [`Engine`]'s.
pub trait Attest:
    Clone + fmt::Debug + PartialEq + Eq + Serialize + DeserializeOwned + Send
{
    /// The claims of other enclaves the request relies on, in request order. The enclave admits
    /// each by its claim document before the engine executes anything.
    fn peers(&self) -> &[PeerClaim];

    /// Whether the root's claim is also to be attested with a claim document.
    fn claim_document(&self) -> bool;
}

/// Resolves a zkVM's `Attest` requests for an enclave: it validates a request, executes its
/// DAG and decides, by the zkVM's checks, which claim the root has. The enclave runtime
/// (`zkvm-tee-enclave`) admits the peers' claims, signs only the claim [`Engine::claim_digest`]
/// gives for what [`Engine::resolve`] returned, and makes its claim document.
pub trait Engine: Send + Sync {
    type Zkvm: Zkvm;
    /// A request that passed [`Engine::validate`].
    type Validated<'r>;
    /// The root's claim once every node passed the checks, and what the answer reports.
    type Resolved;

    /// Prefixes of the environment variables that the executor reads. An enclave with any of
    /// them set refuses to boot.
    fn environment_prefixes(&self) -> &[&str];

    /// The structural checks of a request, before anything is loaded or executed.
    /// # Errors
    /// The request is malformed or over a limit.
    fn validate<'r>(
        &self,
        request: &'r <Self::Zkvm as Zkvm>::Attest,
    ) -> Result<Self::Validated<'r>, ErrorReport>;

    /// Execute and check every node. A node's assumptions may be closed only by its children:
    /// earlier nodes, and the peers' claims, which `peer_claims` gives in request order once the
    /// enclave admitted them by their claim documents.
    /// # Errors
    /// The first node that fails, or a program that does not load.
    fn resolve(
        &self,
        request: &Self::Validated<'_>,
        peer_claims: &[Digest],
    ) -> Result<Self::Resolved, ErrorReport>;

    /// The claim the enclave signs for `resolved`.
    fn claim_digest(resolved: &Self::Resolved) -> Digest;

    /// The answer: `receipt` over [`Engine::claim_digest`], and the claim document if the
    /// request asked for one.
    fn attested(
        resolved: Self::Resolved,
        receipt: TeeReceipt,
        claim_document: Option<Evidence>,
    ) -> <Self::Zkvm as Zkvm>::Attested;
}

/// A request. The first variant, [`Request::Status`], and the second response variant,
/// [`Response::Error`], keep their place and fields in every version, so that a host and an
/// enclave of different versions can tell each other so: an enclave answers the `Status` of
/// another protocol with an `Error`. No request has to come first on a connection.
///
/// The enclave answers only what needs its key, its NSM or its isolation. Its identity is its
/// generation document, which the host keeps from `Init` ([`Booted::document`]) and anyone
/// verifies; the enclave does not serve it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound = "")]
pub enum Request<Z: Zkvm> {
    /// The protocol check, then the enclave's load and counters. Before `Init`, the enclave
    /// refuses it: it is waiting for `Init`.
    Status { protocol: u16 },
    /// The first request to a booting enclave: how to seal its key, if at all. The enclave
    /// answers with [`Response::Booted`], after any [`Response::Sign`]. Refused once it is running,
    /// and refused before it obtains a key if `protocol` is not the enclave's.
    Init {
        protocol: u16,
        sealing: Option<Sealing>,
    },
    /// Resolve a DAG of executions and sign the root's claim.
    Attest(Box<Z::Attest>),
    /// The host's answer to [`Response::Sign`] during `Init`: the headers of the signed KMS
    /// request (`SigV4`), or none if the host cannot sign it.
    Signed {
        #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::HEADERS }>")]
        headers: Vec<(String, String)>,
    },
}

/// How a booting enclave seals its key. For a new key the enclave creates a KMS key in `account`
/// and `region`, with a key policy by which only an enclave of the same PCR0–2 unwraps its data
/// keys, and only for that account; AWS KMS gives it a data key for the signing key alone. The
/// enclave never seals under a KMS key that the host names. A sealed key names its KMS key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sealing {
    /// The AWS account of the credentials that sign the enclave's KMS requests, in which a new
    /// KMS key is created: the key policy names it.
    pub account: String,
    /// The AWS region of the KMS keys.
    pub region: String,
    /// The parent's vsock port of a TCP proxy to the KMS endpoint of the key's region.
    pub proxy_port: u32,
    /// The sealed key to restore; none to generate and seal a key.
    pub sealed: Option<SealedKey>,
}

/// A KMS request for the host to sign with AWS `SigV4`. The enclave builds the body, sends the
/// signed request over its own TLS connection and reads the response itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KmsRequest {
    /// `CreateKey`, `GenerateDataKey` or `Decrypt`.
    pub operation: String,
    pub region: String,
    #[serde(with = "serde_bytes")]
    pub body: Vec<u8>,
}

/// A program blob as the host sent it; each zkVM's crate says which forms it accepts.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Program(#[serde(with = "serde_bytes")] pub Vec<u8>);

impl fmt::Debug for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Program({} bytes)", self.0.len())
    }
}

/// A claim another enclave attested: its claim document, and the claim and peer time the
/// document binds. The enclave admits it by the document alone; no key is involved.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PeerClaim {
    pub document: Evidence,
    pub claim_digest: Digest,
    pub peers: PeerTimes,
}

/// A child of a request node, which closes the node's assumptions with its claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ChildRef {
    /// An earlier node of the same request.
    Node(u32),
    /// A peer's claim of the same request.
    Peer(u32),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound = "")]
pub enum Response<Z: Zkvm> {
    Status(StatusInfo),
    Error(ErrorReport),
    Attested(Box<Z::Attested>),
    /// During `Init`: a KMS request for the host to sign, answered by [`Request::Signed`].
    Sign(KmsRequest),
    /// The answer to `Init`.
    Booted(Box<Booted>),
}

/// A booted enclave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Booted {
    /// The generation document: evidence that the enclave took once, when it generated its
    /// key (a restored key keeps its own), naming the key's address. It is the enclave's
    /// identity: its measurement and its signer, which a client admits by verifying it
    /// (`zkvm-tee-attest`). It is the key's only document, so its issue time starts the key
    /// lifetime. The host keeps it; the enclave does not serve it again.
    pub document: Evidence,
    /// A key the enclave generated and sealed, for the host to store and pass to later boots.
    pub sealed: Option<SealedKey>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusInfo {
    pub protocol: u16,
    /// Attest requests executing now.
    pub in_flight: u32,
    pub capacity: u32,
    pub attested: u64,
    pub failed: u64,
    /// Requests refused while every slot was busy.
    pub busy: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorReport {
    pub code: ErrorCode,
    /// The request node the error is about, if any.
    pub node: Option<u32>,
    pub message: String,
}

impl ErrorReport {
    /// A report whose message is safe to print. Messages can carry text a Guest chose, such as
    /// its panic message (up to 1 MiB), so unprintable characters are escaped and the text is
    /// cut after [`MAX_ERROR_MESSAGE`] bytes.
    #[must_use]
    pub fn new(code: ErrorCode, node: Option<u32>, message: &str) -> Self {
        let mut text = String::new();
        for c in message.chars() {
            let end = text.len();
            match escape(c) {
                Some(escaped) => text.extend(escaped),
                None => text.push(c),
            }
            if text.len() > MAX_ERROR_MESSAGE {
                text.truncate(end);
                text.push_str("...");
                break;
            }
        }
        Self {
            code,
            node,
            message: text,
        }
    }
}

/// The escape of a control, format or other unprintable character, which could otherwise
/// drive a terminal or forge a log line where a report is printed.
fn escape(c: char) -> Option<std::char::EscapeDebug> {
    let escaped = c.escape_debug();
    (escaped.len() > 1 && !matches!(c, '"' | '\'' | '\\')).then_some(escaped)
}

impl fmt::Display for ErrorReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.code)?;
        if let Some(node) = self.node {
            write!(f, " at node {node}")?;
        }
        f.write_str(": ")?;
        // Escaped again: a report built without `new`, or by another sender, is printed safely.
        for c in self.message.chars() {
            match escape(c) {
                Some(escaped) => write!(f, "{escaped}")?,
                None => write!(f, "{c}")?,
            }
        }
        Ok(())
    }
}

impl std::error::Error for ErrorReport {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ErrorCode {
    /// Malformed message or unsupported protocol version.
    Protocol,
    /// Malformed request (indices, order, duplicates, unused entries) or over a limit.
    Request,
    /// Every execution slot is busy; retry later.
    Busy,
    /// A program could not be loaded.
    Program,
    /// A peer's claim document was rejected.
    Peer,
    /// The executor failed, including a missing assumption or an exhausted cycle limit.
    Execution,
    /// An execution did not give a signable claim: exit code, input, image ID, output,
    /// unresolved assumption or claim form.
    Claim,
    /// The platform failed to produce evidence or trusted time.
    Platform,
    Internal,
}

#[derive(Debug)]
pub enum FrameError {
    Io(io::Error),
    TooLarge { len: u64, max: u32 },
    Encode(postcard::Error),
    Decode(postcard::Error),
    TrailingBytes(usize),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "frame I/O: {error}"),
            Self::TooLarge { len, max } => write!(f, "frame of {len} bytes exceeds {max}"),
            Self::Encode(error) => write!(f, "encode: {error}"),
            Self::Decode(error) => write!(f, "decode: {error}"),
            Self::TrailingBytes(len) => write!(f, "{len} trailing bytes after the message"),
        }
    }
}

impl std::error::Error for FrameError {}

impl From<io::Error> for FrameError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Encode `message` as one frame.
/// # Errors
/// Rejects payloads over `max` bytes; returns write errors.
pub fn write_frame<W: Write, T: Serialize>(
    writer: &mut W,
    message: &T,
    max: u32,
) -> Result<(), FrameError> {
    let payload = postcard::to_allocvec(message).map_err(FrameError::Encode)?;
    let len = u32::try_from(payload.len())
        .ok()
        .filter(|len| *len <= max)
        .ok_or(FrameError::TooLarge {
            len: payload.len() as u64,
            max,
        })?;
    writer.write_all(&len.to_be_bytes())?;
    writer.write_all(&payload)?;
    writer.flush()?;
    Ok(())
}

/// Read one frame. `Ok(None)` if the stream ends before a frame starts.
/// # Errors
/// Rejects lengths over `max` before reading the payload, truncated frames, undecodable
/// payloads and trailing bytes.
pub fn read_frame<R: Read, T: DeserializeOwned>(
    reader: &mut R,
    max: u32,
) -> Result<Option<T>, FrameError> {
    let mut header = [0_u8; 4];
    let mut filled = 0;
    while filled < header.len() {
        match reader.read(&mut header[filled..]) {
            Ok(0) if filled == 0 => return Ok(None),
            Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into()),
            Ok(n) => filled += n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error.into()),
        }
    }
    let len = u32::from_be_bytes(header);
    if len > max {
        return Err(FrameError::TooLarge {
            len: u64::from(len),
            max,
        });
    }
    let mut payload = Vec::new();
    reader.take(u64::from(len)).read_to_end(&mut payload)?;
    if payload.len() as u64 != u64::from(len) {
        return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
    }
    let (message, rest) = postcard::take_from_bytes(&payload).map_err(FrameError::Decode)?;
    if !rest.is_empty() {
        return Err(FrameError::TrailingBytes(rest.len()));
    }
    Ok(Some(message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zkvm_tee_types::PlatformKind;

    /// A zkVM whose request is a program, a peer's claim and the root's children.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Test;

    #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
    struct TestAttest {
        #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::PROGRAMS }>")]
        programs: Vec<Program>,
        peers: Vec<PeerClaim>,
        children: Vec<ChildRef>,
        claim_document: bool,
    }

    impl Attest for TestAttest {
        fn peers(&self) -> &[PeerClaim] {
            &self.peers
        }

        fn claim_document(&self) -> bool {
            self.claim_document
        }
    }

    impl Zkvm for Test {
        type Attest = TestAttest;
        type Attested = Program;
    }

    type Request = super::Request<Test>;
    type Response = super::Response<Test>;

    fn request() -> Request {
        Request::Attest(Box::new(TestAttest {
            programs: vec![Program(vec![1, 2, 3])],
            peers: vec![PeerClaim {
                document: Evidence {
                    kind: PlatformKind::Nitro,
                    document: vec![4; 10],
                },
                claim_digest: Digest::from([5; 32]),
                peers: PeerTimes {
                    oldest_evidence_ms: 8,
                },
            }],
            children: vec![ChildRef::Peer(0)],
            claim_document: true,
        }))
    }

    #[test]
    fn frames_round_trip() {
        let mut wire = Vec::new();
        write_frame(&mut wire, &request(), DEFAULT_MAX_FRAME).unwrap();
        write_frame(
            &mut wire,
            &Request::Status {
                protocol: PROTOCOL_VERSION,
            },
            DEFAULT_MAX_FRAME,
        )
        .unwrap();
        let mut reader = wire.as_slice();
        assert_eq!(
            read_frame::<_, Request>(&mut reader, DEFAULT_MAX_FRAME).unwrap(),
            Some(request())
        );
        assert_eq!(
            read_frame::<_, Request>(&mut reader, DEFAULT_MAX_FRAME).unwrap(),
            Some(Request::Status {
                protocol: PROTOCOL_VERSION
            })
        );
        assert!(
            read_frame::<_, Request>(&mut reader, DEFAULT_MAX_FRAME)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn collections_over_their_caps_are_refused_while_decoding() {
        let programs = |count| {
            Request::Attest(Box::new(TestAttest {
                programs: vec![Program(Vec::new()); count],
                ..TestAttest::default()
            }))
        };
        // An enclave reads this before it runs, while it boots.
        let headers = |count| Request::Signed {
            headers: vec![(String::new(), String::new()); count],
        };
        for (over_cap, at_cap) in [
            (programs(caps::PROGRAMS + 1), programs(caps::PROGRAMS)),
            (headers(caps::HEADERS + 1), headers(caps::HEADERS)),
        ] {
            let mut wire = Vec::new();
            write_frame(&mut wire, &over_cap, DEFAULT_MAX_FRAME).unwrap();
            assert!(matches!(
                read_frame::<_, Request>(&mut wire.as_slice(), DEFAULT_MAX_FRAME),
                Err(FrameError::Decode(_))
            ));
            let mut wire = Vec::new();
            write_frame(&mut wire, &at_cap, DEFAULT_MAX_FRAME).unwrap();
            assert_eq!(
                read_frame::<_, Request>(&mut wire.as_slice(), DEFAULT_MAX_FRAME).unwrap(),
                Some(at_cap)
            );
        }
    }

    #[test]
    fn status_request_and_protocol_error_keep_their_wire_encoding() {
        // The first request with protocol 2, as a protocol 2 host sends its `Hello`.
        assert_eq!(
            postcard::to_allocvec(&Request::Status { protocol: 2 }).unwrap(),
            [0, 2]
        );
        let report = ErrorReport::new(ErrorCode::Protocol, None, "no");
        assert_eq!(
            postcard::to_allocvec(&Response::Error(report)).unwrap(),
            [1, 0, 0, 2, b'n', b'o']
        );
    }

    #[test]
    fn error_messages_are_escaped_and_cut() {
        // A Guest chooses its panic text: an OSC 52 clipboard write, a forged log line and a
        // bidirectional override.
        let report = ErrorReport::new(
            ErrorCode::Execution,
            Some(1),
            "Guest panicked: \u{1b}]52;c;aGk=\u{7}\nINFO forged\u{202e}",
        );
        assert_eq!(
            report.message,
            r"Guest panicked: \u{1b}]52;c;aGk=\u{7}\nINFO forged\u{202e}"
        );
        assert_eq!(
            report.to_string(),
            format!("Execution at node 1: {}", report.message)
        );
        let quoted = r#"Unknown syscall: "a\b", 'é' 署名"#;
        assert_eq!(
            ErrorReport::new(ErrorCode::Execution, None, quoted).message,
            quoted
        );

        let long = ErrorReport::new(ErrorCode::Execution, None, &"é".repeat(MAX_ERROR_MESSAGE));
        assert_eq!(long.message.len(), MAX_ERROR_MESSAGE + "...".len());
        assert!(long.message.ends_with("é..."));

        let unescaped = ErrorReport {
            code: ErrorCode::Internal,
            node: None,
            message: "\u{1b}[2J\r".into(),
        };
        assert_eq!(unescaped.to_string(), r"Internal: \u{1b}[2J\r");
    }

    #[test]
    fn oversized_truncated_and_padded_frames_are_rejected() {
        // The length is checked before any payload byte is read.
        let header = u32::MAX.to_be_bytes();
        assert!(matches!(
            read_frame::<_, Request>(&mut header.as_slice(), DEFAULT_MAX_FRAME),
            Err(FrameError::TooLarge { .. })
        ));
        assert!(matches!(
            write_frame(&mut Vec::new(), &request(), 8),
            Err(FrameError::TooLarge { .. })
        ));

        let mut wire = Vec::new();
        write_frame(&mut wire, &request(), DEFAULT_MAX_FRAME).unwrap();
        assert!(matches!(
            read_frame::<_, Request>(&mut &wire[..wire.len() - 1], DEFAULT_MAX_FRAME),
            Err(FrameError::Io(error)) if error.kind() == io::ErrorKind::UnexpectedEof
        ));
        assert!(matches!(
            read_frame::<_, Request>(&mut &wire[..2], DEFAULT_MAX_FRAME),
            Err(FrameError::Io(_))
        ));

        let payload = postcard::to_allocvec(&Request::Status {
            protocol: PROTOCOL_VERSION,
        })
        .unwrap();
        let mut padded = u32::try_from(payload.len() + 1)
            .unwrap()
            .to_be_bytes()
            .to_vec();
        padded.extend_from_slice(&payload);
        padded.push(0);
        assert!(matches!(
            read_frame::<_, Request>(&mut padded.as_slice(), DEFAULT_MAX_FRAME),
            Err(FrameError::TrailingBytes(1))
        ));

        let garbage = [0, 0, 0, 1, 0xff];
        assert!(matches!(
            read_frame::<_, Request>(&mut garbage.as_slice(), DEFAULT_MAX_FRAME),
            Err(FrameError::Decode(_))
        ));
    }
}
