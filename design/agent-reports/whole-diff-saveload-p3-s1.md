**⚠ 4 Important (I-1 to I-4): P3 can overwrite a saved item with an empty Create, delete an item the holder did not press, and drop an edit at Close; the SL-E24 button vanishes in about 1 s.**

# Whole-diff review s1: save/load v0 P3 (design and threat, executed probes)

Reviewer: Opus, effort high. Diff f9019619..8e0286a (branch build/saveload-p3, draft PR #98).
Probes run in a detached copy /scratch/cache/whole-diff-saveload-p3-s1/wt at 8e0286a.

## Findings (appended as found)

Scope note: f9019619..8e0286a also carries rw#97's cross-feature fix (6b14f7d, 227c8ef: write_tmp's
`remove_left_over`, `is_open_save_file`, T17b, T29, the create_round.rs/balance_round.rs export guards), which
is not in main yet and was reviewed in review-saveload-xfeature-fix.md. I read it for regressions only; the P3
code under review is 34b9b5e..99cf305 plus the docs to 8e0286a.

### Probe log (model level, refugium-view, appended to my copy of tests/save_file.rs)
- `probe_s1_cws_during_autosave`: failed Close (write fails), write recovers, autosave job starts, then
  `close_without_saving`, then the job's `finish_save`: `item_open after = true`, `is_due(fresh) = true`; the next
  autosave writes Create's fresh empty draft into the old item: `item0 == edited false == fresh true`. See I-1.
- `probe_s1_tz` under TZ unset (this box, -7 h), America/New_York, Asia/Kolkata, Australia/Lord_Howe, "",
  "garbage!!", ":/nonexistent", a POSIX rule string: offsets correct at a winter and a summer instant (NY
  -18000/-14400, Lord Howe 39600/37800 half-hour DST, Kolkata 19800); bad TZ strings fall back to /etc/localtime
  or UTC with no panic. A TZif file with a 25 h offset panics: "No such local time" at chrono
  offset/local/mod.rs:193. See M-2.

### Probe log (mr-gui, appended to my copy of tests/save_load_behaviour.rs; run inside `nix develop .# -c`)
- `probe_s1_cws_button_lasts`: write fails, Close: button 1; 1.5 s later with no input: 0; 6.5 s: 0. See I-2.
- `probe_s1_cws_during_autosave`: after a failed Close the write recovers (400 ms slow); the 1 s autosave timer
  starts a job; the bridge still shows `running=true close_failed=true button=1`; pressing the button goes to
  Start; after the job and 2 s: `items 1 ; item0 draft == fresh true ; == before false`. See I-1.
- `probe_s1_delete_question_moves` (A, B, C drafts; 400 ms writes): Delete A, confirm; while it runs press B's
  Delete: `asked B=true C=false`; after A's job: `asked B=false C=true`; confirm: `left in file: ["B, ..."]`. See I-3.
- `probe_s1_edit_during_close_save` (400 ms writes): rename Ann1, Close, rename Ann2 while the Close's save runs:
  route Start, `file holds Ann1=true Ann2=false`, no question asked. See I-4.
- `probe_s1_go_back_during_delete`: Go back while a Delete runs: `list_open=false file_open=false`, then after the
  job `list_open=true file_open=true lock_held=true`. See M-1.

## Important

### I-1. "Close without saving" pressed while an autosave runs writes an empty Create over the saved item

- Where: crates/refugium-view/src/saveload/model.rs:857 (`close_without_saving` ends the item with no check),
  crates/mr-gui/src/save_load.rs:336-341 (`autosave` starts the job and never refreshes the bridge), and
  model.rs:670 (`finish_save` Ok sets `self.item = Some(id)` and `last_written = draft` unconditionally).
- Failure (probed in the gui, `probe_s1_cws_during_autosave`; model `probe_s1_cws_during_autosave`):
  1. Close's save fails, so the button shows.
  2. The holder edits, or (today, see I-2) waits 1 s; the autosave timer starts a Save job. `start` clears
     `close_failed`, but `autosave()` never calls `refresh`, so the bridge still draws the button
     (`running=true close_failed=true button=1`).
  3. The holder presses it. `end_item` makes Create fresh, sets `item = None` and goes to the start screen.
  4. The job ends. `finish_save` sets `item = Some(old id)` and `last_written` to the old draft again.
  5. The fresh Create differs from that, so the next autosave saves `Action::Save(old id)` with the empty draft.
  Observed: `items 1 ; item0 draft == fresh true ; == before false`. The holder's saved work for that item is
  replaced by an empty Create, and nothing tells them. This is the SL-E24 button working against SL-E24's own
  promise ("the file is not written").
- Fix wording (both parts; run below):
  - model.rs `close_without_saving`: first line `if !self.close_failed || self.running { return; }`.
  - save_load.rs `autosave`: `if due && start_save(&app, &c) { refresh(&app, &c); }` with the comment
    "The bridge drops "Close without saving" as the save starts (SL-E24)". The `due` part belongs to I-2.
- RED row (my copy, tests/save_load_behaviour.rs `s1_red_cws_not_during_autosave`):
  1. `saved_window`, write fails, rename Ann1, Close, settle.
  2. Write recovers, 400 ms writes, `rename(&app, "Ann1b")`, advance 1100 ms.
  3. If the button is drawn, press it; settle; advance 2000 ms.
  4. `assert_ne!(items[0].records[0].data, CreateModel::new().to_draft(), "the saved item was overwritten by a fresh Create")`.

### I-2. With a write that fails every time, "Close without saving" vanishes about 1 s after the failed Close, untouched

- Where: crates/mr-gui/src/save_load.rs:307. `after_refresh` arms the autosave whenever
  `is_due(&draft)`; after a failed save the draft stays due, so the timer re-arms on every refresh. A timer armed
  by the edit before Close also stays armed and fires after Close fails. `autosave` (L340) then starts a job, and
  the job's `start` (model.rs `start`, `self.close_failed = false`) clears the button. The pre-P3 1 s retry
  without a change contradicts §SL-7 L310 ("With an open file, autosave tries again at the next change and at the
  next Save"). P3 makes it hurt: §SL-9 L367-368 says any later save takes the button away, so it lasts about 1 s.
- Failure (probed, `probe_s1_cws_button_lasts`): on the read-only folder or T21 case that SL-E24 exists for,
  Close shows T17 and the button: `button 1`; 1.5 s later with no input: `0`; at 6.5 s: `0`. The holder sees a
  button that disappears before they can read the text. They are then back where SL-E24 started: Close never ends
  the item, and the only escape is to close the window. The button comes back only after another Close, and then
  only for 1 s.
- Fix wording (run below; four parts):
  1. model.rs `SaveSession`: a field `tried: Option<Vec<u8>>` with the doc "The draft of the last save that
     failed: autosave tries again only at the next change (SL-7)". Set it to `None` in `new`, `install`,
     `end_item` and the non-Delete Ok branch of `finish_save`. Set it to `Some(draft)` in `finish_save`'s
     non-Delete failure branch (`self.last_error = Some(failure); self.tried = Some(draft);`).
  2. A new method, with the doc "Whether the autosave should save `draft`: it is due and is not the draft whose
     save last failed (SL-7: autosave tries again at the next change)":
     `pub fn autosave_due(&self, draft: &[u8]) -> bool { self.is_due(draft) && self.tried.as_deref() != Some(draft) }`
  3. save_load.rs:307: `if ctl.save.session.autosave_due(&draft) && !ctl.save.saving && !ctl.save.timer.running() {`.
  4. save_load.rs `autosave`: before `start_save`, `let due = { let ctl = c.borrow(); ctl.save.session.autosave_due(&ctl.model.to_draft()) };`
     with the comment "A timer armed before a failed save does not retry the same draft (SL-7)". Then
     `if due && start_save(&app, &c) { refresh(&app, &c); }`. Without this part the timer armed by the edit
     before Close still clears the button: my first GREEN run, with only part 3, failed this row.
  Header Save keeps `begin_save` unchanged, so it still retries at once (SL-7 "and at the next Save").
- RED row `s1_red_cws_button_stays_without_change`:
  1. Write fails, rename Ann1, Close, settle.
  2. `mock_elapsed_time(5000 ms)`, settle.
  3. `assert_eq!(handles(&app, "StartFlowHeader::close-without-saving").len(), 1, "the button went with no change")`.

### I-3. The Delete question is index-based: a row pressed during a running Delete moves, and Delete removes another item

- Where: crates/refugium-view/src/saveload/model.rs:791 (`delete_question(index)` reads the current list by
  index), crates/mr-gui/src/save_load.rs:196-206 (`on_list_delete` stores `delete_row` while a job runs), and
  save_load.rs:291 (`refresh` recomputes the question from `delete_row` against the list the finished job
  rebuilt). `delete_item` refuses while running (model.rs:799), but the stale index survives that refusal.
- Failure (probed, `probe_s1_delete_question_moves`, rows A, B, C, 400 ms writes):
  1. The holder deletes A and confirms.
  2. While that runs, they press B's Delete, and T22 names B (`asked B=true C=false`).
  3. A's job ends and the list becomes [B, C]. Index 1 is now C, so the open question silently changes to name
     C (`asked B=false C=true`).
  4. The holder, who pressed B and may not re-read the modal, confirms. `left in file: ["B, ..."]`: C is gone.
  This deletes the wrong item. C may be a draft whose card was never minted or exported, and Delete has no undo.
- Fix wording (run below): model.rs `delete_question`: first line `if self.running { return None; }`. On a
  running job `on_list_delete` then stores nothing and no question opens. (An alternative that keeps the press:
  store the row's `id` in `delete_row` and look the row up by id. That is a design choice; the guard is the
  smaller one and the one I ran.)
- RED row `s1_red_delete_question_not_moved`:
  1. Delete A, confirm, press row 1's Delete, settle.
  2. `assert!(!has_label(&app, &texts::fill(texts::T22, &[("name", "C, started 2026-11-09")])), "the question now names C, a row the holder did not press")`.

### I-4. An edit made while Close's save runs is dropped with no question

- Where: crates/refugium-view/src/saveload/model.rs:839-847. `finish_close` calls `end_item` whenever the
  write succeeded, without checking that Create still equals the draft it wrote. Create stays editable while the
  Close's job runs: the route stays on the Create screen, and nothing disables input there.
  crates/mr-gui/src/save_load.rs:630-633 then switches to Start.
- Failure (probed, `probe_s1_edit_during_close_save`, 400 ms writes):
  1. The holder renames to Ann1, presses Close, and renames to Ann2 while the save runs.
  2. Close ends the item: route Start, `file holds Ann1=true Ann2=false`, no question.
  §SL-9 L361 says "Close writes any due save, ends the open item". The Ann2 change was due when the item ended,
  and was neither written nor asked about. That is silent loss of the holder's work. It is the same class SL-E24
  takes care to make explicit ("the changes since the last save are dropped", only by the holder's own press).
- Fix wording (run below):
  - model.rs `finish_close`: replace the `if wrote {...} else {...} wrote` tail with
    `if !wrote { self.close_failed = self.file.is_some(); return false; } if self.is_due(&create.to_draft()) { return false; } self.end_item(create); true`.
    Give the middle test the comment "Create changed while the save ran: the caller runs Close again."
  - save_load.rs `JobDone::Close` arm, after `ctl.save.saving = false;`:
    `ctl.save.closing_item = !closed && !ctl.save.session.close_failed() && ctl.save.session.is_open();`
    with the comment "Create changed while the Close's save ran: Close goes on with the newer draft." The
    existing `again` branch in `jobs_ended` then re-runs `close_item`.
  - Update `finish_close`'s doc to say `false` also when Create changed while the save ran.
- RED row `s1_red_close_keeps_edit_during_save`:
  1. 400 ms writes, rename Ann1, Close, rename Ann2, settle, writes at 0 ms, settle.
  2. `assert_eq!(route(&app), Route::Start)`.
  3. `assert!(String::from_utf8_lossy(&items_in(&dir,&path)[0].records[0].data).contains("Ann2"), "the change made during the Close's save was dropped")`.

## Minor

- M-1. model.rs:812 `list_go_back` closes the file while a Delete's job holds it: the list hides, then the job's
  `finish_save` re-installs the file and the list comes back with the lock held (probed `probe_s1_go_back_during_delete`:
  `list_open=false file_open=false`, then `list_open=true file_open=true lock_held=true`). Fails closed (no item lost,
  the holder sees the list again). Conditions: (1) a Delete write slow enough to press during it; (2) Go back pressed in
  that window. Fix run below: `list_go_back` first line `if self.running { return; }` (RED row `s1_red_go_back_waits_for_delete`).
- M-2. file.rs:161-166 `SystemClock::utc_offset_secs` calls `chrono::Local.timestamp_opt`. chrono 0.4.45 panics
  ("No such local time", chrono offset/local/mod.rs:193) when TZ or /etc/localtime names a TZif file with a UT offset
  of 24 h or more (probed with a hand-made TZif, utoff 90000, `/scratch/cache/whole-diff-saveload-p3-s1/tz/bad25h`).
  RFC 8536 §3.2 calls such an offset valid ("SHOULD be in the range [-89999, 93599]"). It is reached on the UI thread
  from `items::rows` (the list) and on the worker from `name_to_write` (the job dies, `saving` stays true, no later
  save starts). Grade question for the coordinator: this does not fail closed (a crash), so the likelihood test does not
  strictly make it Minor. I grade it Minor because no tzdata zone has such an offset (zic output never does), so it
  needs (1) a hand-made zone file (2) installed as the system or TZ zone, by the holder or the machine's admin. Fix idea
  (not run): wrap the call in `std::panic::catch_unwind` and fall back to 0, or compute the offset from
  `chrono::Local::now()`'s fixed offset only for the current instant.

## Nit

- N-1. items.rs:42 `local_date` takes `[..10]` of a `%Y-%m-%d` string: a started time past year 9999 gives
  "+11476-08-" (probed `probe_s1_tz`, at=300_000_000_000). Only a clock set beyond 9999 reaches it.
- N-2. model.rs:729-731: the T20 a Delete left on the start screen (`list_message`) is not cleared when "Open saved
  work" opens the Open dialog (no file branch), so it stays beneath the dialog and after a Cancel (read, not probed).
- N-3. With the I-3 guard, a Delete pressed while another Delete runs does nothing and says nothing; the Delete
  buttons could be drawn disabled while `running` (no product text needed).
- N-4. model.rs:729-742 `press_open` with a file open, no item, no input, while a save job holds the file
  (`self.file` is None): no list, no refusal, nothing shown (read, not probed; needs a job running at the press).

## Not proven (not graded)

- The item list (SlItemList) has no ScrollView. With many items, Go back could fall below a real 900 px window. The
  testing backend's window grew to fit 60 rows (probe_s1_long_list_reach), so I could not show it.

## Fix texts run (RED then GREEN, my copy at 8e0286a)

The whole fix for I-1 to I-4 and M-1 is one patch:
- `/scratch/cache/whole-diff-saveload-p3-s1/fix.patch` (model.rs +34/-6, save_load.rs +16/-1). The text in each
  finding above is that patch.
- The RED rows are five `s1_red_*` tests appended to my copy of crates/mr-gui/tests/save_load_behaviour.rs
  (L1381-1472). Those tests are not in the target.

Command (both runs, as printed):

    cd /scratch/cache/whole-diff-saveload-p3-s1/wt && CARGO_TARGET_DIR=/scratch/cache/whole-diff-saveload-p3-s1/target-gui nix develop .# -c cargo nextest run --locked -p mr-gui --test save_load_behaviour -E 'test(/^s1_red_/)' --no-fail-fast -j 8

RED, on the unfixed tree (red-gui2.log): `5 tests run: 0 passed, 5 failed, 29 skipped`. The failures:
- `s1_red_cws_not_during_autosave`: "the saved item was overwritten by a fresh Create"
- `s1_red_cws_button_stays_without_change`: "the button went with no change", `left: 0 right: 1`
- `s1_red_delete_question_not_moved`: "the question now names C, a row the holder did not press"
- `s1_red_close_keeps_edit_during_save`: "the change made during the Close's save was dropped"
- `s1_red_go_back_waits_for_delete`: "the list went while the Delete ran"

GREEN, with fix.patch applied, whole save_load_behaviour suite (green-gui3.log, same command without `-E`):
`34 tests run: 33 passed, 1 failed`.
- All 5 `s1_red_*` rows pass, as do all 23 builder tests in the file (slp1/slp3 and the rest).
- The one failure is my probe `probe_s1_delete_question_moves`. It presses `SlDeleteQuestion::delete-confirm`,
  which the I-3 guard rightly no longer opens. It is not a row.

refugium-view `save_file` with the same model.rs: 105/105 pass (green-view.log).

Clippy with the patch: `cargo clippy --locked -p refugium-view -p mr-gui --all-targets -- -D warnings` (in `nix develop .#`): rc=0, no warnings (clippy.log).

## Verified OK (executed or traced)

- (a) Delete:
  - It removes only the chosen id; the other items' records are untouched (builder rows plus my A/B/C probe
    before the race).
  - A failed Delete keeps the row, with its failure above the rows (SL-E24a 2).
  - T20 on Delete closes the list and shows T20 on the start screen.
  - `delete_item` refuses while a save runs. Only the question was stale (I-3).
- (b) Close:
  - Close with nothing due ends at once.
  - A failed Close keeps the item and shows the button.
  - The button ends the item without writing, when no job runs.
  - T28 is asked before ending an unsaved Minted card (MINT_PAGE settled; not re-reviewed).
- (c) List:
  - `local_time` uses the offset at the instant itself, so DST is right on each side of the change: New York
    -18000/-14400, Lord Howe 39600/37800 (half-hour DST), Kolkata 19800.
  - A pre-P3 item with no name gets a name from its saved-at local date (ruled E1 #8).
  - SL-E24a: a one-item file opened from "Open saved work" with a file open shows a one-row list.
  - T8 (no file, Create has input) vs T8c (file open, item open or Create has input) follow the branches in
    `press_open`.
- (d) chrono:
  - It is 0.4.45 with the `clock` feature.
  - It reads `TZ` (re-checked about once a second), /etc/localtime and /usr/share/zoneinfo, with
    iana-time-zone as a fallback.
  - An empty, garbage or missing-file `TZ` falls back with no panic. A POSIX rule string works.
  - Only a TZif with an offset of 24 h or more panics (M-2).
  - The SystemClock overflow guards (`i64::try_from`, `.single()`) make an out-of-range instant read as offset 0,
    not a panic.
- Funds path: no change to keys, descriptors, addresses or signing. Save, Add and Delete write only the open or
  chosen id. Two paths break that: I-1 (wrong item content) and I-3 (wrong item deleted).
- rw#97 content (read for regressions only): no regression seen from the P3 changes.

## Not reported (settled)

MINT_PAGE, the filed FOLLOWUPS items, secret-handling (none found in this diff).

## Round

First round of this slice; no previous fix commit (0 of the C/I/M/N below come from one).

0 C / 4 I / 2 M / 4 N
