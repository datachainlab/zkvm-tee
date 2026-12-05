# The platform's tests (default.nix), which `make -C nitro platform-check` and CI build: no EIF
# takes them.
{
  platform ? import ./. { },
}:
let
  inherit (platform)
    pkgs
    imageRoot
    mkImageRamdisk
    mkRamdisk
    ;
  inherit (pkgs) lib runCommand;
in
{
  # image-config.jq on configurations that it takes, with what it writes, and on those that it
  # refuses.
  imageConfigTest = runCommand "image-config-test" { nativeBuildInputs = [ pkgs.jq ]; } ''
    # CONFIG PART EXPECTED: image-config.jq writes the PART of an image of CONFIG as the printf
    # format EXPECTED gives it, or refuses it if EXPECTED is "refused".
    check() {
      printf '%s' "$1" > config.json
      if jq -r --slurp --arg part "$2" -f ${./image-config.jq} config.json > got 2> error; then
        if ! printf "$3" | cmp -s - got; then
          echo "image-config.jq wrote a $2 other than $3 for $1" >&2
          exit 1
        fi
      elif [ "$3" != refused ]; then
        cat error >&2
        echo "image-config.jq refused $1" >&2
        exit 1
      fi
    }
    refused() {
      check "$1" cmd refused
      check "$1" env refused
    }
    image='{"config":{"Cmd":["/bin/app","--port","5005"],"Env":["PATH=/bin","A=b c"]}}'
    check "$image" cmd '/bin/app\n--port\n5005\n'
    check "$image" env 'PATH=/bin\nA=b c\n'
    image='{"config":{"Cmd":["/bin/app"],"Env":null,"Entrypoint":null,"User":"root","WorkingDir":"/"}}'
    check "$image" cmd '/bin/app\n'
    check "$image" env ""
    check '{"config":{"Cmd":["/bin/app"],"Entrypoint":[],"User":"0:0","WorkingDir":""}}' env ""
    refused ""
    refused '{"config":{"Cmd":["/bin/app"]}}{"config":{"Cmd":["/bin/app"]}}'
    refused '{}'
    refused '{"config":{"Cmd":[]}}'
    refused '{"config":{"Cmd":"/bin/app"}}'
    refused '{"config":{"Cmd":["/bin/app"],"Env":"A=b"}}'
    refused '{"config":{"Cmd":["/bin/app"],"Entrypoint":["/bin/sh","-c"]}}'
    refused '{"config":{"Cmd":["/bin/app"],"User":"nonroot"}}'
    refused '{"config":{"Cmd":["/bin/app"],"User":"ro"}}'
    refused '{"config":{"Cmd":["/bin/app"],"WorkingDir":"/app"}}'
    refused '{"config":{"Cmd":["/bin/app\nx"]}}'
    refused '{"config":{"Cmd":["/bin/app"],"Env":["A=\u0000"]}}'
    refused '{"config":{"Cmd":["/bin/app",1]}}'
    refused '{"config":{"Cmd":["/bin/app"],"Env":false}}'
    refused '{"config":{"Cmd":["/bin/app"],"Entrypoint":false}}'
    refused '{"config":{"Cmd":["/bin/app"],"User":false}}'
    refused '{"config":{"Cmd":["/bin/app"],"WorkingDir":false}}'
    check '{"config":{"Cmd":["/bin/app"]}}' other refused
    touch "$out"
  '';

  # The second ramdisk of a made-up image, and what stops the build of others and of ramdisks.
  # bsdtar writes each image's file system from an mtree specification, which can give an entry any
  # mode, and writes a name that is not ASCII in UTF-8, as BuildKit does.
  imageRamdiskTest =
    let
      image =
        {
          images ? 1,
          config ? {
            Cmd = [ "/bin/app" ];
            Env = [ "A=b" ];
          },
        }:
        runCommand "image.tar" { nativeBuildInputs = [ pkgs.libarchive ]; } ''
          printf '%s' ${lib.escapeShellArg (builtins.toJSON { inherit config; })} > config.json
          printf '%s' ${
            lib.escapeShellArg (
              builtins.toJSON (
                lib.replicate images {
                  Config = "config.json";
                  Layers = [ ];
                }
              )
            )
          } > manifest.json
          bsdtar -cf "$out" manifest.json config.json
        '';
      fileSystem =
        spec:
        runCommand "rootfs.tar" { nativeBuildInputs = [ pkgs.libarchive ]; } ''
          printf 'data\n' > data
          printf '#mtree\n%s\n' ${lib.escapeShellArg spec} > spec
          LC_ALL=C.UTF-8 bsdtar -cf "$out" -P --format pax @spec
        '';
      # A file system with modes that the ramdisk does not keep, and with link targets, ./ and
      # ../run among them, that cpio writes as they are.
      ramdisk = mkImageRamdisk "test" {
        image = image { };
        rootfs = fileSystem ''
          ./bin type=dir mode=0755
          ./bin/app type=file mode=04755 contents=data
          ./bin/self type=link link=./
          ./etc type=dir mode=0555
          ./etc/shadow type=file mode=0 contents=data
          ./lib type=link link=bin
          ./tmp type=dir mode=01777
          ./var type=dir mode=0755
          ./var/local type=dir mode=02775
          ./var/run type=link link=../run
          ./var/tmp type=dir mode=01777
        '';
      };
      # A build that stops with a message: of an image's directory, or of a ramdisk.
      refused = message: drv: {
        inherit message;
        failure = pkgs.testers.testBuildFailure drv;
      };
      refusedImage =
        message: imageArgs: spec:
        refused message (
          imageRoot "test" {
            image = image imageArgs;
            rootfs = fileSystem spec;
          }
        );
      refusedRamdisk =
        message: commands:
        refused message (mkRamdisk "test" (runCommand "test-root" { } commands));
      refusals = [
        (refusedImage "the tarball does not hold one image" { images = 2; } "")
        (refusedImage "the image has an entrypoint" {
          config = {
            Cmd = [ "/bin/app" ];
            Entrypoint = [ "/bin/sh" ];
          };
        } "")
        (refusedImage "Path contains '..'" { } "./../escape type=file contents=data")
        (refusedImage "Cannot extract through symlink" { } ''
          ./dir type=dir mode=0755
          ./lnk type=link link=dir
          ./lnk/file type=file contents=data
        '')
        (refusedImage "/run, on which init mounts, is not a directory" { } ''
          ./var type=dir mode=0755
          ./var/run type=dir mode=0755
          ./run type=link link=var/run
        '')
        (refusedImage "/tmp, on which init mounts, is not a directory" { } ''
          ./tmp type=file contents=data
        '')
        (refusedImage "Pathname can't be converted" { } ''./caf\303\251 type=file contents=data'')
        (refusedImage "Linkpath can't be converted" { } ''./lnk type=link link=caf\303\251'')
        (refusedRamdisk "cpio would drop ./" ''
          mkdir "$out"
          ln -s ./file "$out/lnk"
        '')
        # A sparse file, which takes no disk: cpio leaves it out at its header, without reading it.
        (refusedRamdisk "out of allowed range" ''
          mkdir "$out"
          truncate -s 4G "$out/big"
        '')
      ];
    in
    runCommand "image-ramdisk-test" { nativeBuildInputs = [ pkgs.cpio ]; } ''
      TZ=UTC0 cpio -itv --quiet --numeric-uid-gid < ${ramdisk} | awk '{
        entry = $1 " " $3 ":" $4 " " $9
        if ($10 == "->") entry = entry " -> " $11
        if (($6 " " $7 " " $8) != "Jan 1 1970") entry = entry " at " $6 " " $7 " " $8
        print entry
      }' > got
      cat > expected << EOF
      -rw-r--r-- 0:0 cmd
      -rw-r--r-- 0:0 env
      drwxr-xr-x 0:0 rootfs
      drwxr-xr-x 0:0 rootfs/bin
      -rwxr-xr-x 0:0 rootfs/bin/app
      lrwxrwxrwx 0:0 rootfs/bin/self -> ./
      drwxr-xr-x 0:0 rootfs/dev
      drwxr-xr-x 0:0 rootfs/etc
      -rw-r--r-- 0:0 rootfs/etc/shadow
      lrwxrwxrwx 0:0 rootfs/lib -> bin
      drwxr-xr-x 0:0 rootfs/proc
      drwxr-xr-x 0:0 rootfs/run
      drwxr-xr-x 0:0 rootfs/sys
      drwxr-xr-x 0:0 rootfs/tmp
      drwxr-xr-x 0:0 rootfs/var
      drwxr-xr-x 0:0 rootfs/var/local
      lrwxrwxrwx 0:0 rootfs/var/run -> ../run
      drwxr-xr-x 0:0 rootfs/var/tmp
      EOF
      if ! cmp -s expected got; then
        diff -u expected got >&2 || true
        echo "the ramdisk holds other entries than expected" >&2
        exit 1
      fi
      cpio -i --quiet --to-stdout cmd env < ${ramdisk} > files
      if ! printf '/bin/app\nA=b\n' | cmp -s - files; then
        echo "the ramdisk's cmd and env are not the image's command and environment" >&2
        exit 1
      fi
      ${lib.concatMapStrings (refusal: ''
        log=${refusal.failure}/testBuildFailure.log
        if ! grep -qF ${lib.escapeShellArg refusal.message} $log; then
          cat $log >&2
          echo ${lib.escapeShellArg "the build did not stop with: ${refusal.message}"} >&2
          exit 1
        fi
      '') refusals}
      touch "$out"
    '';
}
