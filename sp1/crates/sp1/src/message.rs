//! The SP1 payloads of the protocol's `Attest` request and `Attested` answer.
use crate::{ProgramVKey, Statement};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use zkvm_tee_protocol::{Attest, ChildRef, PeerClaim, Program, Zkvm, bounded};
use zkvm_tee_types::{Digest, Evidence, TeeReceipt};

/// Hard caps on a node's input buffers while decoding, as `zkvm_tee_protocol::caps` are on the
/// collections every zkVM's request has.
pub mod caps {
    pub use zkvm_tee_protocol::caps::{CHILDREN, NODES, PEERS, PROGRAMS};
    pub const STDIN_BUFFERS: usize = 1024;
}

/// SP1, for `zkvm_tee_protocol`'s messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sp1;

impl Zkvm for Sp1 {
    type Attest = AttestRequest;
    type Attested = Attested;
}

/// A request to an SP1 enclave.
pub type Request = zkvm_tee_protocol::Request<Sp1>;
/// An answer from an SP1 enclave.
pub type Response = zkvm_tee_protocol::Response<Sp1>;

/// A DAG of executions in topological order: a child is an earlier node or a peer's claim, so
/// no cycle can be expressed. The last node is the root, whose claim is signed. Every program,
/// peer and node must be used. Programs and peers are listed once; a node may name the same
/// child more than once.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttestRequest {
    /// SP1 program ELFs (`riscv64im-succinct-zkvm-elf`).
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::PROGRAMS }>")]
    pub programs: Vec<Program>,
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::PEERS }>")]
    pub peers: Vec<PeerClaim>,
    /// What each of `peers` claims, in the same order: the enclave uses a peer's statement only
    /// if it gives that peer's admitted claim digest.
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::PEERS }>")]
    pub peer_statements: Vec<Statement>,
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::NODES }>")]
    pub nodes: Vec<Node>,
    /// Also attest the root's claim with a claim document ([`Attested::claim_document`]), for
    /// a parent in another enclave or a client that checks it without a chain. It costs a
    /// platform call and a few KB of response.
    pub claim_document: bool,
}

impl Attest for AttestRequest {
    fn peers(&self) -> &[PeerClaim] {
        &self.peers
    }

    fn claim_document(&self) -> bool {
        self.claim_document
    }
}

/// One execution. Its `verify_sp1_proof` calls may be backed only by the claims of its
/// children.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub program: u32,
    /// The program's input, one buffer per `sp1_zkvm::io::read` (`SP1Stdin::buffer`).
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::STDIN_BUFFERS }>")]
    pub stdin: Vec<ByteBuf>,
    /// The claims the program verifies with `verify_sp1_proof`, in the order it verifies them.
    /// A child it verifies twice is named twice.
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::CHILDREN }>")]
    pub children: Vec<ChildRef>,
    /// Lowers this node's instruction limit below the enclave's, including unconstrained mode.
    /// The remaining request budget caps this allowance too.
    pub max_cycles: Option<u64>,
    /// The data limit (`RLIMIT_DATA`) of the worker that executes this node, in bytes. Without
    /// one, the execution may use the RAM the enclave has free. A host sets one to run a
    /// program it does not vouch for within the memory it gives it. The executor's own memory,
    /// not the Guest's: it holds 24 bytes per Guest word, in 6 MiB pages, one for each 2 MiB
    /// region the Guest touches.
    pub max_data_bytes: Option<u64>,
}

/// The signed root claim and unsigned diagnostics.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attested {
    /// Over the root's claim, `Statement::claim_digest` of its program key and public values.
    pub receipt: TeeReceipt,
    pub program_vkey: ProgramVKey,
    #[serde(with = "serde_bytes")]
    pub public_values: Vec<u8>,
    /// The root's claim document, if the request asked for one. It binds the claim and the
    /// receipt's peer time.
    pub claim_document: Option<Evidence>,
    /// One per request node, in request order. Not signed.
    pub nodes: Vec<NodeReport>,
}

impl Attested {
    /// The root's claim as a parent in another enclave takes it, with its statement, if the
    /// request asked for a claim document.
    #[must_use]
    pub fn peer_claim(&self) -> Option<(PeerClaim, Statement)> {
        Some((
            PeerClaim {
                document: self.claim_document.clone()?,
                claim_digest: self.receipt.claim_digest,
                peers: self.receipt.peers,
            },
            Statement {
                program_vkey: self.program_vkey,
                public_values_digest: crate::public_values_digest(&self.public_values),
            },
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeReport {
    pub claim_digest: Digest,
    pub program_vkey: ProgramVKey,
    pub public_values_len: u64,
    /// Constrained instructions executed (SP1's global clock), excluding unconstrained mode.
    pub cycles: u64,
    /// The children the program verified, which the deferred-proofs digest chains.
    pub verified: u32,
    /// Whether the enclave derived the verifying key for this request or had it cached.
    pub vkey_cached: bool,
    pub elapsed_us: u64,
    #[serde(with = "serde_bytes")]
    pub stdout: Vec<u8>,
    #[serde(with = "serde_bytes")]
    pub stderr: Vec<u8>,
}
