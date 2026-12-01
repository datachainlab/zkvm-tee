//! The runtime when its platform fails, as a trusted NSM can: by not answering, not by lying.
//! What needs the platform fails with it, and nothing stands in for what the platform did not
//! give: no key without the platform's entropy, no answer without the document that it asks
//! for, no peer without the platform's time. The rest goes on, and all of it once the platform
//! answers again. The NSM's own checks at boot run in the end-to-end tests, where an EIF's
//! enclave meets an NSM that fails (`cli/tests/e2e/qemu.rs`).
mod toy;

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
};
use toy::{Given, ToyEngine, request};
use zkvm_tee_attest::{Ephemeral, Platform, PlatformError, Verifiers};
use zkvm_tee_enclave::{BootError, Config, Enclave};
use zkvm_tee_nitro::{
    NitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{ErrorCode, PeerClaim};
use zkvm_tee_types::{Evidence, Measurement, PlatformKind, ReportData};

const NOW_MS: u64 = 1_800_000_000_000;

/// A simulated NSM whose documents, time and entropy check fail while they are told to.
struct Failing {
    nsm: SimulatedNsm,
    documents: AtomicBool,
    time: AtomicBool,
    entropy: AtomicBool,
    /// The documents asked for, given or not.
    asked: AtomicUsize,
}

fn failed(what: &str) -> PlatformError {
    PlatformError(format!("{what} failed"))
}

impl Platform for Failing {
    fn kind(&self) -> PlatformKind {
        self.nsm.kind()
    }

    fn measurement(&self) -> Result<Measurement, PlatformError> {
        self.nsm.measurement()
    }

    fn attest(
        &self,
        report_data: &ReportData,
        public_key: &[u8],
    ) -> Result<Evidence, PlatformError> {
        self.asked.fetch_add(1, SeqCst);
        if self.documents.load(SeqCst) {
            return Err(failed("the document"));
        }
        self.nsm.attest(report_data, public_key)
    }

    fn trusted_time(&self) -> Result<u64, PlatformError> {
        if self.time.load(SeqCst) {
            return Err(failed("the time"));
        }
        self.nsm.trusted_time()
    }

    fn check_entropy(&self) -> Result<(), PlatformError> {
        if self.entropy.load(SeqCst) {
            return Err(failed("the entropy check"));
        }
        self.nsm.check_entropy()
    }
}

fn failing() -> Arc<Failing> {
    Arc::new(Failing {
        nsm: SimulatedNsm::new(
            SimulatedNsm::pcrs("failing platform"),
            Clock::manual(NOW_MS),
        ),
        documents: AtomicBool::new(false),
        time: AtomicBool::new(false),
        entropy: AtomicBool::new(false),
        asked: AtomicUsize::new(0),
    })
}

type TestEnclave = Enclave<Arc<Failing>, ToyEngine>;

fn boot(platform: &Arc<Failing>, given: &Given) -> Result<(TestEnclave, Evidence), BootError> {
    Enclave::boot(
        Arc::clone(platform),
        Verifiers::default().with(NitroVerifier::simulated()),
        ToyEngine {
            given: Arc::clone(given),
            panics: false,
        },
        &mut Ephemeral,
        Config::default(),
    )
}

#[test]
fn boot_requires_platform_entropy_and_generation_document() {
    let platform = failing();
    let given = Given::default();
    // No key is made from the kernel's RNG until the platform has checked its source: none is
    // made, so none is attested.
    platform.entropy.store(true, SeqCst);
    let Err(error) = boot(&platform, &given) else {
        panic!("booted without the platform's entropy")
    };
    assert!(matches!(error, BootError::Key(_)), "{error}");
    assert_eq!(platform.asked.load(SeqCst), 0);
    // A key without its generation document is no enclave's.
    platform.entropy.store(false, SeqCst);
    platform.documents.store(true, SeqCst);
    let Err(error) = boot(&platform, &given) else {
        panic!("booted without a generation document")
    };
    assert!(matches!(error, BootError::Platform(_)), "{error}");
    platform.documents.store(false, SeqCst);
    assert!(boot(&platform, &given).is_ok());
}

#[test]
fn claim_document_failure_fails_only_its_request() {
    let platform = failing();
    let (enclave, _) = boot(&platform, &Given::default()).unwrap();
    platform.documents.store(true, SeqCst);
    // The claim is signed before its document is asked for: neither comes back.
    let report = enclave
        .attest(&request(b"leaf", Vec::new(), true))
        .unwrap_err();
    assert_eq!(report.code, ErrorCode::Platform);
    // A request for no document needs none.
    let alone = enclave
        .attest(&request(b"leaf", Vec::new(), false))
        .unwrap();
    assert_eq!(alone.claim_document, None);
    let status = enclave.status();
    assert_eq!(
        (status.attested, status.failed, status.in_flight),
        (1, 1, 0)
    );
    platform.documents.store(false, SeqCst);
    let leaf = enclave.attest(&request(b"leaf", Vec::new(), true)).unwrap();
    assert!(leaf.claim_document.is_some());
}

#[test]
fn peers_are_admitted_only_at_the_platforms_time() {
    let platform = failing();
    let (leaf_enclave, _) = boot(&platform, &Given::default()).unwrap();
    let leaf = leaf_enclave
        .attest(&request(b"leaf", Vec::new(), true))
        .unwrap();
    let peer = PeerClaim {
        document: leaf.claim_document.unwrap(),
        claim_digest: leaf.receipt.claim_digest,
        peers: leaf.receipt.peers,
    };
    let given = Given::default();
    let (enclave, _) = boot(&platform, &given).unwrap();
    platform.time.store(true, SeqCst);
    // No other clock stands in: the peer is not admitted, and nothing is executed.
    let report = enclave
        .attest(&request(b"parent", vec![peer.clone()], false))
        .unwrap_err();
    assert_eq!(report.code, ErrorCode::Platform);
    assert!(given.lock().unwrap().is_empty());
    // A request with no peer needs no time.
    assert!(
        enclave
            .attest(&request(b"alone", Vec::new(), false))
            .is_ok()
    );
    platform.time.store(false, SeqCst);
    assert!(
        enclave
            .attest(&request(b"parent", vec![peer], false))
            .is_ok()
    );
}
