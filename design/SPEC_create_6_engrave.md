# SPEC: Create step 6 "Engrave" becomes the engraving workflow (S4, a delta to SPEC_create_6_9 C9-4)

Status: spec draft 1, 2026-11-22. Author: Claude Opus 5.5 (claude-opus-5-5). Branch `spec/create-6-engrave`, base rw
origin/main df590a4a. Machine gate: `scripts/spec-gate-create-6-engrave.sh design/SPEC_create_6_engrave.md` (what it
checks and does not check: its header and E6-20).

## E6-0 Status, base and scope

- **Why.** Brian 2026-11-22 put kit engraving in v1 (Q17, reversing T-CE-01) and ruled how (Q2, Q4, Q6 to Q12, Q14 to
  Q16, and round 2) (C:memory/kit-engraving-rulings-2026-11-22.md@0c4065bdb:L9-31). The secrets leg is the
  architect's (C:agent-reports/kit-engrave-arch-sealed-extend.md@0c4065bdb:L45-136). This spec is S4 of that report's
  spec list: what mr-gui's step 6 shows and writes. It replaces SPEC_create_6_9 C9-4 and changes C9-5 item 4, C9-12
  and C9-20 item 6 (errata E6-13).
- **Order of builds.** This spec builds after rw#170 (branch build/create-6-9, head 77c2f2c9) is merged: it changes
  code and tests that exist only there. Cites to that code are at 77c2f2c9; spec cites are at df590a4a.
- **Sources and cites.** A cite `FILE@COMMIT:Lnnn[-mmm]` is in this repository (df590a4a or 77c2f2c9); `mr:` is
  mnemonic-refugium at 2c67cebf (the mr-codec pin of rw#170's build); `me:` is mnemonic-engrave at aa1bc2db; `sh:` is
  the SeedHammer fork (seedhammer) at 25abe8e; `C:` is the coordinator at 0c4065bdb. Quoted text is in rows Q-n
  (E6-12). New holder-visible texts are T-KE ids (E6-11); texts of SPEC_create_6_9 keep their T-CE ids. TRACE rows are
  `c6e_` names (E6-16). "Step 6" means preset step 6 and Build my own step 7, as C9-3 item 1 numbers them.
- **What runs where.** At v1, steps 6 to 8 run in mr-gui on the offline computer where the card was minted (the
  `mr-sitting-stick`, SPEC_create_6_9 C9-18, "Where steps 8 and 9 run at v1"). mr-gui never holds a seed, an ms1 string or a plates password: it
  writes the **kit payload plan** (E6-5), a file of public strings only. `mr-sitting` (spec S3 in mnemonic-refugium)
  writes the SeedHammer from it and wipes it afterwards. The SeedHammer engraves the kit payload through the kit door in
  Engrave Bundle (spec S1 in mnemonic-engrave, Q6).
- **Not in this spec** (E6-18): the SeedHammer's screens and refusals (S1, S1b, S2), `mr-sitting`'s commands and the
  writer (S3), the Sealed Payload of the seed plates (S1b, S3), the packing of a card onto plates, which is the SeedHammer's alone (S1 §14e).

## E6-1 Rulings applied, and the spec text each one affects

| Ruling | This spec | Spec text affected |
|---|---|---|
| Q17 engraving in v1 | E6-4 | T-CE-01 (Q-3), C9-18's ruling on what step 6 is, C9-19 (Q-7): errata E-K1, E-K3, E-K4 |
| Q11 seed plates as letter-only rows | E6-3 item 1, E6-4 item 2 | D-5 (Q-1), T-CE-04 (Q-4), C9-4 item 2 (Q-2): E-K2, E-K3, E-K4 |
| Q2 ms1 from the sitting's sealed payload, typing kept as fallback; round 2 (1) the sitting stays open until its seed plates are cut | E6-4 item 2 (the hints) | UI D14 (Q-8), §4.4 (Q-10), :2909-2910 (Q-12), accessibility (Q-13): E-K6, E-K8, E-K10, E-K11 |
| Q4 public strings unsealed by default, sealed allowed; round 2: mr1 and mk1 stay out of the Sealed Payload in v1 | E6-5 (the plan is unsealed) | UI D16 (Q-9), :2859-2860 (Q-11): E-K7, E-K9 |
| Q6 kit door in Engrave Bundle | E6-10 | no spec text affected (the door is S1's) |
| Q7 one card copy per kit that holds it | E6-3 item 2 | no spec text affected (C9-4 already lists each kit's card tile) |
| Q8 the (0, 0) md1 card an optional row, off, not blocking Done | E6-3 item 4, E6-4 item 4 | no spec text affected |
| Q9 seeds first by letter, then public plates by kit | E6-3 | UI §8 step 6 (Q-14): E-K12 |
| Q10 packed text-only public plates | E6-3 item 5 | no spec text affected |
| Q12 read-back on the host in v1 | E6-8 (step 7 unchanged for public plates) | no spec text affected |
| Q14 no progress journal on the device | E6-7 (ticks are mr-gui's) | no spec text affected |
| Q15 presets: ms1 plates typed on the touchscreen | E6-4 item 2 (the hints) | §4.4 (Q-10): E-K8 |
| Q16 numbers-only marks on public plates | E6-10 item 3 | no spec text affected (the marks are S1's) |
| architect: one Sealed Payload per sitting, secrets only (§2, §3) | E6-0 | UI :2859-2860 (Q-11): E-K9 |

## E6-2 Journey

**A preset holder** (owner-heir, Ann with seed B and Ben with seed P, the fixture of c69_engrave_list):

1. Step 5's "Continue to Engrave" opens step 6 (C9-3 item 3, unchanged).
2. Step 6 shows, top to bottom: the head; Part 1, the seed plates (Seed B plate in Ann's kit, Seed P plate in Ben's
   kit), each "engraved by <holder>", with a tick; Part 2, the kit payload: its Payload Digest, its counts and
   "Save the kit payload plan…"; Part 3, the public cards by kit (Ann's kit: the card and key P; Ben's kit: the card and key B), with the md1 switch below them, off; Part 4, the ending choice.
3. Ann and Ben each engrave their own seed plate on a SeedHammer by typing its words (Q15), and the creator ticks it.
4. The creator saves the plan, has `mr-sitting` write it, compares the SeedHammer's Payload Digest with Part 2's,
   engraves cards 1 to 4 through the kit door and ticks each card once every plate of it is cut; after the last plate `mr-sitting` writes the wipe
   payload and the creator chooses T-KE-27. Step 6 is done; step 7 opens.

**A Build my own holder**: as above, except that Part 1's drawn and grown seeds, roots and the phone wallet seed's
plate were cut at the sitting, after the wallet check and before it ended (round 2 (1)) and read
"engraved in the seed sitting"; the creator ticks them here. W2-10's `verified no` warnings stay on this step as
built (D-7).

## E6-3 What step 6 lists, and in which order

1. **Seed plates** (secret; never in a payload mr-gui writes). One row for each `seed <L>` that a kit's `  ms1 plates: `
   line names (Q-15) and for each `root <n>` that a kit's `  root plates: ` line names (Q-16), one row per kit that
   names it. Then, on Build my own, one row for the phone wallet seed's plate when the draft's current hand-back has a
   `hot` block and the draft's `hot` `plate` is true (W2-15). Order: seeds by letter A to P (two kits naming one letter:
   kit order), then roots by number, then the phone wallet seed's plate. A row shows the plate's letter and title
   only: T-KE-04, T-KE-05 or T-KE-06.
   A `hot child <w>/<i> of seed <L>` entry of a kit's `  ms1 plates: ` line is the phone wallet seed's plate: it adds
   no row here beyond the one below, and it makes no tile.
2. **The kit payload's cards**, in engraving order. For each kit in the built kit-card order, each tile in tile order:
   a tile of kind MR1 is one card holding the Minted card's strings in order (each kit's copy is its own card, Q7); a
   tile of kind MK1 of seat @<s> is one card holding seat @<s>'s plate strings, as C9-4 item 2 gets them
   (`api::record_plates`); a tile of kind MS1 is no card (item 1 lists it).
   refugium-view's kit reading (kits.rs `ms1`) accepts that entry and drops it, so such a kit keeps its tiles. When any
   kit card still reads plain, mr's panel shows in place of Parts 2 and 3 as for a `record_plates` refusal
   (E6-4 item 3), and step 6 is not done.
3. **Extra mk1 plates.** After the last kit, one card for each line of mr's Mint output that starts `extra plate for
   seat @<j>: ` (Q-17), in mr's order, holding seat @<j>'s plate strings got as in item 2. These are not kit tiles
   (rw#170 lists none of them: finding I-1 of the S4 report), and Done waits for them.
4. **The (0, 0) md1 card** (Q8). When the md1 switch (T-KE-19) is on, one last card holding the lines that follow mr's
   `(0, 0) md1 card:` line (Q-18) and start with two spaces, each without those two spaces, in order. Off by default.
   With no such line, the switch is not shown.
5. **A card is one row.** Each card of items 2 to 4 is one row of Part 3, ticked once every plate of it is cut. The
   SeedHammer packs a card's strings onto plates, text only (Q10), with the fork's `bundleCardPlates` (Q-19, S1 §14e),
   and only the SeedHammer shows a card's plate count and plate numbers (E6-10 item 2): mr-gui computes neither. A card
   is the unit because the SeedHammer starts a stopped card again at its plate 1 and marks a card cut only when every
   plate of it is cut (S1 §14e).
6. **Payloads.** The cards are cut into payloads in engraving order, a kit at a time: a payload takes a kit's cards
   whole while its records number at most 255 and its section (the records joined by one LF) is at most 32,734 bytes
   (Q-20, Q-21); the next kit that would break either starts the next payload. For the cut only, the cards of items 3
   and 4 go with the last kit that has a card. A kit with a card starts with its MR1 card (an executor-mode heir's kit
   has no card and no mk1 plate), so every payload holds an mr1 card and offers a kit (S1 §14d). Payload x of y; its
   cards are numbered card 1 of N to card N of N within it. With the sizes of today's presets there is one payload
   (y = 1). When one kit's cards alone break either limit, no plan is written: T-KE-37 shows in Part 2 in place of
   its blocks and T-KE-25, Part 3's rows show no handshake line and no resume line, and Done is as E6-4 item 7 says.
7. **Root 1's label plate** (Build my own, W2-11) stays as C9-4 item 3 says: last in the Creator's group, with T-CE-03,
   not in any payload and not numbered, its tick not counted.

## E6-4 Step 6's screen, top to bottom

1. **Head.** Title "Engrave" (unchanged). Intro T-KE-01.
2. **Part 1, Seed plates.** Heading T-KE-02, lead T-KE-03 (hint role). One row per E6-3 item 1 entry: the plate's mark
   (the letter, `R<n>` for a root, the child's letter for the phone wallet seed), its title, under the title one hint
   line, and a tick box labelled T-CE-02. The tick's accessible name is "<the row's title>, <T-CE-02>". The hint is Q-6's
   "engraved in the seed sitting" for a root, the phone wallet seed, and a Build my own seed whose make is drawn or
   grown; for every other row it is Q-6's "engraved by <holder>", `<holder>` being the row title (the person's name)
   of the kit's token, or T-KE-07 when the kit has no row title.
3. **Part 2, the kit payload.** Heading T-KE-08. Per payload (one block when y = 1): T-KE-09 (T-KE-34 when y > 1), the label T-KE-10 with
   the payload's Payload Digest (E6-6) on one line in a monospace selectable block, the button T-KE-11, and after a
   save T-KE-12. Under the last block: T-KE-25 (hint role). When `api::record_plates` refuses, mr's panel shows in
   place of Parts 2 and 3, as C9-4 item 2 says, and step 6 is not done.
4. **Part 3, Public cards.** Heading T-KE-13. Above the groups, while at least one counted row of Part 3 is ticked
   and at least one is not: T-KE-23 (T-KE-36 when y > 1), naming the first counted row not ticked in engraving
   order. One group per kit (heading:
   the kit card's built title), then the group T-KE-18 when E6-3 item 3 gives a card, then the group T-KE-21 when the
   md1 switch is on. A row is one card (E6-3 item 5): the tile's kind mark (MR1, MK1, or MD1 for the md1 card), its title (T-KE-14,
   T-KE-15, T-KE-16 or T-KE-17), the handshake line T-KE-20 (T-KE-35 when y > 1) under it, and a tick box labelled T-CE-02 whose accessible
   name is "<the row's title>, <T-CE-02>". Root 1's label plate is listed as E6-3 item 7 says. A kit's group whose rows
   of Parts 1 and 3 are all ticked shows T-KE-24 under its last row (Part 1's rows belong to the kit that names them;
   the phone wallet seed's row belongs to the kit whose `  ms1 plates: ` line carries the `hot child` entry, and to no
   kit when none does; the label plate's row does not count). The extra plates' and the md1 card's groups show no such
   line.
   Below the groups: the md1 switch T-KE-19 with T-KE-22 (hint role); the switch is disabled with the reason T-KE-26
   while any row of Part 3 but the label plate's is ticked.
5. **Part 4, After the last plate.** Heading T-KE-28, lead T-KE-29, then a radio pair: T-KE-27 and T-KE-30 (UI §8
   step 6's two ending ticks, Q-14), none chosen at first.
6. **Counted rows.** Every row of Part 1, and every row of Part 3 but the md1 card's and the label plate's.
7. **Done** when every counted row is ticked and Part 4 has a choice; a saved plan is not needed (a holder can
   engrave by other means, as C9-4 allowed). **Needs attention** as C9-3 item 2 says (unchanged).

## E6-5 The kit payload plan file

1. **Name.** `refugium-kit-<set id first 8>-<x>.txt` for payload x (`<set id first 8>` as T-CE-18's `<NAME>` takes it).
   "Save the kit payload plan…" opens the save dialog with that name, as "Save as text file…" does: an existing file
   asks the built replace question (Q-31) and a failed write shows the built failure text (Q-32); nothing else
   changes.
2. **Grammar.** ASCII, each line ended by one LF, in this order and nothing else:
   - `refugium-kit-payload 1`;
   - `set <the set id as mr prints it, lower case>`;
   - `payload <x> of <y>`;
   - `digest <the Payload Digest: 8 groups of 4 lower-case hex digits joined by one space>`;
   - `records <R>`, the payload's record count;
   - for each card k = 1 to N: `card <k> <kind>`, `<kind>` being `mr1`, `mk1` or `md1`; then one line `record
     <string>` per string of the card, in order;
   - `end`.
3. **No secret field.** The only free value is a `record` line's string, and mr-gui writes a plan only when every
   string starts with its card's `<kind>` (`mr1`, `mk1` or `md1`), then holds only characters of
   `qpzry9x8gf2tvdw0s3jn54khce6mua7l`, with no space and no upper case. Otherwise nothing is written and T-KE-31 shows
   with the first such string's card. So no ms1 string, word, `pass:` or `text:` record can be in a plan. `mr-sitting`
   reads the same grammar and refuses any other line (E6-10 item 6).
4. The plan carries no kit name, person, seat or letter, and no sealing choice: the kit payload is unsealed (Q4 and
   round 2, E6-14 item 3).

## E6-6 The Payload Digest

A payload's Payload Digest is `mr_codec::sitting::sealed::format_hash(&public_data_hash(&records, false))` over its
records in order (Q-22, Q-23): mnemonic-engrave's systemwide `public_data_hash` with the unsealed flag. The build pins
it to mnemonic-engrave's unsealed systemwide vectors S-A, S-I and S-J (me:crates/me-cli/testdata/sysw_vectors.json),
which mr-codec at 2c67cebf already meets (the S4 report's fact check). mr-gui computes it from the plan's records; it
packs nothing (E6-14 item 1). The SeedHammer computes it from what it loaded, so a difference in any record, the order
or the count shows as a different digest at LOAD.

## E6-7 Resume, and what a change clears

1. Ticks, the md1 switch and the Part 4 choice are kept in the step record (E6-9) and survive a quit and a reopen
   (C9-20 item 6). The device keeps no progress (Q14): T-KE-23 is the resume point.
2. A new Mint, or a change that clears the Minted card, clears every tick, the switch and the choice (C9-3 item 6).
3. Ticking or unticking a counted row of Part 3 (by the holder, or by step 7's one-character mismatch, E6-8) clears the
   Part 4 choice: the choice is made after the last plate, and a card engraved again, from its plate 1, needs a new
   payload write and its own wipe.
4. Ticking or unticking a Part 1 row, or the label plate's, changes nothing else.

## E6-8 Step 7 changes (C9-5 item 4)

1. Part 3 of step 7 has one block per string of each Part 3 card of step 6, except the md1 card when it is not
   ticked, plus root 1's label plate when listed (as today). Its order is step 6's engraving order.
2. A block's `<plate title>` (T-CE-10, T-CE-14 to T-CE-16) is the string's title: C9-4 item 2's "<kit title>, card
   string <i> of <n>" and "<kit title>, key <L>, string <j> of <m>"; T-KE-32 for an extra plate's string; T-KE-33 for
   an md1 string.
3. Exactly one differing character (T-CE-15) clears the step 6 tick of the card that holds the string, and every
   block of that card's strings gets new ranges and empty fields. The rest of C9-5 item 4 is unchanged.

## E6-9 The step record (C9-20 item 6)

The record keeps its kind (0x000D), its "v":1 and its keys, with these changes and additions:

- "engraved" keeps its form [[<kit>,"<string>"],…]: a card is ticked when each of its strings is in it with the
  card's `<kit>`; ticking a card adds each, unticking removes each. `<kit>` is the kit's 0-based place, the number of
  kits for an extra mk1 card, and that number plus 1 for the md1 card.
- "seeds": [[<kit>,"<name>"],…], each ticked Part 1 row, `<name>` being `seed <L>` or `root <n>`; the phone wallet
  seed's plate is [null,"hot <C>"].
- "md1": true|false, the switch.
- "end": "wiped"|"failed"|null, the Part 4 choice (T-KE-27, T-KE-30).
- A record without "seeds", "md1" or "end" (one written before this spec's build) reads them as [], false and null:
  every Part 1 row unticked, so step 6 is not done until they are ticked again. The file's saved "done" flags still
  hold until the item is saved again (Receive's wait ends, Continue reads them), but opening such an item and saving it
  again writes the flags the model computes, so they are all false: a live setup then waits in Receive until step 6 is
  done again. Receive's wait text names the first of steps 6 to 9 that is not done, T-CE-40 with `<step>` that step's
  rail title ("Engrave" for such a record; "First address" when only step 9 is not done; in the wait read from a saved file, also for an
  item with no step record and for a record whose draft does not parse). Continue opens the first of steps 6 to 9 that is not done in the model, never a step that is locked, so for
  such an item it opens step 6, and so does the label of the Continue question.

## E6-10 What this spec needs from the other specs (the contract; not built here)

1. **S1 and S2 (the kit door).** The SeedHammer groups a loaded kit payload into cards in record order; a card ends when
   its set is complete, so a card whose set is the same as the card before it (a second copy, in the next kit) is a
   card of its own. It numbers cards 1 to N in that order and offers "start at card k" (Q14's resume).
2. **The packer.** Only the SeedHammer packs a card onto plates (`bundleCardPlates`, Q-19), counts and numbers them,
   and starts a stopped card again at its plate 1 (S1 §14e). mr-gui needs from it only S1 §14d's card list: N, and each
   card's kind, begins and ends, which T-KE-20 shows. If they differ on a holder's SeedHammer, T-KE-25 tells the
   holder to stop.
3. **Marks (Q16).** Each plate of a kit payload carries its card's numbers k and N of T-KE-20, its own plate numbers p
   and q (S1 §14e), and no name; the wording on the steel is S1's.
4. **Digest.** The SeedHammer shows the loaded payload's Payload Digest as E6-6 computes it, all 8 groups.
5. **S1b and S3 (seed plates).** A Build my own sitting cuts its seed plates from its Sealed Payload before the sitting
   ends (round 2 (1)); mr-gui only shows and ticks those rows.
6. **S3 (`mr-sitting`).** It reads E6-5's grammar, refuses any other line or any `record` string not of its card's
   kind, recomputes the digest and refuses a plan whose `digest` line differs, packs exactly the plan's records in
   order, unsealed, opens the packed blob and refuses it unless it holds those records in order, writes it, and later
   writes the wipe payload. Its command and texts are S3's.

## E6-11 Texts (every new holder-visible text; each PROPOSED for WORDING_REVIEW)

| Id | Where | Text | Source |
|---|---|---|---|
| T-KE-01 | step 6 intro, replacing T-CE-01 | Engrave every plate of every kit on your SeedHammer and tick it here: first each seed plate, by letter, then each kit's public cards from the kit payload, a card once all its plates are cut. | author, PROPOSED (Q17, Q9) |
| T-KE-02 | Part 1 heading | Seed plates (MS1) | author, PROPOSED |
| T-KE-03 | Part 1 lead | Refugium Wallet never holds a seed: each row shows only the plate's letter. Tick a seed plate once it is engraved and read back. | author, PROPOSED (Q11, Q12) |
| T-KE-04 | Part 1 row title, a seed | Seed <L> plate, <kit title> | author, PROPOSED |
| T-KE-05 | Part 1 row title, a root | Root <n> plate, <kit title> | author, PROPOSED |
| T-KE-06 | Part 1 row title, the phone wallet seed | Phone wallet seed plate (HOT SEED <C>) | author, PROPOSED, from W2-10's title |
| T-KE-07 | Part 1 `<holder>`, a kit with no person | its holder | author, PROPOSED |
| T-KE-08 | Part 2 heading | The kit payload | author, PROPOSED |
| T-KE-09 | Part 2 counts | <N> cards, <R> records. | author, PROPOSED |
| T-KE-10 | Part 2 digest label | Payload Digest | author, PROPOSED (the name the fork and W1T use) |
| T-KE-11 | Part 2 button | Save the kit payload plan… | author, PROPOSED |
| T-KE-12 | Part 2 after a save | Saved to <path>. On this offline computer, have mr-sitting write this plan to the SeedHammer. When the SeedHammer shows its Payload Digest, compare all 8 groups with the ones above, and engrave nothing if any group differs. | author, PROPOSED |
| T-KE-13 | Part 3 heading | Public cards | author, PROPOSED |
| T-KE-14 | Part 3 row title, a card copy | <kit title>, the card | author, PROPOSED |
| T-KE-15 | Part 3 row title, a kit's mk1 plate | <kit title>, key <L> | author, PROPOSED |
| T-KE-16 | Part 3 row title, an extra plate | Extra mk1 plate for seat @<j> | author, PROPOSED, from mr's line (Q-17) |
| T-KE-17 | Part 3 row title, the md1 card | The (0, 0) md1 card | author, PROPOSED, from mr's line (Q-18) |
| T-KE-18 | Part 3 group heading, extra plates | Extra mk1 plates | author, PROPOSED |
| T-KE-19 | Part 3 switch | Also engrave the (0, 0) md1 card | author, PROPOSED (Q8) |
| T-KE-20 | Part 3 handshake line | Card <k> of <N>: <kind>, begins <first 8>, ends <last 4> | author, PROPOSED (Q16) |
| T-KE-21 | Part 3 group heading, md1 | The (0, 0) md1 card | author, PROPOSED |
| T-KE-22 | Part 3 switch hint | Optional. Off: the kit payload leaves it out. On: it is the last card, and Engrave can be done without it. | author, PROPOSED (Q8) |
| T-KE-23 | Part 3, the resume line | Next: card <k> of <N>, <the row's title>. On the SeedHammer, start at card <k>. | author, PROPOSED (Q14) |
| T-KE-24 | Part 3, a complete kit | <kit title> is complete. Keep each kit apart from the others: never store an mk1 plate with its own seed's ms1 plate. | author, PROPOSED, from mr's kit rule |
| T-KE-25 | Part 2, under the payloads | The SeedHammer's kit list shows each card as this list does: the same card number, kind, begins and ends. If any of them differs, stop and tick nothing more: this SeedHammer and Refugium Wallet disagree. | author, PROPOSED |
| T-KE-26 | Part 3 switch, disabled reason | Untick every public card first: the card numbers on the steel would change. | author, PROPOSED |
| T-KE-27 | Part 4 radio | wipe payload written; SeedHammer unplugged and in your custody | UI §8 step 6 (Q-14) |
| T-KE-28 | Part 4 heading | After the last plate | author, PROPOSED |
| T-KE-29 | Part 4 lead | After the last plate, have mr-sitting write the wipe payload over the kit payload. Until then keep the SeedHammer unplugged and in your custody, and wipe it first if it will leave your custody. | author, PROPOSED, from UI §4.4 (Q-24) |
| T-KE-30 | Part 4 radio | overwrite failed; the SeedHammer is kept at least as carefully as an ms1 plate, never where one is kept | UI §8 step 6 (Q-14) |
| T-KE-31 | Part 2, a plan refused | Refugium Wallet wrote no plan: a string of <the card's row title> is not a public mr1, mk1 or md1 string. | author, PROPOSED |
| T-KE-32 | step 7 block title, an extra plate's string | Extra mk1 plate for seat @<j>, string <i> of <m> | author, PROPOSED |
| T-KE-33 | step 7 block title, an md1 string | The (0, 0) md1 card, string <i> of <n> | author, PROPOSED |
| T-KE-34 | Part 2 counts, y > 1 | Kit payload <x> of <y>: <N> cards, <R> records. | author, PROPOSED |
| T-KE-35 | Part 3 handshake line, y > 1 | Kit payload <x>, card <k> of <N>: <kind>, begins <first 8>, ends <last 4> | author, PROPOSED |
| T-KE-36 | Part 3, the resume line, y > 1 | Next: kit payload <x>, card <k> of <N>, <the row's title>. On the SeedHammer, with kit payload <x> loaded, start at card <k>. | author, PROPOSED |
| T-KE-37 | Part 2, no kit payload | Refugium Wallet writes no kit payload plan: the cards of <kit title> are more than one kit payload holds (255 records or 32,734 bytes). Engrave them by other means and tick each card here. | author, PROPOSED |

Placeholders: `<kit title>` is the kit card's built title; `<L>` a seat's or seed's letter; `<n>` a root's number;
`<C>` the phone wallet seed's own letter (W2-10); `<j>` a seat number; `<k>`, `<N>`, `<x>`, `<y>` as
E6-3 numbers them; `<kind>` the card's kind, `mr1`, `mk1` or `md1`; `<R>` the payload's records; `<first 8>` the first
8 characters of the card's index-0 string; `<last 4>` the last 4 of its highest-index string (S1 §14d's begins and
ends); `<path>` the saved file's path; `<holder>` as E6-4 item 2.

## E6-12 Quote rows

| Id | Cite | Quote |
|---|---|---|
| Q-1 | design/SPEC_create_6_9.md@df590a4a:L64 | default: neither appears in step 6's list. Only public plates are listed |
| Q-2 | design/SPEC_create_6_9.md@df590a4a:L113-114 | Tiles of kind MS1 are not listed (D-5). |
| Q-3 | design/SPEC_create_6_9.md@df590a4a:L331 | Refugium Wallet does not engrave in this version: it keeps the list, so that no plate is missed. |
| Q-4 | design/SPEC_create_6_9.md@df590a4a:L334 | Seed plates (MS1) are not listed: each is engraved where its seed is made. |
| Q-5 | design/SPEC_create_6_9.md@df590a4a:L151 | One block per row of step 6's list (label plate included when listed). |
| Q-6 | design/SPEC_ui_refugium_wallet.md@df590a4a:L4269 | Each ms1 plate carries its letter label (Q33) and shows "engraved in the seed sitting" or "engraved by <holder>". |
| Q-7 | design/SPEC_create_6_9.md@df590a4a:L723 | The SeedHammer job (W6). |
| Q-8 | design/SPEC_ui_refugium_wallet.md@df590a4a:L1322 | **The SeedHammer is the sitting** |
| Q-9 | design/SPEC_ui_refugium_wallet.md@df590a4a:L1324 | The public strings travel in cleartext and are overwritten right after engraving |
| Q-10 | design/SPEC_ui_refugium_wallet.md@df590a4a:L2008-2010 | ms1 plates are made on the SeedHammer from the words typed on its touchscreen (§4.6.3), so no cold seed reaches the online computer |
| Q-11 | design/SPEC_ui_refugium_wallet.md@df590a4a:L2859-2860 | Sealed Payload stays frozen. |
| Q-12 | design/SPEC_ui_refugium_wallet.md@df590a4a:L2909-2910 | The seed sitting's plan is typed on the touchscreen; it never rides a payload [A7-M1]. Seeds and ms1 strings never take this channel. |
| Q-13 | design/SPEC_ui_refugium_wallet.md@df590a4a:L3213-3214 | ms1 plates are made only from words typed on its touchscreen. |
| Q-14 | design/SPEC_ui_refugium_wallet.md@df590a4a:L4270 | Step 6 ends with one of two ticks: "wipe payload written; SeedHammer unplugged and in your custody", or "overwrite failed; the SeedHammer is kept at least as carefully as an ms1 plate, never where one is kept" |
| Q-15 | mr:crates/mr-codec/src/app/create/kitrun.rs@2c67cebf:L345 | "  ms1 plates: {}", |
| Q-16 | mr:crates/mr-codec/src/app/create/kitrun.rs@2c67cebf:L361 | "  root plates: {} (kept apart from the card and from these notes)", |
| Q-17 | mr:crates/mr-codec/src/app/create/kitrun.rs@2c67cebf:L653 | .map(\|x\| format!("extra plate for seat {}: {}", nb.seat(x.seat), cmd(x.seat))), |
| Q-18 | mr:crates/mr-codec/src/app/create.rs@2c67cebf:L4528 | r.line("(0, 0) md1 card:"); |
| Q-19 | sh:gui/bundle_flow.go@25abe8e:L501 | func bundleCardPlates(params engrave.Params, strs []string) [][]string { |
| Q-20 | design/SPEC_ui_refugium_wallet.md@df590a4a:L2895-2896 | keeps each payload to 255 records or fewer |
| Q-21 | me:crates/me-cli/src/sysw/wire.rs@aa1bc2db:L56 | (REGION_LEN - HEADER_LEN - TAG_LEN) / 2 = (65536 - 52 - 16) / 2 = 32734 |
| Q-22 | mr:crates/mr-codec/src/sitting/sealed.rs@2c67cebf:L258 | pub fn public_data_hash(records: &[&str], sealed: bool) -> [u8; 16] { |
| Q-23 | mr:crates/mr-codec/src/sitting/sealed.rs@2c67cebf:L268 | pub fn format_hash(h: &[u8; 16]) -> String { |
| Q-24 | design/SPEC_ui_refugium_wallet.md@df590a4a:L2880-2882 | between engraving days the SeedHammer stays unplugged in custody, and if it will leave custody the payload is overwritten first. |
| Q-25 | design/SPEC_ui_refugium_wallet.md@df590a4a:L2875-2876 | At load the user compares the **SeedHammer's** screen with the check sheet, never only with the sitting's screen. |
| Q-26 | crates/refugium-view/src/create/late.rs@77c2f2c9:L98 | pub fn engrave_groups( |
| Q-27 | crates/refugium-view/src/create/kits.rs@77c2f2c9:L232 | pub fn read_owning_extras(plate_lines: &[String], ctx: &KitContext) -> Kits { |
| Q-28 | C:memory/kit-engraving-rulings-2026-11-22.md@0c4065bdb:L19 | Q11 step 6 shows ms1 plates as letter-only rows. |
| Q-29 | C:agent-reports/kit-engrave-synthesis.md@0c4065bdb:L137 | recommend **an optional row, off by default, that does not block Done**. |
| Q-30 | C:agent-reports/kit-engrave-synthesis.md@0c4065bdb:L153-154 | recommend **numbers only** ("Card k/N · Plate p/q"; no names), to keep the neutral-plate rule. |
| Q-31 | crates/refugium-view/src/create/texts.rs@77c2f2c9:L281 | A file already exists at {path}. Replace it? |
| Q-32 | crates/refugium-view/src/create/texts.rs@77c2f2c9:L286 | Refugium Wallet could not write {path}: {error}. |

## E6-13 Errata (applied with the build that implements this spec)

- **E-K1 (C9-0 and C9-19, Q-7).** Strike "the SeedHammer job (W6)" from both lists and add: "Step 6's kit payload plan
  and its ticks: design/SPEC_create_6_engrave.md." Why: Q17.
- **E-K2 (C9-1 D-5, Q-1).** The default cell reads: "every seed plate is a letter-only row in step 6's Part 1
  (design/SPEC_create_6_engrave.md E6-3 item 1)". Why: Q11 (Q-28).
- **E-K3 (C9-4, Q-2).** C9-4 items 1, 2, 4 and 5 are replaced by design/SPEC_create_6_engrave.md E6-3 and E6-4; item
  3 (the label plate) stands; the string titles of item 2 stay as step 7's block titles (E6-8 item 2). C9-18's ruling on
  what step 6 is (its first STOP) gains: "Reversed 2026-11-22 by Q17: step 6 drives the SeedHammer through a kit payload plan
  (design/SPEC_create_6_engrave.md)." Why: Q17, Q11.
- **E-K4 (C9-12, Q-3, Q-4).** T-CE-01 is replaced by T-KE-01, and T-CE-04 is removed (T-KE-02 and T-KE-03 take its
  place). Why: Q17, Q11.
- **E-K5 (C9-5 item 4, Q-5; C9-20 item 6).** As E6-8 and E6-9. Why: rows are cards (E6-3 item 5).
- **E-K6 (UI D14, Q-8).** Add after the decision's last sentence: "Amended 2026-11-22 (Q2): the seed sitting runs in
  `mr-sitting` on the offline computer; the SeedHammer engraves its ms1 plates from the Sealed Payload the sitting
  writes, and typing the words on its touchscreen stays as the fallback and as a preset holder's way (Q15)." Why: Q2,
  Q15.
- **E-K7 (UI D16, Q-9).** Add: "Amended 2026-11-22 (Q4, the architect's §2): public strings travel in the systemwide
  container, unsealed; seed plates travel in the Sealed Payload, sealed." Why: Q4, Brian's goal rule that secrets go
  sealed.
- **E-K8 (UI §4.4, Q-10).** Replace the sentence with: "ms1 plates made at a sitting reach the SeedHammer in the
  Sealed Payload the sitting writes, unlocked on the SeedHammer with the plates password; a preset holder's plate, and
  any plate whose payload cannot be used, is made from the words typed on its touchscreen (§4.6.3). Either way no cold
  seed reaches the online computer." Why: Q2, Q15.
- **E-K9 (UI §4.4, Q-11).** "Sealed Payload stays frozen." becomes "The Sealed Payload carries only seed plates, in
  its version 2 (mnemonic-engrave's SPEC_encrypted_payload_delivery amendment)." Why: the architect's §2 and round 2.
- **E-K10 (UI §4.4, Q-12).** Replace with: "Seeds and ms1 strings never take this channel: a seed plate made at a
  sitting reaches the SeedHammer only sealed, in the Sealed Payload's own region." Why: Q2 and the goal's rule.
- **E-K11 (UI §4.4 accessibility, Q-13).** "made only from words typed on its touchscreen" becomes "unlocked or typed
  on its touchscreen"; the rest stands (the helper still sees each seed plate cut). Why: Q2.
- **E-K12 (UI §8 step 6, Q-14).** The cell's text up to "Kit sheets:" is replaced by "design/SPEC_create_6_engrave.md
  (the kit payload plan, its digest and ticks; seed plates as letter-only rows); its failure rows stand as written,
  except 'payload refused (mr1 records before the fork admits them)', which goes." Why: Q17, Q9.
- **E-K13 (UI §4.4, Q-25).** Under STOP-1 (a): add "At v1 the check sheet is the Payload Digest step 6 shows on the
  offline computer where the card was minted (design/SPEC_create_6_engrave.md STOP-1)." Why: SPEC_create_6_9 C9-18's ruling on where steps run
  put steps 6 to 8 on that computer.

## E6-14 Decided by the author (technical mapping, each with its reason)

1. mr-gui computes the digest from the plan's records and packs nothing. It writes the plan, `mr-sitting` packs it,
   and the SeedHammer's digest is computed from the loaded payload, so any difference shows at LOAD. UI §4.4's "pack,
   open, hash" moves to `mr-sitting` (E6-10 item 6), which is the program that packs.
2. One payload holds every public plate of every kit, with each copy as its own card, so the device's card numbers
   match step 6's rows one to one and the numbers on the steel are the same on every engraving day. Rejected: each
   card once with copies made by "start at card k" again (the device's sequence would skip about).
3. The plan is always unsealed: round 2 keeps mr1 and mk1 out of the Sealed Payload, and the systemwide container
   encrypts only secret records, so a "sealed" public plan would hold the same cleartext.
4. Seed rows count towards Done (Q11's purpose: a missed seed plate must not look like a finished kit), and each has
   the same tick, whether it was cut at the sitting or typed by its holder.
5. Extra mk1 plates are listed and counted (I-1): mr mints them for the set's recovery, and C9-4 left them out.
6. The md1 switch locks once a public plate is ticked, because N (the card count on the steel) changes with it.
7. A card's tick is stored as its strings' ticks, so the record keeps its form and an item saved by rw#170's build
   keeps its public ticks.
8. No time estimate is shown: the plate time on the kit door is unmeasured (the architect's M-1).
9. Rows are cards, not plates (the architect's ruling on review r1 I-3, 2026-11-22): the SeedHammer's kit list is per
   card (S1 §14d, §14e) and it starts a stopped card again at its plate 1, so a per-plate tick names a point the
   SeedHammer cannot start from. Rejected: per-plate rows from a Rust port of `bundleCardPlates` (a font and geometry
   port that has no vectors, and a resume line T-KE-25 would make the holder stop at).
10. Payloads are cut a kit at a time (the architect's ruling on review r3 I-1): S1 §14d offers a kit only for a
   payload that holds an mr1 card, and a cut between cards can leave a payload of mk1 cards alone. Rejected: amending
   S1 (GREEN); a further copy of the card at the head of each later payload (a card no row lists, so T-KE-25's compare
   fails); refusing y > 1 (a large Build my own set would lose the kit door).

## E6-15 Tests that change (each with its new expected value; files at 77c2f2c9)

| File | Test | New expected value |
|---|---|---|
| crates/mr-gui/tests/create_6_9_behaviour.rs | c69_engrave_list | Ann's kit rows "Ann's kit, the card" and "Ann's kit, key P"; Ben's kit the same with key B; Part 1 rows "Seed B plate, Ann's kit" and "Seed P plate, Ben's kit"; T-KE-03 in place of T-CE-04; step 7 opens only after every counted tick and a Part 4 choice |
| crates/refugium-view/tests/create_6_9.rs | c69_engrave_label_optional | the label row is last in the Creator's group with T-CE-03, and step 6 is done with it unticked once every counted row is ticked and T-KE-27 is chosen |
| crates/refugium-view/tests/create_6_9.rs | c69_engrave_rows_per_string | deleted; replaced by c6e_rows_per_card |
| crates/refugium-view/tests/create_6_9.rs | c69p_b_engrave_done, c69_rail_locked_reason | done needs every counted row (Part 1 included) and a Part 4 choice |
| crates/refugium-view/tests/create_6_9.rs | c69p_b_heads | the intro is T-KE-01 |
| crates/refugium-view/tests/create_6_9.rs | c69_spotcheck_one_char | the step 6 tick of the card holding the string is cleared, and the Part 4 choice with it |
| crates/refugium-view/tests/create_6_9.rs | c69_untick_engraved_resets_spot | unticking a card gives every block of its strings new ranges and empty fields |
| crates/refugium-view/tests/create_6_9.rs | c69_done_chain_untick_engrave, c69_misengraved_saved_reopen, c69p_b_step_record_replaced | the same, ticking and unticking cards (and Part 1 rows and the Part 4 choice where step 6 must be done); the record also holds "seeds", "md1" and "end" |
| crates/mr-gui/tests/create_6_9_behaviour.rs | c69_ticks_saved_reopen | the same as tick_all before the save; after the reopen Part 1's ticks and the Part 4 choice are as saved |
| crates/refugium-view/tests/create_6_9.rs | tick_all | ticks every counted row of Parts 1 and 3 and chooses T-KE-27 (helper; every caller unchanged otherwise) |
| crates/mr-gui/tests/common/mod.rs | c69_reach_step9 | the same as tick_all, then as today |
| crates/refugium-view/tests/save_file.rs | sl5_step_record_saved_on_tick | the same as tick_all, then as today; the record holds "seeds", "md1" false and "end" "wiped" |

## E6-16 TRACE rows (new tests; the test function carries the row name)

| Row | Section | Rule (the expected output) |
|---|---|---|
| c6e_seed_rows_preset | E6-3 item 1, E6-4 item 2 | owner-heir fixture: Part 1 rows "Seed B plate, Ann's kit" then "Seed P plate, Ben's kit", each with the hint "engraved by Ann" or "engraved by Ben" and the tick "<title>, Engraved"; Part 1 rows have no handshake line and no plan file holds anything of them |
| c6e_seed_rows_bmo | E6-4 item 2 | Build my own with a drawn seed B, a record seed D and root 1: rows "Seed B plate, …" with "engraved in the seed sitting", "Seed D plate, …" with "engraved by <D's holder>", and "Root 1 plate, …" with "engraved in the seed sitting", in that order |
| c6e_seed_rows_count | E6-4 items 6 and 7 | every Part 3 row ticked and T-KE-27 chosen, one Part 1 row unticked: step 6 not done and step 7 locked; ticking it makes step 6 done |
| c6e_rows_per_card | E6-3 item 5 | owner-heir fixture: Part 3's row titles are exactly "Ann's kit, the card", "Ann's kit, key P", "Ben's kit, the card", "Ben's kit, key B", one tick each; key P's two strings (111 and 108 characters) are one row and ticking it adds both to "engraved"; no Part 3 title, handshake or resume line holds the word "plate" (RED at 77c2f2c9: six rows, one per string, as c69_engrave_rows_per_string pins) |
| c6e_hot_kit_tiles | E6-3 items 1 and 2 | Build my own with the phone wallet on, mr's creator kit line `  ms1 plates: seed B, hot child 24/5 of seed B`: the Creator's kit shows its card and key rows in Part 3 and they are in the plan; Part 1 has `Seed B plate, …` and `Phone wallet seed plate (HOT SEED D)` once each; with every other row of the Creator's kit ticked, T-KE-24 shows under it only once `Phone wallet seed plate (HOT SEED D)` is ticked too; with the phone wallet's parent seed an heir's (the `hot child` entry on that heir's kit line), the same holds for the heir's kit, and the Creator's T-KE-24 does not wait for that row; a kit read plain (no row title for its token) shows mr's panel and step 6 is not done (RED at 77c2f2c9: the kit reads plain, zero tiles) |
| c6e_card_copies | E6-3 item 2 | owner-heir fixture: card 1 of 4 is Ann's card, card 2 Ann's key P, card 3 Ben's card, card 4 Ben's key B; the two card copies are cards 1 and 3, each with its own row and tick |
| c6e_extra_plates_listed | E6-3 item 3 | the Creator-only set of s6_creator_only_kit_save_holds_extra_plates: group "Extra mk1 plates" with "Extra mk1 plate for seat @0" and "Extra mk1 plate for seat @1", counted for Done (RED at 77c2f2c9: no such rows) |
| c6e_md1_switch | E6-3 item 4, E6-4 item 4 | the switch shows off and the plan has 4 cards; on: group "The (0, 0) md1 card" last with its rows, the plan ends with `card 5 md1` and mr's md1 strings, Done does not wait for its ticks; with a Part 3 row ticked the switch is disabled with T-KE-26 |
| c6e_payload_digest | E6-6 | the owner-heir fixture's Part 2 shows the digest equal to `format_hash(public_data_hash(records, false))` of the plan's records, and a vector test gives "4071 0d02 20ed 3195 a4ad 0ba2 7c07 e1c4" for S-A's record and "2132 5069 9096 0fc4 897c 09c9 65d1 791a" for S-J's |
| c6e_plan_file | E6-5 | "Save the kit payload plan…" writes `refugium-kit-<id8>-1.txt` whose lines are exactly: `refugium-kit-payload 1`, `set <id>`, `payload 1 of 1`, `digest <8 groups>`, `records 6`, then `card 1 mr1`, its `record` line, `card 2 mk1`, its two `record` lines, the same for cards 3 and 4, `end`; T-KE-12 names the path |
| c6e_plan_refuses_non_public | E6-5 item 3 | a plate source whose seat plate string starts `ms1`: no file is written and T-KE-31 shows; the same for an upper-case mk1 string |
| c6e_payload_split | E6-3 item 6 | the cut on six kits, each an mr1 card of 1 string and an mk1 card of 49 strings, every string 96 characters: payload 1 holds kits 1 to 5 (cards 1 to 10, 250 records), payload 2 kit 6, its cards numbered card 1 of 2 and card 2 of 2; on seventeen kits, each one mr1 card of 10 strings of 200 characters: payload 1 holds kits 1 to 16 (32,159 bytes), payload 2 kit 17; on two kits, each an mr1 card of 1 string and an mk1 card of 99 strings, and an extra mk1 card of 100 strings, every string 96 characters: payload 1 holds kit 1 (100 records), payload 2 kit 2 and the extra card (200 records), numbered cards 1 to 3 of 3; no card is split and every payload starts with an mr1 card; owner-heir with a plate source whose two seat plates hold 150 mk1 strings of 96 characters each: payload 1 holds Ann's kit, cards 1 and 2 (151 records), payload 2 Ben's kit as its cards 1 and 2 of 2, step 6 shows two Part 2 blocks with T-KE-34 ("Kit payload 1 of 2: ", "Kit payload 2 of 2: "), their files are `…-1.txt` and `…-2.txt`, Ben's card row's handshake is T-KE-35 starting "Kit payload 2, card 1 of 2: mr1" and Ben's key B row's starting "Kit payload 2, card 2 of 2: mk1"; one kit of an mr1 card of 1 string and an mk1 card of 255 strings of 96 characters (256 records): no file is written, Part 2 shows T-KE-37 and no Payload Digest, Part 3 shows no handshake line, and step 6 is done once every counted row is ticked and T-KE-27 is chosen |
| c6e_handshake_line | E6-4 item 4 | owner-heir fixture: the four rows' T-KE-20 lines are "Card 1 of 4: mr1, begins mr1q2qyy, ends 3q0s", "Card 2 of 4: mk1, begins mk1qplq0, ends 8pfq", "Card 3 of 4: mr1, begins mr1q2qyy, ends 3q0s", "Card 4 of 4: mk1, begins mk1qpe88, ends yfdq" (begins from the index-0 string, ends from the highest-index string) |
| c6e_resume_line | E6-4 item 4, E6-7 | after ticking cards 1 and 2: T-KE-23 reads "Next: card 3 of 4, Ben's kit, the card. On the SeedHammer, start at card 3."; saved and reopened: the same line |
| c6e_kit_complete | E6-4 item 4 | Ann's Part 1 and Part 3 rows ticked: T-KE-24 under Ann's kit only |
| c6e_untick_clears_end | E6-7 item 3 | T-KE-27 chosen, then a Part 3 row unticked: no Part 4 choice, step 6 not done; a Part 1 row unticked keeps the choice; T-KE-27 chosen with card 4 unticked, then card 4 ticked: no Part 4 choice, step 6 not done |
| c6e_step_record_keys | E6-9 | a save after ticking both seeds, md1 on and T-KE-30: the record holds "seeds" with both names, "md1" true, "end" "failed"; a record without those keys reopens with Part 1 unticked, md1 off, no choice, and step 6 not done |
| c6e_old_record_resave | E6-9 | a live finished setup's record with "seeds", "md1" and "end" removed: its file ends Receive's wait; opened, Continue gives step 6 and step 6 opens; saved again, the flags are all false and Receive's wait reads "Finish Engrave first." |
| c6e_wait_file_engrave | E6-9 | a saved file not open, its step record's flags all false: Receive's wait reads "Finish Engrave first." |
| c6e_wait_file_register | E6-9 | a saved file not open, steps 6 and 7 done: Receive's wait reads "Finish Register signers first." |
| c6e_wait_file_bmo | E6-9 | a saved Build my own file not open, step 7 done and step 8 not: Receive's wait reads "Finish Closing sitting first." |
| c6e_spot_blocks_per_string | E6-8 | step 7 has one block per string of each Part 3 card in engraving order, an extra mk1 card's titled "Extra mk1 plate for seat @0, string 1 of <m>" (`<m>` its card's string count); the md1 card unticked has none |

## E6-17 STOPs (safety; written to the recommendation, for Brian)

### STOP-1 What the holder compares the SeedHammer's Payload Digest with (safety)
UI §4.4 says the user compares the SeedHammer's digest with a check sheet the online app made, never only with the
sitting's screen (Q-25). At v1 every Create step through 8 runs on the offline computer (SPEC_create_6_9 C9-18, "Where steps 8 and 9 run at v1"), so
step 6's digest is the Sitting image's own screen.
- (a) Compare with step 6's digest on the offline computer. The card itself was minted by mr-gui on that image, so an
  online check sheet would only repeat what a bad image made; the digest still catches a wrong or reordered record
  between mr-gui, `mr-sitting` and the SeedHammer.
- (b) Before engraving, open the saved item on the online computer and write the digest it shows on paper. It adds a
  trip, and the online app recomputes from the same strings the stick minted.
- Recommendation (a). This spec is written to (a) (E6-4 item 3, T-KE-12, E-K13).

## E6-18 Not in this spec

The SeedHammer's kit door, marks, refusals and screens (S1, S2). The Sealed Payload of seed plates and its
password (S1b, S3). `mr-sitting`'s kit command, writer and wipe (S3), so T-KE-12 and T-KE-29 name no command. The
packing of a card onto plates, its plate count and plate numbers (the SeedHammer's, S1 §14e). On-device read-back (post-v1, Q12). A Plates page entry (C9-19).

## E6-19 Build impact

1. Phase order: after rw#170 merges; phase A the list, numbering and payload cut (E6-3, E6-4 items 2, 4 and 5), with the
   tests of E6-15; phase B the plan file and the digest (E6-5, E6-6); phase C the record and step 7 (E6-8, E6-9).
   Every E6-16 row is shown failing before it passes.
2. **No packer in rw.** mr-gui packs nothing and numbers no plate (E6-3 item 5, E6-10 item 2): refugium-view has no
   plate-packing function and no plate-pack vector file, and phase A pins no plate count. S5's plate-packing vector
   contract has no rw side (the architect's ruling on review r1 I-3), so S2 owes rw no generator.
3. No mr change: `public_data_hash` and `format_hash` exist at 2c67cebf (Q-22, Q-23).
4. Texts: T-KE-01 to T-KE-37 go to the wording review as PROPOSED, and the build logs any change.
5. The toolkit manual does not change (no `mr` or `md-cli` text changes).

## E6-20 What the gate checks, and what it does not

Checks: every cite resolves at its allowed commit; every Q row occurs in its cited lines; every T-KE id is defined
once in E6-11 and named outside it, and every one named is defined; every Q id named is defined once; every E6-16
TRACE name is a unique `c6e_` name with non-empty cells; STOP ids run without a gap, each is named outside E6-17 and
has a "Recommendation"; every test E6-15 names exists at 77c2f2c9; no fenced code block; no hedge word in E6-11.
Does not check: that a text reads well or is the right decision; that a STOP's options are complete; that a TRACE row
is achievable; that E6-15 lists every test that changes; the fork, S1, S1b or S3 behaviour E6-10 relies on.
