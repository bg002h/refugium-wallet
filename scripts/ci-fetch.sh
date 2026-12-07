#!/usr/bin/env bash
# CI's dependency fetch (REVIEW R1 I5): the ONLY step that may hold a
# credential for the private bg002h/mnemonic-refugium (mr-codec's git
# dependency). It fetches every crate (all targets) into CARGO_HOME, and with
# --nix also evaluates the flake's packages, which fetches mr-codec into Nix's
# git cache. Every later step then runs with CARGO_NET_OFFLINE=true and no
# secret in its environment, so no build script, test binary or third-party
# action can read one.
#
# Credentials, in order:
#   1. the runner's own git credentials (a credential helper, a deploy key);
#   2. MR_READ_TOKEN, if set: a fine-grained token with read access to
#      bg002h/mnemonic-refugium, passed to git through GIT_CONFIG_* variables
#      in THIS process only and rewriting only that repository's URL.
# If neither can read the repository, the script says so and fails.
#
# usage: scripts/ci-fetch.sh [--nix [flake-attr ...] | --recovery-helper <new-directory>]
#        (--nix with no attrs: linux-portable windows linux-nix-native)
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

if can_read; then
  echo "ci-fetch: the runner's own git credentials can read $repo"
elif [ -n "${MR_READ_TOKEN:-}" ]; then
  export GIT_CONFIG_COUNT=1
  export GIT_CONFIG_KEY_0="url.https://x-access-token:${MR_READ_TOKEN}@github.com/bg002h/mnemonic-refugium.insteadOf"
  export GIT_CONFIG_VALUE_0="$repo"
  if ! can_read; then
    echo "ci-fetch: MR_READ_TOKEN is set but cannot read $repo (expired, or no read access to bg002h/mnemonic-refugium)" >&2
    exit 1
  fi
  echo "ci-fetch: reading $repo with MR_READ_TOKEN"
else
  cat >&2 << EOF
ci-fetch: cannot read $repo, which holds the mr-codec git dependency.
  Either give the runner a git credential for it (self-hosted runners), or set
  the repository secret MR_READ_TOKEN to a fine-grained token with read access
  to bg002h/mnemonic-refugium (needed on GitHub-hosted runners).
EOF
  exit 1
fi

CARGO_NET_OFFLINE=false cargo fetch --locked

# Pin the helper separately: paper backups landed after the wallet library pin.
# Keep the credential confined to fetching sources. The nightly build runs offline.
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
  [ ${#attrs[@]} -eq 0 ] && attrs=(linux-portable windows linux-nix-native)
  for a in "${attrs[@]}"; do
    nix --extra-experimental-features 'nix-command flakes' eval --raw \
      ".#packages.x86_64-linux.$a.drvPath" > /dev/null
    echo "ci-fetch: evaluated .#$a (its git inputs are in Nix's cache)"
  done
fi
