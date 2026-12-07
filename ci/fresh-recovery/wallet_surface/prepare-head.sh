#!/usr/bin/env bash
# Overlay just this drill's new GUI tests onto the caller's exact recovery-drill
# checkout (or pristine upstream). Never modify the supplied tree or fall back to the pinned product.
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
candidate=$(realpath -e -- "${1:?usage: prepare-head.sh <clean wallet recovery-drill checkout>}")
rev=$(git -C "$candidate" rev-parse HEAD)
[[ -z $(git -C "$candidate" status --porcelain) ]] || { echo 'Wallet input checkout is dirty' >&2; exit 1; }
if [[ -f $candidate/crates/mr-gui/tests/w2_sitting_wiring/fresh.rs ]]; then
    printf '%s\n' "$candidate"
    exit 0
fi
tip=$(cat "$here/wallet-tests.rev")
support=fc67e55d
base=e517af61440e9140c7caadc0f73251be1b6fcc55
reference_repo=$candidate
if ! git -C "$candidate" cat-file -e "$base^{commit}" 2>/dev/null; then
    reference_repo=https://github.com/bg002h/refugium-wallet
fi
reference=$(WALLET_DRILL_SRC="$reference_repo" "$here/prepare.sh")
cache=${FRESH_WALLET_BUILD_ROOT:-${FRESH_BUILD_ROOT:-$(cd "$here/../.." && pwd)/.build}}
cache=$(cd -- "$cache" && pwd)
dest="$cache/rw-head-$rev-$tip"
exec 9>"$dest.lock"
flock 9
if [[ ! -e $dest ]]; then
    stage=$(mktemp -d "$cache/rw-head-prepare.XXXXXXXX")
    trap 'find "$stage" -depth -delete' EXIT
    git init -q "$stage"
    git -C "$stage" fetch -q --depth=1 --no-tags "$candidate" "$rev"
    git -C "$stage" switch --quiet --detach "$rev"
    paths=(crates/mr-gui/tests/ crates/refugium-view/tests/)
    from=$support
    if [[ ! -f $stage/crates/refugium-view/tests/recovery_support/ceremony.rs ]]; then
        # Include only the original drill's fixtures and test-target declaration.
        # The upstream Cargo manifest delta registers one gated integration test.
        from=$base
        paths+=(crates/refugium-view/Cargo.toml scripts/recovery-drill.sh ci/regtest/recovery-fixtures/)
    fi
    git -C "$reference" diff --binary "$from..$tip" -- "${paths[@]}" |
        git -C "$stage" apply --index --whitespace=error
    git -C "$stage" -c user.name='Wallet drill' -c user.email='drill@localhost' commit -q -m "Test-only fresh GUI overlay $tip on $rev"
    mv -T "$stage" "$dest"
    trap - EXIT
fi
[[ $(git -C "$dest" rev-parse HEAD^) == "$rev" && -z $(git -C "$dest" status --porcelain) ]]
echo "Wallet product checkout $rev with fresh GUI test overlay $tip" >&2
printf '%s\n' "$dest"
