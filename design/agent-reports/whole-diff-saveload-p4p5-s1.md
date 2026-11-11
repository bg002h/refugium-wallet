**⚠ 4 Important: a failed finishing save cannot be retried (I-1); a re-Mint writes undeletable duplicate setups (I-2); T24's Save on Restore's screen saves the wrong work (I-3); a failed Close on the other screen hides its failure behind T8b (I-4).**

# Whole-diff review s1: rw#102 save/load v0 P4 + P5 (design, advice lens, data loss)

Target: /scratch/cache/build-saveload-p4p5/wt, head 2920b3e9c025e7813715bfabc756533289b7e0eb, diff a436be7e..2920b3e9.
Probes in /scratch/cache/whole-diff-saveload-p4p5-s1/wt (detached at the head), own CARGO_TARGET_DIR. Probe test
bodies are quoted below; their outputs are in /scratch/cache/whole-diff-saveload-p4p5-s1/probe-*.txt.
Not a re-review (first whole-diff round for P4+P5).


## Findings

### I-1 After a failed finishing save (Restore at Watching), "save again" does nothing (SL-7, P4)

`crates/refugium-view/src/saveload/model.rs:924-934` (`begin_save_with`) with `:939-949` (`begin_finish`) and
`:1078-1079` (`finish_save` sets `tried`). When the save that turns the open Restore draft into a finished setup
fails, `tried` holds its bytes, so `begin_finish` refuses it; `pending` has nothing due (the draft bytes equal
`last_written`), so the header Save (mr-gui `header_save` -> `start_save` -> `begin_save_with`, then
`after_refresh` -> `start_finish` -> `begin_finish`) starts no job. The save line keeps the failure text. With
T17b it reads "Not saved: something is in the way at <path>. Move or rename it, then save again.": the holder
moves the entry and presses Save, and nothing happens, again and again. SL-7 says "With an open file, autosave
tries again at the next change and at the next Save". The only way out is a change to steps 2 to 4. That change
drops Check's results (row E1), so the item stays a Restore draft until Check is run again to Watching. The window's
close question then says T15's Restore form, "Your work in Restore is not saved", although the draft is in the file.

Probe (as run, `probe_s1_failed_finish_then_save_again`, a write failure injected at the finishing save, then
lifted): `PROBE header Save starts a job: false`, `PROBE begin_finish after Save: false`, `PROBE save line still:
Some("Refugium could not write …/f.dat: injected write failure.")`, `PROBE close question: Some("Close Refugium?
Your work in Restore is not saved.")`.

Fix (in `begin_save_with`, exact):
~~~~text
        let Some((action, draft, records)) = self.pending(create, restore) else {
            // SL-7: a Save tries a failed finishing save again (begin_finish).
            if self.last_error.is_some() && self.shape == Shape::Restore {
                self.tried = None;
            }
            return None;
        };
        self.start(action, draft, records)
~~~~
in place of `let (action, draft, records) = self.pending(create, restore)?;` and the `self.start(...)` line after it.
`start_finish` runs after the Save press's redraw, so the finishing is tried once per Save, never in a loop.
`mut_p4_failed_finish_is_not_retried_at_once` still passes. The fix lifts `tried` only when the holder presses Save.

RED row (view, P4; append to `crates/refugium-view/tests/save_file.rs` and to the plan's row index):
~~~~text
#[test]
fn slp4_failed_finish_tried_at_next_save() {
    // SL-7: after a failed finishing save, the next Save tries it again (T17b says "then save again").
    let dir = scratch("p4-finish-next-save");
    let svc = std_p1b(&dir);
    let path = dir.join("f.dat");
    let (m, node, _sc) = watch_support::watching_fast();
    let mut session = SaveSession::new();
    let (d, ok) = first_save_restore(&svc, &mut session, &m, &path, "pw");
    assert!(ok, "{:?}", d.message());
    let id = m.watching_set_id(&node, Duration::ZERO).expect("Watching");
    let tmp = tmp_path(&path);
    fs::create_dir_all(&tmp).unwrap();
    let job = session.begin_finish(&m, &id).expect("a Restore draft");
    session.finish_save(job.run());
    assert_eq!(
        session.save_line_for(true, true).text(),
        Some(texts::fill(texts::T17B, &[("path", &tmp.display().to_string())]).as_str())
    );
    fs::remove_dir(&tmp).unwrap();
    // The header Save, then the finishing the window starts after every redraw.
    let create = CreateModel::new();
    let job = session
        .begin_save_with(&create, &m)
        .or_else(|| session.begin_finish(&m, &id))
        .expect("Save again does nothing after a failed finishing save");
    session.finish_save(job.run());
    session.close();
    assert_eq!(peek(&svc, &path)[0].kind, 3, "the draft is not a finished setup");
}
~~~~
Ran as printed: `cargo nextest run --locked -p refugium-view --test save_file slp4_failed_finish_tried_at_next_save`
-> RED on the head: `panicked at crates/refugium-view/tests/save_file.rs:6744:10: Save again does nothing after a
failed finishing save` (the T17b assert before it passed). With the fix: GREEN, and the whole `save_file` binary passes
(149 run, 148 passed; the one failure is my probe for I-2). The GUI's Save press is not driven in mr-gui here; a
`slp4_gui_*` twin is optional.

### I-2 Pressing Mint again on an unchanged card writes another, undeletable finished setup (P5; the builder chose this edge)

`crates/refugium-view/src/saveload/model.rs:1341-1346` (`setup_work`: the key is the records plus
`create.mints_minted()`) with `:865-868` (the `SetupCreate` arm: a differing key is `AddSetup`). SPEC_ui §8.3 keeps
Mint on the Minted page as a secondary button ("a Mint can be pressed again, [D24-E2]"). A re-Mint with no change
gives the same card (`take_result` keeps `saved` for `same_card`), but the Mint count moves, so the key differs and
`begin_minted` appends another finished setup. The new setup is byte-identical to the last and has the same name.
Finished setups have no Delete (SL-9), so each stray press leaves one more row the holder can never remove. SL-11
names only "moving between steps alone, or a change that leaves the card ... writes nothing" and "a later Mint makes
the *new draft* a second finished setup". A re-Mint with no new draft is not covered, so the builder chose it
(build report, P5 tentative decision 4). By the review rules, an implementer-chosen edge with a visible effect is
Important. The architect rules it; below is a fix that keeps every SL-11 case the tests pin.

Probe (as run, `probe_s1_remint_same_card`: `minted_in_file`, `mint_again` with no change, `mint_save`):
`PROBE remint wrote=true items=2`, `PROBE row "Setup 881b843e" deletable false` twice; the digest assert
(`the same card`) passed.

Fix (exact; run in my copy):
- `crates/refugium-view/src/create/mod.rs`: a field `cards_minted: u64` after `mints_minted` (doc: "The Mints that
  gave a card other than the one kept (SL-11's setup key)"), `cards_minted: 0` in `new`, and in `take_result`, after
  `let same = …;`: `if same.is_none() { self.cards_minted += 1; }`. Add an accessor beside `mints_minted`:
  `pub fn cards_minted(&self) -> u64 { self.cards_minted }`.
- `crates/refugium-view/src/create/draft.rs`: `cards_minted: _,` in `to_draft`'s destructure, and
  `m.cards_minted = self.cards_minted;` after `m.mints_minted = self.mints_minted;` in `from_draft`.
- `model.rs` `setup_work`: `create.cards_minted()` in place of `create.mints_minted()`, with "Mint count" in its doc
  becoming "count of Mints that gave a new card".
- Two `mut_p5` rows pin the old choice and change. In `mut_p5_failed_mint_save_tries_again_at_the_next_mint`, the
  three lines from `// The next Mint is new work.` become:
  `// A re-Mint of the same card is the same work; the next Save tries it again (SL-7).` /
  `mint_again(&mut m);` / `assert!(session.begin_minted(&m, &none).is_none());` /
  `let job = session.begin_save_with(&m, &none).expect("the next Save");`.
  In `mut_p5_close_question_for_the_card`, after the first `mint_again(&mut m);` the row asserts
  `assert_eq!(close_question(&m, &session), None, "a re-Mint of the same card is held");`, then
  `let ann = m.participants()[0]; m.set_name(ann, "Bo"); mint_again(&mut m);`, then the existing CLOSE_QUESTION assert.
- RED row (view, P5): `slp5_remint_same_card_writes_nothing` = the probe body below, its final assert
  `assert_eq!(items.len(), 1, "a re-Mint of the same card wrote a second setup");`.
~~~~text
#[test]
fn slp5_remint_same_card_writes_nothing() {
    let dir = scratch("p5-remint");
    let svc = std_p1b(&dir);
    let path = dir.join("r.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let first = m.minted().unwrap().digest.clone();
    mint_again(&mut m);
    assert_eq!(m.minted().unwrap().digest, first, "the same card");
    assert!(!mint_save(&mut session, &m), "a re-Mint of the same card saves");
    session.close();
    assert_eq!(peek(&svc, &path).len(), 1, "a re-Mint of the same card wrote a second setup");
}
~~~~
Ran: the probe form (same body, `eprintln!`s added) FAILs on the head with `left: 2 right: 1` at its last assert.
With the fix and the two row edits, `cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file`
gave 149 run, 149 passed. That run includes `sl5_change_after_mint_new_item` and its "A Mint before the change was saved is a
second finished setup as well" case, because the rename clears the card, so `same` is None. Across the whole
`-p refugium-view` package before the two row edits, only those two rows failed (655 run, 653 passed). The mr-gui suite
was not run with this fix. The `slp5_remint_same_card_writes_nothing` row, run as printed: on the head (the old key) it is RED at save_file.rs:6765, `a re-Mint of the same card saves`. With the fix it is GREEN.


### I-3 T24's Save, shown over Restore's screen, saves a Restore draft and not the card (SL-11, P5, D-18)
- Where: crates/mr-gui/src/save_load.rs:220-226 (`b.on_mint_save` calls `mint_not_now` and then `header_save`), and
  :611-632 (`header_save` sets `save_from_restore = on_restore_screen(app)`). `SlMintQuestion` is a top-level modal
  that shows on any route, and "Back to start" is not blocked while a Mint runs.
- Failure, probed: on Create with no file, press Mint, then "Back to start", then "Open a setup from its plates".
  The Mint ends and T24 shows over Restore. T24 reads "Save this setup? It records your cards and plates." The holder
  presses its Save, fills in the dialog and saves. The file holds one item of kind 2 with records [4, 5, 8, 3]: Restore's empty draft. The card is
  in no item. T24 asked about this setup, so the holder believes the setup is saved. I did not probe what the window close asks next. This is a wrong result: the file disagrees with what the
  screen said.
- Fix text (save_load.rs): T24's Save always saves Create's work.
  ~~~~text
  // in b.on_mint_save, replace `header_save(&app, &c);` by:
              // T24 asks about the card, whatever screen it shows over.
              header_save_for(&app, &c, false);
  // and split header_save:
  fn header_save(app: &AppWindow, c: &Shared) {
      header_save_for(app, c, on_restore_screen(app));
  }

  /// Save for Restore's work (`on_restore`) or Create's.
  fn header_save_for(app: &AppWindow, c: &Shared, on_restore: bool) {
      // ... the old body of header_save from `let (open, other) = {`, unchanged
  ~~~~
  (The open-file branch is not reached from T24, because T24 needs no file (SL-11). `other` uses the passed
  `on_restore`.)
- RED row (mr-gui, crates/mr-gui/tests/save_load_behaviour.rs, P5 rows):
  ~~~~text
  #[test]
  fn slp5_gui_t24_save_on_any_screen() {
      // A Mint that ends after the holder went to Restore: T24 shows there; its Save saves the setup.
      let dir = root("p5_t24_restore");
      let knobs = Arc::new(Knobs::default());
      let app = open_create(&script(), services(&dir, &knobs, true));
      fill_steps_1_and_2(&app);
      reach_mint(&app);
      press(&app, "Mint");
      press(&app, "Back to start");
      press(&app, "Open a setup from its plates");
      settle(&app);
      assert_eq!(route(&app), Route::Restore);
      assert!(has_label(&app, texts::T24), "no T24 after the Mint");
      press_id(&app, "SlMintQuestion::mint-save");
      let path = dir.join("home").join("work.dat");
      field(&app, "Save to").set_accessible_value(path.display().to_string());
      field(&app, "Password, hidden").set_accessible_value(PW);
      field(&app, "Password again, hidden").set_accessible_value(PW);
      press_id(&app, "SlSaveDialog::save-button");
      settle(&app);
      let items = items_in(&dir, &path);
      assert_eq!(items.len(), 1, "one item");
      assert_finished_setup(&items[0]);
  }
  ~~~~
  Ran as printed, inside `nix develop .# -c`: `cargo nextest run --locked -p mr-gui --test save_load_behaviour
  slp5_gui_t24_save_on_any_screen`. On the head it is RED at save_load_behaviour.rs:1738 (inside
  `assert_finished_setup`), with "assertion `left == right` failed: a finished setup / left: 2 / right: 3". The saved
  item is a Restore draft. With the fix the row is GREEN, and the whole mr-gui suite (inside nix develop) ran
  300 tests: 300 passed, 15 skipped.

### I-4 When Close is pressed on the other screen and its save fails, T8b shows and not the failure (SL-D10, SL-9/SL-E24, P4)
- Where: crates/refugium-view/src/saveload/model.rs:793. `save_line_for` returns `SaveLine::OtherItem` (T8b) before it
  looks at `last_error`. mr-gui `push_state` (save_load.rs:352-356) picks the line by route, and `close_failed`
  shows "Close without saving" on either screen (shell.slint:388, :409).
- Failure, probed: Create's item is open in a file and has an unsaved change. The holder is on Restore's screen
  with input, so it shows T8b: "Close the work open in this window first (Close, beside Save)." They follow T8b and
  press Close. Create's save fails, for example on a read-only folder or a full disk. The screen still shows T8b and
  never the T17 or T17b failure. T8b tells them to press Close again, and that fails the same way every time:
  - the advice cannot be followed;
  - the failure text and its remedy ("Move or rename it, then save again") are hidden;
  - "Close without saving" appears beside T8b with no failure shown, and pressing it drops Create's change.
  SL-9 says "ends nothing: the screen stays, with the failure's text in the save line", and SL-D10 says "Each text
  is shown where the action was taken". Both are unmet. The mirror case (Restore's item open, Close pressed on
  Create's screen) takes the same branch.
- Fix text (model.rs:793): after a failed Close, the failure shows on either screen.
  ~~~~text
              if has_input
                  && self.item.is_some()
                  && self.item_on_restore() != restore
                  && !self.close_failed
              {
                  return SaveLine::OtherItem;
              }
  ~~~~
  Add the doc sentence to `save_line_for`: "after a failed Close, its failure on either screen (SL-9)".
- RED row (view, crates/refugium-view/tests/save_file.rs, P4 rows):
  ~~~~text
  #[test]
  fn slp4_failed_close_shows_its_text_on_the_other_screen() {
      // Create's item open; on Restore's screen (T8b) the holder presses Close and Create's save fails.
      let dir = scratch("p4-close-other-fails");
      let ops = TestOps::new();
      let svc = p3_services(&dir, ZoneClock::new(NOV_07, utc), ops.clone());
      let path = dir.join("o.dat");
      let (mut session, mut create, mut restore) =
          (SaveSession::new(), owner_heir(), RestoreModel::new());
      let (d, ok) = first_save(&svc, &mut session, create.to_draft(), &path, "pw");
      assert!(ok, "{:?}", d.message());
      create.set_sibling_tick(false);
      assert!(!restore.edit_card(watch_support::CARD));
      assert_eq!(session.save_line_for(true, true).text(), Some(T8B_TEXT));
      ops.fail_at(Some(Fail::Write));
      let Closing::Save(job) = session.press_close_with(&mut create, &mut restore) else {
          panic!("Create's change is due");
      };
      assert!(!session.finish_close_with(job.run(), &mut create, &mut restore));
      assert!(session.close_failed(), "Close without saving shows");
      let t17 = texts::fill(
          texts::T17,
          &[("path", &shown(&path)), ("error", "injected write failure")],
      );
      assert_eq!(
          session.save_line_for(true, true),
          SaveLine::Failed(t17),
          "the failed Close's text shows where Close was pressed"
      );
  }
  ~~~~
  Ran as printed: `cargo nextest run --locked -p refugium-view --test save_file
  slp4_failed_close_shows_its_text_on_the_other_screen`. On the head it is RED at save_file.rs:6794 with
  "the failed Close's text shows where Close was pressed / left: OtherItem / right: Failed(\"Refugium could not write
  .../o.dat: injected write failure.\")".
  With the fix, the row is GREEN.

### The fixes together
In the probe copy, I-1, I-2 (including the two row edits) and I-4 were applied together, and
`cargo nextest run --locked --no-fail-fast -p refugium-view` ran 657 tests: 657 passed, 1 skipped. That run includes the three
view RED rows above. The combined mr-gui run (all four fixes) is recorded at the end of this report.

## Minor
- M-1 (SL-E19, P5): a failed Mint-time save, then Close, then "Close without saving" ends the item. The card is dropped with no T28, because SL-E19 assumes the Mint-time save holds the card. This fails closed: the holder chose a labelled discard, and the window close still asks. Conditions: (1) the Mint-time write fails; (2) the holder presses Close; (3) they choose "Close without saving" over the failure text.
- M-2 (SL-10, P4): reaching Restore again from the start screen (as T8c_RESTORE directs) calls `restore::open()`, which resets the step to 2 or 1 (restore/mod.rs). The next autosave rewrites 0x0008, so within a session the open draft does not "return to its step". This fails closed: no input is lost and the step is one press away. Conditions: (1) a Restore draft open at step 3 or later; (2) leaving to the start screen and coming back without reopening the file.

## Nit
- N-1: mr-gui save_load.rs:220 says "T24's Save is the first-save flow". Once I-3 is fixed, add that the work is always Create's.

## Checked with nothing found
- Builder P4 tentative decisions 3 and 6 follow the plan and the spec. Decision 3 matches PLAN:77, where `from_draft` refuses with the T14
  outcome. Decision 6 matches SPEC:341, whose kind label is "Finished setup". P4 decision 8 (Save does nothing under T8b) is the spec's T8b.
  P5 decision 4 is I-2.
- Round trip (restore/draft.rs:48-70): `to_draft` writes the card, the digest, each plate, each seat check and the step.
  These are the fields of `RestoreModel` the holder types. It writes no Check state (`results`, `interrupted`,
  `checking`), which is SL-10's "never Check's results". A running Check therefore restarts on reopen; it is not lost
  input. Whether the pinning rows can fail belongs to the s2 slice.

## Fold 2920b3e (c), checked with nothing found
- SL-E28: T17c and T20b can be followed where they show. Delete stays on the list rows, and the start screen keeps "Open saved work".
- SL-E29: the `OneDrive-` prefix test matches the ruling's text.
- SL-E30: wording only.

## Accounting
This is not a re-review: 0 of the C/I/M/N came from a previous fix commit.

## Combined mr-gui run
In the probe copy, all four fixes were applied together: I-1, I-2 with its two row edits, I-3 and I-4, plus the four RED rows. Inside
`nix develop .# -c`, `cargo nextest run --locked -p mr-gui --no-fail-fast` ran 300 tests: 300 passed, 15 skipped.
The whole diff of fixes and rows is /scratch/cache/whole-diff-saveload-p4p5-s1/all-fixes.patch.
The probe-only `probe_s1_*` tests in it are not part of any fix.

0 C / 4 I / 2 M / 1 N
