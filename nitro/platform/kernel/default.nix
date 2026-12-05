# Builds the enclave's kernel from a complete configuration (config.nix makes one), which the build
# must leave as it is. A fixed build time, user, host and version keep the image a function of the
# sources and the configuration.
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
  configFile,
}:
let
  makeFlags = import ./make-flags.nix { inherit lib stdenv; };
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
    install -m 0644 ${configFile} .config
    make ${makeFlags} olddefconfig
    if ! cmp -s .config ${configFile}; then
      diff -u ${configFile} .config >&2 || true
      echo "the configuration is not complete for this release and compiler: make it anew" >&2
      exit 1
    fi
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
