R14-B: 0 Critical / 0 Important / 4 Minor / 4 Nit

# R14 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 15 (6939050)

- "Lnn" is a line of the spec at 6939050 (1632 lines). Diff read: 294f8f9..6939050.
- Read this round: the full diff; §4.4 L237-300, L385-475; §4.6.2 L640-670; §4.6.5 L1025-1070; step table L1317-1322; §8.1 L1326-1358; §8.2 L1360-1390; §9 L1392-1412; §10.1 L1435-1460; §14 items 5 and 8.
- Not read in source this round (inferred): engraver ground truth and the mr1 spec. How `picotool load` lays down an image (sector by sector, overwriting as it goes) and whether mr's closing run corrects a damaged character are (inferred).
- D1-D17 respected.

## Answer

- Draft 15 fixes both R13 Importants in substance. A routine update and an interrupted fresh install no longer send the user into "every seed is exposed". A spot-check mismatch no longer re-engraves on a bad engraver. Every R13 Minor and Nit from both lenses has text, except the step 6 failure row (R13-M5), which still says "keep it with your plates".
- No Critical or Important. Four Minors:
  - The interrupted-install case is defined too narrowly. The usual interrupted install, a new image over an earlier one, leaves a mix of both and still reads as "unknown".
  - The spot-check mismatch rule leaves a gap between "one character off" and "several groups off". A bad image that alters only a few characters lands in the "misengraving" branch.
  - After a substituted string, the engraver is "retired". "Retired" still lets it engrave public plates, so the remake may run on the same bad unit.
  - R13-M5 carried over: the step 6 failure row.
- No new dead-end or loop otherwise. The added weight is proportionate.

## Part 1. Disposition

### R13-B

| R13-B id | Verdict | Notes |
|---|---|---|
| I1 unknown image over-reaches | HELD, with a residual | L446-450 adds an earlier listed fork release and an interrupted install as benign. Residual: the interrupted-install test is too narrow (R14-M1). The release's list of earlier hashes is not named in §4.6.2 or §14 (R14-N1). The suggestion that an image signed by neither key cannot have run was not adopted; that is acceptable. |
| I2 spot-check mismatch | HELD, with a residual | L1322: re-read, further groups, two outcomes; step 8 stays closed (L1343). Residuals: middle cases have no mapping, and the stealthy case maps to "misengraving" (R14-M2). "Retire" lets the unit keep engraving public plates (R14-M3). No one-line §10.1 entry (R14-N2). |
| M1 sealing before the spot-check | HELD | L1322. §4.6.5 L1066-1067 only compares lines "before sealing any bag", which does not conflict. |
| M2 rogue-key row | HELD | L459-466. Exposure is set by the key alone; the question decides only whether the image is suspect. Clear. |
| M3 ms1 check reads the QR | HELD | L295-300, L1449-1451. |
| M4 spot-check limits | HELD in §4.4 | L297-300. §10.1 L1448 still reads as full coverage (R14-N2). The Advanced full-typing option was not taken; optional. |
| M5 "kept with the plates" | PARTLY HELD | Tick fixed (L1321, "away from the ms1 plates"). The failure row in the same cell still says "keep it with your plates" (R14-M4). |
| N1 stale "only" | HELD | L1028-1029. |
| N2 spot-check positions | HELD in step 7 | L1322 names "group 7, characters 1 to 4". §14 item 8 does not ask the fork layout for a countable grouping (R14-N3). |
| N3 report channel | HELD | L465-466. |
| N4 §10.1 custody line, run-on | HELD | L1453-1456, paragraph split. |

### R13-A

| R13-A id | Verdict | Notes |
|---|---|---|
| N1 tooling rejects KEY_INVALID 0xC | HELD | §14 item 5. |

### Regressions introduced by draft 15

None found beyond the residuals above.

## Part 2. New findings

### Critical

None.

### Important

None.

### Minor

#### R14-M1. The interrupted-install test misses the usual interruption

- **Where:** L446-452 ("flash holding only sectors of the pinned image and erased sectors is an interrupted install"; "Then the user installs the pinned image ... and checks again").
- **Problem:**
  - The install that gets interrupted is most often this very reinstall. It writes the pinned image over an earlier fork release, or over an official release. If it stops halfway, flash holds pinned sectors followed by old-image sectors (inferred: `picotool load` erases and writes as it goes). That is neither "pinned plus erased" nor any listed image.
  - So the check calls it "unknown" and sends the user to the rogue-key path: every seed since provisioning exposed, move if funded. That is the false alarm R13-I1 was about, at the same routine update.
- **Fix:** define the case by sectors: "every sector matches the pinned image, a listed earlier fork release, an official release, or is erased: an interrupted install; install again." Keep "unknown" for any sector that matches none.

#### R14-M2. The spot-check mismatch rule has a gap, and the stealthy case maps to "misengraving"

- **Where:** L1322 ("One character off is a misengraving ... Several groups off means a substituted string"); L297-300 (the spot-check rarely catches a few altered characters).
- **Problem:**
  - Two characters in one group, or one character in each of two groups, map to neither branch. "Further groups" gives no count. The user has no next action.
  - The closing sitting typed every public plate in full and passed. So a character that still differs after a re-read is unexpected on an honest unit (unless mr's closing run corrects it, inferred). A bad image that alters a few scattered characters is the case the spot-check rarely catches. When it does catch one, it shows as "one character off" and is re-engraved on the same unit.
- **Fix:** on any mismatch that survives the re-read, ask the user to type that whole plate. It is public and the app minted it, so this needs no new input and gives an exact count. One differing character, with a reason the closing run accepted it: re-engrave. Any other count: the "substituted string" branch.

#### R14-M3. After a substituted string, the retired engraver may still engrave public plates

- **Where:** L1322 ("retire the engraver ... and remake every seed of the set"); L390-391 ("Retired means: 'This SeedHammer may still engrave public plates'"); L283 (only a unit that failed an OTP check is destroyed on disposal); L393-396 (a payload cycle needs no image check while the unit stayed in custody).
- **Problem:**
  - A substituted string means this unit's firmware, or the image that re-keyed it, is bad. The "Retired" text tells the user it may still engrave public plates.
  - The remake makes a new card and new mk1 plates. A user who uses the retired unit for them, as the text allows, has them swapped again. The spot-check may catch it again, so the user loops without being told why.
  - Nothing says this unit is destroyed on disposal; that rule names only an OTP failure.
- **Fix:** in the step 7 row: "Never use this SeedHammer again, for any plate. Destroy its flash chip when you dispose of it, as for a failed OTP check." Give the rogue-key retirement (L459) the same wording, or narrow "Retired" at L390 to the cases where the firmware is known good.

#### R14-M4. The step 6 failure row still says "keep it with your plates" (R13-M5 carried over)

- **Where:** L1321, failure row "region overwrite failed (... keep it with your plates, since its flash reveals the set)"; the tick in the same cell now says "away from the ms1 plates"; L275-276.
- **Problem:** the row and the tick in one cell give opposite custody advice. A user who keeps their ms1 plate with their public plates follows the row and breaks the custody rule.
- **Fix:** "keep it in your custody, with the set's public plates and never where an ms1 plate is kept".

### Nit

- **R14-N1. The release's list of earlier fork hashes is not specified.** L448 relies on "an earlier fork release whose hash the current Sitting release lists". §4.6.2 (L656-664) and §14 do not say a release carries that list, signed. Add one line to §4.6.2, and to the item that tracks the Sitting image.
- **R14-N2. §10.1 lags §4.4 on the spot-check.** L1447-1448 still says the spot-check "is what catches a swapped public plate", with no limit, and has no line on what a mismatch means. Add: "it catches a substituted string, not reliably a few altered characters or a wrong QR; a confirmed substitution retires the engraver and remakes the set's seeds (§8, step 7)."
- **R14-N3. §14 item 8 does not ask for countable groups.** Step 7 now names positions as "group 7, characters 1 to 4, in the plate's printed grouping" (L1322). The fork's plate layout (§14 item 8) should print the data part in fixed groups that a user can count on steel. Otherwise "group 7" is a guess on a long line.
- **R14-N4. "Remake every seed of the set" is unclear for holders.** L1322. A holder who engraved on their own SeedHammer never typed into this unit, but may have used the same Sitting release. Say which: "every seed typed into this SeedHammer; and, since the image may be bad, every seed made in a sitting with this release".
