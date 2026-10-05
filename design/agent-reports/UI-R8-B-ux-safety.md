R8-B: 1 Critical / 2 Important / 10 Minor / 4 Nit

# R8 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 9

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 9 (49d19b5, 1180 lines). "Lnn" is a line of that file.
- **Ground truth read this round:**
  - mr1 spec (`mnemonic-refugium` master 384a9a1): `--accept-12-word` (L132, L369); "before the first deposit" (L5531, L9627-9632).
  - mnemonic-engrave (ba03958), read-only:
    - `design/SPEC_systemwide_payloads.md` ("SYSW"): §1 decisions 2, 5 and 9 (L29-46, L138-139); §3.2 session store, "Lifetime is the process … no idle wipe" (L254-306); §4 region `0x10D00000` (L515); §5.3 cap 32,734 (L642); §5.4 digest rules (L720-836); §5.5 wipe is a host overwrite and "the firmware never writes flash" (L840-890, D10 L1593); delivery `picotool load --verify -t bin -o 0x10D00000`, "machine in BOOTSEL, laptop power" (L934-955); §7 verification is never forced (L1170-1225).
    - `crates/me-cli/src/sysw/wire.rs` L1-75: `MAX_SECTION_LEN` = 32,734; no record-count constant. `sysw/mod.rs:888` fills a section with as many records as fit (*inferred*: so no 24-record cap).
    - `SPEC_encrypted_payload_delivery.md` ("EPD"): §2.2 items 2, 4, 7 and 9 (L50-85); §4, "the app cannot run on laptop power. BOOTSEL does run on bus power" (L446-451); §4.1 "Wipe is a host command" (L453-460); open item 4, BOOTSEL is "its permanent provisioning channel" (L2183-2186).
    - `RUNBOOK_custom_boot_key.md`:
      - "Steps 1–3 write to one-time-programmable memory. They cannot be undone" (L21-25);
      - three free slots, and `driver/otp/` never writes `KEY_INVALID` or page locks (L46-52);
      - "drafted 2026-07-26, not yet executed on hardware" (L3);
      - adapted from a "third-party community guide" (L55-62);
      - retail `LOCK_BL=0` (L205-215).
    - `HARDWARE_INVENTORY.md` L80-89. `MNEMONIC-INTEGRATION.md` L89-95: "`picotool verify` … is trustworthy because the mask ROM does the reading".
  - Coldcard (scratchpad `cc`, 5.6.3):
    - The USB toggle is live with no reboot: `flow.py:136` and `actions.py:2452-2463` (`disable_usb()`/`enable_usb()`). It is reachable under Settings > Hardware On/Off with no temporary-seed predicate (`flow.py:190-192`).
    - The Q's QR scanner routes an `ms1` QR to `import_codex32_as_secret` (`decoders.py:72-78`, `ux_q1.py:1000-1003`). For the `ms` HRP, `stash.py:79-81` asserts a 16-, 32- or 64-byte payload, so a Refugium 17- or 33-byte payload fails with "Failed to import".
- **Owner rulings respected:** D1-D16 as written; one seed at several seats. The offline host for the USB channel (D16, the author's *default*) is taken as written. The findings target what it now depends on.

**Answer:**
- Draft 9 holds all of R7-B. The SeedHammer is never on the online computer, and the plan is typed. The Coldcard stays on its cable. One rule says where secrets are shown. There is a final words phase, a power-off rule, step-9 gating of every address, and better result codes.
- **One new Critical.** The offline Sitting computer is now the only USB host of the SeedHammer and its only image checker. It already takes every cold seed in the closing sitting. Yet nothing says where its live image comes from or how it is checked. The default way to get it is through the online computer that D13 distrusts. That one gap reopens B7-C1 and adds an exfiltration route through the plan drive.
- **Two Importants:**
  - The plate result codes vanish at the power-off that must come before they can be typed. Nothing carries them, and a lost code has no way back.
  - The OTP lockdown that step 1 "requires" has no step, no procedure and no machine check. The online app cannot see the engraver's state, and the procedure is irreversible and untested on hardware.

---

## Part 1. R7-B disposition

| R7 id | Verdict | Notes |
|---|---|---|
| C1 SeedHammer in BOOTSEL on the online computer | **HELD, residuals** | (a) Payload sealed and written by the offline computer (L233-238, step 6 L919, §4.1 L128). (b) Plan typed on the touchscreen (L266-267, L402-405). (c) OTP lockdown as a prerequisite (L224-228, §14 item 5 L1135). (d) Image check before each seed sitting, with a result code (L229-232, step 3 L916). (e) The rule is stated (L218-223). **Residuals:** the lockdown has no procedure or machine check (R8-I2). The fix moves all trust onto the Sitting image, which has no stated provenance (R8-C1). |
| I1 Mk4/Mk5 unplug | **HELD** | The signer stays on its cable, with the guide line (L499-505). USB data off by default, *inferred*; Coldcard source confirms the toggle is live with no reboot (`actions.py:2452-2463`) and reachable with a temporary seed. Item 5 turns data back on (L525-526). |
| I2 camera rule scope | **HELD** | §4.6.2 "Where secrets are shown" (L385-391) names the words phase, engraving, Resume, the closing sitting and every §4.6.6 sitting. A final words phase is added (L548-550), and the hot child is covered (L597-599). Small contradiction for the hot child (R8-N1). |
| I3 SeedHammer custody, power-off | **HELD; regression** | Operating rule verbatim, power-off tick, later USB from a powered-off unit (L392-401, item 7 L557-558, §14 item 8 L1162-1163). **Regression:** codes are shown only on the SeedHammer and accepted only after it is off (R8-I1). |
| I4 sidebar Receive not gated | **HELD** | §7 L894-897 and §8.1 L941-943. What happens when a holder never runs their sitting is not said (R8-M5). |
| M1 passphrase parent | HELD | L610-613. |
| M2 delivery code | HELD | L258-261. Remaining issue: multi-day engraving (R8-M3). |
| M3 payload limits and mechanics | HELD, residual | Queue, cycle steps and re-engrave payload (L249-257). Residual: the caps cited are Sealed Payload's, so cycles are overcounted for the systemwide container (R8-M2). Step 6's failure table has no payload rows (R8-M4). |
| M4 engraving hours | HELD | L367-370. The final words phase cannot be paused, and the card does not say so (R8-M6). |
| M5 plate code guessable | HELD | L410-417. Shown only after read-back; hashed over the plan id and the fingerprint. |
| M6 failure detail | HELD | L420-422. |
| M7 `--seat-lines` from the printed sheet | HELD | L659-661. |
| M8 one seed, several roles | HELD | L492-495. |
| M9 holder clash | HELD, residual | L482-484. The remedy is a funds move, which is costly (R8-M9). |
| M10 plate-only check sheet | HELD | L694-697. |
| M11 "no seed reaches any computer" | HELD | L215. |
| N1 fingerprint hex | HELD | L411. |
| N2 address prefixes | HELD | L437-439. |
| N3 words-phase reopen | HELD | L497-499. |

**Regressions introduced by draft 9:**
1. **Power-off before code entry** (L397-400 with L413, L548-550, L563-564): the result codes have no carrier (R8-I1).
2. **"Step 1's card refuses an engraver whose provisioning state is unknown"** (L227-228, L370-371) is a gate the online app cannot evaluate, since the engraver never connects to it (R8-I2).
3. **The offline computer is now the SeedHammer's only host and checker** (L218-232). The unstated provenance of the Sitting image was a gap before. It is now the gate on every cold seed (R8-C1).
4. The payload queue cites Sealed Payload's 24-record and 8191-byte caps for the systemwide container (L249-253), whose section cap is 32,734 bytes (R8-M2).
5. L402-405 lists the SeedHammer's plan as "the number of seeds and the letters already in use". L414 and §14 item 8 also need the plan id (R8-N2).

---

## Part 2. New findings

### Critical

#### R8-C1. The Refugium Sitting image is the trust root for every cold seed and now for the SeedHammer, but nothing says how it reaches the offline computer or how it is checked; by default it passes through the online computer D13 distrusts

- **Where:**
  - §4.6.2 "The offline computer" (L352-360: "the project ships a reproducible minimal live image, Refugium Sitting");
  - §4.4 L218-232: "only the offline Sitting computer ever connects to the SeedHammer"; "The offline computer verifies the flash image … and reads the boot-key slots";
  - §4.4 L233-238 and L263-265 (payload writer);
  - §4.6.2 "Channels" (L448-454);
  - §4.6.5 Input (L628-634: seeds typed in; "Typed public strings are saved to the drive");
  - step-1 card (L361-371);
  - D16 (L80).
- **Source facts (verified):**
  - `picotool verify` "is trustworthy because the mask ROM does the reading" (MNEMONIC-INTEGRATION L94-95). But the *verdict* is computed and shown by the host that runs picotool.
  - The free boot-key slots are writable from any BOOTSEL host (RUNBOOK L46-52).
  - BOOTSEL is the engraver's "permanent provisioning channel" (EPD L2183-2186).
  - A non-PD supply drops the unit into BOOTSEL on its own (EPD L446-451).
- **Problem:**
  - Draft 9 rightly moved the SeedHammer off the online computer. The result is that one machine, the offline computer booted from the Sitting image, now does all of this:
    - it takes every cold seed and passphrase in the closing sitting (§4.6.5), in "Load a seed from its plate", and in the spending-line sitting;
    - it is the only USB host of the engraver that sees every cold seed;
    - it is the only judge of that engraver's image and boot keys (L229-232);
    - it writes the payloads.
  - The spec never says how a first-time creator gets the image onto a stick, or how anyone checks it. The obvious route is to download and write it on the computer they have, which is the online computer. Earlier rounds noted that for most creators the offline computer *is* that computer, rebooted (R5-B L83). D2's reproducibility helps only someone who checks a hash on a machine they trust, and the product names none.
  - A compromised online computer that writes or touches the stick controls the image. A tampered image can then:
    1. ignore its own network refusal (L377-384 is a self-check);
    2. report "image check pass" for the SeedHammer while burning its own key into a free slot and loading its own signed firmware. That is exactly B7-C1, one hop later, and the result code carries the lie into step 3;
    3. write every seed typed in the closing sitting onto the plan drive, which the flow sends back to the online computer for the next plan (L448-454, L633-634);
    4. if the offline computer is the online hardware, write seeds to its internal disk for the online OS to pick up at next boot.
  - None of this is visible to the user. Every later check (result codes, closing runs) runs inside the tampered image. This is the one path from the main threat to every cold seed. Draft 9 made the path decisive, because the image now also guards the engraver.
- **Fix:**
  - **(a) A provenance step for the image** (§4.6.2, the step-1 card, §14 item 5):
    - The stick is made on a computer other than the online one where possible.
    - Its image is checked against a signed release hash. The signing key's fingerprint comes from a source the online computer does not control, for example the printed Recovery manual of a previous verified release, or a second device.
    - A stick with a write-protect switch is used, and kept write-protected except when it is written.
    - The guide says plainly that a stick written on the online computer is only as trustworthy as that computer.
    - *Default*: ship the hash in the step-1 card, *and* tell the user to confirm it on a second device. A hash shown by the online app alone is not a check.
  - **(b) Make the plan drive one-way.** A drive the sitting has mounted read-write never goes back to the online computer. Results already come back by typing (L451-452). Saved public strings for resume go on a **sitting drive** that stays with the offline computer. The online app writes each plan to a freshly formatted plan drive, and the sitting mounts that one read-only. This removes the exfiltration route even when the image is bad.
  - **(c) Same-hardware rule.** When the offline computer is the online hardware, the image never mounts internal disks and uses no swap. The step-1 card says that a separate computer is the stronger choice, and why (firmware-level compromise survives a reboot; *inferred* likelihood low).
  - **(d) State the residual in §10.1:** every sitting trusts the Sitting image. Name the image's hash in the kit notes, so an heir decades later boots the same image or one checked the same way.

### Important

#### R8-I1. The plate result codes exist only on the SeedHammer's screen, but are accepted only after the SeedHammer is powered off and the online computer reopened; nothing carries them, and a lost code has no way back

- **Where:**
  - §4.6.2 L397-401: "The plate result codes are accepted only after the user ticks 'SeedHammer powered off' … on the SeedHammer they are gone at that power-off".
  - L410-417: the code is shown "only after that plate's typed read-back passes".
  - §4.6.3 item 7 L548-550: "the online computer stays closed until the last ms1 plate is checked and the SeedHammer is powered off".
  - Item 9 L563-564.
  - Step 3 L916.
  - §8.1 L928-929: mint waits for every code.
- **Problem:**
  - The order the spec requires is:
    1. engrave each plate and read it back;
    2. the SeedHammer shows that plate's code;
    3. keep the online computer closed through every plate;
    4. power the SeedHammer off;
    5. open the online computer and type the codes.
  - Every code has therefore left the only screen that showed it before the only field that takes it is open. For a 5- to 7-seed set that is 20-28 words, held only in the user's head or on unnamed paper.
  - The spec names no carrier. It does not name the word list for the plate code either: the closing-run code names the check-sheet list (L418), the plate code names none.
    - If the words are BIP-39, they are written next to steel seed plates and later read as a seed.
    - If they are written nowhere, they are lost.
  - **No route back:**
    - A lost or mistyped code cannot be reshown. The seeds are gone from the SeedHammer at power-off, and an heir or plate-only seed now lives only on its plate (item 8).
    - No sitting is defined that recomputes a plate code. The §4.6.6 "Plate re-check" returns only "verified <date>".
    - Mint stays disabled ("names the letters still missing"), with no next action short of remaking the seed and its plate.
- **Fix:**
  - The plate code uses the check-sheet word list (disjoint from BIP-39). The user writes each one **on the check sheet** as it appears, in a row the sheet reserves per letter. Item 7 and the step-3 guide say so.
  - Or, preferably, the SeedHammer shows one **summary screen** of every letter's code before the power-off prompt, and the user copies it then.
  - Define the way back: a plate re-check in a sitting (offline computer, or the fork once it loads plates) recomputes the *same* plate code from the plan id and the plate. The disabled mint reason offers it: "Lost the code for <L>? Re-check plate <L> in a sitting".
  - After mint the codes have no use, and the abandon list can say so.

#### R8-I2. The OTP lockdown that step 1 requires has no step, no procedure and no machine check; the online app cannot know the engraver's state, and the lockdown is irreversible and untested on hardware

- **Where:**
  - §4.4 L224-228: "Fork provisioning leaves no writable boot-key slot … Step 1's card refuses an engraver whose provisioning state is unknown";
  - step-1 card L370-371: "an engraver whose OTP lockdown is confirmed";
  - image check L229-232: it reads "the boot-key slots against the expected hashes";
  - §14 item 5 L1135-1136.
- **Source facts (verified):**
  - The runbook's OTP steps "cannot be undone, reverted, or cleared" (RUNBOOK L21-25).
  - It is "not yet executed on hardware" (L3) and adapted from a "third-party community guide" (L55-62).
  - A retail unit arrives with `KEY_VALID = 0x1` and slots 1-3 empty (HARDWARE_INVENTORY L86-87). So every creator's engraver needs the fork key burned before anything else.
- **Problem:**
  - **Nobody performs it.** "Fork provisioning" names no actor, step or host. A creator with a retail unit must burn a boot key and invalidate slots: an irreversible procedure from an untested runbook. Step 1 refuses them and gives no next action.
  - **Nothing checks it.** The online app never sees the engraver (L218). So "refuses an engraver whose provisioning state is unknown" can only be a user tick, which is the skippable kind of gate. The pre-sitting image check compares the *used* slots with expected hashes. It does not say that it checks the free slots are invalid or the pages locked. A unit that was never locked down passes it.
  - **Ongoing host discipline is unstated.** The rule "only the offline Sitting computer ever connects" says nothing about firmware updates, or about powering the unit from a computer port. Upstream habit is a daily computer, and a unit on non-PD power drops into BOOTSEL (EPD L446-451).
  - **Costs left unsaid.** Invalidating the free slots means the unit can never take another signing key. If the fork's key is lost or rotated, the engraver can run only images signed with keys already enrolled.
- **Fix:**
  - Add a **provisioning sitting** on the offline computer (Sitting image, §4.6.6), done once per engraver:
    - burn the fork key if absent;
    - invalidate the free slots, or lock the pages (bits confirmed against the datasheet);
    - read everything back;
    - show the irreversibility warning first;
    - return a result code that step 1 accepts.
  - Keep it a §14 prerequisite until the runbook has run on hardware.
  - The pre-sitting image check also asserts the lockdown bits (free slots invalid, or `LOCK_BL` set), not only the used-slot hashes.
  - §4.4 adds two rules:
    - "Fork firmware updates run only through the offline computer";
    - "Power the SeedHammer only from its own USB-PD wall supply, never from a computer port."
  - Step 1 says what lockdown costs: no new signing key, ever.

### Minor

- **R8-M1. A Coldcard Q scanning an ms1 plate's QR lands in Import Codex32, and an ms1 QR is the seed in one photo** (§4.4 L274-278; §4.6.3 "Never Import Codex32" L575-583; §4.6.2 L385-391; §13 "camera read-back of plates" is *later*).
  - **What the Q does.** The Q is the obvious "signer with a camera" (L276-277). Its "Scan any QR" routes `ms1` to `import_codex32_as_secret` (`ux_q1.py:1000-1003`), and fails with "Failed to import" for a 17- or 33-byte payload (`stash.py:79-81`). So it is a dead end, not a wrong wallet. The heir is still left with no reader.
  - **No reader in v1.** The offline computer's camera route is §13 "later". So in v1 nothing named can read a plate's QR, which contradicts L276-277.
  - **One photo is enough.** Any photo of an ms1 plate's QR captures the seed with no transcription.
  - **Fix:**
    - name the reader for each plate type in v1, or say the QR waits for §13;
    - extend "never Import Codex32" to "never scan an ms1 plate's QR on a Coldcard";
    - add to the "where secrets are shown" rule and the kit notes: "an ms1 plate's QR code is the seed: never photograph it; store the plate covered".
- **R8-M2. Payload cycles are counted with Sealed Payload's caps, not the systemwide container's** (L249-253).
  - **The caps.** SYSW raised `MAX_SECTION_LEN` to 32,734 bytes (`sysw/wire.rs`). No record-count cap was found (*inferred* from `sysw/mod.rs:888`). So a ~58-plate public set likely fits one payload.
  - **Why it matters.** Overstating the cycles inflates the step-1 burden and adds BOOTSEL connections.
  - **Fix:** cite the systemwide caps only. The library computes the cycles from them.
- **R8-M3. One delivery code per payload session vs about 20 hours of engraving across days** (L254-261; SYSW §3.2 "Lifetime is the process").
  - **The problem.** Each power-off of the SeedHammer ends the session, so the next day needs the code again. The sitting "never prints it" and the user must "never write it down". The spec does not say whether the offline computer keeps it. If it does not, the payload cannot be opened and must be re-sealed and rewritten.
  - **Fix:** the sitting keeps each payload's code on its drive until that region is overwritten. The code guards public data only, so keeping it is safe. The guide says "you will type this code again each day you engrave".
- **R8-M4. Step 6's failure table has no payload rows** (step 6 L919; only "engraver disconnect, jam or power loss").
  - **Missing rows:**
    - SeedHammer not seen in BOOTSEL (for example, a PD-capable computer port boots the app instead; *inferred*);
    - `picotool load --verify` mismatch;
    - delivery code refused after the ~31 s KDF;
    - payload unreadable or not admitted (mr1 records before the port);
    - wipe write failed.
  - **Fix:** add the rows, each with a next action.
- **R8-M5. A holder who never runs their sitting blocks every address of the setup forever, with no stated way out** (§8.1 L935-943; §7 L894-897).
  - **The problem.** The gate is right, but the disabled reason only names the holder. The way out exists: retire the live, unfunded setup (§8.2 L962-963) and create again with a seed the creator makes or another holder. The text does not offer it.
  - **Fix:** the disabled reason adds "If <holder> cannot run their sitting: retire this setup and create it again (Recovery manual)".
- **R8-M6. The final words phase cannot be paused, and the card says "you can stop after any run"** (L365-367; item 7 L548-558).
  - **The problem.** From the set check to the last ms1 read-back and power-off, the user may not leave the machine. Stopping loses every unengraved seed, whose keys are then voided and exported again (Resume). That stretch is about 21 minutes of cutting plus a 75-character read-back per seed: some 2-3 hours for 5-7 seeds.
  - **Fix:** the step-1 card and step 3 show it as one unbroken block of about H hours, needing the user present throughout, with the cost of stopping.
- **R8-M7. The image check is scoped to "every seed sitting"; other SeedHammer sittings that take secrets are not named** (L229-232; §4.6.6 L687-699: "Load a seed from its plate" and "Plate re-check", once the fork has them; a holder engraving "at the creator's sitting", step 2 L915).
  - **Fix:** "before any sitting in which the SeedHammer takes a secret", and the same result-code gate for each.
- **R8-M8. A holder's own engraver carries none of the SeedHammer rules** (step 2 L915: "they need an engraver"; §4.6.5 Holders L673-683).
  - **The problem.** A holder who engraves their own ms1 plate on their own SeedHammer gets no lockdown, image check, "never on an online computer", power-off rule or camera rule. Their seed guards an heir path or a co-signer seat.
  - **Fix:** the holder's plan and guide carry §4.4's engraver rules and §4.6.2's sitting rules, or the holder engraves at the creator's sitting.
- **R8-M9. The holder-clash remedy moves funds** (item 2 L482-484).
  - **The problem.** "The one with fewer funded setups makes way, with a move plan for those setups" means moving funded coins to admit a new setup. Draw rules are also missing (equal funded counts).
  - **Fix:** first offer cheaper options (a different holder for this setup, or a creator-made seed for that seat). State the tie-break. Show the move's cost (fees, sittings, plates) before the user chooses.
- **R8-M10. §8.1 omits the new gates** (L924-945).
  - **What is missing:**
    - step 3's precondition, the image check and its code (step 3 row L916);
    - step 1's lockdown requirement;
    - the Seed Vault tick before step 8 (L543-544, step 7 L920).
  - **Why it matters.** §8.1 is the list an implementer gates from, so a missing gate is a skippable check.
  - **Fix:** list all three.

### Nit

- **R8-N1.** L385-391 vs L597-599. The rule says the online computer is closed whenever words are on a signer. The hot child must then be typed into that computer from the signer's screen. Carve out the hot child explicitly ("the hot child's words may be shown with the camera uncovered, since this computer holds them anyway; the parent's words never").
- **R8-N2.** L402-405: the SeedHammer's plan lists "the number of seeds and the letters already in use". L414 and §14 item 8 L1154-1155 also need the plan id. Add it here.
- **R8-N3.** L263-265: "with its per-platform access rules". Only the Sitting image writes payloads, and it is Linux. Say "on the Sitting image (and on any other offline OS the plan supports)".
- **R8-N4.** L233-238 and L400-401 say the sitting "erases the region". For the systemwide container this is `me sysw wipe`, a random-fill image written by `picotool load` (SYSW §5.5, L846-890), not `picotool erase -r`. Use "overwrites the region (random fill)", which is also the stronger claim SYSW allows.
