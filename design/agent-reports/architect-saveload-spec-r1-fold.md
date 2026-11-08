**⚠ 1 Important found by this pass (a twin of I-1: the in-app "Close" of §SL-9 also loses work when its due save fails), fixed in Edit 6; nothing needs Brian.**
architect saveload-spec-r1-fold: 9 answered; 1 prior rulings changed

Architect pass on review r1 (design/agent-reports/review-saveload-spec-r1.md, 0C/7I/16M/2N) of
design/SPEC_gui_save_load_v0.md @438bf6b (rw#80). "Walk" = coordinator journeys/walk-save-load-2026-11-07.md;
"stops" = design/agent-reports/architect-saveload-spec-stops.md. Code facts checked @438bf6b (cites below).
The rest of the spec was not reviewed (r2 follows).

## Answers

**I-1 (due save at close fails): ACCEPT F1, plus its twin.** F1 makes the window close only on the
holder's "Close" when the close-time save fails, which is walk L12-13 ("please help me to not lose my
work") applied to the one case §SL-6 L286-287 missed. Twin found here (lesson: a bug has twins): §SL-9
L344-345's in-app "Close" also "writes any due save" then returns Create to a fresh start, so a failed
save there loses the item's unsaved change with no question. Fix (no new wording): "If that save fails,
"Close" ends nothing: the screen stays, with the failure's text in the save line (§SL-7)." TRACE
sl1_close_due_save (reviewer's) and sl3_close_save_fails. Fold: Edits 1, 6, 14, 15.

**I-2 (changes after Mint): REPLACED F2 (tightened); prior ruling changed.** The text being replaced is
my own stops fold (STOP-11, c545a3b): "Later Create changes ... are not saved to it; the next Mint
replaces its card, digest and kit notes" loses edits silently and overwrites the record of a card whose
plates may exist; both are C-class (wrong result), so the ruling changes. F2's direction is right and
is the walk's: walk L11 (the draft is replaced by the finished setup), L15 ("several drafts may exist in
the file; only one open at a time"), L52 (finished setups are kept: "they record cards and plates that
exist"), L12-13 (do not lose work). Zero holder steps. Tightened: F2's "A change after Minted (which
clears the card)" can be read as any change, and §SL-4 counts "the step shown" as draft content, so
moving back to step 2 to look would spawn a duplicate draft. New text says the trigger is a change to
steps 1 to 3 (the one that clears the card, create/mod.rs:L662 "Any change after Minted", checked), that
moving between steps writes nothing, and that the new draft becomes the open item. Fold: Edit 9, 17.

**I-3 (input on the other screen): ACCEPT F3.** Zero holder steps; the alternative (refuse entering the
other screen while an item is open, walk L14-15) does not close the hole, because input typed on the other
screen before the first Save is already there when the file opens, so F3's rule is needed either way and
alone suffices. Uses T8b and T15's Restore form, both already on the wording list. Fold: Edits 8, 16.

**I-4 (Open overwrites Restore input): ACCEPT F4.** It extends three existing rules to Restore (walk L9
"Save control on every Create and Restore screen"; L14-15). No new wording. Fold: Edits 7, 16.

**I-5 (T8b with no Close): ACCEPT F5.** Mechanical; T8 (stops STOP-1) stays the text when no file is
open. Fold: Edits 5, 15.

**I-6 (finished setup, four points): REPLACED F6 (one point changed).** (b) never written, a change
starts a new Restore draft: accepted, the same rule as I-2 (walk L52), so one rule for both screens.
(d) the name is rewritten at finishing from the set id: accepted; the set id is shown by Create's
minted line (create/texts.rs:499 SET_LINE "Set <set id>, minted at block <h>.") and by Restore's Check
(restore/mod.rs:693 `set_id` from verify's `set id: ` line), both checked. (a) kit notes not parsed:
accepted (smaller build; stops STOP-11 already said card and digest only). (c) changed: F6 opens every
finished setup on step 5, but a Create-made one has no plate record, so Check cannot pass and the holder
must click Plates first; it opens on step 3 (Plates) instead (fewest holder steps; Restore's steps all
open, restore/mod.rs:269-271 `step_open` = `(1..=6).contains(&n)`). A Restore-made one opens on step 5.
Rows sl4_finished_setup_read_only, sl4_finished_setup_name, sl5_create_made_opens_plates (phase 5:
only phase 5 makes a Create-made setup). Fold: Edits 10, 16, 17.

**I-7 (reserved names): ACCEPT F7.** Wrong result (a save file renamed over), checked: the scan record is
the only file Refugium writes in `config_dir()` (grep `config_dir` in refugium-view: only scan_record.rs
:616 and :638), named `scan-records`, `scan-records.lock`, and its `.tmp` by `with_extension` is
`scan-records.tmp`, all caught by "begins `scan-records.`". T6b is new wording and goes on §SL-19's list
(F7 does so). Fold: Edits 2, 3, 11, 14.

**Design concern (no route adds unsaved work to an existing file): OUT of v0, filed.** Walk SCOPE
L75-78 ("implement basic functionality first"; conveniences after, each its own step) and no silent loss
(T15 warns). Filed as `saveload-add-to-existing-file` (deferred-minor) with M-9's link. Fold: Edit 18.

**Minors and nits: 16 filed, 2 folded.** Folded now (one-line exact): M-11 (§SL-18 heading says every
item is owed-to-build; items 8 and 9 are deferred, and FOLLOWUPS `saveload-secret-hardening` says
owed-to-build against §SL-18's "deferred") as Edits 12, 13; N-1 ("as the scan record does" cites a
`with_extension` write) as Edit 4: "in the order the scan record does". Filed (deferred-minor): M-1 to
M-10, M-12 to M-16, N-2 (Edit 18). M-3's entry adds one related observation: Open of `scan-records` in
the app-data folder would take the scan record's own lock while it tries.

Wording-review list: only T6b is new (Edit 11). Every other new sentence reuses T1, T8, T8b, T15, T16.

For r2 (not graded here): §SL-4 L133 cites a §SL-4 "Refusals" that has no such heading.

## Gate results (dry copy of 438bf6b with this appendix)

Copy: `git archive 438bf6b` into /scratch/cache/arch-saveload-r1-dry (made a git repo, origin/main
fetched for the `@origin/main` cites). `apply-architect-appendix.py --dry-run`: "18 edits would apply,
0 prose", rc 0; real apply: "18 edits applied", rc 0 (`git diff --stat`: 2 files,
182 insertions, 12 deletions). A fresh archive re-applied from this report `cmp`s equal to final/. Changed files kept at
design/agent-reports/arch-saveload-r1-final/design/{SPEC_gui_save_load_v0.md,FOLLOWUPS.md}. On the copy:
- `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh`: "cites 61, trace rows 49,
  errata 15, tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures", rc 0 (base 438bf6b:
  cites 60, trace rows 39; +1 cite in Edit 9, +10 rows in Edits 14-17).
- `--self-test`: all 10 plants "caught", "SELF-TEST: every planted fault caught", rc 0.
- `bash ci/code-docs-check.sh`: "code-docs check: ok (243 code files, 413 docs files, 26 listed as
  code)", rc 0.
- FOLLOWUPS: 17 new `## saveload-spec-r1-*`/`saveload-add-to-existing-file` headings (16 minors/nits +
  the design concern), counted by grep.

## Appendix A: ordered edits

### Edit 1: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
blocks typing. A save that is due when the window closes is written before it closes.
~~~~

New:
~~~~text
blocks typing. Closing with an open file first finishes any running save and writes any
due save, then asks the close question; if that save fails (§SL-7, T20 included), the close
question asks T15 (T16 with a Minted card not saved) with the failure's text in the save
line, and the window closes only on Close.
~~~~

### Edit 2: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
2. A file exists at the path: T6 "That file exists: open it, or choose another name" (walk
~~~~

New:
~~~~text
2. The name ends with `.tmp` or `.lock`, or the path is in the app-data folder and its name
   is `last-save-path` or `scan-records` or begins `scan-records.`: T6b "Refugium uses that
   name for its own files. Choose another name." Nothing is written.
3. A file exists at the path: T6 "That file exists: open it, or choose another name" (walk
~~~~

### Edit 3: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
3. Otherwise the dialog shows T7 "Saving…" with its buttons disabled, takes the lock, runs
~~~~

New:
~~~~text
4. Otherwise the dialog shows T7 "Saving…" with its buttons disabled, takes the lock, runs
~~~~

### Edit 4: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
beside it, flushes it, renames it over the file, and flushes the folder (Unix), as the scan
~~~~

New:
~~~~text
beside it, flushes it, renames it over the file, and flushes the folder (Unix), in the order the scan
~~~~

### Edit 5: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
the password. From phase 3, T8 reads T8b "Close the work open in this window first
(Close, beside Save)."
~~~~

New:
~~~~text
the password. From phase 3, while a file is open, T8 reads T8b "Close the work open in
this window first (Close, beside Save)."; with no file open it stays T8.
~~~~

### Edit 6: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
a fresh start) and returns to the start screen; the file stays open and its key held.
~~~~

New:
~~~~text
a fresh start) and returns to the start screen; the file stays open and its key held.
If that save fails, "Close" ends nothing: the screen stays, with the failure's text in the
save line (§SL-7).
~~~~

### Edit 7: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
per seat check), 0x0008 step (u8, home tier 1) (architect §4's kinds).
~~~~

New:
~~~~text
per seat check), 0x0008 step (u8, home tier 1) (architect §4's kinds).
From phase 4, Restore has input joins Create has input in T8's condition (§SL-5), in T15's
first case (§SL-6, in its Restore form) and in T1 on Restore's save line.
~~~~

### Edit 8: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
(or on Create while it is a Restore draft) saves nothing and shows T8b in the save line.
~~~~

New:
~~~~text
(or on Create while it is a Restore draft) saves nothing and shows T8b in the save line.
While a file is open, input in Create or Restore that is not the open item is unsaved work:
that screen's save line reads T8b, the close question asks T15 in that screen's form (T16
with a Minted card not saved), and when Close ends the open item, input already on the
other screen becomes a new item of the open file at once.
~~~~

### Edit 9: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
saved at once, with no question. Later Create changes in this window are not saved to it;
the next Mint replaces its card, digest and kit notes. The save line reads T2.
~~~~

New:
~~~~text
saved at once, with no question. A change to steps 1 to 3 after Mint (one that clears the
card, at crates/refugium-view/src/create/mod.rs:L662 "Any change after Minted") starts a new
Create draft item of the open file, which becomes the open item, holding the changed inputs
and saved as §SL-4's autosave saves; moving between steps alone writes nothing. The
finished setup keeps its card, digest and kit notes, and a later Mint makes the new draft a
second finished setup. The save line reads T2.
~~~~

### Edit 10: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
Restore's steps 2 to 4 with its card, digest, plates and seat checks; the holder still
runs Check (architect §5).
~~~~

New:
~~~~text
Restore's steps 2 to 4 with its card, digest, plates and seat checks; the holder still
runs Check (architect §5). An opened finished setup is the open item but is never written.
Restore opens on step 5 (Check); a finished setup with no plate record (a Create-made one,
§SL-11) opens on step 3 (Plates) with its card and digest filled, and its kit notes are not
parsed. A change to steps 2 to 4 starts a new Restore draft item holding the changed inputs,
which becomes the open item; the finished setup stays as it was. When an item becomes a
finished setup its name record is rewritten to §SL-9's finished-setup name, from the set id
that Check (Restore) or the Minted card (Create) shows.
~~~~

### Edit 11: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
- the texts T2, T3, T4, T5, T7, T8, T8b, T9, T10, T12, T14, T15, T16, T18, T19, T20, T21,
~~~~

New:
~~~~text
- the texts T2, T3, T4, T5, T6b, T7, T8, T8b, T9, T10, T12, T14, T15, T16, T18, T19, T20, T21,
~~~~

### Edit 12: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
## SL-18 Build impact (each an `owed-to-build` FOLLOWUPS line)
~~~~

New:
~~~~text
## SL-18 Build impact (each a FOLLOWUPS entry, `owed-to-build` unless marked deferred)
~~~~

### Edit 13: design/FOLLOWUPS.md

Old:
~~~~text
- Status: owed-to-build
- Owning phase: A5b
~~~~

New:
~~~~text
- Status: deferred-minor
- Owning phase: A5b
~~~~

### Edit 14: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl1_write_failed | With an open file, autosave tries again at the next change and at the next Save | T17 in the save line; close question armed; a later save succeeds and clears it | 1 |
~~~~

New:
~~~~text
| sl1_write_failed | With an open file, autosave tries again at the next change and at the next Save | T17 in the save line; close question armed; a later save succeeds and clears it | 1 |
| sl1_close_due_save | Closing with an open file first finishes any running save and writes any due save | A change made 0.5 s before close is in the file after close; with the write made to fail, closing asks T15 and the window stays open until Close | 1 |
| sl1_reserved_name_refused | Refugium uses that name for its own files. | x.tmp, x.lock, and last-save-path and scan-records in the app-data folder each show T6b and write nothing | 1 |
~~~~

### Edit 15: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl3_close_new_item | which from its first input is a new item of the open file, saved as §SL-4's autosave saves, with no dialog, no password and no Save press | Close, Create a setup, choose a card: 2 s later the file holds two items, no prompt shown; closing asks no T15 | 3 |
~~~~

New:
~~~~text
| sl3_close_new_item | which from its first input is a new item of the open file, saved as §SL-4's autosave saves, with no dialog, no password and no Save press | Close, Create a setup, choose a card: 2 s later the file holds two items, no prompt shown; closing asks no T15 | 3 |
| sl3_close_save_fails | If that save fails, "Close" ends nothing | With the write made to fail, Close leaves Create on its step with its inputs and T17 in the save line | 3 |
| sl3_t8b_only_with_file | while a file is open, T8 reads T8b | Create input and no file: T8; a file and an open item: T8b, and the header shows Close | 3 |
~~~~

### Edit 16: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl4_restore_finished | the draft becomes a finished setup holding the same records | At Watching the item's kind is finished setup | 4 |
~~~~

New:
~~~~text
| sl4_restore_finished | the draft becomes a finished setup holding the same records | At Watching the item's kind is finished setup | 4 |
| sl4_other_screen_unsaved | input in Create or Restore that is not the open item is unsaved work | Create draft open, Restore card typed: Restore's save line T8b, closing asks T15 in its Restore form; after Close the file holds a Restore draft within 2 s | 4 |
| sl4_open_refused_restore_input | Restore has input joins Create has input in T8's condition | Restore card typed, no file open: Open saved work shows T8 and no dialog; closing asks T15 in its Restore form | 4 |
| sl4_finished_setup_read_only | An opened finished setup is the open item but is never written. | A Restore-made finished setup opens on step 5; editing a plate leaves its records unchanged and the file gains a Restore draft holding the edit | 4 |
| sl4_finished_setup_name | When an item becomes a finished setup its name record is rewritten | At Watching the item's name record reads Setup and the first 8 characters of Check's set id | 4 |
~~~~

### Edit 17: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl5_card_saved_in_file | counts as saved for SPEC_ui §8.3's close question, as a text-file save does | After a Mint with an open file, closing asks no card question | 5 |
~~~~

New:
~~~~text
| sl5_card_saved_in_file | counts as saved for SPEC_ui §8.3's close question, as a text-file save does | After a Mint with an open file, closing asks no card question | 5 |
| sl5_change_after_mint_new_item | starts a new Create draft item of the open file, which becomes the open item | Mint, change a step-2 input, close: the file holds the finished setup unchanged and a Create draft with the change; Mint again: two finished setups with different digests; Mint, then open step 2 and change nothing: the file's items unchanged | 5 |
| sl5_create_made_opens_plates | opens on step 3 (Plates) with its card and digest filled | A finished setup made by Mint opens Restore on step 3 with the card and digest filled and no plates | 5 |
~~~~

### Edit 18: design/FOLLOWUPS.md append at end of file

~~~~text

## saveload-spec-r1-m1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-1
- Owed: "Creation never replaces an existing file" (§SL-2) is unmet in a two-window race (exists check, lock, 1 s KDF, rename over); re-check existence after the KDF and create with a no-replace rename. A Save whose `<name>.lock` is held by another window (its file moved away while open) has no text; show T11 in the Save dialog.

## saveload-spec-r1-m2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-2
- Owed: A valid save file in a read-only folder (write-protected stick, backup browser) cannot be opened, since `<name>.lock` cannot be created; it fails closed with T19 and the OS error but no remedy. Decide a remedy (T19 names copying the file to a writable folder, a wording-review item) or an unlocked read-only open.

## saveload-spec-r1-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-3; design/agent-reports/architect-saveload-spec-r1-fold.md
- Owed: Open creates `<name>.lock` beside any file the holder points at (a wrong pick, a random file) and never deletes it; and Open of `scan-records` in the app-data folder takes the scan record's own lock while it tries. Decide whether a failed Open removes a lock file it created, and whether Open also refuses T6b's reserved names.

## saveload-spec-r1-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phases 1 and 3
- Source: design/agent-reports/review-saveload-spec-r1.md M-4
- Owed: T14's place (dialog message line or save line; dialog closes or stays) is undecided, and "The save line reads T2." follows the T14 sentence in §SL-5 "What opens", so it can be read as applying to it. Phase 3's zero-item file (last draft deleted) has no decided list or T14 outcome.

## saveload-spec-r1-m5

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-5
- Owed: §SL-2's item record "saved at" is not said to be rewritten at each save, yet §SL-9's "Last saved" reads it; say each save rewrites the open item's "saved at".

## saveload-spec-r1-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-6
- Owed: An authenticated body that does not parse (L over 1,048,364, a record running past L, records before the first item record) has no decided outcome (T13 or T14); name one so the fuzz target asserts one output.

## saveload-spec-r1-m7

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1 (with saveload-draft-schema)
- Source: design/agent-reports/review-saveload-spec-r1.md M-7
- Owed: A draft whose schema number this build does not know, or whose network is not this build's, has no decided outcome; saveload-draft-schema names it (T14 or a new text on the wording list).

## saveload-spec-r1-m8

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-8
- Owed: §SL-4's "no later than 2 seconds" (TRACE sl1_autosave) cannot hold on slow media (each save writes 4 MiB and two fsyncs; slow USB or a network folder); state the bound as 2 s plus the write time, or bound the media the test uses.

## saveload-spec-r1-m9

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: wording review (with saveload-add-to-existing-file)
- Source: design/agent-reports/review-saveload-spec-r1.md M-9
- Owed: T6's advice "open it" (§SL-4) normally meets T8, since the first Save has Create input, and following T8 (close Refugium) loses the work being saved (T15 warns, so not silent). Revisit T6's advice in the wording review, or with saveload-add-to-existing-file if that is taken up.

## saveload-spec-r1-m10

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-10
- Owed: The header "Save" shares its accessible name with the kit-notes dialog's and the Save dialog's "Save"; create_round_behaviour.rs `press` takes the first button by label, so create_print_button's `press(&app, "Save")` may hit the header Save. Disambiguate (test helper or names) and give that test's §SL-17 row the reason.

## saveload-spec-r1-m12

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phases 1, 2 and 5
- Source: design/agent-reports/review-saveload-spec-r1.md M-12
- Owed: §SL-18 item 2 folds SL-E11 (its phase-5 clause) and SL-E9 (phase 2's last-save-path) with phase 1, before that behaviour exists; split those errata by clause and fold each with the phase that makes it true.

## saveload-spec-r1-m13

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 4 (text: wording review)
- Source: design/agent-reports/review-saveload-spec-r1.md M-13
- Owed: The close question's text when both Create and Restore hold unsaved work (§SL-10) is undecided; it is asked either way. Choose the text and put it on the wording list.

## saveload-spec-r1-m14

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-14
- Owed: §SL-2 keeps only unknown kinds on a save; a phase-1 build saving a file a later phase wrote (several items, known kinds) has no rule keeping the other items. Say a save rewrites only the open item's records and keeps every other item's records byte for byte.

## saveload-spec-r1-m15

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-15
- Owed: Decided rules with no TRACE row: T4 and T9 disabled, T10, T21 (Full), "the highest step below it", app-data folder creation, T20 by a missing file or a wrong size. Add a row for each.

## saveload-spec-r1-m16

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r1.md M-16
- Owed: §SL-2 "Opening" has no size check before reading the whole file, so a multi-GB file picked by mistake is read into memory before T13; check the size (4,194,336 bytes) first.

## saveload-spec-r1-n2

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 3
- Source: design/agent-reports/review-saveload-spec-r1.md N-2
- Owed: A Create draft's name (§SL-9) is made once; switching entry later leaves a stale name. Decide whether the name follows the entry.

## saveload-add-to-existing-file

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0, a convenience step after phase 7 (walk SCOPE: conveniences after the core)
- Source: design/agent-reports/review-saveload-spec-r1.md Design concern; design/agent-reports/architect-saveload-spec-r1-fold.md
- Owed: No route saves unsaved Create or Restore work into an existing save file: phase 3's several items are reached only by opening the file first (§SL-9), and T6's "open it" with Create input meets T8. Out of v0's basic scope (no silent loss: T15 warns). A later step may add "Add to an existing file" (Open with unsaved work, the work joining the opened file as a new item); whether to take it up is Brian's.
~~~~

C / I / M / N (found by this pass): 0 / 1 / 0 / 0; reviewer's I accepted 5, replaced 2 (I-2, I-6); minors filed 16, folded 2; design concern out (filed); needs Brian 0
