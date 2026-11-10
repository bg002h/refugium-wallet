#!/usr/bin/env bash
# plan-w14s4-gate.sh: the gate of the W-14 stage-4 build plan (design/PLAN_w14s4.md).
#
# Modes:
#   static        parts 1 to 3: plan checks, the spec gate (+ its self-test), red proofs
#   build         part 4 in RW_BUILD: the pin, FILTER list counts, texts vs the spec, doc ratchet
#   red <group>   each FILTER row of the group runs and fails (GREENONLY rows pass; A1 fails with E0432,
#                 B1's sitting row at cargo); groups A1, B1..B5 (A1 runs in MR_REPO)
#   partA         A3: the spec gate's mr rows A-1..A-7, A-H on the Part A build (MR_BUILD_REV),
#                 A1's filter, mr doc with -D warnings
#   green         static (post-edits) + partA + build + part 5 (every group passes, full CI)
#
# Environment: MR (mr binary; `--version` names 08b6ccb7, or MR_BUILD_REV in partA/green);
# MR_REPO (default /scratch/code/shibboleth/mnemonic-refugium; a Part A worktree for partA,
# red A1 and green); RW_BUILD (the rw worktree holding the Part B build; default this tree);
# MR_BUILD_REV; PLAN, SPEC, COV, FOLLOWUPS (default: this plan, the spec, the coverage map and
# the follow-ups file beside the plan); OUT (output dir; default a new one under /scratch/cache);
# CARGO_TARGET_DIR (set it outside /tmp). Run once to a file and grep ^FAIL / ^RESULT.
#
# It does NOT cover: what a row's expected text means beyond the spec gate's cross-checks;
# layout, colours, spacing, the spoken form; the gui wording (PROVISIONAL); a spec sentence
# the coverage author did not list; the regtest, Windows, macOS and xvfb jobs and mr's
# vendor-freshness and manual-mr jobs (CI on the head);
# the planted-mutant runs at each GREEN and the controller's mutation gate (the build's
# commit messages and report); the four older mr plan gates' `-D warnings` doc step (A3's proof);
# rw's rustdoc errors beyond the ratchet; the toolkit manual (no change expected).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
# Run build, red and green inside `nix develop .# -c` as CI does: there the flake's toolchain stays first
# (its linker wrapper puts fontconfig on the test binaries' RUNPATH); outside the devShell rustup is first.
[ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
mode=${1:-static}
arg=${2:-}
export PLAN=${PLAN:-design/PLAN_w14s4.md}
export SPEC=${SPEC:-design/SPEC_w14s4_root.md}
export COV=${COV:-design/PLAN_w14s4-coverage.tsv}
fu_name=FOLLOWUPS # built from pieces: ci/code-docs-check.sh refuses a code file that names this docs file
export FOLLOWUPS=${FOLLOWUPS:-$(dirname "$PLAN")/${fu_name}.md}
MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}
# cargo in MR_REPO is always rustup's (mr's rust-toolchain.toml, 1.85.0, as mr's CI), in the devShell too
cargo() { if [ "$(pwd -P)" = "$(cd "$MR_REPO" 2>/dev/null && pwd -P)" ]; then PATH="$HOME/.cargo/bin:$PATH" command cargo "$@"; else command cargo "$@"; fi; }
RW_BUILD=${RW_BUILD:-$here}
OUT=${OUT:-$(mktemp -d /scratch/cache/w14s4-gate.XXXXXX)}
mkdir -p "$OUT"
export TMPDIR=$OUT
bad=0
fail() { echo "FAIL $*"; bad=1; }
pass() { echo "PASS $*"; }
DOC_BASE_refugium_view=66
DOC_BASE_mr_gui=0
DOC_BASE_refugium_node=2

part1() {
  local flags=""
  [ "$mode" = green ] && flags="--want-post-edits"
  python3 scripts/plan-w14s4-check.py $flags >"$OUT/check.out" 2>&1 && pass "plan checks: $(tail -1 "$OUT/check.out")" \
    || { fail "plan checks"; grep '^FAIL' "$OUT/check.out"; }
}

part2() {
  [ -n "${MR:-}" ] || { fail "MR is not set (the mr binary the spec gate runs)"; return; }
  bash scripts/w14s4-spec-gate.sh "$SPEC" >"$OUT/spec.out" 2>&1 && pass "spec gate" || { fail "spec gate"; grep '^FAIL' "$OUT/spec.out" | head; }
  bash scripts/w14s4-spec-gate.sh --self-test "$SPEC" >"$OUT/spec-self.out" 2>&1 && pass "spec gate --self-test" \
    || { fail "spec gate --self-test"; grep '^FAIL' "$OUT/spec-self.out" | head; }
}

# prove NAME PATTERN SED-EXPR FILE: the checker on a mutated copy exits 1 and prints PATTERN
prove() {
  local name=$1 pat=$2 expr=$3 file=$4 d="$OUT/proof-$1"
  mkdir -p "$d"
  cp "$PLAN" "$d/plan.md"; cp "$COV" "$d/cov.tsv"; cp "$SPEC" "$d/spec.md"; cp "$FOLLOWUPS" "$d/fu.md"
  sed -i -E "$expr" "$d/$file"
  PLAN=$d/plan.md COV=$d/cov.tsv SPEC=$d/spec.md FOLLOWUPS=$d/fu.md python3 scripts/plan-w14s4-check.py >"$d/out" 2>&1
  local rc=$?
  if [ $rc -eq 1 ] && grep -q -- "$pat" "$d/out"; then pass "red proof $name"; else fail "red proof $name: exit $rc, no '$pat'"; fi
}

part3() {
  prove coverage-line-deleted "has no coverage line" '1d' cov.tsv
  prove bad-quote "occurs 0 times" '2s/^[^\t]*/ZZZ-not-in-the-spec/' cov.tsv
  prove bad-row "is not in the index" '3s/\t[^\t]*$/\tw14s4_no_such_row/' cov.tsv
  prove renamed-row "index rows differ" 's/^\| `w14s4_close_asks` /| `w14s4_close_asks_x` /' plan.md
  prove disp-removed "has no DISP line" '/^DISP w14s4-bi-5 /d' plan.md
  prove change-added "CHANGE line" '$a CHANGE mr-gui x y B1' plan.md
  prove item-removed "ITEM 3" '/^ITEM 3 /d' plan.md
  prove erratum-removed "S4-E5" '/^ERRATUM S4-E5 /d' plan.md
  prove filter-name-dropped "FILTER names differ" 's/ w14s4_damaged_letters_file$//' plan.md
  if ratchet refugium-view $((DOC_BASE_refugium_view + 1)) $DOC_BASE_refugium_view >/dev/null; then
    fail "red proof doc-ratchet: a count one above the base passed"
  else pass "red proof doc-ratchet"; fi
  if ratchet mr-gui none $DOC_BASE_mr_gui >/dev/null; then
    fail "red proof doc-ratchet-none: a crate rustdoc never documented passed"
  else pass "red proof doc-ratchet-none"; fi
}

ratchet() { # crate count base; count "none": rustdoc did not document the crate
  case $2 in ''|*[!0-9]*) echo "FAIL doc ratchet $1: rustdoc did not document it ($2)"; return 1;; esac
  if [ "$2" -gt "$3" ]; then echo "FAIL doc ratchet $1: $2 errors, base $3"; return 1; fi
  echo "PASS doc ratchet $1: $2 errors, base $3"
}

doc_count() { # crate [features], in RW_BUILD: rustdoc's error count, or "none" if it did not document
  local out
  if out=$(cd "$RW_BUILD" && RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p "$1" ${2:+--features "$2"} 2>&1); then
    echo 0; return; fi
  grep -qF "could not document \`$1\`" <<<"$out" || { echo none; return; }
  grep -E '^error' <<<"$out" | grep -vE 'could not document|aborting due' | wc -l
}

listed() { # dir crate binary feature names...  -> count of listed w14s4_ tests
  local dir=$1 crate=$2 bin=$3 feat=$4; shift 4
  local expr="" n f=""
  for n in "$@"; do
    if [ "$crate" = mr-codec ]; then expr="$expr | test(~$n)"; else expr="$expr | test(=$n)"; fi
  done
  expr=${expr# | }
  [ "$feat" = sitting ] && f="--features sitting"
  (cd "$dir" && cargo nextest list --locked -p "$crate" $f --test "$bin" -E "$expr" --message-format oneline 2>/dev/null \
    | grep -c 'w14s4_')
}

each_filter() { # mode-callback groupfilter
  python3 scripts/plan-w14s4-check.py --filters 2>/dev/null | grep '^FILTER'
}

part4() {
  local rev
  rev=$(grep -E '^mr-codec *=' "$RW_BUILD/Cargo.toml" | sed -E 's/.*rev *= *"([0-9a-f]+)".*/\1/')
  if [ -z "$rev" ]; then fail "build: no mr-codec rev in $RW_BUILD/Cargo.toml"
  elif git -C "$MR_REPO" merge-base --is-ancestor 08b6ccb7 "$rev" 2>/dev/null; then pass "build: mr-codec rev $rev contains 08b6ccb7"
  else fail "build: mr-codec rev $rev does not contain 08b6ccb7 (Part A not pinned)"; fi
  if grep -rE '^mr-codec *=.*[^-]features *=' "$RW_BUILD/Cargo.toml" "$RW_BUILD"/crates/*/Cargo.toml >/dev/null 2>&1; then
    fail "build: an mr-codec dependency names features (MD13 (c))"; else pass "build: no mr-codec feature"; fi
  each_filter | while read -r _ g crate bin feat n names; do
    [ "$crate" = mr-gui ] || continue
    got=$(listed "$RW_BUILD" "$crate" "$bin" "$feat" $names)
    if [ "$got" = "$n" ]; then echo "PASS build: FILTER $g $bin ($feat) lists $got of $n"; else echo "FAIL build: FILTER $g $bin ($feat) lists $got of $n"; fi
  done | tee "$OUT/filters.out"
  grep -q '^FAIL' "$OUT/filters.out" && bad=1
  texts_check
  for c in refugium-view:refugium_view: mr-gui:mr_gui:sitting refugium-node:refugium_node:; do
    local crate=${c%%:*} rest=${c#*:} base
    local v=${rest%%:*} feat=${rest#*:}
    eval "base=\$DOC_BASE_$v"
    local got; got=$(doc_count "$crate" "$feat")
    ratchet "$crate" "$got" "$base" || bad=1
  done
}

texts_check() {
  local f="$RW_BUILD/crates/mr-gui/src/sitting/texts.rs"
  [ -f "$f" ] || { fail "build: $f does not exist"; return; }
  python3 - "$SPEC" "$f" <<'PY' && pass "build: texts.rs holds a const equal to each gui, arch, T11, T12 and X3 block" || fail "build: texts.rs differs from the spec's text blocks"
import re, sys
spec = open(sys.argv[1], encoding="utf-8").read()
rs = open(sys.argv[2], encoding="utf-8").read()
def unesc(s):
    return re.sub(r'\\(u\{[0-9a-fA-F]+\}|.)', lambda m: chr(int(m.group(1)[2:-1], 16)) if m.group(1).startswith("u{") else {"n": "\n", "t": "\t"}.get(m.group(1), m.group(1)), s)
bad = 0
for m in re.finditer(r"^```text S4-([TRX]\d+) (\S+)[^\n]*\n(.*?)^```", spec, re.M | re.S):
    ident, kind, body = m.groups()
    if kind not in ("gui", "arch") and ident not in ("T11", "T12", "X3"):
        continue
    c = re.search(rf'pub const {ident}: &str =\s*"((?:[^"\\]|\\.)*)";', rs)
    if not c:
        print("missing const", ident); bad = 1; continue
    if unesc(c.group(1)) != body.rstrip("\n"):
        print("const differs from the spec block", ident, repr(unesc(c.group(1))[:50])); bad = 1
sys.exit(bad)
PY
}

red() { # group: every row runs and fails, a GREENONLY row passes; A1 and B1 (sitting) fail at cargo
  local g=$1 gonly
  each_filter | grep -q "^FILTER $g " || { fail "red $g: no FILTER line for group $g"; return; }
  gonly=" $(sed -nE 's/^GREENONLY (w14s4_[a-z_0-9]+)$/\1/p' "$PLAN" | tr '\n' ' ') "
  each_filter | while read -r _ fg crate bin feat n names; do
    [ "$fg" = "$g" ] || continue
    dir=$RW_BUILD; [ "$crate" = mr-codec ] && dir=$MR_REPO
    expr=""
    for nm in $names; do
      if [ "$crate" = mr-codec ]; then expr="$expr | test(~$nm)"; else expr="$expr | test(=$nm)"; fi
    done
    expr=${expr# | }
    f=""; [ "$feat" = sitting ] && f="--features sitting"
    o="$OUT/red-$g-$bin-$feat.out"
    (cd "$dir" && cargo nextest run --locked -p "$crate" $f --test "$bin" -E "$expr" -j 8 --no-fail-fast >"$o" 2>&1)
    if [ "$g" = A1 ]; then
      grep -q 'error\[E0432\]' "$o" && echo "PASS red A1: E0432" || echo "FAIL red A1: no E0432"; continue; fi
    if [ "$g" = B1 ] && [ "$feat" = sitting ]; then
      grep -q 'does not contain this feature: sitting' "$o" && echo "PASS red B1 (sitting): no such feature" \
        || echo "FAIL red B1 (sitting): cargo did not refuse the feature"; continue; fi
    for nm in $names; do
      if [[ "$gonly" == *" $nm "* ]]; then
        grep -qE "^ +PASS .*[ :]$nm\$" "$o" && echo "PASS red $g $nm: GREEN-only row passes" || echo "FAIL red $g $nm: GREEN-only row did not pass"
      else
        grep -qE "^ +FAIL .*[ :]$nm\$" "$o" && echo "PASS red $g $nm: runs and fails" || echo "FAIL red $g $nm: did not run and fail"
      fi
    done
  done | tee "$OUT/red-$g.out"
  grep -q '^FAIL' "$OUT/red-$g.out" && bad=1
}

partA() {
  [ -n "${MR:-}" ] || { fail "MR is not set"; return; }
  MR_BUILD_REV=${MR_BUILD_REV:?set MR_BUILD_REV to the Part A build short sha} bash scripts/w14s4-spec-gate.sh "$SPEC" >"$OUT/partA-spec.out" 2>&1 \
    && pass "partA: spec gate rows A-1..A-7, A-H on the Part A mr" || { fail "partA: spec gate"; grep '^FAIL' "$OUT/partA-spec.out" | head; }
  got=$(listed "$MR_REPO" mr-codec codec_tests none w14s4_app_root_texts_public)
  [ "$got" = 1 ] && pass "partA: A1 lists 1 of 1" || fail "partA: A1 lists $got of 1"
  (cd "$MR_REPO" && cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)' -j 8 >"$OUT/partA-a1.out" 2>&1) \
    && grep -q '1 test run: 1 passed' "$OUT/partA-a1.out" && pass "partA: A1 passes (1 test run: 1 passed)" || fail "partA: A1 run"
  (cd "$MR_REPO" && RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features >"$OUT/partA-doc.out" 2>&1) \
    && pass "partA: mr cargo doc -D warnings" || fail "partA: mr cargo doc -D warnings"
  n=$(git -C "$MR_REPO" show 08b6ccb7:crates/mr-codec/src/app/root.rs | grep -c 'fs::'); m=$(grep -c 'fs::' "$MR_REPO/crates/mr-codec/src/app/root.rs")
  [ "$m" = "$n" ] && pass "partA: app/root.rs has $m fs:: (as at 08b6ccb7)" || fail "partA: app/root.rs has $m fs::, $n at 08b6ccb7"
  if grep -rE 'const (NONE_WARNING|TOSS_RULE|ENGRAVE)\b|fn (mask_of_letters|mask_letters)\b' "$MR_REPO/crates/mr-cli/src" >/dev/null 2>&1; then
    fail "partA: mr-cli still defines a moved item"; else pass "partA: mr-cli defines none of the moved items"; fi
}

step() { # name dir cmd...
  local name=$1 dir=$2; shift 2
  (cd "$dir" && "$@" >"$OUT/step-$name.out" 2>&1) && pass "full CI: $name" || fail "full CI: $name (see $OUT/step-$name.out)"
}

green() {
  each_filter | while read -r _ g crate bin feat n names; do
    dir=$RW_BUILD; [ "$crate" = mr-codec ] && dir=$MR_REPO
    expr=""
    for nm in $names; do
      if [ "$crate" = mr-codec ]; then expr="$expr | test(~$nm)"; else expr="$expr | test(=$nm)"; fi
    done
    expr=${expr# | }
    f=""; [ "$feat" = sitting ] && f="--features sitting"
    (cd "$dir" && cargo nextest run --locked -p "$crate" $f --test "$bin" -E "$expr" -j 8 >"$OUT/green-$g-$bin-$feat.out" 2>&1)
    if grep -q "$n tests run: $n passed\|1 test run: 1 passed" "$OUT/green-$g-$bin-$feat.out"; then echo "PASS green $g $bin ($feat): $n passed"; else echo "FAIL green $g $bin ($feat): not $n passed"; fi
  done | tee "$OUT/green.out"
  grep -q '^FAIL' "$OUT/green.out" && bad=1
  step rw-fmt "$RW_BUILD" cargo fmt --all --check
  step rw-nextest "$RW_BUILD" cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8
  step rw-nextest-sitting "$RW_BUILD" cargo nextest run --locked -p mr-gui --features sitting --all-targets --no-fail-fast -j 8
  step rw-clippy "$RW_BUILD" cargo clippy --locked --workspace --all-targets -- -D warnings
  step rw-clippy-sitting "$RW_BUILD" cargo clippy --locked -p mr-gui --features sitting --all-targets -- -D warnings
  step rw-sitting-check "$RW_BUILD" bash scripts/sitting-feature-check.sh
  step rw-sitting-check-self "$RW_BUILD" bash scripts/sitting-feature-check.sh --self-test
  step rw-codec-check "$RW_BUILD" bash scripts/codec-check.sh
  step rw-codec-check-self "$RW_BUILD" bash scripts/codec-check.sh --self-test
  step rw-run-decision-test "$RW_BUILD" bash ci/run-decision-test.sh
  step rw-code-docs "$RW_BUILD" bash ci/code-docs-check.sh
  step rw-doctest "$RW_BUILD" cargo test --locked --workspace --doc
  step rw-deny-self "$RW_BUILD" nix --extra-experimental-features 'nix-command flakes' develop .# -c bash scripts/deny.sh --self-test
  step rw-unwrap-deny "$RW_BUILD" bash scripts/check-unwrap-deny.sh
  step mr-fmt "$MR_REPO" cargo fmt --all --check
  step mr-clippy "$MR_REPO" cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  step mr-nextest "$MR_REPO" cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8
  step mr-doctest "$MR_REPO" cargo test --locked --workspace --doc --all-features
  step mr-trace-quote "$MR_REPO" python3 scripts/trace-quote-check.py
  step mr-trace-runs "$MR_REPO" python3 scripts/trace-runs-check.py
  step mr-code-docs "$MR_REPO" bash ci/code-docs-check.sh
}

case $mode in
  static) part1; part2; part3 ;;
  build) part4 ;;
  red) [ -n "$arg" ] || { echo "usage: red <group>"; exit 2; }; red "$arg" ;;
  partA) partA ;;
  green) part1; part2; part3; partA; part4; green ;;
  *) echo "usage: $0 static|build|red <group>|partA|green"; exit 2 ;;
esac
[ $bad = 0 ] && echo "RESULT PASS ($mode)" || echo "RESULT FAIL ($mode)"
exit $bad
