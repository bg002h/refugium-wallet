**⚠ 2 Important (I-1, I-2): test gaps for a result-invalidation rule and the SL-10 Finishing wiring.**

# Whole-diff review s2: rw#102 save/load v0 P4 + P5 (tests-can-fail), head 2920b3e9

Reviewer: Sonnet 5.5, effort high. Scratch copy: /scratch/cache/whole-diff-saveload-p4p5-s2/wt (detached 2920b3e9); harness /scratch/cache/whole-diff-saveload-p4p5-s2/tools/mut.py (one exact edit, whole `save_file` suite, failing names, revert). Baseline: refugium-view `save_file` 146 passed.
Previous-round attribution: not a re-review of a fix round; the fold 2920b3e (architect rulings, Sonnet-or-coordinator authored; model/effort not stated in the brief) is part of the diff.

## Mutation log (view crate)
Run via harness (each: one edit, whole save_file suite; "caught by" = tests that went FAIL). Restore draft (`restore/draft.rs`):
- plates dropped (`skip(1)`): caught by sl4_restore_draft, slp4_restore_kinds_tiers (+2). PASS-as-intended.
- seat-check / step / card / digest tier changed: caught by slp4_restore_kinds_tiers only.
- from_draft ignores the step: caught by sl4_restore_draft, mut_p4_restore_step_record_range.
- from_draft step range 0..=6: caught by mut_p4_restore_step_record_range.
- from_setup step 3/5 swapped: caught by sl5_create_made_opens_plates, sl4_finished_setup_read_only, sl4_no_delete_finished.
- seat checks not loaded: caught by sl4_restore_draft (+2).
- has_input ignoring seat checks / digest: caught by slp4_view_open_refused_restore_input.
- set_inputs without `generation += 1`: caught by mut_p4_restore_load_drops_a_running_check. clear() without `current = 1`: caught by mut_p4_restore_clear_empties_and_returns_to_step_1.
- **set_inputs without `self.results = None` : SURVIVES all 146 save_file rows (see I-1).** Without `self.interrupted = None`: SURVIVES.

Session/model (`saveload/model.rs`, `texts.rs`), view crate, whole `save_file` suite per edit:
- Caught (named row or kill row failed): mint_warning inverted; mint_not_now no-op; note_create offering with a file open; begin_minted ignoring `tried`; begin_finish ignoring `tried`; save_line_for `!= restore` inverted; close-question restore_work / create_work item tests; T15_RESTORE arm -> T15; card_held dropped from close question; (true,_,true) -> T15; Delete T17C->T17B, T20B->T20 (slp3_delete_failure_texts, sl3_delete_draft), and the converse (save shows T20B / T17C) caught by slp1_* rows.
- SURVIVE the view suite: `mint_question` without `!self.is_open()` (A3); `card_held` without `last_error.is_none()` (A5) and without `shape == SetupCreate` (A6); `begin_minted` without the `!setup` test (A7, GUI run below); `save_line_for` OtherItem without `has_input` (A11, GUI run below); close-question arm `(false,true,true) => T16_RESTORE` replaced by `T16` (A14: see M-1).

## Mutation log (GUI crate, `save_load_behaviour`, nix develop; one edit each, whole binary)
- G1 `mint-not-now` label "Not now" -> "Later": SURVIVES. G2 `mint-save` label "Save" -> "Keep": SURVIVES (M-2).
- G3 `start_finish`: the Restore Finish call `begin_finish` removed (`{ let _ = (r,&set_id); None }`): SURVIVES the whole binary (I-2).
- G4 T23 shown on every Create page (the `bar-mint-secondary || ...` guard dropped): SURVIVES (M-3).
- G5 A7 (`begin_minted` accepts a non-setup action): SURVIVES (M-4). G6 A11 (OtherItem without `has_input`): caught by sl4_one_open_item.
- G7 `export_refused` guard off: caught by slp1_gui_export_refuses_open_file.
- G8 `route_changed` removed (shell.rs:100): SURVIVES (M-5).
- G9 `on_mint_save` no longer calls `mint_not_now`: SURVIVES (M-6, with G10). G10 A3 `mint_question` without `!is_open()`: SURVIVES (same pair).
- G11 A5 `card_held` without `last_error.is_none()`: SURVIVES (M-7). G12 close-question `(false,true,true) => T16_RESTORE` -> `T16`: SURVIVES (M-1; also survived the view run, A14).

## Mutation log, remaining rows
- P5 change rows (`round_screens`, EXPR `round_screens_keyboard | walk1_n3_text_clear_of_buttons`): R2 tour's `press "Not now"` removed: both FAIL (the T24 dialog covers the page). R3 `mint-not-now` label "Later": both FAIL (the tour presses it by label). R1 the tour's `visit("Create, the Mint question dialog")` line removed: survives, as a removed check must; but note `walk1_n3_text_clear_of_buttons` skips every visit whose name contains "dialog" (round_screens.rs:6112), so it never checks the T24 dialog for overlap; the plan sentence "then checks the Minted page and the question dialog" is true of the keyboard test only (N-1).
- P6/P7 and text rows (view): S1 "Mobile Documents" misspelt: FAIL slp6_sync_component_list. S2 `OneDrive-` prefix changed: FAIL slp6_onedrive_dash_folder. S3 `OneDrive - ` prefix changed: FAIL sl6_synced_warning, slp6_sync_component_list. S4 "CloudStorage" misspelt: FAIL slp6_cloudstorage_folder (+1). S5/S6 match made case-sensitive: FAIL (2 each). S7 T27, S8 T25 one word: FAIL slp1_texts_match_spec. S9 T24 one word: FAIL mut_p5_texts_match_spec. S10 T20b one word: FAIL slp1_texts_match_spec, slp3_delete_failure_texts. S11 T15_RESTORE one word: FAIL (3 rows). S12 T8c_RESTORE one word: FAIL slp4_view_one_open_item. All fold rows (slp3_delete_failure_texts, slp6_onedrive_dash_folder, slp7_zxcvbn_first_100, sl3_delete_draft, slp3_gui_failed_delete, slp1_texts_match_spec, slp6_sync_component_list) exist, run and fail when their word or rule is broken (slp7_zxcvbn_first_100 reads Cargo.lock and the spec text, and scores 100+12 character strings; it pins the library's own truncation, so it fails if the lock moves without the spec).
- Edits not planted (the tool cannot): the `"\n"` joining the card strings (items.rs:238) swapped for `" "`: SURVIVES all 146 save_file rows and every mr-gui row (M-8; fixture mints one string).
- I2 `KNOWN_KINDS` without `KIND_KIT_NOTES` (file.rs:716): SURVIVES (M-9). I9 `"Finished setup"` fallback name (items.rs:193): SURVIVES (M-10). set_inputs without `self.interrupted = None`: SURVIVES (M-11).

## Findings

### I-1 (Important) A Restore Close or load can leave the old Check result showing; no test fails
`crates/refugium-view/src/restore/draft.rs:82`, `set_inputs`, `self.results = None;`. Every `clear()` (Close) and `from_draft`/`from_setup` (Open) goes through it. Delete that one line and all 146 `save_file` rows and all `save_load_behaviour` rows pass; `mut_p4_restore_load_drops_a_running_check` pins only the `generation += 1` line beside it. Failure: Close ends a Restore item, or a load replaces its inputs, and step 5 still reads `Checked` and step 6 can still offer Watch with a result computed from the old card and plates. Result invalidation on an input change is the wallet-safety invariant (CLAUDE.md known hazards), here through a new path (P4 added `set_inputs` as the load/clear door). Not a secret-handling defect.
Fix: add this row to `crates/refugium-view/tests/save_file.rs` (P4 group, add it to `FILTER P4 view save_file`; it uses `watch_support::watching_fast`, already used by `mut_p4_restore_load_drops_a_running_check`):
```rust
#[test]
fn s2_restore_clear_and_load_drop_results() {
    // Row E1 (a changed input leaves no result showing) holds for Close's `clear` and for a
    // draft load, not only for an edit.
    use refugium_view::restore::{Step5State, Step6State};
    let (mut m, node, _sc) = watch_support::watching_fast();
    assert_eq!(m.step5(&node).state, Step5State::Checked);
    let draft = m.to_draft();
    m.clear();
    assert_ne!(
        m.step5(&node).state,
        Step5State::Checked,
        "Close left the old Check showing"
    );
    assert_ne!(m.step6(&node, Duration::ZERO).state, Step6State::Watching);
    let (mut m, node, _sc) = watch_support::watching_fast();
    assert!(m.from_draft(&draft));
    assert_ne!(
        m.step5(&node).state,
        Step5State::Checked,
        "a load left the old Check showing"
    );
}
```
RED, run as printed with `self.results = None;` deleted from `set_inputs` (GREEN on the real code first: `PASS ... s2_restore_clear_and_load_drop_results`):
```
cargo nextest run --locked -p refugium-view --test save_file -E 'test(=s2_restore_clear_and_load_drop_results)'
        FAIL [   0.036s] (1/1) refugium-view::save_file s2_restore_clear_and_load_drop_results
    thread 's2_restore_clear_and_load_drop_results' panicked at crates/refugium-view/tests/save_file.rs:6049:5:
    assertion `left != right` failed: Close left the old Check showing
```
Rename it `mut_p4_restore_clear_and_load_drop_results` if the plan's kill-row convention is wanted.

### I-2 (Important) SL-10 "Finishing" has no test through the window: the wiring can be deleted
`crates/mr-gui/src/save_load.rs:330`, in `start_finish`: `r.with_model_mut(|m| ctl.save.session.begin_finish(m, &set_id))` is the only caller of `begin_finish`. Replace it with `{ let _ = (r, &set_id); None }` and the whole `save_load_behaviour` binary passes (G3). `sl4_restore_finished` and `mut_p4_failed_finish_is_not_retried_at_once` run `begin_finish` in the model alone. Failure: a Restore draft that reaches Watching stays a Restore draft forever in the real window (SL-10 "the draft becomes a finished setup", SL-14 row `sl4_restore_finished`: "a draft left a draft at Watching"). Fails closed (no data lost), but it is an unmet spec guarantee that no row detects, and the build report says the GUI wiring was built. The only plan GUI row for P4 (`slp4_gui_restore_save`) stops at Save.
Fix: add to `crates/mr-gui/tests/save_load_behaviour.rs` (and `slp4_gui_restore_finish` to `FILTER P4 gui save_load_behaviour`, and the name to the SL-10 "Finishing" coverage row) this test and its helpers (constants copied from `restore_behaviour.rs`):
```rust
// ---- s2 row: SL-10 Finishing through the window ---------------------------------------

const RCARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const RPLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const RPLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const RSC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const RSC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const RN: &str = "watch-2137a84b";

fn r_usable() -> serde_json::Value {
    json!({ "walletname": RN, "private_keys_enabled": false, "descriptors": true,
            "scanning": false, "txcount": 0,
            "lastprocessedblock": { "hash": "000000078a2f0617a4569f13ea7fe7ea9f0259e4371a037baf75773a420dd514", "height": 324_700 } })
}

fn r_descriptors() -> Vec<serde_json::Value> {
    use mr_codec::api::{ExportRequest, KeyRequest, Network, ScriptedIo, SeatCheckRequest};
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let req = ExportRequest {
                card: vec![RCARD.to_owned()],
                keys: KeyRequest {
                    keys: vec![format!("@0={RPLATE0}"), format!("@1={RPLATE1}")],
                    ..Default::default()
                },
                seat_checks: SeatCheckRequest {
                    seat_check: vec![
                        mr_codec::seatcheck::parse(RSC0).unwrap(),
                        mr_codec::seatcheck::parse(RSC1).unwrap(),
                    ],
                },
                height: Some(324_700),
                time: Some(1_790_985_704),
                ..Default::default()
            };
            let mut io = ScriptedIo::new("");
            let o = mr_codec::api::export(req, Network::Signet, &mut io);
            o.result
                .unwrap()
                .1
                .into_iter()
                .map(|w| json!({ "desc": w.descriptor }))
                .collect()
        })
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn s2_gui_restore_watching_finishes_the_item() {
    let dir = root("s2_restore_finish");
    let knobs = Arc::new(Knobs::default());
    let sc = script();
    let app = app_with(&sc, Some(services(&dir, &knobs, true)));
    shell::start_up_connect(&app);
    settle(&app);
    press(&app, "Open a setup from its plates");
    let rb = app.global::<RestoreBridge>();
    rb.invoke_edit_card(RCARD.into());
    let i = rb.invoke_add_plate();
    rb.invoke_edit_plate(i, format!("@0={RPLATE0}").into());
    let j = rb.invoke_add_plate();
    rb.invoke_edit_plate(j, format!("@1={RPLATE1}").into());
    let k = rb.invoke_add_seat_check();
    rb.invoke_edit_seat_check(k, RSC0.into());
    let l = rb.invoke_add_seat_check();
    rb.invoke_edit_seat_check(l, RSC1.into());
    let path = dir.join("home").join("work.dat");
    first_save(&app, &path);
    assert_eq!(items_in(&dir, &path)[0].kind, 2, "a Restore draft first");
    // Check, then Watch this setup: step 6 at Watching.
    assert!(rb.invoke_open_step(5));
    sc.reply(Method::ListWallets, json!([RN]));
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(Method::GetWalletInfo, r_usable());
    sc.reply(
        Method::ListDescriptors,
        json!({ "wallet_name": RN, "descriptors": r_descriptors() }),
    );
    press(&app, "Check");
    settle(&app);
    press(&app, "Watch this setup");
    settle(&app);
    assert_eq!(rb.get_step(), 6);
    assert!(has_label(&app, "Watching"), "the state Watching");
    // SL-10: the draft is now the finished setup (kind 3), written at once.
    let items = items_in(&dir, &path);
    assert_eq!(items.len(), 1, "no second item");
    assert_eq!(items[0].kind, 3, "the Restore draft was not finished");
}
```
GREEN on the real code: `PASS [1.757s] mr-gui::save_load_behaviour s2_gui_restore_watching_finishes_the_item`. RED, run as printed (inside `nix develop .# -c`) with the G3 edit above:
```
nix develop .# -c cargo nextest run --locked -p mr-gui --test save_load_behaviour -E 'test(=s2_gui_restore_watching_finishes_the_item)'
        FAIL [   1.749s] (1/1) mr-gui::save_load_behaviour s2_gui_restore_watching_finishes_the_item
    thread 's2_gui_restore_watching_finishes_the_item' panicked at crates/mr-gui/tests/save_load_behaviour.rs:1982:5:
    assertion `left == right` failed: the Restore draft was not finished
      left: 2
     right: 3
```

## Minors (the likelihood test: each fails closed or is cosmetic, no printed command fails)
- **M-1** `model.rs:1564` close-question arm `(false, true, true) => T16_RESTORE` is pinned by no test (view A14 and GUI G12 both survive when it returns `T16`, "Your work in Create ..." on Restore work). SL-10 says "T15 and T16 name Restore"; the literal-text pins in `save_load_behaviour.rs:1545-1548` and `slp1_texts_match_spec` have T8b, T8c-Restore and T15-Restore but not T16-Restore. Needs a Minted card with no Create input and unsaved Restore input, so rare. Fix: one `assert_eq!(texts::T16_RESTORE, "Close Refugium? Your work in Restore is not saved, and the card is not saved anywhere.")` plus a `close_question_with` row for that tuple.
- **M-2** `save_dialog.slint:281` the T24 `mint-save` button label ("Save" -> "Keep") is not asserted anywhere (G2); the "Not now" label is pinned by the tour (R3). Rows press by element id. Fix: in `sl5_after_mint_question`, `assert!(handles(&app, "SlMintQuestion::mint-save")[0].accessible_label().as_deref() == Some("Save"))`.
- **M-3** `create.slint` T23 placement: the `bar-mint-secondary || ...` guard dropped (T23 on every Create page) survives (G4); `sl5_mint_warning` asserts presence on the Mint page only. Fix: assert `!has_label(&app, texts::T23)` after `open_step(1)` in the same test.
- **M-4** `model.rs:966` A7 `!setup ||` removed (`begin_minted` would start a plain Create-draft save from every redraw, bypassing the 2 s autosave wait) survives view and GUI. Fix: edit a Create field with a file open, `settle`, assert the file unchanged until `mock_elapsed_time(2000)`.
- **M-5** `shell.rs:100` `c.route_changed(&app)` removed survives the whole GUI binary (G8). A save line left stale when entering Restore. RED row available (GREEN real code; RED with the call replaced by `let _ = &c;`):
```rust
#[test]
fn s2_gui_route_change_refreshes_the_save_line() {
    // Create's draft is the open item and Restore holds input; entering Restore
    // again shows T8b at once, without an edit.
    let (app, _dir, _path, _knobs) = saved_window("s2_route_line", true);
    press(&app, "Back to start");
    press(&app, "Open a setup from its plates");
    app.global::<RestoreBridge>()
        .invoke_edit_card(CARD_TEXT.into());
    assert!(has_label(&app, T8B_TEXT), "no T8b on Restore");
    press(&app, "Back to start");
    assert!(!has_label(&app, T8B_TEXT), "T8b left on the start screen");
    press(&app, "Open a setup from its plates");
    assert!(has_label(&app, T8B_TEXT), "no T8b on re-entering Restore");
}
```
RED as printed: `FAIL ... s2_gui_route_change_refreshes_the_save_line` / `panicked at crates/mr-gui/tests/save_load_behaviour.rs:1998:5: no T8b on re-entering Restore`.
- **M-6** `save_load.rs:223` `on_mint_save` no longer calling `mint_not_now` survives, as does `model.rs:989` `mint_question` without `!self.is_open()` (G9, G10; each hides the other: T24 closes once the file opens). Case not tested: Save pressed on T24, the Save dialog cancelled, T24 must be gone (SL-11 "the question closes"). Fix: `press_id(.., "SlMintQuestion::mint-save")`, cancel the dialog, `assert!(!has_label(&app, texts::T24))`.
- **M-7** `model.rs:1002-1003` `card_held` without `last_error.is_none()` (G11) and without `shape == SetupCreate` (A6) survive; the close question could omit the card line after a failed card save or a draft write. Fix: two `close_question_with` rows (a failed Mint save then Close asks T16/CLOSE_QUESTION; a Create draft in the file with a Minted card asks).
- **M-8** `items.rs:238` the `"\n"` joining card strings survives (swap to `" "` leaves the 146 rows green) because every fixture mints one string; with two strings the Restore card field would load one `mr1... mr1...` line and Check would fail. Fix row (view; wraps the real `api::create`, duplicates the first string so the card has two), GREEN on the real code, RED with `join(" ")`:
```rust
/// The real mr, but the card it mints has two strings (a copy of the first as the second).
struct TwoStringApi;

impl CreateApi for TwoStringApi {
    fn create(
        &self,
        req: CreateRequest,
        network: MrNetwork,
        io: &mut dyn Io,
    ) -> Outcome<Option<MintedCard>> {
        let mut o = mr_codec::api::create(req, network, io);
        if let Ok((_, Some(card))) = o.result.as_mut() {
            let first = card.strings[0].clone();
            card.strings.push(first);
        }
        o
    }
}

#[test]
fn s2_two_string_card_opens_as_two_restore_card_values() {
    // SL-10/SL-11: the Restore card field takes one `mr1` value per line, so a Minted card of two
    // strings must open in Restore as two values, not one joined line.
    let dir = scratch("s2-two-strings");
    let svc = std_p1b(&dir);
    let path = dir.join("v.dat");
    let mut m = example();
    let (mut node, sc) = connected();
    let (mut session, mut create, mut restore) =
        (SaveSession::new(), CreateModel::new(), RestoreModel::new());
    let (d, ok) = first_save(&svc, &mut session, m.to_draft(), &path, "pw");
    assert!(ok, "{:?}", d.message());
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT, "headers": support::TIP_HEIGHT,
            "time": NOW, "mediantime": support::TIP_TIME, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW), &TwoStringApi)).unwrap();
    assert_eq!(m.minted().unwrap().strings.len(), 2);
    assert!(mint_save(&mut session, &m), "the Mint saves at once");
    session.close();
    let want = m.minted().unwrap().strings.clone();
    let (d, ok) = open_both(&svc, &mut session, &mut create, &mut restore, &path, "pw");
    assert!(ok, "{:?}", d.message());
    assert_eq!(restore.card_values(), want);
    assert!(restore.card_refusals().is_empty());
}
```
RED as printed (`card.strings.join(" ")`): `FAIL ... s2_two_string_card_opens_as_two_restore_card_values` / `left: ["mr1q2q... mr1q2q..."] right: ["mr1q2q...", "mr1q2q..."]` at save_file.rs:6737.
- **M-9** `file.rs:716` `KNOWN_KINDS` without `KIND_KIT_NOTES` survives; unreachable today (a finished setup is never rewritten), so a future save of a setup would keep a stale kit-notes record. Fix: `save` an item that holds kit notes with new kit notes and assert one 0x0009 record.
- **M-10** `items.rs:193` the `"Finished setup"` fallback name survives (a setup without a name record); one row opening such an item.
- **M-11** `draft.rs:83` `self.interrupted = None;` in `set_inputs` survives; fold it into I-1's row if `interrupted` is observable on step 6.

## Nits
- **N-1** Plan P5 says the tour "checks the Minted page and the question dialog"; `walk1_n3_text_clear_of_buttons` skips any visit named "dialog" (round_screens.rs:6112), so only the keyboard row looks at the T24 dialog. Reword the plan sentence or drop the skip for this one dialog.
- **N-2** `PLAN_gui_save_load_v0-coverage.tsv` is paragraph-grained with the sentence cut at 40 characters: SL-10 (3 rows) and SL-11 (4 rows) each have a row per paragraph. Every SL-E14, SL-E19, SL-E28, SL-E29, SL-E30 is listed (SL-16 rows 100, 117, 127-129; SL-E28/E29/E30 also in the SL-9, SL-12, SL-13 rows). The one SL-10 sentence with no row of its own is "T15 and T16 name Restore in place of Create" (see M-1) and "returns to its step" rides on sl4_restore_draft. No sentence is wholly unlisted.
- **N-3** `G1` ("Not now" -> "Later") survives `save_load_behaviour` but the tour catches it (R3), so M-2 is only the Save label.

## Fold accounting
The fold 2920b3e (architect rulings; author model and effort not stated in the brief) supplied 7 rows plus 3 P5 change rows: all 10 exist, run and fail when broken (mutations S1-S12, R2, R3, A18-A21). 0 of the findings above come from the fold commit; all come from the P4/P5 build commits (the builder named in build-saveload-p4p5.md). Non-source edits: none in the target except this report. Scratch rows and the patch: /scratch/cache/whole-diff-saveload-p4p5-s2/s2-rows.patch (apply with `git apply` to a copy at 2920b3e9).

C / I / M / N
0 / 2 / 11 / 3
