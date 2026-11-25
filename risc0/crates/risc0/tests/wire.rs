//! The protocol's RISC Zero messages encode as these bytes, and decode from them: a change to an
//! encoding must change them on purpose.
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;
use zkvm_tee_protocol::{
    Booted, ChildRef, ErrorCode, ErrorReport, KmsRequest, PeerClaim, Program, SealedKey, Sealing,
    StatusInfo,
};
use zkvm_tee_risc0::{AttestRequest, Attested, Node, NodeReport, Request, Response};
use zkvm_tee_types::{
    Digest, Evidence, PeerTimes, PlatformKind, SIGNATURE_LEN, SignatureScheme, TeeReceipt,
};

const REQUEST_STATUS: &str = "0005";
const REQUEST_INIT: &str = concat!(
    "0105012861726e3a6177733a6b6d733a75732d656173742d313a3132333435363738393031323a6b65792f6bc03e0104",
    "dadadada065e5e5e5e5e5e0005e0e0e0e0e0"
);
const REQUEST_ATTEST: &str = concat!(
    "020203010203820104040404040404040404040404040404040404040404040404040404040404040404040404040404",
    "040404040404040404040404040404040404040404040404040404040404040404040404040404040404040404040404",
    "040404040404040404040404040404040404040404040404040404040404040404040404040404040404010005d0d0d0",
    "d0d09fccb4a103bb84a58205d7bc95e306f3f485c4088fadf6a40aabe5e6850cc79dd7e60de3d5c7c70ffa8dd1e39934",
    "02010307070702036172670001014b015600000180808020000000000200000100018080808080200001"
);
const REQUEST_SIGNED: &str = "03010d417574686f72697a6174696f6e0441575334";
const RESPONSE_ERROR: &str = "01060102026e6f";
const RESPONSE_ATTESTED: &str = concat!(
    "0200be8ab19a05dac2a1fb06f6fa91dc0892b382bd0aaeebf29d0ccaa3e3fe0de6dbd3df0f8292c0b801ac0241000102",
    "030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132",
    "333435363738393a3b3c3d3e3f40ddc8ad9307f9809ef40895b98ed50ab1f1feb50ccda9ef960ee9e1dff70f8598ccd0",
    "01a1d0bcb1030d6a6f75726e616c206279746573010005c0c0c0c0c001fc86aa8c0998bf9aed0ab4f78ace0cd0affbae",
    "0eece7eb0f889ed8e801a4d6c8c903c08eb9aa059bc5a6850bb7fd96e60cd3b587c70eefedf7278ba4e48002a7dcd4e1",
    "03c394c5c205dfccb5a3070df0a204808008020301c0c407036f757400",
);
const RESPONSE_STATUS: &str = "00050102ac020405";
const RESPONSE_SIGN: &str = "0307446563727970740975732d656173742d31027b7d";
const RESPONSE_BOOTED: &str = "040005e0e0e0e0e0010101010200050303030303";
const PEER_CLAIM: &str = concat!(
    "0005d0d0d0d0d09fccb4a103bb84a58205d7bc95e306f3f485c4088fadf6a40aabe5e6850cc79dd7e60de3d5c7c70ffa",
    "8dd1e39934"
);
const RECEIPT: &str = concat!(
    "00be8ab19a05dac2a1fb06f6fa91dc0892b382bd0aaeebf29d0ccaa3e3fe0de6dbd3df0f8292c0b801ac024100010203",
    "0405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f30313233",
    "3435363738393a3b3c3d3e3f40"
);

fn digest(seed: u8) -> Digest {
    Digest::from(core::array::from_fn::<u8, 32, _>(|i| {
        seed.wrapping_mul(31)
            .wrapping_add(u8::try_from(i).unwrap().wrapping_mul(7))
    }))
}

fn evidence(byte: u8) -> Evidence {
    Evidence {
        kind: PlatformKind::Nitro,
        document: vec![byte; 5],
    }
}

fn peer_claim() -> PeerClaim {
    PeerClaim {
        document: evidence(0xd0),
        claim_digest: digest(1),
        peers: PeerTimes {
            oldest_evidence_ms: 1_793_626_228_474,
        },
    }
}

fn receipt() -> TeeReceipt {
    TeeReceipt {
        scheme: SignatureScheme::Secp256k1Keccak,
        claim_digest: digest(2),
        peers: PeerTimes {
            oldest_evidence_ms: 300,
        },
        signature: core::array::from_fn::<u8, SIGNATURE_LEN, _>(|i| u8::try_from(i).unwrap()),
    }
}

/// `message` encodes as `hex`, which decodes as `message`.
fn same<T: Serialize + DeserializeOwned + PartialEq + Debug>(message: &T, hex: &str) {
    let wire = postcard::to_allocvec(message).unwrap();
    assert_eq!(hex::encode(&wire), hex, "{message:?}");
    assert_eq!(&postcard::from_bytes::<T>(&wire).unwrap(), message);
}

#[test]
fn requests_keep_their_encoding() {
    same(&Request::Status { protocol: 5 }, REQUEST_STATUS);
    same(
        &Request::Init {
            protocol: 5,
            sealing: Some(Sealing {
                key_arn: "arn:aws:kms:us-east-1:123456789012:key/k".into(),
                proxy_port: 8000,
                sealed: Some(SealedKey {
                    data_key: vec![0xda; 4],
                    key: vec![0x5e; 6],
                    document: evidence(0xe0),
                }),
            }),
        },
        REQUEST_INIT,
    );
    let attest = AttestRequest {
        programs: vec![Program(vec![1, 2, 3]), Program(vec![4; 130])],
        peers: vec![peer_claim()],
        nodes: vec![
            Node {
                program: 1,
                stdin: vec![7; 3],
                args: vec!["arg".into(), String::new()],
                env: vec![("K".into(), "V".into())],
                children: vec![],
                max_user_cycles: None,
                max_data_bytes: Some(64 << 20),
            },
            Node {
                program: 0,
                stdin: Vec::new(),
                args: Vec::new(),
                env: Vec::new(),
                children: vec![ChildRef::Node(0), ChildRef::Peer(0)],
                max_user_cycles: Some(1 << 40),
                max_data_bytes: None,
            },
        ],
        claim_document: true,
    };
    same(&Request::Attest(Box::new(attest)), REQUEST_ATTEST);
    same(
        &Request::Signed {
            headers: vec![("Authorization".into(), "AWS4".into())],
        },
        REQUEST_SIGNED,
    );
    same(&peer_claim(), PEER_CLAIM);
}

#[test]
fn responses_keep_their_encoding() {
    same(
        &Response::Error(ErrorReport::new(ErrorCode::Claim, Some(2), "no")),
        RESPONSE_ERROR,
    );
    let attested = Attested {
        receipt: receipt(),
        image_id: digest(3),
        journal: b"journal bytes".to_vec(),
        claim_document: Some(evidence(0xc0)),
        nodes: vec![NodeReport {
            claim_digest: digest(4),
            image_id: digest(5),
            journal_len: 13,
            user_cycles: 70_000,
            total_cycles: 131_072,
            segments: 2,
            assumptions_recorded: 3,
            assumptions_closed: 1,
            elapsed_us: 123_456,
            stdout: b"out".to_vec(),
            stderr: Vec::new(),
        }],
    };
    same(&Response::Attested(Box::new(attested)), RESPONSE_ATTESTED);
    same(
        &Response::Status(StatusInfo {
            protocol: 5,
            in_flight: 1,
            capacity: 2,
            attested: 300,
            failed: 4,
            busy: 5,
        }),
        RESPONSE_STATUS,
    );
    same(
        &Response::Sign(KmsRequest {
            operation: "Decrypt".into(),
            region: "us-east-1".into(),
            body: b"{}".to_vec(),
        }),
        RESPONSE_SIGN,
    );
    same(
        &Response::Booted(Box::new(Booted {
            document: evidence(0xe0),
            sealed: Some(SealedKey {
                data_key: vec![1],
                key: vec![2],
                document: evidence(3),
            }),
        })),
        RESPONSE_BOOTED,
    );
    same(&receipt(), RECEIPT);
}

#[test]
fn digests_keep_their_bytes() {
    assert_eq!(
        digest(0).to_string(),
        "00070e151c232a31383f464d545b626970777e858c939aa1a8afb6bdc4cbd2d9"
    );
    assert_eq!(
        digest(1).to_string(),
        "1f262d343b424950575e656c737a81888f969da4abb2b9c0c7ced5dce3eaf1f8"
    );
    assert_eq!(
        digest(2).to_string(),
        "3e454c535a61686f767d848b9299a0a7aeb5bcc3cad1d8dfe6edf4fb02091017"
    );
}
