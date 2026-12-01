#!/bin/sh
# Builds rust-vmm's vhost-device-vsock with the change in vhost-device-vsock.patch, into
# DIRECTORY/vhost-device-vsock.
#
# QEMU gives an enclave its vsock through this program, whose host side is Unix sockets. As it
# is released, it takes only CID 2 for the host. A Nitro enclave reaches its parent instance at
# CID 3: the enclave's init sends its heartbeat there, and the enclave its KMS connections.
#
# Usage: build.sh DIRECTORY
set -eu
REVISION=a5f3d6ea24f5051c756e83b33f58f50618661765
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
rm -rf "$out/source"
git init -q "$out/source"
git -C "$out/source" fetch -q --depth 1 https://github.com/rust-vmm/vhost-device "$REVISION"
git -C "$out/source" checkout -q FETCH_HEAD
test "$(git -C "$out/source" rev-parse HEAD)" = "$REVISION"
git -C "$out/source" apply "$here/vhost-device-vsock.patch"
cargo build --manifest-path "$out/source/Cargo.toml" --locked --release -p vhost-device-vsock \
  --target-dir "$out/target"
cp "$out/target/release/vhost-device-vsock" "$out/vhost-device-vsock"
