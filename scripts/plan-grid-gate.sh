#!/usr/bin/env bash
# plan-grid-gate.sh: the gate of the grid build plan (the mr-gui dashboard's grid body).
#
# Modes:
#   static      the spec gate (and its self-test), plan-grid-check.py (rows, FILTER/CHANGE/SEAM lines, coverage
#               map with every spec sentence listed, FOLLOWUPS, errata, no code fence), `ci/code-docs-check.sh`
#   built       (also `--built`) static, then for the steps named in STEPS (default: every step): each FILTER,
#               CHANGE and SEAM line's `cargo nextest list` match count equals its printed count (a short or zero
#               count fails; a test target named regtest_* is listed with --features test-regtest --run-ignored
#               all); step 6.1: scripts/regtest.sh's EXPECT_310100 is at least the base's value plus the new
#               rows; no docs/manual path in the diff against BASE (default origin/main)
#   red-proof   plants one fault per check in a copy of the plan, the coverage map or the spec; each must make
#               plan-grid-check.py exit non-zero (the gate going RED, shown once)
#
# Environment (required): PLAN SPEC COV FOLLOWUPS (the plan, the spec, the coverage TSV, the follow-ups file).
# Optional: STEPS="1.1 1.2 ..."; BASE; RW_RUN (words that run cargo; default
# `nix --extra-experimental-features nix-command\ flakes develop .# -c`; set it empty to use the cargo on PATH);
# OUT (output dir); MR_REPO, COORD_REPO, INPUTS (the spec gate's). File names are not written in this script
# (ci/code-docs-check.sh); the values come from the environment. Run once to a file and grep ^FAIL / ^RESULT.
#
# It does NOT cover: whether a row's expected output is what the spec means beyond the quotes; that the row a
# sentence is assigned to is the right one (the map assigns rows per bullet; it checks only that every sentence
# of GR-2..GR-18, GR-20, GR-22 and GR-23 is listed); the planted-mutant runs (each GREEN commit message carries
# them); layout, colours, the spoken form; a real node or display (the xvfb and regtest jobs on the head); the
# toolkit manual (none expected; built mode only checks the diff holds no docs/manual path); that a regtest
# row's Core behaviour is right; SEAM tests before the screens build exists (counted in built mode only);
# `.github`.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here" || exit 2
mode=${1:-static}
[ "$mode" = "--built" ] && mode=built
[ "$mode" = "--static" ] && mode=static
for v in PLAN SPEC COV FOLLOWUPS; do
  [ -n "${!v:-}" ] || { echo "FAIL environment variable $v not set"; exit 2; }
done
export PLAN SPEC COV FOLLOWUPS
OUT=${OUT:-$(mktemp -d /scratch/cache/plan-grid-gate.XXXXXX)}
mkdir -p "$OUT"
fails=0
fail() { echo "FAIL $*"; fails=$((fails + 1)); }
ok() { echo "ok   $*"; }

if [ "${RW_RUN+set}" = set ]; then
  # shellcheck disable=SC2206
  run=($RW_RUN)
else
  run=(nix --extra-experimental-features "nix-command flakes" develop .# -c)
fi

static() {
  if bash scripts/spec-gate-grid.sh "$SPEC" >"$OUT/spec-gate.txt" 2>&1; then
    ok "spec gate: $(tail -1 "$OUT/spec-gate.txt")"
  else fail "spec gate failed: see $OUT/spec-gate.txt"; fi
  if bash scripts/spec-gate-grid.sh --self-test "$SPEC" >"$OUT/spec-gate-self.txt" 2>&1; then
    ok "spec gate self-test"
  else fail "spec gate self-test failed: see $OUT/spec-gate-self.txt"; fi
  if python3 -I scripts/plan-grid-check.py >"$OUT/check.txt" 2>&1; then
    ok "plan-grid-check.py: $(tail -1 "$OUT/check.txt")"
  else grep '^FAIL' "$OUT/check.txt" | head -20; fail "plan-grid-check.py failed: see $OUT/check.txt"; fi
  if bash ci/code-docs-check.sh >"$OUT/code-docs.txt" 2>&1; then
    ok "ci/code-docs-check.sh"
  else fail "ci/code-docs-check.sh failed: see $OUT/code-docs.txt"; fi
}

in_steps() { [ -z "${STEPS:-}" ] || [[ " $STEPS " == *" $1 "* ]]; }

built() {
  static
  while read -r kind step pkg tgt cnt names; do
    in_steps "$step" || continue
    expr=""
    for n in $names; do expr="${expr:+$expr | }test(=$n)"; done
    extra=()
    case "$tgt" in regtest_*) extra=(--features test-regtest --run-ignored all) ;; esac
    if ! "${run[@]}" cargo nextest list --locked -p "$pkg" --test "$tgt" "${extra[@]}" -E "$expr" --message-format oneline \
        >"$OUT/list-$step-$tgt.txt" 2>"$OUT/list-$step-$tgt.err"; then
      fail "$kind $step $pkg $tgt: nextest list failed (see $OUT/list-$step-$tgt.err)"; continue
    fi
    got=0
    for n in $names; do
      c=$(grep -cE "(^|[ :])$n\$" "$OUT/list-$step-$tgt.txt")
      [ "$c" -eq 1 ] || fail "$kind $step $tgt: $n matches $c times, expected 1"
      got=$((got + c))
    done
    [ "$got" -eq "$cnt" ] && [ "$cnt" -gt 0 ] && ok "$kind $step $tgt: $got of $cnt" || fail "$kind $step $tgt: $got matches, printed $cnt"
  done < <(grep -E '^(FILTER|CHANGE|SEAM) [0-9]\.[0-9] ' "$PLAN")
  if in_steps 6.1 && [ -f scripts/regtest.sh ]; then
    n=$(grep -E '^FILTER 6\.1 refugium-view regtest_grid ' "$PLAN" | awk '{print $5}')
    e=$(grep -E '^EXPECT_310100=' scripts/regtest.sh | cut -d= -f2)
    b=$(git show "${BASE:-origin/main}:scripts/regtest.sh" 2>/dev/null | grep -E '^EXPECT_310100=' | cut -d= -f2)
    if [ -n "$b" ] && [ "$e" -ge $((b + n)) ]; then ok "regtest.sh EXPECT_310100=$e covers base $b plus $n new rows"
    else fail "regtest.sh EXPECT_310100=$e is below base '$b' plus $n new 6.1 rows"; fi
  fi
  base=${BASE:-origin/main}
  if git rev-parse --verify -q "$base" >/dev/null; then
    if git diff --name-only "$base"...HEAD | grep -qE '^docs/manual'; then fail "the diff touches docs/manual"; else ok "no docs/manual path in the diff"; fi
  fi
}

redproof() {
  t=$(mktemp -d "$OUT/rp.XXXXXX")
  cp "$PLAN" "$t/plan.md"; cp "$COV" "$t/cov.tsv"; cp "$SPEC" "$t/spec.md"
  probe() { # name, then the plan, coverage and spec paths the broken copy uses
    PLAN=$2 COV=$3 SPEC=$4 python3 -I scripts/plan-grid-check.py >"$t/$1.out" 2>&1
    rc=$?
    if [ "$rc" -ne 0 ]; then ok "red: $1 -> exit $rc: $(grep '^FAIL' "$t/$1.out" | head -1)"; else fail "red: $1 was not caught (exit 0)"; fi
  }
  # 1. a coverage quote altered
  awk 'BEGIN{FS=OFS="\t"} NR==6{$3=$3 " xx"} {print}' "$t/cov.tsv" >"$t/cov1.tsv"; probe quote-altered "$t/plan.md" "$t/cov1.tsv" "$t/spec.md"
  # 2. a FILTER name misspelled
  sed '0,/^FILTER 1.1 refugium-view grid 6 grid_coin_opening_oldest/s//FILTER 1.1 refugium-view grid 6 grid_coin_opening_oldesx/' "$t/plan.md" >"$t/plan2.md"; probe filter-name "$t/plan2.md" "$t/cov.tsv" "$t/spec.md"
  # 3. a printed count short
  sed '0,/^FILTER 1.1 refugium-view grid 6 /s//FILTER 1.1 refugium-view grid 5 /' "$t/plan.md" >"$t/plan3.md"; probe count-short "$t/plan3.md" "$t/cov.tsv" "$t/spec.md"
  # 4. a spec row dropped from the coverage map
  grep -v 'grid_footer_totals' "$t/cov.tsv" >"$t/cov4.tsv"; probe row-uncovered "$t/plan.md" "$t/cov4.tsv" "$t/spec.md"
  # 5. a code fence in the plan
  { cat "$t/plan.md"; printf '%s\n' '```' x '```'; } >"$t/plan5.md"; probe code-fence "$t/plan5.md" "$t/cov.tsv" "$t/spec.md"
  # 6. a CHANGE name that is no test
  sed '0,/^CHANGE 1.5 mr-gui round_screens 2 w38_every_screen_shift_tab_back_one_forward_one /s//CHANGE 1.5 mr-gui round_screens 2 w38_every_screen_shift_tab_back_one_forward_onx /' "$t/plan.md" >"$t/plan6.md"; probe change-name "$t/plan6.md" "$t/cov.tsv" "$t/spec.md"
  # 7. a row in the wrong step
  sed '0,/^| grid_ring_drains_from_twelve | 1.4 |/s//| grid_ring_drains_from_twelve | 1.3 |/' "$t/plan.md" >"$t/plan7.md"; probe row-step "$t/plan7.md" "$t/cov.tsv" "$t/spec.md"
  # 8. a text id dropped from the coverage map
  grep -vF '| T-GR-93 |' "$t/cov.tsv" >"$t/cov8.tsv"; probe text-id-uncovered "$t/plan.md" "$t/cov8.tsv" "$t/spec.md"
  # 9. one sentence dropped from the coverage map (the first sentence of GR-3.3)
  awk 'BEGIN{FS=OFS="\t"} !($2=="GR-3" && $3 ~ /^[*][*]Window start[.][*][*]/){print}' "$t/cov.tsv" >"$t/cov9.tsv"; probe sentence-unlisted "$t/plan.md" "$t/cov9.tsv" "$t/spec.md"
  # 10. a sentence added to the spec that no coverage line has
  sed '0,/^- \*\*Window\*\*: the part of the time line the grid draws (GR-3)\./s//&  The window never shows an unlisted sentence./' "$t/spec.md" >"$t/spec10.md"; probe spec-sentence-added "$t/plan.md" "$t/cov.tsv" "$t/spec10.md"
  echo "(red proofs in $t)"
}

case "$mode" in
  static) static ;;
  built) built ;;
  red-proof) redproof ;;
  *) echo "usage: $0 static|built|--built|red-proof"; exit 2 ;;
esac
if [ "$fails" -eq 0 ]; then echo "RESULT ok ($mode)"; exit 0; else echo "RESULT FAIL ($mode): $fails"; exit 1; fi
