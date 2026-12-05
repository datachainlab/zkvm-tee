# Running zkvm-tee on AWS Nitro Enclaves

To run a new enclave, [prepare the host](#prepare-the-host) and
[choose how to initialize its signer](#start-and-admit-an-enclave).
To move or replicate a service that already has a KMS-sealed key,
[restore the existing signer](#first-boot-and-restoration).
To keep serving through a registration deadline,
[rotate the signer before expiry](#replace-a-signing-key).
For a trial without an instance, run [an enclave in QEMU](DEVELOPMENT.md#an-enclave-in-qemu).

## Prepare the host

Use an x86_64 EC2 instance with Nitro Enclaves enabled, and install the Nitro Enclaves CLI by
following the
[AWS installation guide](https://docs.aws.amazon.com/enclaves/latest/user/nitro-enclave-cli-install.html).
The allocator service reserves CPUs and memory of the instance for all the enclaves that run at
once. The examples below run one enclave of 2 vCPUs and 4 GiB, more memory than the allocator
reserves by default, so set `/etc/nitro_enclaves/allocator.yaml`:

```yaml
memory_mib: 4096
cpu_count: 2
```

Apply it, as after any later change to the file:

```sh
sudo systemctl enable nitro-enclaves-allocator.service
sudo systemctl restart nitro-enclaves-allocator.service
```

The parent keeps what the allocator leaves, so the instance needs more than it reserves. Reserve
twice as much to run two enclaves at once, and size production workloads separately.

Build `zkvm-tee` from the same source revision as the EIF:

```sh
cargo install --locked --path cli
```

This default build includes all Nitro and Ethereum operations and `nitro serve`. A parent
instance needs no Ethereum operations: `cargo install --locked --path cli --no-default-features
--features serve` builds without them ([CLI build profiles](DEVELOPMENT.md#cli-build-profiles)).

From the repository root, `make eif` produces the deployable image of each zkVM, in
`nitro/build/risc0/` and `nitro/build/sp1/` ([Building the EIF](../nitro/README.md)). A
[release](https://github.com/datachainlab/zkvm-tee/releases) carries the images of its tag, each zkVM's
as `zkvm-tee-ZKVM-nitro-enclave.eif`, and no `describe-eif.json`: on the parent,
`nitro-cli describe-eif --eif-path FILE > describe-eif.json` writes one, and FILE takes the place
of `zkvm-tee-nitro-enclave.eif` below. Its measurement is the one that `nitro/README.md` gives at
the tag.

Build the CLI on the parent, or on a system whose executables the parent can run. For an EIF that
you built, copy `zkvm-tee-nitro-enclave.eif` and `describe-eif.json` from the directory of the
zkVM you will run to the parent. Review the expected PCRs independently of the machine that will
host the enclave. Computing a measurement from an untrusted build's metadata does not establish
that it is an allowed image.

## Start and admit an enclave

On the parent, compare `zkvm-tee nitro measurement describe-eif.json` with the expected
[published measurement](../nitro/README.md#current-measurements), called `DIGEST` below.
Start the enclave in normal mode:

```sh
nitro-cli run-enclave --eif-path zkvm-tee-nitro-enclave.eif \
  --cpu-count 2 --memory 4096 --enclave-cid 16
```

Keep the enclave ID from `run-enclave` for teardown. The CLI connects to
the chosen CID on port 5005. Wait until `zkvm-tee nitro status vsock:16:5005` reports
`the enclave is waiting for Init` (a nonzero exit status).

To keep the same signer across boots, use [KMS sealing and restoration](#seal-a-signing-key-with-kms).
For a key that lasts only for this enclave's lifetime, initialize the enclave with this command:

```sh
zkvm-tee nitro init vsock:16:5005 --measurement DIGEST --document generation.cbor
```

`init` saves the Nitro generation document for
[registration](../contracts/README.md#allow-an-enclave-image-and-register-its-key). The document
records the public address of the enclave's receipt-signing key when the key is created.
`init` verifies the document under the AWS Nitro root, checks the expected measurement and prints
that address as `signer`. You can inspect the saved document on any machine.

```sh
zkvm-tee nitro identity generation.cbor --measurement DIGEST
```

The CLI's `kms_sealed` field reports whether the enclave sealed the signing key at generation.

## Seal a signing key with KMS

Enable KMS sealing to reuse a signer across instances with the same PCR0–2. The enclave creates
one KMS key per new signing key. Restoration requires the [completed sealed file](#what-to-persist)
and access to the original KMS key. Once booted, the enclave signs receipts locally.
Choose unsealed keys if your registry was deployed with `--no-kms-sealed-keys`.
To inspect the key policy for an image, run `zkvm-tee nitro sealing policy ACCOUNT describe-eif.json`.
[Enclave identity and key policy](SECURITY.md#enclave-identity-and-keys).

### Permissions

Choose where to sign the enclave's KMS requests. For local signing, the CLI uses AWS credentials
from its environment, otherwise the parent's EC2 instance role through IMDSv2. Environment
credentials require the AWS CLI and access to the regional STS endpoint. For remote signing,
run the signer below on the machine that holds the credentials.

- **Create and restore keys.** Apply all three statements below. The third prevents the role
  from tagging an existing key that does not already carry the sealing tag.
- **Restore an existing signer.** Grant only `kms:Decrypt` on its KMS key, with the resource-tag
  and encryption-context conditions from the second statement.

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": ["kms:CreateKey", "kms:TagResource"],
      "Resource": "*",
      "Condition": {
        "StringEquals": {
          "aws:RequestTag/zkvm-tee": "sealing",
          "aws:RequestedRegion": "REGION"
        },
        "ForAllValues:StringEquals": {"aws:TagKeys": "zkvm-tee"}
      }
    },
    {
      "Effect": "Allow",
      "Action": ["kms:GenerateDataKey", "kms:Decrypt"],
      "Resource": "arn:aws:kms:REGION:ACCOUNT:key/*",
      "Condition": {
        "StringEquals": {
          "aws:ResourceTag/zkvm-tee": "sealing",
          "kms:EncryptionContext:zkvm-tee": "sealing"
        }
      }
    },
    {
      "Effect": "Deny",
      "Action": "kms:TagResource",
      "Resource": "*",
      "Condition": {"StringNotEquals": {"aws:ResourceTag/zkvm-tee": "sealing"}}
    }
  ]
}
```

Replace `REGION` and `ACCOUNT`. If using an EC2 instance role, allow EC2 to assume it and
attach it through an instance profile.

Reserve the `zkvm-tee=sealing` tag for sealing keys, including case variants of the tag name.
Reserve the same encryption-context pair for sealing on every KMS key the credentials can use.
IAM does not constrain the policy of a newly created key, so give creation permission only to
machines authorized to create keys.

On a remote signing machine, run
`zkvm-tee nitro sealing signer LISTEN --region REGION --measurement DIGEST`. Allow only the
measurements authorized to use those credentials. The signer listens on loopback without
client authentication. With creation permissions, anyone who can reach it can have KMS keys
created for those images. On the parent, reach the signer through a secure tunnel such as SSH
and pass its local address as `--signer ADDRESS` to `init` or `serve`.
The parent also restricts the requests it forwards to its own `--measurement`.

### First boot and restoration

`init --kms` and `serve --kms` relay the enclave's TLS connection through parent vsock port
8000 to the regional KMS endpoint on port 443 during boot. Use `--proxy-port` for another
parent port, or `--external-proxy` if a `vsock-proxy` already serves that port.

**Create a signer.** Choose an unused `--sealed` path in a directory that supports file locks,
hard links and directory sync. Reserve `FILE.lock` and `FILE.pending` for the CLI.
Creation stops before requesting a KMS key if the destination exists or another creator holds
the lock. Forward the CLI's stderr
to off-instance logs from the first boot so you can [trace a KMS key](#recover-an-interrupted-first-boot)
if you lose the working disk. Run this command on the parent once the
[enclave is waiting for initialization](#start-and-admit-an-enclave).

```sh
zkvm-tee nitro init vsock:16:5005 --measurement DIGEST --kms REGION \
  --create-sealed-key --sealed signing-key.sealed --document generation.cbor
```

[Back up the sealed file and record its signer](#what-to-persist) before registration or service.

**Replace an instance or add a replica.** Fetch the recorded version of the sealed file onto
each new parent. Start an enclave with the same PCR0–2 and use the original KMS account and
region with permission to decrypt that key.

```sh
zkvm-tee nitro init vsock:16:5005 --measurement DIGEST --kms REGION \
  --sealed signing-key.sealed --document generation.cbor
```

A missing sealed file stops the restore. If your deployment pins a signer, compare the address
printed by `init` or [`nitro identity`](#start-and-admit-an-enclave) with the configured address
before routing traffic.
All replicas share the signer's existing registration and expiry in each registry.
Keep a restored instance on standby or add it to routing. When replacing a serving instance,
route new requests to the replacement, drain the old instance, then stop its enclave.

## What to persist

- **For each KMS-sealed signer, back up only the completed `--sealed FILE`.** The working
  directory can be on ephemeral storage. Before registering the signer or serving traffic,
  copy the file to versioned storage outside the instance. Read that version back and compare
  it with the original (for example, `cmp signing-key.sealed retrieved.sealed`).
  The file contains the encrypted signing key, wrapped data key, KMS key ARN and original
  generation document. Keep the corresponding KMS key usable for as long as you need to restore
  the signer. A successful restore writes the original document to `--document`.
- **Without KMS**, save the original `--document` file (for example, `generation.cbor`) outside
  the instance for [registration](../contracts/README.md#registration) and identity checks.
  The enclave returns this document only at initialization. Its signing key lives only in that
  enclave. If you use a registry, each new signer needs its own registration.

Keep the following in the service's **deployment configuration**:

- The approved measurement and matching EIF and CLI, or the source revision from which to
  rebuild them. Compare a rebuilt EIF's PCR0–2 with the approved values.
- For a sealed key, the backup location and version, expected signer from initialization,
  and original KMS account and region.
- For each target chain, the chain ID and registry and verifier addresses.
- For the [host server](#host-server), its startup options, `programs.json` and Guest ELFs.
  Provision any `--token-file` from the service's secret store.

## Execute a Guest

`attest` requires the enclave's zkVM, `--zkvm risc0` or `--zkvm sp1`, and has no default. For
RISC Zero:

```sh
zkvm-tee nitro attest --zkvm risc0 vsock:16:5005 guest.elf --stdin input.bin
```

A RISC Zero program takes one `--stdin` at most, and its arguments and environment as
`--arg VALUE` and `--env NAME=VALUE`, each repeated as needed. The mechanism guide describes what
each zkVM's enclave runs and refuses ([RISC Zero](HOW_IT_WORKS.md#risc-zero),
[SP1](HOW_IT_WORKS.md#sp1)).

The command prints the image ID, journal, claim, seal, signer, and execution statistics. It
checks that the returned receipt matches the journal, and with `--signer ADDRESS` (as `identity`
prints it) that this key signed it; it prints nothing from an answer that fails these checks, and
writes none of its files. It does not admit that key or verify a RISC Zero proof. A consuming
application must enforce its own expected image ID and current signer policy, and require a zkVM
proof of the same statement
([integrate receipt verification](../contracts/README.md#integrate-receipt-verification)).
`--claim-document FILE` also writes the
[claim document](SECURITY.md#1-the-statement-being-authenticated), which attests the claim
without the signing key.

For an SP1 enclave, pass `--zkvm sp1`. Its program reads one buffer per `sp1_zkvm::io::read`, each
given with `--stdin` in order, and takes no arguments or environment:

```sh
zkvm-tee nitro attest --zkvm sp1 vsock:16:5005 guest.elf --stdin first.bin --stdin second.bin
```

It prints the program's verifying key and public values in place of the image ID and journal;
`ethereum verify --zkvm sp1` takes them as `--program-vkey` and `--public-values`. For SP1, the
TEE factor also assumes that the program is correct and built with the standard SDK of the
enclave's [release](../README.md#supported-zkvm-releases)
([executor and circuit agreement](SECURITY.md#executor-and-circuit-agreement)). `init`,
`identity`, `status` and the KMS sealing are the same for both zkVMs and do not take `--zkvm`.

For scripts, `init`, `identity`, `status` and `attest` take `--json`: they print one JSON object
with the same values on stdout, such as `image_id`, `journal`, `claim`, `seal`, `signer` and
`nodes` for a RISC Zero `attest`, or `program_vkey` and `public_values` for SP1's, and the files
they wrote with their sizes. Notes for a person, such as a warning about an unadmitted signer, go
to stderr.

For composition across enclaves, export a peer claim from a checked execution and provide it
to a parent Guest that declares the corresponding assumption:

```sh
zkvm-tee nitro attest --zkvm risc0 vsock:16:5005 child.elf --stdin child-input.bin \
  --peer-claim child.peer
zkvm-tee nitro attest --zkvm risc0 vsock:17:5005 parent.elf --stdin parent-input.bin \
  --peer child.peer
```

The parent may run in the same enclave or, as here, in another one initialized separately at
CID 17; the two must have the same measurement. The peer file carries the NSM claim document,
claim digest, and evidence time. It is separate from the signing key's generation document. An
SP1 peer file also carries the child's statement, its verifying key and public-values digest,
which the parent's `verify_sp1_proof` names; each zkVM's `attest` reads only its own zkVM's peer
files. A verifier checks the peer's evidence against the registry's current `maxAgeMs`, so with a
finite key lifetime a peer claim does not stay usable indefinitely
([expiry, revocation and updates](SECURITY.md#8-expiry-revocation-and-updates)).

## Host server

`zkvm-tee nitro serve` fronts one enclave. A service that reuses a signer can use the same
command after either the server process or its enclave restarts:

```sh
zkvm-tee nitro serve vsock:16:5005 --zkvm risc0 --measurement DIGEST \
  --programs programs.json --document generation.cbor --listen 127.0.0.1:8080 \
  --kms REGION --sealed signing-key.sealed
```

With a waiting enclave, this restores the [backed-up signer](#first-boot-and-restoration) and
writes its generation document. With a running enclave, the server reads the sealed file and
checks any existing `--document` against it. For an unsealed deployment, omit `--kms` and
`--sealed`. The server then initializes a waiting enclave with a fresh key or reads the saved
`--document` of a running enclave. In each case it verifies the document against `--measurement`
and checks every receipt against that signer's address.

The programs file names the programs the server runs, with the limits it gives each execution:
the worker's data limit and the execution limit. `max_cycles` bounds RISC Zero user cycles;
for SP1 it bounds executed instructions, including unconstrained execution. SP1's reported
`cycles` exclude unconstrained execution, and its request-wide cycle budget uses that reported
count. The image's [execution limits](#execution-limits) apply to every execution, and a
`max_cycles` above them has no effect. Paths are relative to the file. This configuration
accepts only named programs:

```json
{
  "programs": [
    {"name": "leaf", "elf": "guests/leaf.elf"},
    {"name": "probe", "elf": "guests/probe.elf", "max_data_bytes": 268435456}
  ]
}
```

To also accept a client-supplied ELF, add an `untrusted` field alongside `programs`, for example
`"untrusted": {"max_data_bytes": 268435456, "max_cycles": 50000000}`. Both limits are required.
Clients cannot raise them. Size enclave memory for [the number of concurrent workers](#worker-memory)
allowed by `--max-concurrent` (default 1).

By default the server binds to loopback and requires a loopback `Host` on its API routes.
To serve other hosts, configure `--listen` and `--token-file` (one bearer token per line)
and terminate TLS in front of the server. Each `/v1` request then needs
`Authorization: Bearer TOKEN`. Use `--cors-allow-origin` for browser clients and `RUST_LOG`
for the log level (default `info`). Keep the enclave's unauthenticated vsock port private.

### HTTP API

- `GET /health` is a token-free routing probe. It returns `200` if the last enclave check
  succeeded within the past 15 seconds. On `503`, route traffic away until the instance recovers.
- `GET /v1/identity` returns the saved generation document in base64, its measurement, signer,
  issue time and `kms_sealed` flag.
- `GET /v1/status` returns the [enclave's counters](#check-an-enclave) and the host's
  `in_flight` and `max_concurrent` counts.

Send execution requests to `POST /v1/attest` with `Content-Type: application/json`. For example,
`{"program":"echo","stdin":["aGk="]}` sends one input buffer containing `hi` to a configured
program named `echo`. Encode each `stdin` buffer and each optional `peers` entry in base64.
With `untrusted` enabled, `program` can also be an object with a base64 `elf` field. RISC Zero
accepts `args` (an array of strings) and `env` (an array of `["NAME","VALUE"]` pairs).
The encoded request must fit `--max-body-bytes` (64 MiB by default).

The receipt uses the same fields as [`nitro attest --json`](#execute-a-guest). `journal` and
`public_values` are hex without a prefix, and `seal` and `signer` start with `0x`.
Set `claim_document` to `true` to receive the base64 fields `claim_document` and `peer_claim`.
If `/v1/attest` returns `503`, the host or enclave is at capacity. Retry after the interval
in `Retry-After`.

## Execution limits

The image fixes these limits, and no request can raise them. An execution that exceeds one fails
without a receipt.

| Limit | RISC Zero | SP1 |
| --- | --- | --- |
| Length of an execution | 2^26 (67,108,864) user cycles, and 128 segments of 2^20 cycles, paging included | 2^28 (268,435,456) instructions, unconstrained execution included |
| Length of all executions of a request | 2^30 user cycles and 1,024 segments | 2^30 cycles |
| Time of an execution | 300 s of CPU time and 300 s of wall-clock time | The same |
| Program | 32 MiB of ELF and 256 MiB of loadable segments | The same |
| Guest memory | Limited by the paging cycles of its segments | 1 GiB |
| Input of an execution | 64 MiB of stdin; 64 arguments and environment variables, 64 KiB in all | 64 MiB of stdin, in 1,024 buffers at most |
| Output of an execution | 100 MiB of journal, and 64 KiB each of stdout and stderr: more fails the execution | 1 MiB of public values |
| Composition in a request | 256 executions of 32 programs, 256 children of each execution, and 256 peers whose claim documents take 64 KiB at most | The same |

`nitro attest` and the [host server](#host-server) send one execution per request, so the limits
on all executions of a request concern callers of the library that compose
[local children](SECURITY.md#local-children).

A request and its answer are each at most 128 MiB. An enclave executes as many requests at once
as it has vCPUs, refuses any other as busy, and keeps at most 64 connections open.

### Worker memory

Each execution runs in a new worker, and an enclave runs as many at once as it has vCPUs. The
coordinator and the workers share the enclave's RAM. The enclave does not divide it among
executions; that is the host's to decide.

A worker has no data limit unless its request sets one. Each node of an attest request may set
`max_data_bytes`, its worker's `RLIMIT_DATA` (the heap and private writable mappings);
`zkvm-tee nitro attest --max-data-bytes BYTES` sets it for the program it runs, and the
[host server](#host-server) for each program it allows. An execution that
needs more fails without a receipt and leaves the coordinator and the other executions alone.
Set one for a program you do not vouch for, such as a third party's program or input; the
programs you allow may run without one. The limit bounds the worker only: the coordinator's own
work on a request stays within the enclave's fixed [request limits](#execution-limits).

- SP1's Guest memory bound (1 GiB) counts the words a Guest writes, not the memory that SP1's
  executor allocates for them, which can be far more.
- When the enclave runs out of RAM, its kernel kills workers before the coordinator, whatever
  their sizes, the one that holds the most memory first; a worker marks itself for this as it
  starts, before it reads its request. The request of a killed worker fails without a receipt,
  and the coordinator goes on. Only when the RAM runs out and no marked worker is left to kill
  can the kernel kill the coordinator; the enclave then stops serving.
- A 4096 MiB enclave leaves one worker about 3.7 GiB; workers that run at once share it.
- A worker takes more than its Guest's memory: RISC Zero's worker for 64 MiB of Guest memory
  needs a data limit above 64 MiB, and 256 MiB suffices.

Size `--memory`, and the number of requests you send to one enclave at once, for the executions
that may run together, besides the coordinator; with data limits, allow for their sum and for
each worker's memory outside its limit. Send a request that fails for lack of memory again,
alone if needed. If the coordinator stops, start a new enclave and
[restore the expected signer](#first-boot-and-restoration) if its key was sealed.

## Replace a signing key

Each registry fixes a signer's expiry at registration from its generation document's issue
time and the registry's `maxAgeMs` (30 days by default at deployment). A key registered under
the no-expiry setting shows `never`. Restoring a key on another instance keeps its original
expiry. Run this check on every chain that must accept receipts from the service.

```sh
zkvm-tee ethereum signer --rpc-url "$RPC_URL" --chain-id "$CHAIN_ID" \
  --registry "$REGISTRY" "$SIGNER"
```

Work back from the earliest finite expiry. Stop sending new requests to the old signer in
time for outstanding jobs, proof generation and onchain verification to finish before expiry.
Start the rotation early enough to bring up the new pool and confirm its registration on every
target chain before that cutoff, allowing time for retries.
[Expiry and policy changes](../contracts/README.md#expiry-and-policy-changes).

1. **Keep the old signer serving.** Reserve capacity for a new enclave on another parent or
   alongside the old one with a different CID. If only one enclave can run, provision temporary
   capacity or plan an interruption. [Start the new enclave](#start-and-admit-an-enclave) and
   wait for it to be ready for initialization.
2. **Create a new signer.** For a KMS-sealed deployment, use a fresh filename for this key.
   This example initializes the new enclave at CID 17.

   ```sh
   zkvm-tee nitro init vsock:17:5005 --measurement DIGEST --kms REGION \
     --create-sealed-key --sealed signing-key-2.sealed --document generation-2.cbor
   ```

   [Back up and verify](#what-to-persist) the completed file under a new version.
   [Restore that version](#first-boot-and-restoration) on each new replica. For an unsealed
   deployment, [initialize each enclave](#start-and-admit-an-enclave) with its own signer
   and register each one.
3. **Register the new signer.** Submit its generation document to each target registry.
   With `nitro-validator`, registration must land while the certificate chain is valid.
   After the required confirmations, use `ethereum signer` to check the new signer's
   measurement, active status and expiry in each registry.
   [Registration](../contracts/README.md#allow-an-enclave-image-and-register-its-key).
4. **Switch and drain.** Send new requests to the new pool. For clients that pin a signer,
   switch the endpoint and expected signer together and keep the old pin for outstanding
   requests to the old pool. If the new pool cannot take traffic, route requests back to the
   old pool while its key is active and before its planned cutoff. Let in-flight requests
   finish before stopping the old enclaves. Keep the old signer admitted while its outstanding receipts are
   verified onchain before expiry. To retire a still-active signer permanently,
   [revoke it](../contracts/README.md#expiry-and-policy-changes) after those receipts have
   been consumed. Retire its KMS key only when you no longer need to restore the signer.

### When the image changes

Different PCR0–2 require a new signer. Before starting the rotation above, choose the registry
and verifier for the new image:

- If the circuit changes or the registry cannot read the new key document format, deploy a
  compatible registry and verifier. Use a separate registry for each zkVM and circuit.
- If only the Groth16 verifier needs replacing, deploy the zkvm-tee verifier alone with the
  existing registry and new `INNER`. The CLI's `ethereum deploy` creates a new registry.
  [Verifier deployment](../contracts/README.md#deploy-a-registry-and-its-verifier).
- If the [zkVM release](../README.md#supported-zkvm-releases) changes the Guest's image ID or
  program verifying key, update the identity the application expects at cutover.

Have the policy role allow the new measurement in the chosen registry, then follow the rotation
steps. Switch the application to the new verifier if its address changed. Once the old keys are
out of use, disallow the old measurement.

## Check an enclave

`nitro-cli describe-enclaves` lists the enclaves that the parent runs and their state.
`zkvm-tee nitro status vsock:16:5005` asks a running enclave for its protocol and these fields,
whose counts start at its boot:

| Field | Meaning |
| --- | --- |
| `in_flight` | Requests executing now |
| `capacity` | Requests that may execute at once: the enclave's vCPUs |
| `attested` | Attest requests that ended with a signed receipt, counted before the answer is sent |
| `failed` | Attest requests that took an execution slot and ended without a receipt: not those counted as `busy`, nor protocol errors or failed connections |
| `busy` | Requests refused because `capacity` requests were executing |

The CLI reports a restore after it observes a signed KMS `Decrypt` request and receives the stored
generation document. To check that a particular replica can sign, send a fresh challenge to that
enclave's vsock with [`nitro attest --signer SIGNER`](#execute-a-guest) and verify the challenge
or its digest in the expected Guest's signed output. A shared endpoint can reach another replica
with the same signer.

An enclave's output goes to its console, which only a debug enclave shows. To read it, start the
image with `--debug-mode` and run `nitro-cli console --enclave-id ENCLAVE_ID`. Use that for
diagnosis alone: a debug enclave has zero PCRs, so `--measurement DIGEST` refuses its document and
KMS opens none of the image's sealed keys for it.

### If initialization fails

- **Unsealed boot with a measurement mismatch.** Check the generation document saved by this
  `init` with [`nitro identity`](#start-and-admit-an-enclave) using the approved measurement.
  If the enclave is running the wrong image, terminate it by ID and start the approved EIF.
- **Interrupted first boot with KMS.** Stop automatic retries and wait for any active writer.
  Preserve the boot record and any sealed or pending file. Follow
  [first-boot recovery](#recover-an-interrupted-first-boot) before retrying creation or
  scheduling a KMS key for deletion.
- **Failed restore.** Keep the original sealed file and its KMS key. If the enclave booted but
  its identity could not be verified, terminate it by ID. [Retry the restore](#first-boot-and-restoration)
  on the approved image with the recorded version of the sealed file.

### Recover an interrupted first boot

Before releasing the signature for `CreateKey`, the CLI saves the signing account, region, boot
start time and signer in `FILE.lock`. When the enclave first names a KMS key in a data-key
request, the CLI adds its ARN. A process exit releases the OS lock. A nonempty record or a
leftover `FILE.pending` stops a fresh creation at that path while the directory survives.
An empty `FILE.lock` is normal after success.

1. Stop first-boot attempts for this path, including automatic restarts. Preserve the record
   and any copies of `FILE` and `FILE.pending`. A pending file may be incomplete. Check each
   candidate with `zkvm-tee nitro identity --sealed CANDIDATE --measurement DIGEST` and compare
   its signer to the recorded signer. Restore a matching copy on the same image and
   [confirm it can sign](#check-an-enclave). Back up the verified sealed file and keep its KMS key.
2. If no complete copy survives, the KMS key alone cannot restore the signer. Terminate the
   interrupted enclave by ID if it still runs.
   [Reconcile its KMS request](#identify-a-key-left-by-an-interrupted-boot).
3. To retry creation after step 2 in the surviving directory, stop all writers, archive the
   record, move any leftover pending file aside and truncate the lock file in place.

## Teardown and key retirement

Terminate each enclave by the ID returned when it was started:

```sh
nitro-cli terminate-enclave --enclave-id ENCLAVE_ID
```

If you ran a `vsock-proxy` of your own (`--external-proxy`), stop it when it is no longer needed.

Retire a KMS key only when you no longer need to restore its signer on any instance.
Use `zkvm-tee nitro identity --sealed FILE` to read the KMS key the file names. A separately
authorized operator schedules deletion using the signer address from the deployment records.

```sh
zkvm-tee nitro sealing delete-kms-key KMS_KEY_ARN --signer SIGNER --days 7
```

`delete-kms-key` checks that the description held by KMS names the expected signer before
scheduling deletion. It needs `kms:DescribeKey` and `kms:ScheduleKeyDeletion`.

Under the enclave's fixed key policy, scheduling deletion immediately prevents future
restoration and cannot be cancelled. Alert on successful `ScheduleKeyDeletion` events for
keys still needed by a deployment. Running enclaves can still sign, so their health checks
will not detect that the signer can no longer be restored. Use
[registry controls](../contracts/README.md#expiry-and-policy-changes) to stop receipt acceptance.
[KMS events in CloudTrail](https://docs.aws.amazon.com/kms/latest/developerguide/logging-using-cloudtrail.html).

### Identify a key left by an interrupted boot

1. Wait for all other boots that create sealed keys to finish so their files can be checked.
2. Read the signer and boot start time from `FILE.lock` or retained stderr. If no ARN was
   recorded, use `aws kms list-keys` and `aws kms describe-key` in the original account and
   region to find keys with that signer's description created at or after the start time.
   Listing requires `kms:ListKeys`. A signed creation request can still be pending at the
   first lookup. The ARN appears in the boot log only if the enclave subsequently named the key.
3. Check every sealed file, backup and pending file for that KMS key. Schedule deletion only
   for a uniquely identified, unused key. Add `--created-since SECONDS` to the command above
   with the recorded boot start time. If AWS is unavailable or the key's identity or use is
   uncertain, retain the record for investigation.
