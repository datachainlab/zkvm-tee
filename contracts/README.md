# zkvm-tee contracts

These contracts register AWS Nitro enclave signing keys and verify zkvm-tee execution receipts
onchain, together with a zkVM proof of the same public claim: two-factor verification. See the
[project overview](../README.md) and [security model](../docs/SECURITY.md) for the execution
guarantees and their limits, and the [development guide](../docs/DEVELOPMENT.md#checks) for
builds and tests.

zkvm-tee is unreleased and has not been independently audited.

## Verifiers

| zkVM | zkvm-tee verifier | Interface |
| --- | --- | --- |
| RISC Zero | [Risc0ZkvmTeeVerifier](src/Risc0ZkvmTeeVerifier.sol) | `IRiscZeroVerifier` |
| SP1 | [Sp1ZkvmTeeVerifier](src/Sp1ZkvmTeeVerifier.sol) | `ISP1Verifier` |

Each zkvm-tee verifier requires a TEE receipt and a zkVM proof of the same claim. The receipt is a
signature from an active registered key; the correctness of the execution it authenticates
depends on Nitro, the permitted enclave software including its executor, and registry policy.
The verifier's ZK verifier, the fixed `INNER`, checks the proof. A false claim is rejected if at
least one factor remains sound for that claim. Acceptance does not establish that both factors
used identical private inputs or execution traces.

Call the zkvm-tee verifier directly, not through a `RiscZeroVerifierRouter`: a router picks the
verifier by the seal's selector, which the submitter chooses, and a router that also routes to
RISC Zero's verifier accepts a bare proof. `INNER` must be a trusted, fixed ZK verifier for the
appropriate circuit, not a router or gateway, whose routes can change. `REGISTRY` and `INNER` are
immutable addresses; the constructors do not check that those addresses identify appropriate
contracts. See [deployment](#deploy-a-registry-and-its-verifier) before deploying.

## Integrate receipt verification

The application must select the verifier address and expected program identifier. Do not take
these from the receipt submitter without checking them against the application's policy.
Pass the exact output bytes that the application will decode and use.

For RISC Zero, `verify` authenticates the canonical successful claim for an image ID and journal
digest:

```solidity
IRiscZeroVerifier(VERIFIER).verify(seal, IMAGE_ID, sha256(journal));
```

For SP1, `verifyProof` authenticates a program verifying key and public values:

```solidity
ISP1Verifier(VERIFIER).verifyProof(PROGRAM_VKEY, publicValues, proofBytes);
```

Both calls return no value on success and revert on failure. Perform the application's state
changes only after successful verification.

`seal` or `proofBytes` is the receipt's TEE seal followed by the zkVM proof that the verifier's
ZK verifier takes. The [receipt format](../docs/SECURITY.md#receipt-acceptance) specifies the
encoding. For RISC Zero, the proof is a Groth16 receipt's seal behind the 4-byte selector of the
Groth16 verifier, as `encode_seal` of risc0-ethereum's `risc0-ethereum-contracts` crate writes it;
the SDK's `Groth16Receipt` seal alone lacks the selector. For SP1, it is the Groth16 proof's
`bytes()`, which already begin with the first 4 bytes of the verifier's `VERIFIER_HASH`.

RISC Zero's `verifyIntegrity` accepts a supplied `claimDigest`. It does not check that this is
the program and output your application intended; callers using it must establish that binding.
Similarly, the registry's `isActive` is a policy check, not receipt signature verification.

## Replay and freshness

A valid receipt can be submitted by anyone and reused. It does not intrinsically bind a chain,
application, recipient, nonce or deadline. A valid execution also does not establish that the
Guest's input data was authentic or recent.

Have the Guest commit the required bindings in its public output, and check them in the consuming
contract. For example, inside a RISC Zero application, with an application-owned `verifier` and
`IMAGE_ID`, and a `used` nonce mapping:

```solidity
// The Guest committed abi.encode(chainId, app, nonce, deadline, action).
verifier.verify(seal, IMAGE_ID, sha256(journal));
(uint256 chainId, address app, uint256 nonce, uint64 deadline, bytes memory action) =
    abi.decode(journal, (uint256, address, uint256, uint64, bytes));
require(chainId == block.chainid && app == address(this), "wrong destination");
require(block.timestamp <= deadline, "expired");
require(!used[nonce], "already used");
used[nonce] = true;
// Validate and apply the authenticated action.
```

The example's `deadline` is in Unix seconds, matching `block.timestamp`. SP1 applications apply
the same checks to their verified `publicValues`. Bind the recipient or authorized caller too
when the action requires it; do not assume that the transaction sender is identified by the
receipt. Consume the nonce before making external calls.

`maxAgeMs` limits signing-key and peer-evidence lifetimes. It is not an execution timestamp,
input-freshness check or replay guard.

## Registration

A registry admits an enclave key using the generation document saved by
`zkvm-tee nitro init --document`. Registration authenticates the document and checks its
measurement, the signer its report data names, and its lifetime. The two concrete registries
differ in how they authenticate it. A deployment chooses one with `--scheme`, and it cannot be
changed on that registry:

| Registry | `--scheme` | Who can register | Authentication and trust |
| --- | --- | --- | --- |
| [ZkvmTeeRegistrarRegistry](src/ZkvmTeeRegistrarRegistry.sol) | `registrar` (default) | A caller with `REGISTRAR_ROLE` | The registrar verifies the document and certificate chain under the AWS Nitro root at the document's issue time. The contract trusts that verification. |
| [ZkvmTeeNitroValidatorRegistry](src/ZkvmTeeNitroValidatorRegistry.sol) | `nitro-validator` | Anyone | `NitroValidator` and `CertManager` verify the document onchain. The validator contracts and certificate manager's administration are trusted. Certificates must still be valid when registering. |

[ZkvmTeeRegistry](src/ZkvmTeeRegistry.sol) is their abstract base. Both expose
`register(bytes document, bytes proof) returns (address signer)`; the proof encoding depends on
the chosen registry.

A generation document says whether the enclave encrypted its signing key with a KMS data key.
A registry accepts such a key only if its immutable `ACCEPTS_KMS_SEALED_KEYS` setting is true.
See [how KMS sealing works](../docs/NITRO.md#seal-a-signing-key-with-kms) and the
[trust assumptions](../docs/SECURITY.md#6-trust-assumptions-and-the-worker-boundary).

A signing key registers once. Re-registering it, including with the same document, reverts.
Restoring a sealed key preserves its original generation document and does not renew its
registration or expiry. Keep the generation document for registration on each target chain.

## Registry policy

A receipt is accepted only while the registry is unpaused, its signer is registered, unrevoked
and unexpired, the signer's measurement is allowed, and its peer evidence satisfies the current
lifetime policy. Verification uses the registry state at the time of the call; earlier successful
verification does not guarantee later acceptance.

Use a registry for each zkVM, and allow in it only the intended images of a
[supported release](../README.md#supported-zkvm-releases) whose circuit the verifier's `INNER`
verifies: the registry enforces neither the zkVM nor the circuit, and it trusts every image it
permits ([receipt acceptance](../docs/SECURITY.md#receipt-acceptance)). Production policy must
identify reviewed images under the AWS Nitro root; simulation evidence and zero-PCR debug
enclaves are for development only.

### Roles

| Role | Authority |
| --- | --- |
| `DEFAULT_ADMIN_ROLE` | Grant and revoke roles |
| `POLICY_ROLE` | Allow/disallow measurements, set `maxAgeMs`, and unpause |
| `REGISTRAR_ROLE` | Register keys in the registrar registry |
| `REVOKER_ROLE` | Permanently revoke signing keys, including unregistered keys |
| `PAUSER_ROLE` | Pause registration and receipt acceptance |

These roles are part of the application's trust model. A registry's constructor grants only
`DEFAULT_ADMIN_ROLE` to its `admin`. `zkvm-tee ethereum deploy` grants the sender every registry
role (admin, policy, pauser, revoker, and registrar when that scheme applies) and, if it creates
a `CertManager`, makes the sender its owner and revoker. The registry does not manage those two:
change them through that contract's `transferOwnership` and `setRevoker`.

Use `grant-role` and `revoke-role` to assign `admin`, `policy`, `pauser`, `revoker` and, where
applicable, `registrar` to the intended accounts. Each reads the role back and fails unless the
account holds it, or no longer does. Hand over administration before the deployer gives up its
roles, and give up the admin role last:

```sh
zkvm-tee ethereum grant-role --rpc-url "$RPC_URL" --registry "$REGISTRY" admin "$ADMIN"
zkvm-tee ethereum grant-role --rpc-url "$RPC_URL" --registry "$REGISTRY" policy "$POLICY_ACCOUNT"
zkvm-tee ethereum revoke-role --rpc-url "$RPC_URL" --registry "$REGISTRY" policy "$DEPLOYER"
zkvm-tee ethereum revoke-role --rpc-url "$RPC_URL" --registry "$REGISTRY" admin "$DEPLOYER"
```

Move `pauser`, `revoker` and `registrar` the same way, before the last command.

### Expiry and policy changes

A key's expiry is fixed at registration: its document's issue time plus `maxAgeMs`. A `maxAgeMs`
of `type(uint64).max` means no expiry, and a registry refuses zero. Peer evidence is checked by the
same rule against the current `maxAgeMs` at each verification, from its oldest issue time. The
security model gives [the exact rule](../docs/SECURITY.md#8-expiry-revocation-and-updates).

| Change | `zkvm-tee ethereum` command | Effect |
| --- | --- | --- |
| Pause | `pause --registry ADDRESS` | Stops registration and rejects all receipts; policy changes and revocation remain available |
| Unpause | `unpause --registry ADDRESS` | Restores acceptance for unexpired, unrevoked keys of allowed measurements; requires the policy role |
| Disallow a measurement | `disallow-measurement --registry ADDRESS MEASUREMENT` | Stops new registrations and rejects receipts from all its keys, including previously signed receipts |
| Allow it again | `allow-measurement` ([below](#allow-an-enclave-image-and-register-its-key)) | Restores eligible keys without renewing their expiry; previously signed receipts may pass again |
| Revoke a key | `revoke --registry ADDRESS SIGNER` | Permanently prevents its use and registration, also of a key not registered yet; unpause or reallow cannot restore it |
| Change `maxAgeMs` | `set-max-age --registry ADDRESS MILLISECONDS`, or `--no-key-expiry` instead of the milliseconds | Applies to new key registrations and immediately to peer evidence; existing key expiries remain unchanged |

The commands also take `--rpc-url`. Each checks that `--registry` answers as a registry before
it sends its transaction, and fails unless the registry's state shows the change afterwards. A
registry can stand at the same address on several chains, as when one key deployed both: pass
`--chain-id` in production scripts, so that a command refuses an endpoint of another chain and
signs its transactions for the chain named.
`signer --registry ADDRESS SIGNER` reads a key's measurement, expiry, revocation and current
activity, without peer dependencies.

Use key revocation when a key must never return to service. These controls change future
verification results; they do not undo state changes an application has already accepted. Nor do
they reach everything: revoking a certificate in `CertManager` does not deactivate a key already
registered, and revoking a signing key does not revoke NSM peer claim documents
([expiry, revocation and updates](../docs/SECURITY.md#8-expiry-revocation-and-updates)).

The `signers(address)` getter returns `(bytes32 measurement, uint64 expiresAtMs, bool revoked)`.
`SignerRegistered` includes the submitted generation document; `MeasurementAllowed` includes the
permitted PCRs for comparison with the [published enclave measurements](../nitro/README.md#current-measurements).

## Deploy and operate

Before deploying, choose the registry's administrators and the images it will allow against the
[registration](#registration) trust model and the [registry policy](#registry-policy).

### Prepare the CLI

Run this from the repository root to install the contract commands:

```sh
cargo install --locked --path cli --no-default-features --features ethereum
```

The default CLI build also includes these commands. See [CLI build profiles](../docs/DEVELOPMENT.md#cli-build-profiles)
for other combinations. Set `ZKVM_TEE_PRIVATE_KEY` or `ZKVM_TEE_MNEMONIC` for the account sending
transactions. `RPC_URL` and the address, digest and byte variables below stand for values from
your deployment. Transactions wait for `--required-confirmations`, which defaults to one.

### Deploy a registry and its verifier

Each deployment selects one zkVM and creates a registry for its zkvm-tee verifier
([registry policy](#registry-policy)), with the [registration](#registration) scheme of
`--scheme`. The zkvm-tee verifier uses the zkVM's ZK verifier that `--zk-verifier` names.

For RISC Zero, the ZK verifier is `RiscZeroGroth16Verifier` 3.1.0 (selector `0xe71e6620`), the
Groth16 verifier of the pinned RISC Zero release. Earlier Groth16 verifiers accept forged proofs
of arbitrary claims
([GHSA-mm6c-35cm-g4x2](https://github.com/risc0/risc0-ethereum/security/advisories/GHSA-mm6c-35cm-g4x2)),
and `INNER` cannot be changed after deployment:

```sh
zkvm-tee ethereum deploy --rpc-url "$RPC_URL" --zkvm risc0 \
  --zk-verifier "$RISC0_ZK_VERIFIER" --json
```

For SP1, it is `SP1VerifierGroth16` v6.1.0 (selector `0x4388a21c`), the Groth16 verifier of the
circuit that the pinned SP1 release, v6.10.0, proves with:

```sh
zkvm-tee ethereum deploy --rpc-url "$RPC_URL" --zkvm sp1 \
  --zk-verifier "$SP1_ZK_VERIFIER" --json
```

The JSON output lists the registry (`registry`), the verifier applications call
(`zkvm_tee_verifier`), and its ZK verifier (`zk_verifier`). The `accept_kms_sealed_keys`
field says whether the registry accepts KMS-sealed signing keys.

Inspect the addresses and implementations of a deployed verifier's `REGISTRY` and `INNER`
before integrating it ([verifiers](#verifiers)). The CLI checks RISC Zero's
`SELECTOR()` against that of the enclave's RISC Zero release (`0xe71e6620`), and SP1's
`VERIFIER_HASH()` and `VK_ROOT()` against those of the enclave's SP1 release
(`0x4388a21c687fdd5f218d7e3d13190cac4c5355818d3605fd5fb811df468ee696` and
`0x002f850ee998974d6cc00e50cd0814b098c05bfade466d28573240d057f25352`); this catches
configuration mistakes, but does not authenticate a contract that deliberately returns those
values.

To use onchain Nitro validation, add `--scheme nitro-validator`:

```sh
zkvm-tee ethereum deploy --rpc-url "$RPC_URL" --zkvm risc0 --scheme nitro-validator \
  --zk-verifier "$RISC0_ZK_VERIFIER" --json
```

This also deploys `P384Verifier`, `CertManager` and `NitroValidator`. To reuse an existing
validator, add `--nitro-validator ADDRESS` after reviewing it and its certificate manager's
administration. The same scheme option is available for SP1.

The sender receives the roles of the registry ([roles](#roles)). Set `--max-age-ms` to the
intended evidence lifetime ([expiry and policy changes](#expiry-and-policy-changes)): its
default is `2592000000` (30 days). `--no-key-expiry`, instead of `--max-age-ms`, deploys a registry
whose keys never expire, and only revocation, the measurement policy or a pause stops them.
`--no-kms-sealed-keys` deploys a registry that rejects [KMS-sealed keys](#registration).
This choice is fixed at deployment.

### Allow an enclave image and register its key

Obtain the image's PCRs from an independently reviewed build and compare them with the
[published measurements](../nitro/README.md#current-measurements). A host-supplied
`describe-eif.json` alone does not establish that an image is trusted.

Using an account with `POLICY_ROLE`:

```sh
zkvm-tee ethereum allow-measurement --rpc-url "$RPC_URL" --registry "$REGISTRY" \
  --eif describe-eif.json
```

`--document generation.cbor` can instead read the PCRs from an authenticated generation
document. Authentication establishes which image produced the document; the policy role still
decides whether that image is suitable.

Keep the generation document returned by `zkvm-tee nitro init --document generation.cbor`.
The [Nitro operations guide](../docs/NITRO.md#start-and-admit-an-enclave) explains how to obtain
it. Register that document using the registry's scheme:

```sh
zkvm-tee ethereum register --rpc-url "$RPC_URL" --registry "$REGISTRY" generation.cbor
```

The default registrar scheme requires `REGISTRAR_ROLE`. The CLI verifies the document under
the AWS Nitro root at its issue time and submits it with an empty proof. A registrar that calls
[`ZkvmTeeRegistrarRegistry.register`](src/ZkvmTeeRegistrarRegistry.sol) directly must verify the
document's signature and certificate chain under that root at that time itself, and pass an
empty proof: to authenticate the document, the contract checks only `REGISTRAR_ROLE` and the
empty proof, and trusts the registrar.

For a Nitro-validator registry, any sender may use:

```sh
zkvm-tee ethereum register --rpc-url "$RPC_URL" --registry "$REGISTRY" \
  --scheme nitro-validator generation.cbor
```

The CLI caches missing CA certificates and the leaf in separate transactions, then registers
the key with the document signature's hint bytes as the proof. Direct calls to
[`ZkvmTeeNitroValidatorRegistry.register`](src/ZkvmTeeNitroValidatorRegistry.sol) pass those hint
bytes unchanged. The CLI computes the P-384 hints locally; the validator checks them onchain.
Registration must finish while the certificate chain is valid at the current block time,
normally within the leaf certificate's roughly three-hour lifetime. This applies separately
on every chain where the key is registered. Cached certificates do not remove the validity
check. Budget for the [registration gas](#gas) and all certificate-cache transactions
under the target chain's gas schedule and transaction limits.

The CLI checks certificate expiry and registry state before paying for certificate caching.
Those checks cannot reserve acceptance: policy or time may change before registration is mined.
A key registers once ([registration](#registration)).

### Verify a receipt

`VERIFIER` is the zkvm-tee verifier, and `IMAGE_ID` or `PROGRAM_VKEY` must identify the program
the application expects. The journal, public values and seal arguments are hex bytes, not file
paths.

```sh
zkvm-tee ethereum verify --rpc-url "$RPC_URL" --zkvm risc0 --verifier "$VERIFIER" \
  --image-id "$IMAGE_ID" --journal "$JOURNAL" --seal "$SEAL"
zkvm-tee ethereum verify --rpc-url "$RPC_URL" --zkvm sp1 --verifier "$VERIFIER" \
  --program-vkey "$PROGRAM_VKEY" --public-values "$PUBLIC_VALUES" --seal "$SEAL"
```

Use the command for the chosen zkVM. `SEAL` is the TEE seal followed by the zkVM proof.
Verification is a read-only contract call and requires no sending key.
An accepted call reflects the registry state at that block; it does not replace the consuming
application's checks or guarantee acceptance in a later transaction.

### Development deployments

Simulation and mock options are available in the CLI and take effect only when requested.
Use `register --simulation` only with a registrar registry for development: the simulation
root's private key is public. Nitro-validator registration accepts the AWS Nitro root only.
`allow-measurement --debug` permits zero PCRs, which admit any debug enclave and expose its
memory to the host. `--deploy-mock-zk-verifier`, instead of `--zk-verifier`, creates a mock
ZK verifier whose proofs anyone can construct. These options provide no production assurance.

## Gas

The following estimates use Prague gas pricing with the repository's Foundry fixtures. Registration
rows distinguish a transaction, including its base and calldata costs, from the contract call.
The verifiers' rows are calls, with the ZK verifier not yet accessed in the transaction.
Rows with the mock ZK verifier are not estimates of complete ZK verification.

| Call | Gas |
| --- | --- |
| `Risc0ZkvmTeeVerifier.verify`, accepted with the mock ZK verifier | 23,594 |
| `Risc0ZkvmTeeVerifier.verify`, accepted with RISC Zero's `RiscZeroGroth16Verifier` (3.1.0) | 243,332; RISC Zero's verifier alone takes 220,632 of it |
| `Sp1ZkvmTeeVerifier.verifyProof`, accepted with the mock ZK verifier | 21,694 |
| `Sp1ZkvmTeeVerifier.verifyProof`, accepted with SP1's `SP1VerifierGroth16` (v6.1.0) | 238,208 with 13 bytes of public values, 238,244 with 36; SP1's verifier alone takes 220,007 and 220,022 of them |
| `ZkvmTeeRegistry.isActive` | 9,554 on either registry |
| `ZkvmTeeRegistrarRegistry.register`, a generation document (4.5 KB) | 242,060 as a transaction, 155,326 for the call |
| `ZkvmTeeNitroValidatorRegistry.register`, a generation document with its chain cached | 13,252,450 as a transaction, 12,634,166 for the call, plus certificate-cache transactions |

These are input-dependent estimates, not transaction limits or guarantees. Check the target
chain's gas schedule and per-transaction limits, especially for certificate caching and
nitro-validator registration. A measurement policy update changes one allow-list entry without
enumerating its keys.
