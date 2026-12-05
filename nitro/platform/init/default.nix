# The enclave's init: init.c of aws-nitro-enclaves-sdk-bootstrap, MIT-licensed, fetched unchanged
# by commit and SHA-256 (the file has not changed since 2f2b77c). It is built as AWS's own init.nix
# builds it: linked statically with musl.
{ pkgsStatic, fetchurl }:
pkgsStatic.stdenv.mkDerivation {
  pname = "zkvm-tee-enclave-init";
  version = "1";
  src = fetchurl {
    url = "https://raw.githubusercontent.com/aws/aws-nitro-enclaves-sdk-bootstrap/f718dea60a9d9bb8b8682fd852ad793912f3c5db/init/init.c";
    sha256 = "72343e84be7058dd1bfaae4074afd53251f106046eabc94b82651b67d8bab62f";
  };
  dontUnpack = true;

  buildPhase = ''
    runHook preBuild
    $CC -Wall -Wextra -Werror -O2 -flto -o init "$src"
    $STRIP --strip-all init
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    install -D -m 0755 init "$out/init"
    runHook postInstall
  '';
}
