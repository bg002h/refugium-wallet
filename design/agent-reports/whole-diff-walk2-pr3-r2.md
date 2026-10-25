# Walk-2 PR 3 focused review r2 of the r1 fold (M-1, M-2, N-1)

Reviewer: Opus, medium. Scope: `git diff 831e44b..32a35c4` only (fold 6f1413c, FOLLOWUPS
aec9380, fold report 32a35c4). Brief: `coordinator/briefs/walk2-pr3-whole-diff-r2.md`.
Worktree `/scratch/code/shibboleth/rw-build-walk2-pr3-r2` at 32a35c4; every mutant reverted
(`git status` clean after each).

**Counts: 0 C / 0 I / 1 M / 0 N.**

## Answers to the one question

- **M-1 (r1): closed, with a residual gap (r2 M-1 below).**
  - r1 mutant (`saved_path = self.minted.as_ref().and_then(...)`): FAIL at
    create_round.rs:3371 ("a Mint giving another card drops it").
  - `saved` mutant (`let saved = self.minted.as_ref().is_some_and(|m| m.saved)`): FAIL at
    :3372 (`todo()[0]` is not `TODO_SAVE_LINE`). So the `TODO_SAVE_LINE` assertion is a live
    check of the card's saved state, and using the existing const is correct (it is the
    line §8.3 shows while the card is unsaved, also pinned at :3214).
  - `same_card` always true: FAIL at :3371.
  - `same_card` compares only `set_id`: PASS, and the whole refugium-view suite passes too
    (382/382). See r2 M-1.
  - `same_card` compares only `strings`: PASS; equivalent code (the strings are the card),
    not a finding.
  - `Fake::OtherCard` is declared in `crates/refugium-view/tests/create_round.rs`, an
    integration test, so it cannot reach a product build. The only other change is one arm in
    `Recorder`'s exhaustive match; no other test queues it, so no other test's meaning changes.
    After it, the test re-mints the example card and saves to `c.txt`, so the closing
    `set_name` check still clears a real path (passes on the fold).
- **M-2 (r1): closed.** Run on copies of FOLLOWUPS line 1308 (139 checks; one FAIL line where
  noted):
  - ok: `owed-to-build`, `closed (ee08048)`, `closed (ee08048b4a)`, the full 40-char sha.
  - FAIL (exit 1): `closed (831e44b)` (a real commit, not item 12's GREEN), `closed (deadbee)`
    (no such commit), `closed (ee0804)` (6 chars), `closed (ee08048c)` (wrong tail),
    `closed (EE08048)`, a 41-char sha.
  - The `git cat-file` conjunct can fail on its own: with `GIT_DIR` set to an empty repo,
    `closed (ee08048)` FAILs. The script is not in any workflow (only the plan gate and local
    runs, from the repo root), so a shallow CI clone is not a concern.
  - The fold also replaced `bi.group(1)` with a guard, so a missing section now FAILs instead
    of crashing.
- **N-1 (r1): closed; the comment is true.** With line 1357 set to `connected(100)`, the test
  fails at :1372 with left 6, right 4. The two extra lines are the `warning: tip height 100 ...
  disagree` and `warning: this release's anchor is ... days old` lines.
- **Outside the three:** no other changes. The diff touches only `tests/create_round.rs`,
  `scripts/spec-walk2-pr3-check.py`, three status lines in FOLLOWUPS (the design-concern line
  is unchanged) and the fold report.

## Findings

- **M-1** [fold 6f1413c]: `Fake::OtherCard` differs from the example card in every field (set
  id, digest, strings). So the new check does not pin which fields make "another card". The
  mutant `same_card` = `v.set_id == c.set_id` passes all 382 refugium-view tests. That is
  plausible wrong code: mr1 says "the own-wallet field and the horizon leave the set id" and
  that the digest "identifies an engraving where the set id cannot". So two different cards
  can share a set id, and with that mutant a re-Mint of such a card would keep "Saved to" and
  the saved state for a file that holds the old card. The product code is correct (it compares
  all three fields), so this is a coverage gap: Minor. Fix if wanted: give `OtherCard` the
  example's set id, with another digest and other strings.

## Fold accounting

1 of this round's 1 C/I/M/N (the M) comes from the r1 fold commit 6f1413c. Its author was the
fold implementer; the fold report does not name the model or effort. 0 come from aec9380 or
32a35c4.
