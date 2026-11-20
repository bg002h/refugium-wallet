**⚠ STOPPED in A1: a failing test not on the plan list (round_screens_selectable_blocks); A1 gui rows and A2-G not built.**

# Build report: screens-plan (phase A then 0, B, C, D, E, G)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch build/screens-plan, worktree /scratch/cache/wt-rw-screens-build, base 7500298.

## Resume at
STOPPED in A1 (resume 1) on an undecided product point (QUESTION 1 below). Resume 0's STOP is ruled and folded.
Done in resume 1 (uncommitted until the WIP commit below; see `git log`): rulings 1-3 applied: spec E3 appended
(spec gate PASS); plan A1 CHANGE line now 4 tests with `round_screens_selectable_blocks` and its reason line;
`dashboard-total` added to that test's inventory; `CONTINUE_BALANCE` renamed `CONTINUE_DASHBOARD`, reads
"Continue to Dashboard" (texts.rs, app.rs, shell_model.rs, round_screens.rs); step 6's waiting line and its test
constant read "Open your Refugium works once Bitcoin Core is watching this Refugium."; stale comments fixed; dead
`BALANCE_TITLE` ("Balance") removed; the remaining "Balance" strings are test case names, diag lines and
test-hook stderr, none holder-visible. Dashboard header layout done in balance.slint (title left; right: total
line, read line only with amounts, Recheck balance with the primary look; the Receive button demoted from primary).
Not done: the five gui rows (file crates/mr-gui/tests/screens_plan_behaviour.rs does not exist yet), A1 step gate,
A2-A4, M1 install, phase A full gate, PR, phase 0 onward.
QUESTION 1 (STOP): row scpp_open_saved_work_lands_on_dashboard. SP-4 item 2 says opening "a Restore item" from Open
saved work lands on the dashboard (no kept results: check-again panel + T-EN-02 -> Restore step 5 "with the item's
inputs"). Built code (crates/mr-gui/src/save_load.rs `show_opened_item`) navigates to Route::Restore for BOTH Shape::Restore
(a Restore draft, opened where it was saved) and Shape::SetupRestore (the Mint question's "Open in Restore", SL-10).
Tests asserting Route::Restore there, none on the plan's list: save_load_behaviour.rs:1387, 1458, 1748, 2204 (step 3).
Undecided: which shapes land on the dashboard (draft, finished setup, both), what happens to a draft's step and typed
inputs, and which of those four tests change. I changed nothing in save_load.rs.

## Log

- A1 RED 74033f2: scp_recheck_texts, scpp_dashboard_no_sums_panel, scpp_r14_balance_button FAIL on stub texts; rewrites
  reply_r14_tip_check, run_e34_r14_tip_check, balance_* (4) FAIL on old text.
- A1 WIP: see Resume at.

- Resume 1: rulings 1-3 applied (see Resume at); a1-sel.log: round_screens_selectable_blocks and round_entry_points pass (2 run, 2 passed) with the new header layout. STOP on QUESTION 1.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5), id claude-sonnet-5-5.
Counts: 0 Critical, 0 Important, 1 question (saved Restore item shapes), A1 partial of 18 steps.
