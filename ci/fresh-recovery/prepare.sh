#!/usr/bin/env bash
# Build a new immutable set of source checkouts; leave coordinator branches untouched.
set -euo pipefail
umask 077
root=$(cd -- "$(dirname -- "$0")" && pwd)
build=${FRESH_BUILD_ROOT:-$root/../.build}
mkdir -p "$build"
build=$(cd "$build" && pwd)
mode=${1:---pinned}
case "$mode" in --head|--pinned) ;; *) echo "Usage: $0 [--pinned|--head]" >&2; exit 2;; esac
repos=(descriptor-mnemonic mnemonic-key mnemonic-secret mnemonic-toolkit mnemonic-refugium refugium-wallet mnemonic-transaction)
revs=(e25e80d67cab27814aeac50ab7e504d039e3b34e 6b2f4accc415b2b762846acbd12566f4dd6eae61
      ba685b4c3681250b15a1f8b6d0e49ebf1343619d 01665ec02a0aa5c493de27f1db1e69089e02931d
      86b24a4714935e143d82a2c079dd4b2d23df0d05 18f1447f5b7bd5347b143cf2593a0947a30541e9
      4472fb3e60ad6c5aaeff1919bfaf32dd76463150)
src=$(mktemp -d "${DRILL_PREP_PARENT:-$build}/five-tool-checkouts.XXXXXXXX")
manifest=$src/environment.sh
coord=${COORDINATOR_REPOS:-/scratch/code/shibboleth}
for i in "${!repos[@]}"; do
    n=${repos[i]}
    base=$coord/$n
    remote="https://github.com/bg002h/$n"
    [[ ! -d $base ]] || remote=$(git -C "$base" remote get-url origin)
    rev=${revs[i]}
    if [[ $n == "${DRILL_SOURCE_PROJECT:-}" ]]; then
        base=$(realpath -e -- "${DRILL_SOURCE_TREE:?set the tested checkout}")
        rev=$(git -C "$base" rev-parse --verify 'HEAD^{commit}')
    elif [[ $mode == --head ]]; then
        read -r rev ref < <(git ls-remote --exit-code "$remote" HEAD)
        [[ $ref == HEAD && $rev =~ ^[0-9a-f]{40}$ ]]
    fi
    if [[ -d $base ]]; then
        git clone --quiet --local --no-checkout "$base" "$src/$n"
    else
        git init --quiet "$src/$n"
    fi
    git -C "$src/$n" cat-file -e "$rev^{commit}" 2>/dev/null ||
        git -C "$src/$n" fetch --quiet --no-tags --depth 1 "$remote" "$rev"
    git -C "$src/$n" checkout --quiet --detach "$rev"
    printf '%s %s\n' "$rev" "$n" >> "$src/source-revisions.txt"
done
wallet=$src/refugium-wallet
if [[ ! -f $wallet/crates/refugium-view/tests/regtest_recovery.rs ]]; then
    drill=${WALLET_TEST_PATCH_REPO:-"$root/../refugium-recovery-drill"}
    tip=46a4966c73da64c8f49e2525ea938b83594b36f5
    if [[ -d $drill ]]; then
        git -C "$wallet" fetch --quiet --no-tags "$drill" "$tip"
        git -C "$wallet" -c user.name='Local drill' -c user.email='drill@localhost' cherry-pick \
            2fd1ab5a444bb8d2a6064b6161df24224a2a8970 "$tip"
    else
        base_rev=e517af61440e9140c7caadc0f73251be1b6fcc55
        git -C "$wallet" cat-file -e "$base_rev^{commit}" 2>/dev/null ||
            git -C "$wallet" fetch --quiet --depth 1 --no-tags https://github.com/bg002h/refugium-wallet "$base_rev"
        git -C "$wallet" fetch --quiet "$root/wallet_surface/wallet-tests.bundle" refs/heads/test/fresh-gui-drill
        git -C "$wallet" -c user.name='Local drill' -c user.email='drill@localhost' cherry-pick \
            e517af61440e9140c7caadc0f73251be1b6fcc55..FETCH_HEAD
    fi
fi
git -C "$wallet" rev-parse 'HEAD^{tree}' > "$src/wallet-test-tree.txt"
export RUSTC_WRAPPER=
# Developer checkouts normally have the locked dependencies cached. Clean CI
# workers may explicitly hydrate the cache before running the offline tests.
if [[ ${DRILL_FETCH_LOCKED:-0} == 1 ]]; then
    for n in "${repos[@]}"; do (cd "$src/$n" && cargo fetch --locked); done
fi
export CARGO_NET_OFFLINE=true
targets=(constellation1205-target-md mk-1205 ms-audit-1205-target toolkit-audit-1205 mr-review-master-target fresh-mt-target)
packages=(md-cli mk-cli ms-cli mnemonic-toolkit mr-cli mt-cli)
names=(md mk ms mnemonic mr mt)
build_repos=(descriptor-mnemonic mnemonic-key mnemonic-secret mnemonic-toolkit mnemonic-refugium mnemonic-transaction)
vars=(MD MK MS MNEMONIC MR MT)
# Keep each prepared environment immutable even when another run builds a different HEAD.
# Rust target caches may be reused. Install each finished executable into this run's own directory.
mkdir "$src/bin"
source "$root/bin-cache.sh"
for i in "${!targets[@]}"; do
    target=$build/${targets[i]}
    opts=(-p "${packages[i]}" --bin "${names[i]}")
    outs=("${names[i]}")
    if [[ ${names[i]} == mr ]]; then opts=(-p mr-cli -p mr-sitting); outs=(mr mr-sitting); fi
    # Unchanged code is never rebuilt: the key is the checkout's git tree, the toolchain and the cargo
    # arguments (not the target dir, a path or a time). A dirty tree has no key and always builds.
    (flock -x 9 && cd "$src/${build_repos[i]}" &&
        if key=$(bin_cache_key "$PWD" build --offline --locked "${opts[@]}") &&
                bin_cache_restore "$build/bin-cache" "$key" "$src/bin" "${outs[@]}"; then
            for o in "${outs[@]}"; do echo "reused $o ${key:0:8}"; done
        else
            label=${key:0:8}
            for o in "${outs[@]}"; do echo "built $o ${label:-uncacheable}"; done
            cargo build --offline --locked --target-dir "$target" "${opts[@]}" &&
            for o in "${outs[@]}"; do cp --reflink=auto "$target/debug/$o" "$src/bin/$o"; done &&
            if [[ -n $key ]]; then bin_cache_store "$build/bin-cache" "$key" "$src/bin" "${outs[@]}" || echo "Binary cache write failed. Using the built files." >&2; fi
        fi) 9>"$build/.five-tool-${targets[i]}.lock"
    printf 'export %s=%q\n' "${vars[i]}" "$src/bin/${names[i]}" >> "$manifest"
done
for pair in "MR_SITTING:bin/mr-sitting" "MS_SRC:mnemonic-secret" "TOOLKIT_SRC:mnemonic-toolkit" \
            "MR_SRC:mnemonic-refugium" "WALLET_DRILL_SRC:refugium-wallet"; do
    printf 'export %s=%q\n' "${pair%%:*}" "$src/${pair#*:}" >> "$manifest"
done
# Local head journeys must use the same wallet checkout as the inventory.
# Keep an explicit override (ci-fresh may have staged an adapted checkout).
if [[ $mode == --head && -f $src/refugium-wallet/crates/mr-gui/tests/w2_sitting_wiring/fresh.rs ]]; then
    printf '%s\n' 'export FRESH_WALLET_SRC="${FRESH_WALLET_SRC:-$WALLET_DRILL_SRC}"' >> "$manifest"
fi
(cd "$src/bin" && sha256sum md mk ms mnemonic mr mr-sitting mt) > "$src/binaries.sha256"
printf 'Prepared source and binary inventory in %s\n' "$src"
printf 'FIVE_TOOL_ENV=%q %q\n' "$manifest" "$root/run.sh"
if [[ -n ${DRILL_MANIFEST_OUT:-} ]]; then printf '%s\n' "$manifest" > "$DRILL_MANIFEST_OUT"; fi
