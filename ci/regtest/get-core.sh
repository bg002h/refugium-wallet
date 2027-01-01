#!/usr/bin/env bash
# Fetches a Bitcoin Core release the regtest job runs on (plan lane D23,
# D23-2) and checks it against a pinned SHA-256, then prints its bin
# directory. Copied from mnemonic-refugium 922027fe `ci/regtest/get-core.sh`,
# with a version argument and two more pinned releases.
#
# Usage: ci/regtest/get-core.sh <32.1|31.1|29.0> [CACHE_DIR]
#        (default: $RUNNER_TOOL_CACHE, else ~/.cache, + /bitcoin-core). Fails (non-zero,
#        nothing on stdout) when the version is not pinned, or when the
#        download or the check fails. It deletes nothing: on a runner each
#        run's extract is in the job's temp directory (removed after the job);
#        elsewhere each run, failed or not, leaves its own CACHE_DIR/run.XXXXXX
#        (up to about 184 MB), for the caller to remove.
#
# The pins are the trust anchor; this script only compares the hash.
# - 31.1: mnemonic-refugium's pin, verified on 2026-10-01 (the M14 build): the
#   tarball matched bitcoincore.org's SHA256SUMS for 31.1, and SHA256SUMS.asc
#   carried 11 good signatures from the builder keys in
#   bitcoin-core/guix.sigs, none bad or unknown.
# - 29.0: verified on 2026-12-31 (SPEC_no_trace, commit 1): the hash is the
#   `bitcoin-29.0-x86_64-linux-gnu.tar.gz` line of bitcoincore.org's
#   SHA256SUMS for 29.0, and SHA256SUMS.asc carried 14 good signatures from
#   the builder keys in bitcoin-core/guix.sigs, none bad or unknown.
# - 32.1: verified on 2026-12-31 (SPEC_no_trace, commit 8) in the same way, with
#   the line of 32.1 and 8 good signatures, one of them by a builder key that its owner replaced on 2026-12-29.
# A changed pin needs the same check again.
set -euo pipefail

VERSION=${1:?usage: ci/regtest/get-core.sh <32.1|31.1|29.0> [CACHE_DIR]}
case $VERSION in
  31.1) SHA256=b80d9c3e04da78fb6f0569685673418cf686fadba9042d926d13fb87ff503f9e ;;
  29.0) SHA256=a681e4f6ce524c338a105f214613605bac6c33d58c31dc5135bbc02bc458bb6c ;;
  32.1) SHA256=61545c17c3120fb7412f896d248b11993af04ec8817aad3649c55b2afb044963 ;;
  *) echo "get-core.sh: Core $VERSION is not pinned (32.1, 31.1 or 29.0)" >&2; exit 1 ;;
esac
TARBALL=bitcoin-${VERSION}-x86_64-linux-gnu.tar.gz
URL=https://bitcoincore.org/bin/bitcoin-core-${VERSION}/${TARBALL}

[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] || {
    echo "get-core.sh: only Linux x86_64 is pinned" >&2
    exit 1
}
cache=${2:-${RUNNER_TOOL_CACHE:-$HOME/.cache}/bitcoin-core}
mkdir -p "$cache"

# The run's own new directory, shared with no other run.
out=$(mktemp -d "${RUNNER_TEMP:-$cache}/run.XXXXXX")

# Only a tarball that matched the pin enters the cache. Each run copies it
# into its own directory, checks that copy and extracts that same copy, so
# nothing that changed in the cache after its check can run.
if [ ! -f "$cache/$TARBALL" ]; then
    curl -sSfL --retry 3 -o "$out/$TARBALL" "$URL"
    echo "$SHA256  $out/$TARBALL" | sha256sum -c - >&2
    # Regtest and recovery jobs may populate the same tool cache concurrently.
    part=$(mktemp "$cache/$TARBALL.part.XXXXXXXX")
    trap 'rm -f -- "$part"' EXIT
    cp --preserve=mode "$out/$TARBALL" "$part"
    mv "$part" "$cache/$TARBALL"
else
    cp "$cache/$TARBALL" "$out/$TARBALL"
    echo "$SHA256  $out/$TARBALL" | sha256sum -c - >&2
fi
tar -xzf "$out/$TARBALL" -C "$out"
"$out/bitcoin-$VERSION/bin/bitcoind" -version | head -1 >&2
echo "$out/bitcoin-$VERSION/bin"
