#!/usr/bin/env bash
# plan-preset-gate.sh: the gate of the Preset multi-role build plan.
#
# Modes:
#   static              plan checks, the spec gate (+ its self-test), red proofs of the checker
#   build               S5 landed, the mr-codec pin, FILTER/KILL/CHANGE name counts in `cargo nextest list`
#   red <G>             the group's FILTER rows run and ALL fail (a RED commit's proof); G = G1..G7
#   green-group <G>     the group's rows pass (kill rows too), and the CHANGE tests of groups up to G pass
#   green               static (post-G0) + build + every group + the s4-spec-gate citeless check + full CI
#
# Environment: PLAN SPEC COV (defaults: this repository's files); FOLLOWUPS is required (exit 2 when unset).
# Needs the `nix develop .#` devShell (cargo-deny, MinGW-w64, and the toolchain that links mr-gui's
# tests), with $HOME/.cargo/bin on its PATH for the installed `mr` (93643997 or later).
#
# FULL CI PLUS THE MUTATION GATE IS THE BUILD'S GATE. This script is the plan's gate: it does not
# replace the CI jobs of every touched repo, nor coordinator/scripts/mutation-gate.sh on the final head.
#
# It does NOT cover: what a row's expected text means beyond the plan's QUOTE lines; layout, spoken
# text, styling; the xvfb, regtest and Windows jobs (CI on the head; w38_xvfb's CHANGE+ test is name-checked only); the planted-mutant runs at each
# GREEN and the four kill-row mutants (the build report lists them); the parked follow-ups; the
# wording review; the mr and toolkit repositories; that S6's KIT_TITLE_WITH_ROLE is on main before G6.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
# Outside the devShell, rustup's cargo comes first. Inside it, the devShell's own cargo stays first.
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-static}
export PLAN=${PLAN:-design/PLAN_preset_multi_role.md}
export SPEC=${SPEC:-design/SPEC_preset_multi_role.md}
export COV=${COV:-design/PLAN_preset_multi_role-coverage.tsv}
[ -n "${FOLLOWUPS:-}" ] || { echo "usage: FOLLOWUPS=<the follow-ups file> $0 static|build|red <group>|green-group <group>|green"; exit 2; }
export FOLLOWUPS
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }
check() { python3 -I scripts/plan-preset-check.py "$@"; }
crate_of() { case $1 in view) echo refugium-view ;; gui) echo mr-gui ;; esac; }
filters() { grep '^FILTER ' "$PLAN"; }
kills() { grep '^KILL ' "$PLAN"; }
# CHANGE lines with a helper's name replaced by the test that calls it (VIA lines)
changes() {
  grep -E '^CHANGE\+? ' "$PLAN" | while read -r k c b n g; do
    v=$(awk -v c="$c" -v b="$b" -v n="$n" '$1=="VIA" && $2==c && $3==b && $4==n {print $5}' "$PLAN")
    echo "$k $c $b ${v:-$n} $g"
  done
}
expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }
# How many of the named tests `cargo nextest list` shows (exact names; -T human prints one indented
# name per line).
listed() { # crate binary names...
  local c=$1 b=$2; shift 2
  local re; re=$(IFS='|'; echo "$*")
  cargo nextest list --locked -T human -p "$(crate_of "$c")" --test "$b" -E "$(expr_of "$@")" 2>/dev/null | grep -cE "^    ($re)\$"
}
group_le() { [ "${1#G}" -le "${2#G}" ]; }

part_static() {
  echo "== part 1: plan checks"; check "$@" || bad "plan checks"
  echo "== part 2: the spec gate"
  scripts/preset-spec-gate.sh > "$out/spec-gate.txt" 2>&1 && good "spec gate: $(grep -c '^ok' "$out/spec-gate.txt") ok lines" || { bad "spec gate"; tail -5 "$out/spec-gate.txt"; }
  scripts/preset-spec-gate.sh --self-test > "$out/spec-self.txt" 2>&1 && good "spec gate self-test" || { bad "spec gate self-test"; tail -5 "$out/spec-self.txt"; }
  echo "== part 3: red proofs of the checker"
  local w; w=$(mktemp -d "$out/red.XXXX")
  sed '5d' "$COV" > "$w/cov-missing"
  awk -F'\t' -v OFS='\t' 'NR==5{$3="NO SUCH QUOTE"}1' "$COV" > "$w/cov-quote"
  awk -F'\t' -v OFS='\t' 'NR==5{$4="no_such_row"}1' "$COV" > "$w/cov-row"
  sed 's/^| `pm_gate_items` | view | create_round | G4 | red |$/| `pm_gate_items_x` | view | create_round | G4 | red |/' "$PLAN" > "$w/plan-row"
  grep -v '^DISP preset-spec-r3-m1-pm3-notice-seat-set ' "$PLAN" > "$w/plan-disp"
  grep -v '^CLOSE preset-s4-minors-build ' "$PLAN" > "$w/plan-close"
  # G8 closes both entries; the two proofs reopen theirs in a copy of FOLLOWUPS so they hold before and after G8
  sed '/^## preset-spec-r3-m1-pm3-notice-seat-set$/,/^## /s/^- Status: .*/- Status: deferred-minor/' "$FOLLOWUPS" > "$w/fu-disp"
  sed '/^## preset-s4-minors-build$/,/^## /s/^- Status: .*/- Status: owed-to-build/' "$FOLLOWUPS" > "$w/fu-close"
  grep -v '^CHANGE view create_menu gate_limit_legs ' "$PLAN" > "$w/plan-chg"
  grep -v '^VIA view create_menu gate_limit_legs ' "$PLAN" > "$w/plan-via"
  sed 's/^CHANGE+ view create_round step2_glance G3$/CHANGE+ view create_round step2_glance_no_such G3/' "$PLAN" > "$w/plan-fn"
  grep -v '^FILTER G4 ' "$PLAN" > "$w/plan-filter"
  sed 's/^QUOTE PT-1 .*/QUOTE PT-1 This setup has keys for co-signers./' "$PLAN" > "$w/plan-quote"
  sed 's/^DISP s4-close-fix-r1-n4 park .*/DISP s4-close-fix-r1-n4 park Preset plan r1 fold/' "$PLAN" > "$w/plan-park"
  prove() { # label expected-text env...
    local label=$1 want=$2; shift 2
    local o; o=$(env "$@" python3 -I scripts/plan-preset-check.py 2>&1); local rc=$?
    if [ $rc -eq 1 ] && grep -q "$want" <<<"$o"; then good "red proof: $label fails ($want)"; else bad "red proof: $label did not fail as expected (rc=$rc)"; fi
  }
  prove "deleted coverage line" "spec units without a coverage line" COV="$w/cov-missing"
  prove "bad coverage quote" "coverage quote not on line" COV="$w/cov-quote"
  prove "bad coverage row" "is not in the index" COV="$w/cov-row"
  prove "wrong row name" "index pm_ rows differ" PLAN="$w/plan-row"
  # control: each copy holds its entry reopened, and with the plan's line in place the checker names no failure for it
  reopened() { awk -v n="$2" '$0=="## "n{e=1;next} /^## /{e=0} e&&/^- Status: /{print $3}' "$1"; }
  # The checker exits 1 when it names a failure, so a pipeline under pipefail would hide the match: keep the
  # output and search it. A run that never reached its verdict (exit 2, a traceback) is not a pass.
  unnamed() { # id env...
    local id=$1 o rc=0; shift
    o=$(env "$@" python3 -I scripts/plan-preset-check.py 2>&1) || rc=$?
    [ "$rc" -le 1 ] && ! grep -q '^Traceback' <<<"$o" && ! grep -qF -- "$id" <<<"$o"
  }
  [ "$(reopened "$w/fu-disp" preset-spec-r3-m1-pm3-notice-seat-set)" = deferred-minor ] && [ "$(reopened "$w/fu-close" preset-s4-minors-build)" = owed-to-build ] \
    && unnamed preset-spec-r3-m1-pm3-notice-seat-set FOLLOWUPS="$w/fu-disp" \
    && unnamed preset-s4-minors-build FOLLOWUPS="$w/fu-close" \
    && good "red proof control: the reopened entries pass with their DISP and CLOSE lines" || bad "red proof control: an entry is not reopened, or fails with its line in place"
  prove "removed disposition" "deferred-minor with no disposition: preset-spec-r3-m1-pm3-notice-seat-set" PLAN="$w/plan-disp" FOLLOWUPS="$w/fu-disp"
  prove "removed closing line" "owed-to-build preset-s4-minors-build has no CLOSE line" PLAN="$w/plan-close" FOLLOWUPS="$w/fu-close"
  prove "removed CHANGE line" "CHANGE lines differ" PLAN="$w/plan-chg"
  prove "CHANGE name not a fn" "CHANGE test is no fn" PLAN="$w/plan-fn"
  prove "removed VIA line" "is a helper with no VIA line" PLAN="$w/plan-via"
  prove "removed FILTER line" "FILTER and KILL union differs" PLAN="$w/plan-filter"
  prove "QUOTE not in the spec" "not in the spec" PLAN="$w/plan-quote"
  prove "DISP parked to the r1 fold" "parked to the plan's own r1 fold" PLAN="$w/plan-park"
}

part_build() {
  echo "== part 4: build state"
  [ -f crates/refugium-view/src/create/menu/seedpage.rs ] && good "S5 has landed (menu/seedpage.rs exists)" || bad "S5 has not landed: crates/refugium-view/src/create/menu/seedpage.rs is missing"
  local rev; rev=$(grep -o 'mr-codec.*rev = "[0-9a-f]*"' Cargo.toml | grep -o '[0-9a-f]\{40\}' | head -1)
  # old on purpose: This plan checks ancestry from its original minimum revision.
  if [ "$rev" = "93643997723a42eff286ae28d7022a8ab4c6cee2" ] || { [ -d "${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}/.git" ] && git -C "${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}" merge-base --is-ancestor 93643997723a42eff286ae28d7022a8ab4c6cee2 "$rev" 2>/dev/null; }; then
    good "mr-codec pin $rev is 93643997 or a descendant"
  # old on purpose: The failure message names that same minimum revision.
  else bad "mr-codec pin is $rev, not 93643997723a42eff286ae28d7022a8ab4c6cee2 or a descendant"; fi
  grep -q "$rev" Cargo.lock || bad "Cargo.lock does not carry the Cargo.toml pin"
  local k g c b names want got
  while read -r k g c b names; do
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" $names)
    if [ "$got" = "$want" ]; then good "$k $g lists $got/$want"; else bad "$k $g lists $got of $want"; fi
  done < <(filters; kills)
  for k in view:create_round view:create_menu gui:create_round_behaviour gui:create_menu_behaviour gui:round_screens gui:node_screen; do
    c=${k%%:*}; b=${k##*:}
    names=$(changes | awk -v c="$c" -v b="$b" '$2==c && $3==b {print $4}' | tr '\n' ' ')
    [ -n "$names" ] || continue
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" $names)
    if [ "$got" = "$want" ]; then good "CHANGE tests of $b: $got/$want listed"; else bad "CHANGE tests of $b: $got of $want listed"; fi
  done
  got=$(listed view create_round create_step2_seat_map step2_gate_order)
  [ "$got" = 2 ] && good "list base: 2 of 2 existing create_round tests" || bad "list base: $got of 2 existing create_round tests"
  got=$(listed view create_round create_step2_seat_map no_such_test_preset)
  [ "$got" = 1 ] && good "red proof: with one name missing the list count gives 1 of 2" || bad "red proof: with one name missing the list count gives $got, not 1"
}

run_names() { # label want-failures? crate binary names...
  local label=$1 mode=$2 c=$3 b=$4; shift 4
  local want=$#; local runs="$want tests"; [ "$want" = 1 ] && runs="1 test"
  local log="$out/run-$label-$mode.txt"
  cargo nextest run --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of "$@")" --no-fail-fast > "$log" 2>&1
  if [ "$mode" = red ]; then
    grep -q "$runs run: 0 passed, $want failed" "$log" && good "RED $label: $want rows run, all fail" || bad "RED $label: expected '$runs run: 0 passed, $want failed' ($log)"
  else
    grep -q "$runs run: $want passed" "$log" && good "GREEN $label: $want pass" || bad "GREEN $label: expected '$runs run: $want passed' ($log)"
  fi
}

run_group() { # group red|green
  local g c b names
  read -r _ g c b names < <(filters | awk -v g="$1" '$2==g')
  [ -n "$names" ] || { bad "no FILTER line for group $1"; return; }
  run_names "$1" "$2" "$c" "$b" $names
  if [ "$2" = green ]; then
    read -r _ g c b names < <(kills | awk -v g="$1" '$2==g')
    [ -n "$names" ] && run_names "$1-kill" green "$c" "$b" $names
    local k
    for k in view:create_round view:create_menu gui:create_round_behaviour gui:create_menu_behaviour gui:round_screens gui:node_screen; do
      c=${k%%:*}; b=${k##*:}
      names=$(changes | awk -v c="$c" -v b="$b" -v g="$1" '$2==c && $3==b && (substr($5,2)+0)<=(substr(g,2)+0) {print $4}' | tr '\n' ' ')
      [ -n "$names" ] && run_names "$1-change-$b" green "$c" "$b" $names
    done
  fi
}

part_run() {
  echo "== part 5: run"
  local g; for g in G1 G2 G3 G4 G5 G6 G7; do run_group $g green; done
  echo "== s4-spec-gate: a citeless file says so"
  local f; f=$(mktemp "$out/citeless.XXXX"); echo "no cites here" > "$f"
  local o; o=$(scripts/s4-spec-gate.sh "$f" 2>&1 || true); grep -qi "no cites" <<<"$o" && good "s4-spec-gate says 'no cites'" || bad "s4-spec-gate does not say 'no cites' for a citeless file"
  echo "== full CI (RULES: Builds and tests)"
  step() { local l=$1; shift; "$@" > "$out/ci-$l.txt" 2>&1 && good "ci: $l" || bad "ci: $l (see $out/ci-$l.txt)"; }
  step fmt cargo fmt --all --check
  step nextest cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8
  step doc cargo test --locked --workspace --doc
  step clippy cargo clippy --locked --workspace --all-targets -- -D warnings
  step clippy-windows cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings
  step deny-self-test bash scripts/deny.sh --self-test
  step codec-check bash scripts/codec-check.sh
  step codec-check-self-test bash scripts/codec-check.sh --self-test
  step unwrap-deny bash scripts/check-unwrap-deny.sh
  step run-decision-test bash ci/run-decision-test.sh
  step code-docs-check bash ci/code-docs-check.sh
  grep -h 'tests run' "$out/ci-nextest.txt" | tail -1
}

out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/plan-preset-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
case $mode in
  static) part_static ;;
  build) part_build ;;
  red) run_group "${2:?group}" red ;;
  green-group) run_group "${2:?group}" green ;;
  green) part_static --want-post-edits; part_build; part_run ;;
  *) echo "usage: $0 static|build|red <group>|green-group <group>|green"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
