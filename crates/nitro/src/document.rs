//! Nitro attestation documents: `COSE_Sign1` (ES384) over a CBOR payload, signed by a leaf
//! certificate that chains to a root ([`Root`]): the AWS Nitro root for whoever verifies real
//! enclaves, and for an enclave the root of its own NSM's documents.
//!
//! Parsing is strict about the fields: one of the wrong type or size is an error, never a
//! default, and a repeated key is refused. The payload's CBOR is read with `ciborium`, which also
//! takes encodings that the NSM does not write, such as a bignum tag for an integer, an
//! indefinite-length string and `undefined` for null; `NitroDocument.sol` refuses those.
use alloc::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};
use ciborium::Value;
use core::fmt;
use p384::ecdsa::{Signature, VerifyingKey, signature::Verifier};
use sha2::{Digest as _, Sha256};
use x509_cert::{
    Certificate,
    der::{Decode, Encode, oid::ObjectIdentifier},
    ext::pkix::{BasicConstraints, KeyUsage},
    time::Time,
};

/// The AWS Nitro Enclaves root certificate (G1), as AWS publishes it.
pub const AWS_NITRO_ROOT: &[u8] = include_bytes!("../assets/aws_nitro_root.der");
/// SHA-256 of [`AWS_NITRO_ROOT`], the fingerprint AWS publishes.
pub const AWS_NITRO_ROOT_SHA256: [u8; 32] = [
    0x64, 0x1a, 0x03, 0x21, 0xa3, 0xe2, 0x44, 0xef, 0xe4, 0x56, 0x46, 0x31, 0x95, 0xd6, 0x06, 0x31,
    0x7e, 0xd7, 0xcd, 0xcc, 0x3c, 0x17, 0x56, 0xe0, 0x98, 0x93, 0xf3, 0xc6, 0x8f, 0x79, 0xbb, 0x5b,
];
/// Largest document accepted. NSM documents are a few KiB.
pub const MAX_DOCUMENT: usize = 16 << 10;
/// The largest CA bundle, in certificates. AWS sends four (root, regional, zonal, instance).
const MAX_BUNDLE: usize = 8;
/// NSM limits on the caller's fields.
const MAX_PUBLIC_KEY: usize = 1024;
const MAX_USER_DATA: usize = 512;
const MAX_NONCE: usize = 512;
const PCR_LEN: usize = 48;
const SIGNATURE_LEN: usize = 96;

/// The CBOR tag of `COSE_Sign1`, which may precede a document.
const COSE_SIGN1_TAG: u8 = 0xd2;
/// The protected header `{1: -35}` (ES384), as the NSM encodes it.
pub(crate) const PROTECTED: [u8; 4] = [0xa1, 0x01, 0x38, 0x22];
/// A document up to its payload, as the NSM writes it and AWS specifies it: an array of four,
/// [`PROTECTED`] in a 4-byte string, and the empty unprotected header.
const ENVELOPE: [u8; 7] = [0x84, 0x44, 0xa1, 0x01, 0x38, 0x22, 0xa0];
pub(crate) const ECDSA_WITH_SHA384: ObjectIdentifier =
    ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.3");
pub(crate) const EC_PUBLIC_KEY: ObjectIdentifier =
    ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
pub(crate) const SECP384R1: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.132.0.34");
const BASIC_CONSTRAINTS: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.19");
const KEY_USAGE: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.15");

/// The certificate that a document's chain must start with, byte for byte.
///
/// Whoever decides which enclaves to trust names the root: [`Root::AWS`] for enclaves on Nitro.
/// An enclave names none. Its NSM's documents carry their root, which no host chooses, and the
/// enclave verifies its peers' documents under that one: on Nitro, the AWS Nitro root. No other
/// code makes a root, of a certificate or of a document.
#[derive(Clone, Debug)]
pub struct Root {
    certificate: Cow<'static, [u8]>,
    /// What an error calls it.
    name: &'static str,
    /// The SHA-256 that the certificate must have, for a root that is published with one.
    fingerprint: Option<[u8; 32]>,
}

impl Root {
    /// The AWS Nitro Enclaves root ([`AWS_NITRO_ROOT`]): real enclaves.
    pub const AWS: Self = Self {
        certificate: Cow::Borrowed(AWS_NITRO_ROOT),
        name: "the AWS Nitro root",
        fingerprint: Some(AWS_NITRO_ROOT_SHA256),
    };
    /// The root of simulated enclaves ([`crate::sim`]). Its key is public, so anyone can make a
    /// document under it: never trust it outside development. It exists only with the `sim`
    /// feature, which the Nitro enclave does not enable.
    #[cfg(feature = "sim")]
    pub const SIMULATION: Self = Self {
        certificate: Cow::Borrowed(crate::sim::ROOT_CERTIFICATE),
        name: "the simulation root",
        fingerprint: None,
    };

    /// The root that `document` carries: the first certificate of its CA bundle. A document
    /// tells nothing about whether to trust its root, so only an enclave's platform takes a root
    /// this way, from a document that its own NSM has just given it.
    /// # Errors
    /// The structure or a field of `document` is malformed.
    #[cfg(any(feature = "nsm", all(test, feature = "sim")))]
    pub(crate) fn of(document: &[u8]) -> Result<Self, DocumentError> {
        let cose = Cose::parse(document)?;
        let certificate = Payload::parse(cose.payload)?
            .cabundle
            .into_iter()
            .next()
            .ok_or_else(|| format_error("`cabundle` is empty"))?;
        Ok(Self {
            certificate: Cow::Owned(certificate),
            name: "the root of this enclave's NSM",
            fingerprint: None,
        })
    }

    /// The certificate, in DER.
    #[must_use]
    pub fn certificate(&self) -> &[u8] {
        &self.certificate
    }

    /// The SHA-256 of the certificate: how a root is published.
    #[must_use]
    pub fn sha256(&self) -> [u8; 32] {
        Sha256::digest(&self.certificate).into()
    }
}

/// Roots are equal if their certificates are.
impl PartialEq for Root {
    fn eq(&self, other: &Self) -> bool {
        self.certificate == other.certificate
    }
}

impl Eq for Root {}

impl fmt::Display for Root {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

/// The payload of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub module_id: String,
    /// Issue time from the NSM (Unix milliseconds).
    pub timestamp_ms: u64,
    /// SHA-384 PCRs by index.
    pub pcrs: BTreeMap<u8, [u8; PCR_LEN]>,
    pub public_key: Option<Vec<u8>>,
    pub user_data: Option<Vec<u8>>,
    pub nonce: Option<Vec<u8>>,
}

/// A document whose signature and certificate chain verified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified {
    pub document: Document,
    /// The earliest `notAfter` of the chain (Unix milliseconds), for a verifier that also requires
    /// the chain to be valid at a later time than the document's issue time.
    pub not_after_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentError {
    /// Not the NSM's `COSE_Sign1` envelope (ES384), or a payload field of the wrong type or size.
    Format(String),
    /// The CA bundle does not start with this root.
    Root(Root),
    /// A certificate is malformed, misused or outside its validity when the document was
    /// issued.
    Certificate(String),
    /// The COSE signature does not verify under the leaf key.
    Signature,
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(error) => write!(f, "malformed Nitro document: {error}"),
            Self::Root(root) => write!(f, "the CA bundle does not start with {root}"),
            Self::Certificate(error) => write!(f, "Nitro certificate: {error}"),
            Self::Signature => f.write_str("the Nitro document signature does not verify"),
        }
    }
}

fn format_error(error: impl fmt::Display) -> DocumentError {
    DocumentError::Format(error.to_string())
}

fn certificate_error(error: impl fmt::Display) -> DocumentError {
    DocumentError::Certificate(error.to_string())
}

/// Verify `bytes`, at the time the document was issued:
/// 1. The `COSE_Sign1` envelope as the NSM writes it and AWS specifies it, tag 18 optional:
///    `[{1: -35}, {}, payload, signature]`, encoded `84 44 a1 01 38 22 a0` up to the payload,
///    then the payload and the 96-byte signature as byte strings whose lengths take the fewest
///    bytes. Only the protected header and the payload are signed; with the rest fixed too, a
///    document has one encoding besides its tag, and every parser of it finds the payload where
///    this one does, the registry's included.
/// 2. The payload fields, by type and size; `digest` is `SHA384`.
/// 3. The CA bundle starts with the root, byte for byte: here the AWS Nitro root.
/// 4. Root, intermediates, leaf: ECDSA P-384 with SHA-384 signatures by the issuer, validity
///    at the document's issue time, CA constraints and path lengths, key usages, no unknown
///    critical extension.
/// 5. The leaf key signs the COSE structure.
///
/// The chain is verified at the document's issue time, so a document stays verifiable after its
/// leaf (three hours) expires: a key can outlive the certificates of its generation document.
/// The NSM signs the issue time, so the host cannot choose it. Whether a document is too new
/// (issued after now) or too old is the verifier's policy (`zkvm_tee_attest::Policy`, the
/// registry). The cost: whoever obtained a leaf key could sign documents dated within that
/// leaf's validity, which count until their key lifetime ends.
/// # Errors
/// The first check that fails.
pub fn verify(bytes: &[u8]) -> Result<Verified, DocumentError> {
    verify_under(bytes, Root::AWS)
}

/// [`verify`], with the chain starting at `root`.
/// # Errors
/// The first check that fails.
pub fn verify_under(bytes: &[u8], root: Root) -> Result<Verified, DocumentError> {
    let cose = Cose::parse(bytes)?;
    let payload = Payload::parse(cose.payload)?;
    let issued_ms = payload.document.timestamp_ms;
    let chain = Chain::verify(root, &payload.cabundle, &payload.certificate, issued_ms)?;
    let message = sig_structure(&PROTECTED, cose.payload);
    let signature = Signature::from_slice(cose.signature).map_err(|_| DocumentError::Signature)?;
    chain
        .leaf_key
        .verify(&message, &signature)
        .map_err(|_| DocumentError::Signature)?;
    Ok(Verified {
        document: payload.document,
        not_after_ms: chain.not_after_ms,
    })
}

/// The payload of a document the caller already trusts, such as one the NSM just returned to
/// this enclave, without checking its signature or certificates.
/// # Errors
/// The structure or a field is malformed.
pub fn parse(bytes: &[u8]) -> Result<Document, DocumentError> {
    let cose = Cose::parse(bytes)?;
    Ok(Payload::parse(cose.payload)?.document)
}

/// Decode one CBOR item that spans `bytes` exactly.
fn decode(bytes: &[u8]) -> Result<Value, DocumentError> {
    let mut rest = bytes;
    let value: Value = ciborium::from_reader(&mut rest)
        .map_err(|error| format_error(format!("CBOR: {error:?}")))?;
    if !rest.is_empty() {
        return Err(format_error("trailing bytes after the CBOR item"));
    }
    Ok(value)
}

/// The payload and the signature of a document.
struct Cose<'a> {
    payload: &'a [u8],
    signature: &'a [u8],
}

impl<'a> Cose<'a> {
    /// The envelope is read byte by byte, as the registry reads it (`NitroDocument.parse`): a CBOR
    /// decoder would also take other encodings of the same CBOR.
    fn parse(bytes: &'a [u8]) -> Result<Self, DocumentError> {
        if bytes.len() > MAX_DOCUMENT {
            return Err(format_error(format!(
                "{} bytes, more than {MAX_DOCUMENT}",
                bytes.len()
            )));
        }
        // This fixes the protected header, `{1: -35}` (ES384), and the empty unprotected header.
        let untagged = bytes.strip_prefix(&[COSE_SIGN1_TAG]).unwrap_or(bytes);
        let rest = untagged.strip_prefix(&ENVELOPE).ok_or_else(|| {
            format_error(
                "not the NSM's envelope [{1: -35}, {}, payload, signature], tag 18 optional",
            )
        })?;
        let (payload, rest) = envelope_bytes(rest, "payload")?;
        let (signature, rest) = envelope_bytes(rest, "signature")?;
        if signature.len() != SIGNATURE_LEN {
            return Err(format_error("the signature is not 96 bytes"));
        }
        if !rest.is_empty() {
            return Err(format_error("bytes after the document"));
        }
        Ok(Self { payload, signature })
    }
}

/// The byte string at the start of `bytes`, the envelope's `name`, and what follows it. The NSM
/// writes its length in the fewest bytes, and signs the payload with its length in that form: an
/// indefinite length, or a longer form, is not the NSM's envelope. A document is at most
/// [`MAX_DOCUMENT`] bytes, so a length takes at most two bytes.
fn envelope_bytes<'a>(bytes: &'a [u8], name: &str) -> Result<(&'a [u8], &'a [u8]), DocumentError> {
    let (length, rest) = match *bytes {
        [initial @ 0x40..=0x57, ref rest @ ..] => (usize::from(initial & 0x1f), rest),
        [0x58, length @ 24..=0xff, ref rest @ ..] => (usize::from(length), rest),
        [0x59, high @ 1..=0xff, low, ref rest @ ..] => {
            (usize::from(u16::from_be_bytes([high, low])), rest)
        }
        _ => {
            return Err(format_error(format!(
                "the {name} is not a byte string with its length in the fewest bytes, as in the \
                 NSM's envelope"
            )));
        }
    };
    if length > rest.len() {
        return Err(format_error(format!("the {name} is truncated")));
    }
    Ok(rest.split_at(length))
}

/// `Sig_structure` of `COSE_Sign1` (RFC 9052 §4.4) with empty external data:
/// `["Signature1", protected, h'', payload]`.
pub(crate) fn sig_structure(protected: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(protected.len() + payload.len() + 24);
    out.push(0x84);
    out.push(0x6a);
    out.extend_from_slice(b"Signature1");
    bytes_header(&mut out, protected.len());
    out.extend_from_slice(protected);
    out.push(0x40);
    bytes_header(&mut out, payload.len());
    out.extend_from_slice(payload);
    out
}

fn bytes_header(out: &mut Vec<u8>, len: usize) {
    // Lengths are below MAX_DOCUMENT, so at most two bytes.
    match u8::try_from(len) {
        Ok(short @ 0..24) => out.push(0x40 | short),
        Ok(byte) => out.extend_from_slice(&[0x58, byte]),
        Err(_) => {
            out.push(0x59);
            out.extend_from_slice(&u16::try_from(len).unwrap_or(u16::MAX).to_be_bytes());
        }
    }
}

struct Payload {
    document: Document,
    certificate: Vec<u8>,
    cabundle: Vec<Vec<u8>>,
}

impl Payload {
    fn parse(bytes: &[u8]) -> Result<Self, DocumentError> {
        let Value::Map(entries) = decode(bytes)? else {
            return Err(format_error("the payload is not a map"));
        };
        let mut seen = BTreeSet::new();
        let (mut module_id, mut timestamp_ms, mut pcrs, mut certificate, mut cabundle) =
            (None, None, None, None, None);
        let (mut digest, mut public_key, mut user_data, mut nonce) = (false, None, None, None);
        for (key, value) in entries {
            let Value::Text(key) = key else {
                return Err(format_error("a payload key is not text"));
            };
            if !seen.insert(key.clone()) {
                return Err(format_error(format!("`{key}` appears twice")));
            }
            match key.as_str() {
                "module_id" => module_id = Some(text(value, "module_id")?),
                "digest" => digest = text(value, "digest")? == "SHA384",
                "timestamp" => timestamp_ms = Some(timestamp(&value)?),
                "pcrs" => pcrs = Some(pcr_map(value)?),
                "certificate" => certificate = Some(bytes_field(value, "certificate", usize::MAX)?),
                "cabundle" => cabundle = Some(bundle(value)?),
                "public_key" => public_key = optional_bytes(value, "public_key", MAX_PUBLIC_KEY)?,
                "user_data" => user_data = optional_bytes(value, "user_data", MAX_USER_DATA)?,
                "nonce" => nonce = optional_bytes(value, "nonce", MAX_NONCE)?,
                // A field the NSM may add later carries nothing zkvm-tee reads.
                _ => {}
            }
        }
        if !digest {
            return Err(format_error("`digest` is missing or not SHA384"));
        }
        let missing = |name| format_error(format!("`{name}` is missing"));
        let module_id = module_id.ok_or_else(|| missing("module_id"))?;
        if module_id.is_empty() {
            return Err(format_error("`module_id` is empty"));
        }
        Ok(Self {
            document: Document {
                module_id,
                timestamp_ms: timestamp_ms.ok_or_else(|| missing("timestamp"))?,
                pcrs: pcrs.ok_or_else(|| missing("pcrs"))?,
                public_key,
                user_data,
                nonce,
            },
            certificate: certificate.ok_or_else(|| missing("certificate"))?,
            cabundle: cabundle.ok_or_else(|| missing("cabundle"))?,
        })
    }
}

fn text(value: Value, name: &str) -> Result<String, DocumentError> {
    match value {
        Value::Text(text) => Ok(text),
        _ => Err(format_error(format!("`{name}` is not text"))),
    }
}

fn timestamp(value: &Value) -> Result<u64, DocumentError> {
    match value {
        Value::Integer(integer) => u64::try_from(*integer)
            .ok()
            .filter(|ms| *ms > 0)
            .ok_or_else(|| format_error("`timestamp` is not a positive integer")),
        _ => Err(format_error("`timestamp` is not an integer")),
    }
}

fn bytes_field(value: Value, name: &str, max: usize) -> Result<Vec<u8>, DocumentError> {
    match value {
        Value::Bytes(bytes) if !bytes.is_empty() && bytes.len() <= max => Ok(bytes),
        _ => Err(format_error(format!(
            "`{name}` is not a byte string of 1 to {max} bytes"
        ))),
    }
}

fn optional_bytes(value: Value, name: &str, max: usize) -> Result<Option<Vec<u8>>, DocumentError> {
    match value {
        Value::Null => Ok(None),
        value => bytes_field(value, name, max).map(Some),
    }
}

fn pcr_map(value: Value) -> Result<BTreeMap<u8, [u8; PCR_LEN]>, DocumentError> {
    let Value::Map(entries) = value else {
        return Err(format_error("`pcrs` is not a map"));
    };
    let mut pcrs = BTreeMap::new();
    for (index, pcr) in entries {
        let index = match index {
            Value::Integer(index) => u8::try_from(index).ok().filter(|index| *index < 32),
            _ => None,
        }
        .ok_or_else(|| format_error("a PCR index is not an integer below 32"))?;
        let pcr: [u8; PCR_LEN] = match pcr {
            Value::Bytes(pcr) => pcr.try_into().ok(),
            _ => None,
        }
        .ok_or_else(|| format_error(format!("PCR{index} is not 48 bytes")))?;
        if pcrs.insert(index, pcr).is_some() {
            return Err(format_error(format!("PCR{index} appears twice")));
        }
    }
    Ok(pcrs)
}

fn bundle(value: Value) -> Result<Vec<Vec<u8>>, DocumentError> {
    match value {
        Value::Array(certificates) if (1..=MAX_BUNDLE).contains(&certificates.len()) => {
            certificates
                .into_iter()
                .map(|certificate| bytes_field(certificate, "cabundle", usize::MAX))
                .collect()
        }
        _ => Err(format_error(format!(
            "`cabundle` is not an array of 1 to {MAX_BUNDLE} certificates"
        ))),
    }
}

struct Chain {
    leaf_key: VerifyingKey,
    not_after_ms: u64,
}

impl Chain {
    /// `cabundle` is `root` first; the leaf follows the last intermediate. Every certificate
    /// must be valid at `at_ms`.
    fn verify(
        root: Root,
        cabundle: &[Vec<u8>],
        leaf: &[u8],
        at_ms: u64,
    ) -> Result<Self, DocumentError> {
        if root
            .fingerprint
            .is_some_and(|fingerprint| root.sha256() != fingerprint)
            || cabundle.first().map(Vec::as_slice) != Some(root.certificate())
        {
            return Err(DocumentError::Root(root));
        }
        let certificates = cabundle
            .iter()
            .map(Vec::as_slice)
            .chain([leaf])
            .map(Certificate::from_der)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| certificate_error(format!("DER: {error}")))?;
        let last = certificates.len() - 1;
        let mut not_after_ms = u64::MAX;
        for (depth, certificate) in certificates.iter().enumerate() {
            let tbs = &certificate.tbs_certificate;
            let issuer = &certificates[depth.saturating_sub(1)];
            if tbs.issuer != issuer.tbs_certificate.subject {
                return Err(certificate_error(format!(
                    "certificate {depth} is not issued by its predecessor"
                )));
            }
            if certificate.signature_algorithm.oid != ECDSA_WITH_SHA384
                || certificate.signature_algorithm.parameters.is_some()
                || tbs.signature != certificate.signature_algorithm
            {
                return Err(certificate_error(format!(
                    "certificate {depth} is not signed with ECDSA P-384 and SHA-384"
                )));
            }
            let signature = certificate
                .signature
                .as_bytes()
                .and_then(|der| Signature::from_der(der).ok())
                .ok_or_else(|| certificate_error(format!("certificate {depth}: signature")))?;
            let tbs_der = tbs.to_der().map_err(certificate_error)?;
            public_key(issuer)?
                .verify(&tbs_der, &signature)
                .map_err(|_| {
                    certificate_error(format!(
                        "certificate {depth}: the signature does not verify"
                    ))
                })?;

            let from_ms = unix_ms(tbs.validity.not_before)?;
            let until_ms = unix_ms(tbs.validity.not_after)?;
            if !(from_ms..=until_ms).contains(&at_ms) {
                return Err(certificate_error(format!(
                    "certificate {depth} is valid from {from_ms} to {until_ms} ms, not at {at_ms}"
                )));
            }
            not_after_ms = not_after_ms.min(until_ms);

            let (constraints, usage) = extensions(certificate, depth)?;
            if depth == last {
                if constraints.is_some_and(|constraints| constraints.ca)
                    || !usage.is_some_and(|usage| usage.digital_signature())
                {
                    return Err(certificate_error(
                        "the leaf is a CA or may not sign documents",
                    ));
                }
            } else {
                let Some(constraints) = constraints.filter(|constraints| constraints.ca) else {
                    return Err(certificate_error(format!(
                        "certificate {depth} is not a CA"
                    )));
                };
                if !usage.is_some_and(|usage| usage.key_cert_sign()) {
                    return Err(certificate_error(format!(
                        "certificate {depth} may not sign certificates"
                    )));
                }
                // CA certificates below this one, the leaf excluded.
                let below = last - 1 - depth;
                if constraints
                    .path_len_constraint
                    .is_some_and(|max| below > usize::from(max))
                {
                    return Err(certificate_error(format!(
                        "certificate {depth} allows {} CAs below it, the chain has {below}",
                        constraints.path_len_constraint.unwrap_or_default()
                    )));
                }
            }
        }
        Ok(Self {
            leaf_key: public_key(&certificates[last])?,
            not_after_ms,
        })
    }
}

fn public_key(certificate: &Certificate) -> Result<VerifyingKey, DocumentError> {
    let spki = &certificate.tbs_certificate.subject_public_key_info;
    let curve = spki
        .algorithm
        .parameters
        .as_ref()
        .and_then(|parameters| parameters.decode_as::<ObjectIdentifier>().ok());
    if spki.algorithm.oid != EC_PUBLIC_KEY || curve != Some(SECP384R1) {
        return Err(certificate_error("a key is not ECDSA P-384"));
    }
    spki.subject_public_key
        .as_bytes()
        .and_then(|point| VerifyingKey::from_sec1_bytes(point).ok())
        .ok_or_else(|| certificate_error("a P-384 key does not decode"))
}

/// Basic constraints and key usage; any other critical extension is refused.
fn extensions(
    certificate: &Certificate,
    depth: usize,
) -> Result<(Option<BasicConstraints>, Option<KeyUsage>), DocumentError> {
    let (mut constraints, mut usage) = (None, None);
    for extension in certificate
        .tbs_certificate
        .extensions
        .as_deref()
        .unwrap_or_default()
    {
        let value = extension.extn_value.as_bytes();
        let decode_error = |_| {
            certificate_error(format!(
                "certificate {depth}: extension {}",
                extension.extn_id
            ))
        };
        if extension.extn_id == BASIC_CONSTRAINTS {
            constraints = Some(BasicConstraints::from_der(value).map_err(decode_error)?);
        } else if extension.extn_id == KEY_USAGE {
            usage = Some(KeyUsage::from_der(value).map_err(decode_error)?);
        } else if extension.critical {
            return Err(certificate_error(format!(
                "certificate {depth}: unknown critical extension {}",
                extension.extn_id
            )));
        }
    }
    Ok((constraints, usage))
}

fn unix_ms(time: Time) -> Result<u64, DocumentError> {
    u64::try_from(time.to_unix_duration().as_millis())
        .map_err(|_| certificate_error("a validity time is out of range"))
}

#[cfg(all(test, feature = "sim"))]
mod tests {
    use super::*;
    use crate::{
        NitroVerifier,
        sim::{Clock, SimulatedNsm},
    };
    use alloc::vec;
    use zkvm_tee_attest::{EvidenceError, EvidenceVerifier as _, Platform as _};
    use zkvm_tee_types::{Evidence, PlatformKind, ReportData};

    /// A real document of a zkvm-tee enclave, under the AWS Nitro root.
    const GENERATION: &[u8] = include_bytes!("../tests/data/nitro-generation.cbor");

    fn simulated() -> Evidence {
        SimulatedNsm::new(SimulatedNsm::pcrs("a"), Clock::manual(1_800_000_000_000))
            .attest(&ReportData(vec![1; 32]), &[])
            .unwrap()
    }

    /// `document` with `root` alone as its CA bundle.
    fn under(document: &[u8], root: &[u8]) -> Vec<u8> {
        let encode = |value: &Value| {
            let mut bytes = Vec::new();
            ciborium::into_writer(value, &mut bytes).unwrap();
            bytes
        };
        let Value::Array(mut cose) = decode(document).unwrap() else {
            unreachable!()
        };
        let Value::Bytes(payload) = &cose[2] else {
            unreachable!()
        };
        let Value::Map(mut fields) = decode(payload).unwrap() else {
            unreachable!()
        };
        let (_, bundle) = fields
            .iter_mut()
            .find(|(key, _)| *key == Value::Text("cabundle".into()))
            .unwrap();
        *bundle = Value::Array(vec![Value::Bytes(root.to_vec())]);
        cose[2] = Value::Bytes(encode(&Value::Map(fields)));
        encode(&Value::Array(cose))
    }

    #[test]
    fn root_of_takes_the_first_ca_bundle_certificate() {
        let simulated = simulated().document;
        assert_eq!(Root::of(&simulated), Ok(Root::SIMULATION));
        assert_eq!(Root::of(GENERATION), Ok(Root::AWS));
        assert_eq!(
            Root::of(GENERATION).unwrap().sha256(),
            AWS_NITRO_ROOT_SHA256
        );
        assert!(verify_under(&simulated, Root::of(&simulated).unwrap()).is_ok());
        // The root that a document carries does not make the document one of that root's.
        let mut forged = simulated.clone();
        *forged.last_mut().unwrap() ^= 1;
        assert_eq!(
            verify_under(&forged, Root::of(&forged).unwrap()),
            Err(DocumentError::Signature)
        );
        // Nor does it make the certificates below it that root's: an enclave whose NSM gave it
        // such a document would not start.
        let foreign = under(&simulated, AWS_NITRO_ROOT);
        assert_eq!(Root::of(&foreign), Ok(Root::AWS));
        assert!(matches!(
            verify_under(&foreign, Root::of(&foreign).unwrap()),
            Err(DocumentError::Certificate(_))
        ));
        assert!(Root::of(&simulated[..simulated.len() - 1]).is_err());
    }

    /// An enclave takes the root from a document of its own NSM, and verifies its peers'
    /// documents under it: it admits the documents of that root, and of no other.
    #[test]
    fn verifier_under_document_root_admits_only_that_root() {
        let simulated = simulated();
        let nitro = Evidence {
            kind: PlatformKind::Nitro,
            document: GENERATION.to_vec(),
        };
        for (own, other) in [(&nitro, &simulated), (&simulated, &nitro)] {
            let verifier = NitroVerifier::new(Root::of(&own.document).unwrap());
            assert!(verifier.verify(own).is_ok());
            assert!(matches!(
                verifier.verify(other),
                Err(EvidenceError::Certificate(error)) if error.contains("the root of this enclave's NSM")
            ));
        }
    }
}
