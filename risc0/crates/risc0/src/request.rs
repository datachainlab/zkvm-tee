//! Composition trees, and the request DAGs a RISC Zero enclave takes.
use crate::{AttestRequest, Node};
use sha2::{Digest as _, Sha256};
use std::{collections::HashMap, sync::Arc};
use zkvm_tee_protocol::{ChildRef, PeerClaim, Program};
use zkvm_tee_types::Evidence;

/// One execution in a composition tree. Its assumptions may be resolved only by its children.
#[derive(Clone, Debug, Default)]
pub struct Execution {
    /// For reports; not sent to the enclave.
    pub label: String,
    /// `ProgramBinary` (`R0BF`) or user ELF.
    pub program: Arc<[u8]>,
    pub stdin: Vec<u8>,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub children: Vec<Tree>,
    pub max_user_cycles: Option<u64>,
    /// The worker's data limit ([`Node::max_data_bytes`]).
    pub max_data_bytes: Option<u64>,
}

/// A child of an execution.
#[derive(Clone, Debug)]
pub enum Tree {
    /// Executed in the same enclave.
    Execute(Execution),
    /// A claim another enclave attested with a claim document
    /// ([`Attested::peer_claim`](crate::Attested::peer_claim)).
    Peer { label: String, claim: PeerClaim },
}

impl Execution {
    #[must_use]
    pub fn new(label: impl Into<String>, program: impl Into<Arc<[u8]>>, stdin: Vec<u8>) -> Self {
        Self {
            label: label.into(),
            program: program.into(),
            stdin,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn child(mut self, child: Tree) -> Self {
        self.children.push(child);
        self
    }

    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = Tree>) -> Self {
        self.children.extend(children);
        self
    }

    /// The request for this tree: children before parents, this execution last.
    #[must_use]
    pub fn flatten(&self) -> Flattened {
        let mut builder = RequestBuilder::default();
        builder.execution(self);
        builder.finish()
    }
}

/// A request and the labels of its nodes and peers' claims, by index.
#[derive(Clone, Debug, Default)]
pub struct Flattened {
    pub request: AttestRequest,
    pub node_labels: Vec<String>,
    pub peer_labels: Vec<String>,
}

/// Adds nodes children first; the last node added is the root. Programs and peers' claims are
/// sent once however often they are used.
#[derive(Debug, Default)]
pub struct RequestBuilder {
    out: Flattened,
    programs: HashMap<[u8; 32], u32>,
    peers: HashMap<Evidence, u32>,
}

fn index(len: usize) -> u32 {
    u32::try_from(len).expect("fewer than 2^32 entries")
}

impl RequestBuilder {
    /// # Panics
    /// With 2^32 programs.
    pub fn program(&mut self, blob: &[u8]) -> u32 {
        let digest: [u8; 32] = Sha256::digest(blob).into();
        let programs = &mut self.out.request.programs;
        *self.programs.entry(digest).or_insert_with(|| {
            programs.push(Program(blob.to_vec()));
            index(programs.len() - 1)
        })
    }

    /// # Panics
    /// With 2^32 peers' claims.
    pub fn peer(&mut self, label: &str, claim: &PeerClaim) -> ChildRef {
        let peers = &mut self.out.request.peers;
        let labels = &mut self.out.peer_labels;
        ChildRef::Peer(
            *self.peers.entry(claim.document.clone()).or_insert_with(|| {
                peers.push(claim.clone());
                labels.push(label.into());
                index(peers.len() - 1)
            }),
        )
    }

    /// Add a node whose children are already added. Repeated children are listed once.
    /// # Panics
    /// With 2^32 nodes.
    pub fn node(&mut self, label: &str, mut node: Node) -> ChildRef {
        let mut seen = std::collections::BTreeSet::new();
        node.children.retain(|child| seen.insert(*child));
        self.out.request.nodes.push(node);
        self.out.node_labels.push(label.into());
        ChildRef::Node(index(self.out.request.nodes.len() - 1))
    }

    /// Add an execution and, before it, its children.
    pub fn execution(&mut self, execution: &Execution) -> ChildRef {
        let children = execution
            .children
            .iter()
            .map(|child| match child {
                Tree::Execute(child) => self.execution(child),
                Tree::Peer { label, claim } => self.peer(label, claim),
            })
            .collect();
        let program = self.program(&execution.program);
        self.node(
            &execution.label,
            Node {
                program,
                stdin: execution.stdin.clone(),
                args: execution.args.clone(),
                env: execution.env.clone(),
                children,
                max_user_cycles: execution.max_user_cycles,
                max_data_bytes: execution.max_data_bytes,
            },
        )
    }

    #[must_use]
    pub fn finish(self) -> Flattened {
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zkvm_tee_types::{Digest, PeerTimes, PlatformKind};

    #[test]
    fn flattens_children_first_and_lists_shared_entries_once() {
        let claim = PeerClaim {
            document: Evidence {
                kind: PlatformKind::Nitro,
                document: vec![3],
            },
            claim_digest: Digest::from([1; 32]),
            peers: PeerTimes::NONE,
        };
        let peer = || Tree::Peer {
            label: "peer".into(),
            claim: claim.clone(),
        };
        let leaf = Execution::new("leaf", vec![9_u8], vec![1]);
        let root = Execution::new("root", vec![8_u8], Vec::new())
            .child(Tree::Execute(leaf.clone().child(peer())))
            .child(Tree::Execute(leaf))
            .child(peer())
            .child(peer());
        let flat = root.flatten();
        assert_eq!(flat.node_labels, ["leaf", "leaf", "root"]);
        assert_eq!(flat.request.programs.len(), 2);
        assert_eq!(flat.request.peers.len(), 1);
        assert_eq!(
            flat.request.nodes[2].children,
            [ChildRef::Node(0), ChildRef::Node(1), ChildRef::Peer(0)]
        );
        assert_eq!(flat.request.nodes[0].children, [ChildRef::Peer(0)]);
    }
}
