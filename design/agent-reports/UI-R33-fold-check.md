# UI spec fold check R33 (final check of draft 22, 45c3fe4)

Reviewer: independent adversarial re-check. Scope: `design/SPEC_ui_refugium_wallet.md` at
45c3fe4 (UI spec draft 22), the fold of R32 (`UI-R32-fold-check.md`), the spec mirror of
plan review R19 (`PLAN-R19.md`, M1, M4 and N4), and the UI brainstorm ruling 2026-10-05
04:55Z's R32 rulings (R32-M4, R32-M5) and its R32-M5 follow-up, with the 04:40Z ruling
(and refinement) and the 04:55Z ruling (all addenda) as the rule base; diffed against
a468240. Agreement is checked against `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at
45c3fe4 (§3b, §3a, H0, S3, S4, S7, A7, A9). Line numbers are the spec at 45c3fe4 unless
marked "plan". The working-tree spec is byte-identical to 45c3fe4.

## 1. Fold completeness

| Input | Spec text | §15 row | Verdict |
|---|---|---|---|
| R32-M1 image-check no-id case | CHIPID paragraph L383-387; image-check order L538-541; L557-561 | L2447 | Folded. L560's "such a walked row" now points at the wrong antecedent (R33-N2). The procedure bullets L762-765 and L774 were not updated (R33-M3) |
| plan R19-M4 order | L533-547: CHIPID first, no-id (iii), (b), unknown, (a) | L2448 | OK. Matches plan S4 L1571-1585 and §3b L388-391 |
| R32-M2 vacuous clause | L493-495 | L2449 | Folded. The clause has no verb (R33-N3) |
| R32-M3 / plan R19-M1 walked rows | L482-488 | L2450 | Walked-row definition OK. The boot-read subset summary drops the 0x0000/0xffff exclusion (R33-N1) |
| R32-M4 ruling (two texts, *default*) | L496-499 | L2451 | Folded as ruled. The text to show when an unrecorded id also has a permanent cause is not stated (R33-M4) |
| R32-M5 ruling (scope to walked rows) | L518-522; step 1 L614-615, L626-627; Failures L683-684, L694-699 | L2452 | Folded. The inserted sentence moves the antecedent of the precedence sentence (R33-M1). L518 and header L123 do not limit the carve-out to the precheck (R33-N5) |
| R32-M5 follow-up | CHIPID paragraph L389-393; image check L557-561 | L2459 | Image-check scope OK. The CHIPID-only form for the V18 refusal is described inconsistently (R33-M2) |
| R32-N1 | L501-502 | L2453 | OK |
| R32-N2 | L383-399, L2438-2442 | L2454 | OK |
| R32-N3 | R31 preamble L2440-2442 | L2455 | OK. The R30-M2 row needs the same marking (R33-N4) |
| R32-N4 (plan) | plan §3a L237 | L2456 | OK. The duplicate is gone, and "wins over every §3b item 5 refusal" is present |
| R32-N5 | header L119-120 | L2457 | OK |
| plan R19-N4 | step 1 L587-588 ("an unreadable revision row, or a walked row ...") | L2458 | OK |

## 2. Rule consistency across the spec

- **Revision-id rules.** The inputs, the encoding pointer, raw reads as the primary record,
  recording, the two-unit rule per id and the #4-only exception are unchanged and
  consistent.
- **Walked-row definition and boot-read subset.** There is one definition (L482-488),
  and it matches plan §3b item 5. The subset is given by pointer, and its parenthetical
  is incomplete (R33-N1).
- **Permanent refusals and their two texts.** The causes match in the revision-id
  paragraph, step 1 and Failures. The text rule does not cover a board with both an
  unrecorded id and a permanent cause (R33-M4).
- **Condemnation precedence.** Step 1 (L619-621) and Failures (L685) are correct. The
  revision-id paragraph's precedence sentence (L522-524) now refers to the never-read
  row (R33-M1).
- **CHIPID-only form uses.** These are the condemned outcome, the V18 refusal recorded as
  unprovisioned, and refusal for provisioning. All three are stated in L388-393. The
  trigger list, the sub-id and the "revision id noted" sentence disagree with them
  (R33-M2).
- **Image-check order.** CHIPID first, then the no-id condemnation, then (b), then
  unknown, then (a), at L533-547. The procedure bullets L762-765 and L774 still describe
  the check without the no-id case (R33-M3).
- **Carve-out at the precheck only.** L557-559 states it. L518 and the header do not
  (R33-N5).
- **CHIPID change vs a same-CHIPID OTP change.** Unchanged and consistent.

## 3. Plan agreement (45c3fe4)

- **§3b** (plan L239-405). The walked set, the boot-read set (the R19-M1 table), V13 to
  V19, the precheck-only carve-out and the no-id list all agree in substance. On the V18
  case, the plan has "with no sub-id" (A7 L1212-1213), and the spec has no equivalent
  (R33-M2).
- **§3a row** (plan L237). Agrees: one refusal list, and condemnation wins over every
  item-5 refusal.
- **H0** (plan L677-767). Agrees: a retail unit reads every row, retail walked rows are
  clean, the two-unit rule applies per id, and the #4 exception.
- **S3.** Re-derivation at build and at load. Agrees.
- **S4** (plan L1505-1690). The order, precedence and texts agree. S4 has the same
  "yet" gap: L1534-1536, Done-when L1675-1676 (R33-M4).
- **S7** (plan L1723-1739). #4's exact id must be in the signed reference data. Agrees.
- **A7** (plan L1185-1235). One id with two texts, the CHIPID-only form, and the V18 case
  with no sub-id. The spec lacks "no sub-id" (R33-M2).
- **A9** (plan L1258-1330). The form is accepted for a condemned outcome and for the V18
  refusal (as unprovisioned), and refused for provisioning. Agrees.

## 4. Table integrity vs a468240

a468240 has 18 tables, and 45c3fe4 has 19. Tables 1 to 17 are byte-identical; only their
positions shift. Table 18 (§15 R31) differs in one cell: the R31-M3 row is relabelled
"R31-M3 no-id cases (history; corrected by R32-M1)", as R32-M1 asked. The new table 19
(§15 R32, L2445-2459) has a header, a separator and 13 rows (R32-M1 to M5, R32-N1 to N5,
plan R19-M4, plan R19-N4 and the R32-M5 follow-up), with 2 columns throughout. No table
is ragged or flattened. No new prose line is over 89 characters.

## 5. New meaning beyond the rulings

- **No RULE finding.** Every new rule traces to the R32 rulings, the follow-up or plan
  R19-M1/M4.
- **R33-M1.** Read literally, the live text condemns a never-read uncorrectable walked
  row when the board's pointer also lands on a fixed-bit row. That contradicts the R18-M5
  ruling. It is a drafting error, not an intended rule, the same class as R32-M2.

## Findings

### R33-M1. The R32-M5 insertion moves the antecedent of the precedence sentence: "such an uncorrectable walked row" now refers to a row the boot ROM never reads

Location: spec L515-524.

The text reads, in order:

1. "A walked row the boot ROM reads and that its ECC read cannot correct ... condemns".
2. Then the new sentence: "Among walked rows, only those the boot ROM actually reads can
   condemn: an unreadable or uncorrectable walked row the boot ROM never reads is Refused:
   revision unknown, permanently; ...".
3. Then: "When a board both lands its pointer or a string on a row with a fixed bit and
   has such an uncorrectable walked row, condemnation wins".

Against: the R18-M1 and R18-M5 rulings (04:55Z). Also against step 1 L619-621 and plan
§3b L353-356, where condemnation wins only for a walked row the boot ROM reads (or an
unreadable revision row).

Evidence: before draft 22's R32 fold, "such" followed sentence 1 directly. Now its
nearest antecedent is the never-read row. Read that way, the sentence condemns a board
whose never-read walked row is uncorrectable and whose pointer lands on a fixed-bit row.
Both of that board's causes are permanent refusals.

Fix: L523 should read "and has a walked row the boot ROM reads that it cannot read or
correct (above), condemnation wins". Alternatively, move the precedence sentence to
follow sentence 1. Add a §15 row.

### R33-M2. The V18 case (an unreadable walked row the boot ROM never reads: refused, no id) is described inconsistently: the no-id list excludes it, the form carries a sub-id, and "revision id noted" assumes an id

Location:

- CHIPID paragraph L383-393. The list begins "When no revision id exists (...; a revision
  row the precheck cannot read, other than a walked row the boot ROM never reads; ...)
  the offline computer shows the CHIPID alone, with ... an explicit 'no revision id' mark
  and the sub-id". Two sentences later: "That form records only two outcomes: ...; and
  the permanent precheck refusal for an unreadable walked row the boot ROM never reads".
- Revision-id paragraph L503: "The online app records it unprovisioned with its revision
  id noted".
- Step 1 L626-629 and Failures L694-699 do not point to the form.

Against:

- the R32-M5 follow-up (04:55Z): the CHIPID-only form records that refusal, unprovisioned;
- plan A7 L1208-1214: the trigger list does not carve the case out, and the refusal is
  recorded "with no sub-id";
- plan §3b L360-364: no id can be computed, since that row has no raw value.

Evidence:

- The V18 board has no revision id, but the list that opens "When no revision id exists"
  excludes it. The offline computer is told to show the form only for the listed cases,
  while the next sentence says the form records V18.
- The form is defined as carrying "the sub-id". A refusal has no sub-id, and the plan says
  so.
- L503 applies to every cause of the refusal, so it tells the app to note a revision id
  for a board that has none.

Fix:

- L383-387: drop "other than a walked row the boot ROM never reads" from the list.
- L388: "... an explicit 'no revision id' mark and, for a condemned outcome, the sub-id".
- L390-391: "... the permanent precheck refusal for an unreadable walked row the boot ROM
  never reads (no sub-id), which the online app records as unprovisioned".
- L503: "with its revision id noted (for a board with no id, by the CHIPID-only form,
  above)".
- Add a §15 row.

### R33-M3. The image check's procedure bullets were not updated for plan R19-M4 / R32-M1: they still have the check show and the user compare a revision id unconditionally

Location: spec L762-765 ("The check first shows the CHIPID and the revision id it computes
from what it reads, with their check characters, and the user compares both with the check
sheet before any automatic verdict") and L774 ("After the user has compared the CHIPID and
the revision id, it reads the fixed rows ...").

Against: spec L533-541 ("and the revision id it computes ... when there is one"; CHIPID
first, then the no-id condemnation before (b)); plan S4 L1571-1578; plan §3b L388-391.

Evidence: the bullets are the step-by-step description of the image check, and they have
no no-id branch. The procedure gives a board with an unreadable revision row, or an
uncorrectable walked row the boot ROM reads, a "revision id" to compare. In the verdict
paragraph that board is condemned before any id comparison, and its check characters
cover the CHIPID alone.

Fix:

- L763: "first shows the CHIPID, and the revision id it computes from what it reads when
  there is one, with their check characters (the CHIPID-only form when there is none:
  condemned, (iii), above), and the user compares them ...".
- L774: "After the user has compared the CHIPID and, when there is one, the revision id
  ...".
- Add a §15 row.

### R33-M4. The text rule does not say which text a board shows when its id has no record and a permanent cause also applies

Location: spec L496-499: "'... revision yet' for an id with no record, and the same
without 'yet' for the causes no record lifts". The plan mirrors this at A7 L1196-1199,
S4 L1534-1536, and the A7 and S4 Done-when tests (L1232, L1675-1676).

Against: the R32-M4 ruling (04:55Z: "yet" only for an id with no record, no "yet" for the
permanent causes). Also against spec L500-502 and L507-514, and plan S4 L1537 ("Only an id
with no record (and no §3b item 5 refusal) becomes a recorded entry").

Evidence:

- A board can have an unrecorded id and also a non-clean walked row, a pointer on a
  fixed-bit row, or a never-read uncorrectable walked row. Each of these causes has an id,
  so the board matches both texts.
- Showing "yet" tells the user a later release may lift a refusal that no release lifts,
  which is the misreading the two texts exist to prevent.
- The A7 test ("yet" only for an id with no record) does not pin the case either.

Fix: L497-498: "for an id with no record when no cause that no record lifts applies, and
the same without 'yet' whenever such a cause applies". The texts are *default*, so this
choice is the author's. Plan mirror in A7, S4 and the A7 and S4 Done-when tests, with a
combined-cause test. Add a §15 row.

### R33-N1. The boot-read subset parenthetical is incomplete

Location: L485-488 and the §15 R32-M3 row (L2450): "the address row, the structure rows
whose valid bit is set, and the string rows of those definitions up to each field's
buffer cap; a Unicode definition at index 8 to 15 is read into none". Plan §3b L340-343
also excludes a definition whose ECC-read value is 0x0000 or 0xffff, and it qualifies each
valid bit as a majority. The spec defers to the plan, but as written the parenthetical
reads as the set, and it is wider than the plan's.

Fix: "... the string rows of those definitions (other than a definition reading 0x0000 or
0xffff) up to each field's buffer cap; ...", with "majority" before "valid bit".

### R33-N2. L560's "such a walked row" now refers to the never-read walked row

Location: L557-561: "... walked rows the boot ROM never reads included: the walked-row
carve-out applies at the precheck only (...) [R32-M5] (a revision row it cannot read, or
such a walked row, leaves no id, ...)". The follow-up insertion placed "walked rows the
boot ROM never reads" before "such". The intended referent (R32-M1) is a walked row the
boot ROM reads and would treat as uncorrectable.

Fix: "(a revision row it cannot read, or a walked row the boot ROM reads and would treat
as uncorrectable, leaves no id, ...)".

### R33-N3. The refusal list's last clause has no verb, and its citations are split

Location: L493-495: "..., or a walked row is not a clean ECC encoding (...), or an
unreadable or uncorrectable walked row the boot ROM never reads (UI brainstorm ruling
2026-10-05 04:55Z) [R32-M2] [plan R17-M1, plan R18-M5], the precheck's one outcome is
...". Each other item in this "If ..." list is a clause.

Fix: "or the board has an unreadable or uncorrectable walked row the boot ROM never reads
(...) [R32-M2, plan R17-M1, plan R18-M5]".

### R33-N4. The §15 R30-M2 row says the CHIPID-only form "only records a condemned outcome" and is not marked as widened by the follow-up

Location: §15 L2407. The R32 preamble (L2441-2443) marks only the R31 table's R18-M5 row as
history. This is the R30-N3 / R32-N3 class.

Fix: add to the R32 preamble: "and the R30-M2 row's 'only records a condemned outcome' is
widened by the R32-M5 follow-up (the V18 refusal, recorded unprovisioned); it stays as
history".

### R33-N5. The carve-out sentence and the header are not limited to the precheck

Location: L518-519 ("Among walked rows, only those the boot ROM actually reads can
condemn") and header L123 ("only walked rows the boot ROM reads can condemn"). The
follow-up limits the carve-out to the precheck, and L557-559 says so. Read alone, L518
contradicts L557-559 at the image check.

Fix: L518: "At the precheck, among walked rows, only those ..."; L123: "only walked rows
the boot ROM reads can condemn at the precheck".

## Findings list

- R33-M1: "such an uncorrectable walked row" in the precedence sentence now refers to the
  never-read row. Read literally, the text condemns a board whose two causes are both
  permanent refusals (L515-524).
- R33-M2: the V18 refusal (no id) is inconsistent across the spec:
  - the no-id list excludes it while the form records it;
  - the form carries a sub-id, where plan A7 has none;
  - L503 says "revision id noted" for a board with no id.

  (L383-393, L503)
- R33-M3: the image check's procedure bullets still show and compare a revision id
  unconditionally, with no no-id branch (L762-765, L774).
- R33-M4: the text rule does not say which text a board with an unrecorded id and a
  permanent cause shows ("yet" vs no "yet"). The plan mirrors the gap in A7 and S4
  (L496-499).
- R33-N1: the boot-read subset parenthetical omits the 0x0000/0xffff exclusion and
  "majority" (L485-488, L2450).
- R33-N2: L560's "such a walked row" now refers to the never-read row.
- R33-N3: the refusal list's last clause has no verb, and its citations are split
  (L493-495).
- R33-N4: the §15 R30-M2 row is not marked as widened by the follow-up (L2407,
  L2441-2443).
- R33-N5: the carve-out sentence and the header are not limited to the precheck (L518,
  L123).

Tally: 0C/0I/4M/5N
