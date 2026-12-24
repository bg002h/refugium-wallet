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
#
# The one thing blanked before comparing is the helper's own release number: in
# [workspace.package] of Cargo.toml, and in the Cargo.lock entries of its own
# three packages (those with no source). A release alone then leaves the pin
# valid; a dependency's version does not.

# The release number at a revision, empty if it has none.
release() {
  git -C "$helper" cat-file -e "$1:Cargo.toml" 2> /dev/null || return 0
  git -C "$helper" show "$1:Cargo.toml" | awk -F'"' '
    /^\[/ { section = $0 }
    section == "[workspace.package]" && /^version = "/ { print $2 }'
}

# A hash of Cargo.toml or Cargo.lock at a revision, release number blanked.
unversioned() { # unversioned REV FILE
  local number
  git -C "$helper" cat-file -e "$1:$2" 2> /dev/null || { echo absent; return 0; }
  number=$(release "$1")
  git -C "$helper" show "$1:$2" | awk -v file="$2" -v own_line="version = \"$number\"" '
    function flush(   i) {
      for (i = 1; i <= n; i++)
        print (mine && !sourced && block[i] == own_line) ? "version = own" : block[i]
      n = 0; mine = 0; sourced = 0
    }
    file == "Cargo.toml" {
      if (/^\[/) section = $0
      print (section == "[workspace.package]" && $0 == own_line) ? "version = own" : $0
      next
    }
    /^\[\[/ { flush() }
    { block[++n] = $0 }
    /^name = "mr-(cli|codec|sitting)"$/ { mine = 1 }
    /^source = / { sourced = 1 }
    END { flush() }' | git -C "$helper" hash-object --stdin
}

changed=0
git -C "$helper" diff --quiet "$pin" "$tip" -- \
    .cargo rust-toolchain.toml vendor crates ':(exclude,glob)crates/*/tests/**' || changed=1
for file in Cargo.toml Cargo.lock; do
  before=$(unversioned "$pin" "$file")
  after=$(unversioned "$tip" "$file")
  [[ $before == "$after" ]] || changed=1
done
if [[ $changed != 0 ]]; then
  echo "Helper source changed since the tested revision. The wallet maintainer must review compatibility and update ci/regtest/recovery-helper.rev." >&2
  exit 1
fi
