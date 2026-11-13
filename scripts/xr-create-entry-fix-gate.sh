#!/usr/bin/env bash
# xr-create-entry-fix-gate.sh: the gate of the xr create entry shapes FIX document (small-fix
# track; xr fix stream FIX-rw-2 + FIX-rw-3).
#
# Modes:
#   red         every RED row as printed, against BASE plus the FIX's row blocks (no production
#               block): each of the eight rows must fail for its stated reason; the ninth row
#               (Build my own's first-word ticks) passes there, as the base keeps them. The
#               xr_s7_preset_draft_ticks_stay_with_the_preset row fails there on its earlier
#               "the Preset tick loads" assertion (the base loses the Preset tick); the leaked tick
#               it pins is shown by the row at the head before the GREEN change
#   proof       BASE plus every block (the FIX built as written): the nine rows pass, each planted
#               mutant makes its row fail, the child-running rows fail when the name they run
#               is misspelt, the holder text in the spec delta equals the one named constant
#               (and the spec file's quote, once S2 is in it), then the full CI suite on that tree
#   self-test   the gate going RED on a broken row: the s10 N-1 row without its "nothing left
#               behind" assertion, so the PB2 plant (the removal deleted) survives and the gate
#               must print FAIL
#   all         red then proof
#
# Environment:
#   FIX      the FIX document (required; its ```diff fix-<D|R>-<item> blocks are extracted in
#            document order: D production, R new rows)
#   BASE     the commit the trees start from (default: 569889ab, the FIX's base)
#   TARGET   the cargo target dir (default: one under OUT, so no stale binary from another tree)
#   OUT      the output dir (default: a new dir under /scratch/cache)
# Needs the `nix develop .#` devShell (cargo-deny, MinGW-w64, and the toolchain that links mr-gui's
# tests). It checks `cargo --version` against the 1.92.0 pin.
#
# It does NOT cover: the xvfb, windows (nextest on x86_64-pc-windows-gnu), regtest (scripts/regtest.sh
# against Core 31.1 and 26.0) and G-13 jobs (CI on the head); the s10 N-1 row on Windows (it is
# `#[cfg(unix)]`: `ulimit -f` has no Windows twin); a shapes file write that fails part way through
# a longer text (the row's limit of 0 fails the first write); whether the holder text reads well
# (it is with Brian; the gate checks only that the spec and the constant agree); the spec file before
# S2 is applied to it (the text check then reads only this FIX's S2 quote and the constant); a Windows
# half-written file (`drop(f)` before `remove_file`, FOLLOWUPS); the Slint screens
# (no .slint file changes: the path line and the job text already show any text); the spec delta
# prose and section 2 of the FIX (prose); the coordinator's script catalog row (coordinator repo).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
# Outside the devShell, rustup's cargo comes first. Inside it, the devShell's own 1.92.0 cargo stays
# first (rustup's cargo there links mr-gui test binaries that cannot load libfontconfig).
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-all}
[ -n "${FIX:-}" ] || { echo "FAIL environment variable FIX not set"; exit 2; }
FIX=$(realpath "$FIX")
BASE=${BASE:-569889ab4b47530f2957b480206b6ed9c376c5d8}
out=${OUT:-$(mktemp -d "${TMPBASE:-/scratch/cache}/xr-create-entry-fix-gate.XXXX")}
mkdir -p "$out"; echo "output dir: $out"
export CARGO_TARGET_DIR=${TARGET:-$out/target}
fails=0
bad() { echo "FAIL $*"; fails=$((fails + 1)); }
good() { echo "ok   $*"; }

cargo --version | grep -q '^cargo 1\.92\.0 ' && good "pin: $(cargo --version)" || bad "pin: $(cargo --version) is not 1.92.0"
base_sha=$(git rev-parse "$BASE^{commit}") || { echo "FAIL BASE $BASE"; exit 2; }
echo "base: $base_sha"

# Extract the blocks in document order: $out/blocks/NN-<kind>-<item>.diff
extract() {
  rm -f "$out"/blocks/*.diff 2>/dev/null; mkdir -p "$out/blocks"
  awk -v dir="$out/blocks" '
    /^```diff fix-[DR]-[a-z0-9]+$/ { n++; split($2, a, "-"); f = sprintf("%s/%02d-%s-%s.diff", dir, n, a[2], a[3]); inb = 1; next }
    inb && /^```$/ { inb = 0; close(f); next }
    inb { print > f }' "$FIX"
  local c; c=$(ls "$out"/blocks/*.diff 2>/dev/null | wc -l)
  [ "$c" -eq 6 ] && good "extracted $c blocks" || bad "extracted $c blocks from $FIX, want 6"
}

# A git tree at $1 from BASE plus the blocks whose kind is in $2 ("R" or "DR").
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

# nt <tree> <log> <names...>: one nextest run of the named create_menu rows.
nt() {
  local dir=$1 log=$2 e="" n; shift 2
  for n in "$@"; do e="${e:+$e | }test(=$n)"; done
  ( cd "$dir" && cargo nextest run --locked -j 8 -p refugium-view --test create_menu -E "$e" --no-fail-fast ) \
    > "$out/$log.txt" 2>&1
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

MOD=crates/refugium-view/src/create/mod.rs
RUN=crates/refugium-view/src/create/run.rs
# PA1: choose_build_my_own keeps nothing (its preset_kept assignment deleted).
PA1='/self\.preset_kept = Some((std::mem::take(&mut self\.seats)/d'
# PA2: the reviewer's unamended return: with nothing kept, the Preset seats keep Build my own's.
PA2='s/self\.preset_kept\.take()\.unwrap_or_default()/self.preset_kept.take().unwrap_or_else(|| (self.seats.clone(), self.first_words.clone()))/'
# PA2O: consent_offers' Build my own filter deleted.
PA2O='/\.filter(|c| \*c != Consent::HotColdSeed || self\.entry == Entry::BuildMyOwn)/d'
# PA2R: the preset request's hot_cold_seed reset deleted.
PA2R='/c\[Consent::HotColdSeed\.index()\] = false;/d'
# PBP: the path line call is made without the shapes file.
PBP='s/let unwritten = c\.inputs\.shapes\.is_some() && req\.shapes\.is_none();/let unwritten = false;/'
# PBM: Mint is made without the shapes file.
PBM='s/if inputs\.shapes\.is_some() && req\.shapes\.is_none() {/if false {/'
# PB2: write_shapes no longer removes a half-written file.
PB2='/let _ = std::fs::remove_file(&path);/d'
# PN1: choose_preset does not give the Preset first-word ticks back.
PN1='/self\.first_words = ticks;/d'
# PN2: every direct preset change empties the seats (the Build my own guard in choose_preset dropped).
PN2='/Back from Build my own: the Preset seats it kept/,/self\.preset = Some(p);/ s/if self\.entry == Entry::BuildMyOwn {/if true {/'
# PN3: a change at step 1 or 2 leaves the path line call text standing.
PN3='/self\.path_text = None;/d'
# PM2: choose_preset does not keep Build my own's first-word ticks.
PM2='/self\.bmo_first_words = Some(std::mem::take(&mut self\.first_words));/d'

R_A1=xr_s7_entry_round_trip_keeps_seat_choices
R_A2=xr_s7_entry_switch_does_not_rebind_seats
R_A3=xr_grade_draft_in_bmo_does_not_rebind_preset_seats
R_A4=xr_s7_hot_cold_consent_leaks_into_preset
R_B1=xr_s10_red_shapes_unwritable_mint
R_B2=xr_s10_red_shapes_unwritable_path_line
R_B3=xr_s10_shapes_write_fails_after_create_leaves_no_file
R_A5=xr_s7_bmo_first_word_ticks_survive_a_preset_visit
R_A6=xr_s7_preset_draft_ticks_stay_with_the_preset
T_A1='seat choices lost'
T_A2='the Preset entry'"'"'s seat binding changed without the holder choosing it'
T_A3='a loaded Build my own draft gives the Preset seats letters'
T_A4O='the Build my own consent is offered on a preset'
T_A4R='a preset'"'"'s request carries Build my own'"'"'s hot_cold_seed tick'
T_A1T='the first-word tick was not given back'
T_A1D='a direct change to another preset emptied the seat choices'
T_A6='the Preset tick loads'
T_A5='Build my own'"'"'s first-word ticks were not given back'
T_B2T='the path line call text stayed after a step change'
T_B1='a create call was made with no shapes file'
T_B2='the path line blames a missing template'
T_B3='a half-written shapes file was left behind'

part_red() {
  echo "== red: BASE + row blocks (no production block)"
  local t="$out/red"; tree "$t" R
  nt "$t" red-a1 $R_A1; rc=$?; expect_fail "RED A $R_A1" red-a1 "$T_A1"
  grep -qF "left: [None, None, None, None]" "$out/red-a1.txt" && good "RED A $R_A1 shows [None, None, None, None]" \
    || bad "RED A $R_A1 does not show the cleared seats"
  nt "$t" red-a2 $R_A2; rc=$?; expect_fail "RED A $R_A2" red-a2 "$T_A2"
  grep -qF 'left: Some("B,F,P,G")' "$out/red-a2.txt" && good "RED A $R_A2 shows Some(\"B,F,P,G\")" \
    || bad "RED A $R_A2 does not show the rebinding B,F,P,G"
  nt "$t" red-a3 $R_A3; rc=$?; expect_fail "RED A $R_A3" red-a3 "$T_A3"
  grep -qF 'seat_map Some("B,F,P,G"), step 2 gate Gate { enabled: true, reason: None }' "$out/red-a3.txt" \
    && good "RED A $R_A3 shows the rebinding, gate on" || bad "RED A $R_A3 does not show the rebinding"
  nt "$t" red-a4 $R_A4; rc=$?; expect_fail "RED A2 $R_A4" red-a4 "$T_A4O"
  nt "$t" red-a5 $R_A5; rc=$?; expect_pass "RED tree: $R_A5 (the base keeps Build my own's ticks)" red-a5 1
  nt "$t" red-a6 $R_A6; rc=$?; expect_fail "RED A $R_A6" red-a6 "$T_A6"
  grep -qF "right: ['F']" "$out/red-a6.txt" && good "RED A $R_A6 shows the lost Preset tick" \
    || bad "RED A $R_A6 does not show the lost Preset tick"
  nt "$t" red-b1 $R_B1; rc=$?; expect_fail "RED B $R_B1" red-b1 "$T_B1"
  grep -qF 'left: (1, true)' "$out/red-b1.txt" && good "RED B $R_B1 shows one call, a card" \
    || bad "RED B $R_B1 does not show (1, true)"
  nt "$t" red-b2 $R_B2; rc=$?; expect_fail "RED B $R_B2" red-b2 "$T_B2"
  grep -qF 'mr: create needs a template, or --template-preset NAME' "$out/red-b2.txt" \
    && good "RED B $R_B2 shows mr's template refusal" || bad "RED B $R_B2 does not show mr's refusal"
  nt "$t" red-b3 $R_B3; rc=$?; expect_fail "RED B2 $R_B3" red-b3 "$T_B3"
  grep -Eq 'left: \["refugium-shapes-[0-9]+-0\.txt"\]' "$out/red-b3.txt" \
    && good "RED B2 $R_B3 names the file left" || bad "RED B2 $R_B3 does not name a refugium-shapes file"
}

# The holder text: the spec delta's S2 quote, and SHAPES_FILE_TEXT as Rust reads it, are one text.
text_check() {
  local t=$1
  python3 -I - "$FIX" "$t/$RUN" "$here/design/SPEC_w14s2_s4_create.md" <<'PY' > "$out/text-check.txt" 2>&1
import re, sys
fix = open(sys.argv[1], encoding="utf-8").read()
src = open(sys.argv[2], encoding="utf-8").read()
pat = r"the path line shows in place of its waiting text, the text \"([^\"]+)\""
spec = re.findall(pat, fix)
m = re.findall(r'pub\(crate\) const SHAPES_FILE_TEXT: &str = "((?:[^"\\]|\\.)*)";', src, re.S)
if len(m) != 1:
    sys.exit(f"SHAPES_FILE_TEXT defined {len(m)} times in run.rs, want 1")
const = re.sub(r"\\\n\s*", "", m[0])
if len(set(spec)) != 1:
    sys.exit(f"the FIX quotes {len(set(spec))} distinct texts in the S2 sentence, want 1")
if spec[0] != const:
    sys.exit(f"spec text {spec[0]!r} != constant {const!r}")
spec_file = open(sys.argv[3], encoding="utf-8").read()
spec_file = re.sub(r"\s*\n\s*", " ", spec_file)
in_spec = re.findall(pat, spec_file)
if not in_spec and "When the file cannot be written" in spec_file:
    sys.exit("the spec file has the S2 sentence but not in the quoted form")
if in_spec and set(in_spec) != {const}:
    sys.exit(f"design/SPEC_w14s2_s4_create.md quotes {set(in_spec)!r} != constant {const!r}")
print("one text:", const, "(spec file:", "S2 present" if in_spec else "S2 not yet applied", ")")
PY
  [ $? -eq 0 ] && good "B text: $(tail -1 "$out/text-check.txt")" || bad "B text: $(tail -1 "$out/text-check.txt")"
}

part_proof() {
  echo "== proof: BASE + every block (the FIX as written)"
  local t="$out/proof"; tree "$t" DR
  nt "$t" green $R_A1 $R_A2 $R_A3 $R_A4 $R_A5 $R_A6 $R_B1 $R_B2 $R_B3; rc=$?
  expect_pass "GREEN the nine rows" green 9
  text_check "$t"
  echo "== proof: plants"
  plant "$t" $MOD "$PA1"; nt "$t" pa1 $R_A1 $R_A2 $R_A3; rc=$?
  if [ "$rc" -ne 0 ] && grep -q '2 failed' "$out/pa1.txt" && grep -qF "$T_A1" "$out/pa1.txt" \
      && grep -qF "$T_A2" "$out/pa1.txt"; then good "A: nothing kept: the round-trip and switch rows fail, the draft row passes"
  else bad "A: PA1 expected 2 failed ($T_A1; $T_A2) (rc $rc, see $out/pa1.txt)"; fi
  unplant "$t"
  plant "$t" $MOD "$PN1"; nt "$t" pn1 $R_A1; rc=$?
  expect_fail "A: Preset first-word ticks not given back" pn1 "$T_A1T"
  unplant "$t"
  plant "$t" $MOD "$PN2"; nt "$t" pn2 $R_A1; rc=$?
  expect_fail "A: every direct preset change empties the seats" pn2 "$T_A1D"
  unplant "$t"
  plant "$t" $MOD "$PM2"; nt "$t" pm2 $R_A5; rc=$?
  expect_fail "A: Build my own's first-word ticks not kept" pm2 "$T_A5"
  unplant "$t"
  plant "$t" $MOD "$PA2"; nt "$t" pa2 $R_A3; rc=$?
  expect_fail "A: the reviewer's unamended return (Build my own's seats kept)" pa2 "$T_A3"
  unplant "$t"
  plant "$t" $MOD "$PA2O"; nt "$t" pa2o $R_A4; rc=$?
  expect_fail "A2: consent_offers unfiltered" pa2o "$T_A4O"
  unplant "$t"
  plant "$t" $MOD "$PA2R"; nt "$t" pa2r $R_A4; rc=$?
  expect_fail "A2: the preset request keeps hot_cold_seed" pa2r "$T_A4R"
  unplant "$t"
  plant "$t" $RUN "$PBP"; nt "$t" pbp $R_B2; rc=$?
  expect_fail "B: the path line call made without the file" pbp "$T_B2"
  unplant "$t"
  plant "$t" $MOD "$PN3"; nt "$t" pn3 $R_B2; rc=$?
  expect_fail "B: the path line call text kept after a step change" pn3 "$T_B2T"
  unplant "$t"
  plant "$t" $RUN "$PBM"; nt "$t" pbm $R_B1; rc=$?
  expect_fail "B: Mint made without the file" pbm "$T_B1"
  unplant "$t"
  plant "$t" $RUN "$PB2"; nt "$t" pb2 $R_B3; rc=$?
  expect_fail "B2: the half-written file kept" pb2 "$T_B3"
  unplant "$t"
  echo "== proof: the child-running rows fail when the name they run is misspelt (M-4)"
  local rows="crates/refugium-view/tests/create_menu.rs"
  plant "$t" $rows 's/in_child_without_temp_dir("xr_s10_red_shapes_unwritable_mint")/in_child_without_temp_dir("xr_s10_red_shapes_unwritable_minX")/'
  plant "$t" $rows 's/const NAME: &str = "xr_s10_shapes_write_fails_after_create_leaves_no_file";/const NAME: \&str = "xr_s10_shapes_write_fails_after_create_leaves_no_filX";/'
  nt "$t" misspelt $R_B1 $R_B3; rc=$?
  expect_fail "B: the mint row, name misspelt" misspelt "xr_s10_red_shapes_unwritable_minX: the child ran no test"
  expect_fail "B2: the file row, name misspelt" misspelt "the child ran no test"
  grep -q '2 failed' "$out/misspelt.txt" && good "misspelt names: 2 failed" || bad "misspelt names: expected 2 failed (see $out/misspelt.txt)"
  unplant "$t"
  echo "== full CI on the proof tree (RULES: Builds and tests; ci.yml linux, policy, regtest's clippy)"
  step() { local l=$1; shift; ( cd "$t" && "$@" ) > "$out/ci-$l.txt" 2>&1 && good "ci: $l" || bad "ci: $l (see $out/ci-$l.txt)"; }
  step fmt cargo fmt --all --check
  step nextest cargo nextest run --locked -j 8 --workspace --all-targets --no-fail-fast
  step nextest-sitting cargo nextest run --locked -j 8 -p mr-gui --features sitting --all-targets --no-fail-fast
  step doc cargo test --locked --workspace --doc
  step clippy cargo clippy --locked --workspace --all-targets -- -D warnings
  step clippy-sitting cargo clippy --locked -p mr-gui --features sitting --all-targets -- -D warnings
  step clippy-windows cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings
  step clippy-regtest cargo clippy --locked -p refugium-node -p refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest --all-targets -- -D warnings
  step deny-self-test bash scripts/deny.sh --self-test
  step codec-check bash scripts/codec-check.sh
  step codec-check-self-test bash scripts/codec-check.sh --self-test
  step sitting-feature-check bash scripts/sitting-feature-check.sh
  step sitting-feature-check-self-test bash scripts/sitting-feature-check.sh --self-test
  step unwrap-deny bash scripts/check-unwrap-deny.sh
  step unwrap-deny-plant bash scripts/check-unwrap-deny-plant-target-test.sh
  step run-decision-test bash ci/run-decision-test.sh
  step code-docs-check bash ci/code-docs-check.sh
  grep -h 'tests run' "$out/ci-nextest.txt" | tail -1
  # This checkout (the FIX document and this script) must pass the docs-naming policy too.
  bash ci/code-docs-check.sh > "$out/ci-code-docs-head.txt" 2>&1 && good "code-docs-check on this checkout" \
    || bad "code-docs-check on this checkout (see $out/ci-code-docs-head.txt)"
}

part_self_test() {
  echo "== self-test: the s10 N-1 row without its nothing-left assertion (the gate must go RED)"
  local t="$out/self-test"; tree "$t" DR
  local f="$t/crates/refugium-view/tests/create_menu.rs"
  # Delete the 5-line assert_eq! whose first argument is `left` (the B2 row only).
  awk '{ l[NR] = $0 } END { for (i = 1; i <= NR; i++) {
         if (l[i] == "    assert_eq!(" && l[i+1] == "        left,") { i += 4; continue }
         print l[i] } }' "$f" > "$f.broken" && mv "$f.broken" "$f"
  grep -qF "$T_B3" "$f" && bad "self-test: the assertion is still in the row"
  ( cd "$t" && git -c core.hooksPath=/dev/null add -A \
      && git -c user.name=gate -c user.email=gate@invalid -c commit.gpgsign=false commit -q -m broken )
  plant "$t" $RUN "$PB2"; nt "$t" self-pb2 $R_B3; rc=$?
  expect_fail "B2 (broken row): the half-written file kept" self-pb2 "$T_B3"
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
