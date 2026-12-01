#!/bin/sh
# Prints what the enclave's machine and kernel offer, for the console of a debug enclave, and ends.
B=/bin/busybox
# A console attached after the enclave started misses nothing that comes after this wait; the
# kernel's own messages come again with dmesg below.
$B sleep 5
section() { echo "=== zkvm-tee-diag: $*"; }
show() {
  for f in "$@"; do
    [ -e "$f" ] && echo "$f: $($B cat "$f" 2>&1)"
  done
}
section uname
$B uname -a
section cmdline
$B cat /proc/cmdline
section cpus
$B nproc
$B grep -E '^(processor|model name|flags|bugs)' /proc/cpuinfo
section memory
$B head -3 /proc/meminfo
section clocksource
show /sys/devices/system/clocksource/clocksource0/available_clocksource \
  /sys/devices/system/clocksource/clocksource0/current_clocksource
section hwrng
show /sys/devices/virtual/misc/hw_random/rng_available /sys/devices/virtual/misc/hw_random/rng_current \
  /sys/devices/virtual/misc/hw_random/rng_quality /sys/devices/virtual/misc/hw_random/rng_selected
section random
show /proc/sys/kernel/random/entropy_avail /proc/sys/kernel/random/poolsize
section vulnerabilities
for f in /sys/devices/system/cpu/vulnerabilities/*; do
  echo "${f##*/}: $($B cat "$f")"
done
section interrupts
$B cat /proc/interrupts
section iomem
$B cat /proc/iomem
section ioports
$B cat /proc/ioports
section devices
$B ls -l /sys/bus/*/devices/ 2>&1
section firmware
$B find /sys/firmware -maxdepth 2 2>&1 | $B head -40
section dev
$B ls -l /dev
section mounts
$B cat /proc/mounts
section filesystems
$B cat /proc/filesystems
section config
if [ -e /proc/config.gz ]; then $B zcat /proc/config.gz | $B grep -c '=y'; else echo none; fi
section dmesg
$B dmesg
section end
# Let the console carry everything out before the enclave ends.
$B sleep 10
