//! The enclave's KMS client. The enclave builds each request and the host signs it (`SigV4`); the
//! enclave checks the signed headers, then sends the request over its own TLS connection to the
//! KMS endpoint, through the parent's TCP proxy. The host sees each request, which it signs, but
//! can neither change it nor change the answer: it could otherwise have the enclave create a key
//! with another policy, take another key for the new one, or replace `CiphertextForRecipient`
//! with a data key it knows, since the RSA key it is encrypted to is in the public document.
use crate::{
    CONTENT_TYPE, KeyArn, Location, Operation, amazon_roots, cms,
    policy::{KEY_TAG, KeyMetadata, check_metadata, data_key_context},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use k256::elliptic_curve::zeroize::Zeroizing;
use rsa::{PrivateKey, PublicKey, pkcs8::EncodePublicKey};
use rustls::{
    ClientConfig, ClientConnection, RootCertStore, StreamOwned,
    pki_types::{ServerName, UnixTime},
    time_provider::TimeProvider,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    fmt::{self, Write as _},
    io::{self, Read, Write},
    sync::Arc,
    time::Duration,
};
use zkvm_tee_attest::{Platform, PlatformError};
use zkvm_tee_types::ReportData;

/// The headers an enclave sends besides its own `content-length` and `connection`.
const HEADERS: [&str; 6] = [
    "authorization",
    "content-type",
    "host",
    "x-amz-date",
    "x-amz-security-token",
    "x-amz-target",
];
const MAX_HEAD: usize = 16 << 10;
const MAX_BODY: usize = 1 << 20;
const RSA_BITS: usize = 2048;

/// Signs KMS requests with AWS `SigV4`: the host, which holds the credentials.
pub trait Signer {
    /// The headers of the signed request.
    /// # Errors
    /// The host does not sign it.
    fn sign(
        &mut self,
        operation: Operation,
        region: &str,
        body: &[u8],
    ) -> Result<Vec<(String, String)>, String>;
}

/// A byte stream to the KMS endpoint: on Nitro, the parent's TCP proxy over vsock.
pub trait Connect {
    type Stream: Read + Write;

    /// # Errors
    /// The connection fails.
    fn connect(&self) -> io::Result<Self::Stream>;
}

#[derive(Debug)]
pub enum KmsError {
    /// The host does not sign the request, or signs it with headers the enclave does not send.
    Signing(String),
    Io(io::Error),
    Tls(rustls::Error),
    /// KMS refuses the request.
    Api {
        status: u16,
        message: String,
    },
    /// An answer that is not what the operation returns.
    Response(String),
    /// The one-time RSA key, or the data key it unwraps.
    Recipient(String),
    Platform(PlatformError),
}

impl fmt::Display for KmsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signing(error) => write!(f, "KMS request signing: {error}"),
            Self::Io(error) => write!(f, "KMS connection: {error}"),
            Self::Tls(error) => write!(f, "KMS TLS: {error}"),
            Self::Api { status, message } => write!(f, "KMS refused ({status}): {message}"),
            Self::Response(error) => write!(f, "KMS answer: {error}"),
            Self::Recipient(error) => write!(f, "KMS recipient: {error}"),
            Self::Platform(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for KmsError {}

impl KmsError {
    /// Whether KMS refused as it may refuse a key that it has just created: a new key takes a
    /// moment to reach all of KMS, and its tags longer to count for the caller's permissions.
    #[must_use]
    pub fn of_a_new_key(&self) -> bool {
        let Self::Api { message, .. } = self else {
            return false;
        };
        // The error's type, which may follow a namespace.
        let kind = message.split(' ').next().unwrap_or_default();
        let kind = kind.rsplit('#').next().unwrap_or_default();
        [
            "NotFoundException",
            "KMSInvalidStateException",
            "AccessDeniedException",
        ]
        .contains(&kind)
    }
}

impl From<io::Error> for KmsError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rustls::Error> for KmsError {
    fn from(error: rustls::Error) -> Self {
        Self::Tls(error)
    }
}

impl From<PlatformError> for KmsError {
    fn from(error: PlatformError) -> Self {
        Self::Platform(error)
    }
}

/// The enclave's one-time RSA key for KMS's `Recipient`, and the document that carries it in its
/// key field. The document binds no signing key, so it registers nowhere.
pub struct Recipient {
    key: PrivateKey,
    document: Vec<u8>,
}

impl Recipient {
    /// A new key, after the platform has checked its RNG, and a document of it.
    /// # Errors
    /// The RNG, the key or the document.
    pub fn new(platform: &dyn Platform) -> Result<Self, KmsError> {
        platform.check_entropy()?;
        let key = PrivateKey::new(&mut os_rng::SysRng, RSA_BITS)
            .map_err(|error| KmsError::Recipient(error.to_string()))?;
        let public_key = PublicKey::from(&key)
            .to_public_key_der()
            .map_err(|error| KmsError::Recipient(error.to_string()))?
            .into_vec();
        let document = platform
            .attest(&ReportData::kms_request(), &public_key)?
            .document;
        Ok(Self { key, document })
    }

    fn json(&self) -> Value {
        json!({
            "KeyEncryptionAlgorithm": "RSAES_OAEP_SHA_256",
            "AttestationDocument": STANDARD.encode(&self.document),
        })
    }

    fn open(&self, envelope: &str) -> Result<Zeroizing<[u8; 32]>, KmsError> {
        let envelope = STANDARD
            .decode(envelope)
            .map_err(|error| KmsError::Response(error.to_string()))?;
        cms::open(&envelope, &self.key).map_err(KmsError::Recipient)
    }
}

/// KMS in one account and region, and the way to reach it.
pub struct Kms<S, C> {
    location: Location,
    signer: S,
    connect: C,
    roots: Arc<RootCertStore>,
}

/// The time certificates are judged at: the platform's trusted time, not the host's clock.
#[derive(Debug)]
struct At(UnixTime);

impl TimeProvider for At {
    fn current_time(&self) -> Option<UnixTime> {
        Some(self.0)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Created {
    key_metadata: KeyMetadata,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Generated {
    ciphertext_blob: String,
    ciphertext_for_recipient: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Decrypted {
    ciphertext_for_recipient: String,
}

impl<S: Signer, C: Connect> Kms<S, C> {
    #[must_use]
    pub fn new(location: Location, signer: S, connect: C) -> Self {
        Self {
            location,
            signer,
            connect,
            roots: Arc::new(RootCertStore {
                roots: amazon_roots::ROOTS.to_vec(),
            }),
        }
    }

    /// TLS to the Amazon roots, judging certificates at `now_ms`.
    fn tls(&self, now_ms: u64) -> Result<Arc<ClientConfig>, KmsError> {
        let now = At(UnixTime::since_unix_epoch(Duration::from_millis(now_ms)));
        let config = ClientConfig::builder_with_details(
            Arc::new(rustls::crypto::ring::default_provider()),
            Arc::new(now),
        )
        .with_safe_default_protocol_versions()?
        .with_root_certificates(Arc::clone(&self.roots))
        .with_no_client_auth();
        Ok(Arc::new(config))
    }

    #[must_use]
    pub const fn location(&self) -> &Location {
        &self.location
    }

    /// A new KMS key with `policy` as its key policy from its creation on, so that the key never
    /// has another: a symmetric key of this account and region whose material KMS generates.
    /// The policy denies its own change, which KMS takes only with the lockout bypass. Each call
    /// takes the trusted time (`now_ms`) at which KMS's certificates are judged.
    /// # Errors
    /// See [`KmsError`]; [`KmsError::Response`] if the key is not the one asked for.
    pub fn create_key(
        &mut self,
        policy: &Value,
        description: &str,
        now_ms: u64,
    ) -> Result<KeyArn, KmsError> {
        let request = json!({
            "Policy": policy.to_string(),
            "BypassPolicyLockoutSafetyCheck": true,
            "KeySpec": "SYMMETRIC_DEFAULT",
            "KeyUsage": "ENCRYPT_DECRYPT",
            "Origin": "AWS_KMS",
            "MultiRegion": false,
            "Description": description,
            "Tags": [{"TagKey": KEY_TAG.0, "TagValue": KEY_TAG.1}],
        });
        let created: Created = self.call(Operation::CreateKey, &request, now_ms)?;
        let metadata = created.key_metadata;
        let name = metadata
            .arn
            .as_deref()
            .ok_or_else(|| KmsError::Response("the new key has no ARN".into()))?;
        // The key exists, and only this answer names it: so does every refusal of it, for
        // whoever deletes it.
        let refused = |why: &dyn fmt::Display| KmsError::Response(format!("{why}: {name:?}"));
        check_metadata(&metadata).map_err(|error| refused(&error))?;
        let arn = KeyArn::parse(name).map_err(|error| refused(&error))?;
        if arn.location() != &self.location {
            return Err(refused(&"the new key is of another account or region"));
        }
        Ok(arn)
    }

    /// A new 256-bit data key of `key`, under the sealing encryption context: KMS's
    /// `CiphertextBlob` of it, and the data key, which KMS encrypts to `recipient`.
    /// # Errors
    /// See [`KmsError`].
    pub fn generate_data_key(
        &mut self,
        key: &KeyArn,
        recipient: &Recipient,
        now_ms: u64,
    ) -> Result<(Vec<u8>, Zeroizing<[u8; 32]>), KmsError> {
        let request = json!({
            "KeyId": key.as_str(),
            "KeySpec": "AES_256",
            "EncryptionContext": data_key_context(),
            "Recipient": recipient.json(),
        });
        let generated: Generated = self.call(Operation::GenerateDataKey, &request, now_ms)?;
        let data_key = STANDARD
            .decode(&generated.ciphertext_blob)
            .map_err(|error| KmsError::Response(error.to_string()))?;
        Ok((
            data_key,
            recipient.open(&generated.ciphertext_for_recipient)?,
        ))
    }

    /// The data key of a `CiphertextBlob` of `key`, which KMS encrypts to `recipient`. KMS
    /// unwraps it only if it was made under the sealing encryption context: a ciphertext made
    /// under another context, on a key that the host names, does not open.
    /// # Errors
    /// See [`KmsError`].
    pub fn decrypt(
        &mut self,
        key: &KeyArn,
        data_key: &[u8],
        recipient: &Recipient,
        now_ms: u64,
    ) -> Result<Zeroizing<[u8; 32]>, KmsError> {
        let request = json!({
            "KeyId": key.as_str(),
            "CiphertextBlob": STANDARD.encode(data_key),
            "EncryptionContext": data_key_context(),
            "Recipient": recipient.json(),
        });
        let decrypted: Decrypted = self.call(Operation::Decrypt, &request, now_ms)?;
        recipient.open(&decrypted.ciphertext_for_recipient)
    }

    fn call<T: DeserializeOwned>(
        &mut self,
        operation: Operation,
        request: &Value,
        now_ms: u64,
    ) -> Result<T, KmsError> {
        let body =
            serde_json::to_vec(request).map_err(|error| KmsError::Response(error.to_string()))?;
        let endpoint = self.location.endpoint();
        let headers = self
            .signer
            .sign(operation, self.location.region(), &body)
            .map_err(KmsError::Signing)?;
        let headers = checked_headers(&headers, operation, &endpoint)?;
        let server = ServerName::try_from(endpoint)
            .map_err(|error| KmsError::Response(error.to_string()))?;
        let connection = ClientConnection::new(self.tls(now_ms)?, server)?;
        let mut stream = StreamOwned::new(connection, self.connect.connect()?);
        let mut head = String::from("POST / HTTP/1.1\r\n");
        for (name, value) in &headers {
            let _ = write!(head, "{name}: {value}\r\n");
        }
        let _ = write!(
            head,
            "content-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes())?;
        stream.write_all(&body)?;
        stream.flush()?;
        let (status, answer) = read_response(&mut stream)?;
        if status != 200 {
            return Err(KmsError::Api {
                status,
                message: api_message(&answer),
            });
        }
        serde_json::from_slice(&answer).map_err(|error| KmsError::Response(error.to_string()))
    }
}

/// The host's headers for `operation`, if they are only the expected ones, once each, with
/// printable values, and name this endpoint, the JSON content type and the operation.
fn checked_headers(
    headers: &[(String, String)],
    operation: Operation,
    endpoint: &str,
) -> Result<Vec<(String, String)>, KmsError> {
    let mut checked: Vec<(String, String)> = Vec::new();
    for (name, value) in headers {
        let name = name.to_ascii_lowercase();
        if !HEADERS.contains(&name.as_str()) {
            return Err(KmsError::Signing(format!("an unexpected header {name:?}")));
        }
        if checked.iter().any(|(known, _)| *known == name) {
            return Err(KmsError::Signing(format!("{name} twice")));
        }
        if value.is_empty() || !value.bytes().all(|byte| (0x20..0x7f).contains(&byte)) {
            return Err(KmsError::Signing(format!("a malformed {name}")));
        }
        checked.push((name, value.clone()));
    }
    let target = operation.target();
    for (name, expected) in [
        ("host", Some(endpoint)),
        ("content-type", Some(CONTENT_TYPE)),
        ("x-amz-target", Some(target.as_str())),
        ("authorization", None),
        ("x-amz-date", None),
    ] {
        let found = checked
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| value.as_str());
        if found.is_none() || expected.is_some_and(|expected| found != Some(expected)) {
            return Err(KmsError::Signing(format!(
                "{name} is {found:?}, not {}",
                expected.unwrap_or("present")
            )));
        }
    }
    Ok(checked)
}

/// The status and body of an HTTP/1.1 response with a `content-length`.
fn read_response(stream: &mut impl Read) -> Result<(u16, Vec<u8>), KmsError> {
    let malformed = |what: &str| KmsError::Response(format!("HTTP: {what}"));
    let mut head = Vec::new();
    let mut byte = [0_u8];
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= MAX_HEAD {
            return Err(malformed("the head is too long"));
        }
        stream.read_exact(&mut byte)?;
        head.push(byte[0]);
    }
    let head = std::str::from_utf8(&head).map_err(|_| malformed("the head is not UTF-8"))?;
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.strip_prefix("HTTP/1.1 "))
        .and_then(|rest| rest.get(..3))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| malformed("no status"))?;
    let mut length = None;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        match name.trim().to_ascii_lowercase().as_str() {
            "content-length" => {
                length = Some(
                    value
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| malformed("a malformed content-length"))?,
                );
            }
            "transfer-encoding" => return Err(malformed("a transfer encoding")),
            _ => {}
        }
    }
    let length = length.ok_or_else(|| malformed("no content-length"))?;
    if length > MAX_BODY {
        return Err(malformed("the body is too long"));
    }
    let mut body = vec![0; length];
    stream.read_exact(&mut body)?;
    Ok((status, body))
}

/// The type and message of a KMS error, cut short.
fn api_message(body: &[u8]) -> String {
    let error: Value = serde_json::from_slice(body).unwrap_or_default();
    let mut message = format!(
        "{} {}",
        error["__type"].as_str().unwrap_or("?"),
        error["message"]
            .as_str()
            .or_else(|| error["Message"].as_str())
            .unwrap_or("")
    );
    let mut end = message.len().min(512);
    while !message.is_char_boundary(end) {
        end -= 1;
    }
    message.truncate(end);
    message.retain(|c| !c.is_control());
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENDPOINT: &str = "kms.us-east-1.amazonaws.com";

    fn signed() -> Vec<(String, String)> {
        [
            ("Content-Type", CONTENT_TYPE),
            ("Host", ENDPOINT),
            ("X-Amz-Date", "20261101T134544Z"),
            ("X-Amz-Target", "TrentService.Decrypt"),
            ("Authorization", "AWS4-HMAC-SHA256 Credential=..."),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .to_vec()
    }

    #[test]
    fn the_signed_headers_must_name_this_request() {
        let checked = checked_headers(&signed(), Operation::Decrypt, ENDPOINT).unwrap();
        assert_eq!(checked[1], ("host".to_owned(), ENDPOINT.to_owned()));
        assert!(checked_headers(&signed(), Operation::GenerateDataKey, ENDPOINT).is_err());
        assert!(
            checked_headers(&signed(), Operation::Decrypt, "kms.us-east-2.amazonaws.com").is_err()
        );
        let with = |name: &str, value: &str| {
            let mut headers = signed();
            headers.push((name.to_owned(), value.to_owned()));
            checked_headers(&headers, Operation::Decrypt, ENDPOINT)
        };
        // Smuggled lines, a second host, a header the enclave does not send.
        assert!(with("X-Amz-Security-Token", "token\r\nHost: evil").is_err());
        assert!(with("host", ENDPOINT).is_err());
        assert!(with("transfer-encoding", "chunked").is_err());
        assert!(with("X-Amz-Security-Token", "token").is_ok());
        let mut unsigned = signed();
        unsigned.retain(|(name, _)| name != "Authorization");
        assert!(checked_headers(&unsigned, Operation::Decrypt, ENDPOINT).is_err());
        let mut text = signed();
        text[0].1 = "text/plain".into();
        assert!(checked_headers(&text, Operation::Decrypt, ENDPOINT).is_err());
    }

    #[test]
    fn a_new_keys_refusals_are_told_by_their_type() {
        let refused = |body: &str| KmsError::Api {
            status: 400,
            message: api_message(body.as_bytes()),
        };
        for kind in [
            "NotFoundException",
            "KMSInvalidStateException",
            "AccessDeniedException",
            "com.amazonaws.kms#NotFoundException",
        ] {
            let body = format!(r#"{{"__type": "{kind}", "message": "Key is not found."}}"#);
            assert!(refused(&body).of_a_new_key(), "{kind}");
        }
        // Another refusal, though its message names one of those.
        let other = r#"{"__type": "ValidationException", "message": "no NotFoundException"}"#;
        assert!(!refused(other).of_a_new_key());
        assert!(!refused("").of_a_new_key());
        assert!(!KmsError::Response("NotFoundException".into()).of_a_new_key());
    }

    #[test]
    fn responses_need_a_bounded_length() {
        let read = |response: &str| read_response(&mut response.as_bytes());
        let (status, body) =
            read("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nx-amzn-RequestId: 1\r\n\r\n{}").unwrap();
        assert_eq!((status, body.as_slice()), (200, &b"{}"[..]));
        let (status, _) = read("HTTP/1.1 400 Bad Request\r\ncontent-length: 0\r\n\r\n").unwrap();
        assert_eq!(status, 400);
        for bad in [
            "HTTP/1.1 200 OK\r\n\r\n{}",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 99999999\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\n{}",
            "SSH-2.0-OpenSSH\r\n\r\n",
        ] {
            assert!(read(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            api_message(br#"{"__type":"AccessDeniedException","message":"denied\n"}"#),
            "AccessDeniedException denied"
        );
    }

    #[test]
    fn an_error_message_is_cut_at_a_character_boundary() {
        // The type, a space and 490 letters are 511 bytes, so a cut at 512 bytes would split
        // the two-byte character that follows.
        let message = format!("{}é{}", "a".repeat(490), "b".repeat(100));
        let body = serde_json::json!({"__type": "KMSInternalException", "message": message});
        let cut = api_message(body.to_string().as_bytes());
        assert_eq!(cut.len(), 511);
        assert!(cut.ends_with('a'));
    }
}
