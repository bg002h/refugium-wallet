**⚠** r2: 0C/3I/7M/2N

Reviewer: Sonnet. Scope: fold 15757d3 (Opus architect appendix, 18 edits) and the text it touches.
Verified r1 I-1, I-3, I-4, I-5, I-7 and the architect's new I (in-app Close failure) are present and mostly
correct. I-2 and I-6 are folded but I-2 has a residual hole (I-3 below). Fix texts were applied to a git-archive copy
(each old string matched once; every gate FAIL there is the missing `@origin/main` git ref of the copy, none from the
edits; TRACE verbatim rows unaffected).

## Important

### I-1 [15757d3] "due save" is undefined; a failed write may not count as due, so in-app Close can drop work silently
Location: SPEC §SL-4 "Later saves" (the sentence "Closing with an open file first finishes any running save and
writes any due save"); §SL-9 "Close and new items" ("Close writes any due save ... If that save fails, Close ends
nothing"); SL-7 "Write failed" (autosave retries "at the next change and at the next Save").
Scenario: autosave fails (T17), the holder makes no further change, presses Close. A flag "dirty, cleared when a
write is attempted" or "nothing changed since the last attempt" says no save is due, so Close succeeds, ends the item,
and the unwritten change is gone with no question. (Window close is covered by §SL-6 "last save failed"; in-app Close
consults no such rule.) The fold's own guarantee "if that save fails, Close ends nothing" depends on the term.
Fix (no product choice), in §SL-4:
old: `next save), and pressing Save saves at once.`
new: `next save; a change whose write failed stays due until a save writes it), and pressing Save saves at once.`
Suggested added TRACE text for sl3_close_save_fails (phase 3): "...; then with no further change, Close again retries
the write and leaves Create in place."

### I-2 [15757d3 sentence, wording from c545a3b] T8b and §SL-9 contradict for "file open, no open item", and T8b's remedy is unrunnable on the start screen
Location: §SL-9 last sentences of "Close and new items": `"Open saved work" with a file open and no open item shows that
file's list ... From phase 3, while a file is open, T8 reads T8b "Close the work open in this window first (Close, beside
Save)."`; §SL-4 control (Save and the header Close are on Create screens, and from phase 4 Restore screens only).
Failure 1: the second sentence says T8b "while a file is open", which includes "no open item", where the first sentence
says the list. TRACE sl3_t8b_only_with_file ("a file and an open item") disagrees with the spec sentence it quotes.
Failure 2 (advice lens, followed literally): T8b appears under "Open saved work" on the start screen. Read literally,
"Close ... (Close, beside Save)" points at a button that is not on the start screen (no Save there). The holder must
guess "Create a setup" returns to the open Create. No loss, but the printed remedy is not runnable as written.
Fix, part 1 (no choice), in §SL-9:
old: `this window first (Close, beside Save)."; with no file open it stays T8.`
new: `this window first (Close, beside Save)." if an item is open (with none, the list above); with no file open it stays T8.`
(the quoted phrase "while a file is open, T8 reads T8b" stays verbatim for the gate).
Fix, part 2 needs a PRODUCT CHOICE (do not choose): either (a) the start screen's header shows Close while a file is open
with an open item, or (b) a start-screen form of T8b that names the route, e.g. "Close the work open in this window
first: choose Create a setup to return to it, then press Close beside Save." Pick one; (a) changes the layout rule in §SL-9.

### I-3 [15757d3] I-2's fix says "steps 1 to 3", which for Build my own misses step 4, so key edits there still start no new item
Location: §SL-11 "After a Mint, an open Create draft": `A change to steps 1 to 3 after Mint (one that clears the card, at
crates/refugium-view/src/create/mod.rs:L662 ...)`; §SL-0 "The draft's steps" (preset entry steps 1 to 3, Build my own steps
1 to 4); create/mod.rs:665-690 `changed()` runs for every pre-Mint input change (Build my own: Check and mint is step 5,
mod.rs:2517-2526). The code comment's "1 to 3" is the preset numbering.
Scenario: Build my own, Mint with a file open, return to step 4 (Seeds and keys), edit a key field. The card clears; a
Sonnet implementer following "steps 1 to 3" literally writes nothing new, T2 says autosave is on, close asks nothing: the
r1 I-2 silent loss, left open for the Build-my-own path.
Fix (no choice):
old: `A change to steps 1 to 3 after Mint (one that clears the\ncard,`
new: `A change to any of the draft's steps (§SL-0) after Mint (one that clears the\ncard,`
Suggest also adding to TRACE sl5_change_after_mint_new_item: "; Build my own: Mint, change a step-4 key field: the same".

## Minor
- M-1 [older, 3dcad56] §SL-2 L133 `(§SL-4 "Refusals")` points at a section that does not exist (confirmed in 15757d3^ too;
  the architect's sighting is right). The refusals are the checks after "Pressing the dialog's "Save"". Grade: Minor (the
  text is findable, no behaviour hangs on it). Fix: old `(§SL-4 "Refusals")` -> new `(§SL-4, the checks after "Pressing the dialog's "Save"")` (matches once).
- M-2 [15757d3] §SL-6 bullet 1 and the line "With an open file whose saves succeed, closing writes any due save and asks nothing about the draft" were not edited, but §SL-10 now says it joins T15's first case (other-screen input). Defensible ("the draft"), but a reader of §SL-6 alone ships a contradiction; add a pointer to §SL-10 in §SL-6.
- M-3 [15757d3] T6b reserved-name test is by typed path and case-sensitive: `Last-Save-Path` on macOS/Windows (case-insensitive) or `<appdata>/../<appdata>/last-save-path`, a symlinked app-data folder or a trailing dot/space on Windows bypass it. Conditions: reserved name typed in unusual case or a roundabout path, plus an insensitive FS or symlink. State "compared after normalising case and the path" or file it.
- M-4 [older] A foreign file `<name>.tmp` already beside the new save is truncated by the first save (create truncates); conditions: such a file exists and the holder's chosen name is its stem.
- M-5 [15757d3] Window close with the open item's screen not shown (holder on the start screen): the failure text goes to a save line that is not visible; T15 still asks, so no loss.
- M-6 [15757d3] In-app Close with a permanently failing write (T17 read-only, T21 too large) never closes the item; the only exit is closing the window via T15. Needs a product choice if a "Close without saving" is wanted; file it.
- M-7 [15757d3] Name rewrite for a Create-made finished setup (§SL-10 sentence, phase 4 placement) has no TRACE row in phase 5; sl4_finished_setup_name covers the Restore half only. Add a phase-5 row (name reads "Setup" + 8 characters of the Minted card's set id).

## Nits
- N-1 [15757d3] §SL-10 "From phase 4, Restore has input joins Create has input in T8's condition ..." reads as a run-on clause; "Restore has input" is a defined term, but say "Restore's input joins Create's input in ...". The TRACE row quotes it, so change both.
- N-2 [15757d3] §SL-2 "in the order the scan record does" cites L526-L529, which does not include the folder flush (L541-L545); widen the cite to L526-L545.

## Fold accounting
Findings from fold 15757d3 (Opus architect appendix): I-1, I-3, M-2, M-3, M-5, M-6, M-7, N-1, N-2 (9 of 12 C/I/M/N);
I-2 is a sentence edited by the fold over c545a3b wording (counted as the fold's); M-1 and M-4 are from older text
(3dcad56). Of the 7 r1 Important and the new one: all 8 are folded; 1 (r1 I-2, steps 1 to 3) is only partly resolved (I-3 here).

0C / 3I / 7M / 2N
