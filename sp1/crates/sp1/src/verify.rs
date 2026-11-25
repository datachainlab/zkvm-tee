//! Offchain checks of an SP1 receipt and of a root's claim document. The claim is recomputed
//! from the verifying key and the public values, never taken from what is checked.
use crate::{ProgramVKey, claim_digest, public_values_digest};
use zkvm_tee_attest::{
    AdmittedClaim, ClaimCheckError, Policy, ReceiptCheckError, Signer, Verifiers,
};
use zkvm_tee_types::{Evidence, PeerTimes, TeeReceipt};

/// Check that `receipt` is `signer`'s signature over the claim that the program of
/// `program_vkey` committed `public_values`, that the signer is within its lifetime at `now_ms`,
/// and that the current `policy` still allows its measurement and finds the peer evidence fresh
/// (`zkvm_tee_attest::verify_receipt`).
/// # Errors
/// See [`ReceiptCheckError`].
pub fn verify_receipt(
    receipt: &TeeReceipt,
    program_vkey: ProgramVKey,
    public_values: &[u8],
    signer: &Signer,
    policy: &Policy,
    now_ms: u64,
) -> Result<(), ReceiptCheckError> {
    let expected = claim_digest(program_vkey, public_values_digest(public_values));
    zkvm_tee_attest::verify_receipt(receipt, expected, signer, policy, now_ms)
}

/// Check a root's claim document offchain, without a chain or a key: it attests that the
/// program of `program_vkey` committed `public_values`, relying on peer evidence at `peers` (the
/// response gives them), it is admitted under `policy` at `now_ms`, and that peer evidence is
/// fresh too (`zkvm_tee_attest::verify_claim_document`).
/// # Errors
/// See [`ClaimCheckError`].
pub fn verify_claim_document(
    document: &Evidence,
    program_vkey: ProgramVKey,
    public_values: &[u8],
    peers: PeerTimes,
    verifiers: &Verifiers,
    policy: &Policy,
    now_ms: u64,
) -> Result<AdmittedClaim, ClaimCheckError> {
    let claim = claim_digest(program_vkey, public_values_digest(public_values));
    zkvm_tee_attest::verify_claim_document(document, claim, peers, verifiers, policy, now_ms)
}
