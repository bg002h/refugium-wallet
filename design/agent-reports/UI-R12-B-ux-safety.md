R12-B: 0 Critical / 2 Important / 5 Minor / 7 Nit

# R12 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 13

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md` at 22ee0cd (draft 13, 1574 lines). "Lnn" is a line of that file. Diff read: `f80e718..22ee0cd`.
- **Previous round dispositioned:** `UI-R11-B-ux-safety.md` and `UI-R11-A-facts.md`.
- **Read this round:** the diff; §4.4 L240-480; §4.6.2 L581-786; §4.6.3 L788-830 and L846-856; step table L1272-1277; §8.1 L1284-1312; §8.2 L1341; §10.1 L1390-1407; §14 item 8 L1540-1556.
- **Not re-read in source this round (inferred):** engraver ground truth was read in R11 and is relied on as R11 recorded it. Whether the fork can compute the CHIPID check characters, and whether the image-check tool can name "what it found" in flash, are *(inferred)*.
- **Settled rulings respected:** D1-D17 as written, D17 now Brian's (00:39), and Brian's 00:38 note (make seeds on hardware wallets).

**Answer.**
- **Draft 13 folds R11 well.** R11-B I1 now has real text: the custody rule (L267-272), "What the checks below can and cannot catch" (L273-282), the qualified digest claim (L453-456), the qualified "never writes flash" (L683-684) and §10.1 (L1397-1402). Every R11 Minor from both lenses has text.
- **The engraver path is lighter, not heavier.** No plan stick crosses before step 3. The CHIPID has check characters. The custody rule adds no Create step. The payload-cycle check runs only after a custody break.
- **Two Importants, both in the I1 fold.**
  - The fold names "the closing sitting's typed checks" as a defence against a bad Sitting image (L281-282, L1401). The closing sitting runs inside that same image, so it is no defence. Nothing outside the image reads a plate.
  - The new exposure question answers "No" with "safe" (L420-428). When a later, independent release finds a rogue key on an engraver that never left custody, the earlier Sitting image is the likely cause. That is exactly the case the custody rule exists for, and the row tells the user the seeds are safe.
- **The Minors are dead ends and gaps in the new text.** A CHIPID row the check cannot evaluate; a wipe tick that cannot be ticked when the overwrite fails; later releases checked by the image they might replace; an ambiguous holder plan; and the third state not carried into the step table and §8.1.

---

## Part 1. Disposition

### R11-B

| R11-B id | Verdict | Notes |
|---|---|---|
| I1 bad image re-keys the engraver | **HELD in substance, one misstated defence** | L267-282, L453-456, L683-684, L1397-1402, L339-343. Residuals: the closing sitting is named as a defence (R12-I1); the exposure question misreads the bad-image case (R12-I2). |
| M1 CHIPID typo, refusal, uncounted return | **PARTLY HELD** | Check characters (L286-289), fork shows its CHIPID (L291-292, L697-698), §10.1 third return (L1393-1396), refused-twice text (L406-410). Residual: the moved row still compares with a value the check does not have, and two branches end with no action (R12-M1). |
| M2 lost or refused code; resume undefined | **HELD** | L403-406; resume defined at L396-398. §8.1 L1287 still says "opening or resume" (R12-N4). |
| M3 forgotten wipe | **HELD, new dead end** | Row at L415-416; tick at L1276; gate at L1295-1296. A failed overwrite cannot get the tick (R12-M2). |
| M4 exposure question always yes | **HELD for the third-party case** | L417-428. The "No means safe" branch is wrong for the bad-image case (R12-I2). |
| M5 holder inputs, third state | **PARTLY HELD** | Holder CHIPID and printed plan at L260-264; third state at L825-827. Residuals: R12-M4, R12-M5. |
| M6 key-record binding inside the image | **HELD** | L776-779. Nit R12-N7. |
| M7 plan crossing before step 3 | **HELD** | L381-385, L782-783. |
| M8 later Sitting releases dead-end | **HELD, new conflict** | L617-621. It conflicts with the custody rule's "independently obtained" release (R12-M3). |
| M9 digest mismatch loop | **HELD** | L1276. |
| M10 BOOTSEL not seen; case opening | **HELD** | L350-352, L378-380. |
| M11 no check before a payload cycle | **HELD** | L368-369, L475-476. |
| N1 "CHIPID is kept" | **HELD** | L1341. |
| N2 CHIPID source on the sheet | **HELD** | L743-745. |
| N3 BOOTSEL watcher match | **HELD** | L253-257. |
| N4 shopping list | **HELD** | L311, L636-641. |
| N5 plan id form | **HELD** | L381-382, L695. §14 item 8 not updated (R12-N5). |
| N6 overwrite-failed action | **HELD** | L1276. |
| N7 used plan sticks | **HELD** | L784-786. |
| N8 one check for provisioning and step 3 | **HELD in text, not reachable** | L333-335 vs L1285-1287 (R12-N1). |

### R11-A

| R11-A id | Verdict | Notes |
|---|---|---|
| M1 OTP re-read before irreversible writes | **HELD** | L323, L330-332. |
| M2 verify before `KEY_VALID` | **HELD** | L323-325, L353-355. |
| M3 precheck rows | **HELD** | L315-318, L312. |
| M4 page locks; unreadable row | **HELD** | L302-305, L393-394, L425. |
| M5 fork CHIPID spelling | **HELD** | L289-291, L1550-1552. |
| M6 holder's CHIPID | **HELD** | L260-264. |
| M7 same-hardware boot partition | **HELD** | L586-589; the same-hardware extras are gone with D17. |
| N1 BOOTSEL id | **HELD** | L253-254. |
| N2 "seconds" | **HELD** | L450-452. |
| N3 lost sitting drive | **HELD** | L292-294. |
| N4 SD tab inferred | **HELD** | L763-764. |
| N5 slot-1 failure, key named | **HELD** | L297-299, L353-355. |

### Regressions introduced by draft 13

1. **L281-282 and L1400-1401** name the closing sitting as a defence against a bad image. It runs in that image (R12-I1).
2. **L422-423 and L426-428**: "No" treats the seeds as safe, even when the evidence points at the Sitting image (R12-I2).
3. **L412-414**: the CHIPID row moved under the image check, but the check no longer has a plan, so it has nothing to compare with (R12-M1).
4. **L1276 with L1295-1296**: the wipe tick gates step 7, but the overwrite-failed row cannot produce it (R12-M2).
5. **L617-621 vs L269-270**: later releases are checked by the installed image, which defeats the custody rule's "independently obtained" (R12-M3).
6. **L790-791**: still "a Coldcard, a Jade or with dice", against D14 as changed (R12-N2).

---

## Part 2. New findings

### Critical

None.

### Important

#### R12-I1. The fold names the closing sitting as a defence against a bad Sitting image, but the closing sitting runs inside that image

- **Where:** L280-282 ("Against a bad image the defences are how the image is obtained (§4.6.2), the closing sitting's typed checks of every plate, and the custody rule above"); §10.1 L1400-1401 ("the closing sitting's typed checks are what catch a swapped public plate"); §4.6.2 L598-600; L699-724 (result codes).
- **Problem:**
  - **The closing sitting is the same image.** It runs on the offline computer from the Sitting image (L598-600). A bad image that swapped a string at engraving also judges the typed plate in the closing sitting. It can show "pass" and the matching result code, because the code hashes only the plan id, the run name, the card digest and "pass" (L718-720).
  - **ms1 plates are no better.** The plate result code is computed by the SeedHammer's firmware (L705-707). A re-keyed engraver knows the words, so it can engrave a wrong ms1 plate and still show the right code.
  - **So nothing outside the image reads a plate.** The registrations and addresses in steps 8-9 come from the online app's card, not from the plates. A swapped card or mk1 plate is found only at recovery, when the heirs need it. That is the funds-loss case R11-I1 named.
  - **Why it matters for this user.** The text tells a once-a-decade user that a second defence exists. There is only one: how the image was obtained.
- **Fix:**
  1. **Wording (required).** L281-282: "Against a bad image the defences are how the image is obtained (§4.6.2) and the custody rule above; the closing sitting runs in the same image, so it does not catch one." Make the same change at L1400-1401.
  2. **A light check outside the image (recommended for Guided).** In step 7, after the closing sitting, the online app asks for a few characters from each public plate, at positions it picks at random (for example, two groups of 4 from the data part). The online app minted these strings, so this reveals nothing new. It costs about a minute per plate and is the only check a bad image cannot answer.
  3. **For ms1 plates (Advanced, or Guided when a Coldcard is in the set).** Load one ms1 plate as a temporary seed on the signer and compare its fingerprint with the step-3 export (*inferred*: Coldcard's codex32 import). State it as the one ms1 check outside the image.

#### R12-I2. "No" to the custody question treats the seeds as safe, even when the evidence points at the Sitting image itself

- **Where:** L420-428 (flash and OTP rows); L267-272 (the custody rule: a later, independently obtained release checks the engraver); §10.1 L1397-1400.
- **Problem:**
  - **The custody rule's own check can return this case.** A later, independent release checks an engraver before it is given away (L269-270). Suppose it finds a key in slot 2 or 3 with its valid bit set, or an unknown image in flash. The user truthfully answers "No": the unit never left their sight.
  - **Then the only remaining cause is the Sitting image that last passed it.** That image did the provisioning and every BOOTSEL session (L273-280). It saw every seed typed into the offline computer in the closing sitting. Its firmware saw every seed typed into the SeedHammer and could keep them in flash.
  - **The row says the opposite.** "'No' treats them as safe" (L422-423). For an OTP mismatch, "the same question decides exposure" (L426-428). So the user is told to keep funded coins on seeds a bad image held. This is the one path the custody rule was added for.
  - **The question is right for its first purpose.** It still sorts out a third party who had the unit between sessions. It just cannot be the whole rule.
- **Fix:**
  - **A rogue key decides by itself.** A key hash in slot 2 or 3, or any valid bit not in the expected state, means a BOOTSEL host burned a key. If the user answers "No", say: "The Sitting image that last checked this SeedHammer is suspect. Treat every seed typed since its provisioning as exposed (remake if unfunded; move if funded). Get the Sitting image again by another route (§4.6.2) and report the release."
  - **Keep the question for the benign cases.** An official SeedHammer release in flash, or a flag that differs between releases, keeps today's text.
  - **§10.1.** Add one line: a mismatch found by a later release on an engraver that never left custody implicates the earlier release.

### Minor

#### R12-M1. The CHIPID row compares with a value the check no longer has, and two CHIPID branches end without an action

- **Where:**
  - L381-385: no plan stick; the check shows the CHIPID "for comparison with the check sheet";
  - L412-414: the row "A CHIPID other than the one the online app holds";
  - L291-292 and L697-698: the fork shows its CHIPID at plan entry "for comparison with the check sheet";
  - L406-410: the refused-twice text;
  - §10.1 L1396: "verified only at mint".
- **Problem:**
  - **The row cannot fire.** The image check gets only the plan id and the session number. It does not know the online app's CHIPID, so it cannot refuse "a CHIPID other than the one the online app holds". The comparison is the user's, against the check sheet.
  - **The plan-entry comparison has no instruction.** If the fork's CHIPID differs from the check sheet, nothing says what to do. Yet this is the one moment, before any seed, where a bad image's false CHIPID shows.
  - **The refused-twice text dead-ends.** "the Sitting image may be bad (§4.6.2)" names no action. By then every seed of the set is engraved (mint is the gate).
  - **§10.1 under-states the check.** The plan-entry comparison verifies the CHIPID before any seed, not only at mint.
- **Fix:**
  1. L412-414: "The CHIPID shown differs from the check sheet: if this is another engraver, connect the provisioned one, or provision this one, which adds its CHIPID in Refugium."
  2. At plan entry (L697-698): "If the SeedHammer's CHIPID differs from the check sheet, stop: type no seed. The Sitting image may be bad (§4.6.2): get it again by another route."
  3. Refused-twice, last branch: "…the Sitting image may be bad: do not mint; remake this session's seeds after getting the Sitting image again by another route (§4.6.2). The set is not yet funded."
  4. §10.1 L1396: "checked at plan entry against the SeedHammer's own display, and at mint by the image-check code".

#### R12-M2. The wipe tick gates step 7, but a failed overwrite can never produce it

- **Where:** L1276 (the overwrite-failed row; the tick "wipe payload written; SeedHammer back on its own supply"); §8.1 L1295-1296.
- **Problem:** if the overwrite keeps failing, the row says "keep it with your plates". The user cannot honestly tick "wipe payload written", so step 7 never opens. The setup stops before the closing sitting with every plate engraved.
- **Fix:** offer a second tick: "Overwrite failed; the SeedHammer is kept with the plates (§4.4)". Either tick opens step 7. The kit notes and the custody rule then name the unit.

#### R12-M3. Later releases are verified by the installed image, so the custody rule's "independently obtained" release is not independent, and a bad image carries itself forward

- **Where:** L617-621 (the installed Sitting image verifies a later release before it boots); L269-270 (the custody rule needs "a later, independently obtained Sitting release"); L1399-1400.
- **Problem:**
  - **The check is self-attestation.** If the installed image is bad, it reports any new stick as good. It also has the new stick mounted. Unless it is mounted read-only and checked again elsewhere, it could alter the stick before it boots.
  - **So a bad image persists across updates.** The release the custody rule relies on would have passed through the image it is meant to judge.
- **Fix:**
  - Say in §4.6.2 that the installed-image check guards against a corrupted download only.
  - A release used for the custody rule, or after any mismatch, is obtained and checked as the first stick was: on another computer, or hashed on a second machine, with the fingerprint confirmed on a second device (L602-623). Say so at L269-270.
  - The installed image mounts the new stick read-only.

#### R12-M4. The holder's printed plan "lists … their image check's code", which voids the guard, and the holder's order of steps is not stated

- **Where:** L260-264; L402-403 (a holder's code has no session number); L727-729.
- **Problem:**
  - **The code may be printed.** A holder's code hashes only the holder id, the seat number and the CHIPID (L395-396). The creator's app holds all three, so it can print the code. The sentence reads as if it does. A printed code makes the holder's image check skippable, which is all the code guards against.
  - **The order is implicit.** The holder must provision before the plan is issued (the CHIPID comes first), then receive the plan, then run the image check, then the seed session. A holder doing this once, alone, needs that order written down.
- **Fix:**
  - L262-264: "listing what the holder types on their fork at plan entry: the holder id, their seat number and the code their own image check shows (never printed)".
  - The holder's guide gives the order: provision, report the CHIPID, receive the printed plan, image check, seed session.

#### R12-M5. The third state (a holder's seed engraved at the creator's sitting) is not carried into the step-3 row or §8.1

- **Where:** §4.6.3 item 2 L825-827 (creator-made for step 4; closed in the creator's closing sitting with the holder present); step-3 row L1273 ("For a seed held by its holder: … the holder's own sitting confirms it"); §8.1 L1301-1303 ("Holder-made seeds do not block step 8; their holder closing sitting gates step 9").
- **Problem:**
  - **The texts disagree.** Read with the step table and §8.1, a third-state seed is "held by its holder" and so confirmed by the holder's own sitting, gating step 9. §4.6.3 says it is confirmed in the creator's closing sitting, gating step 8.
  - **The holder must be present for the export.** "Creator-made for step 4 (… its export)" needs the holder's signer at the creator's online computer in step 3. That is a third visit nobody lists.
- **Fix:**
  - The step-3 row and §8.1 treat a third-state seed as creator-made: its export in step 3 with the holder present, and its closing run gating step 8.
  - The cost card for the third state (L265-266) lists the holder's presence at step 3 (words and export) and at step 7.

### Nit

- **R12-N1. The one-check merge cannot happen as ordered.**
  - **Where:** L333-335 merge the provisioning check with step 3's "when step 3 of Create is already open". But step 3 opens only once the CHIPID is in (L1285-1287, L1273), and the CHIPID comes from provisioning.
  - **Fix:** say "type the CHIPID into Refugium when the precheck shows it, then open step 3 before step 6", or drop the claim.
  - **Also:** when step 3 is not open, say the provisioning check runs without a plan id and shows no code.
- **R12-N2. Stale text from before D14 changed.** L790-791 still says "makes them on a Coldcard, a Jade or with dice". Change it to "on a hardware wallet (dice entered on a Coldcard as the alternative)", as D14 (L96) and L850-854 now say.
- **R12-N3. Unclear tick wording.** The step-6 tick says "SeedHammer back on its own supply" (L1276). After the wipe it should be unplugged in custody (L458-459, L689-690). Use "wipe payload written; SeedHammer unplugged and in your custody".
- **R12-N4. "Opening" in §8.1.** L1287-1288, "Each opening or resume of step 3 shows a new session number", still reads as if reopening counts. Use L396-398's wording: "each Start or Resume of the seed sitting".
- **R12-N5. §14 item 8 is behind §4.4.**
  - L1540-1541 lists the plan as "(plan id, seed count, letters in use)". Add the session number and the 4-word plan-id form (L695-696).
  - L1553, "The firmware never writes flash", should say "the honest fork firmware", as L683-684 now does.
- **R12-N6. "Kept like an ms1 plate" under-states.** A re-keyed engraver can hold every seed of the set, which is more than any one plate (L267, L1399-1400). Use "kept at least as carefully as an ms1 plate, and never where one of the set's ms1 plates is kept".
- **R12-N7. Two small wording points.**
  - The flash row's "treats that session's seeds as exposed" (L422) should be "those sessions' seeds", since several sessions may have run.
  - The binding sentence at L776-779 applies only when the holder's signer is at hand. In that case step 3 already exports from it over USB (L1273). Say "the key record is then not needed".
