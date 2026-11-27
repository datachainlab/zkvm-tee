# How zkvm-tee works

zkvm-tee authenticates the result of running a supported zkVM program inside AWS Nitro Enclaves.
It uses the zkVM's executor, checks the execution's public output and composition dependencies,
and signs a claim about that execution. It does not generate a ZK proof on this path.

This document explains the statement being authenticated and the checks specific to RISC Zero
and SP1. The [security model](SECURITY.md) defines the trust assumptions and application limits;
[contract integration](../contracts/README.md) explains how an application verifies a receipt
together with a zkVM proof of the same statement.

## The statement and its evidence

A program running in a zkVM is called a **Guest**. Its **public output** is the byte string it
chooses to expose: the *journal* in RISC Zero or *public values* in SP1. A **claim** identifies
the program and that output under the VM's execution rules. It does not identify a unique
private input, nor establish that the program is appropriate for an application.

| zkVM | Statement authenticated by a TEE receipt |
| --- | --- |
| RISC Zero | The program with the expected image ID completed successfully with the given journal, with no unresolved composition assumptions |
| SP1 | The program with the expected verifying key completed with exit code 0 and the given public values, with its deferred child statements satisfied |

In a ZK proof pipeline, a prover turns execution records into a proof that the VM's constraints
were satisfied. Composition also requires the relevant child proofs. A verifier checks this
proof against the expected public statement without repeating the program's execution.
Successful execution alone is not that proof.

zkvm-tee uses a different form of evidence: an attestation-backed signature from an approved
execution environment. Cryptographic verification establishes that an admitted key signed the
claim. Interpreting this as correct execution additionally requires trusting Nitro and the
measured software, including the executor and worker. The signature does not prove the VM's
constraints independently of that software.

For supported executions, the aim is to authenticate the same public statement as the zkVM
proof. How far the executor agrees with the proof system belongs to the security model
([executor and circuit agreement](SECURITY.md#executor-and-circuit-agreement)).

## From execution to a receipt

The host supplies programs, inputs and a directed acyclic graph of dependencies. Both the
coordinator and its execution worker run inside the enclave:

```mermaid
flowchart LR
    H["Host: programs, inputs and dependencies"]
    subgraph E["AWS Nitro enclave"]
        P["Coordinator: validate request and derive program identity"]
        W["Worker: execute Guest and record observations"]
        C["Coordinator: check output and dependencies"]
        S["Sign root claim and oldest peer evidence time"]
        P --> W --> C --> S
    end
    H --> P
    S --> R["Receipt checked under the application's policy"]
```

1. The coordinator validates the request and authenticates peer claims before execution.
   Dependencies must refer to earlier local nodes or admitted peers, so children can be checked
   before parents.
2. Before executing each node, the coordinator derives the program identity from its supplied
   bytes. A confined worker executes the node and returns observations, including its termination
   state, public output and commitments made by the Guest. The worker has no receipt-signing key.
3. The VM-specific engine checks those observations and resolves the node's declared dependencies
   using checked child executions or admitted peer claims. A failed check produces no receipt.
4. After the root passes, the coordinator signs its claim and the oldest evidence time carried from
   peer dependencies. The receipt does not sign every diagnostic field or the supplied graph.

The signing key has a Nitro generation document binding it to the enclave **measurement**, which
identifies the enclave software and boot environment. A verifier admits that identity under its
policy and checks the receipt with the admitted key. Onchain, this admission and the key's
current status are managed by a [registry](../contracts/README.md#registration).

The measurement identifies the trusted execution environment; the Guest image ID or program
verifying key identifies the program being executed. Applications must select both appropriately.
Worker isolation protects the signing key, but the coordinator's consistency checks cannot
independently prove that a compromised worker executed the program correctly.

## RISC Zero

The execution path is based on a
[supported RISC Zero release](../README.md#supported-zkvm-releases) with the v1compat kernel, in
[a fork](#the-risc-zero-fork) whose executor refuses the executions that the release's circuit is
known not to prove. RISC Zero identifies a Guest by its **image ID**, a commitment to the
program's initial machine state.

### Program and output

zkvm-tee loads the program and derives its image ID, then compares that identity with the executed
pre-state. It accepts only successful `Halted(0)` executions with a zero claim input digest.
Guests may still receive private stdin, arguments and environment variables; those inputs are
not automatically bound as public inputs.

The executor records journal writes, but the Guest separately commits an output digest when it
halts. That commitment includes the journal digest and declared assumptions. zkvm-tee reconstructs
it from the execution record and requires equality with what the Guest committed. This prevents
an otherwise successful Guest from obtaining a signature for output different from its commitment.

Once dependencies are closed, the resulting claim must equal the canonical successful claim:

```text
claim = ReceiptClaim::ok(image_id, Pruned(SHA256(journal))).digest()
```

This includes the canonical halted post-state and no remaining assumptions. The TEE receipt signs
the same claim digest used by RISC Zero's receipt interface.

### Composition

A Guest's `env::verify` call declares an **assumption** about another execution. It does not run
a ZK verifier inside the Guest. In the proof pipeline, child receipts or recursive proofs must
resolve those assumptions before the result is accepted as unconditional.

zkvm-tee resolves them with checked direct child executions or authenticated peer claims. It checks
that each assumption recorded by the Guest is exactly the one the executor matched, and that
every remaining assumption has a matching child claim in the supported verification domain.

RISC Zero's **control root** identifies a proof-verification domain; it is distinct from both
the Guest image ID and the Nitro measurement. zkvm-tee supports self-composition and computes
accelerated Keccak operations inside the enclave, checking their batch commitments. It does not
use external ZK proofs to discharge TEE-side assumptions or admit arbitrary external proof domains.
Host-answered `env::send_recv_slice` callbacks are also unsupported.

### The RISC Zero fork

zkvm-tee executes with a
[fork of RISC Zero v3.1.0](https://github.com/bluele/risc0/compare/v3.1.0...07e2617e06da251674234ad606d61859183387ba).
The fork changes the executor, whose code its prover shares, and one call of its Guest library
(`sys_poseidon2`, below); the circuits, the control IDs, the verifier and the v1compat kernel are
v3.1.0's. An image ID covers the kernel, and zkvm-tee loads a Guest only with v3.1.0's: it
packages a bare ELF with that kernel and refuses a program packaged with another. A Guest built
with the upstream Guest library and packaged with that kernel, as v3.1.0's `risc0-build` does,
therefore has the image ID that upstream computes for it, and the same image serves zkvm-tee and
v3.1.0's prover, except for the
[calls that prove only with the fork](#calls-that-prove-only-with-the-fork).

### Agreement with RISC Zero's proofs

The fork is there so that the enclave completes only executions that the v3.1.0 circuit can
prove ([executor and circuit agreement](SECURITY.md#executor-and-circuit-agreement)). v3.1.0's
executor completes some that the circuit cannot prove, and the fork's executor refuses those it
knows of:

- a bigint2 call whose values do not satisfy its verify program, such as `modsub_256` with
  `rhs > lhs + modulus`;
- a `JALR` to an odd address;
- a word that the ISA reserves and the circuit refuses, which v3.1.0's executor ran as an
  instruction: a `JALR` whose funct3 is not zero, and an `ECALL` or an `MRET` whose other fields
  are not zero;
- a host write whose file descriptor does not fit in 16 bits (in machine mode);
- a SHA-256 call with an address that is not word aligned;
- an instruction that would read the same word twice in its cycle, such as a load of its own
  instruction;
- a trap that the kernel handles, and a return from machine mode to an address that is not word
  aligned (the v1compat kernel does neither).

Such an execution fails in the enclave, as proving it fails.

In RISC Zero, a bigint2 call names two programs of the Guest: a host program that computes
values, and a verify program that says which calls hold and what they write. v3.1.0's executor
runs the first only, and the fork's runs both. It does so to execute the call as the Guest
defines it, not to check its own arithmetic: the host program returns a value even for a call
that the verify program refuses.

### Calls that prove only with the fork

Two calls prove only with a prover built from the fork. They concern a developer who uses them,
and no one else:

- **The Poseidon2 ecall (`sys_poseidon2`).** v3.1.0's executor reads the call's three addresses
  in words and its circuit reads them in bytes, so a v3.1.0 prover proves no program that makes
  the call. The fork reads them in bytes, in the executor and in its Guest library, as RISC
  Zero does after v3.1.0. Such a program has to pass the addresses in bytes, which the fork's
  Guest library does and which gives it another image ID than the upstream library would, and
  it has to be proven with a prover built from the fork. A program that makes the call through
  the upstream v3.1.0 Guest library is unsupported: zkvm-tee reads its addresses as the circuit
  does, not as that library meant them. RISC Zero's Guest library makes this call nowhere
  itself. The fork's executor refuses a call with a count of zero.
- **The bigint2 ecall with a blob that is not one of the `risc0-bigint2` library's.** Such a
  blob is supported: the fork's executor runs the verify program of every bigint2 call by the
  rules of the circuit, whatever the blob, and completes the call only if the program holds.
  v3.1.0's executor does not run a blob's verify program, and its prover does. For some blobs
  the two read and write different memory, and the call proves only with a prover built from
  the fork, where both run the verify program. The library's own blobs are not concerned.

  In places the fork's executor is narrower than the circuit and refuses a call that the
  circuit could prove: for example a verify program that runs past the size its blob declares,
  an equation that holds in the circuit's field and not over the integers, or a call beyond the
  work limits, which the library's largest program stays far below. Every rule is in its
  [`verify.rs`](https://github.com/bluele/risc0/blob/07e2617e06da251674234ad606d61859183387ba/risc0/circuit/rv32im/src/execute/bigint/verify.rs).

## SP1

The execution path uses the portable executor of a
[supported SP1 release](../README.md#supported-zkvm-releases), in [a fork](#the-sp1-fork) whose
executor refuses some precompile calls that SP1's circuit cannot prove. SP1 identifies a program
through a **program verifying key**, and exposes its public output as **public values**.

### Program and public values

The coordinator parses the ELF and derives the program's verifying key using SP1's core setup.
This derives the program identity; it does not prove an execution. The worker executes the same
ELF bytes with the portable executor. SP1's `enable_untrusted_programs` execution mode is
unsupported. All host-supplied Guests are still treated as untrusted inputs.

The executor answers SP1's built-in hooks itself, and a host cannot register others. Four
syscalls that SP1's Guest library still offers stop the execution, because SP1 v6.10.0
implements them neither in its executor nor in its circuit: the secp256k1, secp256r1 and
BLS12-381 point decompressions and `U256XU2048_MUL`.

The Guest commits a digest of its public values through commit syscalls. zkvm-tee requires exit code
0, complete and consistent digest-word commitments, and equality between the committed digest
and SHA-256 of the recorded public values. Missing, conflicting or out-of-range commitments are
rejected. Returning public values from the executor without these checks would not establish
that they are the values committed by the Guest.

The TEE receipt uses a domain-separated digest of the public statement:

```text
claim = keccak256(keccak256("zkvm-tee.sp1.claim.v1") || programVKey || SHA256(publicValues))
```

This is zkvm-tee's SP1 claim encoding. The SP1 verifier contract receives the same `programVKey` and
`publicValues`; the zkvm-tee verifier checks both forms of evidence against that statement.
SP1's Groth16 verifier binds its proof to `SHA256(publicValues)` with the top three bits
cleared, so that the digest fits a field element; the TEE claim binds all 256 bits.

### Deferred proofs

SP1's Guest verification wrapper adds each requested child's verifying-key and public-values
digests to an ordered hash chain. The Guest commits the resulting **deferred-proofs digest**
at termination. In the ZK pipeline, the proof system must establish the corresponding child proofs.

The portable executor used by zkvm-tee does not verify a ZK proof at the `VERIFY_SP1_PROOF` syscall.
zkvm-tee instead recomputes the deferred-proofs digest from the node's checked children and requires
it to match the Guest's commitment. Child order and repeated children matter and are preserved.
For a peer child, its supplied program key and public-values digest must also match the claim
in the authenticated peer document.

A matching digest binds the declared children; their validity comes from their checked executions
or admitted peer evidence. The digest alone does not prove those children correct.

### The SP1 fork

zkvm-tee executes with a
[fork of SP1 v6.10.0](https://github.com/bluele/sp1/compare/d83ed91f96701209613720708f36ffce0e98ed33...8ee2bdc1904c7fd6af2eec1e2ec3c97a38f0640c).
The fork changes the executor and how it is built: the executor records the Guest's commitment
syscalls, which the checks above read, takes an instruction limit, and refuses the calls below.
The Guest library and the derivation of verifying keys are v6.10.0's, and the circuits and the
verifier are those of circuit v6.1.0, with which v6.10.0 proves. A Guest built with the SP1 SDK
v6.10.0 therefore has the verifying key that v6.10.0 computes for it, the same program serves
zkvm-tee and v6.10.0's prover, and no program needs the fork to be proven.

### Agreement with SP1's proofs

The fork is there so that, for a correct Guest built with the standard SP1 SDK v6.10.0, the
enclave completes only executions that SP1's circuit can prove
([executor and circuit agreement](SECURITY.md#executor-and-circuit-agreement)). v6.10.0's
executor completes some executions that the circuit cannot prove and that such a Guest can make
with a requester's input: some precompile calls, and accesses below the guard that the circuit
keeps under the stack, which the stack of a Guest reaches when its input deepens a recursion.
To refuse them, the fork's executor refuses:

- a load, a store, a precompile's operand or a hint written below 2^16;
- a Poseidon2 permutation of an input word at or above the field modulus;
- a Weierstrass addition of points with equal x-coordinates;
- a Weierstrass doubling of a point whose y-coordinate is zero;
- an Edwards addition of a point that is not on the curve;
- a coordinate at or above the field modulus in any of these additions and doublings, or as
  the y-coordinate of an Edwards decompression;
- a uint256 modular multiplication whose quotient exceeds 256 bits, which needs both operands to
  exceed the modulus.

Such an execution fails in the enclave. Proving it fails too, except that the circuit proves
some calls with a coordinate at or above the modulus, all of which the executor refuses.

The fork does not refuse every such execution: the executor still completes others that the
circuit cannot prove. The known ones are of three kinds, none of which a correct Guest built with
the standard SP1 SDK makes:

- a syscall whose number or arguments the SDK's runtime and libraries never produce, such as a
  `HALT` with an exit code that does not fit in 32 bits;
- a jump or branch to an address that is not a multiple of 4;
- an `Fp` or `Fp2` operation on an operand at or above the modulus, which an element built
  without its library's checks can be.

## Composition across enclaves

A child need not run in the same enclave as its parent. A peer enclave can issue a Nitro **claim
document** binding its checked claim and the evidence time of its own dependencies. The parent
verifies that document and requires the peer to have the same enclave measurement.

This is an attested claim, not a child ZK proof. The final receipt carries the oldest peer issue
time across the composition. The security model says what the parent checks in a claim document
([peer enclaves](SECURITY.md#peer-enclaves)) and how a verifier bounds the age of that evidence
([expiry and revocation](SECURITY.md#8-expiry-revocation-and-updates)).

## Source map

| Mechanism | zkvm-tee implementation |
| --- | --- |
| RISC Zero program identity | [Program loader](../risc0/crates/exec/src/program.rs) |
| RISC Zero observations | [Executor](../risc0/crates/exec/src/execute.rs), [adapter](../risc0/crates/exec/src/adapter.rs) |
| RISC Zero closure | [Checks](../risc0/crates/core/src/check.rs), [engine](../risc0/crates/core/src/engine.rs) |
| SP1 program identity | [Parsing and core setup](../sp1/crates/exec/src/program.rs), [program](../sp1/crates/core/src/program.rs) |
| SP1 commitments | [Executor](../sp1/crates/exec/src/execute.rs), [adapter](../sp1/crates/exec/src/adapter.rs) |
| SP1 child statements | [Checks](../sp1/crates/core/src/check.rs), [engine](../sp1/crates/core/src/engine.rs) |
| Request validation and limits | [Shared validation](../crates/exec-commons/src/validation.rs), [ELF preflight](../crates/exec-commons/src/elf.rs) |
| Peer admission and signing | [Enclave runtime](../crates/enclave/src/lib.rs), [evidence policy](../crates/attest/src/policy.rs), [report data](../crates/types/src/report_data.rs) |
| Worker confinement | [Confinement](../crates/worker/src/confine.rs), [lifecycle](../crates/worker/src/lib.rs), [RISC Zero job](../risc0/crates/exec/src/worker.rs), [SP1 job](../sp1/crates/exec/src/worker.rs) |
| Enclave startup and transport | [Startup protections](../crates/coordinator/src/startup.rs), [transport](../crates/coordinator/src/nitro.rs) |
| Key sealing | [Key policy](../crates/kms/src/policy.rs), [provider](../crates/kms/src/provider.rs), [KMS client](../crates/kms/src/client.rs) |
| Registration and receipt verification | [Registry](../contracts/src/ZkvmTeeRegistry.sol), [receipt library](../contracts/src/libraries/ZkvmTeeReceipt.sol), [RISC Zero verification](../risc0/crates/risc0/src/verify.rs), [SP1 verification](../sp1/crates/sp1/src/verify.rs) |

The underlying RISC Zero mechanisms, which the fork does not change, are defined in its
[claim](https://github.com/risc0/risc0/blob/v3.1.0/risc0/zkvm/src/claim/receipt.rs),
[Guest composition API](https://github.com/risc0/risc0/blob/v3.1.0/risc0/zkvm/src/guest/env/verify.rs)
and [proof-side composition checks](https://github.com/risc0/risc0/blob/v3.1.0/risc0/zkvm/src/receipt/composite.rs).

The underlying SP1 mechanisms, which the fork does not change, are defined in its
[Guest output commitments](https://github.com/succinctlabs/sp1/blob/v6.10.0/crates/zkvm/entrypoint/src/syscalls/halt.rs),
[Guest composition wrapper](https://github.com/succinctlabs/sp1/blob/v6.10.0/crates/zkvm/entrypoint/src/syscalls/verify.rs),
[deferred-proof verification](https://github.com/succinctlabs/sp1/blob/v6.10.0/crates/recursion/circuit/src/machine/deferred.rs)
and [final commitment closure](https://github.com/succinctlabs/sp1/blob/v6.10.0/crates/recursion/circuit/src/machine/complete.rs).
The fork's executor records the commitments in its
[syscall handler](https://github.com/bluele/sp1/blob/8ee2bdc1904c7fd6af2eec1e2ec3c97a38f0640c/crates/core/executor/src/minimal/ecall.rs).
