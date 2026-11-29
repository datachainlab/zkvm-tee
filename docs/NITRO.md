# Running zkvm-tee on AWS Nitro Enclaves

This guide covers the parent instance, enclave initialization, Guest execution and its limits,
the host server, optional KMS sealing, the replacement of signing keys, and diagnosis.
[Building the EIF](../nitro/README.md) documents the reproducible image and its current
measurements. [How zkvm-tee works](HOW_IT_WORKS.md) explains the execution receipts produced by
the enclave. Read the [security model](SECURITY.md) before choosing which measurements or signing
keys to trust. To try the commands without an instance, use
[local simulation](DEVELOPMENT.md#local-simulation), whose documents prove nothing.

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
`nitro/build/risc0/` and `nitro/build/sp1/` ([Building the EIF](../nitro/README.md)).

Build the CLI on the parent or on a system whose executable ABI it supports. Copy
`zkvm-tee-nitro-enclave.eif` and `describe-eif.json` from the directory of the zkVM you will run
to the parent. Review the expected PCRs independently of the machine that will host the enclave.
Computing a measurement from an untrusted build's metadata does not establish that it is an
allowed image.

`DIGEST`, `REGION`, `ACCOUNT`, `KMS_KEY_ARN`, and `ENCLAVE_ID` below are placeholders for your
deployment. `init --kms` with a new sealed file and `sealing delete-kms-key` change AWS
resources: the first has the enclave create a KMS key, and the second schedules a key's deletion.

## Start and admit an enclave

On the parent:

```sh
zkvm-tee nitro measurement describe-eif.json
nitro-cli run-enclave --eif-path zkvm-tee-nitro-enclave.eif \
  --cpu-count 2 --memory 4096 --enclave-cid 16
for i in $(seq 120); do
  zkvm-tee nitro status vsock:16:5005 2>&1 | grep -q 'waits for Init' && break
  sleep 1
done
zkvm-tee nitro init vsock:16:5005 --measurement DIGEST --document generation.cbor
```

`measurement` prints the image's measurement digest, `DIGEST` below: compare it with the
[published measurement](../nitro/README.md#current-measurements). An enclave's address is the CID
given to `run-enclave` and port 5005, which the image fixes. The enclave may not listen yet when
`run-enclave` returns, and these commands do not retry, so the loop waits until it answers.

Keep the enclave ID returned by `run-enclave` for teardown. The enclave waits for `init` before
generating its signing key. Without KMS, each new enclave boot generates a new key; a key that
must outlive its enclave has to be [sealed](#seal-a-signing-key-with-kms) from the first `init`.

`--document` saves the generation document, the enclave's identity: the measurement it runs and
its signing key. Keep it: the enclave returns it to `init` only, and does not serve it again.
[Registration](../contracts/README.md#registration) takes it, and `identity` reads it on any
machine, without the enclave:

```sh
zkvm-tee nitro identity generation.cbor --measurement DIGEST
zkvm-tee nitro identity --sealed signing-key.sealed     # the document a sealed key holds
zkvm-tee nitro status vsock:16:5005
```

`init` and `identity` verify the document under the AWS Nitro root and print the measurement and
signer. The `kms_sealed` field tells whether the enclave sealed the signing key at generation
with a KMS data key. With `--measurement`, the command also checks that the document names the
given measurement digest. The registry's `maxAgeMs` policy determines the key's lifetime
([replace a signing key](#replace-a-signing-key)). `status` checks the enclave's protocol and
reports its load ([check an enclave](#check-an-enclave)); before `init` it fails with the enclave's
answer that it waits for `Init`.

Do not use `--debug-mode` for an enclave whose receipts a production application trusts.
Debug mode produces zero PCR0–2 and does not identify the release image.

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
prints it) that this key signed it; it prints nothing of an answer that fails these checks, and
writes none of its files. It does not admit that key or verify a RISC Zero proof. A consuming
application must enforce its own expected image ID, current signer policy, and a zkVM proof of the
same statement
([integrate receipt verification](../contracts/README.md#integrate-receipt-verification)).
`--claim-document FILE` also writes the
[claim document](SECURITY.md#1-the-statement-being-authenticated), which attests the claim
without the signing key.

An SP1 enclave takes `--zkvm sp1`. Its program reads one buffer per `sp1_zkvm::io::read`, each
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
they wrote with their sizes. Notes for a person, such as an unadmitted signer, go to stderr.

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
files. A verifier judges the peer's evidence by the registry's current `maxAgeMs`, so with a
finite key lifetime a peer claim does not stay usable indefinitely
([expiry, revocation and updates](SECURITY.md#8-expiry-revocation-and-updates)).

## Execution limits

The image fixes these limits, and no request can raise them. An execution past one fails without
a receipt.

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
as it has vCPUs, answers any other that it is busy, and keeps at most 64 connections open.

## Worker memory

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
- When the enclave runs out of RAM, its kernel refuses the allocation that would exceed it, and
  the process that asked aborts. That is usually the worker whose execution grew: its request
  fails without a receipt, and the coordinator serves the next one. A coordinator whose own
  allocation is refused aborts as well, and the enclave stops serving.
- A 4096 MiB enclave leaves one worker about 3.6 GiB; workers that run at once share it.
- A worker takes more than its Guest's memory: RISC Zero's worker for 64 MiB of Guest memory
  needs a data limit above 64 MiB, and 256 MiB suffices.

Size `--memory`, and the number of requests you send to one enclave at once, for the executions
that may run together, besides the coordinator; with data limits, allow for their sum and for
each worker's memory outside its limit. A request that fails for lack of memory returns no
receipt: send it again, alone if needed. If the coordinator stops, start the enclave again; with
KMS sealing it restores the same signing key, which stays registered.

## Host server

`zkvm-tee nitro serve` is the host in front of one enclave. It boots a waiting enclave with
the same [sealing options](#first-boot-and-restoration) as `init`, keeps its generation document
in `--document`, and serves it only if the document verifies and names `--measurement`.
If the enclave runs already, it reads the document kept from its boot, or the one in `--sealed`.

```sh
zkvm-tee nitro serve vsock:16:5005 --zkvm risc0 --measurement DIGEST \
  --programs programs.json --document generation.cbor --listen 127.0.0.1:8080
```

The programs file names the programs the server runs, with the limits it gives each execution:
the worker's data limit and the execution limit. `max_cycles` bounds RISC Zero user cycles;
for SP1 it bounds executed instructions, including unconstrained execution. SP1's reported
`cycles` exclude unconstrained execution, and its request-wide cycle budget uses that reported
count. The image's [execution limits](#execution-limits) apply to every execution, and a
`max_cycles` above them has no effect. Paths are relative to the file. An `untrusted` entry lets a
request carry its own ELF, under the limits it sets, both required; without it the server runs
only its named programs. A client cannot raise a limit.

```json
{
  "programs": [
    {"name": "leaf", "elf": "guests/leaf.elf"},
    {"name": "probe", "elf": "guests/probe.elf", "max_data_bytes": 268435456}
  ],
  "untrusted": {"max_data_bytes": 268435456, "max_cycles": 50000000}
}
```

The API is JSON:

- `GET /health`: `200` if the enclave answered the server's last check, within the last 15
  seconds; `503` if not. The server checks every five seconds, so the route takes no token and its
  requests never reach the enclave.
- `GET /v1/identity`: the generation document in base64, its measurement, signer, issue time
  and the same `kms_sealed` flag as `nitro identity --json`.
- `GET /v1/status`: the enclave's status, and the server's executions and their limit.
- `POST /v1/attest` with `{"program": "leaf", "stdin": [...], "peers": [...],
  "claim_document": true}`, or `{"program": {"elf": ...}, ...}` under `untrusted`, where the ELF,
  each standard input and each peer file are base64; RISC Zero also takes `args`, an array of
  strings, and `env`, an array of `["NAME", "VALUE"]` pairs. The answer has the fields of
  `nitro attest --json`, in hex: `journal` and `public_values` without a prefix, `seal` and
  `signer` after `0x`. The claim document and peer claim, when asked for, are base64.
  `ethereum verify` takes `journal` or `public_values` as they are, and `seal` followed by the
  zkVM proof.

The server checks that every receipt is signed by the identity's key. A request that fails has
one of these answers:

| Status | Body | Meaning |
| --- | --- | --- |
| 400 | `{"error": ...}` | A program the server does not run, a field that is not base64, or an execution that the enclave's zkVM does not take |
| 400 | Plain text | The body is not valid JSON |
| 401 | `{"error": ...}` | No known token |
| 403 | `{"error": ...}` | Without `--token-file`, a `Host` that names no loopback address |
| 413 | Plain text | The body is over `--max-body-bytes` (64 MiB), in which base64 takes a third more than the bytes it carries |
| 415 | Plain text | The `Content-Type` is not `application/json` |
| 422 | `{"error": ...}` | The enclave refuses the request, or its execution fails |
| 422 | Plain text | A field is unknown or has the wrong type |
| 500 | `{"error": ...}` | The server failed |
| 502 | `{"error": ...}` | The enclave cannot be reached, reports a protocol, platform or internal failure, or answers with another key |
| 503 | `{"error": ...}` | `--max-concurrent` executions (1) run already, or the enclave is busy; the answer has `Retry-After` |

Size the enclave for `--max-concurrent` executions ([Worker memory](#worker-memory)).

With `--token-file`, every `/v1` request needs `Authorization: Bearer TOKEN`, one of the file's
lines; without it the server listens on a loopback address only, and takes only requests whose
`Host` names a loopback address, so that a page in a browser on the machine cannot reach it
through DNS rebinding. `--cors-allow-origin` lets browsers of an origin call it. The server speaks plain HTTP: put TLS in front of it. `Init` and
KMS never reach the API, and the enclave's port should not be exposed: the enclave has no client
authentication. `RUST_LOG` sets the log level (default `info`).

## Seal a signing key with KMS

Sealing lets a new enclave of the same image restore the signing key and its original generation
document. It does not refresh that document, extend a registry expiry, or undo revocation.

An enclave seals a new signing key under a KMS key that it creates for that key. The KMS key's
policy, which the enclave gives it in the creating call, releases data keys only to an enclave
attested with the same PCR0–2, only for the key's own AWS account, and denies every change to
itself; `zkvm-tee nitro sealing policy ACCOUNT describe-eif.json` prints it. The enclave seals
under no KMS key that its host names, and asks for its data keys under the encryption context
`zkvm-tee=sealing`: KMS opens for it only what was encrypted under that context, which is
[kept for sealing](#permissions).

The host stores the encrypted signing key and the wrapped data key in the sealed file.
Restoration needs both that file and access to KMS. Once booted, the enclave signs receipts
locally. A registry deployed with `--no-kms-sealed-keys` refuses these signing keys
([registration](../contracts/README.md#registration)).

### Permissions

The parent signs the enclave's KMS requests using AWS credentials from its environment or,
if absent, its EC2 instance role through IMDSv2. Prefer an instance role so no credentials need
to be copied to the host. The enclave tags each KMS key it creates `zkvm-tee=sealing`, by which
the role's IAM policy can name them. Restoring a sealed key takes the second statement's
`kms:Decrypt`, and sealing a new one the first two statements:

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

Replace `REGION` and `ACCOUNT`. Attach the role through an EC2 instance profile. The role's trust
policy must permit EC2 to assume it.

With these statements the role creates KMS keys in `REGION` with that tag alone, obtains data
keys of the keys that carry the tag only under an encryption context with the sealing pair, and
cannot put the tag on an existing key that does not carry it. The tag is therefore the role's
permission, and IAM compares its name without regard to case: give it, in any spelling, to no
key of another use. KMS tells a data key of sealing from one of another use by the encryption
context alone: on every KMS key that the signing credentials may use, whatever their policy,
keep the context `zkvm-tee=sealing` for sealing. IAM does not limit the policy of a key that the
role creates, so the role can create keys of its own besides those that enclaves create; a
parent that is to create none gets the second statement alone, and another machine signs the
boots that seal new keys.

A parent without credentials can leave the signing to another machine. There,
`zkvm-tee nitro sealing signer LISTEN --region REGION --measurement DIGEST` signs, with the
machine's AWS credentials, the requests that are for an enclave of that measurement, each in
the form an enclave gives it in that account and region: the creation of a KMS key with that
image's key policy, and a data key for sealing whose recipient is an enclave that attests the
measurement under the AWS Nitro root. It refuses every other request. On the parent, `init`
takes its address as `--signer ADDRESS`, and passes it only the requests of an enclave of its
own `--measurement`. What the signer signs is decided by the signer's `--measurement`, for
whoever reaches its port: name there the images whose enclaves are to seal keys, and no other.
The port has no authentication or encryption: whoever reaches it can have such keys created,
and data keys issued that only such an enclave reads. It therefore listens only on a loopback
address: reach it through a tunnel such as SSH.

### First boot and restoration

The enclave establishes TLS to KMS through a vsock port of the parent, 8000 unless
`--proxy-port` names another. While `init --kms` boots the enclave, it listens on that port for
the enclave's connections and relays them to the KMS endpoint of the region, port 443, as
AWS's `vsock-proxy` would; no separate proxy needs to run. It accepts connections only from the
enclave's CID. If a `vsock-proxy` already serves the port, pass `--external-proxy`: without it,
`init` cannot listen on the port and fails.

The relay and request signer do not receive plaintext data keys, and cannot change a request or
its answer: the enclave terminates TLS with KMS. For `GenerateDataKey` and `Decrypt`, KMS checks
the recipient attestation and returns the data key encrypted to the enclave's recipient key, as
described in [AWS KMS attestation](https://docs.aws.amazon.com/enclaves/latest/user/kms.html).

Start a new, uninitialized enclave, then run this command on the parent:

```sh
zkvm-tee nitro init vsock:16:5005 --measurement DIGEST --kms REGION \
  --sealed signing-key.sealed --document generation.cbor
```

`--kms` needs `--measurement`: `init` signs the enclave's KMS requests, or passes them to a
signer, only for an enclave of that image, since the enclave at an address is not known before
it has booted and the credentials may reach other KMS keys.

For a first boot, `init` takes an exclusive lock on `signing-key.sealed.lock` before the enclave
creates a KMS key. A competing first boot using the same local path fails immediately. The enclave
seals its signing key using KMS in `REGION` and the account of the signing credentials. The CLI
writes the result to `signing-key.sealed.pending` and publishes it as `signing-key.sealed`
with a hard link, preserving existing files. Use a directory that supports file locks,
hard links and directory sync. Reserve the two sibling names for the CLI. With local
signing, `init` gets the account from IMDS for an instance role or from STS through the AWS
CLI for environment credentials.

Before putting the first instance into service, save the sealed file under a new version in
your existing off-instance storage and verify that you can retrieve it. It contains the KMS
key identifier, wrapped data key, encrypted signing key and original generation document.
Record the version, expected signer and measurement in your deployment configuration.
The same image can generate several different signers.

On a replacement instance, fetch that version of the file and start an enclave with the same
PCR0–2. Use the original KMS account and region, with permission to decrypt the existing key.

```sh
zkvm-tee nitro init vsock:16:5005 --measurement DIGEST --kms REGION \
  --sealed signing-key.sealed --restore-signer SIGNER --document generation.cbor
```

`--restore-signer` requires the sealed file for the named signer. A missing file or mismatched
identity stops the handoff before a KMS key can be created. Use the same option with
`nitro serve` when it manages the enclave. The original registration and expiry apply on the
replacement instance.

`restored from FILE, as the enclave answered` means the data-key unwrapping was signed and the
enclave returned the stored document. Before switching traffic, [execute](#execute-a-guest) a
Guest with `nitro attest --signer SIGNER` and a fresh unpredictable value. Send this request
from the replacement parent directly to its enclave's vsock. A shared endpoint could forward
the challenge to the old enclave, which can still sign with the same key.
Check the expected program and the value (or its digest) in the signed journal or SP1 public
values, then check that the signer is active in each registry you use. A previous receipt can
have the same public output even when its input differs.

### Recover an interrupted first boot

Before releasing the signature for `CreateKey`, the CLI saves the signing account, region, boot
start time and signer in `FILE.lock`. When the enclave first names a KMS key in a data-key
request, the CLI adds its ARN. A process exit releases the OS lock. A nonempty record or a
leftover `FILE.pending` stops a fresh creation at that path. An empty `FILE.lock` is normal
after success. Only the completed sealed file needs to be transferred to a replacement instance.

1. Stop first-boot attempts for this path, including automatic restarts. Preserve the record
   and any copies of `FILE` and `FILE.pending`. A pending file may be incomplete. Check each
   candidate with `zkvm-tee nitro identity --sealed CANDIDATE --measurement DIGEST` and compare
   its signer to the recorded signer. Test a matching copy using `--restore-signer` on the same
   image and the fresh challenge above. Back up the verified sealed file and keep its KMS key.
2. If no complete copy survives, the KMS key alone cannot restore the signing key. Reconcile the
   interrupted request in the recorded account and region. Terminate the interrupted enclave by
   its ID. A first lookup may precede completion of an already signed request. Follow
   [key retirement](#teardown-and-key-retirement). Preserve the evidence if a key's identity or
   use is uncertain. Once reconciliation is complete and all writers are stopped, archive the
   record, move any leftover pending file aside and truncate the lock file in place before
   retrying creation. Leave the lock file at its original path.

## Replace a signing key

A registered key expires at the time the registry fixed when it registered: its document's issue
time plus `maxAgeMs`, which `ethereum deploy` sets to 30 days unless told otherwise
([expiry and policy changes](../contracts/README.md#expiry-and-policy-changes)). Nothing extends
that time: a key registers once, and restoring it keeps its original document. A receipt is
accepted only while its signer is active, so replace a key early enough for the receipts it
signed last to be verified. `zkvm-tee ethereum signer --registry ADDRESS SIGNER` reads a key's
expiry, and nothing replaces a key by itself: watch that time.

A registry deployed with `--no-key-expiry` keeps its keys until they are revoked, their measurement
is disallowed or the registry is paused. Replace a key the same way when you retire it.

To replace a key, start a new enclave of the same EIF beside the old one, wait for it as in
[start and admit an enclave](#start-and-admit-an-enclave), and give it a new sealed file, for
which it creates a new KMS key:

```sh
nitro-cli run-enclave --eif-path zkvm-tee-nitro-enclave.eif \
  --cpu-count 2 --memory 4096 --enclave-cid 17
zkvm-tee nitro init vsock:17:5005 --measurement DIGEST --kms REGION \
  --sealed signing-key-2.sealed --document generation-2.cbor
```

[Register](../contracts/README.md#allow-an-enclave-image-and-register-its-key) the new document,
move clients to the new enclave, and [terminate](#teardown-and-key-retirement) the old one. Two
enclaves at once need room for both in the allocator; with room for one, terminate the old enclave
first and accept the interruption.

The old key stays active until it expires, and in a registry without key expiry for good; an
enclave with the same PCR0–2 can restore it from its sealed file. Once the receipts it signed
need no longer be accepted, revoke it with `zkvm-tee ethereum revoke --registry ADDRESS SIGNER`
([registry policy](../contracts/README.md#registry-policy)).

Moving to an image with a different set of PCR0–2 takes the same steps with the new EIF, after
the registry's policy role allows its measurement.
If the new image's key documents take a format that the registry's contracts do not read, deploy
a registry and verifiers that read it, as below for another circuit, and move to them. Disallow
the old measurement once its keys are out of use. If the image's
[zkVM release](../README.md#supported-zkvm-releases) changes the Guest's identity (image ID or
program verifying key), make the application expect the new one. If the release's proofs need
another Groth16 verifier, the image needs a zkvm-tee verifier with that `INNER`, and, if the
circuit changed, a registry of its own
([registry policy](../contracts/README.md#registry-policy)): deploy them, allow the new
measurement and register the new key in the new verifier's registry, and move the application to
the new verifier. `ethereum deploy` always creates a registry: to keep the current one, deploy the
zkvm-tee verifier alone, passing that registry and the new `INNER` to its constructor, and check
`INNER` as [its deployment](../contracts/README.md#deploy-a-registry-and-its-verifier) describes.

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

An enclave's output goes to its console, which only a debug enclave shows. To read it, start the
image with `--debug-mode` and run `nitro-cli console --enclave-id ENCLAVE_ID`. Use that for
diagnosis alone: a debug enclave has zero PCRs, so `--measurement DIGEST` refuses its document and
KMS opens none of the image's sealed keys for it.

| Message | Cause | What to do |
| --- | --- | --- |
| `the enclave waits for Init` | The enclave runs and has no key yet | Run `init` or `nitro serve` |
| `measurement … is not allowed`, from `init --measurement` | The document names another measurement. The enclave has its key already, and `init` saved the document before it checked; the enclave refuses a second `init` | If `--measurement` was wrong, check the saved document with `nitro identity generation.cbor --measurement DIGEST`. If the image was, terminate the enclave and start the right EIF |
| A connection error | The enclave does not listen yet or has stopped, or the address is wrong | Check `nitro-cli describe-enclaves`, and start the enclave again if it stopped |
| `every execution slot is busy` | `capacity` requests are executing | Send the request again later |
| `the worker ran past its 300 s deadline` | The execution reached its [time limit](#execution-limits) | Shorten the execution |
| `the worker ended without an outcome` | The worker stopped, usually for lack of memory | Raise the data limit or `--memory` ([worker memory](#worker-memory)) |
| `cannot listen on the parent's vsock port` | Another process holds the port for KMS | Pass `--external-proxy` if it is a `vsock-proxy`, or choose another `--proxy-port` |
| `no AWS credentials in the environment or from the instance role` | The parent has no credentials | Attach the role ([permissions](#permissions)) |
| `--kms needs --measurement` | `init --kms` has KMS requests signed only for an enclave of a named image | Pass the image's `--measurement DIGEST` |
| `the request is for an enclave of the measurement …, which no --measurement names` | The enclave that asks for a KMS request to be signed is of another image than `--measurement` names: nothing was signed for it, and its boot failed | Check the digest and the image that the enclave was started from, and start a new enclave |
| `the enclave's requests named … as the KMS key that it created`, or `the creation of a KMS key … was signed` | The boot failed after signing a KMS key creation | [Reconcile the boot](#recover-an-interrupted-first-boot) before scheduling deletion or retrying |
| `the enclave booted, and nothing was kept of its answer` | The enclave booted, but its answer could not be verified or saved | Terminate that enclave by ID. For a first boot, [inspect the record and any sealed copies](#recover-an-interrupted-first-boot). For a restoration, check the original file and expected signer before retrying |
| `cannot acquire sealing lock …` or `unfinished sealed key creation for …` | Another writer may hold the lock, or an earlier boot left a recovery record or pending file | Wait for an active writer. For an interrupted boot, [reconcile the sealed file and its KMS key](#recover-an-interrupted-first-boot) before retrying |
| `the boot's record of its KMS key could not be written to the standard error` | The CLI could not log a request before returning its signature | Restore stderr and [check for an earlier signed creation](#recover-an-interrupted-first-boot) before restarting |

## Teardown and key retirement

Terminate each enclave by the ID returned when it was started:

```sh
nitro-cli terminate-enclave --enclave-id ENCLAVE_ID
```

If you ran a `vsock-proxy` of your own (`--external-proxy`), stop it when it is no longer needed.

To retire a sealed key's KMS key, a separately authorized operator can schedule its deletion,
naming the signing key that is retired, from the operator's own records:

```sh
zkvm-tee nitro sealing delete-kms-key KMS_KEY_ARN --signer SIGNER --days 7
```

`zkvm-tee nitro identity --sealed FILE` prints the signer and the KMS key that a sealed file
names. A file does not prove which KMS key is its own, so the command first reads the key's
description from KMS and refuses a key whose description does not name `SIGNER` as an enclave
names the signing key that it creates a KMS key for. With `--created-since SECONDS`, it also
refuses a key that KMS created before that Unix time. Pass it for a key that a boot left
without a sealed key: the key and the signer are then what the enclave's requests named, and
the key that the boot created is no older than the boot. A key that another boot sealed under
meanwhile is as young, and is in use: a sealed key names it, which that boot writes only when
it ends. So before you delete a key that a boot left, wait until no other boot of yours that
seals a new key is running (an `init --kms` or a `nitro serve --kms` whose sealed file did not
exist yet). Check your sealed files, backups and pending files for that key. For an interrupted
boot, use the start time from `FILE.lock` as `--created-since`. If the record has no ARN, look
for a key with the recorded signer's description and creation time at or after that start time
in the recorded account and region (`aws kms list-keys` and `aws kms describe-key`). Schedule
deletion only after identifying an unused key. If several candidates remain possible or AWS
cannot be queried, retain the record for investigation.
Searching the account's keys needs `kms:ListKeys`. The deletion command needs `kms:DescribeKey`
and `kms:ScheduleKeyDeletion`. Under zkvm-tee's fixed key policy,
deletion cannot be cancelled; scheduling it prevents the restoration of the key sealed under it.
It does not revoke signing keys already active in enclaves or invalidate their receipts by
itself. Use the registry's revocation, measurement policy, or pause controls for receipt
acceptance, as described in the [contract guide](../contracts/README.md).
