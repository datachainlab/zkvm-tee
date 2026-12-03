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
| a vsock to its parent instance, at CID 3 | rust-vmm's vhost-device-vsock, built by [`vsock/build.sh`](vsock/build.sh) with a change that takes CID 3 for the host; its host side is Unix sockets |
| a parent that answers the heartbeat of the enclave's init | `zkvm-tee-qemu` |
| a parent that reaches the enclave's port over vsock | a TCP address that `zkvm-tee-qemu` gives the enclave's port |

It needs Linux and QEMU 8.2, or 10.2 or later, with the `microvm` machine and vhost-user devices:
QEMU 9.0 to 10.1 do not let a user create the generic vhost-user device, which carries the NSM.
It needs no root and no kernel module.

## Running an enclave

```sh
make eif qemu-tools
tools/qemu/target/release/zkvm-tee-qemu run nitro/build/risc0/zkvm-tee-nitro-enclave.eif RUN \
  --listen 127.0.0.1:5005 --vsock tools/qemu/target/vsock/vhost-device-vsock
```

It says `listening on 127.0.0.1:5005` when the address takes connections, which the enclave
answers once it has booted, and runs until QEMU ends. The enclave's console goes to
`RUN/console.log`. A host then uses the enclave as it uses any other, with the measurement of
the EIF:

```sh
zkvm-tee nitro init 127.0.0.1:5005 --document generation.cbor --simulation \
  --measurement "$(zkvm-tee nitro measurement nitro/build/risc0/describe-eif.json)"
```

To stop the enclave, interrupt `zkvm-tee-qemu` (Ctrl-C in its terminal), or signal its process
group, which holds QEMU and the vsock backend. QEMU can take some seconds to end after its
backends; `SIGKILL` to the group ends all three at once.

## Faults

`--fault` puts a fault around the enclave, for the end-to-end tests of what the enclave does
then. The faults are failures that the enclave can tell, not wrong answers that look right, and a
device that its kernel must not take: the enclave must stop, and answer nothing that its NSM has
not given it, or go on without the device.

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
- `zkvm-tee-qemu` takes KVM where this user can open `/dev/kvm`, unless `--accel` chooses.
  Without KVM, QEMU emulates the processor: an enclave is slower, and its kernel would keep its
  time in jiffies, which fall behind while the processor is busy, so that the enclave's clock
  would lag its NSM's. `zkvm-tee-qemu` then adds `tsc=reliable` to the kernel's command line,
  which keeps the kernel's clock on the TSC.
- Without KVM, the enclave's kernel also measures its TSC against the PIT as it boots, in a few
  milliseconds that must pass undisturbed. A kernel that could not, as happens on a busy
  machine, does not boot: `zkvm-tee-qemu` reads that on the console and boots the enclave
  again, five times at most in all.
