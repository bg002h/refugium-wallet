architect saveload-p4p5-rulings: 6 answered; 2 prior rulings changed (SL-E24a's T20 on the start screen after a Delete is now T20b; SL-E27's Why is scoped to the list before SL-E29)

No Critical, no Important, no STOP. Head e4887db48b9fc7db2f91d02adf76127b395c4d78. Everything below was run in the
scratch copy /scratch/cache/arch-p4p5-rulings/tree (a `git archive` of the head, its own CARGO_TARGET_DIR), never in
the worktree. **The fold is one diff:** /scratch/cache/arch-p4p5-rulings/ruling.diff (684 lines, sha256
90cb335a82020d2c5591a0511ef0f86aa900453fc84bc37c2b25cf4f8519ff5d), `git apply --check` clean on the worktree at
e4887db4. It changes 8 files (+245 -50): the two test files, model.rs, texts.rs, the spec, the plan, the coverage TSV
and FOLLOWUPS. Apply it as given (a transcription fold). Then run the mutation gate (production Rust changes) and
one whole-diff review.

## Part A: the three out-of-list test edits (technical; ruled: keep all three)

**A1 `slp1_gui_export_refuses_open_file`: keep both edits, plus one added assert.** From P5 the Mint holds the card
in the open file (SL-11), so no close question can show (SL-E19). The old "Close asks the close question" clause
cannot hold any more, and the bytes compare replaces `file_draft` because the item is now a finished setup.
Plants (in the scratch copy, at save_load_behaviour.rs):
- P-A1: a refusal writes text over work.dat. Result: FAIL at :817 (size).
- P-A1b: the same size, one byte bumped. Result: FAIL at :818, the 7f3d495 bytes assert.
- P-A6: a refusal closes the open file. Result: FAIL at :814.
- **P-A2: a refused export saves the card as a text file elsewhere** (`<name>.plant`), so the card counts as saved.
  **The head row PASSES: a survivor.** Before P5 the close-question clause caught this.

Graded Minor: a test gap, fixed in the diff. The diff adds, after the loop's `settle(&app);`:
`assert_eq!(b.get_saved_to(), "", "a refused export counted as a save");`. Under P-A2 it fails at :819 (left
"Saved to …/link.plant."). On clean code it passes.

**A2 and A3 `walk1_n3_text_clear_of_buttons` and `round_screens_keyboard`: keep (round_screens.rs:565-570).** In
SL-11, a Mint with no file open asks T24, and the tour answers it with "Not now". Plants:
- P-A3: `mint_not_now` does nothing. Both rows FAIL (:1098; :6135, 11 overlap lines).
- P-A4: the to-do title is boxed 140 px tall in a 24 px Rectangle. n3 FAILs: "Create step 4, Minted at 1512x1230:
  Text "To do before the first deposit" … overlaps".
- P-A5: an accessible button Tab cannot reach. The keyboard row FAILs: "Create step 4, Minted: Tab did not reach
  every control once; missed ["Button "Plant P-A5" …"]".

All plants were reverted.

**The plan text (in the diff).** In P5's paragraph, after "…`sl3_close_card_question` (Mint then Close asks
nothing), as SL-E19 says", add: "; `slp1_gui_export_refuses_open_file` (the open file's bytes are read, not a draft,
and Close asks nothing: a refused export is read on the Minted page's "Saved to" line, which stays empty), as SL-E19
and SL-11 say; `walk1_n3_text_clear_of_buttons` and `round_screens_keyboard` (the tour answers T24's question with
"Not now" after Mint, with no file open, then checks the Minted page and the question dialog), as SL-11 says". In the
row's Expected cell, "Go back, then Close asks the close question, not T15 or T16 (SL-E23);" becomes "Go back, then
(from P5) the Minted page's "Saved to" line stays empty and Close asks nothing (SL-E23, SL-E19);".

## Part B: Brian's three rulings (exact texts are in ruling.diff; the key ones are quoted here)

**B1 Delete wordings (SL-E28; texts T17c, T20b).**
- New constants, appended after `T28` in texts.rs:
  - `T17C` = "Not deleted: something is in the way at <path>. Move or rename it, then delete again."
  - `T20B` = "Not deleted: <file name> changed or moved since it was opened. Open it again, then delete."
- These are Brian's words as given (Brian is the source, so no SL-19 entry is needed).
- Code: `finish_save` picks `if deleting { T20B } else { T20 }`. For `TmpInTheWay` it fills
  `in_the_way_as(if deleting { T17C } else { T17B }, &path)`.
- T17, T18 and T19 give no save advice and are unchanged.
- T21 cannot occur on a Delete. format.rs:409-421 refuses only a total above RECORDS_MAX, and a Delete only removes
  records from a body that was read.

Spec, SL-9 "Delete", after "(SL-E24a).": "A failed Delete's texts ask for a Delete, not a save (SL-E28): in place of
T17b it shows T17c "Not deleted: something is in the way at <path>. Move or rename it, then delete again." (its
`<path>` the `.tmp`, as T17b's), and in place of T20 it shows T20b "Not deleted: <file name> changed or moved since
it was opened. Open it again, then delete.""

Erratum: "- **SL-E28 (Brian 2026-11-10, whole-diff P3 s2 M6).** §SL-9 "Delete" (at
design/SPEC_gui_save_load_v0.md@origin/main:L352 "saves at once; the list stays.") gains: when the save that removes
the item fails, T17b's and T20's save advice is not shown; T17c "…" (its `<path>` the `.tmp`, as T17b's) shows in
place of T17b, above the list's rows, and T20b "…" shows in place of T20, on the start screen once the list closes
(SL-E24a); T17, T18 and the rest of SL-E24a are unchanged. Why: Brian, 2026-11-10: "Delete wordings"; neither the
list nor the start screen has a Save control, so "save again" could not be done there."

RED row `slp3_delete_failure_texts` (view, P3), run against the head code plus the two constants only:
FAIL save_file.rs:4668, left "Not saved: something is in the way at …/way.dat.tmp. Move or rename it, then save
again.". The row covers three cases:
1. A folder sits at `.tmp`: three rows stay, T17c shows, the folder is left and nothing is written.
2. The folder is removed: Delete works and T17c clears.
3. The file is renamed away: the list closes, the lock is free, T20b "Not deleted: way.dat changed …" shows, and
   neither path is written.

Tests that change:
- `sl3_delete_draft` now reads T20B. RED: FAIL :4625, left "Not saved: changed.dat …".
- mr-gui `slp3_gui_failed_delete` now reads T20B. RED: FAIL :1497 "no T20b on the start screen".
- `slp1_texts_match_spec` gains ("T17c", T17C) and ("T20b", T20B). RED: FAIL :3447 "T17c: no `T17c "` in the spec".

**B2 `OneDrive-` (SL-E29).**
- Code: `names_sync_service` matches either prefix of `[b"OneDrive - ", b"OneDrive-"]`, ignoring ASCII case.
- Spec, SL-12: "begins `OneDrive - `, or is" becomes "begins `OneDrive - ` or `OneDrive-` (SL-E29), or is".

Erratum: "- **SL-E29 (Brian 2026-11-10, whole-diff P6+P7 s1 M2).** §SL-12 (at
design/SPEC_gui_save_load_v0.md@origin/main:L448 "begins `OneDrive - `") gains `OneDrive-`: a piece that begins
`OneDrive-`, without ASCII case (macOS OneDrive's folder `OneDrive-<Org>`, `OneDrive-` alone included), names a sync
service as SL-E25 rules for every listed name, outside `CloudStorage` too; `OneDrive -Work` (no space after the dash)
still names none, the leftmost-match rule is unchanged (a path under `CloudStorage` still shows `CloudStorage`), and
T25's text is unchanged; SL-E27's Why (`OneDrive-<Org>` matched no listed name) describes the list before this
erratum. Why: Brian, 2026-11-10: "Yes, warn"; a holder saving in a stand-alone `OneDrive-<Org>` folder saw no T25."

RED row `slp6_onedrive_dash_folder` (view, P6): FAIL :4160, left None, right Some("OneDrive-Work"). The row covers:
- Casings of `OneDrive-…`, and `OneDrive-` alone, match.
- `C:\Users\a\OneDrive-Contoso\w.dat` gives `OneDrive-Contoso`.
- `CloudStorage` stays the leftmost match.
- None of these match: MyOneDrive-Work, OneDrive_Work, OneDriveWork, the U+2010 and U+2013 dashes, `OneDrive -Work`,
  ` OneDrive-Work`, or a file named OneDrive-Work.

Test that changes: `slp6_sync_component_list` drops "OneDrive-Work" from its list of non-matches, and its comment now
reads "Not substring matches; `OneDrive -` begins neither `OneDrive - ` nor `OneDrive-`." Brian's flip is asserted by
the new row.

**B3 zxcvbn wording (SL-E30; no behaviour change).**
- Spec, SL-13: "or scores below 3 in zxcvbn," becomes "or zxcvbn 3.1.1's score (its first 100 characters) is below
  3 (SL-E30),".
- The version is checked against Cargo.lock ("3.1.1") and the zxcvbn 3.1.1 source, lib.rs:163-165 "Only evaluate the
  first 100 characters", `password.chars().take(100)`.

Erratum: "- **SL-E30 (Brian 2026-11-10, whole-diff P6+P7 s1 N1).** §SL-13 (at
design/SPEC_gui_save_load_v0.md@origin/main:L455 "scores below 3 in zxcvbn") becomes "zxcvbn 3.1.1's score (its first
100 characters) is below 3": the score is that of the zxcvbn release the build locks, which reads only a password's
first 100 characters, so a weak 100-character start shows T26 or T27 whatever follows; the length rule and SL-E26 are
unchanged, and the behaviour is unchanged. Why: Brian, 2026-11-10: "Document it"; the text said nothing of the
100-character limit."

RED row `slp7_zxcvbn_first_100` (view, P7) checks three things:
- SL-13's own section (not only its erratum) holds "zxcvbn <v>'s score (its first 100 characters)", where `<v>` is
  read from Cargo.lock.
- 100 `a` then `QQ7#vK9!pZ2x` is weak.
- `QQ7#vK9!pZ2x` then 100 `a`, and `QQ7#vK9!pZ2x` alone, are not weak.

Run against the head spec: FAIL :4302 'SL-13 lacks "zxcvbn 3.1.1's score (its first 100 characters)"'.

**Plants on the GREEN copy (each reverted):**

| Plant | Result |
|---|---|
| PB1: T17B and T17C swapped | slp3_delete_failure_texts FAIL :4671, slp1_tmp_in_the_way_t17_names_it FAIL :3349 |
| PB5: T20 and T20B swapped | sl1_file_changed :1880, sl3_delete_draft :4628, slp3_delete_failure_texts :4688 all FAIL |
| PB2: `OneDrive-` matched as a substring | slp6_onedrive_dash_folder FAIL :4186 (Some("MyOneDrive-Work")) |
| PB3: the last 100 characters scored | slp7_zxcvbn_first_100 FAIL :4306; slp7_weak_rule and sl7_weak_password still pass |
| PB4: SL-13 body says 3.1.0 (erratum left saying 3.1.1) | slp7_zxcvbn_first_100 FAIL :4302 |

**Plan and gate (in the diff):**
- New index rows, and a FILTER P3/P6/P7 row for each.
- Rows-table entries with their Catches cells.
- `ERRATA SL-E28 P3`, `ERRATA SL-E29 P6`, `ERRATA SL-E30 P7`.
- QUOTE lines SL-E28, SL-E29 and SL-E30. Against the head spec the checker gives 7 failures (3 coverage quotes,
  ERRATA "only plan", 3 QUOTEs).
- Names: the P3 Texts bullet gains T17C and T20B; P6's synced_component gains `OneDrive-`.
- The P3, P6 and P7 paragraphs each gain a line "SL-E2n … lands with the fold on the P4+P5 branch … Earlier rows it
  changes".
- `slp1_texts_match_spec`'s Expected cell now reads "Each of the 32 texts …". It was stale at 24 before.
- Coverage TSV: SL-9 Delete, SL-12 and SL-13 gain their rows and errata, and three new SL-16 lines.
- Spec: three new SL-16 rows (`| Brian's Delete wordings, whole-diff P3 s2 M6 | Yes: SL-E28 |`, and likewise for
  SL-E29 and SL-E30). SL-18 item 2 now reads "SL-E1 to SL-E30" and gives the phases.

**DISP lines become apply lines:**
- `DISP saveload-whole-diff-p3-s2-m6 apply P3 Brian 2026-11-10 "Delete wordings": T17c and T20b replace T17b and T20
  after a failed Delete (SL-E28; row slp3_delete_failure_texts)`
- `DISP saveload-whole-diff-p6p7-s1-m2 apply P6 Brian 2026-11-10 "Yes, warn": a piece beginning `OneDrive-` names a
  sync service (SL-E29; row slp6_onedrive_dash_folder)`
- `DISP saveload-whole-diff-p6p7-s1-n1 apply P7 Brian 2026-11-10 "Document it": SL-13 says "zxcvbn 3.1.1's score
  (its first 100 characters)" (SL-E30; row slp7_zxcvbn_first_100)`

**FOLLOWUPS closure lines.** In each of the three entries, "Status: deferred-minor" becomes "Status: closed". The
Owning phase becomes P3, P6 or P7, each with "(fold on the P4+P5 branch)". Each entry then gains:
- m6: `- Closed: the architect-saveload-p4p5-rulings fold: Brian 2026-11-10 "Delete wordings"; SL-E28, T17c and T20b
  in place of T17b and T20 after a failed Delete; row slp3_delete_failure_texts; sl3_delete_draft and
  slp3_gui_failed_delete read T20b.`
- m2: `- Closed: the architect-saveload-p4p5-rulings fold: Brian 2026-11-10 "Yes, warn"; SL-E29, a piece beginning
  `OneDrive-` names a sync service; row slp6_onedrive_dash_folder; slp6_sync_component_list drops `OneDrive-Work`
  from its none list.`
- n1: `- Closed: the architect-saveload-p4p5-rulings fold: Brian 2026-11-10 "Document it"; SL-E30, SL-13 says
  "zxcvbn 3.1.1's score (its first 100 characters)", behaviour unchanged; row slp7_zxcvbn_first_100.`

The folder may replace "the architect-saveload-p4p5-rulings fold" with the fold's sha.

**Lockstep: none.**
- There is no GUI manual; the toolkit manual covers only mr and md-cli.
- SPEC_ui has no T17b, T20, OneDrive or zxcvbn text.
- IMPLEMENTATION_PLAN_mr_gui_v1.md:330 defers to §SL-13 and needs no change.

## GREEN on the scratch head (all of ruling.diff applied)

- refugium-view: 652 passed, 1 skipped (run again after the last commit, same result).
- mr-gui: 299 passed, 15 skipped.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`: exit 0.
- `cargo fmt --all --check`: exit 0.
- `FOLLOWUPS=design/FOLLOWUPS.md SL_BASE_REV=9565dc06 scripts/plan-saveload-gate.sh static`: exit 0 (138 rows, 128
  units, 43 dispositioned, 30 errata, 10 QUOTE; spec gate cites 82, errata 31, 0 failures; self-test and red proofs ok).
- Not run here: the mutation gate, and CI's other jobs.

## Observations (not gating)

- Nit: the SL-12 body still omits `CloudStorage`, which SL-E27 adds only in its erratum. This was already so before
  the fold. Suggest a FOLLOWUPS deferred-minor; the diff leaves it.
- The new rows sit in landed groups P3, P6 and P7, so `plan-saveload-gate.sh red P3/P6/P7` now counts one more row
  each. That gate mode is history for landed groups.

## Essential files

- /scratch/cache/arch-p4p5-rulings/ruling.diff (all of it)
- crates/refugium-view/src/saveload/model.rs:155-163, 200-221, 1023-1085 (scratch head)
- crates/refugium-view/src/saveload/texts.rs:85-92
- crates/refugium-view/tests/save_file.rs:4147-4195, 4282-4317, 4556-4700
- crates/mr-gui/tests/save_load_behaviour.rs:768-865, 1467-1500
- design/SPEC_gui_save_load_v0.md:352-362, 458-468, 566-568, 623-625, 651
- design/PLAN_gui_save_load_v0.md:219-224, 500-545, 1121-1127, 1170-1176

Counts: 0 Critical, 0 Important, 1 Minor (A1 survivor, fixed in the diff), 1 Nit (SL-12 body lacks CloudStorage); 0 STOP; 6 questions answered.
