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
if ! (cd "$wallet" && cargo build --locked --offline -p refugium-view --bin mr-finalize-sitting) >"$scratch/finalizer.log" 2>&1; then
    echo 'FAIL building the wallet offline finalizer' >&2
    exit 1
fi
install -m700 "$helper" "$bin/mr-sitting"
install -m700 "$CARGO_TARGET_DIR/debug/mr-finalize-sitting" "$bin/mr-finalize-sitting"
run_personal_kits() {
    (cd "$wallet" && cargo build --locked --offline -p mr-gui --bin mr-gui)
    ln -s "$CARGO_TARGET_DIR/debug/mr-gui" "$bin/mr-gui"
    # The journey needs an executable terminal shim. Its private photos,
    # scanner input and signing processes stay in fresh RAM directories.
    if ! REFUGIUM_JOURNEY_EXEC_TMP="$bin" python3 -u "$wallet/scripts/offline-sitting-journey.py" \
            "$bin" brian-liz --gui --spend-kits >"$scratch/heir.log" 2>&1; then
        grep -E '^PASS (Brian|Liz) (spent the issued outpoint in block [0-9]+|refused as non-final for candidate block [0-9]+|refused [A-Za-z]+'"'"'s photograph before signing)$' "$scratch/heir.log" || true
        echo 'FAIL approved owner/heir personal-photo spending drill' >&2
        exit 1
    fi
    [[ $(grep -cE '^PASS (Brian|Liz) (spent the issued outpoint in block [0-9]+|refused as non-final for candidate block [0-9]+|refused [A-Za-z]+'"'"'s photograph before signing)$' "$scratch/heir.log") == 5 ]]
    grep -E '^PASS (Brian|Liz) (spent the issued outpoint in block [0-9]+|refused as non-final for candidate block [0-9]+|refused [A-Za-z]+'"'"'s photograph before signing)$' "$scratch/heir.log"
    grep -Ex 'PASS blind CLI: empty first window; Liz discovered change index 1[0-9]{3} and spent the issued outpoint' "$scratch/heir.log"
}
case ${1:-all} in
    --visible-wallet-only)
        (cd "$wallet" && cargo build --locked --offline -p mr-gui --bin mr-gui)
        ln -s "$CARGO_TARGET_DIR/debug/mr-gui" "$bin/mr-gui"
        rc=0
        REFUGIUM_JOURNEY_EXEC_TMP="$bin" python3 -u "$wallet/scripts/offline-sitting-journey.py" \
            "$bin" brian-liz --gui --visible-wallet >"$scratch/visible.log" 2>&1 || rc=$?
        # Only fixed stage identifiers reach CI. Raw accessibility and QR output stays in RAM.
        grep -Ex '(PASS|FAIL) visible-wallet (creation|watch-only|spending|heir) [a-z-]+' "$scratch/visible.log" || true
        if ((rc)); then echo 'FAIL visible wallet journey (preparation or indicated stage)' >&2; fi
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
        # Print the first panic (location and message lines) and source locations; signet-only test data.
        grep -m1 -A2 -E "panicked at" "$scratch/gui.log" | sed -E 's/^/panic: /' >&2 || true
        sed -nE "s/.*panicked at ([a-zA-Z0-9_./-]+:[0-9]+:[0-9]+).*/assertion at \1/p; s/^[[:space:]]*--> ([a-zA-Z0-9_./-]+:[0-9]+:[0-9]+).*/source \1/p" "$scratch/gui.log" | tail -4 >&2
        return 1
    fi
}
run_case w2_cross_repo_sitting::ceremony::public_canary_detects_case_and_layout_changes all
run_case w2_sitting_wiring::fresh::fresh_approved_sitting_reaches_real_helper only
echo 'PASS wallet GUI: the approval reached real mr-sitting and its finalizer through the production launcher; the helper refused the line terminal before any draw'
run_case w2_sitting_wiring::fresh::fresh_root_wallets_same_window only
echo 'PASS wallet GUI: interrupted helper left no hand-back; fresh A and B issued in one AppWindow by production launcher and real mr-sitting in line mode (bridge continue-sitting)'
# Only A is handed to the independent CLI holder processes; wallets, profiles
# and addresses from the GUI are inaccessible to the isolated signers.
FRESH_MR_KIT="$scratch/kits/a" python3 "$drill/run_mr.py"
export RW_PUBLIC_KIT_DIR="$scratch/restore"
mkdir -m700 "$RW_PUBLIC_KIT_DIR"
cp "$scratch/kits/a/issued.json" "$scratch/oracle.json"
cp "$scratch/kits/a/alice/public-kit.txt" "$RW_PUBLIC_KIT_DIR/alice.txt"
cp "$scratch/kits/a/bob/public-kit.txt" "$RW_PUBLIC_KIT_DIR/bob.txt"
# Delete private test copies before the clean-profile public restore.
find "$scratch"/{kits,tmp,config,state,runtime} -depth -mindepth 1 -delete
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
