#!/usr/bin/env bash
# Build product heads for a nightly or test the caller's specific checkout.
# Only public scenario identifiers are printed by the test jobs.
set -eu -o pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
mode=${1:?usage: ci-fresh.sh pr|nightly [cli|wallet|utility|engraving ...]}
shift
case "$mode" in pr|nightly) ;; *) exit 2;; esac
if [[ $# == 0 ]]; then set -- cli wallet utility engraving; fi
work=$(realpath -m "${FRESH_BUILD_ROOT:-$here/../.build}")
mkdir -p "$work"
stage=$(mktemp -d "$work/fresh-ci.XXXXXXXX")
# Copy the tested-revisions file out for the workflow's artifact, even on failure.
save_revisions() {
    if [[ -n ${FRESH_REVISIONS_OUT:-} && -n ${FIVE_TOOL_ENV:-} && -f $(dirname "$FIVE_TOOL_ENV")/source-revisions.txt ]]; then
        cp -- "$(dirname "$FIVE_TOOL_ENV")/source-revisions.txt" "$FRESH_REVISIONS_OUT" || true
    fi
}
trap 'save_revisions; rm -rf -- "$stage"' EXIT
# An integrated wallet checkout carries the test-only GUI target. The CLI build
# helper resolves the remaining product heads and prints its prepared manifest.
export COORDINATOR_REPOS=${COORDINATOR_REPOS:-/scratch/code/shibboleth}
if [[ -n ${DRILL_SOURCE_PROJECT:-} ]]; then
    case "$DRILL_SOURCE_PROJECT" in
        refugium-wallet|mnemonic-refugium|mnemonic-transaction|mnemonic-toolkit|mnemonic-secret|mnemonic-key|descriptor-mnemonic|mnemonic-gui|mnemonic-engrave) ;;
        *) echo 'Unknown tested repository' >&2; exit 2;;
    esac
    DRILL_SOURCE_TREE=$(realpath -e -- "${DRILL_SOURCE_TREE:?}")
    export DRILL_SOURCE_TREE
fi
if [[ -z ${FIVE_TOOL_ENV:-} ]]; then
    # Manifest output is a path, not shell code from a build log.
    export DRILL_MANIFEST_OUT="$stage/manifest-path" DRILL_PREP_PARENT="$stage"
    "$here/prepare.sh" --head
    read -r FIVE_TOOL_ENV < "$DRILL_MANIFEST_OUT"
elif [[ -n ${DRILL_SOURCE_PROJECT:-} ]]; then
    echo 'A candidate-source job must build its inputs from source.' >&2
    exit 2
fi
export FIVE_TOOL_ENV
source "$FIVE_TOOL_ENV"
checkout() {
    local name=$1 dest=$2 url="https://github.com/bg002h/$1" rev
    if [[ $name == "${DRILL_SOURCE_PROJECT:-}" ]]; then
        git clone -q --local --no-checkout "$DRILL_SOURCE_TREE" "$dest"
        rev=$(git -C "$DRILL_SOURCE_TREE" rev-parse HEAD)
    else
        read -r rev _ < <(git ls-remote --exit-code "$url" HEAD)
        [[ $rev =~ ^[a-f0-9]{40}$ ]]
        if [[ -d $COORDINATOR_REPOS/$name ]]; then
            git clone -q --local --no-checkout "$COORDINATOR_REPOS/$name" "$dest"
        else
            git init -q "$dest"
        fi
    fi
    git -C "$dest" cat-file -e "$rev^{commit}" 2>/dev/null ||
        git -C "$dest" fetch -q --depth 1 --no-tags "$url" "$rev"
    git -C "$dest" checkout -q --detach "$rev"
    # prepare.sh records only its own seven repositories; record this one too.
    printf '%s %s\n' "$rev" "$name" >> "$(dirname "$FIVE_TOOL_ENV")/source-revisions.txt"
}
for surface in "$@"; do
    case $surface in
        utility)
            checkout mnemonic-gui "$stage/mnemonic-gui"
            export MNEMONIC_GUI_SRC="$stage/mnemonic-gui"
            if [[ ${DRILL_FETCH_LOCKED:-0} == 1 ]]; then (cd "$MNEMONIC_GUI_SRC" && cargo fetch --locked); fi;;
        engraving)
            checkout mnemonic-engrave "$stage/mnemonic-engrave"
            # Use the URL declared in this checkout's .gitmodules.
            git -C "$stage/mnemonic-engrave" submodule update --init --depth 1 -- third_party/seedhammer
            export ENGRAVE_TOOLS="$stage/engrave-bin"
            "$here/engraving_surface/prepare.sh" "$stage/mnemonic-engrave" "$ENGRAVE_TOOLS";;
        wallet|gui-journey|cli)
            if [[ $surface == cli && $mode != nightly ]]; then continue; fi
            if [[ -f $WALLET_DRILL_SRC/crates/mr-gui/tests/w2_sitting_wiring/fresh.rs ]]; then
                export FRESH_WALLET_SRC="$WALLET_DRILL_SRC"
            else
                FRESH_WALLET_SRC=$("$here/wallet_surface/prepare-head.sh" "$WALLET_DRILL_SRC")
                export FRESH_WALLET_SRC
            fi;;
        *) exit 2;;
    esac
done
if [[ -z ${CORE_BIN:-} ]]; then CORE_BIN=$("$WALLET_DRILL_SRC/ci/regtest/get-core.sh" 31.1); fi
export CORE_BIN
(cd "$(dirname "$FIVE_TOOL_ENV")/bin" && sha256sum --check --status ../binaries.sha256)
cat "$(dirname "$FIVE_TOOL_ENV")/source-revisions.txt"
export TMPDIR="$stage" CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
bash "$here/fresh-run.sh" "$mode" "$@"
