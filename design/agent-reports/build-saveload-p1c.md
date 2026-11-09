**⚠ STOP on P1c GREEN: the plan's id `CreateScreen::header-save` cannot be built without changing a test that is not in "Tests that change". RED is committed and pushed; GREEN is not started.**

# Build report: save/load P1c (Sonnet implementer)

## Done
- RED commit 9dd8e95 (pushed to build/saveload-p1): the 10 P1c rows in crates/mr-gui/tests/save_load_behaviour.rs,
  `press_id` in tests/common/mod.rs, the `test-kdf` dev-dependency, a stub `SaveLoadBridge`
  (ui/round/save_dialog.slint, re-exported in ui/app.slint) and `CreateHandle::set_services` as `unimplemented!`.
- Gate `red P1c` (inside `nix develop .# -c`):
  `ok   RED P1c-save_load_behaviour: 10 rows run, all fail` / `RESULT: 0 failure(s)`.
- origin/main had not moved; no merge commit.

## STOP 1 (blocks GREEN): where the header Save lives, and its element id
- The plan's Names bind the element id `header-save` on "the two Save buttons of `CreateScreen`" (row
  `slp1_gui_save_label_disambiguated`, helper `press_id(.., "CreateScreen::header-save")`), and plan line 162 and the
  spec (SL-4, SL-9, and "Restore's screens get the same header Save") put the Save in the header, left of
  "Back to start". That header is `StartFlowHeader`, a component of `ui/shell.slint`.
- An element's qualified id is `<declaring component>::<id>`. A button declared in `create.slint` (so `CreateScreen::...`)
  cannot sit inside `StartFlowHeader` as a child, because `shell.slint` imports `create.slint` (a Slint import cycle if
  `create.slint` imported the header), and `StartFlowHeader` cannot move out of `shell.slint`:
  `tests/round_screens.rs` `round_sources()` (line ~739) reads `component StartFlowHeader inherits` out of `shell.slint`
  and panics "no component StartFlowHeader" if it moves. That test is not in "Tests that change". Other tests
  (`content_area` in round_screens.rs, node_screen.rs) look the header up by type name `StartFlowHeader` on the Create
  route, so a second, Create-only header component is also ruled out.
- So the header Save can only be declared in `shell.slint` (as a child in a new `@children` slot of `StartFlowHeader`),
  whose qualified id is `AppWindow::header-save`, not `CreateScreen::header-save`. `kit-notes-save` (declared in
  `create.slint`) is `CreateScreen::kit-notes-save` as planned.
- Question for the coordinator/architect: accept `AppWindow::header-save` (my recommendation: one header Save serves
  Create now and Restore in P4, the plan's own intent) and amend the Names line and my RED rows' id string, or give
  another placement. Nothing else in GREEN depends on this; the string is changed in one place
  (`first_save`, `slp1_gui_save_flow` and `slp1_gui_save_label_disambiguated`, 3 uses of `CreateScreen::header-save`).

## Notes for whoever builds GREEN (found while reading, not decided)
- Slint import cycle: `create.slint` needs `SaveLoadBridge` (from `save_dialog.slint`) and `save_dialog.slint` needs
  `Modal` (now exported by `create.slint`, also imported by `send.slint`). Cure I tried and reverted (clean tree):
  move `Modal` to `ui/round/modal.slint`, import it in `create.slint`, `send.slint` and `save_dialog.slint`.
  `round_sources()` scans every `ui/round/*.slint` whole for design-token lints, so new files there are linted.
- Autosave timer: the plan says "injected through the existing monotonic clock seam". I read it as a Slint one-shot
  `Timer` (1 s) driven in tests by the testing backend's mock time (`mock_elapsed_time`), which the RED rows use;
  the rows do not depend on `MonotonicClock`. Say if the seam is meant literally.
- `shell::install` discards the `CreateHandle`; the rows use `install_round` + `set_services`.
- The kit-notes dialog and the new Save dialog both label their path field "Save to"; they are never open together.
- Secret-handling follow-ups (never gate): the dialogs' passwords pass through plain `String`s (model + bridge
  properties); the RED rows type them with `set_accessible_value`.

Counts: 0 Critical, 1 Important (STOP 1), 0 Minor.

## Continuation (fresh builder)

⚠ STOP 2 (Important): after GREEN, full local nextest has 6 failures in existing tests that are NOT in "Tests that change".
I did not edit them. Head cce422f32cced4942ec312eda4160f9f28a4fbc0 (pushed); CI workflow NOT triggered (local run already red).

Done and pushed: plan fold; RED id fix (`StartFlowHeader::header-save`, red P1c re-run: 10 rows fail); GREEN (dec092e), golden
re-bless, w38_xvfb constants, six CHANGE-test edits, clippy collapsible_if fix (cce422f). `green-group P1c` passed before the
local CI pass (/scratch/cache/p1c-green1.txt). fmt: clean. clippy --workspace --all-targets -D warnings: clean
(/scratch/cache/p1c-clippy2.txt). ci/code-docs-check.sh: ok (/scratch/cache/p1c-docs.txt).
nextest --workspace --locked -j 8: 872 run, 866 passed, 6 failed, 15 skipped (/scratch/cache/p1c-nextest2.txt).

The 6 failures (all mr-gui):
1. round_screens::round_no_call_on_mock_time (line 4962): timers rule: "save_load.rs: 2 timer lines" / "5 timer lines" outside
   round_timers.rs. Ruling 3 (one-shot slint::Timer autosave) conflicts with this existing test's timer-location rule.
   Decision needed: allow save_load.rs in the test, or move the timer into round_timers.rs.
2. create_round_behaviour::create_step4_order_on_screen (2865): "the panel above its button".
3. round_screens::create_minted_save_on_screen (7676): "nothing saved".
4. round_screens::create_minted_section_on_screen (7587): Mint kicker at y 149 (wide) / 137 (narrow), page top 86.
5. round_screens::walk1_i1_save_by_tab_from_copy_all (5311): Create step 4 ring on header "Save" outside content area 86..1178.
6. round_screens::walk1_n1_steps_open_at_top (5792): step kicker at y 149/137, page top 86.
Rows 2-6 look like the header Save changing Create's header/focus order/layout (Tab order and ring position, kicker y).
Each needs a ruling on the new expectation (or on the header placement) before I may edit it.

Notes: the stray untracked dir .p1c-scratch/ in the worktree is mine (scratch diffs), uncommitted.
Secret-handling follow-ups (never gate): dialog passwords pass through plain Strings (model and bridge properties);
T8 clearing runs from shell::refresh; password accessible value kept out of the model.

Counts: 0 Critical, 2 Important (STOP 1, STOP 2), 0 Minor.

## Fold + finish (fresh builder)

- Commit 1 (docs): architect's texts folded into spec SL-17 table and plan (CHANGE lines, six -> eight at the three
  places, plan:62-65, rebase-table rows, P1c Files gains `src/round_timers.rs` after `src/create_round.rs`).
  One addition beyond the report's text, forced by the plan gate ("SL-17 test X has no coverage line"): two
  `existing:<fn>` lines in `design/PLAN_gui_save_load_v0-coverage.tsv`, in the same form as the six existing ones.
  Spec gate: 0 failures (cites 67, trace rows 52, errata 19, tests-that-change 8). Plan gate static: 0 failure(s).
  (Gates need `SL_BASE_REV=9565dc06...` and `FOLLOWUPS=design/FOLLOWUPS.md`.)
- Commit 2 (code): variantB diff applied cleanly with `git apply --3way`, no hand reproduction.
- Final head: fmt clean; clippy --workspace --all-targets -D warnings clean; ci/code-docs-check.sh ok;
  `cargo nextest run --workspace --locked` (/scratch/cache/p1c-nextest3.txt): 872 tests run: 872 passed (1 slow), 15 skipped;
  `green-group P1c`: 0 failures (/scratch/cache/p1c-green.txt). `.p1c-scratch/` removed. CI not triggered, not undrafted.

Counts: 0 Critical, 0 Important, 0 Minor; 1 Note (coverage-tsv lines added beyond the report's text).
