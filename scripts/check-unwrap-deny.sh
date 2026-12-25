#!/usr/bin/env bash
# Addendum G-5a / plan A0 (PLAN-R28-M7): clippy's unwrap_used and expect_used
# are denied in every hand-written module of mr-gui and in every GUI-free crate,
# never through a [workspace.lints] table mr-gui inherits, because the module
# `slint::include_modules!` generates emits `.unwrap()`.
#   1. Static: each hand-written mr-gui module (and build.rs, main.rs) starts with
#      the deny; lib.rs holds module declarations only; ui.rs holds only the
#      deny and the re-export of crates/mr-gui-ui (B1), whose lib.rs holds only
#      the include and whose build.rs carries the deny; each other crate's Cargo.toml denies
#      both lints. The root has no [workspace.lints].
#   2. Planted: in a scratch copy of the tree, an `unwrap()` added to a
#      hand-written mr-gui module, one added to refugium-view and one added to
#      refugium-node (plan lane D23), each fail clippy naming unwrap_used. There
#      is no unplanted control run: the CI clippy job covers the unplanted tree
#      (mr-gui-ui has its own lib check and allows lint groups on generated code).
# usage: scripts/check-unwrap-deny.sh [--static-only | --self-test]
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
# B1: the one crate holding the generated module: its lib.rs holds only the
# include, its build.rs carries the deny.
if grep -vE '^\s*(//.*)?$|^slint::include_modules!\(\);$|^#!\[allow\(clippy::all, clippy::pedantic, clippy::nursery, clippy::cargo\)\]$' crates/mr-gui-ui/src/lib.rs | grep . > /dev/null; then
  echo "unwrap-deny: crates/mr-gui-ui/src/lib.rs must hold only slint::include_modules!()" >&2; fail=1
fi
if ! grep -qE "$DENY_LINE" crates/mr-gui-ui/build.rs; then
  echo "unwrap-deny: crates/mr-gui-ui/build.rs lacks $DENY" >&2; fail=1
fi
for f in "${files[@]}"; do
  case "$f" in
    crates/mr-gui/src/lib.rs)
      if grep -vE '^\s*(//.*)?$|^(pub )?mod [a-z_]+;$' "$f" | grep . > /dev/null; then
        echo "unwrap-deny: $f must hold module declarations only" >&2; fail=1
      fi ;;
    crates/mr-gui/src/ui.rs)
      # B1: the generated module lives in crates/mr-gui-ui; ui.rs re-exports it
      # and carries the deny like any hand-written module.
      if ! grep -qE "$DENY_LINE" "$f"; then
        echo "unwrap-deny: $f lacks $DENY" >&2; fail=1
      fi
      if grep -vE '^\s*(//.*)?$|^#!\[deny\(clippy::unwrap_used, clippy::expect_used\)\]\s*$|^pub use mr_gui_ui::\*;$' "$f" | grep . > /dev/null; then
        echo "unwrap-deny: $f must hold only the deny and pub use mr_gui_ui::*;" >&2; fail=1
      fi ;;
    *)
      if ! grep -qE "$DENY_LINE" "$f"; then
        echo "unwrap-deny: $f lacks $DENY" >&2; fail=1
      fi ;;
  esac
done
for m in crates/*/Cargo.toml; do
  [ "$m" = crates/mr-gui/Cargo.toml ] && continue
  [ "$m" = crates/mr-gui-ui/Cargo.toml ] && continue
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
# build.rs (tests/ are test code throughout). An attribute is read whole, from
# its `#[` to its matching `]`, so rustfmt's multi-line forms are caught too
# (review GUI-M1-R3 M6); the self-test below plants each form.
# Known limits (review GUI-M1-R6): an attribute that starts mid-line AND
# spans lines (`g(); #[allow(` then `clippy::unwrap_used)]`) is caught by
# neither pass; rustfmt never writes that, so only hand-formatted macro bodies
# could. The attribute text inside a string or a comment is flagged: a loud
# false positive, fixed by rewording.
ALLOW_AWK='
  function depth(l,   o, c) { o = gsub(/\[/, "[", l); c = gsub(/\]/, "]", l); return o - c }
  { line[++n] = $0 }
  function report(i) { print file ":" as[i] ": " at[i] }
  function check(a,   j, k, x, cfg) {
    if (at[a] ~ /^[[:space:]]*#!/) { report(a); return }
    # The run of adjacent attributes around a, then the item it belongs to.
    j = a; while (j > 1 && ae[j - 1] + 1 == as[j]) j--
    k = a; while (k < na && ae[k] + 1 == as[k + 1]) k++
    cfg = 0
    for (x = j; x <= k; x++) if (at[x] ~ /^[[:space:]]*#\[cfg\(test\)\]/) cfg = 1
    if (!(cfg && line[ae[k] + 1] ~ /^[[:space:]]*(pub(\([a-z]+\))? )?mod [A-Za-z0-9_]+[[:space:]]*\{/)) report(a)
  }
  END {
    for (i = 1; i <= n; i++) {
      if (line[i] !~ /^[[:space:]]*#!?\[/) continue
      na++; as[na] = i; txt = line[i]; d = depth(line[i])
      while (d > 0 && i < n) { i++; txt = txt " " line[i]; d += depth(line[i]) }
      ae[na] = i; at[na] = txt
    }
    for (a = 1; a <= na; a++)
      if (at[a] ~ /(allow|expect)\([^)]*clippy::(unwrap_used|expect_used|restriction)/) check(a)
  }
'
# Second pass, the whole-line form this gate used before it read attributes
# whole: an allow/expect of either lint anywhere on a line, including after
# other code (`fn f(){ g(); #[allow(clippy::unwrap_used)] let x = 1; }`) or in
# an expression attribute. It reports a line the attribute scan did not (review
# GUI-M1-R5 M1); a line inside a #[cfg(test)] mod is the one thing it cannot
# tell, so it skips a line that starts the attribute (the first pass judged it).
# Comment-only lines are skipped: a doc example is not an attribute.
ALLOW_LINE_AWK='
  /^[[:space:]]*\/\// { next }
  /#!?\[[^]]*(allow|expect)\([^)]*clippy::(unwrap_used|expect_used|restriction)/ {
    if ($0 ~ /^[[:space:]]*#!?\[/) next
    print file ":" NR ": " $0
  }
'
scan_allows() {
  awk -v file="$1" "$ALLOW_AWK" "$1"
  awk -v file="$1" "$ALLOW_LINE_AWK" "$1"
}

self_test() { # each planted form must be flagged, each accepted form not
  local dir="${CARGO_TARGET_DIR:-$root/target}/unwrap-selftest" name got ok=0
  rm -rf "$dir"; mkdir -p "$dir"
  plant_case() { printf '%b' "$2" > "$dir/$1.rs"; }
  plant_case flag-single '#[allow(clippy::unwrap_used)]\nfn f() {}\n'
  plant_case flag-multi '#[allow(\n    clippy::unwrap_used,\n)]\nfn f() {}\n'
  plant_case flag-multi-expect '#[expect(\n    dead_code,\n    clippy::expect_used\n)]\nfn f() {}\n'
  plant_case flag-cfg-attr '#[cfg_attr(not(test), allow(\n    clippy::expect_used\n))]\nfn f() {}\n'
  plant_case flag-inner '#![allow(\n    clippy::unwrap_used,\n)]\n'
  plant_case flag-group '#[allow(clippy::restriction)]\nfn f() {}\n'
  plant_case flag-cfg-test-fn '#[cfg(test)]\n#[allow(clippy::unwrap_used)]\nfn f() {}\n'
  plant_case flag-mid-line 'fn f() { g(); #[allow(clippy::unwrap_used)] let x = 1; }\n'
  plant_case flag-expr-attr 'fn f() { foo(#[allow(clippy::expect_used)] x.expect("a")); }\n'
  plant_case ok-test-mod '#[cfg(test)]\n#[allow(\n    clippy::unwrap_used,\n    clippy::expect_used\n)]\nmod tests {\n}\n'
  plant_case ok-unrelated '#[allow(\n    dead_code\n)]\nfn f() {}\n'
  for f in "$dir"/*.rs; do
    name=$(basename "$f" .rs); got=$(scan_allows "$f")
    case "$name" in
      flag-*) [ -n "$got" ] || { echo "unwrap-deny self-test: $name was not flagged" >&2; ok=1; } ;;
      ok-*) [ -z "$got" ] || { echo "unwrap-deny self-test: $name was flagged: $got" >&2; ok=1; } ;;
    esac
  done
  rm -rf "$dir"
  return "$ok"
}
self_test || fail=1
[ "${1:-}" = "--self-test" ] && { [ "$fail" -eq 0 ] && echo "unwrap-deny: self-test passed"; exit "$fail"; }

while IFS= read -r hit; do
  echo "unwrap-deny: $hit: a local allow of unwrap_used/expect_used outside a #[cfg(test)] module" >&2
  fail=1
done < <({ find crates/*/src -name '*.rs'; ls crates/*/build.rs 2> /dev/null; } | sort | while IFS= read -r f; do
  scan_allows "$f"
done)
[ "$fail" -eq 0 ] || exit 1
echo "unwrap-deny: static checks passed"
[ "${1:-}" = "--static-only" ] && exit 0

scratch="${CARGO_TARGET_DIR:-$root/target}/unwrap-plant"
# The plants build into a target directory of their own: cargo hashes a path
# crate by its workspace-relative path, so a plant (a copy of the tree, maybe
# from another branch) built into the shared directory leaves artefacts that a
# later build of the real tree reuses as fresh (CI run 42475984620).
plant_target="${CARGO_TARGET_DIR:-$root/target}/unwrap-plant-target"
plant() { # crate-relative file, crate name
  rm -rf "$scratch"
  mkdir -p "$scratch"
  git ls-files -z | xargs -0 -I{} cp --parents {} "$scratch"/
  printf '\npub fn __planted_unwrap() -> u8 {\n    Some(1u8).unwrap()\n}\n' >> "$scratch/$1"
  # --color never: the log is grepped below (CI sets CARGO_TERM_COLOR=always).
  if (cd "$scratch" && CARGO_TARGET_DIR="$plant_target" cargo clippy --locked --color never -p "$2" --lib -- -D warnings) > "$scratch.log" 2>&1; then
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
plant crates/mr-gui-ui/build.rs mr-gui-ui
plant crates/refugium-view/src/app.rs refugium-view
plant crates/refugium-node/src/node.rs refugium-node
rm -rf "$scratch" "$scratch.log"
# No unplanted control run here (CI speed-up B4, Brian 2026-11-24): the CI
# clippy job checks the unplanted tree with --workspace --exclude mr-gui-ui
# --all-targets, then -p mr-gui-ui --lib, both with -- -D warnings.
# Each plant above must fail naming unwrap_used, so a
# plant that failed for another reason is still caught.
echo "unwrap-deny: every planted unwrap() fails clippy"
