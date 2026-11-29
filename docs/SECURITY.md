# Security model

zkvm-tee authenticates successful execution claims for supported RISC Zero and SP1 programs using
AWS Nitro Enclaves. A TEE receipt is a signature from an admitted enclave key. Interpreting it
as evidence of correct execution requires trust in Nitro and the measured implementation,
including its executor and worker. It is not a cryptographic proof of the worker's execution.
An application requires it together with a zkVM proof of the same statement:
[two-factor verification](#7-what-the-second-factor-adds).

[How zkvm-tee works](HOW_IT_WORKS.md) explains the execution mechanisms of both zkVMs and what
zkvm-tee uses in place of their proofs, and its [source map](HOW_IT_WORKS.md#source-map) links them
to the code. This document defines the guarantees, trust assumptions and application
responsibilities. Current measurements are in the [Nitro build documentation](../nitro/README.md).

## 1. The statement being authenticated

Each zkVM identifies a program and its public output differently:

| zkVM | Authenticated statement |
| --- | --- |
| RISC Zero | The canonical successful, unconditional claim `ReceiptClaim::ok(image_id, Pruned(SHA256(journal))).digest()` |
| SP1 | A successful execution's program verifying key and public-values digest, encoded as `keccak256(keccak256("zkvm-tee.sp1.claim.v1") \|\| programVKey \|\| SHA256(publicValues))` |

The RISC Zero claim has exit code `Halted(0)`, zero input digest, the canonical halted post-state,
and no remaining assumptions. Zero input digest does not mean that the Guest received no stdin,
arguments or environment variables. SP1 requires exit code 0 and uses the public statement
checked by its verifier: the program key and hash of public values.

The intended statement is the existence of a valid execution under the supported zkVM semantics.
It does not identify a private input or one physical execution. Different inputs can produce the
same public output; applications must commit and check any input binding they require.

| Evidence | What it establishes, under the trust assumptions below |
| --- | --- |
| TEE receipt and zkVM proof, both required: **two-factor verification** | Both factors authenticate the same public statement. A false claim is rejected if at least one factor remains sound for that claim, with the correct expected statement and verifier configuration |
| TEE receipt, the TEE factor | An admitted enclave key authenticated the claim and its oldest peer evidence time. Correct execution depends on the admitted software and TEE |
| Claim document | Nitro authenticated a binding to the claim and its oldest peer evidence time from an allowed measurement, using the same execution checks without the receipt-signing key |

Signature verification alone establishes authentication. Neither the signature nor a matching
claim digest establishes that the executor and proving constraints agree for all possible inputs
([executor and circuit agreement](#executor-and-circuit-agreement)).

## 2. Relationship to zkVM proofs

### Program identity and proof domains

A RISC Zero image ID identifies the Guest's initial machine state, including its kernel.
A proof control root identifies permitted proof and recursion programs. An SP1 program verifying
key identifies the program for proof verification. An enclave measurement identifies the enclave
software and boot environment. These identifiers have different purposes; a permitted measurement
does not cryptographically replace a proof control root or verification key.

RISC Zero's root-zero assumptions express self-composition under the parent's verification
domain, and nonzero roots identify other domains; zkvm-tee admits no arbitrary external proof
domain. SP1's deferred-proof commitment binds the ordered child statements, including repeated
children. [Section 4](#4-composition-and-keccak) says how zkvm-tee resolves these dependencies.

### What zkvm-tee substitutes

A zkVM proof establishes the public statement through that zkVM's constraints and proof verifier.
zkvm-tee executes the program in the enclave and checks the recorded result and its dependencies
before authenticating the statement. Its TEE path neither generates nor verifies a ZK proof,
including for child dependencies. It does not validate STARK control-ID inclusion or run recursion
proof verifiers; correct execution of the measured software is the replacement trust assumption.

The signed claim does not itself select the authentication mechanism or enclave measurement.
The relying party must select the verifier and evidence policy. The VM-specific mechanisms and
source references are in [RISC Zero](HOW_IT_WORKS.md#risc-zero) and [SP1](HOW_IT_WORKS.md#sp1).

### Executor and circuit agreement

The statement of [section 1](#1-the-statement-being-authenticated) is the existence of a valid
execution under the zkVM's semantics, and the zkVM's circuit is what defines a valid execution.
A TEE receipt therefore means that statement only if a valid execution exists for its claim. It
does when the enclave's executor completes only executions that the circuit can prove with the
same claim. Where the executor completes another, the enclave may sign a claim that no proof
backs, and under two-factor verification a proof-side defect alone would then be enough for that
claim to be accepted ([section 7](#7-what-the-second-factor-adds)).

Only this direction is needed. The executor may refuse an execution that the circuit could
prove: that costs availability, not soundness.

For RISC Zero, zkvm-tee aims at this. The enclave executes with a
[fork](HOW_IT_WORKS.md#the-risc-zero-fork) of a
[supported RISC Zero release](../README.md#supported-zkvm-releases). The fork's executor refuses
the executions that the release's circuit is known not to prove, and its circuits, control IDs
and verifier are the release's. The aim covers machine-mode code as well as user-mode code: zkvm-tee
does not rely on the kernel to keep a Guest out of machine mode.

For SP1, zkvm-tee aims at this under a premise: the Guest is correct and is built with the
standard SDK of a [supported SP1 release](../README.md#supported-zkvm-releases), that is, its
toolchain, its runtime and libraries, and the crates that SP1 patches for that release. The
enclave executes with a [fork](HOW_IT_WORKS.md#the-sp1-fork) of that release. The fork's executor
refuses the executions that such a Guest can make with a requester's input and that SP1's
circuit is known not to prove; its verifying keys are the release's, and its circuits and
verifier are those that the release proves with.

The premise is needed because the fork's executor still completes some executions that the
circuit cannot prove. Each known one needs the Guest to issue a syscall that the SDK's runtime
and libraries do not, to jump to an address that is not a multiple of 4, or to operate on a field
element built without its library's checks
([agreement with SP1's proofs](HOW_IT_WORKS.md#agreement-with-sp1s-proofs)). A correct Guest
built with that SDK does none of these; other releases are outside this analysis. The enclave
does not check the premise: for a Guest outside it, a TEE receipt does not carry the meaning
above, and the application that chooses the Guest is responsible for the premise
([section 9](#9-application-responsibilities-and-limits)).

It is a goal, not a proven property. Finite tests support it: zkvm-tee's
[differential tests](DEVELOPMENT.md#differential-tests) against real proofs, and each fork's
tests of its executor. RISC Zero's fork tests its executor against the circuit. SP1's tests its
executor's refusals, which zkvm-tee's differential tests do not reach. The tests do not cover every
instruction sequence, call combination or input.

## 3. Checks before signing

Both engines validate a request DAG, derive program identity inside the enclave, execute children
before parents and check each node before using its result. The root must reach every supplied
node, program and peer. Bounds apply to request structure, loaded images and execution resources.
RISC Zero rejects repeated child references; SP1 preserves the order and repetition required by
its deferred-proof commitment.

The engine's checks establish these conditions on the executor's observations:

| Condition | RISC Zero | SP1 |
| --- | --- | --- |
| Program identity | The recorded pre-state matches the image ID computed from the loaded program | The statement uses the verifying key derived from the loaded ELF |
| Successful completion | `Halted(0)` and the canonical `ok` claim fields | Exit code 0 |
| Public output | The final halt commitment matches the captured journal and declared assumptions | All public-values digest words are present, consistent and in range; the digest matches SHA-256 of the captured bytes |
| Dependencies | Declared and matched assumptions agree, including their control roots; remaining assumptions are backed by direct children | All deferred-proof digest words are present, consistent and in range; the digest matches the ordered child statements |

Only a resolved root claim can be signed or placed in a claim document. The shared runtime
signs what the selected zkVM engine returns. These are consistency and dependency checks;
they do not independently establish the worker's instruction trace.

## 4. Composition and keccak

### Local children

A child result becomes available to its parent only after that child passes its checks.
RISC Zero closes supported assumptions with direct child claims; SP1 checks the commitment to
the direct child statements in order. A child with a different program or public output cannot
satisfy the expected dependency, assuming the hashes remain secure. A supplied DAG edge alone
is not evidence that the Guest depended on that child; the Guest must commit its dependencies.

### Accelerated keccak

RISC Zero's worker computes the supported keccak permutations and their transcript claims, and
combines batches under the fixed keccak and union/MMR control roots. Only matching claims and
roots are resolved this way. An arbitrary claim cannot be closed merely by naming a known root;
a root-zero lookup that matches a different root is rejected.

Keccak computation, transcript construction, MMR logic and session processing are trusted worker
code. The coordinator does not repeat that computation independently. See the
[execution mechanism](HOW_IT_WORKS.md#risc-zero) and RISC Zero's
[session logic](https://github.com/risc0/risc0/blob/v3.1.0/risc0/zkvm/src/host/server/session.rs).

### Peer enclaves

A peer supplies an NSM claim document, not its receipt-signing key's signature. The receiving
enclave checks the platform signature and certificate chain, issue time against trusted platform
time, and binding to the claim and inherited peer time. SP1 additionally checks that the peer's
program key and public-values digest produce the attested claim. Peers must have the same
measurement as the receiving enclave; a registry permitting several measurements does not
permit composition between them.

The enclave imposes no application age limit on peer documents. Each result carries the oldest
issue time of its peers, including inherited dependencies. The final verifier applies its
freshness policy to that time. Another aggregation layer does not refresh old evidence.

A leaked receipt-signing key alone cannot forge an NSM claim document. Compromise of execution
or of the document-issuing path can still produce a genuine NSM document for a false claim.
Peer authentication does not remove the software trust assumptions.

## 5. Attestation, registration, and receipt acceptance

### Enclave identity and keys

Nitro PCR0–2 identify the enclave image, kernel/bootstrap and application. zkvm-tee hashes those
PCRs with a platform domain tag. A reproducible [EIF build](../nitro/README.md) connects reviewed
source and dependencies to the measurement a relying party permits. A matching measurement
establishes identity, not software correctness or freedom from runtime compromise.

After initialization, the enclave generates a receipt-signing key or restores a sealed key with
its original generation document. The Nitro key document binds the key's address to the
measurement: its report data is the document's kind followed by the 20-byte address. The kind is
`0x01` for a key that never leaves its enclave and `0x02` for a key the enclave sealed
with a KMS data key at generation (`kms_sealed`). Restoration checks the
key/document binding, that the document is a sealed key's, and the enclave's own measurement.

[KMS sealing](NITRO.md#seal-a-signing-key-with-kms) is designed to leave the host and the AWS
account untrusted: the enclave seals a new key only under a KMS key that it creates itself,
giving it in the creating call a policy that releases a data key only for an enclave attested
with its own PCR0–2 and denies every change to itself. The KMS key has no earlier policy, grant
or data key, so that policy lets a principal of the account keep a sealed key from being
restored, and gives it no way to open one.

### Registration

A registry authenticates a key document and checks its permitted measurement, report-data kind,
signer address, issue time, expiry, revocation and prior registration; a registry deployed to
register no sealed key refuses a sealed key's document. It stores the measurement with the key
and rechecks that measurement's permission whenever a receipt is verified.

`ZkvmTeeTrustedRegistrarRegistry` trusts accounts with `REGISTRAR_ROLE` to verify the document's
signature and certificate chain under the AWS Nitro root offchain before submitting it.
`ZkvmTeeNitroValidatorRegistry` accepts submissions from anyone and authenticates the document
onchain through the Nitro validator and its certificate manager.
See [Registration](../contracts/README.md#registration).

They also judge the certificates at different times. The Rust Nitro verifier, which the registrar
and the CLI use, authenticates them at the document's issue time, so a document remains
cryptographically verifiable after its certificates expire. Compromise of an attestation
signing credential can affect documents claiming issue times within that credential's validity.
The Nitro validator's certificate manager judges them at the block's time, so a key registers
there only while its document's certificates are valid. Either registry then checks the
document's issue time against the block's time and the key lifetime. Freshness and revocation
policy remain necessary.

### Receipt acceptance

Both zkVMs use this receipt message and seal, with their respective claim digest `c`:

```text
peers   = oldest_peer_evidence_ms64
message = keccak256(keccak256("zkvm-tee.receipt.v1") || c || peers)
seal    = 0x08a691e6 || peers || r32 || s32 || v8 || zk_proof
```

The enclave returns the signed receipt, and the CLI prints it as the TEE seal, the part up to
`v8`; `zk_proof` is the zkVM proof of the same statement, as its ZK verifier takes it
([integration](../contracts/README.md#integrate-receipt-verification)). The time is big-endian
Unix milliseconds, `u64::MAX` without peer dependencies. Signatures are secp256k1 ECDSA with low-S
and `v` in `{27, 28}`. A verifier requires an active registered key and fresh peer evidence.

RISC Zero's `verify` reconstructs the claim from the expected image ID and journal digest.
Its `verifyIntegrity` instead authenticates a supplied claim digest; the caller must establish
that it is the intended statement. SP1's `verifyProof` reconstructs the claim from the expected
program verifying key and public values. Each verifier also asks its fixed ZK verifier, `INNER`,
to verify `zk_proof` for the same public statement; SP1's Groth16 verifier binds 253 bits of the
public-values digest ([program and public values](HOW_IT_WORKS.md#program-and-public-values)).
The ZK verifier must be the Groth16 verifier configured to verify the proofs of the
enclaves' [zkVM release](../README.md#supported-zkvm-releases): SP1's `SP1VerifierGroth16`, not an
`SP1VerifierGateway`, and RISC Zero's `RiscZeroGroth16Verifier`, not a `RiscZeroVerifierRouter`.
RISC Zero's Groth16 verifiers before 3.1.0 accept forged proofs of arbitrary claims
([GHSA-g6qg-9j8p-7j87](https://github.com/risc0/risc0/security/advisories/GHSA-g6qg-9j8p-7j87)).

Use a registry per zkVM, with only the intended measurements of enclaves whose executor is made
to agree with the circuit that its verifiers' `INNER` verifies
([executor and circuit agreement](#executor-and-circuit-agreement)); the registry checks neither
the zkVM nor the circuit. A registry trusts every image it
permits: a compromised key that signs arbitrary digests can forge receipts for every verifier
using that registry. Sharing a registry expands each verifier's trusted software even though the
zkVMs have different claim encodings and honest enclaves sign only their own zkVM's claims.

Offchain verification admits signers or claim documents under the caller's own policy. It checks
that an admitted signer's measurement is still allowed, but does not query onchain pause,
revocation or measurement state. Use the deployed verifier when its current verdict is required.
The zkVM-specific receipt helpers recompute the claim from the expected program and public output;
the generic `zkvm-tee-attest` functions take a claim digest supplied by their caller. The
[contract guide](../contracts/README.md) explains the verifiers and application integration.

## 6. Trust assumptions and the worker boundary

The TEE component's trusted computing base includes:

- Nitro isolation, the NSM, AWS attestation PKI and platform time, including the hardware and
  firmware assumptions underlying that isolation.
- For a sealed key, which a registry may refuse: AWS KMS, to enforce the policy that the enclave
  gave the key's KMS key and to leave it in place, as AWS can restore an account's access to a
  KMS key that the account cannot manage; and Amazon's TLS certificate authorities, by which an
  enclave authenticates KMS through its host's relay.
- Every permitted enclave image: its OS, runtime, executor/worker, program loading, commitments
  and dependency processing, coordinator, evidence verification and key handling.
- Cryptographic primitives, source and build integrity, and the mapping from reviewed source
  to permitted measurements.
- The registry/verifier contracts and configuration, policy role, registrar authentication where
  used, and the Nitro validator and certificate manager's administration where used.
- Chain consensus and time for onchain verification. Offchain callers supply trusted policy and
  time.

The host, Guest programs, inputs, network messages, unadmitted peers and permissionless
registration submitters may be malicious. Hosts can choose programs and inputs, replay or
reorder requests and withhold service. A trusted role deliberately admitting arbitrary code or
unauthenticated documents violates this model.

On Nitro, each execution runs in a separate worker with resource limits and seccomp restrictions.
The worker holds no receipt-signing key and is separated from the coordinator and other executions.
This limits the consequences of a Guest escape, but does not authenticate a compromised worker's
reported computation.

**The worker is trusted for execution soundness in the TEE factor.** For a program whose successful
executions always output `2`, a compromised worker could report success and consistent commitments
for output `3`. The coordinator cannot independently establish which execution occurred. It can
be induced to sign the false claim and obtain a genuine NSM claim document for it.
Key isolation does not prevent this use of the coordinator as a signing path. Under two-factor
verification, a sound ZK factor rejects the false claim.

The production coordinator disables core dumping before obtaining secrets and fails startup if
that protection cannot be applied. Its panic hook emits only `enclave panic`; ordinary logs and
errors are not redacted. These controls do not protect against arbitrary coordinator/OS compromise
and do not guarantee availability.

## 7. What the second factor adds

The ZK factor relies on the proof system's cryptographic assumptions, execution constraints,
recursion and verifier correctness, trusted proof parameters and any applicable setup assumptions.
These differ from the TEE execution assumptions. If a prover merely emits an invalid proof,
a correct ZK verifier already rejects it. The second factor's protection concerns failures that
allow acceptance of a false public statement.

For example, if a proof-side defect permits a proof of output `3` for a program that always
outputs `2`, a correct TEE execution authenticates only output `2`. The two artifacts are not of
the same statement, so two-factor verification rejects them. Conversely, a sound ZK factor can
reject a false claim authenticated through a compromised executor or leaked signing key.

This also applies to dependencies: zkvm-tee requires each child statement to be backed by checked
execution or an admitted peer document, not a supplied child ZK proof. It need not detect a
particular recursion bug to refuse authentication of the false statement that bug permits.

The TEE factor does not inspect the proof bytes. A faulty ZK verifier may accept an invalid proof
object of a **true** public statement, which two-factor verification can accept with a valid TEE
receipt. The fallback guarantee concerns public-statement soundness, not detection of every
invalid proof object or proof-generation error.

| Failure | Two-factor verification, correctly enforced |
| --- | --- |
| Proof-only constraint, recursion or verifier defect admitting a false statement | The TEE factor blocks acceptance: correct execution does not authenticate that false statement |
| Executor/worker compromise or a leaked receipt-signing key | The TEE factor may authenticate false claims; a sound ZK factor blocks them |
| Incorrect measurement admission or attestation authentication | The TEE trust assumption fails; a sound ZK factor still blocks false statements |
| Wrong Guest logic or expected statement | Both factors may accept |
| A shared hash, encoding or semantic defect | No independence guarantee against a common cause |

The first row asks more of the TEE factor than an enclave that is not compromised: it holds for
a false statement only if the executor completes no execution that states it, as every such
execution is one the circuit cannot prove
([executor and circuit agreement](#executor-and-circuit-agreement)).

This requires correct configuration of the registry and of the fixed ZK verifier, and a zkvm-tee
verifier that the application calls directly ([verifiers](../contracts/README.md#verifiers)).
Both factors share the Guest, public-statement encoding, hashes and parts of the zkVM
implementation; the guarantee does not imply statistically independent failures or two separate
vulnerabilities.

## 8. Expiry, revocation, and updates

The key lifetime parameter is `k = maxAgeMs`:

```text
expiry = issued_at_ms + k        (saturating)
```

`k = type(uint64).max` means no expiry, and a registry refuses `k = 0`, under which every key would
expire as it registers. `k` can outlive the attestation certificates, allowing continued use of a
sealed key. Expiry bounds how long a key that leaked without being noticed stays usable: without
it, such a key counts until it is revoked, its measurement is disallowed or the registry is paused.
A signer's expiry is fixed at registration; peer evidence uses the current `k` at verification.
Registration in a Nitro-validator registry requires the document's certificates to be valid at
the block's time. Registry expiry is exclusive and uses Unix milliseconds:
`block.timestamp * 1000 < expiry` must hold.

Restoration keeps the original generation document. Restarting or submitting another document
for a registered key does not renew its issue time or registry expiry.

The registry requires that it is unpaused, the signer's measurement remains allowed, the key is
unrevoked and unexpired, and its peer evidence satisfies the current expiry rule. Each control,
the role that holds it and its effect are in
[registry policy](../contracts/README.md#registry-policy). For this model:

- The controls apply at verification, whenever the receipt was signed. Pausing, or disallowing a
  measurement, rejects receipts signed before the change; unpausing, or allowing the measurement
  again, lets them pass again. Only key revocation is permanent, so revoke the keys that must
  stay stopped before resuming acceptance.
- Certificate revocation in `CertManager` does not automatically deactivate keys already registered
  in the registry. Registry revocation, measurement policy or pause controls must stop those keys.
- Revoking a receipt-signing key does not revoke NSM peer claim documents. Peer admission does not
  consult the registry. A document may still be used subject to the receiving enclave's policy
  and the final verifier's peer-evidence expiry. Because peers must share the parent's measurement,
  disallowing that measurement blocks every such parent's key at final onchain verification.
- A new measurement cannot compose with peers of the old one. Retiring old enclave instances is
  an operational action separate from disallowing their measurement.

Registry changes do not update independent offchain policies or undo application state already
accepted. These controls bound admission and evidence lifetime; a receipt contains no trusted
time for its particular Guest execution. They do not establish that application inputs are fresh.

## 9. Application responsibilities and limits

Applications must choose the expected program (RISC Zero image ID or SP1 program verifying key),
interpret its public output and choose the accepted measurement/policy. Executing a host-selected
program does not establish that it is appropriate for the application. An SP1 program must also
meet the premise of [executor and circuit agreement](#executor-and-circuit-agreement), which
zkvm-tee does not check.

An execution receipt does not supply:

- **Business correctness or input authenticity.** A correctly executed Guest can contain a
  logic bug or consume unauthenticated data. Both factors can attest to that execution.
- **Replay prevention or application freshness.** The statement is not intrinsically bound to a
  chain, contract, user, action, nonce or deadline. Commit needed bindings in the public output
  and enforce them in the application, including nonce consumption.
- **Private-input identity or a shared execution trace.** Different inputs can produce the same
  output. Bind inputs explicitly when needed. Two-factor verification does not require one
  physical execution.
- **Authentication of every response field.** The signature binds the root claim and peer time,
  not node reports, cycle counts, stdout/stderr or the request DAG itself.
- **Input confidentiality from the submitting host, or zero knowledge from a TEE signature.**
  The host handles inputs and sees ordinary protocol traffic. There is no general confidential
  input channel or guarantee of eliminating side channels.
- **Availability.** Hosts can deny service. Per-request and per-worker limits provide no overall
  enclave memory bound. The host sizes the enclave and concurrency and may give each worker a
  data limit; see [worker memory](NITRO.md#worker-memory).
- **Universal executor/circuit equivalence.** zkvm-tee aims at one direction of it, for RISC Zero
  with any Guest and for SP1 with a correct Guest built with the standard SDK of the enclave's
  release, and tests do not prove that
  ([executor and circuit agreement](#executor-and-circuit-agreement)).
- **A history of ZK proof generation.** A receipt does not establish that any proof was
  generated or verified under particular proof parameters.

RISC Zero accepts Guests packaged with the v1compat kernel of the enclave's release, and canonical
`ok` claims with zero input digest.
Other kernels, host-answered `env::send_recv_slice` callbacks and arbitrary external proof domains
are unsupported. A Guest that makes the Poseidon2 ecall needs the fork to be proven, and so may
one that makes the bigint2 ecall with a blob of its own
([calls that prove only with the fork](HOW_IT_WORKS.md#calls-that-prove-only-with-the-fork)). SP1
accepts successful executions with SHA-256 public values. Its `enable_untrusted_programs`
executor mode, hooks that a host registers, and the syscalls that the enclave's release does not
implement ([program and public values](HOW_IT_WORKS.md#program-and-public-values)) are
unsupported; the first is an SP1 execution mode, not an assumption that host-provided Guests are
benign. For either zkVM, supported requests need not cover every prover API or program. See
[execution scope](HOW_IT_WORKS.md).

Simulation has a public attestation signing key, and anyone can forge its documents. Debug Nitro
enclaves have zero PCRs and do not identify a particular protected implementation. Production
policy must permit reviewed images under the AWS Nitro root. Selecting simulation or debug
measurements changes that trust policy; it does not provide production assurance. The CLI selects
the simulation root only when `--simulation` requests it.

## 10. Verification evidence

The tests cover execution checks, adversarial Guests, Nitro document fixtures, worker confinement
and Rust/Solidity parity, and the [differential tests](DEVELOPMENT.md#differential-tests) compare
the TEE-side statements of both zkVMs with real proofs; the
[development guide](DEVELOPMENT.md#checks) says how to run them. Simulated or in-process
execution does not test hardware isolation, and successful tests are not a formal soundness
proof or complete vulnerability audit.

- [RISC Zero execution tests](../risc0/crates/exec/tests/engine.rs) and [differential tests](../risc0/crates/difftest/src/edge.rs).
- [SP1 execution tests](../sp1/crates/exec/tests/engine.rs) and [differential tests](../sp1/crates/difftest/src/main.rs).
- [Registry/verifier parity](../contracts/integration/tests/onchain.rs) and [Nitro-validator tests](../contracts/integration/tests/nitro_validator.rs).
