**⚠ 1 Important (I-1): SL-5 item selection is untested (plants M4, M5 survive), and at head a save writes into a different Create item than the one opened; RED and GREEN fix runs included.**

# Whole-diff review r2 s2: save/load v0 P1 (tests-can-fail)

Reviewer: Opus, effort high. Target: build/saveload-p1 head 4cd8ccf (fold GREEN 4c7deb0), diff cabc794e..4cd8ccf.
Fault planting done in a private clone at /scratch/cache/whole-diff-saveload/r2-s2/src (CARGO_TARGET_DIR
/scratch/cache/whole-diff-saveload/r2-s2/target) so the shared worktree was never edited except this report.

## Findings (appended as found)

### Baseline and gates run (lens b)
- Clone at 4cd8ccf, `cargo nextest run --locked --no-fail-fast -p refugium-view` (cargo 1.92.0, pin 1.92.0): `586 tests run: 586 passed (1 slow), 1 skipped` (save_file: 81 tests).
- `OUT=... FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static` (second clone, full history): rc 0, `RESULT: 0 failure(s)`, part 3 includes `ok   red proof: removed closing line fails (has no CLOSE line)` (round-1 s2 I-4 fixed).

### Fold-diff mutation survivor graded: create_round.rs:604:32 `&&` -> `||` (equivalent, no holder-visible difference)
With `||`, (i) `paths_running == 0` and no call due: `start_path_call` runs `path_call` (create/mod.rs:3204-3213), which ignores the step, so an
extra worker call runs and `finish_path_call` (mod.rs:3229-3232) stores a path result while step 1 or 2 shows. Nothing on steps 1-2 reads
`self.path` (its only readers are `path_call_due` mod.rs:3221 and `path_line` mod.rs:3283, step 3's line), and opening the seat step reruns
the call itself (`open_seat_step`, mod.rs:3247-3253) and overwrites it; a later steps-1/2 edit clears it (mod.rs:778-780). (ii)
`paths_running > 0` and due: a second call starts; the in-flight one carries the old model's generation, and `parse_draft` sets
`path_generation = old + 1` (draft.rs:327), so only the new result is kept. So the mutant costs one invisible call; no text, step or result
differs. Grade: equivalent (holder-visible), not a test gap. Side note (not a finding): case (ii) shows the original `&&` leaves the reopened
seat step without a path line if a path call is in flight when the Open ends (on_path_ended, create_round.rs:438-447, does not re-check
`path_call_due`); unreachable in practice because Open is refused while Create has input (model.rs SaveSession::press_open), and a
no-input model is on step 1, where no call is due.


### I-1 (Important, pre-fold P1b code): SL-5 "What opens" item selection is untested, and save writes into a different item than the one opened
SL-5 (SPEC_gui_save_load_v0.md:272, QUOTE SL-D8 at PLAN:931): "Phase 1 opens the file's first Create draft item directly". The code picks
the item twice, and the two picks disagree:
- `OpenDialog::finish` (model.rs:451-459) loads the draft of the first item with kind 1 that holds a draft record.
- `SaveSession::install` (model.rs:539-545) saves into the first item with kind 1, whether or not it holds a draft.

Each coverage row of SL-5 "What opens" (coverage TSV line 50) uses a one-item file, so no test can see either pick.
- Planted M4: `install` uses `.find(|_| true)`, so a save goes into the first item of any kind. 86/86 tests pass.
- Planted M5: `finish` drops `if item.kind != ITEM_KIND_CREATE` (model.rs:453), so the draft of a non-Create item opens. 86/86 tests pass.

The disagreement is a real defect at head (no plant needed). Take a file whose items are [Create item A holding no draft record, Create
item B holding the draft]:
- Open loads B's draft.
- Every save then appends the edited draft to A, through the `merged.extend` at file.rs:564, and rewrites A's saved_at.
- B keeps its old draft.

RED at head (no plant), run as printed below:
`cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file slp1_open_saves_to_opened_item` gives:
`FAIL ... slp1_open_saves_to_opened_item`, `panicked at crates/refugium-view/tests/save_file.rs:2501:5`, `left: Item { id: [1, ...], kind: 1, saved_at: 1000, records: [Record { kind: 32767, ...}, Record { kind: 2, ti...`, `right: Item { id: [1, ...], kind: 1, saved_at: 5, records: [Record { kind: 32767, ... }] }`.

Effects:
- In P1 the holder's next Open finds A first (it now holds a draft), so the edits show. B's stale draft stays in the file for ever.
- Under M4 (or any later item kind placed first), the edits go into the other item and the next Open shows B's old draft. That loses the
  holder's work silently while the save line said saved.
- Likelihood test: this does not fail closed (a wrong item is written), so it stays Important however rare the file shape is. This build
  never writes such a file; P3's item list and P4's Restore items (kind 2) make multi-item files the normal case.

Fix (all of it was run in the clone, see "Fix run" below):
1. model.rs: `finish` passes the id of the item whose draft it loaded, so the save goes back to the item that was opened:
```diff
@@ impl SaveDialog { fn finish
-                session.install(file, std::mem::take(&mut self.draft));
+                let item = file.body().items.first().map_or([0; 16], |i| i.id);
+                session.install(file, item, std::mem::take(&mut self.draft));
@@ impl OpenDialog { fn finish
                         .find(|r| r.kind == KIND_CREATE_DRAFT)
-                        .map(|r| r.data.clone())
+                        .map(|r| (item.id, r.data.clone()))
                 });
                 match draft {
-                    Some(data) if create.from_draft(&data) => {
-                        session.install(file, data);
+                    Some((item, data)) if create.from_draft(&data) => {
+                        session.install(file, item, data);
@@ impl SaveSession
-    /// `file` becomes the open file; `draft` is what it holds.
-    fn install(&mut self, file: OpenFile, draft: Vec<u8>) {
-        self.item = file
-            .body()
-            .items
-            .iter()
-            .find(|i| i.kind == ITEM_KIND_CREATE)
-            .map_or([0; 16], |i| i.id);
+    /// `file` becomes the open file; `item` is the item whose draft was opened and `draft` what it holds.
+    fn install(&mut self, file: OpenFile, item: [u8; 16], draft: Vec<u8>) {
+        self.item = item;
```
2. tests/save_file.rs: add these two tests before `fn slp1_t18_read_failed` (rustfmt --check clean, clippy -D warnings clean):
```rust
#[test]
fn slp1_open_first_create_item() {
    // SL-5 "What opens": Phase 1 opens the file's first Create draft item and saves go back
    // to it; an item of another kind before it is kept as it is.
    let dir = scratch("p1b-first-create");
    let svc = std_p1b(&dir);
    let path = dir.join("two.dat");
    drop(create_file(&svc, &path, "pw", vec![draft(9, 4)]));
    let other = Item {
        id: [1; 16],
        kind: 3,
        saved_at: 5,
        records: vec![
            unknown(1),
            Record {
                kind: KIND_CREATE_DRAFT,
                tier: 2,
                data: example().to_draft(),
            },
        ],
    };
    let wanted = owner_heir().to_draft();
    let body = Body {
        items: vec![
            other.clone(),
            Item {
                id: [2; 16],
                kind: 1,
                saved_at: 6,
                records: vec![Record {
                    kind: KIND_CREATE_DRAFT,
                    tier: 2,
                    data: wanted.clone(),
                }],
            },
        ],
    };
    reseal_body(&path, "pw", &body.encode().unwrap());
    let mut create = CreateModel::new();
    let mut session = SaveSession::new();
    let (_d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "the Create item opens");
    assert_eq!(
        create.to_draft(),
        wanted,
        "the Create item's draft, not the other item's"
    );
    let a = create.participants()[0];
    create.set_name(a, "Zed");
    let edited = create.to_draft();
    assert_ne!(edited, wanted);
    let job = session.begin_save(edited.clone()).expect("a file is open");
    session.finish_save(job.run());
    drop(session);
    let f = reopen(&svc, &path, "pw");
    let items = &f.body().items;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0], other, "the other item is kept as it is");
    assert_eq!(items[1].id, [2; 16]);
    assert_eq!(
        items[1].records,
        vec![Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: edited,
        }]
    );
}

#[test]
fn slp1_open_saves_to_opened_item() {
    // SL-5 "What opens": a save goes back to the item whose draft was opened, even when a
    // Create item without a draft comes first.
    let dir = scratch("p1b-opened-item");
    let svc = std_p1b(&dir);
    let path = dir.join("two.dat");
    drop(create_file(&svc, &path, "pw", vec![draft(9, 4)]));
    let empty = Item {
        id: [1; 16],
        kind: 1,
        saved_at: 5,
        records: vec![unknown(1)],
    };
    let wanted = owner_heir().to_draft();
    let body = Body {
        items: vec![
            empty.clone(),
            Item {
                id: [2; 16],
                kind: 1,
                saved_at: 6,
                records: vec![Record {
                    kind: KIND_CREATE_DRAFT,
                    tier: 2,
                    data: wanted.clone(),
                }],
            },
        ],
    };
    reseal_body(&path, "pw", &body.encode().unwrap());
    let mut create = CreateModel::new();
    let mut session = SaveSession::new();
    let (_d, ok) = open_saved(&svc, &mut session, &mut create, &path, "pw");
    assert!(ok, "the item with a Create draft opens");
    assert_eq!(create.to_draft(), wanted);
    let a = create.participants()[0];
    create.set_name(a, "Zed");
    let edited = create.to_draft();
    let job = session.begin_save(edited.clone()).expect("a file is open");
    session.finish_save(job.run());
    drop(session);
    let f = reopen(&svc, &path, "pw");
    let items = &f.body().items;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0], empty, "the draftless item is kept as it is");
    assert_eq!(
        items[1].records,
        vec![Record {
            kind: KIND_CREATE_DRAFT,
            tier: 2,
            data: edited,
        }],
        "the opened item holds the edit"
    );
}

```
3. Plan bookkeeping:
   - Add the row-index lines `| \`slp1_open_first_create_item\` | view | save_file | P1b |` and `| \`slp1_open_saves_to_opened_item\` | view | save_file | P1b |` after the `slp1_t14_no_create_draft` index row (PLAN:451).
   - Append both names after `slp1_t14_no_create_draft` on `FILTER P1b` (PLAN:532).
   - Add these two P1b Expected/Catches rows after the `slp1_t14_no_create_draft` row (PLAN:612):
     - `| \`slp1_open_first_create_item\` | A file whose first item is of another kind (kind 3, holding an unknown record and a draft record) and whose second is a Create item opens the Create item's draft; a save after an edit rewrites only that item's draft and the first item reopens unchanged (SL-5 "What opens") | the draft of a non-Create item loaded, or a save written into the first item of any kind |`
     - `| \`slp1_open_saves_to_opened_item\` | A file whose first item is a Create item without a draft record and whose second holds the Create draft opens the second; a save after an edit rewrites that item's draft and the first item reopens unchanged (SL-5 "What opens") | a save written into another item than the one opened |`
   - Add both names after `slp1_t14_no_create_draft,` in coverage TSV line 50 (SL-5 "What opens").

Fix run (clone /scratch/cache/whole-diff-saveload/r2-s2/src, CARGO_TARGET_DIR …/r2-s2/target):
- RED, test 1 at head under plant M4 (`.find(|i| i.kind == ITEM_KIND_CREATE)` -> `.find(|_| true)` in model.rs):
  - Command: `cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file slp1_open_first_create_item`
  - Output: `FAIL`, `panicked at …save_file.rs:2440:5: assertion \`left == right\` failed: the other item is kept as it is`, `left: Item { id: [1, …], kind: 3, saved_at: 1000, …` vs `right: … saved_at: 5 …`; `1 test run: 0 passed, 1 failed, 81 skipped`.
- RED, test 1 at head under plant M5 (`if item.kind != ITEM_KIND_CREATE {` -> `if false {`):
  - Command: the same.
  - Output: `FAIL`, `panicked at …save_file.rs:2429:5: assertion \`left == right\` failed: the Create item's draft, not the other item's`; `0 passed, 1 failed`.
- RED, test 2 at head with no plant: shown above.
- GREEN with fix 1:
  - `cargo nextest run --locked --no-fail-fast -p refugium-view` gives `588 tests run: 588 passed, 1 skipped` (586 at head plus 2).
  - Plant M5 on the fixed code: `slp1_open_first_create_item` FAILs; the other 7 `slp1_open_` tests pass.
- `cargo clippy --locked -p refugium-view --all-targets -- -D warnings` gives rc 0.
- `rustfmt --edition 2024 --check` on both files gives rc 0.
- With fix 3:
  - `OUT=… FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static` gives rc 0, `RESULT: 0 failure(s)`.
  - `… green-group P1b` gives rc 0, `ok   GREEN P1b-save_file: 37 pass` (35 at head), `RESULT: 0 failure(s)`.
- Full fix diff: /scratch/cache/whole-diff-saveload/r2-s2/fix-all.diff (228 lines).

### Lens (a): planted faults, one at a time, then reverted
Each plant ran `cargo nextest run --locked --no-fail-fast -p refugium-view --lib --test save_file` (86 tests) in the clone, and was then reverted
with `git checkout` (the clone was clean after each one). Raw results: /scratch/cache/whole-diff-saveload/r2-s2/plants1.out.

| File | Plant | Result |
|---|---|---|
| saveload/file.rs | F1 save's same-check drops the body nonce | caught: sl1_file_changed |
| saveload/file.rs | F2 a non-regular `.tmp` gives Write (T17 names the save file) | caught: slp1_tmp_in_the_way_t17_names_it |
| saveload/file.rs | F3 open does not resolve a link | caught: slp1_symlinked_file_one_lock |
| saveload/file.rs | F4 save keeps the old saved_at | caught: slp1_saved_at_rewritten |
| saveload/file.rs | F5 save drops new records not in the old item (`merged.extend(fresh.cloned())` removed, file.rs:564) | SURVIVES (M-2) |
| saveload/file.rs | F6 a `.tmp` symlink treated as regular (removed and replaced) | caught: slp1_tmp_symlink_refused |
| saveload/model.rs | M1 press_open does not resolve | caught: slp1_symlinked_file_texts |
| saveload/model.rs | M2 with_error drops the error text | caught: sl1_write_failed, slp1_open_stat_failure_is_t18, slp1_t18_read_failed (+1) |
| saveload/model.rs | M3 the T20 latch never ends | caught: slp1_save_line_states |
| saveload/model.rs | M4 install saves into the first item of any kind | SURVIVES (I-1) |
| saveload/model.rs | M5 open takes a draft from a non-Create item | SURVIVES (I-1) |
| saveload/format.rs | X1 AAD drops the salt | caught: slp1_seal_aad_binds_place |
| saveload/format.rs | X2 L cap off by 4 | caught: slp1_body_parse_outcomes, slp1_body_parser_never_panics |
| saveload/format.rs | X3 Full boundary off by one | caught: slp1_full_t21 |
| saveload/format.rs | X4 item record home tier 2 | caught: slp1_body_parse_outcomes |
| saveload/texts.rs | T1 `fill` keeps the placeholder when a value is empty | survives, equivalent: no caller passes an empty value (paths come from a non-empty typed path; `names_no_file` refuses empty) |
| saveload/mod.rs | none possible: four `pub mod` lines and doc comments, no executable statement (a plant is a compile error) | n/a |
| create/draft.rs | D1 network not checked | caught: slp1_draft_schema_refusals |
| create/draft.rs | D2 a step outside 1..=6 accepted (draft.rs:440 filter removed) | SURVIVES (M-3) |
| create/draft.rs | D3 an unknown preset read as None, not T14 | caught: slp1_draft_schema_refusals |
| create/draft.rs | D4 mints_minted not carried (draft.rs:324-327) | SURVIVES (N-1) |
| create/draft.rs | D5 path_generation reset to 0, not old + 1 | survives, equivalent: a loaded model only becomes current after Open, which is refused while any call result could be pending (Open is refused with input, and a no-input model is on step 1 with no call due) |
| create/draft.rs | D6 `now` not carried | survives, equivalent: the GUI calls `set_now(clock.now())` on every draw (create_round.rs:1715) before any reader of `now` |

Plus the fold's own mutant, graded above (equivalent).

### Round-1 C/I: each one checked fixed
- s1 I-1 (`.tmp` written through a link or folder; SL-E20):
  - Fixed by `create_new` plus `is_regular_file`.
  - Plants F2 and F6 are caught by R2 and R3; R1 (`slp1_tmp_left_over_replaced`) passes.
- s1 I-2 (Open runs no path call): fixed by `start_due_path_call`; row `slp1_gui_reopen_runs_calls` is present (P1c, below).
- s1 I-3 (one file, one lock through a link):
  - Fixed by `resolve` in both places.
  - Plants F3 and M1 are caught by R4 and R5.
- s2 I-1 (texts unpinned): fixed. `slp1_texts_match_spec` reads the spec, and my scan finds each Tn quoted exactly once in it.
- s2 I-2 (draft round trip compared with itself): fixed. `slp1_draft_inputs_survive` compares the accessors against the fixtures.
- s2 I-3 (the Exists recheck at file.rs:384 untested): fixed. `slp1_create_rechecks_before_rename` uses `Fail::MissingBeforeTmp`.
- s2 I-4 (the gate's red proof was stale): fixed. Gate static prints `ok   red proof: removed closing line fails`.

### Lens (b): run what you print
- Gate static, src2 at 4cd8ccf: rc 0, `RESULT: 0 failure(s)`.
- Gate green-group P1a: `ok   GREEN P1a-save_file: 33 pass`, `RESULT: 0 failure(s)`, rc 0.
- Gate green-group P1b: `ok   GREEN P1b-save_file: 35 pass`, rc 0.
- Gate green-group P1d: `ok   GREEN P1d-save_file: 1 pass`, CHANGE tests behaviour 1, keyboard 1, round_screens 3, create_round_behaviour 3, `ok   spec gates still pass`, `RESULT: 0 failure(s)`, rc 0.
- Full `-p refugium-view`: 586 passed, 1 skipped.
- Not run, per the brief: the KDF benchmark (`--release`, P1d step 4) and cargo-mutants.
- Not run: the fold report's `gh run rerun 42619821949 --failed`. It is a CI-mutating command, and it lacks `-R` (N-2).
- CI on 4cd8ccf: the only run, 42626019180 (pull_request), ended `cancelled`, with the linux job cancelled. There is no green linux job on the head yet. This
  is not a finding: the local full suite plus the gates stand in for review, but merge still needs green CI.

### Lens (c): create-input table

| Input | Row(s) |
|---|---|
| missing | slp1_open_missing_or_unreadable (T10), slp1_open_dialog_gating |
| empty / truncated / wrong size | slp1_open_size_check_first, sl1_wrong_password (1000-byte cut) |
| wrong version | slp1_seal_aad_binds_place (version byte changed) |
| wrong password | sl1_wrong_password |
| symlink | `.tmp`: R1-R3 (left over, link, folder). Open through a link: R4-R5. The save path itself a dangling link: no row (round-1 M-2, filed, not re-reported) |
| reserved name | sl1_reserved_name_refused |
| trailing separator | slp1_trailing_separator_names_no_file, slp1_open_dialog_gating (empty) |
| existing file | sl1_existing_name_refused, slp1_create_rechecks_before_rename |
| file with more than one item (SL-5 "first Create draft item") | none at head. Added by I-1's two tests |

### Minors and Nits (one line each)
- M-1 (fold-origin): slp1_tmp_symlink_refused (save_file.rs:1236) asserts only `r.is_err()`, so a symlink `.tmp` giving `SaveError::Write` instead of `TmpInTheWay` passes; pin it with `matches!(r, Err(SaveError::TmpInTheWay(_)))` (the folder case in R3 pins the shared arm, so this is Minor).
- M-2 (pre-fold): F5 survives. The save merge's append of records the old item lacks (file.rs:564) is untested. With I-1's fix it is unreachable in P1, because the opened item always holds the draft record.
- M-3 (pre-fold): D2 survives. A draft step outside 1..=6 gives T14 (draft.rs:440). PLAN D-6 names no step range, and SL-5 says "When the saved step cannot be opened with those inputs, Create shows the highest step below it that can", which reads the other way for step 7.
  - Both outcomes fail closed.
  - Reaching it needs a file written by a later build with steps 7-9 open (the same schema), opened in this build.
  - Fix: state the rule in D-6 and add `step: 7` and `step: 0` cases to slp1_draft_schema_refusals.
- M-4 (fold-origin): when the link target is removed between press_open and the job (a race, through a link), `OpenDialog::finish` builds T10 from `self.resolved` (model.rs:448, 470), naming the target. Ruling Q2 says "T10 keeps the typed path". It fails closed.
- M-5 (pre-fold, test flake): slp1_gui_save_off_ui_thread (mr-gui save_load_behaviour.rs:586) has a 100 ms wall-clock bound and flaked in CI (fold report). Raise the bound against the 1000 ms delay knob (for example 500 ms) or assert ordering only.
- N-1: D4. `mints_minted` is not carried on load and nothing tests it; the effect is scroll-only.
- N-2: the fold report prints `gh run rerun 42619821949 --failed` without `-R bg002h/refugium-wallet`.

### Lens (b) addendum
- Gate green-group P1c (src2, `nix develop .# -c bash scripts/plan-saveload-gate.sh green-group P1c`):
  - `ok   GREEN P1c-save_load_behaviour: 11 pass`, which includes slp1_gui_reopen_runs_calls and slp1_gui_save_off_ui_thread (1.385 s, passing locally).
  - CHANGE tests: behaviour 1, keyboard 1, round_screens 3, create_round_behaviour 3.
  - `RESULT: 0 failure(s)`, rc 0.
- I did not plant a fault in mr-gui (lens (a) covers saveload/ and draft.rs); the fold's call row is present and passes.

### Fold accounting
- Fold commits a65f698..4c7deb0 (plus the fold report), authored by Sonnet, effort high.
- From the fold: 0 C, 0 I, 2 M (M-1: R2's unpinned error kind; M-4: T10 naming the resolved path), 1 N (N-2: the fold report's `gh` line).
- From pre-fold code (P1b/P1c): I-1, M-2, M-3, M-5, N-1.
- The fold's survivor create_round.rs:604:32 is graded equivalent (above).
- No round-1 C/I is open.

C / I / M / N = 0 / 1 / 5 / 2
