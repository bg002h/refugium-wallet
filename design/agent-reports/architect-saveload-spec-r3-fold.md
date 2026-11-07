architect saveload-spec-r3-fold: 11 answered; 0 prior rulings changed

Architect pass on review r3, the FINAL round (design/agent-reports/review-saveload-spec-r3.md, 0C/3I/6M/1N)
of design/SPEC_gui_save_load_v0.md @4b5be0e (rw#80, head f8ce4f1). "Walk" = coordinator
journeys/walk-save-load-2026-11-07.md. Nothing here needs Brian. The review's Minor list has 7 bullets
under a "6M" count: the unnumbered last one (w38_xvfb constants) is called M-7 here.

## Answers

**I-1 (T20 never reaches the save line): REPLACED.** Checked: §SL-7 L311-313 makes T20 end the open
file, and the save-line list (L182-189) then matches only "No open file and Create has input: T1".
The reviewer's text shows "T20, a space, then T1", which prints "Not saved: ... Save again to save your
work in a new file. Not saved yet. Save once to turn on autosave.": two "Not saved" sentences saying
the same next step, and a "goes before" ordering note the list has nowhere else. Replacement (Edit 1):
a disjoint case, "No open file because a save ended in T20 (§SL-7), until a save succeeds or Create has
no input: T20, in place of T1." T20 already tells the holder what to do; T1 adds nothing. Smaller
printed text, so the replacement wins the tie. TRACE sl1_file_changed's expected column says so (Edit 2).

**I-2 (in-app Close drops an unsaved Minted card): RULED (a), a question, T28.** Checked: §SL-9 L351-355
Close "ends the open item ... returns to a fresh start" with no question; §SL-11 L425-427 counts a card
as saved only when the file holds its kit notes, which first happens in phase 5 (L414-418). The walk's
close rule is warning class, "please help me to not lose my work" (walk L12-13), and the window close
already asks about this exact card ("The card is not saved anywhere.", texts.rs:222, cited at §SL-6
L289). (a) applies that same rule to the item: correct, one extra click only when a card would be lost,
"Go back" default survives a stray click (memory minimize-user-work: "prefer block and let them undo").
Rejected: (b) moves phase 5's finished-setup work into phase 3 (not basic-first, larger build; and the
M-3 other-screen case still needs a question); (c) costs a forced text-file save every time, more
steps than (a). Text (Edit 7): T28 "Close this work? The card is not saved anywhere." with "Close" and
"Go back" (*default*). Its second sentence is today's text; "Close this work?" is new and goes on the
wording-review list (Edit 10). TRACE: new phase-3 row sl3_close_card_question (Edit 8); phase 5's
sl5_card_saved_in_file also asserts no T28 (Edit 9). From phase 5 the question cannot fire for an open
Create draft whose Mint saved (the file holds the kit notes), so it costs nothing there.

**I-3 (password Unicode form): RULED NFKD.** Checked: the BIP-39 text (bitcoin/bips master, saved raw,
grep) says the passphrase is used "again in UTF-8 NFKD" (bip-0039.mediawiki L95-96); the workspace
already locks `unicode-normalization` 0.1.25 (Cargo.lock L4879), used by `bip39` (bip39-2.2.2
src/lib.rs:199-201 normalizes to NFKD) and `mr-codec`, so no new crate enters `cargo deny`. Correct
first: without a fixed form, the same visible password can fail as T13 on another machine, and v0's
derivation freezes at ship (L90-92), so this is the last chance. NFKD over NFC: both fix the reported
case; NFKD also matches compatibility forms (full-width letters, ligatures) a different input method
may produce, and it is the holder's existing passphrase convention. Not Brian's: no wording, no step,
format detail under his standing "correct first". Edits 3-6: the KDF sentence, the TRACE row
sl1_password_nfkd, and §SL-18 item 3 / FOLLOWUPS `saveload-crates` name the crate (already locked).
T5's field comparison stays raw: two entries that differ only in form are refused (fail closed, the
holder retypes); not worth spec text.

## Minors and nits

Folded now (one-line exact): M-2 (Edit 11: "the saved step"; the walk's "step reached" cite stays,
it is Brian's word, L333-334); M-5 (Edit 12: the Create draft record 0x0002 is removed when the item
becomes a finished setup, as the walk's "the draft is replaced" (L11) says; a Create-made finished
setup opens in Restore (L392-394), so nothing reads it); N-1 (Edit 13: after T14 no file is open,
"Otherwise the save line reads T2"; T14's place stays filed as saveload-spec-r1-m4).
Filed deferred-minor (Edit 14): M-1 (phase 1), M-3 (phases 4-5), M-4 (phase 5, the header-Save
choice recorded with a recommendation, not decided), M-6 (phases 1 and 3, only the parts r1-M15 did
not file: T14 row, unknown item-kind rows), M-7 (phases 1 and 3, w38_xvfb constants, checked:
crates/mr-gui/tests/w38_xvfb.rs:460 `START: [&str; 3]`, :465 `MINT_PAGE: [&str; 4]`).

Wording-review list: T28 (Edit 10). Edit 1's "in place of" and Edits 11-13 are rule text, not shown
text.

## Gate results

Copy: `git archive f8ce4f1` into /scratch/cache/arch-saveload-r3-final (outside the repo; `git init`,
origin/main 9edc220 fetched from the worktree, so the `@origin/main` cites resolve). Base gate on the
unchanged copy: "cites 61, trace rows 50, errata 15, tests-that-change 6, stops left 0, build-impact
slugs 9: 0 failures", rc 0.
`apply-architect-appendix.py --dry-run`: 14 "would apply", "14 edits would apply, 0 prose", rc 0; real
apply: "14 edits applied", rc 0 (`git diff --stat`: 2 files, 62 insertions, 9 deletions; changed files
design/SPEC_gui_save_load_v0.md sha256 7875961ee2443709..., design/FOLLOWUPS.md 7f6bfc5f4781d6a9...).
On the applied copy (its git has origin/main, so no `@origin/main` cite failed):
- `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh`: "cites 62, trace rows 52,
  errata 15, tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures", rc 0 (+1 cite Edit 7,
  +2 rows Edits 4 and 8).
- `--self-test`: 10 plants ": caught", "SELF-TEST: every planted fault caught", rc 0.
- `bash ci/code-docs-check.sh`: "code-docs check: ok (243 code files, 417 docs files, 26 listed as
  code)", rc 0.
- Planted RED: the copy's spec with Edit 3's "after Unicode NFKD normalization" and Edit 7's "and whose
  kit notes the open file does not hold" removed: rc 1, "FAIL trace: sl1_password_nfkd sentence not in
  spec" and "FAIL trace: sl3_close_card_question sentence not in spec"; spec restored from a backup,
  gate 0 failures again, same sha256.
- FOLLOWUPS: 5 new `## saveload-spec-r3-*` headings, counted by grep.

Fold for the controller: run the appendix on the worktree, `cmp` the two changed files against
/scratch/cache/arch-saveload-r3-final, gate, commit; then `rm -r -- /scratch/cache/arch-saveload-r3-final`.
No folder agent needed.

## Appendix A: ordered edits

### Edit 1: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
- An open file whose last save failed: that failure's text (§SL-7).
~~~~

New:
~~~~text
- An open file whose last save failed: that failure's text (§SL-7).
- No open file because a save ended in T20 (§SL-7), until a save succeeds or Create has no
  input: T20, in place of T1.
~~~~

### Edit 2: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| A swapped salt gives T20; the next Save opens the Save dialog | 1 |
~~~~

New:
~~~~text
| A swapped salt gives T20, and the save line then keeps T20, not T1, until a save succeeds; the next Save opens the Save dialog | 1 |
~~~~

### Edit 3: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
**Key derivation.** Argon2id (version 0x13) of the password's UTF-8 bytes, with the salt,
~~~~

New:
~~~~text
**Key derivation.** Argon2id (version 0x13) of the password's UTF-8 bytes after Unicode NFKD normalization
(as BIP-39 does for its passphrase), with the salt,
~~~~

### Edit 4: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl1_reserved_name_refused | Refugium uses that name for its own files. | x.tmp, x.lock, and last-save-path and scan-records in the app-data folder each show T6b and write nothing | 1 |
~~~~

New:
~~~~text
| sl1_reserved_name_refused | Refugium uses that name for its own files. | x.tmp, x.lock, and last-save-path and scan-records in the app-data folder each show T6b and write nothing | 1 |
| sl1_password_nfkd | the password's UTF-8 bytes after Unicode NFKD normalization | A file saved with the password café typed as U+00E9 opens with e and U+0301, and the reverse; cafe without the accent gives T13 | 1 |
~~~~

### Edit 5: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
3. `saveload-crates`: phase 1 adds `argon2`, `chacha20poly1305` (XChaCha20-Poly1305) and a CSPRNG source to the workspace, each passing `cargo deny`; phase 7 adds `zxcvbn`.
~~~~

New:
~~~~text
3. `saveload-crates`: phase 1 adds `argon2`, `chacha20poly1305` (XChaCha20-Poly1305), a CSPRNG source and `unicode-normalization` (already in Cargo.lock through `bip39` and `mr-codec`) to the workspace, each passing `cargo deny`; phase 7 adds `zxcvbn`.
~~~~

### Edit 6: design/FOLLOWUPS.md

Old:
~~~~text
- Owed: Phase 1 adds argon2, chacha20poly1305 (XChaCha20-Poly1305) and a CSPRNG source, each passing cargo deny; phase 7 adds zxcvbn.
~~~~

New:
~~~~text
- Owed: Phase 1 adds argon2, chacha20poly1305 (XChaCha20-Poly1305), a CSPRNG source and unicode-normalization (already in Cargo.lock through bip39 and mr-codec; the KDF input is NFKD), each passing cargo deny; phase 7 adds zxcvbn.
~~~~

### Edit 7: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
If that save fails, "Close" ends nothing: the screen stays, with the failure's text in the
save line (§SL-7).
~~~~

New:
~~~~text
If that save fails, "Close" ends nothing: the screen stays, with the failure's text in the
save line (§SL-7).
When Close would end Create while Create shows a Minted card that is not saved as a text
file and whose kit notes the open file does not hold (§SL-11), Close first asks T28 "Close
this work? The card is not saved anywhere." with "Close" and "Go back" (*default*), as the
window's close question does (walk step 1 (i), at
coordinator/journeys/walk-save-load-2026-11-07.md:L12-L13 "please help me to not"); its
"Close" goes on as Close does, and "Go back" ends nothing.
~~~~

### Edit 8: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl3_t8c_with_open_item | while a file is open and an item is open, T8 reads T8c | Create input and no file: T8; a file and an open Create draft: T8c, then Create a setup shows that draft with Close beside Save; a file and no open item: the list, no T8c | 3 |
~~~~

New:
~~~~text
| sl3_t8c_with_open_item | while a file is open and an item is open, T8 reads T8c | Create input and no file: T8; a file and an open Create draft: T8c, then Create a setup shows that draft with Close beside Save; a file and no open item: the list, no T8c | 3 |
| sl3_close_card_question | file and whose kit notes the open file does not hold | With a file open, Mint then Close: T28 with Go back the default; Go back leaves Create on its step with the card; after Save as text file…, Close asks nothing and returns to the start screen | 3 |
~~~~

### Edit 9: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| After a Mint with an open file, closing asks no card question | 5 |
~~~~

New:
~~~~text
| After a Mint with an open file, closing asks no card question and Close asks no T28 | 5 |
~~~~

### Edit 10: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
  T23, T25, T26 and T27, T15's and T16's "Restore" forms (§SL-10) and T8c's (§SL-9);
~~~~

New:
~~~~text
  T23, T25, T26, T27 and T28, T15's and T16's "Restore" forms (§SL-10) and T8c's (§SL-9);
~~~~

### Edit 11: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
its name, its kind ("Create draft", "Restore draft" or "Finished setup"), for a draft the
step reached ("Step <n>: <title>", the rail's number and title), and "Last saved <date>
~~~~

New:
~~~~text
its name, its kind ("Create draft", "Restore draft" or "Finished setup"), for a draft the
saved step ("Step <n>: <title>", the rail's number and title), and "Last saved <date>
~~~~

### Edit 12: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
saved at once, with no question. A change after Mint that clears the card, on any of the
~~~~

New:
~~~~text
saved at once, with no question; the item's Create draft record (kind 0x0002) is removed.
A change after Mint that clears the card, on any of the
~~~~

### Edit 13: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
version of Refugium can open.", and the lock is released. The save line reads T2.
~~~~

New:
~~~~text
version of Refugium can open.", and the lock is released: no file is open. Otherwise the
save line reads T2.
~~~~

### Edit 14: design/FOLLOWUPS.md append at end of file

~~~~text

## saveload-spec-r3-m1

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 1
- Source: design/agent-reports/review-saveload-spec-r3.md M-1
- Owed: §SL-7's "Changed" check compares only presence, size and salt, so a same-salt older or newer copy of the open file (a sync service, a backup restore) is overwritten by the next autosave with no notice; the lock is per computer. Hardening: also compare slot 0's body nonce with the one this window last read or wrote, and show T20 when it differs; add the case to TRACE sl1_file_changed.

## saveload-spec-r3-m3

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phases 4 and 5
- Source: design/agent-reports/review-saveload-spec-r3.md M-3
- Owed: With a file open and a Restore item open (§SL-10), a Mint on Create shows neither T23 nor T24 and no rule saves the Minted setup in the file; the window close question still asks (T16) and in-app Close does not end Create, so nothing is lost silently. Decide whether such a Mint offers T24 or saves the setup as a new item, and add a TRACE row.

## saveload-spec-r3-m4

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phase 5
- Source: design/agent-reports/review-saveload-spec-r3.md M-4
- Owed: After T24's "Not now", with a Minted card showing and no file open, the header Save's first save writes a Create draft (no Mint result), so the card stays "not saved" and the close question still asks; the spec does not say so. Decide: the header Save saves the finished setup as T24's Save does (recommended: one save covers the card, fewest steps), or it writes the draft and the spec says the card stays unsaved. Add a TRACE row either way.

## saveload-spec-r3-m6

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phases 1 and 3
- Source: design/agent-reports/review-saveload-spec-r3.md M-6
- Owed: Rules with no TRACE row that saveload-spec-r1-m15 does not list: T14 (a file holding no Create draft), and phase 3's list for a file holding an item of a kind this build does not know (shown, hidden or refused: no rule yet). Write the unknown-kind rule, then add a row for each.

## saveload-spec-r3-m7

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: save/load v0 phases 1 and 3
- Source: design/agent-reports/review-saveload-spec-r3.md Minor list, unnumbered last item
- Owed: §SL-17's "Existing tests that change" misses crates/mr-gui/tests/w38_xvfb.rs (ignored Xvfb tests): `START` (L460, three start buttons) goes stale when phase 1 adds "Open saved work", and `MINT_PAGE` (L465, header stops) when Create's header gains Save (phase 1) and Close (phase 3). Two buttons labelled "Save" (header and dialog) can make `by_label(&app, "Save")` ambiguous: the plan names which each test means.
~~~~

## Essential files

- design/SPEC_gui_save_load_v0.md:85-86 (KDF), 182-191 (save line), 270-277 (§SL-5 What opens), 309-315 (§SL-7 Changed), 351-362 (§SL-9 Close, T28), 413-429 (§SL-11), 453-512 (TRACE), 588-612 (§SL-18, §SL-19)
- design/agent-reports/review-saveload-spec-r3.md:1-71
- design/FOLLOWUPS.md: `## saveload-crates`, `## saveload-spec-r3-*`
- crates/refugium-view/src/create/texts.rs:222

0 Critical / 0 Important new (r3's 3 I answered: I-1 replaced, I-2 ruled (a) T28, I-3 ruled NFKD); Minors: 3 folded (M-2, M-5, N-1), 5 filed (M-1, M-3, M-4, M-6, M-7); 0 prior rulings changed; 0 for Brian; 14 edits.
