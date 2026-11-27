//! A local chain for the zkvm-tee contracts: Anvil, the Foundry artifacts of `contracts/out`, and
//! Nitro documents to submit. The tests never build the contracts; run `make contracts` first.
#![allow(clippy::missing_panics_doc)] // The helpers fail on a broken setup, as tests should.

use alloy::{node_bindings::AnvilInstance, rpc::client::RpcClient, transports::RpcError};
use ciborium::Value as Cbor;
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
use tokio::runtime::Runtime;

pub type Address = [u8; 20];

/// zkvm-tee's own Nitro document of protocol 2, taken on EC2 with that protocol's `Evidence`
/// request, without a challenge: its report data is 64 bytes, the binding of the enclave's public
/// key and a challenge. Both sides read it, and refuse it as a key document. See
/// `crates/nitro/tests/evidence.rs`.
pub const HELLO: &[u8] = include_bytes!("../../../crates/nitro/tests/data/nitro-hello.cbor");
/// A probe enclave's document, which has no `user_data`. See `crates/nitro/tests/evidence.rs`.
pub const PROBE: &[u8] = include_bytes!("../../../crates/nitro/tests/data/pcr-probe-delayed.cbor");
/// The generation document of an enclave, which names its key by its address. See
/// `crates/nitro/tests/enclave_documents.rs`.
pub const GENERATION: &[u8] =
    include_bytes!("../../../crates/nitro/tests/data/nitro-generation.cbor");
/// The generation document of a key that its enclave sealed with KMS, a sealed key's document.
/// See `crates/nitro/tests/enclave_documents.rs`.
pub const SEALED_GENERATION: &[u8] =
    include_bytes!("../../../crates/nitro/tests/data/nitro-sealed-generation.cbor");

#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::from("0x"), |mut out, byte| {
        write!(out, "{byte:02x}").unwrap();
        out
    })
}

/// The bytes of a `0x` hex string.
#[must_use]
pub fn bytes(value: &Value) -> Vec<u8> {
    let text = value.as_str().unwrap().strip_prefix("0x").unwrap();
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[must_use]
pub fn quantity(value: &Value) -> u64 {
    u64::from_str_radix(value.as_str().unwrap().strip_prefix("0x").unwrap(), 16).unwrap()
}

/// An Anvil node for one test, stopped when dropped, and a JSON-RPC client of it.
pub struct Anvil {
    _node: AnvilInstance,
    client: RpcClient,
    runtime: Runtime,
}

#[allow(clippy::new_without_default)] // Construction starts a process.
impl Anvil {
    #[must_use]
    pub fn new() -> Self {
        let node = alloy::node_bindings::Anvil::new()
            .args([
                "--chain-id",
                "31337",
                "--timestamp",
                "1000",
                "--hardfork",
                "prague",
            ])
            .spawn();
        let client = RpcClient::new_http(node.endpoint_url());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        Self {
            _node: node,
            client,
            runtime,
        }
    }

    /// A JSON-RPC result, or the JSON-RPC error object.
    /// # Errors
    /// The node returned an error.
    pub fn request(&self, method: &str, params: Value) -> Result<Value, Value> {
        self.runtime
            .block_on(self.client.request(method.to_owned(), params))
            .map_err(|error| match error {
                RpcError::ErrorResp(payload) => serde_json::to_value(payload).unwrap(),
                error => json!({"message": error.to_string()}),
            })
    }

    #[allow(clippy::must_use_candidate)] // Mutating calls may have no meaningful result.
    pub fn rpc(&self, method: &str, params: Value) -> Value {
        self.request(method, params)
            .unwrap_or_else(|error| panic!("{method}: {error}"))
    }

    #[must_use]
    pub fn accounts(&self) -> Vec<Address> {
        self.rpc("eth_accounts", json!([]))
            .as_array()
            .unwrap()
            .iter()
            .map(|account| bytes(account).try_into().unwrap())
            .collect()
    }

    /// `eth_call` from `from` on the latest block: the return data, or the revert data.
    /// # Errors
    /// The call reverted; the error holds its revert data.
    /// # Panics
    /// The call failed otherwise, as when the node cannot be reached: a revert without data
    /// would read as a verifier's refusal.
    pub fn call(&self, from: Address, to: Address, input: &[u8]) -> Result<Vec<u8>, Vec<u8>> {
        let call = json!({"from": hex(&from), "to": hex(&to), "data": hex(input)});
        self.request("eth_call", json!([call, "latest"]))
            .map(|output| bytes(&output))
            .map_err(|error| {
                let reverted = error["code"] == 3
                    || error["message"]
                        .as_str()
                        .is_some_and(|message| message.contains("revert"));
                assert!(reverted, "eth_call failed without reverting: {error}");
                match &error["data"] {
                    Value::Null => Vec::new(),
                    data => bytes(data),
                }
            })
    }

    /// Mine a transaction in a block at `seconds`, and return its receipt. Panics if it reverts.
    #[allow(clippy::must_use_candidate)] // Most callers need only the transaction's effect.
    pub fn send_at(&self, seconds: u64, from: Address, to: Option<Address>, data: &[u8]) -> Value {
        self.rpc("evm_setNextBlockTimestamp", json!([seconds]));
        let mut transaction = json!({"from": hex(&from), "data": hex(data), "gas": "0x1c9c380"});
        if let Some(to) = to {
            transaction["to"] = json!(hex(&to));
        }
        let hash = self.rpc("eth_sendTransaction", json!([transaction]));
        let start = Instant::now();
        loop {
            let receipt = self.rpc("eth_getTransactionReceipt", json!([hash]));
            if !receipt.is_null() {
                assert_eq!(quantity(&receipt["status"]), 1, "transaction reverted");
                return receipt;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "receipt timeout");
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Mine an empty block at `seconds`, which later calls see as the current time.
    pub fn mine_at(&self, seconds: u64) {
        self.rpc("evm_mine", json!([seconds]));
    }

    /// Deploy `artifact` with ABI-encoded constructor arguments.
    #[must_use]
    pub fn deploy(
        &self,
        seconds: u64,
        from: Address,
        artifact: &Value,
        constructor: &[u8],
    ) -> Address {
        let creation = [bytes(&artifact["bytecode"]["object"]), constructor.to_vec()].concat();
        let receipt = self.send_at(seconds, from, None, &creation);
        bytes(&receipt["contractAddress"]).try_into().unwrap()
    }
}

/// The Foundry artifact of contract `name` in `file`, checked against the current sources.
#[must_use]
pub fn artifact(file: &str, name: &str) -> Value {
    let contracts = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let path = contracts
        .join("out")
        .join(file)
        .join(format!("{name}.json"));
    let raw = std::fs::read(&path)
        .unwrap_or_else(|_| panic!("{} is missing; run `make contracts`", path.display()));
    let artifact: Value = serde_json::from_slice(&raw).unwrap();
    for (source, metadata) in artifact["metadata"]["sources"].as_object().unwrap() {
        let digest = zkvm_tee_types::keccak256(&[&std::fs::read(contracts.join(source)).unwrap()]);
        assert_eq!(
            json!(hex(&digest)),
            metadata["keccak256"],
            "{source} changed since `make contracts`"
        );
    }
    artifact
}

/// `document` with the items of its `COSE_Sign1` array changed by `edit`, in the envelope that the
/// NSM writes unless `edit` changes the headers.
#[must_use]
pub fn with_cose(document: &[u8], edit: impl FnOnce(&mut Vec<Cbor>)) -> Vec<u8> {
    let Ok(Cbor::Array(mut cose)) = ciborium::from_reader(document) else {
        panic!("not a COSE_Sign1 array")
    };
    edit(&mut cose);
    encode(&Cbor::Array(cose))
}

/// `document` with something in its unprotected header, `{1: 1}`, which is not signed: an
/// envelope that the NSM never writes.
#[must_use]
pub fn annotated(document: &[u8]) -> Vec<u8> {
    with_cose(document, |cose| {
        cose[1] = Cbor::Map(vec![(Cbor::Integer(1.into()), Cbor::Integer(1.into()))]);
    })
}

/// `document`, untagged, as the same CBOR in four envelopes that the NSM never writes: the
/// payload's length in four bytes instead of two, the signature's in two instead of one, and each
/// of them of an indefinite length, in one chunk.
#[must_use]
pub fn re_encoded(document: &[u8]) -> [Vec<u8>; 4] {
    let (head, signature) = document.split_at(document.len() - 98);
    let (envelope, payload) = head.split_at(7);
    assert_eq!((payload[0], &signature[..2]), (0x59, &[0x58, 0x60][..]));
    [
        [envelope, &[0x5a, 0, 0], &payload[1..], signature].concat(),
        [head, &[0x59, 0], &signature[1..]].concat(),
        [envelope, &[0x5f], payload, &[0xff], signature].concat(),
        [head, &[0x5f], signature, &[0xff]].concat(),
    ]
}

fn encode(value: &Cbor) -> Vec<u8> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out).unwrap();
    out
}
