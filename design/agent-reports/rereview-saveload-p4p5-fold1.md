**⚠ 2 Important (the fold's own: SL-E31 is not true with the real mr when the tip moved; SL-E32 shows a "save again" that does nothing on that screen)**

# Scoped re-review: rw#102 whole-diff r1 fold 9f94a345 (reviewer, Sonnet, high)

Copy: /scratch/cache/rereview-saveload-p4p5-fold1/wt (detached 9f94a345), targets /scratch/cache/rereview-saveload-p4p5-fold1/target (and target-gui). Logs there.
Fold author: architect, Opus, high.

## Plants (fault put back in the real code of the fold's tree, row run, reverted)

| Finding | Plant | Row | Result |
|---|---|---|---|
| s1 I-1 | delete the `else` block of `begin_save_with` (model.rs:939-945) | slp4_failed_finish_tried_at_next_save | FAIL (other row passes: expected, it is the old row) |
| s1 I-2 | key uses `mints_minted()` (model.rs:1358) | slp5_remint_same_card_writes_nothing, mut_p5_close_question_for_the_card, mut_p5_failed_mint_save_tries_again_at_the_next_mint | all 3 FAIL |
| s1 I-4 | delete `&& !self.close_failed` (model.rs:797) | slp4_failed_close_shows_its_text_on_the_other_screen | FAIL |

| s1 I-3 | `on_mint_save` back to `header_save(&app, &c)` (mr-gui save_load.rs:225) | slp5_gui_t24_save_on_any_screen (nix develop) | FAIL (the other 4 new gui rows PASS) |
| s2 I-1 | `self.results = None;` removed from `set_inputs` (restore/draft.rs:82) | slp4_restore_clear_and_load_drop_results | FAIL (`mut_p4_restore_load_drops_a_running_check` still PASSES: the gap was real) |
| s2 I-2 | `start_finish(app, c);` removed from `after_refresh` (mr-gui save_load.rs:315) | slp4_gui_restore_finish (nix develop) | FAIL |

All six rows PASS on 9f94a345 (refugium-view: the 4 view rows run alone and `save_file` whole = 153 passed with my fix; mr-gui: the 5 new gui rows PASS). Each plant was reverted (`git checkout`). So the six Importants close as the findings describe, for the reason the row names. The new defects below are the fold's own (SL-E31's key, SL-E32's text); neither is one of the six.

## Findings

### I-1 (fold; SL-E31 is not true with the real mr): a Mint again that gives the same card still writes a second, undeletable setup when the tip moved between the two presses

- Where: refugium-view/src/saveload/model.rs:1354-1360 (`setup_work`: the key is `records_bytes(&records, false)` plus `cards_minted`; `records` include KIND_KIT_NOTES = `create.save_text()`, items.rs:240) and create/mod.rs:3556 (`same_card` compares set id, digest and strings only; the new Minted, panel included, replaces the old one at :3598).
- Failure (run): mr's kit notes print the tip it minted at (`tip = 324,700, ...`, `slot 0: the @0 path opens at height 324,700`, `--height 324700 --time ...`). I minted `example()` at TIP_HEIGHT, saved it (one setup), then pressed Mint again with the node at TIP_HEIGHT+1 (+600 s; also +6 and +1000 blocks): digest and strings are identical (`digest_same=true strings_same=true`), `kit_same=false`, `cards_minted` stays 1. The key differs only by the notes, so `pending` for `(Some, SetupCreate)` returns `AddSetup` (`differs(&bytes)`), `begin_minted` starts it, and the file gets a second setup of the same card, which has no Delete (SL-9). The autosave path (`autosave_due_with`) does the same. This is exactly s1 I-2's harm, reached by any re-Mint after one new block (a signet/mainnet block is ~10 min) or a reconnect to another tip. The fold's row `slp5_remint_same_card_writes_nothing` passes only because both Mints read one fixed tip, so it cannot see this. SL-E31's text ("a Mint again that gives the same card writes nothing") and the plan row are therefore not what the code does.
- RED row (run as printed on 9f94a345 source: FAIL "a re-Mint of the same card at a later tip saves"; with the fix below: PASS, and `save_file` whole 153 passed). Append to crates/refugium-view/tests/save_file.rs:

```rust
#[test]
fn slp5_remint_same_card_later_tip_writes_nothing() {
    // SL-E31: a Mint again that gives the same card writes nothing, also when a block arrived
    // between the two presses (mr's kit notes carry the tip; the card does not).
    let dir = scratch("p5-remint-later-tip");
    let svc = std_p1b(&dir);
    let path = dir.join("r.dat");
    let mut m = example();
    let mut session = minted_in_file(&svc, &path, &mut m);
    let (first, notes) = (m.minted().unwrap().digest.clone(), m.save_text().unwrap());
    let (mut node, sc) = connected();
    sc.reply(
        Method::GetBlockchainInfo,
        json!({
            "chain": "signet", "blocks": support::TIP_HEIGHT + 1, "headers": support::TIP_HEIGHT + 1,
            "time": NOW + 600, "mediantime": support::TIP_TIME + 600, "initialblockdownload": false,
            "pruned": false, "signet_challenge": "512103ad",
        }),
    );
    let mut core = sc.clone();
    big(|| m.mint(&mut node, &mut core, &FixedClock(NOW + 600), &CardApi)).unwrap();
    assert_eq!(m.minted().unwrap().digest, first, "the same card");
    assert_ne!(m.save_text().unwrap(), notes, "the kit notes carry the new tip");
    assert!(
        !mint_save(&mut session, &m),
        "a re-Mint of the same card at a later tip saves"
    );
    session.close();
    assert_eq!(peek(&svc, &path).len(), 1, "a second setup was written");
}
```

- Fix (run; patch at /scratch/cache/rereview-saveload-p4p5-fold1/fix-keyexcludesnotes.patch): in `setup_work` leave the kit notes out of the key (the key stands for the card; the notes still go into `records`, so the first Mint's notes are what the setup keeps), add `KIND_KIT_NOTES` to model.rs:11's `use super::format::{...}`:

```rust
    let (set_id, records) = items::setup_records(create)?;
    // The kit notes carry the tip of the Mint that printed them: not part of the key (SL-E31).
    let card: Vec<Record> = records.iter().filter(|r| r.kind != KIND_KIT_NOTES).cloned().collect();
    let mut key = records_bytes(&card, false);
    key.extend_from_slice(&create.cards_minted().to_le_bytes());
```

  Also reword `card_held`'s doc (model.rs:1010-1012, "kit notes included") and SL-E31 / plan P5 paragraph: "a Mint again that gives the same card (the kit notes may carry a newer tip) writes nothing; the finished setup keeps the first Mint's kit notes". The alternative (an architect choice if Brian wants the newest notes kept) is a replace-in-place of the setup's notes, which is a larger change; the fix above is the smallest that makes SL-E31 true.

### I-2 (fold; SL-E32 shows advice that cannot be followed on that screen): a failed Close's T17b says "then save again", and Save on the other screen does nothing

- Where: mr-gui/src/save_load.rs:623 (`header_save_for`: `other` = the open item is the other screen's, so `start_save` is not called) against model.rs:797 (`!self.close_failed` now lets T17b through to that screen) and texts.rs:45-46 (T17B "Move or rename it, then save again.").
- Failure (run, GUI): Create's item open (saved window), Restore holds input, holder on Restore presses Close; a folder sits at `<file>.tmp` (SL-E22). Restore's save line reads T17b "...Move or rename it, then save again." The holder moves the folder and presses Save on that screen, as told: nothing is written, the line is unchanged (file bytes identical). Before the fold T8b showed there; the fold replaced it with a remedy that fails as printed on exactly the screen SL-E32 added. (Close again would retry, but the text does not say so; T20's "Save again" cannot reach here: a changed file ends the item.) Likelihood test: fails closed, but a printed instruction fails as printed, so not Minor.
- RED row (run as printed on 9f94a345: FAIL "Save (as the text says) wrote nothing"; with the fix below: PASS; `sl4_one_open_item`, `sl4_open_refused_restore_input`, `sl4_other_screen_unsaved` and `slp3_close_without_saving` still PASS). Append to crates/mr-gui/tests/save_load_behaviour.rs (rename to `slp4_gui_failed_close_other_screen_save_again`):

```rust
#[test]
fn probe_other_screen_failed_close_save_again() {
    // Create's item open; Restore has input; Close pressed on Restore hits a `.tmp` in the way.
    let (app, _dir, path, _knobs) = saved_window("probe_other_save", true);
    rename(&app, "Ann1");
    press(&app, "Back to start");
    press(&app, "Open a setup from its plates");
    app.global::<RestoreBridge>()
        .invoke_edit_card(CARD_TEXT.into());
    let tmp = std::path::PathBuf::from(format!("{}.tmp", path.display()));
    std::fs::create_dir_all(&tmp).unwrap();
    press_id(&app, "StartFlowHeader::header-close");
    settle(&app);
    let b = app.global::<SaveLoadBridge>();
    assert!(b.get_save_line().contains("then save again"), "T17b not shown");
    std::fs::remove_dir(&tmp).unwrap();
    let before = std::fs::read(&path).unwrap();
    press_id(&app, "StartFlowHeader::header-save");
    settle(&app);
    assert_ne!(std::fs::read(&path).unwrap(), before, "Save (as the text says) wrote nothing");
}
```

- Fix (run; patch at /scratch/cache/rereview-saveload-p4p5-fold1/fix-save-on-other-screen.patch): while a failed Close's text shows, Save on either screen tries the open item's save again (SL-7 "at the next Save"); T8b returns once it succeeds (the probe's line reads T8b after the Save). In `header_save_for` (save_load.rs:618-625):

```rust
            // A failed Close's text shows on both screens (SL-E32): its "save again" works on both.
            s.item_open() && s.item_on_restore() != on_restore && !s.close_failed(),
```

  Needs an architect choice, so it is Important and not a plain fix: SL-10 says Save on the other screen "saves nothing and shows T8b"; SL-E32 must add "while a failed Close's text shows, Save on either screen tries the open item's save again", and the plan P4 paragraph and the row get the same sentence. If the architect prefers not to change Save, the only other option is to keep T8b on the other screen when the failure is T17b, which undoes SL-E32 for that text.

### Minor

- M-1: the row `slp4_failed_finish_tried_at_next_save` comment reads "then the finishing the window starts after every redraw" (garbled); the row also calls `begin_save_with(...).or_else(begin_finish)` itself, so it pins the pair the window uses, not the window (the gui path was read: `start_save` returns false, `refresh` then runs `start_finish`; correct).
- M-2: `card_held`'s doc (model.rs:1010-1012) and `setup_work`'s doc say the key is the records' bytes; both go stale with I-1's fix.

### Nit

- N-1: `begin_save_with`'s `self.last_error.is_some() && self.shape == Shape::Restore` also clears `tried` after a plain failed Restore save whose edits were undone; harmless (nothing is due then), only the comment says "failing finishing save".

## Checked and fine

- s1 I-1 flow through the window: `header_save_for` -> `start_save` (None, `tried` cleared) -> `refresh` -> `start_finish` -> `begin_finish`; no loop (a second failure re-sets `tried`); autosave and `close_requested` call `start_save` only when `pending` is Some, so they never clear `tried`.
- s1 I-2 otherwise: `cards_minted` is kept across `parse_draft` like `mints_minted`; a change that clears the card makes `same` None, so the next Mint counts; after a failed Mint save a same-card Mint starts no save (`tried` equals the key) and the next Save (`begin_save_with`, which ignores `tried`) writes it, as SL-E31 says.
- s1 I-3: T24 shows only with no file open, so `header_save_for(false)` always takes the dialog branch with `save_from_restore = false`.
- s1 I-4: SL-E32's code matches its text for both screens; `close_failed` clears on any `start`, `finish_save`, `close` and `end_item`, so T8b returns after the next save.
- Row index, FILTER lines and coverage TSV: every new row name resolves to exactly one test.

Fold accounting: of the findings above 2 I, 2 M, 1 N come from the fold commit 9f94a345 (author architect, Opus, high); 0 C. The six Importants of the previous round are closed.


0 C / 2 I / 2 M / 1 N
