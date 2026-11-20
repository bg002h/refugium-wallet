**⚠ STOPPED in A1: a failing test not on the plan list (round_screens_selectable_blocks); A1 gui rows and A2-G not built.**

# Build report: screens-plan (phase A then 0, B, C, D, E, G)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch build/screens-plan, worktree /scratch/cache/wt-rw-screens-build, base 7500298.

## Resume at
STOPPED in A1 on a test not on the "Tests that change" list.
Done: RED 74033f2 (3 model rows + rewrites fail as stated, /scratch/cache/screens-logs/a1-red.log). WIP commit
(not GREEN) holds the model GREEN (refugium-view + refugium-node: 885 passed, 1 skipped,
/scratch/cache/screens-logs/a1-green-model.log) and the mr-gui wiring (Route::Dashboard, "Open your Refugium",
total line T-DB-02/03, T-EN-02 button, own-read dim). mr-gui run of six test files
(/scratch/cache/screens-logs/a1-green-gui.log): 104 passed, 2 failed; `walk1_n2_not_reachable_text_once_on_the_page`
(on the list) rewritten and now passes (a1-n2.log); `round_screens_selectable_blocks` (NOT on A1's list) fails:
the new dashboard total line is a SelectableText ("Total in this Refugium: ...") that the test's block inventory
does not list.
QUESTION for the coordinator: (a) add the total line (id `dashboard-total`) to that test's inventory and to A1's
"Tests that change" list, or (b) make the total line a plain Text. I chose neither.
Not built: the five A1 gui rows in crates/mr-gui/tests/screens_plan_behaviour.rs (scp_step6_opens_dashboard,
scpp_dashboard_header, scpp_recheck_dims_and_disabled, scpp_open_saved_work_lands_on_dashboard,
scpp_dashboard_no_sums_panel_screen; need the balance_behaviour.rs harness) and the dashboard header layout (title
left, stacked buttons right; no "Receive" disabled-with-reason yet); `CONTINUE_BALANCE` ("Continue to Balance")
and restore/texts.rs:104 ("Continue opens Balance once ...") left unchanged (no spec text decides them: another
question). A1 step gate, install at M1, A2-A4, phase 0, B-E, G: untouched. No PR opened (phase A full gate not run).
Minors touched: none.

## Log

- A1 RED 74033f2: scp_recheck_texts, scpp_dashboard_no_sums_panel, scpp_r14_balance_button FAIL on stub texts; rewrites
  reply_r14_tip_check, run_e34_r14_tip_check, balance_* (4) FAIL on old text.
- A1 WIP: see Resume at.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).
Counts: 0 Critical, 0 Important, 2 questions (selectable-blocks test; two stale "Continue ... Balance" texts), A1 partial of 18 steps.
