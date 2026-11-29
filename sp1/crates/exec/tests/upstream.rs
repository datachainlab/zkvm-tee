//! zkvm-tee's SP1 values against the pinned release's crates: what identifies the release's
//! Groth16 verifier.
use sha2::{Digest as _, Sha256};
use zkvm_tee_sp1::{GROTH16_VERIFIER_HASH, GROTH16_VK_ROOT};

#[test]
fn groth16_verifier_hash_and_root_match_pinned_release() {
    // `SP1VerifierGroth16.VK_ROOT()`, which its proofs must carry.
    assert_eq!(GROTH16_VK_ROOT, *sp1_verifier::VK_ROOT_BYTES);
    // `SP1VerifierGroth16.VERIFIER_HASH()`: the SHA-256 of the Groth16 verifying key.
    let hash = Sha256::digest(*sp1_verifier::GROTH16_VK_BYTES);
    assert_eq!(GROTH16_VERIFIER_HASH, hash[..]);
}
