#!/usr/bin/env bash
# Builds the four files people download from the commit that is checked out,
# checks them, and writes SHA256SUMS beside them. GitHub's release job and
# Brian's computer both run it; their SHA256SUMS must be equal.
#
# usage: nix develop .#release -c bash scripts/release-build.sh OUT
#        OUT is a new directory. The tree must be clean.
set -euo pipefail
export LC_ALL=C

[ $# -eq 1 ] || { sed -n '6,7p' "$0" >&2; exit 2; }
out=$1
cd "$(git rev-parse --show-toplevel)"
[ ! -e "$out" ] || { echo "release-build: $out exists already" >&2; exit 2; }
[ -z "$(git status --porcelain)" ] || { echo "release-build: the tree is not clean" >&2; exit 2; }

version=$(python3 -I -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["workspace"]["package"]["version"])')
case $version in
  *-alpha.*) ;;
  *) # Packaging spec, WP-D12: both must be settled before a version that is no alpha.
    if grep -n 're-check before any non-alpha release' deny.toml || grep -n 'alpha software' packaging/CAUTION.txt; then
      echo "release-build: $version is no alpha, and the lines above are for alphas only" >&2
      exit 1
    fi ;;
esac

mkdir -p "$out"
for t in release-linux release-windows; do
  p=$(nix --extra-experimental-features 'nix-command flakes' build -L --no-link --print-out-paths ".#$t")
  cp "$p"/* "$out"/
done
python3 -I scripts/packages-check.py --self-test "$out" "$(git show -s --format=%ct HEAD)"
(cd "$out" && sha256sum -- *) > "$out.sums"
mv "$out.sums" "$out/SHA256SUMS"
echo "release-build: $(git rev-parse HEAD)"
cat "$out/SHA256SUMS"
