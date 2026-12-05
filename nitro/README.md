# The zkvm-tee enclave images for AWS Nitro Enclaves

This directory builds a Nitro enclave image (EIF) for each zkVM: its coordinator and worker, on
`distroless/base-nossl`, with a Linux kernel and an init that it also builds from source. The
build is reproducible, so anyone can rebuild an image from the sources and compare its PCRs with
the [published measurement](#current-measurements). Each
[release](https://github.com/datachainlab/zkvm-tee/releases) carries the images that its tag builds,
`zkvm-tee-risc0-nitro-enclave.eif` and `zkvm-tee-sp1-nitro-enclave.eif`, whose SHA-256 are those
of `risc0/eif.sha256` and `sp1/eif.sha256` at the tag.

## Build

```sh
make -C nitro eif ZKVM=risc0   # build/risc0/zkvm-tee-nitro-enclave.eif and describe-eif.json, risc0/pcrs.json and eif.sha256
make -C nitro eif ZKVM=sp1     # build/sp1/zkvm-tee-nitro-enclave.eif and describe-eif.json, sp1/pcrs.json and eif.sha256
make -C nitro platform-check   # the diagnostic EIF evaluates, and the image's ramdisk and platform/image-config.jq pass their tests
```

`eif` requires `ZKVM`, and `make eif` from the repository root runs it for both zkVMs;
`platform-check` and `kernel-config` work on the [platform](#the-platform), which both EIFs share.

The build has two stages. Docker builds the application's container image
([`docker/ZKVM.Dockerfile`](docker)) and writes it, and its file system with its layers applied, as
two tarballs. Nix then builds the [platform](#the-platform) and packs it with the image into the
EIF ([`eif.nix`](eif.nix)). Nix runs in a container of the `nixos/nix` image (`NIX` in the
[Makefile](Makefile)) and keeps its store in a Docker volume named after the image's digest,
`zkvm-tee-nix-DIGEST`. The store caches what builds fetch or make, each build's image among them,
and no build removes it: `docker volume rm` does, and the next build fetches or makes what it needs
again. Nix builds the platform from source, with tools, such as the compilers, that it fetches
prebuilt from nixpkgs' binary cache, `cache.nixos.org`, under the cache's signing key.

Every input is pinned: the base images and the Nix image by digest, the toolchain by version, the
enclave's dependencies by its workspace's lockfile, and every tool and source of the platform by
the hash of a [nixpkgs](platform/nixpkgs.nix) release and their own hashes. The image's build
vendors the dependencies and pulls the base images first; the Rust build in the container then
runs without network, with fixed file times and modes. The same sources give the same EIF, byte
for byte, and so the same PCR0–2, whatever the checkout's umask. The image holds the zkVM's
executor and no prover, and the command that starts the coordinator is part of it, so PCR2
measures that command with the binaries.

The EIF has two ramdisks, as AWS's init expects them. The first holds the init. The second holds
the image's file system under `rootfs/`, and the image's command (`CMD`) and environment, which the
init starts there ([`platform/image-config.jq`](platform/image-config.jq)). Every file in both is
owned by root and has the same mtime; its mode records only whether it is executable, as Nix's store
does: a regular file has mode 0644 or 0755, a directory 0755, and a symbolic link 0777. The build
refuses an image that the init would not start as its configuration says: one with an entrypoint, a
user other than root, a working directory other than `/`, no command, or an entry of its command or
environment that is not one line. It also refuses a file that is not a directory, a regular file or
a symbolic link, such as a device or a FIFO; a file of 4 GiB or more, which the ramdisk's format
cannot hold; a name or link target that is not ASCII; a link target that starts with `./` and goes
on, which the ramdisk's writer would shorten; and anything but a directory where the init mounts
(`/dev`, `/proc`, `/run`, `/sys` and `/tmp`).

An image's build takes the shared libraries that an enclave is built from, the zkVM's own
libraries (`ZKVM/crates/ZKVM`, `core` and `exec`) and its enclave workspace, without their
`tests` directories, and the root's and the zkVM's workspace manifests and `rust-toolchain.toml`.
It takes neither the host's libraries nor the zkVM's test tools, and compiles none of the unit
tests among the sources it takes.

Each EIF's PCRs, `ZKVM/pcrs.json`, and its SHA-256, `ZKVM/eif.sha256`, which also covers the
metadata that no PCR measures, are committed with the sources they were built from, so that a
change to either shows in `git diff`. CI ([`nitro-eif.yml`](../.github/workflows/nitro-eif.yml))
rebuilds both EIFs when their inputs change and fails if either differs from the committed one.

The build needs Docker with BuildKit 0.13 or later (Docker 26 or later) and the containerd image
store, and on the host Cargo (`cargo vendor`), GNU coreutils (`cp --parents`, `sha256sum`) and
`jq`; it needs no Nix on the host. With a Docker that lacks them, create a `docker-container`
builder and name it in `BUILD_FLAGS`:

```sh
docker buildx create --name zkvm-tee --driver docker-container --driver-opt image=moby/buildkit:v0.25.2@sha256:0f63d66f8d2de0bd16438284831a3e9ee6ca7cd57b6eb3ed6e38a7a456590fa7
make -C nitro eif ZKVM=risc0 BUILD_FLAGS="--builder zkvm-tee"
```

## The platform

PCR1 measures the kernel, its command line and the first ramdisk, which are the same in both
zkVMs' EIFs; so is PCR1.

- The kernel is a release of Linux's 6.18 longterm series, from kernel.org's tarball, pinned
  by version and SHA-256 ([`platform/kernel/source.nix`](platform/kernel/source.nix)), without
  patches or modules. Its configuration, [`platform/kernel/config`](platform/kernel/config), is what
  `allnoconfig` makes with the settings of
  [`platform/kernel/config.fragment`](platform/kernel/config.fragment), which says why each is
  there, including each that turns off a CPU mitigation or a setting that the release turns on by
  default. The build stops if the fragment makes another configuration, so that a change to the
  fragment, the release or the compiler shows in the committed one: after such a change,
  `make -C nitro kernel-config` writes it anew.
- The kernel has the NSM's driver built in, and no other hardware RNG driver: the NSM is the
  hardware RNG that feeds the kernel's random number generator, and the coordinator checks that
  it is the kernel's current one (`rng_current`) before it draws a key. The command line,
  [`platform/kernel/cmdline`](platform/kernel/cmdline), credits neither the processor's random
  numbers nor a boot loader's.
- The init is AWS's `init.c` of
  [aws-nitro-enclaves-sdk-bootstrap](https://github.com/aws/aws-nitro-enclaves-sdk-bootstrap),
  unchanged ([`platform/init`](platform/init/default.nix)), linked statically with musl.
- `eif_build`, which writes the EIF and computes its PCRs, is that of
  [aws-nitro-enclaves-image-format](https://github.com/aws/aws-nitro-enclaves-image-format)
  v0.8.1 ([`platform/eif-build`](platform/eif-build/default.nix)).

[`diag/`](diag/default.nix) builds an EIF that prints what a Nitro enclave's machine offers the
platform's kernel, to run as a debug enclave when the platform changes. It is never registered.

## Files

This directory keeps two kinds of file:

- The repository's own: the [Makefile](Makefile), the Dockerfiles ([`docker/`](docker)), the Nix
  files, the kernel's settings ([`config.fragment`](platform/kernel/config.fragment)) with their
  check ([`check-config.sh`](platform/kernel/check-config.sh)) and its command line
  ([`cmdline`](platform/kernel/cmdline)), `image-config.jq`, and `diag/`.
- Generated: the kernel's configuration, `platform/kernel/config`; `eif_build`'s lockfile,
  `platform/eif-build/Cargo.lock`, which fixes its dependencies, since its repository has none;
  and each EIF's PCRs and SHA-256, `ZKVM/pcrs.json` and `ZKVM/eif.sha256`.

Nix fetches the other sources by their hashes, and no copy of them is kept: Linux's tarball,
AWS's `init.c`, `eif_build` and nixpkgs, which holds every tool of the build.

## Run

[Running on Nitro](../docs/NITRO.md) covers the host, starting an enclave from the EIF and
admitting it by its measurement, Guest execution, KMS sealing and teardown. The
[security model](../docs/SECURITY.md) explains what admission and receipt verification guarantee.

## Current measurements

| zkVM release | Measurement digest | PCR0–2 |
| --- | --- | --- |
| RISC Zero 3.1.0 | `b28d4b611714f1d10f294ae20462f3aa325f5c48ff5615048b2f83807ca99ab2` | [`risc0/pcrs.json`](risc0/pcrs.json) |
| SP1 6.10.0 | `33ddf8e4c2ea023e741e776b7ebf3c115f6ac8761aabc436f5e0d6b664f749e0` | [`sp1/pcrs.json`](sp1/pcrs.json) |

The measurement digest is `keccak256` of the zkvm-tee Nitro domain and PCR0–2.
`zkvm-tee nitro measurement describe-eif.json` computes it; `describe-eif.json` holds the PCRs of
`pcrs.json` under `Measurements`.

A key sealed with KMS can be restored only by an enclave with the same PCR0–2, so a change to
the PCRs needs new signing keys ([key sealing](../docs/NITRO.md#seal-a-signing-key-with-kms)).
