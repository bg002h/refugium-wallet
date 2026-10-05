# UI spec fold check R32 (re-check of draft 22, a468240)

Reviewer: independent adversarial re-check. Scope: `design/SPEC_ui_refugium_wallet.md` at
a468240 (UI spec draft 22), the fold of R31 (`UI-R31-fold-check.md`), the spec mirror of
plan review R18 (`PLAN-R18.md`, M6 and N5) and the UI brainstorm ruling 2026-10-05 04:55Z
R18 rulings (R18-M1, R18-M5), with the 04:40Z ruling (and refinement) and the 04:55Z ruling
(all addenda) as the rule base; diffed against 8ab1c67. Agreement is checked against
`design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at a468240 (§3b, §3a, erratum 7, H0, S3, S4, S7,
A7, A9). Line numbers are the spec at a468240 unless marked "plan". The working-tree spec
is byte-identical to a468240.

## 1. Fold completeness

| Input | Spec text | §15 row | Verdict |
|---|---|---|---|
| R31-M1 / plan R18-M6 record wording | L444-450 (raw reads primary, shipped in the record, preimage derived, S3 re-derives at build and load) | L2397 | OK; matches plan §3b L349-359 and S3 L1335-1342 |
| R31-M2 permanence | L487-488, L492-500; Failures L670-676 | L2398 | Folded; "only for an id with no record" mis-attaches in the revision-id paragraph (R32-N1); new "yet" text variant (R32-M4) |
| R31-M3 no-id cases | CHIPID paragraph L379-383; step 1 L588-594; image check L536-538 | L2399 | Three precheck cases OK. The image check's uncorrectable walked row is missing, and §15 says the list is complete (R32-M1) |
| R31-N1 doubled citation | L591-592 | L2400 | OK |
| R31-N2 retag | L481-482, L499-500, L591-592, L602-603, L668-669; table row L2389 | L2401 | OK; no live "[R17 mirror]" left |
| R31-N3 header | L117-121 | L2402 | OK; "pointer refusal" is narrower than the ruling's fixed-row refusal (R32-N5) |
| R31-N4 / plan R18-N5 preamble | L2383-2387 | L2403 | OK; but the new R31 preamble repeats the class (R32-N2, R32-N3) |
| R31-N5 walked row | L474-476 definition; L500-504 | L2404 | Defined and used throughout; the definition is vaguer than plan §3b (R32-M3) |
| R31-N6 "yet" | L484-486 | L2405 | Folded as a new text variant, not as a ruling or a recorded keep (R32-M4, RULE) |
| R31-N7 plan-side | plan S4 Done-when L1568 | L2406 | OK |
| R31-N8 pronoun | L386 | L2407 | OK |
| 04:55Z R18-M1 (condemnation wins, (iii), CHIPID-only) | L504-507; step 1 L595-597; Failures L658-660 | L2408 | OK, matches plan §3b L340-342, S4 L1445-1447, V14 |
| 04:55Z R18-M5 (only boot-ROM-read rows condemn; never-read uncorrectable refused, permanent) | L480-482, L496-497, L502-504; step 1 L601-603; Failures L668-672 | L2409 | Folded; L481 wording is vacuous (R32-M2); the general sentence is unscoped (R32-M5); the "boot ROM reads" set is not given or pointed to (R32-M3) |

## 2. Rule consistency across the spec

- **Revision-id inputs, encoding, byte comparison.** Unchanged (L425-453). Consistent.
- **Raw reads primary, preimage re-derived.** L444-450 now matches the 04:55Z ruling and
  plan R17-M2. The R28 and R30-M1 §15 rows are marked history. Consistent.
- **Recording and the #4-only exception.** Unchanged text (L453-472), consistent with
  §15 and plan.
- **Walked-row definition and use.** One definition (L474-476), used in the CHIPID
  paragraph (forward reference), the revision-id paragraph, step 1 and Failures. The
  definition does not say whether the address row and the strings of invalid
  definitions are walked, on which the R18-M5 refusal depends (R32-M3).
- **Precheck order.** Fixed bits (any fault condemns, no id) → complete sequence to the
  image check → id → unreadable revision row or uncorrectable boot-ROM-read walked row
  ((iii), no id, condemnation wins) → refusals. Step 1 and Failures agree with each
  other and with plan S4.
- **Condemnation precedence.** Revision-id paragraph (fixed-row refusal), step 1 ("the
  refusals below"), Failures ("the refusals below"). The wider wording in step 1 and
  Failures has no different effect: the other refusals need an id the condemned board
  does not have, and plan §3b says "every refusal of this item". Consistent.
- **Only boot-ROM-read rows condemn.** Stated at L503-504 without a scope (R32-M5).
- **Permanent refusals.** Known id with different rows, pointer/string on a fixed-bit
  row, non-clean walked row, never-read uncorrectable row: "under every release" in the
  revision-id paragraph and Failures. Consistent; the sentence at L487-488 reads badly
  (R32-N1).
- **CHIPID-only form.** Precheck cases consistent in the CHIPID paragraph, step 1 and
  Failures; the image check lacks the uncorrectable walked-row case (R32-M1).
- **CHIPID change vs same-CHIPID OTP change.** Unchanged; steps 3 and 5, Failures L661-663,
  (i) list. Consistent.

## 3. Plan agreement (a468240)

- **§3b** (plan L276-370). Item 5's walked set, the boot-ROM-read set, the precedence and
  V13-V15 agree with the spec in substance. The spec lacks the image-check no-id case
  §3b L364-365 names ("an uncorrectable walked row the boot ROM reads there") (R32-M1),
  and the definitions behind "walked row" and "a row the boot ROM reads" (R32-M3).
- **§3a row** (plan L236). Agrees on causes and permanence; it states the fixed-row and
  non-clean refusals twice and gives no precedence (R32-N4, plan-side).
- **Erratum 7** (plan L183-196) and **risk 9** (plan L1920-1930). Agree.
- **H0** (plan L617-700). Raw reads primary; clean-row and pointer confirmations; ECC
  semantics on the bench; #4-only exception. Agrees.
- **S3** (plan L1315-1364). Re-derivation at build and load. Agrees with spec L444-450.
- **S4** (plan L1365-1625). Order, precedence, permanence, CHIPID-only form for every
  no-id case including the image check's two (L1484-1486, Done-when L1583-1586). The
  spec's image check omits one of the two (R32-M1). S4 has no text variant for the
  permanent refusals (R32-M4).
- **S7** (plan L1626-1642). #4's exact id in the signed reference data; agrees.
- **A7** (plan L1132-1158). CHIPID-only trigger list includes "an uncorrectable walked
  row the boot ROM reads" with no location limit, and a test per no-id case (R32-M1).
- **A9** (plan L1179-1250). CHIPID-only form only to record a condemned outcome, a test
  per no-id case; agrees.

## 4. Table integrity vs 8ab1c67

8ab1c67 has 17 tables, a468240 has 18. Tables 1 to 16 are byte-identical (positions
shift by the inserted prose). Table 17 (§15 R30) differs in one row only, the R31-N2
rename "R17 mirror" → "plan R17-M1 mirror" (L2389), as R31-N2 asked. New table 18 (§15
R31, L2395-2409): header, separator and 13 rows (R31-M1 to M3, R31-N1 to N8, the two
R18 rulings), 2 columns throughout. No ragged rows, no table flattened. Two new prose
lines are unwrapped: L380 (104 characters) and L2392 (121 characters) (R32-N2).

## 5. New meaning beyond the rulings

- **RULE:** the R31-N6 fold adds a second displayed text for the precheck's one pick
  ("the same without 'yet'"), which no ruling made; the pick's text was fixed by 04:40Z
  (§15 L2327) (R32-M4).
- L481's wording, read literally, refuses every board with no uncorrectable walked row
  (R32-M2). A drafting error, not an intended rule, but it is the live text.
- L503-504's unscoped "only rows the boot ROM actually reads can condemn" copies the
  ruling's words, but outside the ruling's context it reaches unreadable (read-refused)
  revision rows, which the 04:55Z H0 rule condemns (R32-M5).
- Nothing else in the diff changes a rule beyond its cited finding or ruling.

## Findings

### R32-M1. The image check's no-id case for an uncorrectable walked row the boot ROM reads is missing, and §15 says the list is complete

Location: spec L379-383 (CHIPID paragraph's no-id list: "...; or a revision row the image
check cannot read"); L515-530 (image check verdict order: shows CHIPID and id, then (b),
the unknown-id refusal, (a)); L536-538 ("a revision row it cannot read leaves no id");
§15 R31-M3 row L2399 ("lists every no-id case ...; step 1 and the image check say the
same"). Against: plan §3b L364-366 ("so does a revision row the image check cannot read,
or an uncorrectable walked row the boot ROM reads there ((iii))"); S4 L1484-1486
("Image check ...: a revision row it cannot read, or an uncorrectable walked row the
boot ROM reads, leaves no id, so the board is condemned, sub-id (iii), with A7's
CHIPID-only form, before (b)"); A7 L1132-1134 (no location limit); S4 Done-when
L1583-1586 (tests both image-check cases); plan §10 R18-M2/R31-M3 row L2545.

Evidence: the plan has five no-id cases, the spec four. At the image check the spec
names only an unreadable revision row, and its verdict order starts at (b) with the id
shown, with no step for a check that produced no id. A reader of the spec would show an
id (or nothing defined) for an image-check board whose boot-ROM-read walked row became
uncorrectable after provisioning, where the plan condemns it (iii) before (b) and enters
it by CHIPID alone. The §15 row's claim of completeness is therefore wrong.

Fix: L381-382: "...; or, at the image check, a revision row it cannot read or a walked
row the boot ROM reads and would treat as uncorrectable". In the image-check order
(L519), before "First (b)": "A revision row the check cannot read, or a walked row
the boot ROM reads and would treat as uncorrectable, leaves no id: the engraver is
condemned, sub-id (iii), entered by CHIPID alone (above), before (b) [plan R18-M2]".
L536: "a revision row it cannot read, or such a walked row, leaves no id". Correct the
§15 R31-M3 row and add an R32 row.

### R32-M2. "or the boot ROM never reads an uncorrectable walked row" is vacuously true for a clean board

Location: spec L480-482 (revision-id paragraph refusal list: "or a walked row is not a
clean ECC encoding (BRP-inverted or needing correction), or the boot ROM never reads an
uncorrectable walked row"). Against: 04:55Z R18-M5 ruling ("an uncorrectable row the boot
ROM never reads ... is 'Refused: revision unknown'"); step 1 L602-603 and Failures
L668-669 ("an uncorrectable walked row the boot ROM never reads"), which are correct.

Evidence: as written the condition is "the boot ROM never reads an uncorrectable walked
row", which holds for every board that has no uncorrectable walked row at all, so the
sentence literally refuses every clean board. The other two places have the right
noun-phrase form.

Fix: L481: "or an uncorrectable walked row the boot ROM never reads".

### R32-M3. The walked-row definition is vaguer than plan §3b, and "a row the boot ROM reads" is not given or pointed to, though the R18-M5 split depends on both

Location: spec L474-476 ("A **walked row** is a row the walk reads: the walk follows
`USB_WHITE_LABEL_ADDR` to the white-label structure and the strings it reaches (plan §3b
item 5)"); L502-504, L590-591, L601-603, L658-659, L668-669 ("the boot ROM reads" /
"never reads"). Against: plan §3b item 5 L291-297 and L318-319 (walked rows: the
address row, the 16 structure rows, and the string rows of all 11 definitions "whatever
its valid bit", only when the majority `WHITE_LABEL_ADDR_VALID` is set and the address is
not 0) and L336-340 (the boot-ROM-read set: the address row under the majority
address-valid bit, structure rows whose majority valid bit is set, the string rows of
such definitions other than 0x0000 and 0xffff).

Evidence: "the strings it reaches" is most naturally the strings the boot ROM follows,
that is, of valid definitions; and "follows `USB_WHITE_LABEL_ADDR` to" leaves the
address row itself out. Under that reading no walked row is ever one the boot ROM never
reads except unused value fields, so the R18-M5 refusal shrinks, an uncorrectable
invalid-definition string is outside the walked set (neither refused nor condemned),
and V11 (a BRP-inverted address row, refused) is not a walked row. The spec cites plan
§3b item 5 but the boot-ROM-read set has no citation at all.

Fix: L474-476: "A **walked row** is a row the walk reads (plan §3b item 5): when the
majority white-label-address valid bit is set and the address is not 0, the address
row, the 16 structure rows and the string rows of all 11 string definitions, whatever
their valid bits. The rows the boot ROM itself reads are a subset (plan §3b item 5: the
address row, the structure rows whose valid bit is set and the strings of those
definitions)". §15 row.

### R32-M4 (RULE). The R31-N6 fold adds a second displayed text for the precheck's one pick, which no ruling made

Location: spec L484-486 ("The text is 'This Sitting release cannot check this board's
revision yet' for an id with no record, and the same without 'yet' for the causes no
record lifts"); §15 R31-N6 row L2405. Against: UI brainstorm ruling 2026-10-05 04:40Z
(R13-M4: one precheck outcome, one A7 id; R14-M1 and §15 R27-N3 L2327: the pick's text is
"This Sitting release cannot check this board's revision yet"); header L122-123
("Decisions are Brian's unless marked *default* ... or *pending*"); R31-N6's fix, which
offered recording the kept text or sending the choice to the UI brainstorm thread.

Evidence: the displayed text of an A7 pick is a decision the 04:40Z ruling fixed. The
fold changes it for four of the five causes without a ruling and without the
*default* mark, so the spec now carries an unruled user-facing text. It also makes the
offline computer pick a text by cause under one A7 id; plan A7 and S4 have no such
variant, and A9 records one pick, so the variant is invisible online.

Fix: either revert to the ruled text and record in the R31-N6 row "keeps 'yet' (one
pick, one text, 04:40Z)", or mark the variant *default* and send it to the UI brainstorm
thread (and, if kept, add it to plan A7/S4 text and a test).

### R32-M5. "Only rows the boot ROM actually reads can condemn" is stated without scope, and collides with the unreadable-revision-row rule for a read-refused walked row

Location: spec L503-504 ("only rows the boot ROM actually reads can condemn [plan
R18-M5]"); §15 L2409 (same); plan §3b L336 ("Only a row the boot ROM itself reads can
condemn"). Against: 04:55Z ruling ("Unreadable revision row at the precheck: condemns as
(iii)"); spec L564-565, L590, L658 (an unreadable revision row condemns); L536-538 (any
OTP row the image check cannot read is a mismatch); fixed-bit faults (L560-566), which
condemn on rows whatever the boot ROM reads; the R18-M5 ruling's own parenthetical
("an uncorrectable row the boot ROM never reads (unused string/value field)").

Evidence: walked rows are revision rows. A walked row the boot ROM never reads (an
unused value field, an invalid definition's string) that the host cannot read at all
(page 2 read-locked, which the spec itself names as a host action, L538) is "a revision
row the precheck cannot read" (condemn (iii), no id) and also a row the boot ROM never
reads (cannot condemn). Read globally, the sentence also contradicts every fixed-bit
condemnation. The ruling's context is uncorrectable ECC reads, and the plan uses the
same unscoped words.

Fix: L503-504: "only walked rows the boot ROM reads can condemn for being
uncorrectable [plan R18-M5]"; same in §15 L2409. Add one sentence settling the
read-refused case: either "a revision row the precheck cannot read at all condemns,
walked or not (04:55Z)" or send the question to the UI brainstorm thread. Plan mirror:
§3b L336 "Only a row the boot ROM itself reads can condemn as uncorrectable".

### R32-N1. "only for an id with no record, until a record arrives" reads as limiting "not provisioned"

Location: L486-488 ("The board is not condemned, and not provisioned: it gets no OTP
write, ..., so it engraves nothing; only for an id with no record, until a record
arrives"). The added "only" attaches to the whole clause, so it can read as "it engraves
nothing only for an id with no record". Fix: "...so it engraves nothing. For an id with
no record this lasts until a record arrives; for the other causes, under every release
(below) [R28-M1, R31-M2]".

### R32-N2. Two new prose lines unwrapped; preamble grammar

Location: L380 (104 characters, "a walked row (defined below) the boot ROM"); L2392 (121
characters); L2392 "the UI brainstorm ruling 2026-10-05 04:55Z R18 rulings". Fix:
rewrap both; "the UI brainstorm ruling 2026-10-05 04:55Z's R18 rulings (R18-M1 and
R18-M5)".

### R32-N3. The R30 table's "plan R17-M1 mirror" row is superseded by R18-M5 but not marked as history

Location: §15 L2389 ("a walked row the boot ROM would treat as uncorrectable counts as
unreadable, condemned (iii)"; "a white-label row the walk reads"); R31 preamble
L2391-2393 marks only the R30-M1 row. Since R18-M5 an uncorrectable walked row condemns
only if the boot ROM reads it (the R30-N3 / R31-N4 class). Fix: add to the preamble "and
the R30 table's 'plan R17-M1 mirror' row is narrowed by the R18-M5 ruling (only walked
rows the boot ROM reads condemn); it stays as history".

### R32-N4. Plan-side: the §3a row states the item-5 refusals twice and gives no precedence

Location: plan §3a row L236: "...a board refused under §3b item 5 (a white-label
structure or string on a row with a fixed bit, a walked row that is not a clean ECC
encoding, or an uncorrectable walked row the boot ROM never reads) is refused whatever
is recorded ..." and later "and a white-label structure or string landing on a row with
a fixed bit, or a walked white-label row that is not a clean ECC encoding, is 'Refused:
revision unknown'". The condemnation of an uncorrectable boot-ROM-read row is stated
between them with no "wins over" (§3b L340-342 and S4 L1446 state it). Fix (plan):
drop the second refusal clause and add "which wins over every refusal of §3b item 5
(R18-M1)" after the condemnation.

### R32-N5. Header: "winning over the pointer refusal"

Location: L119-120. The R18-M1 ruling and spec L504-506 cover the pointer or any string
landing on a row with a fixed bit (the fixed-row refusal). Fix: "winning over the
fixed-row refusal".

## Findings list

- R32-M1 image check's no-id case for an uncorrectable boot-ROM-read walked row missing (CHIPID list, verdict order, L536); §15 R31-M3 row claims completeness (L379-382, L519-537, L2399)
- R32-M2 "or the boot ROM never reads an uncorrectable walked row" is vacuously true for clean boards (L481)
- R32-M3 walked-row definition vaguer than plan §3b (address row, all 11 strings whatever valid bit); boot-ROM-read set not given or cited (L474-476, L502-504 etc.)
- R32-M4 (RULE) R31-N6 fold adds an unruled second text ("without yet") to the one precheck pick, not marked *default*, not in plan A7/S4 (L484-486, L2405)
- R32-M5 "only rows the boot ROM actually reads can condemn" unscoped; collides with the 04:55Z unreadable-revision-row rule for a read-refused never-read walked row, and with fixed-bit faults (L503-504, L2409; plan L336)
- R32-N1 "only for an id with no record" mis-attaches (L486-488)
- R32-N2 unwrapped L380, L2392; preamble grammar
- R32-N3 R30 table "plan R17-M1 mirror" row not marked as narrowed by R18-M5 (L2389, L2391-2393)
- R32-N4 plan-side: §3a row duplicates the item-5 refusals and omits the precedence (plan L236)
- R32-N5 header "pointer refusal" vs fixed-row refusal (L119-120)

Tally: 0C/0I/5M/5N
