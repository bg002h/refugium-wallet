#!/usr/bin/env bash
# Tests for the --visible-wallet-only branch of ci/fresh-recovery/wallet_surface/run.sh. The branch text is
# cut out of run.sh and run with a stub install_gui and a stub offline-sitting-journey.py; nothing is built.
# Exits nonzero, naming the case, on any failure.
# usage: bash ci/fresh-recovery/tests/visible-wallet-diag-test.sh [path/to/run.sh]
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
runsh=${1:-$here/../wallet_surface/run.sh}
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$work/wallet/scripts" "$work/bin" "$work/scratch"
# The branch: the shared function visible_wallet_journey (run.sh; also used by --visible-wallet-mature-only),
# then the lines after the "--visible-wallet-only)" label up to its closing ";;".
{
    sed -n '/^visible_wallet_journey() {$/,/^}$/p' "$runsh"
    sed -n '/^    --visible-wallet-only)$/,/^        exit "\$rc" ;;$/p' "$runsh" | sed '1d; s/ ;;$//'
} > "$work/branch.sh"
[[ -s $work/branch.sh ]] || { echo "visible-wallet-diag-test: no --visible-wallet-only branch in $runsh" >&2; exit 1; }
printf '#!/bin/sh\nexit 0\n' > "$work/ok-tool"; chmod 700 "$work/ok-tool"
printf 'x\n' > "$work/plain-file"; chmod 600 "$work/plain-file"
passed=0; fails=0
# runbranch STUB_BODY [VAR=value ...]: stub journey = python body; sets OUT (stdout+stderr) and RC.
runbranch() {
    local body=$1; shift
    printf '%s\n' "$body" > "$work/wallet/scripts/offline-sitting-journey.py"
    rm -f "$work/ran" "$work/scratch/built"
    OUT=$(env MS="$work/ok-tool" MR="$work/ok-tool" MNEMONIC="$work/ok-tool" "$@" \
        bash -c 'set -euo pipefail; install_gui() { touch "$scratch/built"; }; wallet=$1; bin=$2; scratch=$3; source "$4"' _ \
        "$work/wallet" "$work/bin" "$work/scratch" "$work/branch.sh" >"$work/stdout" 2>"$work/stderr"); RC=$?
    OUT=$(cat "$work/stdout" "$work/stderr")
    if [[ $RC == 2 && -e $work/scratch/built ]]; then
        echo 'FAIL signing-tool check ran after the build' >&2
        fails=$((fails+1))
    fi
    rm -f "$work/scratch/built"
}
has() { grep -qxF -- "$1" <<<"$OUT"; }   # has LINE: OUT holds exactly that line
# check NAME CONDITION...: passes when the condition command succeeds
check() {
    local name=$1; shift
    if "$@"; then passed=$((passed+1)); echo "PASS $name"; else fails=$((fails+1)); echo "FAIL $name" >&2; printf 'rc=%s\n%s\n' "$RC" "$OUT" | sed 's/^/    /' >&2; fi
}
fail_line='FAIL visible wallet journey (preparation or indicated stage)'
canary_stub=$'def f():\n    raise RuntimeError("CANARY-SEED abandon abandon about")\nf()'
marker_stub='open("'"$work"'/ran", "w").close()'

# RW-24: a journey error prints the stage (script name and line) and never the exception text.
runbranch "$canary_stub"
t1() { [[ $RC == 1 ]] && has 'stage offline-sitting-journey.py line 3' && has 'stage offline-sitting-journey.py line 2' && has "$fail_line" && [[ $OUT != *CANARY* && $OUT != *abandon* ]]; }
check visible_wallet_diag_prints_stage t1
diagnostic_streams() {
    ! grep -Eq '^(FAIL |stage )' "$work/stdout" &&
        grep -qxF "$fail_line" "$work/stderr" &&
        grep -qxF 'stage offline-sitting-journey.py line 3' "$work/stderr"
}
check visible_wallet_diag_streams diagnostic_streams
t1b() { local s f; s=$(grep -nxF 'stage offline-sitting-journey.py line 3' <<<"$OUT" | cut -d: -f1); f=$(grep -nxF "$fail_line" <<<"$OUT" | cut -d: -f1); [[ -n $s && -n $f && $s -lt $f ]]; }
check visible_wallet_diag_stage_before_fail t1b

# RW-24: only allowlisted script names print, and at most the last six frames.
fake=$'import sys\nfor n in range(1, 9):\n    print(\'  File "/w/scripts/kit_spend.py", line %d, in g\' % (n * 10))\nprint(\'  File "/w/scripts/other.py", line 77, in h\')\nsys.exit(1)'
runbranch "$fake"
t2() { [[ $RC == 1 ]] && ! has 'stage other.py line 77' && has 'stage kit_spend.py line 80' && has 'stage kit_spend.py line 30' && ! has 'stage kit_spend.py line 20' && has "$fail_line"; }
check visible_wallet_diag_stage_allowlist_and_tail t2

# RW-25: a missing, empty, non-file or non-executable signing tool refuses before the journey starts.
for tool in MS MR MNEMONIC; do
    runbranch "$marker_stub" "$tool="
    t3() { [[ $RC == 2 ]] && has 'FAIL visible-wallet creation missing-signing-tool' && has "Set $tool to the prepared executable before the GUI journey." && [[ ! -e $work/ran ]]; }
    check "visible_wallet_tools_check_unset_$tool" t3
done
runbranch "$marker_stub" "MS=$work/nonexistent"
t4() { [[ $RC == 2 ]] && has 'Set MS to the prepared executable before the GUI journey.' && [[ ! -e $work/ran ]]; }
check visible_wallet_tools_check_missing_file t4
runbranch "$marker_stub" "MR=$work/plain-file"
t5() { [[ $RC == 2 ]] && has 'Set MR to the prepared executable before the GUI journey.' && [[ ! -e $work/ran ]]; }
check visible_wallet_tools_check_not_executable t5
runbranch "$marker_stub" "MNEMONIC=$work"
t6() { [[ $RC == 2 ]] && has 'Set MNEMONIC to the prepared executable before the GUI journey.' && [[ ! -e $work/ran ]]; }
check visible_wallet_tools_check_directory t6

# Control: all three tools present and a passing journey prints its stage line and exits 0.
runbranch 'print("PASS visible-wallet creation made-up-stage")'
t7() { [[ $RC == 0 ]] && has 'PASS visible-wallet creation made-up-stage' && [[ $OUT != *FAIL* ]]; }
check visible_wallet_diag_pass_through t7

# RW-24 (frameless failure): a journey that exits non-zero without any traceback frame keeps its exit code and prints the FAIL line, no stage line.
runbranch 'import sys; sys.exit(3)'
t8() { [[ $RC == 3 ]] && has "$fail_line" && ! grep -q '^stage ' <<<"$OUT"; }
check visible_wallet_diag_fail_without_frame t8

# Run the actual mature branch, including the exit decision on the raw log.
{
    sed -n '/^visible_wallet_journey() {$/,/^}$/p' "$runsh"
    sed -n '/^    --visible-wallet-mature-only)$/,/^        exit "\$rc" ;;$/p' "$runsh" | sed '1d; s/ ;;$//'
} > "$work/branch.sh"
printf 'pass\n' > "$work/wallet/scripts/test_mature_climb.py"
mature='import sys
assert sys.argv[-1] == "--visible-wallet-mature"
for role, items in [("spending", 2), ("heir", 4)]:
    print(f"EVIDENCE visible-wallet-mature {role} txid={chr(97)*64} locktime=1260000 witness-items={items} testmempoolaccept-allowed=true broadcast=none")'
runbranch "$mature" "here=$here/../wallet_surface"
t9() { [[ $RC == 0 ]] && [[ $OUT == *"EVIDENCE visible-wallet-mature spending txid="* && $OUT == *"EVIDENCE visible-wallet-mature heir txid="* ]] && [[ -s $work/scratch/visible-mature.log ]]; }
check mature_prints_both_roles t9
runbranch 'print("PASS visible-wallet creation made-up-stage")' "here=$here/../wallet_surface"
t10() { [[ $RC == 1 ]] && has "FAIL visible wallet mature evidence"; }
check mature_needs_evidence t10

echo "visible-wallet-diag-test: $passed passed, $fails failed"
(( fails == 0 ))
