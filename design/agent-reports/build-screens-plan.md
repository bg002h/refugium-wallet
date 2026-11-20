Resume 4: STOP at A2 on one naming question (nothing built); A1 GREEN.

# Build report: screens-plan (phase A then 0, B, C, D, E, G)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch build/screens-plan, worktree /scratch/cache/wt-rw-screens-build, base 7500298.

## Resume at
Resume 4 STOPPED at A2, nothing built, HEAD unchanged at 0d89890 plus this report commit. Rulings 1 (Continue labels) and 2 (D1 glyphs)
are understood and unapplied. QUESTION (a name, code only): see the Resume 4 log entry. Next after the answer: A2 test-first, then A3, A4, M1.
(Older notes follow.)
Resume 2 stopped (context) after A1 is GREEN. Next: A2 (rail, window minimum, node mark; plan "A2" table), then A3, A4,
M1 install (`scripts/install-mr-gui-main.sh --as mr-gui-screens <head>` from the coordinator dir), phase A full gate,
draft PR, phase 0 and on.
Done in resume 2: fixtexts.fc folded (4dff314; fold-check PASS 7 fixes, 3 files, 1 commands); RED 107d2b7 (the five
gui rows in crates/mr-gui/tests/screens_plan_behaviour.rs, helpers copied from save_load_behaviour.rs; w2 test updated);
GREEN 71e03e5 (save_load.rs `show_opened(app, c, dashboard)` + `SaveSession::item_is_setup_on_restore`, from the
architect's fix.patch; the code-docs check M-2 cleared by rewording the two test-file headers).
RED run (red-rows.log): scpp_open_saved_work_lands_on_dashboard failed at Route::Restore vs Dashboard; red-w2.log: the
w2 test failed the same way. The other four gui rows PASS at RED because their production code is in the WIP A1 commits
(dashboard header layout, step 6 button, dims, panel): not a plan deviation, noted here.
Gate lines: A1 step gate `RESULT ok (built)` (a1-gate.txt); workspace nextest `Summary 1366 tests run: 1366 passed (1 slow),
20 skipped` (a1-ws.txt); code-docs check ok. The full CI gate (clippy, fmt, deny, xvfb) is owed at phase A's last step.
FOLLOWUPS closed: screens-plan-plan-r3-i4 (A1) in the GREEN commit message. Logs: /scratch/cache/screens-build-logs/.

## Log

- A1 RED 74033f2: scp_recheck_texts, scpp_dashboard_no_sums_panel, scpp_r14_balance_button FAIL on stub texts; rewrites
  reply_r14_tip_check, run_e34_r14_tip_check, balance_* (4) FAIL on old text.
- A1 WIP: see Resume at.

- Resume 1: rulings 1-3 applied (see Resume at); a1-sel.log: round_screens_selectable_blocks and round_entry_points pass (2 run, 2 passed) with the new header layout. STOP on QUESTION 1.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5), id claude-sonnet-5-5.
Counts: 0 Critical, 0 Important, 1 question (saved Restore item shapes), A1 partial of 18 steps.

- Resume 2 (Claude Sonnet 5.5, claude-sonnet-5-5): fold 4dff314; RED 107d2b7; GREEN 71e03e5; A1 done (see Resume at).
Counts: 0 Critical, 0 Important, 0 questions, A1 of 18 steps done.

- Resume 3 (Claude Sonnet 5.5, claude-sonnet-5-5): STOP at A2, nothing built, HEAD unchanged at 69ba69f.
  QUESTION 1 (wording): the Node screen's "Continue to <place>" label when Node was opened from the rail. The built
  labels (refugium-view texts.rs CONTINUE_*) cover Start, Create, Restore, Dashboard, Receive, Send only. SP-3 says
  Node's Continue "returns to the screen the rail left", so Plates, Signers and Settings (A2) and the wallet screen
  (A4's continue_place_labels) need labels; no SPEC/PLAN text gives them. Proposed by pattern: "Continue to Plates",
  "Continue to Signers", "Continue to Settings", and for a wallet screen one of "Continue to the wallet" or
  "Continue to <R> <E>". Needs a ruling (and a SPEC_screens_plan row/T-id).
  QUESTION 2 (visual): the rail's icon glyphs. Spec gives captions only (T-SH-01); the old Sidebar has paths for grid,
  plates and signers; Node and Settings have none. Proposed: reuse those three, draw a node and a gear glyph.
Counts: 0 Critical, 0 Important, 2 questions, A1 of 18 steps done.

- Resume 4 (Claude Sonnet 5.5, claude-sonnet-5-5): STOP at A2, nothing built, HEAD 0d89890 plus this report.
  QUESTION 1 (route names, code only, nothing holder-visible): neither SPEC SP-18 item 11 nor the plan names the Route
  variants for the rail's Plates, Signers and Settings pages. The built `Route::PlatesKits` and `Route::Signers` are the
  old sidebar's stand-ins: `needs_profile()` is true for them and they render inside the old 300 px `Sidebar` with the
  profile chrome. The rail's pages must work like `Route::Dashboard` (needs no profile, round layout, status bar, new
  rail), so they cannot reuse those two; `Signers` also collides by name. Settings has no route at all.
  Proposal: add `Route::RailPlates`, `Route::RailSigners`, `Route::RailSettings` (needs_profile false, in `Route::ALL`,
  the Slint `Route` enum, `to_ui`/`from_ui`, `label()` "Plates", "Signers", "Settings"), leaving the old stand-ins
  untouched. Alternative: `Route::Plates`, `Route::SignersPage`, `Route::Settings`. Please rule one.
  Everything else in A2 (rail and top bar layout, 1200 px switch, min width 960, node mark, D1 glyphs, Continue labels
  by ruling 1, node_opened_from for the rail) is decided by SP-3 and the two rulings; no other question owed.
Model: Claude Sonnet 5.5 (claude-sonnet-5-5).
Counts: 0 Critical, 0 Important, 1 question, A1 of 18 steps done.
