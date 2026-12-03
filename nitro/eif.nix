# A zkVM's EIF: the platform (platform/) with the zkVM's enclave image, which the Makefile builds
# with Docker and passes here as two tarballs: the image, and its file system.
{ image, rootfs, name }:
(import ./platform { }).mkEnclaveEif {
  inherit name;
  image = builtins.path {
    path = image;
    name = "image.tar";
  };
  rootfs = builtins.path {
    path = rootfs;
    name = "rootfs.tar";
  };
}
