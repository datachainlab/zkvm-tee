//! The zkvm-tee enclave runtime, generic over the platform and the zkVM's engine.
//!
//! [`Enclave::boot`] checks the process environment and the RNG, obtains the signing key and
//! takes its generation document, a key document that names the key's address (a sealed key's
//! document if the key was sealed for the host), or, for a restored key, checks the generation
//! document stored with it. [`Enclave::attest`] validates
//! a request, admits its peers' claims by their claim documents, resolves the DAG with the
//! zkVM's [`Engine`] and signs only the root's claim that the engine gives (for RISC Zero,
//! `ReceiptClaim::ok(image_id, journal)`), with the times of the peer documents it relies on. On
//! request it also attests that claim with a claim document, for a parent in another enclave.
//! [`serve`] answers framed requests on any [`Listener`].
pub mod server;

pub use server::{Listener, PendingInit, TCP_TIMEOUT, await_init, serve};

use k256::ecdsa::SigningKey;
use std::{
    fmt,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::atomic::{AtomicU64, AtomicUsize, Ordering},
};
use zkvm_tee_attest::{
    AdmissionError, KeyProvider, NO_EXPIRY, Platform, Policy, ProvidedKey, Verifiers,
};
use zkvm_tee_protocol::{
    Attest, Engine, ErrorCode, ErrorReport, PROTOCOL_VERSION, PeerClaim, Request, Response,
    StatusInfo, Zkvm,
};
use zkvm_tee_types::{
    Address, Digest, Evidence, Measurement, PeerTimes, ReportData, TeeReceipt, address,
};

/// Runtime settings outside the image's rules: they bound work and never change what is signed.
/// The engine holds the limits on requests and executions.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Attest requests executing at once; more are refused with [`ErrorCode::Busy`].
    pub max_concurrent: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_concurrent: std::thread::available_parallelism().map_or(1, usize::from),
        }
    }
}

#[derive(Debug)]
pub enum BootError {
    /// A variable is set that the engine's executor reads, such as one of RISC Zero's `RISC0_*`.
    Environment(String),
    Platform(zkvm_tee_attest::PlatformError),
    Key(zkvm_tee_attest::KeyError),
    /// The generation document stored with a restored key is not admitted here.
    Generation(AdmissionError),
    /// The generation document stored with a restored key is admitted, and is of a key that was
    /// never sealed.
    Unsealed,
    /// The generation document stored with a restored key is admitted, and is of another key.
    OtherKey,
}

impl fmt::Display for BootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Environment(name) => write!(f, "{name} must not be set in an enclave"),
            Self::Platform(error) => write!(f, "{error}"),
            Self::Key(error) => write!(f, "{error}"),
            Self::Generation(error) => write!(f, "the restored key's generation document: {error}"),
            Self::Unsealed => {
                f.write_str("the restored key's generation document is not a sealed key's")
            }
            Self::OtherKey => {
                f.write_str("the restored key's generation document is of another key")
            }
        }
    }
}

impl std::error::Error for BootError {}

impl From<zkvm_tee_attest::PlatformError> for BootError {
    fn from(error: zkvm_tee_attest::PlatformError) -> Self {
        Self::Platform(error)
    }
}

/// Free execution slots; a slot is returned when its guard drops.
struct Slots {
    capacity: usize,
    used: AtomicUsize,
}

struct Slot<'a>(&'a AtomicUsize);

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Slots {
    // `try_update` is this method's name from Rust 1.95, above the minimum that the package
    // declares.
    #[allow(deprecated)]
    fn acquire(&self) -> Option<Slot<'_>> {
        self.used
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |used| {
                (used < self.capacity).then_some(used + 1)
            })
            .ok()
            .map(|_| Slot(&self.used))
    }
}

/// The peers' claims of a request, admitted.
struct Admitted {
    /// Their claims, in request order.
    claims: Vec<Digest>,
    /// The peer documents the root relies on through them.
    times: PeerTimes,
}

/// The request and answer of an `Attest` for the engine `E`.
type AttestOf<E> = <<E as Engine>::Zkvm as Zkvm>::Attest;
type AttestedOf<E> = <<E as Engine>::Zkvm as Zkvm>::Attested;

pub struct Enclave<P, E> {
    platform: P,
    verifiers: Verifiers,
    engine: E,
    key: SigningKey,
    signer: Address,
    measurement: Measurement,
    peers: Policy,
    slots: Slots,
    attested: AtomicU64,
    failed: AtomicU64,
    busy: AtomicU64,
}

/// A report of the runtime's own, about no node of the request: the engine names the node in
/// its reports of a node's failure.
fn report(code: ErrorCode, message: impl fmt::Display) -> ErrorReport {
    ErrorReport::new(code, None, &message.to_string())
}

impl<P: Platform, E: Engine> Enclave<P, E> {
    /// Boot: check the environment, then obtain the key and its original generation document.
    /// The document is returned separately for the host to keep; the runtime does not retain it.
    /// `verifiers` verify peers' claim documents; they must include this platform's verifier
    /// for peers to be admitted, and a peer must have this enclave's measurement.
    /// # Errors
    /// See [`BootError`].
    pub fn boot(
        platform: P,
        verifiers: Verifiers,
        engine: E,
        keys: &mut dyn KeyProvider,
        config: Config,
    ) -> Result<(Self, Evidence), BootError> {
        let prefixes = engine.environment_prefixes();
        if let Some(name) = std::env::vars_os()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .find(|name| prefixes.iter().any(|prefix| name.starts_with(prefix)))
        {
            return Err(BootError::Environment(name));
        }
        let measurement = platform.measurement()?;
        // This enclave's own documents, and peers' claim documents. No age limit here: a
        // receipt names the oldest peer document, and its verifier checks that document's age as
        // it checks the signer's.
        let own = Policy {
            measurements: [measurement.digest()].into(),
            max_age_ms: NO_EXPIRY,
            accept_kms_sealed_keys: true,
        };
        let (key, evidence) = match keys.signing_key(&platform).map_err(BootError::Key)? {
            ProvidedKey::Generated(key) => {
                let signer = address(key.verifying_key());
                let evidence = platform.attest(&ReportData::key_document(signer), &[])?;
                (key, evidence)
            }
            ProvidedKey::Sealed(key) => {
                let signer = address(key.verifying_key());
                let evidence =
                    platform.attest(&ReportData::kms_sealed_key_document(signer), &[])?;
                (key, evidence)
            }
            ProvidedKey::Restored { key, document } => {
                let now_ms = platform.trusted_time()?;
                let generated = own
                    .admit(&verifiers, &document, now_ms)
                    .map_err(BootError::Generation)?;
                // Only a sealed key has a sealed file: its document says so.
                if !generated.kms_sealed {
                    return Err(BootError::Unsealed);
                }
                if generated.address != address(key.verifying_key()) {
                    return Err(BootError::OtherKey);
                }
                (key, document)
            }
        };
        Ok((
            Self {
                signer: address(key.verifying_key()),
                engine,
                slots: Slots {
                    capacity: config.max_concurrent,
                    used: AtomicUsize::new(0),
                },
                platform,
                verifiers,
                key,
                measurement,
                peers: own,
                attested: AtomicU64::new(0),
                failed: AtomicU64::new(0),
                busy: AtomicU64::new(0),
            },
            evidence,
        ))
    }

    #[must_use]
    pub const fn signer(&self) -> Address {
        self.signer
    }

    /// The enclave image's measurement, which fixes what the key signs.
    #[must_use]
    pub const fn measurement(&self) -> &Measurement {
        &self.measurement
    }

    #[must_use]
    pub const fn platform(&self) -> &P {
        &self.platform
    }

    #[must_use]
    pub fn status(&self) -> StatusInfo {
        let count = |value: usize| u32::try_from(value).unwrap_or(u32::MAX);
        StatusInfo {
            protocol: PROTOCOL_VERSION,
            in_flight: count(self.slots.used.load(Ordering::SeqCst)),
            capacity: count(self.slots.capacity),
            attested: self.attested.load(Ordering::SeqCst),
            failed: self.failed.load(Ordering::SeqCst),
            busy: self.busy.load(Ordering::SeqCst),
        }
    }

    /// Resolve the request and sign the root's claim. Nothing is signed unless every node
    /// passes the engine's checks (for RISC Zero, `zkvm_tee_risc0_core::check`) with assumptions closed by
    /// its own children.
    /// # Errors
    /// The request is refused or a node fails; the engine's report of a node's failure names the
    /// node.
    pub fn attest(&self, request: &AttestOf<E>) -> Result<AttestedOf<E>, ErrorReport> {
        let Some(_slot) = self.slots.acquire() else {
            self.busy.fetch_add(1, Ordering::SeqCst);
            return Err(report(ErrorCode::Busy, "every execution slot is busy"));
        };
        // Backends turn executor panics into errors; this catches anything else, so a panic
        // never escapes with a slot or counter unaccounted for.
        let result = catch_unwind(AssertUnwindSafe(|| self.resolve(request)))
            .unwrap_or_else(|_| Err(report(ErrorCode::Internal, "internal error")));
        let counter = if result.is_ok() {
            &self.attested
        } else {
            &self.failed
        };
        counter.fetch_add(1, Ordering::SeqCst);
        result
    }

    fn resolve(&self, request: &AttestOf<E>) -> Result<AttestedOf<E>, ErrorReport> {
        let validated = self.engine.validate(request)?;
        let admitted = self.admit_peers(request.peers())?;
        let resolved = self.engine.resolve(&validated, &admitted.claims)?;
        let claim_digest = E::claim_digest(&resolved);
        let receipt = TeeReceipt::sign(&self.key, claim_digest, admitted.times);
        // Only a claim that passed every check gets a claim document, never one the host names.
        let claim_document = request
            .claim_document()
            .then(|| {
                self.platform
                    .attest(&ReportData::claim(&claim_digest, admitted.times), &[])
            })
            .transpose()
            .map_err(|error| report(ErrorCode::Platform, error))?;
        Ok(E::attested(resolved, receipt, claim_document))
    }

    /// Admit every peer's claim by its claim document alone: the document must verify at
    /// trusted time, come from this enclave's measurement, and bind the claim and its
    /// peer time. No peer key is involved. The root relies on every
    /// peer, so its receipt carries the oldest of their documents and of what they rely on.
    fn admit_peers(&self, peers: &[PeerClaim]) -> Result<Admitted, ErrorReport> {
        if peers.is_empty() {
            return Ok(Admitted {
                claims: Vec::new(),
                times: PeerTimes::NONE,
            });
        }
        let now_ms = self
            .platform
            .trusted_time()
            .map_err(|error| report(ErrorCode::Platform, error))?;
        let mut claims = Vec::with_capacity(peers.len());
        let mut times = PeerTimes::NONE;
        for (j, peer) in peers.iter().enumerate() {
            let admitted = self
                .peers
                .admit_claim(
                    &self.verifiers,
                    &peer.document,
                    peer.claim_digest,
                    peer.peers,
                    now_ms,
                )
                .map_err(|error| report(ErrorCode::Peer, format_args!("peer {j}: {error}")))?;
            claims.push(admitted.claim_digest);
            times = times.min(admitted.times());
        }
        Ok(Admitted { claims, times })
    }

    /// Answer one request.
    #[must_use]
    pub fn handle(&self, request: Request<E::Zkvm>) -> Response<E::Zkvm> {
        match request {
            Request::Status { protocol } if protocol == PROTOCOL_VERSION => {
                Response::Status(self.status())
            }
            Request::Status { protocol } => Response::Error(report(
                ErrorCode::Protocol,
                format_args!(
                    "protocol {protocol} is not supported; this enclave speaks {PROTOCOL_VERSION}"
                ),
            )),
            Request::Init { .. } => Response::Error(report(
                ErrorCode::Protocol,
                "the enclave is already running",
            )),
            Request::Signed { .. } => Response::Error(report(
                ErrorCode::Protocol,
                "no KMS request is waiting for a signature",
            )),
            Request::Attest(request) => match self.attest(&request) {
                Ok(attested) => Response::Attested(Box::new(attested)),
                Err(error) => Response::Error(error),
            },
        }
    }
}
