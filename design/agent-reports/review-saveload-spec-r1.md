**⚠ r1: 0C/7I/16M/2N**

# Review r1: design/SPEC_gui_save_load_v0.md (rw#80, head c545a3b, base 9edc220)

Reviewer: independent adversarial, Opus. Scope: whole artifact (spec, gate, FOLLOWUPS, ci lists).
Tags: [fold c545a3b] = Opus architect appendix; [author] = Opus implementer medium, 3dcad56.

## Findings (appended as found)

Checks run: gate on c545a3b (`FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh`):
rc 0, "cites 60, trace rows 39, errata 15, tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures".
Format arithmetic re-derived (python): 32+1,048,576+48*65,536 = 4,194,336; slot-0 body 1,048,368; hidden body
65,328; slot-0 end 1,048,608; Full limit 1,048,364; wrap plaintext 32+64+2+2+28 = 128; AD string 20 bytes. All match.
Protocol facts against saved text (/scratch/cache/rv-saveload-r1/ext): RFC 9106 L216 "Version number v MUST be one
byte 0x13", L221 associated data X optional; draft-irtf-cfrg-xchacha-03 L17 "192-bit nonce" (24 bytes). Match.
The spec prints no shell command (create-input table: empty; no RED rows to run).

### I-1 [author 3dcad56] A save due at close that fails closes the window anyway: silent loss
Location: §SL-4 L231 "A save that is due when the window closes is written before it closes."; §SL-6 L277-L287
("With an open file whose saves succeed, closing writes any due save and asks nothing about the draft").
Failure: file open, last save succeeded; holder types a key field and closes within 2 s (normal). The due save
runs at close and fails (USB stick pulled, disk full, or T20 because the file was moved). The close question's
cases were evaluated on "last save failed" = false, so the window closes; the typed change is lost with no
question. Nothing says whether close waits for a save already running, nor what happens on its failure. No
TRACE row covers the close-time save at all, so Sonnet can ship without it.
Fix: Appendix edit F1 (exact text, gate-checked on a scratch copy).

### I-2 [fold c545a3b] Phase 5: changes after Mint are unsaved while the save line says "Autosave is on" and close asks nothing
Location: §SL-11 L388-L393 ("Later Create changes in this window are not saved to it; the next Mint replaces
its card, digest and kit notes. The save line reads T2.").
Failure: refugium-view create/mod.rs:662-664 ("Any change after Minted returns the wizard to step 4 and
clears the card"): Create stays editable after Mint. Holder mints with a file open, goes back, changes step 2
and 3 inputs, closes. T2 claims autosave is on; §SL-6's case "open file whose saves succeed" asks nothing; the
edits are lost silently (claims "saved" when not). Second failure: the holder then mints a second card; "the
next Mint replaces its card, digest and kit notes" overwrites the finished setup of card A, whose plates may
already be engraved, though §SL-9 L340-L341 says finished setups are never deleted "(they record cards and
plates that exist)". Kit notes of A (digest, seat checks) are then gone from the file with no question.
Fix: Appendix edit F2 (exact text, gate-checked on a scratch copy).

### I-3 [author 3dcad56] Phase 4: input on the screen that is not the open item is lost at close with no question
Location: §SL-10 L363-L367 ("Only one item is open at a time. Save on Restore while the open item is a Create
draft ... saves nothing and shows T8b"; "The close question also counts Restore ... when the unsaved work is
Restore's"); §SL-6 L278 (T15 only when "no file is open, or the open file's last save failed").
Failure: file open, open item a Create draft (saves succeed). Holder presses "Back to start", "Open a setup
from its plates", types the card strings and two plates (nothing on that screen says unsaved; T8b shows only
if they press Save). Closes Refugium: a file is open and its saves succeed, so T15 is not asked and the Restore
input is lost silently. The mirror (open item a Restore draft, input typed into Create) is the same. Even after
following T8b ("Close"), the Restore input typed earlier becomes an item only "from its first input" (§SL-9
L347), so it is still unsaved until the next keystroke, and close asks nothing.
Fix: Appendix edit F3 (exact text, gate-checked on a scratch copy).

### I-4 [author 3dcad56] Phase 4: "Open saved work" with Restore input overwrites it silently
Location: §SL-5 L239-L242 (T8 condition: "an open file, or while Create has input"); §SL-10 (no extension).
Failure: phase 4, no file open, holder has typed Restore's card and plates, goes to start, presses "Open saved
work" (T8 is not shown: only Create input refuses), opens a file whose one item is a Restore draft
(§SL-9 L331 opens it directly): Restore "returns to its step" with the draft's inputs, replacing the typed ones
with no question. The close question also never counted that Restore input, since phase 1-3 Restore has no Save.
Fix: Appendix edit F4 (exact text, gate-checked on a scratch copy).

### I-5 [fold c545a3b] Phase 3: T8b's remedy names a button that is not there
Location: §SL-9 L350-L351 ("From phase 3, T8 reads T8b "Close the work open in this window first (Close,
beside Save).""); L343 ("While a file is open the header shows "Close"").
Failure: T8's condition (§SL-5 L239-L240) includes "while Create has input" with no file open. In phase 3 that
case shows T8b, but with no file open there is no header "Close": the remedy cannot be followed (advice lens:
unrunnable). The only way out is closing Refugium, which T8b no longer says.
Fix: Appendix edit F5 (exact text, gate-checked on a scratch copy).

### I-6 [author 3dcad56; the deferral in fold c545a3b] Opening a finished setup, and a draft turning into one, leave four points for the implementer
Location: §SL-10 L369-L373 ("Opening a finished setup fills Restore's steps 2 to 4 with its card, digest,
plates and seat checks"); §SL-11 L388-L391 (a Create-made finished setup holds kinds 0x0004, 0x0005, 0x0009
only); §SL-9 L333-L336 (names); architect STOP-11 "For r1: opening a Create-made finished setup fills Restore
with card and digest only (§SL-10); whether it should also fill plates from the kit notes is a phase-4/5 detail
the plan can settle" (a deferral the spec text does not carry: an implementer-must-choose gap).
Undecided cells: (a) a Create-made finished setup has no plate (0x0006) or seat-check (0x0007) record: does
Restore's step 3/4 open empty, or are kit-note lines parsed? (b) after opening a finished setup, is it the open
item, and do Restore edits autosave into it (rewriting the record of a card whose plates exist, which §SL-9
L341 protects from Delete) or start a new item? (c) which Restore step opens? (d) a Restore draft "becomes a
finished setup holding the same records" keeps its name record "Restore, started <date>", while L335 names a
finished setup "Setup <first 8 of set id>"; no record holds the set id, so a name made at list time would need
an mr call. Failure for (b): holder opens a finished setup, mistypes a plate while exploring, closes: the file's
record of a real setup now holds the wrong plate (a different setup on reopen) with no question.
Fix: Appendix edit F6 (exact text, gate-checked on a scratch copy).

### I-7 [author 3dcad56] Save names that collide with files Refugium writes beside them destroy a save file or the scan record
Location: §SL-3 L160-L162 ("Any name is accepted; no extension is added"); §SL-2 L128, L135-L136 (`<name>.tmp`,
`<name>.lock`); §SL-8 L315-L317 (`last-save-path` in the app-data folder, written by `.tmp` + rename);
refugium-view restore/scan_record.rs:36 `RECORD_FILE = "scan-records"`, :45 `LOCK_FILE = "scan-records.lock"`,
and its write at :526-:530 (`with_extension("tmp")`, then rename over the record).
Failure: the dialog starts in the app-data folder, which is also the scan record's folder. (1) Holder saves as
`last-save-path` there (no file yet, T6 passes); phase 2's first open writes `last-save-path` by rename and
replaces the save file: the work is gone, silently. (2) Holder saves as `scan-records` before a first Restore:
the next scan-record write renames over it (or the record reader meets a 4 MiB binary). (3) Holder saves as
`a.tmp`, later saves `a` beside it: each save of `a` truncates and renames `a.tmp` away. (4) Save named
`scan-records` holds `scan-records.lock`, the scan record's lock, for the whole session. A wrong result, so not
Minor however rare.
Fix: Appendix edit F7 (exact text, gate-checked on a scratch copy).
## Minors (one line each)
- M-1 [author] §SL-4 L209-L213/§SL-2 L133: "Creation never replaces an existing file" is unmet in a race (check 2, then lock, then a 1 s KDF, then rename-over); and a Save whose `<name>.lock` is held by another window (its file moved away while open) has no text (T19 excludes "another window"). Conditions: two windows, same new name or a moved open file. Fix: re-check existence after the KDF, use a no-replace rename for creation, and show T11 for a held lock in the Save dialog.
- M-2 [author] §SL-2 L135-L136, §SL-7 T19: a valid save file in a read-only folder (write-protected stick, backup browser) cannot be opened, since `<name>.lock` cannot be created; fails closed with T19 and the OS error, but no remedy (copy it to a writable folder). Conditions: read-only location; holder does not infer the copy.
- M-3 [author] §SL-5: Open creates and leaves `<name>.lock` beside any file the holder points at (a random file, a wrong pick), never deleted.
- M-4 [author] §SL-5 L269-L270: T14's place (dialog message line or save line, dialog closes or stays) is undecided, and "The save line reads T2." follows the T14 sentence so can be read as applying to it; phase 3's zero-item file (last draft deleted) has no decided list/T14 outcome.
- M-5 [author] §SL-2 L118: the item record's "saved at" is not said to be rewritten at each save, yet §SL-9's "Last saved" reads it.
- M-6 [author] §SL-2 L110-L114: an authenticated body that does not parse (L over 1,048,364, a record running past L, records before the first item record) has no decided outcome (T13? T14?); the fuzz target exercises it but no output is named.
- M-7 [author] §SL-2 L119, §SL-4 L180: a draft whose schema number this build does not know, or whose network is not this build's, has no decided outcome (deferred to `saveload-draft-schema` without naming T14 as the result).
- M-8 [author] §SL-4 L227-L230 / TRACE sl1_autosave: "no later than 2 seconds" cannot hold on slow media (each save writes 4 MiB and two fsyncs); state it as best-effort beyond the write time or bound the media. Conditions: slow USB or network folder.
- M-9 [author] advice lens, T6 "open it" (§SL-4 L209-L210): the first Save normally has Create input, so following "open it" reaches T8 and then closing Refugium, losing the work the holder was saving (warned by T15, so not silent). Conditions: holder wants this work in an existing file.
- M-10 [author] §SL-4 L169-L170: the header "Save" shares its accessible name with the kit-notes dialog's and the Save dialog's "Save"; create_round_behaviour.rs:160-163 `press` takes the first button by label, so create_print_button's `press(&app, "Save")` may hit the header Save; that test's change row names only the close question.
- M-11 [author] §SL-18 L544 says "each an owed-to-build FOLLOWUPS line" but items 8 and 9 are deferred; FOLLOWUPS `saveload-secret-hardening` has Status owed-to-build while §SL-18 item 8 says deferred.
- M-12 [author] §SL-18 item 2: folding SL-E11 (its phase-5 clause) and SL-E9 (phase-2 `last-save-path`) "with phase 1" states behaviour before it exists; split by clause.
- M-13 [author] §SL-10 L365-L367: the close question's text when both Create and Restore hold unsaved work is undecided (it is asked either way).
- M-14 [author] §SL-2 L113: only unknown kinds are "kept"; a phase-1 build saving a file another phase wrote (several items, known kinds) has no rule to keep the other items. Conditions: phases shipped separately and a downgrade.
- M-15 [author] §SL-14: decided rules with no TRACE row: T4/T9 disabled, T10, T21 Full, "highest step below it", app-data folder creation, T20 by a missing file or a wrong size.
- M-16 [author] §SL-2 "Opening": no size check before reading the whole file, so a multi-GB file picked by mistake is read into memory before T13.

## Nits
- N-1 [author] §SL-2 L126-L128: "as the scan record does" cites a write that replaces the extension (`with_extension("tmp")`, scan_record.rs:526), the opposite of L128's rule; say "as the scan record does, but appending `.tmp`".
- N-2 [author] §SL-9 L333-L334: a Create draft's name is made once; switching entry later leaves a stale name.

## Design concern (ungraded)
No route saves unsaved Create work into an existing file (phase 3's several drafts are reachable only by opening the file first); the walk's "several drafts may exist in the file" may want "Add to an existing file" in the Save dialog.

## Secret-handling follow-ups (never C/I)
None beyond `saveload-secret-hardening`.

## Re-review accounting
Round r1: none of these came from a previous round's fix commit. Of the 7 I: 2 from fold c545a3b (Opus architect appendix: I-2, I-5), 1 mixed (I-6), 4 from 3dcad56 (Opus implementer, medium).

## Appendix: exact edits F1 to F7 (applied to a scratch copy, then gated)
Applied by /scratch/cache/rv-saveload-r1/scripts/apply_fixes.py to a copy of c545a3b's spec; then
`FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh /scratch/cache/rv-saveload-r1/copy/SPEC_fixed.md`
printed "cites 60, trace rows 46, errata 15, tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures".
Each edit replaces one exact string (asserted to occur once).
    # F1
    rep("A save that is due when the window closes is written before it closes.",
     "Closing with an open file first finishes any running save and writes any due save, then asks the close question; if that save fails (§SL-7, T20 included), the close question asks T15 (T16 with a Minted card not saved) with the failure's text in the save line, and the window closes only on Close.")
    # F2
    rep("Later Create changes in this window are not saved to it;\nthe next Mint replaces its card, digest and kit notes. The save line reads T2.",
     "A change after Minted (which clears the card) starts a new Create draft item of the open file, holding the changed inputs and saved as §SL-4's autosave saves; the finished setup keeps its card, digest and kit notes, and a later Mint makes the new draft a second finished setup. The save line reads T2.")
    # F3
    rep("saves nothing and shows T8b in the save line.",
     "saves nothing and shows T8b in the save line. While a file is open, input in Create or Restore that is not the open item is unsaved work: that screen's save line reads T8b, the close question asks T15 in that screen's form (T16 with a Minted card not saved), and when Close ends the open item, input already on the other screen becomes a new item of the open file at once.")
    # F4
    rep("(architect §4's kinds).",
     "(architect §4's kinds). From phase 4, Restore has input joins Create has input in T8's condition (§SL-5), in T15's first case (§SL-6, in its Restore form) and in T1 on Restore's save line.")
    # F5
    rep('From phase 3, T8 reads T8b "Close the work open in this window first\n(Close, beside Save)."',
     'From phase 3, while a file is open, T8 reads T8b "Close the work open in this window first\n(Close, beside Save)."; with no file open it stays T8.')
    # F6
    rep("the holder still\nruns Check (architect §5).",
     "the holder still\nruns Check (architect §5). An opened finished setup is the open item but is never written: Restore opens on step 5 (Check) with steps 2 to 4 filled from its records, empty where it has none (a Create-made one has no plate or seat-check record; its kit notes are not parsed); a change to steps 2 to 4 starts a new Restore draft item holding the changed inputs, and the finished setup stays as it was. When an item becomes a finished setup its name record is rewritten to §SL-9's finished-setup name, from the set id that Check (Restore) or the Minted card (Create) shows.")
    # F7
    m=re.search(r"\n2\. A file exists at the path:",t); assert m
    rep("\n2. A file exists at the path:", "\n2. The name ends with `.tmp` or `.lock`, or the path is in the app-data folder and its name is `last-save-path` or `scan-records` or begins `scan-records.`: T6b \"Refugium uses that name for its own files. Choose another name.\" Nothing is written.\n3. A file exists at the path:")
    rep("\n3. Otherwise the dialog shows T7", "\n4. Otherwise the dialog shows T7")
    rep("- the texts T2, T3, T4,", "- the texts T2, T3, T4, T6b,")
    rows = """| sl1_close_due_save | Closing with an open file first finishes any running save and writes any due save | A change made 0.5 s before close is in the file after close; with the write made to fail, closing asks T15 and the window stays open | 1 |
    | sl1_reserved_name_refused | Refugium uses that name for its own files. | x.tmp, x.lock and last-save-path in the app-data folder each show T6b and write nothing | 1 |
    | sl3_t8b_only_with_file | while a file is open, T8 reads T8b | Create input and no file: T8; a file and an open item: T8b, and a Close button is shown | 3 |
    | sl4_other_screen_unsaved | input in Create or Restore that is not the open item is unsaved work | Create draft open, Restore card typed: save line T8b, closing asks T15 in its Restore form; after Close the file holds a Restore draft within 2 s | 4 |
    | sl4_open_refused_restore_input | Restore has input joins Create has input in T8's condition | Restore card typed, no file open: Open saved work shows T8 and no dialog | 4 |
    | sl4_finished_setup_read_only | An opened finished setup is the open item but is never written | Open a finished setup and edit a plate: the finished setup's records are unchanged and the file gains a Restore draft | 4 |
    | sl5_change_after_mint_new_item | A change after Minted (which clears the card) starts a new Create draft item of the open file | Mint, change step 2, close: the change is in the file as a new draft; Mint again: two finished setups with different digests | 5 |
    """
    anchor="| sl7_weak_password |"
    i=t.index(anchor); j=t.index("\n",i)+1
    t=t[:j]+rows+t[j:]
    open(dst,"w",encoding="utf-8").write(t)


C / I / M / N: 0 / 7 / 16 / 2
