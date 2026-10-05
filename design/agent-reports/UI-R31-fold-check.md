# UI spec fold check R31 (re-check of draft 22, 8ab1c67)

Reviewer: independent adversarial re-check. Scope: `design/SPEC_ui_refugium_wallet.md` at
8ab1c67 (UI spec draft 22), the fold of R30 (`UI-R30-fold-check.md`), the R30-M2 ruling,
the spec mirror of plan review R17 (`PLAN-R17.md`, R17-M1 as ruled), and the UI
brainstorm rulings 2026-10-05 04:40Z (with its refinement) and 04:55Z (with its
addenda, its R16 rulings and its R30-M2 and R17-M1 rulings), diffed against 6985014.
Tables are compared with 6985014. Agreement is checked against
`design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 8ab1c67 (§3b, §3a, H0, S3, S4, S7, A7,
A9). Line numbers are the spec at 8ab1c67 unless marked "plan". The working-tree spec
is byte-identical to 8ab1c67.

## 1. Fold completeness

| Input | Spec text | §15 row | Verdict |
|---|---|---|---|
| R30-M1 byte comparison; preimage / raw reads | L439-446 ("Every comparison of revision data ... is byte equality of plan §3b's encoding"); L452-453 ("Recording refuses an id already recorded with a different preimage") | L2355 | Byte comparison OK. The record wording copies the 6985014 plan text ("carries each id's preimage ..., with those reads as provenance"), which plan R17-M2 has since replaced (R31-M1) |
| R30-M2 ruling (CHIPID-only form, only for recording a condemned outcome) | CHIPID paragraph L376-381; step 1 L572-576; image check L519-520 | L2356 | Form, mark, sub-id, "refused for provisioning" folded as ruled. Trigger set differs from plan A7/S4 (R31-M3) |
| R30-M3 #4's id only | L462-468 | L2357 | OK, matches plan §3a, H0, §3b, S3, S7 |
| R30-M4 pointer refusal permanent | L484-487; Failures L648-651 | L2358 | OK for the pointer case. The same gap reopens for the new non-clean walked-row case (R31-M2). The optional "yet" in the displayed text (L475) is not addressed (R31-N6) |
| R30-N1 verb | L469-471, L577-580 | L2359 | OK |
| R30-N2 "row with a fixed bit" | L470-471, L578-579, L645-646 | L2360 | OK; R29 R16-mirror row kept as history (preamble L2350-2351) |
| R30-N3 R29 preamble | L2330-2333 | L2361 | OK; but the new R30 preamble repeats the class (R31-N4) |
| R30-N4 header | L114-116 | L2362 | OK; the header now omits the R17 mirror instead (R31-N3) |
| R30-N5 plan-side | plan A7 L1068, S4 L1362 | L2363 | Done in the places named; one more unqualified place remains in S4 Done-when (R31-N7) |
| R17 mirror (R17-M1 ruling): walk decodes as ECC read | L487-489 | L2364 | OK; "hash still covers all 24 raw bits" not restated next to it (R31-N5) |
| R17 mirror: non-clean walked row refused at the precheck | L471-473, L580-582, L646-647 | L2364 | Folded; duration unstated (R31-M2) |
| R17 mirror: uncorrectable walked row unreadable, (iii) | L547, L573-576, L637-638 | L2364 | OK; missing from the CHIPID paragraph's no-id list (R31-M3) |
| R17 mirror: H0 confirms retail walked rows clean | L488-489, L649-651 | L2364 | OK, with plan H0's "else a spec change before S4 ships" |
| R17 mirror: vectors | Plan only (V11-V13) | n/a | OK (the spec defers vectors to §3b) |

## 2. Rule consistency across the spec

- **Revision-id inputs and encoding.** L425-437 unchanged; ECC form left to §3b.
  Consistent.
- **Preimage comparison, raw reads primary.** One statement (L439-446) plus the
  recording sentence (L452-453); image check (a) (L506-511) and the precheck's "rows
  differ" use the same words and inherit the paragraph. Consistent internally; record
  content disagrees with plan (R31-M1).
- **Recording / #4-only exception.** L446-468: two qualifying units, else #4's id only
  on Brian's typed ruling naming #4's CHIPID and the id, never by default, named in the
  reference record. Consistent with §15 L2357 and with plan §3a, H0, §3b, S3, S7.
- **Precheck order.** Step 1: fixed bits (any fault condemns, with sub-id) → complete
  sequence to image check → id → unreadable revision row or uncorrectable walked row
  (no id, (iii), CHIPID-only) → refusals (no record; known id rows differ; pointer on a
  fixed-bit row; non-clean walked row). L546-583 and Failures L636-651 agree. The
  revision-id paragraph's refusal list (L467-473) does not say that an uncorrectable
  row is excluded from "needing correction" (R31-N5).
- **Two "revision unknown" picks.** Precheck "Refused: revision unknown" and "Image
  check: revision unknown" unchanged, separate, consistent.
- **Permanent refusals.** Known id with different rows and pointer case: "under every
  release" (L482-487, L648-650). Non-clean walked row: not stated, and L479-480 ("A
  board whose id has no record can be provisioned once its revision id is recorded")
  then applies to it (R31-M2).
- **CHIPID change vs same-CHIPID OTP change.** Steps 3 and 5, Failures (L641-643), (i)
  list: no verdict vs (i). Consistent.
- **CHIPID-only form.** CHIPID paragraph (L376-381): "a condemned check that ended
  before the id was computed, or a revision row that could not be read"; step 1 adds the
  uncorrectable walked row; the image check (L519-520) adds the image-check case. The
  CHIPID paragraph's own list omits the uncorrectable walked row (R31-M3).

## 3. Plan agreement (8ab1c67)

- **§3b** (plan L234-533). Item 4 (24 raw bits), item 5 (walk via ECC read; pointer and
  non-clean refusals with the id computed and noted; uncorrectable → no id, (iii),
  CHIPID-only), majority rule, byte comparison: agree with the spec. Differs on the
  record: plan L349-358 "each record carries H0's raw reads, the primary record ...,
  and the preimage §3b derives from them ... re-derives the preimage from the record's
  raw reads ... refusing a record whose preimage or id differs (R17-M2)"; spec L440-442
  "the shipped reference record carries each id's preimage ..., with those reads as
  provenance" (R31-M1).
- **§3a** row (plan L232). Agrees on the refusal causes; like erratum 7 (plan
  L182-190) and risk 9 (plan L1848-1858) it gives a duration only for "no record" and
  "known id rows differ" (plan side of R31-M2).
- **H0** (plan L571-643). Raw reads primary; pointer and clean-row confirmations, "else
  a spec change before S4 ships"; #4-only exception. Agrees.
- **S3** (plan L1258-1306). Preimage comparison; raw reads re-derived at build and load
  (R17-M2). The spec has no counterpart and calls the reads provenance (R31-M1).
- **S4** (plan L1307-1556). Order, refusals, (iii) for uncorrectable with the
  CHIPID-only form, CHIPID-change split. Agrees, except: no permanence for the pointer
  or non-clean refusal (R31-M2); Done-when tests the CHIPID-only form only for the two
  no-id paths at the precheck (R31-M3); L1532 "a state changed between reads
  condemned" unqualified (R31-N7).
- **S7** (plan L1557-1574). #4-only exception; agrees.
- **A7** (plan L1057-1100). Check characters over CHIPID and id; CHIPID-only form "when
  no revision id exists (a revision row the precheck cannot read)" with a test; V1-V13.
  Narrower trigger than the spec (R31-M3).
- **A9** (plan L1122-1190). CHIPID-only form accepted only to record a condemned outcome,
  refused for provisioning, with a test. Agrees with spec L379-381.

## 4. Table integrity vs 6985014

6985014 has 16 tables, 8ab1c67 has 17. Tables 1 to 16 are byte-identical (positions
shift by the inserted prose only). The new table 17 (§15 R30, L2353-2364) has header,
separator and 10 rows (R30-M1 to M4, R30-N1 to N5, R17 mirror), 2 columns throughout.
No ragged rows, no table flattened. The R29 preamble was rewrapped (L2330-2333). The
new R30 preamble line L2350 is 119 characters, unwrapped (R31-N4).

## 5. New meaning beyond the rulings

- The R30-M1 fold restates the record as "preimage, with those reads as provenance".
  That is the 6985014 plan wording R17-M2 flagged as demoting the 04:55Z primary record;
  the plan has since changed it, so the spec now carries a meaning neither the ruling
  nor the current plan holds (R31-M1).
- The CHIPID-only form's trigger "a condemned check that ended before the id was
  computed" makes every fixed-bit-fault condemnation an id-less entry. That follows from
  the R29-M2 order and is within the R30-M2 ruling's "when no revision id exists", but
  the plan's A7 scopes the form to an unreadable revision row and tests nothing else
  (R31-M3).
- Nothing else in the diff changes a rule beyond its cited finding or ruling.

## Findings

### R31-M1. The spec's reference-record wording is the one plan R17-M2 retired: "preimage, with those reads as provenance"

Location: spec L439-442 ("Plan H0's raw reads, every row read and every copy, are the
primary record; the shipped reference record carries each id's preimage (plan §3b's
encoding), with those reads as provenance"); §15 L2355 (same). Against: plan §3b
L349-358 ("each record carries H0's raw reads, the primary record (UI brainstorm ruling
2026-10-05 04:55Z), and the preimage §3b derives from them, and every comparison uses
the preimage (R17-M2) ... at build and at load, re-derives the preimage from the
record's raw reads ... refusing a record whose preimage or id differs"); S3 L1286-1291
and Done-when L1300-1302; plan §10 R17-M2 row L2452; the 04:55Z ruling (raw inputs are
the PRIMARY record).

Evidence: R30-M1's fix was written against 6985014's plan text; PLAN-R17 then found that
text demoted the raw reads (R17-M2), and 8ab1c67's plan now ships the raw reads in the
record as primary, with the preimage derived from them and checked at build and load.
The spec fold took the retired wording, so the spec says the shipped record holds the
preimage with the reads as provenance, while the plan says it holds the reads as the
primary record and the preimage beside them. A reader of the spec alone would build a
record without the raw reads, which S3's load check would refuse.

Fix: L440-442: "the shipped reference record carries those raw reads, the primary
record, and each id's preimage (plan §3b's encoding) derived from them; plan S3
re-derives the preimage from the reads at build and at load and refuses a record whose
preimage or id differs (UI brainstorm ruling 2026-10-05 04:55Z) [plan R17-M2]". Update
§15 L2355 to match and add an R31 row.

### R31-M2. The non-clean walked-row refusal has no stated duration, so the spec tells such a board it can wait for a record

Location: spec L471-473 (revision-id paragraph: non-clean walked row → Refused:
revision unknown); L477 ("for an id with no record, until a record arrives"); L479-480
("A board whose id has no record can be provisioned once its revision id is recorded");
L484-487 (permanence stated for the pointer case only); Failures L646-650 ("for an id
with no record, until a record arrives; for a known id with different rows, and for the
pointer case, under every release"). Against: R17-M1 ruling (04:55Z: the precheck
"also refuses ... any walked row that is not a clean ECC encoding", unconditionally);
plan §3b item 5 L319-322; R30-M4 (the same class for the pointer case).

Evidence: the refusal does not depend on whether the id is recorded, so no release
lifts it. A non-clean board whose id has no record falls under L479-480, which is
false for it. The Failures bullet lists durations for three causes and silently omits
the fourth. Plan side, erratum 7 (L182-190), the §3a row (L232) and risk 9
(L1848-1858) give durations only for "no record" and "known id rows differ", so the
plan omits both the pointer and the non-clean case (the R30-M4 fold was spec only).

Fix: at L484-487 read "So does a board refused for its white-label pointer, or for a
walked row that is not a clean ECC encoding: no record lifts either refusal; plan H0
confirms retail units never point there and retail walked rows are clean, and a retail
unit that does not is filed as a spec change before S4 ships (UI brainstorm ruling
2026-10-05 04:55Z) [R30-M4, plan R17-M1]". In the Failures bullet L649: "for the
pointer case and a non-clean walked row, under every release". Plan mirror: erratum 7,
§3a row, S4 and risk 9 add "a board refused for its white-label pointer or a non-clean
walked row stays unprovisioned under every release". §15 row.

### R31-M3. Which paths produce the CHIPID-only form differs between the spec and plan A7/S4

Location: spec L376-378 ("When no revision id exists (a condemned check that ended
before the id was computed, or a revision row that could not be read)"); step 1
L572-576 (unreadable revision row or uncorrectable walked row → no id, CHIPID alone);
image check L519-520 (an unreadable revision row at the image check → CHIPID alone).
Against: plan A7 L1079-1082 ("When no revision id exists (a revision row the precheck
cannot read), A7 gives the CHIPID-only form"); §3b L338-341 and item 5 L322-324 (adds
the uncorrectable walked row); S4 L1365-1384 ("After the fixed bits the precheck
computes the revision id"); S4 Done-when L1512-1516 (tests the form only for an
unreadable revision row and an uncorrectable walked row at the precheck).

Evidence: the spec names four no-id paths: (1) a fixed-bit-fault condemnation, where
step 1's "Only then the revision id" means the id is never computed; (2) an unreadable
revision row at the precheck; (3) an uncorrectable walked row at the precheck; (4) an
unreadable revision row at the image check. Plan A7 names (2) only, §3b and S4 add (3),
and nothing in the plan covers (1) or (4): A7's form, A9's acceptance and S4's tests
are scoped to the precheck's unreadable rows, so a key-fault condemnation (the commonest
condemned precheck, and one that can follow seed-taking, R30-M2's evidence) has no
tested entry form unless the id happens to be computed. The spec's own CHIPID paragraph
also omits (3) from its parenthesis. The R30-M2 ruling ("when no revision id exists")
covers all four; the question is only which ones exist.

Fix: decide whether the precheck computes the id after a fixed-bit fault when every
revision row reads (the ruling allows either). If it does, drop "a condemned check that
ended before the id was computed" from L376-377 and say in step 1 "the id is computed
for a condemned board too, when every revision row reads". If it does not, plan A7
L1079-1080 reads "(a fixed-bit fault found before the id, a revision row the precheck
or the image check cannot read, or an uncorrectable walked row)", and S4 Done-when adds
a key-fault condemnation and an image-check unreadable row each giving the CHIPID-only
form. Either way, L377 lists the uncorrectable walked row. §15 row.

### R31-N1. Doubled ruling citation in step 1

Location: L574-575: "(UI brainstorm ruling 2026-10-05 04:55Z) [R17 mirror] (UI
brainstorm ruling 2026-10-05 04:55Z) [R29-M2]". Fix: "(UI brainstorm ruling 2026-10-05
04:55Z) [R29-M2, plan R17-M1]".

### R31-N2. "[R17 mirror]" collides with the spec's own R17 fold-check ids

Location: L473, L489, L574, L582, L647; §15 L2364. The spec cites UI fold-check R17
findings in the same sentences (L584 "R17-M5"; §15 L2122), so "[R17 mirror]" is
ambiguous; R30-M1's fold uses "[plan R16-M1]" for a plan finding. Fix: "[plan R17-M1]"
at each place, and name the §15 row "plan R17-M1 mirror".

### R31-N3. The header does not name the R17 mirror

Location: L114-118. The R30 sentence names the R30-M2 ruling but not the R17-M1 ruling's
new rules (the walk reads rows as the boot ROM's ECC read; a non-clean walked row is
refused; an uncorrectable one condemns), the one new rule outcome in this diff (the
R30-N4 class). Fix: add "and, from plan review R17's ruling, the walk read as the boot
ROM's ECC read, with a non-clean walked row refused and an uncorrectable one condemned".

### R31-N4. §15 R30 preamble: unwrapped, R17 ruling unnamed, superseded R28 row unmarked

Location: L2349-2351 (L2350 is 119 characters); R28 table row L2326 ("the reference
record's primary content is the raw inputs"). The preamble names only the R30-M2 ruling
although the table carries the R17 mirror row; and the R28 row's wording was replaced
by the R30-M1 fold but is not marked as history (the R29-N3 / R30-N3 class). Fix:
"Re-check R30 (`UI-R30-fold-check.md`: 0 C / 0 I / 4 M / 5 N) on draft 22, with the UI
brainstorm ruling 2026-10-05 04:55Z on R30-M2 and on plan review R17's M1
(`PLAN-R17.md`). The R29 table's 'R16 mirror' row ('plan §3b fixed row') and the R28
table's 'raw inputs as the primary record' row are superseded by R30-N2 and R30-M1;
they stay as history.", wrapped.

### R31-N5. The walk and its rows are not introduced, and two R17-M1 details are left implicit

Location: L471 (first "the walk", undefined in the spec); L471-473 and L580-582 ("a
white-label row the walk reads") vs L547, L573, L637 ("a walked row"); L487-489. (a) The
spec never says what the walk is; (b) it uses two names for one set; (c) "not a clean
ECC encoding (BRP-inverted or needing correction)" in the revision-id paragraph does
not say an uncorrectable row condemns instead (only step 1's order shows it); (d) the
R17-M1 ruling's "hash still covers all 24 raw bits" is not stated beside "The walk
decodes each walked row as the boot ROM's ECC read does", which a reader can take to
mean the id hashes decoded values. Fix: at L487-489: "The walk (following
`USB_WHITE_LABEL_ADDR` to the white-label structure and its strings, plan §3b item 5)
decodes each walked row as the boot ROM's ECC read does, while the id still hashes every
walked row's raw 24 bits; a walked row the ECC read cannot correct is unreadable (step
1)"; use "walked row" throughout.

### R31-N6. R30-M4's optional "yet" is neither changed nor recorded as kept

Location: L474-475 ("This Sitting release cannot check this board's revision yet"),
shown also to the three permanently refused causes; §15 L2358. R30-M4 asked to consider
the text for the permanent cases or say why not. Fix: record in the R30-M4 row "the
displayed text keeps 'yet' (one pick, one text, 04:40Z)" or send the text choice to the
UI brainstorm thread.

### R31-N7. Plan-side: one more unqualified "state changed between reads"

Location: plan S4 Done-when L1532 ("a state changed between reads condemned"). The
R30-N5 fold (plan L2458) qualified A7 and S4's text but not this test line. Fix (plan):
"an OTP state change on the same CHIPID between reads condemned as (i)".

### R31-N8. Pronoun "it" after the inserted CHIPID-only sentences

Location: L381 ("Every OTP write is bound to it"). After the R30-M2 insertion the
nearest antecedents are "that form" and "an id", not the CHIPID. Fix: "Every OTP write
is bound to the CHIPID".

## Findings list

- R31-M1 spec record wording ("preimage, with those reads as provenance") is the plan text R17-M2 retired; plan now ships raw reads as primary plus derived preimage, re-derived at build and load (L439-442, L2355)
- R31-M2 non-clean walked-row refusal has no duration; L479-480 tells such a board to wait; plan erratum 7, §3a, S4, risk 9 also lack permanence for pointer and non-clean (L471-487, L646-650)
- R31-M3 CHIPID-only trigger set: spec has fixed-bit fault before the id, precheck unreadable, uncorrectable walked, image-check unreadable; plan A7 only precheck unreadable (+§3b uncorrectable), S4 tests two; spec's CHIPID paragraph omits uncorrectable (L376-378, L519-520, L572-576)
- R31-N1 doubled 04:55Z citation in step 1 (L574-575)
- R31-N2 "[R17 mirror]" collides with UI R17 ids; use "[plan R17-M1]" (L473, L489, L574, L582, L647, L2364)
- R31-N3 header omits the R17 mirror (L114-118)
- R31-N4 R30 preamble unwrapped, R17 ruling unnamed, R28 "primary record" row unmarked (L2326, L2349-2351)
- R31-N5 "the walk" undefined, two names, uncorrectable exclusion and raw-24-bit hash implicit (L471-489)
- R31-N6 R30-M4's "yet" not addressed (L474-475, L2358)
- R31-N7 plan-side: S4 Done-when L1532 unqualified state change
- R31-N8 "bound to it" pronoun (L381)

Tally: 0C/0I/3M/8N
