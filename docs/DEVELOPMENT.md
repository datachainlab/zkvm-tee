# Development

This guide covers the prerequisites, local simulation, the checks, the builds and the
repository's structure. The [project overview](../README.md#guides) lists the other guides. Run
the commands from the repository root.

## Prerequisites

- The Rust toolchain of [`rust-toolchain.toml`](../rust-toolchain.toml).
- Linux: the coordinator builds natively only there, and a worker confines itself with Linux's
  resource limits and seccomp filters.
- Docker and the RISC Zero Rust toolchain of the Guests' builder image
  (`rzup install rust 1.91.1`), to build the test Guests. They compile in that pinned Docker
  image, but `risc0-build` chooses a compiler flag by the host toolchain's version.
- Git LFS and Python 3.11 or later, to lint and test the RISC Zero workspace. Its difftest builds
  RISC Zero's prover, whose recursion programs RISC Zero keeps in Git LFS, and Cargo checks out
  a Git dependency without them. `make risc0-prepare`, which `make lint` and `make risc0-test`
  run first, fetches them from the fork's LFS store and checks them against their pointers.
- Taplo, for `make lint`, and `protoc` with its standard includes, to lint SP1's workspace and
  to build its difftest.
- Foundry: `forge` and the Solidity submodules for the contract checks, and `anvil` for those
  and for the end-to-end runs.
- For RISC Zero's differential tests on a GPU, an NVIDIA GPU (8 GB of memory suffices), the CUDA
  toolkit, and `rzup install risc0-groth16 0.2.0` for the Groth16 step of `zk-compare`.
- For SP1's differential tests, Go 1.24 or later and libclang, to build SP1's Groth16 prover
  into the tool (its `groth16` feature), and an NVIDIA GPU for SP1's CUDA prover, unless the
  tool runs with `--cpu`.

[CI](../.github/workflows/ci.yml) names the versions it installs of Taplo, `protoc`, `rzup` and
its toolchain, and Foundry.

## Local simulation

Simulation documents are signed under a root whose private key is public; they provide no
TEE assurance. `init` without `--measurement` verifies the document under the selected root
and reports its identity, but does not admit the key under a measurement policy. `attest`
checks the returned statement against the receipt and recovers its signer; `--signer` pins
that check to an expected key. Production callers must authenticate the enclave against an
independently selected measurement and verify the resulting receipt under their policy.

```sh
make test-guests
make simulation
cargo build --locked --release --manifest-path cli/Cargo.toml
```

The CLI built this way has every command; [CLI build profiles](#cli-build-profiles)
lists the smaller builds. Every command that depends on the zkVM (`nitro attest`,
`nitro simulate-enclave`, `nitro serve`, `ethereum deploy` and `ethereum verify`) requires it,
`--zkvm risc0` or `--zkvm sp1`: none has a default, so that no operation goes to the other zkVM
by omission.

`make simulation` builds the `sim` feature of `zkvm-tee-risc0-nitro-enclave` into
`target/risc0-simulation/release/zkvm-tee-risc0-nitro-enclave`. Start it in one terminal:

```sh
./cli/target/release/zkvm-tee nitro simulate-enclave --zkvm risc0
```

In another terminal, initialize it and keep its generation document, the enclave's identity,
which it does not serve again:

```sh
./cli/target/release/zkvm-tee nitro init 127.0.0.1:5005 --document generation.cbor --simulation
```

For this local simulation, replace `DIGEST` below with the measurement printed by `init`:

```sh
./cli/target/release/zkvm-tee nitro identity generation.cbor --measurement DIGEST --simulation
printf '00000000000000000000000000000000hello' > input.bin
./cli/target/release/zkvm-tee nitro attest --zkvm risc0 127.0.0.1:5005 \
  target/risc0-test-guests/zkvm-tee-risc0-test-leaf.elf --stdin input.bin
```

The [leaf Guest](../risc0/test-guests/leaf/src/main.rs) reads a 32-byte secret followed by a nonempty
message and commits a 32-byte hash. The example uses a public test secret. `attest` prints
the image ID, journal, claim digest, and seal. Stop the simulator with Ctrl-C in its terminal.

`make simulation` also builds SP1's simulator into
`target/sp1-simulation/release/zkvm-tee-sp1-nitro-enclave`. Run it with
`nitro simulate-enclave --zkvm sp1`, and attest an SP1 program with `nitro attest --zkvm sp1`:
the [SP1 leaf Guest](../sp1/test-guests/leaf/src/main.rs)
(`target/sp1-test-guests/zkvm-tee-sp1-test-leaf.elf`) reads one buffer, a nonempty message, and
commits the message and its FNV-1a hash. `attest` then prints the program's verifying key, the
public values, the claim digest and the seal.

## Checks

Name Rust tests for the behavior they check, such as `generation_document_marks_kms_sealed_keys`.
Starting with the subject or operation makes related tests easier to find with a Cargo filter.

```sh
make test-guests   # the test Guests, each built in a pinned Docker image
make test          # the shared libraries and each zkVM: shared-test, risc0-test and sp1-test
make e2e           # the command line on simulated enclaves, with their verifiers on Anvil
make lint          # formatting and Clippy

git submodule update --init
make lint-contracts
make test-contracts
```

Build the Guests first: `make test` and `make e2e` include the tests that need them, from
`target/risc0-test-guests` and `target/sp1-test-guests` (`ZKVM_TEE_RISC0_TEST_GUESTS` and
`ZKVM_TEE_SP1_TEST_GUESTS` name other directories). While a Guest builds, `risc0-build` prints
`Cargo.lock not found`: it looks beside the Guest's manifest, and Cargo uses the workspace's
lockfile, with `--locked`. Leave the variables that an executor reads, such as `RISC0_*` and
`SP1_*`, unset: an enclave refuses to boot with any of them.

`make nitro-e2e` runs the end-to-end tests on a Nitro instance. Its enclaves create KMS keys
that the tests schedule for deletion unless `ZKVM_TEE_NITRO_KEEP_KMS_KEYS` is set.
Each run keeps its own directory under `cli/target/tmp/e2e/`. To select a new directory,
set `ZKVM_TEE_E2E_RUN_DIR` to its absolute path. Each Nitro test records the keys it leaves in
its own `kms-keys-left.txt`. A missing record leaves the key count unknown. After an interruption,
wait for the test's commands to end and reconcile its logs before removing the directory.
See [the Nitro tests](../cli/tests/e2e/nitro.rs) for the required permissions and inputs. On
Amazon Linux 2023 use Foundry's `alpine` build of `anvil` because the `linux` build needs glibc 2.35.

After a change to a contract that the CLI uses, `make bind` regenerates the CLI's bindings.
[`cli/src/bindings.rs`](../cli/src/bindings.rs), which selects the generated modules for each
feature, is kept by hand. The [gas table](../contracts/README.md#gas) holds the largest accepted
call of each operation, from the traces of `FOUNDRY_ISOLATE=true forge test -vvvv` in
`contracts/`. With that isolation, each call that a test makes at its top level runs as a
transaction of its own, which gives a registration as a transaction, and a verifier's call with
its ZK verifier not yet accessed, as a transaction finds it. `FOUNDRY_ISOLATE=false` gives a
registration's call alone.

## Enclave and simulation builds

```sh
make enclave      # each zkVM's coordinator and worker: ZKVM/enclave/target/release
make simulation   # each zkVM's simulation enclave: target/risc0-simulation, target/sp1-simulation
make eif          # each zkVM's Nitro image and its PCRs: nitro/README.md
```

A zkVM's coordinator and worker are built in separate Cargo invocations: a joint build would
unify the features of their shared dependencies, and give the coordinator the worker's executor.
Simulation is the coordinator's `sim` feature, chosen at build time, not a mode of the
production binary: it serves TCP with simulated attestation and executes in its own process,
unless `nitro simulate-enclave --worker` names a worker binary.

## CLI build profiles

The CLI has its own workspace and two features, both enabled by default: `ethereum`, the
contract operations of deployers, registrars and the policy roles, and `serve`, `nitro serve`
for an enclave's parent instance. Every build has the other Nitro operations and simulation,
which runs only when asked for: a document verifies under the simulation root only with
`--simulation`. A build with `ethereum` can also deploy a mock ZK verifier, only with
`--deploy-mock-zk-verifier`.

| Options of `cargo build --locked --release --manifest-path cli/Cargo.toml` | Commands |
| --- | --- |
| None | Everything: Nitro and Ethereum operations, and `nitro serve` |
| `--no-default-features --features ethereum` | Nitro and Ethereum operations, without `nitro serve` |
| `--no-default-features --features serve` | Nitro operations and `nitro serve`, without Alloy |
| `--no-default-features` | Nitro operations, without `nitro serve`, Alloy or Tokio |

Each build writes `cli/target/release/zkvm-tee`; separate `--target-dir` values keep variants side
by side.

## Differential tests

The differential tests compare what the enclave signs with real proofs of the same executions.
For RISC Zero, with the test Guests built:

```sh
make risc0-prepare
cargo run --manifest-path risc0/Cargo.toml --locked --release -p zkvm-tee-risc0-difftest --features cuda -- zk-bypass
cargo run --manifest-path risc0/Cargo.toml --locked --release -p zkvm-tee-risc0-difftest --features cuda -- zk-compare
cargo run --manifest-path risc0/Cargo.toml --locked --release -p zkvm-tee-risc0-difftest --features cuda -- zk-edge
```

| Command | Comparison |
| --- | --- |
| `zk-bypass` | Honest output and Keccak claims must agree. Direct journal writes omitted from the committed digest, unlisted assumptions, and a Keccak-root alias must be rejected by both mechanisms. |
| `zk-compare` | Nested execution and peer aggregation must agree with separately proven composition, including every node or peer claim. A TEE signature combined with a real Groth16 seal must pass the Rust model of the zkvm-tee verifier; factors from different claims must fail. |
| `zk-edge` | Boundary cases must produce the expected journals and matching verified claims, or fail at the expected node and stage with the expected cause. The [corpus](../risc0/crates/difftest/src/edge.rs) has 26 cases: RV32IM arithmetic, memory, segment boundaries, manual halt and output, Keccak batches, the assumption APIs, bigint2 and Poseidon2. |

The tool proves with the prover of the pinned fork, whose circuits and verifier are those of its
release ([the RISC Zero fork](HOW_IT_WORKS.md#the-risc-zero-fork)), with dev mode disabled.
Without `cuda` it proves on the CPU, which takes far longer, and the Groth16 step of
`zk-compare` needs Docker. The TEE side executes in process, and its Nitro documents are
simulated: the tests exercise execution and composition, not Nitro's isolation or AWS's
attestation. Keep `sppark` at 0.1.14 in `risc0/Cargo.lock`: 0.1.16 aborts CUDA Groth16 proving
with an illegal memory access.

`zk-compare` writes its Groth16 root's statement and seal to
`target/risc0-difftest/fixtures/nested.json`. The Foundry tests verify a copy
(`contracts/test/fixtures/risc0-groth16/`) with RISC Zero's `RiscZeroGroth16Verifier`, so that
the Rust model and the contract are checked on the same proof.

For SP1, with the test Guests built:

```sh
cargo run --manifest-path sp1/Cargo.toml --locked --release -p zkvm-tee-sp1-difftest --features groth16 -- vkeys
cargo run --manifest-path sp1/Cargo.toml --locked --release -p zkvm-tee-sp1-difftest --features groth16 -- zk-compare
cargo run --manifest-path sp1/Cargo.toml --locked --release -p zkvm-tee-sp1-difftest --features groth16 -- zk-bypass
```

| Command | Comparison |
| --- | --- |
| `vkeys` | The verifying key that the enclave derives for each of the `leaf`, `bypass` and `compose` test Guests must be the one of SP1's setup. |
| `zk-compare` | A leaf, a nested composition with a child named twice, and an aggregation of peers' claims must agree with their proofs, including every node or peer claim. A TEE signature combined with a real Groth16 proof must pass the Rust model of the zkvm-tee verifier; factors from different claims must fail. |
| `zk-bypass` | Honest executions must agree. A panic, public values written past the hasher or in unconstrained mode, a digest word committed with two values, a missing deferred-proofs commitment, and a composition whose children do not match the claims it verifies, in number, order or content, must be rejected by both mechanisms, at the case's root. SP1 must reject each for the cause the case expects, shown by its verifier's error or by its prover's log: the exit code or the public values; a failed assertion of the recursion program, for the deferred-proofs digest; or, for the word committed twice, a shard proof that fails SP1's constraint check, after which the prover does not answer before the deadline. A rejection for another cause, such as a failure of the prover's server, fails the test. |

The tool proves with SP1's CUDA prover, which the SDK of the pinned fork downloads, or with
`--cpu` on the CPU, which takes far longer; the circuits and the verifier are those that the
fork's release proves with ([the SP1 fork](HOW_IT_WORKS.md#the-sp1-fork)). Without
the `groth16` feature, `zk-compare` takes `--no-groth16` and proves its roots compressed only.
As for RISC Zero, the TEE side executes in process with simulated Nitro documents. The test
Guests make none of the precompile calls that the fork refuses: the fork's own tests cover those.

`zk-bypass` followed by case names, such as `zk-bypass missing other`, runs only those cases.
The tool's unit tests, of how `zk-bypass` judges SP1's refusals, need no GPU:

```sh
cargo test --manifest-path sp1/Cargo.toml --locked --release -p zkvm-tee-sp1-difftest --features groth16
```

`zk-compare` writes each Groth16 root's statement and proof to `fixtures/` in its output
directory (`--out`, by default `target/sp1-difftest`).
The Foundry tests verify copies (`contracts/test/fixtures/sp1-groth16/`) with SP1's
`SP1VerifierGroth16`.

## Repository layout

`crates/` holds the libraries every zkVM shares, and each zkVM has a directory of its own with
the same structure: `risc0/` for RISC Zero and `sp1/` for SP1.
Each `crates/NAME` directory contains the `zkvm-tee-NAME` package, and each `risc0/crates/NAME` the
`zkvm-tee-risc0-NAME` package (`risc0/crates/risc0` is `zkvm-tee-risc0`); SP1's are named alike.

| Path | Role |
| --- | --- |
| `crates/types`, `crates/protocol` | Claim digests, receipts, evidence, and host/enclave messages, for any zkVM; a zkVM's `Attest` messages and engine plug into the protocol's `Zkvm` and `Engine` traits |
| `crates/attest` | Attestation policy, and receipt and claim-document checks |
| `crates/enclave`, `crates/worker` | Enclave runtime and worker client, generic over the zkVM's engine; the worker's `runtime` feature enables confinement |
| `crates/coordinator` | Each zkVM's coordinator binary but for its engine: the Nitro enclave (vsock, NSM, KMS sealing, startup protections) and, with `sim`, the development simulator |
| `crates/exec-commons` | Structural request checks and FIFO program caching shared by both zkVMs' cores, and ELF size preflight shared by their adapters |
| `crates/nitro`, `crates/kms` | Nitro attestation and KMS-backed key sealing |
| `crates/p384-hints` | The P-384 hints of nitro-validator's hinted verifier, which the CLI sends to register a key in a `NitroValidator` registry |
| `crates/host` | TCP/vsock enclave clients and host-side KMS request signing and relay |
| `crates/test-support` | Support that both zkVMs' tests and test Guest builders share: the simulator tests' process and TCP setup, the SHA-256 of a Guest's ELF for its build record, and the choice of Guests by name |
| `crates/registry-model` | The Rust model of the registry contracts, for tests and tools: `contracts/integration` compares the contracts with it, and both zkVMs' verifier models run on it |
| `risc0/crates/risc0` | RISC Zero claims, its `Attest` messages and their construction, and what identifies the release's Groth16 verifier; the `attest` feature adds receipt checks |
| `risc0/crates/core` | RISC Zero's engine without RISC Zero's crates: request checks, DAG resolution, budgets and the claim checks |
| `risc0/crates/exec` | The core's adapter on the pinned release: program loading and the digests the checks compare; execution behind `execute`, the worker's entry behind `worker` |
| `risc0/crates/testkit`, `risc0/crates/difftest` | Test fixtures and the Rust models of the verifier contracts, and proof comparison tools |
| `risc0/enclave/` | Separate Cargo workspace for the coordinator and worker binaries; the coordinator's `sim` feature provides local simulation |
| `risc0/test-guests/` | Guest workspace with one shared lockfile; `builder/` is a separate workspace for the pinned Docker builder |
| `sp1/crates/sp1` | SP1 claims, its `Attest` messages and their construction, and what identifies the release's Groth16 verifier; `claim` adds the claim digest and `attest` the receipt checks |
| `sp1/crates/core` | SP1's engine without SP1's crates: execution reports and, with `engine`, request checks, DAG resolution, the budget and the claim checks |
| `sp1/crates/exec` | The core's adapter on the pinned release: program parsing and, with `engine`, key derivation with SP1's core setup and the deferred-proofs digest's step; execution (`execute`) and the worker's entry (`worker`) |
| `sp1/enclave/` | Separate Cargo workspace for SP1's coordinator (`zkvm-tee-sp1-nitro-enclave`) and worker (`zkvm-tee-sp1-worker`) binaries; the coordinator's `sim` feature provides local simulation |
| `sp1/crates/testkit`, `sp1/test-guests/` | SP1's test fixtures and the Rust models of its verifier contracts, and four test Guests in one workspace; `builder/` builds them in SP1's Docker image, pinned by digest |
| `sp1/crates/difftest` | Comparison of the enclave's SP1 claims with real SP1 proofs, and of its verifying keys with SP1's setup |
| `nitro/` | Reproducible EIF builds and measurements, one per zkVM (`nitro/ZKVM/pcrs.json`) |
| `cli/` | Separate command-line workspace: Nitro operations and simulation, and the default `ethereum` (contract operations) and `serve` (`nitro serve`) features |
| `contracts/` | Solidity registries and both zkVMs' verifiers, plus Rust/Anvil integration tests |

The root workspace holds only `crates/`. With all their features and in their tests, its
packages depend on no zkVM crate and on none of zkvm-tee's zkVM-specific crates, and the root
lockfile lists none. Each zkVM's libraries and development tools form the workspace of
[`risc0/Cargo.toml`](../risc0/Cargo.toml) or [`sp1/Cargo.toml`](../sp1/Cargo.toml); of its claim
library, core and adapter, only the adapter (`exec`) depends on the zkVM's crates. Each zkVM's
workspaces use the shared libraries by path, have lockfiles of their own, and declare a
dependency shared with the root workspace at the root's version, revision or path.

Production builds use [`risc0/enclave/Cargo.toml`](../risc0/enclave/Cargo.toml) and
[`sp1/enclave/Cargo.toml`](../sp1/enclave/Cargo.toml), each with its own lockfile
([builds](#enclave-and-simulation-builds)). The worker enables execution; the coordinator checks
its observations.

All RISC Zero crates use the public `bluele/risc0` fork of the
[supported RISC Zero release](../README.md#supported-zkvm-releases), at the revision that
[risc0/Cargo.toml](../risc0/Cargo.toml) declares and the `risc0` and `risc0/enclave` lockfiles
resolve. The fork exposes the Guest's committed output, separates executor-only builds from
proving, and makes the executor refuse the executions that the release's circuit is known not to
prove ([the RISC Zero fork](HOW_IT_WORKS.md#the-risc-zero-fork)). The differential-test tool also
builds its prover ([prerequisites](#prerequisites)). The test Guests and their builder are the
exception: they use crates.io's crates of that release, as a Guest built elsewhere does. The
command line and the contract integration tests use no RISC Zero crate: `zkvm-tee-risc0` computes
the claim that a receipt signs itself.

All SP1 crates, and the slop crates of the same repository, use the public `bluele/sp1` fork of the
supported SP1 release, at the revision that [sp1/Cargo.toml](../sp1/Cargo.toml) declares and the
`sp1` and `sp1/enclave` lockfiles resolve. The fork exposes the Guest's commitment syscalls, bounds
the instructions of an execution, separates builds of the portable executor from proving, and makes
the executor refuse the precompile calls that SP1's circuit is known not to prove and that a correct
Guest can make ([the SP1 fork](HOW_IT_WORKS.md#the-sp1-fork)). The differential-test tool also
builds SP1's SDK and Groth16 prover ([prerequisites](#prerequisites)). The test Guests and their
builder are the exception: they use crates.io's crates of the supported release, as a Guest built
with the standard SDK does.

Each zkVM's claim library names what identifies the Groth16 verifier of the supported release,
which `ethereum deploy` checks: RISC Zero's `SELECTOR` (`zkvm_tee_risc0::GROTH16_SELECTOR`), and
SP1's `VERIFIER_HASH` and `VK_ROOT`, the root of the recursion verifying keys that its proofs carry
(`zkvm_tee_sp1::GROTH16_VERIFIER_HASH` and `GROTH16_VK_ROOT`). The command line resolves no zkVM crate, so each zkVM's workspace
tests compare these constants with the pinned crates.

## New zkVM releases

zkvm-tee builds on forks of the
[supported releases](../README.md#supported-zkvm-releases). A fork's branch is named after the
upstream release that it starts from: `zkvm-tee/TAG` starts at the upstream tag `TAG` and carries
the fork's patches. Once `main` pins a commit of such a branch, the branch only moves forward, so
that every revision pinned along `main`'s first-parent history stays available to rebuild from.
A new release's branch may be rewritten until then.

To move a zkVM to another release:

1. Compare the release with the current one: its circuits and what identifies its Groth16
   verifier (RISC Zero's selector; SP1's `VERIFIER_HASH` and `VK_ROOT`), how it derives a
   Guest's identity (RISC Zero's kernel, SP1's verifying keys), its syscalls and claims, and its
   security advisories.
2. Start `zkvm-tee/TAG` at the release's tag, and move the previous branch's patches onto it.
   Check the [executor and circuit agreement](SECURITY.md#executor-and-circuit-agreement) again
   through the release's changes to the executor, the circuits and the Guest libraries: the known
   differences, and every syscall and precompile that is new or whose meaning or use changed. Then
   run the fork's tests on the commit to pin.
3. Pin the branch's commit in the zkVM's `Cargo.toml`, update the lockfiles, and build the test
   Guests with the release's crates and Docker image. The zkVM's differential-test tool writes a
   `source` into its Groth16 fixtures that names the release and what verifies its proofs, SP1's
   Groth16 circuit or RISC Zero's Solidity verifier: check both names and update the one that
   changed. Run the [differential tests](#differential-tests), and update the contracts' copies of
   the fixtures. SP1's tool reuses the proofs that its output directory holds, so give it an empty
   one (`--out`). Update the constants of its Groth16 verifier in the zkVM's claim library, which
   the workspace's tests compare with the release's crates.
4. If the release proves with another Groth16 verifier, of another circuit or verifying key,
   update the Solidity library of the verifier.
5. Rebuild the EIF ([EIF builds](../nitro/README.md)), and update its measurement, the supported
   releases and the documents that name the release. Deployments then move to the new image as
   [NITRO.md](NITRO.md#replace-a-signing-key) describes, with a new verifier if the Groth16
   verifier changed, and a new registry if the circuit changed.
