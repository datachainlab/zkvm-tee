# An EIF that records what a Nitro enclave's machine offers to the platform's kernel, for a debug
# enclave only, and never registered: it boots the platform's kernel and init, then diag.sh prints
# the machine and the kernel's view of it to the console, and the enclave ends.
{
  platform ? import ../platform { },
}:
let
  inherit (platform) pkgs;
in
platform.mkEif {
  name = "diag";
  ramdisks = [
    platform.bootstrapRamdisk
    (platform.mkRamdisk "diag" (
      pkgs.runCommand "diag-root" { } ''
        mkdir -p "$out/rootfs/bin"
        for d in dev proc run sys tmp var; do mkdir -p "$out/rootfs/$d"; done
        install -m 0755 ${pkgs.pkgsStatic.busybox}/bin/busybox "$out/rootfs/bin/busybox"
        install -m 0755 ${./diag.sh} "$out/rootfs/diag.sh"
        printf '%s\n' /bin/busybox sh /diag.sh > "$out/cmd"
        printf '%s\n' PATH=/bin > "$out/env"
      ''
    ))
  ];
}
