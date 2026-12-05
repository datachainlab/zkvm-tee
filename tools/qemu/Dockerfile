# The QEMU test tools (README.md) and a QEMU that they support, in one image, which holds neither
# an EIF nor the zkvm-tee command line. Build it from the repository's root: make qemu-image.
#
# The base images are pinned by digest, and the Rust dependencies by the tools' lockfile and the
# revision that vsock/build.sh names. Ubuntu's packages are those of its archive when the image is
# built: pinning them takes Ubuntu's snapshot service, which every build would then need.

# The toolchain that rust-toolchain.toml names.
FROM rust:1.100.0-bookworm@sha256:ade39a710ef85f3506cffcfec3e8a24ba090badef1dff2fb798f71d878833fea AS builder
ENV CARGO_PROFILE_RELEASE_STRIP=symbols
WORKDIR /build
COPY tools/qemu/vsock tools/qemu/vsock
RUN sh tools/qemu/vsock/build.sh vsock
# The shared libraries that the tools take inherit settings from the root's manifest.
COPY Cargo.toml ./
COPY crates crates
COPY tools/qemu/Cargo.toml tools/qemu/Cargo.lock tools/qemu/
COPY tools/qemu/src tools/qemu/src
RUN cargo build --manifest-path tools/qemu/Cargo.toml --locked --release \
 && install -D -m 0755 -t /out/usr/local/bin \
      tools/qemu/target/release/zkvm-tee-qemu vsock/vhost-device-vsock

FROM ubuntu:26.04@sha256:a8417def3fc37c2d8cf513fe69ef871d415a45a27847779fae461c5047710edd
# GHCR links a package to the repository that `source` names, whose workflows can then push to it.
LABEL org.opencontainers.image.title="zkvm-tee-qemu" \
      org.opencontainers.image.description="Runs a zkvm-tee EIF as an enclave in QEMU, with an NSM that signs under the simulation root: its documents prove nothing." \
      org.opencontainers.image.source="https://github.com/datachainlab/zkvm-tee"
# Ubuntu 26.04's QEMU, 10.2, which has the vhost-user device that carries the NSM (README.md).
# tini passes signals on to the launcher's process group, which holds QEMU and the vsock backend.
ARG DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
 && apt-get install --yes --no-install-recommends qemu-system-x86 tini \
 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /out/ /
# Not root by default: docker run --user names the owner of the enclave's directory (README.md).
USER 65532:65532
ENTRYPOINT ["tini", "-g", "--", "zkvm-tee-qemu"]
