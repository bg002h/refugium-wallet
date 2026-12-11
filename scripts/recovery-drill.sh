#!/usr/bin/env bash
# Exercise the paper backup and both holder policies with public practice seeds.
# Each case prints one plain line, PASS or FAIL, so the nightly gate can compare them (G-DRILL).
set -euo pipefail
preflight() {
  [[ $(uname -s) == Linux && -w /dev/shm && $(stat -f -c %T /dev/shm) == tmpfs ]] || {
    echo "The offline helper needs a writable /dev/shm tmpfs on Linux." >&2
    return 1
  }
  unshare -rnm sh -c 'mount -t sysfs sysfs /sys' || {
    echo "The offline helper needs user, network and mount namespaces with a private sysfs." >&2
    return 1
  }
}
tmp_dirs=()
cleanup() {
  rm -rf -- ${tmp_dirs[@]+"${tmp_dirs[@]}"}
}
trap cleanup EXIT
# One approved sitting through the pty driver. The helper needs its finalizer beside it, built
# from this tree, on a disk that can run it (a symlink would resolve to the original's folder).
issue_kit() {
  local layout=$1 target=${CARGO_TARGET_DIR:-target} bin rt
  python3 -B scripts/test_offline_sitting_journey.py || return 1
  cargo build --locked -p refugium-view --bin mr-finalize-sitting || return 1
  bin=$(mktemp -d "$target/rw-issue-bin.XXXXXXXX") || return 1
  rt=$(mktemp -d /dev/shm/rw-issue.XXXXXXXX) || return 1
  tmp_dirs+=("$bin" "$rt")
  install -m700 "$MR_SITTING_BIN" "$bin/mr-sitting" || return 1
  install -m700 "$target/debug/mr-finalize-sitting" "$bin/mr-finalize-sitting" || return 1
  XDG_RUNTIME_DIR=$rt python3 -u scripts/offline-sitting-journey.py "$bin" issue \
    --layout "$layout" --drill-dir "$RW_DRILL_DIR"
}
report_issue() {
  if issue_kit "$1"; then
    echo "PASS issue $1 kit: real mr-sitting on the approval route, every backup read back on the PTY driver"
  else
    echo "FAIL issue $1 kit: real mr-sitting on the approval route, every backup read back on the PTY driver"
    exit 1
  fi
}
if [[ $# == 1 && $1 == --preflight ]]; then
  preflight
  exit 0
fi
if [[ $# == 3 && $1 == --issue ]]; then
  # Issue one kit into the caller's $RW_DRILL_DIR; no Bitcoin Core is needed.
  [[ $2 == root || $2 == independent ]] || { echo "usage: $0 --issue <root|independent> <mr-sitting executable>" >&2; exit 2; }
  [[ -n ${RW_DRILL_DIR:-} && -d $RW_DRILL_DIR ]] || { echo "--issue needs RW_DRILL_DIR to be an existing directory" >&2; exit 2; }
  umask 077
  MR_SITTING_BIN=$(realpath -e -- "$3")
  [[ -x "$MR_SITTING_BIN" ]]
  export MR_SITTING_BIN RW_DRILL_DIR TERM=xterm-256color
  preflight
  cd -- "$(dirname -- "$0")/.."
  report_issue "$2"
  exit 0
fi
if [[ $# != 2 ]]; then
  echo "usage: $0 <Bitcoin Core 31.1 bin directory> <mr-sitting executable>" >&2
  echo "       $0 --issue <root|independent> <mr-sitting executable>   (RW_DRILL_DIR set)" >&2
  exit 2
fi
umask 077
RW_BITCOIN_BIN=$(realpath -e -- "$1")
MR_SITTING_BIN=$(realpath -e -- "$2")
[[ -x "$MR_SITTING_BIN" && -x "$RW_BITCOIN_BIN/bitcoin-cli" ]]
version=$("$RW_BITCOIN_BIN/bitcoind" -version)
[[ "${version%%$'\n'*}" == *"v31.1.0"* ]] || { echo "Bitcoin Core 31.1 required" >&2; exit 1; }
preflight
cd -- "$(dirname -- "$0")/.."
scratch=$(mktemp -d)
tmp_dirs+=("$scratch")
export RW_DRILL_DIR="$scratch/current" RW_CORE_VERSION=310100 RW_REQUIRE_BITCOIND=1 RW_BITCOIN_BIN MR_SITTING_BIN
export TMPDIR="$scratch/tmp" XDG_CONFIG_HOME="$scratch/config" XDG_STATE_HOME="$scratch/state"
mkdir -p -- "$RW_DRILL_DIR" "$TMPDIR" "$XDG_CONFIG_HOME" "$XDG_STATE_HOME"
export TERM=xterm-256color
echo "Wallet $(git rev-parse HEAD), ${version%%$'\n'*}, helper ${RW_DRILL_HELPER_REV:-local binary}"
sha256sum "$MR_SITTING_BIN"
# One exact match per invocation makes each case required.
run_case() {
  cargo nextest run --locked -p refugium-view --features test-regtest \
    --test regtest_recovery --run-ignored only --no-tests=fail -E "test(=$1)"
}
recover_kit() {
  local layout=$1 what=$2
  if run_case "recover_${layout}_kit"; then
    echo "PASS recover ${what}${layout} kit on Core 31.1"
  else
    echo "FAIL recover ${what}${layout} kit on Core 31.1"
    exit 1
  fi
}
for layout in independent root; do
  report_issue "$layout"
done
for layout in independent root; do
  recover_kit "$layout" ""
done

# Run the current reader on immutable earlier output, without issuing new copies.
# The reader keeps all node state under its private TMPDIR.
fixtures=ci/regtest/recovery-fixtures
for archived in "$fixtures"/*/; do
  version_dir=$(basename "$archived")
  echo "Recovering archived wallet kits from $version_dir"
  (cd "$archived" && sha256sum --strict --check --status SHA256SUMS)
  RW_DRILL_DIR=$(realpath -e -- "$archived")
  for layout in independent root; do
    recover_kit "$layout" "archived $version_dir "
  done
done
echo "Passed current and archived recovery drills for both holder layouts."
