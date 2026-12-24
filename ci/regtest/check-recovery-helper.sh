#!/usr/bin/env bash
# A pin update is an explicit review of the helper and its compatible wallet.
set -euo pipefail
helper=${1:?usage: check-recovery-helper.sh <helper checkout>}
pin=$(git -C "$helper" rev-parse HEAD)
tip=$(git -C "$helper" rev-parse refs/remotes/upstream/master)
echo "Tested helper $pin; upstream master at fetch time $tip"
# Compare trees, including workspace configuration, vendor and the helper's local crates.
# Changes exclusively to release notes, CI or documentation do not invalidate the pin.
# Each crate's own tests folder (crates/<crate>/tests) is left out because none of it is built into the helper binary.
if ! git -C "$helper" diff --quiet "$pin" "$tip" -- \
    .cargo Cargo.toml Cargo.lock rust-toolchain.toml vendor crates ':(exclude,glob)crates/*/tests/**'; then
  echo "Helper source changed since the tested revision. The wallet maintainer must review compatibility and update ci/regtest/recovery-helper.rev." >&2
  exit 1
fi
