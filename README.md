# zkvm-tee: execution receipts from a TEE

zkvm-tee runs supported RISC Zero and SP1 programs inside AWS Nitro Enclaves, a trusted execution
environment (TEE), and returns a signed receipt of each execution: a TEE receipt. An application
requires a TEE receipt together with a zkVM proof of the same public statement. This is
two-factor verification, a multi-proof design.

A TEE receipt binds the program's identity to its public output. Nitro attestation binds the
receipt's signing key to an enclave image that the verifier's policy permits. The TEE path
authenticates execution through that environment instead of generating a ZK proof.

## Motivation

A zkVM proof lets a verifier check a program's output without re-executing the program. RISC Zero
and SP1 are general-purpose zkVMs that prove the execution of RISC-V programs, and the soundness
of their proofs depends on every layer of the stack: the circuit of the RISC-V machine and its
precompiles, the recursion circuits, the Groth16 wrapper and its setup, the verifiers in Rust and
Solidity, and the libraries beneath them. Together they make a large and complex system under
active development, and a soundness defect in one layer, such as a missing constraint or check,
is hard to find: proofs of true statements still verify, so ordinary tests and normal use do not
reveal it.

Both projects have disclosed and fixed vulnerabilities of this kind. For example:

| Advisory | Affected part | Effect |
| --- | --- | --- |
| [GHSA-2hwm-f3w3-mqh4](https://github.com/risc0/risc0/security/advisories/GHSA-2hwm-f3w3-mqh4) | RISC Zero's RISC-V circuit, 2.0.0 to 3.1.0, and its recursion circuit and Groth16 wrapper, before 3.2.0 | Each of three missing constraints let a malicious prover make receipts of a false statement, with any image ID, journal and exit code |
| [GHSA-g6qg-9j8p-7j87](https://github.com/risc0/risc0/security/advisories/GHSA-g6qg-9j8p-7j87) | RISC Zero's recursion circuit and Groth16 wrapper, before 3.1.0 | The Groth16 verifier accepted a receipt for a claim of the attacker's choice, with any image ID and journal |
| [GHSA-g3qg-6746-3mg9](https://github.com/risc0/risc0/security/advisories/GHSA-g3qg-6746-3mg9) | RISC Zero's RISC-V circuit, 2.0.0 to 2.0.2 | A missing constraint let a malicious prover have an instruction read one source register's value as the other's |
| [GHSA-p7v2-jjv3-8p8f](https://github.com/succinctlabs/sp1/security/advisories/GHSA-p7v2-jjv3-8p8f) | SP1's Rust verifier, 6.0.0 to 6.8.0 | It could accept a core or compressed proof of an invalid execution |
| [GHSA-63x8-x938-vx33](https://github.com/succinctlabs/sp1/security/advisories/GHSA-63x8-x938-vx33) | SP1's recursion circuit, 6.0.0 to 6.0.2 | A malicious prover could build a recursive proof from a shard proof that the Rust verifier would reject |
| [GHSA-6248-228x-mmvh](https://github.com/succinctlabs/sp1/security/advisories/GHSA-6248-228x-mmvh) | Plonky3's FRI, in SP1 before 5.0.0 | A malicious prover could prove incorrect statements to the Rust and onchain verifiers |

Each was fixed in a later release, and the advisories of
[RISC Zero](https://github.com/risc0/risc0/security/advisories) and
[SP1](https://github.com/succinctlabs/sp1/security/advisories) list the others.

zkvm-tee provides defense in depth against such defects. It gives an application a second factor
that rests on other assumptions: the same public statement, authenticated by executing the
program in an enclave. With both required, a defect in one factor alone does not let a false
statement through ([what the second factor adds](docs/SECURITY.md#7-what-the-second-factor-adds)).

## How it works

The enclave derives the program's identity, executes it, and checks the output commitments and
composition dependencies before signing the root claim. RISC Zero's journal and assumptions,
and SP1's public values and deferred child statements, require different checks.

The [mechanism guide](docs/HOW_IT_WORKS.md) explains what a normal zkVM proof establishes and
how zkvm-tee authenticates the corresponding statement through enclave execution.

## Scope and limits

- The TEE factor rests on the security model's
  [trust assumptions](docs/SECURITY.md#6-trust-assumptions-and-the-worker-boundary). Its
  consistency checks are not an independent execution proof against a compromised worker.
- Applications must choose the intended program, interpret its output and enforce input
  authenticity, replay protection and any required input bindings. Matching public statements
  do not imply identical private inputs or execution traces. For SP1, the TEE factor also
  assumes that the program is correct and built with the standard SDK of the enclave's
  [release](#supported-zkvm-releases)
  ([executor and circuit agreement](docs/SECURITY.md#executor-and-circuit-agreement)).
- The host sees the inputs it submits. zkvm-tee provides no general confidential input channel,
  and per-request resource limits do not guarantee availability.
- AWS Nitro is the only supported TEE platform. Each zkVM supports a defined execution subset;
  the [mechanism guide](docs/HOW_IT_WORKS.md) describes the restrictions.

Read the [security model](docs/SECURITY.md) before choosing trusted measurements or integrating
receipts into an application.

## Guides

| Task | Documentation |
| --- | --- |
| Understand the mechanism and guarantees | [How it works](docs/HOW_IT_WORKS.md), [security model](docs/SECURITY.md) |
| Integrate, deploy and administer the contracts | [Contracts](contracts/README.md) |
| Run or replace an enclave | [Nitro operations](docs/NITRO.md), [what to persist](docs/NITRO.md#what-to-persist) |
| Build and identify enclave images | [EIF builds and PCRs](nitro/README.md) |
| Develop and test | [Development](docs/DEVELOPMENT.md) |

## Supported zkVM releases

zkvm-tee supports these zkVM releases:

| | RISC Zero 3.2.0 | SP1 6.10.0 |
| --- | --- | --- |
| Guest | Built with `risc0-zkvm` 3.2.0 | Built with the [standard SP1 SDK](docs/SECURITY.md#executor-and-circuit-agreement) 6.10.0 |
| ZK proof | Groth16, verified by `RiscZeroGroth16Verifier` 3.2.0 (selector `0x2f34b762`). [When the forked prover is required](docs/HOW_IT_WORKS.md#calls-that-prove-only-with-the-fork) | Groth16 of circuit v6.1.0, from the 6.10.0 prover, verified by `SP1VerifierGroth16` v6.1.0 (selector `0x4388a21c`) |
| Enclave | Runs the [fork of 3.2.0](docs/HOW_IT_WORKS.md#the-risc-zero-fork) ([image measurement](nitro/README.md#current-measurements)) | Runs the [fork of 6.10.0](docs/HOW_IT_WORKS.md#the-sp1-fork) ([image measurement](nitro/README.md#current-measurements)) |

Guests and proofs of other releases may work, but are untested and unsupported.

## Current measurements

Select the [measurements](nitro/README.md#current-measurements) that you trust independently of
the host serving the enclave.

## Releases

Each [release](https://github.com/datachainlab/zkvm-tee/releases) carries both zkVMs' EIFs,
built from its tag with the PCRs and SHA-256 committed there, and names the image of the
[QEMU test tools](tools/qemu/README.md) on GHCR. Use them with the command line and the contracts
of the same tag. Until v0.1.0, the releases are pre-releases, `v0.1.0-beta.N`, and a format or a
domain tag, such as `zkvm-tee.measurement.nitro.v1`, can change between them and keep its version.
