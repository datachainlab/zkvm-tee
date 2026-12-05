# The enclave's platform, built from source with a fixed nixpkgs: the kernel, its command line and
# AWS's init, and what packs them with an application into an EIF: ramdisks and eif_build. The
# tests of its ramdisks and image-config.jq are in tests.nix.
{
  pkgs ? import ./nixpkgs.nix,
}:
let
  inherit (pkgs) lib runCommand;
  source = import ./kernel/source.nix { inherit (pkgs) fetchurl; };
in
rec {
  inherit pkgs;

  # The configuration that kernel/config.fragment makes (kernel/config.nix); `make -C nitro
  # kernel-config` writes it to kernel/config.
  kernelConfig = pkgs.callPackage ./kernel/config.nix {
    inherit (source) src version;
    configFragments = [ ./kernel/config.fragment ];
  };

  # The enclave's kernel (kernel/default.nix), built with the configuration that the repository
  # keeps, kernel/config, which the fragment must make: a change to the fragment, the release or
  # the compiler then shows as a change to the configuration.
  kernel = pkgs.callPackage ./kernel {
    inherit (source) src version;
    configFile = runCommand "kernel-config" { } ''
      if ! cmp -s ${kernelConfig} ${./kernel/config}; then
        diff -u ${./kernel/config} ${kernelConfig} >&2 || true
        echo "kernel/config.fragment makes the configuration above, not kernel/config: run make -C nitro kernel-config" >&2
        exit 1
      fi
      cp ${./kernel/config} "$out"
    '';
  };

  cmdline = lib.fileContents ./kernel/cmdline;

  init = pkgs.callPackage ./init { };

  eifBuild = pkgs.callPackage ./eif-build { };

  # A ramdisk of a directory: its entries in name order, owned by root, with one timestamp, in the
  # newc format that the kernel unpacks. It is not compressed. cpio drops ./ from the front of a
  # symbolic link's target without a message, and leaves out a file of 4 GiB or more, which the
  # format cannot hold, with a message but without failing: the build stops at such a link and at
  # any message.
  mkRamdisk =
    name: root:
    runCommand "${name}.cpio" { nativeBuildInputs = [ pkgs.cpio ]; } ''
      cp -r ${root} root
      chmod -R u+w root
      find root -exec touch -h -d @1 {} +
      link=$(find root -type l -lname './?*' -print -quit)
      if [ -n "$link" ]; then
        echo "''${link#root/}: cpio would drop ./ from this symbolic link's target" >&2
        exit 1
      fi
      if ! (cd root && find . -mindepth 1 -printf '%P\0' | LC_ALL=C sort -z \
        | cpio --quiet --null -o -H newc -R +0:+0 --reproducible) > "$out" 2> cpio.err \
        || [ -s cpio.err ]; then
        cat cpio.err >&2
        exit 1
      fi
    '';

  # The first ramdisk, as AWS's init expects it: the init and the mount point of /dev.
  bootstrapRamdisk = mkRamdisk "bootstrap" (
    runCommand "bootstrap-root" { } ''
      mkdir -p "$out/dev"
      install -m 0755 ${init}/init "$out/init"
    ''
  );

  # The second ramdisk's directory, made from a container image as AWS's init expects it: the
  # image's file system under rootfs/, with the directories that init mounts on, and the command and
  # environment that init starts there (image-config.jq). BuildKit writes the image (image), of
  # which this takes the configuration, and its file system with its layers applied (rootfs), each
  # as a tarball. A file keeps its name, its content and only the executable bit of its mode, as
  # in the store; a symbolic link keeps its target. bsdtar writes nothing outside
  # rootfs/, and sets neither owners nor the setuid, setgid and sticky bits: the store keeps none
  # of them, and a build may not set the setuid and setgid bits. It reads the tarball in the C
  # locale, and so stops the build at a name or link target that is not ASCII, which BuildKit
  # writes in UTF-8: in a UTF-8 locale, it would change such a name to Unicode's composed form
  # (NFC). The store holds nothing but directories, regular files and symbolic links, so the build
  # also stops at a device or a FIFO.
  imageRoot =
    name:
    { image, rootfs }:
    runCommand "${name}-root" { nativeBuildInputs = [ pkgs.jq pkgs.libarchive ]; } ''
      tar -xf ${image} manifest.json
      config=$(jq -er 'if length == 1 then .[0].Config
        else error("the tarball does not hold one image") end' manifest.json)
      tar -xOf ${image} "$config" > config.json
      mkdir -p "$out/rootfs"
      for part in cmd env; do
        jq -r --slurp --arg part $part -f ${./image-config.jq} config.json > "$out/$part"
      done
      LC_ALL=C bsdtar -xf ${rootfs} -C "$out/rootfs" --no-same-owner --no-same-permissions
      for mount in dev proc run sys tmp; do
        path="$out/rootfs/$mount"
        if [ -L "$path" ] || { [ -e "$path" ] && [ ! -d "$path" ]; }; then
          echo "the image's /$mount, on which init mounts, is not a directory" >&2
          exit 1
        fi
        mkdir -p "$path"
      done
    '';

  # The second ramdisk of a container image (imageRoot).
  mkImageRamdisk = name: tarballs: mkRamdisk name (imageRoot name tarballs);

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

  # The EIF of an application's container image (mkImageRamdisk) on this platform.
  mkEnclaveEif =
    { name, image, rootfs }:
    mkEif {
      inherit name;
      ramdisks = [
        bootstrapRamdisk
        (mkImageRamdisk "app" { inherit image rootfs; })
      ];
    };
}
