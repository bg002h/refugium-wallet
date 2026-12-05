#!/usr/bin/env bash
# Exercise the paper backup and both holder policies with public practice seeds.
set -euo pipefail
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
unshare -rnm sh -c 'mount -t sysfs sysfs /sys' || {
  echo "The offline helper needs Linux user, network and mount namespaces." >&2
  exit 1
}
cd -- "$(dirname -- "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
export RW_DRILL_DIR="$scratch" RW_CORE_VERSION=310100 RW_REQUIRE_BITCOIND=1 RW_BITCOIN_BIN MR_SITTING_BIN
export TMPDIR="$scratch/tmp" XDG_CONFIG_HOME="$scratch/config" XDG_STATE_HOME="$scratch/state"
mkdir -p -- "$TMPDIR" "$XDG_CONFIG_HOME" "$XDG_STATE_HOME"
export TERM=xterm-256color
echo "Wallet $(git rev-parse --short HEAD), ${version%%$'\n'*}, helper SHA-256 $(sha256sum "$MR_SITTING_BIN" | cut -d' ' -f1)"
# One exact match per invocation makes a renamed or accidentally enabled row fail.
for phase in issue recover; do
  for layout in independent root; do
    cargo nextest run --locked -p refugium-view --features test-regtest \
      --test regtest_recovery --run-ignored only --no-tests=fail \
      -E "test(=${phase}_${layout}_kit)"
  done
done
echo "Passed both recovery drills, holder thresholds, decay boundaries and change spends."
