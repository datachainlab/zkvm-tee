//! Rust model of SP1's Solidity Groth16 verifier, `SP1Verifier.verifyProof` of SP1's
//! `SP1VerifierGroth16` for this circuit version: the zk factor that an onchain verifier of
//! zkvm-tee's SP1 claims calls.
//!
//! `proofBytes = selector4 || abi.encode(exitCode, vkRoot, nonce, uint256[8] proof)`, with
//! `selector = bytes4(VERIFIER_HASH)`, the first four bytes of the Groth16 key's SHA-256. The
//! public inputs are `programVKey`, `sha256(publicValues)` with its top three bits cleared, the
//! exit code (which must be 0), the root of the recursion keys (which must be `VK_ROOT`) and the
//! nonce. Unlike `sp1_verifier::Groth16Verifier::verify`, nothing else is tried for the public
//! values: the contract hashes them with SHA-256 only.
use sha2::{Digest as _, Sha256};
use sp1_verifier::{GROTH16_VK_BYTES, Groth16Verifier, VK_ROOT_BYTES, hash_public_inputs};
use zkvm_tee_sp1::ProgramVKey;
use zkvm_tee_sp1_testkit::model::InnerVerifier;

/// The four bytes that select this verifier.
pub fn selector() -> [u8; 4] {
    Sha256::digest(*GROTH16_VK_BYTES)[..4]
        .try_into()
        .expect("4 bytes")
}

/// Accept `proof_bytes` for the claim that the program of `program_vkey` committed
/// `public_values` and exited with 0, as the contract does.
pub fn verify(
    program_vkey: &ProgramVKey,
    public_values: &[u8],
    proof_bytes: &[u8],
) -> Result<(), String> {
    let (selector, encoded) = proof_bytes
        .split_at_checked(4)
        .ok_or("shorter than the selector")?;
    if selector != self::selector() {
        return Err("wrong verifier selector".into());
    }
    // `abi.decode` of eleven words, which ignores what follows them.
    let words = encoded
        .get(..11 * 32)
        .ok_or("shorter than abi.encode(uint256, uint256, uint256, uint256[8])")?;
    let word = |index: usize| -> [u8; 32] {
        words[index * 32..(index + 1) * 32]
            .try_into()
            .expect("32 bytes")
    };
    let (exit_code, vk_root, nonce) = (word(0), word(1), word(2));
    if exit_code != [0; 32] {
        return Err("exit code is not 0".into());
    }
    if vk_root != *VK_ROOT_BYTES {
        return Err("not the recursion keys' root of this version".into());
    }
    let inputs = [
        program_vkey.0,
        hash_public_inputs(public_values),
        exit_code,
        vk_root,
        nonce,
    ];
    Groth16Verifier::verify_gnark_proof(&words[3 * 32..], &inputs, &GROTH16_VK_BYTES)
        .map_err(|error| error.to_string())
}

/// The model as the zkvm-tee verifier's SP1 factor, `Sp1ZkvmTeeVerifier.INNER`.
pub struct Groth16;

impl InnerVerifier for Groth16 {
    fn verify_proof(
        &self,
        program_vkey: ProgramVKey,
        public_values: &[u8],
        proof: &[u8],
    ) -> Result<(), String> {
        verify(&program_vkey, public_values, proof)
    }
}
