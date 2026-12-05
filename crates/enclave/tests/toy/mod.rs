//! A zkVM with no real machine, for the runtime's tests: a request names an input and the peers'
//! claims, and its "execution" claims `keccak256(input || peer claims)`. The runtime's behaviour
//! does not depend on the zkVM, so these tests need none.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use zkvm_tee_protocol::{Attest, Engine, ErrorCode, ErrorReport, PeerClaim, Zkvm};
use zkvm_tee_types::{Digest, Evidence, TeeReceipt, keccak256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toy;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToyAttest {
    pub input: Vec<u8>,
    pub peers: Vec<PeerClaim>,
    pub claim_document: bool,
}

impl Attest for ToyAttest {
    fn peers(&self) -> &[PeerClaim] {
        &self.peers
    }

    fn claim_document(&self) -> bool {
        self.claim_document
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToyAttested {
    pub receipt: TeeReceipt,
    pub claim_document: Option<Evidence>,
}

impl Zkvm for Toy {
    type Attest = ToyAttest;
    type Attested = ToyAttested;
}

pub type Request = zkvm_tee_protocol::Request<Toy>;
pub type Response = zkvm_tee_protocol::Response<Toy>;

/// The peer claims an engine was given, per `resolve` call.
pub type Given = Arc<Mutex<Vec<Vec<Digest>>>>;

/// Refuses an empty input and records the peer claims it is given. With `panics`, it panics
/// when it resolves, as an executor bug reachable from a Guest would.
#[derive(Default)]
pub struct ToyEngine {
    pub given: Given,
    pub panics: bool,
}

/// The claim of `input` over `peer_claims`.
pub fn claim(input: &[u8], peer_claims: &[Digest]) -> Digest {
    let claims: Vec<&[u8]> = peer_claims
        .iter()
        .map(|claim| &claim.as_bytes()[..])
        .collect();
    Digest::from(keccak256(&[&[input][..], &claims].concat()))
}

pub fn request(input: &[u8], peers: Vec<PeerClaim>, claim_document: bool) -> ToyAttest {
    ToyAttest {
        input: input.to_vec(),
        peers,
        claim_document,
    }
}

impl Engine for ToyEngine {
    type Zkvm = Toy;
    type Validated<'r> = &'r ToyAttest;
    type Resolved = Digest;

    fn environment_prefixes(&self) -> &[&str] {
        &["ZKVM_TEE_TOY_ENGINE_"]
    }

    fn validate<'r>(&self, request: &'r ToyAttest) -> Result<&'r ToyAttest, ErrorReport> {
        if request.input.is_empty() {
            return Err(ErrorReport::new(ErrorCode::Request, None, "empty input"));
        }
        Ok(request)
    }

    fn resolve(&self, request: &&ToyAttest, peer_claims: &[Digest]) -> Result<Digest, ErrorReport> {
        self.given.lock().unwrap().push(peer_claims.to_vec());
        assert!(!self.panics, "engine bug");
        Ok(claim(&request.input, peer_claims))
    }

    fn claim_digest(resolved: &Digest) -> Digest {
        *resolved
    }

    fn attested(_: Digest, receipt: TeeReceipt, claim_document: Option<Evidence>) -> ToyAttested {
        ToyAttested {
            receipt,
            claim_document,
        }
    }
}
