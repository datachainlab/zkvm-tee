//! Document verification on a real NSM document: `data/teels-document.cbor`, taken by teels
//! on an EC2 instance (us-east-1). Its user data is not zkvm-tee's report data, so it exercises
//! the document layer only.
use ciborium::Value;
use sha2::{Digest as _, Sha256};
use zkvm_tee_nitro::document::{self, AWS_NITRO_ROOT, AWS_NITRO_ROOT_SHA256, DocumentError, Root};

const TEELS: &[u8] = include_bytes!("data/teels-document.cbor");
/// The document's timestamp.
const ISSUED_MS: u64 = 1_766_251_574_656;
/// The leaf certificate's `notAfter`, 2025-12-20T19:42:53Z: the earliest in the chain.
const LEAF_NOT_AFTER_MS: u64 = 1_766_259_773_000;

fn decode(bytes: &[u8]) -> Value {
    ciborium::from_reader(bytes).unwrap()
}

fn encode(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out).unwrap();
    out
}

/// The document with its payload map changed by `edit`; the signature no longer matches.
fn with_payload(edit: impl FnOnce(&mut Vec<(Value, Value)>)) -> Vec<u8> {
    let Value::Array(mut cose) = decode(TEELS) else {
        unreachable!()
    };
    let Value::Bytes(payload) = &cose[2] else {
        unreachable!()
    };
    let Value::Map(mut entries) = decode(payload) else {
        unreachable!()
    };
    edit(&mut entries);
    cose[2] = Value::Bytes(encode(&Value::Map(entries)));
    encode(&Value::Array(cose))
}

fn field<'a>(entries: &'a mut [(Value, Value)], name: &str) -> &'a mut Value {
    &mut entries
        .iter_mut()
        .find(|(key, _)| *key == Value::Text(name.into()))
        .unwrap()
        .1
}

#[test]
fn the_pinned_root_is_the_one_aws_publishes() {
    assert_eq!(Sha256::digest(AWS_NITRO_ROOT)[..], AWS_NITRO_ROOT_SHA256);
}

#[test]
fn a_real_document_verifies_at_its_issue_time() {
    let verified = document::verify(TEELS).unwrap();
    let document = verified.document;
    assert_eq!(
        document.module_id,
        "i-04fdef09172a77952-enc019b3ca44152d2fd"
    );
    assert_eq!(document.timestamp_ms, ISSUED_MS);
    assert_eq!(
        document.pcrs.keys().copied().collect::<Vec<_>>(),
        (0..16).collect::<Vec<_>>()
    );
    assert_eq!(document.user_data.map(|data| data.len()), Some(13));
    assert_eq!((document.public_key, document.nonce), (None, None));
    assert_eq!(verified.not_after_ms, LEAF_NOT_AFTER_MS);
    assert_eq!(document::parse(TEELS).unwrap().timestamp_ms, ISSUED_MS);

    // The chain is judged at the document's own time: dated after its leaf expired, the same
    // document is refused for the leaf, before its signature is checked.
    let late = with_payload(|entries| {
        *field(entries, "timestamp") = Value::Integer((LEAF_NOT_AFTER_MS + 1).into());
    });
    assert!(matches!(
        document::verify(&late),
        Err(DocumentError::Certificate(error)) if error.contains("not at")
    ));
}

#[test]
fn a_changed_payload_does_not_verify() {
    let changed = with_payload(|entries| {
        *field(entries, "user_data") = Value::Bytes(vec![0; 13]);
    });
    assert_eq!(document::verify(&changed), Err(DocumentError::Signature));
}

#[test]
fn another_root_is_refused_before_anything_is_trusted() {
    let changed = with_payload(|entries| {
        let Value::Array(bundle) = field(entries, "cabundle") else {
            unreachable!()
        };
        bundle.remove(0);
    });
    assert_eq!(
        document::verify(&changed),
        Err(DocumentError::Root(Root::Aws))
    );
}

#[test]
fn malformed_documents_are_refused() {
    let mut trailing = TEELS.to_vec();
    trailing.push(0);
    let mut es512 = TEELS.to_vec();
    // The protected header {1: -35} is at offset 2; -36 is ES512.
    assert_eq!(&es512[2..6], [0xa1, 0x01, 0x38, 0x22]);
    es512[5] = 0x23;
    let duplicate = with_payload(|entries| {
        entries.push((Value::Text("nonce".into()), Value::Null));
    });
    let short_pcr = with_payload(|entries| {
        let Value::Map(pcrs) = field(entries, "pcrs") else {
            unreachable!()
        };
        pcrs[0].1 = Value::Bytes(vec![0; 32]);
    });
    let sha256 = with_payload(|entries| {
        *field(entries, "digest") = Value::Text("SHA256".into());
    });
    // `public_key`, which zkvm-tee does not read, is null or 1 to 1024 bytes, as the registry's
    // parser requires.
    let [text_key, long_key] = [Value::Text("key".into()), Value::Bytes(vec![0; 1025])]
        .map(|key| with_payload(|entries| *field(entries, "public_key") = key));
    for document in [
        trailing,
        es512,
        duplicate,
        short_pcr,
        sha256,
        text_key,
        long_key,
        vec![0xa0],
    ] {
        assert!(matches!(
            document::verify(&document),
            Err(DocumentError::Format(_))
        ));
    }
}

#[test]
fn only_the_envelope_the_nsm_writes_is_accepted() {
    let verified = document::verify(TEELS).unwrap();
    assert_eq!(&TEELS[..7], [0x84, 0x44, 0xa1, 0x01, 0x38, 0x22, 0xa0]);
    // AWS's specification allows the tag 18.
    let tagged = [&[0xd2], TEELS].concat();
    assert_eq!(document::verify(&tagged), Ok(verified));

    // The unprotected header is not signed, so the signature would still verify with something
    // in it; and the protected header in a string with a one-byte length, or the tag in two
    // bytes, are the same CBOR. None is what the NSM writes.
    let Value::Array(mut cose) = decode(TEELS) else {
        unreachable!()
    };
    cose[1] = Value::Map(vec![(Value::Integer(1.into()), Value::Integer(1.into()))]);
    let annotated = encode(&Value::Array(cose));
    let long_header = [&[0x84, 0x58, 0x04], &TEELS[2..]].concat();
    let long_tag = [&[0xd8, 0x12], TEELS].concat();
    // So are the payload and the signature with their lengths in more bytes than needed, or of an
    // indefinite length, and the signature would still verify over the payload.
    let (head, signature) = TEELS.split_at(TEELS.len() - 98);
    let (envelope, payload) = head.split_at(7);
    assert_eq!((payload[0], &signature[..2]), (0x59, &[0x58, 0x60][..]));
    let same_cbor = [
        [envelope, &[0x5a, 0, 0], &payload[1..], signature].concat(),
        [head, &[0x59, 0], &signature[1..]].concat(),
        [envelope, &[0x5f], payload, &[0xff], signature].concat(),
        [head, &[0x5f], signature, &[0xff]].concat(),
    ];
    for document in &same_cbor {
        assert_eq!(decode(document), decode(TEELS));
    }
    for document in [annotated, long_header, long_tag].iter().chain(&same_cbor) {
        assert!(matches!(
            document::verify(document),
            Err(DocumentError::Format(error)) if error.contains("envelope")
        ));
    }
}
