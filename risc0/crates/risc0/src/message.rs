//! The RISC Zero payloads of the protocol's `Attest` request and `Attested` answer.
use serde::{Deserialize, Serialize};
use zkvm_tee_protocol::{Attest, ChildRef, PeerClaim, Program, Zkvm, bounded};
use zkvm_tee_types::{Digest, Evidence, TeeReceipt};

/// Hard caps on a node's arguments and variables while decoding, as `zkvm_tee_protocol::caps` are
/// on the collections every zkVM's request has.
pub mod caps {
    pub use zkvm_tee_protocol::caps::{CHILDREN, NODES, PEERS, PROGRAMS};
    pub const ARGS: usize = 256;
    pub const ENV: usize = 256;
}

/// RISC Zero, for `zkvm_tee_protocol`'s messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Risc0;

impl Zkvm for Risc0 {
    type Attest = AttestRequest;
    type Attested = Attested;
}

/// A request to a RISC Zero enclave.
pub type Request = zkvm_tee_protocol::Request<Risc0>;
/// An answer from a RISC Zero enclave.
pub type Response = zkvm_tee_protocol::Response<Risc0>;

/// A DAG of executions in topological order: a child is an earlier node or a peer's claim, so
/// no cycle can be expressed. The last node is the root, whose claim is signed. Every program,
/// peer and node is used; programs and peers are distinct, and so are each node's children.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttestRequest {
    /// `ProgramBinary` blobs (`R0BF`), or user ELFs that the enclave wraps in its v1compat
    /// kernel.
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::PROGRAMS }>")]
    pub programs: Vec<Program>,
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::PEERS }>")]
    pub peers: Vec<PeerClaim>,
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

/// One execution. Its assumptions may be resolved only by the claims of its children.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub program: u32,
    #[serde(with = "serde_bytes")]
    pub stdin: Vec<u8>,
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::ARGS }>")]
    pub args: Vec<String>,
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::ENV }>")]
    pub env: Vec<(String, String)>,
    #[serde(deserialize_with = "bounded::deserialize::<_, _, { caps::CHILDREN }>")]
    pub children: Vec<ChildRef>,
    /// Lowers this node's user-cycle limit below the enclave's.
    pub max_user_cycles: Option<u64>,
    /// The data limit (`RLIMIT_DATA`) of the worker that executes this node, in bytes. Without
    /// one, the execution may use the RAM the enclave has free. A host sets one to run a
    /// program it does not vouch for within the memory it gives it.
    pub max_data_bytes: Option<u64>,
}

/// The signed root claim and unsigned diagnostics.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attested {
    /// Over `ReceiptClaim::ok(image_id, journal)`.
    pub receipt: TeeReceipt,
    pub image_id: Digest,
    #[serde(with = "serde_bytes")]
    pub journal: Vec<u8>,
    /// The root's claim document, if the request asked for one. It binds the claim and the
    /// receipt's peer time.
    pub claim_document: Option<Evidence>,
    /// One per request node, in request order. Not signed.
    pub nodes: Vec<NodeReport>,
}

impl Attested {
    /// The root's claim as a parent in another enclave takes it, if the request asked for a
    /// claim document.
    #[must_use]
    pub fn peer_claim(&self) -> Option<PeerClaim> {
        Some(PeerClaim {
            document: self.claim_document.clone()?,
            claim_digest: self.receipt.claim_digest,
            peers: self.receipt.peers,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeReport {
    pub claim_digest: Digest,
    pub image_id: Digest,
    pub journal_len: u64,
    pub user_cycles: u64,
    pub total_cycles: u64,
    pub segments: u64,
    /// Assumptions the executor recorded, including the keccak root it closes itself.
    pub assumptions_recorded: u32,
    /// Assumptions closed by the claims of this node's children.
    pub assumptions_closed: u32,
    pub elapsed_us: u64,
    #[serde(with = "serde_bytes")]
    pub stdout: Vec<u8>,
    #[serde(with = "serde_bytes")]
    pub stderr: Vec<u8>,
}
