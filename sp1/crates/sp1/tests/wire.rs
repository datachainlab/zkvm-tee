//! The protocol's SP1 messages encode as these bytes, fixed when the messages were defined: a
//! change to an encoding must change them on purpose.
use serde::{Serialize, de::DeserializeOwned};
use serde_bytes::ByteBuf;
use std::fmt::Debug;
use zkvm_tee_protocol::{ChildRef, PeerClaim, Program};
use zkvm_tee_sp1::{
    AttestRequest, Attested, Node, NodeReport, ProgramVKey, Request, Response, Statement,
};
use zkvm_tee_types::{
    Digest, Evidence, PeerTimes, PlatformKind, SIGNATURE_LEN, SignatureScheme, TeeReceipt,
};

const REQUEST_ATTEST: &str = concat!(
    "020103010203010005d0d0d0d0d09fbffefc099fbffefc099fbffefc099fbffefc099fbffefc099fbffefc099fbffefc",
    "099fbffefc0907015a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5aebd6addb06ebd6ad",
    "db06ebd6addb06ebd6addb06ebd6addb06ebd6addb06ebd6addb06ebd6addb0601000202040500020100010001808040",
    "018080802001",
);
const RESPONSE_ATTESTED: &str = concat!(
    "0200befdfaf50bbefdfaf50bbefdfaf50bbefdfaf50bbefdfaf50bbefdfaf50bbefdfaf50bbefdfaf50bffffffffffff",
    "ffffff014141414141414141414141414141414141414141414141414141414141414141414141414141414141414141",
    "414141414141414141414141414141414141414141415a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a",
    "5a5a5a5a5a5a0d7075626c69632076616c756573010005c0c0c0c0c001befdfaf50bbefdfaf50bbefdfaf50bbefdfaf5",
    "0bbefdfaf50bbefdfaf50bbefdfaf50bbefdfaf50b5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a",
    "5a5a5a5a5a0df0a2040200d209036f757400",
);

fn peer_claim() -> PeerClaim {
    PeerClaim {
        document: Evidence {
            kind: PlatformKind::Nitro,
            document: vec![0xd0; 5],
        },
        claim_digest: Digest::from([0x9f; 32]),
        peers: PeerTimes {
            oldest_evidence_ms: 7,
        },
    }
}

fn statement() -> Statement {
    Statement {
        program_vkey: ProgramVKey([0x5a; 32]),
        public_values_digest: Digest::from([0x6b; 32]),
    }
}

fn request() -> Request {
    Request::Attest(Box::new(AttestRequest {
        programs: vec![Program(vec![1, 2, 3])],
        peers: vec![peer_claim()],
        peer_statements: vec![statement()],
        nodes: vec![Node {
            program: 0,
            stdin: vec![ByteBuf::from(vec![4, 5]), ByteBuf::from(Vec::new())],
            children: vec![ChildRef::Peer(0), ChildRef::Peer(0)],
            max_cycles: Some(1 << 20),
            max_data_bytes: Some(64 << 20),
        }],
        claim_document: true,
    }))
}

fn response() -> Response {
    Response::Attested(Box::new(Attested {
        receipt: TeeReceipt {
            scheme: SignatureScheme::Secp256k1Keccak,
            claim_digest: Digest::from([0xbe; 32]),
            peers: PeerTimes::NONE,
            signature: [0x41; SIGNATURE_LEN],
        },
        program_vkey: ProgramVKey([0x5a; 32]),
        public_values: b"public values".to_vec(),
        claim_document: Some(Evidence {
            kind: PlatformKind::Nitro,
            document: vec![0xc0; 5],
        }),
        nodes: vec![NodeReport {
            claim_digest: Digest::from([0xbe; 32]),
            program_vkey: ProgramVKey([0x5a; 32]),
            public_values_len: 13,
            cycles: 70_000,
            verified: 2,
            vkey_cached: false,
            elapsed_us: 1_234,
            stdout: b"out".to_vec(),
            stderr: Vec::new(),
        }],
    }))
}

fn check<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T, expected: &str) {
    let bytes = postcard::to_allocvec(value).unwrap();
    assert_eq!(hex::encode(&bytes), expected);
    assert_eq!(&postcard::from_bytes::<T>(&bytes).unwrap(), value);
}

#[test]
fn attest_request_matches_wire_fixture() {
    check(&request(), REQUEST_ATTEST);
}

#[test]
fn attested_response_matches_wire_fixture() {
    check(&response(), RESPONSE_ATTESTED);
}
