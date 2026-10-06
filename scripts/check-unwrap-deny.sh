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
      if grep -vE '^\s*(//.*)?$|^(pub )?mod [a-z_]+;$' "$f" | grep . > /dev/null; then
        echo "unwrap-deny: $f must hold module declarations only" >&2; fail=1
      fi ;;
    crates/mr-gui/src/ui.rs)
      if grep -vE '^\s*(//.*)?$|^slint::include_modules!\(\);$' "$f" | grep . > /dev/null; then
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
# A local allow (or expect) of either lint, or of a group holding them, would
# silently override the deny (R2 A-M9). The one form accepted is an outer
# attribute of a `mod` item whose attributes include #[cfg(test)]: test code
# only. An inner #![allow(...)] is never accepted. Scope: crates/*/src and
# build.rs (tests/ are test code throughout).
while IFS= read -r hit; do
  echo "unwrap-deny: $hit: a local allow of unwrap_used/expect_used outside a #[cfg(test)] module" >&2
  fail=1
done < <({ find crates/*/src -name '*.rs'; ls crates/*/build.rs 2> /dev/null; } | sort | while IFS= read -r f; do
  awk -v file="$f" '
  { line[++n] = $0 }
  function report(i) { print file ":" i ": " line[i] }
  function check(i,   j, k, cfg) {
    if (line[i] ~ /^[[:space:]]*#!/) { report(i); return }
    # The attribute block around line i, then the item it belongs to.
    cfg = 0
    for (j = i; j >= 1 && line[j] ~ /^[[:space:]]*#\[/; j--) if (line[j] ~ /#\[cfg\(test\)\]/) cfg = 1
    for (k = i; k <= n && line[k] ~ /^[[:space:]]*#\[/; k++) if (line[k] ~ /#\[cfg\(test\)\]/) cfg = 1
    if (!(cfg && line[k] ~ /^[[:space:]]*(pub(\([a-z]+\))? )?mod [A-Za-z0-9_]+[[:space:]]*\{/)) report(i)
  }
  END { for (i = 1; i <= n; i++) if (line[i] ~ /(allow|expect)\([^)]*clippy::(unwrap_used|expect_used|restriction)/) check(i) }
  ' "$f"
done)
[ "$fail" -eq 0 ] || exit 1
echo "unwrap-deny: static checks passed"
[ "${1:-}" = "--static-only" ] && exit 0

scratch="${CARGO_TARGET_DIR:-$root/target}/unwrap-plant"
plant() { # crate-relative file, crate name
  rm -rf "$scratch"
  mkdir -p "$scratch"
  git ls-files -z | xargs -0 -I{} cp --parents {} "$scratch"/
  printf '\npub fn __planted_unwrap() -> u8 {\n    Some(1u8).unwrap()\n}\n' >> "$scratch/$1"
  # --color never: the log is grepped below (CI sets CARGO_TERM_COLOR=always).
  if (cd "$scratch" && cargo clippy --locked --color never -p "$2" --lib -- -D warnings) > "$scratch.log" 2>&1; then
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
