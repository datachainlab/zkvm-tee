//! Register enclave signing keys using their generation documents (`nitro init --document`).
//!
//! - [`register_by_registrar`] verifies the document offchain at its issue time. The registrar
//!   submits the document to a registry that trusts its authentication.
//! - [`register_with_nitro_validator`] allows any sender to submit to an onchain verifier. It
//!   checks the registry's policy before paying to cache missing certificates, then submits
//!   the verifier's signature hints (`zkvm-tee-p384-hints`). Each certificate is cached in a
//!   separate transaction.
//!
//! The certificate manager pins the AWS Nitro root. Simulation documents can therefore register
//! only through an explicitly configured development registrar. Transactions are watched for the
//! requested number of confirmations.
use crate::{
    contracts::{
        cert_manager::CertManager::{self, CertManagerInstance},
        nitro_validator::NitroValidator,
        zkvm_tee_nitro_validator_registry::ZkvmTeeNitroValidatorRegistry::{
            self, ZkvmTeeNitroValidatorRegistryInstance,
        },
        zkvm_tee_registrar_registry::ZkvmTeeRegistrarRegistry,
    },
    ethereum::{Sent, send},
};
use alloy::{
    eips::BlockNumberOrTag,
    primitives::{Address, B256, Bytes, keccak256},
    providers::Provider,
};
use anyhow::{Context as _, Result, anyhow, bail, ensure};
use ciborium::Value;
use sha2::{Digest as _, Sha384};
use std::{fmt, time::Duration};
use zkvm_tee_attest::{expiry, key_document};
use zkvm_tee_nitro::document::Root;
use zkvm_tee_types::MeasurementDigest;

/// What a key document attests, verified offchain as `zkvm_tee_nitro::evidence` verifies it: at its
/// issue time, under the AWS Nitro root or the simulation root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyDocument {
    /// The signer's address, which the document's report data names.
    pub signer: Address,
    /// The document is a sealed key's: the enclave gave its host the key sealed with AWS KMS. A
    /// registry registers it only if it accepts sealed keys.
    pub sealed: bool,
    /// The enclave's measurement, by which a registry allows it.
    pub measurement: MeasurementDigest,
    /// The NSM's issue time (Unix milliseconds).
    pub issued_at_ms: u64,
    /// The earliest `notAfter` of the certificate chain (Unix milliseconds).
    pub not_after_ms: u64,
}

impl KeyDocument {
    /// Reads `document`, verified under `root`, as a key document. Which images may sign is not
    /// checked here: a registry allows them by their measurement, which this returns.
    /// # Errors
    /// `document` does not verify under `root`, or its report data is not a key document's.
    pub fn verify(document: &[u8], root: Root) -> Result<Self> {
        let evidence =
            zkvm_tee_nitro::evidence_under(document, root).map_err(|error| anyhow!("{error}"))?;
        let key = key_document(&evidence.report_data)?;
        Ok(Self {
            signer: Address::from(key.signer),
            sealed: key.sealed,
            measurement: evidence.measurement.digest(),
            issued_at_ms: evidence.issued_at_ms,
            not_after_ms: evidence.not_after_ms.context("no certificates")?,
        })
    }
}

/// The certificates of a document: its CA bundle, the root first, and its leaf.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    pub cabundle: Vec<Vec<u8>>,
    pub leaf: Vec<u8>,
}

impl Chain {
    /// The chain in `document`'s payload; [`KeyDocument::verify`] verifies it.
    /// # Errors
    /// `document` is not a `COSE_Sign1` structure with a CA bundle and a certificate.
    pub fn of(document: &[u8]) -> Result<Self> {
        let cose = match ciborium::from_reader(document)? {
            Value::Tag(18, inner) => *inner,
            cose => cose,
        };
        let Value::Array(items) = cose else {
            bail!("not a COSE_Sign1 array");
        };
        let Some(Value::Bytes(payload)) = items.get(2) else {
            bail!("no payload");
        };
        let Value::Map(fields) = ciborium::from_reader(payload.as_slice())? else {
            bail!("the payload is not a map");
        };
        let field = |name: &str| {
            fields
                .iter()
                .find(|(key, _)| *key == Value::Text(name.into()))
                .map(|(_, value)| value.clone())
                .with_context(|| format!("no `{name}`"))
        };
        let Value::Array(bundle) = field("cabundle")? else {
            bail!("`cabundle` is not an array");
        };
        let Value::Bytes(leaf) = field("certificate")? else {
            bail!("`certificate` is not a byte string");
        };
        let cabundle = bundle
            .into_iter()
            .map(|ca| match ca {
                Value::Bytes(ca) => Ok(ca),
                _ => Err(anyhow!("a CA certificate is not a byte string")),
            })
            .collect::<Result<Vec<_>>>()?;
        ensure!(!cabundle.is_empty(), "the CA bundle is empty");
        Ok(Self { cabundle, leaf })
    }
}

/// Why a registry that accepts no sealed key refuses a sealed key's document.
const NO_SEALED_KEYS: &str = "the document is of a key sealed with AWS KMS, and the registry \
                              registers no sealed key";

/// A transaction of a registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Cache the CA certificate at this index of the CA bundle (`verifyCACertWithHints`).
    CacheCa(usize),
    /// Cache the leaf certificate (`verifyClientCertWithHints`).
    CacheLeaf,
    /// `register`.
    Register,
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CacheCa(index) => write!(f, "cache CA {index}"),
            Self::CacheLeaf => f.write_str("cache the leaf"),
            Self::Register => f.write_str("register"),
        }
    }
}

/// A registered key and the transactions that registered it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registered {
    pub signer: Address,
    /// The key is sealed with AWS KMS, as its document says.
    pub sealed: bool,
    /// The key's expiry in the registry (Unix milliseconds).
    pub expires_at_ms: u64,
    pub transactions: Vec<(Step, Sent)>,
}

/// Register `document`, verified offchain under `root`, in the `ZkvmTeeRegistrarRegistry` at
/// `registry`. The sender needs `REGISTRAR_ROLE`.
/// # Errors
/// The document does not verify offchain, or the registry refuses it.
pub async fn register_by_registrar<P: Provider>(
    provider: &P,
    registry: Address,
    document: &[u8],
    root: Root,
    confirmations: u64,
) -> Result<Registered> {
    let key = KeyDocument::verify(document, root)?;
    after_issue(key.issued_at_ms).await?;
    let registry = ZkvmTeeRegistrarRegistry::new(registry, provider);
    ensure!(
        !key.sealed || registry.ACCEPTS_SEALED_KEYS().call().await?,
        NO_SEALED_KEYS
    );
    let sent = send(
        Step::Register,
        registry.register(Bytes::copy_from_slice(document), Bytes::new()),
        confirmations,
    )
    .await?;
    let expires_at_ms = registry.signers(key.signer).call().await?.expiresAtMs;
    Ok(Registered {
        signer: key.signer,
        sealed: key.sealed,
        expires_at_ms,
        transactions: vec![(Step::Register, sent)],
    })
}

/// Register `document`, a document of an enclave on AWS Nitro Enclaves, in the
/// `ZkvmTeeNitroValidatorRegistry` at `registry`, from any sender.
///
/// `CertManager` checks every certificate at the block's time, so the key registers only until
/// the leaf certificate of its document ends, about three hours after the key was generated.
/// # Errors
/// The document does not verify offchain, its chain has ended at the chain's latest block, the
/// registry would refuse the key at that block, or a transaction is refused.
pub async fn register_with_nitro_validator<P: Provider>(
    provider: &P,
    registry: Address,
    document: &[u8],
    confirmations: u64,
) -> Result<Registered> {
    let key = KeyDocument::verify(document, Root::Aws)?;
    after_issue(key.issued_at_ms).await?;
    let chain = Chain::of(document)?;
    let registry = ZkvmTeeNitroValidatorRegistry::new(registry, provider);
    let cert_manager = CertManager::new(registry.CERT_MANAGER().call().await?, provider);
    let validator = NitroValidator::new(registry.VALIDATOR().call().await?, provider);
    let latest = provider
        .get_block_by_number(BlockNumberOrTag::Latest)
        .await?
        .context("no latest block")?;
    let now_ms = latest.header.timestamp.saturating_mul(1000);
    ensure!(
        now_ms <= key.not_after_ms,
        "the document's certificates ended at {} ms, before the chain's latest block ({now_ms} ms)",
        key.not_after_ms
    );
    check_registry(&registry, &key, now_ms).await?;

    let mut transactions = Vec::new();
    // The root is pinned in `CertManager`; the CAs below it follow, each cached under its issuer.
    let mut parent = keccak256(&chain.cabundle[0]);
    for (index, ca) in chain.cabundle.iter().enumerate().skip(1) {
        let hash = cache_key(ca)?;
        if public_key(&cert_manager, hash).await?.is_empty() {
            let hints =
                zkvm_tee_p384_hints::certificate(ca, &public_key(&cert_manager, parent).await?)
                    .with_context(|| format!("{}: collect the hints", Step::CacheCa(index)))?;
            let call = cert_manager.verifyCACertWithHints(
                Bytes::copy_from_slice(ca),
                parent,
                hints.into(),
            );
            let sent = send(Step::CacheCa(index), call, confirmations).await?;
            transactions.push((Step::CacheCa(index), sent));
        }
        parent = hash;
    }
    let leaf = cache_key(&chain.leaf)?;
    if public_key(&cert_manager, leaf).await?.is_empty() {
        let hints = zkvm_tee_p384_hints::certificate(
            &chain.leaf,
            &public_key(&cert_manager, parent).await?,
        )
        .with_context(|| format!("{}: collect the hints", Step::CacheLeaf))?;
        let call = cert_manager.verifyClientCertWithHints(
            Bytes::copy_from_slice(&chain.leaf),
            parent,
            hints.into(),
        );
        let sent = send(Step::CacheLeaf, call, confirmations).await?;
        transactions.push((Step::CacheLeaf, sent));
    }

    // What the validator verifies: the `Sig_structure` of the document, as it frames it.
    let signed = validator
        .decodeAttestationTbs(Bytes::copy_from_slice(document))
        .call()
        .await?;
    let hints = zkvm_tee_p384_hints::signature(
        &Sha384::digest(&signed.attestationTbs),
        &signed.signature,
        &public_key(&cert_manager, leaf).await?,
    )
    .with_context(|| format!("{}: collect the hints", Step::Register))?;
    let call = registry.register(Bytes::copy_from_slice(document), hints.into());
    let sent = send(Step::Register, call, confirmations).await?;
    transactions.push((Step::Register, sent));
    let expires_at_ms = registry.signers(key.signer).call().await?.expiresAtMs;
    Ok(Registered {
        signer: key.signer,
        sealed: key.sealed,
        expires_at_ms,
        transactions,
    })
}

/// Refuse `key` where `register` would refuse it at `now_ms` for a reason that time does not cure,
/// before the certificates are paid for: the registry's state at the latest block, checked as
/// `register` checks it after the document. The state may change before `register` runs, which
/// checks it again.
async fn check_registry<P: Provider>(
    registry: &ZkvmTeeNitroValidatorRegistryInstance<&P>,
    key: &KeyDocument,
    now_ms: u64,
) -> Result<()> {
    ensure!(!registry.paused().call().await?, "the registry is paused");
    ensure!(
        registry
            .isMeasurementAllowed(key.measurement.0.into())
            .call()
            .await?,
        "the registry does not allow the measurement {}",
        key.measurement
    );
    ensure!(
        !key.sealed || registry.ACCEPTS_SEALED_KEYS().call().await?,
        NO_SEALED_KEYS
    );
    let max_age_ms = registry.maxAgeMs().call().await?;
    let expires_at_ms = expiry(max_age_ms, key.issued_at_ms);
    ensure!(
        now_ms < expires_at_ms,
        "under the registry's key lifetime ({max_age_ms} ms) the key expired at {expires_at_ms} ms, \
         before the chain's latest block ({now_ms} ms)"
    );
    let known = registry.signers(key.signer).call().await?;
    ensure!(!known.revoked, "the key {} is revoked", key.signer);
    ensure!(
        known.expiresAtMs == 0,
        "the key {} registered already",
        key.signer
    );
    Ok(())
}

/// Wait, if need be, for the second after `issued_at_ms`: blocks carry their time in seconds,
/// and a registry refuses a document issued after its block, as a key generated a moment ago
/// would be. A document issued later than that is refused at once.
async fn after_issue(issued_at_ms: u64) -> Result<()> {
    let wait = (issued_at_ms.div_ceil(1000) * 1000).saturating_sub(crate::now_ms()?);
    ensure!(
        wait <= 1000,
        "the document was issued after now, at {issued_at_ms} ms"
    );
    tokio::time::sleep(Duration::from_millis(wait)).await;
    Ok(())
}

/// The key under which `CertManager` caches a certificate below the root: the keccak256 of its
/// `tbsCertificate`, as encoded in it (`_certCacheKey`). The pinned root's is that of all of it.
/// # Errors
/// `certificate` is not a DER `SEQUENCE` that starts with one.
pub fn cache_key(certificate: &[u8]) -> Result<B256> {
    let (whole, content) = der_sequence(certificate).context("a certificate")?;
    ensure!(
        whole.len() == certificate.len(),
        "bytes after a certificate"
    );
    let (tbs, _) = der_sequence(content).context("a `tbsCertificate`")?;
    Ok(keccak256(tbs))
}

/// The DER `SEQUENCE` at the start of `bytes`: its whole encoding, and its content.
fn der_sequence(bytes: &[u8]) -> Result<(&[u8], &[u8])> {
    ensure!(bytes.first() == Some(&0x30), "not a DER `SEQUENCE`");
    let (length, header) = match bytes.get(1).copied() {
        Some(short @ 0..=0x7f) => (usize::from(short), 2),
        Some(long @ 0x81..=0x84) => {
            let size = usize::from(long - 0x80);
            let length = bytes
                .get(2..2 + size)
                .context("truncated DER length")?
                .iter()
                .fold(0, |length, byte| (length << 8) | usize::from(*byte));
            (length, 2 + size)
        }
        _ => bail!("unsupported DER length"),
    };
    let end = header + length;
    ensure!(end <= bytes.len(), "truncated DER `SEQUENCE`");
    Ok((&bytes[..end], &bytes[header..end]))
}

/// The public key of a certificate as `CertManager` caches it; empty when it has not.
async fn public_key<P: Provider>(
    cert_manager: &CertManagerInstance<&P>,
    certificate: B256,
) -> Result<Bytes> {
    Ok(cert_manager.loadVerified(certificate).call().await?.pubKey)
}
