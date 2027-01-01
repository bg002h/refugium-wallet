#!/usr/bin/env bash
# Fetch public dependencies for all targets. With --nix also evaluate
# the flake packages to populate Nix's git cache. Later builds run offline.
# usage: scripts/ci-fetch.sh [--nix [flake-attr ...] | --recovery-helper <new-directory>]
#        (--nix with no attrs: release-linux release-windows linux-nix-native)
set -euo pipefail

repo=https://github.com/bg002h/mnemonic-refugium
cd "$(git rev-parse --show-toplevel)"

can_read() {
  # Never prompt: a runner may reach the repository over ssh (a deploy key
  # with url.insteadOf), so ssh runs in batch mode too. GIT_SSH_COMMAND takes
  # precedence over core.sshCommand, so build it from the configured command
  # (which may name the deploy key) rather than replacing that command.
  local ssh_cmd
  ssh_cmd=${GIT_SSH_COMMAND:-$(git config --get core.sshCommand || echo ssh)}
  GIT_TERMINAL_PROMPT=0 GIT_ASKPASS=/bin/false SSH_ASKPASS=/bin/false \
    GIT_SSH_COMMAND="$ssh_cmd -o BatchMode=yes" \
    git ls-remote "$repo" HEAD > /dev/null
}

if ! can_read; then
  cat >&2 << EOF
ci-fetch: cannot read $repo, which holds the mr-codec git dependency.
  The repository is public: check the network and this machine's git
  url.insteadOf settings, then run again.
EOF
  exit 1
fi

CARGO_NET_OFFLINE=false cargo fetch --locked

# Pin the helper separately: paper backups landed after the wallet library pin.
# The nightly build runs offline.
if [[ ${1:-} == --recovery-helper ]]; then
  dest=${2:?new helper checkout directory required}
  helper_rev=$(<ci/regtest/recovery-helper.rev)
  [[ $helper_rev =~ ^[a-f0-9]{40}$ ]] || { echo "Invalid recovery helper revision" >&2; exit 1; }
  mkdir -- "$dest"
  git -C "$dest" init -q
  # Record master's exact tree for the drift check. Only the reviewed pin is built.
  git -C "$dest" fetch --no-tags --depth=1 "$repo" "$helper_rev" \
    refs/heads/master:refs/remotes/upstream/master
  git -C "$dest" checkout -q --detach "$helper_rev"
  CARGO_NET_OFFLINE=false cargo fetch --locked --manifest-path "$dest/Cargo.toml"
fi

if [ "${1:-}" = --nix ]; then
  shift
  attrs=("$@")
  [ ${#attrs[@]} -eq 0 ] && attrs=(release-linux release-windows linux-nix-native)
  for a in "${attrs[@]}"; do
    nix --extra-experimental-features 'nix-command flakes' eval --raw \
      ".#packages.x86_64-linux.$a.drvPath" > /dev/null
    echo "ci-fetch: evaluated .#$a (its git inputs are in Nix's cache)"
  done
fi
