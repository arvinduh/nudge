#!/usr/bin/env bash
#
# Pipes each sample payload through `nudge hook <harness>` and diffs stdout
# against the sample's `.out` file; a sample with no `.out` must print nothing.
# A sample runs with its own `.toml` config beside it, else nudge.toml.
# Fails when an answer differs or when nudge can't decode a sample. With
# --bless, writes the `.out` files instead, removing those for silent samples.
#
# Usage: samples/check.sh [--bless] NUDGE_BINARY

set -euo pipefail

bless=false
if [[ "${1:-}" == "--bless" ]]; then
  bless=true
  shift
fi
nudge="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
samples="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
failed=0

for json in "${samples}"/*/*.json; do
  harness="$(basename "$(dirname "${json}")")"
  name="${harness}/$(basename "${json}" .json)"
  expected="${json%.json}.out"

  # A fresh home per sample: its own config, and no session logs left over
  # from an earlier sample. A sample's own `.toml` replaces the fixture.
  home="$(mktemp -d)"
  mkdir -p "${home}/nudge"
  config="${json%.json}.toml"
  [[ -e "${config}" ]] || config="${samples}/nudge.toml"
  cp "${config}" "${home}/nudge/nudge.toml"
  actual="${home}/stdout"
  XDG_CONFIG_HOME="${home}" TMPDIR="${home}" \
    "${nudge}" hook "${harness}" <"${json}" >"${actual}" 2>"${home}/stderr"

  if grep -q unreadable "${home}/stderr" "${actual}"; then
    echo "FAIL ${name}: nudge could not decode it"
    cat "${home}/stderr" "${actual}"
    failed=1
  elif [[ "${bless}" == true ]]; then
    if [[ -s "${actual}" ]]; then
      cp "${actual}" "${expected}"
    else
      rm -f "${expected}"
    fi
  elif [[ ! -e "${expected}" ]]; then
    if [[ -s "${actual}" ]]; then
      echo "FAIL ${name}: printed output but has no ${expected##*/}"
      cat "${actual}"
      failed=1
    fi
  elif ! diff -u "${expected}" "${actual}"; then
    echo "FAIL ${name}: answer differs from ${expected##*/}"
    failed=1
  fi
  rm -rf "${home}"
done

exit "${failed}"
