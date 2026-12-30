# PLAN: GUI save/load v0 (slim)

**What this is.** The build plan for `design/SPEC_gui_save_load_v0.md` (closed at r3 FINAL, landed rw#80).
It is a **slim plan**: the spec holds every decision, text, refusal and case; this plan holds order,
rows, gates, commit shapes and the names the implementer would otherwise choose. Where plan and spec
disagree the spec wins and the plan is the defect. Any point neither decides is a STOP (lists below).

**Base assumption.** S5 (rw#83), S6 (plan landed, build next) and Preset (plan rw#82) build before or
alongside; see "Rebase over S5, S6 and Preset". Slint 1.18.1, Rust 1.92.0 (`File::try_lock` is in std
since 1.89). Machine-checked at plan time: `scripts/spec-saveload-gate.sh` and its `--self-test` pass,
read at the base revision (the plan gate's static mode runs both).

**Who builds it.** One implementer per phase group, in one git worktree under /scratch/cache (never /tmp),
test first: each group's RED commit (tests seen to fail), then its GREEN commit. Follow
`coordinator/RULES.md` and "Implementer protocol". Each phase is built, gated, reviewed and landed before
the next starts; phase 1 reaches Brian as testable mr-gui first and is complete on its own.

**The phase groups** (SL-1's order; phase 1 is four steps, so it can be reviewed in parts but lands whole):

GROUPS P1a P1b P1c P1d P2 P3 P4 P5 P6 P7

| Group | Phase | Content |
|---|---|---|
| P1a | 1 Core | the format, crypto, lock and atomic write in `refugium-view` (no screen) |
| P1b | 1 Core | the Create draft, the Save and Open dialog models, the save line, autosave rules, the close question (`refugium-view`) |
| P1c | 1 Core | mr-gui: start button, header Save, dialogs, timers, the existing tests and goldens that change |
| P1d | 1 Core | the SPEC_ui and plan edits SL-18 owes, the fuzz target, the KDF benchmark and freeze, the crates' deny check |
| P2 | 2 Last file | `last-save-path` |
| P3 | 3 Item list | several items, the list, Close, Delete |
| P4 | 4 Restore draft | Save on Restore, the Restore draft, finished Restore |
| P5 | 5 Mint replaces draft | the Mint warning and question, draft to finished setup |
| P6 | 6 Synced folder | the synced-folder warning |
| P7 | 7 Weak password | the weak-password warning (adds `zxcvbn`) |

**What the build changes** (and nothing else): `crates/refugium-view` (new `src/saveload/` module; new
`src/create/draft.rs`, a submodule of `create`, so it reads the model's private fields and `create/mod.rs`
gains one `mod draft;` line; P1b widens the fields of four create files to `pub(in crate::create)` (D-5); `src/restore/` from P4), `crates/mr-gui` (new `src/save_load.rs` bridge;
new `ui/round/save_dialog.slint`; small hooks in `src/create_round.rs`, `ui/round/create.slint`,
`ui/start.slint`, `ui/shell.slint`; tests), the root `Cargo.toml`, `Cargo.lock`, `deny.toml` if cargo deny
asks, a new `fuzz/` crate outside the workspace (P1d), this repo's `design/` (SPEC_ui, the mr-gui
implementation plan, FOLLOWUPS; and the cite lines only of `design/SPEC_w14s2_s4_create.md`, `design/SPEC_w14s2_s5_seeds.md`, `design/SPEC_w14s2_s6_kits.md` and `design/SPEC_preset_multi_role.md`) and `scripts/` (the gate). **Not touched:** mnemonic-refugium (mr, mr-codec),
the toolkit manual (no `mr` or `md-cli` flag or printed text changes), `.github/` (this plan's own PR lists
the plan files in the CI path filters; the builds' PRs edit no `ci/` or `.github/`).

## Names (D-2: the plan names; the implementer uses these and chooses no others)

- Module `refugium_view::saveload` with submodules `format` (layout, `KdfParams`, seals, body and records),
  `file` (create, open, save, lock, atomic write), `model` (Save and Open dialog models, save line, autosave
  state, close question), `texts` (T1..T28 as constants named `T1`..`T28`, in the spec's words, and the
  wording-review list), and in P2 `last`, in P3 `items`. `refugium_view::create::draft` holds
  `CreateModel::to_draft`, `CreateModel::from_draft` and `CreateModel::has_input`.
- `KdfParams` has two constants: `V0` (the production values) and `TEST` (cheap, test builds only, behind
  `cfg(any(test, feature = "test-kdf"))`; the mr-gui tests enable the feature). refugium-view enables it for its own tests with `[dev-dependencies] refugium-view = { path = ".", features = ["test-kdf"] }`, and mr-gui with `refugium-view = { workspace = true, features = ["test-kdf"] }` under `[dev-dependencies]`; never `required-features` on `save_file` (it makes `--test save_file` refuse and a workspace run skip it). A test seam counts KDF calls
  and wrap trials.
- `FileOps`: the trait through which `file` reads, writes, renames, flushes and locks, so a test injects a
  failure at create, write, flush, rename or lock, a slow write, and the clock (saved-at, local time zone).
- `SaveServices`: one handle (clock, `FileOps`, `KdfParams`, random source, and the folder environment `restore::scan_record::ConfigEnv` from which SL-3's app-data folder and home directory come; production: `ConfigEnv::from_process()`) that `mr-gui` receives through a
  setter on the bridge (`CreateHandle::set_services`); `create_round::install` starts with the production one (`SaveServices::production()`), as it starts with `RealApi`.
- mr-gui bridge `save_load.rs`; test file names: refugium-view `tests/save_file.rs` (all `view` rows; the `BENCH` test alone is in `tests/kdf_benchmark.rs`),
  mr-gui `tests/save_load_behaviour.rs` (all `gui` rows; every gui row that builds `SaveServices` builds them with a test ConfigEnv under CARGO_TARGET_TMPDIR). Existing helpers are reused (`app_with`, `settle`,
  `open_create`, `press`, `request_close`, `ScriptedCore`).
- The autosave timer is `round_timers::AutosaveDelay`, a one-shot of 1 s (half of the 2 s
  bound) started by the first due change, a `slint::Timer` single-shot like
  `round_timers::ClipboardClear`, driven in tests by the testing backend's `mock_elapsed_time`
  (`MonotonicClock` only reads time and fires nothing).

### Names for P1b, P1c and P1d (architect-saveload-names)

Scope: every item a row, a RED stub or a later group calls. Private items and `pub(crate)` wiring that no row
calls are the implementer's (memory `slim-plans-default`); a row that needs an item this list lacks is a STOP.
Compile-checked: these signatures built as stubs with `cargo check -p refugium-view --tests` at b6db42f, and
`CreateJob`, `OpenJob`, `SaveJob` and `SaveDone` are `Send` with the fields named below.

- **The draft** (`create/draft.rs`, an `impl CreateModel` block; D-5, D-6):
  `pub fn to_draft(&self) -> Vec<u8>` (the D-6 `serde_json::Value`, as `value.to_string().into_bytes()`);
  `#[must_use] pub fn from_draft(&mut self, draft: &[u8]) -> bool` (`false`: not UTF-8, not JSON, or any D-6
  T14 outcome; the model is unchanged); `pub fn has_input(&self) -> bool` (SL-0: Build my own, or a preset
  chosen). `slp1_draft_fields_accounted` asserts, through `to_draft`'s JSON, that the top-level and nested
  key sets are exactly D-5's saved rows (plus `schema`, `network`, `step`); the destructuring in
  `draft.rs` is the compile guard.
- **Texts** (`saveload/texts.rs`, the spec's words): P1b adds `T1` to `T10`, `T12`, `T14`, `T15`, `T16` and
  `T6B` (T6b; T8b and T8c become `T8B` and `T8C` in P3 and P4); today's card text stays
  `create::CLOSE_QUESTION`, used by name.
- **`saveload::model`** (all `pub`):
  - `enum SaveLine { Nothing, NotSaved, On(String), Failed(String), Changed(String) }` (`#[derive(Clone,
    Debug, PartialEq, Eq)]`): SL-4's five bullets in order; `On` holds T2 filled, `Failed` the filled
    T17, T18 or T21 of the last save, `Changed` T20 filled. `fn text(&self) -> Option<&str>` (`NotSaved`
    gives `T1`, `Nothing` gives `None`).
  - `struct SaveDialog`: `fn new(svc: &SaveServices) -> SaveDialog` ("Save to" at SL-3's start, both
    passwords empty); `fn path(&self) -> &str`, `fn set_path(&mut self, text: &str)`,
    `fn password(&self) -> &str`, `fn set_password(&mut self, text: &str)`, `fn again(&self) -> &str`,
    `fn set_again(&mut self, text: &str)`; `fn save_enabled(&self) -> bool`;
    `fn save_reason(&self) -> Option<&'static str>` (T4); `fn message(&self) -> Option<&str>`;
    `fn busy(&self) -> bool` (T7 shown, both buttons disabled);
    `fn press_save(&mut self, svc: &SaveServices, draft: Vec<u8>) -> Option<CreateJob>` (runs SL-4's checks
    1 to 3 at once: `None` with T5, T6b or T6 in `message`; else T7, `busy`, and the job);
    `fn finish(&mut self, done: Result<OpenFile, CreateError>, session: &mut SaveSession) -> bool` (`true`:
    the file is the session's open file and the dialog closes; `false`: the SL-4/SL-7 text in `message`).
    Go back is dropping the dialog (it writes nothing).
  - `struct CreateJob` (`Send`): `fn run(self) -> Result<OpenFile, CreateError>`: on the worker thread,
    creates the app-data folder when the path's folder is it (SL-3), then `OpenFile::create` (lock, key
    derivation, the last existence check, write).
  - `struct OpenDialog`: `fn new(svc: &SaveServices) -> OpenDialog`; `fn path`, `fn set_path`,
    `fn password`, `fn set_password` as in `SaveDialog`; `fn open_enabled(&self) -> bool`;
    `fn open_reason(&self) -> Option<&'static str>` (T9); `fn message(&self) -> Option<&str>`;
    `fn busy(&self) -> bool` (T12); `fn press_open(&mut self, svc: &SaveServices) -> Option<OpenJob>` (SL-5's
    checks 1 and 2 at once, through `svc.ops`: `len`, then a probe of the lock it drops: `None` with T10,
    T11 or T19; else T12, `busy`, and the job);
    `fn finish(&mut self, done: Result<OpenFile, OpenError>, create: &mut CreateModel, session: &mut SaveSession) -> bool`
    (`true`: the first Create draft item loaded by `from_draft` and the file is the session's open file;
    `false`: T13 with the password cleared, T10, T11, T18, T19, or T14 with the file dropped (D-8)).
  - `struct OpenJob` (`Send`): `fn run(self) -> Result<OpenFile, OpenError>` (`OpenFile::open`).
  - `struct SaveSession` (the open file, its item, the autosave state, the T20 latch, T8):
    `fn new() -> SaveSession` (and `Default`); `fn is_open(&self) -> bool` (true while a `SaveJob` runs);
    `fn save_line(&mut self, has_input: bool) -> SaveLine` (`has_input` false ends the T20 latch);
    `fn is_due(&self, draft: &[u8]) -> bool` (a file is open and `draft` differs from the last draft a
    save wrote); `fn begin_save(&mut self, draft: Vec<u8>) -> Option<SaveJob>` (`None` with no open file
    or while a save runs: one save at a time); `fn finish_save(&mut self, done: SaveDone)` (written: the
    draft is the last written; T17, T18, T21: it stays due; T20: the file is dropped, lock released, K1
    zeroized, the latch set); `fn close(&mut self)` (releases the lock and zeroizes K1, which a row sees
    through `format::seam::zeroized_drops()`; the caller first ends a running save); `fn press_open(&mut self, svc: &SaveServices, create: &CreateModel) -> Option<OpenDialog>`
    (`None`: T8, with a file open or `create.has_input()`); `fn open_refusal(&self) -> Option<&'static str>`;
    `fn leave_start(&mut self)` (clears T8).
  - `struct SaveJob` (`Send`, holds the `OpenFile` while it runs): `fn run(self) -> SaveDone`. The
    `refugium-view` rows call each job's `run` on the test thread (the counting seam is thread-local).
    `struct SaveDone` (`Send`, opaque).
  - `fn close_question(create: &CreateModel, session: &SaveSession) -> Option<&'static str>`: `None`,
    `Some(create::CLOSE_QUESTION)`, `Some(T15)` or `Some(T16)` by SL-6's cases (D-9); the caller first
    writes any due save.
  - `<path>` in T10, T17, T18 and T19 is the resolved path's `display()`; `<file name>` in T2 and T20 is
    its `file_name()`, lossy.
- **`SaveServices`** is P1a's struct (`saveload::file`, `pub` fields `clock`, `ops`, `kdf`, `random`, `env`,
  and `SaveServices::production()`); the models take `&SaveServices` and the jobs hold a clone.
- **mr-gui (P1c)**: `create_round::CreateHandle::set_services(&self, services: SaveServices)`, beside
  `set_api` and `set_clock`; `create_round::install` starts with `SaveServices::production()` and the
  model's `SaveSession` lives with Create's model. `src/save_load.rs` holds the dialogs, the jobs and the
  autosave timer behind `pub(crate)` items. Slint: `ui/round/save_dialog.slint` exports global
  `SaveLoadBridge` (re-exported in `ui/app.slint`, so `mr_gui::ui::SaveLoadBridge`) with
  `in property <bool> running` (a create, open or later save job runs), which the rows' `settle` waits on;
  its components `SlSaveDialog` and `SlOpenDialog` are not exported. Element ids: `header-save` on the header Save, declared in `ui/shell.slint`'s `StartFlowHeader` (so
  `StartFlowHeader::header-save`) inside an `if` that only the Create route turns on (and P4 turns on for
  Restore). It sits left of "Back to start" and calls a header callback that the route wires to the save bridge.
  `kit-notes-save` on the kit-notes Save of `CreateScreen`, `save-button` in `SlSaveDialog`, `open-button` in
  `SlOpenDialog`; `tests/common/mod.rs` gains `pub fn press_id(root: &impl ElementRoot, id: &str)`
  (the default action of the one element of that qualified id, e.g. `CreateScreen::kit-notes-save`),
  which `create_print_button` and the P1c rows use for every Save.
- **P1d**: no new item. `slp1_kdf_frozen_values` reads the one `KDF_FROZEN ` line of this plan at
  `concat!(env!("CARGO_MANIFEST_DIR"), "/../../design/PLAN_gui_save_load_v0.md")`, fails naming it while it is
  `KDF_FROZEN pending`, and else compares its `m_kib`, `passes` and `lanes` with `KdfParams::V0`.
  `slp1_kdf_benchmark` is `#[test] #[ignore] #[cfg(target_os = "linux")]` in `tests/kdf_benchmark.rs`; its unlock is
  `OpenFile::open` of a file `OpenFile::create` made, both with `SaveServices::production()` whose `kdf` is set to the passes under test.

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
    not Create); none gives T14 as today. An item that has no row is one this version cannot read:
    a file that holds one beside one or more rows gives the list in the same way, so one listed item loads
    into Create only when it is the file's only item; the file is read only as long as it is open (FIX D8),
    T41H stands above the list in place of T41, and a Delete never removes such an item (after the last
    row's Delete the list is empty and T41H still shows).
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
  words. SL-E28 appends `T17C` and `T20B` after `T28`: `finish_save` of a Delete shows `T17C` (its `<path>`
  the `.tmp`, as `T17B`'s) in place of `T17B` and `T20B` (its `<file name>` as `T20`'s) in place of `T20`;
  `slp1_texts_match_spec`'s list gains `("T17c", T17C)` and `("T20b", T20B)` after `("T28", T28)`. "Close" and "Close without saving" are Slint button literals, as "Save" is: no texts.rs constant.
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

### Names for P6 and P7 (architect-saveload-p6p7-names)

Scope as the P1b block's. Compile-checked: these items built and ran as stubs, with `zxcvbn` 3.1.1, at
9b56651 (`cargo nextest run -p refugium-view --test save_file`, `cargo check -p mr-gui --tests`).

- **Texts** (`saveload/texts.rs`, the spec's words): `T25`, `T26`, `T27`, appended after `T29` (P3 and P5
  add their own; nothing is renumbered); `slp1_texts_match_spec`'s list gains `("T25", T25)`,
  `("T26", T26)` and `("T27", T27)` after `("T29", T29)`. T25 is filled by `fill(T25, &[("component", c)])`.
- **`saveload::model`** (all `pub`):
  - `fn synced_component(path: &str) -> Option<&str>` (SL-12, SL-E25, SL-E27; reads the text only): `path` split
    at every `/` and `\`, the last piece (the file name) dropped, and the first remaining piece from the
    left that equals a listed name or begins `OneDrive - ` or `OneDrive-` (SL-E29), ASCII case ignored, returned as a sub-slice of
    `path` (the path's own spelling). `None` for an empty path.
  - `fn weak_password(password: &str) -> bool` (SL-13, SL-E26): `password.chars().count() < 12 ||
    u8::from(zxcvbn::zxcvbn(password, &[]).score()) < 3`, on the text as typed, no user inputs.
  - `SaveDialog::synced_warning(&self) -> Option<String>`: `synced_component(self.path())` filled into T25.
  - `SaveDialog::weak_warning(&self, network: mr_codec::api::Network) -> Option<&'static str>`: `None`
    unless `weak_password(self.password())`; then `T26` for `Network::Signet`, else `T27`.
  Neither depends on `busy` or `message`, and neither changes `save_enabled`, `save_reason` or `press_save`.
- **The network** is an argument, never dialog or `SaveServices` state: mr-gui passes
  `refugium_view::create::run::NETWORK` (`create/run.rs`, the network Create's own calls use); P4's
  Restore passes `refugium_view::restore::check::NETWORK`. Rows pass `Network::Main` and the rest directly.
- **The crate**: `zxcvbn = { version = "3.1.1", default-features = false }` in `crates/refugium-view/Cargo.toml`
  beside P1a's crates, after `bash scripts/deny.sh` passes; `Cargo.lock` gains `zxcvbn`, `fancy-regex`,
  `bit-set`, `bit-vec`, `itertools`, `time`, `time-core`, `deranged`, `num-conv` and `powerfmt`.
- **mr-gui** (P6 adds the first of each pair, P7 the second): `SaveLoadBridge` gains
  `pure callback save-to-warning(string) -> string;` and `pure callback password-warning(string) -> string;`
  (the text, `""` for none), set in `save_load::wire` beside `names-a-file`, each through a probe
  `SaveDialog` as `names-a-file` does. `SlSaveDialog` gains, right under the "Save to" `GuardedField`,
  `if SaveLoadBridge.save-to-warning(SaveLoadBridge.save-to) != "": synced-line := Text { .. }` and, right
  under the "Password again" `SecretField` (above T3's line), `if SaveLoadBridge.password-warning(SaveLoadBridge.save-password) != "": weak-line := Text { .. }`,
  each `color: Theme.amber; font-size: Theme.body-min; wrap: word-wrap;`. The gui rows find the line in
  `common::text_items` by its text and compare its `color` with `Theme`'s `get_amber()`.

## Rebase over S5, S6 and Preset

Files those builds change and the phase-1 steps that touch them (diff stats: S5
`git diff --stat origin/main...HEAD` in `/scratch/cache/build-w14s2-s5`; the S6 and Preset plans' file lists):

| File | S5 | S6 | Preset | This plan | How a phase rebases |
|---|---|---|---|---|---|
| `refugium-view/src/create/mod.rs` | yes | yes | yes (rows, gate, notices) | P1b: one line `mod draft;`, nothing else | the one line merges cleanly; if the model's fields changed, see `create/draft.rs` |
| `refugium-view/src/create/draft.rs` (new) | | | | P1b | after any merge, the compile of its exhaustive destructuring names every new or removed model field; add it to the draft or to the not-saved list (D-5), then run `slp1_draft_fields_accounted`; an additive field keeps schema 1 (a missing key takes the default); a changed meaning bumps the schema (D-6) |
| `refugium-view/src/create/{keys.rs,menu/people.rs,menu/plane.rs,menu/seeds.rs}` | seeds.rs | people.rs | | P1b: field visibility only (D-5) | a conflict is a visibility word: keep the other side's fields and widen each |
| `refugium-view/src/create/texts.rs` | | yes (`KIT_TITLE_WITH_ROLE`) | yes | none in P1; the new texts live in `saveload/texts.rs`; `close_question` returns `create::CLOSE_QUESTION` by name (D-9); T15 and T16 are their own texts | no conflict |
| `mr-gui/src/create_round.rs` | yes | yes | yes (`rows()`, `install`) | P1c: the close-request hook (`on_close_requested`) and `set_close_question`, and the header callbacks | keep each hook a call into `save_load.rs`; re-find the two anchors by name, not by line |
| `mr-gui/ui/round/create.slint` | yes | yes | yes (`CrRow`) | P1c: the close-question text property | the header Save (and P3's Close) live in `shell.slint`'s `StartFlowHeader`, not here; do not touch `CrRow` |
| `mr-gui/ui/start.slint`, `ui/shell.slint` | | | | P1c: start.slint one button, one callback; shell.slint the header Save in `StartFlowHeader` (an `if` on a new property, a new callback) and the save line under it (a second property, the Create route binds it to `SaveLoadBridge.save-line`), set on the Create route; P3 adds Close beside it | no other build touches them |
| `mr-gui/tests/create_round_behaviour.rs` | | yes | yes | P1c: three tests change | rebuild the three over whatever the fixtures become; the fixture's Minted state must still give T16 |
| `design/SPEC_ui_refugium_wallet.md` | yes (2 lines) | | yes (additive block, 8.3) | P1d: the errata edits and the 10.3 pointer | lines move: P1d re-points the cites of the S4, S5, S6 and Preset spec gates and re-runs all four (their gates are in "GREEN P1d") |
| `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` | | | | P1d: SL-E1..E4 | none |
| `design/FOLLOWUPS.md` | yes | | yes | closing lines | append-only; keep both sides |

Rule for every phase: `git merge origin/main` (a clean base merge keeps the review) and re-run the
group's `green-group` before the PR leaves draft. A phase that finds S5, S6 or Preset not yet on main
builds on main as it is; the table's last column says what changes when they land later. The
saveload spec's own cites into the repository are read at the revision `SL_BASE_REV` pins (the
gate's default is the sha this plan was written at), so later edits to cited files do not turn the spec gate red.

## STOP and report (do not choose)

Implementer protocol: STOP and report when:

- A test other than the group's rows, its CHANGE lines and the earlier rows its section lists under "Earlier rows it changes" fails at a GREEN.
- A spoken text, a refusal, an exit code or an order the spec lacks is needed (the spec's T1..T28 and
  SL-19's wording list are final; no new text is invented).
- A stub cannot be written because an item's module, type or test name is not in "Names" (Names fixes the module, type and test names; function signatures are the implementer's).
- `cargo deny` refuses a crate that SL-18 item 3 names.
- A DISP line `park architect: spec fold before <G>` remains when G is due (STOP before RED).
- A STOP of the plan author is open when its group is due (STOP-1, STOP-2 and STOP-3 are ruled: design/agent-reports/architect-saveload-plan-stops.md).

**Open STOPs the plan author raises** (an architect rules; the plan assumes the recommendation where the
phase needs one and marks it; each group below says which STOP blocks it):

- **STOP-1 ruled** (design/agent-reports/architect-saveload-plan-stops.md Q1): the reference machine and the release profile (SL-E16, P1d step 4).
- **STOP-2 and STOP-3 ruled** (same report): SL-E17, D-15 to D-18.

**Decisions the plan makes** (not STOPs; the controller may overrule, only the named group changes). Items
the spec delegates to the plan are marked (spec).

- **D-1 Phase 1 lands whole.** P1a to P1d are one PR train: each has a RED and a GREEN commit and is gated
  alone, but phase 1 reaches Brian only when P1d has landed (its SPEC_ui pointer and benchmark close
  SL-18). The coordinator may land P1a to P1c first as one PR (STOP-1 is ruled: design/agent-reports/architect-saveload-plan-stops.md).
- **D-2 Names** as above.
- **D-3 Row placement.** A TRACE row lives in `refugium-view` when its expected behaviour is a state of
  the models or the bytes of a file; in `mr-gui` when it needs the running window (a control on a screen,
  the event loop, a timer, the window's close request). The spec's SL-17 sentence ("rows that test the
  format ... screen rows") is read this way.
- **D-4 Test KDF.** Every test uses `KdfParams::TEST` except `slp1_argon2id_rfc9106_vector` (the RFC's own
  small parameters, 32 KiB, 3 passes, 4 lanes, through the same call) and `slp1_kdf_frozen_values`, which
  compares constants; `sl1_kdf_params` asserts through the counting seam that production calls carry `V0`'s
  values without running them. Only the ignored `slp1_kdf_benchmark` runs `V0` (256 MiB or the frozen values).
- **D-5 Draft fields (spec: the plan fixes the schema).** Every field of `CreateModel` and of each nested input struct is saved (a draft key named by its Rust field name), derived on load, or not saved, as this table says; `draft.rs` destructures each without `..`, so a field added by a merge breaks the build, and the implementer classes it by the not-saved classes below (a field that fits none: STOP). Not-saved classes: Minted state; consent ticks; mr call results and refusals (rebuilt by running the calls again); notices a change raised; open editors and pickers; Show details; the clock and call-staleness counters.
  | Field | Draft |
  |---|---|
  | CreateModel: `entry`, `level`, `preset` (the preset's name; a name `preset_entry` does not know is T14), `slot`, `rows`, `next_id`, `seats`, `sibling`, `first_words`, `people`, `plane`, `letters`, `keys`, `key_ids` | saved |
  | CreateModel: `current` | saved as the top-level `step`; on load the step is set, then `fall_back` (mod.rs:732) opens the highest step below it the loaded inputs allow |
  | CreateModel: `minted`, `mint_cleared` | not saved (Minted state) |
  | CreateModel: `consents` | not saved (consent ticks) |
  | CreateModel: `path`, `shown`, `refused`, `job_text`, `refusal_tip`, `named`, `latest_names_consent` | not saved (mr call results and refusals) |
  | CreateModel: `plane_notices`, `cleared` | not saved (notices a change raised) |
  | CreateModel: `picker`, `editor` | not saved (open editors and pickers) |
  | CreateModel: `open_details` | not saved (Show details) |
  | CreateModel: `now`, `mints_minted`, `cards_minted` (SL-E31) | not saved; kept from the model loaded into |
  | CreateModel: `generation`, `path_generation` | not saved; each moves by one on load |
  | `Row` (mod.rs): `id`, `ticks`, `numbers`, `name`, `sets`, `heir_card` | saved |
  | `People`: `rows`, `next_id`; `Person`: `id`, `name`, `ticks`, `numbers`, `heir_card` | saved |
  | `Plane`: `refuges`, `next_id`, `next_path`; `Refuge`: `id`, `band`, `name`, `paths`, `classic`; `Path`: every field | saved |
  | `Letters`: `held` | saved |
  | `KeyField`: `text` | saved (the `keys` array holds each seat's text, in seat order) |
  | `KeyField`: `refusal`, `record` | derived: load calls `KeyField::edit(seat, text)` (keys.rs:55) for each seat |
  | `KeyField`: `cleared` | not saved (notices a change raised) |
  Ids and counters: every id is saved as it is, and each `next_*` counter is saved; on load each counter becomes the larger of its saved value and one more than the highest loaded id of its kind (`CreateModel.next_id`: row ids; `People.next_id`: person ids; `Plane.next_id`: refuge ids; `Plane.next_path`: path ids of every refuge). Loading: `from_draft` loads into the existing model (`&mut self`), never a new one: it parses the whole draft first and, on any T14 outcome (D-6), leaves the model unchanged; otherwise it sets every saved field, sets each not-saved field to `CreateModel::new()`'s value except the four the table keeps or moves, and calls no change path (`changed`, `sync_menu_seats`), so no loaded key field is cleared. P1b widens to `pub(in crate::create)` the fields of `People` and `Person` (create/menu/people.rs), `Plane` (create/menu/plane.rs), `Letters` (create/menu/seeds.rs) and `KeyField` (create/keys.rs), and changes nothing else in those files. `slp1_draft_fields_accounted` asserts this table.
- **D-6 Draft JSON (spec: the plan fixes the schema).** Built by hand as `serde_json::Value` (no serde
  derive, no new crate). Top level: `schema` (number, 5), `network` (`"signet"`), `step` (the number
  `current_step()` gives), and one key per input group by field name. Enums are the variant's name in
  lower snake case; options are `null` or the value; a struct is a JSON object of its fields by name (`SeedId` and `Row` included, as they are at P1b's base); `HeirCard::Executor` is `{"executor": <row id or null>}`; a letter is a one-character string; an id (RowId, PathId, RefugeId) is its number; a set is an array in ascending order; an Option<char> is a one-character string or null; a tuple is an object of its parts (`Letters.held` and `key_ids`: `{"seed": <SeedId>, "letter": ...}`); `ticks` and `numbers` (of `Person` and of `Row`) are arrays of four in `Role::ALL` order; a `Row`'s `sets` is an array of three sets, in the order Creator, Co-signer, Heir, and each of a row's six keys is required. S5 and Preset's G3 (which changed `Row`) reached main before P1b and no build that wrote a draft had shipped, so schema 1 is the `SeedId` and `Row` of P1b's merged base, with no reader of any earlier shape (architect saveload-merge-row Q1). Text is a JSON string (key text as typed).
  Loading: a `schema` other than 5, a `network` other than `signet`, a `step` outside 1 to 6, a wrong-typed value, an unknown enum
  word or a key that this release does not know, at any depth, gives T14 (it holds nothing this version can open); a missing key
  takes the field's default. A reader refuses whole a form with a key that it does not know and never drops one in silence
  (SL-2; until 2026-12-29 an extra key was ignored). The keys are `MEMBERS` in `create/draft.rs`: a new key goes in there with its
  writer. A known key in a new place is not seen. A changed meaning of a field bumps `schema`; a build reads every schema it ever
  wrote. r1-m7 is closed this way.
- **D-7 Slot arithmetic rows.** The gate recomputes the six `SLOTS` pairs below in python; the test uses
  the same six inputs (the little-endian u64 read from 8 bytes).
- **D-8 Failed parse and T14 (spec: SL-2 "Opening").** An authenticated body that does not parse is "a
  damaged file", so it is T13 and the lock is released (r1-m6). T14 is shown in the Open dialog's message
  line (SL-7's rule), the dialog stays open, the lock is released, no file is open and the save line says
  nothing; SL-5's "save line reads T2" applies to success only (r1-m4).
- **D-9 Close question order.** T16 when both apply; the unsaved-work clause is Create's in phase 1.
  `CreateModel` keeps `needs_close_question` unchanged; a new `saveload::model::close_question` composes it
  with the file state and returns none, `create::CLOSE_QUESTION`, T15 or T16.
- **D-10 Restore draft payloads (spec: the plan fixes the Restore draft's schema).** Each record 0x0004 to
  0x0007 holds the UTF-8 of one entry's typed text, in order; 0x0008 holds the step as one byte. The records
  carry the tiers of SL-10. Public data only. If the Restore model's entries hold more than their text,
  STOP. The wallet state (0x0012) of a Restore draft or a finished setup is refused whole when it holds a
  member that this release does not know, in a seat entry too (`SEAT_MEMBERS` in `restore/state.rs`:
  a new member goes in there with its writer).
- **D-11 zxcvbn pair.** P7 picks a password pair that straddles score 3 at build time (twelve or more
  characters, one scoring 2, one scoring 3) and writes both scores in the test; if no pair exists in the
  crate's version, STOP. (A pair exists in 3.1.1: `correcthorse` scores 2 and `horsestaple9` 3, both 12
  scalars, measured by architect-saveload-p6p7-names.)
- **D-12 Errata by clause (r1-m12).** SL-E9's last-save-path clause is folded with P2, SL-E11's
  card-held-in-file clause with P5, SL-E14 with P4, the rest with P1d.
- **D-13 Crates.** `argon2`, `chacha20poly1305`, `getrandom` (the OS CSPRNG; Cargo.lock already carries
  two versions, take the one the root manifest's other dependencies use), `unicode-normalization` and
  `zeroize` (both already in the lock) become direct dependencies of `refugium-view`; versions are
  chosen at the P1a build after `bash scripts/deny.sh` passes with them, and the build records them in its
  report. No `argon2` or `chacha20poly1305` is in Cargo.lock today (checked).
- **D-14 Residual writes (SL-18 item 7).** The SPEC_ui 10.3 "Residual writes" bullet gets a sentence
  that save files, `<name>.lock`, `<name>.tmp` (until renamed) and `last-save-path` are writes the holder's
  save names; the G-4 no-write test (launcher.rs) is unchanged because the launcher never saves, and
  `slp1_residual_writes_named` proves the set of files a save and an open leave.
- **D-15 Empty list (STOP-2, r1-m4).** When Delete removes the last listed item the list stays, with no rows and its Go back (SL-9 "the list stays"); no text is added. Opened again, such a file gives T14 (D-8, SL-E17).
- **D-16 Names follow the entry (STOP-2, r1-n2).** Each save of a Create draft item rewrites its name record from the entry then chosen ("Build my own", the preset's name, or "Create draft" while the entry is Preset with none chosen), followed by the ", started <YYYY-MM-DD>" its record already ends with: the local date of the item's first save, never changed. A name record that does not end ", started " and a date is left as it is.
- **D-17 Mint while Restore's item is open (STOP-3, r3-m3).** With a file open and Restore's item open (a Restore draft or an opened finished setup), Check and mint shows no T23 and a Mint asks no T24; Create's save line reads T8b and the close question asks T16 (SL-10). When Close ends the Restore item, Create's work becomes a new item of the open file at once (SL-10); if Create shows a Minted card, that item is written as the finished setup of SL-11 "After a Mint, an open Create draft" (0x0004, 0x0005, 0x0009 and its name record, no 0x0002), becomes the open item, and from then Create behaves as that paragraph says.
- **D-18 Header Save after Not now (STOP-3, r3-m4).** While Create shows a Minted card and no file is open, the header Save is T24's Save: the first-save flow (SL-4) whose new file's one item is the finished setup of SL-11 (no 0x0002 record); on success the save line reads T2 and the card counts as saved (SL-11 "The card's close question").

## Implementer protocol (every group)

1. Worktree under `/scratch/cache`, branch from main with the previous phase landed. `git merge origin/main`
   if main moved. mr-gui tests run inside `nix develop .# -c ...` **without** `$HOME/.cargo/bin` first (the
   gate does this); all other cargo calls use rustup's cargo first. nextest `-j 8`; mutation runs of mr-gui
   use `MUTATION_GATE_JOBS=2`. Never `--release`, except P1d step 4's KDF benchmark (SL-E16); never build under /tmp.
2. **RED commit**, titled `RED <G>: <title>`: the group's tests (every row of the group, by its row name as
   the test function name) plus the minimum of stubs (`unimplemented!()` bodies from "Names") so they
   compile. `FOLLOWUPS=... scripts/plan-saveload-gate.sh red <G>` must print `<n> rows run, all fail` for
   each FILTER line of the group. A row that passes at RED is a wrong row: STOP. A row added
   after its group's GREEN to pin a kept behaviour shows RED by a named plant (uncommitted); the RED
   commit message carries its failing output.
3. **GREEN commit(s)**, titled `GREEN <G>: <title>`: implementation until
   `scripts/plan-saveload-gate.sh green-group <G>` passes (the group's rows, the CHANGE tests of groups up
   to it, the post-edit checks of groups up to it).
4. Re-blessing a golden is its own commit, `golden: <name>`, with `REFUGIUM_UPDATE_GOLDENS=1`.
5. The phase's build gate is **full CI on the head plus the mutation gate**
   (`coordinator/scripts/mutation-gate.sh <worktree> <base>`), then the classed whole-diff review. The plan
   gate's `green` mode runs the local CI list (below) once and records it; it does not replace the mutation
   gate or the CI jobs this machine cannot run (xvfb, regtest, Windows).
6. Windows: P1a's lock and rename rows (`sl1_atomic_write`, `sl1_lock_*`) are OS-specific; a draft PR skips
   the Windows job, so run `gh workflow run ci.yml --ref <branch>` and read the Windows result before review.
   Row tests sit at the top level of their test file, never inside a `mod` block (a `mod` path-qualifies the name and the FILTER lists 0). Crypto vectors are never computed by hand: the two vector rows copy the published vectors and the test
   file cites the section it copies.
7. Never ask a commit to cite its own sha. New wording is never invented (SL-19). Rule 7 is about holder-facing text; an erratum's new doc text uses SL-15's own words.

## Groups, steps and what each owes

### P1a Format, crypto, lock, atomic write (`refugium-view`, no screen)

Files: new `src/saveload/{mod,format,file,texts}.rs`, `tests/save_file.rs`, root `Cargo.toml`/`Cargo.lock`, `crates/refugium-view/Cargo.toml` (`test-kdf = []` under `[features]` and the dev-dependency line on itself).
Owes: SL-18 item 3 (crates), r1-m5, r1-m6, r1-m16, SL-2.
1. RED: the 25 P1a rows (`red P1a`). The two vector rows carry the published values (VECTOR lines below).
2. GREEN, in this order: `format` (layout constants, `KdfParams`, key derivation with NFKD, seals with the
   AAD of SL-2, wrap and body, record parser with the outcomes of D-8); `file` (create, open with the size
   check first, save that rewrites only slot 0's body and the open item's records, `.tmp` appended to the
   whole name, flush, rename, folder flush on Unix, lock on `<name>.lock` with `File::try_lock`, the
   `FileOps` seam); zeroizing wrappers for the password, P and K1.
3. Add the crates in the same commit as their first use, after `bash scripts/deny.sh` passes.
Closes: `saveload-crates` (the P1a part; P7 adds zxcvbn).

### P1b The draft, the dialog models, the save line, autosave rules, the close question (`refugium-view`)

Files: new `src/create/draft.rs` (+ `mod draft;`), `src/saveload/{model,texts}.rs`, `tests/save_file.rs`, the field visibility of `create/{keys.rs, menu/people.rs, menu/plane.rs, menu/seeds.rs}`.
Owes: the draft schema (D-5, D-6), SL-3, SL-4, SL-5 (models), SL-6, SL-7, r1-m4, r1-m7, r1-m15, r3-m6 (T14 row).
1. RED: the 31 P1b rows.
2. GREEN: `draft.rs` first (`slp1_draft_fields_accounted` is the guard), then the Save model (field gating,
   check order, T3 to T7, T17 to T21), the Open model (T9 to T14, T18, T19), the save line, the autosave
   state (due set, one save at a time, failed write stays due), `close_question`.
Closes: `saveload-draft-schema` (Create part).

### P1c mr-gui: start button, header Save, dialogs, timers

Files: new `src/save_load.rs`, `ui/round/save_dialog.slint`; hooks in `src/create_round.rs`, `src/round_timers.rs`,
`ui/round/create.slint`, `ui/start.slint`, `ui/shell.slint`; `tests/save_load_behaviour.rs`; the eight
existing tests of "Tests that change"; `tests/w38_xvfb.rs`; goldens `shell-start` and `shell-start-narrow`;
`ui/round/modal.slint` (new: `Modal` moved out of `create.slint`), the import line of `ui/round/send.slint`, `crates/mr-gui/Cargo.toml` (the `refugium-view` dev-dependency with `features = ["test-kdf"]`).
Owes: SL-5 button and refusal, the dialogs on screen, autosave timer (1 s one-shot; the spec's 2 s bound),
close wiring, r1-m10, r3-m7.
1. RED: the 10 P1c rows. The eight CHANGE tests are edited to their new expectations in the GREEN commit
   (some of them, `create_print_button` for one, still pass before the header Save exists); they run in
   `green-group P1c` and every later group.
2. GREEN: bridge and slint; the start screen's fourth button after "Open a setup from its plates"; the
   header Save left of "Back to start" with the save line under it; the dialogs (masked stock fields,
   spoken ", hidden"); the saves on a worker thread (never the event loop); the window close request
   calls the close question and, with an open file, runs the due save first.
3. Own commits: re-bless `shell-start` and `shell-start-narrow`; update the `START` and `MINT_PAGE`
   constants of `w38_xvfb.rs` (`START` gains Open saved work; `MINT_PAGE` gains Save, and no Close at P3:
   its walk opens no file).
   `create_print_button` presses the kit-notes Save by a disambiguated helper (r1-m10, row
   `slp1_gui_save_label_disambiguated`).

### P1d Housekeeping SL-18 owes, the fuzz target, the benchmark

Owes: SL-18 items 1, 2, 4, 5, 6, 7; r1-m12.
1. RED: `slp1_kdf_frozen_values` (fails while `KDF_FROZEN` is pending or differs).
2. SPEC_ui and plan edits (EDIT/GONE lines below): the 10.3 pointer; errata SL-E1..SL-E13, SL-E15 and SL-E16 (not
   the P2, P4 and P5 clauses of E9, E14 and E11); the 10.3 residual-writes sentence (D-14). Then re-point
   the cites of the S4, S5, S6 and Preset spec gates that these edits shift, and re-run all four gates.
3. `fuzz/` (cargo-fuzz crate, outside the workspace: root `Cargo.toml` `exclude`), target `save_body`
   (records, lengths, unknown kinds; asserts one outcome, D-8), seeded with the P1a corpus.
4. `slp1_kdf_benchmark` (ignored test in `tests/kdf_benchmark.rs`, alone in that file so the release profile builds it: `tests/save_file.rs` uses `refugium_node::fake`, which only debug-assertion builds have; Linux only). It waits until the first field of /proc/loadavg is below 2.0, reading it every 15 s for at most 20 minutes; if it never is, it fails printing `load <x> stayed at or above 2.0 for 20 minutes: stop the other jobs on this machine (uptime shows the load), then run this command again`. Then for passes 3, 4, ... with V0's 262,144 KiB and 1 lane it runs one warm-up unlock and five timed ones through the production unlock call, prints each in ms and their minimum, and stops at the first passes whose minimum is at least 1,000 ms; if 20 passes do not reach it, it fails printing `no passes up to 20 reach 1,000 ms` (STOP). It then fails if the first field of /proc/loadavg is 2.0 or more, printing `load rose to <x> during the run: run this command again with no other job`; else it prints `KDF_FROZEN m_kib=262144 passes=<p> lanes=1 machine=<model name from /proc/cpuinfo>, Linux x86_64, release profile; min of 5 <ms> ms; load <before>/<after>`. The P1d implementer writes and commits the test, never runs it, and ends its report with `BENCH due <sha>`. The controller then stops dispatching agent jobs, waits until none runs on the reference machine (SL-E16), runs in the P1d worktree `cargo nextest run --locked --cargo-profile release -p refugium-view --test kdf_benchmark --run-ignored only --no-capture slp1_kdf_benchmark` (release, the shipped profile; the one run that uses it), appends the output to the P1d report, and resumes dispatch. A failure prints its next step; the controller follows it and runs the command again. The implementer (resumed, or a fresh one given that output) makes the freeze commit: the printed KDF_FROZEN line replaces `KDF_FROZEN pending` in this plan and the constants in `format.rs` take the same values; it is the last P1d commit. A change of the `argon2` version in Cargo.lock before v0 ships re-runs this step.
Closes: `saveload-spec-ui-pointer`, `saveload-errata-fold` (P1d clauses), `saveload-kdf-benchmark`,
`saveload-fuzz-target`, `saveload-residual-writes`; phase 1 lands.

### P2 Last file

Files: `src/saveload/last.rs`; the Open dialog's start path. Owes SL-8, SL-E9's clause (D-12).
RED 4 rows; GREEN `last-save-path` written as SL-2 writes after each first save and open; unreadable or
missing file falls back to SL-3's start. Settled by architect-saveload-p2-stops: the line is `<path>` and a line end (a missing line end or `\r\n` is read too); an empty, unreadable or non-UTF-8 file, or a path that no longer names a regular file, gives SL-3's start; the first save stores the typed path made absolute, the open the path it opened (a path that is itself a link resolved, SL-E20); it is written on the worker after `OpenFile::create` or `OpenFile::open` returns Ok (an open that then ends in T14 counts: the file was opened); a path that cannot be one line, or a write that fails, removes `last-save-path` (never an older file), silently and without failing the save or open; the app-data folder is created for it. Earlier rows it changes: `slp1_residual_writes_named` (its expected set gains `last-save-path`, SL-8), `slp1_symlinked_file_texts` (r2s2-m4: the target removed during the Open gives T10 naming the link) and `slp1_draft_load_drops_old_mint` (r2s2-n1: a load keeps `mints_minted`).

### P3 Item list, Close, Delete

STOP-2 is ruled (SL-E17, D-15, D-16). Files: `src/saveload/items.rs`, the list screen slint, Close in the header,
T8c, T22, T28. Owes SL-9, r1-m14, r1-n2 (via STOP-2), r2-m6 (Brian 2026-11-09: "Close without saving", SL-E24), and Brian's two rulings of 2026-11-09 (SL-E24a: the one-row list from "Open saved work"; a failed Delete keeps its row, shows its text above the list, and a T20 closes the list).
RED 17 rows; GREEN: name records (0x0003), item order, the save that rewrites only the open item's
records, the list, Delete, Close (writes a due save first; on failure ends nothing and the save line gains "Close without saving"), T8c in place of T8.
`sl3_no_delete_finished` is `sl4_no_delete_finished` in P4: no list shows a finished setup before P4 (SL-E17).
Earlier rows it changes: `sl1_open_refused_with_work` (its last two asserts read `texts::T8C`, "no T8c with
an open file"), `slp1_open_refusal_rules` (with a file open, `Some(texts::T8C)`), `sl1_close_due_save` (the
close question's Close is `press_id(&app, "CloseQuestion::close-now")`), `sl1_save_any_step` (two records:
the draft, then `Record { kind: KIND_NAME, tier: 1, data: b"Owner and heir, started 1970-01-01".to_vec() }`),
`slp1_open_first_create_item` and `slp1_open_saves_to_opened_item` (`items[1].records` is the edited draft's
record, then that same name record).
SL-E28 (Brian 2026-11-10, "Delete wordings") lands with the fold on the P4+P5 branch: row
`slp3_delete_failure_texts`, the texts `T17C` and `T20B`. Earlier rows it changes: `sl3_delete_draft` and
`slp3_gui_failed_delete` (a Delete on a changed file shows `texts::T20B`, not `T20`) and `slp1_texts_match_spec`
(its list gains T17c and T20b).

### P4 Restore draft

Files: `src/restore/` (a `to_draft`/`from_draft` pair beside `RestoreModel`, same pattern as Create's), the
header controls on Restore's screens. Owes SL-10, SL-E14, D-10, `saveload-draft-schema` (Restore part).
RED 11 rows; GREEN: records 0x0004 to 0x0008, one open item rule, finished Restore, read-only finished
setup, T8b, the close question's Restore form (r1-m13 wording parked).
SL-E32 (architect, whole-diff P4+P5 s1 I-4) lands with the whole-diff fold on the P4+P5 branch:
`save_line_for` shows a failed Close's text, not T8b, on the screen that is not the open item's; row
`slp4_failed_close_shows_its_text_on_the_other_screen`. The same fold adds `slp4_failed_finish_tried_at_next_save`
(s1 I-1: with nothing due after a failed finishing save, `begin_save_with` clears `tried`, so `begin_finish`
tries that save again at the next Save, SL-7), `slp4_restore_clear_and_load_drop_results` (s2 I-1),
`slp4_gui_restore_finish` (s2 I-2) and the kill row `mut_p4_gui_route_change_refreshes_the_save_line`. Earlier
rows it changes: none.
Fold 2 (rw#102 fold-1 re-review I-2) amends SL-E32: while a failed Close's text shows, `header_save_for` lets
Save on either screen try the open item's save again, so T17b's "then save again" works where Close was
pressed; row `slp4_gui_failed_close_other_screen_save_again`. Earlier rows it changes:
`slp4_failed_finish_tried_at_next_save` (its comment only, re-review M-1).

### P5 Mint replaces the draft

STOP-3 is ruled (D-17, D-18). Files: Create's Check-and-mint screen, `saveload/items.rs`. Owes SL-11, SL-E11's
clause, r3-m3, r3-m4.
RED 11 rows; GREEN: T23 above Mint, T24 after Mint with no file, the draft record replaced by the card,
digest and kit notes (0x0009), a change after Mint starts a new draft item, the card question counts
the file. Earlier rows it changes: `sl1_close_question` (drops the file-open today's-text case) and `sl3_close_card_question` (Mint then Close asks nothing), as SL-E19 says; `slp1_gui_export_refuses_open_file` (the open file's bytes are read, not a draft, and Close asks nothing: a refused export is read on the Minted page's "Saved to" line, which stays empty), as SL-E19 and SL-11 say; `walk1_n3_text_clear_of_buttons` and `round_screens_keyboard` (the tour answers T24's question with "Not now" after Mint, with no file open, then checks the Minted page; `round_screens_keyboard` checks the question dialog too, which `walk1_n3_text_clear_of_buttons` skips as it skips every visit named "dialog"), as SL-11 says. GREEN removes Close's T28 branch; the `T28` constant stays (P3 and P4 builds show it).
SL-E31 (architect, whole-diff P4+P5 s1 I-2) lands with the whole-diff fold on the P4+P5 branch:
`CreateModel::cards_minted` (the Mints that gave a card other than the one kept; a `same_card` Mint leaves it)
takes `mints_minted`'s place in `setup_work`'s key; row `slp5_remint_same_card_writes_nothing`. The same fold
adds `slp5_gui_t24_save_on_any_screen` (s1 I-3: T24's Save saves Create's work whatever screen shows,
`header_save_for`) and the kill rows `mut_p5_close_question_restore_work_and_card`,
`mut_p5_two_string_card_opens_in_restore`, `mut_p5_gui_t23_on_the_mint_page_only` and
`mut_p5_gui_t24_buttons_and_go_back`. Earlier rows it changes: `mut_p5_failed_mint_save_tries_again_at_the_next_mint`
(a Mint again of the same card starts no save; the next Save writes it) and `mut_p5_close_question_for_the_card`
(a Mint again of the same card asks nothing; a name change, then Mint, asks), as SL-E31 says.
Fold 2 (rw#102 fold-1 re-review I-1) amends SL-E31: `setup_work`'s key leaves out the kit notes
(`KIND_KIT_NOTES`, which print the Mint's tip), so a Mint again of the same card after a new block writes
nothing and the finished setup keeps the kit notes of the Mint that wrote it; row
`slp5_remint_same_card_later_tip_writes_nothing`. Earlier rows it changes: none.

### P6 Synced-folder warning

Files: `saveload/model.rs` (`synced_component`, `SaveDialog::synced_warning`), `saveload/texts.rs` (`T25`), mr-gui
`src/save_load.rs` and `ui/round/save_dialog.slint` (the T25 line). RED 3 rows; GREEN the pure path check of SL-12
and SL-E25 (never reads the file system). Owes SL-E25 and SL-E27 (`CloudStorage` listed; `slp6_cloudstorage_folder`).
SL-E29 (Brian 2026-11-10, "Yes, warn") lands with the fold on the P4+P5 branch: `OneDrive-` begins a sync
name; row `slp6_onedrive_dash_folder`. Earlier rows it changes: `slp6_sync_component_list` (`OneDrive-Work`
leaves its list of pieces that name none).

### P7 Weak-password warning

Files: `saveload/model.rs` (`weak_password`, `SaveDialog::weak_warning`), `saveload/texts.rs` (`T26`, `T27`),
`crates/refugium-view/Cargo.toml` and root `Cargo.lock` (`zxcvbn`, after `bash scripts/deny.sh` passes), mr-gui
`src/save_load.rs` and `ui/round/save_dialog.slint` (the T26/T27 line). RED 3 rows;
GREEN the rule of SL-13 on Signet's T26 and mainnet's T27. Owes SL-E2 in the code and SL-E26. Closes the P7 part of
`saveload-crates`. SL-E30 (Brian 2026-11-10, "Document it") lands with the fold on the P4+P5 branch: SL-13 names
zxcvbn 3.1.1 and its first 100 characters, no code changes; row `slp7_zxcvbn_first_100` pins the text to
`Cargo.lock` and the 100-character limit.

## Row index (machine-read: `scripts/plan-saveload-check.py`)

Every TRACE row of the spec (52, `sl<phase>_...`) and the plan's own rows (`slp<phase>_...`). A row's name is its test function's name. Crate `view` = `refugium-view` binary `save_file`; `gui` = `mr-gui` binary `save_load_behaviour`.

| Row | Crate | Binary | Group |
|---|---|---|---|
| `sl1_file_size_fixed` | view | save_file | P1a |
| `sl1_kdf_params` | view | save_file | P1a |
| `sl1_wrap_k1` | view | save_file | P1a |
| `sl1_open_constant_work` | view | save_file | P1a |
| `sl1_unknown_kinds_kept` | view | save_file | P1a |
| `sl1_save_keeps_other_bytes` | view | save_file | P1a |
| `sl1_atomic_write` | view | save_file | P1a |
| `sl1_lock_second_window` | view | save_file | P1a |
| `sl1_lock_released_on_exit` | view | save_file | P1a |
| `sl1_password_nfkd` | view | save_file | P1a |
| `sl1_empty_password` | view | save_file | P1a |
| `sl1_wrong_password` | view | save_file | P1a |
| `slp1_argon2id_rfc9106_vector` | view | save_file | P1a |
| `slp1_xchacha_vector` | view | save_file | P1a |
| `slp1_slot_index_arithmetic` | view | save_file | P1a |
| `slp1_wrap_plaintext_layout` | view | save_file | P1a |
| `slp1_seal_aad_binds_place` | view | save_file | P1a |
| `slp1_open_size_check_first` | view | save_file | P1a |
| `slp1_body_parse_outcomes` | view | save_file | P1a |
| `slp1_full_t21` | view | save_file | P1a |
| `slp1_tmp_removed_on_failure` | view | save_file | P1a |
| `slp1_saved_at_rewritten` | view | save_file | P1a |
| `slp1_secrets_zeroize_on_drop` | view | save_file | P1a |
| `slp1_lock_file_empty_never_deleted` | view | save_file | P1a |
| `slp1_body_parser_never_panics` | view | save_file | P1a |
| `slp1_save_unknown_item_changed` | view | save_file | P1a |
| `slp1_create_stat_error_fails_closed` | view | save_file | P1a |
| `slp1_kdf_error_fails_closed` | view | save_file | P1a |
| `slp1_folder_flush_error_ignored` | view | save_file | P1a |
| `slp1_tmp_left_over_refused` | view | save_file | P1a |
| `slp1_tmp_symlink_refused` | view | save_file | P1a |
| `slp1_symlinked_file_one_lock` | view | save_file | P1a |
| `slp1_create_rechecks_before_rename` | view | save_file | P1a |
| `slp1_opened_tmp_file_survives_other_save` | view | save_file | P1a |
| `slp1_lock_name_drops_trailing_dots` | view | save_file | P1a |
| `sl1_save_any_step` | view | save_file | P1b |
| `sl1_first_save_dialog` | view | save_file | P1b |
| `sl1_password_mismatch` | view | save_file | P1b |
| `sl1_existing_name_refused` | view | save_file | P1b |
| `sl1_reserved_name_refused` | view | save_file | P1b |
| `sl1_cancel_keeps_warning` | view | save_file | P1b |
| `sl1_not_saved_note` | view | save_file | P1b |
| `sl1_reopen_step` | view | save_file | P1b |
| `sl1_file_changed` | view | save_file | P1b |
| `sl1_write_failed` | view | save_file | P1b |
| `slp1_draft_roundtrip` | view | save_file | P1b |
| `slp1_draft_fields_accounted` | view | save_file | P1b |
| `slp1_draft_no_results` | view | save_file | P1b |
| `slp1_draft_schema_refusals` | view | save_file | P1b |
| `slp1_save_dialog_gating` | view | save_file | P1b |
| `slp1_save_dialog_check_order` | view | save_file | P1b |
| `slp1_open_dialog_gating` | view | save_file | P1b |
| `slp1_t11_before_kdf` | view | save_file | P1b |
| `slp1_t14_no_create_draft` | view | save_file | P1b |
| `slp1_open_first_create_item` | view | save_file | P1b |
| `slp1_open_saves_to_opened_item` | view | save_file | P1b |
| `slp1_t18_read_failed` | view | save_file | P1b |
| `slp1_t19_lock_failed` | view | save_file | P1b |
| `slp1_t20_missing_or_size` | view | save_file | P1b |
| `slp1_folder_creation` | view | save_file | P1b |
| `slp1_start_path` | view | save_file | P1b |
| `slp1_name_as_typed` | view | save_file | P1b |
| `slp1_autosave_due_rules` | view | save_file | P1b |
| `slp1_open_refusal_rules` | view | save_file | P1b |
| `slp1_save_line_states` | view | save_file | P1b |
| `slp1_close_question_rules` | view | save_file | P1b |
| `slp1_close_releases_lock` | view | save_file | P1b |
| `slp1_highest_step_below` | view | save_file | P1b |
| `slp1_tmp_in_the_way_t17_names_it` | view | save_file | P1b |
| `slp1_symlinked_file_texts` | view | save_file | P1b |
| `slp1_texts_match_spec` | view | save_file | P1b |
| `slp1_draft_inputs_survive` | view | save_file | P1b |
| `sl1_open_button` | gui | save_load_behaviour | P1c |
| `sl1_open_refused_with_work` | gui | save_load_behaviour | P1c |
| `sl1_autosave` | gui | save_load_behaviour | P1c |
| `sl1_close_due_save` | gui | save_load_behaviour | P1c |
| `sl1_close_question` | gui | save_load_behaviour | P1c |
| `slp1_gui_save_flow` | gui | save_load_behaviour | P1c |
| `slp1_gui_open_flow` | gui | save_load_behaviour | P1c |
| `slp1_gui_save_off_ui_thread` | gui | save_load_behaviour | P1c |
| `slp1_gui_save_label_disambiguated` | gui | save_load_behaviour | P1c |
| `slp1_residual_writes_named` | gui | save_load_behaviour | P1c |
| `slp1_gui_reopen_runs_calls` | gui | save_load_behaviour | P1c |
| `slp1_gui_export_refuses_open_file` | gui | save_load_behaviour | P1c |
| `slp1_kdf_frozen_values` | view | save_file | P1d |
| `sl2_last_file` | view | save_file | P2 |
| `slp2_last_file_written_atomic` | view | save_file | P2 |
| `slp2_save_dialog_ignores_last` | view | save_file | P2 |
| `slp2_gui_open_field` | gui | save_load_behaviour | P2 |
| `sl3_list` | view | save_file | P3 |
| `sl3_one_item_direct` | view | save_file | P3 |
| `sl3_delete_draft` | view | save_file | P3 |
| `slp3_delete_failure_texts` | view | save_file | P3 |
| `sl3_close_save_fails` | view | save_file | P3 |
| `sl3_t8c_with_open_item` | gui | save_load_behaviour | P3 |
| `sl3_close_new_item` | gui | save_load_behaviour | P3 |
| `sl3_close_card_question` | gui | save_load_behaviour | P3 |
| `slp3_save_keeps_other_items` | view | save_file | P3 |
| `slp3_item_names` | view | save_file | P3 |
| `slp3_name_made_at_list` | view | save_file | P3 |
| `slp3_list_local_time` | view | save_file | P3 |
| `slp3_unopenable_items_hidden` | view | save_file | P3 |
| `slp3_empty_list_after_last_delete` | view | save_file | P3 |
| `slp3_name_follows_entry` | view | save_file | P3 |
| `slp3_gui_list_screen` | gui | save_load_behaviour | P3 |
| `slp3_gui_close_button` | gui | save_load_behaviour | P3 |
| `slp3_close_without_saving` | gui | save_load_behaviour | P3 |
| `sl4_restore_draft` | view | save_file | P4 |
| `sl4_one_open_item` | gui | save_load_behaviour | P4 |
| `sl4_restore_finished` | view | save_file | P4 |
| `sl4_other_screen_unsaved` | gui | save_load_behaviour | P4 |
| `sl4_open_refused_restore_input` | gui | save_load_behaviour | P4 |
| `sl4_finished_setup_read_only` | view | save_file | P4 |
| `sl4_finished_setup_name` | view | save_file | P4 |
| `sl4_no_delete_finished` | view | save_file | P4 |
| `slp4_restore_kinds_tiers` | view | save_file | P4 |
| `slp4_restore_draft_public_only` | view | save_file | P4 |
| `slp4_gui_restore_save` | gui | save_load_behaviour | P4 |
| `slp4_failed_finish_tried_at_next_save` | view | save_file | P4 |
| `slp4_failed_close_shows_its_text_on_the_other_screen` | view | save_file | P4 |
| `slp4_restore_clear_and_load_drop_results` | view | save_file | P4 |
| `slp4_gui_restore_finish` | gui | save_load_behaviour | P4 |
| `slp4_gui_failed_close_other_screen_save_again` | gui | save_load_behaviour | P4 |
| `sl5_draft_replaced` | view | save_file | P5 |
| `sl5_card_saved_in_file` | gui | save_load_behaviour | P5 |
| `sl5_change_after_mint_new_item` | view | save_file | P5 |
| `sl5_create_made_opens_plates` | view | save_file | P5 |
| `sl5_create_finished_setup_name` | view | save_file | P5 |
| `sl5_mint_warning` | gui | save_load_behaviour | P5 |
| `sl5_after_mint_question` | gui | save_load_behaviour | P5 |
| `slp5_kit_notes_record` | view | save_file | P5 |
| `slp5_gui_t24_save` | gui | save_load_behaviour | P5 |
| `slp5_gui_mint_with_restore_open` | gui | save_load_behaviour | P5 |
| `slp5_gui_header_save_after_not_now` | gui | save_load_behaviour | P5 |
| `slp5_remint_same_card_writes_nothing` | view | save_file | P5 |
| `slp5_gui_t24_save_on_any_screen` | gui | save_load_behaviour | P5 |
| `slp5_remint_same_card_later_tip_writes_nothing` | view | save_file | P5 |
| `sl6_synced_warning` | view | save_file | P6 |
| `slp6_sync_component_list` | view | save_file | P6 |
| `slp6_cloudstorage_folder` | view | save_file | P6 |
| `slp6_onedrive_dash_folder` | view | save_file | P6 |
| `slp6_gui_t25_on_screen` | gui | save_load_behaviour | P6 |
| `sl7_weak_password` | view | save_file | P7 |
| `slp7_weak_rule` | view | save_file | P7 |
| `slp7_zxcvbn_first_100` | view | save_file | P7 |
| `slp7_gui_t26_on_screen` | gui | save_load_behaviour | P7 |

## Filters (machine-read; the gate runs and counts them)

FILTER P1a view save_file sl1_file_size_fixed sl1_kdf_params sl1_wrap_k1 sl1_open_constant_work sl1_unknown_kinds_kept sl1_save_keeps_other_bytes sl1_atomic_write sl1_lock_second_window sl1_lock_released_on_exit sl1_password_nfkd sl1_empty_password sl1_wrong_password slp1_argon2id_rfc9106_vector slp1_xchacha_vector slp1_slot_index_arithmetic slp1_wrap_plaintext_layout slp1_seal_aad_binds_place slp1_open_size_check_first slp1_body_parse_outcomes slp1_full_t21 slp1_tmp_removed_on_failure slp1_saved_at_rewritten slp1_secrets_zeroize_on_drop slp1_lock_file_empty_never_deleted slp1_body_parser_never_panics slp1_save_unknown_item_changed slp1_create_stat_error_fails_closed slp1_kdf_error_fails_closed slp1_folder_flush_error_ignored slp1_tmp_left_over_refused slp1_tmp_symlink_refused slp1_symlinked_file_one_lock slp1_create_rechecks_before_rename slp1_opened_tmp_file_survives_other_save slp1_lock_name_drops_trailing_dots
FILTER P1b view save_file sl1_save_any_step sl1_first_save_dialog sl1_password_mismatch sl1_existing_name_refused sl1_reserved_name_refused sl1_cancel_keeps_warning sl1_not_saved_note sl1_reopen_step sl1_file_changed sl1_write_failed slp1_draft_roundtrip slp1_draft_fields_accounted slp1_draft_no_results slp1_draft_schema_refusals slp1_save_dialog_gating slp1_save_dialog_check_order slp1_open_dialog_gating slp1_t11_before_kdf slp1_t14_no_create_draft slp1_open_first_create_item slp1_open_saves_to_opened_item slp1_t18_read_failed slp1_t19_lock_failed slp1_t20_missing_or_size slp1_folder_creation slp1_start_path slp1_name_as_typed slp1_autosave_due_rules slp1_open_refusal_rules slp1_save_line_states slp1_close_question_rules slp1_close_releases_lock slp1_highest_step_below slp1_tmp_in_the_way_t17_names_it slp1_symlinked_file_texts slp1_texts_match_spec slp1_draft_inputs_survive
FILTER P1c gui save_load_behaviour sl1_open_button sl1_open_refused_with_work sl1_autosave sl1_close_due_save sl1_close_question slp1_gui_save_flow slp1_gui_open_flow slp1_gui_save_off_ui_thread slp1_gui_save_label_disambiguated slp1_residual_writes_named slp1_gui_reopen_runs_calls slp1_gui_export_refuses_open_file
FILTER P1d view save_file slp1_kdf_frozen_values
FILTER P2 view save_file sl2_last_file slp2_last_file_written_atomic slp2_save_dialog_ignores_last
FILTER P2 gui save_load_behaviour slp2_gui_open_field
FILTER P3 view save_file sl3_list sl3_one_item_direct sl3_delete_draft sl3_close_save_fails slp3_save_keeps_other_items slp3_item_names slp3_name_made_at_list slp3_list_local_time slp3_unopenable_items_hidden slp3_empty_list_after_last_delete slp3_name_follows_entry slp3_delete_failure_texts
FILTER P3 gui save_load_behaviour sl3_t8c_with_open_item sl3_close_new_item sl3_close_card_question slp3_gui_list_screen slp3_gui_close_button slp3_close_without_saving
FILTER P4 view save_file sl4_restore_draft sl4_restore_finished sl4_finished_setup_read_only sl4_finished_setup_name sl4_no_delete_finished slp4_restore_kinds_tiers slp4_restore_draft_public_only slp4_failed_finish_tried_at_next_save slp4_failed_close_shows_its_text_on_the_other_screen slp4_restore_clear_and_load_drop_results
FILTER P4 gui save_load_behaviour sl4_one_open_item sl4_other_screen_unsaved sl4_open_refused_restore_input slp4_gui_restore_save slp4_gui_restore_finish slp4_gui_failed_close_other_screen_save_again
FILTER P5 view save_file sl5_draft_replaced sl5_change_after_mint_new_item sl5_create_made_opens_plates sl5_create_finished_setup_name slp5_kit_notes_record slp5_remint_same_card_writes_nothing slp5_remint_same_card_later_tip_writes_nothing
FILTER P5 gui save_load_behaviour sl5_card_saved_in_file sl5_mint_warning sl5_after_mint_question slp5_gui_t24_save slp5_gui_mint_with_restore_open slp5_gui_header_save_after_not_now slp5_gui_t24_save_on_any_screen
FILTER P6 view save_file sl6_synced_warning slp6_sync_component_list slp6_cloudstorage_folder slp6_onedrive_dash_folder
FILTER P6 gui save_load_behaviour slp6_gui_t25_on_screen
FILTER P7 view save_file sl7_weak_password slp7_weak_rule slp7_zxcvbn_first_100
FILTER P7 gui save_load_behaviour slp7_gui_t26_on_screen

## Rows: expected output and the wrong implementation each catches

A TRACE row's expected output is its SL-14 row (the spec gate pins the sentence); the plan's rows state theirs. Each row's printed command is the group's `red` line of the gate (`FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-saveload-gate.sh red <G>`), whose RED line reads `<n> rows run, all fail`.

**P1a**

| Row | Expected | Catches |
|---|---|---|
| `sl1_file_size_fixed` | SL-14 row | a file that grows with the draft, or hidden slots not filled to 48 x 65,536 |
| `sl1_kdf_params` | SL-14 row | parameters stored in the file, or a KDF call with other memory, passes or lanes |
| `sl1_wrap_k1` | SL-14 row | the password used as the body key |
| `sl1_open_constant_work` | SL-14 row | an open that skips the derived slot's wrap trial after slot 0's wrap opens |
| `sl1_unknown_kinds_kept` | SL-14 row | a save that drops, reorders or re-encodes a record of kind 0x7fff |
| `sl1_save_keeps_other_bytes` | SL-14 row | a save that rewrites the salt, a hidden slot or the file's tail |
| `sl1_atomic_write` | SL-14 row | writing in place, or a tmp name made by replacing the extension (work.tmp) |
| `sl1_lock_second_window` | SL-14 row | the lock taken after the key derivation, or no lock text |
| `sl1_lock_released_on_exit` | SL-14 row | a lock kept as a file's existence (stale after a crash) |
| `sl1_password_nfkd` | SL-14 row | a password hashed as typed, without NFKD |
| `sl1_empty_password` | SL-14 row | an empty password refused, or a save that cannot be reopened |
| `sl1_wrong_password` | SL-14 row | a different text for a truncated or random file, a different timing for a wrong and a right password on a whole file, or a lock left held after T13 |
| `slp1_argon2id_rfc9106_vector` | The Argon2id call (version 0x13, secret and associated data used) returns RFC 9106 section 5.3 "Argon2id Test Vectors" tag 0d640df5...6b01e659 for that section's inputs | an Argon2i/Argon2d call, version 0x10, or associated data ignored |
| `slp1_xchacha_vector` | The seal returns draft-irtf-cfrg-xchacha-03 Appendix A.1 ciphertext and tag c0875924...0acf49 for its key, 24-byte nonce, AAD and plaintext, and opens it | ChaCha20-Poly1305 with a 12-byte nonce, or a nonce truncated to 12 bytes |
| `slp1_slot_index_arithmetic` | From a 40-byte KDF output, P is bytes 0..32 and the slot is 1 + (bytes 32..40 as little-endian u64) mod 48; the plan's table (D-7) gives 6 inputs and slots | big-endian read, mod 47, a missing +1 (slot 0 or 49), P taken from the wrong half |
| `slp1_wrap_plaintext_layout` | The opened wrap plaintext is 128 bytes: K1, 64 zero bytes, two u16 zeros, 28 zero bytes | a wrap carrying the slot index, a counter or other data |
| `slp1_seal_aad_binds_place` | The same sealed block fails to open when moved to another slot index, another part byte (wrap/body), another version byte or a file with another salt | an AAD missing the slot, the part byte or the salt |
| `slp1_open_size_check_first` | A file of any size but 4,194,336 bytes gives the one failure before any read of its content (on Unix a sparse 8 GiB file, on Windows a 5 MiB file; every size in under 1 s, with no read through `FileOps`) | reading the whole file into memory before the size check (r1-m16) |
| `slp1_body_parse_outcomes` | An authenticated body with L over 1,048,364, a record running past L, or records before the first item record gives T13 and releases the lock (D-8); a body of zero records is a valid file | a panic, a partial parse, or a different text per malformation; an item record laid out other than id 0..16, kind 16, saved-at 17..25 LE, in parse or encode |
| `slp1_full_t21` | A draft whose records pass 1,048,364 bytes gives T21; nothing is written, the file is unchanged | a truncated body, or a write that overruns slot 0's body |
| `slp1_tmp_removed_on_failure` | After an injected failure at create, write, flush or rename, no `<name>.tmp` remains and an old file is whole | a partly written .tmp left beside the file |
| `slp1_saved_at_rewritten` | Each save sets the open item's saved-at to the injected clock's seconds (r1-m5) | a saved-at written only at the item's first save |
| `slp1_secrets_zeroize_on_drop` | The password buffer, P and K1 report zeroed after their drop point (Zeroizing wrappers observed by a test seam) | a plain Vec for the password or K1 |
| `slp1_lock_file_empty_never_deleted` | `<name>.lock` is created empty beside the file and exists after the file is closed | a lock file deleted at close or holding data |
| `slp1_body_parser_never_panics` | A fixed corpus (empty, 0xff runs, L at 0/1,048,364/1,048,365, lengths at u32 max, truncations of a valid body, every kind byte) returns Ok or an error and never panics, 10 times without change | an unchecked slice index or length add (stands in for the fuzz target in the gate) |
| `slp1_save_unknown_item_changed` | On a created file, `save([0xEE; 16], &[draft(2, 10)])` returns `Err(SaveError::Changed)`; afterwards the file is not open, K1 is not held, the lock is free, the file's bytes equal those read before the call, no `.tmp` exists, the `TestOps` log gained no `create` entry; a following `save` with the real id also returns `Err(SaveError::Changed)` | a save that appends a new item, writes, or returns `Changed` while keeping the lock and K1 |
| `slp1_create_stat_error_fails_closed` | (a) With a failing existence check (`Fail::Stat`), `create` returns `Err(CreateError::Write(e))` with `e.kind()` PermissionDenied, the log holds no `create` entry, and there is no file, no `.tmp` and the lock is free; (b) with the check failing only after the `.tmp` is written (`Fail::StatAfterTmp`), the same `Err(CreateError::Write(e))`, PermissionDenied, no file at the path, no `.tmp`, lock free | a failed existence check read as "no file" (a rename over a file that may exist) |
| `slp1_kdf_error_fails_closed` | With services whose `kdf` is `KdfParams { m_kib: 1, passes: 1, lanes: 1 }`, `create` returns `Err(CreateError::Write(_))`, the log holds no `create` entry, there is no file and the lock is free; `open` of a file made with `KdfParams::TEST`, through such services, returns `Err(OpenError::Read(_))` (not `Unreadable`) and the lock is free | a KDF failure shown as T13, or a write after a failed derivation |
| `slp1_folder_flush_error_ignored` | With a failing folder flush (`Fail::SyncDir`), `create` returns Ok and `save` returns Ok twice in a row (the second not `Changed`), the log holds `sync_dir` after each `rename`; with the fault cleared, a reopen under the password shows the second save's records | a folder flush failure reported as a failed save, or one that leaves the window's nonce stale (a false T20 next) |
| `slp1_tmp_left_over_refused` | A regular file at `<name>.tmp` (left by a cut-off save, or the holder's own) is never removed (SL-E22): `create` gives `TmpInTheWay`, no save file exists, the `.tmp` keeps its bytes; `save` over a `.tmp` that is a second name of another file (hard link) gives `TmpInTheWay` and that file keeps its 10 bytes | a save that removes or writes through the entry at its `.tmp` |
| `slp1_tmp_symlink_refused` | A symbolic link at `<name>.tmp` fails `create`; the link's target keeps its 10 bytes, the link stays a link, no save file exists and the lock is free | a save through the link ("the save went through the link") |
| `slp1_symlinked_file_one_lock` | A save file opened through a symbolic link: a second window opening the target is refused, the link stays a link and the target gets the save | two windows holding one file under two locks, or a link turned into a separate local file ("second window on the target opened", "link still a link", "target got the save") |
| `slp1_opened_tmp_file_survives_other_save` | A save file `w.dat.tmp` opened in one window survives the autosave of `w.dat` in another: that save fails with T17b and `w.dat.tmp` still opens with its work (SL-E22) | a save that removes the `.tmp` ("holding saved work, was removed") |
| `slp1_lock_name_drops_trailing_dots` | `w.dat`, `w.dat.`, `w.dat ` and `w.dat. .` all give the lock `w.dat.lock` and the `.tmp` `w.dat.tmp`; a name of dots only keeps its dots (SL-E23) | a lock name that keeps the trailing dot (Windows: two locks for one file) |
| `slp1_create_rechecks_before_rename` | A file that appears while the key is derived (the first existence check says NotFound) gives `Exists` at the last check; that file is unchanged, no `.tmp` remains and the lock is free | a create that renames over a file that appeared meanwhile ("the file that appeared was replaced") |

**P1b**

| Row | Expected | Catches |
|---|---|---|
| `sl1_save_any_step` | SL-14 row | Save refused on an incomplete step or with a refusal showing |
| `sl1_first_save_dialog` | SL-14 row | a default file name, or the home folder when the app-data folder exists |
| `sl1_password_mismatch` | SL-14 row | a mismatch that keeps the password text or clears the path |
| `sl1_existing_name_refused` | SL-14 row | a save over an existing file |
| `sl1_reserved_name_refused` | SL-14 row | an own file (scan-records, last-save-path, cookie-paths, x.tmp, x.lock) accepted as a save name; `LAST-SAVE-PATH`, `Cookie-Paths` or a `..` path into the app-data folder accepted (SL-E18, SL-E21) |
| `sl1_cancel_keeps_warning` | SL-14 row | Go back clearing the unsaved note |
| `sl1_not_saved_note` | SL-14 row | T1 shown before a card is chosen, or not after |
| `sl1_reopen_step` | SL-14 row | a reopen at step 1, or with the refusals gone |
| `sl1_file_changed` | SL-14 row | a save over a swapped file, or T1 returning in place of T20; a same-salt copy with another slot 0 nonce overwritten (SL-E18) |
| `sl1_write_failed` | SL-14 row | a failed write that clears the close question |
| `slp1_draft_roundtrip` | A model with every input group set (all steps, both entries, every key field, ticks) saves to a draft record (kind 0x0002, tier byte 2, schema 1) and loads to a model that saves to the byte-identical draft; after the load, renaming a row (`set_name`; in a Build my own model `set_person_name`) leaves every key field's text and no cleared notice, as in a model never saved (pattern: `create_keys_kept_on_other_step2_change`), and adding a person still clears them all; the next row, person, refuge and path ids are above every loaded id; and a path or Mint result called before the load gives no result | a field dropped by the conversion; a counter reset to its start, key fields cleared by a rename, a result from the replaced model accepted |
| `slp1_draft_fields_accounted` | Every field of the Create model is, by an exhaustive destructuring without `..`, in the draft, derived on load, or not saved (D-5 table) | a new model field silently left out |
| `slp1_draft_no_results` | No Mint result, consent tick, mr call result, open editor, picker or Show details state appears in the draft text | result state saved as input |
| `slp1_draft_schema_refusals` | A draft of schema 2, of network mainnet, of a wrong-type value, of an unknown enum word or with a row lacking one of its six keys (a pre-Preset row of `role`, `number`, `letters`) loads as T14 and opens nothing (D-6); a missing top-level key takes the field's default; an extra key, one of a later release, is T14 too | a panic, a half-loaded model, or a member dropped at the next save |
| `slp1_save_dialog_gating` | Save is disabled with an empty path or one ending in a separator, reason T4; enabled otherwise, with empty passwords | T4 missing or the empty password refused |
| `slp1_save_dialog_check_order` | With mismatching passwords and a reserved name T5 shows; with a reserved name and an existing file T6b shows; then T6; a file that appears at the path during the key derivation gives T6 and writes nothing; a `<name>.lock` held by another window gives T11 in the Save dialog | checks in another order |
| `slp1_open_dialog_gating` | Open is disabled with an empty path, reason T9; a path with no file gives T10 and changes nothing else | T9 or T10 missing |
| `slp1_t11_before_kdf` | Check order of Open is T10, then T11, then T12; a lock held elsewhere with a wrong password still gives T11 | T11 after the wait |
| `slp1_t14_no_create_draft` | A valid file with no Create draft gives T14 in the dialog's message line, the dialog stays open, the lock is released, no file is open, the save line stays empty (D-8) | T14 followed by the T2 line |
| `slp1_open_first_create_item` | A file whose first item is of another kind (kind 3, holding an unknown record and a draft record) and whose second is a Create item lists the Create item alone, under T41H; choosing it loads its draft; an edit is not written and both items reopen unchanged | the draft of a non-Create item loaded, or a file with an item that has no row written |
| `slp1_open_saves_to_opened_item` | A file whose first item is a Create item without a draft record and whose second holds the Create draft lists the second alone, under T41H; choosing it loads its draft; an edit is not written and both items reopen unchanged | the item without a draft loaded, or the file written |
| `slp1_t18_read_failed` | An unreadable file (permission) gives T18 with the path and error; not T13 | a read error shown as the wrong-password text |
| `slp1_t19_lock_failed` | A folder that refuses locks gives T19; nothing is opened or created | a file created without its lock |
| `slp1_t20_missing_or_size` | A save finding the file missing, of another size or with another salt gives T20, writes nothing and closes the open file (lock released, K1 zeroized) | a save that recreates the file |
| `slp1_folder_creation` | A save into a missing app-data folder creates it; into any other missing folder gives T17 and creates no folder | folders created anywhere |
| `slp1_start_path` | Both dialogs start at the app-data folder and a separator; with none, the home folder and a separator | a start without the separator |
| `slp1_name_as_typed` | The path is used as typed, no extension added; a relative path is relative to the home folder | an added .dat extension |
| `slp1_autosave_due_rules` | A change after the first save marks the draft due; a step change marks it due; a change while a save runs is due again after it; a failed write leaves it due; a successful write clears it | a lost change made during a save |
| `slp1_open_refusal_rules` | Open saved work is refused (T8) when a file is open or Create has input; allowed otherwise; the refusal clears when the holder leaves the start screen | a refusal that stays after leaving |
| `slp1_save_line_states` | The save line is T1, nothing, T2, a failure text or T20 by the five bullets of SL-4 | a stale T2 after a failed save |
| `slp1_close_question_rules` | The close question is none, T15, today's text or T16 by the five cases of SL-6 (D-9) | a card question lost when Create also has input |
| `slp1_close_releases_lock` | Closing the window releases the lock and zeroizes K1 | a lock held after close |
| `slp1_highest_step_below` | A draft saved on a step its inputs cannot open reopens on the highest openable step below it | a reopen on a step with missing inputs |
| `slp1_tmp_in_the_way_t17_names_it` | A folder at `<name>.tmp` gives T17b (SL-E22) naming the `.tmp`, in the dialog (first save) and in the save line (autosave); the folder stays, the first save makes no save file and the lock is free; with the folder removed the next save works and the line reads T2 | a T17 naming the save file, or a save that removes the entry |
| `slp1_symlinked_file_texts` | A file opened through a symbolic link names the file it names in T2 ("Autosave is on: real.dat.") and no `.lock` is made beside the link | a text naming the link, or a lock file beside the link ("a lock file beside the link") |
| `slp1_texts_match_spec` | Each of the 32 texts T1 to T21 (with T6b), T17b, T29, T25 to T27, T8c, T22, T28, T17c and T20b in `texts` equals the text quoted for it in the spec, with white space folded | a text changed in the code or in the spec alone |
| `slp1_draft_inputs_survive` | For four fixtures every input the draft writes reads back equal through the model's own accessors, and the same edits made after the load keep the key fields and give the same ids | a writer that emits a constant for any input ("an input read back changed"), or a next id lost after a removal ("kept keys or next ids differ after the load") |

**P1c**

| Row | Expected | Catches |
|---|---|---|
| `sl1_open_button` | SL-14 row | a button after Connect to your node, or three buttons |
| `sl1_open_refused_with_work` | SL-14 row | a dialog opened over work |
| `sl1_autosave` | SL-14 row | a timer restarted by every change (starves under 0.5 s typing) (the test's folder is on the local disk, SL-E18) |
| `sl1_close_due_save` | SL-14 row | a close that skips the due save, or closes after a failed one |
| `sl1_close_question` | SL-14 row | T15 where the card text applies, or a question with a healthy open file |
| `slp1_gui_save_flow` | Header Save opens the dialog; typing a name and two passwords and pressing Save closes it and the save line reads T2; the accessible names read Save, Password, hidden and Password again, hidden without values | a dialog that echoes the password to the accessibility tree |
| `slp1_gui_open_flow` | Open saved work, a name and the password opens Create on its saved step; a wrong password shows T13, clears the field and the dialog stays | a dialog that closes on T13 |
| `slp1_gui_save_off_ui_thread` | With a 1 s write delay injected, a key typed during the save reaches the field within 500 ms | a save run on the event loop |
| `slp1_gui_save_label_disambiguated` | create_print_button's press reaches the kit-notes Save and not the header Save (r1-m10) | a test that takes the first Save by label |
| `slp1_residual_writes_named` | A test root under CARGO_TARGET_TMPDIR holds the home, XDG and APPDATA config folders of the services' ConfigEnv; after a save into its home and an open, the files (not folders) under the root are exactly the save file and its .lock; no .tmp; from P2 also `last-save-path` in the app-data folder | a stray .tmp or log file |
| `slp1_gui_export_refuses_open_file` | With `work.dat` open (and `other.dat` held by another lock), "Save as text file…" to its path, `home/../home/work.dat`, `other.dat`, a symbolic link to `work.dat` (Unix) and `work.dat.` and `WORK.DAT` (Windows) each show T29 in the dialog, ask no Replace question, and Replace shows T29 again; both files keep their bytes; with `other.dat`'s lock free its export asks Replace; Go back, then (from P5) the Minted page's "Saved to" line stays empty and Close asks nothing (SL-E23, SL-E19); the probe leaves a free lock free and makes no `.lock` beside a plain file | an export that writes over the open save file ("the Replace question was asked for an open save file") |
| `slp1_gui_reopen_runs_calls` | A draft saved on the seat step with the path line shown reopens on step 3 with the path line call run again (`path-state` 1) | a reopen that says the path shows once the node is synced with the node Synced ("after reopen the path line is") |

**P1d**

| Row | Expected | Catches |
|---|---|---|
| `slp1_kdf_frozen_values` | The V0 parameters equal the KDF_FROZEN line of this plan | constants changed after the freeze |

**P2**

| Row | Expected | Catches |
|---|---|---|
| `sl2_last_file` | SL-14 row | a last path that is not used, or one used when the file is gone |
| `slp2_last_file_written_atomic` | After a first save and after an open, last-save-path holds the path as one UTF-8 line, written by tmp, flush, rename; no .tmp remains; a write that fails, or a path that cannot be one line, removes it; a regular file left at `last-save-path.tmp` is replaced (SL-E22) | a plain write, or an older file kept as the last |
| `slp2_save_dialog_ignores_last` | The Save dialog starts as SL-3 says even with last-save-path set | the Save dialog preset with an existing file |
| `slp2_gui_open_field` | The Open dialog's field shows the last path on screen after a restart of the window | a field set only in the model |

**P3**

| Row | Expected | Catches |
|---|---|---|
| `sl3_list` | SL-14 row | a list missing the kind or the saved step |
| `sl3_one_item_direct` | SL-14 row | a one-row list |
| `sl3_delete_draft` | SL-14 row | a delete without T22, or with records left |
| `slp3_delete_failure_texts` | A Delete whose `.tmp` name holds a folder keeps all three rows, shows T17c naming the `.tmp` above the list, leaves the folder and writes nothing; with the folder gone the Delete works and T17c clears; a Delete after the file moved closes the list, frees the lock, shows T20b "Not deleted: way.dat changed or moved since it was opened. Open it again, then delete." and writes neither path (SL-E28) | T17b or T20 (save advice) after a failed Delete, or the Delete form shown after a save |
| `sl3_close_save_fails` | SL-14 row | Close that ends the item after a failed write |
| `sl3_t8c_with_open_item` | SL-14 row | T8 where T8c belongs, or a list over an open item |
| `sl3_close_new_item` | SL-14 row | a new item that needs a dialog or password |
| `sl3_close_card_question` | SL-14 row | Close that drops a Minted card without T28 (P3, P4); T28 asked from P5 |
| `slp3_save_keeps_other_items` | A save with an open item rewrites only that item's records; two other items' records, known and unknown kinds, are byte-identical (r1-m14) | a save that rewrites the whole body from the open item |
| `slp3_item_names` | Names are made as SL-9 says: entry and ", started YYYY-MM-DD", "Restore, started ...", "Setup " and 8 characters of the set id; 0x0003 holds them (tier 1) | a name asked or not stored |
| `slp3_name_made_at_list` | An item with no name record gets one made when the list is shown and written at its next save, its date the local date of the item's saved-at before that save | a nameless row |
| `slp3_list_local_time` | Last saved reads YYYY-MM-DD HH:MM in the injected zone (+0 and +5:30 cases) | UTC shown |
| `slp3_unopenable_items_hidden` | A Create draft and an item of item kind 9 list one row, read only: an edit is not written and the file's bytes are unchanged; two Create drafts and a kind-9 item list two rows; only kind-9 items give T14 and no file open | a row for an item this build cannot open, or a file that holds one written |
| `slp3_empty_list_after_last_delete` | Deleting the only listed draft leaves the list with no rows and Go back, and the file open; after Go back, opening the file gives T14 | a list that closes itself, a row left, or the file deleted |
| `slp3_name_follows_entry` | A draft first saved 2026-11-07 with Build my own reads "Build my own, started 2026-11-07"; after choose_preset("owner-heir") and a save it reads "Owner and heir, started 2026-11-07" (the card's title); a draft saved with no preset reads "Create draft, started <date>"; a name not ending ", started YYYY-MM-DD" is unchanged by a save | a stale entry in the name, a changed date, or a name made from nothing |
| `slp3_gui_list_screen` | The list screen shows rows with Open, Delete only on drafts, and Go back that closes the file | a list the keyboard cannot reach |
| `slp3_gui_close_button` | With a file open the header shows Close right of Save | Close shown with no file |
| `slp3_close_without_saving` | In a read-only folder (the write fails), with a file open: an edit, then Close shows T17 in the save line and the button "Close without saving", and Create stays; the button is not shown before Close, nor after a later autosave fails; pressing it ends the item (start screen, no close question), the lock is still held, "Open saved work" shows the list (one row, SL-E24a) without asking the password, and the file's bytes are unchanged; a Close that succeeds shows no button | Close that dead-ends on a failing write, a button that saves or writes anything, a button that stays after the item ended or a later save, or a second confirmation |

**P4**

| Row | Expected | Catches |
|---|---|---|
| `sl4_restore_draft` | SL-14 row | a draft that drops a plate or the step |
| `sl4_one_open_item` | SL-14 row | Save on Restore overwriting a Create draft |
| `sl4_restore_finished` | SL-14 row | a draft left a draft at Watching |
| `sl4_other_screen_unsaved` | SL-14 row | input on the other screen treated as saved |
| `sl4_open_refused_restore_input` | SL-14 row | Open saved work allowed over Restore input |
| `sl4_finished_setup_read_only` | SL-14 row | an edit written into the finished setup |
| `sl4_finished_setup_name` | SL-14 row | a name from the draft's start date |
| `sl4_no_delete_finished` | SL-14 row | Delete on a finished setup |
| `slp4_restore_kinds_tiers` | Restore records use kinds 0x0004 to 0x0008 with the tiers of SL-10, one 0x0006 per plate and one 0x0007 per seat check, UTF-8 of the entry's typed text (D-10) | a plate packed into one record |
| `slp4_restore_draft_public_only` | No Check result and no seed word appears in a Restore draft's bytes | results saved as inputs |
| `slp4_gui_restore_save` | Header Save and the save line on Restore's screens; step 2 to 6 each show them | Save only on Create |
| `slp4_failed_finish_tried_at_next_save` | A Restore draft at Watching whose finishing save fails (a folder at the `.tmp` path) shows T17b naming the `.tmp`; with the folder gone, Save (`begin_save_with` with nothing due, then `begin_finish`) writes the item as a finished setup (item kind 3) | a failed finishing save no Save can try again ("Save again does nothing after a failed finishing save") |
| `slp4_failed_close_shows_its_text_on_the_other_screen` | Create's item open and Restore with input (T8b on Restore's screen); Close's save fails: `close_failed` holds and Restore's save line shows the failure's T17 text, not T8b (SL-E32) | T8b hiding a failed Close's text and the reason for "Close without saving" |
| `slp4_restore_clear_and_load_drop_results` | After Watching, `clear` leaves step 5 not Checked and step 6 not Watching, and a draft load into a Watching model leaves step 5 not Checked (row E1) | Close or a load leaving the old Check showing |
| `slp4_gui_restore_finish` | Through the window, a Restore draft in the open file (item kind 2) run through Check and "Watch this setup" to step 6 Watching is written at once as a finished setup: one item, kind 3 | a finishing save the window never starts ("the Restore draft was not finished") |
| `slp4_gui_failed_close_other_screen_save_again` | Create's item open and Restore with input; Close on Restore's screen meets a folder at the `.tmp` path: Restore's line shows T17b ("then save again"); with the folder gone, Save on Restore's screen writes the file, then Restore's line reads T8b and "Close without saving" is gone (SL-E32) | a failed Close's "save again" that Save on that screen cannot follow ("Save (as the text says) wrote nothing") |

**P5**

| Row | Expected | Catches |
|---|---|---|
| `sl5_draft_replaced` | SL-14 row | a kind 0x0002 record left in a finished setup |
| `sl5_card_saved_in_file` | SL-14 row | a card question with the notes in the file |
| `sl5_change_after_mint_new_item` | SL-14 row | a changed finished setup |
| `sl5_create_made_opens_plates` | SL-14 row | a Create-made setup opened on step 5 |
| `sl5_create_finished_setup_name` | SL-14 row | the name of the draft kept |
| `sl5_mint_warning` | SL-14 row | a refusal in place of the warning |
| `sl5_after_mint_question` | SL-14 row | a question that forgets the armed close question |
| `slp5_kit_notes_record` | The kit-notes record (0x0009, tier 2) holds exactly the text that Save as text file writes, byte for byte | a record rebuilt from other state |
| `slp5_gui_t24_save` | T24's Save is the first-save flow for a finished setup; the file then holds the finished setup, kit notes and digest | T24 saving the draft |
| `slp5_gui_mint_with_restore_open` | With a file open and a Restore draft the open item: no T23 above Mint; after Mint no T24 and Create's save line reads T8b; Close then leaves the file holding a finished setup with the card, digest and kit notes and no 0x0002 record; closing the window asks no card question | T24 with a file open, the Minted work saved as a Create draft, or a card question once it is in the file |
| `slp5_gui_header_save_after_not_now` | After a Mint with no file and Not now, the header Save opens the Save dialog; after it succeeds the file's one item is a finished setup with the card, digest and kit notes and no 0x0002 record, the save line reads T2, and closing asks no card question | a Create draft written, or the card still counted unsaved |
| `slp5_remint_same_card_writes_nothing` | With the card saved in the file, Mint again with no change gives the same digest, `mint_save` starts nothing, and the file keeps one item (SL-E31) | a second, undeletable finished setup for the same card ("a re-Mint of the same card saves") |
| `slp5_gui_t24_save_on_any_screen` | Mint, then "Back to start" and Restore: T24 shows on Restore's screen, and its Save (the first-save flow) writes one item, a finished setup (kind 3, no Create draft record, kinds 4, 5 and 9 not empty, a `Setup ` name) | T24's Save writing Restore's draft ("a finished setup") |
| `slp5_remint_same_card_later_tip_writes_nothing` | With the card saved in the file, Mint again with the node one block later gives the same digest and kit notes with the new tip: `mint_save` starts nothing, nothing is due, and the file keeps one item whose kit notes are the first Mint's (SL-E31) | a second, undeletable finished setup after every new block ("a re-Mint of the same card at a later tip saves") |

**P6**

| Row | Expected | Catches |
|---|---|---|
| `sl6_synced_warning` | SL-14 row | a block instead of a warning |
| `slp6_sync_component_list` | Each listed name matches without case (Dropbox, OneDrive, OneDrive - Work, Google Drive, My Drive, iCloud Drive, Mobile Documents, Nextcloud, ownCloud, pCloud Drive, MEGA, Sync); Dropboxes, Synced and Syncthing do not; the file system is never read (a path under a folder that does not exist still matches); `synced_component` gives the first match from the left as the path spells it (`/a/dropbox/w.dat` gives `dropbox`, `/a/Dropbox/Sync/w.dat` gives `Dropbox`), splits at `/` and `\` on every platform (`C:\Users\a\OneDrive - Work\w.dat` gives `OneDrive - Work`) and never checks the last piece (`/a/Dropbox` gives none, `/a/Dropbox/` gives `Dropbox`) (SL-E25) | a substring match, the last match, the listed spelling, or the file name checked |
| `slp6_cloudstorage_folder` | `CloudStorage` matches without case (CloudStorage, cloudstorage, CLOUDSTORAGE) on its own, as the leftmost match (`/Users/a/Library/CloudStorage/OneDrive-Personal/w.dat` gives `CloudStorage`), with no `Library` before it (`CloudStorage/w.dat`, `C:\Users\a\CloudStorage\w.dat`); CloudStorages, Cloud Storage, MyCloudStorage and `Cloudſtorage` do not; a file named CloudStorage gives none (SL-E27) | macOS OneDrive missed, a `Library/CloudStorage` pair required, the provider folder shown, or a substring or Unicode-fold match |
| `slp6_onedrive_dash_folder` | A piece beginning `OneDrive-` matches without case (OneDrive-Work, onedrive-work, ONEDRIVE-WORK, OneDrive-Personal, OneDrive-Contoso Ltd, OneDrive- alone), at `/` and `\` (`C:\Users\a\OneDrive-Contoso\w.dat` gives `OneDrive-Contoso`); the leftmost match stays (`/Users/a/Library/CloudStorage/OneDrive-Personal/w.dat` gives `CloudStorage`, `/a/OneDrive-Work/Dropbox/w.dat` gives `OneDrive-Work`); MyOneDrive-Work, OneDrive_Work, OneDriveWork, U+2010 and U+2013 dashes, `OneDrive -Work` and ` OneDrive-Work` do not; a file named OneDrive-Work gives none (SL-E29) | a stand-alone `OneDrive-<Org>` folder missed, a substring or Unicode-dash match, or the file name checked |
| `slp6_gui_t25_on_screen` | T25 shows in amber under Save to and Save stays enabled and writes the file | a disabled Save |

**P7**

| Row | Expected | Catches |
|---|---|---|
| `sl7_weak_password` | SL-14 row | a weak 8-character password (`abcd1234`) passing |
| `slp7_weak_rule` | Length counted in Unicode scalar values of the text as typed (SL-E26): `\u{e9}Q7#vK9!pZ2` (11 scalars, 12 bytes, score 4) is weak and `QQ7#vK9!pZ2x` (12, score 4) is not; a pair straddling zxcvbn score 3 (chosen at build, D-11); T26 on Signet and T27 on mainnet, testnet and regtest; empty is weak | bytes or NFKD scalars counted for length, or T26 off Signet |
| `slp7_zxcvbn_first_100` | The spec, white space folded, holds "zxcvbn <v>'s score (its first 100 characters)" with `<v>` the zxcvbn version in `Cargo.lock` (3.1.1); 100 `a` then `QQ7#vK9!pZ2x` is weak, `QQ7#vK9!pZ2x` then 100 `a` and `QQ7#vK9!pZ2x` alone are not (SL-E30) | a zxcvbn bump without the spec, the last 100 characters scored, or the tail scored |
| `slp7_gui_t26_on_screen` | T26 shows in amber under the password fields, above T3, from the dialog's opening (empty password); a strong password hides it; with a weak one Save stays enabled and writes the file | a refusal |


## Tests that change (SL-17; machine-read, equal to the spec's table)

The eight existing tests change in P1c's GREEN (they run in `green-group P1c` and every later group). The
gate checks each is a `fn`, and that the spec's table names exactly these.

CHANGE gui behaviour start_screen_lists_every_profile P1c
CHANGE gui keyboard keyboard_only_from_start_to_a_screen P1c
CHANGE gui round_screens round_entry_points P1c
CHANGE gui create_round_behaviour create_close_question_unsaved P1c
CHANGE gui create_round_behaviour create_print_button P1c
CHANGE gui create_round_behaviour fold_r1_i2_close_question_on_every_route P1c
CHANGE gui round_screens create_minted_save_on_screen P1c
CHANGE gui round_screens walk1_i1_save_by_tab_from_copy_all P1c
CHANGE gui send_behaviour send_screen_builds_and_saves P1c

Also changing (r3-m7, not in SL-17's table; checked as constants and files):

CONST w38_xvfb START P1c
CONST w38_xvfb MINT_PAGE P1c
GOLDEN shell-start P1c
GOLDEN shell-start-narrow P1c

`MINT_PAGE` gains the header Save at P1c and nothing at P3: the header shows Close only while a file
is open (spec §SL-9) and the Mint-page walk opens none. In `w38_xvfb.rs` two buttons are labelled "Save"
(header and dialog): each use of `by_label(&app, "Save")` names which it means (P1c).

## Crates and published vectors (machine-read)

CRATE P1a argon2
CRATE P1a chacha20poly1305
CRATE P1a getrandom
CRATE P7 zxcvbn
VECTOR P1a argon2id RFC9106-section-5.3 0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659
VECTOR P1a xchacha20poly1305 draft-irtf-cfrg-xchacha-03-appendix-A.1 c0875924c1c7987947deafd8780acf49
SLOTS 0:1 47:48 48:1 95:48 18446744073709551615:16 72623859790382856:25
BENCH view kdf_benchmark slp1_kdf_benchmark
KDF_FROZEN m_kib=262144 passes=11 lanes=1 machine=13th Gen Intel(R) Core(TM) i7-13700K, Linux x86_64, release profile; min of 5 1026 ms; load 0.68/1.52

Sources run at plan time: RFC 9106 section 5.3 "Argon2id Test Vectors" (Argon2id, version number 19 = 0x13: 32 KiB, 3 passes, 4 lanes,
tag length 32; password 32 bytes of 0x01, salt 16 of 0x02, secret 8 of 0x03, associated data 12 of 0x04) and draft-irtf-cfrg-xchacha-03
Appendix A.1 "Example and Test Vector for AEAD_XCHACHA20_POLY1305" (an IETF draft, not an RFC; the
test cites it by that name). The VECTOR lines carry the published final tag only, copied from those
sections; the implementer copies the full inputs from them, never computes. `SLOTS` pairs are
`u64:slot`; the checker recomputes `1 + u64 mod 48` for each.

## SPEC_ui and plan edits (machine-read; each GONE quote is the spec's own cite of the old text)

`GONE` quotes are checked present at the base revision (static) and absent after the group; `EDIT` quotes
are the spec's verbatim new texts and must be present after the group; `MANUAL` errata have no verbatim
text and are read by the phase review.

EDIT SL-18-1 P1d design/SPEC_ui_refugium_wallet.md Save files (v0) are specified in design/SPEC_gui_save_load_v0.md.
ERRATA SL-E1 P1d
GONE SL-E1 design/IMPLEMENTATION_PLAN_mr_gui_v1.md The parameters are stored in the file's header, so they can be raised later
EDIT SL-E1 P1d design/IMPLEMENTATION_PLAN_mr_gui_v1.md The parameters are fixed per format version; a new version raises them
ERRATA SL-E2 P1d
GONE SL-E2 design/IMPLEMENTATION_PLAN_mr_gui_v1.md floor: zxcvbn score 3 or more and 12 characters or more
MANUAL SL-E2 P1d
ERRATA SL-E3 P1d
GONE SL-E3 design/IMPLEMENTATION_PLAN_mr_gui_v1.md Encrypted profile file (Argon2id + ChaCha20-Poly1305,
MANUAL SL-E3 P1d
ERRATA SL-E4 P1d
GONE SL-E4 design/IMPLEMENTATION_PLAN_mr_gui_v1.md | A5 | A0, M0d |
MANUAL SL-E4 P1d
ERRATA SL-E5 P1d
GONE SL-E5 design/SPEC_ui_refugium_wallet.md is one file per profile, encrypted under a
EDIT SL-E5 P1d design/SPEC_ui_refugium_wallet.md is kept in save files the holder names, each encrypted under a password the holder types
ERRATA SL-E6 P1d
GONE SL-E6 design/SPEC_ui_refugium_wallet.md It lives in a non-synced application-data folder, marked for exclusion from Time Machine and File History, with the exclusion checked at each start.
EDIT SL-E6 P1d design/SPEC_ui_refugium_wallet.md The save dialog starts in the application-data folder and the holder may choose another; a folder that looks synced is warned (§SL-12)
ERRATA SL-E7 P1d
GONE SL-E7 design/SPEC_ui_refugium_wallet.md The plan sets the KDF parameters, the passphrase strength floor and the auto-lock timeout.
EDIT SL-E7 P1d design/SPEC_ui_refugium_wallet.md Each format version fixes its KDF parameters; a weak password is warned, never refused; the plan sets the auto-lock timeout (A5b).
ERRATA SL-E8 P1d
MANUAL SL-E8 P1d
ERRATA SL-E9 P1d,P2
GONE SL-E9 design/SPEC_ui_refugium_wallet.md No profile file exists (plan A5 is not this round's), so Refugium stores nothing between sessions (*pending* MD23-5) but the scan record [D24-E6] and the remembered cookie files [D24-E17]. It writes exactly four kinds of
MANUAL SL-E9 P1d
MANUAL SL-E9 P2
ERRATA SL-E10 P1d
MANUAL SL-E10 P1d
ERRATA SL-E11 P1d,P5
GONE SL-E11 design/SPEC_ui_refugium_wallet.md The close question counts only a save
MANUAL SL-E11 P1d
MANUAL SL-E11 P5
ERRATA SL-E12 P1d
GONE SL-E12 design/SPEC_ui_refugium_wallet.md The start screen offers three buttons
MANUAL SL-E12 P1d
ERRATA SL-E13 P1d
GONE SL-E13 design/SPEC_ui_refugium_wallet.md This round has no SeedHammer fork, Sitting image, signer transport or profile file,
MANUAL SL-E13 P1d
ERRATA SL-E14 P4
GONE SL-E14 design/SPEC_ui_refugium_wallet.md and stores nothing but the scan record
MANUAL SL-E14 P4
ERRATA SL-E15 P1d
MANUAL SL-E15 P1d
ERRATA SL-E16 P1d
GONE SL-E16 design/IMPLEMENTATION_PLAN_mr_gui_v1.md A5 names the slowest supported machine and an upper bound for one unlock there
EDIT SL-E16 P1d design/IMPLEMENTATION_PLAN_mr_gui_v1.md A5a raises the passes until one unlock of the release build takes at least 1 s on the reference machine
ERRATA SL-E17 P3
MANUAL SL-E17 P3
ERRATA SL-E24 P3
MANUAL SL-E24 P3
ERRATA SL-E18 P1b
ERRATA SL-E19 P5
ERRATA SL-E20 P1a,P1b
ERRATA SL-E21 P2
ERRATA SL-E22 P1a,P1b
ERRATA SL-E23 P1a,P1c
ERRATA SL-E25 P6
ERRATA SL-E26 P7
ERRATA SL-E27 P6
ERRATA SL-E28 P3
ERRATA SL-E29 P6
ERRATA SL-E30 P7
ERRATA SL-E31 P5
ERRATA SL-E32 P4

## Dispositions (machine-read; every `saveload-*` FOLLOWUPS entry that is deferred-minor, owed-to-build or open)

CLOSE saveload-spec-ui-pointer P1d
CLOSE saveload-errata-fold P1d
CLOSE saveload-crates P1a
CLOSE saveload-kdf-benchmark P1d
CLOSE saveload-fuzz-target P1d
CLOSE saveload-draft-schema P1b
CLOSE saveload-residual-writes P1d
CLOSE saveload-plan-r3-i1 P1b
CLOSE saveload-plan-r3-i2 P1a
CLOSE saveload-whole-diff-p2-o1 P2
CLOSE saveload-xfeature-i1 P1a
CLOSE saveload-xfeature-i2 P1c

`saveload-errata-fold` is closed by P1d's GREEN for the clauses it owns; the clauses of SL-E9 (P2), SL-E14
(P4) and SL-E11 (P5) are each closed by that group's GREEN (the ERRATA lines name the groups, and the gate
checks each group's GONE lines). `saveload-crates` is closed by P1a for the P1 crates; P7's GREEN adds `zxcvbn`
and the gate checks it (CRATE line). `saveload-draft-schema` is closed by P1b for Create; P4's GREEN
fixes the Restore draft (D-10).

DISP saveload-spec-r1-m4 apply P1b T14 shows in the dialog's message line and the dialog stays open (D-8); the zero-item file keeps an empty list (D-15, row slp3_empty_list_after_last_delete)
DISP saveload-spec-r1-m5 apply P1a each save rewrites the open item's saved-at (row slp1_saved_at_rewritten)
DISP saveload-spec-r1-m6 apply P1a an authenticated body that does not parse is T13 (D-8; row slp1_body_parse_outcomes)
DISP saveload-spec-r1-m7 apply P1b an unknown schema or network is T14 (D-6; row slp1_draft_schema_refusals)
DISP saveload-spec-r1-m10 apply P1c the test helper disambiguates the two Save buttons (row slp1_gui_save_label_disambiguated)
DISP saveload-spec-r1-m12 apply P1d errata folded by clause (D-12)
DISP saveload-spec-r1-m14 apply P3 a save rewrites only the open item's records (row slp3_save_keeps_other_items)
DISP saveload-spec-r1-m15 apply P1b rows for T4, T9, T10, T21, the highest step below, folder creation and T20 by missing file or size
DISP saveload-spec-r1-m16 apply P1a size check before any read (row slp1_open_size_check_first)
DISP saveload-spec-r3-m6 apply P1b the T14 row (slp1_t14_no_create_draft); an item kind this build does not open is kept and not listed (SL-E17, row slp3_unopenable_items_hidden)
DISP saveload-spec-r3-m7 apply P1c the w38_xvfb constants and the Save label (CONST lines)
DISP saveload-spec-r1-m1 apply P1b the first save holds the lock across its re-check and rename; T11 in the Save dialog (SL-E18; row slp1_save_dialog_check_order)
DISP saveload-spec-r1-m2 park wording review (a remedy in T19 for a read-only folder; fails closed)
DISP saveload-spec-r1-m3 park after v0 (lock files are never deleted, SL-2; Open of scan-records fails closed with T13)
DISP saveload-spec-r1-m8 apply P1c the 2 s bound holds where a save takes under 1 s (SL-E18; row sl1_autosave)
DISP saveload-spec-r1-m9 park wording review (with saveload-add-to-existing-file)
DISP saveload-spec-r1-m13 park wording review (the both-screens close question text, P4)
DISP saveload-spec-r1-n2 apply P3 the name follows the entry (D-16; row slp3_name_follows_entry)
DISP saveload-spec-r2-m3 apply P1b reserved names compared without case and after resolving the folder (SL-E18; row sl1_reserved_name_refused)
DISP saveload-spec-r2-m5 park wording review (the close-time failure text off screen; T15 still asks)
DISP saveload-spec-r2-m6 apply P3 Close without saving (Brian 2026-11-09; SL-E24; row slp3_close_without_saving)
DISP saveload-spec-r3-m1 apply P1b "Changed" also compares slot 0's body nonce (SL-E18; row sl1_file_changed)
DISP saveload-spec-r3-m3 apply P5 the Minted work is saved as a finished setup when Close ends Restore's item (D-17; row slp5_gui_mint_with_restore_open)
DISP saveload-spec-r3-m4 apply P5 the header Save after Not now is T24's Save (D-18; row slp5_gui_header_save_after_not_now)
DISP saveload-plan-r1-m1 apply P1d the fix of review-plan-saveload-r1 M-1 (FOLLOWUPS saveload-plan-r1-m1)
DISP saveload-plan-r1-m2 apply P1d the fix of review-plan-saveload-r1 M-2 (FOLLOWUPS saveload-plan-r1-m2)
DISP saveload-plan-r1-m3 apply P1a the fix of review-plan-saveload-r1 M-3 (FOLLOWUPS saveload-plan-r1-m3)
DISP saveload-plan-r1-m4 apply P1d the fix of review-plan-saveload-r1 M-4 (FOLLOWUPS saveload-plan-r1-m4)
DISP saveload-plan-r1-m5 apply P1a the fix of review-plan-saveload-r1 M-5 (FOLLOWUPS saveload-plan-r1-m5)
DISP saveload-plan-r1-m6 apply P1a the fix of review-plan-saveload-r1 M-6 (FOLLOWUPS saveload-plan-r1-m6)
DISP saveload-plan-r1-m7 apply P1d the fix of review-plan-saveload-r1 M-7 (FOLLOWUPS saveload-plan-r1-m7)
DISP saveload-plan-r1-m8 apply P1d the fix of review-plan-saveload-r1 M-8 (FOLLOWUPS saveload-plan-r1-m8)
DISP saveload-plan-r1-m9 apply P3 re-owned by the sweep: the fix of review-plan-saveload-r1 M-9 (FOLLOWUPS saveload-plan-r1-m9)
DISP saveload-plan-r1-m10 apply P1d the fix of review-plan-saveload-r1 M-10 (FOLLOWUPS saveload-plan-r1-m10)
DISP saveload-plan-r1-m11 apply P3 re-owned by the sweep: the fix of review-plan-saveload-r1 M-11 (FOLLOWUPS saveload-plan-r1-m11)
DISP saveload-plan-r1-m12 apply P3 re-owned by the sweep: the fix of review-plan-saveload-r1 M-12 (FOLLOWUPS saveload-plan-r1-m12)
DISP saveload-plan-r1-m13 apply P1b the fix of review-plan-saveload-r1 M-13 (FOLLOWUPS saveload-plan-r1-m13)
DISP saveload-plan-r1-m14 apply P1a the fix of review-plan-saveload-r1 M-14 (FOLLOWUPS saveload-plan-r1-m14)
DISP saveload-plan-r1-m15 apply P1a the fix of review-plan-saveload-r1 M-15 (FOLLOWUPS saveload-plan-r1-m15)
DISP saveload-plan-r1-n1 apply P1b the fix of review-plan-saveload-r1 N-1 (FOLLOWUPS saveload-plan-r1-n1)
DISP saveload-plan-r1-n2 apply P1d the fix of review-plan-saveload-r1 N-2 (FOLLOWUPS saveload-plan-r1-n2)
DISP saveload-plan-r1-n3 apply P3 the fix of review-plan-saveload-r1 N-3 (FOLLOWUPS saveload-plan-r1-n3)
DISP saveload-plan-r1-n4 apply P1c the fix of review-plan-saveload-r1 N-4 (FOLLOWUPS saveload-plan-r1-n4)
DISP saveload-plan-r2-m1 apply P1b the fix of review-plan-saveload-r2 M-1 (FOLLOWUPS saveload-plan-r2-m1)
DISP saveload-plan-r2-m2 apply P2 the fix of review-plan-saveload-r2 M-2 (FOLLOWUPS saveload-plan-r2-m2)
DISP saveload-plan-r2-m3 apply P1a the fix of review-plan-saveload-r2 M-3 (FOLLOWUPS saveload-plan-r2-m3)
DISP saveload-plan-r2-m4 apply P1d the fix of review-plan-saveload-r2 M-4 (FOLLOWUPS saveload-plan-r2-m4)
DISP saveload-plan-r2-m5 apply P2 the fix of review-plan-saveload-r2 M-5 (FOLLOWUPS saveload-plan-r2-m5)
DISP saveload-plan-r2-m6 apply P1d the fix of review-plan-saveload-r2 M-6 (FOLLOWUPS saveload-plan-r2-m6)
DISP saveload-plan-r3-m1 apply P1d the fix of review-plan-saveload-r3 M-1 (FOLLOWUPS saveload-plan-r3-m1)
DISP saveload-plan-r3-m2 apply P1b the fix of review-plan-saveload-r3 M-2 (FOLLOWUPS saveload-plan-r3-m2)
DISP saveload-whole-diff-r1b-m1 park after v0 (bmo_full's vault classic call does nothing; bmo_every_field covers classic; FOLLOWUPS saveload-whole-diff-r1b-m1)
DISP saveload-whole-diff-r2s1-n1 park after v0 (two hard links to one save file give two names and two locks; FOLLOWUPS saveload-whole-diff-r2s1-n1)
DISP saveload-whole-diff-r2s2-m1 apply P2 the fix of whole-diff-saveload-r2-s2 M-1 (row slp1_tmp_symlink_refused pins TmpInTheWay; FOLLOWUPS saveload-whole-diff-r2s2-m1)
DISP saveload-whole-diff-r2s2-m2 apply P3 the fix of whole-diff-saveload-r2-s2 M-2 (a row for the save merge appending records the old item lacks; FOLLOWUPS saveload-whole-diff-r2s2-m2)
DISP saveload-whole-diff-r2s2-m3 apply P2 the fix of whole-diff-saveload-r2-s2 M-3 (D-6 states the step range; slp1_draft_schema_refusals gains step 7 and step 0; FOLLOWUPS saveload-whole-diff-r2s2-m3)
DISP saveload-whole-diff-r2s2-m4 apply P2 the fix of whole-diff-saveload-r2-s2 M-4 (T10 names the typed path when the link target is removed during the Open; row slp1_symlinked_file_texts gains the case; FOLLOWUPS saveload-whole-diff-r2s2-m4)
DISP saveload-whole-diff-r2s2-m5 apply P2 the fix of whole-diff-saveload-r2-s2 M-5 (row slp1_gui_save_off_ui_thread bound against the 1000 ms delay knob; FOLLOWUPS saveload-whole-diff-r2s2-m5)
DISP saveload-whole-diff-r2s2-n1 apply P2 the fix of whole-diff-saveload-r2-s2 N-1 (a row for mints_minted carried on load: slp1_draft_load_drops_old_mint gains it; FOLLOWUPS saveload-whole-diff-r2s2-n1)
DISP saveload-whole-diff-r2s2-n2 park after v0 (the r1 fold report's gh rerun line lacks -R; a report text, nothing to build; FOLLOWUPS saveload-whole-diff-r2s2-n2)
DISP saveload-whole-diff-p2-m1 park after v0 (sl2_last_file pins neither a folder at the last path nor a non-UTF-8 settings file; FOLLOWUPS saveload-whole-diff-p2-m1)
DISP saveload-whole-diff-p2-n1 park after v0 (last::read reads a FIFO or huge settings file on the UI thread; FOLLOWUPS saveload-whole-diff-p2-n1)
DISP saveload-xfeature-m1 park after v0 (two processes share last-save-path.tmp; FOLLOWUPS saveload-xfeature-m1)
DISP saveload-xfeature-m3 park after v0 (Open's lock probe leaves an empty .lock; FOLLOWUPS saveload-xfeature-m3)
DISP saveload-xfeature-m4 park after v0 (scan-records shares its lock; untrue T11 or T29 during a scan; FOLLOWUPS saveload-xfeature-m4)
DISP saveload-xfeature-m5 park after v0 (create's re-check to rename gap against an export; FOLLOWUPS saveload-xfeature-m5)
DISP saveload-xfeature-m6 park after v0 (a symbolic link re-pointed while open; FOLLOWUPS saveload-xfeature-m6)
DISP saveload-xfeature-n1 park after v0 (the --screenshot mode truncates a same-named file; FOLLOWUPS saveload-xfeature-n1)
DISP saveload-xfeature-q2 park after v0 (an export's Replace onto a save's in-flight .tmp; FOLLOWUPS saveload-xfeature-q2)
DISP saveload-add-to-existing-file park Brian (a convenience step after phase 7)
DISP saveload-secret-hardening park A5b (plan A5b: password widget, K1 arena, backup exclusion)
DISP saveload-p1a-secret-review park A5b (plaintext zeroize on drop, 0o600 temp and lock files; secret handling never gates)
DISP saveload-windows-home park P1b (the P1b implementer adds USERPROFILE to ConfigEnv with a row if it is confined to ConfigEnv; else it STOPs; fails closed meanwhile)
DISP saveload-wording-review park wording review (mnemonic-refugium design/WORDING_REVIEW.md master list, SL-19)
DISP saveload-whole-diff-p3-s1-m2 park after v0 (chrono panics only for a TZ file with a UT offset of 24 h or more; no test can set one up here and the fix belongs in a clock wrapper; FOLLOWUPS saveload-whole-diff-p3-s1-m2)
DISP saveload-whole-diff-p3-s1-n1 park after v0 (only a clock set past year 9999 reaches it; FOLLOWUPS saveload-whole-diff-p3-s1-n1)
DISP saveload-whole-diff-p3-s1-n2 park after v0 (read, not probed; needs a failed-Delete fixture and its own test; FOLLOWUPS saveload-whole-diff-p3-s1-n2)
DISP saveload-whole-diff-p3-s1-n3 park after v0 (UI polish: the I-3 guard already makes the second Delete a no-op; a disabled draw needs a new bridge property and a GUI row; FOLLOWUPS saveload-whole-diff-p3-s1-n3)
DISP saveload-whole-diff-p3-s1-n4 park after v0 (read, not probed; needs a save job running at the press; FOLLOWUPS saveload-whole-diff-p3-s1-n4)
DISP saveload-whole-diff-p3-s2-m1 park P4 (deferred-minor, owner saveload-p4; whole-diff-saveload-p3-s2.md)
DISP saveload-whole-diff-p3-s2-m2 park P4 (deferred-minor, owner saveload-p4; whole-diff-saveload-p3-s2.md)
DISP saveload-whole-diff-p3-s2-m3 park after v0 (model-level and unpinned, with no holder-visible effect; FOLLOWUPS saveload-whole-diff-p3-s2-m3)
DISP saveload-whole-diff-p3-s2-m4 park after v0 (the TSV rows must name tests in the plan index; adding slp3_gui_failed_delete and slp3_gui_list_row_lines to the landed P3 index fails the plan checker ("not in the index"), so it is plan-index surgery on P3; FOLLOWUPS saveload-whole-diff-p3-s2-m4)
DISP saveload-whole-diff-p3-s2-m5 park after v0 (not reachable through the accessibility tree; left to the manual walk; FOLLOWUPS saveload-whole-diff-p3-s2-m5)
DISP saveload-whole-diff-p3-s2-m6 apply P3 Brian 2026-11-10 "Delete wordings": T17c and T20b replace T17b and T20 after a failed Delete (SL-E28; row slp3_delete_failure_texts)
DISP saveload-whole-diff-p3-s2-n1 park after v0 (renaming the s2_ tests changes the landed P3 RED table and FILTER union; FOLLOWUPS saveload-whole-diff-p3-s2-n1)
DISP saveload-whole-diff-p3-s2-n2 park P4 (deferred-minor, owner saveload-p4; whole-diff-saveload-p3-s2.md)
DISP saveload-whole-diff-p6p7-s1-m1 park after v0 (zxcvbn off the UI thread needs a worker thread and a generation counter; fails closed; FOLLOWUPS saveload-whole-diff-p6p7-s1-m1)
DISP saveload-whole-diff-p6p7-s1-m2 apply P6 Brian 2026-11-10 "Yes, warn": a piece beginning `OneDrive-` names a sync service (SL-E29; row slp6_onedrive_dash_folder)
DISP saveload-whole-diff-p6p7-s1-m3 park A5b (addendum to saveload-secret-hardening; the zeroize of copies belongs to the A5b password widget; FOLLOWUPS saveload-whole-diff-p6p7-s1-m3)
DISP saveload-whole-diff-p6p7-s1-n1 apply P7 Brian 2026-11-10 "Document it": SL-13 says "zxcvbn 3.1.1's score (its first 100 characters)" (SL-E30; row slp7_zxcvbn_first_100)
DISP saveload-whole-diff-p6p7-s1-n2 park after v0 (scripts/deny.sh predates the diff; adding `licenses` may fail on existing crates and is repository-wide; FOLLOWUPS saveload-whole-diff-p6p7-s1-n2)
DISP saveload-whole-diff-p6p7-s2-m1 park P4 (deferred-minor, owner saveload-p4; design/agent-reports/whole-diff-saveload-p6p7-s2.md)
DISP saveload-whole-diff-p6p7-s2-m2 park P4 (deferred-minor, owner saveload-p4; design/agent-reports/whole-diff-saveload-p6p7-s2.md)
DISP saveload-whole-diff-p6p7-s2-m3 park P4 (deferred-minor, owner saveload-p4; design/agent-reports/whole-diff-saveload-p6p7-s2.md)
DISP saveload-whole-diff-p6p7-s2-m4 park P4 (deferred-minor, owner saveload-p4; design/agent-reports/whole-diff-saveload-p6p7-s2.md)
DISP saveload-whole-diff-p6p7-s2-m5 park after v0 (same hazard as saveload-whole-diff-p6p7-s1-m1, parked with it; FOLLOWUPS saveload-whole-diff-p6p7-s2-m5)
DISP saveload-whole-diff-p6p7-s2-n1 park P4 (deferred-minor, owner saveload-p4; design/agent-reports/whole-diff-saveload-p6p7-s2.md)
DISP saveload-architect-p6-cloudstorage-m1 park P4 (deferred-minor, owner saveload-p4; design/agent-reports/architect-saveload-p6-cloudstorage.md)
DISP saveload-xfeature-wd-m1 park P4 (deferred-minor from rw#97 whole-diff; review-saveload-xfeature-wholediff.md)
DISP saveload-xfeature-wd-m2 park P4 (deferred-minor from rw#97 whole-diff; review-saveload-xfeature-wholediff.md)
DISP saveload-xfeature-wd-n1 park P4 (deferred-minor from rw#97 whole-diff; review-saveload-xfeature-wholediff.md)
DISP saveload-whole-diff-p4p5-s1-m1 park after v0 (M-1 (SL-E19, P5): a failed Mint-time save, then Close, then "Close without saving" ends the item; FOLLOWUPS saveload-whole-diff-p4p5-s1-m1)
DISP saveload-whole-diff-p4p5-s1-m2 park after v0 (M-2 (SL-10, P4): reaching Restore again from the start screen (as T8c_RESTORE directs) calls `restore::open()`, which resets the step to 2 or 1 (restore/mod.rs); FOLLOWUPS saveload-whole-diff-p4p5-s1-m2)
DISP saveload-whole-diff-p4p5-s2-m4 park after v0 (M-4 `model.rs:966` A7 `!setup ||` removed (`begin_minted` would start a plain Create-draft save from every redraw, bypassing the 2 s autosave wait) survives view and GUI; FOLLOWUPS saveload-whole-diff-p4p5-s2-m4)
DISP saveload-whole-diff-p4p5-s2-m7 park after v0 (M-7 `model.rs:1002-1003` `card_held` without `last_error.is_none()` (G11) and without `shape == SetupCreate` (A6) survive; FOLLOWUPS saveload-whole-diff-p4p5-s2-m7)
DISP saveload-whole-diff-p4p5-s2-m9 park after v0 (M-9 `file.rs:716` `KNOWN_KINDS` without `KIND_KIT_NOTES` survives; FOLLOWUPS saveload-whole-diff-p4p5-s2-m9)
DISP saveload-whole-diff-p4p5-s2-m10 park after v0 (M-10 `items.rs:193` the `"Finished setup"` fallback name survives (a setup without a name record); FOLLOWUPS saveload-whole-diff-p4p5-s2-m10)
DISP saveload-whole-diff-p4p5-s2-m11 park after v0 (M-11 `draft.rs:83` `self.interrupted = None;` in `set_inputs` survives; FOLLOWUPS saveload-whole-diff-p4p5-s2-m11)
DISP saveload-arch-p4p5-fold2-autosave-back-to-failed park after v0 (an autosave whose write failed is not tried again when a later change returns the input to the failed bytes; mutant model.rs:941:42 survives on it; FOLLOWUPS saveload-arch-p4p5-fold2-autosave-back-to-failed)
DISP saveload-whole-diff-p4p5-s2-n2 park after v0 (N-2 `PLAN_gui_save_load_v0-coverage.tsv` is paragraph-grained with the sentence cut at 40 characters: SL-10 (3 rows) and SL-11 (4 rows) each have a row per paragraph; FOLLOWUPS saveload-whole-diff-p4p5-s2-n2)
DISP saveload-rereview-p4p5-fold2-m1 park after v0 (a second failure of SL-E32's retry Save shows T8b, not the failure text, on the other screen; FOLLOWUPS saveload-rereview-p4p5-fold2-m1)
DISP saveload-rereview-p4p5-fold2-m2 park saveload-errata-fold (two spec sentences still say the file holds the current Mint's kit notes; FOLLOWUPS saveload-rereview-p4p5-fold2-m2)
DISP saveload-rereview-p4p5-fold2-n1 park saveload-errata-fold (format.rs:66 doc comment; no mirror row for SL-E32 Save; FOLLOWUPS saveload-rereview-p4p5-fold2-n1)

## Spec to row coverage

`design/PLAN_gui_save_load_v0-coverage.tsv`: one line per normative unit of SL-2 to SL-13 and SL-16 (a
paragraph, a bullet, a numbered item or a table row), `section<TAB>quote<TAB>row[,row...]`; the quote
occurs in that unit (whitespace folded). A row is an index row, a `SL-E<n>` erratum, `existing:<fn>`, or
`NOT:<owner>`. Further lines map every SL-17 test (section `SL-17`, the quote is the test's name, the row
is `existing:<fn>` or an index row) and every SL-18 item (section `SL-18`, the quote is the slug, the row is
`ITEM:<slug>`; the checker requires a CLOSE or DISP line for that slug). The checker requires every
unit to have a line, every line to match a unit, and every index row to be used by some line.

## SL-18 build impact, to steps

| # | Slug | Step that closes it |
|---|---|---|
| 1 | saveload-spec-ui-pointer | P1d: EDIT SL-18-1 |
| 2 | saveload-errata-fold | P1d (and P2, P4, P5 clauses): ERRATA lines |
| 3 | saveload-crates | P1a (P7 adds zxcvbn): CRATE lines |
| 4 | saveload-kdf-benchmark | P1d: BENCH and KDF_FROZEN lines; the freeze is P1d's last commit |
| 5 | saveload-fuzz-target | P1d: `fuzz/fuzz_targets/save_body.rs` exists; root manifest excludes `fuzz` |
| 6 | saveload-draft-schema | P1b (Create), P4 (Restore): D-5, D-6, D-10 |
| 7 | saveload-residual-writes | P1d (SPEC_ui sentence, D-14) and P1c row `slp1_residual_writes_named` |
| 8 | saveload-secret-hardening | parked to A5b (DISP) |
| 9 | saveload-wording-review | parked to the wording review (DISP) |

## Quoted spec sentences the plan relies on (machine-read)

QUOTE SL-D3 A save file is exactly 4,194,336 bytes, the same for every v0 file:
QUOTE SL-D6 Any other result (a wrong password, a damaged file, a file of the wrong size, a file this format did not write) is one failure, shown with one text
QUOTE SL-D8 Phase 1 opens the file's first Create draft item directly
QUOTE SL-D9 Closing Refugium asks the close question when work would be lost:
QUOTE SL-D10 Each text is shown where the action was taken: in the dialog's message line while a dialog is open, else as the save line
QUOTE SL-D2 UTF-8 JSON whose schema the plan fixes, with a schema number
QUOTE SL-D12 Records after an item record belong to that item, up to the next item record.
QUOTE SL-E28 A failed Delete's texts ask for a Delete, not a save (SL-E28):
QUOTE SL-E29 begins `OneDrive - ` or `OneDrive-` (SL-E29), or is `Google Drive`
QUOTE SL-E30 zxcvbn 3.1.1's score (its first 100 characters) is below 3 (SL-E30)
QUOTE SL-E31 or a Mint again that gives the same card (SL-E31) writes nothing.
QUOTE SL-E32 save line reads T8b (while a failed Close's text shows, that text, SL-E32)

## The gate: `scripts/plan-saveload-gate.sh`

`FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh <mode>`; needs `nix develop .#` for the
mr-gui tests (inside it the devShell's cargo stays first; outside it `$HOME/.cargo/bin` goes first).

| Mode | Runs |
|---|---|
| `static` | the checker; the spec gate and its `--self-test`, both read at `SL_BASE_REV`; red proofs of the checker (each broken copy must fail) |
| `build` | `cargo nextest list` counts for every FILTER, CHANGE; RED on a tree without the tests |
| `red <G>` | the group's rows run, each FILTER line prints `<n> rows run, all fail` |
| `green-group <G>` | the group's rows pass; the CHANGE tests of groups up to G; the checker `--after <G>`; P1d also runs the four older spec gates |
| `green` | static, build, every group, then the full CI list recorded once: fmt, nextest `--workspace --all-targets -j 8`, doc tests, clippy and clippy for `x86_64-pc-windows-gnu`, deny self-test, codec-check and its self-test, unwrap-deny, run-decision-test, code-docs-check; fails while `KDF_FROZEN pending` |

**Each phase's build gate is full CI plus the mutation gate on the final head** (`RULES.md` Builds and
tests). The script is the plan's gate; it replaces neither.

**What the gate does not cover:** that a row's expected output is what the spec means beyond the QUOTE
lines and the spec gate's TRACE sentences; wording (SL-19 goes to the wording review); layout, focus order
and spoken text on screen; the `fuzz/` crate's compile (it needs nightly and the network; CI does not build
it); the xvfb, regtest and Windows jobs (CI on the head, `gh workflow run ci.yml --ref <branch>`); the
mutation gate and planted-mutant runs (the build report lists them); zxcvbn scores (D-11, found at P7); the
reference-machine benchmark itself (its numbers are in the KDF_FROZEN line); the toolkit manual and mnemonic-refugium (untouched); that a
RED row would also fail for the wrong implementation named in its "Catches" cell (the phase review reads those).

## Defects found at plan time (author's list, to the controller)

- The spec's errata cite `@origin/main`, and its other cites name repository files by path. Edits made
  by P1d (and S5, Preset and S6) shift those lines, so the unpinned spec gate goes red once any cited file
  changes. `scripts/spec-saveload-gate.sh` gains an optional `SL_BASE_REV` that reads those cites at one
  revision; the plan gate sets it to the sha this plan was written at. The spec itself is unchanged.
- SL-18 item 4 and three phase-3 and phase-5 points were undecided; ruled in design/agent-reports/architect-saveload-plan-stops.md (SL-E16, SL-E17, D-15 to D-18).
