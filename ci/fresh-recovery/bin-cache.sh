#!/usr/bin/env bash
# Source this file. A cache of finished binaries so an unchanged checkout is never rebuilt.
# The key is the git tree of the built checkout, `rustc -vV`, `cargo -V` (probed inside the checkout), the output-affecting
# CARGO_PROFILE_*/CARGO_TARGET_*/RUSTFLAGS environment and the cargo arguments the caller gives.
# It never contains a path or a timestamp. A checkout with any uncommitted or untracked
# change (including ignored build inputs) has no key (so is never a hit and never stored).
# Use a single trusted runner configuration. Cargo home settings, compiler wrappers,
# RUSTC_BOOTSTRAP and arbitrary build-script environment reads are outside the key.
# Not covered: dependencies outside the checkout (the offline registry, other path or git
# sources) are trusted through Cargo.lock; only the toolchain and the tree are keyed.

# bin_cache_key <checkout> <cargo args...>: print the key; return 1 when uncacheable.
bin_cache_key() {
    local dir=$1 tree state
    shift
    tree=$(git -C "$dir" rev-parse --verify 'HEAD^{tree}' 2>/dev/null) || return 1
    state=$(git -C "$dir" status --porcelain --untracked-files=normal --ignored 2>/dev/null) || return 1
    [[ -z $state ]] || return 1
    {
        printf 'tree %s\n' "$tree"
        (cd "$dir" && rustc -vV && cargo -V)
        printf 'arg %s\n' "$@"
        env | grep -v '^CARGO_TARGET_DIR=' | grep -E '^(CARGO_PROFILE_|CARGO_TARGET_|CARGO_BUILD_TARGET=|CARGO_BUILD_RUSTFLAGS=|CARGO_ENCODED_RUSTFLAGS=|RUSTFLAGS=)' | LC_ALL=C sort || true
    } | sha256sum | cut -d' ' -f1
}

# bin_cache_restore <cache root> <key> <dest dir> <name...>: copy every name; return 1 on any miss.
bin_cache_restore() {
    local root=$1 key=$2 dest=$3 entry n
    shift 3
    entry=$root/$key
    [[ -f $entry/SHA256SUMS ]] || return 1
    for n in "$@"; do [[ -f $entry/$n ]] || return 1; done
    (cd "$entry" && sha256sum --check --status SHA256SUMS) || return 1
    for n in "$@"; do cp --reflink=auto -- "$entry/$n" "$dest/$n" || return 1; done
}

# bin_cache_store <cache root> <key> <src dir> <name...>: atomic (temp dir, then rename).
bin_cache_store() {
    local root=$1 key=$2 src=$3 tmp n
    shift 3
    mkdir -p "$root"
    tmp=$(mktemp -d "$root/.tmp.XXXXXXXX") || return 1
    for n in "$@"; do cp --reflink=auto -- "$src/$n" "$tmp/$n" || { rm -rf -- "$tmp"; return 1; }; done
    (cd "$tmp" && sha256sum -- "$@" > SHA256SUMS) || { rm -rf -- "$tmp"; return 1; }
    if [[ -e $root/$key ]]; then
        rm -rf -- "$tmp"   # a concurrent run stored it first; the entry is immutable
    else
        mv -T -- "$tmp" "$root/$key" 2>/dev/null || rm -rf -- "$tmp"
    fi
}
