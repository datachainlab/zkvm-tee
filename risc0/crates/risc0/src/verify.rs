//! Offchain checks of a RISC Zero receipt and of a root's claim document. The claim is
//! recomputed from the image ID and the journal, never taken from what is checked.
use crate::{journal_digest, ok_claim_digest};
use zkvm_tee_attest::{
    AdmittedClaim, ClaimCheckError, Policy, ReceiptCheckError, Signer, Verifiers,
};
use zkvm_tee_types::{Digest, Evidence, PeerTimes, TeeReceipt};

/// Check that `receipt` is `signer`'s signature over `ReceiptClaim::ok(image_id, journal)`, that
/// the signer is within its lifetime at `now_ms`, and that the current `policy` still allows its
/// measurement and finds the peer evidence fresh (`zkvm_tee_attest::verify_receipt`). A cached
/// signer does not bypass a later change to the measurement allow-list.
/// # Errors
/// See [`ReceiptCheckError`].
pub fn verify_receipt(
    receipt: &TeeReceipt,
    image_id: Digest,
    journal: &[u8],
    signer: &Signer,
    policy: &Policy,
    now_ms: u64,
) -> Result<(), ReceiptCheckError> {
    let expected = ok_claim_digest(image_id, journal_digest(journal));
    zkvm_tee_attest::verify_receipt(receipt, expected, signer, policy, now_ms)
}

/// Check a root's claim document offchain, without a chain or a key: it attests
/// `ReceiptClaim::ok(image_id, journal)` relying on peer evidence at `peers` (the response
/// gives them), it is admitted under `policy` at `now_ms`, and that peer evidence is fresh too
/// (`zkvm_tee_attest::verify_claim_document`).
/// # Errors
/// See [`ClaimCheckError`].
pub fn verify_claim_document(
    document: &Evidence,
    image_id: Digest,
    journal: &[u8],
    peers: PeerTimes,
    verifiers: &Verifiers,
    policy: &Policy,
    now_ms: u64,
) -> Result<AdmittedClaim, ClaimCheckError> {
    let claim_digest = ok_claim_digest(image_id, journal_digest(journal));
    zkvm_tee_attest::verify_claim_document(document, claim_digest, peers, verifiers, policy, now_ms)
}
