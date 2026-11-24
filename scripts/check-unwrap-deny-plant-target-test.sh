#!/usr/bin/env bash
# Regression test for the CI link/clippy failure of run 42475984620: the planted
# trees of check-unwrap-deny.sh must build into their own target directory
# (<CARGO_TARGET_DIR>/unwrap-plant-target), never the shared one. Cargo hashes a
# path crate by its workspace-relative path, so a plant (a copy of the tree,
# possibly from another branch's CI run) built into the shared directory leaves
# artefacts that a later build of the real tree reuses as fresh.
# A stub `cargo` records each call's directory and CARGO_TARGET_DIR; the script
# is then checked: every planted call uses the plant target dir, and no
# unplanted control call is made in the real tree (CI speed-up B4: the CI clippy
# job covers the unplanted tree).
# usage: scripts/check-unwrap-deny-plant-target-test.sh
set -euo pipefail
root=$(git rev-parse --show-toplevel)
tmp=$(mktemp -d "${TMPDIR:-/var/tmp}/unwrap-plant-target-test.XXXXXX")
trap 'rm -r "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/shared"
cat > "$tmp/bin/cargo" <<'S'
#!/usr/bin/env bash
echo "$PWD|${CARGO_TARGET_DIR:-unset}" >> "$STUB_LOG"
case "$PWD" in
  */unwrap-plant) echo "error: used unwrap_used" ; exit 1 ;;
esac
exit 0
S
chmod +x "$tmp/bin/cargo"
export STUB_LOG="$tmp/calls.log"
(cd "$root" && PATH="$tmp/bin:$PATH" CARGO_TARGET_DIR="$tmp/shared" scripts/check-unwrap-deny.sh > "$tmp/out.log" 2>&1) \
  || { tail -n 20 "$tmp/out.log" >&2; echo "plant-target-test: the script failed under the stub" >&2; exit 1; }
fail=0
planted=$(grep -c '/unwrap-plant|' "$STUB_LOG" || true)
[ "$planted" -eq 3 ] || { echo "plant-target-test: expected 3 planted calls, saw $planted" >&2; fail=1; }
bad=$(grep '/unwrap-plant|' "$STUB_LOG" | grep -vc "|$tmp/shared/unwrap-plant-target\$" || true)
[ "$bad" -eq 0 ] || { echo "plant-target-test: $bad planted call(s) not in <shared>/unwrap-plant-target:" >&2; grep '/unwrap-plant|' "$STUB_LOG" >&2; fail=1; }
total=$(wc -l < "$STUB_LOG")
[ "$total" -eq 3 ] || { echo "plant-target-test: expected only the 3 planted calls, saw $total cargo calls (an unplanted control run?)" >&2; fail=1; }
[ "$fail" -eq 0 ] && echo "plant-target-test: passed"
exit "$fail"
