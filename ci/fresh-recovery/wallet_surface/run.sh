#!/usr/bin/env bash
set -euo pipefail
umask 077
ulimit -c 0
here=$(cd -- "$(dirname -- "$0")" && pwd)
drill=$(dirname -- "$here")
work=$(dirname -- "$drill")
if [[ -n ${FIVE_TOOL_ENV:-} ]]; then source "$FIVE_TOOL_ENV"; fi
if [[ -n ${FRESH_WALLET_SRC:-} ]]; then
    wallet=$(realpath -e "$FRESH_WALLET_SRC")
else
    wallet=$("$here/prepare.sh")
fi
printf 'Wallet test checkout %s\n' "$(git -C "$wallet" rev-parse HEAD)"

helper=$(realpath -e -- "${MR_SITTING:?set MR_SITTING to the current mr-sitting executable}")
[[ -x $helper && -x $wallet/scripts/recovery-drill.sh ]]
"$wallet/scripts/recovery-drill.sh" --preflight
for tool in python3 bwrap cargo; do command -v "$tool" >/dev/null; done
# Fetch locked build inputs before any run-specific entropy exists. Offline
# installations can prefill Cargo normally and set CARGO_NET_OFFLINE=true.
if [[ ${CARGO_NET_OFFLINE:-false} != true ]]; then
    (cd "$wallet" && cargo fetch --locked --target "$(rustc -vV | sed -n 's/^host: //p')")
fi
: "${CORE_BIN:?set CORE_BIN to Bitcoin Core 31.1 bin directory}"
export CORE_BIN
# All runtime files, including captures on failure and physical plate copies,
# remain in a new owner-only RAM directory for the duration of this run.
scratch=$(mktemp -d /dev/shm/rw-fresh.XXXXXXXX)
trap 'rm -rf -- "$scratch"' EXIT
mkdir -m700 "$scratch"/{runtime,kits,tmp,config,state}
# /dev/shm is normally noexec. Put executable names on an executable disk;
# neither the directory nor the executable files contain any run inputs.
bin=$(mktemp -d "${FRESH_WALLET_BUILD_ROOT:-${FRESH_BUILD_ROOT:-$work/.build}}/rw-terminal.XXXXXXXX")
trap 'rm -rf -- "$scratch" "$bin"' EXIT
ln -s "$here/terminal.py" "$bin/x-terminal-emulator"
export PATH="$bin:$PATH" MR_SITTING_BIN="$bin/mr-sitting" RW_DRILL_DIR="$scratch/kits"
export TMPDIR="$scratch/tmp" XDG_RUNTIME_DIR="$scratch/runtime" XDG_CONFIG_HOME="$scratch/config" XDG_STATE_HOME="$scratch/state"
export RUSTC_WRAPPER= CARGO_TARGET_DIR="${FRESH_WALLET_TARGET:-${FRESH_BUILD_ROOT:-$work/.build}/audit-rw-1205}"
# mr-sitting starts mr-finalize-sitting from its own directory (mr offline.rs), and a
# symlinked helper resolves to the original's directory, so copy both executables.
source "$drill/bin-cache.sh"
bin_cache_root=${FRESH_BUILD_ROOT:-$work/.build}/bin-cache
# build_wallet_bin <package> <binary> [dest-dir]: unchanged wallet code is never rebuilt (see
# bin-cache.sh). A cache hit copies the executable into dest-dir (default $bin); a miss builds,
# stores it and leaves dest-dir/<binary> to the caller as before.
wallet_features=()
# Only the mature drill needs the isolated test network: include it in both the cache key and the build.
if [[ ${1:-all} == --visible-wallet-mature-only ]]; then
    wallet_features=(--features test-regtest)
fi
build_wallet_bin() {
    local pkg=$1 name=$2 dest=${3:-$bin} key=
    if key=$(bin_cache_key "$wallet" build --locked --offline -p "$pkg" --bin "$name" "${wallet_features[@]}") &&
            bin_cache_restore "$bin_cache_root" "$key" "$dest" "$name"; then
        chmod 700 "$dest/$name"
        echo "reused $name ${key:0:8}" >&2
        return 0
    fi
    echo "built $name $([[ -n $key ]] && echo "${key:0:8}" || echo uncacheable)" >&2
    # RACE: $CARGO_TARGET_DIR is shared by every run, so another run building a different tree can
    # overwrite $CARGO_TARGET_DIR/debug/<name> between our build and our read of it. Hold a lock on
    # the shared dir across the build AND the copy into this run's private $bin (as prepare.sh does
    # with .five-tool-<target>.lock), and store into the cache only from that private copy.
    (flock -x 9 && cd "$wallet" && cargo build --locked --offline -p "$pkg" --bin "$name" "${wallet_features[@]}" &&
        cp --reflink=auto -- "$CARGO_TARGET_DIR/debug/$name" "$dest/$name") \
        9>"$(dirname -- "$CARGO_TARGET_DIR")/.wallet-target-$(basename -- "$CARGO_TARGET_DIR").lock" || return 1
    if [[ -n $key ]]; then bin_cache_store "$bin_cache_root" "$key" "$dest" "$name" || echo "Binary cache write failed. Using the built files." >&2; fi
}
# mr-gui looks for mr-sitting and x-terminal-emulator first in its own executable's directory
# (sitting_spawn.rs, "paired install"). Keep it in a directory of its own and link it into $bin,
# as the unlinked target-dir binary was before rw#273: a copy beside $bin's x-terminal-emulator
# (the line-terminal transport) makes the GUI launch that instead of the journey's terminal.
install_gui() {
    mkdir -m700 -p "$bin/gui"
    build_wallet_bin mr-gui mr-gui "$bin/gui"
    ln -sf "$bin/gui/mr-gui" "$bin/mr-gui"
}
if ! build_wallet_bin refugium-view mr-finalize-sitting >"$scratch/finalizer.log" 2>&1; then
    echo 'FAIL building the wallet offline finalizer' >&2
    exit 1
fi
grep -E '^(reused|built) ' "$scratch/finalizer.log" || true
install -m700 "$helper" "$bin/mr-sitting"
chmod 700 "$bin/mr-finalize-sitting"
# Q0 (architect-rw2-drivers-1209): prove this mr-sitting speaks approval route -3 before any
# driver walks it. RF-M12 ("hand-back exists") is used here on route -3 and is checked after the
# approval loads and before any terminal check, so it needs no PTY and writes nothing.
route2_probe() {
    local t h out
    : "${MR_SRC:?set MR_SRC to the mnemonic-refugium tree the helper was built from}"
    t=$(mktemp -d "$scratch/tmp/probe.XXXXXXXX")
    mkdir -m700 "$t/rt" "$t/state"
    jq -cn --rawfile plan "$MR_SRC/crates/mr-sitting/tests/fixtures/plan-c.txt" \
        '{format:"refugium-offline-sitting-3",network:"signet",plan:$plan}' >"$t/a.json"
    h=$(sha256sum "$t/a.json" | cut -c1-64)
    mv "$t/a.json" "$t/refugium-approval-$h.json"
    echo x >"$t/there"
    # A bare approval has no wallet configuration, so the wallet's real finalizer refuses it
    # before RF-M12; a stub that answers "ready" stands in beside a private copy of mr-sitting.
    mkdir -m700 "$t/bin"
    install -m700 "$bin/mr-sitting" "$t/bin/mr-sitting"
    printf '#!/bin/sh\ncat >/dev/null\nprintf %s\n' "'\"ready\"'" >"$t/bin/mr-finalize-sitting"
    chmod 700 "$t/bin/mr-finalize-sitting"
    out=0
    env XDG_RUNTIME_DIR="$t/rt" XDG_STATE_HOME="$t/state" "$t/bin/mr-sitting" sit \
        --plan "$t/refugium-approval-$h.json" --hand-back "$t/there" </dev/null >"$t/out" 2>&1 || out=$?
    if [[ $out != 8 ]] ||
            [[ $(grep -c "is the hand-back of an earlier sitting of this approval that reached delivery, and mr-sitting never overwrites one" "$t/out") != 1 ]] ||
            [[ -n $(ls -A "$t/state") ]]; then
        echo 'FAIL mr-sitting does not speak approval route -3' >&2
        exit 1
    fi
    echo "PASS mr-sitting speaks approval route -3 (RF-M12 on the hand-back probe)"
    rm -rf -- "$t"
}
route2_probe
run_personal_kits() {
    local outcome="^PASS ((Brian|Liz) spent the issued outpoint in block [0-9]+|Liz refused as non-final for candidate block [0-9]+|Brian refused Liz's kit before signing|Liz refused Brian's kit before signing)$"
    install_gui
    # The journey needs an executable terminal shim. Its private kits,
    # scanner input and signing processes stay in fresh RAM directories.
    if ! REFUGIUM_JOURNEY_EXEC_TMP="$bin" python3 -u "$wallet/scripts/offline-sitting-journey.py" \
            "$bin" brian-liz --gui --spend-kits >"$scratch/heir.log" 2>&1; then
        grep -E "$outcome" "$scratch/heir.log" || true
        # Keep exception values and screen dumps in the private log.
        sed -nE 's@^  File "[^"]*/(offline-sitting-journey|offline_sitting_gui|visible_wallet_journey|terminal|kit_spend)\.py", line ([0-9]{1,5}), in .*$@stage \1.py line \2@p' "$scratch/heir.log" | tail -3 >&2 || true
        # One exception line is public descriptor text: a refused scan command, printed whole.
        grep -m1 '^RuntimeError: unexpected export scan command: ' "$scratch/heir.log" >&2 || true
        sed -nE "s/.*panicked at ([a-zA-Z0-9_./-]+:[0-9]+:[0-9]+).*/assertion at \1/p" "$scratch/heir.log" | tail -4 >&2 || true
        echo 'FAIL approved owner/heir personal-kit spending drill' >&2
        exit 1
    fi
    local passed
    passed=$(grep -cE "$outcome" "$scratch/heir.log") || {
        [[ $? == 1 ]] || { echo 'Could not read the heir results' >&2; return 1; }
    }
    if [[ $passed != 5 ]]; then
        echo "Expected 5 matching heir outcomes, found $passed" >&2
        return 1
    fi
    # A duplicate block report cannot substitute for the other signer's outcome.
    local distinct
    distinct=$(grep -E "$outcome" "$scratch/heir.log" | sed -E 's/ [0-9]+$//' | sort -u | wc -l) || return 1
    if (( distinct != 5 )); then
        echo "Expected five distinct heir outcomes" >&2
        return 1
    fi
    grep -E "$outcome" "$scratch/heir.log"
    grep -Ex 'PASS blind CLI: empty first window; Liz discovered change index 1[0-9]{3} and spent the issued outpoint' "$scratch/heir.log"
}
# visible_wallet_journey <journey flag> <log name>: the GUI journey (signet --visible-wallet, or
# regtest --visible-wallet-mature) into $scratch/<log name>; returns its exit code.
visible_wallet_journey() {
    local flag=$1 log=$scratch/$2 rc=0
    # kit_spend needs all three executables in its isolated signing process.
    # A missing dependency is a preparation failure, never a failed signature.
    for tool in MS MR MNEMONIC; do
        if [[ -z ${!tool:-} || ! -f ${!tool:-} || ! -x ${!tool:-} ]]; then
            echo "FAIL visible-wallet creation missing-signing-tool" >&2
            echo "Set $tool to the prepared executable before the GUI journey." >&2
            exit 2
        fi
    done
    install_gui
    REFUGIUM_JOURNEY_EXEC_TMP="$bin" python3 -u "$wallet/scripts/offline-sitting-journey.py" \
        "$bin" brian-liz --gui "$flag" >"$log" 2>&1 || rc=$?
    # Only fixed stage identifiers reach CI. Raw accessibility and QR output stays in RAM.
    grep -Ex '(PASS|FAIL) visible-wallet (creation|watch-only|spending|heir|skip-check) [a-z-]+' "$log" || true
    grep -Ex 'EVIDENCE visible-wallet-mature (spending|heir) txid=[0-9a-f]{64} locktime=[0-9]+ witness-items=[0-9]+ testmempoolaccept-allowed=true broadcast=none' "$log" || true
    if ((rc)); then
        # Show only allowlisted script names and numeric traceback locations.
        # A raw exception or screen dump may include the practice seed.
        sed -nE 's@^  File "[^"]*/(offline-sitting-journey|offline_sitting_gui|visible_wallet_journey|terminal|kit_spend)\.py", line ([0-9]{1,5}), in .*$@stage \1.py line \2@p' "$log" | tail -6 >&2
        echo 'FAIL visible wallet journey (preparation or indicated stage)' >&2
    fi
    return "$rc"
}
case ${1:-all} in
    --visible-wallet-only)
        rc=0
        visible_wallet_journey --visible-wallet visible.log || rc=$?
        exit "$rc" ;;
    --visible-wallet-mature-only)
        rc=0
        # The climb to the preset's lock holds Core's clock (scripts/test_mature_climb.py).
        python3 -B "$wallet/scripts/test_mature_climb.py" || exit 1
        visible_wallet_journey --visible-wallet-mature visible-mature.log || rc=$?
        # The journey's own PASS lines are not enough: both holders' EVIDENCE lines must be there.
        if ((rc == 0)); then
            bash "$here/mature-evidence-check.sh" "$scratch/visible-mature.log" || exit 1
        fi
        exit "$rc" ;;
    --personal-kits-only) run_personal_kits; exit 0 ;;
    --wallet-cases-only|all) ;;
    *) echo 'Unknown wallet drill selection' >&2; exit 2 ;;
esac
run_case() {
    local case_name=$1 ignored=$2
    if ! (cd "$wallet" && cargo nextest run --locked --offline -p mr-gui --test gui_tests \
            --run-ignored "$ignored" --no-tests=fail -E "test(=$case_name)") >"$scratch/gui.log" 2>&1; then
        echo "FAIL wallet GUI case $1 (build or assertion)" >&2
        # Print locations only. Assertion messages can contain backup material.
        sed -nE "s/.*panicked at ([a-zA-Z0-9_./-]+:[0-9]+:[0-9]+).*/assertion at \1/p; s/^[[:space:]]*--> ([a-zA-Z0-9_./-]+:[0-9]+:[0-9]+).*/source \1/p" "$scratch/gui.log" | tail -4 >&2
        return 1
    fi
}
# The generated UI module (mr-gui-ui) needs most of a small runner's memory: build it first, alone
# (one job, so nothing compiles beside it). mr-gui is named too, so the features match the cases' build.
(cd "$wallet" && cargo build --locked --offline --jobs 1 -p mr-gui -p mr-gui-ui --lib)
run_case w2_cross_repo_sitting::ceremony::public_canary_detects_case_and_layout_changes all
echo "mr-gui-ui compiles in the first wallet case: $(grep -c 'Compiling mr-gui-ui ' "$scratch/gui.log" || true)"
run_case w2_sitting_wiring::fresh::fresh_approved_sitting_reaches_real_helper only
echo 'PASS wallet GUI: the approval reached real mr-sitting and its finalizer through the production launcher; the helper refused the line terminal before any draw'
# The -2 route refuses a line terminal: the PTY approval driver types the helper's screens while
# the Rust case (one AppWindow) imports each result and writes the wallet-side files (PD-3).
# The driver takes only an empty private runtime folder, and the case above left its files in the shared one.
mkdir -m700 "$scratch/ab-runtime"
if ! XDG_RUNTIME_DIR="$scratch/ab-runtime" python3 -u "$wallet/scripts/offline-sitting-journey.py" "$bin" ab --drill-dir "$RW_DRILL_DIR" >"$scratch/ab.log" 2>&1; then
    echo 'FAIL wallet GUI case fresh_root_wallets_same_window (PTY approval driver; build or assertion)' >&2
    sed -nE 's@^  File "[^"]*/(offline-sitting-journey|offline_sitting_gui|visible_wallet_journey|terminal|kit_spend)\.py", line ([0-9]{1,5}), in .*$@stage \1.py line \2@p' "$scratch/ab.log" | tail -3 >&2 || true
    sed -nE "s/.*panicked at ([a-zA-Z0-9_./-]+:[0-9]+:[0-9]+).*/assertion at \\1/p" "$scratch/ab.log" | tail -4 >&2 || true
    exit 1
fi
echo 'PASS wallet GUI: interrupted helper left no hand-back; fresh A and B issued by the PTY approval driver and real mr-sitting (approval route)'
# Only A is handed to the independent CLI holder processes; wallets, profiles
# and addresses from the GUI are inaccessible to the isolated signers.
FRESH_MR_KIT="$scratch/kits/a" python3 "$drill/run_mr.py"
export RW_PUBLIC_KIT_DIR="$scratch/restore"
mkdir -m700 "$RW_PUBLIC_KIT_DIR"
cp "$scratch/kits/a/issued.json" "$scratch/oracle.json"
cp "$scratch/kits/a/alice/public-kit.txt" "$RW_PUBLIC_KIT_DIR/alice.txt"
cp "$scratch/kits/a/bob/public-kit.txt" "$RW_PUBLIC_KIT_DIR/bob.txt"
# Delete private test copies before the clean-profile public restore.
find "$scratch"/{kits,tmp,config,state,runtime,ab-runtime} -depth -mindepth 1 -delete
if ! "$here/public-restore.sh" "$wallet" "$RW_PUBLIC_KIT_DIR" >"$scratch/public-restore.log" 2>&1; then
    echo 'FAIL isolated wallet GUI public-plate restore' >&2
    sed -nE "s/.*panicked at ([a-zA-Z0-9_./-]+:[0-9]+:[0-9]+).*/assertion at \1/p" "$scratch/public-restore.log" >&2
    exit 1
fi
if ! python3 "$here/compare_receipts.py" "$scratch/oracle.json" "$RW_PUBLIC_KIT_DIR/observed.json"; then
    echo 'FAIL restored public records yielded different receive or change addresses' >&2
    exit 1
fi
echo 'PASS wallet GUI: clean-profile Restore reproduced both funded index-1 addresses and both index-0 controls'

if [[ ${FRESH_MODE:-pr} == nightly && ${1:-all} == all ]]; then
    run_personal_kits
fi
