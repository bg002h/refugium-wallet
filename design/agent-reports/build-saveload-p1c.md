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
