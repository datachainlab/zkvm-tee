# Builds the enclave's kernel. Its configuration is allnoconfig with the settings of the fragments,
# which check-config.sh holds the result to. A fixed build time, user, host and version keep the
# image a function of the sources and the configuration. As nixpkgs' own kernels, the image is
# compiled and linked with the unwrapped compiler and linker, and only the host's tools with the
# wrapped ones: the wrappers add flags of their own, such as a run path into this derivation's
# output on the vDSO, a shared object inside the image.
{
  lib,
  stdenv,
  bc,
  bison,
  elfutils,
  flex,
  openssl,
  perl,
  src,
  version,
  configFragments,
}:
let
  makeFlags = lib.escapeShellArgs [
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
  ];
in
stdenv.mkDerivation {
  pname = "zkvm-tee-enclave-kernel";
  inherit src version;
  nativeBuildInputs = [
    bc
    bison
    elfutils
    flex
    openssl
    perl
  ];
  # The kernel takes its hardening from its configuration, not from the compiler wrapper's flags.
  hardeningDisable = [ "all" ];
  dontStrip = true;

  configurePhase = ''
    runHook preConfigure
    patchShebangs scripts
    scripts/kconfig/merge_config.sh -m ${lib.escapeShellArgs configFragments}
    mv .config .config.fragments
    make ${makeFlags} KCONFIG_ALLCONFIG=.config.fragments allnoconfig
    bash ${./check-config.sh} .config ${lib.escapeShellArgs configFragments}
    runHook postConfigure
  '';

  buildPhase = ''
    runHook preBuild
    export KBUILD_BUILD_TIMESTAMP="$(date -u -d "@$SOURCE_DATE_EPOCH")"
    export KBUILD_BUILD_USER=zkvm-tee KBUILD_BUILD_HOST=zkvm-tee KBUILD_BUILD_VERSION=1
    make ${makeFlags} -j"$NIX_BUILD_CORES" bzImage
    if grep -a -o -E '/nix/store/[a-z0-9]{32}-[^/[:space:]]*' vmlinux arch/x86/boot/bzImage | sort -u | grep .; then
      echo "the kernel image names the store paths above: it would change with any input of this derivation" >&2
      exit 1
    fi
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    install -D -m 0644 arch/x86/boot/bzImage "$out/bzImage"
    install -D -m 0644 .config "$out/config"
    runHook postInstall
  '';
}
