# AWS's EIF builder, eif_build, from aws-nitro-enclaves-image-format v0.8.1. That repository has no
# lockfile, so the one beside this file fixes its dependencies.
{
  rustPlatform,
  fetchFromGitHub,
  aws-lc,
  openssl,
  pkg-config,
}:
rustPlatform.buildRustPackage {
  pname = "eif_build";
  version = "0.8.1";
  src = fetchFromGitHub {
    owner = "aws";
    repo = "aws-nitro-enclaves-image-format";
    rev = "6a5fdad1adb981769da31c51377fb82efbb27d97";
    sha256 = "07k3cbz3rmlzir1naml77q9cxf9mwhpzb816v073drpv1zjzy5p9";
  };
  cargoLock.lockFile = ./Cargo.lock;
  postPatch = ''
    ln -s ${./Cargo.lock} Cargo.lock
  '';
  buildAndTestSubdir = "eif_build";
  nativeBuildInputs = [ pkg-config ];
  # nixpkgs' cargo hook makes aws-lc-sys, which eif_build's KMS signing needs, link a system AWS-LC.
  buildInputs = [
    aws-lc
    openssl
  ];
  doCheck = false;
}
