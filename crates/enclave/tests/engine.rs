//! The runtime with an engine of no real zkVM: what it signs, what it passes to the engine and
//! what it returns are the same for every zkVM.
mod toy;

use std::sync::Arc;
use toy::{Given, Request, Response, ToyAttested, ToyEngine, request};
use zkvm_tee_attest::{Ephemeral, Platform, Policy, Verifiers, verify_claim_document};
use zkvm_tee_enclave::{Config, Enclave};
use zkvm_tee_nitro::{
    SimulatedNitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{ErrorCode, ErrorReport, PeerClaim};
use zkvm_tee_types::{Digest, Evidence, PeerTimes, keccak256};

const NOW_MS: u64 = 1_800_000_000_000;

type TestEnclave = Enclave<Arc<SimulatedNsm>, ToyEngine>;

fn boot(platform: &Arc<SimulatedNsm>) -> (TestEnclave, Evidence, Given) {
    let given = Given::default();
    let (enclave, document) = Enclave::boot(
        Arc::clone(platform),
        Verifiers::default().with(SimulatedNitroVerifier),
        ToyEngine {
            given: Arc::clone(&given),
            panics: false,
        },
        &mut Ephemeral,
        Config::default(),
    )
    .unwrap();
    (enclave, document, given)
}

fn calls(given: &Given) -> Vec<Vec<Digest>> {
    given.lock().unwrap().clone()
}

#[test]
fn the_runtime_signs_the_engines_claim_and_passes_it_admitted_peers() {
    let platform = Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("toy engine"),
        Clock::manual(NOW_MS),
    ));
    let (enclave, _, given) = boot(&platform);
    let policy = Policy {
        measurements: [platform.measurement().unwrap().digest()].into(),
        max_age_ms: 60_000,
    };
    let verifiers = Verifiers::default().with(SimulatedNitroVerifier);

    // A leaf: the claim the engine gives is signed, and attested by a claim document on request.
    let leaf = enclave.attest(&request(b"leaf", Vec::new(), true)).unwrap();
    let leaf_claim = Digest::from(keccak256(&[b"leaf"]));
    assert_eq!(leaf.receipt.claim_digest, leaf_claim);
    assert_eq!(leaf.receipt.signer(), Ok(enclave.signer()));
    assert_eq!(leaf.receipt.peers, PeerTimes::NONE);
    let document = leaf.claim_document.clone().unwrap();
    verify_claim_document(
        &document,
        leaf_claim,
        PeerTimes::NONE,
        &verifiers,
        &policy,
        NOW_MS,
    )
    .unwrap();

    // A parent over two peers' claims, admitted by their documents and given in request order.
    let other = enclave
        .attest(&request(b"other", Vec::new(), true))
        .unwrap();
    let peer = |attested: &ToyAttested| PeerClaim {
        document: attested.claim_document.clone().unwrap(),
        claim_digest: attested.receipt.claim_digest,
        peers: attested.receipt.peers,
    };
    let parent = enclave
        .attest(&request(b"parent", vec![peer(&other), peer(&leaf)], false))
        .unwrap();
    let claims = [other.receipt.claim_digest, leaf_claim];
    assert_eq!(calls(&given).last().unwrap(), &claims);
    assert_eq!(
        parent.receipt.claim_digest,
        Digest::from(keccak256(&[
            b"parent",
            claims[0].as_bytes(),
            claims[1].as_bytes()
        ]))
    );
    assert_eq!(parent.receipt.peers.oldest_evidence_ms, NOW_MS);
    assert_eq!(parent.claim_document, None);
}

#[test]
fn peers_need_a_claim_document_of_the_same_measurement() {
    let platform = Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("toy engine"),
        Clock::manual(NOW_MS),
    ));
    let (a, key_document, _) = boot(&platform);
    let (b, _, given) = boot(&platform);
    let item = |enclave: &TestEnclave| {
        let attested = enclave.attest(&request(b"leaf", Vec::new(), true)).unwrap();
        PeerClaim {
            document: attested.claim_document.unwrap(),
            claim_digest: attested.receipt.claim_digest,
            peers: attested.receipt.peers,
        }
    };
    let peer_error = |claim: PeerClaim| {
        let executed = calls(&given).len();
        let report = b
            .attest(&request(b"parent", vec![claim], false))
            .unwrap_err();
        assert_eq!(report.code, ErrorCode::Peer);
        assert_eq!(calls(&given).len(), executed);
        report.message
    };

    // Another build, on the same simulated root.
    let other = Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("another build"),
        Clock::manual(NOW_MS),
    ));
    assert!(peer_error(item(&boot(&other).0)).contains("measurement"));
    // Debug enclaves share the zero measurement, but are no peers of a production image.
    let debugging = || {
        Arc::new(
            SimulatedNsm::new(SimulatedNsm::pcrs("toy engine"), Clock::manual(NOW_MS))
                .with_debug(true),
        )
    };
    let debug_claim = item(&boot(&debugging()).0);
    assert!(peer_error(debug_claim.clone()).contains("measurement"));
    assert!(
        boot(&debugging())
            .0
            .attest(&request(b"parent", vec![debug_claim], false))
            .is_ok()
    );

    // A claim document binds both its claim and the peer time on which it relies.
    let honest = item(&a);
    for forged in [
        PeerClaim {
            claim_digest: Digest::from([5; 32]),
            ..honest.clone()
        },
        PeerClaim {
            peers: PeerTimes {
                oldest_evidence_ms: NOW_MS,
            },
            ..honest.clone()
        },
        // A generation document binds a key, not a claim.
        PeerClaim {
            document: key_document,
            ..honest.clone()
        },
    ] {
        assert!(peer_error(forged).contains("is not a claim document's"));
    }
    assert!(
        b.attest(&request(b"parent", vec![honest.clone()], false))
            .is_ok()
    );
    // The runtime has no age limit: verifiers judge the oldest time carried in the receipt.
    platform.advance(30 * 24 * 60 * 60 * 1_000);
    let late = b.attest(&request(b"parent", vec![honest], false)).unwrap();
    assert_eq!(late.receipt.peers.oldest_evidence_ms, NOW_MS);
}

#[test]
fn the_engines_errors_and_messages_are_the_zkvms() {
    let platform = Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("toy engine"),
        Clock::manual(NOW_MS),
    ));
    let (enclave, _, given) = boot(&platform);
    // The engine's report comes back as it gave it, and nothing is executed.
    assert_eq!(
        enclave.attest(&request(b"", Vec::new(), false)),
        Err(ErrorReport::new(ErrorCode::Request, None, "empty input"))
    );
    assert_eq!(calls(&given), Vec::<Vec<Digest>>::new());
    // The protocol carries the zkVM's own messages.
    match enclave.handle(Request::Attest(Box::new(request(b"x", Vec::new(), false)))) {
        Response::Attested(attested) => {
            assert_eq!(
                attested.receipt.claim_digest,
                Digest::from(keccak256(&[b"x"]))
            );
        }
        other => panic!("expected an attested response, got {other:?}"),
    }
    assert_eq!(enclave.status().attested, 1);
    assert_eq!(enclave.status().failed, 1);
}
