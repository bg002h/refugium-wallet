R7-B: 1 Critical / 4 Important / 11 Minor / 3 Nit

# R7 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 8

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 8 (1d542b4, 1061 lines). "Lnn" is a line of that file.
- **Ground truth:**
  - mr1 spec, `mnemonic-refugium/design/SPEC_refugium_mr1.md` (master 384a9a1). Read this round: the same-seed guardrail (L7773-7795, including "Reuse across separate alternatives of a split is allowed"); the passphrase fallback for the hot child's parent (L7601-7609, L9610-9612); `export`'s child declaration, "taken as child … on your word" when a cheap-wallet-only entry's child fills no seat (L12474-12510).
  - Delivery spec, `mnemonic-engrave/design/SPEC_encrypted_payload_delivery.md`. Read: §2.2 items 2, 4, 7, 9, 12 and 13; §2.3; §3.1; §4; §6.4 (record cap); §8 (passphrase); §9; §10.2.
  - mnemonic-engrave `design/RUNBOOK_custom_boot_key.md` (L32-49, L202-215) and `design/HARDWARE_INVENTORY.md` (L20-100), and `design/MNEMONIC-INTEGRATION.md` §5.
  - Coldcard firmware clone (3e32e32, v5.6.3): `docs/temporary-seeds.md` (L7-12, L71-79), `shared/version.py` L85-105 (`has_battery = False` on Mk4; `True` only on Q1), `docs/usb-batteries.md`, `docs/menu-tree.txt` L126-129 (Hardware On/Off > USB Port > Disable USB).
- **Previous round:** `UI-R6-B-ux-safety.md` (disposition in Part 1).
- **Owner rulings respected:** desktop first; creator first; Guided/Advanced/Manual; dashboard; sealed heir cards; Origin; D13; D14; USB delivery to the SeedHammer II in mnemonic-engrave's record format; one seed at several seats. The 12- vs 24-word question is not argued. Findings on the USB channel target the text as written ("the online app sends …", L212) and the safeguards around it, not the channel itself.

**Answer:**
- Draft 8 holds nearly all of R6-B. The side-by-side sitting is now split into words and export phases. Seed Vault is off by default. Results come back as result codes. Parentage is checked before the setup goes live. The compromise flow stops on the suspect computer. The waypoint is watched. The closing sitting can resume. Holder-made sealed seats are bound by machine. Holders' letters go in first.
- **One new Critical, introduced by the USB channel.**
  - Delivery means putting the SeedHammer in BOOTSEL on the computer D13 distrusts.
  - mnemonic-engrave's own runbook and inventory say that on such a unit the bootloader lets the host write OTP, and that boot-key slots stay free.
  - So a compromised online computer can enrol its own boot key and install signed firmware. That firmware then runs on the one device that sees every cold seed.
- **Two Importants are side effects of the R6 fixes:**
  - "The signer is unplugged" wipes a Coldcard Mk4 or Mk5 temporary seed, which is the default route for heir seeds.
  - The camera rule covers only the words phase. It does not cover engraving, the typed read-back, or the offline sittings.
- **Two more Importants:**
  - The SeedHammer has no custody or power-off rule, though it holds every seed for hours.
  - Sidebar Receive is not gated on step 9, so holder sittings can be skipped.

---

## Part 1. R6-B disposition

| R6 id | Verdict | Notes |
|---|---|---|
| I1 side-by-side seed sitting | **PARTLY HELD** | The words phase now has the lid closed or the camera covered (L417-419). The export phase follows (L437-441). A camera cover is on the step-1 card (L314). "Never sees a word" is qualified (L386-388). **Not held:** the rule covers neither the ms1 engraving nor the typed read-back of every ms1 string on the touchscreen (item 7, L458-462). It also misses Resume's View Secret (L475), the closing sitting and the other offline sittings (R7-I2). **Regression:** "the signer is unplugged" wipes Mk4/Mk5 temporary seeds (R7-I1). |
| I2 Seed Vault | **HELD** | Seed Vault is off by default (L451-454). Advanced adds a tick per seed, which gates step 8 (L453-454, L811). D-2 shows any seed left. The abandon list names it (L863). §10.3 agrees (L940-942). Coldcard's docs confirm that a temporary seed is "not persisted between reboots" and that Seed Vault is "AES-256-CTR encrypted with your master seed's key" in settings. |
| I3 unbound results and stale keys | **HELD, residuals** | Result codes (L341-352). Resume voids keys (L477-479, L819-820). Residuals: the plate code can be read off data the app already shows, and for passphrase seeds only the letter is checked (R7-M5). A failed run's detail cannot come back bound (R7-M6). |
| I4 parentage after live | **PARTLY HELD** | Parentage is now a closing run that gates step 8 (L511-519, L823-825). Spending Receive waits for the step-9 tick (L519, L793-794, L831). Not held for a **passphrase parent**: §4.6.5 L550-551 gives the child's own words in the parent's place, and mr then confirms nothing (R7-M1). |
| I5 compromise destinations and host | **HELD** | Only step (0) runs on the suspect computer, and the flow then stops (L707-712). Destinations are read from their own signers, and ticked in full against that signer (L722-725). Step (3) runs on the clean computer (L710, L744). |
| I6 waypoint untracked | **HELD** | L737-741: the waypoint is watched, D-1 and D-2 show it, and the kit notes name it. |
| I7 burden of the closing sitting | **HELD, residual** | The sitting resumes and can be split into sessions (L536-540, L811). The step-1 card gives typing volume and hours (L313-319). Residual: engraving hours are missing, and they are the larger figure (R7-M4). |
| I8 holder-made sealed seat bound visually | **HELD** | Typed seat-key xpubs are compared with the steel card in a run that has a result code (L554-558, L811). Residual for **creator-made** heir seeds: the text does not say the `--seat-lines` run reads the lines from the *printed* sheet (R7-M7). |
| I9 holder letter clashes | **HELD, residual** | L403-409 and §8.1 L817-818. There is no rule when both clashing holder seeds serve other setups (R7-M9). |
| M1 sealed heir `sc:` | HELD | L572-574. |
| M2 plate-only seeds | HELD, residual | L589-593 and §12 L978-980: power off after signing, and register again each time. The check sheet has a line for one member only (R7-M10). |
| M3 stop receiving, payer line | HELD | L716-721. |
| M4 destination (a) | HELD | L730-734 match mr. |
| M5 spending line | HELD | L369-373. |
| M6 policy check timing | HELD | L356-358 and step 4 L808. |
| M7 step 9 vs `current` | HELD | Step 9 L813 and §8.1 L829-830. |
| M8 accessibility | HELD | L320-324, §5.5. |
| M9 Jade PIN server gate | HELD | L182-183 and §14 item 5. |
| M10 "I don't know" | HELD | L398-399. |
| M11 holder reads from plate | HELD | L570-571. |
| M12 check sheet after step 9 | HELD | L366-368. |
| M13 load order | HELD | L444-446. |
| M14 quorum over whose devices | HELD | Step 2 (L806). |
| M15 codex32 note for heirs | HELD | L485-488. |
| N1 "seat key:" | HELD | §9 L875. |
| N2 address bits | HELD | L364-365. A new omission: the taproot prefixes `tb1p` and `bcrt1p` are missing (R7-N2). |
| N3 Jade address view | HELD | L195-200. |
| N4 node for the race | HELD | L710-712. |

**Regressions introduced by draft 8:**
1. **The USB channel adds a BOOTSEL connection between the SeedHammer and the online computer** (L212-224, step 6 L810), with no safeguard against OTP and firmware writes (R7-C1).
2. **"The signer is unplugged from the online computer"** (L419) power-cycles a Coldcard Mk4 or Mk5, which ends its temporary seed before the export phase (R7-I1).
3. "The seed sitting's small plan … may ride the same payload" (L222-223) cannot happen in that order. The plan is needed at step 3, but the card and mk1 strings exist only after the step-4 mint (folded into R7-C1 and R7-M3).
4. "so no seed reaches any computer" (L208-209) is new, and false for the offline computer (R7-M11).

---

## Part 2. New findings

### Critical

#### R7-C1. The USB channel puts the engraver that sees every cold seed in BOOTSEL on the distrusted computer, which can enrol its own boot key and install its own signed firmware

- **Where:** §4.4 "USB channel" (L212-224: "The online app sends the card and the mk1 strings to the SeedHammer II over USB … written while the machine is in BOOTSEL … the app erases the region … The seed sitting's small plan … may ride the same payload"); §4.1 app crates (L122); step 6 (L810); §4.6.2 "The plan comes first" (L337-340); §14 items 4 and 8.
- **Source facts (verified):**
  - **The host can write OTP.** RUNBOOK_custom_boot_key.md L46-49: the RP2350 has four boot-key slots and SeedHammer uses one. "driver/otp/ never writes OTP page locks, DEBUG_DISABLE, KEY_INVALID, or any BOOTSEL-disable flag … So PICOBOOT/OTP access over plain USB stays open on a sealed unit".
  - **Free slots and open pages are the normal state.** RUNBOOK L209-215: retail page locks decode to "`LOCK_BL=0` ('bootloader permits user reads and writes')". HARDWARE_INVENTORY.md L76-89 records a fork-provisioned unit: "`KEY_VALID = 0x3` (slots 0 + 1) … slots 1–3 empty" at receipt, so after the fork's own key, slots 2 and 3 are still free.
  - **Running firmware cannot attest.** Delivery spec §2.2 item 7: "No attestation to the operator of which firmware is running". MNEMONIC-INTEGRATION.md §5: "The version on screen proves nothing".
  - **Flash is readable.** Delivery spec §2.2 item 2: "`picotool save -a` extracts all of flash over USB".
- **Problem:**
  - **The attack.** D13's threat is a compromised online computer. In the flow as written, that computer gets PICOBOOT access to the SeedHammer at least twice per setup: the load at step 6, and the erase afterwards. With the plan-in-payload option it also gets access *before* step 3.
  - **What the attacker gains.** Over that access it can burn its own key hash into a free slot (`picotool otp load`, the same procedure the fork's own install uses) and load firmware signed with that key. Secure boot then runs it, and the screen shows whatever version line the attacker likes.
  - **What the attacker's firmware can do.** Every later seed sitting types every cold seed into that device: new setups, remakes, holders who "engrave at the creator's sitting", and "Load a seed from its plate" once the fork has it. The firmware can:
    - write the seeds to flash, for the next BOOTSEL read or erase;
    - engrave a subtly wrong ms1 plate;
    - report a planted seed's letter.
  - **Why nothing else catches it.** The closing sitting checks seeds against the card, not whether the engraver kept a copy. This is the one path in the product from the distrusted machine to every cold seed. The spec presents the USB step as handling public data only ("Seeds and ms1 strings never take this channel"), and that misses the point: the attack does not need the data, only the connection.
  - **The chronology is impossible.** The card and mk1 strings exist only after the step-4 mint, but the seed plan is needed at step 3. So "the same payload" means two loads, and the first one comes before every seed is typed.
- **Fix:**
  - **(a) Write the payload from the offline Sitting computer, never the online one.** The ruling fixes the USB transport and the record format, not the host. The plan drive already carries public data from the online app to the sitting. The sitting seals the card and mk1 strings (the `me seal` logic, linked as an app crate) and does the BOOTSEL load and the `erase -r`. The online app never sees the SeedHammer on USB. §4.4, the §4.1 app-crate list and step 6 change to match.
  - **(b) The seed plan is typed on the touchscreen.** It never rides a payload from the online computer. Drop L222-223 and the "or carried by the USB payload" clause in L339-340 and §14 item 8.
  - **(c) Make OTP lockdown a prerequisite (§14 item 5).** Fork provisioning must leave no writable boot-key slot (`KEY_INVALID` on the free slots, or OTP page locks with `LOCK_BL` set). The plan confirms the exact bits against the RP2350 datasheet (*inferred*: the runbook names the bits but does not test a lockdown). Step 1's card refuses an engraver whose provisioning state is unknown.
  - **(d) Verify the image before every seed sitting** on the offline computer: `picotool verify` against the reproducible fork build, which MNEMONIC-INTEGRATION §5 calls trustworthy because "the mask ROM does the reading". Also read the boot-key slots against the expected hashes. This is a step-3 precondition with its own result code.
  - **(e) State the rule in §4.4:** "The SeedHammer is never connected to the online computer."

### Important

#### R7-I1. "The signer is unplugged" ends a Coldcard Mk4 or Mk5 temporary seed before its export, and that is the default route for heir seeds

- **Where:** §4.6.3 item 4 (L417-419: "The signer is unplugged from the online computer"); item 5 (L437-441: "plugs it into the online computer, which exports"); item 6 (L447-451: a temporary seed "lives in RAM and is gone at the next power-off … made, typed, letter-checked and exported in one go").
- **Source facts (verified):**
  - Coldcard `shared/version.py` L90 sets `has_battery = False` for the Mk4/Mk5 build, and only Q1 sets it `True` (L105). A Mk4 or Mk5 runs on USB power alone.
  - `docs/temporary-seeds.md` L7-9 says a temporary seed is "held in COLDCARD RAM and not persisted between reboots".
- **Problem:**
  - On a Mk4 or Mk5, the words phase means unplugging from the online computer, which cuts power and destroys the temporary seed it was meant to protect. Re-plugging for the export phase brings up the master seed.
  - A user on a USB power bank still loses power when moving the cable.
  - Result: on the default heir-seed device the flow cannot reach its export. The user either remakes the seed forever, or improvises by keeping it plugged in with the lid open, which defeats the words-phase rule.
  - A Q, on batteries, works.
- **Fix:**
  - The load schedule knows each device's power. For a Coldcard without a battery, the words phase keeps the Coldcard **on the same USB cable** with the online computer's lid closed or its camera covered.
  - *Default*: also turn the port's data off during the words phase with Settings > Hardware On/Off > USB Port > Disable USB (menu-tree L126-129), and turn it back on for the export. Whether that toggle survives on a temporary seed without a reboot is *inferred*; the plan confirms it on hardware.
  - Otherwise a powered USB hub with a data switch will do.
  - State "a Coldcard Mk4/Mk5 has no battery: do not unplug it while a temporary seed is active". Remove "the signer is unplugged" as a universal step.

#### R7-I2. The camera and exposure rule covers only the words phase; engraving, the typed ms1 read-back and every offline sitting show or take cold secrets with no such rule

- **Where:**
  - §4.6.3 item 7 (L458-462: the user "types the plate's string from the steel on the touchscreen");
  - Resume (L473-476: Coldcard View Secret);
  - §4.6.5 Input (L529-534: each seed "read from its plate … or typed from its signer");
  - §4.6.6 "Load a seed from its plate" (L584-588: it "shows its BIP-39 words");
  - plate-only signing (L589-593);
  - the spending-line sitting (L372);
  - §4.6.2 "The offline computer" (L304-312).
- **Problem:**
  - The words phase closes the online computer's lid only while a seed is made and typed. The rule is lifted when the SeedHammer "shows the letter" (L418-419).
  - Item 7 then engraves every ms1 plate, about 20 minutes a plate by the delivery spec's §2.2 item 13 figure. During it the steel holding the seed lies on the desk, and its full ms1 string is typed on the touchscreen. Meanwhile the user goes back to the online computer, lid open, for each export.
  - The offline sittings show BIP-39 words on the offline computer's screen or take them from a signer's screen. Nothing says where the online computer, or a phone, is at that time.
  - The threat R6-I1 raised (a webcam at arm's length) applies to all of these. An ms1 string read off the steel is the seed.
- **Fix:**
  - One rule in §4.6.2, "**Where secrets are shown**", applied by name in item 7, Resume, §4.6.5 and every §4.6.6 sitting.
  - Whenever words, an ms1 string or an ms1 plate are visible or being typed:
    - the online computer is closed or its camera covered and turned away;
    - phones are out of the room or face down;
    - an engraved ms1 plate is turned face down once its read-back is done.
  - Move item 7's engraving and read-back into a final words phase. That means no export phase interleaved with it, and the online computer stays closed until the last ms1 plate is checked and the SeedHammer is powered off (R7-I3).

#### R7-I3. The SeedHammer holds every cold seed for hours with no custody or power-off rule, though its own spec says its wipe is not a control

- **Where:** §4.6.3 item 7 (L463-465: "The SeedHammer holds the words in memory until every plate is checked"); §4.6.2 "Secrets in memory only" (L333-336: it erases only "this setup's data", which is public results); step 3 (L807).
- **Source facts (verified, delivery spec):**
  - §2.2 item 9: "**SWD reads SRAM directly**: no passphrase … the screensaver does not help".
  - §2.2 item 12: programs other than Sealed Payload, "manual word entry" included, "may leave seed material resident in SRAM and in the frame buffer with no wipe at all, indefinitely". The operating rule is: "do not walk away from a powered machine, and power it down when you are done".
  - §2.2 item 13 and §2.3: "a plate in progress is not protected by anything … Do not start one you will walk away from".
  - Item 16: in the current fork build "the wipe does not reach every copy" (about 12 K of residue).
- **Problem:**
  - Draft 8 keeps the whole set in the engraver's memory from the first seed to the last plate check. That is several seeds plus remakes, interleaved with the export phases, then about 20 minutes of engraving per ms1 plate: hours.
  - Nothing tells the user:
    - not to leave the machine;
    - to lock it at plate swaps;
    - to power it off at the end.
  - The step-6 USB load starts with a BOOTSEL entry, which is a reset, not a power-off. Whether SRAM survives that reset and is readable over PICOBOOT is *inferred*, not verified. If it is, and with R7-C1's host in place, a seed sitting followed by step 6 hands residue to the distrusted machine.
  - A first-time creator will reasonably read "erase this setup's data" as "the seeds are gone", which is exactly the misreading item 12 warns of.
- **Fix:**
  - The seed sitting's screen and guide carry the delivery spec's operating rule verbatim in substance:
    - "Do not leave the SeedHammer while it holds a seed, or while it cuts an ms1 plate";
    - "Power it off (unplug its supply) when the last ms1 plate is checked".
  - The plate result code is accepted only after the user ticks "SeedHammer powered off".
  - Any later USB connection (from the offline computer, per R7-C1) starts from a powered-off machine.
  - If the fork implements the seed sitting inside the Sealed Payload program's discipline (wipe each seed once its plate is checked, idle wipe), say so in §14 item 8, and still keep the power-off rule.

#### R7-I4. Sidebar Receive is not gated on a setup's step 9, so the holders' sittings, which mr requires "before the first deposit", can be skipped

- **Where:** §7 "Receive (sidebar, per setup)" (L788-791); §8.1 (L826-830: holder sittings "gate step 9"; "Step 9 offers an address only …"); §4.6.5 Holders (L570-580: "These gate step 9"); step 8 makes the setup live (L812).
- **Problem:**
  - Every holder gate in draft 8 is attached to *step 9*:
    - a sealed heir's `--seat-lines` run;
    - an open heir's or co-signer's kit run and `sc:` read-aloud;
    - the holder's plate check.
  - Step 8 makes the setup live and puts it in Setups. Sidebar Receive (L788-791) only requires a member registered on a quorum and "Show on signer". It says nothing about step 9 having passed, or about holder sittings being outstanding.
  - An impatient creator with a holder who has not run their sitting can therefore deposit from the sidebar. The co-signer's or heir's seed is then never shown to match the card, and the loss surfaces at signing or decades later at the heir deadline.
  - The step-9 address tick and the deadline sheet are skipped the same way.
- **Fix:**
  - A setup's Receive (sidebar, D-2's "Move the excess" destination, and any destination offered in §7) opens only after that setup's step 9 has passed.
  - While a holder sitting is outstanding, it shows the same disabled reason as step 9, naming the holder.
  - State it in §8.1 as a gate on *every* address of the setup, not only on step 9.

### Minor

- **R7-M1. Parentage of a passphrase parent is not checked, though §4.6.4 says it is** (§4.6.4 L513-514 vs §4.6.5 L549-551).
  - Problem:
    - §4.6.4 has the closing sitting derive the child "with the parent's passphrase (`hot_child`)".
    - §4.6.5 says that until item 11 "a hot child's parent with a passphrase is given as the hot child's own words, as mr says".
    - mr then confirms nothing for a cheap-wallet-only entry: "the declaration rests on the letter and is unconfirmed … taken as child <len>/<i> of seed <letter> on your word" (mr1 L12505-12509).
  - Fix: say that the parentage run uses `hot_child` with the typed passphrase whatever `verify` takes (`hot_child` already takes it, §4.1 L115), and that the `verify` runs use mr's fallback only for seating. Or, until item 11, refuse a passphrase parent in Guided.
- **R7-M2. The delivery passphrase is 12 BIP-39 words shown on the online computer and typed on the SeedHammer's seed keyboard** (§4.4 L215-216; delivery spec §8: "A 12-word BIP-39 mnemonic … The UI must not imply otherwise"; §2.3: "must never be stored with the machine").
  - Problem:
    - The product teaches "seed words never appear here" (L280-288) and keeps the check sheet off BIP-39 for that reason (L353-354).
    - It then shows 12 BIP-39 words on the distrusted screen, to be typed into the same keyboard as the seeds.
    - Written on a sticky note, they sit with the machine. Found in papers decades later, they read as a seed.
  - Fix:
    - Head the screen "Delivery code: not a seed, unlocks one engraving job";
    - say "type it from this screen; do not write it down";
    - a code is single-use, and the abandon list names any paper copy;
    - with R7-C1(a) it is shown by the sitting instead.
- **R7-M3. Payload limits and step-6 mechanics are unstated** (§4.4, step 6 L810).
  - Problem:
    - A payload holds at most 24 records in total and `ct_len <= 8191` bytes (delivery spec §6.2 and §6.4).
    - A load needs BOOTSEL on laptop power, then moving the cable to the 20-28 V PD supply to engrave (§4).
    - Each payload has its own passphrase.
    - A plate re-engraved after a step-7 failure needs a new payload after the erase.
    - A Manual template or a large set may need several payloads.
  - Fix: the library splits the queue into payloads within the caps; step 6's guide states the BOOTSEL/PD sequence, one code per payload, and the erase after each; step 7's "re-engrave plate X" builds a new one.
- **R7-M4. "What you will need" omits engraving hours, the biggest time cost** (L313-319).
  - Problem: the delivery spec gives about 21 minutes for one cut (§2.2 item 13). At a similar rate (*inferred* for public plates), the ~58 public plates of `3of5-2heirs` (§14 item 6) are about 20 hours of engraver time, plus the ms1 plates in the seed sitting.
  - Fix: the card shows engraving hours per sitting from the library's plate count, and step 6 shows the remaining time.
- **R7-M5. The plate result code is guessable, and checks only the letter for passphrase seeds** (L345-349).
  - Problem:
    - `<letter>-<fp>` is built from the letter and fingerprint the online app already holds from the export, and fingerprints are shown on registration screens (L201-203). A user can type it without doing the read-back.
    - For a passphrase seed only the letter is compared.
  - Fix: derive 4 words from a hash of (plan id, letter, no-passphrase fingerprint). The SeedHammer and the offline computer hold the plan id from the plan. For passphrase seeds, have the export also report the no-passphrase fingerprint (Coldcard shows it before the passphrase is applied; *inferred*) or accept the letter-only code and say the closing sitting covers it.
- **R7-M6. A failed closing run cannot report *what* failed through a 4-word code** (L350-352, L566-568, step 7 L811).
  - Problem: the online app can recompute codes only for outcomes it can enumerate. The failure mapping ("re-engrave plate X", "type the hot child again", "back to step 4") needs the failing seats or plates.
  - Fix: a failure line is typed as text (it unlocks nothing, so it needs no binding) together with the run's failure code, and the online app maps it. Only "pass" codes open gates.
- **R7-M7. A creator-made heir seed's `--seat-lines` run does not say its lines are read from the printed kit sheet** (L545-546, L558, L564-565).
  - Problem:
    - "For heir seeds the creator made, the `--seat-lines` run above does it" binds sheet to card only if the run's "seat key:" lines are typed from the printed sheet.
    - If they come from the plan drive, the printed sheet is bound only by the visual "Kit sheets" comparison.
    - An heir decades later then checks against an unverified line, and a mismatch reads as a lost seed.
  - Fix: state that every `--seat-lines` run in the closing sitting takes its lines typed from that kit's printed sheet, as the holder-made case does.
- **R7-M8. One seed at several seats: nothing shows what the seed now guards, and mr allows reuse across separate alternatives** (§4.6.3 item 3 L410-416, step 2 L806; mr1 L7790-7791: "Reuse across separate alternatives of a split is allowed").
  - Problem:
    - The guardrail stops reuse within one threshold only.
    - A seed at a quorum seat and at an heir or co-signer seat passes, so whoever holds that one plate or device holds keys on two paths. An heir's kit may then carry a quorum key; whether mr's kit refusals catch every such case is *inferred*.
    - Losing the seed costs several seats at once.
  - Fix: step 2 shows per seed "This seed signs for: <paths, with dates>; whoever holds plate <L> holds all of these". Guided refuses a seed across two holders' roles (for example heir and quorum) unless mr's kit check already does.
- **R7-M9. Holder clash rule gap** (L406-409).
  - Problem: there is no rule when both clashing existing holder seeds serve other setups.
  - Fix: *default*: the seed with fewer funded setups makes way, with a move plan for those setups, and the text says what the user loses.
- **R7-M10. Plate-only signing ticks "against the check sheet", which has a line for one member only** (L589-593).
  - Problem: a later spend or move from another member has no check-sheet line.
  - Fix: say that each such registration takes its line from an address-check sitting (L598-599), and have the move/spend guides plan it.
- **R7-M11. "so no seed reaches any computer" is false** (§4.4 L208-209).
  - Problem: the closing sitting, the fallback, the spending-line sitting and "Load a seed from its plate" all put seeds on the offline computer.
  - Fix: say "no cold seed reaches the online computer".

### Nit

- **R7-N1.** L345-346: "first 8 hex of the … master fingerprint". A BIP-32 fingerprint is 4 bytes, so 8 hex is all of it. Say "the master fingerprint (8 hex)".
- **R7-N2.** L364-365: the prefix list has `bc1p` but not `tb1p` or `bcrt1p`, which the Advanced `-tr` presets produce on signet, testnet and regtest. List every HRP and witness version, or say "after the `1` separator and the witness-version character".
- **R7-N3.** L417-419: "open it again when the SeedHammer shows the letter". The letter appears while the signer may still show the words (Jade during creation). Say "when the signer has left its words screen and the SeedHammer shows the letter".
