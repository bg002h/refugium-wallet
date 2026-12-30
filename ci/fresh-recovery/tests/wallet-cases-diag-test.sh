#!/usr/bin/env bash
# Tests for the GUI-case part of ci/fresh-recovery/wallet_surface/run.sh: the runtime folder the A/B driver gets,
# and what a red run prints. The text is cut out of run.sh and run with a stub cargo and a stub journey; the check
# of the runtime folder is the real one (ab_runtime in scripts/offline-sitting-journey.py). Nothing is built.
# Exits nonzero, naming the case, on any failure.
# usage: bash ci/fresh-recovery/tests/wallet-cases-diag-test.sh [path/to/run.sh]
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
runsh=${1:-$here/../wallet_surface/run.sh}
real_journey=$(cd "$here/../../../scripts" && pwd)/offline-sitting-journey.py
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$work/wallet/scripts" "$work/bin" "$work/here" "$work/drill"
# The parts: the personal-kits function, and everything from run_case to the end of the public restore.
sed -n '/^run_personal_kits() {$/,/^}$/p' "$runsh" > "$work/heir.sh"
sed -n '/^run_case() {$/,/^if ! python3 "\$here\/compare_receipts\.py"/p' "$runsh" | sed '$d' > "$work/cases.sh"
for part in heir cases; do
    [[ -s $work/$part.sh ]] || { echo "wallet-cases-diag-test: no $part part in $runsh" >&2; exit 1; }
done
passed=0; fails=0
canary='CANARY-SEED abandon abandon about'
# What a red Rust case prints: the location, then the message with the canary.
rust_panic="thread 'x' panicked at crates/mr-gui/tests/a.rs:12:5:
assertion failed: $canary"
# What a red driver prints: frames, the exception with the canary, and a screen dump.
cat > "$work/red.py" <<EOF
print('''Traceback (most recent call last):
  File "/w/scripts/offline-sitting-journey.py", line 77, in go
  File "/usr/lib/python3/subprocess.py", line 88, in run
RuntimeError: $canary
--- screen ---
$canary
$rust_panic''')
raise SystemExit(1)
EOF
# The sitting before the A/B case leaves its exit code in the runtime folder, as terminal.py's finish() does.
cat > "$work/bin/cargo" <<'EOF'
#!/bin/sh
case "$*" in *"$RED_CASE"*) printf '%s\n' "$RUST_PANIC"; exit 1;; esac
case "$*" in *fresh_approved_sitting_reaches_real_helper*) printf 8 > "$XDG_RUNTIME_DIR/terminal-status";; esac
EOF
chmod 700 "$work/bin/cargo"
# The A/B driver: the real runtime check, then the marker files the real run leaves there.
cat > "$work/ab.py" <<EOF
import importlib.util
spec = importlib.util.spec_from_file_location("journey", "$real_journey")
journey = importlib.util.module_from_spec(spec)
spec.loader.exec_module(journey)
runtime = journey.ab_runtime()
(runtime / "terminal-pty").touch()
import os
for path in ("alice", "bob"):
    os.makedirs(os.path.join(os.environ["RW_DRILL_DIR"], "a", path))
    open(os.path.join(os.environ["RW_DRILL_DIR"], "a", path, "public-kit.txt"), "w").close()
open(os.path.join(os.environ["RW_DRILL_DIR"], "a", "issued.json"), "w").close()
EOF
printf '' > "$work/drill/run_mr.py"
# runpart PART JOURNEY RED_CASE RESTORE_RC: sets OUT (stdout+stderr), RC and LEFT (what stays in the folders).
runpart() {
    local part=$1 journey=$2 red=$3 restore=$4
    rm -rf -- "$work/scratch"
    mkdir -m700 "$work/scratch" "$work/scratch"/{runtime,kits,tmp,config,state}
    cp "$journey" "$work/wallet/scripts/offline-sitting-journey.py"
    printf '#!/bin/sh\nprintf "%%s\\n" "$RUST_PANIC"\nexit %s\n' "$restore" > "$work/here/public-restore.sh"
    chmod 700 "$work/here/public-restore.sh"
    OUT=$(env PATH="$work/bin:$PATH" XDG_RUNTIME_DIR="$work/scratch/runtime" RW_DRILL_DIR="$work/scratch/kits" \
        RED_CASE="$red" RUST_PANIC="$rust_panic" PYTHONDONTWRITEBYTECODE=1 \
        bash -c 'set -euo pipefail; umask 077; install_gui() { :; }; wallet=$1; bin=$2; scratch=$3; here=$4; drill=$5
            source "$6"; if [[ $7 == heir ]]; then run_personal_kits; fi' _ \
        "$work/wallet" "$work/bin" "$work/scratch" "$work/here" "$work/drill" "$work/$part.sh" "$part" 2>&1); RC=$?
    LEFT=$(find "$work/scratch" -name terminal-pty -o -name terminal-status)
}
has() { grep -qxF -- "$1" <<<"$OUT"; }
check() {
    local name=$1; shift
    if "$@"; then passed=$((passed+1)); echo "PASS $name"; else fails=$((fails+1)); echo "FAIL $name" >&2; printf 'rc=%s\n%s\n' "$RC" "$OUT" | sed 's/^/    /' >&2; fi
}
no_canary() { [[ $OUT != *CANARY* && $OUT != *abandon* ]]; }

# The A/B driver takes only an empty private runtime folder; the case before it leaves a file in the shared one.
runpart cases "$work/ab.py" no-red-case 0
t1() { [[ $RC == 0 ]] && has 'PASS wallet GUI: interrupted helper left no hand-back; fresh A and B issued by the PTY approval driver and real mr-sitting (approval route)'; }
check ab_gets_an_empty_private_runtime t1
t2() { [[ $RC == 0 && -z $LEFT ]]; }
check nothing_of_the_runtime_stays_for_the_public_restore t2

# A red run exits nonzero and prints locations, never a message or a screen.
runpart cases "$work/ab.py" public_canary_detects_case_and_layout_changes 0
t3() { [[ $RC == 1 ]] && has 'assertion at crates/mr-gui/tests/a.rs:12:5' && [[ $OUT == *'FAIL wallet GUI case w2_cross_repo_sitting::ceremony::public_canary_detects_case_and_layout_changes'* ]] && no_canary; }
check red_gui_case_prints_the_location_only t3
runpart cases "$work/red.py" no-red-case 0
t4() { [[ $RC == 1 ]] && has 'stage offline-sitting-journey.py line 77' && has 'assertion at crates/mr-gui/tests/a.rs:12:5' && [[ $OUT == *'FAIL wallet GUI case fresh_root_wallets_same_window'* && $OUT != *subprocess.py* ]] && no_canary; }
check red_ab_prints_the_stage_only t4
runpart heir "$work/red.py" no-red-case 0
t5() { [[ $RC == 1 ]] && has 'stage offline-sitting-journey.py line 77' && has 'assertion at crates/mr-gui/tests/a.rs:12:5' && has 'FAIL approved owner/heir personal-kit spending drill' && no_canary; }
check red_personal_kits_prints_the_stage_only t5
runpart cases "$work/ab.py" no-red-case 1
t6() { [[ $RC == 1 ]] && has 'assertion at crates/mr-gui/tests/a.rs:12:5' && has 'FAIL isolated wallet GUI public-plate restore' && no_canary; }
check red_public_restore_prints_the_location_only t6

cat > "$work/heir.py" <<'EOF'
import os
print("PASS Brian refused Liz's kit before signing")
print("PASS Liz refused Brian's kit before signing")
print("PASS Brian spent the issued outpoint in block 103")
print("PASS " + ("Brian" if os.environ["RED_CASE"] == "Brian" else "Liz") + " refused as non-final for candidate block 1260000")
print("PASS Liz spent the issued outpoint in block 1260001" if os.environ["RED_CASE"] != "duplicate" else "PASS Brian spent the issued outpoint in block 104")
print("PASS blind CLI: empty first window; Liz discovered change index 1234 and spent the issued outpoint")
EOF
runpart heir "$work/heir.py" Liz 0
t7() { [[ $RC == 0 ]] && has 'PASS Liz refused as non-final for candidate block 1260000'; }
check correct_personal_kits t7
runpart heir "$work/heir.py" Brian 0
t8() { [[ $RC != 0 ]] && ! has 'PASS Brian refused as non-final for candidate block 1260000'; }
check wrong_nonfinal_signer t8
runpart heir "$work/heir.py" duplicate 0
t9() { [[ $RC != 0 ]]; }
check duplicate_spend_cannot_replace_other_signer t9

echo "wallet-cases-diag-test: $passed passed, $fails failed"
(( fails == 0 ))
