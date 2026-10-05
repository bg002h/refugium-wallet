# Plan review R21 (minor-only re-check of e1b5c65)

Scope: `git diff 45c3fe4 e1b5c65 -- design/IMPLEMENTATION_PLAN_mr_gui_v1.md design/agent-reports/PLAN-R15-revid-vectors.py`,
against `PLAN-R20.md` and the plan-side items R33-M2 and R33-M4 of `UI-R33-fold-check.md`. Python run with -B; no __pycache__ left.

## Fold check

| Item | Folded at | R20 table row | Verdict |
|---|---|---|---|
| R20-M1 | script L108 `table = (set(MASK) | RAW) - ext`; §3b L327-329 (address row walked only with the majority valid bit set and address not 0); V20 in the vector block, preamble, script, A7 and S4 Done-when | yes | OK |
| R20-M2 | §3b L388, §3a row, S4 L1536 carry "(other than a walked row the boot ROM never reads)" | yes | OK |
| R20-M3 | erratum 7 and risk 9 read "uncorrectable or unreadable walked row" | yes | OK |
| R20-M4 | H0 bench: three patterns in own pages, then the two-bit row in a further page, failed or faulted command recorded | yes | OK |
| R20-N1 | A7 Done-when "V1 to V20 and V17c" | yes | OK |
| R20-N2 | script docstring | yes | OK |
| R33-M2 (plan) | A7 text and test, A9 text, test and registry bullet | yes | OK (see R21-N1) |
| R33-M4 | A7, S4 text and Done-when, combined-cause test | yes | OK |

## Script

`python3 -B PLAN-R15-revid-vectors.py` exits 0. V1 to V19 and V17c output is unchanged (same ids, statuses and hex as the plan text: V1 9f41bc8c..., V3 88f58bb3..., V16 8e030fb1..., V17 788645c3..., etc.). V20 prints UNREADABLE (no id), as the plan's V20 line says. Docstring and the header "R16 to R20" updated.

## Layout and meaning

- No table reflowed. The §3a row changed only by "or unreadable" and the R20-M2 qualifier. The new §10 R20 table has a header, a separator and 7 rows of 2 columns; the `\|` inside backticks in the M1 row renders correctly.
- The reflows (erratum 7, risk 9, §3b paragraph, A7, A9 bullet, S4 Done-when) are wrapping only, apart from the intended edits.
- No stale "V1 to V19", no unscoped "revision row the precheck cannot read" remains (remaining "cannot read" sentences are the image check's, where any row condemns, or the H0 spec-change clause).

## Findings

### R21-N1 (Nit). A9's registry bullet and S4 still say "with the revision id noted" for every "Refused: revision unknown" board, including V18's, which has no id

Location: plan L1291-1293 (A9: "unprovisioned when the precheck refused it ("Refused: revision unknown"), with the revision id noted") and S4 L1555-1556 ("A9's registry records the board as unprovisioned with its revision id noted"). The R33-M2 plan-side fold gave V18 "no sub-id" but did not carry the spec's own R33-M2 fix ("with its revision id noted, or, for a board with no id, by the CHIPID-only form") into these two places.
Fix: add "(for V18's board, which has no id, by the CHIPID-only form)" to both.

No Critical, Important or Minor defects.

Tally: 0C/0I/0M/1N
