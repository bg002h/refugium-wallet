#!/usr/bin/env bash
# Exercise the paper backup and both holder policies with public practice seeds.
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
if [[ $# == 1 && $1 == --preflight ]]; then
  preflight
  exit 0
fi
if [[ $# != 2 ]]; then
  echo "usage: $0 <Bitcoin Core 31.1 bin directory> <mr-sitting executable>" >&2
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
trap 'rm -rf -- "$scratch"' EXIT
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
for phase in issue recover; do
  for layout in independent root; do
    run_case "${phase}_${layout}_kit"
  done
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
    run_case "recover_${layout}_kit"
  done
done
echo "Passed current and archived recovery drills for both holder layouts."
