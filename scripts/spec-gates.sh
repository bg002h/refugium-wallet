#!/usr/bin/env bash
# spec-gates.sh: runs every standing spec gate once and names each that fails.
# The list below is the one place that says which spec gates stand (a gate
# stays here while a later plan or build still re-runs it as a regression).
# Each gate runs from the repository root, with its own default spec. Exit 0
# when all pass, 1 when any fails (the failing gates are named on stderr).
#
# It refuses to run (exit 2, naming both versions) when the installed `mr` is
# not the one the specs name ("Re-baselined pin" in the s4, s5 and s6 specs) or
# the `mnemonic` first in PATH is below the version the s5 spec names (the s5
# gui-cmd rows run the bare word `mnemonic`, so PATH decides; MNEMONIC is not read).
#
# It does NOT check anything itself, and it does not run the plan gates
# (plan-*-gate.sh) or w14s4-spec-gate.sh (not in the standing list).
#
# usage: FOLLOWUPS_FILE=<the follow-ups file> scripts/spec-gates.sh   (SL_BASE_REV optional)
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
cd "$here/.."
# spec-saveload-gate reads its cites at a pinned commit and needs the follow-ups
# file from the caller (this script names no docs file: ci/code-docs-check.sh).
export SL_BASE_REV=${SL_BASE_REV:-9565dc06a13cf1f9da5b21ab5122ffc4d93305b1}
[ -n "${FOLLOWUPS_FILE:-}" ] || { echo "usage: FOLLOWUPS_FILE=<the follow-ups file> $0" >&2; exit 2; }

# Version guard: the specs' "Re-baselined pin" paragraphs name the mr the rows
# were run on; the s5 spec's S5-C00 row names the least mnemonic.
MR_BIN=${MR:-mr}
pin_mr=$(grep -h '^\*\*Re-baselined pin' design/SPEC_w14s2_s4_create.md design/SPEC_w14s2_s5_seeds.md design/SPEC_w14s2_s6_kits.md | grep -o '`mr [^`]*`')
[ "$(printf '%s\n' "$pin_mr" | wc -l)" = 3 ] && [ "$(printf '%s\n' "$pin_mr" | sort -u | wc -l)" = 1 ] || { echo "spec-gates: the s4, s5 and s6 specs do not each name the same one pinned mr" >&2; exit 2; }
want_mr=$(printf '%s\n' "$pin_mr" | head -1); want_mr=${want_mr#\`}; want_mr=${want_mr%\`}
command -v "$MR_BIN" >/dev/null 2>&1 || { echo "spec-gates: refusing to run: mr not found ('$MR_BIN'); the specs name '$want_mr' (build mr at that rev, or set MR=<path>)" >&2; exit 2; }
have_mr=$("$MR_BIN" --version 2>&1 | head -1)
if [ "$have_mr" != "$want_mr" ]; then
  echo "spec-gates: refusing to run: installed '$have_mr' but the specs name '$want_mr' (build mr at that rev, or set MR=<path>)" >&2
  exit 2
fi
want_mn=$(sed -n 's/^out>= mnemonic \([0-9.]*\)$/\1/p' design/SPEC_w14s2_s5_seeds.md | head -1)
# the sub-gates take MNEMONIC from the environment: pin it to the PATH word the s5 rows run
export MNEMONIC=mnemonic
have_mn=$(command -v mnemonic >/dev/null 2>&1 && mnemonic --version 2>&1 | sed -n 's/^mnemonic \([0-9][0-9.]*\).*/\1/p' | head -1)
if [ -z "$want_mn" ] || [ -z "$have_mn" ] || [ "$(printf '%s\n%s\n' "$want_mn" "$have_mn" | sort -V | head -1)" != "$want_mn" ]; then
  echo "spec-gates: refusing to run: the mnemonic first in PATH is '${have_mn:-not found}' but the s5 spec names mnemonic $want_mn or later (put mnemonic $want_mn or later first in PATH)" >&2
  exit 2
fi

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
