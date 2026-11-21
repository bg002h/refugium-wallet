**⚠ Important (current code): Brian's one-Refugium-per-file ruling (walk item 10, 11-16) was never built: after Open, Close and new work autosave INTO the old file (H-9 reproduced: save line "Autosave is on: bmo.", file grows to 2 items). No overwrite: the old item is kept byte for byte (row run, plant fails it).**
Author: Claude Opus 5.5 (claude-opus-5-5), architect + FIX author. Not reviewed (Brian's speed ruling: GUI-only, no FIX review round).

# FIX file-workflow: one Refugium per file, Close closes the file, New, Save as…, title and file line

Base: refugium-wallet `origin/build/screens-plan` 9baeadd (read via `git -C /scratch/cache/wt-rw-screens-build show`;
probe copy `git archive` at /scratch/cache/arch-file-workflow/rw). design/SPEC_gui_save_load_v0.md is identical on
origin/main and on this branch (`cmp`: SAME). Track: GUI-only (rv saveload + mg), one builder, wording decided here
and logged (Notes N9). Settled, not re-opened: Word is the model (memory save-load-follows-word); G4-G7 of
agent-reports/architect-word-gap-audit.md; S1 title texts (status/mrgui-open-save-walk.md item 16); one Refugium per
file (item 10); no field cards exist, alpha (memory no-field-cards-yet): no migration text, but no item is lost silently.

## 0. Findings on current code
- **I-1 (Important) H-9 / walk item 10 unbuilt.** Close ends the item and keeps the file open (model.rs:1608-1620
  `end_item`, no `close()`); the next work is `Action::Add`, appended (model.rs:961-976, 1822-1825 `add_item`). Also
  appended: a change after Mint that clears the card (model.rs:940-948 -> `Action::Add` / `AddSetup`) and a plate typed
  onto an opened finished setup (model.rs:954-960 -> `AddRestore`). Row `fw_h9_new_work_after_close_keeps_the_old_item`
  (run, §9) prints `FW H9 save line after Close + new Create: On("Autosave is on: bmo.")` and `items after the autosave: 2`.
  **Data loss: NO.** The old item is byte-equal after the autosave (PASS); with a plant making `Action::Add` overwrite
  item 0 (model.rs:1822-1825 -> `file.convert(items[0].id, ..)`) the same row FAILS ("the old item is byte for byte as it
  was"; items 1). So Brian's setup c3884aa2 is still in bmo, beside the new work. Under this FIX bmo opens read only (D8).
- **I-2 (Important) "Create a Refugium" after Open continues the opened draft.** The start button navigates straight to
  Route.create-setup (ui/shell.slint:368) with Create's model untouched, and a change rewrites the open item
  (`Action::Save(id)`, model.rs:933-939). A holder who reads the button as New (Brian item 9) edits the old draft in
  place. Not silent (the old inputs show on screen); fixed by D4.
- **M-1 (Minor)** Window title fixed "Refugium Wallet" (ui/shell.slint:329); off Create/Restore nothing names the open
  file (save line only, shell.slint:313-321). Fixed by D10, D11.

## 1. Decisions (each binding; "the work" = what Create or Restore holds)
- **D1 One Refugium per file.** A file this version writes holds exactly one item, for its whole life. No model path
  appends an item: `OpenFile::add_item` is called only by tests after this FIX. The one item may change kind in place
  (Create draft -> finished setup at Mint; Restore draft -> finished setup at Watching), as today.
- **D2 One work per window.** The window holds at most one piece of work: Create's or Restore's. D4 enforces it.
  The model's two-screen code (T8b, `SaveLine::OtherItem`, "the other screen's input becomes a new item") is left in
  place, unreachable from the GUI; do not delete it (keeps the diff small).
- **D3 Close closes the file (G5).** Header "Close" writes any due save (as today), then ends the work (Create and Restore
  fresh) AND closes the file (lock released, K1 zeroized) and shows the start screen. A failed save asks T36/T37/T28 as
  today; their "Save" and "Close without saving" end the work and close the file too. Close is shown while a file is open
  (unchanged: hidden after T20). Close with work the file cannot take (D6, D8) asks T36's form with that text (T39,
  T39R or T40) in its message line; its "Save" opens the Save as dialog (D5).
- **D4 New (G6).** "Create a Refugium" and "Open a Refugium from its plates" on the start screen start new work. When the
  window holds work (a file open, or Create or Restore has input, or a Minted card not saved) they first end any running
  save and write any due save (as "Open saved work" does), then ask the New question (T42 to T45), the close-and-open
  question's twin: same modal, same buttons, same default (T42: "Close and start" primary default, "Go back"; T43-T45:
  "Save" primary default, "Close without saving" amber, "Go back"), same Save flow. "Close and start" / "Close without
  saving" / the end of a "Save": Create and Restore fresh, the file closes, then Create step 1 (or Restore step 1, after
  RestoreBridge.opened()). Window close while it shows: as T32 (removed, close question asks). With nothing held: as today, no question.
- **D5 Save as… (G4).** Header button "Save as…" (U+2026), right of Save, left of Close, on Create and Restore, shown while a
  file is open. It opens the Save dialog (same fields, checks T4-T7, T6b, T25-T27) with T38 as its first line. The new
  file's one item is: (a) when the work is the open item's (attached): that item as the next save would leave it, kind and
  every record byte for byte (unknown kinds and the name record included), computed in memory; (b) when the work is
  detached (D6) or the file is read only (D8) and the work is not the item: what a first save of the work writes today
  (`press_save_create` / `press_save_restore`). On success the old file is closed first (lock, K1), never written, and the
  new file is the open file (title, T2). Go back: nothing changes. A failure: the dialog stays with its text; the old file
  stays open, unchanged. The old file is never given the due change (Word: Save As leaves the old document as last saved).
  The header "Save" opens this same dialog whenever the work cannot go into the open file (D6, D8), and in a read-only
  file always. "Save" in T15/T16, T33-T35, T36/T37 and T43-T45 does the same (`advance` gains a Save-as step).
- **D6 A different Refugium detaches.** With a finished setup open: a Create change that clears its card (or a Mint
  giving another card), or a Restore change to its card strings or digest, writes nothing to the file. The work is then
  unsaved and the save line reads T39 (Create) or T39R (Restore); the close question counts it (T15 family). The file
  stays open (the title shows "Not saved"; the start screen's line names the file). When the inputs return to the item's
  (Mint again gives the same card; the card and digest are typed back), nothing is due again and T2 returns.
- **D7 The same Refugium's plates stay in its item.** With a finished setup open in Restore, plates and seat checks typed
  while the card strings and digest equal the item's are written INTO that item: its 0x0006 and 0x0007 records are
  replaced by Restore's, appended after the item's other records; every other record (card 0x0004, digest 0x0005, kit notes
  0x0009, Create draft 0x0002, Mint replay 0x000A, name 0x0003, unknown kinds) stays byte for byte; kind stays 3; no step
  record is written. Restore never trusts these records: Watching needs a Check in this session (watch.rs:314-323 `kept`
  needs this generation's result). A Create-made setup that gains plates opens on step 5 next time (draft.rs:142).
- **D8 Files that already hold several items (Brian's bmo).** Open shows the list (as today), with T41 above the rows.
  The file is read only for this window: no autosave, no Save, no Continue writes it; the list's Delete (T22, asked,
  "This cannot be undone") stays and is the one write. The save line reads T46 while the opened item is unchanged, T40
  once a change is due; the title follows D10 (unchanged: "<file name> - Refugium Wallet"; a due change: "Not saved -
  ..."). Save / Save as… put the opened item (with the change) in a new one-item file (D5 a). To split bmo: open a row,
  Save, name the file; repeat per row (password each time). Refuse: rejected (strands the items). Auto-split: rejected
  (needs names per file, G15 says the holder names files).
- **D9 Autosave target** = the open file's one item, and nothing else; table §4.
- **D10 Title (G7/S1).** `title` binds to the model: "Not saved - Refugium Wallet" whenever the close question would ask
  (`close_question_with(..).is_some()`, D6/D8 cases included); else "<file name> - Refugium Wallet" with a file open;
  else "Refugium Wallet". Precedence Not saved > file name (S1's purpose: an unsaved or failed save on every screen; the
  file line still names the file). During the 1-2 s before a due autosave the title keeps the file name (close question
  does not ask: model.rs:1907).
- **D11 The file line ("which file am I in").** One composed text F = [T48a | T48b] then, when the close question would
  ask, the matching unsaved part (T48c-T48g), joined by one space. Shown: on the start screen above its buttons; under
  every StartFlowHeader that has no save line (Node, Dashboard, Receive, Send and every other header instance without
  `save-shown: true`). Create and Restore keep their save line (T2 names the file). Empty F: no line.
- **D12 Return to your work.** While the window holds work, the start screen shows "Return to your work" as its first
  button (before "Create a Refugium"; Up/Down chain extended; initial focus unchanged). It navigates to Create when the
  work is Create's, else to Restore (its current step). The work is Restore's when the open item is on Restore, or no item
  is open and Restore has input.
- **D13 H-3 (a minted setup that cannot be continued).** File behaviour after T31: the file is open with no item; nothing
  autosaves; "Go back" closes the file (direct open) or shows the list (several-item file); "Open in Restore" opens the
  item, whose plates D7 then writes in place. Back to start -> "Create a Refugium" asks T42 ("Close bmo and start a new
  Refugium?..."), so H-9 cannot recur. T30's offer, T31's text and the minutes-long Continue are not changed here
  (owed to the H-2/H-3 triage, walk items 5/H-2).

## 2. Texts (exact; rv saveload/texts.rs consts; spec SL-19 list)
| id | where | text |
|---|---|---|
| T38 | Save as dialog, first line | Save your work as a new file, with its own password. <file name> closes and stays as it is. |
| T39 | save line (D6, Create) | Not saved: <file name> keeps the Refugium you minted, so this change makes a new Refugium. Save to put it in a new file. |
| T39R | save line (D6, Restore) | Not saved: <file name> keeps its Refugium, so a changed Refugium plate or Refugium digest is a new Refugium. Save to put it in a new file. |
| T40 | save line (D8, change due) | Not saved: <file name> holds more than one Refugium, so this version does not write it. Save to put your work in a new file. |
| T41 | list, above rows (D8) | <file name> was saved by an earlier version and holds more than one Refugium. This version keeps one Refugium in each file: open one, then Save puts it in a file of its own. Only Delete changes <file name>. |
| T42 | New question, saved | Close <file name> and start a new Refugium? All your work is saved in it: there is no unsaved work. |
| T43 / T43R | New, T15 case | Close your work and start a new Refugium? Your work in Create is not saved. / ... Your work in Restore is not saved. |
| T44 / T44R | New, T16 case | Close your work and start a new Refugium? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both. / Close your work and start a new Refugium? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both. |
| T45 | New, card only | Close your work and start a new Refugium? The Refugium you minted is not saved anywhere: Close without saving loses it. |
| T46 | save line (D8, unchanged) | <file name> holds more than one Refugium, so this version does not write it. Save to put this one in a file of its own. |
| T47a/b/c | window title | <file name> - Refugium Wallet / Not saved - Refugium Wallet / Refugium Wallet |
| T48a | file line | Open file: <file name>. |
| T48b | file line (D8) | Open file: <file name>, which this version does not write. |
| T48c/d | file line, T15 / T15R case | Your work in Create is not saved. / Your work in Restore is not saved. |
| T48e/f | file line, T16 / T16R case | Your work in Create and the Refugium you minted are not saved. / Your work in Restore and the Refugium you minted are not saved. |
| T48g | file line, card only | The Refugium you minted is not saved anywhere. |
| labels | buttons | "Save as…" (accessible name the same), "Close and start", "Return to your work" |
`<file name>` = the file name only (as T2, `file_name_of`). " - " in T47 is space, U+002D, space (S1 as ruled).

## 3. Build (exact)
**rv `saveload/model.rs`** (`SaveSession`):
1. `install`: close any file still open first (`if let Some(mut f) = self.file.take() { f.close() }`), then as today;
   new field `several: bool` reset there and in `close()`; set `session.several = true` in `finish_into`'s `_` arm (two
   or more rows) after `install`.
2. `pending`: arm `(None, _)` returns `None`. Arm `(Some(id), SetupRestore)`: when Restore's 0x0004 list and 0x0005 list
   equal the item's (data, in order) and the records differ -> `(Action::SaveInputs(id), records_bytes(&to_draft,false),
   to_draft filtered to kinds 0x0006/0x0007)`; card or digest differ -> `AddRestore` as today (it is detached, item 3).
3. New `fn new_file_needed(&self, create, restore) -> Option<String>`: `None` unless an item is open and `pending` is
   `Some(action)`; then `several` -> T40; `Add` or `AddSetup` (from SetupCreate) -> T39; `AddRestore` -> T39R; else `None`.
   Filled with the file name.
4. `autosave_due_with`, `begin_save_with`, `begin_minted`: treat a pending whose `new_file_needed` is `Some` as no save
   (no job; `begin_save_with`'s failed-Restore retry line unchanged). `is_due_with` unchanged (it counts it).
5. `press_close_with`: `new_file_needed` Some -> new `Closing::Asks` (no job, nothing ends). Otherwise as today, and
   `end_item` is followed by `self.close()` wherever Close ends the work: `press_close_with` Ended, `finish_close_with`
   true, `end_item_without_saving`, `close_without_saving_with`.
6. `close_question_with`: `held_open` also needs `session.new_file_needed(create, restore).is_none()`.
7. New `pub fn save_line_with(&mut self, on_restore, create, restore) -> SaveLine`: `new_file_needed` Some -> `Failed(t)`;
   `several` and nothing due -> `Failed(T46 filled)`; else `save_line_for(on_restore, that screen's has_input)`.
8. New Action `SaveInputs([u8;16])` (shape SetupRestore); `SaveJob::run` -> `file.set_inputs(id, &records)`.
9. New New-question API mirroring `press_open_with`/`close_and_open`: `open_q` becomes `Option<OpenQ{text, saved, then}>`,
   `pub enum Then { Open, New(NewWork) }`, `pub enum NewWork { Create, Restore }`; `pub fn press_new(&mut self, create,
   restore, what) -> bool` (true: nothing held, go now; false: the question shows; text by `new_form_of` = T42/T43/T43R/
   T44/T44R/T45 exactly as `open_form_of` maps T32-T35); `pub fn open_question_then(&self) -> Option<Then>`; `pub fn
   close_and_start(&mut self, create, restore) -> Option<NewWork>` (as `close_and_open`, returns the kind, no dialog).
10. Save as: `SaveDialog::press_save_as(&mut self, svc, session: &SaveSession, create, restore) -> Option<CreateJob>`:
    `None` while `session.running` (caller waits, item 14); detached or (several and the work differs from the item):
    as `press_save_create`/`press_save_restore` by the work's screen; else `First::Item(kind, records, shape, key)` from
    `OpenFile::preview(id, action)` (the body edit `save`/`convert`/`set_inputs` would make, on a clone, never written)
    or the item unchanged when nothing is due. `CreateJob::run` writes it with `OpenFile::create(svc, path, pw, kind,
    records)`. `SaveDialog::finish` unchanged (install closes the old file, item 1).
11. Free fns: `pub fn window_title(create, restore, session) -> String` (D10), `pub fn file_line(create, restore,
    session) -> String` (D11), `pub fn holds_work(create, restore, session) -> bool` (D4/D12), `pub fn work_on_restore(
    restore, session) -> bool` (D12); `SaveSession::list_intro(&self) -> Option<String>` (T41 while the list shows and
    `several`).
**rv `saveload/file.rs`**: `pub fn set_inputs(&mut self, item, records) -> Result<(), SaveError>` (commit: drop the item's
0x0006/0x0007 records, push `records` at the end, `saved_at` now; kind kept); `pub fn preview(..) -> Option<Item>`
(item 10). Factor the three edit closures so `commit` and `preview` share them.
**mg `src/save_load.rs`**: 12. `push_state`: use `save_line_with`; set bridge `window-title`, `file-line`,
`work-held`, `save-intro`, `list-intro`, `open-question-go-label` ("Close and open" | "Close and start").
13. `failure_text` takes create and restore and uses `save_line_with` (its Failed/Changed texts).
14. `header_save_for`: several, or `new_file_needed` Some -> open the Save dialog in Save-as mode; new `header_save_as`
    (always Save-as mode). Save-as mode: `ctl.save.save_as = true`, intro T38; `save_press` calls `press_save_as`; while a
    save runs it shows T7 busy and `jobs_ended` presses again when that save ends (flag `save_as_waiting`).
15. `close_item`: `Closing::Asks` -> `ask_after_failed_close`. `item_ended` unchanged (start screen).
16. `advance`: before `Step::Save`, `new_file_needed` Some -> `Step::Dialog` in Save-as mode; new `After::StartNew(NewWork)`
    whose Done calls `close_and_start` then navigates (Create: Route::CreateSetup; Restore: `RestoreBridge.opened()` then
    Route::Restore).
17. New callbacks `start-create`, `start-restore`, `return-to-work`, `header-save-as`; `start-*` run `continue_open`'s
    pre-steps with `Then::New` then `press_new`.
**mg ui**: 18. `AppWindow.title: SaveLoadBridge.window-title` (bridge default "Refugium Wallet").
19. StartScreen: `file-line`, `work-held`, callback `return-to-work`; the line under the "START" kicker (body-min,
    text-muted, word-wrap; visibility is item 28's deferred design consult); `return-button` first when `work-held`.
    shell.slint:368-373 call `SaveLoadBridge.start-create()` / `start-restore()` instead of navigating.
20. StartFlowHeader: `save-as-shown` + callback `save-as` (id `header-save-as`, between Save and Close); `file-line`
    shown when `!save-shown && file-line != ""`; every instance binds `file-line: SaveLoadBridge.file-line`, Create and
    Restore bind `save-as-shown: SaveLoadBridge.file-open`.
21. SlSaveDialog: `SaveLoadBridge.save-intro` as its first line when not empty; the list: `list-intro` above the rows;
    the question modal's first button label `open-question-go-label`.

## 4. Autosave target (D9)
| After | Open file | Autosave writes |
|---|---|---|
| First Save / T24 Save | the new file | its one item |
| Open, one item | that file | that item in place; a finished setup: only D7's plates/seat checks |
| Open, several items | that file, not written | nothing (Delete only, asked) |
| T30 shows, T31 shown | that file, no item | nothing |
| Continue succeeds | that file | nothing until D6/D7 apply |
| Mint, Create draft open | same | the item becomes a finished setup (as today) |
| Change after Mint clearing the card; Restore card/digest change | same, detached (T39/T39R) | nothing |
| Save as… | the new file; old closed | the new file only |
| Close / New (after its question) / Close and open | none | nothing until a first Save |
| T20 | none | nothing (T20 latch, as today) |

## 5. Word-difference table (memory save-load-follows-word)
| Behaviour | Word | Reason |
|---|---|---|
| Several-item files open read only (D8) | opens any document read-write | one Refugium per file (item 10); writing one item of a several-item file keeps the confusion Brian named |
| A change that makes another Refugium is not saved into the file (D6) | edits save in place | the file's minted Refugium may already be on steel; overwriting would leave plates with no file record |
| New closes the current work (D4) | New opens a second window | one file per window (SL-6), one-window app |
| New asks even when all is saved (T42) | never asks | Brian item 14 (ask anyway, with the reassurance); T42 copies T32 |
| Save as… asks a password (typed twice) | keeps the protection settings | the password is zeroized after the KDF (SL-2); a new password is G4's purpose |
| Save as… cannot replace an existing file (T6) | asks Replace | G16 kept (Brian walk L30-33) |
| Title shows "Not saved" instead of the name while unsaved | name plus a marker | Brian S1 (item 16); the file line still names the file |
| "Return to your work" on a start screen | no start screen | the start screen holds New and Open; one window |
| Autosave (G14), no default name (G15), reopen asks the password (K1) | | kept, as audited |

## 6. Funds and data-loss relevance
Funds: none (the file holds public data; T3). Data-loss-relevant, each guarded by a row in §9: D7 (rewrites a finished
setup: every record but 0x0006/0x0007 byte for byte), D5 (copies a finished setup: exact; the old file never written
after), D8 (a several-item file is never written except by a confirmed Delete), D3 (Close writes the due save before it
closes; a failed save closes nothing), D6 (detached work counts as unsaved in every close question). "Close without
saving" in T43-T45 discards by the holder's choice and is never the default.

## 7. Spec (design/SPEC_gui_save_load_v0.md), same commit as the GREEN
SL-1 phase 3 row; SL-5 "What opens" (several -> list, read only); SL-5 question Save (drop "saves the other screen's input
as a new item"); SL-6 "One open file" (drop L283's "returns to that Create"; add D4, D10, D11, D12); SL-9 Close paragraph
(D3) and "Create a setup ... is a new item" (L369-371 -> D4), list (T41, read only); SL-10 finished-setup paragraph (D6,
D7); SL-11 "A change after Mint ... starts a new Create draft item" -> D6; new §SL-4 paragraph "Save as" (D5). Erratum:
`- **SL-E38 (Brian 2026-11-16 item 10, walk 2026-11-20 H-9).** One Refugium per file: Close closes the file (at
design/SPEC_gui_save_load_v0.md@origin/main:L361 "the file stays open and its key held"); ...` (L283 "returns to that
Create, as today" and L370 "is a new item of the open file" verified at origin/main). TRACE: replace `sl3_close_new_item`,
`sl5_change_after_mint_new_item`; add one row per §9 row (`sl3_` / `sl4_` / `sl5_` prefix by phase). SL-17 lists §10's
tests. SL-19 lists §2's texts. Run `scripts/spec-saveload-gate.sh` (FOLLOWUPS_FILE set) and its `--self-test`.

## 8. Not in this FIX
H-2 hang and T30's offer for a file that cannot rebuild (triage owed); Ctrl+S/Ctrl+O (G9/G10); file browser (S2);
save-line visibility (item 28). No mr or md-cli text changes, so no toolkit manual change.

## 9. RED rows
**Run (behavioural, rv `tests/save_file.rs`; rows in /scratch/cache/arch-file-workflow/fw_rows.rs, included at the file's
end).** Command: `env CARGO_TARGET_DIR=<dir> nix develop .#default -c cargo nextest run --locked -p refugium-view --test
save_file --no-capture --no-fail-fast -E 'test(/^fw_/)'` (log /scratch/cache/arch-file-workflow/red1.log). Unmodified code:
```
FW H9 save line after Close + new Create: On("Autosave is on: bmo.")
FW H9 items after the autosave: 2
PASS fw_h9_new_work_after_close_keeps_the_old_item          (guard; under the plant: FAIL "the old item is byte for byte as it was", items 1)
FAIL fw_red_change_after_mint_adds_no_item          fw_rows.rs:81 "the change is due as a new item of the minted file"
FAIL fw_red_close_closes_the_file                   fw_rows.rs:43 "Close leaves the file open"
FAIL fw_red_new_work_after_close_adds_no_item       fw_rows.rs:60 "new work after Close starts a save into the closed file"
FAIL fw_red_plate_on_opened_setup_stays_in_its_item fw_rows.rs:109 "the file gains an item" left: 2 right: 1
FAIL fw_red_several_item_file_is_never_written      fw_rows.rs:143 "a change to an item of a several-item file autosaves into it"
6 tests run: 1 passed, 5 failed
```
The builder moves these into save_file.rs proper (no `include!`), renames `fw_red_*` to their TRACE ids, and keeps the
guard. GREEN expected: all six pass.
**New-API rows (RED = the build fails, E0599/E0425; I did not run these):** rv: `fw_save_as_copies_setup_closes_old`
(minted_in_file; Save as -> new file's item records == old item's records, kind 3; old file bytes `fs::read` equal before
and after; `lock_is_free(old)`), `fw_save_as_draft_takes_the_due_change` (old file bytes unchanged), `fw_save_as_existing_
name_t6`, `fw_save_as_while_running_waits` (None while running), `fw_detached_texts` (T39 / T39R in `save_line_with`;
`close_question_with` = T15 / T15_RESTORE; `press_close_with` = Asks), `fw_detach_undone_by_same_card`, `fw_several_t41_
t46_t40`, `fw_several_delete_still_writes`, `fw_window_title_forms` (T47a/b/c incl. D8 and CLOSE_QUESTION cases),
`fw_file_line_forms` (T48a-g), `fw_new_question_forms` (T42-T45, T43R/T44R), `fw_close_and_start` (fresh models, file
closed, returns NewWork). mg (`tests/save_load_behaviour.rs`): `fwg_h9_walk` (one-item finished-setup file, Open in
Restore, Back to start, "Create a Refugium" -> T42; "Close and start" -> Create step 1, save line T1, bridge
`window-title` "Refugium Wallet", file bytes unchanged), `fwg_return_to_your_work`, `fwg_header_close_closes_file`
(Open saved work then shows the Open dialog), `fwg_save_as_button` (absent with no file; present with one; T38 line),
`fwg_file_line_off_create` (Node screen shows T48a), `fwg_several_read_only`, `fwg_new_question_keyboard` (focus on the
default, Esc = Go back, as G2).

## 10. Existing tests that change (mechanical rule: a failing existing test changes only if it asserts a rule §1 replaces; any other failure is a STOP)
rv save_file.rs, by grep of the replaced rules: `s2_new_item_after_close_is_a_create_draft_item` (delete; replaced by
fw_red_new_work_after_close_adds_no_item), `sl5_change_after_mint_new_item` (-> D6), `sl4_finished_setup_read_only`
(-> D7), `slp3_save_keeps_other_items`, `slp3_name_made_at_list` (-> D8: no write), `s2_open_saved_work_with_input_and_no_
item_is_t8c`, `sl3_close_save_fails`, `s2_close_without_saving_goes_when_a_save_starts`, `slp3_close_without_saving_does_
nothing_when_no_close_failed`, `s2_close_whose_save_finds_the_file_changed_shows_no_button`, `sl5_question_every_open`
(-> D3), `slp4_view_one_open_item`, `slp4_view_other_screen_unsaved`, `slp4_failed_close_shows_its_text_on_the_other_
screen`, `mut_p5_restore_item_waits_for_close`, `slp3_texts_match_spec`/`mut_p5_texts_match_spec`/`co_texts_pinned`
(new texts). mg: `sl3_close_new_item`, `create_work_on_start` (-> D4), `sl3_close_and_open_open_item`, `slp3_gui_close_
button`, `g8_header_close_*` (4), `s1_header_close_question_names_the_work`, `sl4_one_open_item`, `sl4_other_screen_
unsaved`, `slp4_gui_failed_close_other_screen_save_again`, `slp5_gui_mint_with_restore_open`. This list is a grep, not a
run: the builder's full run decides, under the rule above.

## Notes (working, appended as found)
- N1 `cmp` spec origin/main vs build/screens-plan: SAME, so `@origin/main` cites hold.
- N2 Probe build: refugium-view save_file, 1 m 05 s cold, target /scratch/cache/arch-file-workflow/target (deleted at end).
- N3 Plant for the H-9 guard: model.rs Action::Add -> `file.convert(file.body().items[0].id, ITEM_KIND_CREATE, ..)`;
  log plant1.log; reverted, `cmp` with `git show` original: REVERTED_OK.
- N4 Brian's exact click path between T31 and Create is unknown; the row reproduces the reported line via header Close.
  By reading (not run): Open in Restore + Create gives T8b instead (model.rs:858-865), so his path most likely ended
  the item (header Close) before Create.
- N5 Restore records never trusted: `from_setup` (draft.rs:138-151) sets step 3/5 only; `kept` needs this generation.
- N6 `rewrite` merges known kinds by position (file.rs:599-607): unusable for D7, hence `set_inputs`.
- N7 Delete kept (D8): removing it would change 4+ tests and the T22/T17c/T20b texts for no holder gain; it is explicit.
- N8 No plural "Refugiums"/"Refugia" exists in any rv/mg text or SPEC_ui (grep: 0 hits): texts say "more than one Refugium".
- N9 Wording decided by me under the speed ruling: T38-T48 and the three labels; log them in design/WORDING_REVIEW.md.
- N10 Ties taken the smaller way: Return goes to Restore's current step (not the Dashboard); Close stays hidden with no file.

## Essential files
- design/SPEC_gui_save_load_v0.md:240-298, 332-375, 401-441 (@9baeadd)
- crates/refugium-view/src/saveload/model.rs:607-660, 743-1000, 1094-1260, 1520-1621, 1762-1853, 1864-1921
- crates/refugium-view/src/saveload/file.rs:392-400, 571-699
- crates/mr-gui/src/save_load.rs:415-531, 572-642, 788-944, 1129-1364
- crates/mr-gui/ui/shell.slint:273-335, 363-380, 440-452; ui/start.slint:1-140; ui/round/save_dialog.slint:19-110, 166-235
- /scratch/cache/arch-file-workflow/fw_rows.rs and red1.log

counts: Critical 0 / Important 2 / Minor 1 / Nit 0 (current code); decisions 13; texts 22 + 3 labels; RED rows run 5 + 1 guard (plant run); new-API rows 19 (not run); Brian's-alone 0; STOP 0
