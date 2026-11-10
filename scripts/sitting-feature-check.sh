#!/usr/bin/env bash
# W-14 stage 4 (S4-16): the online build must not enable mr-gui's `sitting`
# feature. `cargo tree --locked -e features -i mr-gui -p mr-gui` prints the
# root crate's own features (the old `cargo tree -e features -p mr-gui` never
# does, so it cannot fail). The online release passes no `--features`, so
# neither does this check.
#
# usage: scripts/sitting-feature-check.sh              fail if a line holds the needle,
#                                                      or if cargo itself fails
#        scripts/sitting-feature-check.sh --self-test  prove both directions
#
# Not a bare `cargo tree | grep`: a pipeline passes when cargo fails (grep then
# sees nothing). Here cargo's stdout and exit status are captured first.
set -euo pipefail

NEEDLE='mr-gui feature "sitting"'

# check_graph <package for -i> [extra cargo args...]
# Returns 0 when cargo exits 0 and no stdout line holds the needle; 1 otherwise.
check_graph() {
  local inv=$1 out rc=0
  shift
  out=$(cargo tree --locked --color never -e features -i "$inv" -p mr-gui "$@" 2>/dev/null) || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "sitting-feature-check: cargo tree failed (exit $rc)" >&2
    return 1
  fi
  if printf '%s\n' "$out" | grep -qF -- "$NEEDLE"; then
    echo "sitting-feature-check: the graph has $NEEDLE" >&2
    return 1
  fi
  return 0
}

# graph_has_needle [extra cargo args...]: 0 when cargo exits 0 and a line holds the needle.
graph_has_needle() {
  local out rc=0
  out=$(cargo tree --locked --color never -e features -i mr-gui -p mr-gui "$@" 2>/dev/null) || rc=$?
  [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -qF -- "$NEEDLE"
}

case "${1:-}" in
  "")
    check_graph mr-gui
    echo "sitting-feature-check: ok (the online graph has no mr-gui sitting feature)"
    ;;
  --self-test)
    if ! graph_has_needle --features sitting; then
      echo "sitting-feature-check self-test: FAILED: no needle line with --features sitting" >&2
      exit 1
    fi
    if check_graph mr-gui-no-such-package; then
      echo "sitting-feature-check self-test: FAILED: a cargo error passed the check" >&2
      exit 1
    fi
    echo "sitting-feature-check self-test: ok"
    ;;
  *)
    echo "usage: $0 [--self-test]" >&2
    exit 2
    ;;
esac
