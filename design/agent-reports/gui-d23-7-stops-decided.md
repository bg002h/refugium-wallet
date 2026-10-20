# GUI D23-7 STOPs 1 and 2: decisions

Decided by the coordinator's decision agent (Opus), acting for the coordinator
under the autonomy Brian granted through lane D23's final merge, not for Brian.
Inputs: `gui-d23-7-stop-1.md`, `gui-d23-7-stop-2.md`, the build report
`gui-d23-7-build.md`, plan lane D23 (phase D23-7, "Implementer protocol (D23)",
"D23 rulings", MR-2 and MR-3 among them), UI spec draft 24 §4.2.1 rows R9, R10
and R14, §12.1's run-state table (rows E1, E8, E18, E24, E25, E33, E34), §12.2
"What Balance shows" and "Reads", §12.3 whole and §5.4, and FOLLOWUPS
`gui-d23-2-provisional-stops` to `gui-d23-6-provisional-stops` (no decision
here contradicts one of those; D23-3 STOP 2's switch to A′ and D23-3 STOP 3
are the nearest ratified analogues and are followed). The PROVISIONAL
decisions have lines in FOLLOWUPS `gui-d23-7-provisional-stops` (status
`owed-to-brian`).

No STOP is PARKED: no option decided here gives a wrong card, address or seat
binding, or puts funds at risk. The PSBT is unsigned, its change address was
derived by mr and Core in agreement at the Build that made it, and no decision
keeps a PSBT after a Build that found its basis changed.

| STOP | Part | Class | Decision | Build |
|---|---|---|---|---|
| 1 | (a) a new Watching (E1, E8, E25, a new run) | BOUND (§12.2 "Reads" with §12.3 Save) | the PSBT never shows again | the stand-in; new row kills the mutant |
| 1 | (b) Balance items 6 and 7, same Watching | PROVISIONAL | hidden while Send is disabled, shown again after a good Refresh | the stand-in; new row kills the mutant |
| 1 | (c) Build again, ending without a PSBT | PROVISIONAL | rows R10 and R14 (and an unreadable result) keep the Review and Save, with the row's text; a Send state or a field refusal replaces them | a change: the stand-in replaced on every ending |
| 2 | the Review's line forms | PROVISIONAL | option A, as built | the stand-in; new row pins the words |

## STOP 1 (a): a new run reaches Watching (rows E1, E8, E25, a new run)

**Class: BOUND.** Two sentences decide it together:

- §12.2 "Reads": "No amount read before the latest run reached Watching is ever
  shown: a read counts only when it was made after it (an import or rescan
  that ended moments before may have found more than an earlier read saw)."
- §12.3 Build: "Save is never shown without the Review of the PSBT it writes."

The Review is made of amounts Core gave (each output's amount, the result's
`fee`, the inputs' sum from `decodepsbt`). After rows E1, E8 and E25 there are
no kept results (E1 and E25: "steps 5 and 6's results cleared … no kept
results"; E8: "no longer kept results until row E5 starts a run again"), so
Send is enabled again only after a new run reaches Watching. From then on the
Review's amounts were read before the latest run reached Watching, so the
Review is never shown, and Save cannot be shown without it: the PSBT is
dropped. Row E18 drops it in words ("a PSBT not yet saved is dropped"), and
its last column is "as row E1: no kept results", the same effect as E1 and
E25.

**Decision.** Option A, as built (`SendModel::shown_result`'s watch-stamp
filter). C is excluded by the sentences above; B agrees here.

**Row.** `stop_1_new_watching_drops_psbt`: for E1, E8, E25 and a new run (Check, then
"Watch this setup" again), a built PSBT, then Watching again and a good
Balance read: Send enabled, no Review, no Save, no PSBT held. The mutant that
drops the stamp filter brings the Review back and fails it.

## STOP 1 (b): Balance's items 6 and 7 while the same Watching stands

**Class: PROVISIONAL.** §12.3 says only "Send is enabled only while Balance
shows amounts …; otherwise it is disabled with Balance's text". Nothing says a
disabled Send drops its PSBT; the one drop the spec names besides a field
change is row E18's.

**Nearest wording.** §12.1 rows E24 and E34 (a Balance read ended by row R10 or
R14): session facts and step 5 and 6 results "unchanged"; ruling MR-2 reads
those rows' "in place of that job's result" as not replacing an earlier result
("a failed job changes nothing"). The Review's amounts were read after the
latest run reached Watching, so §12.2's rule (part (a)) does not exclude them.

**Decision.** Option A, as built: while Send is disabled the Review and Save
are not shown and `psbt()` gives nothing; after a good Refresh under the same
Watching both show again. Correct and fail-closed: nothing is offered for Save
while Balance cannot show amounts. Least work: a Refresh that meets a passing
scan or a stale tip does not cost the holder a Build (Brian 2026-10-20,
"minimize user work while being correct"; D23-3 STOP 2 switched to A′ for the
same reason: block until undone, not clear and redo).

**Alternative.** B: drop the PSBT whenever Send is disabled. Switch: in
`SendModel::view` and `SendModel::psbt`, clear `result` when the gate is off
(a `&mut` step in the bridge), and invert the row.

**Row.** `stop_1_balance_refresh_hides_then_restores`: items 6 (`scanning`), 7
(R10) and 7 (R14), each a case: Send disabled, no Review, no Save, no PSBT;
then a good Refresh: the same Review and Save again, `psbt()` the same bytes.
The mutant that drops the PSBT while Send is disabled fails it.

## STOP 1 (c): "Build PSBT" pressed again, ending without a PSBT

**Class: PROVISIONAL.** §12.3 removes the Review only on a field change and
row E18 (JS-12). Rows R10 and R14 put their text "in place of that job's
result"; R9 gives "the state **Not built**"; the change step "stops Send with
that state"; `isvalid` false and the sum check give a field's refusal text.
Which of these removes an earlier Review is not said.

**Nearest wording.**

- Ruling MR-2 (D23 rulings): "Mint pressed again on a Minted card that then
  ends by row R10 or R14, or by any other failure, keeps the earlier card; a
  failed job changes nothing", and it decides "that rows E24 and E34's 'in
  place of that job's result' do not replace it". E24 itself keeps a Check's
  earlier results: "step 5's state and results from before this Check was
  pressed". Rows E24 and E34 name the Build in the same words.
- Row E18 treats the two results differently: "a Minted card (§8.3) stays on
  screen; … a PSBT not yet saved is dropped". A card does not depend on the
  wallet's coins; a PSBT does. So MR-2's "any other failure" does not carry
  over whole: a Build that ends because the coins, Core's funding or the change
  address no longer agree has found that the earlier PSBT's basis changed.

**Decision.** Neither A nor C whole; the split the spec's own wording draws:

- Rows R10 and R14 (§12.1 E24, E34), and a result the Build cannot use (D23-2
  STOP 3c, ratified: such a result is treated as row R10's): the earlier
  Review and "Save unsigned PSBT…" stay, with that row's text shown above them;
  the text goes when the next Build starts (D23-3 STOP 3, ratified: the
  refusal panel goes "when the next Mint job starts") or with the Review at a
  field change. These replies say nothing about the wallet's coins or the
  change address, so keeping is correct, and a stray press of "Build PSBT"
  while the node's tip is stale does not discard an unsaved PSBT.
- Row R9 (the state **Not built**, E33), a change-step state (Addresses
  disagree, mr's refusal, **No member (0, 0)**, no unused change address),
  `isvalid` false and the sum check: the later Build's result replaces the
  Review, as built. Each is either a Send state that excludes "built" or a
  finding that the funds or the change address changed since the PSBT was
  built; keeping the PSBT would offer for signing one Core has just declined to
  fund, or one built beside a change address that no longer checks.
- Row E18 (JS-12): dropped, as built (bound).
- A Build that ends with a PSBT replaces the earlier one, as built.

**Alternative.** A (the stand-in): every later Build's ending replaces the
Review. Switch: in `SendModel::finish_build`, remove the `keep_beside` arm
(rows R10, R14 and unreadable then give `Shows::Text`), and invert
`stop_1_rebuild_reply_keeps_review`. Or C: keep on every ending but E18; switch
by routing every non-E18 arm through `keep_beside`, and invert
`stop_1_rebuild_state_drops_review`.

**Rows.**

- `stop_1_rebuild_reply_keeps_review`: a built PSBT, then Build again ending
  by R10, R14 and an unreadable result, each a case: the Review, Save and the
  PSBT's bytes stay, the row's text is shown, Build is enabled; Save still
  writes; a further Build start removes the text and keeps the Review. Fails
  on the stand-in.
- `stop_1_rebuild_state_drops_review`: a built PSBT, then Build again ending
  by R9, the sum check and an "Addresses disagree" change step, each a case:
  no Review, no Save, no PSBT held. The mutant that keeps the Review on every
  ending fails it.

## STOP 2: the Review block's line forms

**Class: PROVISIONAL.** §12.3 Review gives the content and three texts
verbatim ("Change, back to this setup", the fee warning, "Not signed. …") and
no label, form or order for the other lines.

**Nearest wording.** §12.3's own nouns and order ("each output's address and
amount, the change output … marked "Change, back to this setup", the fee …
and the inputs' count and sum"); §5.4 ("Amounts always show 8 decimals with
"." as separator") and §12.2's unit "sBTC"; the field-name-and-colon form of
§12.3's own refusal texts ("Amount: …", "Fee rate: …") and of D23-2 STOP 1's
ratified "Port: from 1 to 65535.".

**Decision.** Option A, as built (`send::texts::output_line`, `fee_line`,
`inputs_line`), in §12.3's order:

- each output in the PSBT's order: `<address>: <amount> sBTC`; the change
  output `<address>: <amount> sBTC (Change, back to this setup)`;
- `Fee: <amount> sBTC`;
- `Inputs: <count>, <sum> sBTC`;
- the fee warning, when it applies;
- the "Not signed. …" text, last.

No new word beyond the spec's nouns; each line is one selectable text, so an
address can be compared with a signer's screen. B (a table) adds layout and no
correctness; C is the spec thread's to write.

**Alternative.** Other words or a table. Switch: the three functions in
`crates/refugium-view/src/send/texts.rs`, and `stop_2_review_line_forms`.

**Row.** `stop_2_review_line_forms`: the built Review's lines exactly (change
at position 1), and with the fee warning, its place before the "Not signed"
text. Any change of words or order fails it.
