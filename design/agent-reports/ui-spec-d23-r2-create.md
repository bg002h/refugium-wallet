r2-create: 0C/1I/3M/1N

# UI spec draft 23, review r2, slice create (§4.1.1, §8.3, §8.4, MD23-1..5, MD23-18)

Reviewer: Opus, brief says medium (the session cannot read its own effort
label; Brian, please check it was not low). Branch `spec/ui-create-restore`
at 1841828 (fold b092499). mr at origin/master 94757414, `mr` built from
`git archive` of that tree with its own CARGO_TARGET_DIR
(`/scratch/code/shibboleth/review-ui23-r2-create-target`, removed with the
source copy afterwards). Signet test records only (REC0 bacon, REC1 zebra,
API spec §8.2); no seed was put on any command line.

## Machine checks run

- `CreateArgs` at 94757414: 71 `pub` fields. Every one is named in §8.3
  (`keys` as `keys.keys`); the only backticked underscore names in §8.3
  outside the struct are `plates_to_destroy` and `set_id` (not request
  fields). 0 missing.
- The §8.3 example mints again: exit 0, set id `c28a084c0fcb06a1`, card
  digest `7cd98b1f15bf0b1b`, and the card string §8.3 prints is in stdout.
- r1 I-2's fold (the path call): `create` with no `--keys` was run for
  every preset (`owner-heir`, `2of3-heir`, `3of5-2heirs`, each with and
  without `-tr`) with both `--preset none` and `--preset classic`, and with
  one seed on two seats (`--seat-map A,A,D,P`, no `--same-seed`). Every run
  gives exit 1 with the line `mr: create needs a key for every seat: …`,
  listing each seat's path. No consent refusal comes before the path line,
  so step 3 cannot deadlock behind a consent that only step 4 offers.
  With the sibling question unanswered, the result is mr's sibling refusal,
  which goes to the "Correct what mr names" state.
- `owner-heir --preset classic` with both records mints (exit 0, warnings
  only): no consent is needed.
- Key-field journeys: a record bound twice (`@0=@1=[…]`) is refused with
  code 1. A chunked mk1 plate pasted with a newline between its strings is
  accepted. A path written `m/…` inside the brackets is refused with code 1.
  A record from another network's path is refused with code 1 and mr's
  hint. Two different seeds typed with the same letter are refused with
  code 1 ("two different seeds with letter B"). A mainnet `xpub` encoding
  of the same key at the signet path is accepted (the same key, so this is
  no finding).
- Each §8.3 and §8.4 citation resolves at 94757414 to the text named:
  create.rs 1330, 1567, 1663, 1669, 188, 5017; current.rs 536; seedrun.rs
  22; kits.rs 225, 3598, 3806, 4519, 4548; guard.rs 1068; kitrun.rs 441;
  plates.rs 1073; common.rs 954; seat.rs 77-80. The `--seat-lines` flag is
  `VerifyArgs::seat_lines`.
- mr's `--time` is the tip's median time past (`create.rs:147`). This
  matches §4.2.1, which reads `getblockchaininfo` `mediantime`. Off mainnet,
  mr's tip check only warns (`tip.rs:99-110`), so the consent `accept_tip`
  is never needed on signet.
- No RNG, salt or nonce appears in the slice. No request field carries a
  seed.

## r1 C/I check

- r1 I-1 (Manual): fixed as the fold record says. Step 1 shows Manual
  disabled with the MD23-18 text, and `template` is in the defaults list.
- r1 I-2 (no path at step 3): fixed. See the runs above. The new
  not-Synced text and the gating line are consistent.

## Re-grade of deferred minors in text the fold changed

- create M-5 (the entropy ruling is not in §8.3 or MD23-1): the fold edited
  MD23-1's cost text. The finding stays Minor.
- create M-1 to M-4 and N-1: their text was not changed.

## Important

### I-1 [pre-existing] Step 2 never says what a seed's letter is, and a wrong letter mints a wrong card with no refusal

Location: §8.3 step table, row 2 ("the letters of the seeds their kit
holds; per seat, the seed (letter) that fills it"), and the `seat_map`
field.

Journey: this round every seed is made by its holder outside Refugium. No
Sitting image or seed sitting tells the holder the letter (§4.6.3 item 2
assumes one). A seed's letter is the block of its first word (mr1 §5c:
"the top 4 bits of the entropy"). Nothing in §8.3, §8 or §4.6.3 tells the
holder this, and nothing gives the screen a hint text for the field. A
plausible holder types the initial of their name, or "A".

What mr does (run at 94757414, `owner-heir`, records REC0 (bacon, letter
B) and REC1 (zebra, letter P)):

- With `--seat-map C,P --role creator=creator:C`, it exits 0 and mints a
  card with digest `5a2cfb48107bda91`, not `7cd98b1f15bf0b1b`. The set id is
  the same.
- With `--seat-map A,B`, it exits 0 and mints a card with digest
  `e588e803dbdadf03`.

mr cannot check a typed letter against a record. It only prints "seat map
unverified / seat 0: letter C typed, not checked against a seed … must run
`mr verify … --seeds …` … before the first deposit"
(`crates/mr-codec/src/seating.rs:5909`). That check needs the seed, and
this round's Refugium cannot run it (D13), while Restore and Receive accept
the card.

The result is a minted card whose seat map and kit notes are wrong. For
example, the kit notes say "engrave letter C as a plain label next to this
ms1 plate" for seed B. This is a wrong result, not a refusal, so the
likelihood test does not lower it. It is also an undecided point: a Sonnet
implementer must make up the field's help text or leave it out.

Fix text (add to §8.3 after the step table):

"**The seed's letter** (step 2). Each seed's letter field takes one letter
A to P. Under it, step 2 shows mr's seed-letter table verbatim, as a
fixture: the line `seed letters (a seed's letter is its word 1's block of
128 in the English list):` (`crates/mr-cli/src/create/seedrun.rs:241`)
and its 16 lines `A: abandon … avocado` to `P: useless … zoo`, under the
hint "Your seed's letter is the block its first word falls in. Refugium
cannot check it." On Minted, step 4 repeats in amber, above the panel,
each stdout line that begins `seat ` and contains `typed, not checked
against a seed`."

## Minor

- M-1 [fold] §8.3 step 1 offers the `-tr` presets in Advanced, but MD23-17
  makes Send refuse `tr(` members. A holder can mint and fund a set that
  this version cannot build a PSBT for, and is not told. Fix: add "Send in
  this version refuses taproot members (MD23-17)" beside the `-tr` choice.
- M-2 [pre-existing] The sibling tick "No other card of mine uses these
  keys" asks only the creator. This round every seat's seed is a holder's,
  while mr's question covers every mr1 or md1 card on these origin paths
  for any of the seeds.
- M-3 [fold] Step 3's "Correct what mr names" state can show mr's step-2
  refusals. These name `--role`, `--seat-map`, `--sibling` and
  `--no-other-cards-on-these-paths` (run: "the sibling question is
  mandatory: … --sibling CARD … --no-other-cards-on-these-paths"), and
  §4.1.1's fixed legend list has no line for any of them. §8.3 also does
  not say when step 2 counts as complete. Fails closed.

## Nit

- N-1 [fold] Step 3's path line gets the `--keys` legend, "`--keys` is the
  field Plates and key records.", but that is Restore's field name.
  §8.3's per-seat key field has no name.

## Not covered

- Mints of `2of3-heir` and `3of5-2heirs` with keys were not run. Only
  records for bacon @0 and zebra @1 exist, and making more would put a seed
  on the command line. Only their no-key path lines were run.

## Design concern (ungraded)

mr's kit-note lines, which the GUI shows verbatim, tell holders to "type
seed B's words on its standard input" (`ms encode --phrase -`) and to run
`mr verify --seeds "THEIR_SEED"` on the command line. Both go against
Brian's 2026-10-19 entropy ruling (from a file, stdin redirected, never
argv). These are mr's texts and would need a cross-repo ask.
