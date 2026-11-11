#!/usr/bin/env bash
# plan-saveload-gate.sh: the gate of the GUI save/load v0 build plan (design/PLAN_gui_save_load_v0.md).
#
# Modes:
#   static              plan checks, the spec gate (+ its self-test), red proofs of the checker
#   build               FILTER and CHANGE name counts in `cargo nextest list` (RED on a tree without the tests)
#   red <G>             the group's FILTER rows run and ALL fail (a RED commit's proof); G = P1a..P1d, P2..P7
#   green-group <G>     the group's rows pass, the CHANGE tests of groups up to G pass, the checker --after <G>;
#                       P1d also runs the four older spec gates
#   green               static + build + every group + the full CI list; fails while KDF_FROZEN is pending
#
# Environment: PLAN SPEC COV (defaults: this repository's files); FOLLOWUPS is required (exit 2 when unset);
# FOLLOWUPS_FILE defaults to FOLLOWUPS. SL_BASE_REV (default: the sha this plan was written at) pins the spec gate's cites; OUT = output dir.
# mr-gui tests need `nix develop .# -c`; inside it the devShell's cargo stays first.
#
# FULL CI PLUS THE MUTATION GATE IS EACH PHASE'S BUILD GATE. This script is the plan's gate: it replaces
# neither the CI jobs of every touched repo nor coordinator/scripts/mutation-gate.sh on the final head.
#
# It does NOT cover: that a row's expected output is what the spec means beyond the QUOTE lines and the
# spec gate's TRACE sentences; wording (SL-19 goes to the wording review); layout, focus order, spoken text;
# the fuzz crate's compile (needs nightly and the network); the xvfb, regtest and Windows jobs (CI on the
# head); the mutation gate and planted-mutant runs; zxcvbn scores; the reference-machine KDF benchmark; the
# toolkit manual and mnemonic-refugium; that a RED row also fails for the wrong implementation named in
# its "Catches" cell (the phase review reads those).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-static}
export PLAN=${PLAN:-design/PLAN_gui_save_load_v0.md}
export SPEC=${SPEC:-design/SPEC_gui_save_load_v0.md}
export COV=${COV:-design/PLAN_gui_save_load_v0-coverage.tsv}
export SL_BASE_REV=${SL_BASE_REV:-9565dc06a13cf1f9da5b21ab5122ffc4d93305b1}
[ -n "${FOLLOWUPS:-}" ] || { echo "usage: FOLLOWUPS=<the follow-ups file> $0 static|build|red <group>|green-group <group>|green"; exit 2; }
export FOLLOWUPS
export FOLLOWUPS_FILE=${FOLLOWUPS_FILE:-$FOLLOWUPS}
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }
check() { python3 -I scripts/plan-saveload-check.py "$@"; }
crate_of() { case $1 in view) echo refugium-view ;; gui) echo mr-gui ;; esac; }
filters() { grep '^FILTER ' "$PLAN"; }
changes() { grep -E '^CHANGE ' "$PLAN"; }
groups() { grep '^GROUPS ' "$PLAN" | cut -d' ' -f2-; }
expr_of() { local e="" n; for n in "$@"; do e="${e:+$e | }test(=$n)"; done; echo "$e"; }
listed() { # crate binary names...: how many of the names `cargo nextest list` shows
  local c=$1 b=$2; shift 2
  local re; re=$(IFS='|'; echo "$*")
  cargo nextest list --locked -T human -p "$(crate_of "$c")" --test "$b" -E "$(expr_of "$@")" 2>/dev/null | grep -cE "^    ($re)\$"
}
# 0 when group $1 is at or before group $2 in the GROUPS order
group_le() { local i=0 a=-1 z=-1 g; for g in $(groups); do [ "$g" = "$1" ] && a=$i; [ "$g" = "$2" ] && z=$i; i=$((i + 1)); done; [ "$a" -ge 0 ] && [ "$z" -ge 0 ] && [ "$a" -le "$z" ]; }

part_static() {
  echo "== part 1: plan checks"; check "$@" || bad "plan checks"
  echo "== part 2: the spec gate (cites read at SL_BASE_REV $SL_BASE_REV)"
  scripts/spec-saveload-gate.sh "$SPEC" > "$out/spec-gate.txt" 2>&1 && good "spec gate: $(tail -1 "$out/spec-gate.txt")" || { bad "spec gate"; tail -5 "$out/spec-gate.txt"; }
  scripts/spec-saveload-gate.sh --self-test > "$out/spec-self.txt" 2>&1 && good "spec gate self-test" || { bad "spec gate self-test"; tail -5 "$out/spec-self.txt"; }
  echo "== part 3: red proofs of the checker"
  local w; w=$(mktemp -d "$out/red.XXXX")
  local d c fl ch
  d=$(awk -v FU="$FOLLOWUPS_FILE" 'BEGIN{while((getline l<FU)>0){if(l~/^## saveload-/){n=substr(l,4)}else if(l~/^- Status: (deferred-minor|deferred|open)( |$)/&&n!=""){o[n]=1}}} /^DISP /&&($2 in o){print $2; exit}' "$PLAN"); c=$(awk -v FU="$FOLLOWUPS_FILE" 'BEGIN{while((getline l<FU)>0){if(l~/^## saveload-/){n=substr(l,4)}else if(l~/^- Status: owed-to-build/&&n!=""){o[n]=1}}} /^CLOSE /&&($2 in o){print $2; exit}' "$PLAN")
  ch=$(grep -m1 '^CHANGE ' "$PLAN")
  sed '5d' "$COV" > "$w/cov-missing"
  awk -F'\t' -v OFS='\t' 'NR==5{$2="NO SUCH QUOTE"}1' "$COV" > "$w/cov-quote"
  awk -F'\t' -v OFS='\t' 'NR==5{$3="no_such_row"}1' "$COV" > "$w/cov-row"
  sed '0,/^| `sl1_file_size_fixed` |/s//| `sl1_file_size_fixed_x` |/' "$PLAN" > "$w/plan-row"
  grep -v "^DISP $d " "$PLAN" > "$w/plan-disp"
  grep -v "^CLOSE $c " "$PLAN" > "$w/plan-close"
  grep -vF "$ch" "$PLAN" > "$w/plan-chg"
  sed "s/^\(CHANGE gui behaviour \)start_screen_lists_every_profile /\1no_such_fn /" "$PLAN" > "$w/plan-fn"
  grep -v '^FILTER P2 ' "$PLAN" > "$w/plan-filter"
  sed 's/^\(QUOTE [^ ]* \).*/\1This sentence is not in the spec./;t;' "$PLAN" > "$w/plan-quote"
  sed 's/^\(SLOTS [^ :]*\):[0-9]*/\1:99/' "$PLAN" > "$w/plan-slots"
  grep -v '^ERRATA SL-E3 ' "$PLAN" > "$w/plan-errata"
  sed 's/^KDF_FROZEN .*/KDF_FROZEN m_kib=262144 passes=2 lanes=1 machine=x/' "$PLAN" > "$w/plan-kdf"
  prove() { # label expected-text env...
    local label=$1 want=$2; shift 2
    local o; o=$(env "$@" python3 -I scripts/plan-saveload-check.py 2>&1); local rc=$?
    if [ $rc -eq 1 ] && grep -q "$want" <<<"$o"; then good "red proof: $label fails ($want)"; else bad "red proof: $label did not fail as expected (rc=$rc)"; fi
  }
  prove "deleted coverage line" "spec units without a coverage line" COV="$w/cov-missing"
  prove "bad coverage quote" "coverage quote not in" COV="$w/cov-quote"
  prove "bad coverage row" "is not in the index" COV="$w/cov-row"
  prove "wrong row name" "index sl rows differ from TRACE" PLAN="$w/plan-row"
  prove "removed disposition" "no disposition" PLAN="$w/plan-disp"
  prove "removed closing line" "has no CLOSE line" PLAN="$w/plan-close"
  prove "removed CHANGE line" "CHANGE lines differ" PLAN="$w/plan-chg"
  prove "CHANGE name not a fn" "CHANGE test is no fn" PLAN="$w/plan-fn"
  prove "removed FILTER line" "FILTER union differs" PLAN="$w/plan-filter"
  prove "QUOTE not in the spec" "not in the spec" PLAN="$w/plan-quote"
  prove "wrong SLOTS" "SLOTS" PLAN="$w/plan-slots"
  prove "removed ERRATA line" "ERRATA lines differ" PLAN="$w/plan-errata"
  prove "KDF below the floor" "KDF_FROZEN line is neither" PLAN="$w/plan-kdf"
}

part_build() {
  echo "== part 4: build state (RED on a tree without the new tests)"
  local k g c b names want got
  while read -r k g c b names; do
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" $names)
    if [ "$got" = "$want" ]; then good "FILTER $g lists $got/$want"; else bad "FILTER $g lists $got of $want"; fi
  done < <(filters)
  for k in gui:behaviour gui:keyboard gui:round_screens gui:create_round_behaviour; do
    c=${k%%:*}; b=${k##*:}
    names=$(changes | awk -v c="$c" -v b="$b" '$2==c && $3==b {print $4}' | tr '\n' ' ')
    [ -n "$names" ] || continue
    want=$(wc -w <<<"$names")
    got=$(listed "$c" "$b" $names)
    if [ "$got" = "$want" ]; then good "CHANGE tests of $b: $got/$want listed"; else bad "CHANGE tests of $b: $got of $want listed"; fi
  done
}

run_names() { # label mode crate binary names...
  local label=$1 mode=$2 c=$3 b=$4; shift 4
  local want=$#; local runs="$want tests"; [ "$want" = 1 ] && runs="1 test"
  local log="$out/run-$label-$mode.txt"
  cargo nextest run --locked -p "$(crate_of "$c")" --test "$b" -E "$(expr_of "$@")" --no-fail-fast -j 8 > "$log" 2>&1
  if [ "$mode" = red ]; then
    grep -q "$runs run: 0 passed, $want failed" "$log" && good "RED $label: $want rows run, all fail" || bad "RED $label: expected '$runs run: 0 passed, $want failed' ($log)"
  else
    grep -q "$runs run: $want passed" "$log" && good "GREEN $label: $want pass" || bad "GREEN $label: expected '$runs run: $want passed' ($log)"
  fi
}

run_group() { # group red|green
  local k g c b names n=0
  while read -r k g c b names; do
    [ "$g" = "$1" ] || continue
    n=$((n + 1)); run_names "$1-$b" "$2" "$c" "$b" $names
  done < <(filters)
  [ "$n" -gt 0 ] || { bad "no FILTER line for group $1"; return; }
  if [ "$2" = green ]; then
    local x
    for x in gui:behaviour gui:keyboard gui:round_screens gui:create_round_behaviour; do
      c=${x%%:*}; b=${x##*:}
      names=$(changes | while read -r _ cc bb nn gg; do group_le "$gg" "$1" && [ "$cc" = "$c" ] && [ "$bb" = "$b" ] && echo "$nn"; done | tr '\n' ' ')
      [ -n "$names" ] && run_names "$1-change-$b" green "$c" "$b" $names
    done
    check --after "$1" > "$out/check-after-$1.txt" 2>&1 && good "checker --after $1" || { bad "checker --after $1"; grep FAIL "$out/check-after-$1.txt" | head -5; }
    if [ "$1" = P1d ]; then
      scripts/spec-gates.sh > "$out/spec-gates.txt" 2>&1 && good "spec gates still pass" || bad "spec gates fail (P1d's SPEC_ui edits must re-point its cites; $out/spec-gates.txt)"
    fi
  fi
}

part_run() {
  echo "== part 5: run"
  local g; for g in $(groups); do run_group "$g" green; done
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

out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/plan-saveload-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
case $mode in
  static) part_static ;;
  build) part_build ;;
  red) run_group "${2:?group}" red ;;
  green-group) run_group "${2:?group}" green ;;
  green) part_static --after P7 --want-frozen; part_build; part_run ;;
  *) echo "usage: $0 static|build|red <group>|green-group <group>|green"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
