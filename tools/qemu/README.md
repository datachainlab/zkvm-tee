# QEMU test tools

`zkvm-tee-qemu` runs a zkVM's EIF as an enclave in QEMU: the image that Nitro runs, with its
kernel, its init and its release binaries, on a machine that has no Nitro and needs no AWS. It is
a test tool: the end-to-end tests (`make e2e`) run on it, and a developer can run an enclave by
hand. Its NSM signs the enclave's documents under the simulation root
([security model](../../docs/SECURITY.md#9-application-responsibilities-and-limits)).

The EIF is not changed. What differs from Nitro is outside it:

| A Nitro enclave has | Here |
| --- | --- |
| the NSM, which measures the image and signs documents under the AWS Nitro root | `zkvm-tee-qemu`'s NSM, a vhost-user device: it reports the PCRs of the EIF that it boots, and signs under the simulation root |
| a vsock to its parent instance, at CID 3 | rust-vmm's vhost-device-vsock, built by [`vsock/build.sh`](vsock/build.sh) with a change that gives the host CID 3; its host side is Unix sockets |
| a parent that answers the heartbeat of the enclave's init | `zkvm-tee-qemu` |
| a parent that reaches the enclave's port over vsock | a TCP address that `zkvm-tee-qemu` gives the enclave's port |

## Running an enclave

The tools run in their image, `zkvm-tee-qemu` ([`Dockerfile`](Dockerfile)), with a QEMU that they
support. Its entry point runs `zkvm-tee-qemu`, which finds the vsock backend and QEMU on its path.
The image holds no EIF: the EIF and the enclave's directory are mounted into the container, which
runs as the user who owns the directory, under a Docker daemon that runs as root. `zkvm-tee-qemu`
gives the enclave's port an address on the container's network, which Docker publishes on this
machine's loopback:

```sh
make eif qemu-image
docker run --rm --user "$(id -u):$(id -g)" --volume "$PWD:$PWD" --workdir "$PWD" \
  --publish 127.0.0.1:5005:5005 \
  zkvm-tee-qemu run nitro/build/risc0/zkvm-tee-nitro-enclave.eif RUN --listen 0.0.0.0:5005
```

`zkvm-tee-qemu` says `listening on 0.0.0.0:5005` when the address accepts connections, which the
enclave answers once it has booted, and runs until QEMU ends. The enclave's console goes to
`RUN/console.log`. A host then uses the enclave at `127.0.0.1:5005` as it uses any other, with
the measurement of the EIF:

```sh
zkvm-tee nitro init 127.0.0.1:5005 --document generation.cbor --simulation \
  --measurement "$(zkvm-tee nitro measurement nitro/build/risc0/describe-eif.json)"
```

For KVM, add `--device /dev/kvm --group-add "$(stat -c %g /dev/kvm)"` to `docker run`. To stop
the enclave, interrupt `docker run` (Ctrl-C in its terminal), or stop the container: its init
passes the signal on to the process group of `zkvm-tee-qemu`, which holds QEMU and the vsock
backend.

A [release](https://github.com/datachainlab/zkvm-tee/releases) names its image,
`ghcr.io/datachainlab/zkvm-tee-qemu:TAG`, with its digest. To run one of the release's EIFs,
download it into the directory that the container mounts, and give its path there in place of
`nitro/build/risc0/zkvm-tee-nitro-enclave.eif` and the release's image in place of
`zkvm-tee-qemu`. Use the command line of the same tag, and give `--measurement` the measurement
that `nitro/README.md` gives at the tag.

### On locally built tools

`make qemu-tools` builds the tools into `tools/qemu/target`, for QEMU 10.2 or later on Linux, with
the `microvm` machine and the vhost-user devices `vhost-user-vsock-device` and
`vhost-user-test-device`, the device of any virtio ID, which carries the NSM. Some distributions
build QEMU without them. The tools need no root and no kernel module:

```sh
make eif qemu-tools
tools/qemu/target/release/zkvm-tee-qemu run nitro/build/risc0/zkvm-tee-nitro-enclave.eif RUN \
  --listen 127.0.0.1:5005 --vsock tools/qemu/target/vsock/vhost-device-vsock
```

To stop the enclave, interrupt `zkvm-tee-qemu` (Ctrl-C in its terminal), or signal its process
group. QEMU can take some seconds to end after its backends; `SIGKILL` to the group ends all of it
at once.

## Faults

`--fault` injects a fault into the enclave's environment, to test how the enclave reacts in the
end-to-end tests. The faults are failures that the enclave can detect, not wrong answers that
look right, and a device that its kernel must not use: the enclave must stop, and answer nothing
that its NSM has not given it, or go on without the device.

| `--fault` | What the enclave finds | What it does |
| --- | --- | --- |
| `nsm-errors` | an NSM that answers every request with an error | it stops before it waits for `Init` |
| `unlocked-pcrs` | an NSM that has locked no PCR | it stops before it waits for `Init` |
| `broken-signatures` | an NSM whose documents do not verify under the root that they carry | it stops before it waits for `Init` |
| `virtio-rng` | a second hardware RNG, a virtio device, for which its kernel has no driver | it makes its key from its NSM's randomness, as without the device |

## What differs from an enclave on Nitro

- The NSM is simulated, and there is no KMS: an enclave cannot seal its key here.
- An enclave verifies its peers' documents under the root of its own NSM's documents: here the
  simulation root, on Nitro the AWS Nitro root. Enclaves that run here compose with each other,
  and not with enclaves on Nitro.
- The kernel's command line is the EIF's, with `tsc=reliable` after it without KVM (below), and
  the virtio devices' addresses after that, as on Nitro; the addresses are QEMU's. The PCRs that
  the NSM reports are those of the EIF, whatever the command line.
- `zkvm-tee-qemu` uses KVM where this user can open `/dev/kvm`, unless `--accel` says otherwise.
  Without KVM, QEMU emulates the processor: an enclave is slower, and its kernel would keep its
  time in jiffies, which fall behind while the processor is busy, so that the enclave's clock
  would lag its NSM's. `zkvm-tee-qemu` then adds `tsc=reliable` to the kernel's command line,
  which keeps the kernel's clock on the TSC.
- Without KVM, the enclave's kernel also calibrates its TSC against the PIT as it boots, in a few
  milliseconds that must pass undisturbed. A kernel that cannot, as can happen on a busy
  machine, does not boot: `zkvm-tee-qemu` detects that on the console and boots the enclave
  again, at most five times in all.
