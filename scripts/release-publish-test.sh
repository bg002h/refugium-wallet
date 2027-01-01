#!/usr/bin/env bash
# Tests of scripts/release-publish.sh on a throwaway copy of this repository,
# with a `gh` that only writes down what it is asked and a key made here.
# Nothing leaves this computer. Exit 0 all ok, 1 a row failed.
#
# usage: nix develop .#release -c bash scripts/release-publish-test.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
mkdir -p target
t=$(mktemp -d "$PWD/target/release-publish-test.XXXXXX")
trap 'rm -rf "$t"' EXIT
rows=0 fails=0

# A repository of our own with the script, a version and a tag, and its "GitHub".
version=1.2.3-alpha.4 tag=mr-gui-v1.2.3-alpha.4
mkdir -p "$t/repo/scripts" "$t/repo/packaging" "$t/bin" "$t/good" "$t/run"
cp scripts/release-publish.sh "$t/repo/scripts/"
cp packaging/RELEASE-NOTES.txt "$t/repo/packaging/"
printf '[workspace.package]\nversion = "%s"\n' "$version" > "$t/repo/Cargo.toml"
row() { # name, expected exit, expected words, command ...
  local name=$1 code=$2 say=$3 got=0
  shift 3
  rows=$((rows + 1))
  local tools="$t/bin:$PATH"
  if [[ ! -e "$t/repo/packaging/refugium-release.pub" ]]; then tools="$t/empty"; fi
  (cd "$t/repo" && GH_TEST=$t PATH="$tools" "$BASH" scripts/release-publish.sh "$@") > "$t/out" 2>&1 || got=$?
  if [ "$got" != "$code" ] || ! grep -qF -- "$say" "$t/out"; then
    fails=$((fails + 1))
    echo "FAIL $name: exit $got, not $code with '$say':"
    cat "$t/out"
  fi
}
# No key yet. Even the draft and public paths must stop before reading
# Cargo.toml, creating a temporary directory or asking Git or GitHub.
no_key="Cannot publish without the release key in packaging/refugium-release.pub."
row "no release key" 1 "$no_key" "$tag" "$t/dir" 7
row "public, no release key" 1 "$no_key" --public "$tag"
minisign -G -W -p "$t/repo/packaging/refugium-release.pub" -s "$t/key" > /dev/null
k=$(sed -n 2p "$t/repo/packaging/refugium-release.pub")
mkdir -p "$t/repo/crates/refugium-view/src/kits"
printf 'pub const RELEASE_KEY: Option<&str> = Some("%s");\n' "$k" > "$t/repo/crates/refugium-view/src/kits/mod.rs"
printf '   minisign -Vm SHA256SUMS -P %s\n' "$k" > "$t/repo/README.md"
git=(git -C "$t/repo" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false -c tag.gpgsign=false)
"${git[@]}" init -q
"${git[@]}" add -A
"${git[@]}" commit -qm one
"${git[@]}" tag -a "$tag" -m "$tag"
git init -q --bare "$t/github"
"${git[@]}" remote add origin "$t/github"
"${git[@]}" push -q origin "$tag"
head=$("${git[@]}" rev-parse HEAD)

cat > "$t/bin/gh" <<'GH'
#!/usr/bin/env bash
case "$1 $2" in
  "run view") cat "$GH_TEST/run/said" ;;
  "run download") cp "$GH_TEST/run/SHA256SUMS" "${@: -1}/" ;;
  "release download") cp "$GH_TEST/draft"/* "${@: -1}/" ;;
  "release view") cat "$GH_TEST/body" ;;
  "release create" | "release edit") printf '%s\n' "$*" >> "$GH_TEST/asked" ;;
  *) echo "gh stub: $*" >&2; exit 9 ;;
esac
GH
chmod +x "$t/bin/gh"

for f in a.deb a.AppImage a.tar.gz a.zip; do echo "$f" > "$t/good/$f"; done
(cd "$t/good" && LC_ALL=C sha256sum -- * > "$t/sums" && mv "$t/sums" SHA256SUMS)
minisign -S -s "$t/key" -m "$t/good/SHA256SUMS" -t "refugium-wallet $version" > /dev/null

fresh() {
  rm -rf "$t/dir" "$t/draft" "$t/asked"
  cp -r "$t/good" "$t/dir"
  cp -r "$t/good" "$t/draft"
  cp "$t/good/SHA256SUMS" "$t/run/SHA256SUMS"
  echo "$head success Release" > "$t/run/said"
  echo "Built from commit $head, twice" > "$t/body"
}

fresh; row "good" 0 "a draft. Look at it" "$tag" "$t/dir" 7
grep -q -- "^release create $tag .*--draft --verify-tag --prerelease " "$t/asked" || { fails=$((fails + 1)); echo "FAIL good: gh was asked: $(cat "$t/asked")"; }
fresh; row "another tag" 1 "is not the tag of version" mr-gui-v1.2.3 "$t/dir" 7
fresh; echo "$head failure Release" > "$t/run/said"; row "a red run" 1 "not a green Release run" "$tag" "$t/dir" 7
fresh; echo "${head/?/x} success Release" > "$t/run/said"; row "a run on another commit" 1 "not a green Release run" "$tag" "$t/dir" 7
fresh; sed -i 's/^./x/' "$t/run/SHA256SUMS"; row "other bytes on GitHub" 1 "differ: publish nothing" "$tag" "$t/dir" 7
fresh; echo more >> "$t/dir/a.zip"; row "a changed file" 1 "does not match SHA256SUMS" "$tag" "$t/dir" 7
fresh; echo x > "$t/dir/extra"; row "an extra file" 1 "must hold the four packages" "$tag" "$t/dir" 7
fresh; minisign -G -W -f -p "$t/k2.pub" -s "$t/k2" > /dev/null
minisign -S -s "$t/k2" -m "$t/dir/SHA256SUMS" -t "refugium-wallet $version" > /dev/null
row "another key" 1 "the signature is not good" "$tag" "$t/dir" 7
fresh; minisign -S -s "$t/key" -m "$t/dir/SHA256SUMS" -t "refugium-wallet 1.2.3-alpha.3" > /dev/null
row "an old comment" 1 "trusted comment is" "$tag" "$t/dir" 7
fresh; "${git[@]}" commit -q --allow-empty -m two; row "a commit after the tag" 1 "is not the commit that is checked out" "$tag" "$t/dir" 7
fresh; row "public, a commit after the tag" 1 "is not the commit that is checked out" --public "$tag"
"${git[@]}" reset -q --hard "$tag"
fresh; row "public" 0 "is public" --public "$tag"
grep -q -- "^release edit $tag .*--draft=false" "$t/asked" || { fails=$((fails + 1)); echo "FAIL public: gh was asked: $(cat "$t/asked")"; }
fresh; echo "Built from commit ${head/?/x}, twice" > "$t/body"; row "public, a draft of another commit" 1 "was not built from the commit" --public "$tag"
[ ! -e "$t/asked" ] || { fails=$((fails + 1)); echo "FAIL public, another commit: gh was asked"; }
fresh; echo more >> "$t/draft/a.deb"; row "public, a file changed in the draft" 1 "does not match SHA256SUMS" --public "$tag"
[ ! -e "$t/asked" ] || { fails=$((fails + 1)); echo "FAIL public, changed: gh was asked: $(cat "$t/asked")"; }
fresh; rm "$t/draft/a.zip"; row "public, a file gone from the draft" 1 "must hold the four packages" --public "$tag"
fresh; echo x > "$t/draft/extra"; row "public, a file more in the draft" 1 "must hold the four packages" --public "$tag"
fresh; sed -i '2s/^RW/U0/' "$t/repo/packaging/refugium-release.pub"; row "another kind of key" 1 "does not begin with RW" "$tag" "$t/dir" 7
"${git[@]}" checkout -q -- packaging
for f in README.md crates/refugium-view/src/kits/mod.rs; do
  # The signed files agree with the key, but the instructions do not.
  sed -i "s|$k|wrong-key|" "$t/repo/$f"
  "${git[@]}" commit -qam "wrong key in $f"; "${git[@]}" tag -fa "$tag" -m "$tag" > /dev/null; "${git[@]}" push -qf origin "$tag"
  was=$head head=$("${git[@]}" rev-parse HEAD)
  fresh; row "wrong key in $f" 1 "is not the key in" "$tag" "$t/dir" 7
  fresh; row "public, wrong key in $f" 1 "is not the key in" --public "$tag"
  [ ! -e "$t/asked" ] || { fails=$((fails + 1)); echo "FAIL wrong key in $f: gh was asked"; }
  head=$was; "${git[@]}" reset -q --hard "$head"
  "${git[@]}" tag -fa "$tag" -m "$tag" > /dev/null; "${git[@]}" push -qf origin "$tag"
done
echo more >> "$t/repo/README.md"; fresh; row "a file not committed" 1 "differs from the commit" "$tag" "$t/dir" 7
"${git[@]}" checkout -q -- README.md
"${git[@]}" rm -q --cached packaging/refugium-release.pub; fresh; row "a key not committed" 1 "is not committed" "$tag" "$t/dir" 7
"${git[@]}" reset -q --hard "$tag"
row "no arguments" 2 "usage:"

[ "$fails" = 0 ] || { echo "release-publish-test: $fails failed"; exit 1; }
echo "release-publish-test: all $rows rows ok"
