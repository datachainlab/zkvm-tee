# The nixpkgs that builds the enclave's platform: the nixos-26.11 branch at one commit. Its hash fixes
# every tool of the build, the compilers among them.
import (builtins.fetchTarball {
  url = "https://github.com/NixOS/nixpkgs/archive/8ffbc60b79e394393670d18a3c9a6b3d72aac6eb.tar.gz";
  sha256 = "18dri0yp9andi8mm3sp3vas9kyh7anzbl0c01lwzvkn5grsz4743";
}) {
  system = "x86_64-linux";
  config = { };
  overlays = [ ];
}
