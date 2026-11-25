//! zkvm-tee's own Nitro documents of protocol 2, taken from `zkvm-tee-risc0-nitro-enclave` (EIF
//! measurement `904d5865…`) on EC2 (us-east-1) with that protocol's `Evidence` request: one without
//! a challenge, one with 32 bytes of 0x42. Their report data is 64 bytes, the binding of the
//! enclave's public key and a challenge. They verify as Nitro documents, but
//! `zkvm_tee_nitro::evidence`, which takes 32 bytes of report data, refuses them.
use zkvm_tee_nitro::document::{self, DocumentError};

const HELLO: &[u8] = include_bytes!("data/nitro-hello.cbor");
const CHALLENGE: &[u8] = include_bytes!("data/nitro-challenge.cbor");

#[test]
fn documents_of_protocol_2_verify_but_are_not_zkvm_tee_evidence() {
    for (document, nonce) in [(HELLO, None), (CHALLENGE, Some(vec![0x42; 32]))] {
        let verified = document::verify(document).unwrap().document;
        assert_eq!(verified.user_data.map(|data| data.len()), Some(64));
        assert_eq!(
            verified.public_key.map(|key| key.len()),
            Some(33),
            "SEC1 compressed secp256k1"
        );
        assert_eq!(verified.nonce, nonce);
        assert!(matches!(
            zkvm_tee_nitro::evidence(document),
            Err(DocumentError::Format(error)) if error.contains("user_data")
        ));
    }
}
