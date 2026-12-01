# The enclave's platform, built from source with a fixed nixpkgs: the kernel, its command line and
# AWS's init, and what packs them with an application into an EIF: ramdisks and eif_build.
{
  pkgs ? import ./nixpkgs.nix,
}:
let
  inherit (pkgs) lib runCommand;
  source = import ./kernel/source.nix { inherit (pkgs) fetchurl; };
in
rec {
  inherit pkgs;

  # The enclave's kernel (kernel/default.nix), of the configuration that kernel/config.fragment
  # makes.
  kernel = pkgs.callPackage ./kernel {
    inherit (source) src version;
    configFragments = [ ./kernel/config.fragment ];
  };

  cmdline = lib.fileContents ./kernel/cmdline;

  init = pkgs.callPackage ./init { };

  eifBuild = pkgs.callPackage ./eif-build { };

  # A ramdisk of a directory: its entries in name order, owned by root, at one time, in the newc
  # format that the kernel unpacks. It is not compressed.
  mkRamdisk =
    name: root:
    runCommand "${name}.cpio" { nativeBuildInputs = [ pkgs.cpio ]; } ''
      cp -r ${root} root
      chmod -R u+w root
      find root -exec touch -h -d @1 {} +
      (cd root && find . -mindepth 1 -printf '%P\0' | LC_ALL=C sort -z \
        | cpio --quiet --null -o -H newc -R +0:+0 --reproducible) > "$out"
    '';

  # The first ramdisk, as AWS's init expects it: the init and the mount point of /dev.
  bootstrapRamdisk = mkRamdisk "bootstrap" (
    runCommand "bootstrap-root" { } ''
      mkdir -p "$out/dev"
      install -m 0755 ${init}/init "$out/init"
    ''
  );

  # An EIF of the kernel, its command line and the ramdisks, with fixed metadata, so that the file
  # is a function of its inputs, and the PCRs that eif_build gives for it. eif_build is not given
  # the kernel's configuration: with it, eif_build (v0.8.1) writes its own build information into
  # the metadata, with the time of the build.
  mkEif =
    { name, ramdisks }:
    runCommand "${name}-eif" { nativeBuildInputs = [ eifBuild ]; } ''
      mkdir -p "$out"
      eif_build --kernel ${kernel}/bzImage --cmdline ${lib.escapeShellArg cmdline} \
        ${lib.concatMapStringsSep " " (ramdisk: "--ramdisk ${ramdisk}") ramdisks} \
        --arch x86_64 --name ${name} --version 1 --build-time 1970-01-01T00:00:00+00:00 \
        --build-tool zkvm-tee --build-tool-version 1 --img-os linux --img-kernel ${source.version} \
        --output "$out/image.eif" > eif_build.out
      sed -n '/^{/,$p' eif_build.out > "$out/pcrs.json"
    '';
}
