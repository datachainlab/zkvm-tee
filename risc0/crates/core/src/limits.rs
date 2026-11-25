/// Bounds on a request and on each execution. They protect liveness only: no value here
/// changes what may be signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_programs: usize,
    pub max_program_bytes: usize,
    /// Loadable bytes (`PT_LOAD` `p_memsz`) of a program's user and kernel ELF together. The
    /// image is built word by word, so this bounds loading time and memory.
    pub max_image_bytes: u64,
    /// Bytes of each peer's claim document.
    pub max_evidence_bytes: usize,
    pub max_peers: usize,
    pub max_nodes: usize,
    pub max_children: usize,
    pub max_stdin_bytes: usize,
    /// Arguments plus environment variables of one node.
    pub max_args: usize,
    /// Bytes of all arguments, variable names and values of one node.
    pub max_arg_bytes: usize,
    /// User cycles of one execution (the executor's session limit).
    pub max_user_cycles_per_node: u64,
    /// User cycles of all executions of one request.
    pub max_user_cycles_total: u64,
    /// Segments of one execution. Each segment has at most `2^segment_po2` cycles, paging
    /// included, so this bounds what the session limit does not: page-ins (at least 322 cycles
    /// per 1 KiB page) and with them the memory an execution touches.
    pub max_segments_per_node: u64,
    /// Segments of all executions of one request: total cycles, paging included.
    pub max_segments_total: u64,
    pub segment_po2: u32,
    /// Bytes of each of stdout and stderr per execution; more fails the execution.
    pub max_output_capture: usize,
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
            max_stdin_bytes: 64 << 20,
            max_args: 64,
            max_arg_bytes: 64 << 10,
            max_user_cycles_per_node: 1 << 26,
            max_user_cycles_total: 1 << 30,
            max_segments_per_node: 128,
            max_segments_total: 1024,
            segment_po2: 20,
            max_output_capture: 64 << 10,
            max_cached_programs: 64,
        }
    }
}
