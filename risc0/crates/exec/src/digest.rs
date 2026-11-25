//! zkvm-tee's digest type and RISC Zero's, which have the same 32 bytes.
use risc0_zkvm::sha;
use zkvm_tee_types::Digest;

/// The same 32 bytes as RISC Zero's digest type.
#[must_use]
pub fn to_risc0(digest: Digest) -> sha::Digest {
    sha::Digest::from(*digest.as_bytes())
}

/// The same 32 bytes as zkvm-tee's digest type.
#[must_use]
pub fn from_risc0(digest: sha::Digest) -> Digest {
    Digest::from(<[u8; 32]>::from(digest))
}
