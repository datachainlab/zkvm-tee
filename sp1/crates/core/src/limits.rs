/// Bounds on a request and on each execution. They protect liveness only: no value here
/// changes what may be signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_programs: usize,
    pub max_program_bytes: usize,
    /// Loadable bytes (`PT_LOAD` `p_memsz`) of a program. SP1's loader enters every word of
    /// them in the memory image, so this bounds loading time and memory.
    pub max_image_bytes: u64,
    /// Bytes of each peer's claim document.
    pub max_evidence_bytes: usize,
    pub max_peers: usize,
    pub max_nodes: usize,
    pub max_children: usize,
    /// Input buffers of one node (`sp1_zkvm::io::read` calls the program can serve).
    pub max_stdin_buffers: usize,
    /// Bytes of all input buffers of one node.
    pub max_stdin_bytes: usize,
    /// Instructions of one execution, counting those in unconstrained mode.
    pub max_instructions_per_node: u64,
    /// Constrained instructions of all executions of one request (SP1's global clock).
    /// The remaining budget also caps each node's full instruction allowance.
    pub max_cycles_total: u64,
    /// Bytes of Guest memory one execution may touch.
    pub max_memory_bytes: u64,
    /// Bytes of one execution's public values.
    pub max_public_values_bytes: usize,
    pub max_cached_programs: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_programs: 32,
            max_program_bytes: 32 << 20,
            max_image_bytes: 256 << 20,
            max_evidence_bytes: 64 << 10,
            max_peers: 256,
            max_nodes: 256,
            max_children: 256,
            max_stdin_buffers: 1024,
            max_stdin_bytes: 64 << 20,
            max_instructions_per_node: 1 << 28,
            max_cycles_total: 1 << 30,
            max_memory_bytes: 1 << 30,
            max_public_values_bytes: 1 << 20,
            max_cached_programs: 64,
        }
    }
}
