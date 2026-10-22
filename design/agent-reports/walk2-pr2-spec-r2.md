r2: 0C/2I/3M/0N

# Walk-2 PR 2 spec review r2 (refugium-wallet PR #51, head 620658e)

- Artifact: `design/SPEC_ui_refugium_wallet.md` (whole PR 2 text, `git diff 2986433..620658e`) and
  `design/FOLLOWUPS.md`; `SPEC_framework_slint.md` unchanged by PR 2. Extra care on fold 09df3d7
  (`git diff 82048cc..09df3d7`).
- Reviewer: Opus, medium effort, independent; worktree `/scratch/code/shibboleth/rw-spec-walk2-pr2-r2`
  (detached at 620658e). mr probes at `mr 0.1.0-dev (922027fe)`, signet, the example's `REC0`/`REC1`
  (`crates/refugium-view/tests/support/mod.rs` L15-17), owner-heir, preset `none`, tip 324700 /
  1790985704, `--no-other-cards-on-these-paths`.
- Fold accounting: fold 09df3d7 (Opus, high). I-1 is [fold 09df3d7] in its advice (the new gate text
  "… or remove them." and the fold record's claim that mr needs no creator role) on a gate gap already in
  6ccbfad; I-2 is [pre-existing, 6ccbfad]. M-1 to M-3 are [fold 09df3d7].
- **Answer: not yet.** Two Importants, both cases where step 2's gate passes a setup mr refuses only at
  Mint, after every key record has been collected: the class W-15/W-16 and r1 I-2 set out to close.

## r1 Importants: closed

- I-1 closed: step 1's intro (L3708) no longer invites a second setup; it agrees with "Other Refugium
  cards" and mr1 §7 `create` (see M-1 for one word).
- I-2 closed for the letters case: the gate text, order, places and journey row are in (L3922-3939);
  run here, `heir1=heir:` refusal as quoted. But see I-1 below for the creator case the fold's advice
  reaches.
- I-3 closed: the journey row (L4177) now agrees with the rail rule and with `step_open(3)` =
  `step_open(2) && step2_complete()` (create/mod.rs L897-905); `KeyField::clear` (keys.rs) sets the
  Cleared flag only on a field that held text, so "while those fields show the Cleared text" is buildable.
- I-4 closed: one notice on both steps, both orders decided (step 1 then 2 keeps the step 1 text; 2 then
  1 replaces it). P-8b graded: buildable and not wrong (see M-3 for one edge).

## Important

### I-1 [fold 09df3d7 advice; gate gap from 6ccbfad] Step 2's gate passes a setup with no Creator, or with two, which mr refuses only at Mint

- Location: §8.3 "Step 2's gate" (L3922-3939); the new text "Tick the seeds <row title> keeps, or remove
  them."; journey row L4178 ("removes the first row (Creator) and adds no other"); fold record
  `walk2-pr2-spec-r1-fold.md` I-2 ("removing a Creator row is safe, since mr needs no creator role").
- Facts (run here): mr's `check_roles` (mr-codec 922027fe `kits.rs` L2296-2304) requires exactly one
  creator, but runs only once keys are given, so the path line hides it:
  - roles `heir1=heir:P`, `cosigner1=cosigner:B`, no keys: exit 1, the path line ("create needs a key for
    every seat: …"); the same with both keys: exit 1, "mr: no role is the creator: add `--role
    NAME=creator:LETTERS`". `heir1=heir:B,P` alone with keys: the same refusal. (The fold's probe stopped
    at the path line, so its "safe" claim is false at Mint.)
  - two Creator rows (the build gives both the token `creator`, author report "Not covered"):
    `creator=creator:B`, `creator=creator:P`, keys: exit 1, "mr: two `--role` values for creator: one per
    participant".
- Failure: the Creator row with no ticks gets "Tick the seeds Creator keeps, or remove them."; the holder
  follows the second branch (or removes the Creator row because they think of themselves as the one
  making it, not a holder), adds the Heir and Co-signer rows, ticks, picks seats. The gate passes, the
  rail marks step 2 done, step 3 shows the paths, every holder exports and sends a key record, and Mint
  is refused with mr's raw text naming a `--role` flag the GUI has no field for. The same for two rows
  given Creator. Fails closed, but one condition (a removed or doubled Creator row), reached by the
  gate's own advice, so the likelihood test leaves it Important. The author flagged the two-creator case
  as "unchanged from today"; no round graded it.
- Fix text:
  1. In "Step 2's gate", after "every row has a role," insert "exactly one row is the Creator,". After
     the clause ""Pick a role for <row title>." (the first row in order with no role);" insert: ""Make
     one person the Creator: the one making this setup, who keeps a seed of it." (no row is the
     Creator; mr refuses a setup with none, "mr: no role is the creator: …", run at 922027fe); "Only one
     person can be the Creator: pick another role for <row title>." (the second row in order whose role
     is Creator; mr refuses two, "mr: two `--role` values for creator: one per participant", run at
     922027fe);". The first-of order is then: no row, role, no Creator, second Creator, seeds, seat,
     letter.
  2. Replace "Each of the last four texts also shows, in amber with the warning icon, under the item it
     names (the row's card, the row's ticks, the seat's block, the row's ticks), one notice per item that
     fails," with "Each of these texts but "Add a participant first." and "Make one person the Creator:
     …" also shows, in amber with the warning icon, under the item it names (a role text or the
     second-Creator text under the row's card, the seeds text and the letter text under the row's ticks,
     the seat text under the seat's block), one notice per item that fails,".
  3. Journey row after L4178: "| 2 | removes the Creator row and adds others, or gives a second row the
     Creator role | refusal | step 2's gate: "Make one person the Creator: the one making this setup, who
     keeps a seed of it." or "Only one person can be the Creator: pick another role for <row title>."
     (mr would refuse either at Mint, after every key is collected) [D24-E23] |".
  4. D24-E23's summary (L706-709): "Continue waits until one row is the Creator, every row but an
     Executor's ticks a seed and every kit letter fills a seat." FOLLOWUPS P-8 (add the two texts) and
     `walk2-pr2-build-impact` item 5 ("its five texts" → "its seven texts").
  5. Correct the fold record's sentence, or note in the next fold record that it was wrong.

### I-2 [pre-existing, 6ccbfad] A seat's seed after removing the only row that held it is undecided, and the literal reading passes the gate into mr's Mint refusal

- Location: §8.3 "Step 2's page" item 3, L3899-3900 ("When a letter is unticked so that no kit holds it any
  more, every seat that had chosen it has no seed again."); "Key fields after a change" (L4145-4150).
- Failure: Creator ticks B, Heir ticks P, seats Owner = B and Heir = P. The holder removes the Heir row
  (a wrong name, to add it again, or by mistake). Nothing is unticked, so the rule does not fire: the
  Heir seat keeps P, which no kit holds and which the seat's picker cannot show as a pill (pills are
  "one per letter ticked in any kit"). Literally, every seat has a seed, every ticked letter (B) fills a
  seat and every row has ticks, so the gate passes; the glance says "held by nobody yet". At Mint, run
  here with `creator=creator:B` only and both keys: exit 1, "mr: no kit holds seed P: add it to the role
  that keeps it, as `--role NAME=heir:P` …". An implementer must decide whether removal clears the seat;
  one condition only (removing a row), so Important.
- Fix text: replace L3899-3900's sentence with "When a letter stops being held by any kit (unticked in the
  last kit that held it, that kit's row removed, or its row given the Executor role), every seat that had
  chosen it has no seed again." Add a journey row: "| 2 | removes a person whose kit alone held a seat's
  seed | default | that seat has no seed again and every key field clears (a removal); step 2's gate:
  "Choose the seed for <seat name>." [D24-E23] |".

## Minor (one line each)

- M-1 [fold]: step 1's intro says "only while you have no other Refugium card", but the tick it points to covers "mr1 or md1" cards on these paths; an owner with only an md1 card on them reads step 1 as clear (step 3 still asks; fails closed at the tick). Say "no other mr1 or md1 card on these paths".
- M-2 [fold]: "Tick the seeds <row title> keeps, or remove them." can read "them" as the seeds (untick) rather than the person; "or remove <row title>" is unambiguous.
- M-3 [fold, P-8b]: a step 1 change that clears no field holding text (every other field already empty) while a step 2 notice shows: "a later step 1 change replaces it" makes the notice say step 1 cleared every record, which it did not; conditions: a step 2 notice still showing, every remaining field empty, and a step 1 change before opening step 3. Text only.

## Deferred minors re-graded

The fold changed step 1's intro, the gate, the cleared-keys notice, one journey row and D24-E23's summary.
None of `walk2-pr2-spec-r1-deferred-minors` (M-1 to M-7, N-1, N-2) or the older open deferred minors
names that text; all stay Minor and deferred.

## Checked and right

- mr1 §4/§7 quotes and the tick label (r1, unchanged); B's bounds avoid–cable against mr1 spec L13431.
- `heir1=heir:` / `cosigner1=cosigner:` refusals and the path line with the attestation, re-run.
- Code at 2986433: `step1_changed` resizes and clears every key; `add_participant`/`remove_participant`
  clear every key; `set_role` keeps keys (so "a role" keeps them is true, the Executor untick aside);
  `toggle_kit_letter` changes no seat today (the new seat clearing is new build work, item 5).
- Create-input table: the text prints no command for the holder; nothing to tabulate.

## Design concern (ungraded)

- mr's heir rules (`HeirEverySeat`, `HeirSpendsToday`, run here: "mr: heir heir1's kit would hold every
  seat: …" for `heir1=heir:B,P`) also refuse only at Mint; they need mr's policy evaluation, so they
  belong with W-25's Mint-refusal texts (PR 3), not step 2's gate.
