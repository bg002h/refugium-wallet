#!/usr/bin/env bash
# Reconstruct the reviewed tests on their public upstream base.
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
work=$(cd -- "$here/../.." && pwd)
base=e517af61440e9140c7caadc0f73251be1b6fcc55
tip=$(cat "$here/wallet-tests.rev")
cache=${FRESH_WALLET_BUILD_ROOT:-${FRESH_BUILD_ROOT:-$work/.build}}
mkdir -p "$cache"
cache=$(cd -- "$cache" && pwd)
dest="$cache/rw-fresh-src-$tip"
exec 9>"$dest.lock"
flock 9
if [[ ! -e $dest ]]; then
    stage=$(mktemp -d "$cache/rw-prepare.XXXXXXXX")
    trap 'find "$stage" -depth -delete' EXIT
    git init -q "$stage"
    source_repo=${WALLET_DRILL_SRC:-https://github.com/bg002h/refugium-wallet}
    git -C "$stage" fetch -q --no-tags --depth=1 "$source_repo" "$base"
    git -C "$stage" update-ref refs/heads/upstream-base "$base"
    git -C "$stage" bundle verify "$here/wallet-tests.bundle" >&2
    git -C "$stage" fetch -q --no-tags "$here/wallet-tests.bundle" refs/heads/test/fresh-gui-drill
    [[ $(git -C "$stage" rev-parse FETCH_HEAD) == "$tip" ]]
    git -C "$stage" switch --quiet --detach "$tip"
    mv -T "$stage" "$dest"
    trap - EXIT
fi
[[ $(git -C "$dest" rev-parse HEAD) == "$tip" && -z $(git -C "$dest" status --porcelain) ]] || {
    echo 'The prepared wallet checkout differs from its pinned revision.' >&2
    exit 2
}
printf '%s\n' "$dest"
