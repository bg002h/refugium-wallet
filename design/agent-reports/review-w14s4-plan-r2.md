**⚠**  r2: 0C/2I/2M/1N

# Review r2: W-14 stage 4 plan (rw#90, head b33f239, fold e3560f2)

Scope: `git diff 58cc225 e3560f2` plus touched text. Fold author: Haiku transcription + controller rulings
(model/effort of the r1 fix texts: Opus r1 reviewer). Of the findings below, I-1, I-2 and M-1 trace to
the fold e3560f2 (I-1/I-2 are gaps in the r1 I-7 fix text that the fold copied faithfully); M-2, N-1 are [author].

## Resolution of r1 I-1..I-8
- I-1 red(): fold text byte-equal to r1's. Run with a fake cargo (HOME=scratch, nextest-style PASS/FAIL
  lines) on a `git archive` copy: red B2/B3/B4/B5 PASS (B3 shows the GREEN-only row passing), red B1 prints the
  GREEN-only PASS and (fake emits no cargo refusal) the expected FAIL for the sitting row, red A1 FAIL without
  E0432. Header (controller two-line text) and plan "Modes" text (whitespace-normalised) read correctly. Resolved.
- I-2 mutant: resolved (`child::run_ui_child` exists, crates/mr-gui/src/child.rs:140; mr-gui depends on mr-codec).
- I-3 cfg placement: resolved; inner `#![cfg]` first line then the deny line satisfies check-unwrap-deny.sh
  (DENY_LINE is a whole-line grep; `lib.rs` line `pub mod sitting;` passes its regex).
- I-4 green steps: resolved; every added step's command exists (mr scripts/trace-runs-check.py,
  ci/code-docs-check.sh at 08b6ccb7; rw CI runs deny.sh self-test under `nix develop`); mr's flags match mr ci.yml L160-L272.
- I-5 partA fs:: check: resolved; `app/root.rs` exists at 08b6ccb7 with 0 `fs::` (git show, grep -c = 0).
- I-6 texts check: resolved. I extracted the python, generated a texts.rs from the spec (25 gui/arch/T11/T12/X3
  blocks, Rust-escaped): rc 0; altering T8: "const differs from the spec block T8", rc 1. All spec kinds
  (gui, arch, mr-const, mr-sub, mr-line) checked against the plan prose: the mr-* kinds other than T11/T12/X3 are
  correctly excluded (X1/X2 "appear nowhere", spec L1092).
- I-7 core wait: compiles as a type, but see I-1 and I-2 below (new defects in the folded text).
- I-8 FOLLOWUPS closure: resolved with one residual contradiction (M-1).
- Static gate re-run on e3560f2: `RESULT PASS (static)`, 27 rows, 7 FILTER, 98/98, 39 follow-ups, 0 failure(s).

## Findings

### I-1 [fold e3560f2] core count is lowered at the end of `work`, so a panicking core (or a failed thread spawn) leaves it raised and Removal waits forever
Location: design/PLAN_w14s4.md:106-110 (core wait). `worker::spawn_blocking` (crates/mr-gui/src/worker.rs:25-41)
runs `work()` with no `catch_unwind`; if `Builder::spawn` fails (`Err(WorkerError::Spawn)`) the closure is
dropped without running. The plan raises the count "before `worker::spawn_blocking`" and lowers it "at the end of
the `work` closure": in both cases the lowering never executes, and Removal "waits ... until the count is 0 (no
timeout)". The user's exit then hangs and the sitting directory (holding the typed words/passphrase files) is
never removed: an unmet S4 removal guarantee. Also, with `deny(clippy::unwrap_used)` in force, `Mutex::lock()`
needs a stated poison handling (after a panic the mutex may be poisoned) - an implementer choice.
Run: scratch rustc program (naive lower-at-end after a panic: `count=1 timed_out=true`; Drop guard with
`unwrap_or_else(PoisonError::into_inner)`: `count=0 timed_out=false`).
Fix (old -> new, PLAN L106-110, matches once; applied to a git clone of e3560f2, static gate `RESULT PASS (static)`):
old: `raised on the UI thread before \`worker::spawn_blocking\` and lowered
  at the end of the \`work\` closure, on the worker thread after the core's last file call (then
  \`notify_all\`), never in \`done\` (which is dropped once the event loop has ended); Removal waits on
  the condvar until the count is 0 (no timeout: a core ends with the file call it is in).`
new: `raised on the UI thread before \`worker::spawn_blocking\` and lowered
  by a guard value moved into the \`work\` closure whose \`Drop\` lowers it and calls \`notify_all\` (so a
  core that panics, or a thread that never starts, still lowers it), after the core's last file call,
  never in \`done\` (which is dropped once the event loop has ended); every lock uses
  \`unwrap_or_else(PoisonError::into_inner)\`, never \`unwrap\`. The count is \`sitting::dir::CoreCount\`
  (\`Clone\`): \`CoreCount::spawn(&self, work, done)\` raises it, wraps \`work\` with the guard and calls
  \`worker::spawn_blocking\`; \`CoreCount::wait_idle(&self)\` waits on the condvar until it is 0 (no timeout:
  a core ends with the file call it is in); \`dir::remove_when_idle(&CoreCount, &Path)\` calls \`wait_idle\`
  and then removes the directory. \`w14s4_core_wait_on_exit\` uses exactly these three.`
(The names are the reviewer's proposal; the second half closes I-2.)

### I-2 [fold e3560f2] the B3 RED row `w14s4_core_wait_on_exit` has no API to call (implementer must choose)
Location: design/PLAN_w14s4.md:352-354 with L106-110. The row says "with one running core (a closure that blocks
on a channel), the removal does not run until the count is 0", but the plan names no function that raises the
count, spawns a core, or performs the wait-then-remove; other B3 rows name theirs (`dir::start`, `start_with`,
`run_with`). A RED row must stub a signature to panic "not implemented", and the test must compile against it;
the implementer (Sonnet) must invent the API, and mr-gui's per-test-file helper convention gives no hint.
Fix: the same replacement text as I-1 (it names `CoreCount::spawn`, `wait_idle`, `dir::remove_when_idle`); if
the architect prefers other names, any three names fixed in the plan text close it.

## Minors
- M-1 [author, touched by fold] PLAN L377 "B6 ... sets each FOLLOWUPS closing status below" contradicts the folded
  L441-444 ("Each B-step's GREEN sets ... on its entries"; bi-1..-4 by B0; bi-10/-11 by the plan gate). Reword L377
  to "B6 sets bi-6 and bi-7".
- M-2 [author] gate `red()` L: `each_filter | grep -q ...` under `set -o pipefail` can take SIGPIPE (status 141) and
  print the false "no FILTER line" FAIL if the producer wrote after grep exited; output is one small write so I could
  not trigger it (all groups ran); fails closed. Use `each_filter | grep '^FILTER ' >/dev/null`... 

## Nits
- N-1 [fold e3560f2] PLAN L469-470 "each `texts.rs` const" line break leaves `named above equals its spec block`
  unindented at column 0 in the list item (renders fine in markdown).

## Advice lens / create-input
No printed command or card text changed. Printed commands re-run: `MR=$(which mr) bash scripts/plan-w14s4-gate.sh
static` PASS; `red <group>` as above with fake cargo; red A1/B1-sitting rely on real cargo text (E0432; "does not
contain this feature: sitting"), verified by r1 on cargo 1.92.0 and not re-run here (nothing built).
Not covered: partA/build/green (not runnable).

C / I / M / N: 0 / 2 / 2 / 1
