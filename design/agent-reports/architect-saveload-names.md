architect saveload-names: 2 answered; 0 prior rulings changed

Question file: coordinator/briefs/architect-q-saveload-names.md. Worktree /scratch/cache/build-saveload-p1
at b6db42f (a report-only commit on top of 74b3ff8). Nothing in it was changed except this report. Scratch
work: /scratch/cache/arch-names/ (copy/ = the stub build, gitcopy/ = a `git clone --shared` for the gate,
tools/ = the deliverable).

## Q1. The Names addendum for P1b, P1c and P1d

**Answer.** The full text is /scratch/cache/arch-names/tools/addendum.md (83 lines, inserted by Q2's
script). In short:
- **Draft** (`create/draft.rs`): `to_draft(&self) -> Vec<u8>`,
  `#[must_use] from_draft(&mut self, &[u8]) -> bool`, `has_input(&self) -> bool`.
- **Texts**: `T1`..`T10`, `T12`, `T14`, `T15`, `T16` and `T6B` (T8b and T8c will be `T8B`/`T8C`).
  The close question keeps using `create::CLOSE_QUESTION` by name.
- **`saveload::model`**:
  - `SaveLine {Nothing, NotSaved, On, Failed, Changed}` with `text()`.
  - `SaveDialog` (fields, gating, `press_save -> Option<CreateJob>`, `finish(.., &mut SaveSession) -> bool`)
    and `CreateJob::run -> Result<OpenFile, CreateError>`.
  - `OpenDialog` (fields, gating, `press_open -> Option<OpenJob>`,
    `finish(.., &mut CreateModel, &mut SaveSession) -> bool`) and `OpenJob::run`.
  - `SaveSession` (`new`, `is_open`, `save_line(&mut, has_input)`, `is_due(&[u8])`,
    `begin_save -> Option<SaveJob>`, `finish_save(SaveDone)`, `close`, `press_open -> Option<OpenDialog>`,
    `open_refusal`, `leave_start`), plus `SaveJob::run -> SaveDone`.
  - `close_question(&CreateModel, &SaveSession) -> Option<&'static str>`.
- **SaveServices**: P1a's struct, passed by reference.
- **mr-gui**:
  - `CreateHandle::set_services(&self, SaveServices)`.
  - Slint global `SaveLoadBridge.running`.
  - Element ids `header-save`, `kit-notes-save`, `save-button`, `open-button`.
  - `tests/common::press_id`.
- **P1d**: no new item. Frozen-values reads the plan line, and the benchmark unlocks through
  `OpenFile::open`.

**Why.**
- I checked each of the 31 P1b rows' Expected/Catches cells (PLAN Rows, P1b table) against these items, and
  each one can be written with them.
- **Content-based autosave.** A save is due when the current `to_draft()` differs from the last draft a save
  wrote. Three rows then follow without extra state: "a change while a save runs is due again", "a failed
  write leaves it due" and "a successful write clears it" (slp1_autosave_due_rules). The timer stays in
  mr-gui (Names L62-L64).
- **Moving the `OpenFile` into the job.** `SaveJob` takes the `OpenFile` (file.rs:493 `save(&mut self, ..)`)
  so the save runs off the event loop without a Mutex on the UI thread.
- **Synchronous checks.** `OpenDialog::press_open` runs SL-5 checks 1 and 2 (`len`, then a lock probe it
  drops) before it shows T12. The reason is the row slp1_t11_before_kdf: "Check order of Open is T10, then
  T11, then T12". `SaveDialog::press_save` likewise runs SL-4 checks 1 to 3 at once, and the lock waits
  until after T7, as SL-4 step 4 says (SPEC L216).
- **`from_draft` returns `bool`.** This follows the model's style (`open_step -> bool`, mod.rs:2639). Bytes
  that are not UTF-8 or not JSON are a T14 outcome, not T13. D-8's T13 covers only a body that does not parse
  (PLAN D-8), and D-6 makes everything inside the draft T14.
- **`set_services` on `CreateHandle`.** This follows `set_api`/`set_clock` (create_round.rs:84-93). Tests
  already reach `installed.create` (create_round_behaviour.rs:2885-2894).
- **Element ids.** Every Save button gets an id because once the header Save exists, two or three buttons
  share the accessible name "Save" (create.slint:2478 plus SL-4). The `find_by_element_id` "Component::id"
  form is in i-slint-backend-testing 1.18.1 search_api.rs:441-460.
- **Machine checks:**
  - Every refugium-view signature was built as a stub in the scratch copy:
    `cargo check --locked -p refugium-view --tests` (Finished, 0 errors) and `cargo clippy -p refugium-view
    --lib` (no warnings). A probe test pins each signature by function-pointer type and asserts
    `Send` for `CreateJob`, `OpenJob`, `SaveJob`, `SaveDone` and `OpenFile` with their real fields.
  - The mr-gui stubs (`set_services`, the `SaveLoadBridge` global re-exported from app.slint, `press_id`)
    pass `nix develop .# -c cargo check --locked -p mr-gui --test names_probe` (EXIT 0).
  - Element ids resolve at run time: a probe test (`cargo test -p mr-gui --test names_probe`, under nix) found `StartScreen::col` once (`PROBE StartScreen::col=1`, 1 passed). The id of an element inside an `if` (`AppWindow::narrow-footer`, which is not shown at this size) gave 0, so `press_id` can only find an id while its element is shown.
  - The 34 `CreateModel` fields equal D-5's table: a diff of the struct against the table differs only by
    the prose words `fall_back` and `step`.

**Rulings inside the names.** None of these is holder-visible wording, so none needs Brian.
1. **Scope of D-2.** "Names" covers every item a row, a RED stub or a later group calls. Private and
   `pub(crate)` wiring that no row calls is the implementer's (memory `slim-plans-default`). Without this,
   every helper would be a STOP.
2. **`SaveServices` default.** `create_round::install` starts with `SaveServices::production()`, as it
   starts with `RealApi`, and tests replace it. This replaces "the production one is built in `main`"
   (PLAN L58). The reason is that both install paths (child.rs:176 and screenshot.rs:257) would otherwise
   need the call, and a missed call would leave header Save dead with no failing test.
3. **Path values in the texts.** The `<path>` in T10, T17, T18 and T19 is the resolved path, so a relative
   name shows as the home-relative path that was used. The `<file name>` is the `file_name()` only (SL-4 T2).
4. **Draft bytes.** The draft is `Value::to_string().into_bytes()`. `Display` cannot fail, so there is no
   `unwrap` in a crate that denies it (refugium-view Cargo.toml `[lints.clippy]`).

**What changes.** The plan only, by Q2's script: one sub-section in "Names" and one replaced line. A fold is
needed: the coordinator applies the script, commits it, and re-dispatches P1b from RED.

## Q2. The plan edit and the gate

**Answer.** The deliverable is /scratch/cache/arch-names/tools/apply.py, run as
`python3 apply.py <repo root> /scratch/cache/arch-names/tools/addendum.md [--check]`. It makes two edits:
- It replaces one exact whole line: PLAN L58 becomes
  "setter on the bridge (`CreateHandle::set_services`); `create_round::install` starts with the production
  one (`SaveServices::production()`), as it starts with `RealApi`."
- It inserts the addendum as `### Names for P1b, P1c and P1d (architect-saveload-names)` immediately before
  the one line `## Rebase over S5, S6 and Preset`, so the addendum ends the Names section.

Both anchors must occur exactly once. If the addendum heading is already present, the script refuses and
writes nothing.

**Gate, run in /scratch/cache/arch-names/gitcopy (a clone at b6db42f).**
- Before the edit: `RESULT: 0 failure(s)`.
- The dry run (`--check`) and the apply printed:
```
edit design/PLAN_gui_save_load_v0.md:58 SaveServices line
insert design/PLAN_gui_save_load_v0.md:66-148 addendum (83 lines)
check ok (nothing written)
```
- After the apply, `SL_BASE_REV=9565dc06a13cf1f9da5b21ab5122ffc4d93305b1 FOLLOWUPS=design/FOLLOWUPS.md
  python3 scripts/plan-saveload-check.py --after P1a`:
```
ok   index: 119 rows (52 TRACE), phases and binaries agree
ok   FILTER lines cover the 119 rows
ok   CHANGE lines equal SL-17's table (6)
ok   coverage: 114 units, every one mapped
ok   FOLLOWUPS: 60 entries dispositioned, 9 closing lines
ok   ERRATA: 19 errata, 13 GONE, 6 EDIT
ok   7 QUOTE lines, SLOTS recomputed, 2 VECTOR lines well formed
ok   post-state checks after P1a
RESULT: 0 failure(s)
```
- A second `--check` after the apply refuses as intended (`ANCHOR FAILURES: 2 (nothing written)`).
- The addendum has no `| \`slp...\` | view |` lines, so the row-index parser (check.py:125) cannot read it
  as an index.

**What the gate does not cover.** Whether the names fit the rows' meaning: that is Q1's row-by-row check,
plus the stub compile above.

## Must-decides on holder-visible text

None. Every text the names carry is a T-constant in the spec's words (SL-19). No new wording was invented.

## Other findings (not blocking P1b)

- **Minor, proposed FOLLOWUPS entry `saveload-windows-home`, owner P1b.**
  - `ConfigEnv` holds `HOME` but not `USERPROFILE` (scan_record.rs:568-586). On Windows, a relative "Save to"
    name and the start path have no home directory to use.
  - Proposed result: the start folder stays `%APPDATA%\Refugium` (config_dir), and a relative name resolves
    against the process's current folder.
  - The fix touches `ConfigEnv`, which the scan record shares. That is the coordinator's to file.
    It is not a wrong card, binding or address.

Essential files:
- /scratch/cache/arch-names/tools/addendum.md:1-83
- /scratch/cache/arch-names/tools/apply.py:1-36
- /scratch/cache/build-saveload-p1/design/PLAN_gui_save_load_v0.md:45-64,124-161,226-266
- /scratch/cache/build-saveload-p1/design/SPEC_gui_save_load_v0.md:148-317
- /scratch/cache/build-saveload-p1/crates/refugium-view/src/saveload/file.rs:150-260,400-566
- /scratch/cache/build-saveload-p1/crates/mr-gui/src/create_round.rs:78-130,465-500

Counts: 0 Critical, 0 Important, 1 Minor, 0 Nit; 2 answered, 0 prior rulings changed.
