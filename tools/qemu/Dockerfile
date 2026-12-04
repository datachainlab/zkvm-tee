# The QEMU test tools (README.md) and a QEMU that they support, in one image, which holds no EIF
# and not the zkvm-tee command line. Build it from the repository's root: make qemu-image.
#
# Every input is pinned: the base images by digest, the Rust dependencies by the tools' lockfile
# and the revision that vsock/build.sh names, and Ubuntu's packages by a snapshot of its archive.

# The toolchain that rust-toolchain.toml names.
FROM rust:1.100.0-bookworm@sha256:ade39a710ef85f3506cffcfec3e8a24ba090badef1dff2fb798f71d878833fea AS toolchain

FROM toolchain AS builder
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
LABEL org.opencontainers.image.title="zkvm-tee-qemu" \
      org.opencontainers.image.description="Runs a zkvm-tee EIF as an enclave in QEMU, with an NSM that signs under the simulation root: its documents prove nothing."
# Ubuntu 26.04's QEMU, 10.2, which has the vhost-user device that carries the NSM (README.md).
# The snapshot service answers over HTTPS alone, and this image has no CA certificates: apt takes
# the toolchain's. tini passes signals on to the launcher's process group, which holds QEMU and
# the vsock backend.
ARG SNAPSHOT=20261204T000000Z
ARG DEBIAN_FRONTEND=noninteractive
RUN --mount=type=bind,from=toolchain,source=/etc/ssl/certs/ca-certificates.crt,target=/run/ca.crt \
    printf '%s\n' \
      'Types: deb' \
      "URIs: https://snapshot.ubuntu.com/ubuntu/${SNAPSHOT}" \
      'Suites: resolute resolute-updates' \
      'Components: main universe' \
      'Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg' \
      > /etc/apt/sources.list.d/ubuntu.sources \
 && apt-get -o Acquire::https::CaInfo=/run/ca.crt update \
 && apt-get -o Acquire::https::CaInfo=/run/ca.crt install --yes --no-install-recommends \
      qemu-system-x86 tini \
 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /out/ /
# Not root by default: docker run --user names the owner of the enclave's directory (README.md).
USER 65532:65532
ENTRYPOINT ["tini", "-g", "--", "zkvm-tee-qemu"]
