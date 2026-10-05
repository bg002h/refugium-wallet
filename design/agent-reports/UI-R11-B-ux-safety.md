R11-B: 0 Critical / 1 Important / 11 Minor / 8 Nit

# R11 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 12

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 12 (f80e718, 1478 lines). "Lnn" is a line of that file. Diff read: `a3a32f8..f80e718`.
- **Previous rounds dispositioned:** `UI-R10-B-ux-safety.md` and `UI-R10-A-facts.md`.
- **Ground truth read this round** (mnemonic-engrave design docs, read-only):
  - `SPEC_systemwide_payloads.md` §5.5 L848-898 and decision D10 L1593: "the firmware never writes flash"; overwriting is a host operation, `me sysw wipe [--fill random|zeros|ones]`. This matches L390-395 and Brian's 00:14 note.
  - `SPEC_encrypted_payload_delivery.md` L407-411: "Secure boot with a burned boot key gates *booting*, not *writing*". A BOOTSEL host can write any flash range.
  - `RUNBOOK_custom_boot_key.md` L205-206, L357-382, L516-536: spare slots 1-3 can be burned by a BOOTSEL host; `KEY_VALID` is set per slot by that same host.
  - The spec's own L235-238 says the same thing: a BOOTSEL host can "burn its own boot key and install firmware that secure boot will run".
- **Not read in source, marked (inferred):**
  - whether the fork firmware can read its own CHIPID from OTP;
  - the RP2350 BOOTSEL USB product id;
  - whole-flash erase tool support.
- **Owner rulings respected:** D1-D16 as written. D17 is reviewed as written (pending). Brian's 00:14 note is respected: the SeedHammer never writes flash, and the user delivers a wipe payload.

**Answer.**
- **Draft 12 folds R10 well.** Every R10-B Important and every R10-A Important now has real text:
  - all 8 digest groups, a payload manifest fixed by the online app, and the comparison made against the SeedHammer's screen;
  - a separate offline computer as the pending default, with the same-hardware extras listed only for the case Brian allows it;
  - controller-enforced write protection, never an SD card's tab, and the honest sitting refuses a writable stick;
  - a lighter engraver path.
- **The engraver path is now proportionate for a first-time creator.** The provisioning code and its gate are gone. The fork itself demands the image-check code, so the reboot round trip is gone. `KEY_INVALID` moved to Advanced. Step 1 has one shopping list. Every provisioning failure now ends inside Refugium. The separate laptop is a purchase, but it removes Secure Boot changes, the BitLocker risk and the reboots on the daily machine. On balance, a lighter path.
- **No regression of substance.** Nothing new is heavy except a hidden plan crossing before step 3 (M7).
- **One Important.** The digest check and the image check both run through the Sitting image, and that image holds the engraver in BOOTSEL. A bad Sitting image can therefore re-key the engraver during provisioning, during any image check or during any payload write. That is true with or without `KEY_INVALID`, because the image does the provisioning itself. So:
  - the SeedHammer-screen digest does not "catch a bad Sitting image swapping a string" (L384-385);
  - the "detected by the image check" claim (L299-300) holds only if the checking image is honest;
  - the honest firmware's "never writes flash" (L608) stops being true. The engraver can then hold every cold seed typed into it.

  That is an unstated secret-exposure route, and it is not bounded by the typed channels §10.1 counts.
- **The Minors are mostly loops and missing ways out:**
  - a typo in the 16-character CHIPID;
  - a lost or refused image-check code after the seeds are engraved;
  - a forgotten wipe payload;
  - BOOTSEL not seen;
  - a digest mismatch that repeats.

  The rest are holder-flow inputs and two over-broad or ineffective rules.

---

## Part 1. Disposition

### R10-B

| R10-B id | Verdict | Notes |
|---|---|---|
| I1 digest 32 bits; online app cannot compute it | **HELD** | Covered at L372-385, L396-403, L666-667 and §4.1 L142-144. The online app fixes the payload manifest; the sitting refuses to reorder or re-cut it; all 8 groups go on the check sheet; the comparison is with the SeedHammer's screen; the cut is chosen in step 5. Residual: the SeedHammer screen is itself reachable by a bad image (R11-I1). |
| I2 same hardware: encryption, ESP, NVRAM, BOOTSEL cable | **HELD** | D17 (L95) and L511-528: a separate computer, with the reason stated honestly and "or fully encrypted" dropped. The same-hardware extras (unplug the drives and the SeedHammer, recovery key) apply only if Brian allows it. The BOOTSEL watcher is at L249-252. §10.1 is at L1305-1307. Nit N3 on the watcher's match. |
| I3 write-protect switch unqualified | **HELD** | L679-689: new stick per crossing is the Guided default; Advanced allows a tested controller-enforced stick, never an SD tab; the sitting refuses a stick that reports writable. |
| I4 proportion | **HELD** | Covered at L293-296 (no provisioning code), L344-351 (fork demands the code), L298-303 (`KEY_INVALID` Advanced), L556-583 (one list) and L305-319 (failures stay inside Refugium). Residuals: BOOTSEL-not-seen loop (M10); a plan crossing before step 3 that is not described (M7). |
| M1 CHIPID 8 vs 16, spelling | **HELD, residual** | L258-264: all 16 characters, picotool's spelling. Residual: 16 hex characters typed by hand have no typo check, and a typo loops (M1). §14 item 8 does not say the fork uses the same spelling (M1). |
| M2 "blank" fails honest units | **HELD** | Erase at L285-286. Expected map at L336-341. Residual: no failure row when a payload is still loaded (M3). |
| M3 provisioning failure rows | **HELD** | Covered at L280-284 (precheck), L305-319 (rows) and L316-317 ("retired" defined). Residual: the "CHIPID other than the online app's" row sits under provisioning, which has no plan to compare with (M1). |
| M4 code not per session | **HELD, residual** | Session number at L344-346 and L1197-1199. Residual: "resume" is undefined, and a lost or refused code has no way out (M2). |
| M5 holder codes and creator's-sitting holder | **PARTLY HELD** | Holder id at L253-257 and L648-652. The step-9 gate lists holder codes (L1210-1213). There is a third state at L737-741. Missing: the holder's CHIPID in the creator's app; how the holder's plan reaches them; how a third-state seed counts at mint and at closing (M5). |
| M6 abandon list and provisioning record | **HELD** | The abandon list names the sitting drive's files (L1249-1250, L701-702). No record is needed (L263-264). Nit N1 on "CHIPID is kept". |
| M7 shopping list | **HELD** | L556-583. Nit N4. |
| M8 BitLocker | **HELD** | L527-528, moved to the same-hardware path. |
| M9 second-machine hash | **HELD** | L543-547. |
| M10 SeedQR kit note | **HELD** | L843-846; §14 item 13 L1476-1478. |
| M11 flash mismatch as exposure evidence | **HELD, but over-broad** | L352-359. As adopted, the exposure question is always answered "yes" once one session has run, so a benign flash change forces a move of funded coins (M4). This overreach was in my own R10 fix. |
| M12 switch left off | **HELD** | L687-689. |
| N1 fixed expected state | **HELD** | L265-271. |
| N2 step-3 row vs §8.1 | **HELD** | Covered at L1183 and L1195-1199. |
| N3 way out after an official release | **HELD** | L355-357. |

### R10-A

| R10-A id | Verdict | Notes |
|---|---|---|
| I1 digest needs the record list | **HELD** | Manifest at L376-380. `sysw::pubhash` named in §4.1 L142-144. §14 item 4 asks for the packed form (L1413-1415). |
| I2 NVRAM and ESP | **HELD** | Covered at L514-517, D17 and §10.1 L1305-1307. |
| M1 button test | **HELD** | L329-331. |
| M2 `KEY_INVALID` before boot | **HELD** | L289-292: install and boot first, flags after. |
| M3 flag rows can be completed | **HELD** | L308-311. |
| M4 precheck | **HELD** | L280-284. |
| M5 code inputs, canonical state | **HELD** | L258-271. |
| M6 per-session code | **HELD** | L344-346. See M2. |
| M7 erase whole flash | **HELD** | L285-286, L336-341. |
| M8 switch type and test | **HELD** | L681-686. |
| M9 key records not checked | **HELD in wording; the binding is ineffective** | L693-698 and §10.1 L1302-1304 name the channel honestly. The binding "by the holder's closing sitting exporting the same path" runs inside the image under suspicion, so it binds nothing (M6). |
| N1 version naming | **HELD** | L836. |
| N2 stale sealing sentence | **HELD** | Removed from §14 item 4. |
| N3 §14 item 13 length | **HELD** | L1474-1476. |
| N4 "24 words" | **HELD** | L435-437. |
| N5 hash image, not partition | **HELD** | L543-544. |
| N6 one unit | **HELD** | L325. |
| N7 255 records | **HELD** | L401-402. |
| N8 fork updates need a new Sitting release | **HELD** | L241-243. That creates M8. |

### Regressions introduced by draft 12

1. **L299-300** says a rogue key "is detected (the image check reads it …)". That is true only when the checking image is honest; against a bad image it is not (I1). It is new text.
2. **L317-319** puts the CHIPID refusal ("other than the one the online app holds") under provisioning. Provisioning has no plan open (L293), so nothing there holds the online app's CHIPID (M1).
3. **L697-698** adds a key-record "binding" that runs inside the suspect image (M6).
4. **L263-264 vs L1250.** L263-264 says nothing needs keeping on the sitting drive. L1250 says "the engraver's CHIPID is kept" when its files are wiped (N1).

---

## Part 2. New findings

### Critical

None.

### Important

#### R11-I1. A bad Sitting image can re-key the engraver whenever it holds it in BOOTSEL, so the engraver-side checks do not hold against the image they target, and the engraver can become a store of every cold seed

- **Where:**
  - §4.4 L235-238: a BOOTSEL host can burn its own key and install firmware that secure boot runs;
  - L275-296 (provisioning is run by the Sitting image);
  - L298-300 ("Without it, a rogue key burned later into a free slot is detected (the image check reads it …)");
  - L320-343 (the image check is run by the Sitting image);
  - L384-385 (the SeedHammer screen "catches a bad Sitting image swapping a string");
  - L404-407 (every payload write and every wipe is a BOOTSEL session from the Sitting image);
  - §4.6.2 L607-609 ("The SeedHammer firmware never writes flash, so what it holds is in RAM until power-off");
  - §10.1 L1299-1312.
- **Problem:**
  - **Every BOOTSEL session comes from the Sitting image.** It holds the engraver in BOOTSEL at provisioning, at every image check, at every payload write and at every wipe. A bad image can burn its own key into slot 2 and set its `KEY_VALID` bit, then install its own firmware (EPD L407-411: secure boot gates booting, not writing; RUNBOOK L357-382).
  - **It then controls both sides of each check.** The OTP read and the flash map are the bad image's own report. The SeedHammer screen shown at load is its own firmware.
  - **`KEY_INVALID` does not change this.** The bad image does the provisioning itself: it can burn its key instead of setting the flag, and report the expected state.
  - **What follows:**
    - **The digest check is defeated.** The rogue firmware shows the digest from the check sheet while it engraves a swapped mk1 string. That is the funds-loss case EPD §6.6 exists for. So L384-385 over-claims.
    - **The engraver becomes a seed store.** The rogue firmware sees every cold seed in the seed sitting and can write it to flash. L608 holds only for the honest fork. The engraver then holds full seeds and leaves through a route §10.1 does not count: physical custody of the engraver (lent to a holder, sold, retired, stolen, or read at its next BOOTSEL session). The typed-channel bound (about 256 bits per key record) no longer limits the leak.
  - **The general rule is too general.** L529-531 says "a tampered image defeats every later check". That is true but generic. A reader of §4.4 and §10.1 is told the opposite for the engraver.
- **Fix (wording first; the controls are already as strong as this design allows):**
  1. **L384-385:** "…which catches a wrong or swapped string, unless the Sitting image is itself bad: it holds the engraver in BOOTSEL, so it can also replace the firmware whose screen you compare (§4.6.2 root of trust)."
  2. **L298-300:** "…is detected by an image check from an honest Sitting image…". Add: "Neither setting stops a bad Sitting image, which does the provisioning."
  3. **§10.1 residual trust:** add "a bad Sitting image can re-key the engraver, which then sees every seed typed into it and can keep them in its flash; the engraver must then be treated like an ms1 plate".
  4. **A light, real control:**
     - The kit notes and the "Retired" text say: never give away, sell or lend an engraver that has taken seeds until an image check from a **later, independently obtained** Sitting release passes on it, or until its flash has been erased by that release.
     - An engraver to be disposed of is erased and, if it ever failed an OTP check, physically destroyed (flash chip).
     - This adds no step to Create.

### Minor

#### R11-M1. CHIPID entry: a 16-hex typo has no check, gives a misleading refusal and later a code loop; the CHIPID is also an uncounted typed return

- **Where:**
  - L258-262: the user types all 16 characters into the online app;
  - L317-319: the refusal row, placed under provisioning;
  - L333: the image check refuses "a CHIPID other than the plan's";
  - L344-348: the fork recomputes the code from its own CHIPID;
  - L643: "a wrong code is refused";
  - §10.1 L1302-1304: "two typed returns".
- **Problem:**
  - **The typo path.** A user who types one character wrong carries it into every plan. The honest image check then refuses the real engraver with "Connect the provisioned engraver, or provision this one as a new engraver", which is wrong advice. If the user instead re-provisions, they type the CHIPID again with no check.
  - **The refusal row has nothing to compare with.** It sits under provisioning, which has no plan open (L293).
  - **An uncounted typed return.** The CHIPID is typed from the Sitting image into the online app, and nothing checks it at that moment. A bad image can show 64 chosen bits there. That matters on any later provisioning: a replacement engraver, or a second engraver after seeds have passed through the image. The value is in fact checked later, because the fork's code uses the real CHIPID and the online app uses the typed one, so mint refuses. But §10.1 does not say this, and the mint refusal then reads as a typo with no way out ("type the code your sitting showed", repeated).
- **Fix:**
  1. The offline computer shows the CHIPID with a 4-character check (from a hash). The online app verifies the check on entry.
  2. The fork shows its own CHIPID at plan entry, and the user compares it with the check sheet. §14 item 8 says the fork uses picotool's spelling (L258-260).
  3. Move the L317-319 row under the image check.
  4. When the image-check code is refused twice, show: "Compare the CHIPID in Refugium with the one the SeedHammer shows; if they differ, the Sitting image may be bad (§4.6.2)."
  5. §10.1 lists the CHIPID as a third typed return, verified only at mint by the image-check code.

#### R11-M2. A lost or refused image-check code blocks mint after the seeds are engraved, with no stated way out; "resume" is undefined

- **Where:** L344-351, §4.6.3 item 9 L821-823, §8.1 L1197-1203.
- **Problem:**
  - **No way out.** Mint needs the code of every step-3 session. A plate code has a recovery route (L637-640), but the image-check code has none. A user who lost the paper, or typed a wrong session number into the check (which the fork accepts when the same wrong number is typed on it), is stuck after every seed is engraved. The only route the screen implies is to start step 3 again, which remakes every seed.
  - **Resume is undefined.** "Each opening or resume of step 3 shows a new session number" (L1198) does not say whether reopening the app or closing the lid during the export phases (L753-754) is a resume. If it is, the session number moves under a running sitting.
- **Fix:**
  1. The disabled mint reason offers: "Lost or refused the code for session N? Run an image check on the offline computer and type session N; it shows that session's code." This needs no seed, so it is safe. It weakens only a skip guard.
  2. Define a resume as the user choosing "Resume the seed sitting" after it stopped. Reopening the app or waking the computer is not a resume.

#### R11-M3. A forgotten wipe payload fails the image check with no matching row, and nothing records that the wipe was written

- **Where:**
  - L339-341: the expected map requires "no `MNEMSYSW` container";
  - L352-359: the only rows are a flash mismatch "outside the payload region" and an OTP mismatch;
  - L404-407: the wipe is the last move of a cycle;
  - step 6 row L1186 ("region overwrite failed", no action given);
  - §8.1 L1205.
- **Problem:**
  - **A forgotten wipe dead-ends.** A user who forgets the wipe (likely after a long engraving day) fails the next secret session's image check. No row covers it, so the user sees a failure with no action.
  - **Step 7 does not wait for the wipe.** Step 7 opens once plates are engraved, so a SeedHammer can sit in a drawer for years holding every public string of a funded set.
  - **One row has no action.** "Region overwrite failed" breaks the rule that every row has a next action.
- **Fix:**
  1. Add an image-check row: "A payload is still loaded: write the wipe payload, then check again."
  2. Step 6 ends with a tick, "wipe payload written; SeedHammer back on its own supply", and step 7 opens only after it.
  3. The overwrite-failed row says: "keep the SeedHammer in your custody and try again; if it keeps failing, keep it with your plates, since its flash reveals the set."

#### R11-M4. The exposure question after a flash or OTP mismatch is always "yes", so a benign event can force a move of funded coins

- **Where:** L352-359.
- **Problem:**
  - **The question can only be answered yes.** Each secret session starts right after a passing check (L320-323). So "did a secret session run since the last pass" is true from the first session on.
  - **The rule condemns sessions the check already cleared.** Flash and OTP were read just before that session, and the session ran in custody. Its seeds were exposed only if custody broke *during* it, or if the checking image was bad (I1, which no rule here fixes).
  - **The cost is heavy for this user.** Loading an official SeedHammer release to engrave something else is a benign case. As written, it makes every funded setup move: fees, sittings and plates.
- **Fix:**
  - Ask the precise question: "During any session since the last passing check, did the SeedHammer leave your sight, or was it connected to anything but its own supply?" Yes, or "I don't know", treats those seeds as exposed. No means reinstall and check again.
  - For the flash row, the check also names what it found (an official SeedHammer release, by signature, is benign; an unsigned image cannot boot).
  - Keep the strict rule for an OTP mismatch only if the user cannot answer.

#### R11-M5. Holder engraving: inputs the creator's app and the holder do not have, and the third state is not carried through

- **Where:** L253-257, L648-652, §4.6.3 item 2 L737-741, §8.1 L1200-1203 and L1210-1213.
- **Problem:**
  - **The holder's CHIPID.** A holder's image-check code hashes the holder's CHIPID (L344), and the holder's check refuses "a CHIPID other than the plan's" (L333). So the holder's plan must carry the holder's CHIPID, but nothing collects it. The holder must provision first and send the CHIPID before the creator can issue their plan. That round trip, and the field for it, are unstated. Without it the online app cannot recompute the holder's code, which then becomes another unchecked typed return.
  - **How the plan travels.** It is not said how the holder's plan reaches the holder (paper, or a new stick), or what the holder types on their fork at plan entry (holder id, seat).
  - **The third state at mint.** A seed engraved at the creator's sitting is made in the creator's session. Does it count as "creator-made" for the mint gate (plate code, export)? Is its closing run the creator's closing sitting (holder present) or the holder's own (§4.6.5 L937)?
- **Fix:**
  - The creator's app takes the holder's CHIPID (with M1's check) before it issues their plan.
  - The holder's plan is printed paper, which is public, and lists what the holder types on their fork.
  - A third-state seed is creator-made for step 4 (plate code and export), and its closing run is in the creator's closing sitting with the holder present, or the holder's own sitting. Pick one.

#### R11-M6. The key-record "binding" by the holder's closing sitting runs inside the image it is meant to check

- **Where:** L697-698 ("Where the seed is on a signer, the holder's closing sitting binds the key record by exporting the same path from that signer"); §10.1 L1302-1304.
- **Problem:**
  - **The threat.** A bad Sitting image composes a key record carrying bits, which are then typed into the online app.
  - **Why this binding fails.** The holder's closing sitting runs the same Sitting image family, so a bad image there reports "match" whatever it sees. Only an export that does not pass through the Sitting image binds the record. For example, the online app's own USB export from the holder's signer, which step 3 already offers ("the holder brings the device", L1183).
- **Fix:** "Where the seed is on a signer, the online app exports the same path from that signer over USB and compares; a record typed from a sitting alone stays the channel §10.1 names."

#### R11-M7. Step 3 needs the plan on the offline computer, but no crossing before step 3 is described

- **Where:** L333 (the image check refuses "a CHIPID other than the plan's"); L344-346 (the code hashes the plan id); L563 (one new stick per crossing); L679-702.
- **Problem:**
  - **The plan has to get there somehow.** The image check before the seed sitting needs the plan id and the planned CHIPID. With nothing else said, that means a plan stick crossing before step 3.
  - **It is a cost nobody counts.** That crossing is a stick and a step that the step table and the shopping list's count do not mention. It is the one new piece of weight in draft 12's flow.
- **Fix (lighter):**
  - The image check takes the plan id and the session number typed by the user (both are short and public). It shows the CHIPID it read, for comparison with the check sheet.
  - No stick crosses before step 3. The first crossing is after mint (manifest and device records).
  - Otherwise, name the crossing in the step-3 row and in the stick count.

#### R11-M8. Sitting image updates dead-end: the recommended stick writer was the offline computer before it went offline

- **Where:** L241-243 (a fork update ships as a new Sitting release); L512-514 (the offline computer "never goes online again once the Sitting stick is written"); L536-538 (recommended writer: "the used laptop before it becomes the offline computer"); §4.6 L462-466 (the fork gains features over time).
- **Problem:**
  - **The recommended route is gone after the first stick.** Every later Sitting release (fork features, fixes, or an heir's recovery decades on) must be written on a computer that is neither the offline one nor, by recommendation, the online one. For most users that leaves only the accepted-risk "on this computer" route, every time.
- **Fix:**
  - The installed Sitting image verifies a new release offline: the release signature against the release key it pins, and the hash of the new stick's first N bytes. A later stick may then be written anywhere, and its integrity is checked on the offline computer before it boots.
  - State this in §4.6.2. Keep the first-stick choice as it is.

#### R11-M9. A digest mismatch at load loops, and it does not first rule out a copying error

- **Where:** step 6 row L1186 ("digest mismatch at load (do not engrave; the image or a string is wrong: run an image check and write the payload again)").
- **Problem:**
  - **The likeliest cause is a copying error.** The user hand-copies 32 hex characters per payload. The row jumps straight to "the image or a string is wrong".
  - **No second-failure action.** If it mismatches again, there is no row, so the user loops between write and check.
- **Fix:**
  1. First: "Compare the check sheet with the online app's screen (Plates, payload N)."
  2. Then: run an image check and write again.
  3. If it mismatches again: "Do not engrave. The Sitting image or this release is suspect: get the Sitting stick again by another route (§4.6.2) and repeat."

#### R11-M10. "BOOTSEL not seen" loops; the button route may need the case opened at every secret session

- **Where:** L307 ("check the button route (below) and the cable, then try again"); L324-332 (the button is held at every image check; "whether the case must be opened is for the plan to confirm").
- **Problem:**
  - **No exit.** The row has no exit after repeated failure. A first-time creator who cannot open the case is stuck before seed 1.
  - **The case may be opened every time.** If the plan finds the button is inside the case, the case is opened at every image check, that is, every secret session and every resume. That is heavy and risks the unit.
- **Fix:**
  - After repeated failure: "Engrave public plates only; ms1 plates need another provisioned SeedHammer, or a helper who can reach the button."
  - The plan states the case result before Create ships. If the case must be opened, the shopping list says so, and the guide shows how to leave the button reachable (for example, a drilled access hole) once, at provisioning.

#### R11-M11. No image check before a payload cycle, even after the engraver left custody

- **Where:** L320-323 (a check is required only before sessions that take a secret); L404-407 (each cycle); L384-385 (the digest is compared on the SeedHammer's screen).
- **Problem:**
  - **The digest check trusts the engraver's firmware.** Between step 3 and step 6 (possibly weeks), or between engraving days, the unit may have been out of sight.
  - **A third party can make the screen lie.** Anyone who had it in BOOTSEL could re-key it (default: no `KEY_INVALID`) so that its screen lies about the digest. This needs no bad Sitting image.
- **Fix:** before a payload cycle, if the unit left custody since its last passing check, run an image check (no code needed). Add the line to the cycle text at L404-407.

### Nit

- **R11-N1.** L1250 "the engraver's CHIPID is kept" when the sitting drive's files are wiped. Per L263-264 the CHIPID lives in the online app and on the check sheet, not on that drive. Say "the CHIPID stays in Refugium".
- **R11-N2.** L666-667 lists the CHIPID among check-sheet items "from the online app". L261 has the user write it from the offline computer at provisioning. Give one source, or say "from provisioning, and compared with the online app's".
- **R11-N3.** L249-252: matching vendor 0x2E8A alone fires on any Raspberry Pi Pico board, and the text then says "Unplug the SeedHammer". Match the RP2350 BOOTSEL product id too (*inferred*), and word it "a SeedHammer or other board in BOOTSEL".
- **R11-N4.** Two additions to the shopping list (L563-566):
  - L563-564 offers "one write-protect stick of a tested model" without saying it is Advanced only (L681-683);
  - add "buy the SeedHammer new and sealed", since a used unit may fail the precheck (L280-284).
- **R11-N5.** The plan id is typed on the SeedHammer's touchscreen (L617-621) at every session, but its length and alphabet are not given. Give a short, typable form (for example, 4 words from the check-sheet list).
- **R11-N6.** Step 6's row "region overwrite failed" (L1186) lacks its next action. See M3 for the text.
- **R11-N7.** For a live setup, used plan sticks hold every public string of the set (the manifest), but only the abandon list says what to do with them. Say: wipe them on the offline computer after the closing sitting, or keep them with the sitting drive.
- **R11-N8.** At first use, provisioning's closing image check (L293) and step 3's first image check are two button entries back to back. When step 3 is already open, let the provisioning check take the session number, so one check serves both.
