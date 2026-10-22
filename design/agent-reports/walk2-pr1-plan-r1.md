r1: 0C/7I/5M/1N

# Walk-2 PR 1 plan review r1 (`design/PLAN_walk2_pr1.md` + D24-E32, head 131fea6)

- Reviewer: independent, Opus, medium effort. Worktree `rw-plan-walk2-pr1-r1`
  (detached at 131fea6). Brief: coordinator `briefs/walk2-pr1-plan-r1.md` with
  `review-brief-template.md`.
- Scope: the whole plan, its coverage map, D24-E32 (spec header and the body text it
  marks), and the tree the plan builds on (48d9f8b code; Slint 1.18.1 registry source).
- Tags: [e3e9ed2] = the plan's first draft (plan author); [03b4a89] = the D24-E32
  fold (Opus, high). Attribution by `git blame` of the cited plan line.

## Machine checks run

- `bash scripts/plan-gate-walk2-pr1.sh`: exit 0, `plan-walk2-pr1-check: 57 passed, 0
  failed`, `plan-gate-walk2-pr1: 18 passed, 0 failed` (all six red proofs and the
  broken-filter proof pass; filters S1..S5b parse and match 1, 0, 0, 3, 0, 0, 0, 2).
  Matches the authors' numbers (code-docs now reads 308 docs files, not 307).
- Slint facts read in `i-slint-core` 1.18.1: `items/text.rs` L1033-1043 (`Move`
  shortcuts run before any read-only check) and L1236-1247 (no select-all on Tab when
  read-only) hold as D24-E32 (6) and the plan cite them; L1086-1094 select-all and
  copy are not gated by read-only (row `selectable_text_keyboard_select_all_copy` is
  reachable); `textlayout/sharedparley/shaping.rs` L346-347: a text's min-content
  width is its longest word whatever its wrap mode. `i-slint-backend-testing` 1.18.1
  `testing_backend.rs` L238-250: default clipboard kept, selection clipboard none (the
  plan's seam is right); `mock_elapsed_time` takes a `Duration`.
- Gate scripts the plan prints exist (`scripts/regtest.sh <core-bin-dir>`,
  `scripts/xvfb-tests.sh`, `scripts/deny.sh`, `scripts/codec-check.sh`,
  `scripts/check-unwrap-deny.sh`, `ci/*.sh`); CI's Windows job runs `cargo nextest run
  --locked --workspace --all-targets --target x86_64-pc-windows-gnu` (ci.yml L300).

## D24-E32

Consistent with the rest of the spec: (1) and (2) refine §4.2.1 "Connected" without
contradicting it; (3) agrees with `str::lines` (a final `/c\r` keeps its `\r` and is
skipped as "a line holding a `\r`"); (4), (19) use paths and tokens the app has
(`WizIcons.check` = `M5 12l5 5 9-10`, wizard/parts.slint L81); (5) is r2 M-1's fix
text; (7) to (18) apply one rule that §5.5 now states. No PROVISIONAL choice gives a
wrong result (Balance's read line is fixed at read time, `read_line(at, blocks)`,
so (12) does not make a clock-redrawn line a block). No finding against E32's text.

## Important

### I-1 [e3e9ed2] Every Connect still resolves the Cookie file default without the remembered list

Location: "Names" refugium-node (`load_remembered(.., resolve)`,
`system_default_cookie_file_remembered(remembered)`) and mr-gui
(`set_cookie_paths`); `crates/mr-gui/src/node_screen.rs` L85-87, L171-178.

Failure: `node_screen::start` passes `resolve_default` (`system_default_cookie_file()`,
system paths only) to `begin_start_up` / `begin_connect`, and `Node::begin` re-resolves
the field with it at every Connect until the holder edits (spec: "Until the holder
edits the field, every Connect resolves the default again when it starts"). The plan
names `system_default_cookie_file_remembered` but never says the Connects' resolve
becomes it. Built as written, `load_remembered` sets the field to the remembered
path and the start-up try at once overwrites it with the system path: the remembered
default never reaches a Connect (a wrong default; on a node with a non-default
datadir, U1 at every start). `node_screen_remembered_list` would fail, leaving the
implementer to design the wiring; the obvious closure (`|| f(ctl.node.remembered())`
passed to `ctl.node.begin_connect`) does not compile (shared and mutable borrow of
`ctl.node`).

Fix text (add to "Names", mr-gui): "`node_screen::resolve_default` is replaced by
`fn resolve(remembered: &[PathBuf]) -> PathBuf { cookie::system_default_cookie_file_remembered(remembered) }`.
In `start`, `let remembered = ctl.node.remembered().to_vec(); let resolve = || resolve(&remembered);`
before `begin_start_up` / `begin_connect`. `install` keeps `Node::new(.., resolve(&[]))`.
`set_cookie_paths` calls `node.load_remembered(paths.clone(), &|| resolve(&paths))`.
No other caller resolves the default."

### I-2 [03b4a89] S4a to S4c build blocks whose components arrive only at S5a

Location: S4b ("`ConnectedLine` is built with the look of D24-E32 (4) here, on
`SelectableNotice` from S5a"); S4a (`node-network`), S4c (`node-first-run`); "Names"
`ui/round/parts.slint` (look properties and `SelectableNotice` are S5a's).

Failure: `SelectableNotice` and `SelectableText`'s `font-family` / `color` properties
do not exist until S5a's GREEN, so S4b cannot build `ConnectedLine` on
`SelectableNotice`, and S4a/S4c cannot give "Network: signet" or the first-run line
the D24-E32 (19) look as blocks. The implementer must decide whether to pull S5a's
component work forward (which then makes some S5a RED rows pass at RED) or to build
plain texts and convert later.

Fix text (S4b, replacing the sentence): "At S4b, `ConnectedLine` is an `ActionNotice`-
shaped element: an `Icon` (`d` `M5 12l5 5 9-10`, `stroke` `Theme.ice`, 14 px, x 0,
y 2 px) and a `Text` from x 20 px (`Theme.body`, `Theme.body-size`, `Theme.text`,
`wrap: word-wrap`), id `node-connected` on the element. Likewise S4a's `node-network`
and S4c's `node-first-run` are plain `Text`s with their D24-E32 (19) look. S5a's GREEN
converts all three to `SelectableNotice` / `SelectableText` with the same look; until
then `node_form_selectable_blocks` is RED on them (quote that failure in S5a's RED
message)."

### I-3 [e3e9ed2] `fold_i1_status_bar_every_retry_state_text_and_retry`'s second loop breaks at S4a and has no rule

Location: "Existing tests" G4 line ("its "Node" case expects the name only"); S4a row
`fold_i1_status_bar_every_retry_state_text_and_retry`; `crates/mr-gui/tests/
round_screens.rs` L1877-1990 ("Every other state that shows Retry").

Failure: that loop builds a window per state (Node too old, Syncing, Tip old, Pruned,
Node error, …), runs `start_up(&app)`, and asserts the status bar holds the text once
and one enabled Retry. A start-up try that does not give Synced opens the Node screen
(`AfterConnect.open_node_screen`), so the route is `Node`: after S4a's GREEN the bar
there shows the name only and every case fails. The G4 rule names only the
`("Node", |_| {}, Route::Node)` case; the implementer must invent the rewrite (or STOP).

Fix text (G4 line and S4a row): "… and in its second loop ("Every other state that
shows Retry"), after `start_up(&app)` and `assert_eq!(state_name(&app), name)`, first
assert `route(&app) == Route::Node`, the bar's texts hold `name` and not `text`, and
`bar_retry(&app).is_none()`; then `to_start(&app)` and run the existing size loop on
the start screen unchanged."

### I-4 [e3e9ed2, 03b4a89] S1 and S2 rows fail or do not compile on the Windows CI job

Location: S1 `cookie_read_failure_kinds`, `cookie_read_real_files`,
`check_1_cookie_unreadable_u1a`; S2 `remember_skips_unrememberable` ([03b4a89] for
the `OsStr::from_bytes` case). Gates: the Windows job must be green before the PR
leaves draft.

Failure: `io::Error::from_raw_os_error(21)` and `(13)` are Unix errno values: on
Windows 21 is ERROR_NOT_READY and 13 ERROR_INVALID_DATA (kind `InvalidData`), so the
expected texts `Is a directory (os error 21)`, `Permission denied (os error 13)` and
kind `PermissionDenied` fail there. On Windows, reading a folder fails with error 5
("Access is denied."), so `check_1_cookie_unreadable_u1a`'s real folder case gets
another text. `OsStr::from_bytes` (`std::os::unix::ffi::OsStrExt`) does not compile
for `x86_64-pc-windows-gnu`. "U1, U1a on Linux" in a Pins cell does not say how the
rows are gated; the implementer must decide per case.

Fix text: "`cookie_read_failure_kinds`: the raw-error cases are `#[cfg(unix)]`; under
`#[cfg(windows)]` the folder case is `from_raw_os_error(5)` with `is_dir` true → kind
`Folder` and not a folder → kind `PermissionDenied`, each with text
`err.to_string()` (the system's own wording). `cookie_read_real_files` is
`#[cfg(target_os = "linux")]`. `check_1_cookie_unreadable_u1a`'s real-folder case
compares the head's error text with `std::fs::read_to_string(&d).unwrap_err().to_string()`,
not a literal. `remember_skips_unrememberable`'s non-UTF-8 case is `#[cfg(unix)]`
(Windows: none, a Windows `OsString` from ill-formed UTF-16 is not needed)."

### I-5 [e3e9ed2] `node_form_selectable_blocks` never shows the first-run line

Location: S5a row `node_form_selectable_blocks` (states: "U1 at the start-up try with
a store holding two paths and the Port field emptied").

Failure: the first-run line shows only "when no cookie file was remembered when
Refugium started"; a store holding two paths is a remembered file, so the line is
absent in that state and in the other three (Not connected, Synced, Tip old). The
row claims to pin "the first-run line" as a block but cannot see it: a first-run
line built as a plain `Text` passes the row, and `round_blocks_keep_their_look`
(a source read of font tokens) passes it too.

Fix text: "states: Not connected with a store holding two paths (the list's rows
show); U1 at the start-up try with no store and the Port field then emptied (the
first-run line, Port's refusal and the state's text show); Synced with Show details
open; Tip old. Catches adds: (first-run-text) the first-run line a plain `Text`."
Add that mutant to S5a's Build mutants.

### I-6 [e3e9ed2] "Save when the list changed" against "each Synced Connect saves"

Location: "Names" (`AfterConnect` gains `remembered_changed: bool` "(the list changed:
the controller saves it)"; `set_cookie_paths` saves "after a Connect whose
`AfterConnect.remembered_changed`"); S4c row `node_screen_reads_store_once` ("each
Synced Connect saves the list"); spec "When a Connect gives Synced …, its path moves
to the top … writes `cookie-paths.tmp` …, then renames it".

Failure: a Synced Connect whose path is already at the top leaves the list unchanged.
Under "Names" nothing is saved; under the row (and the spec's literal reading) it is.
The row's "start-up try and two Connects" will normally repeat one path, so the
"Names" build fails the row; the implementer must pick one.

Fix text (Names): "`AfterConnect` gains `save_remembered: bool`: true whenever the
Connect gave Synced (the list moved or not; the spec writes the file at every
Synced), false otherwise." Row `node_remembers_on_synced` adds: "a second Synced
Connect with /a while /a is at the top → list unchanged, `save_remembered` true".
Row `node_screen_reads_store_once`: "`saved().len()` is 3 after the start-up try and
two Connects, all Synced at one path".

### I-7 [e3e9ed2, 03b4a89] Most of S5a's drag and keyboard rows can never be shown to fail

Location: S5a `selectable_drag.rs` rows and `no_page_sets_mouse_drag_pan`; S5a
"Build mutants"; "Implementer protocol" ("the RED commit's rows fail for the reason
their Catches cell gives").

Failure: today's `SelectableText` already gives what `selectable_text_held_drag_selects`,
`…_drag_selects_on_still_page`, `…_click_word_and_paragraph`,
`…_keyboard_select_all_copy`, `…_wheel_scrolls_page`, `…_shift_arrow_selects`,
`…_tab_leaves_block`, `selectable_text_quick_drag_pans` and
`no_page_sets_mouse_drag_pan` assert. At RED they either fail only to compile (no
`SelectableHarness` yet) or pass (if the harness is added at RED); the plan says
neither where the harness goes nor that these are guard rows. Six of them
(held-drag, still-page, click word/paragraph, select-all/copy, wheel, Tab-leaves)
have no GREEN build mutant either, so their Catches cells are never exercised: the
one question's "will every RED row fail on the wrong implementation it names" is
unanswered for them.

Fix text: "S5a's RED commit adds `ui/round/harness.slint` with `SelectableHarness`
(today's `SelectableText` and `PanelLines`, `PanelLines` exported; `SelectableNotice`
a stub with the `ActionNotice` body), so every row compiles. The nine rows above are
guard rows: they may pass at RED, and the RED message lists them as such. S5a's Build
mutants add, each alone: an overlay `TouchArea` over `SelectableText`
(`selectable_text_held_drag_selects`, `selectable_text_drag_selects_on_still_page`);
`enabled: false` on its `TextInput` (`selectable_text_click_word_and_paragraph`); the
harness's two-line block as two `SelectableText`s (`selectable_text_keyboard_select_all_copy`);
`SelectableText` inside its own `Flickable` (`selectable_text_wheel_scrolls_page`);
a `FocusScope` around the input whose `key-pressed` accepts Tab
(`selectable_text_tab_leaves_block`)."

## Minor

- M-1 [e3e9ed2] `http.rs` L88 `Signing::Connect(None) => Err(Failure::CookieUnreadable)` is the third G1 hit but not a read error, so "S1 GREEN: `read_or_failure`" does not apply; name its variant (`CookieMissing`). Fails closed (unreachable after check 1).
- M-2 [e3e9ed2] Block ids inside components (`ShownValue`, `TextLines`, `MrPanel`) are not named, and `round_blocks_keep_their_look`'s source read does not say how it treats a component's defaults (an amber `SelectableNotice` that sets no `color`); the named mutant is caught either way.
- M-3 [03b4a89] The focus move is tested only by the route at Synced; the spec's "a Connect started on the Node screen" also excludes a Retry pressed on Balance or the status bar, after which the holder opens the Node screen before Synced (focus then moves; benign; conditions: a Retry off the Node screen, then opening it while the Connect runs).
- M-4 [03b4a89] `status_bar_state_text_block`: "the page at its top" and "Tab to the block" conflict (forward Tab passes every page control first and scrolls the page); say "with nothing focused, Shift+Tab twice (the bar's Retry, then its block)". The GREEN (in-page) mutant STOPs a weak row.
- M-5 [e3e9ed2] RED commits that use new variants and APIs cannot compile, while the protocol asks for one runtime failure line per row; say whether a compile failure is an accepted RED (the GUI plan's §6 accepted "fails (or fails to compile)"), or that RED adds signature stubs.

## Nit

- N-1 [e3e9ed2] `cookie::read_failure(path, err, is_dir)` uses no `path` in its stated rule (an unused parameter fails `-D warnings`); drop it or say what it is for.

## Deferred minors in touched text (re-graded)

D24-E32 touched "Remembered cookie files" (items (3), (19), (20)) and §5.5. Open items
whose text it touched: `walk2-pr1-spec-r1-deferred-minors` M-4 (no "Forget" for the
field's own path) and M-5 (a relative path remembered as typed): both still fail
closed, still Minor. `walk2-pr1-spec-r2-deferred-minors` N-2 (rails as pages):
`no_page_sets_mouse_drag_pan` scans every `.slint` file, so a rail cannot set it
either; still a Nit. None is now C or I.

## Design concern (ungraded)

`balance_round::refresh` re-sets `[string]` models (`lines`, `members`) on every node
change and on the once-a-minute redraw; blocks built in `for` loops over them are
re-created then, dropping a focused block's focus and selection.
