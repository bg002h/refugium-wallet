#!/usr/bin/env bash
# Addendum G-13, the one-machine reproducibility gate (plan A0; P-6's interim
# while O-10 is open), as far as Nix 2.34 allows it. For each target, two
# builds from two clones of HEAD at different paths, each in its OWN CLEAN,
# EMPTY STORE (cache.nixos.org may substitute; everything else is built in both):
#
#   A. sandboxed: a chroot store `--store <dir>`, which Nix always builds in
#      its sandbox (2.34 `derivation-builder.cc`: a diverted store forces it).
#      Builder uid 1000 (Nix's sandbox uid), build dir /build, no
#      /etc/localtime (UTC).
#   B. unsandboxed: a user + mount namespace (`unshare -Urm`) in which an empty
#      directory is bind-mounted over /nix, seeded only with this Nix's own
#      closure, and used as a plain local store with `sandbox = false` and no
#      build users. The builder therefore runs as the namespace's root (uid 0),
#      in G13_BUILD_DIR (which sorts after /nix), and sees an /etc/localtime
#      bind-mounted to a different zone (Asia/Tokyo).
#
# Nix gives a builder a cleared environment, so `TZ=... nix build` never reaches
# it (REVIEW R1 I6); `impure-env` reaches fixed-output derivations only (2.34
# `derivation-builder.cc`). The zone therefore comes through /etc/localtime,
# which an unsandboxed builder reads. Each varied setting is ASSERTED from the
# builds' own logs: the flake's derivations print a `g13-probe:` line (uid,
# zone, build dir), and A's and B's must differ in all three.
#
# Then every output each store built itself (`ultimate` in `nix path-info`,
# i.e. not substituted) is compared by NAR hash: the vendor directory, every
# crate source and the final binary alike. Any difference, or a path built in
# one store and not the other, fails. Before the stores are wiped, a failure
# saves what is needed to diagnose it under <work>/diff/ (see save_evidence:
# per differing output, each store's file list with per-file sha256 and their
# diff; diffoscope's report too, when installed).
#
# Deviations from G-13's text (proposed addendum change in
# design/agent-reports/GUI-M1-shell-R1-fold.md): B is a fresh build in an empty
# store, not `nix build --rebuild` (which needs the outputs already valid in the
# same store, the opposite of "clean, empty"); and TZ is varied through
# /etc/localtime, not the TZ variable.
#
# Preconditions (checked; the script fails if one is missing):
#   - Nix with nix-command and flakes; `unshare -Urm` works (unprivileged user
#     namespaces; on Ubuntu 24.04+ AppArmor's
#     kernel.apparmor_restrict_unprivileged_userns can forbid them);
#   - G13_BUILD_DIR exists, is a directory the caller owns, is not
#     world-writable and sorts after /nix (default /var/lib/refugium-g13-build;
#     the admin creates it once, see README);
#   - a zoneinfo file for Asia/Tokyo (G13_ZONEINFO, default
#     /usr/share/zoneinfo/Asia/Tokyo) and an existing /etc/localtime;
#   - network access for substitution and for the flake's inputs; the private
#     mr-codec git dependency must already be in Nix's git cache (CI's
#     `scripts/ci-fetch.sh --nix` puts it there) or the caller's git
#     credentials must reach it.
# Neither store goes through the daemon, so trusted-users plays no part; a
# daemon that ignores a setting ("ignoring the client-specified setting") fails
# the run anyway.
#
# usage: scripts/g13-repro.sh [target ...]     (default: release-linux release-windows linux-nix-native)
# env:   G13_WORK       work dir (default: <repo>/target/g13). The stores are
#                       deleted on EVERY exit, a failed or stopped run too,
#                       unless G13_KEEP=1 (they are read-only trees that break
#                       the next checkout on a shared runner); the logs,
#                       SHA256SUMS and diff/ stay for the artifact upload.
#        G13_BUILD_DIR  B's build dir (default /var/lib/refugium-g13-build).
#        G13_ZONEINFO   the zone B's /etc/localtime shows (default Asia/Tokyo).
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
targets=("$@")
[ ${#targets[@]} -eq 0 ] && targets=(release-linux release-windows linux-nix-native)
work=${G13_WORK:-$root/target/g13}
bd=${G13_BUILD_DIR:-/var/lib/refugium-g13-build}
zone=${G13_ZONEINFO:-/usr/share/zoneinfo/Asia/Tokyo}

die() { echo "g13: $*" >&2; exit 2; }

# ---- preconditions -------------------------------------------------------------
command -v nix > /dev/null || die "nix is not on PATH"
nix --extra-experimental-features 'nix-command flakes' --version > /dev/null \
  || die "this nix does not run with nix-command and flakes"
NIX=(nix --extra-experimental-features 'nix-command flakes')
# The host preconditions are all checked before failing, so that one admin
# round on a runner can fix every missing one.
missing=()
unshare -Urm true 2> /dev/null \
  || missing+=("unshare -Urm fails: unprivileged user namespaces are disabled (see kernel.apparmor_restrict_unprivileged_userns / user.max_user_namespaces)")
if ! [[ "$bd" > "/nix" ]]; then
  missing+=("G13_BUILD_DIR=$bd must sort after /nix")
elif ! [ -d "$bd" ]; then
  missing+=("G13_BUILD_DIR=$bd does not exist; an admin creates it once, owned by the CI user, mode 0755")
elif ! [ -O "$bd" ]; then
  missing+=("G13_BUILD_DIR=$bd is not owned by $(id -un)")
elif [ -n "$(find "$bd" -maxdepth 0 -perm -0002)" ]; then
  missing+=("G13_BUILD_DIR=$bd is world-writable; Nix refuses it")
fi
[ -f "$zone" ] || missing+=("no zoneinfo file $zone (set G13_ZONEINFO)")
[ -e /etc/localtime ] || missing+=("/etc/localtime does not exist, so B's zone cannot be varied")
if [ ${#missing[@]} -gt 0 ]; then
  for m in "${missing[@]}"; do echo "g13: $m" >&2; done
  exit 2
fi
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  die "the tree has uncommitted changes; commit first (both builds use clones of HEAD)"
fi

nixbin=$(readlink -f "$(command -v nix)")
nixpkg=${nixbin%/bin/nix}
[ -x "$nixpkg/bin/nix-store" ] || die "cannot find nix-store next to $nixbin"

# ---- set up ---------------------------------------------------------------------
wipe() {
  [ -e "$1" ] || return 0
  chmod -R u+w "$1" 2> /dev/null || true
  rm -rf "$1"
}
wipe "$work"
mkdir -p "$work"
head=$(git rev-parse HEAD)
ca="$work/checkout-a"
cb="$work/other/deeper/path/checkout-b"
for c in "$ca" "$cb"; do
  git clone --quiet --no-local "$root" "$c"
  git -C "$c" -c advice.detachedHead=false checkout --quiet "$head"
done

storeA="$work/store-a"
rootB="$work/store-b"   # bind-mounted over /nix inside B's namespace
# Store trees are read-only (0555 dirs): left behind by a failed or stopped
# run, they make the next checkout's clean fail. Wipe them on any exit; the
# logs, SHA256SUMS and diff/ stay for the artifact upload. errexit applies
# inside an EXIT trap, so it is switched off here: every wipe is attempted and
# the script's own exit status is the one it leaves with (review GUI-M1-R4 M4).
cleanup() {
  local rc=$?
  set +e
  if [ "${G13_KEEP:-0}" != 1 ]; then
    wipe "$storeA"
    wipe "$rootB"
  fi
  exit "$rc"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -p "$storeA" "$rootB/nix/store" "$rootB/nix/var/nix"
# B's store holds this Nix and its closure only, registered from the host store.
mapfile -t nixclosure < <(nix-store -qR "$nixpkg")
cp -a "${nixclosure[@]}" "$rootB/nix/store/"
nix-store --dump-db "${nixclosure[@]}" > "$work/nix-closure.db"

# Runs "$@" inside B's namespace: /nix is B's store, /etc/localtime is $zone.
in_b() {
  unshare -Urm --propagation private bash -c '
    set -euo pipefail
    mount --bind "$G13_ROOTB" /nix
    mount --bind "$G13_ZONE" "$(readlink -f /etc/localtime)"
    # No build users: only the caller'"'"'s own uid and gid exist in here.
    export NIX_CONFIG="build-users-group =
sandbox = false"
    exec "$@"' g13-b "$@"
}
export G13_ROOTB="$rootB/nix" G13_ZONE="$zone"
in_b "$nixpkg/bin/nix-store" --load-db < "$work/nix-closure.db"

B_OPTS=(--store local --option sandbox false --option build-users-group ''
        --option build-dir "$bd" --option substituters https://cache.nixos.org/)
A_OPTS=(--store "$storeA" --option sandbox true --option substituters https://cache.nixos.org/)

# The probe line the flake prints from each locally built Refugium derivation.
probe_of() { # log -> distinct probe lines
  grep -o 'g13-probe: .*' "$1" | sort -u
}
check_log() { # log name
  if grep -q 'ignoring the client-specified setting\|ignoring untrusted' "$1"; then
    grep 'ignoring' "$1" >&2
    echo "g13: $2: Nix ignored a requested setting; the build did not run as specified" >&2
    exit 1
  fi
}

# Every path a store built itself (not substituted, not a .drv), with its NAR hash.
built_paths() { # nix args...
  "$@" path-info --all --json 2> /dev/null | python3 -c '
import json, sys
d = json.load(sys.stdin)
items = d.items() if isinstance(d, dict) else ((e["path"], e) for e in d)
for p, e in sorted(items):
    if e and e.get("ultimate") and not p.endswith(".drv"):
        print(p, e["narHash"])'
}

# What is needed to diagnose a non-reproducible output, saved before the stores
# are wiped: for each differing path, each store's file list with per-file
# sha256 (symlinks as their targets) and the diff of the two. Best effort: it
# never changes the failure's exit status.
save_evidence() { # built.diff
  local dir="$work/diff" p n side root
  mkdir -p "$dir"
  while read -r p; do
    n=$(basename "$p")
    for side in A B; do
      if [ "$side" = A ]; then root=$storeA; else root=$rootB; fi
      [ -e "$root$p" ] || { echo "(absent from store $side)" > "$dir/$n.$side.files"; continue; }
      {
        (cd "$root$p" 2> /dev/null && find . -type f -print0 | sort -z | xargs -0 -r sha256sum)
        (cd "$root$p" 2> /dev/null && find . -type l -printf 'symlink %p -> %l\n' | sort)
        # A path that is itself one file.
        [ -f "$root$p" ] && sha256sum "$root$p"
      } > "$dir/$n.$side.files" 2>&1 || true
    done
    diff -u "$dir/$n.A.files" "$dir/$n.B.files" > "$dir/$n.files.diff" 2>&1 || true
    echo "g13: evidence for $n: $dir/$n.files.diff" >&2
  done < <(grep '^[-+]/nix' "$1" | cut -c2- | awk '{print $1}' | sort -u)
}

: > "$work/SHA256SUMS"
for t in "${targets[@]}"; do
  da=$(cd "$ca" && "${NIX[@]}" eval --raw ".#packages.x86_64-linux.$t.drvPath")
  db=$(cd "$cb" && "${NIX[@]}" eval --raw ".#packages.x86_64-linux.$t.drvPath")
  [ "$da" = "$db" ] || { echo "g13: $t: .drv differs between checkouts: $da vs $db" >&2; exit 1; }

  echo "== $t: A (clean store $storeA, sandboxed, $ca)"
  outA=$(cd "$ca" && "${NIX[@]}" build -L --no-link --print-out-paths "${A_OPTS[@]}" ".#$t" \
         2> "$work/$t.A.log" | tail -n1) || { tail -n 40 "$work/$t.A.log" >&2; exit 1; }
  check_log "$work/$t.A.log" "$t A"

  echo "== $t: B (clean store, unsandboxed, uid 0, $cb, build dir $bd, zone $(basename "$zone"))"
  outB=$(cd "$cb" && in_b "$nixpkg/bin/nix" --extra-experimental-features 'nix-command flakes' \
         build -L --no-link --print-out-paths "${B_OPTS[@]}" ".#$t" \
         2> "$work/$t.B.log" | tail -n1) || { tail -n 40 "$work/$t.B.log" >&2; exit 1; }
  check_log "$work/$t.B.log" "$t B"
  [ "$outA" = "$outB" ] || { echo "g13: $t: output paths differ: $outA vs $outB" >&2; exit 1; }

  # The variations really happened.
  pa=$(probe_of "$work/$t.A.log"); pb=$(probe_of "$work/$t.B.log")
  echo "   A: ${pa:-<no probe>}"; echo "   B: ${pb:-<no probe>}"
  [ -n "$pa" ] && [ -n "$pb" ] || { echo "g13: $t: no g13-probe line in a build log (was the top derivation substituted?)" >&2; exit 1; }
  for field in uid tz dir; do
    va=$(sed -n "s/.*\b$field=\([^ ]*\).*/\1/p" <<< "$pa" | sort -u)
    vb=$(sed -n "s/.*\b$field=\([^ ]*\).*/\1/p" <<< "$pb" | sort -u)
    if [ -z "$va" ] || [ "$va" = "$vb" ]; then
      echo "g13: $t: $field did not differ between A ($va) and B ($vb)" >&2; exit 1
    fi
  done
  grep -q "dir=$bd/" <<< "$pb" || { echo "g13: $t: B did not build under $bd" >&2; exit 1; }
done

# ---- compare every locally built output ----------------------------------------
built_paths "${NIX[@]}" --store "$storeA" > "$work/built.A"
(cd "$cb" && built_paths in_b "$nixpkg/bin/nix" --extra-experimental-features 'nix-command flakes' --store local) \
  > "$work/built.B"
echo "== built locally: A $(wc -l < "$work/built.A") paths, B $(wc -l < "$work/built.B") paths"
[ -s "$work/built.A" ] || { echo "g13: store A built nothing" >&2; exit 1; }
if ! diff -u "$work/built.A" "$work/built.B" > "$work/built.diff"; then
  cat "$work/built.diff" >&2
  save_evidence "$work/built.diff" || true
  if command -v diffoscope > /dev/null; then
    while read -r p; do
      n=$(basename "$p")
      diffoscope "$storeA$p" "$rootB$p" > "$work/diffoscope.$n.txt" 2>&1 || true
      echo "g13: diffoscope report: $work/diffoscope.$n.txt" >&2
    done < <(grep '^[-+]/nix' "$work/built.diff" | cut -c2- | awk '{print $1}' | sort -u)
  fi
  echo "g13: NOT reproducible: the locally built outputs above differ between the two clean stores" >&2
  exit 1
fi

for t in "${targets[@]}"; do
  out=$(cd "$ca" && "${NIX[@]}" eval --raw ".#packages.x86_64-linux.$t.outPath")
  (cd "$storeA$out" && find . -type f -print0 | sort -z | xargs -0 sha256sum) \
    | sed "s|  \./|  $t/|" >> "$work/SHA256SUMS"
done
# G-8 on the shipped Linux binaries, which release-linux packs.
for t in "${targets[@]}"; do
  case $t in
    linux-portable | sitting-portable) portable=("$t") ;;
    release-linux) portable=(linux-portable sitting-portable) ;;
    *) continue ;;
  esac
  for p in "${portable[@]}"; do
    out=$(cd "$ca" && "${NIX[@]}" eval --raw ".#packages.x86_64-linux.$p.outPath")
    for bin in "$storeA$out"/bin/*; do bash "$root/scripts/g8-portable-check.sh" "$bin"; done
  done
done
echo "== HEAD $head: identical in both clean stores"
echo "== SHA256SUMS ($work/SHA256SUMS)"
cat "$work/SHA256SUMS"
# The stores are wiped by the EXIT trap (unless G13_KEEP=1).
