//! Claim documents of a composition between two Nitro enclaves of one EIF (measurement
//! `a475fc3f…`), taken on EC2. A child enclave attested the leaf Guest's claim
//! (`attest --peer-claim`), the claim document of `enclave_documents.rs`; a parent enclave,
//! booted after the child stopped, admitted that claim by its document alone and attested the
//! compose Guest's claim over it (`attest --peer`).
use zkvm_tee_attest::{AdmissionError, ClaimCheckError, Policy, Verifiers, verify_claim_document};
use zkvm_tee_nitro::{NitroVerifier, document};
use zkvm_tee_types::{Digest, Evidence, MeasurementDigest, PeerTimes, PlatformKind};

const LEAF: &[u8] = include_bytes!("data/nitro-claim.cbor");
const COMPOSE: &[u8] = include_bytes!("data/nitro-peer-compose.cbor");
const MEASUREMENT: &str = "a475fc3f0e27ac5d40c609affa125d9fdcb8023048b2c6ac58f13613da33e7bc";
/// The claims of the leaf and compose Guests, `ReceiptClaim::ok` of their image IDs and
/// journals, which `zkvm-tee-risc0`'s tests compute from them.
const LEAF_CLAIM: &str = "8d23e45f7e0e4ee9d33661b27b7f9a10655f61e030050e6ee4b270eaf8e92205";
const COMPOSE_CLAIM: &str = "46c6b15ea2853cc33fc2bd654b15ebbe636a61863e6ce5e83f89f1e8780accd0";
/// The peer time the parent's receipt carried: the issue time of the child's document.
const PEERS: PeerTimes = PeerTimes {
    oldest_evidence_ms: 1_795_697_435_568,
};
const DAY_MS: u64 = 86_400_000;

fn bytes32(hex: &str) -> [u8; 32] {
    hex::decode(hex).unwrap().try_into().unwrap()
}

fn nitro(document: &[u8]) -> Evidence {
    Evidence {
        kind: PlatformKind::Nitro,
        document: document.to_vec(),
    }
}

/// A key lifetime of a day.
fn policy() -> Policy {
    Policy {
        measurements: [MeasurementDigest::from(bytes32(MEASUREMENT))].into(),
        max_age_ms: DAY_MS,
    }
}

#[test]
fn the_parent_document_binds_the_times_of_the_child_document() {
    let verifiers = Verifiers::default().with(NitroVerifier);
    let check = |document: &[u8], claim: &str, peers: PeerTimes, now_ms: u64| {
        verify_claim_document(
            &nitro(document),
            Digest::from(bytes32(claim)),
            peers,
            &verifiers,
            &policy(),
            now_ms,
        )
    };
    // The parent took the child's time from the child's document.
    let leaf = document::verify(LEAF).unwrap();
    assert_eq!(
        PeerTimes {
            oldest_evidence_ms: leaf.document.timestamp_ms,
        },
        PEERS
    );
    let issued = document::parse(COMPOSE).unwrap().timestamp_ms;
    assert!(issued > PEERS.oldest_evidence_ms);
    check(LEAF, LEAF_CLAIM, PeerTimes::NONE, issued).unwrap();
    let admitted = check(COMPOSE, COMPOSE_CLAIM, PEERS, issued).unwrap();
    assert_eq!(admitted.claim_digest.to_string(), COMPOSE_CLAIM);
    assert_eq!(admitted.peers, PEERS);

    // The parent's document admits the claim with the child's time only.
    let later = PeerTimes {
        oldest_evidence_ms: PEERS.oldest_evidence_ms + 1,
    };
    for other in [PeerTimes::NONE, later] {
        assert!(matches!(
            check(COMPOSE, COMPOSE_CLAIM, other, issued),
            Err(ClaimCheckError::Admission(AdmissionError::ClaimBinding))
        ));
    }
    // The parent's claim counts while the child's document does: until a day after it.
    let end = PEERS.oldest_evidence_ms + DAY_MS;
    assert!(check(COMPOSE, COMPOSE_CLAIM, PEERS, end - 1).is_ok());
    assert!(matches!(
        check(COMPOSE, COMPOSE_CLAIM, PEERS, end),
        Err(ClaimCheckError::StalePeers { .. })
    ));
}
