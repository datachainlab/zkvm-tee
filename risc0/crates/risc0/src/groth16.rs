//! What identifies RISC Zero's Groth16 verifier for the release that the enclave executes.

/// The `SELECTOR` of RISC Zero's `RiscZeroGroth16Verifier` for the RISC Zero release that the
/// enclave executes: the first four bytes of the digest of its Groth16 verifier parameters
/// (control root, BN254 control ID and verifying key), with which the prover's Groth16 seals
/// begin. The RISC Zero workspace's tests compare it with the pinned crates.
pub const GROTH16_SELECTOR: [u8; 4] = [0x2f, 0x34, 0xb7, 0x62];
