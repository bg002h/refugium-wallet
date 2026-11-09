Fold complete: I-1..I-3 tests applied; 9 Minors/wording items filed deferred-minor by the controller (finisher STOP on brief gaps resolved: WORDING_REVIEW.md lives in mr, so wording items carry an owed note).
# Fold: Preset whole-diff s2 I-1..I-3 tests (brief fold-preset-wholediff.md)

Worktree /scratch/cache/build-preset, branch build/preset-multi-role, base HEAD 3c94498. Nothing committed, nothing pushed.
Logs: /scratch/cache/preset-fold-logs/

## Applied (uncommitted, crates/refugium-view/tests/create_round.rs only)
- I-1: `    // No seat keeps a letter that no kit holds now.` + `    assert_eq!(m.seat_letter(1), None);` after the `assert!(m.kit_letters(bob, Role::Cosigner).is_empty());` in pm_preset_change_unticks_cosigner (the single occurrence in that test).
- I-2: `toggle_kit_letter(bob, Role::Cosigner, 'C');` replaced by the `for l in ['A', 'C', 'P']` loop; expected Heir hints now four lines A, C, M, P, each in the existing sentence form (letter substituted).
- I-3: pm_s2_review_ordering appended, copied by line range (report lines 45-90) from whole-diff-preset-s2.md.

## RED rows (plant in src/create/mod.rs, run, revert with git checkout of that file, rerun)
- I-1 plant: delete `self.letter_loss();` after the Co-signer untick loop (step1_changed). FAIL pm_preset_change_unticks_cosigner (left Some('M'), right None). Revert: PASS. Logs i1-red-fail.log, i1-red-pass.log.
- I-2 plant `'A'..='O'`: FAIL pm_letter_one_set_per_row. Plant `'B'..='P'`: FAIL. Unplanted: PASS. Logs i2-red-fail-A-O.log, i2-red-fail-B-P.log, i2-red-pass.log.
- I-3 unplanted: PASS pm_s2_review_ordering (i3-unplanted-pass.log).
- I-3 G5 (delete `out.sort_by_key(|(l, _, _)| *l);`): FAIL (i3-G5-fail.log). Revert, src clean.
- I-3 G2 (`let under = [Role::Cosigner, Role::Heir]` -> `[Role::Heir, Role::Cosigner]`): FAIL (i3-G2-fail.log). Revert, src clean.
- I-3 G14: NOT RUN. See STOP.

## STOP (question for coordinator)
The s2 report gives G14 only in prose: "put the heir notice before the letter notices in row_notices (mod.rs:2701-2709)". It gives no exact replacement text. The current order in row_notices is: seeds notice, unused letter notices, then the heir notice. Moving the heir block above the `notices.extend(unused ...)` call is one reading, but it is a choice of edit. Per the brief I did not pick one. Please give the exact G14 replacement text (old and new strings) or confirm the edit to use.

## Not done (held behind the STOP)
- FOLLOWUPS / WORDING_REVIEW filing (brief item 4).
- Full workspace nextest, clippy --all-targets -D warnings, plan-preset-gate.sh green.
- Commit and push.

## Checks run
- create_round full binary: 123 passed, 0 failed (create_round.rs edits only). Log create-round-full.log.
- cargo fmt --check: exit 0. Log fmt-check.log.
- git diff of crates/refugium-view/src after each revert: empty.


## Finish (second folder run; controller G14 pair folded in)

Outcome: STOP before the fold commit. The I-1..I-3 test edits pass every gate, but brief item 4 cannot be applied exactly, so the edits are left uncommitted and nothing is pushed. Undrafting and merging were not attempted.

### Gates (worktree, uncommitted test edits only; `git diff -- crates/refugium-view/src` empty)
- `cargo nextest run --workspace --locked -j 8`: rc 0. `Summary [179.446s] 837 tests run: 837 passed (4 slow), 15 skipped`. Log fold-nextest-workspace.log.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: rc 0. Log fold-clippy.log.
- `cargo fmt --check`: rc 0. Log fold-fmt.log.
- `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green`: rc 0, `RESULT: 0 failure(s)`, its own nextest `Summary [130.124s] 837 tests run: 837 passed (2 slow), 15 skipped`. Log fold-plan-gate-green.log. Deviation: the brief's command omits `FOLLOWUPS=`; the script exits 2 without it, so the printed form from the script header was used.

### RED pairs (from the first folder run above, re-checked against the logs)
- I-1, plant deletes `self.letter_loss();` after the Co-signer untick loop: FAIL pm_preset_change_unticks_cosigner (i1-red-fail.log); PASS unplanted (i1-red-pass.log).
- I-2, plant `'A'..='O'`: FAIL pm_letter_one_set_per_row (i2-red-fail-A-O.log). Plant `'B'..='P'`: FAIL (i2-red-fail-B-P.log). PASS unplanted (i2-red-pass.log).
- I-3, unplanted: PASS pm_s2_review_ordering (i3-unplanted-pass.log). G5 (delete the `out.sort_by_key` line): FAIL (i3-G5-fail.log). G2 (Heir-first `under`): FAIL (i3-G2-fail.log).
- I-3, G14 (controller run; heir notice moved before the letter notices in row_notices): FAIL pm_s2_review_ordering (g14-plant.txt). Reverted: PASS (g14-unplanted.txt).

### STOP (questions for the coordinator; not chosen by the folder)
1. Brief item 4 wording lines: `design/WORDING_REVIEW.md` does not exist in this repository. It is not in `git ls-files`, not in any commit on any branch, and not in the coordinator worktree. The two lines (s1 N1 and s2 N-1) have no target file and no line format to copy. Which file, in which repository, and the exact line text?
2. Brief item 4 FOLLOWUPS entries: the brief gives the owner text and the Minors, but not the entry slugs, the `Tier:` value, or the `Owed:` text. Format is copied from the newest deferred-minor entry in design/FOLLOWUPS.md. Seven entries are in scope: s1 M1, M2, M3; s2 M-1, M-3, M-4; s2 N-2 (s2 M-2 cited once with s1 M2). Please give the slug and `Tier:`/`Owed:` text for each, or confirm the source-text transcription.
3. The new entries have `Owning phase: Preset follow-up (...)`, which names Preset. `scripts/plan-preset-check.py` section 5 then requires a `DISP <slug> park <owner>` (or `apply <group>`) line for each in design/PLAN_preset_multi_role.md, in the same commit. The brief's owner text would be the `park` owner. Confirm park with that owner text.

### Not done
- Fold commit `fold: Preset whole-diff s2 I-1..I-3 tests; Minors filed`: held. Its message says "Minors filed", which is not yet true. The test edits stay uncommitted in crates/refugium-view/tests/create_round.rs.
- Push: not done, because the fold commit does not exist.
- Undraft or merge: not done, and not requested for this step.

Counts: 0 C / 1 I / 0 M / 0 N


## Finish (controller)
- Filed 9 FOLLOWUPS entries (preset-wd-*) with DISP park lines; plan gate green RESULT 0 failure(s); fold commit made.

0 C / 0 I / 0 M / 0 N (fold; the earlier I was the brief gap, resolved)