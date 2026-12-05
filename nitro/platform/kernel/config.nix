# A kernel configuration: allnoconfig with the settings of the fragments; check-config.sh checks
# the result against them and the release's defaults.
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
  makeFlags = import ./make-flags.nix { inherit lib stdenv; };
in
stdenv.mkDerivation {
  pname = "zkvm-tee-enclave-kernel-config";
  inherit src version;
  # The tools of the kernel's build, so that the configuration's tests of them find the same.
  nativeBuildInputs = [
    bc
    bison
    elfutils
    flex
    openssl
    perl
  ];

  # Kconfig's warnings stop the build, among them one for a symbol that the release does not have,
  # and check-config.sh refuses one that it does not declare, so that a fragment's line cannot name
  # nothing. .config.defaults is the release's defaults with the fragments' settings.
  configurePhase = ''
    runHook preConfigure
    patchShebangs scripts
    scripts/kconfig/merge_config.sh -m ${lib.escapeShellArgs configFragments}
    mv .config .config.fragments
    cp .config.fragments .config.defaults
    export KCONFIG_WARN_UNKNOWN_SYMBOLS=1 KCONFIG_WERROR=1
    make ${makeFlags} KCONFIG_CONFIG=.config.defaults olddefconfig
    make ${makeFlags} KCONFIG_ALLCONFIG=.config.fragments allnoconfig
    bash ${./check-config.sh} . .config .config.defaults ${lib.escapeShellArgs configFragments}
    runHook postConfigure
  '';

  dontBuild = true;

  installPhase = ''
    runHook preInstall
    install -m 0644 .config "$out"
    runHook postInstall
  '';
}
