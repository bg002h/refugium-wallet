#!/usr/bin/env bash
# sec-rw-sl-dialog-pw-fix-gate.sh: the gate of the FIX document for unit sec-rw-sl-dialog-pw (secret rows
# saveload-plaintext-not-zeroized and k-saveload-plaintext: the Save and Open dialogs' typed
# passwords and the save layer's draft bytes are wiped when emptied or dropped; small-fix track).
#
# Modes:
#   red     BASE plus the FIX's row block (no production block): the nine rows run as printed in
#           FIX section 6 and all nine fail ("9 tests run: 0 passed, 9 failed"), each for its
#           stated reason
#   proof   BASE plus every block (the FIX built as written): the nine rows pass; each of five
#           planted mutants makes its row fail (PNFKD: Password::new collects the NFKD form
#           without sizing it first; PCLEAR: T5 empties Password with clear(); PDEREF: a typed
#           password replaces the old one through the Zeroizing deref; PGROW: records_bytes
#           grows from an empty Vec; PTRIED: the failed save's tried draft is a plain Vec<u8>); then cargo fmt --check, clippy -D warnings on the
#           workspace (Linux target) and refugium-view's whole nextest suite on that tree
#   all     red then proof
#
# Environment:
#   FIX   the FIX document (required; its ```diff fix-<D|R>-<key> blocks are extracted in
#         document order: D production, R rows)
#   BASE  the commit the trees start from (default: 4656cd307aa5ce7cd738b40ad82907b56330512e)
#   OUT   the output dir (default: a new dir under /scratch/cache)
#   JOBS  nextest build and run jobs (default: 2; the host is RAM-bound)
# Each tree builds in its own target/ (never a shared CARGO_TARGET_DIR). Checks `cargo --version`
# against the 1.92.0 pin.
#
# It does NOT cover: the windows job (MinGW nextest, doc tests, clippy for
# x86_64-pc-windows-gnu), the xvfb job, the regtest job, the G-13 workflow, mr-gui's and the
# other crates' nextest suites (CI on the head: no code outside refugium-view's saveload module
# changes, and mr-gui calls only signatures this FIX keeps), the deny/codec/unwrap-deny jobs, the
# spec and FOLLOWUPS prose (applied by hand in the GREEN commit), and the residue FIX section 8
# leaves open (zxcvbn, the Create and Restore models, Slint).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
unset CARGO_TARGET_DIR
mode=${1:-all}
[ -n "${FIX:-}" ] || { echo "FAIL environment variable FIX not set"; exit 2; }
FIX=$(realpath "$FIX")
BASE=${BASE:-4656cd307aa5ce7cd738b40ad82907b56330512e}
JOBS=${JOBS:-2}
out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/sec-rw-sl-dialog-pw-fix-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
fails=0
bad() { echo "FAIL $*"; echo "FAIL $*" >> "$out/fail-lines.txt"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

cargo --version | grep -q '^cargo 1\.92\.0 ' && good "pin: $(cargo --version)" || bad "pin: $(cargo --version) is not 1.92.0"
base_sha=$(git rev-parse "$BASE^{commit}") || { echo "FAIL BASE $BASE"; exit 2; }
echo "base: $base_sha"

# Extract the blocks in document order: $out/blocks/NN-<kind>-<key>.diff
extract() {
  rm -f "$out"/blocks/*.diff 2>/dev/null; mkdir -p "$out/blocks"
  awk -v dir="$out/blocks" '
    /^```diff fix-[DR]-[a-z0-9]+$/ { n++; split($2, a, "-"); f = sprintf("%s/%02d-%s-%s.diff", dir, n, a[2], a[3]); inb = 1; next }
    inb && /^```$/ { inb = 0; close(f); next }
    inb { print > f }' "$FIX"
  local c; c=$(ls "$out"/blocks/*.diff 2>/dev/null | wc -l)
  [ "$c" = 2 ] && good "extracted $c blocks" || bad "extracted $c blocks from $FIX, want 2"
}

# A git tree at $1 from BASE plus the blocks whose kind is in $2 ("R" or "DR").
tree() {
  local dir=$1 kinds=$2 f
  [ ! -e "$dir" ] || { echo "FAIL tree $dir exists (give a fresh OUT)"; exit 2; }
  mkdir -p "$dir"
  git archive "$base_sha" | tar -x -C "$dir"
  find "$dir" -type f -exec touch {} +
  ( cd "$dir" && git init -q -b main . && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m base )
  for f in "$out"/blocks/*.diff; do
    case "$(basename "$f" | cut -d- -f2)" in [$kinds]) ;; *) continue ;; esac
    ( cd "$dir" && git apply --recount "$f" ) && good "applied $(basename "$f") to $(basename "$dir")" \
      || bad "block $(basename "$f") does not apply to $(basename "$dir")"
  done
  ( cd "$dir" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m blocks )
}

has() { local l=$1 s; shift; for s in "$@"; do grep -qF -- "$s" "$out/$l.txt" || return 1; done; }
expect_fail() { # <label> <log> <fixed string>...
  local label=$1 log=$2; shift 2
  if [ "$rc" -ne 0 ] && has "$log" "$@"; then good "$label: fails ($*)"
  else bad "$label: expected a failure showing: $* (rc $rc, see $out/$log.txt)"; fi
}
expect_pass() { # <label> <log> <fixed string>...
  local label=$1 log=$2; shift 2
  if [ "$rc" -eq 0 ] && has "$log" "$@"; then good "$label: $*"
  else bad "$label: expected rc 0 and: $* (rc $rc, see $out/$log.txt)"; fi
}
plant() { # <tree> <file> <sed program>: the gate checks that it changed the file
  ( cd "$1" && sed -i "$3" "$2" && ! git diff --quiet -- "$2" ) || bad "plant did not change $2"
}
unplant() { ( cd "$1" && git checkout -q -- . ); }

MODEL=crates/refugium-view/src/saveload/model.rs
FORMAT=crates/refugium-view/src/saveload/format.rs
PNFKD='s/^        normalized\.extend(text\.nfkd());$/        normalized = text.nfkd().collect();/'
PCLEAR='s/^            self\.password\.zeroize();$/            self.password.clear();/'
PDEREF='s/self\.password = Zeroizing::new(text\.to_owned());/*self.password = text.to_owned();/'
PTRIED='s/tried: Option<Zeroizing<Vec<u8>>>,/tried: Option<Vec<u8>>,/; s/self\.tried\.as_deref()\.map(Vec::as_slice)/self.tried.as_deref()/; s/self\.tried = Some(draft);/self.tried = Some(draft.to_vec());/'
PGROW='s/^    let mut out = Zeroizing::new(Vec::with_capacity(kept().map(|r| 6 + r\.data\.len()).sum()));$/    let mut out = Zeroizing::new(Vec::new());/'
ROWS='test(/slpw_|sldraft_/)'
# The rows as printed in FIX section 6.
run() { # <tree> <log>
  ( cd "$1" && cargo nextest run --locked --build-jobs "$JOBS" -j "$JOBS" -p refugium-view --lib \
      --test save_residue --no-fail-fast -E "$ROWS" ) > "$out/$2.txt" 2>&1
}
row_fails() { # <label> <log> <row>
  if grep -qE "FAIL .*[ :]$3\$" "$out/$2.txt"; then good "$1: $3 fails"; else bad "$1: $3 should fail (see $out/$2.txt)"; fi
}
row_passes() { # <label> <log> <row>
  if grep -qE "PASS .*[ :]$3\$" "$out/$2.txt"; then good "$1: $3 passes"; else bad "$1: $3 should pass (see $out/$2.txt)"; fi
}
ALL="slpw_save_dialog_frees_no_password slpw_open_dialog_frees_no_password slpw_password_new_frees_no_copy
 slpw_first_save_and_open_free_no_password slpw_save_mismatch_wipes_in_place slpw_open_t13_wipes_in_place
 sldraft_create_session_drop_frees_no_draft sldraft_restore_records_bytes_frees_no_copy sldraft_later_saves_free_no_draft"

part_red() {
  echo "== red: BASE + the row block (no production block)"
  local t="$out/red" r; tree "$t" R
  run "$t" red; rc=$?
  expect_fail "RED" red '9 tests run: 0 passed, 9 failed' \
    "blocks freed holding the Save dialog's password" "blocks freed holding the Open dialog's password" \
    'blocks freed holding the password while it was normalized' 'blocks freed holding the password: first save' \
    "Password's block" 'blocks freed holding the draft when the session drops' "blocks freed holding a plate's text" \
    'blocks freed holding the draft: the later saves, the session drop'
  for r in $ALL; do row_fails RED red "$r"; done
}

part_proof() {
  echo "== proof: BASE + every block (the FIX as written)"
  local t="$out/proof" r; tree "$t" DR
  run "$t" green; rc=$?
  expect_pass "GREEN" green '9 tests run: 9 passed'
  for r in $ALL; do row_passes GREEN green "$r"; done
  echo "== proof: plants"
  plant "$t" "$FORMAT" "$PNFKD"; run "$t" pnfkd; rc=$?
  expect_fail PNFKD pnfkd 'blocks freed holding the password while it was normalized'
  row_fails PNFKD pnfkd slpw_password_new_frees_no_copy; unplant "$t"
  plant "$t" "$MODEL" "$PCLEAR"; run "$t" pclear; rc=$?
  expect_fail PCLEAR pclear "Password's block"
  row_fails PCLEAR pclear slpw_save_mismatch_wipes_in_place; unplant "$t"
  plant "$t" "$MODEL" "$PDEREF"; run "$t" pderef; rc=$?
  expect_fail PDEREF pderef "blocks freed holding the Save dialog's password"
  row_fails PDEREF pderef slpw_save_dialog_frees_no_password
  row_fails PDEREF pderef slpw_open_dialog_frees_no_password; unplant "$t"
  plant "$t" "$MODEL" "$PGROW"; run "$t" pgrow; rc=$?
  expect_fail PGROW pgrow "blocks freed holding a plate's text"
  row_fails PGROW pgrow sldraft_restore_records_bytes_frees_no_copy; unplant "$t"
  plant "$t" "$MODEL" "$PTRIED"; run "$t" ptried; rc=$?
  expect_fail PTRIED ptried 'blocks freed holding the draft: the later saves'
  row_fails PTRIED ptried sldraft_later_saves_free_no_draft; unplant "$t"
  echo "== proof: CI jobs on the tree (Linux)"
  ( cd "$t" && cargo fmt --all --check ) > "$out/fmt.txt" 2>&1; rc=$?
  [ "$rc" -eq 0 ] && good "cargo fmt --check" || bad "cargo fmt --check (see $out/fmt.txt)"
  ( cd "$t" && cargo clippy --locked --workspace --all-targets -j "$JOBS" -- -D warnings ) > "$out/clippy.txt" 2>&1; rc=$?
  [ "$rc" -eq 0 ] && good "clippy -D warnings" || bad "clippy -D warnings (see $out/clippy.txt)"
  ( cd "$t" && cargo nextest run --locked --build-jobs "$JOBS" -j "$JOBS" -p refugium-view --all-targets \
      --no-fail-fast ) > "$out/view.txt" 2>&1; rc=$?
  if [ "$rc" -eq 0 ]; then good "refugium-view nextest: $(grep -E '^ +Summary' "$out/view.txt" | tail -1)"
  else bad "refugium-view nextest (see $out/view.txt)"; fi
}

extract
case "$mode" in
  red) part_red ;;
  proof) part_proof ;;
  all) part_red; part_proof ;;
  *) echo "usage: FIX=<doc> $0 [red|proof|all]"; exit 2 ;;
esac
echo "fails: $fails"
[ "$fails" -eq 0 ]
