architect saveload-spec-r2-fold: 12 answered; 1 prior rulings changed

Architect pass on review r2 (design/agent-reports/review-saveload-spec-r2.md, 0C/3I/7M/2N) of
design/SPEC_gui_save_load_v0.md @763edf7 (rw#80). "Walk" = coordinator journeys/walk-save-load-2026-11-07.md.
Code facts checked @763edf7 (cites below). Nothing here needs Brian.

## Answers

**I-1 (undefined "due save"): ACCEPT the reviewer's text.** Walk L12-13 ("please help me to not lose
my work"). Without it, §SL-9's "If that save fails, "Close" ends nothing" (r1 fold) can be met by a
build that clears its dirty flag on a write attempt. Exact text is the reviewer's (Edit 3). TRACE:
the reviewer's sl3_close_save_fails clause (Edit 9), plus a phase-1 clause on sl1_close_due_save
(Edit 8), because the definition is §SL-4's (phase 1) and the window close relies on it too.

**I-2 part 1 (T8b vs the list): REPLACED, merged with part 2.** The reviewer's text is right in
substance, but part 2 changes the same sentence, so one replacement does both (Edit 5): the condition
becomes "while a file is open and an item is open", which leaves "no open item" to the list sentence
before it with no exception clause.

**I-2 part 2 (T8b's remedy on the start screen): RULED (b), a start-screen text, T8c.** Checked:
T8 is only ever shown under "Open saved work" on the start screen (§SL-5 L246-249), and the start
screen has no header at all (crates/mr-gui/ui/start.slint:8-49: brand, kicker, three buttons;
shell.slint:306-316 gives it no StartFlowHeader). So T8b's "(Close, beside Save)" fails as printed in
its only T8 place. T8c: "Close the work open in this window first: choose Create a setup to return
to it, then press Close beside Save." (Restore form from phase 4: "Open a setup from its plates";
checked runnable: shell.slint:309 "Create a setup" returns to the kept Create, §SL-6 L281;
restore_round.rs:129-136 `opened` keeps Restore's inputs and only resets the step). Why (b): correct
first, both are correct only once fully specified, and (a) needs more: a start-screen "Close" (a new
layout element where none exists), a place for its failure text (the start screen has no save line,
the I-1 case), and still a start-screen form of T8b, since "beside Save" is false there too. (a) also
ends an item the holder cannot see from the start screen; (b) shows the work before Close
(minimize-user-work: survive a stray click). (a) saves one press on a rare path (Back to start, then
another item); basic-first and the smaller build decide. T8b keeps its phase-4 save-line uses
(§SL-10), where Close is beside Save. TRACE row renamed sl3_t8c_with_open_item (Edit 9) and the
Restore form tested on sl4_one_open_item (Edit 10). T8c and its Restore form go on §SL-19 (Edit 14).
Prior ruling changed: my r1 Edit 5 (T8b as the start-screen refusal); reason: unrunnable printed text.

**I-3 ("steps 1 to 3" misses Build my own's step 4): REPLACED (tightened).** The reviewer's "A change to
any of the draft's steps (§SL-0) after Mint (one that clears the card" reads as "every change on those
steps clears the card", which is false: `set_first_word_tick` (create/mod.rs:3464-3475, "no change after
Minted") and a detail-level switch that moves no step-1 input (mod.rs:814-830) leave the card. What
clears it is `changed()`, which calls `clear_card()` unconditionally (mod.rs:665-690, :685), and a
step-4 key edit reaches it (`edit_key`, mod.rs:2413-2422, `changed(false)`). So the trigger is named as
the card clearing, step 4 named, and a non-clearing change written as writing nothing (Edit 7). TRACE:
the reviewer's Build-my-own clause plus a first-word-tick clause (Edit 12).

## Minors and nits

Folded now (one-line exact): M-1 (Edit 2: "§SL-4, T6", the stable id, not a check number that r1
renumbered); M-2 (Edit 4: §SL-6 points at §SL-10's other-screen case); M-7 (Edit 13: phase-5 row
sl5_create_finished_setup_name); N-1 (Edits 6, 11: the defined terms quoted, not renamed, so §SL-0 still
defines them); N-2 (Edit 1: cite widened to L526-L545, checked: L540-L543 are the folder's `sync_all`).
Filed deferred-minor (Edit 15): M-3, M-4, M-5 (phase 1), M-6 (phase 3; taking it up is a product choice,
recorded in the entry, not decided).

Wording-review list: new texts T8c and its Restore form (Edit 14). No other new wording: Edits 3, 4, 7
are rule text, not shown text.

## Gate results

Copy: `git archive 763edf7` into /scratch/cache/arch-saveload-r2-final (outside the repo; made a git
repo with origin/main 9edc220 fetched for the `@origin/main` cites). `apply-architect-appendix.py
--dry-run`: 15 "would apply", rc 0; real apply: "15 edits applied", rc 0 (`git diff --stat`: 2 files,
58 insertions, 18 deletions; changed files design/SPEC_gui_save_load_v0.md and design/FOLLOWUPS.md).
On the copy (all with the copy's git, so no `@origin/main` cite failed):
- `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh`: "cites 61, trace rows 50,
  errata 15, tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures", rc 0 (base: 49 rows;
  +1 row Edit 13, one renamed in Edit 9).
- `--self-test`: 10 plants ": caught", "SELF-TEST: every planted fault caught", rc 0.
- `bash ci/code-docs-check.sh`: "code-docs check: ok (243 code files, 415 docs files, 26 listed as
  code)", rc 0.
- Planted RED: the copy's spec with Edit 5's "and an item is open" removed, gate run on it: "FAIL trace:
  sl3_t8c_with_open_item sentence not in spec", rc 1 (planted file then removed).
- FOLLOWUPS: 4 new `## saveload-spec-r2-*` headings, counted by grep.

Fold for the controller: run the appendix on the worktree, `cmp` the two changed files against the
copy, gate, commit. No folder agent needed.

## Appendix A: ordered edits

### Edit 1: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
record does (at crates/refugium-view/src/restore/scan_record.rs:L526-L529 "File::create(&tmp)").
~~~~

New:
~~~~text
record does (at crates/refugium-view/src/restore/scan_record.rs:L526-L545 "File::create(&tmp)").
~~~~

### Edit 2: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
(`.tmp`, flush, rename). Creation never replaces an existing file (§SL-4 "Refusals").
~~~~

New:
~~~~text
(`.tmp`, flush, rename). Creation never replaces an existing file (§SL-4, T6).
~~~~

### Edit 3: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
next save), and pressing Save saves at once. A save runs off the UI event loop and never
~~~~

New:
~~~~text
next save; a change whose write failed stays due until a save writes it), and pressing Save
saves at once. A save runs off the UI event loop and never
~~~~

### Edit 4: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
succeed, closing writes any due save and asks nothing about the draft.
~~~~

New:
~~~~text
succeed, closing writes any due save and asks nothing about the draft; from phase 4, input on
the screen that is not the open item still asks (§SL-10).
~~~~

### Edit 5: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
the password. From phase 3, while a file is open, T8 reads T8b "Close the work open in
this window first (Close, beside Save)."; with no file open it stays T8.
~~~~

New:
~~~~text
the password. From phase 3, while a file is open and an item is open, T8 reads T8c "Close
the work open in this window first: choose Create a setup to return to it, then press Close
beside Save." (from phase 4, "Open a setup from its plates" in place of "Create a setup" when
the open item is Restore's); with no file open it stays T8. On a Create or Restore screen,
where Close is beside Save, the save line's form is T8b "Close the work open in this window
first (Close, beside Save)." (§SL-10).
~~~~

### Edit 6: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
From phase 4, Restore has input joins Create has input in T8's condition (§SL-5), in T15's
~~~~

New:
~~~~text
From phase 4, "Restore has input" joins "Create has input" in T8's condition (§SL-5), in T15's
~~~~

### Edit 7: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
saved at once, with no question. A change to steps 1 to 3 after Mint (one that clears the
card, at crates/refugium-view/src/create/mod.rs:L662 "Any change after Minted") starts a new
Create draft item of the open file, which becomes the open item, holding the changed inputs
and saved as §SL-4's autosave saves; moving between steps alone writes nothing. The
~~~~

New:
~~~~text
saved at once, with no question. A change after Mint that clears the card, on any of the
draft's steps (§SL-0; Build my own's step 4 included, at crates/refugium-view/src/create/mod.rs:L662 "Any change after Minted"), starts a new
Create draft item of the open file, which becomes the open item, holding the changed inputs
and saved as §SL-4's autosave saves; moving between steps alone, or a change that leaves the
card (a first-word tick), writes nothing. The
~~~~

### Edit 8: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl1_close_due_save | Closing with an open file first finishes any running save and writes any due save | A change made 0.5 s before close is in the file after close; with the write made to fail, closing asks T15 and the window stays open until Close | 1 |
~~~~

New:
~~~~text
| sl1_close_due_save | Closing with an open file first finishes any running save and writes any due save | A change made 0.5 s before close is in the file after close; with the write made to fail, closing asks T15 and the window stays open until Close; after a failed autosave and no further change, with the write fixed, closing writes the change and asks nothing | 1 |
~~~~

### Edit 9: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl3_close_save_fails | If that save fails, "Close" ends nothing | With the write made to fail, Close leaves Create on its step with its inputs and T17 in the save line | 3 |
| sl3_t8b_only_with_file | while a file is open, T8 reads T8b | Create input and no file: T8; a file and an open item: T8b, and the header shows Close | 3 |
~~~~

New:
~~~~text
| sl3_close_save_fails | If that save fails, "Close" ends nothing | With the write made to fail, Close leaves Create on its step with its inputs and T17 in the save line; then with no further change, Close again retries the write and leaves Create in place | 3 |
| sl3_t8c_with_open_item | while a file is open and an item is open, T8 reads T8c | Create input and no file: T8; a file and an open Create draft: T8c, then Create a setup shows that draft with Close beside Save; a file and no open item: the list, no T8c | 3 |
~~~~

### Edit 10: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl4_one_open_item | Only one item is open at a time. | Save on Restore with a Create draft open shows T8b | 4 |
~~~~

New:
~~~~text
| sl4_one_open_item | Only one item is open at a time. | Save on Restore with a Create draft open shows T8b; with a Restore draft open, Open saved work on the start screen shows T8c's Restore form | 4 |
~~~~

### Edit 11: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl4_open_refused_restore_input | Restore has input joins Create has input in T8's condition | Restore card typed, no file open: Open saved work shows T8 and no dialog; closing asks T15 in its Restore form | 4 |
~~~~

New:
~~~~text
| sl4_open_refused_restore_input | "Restore has input" joins "Create has input" in T8's condition | Restore card typed, no file open: Open saved work shows T8 and no dialog; closing asks T15 in its Restore form | 4 |
~~~~

### Edit 12: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl5_change_after_mint_new_item | starts a new Create draft item of the open file, which becomes the open item | Mint, change a step-2 input, close: the file holds the finished setup unchanged and a Create draft with the change; Mint again: two finished setups with different digests; Mint, then open step 2 and change nothing: the file's items unchanged | 5 |
~~~~

New:
~~~~text
| sl5_change_after_mint_new_item | starts a new Create draft item of the open file, which becomes the open item | Mint, change a step-2 input, close: the file holds the finished setup unchanged and a Create draft with the change; Mint again: two finished setups with different digests; Mint, then open step 2 and change nothing: the file's items unchanged; Build my own: Mint, change a step-4 key field: the same; Mint, then tick a first-word box: the file's items unchanged | 5 |
~~~~

### Edit 13: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl5_create_made_opens_plates | opens on step 3 (Plates) with its card and digest filled | A finished setup made by Mint opens Restore on step 3 with the card and digest filled and no plates | 5 |
~~~~

New:
~~~~text
| sl5_create_made_opens_plates | opens on step 3 (Plates) with its card and digest filled | A finished setup made by Mint opens Restore on step 3 with the card and digest filled and no plates | 5 |
| sl5_create_finished_setup_name | When an item becomes a finished setup its name record is rewritten | After a Mint with an open file, the item's name record reads Setup and the first 8 characters of the Minted card's set id | 5 |
~~~~

### Edit 14: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
- the texts T2, T3, T4, T5, T6b, T7, T8, T8b, T9, T10, T12, T14, T15, T16, T18, T19, T20, T21,
  T23, T25, T26 and T27, and T15's and T16's "Restore" forms (§SL-10);
~~~~

New:
~~~~text
- the texts T2, T3, T4, T5, T6b, T7, T8, T8b, T8c, T9, T10, T12, T14, T15, T16, T18, T19, T20, T21,
  T23, T25, T26 and T27, T15's and T16's "Restore" forms (§SL-10) and T8c's (§SL-9);
~~~~

### Edit 15: design/FOLLOWUPS.md append at end of file

~~~~text

## saveload-spec-r2-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r2.md M-3
- Owed: T6b's reserved-name check (§SL-4, the Save dialog's check 2) compares the path as typed and with case, so `Last-Save-Path` on a case-insensitive file system (macOS, Windows), a roundabout path such as `<app-data>/../<app-data>/last-save-path`, a symlinked app-data folder, or a Windows name with a trailing dot or space reaches a reserved file. State that names are compared without case and paths after resolving the folder (trailing dots and spaces stripped on Windows), and add those cases to sl1_reserved_name_refused.

## saveload-spec-r2-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r2.md M-4
- Owed: A first Save to `<name>` truncates a foreign file `<name>.tmp` already beside it (§SL-2 writes `<name>.tmp` with a plain create). Decide whether a first save refuses while `<name>.tmp` exists (T6 or T6b; a new text goes on the wording list) or keeps the plain create; a later save may still replace a `.tmp` its own crash left.

## saveload-spec-r2-m5

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r2.md M-5
- Owed: When the window closes while the open item's screen is not shown (the holder on the start screen) and the close-time save fails, the failure's text goes to a save line that is not visible; T15 still asks, so nothing is lost silently, but the holder does not see why. Decide whether the close question shows the failure's text (a wording-review item) or the window shows the item's screen first.

## saveload-spec-r2-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 3 (taking it up is a product choice: Brian's)
- Source: design/agent-reports/review-saveload-spec-r2.md M-6
- Owed: With a write that fails every time (T17 on a read-only file or folder, T21 too large), the in-app "Close" (§SL-9) never ends the item, so the holder reaches no other item of the file without closing the window (T15 asks; its Close drops the unsaved change knowingly). A "Close without saving" choice after a failed Close would remove the dead end; take it up only if a walk asks for it.
~~~~

## Essential files

- design/SPEC_gui_save_load_v0.md:228-237 (§SL-4 autosave, due save), 278-293 (§SL-6), 349-359 (§SL-9 Close, T8b/T8c), 361-393 (§SL-10), 408-417 (§SL-11), 444-499 (TRACE), 590-603 (§SL-19)
- design/agent-reports/review-saveload-spec-r2.md:1-75
- crates/mr-gui/ui/start.slint:8-49; crates/mr-gui/ui/shell.slint:306-316
- crates/refugium-view/src/create/mod.rs:662-690, 723-729, 2413-2422, 3464-3475
- crates/mr-gui/src/restore_round.rs:129-136; crates/refugium-view/src/restore/mod.rs:255-261

0 Critical / 0 Important new (r2's 3 I answered: I-1 accepted, I-2 replaced and ruled (b) T8c, I-3 replaced); Minors: 5 folded (M-1, M-2, M-7, N-1, N-2), 4 filed (M-3, M-4, M-5, M-6); 1 prior ruling changed; 0 for Brian; 15 edits.
