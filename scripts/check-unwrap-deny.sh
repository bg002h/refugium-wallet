#!/usr/bin/env bash
# Addendum G-5a / plan A0 (PLAN-R28-M7): clippy's unwrap_used and expect_used
# are denied in every hand-written module of mr-gui and in every GUI-free crate,
# never through a [workspace.lints] table mr-gui inherits, because the module
# `slint::include_modules!` generates emits `.unwrap()`.
#   1. Static: each hand-written mr-gui module (and build.rs, main.rs) starts with
#      the deny; lib.rs holds module declarations only; ui.rs holds only the
#      include; each other crate's Cargo.toml denies both lints; the root has no
#      [workspace.lints].
#   2. Planted: in a scratch copy of the tree, an `unwrap()` added to a
#      hand-written mr-gui module, and one added to refugium-view, each fail
#      clippy, while the unplanted tree (generated module included) passes.
# usage: scripts/check-unwrap-deny.sh [--static-only]
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"
DENY='#![deny(clippy::unwrap_used, clippy::expect_used)]'
# The deny as a line of its own (not in a comment or a string).
DENY_LINE='^#!\[deny\(clippy::unwrap_used, clippy::expect_used\)\]\s*$'
fail=0

if grep -q '^\[workspace\.lints' Cargo.toml; then
  echo "unwrap-deny: the root Cargo.toml has a [workspace.lints] table" >&2; fail=1
fi
# Every .rs file under src/, nested modules included (a child module file
# carries its own deny too: stricter than relying on the parent's), and build.rs.
mapfile -t files < <(find crates/mr-gui/src -name '*.rs' | sort; echo crates/mr-gui/build.rs)
for f in "${files[@]}"; do
  case "$f" in
    crates/mr-gui/src/lib.rs)
      if grep -vE '^\s*(//.*)?$|^(pub )?mod [a-z_]+;$' "$f" | grep -q .; then
        echo "unwrap-deny: $f must hold module declarations only" >&2; fail=1
      fi ;;
    crates/mr-gui/src/ui.rs)
      if grep -vE '^\s*(//.*)?$|^slint::include_modules!\(\);$' "$f" | grep -q .; then
        echo "unwrap-deny: $f must hold only slint::include_modules!()" >&2; fail=1
      fi ;;
    *)
      if ! grep -qE "$DENY_LINE" "$f"; then
        echo "unwrap-deny: $f lacks $DENY" >&2; fail=1
      fi ;;
  esac
done
for m in crates/*/Cargo.toml; do
  [ "$m" = crates/mr-gui/Cargo.toml ] && continue
  for lint in unwrap_used expect_used; do
    if ! grep -qE "^$lint = \"deny\"" "$m"; then
      echo "unwrap-deny: $m does not deny clippy::$lint" >&2; fail=1
    fi
  done
done
[ "$fail" -eq 0 ] || exit 1
echo "unwrap-deny: static checks passed"
[ "${1:-}" = "--static-only" ] && exit 0

scratch="${CARGO_TARGET_DIR:-$root/target}/unwrap-plant"
plant() { # crate-relative file, crate name
  rm -rf "$scratch"
  mkdir -p "$scratch"
  git ls-files -z | xargs -0 -I{} cp --parents {} "$scratch"/
  printf '\npub fn __planted_unwrap() -> u8 {\n    Some(1u8).unwrap()\n}\n' >> "$scratch/$1"
  if (cd "$scratch" && cargo clippy --locked -p "$2" --lib -- -D warnings) > "$scratch.log" 2>&1; then
    echo "unwrap-deny: a planted unwrap() in $1 PASSED clippy" >&2
    exit 1
  fi
  if ! grep -q 'clippy::unwrap_used\|unwrap_used' "$scratch.log"; then
    tail -n 30 "$scratch.log" >&2
    echo "unwrap-deny: clippy failed on $1, but not for unwrap_used" >&2
    exit 1
  fi
  echo "unwrap-deny: a planted unwrap() in $1 fails clippy"
}
plant crates/mr-gui/src/shell.rs mr-gui
plant crates/refugium-view/src/app.rs refugium-view
rm -rf "$scratch" "$scratch.log"
cargo clippy --locked -p mr-gui --lib -- -D warnings > /dev/null 2>&1 \
  || { echo "unwrap-deny: the unplanted tree fails clippy" >&2; exit 1; }
echo "unwrap-deny: the unplanted tree, generated Slint module included, passes"
