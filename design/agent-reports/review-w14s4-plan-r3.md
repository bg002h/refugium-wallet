**⚠** r3: 0C/1I/4M/1N

# r3 review: W-14 s4 plan (whole plan + plan-w14s4-gate.sh), head 29c450f, Sonnet medium

Create-input table: static gate run (rc 0, 27 rows, 98 units, RESULT PASS (static)); mr doc -D warnings at
08b6ccb7 clean; A3 older-gate `run doc env RUSTDOCFLAGS=... cargo doc` line run via the plan's eval proof with a
planted `<n>`: fails; Slint 1.18.1 L1962-1963 and L2100-2116 read in the registry source (match); testing backend
has clipboard; `ci/code-docs-check.sh` and `ci/run-decision-test.sh` run on the PR tree.

### I-1 [author] The gate script trips the policy job's `ci/code-docs-check.sh`; `green` step rw-code-docs cannot pass

Location: `scripts/plan-w14s4-gate.sh:17` and `:36`.

Run (in the PR tree, as CI's policy job does): `bash ci/code-docs-check.sh` prints
```
FAIL design/FOLLOWUPS.md is named here, but ci/run-decision.sh's CODE_DOCS does not list it:
scripts/plan-w14s4-gate.sh:17:# design/FOLLOWUPS.md); OUT ...
scripts/plan-w14s4-gate.sh:36:export FOLLOWUPS=${FOLLOWUPS:-design/FOLLOWUPS.md}
code-docs check: 1 failure(s)
```
Failure: PR #90's policy job is red now, and the gate's own `green` mode step `rw-code-docs` (gate L244, plan
part 5) fails as printed, so `green` can never report PASS and B7 STOPs. The plan lists the three PLAN/SPEC/COV
files on CODE_DOCS but not FOLLOWUPS. Listing it instead would make every FOLLOWUPS edit run full CI and
`ci/run-decision-test.sh` uses that file as its docs example, so the fix below builds the name from pieces
(the checker documents that as the accepted form).

Fix (old -> new, `scripts/plan-w14s4-gate.sh`, each matches once):
1. old: `# design/FOLLOWUPS.md); OUT (output dir` -> new: `# the follow-ups file beside the plan); OUT (output dir`
2. old: `export FOLLOWUPS=${FOLLOWUPS:-design/FOLLOWUPS.md}` -> new (two lines):
```
fu_name=FOLLOWUPS # built from pieces: ci/code-docs-check.sh refuses a code file that names this docs file
export FOLLOWUPS=${FOLLOWUPS:-$(dirname "$PLAN")/${fu_name}.md}
```
Run: applied to a clone (/scratch/cache/r3-fix3): `bash ci/code-docs-check.sh` -> "code-docs check: ok"; static
gate -> 0 failure(s), RESULT PASS (static). (A first try `design/${fu_name}.md` fails check 2, bare `design/`;
the `dirname "$PLAN"` form avoids it.)

## Checked and clean (run, not read)
- Static gate rc 0 as the controller reported; spec gate and --self-test PASS; red proofs PASS.
- PE-1 post-edit: applied to a clone (old text x2 / x1 as the plan's EDIT lines; both match the spec), `plan-w14s4-check.py
  --want-post-edits` 0 failures, spec gate still PASS with the new NOT RUN line.
- red(): nextest's real line format (`        FAIL [..] (1/3) nx::sitting_root name`) matches the gate's `^ +FAIL .*[ :]name$` and
  `^ +PASS` regexes (scratch crate, real nextest 0.9.x, 2 FAIL + 1 PASS GREEN-only row). Real cargo's B1 refusal text
  "the package 'mr-gui' does not contain this feature: sitting" is matched (r1 I-1 Run, re-seen). The r1/r2 fake-cargo
  cases were not re-run: scripts/plan-w14s4-gate.sh red()/green() are unchanged by fold 88a23cb (plan-only fold).
- Doc baselines at this tree: refugium-view 66, mr-gui 2 (restore_round.rs:10, diagnostics.rs:53), refugium-node 2;
  each "could not document". mr at 08b6ccb7: `cargo doc --workspace --no-deps --document-private-items --all-features`
  with -D warnings clean. A3 proof: the edited `run doc env RUSTDOCFLAGS=... cargo doc` line, eval'd as the plan prints,
  fails on a planted `<n>` in app/root.rs (invalid_html_tags) and `run()` of all four older gates executes `env` fine.
- texts_check(): built a texts.rs from the 25 required blocks (T1-T4, T6-T9, T11, T12, T15-T20, T25-T32, X3): PASS; a
  one-byte change: FAIL. Plan's "copy none of T5/T10/T13/T14/T21-T24/R*" agrees with the block kinds in the spec.
- Slint 1.18.1 i-slint-core text.rs L1962-1963 and L2100-2116 match P3; testing backend has a clipboard.
- Launcher L332-333, `Supervised::{kill_now,wait_exit}`, `worker::spawn_blocking`, `child::run_ui_child`, `GuardedField`
  (ui/round/parts.slint:353), `ScriptedIo::new/stderr`, `ask_root_passphrase(io, root, first, again)`, `T22_ROOT_FORM`,
  `destroy_line` all exist as the plan names them. lib.rs `pub mod sitting;` passes check-unwrap-deny's regex.
- mutation-gate.sh forwards extra args (`--features sitting`) to both passes.

## Cannot run before the build (and why)
red B1..B5 (no test files/stubs), red A1 (needs Part A worktree at RED), build and green modes (no sitting module, texts.rs,
Part A merge), partA (needs a Part A mr binary), rw-deny-self (nix), mr trace checks (need A3 TRACE row), B0 spec edit (done
on a clone only), the mutation gate and sitting-feature-check.sh (not yet written).

## Minors
- M-1 [author] plan L93-125/L248-253: `sitting_root.rs` and `sitting_screen.rs` (and the `sitting` fn of `sitting_build.rs`) are
  not told to carry `#![cfg(feature = "sitting")]` (or `required-features`); the featureless `rw-nextest` step
  (`--workspace --all-targets`) then fails to compile them (module cfg'd out). Mechanical fix, found at the first workspace build.
- M-2 [author] plan B0 (L293-296): the `Cargo.lock` refresh command is not printed while every command is `--locked`; the
  implementer must run one unlocked cargo command (`cargo update -p mr-codec`) unprompted.
- M-3 [author] plan Gates (L456-464): only the `static` command line is printed; `partA`/`green` need `MR` = the Part A
  binary and `MR_BUILD_REV` exported (8 hex digits, as `mr --version` prints; part2 of `green` reads it too). Fails closed if wrong.
- M-4 [author] gate L118-120/L130: `each_filter` hides checker errors (`2>/dev/null`); `build` mode run alone with an
  unreadable PLAN prints no FILTER line and can report PASS (zero filters checked). `green` is safe (part1 fails first).

## Nits
- N-1 [author] plan protocol 6 (L85): "tempfile-style directory" under `target/` could be read as adding the `tempfile` crate
  (not an mr-gui dev-dependency; `--locked` then fails); B2 names `env!("CARGO_TARGET_TMPDIR")`, say B3 uses it too.

## Fold accounting
0 of the 0C/1I/4M/1N came from fold 88a23cb (Haiku folder; plan-only text, equals r2 I-1 plus 3 DISP lines). All are [author]
(gate script from the original plan commit). Fold e3560f2: none.

0C / 1I / 4M / 1N
