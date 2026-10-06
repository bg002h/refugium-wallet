#!/usr/bin/env bash
# Addendum G-13, the one-machine reproducibility gate (plan A0; P-6's interim
# while O-10 is open). For each target:
#   A. a sandboxed `nix build` from a clean clone of HEAD (a clone, because
#      Nix's libgit2 cannot read a `git worktree` checkout's objects);
#   B. a `nix build --rebuild` from a second clone at a different, deeper path,
#      unsandboxed (so as root here, not nixbld), with a build dir that sorts
#      after /nix and a different TZ. Nix compares B's output with A's NAR and
#      fails on any difference ("may not be deterministic").
# Then the .drv paths of both checkouts are compared, and SHA256SUMS written.
# This is a regression gate on one machine (shared store and toolchain bytes);
# it never stands in for G-13a's two builders.
#
# usage: scripts/g13-repro.sh [target ...]     (default: linux windows)
# env:   G13_WORK       work dir (default: <repo>/target/g13)
#        G13_BUILD_DIR  B's build dir; must sort after /nix (default /var/lib/refugium-g13-build).
#                       Nix refuses a build dir under a world-writable parent such
#                       as /var/tmp ("is world-writable or a symlink").
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
targets=("$@")
[ ${#targets[@]} -eq 0 ] && targets=(linux windows)
work=${G13_WORK:-$root/target/g13}
bd=${G13_BUILD_DIR:-/var/lib/refugium-g13-build}

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "g13: the tree has uncommitted changes; commit first (B builds from a clone of HEAD)" >&2
  exit 2
fi
if [[ ! "$bd" > "/nix" ]]; then
  echo "g13: G13_BUILD_DIR=$bd must sort after /nix" >&2
  exit 2
fi

rm -rf "$work"
mkdir -p "$work" "$bd"
chmod 0755 "$bd"
head=$(git rev-parse HEAD)
ca="$work/checkout-a"
clone="$work/other/deeper/path/checkout-b"
for c in "$ca" "$clone"; do
  git clone --quiet --no-local "$root" "$c"
  git -C "$c" checkout --quiet "$head"
done

: > "$work/SHA256SUMS"
for t in "${targets[@]}"; do
  echo "== $t: A (sandboxed, $ca)"
  out=$(cd "$ca" && nix build -L --no-link --print-out-paths ".#$t" 2> "$work/$t.A.log" | tail -n1) || {
    tail -n 40 "$work/$t.A.log" >&2; exit 1; }
  echo "   $out"

  da=$(cd "$ca" && nix eval --raw ".#packages.x86_64-linux.$t.drvPath")
  db=$(cd "$clone" && nix eval --raw ".#packages.x86_64-linux.$t.drvPath")
  if [ "$da" != "$db" ]; then
    echo "g13: $t: .drv differs between checkouts: $da vs $db" >&2
    exit 1
  fi

  echo "== $t: B (--rebuild, unsandboxed, $clone, build dir $bd, TZ=Asia/Tokyo)"
  if ! (cd "$clone" && TZ=Asia/Tokyo nix build -L --rebuild --no-link --keep-failed \
        --option sandbox false --option build-dir "$bd" ".#$t") 2> "$work/$t.B.log"; then
    tail -n 40 "$work/$t.B.log" >&2
    if command -v diffoscope > /dev/null && [ -e "$out.check" ]; then
      diffoscope "$out" "$out.check" > "$work/$t.diffoscope.txt" || true
      echo "g13: diffoscope report: $work/$t.diffoscope.txt" >&2
    fi
    if grep -q 'may not be deterministic' "$work/$t.B.log"; then
      echo "g13: $t is NOT reproducible" >&2
    else
      echo "g13: $t: build B failed before any comparison (see $work/$t.B.log)" >&2
    fi
    exit 1
  fi
  (cd "$out" && find . -type f -print0 | sort -z | xargs -0 sha256sum) \
    | sed "s|  \./|  $t/|" >> "$work/SHA256SUMS"
  echo "   $t: identical"
done
echo "== HEAD $head"
echo "== SHA256SUMS ($work/SHA256SUMS)"
cat "$work/SHA256SUMS"
