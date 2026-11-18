# Fold of W2 plan review r1 (judgement fold)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Worktree `/scratch/cache/wt-rw-w2-plan`, branch `plan/w2-mr-gui-sitting`, from head 4ac0b54.
Source: `design/agent-reports/review-w2-plan-r1.md`.

## Applied

- I-1: the three edits as written (spec :78, spec row `w2_page_all_records`, TSV line 33 with `w2p_page_texts` added).
- I-2 (Brian ruled (B), 2026-11-18): spec §W2-9 gains "Current while no path result exists" (plan STOP-P6); the §W2-5
  parenthetical and TSV quote replaced as written; row `w2_stale_on_change` (a) now names the window; plan STOP-P6 section
  (rulings count "five" -> "six"), "Test seams" window sentence, L16 (adds the rename and the window), the A6 "RED fails
  because" cell for `w2_stale_on_change`. Cases of the report's table: not Synced with the anchor call running, and Synced
  with step 3's call and the anchor call both running, are both the window; the first call back ends it. Not decided here
  (left to M-1, deferred): a call that comes back with code 1 or 2 (no paths).
- I-3, I-4, I-5 (three plan edits), I-6: exact texts at their anchors.
- I-7 (Brian ruled (a)): spec refusal 1 line as written; L1 third case at plan (one cell for the setup, one for the expected output).
- Spec line numbers moved (new paragraph); every TSV line number was re-derived from the quotes by script and three rows added
  (two for the window, one for the I-7 clause). Row texts otherwise unchanged.
- Minors M-1..M-6 and Nits N-1..N-5: `design/FOLLOWUPS.md` entries `w2-r1p-m-1..6`, `w2-r1p-n-1..5`, `deferred-minor`, owning
  phase "W2 build", each quoting its report line; the plan's FOLLOWUPS naming list (required by the checker) names them.

## Runs

- Gate (`/scratch/cache/wt-rw-w2-plan-fold-gate.log`): `RESULT ok (static)`; spec gate 0 failure(s); plan-w2-check.py RESULT ok;
  code-docs-check ok.
- A2 RED probe (copy of the worktree at the old pin 3815bb4e, `w2_sitting.rs` with `use mr_codec::sitting::plan;`), the row's
  printed command: rc=101, `error[E0432]: unresolved import \`mr_codec::sitting\`` and `could not compile \`refugium-view\` (test "w2_sitting")`
  (log `/scratch/cache/fold-w2-probe/old.log`).
- I-5 probe (copy at mr 5c4f5966, the reviewer's Cargo.toml and lock): `create_round --no-run` rc=101 `E0027 ... root_record`
  before; after the I-5 edit `cargo nextest run --locked -p refugium-view --test create_round -E 'test(=create_request_fields_exhaustive)' -j 8`:
  `1 passed, 124 skipped` (logs `/scratch/cache/fold-w2-probe/new-before.log`, `new-after.log`).
- I-2's and I-7's new expectations are plan/spec text with no code to run; the gate checks their coverage lines.

## Wording note for the controller

The new §W2-9 paragraph is my placement wording of the ruling; it reads "S4's path wait line" for Mint's reason, as Brian's ruling
and the report's (B) do.

C / I / M / N: 0 / 0 / 0 / 0 (a fold, no new findings)
