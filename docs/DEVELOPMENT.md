# Development

This guide covers the repository's layout, the prerequisites, an enclave in QEMU, the checks, the
builds, the differential tests, updates to new zkVM and kernel releases, and zkvm-tee's releases.
The [project overview](../README.md#guides) lists the other guides. Run the commands from the
repository root.

## Repository layout

The [root Cargo workspace](../Cargo.toml) contains the shared libraries in `crates/`, including
receipt types, the host/enclave protocol, Nitro attestation and KMS sealing. These crates stay
independent of both zkVMs, including in tests. Each zkVM uses the shared crates by path.

[`risc0/`](../risc0/Cargo.toml) and [`sp1/`](../sp1/Cargo.toml) have the same structure. Each
workspace manifest pins a revision of its zkVM's fork. Both the workspace's `Cargo.lock` and
`enclave/Cargo.lock` resolve that revision.

- `crates/risc0` or `crates/sp1` defines the claim a receipt signs. `crates/exec` turns the
  executor's observations into a report that `crates/core` checks. Of these three, only `exec` uses
  upstream zkVM crates.
- `enclave/` is the production workspace. The worker executes the Guest and the coordinator
  validates its report. See [enclave builds](#enclave-builds).
- `crates/testkit` supplies fixtures and verifier models. `crates/difftest` compares TEE claims
  with real proofs. The test Guests in `test-guests/` and their builder in `test-guests/builder/`
  have separate workspaces and use the supported crates.io release.

[`contracts/`](../contracts/README.md) holds the Solidity registries and verifiers. The
[host CLI](../cli/Cargo.toml) and [Rust/Anvil tests](../contracts/integration/Cargo.toml)
have their own Cargo workspaces and use the claim libraries without pulling in upstream zkVM crates.
[`nitro/`](../nitro/README.md) builds the EIFs, with the enclave's kernel and init, and records each
image's PCRs.
[`tools/qemu/`](../tools/qemu/README.md) runs an EIF as an enclave in QEMU, for the end-to-end
tests and for development; it has a workspace of its own, and an image that includes QEMU.

## Prerequisites

- The Rust toolchain of [`rust-toolchain.toml`](../rust-toolchain.toml).
- Linux: the coordinator builds natively only there, and a worker confines itself with Linux's
  resource limits and seccomp filters.
- Docker and the RISC Zero Rust toolchain of the Guests' builder image
  (`rzup install rust 1.91.1`), to build the test Guests. They compile in that pinned Docker
  image, but `risc0-build` chooses a compiler flag based on the host toolchain's version.
- For the EIFs and the QEMU tools' image, Docker with BuildKit and the host tools that
  [the EIFs' build](../nitro/README.md#build) names. Docker's daemon must run as root for
  [the image's containers](../tools/qemu/README.md#running-an-enclave). A builder that the EIFs'
  build needs goes in `BUILD_FLAGS`, which `make e2e` passes on
  (`make e2e BUILD_FLAGS="--builder zkvm-tee"`).
- Git LFS and Python 3.11 or later, to lint and test the RISC Zero workspace. Its difftest builds
  RISC Zero's prover, whose recursion programs RISC Zero keeps in Git LFS, and Cargo checks out
  a Git dependency without them. `make risc0-prepare`, which `make lint` and `make risc0-test`
  run first, fetches them from the fork's LFS store and checks them against their pointers.
- Taplo, for `make lint`, and `protoc` with its standard includes, to lint SP1's workspace and
  to build its difftest.
- Foundry: `forge` and the Solidity submodules for the contract checks, and `anvil` for those
  and for the end-to-end runs.
- To run the QEMU tools on this machine rather than in their image, a QEMU that they support
  ([`tools/qemu`](../tools/qemu/README.md#on-locally-built-tools)), and Git, with which
  `make qemu-tools` fetches rust-vmm's vhost-device at a pinned revision.
- For RISC Zero's differential tests on a GPU, an NVIDIA GPU (8 GB of memory suffices), the CUDA
  toolkit, and `rzup install risc0-groth16 0.3.0` for the Groth16 step of `zk-compare`.
- For SP1's differential tests, Go 1.24 or later and libclang, to build SP1's Groth16 prover
  into the tool (its `groth16` feature), and an NVIDIA GPU for SP1's CUDA prover, unless the
  tool runs with `--cpu`.

[CI](../.github/workflows/ci.yml) names the versions it installs of Taplo, `protoc`, `rzup` and
its toolchain, and Foundry.

## An enclave in QEMU

[`tools/qemu`](../tools/qemu/README.md) runs a zkVM's EIF, the image that Nitro runs, as an
enclave in QEMU on this machine, with a simulated NSM, which signs its documents under the
simulation root ([security model](SECURITY.md#9-application-responsibilities-and-limits)).
`init` without `--measurement` verifies the document under the selected root and reports its
identity, but does not admit the key under a measurement policy. `attest` checks the returned
statement against the receipt and recovers its signer; `--signer` pins that check to an expected
key. Production callers must authenticate the enclave against an independently selected
measurement and verify the resulting receipt under their policy.

```sh
make test-guests
make eif
make qemu-image
cargo build --locked --release --manifest-path cli/Cargo.toml
```

The CLI built this way has every command; [CLI build profiles](#cli-build-profiles)
lists the smaller builds. Every command that depends on the zkVM (`nitro attest`, `nitro serve`,
`ethereum deploy` and `ethereum verify`) requires `--zkvm risc0` or `--zkvm sp1`: none has a
default, so that no operation goes to the other zkVM by omission.

Start RISC Zero's enclave in one terminal, in a container of the QEMU tools' image. It runs in
the directory `run`, with its console in `run/console.log`.
[`tools/qemu`](../tools/qemu/README.md#running-an-enclave) says how to give it KVM, or how to run it
with locally built tools.

```sh
docker run --rm --user "$(id -u):$(id -g)" --volume "$PWD:$PWD" --workdir "$PWD" \
  --publish 127.0.0.1:5005:5005 \
  zkvm-tee-qemu run nitro/build/risc0/zkvm-tee-nitro-enclave.eif run --listen 0.0.0.0:5005
```

The enclave takes a few seconds to boot; until then it closes a command's connection. In
another terminal, initialize it and keep its generation document, the enclave's identity, which
it does not serve again:

```sh
./cli/target/release/zkvm-tee nitro init 127.0.0.1:5005 --document generation.cbor --simulation
```

`init` prints the image's measurement, which
`./cli/target/release/zkvm-tee nitro measurement nitro/build/risc0/describe-eif.json` also prints.
Replace `DIGEST` below with it:

```sh
./cli/target/release/zkvm-tee nitro identity generation.cbor --measurement DIGEST --simulation
printf '00000000000000000000000000000000hello' > input.bin
./cli/target/release/zkvm-tee nitro attest --zkvm risc0 127.0.0.1:5005 \
  target/risc0-test-guests/zkvm-tee-risc0-test-leaf.elf --stdin input.bin
```

The [leaf Guest](../risc0/test-guests/leaf/src/main.rs) reads a 32-byte secret followed by a nonempty
message and commits a 32-byte hash. The example uses a public test secret. `attest` prints
the image ID, journal, claim digest, and seal. Stop the enclave with Ctrl-C in its terminal.

SP1's enclave runs the same way from `nitro/build/sp1/zkvm-tee-nitro-enclave.eif`. Attest an SP1
program with `nitro attest --zkvm sp1`: the [SP1 leaf Guest](../sp1/test-guests/leaf/src/main.rs)
(`target/sp1-test-guests/zkvm-tee-sp1-test-leaf.elf`) reads one buffer, a nonempty message, and
commits the message and its FNV-1a hash. `attest` then prints the program's verifying key, the
public values, the claim digest and the seal.

## Checks

Name Rust tests for the behavior they check, such as `generation_document_marks_kms_sealed_keys`.
Starting with the subject or operation makes related tests easier to find with a Cargo filter.

```sh
make test-guests   # the test Guests, each built in a pinned Docker image
make test          # shared-test (the shared libraries, the QEMU tools), risc0-test and sp1-test
make e2e           # the command line on each zkVM's EIF in QEMU, with their verifiers on Anvil
make lint          # formatting, Clippy, and no unused patch in a lockfile
make -C nitro platform-check   # the platform's checks that build no EIF: nitro/README.md

git submodule update --init
make lint-contracts
make test-contracts
```

`make e2e` first builds the EIFs and the QEMU tools' image (the EIFs' build writes their PCRs to
`nitro/ZKVM/pcrs.json`), and then runs each enclave in a container of the image, with KVM where
this user can open `/dev/kvm`. Besides the command line's flows, it boots RISC Zero's EIF with a
[fault](../tools/qemu/README.md#faults) around the enclave: an NSM that fails, and a second
hardware RNG. `make qemu-e2e` runs the tests alone, on what was built before.
`ZKVM_TEE_QEMU_IMAGE` gives the image another name, for its build and for the tests, and
`ZKVM_TEE_QEMU_RISC0_EIF` and `ZKVM_TEE_QEMU_SP1_EIF` name other EIFs (each with its
`describe-eif.json` beside it). With `ZKVM_TEE_QEMU_IMAGE` empty (`make e2e ZKVM_TEE_QEMU_IMAGE=`),
the enclaves run on locally built QEMU tools instead, and on `qemu-system-x86_64`;
`ZKVM_TEE_QEMU_TOOL`, `ZKVM_TEE_QEMU_VSOCK` and `ZKVM_TEE_QEMU` then name other tools and another
QEMU, which the tests refuse when they use an image.

Each run of the end-to-end tests keeps its own directory under `cli/target/tmp/e2e/`, with the
console of each enclave in QEMU. To select a new directory, set `ZKVM_TEE_E2E_RUN_DIR` to its
absolute path.

Build the Guests first: `make test` and `make e2e` include the tests that need them, from
`target/risc0-test-guests` and `target/sp1-test-guests` (`ZKVM_TEE_RISC0_TEST_GUESTS` and
`ZKVM_TEE_SP1_TEST_GUESTS` name other directories). While a Guest builds, `risc0-build` prints
`Cargo.lock not found`: it looks beside the Guest's manifest, and Cargo uses the workspace's
lockfile, with `--locked`. Leave the variables that an executor reads, such as `RISC0_*` and
`SP1_*`, unset: an enclave refuses to boot with any of them.

`make nitro-e2e` runs the end-to-end tests on a Nitro instance. Its enclaves create KMS keys
that the tests schedule for deletion unless `ZKVM_TEE_NITRO_KEEP_KMS_KEYS` is set.
Each Nitro test records the keys it leaves in its own `kms-keys-left.txt`. A missing record
leaves the key count unknown. After an interruption, wait for the test's commands to end and
reconcile its logs before removing the run's directory.
See [the Nitro tests](../cli/tests/e2e/nitro.rs) for the required permissions and inputs. On
Amazon Linux 2023 use Foundry's `alpine` build of `anvil` because the `linux` build needs glibc 2.35.

After a change to a contract that the CLI uses, `make bind` regenerates the CLI's bindings.
[`cli/src/bindings.rs`](../cli/src/bindings.rs), which selects the generated modules for each
feature, is kept by hand. The [gas table](../contracts/README.md#gas) holds the gas of the largest
accepted call of each operation, from the traces of `FOUNDRY_ISOLATE=true forge test -vvvv` in
`contracts/`. With that isolation, each call that a test makes at its top level runs as a
transaction of its own: a registration's gas includes the transaction's base and calldata costs,
and a verifier's call finds its ZK verifier not yet accessed, as in a transaction.
`FOUNDRY_ISOLATE=false` gives a registration's call alone.

## Enclave builds

```sh
make enclave      # each zkVM's coordinator and worker: ZKVM/enclave/target/release
make eif          # each zkVM's Nitro image and its PCRs: nitro/README.md
make qemu-image   # the tools that run an EIF in QEMU, and QEMU itself, in the image zkvm-tee-qemu
make qemu-tools   # the same tools, built locally without QEMU: tools/qemu/target
```

A zkVM's coordinator and worker are built in separate Cargo invocations: a joint build would
unify the features of their shared dependencies, and give the coordinator the worker's executor.
There is one build of each: an enclave in QEMU runs the EIF's binaries.

## CLI build profiles

The CLI has its own workspace and two features, both enabled by default: `ethereum`, the
contract operations of deployers, registrars and the policy roles, and `serve`, `nitro serve`
for an enclave's parent instance. Every build has the other Nitro operations, and verifies a
document under the simulation root only with `--simulation`. A build with `ethereum` can also
deploy a mock ZK verifier, only with `--deploy-mock-zk-verifier`.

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
| `vkeys` | The verifying key that the enclave derives for each of the `leaf`, `bypass` and `compose` test Guests must match the one that SP1's setup derives. |
| `zk-compare` | A leaf, a nested composition with a child named twice, and an aggregation of peers' claims must agree with their proofs, including every node or peer claim. A TEE signature combined with a real Groth16 proof must pass the Rust model of the zkvm-tee verifier; factors from different claims must fail. |
| `zk-bypass` | Honest executions must agree. A panic, public values written without the hasher or in unconstrained mode, a digest word committed with two values, a missing deferred-proofs commitment, and a composition whose children do not match the claims it verifies, in number, order or content, must be rejected by both mechanisms, at the case's root. SP1 must reject each for the cause the case expects, shown by its verifier's error or by its prover's log: the exit code or the public values; a failed assertion of the recursion program, for the deferred-proofs digest; or, for the word committed twice, a shard proof that fails SP1's constraint check, after which the prover does not answer before the deadline. A rejection for another cause, such as a failure of the prover's server, fails the test. |

The tool proves with SP1's CUDA prover, which the SDK of the pinned fork downloads, or with
`--cpu` on the CPU, which takes far longer; the circuits and the verifier are those that the
fork's release proves with ([the SP1 fork](HOW_IT_WORKS.md#the-sp1-fork)). Without
the `groth16` feature, `zk-compare` takes `--no-groth16` and proves its roots compressed only.
As for RISC Zero, the TEE side executes in process with simulated Nitro documents. The test
Guests make none of the precompile calls that the fork refuses: the fork's own tests cover those.

`zk-bypass` followed by case names, such as `zk-bypass missing other`, runs only those cases.
The tool's unit tests, which check how `zk-bypass` matches SP1's refusals to their causes, need
no GPU:

```sh
cargo test --manifest-path sp1/Cargo.toml --locked --release -p zkvm-tee-sp1-difftest --features groth16
```

`zk-compare` writes each Groth16 root's statement and proof to `fixtures/` in its output
directory (`--out`, by default `target/sp1-difftest`).
The Foundry tests verify copies (`contracts/test/fixtures/sp1-groth16/`) with SP1's
`SP1VerifierGroth16`.

## New zkVM releases

zkvm-tee builds on forks of the
[supported releases](../README.md#supported-zkvm-releases). A fork's branch is named after the
upstream release that it starts from: `zkvm-tee/TAG` starts at the upstream tag `TAG` and carries
the fork's patches. Once `main` pins a commit of such a branch, the branch only moves forward, so
that every revision pinned along `main`'s first-parent history stays available to rebuild from.
A new release's branch may be rewritten until then.

zkvm-tee need not move to a release that changes only the prover, the host's tools or the Rust
verifier. Each of a release's other changes requires:

| The release changes | EIF | CLI's constants | `INNER` | Registry |
| --- | --- | --- | --- | --- |
| The executor, the Guest libraries' syscalls or RISC Zero's kernel | New code | Same | Same | Same |
| RISC Zero's RISC-V or recursion circuits (`ALLOWED_CONTROL_ROOT` changes) | New code | New | New | New |
| Only RISC Zero's keccak circuit (`KECCAK_CONTROL_ROOT` changes) | New code | Same | Same | New |
| Only RISC Zero's BN254 identity program, Groth16 circuit or its setup (neither control root changes) | Same code | New | New | Same |
| SP1's core circuits or precompiles | New code | New | New | New |
| Only SP1's recursion circuits or programs (`VK_ROOT` changes) | Same code, unless the agreement fails or the deferred-proofs digest changes | New | New | New |
| Only SP1's wrap program, Groth16 circuit or its setup (`VERIFIER_HASH` alone changes) | Same code | New | New | Same |

The enclave runs the executor and derives a Guest's identity. RISC Zero's enclave also uses
`ALLOWED_CONTROL_ROOT` and `KECCAK_CONTROL_ROOT` for accelerated keccak, and SP1's enclave
computes the deferred-proofs digest that SP1's recursion checks. No enclave uses a Groth16
verifying key or SP1's `VK_ROOT`. New code needs the
[executor and circuit agreement](SECURITY.md#executor-and-circuit-agreement) checked again. The
enclave and the tests of the CLI's constants use the one revision of the fork that the zkVM's
`Cargo.toml` pins, so any move changes the EIF's inputs, even where its code stays the same.

To move a zkVM to another release:

1. Compare the release with the current one: its circuits and what identifies its Groth16
   verifier (RISC Zero's selector; SP1's `VERIFIER_HASH` and `VK_ROOT`), how it derives a
   Guest's identity (RISC Zero's kernel, SP1's verifying keys), its syscalls and claims, and its
   security advisories. The table above says what each difference requires.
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
   one (`--out`). Update the Groth16 verifier constants in the zkVM's claim library.
   `ethereum deploy` uses them to check the deployed verifier, and the workspace tests compare
   them with the release's crates.
4. If the release proves with another Groth16 verifier, of another circuit or verifying key,
   update the Solidity library of the verifier.
5. Rebuild the EIF ([EIF builds](../nitro/README.md)); if its PCRs changed, update its
   measurement. Update the supported releases and the documents that name the release. For
   running deployments, follow the
   [image and verifier migration procedure](NITRO.md#when-the-image-changes).

## Kernel updates

The enclave's kernel ([the platform](../nitro/README.md#the-platform)) follows one Linux longterm
series. Move it to the series' latest stable release whenever another input of the EIFs changes,
since their measurement changes anyway, and at once when a stable release fixes code that an enclave
reaches: virtio and vsock, the NSM's driver, the random number generator, the clock, the x86
entry and the CPU mitigations, the system calls that the worker's filter allows, and initramfs and
tmpfs. Move to the next longterm series about a year before the current one's end of life. A new
nixpkgs changes the compiler, and is an update of the same kind.

To update the kernel:

1. Check the release's tarball against kernel.org's signed `sha256sums.asc`, and write its version
   and SHA-256 into [`nitro/platform/kernel/source.nix`](../nitro/platform/kernel/source.nix).
2. Write the configuration anew with `make -C nitro kernel-config`, and read the diff of
   `nitro/platform/kernel/config`. A setting that the release adds or changes, a CPU mitigation
   above all, may need a decision in `config.fragment`, which says why each setting is there. The
   build stops if the fragment makes a configuration other than the committed one, if one of its
   lines names a setting that the release does not declare, or if one of these settings is off
   without a line of the fragment that turns it off: a CPU mitigation that the release declares,
   even one whose dependencies are off, or a setting, such as a hardening, that the release turns
   on by default where the fragment's other settings let it be on.
3. For a new series, or a release that changes the kernel's unpacker of ramdisks
   (`init/initramfs.c`, and `fs/init.c`, through which it creates directories and links), read
   what the unpacker leaves out: it must create every entry of the ramdisks, which hold
   directories, regular files and symbolic links, with paths and link targets shorter than
   `PATH_MAX` and names of at most 255 bytes.
4. Rebuild both EIFs, and run the end-to-end tests in QEMU and on Nitro. When the kernel's view of
   the machine may change (a new series, or another setting of the machine in the fragment), also
   boot the [diagnostic EIF](../nitro/diag/default.nix) as a debug enclave on Nitro, and compare
   its console with the current release's.
5. Update the measurement as for any change to an EIF's inputs, and for running deployments follow
   the [image migration procedure](NITRO.md#when-the-image-changes).

## Releases

A version tag on a commit of `main` publishes a release: `vMAJOR.MINOR.PATCH`, or
`vMAJOR.MINOR.PATCH-beta.N`, with N from 1, for a pre-release. The Cargo manifests, outside the
test Guests, have its version without the suffix, `0.1.0` for `v0.1.0-beta.N`; the version is an
input of the EIFs, so a new one can change their measurements. Tag a commit whose EIFs passed
`make nitro-e2e` on a Nitro instance, KMS sealing included, which CI cannot run. A tag is never
moved or deleted: a fix takes the next number.

For a tag, the [release workflow](../.github/workflows/release.yml) checks the tag, builds both
EIFs from an empty store and checks them against the committed PCRs and SHA-256, builds the QEMU
tools' image, and runs [CI](../.github/workflows/ci.yml) with the end-to-end tests on those EIFs
and that image. It then pushes the image to `ghcr.io/datachainlab/zkvm-tee-qemu:TAG`, and
publishes the release, a pre-release for a `-beta.N` tag, with each zkVM's EIF,
`zkvm-tee-ZKVM-nitro-enclave.eif`, and their `SHA256SUMS`. Run by hand, or for a pull request that
changes the workflows that it runs, it does the same, but checks no tag and publishes nothing. A
tag runs the workflow of its own commit: run the workflow on `main` before tagging.
