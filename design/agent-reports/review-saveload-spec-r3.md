**⚠ r3: 0C/3I/6M/1N**

# r3 review of design/SPEC_gui_save_load_v0.md (head 4b5be0e), Sonnet 5.5

Walked as a holder (create, autosave, crash, close, reopen, wrong password, second item, Mint then edit, open a
finished setup, start screen with work open). Arithmetic re-derived: 32 + 1,048,576 + 48 x 65,536 = 4,194,336;
wrap 168; slot-0 body plaintext 1,048,368; hidden 65,328; record room 1,048,364; wrap plaintext 128. All hold.
std `File::try_lock` is stable since 1.89; the pin is 1.92.0. Scan record's own names are `scan-records`,
`scan-records.lock`, `scan-records.tmp` (scan_record.rs:36,45,526): T6b covers them. Not re-reported: r1/r2 filed
Minors (reserved-name case/path forms M-3, create race M-1, schema outcome M-7, T14 place M-4).
Fix texts below were applied to a scratch copy (/scratch/cache/sl-r3-scratch, no .git, so the 15 `@origin/main`
cites fail there by construction); the gate shows no other failure and still "trace rows 50". Scratch to be removed
by the controller (`rm -r --`).
Fold accounting: all findings below are in text from [author] 3dcad56 or [fold c545a3b]/[fold 15757d3]; none came
from the 4b5be0e fold itself.

## Important

### I-1 [author] The T20 text never reaches the holder: the save line rule hands the line to T1 (SPEC L182-189, L312-314)
After T20 "the file stops being the open file", so the save-line list matches "No open file and Create has input:
T1" and no case shows T20 (the list's T20-like case is "An open file whose last save failed"; there is no open
file). SL-7 says the text is shown "as the save line", and TRACE sl1_file_changed asserts T20, so an implementer
must choose. Failure: autosave finds the file swapped or moved; the holder sees only "Not saved yet. Save once to
turn on autosave." and is never told why the work they thought autosaved is not in the file.
Fix (applied, gated):
- old (once, L189): `- An open file whose last save failed: that failure's text (§SL-7).` followed by newline
  new: same line, then a new line `- No open file because the last save ended in T20 (§SL-7), and Create has input: T20, a space, then T1, until a first save succeeds (this case goes before the bare T1 case above).`
- TRACE sl1_file_changed, Expected column, old (once): `| A swapped salt gives T20; the next Save opens the Save dialog |`
  new: `| A swapped salt gives T20, and the save line then reads T20 and T1; the next Save opens the Save dialog |`

### I-2 [author] The in-app "Close" can discard a Minted card that is saved nowhere, with no question (SPEC L351-355, L284-295)
The close question is for "Closing Refugium". "Close" (phase 3) "ends the open item ... returns to a fresh start",
resetting Create. In phases 3 and 4 a Mint leaves no card in the file (the draft holds no Mint result; kit notes
arrive only in phase 5, L414-417), so: Mint, do not press "Save as text file...", press Close: the card is gone,
nothing asked, and re-Minting is not promised to give the same card. Window close would have asked (T16). Phase 5
fixes it only for an open file whose save succeeds.
Needs a product choice (text/behaviour), so to the architect, options:
 (a) Close, when a Minted card is not saved as a text file and not held in the file, asks first: new text
     "Close this work? The card is not saved anywhere." with "Close" and "Go back" (*default*); (recommended, same
     rule as the window close question applied to the item);
 (b) bring the kit-notes save (kind 0x0009) forward into phase 3 so a Mint with an open file always saves the card;
 (c) disable Close while such a card shows, reason line "Save the card as a text file first."
Whichever is chosen also needs a TRACE row in phase 3 (Mint, Close: asks / card in file).

### I-3 [author] The password's Unicode form is not fixed, and v0's key derivation freezes at ship (SPEC L85-92)
"the password's UTF-8 bytes" does not say whether the typed text is normalised. The same visible password typed on
another OS, keyboard or input method can be different code points (precomposed e-acute vs e + combining accent),
so a file made on one machine answers "Wrong password" (T13) on another, and after ship the derivation cannot change
(new parameters are a new format version, L92). The codebase and BIP-39 already use NFKD. Failure: a holder with a
non-ASCII password is locked out of their drafts after moving machines, with a correct password.
Needs a product choice (format-level), so to the architect, options: (a) NFKD (BIP-39 precedent; recommended);
(b) NFC; (c) none, with a stated warning that non-ASCII passwords may not travel (weakest).
Text for (a) (applied, gated):
- old (once): `Argon2id (version 0x13) of the password's UTF-8 bytes,`
  new: `Argon2id (version 0x13) of the password's UTF-8 bytes after Unicode NFKD normalization (as BIP-39 does),`
- plus a TRACE row (phase 1) `sl1_password_nfkd`: a file made with e-acute precomposed opens with e + combining
  accent, and the reverse. The T3 and T26 texts are unaffected.

## Minor
- M-1 [author] Salt-only "Changed" check (architect §5, faithful): a same-salt older or newer copy (sync service, backup restore) is overwritten by the next autosave with no notice; the lock is per computer. Cheap hardening: also compare slot 0's body nonce with the one this window last read or wrote; file as a follow-up.
- M-2 [author] SL-9 L333 "the step reached" vs the draft holding "the step shown" (L179): the list can only show the saved step; say "the saved step".
- M-3 [author] Phase 5: when a file is open but the open item is the other screen's (SL-10 L379-387), a Mint on Create has no T23/T24 and no rule saves the setup; the close question still asks (T16), so no silent loss.
- M-4 [author] Phase 5 header Save after "Not now" (Minted card showing, no file): the first save writes a Create draft (not a finished setup); the card stays "not saved" (correct) but the spec does not say so.
- M-5 [author] When a draft becomes a finished setup (L414), whether its 0x0002 draft record is dropped or kept is unstated (privacy tier and size differ); say dropped.
- M-6 [author] No TRACE rows for T14, T21, T10, T9 disabled (r1 M-15 filed a subset; T14 and the 2-item-list-with-unknown-item-kind row are new). Also unknown item-kind rows in the phase 3 list have no rule.
- Existing-test list (L570-579) is incomplete: crates/mr-gui/tests/w38_xvfb.rs constants `START` (3 buttons, L460) and `MINT_PAGE` (header stops, L465) go stale (ignored test, still wrong); Create's header gains Save and Close; two buttons named "Save" (header, dialog) can make `by_label(&app, "Save")` ambiguous.

## Nit
- N-1 [fold c545a3b] SL-5 L277 "The save line reads T2." follows the T14 sentence (filed M-4 in r1 covers its place; the sentence is still at L277).

r3: 0C/3I/6M/1N
