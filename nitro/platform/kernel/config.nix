# A kernel configuration: allnoconfig with the settings of the fragments, which check-config.sh
# holds the result to.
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

  configurePhase = ''
    runHook preConfigure
    patchShebangs scripts
    scripts/kconfig/merge_config.sh -m ${lib.escapeShellArgs configFragments}
    mv .config .config.fragments
    make ${makeFlags} KCONFIG_ALLCONFIG=.config.fragments allnoconfig
    bash ${./check-config.sh} .config ${lib.escapeShellArgs configFragments}
    runHook postConfigure
  '';

  dontBuild = true;

  installPhase = ''
    runHook preInstall
    install -m 0644 .config "$out"
    runHook postInstall
  '';
}
