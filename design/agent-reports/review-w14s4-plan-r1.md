**⚠** r1: 0C/8I/6M/2N

# Review r1: W-14 stage 4 plan (rw#90, head 1c2860b)

Reviewer: Opus, medium. Scope: PLAN_w14s4.md, PLAN_w14s4-coverage.tsv, scripts/plan-w14s4-gate.sh,
scripts/plan-w14s4-check.py, FOLLOWUPS/ci edits of ac13386 and 1c2860b. Spec read as source only.

## Findings (appended as found)

### I-1 [author] `red B3` can never pass, and `red B2`..`B5` pass when nothing ran (gate false PASS)

Location: `scripts/plan-w14s4-gate.sh:168-188` (`red()`); plan L67-69, L227-228, L433-434.

Failure, run with a fake `cargo` on PATH (HOME=scratch, `.cargo/bin/cargo` printing nextest 0.9.140's
`PASS`/`FAIL`/`Summary` lines; scenarios as printed, `bash scripts/plan-w14s4-gate.sh red <g>`):
- Correct RED for B3 (four rows fail "not implemented", the GREENONLY row
  `w14s4_launcher_waits_killed_child` passes, as plan L331 says it must, since `launcher.rs` already
  kills and waits): `FAIL red B3 sitting_root (sitting): 1 rows pass, all must fail` / `RESULT FAIL (red)`.
  `red()` only exempts GREEN-only rows in a `none` mr-gui filter; B3's GREEN-only row sits in a `sitting`
  filter. The implementer meets a gate FAIL at a correct RED and must STOP or improvise.
- B2 with a compile error (no test runs): `PASS red B2 sitting_root (sitting): 8 rows, none passes (ran 0)`
  / `RESULT PASS (red)`; same for B4. The plan's RED is "each row panics not implemented" (L223-228); the
  gate never checks a row ran, so a RED commit whose test file does not compile is "proved".
- `red B9` (a mistyped group): no line, `RESULT PASS (red)`.

Fix (old -> new): replace the whole `red() { # group` function (L168-L188) with:
~~~~text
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
~~~~
and in the header L7-8 `red <group>   the group's FILTER rows ALL fail (a RED commit's proof); groups A1, B1..B5`
-> `red <group>   each FILTER row of the group runs and fails (GREENONLY rows pass; A1 fails with E0432,
B1's sitting row at cargo); groups A1, B1..B5`. Plan L433-434 `\`red <group>\` (the group's FILTER rows
exist and ALL fail; B1's \`none\` row and the GREEN-only rows are expected to pass)` -> `\`red <group>\`
(each FILTER row runs and fails, except A1 (E0432) and B1's sitting row (no such feature), which fail at
cargo; the GREEN-only rows must pass)`.
Run (fake cargo, applied to a `git archive` copy): red A1 (E0432) PASS; red B1 (feature refused, none
row passes) PASS; correct RED B2/B3/B4/B5 PASS (B3 5 PASS lines incl. the GREEN-only row); compile error
B2/B3 FAIL "did not run and fail"; all-pass B1/B2 FAIL; B9 FAIL "no FILTER line". Static gate on a clone
with the fix: `RESULT PASS (static)`, plan check 0 failure(s). Real cargo's B1 refusal text checked:
`error: the package 'mr-gui' does not contain this feature: sitting` (cargo 1.92.0).

### I-2 [author] B1's named mutant for `w14s4_online_binary_lacks_sitting_texts` survives, so B1 STOPs

Location: `design/PLAN_w14s4.md:281-283`.

The plan says removing the `#[cfg(feature = "sitting")]` from "the `texts` module in `lib.rs`" makes the
online binary hold S4-T10. It does not: a const no online code reaches is dropped by the linker. Run on a
scratch crate (`/scratch/cache/w14s4-review-r1/deadconst`, rw's profile, opt-level 0 and 2): a lib with an
un-cfg'd `pub mod texts { pub const T10: &str = "... zzqq unique marker"; pub fn shown() ... }` and a
`main` that never calls it: `grep -a -c 'zzqq unique marker' target/debug/deadconst` = 0 (the rlib holds
it, the binary does not). So the row still passes on the planted mutant, the plan's STOP rule ("a mutant
that survives", L45-46) fires, and B1 cannot finish without the implementer inventing a mutant. (Also
`texts` is `sitting::texts` per L90-91, not a module of `lib.rs`.) Removing every `cfg` instead does not
compile (the Sitting window exists only when `build.rs` sees the feature), so it is no mutant either.

Fix (old -> new, plan L281-283):
old: `Its named mutant: removing the \`#[cfg(feature = "sitting")]\` from the
  \`texts\` module in \`lib.rs\` makes the online binary hold S4-T10 and the row fails;`
new: `Its named mutant: \`std::hint::black_box(mr_codec::app::root::TOSS_RULE);\` planted as the
  first statement of \`child::run_ui_child\` makes the online binary hold S4-T10 and the row fails
  (removing a module's \`cfg\` alone does not: the linker drops a text no online code reaches);`
Run: same scratch crate, `main` = `std::hint::black_box(deadconst::texts::T10);` then the online call:
marker count 1 at opt-level 0 and 2. Static gate on the clone with the edit: unchanged (prose only).

### I-3 [author] Where the `sitting` cfg goes is undecided, and the obvious place fails CI's policy job

Location: `design/PLAN_w14s4.md:80-81` (protocol 5), L90-93 (module tree), L281-282.

Protocol 5 says each new module "is under `#[cfg(feature = "sitting")]`" and L282 puts that cfg on a
module in `lib.rs`. `scripts/check-unwrap-deny.sh:31-34` (policy job, CI L389) fails any `lib.rs` line
that is not blank, a comment or `(pub )?mod name;`: run on the two-line form
`printf '#[cfg(feature = "sitting")]\npub mod sitting;\n' | grep -vE '^\s*(//.*)?$|^(pub )?mod [a-z_]+;$'`
prints the cfg line (= "lib.rs must hold module declarations only"). The gate's `green` mode does not run
this script (I-4), so it surfaces only in CI. The implementer must choose between an outer cfg (fails
policy), an inner `#![cfg]` in `sitting/mod.rs`, or editing the policy script.

Fix (old -> new, plan L80-81):
old: `5. A new hand-written module carries \`#![deny(clippy::unwrap_used, clippy::expect_used)]\` and is under
   \`#[cfg(feature = "sitting")]\`.`
new: `5. A new hand-written module carries \`#![deny(clippy::unwrap_used, clippy::expect_used)]\` and is under
   \`feature = "sitting"\`: \`crates/mr-gui/src/sitting/mod.rs\` starts with the inner attribute
   \`#![cfg(feature = "sitting")]\` and \`lib.rs\` gains the plain line \`pub mod sitting;\`
   (\`scripts/check-unwrap-deny.sh\` refuses any other \`lib.rs\` line); each use of it outside the
   module (the Sitting branch of \`child::run_ui_child\`) carries \`#[cfg(feature = "sitting")]\`.`
Run: scratch crate with `src/sitting/mod.rs` starting `#![cfg(feature = "sitting")]`, `lib.rs` =
`pub mod sitting;`, main's call under `#[cfg(feature = "sitting")]`: builds with and without the
feature; text present only with it (on: 1, off: 0); the plain `pub mod sitting;` line passes the
policy regex. (The architect may prefer the policy-script edit; then it is a `.github`-free script
change with its own self-test plant.)

### I-4 [author] `green` mode claims full CI but skips CI steps the plan lists (gate false PASS)

Location: `scripts/plan-w14s4-gate.sh:222-236` (`green()` steps), header L20-25; plan L451-460.

Plan part 5 says `green` runs, for rw, `scripts/deny.sh --self-test` and the policy job, and for mr
"doc `-D warnings`, vendor-freshness, `manual-mr`, `trace-quote-check.py`, `trace-runs-check.py`", and
"The build's gate is full CI plus the controller's mutation gate". `green()` runs none of: rw
`cargo test --doc` (Linux job, ci.yml L267), `scripts/deny.sh --self-test` (L386),
`scripts/check-unwrap-deny.sh` (L389, the check I-3's cfg placement trips); mr `cargo test --doc`
(mr ci.yml L167), `trace-runs-check.py`, `ci/code-docs-check.sh` (decide job), vendor-freshness,
`manual-mr`; and it runs mr nextest/clippy without CI's `--all-targets --all-features`. The header's
"does NOT cover" names only regtest/Windows/macOS/xvfb. A Part B whose new module lacks the deny line,
or whose `lib.rs` carries a cfg line, gets `RESULT PASS (green)`.

Fix (old -> new):
1. Gate L233-236 old:
~~~~text
  step mr-fmt "$MR_REPO" cargo fmt --all --check
  step mr-clippy "$MR_REPO" cargo clippy --locked --workspace --all-targets -- -D warnings
  step mr-nextest "$MR_REPO" cargo nextest run --locked --workspace --no-fail-fast -j 8
  step mr-trace-quote "$MR_REPO" python3 scripts/trace-quote-check.py
~~~~
new:
~~~~text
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
~~~~
2. Gate header L22 old: `# the coverage author did not list; the regtest, Windows, macOS and xvfb jobs (CI on the head);`
   new: `# the coverage author did not list; the regtest, Windows, macOS and xvfb jobs and mr's
# vendor-freshness and manual-mr jobs (CI on the head);`
3. Plan L457-458 old: `mr: fmt, clippy, nextest on the workspace, doc
   \`-D warnings\`, vendor-freshness, \`manual-mr\`, \`trace-quote-check.py\`, \`trace-runs-check.py\`.` new:
   `rw doctests and \`scripts/check-unwrap-deny.sh\`; mr: fmt, clippy and nextest with
   \`--all-targets --all-features\`, doctests, doc \`-D warnings\` (partA), \`trace-quote-check.py\`,
   \`trace-runs-check.py\`, \`ci/code-docs-check.sh\`.` and plan L463-464 old: `the regtest job, the
   Windows and macOS jobs and the xvfb job (CI on the head);` new: `the regtest job, the Windows and macOS
   jobs, the xvfb job and mr's vendor-freshness and \`manual-mr\` jobs (CI on the head);`
Run: rw clone at 1c2860b: `nix ... develop .# -c bash scripts/deny.sh --self-test` rc 0 ("deny:
self-test passed"); plain `bash scripts/deny.sh --self-test` outside nix rc 101 (no cargo-deny: hence
the nix form); `bash scripts/check-unwrap-deny.sh --static-only` rc 0. mr clone at 08b6ccb7:
`trace-runs-check.py` rc 0, `trace-quote-check.py` rc 0, `ci/code-docs-check.sh` rc 0. Doctest runs:
see the run log at the end of this report. Static gate on the clone: `RESULT PASS (static)`.

### I-5 [author] partA does not run the `fs::` check the plan says it runs

Location: plan L251-253 ("It also checks `grep -c 'fs::' crates/mr-codec/src/app/root.rs` is the number
at `08b6ccb7`") and A3's Done-when (L56); `scripts/plan-w14s4-gate.sh:190-202` has no such check
(`grep -n 'fs::' scripts/plan-w14s4-gate.sh` finds nothing). S4-12's rule (no file function in mr-codec's
root module) is then unchecked while the plan reports it checked: a Part A that adds `std::fs::read` to
`app/root.rs` gets `RESULT PASS (partA)`.

Fix (old -> new, gate L200, insert before the line
`  if grep -rE 'const (NONE_WARNING|TOSS_RULE|ENGRAVE)\b|fn (mask_of_letters|mask_letters)\b' "$MR_REPO/crates/mr-cli/src" >/dev/null 2>&1; then`):
~~~~text
  n=$(git -C "$MR_REPO" show 08b6ccb7:crates/mr-codec/src/app/root.rs | grep -c 'fs::'); m=$(grep -c 'fs::' "$MR_REPO/crates/mr-codec/src/app/root.rs")
  [ "$m" = "$n" ] && pass "partA: app/root.rs has $m fs:: (as at 08b6ccb7)" || fail "partA: app/root.rs has $m fs::, $n at 08b6ccb7"
~~~~
Run (`/scratch/cache/w14s4-review-r1/fscheck.sh`, the two lines with `fail`/`pass`, on an mr clone at
08b6ccb7): `PASS partA: app/root.rs has 0 fs:: (as at 08b6ccb7)`; with
`pub fn w(p: &std::path::Path) { let _ = std::fs::read(p); }` appended: `FAIL partA: app/root.rs has 1
fs::, 0 at 08b6ccb7`.

### I-6 [author] `texts.rs` contents undecided; the gate's texts check contradicts the plan and passes swapped consts

Location: plan L91-93 ("Texts are `pub const T1 ... T32`, `R1 ... R9`, `X1 ... X3`"), plan L448 ("the
`texts.rs` consts equal the spec's `gui` blocks"); gate `texts_check` L145-166.

(a) Undecided: the plan does not say whether T5/T10/T23/T13 are copies or mr-codec's consts (Part A
exists so mr-gui can use them), or what a const holds for an `mr-line` block whose text is a sample
output (S4-T14 holds fingerprint `3c69d3d5`, S4-R1 "you gave 2"). The gate requires a `pub const` for
every T/R/X block and every block line verbatim in `texts.rs`, so an implementer who uses
`mr_codec::app::root::TOSS_RULE`, `screen_fingerprint_line` or the `mr_codec::Error` display (as S4-1,
S4-7 and S4-8 describe the screen doing) fails `build`; one who copies writes dead consts holding sample
fingerprints, and the copy of NONE_WARNING in mr's own escape form (`1\u{2013}2`) still fails (the check
unescapes only `\"` and `\\`). Plan L448 says only `gui` blocks are checked: plan and gate disagree.
Run: a `texts.rs` holding every `gui`/`arch` block plus T11, T12, X3 verbatim (generated from the spec):
current `texts_check` -> `missing line of X2 ...` / `FAIL build: texts.rs differs from the spec's text blocks`.
(b) False PASS: the check only tests that each line occurs somewhere in the file. Swapping
`pub const T29: &str = "Cancel";` / `pub const T30: &str = "Close";` -> `PASS build: texts.rs holds every
spec text line and a const per id`. A swapped Close/Cancel pair labels the button that exits (and
removes the unwritten words, S4-T28) "Cancel"; `w14s4_close_asks` reading the same consts cannot see it.

Fix (old -> new). Plan L91-93 old:
`Texts are \`pub const T1 ... T32\`,
  \`R1 ... R9\`, \`X1 ... X3\` named exactly like the spec's block ids (\`S4-T5\` is \`T5\`), under the
  \`gui\` blocks' provisional wording.`
new:
`Texts: \`texts.rs\` holds a \`pub const\` named
  like the spec's block id (\`S4-T1\` is \`T1\`) for every \`gui\` and \`arch\` block and for T11, T12 and X3
  (mr-cli's prompts, which mr-codec does not export), each equal to its block (a block of several lines
  is one \`&str\` joined by \`\n\`), under the \`gui\` blocks' provisional wording. No other text is copied:
  T5, T10 and T23 are \`mr_codec::app::root::{NONE_WARNING, TOSS_RULE, ENGRAVE}\`, T13 is
  \`mr_codec::error::T22_ROOT_FORM\`, T14 is \`screen_fingerprint_line\`'s line, T21 and T22 are
  \`plate_letters_line\`'s, T24 is \`mr_codec::error::destroy_line()\`, and R1 to R9 are the
  \`mr_codec::Error\` the core returns, shown as S4-7 and S4-8 say.`
Plan L448 old: `the \`texts.rs\` consts equal the spec's \`gui\` blocks;` new: `each \`texts.rs\` const
named above equals its spec block;`
Gate L148-L164: replace the python body between `python3 - "$SPEC" "$f" <<'PY' ...` and `PY` (keep the
first line and the `PY` line; change the pass text to `build: texts.rs holds a const equal to each gui,
arch, T11, T12 and X3 block`) with:
~~~~text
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
~~~~
Run (`$SCRATCH/tc_new2.py` = this body, on the generated `texts.rs`): clean rc 0; T29/T30 swapped rc 1
("const differs ... T29", "... T30"); T8 typo rc 1; T4 deleted rc 1 ("missing const T4"); T2 spelled
with `\u{27}` rc 0. Static gate on the clone: unchanged (build mode only). This is a plan choice; the
architect may instead rule copies for every block (then the gate fix keeps (b) and drops the kind filter).

### I-7 [author] The core-wait design does not compile, and "pumps the event loop" names no API

Location: `design/PLAN_w14s4.md:98-101` ("Names the plan decides", the core wait); row
`w14s4_core_wait_on_exit` L334-336.

`worker::spawn_blocking` requires `D: FnOnce(T) + Send + 'static` (`crates/mr-gui/src/worker.rs:25-29`).
A `done` closure that lowers an `Rc<Cell<usize>>` captures an `Rc`, which is not `Send`: a scratch crate
with that exact signature and closure gives `error[E0277]: \`Rc<Cell<usize>>\` cannot be sent between
threads safely` (`/scratch/cache/w14s4-review-r1/rcsend`). And "Removal pumps the event loop": Slint
1.18.1 exports only `run_event_loop` and `run_event_loop_until_quit` (slint-1.18.1 `lib.rs` L254, L265),
no pump; Removal runs after `run_ui_child`'s loop has returned, when `invoke_from_event_loop` fails and
`done` is dropped (worker.rs L35-36), so a count lowered in `done` never reaches 0 and Removal (no
timeout) hangs. The implementer must redesign the mechanism.

Fix (old -> new, L98-101):
old: `- The core wait (r1-m3): the Sitting state holds a running-core count (\`Rc<Cell<usize>>\`) raised before
  \`worker::spawn_blocking\` and lowered by the \`done\` closure; Removal pumps the event loop until the count is
  0 (no timeout: a core ends with the file call it is in).`
new: `- The core wait (r1-m3): the Sitting state holds a running-core count
  (\`Arc<(Mutex<usize>, Condvar)>\`) raised on the UI thread before \`worker::spawn_blocking\` and lowered
  at the end of the \`work\` closure, on the worker thread after the core's last file call (then
  \`notify_all\`), never in \`done\` (which is dropped once the event loop has ended); Removal waits on
  the condvar until the count is 0 (no timeout: a core ends with the file call it is in).`
Run: the scratch crate with this design (count 1, `work` blocks on a channel, Removal in
`wait_while(|n| *n > 0)`) prints `before release: count 1` then `removal may run: count 0`. Static gate
on the clone: unchanged (prose).

### I-8 [author] Who closes `w14s4-bi-1` to `-4`, and where, is undecided

Location: `design/PLAN_w14s4.md:423-424` and the FOLLOWUPS table L411-421.

Every `w14s4-` entry is in rw's `design/FOLLOWUPS.md` (the checker reads them there; `bi-1` says "Closed
by Part A's GREEN commit"). L423 says each closing GREEN sets the status "on its entry in the repo that
holds it (A-steps in mr, B-steps in rw)": the Part A implementer works only in mr, where no `w14s4-bi-1`
to `-4` entry exists (mr at 08b6ccb7 has none), so they either STOP or leave rw's four lines
`owed-to-build` for ever; no step or gate check closes them.

Fix (old -> new, L423-424):
old: `Each closing GREEN sets \`Status: closed (GREEN <id>)\` on its entry in the repo that holds it (A-steps in
mr, B-steps in rw).`
new: `Every \`w14s4-\` entry is in rw's \`design/FOLLOWUPS.md\`. Each B-step's GREEN sets \`Status: closed
(GREEN <id>)\` on its entries; Part A's entries (\`w14s4-bi-1\` to \`-4\`) are set by B0's commit to
\`Status: closed (GREEN A2/A3, mr <Part A merge sha>)\`. Part A edits mr's own FOLLOWUPS only (S4-E5,
\`w14s4-note-errata\`, \`plan-gate-cargo-doc-warnings\`).`
Run: old text occurs once in the plan; static gate on the clone with the edit: `RESULT PASS (static)`.

## Combined fix check

All fix texts for I-2, I-3, I-4, I-5, I-6 (the plan text), I-7 and I-8 were applied together to a scratch clone at
1c2860b (each old text matched exactly once). I-1's red() rewrite was applied separately. The I-6 texts_check body
was tested separately on a generated texts.rs.
`MR=$(which mr) bash scripts/plan-w14s4-gate.sh static` on that clone: rc 0, "plan check: 27 rows, 7 FILTER,
98 spec units, 98 coverage lines, 32 follow-ups, 0 failure(s)", "RESULT PASS (static)".

## Run log (what I ran, beyond the findings)

- rw at 1c2860b: `cargo test --locked --workspace --doc` rc 0 (3 "test result: ok"). Under nix develop,
  `bash scripts/deny.sh --self-test` rc 0 ("deny: self-test passed"). Outside nix it fails with rc 101 (no
  cargo-deny), so the I-4 step runs it under nix.
- mr at 08b6ccb7: `cargo test --locked --workspace --doc --all-features` rc 0; `trace-runs-check.py`,
  `trace-quote-check.py` and `ci/code-docs-check.sh` rc 0.
- A1 RED as printed: E0432 (unresolved import). OK.
- PE-1 post-edits applied to a scratch spec: the EDIT check passes, and the spec gate gives 195/0.
- A3 doc-line proof: a planted `<n>` gives rc 101 with "unclosed HTML tag `n`"; the clean tree gives rc 0.
- Dead-const linker check (opt-level 0 and 2): an unused `pub const` text does not reach the binary (the basis
  of I-2).
- `Rc` in `spawn_blocking`'s `done`: E0277 (the basis of I-7).

## Minors and Nits

- M-1 [fold 1c2860b] PLAN L376: ITEM 10 still says "the four mr scripts are owed a fix, see the report", but the
  fold's DISP bi-10 makes A3 fix them. Point ITEM 10 at A3.
- M-2 [author] FOLLOWUPS `w14s4-m-catalog-row` still reads deferred-minor, though DISP says it was applied and
  coordinator commit 6e412ce4 closed it.
- M-3 [author] The build mode's pin check accepts any rev that contains 08b6ccb7, not 08b6ccb7 itself. The
  compile then fails closed, so this is not a wrong PASS.
- M-4 [author] green's `1 test run: 1 passed` grep alternation is loose. part4's per-name counts mitigate it.
- M-5 [author] The generation counter (G-15, late results dropped) is read on the worker side, but the plan
  does not say how it is shared across threads (it needs an `AtomicU64` or a copy taken on the UI thread).
- M-6 [author] B1's "first commit" fixes the 2 mr-gui doc errors, so its order against B1's RED commit is
  ambiguous. Say "before the RED commit" or "in the GREEN commit".
- N-1 [author] texts_check has a dead `if kind == "arch"` branch (I-6's replacement body removes it).
- N-2 [author] PLAN L225-226 quotes cargo's unknown-feature error with backquotes. cargo 1.92.0 prints
  `error: the package 'mr-gui' does not contain this feature: sitting` (single quotes).

## Advice lens and create-input summary

- Every printed command in the plan that I could run on base was run in its printed mode: static, the A1 RED,
  the A3 doc proof, the doctests, deny and the trace checks. Build-dependent rows (B1-B5 RED and GREEN) were
  exercised with a fake cargo for the gate logic (I-1). They were not run against a built tree, because nothing
  is built yet.
- Create inputs: each text block of each kind (gui, arch, mr-const, mr-sub, mr-line) has a source named after
  I-6. The sitting directory, words file and letters file come from spec S4-12 and S4-6, unchanged. The mr
  refusals the wallet's request can reach (R1-R9) come from `mr_codec::Error` and are shown per S4-7 and S4-8.
  I found no mr refusal reachable from the Sitting request that a gate item or test row leaves uncovered,
  beyond what I-6 names.
- Deferred minors in touched text, re-graded: M-1 and M-2 stay Minor. Each is bookkeeping text that cannot
  change what an implementer builds.

## Fold accounting

This is r1. All 8 Important findings, 5 Minors and 2 Nits come from the author commits before 1c2860b. One Minor
(M-1) comes from fold 1c2860b (Opus architect, medium effort, E1-E24).

C / I / M / N = 0 / 8 / 6 / 2
