R15: 0 Critical / 0 Important / 2 Minor / 2 Nit

# R15 fold check: SPEC_ui_refugium_wallet.md draft 16 (10dec00)

Lnn = line of the spec at 10dec00. Read: diff 6939050..10dec00, R14-A, R14-B, and L275-286, L380-400, L440-485, rows 6 and 7 of the step table, §10.1, §14 items 5 and 8.

## Answer

All R14 Minors and Nits are folded. No dead end, loop, false fact or missing input was introduced. The fold changes wording and adds one new term, "condemned". It is used in step 7, §4.4 and §10.1, but older "retire" lines were not reconciled with it. Two Minors and two Nits remain, all small.

## Disposition of R14 findings

| Finding | Verdict | Where |
|---|---|---|
| B-M1 interrupted-install test too narrow | FIXED | L453-457: every sector matches pinned, listed earlier fork, official, or erased. Mixed old/new flash is now benign. |
| B-M2 mismatch gap, stealth case | FIXED, with a residual | Row 7: full typed plate, count differing characters, exactly one is a misengraving, more than one condemns. No gap. Residual R15-M2. |
| B-M3 retired engraver keeps engraving | FIXED, with a residual | L393-397 adds "condemned" (never use again, destroy flash chip) for rogue key, OTP mismatch, substituted plate. Residual R15-M1. |
| B-M4 step 6 failure row custody | FIXED | Row 6: "keep it with the set's public plates, never where an ms1 plate is kept". Matches the tick and L278. |
| B-N1 earlier-hash list unspecified | FIXED | L457-458: each Sitting release carries the list under its signature. §14 tracking line not added; optional. |
| B-N2 §10.1 lags | FIXED | L1457-1460 states the limits and that a surviving mismatch condemns. |
| B-N3 countable groups | FIXED | §14 item 8 asks for numbered, countable groups. |
| B-N4 holders' seeds | FIXED | Row 7 "including holders' seeds engraved or checked under the same Sitting release". |
| A-N1 tooling naming | FIXED | §14 item 5 names the rehearsal script and its `--sh2-verify-valid` mode. |

## New findings

### Minor

- R15-M1. "Condemned" is not carried through the older retire lines. Where: L283 ("one that ever failed an OTP check is destroyed ... The kit notes and the 'Retired' text say so"); L383, L386, L466 ("retire the engraver"). Problem: L283 omits the rogue-key and substituted-plate cases that L395 condemns. L383 (key row reads back wrong) and L386 (unintended flag bit) say "retire" and are OTP mismatches by L395, so the reader gets two outcomes for one case. Condemned text also gives no pointer to buy a replacement, which the Retired text does. Fix: at L283 say "one that is condemned (§4.4)". At L383, L386 and L466 say "retire (condemned)" or "condemn". Add the replacement pointer to the condemned text.
- R15-M2. A single differing character is called a misengraving with no reason given. Where: row 7. Problem: the closing sitting typed the whole plate and passed, so one differing character after a full typing is odd. It could be a typing slip in the spot-check or a bad image altering one character. The user re-engraves on the same unit once, then condemns on a second. That bounds the loop, so this is not Important. Fix: on exactly one differing character, say it is re-engraved on the same engraver only once, and say that the closing-run result for that plate is re-checked.

### Nit

- R15-N1. Row 7 reads "More than one, or a second misengraving". Say "a second misengraving on the same engraver" to match the earlier clause.
- R15-N2. §14 item 5 or the Sitting-image item could name the signed earlier-hash list (B-N1 residual), so the fork tracks it.
