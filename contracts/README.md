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

The scheme chosen at deployment determines who authenticates a generation document under
the AWS Nitro root. Both registries then apply the same [registry policy](#registry-policy).

| Registry | `--scheme` | Who can register | Who authenticates the document |
| --- | --- | --- | --- |
| [ZkvmTeeTrustedRegistrarRegistry](src/ZkvmTeeTrustedRegistrarRegistry.sol) | `registrar` (default) | A caller with `REGISTRAR_ROLE` | The registry trusts the registrar to verify the signature and certificate chain offchain at the document's issue time. |
| [ZkvmTeeNitroValidatorRegistry](src/ZkvmTeeNitroValidatorRegistry.sol) | `nitro-validator` | Anyone | `NitroValidator` and `CertManager` verify it onchain. The chain must be valid at the registration block's time. The validator contracts and the certificate manager's administration are trusted. |

Both implement [`register(bytes document, bytes proof) returns (address signer)`](src/ZkvmTeeRegistry.sol).
A direct caller submits an empty proof to the registrar registry or P-384 signature hints to the
Nitro-validator registry. The [registration command](#allow-an-enclave-image-and-register-its-key)
prepares the proof for either scheme.

A signer registers once per registry. When another enclave restores a KMS-sealed signer, the
same registration and expiry cover both instances. The sealed file contains the original
generation document. [Nitro key storage and handoff](../docs/NITRO.md#what-to-persist).

## Registry policy

A receipt passes registry policy only while the registry is unpaused, its signer is registered,
unrevoked and unexpired, the signer's measurement is allowed, and its peer evidence satisfies
the current lifetime policy.

Use a registry for each zkVM, and allow in it only the intended images of a
[supported release](../README.md#supported-zkvm-releases) whose circuit the verifier's `INNER`
verifies: the registry enforces neither the zkVM nor the circuit, and it trusts every image it
permits ([receipt acceptance](../docs/SECURITY.md#receipt-acceptance)). Production policy must
identify reviewed images under the AWS Nitro root; simulation evidence and zero-PCR debug
enclaves are for development only.

## Deploy and operate

### Prepare the CLI

Run this from the repository root to install the contract commands:

```sh
cargo install --locked --path cli --no-default-features --features ethereum
```

The default CLI build also includes these commands. For transactions, set
`ZKVM_TEE_PRIVATE_KEY` or `ZKVM_TEE_MNEMONIC` for the account performing the operation.
Use the target network's RPC URL and chain ID. `--chain-id` checks the network and binds
transactions to it, including when another chain has a registry at the same address.
Transactions wait for `--required-confirmations` (default one).
[CLI build profiles](../docs/DEVELOPMENT.md#cli-build-profiles).

### Deploy a registry and its verifier

Set `ZKVM` to the enclave's zkVM and `ZK_VERIFIER` to its circuit's fixed Groth16 verifier
address. Before deploying, the CLI reads the getters below and checks their return values.

| `--zkvm` | Contract for `--zk-verifier` | Expected return values |
| --- | --- | --- |
| `risc0` | `RiscZeroGroth16Verifier` 3.1.0 | `SELECTOR()` = `0xe71e6620` |
| `sp1` | `SP1VerifierGroth16` v6.1.0 (the circuit used by SP1 v6.10.0) | `VERIFIER_HASH()` = `0x4388a21c687fdd5f218d7e3d13190cac4c5355818d3605fd5fb811df468ee696` (selector `0x4388a21c`), `VK_ROOT()` = `0x002f850ee998974d6cc00e50cd0814b098c05bfade466d28573240d057f25352` |

Review the implementation at the chosen address. Any contract can return the expected values,
and earlier RISC Zero Groth16 verifiers accept forged proofs of arbitrary claims.
[RISC Zero advisory](https://github.com/risc0/risc0-ethereum/security/advisories/GHSA-mm6c-35cm-g4x2).

Set `SCHEME` to the [registration scheme](#registration) for this registry.
With `nitro-validator`, deployment also creates `P384Verifier`, `CertManager` and
`NitroValidator`. To reuse an existing validator, review its implementation and the
administrators of its certificate manager, then pass `--nitro-validator ADDRESS`.

By default, the registry accepts both unsealed and KMS-sealed signers. Pass
`--no-kms-sealed-keys` to admit only unsealed signers. This fixes `ACCEPTS_KMS_SEALED_KEYS`
for the life of the registry. Set the initial evidence lifetime with `--max-age-ms`
(default `2592000000`, or 30 days) or `--no-key-expiry`.
[KMS trust assumptions](../docs/SECURITY.md#6-trust-assumptions-and-the-worker-boundary) and
[expiry and policy changes](#expiry-and-policy-changes).

```sh
zkvm-tee ethereum deploy --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" \
  --zkvm "$ZKVM" --zk-verifier "$ZK_VERIFIER" --scheme "$SCHEME" --json
```

The command creates a registry and its zkvm-tee verifier. Keep `registry` and `scheme` from the
JSON output with the chain ID for registration and administration. `accept_kms_sealed_keys`
records the sealing policy. Give applications the `zkvm_tee_verifier` address on that chain.
For an existing deployment, inspect that verifier's immutable `REGISTRY` and `INNER` and their
implementations. `INNER` is the `zk_verifier` in the deployment output. [Verifiers](#verifiers).

### Roles

The registry constructor grants its `admin` only `DEFAULT_ADMIN_ROLE`. The CLI's `deploy`
command makes the sender that admin and grants it all the operational roles for the chosen scheme.

| CLI role | Contract role | Authority |
| --- | --- | --- |
| `admin` | `DEFAULT_ADMIN_ROLE` | Grant and revoke roles |
| `policy` | `POLICY_ROLE` | Allow or disallow measurements, set `maxAgeMs`, and unpause |
| `registrar` | `REGISTRAR_ROLE` | Authenticate and submit documents for a registrar registry |
| `revoker` | `REVOKER_ROLE` | Permanently revoke signing keys, including unregistered keys |
| `pauser` | `PAUSER_ROLE` | Pause registration and receipt acceptance |

For each role being handed over, set `ROLE` and `ACCOUNT` to its CLI name and intended holder.
Include `admin` for the new administrator.

```sh
zkvm-tee ethereum grant-role --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" \
  --registry "$REGISTRY" "$ROLE" "$ACCOUNT"
```

Once all grants have confirmed, revoke each role the deployer is giving up. Revoke `admin` last.

```sh
zkvm-tee ethereum revoke-role --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" \
  --registry "$REGISTRY" "$ROLE" "$DEPLOYER"
```

If deployment created a `CertManager`, the sender also owns it and is its certificate revoker.
Read its address from the registry's `CERT_MANAGER()`. To hand over both roles, the current
owner calls `setRevoker` on that contract first and then `transferOwnership`.

### Allow an enclave image and register its key

The policy account allows the image once per registry. Use PCRs from an independently reviewed
EIF build and compare them with the [published measurements](../nitro/README.md#current-measurements).

```sh
zkvm-tee ethereum allow-measurement --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" \
  --registry "$REGISTRY" --eif describe-eif.json
```

Alternatively, `--document generation.cbor` reads the PCRs from an authenticated document.
In either case the policy account decides which image to trust.

For each new signer, the Nitro operator supplies the generation document written to
`--document` during [enclave initialization](../docs/NITRO.md#start-and-admit-an-enclave).
On each target registry, use its deployment scheme and an authorized sender. The CLI verifies
the signature and certificate chain at the document's issue time before submitting it.

```sh
zkvm-tee ethereum register --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" \
  --registry "$REGISTRY" --scheme "$SCHEME" generation.cbor
```

For `nitro-validator`, budget gas and time on each chain for caching missing CA and leaf
certificates in separate transactions, followed by registration. The CLI checks registry state
and certificate expiry before caching and computes the signature hints locally. At registration
the validator checks the hints and the chain must still be valid, even with all certificates
cached. The leaf typically expires about three hours after key generation. [Gas estimates](#gas).

### Expiry and policy changes

A registry fixes each signing key's expiry at registration by adding `maxAgeMs` to the
document's issue time. Peer evidence uses the same calculation with its oldest issue time and
the `maxAgeMs` in effect when the receipt is verified. `type(uint64).max` means no expiry,
and the registry refuses zero. For a running service, use the earliest expiry across its
registries to plan [signer rotation](../docs/NITRO.md#replace-a-signing-key).

| Change | `zkvm-tee ethereum` command | Effect |
| --- | --- | --- |
| Pause | `pause --registry ADDRESS` | Stops registration and receipt acceptance. Policy changes and revocation remain available. |
| Unpause | `unpause --registry ADDRESS` | Resumes registration and acceptance for eligible keys. Requires the policy role. |
| Disallow a measurement | `disallow-measurement --registry ADDRESS MEASUREMENT` | Blocks new registrations and receipts for that image, including previously signed receipts. |
| Allow it again | [`allow-measurement`](#allow-an-enclave-image-and-register-its-key) | Restores eligible keys with their original expiry. Previously signed receipts can pass again. |
| Revoke a key | `revoke --registry ADDRESS SIGNER` | Permanently excludes that signer, even if it has yet to register. |
| Change `maxAgeMs` | `set-max-age --registry ADDRESS MILLISECONDS`, or `--no-key-expiry` in place of the milliseconds | Sets the lifetime for new registrations and for peer evidence in every subsequent verification. |

Pass `--rpc-url` and `--chain-id` for each target chain. To read one key's measurement,
expiry, revocation and current activity independently of any receipt's peer evidence, use the
`signer` command.

```sh
zkvm-tee ethereum signer --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" \
  --registry "$REGISTRY" "$SIGNER"
```

These controls affect receipts verified from now on. State changes already accepted by the
application stand. Certificate revocation in `CertManager` leaves previously registered
keys active if they still meet registry policy. Signing-key revocation leaves NSM peer
claim documents valid under their own policy. [Expiry, revocation and updates](../docs/SECURITY.md#8-expiry-revocation-and-updates).

The `signers(address)` getter returns `(bytes32 measurement, uint64 expiresAtMs, bool revoked)`.
`SignerRegistered` includes the submitted generation document; `MeasurementAllowed` includes the
permitted PCRs for comparison with the [published enclave measurements](../nitro/README.md#current-measurements).

### Verify a receipt

`VERIFIER` is the zkvm-tee verifier, and `IMAGE_ID` or `PROGRAM_VKEY` must identify the program
the application expects. The journal, public values and seal arguments are hex bytes, not file
paths.

```sh
zkvm-tee ethereum verify --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" --zkvm risc0 --verifier "$VERIFIER" \
  --image-id "$IMAGE_ID" --journal "$JOURNAL" --seal "$SEAL"
zkvm-tee ethereum verify --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" --zkvm sp1 --verifier "$VERIFIER" \
  --program-vkey "$PROGRAM_VKEY" --public-values "$PUBLIC_VALUES" --seal "$SEAL"
```

Use the command for the chosen zkVM. `SEAL` is the TEE seal followed by the zkVM proof.
Verification is a read-only contract call and requires no sending key.
An accepted call reflects the registry state at that block; it does not replace the consuming
application's checks or guarantee acceptance in a later transaction.

### Development deployments

Simulation and mock options are available in the CLI and take effect only when requested.
Use `register --simulation` only with the `registrar` scheme on a development registry. The
simulation root's private key is public. Nitro-validator registration accepts only the AWS Nitro
root.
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
| `ZkvmTeeTrustedRegistrarRegistry.register`, a generation document (4.5 KB) | 242,060 as a transaction, 155,326 for the call |
| `ZkvmTeeNitroValidatorRegistry.register`, a generation document with its chain cached | 13,252,450 as a transaction, 12,634,166 for the call, plus certificate-cache transactions |

These are input-dependent estimates, not transaction limits or guarantees. Check the target
chain's gas schedule and per-transaction limits, especially for certificate caching and
nitro-validator registration. A measurement policy update changes one allow-list entry without
enumerating its keys.
