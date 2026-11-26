//! zkvm-tee's own Nitro documents of protocol 2, taken from `zkvm-tee-risc0-nitro-enclave` (EIF
//! measurement `904d5865…`) on EC2 (us-east-1) with that protocol's `Evidence` request: one without
//! a challenge, one with 32 bytes of 0x42. Their report data is 64 bytes, the binding of the
//! enclave's public key and a challenge, whose first byte is no kind of zkvm-tee's, so policy
//! refuses them. A document without `user_data` is not evidence.
#[cfg(feature = "std")]
use zkvm_tee_attest::{AdmissionError, key_document_signer};
use zkvm_tee_nitro::document::{self, DocumentError};

const HELLO: &[u8] = include_bytes!("data/nitro-hello.cbor");
const CHALLENGE: &[u8] = include_bytes!("data/nitro-challenge.cbor");
/// A probe enclave's document, which has no `user_data` (`leaf_certificates.rs`).
const PROBE: &[u8] = include_bytes!("data/pcr-probe-delayed.cbor");

#[test]
fn documents_of_protocol_2_name_no_key() {
    for (document, nonce) in [(HELLO, None), (CHALLENGE, Some(vec![0x42; 32]))] {
        let verified = document::verify(document).unwrap().document;
        assert_eq!(
            verified.public_key.map(|key| key.len()),
            Some(33),
            "SEC1 compressed secp256k1"
        );
        assert_eq!(verified.nonce, nonce);
        let report_data = zkvm_tee_nitro::evidence(document).unwrap().report_data;
        assert_eq!((report_data.0.len(), report_data.0[0]), (64, 0xbe));
        #[cfg(feature = "std")]
        assert_eq!(
            key_document_signer(&report_data),
            Err(AdmissionError::Binding)
        );
    }
}

#[test]
fn a_document_without_report_data_is_not_evidence() {
    assert_eq!(document::verify(PROBE).unwrap().document.user_data, None);
    assert!(matches!(
        zkvm_tee_nitro::evidence(PROBE),
        Err(DocumentError::Format(error)) if error.contains("user_data")
    ));
}
