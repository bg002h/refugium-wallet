**⚠** architect saveload-p3-names: 10 answered; 1 prior rulings changed

Ruling on the builder's STOP (design/agent-reports/build-saveload-p3.md) at 380d31a. Two Importants are found and
ruled below (F1, F2). The exact texts for a Haiku folder are under "Exact texts" (E1-E10). They are the fold
input, so they run past the usual 150 lines; the ruling body above them is about 75 lines.

## Findings
- **F1 Important: `sl3_no_delete_finished` cannot be written at P3.** SL-9 with SL-E17 lists a finished setup
  only from phase 4, so no P3 list shows one, and the plan gate ties `sl3_` rows to phase 3
  (plan-saveload-check.py:11-12). A pure `deletable(kind)` test would pass without ever touching the list.
  Ruled: the row moves to P4 as `sl4_no_delete_finished` (E2-E10). This changes the settled count to
  RED P3 = 17 (12 to 11 view; 6 gui) and P4 to 11. It is the one prior ruling changed (the spec's TRACE phase);
  the reason goes into SL-E17's own bullet, so no new erratum is needed.
- **F2 Important: four more earlier rows break at P3 GREEN**, besides the two the builder named:
  - `sl1_close_due_save` (save_load_behaviour.rs:452): `press(&app, "Close")` now also matches the header Close.
  - `sl1_save_any_step` (save_file.rs:1648): `recs.len() == 1`.
  - `slp1_open_first_create_item` and `slp1_open_saves_to_opened_item` (save_file.rs:2461, :2517): exact records.
  These three gain the name record. Plan L182 makes changing them a STOP unless the P3 section names them. E2 names
  all six with their new expected output (the dates come from TestClock 1_000 and saved_at 6 at offset 0:
  1970-01-01). I put them in an "Earlier rows it changes" sentence, as P2 and P5 do, not in CHANGE lines: the gate
  ties CHANGE lines to the spec's SL-17 table.

## Answers (all in E1 unless noted)
1. **Local time.** `Clock::utc_offset_secs(&self, at_secs: u64) -> i32 { 0 }` is a provided method, so no existing
   Clock implementation changes. `SystemClock` reads `chrono::Local` for each instant. chrono 0.4.45 with `clock` is
   already locked (via slint, and mr-gui Cargo.toml:38); the stub's Cargo.lock diff is only `+ "chrono",`.
   Rejected: the `time` crate's local offset (it refuses in a multithreaded Unix process and is not locked);
   libc `localtime_r` (unsafe, Unix only); an offset with no instant (wrong across summer time).
2. **Format and file.** `KIND_NAME = 0x0003` is added to `KNOWN_KINDS`. New `OpenFile::add_item` and
   `OpenFile::delete_item`, because `save` refuses an item not in the body (`Changed`), and sl3_close_new_item and
   sl3_delete_draft need both. Rejected: letting `save` take a new id, since that weakens SL-7's Changed check.
3. **Records and names.** A Create draft item's records are written in the order draft, then name, by
   `CreateJob`/`SaveJob` (the model layer, so OpenFile-level rows are unchanged).
   - The entry is `items::create_entry(draft)`, read from the draft's `entry` and `preset` keys, so `begin_save` and
     `press_save` keep their signatures. "The preset's name" (D-16) is the card's title
     (`preset_card(..).title`), matching "Build my own", which is also a card title.
     Rejected: mr's id "owner-heir", which the holder never sees as a title.
4. **`saveload::items`.** `ItemRow`, `rows(body, clock)`, `create_entry`, `create_name`, `restore_name`,
   `setup_name`. An item counts as listed at P3 when it has item kind 1, holds 0x0002, and its draft loads. This
   keeps slp1_open_saves_to_opened_item's draftless kind-1 item hidden and matches T14's meaning.
5. **Model calls.** `OpenDialog::finish` and every P1 signature are unchanged. Two or more items give `true`
   with `list()` Some and Create untouched (the caller shows the list).
   - New: `Closing`, `item_open`, `list`, `open_item`, `delete_question`, `delete_item`, `list_go_back`,
     `press_close`, `finish_close`, `close_failed`, `close_without_saving`, `close_card_question`.
   - After Close, `begin_save` with no item adds a new item.
   - Close and Close without saving end with T20 (no file left).
6. **Texts.** `T8C`, `T22` and `T28` go in texts.rs. "Close" and "Close without saving" are Slint literals, as
   "Save" is (SL-19 lists them as labels).
7. **Slint.**
   - New SaveLoadBridge properties and callbacks, `SlItemRow`, three Modals and the StartFlowHeader inputs.
   - Element ids are given as qualified names, including `CloseQuestion::close-now`, which F2 needs.
   - Repeated row buttons are pressed with `find_by_element_id(..).nth(i)`, because `press_id` asserts there is
     exactly one element.
   - Rejected: the list as a new Route (more shell wiring, and no row needs it).
8. **Started date for an item saved before P3.** It is the local date of the item's saved-at as the file holds it
   before the save that writes the name. That is the nearest known date to its first save (D-16), and the list and
   the next save make the same name. Row text: E7.
9. **T8 to T8c.** In `sl1_open_refused_with_work` and `slp1_open_refusal_rules`, the file was first saved in this
   session, so its item is open, and both expect `texts::T8C` (E2).
10. **`sl3_no_delete_finished`**: see F1. Also `slp3_name_follows_entry` now names `choose_preset("owner-heir")`
    and "Owner and heir" (E7), and `sl3_t8c_with_open_item` uses a file of two drafts, so it holds whatever Q1 rules.
- Not ruled here: plan r1-m9, r1-m11 and r1-m12 are marked "Not built in P3" by the sweep (FOLLOWUPS:3796-3830).
  Plan whole-diff r2s2-m2 (the merge's append) is closed by slp3_name_made_at_list: a nameless item's first P3
  save appends 0x0003.

## Product questions for Brian
- **Q1.** "Open saved work" while a file is open, with no item open, and the file holds one item: does it show a
  one-row list, or open the item directly?
  - Recommend the list. SL-9 says this case "shows that file's list", and the list is the only way to Delete a sole
    draft.
  - The names hold either way: for "directly", the caller calls `open_item(0, ..)` when `list()` has one row.
  - Rows slp3_close_without_saving and sl3_t8c_with_open_item already hold either way.
- **Q2.** Where does a failed Delete's text (T17, T18, T21) show, and what does T20 do on Delete? No row reaches
  this, but GREEN's error path needs an answer.
  - Recommend: T22 closes, the row stays, the text shows above the list's rows, and T20 closes the list with T20
    on the start screen. This reuses the save texts and shows why the row stayed.
  - Names if accepted: `SaveSession::list_message(&self) -> Option<&str>` and
    `in property <string> list-message`.

## Runs (scratch under /scratch/cache/architect-saveload-p3; no worktree left)
- **View stub.** Run in the `git archive` copy `src/`, with `CARGO_TARGET_DIR=…/target`:
  `cargo check --offline -p refugium-view --tests`, rc=0. `--offline`, not `--locked`, because the lock only
  gains `"chrono"` under refugium-view.
- **View stub tests (nextest).**
  - stub_system_clock_zone, all PASS:
    - `TZ=Asia/Kolkata at=1762500000 offset=19800`
    - `TZ=UTC offset=0`
    - `TZ=America/New_York at=1762500000 offset=-18000`
    - `TZ=America/New_York at=1751328000 offset=-14400`
  - stub_default_offset_is_zero: PASS.
  - stub_create_entry: PASS ("Create draft", "Owner and heir", "Build my own"). owner-heir-tr is not offered at
    the default level, so the "(taproot)" title is read from cards.rs:53-57, not run.
- **GUI stub** (`nix develop .# -c cargo nextest run --locked --offline -p mr-gui --test p3_slint_stub`):
  stub_p3_ids PASS.
  - Counts: item-open 3, item-delete 2 (3 rows, 2 of them drafts); list-go-back, delete-confirm, delete-go-back,
    close-card-close, close-card-go-back, header-close and close-without-saving 1 each.
  - header-close is 0 with file-open false. close-without-saving is 0 with an empty save line (first run), which
    places it in the save line's row.
- **Plan gate.** Run in a detached scratch worktree of 380d31a, later removed with `git worktree remove --force`.
  - Baseline: `FOLLOWUPS=design/FOLLOWUPS.md nix develop .# -c bash scripts/plan-saveload-gate.sh static`
    gave `RESULT: 0 failure(s)`, rc=0.
  - With E1-E10 applied by `texts/apply.py`, the first try (E1-E9) failed: `FAIL coverage row
    sl3_no_delete_finished is not in the index`. E10 fixes that.
  - Final: rc=0, `ok   index: 134 rows (52 TRACE), phases and binaries agree`,
    `ok   FILTER lines cover the 134 rows`, `RESULT: 0 failure(s)` for both parts, 23 ok lines, all 13 red proofs
    ok.
  - Diff: `…/plan-edits.diff` (PLAN +114/-10 lines, SPEC 4, coverage 2).
- Not run: the new expected values in E2. They need GREEN code; the P3 builder's green-group run checks them.

## Exact texts (fold input; apply in order; each "Replace" target occurs once)
E1 design/PLAN_gui_save_load_v0.md (insert the P3 Names block before the Rebase heading). Replace:
~~~old
## Rebase over S5, S6 and Preset
~~~
~~~new
### Names for P3 (architect-saveload-p3-names)

Scope as for P1b to P1d: private and `pub(crate)` items no row calls are the implementer's; a row that needs
an item this list lacks is a STOP. Compile-checked at 380d31a: the refugium-view signatures as stubs
(`cargo check -p refugium-view --tests`), the Slint names by a stub test that finds each element id.

- **Local time** (`saveload::file`): `trait Clock` gains the provided method
  `fn utc_offset_secs(&self, at_secs: u64) -> i32 { 0 }` (seconds east of UTC in force at Unix second
  `at_secs`, so a summer date reads its own offset). `SystemClock` overrides it with
  `chrono::Local.timestamp_opt(at, 0).single()` and `offset().local_minus_utc()` (0 when `at_secs` is out of
  range). refugium-view's `[dependencies]` gain `chrono = { version = "0.4.45", default-features = false,
  features = ["clock"] }` (already in Cargo.lock through slint and mr-gui: no new crate). Every date or time P3
  shows or stores is `at + utc_offset_secs(at)` for its instant `at`, as `YYYY-MM-DD` or `YYYY-MM-DD HH:MM`;
  rows inject the offset with a test `Clock`.
- **Format and file**: `format::KIND_NAME: u16 = 0x0003` (tier 1, UTF-8); `file::KNOWN_KINDS` becomes
  `&[KIND_CREATE_DRAFT, KIND_NAME]`. `OpenFile` gains
  `pub fn add_item(&mut self, kind: u8, records: &[Record]) -> Result<[u8; 16], SaveError>` (appends a new
  item, its id from `svc.random`, saved-at the clock's) and
  `pub fn delete_item(&mut self, item: [u8; 16]) -> Result<(), SaveError>` (removes the item and every record
  it holds, unknown kinds too; an item not in the body is `Changed`), both with `save`'s checks and write.
  `save` is unchanged.
- **A Create draft item's records**: every model write (`CreateJob`, `SaveJob`) writes the draft (0x0002,
  tier 2) then the name (0x0003, tier 1), in that order. The name is
  `items::create_name(&items::create_entry(&draft), started)`, where `started` is the date the item's name
  record already ends with (D-16; a name record not ending ", started " and a date is written back as it
  is); with no name record (an item saved before P3), the local date of the item's saved-at as the file
  holds it before this save; for a new item, the local date of now.
- **`saveload::items`** (new, all `pub`): `struct ItemRow { id: [u8; 16], name: String, kind: &'static str,
  step: Option<String>, last_saved: String, deletable: bool }` (`#[derive(Clone, Debug, PartialEq, Eq)]`,
  `pub` fields: `kind` "Create draft", "Restore draft" or "Finished setup"; `step` a draft's
  "Step <n>: <title>"; `last_saved` "Last saved YYYY-MM-DD HH:MM"; `deletable` true for a draft);
  `fn rows(body: &Body, clock: &dyn Clock) -> Vec<ItemRow>` (the items this build opens, in file order: at
  P3 an item of item kind 1 holding a 0x0002 record that `from_draft` loads; a missing name is made as
  above); `fn create_entry(draft: &[u8]) -> String` ("Build my own" for entry `build_my_own`; for a chosen
  preset its card's title, `create::cards::preset_card(p, _)`'s `title`, " (taproot)" included; else
  "Create draft"); `fn create_name(entry: &str, started: &str) -> String`,
  `fn restore_name(started: &str) -> String` and `fn setup_name(set_id: &str) -> String` (SL-9's three
  forms; `started` is `YYYY-MM-DD`).
- **`saveload::model`** (all `pub`; every P1 signature is unchanged):
  - `OpenDialog::finish`: one listed item loads into Create as today; two or more give `true` with the file
    the session's, no item open, Create untouched and `session.list()` `Some` (the caller shows the list,
    not Create); none gives T14 as today.
  - `SaveSession::press_open`: no file open: as today (T8 when `create.has_input()`); a file open and an
    item open or `create.has_input()`: `None` and `open_refusal()` `Some(T8C)`; a file open and neither:
    `None`, no text, and `list()` `Some` (no password asked).
  - `enum Closing { Ended, Save(SaveJob) }`.
  - `SaveSession` gains `fn item_open(&self) -> bool`; `fn list(&self) -> Option<&[ItemRow]>` (`Some` while
    the list shows); `fn open_item(&mut self, index: usize, create: &mut CreateModel) -> bool` (`true`: row
    `index`'s draft is in Create, its item open, the list gone);
    `fn delete_question(&self, index: usize) -> Option<String>` (T22 filled with the row's name; `None` for
    a row without Delete); `fn delete_item(&mut self, index: usize) -> Option<SaveJob>` (T22's Delete;
    `None` while a save runs or for a row without Delete; the job runs `OpenFile::delete_item` and its
    result goes to `finish_save`, after which `list()` is still `Some` and lacks the row);
    `fn list_go_back(&mut self)` (the list's Go back: as `close`);
    `fn press_close(&mut self, create: &mut CreateModel) -> Closing` (nothing due: the item ends, Create is
    reset to a fresh start, `Ended`; else `Save(job)`; the caller first ends a running save, as for
    `close`); `fn finish_close(&mut self, done: SaveDone, create: &mut CreateModel) -> bool` (`true`: written,
    and the item ended as `Ended`; `false`: the save line holds the failure and Create is unchanged);
    `fn close_failed(&self) -> bool` (the save line shows a failed Close's text; any later `begin_save`,
    the item's end, `list_go_back` and a T20 clear it); `fn close_without_saving(&mut self, create: &mut
    CreateModel)` (ends the item as `Ended`, writes nothing, keeps the file and its lock).
  - With a file open and no item, `begin_save` gives a job that runs `add_item(1, ..)`; its `finish_save`
    makes the new item the open one.
  - `fn close_card_question(create: &CreateModel, session: &SaveSession) -> Option<&'static str>`:
    `Some(T28)` when Close would end Create while it shows a Minted card neither saved as a text file nor
    held in the open file's kit notes (P3, P4); the caller asks it before `press_close`, and T28's "Close"
    runs `press_close`.
- **Texts** (`saveload::texts`): `T8C`, `T22` (its `<name>` filled by `fill`) and `T28`, in the spec's
  words. "Close" and "Close without saving" are Slint button literals, as "Save" is: no texts.rs constant.
- **mr-gui**: `SaveLoadBridge` gains `in property <bool> file-open`, `in property <bool> close-failed`,
  `callback header-close()`, `callback close-without-saving()`, `in property <string> close-card-question`
  (empty: not asked), `callback close-card-close()`, `callback close-card-back()`,
  `in property <bool> list-open`, `in property <[SlItemRow]> list-rows`, `callback list-open-item(int)`,
  `callback list-delete(int)`, `callback list-go-back()`, `in property <string> delete-question` (empty: not
  asked), `callback delete-confirm()`, `callback delete-cancel()`. `save_dialog.slint` exports
  `struct SlItemRow { name: string, kind: string, step: string, last-saved: string, deletable: bool }`
  (`step` "" for none), re-exported in `ui/app.slint` beside `SaveLoadBridge`. `StartFlowHeader` gains
  `in property <bool> close-shown`, `callback close()`, `in property <bool> close-without-saving-shown` and
  `callback close-without-saving()`, which the Create route wires to `file-open`, `header-close`,
  `close-failed` and `close-without-saving`. `AppWindow` shows, after `SlOpenDialog`: `SlItemList`
  (`if list-open`; a `Modal` over the start screen, not a route), `SlDeleteQuestion`
  (`if delete-question != ""`) and `SlCloseCardQuestion` (`if close-card-question != ""`). Element ids:
  `StartFlowHeader::header-close` (right of `header-save`), `StartFlowHeader::close-without-saving` (in the
  save line's row, after its text), `SlItemList::item-open` and `SlItemList::item-delete` (one per row:
  rows press the i-th through `ElementHandle::find_by_element_id(..).nth(i)`, not `press_id`),
  `SlItemList::list-go-back`, `SlDeleteQuestion::delete-confirm`, `SlDeleteQuestion::delete-go-back`,
  `SlCloseCardQuestion::close-card-close`, `SlCloseCardQuestion::close-card-go-back`, and
  `CloseQuestion::close-now` on the window close question's "Close" (`ui/round/create.slint`), whose label
  the header Close now shares.
- **Fixture**: `sl3_t8c_with_open_item`'s "a file and no open item" case uses a file of two Create drafts.

## Rebase over S5, S6 and Preset
~~~

E2 design/PLAN_gui_save_load_v0.md (P3 section). Replace:
~~~old
RED 18 rows; GREEN: name records (0x0003), item order, the save that rewrites only the open item's
records, the list, Delete, Close (writes a due save first; on failure ends nothing and the save line gains "Close without saving"), T8c in place of T8.
~~~
~~~new
RED 17 rows; GREEN: name records (0x0003), item order, the save that rewrites only the open item's
records, the list, Delete, Close (writes a due save first; on failure ends nothing and the save line gains "Close without saving"), T8c in place of T8.
`sl3_no_delete_finished` is `sl4_no_delete_finished` in P4: no list shows a finished setup before P4 (SL-E17).
Earlier rows it changes: `sl1_open_refused_with_work` (its last two asserts read `texts::T8C`, "no T8c with
an open file"), `slp1_open_refusal_rules` (with a file open, `Some(texts::T8C)`), `sl1_close_due_save` (the
close question's Close is `press_id(&app, "CloseQuestion::close-now")`), `sl1_save_any_step` (two records:
the draft, then `Record { kind: KIND_NAME, tier: 1, data: b"Owner and heir, started 1970-01-01".to_vec() }`),
`slp1_open_first_create_item` and `slp1_open_saves_to_opened_item` (`items[1].records` is the edited draft's
record, then that same name record).
~~~

E3 design/PLAN_gui_save_load_v0.md (P4 section). Replace:
~~~old
RED 10 rows; GREEN: records 0x0004 to 0x0008
~~~
~~~new
RED 11 rows; GREEN: records 0x0004 to 0x0008
~~~

E4 design/PLAN_gui_save_load_v0.md (row index). Delete the line:
~~~old
| `sl3_no_delete_finished` | view | save_file | P3 |
~~~
and replace:
~~~old
| `sl4_finished_setup_name` | view | save_file | P4 |
~~~
~~~new
| `sl4_finished_setup_name` | view | save_file | P4 |
| `sl4_no_delete_finished` | view | save_file | P4 |
~~~

E5 design/PLAN_gui_save_load_v0.md (filters). In the `FILTER P3 view` line replace
`sl3_delete_draft sl3_no_delete_finished sl3_close_save_fails` with `sl3_delete_draft sl3_close_save_fails`.
In the `FILTER P4 view` line replace `sl4_finished_setup_name slp4_restore_kinds_tiers` with
`sl4_finished_setup_name sl4_no_delete_finished slp4_restore_kinds_tiers`.

E6 design/PLAN_gui_save_load_v0.md (rows table). Delete the line:
~~~old
| `sl3_no_delete_finished` | SL-14 row | Delete on a finished setup |
~~~
and replace:
~~~old
| `sl4_finished_setup_name` | SL-14 row | a name from the draft's start date |
~~~
~~~new
| `sl4_finished_setup_name` | SL-14 row | a name from the draft's start date |
| `sl4_no_delete_finished` | SL-14 row | Delete on a finished setup |
~~~

E7 design/PLAN_gui_save_load_v0.md (row texts). Replace:
~~~old
after choose_preset(P) and a save it reads "<P>, started 2026-11-07"
~~~
~~~new
after choose_preset("owner-heir") and a save it reads "Owner and heir, started 2026-11-07" (the card's title)
~~~
Replace:
~~~old
| `slp3_name_made_at_list` | An item with no name record gets one made when the list is shown and written at its next save
~~~
~~~new
| `slp3_name_made_at_list` | An item with no name record gets one made when the list is shown and written at its next save, its date the local date of the item's saved-at before that save
~~~

E8 design/SPEC_gui_save_load_v0.md (TRACE). Delete the line:
~~~old
| sl3_no_delete_finished | Finished setups have no Delete (they record cards and plates that exist). | A finished setup row has Open only | 3 |
~~~
and insert after the line starting `| sl4_finished_setup_name |`:
~~~new
| sl4_no_delete_finished | Finished setups have no Delete (they record cards and plates that exist). | A finished setup row has Open only | 4 |
~~~

E9 design/SPEC_gui_save_load_v0.md (SL-E17, end of its bullet). Replace:
~~~old
a row the holder cannot act on adds text and no step.
~~~
~~~new
a row the holder cannot act on adds text and no step. So no list shows a finished setup before phase 4, and its TRACE row is sl4_no_delete_finished (architect saveload-p3-names).
~~~

E10 design/PLAN_gui_save_load_v0-coverage.tsv (SL-9 Delete line). Replace `sl3_delete_draft,sl3_no_delete_finished`
with `sl3_delete_draft,sl4_no_delete_finished`.

## Essential files
- design/PLAN_gui_save_load_v0.md:67-152 (P1 Names), 178-186 (STOP rules), 356-375 (P2-P4 sections), 489-513
  (index), 543-546 (filters), 672-706 (rows)
- design/SPEC_gui_save_load_v0.md:336-383 (SL-9), 504-518 (TRACE), 549 (SL-E17)
- design/PLAN_gui_save_load_v0-coverage.tsv:70
- crates/refugium-view/src/saveload/file.rs:18-30, 148-170, 558-634
- crates/refugium-view/src/saveload/model.rs:460-525, 526-680, 681-730
- crates/refugium-view/src/create/cards.rs:46-57; crates/refugium-view/src/create/draft.rs:270-345
- crates/refugium-view/tests/save_file.rs:1630-1650, 2402-2530, 2762-2787
- crates/mr-gui/tests/save_load_behaviour.rs:351-388, 430-473
- crates/mr-gui/ui/shell.slint:257-305, 366-372, 486-492; crates/mr-gui/ui/round/save_dialog.slint:10-50;
  crates/mr-gui/ui/round/create.slint:2544-2558; crates/mr-gui/tests/common/mod.rs:453-466

Counts: Critical 0, Important 2 (F1, F2; both ruled), Minor 0, Nit 0; answered 10; prior rulings changed 1; product questions 2.
