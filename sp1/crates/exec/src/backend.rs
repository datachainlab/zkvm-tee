//! What executes programs for the adapter: the executor in the calling process, or a worker.
use zkvm_tee_sp1_core::{BackendError, Bounds, NodeInput, Observation, Program};

pub trait Backend: Send + Sync {
    /// Execute `program` once, with no proof input: the executor neither reads nor verifies
    /// deferred proofs, so what the program verified is what it committed, for the engine to
    /// check.
    /// # Errors
    /// See [`BackendError`].
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError>;
}
