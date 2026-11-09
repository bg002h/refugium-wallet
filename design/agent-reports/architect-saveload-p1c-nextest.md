**⚠ architect saveload-p1c-nextest: 6 answered; 2 prior rulings changed**

Repo /scratch/cache/build-saveload-p1 at 9c5a3bf (code cce422f). Read: build-saveload-p1c.md:48-75 (the STOP),
PLAN P1c (323-341), Tests that change (713-735), plan:62-65, rebase table 165-166, spec SL-4 (166-190) and
SL-17 (589-607), architect-saveload-p1c-header-save.md (§1 last bullet, §2b), the six tests and the code they
measure. Capture p1c-nextest2.txt:85-86, 177-178, 197-199, 267-271, 343-347, 998-1002 quoted below.

## Checked before ruling (run, not read)

- Scratch copy (not a worktree, the repo untouched): `git archive cce422f` into /scratch/cache/arch-p1c-nextest-probe,
  target reflinked. Probe 1 (unmodified code plus one `eprintln!` in #2, output /scratch/cache/arch-p1c-probe-2a.txt:39):
  `show_before=Some(20369.0) show_after(Hide)=Some(20237.5) panels=[(20289.5, 255.0)] intro=Some(19526.5) win=1440x40000`.
  The step's intro sits ~19 400 px below the header (bottom 86): the save line's `Rectangle`
  (create.slint:2382-2395) takes vertical stretch and shares the spare height with the page's
  `HorizontalLayout { vertical-stretch: 1 }`. Opening the 255 px panel grows the page's minimum height, the band
  shrinks by 131.5 px, and everything moves up past "Show details"'s old y. This is a real layout defect, not a stale
  test: whenever a step is shorter than the view, an empty panel-deep band opens between the header and the page.
- Probe 2 = the rulings below applied in the scratch copy (diff saved: /scratch/cache/arch-p1c-nextest-variantB.diff,
  5 files, +68 -38). `cargo nextest run --locked -p mr-gui -j 16`: `259 tests run: 259 passed (1 slow), 15 skipped`
  (/scratch/cache/arch-p1c-probe-B.txt:267). All six tests pass (lines 64, 135, 136, 202, 262, 265), and so do the
  10 P1c rows in save_load_behaviour. `cargo clippy --locked -p mr-gui --all-targets -- -D warnings`: clean.
  `cargo fmt` reflowed three spots (applied in the saved diff). Not run: the workspace, CI and the plan/spec gates.
- The suite treats the StartFlowHeader's bottom as the page's top in four places: `content_area`
  (round_screens.rs:5168-5178, used at 5205, 5662, 7393, 7567), `page_nodes` (5859) and node_screen.rs:1507-1520.
- Gate: the plan's CHANGE lines must equal the spec's SL-17 table (plan-saveload-check.py:166-189). The spec gate
  checks that each named test is a `fn` (spec-saveload-gate.sh:124-125). So every new CHANGE row is two edits.

## 1. round_no_call_on_mock_time: the timer moves into round_timers.rs; the test stays

**Answer: code changes.** The test's rule is still a product requirement. "No other module of the round holds a
timer" (round_timers.rs:9) backs §4.2.1 "No background watching", and the scan (round_screens.rs:4881-4944) is
what enforces it. save_load.rs has 2 four-pattern lines (13 doc `slint::Timer`, 74 `Timer::default()`) and 5 wide
ones (adding 29, 55, 199). If the test allowlisted save_load.rs, any later timer in that file would pass unseen, and
the change would cost a spec row. Moving the timer costs one small struct.
Fold to the builder:
- `src/round_timers.rs`: add `pub const AUTOSAVE_DELAY: Duration = Duration::from_secs(1);` (moved from save_load.rs:36)
  and `#[derive(Default)] pub struct AutosaveDelay { timer: Timer }` with
  `pub fn start(&self, save: impl FnMut() + 'static)` (SingleShot, AUTOSAVE_DELAY) and `pub fn running(&self) -> bool`.
  Add the autosave to the module doc's list (round_timers.rs:1-9). It makes no Core call: it writes a local file
  on a worker thread.
- `src/save_load.rs`: field `timer: AutosaveDelay` (`AutosaveDelay::default()`), the call `.start(move || { autosave(..) })`,
  drop `Timer, TimerMode` and `Duration` from the imports. Replace the module doc's lines 9-16 with:
  "The autosave's one-shot is `round_timers::AutosaveDelay`; this module starts it on the first due change of
  Create's draft." The doc must name no `slint::Timer`, because the scan reads comments too.
- Plan fold, plan:62-65: replace "The autosave timer is the first timer outside `round_timers.rs`; it is a one-shot"
  with "The autosave timer is `round_timers::AutosaveDelay`, a one-shot". Then delete the last sentence, "Its module
  states why it is not in `round_timers.rs`." This changes the sentence that ruling 2b kept (prior ruling changed:
  the plan sentence broke an existing guarantee test).

## 2, 4, 6. create_step4_order_on_screen, create_minted_section_on_screen, walk1_n1_steps_open_at_top: the save line moves into StartFlowHeader; the tests stay

**Answer: code changes.** All three measure "the page starts at the header's bottom" (#4/#6 via `opens_at_top`
5647-5669 and `kicker_offset`, #2 via the panel below its button). Probe 1 shows that the save line in CreateScreen
breaks this in two ways. It adds a band that the header-bottom convention does not count (kicker at 149/137 against
86). And the band stretches (#2). Spec SL-4 (spec:168-169) puts the line under the header Save, and spec:377 gives
Restore "the same header Save and save line". In the header, one declaration serves Create now and Restore in P4,
the same argument as the header-save ruling §1. It needs no test edits, and it keeps the four helpers' convention true.
Fold to the builder (exact text in the saved diff, shell.slint hunk):
- `ui/shell.slint` `StartFlowHeader`: add `in property <string> save-line;`. Wrap the existing button
  `HorizontalLayout` in a `VerticalLayout` and add, after it,
  `if root.save-shown && root.save-line != "": HorizontalLayout { padding-left: 20px; padding-right: 20px;
  padding-bottom: 8px; Text { text: root.save-line; font-family: Theme.body; font-size: Theme.body-min;
  color: Theme.text-muted; wrap: word-wrap; } }`. On the Create route set `save-line: SaveLoadBridge.save-line;`.
- `ui/round/create.slint`: delete the save-line block (2381-2395). Drop the `SaveLoadBridge` import (create.slint:11)
  if nothing else uses it.
- Plan fold: rebase-table row `mr-gui/ui/round/create.slint` (plan:165), "This plan" cell
  "P1c: save line; the close-question text property" -> "P1c: the close-question text property". Row
  `ui/start.slint, ui/shell.slint` (plan:166): after "(an `if` on a new property, a new callback)" insert "and the save
  line under it (a second property, the Create route binds it to `SaveLoadBridge.save-line`)". This narrows header-save
  ruling §1's last bullet ("the save line's exact placement ... builder's choice"). That counts as the second prior
  ruling changed: the builder's placement was a real defect.

## 3. create_minted_save_on_screen: the test changes (not a save defect)

**Answer: test expectation changes.** "nothing saved" is a label clash, not a lost save. `press(&app, "Save")`
(round_screens.rs:7674) presses the *first* Button labelled Save (round_screens.rs:355-363). StartFlowHeader comes
before CreateScreen in the Create route (shell.slint:350-355), so the press hits the header Save. That opens the
work-file dialog, and the kit-notes dialog never writes. The header Save is SL-4's (spec:168), so the old expectation
"the only Save is the dialog's" no longer holds. This is the same r1-m10 cause, and the same fix, as
`create_print_button`. Probe 2: with the fix the test passes, `path.is_file()` included.
New expected value: line 7674 `press(&app, "Save");` -> `common::press_id(&app, "CreateScreen::kit-notes-save");` with the
comment "Two buttons are labelled Save (the header's and the dialog's): the dialog's by its element id (save/load
r1-m10)." Everything else is unchanged, and the file must still be written.

## 5. walk1_i1_save_by_tab_from_copy_all: the test changes (header controls never scroll)

**Answer: test expectation changes.** The rule "every ring on the way is inside the scrolled content area" exempts
"Back to start" (round_screens.rs:5212), because the header never scrolls. The header Save
(`StartFlowHeader::header-save`, Tab 1, ring y 8..78 in the 0..86 header; capture lines 268-270) is the same kind of
always-visible control. The holder-facing rule (no ring hidden by scrolling) stays. Exempt the header Save by its
**element identity**, not its label or its position: the kit-notes "Save" scrolled under the header must still fail.
New expected value: in `tab_until` (round_screens.rs:5205-5217), compute
`in_header_save` = the focused stop `n` lies within the rect of the one `find_by_element_id(app,
"StartFlowHeader::header-save")` element (±0.5 px). The condition becomes `n.label != "Back to start" && !in_header_save
&& off`, with the comment "The header's controls (Back to start and the header Save) never scroll: they are always in
view." Exact hunk: the saved diff, round_screens.rs at 5204.

## Tests that change: fold text

Spec SL-17 table (after spec:600) add:
`| mr-gui round_screens::create_minted_save_on_screen | §SL-4: the header Save is a second button labelled "Save"; the kit-notes Save is pressed by its id |`
`| mr-gui round_screens::walk1_i1_save_by_tab_from_copy_all | §SL-4: the header Save is a Tab stop in the header, always in view like "Back to start" |`
Plan (after plan:723) add:
`CHANGE gui round_screens create_minted_save_on_screen P1c`
`CHANGE gui round_screens walk1_i1_save_by_tab_from_copy_all P1c`
Plan count words "six" -> "eight" at plan:326 ("the six existing tests"), 331 ("The six CHANGE tests") and 715 ("The six
existing tests"). P1c "Files:" (plan:325) gains `src/round_timers.rs`. Rows #1, #2, #4 and #6 do not change and are
not added. The builder edits #3 and #5 in a GREEN-amend commit after the coordinator's fold. Then it runs both gates
(`plan-saveload-gate.sh`, `spec-saveload-gate.sh`), then the full workspace nextest and CI. The commit message
records 872/872.

## Open / not ruled
- Whether the save line is left-aligned (as built and in the probe) or right-aligned under the Save button is a
  look-and-feel point. It was left as built, which the spec's "a line under it" allows. Not a STOP.

Counts: 0 Critical, 1 Important (save-line band stretches and sits outside the header: #2, #4, #6), 0 Minor;
6 answered (4 code, 2 test-expectation), 2 prior rulings changed.

## Essential files
- /scratch/cache/arch-p1c-nextest-variantB.diff (all of it: the proven fold)
- crates/mr-gui/ui/shell.slint:256-290, 347-356
- crates/mr-gui/ui/round/create.slint:2378-2396
- crates/mr-gui/src/save_load.rs:1-80, 174-204
- crates/mr-gui/src/round_timers.rs:1-80
- crates/mr-gui/tests/round_screens.rs:4881-4944, 5168-5217, 7653-7680
- design/PLAN_gui_save_load_v0.md:62-65, 165-166, 323-331, 713-724
- design/SPEC_gui_save_load_v0.md:589-601
