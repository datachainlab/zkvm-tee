# The zkvm-tee Nitro enclave image for RISC Zero: the coordinator and worker on
# distroless/base-nossl.
#
# Built offline from RISC Zero's enclave workspace and its vendored dependencies. Every input is pinned:
# base images by digest, the toolchain by version, the dependencies by Cargo.lock. With a fixed
# SOURCE_DATE_EPOCH and rewritten layer timestamps, the same sources give the same image, and
# nitro-cli the same PCRs.

FROM rust:1.100.0-bookworm@sha256:ade39a710ef85f3506cffcfec3e8a24ba090badef1dff2fb798f71d878833fea AS builder
ARG SOURCE_DATE_EPOCH
# rust-toolchain.toml also names rust-src, rustfmt and clippy, which this image lacks and the
# build does not need; name the same toolchain directly so that rustup downloads nothing.
ENV RUSTUP_TOOLCHAIN=1.100.0 \
    CARGO_INCREMENTAL=0 \
    CARGO_NET_OFFLINE=true \
    CARGO_PROFILE_RELEASE_STRIP=symbols \
    RUSTFLAGS="--remap-path-prefix=/build=/zkvm-tee" \
    SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH}
WORKDIR /build
COPY . .
# One build for each binary: a joint build would unify the features of their shared dependencies
# and give the coordinator the worker's executor.
RUN --network=none \
    cargo build --manifest-path risc0/enclave/Cargo.toml --frozen --release \
      -p zkvm-tee-risc0-nitro-enclave \
 && cargo build --manifest-path risc0/enclave/Cargo.toml --frozen --release \
      -p zkvm-tee-risc0-worker-bin \
 && install -D -m 0755 -t /out/usr/local/bin \
      risc0/enclave/target/release/zkvm-tee-risc0-nitro-enclave \
      risc0/enclave/target/release/zkvm-tee-risc0-worker \
 && find /out -exec touch -h -d "@${SOURCE_DATE_EPOCH}" {} +
# The context's files keep their checkout's modes, which the umask decides. The image copies this
# one, so it gets a fixed mode here: the image, and so the PCRs, are then the same on every machine.
RUN --network=none chmod 0644 crates/kms/amazon_roots.LICENSE

# Rust unwinding needs libgcc_s; the other C++ and TLS libraries in cc are unused.
FROM gcr.io/distroless/cc-debian12@sha256:e5d81ddde149641e2a9ba55be4545bc125c67de07508b03ba4c22e6eb0ded5aa AS runtime-libs

FROM gcr.io/distroless/base-nossl-debian12@sha256:e35893f8ca1cabfbd60394af94899c20930c4615355adf97c5da660a51b61bca
COPY --from=runtime-libs /lib/x86_64-linux-gnu/libgcc_s.so.1 /lib/x86_64-linux-gnu/libgcc_s.so.1
COPY --from=runtime-libs /usr/share/doc/gcc-12-base/copyright /usr/share/doc/gcc-12-base/copyright
COPY --from=builder /out/ /
COPY --from=builder /build/crates/kms/amazon_roots.LICENSE /usr/share/doc/zkvm-tee-kms/copyright
# The command is measured with the image (PCR2): the vsock port and the worker are fixed here.
CMD ["/usr/local/bin/zkvm-tee-risc0-nitro-enclave", "--port", "5005", "--worker", "/usr/local/bin/zkvm-tee-risc0-worker"]
