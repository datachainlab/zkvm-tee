//! Simulated Nitro enclaves, for development and tests: NSM attestation documents in the NSM's
//! envelope and payload, whose chain starts with a simulation root instead of the AWS Nitro root.
//!
//! The root's key is public ([`ROOT_SEED`]): anyone can make a document under it, so a document
//! proves nothing. Only [`Root::SIMULATION`](crate::document::Root::SIMULATION) and
//! [`NitroVerifier::simulated`](crate::NitroVerifier::simulated) name it, and they exist, like
//! this module, only with the `sim` feature, which the Nitro enclave does not enable.
//!
//! A [`SimulatedNsm`] makes documents as the NSM does: a leaf certificate, valid for three hours,
//! at its first document, and a new one at the first document after it ends (its key, like the
//! root's, comes from [`ROOT_SEED`], here with the leaf's first second); the payload in the
//! NSM's encoding, an indefinite-length map of its nine fields in its order, with the report
//! data in `user_data` and the caller's key in `public_key`, each null if there is none (key and
//! claim documents have no key; a document that an enclave only reads the NSM's time from has
//! neither), and a null `nonce`. Its PCRs stand for an image ([`SimulatedNsm::pcrs`]); a debug
//! enclave's are zeros, as Nitro zeroes them.
use crate::document::{self, EC_PUBLIC_KEY, ECDSA_WITH_SHA384, PROTECTED, SECP384R1};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use ciborium::Value;
use p384::ecdsa::{DerSignature, Signature, SigningKey, VerifyingKey, signature::Signer as _};
use sha2::{Digest as _, Sha384};
use std::{
    str::FromStr,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use x509_cert::{
    Certificate, TbsCertificate, Version,
    der::{
        Any, Encode,
        asn1::{BitString, OctetString, UtcTime},
        oid::AssociatedOid,
    },
    ext::{
        Extension,
        pkix::{BasicConstraints, KeyUsage, KeyUsages},
    },
    name::RdnSequence,
    serial_number::SerialNumber,
    spki::{AlgorithmIdentifierOwned, SubjectPublicKeyInfoOwned},
    time::{Time, Validity},
};
use zkvm_tee_attest::{Platform, PlatformError};
use zkvm_tee_types::{Evidence, Measurement, Pcr, PlatformKind, ReportData};

/// The simulation root's key. Public on purpose.
pub const ROOT_SEED: [u8; 48] = [0x5a; 48];
/// The simulation root certificate, which `root_certificate` makes from [`ROOT_SEED`].
pub const ROOT_CERTIFICATE: &[u8] = include_bytes!("../assets/simulation_root.der");
const ROOT_NAME: &str = "CN=zkvm-tee simulation root,O=zkvm-tee";
const LEAF_NAME: &str = "CN=zkvm-tee simulated enclave,O=zkvm-tee";
/// The simulation root's validity: 1970-01-01 to 2049-12-31, the last date that `UTCTime` encodes.
#[cfg(test)]
const ROOT_VALIDITY_S: (u64, u64) = (0, 2_524_607_999);
/// How long the NSM's leaf certificates last.
const LEAF_LIFETIME_S: u64 = 3 * 60 * 60;
const MODULE_ID: &str = "i-00000000000000000-enc0000000000000000";
/// PCR0 to PCR15, as the NSM reports them.
const PCRS: u8 = 16;
const PCR_DOMAIN: &[u8] = b"zkvm-tee.simulated-pcr.v1";
/// The start and the end of an indefinite-length map, in which the NSM writes the payload.
const MAP_START: u8 = 0xbf;
const BREAK: u8 = 0xff;

/// The simulated NSM's notion of trusted time.
#[derive(Debug)]
pub enum Clock {
    System,
    /// Starts at the given time and moves only when advanced. For tests.
    Manual(AtomicU64),
}

impl Clock {
    #[must_use]
    pub const fn manual(now_ms: u64) -> Self {
        Self::Manual(AtomicU64::new(now_ms))
    }

    /// # Panics
    /// If the system clock is before 1970 or beyond `u64` milliseconds.
    fn now_ms(&self) -> u64 {
        match self {
            Self::System => SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock after 1970")
                .as_millis()
                .try_into()
                .expect("milliseconds fit u64"),
            Self::Manual(now) => now.load(Ordering::SeqCst),
        }
    }
}

/// The current leaf certificate and its key.
struct Leaf {
    key: SigningKey,
    certificate: Vec<u8>,
    not_after_ms: u64,
}

/// A simulated NSM: documents under the simulation root, a measurement and a clock.
pub struct SimulatedNsm {
    pcrs: [Pcr; 3],
    debug: bool,
    clock: Clock,
    leaf: Mutex<Option<Leaf>>,
}

impl SimulatedNsm {
    #[must_use]
    pub const fn new(pcrs: [Pcr; 3], clock: Clock) -> Self {
        Self {
            pcrs,
            debug: false,
            clock,
            leaf: Mutex::new(None),
        }
    }

    /// Make this a debug enclave's NSM: like Nitro, its documents carry PCR0 to PCR2 of zeros,
    /// whatever its image.
    #[must_use]
    pub const fn with_debug(mut self, debug: bool) -> Self {
        self.debug = debug;
        self
    }

    /// PCR0 to PCR2 standing for an image built from `identity`.
    #[must_use]
    pub fn pcrs(identity: &str) -> [Pcr; 3] {
        [0, 1, 2].map(|index| pcr(index, identity))
    }

    #[must_use]
    pub fn now_ms(&self) -> u64 {
        self.clock.now_ms()
    }

    /// Advance a manual clock.
    /// # Panics
    /// On the system clock.
    pub fn advance(&self, ms: u64) {
        match &self.clock {
            Clock::Manual(now) => {
                now.fetch_add(ms, Ordering::SeqCst);
            }
            Clock::System => panic!("the system clock cannot be advanced"),
        }
    }

    /// PCR0 to PCR2 as its documents report them.
    const fn measured(&self) -> [Pcr; 3] {
        if self.debug { [[0; 48]; 3] } else { self.pcrs }
    }

    /// A document as the NSM makes it, with `user_data` and `public_key`, each null if it is
    /// empty.
    fn document(&self, user_data: &[u8], public_key: &[u8]) -> Result<Vec<u8>, PlatformError> {
        let now_ms = self.now_ms();
        let mut current = self
            .leaf
            .lock()
            .map_err(|_| PlatformError("leaf lock poisoned".into()))?;
        let leaf = match &mut *current {
            Some(leaf) if now_ms <= leaf.not_after_ms => leaf,
            slot => slot.insert(Leaf::new(now_ms).map_err(PlatformError)?),
        };
        let measured = self.measured();
        let pcrs = (0..PCRS)
            .map(|index| {
                let value = measured.get(usize::from(index)).map_or([0; 48], |pcr| *pcr);
                (Value::Integer(index.into()), Value::Bytes(value.to_vec()))
            })
            .collect();
        let optional = |bytes: &[u8]| {
            if bytes.is_empty() {
                Value::Null
            } else {
                Value::Bytes(bytes.to_vec())
            }
        };
        let fields = [
            ("module_id", Value::Text(MODULE_ID.into())),
            ("digest", Value::Text("SHA384".into())),
            ("timestamp", Value::Integer(now_ms.into())),
            ("pcrs", Value::Map(pcrs)),
            ("certificate", Value::Bytes(leaf.certificate.clone())),
            (
                "cabundle",
                Value::Array(vec![Value::Bytes(ROOT_CERTIFICATE.to_vec())]),
            ),
            ("public_key", optional(public_key)),
            ("user_data", optional(user_data)),
            ("nonce", Value::Null),
        ];
        let mut payload = vec![MAP_START];
        for (name, value) in fields {
            payload.extend(encode(&Value::Text(name.into()))?);
            payload.extend(encode(&value)?);
        }
        payload.push(BREAK);
        let signature: Signature = leaf
            .key
            .sign(&document::sig_structure(&PROTECTED, &payload));
        encode(&Value::Array(vec![
            Value::Bytes(PROTECTED.to_vec()),
            Value::Map(Vec::new()),
            Value::Bytes(payload),
            Value::Bytes(signature.to_bytes().to_vec()),
        ]))
    }
}

impl Platform for SimulatedNsm {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Nitro
    }

    fn measurement(&self) -> Result<Measurement, PlatformError> {
        let [pcr0, pcr1, pcr2] = self.measured();
        Ok(Measurement::Nitro { pcr0, pcr1, pcr2 })
    }

    fn attest(
        &self,
        report_data: &ReportData,
        public_key: &[u8],
    ) -> Result<Evidence, PlatformError> {
        Ok(Evidence {
            kind: PlatformKind::Nitro,
            document: self.document(&report_data.0, public_key)?,
        })
    }

    fn trusted_time(&self) -> Result<u64, PlatformError> {
        Ok(self.now_ms())
    }

    fn check_entropy(&self) -> Result<(), PlatformError> {
        Ok(())
    }
}

impl Leaf {
    /// A leaf for documents from `now_ms`, valid for three hours from its second, which also
    /// makes its key and serial number.
    fn new(now_ms: u64) -> Result<Self, String> {
        let from_s = now_ms / 1000;
        let until_s = from_s + LEAF_LIFETIME_S;
        let seed = Sha384::new()
            .chain_update(ROOT_SEED)
            .chain_update(from_s.to_be_bytes())
            .finalize();
        let key = SigningKey::from_slice(&seed).map_err(|error| error.to_string())?;
        let certificate = certificate(
            &from_s.to_be_bytes(),
            LEAF_NAME,
            (from_s, until_s),
            key.verifying_key(),
            false,
        )?;
        Ok(Self {
            key,
            certificate,
            not_after_ms: until_s * 1000,
        })
    }
}

fn pcr(index: u8, identity: &str) -> Pcr {
    Sha384::new()
        .chain_update(PCR_DOMAIN)
        .chain_update([index])
        .chain_update(identity)
        .finalize()
        .into()
}

/// The simulation root certificate: self-signed by [`ROOT_SEED`], a CA for leaf certificates
/// only. Deterministic, so it is [`ROOT_CERTIFICATE`].
#[cfg(test)]
fn root_certificate() -> Result<Vec<u8>, String> {
    let key = root_key();
    certificate(&[1], ROOT_NAME, ROOT_VALIDITY_S, key.verifying_key(), true)
}

fn root_key() -> SigningKey {
    SigningKey::from_bytes(&ROOT_SEED.into()).expect("the simulation root seed is a scalar")
}

/// A certificate for `key`, signed by the simulation root: the root itself (`ca`) or a leaf
/// that signs documents.
fn certificate(
    serial: &[u8],
    subject: &str,
    (from_s, until_s): (u64, u64),
    key: &VerifyingKey,
    ca: bool,
) -> Result<Vec<u8>, String> {
    let error = |error: x509_cert::der::Error| error.to_string();
    let algorithm = AlgorithmIdentifierOwned {
        oid: ECDSA_WITH_SHA384,
        parameters: None,
    };
    let usage = if ca {
        KeyUsages::KeyCertSign | KeyUsages::CRLSign
    } else {
        KeyUsages::DigitalSignature.into()
    };
    let tbs = TbsCertificate {
        version: Version::V3,
        serial_number: SerialNumber::new(serial).map_err(error)?,
        signature: algorithm.clone(),
        issuer: name(ROOT_NAME)?,
        validity: Validity {
            not_before: time(from_s)?,
            not_after: time(until_s)?,
        },
        subject: name(subject)?,
        subject_public_key_info: SubjectPublicKeyInfoOwned {
            algorithm: AlgorithmIdentifierOwned {
                oid: EC_PUBLIC_KEY,
                parameters: Some(Any::encode_from(&SECP384R1).map_err(error)?),
            },
            subject_public_key: BitString::from_bytes(key.to_sec1_point(false).as_bytes())
                .map_err(error)?,
        },
        issuer_unique_id: None,
        subject_unique_id: None,
        extensions: Some(vec![
            extension(&BasicConstraints {
                ca,
                path_len_constraint: ca.then_some(0),
            })?,
            extension(&KeyUsage(usage))?,
        ]),
    };
    let signature: DerSignature = root_key().sign(&tbs.to_der().map_err(error)?);
    Certificate {
        tbs_certificate: tbs,
        signature_algorithm: algorithm,
        signature: BitString::from_bytes(signature.as_bytes()).map_err(error)?,
    }
    .to_der()
    .map_err(error)
}

fn name(name: &str) -> Result<RdnSequence, String> {
    RdnSequence::from_str(name).map_err(|error| error.to_string())
}

fn time(seconds: u64) -> Result<Time, String> {
    UtcTime::from_unix_duration(Duration::from_secs(seconds))
        .map(Time::UtcTime)
        .map_err(|error| error.to_string())
}

/// A critical extension.
fn extension<T: Encode + AssociatedOid>(value: &T) -> Result<Extension, String> {
    Ok(Extension {
        extn_id: T::OID,
        critical: true,
        extn_value: value
            .to_der()
            .and_then(OctetString::new)
            .map_err(|error| error.to_string())?,
    })
}

fn encode(value: &Value) -> Result<Vec<u8>, PlatformError> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out)
        .map_err(|error| PlatformError(format!("CBOR: {error}")))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn public_seed_reproduces_simulation_root_certificate() {
        assert_eq!(super::root_certificate().unwrap(), super::ROOT_CERTIFICATE);
    }
}
