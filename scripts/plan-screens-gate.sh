#!/usr/bin/env bash
# plan-screens-gate.sh: the gate of the screens-plan build plan (the mr-gui shell, dashboard, wallet screen, Receive,
# Send, Refresh the wait and Move forward).
#
# Modes:
#   static      the spec gate (and its self-test), plan-screens-check.py (rows, FILTER/CHANGE/HELPER lines,
#               coverage map, FOLLOWUPS, errata, no code fence), `ci/code-docs-check.sh`
#   built       static, then for the steps named in STEPS (default: every step): each FILTER and CHANGE line's
#               `cargo nextest list` match count equals its printed count (a short or zero count fails; a
#               test target named regtest_* is listed with --features test-regtest --run-ignored all);
#               the pin (step P1 in STEPS); no docs/manual path in the diff against BASE (default origin/main)
#   red-proof   plants one fault per check in a copy of the plan, the coverage map or the spec; each must make
#               plan-screens-check.py exit non-zero (the gate going RED, shown once)
#
# Environment (required): PLAN SPEC COV FOLLOWUPS (the plan, the spec, the coverage TSV, the follow-ups file).
# Optional: STEPS="A1 A2 ..."; BASE; RW_RUN (words that run cargo; default
# `nix --extra-experimental-features nix-command\ flakes develop .# -c`; set it empty to use the cargo on PATH);
# OUT (output dir). File names are not written in this script (ci/code-docs-check.sh); the values come from the
# environment. Run once to a file and grep ^FAIL / ^RESULT.
#
# It does NOT cover: whether a row's expected output is what the spec means beyond the quotes; the planted-mutant
# runs (each GREEN commit message carries them); layout, colours, the spoken form; a real node or display (the xvfb
# and regtest jobs on the head); the toolkit manual (none expected; built mode only checks the diff holds no
# docs/manual path); a spec sentence the coverage author did not list, and that the map assigns rows per spec
# bullet, not per clause; whether a regtest row's Core behaviour is right; `.github`.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here" || exit 2
mode=${1:-static}
for v in PLAN SPEC COV FOLLOWUPS; do
  [ -n "${!v:-}" ] || { echo "FAIL environment variable $v not set"; exit 2; }
done
export PLAN SPEC COV FOLLOWUPS
OUT=${OUT:-$(mktemp -d /scratch/cache/plan-screens-gate.XXXXXX)}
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
  if bash scripts/spec-gate-screens-plan.sh "$SPEC" >"$OUT/spec-gate.txt" 2>&1; then
    ok "spec gate: $(tail -1 "$OUT/spec-gate.txt")"
  else fail "spec gate failed: see $OUT/spec-gate.txt"; fi
  if bash scripts/spec-gate-screens-plan.sh --self-test "$SPEC" >"$OUT/spec-gate-self.txt" 2>&1; then
    ok "spec gate self-test"
  else fail "spec gate self-test failed: see $OUT/spec-gate-self.txt"; fi
  if python3 -I scripts/plan-screens-check.py >"$OUT/check.txt" 2>&1; then
    ok "plan-screens-check.py: $(tail -1 "$OUT/check.txt")"
  else grep '^FAIL' "$OUT/check.txt" | head -20; fail "plan-screens-check.py failed: see $OUT/check.txt"; fi
  if bash ci/code-docs-check.sh >"$OUT/code-docs.txt" 2>&1; then
    ok "ci/code-docs-check.sh"
  else fail "ci/code-docs-check.sh failed: see $OUT/code-docs.txt"; fi
}

in_steps() { [ -z "${STEPS:-}" ] || [[ " $STEPS " == *" $1 "* ]]; }

built() {
  static
  # CHANGE lines are listed once per (step, package, target); FILTER lines likewise.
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
  done < <(grep -E '^(FILTER|CHANGE) [A-GP][0-9]+[ab]? ' "$PLAN")
  if in_steps P1; then
    rev=$(grep -E '^mr-codec' Cargo.toml | grep -oE 'rev = "[0-9a-f]+"' | grep -oE '[0-9a-f]{7,}')
    [ "${#rev}" -eq 40 ] && ok "mr-codec pinned by 40-hex rev $rev" || fail "mr-codec is not pinned by a 40-hex rev (got '$rev')"
    # old on purpose: P1 checks that the wallet has moved off this revision.
    [ "$rev" != f2ec1a65e212bb233834464d34a681cef3f51cbb ] && ok "the pin moved off f2ec1a65" || fail "the pin is still f2ec1a65 (P1 moves it to mr master's merge of mr#201)"
    grep -q "rev=$rev" Cargo.lock && ok "Cargo.lock agrees" || fail "Cargo.lock does not name rev $rev"
    if git grep -nE 'branch *=' -- Cargo.toml | grep -q mr-codec; then fail "mr-codec pinned to a branch"; fi
  fi
  if in_steps G1 && [ -f scripts/regtest.sh ]; then
    n=$(grep -E '^FILTER G1 refugium-view regtest_screens ' "$PLAN" | awk '{print $5}')
    e=$(grep -E '^EXPECT_310100=' scripts/regtest.sh | cut -d= -f2)
    b=$(git show "${BASE:-origin/main}":scripts/regtest.sh | grep -E '^EXPECT_310100=' | cut -d= -f2)
    [ "$e" -eq $((b + n)) ] && ok "regtest.sh EXPECT_310100=$e is the base's $b plus the $n new rows" || fail "regtest.sh EXPECT_310100=$e, expected $((b + n)) (base $b plus $n)"
    grep -qF 'test(/^scpp_regtest_/)' scripts/regtest.sh && ok "regtest.sh's Core 31.1 FILTER selects scpp_regtest_" || fail "regtest.sh's FILTER does not select the scpp_regtest_ rows"
  fi
  base=${BASE:-origin/main}
  if git rev-parse --verify -q "$base" >/dev/null; then
    if git diff --name-only "$base"...HEAD | grep -qE '^docs/manual'; then fail "the diff touches docs/manual"; else ok "no docs/manual path in the diff"; fi
  fi
  for n in lock-kind-coin-opening lock-kind-refresh-recompute lock-kind-height-floor lock-kind-unordered; do
    grep -qE "^## $n\$" "$FOLLOWUPS" && ok "FOLLOWUPS has $n" || fail "FOLLOWUPS lacks $n (merge origin/main)"
  done
}

redproof() {
  t=$(mktemp -d "$OUT/rp.XXXXXX")
  cp "$PLAN" "$t/plan.md"; cp "$COV" "$t/cov.tsv"; cp "$SPEC" "$t/spec.md"
  probe() { # name, then the plan, coverage and spec paths the broken copy uses
    PLAN=$2 COV=$3 SPEC=$4 python3 -I scripts/plan-screens-check.py >"$t/$1.out" 2>&1
    rc=$?
    if [ "$rc" -ne 0 ]; then ok "red: $1 -> exit $rc: $(grep '^FAIL' "$t/$1.out" | head -1)"; else fail "red: $1 was not caught (exit 0)"; fi
  }
  # 1. a coverage quote altered
  awk 'BEGIN{FS=OFS="\t"} NR==6{$3=$3 " xx"} {print}' "$t/cov.tsv" >"$t/cov1.tsv"; probe quote-altered "$t/plan.md" "$t/cov1.tsv" "$t/spec.md"
  # 2. a FILTER name misspelled
  sed '0,/^FILTER B1 refugium-view screens_plan 5 scpp_wallet_descriptor_lookup/s//FILTER B1 refugium-view screens_plan 5 scpp_wallet_descriptor_lookuq/' "$t/plan.md" >"$t/plan2.md"; probe filter-name "$t/plan2.md" "$t/cov.tsv" "$t/spec.md"
  # 3. a printed count short
  sed '0,/^FILTER B1 refugium-view screens_plan 5 /s//FILTER B1 refugium-view screens_plan 4 /' "$t/plan.md" >"$t/plan3.md"; probe count-short "$t/plan3.md" "$t/cov.tsv" "$t/spec.md"
  # 4. a spec row dropped from the coverage map
  grep -v 'scp_continue_rereads_kind' "$t/cov.tsv" >"$t/cov4.tsv"; probe row-uncovered "$t/plan.md" "$t/cov4.tsv" "$t/spec.md"
  # 5. a code fence in the plan
  { cat "$t/plan.md"; printf '%s\n' '```' x '```'; } >"$t/plan5.md"; probe code-fence "$t/plan5.md" "$t/cov.tsv" "$t/spec.md"
  # 6. a CHANGE name that is no test
  sed '0,/^CHANGE A1 refugium-view balance 2 balance_shown_only_when /s//CHANGE A1 refugium-view balance 2 balance_shown_only_whem /' "$t/plan.md" >"$t/plan6.md"; probe change-name "$t/plan6.md" "$t/cov.tsv" "$t/spec.md"
  # 7. a row in the wrong step
  sed '0,/^| scp_recheck_texts | A1 |/s//| scp_recheck_texts | A2 |/' "$t/plan.md" >"$t/plan7.md"; probe row-step "$t/plan7.md" "$t/cov.tsv" "$t/spec.md"
  # 8. a text id dropped from the coverage map
  grep -vF '| T-WS-19 |' "$t/cov.tsv" >"$t/cov8.tsv"; probe text-id-uncovered "$t/plan.md" "$t/cov8.tsv" "$t/spec.md"
  echo "(red proofs in $t)"
}

case "$mode" in
  static) static ;;
  built) built ;;
  red-proof) redproof ;;
  *) echo "usage: $0 static|built|red-proof"; exit 2 ;;
esac
if [ "$fails" -eq 0 ]; then echo "RESULT ok ($mode)"; exit 0; else echo "RESULT FAIL ($mode): $fails"; exit 1; fi
