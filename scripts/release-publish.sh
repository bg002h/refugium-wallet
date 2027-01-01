#!/usr/bin/env bash
# Puts the packages of a tag on GitHub, after checking everything that can be
# checked again. It first makes a draft, which the public does not see; with
# --public it gets the draft's files back from GitHub, checks them once more and
# makes the draft public. Making it public needs Brian's own word.
#
# usage: nix develop .#release -c bash scripts/release-publish.sh TAG DIR RUN
#        nix develop .#release -c bash scripts/release-publish.sh --public TAG
#        DIR is what scripts/release-build.sh made on this computer, with
#        SHA256SUMS.minisig added. RUN is the id of the green `Release` run on
#        the same commit. `gh` must be signed in.
set -euo pipefail

usage() { sed -n '7,11p' "$0" >&2; exit 2; }
die() { echo "release-publish: $*" >&2; exit 1; }
# Resolve the checkout from this script before running any external command.
script=${BASH_SOURCE[0]}
[[ $script == */* ]] || script=./$script
CDPATH= cd -- "${script%/*}/.."
key=packaging/refugium-release.pub
[[ -f $key && -s $key ]] || die "Cannot publish without the release key in $key."

repo=bg002h/refugium-wallet
version=$(python3 -I -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["workspace"]["package"]["version"])')

theirs=$(mktemp -d)
trap 'rm -rf "$theirs" "$theirs.said"' EXIT

# A directory with the six files of a release: the sums, then the signature over the sums.
check() {
  local said
  # Older minisign programs, and the steps in the README, know this kind of key only.
  case $(sed -n 2p "$key") in RW*) ;; *) die "the release key does not begin with RW: it is not an Ed25519 key" ;; esac
  [ "$(find "$1" -type f | wc -l)" = 6 ] || die "$1 must hold the four packages, SHA256SUMS and SHA256SUMS.minisig"
  [ "$(wc -l < "$1/SHA256SUMS")" = 4 ] || die "SHA256SUMS does not name four files"
  (cd "$1" && sha256sum --strict --quiet -c SHA256SUMS) || die "a file does not match SHA256SUMS"
  said=$(minisign -Q -V -p "$key" -m "$1/SHA256SUMS") || die "the signature is not good"
  [ "$said" = "refugium-wallet $version" ] \
    || die "the signature's trusted comment is '$said', not 'refugium-wallet $version'"
}

# The key people are told to use is the key that signs, in the files of the tag itself.
keys_agree() {
  local k
  git ls-files --error-unmatch "$key" > /dev/null 2>&1 || die "$key is not committed"
  git diff --quiet HEAD -- || die "a file differs from the commit that is checked out"
  k=$(sed -n 2p "$key")
  grep -qxF "pub const RELEASE_KEY: Option<&str> = Some(\"$k\");" crates/refugium-view/src/kits/mod.rs \
    || die "RELEASE_KEY, which the program prints on paper, is not the key in $key"
  grep -qxF "   minisign -Vm SHA256SUMS -P $k" README.md || die "the key in README.md is not the key in $key"
}

# The version and the key come from the checkout, so it must be the tag.
at_tag() {
  head=$(git rev-parse HEAD)
  [ "$(git ls-remote origin "refs/tags/$1^{}" | cut -f1)" = "$head" ] \
    || die "the annotated tag $1 on GitHub is not the commit that is checked out ($head)"
}

if [ "${1:-}" = --public ]; then
  [ $# -eq 2 ] || usage
  [ "$2" = "mr-gui-v$version" ] || die "$2 is not the tag of version $version"
  at_tag "$2"
  gh release download "$2" -R "$repo" -D "$theirs"
  check "$theirs"
  keys_agree
  # The signature names the version only. A draft left from before the tag moved holds another program.
  gh release view "$2" -R "$repo" --json isDraft,body --jq 'select(.isDraft) | .body' > "$theirs.said"
  grep -qF "Built from commit $head," "$theirs.said" \
    || die "the draft was not built from the commit that is checked out ($head): delete the draft, make it again"
  gh release edit "$2" -R "$repo" --draft=false
  echo "release-publish: $2 is public"
  exit 0
fi
[ $# -eq 3 ] || usage
tag=$1 dir=$(cd "$2" && pwd) run=$3

[ "$tag" = "mr-gui-v$version" ] || die "$tag is not the tag of version $version"
at_tag "$tag"

# The run: the same commit, green, and the same bytes.
[ "$(gh run view "$run" -R "$repo" --json headSha,conclusion,workflowName \
      --jq '[.headSha, .conclusion, .workflowName] | join(" ")')" = "$head success Release" ] \
  || die "run $run is not a green Release run on $head"
gh run download "$run" -R "$repo" -n packages -D "$theirs"
cmp "$theirs/SHA256SUMS" "$dir/SHA256SUMS" \
  || die "GitHub's files and this computer's differ: publish nothing, find out why"

check "$dir"
keys_agree

notes=$theirs/notes.txt
sed -e "s/@VERSION@/$version/g" -e "s/@COMMIT@/$head/" \
  -e "s|@KEY@|$(sed -n 2p "$key")|" packaging/RELEASE-NOTES.txt > "$notes"
kind=()
case $version in *-*) kind=(--prerelease) ;; esac
gh release create "$tag" -R "$repo" --draft --verify-tag "${kind[@]}" \
  --title "Refugium Wallet $version" --notes-file "$notes" "$dir"/*
echo "release-publish: a draft. Look at it, then: scripts/release-publish.sh --public $tag"
