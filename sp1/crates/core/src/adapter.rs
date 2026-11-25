//! What the engine asks of the pinned release's adapter.
use crate::{
    observation::{BackendError, Bounds, NodeInput, Observation},
    program::{Program, ProgramError},
};

/// What the engine needs of a release: the digest of each program's verifying key, executions
/// of the programs, and the step of the deferred-proofs digest that its recursion computes.
pub trait Adapter: Send + Sync {
    /// Parse `elf` and derive its verifying key's digest words (`vk.hash_u32()`). The loadable
    /// size must be checked against `max_image_bytes` before the memory image is built. The
    /// engine asks for one program at a time, and makes the [`Program`] from `elf` and these
    /// words.
    /// # Errors
    /// See [`ProgramError`].
    fn vk_words(&self, elf: &[u8], max_image_bytes: u64) -> Result<[u32; 8], ProgramError>;

    /// Execute `program` once within `bounds`, with no proof input: the executor neither reads
    /// nor verifies deferred proofs, so what the program verified is what it committed, for
    /// [`check`](crate::check) to compare.
    /// # Errors
    /// See [`BackendError`].
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError>;

    /// The deferred-proofs digest after one more child, from the digest before it, the child's
    /// verifying key's digest words and its public-values digest.
    fn deferred_step(
        &self,
        digest: [u32; 8],
        vk_words: [u32; 8],
        public_values_digest: [u8; 32],
    ) -> [u32; 8];
}
