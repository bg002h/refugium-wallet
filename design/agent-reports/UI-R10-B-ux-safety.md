R10-B: 0 Critical / 4 Important / 12 Minor / 3 Nit

# R10 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 11

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 11 (a3a32f8, 1343 lines). "Lnn" is a line of that file.
- **Ground truth read this round** (mnemonic-engrave read-only clone at ba03958):
  - `SPEC_encrypted_payload_delivery.md` (EPD) §6.6, L916-990. The public-data digest is `SHA-256("MNEMBLOB/pub/v1" ‖ 0x00 ‖ sealed ‖ public_record_count ‖ records)` and is displayed as 128 bits. Item 4 (L961-981) rejects 64 bits, and 32 bits a fortiori. The grind costs "one to two SHA-256 compressions" per candidate, because an attacker varies the mk1 origin path and parent fingerprint, which nobody checks. EPD's verdict on 32 bits: "it would look like verification while being defeatable".
  - `SPEC_systemwide_payloads.md` (SYSW) §5.4 L717-787 (once-per-payload compare) and its region table L515-530:
    - firmware ends at `0x10135300`;
    - the Sealed Payload region is `0x10E00000`-`0x10E10000`;
    - the "must stay clear" top sector is `0x10FFF000`, where `--abs-block` defaults to `0x10ffff00`;
    - flash is 16 MB.
  - `RUNBOOK_custom_boot_key.md` L141-145: there are "two spellings of the same CHIPID, and they are not interchangeable". `picotool info -a` prints `0x09f50bf63e8d6f46`, while the OTP-row form is word-reversed, `6f463e8d0bf609f5`.
  - `HARDWARE_INVENTORY.md` L25-27 and L105: three SeedHammer II boards carry the fork key in slot 1.
  - `MNEMONIC-INTEGRATION.md` L40-70: the SeedHammer has no USB data path while the firmware runs, and the BOOTSEL workflow is "hold button while plugging USB".
  - pico-sdk `otp_data.h` (scratchpad copy) L504-525: `BOOT_FLAGS0_DISABLE_OTP_BOOT` "Takes precedence over ENABLE_OTP_BOOT".
  - mr1 spec (384a9a1) says nothing about QR codes on plates, so the SeedQR kit-note wording is unowned there (see M10).
- **Not read in source, marked (inferred):**
  - SD-card write-protect semantics;
  - USB-stick switch enforcement;
  - BitLocker's reaction to a Secure Boot change;
  - EFI System Partition and UEFI-variable writability from a live OS;
  - the RP2350 BOOTSEL USB id;
  - `picotool load` erasing only the sectors it touches.
- **Owner rulings respected:** D1-D16 as written, including D16's cleartext then overwrite and D15's Standard SeedQR. None is re-argued.

**Answer.**
- Draft 11 folds R9-B carefully. Every Important has real text:
  - the three-way "how will the stick be written" choice;
  - a hardware write-protected plan drive and pick-list failure detail;
  - first install of the fork image in provisioning, with failure rows.
- No Critical. Four Importants:
  1. **The digest anchor is too short.** My own R9-M12 fix, as adopted, puts only the digest's first 2 groups (32 bits) on the check sheet. The governing spec, EPD §6.6, rejects exactly that length as grindable in seconds. So the one honest-anchored check of the public steel is defeatable by the bad image it targets.
  2. **"Fully encrypted" is not a control.** The same-hardware text tells the user that a removed *or fully encrypted* internal disk contains a bad image. Encryption does not: the EFI System Partition and UEFI variables stay writable and readable by the online OS (inferred).
  3. **The switch is unqualified.** The "hardware write-protect switch" the one-way rule now rests on is unqualified. The most common switch, an SD card's lock tab, is honoured by the host, so a bad image ignores it (inferred).
  4. **The engraver machinery is too heavy.** It has grown into a chain a first-time creator must finish before seed 1:
     - two special sticks and a third drive;
     - a CHIPID;
     - an irreversible, untested OTP sitting;
     - a button that may need the case opened;
     - a per-session image check whose code must reach the online app before step 3 opens.

     Some of it can be cut without loss (simplifications below).

---

## Part 1. R9-B disposition

| R9 id | Verdict | Notes |
|---|---|---|
| I1 image check run by the writing computer | **HELD** | L443-457. "Checked" is reworded: only as good as the machine that hashes the written stick. Guided asks three ways at step 1: another computer (recommended), a trusted person, or this computer as a ticked, recorded risk named in the kit notes. A second-machine hash is offered. §10.1 L1175-1176 says the residual is largest on the one-computer path. Residual: the offered hash has no method and no failure action (M11). |
| I2 one-way plan drive enforced by the image | **HELD, residual** | L574-587: hardware switch set on the online computer, or a new stick per crossing. The claim is restated ("only hardware stops a bad one"). The sitting drive is wiped only on the offline computer. Failure detail is a pick list (L541-544). §10.1 L1172-1174. Residuals: the switch is unqualified (I3); the same-hardware path has a new route out (I2); the abandon list contradicts L587 (M6). |
| I3 no first install, no failure paths | **PARTLY HELD** | First install is held (L256-257), as are no upstream or runbook route (L232-234), OTP re-read before each write (L251) and image-check failure rows (L289-293). Provisioning has two failure rows (L265-267). Missing: a used or tampered unit at start, install or verify failure, BOOTSEL not seen, and what "retired" means next (M3). |
| M1 power rule | HELD | L235-238. |
| M2 plate codes on the sheet | HELD | L559-560. |
| M3 CHIPID and code inputs | **PARTLY HELD** | CHIPID pinned, `--ser`-style binding, button route (L247-250). But the codes hash "the CHIPID" while the online app is given only 8 characters, and the spelling is not named (M1). |
| M4 image-check freshness | **PARTLY HELD** | The rule is stated (L269-271), but the code (plan id plus CHIPID) is the same every session, so no gate enforces it (M4). |
| M5 whole-flash check | **PARTLY HELD** | L284-286. As written, the check fails an honest unit and its next action cannot clear the fault (M2). |
| M6 payload left loaded | HELD | L313-318 matches D16. |
| M7 camera on same hardware | HELD | L462-463. |
| M8 kit-note QR line | **PARTLY HELD** | L719-724. The line does not say what the QR's digits mean, and §14 item 13 does not carry the new sentence (M10). |
| M9 holder's own engraver | **PARTLY HELD** | L239-242. The holder's image-check code hashes a plan id the holder does not have, and the "engrave at the creator's sitting" default has no secret-handling text (M5). |
| M10 pinned reference image | HELD | L281-283. |
| M11 provisioning gate at step 3 | HELD | L1070-1072, L481-482. |
| M12 independent digest | **NOT HELD in effect** | The mechanism is adopted (L308-313, L561-562), but at 32 bits, which EPD §6.6 calls defeatable. Payload partition and order are not fixed by the online app (I1). |
| N1 button label | HELD | L272-279. |
| N2 "shown" | HELD | L455. |
| N3 stop scope | HELD | L473-474. |
| N4 image copy, plates independent | HELD | L464-466. |

**Regressions introduced by draft 11:**
1. **The digest anchor is 32 bits** (L310-311, L561-562), which EPD §6.6 item 4 rules out (I1).
2. **The same-hardware text** offers "removed or fully encrypted" as if equivalent (L458-461) (I2).
3. **The write-protect switch** loses R9-A I1's caveat ("whether a stick's controller honours the switch … is for the plan to test") (L454, L574-578) (I3).
4. **The provisioning and image-check codes** hash "the CHIPID" (L258, L289), but the user types only its last 8 characters (L249-250) (M1).
5. **"Flash outside the image and the payload region is blank"** (L285-286) fails honest units (M2).
6. **L587 says "The abandon list names both drives"**, but §8.2's abandon list (L1118-1126) names only the plan drive. Wiping the sitting drive would also destroy the provisioning record that every setup needs (M6).
7. **A holder's image-check code** hashes the plan id (L289), which holders lack (L545-546) (M5).

---

## Part 2. New findings

### Critical

None.

### Important

#### R10-I1. The check-sheet digest anchor is 32 bits, which the governing spec says is grindable; the online app also cannot know each payload's records

- **Where:**
  - §4.4 "Cleartext, checked by digest", L308-313: "the user writes its first 2 groups on the check sheet; at load the user compares the SeedHammer's digest with both the sitting's and the sheet's, which catches a bad Sitting image swapping a string";
  - §4.6.2 check sheet L561-562;
  - payload cuts L321-324: "the library may cut the queue at card boundaries (for example per engraving day)".
- **Problem:**
  - **The only independent anchor is 32 bits.** The sitting's full digest comes from the image under suspicion, so the sheet's 2 groups are the only honest comparison.
  - **EPD rejects that length.** EPD §6.6 item 4 (L961-981) explains why the display is 128 bits:
    - the attacker fixes one xpub and grinds the mk1 origin path and parent fingerprint, which "descriptors never verify";
    - with midstate reuse, each candidate costs 1-2 SHA-256 compressions;
    - so 32 bits falls in seconds to minutes on the offline computer's own CPU, while it shows "packing…" (inferred cost, from EPD's model);
    - EPD's verdict on short digests is that they "look like verification while being defeatable".
  - **What a ground swap costs.** Steel for a key the set does not hold. Heirs then recover a wallet with no coins, and the closing sitting cannot catch it because it runs in the same image. This was R9-M12's purpose, and the adopted fix does not deliver it.
  - **The online app cannot compute the digest it is asked for.** The digest covers `sealed`, `public_record_count` and the exact LF-joined record order (EPD L923-929). If the sitting cuts the queue "per engraving day", or orders records itself, the online app does not know which records each payload holds. Either its digest never matches, which teaches users that mismatches are normal (the failure EPD L951-956 warns about), or the user is told to compare something that cannot be computed.
- **Fix:**
  1. Write **all 8 groups** of each payload's digest on the check sheet, as EPD requires. That is 32 hex characters per payload; a 3of5-2heirs set most likely needs one payload (L321).
  2. The online app fixes each payload's records, their order and the cut in the plan, through one library call shared with the sitting. The sitting may not re-cut. "Per engraving day" becomes a choice made in the online app before the plan crosses.
  3. Say once that the comparison is with the **SeedHammer's** screen, never only the sitting's.

#### R10-I2. Same hardware: "removed or fully encrypted" misleads; a bad image still has routes to the online OS through the EFI System Partition and UEFI variables, and the drives and the engraver itself meet the online OS on that path

- **Where:**
  - §4.6.2 "Same hardware", L458-463: "the image mounts no internal disk … since a bad image would ignore that, step 1's card says the internal disk should be removed or fully encrypted";
  - §10.1 L1172-1176;
  - sitting drive L580-582;
  - §4.4 L235-238 ("on non-PD power it drops into BOOTSEL by itself").
- **Problem:**
  1. **Full-disk encryption leaves two routes out.** BitLocker, FileVault and LUKS all leave the **EFI System Partition** unencrypted. A live system can also write **UEFI variables** (efivarfs). The online OS reads both at its next boot. A bad image can therefore leave seed bits there for online malware to send out (inferred, general platform fact).
     - Only removing the disk closes the ESP route, and nothing closes the variable route on the same machine.
     - The user is told encryption is an equal choice. This is the same class of over-claim as R9-I2, on the path most first-time creators take.
  2. **"Stays with the offline computer"** is ambiguous when that computer *is* the online one. Nothing tells the user to unplug the sitting drive before booting the normal system.
  3. **A cable left in becomes a BOOTSEL session.** The SeedHammer drops into BOOTSEL on any non-PD port. On the same-hardware path, a cable left in during the reboot to the normal system gives the online OS a BOOTSEL session (B7-C1). One wrong cable at the wrong time does it, and nothing watches for it.
- **Fix:**
  1. **Reword:** "On the same computer, a bad image can still leave data where the normal system reads it: the boot partition and firmware settings. Removing the internal disk closes the first; nothing closes the second. Use a separate computer when you can." Drop "or fully encrypted" as a control. Encryption still protects the user's files from the sitting, so it may stay as advice for that. Mirror this in §10.1.
  2. **Same-hardware rule for the drives:** unplug the sitting drive and the SeedHammer before leaving the Sitting image, and never plug either in while the normal system runs.
  3. **The online app watches for a BOOTSEL device** (RP2350 BOOTSEL, Raspberry Pi USB vendor 0x2E8A, inferred). If one appears it says: "Unplug the SeedHammer now. It must never be connected while this computer runs its normal system. Run an image check before it next takes a seed." This guards against mistakes, not attackers, which is the right use for an honest app.

#### R10-I3. The "hardware write-protect switch" is unqualified; an SD card's lock tab is honoured by the host, so against a bad image it does nothing; nothing checks the switch is on

- **Where:** §4.6.2 L454 (Sitting stick "has a write-protect switch") and "Channels: one way only" L574-578 ("a plan drive with a hardware write-protect switch … only hardware stops a bad one"); §10.1 L1173.
- **Problem:**
  - **SD cards.** The most common media with a write-protect switch is the SD card. Its lock tab is a mechanical notch that the *card reader and host driver* sense and choose to obey; the card itself ignores it (inferred, SD physical-layer behaviour). A bad image ignores it too.
  - **USB sticks.** On USB sticks, whether the controller enforces the switch varies by product. R9-A I1's fix said so and gave the test to the plan; draft 11 dropped that caveat.
  - **A forgotten switch.** The spec does not ask the honest image to catch a switch left off. An honest kernel sees the block device's write-protect state (SCSI mode-sense WP, inferred), so the check costs nothing.
  - **The result.** The sentence "only hardware stops a bad one" is true. But the hardware the user buys may not be the kind it means, and the user cannot tell.
- **Fix:**
  1. Specify "a USB stick whose **controller** enforces its write-protect switch (the plan names tested models); never an SD card's lock tab".
  2. The honest sitting refuses a plan drive that reports writable: "Turn the stick's write-protect switch on, on the other computer, then insert it again." It refuses a Sitting stick likewise.
  3. Make "a new stick per crossing" the Guided default if the plan finds no model that is cheap and widely sold. It needs no special hardware, and the used sticks go on the abandon list.

#### R10-I4. Proportion: before seed 1 the creator now faces about nine pieces of engraver and image machinery, three of them irreversible or case-opening; parts can be cut without losing a control

- **Where:** §4.4 L226-293; §4.6.2 L440-482 and L574-587; §8.1 L1070-1076; step-1 card L468-482.
- **Problem:**
  - **The chain before seed 1** for a Guided first-time creator:
    1. a second computer, or an accepted risk (L447-453);
    2. a write-protected Sitting stick, with its signature and hash checked (L454-457);
    3. Secure Boot or T2 changes (L434-439; see M8);
    4. a write-protected plan drive and a third, sitting drive (L576-582);
    5. a CHIPID read and typed (L248-250);
    6. an irreversible OTP sitting whose two new steps are untested on any SeedHammer (L243-267, L263-265);
    7. a button that may require opening the case (L278-279);
    8. a provisioning code typed into the online app;
    9. a per-session image check whose code must be typed into the online app *before* step 3 opens (L1073-1076).
  - **The round trip.** On the one-computer path, step 9 of that list means: boot the Sitting image, run the check, boot the normal system, type the code, then start the seed sitting. Every resume repeats it (L270-271).
  - **The risk is to safety, not only patience.** A first-time creator who stalls here is likely to:
    - reach for the upstream runbook, which runs on the daily computer (B7-C1);
    - skip the plan drive's switch;
    - or abandon cold storage.

    Each control is sound alone. The sum has passed what a "set up once" product can expect a non-expert to finish.
- **What can be cut safely:**
  1. **Fold provisioning into the image check.** Provisioning ends with an image check (L257), and every image check reads the OTP state against the record (L287-288). So one passing image check already attests provisioning. Drop the separate provisioning code and its gate: step 3 needs only "an image check passed for this CHIPID". That removes one code and one gate.
  2. **Move the image-check gate onto the engraver.** The fork can compute the image-check code itself: it knows its own CHIPID (an OTP read) and the plan id typed at plan entry (L516-519). So the fork refuses seed words until the user types the code the offline computer showed. The online app collects that code later, with the plate codes, before mint, which is where the gate really bites. This removes the reboot round trip on the one-computer path. It is a skip guard either way: codes "guard against a skipped step, not against an attacker" (L522-523).
  3. **Re-weigh `KEY_INVALID` (inferred, for the plan).** The detection the image check gives does not depend on it. A rogue key burned into a free slot is visible in the button-BOOTSEL OTP read (L287-288), and the engraver is retired before any seed. `KEY_INVALID` only turns that denial of service into prevention. In exchange it:
     - makes the unit unable ever to take a replacement fork key (L245-246);
     - is the untested irreversible step (L263-265).

     `DISABLE_OTP_BOOT` should stay: it protects the check itself, since OTP-booted code could otherwise answer in the boot ROM's place (R9-A M7, inferred). Offer `KEY_INVALID` as Advanced hardening, or state why it is worth its cost.
  4. **One shopping list.** Step 1's card names every item once, with what it costs and why (M7). The user then learns the burden up front, not one gate at a time.
  5. **A fallback that is not upstream.** Every engraver failure row ends either in an action inside Refugium's flows or in "engrave public plates only; ms1 plates on another provisioned engraver". It never ends in upstream instructions.

### Minor

- **R10-M1. The codes hash "the CHIPID", but the online app gets 8 characters, and the spelling is unnamed**
  - **Where:** L248-250 (the user types the "last 8 characters"); L258 and L289 (the codes hash "the CHIPID"); L561 (check sheet).
  - **Problem:**
    - The online app cannot recompute a hash over 16 hex characters it was never given.
    - RUNBOOK L141-145 records two non-interchangeable spellings: `picotool info -a` prints `…3e8d6f46`, while the OTP-row form is word-reversed and ends `…0bf609f5`. Their last 8 characters differ, so a user who reads the CHIPID from a label or another tool types the wrong one.
  - **Fix:**
    - Define both codes over the 8 typed characters, or have all 16 typed.
    - Name the spelling: picotool's form, uppercase, without `0x`, which is also what `--ser` takes.
    - The fork, if it checks codes (I4 fix 2), uses the same spelling.
- **R10-M2. "Flash outside the image and the payload region is blank" fails honest units, and its next action cannot clear it**
  - **Where:** L284-286, L289-293.
  - **Problem:** an honest unit fails this check for several reasons.
    - `picotool load` erases only the sectors it writes (inferred). Factory-image bytes past the fork image's end (`0x10135300`, SYSW L524) therefore survive the first install.
    - The signed UF2 may carry an absolute block at `0x10ffff00` (SYSW L527, "must stay clear").
    - A unit that ever used Sealed Payload has data at `0x10E00000` (SYSW L526).
    - The payload region is random-filled after use (L316-317). That cannot be told apart from a hostile payload unless the fill is recorded.
  - **Effect:** "install the pinned image and check again" never clears any of these, so step 3 stays shut with an action that loops.
  - **Fix:**
    - Provisioning erases all of flash (except the top sector, if the plan says so) before installing.
    - The check's expected map lists each known region and its expected content: image, abs block, Sealed region blank, payload region either blank or matching the fill hash the sitting recorded on the sitting drive.
    - Before a secret session, the check writes a fresh fill and verifies it, so no record is needed.
- **R10-M3. The provisioning failure table is incomplete, and "retires the engraver" has no next step**
  - **Where:** L265-267.
  - **Missing rows:**
    - **Unexpected OTP state before any write:** a key in a slot nobody recorded, `KEY_INVALID` already set, or secure boot off. This is a used or tampered unit, and it must be refused *before* anything is burned.
    - BOOTSEL not seen.
    - Fork image load or verify failure.
    - The closing image check fails.
  - **Next actions to state:**
    - "Retired" should say: "This SeedHammer may still engrave public plates. ms1 plates need another provisioned SeedHammer; the guide links to buying one."
    - "A CHIPID that differs from the record refuses" needs one: "connect the provisioned engraver, or provision this one as a new engraver". The latter adds a CHIPID record in the online app.
  - **Over-strictness:** a partial `KEY_INVALID` write leaves a slot no worse than a retail unit's. If the image check still passes, retirement may be harsher than needed. Let the plan decide.
- **R10-M4. The image-check code cannot enforce "one continuous session"**
  - **Where:** L269-271 vs L289 and §8.1 L1075-1076 ("for this session").
  - **Problem:** the code hashes the plan id and CHIPID, so a resume reuses yesterday's code and the gate passes.
  - **Fix:** add a session number, shown by the online app and typed into the sitting ("session 2"), to the code's inputs. Or, with I4 fix 2, have the fork require a fresh code per power-on.
- **R10-M5. Holders' engraving: undefined code inputs, inherited risk, and an unspecified "engrave at the creator's sitting"**
  - **Where:** L239-242; L545-546; §4.6.3 item 2 L610-621; §8.1 step-9 bullets L1085-1093; step 2 L1059.
  - **Problem:**
    - **Undefined inputs.** A holder's image-check code hashes the plan id (L289), but holders have no plan (L545-546). At engraving time, before mint, they have no kit sheet either.
    - **Gate not mirrored.** §8.1's step-9 bullets do not list the holder codes L240 promises.
    - **Inherited risk.** The Guided default "engrave at the creator's sitting" puts a co-signer's or heir's seed into the creator's SeedHammer, under the creator's Sitting image. That may be the "on this computer" accepted risk, and the holder never ticked it.
    - **Unspecified flow.** Nothing says who types the holder's words, who looks away, or how the holder's letter is "entered first" (item 2) before a sitting that has not yet shown it.
  - **Fix:**
    - Define the holder code's input as a holder id the creator's app issues in the holder's plan, with the seat number.
    - List the holder codes in §8.1.
    - For a creator's-sitting holder:
      - the holder types their own words with the creator out of view (§4.6.2 rule);
      - the holder is told the creator's image route;
      - their letter comes from that sitting, so item 2's gate treats "engraving at the creator's sitting" as a third state.
- **R10-M6. The abandon list contradicts L587, and the provisioning record has no recovery path**
  - **Where:** L587 ("The abandon list names both drives") vs §8.2 L1118-1126 (only "the plan drive"); the provisioning record lives only on the sitting drive (L248-249, L581).
  - **Problem:**
    - If the sitting drive is wiped on abandoning one draft, or simply dies over the years, every later image check has no record to compare against. No failure row covers that.
    - The sitting drive also holds public strings that reveal the set, so it does belong on the abandon list.
  - **Fix:**
    - The abandon list adds "the sitting drive's files for this plan (wiped in a sitting); keep its provisioning record".
    - Make the provisioning record reconstructible from data held elsewhere: the CHIPID in the online app and on the check sheet, plus the fixed expected OTP state.
    - Add a row: "No provisioning record: type the CHIPID; the sitting rebuilds the record and runs a full image check."
- **R10-M7. Step 1's "What you will need" card does not list the new hardware**
  - **Where:** L468-482.
  - **Problem:**
    - The card omits:
      - the write-protected Sitting stick;
      - the write-protected plan drive (or several plain sticks);
      - the sitting drive;
      - the SeedHammer's USB-PD supply;
      - possibly a screwdriver to open the case (L278-279).
    - "An x86 computer (or a second computer)" (L469) is ambiguous now that a second computer is the recommended route (L447).
  - **Fix:**
    - List each item once, with a one-line reason.
    - Say "a second computer that has never been online with this one (recommended), or this computer if it is x86 (accepted risk)".
- **R10-M8. Booting the Sitting image on the daily computer can lock the user out of it**
  - **Where:** L434-439 (T2 "No Security"; Secure Boot off).
  - **Problem:** changing Secure Boot (PCs) or T2 security (Macs) on a Windows laptop with BitLocker or device encryption triggers a recovery-key prompt at the next Windows boot (inferred). Many first-time creators do not have that key. Nothing says to restore the settings afterwards either.
  - **Fix:**
    - Step 1's card says: "If this computer uses BitLocker or device encryption, have its recovery key before changing Secure Boot; restore the setting after the sitting."
    - Make the signed shim a v1 goal for the one-computer path.
- **R10-M9. The offered second-machine hash has no method and no failure action**
  - **Where:** L451-453 ("hash the written stick's partition on any second machine").
  - **Problem:**
    - A hybrid ISO written to a stick is not one partition. The hash must cover the stick's first N bytes, where N is the image size.
    - A first-time creator on Windows or macOS has no command for that.
    - Nothing says what a mismatch means.
  - **Fix:**
    - The guide gives N and the per-OS command, or the release ships a small verifier.
    - On a mismatch: do not boot the stick; write it again from another computer, or get it from a trusted person.
- **R10-M10. The SeedQR kit-note line does not let an heir decode it without a 2026 signer, and §14 does not carry it**
  - **Where:** L722-724; §14 item 13 L1340-1343.
  - **Problem:**
    - Decades on, a Coldcard Q or Jade may not exist. "Read it with a signer's camera" is then the only instruction.
    - §14 item 13 sends the codex32 sentence to the mr1 thread (mr1 has no QR text, verified by grep) but not the SeedQR sentence.
  - **Fix:**
    - Add: "it holds 96 digits, four per word, each the word's position (0-2047) in the English BIP-39 list; any offline QR decoder reads it".
    - Add the SeedQR sentence to §14 item 13.
- **R10-M11. Image-check failure rows: a flash mismatch is evidence of a BOOTSEL host, and the exposure scope is ambiguous**
  - **Where:** L289-293.
  - **Problem:**
    - The honest firmware never writes flash (L507), so a mismatch outside the payload region means some host had BOOTSEL. The row's only action is to reinstall. It should first ask whether any secret session ran since the last pass without a check (the resume rule). If one did, it treats those seeds as exposed, like the OTP row.
    - "Since its last passing check" should say that it includes the session that check opened.
  - **Fix:** add the question, and reword the OTP row: "every seed typed in any session from its last passing check on".
- **R10-M12. A plan drive with the switch left off is not caught**
  - **Where:** L576-579.
  - **Problem:** the user is told to set the switch "on the online computer after the plan is written". On the one-computer path the user reboots straight into the Sitting image with the switch still off, and nothing notices.
  - **Fix:** covered by I3 fix 2. The honest sitting reads the device's write-protect state and refuses until it is on. Listed separately because it is the cheapest guard in this review.

### Nit

- **R10-N1.** L258: the provisioning code hashes "the read-back state". The online app can recompute it only if the expected state is fixed, so name the fixed state the code commits to: fork key in slot 1, free slots invalid, `DISABLE_OTP_BOOT` set. A unit provisioned with the fork key in another slot then needs its own rule.
- **R10-N2.** Step 3's table row (L1060) says the image and boot keys are checked, but not that the provisioning code is in. §8.1 L1073-1075 has both. Align the two, or drop the provisioning code if I4 fix 1 is taken.
- **R10-N3.** L262-263: "a BOOTSEL host could load an official SeedHammer-signed release, which the image check refuses". Add "(flash mismatch row: reinstall the pinned image)" so the reader sees that the refusal has a way out.
