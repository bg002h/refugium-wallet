#!/usr/bin/env bash
# spec-gates.sh: runs every standing spec gate once and names each that fails.
# The list below is the one place that says which spec gates stand (a gate
# stays here while a later plan or build still re-runs it as a regression).
# Each gate runs from the repository root, with its own default spec. Exit 0
# when all pass, 1 when any fails (the failing gates are named on stderr).
#
# It does NOT check anything itself, and it does not run the plan gates
# (plan-*-gate.sh) or w14s4-spec-gate.sh (not in the standing list).
#
# usage: scripts/spec-gates.sh
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
cd "$here/.."

GATES=(s4-spec-gate s5-spec-gate s6-spec-gate preset-spec-gate spec-saveload-gate)

failed=()
for g in "${GATES[@]}"; do
  echo "== $g"
  if bash "$here/$g.sh"; then echo "ok   $g"; else echo "FAIL $g" >&2; failed+=("$g"); fi
done
if [ "${#failed[@]}" -gt 0 ]; then
  echo "spec-gates: ${#failed[@]} failed: ${failed[*]}" >&2
  exit 1
fi
echo "spec-gates: all ${#GATES[@]} passed"
