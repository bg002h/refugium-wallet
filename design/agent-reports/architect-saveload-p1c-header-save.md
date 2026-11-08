architect saveload-p1c-header-save: 3 answered; 1 prior rulings changed

Repo /scratch/cache/build-saveload-p1 at a63bbdd. Inputs read: the STOP (build-saveload-p1c.md:1-45),
PLAN Names (45-64, 132-143), rebase table (161-163), P1c (320-337), Tests that change (709-730),
Dispositions (802-875), architect-saveload-names.md (30, 53, 63), spec SL-9/SL-10 (168, 353, 377).

## Checked before ruling (run, not read)

- Builder's facts hold: `component StartFlowHeader` is private to `crates/mr-gui/ui/shell.slint:256-277`
  and instantiated per route in `AppWindow` (shell.slint:327-403); `shell.slint:12` imports
  `round/create.slint`, so create.slint cannot import the header back; `tests/round_screens.rs:739`
  reads `StartFlowHeader` out of `shell.slint` by name; `tests/node_screen.rs:1507` and
  `round_screens.rs:5173` find it by type name. `CreateScreen::header-save` cannot resolve anywhere in the
  header.
- Slint 1.18.1 probe (scratch crate `/scratch/cache/arch-p1c-probe`, the repo's Cargo.lock, offline,
  `SLINT_EMIT_DEBUG_INFO=1`): a component `Header` with `@children` and an `if root.save-shown:` button, used
  in two `if` routes of `AppWindow`. Output:
  `route 0: AppWindow::header-save=1 Header::inner-save=1 Header::back=1`
  `route 1: AppWindow::header-save=0 Header::inner-save=0 Header::back=1`.
  So a button declared inside the header component is `<HeaderComponent>::<id>` and found once, a private
  (non-exported) component's id resolves, and an `if`-gated one is absent where it is not shown.
  Declaring `header-save :=` in two route branches of `AppWindow` fails to compile:
  `error: duplicated element id 'header-save'` (both declarations flagged).
- The plan's only uses of the id: Names 139-142; RED rows `tests/save_load_behaviour.rs:299, 512, 617`.
  No gate script reads ids (`grep header-save scripts/plan-saveload-*` is empty).

## 1. The header Save's id and placement

**Answer: `StartFlowHeader::header-save`.** The button is declared inside `StartFlowHeader` in
`ui/shell.slint`, left of "Back to start", inside an `if` on a new header property that only the Create
route sets (P4 sets it on Restore's route too), with a new header callback the Create route wires to the
save bridge. This replaces the builder's `AppWindow::header-save` and the plan's `CreateScreen::header-save`.

Why: the spec puts one Save "in the header, left of Back to start" on every Create screen (spec:168), adds
"Close right of Save" (spec:353, P3) and gives Restore "the same header Save and save line" in the "same
place" (spec:377, P4). Declared in the header component, one declaration and one id serve Create now, Restore
in P4 and the Close beside it in P3. The builder's `@children` placement declares the button in `AppWindow`,
and the probe shows a second `header-save` there (P4's Restore route) is a compile error, so P4 would need
a second id and a second row helper for the same control. That is more spec, not less. Every test that
finds the header by type, and the token lint over its body (round_screens.rs:739), still holds: the new
button is an `IceButton` like Back to start. The `if` keeps the button off Node, Balance, Receive, Send and the
fallback route, so `press_id` finds exactly one element and only where it is shown (probe line route 1 = 0).
The prior Names ruling (architect-saveload-names.md:30, 53) bound `CreateScreen::header-save` without
checking where the header is declared. A row that can never find its id is a C-class defect (a printed
id that fails as printed), so that ruling changes. The property and callback names are wiring that no
row calls, so the implementer names them (Names scope, plan:66-69).

Fold (plan, coordinator applies; the gate does not read ids):
- PLAN line 139-142, replace from "Element ids:" to "e.g. `CreateScreen::kit-notes-save`)," with:
  "Element ids: `header-save` on the header Save, declared in `ui/shell.slint`'s `StartFlowHeader` (so
  `StartFlowHeader::header-save`) inside an `if` that only the Create route turns on (and P4 turns on for
  Restore). It sits left of "Back to start" and calls a header callback that the route wires to the save bridge.
  `kit-notes-save` on the kit-notes Save of `CreateScreen`, `save-button` in `SlSaveDialog`, `open-button` in
  `SlOpenDialog`; `tests/common/mod.rs` gains `pub fn press_id(root: &impl ElementRoot, id: &str)` (the
  default action of the one element of that qualified id, e.g. `CreateScreen::kit-notes-save`),"
- PLAN line 162 (create.slint row), "This plan" cell: "P1c: save line; the close-question text property";
  "How a phase rebases" cell: "the header Save (and P3's Close) live in `shell.slint`'s `StartFlowHeader`,
  not here; do not touch `CrRow`".
- PLAN line 163 (start.slint/shell.slint row), "This plan" cell: "P1c: start.slint one button, one callback;
  shell.slint the header Save in `StartFlowHeader` (an `if` on a new property, a new callback), set on the
  Create route; P3 adds Close beside it".
- Rows: the expected output in plan:621 does not name the id and stays as it is. In the RED file, the three
  `press_id(.., "CreateScreen::header-save")` at save_load_behaviour.rs:299, 512 and 617 become
  `"StartFlowHeader::header-save"`. The builder commits that as its own RED-amend commit before GREEN and
  re-runs `red P1c` to show the 10 rows still fail (the id is absent until GREEN, so they do).
- Not ruled here (builder's judgement, reported if it bites): whether Brand (compact), Save and Back to
  start fit at the 360 px minimum width (shell.slint:259-261 already compacts the brand there). The save
  line's exact placement "under it" (create.slint or the header) is also the builder's choice, within the
  row expectations.

## 2a. Moving `Modal` to `ui/round/modal.slint`

**Answer: approved; the builder does it.** `Modal` is declared at create.slint:2232 and imported by
send.slint:10. If `save_dialog.slint` imports it from create.slint while create.slint imports
`SaveLoadBridge`, the imports form a cycle. A file holding only `Modal` breaks it at the cost of one import line
in each user. Because round_sources() scans every file in `ui/round/*.slint` (round_screens.rs:727-737), the
new file is linted automatically. The builder may find the cycle is gone anyway once the dialogs live in shell.slint (the
Open dialog has to live there, because the start route shows no CreateScreen). Even so, the move makes the
dependency direction clean, so do it either way. Moving the component is code judgement and needs no
Names text. Plan fold (one line, to keep scope review honest): append to P1c "Files:" (plan:322)
"`ui/round/modal.slint` (new: `Modal` moved out of `create.slint`), the import line of `ui/round/send.slint`".
Rebase note for the builder: if S5, S6 or Preset edited `Modal` in create.slint, carry that edit into modal.slint.

## 2b. Autosave timer: Slint one-shot under mock time, not `MonotonicClock`

**Answer: a `slint::Timer` single-shot of 1 s, driven in tests by `mock_elapsed_time`, as the builder reads it.**
`MonotonicClock` (clock.rs:11-14) only *reads* elapsed time ("the Slint testing backend's mock time does not
move `std::time::Instant`", clock.rs:3-5). It cannot fire anything. The repo's existing one-shot,
`ClipboardClear` (round_timers.rs:53-68), is exactly a `TimerMode::SingleShot` Slint timer with no clock. The
RED rows already drive autosave with `mock_elapsed_time` (save_load_behaviour.rs:389, 404, 429, 455,
566). The plan sentence at 63-64 names a seam that would not do the job, so a reviewer holding the builder to
it would demand a wrong design. Plan fold (needed), replace plan:63-64 "injected through the existing
monotonic clock seam (`clock::MonotonicClock`, `InstantClock`)" with "a `slint::Timer` single-shot like
`round_timers::ClipboardClear`, driven in tests by the testing backend's `mock_elapsed_time`
(`MonotonicClock` only reads time and fires nothing)". The rest of the sentence ("Its module states why it is
not in `round_timers.rs`") stays.

## 3. Plain-String passwords

**Confirmed: deferred-minor, never gates** (operator ruling 2026-08-27). It is already owed by
`saveload-secret-hardening` (FOLLOWUPS:3464-3470, "password fields move to the secret widget", A5b; DISP
plan:872). No new entry, so no new DISP line and no gate change. The coordinator appends one clause to that
entry's Owed: "(P1c) the Save and Open dialogs' passwords pass through plain `String` model and
`SaveLoadBridge` properties". No plan text is needed.

## What changes, summary

| Item | File | Fold needed |
|---|---|---|
| id `StartFlowHeader::header-save`, in shell.slint | PLAN 139-142, 162, 163; RED rows 299/512/617 | yes (plan); RED-amend commit (builder) |
| `Modal` to `ui/round/modal.slint` | PLAN 322 Files line | yes, one line |
| autosave = Slint single-shot, mock time | PLAN 63-64 | yes |
| plain-String passwords | FOLLOWUPS saveload-secret-hardening Owed | append, no plan text |

Prior ruling changed: architect-saveload-names (`CreateScreen::header-save`, names report :30/:53): the id
cannot resolve in the header (C-class: a printed id that fails as printed). The replacement above applies.
Nothing here is Brian's alone.

## Essential files

- crates/mr-gui/ui/shell.slint:253-277, 321-345 (StartFlowHeader; Create and Restore routes)
- crates/mr-gui/tests/round_screens.rs:725-770 (round_sources)
- crates/mr-gui/tests/save_load_behaviour.rs:297-302, 505-515, 605-620
- crates/mr-gui/src/round_timers.rs:45-73; crates/mr-gui/src/clock.rs:1-14
- crates/mr-gui/ui/round/create.slint:2232 (Modal); crates/mr-gui/ui/round/send.slint:10
- design/PLAN_gui_save_load_v0.md:60-64, 132-143, 161-163, 320-337
- design/FOLLOWUPS.md:3464-3470

Counts: 0 Critical, 1 Important (prior Names id unbuildable; replaced), 0 Minor.
