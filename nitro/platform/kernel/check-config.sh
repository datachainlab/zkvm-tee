#!/usr/bin/env bash
# Usage: check-config.sh TREE CONFIG DEFAULTS FRAGMENT...
# Holds a kernel configuration (CONFIG), made from the fragments with the release's sources
# (TREE), to them and to the release's defaults with the fragments' settings (DEFAULTS, from
# olddefconfig). Every line of a fragment that names a setting must be one, in Kconfig's form, of
# a setting that the release declares, and hold in CONFIG. A setting that DEFAULTS turns on, and
# every x86 CPU mitigation that the release declares (MITIGATION_*), whatever its default and
# whether or not what it depends on is built, may be off only where a fragment turns it off, so
# that what a new release adds or turns on is not lost unnamed, to allnoconfig or to a dependency
# that the fragments leave off. No driver of the hardware RNG core's family (HW_RANDOM_*) may be
# built: the NSM's driver, CONFIG_NSM, is the hardware RNG that the kernel takes.
set -euo pipefail
tree=$1
config=$2
defaults=$3
shift 3
status=0
# The settings that the release declares, as a configuration names them, from its Kconfig files.
# Kconfig takes a name that only a dependency mentions for a setting too, and does not warn of it.
declaration='s/^[[:space:]]*(menu)?config[[:space:]]+([A-Za-z0-9_]+).*$/CONFIG_\2/p'
declare -A declared
while IFS= read -r symbol; do
  declared[$symbol]=1
done < <(find "$tree" -name 'Kconfig*' -type f -exec sed -En "$declaration" {} +)
for fragment in "$@"; do
  # merge_config.sh joins the fragments as they are, and a last line without its end would not be
  # read below.
  if [[ -n $(tail -c 1 "$fragment") ]]; then
    echo "$fragment: its last line has no line end" >&2
    status=1
  fi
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
        symbol=${line%%=*}
        if ! grep -qxF -- "$line" "$config"; then
          echo "$fragment: not in the configuration: $line" >&2
          status=1
        fi
        ;;
      *)
        # Kconfig takes a line that is not a setting in its form for a comment, or refuses it.
        if [[ $line =~ ^(#[[:space:]]*)?CONFIG_ ]]; then
          echo "$fragment: names a setting but is not one: $line" >&2
          status=1
        fi
        continue
        ;;
    esac
    if [[ -z ${declared[$symbol]-} ]]; then
      echo "$fragment: the release declares no $symbol" >&2
      status=1
    fi
  done < "$fragment"
done
while IFS= read -r symbol; do
  if ! grep -qxF -- "$symbol=y" "$config" && ! grep -qxF -- "# $symbol is not set" "$@"; then
    echo "on by default, but off and in no fragment: $symbol" >&2
    status=1
  fi
done < <(sed -n 's/^\(CONFIG_[A-Za-z0-9_]*\)=y$/\1/p' "$defaults")
# The CPU mitigations, from every Kconfig file but other architectures': Kconfig writes none whose
# dependencies are off into either configuration.
mitigations=$(find "$tree" -name 'Kconfig*' -type f \( ! -path "$tree/arch/*" -o \
  -path "$tree/arch/Kconfig" -o -path "$tree/arch/x86/*" \) -exec sed -En "$declaration" {} + |
  sed -n '/^CONFIG_MITIGATION_/p' | sort -u)
if [[ -z $mitigations ]]; then
  echo "the release declares no CPU mitigation (MITIGATION_*)" >&2
  status=1
fi
while IFS= read -r symbol; do
  if [[ -n $symbol ]] && ! grep -qxF -- "$symbol=y" "$config" &&
    ! grep -qxF -- "# $symbol is not set" "$@"; then
    echo "a CPU mitigation is off and in no fragment: $symbol" >&2
    status=1
  fi
done <<< "$mitigations"
if grep -E '^CONFIG_HW_RANDOM_[A-Z0-9_]+=[ym]$' "$config" >&2; then
  echo "a hardware RNG driver other than the NSM's is built" >&2
  status=1
fi
exit "$status"
