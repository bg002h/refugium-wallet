architect saveload-p4p5-wholediff: 23 answered; 0 prior rulings changed (the builder's P5 decision 4 is overruled; it was a builder choice, not an architect ruling)

# Architect: save/load P4+P5 whole-diff r1 (s1 + s2) folded into one diff

- Head: 7b086d17caf19c0750e514835266c6cb844acb32 (rw#102, build/saveload-p4p5).
- Copy: /scratch/cache/arch-p4p5-wholediff/tree (git worktree --detach), with CARGO_TARGET_DIR /scratch/cache/arch-p4p5-wholediff/target. Logs are in /scratch/cache/arch-p4p5-wholediff/logs.
- Diff: /scratch/cache/arch-p4p5-wholediff/fold.diff, sha256 `68ffc7e6de5dd145fde313c921d19376c4eb1af7ad09c46e0b8a77298f585ada`. It touches 10 files (+618 -30). `git apply --check` on the head: it applies.
- Inputs: whole-diff-saveload-p4p5-s1.md (4 I, 2 M, 1 N) and whole-diff-saveload-p4p5-s2.md (2 I, 11 M, 3 N).

## Rulings (23)

| Item | Ruling | Part is |
|---|---|---|
| s1 I-1: a failed finishing save cannot be tried again | Fix accepted. `begin_save_with`, with nothing due after a failed Restore save, clears `tried`, so `begin_finish` tries the save again at the next Save. This is SL-7 "at the next Save" as written: no erratum. | the s1 fix, transcribed |
| s1 I-2: a re-Mint writes another, undeletable setup | Fix accepted. ARCHITECT CHOICE (FYI Brian): a Mint again that gives the same card writes nothing (spec erratum SL-E31, P5). The setup key counts `CreateModel::cards_minted` (the Mints that gave a new card) in place of `mints_minted`. | fix transcribed; ruling and SL-E31 are my own |
| s1 I-3: T24's Save on Restore's screen saves Restore's draft | Fix accepted. `on_mint_save` calls `header_save_for(.., false)`, so Create's work is saved on any screen. SL-11 already says "Save is the first-save flow ... saving a finished setup": no erratum. | transcribed |
| s1 I-4: a failed Close on the other screen shows T8b | Fix accepted (`!self.close_failed` in the OtherItem arm). ARCHITECT CHOICE (FYI Brian): the failure's text wins over T8b on both screens (spec erratum SL-E32, P4). SL-9's "the screen stays, with the failure's text" conflicted with SL-10's "that screen's save line reads T8b". | fix transcribed; SL-E32 is my own |
| s1 M-1, M-2 | Parked after v0 (FOLLOWUPS). Both fail closed, per the reviewer's conditions. | own |
| s1 N-1 | Fixed inline: the comment names Create's work. | transcribed (its wording is mine) |
| s2 I-1: Close or a load leaves the old Check showing (test gap) | The reviewer's row is kept as indexed row `slp4_restore_clear_and_load_drop_results`. | row transcribed; the name is my own |
| s2 I-2: SL-10 Finishing has no row through the window | The reviewer's row is kept as indexed row `slp4_gui_restore_finish`. | row transcribed; the name is my own |
| s2 M-5 (`route_changed`), M-8 (the "\n" separator) | Their rows are kept as `mut_p4_gui_route_change_refreshes_the_save_line` and `mut_p5_two_string_card_opens_in_restore` (unindexed kill rows, as the builder's mut_ rows are). | rows transcribed; names my own |
| s2 M-1 (the T16_RESTORE arm) | New row `mut_p5_close_question_restore_work_and_card`. | own |
| s2 M-2, M-6 (T24 labels; Not now after Save then Go back), N-3 | New row `mut_p5_gui_t24_buttons_and_go_back`. | own |
| s2 M-3 (where T23 shows) | New row `mut_p5_gui_t23_on_the_mint_page_only`. | own |
| s2 N-1 (tour sentence) | The plan's P5 sentence is reworded: `round_screens_keyboard` checks the dialog, and walk1_n3 skips it (round_screens.rs:6122). | own |
| s2 M-4, M-7, M-9, M-10, M-11, N-2 | Parked after v0 (FOLLOWUPS, with a DISP line for each). None is a cheap arm row: a timing row, two close-question rows, an unreachable kind, a hand-built item with no name, and a field the public API does not show. N-2 is informational. | own |

**ARCHITECT CHOICE (FYI Brian), SL-E31.** Pressing Mint again on the Minted page with no change that cleared the card gives the same card. That press writes nothing, and no second finished setup appears. A Mint after a change that clears the card still adds a second setup, as SL-11 says. After a failed Mint save, a same-card Mint again starts no save; the next Save writes it (SL-7). Why: finished setups have no Delete, so every stray press would leave a byte-identical row the holder can never remove.

**ARCHITECT CHOICE (FYI Brian), SL-E32.** While a failed Close's text shows, Create's and Restore's screens both show that text in place of T8b, beside "Close without saving".

## Diff parts

1. Source (s1 all-fixes.patch, minus its two probe_s1_* tests):
   - model.rs: `save_line_for` (I-4), `begin_save_with` (I-1), `setup_work` (I-2).
   - create/mod.rs and draft.rs: `cards_minted` (I-2).
   - mr-gui save_load.rs: `header_save_for` (I-3) and the N-1 comment.
   - The doc comments are mine.
2. Rows:
   - s1's slp4_failed_finish_tried_at_next_save, slp5_remint_same_card_writes_nothing, slp4_failed_close_shows_its_text_on_the_other_screen and slp5_gui_t24_save_on_any_screen.
   - s1's edits to mut_p5_failed_mint_save_tries_again_at_the_next_mint and mut_p5_close_question_for_the_card.
   - s2's four rows (renamed).
   - My three mut_ rows.
   - `cargo fmt` reflowed three test asserts.
3. Spec: SL-10 and SL-11 inline marks "(SL-E32)" and "(SL-E31)", the SL-15 bullets SL-E31 and SL-E32 (cites at @origin/main L432-L433 and L391-L392), an SL-16 row, and SL-18 item 2 (SL-E1 to SL-E32; E32 with phase 4, E31 with phase 5). All of this is my own.
4. Plan:
   - The D-5 table gains `cards_minted`.
   - P4 gets an SL-E32 paragraph and P5 an SL-E31 paragraph, each listing its rows and "Earlier rows it changes" (P5: the two mut_p5 rows above; P4: none).
   - 6 row-index entries, 4 FILTER lines extended, and 6 expected-output rows.
   - The lines `ERRATA SL-E31 P5`, `ERRATA SL-E32 P4`, two QUOTE lines and 8 DISP lines.
   - The N-1 sentence.
   - All of this is my own.
5. Coverage TSV: the new rows are added to the SL-7 (x2), SL-9 Close, SL-10 (x3) and SL-11 (x2) lines, plus one SL-16 line. Own.
6. FOLLOWUPS: 17 entries are appended. 8 are deferred-minor ("Owed" is the reviewer's text verbatim; owning phase after v0). 9 are closed by this fold. Own.

## RED, GREEN and plants (run, not pinned)

- RED on head source (the fold's tests, source at 7b086d1; logs/rows-head.txt). Each FAILs:

  | Row | Where | Assertion |
  |---|---|---|
  | slp4_failed_close_shows_its_text_on_the_other_screen | save_file.rs:6788 | left OtherItem, right Failed("... injected write failure.") |
  | slp4_failed_finish_tried_at_next_save | :6743 | "Save again does nothing after a failed finishing save" |
  | slp5_remint_same_card_writes_nothing | :6759 | "a re-Mint of the same card saves" |
  | mut_p5_close_question_for_the_card | :6574 | left Some("Close Refugium? The card is not saved anywhere.") |
  | mut_p5_failed_mint_save_tries_again_at_the_next_mint | :6513 | `assert!(session.begin_minted(..).is_none())` failed |
  | slp5_gui_t24_save_on_any_screen | save_load_behaviour.rs:1738 | "a finished setup", left 2, right 3 |

- GREEN with the diff: logs/rows-fix.txt has 8/8 view and 5/5 gui rows passing. The full nextest run below includes every row.
- Test-gap and kill rows pass on the head and FAIL under a plant in the real code. Each run is one exact edit, then the plant is reverted; logs/plant-P*.txt. Afterwards `git status crates` was clean.

  | Plant | Edit | Row that FAILs | Where |
  |---|---|---|---|
  | P1 | drop draft.rs `self.results = None` | slp4_restore_clear_and_load_drop_results | :6049 |
  | P2 | GUI `begin_finish` gives None | slp4_gui_restore_finish | :2041 |
  | P3 | drop shell.rs `route_changed` | mut_p4_gui_route_change_refreshes_the_save_line | :2057 |
  | P4 | items.rs join(" ") | mut_p5_two_string_card_opens_in_restore | :6843 |
  | P5 | model.rs arm gives T16 | mut_p5_close_question_restore_work_and_card | :6607 |
  | P6 | create.slint T23 guard dropped | mut_p5_gui_t23_on_the_mint_page_only | :1925 |
  | P7 | label "Keep" | mut_p5_gui_t24_buttons_and_go_back | :1942 |
  | P8 | on_mint_save without mint_not_now | mut_p5_gui_t24_buttons_and_go_back | :1948 |

## Gate (diff applied; gate.sh, nix develop .#, cargo 1.92.0, no ~/.cargo/bin first)

- `cargo fmt --all --check`: exit 0.
- `cargo clippy --workspace --all-targets --locked -D warnings`: exit 0.
- `cargo nextest run --workspace --locked`: 1042 tests run, 1042 passed (1 slow), 16 skipped. The prior fold had 1031; this diff adds 11.
- `bash ci/code-docs-check.sh`: "ok (266 code files, 577 docs files, 26 listed as code)". gate.sh first called it without `bash`, got exit 126 because the file mode is 100644, and it was rerun as CI does.
- `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh`: static and green-group P3, P4, P5, P6 and P7 each print "RESULT: 0 failure(s)" with exit 0.
  - P4: save_file 10 pass, save_load_behaviour 5 pass.
  - P5: save_file 6 pass, save_load_behaviour 7 pass.
- Spec gate (inside static, SL_BASE_REV 9565dc06): 84 cites, 33 errata, 0 failures.
- cargo-mutants was not run (the controller runs it).

## Notes for the controller

- The row name `mut_p5_failed_mint_save_tries_again_at_the_next_mint` now covers "at the next Save" (s1's edit). It is kept to avoid churn, and its comment says so.
- Not covered:
  - the Windows clippy step of the full `plan-saveload-gate.sh` (only static and green-group were run, per the brief);
  - a cards_minted key for a draft loaded after a Mint (the existing slp1_draft_load_drops_old_mint covers that the old Mint is dropped).

## Essential files

- crates/refugium-view/src/saveload/model.rs:784-800, 925-960, 1349-1361
- crates/refugium-view/src/create/mod.rs:638-643, 3550-3562, 4130-4138; crates/refugium-view/src/create/draft.rs:270-276, 324-328
- crates/mr-gui/src/save_load.rs:218-226, 610-625
- crates/refugium-view/tests/save_file.rs:6041-6062, 6491-6519, 6566-6625, 6723-6850
- crates/mr-gui/tests/save_load_behaviour.rs:1893-1955, 2000-2075
- design/SPEC_gui_save_load_v0.md: SL-10 "Only one item" paragraph (~L403), SL-11 (~L445), SL-15 SL-E31 and SL-E32, SL-16 last row, SL-18 item 2
- design/PLAN_gui_save_load_v0.md: P4 and P5 paragraphs (~L509-541), row index P4/P5, FILTER P4/P5, expected-output P4/P5, ERRATA/QUOTE/DISP tails
- design/FOLLOWUPS.md: the saveload-whole-diff-p4p5-* entries at the end

Counts: 0 STOP; 6 C/I fixed (s1 4 I, s2 2 I); 7 Minor/Nit closed by rows or text (s2 M-1, M-2, M-3, M-5, M-6, M-8, N-1) plus 2 more closed (s2 N-3 by the same row, s1 N-1 by the comment); 8 parked to FOLLOWUPS with DISP lines; 2 ARCHITECT CHOICE (SL-E31, SL-E32).
