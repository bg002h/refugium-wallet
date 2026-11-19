#!/usr/bin/env bash
# plan-w2-gate.sh: the gate of the W2 build plan (mr-gui's side of the sitting).
#
# Modes:
#   static      the spec gate (and its self-test), plan-w2-check.py (rows, FILTER lines, coverage map,
#               FOLLOWUPS, errata), `ci/code-docs-check.sh`
#   built       static, then for the steps named in STEPS (default: every step the plan lists): each
#               FILTER, EXTEND and CHANGE line's `cargo nextest list` match count equals its printed
#               count (a short or zero count fails); the fixtures; the phase D greps (step D3, D4 in
#               STEPS); the pin (step A2 in STEPS); no file outside this repository or under
#               docs/manual in the diff against BASE (default origin/main)
#   red-proof   plants one fault per check in a copy of the plan, the coverage map and the spec; each
#               must make `static` exit non-zero (the gate going RED, shown once)
#
# Environment (required): PLAN SPEC COV FOLLOWUPS (the plan, the spec, the coverage TSV, the follow-ups
# file); TRACE (the TRACE file, built mode, from step D1 on). Optional: STEPS="D1 D2 ..."; BASE;
# RW_RUN (words that run cargo; default `nix --extra-experimental-features nix-command\ flakes develop .# -c`;
# set it empty to use the cargo on PATH); OUT (output dir). File names are not written in this
# script (ci/code-docs-check.sh); the values come from the environment.
# Run once to a file and grep ^FAIL / ^RESULT.
#
# It does NOT cover: whether a row's expected output is what the spec means beyond the quotes; the
# planted-mutant runs (each GREEN commit message carries them); layout, colours, the spoken form;
# a real terminal, a real mr-sitting or a real node; the toolkit manual (no change is expected; built
# mode checks only that the diff holds no docs/manual path); a spec sentence the coverage author did
# not list; `.github` beyond the phase D greps; the windows, xvfb and regtest jobs (CI on the head).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here" || exit 2
mode=${1:-static}
for v in PLAN SPEC COV FOLLOWUPS; do
  [ -n "${!v:-}" ] || { echo "FAIL environment variable $v not set"; exit 2; }
done
export PLAN SPEC COV FOLLOWUPS
OUT=${OUT:-$(mktemp -d /scratch/cache/plan-w2-gate.XXXXXX)}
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
  if bash scripts/spec-gate-w2.sh "$SPEC" >"$OUT/spec-gate.txt" 2>&1; then
    ok "spec gate: $(tail -1 "$OUT/spec-gate.txt")"
  else fail "spec gate failed: see $OUT/spec-gate.txt"; fi
  if bash scripts/spec-gate-w2.sh --self-test >"$OUT/spec-gate-self.txt" 2>&1; then
    ok "spec gate self-test"
  else fail "spec gate self-test failed: see $OUT/spec-gate-self.txt"; fi
  if python3 -I scripts/plan-w2-check.py >"$OUT/check.txt" 2>&1; then
    ok "plan-w2-check.py: $(tail -1 "$OUT/check.txt")"
  else grep '^FAIL' "$OUT/check.txt" | head -20; fail "plan-w2-check.py failed: see $OUT/check.txt"; fi
  if bash ci/code-docs-check.sh >"$OUT/code-docs.txt" 2>&1; then
    ok "ci/code-docs-check.sh"
  else fail "ci/code-docs-check.sh failed: see $OUT/code-docs.txt"; fi
}

# filters: print "<kind> <step> <pkg> <target> <count> <names>" lines of the plan
filters() { grep -E '^(FILTER|EXTEND|CHANGE) [A-D][0-9]+[a-z]? ' "$PLAN"; }

in_steps() { [ -z "${STEPS:-}" ] || [[ " $STEPS " == *" $1 "* ]]; }

built() {
  static
  while read -r kind step pkg tgt cnt names; do
    in_steps "$step" || continue
    expr=""
    for n in $names; do expr="${expr:+$expr | }test(=$n)"; done
    if ! "${run[@]}" cargo nextest list --locked -p "$pkg" --test "$tgt" -E "$expr" --message-format oneline \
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
  done < <(filters)
  if [ -n "${TRACE:-}" ] && [ -f "$TRACE" ]; then
    for r in $(grep -oE '^\| (w2_[a-z0-9_]+) \|' "$SPEC" | tr -d '| ' | sort -u); do
      grep -q "$r" "$TRACE" || fail "TRACE lacks row $r"
    done
    ok "TRACE names every spec row"
  fi
  fx=crates/refugium-view/tests/fixtures/w2
  if in_steps A3 && [ -d "$fx" ]; then
    awk '/^```text w2-plan-example/{f=1;next} /^```/{f=0} f' "$SPEC" >"$OUT/plan-example.spec"
    cmp -s "$OUT/plan-example.spec" "$fx/plan-example.txt" && ok "plan-example.txt equals the spec block" || fail "plan-example.txt differs from the spec block"
  fi
  if in_steps A5 && [ -f "$fx/handback-example.txt" ]; then
    want=$(sha256sum "$fx/plan-example.txt" | cut -d' ' -f1)
    grep -q "^plan-sha256 $want\$" "$fx/handback-example.txt" && ok "handback-example.txt carries the plan's SHA-256" || fail "handback-example.txt plan-sha256 is not the SHA-256 of plan-example.txt"
  fi
  if in_steps D3; then
    if git grep -nE 'features sitting|sitting-feature-check' -- .github >"$OUT/d3.txt"; then fail "CI still names the sitting feature: $(head -1 "$OUT/d3.txt")"; else ok "CI holds no sitting feature step"; fi
    [ ! -e scripts/sitting-feature-check.sh ] && ok "sitting-feature-check.sh removed" || fail "sitting-feature-check.sh still present"
  fi
  if in_steps D2; then
    if git grep -nE 'crate::sitting([^_[:alnum:]]|$)|CARGO_FEATURE_SITTING|feature = "sitting"' -- crates Cargo.toml >"$OUT/d2.txt"; then fail "code still names the sitting feature: $(head -1 "$OUT/d2.txt")"; else ok "no code names the sitting feature"; fi
  fi
  if in_steps D4; then
    for e in $(grep -E '^## w14s4-' "$FOLLOWUPS" | sed 's/^## //'); do
      blk=$(awk -v n="## $e" '$0==n{f=1;print;next} /^## /{f=0} f' "$FOLLOWUPS")
      if echo "$blk" | grep -q 'Status: owed-to-build' && echo "$blk" | grep -qi 'Sitting build' && ! echo "$blk" | grep -qi 'mr '; then
        fail "w14s4 entry $e names only the Sitting build and is still owed-to-build"
      fi
    done
    ok "w14s4 Sitting-only entries are closed"
  fi
  if in_steps A2; then
    rev=$(grep -E '^mr-codec' Cargo.toml | grep -oE 'rev = "[0-9a-f]+"' | grep -oE '[0-9a-f]{7,}')
    [ "${#rev}" -eq 40 ] && ok "mr-codec pinned by 40-hex rev $rev" || fail "mr-codec is not pinned by a 40-hex rev (got '$rev')"
    grep -q "rev=$rev" Cargo.lock && ok "Cargo.lock agrees" || fail "Cargo.lock does not name rev $rev"
    if git grep -nE 'branch *=' -- Cargo.toml | grep -q mr-codec; then fail "mr-codec pinned to a branch"; fi
  fi
  base=${BASE:-origin/main}
  if git rev-parse --verify -q "$base" >/dev/null; then
    if git diff --name-only "$base"...HEAD | grep -qE '^docs/manual'; then fail "the diff touches docs/manual"; else ok "no docs/manual path in the diff"; fi
  fi
}

redproof() {
  t=$(mktemp -d "$OUT/rp.XXXXXX")
  cp "$PLAN" "$t/plan.md"; cp "$COV" "$t/cov.tsv"; cp "$SPEC" "$t/spec.md"
  probe() { # name, then the three paths the broken copy uses
    PLAN=$2 COV=$3 SPEC=$4 python3 -I scripts/plan-w2-check.py >"$t/$1.out" 2>&1
    rc=$?
    if [ "$rc" -ne 0 ]; then ok "red: $1 -> exit $rc: $(grep '^FAIL' "$t/$1.out" | head -1)"; else fail "red: $1 was not caught (exit 0)"; fi
  }
  # 1. a coverage quote altered
  sed '5s/\t/ xx\t/3' "$t/cov.tsv" >"$t/cov1.tsv"; probe quote-altered "$t/plan.md" "$t/cov1.tsv" "$t/spec.md"
  # 2. a FILTER name misspelled
  sed '0,/^FILTER A1 refugium-view w2_sitting 19 w2_page_parts/s//FILTER A1 refugium-view w2_sitting 19 w2_page_partz/' "$t/plan.md" >"$t/plan2.md"; probe filter-name "$t/plan2.md" "$t/cov.tsv" "$t/spec.md"
  # 3. a printed count short
  sed '0,/^FILTER A1 refugium-view w2_sitting 19 /s//FILTER A1 refugium-view w2_sitting 18 /' "$t/plan.md" >"$t/plan3.md"; probe count-short "$t/plan3.md" "$t/cov.tsv" "$t/spec.md"
  # 4. a spec row dropped from the coverage map
  grep -v 'w2_networked_warns' "$t/cov.tsv" >"$t/cov4.tsv"; probe row-uncovered "$t/plan.md" "$t/cov4.tsv" "$t/spec.md"
  # 5. a code fence in the plan
  { cat "$t/plan.md"; printf '%s\n' '```' x '```'; } >"$t/plan5.md"; probe code-fence "$t/plan5.md" "$t/cov.tsv" "$t/spec.md"
  echo "(red proofs in $t)"
}

case "$mode" in
  static) static ;;
  built) built ;;
  red-proof) redproof ;;
  *) echo "usage: $0 static|built|red-proof"; exit 2 ;;
esac
if [ "$fails" -eq 0 ]; then echo "RESULT ok ($mode)"; exit 0; else echo "RESULT FAIL ($mode): $fails"; exit 1; fi
