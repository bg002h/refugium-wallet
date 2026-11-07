#!/usr/bin/env bash
# s4-close-fix-gate.sh: the gate of the S4 close FIX document (small-fix track).
#
# Modes:
#   red         every RED row as printed, against BASE (main) plus the FIX's row and test blocks
#               (no production block): each must fail for its stated reason
#   proof       BASE plus every block (the FIX built as written): each row passes, each planted
#               mutant makes its row fail (the I-1 row with start_mint's set_now line deleted;
#               item 8's Save step put back to the literal 5 (PI8) or set to 6 (PG5)),
#               the grep rows read GREEN, then the full CI suite on that tree
#   self-test   the gate going RED on a broken row: the I-1 row without its made-jobs assertion,
#               so the start_mint plant survives and the gate must print FAIL
#   all         red then proof
#
# Environment:
#   FIX      the FIX document (required; its ```diff fix-<D|T|R>-<item> blocks are extracted in
#            document order: D production, T tests that change, R new rows)
#   BASE     the commit the trees start from (default: origin/main)
#   TARGET   the shared cargo target dir (default: /scratch/cache/s4-close-fix-target)
#   OUT      the output dir (default: a new dir under /scratch/cache)
# Needs the `nix develop .#` devShell (cargo-deny, MinGW-w64, and the toolchain that links mr-gui's
# tests). It checks `cargo --version` against the 1.92.0 pin.
#
# It does NOT cover: the xvfb, regtest, Windows and G-13 jobs (CI on the head); create_round.rs's
# third clock read (run_mint's clock argument, :619 on main), which no row reaches; whether the
# spoken names read well to a screen-reader user (wording review); layout and styling; the
# action bar's other primaries (Guided steps 1-4, Build my own steps 1-4: only the Save step and
# Build my own's Mint are rowed); the c11 WORDING_REVIEW entries (mnemonic-refugium, done at
# landing); the FOLLOWUPS closure and new-entry texts (prose; the build applies them by hand);
# the spec delta prose.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
# Outside the devShell, rustup's cargo comes first. Inside it, the devShell's own 1.92.0 cargo stays
# first (rustup's cargo there links mr-gui test binaries that cannot load libfontconfig).
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-all}
[ -n "${FIX:-}" ] || { echo "FAIL environment variable FIX not set"; exit 2; }
FIX=$(realpath "$FIX")
BASE=${BASE:-origin/main}
export CARGO_TARGET_DIR=${TARGET:-/scratch/cache/s4-close-fix-target}
out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/s4-close-fix-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

cargo --version | grep -q '^cargo 1\.92\.0 ' && good "pin: $(cargo --version)" || bad "pin: $(cargo --version) is not 1.92.0"
base_sha=$(git rev-parse "$BASE") || { echo "FAIL BASE $BASE"; exit 2; }
echo "base: $base_sha"

# Extract the blocks in document order: $out/blocks/NN-<kind>-<item>.diff
extract() {
  rm -f "$out"/blocks/*.diff 2>/dev/null; mkdir -p "$out/blocks"
  awk -v dir="$out/blocks" '
    /^```diff fix-[DTR]-[a-z0-9]+$/ { n++; split($2, a, "-"); f = sprintf("%s/%02d-%s-%s.diff", dir, n, a[2], a[3]); inb = 1; next }
    inb && /^```$/ { inb = 0; close(f); next }
    inb { print > f }' "$FIX"
  local c; c=$(ls "$out"/blocks/*.diff 2>/dev/null | wc -l)
  [ "$c" -gt 0 ] && good "extracted $c blocks" || bad "no blocks in $FIX"
}

# A git tree at $1 from BASE plus the blocks whose kind is in $2 (e.g. "TR" or "DTR").
tree() {
  local dir=$1 kinds=$2 f
  rm -rf "$dir"; mkdir -p "$dir"
  git archive "$base_sha" | tar -x -C "$dir"
  ( cd "$dir" && git init -q -b main . && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m base )
  for f in "$out"/blocks/*.diff; do
    case "$(basename "$f" | cut -d- -f2)" in [$kinds]) ;; *) continue ;; esac
    ( cd "$dir" && git apply --recount "$f" ) && good "applied $(basename "$f") to $(basename "$dir")" \
      || bad "block $(basename "$f") does not apply to $(basename "$dir")"
  done
  # Commit the blocks, so that unplant's checkout restores the tree with them.
  ( cd "$dir" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m blocks )
}

# nt <tree> <log> <crate> <test binary> <names...>: one nextest run of the named tests.
nt() {
  local dir=$1 log=$2 crate=$3 bin=$4 e="" n; shift 4
  for n in "$@"; do e="${e:+$e | }test(=$n)"; done
  ( cd "$dir" && cargo nextest run --locked -p "$crate" --test "$bin" -E "$e" --no-fail-fast ${NTCONF:+--config-file "$NTCONF"} ) > "$out/$log.txt" 2>&1
}
# expect_fail <label> <log> <pattern>: the run failed and its log shows the stated reason.
expect_fail() {
  if [ "$rc" -ne 0 ] && grep -qF -- "$3" "$out/$2.txt"; then good "$1: fails ($3)"
  else bad "$1: expected a failure showing '$3' (rc $rc, see $out/$2.txt)"; fi
}
expect_pass() {
  if [ "$rc" -eq 0 ] && grep -Eq "tests? run: $3 passed" "$out/$2.txt"; then good "$1: $3 passed"
  else bad "$1: expected $3 passing (rc $rc, see $out/$2.txt)"; fi
}
# plant <tree> <file> <sed program>: edit one file; the gate checks that it changed.
plant() {
  ( cd "$1" && sed -i "$3" "$2" && ! git diff --quiet -- "$2" ) || bad "plant did not change $2"
}
unplant() { ( cd "$1" && git checkout -q -- . ); }

P584='/^fn start_mint(/,/^}/{/model\.set_now(/d}'
P1543='/^fn refresh(/,/^}/{/ctl\.model\.set_now(/d}'
PM2='s/let lo = if secondary { today + 457 }/let lo = if secondary { today - 457 }/'
PS26='s/\.find(|n| !self\.refuges/.find(|n| self.refuges/'
PI8='s/m\.current_step() == save_step/m.current_step() == 5/'
PG5='s/m\.current_step() == save_step/m.current_step() == 6/'
GUI_ROUND=(mr-gui create_round_behaviour)
GUI_MENU=(mr-gui create_menu_behaviour)
VIEW_MENU=(refugium-view create_menu)

timeout_conf() {
  NTCONF="$out/nextest-timeout.toml"
  printf '[profile.default]\nslow-timeout = { period = "30s", terminate-after = 2 }\n' > "$NTCONF"
}

part_red() {
  echo "== red: BASE + row and test blocks (no production block)"
  local t="$out/red"; tree "$t" TR
  nt "$t" red-i1 "${GUI_ROUND[@]}" s4c_mint_reads_the_clock; rc=$?
  expect_fail "RED i1 s4c_mint_reads_the_clock" red-i1 'no method named `set_clock` found'
  nt "$t" red-c15 "${GUI_ROUND[@]}" s4c_redraw_reads_the_clock; rc=$?
  expect_fail "RED c15 s4c_redraw_reads_the_clock" red-c15 'no method named `set_clock` found'
  nt "$t" red-c11-path "${GUI_MENU[@]}" s4c_path_buttons_spoken; rc=$?
  expect_fail "RED c11 s4c_path_buttons_spoken" red-c11-path 'Edit spending path 1 of Everyday'
  nt "$t" red-c11-step "${GUI_MENU[@]}" s4c_stepper_buttons_spoken; rc=$?
  expect_fail "RED c11 s4c_stepper_buttons_spoken" red-c11-step 'Fewer keys at first'
  nt "$t" red-i8-mint "${GUI_MENU[@]}" s4c_bmo_step5_mint_button_mints; rc=$?
  expect_fail "RED i8 s4c_bmo_step5_mint_button_mints" red-i8-mint 'failed: no job'
  nt "$t" red-i8-save "${GUI_MENU[@]}" s4c_bmo_step6_save_opens_save; rc=$?
  expect_fail "RED i8 s4c_bmo_step6_save_opens_save" red-i8-save 'Save made a job'
  nt "$t" red-i8-guided "${GUI_ROUND[@]}" s4c_guided_step5_primary_opens_save; rc=$?
  expect_fail "RED i8 s4c_guided_step5_primary_opens_save" red-i8-guided 'no method named `set_clock` found'
  plant "$t" crates/refugium-view/src/create/menu/path.rs "$PM2"
  nt "$t" red-m2 "${VIEW_MENU[@]}" rv_refused_lock_dropped; rc=$?
  expect_fail "RED m2 rv_refused_lock_dropped (nb_refusal Secondary heir floor planted)" red-m2 'the step 3 reason'
  unplant "$t"
  nt "$t" red-m2-clean "${VIEW_MENU[@]}" rv_refused_lock_dropped; rc=$?
  expect_pass "m2 row passes on main without the plant (a guard)" red-m2-clean 1
  timeout_conf
  plant "$t" crates/refugium-view/src/create/menu/plane.rs "$PS26"
  nt "$t" red-s26 "${VIEW_MENU[@]}" s4_refuge_name_refusals; rc=$?
  expect_fail "RED s26 s4_refuge_name_refusals (default_name's ! deleted: hangs)" red-s26 'TIMEOUT'
  unplant "$t"; NTCONF=
  rc=$(grep -c date_refusal_gate "$t/crates/refugium-view/src/create/mod.rs")
  [ "$rc" = 4 ] && good "RED m1 grep -c date_refusal_gate: 4" || bad "RED m1 grep -c date_refusal_gate: $rc, want 4"
  rc=$(grep -c step3_gate_off "$t/crates/refugium-view/src/create/mod.rs")
  [ "$rc" = 0 ] && good "RED m1 grep -c step3_gate_off: 0" || bad "RED m1 grep -c step3_gate_off: $rc, want 0"
  rc=$(grep -c -e d954848b -e 'Upstream master$' "$t/Cargo.toml")
  [ "$rc" = 3 ] && good "RED n1 grep -c stale pin lines: 3" || bad "RED n1 stale pin lines: $rc, want 3"
  rc=$(grep -c 93643997 "$t/Cargo.toml")
  [ "$rc" = 1 ] && good "RED n1 grep -c 93643997: 1" || bad "RED n1 grep -c 93643997: $rc, want 1"
}

part_proof() {
  echo "== proof: BASE + every block (the FIX as written)"
  local t="$out/proof"; tree "$t" DTR
  nt "$t" g-round "${GUI_ROUND[@]}" s4c_mint_reads_the_clock s4c_redraw_reads_the_clock s4c_guided_step5_primary_opens_save; rc=$?
  expect_pass "GREEN i1 + c15 + i8 Guided rows" g-round 3
  nt "$t" g-i8 "${GUI_MENU[@]}" s4c_bmo_step5_mint_button_mints s4c_bmo_step6_save_opens_save; rc=$?
  expect_pass "GREEN i8 Build my own rows" g-i8 2
  nt "$t" g-menu "${GUI_MENU[@]}" s4c_path_buttons_spoken s4c_stepper_buttons_spoken s4_plane_on_screen s2_editor_values_on_screen; rc=$?
  expect_pass "GREEN c11 rows + changed tests" g-menu 4
  nt "$t" g-surv mr-gui create_menu_survivors gui_surv_edit_button_opens_its_own_refuges_path; rc=$?
  expect_pass "GREEN c11 changed survivor test" g-surv 1
  nt "$t" g-m2 "${VIEW_MENU[@]}" rv_refused_lock_dropped; rc=$?
  expect_pass "GREEN m2 row" g-m2 1
  echo "== proof: plants"
  plant "$t" crates/mr-gui/src/create_round.rs "$P584"
  nt "$t" p584 "${GUI_ROUND[@]}" s4c_mint_reads_the_clock; rc=$?
  expect_fail "I-1: start_mint's set_now deleted" p584 'Mint made a job'
  unplant "$t"
  plant "$t" crates/mr-gui/src/create_round.rs "$P1543"
  nt "$t" p1543 "${GUI_ROUND[@]}" s4c_redraw_reads_the_clock; rc=$?
  expect_fail "c15: refresh's set_now deleted" p1543 'assertion failed: !b.get_mint_enabled()'
  unplant "$t"
  plant "$t" crates/mr-gui/src/create_round.rs "$PI8"
  nt "$t" pi8 "${GUI_MENU[@]}" s4c_bmo_step5_mint_button_mints s4c_bmo_step6_save_opens_save; rc=$?
  if [ "$rc" -ne 0 ] && grep -q '2 failed' "$out/pi8.txt" && grep -q 'failed: no job' "$out/pi8.txt" \
      && grep -q 'Save made a job' "$out/pi8.txt"; then
    good "i8: Save keyed on the literal step 5: both Build my own rows fail"
  else bad "i8: PI8 expected 2 failed, no job and Save made a job (rc $rc, see $out/pi8.txt)"; fi
  unplant "$t"
  plant "$t" crates/mr-gui/src/create_round.rs "$PG5"
  nt "$t" pg5 "${GUI_ROUND[@]}" s4c_guided_step5_primary_opens_save; rc=$?
  expect_fail "i8: Save keyed on the literal step 6 (Guided step 5)" pg5 'Save made a job'
  unplant "$t"
  plant "$t" crates/refugium-view/src/create/menu/path.rs "$PM2"
  nt "$t" pm2 "${VIEW_MENU[@]}" rv_refused_lock_dropped; rc=$?
  expect_fail "m2: Secondary heir floor planted" pm2 'the step 3 reason'
  unplant "$t"
  timeout_conf
  plant "$t" crates/refugium-view/src/create/menu/plane.rs "$PS26"
  nt "$t" ps26 "${VIEW_MENU[@]}" s4_refuge_name_refusals s4p_plane_card_parts; rc=$?
  if [ "$rc" -ne 0 ] && ! grep -q TIMEOUT "$out/ps26.txt" && grep -q '2 failed' "$out/ps26.txt"; then
    good "s26: default_name's ! deleted: both Vault 2 rows fail, no TIMEOUT"
  else bad "s26: expected 2 failed and no TIMEOUT (rc $rc, see $out/ps26.txt)"; fi
  unplant "$t"; NTCONF=
  rc=$(grep -c date_refusal_gate "$t/crates/refugium-view/src/create/mod.rs")
  [ "$rc" = 0 ] && good "m1: no date_refusal_gate left" || bad "m1: $rc date_refusal_gate left"
  rc=$(grep -c step3_gate_off "$t/crates/refugium-view/src/create/mod.rs")
  [ "$rc" = 4 ] && good "m1: step3_gate_off at 4 sites" || bad "m1: step3_gate_off at $rc sites, want 4"
  rc=$(grep -c -e d954848b -e 'Upstream master$' "$t/Cargo.toml")
  [ "$rc" = 0 ] && good "n1: no stale pin line" || bad "n1: $rc stale pin lines"
  rc=$(grep -c '93643997' "$t/Cargo.toml")
  [ "$rc" = 3 ] && good "n1: Cargo.toml names 93643997 3 times" || bad "n1: 93643997 $rc times, want 3"
  echo "== full CI on the proof tree (RULES: Builds and tests)"
  step() { local l=$1; shift; ( cd "$t" && "$@" ) > "$out/ci-$l.txt" 2>&1 && good "ci: $l" || bad "ci: $l (see $out/ci-$l.txt)"; }
  step fmt cargo fmt --all --check
  step nextest cargo nextest run --locked --workspace --all-targets --no-fail-fast
  step doc cargo test --locked --workspace --doc
  step clippy cargo clippy --locked --workspace --all-targets -- -D warnings
  step clippy-windows cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings
  step deny-self-test bash scripts/deny.sh --self-test
  step codec-check bash scripts/codec-check.sh
  step codec-check-self-test bash scripts/codec-check.sh --self-test
  step unwrap-deny bash scripts/check-unwrap-deny.sh
  step run-decision-test bash ci/run-decision-test.sh
  step code-docs-check bash ci/code-docs-check.sh
  grep -h 'tests run' "$out/ci-nextest.txt" | tail -1
  # This checkout (the FIX document and this script) must pass the docs-naming policy too.
  bash ci/code-docs-check.sh > "$out/ci-code-docs-head.txt" 2>&1 && good "code-docs-check on this checkout" \
    || bad "code-docs-check on this checkout (see $out/ci-code-docs-head.txt)"
}

part_self_test() {
  echo "== self-test: the I-1 row without its made-jobs assertion (the gate must go RED)"
  local t="$out/self-test"; tree "$t" DTR
  # Delete the 6-line assert_eq! whose first argument is sc.made_jobs().len() (row (a) only) in
  # the built tree, and commit it: a later block (R-i8) has those lines as context, so the
  # break is made after the blocks apply.
  local f="$t/crates/mr-gui/tests/create_round_behaviour.rs"
  awk '{ l[NR] = $0 } END { for (i = 1; i <= NR; i++) {
         if (l[i] == "    assert_eq!(" && l[i+1] == "        sc.made_jobs().len(),") { i += 5; continue }
         print l[i] } }' "$f" > "$f.broken" && mv "$f.broken" "$f"
  grep -q 'Mint made a job' "$f" && bad "self-test: the assertion is still in the row"
  ( cd "$t" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m broken )
  plant "$t" crates/mr-gui/src/create_round.rs "$P584"
  nt "$t" self-p584 "${GUI_ROUND[@]}" s4c_mint_reads_the_clock; rc=$?
  expect_fail "I-1 (broken row): start_mint's set_now deleted" self-p584 'Mint made a job'
}

extract
case $mode in
  red) part_red ;;
  proof) part_proof ;;
  self-test) part_self_test ;;
  all) part_red; part_proof ;;
  *) echo "usage: FIX=<doc> $0 red|proof|self-test|all"; exit 2 ;;
esac
echo "RESULT: $fails failure(s)"
[ "$fails" -eq 0 ]
