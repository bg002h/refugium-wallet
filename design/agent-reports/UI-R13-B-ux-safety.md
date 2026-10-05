R13-B: 0 Critical / 2 Important / 5 Minor / 4 Nit

# R13 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 14 (294f8f9)

- "Lnn" is a line of the spec at 294f8f9 (1612 lines). Diff read: 22ee0cd..294f8f9.
- Read this round: the full diff; §4.4 L235-545; §4.6.2 L640-660; §4.6.3 L821-870; §4.6.5 L1011-1072; step table L1296-1314; §8.1 L1315-1348; §8.2 L1349-1380; §9 L1381-1402; §10.1 L1405-1445; §14 item 8.
- Not read in source this round (inferred): engraver ground truth and the mr1 spec. I rely on R12-A's reading of the OTP facts. Whether a Coldcard Q takes a Standard SeedQR as a temporary seed, whether mr's closing run silently corrects a misread character, and the card string length are (inferred).
- D1-D17 respected.

## Answer

- Draft 14 fixes R12-B I1 and I2 in substance, and every R12 Minor and Nit from both lenses has text. The plate spot-check is the right size: a minute per plate, nothing secret, outside the image.
- Two Importants, both in the new text:
  - The new "unknown image" clause (L443-445) sends a routine case into the rogue-key path. After a Sitting update, the engraver still holds the previous fork image, which is "neither the pinned fork image nor an official release". So does a pinned image whose install was interrupted. The user who answers "No" is told to treat every seed since provisioning as exposed and to move funded coins.
  - A spot-check mismatch maps to "re-engrave plate X" (L1311). A confirmed mismatch means the engraver's firmware is bad, and §4.4 says that firmware saw and may keep every seed. Re-engraving keeps those seeds. A single misread character also triggers the suspicion, with no re-read step.
- The Minors: sealed bags hold the plates the spot-check needs; the rogue-key row says "decides by itself" but still asks; the Advanced ms1 check reads the QR, not the ms1 string, and Guided's ms1 residual is not stated; the spot-check's limits are not stated; "kept with the plates" conflicts with the new custody rule.

## Part 1. Disposition

### R12-B

| R12-B id | Verdict | Notes |
|---|---|---|
| I1 closing sitting named as a defence | HELD | L291-296 and L1436-1438 now say the closing sitting does not catch a bad image. Spot-check in step 7 (L1311), gating step 8 (L1332). Residuals: R13-I2, R13-M1, R13-M3, R13-M4. |
| I2 "No" means safe after a rogue key | HELD | L465-473; §10.1 L1438-1439. Residuals: the new unknown-image clause over-reaches (R13-I1); the row's own logic is muddled (R13-M2). |
| M1 CHIPID row, dead-end branches | HELD | L304-307 (stop at plan entry), L443-445 (row now against the check sheet), L427-433 (refused twice: do not mint, remake), L1430-1431 (§10.1). |
| M2 wipe tick cannot be ticked | HELD | Two ticks (L1310), §8.1 L1328-1329. New conflict with the custody rule (R13-M5). |
| M3 later releases self-attest | HELD | L273-274, L650-654: read-only mount, corrupted-download only, custody release checked as the first. |
| M4 holder's code printed, order | HELD | L268-271. |
| M5 third state | HELD | Step 3 row L1307, §8.1 L1333-1334, cost card L271-273; matches §4.6.3 item 2. |
| N1 one-check merge order | HELD | L349-353. |
| N2 stale D14 text | HELD | L823. |
| N3 tick wording | HELD | L1310. |
| N4 "opening" in §8.1 | HELD | L1323-1324. |
| N5 §14 item 8 | HELD | L1576-1578, L1591. |
| N6 "kept like an ms1 plate" | HELD in §4.4 | L275-276. §10.1 L1435 drops "never where one of the set's ms1 plates is kept" (R13-N4). |
| N7 wording points | HELD | L440, L808-809. |

### R12-A

| R12-A id | Verdict | Notes |
|---|---|---|
| M1 `KEY_INVALID` over-claim | HELD | L289-291. |
| M2 interrupted slot-1 run | HELD | L343-344; the precheck already allows "holds the fork's" (L331). |
| N1 fork CHIPID read, tense | HELD | L302-303, marked inferred. |
| N2 "any other board" | HELD | L258. |
| N3 page locks stricter than runbook | HELD | L333-335. |

### Regressions introduced by draft 14

1. L443-445: "unknown" image treated as a rogue key catches a previous fork release and an interrupted install (R13-I1).
2. L1311: the spot-check mismatch action re-engraves on a firmware the text has just called bad (R13-I2).
3. L1310 vs L275-276: "kept with the plates" vs "never where one of the set's ms1 plates is kept" (R13-M5).
4. L1018 still calls the closing sitting "the only typed read-back of a public plate" (R13-N1).

## Part 2. New findings

### Critical

None.

### Important

#### R13-I1. The "unknown image" clause turns a routine Sitting update or an interrupted install into "every seed since provisioning is exposed"

- **Where:** L440-445 (flash row: "No" is safe "unless the image found is unknown (neither the pinned fork image nor an official release), which is treated as a rogue key below"); L465-471 (rogue key, "No": treat every seed since provisioning as exposed, move if funded); L247-250 and L646-654 (a fork update ships as a new Sitting release that pins a new image); L443 ("installs the pinned image ... and checks again").
- **Problem:**
  - **A previous fork release is "unknown".** After a Sitting update, the engraver still holds the fork image the old release pinned. The new release pins a different hash. The first image check under the new release finds an image that is neither pinned nor official. The custody rule's own check (a later release checks the engraver before disposal, L272-274) hits this every time.
  - **An interrupted install is "unknown".** L443 has the user reinstall the pinned image after a benign mismatch. A pulled cable or power loss leaves a partial image, which also matches neither.
  - **The cost is the heaviest the spec has.** The user who truthfully answers "No" is told the Sitting image is suspect, every seed since provisioning is exposed, and funded coins must move. For a once-a-decade user, at a routine update, that is a false alarm that also teaches them to ignore the alarm.
  - **The rule over-reaches when the OTP check passes.** With slots 0 and 1 the only valid keys, an image signed by neither cannot boot, so it never saw a seed (inferred from the secure-boot facts R12-A checked). A bad image would also simply report a pass rather than show it.
- **Fix:**
  - Each Sitting release pins the hashes of every earlier fork release (from the fork owner's signed list). The check names one as "an earlier Refugium fork release": benign; install the pinned image.
  - Flash whose every sector is either the pinned image's or erased is "an interrupted install": benign; install again.
  - Keep the rogue-key path for OTP evidence (a key in slot 2 or 3, a valid bit out of state), and for an image signed by the fork key that no release lists. An unsigned image with a clean OTP check: install the pinned image, check again, and report the release; no exposure.

#### R13-I2. A spot-check mismatch re-engraves on a firmware the spec says may hold every seed, and a misread character triggers it

- **Where:** step 7 row L1311 ("a mismatch maps to 're-engrave plate X' and makes the Sitting image suspect"); §4.4 L284-289 (a bad image's firmware "can keep every seed typed into it in its flash"); §8.1 L1332.
- **Problem:**
  - **What a confirmed mismatch means.** The closing sitting typed every public plate in full and passed (L1015-1019). If the plate still differs from what the online app minted, the only consistent cause is a bad Sitting image or a re-keyed engraver. §4.4 says that firmware saw every seed typed in step 3 and can keep them.
  - **The action does not follow.** "Re-engrave plate X" uses the same engraver and, until the user acts on "suspect", the same image. It keeps seeds that bad code held. Step 8 then opens once the new plate passes, and the set goes live on them.
  - **A typo looks the same.** The user types 8 characters from steel. One misread character produces a mismatch. With no re-read step, it sends the user to "get the Sitting image again" for nothing. If mr's closing run corrects a damaged character (inferred), an honest engraving defect also reaches here.
- **Fix:**
  - On a mismatch, ask the user to re-read that group, then ask for 4 more groups from the same plate.
  - One character off, rest matching: "This character may be damaged or misread: re-engrave plate X."
  - Several groups off: "This plate is not what Refugium minted. The engraver or the Sitting image is bad. Retire this SeedHammer under the custody rule, get the Sitting image again by another route (§4.6.2), and remake every seed typed into it. The set is not yet funded." Step 8 stays closed.
  - Say the same in one line in §10.1.

### Minor

#### R13-M1. Sealed bags hold the plates the spot-check needs, and the spec seals them first

- **Where:** §9 L1387-1389 (the bag holds the card and the kit's mk1 plates); step 7 L1311 ("A sealed kit is sealed only after its runs pass"; spot-check "after the closing sitting"); §4.6.5 L1053-1054 ("before sealing any bag").
- **Problem:** the user is told to seal after the runs pass, in the closing sitting. The spot-check comes afterwards, back online, and gates step 8. It needs characters from the card and mk1 plates inside each sealed bag. The user must open a tamper-evident bag, which leaves the trace §9 relies on, and find a new bag.
- **Fix:** "A sealed kit is sealed only after its runs pass and its plates pass the spot-check." Put the spot-check before sealing in the guide's order, and in §4.6.5's kit-sheet line.

#### R13-M2. The rogue-key row says it "decides by itself", then asks, and "Yes" gets the narrower scope

- **Where:** L465-473.
- **Problem:**
  - The bold text says the key decides by itself, but the row still asks the custody question.
  - "Yes" exposes seeds from the last passing check. "No" exposes seeds since provisioning. "Yes" does not rule out a bad image; the earlier passing checks count only if that image was honest. So "Yes" gets the weaker answer for the same evidence.
  - "Get the Sitting image again by another route" makes no sense when the release that found the key is already the independent one (L272-274).
- **Fix:** "A key in slot 2 or 3, or a valid bit out of state: every seed typed into this SeedHammer since its provisioning is exposed (remake if unfunded; move if funded). Retire it." The question then decides only the report: "No" adds "the release that last checked it is suspect: report it; if you still use it, get the Sitting image again by another route."

#### R13-M3. The Advanced ms1 check reads the QR, not the ms1 string, and the ms1 residual is not stated

- **Where:** step 7 L1311 (SeedQR scanned on a Coldcard Q); §4.4 L293-295 ("an ms1 plate's fingerprint read on a signer"); L527-529 (the fork encodes the QR from the held words; "the read-back checks only the string"); §10.1 L1436-1438.
- **Problem:**
  - A bad firmware draws the QR and the string separately. It can draw a correct QR beside a wrong ms1 string. The Advanced check then passes while the string the heir types is wrong. So it checks the QR only.
  - In Guided there is no ms1 check outside the image at all. §10.1 names only the public-plate check, so a reader assumes the ms1 plates are covered too.
  - §4.4 and step 7 describe the check differently ("a signer" vs "a Coldcard Q").
  - The impact is bounded: the signer holds the seed, so a wrong ms1 plate matters only after a signer is lost.
- **Fix:**
  - §10.1: "No check outside the Sitting image reads an ms1 string. In Advanced, a SeedQR check covers the plate's QR only. A wrong ms1 plate made by a bad image shows only when that seed's signer is lost."
  - Use the same words in §4.4 L293-295 and step 7 ("its Standard SeedQR read on a Coldcard Q").

#### R13-M4. The spot-check's limits are not stated

- **Where:** step 7 L1311; §10.1 L1436-1438; §4.4 L524 (public plates carry a QR too).
- **Problem:**
  - Eight random characters catch a substituted string, such as an attacker's xpub, almost every time. They catch a few altered characters rarely. A bad image that wants recovery to fail needs to alter only a handful, beyond what the checksum corrects. With 6 altered characters in a string of about 100 (inferred length), 8 random picks miss them about 60% of the time.
  - The check reads the text only. The plate's QR, the damage fallback, is not checked by anything outside the image.
  - "is what catches a swapped public plate" (L1437) is true but reads as full coverage.
- **Fix:** §10.1 and step 7: "It catches a substituted string; it does not reliably catch a few altered characters, or a wrong QR." In Advanced, offer typing one copy of the card in full. Its digest is on the kit sheet, so it needs no new input.

#### R13-M5. "Kept with the plates" conflicts with the new custody rule

- **Where:** step 6 L1310 ("overwrite failed; the SeedHammer is kept with the plates"); the overwrite-failed row ("keep it with your plates"); §4.4 L275-276 ("never where one of the set's ms1 plates is kept").
- **Problem:** the tick tells the user to store the engraver with "the plates". A user who keeps their ms1 plate with their public plates puts the engraver beside it. The custody rule forbids exactly that, because the engraver may hold every seed.
- **Fix:** "kept with the set's public plates, never with an ms1 plate", in the row, the tick and the kit notes.

### Nit

- **R13-N1. Stale "only".** §4.6.5 L1018: "the only typed read-back of a public plate". Step 7's spot-check is now a second, partial one. Use "the only full typed read-back".
- **R13-N2. Spot-check positions.** L1311 says "at positions it picks at random" but not how a user finds position 57 on steel. Name them as the plate shows them, for example "line 2, group 5", and say so in the fork layout (§14 item 8).
- **R13-N3. "Report the release" names no channel.** L470-471. Say where: the release's issue page or the fork owner's contact in the printed Recovery manual.
- **R13-N4. §10.1 lags §4.4 again.** L1435 says "at least as carefully as an ms1 plate" but drops "never where one of the set's ms1 plates is kept" (L275-276). L1436-1439 is one long run-on paragraph. Split it after "erases it".
