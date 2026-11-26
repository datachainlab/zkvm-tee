# zkvm-tee-nitro: the zkvm-tee enclave images for AWS Nitro Enclaves

This directory builds a Nitro enclave image (EIF) for each zkVM: its coordinator and worker, on
`distroless/base-nossl`. The build is reproducible, so anyone can rebuild an image from the
sources and compare its PCRs with the [published measurement](#current-measurements).

## Build

```sh
make -C nitro eif ZKVM=risc0   # build/risc0/zkvm-tee-nitro-enclave.eif, build/risc0/describe-eif.json, risc0/pcrs.json
make -C nitro eif ZKVM=sp1     # build/sp1/zkvm-tee-nitro-enclave.eif, build/sp1/describe-eif.json, sp1/pcrs.json
```

`ZKVM` is required; `make eif` from the repository root runs both commands.

Every input is pinned: the base images by digest, the Nitro CLI (`NITRO_CLI` in the
[Makefile](Makefile)) and the toolchain by version, and the dependencies by the enclave
workspace's lockfile. The build vendors the dependencies and pulls the base images first; the Rust
build in the container then runs without network, with fixed file times and modes, so the same
sources give the same container image and the same PCR0–2, whatever the checkout's umask. The EIF
file itself can differ between builds: compare the PCRs, not the file's SHA-256. The image holds
the zkVM's executor and no prover, and the command that starts the coordinator is part of it, so
PCR2 measures that command with the binaries.

An image's build takes the shared libraries that an enclave is built from, the zkVM's own
libraries (`ZKVM/crates/ZKVM`, `core` and `exec`) and its enclave workspace, without their
`tests` directories. It takes neither the host's libraries nor the zkVM's test tools, and
compiles none of the unit tests among the sources it takes.

`risc0/pcrs.json` and `sp1/pcrs.json` are committed with the sources they were built from, so a
change to the PCRs shows in `git diff`. CI ([`nitro-eif.yml`](../.github/workflows/nitro-eif.yml))
rebuilds both EIFs when their inputs change and fails if the PCRs differ from `ZKVM/pcrs.json`.

The build needs Docker with BuildKit 0.13 or later (Docker 26 or later) and the containerd image
store, and on the host Cargo (`cargo vendor`), GNU coreutils (`cp --parents`, `sha256sum`) and
`jq`. With another Docker, create a `docker-container` builder and name it:

```sh
docker buildx create --name zkvm-tee --driver docker-container --driver-opt image=moby/buildkit:v0.25.2@sha256:0f63d66f8d2de0bd16438284831a3e9ee6ca7cd57b6eb3ed6e38a7a456590fa7
make -C nitro eif ZKVM=risc0 BUILD_FLAGS="--builder zkvm-tee"
```

## Run

[Running on Nitro](../docs/NITRO.md) covers the host, starting an enclave from the EIF and
admitting it by its measurement, Guest execution, KMS sealing and teardown. The
[security model](../docs/SECURITY.md) explains what admission and receipt verification guarantee.

## Current measurements

| zkVM release | Measurement digest | PCR0–2 |
| --- | --- | --- |
| RISC Zero 3.1.0 | `a475fc3f0e27ac5d40c609affa125d9fdcb8023048b2c6ac58f13613da33e7bc` | [`risc0/pcrs.json`](risc0/pcrs.json) |
| SP1 6.10.0 | `1f28fcc077bcc905aa9c28abeaac0cc86402a38303a1d46efaa0373d08b767ef` | [`sp1/pcrs.json`](sp1/pcrs.json) |

The measurement digest is `keccak256` of the zkvm-tee Nitro domain and PCR0–2.
`zkvm-tee nitro measurement describe-eif.json` computes it; `describe-eif.json` holds the PCRs of
`pcrs.json` under `Measurements`.

To seal signing keys with KMS, each different set of PCR0–2 needs a KMS key of its own, so a
change to the PCRs needs a new KMS key
([key sealing](../docs/NITRO.md#seal-a-signing-key-with-kms)).
