#!/usr/bin/env bash
# Holds a kernel configuration to the fragments that it was made from. Every setting of the
# fragments must hold in it. A CPU mitigation may be off only where a fragment turns it off, so
# that a mitigation that a new release adds is not lost to allnoconfig. No hardware RNG driver but
# the NSM's may be built.
set -euo pipefail
config=$1
shift
status=0
for fragment in "$@"; do
  while IFS= read -r line; do
    case $line in
      "# CONFIG_"*" is not set")
        symbol=${line#"# "}
        symbol=${symbol%" is not set"}
        if grep -q "^$symbol=" "$config"; then
          echo "$fragment: $symbol is set" >&2
          status=1
        fi
        ;;
      CONFIG_*=*)
        if ! grep -qxF -- "$line" "$config"; then
          echo "$fragment: not in the configuration: $line" >&2
          status=1
        fi
        ;;
    esac
  done < "$fragment"
done
while IFS= read -r line; do
  if ! grep -qxF -- "$line" "$@"; then
    echo "a CPU mitigation is off: $line" >&2
    status=1
  fi
done < <(grep -E '^# CONFIG_MITIGATION_[A-Z0-9_]+ is not set$' "$config" || true)
if grep -E '^CONFIG_HW_RANDOM_[A-Z0-9_]+=[ym]$' "$config" >&2; then
  echo "a hardware RNG driver other than the NSM's is built" >&2
  status=1
fi
exit "$status"
