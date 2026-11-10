
Question for the coordinator: what is the new test's name and plan row?

Findings (checked in the worktree at 34b9b5e):
- The behaviour is reachable through the public API with no product decision: leave a regular file at
  `<app-data>/last-save-path.tmp`, then do `save_closed`/`open_closed` (P2 flow, helpers in
  crates/refugium-view/tests/save_file.rs near line 3770-3840), assert `last-save-path` holds the new line and
  the `.tmp` is gone. Mutant (`remove_left_over` guard -> false, file.rs:336) would make `create` fail, `Ok(_)`
  returns InTheWay, `last::write` is silent and removes the old line, so the assertion on `last-save-path` fails.
- design/PLAN_gui_save_load_v0.md has no row for it (grep of `last-save-path.tmp`, `left_over` finds only
  slp1_tmp_left_over_refused, which is about save files). The plan's TRACE index (line ~429), row table (~590) and
  FILTER lines (~536) name every test, and plan-saveload-gate.sh static fails on a mismatch. A new test therefore
  needs a name, a group (P1a? P2?), a TRACE row and a FILTER entry: all choices the brief does not make.
- Options: (a) new row, e.g. `slp2_last_file_tmp_left_over_replaced` in group P2 (my suggestion, not chosen);
  (b) add a step to the existing `slp2_last_file_written_atomic` (no plan change; but that row's description
  would need the clause).
Reply with the name/group (or option b) and I will do RED/GREEN, mutation gate and push.


## Resolution (coordinator ruled option b)
Step added inside slp2_last_file_written_atomic; plan row clause added. Head 6826ddd, pushed.
RED with mutant (`if false =>` at file.rs:336): FAIL at save_file.rs:3843. GREEN on real code: 1 passed. Mutant reverted.
plan-saveload-gate static: RESULT 0 failure(s). Mutation gate re-run: caught 1, MISSED 0. fmt, clippy -D warnings: clean. nextest -p refugium-view: 594 passed, 1 skipped.

Counts: Critical 0, Important 0, Minor 0
