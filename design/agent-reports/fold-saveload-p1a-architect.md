**⚠ STOP: the architect report leaves open which coverage-map lines the 4 new rows join; the GREEN commit is not made.**

# Fold of the architect's P1a ruling (rw#86, branch build/saveload-p1)

Done and pushed: commit 36b6990 `RED P1a-fold` (plan fold: row index, FILTER P1a, Rows table, Q5 a/b/c cells,
protocol step 2; the 4 rows; seams `Fail::Stat`, `Fail::StatAfterTmp`, `Fail::SyncDir`; Q5(b) asserts).
RED output is in that commit's message: Q2's row `slp1_create_stat_error_fails_closed` fails on the unchanged code
(leg b: "expected Write, got Ok(())"); the other three rows and Q5(b) fail under their named plants (reverted).

Uncommitted in the worktree: the Q2 `match` in `OpenFile::create` and the three doc comments (file.rs). With them,
`cargo nextest run --locked -p refugium-view --test save_file` is 29 passed, 0 failed.

## The STOP
`FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh green-group P1a` prints `RESULT: 1 failure(s)`:
"index row <r> is used by no coverage line" for 4 rows (`slp1_save_unknown_item_changed`,
`slp1_create_stat_error_fails_closed`, `slp1_kdf_error_fails_closed`, `slp1_folder_flush_error_ignored`).
The checker needs each index row in a line of `design/PLAN_gui_save_load_v0-coverage.tsv` (section, quote, rows).
The architect's "How it lands" names the plan edits but no coverage line, so which SL-2/SL-4/SL-7 units each row
joins is a choice I will not make. The report's cites suggest: Q1 -> the SL-4/SL-7 unit on T20 / "no open file";
Q2 -> the SL-2 "Creation never replaces an existing file" unit (and SL-4 step 4 / T17); Q3 -> the SL-2 Opening
unit (line 10, T13 equal work); Q4 -> the SL-2 Writing unit (line 15, folder flush). Needs the architect's or
coordinator's decision per row (unit quote + whether it is added to an existing line).

Also open for the answer: (1) Q5(c) fold replaces the whole parenthetical, so the Expected cell no longer says
"under 1 s" although the test keeps that bound; (2) FOLLOWUPS m5/m6/m15 close (Status closed + Closed: line,
as r3-i2 does) is planned for the GREEN commit; not yet edited.

Not yet run: clippy, full nextest, mr-gui, ci/code-docs-check.sh, CI run (blocked on the STOP).

Counts: 0 Critical, 0 Important, 1 STOP, 5 of 5 rulings folded except GREEN commit.
