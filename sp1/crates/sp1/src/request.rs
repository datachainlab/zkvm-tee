//! Composition trees, and the request DAGs an SP1 enclave takes.
use crate::{AttestRequest, Node, Statement};
use serde_bytes::ByteBuf;
use sha2::{Digest as _, Sha256};
use std::{collections::HashMap, sync::Arc};
use zkvm_tee_protocol::{ChildRef, PeerClaim, Program};
use zkvm_tee_types::Evidence;

/// One execution in a composition tree. Its `verify_sp1_proof` calls may be backed only by its
/// children, which it verifies in their order here.
#[derive(Clone, Debug, Default)]
pub struct Execution {
    /// For reports; not sent to the enclave.
    pub label: String,
    /// The program's ELF.
    pub program: Arc<[u8]>,
    /// One buffer per `sp1_zkvm::io::read`.
    pub stdin: Vec<Vec<u8>>,
    pub children: Vec<Tree>,
    /// This node's instruction limit, including unconstrained mode ([`Node::max_cycles`]).
    pub max_cycles: Option<u64>,
    /// The worker's data limit ([`Node::max_data_bytes`]).
    pub max_data_bytes: Option<u64>,
}

/// A child of an execution.
#[derive(Clone, Debug)]
pub enum Tree {
    /// Executed in the same enclave.
    Execute(Execution),
    /// A claim another enclave attested with a claim document
    /// ([`Attested::peer_claim`](crate::Attested::peer_claim)), and what it states.
    Peer {
        label: String,
        claim: PeerClaim,
        statement: Statement,
    },
}

impl Execution {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        program: impl Into<Arc<[u8]>>,
        stdin: Vec<Vec<u8>>,
    ) -> Self {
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
/// sent once however often they are used. A node keeps its children's order and repetitions,
/// which its `verify_sp1_proof` calls follow.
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
    pub fn program(&mut self, elf: &[u8]) -> u32 {
        let digest: [u8; 32] = Sha256::digest(elf).into();
        let programs = &mut self.out.request.programs;
        *self.programs.entry(digest).or_insert_with(|| {
            programs.push(Program(elf.to_vec()));
            index(programs.len() - 1)
        })
    }

    /// # Panics
    /// With 2^32 peers' claims.
    pub fn peer(&mut self, label: &str, claim: &PeerClaim, statement: Statement) -> ChildRef {
        let request = &mut self.out.request;
        let labels = &mut self.out.peer_labels;
        ChildRef::Peer(
            *self.peers.entry(claim.document.clone()).or_insert_with(|| {
                request.peers.push(claim.clone());
                request.peer_statements.push(statement);
                labels.push(label.into());
                index(request.peers.len() - 1)
            }),
        )
    }

    /// Add a node whose children are already added.
    /// # Panics
    /// With 2^32 nodes.
    pub fn node(&mut self, label: &str, node: Node) -> ChildRef {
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
                Tree::Peer {
                    label,
                    claim,
                    statement,
                } => self.peer(label, claim, *statement),
            })
            .collect();
        let program = self.program(&execution.program);
        self.node(
            &execution.label,
            Node {
                program,
                stdin: execution.stdin.iter().cloned().map(ByteBuf::from).collect(),
                children,
                max_cycles: execution.max_cycles,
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
    use crate::{ProgramVKey, public_values_digest};
    use zkvm_tee_types::{Digest, PeerTimes, PlatformKind};

    #[test]
    fn flattens_children_first_and_keeps_their_order_and_repetitions() {
        let claim = PeerClaim {
            document: Evidence {
                kind: PlatformKind::Nitro,
                document: vec![3],
            },
            claim_digest: Digest::from([1; 32]),
            peers: PeerTimes::NONE,
        };
        let statement = Statement {
            program_vkey: ProgramVKey([2; 32]),
            public_values_digest: public_values_digest(b"peer"),
        };
        let peer = || Tree::Peer {
            label: "peer".into(),
            claim: claim.clone(),
            statement,
        };
        let leaf = Execution::new("leaf", vec![9_u8], vec![vec![1]]);
        let root = Execution::new("root", vec![8_u8], Vec::new())
            .child(peer())
            .child(Tree::Execute(leaf.clone()))
            .child(peer());
        let flat = root.flatten();
        assert_eq!(flat.node_labels, ["leaf", "root"]);
        assert_eq!(flat.request.programs.len(), 2);
        assert_eq!(flat.request.peers, [claim]);
        assert_eq!(flat.request.peer_statements, [statement]);
        assert_eq!(
            flat.request.nodes[1].children,
            [ChildRef::Peer(0), ChildRef::Node(0), ChildRef::Peer(0)]
        );
        assert_eq!(flat.request.nodes[0].stdin, [ByteBuf::from(vec![1])]);
    }
}
