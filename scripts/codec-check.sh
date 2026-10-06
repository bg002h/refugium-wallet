#!/usr/bin/env bash
# Plan A0 "Codec check": fail if the resolved graph holds more than one copy of
# mr-codec, md-codec or mk-codec.
#
# ms-codec is the documented exception: mr-codec uses crates.io ms-codec 0.9 and
# mnemonic-engrave (me) uses git 0.10, and no ms-codec type crosses between them
# (the app hands me only public mr1, md1 and mk1 strings, and neither the online
# nor the Sitting build passes an ms-codec type between the two copies), so two
# copies are allowed and listed.
#
# usage: scripts/codec-check.sh                 check this workspace (all targets)
#        scripts/codec-check.sh --list FILE     check a package list instead, one
#                                               "name vX.Y.Z (source)" per line
#        scripts/codec-check.sh --self-test     prove a duplicated codec fails
set -euo pipefail

STRICT=(mr-codec md-codec mk-codec)
EXCEPTION=ms-codec

packages() {
  # --color never: CI sets CARGO_TERM_COLOR=always, and a coloured "(*)" (a
  # package already printed) escapes the sed below, so one copy showed as two.
  cargo tree --locked --color never --workspace --target all -e normal,build,dev \
    --prefix none --format '{p}' | sed 's/ (\*)$//' | sort -u
}

check() { # stdin: package lines
  local list rc=0
  list=$(cat)
  for name in "${STRICT[@]}"; do
    local copies
    copies=$(printf '%s\n' "$list" | awk -v n="$name" '$1 == n' | sort -u)
    local count
    count=$(printf '%s' "$copies" | grep -c . || true)
    if [ "$count" -gt 1 ]; then
      echo "codec-check: $count copies of $name:" >&2
      printf '  %s\n' "$copies" >&2
      rc=1
    else
      echo "codec-check: $name: ${copies:-absent}"
    fi
  done
  local ms
  ms=$(printf '%s\n' "$list" | awk -v n="$EXCEPTION" '$1 == n')
  echo "codec-check: $EXCEPTION (exception, plan A0): ${ms:-absent}" | tr '\n' ' '
  echo
  return $rc
}

case "${1:-}" in
  --list) check < "$2" ;;
  --self-test)
    dup=$'md-codec v0.48.4 (https://github.com/bg002h/descriptor-mnemonic?rev=6cf6599a#6cf6599a)\nmd-codec v0.48.3\nmr-codec v0.1.0-dev\nmk-codec v0.5.0'
    if printf '%s\n' "$dup" | check > /dev/null 2>&1; then
      echo "codec-check: self-test FAILED: a duplicated md-codec passed" >&2
      exit 1
    fi
    ok=$'md-codec v0.48.4\nmr-codec v0.1.0-dev\nmk-codec v0.5.0\nms-codec v0.9.0\nms-codec v0.10.0 (git)'
    printf '%s\n' "$ok" | check > /dev/null
    echo "codec-check: self-test passed (a duplicate fails; the ms-codec exception passes)"
    packages | check
    ;;
  "") packages | check ;;
  *) echo "usage: $0 [--list FILE | --self-test]" >&2; exit 2 ;;
esac
