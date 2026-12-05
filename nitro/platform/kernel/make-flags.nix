# The make flags of the kernel's configuration and build, which must be the same: the configuration
# records the compiler's version. Like nixpkgs' own kernels, the kernel is compiled and linked with
# the unwrapped compiler and linker, and only the host's tools with the wrapped ones: the wrappers
# add flags of their own, such as a run path into the derivation's output on the vDSO, a shared
# object inside the image.
{ lib, stdenv }:
lib.escapeShellArgs [
  "ARCH=x86_64"
  "CC=${lib.getExe stdenv.cc.cc}"
  "LD=${lib.getExe' stdenv.cc.bintools.bintools "ld"}"
  "AR=${lib.getExe' stdenv.cc "ar"}"
  "NM=${lib.getExe' stdenv.cc "nm"}"
  "OBJCOPY=${lib.getExe' stdenv.cc "objcopy"}"
  "OBJDUMP=${lib.getExe' stdenv.cc "objdump"}"
  "READELF=${lib.getExe' stdenv.cc "readelf"}"
  "STRIP=${lib.getExe' stdenv.cc.bintools.bintools "strip"}"
  "HOSTCC=${lib.getExe' stdenv.cc "cc"}"
  "HOSTCXX=${lib.getExe' stdenv.cc "c++"}"
  "HOSTAR=${lib.getExe' stdenv.cc.bintools "ar"}"
  "HOSTLD=${lib.getExe' stdenv.cc.bintools "ld"}"
]
