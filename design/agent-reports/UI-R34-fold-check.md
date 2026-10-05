# UI spec fold check R34 (minor-only re-check of e1b5c65)

Scope: `git diff 45c3fe4 e1b5c65 -- design/SPEC_ui_refugium_wallet.md`, the fold of
`UI-R33-fold-check.md` (M1-M4, N1-N5). Plan checked at e1b5c65 (§3a/§3b item 5, A7, A9, S4).

## Fold completeness

| Finding | Spec text | §15 row | Verdict |
|---|---|---|---|
| R33-M1 | precedence sentence now "has a walked row the boot ROM reads that it cannot read or correct (above)"; never-read case "both causes are refusals" | yes | OK; matches step 1 and plan §3b |
| R33-M2 | no-id list includes the never-read unreadable walked row (carve-out dropped); sub-id only for a condemned outcome, "(no sub-id)" for the V18 refusal; "revision id noted (for a board with no id, by the CHIPID-only form)" | yes | OK; matches plan A7 and A9 |
| R33-M3 | image-check bullets: id only "when there is one", CHIPID-only form otherwise; "compared the CHIPID and, when there is one, the revision id" | yes | OK |
| R33-M4 | "yet" only for an id with no record when no cause no record lifts applies; without "yet" whenever one applies; both *default* | yes | OK; matches plan A7 (L1207) and S4 |
| R33-N1 | "majority" valid bit; 0x0000/0xffff definitions excluded | yes | OK; matches plan §3b (L342-345) |
| R33-N2 | image check: "a walked row the boot ROM reads and would treat as uncorrectable" | yes | OK |
| R33-N3 | clause given a verb; citations merged | yes | OK |
| R33-N4 | R32 preamble marks R30-M2 row as widened (history) | yes | OK |
| R33-N5 | "At the precheck, among walked rows..."; header "at the precheck" | yes | OK |

Plan agreement on the touched points: precedence (condemnation wins only for a walked row the
boot ROM reads), V18 CHIPID-only entry with no sub-id, image check's no-id branch (revision row
it cannot read, or a readable-by-boot-ROM uncorrectable walked row, before (b)), and the "yet"
rule all agree with the plan at e1b5c65.

## Structure

No table reflowed (diff touches only prose paragraphs, the R32 preamble, and appends the new
R33 table with header, separator and 9 two-column rows). No new prose line over 90 characters.
Nothing else changed meaning; the §15 intro "R20 to R33" and the header sentence are updated.

## Findings

None.

Tally: 0C/0I/0M/0N
