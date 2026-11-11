architect saveload-p4p5-fold2: 6 answered; 2 prior rulings changed (SL-E31 and SL-E32 amended, both the whole-diff architect's own choices)

# Architect: rw#102 fold-1 re-review (0C/2I/2M/1N) and mutant 941:42, folded into one diff

- Head: 8e60338958307b4779458621f252939b60487090 (rw#102, build/saveload-p4p5; = fold 9f94a345 + the re-review report).
- Copy: /scratch/cache/arch-p4p5-fold2/tree (git worktree --detach 8e603389). Targets: .../target (view rows,
  ~/.cargo/bin first) and .../target-gui (gate and gui rows, inside `nix develop .#`). Logs: /scratch/cache/arch-p4p5-fold2/logs.
- Diff: /scratch/cache/arch-p4p5-fold2/fold.diff, sha256 `9f4948c993c0d233f9ff2a4f0358088435e7105242083255c86a448e4615108f`,
  8 files (+158 -24). `git apply --check` on the head worktree: applies.
- Scripts that made it (exact-pair, fail on a non-unique anchor): /scratch/cache/arch-p4p5-fold2/scripts/{src1,docs1,docs2}.py,
  then one wording pair (SL-E32), the coverage/FOLLOWUPS appends, `cargo fmt`. Row runner rows.sh, gate gate.sh.

## Rulings (6)

| Item | Ruling | Part is |
|---|---|---|
| I-1 kit notes in SL-E31's key | Fix accepted: `setup_work` keys on the records other than KIND_KIT_NOTES. ARCHITECT CHOICE (FYI Brian): the finished setup keeps the kit notes of the Mint that wrote it (the first), and the card counts as held for the close question. Why: SPEC_ui §8.3 already keeps a same-card Mint's saved state for the text-file save (SPEC_ui_refugium_wallet.md:4909-4910; create/mod.rs:3558-3564 carries `saved`/`saved_path` over), so the file behaves as the text file does; the first notes name the earlier tip, from which a rescan misses nothing; replace-in-place of the notes would need a new save action. Proven by the row: stored notes == first Mint's text. | code transcribed from the reviewer's patch (rustfmt-shaped); the notes ruling, docs and spec text are mine |
| I-2 "save again" on the other screen | Reviewer's option taken: while a failed Close's text shows, Save on either screen tries the open item's save again (`header_save_for` gains `&& !s.close_failed()`). ARCHITECT CHOICE (FYI Brian). Smaller than a text: one condition, no new constant (a new text would need SL-19's wording review), and T17b's "then save again" is then true on both screens. After that save starts, `start` clears `close_failed` (model.rs:1026), so the other screen reads T8b again, which the row asserts. | code transcribed; the spec text and the T8b assertion are mine |
| M-1 garbled row comment | Fixed: "The header Save (`begin_save_with`), then `begin_finish`, which the window runs after every redraw." | mine |
| M-2 stale docs | Fixed: `card_held` and `setup_work` docs say the key leaves out the kit notes. | mine |
| N-1 comment scope | Fixed in doc and comment ("after a failed save of a Restore draft (a finishing save included)"); code unchanged. | mine |
| Mutant model.rs:941:42 (`&&` to `||`) | Not equivalent, and no kill row. It differs only when nothing is due: it clears `tried`, so a later change that makes the failed bytes due again autosaves them (probe below). That is what SL-7 L309 "autosave tries again at the next change" asks for; the head's skip is the older `tried` rule (model.rs:830, 914). A kill row would pin the less faithful behaviour. Filed deferred-minor `saveload-arch-p4p5-fold2-autosave-back-to-failed` (after v0, DISP line), fails closed (T17 stays shown, the work stays due, the close question asks). | mine |

### Exact spec text (SPEC_gui_save_load_v0.md, in the diff)

- SL-10 (L401-403): "...saves nothing and shows T8b in the save line (while a failed Close's text shows, it tries the open item's save again, SL-E32)."
- SL-11 (L448): "The finished setup keeps its card, digest and kit notes (those of the Mint that wrote it, SL-E31), and a later Mint ..."
- SL-E31 (L571) gains before "Why:": "The kit notes are not part of the card: a Mint again that gives the same card writes nothing when its kit notes name a later tip too, the finished setup keeps the kit notes of the Mint that wrote it, and the card's close question counts the card as held, as SPEC_ui §8.3 keeps a same-card Mint's saved state (at design/SPEC_ui_refugium_wallet.md@origin/main:L4907 "Mint that gives the same card keeps it, as it keeps the card's saved state")." and ends its Why with "mr's kit notes print the tip of the Mint (fold-1 re-review I-1), so a key that held them made every Mint after a new block new work; the first Mint's notes name the earlier tip, from which a rescan misses nothing."
- SL-E32 (L572) gains before "Why:": "While that text shows, Save on either screen tries the open item's save again (§SL-7), in place of §SL-10's (at design/SPEC_gui_save_load_v0.md@origin/main:L390 "saves nothing and shows T8b in the save line"); once that save starts, the screen that is not the open item's reads T8b again (whose Close is beside Save), as after any save." and ends its Why with "; T17b's "then save again" then named a Save that saved nothing on that screen (fold-1 re-review I-2)."
- Both new cites were checked by the spec gate at SL_BASE_REV 9565dc06 (cites 84 -> 86, 0 failures). SL-16 and SL-18 are unchanged (no new erratum number: the two are amended, not added).

### Every text this diff shows, and its control on that screen

The diff adds no text constant. On the screen that is not the open item's, after a failed Close: T17b "then save again"
-> header Save (`StartFlowHeader::header-save`, the row presses it on Restore's screen); T17/T18/T21 carry no instruction;
after that Save, T8B "(Close, beside Save)" -> header Close (`StartFlowHeader::header-close`, which the row pressed on
the same screen). On the open item's own screen nothing changes. Not shown by a row: a second failure of that Save
leaves the other screen on T8b (as SL-10 already rules for any failed save of the other screen's item); its Close tries
again and shows the failure with "Close without saving". Followable, so not filed.

## Plan, coverage, FOLLOWUPS (all mine)

- P4 paragraph: a "Fold 2" sentence (SL-E32 amended, row `slp4_gui_failed_close_other_screen_save_again`); "Earlier rows it
  changes: `slp4_failed_finish_tried_at_next_save` (its comment only, re-review M-1)".
- P5 paragraph: a "Fold 2" sentence (SL-E31 amended, row `slp5_remint_same_card_later_tip_writes_nothing`); "Earlier rows it changes: none".
- Row index +2, FILTER P4 gui and P5 view extended, expected-output +2 rows, DISP +1.
- Coverage TSV: the SL-10 line, the SL-11 "After a Mint, an open Create draft" line and the SL-16 line gain the new rows.
- FOLLOWUPS: 1 deferred-minor (the mutant/autosave corner) and 3 closed (re-review M-1, M-2, N-1).

## Gate (diff applied; gate.sh, `nix develop .#`, cargo 1.92.0, no ~/.cargo/bin first, NEXTEST_TEST_THREADS=8)

- `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0.
- `cargo nextest run --workspace --locked`: 1044 tests run, 1044 passed (1 slow), 16 skipped (fold 1 had 1042; +2 rows).
- `bash ci/code-docs-check.sh`: "ok (266 code files, 579 docs files, 26 listed as code)".
- `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh`: static, green-group P3, P4, P5, P6, P7 each
  "RESULT: 0 failure(s)", exit 0. P4: save_file 10 pass, save_load_behaviour 6 pass; P5: save_file 7, save_load_behaviour 7.
  Spec gate: cites 86, errata 33, 0 failures.
- cargo-mutants not run (controller). Not covered: the Windows clippy step; the mirrored I-2 case (Restore's item
  open, Close on Create's screen) has no row; it goes through the same `header_save_for` condition.

## Working notes (appended as found)

- I-1 notes check (read, then run below): Create's own text-file save keeps `saved`/`saved_path` across a
  same-card Mint (create/mod.rs:3558-3564 `same_card` -> `saved = same.is_some_and(|m| m.saved)`), and SPEC_ui
  §8.3 (SPEC_ui_refugium_wallet.md:4909-4910) says "a Mint that gives the same card keeps it, as it keeps the
  card's saved state". So with the key excluding kit notes the setup keeps the FIRST Mint's notes, which matches
  how the text-file save already treats a same-card Mint. The first notes name the earlier tip, the safer one
  (a rescan from an earlier height misses nothing).
- I-2 texts that can show with `close_failed` true: `close_failed = self.file.is_some()` (model.rs:1289), so T20
  (file dropped, model.rs:1063-1079) never shows with it; T17, T17b, T18, T21 can. Only T17b carries an
  instruction ("then save again"). T8b (texts.rs:95) says "Close ... (Close, beside Save)".
- RED on head source (tests of the diff, src = 8e603389; logs/red2-*.txt):
  - `slp5_remint_same_card_later_tip_writes_nothing` FAIL save_file.rs:6886 "a re-Mint of the same card at a later tip saves".
  - `slp4_gui_failed_close_other_screen_save_again` FAIL save_load_behaviour.rs:2090 "Save (as the text says) wrote nothing".
  - The other 9 listed rows (slp5_remint_same_card_writes_nothing, slp4_failed_finish_tried_at_next_save,
    slp4_failed_close_shows_its_text_on_the_other_screen, mut_p5_close_question_for_the_card,
    mut_p5_failed_mint_save_tries_again_at_the_next_mint, sl4_one_open_item, sl4_open_refused_restore_input,
    sl4_other_screen_unsaved, slp3_close_without_saving) PASS.
- GREEN with the diff (logs/green-*.txt): view 6/6 PASS, gui 5/5 PASS (the new gui row also asserts Restore's line
  reads T8B after the Save and `close_failed` is false).
- Mutant model.rs:941:42 (`&&` -> `||` in `begin_save_with`; line 942 with this diff, same code). Probe (scratch
  test `probe_mutant_941`, not in the diff): Create item, autosave of D fails (T17, tried = D), input back to the
  written state W (nothing due), Save (starts nothing), input to D again. Fold source: `autosave_due_with` = false,
  due = true, line T17. Mutant planted: `autosave_due_with` = true. Probe and plant reverted (cp of the fix copies).
  The other mutant case (Restore draft, last_error None, tried Some, nothing due) is the same class: `tried` is
  compared only against due bytes (model.rs:830, 914, 958, 979), so the mutant differs only when a later change
  makes the failed bytes due again, and then it autosaves them.
- After `cargo fmt` reflowed the two new rows, RED was re-run on head source (logs/red3-*.txt): the view row FAILs at
  save_file.rs:6890 "a re-Mint of the same card at a later tip saves"; the gui row FAILs at
  save_load_behaviour.rs:2093 "Save (as the text says) wrote nothing". The other 9 rows pass.

## Essential files

- crates/refugium-view/src/saveload/model.rs:925-950 (begin_save_with), 1010-1022 (card_held), 1350-1372 (setup_work)
- crates/mr-gui/src/save_load.rs:616-634 (header_save_for)
- crates/refugium-view/tests/save_file.rs:6722-6760, 6861-6906
- crates/mr-gui/tests/save_load_behaviour.rs:2068-2100
- design/SPEC_gui_save_load_v0.md:401-403, 446-449, 571-572
- design/PLAN_gui_save_load_v0.md:515-525, 536-547, 709, 918, 1188
- design/FOLLOWUPS.md: the last 4 entries

Counts: 0 STOP; 2 I fixed (re-review I-1, I-2); 2 M + 1 N fixed inline; 1 mutant graded (not killed, filed deferred-minor with DISP); 2 RED rows (both FAIL on head, PASS with the diff); 2 ARCHITECT CHOICE (SL-E31 notes kept, SL-E32 Save retries).
