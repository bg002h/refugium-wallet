# Author report: FIX_xr_send_stale_review (rw-7)

Branch `fix/xr-send-stale-review`, base `ec0c90880921b209497a8287f3780c60782216b8`. Head sha: see the final commit message of the push (the report cannot hold its own sha). Files: `design/FIX_xr_send_stale_review.md`, `scripts/xr-send-stale-review-fix-gate.sh`, this report. No production code on the branch.

**STOP-1 for the architect (undecided product point, not built): a good Refresh that leaves the From member FEWER confirmed outputs but some left.** The code keeps the Review, Save and PSBT (the member is still listed), and the PSBT may spend a gone output (fails at broadcast; no funds lost). The spec, STOP 1(b) and the ruling do not decide it. The FIX is built for the ruled case only (none left); FOLLOWUPS entry F3 in the FIX records the question. If the architect rules "drop", row `stop_1_refresh_from_member_returns_shows_review` changes with it.

## Gate results (run once to a file, grep)

`FIX=design/FIX_xr_send_stale_review.md nix develop .# -c scripts/xr-send-stale-review-fix-gate.sh all` (log `/scratch/cache/gate-stale/all1.log`, tree dir `/scratch/cache/gate-stale/all1`):
- `ok   RED-1 new rows: fails (5 tests run: 1 passed, 4 failed ...)`: four rows fail for their stated reasons (`no Review` x2, `gone: no Review`, `no Saved lines`); the guard `stop_1_refresh_same_outputs_keeps_review` passes on the base.
- `ok   RED-2 stop_1_ family: fails (9 tests run: 5 passed, 4 failed)`
- `ok   GREEN RED-1 new rows: 5 tests run: 5 passed`; `ok   GREEN RED-2 stop_1_ family: 9 tests run: 9 passed`
- `ok   PVIEW: fails (5 tests run: 1 passed, 4 failed)`; `ok   PPSBT: fails (5 tests run: 3 passed, 2 failed no PSBT held out)`
- CI jobs on the proof tree, all `ok`: fmt, nextest (1059 tests run: 1059 passed), nextest-sitting (334 passed), doc, clippy, clippy-sitting, clippy-windows, clippy-regtest, regtest-release-graph, regtest-no-dep-enables, deny-self-test, codec-check (+self-test), sitting-feature-check (+self-test), unwrap-deny (+plant), run-decision-test, code-docs-check (and on this checkout).
- `RESULT: 0 failure(s)`

Self-test (`/scratch/cache/gate-stale/self1.log`): exits 1 as designed: `ok PVIEW (broken row): fails (5 tests run: 2 passed, 3 failed)` then `FAIL PVIEW (broken row): stop_1_refresh_from_member_gone_drops_review should fail`, `RESULT: 1 failure(s)`.

## Case table (holder-visible; each decided cell has a row)

| Refresh | holder sees | row |
|---|---|---|
| fails / not amounts | Send disabled; Review back after a good Refresh listing the member (unchanged) | `stop_1_balance_refresh_hides_then_restores` (existing) |
| good, outputs unchanged | Review, Save, PSBT unchanged | `stop_1_refresh_same_outputs_keeps_review` (guard) |
| good, fewer outputs, some left | UNDECIDED (STOP-1) | none |
| good, none left, no member has any | From "No member has confirmed funds yet." (existing text), no Review/Save, Build disabled, `psbt()` None | `stop_1_refresh_from_member_gone_drops_review` |
| good, none left, other members have | From lists them, none chosen, no Review/Save, Save writes nothing | `stop_1_refresh_other_member_left_drops_review` |
| later good Refresh lists the member again | the SAME Review/Save/PSBT return, From chosen, Build enabled, no new Build | `stop_1_refresh_from_member_returns_shows_review` |
| as "none left" after a save | "Saved to" lines go and return with the Review | `stop_1_refresh_from_member_gone_hides_saved_lines` |

## Decisions taken from the code and spec (not STOPs; the architect may overrule)

- D-1 Hide, not drop: `view` and `psbt` skip a `Shows::Built` while `chosen` is None; `result` is never cleared. Reason: STOP 1(b) as ratified says "nothing is dropped" and the ruling adds only an exception to "shown again"; an output Core stops listing can come back (evicted spending tx, reorg). This decides the "later Refresh shows coins again" cell. It is coupled to STOP-1: if the architect drops in the fewer-outputs case, this cell should be re-asked.
- D-2 `Shows::Text` and `Shows::Change` results (refusals) are unchanged; they name no output.

## Proposals

- **P-1 (proposed)**: spec sentence in §12.3 (FIX section 3, S1): "A Balance Refresh drops nothing: while Send is disabled the Review and Save are not shown, and after a good Refresh they are shown again, unless the From member has no output of 1 or more confirmations left in Balance's latest read; then they are not shown until a good Refresh lists that member again." The spec is silent on a Refresh after Build today (STOP 1(b) lives only in FOLLOWUPS). No row depends on its wording. The architect may reword it or leave the spec silent.
- No new holder-visible text: the only text in the new state is the existing `FROM_NONE_TEXT`.

## Not run / not covered

Windows job, xvfb job, regtest job (no regtest row or Core call changes), G-13 workflow (CI on the head); spec delta and FOLLOWUPS edits (prose, applied in the GREEN commit); a window-level mr-gui row (the rows pin `SendView` and `psbt()`); a Refresh during a running Build; a saved file already on disk. The FIX document's block text was generated from the diffs that the gate applied; the gate extracts them from the document, so the document is what was run.

Note: the machine load was 140 to 240 during the run, so the gate took about 90 minutes.

## After architect s1

- STOP-1 answered: architect xr-send-stale-review-s1 ruled Q1 (b); the fewer-outputs case is built in this FIX under one rule, with the new line COINS_GONE_TEXT.
- D-1 answered: Q2, hide not drop, stands for both cases; the same Review returns when a later read lists every spent output again.
- P-1 answered: accepted, reworded (FIX section 3, S1); the folded FIX and gate are in fold-xr-send-stale-review-s1.md.

0 C / 0 I / 0 M / 0 N (author report; one STOP, one proposal).
