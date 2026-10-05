R9-B: 0 Critical / 3 Important / 12 Minor / 4 Nit

# R9 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 10

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 10 (2e8859f, 1258 lines). "Lnn" is a line of that file. New text was located with `git diff 49d19b5 2e8859f`.
- **Ground truth read this round:**
  - mnemonic-engrave (read-only clone):
    - `RUNBOOK_custom_boot_key.md`:
      - L3, "not yet executed on hardware";
      - L178-181, BOOTSEL is entered by holding "the button on the control board while connecting USB … physically labelled **reset**";
      - L118-145 and L286-289, every irreversible write is bound to the board's CHIPID (`--ser`), because "a wrong-but-plausible device answers these reads with exactly the values you expect".
    - `HARDWARE_INVENTORY.md` L60-100:
      - retail units show `secure boot: 1`, `debug enable: 1`, `KEY_VALID = 0x1`, `KEY_INVALID = 0`;
      - two units had the fork key burned in slot 1 on 2026-09-17, with slot 0 left valid "so official SeedHammer firmware remains a recovery path";
      - "after it runs fork firmware, #1 and #2 render an identical version line", so units are told apart only by CHIPID or the enclosure label.
    - `SPEC_systemwide_payloads.md` §5.4 (L717-787): the public-section digest is a hash of the public records under the `MNEMBLOB/pub/v1` label. It is compared "once per payload" at load. §5.4 names the funds-loss case: "an attacker swaps an `mk1` for one encoding *their* xpub … and the operator engraves a steel backup of a wallet they do not control".
  - Coldcard (scratchpad `cc`):
    - **Scan Any QR.** `scan_anything` (`shared/ux_q1.py:938-1003`) takes a SeedQR as `'words'` (`shared/decoders.py:24-101`):
      - with `tmp` it calls `set_ephemeral_seed_words`;
      - on a Q with no seed (`flow.py:454, 484`, `arg=(True, False)`) it calls `commit_new_words`, which makes it the master.
      - So the Q restores the right (no-passphrase) wallet from a SeedQR, as L299-300 says.
    - **Public strings.** md1/mk1/mr1 strings fall through `decode_short_text` to `'text'` (`decoders.py` tail, "catch-all as text"). The Q only shows them on screen.
- **Owner rulings respected:** D1-D16 as written; one seed at several seats; the offline host for the USB channel. The two *pending* items are reviewed as text only: cleartext public payload until overwrite, and SeedQR on ms1 plates.

**Answer:**
- Draft 10 holds R8-B well. The Critical's four parts are all present:
  - a provenance section for the Sitting image;
  - a one-way plan drive;
  - a same-hardware rule;
  - a residual line in §10.1.
- Both Importants have real text:
  - **Plate codes:** a summary screen, a check-sheet row per letter, and a way back for a lost code.
  - **Engraver:** a provisioning sitting with its irreversibility stated, a button-entered image check, and gates in §8.1.
- No Critical remains. Three Importants remain, and two of them sit inside the Critical's own fix:
  - The image "check" happens on the computer that writes the stick, which for most creators is the online computer. The second device only confirms the *number*. Guided neither makes the stronger route the default nor records which route was taken.
  - The "one-way" plan drive rests on a *software* read-only mount, which a bad image ignores. Yet L510-511 and §10.1 now claim "even a bad image has no route out". Failure detail typed as free text is a second covert channel.
  - Nothing installs the fork firmware on a retail unit. The image check, provisioning and fork update all have no failure path. A blocked creator will fall back on the upstream or runbook route, which runs on the daily computer. That reopens B7-C1.

---

## Part 1. R8-B disposition

| R8 id | Verdict | Notes |
|---|---|---|
| C1 Sitting image provenance | **PARTLY HELD** | (a) Provenance: L391-398 (stick made elsewhere where possible, write-protect switch, signed hash confirmed on a second device, honest guide line). (b) One-way plan drive and sitting drive: L505-515. (c) Same hardware: L399-402. (d) Kit notes name the hash (L403-404); §10.1 residual (L1095-1096); §14 signed release process (L1214-1215). **Residuals:** the hash comparison runs on the writing computer, so on the default path it is no check (R9-I1). The read-only mount is enforced by the image it distrusts, so "no route out" is false (R9-I2). My own R8 fix (b) carried that flaw. |
| I1 plate codes lost at power-off | **HELD** | Summary screen before the power-off prompt, a check-sheet row per letter, check-sheet word list, "letter plus 4 words", a lost code recomputed in a plate re-check, the disabled mint reason offers it, no use after mint (L460-474, §4.6.6 L764-766). Residual: the check-sheet contents list (L483-493) does not name the codes (R9-M2). |
| I2 OTP lockdown has no step | **HELD, residuals** | Provisioning sitting with the warning first, `KEY_INVALID` on free slots, read-back, `DEBUG_DISABLE`/BOOTSEL-disable never set, result code into step 1, gaps stated (L232-243). Image check reads the flags and OTP-boot bits (L251-252). Standing rules: updates only via the offline computer, PD wall supply only (L228-230). §8.1 step-1 gate (L995-996). **Residuals:** no step installs the fork firmware, and provisioning, image-check and update failures have no next action (R9-I3). The BOOTSEL route for provisioning is not named and the board is not bound by CHIPID (R9-M3). The gate sits at step 1, earlier than needed (R9-M11). |
| M1 ms1 QR on a Coldcard Q | **HELD (pending)** | ms1 plates carry SeedQR, never an `ms1` QR (L297-300). Verified: the Q imports a SeedQR as words. Readers in v1 named (L301-303). "QR is the seed" rule (L304-305, L435-436). Residual: the kit-note line still describes only codex32 (R9-M8). |
| M2 payload caps | HELD | L274-278: 32,734-byte cap, no record cap, never split one card. |
| M3 delivery code across days | **MOOT** | No delivery code exists: the payload is cleartext and checked by digest (L266-273). A related residual is that cleartext stays in flash for a day or more (R9-M6). |
| M4 step-6 failure rows | HELD | L988: BOOTSEL not seen, verify mismatch, digest mismatch, payload refused, overwrite failed. |
| M5 holder never runs sitting | HELD | §7 Receive L962-964 offers "retire this setup and create it again". |
| M6 final words phase unbroken | HELD | L414-417. The generic "you can stop after any run" at L410 still sits beside it (R9-N3). |
| M7 image-check scope | HELD | L244: "before any sitting in which the SeedHammer takes a secret". |
| M8 holder's own engraver | **PARTLY HELD** | Rule stated (L230-231), but no gate or code covers a holder's provisioning or image check (R9-M9). |
| M9 holder clash | HELD | L544-548: cheaper choices first, tie-break, cost shown. |
| M10 §8.1 gates | HELD | L995-999, L1004-1007. |
| N1 hot child carve-out | HELD | L439-441. |
| N2 plan id in SeedHammer plan | HELD | L454-455; §14 item 8 L1233. |
| N3 writer platform | HELD | L284-285. |
| N4 overwrite, not erase | HELD | L271; §8.2 L1047. |

**Regressions introduced by draft 10:**
1. **"Even a bad image has no route out"** (L510-511, §10.1 L1095-1096). This is an over-claim: the read-only mount is the image's own promise (R9-I2).
2. **"Never a computer port"** (L228-230) contradicts the image check (L245-246) and every payload cycle (L279-280), which put the SeedHammer on the offline computer's port on bus power (R9-M1).
3. **The check-sheet contents list** (L483-493) omits the plate codes that L465-466 now writes there (R9-M2).
4. **"The guide says not to leave a payload loaded"** (L272). A one-payload set takes a day or more of engraving (L274-276, L411-413), so the guide cannot be followed (R9-M6).
5. **New result codes with undefined inputs.** The provisioning and image-check codes (L237-238, L252-253, §8.1 L995-999) have none the online app can recompute (R9-M3).

---

## Part 2. New findings

### Critical

None.

### Important

#### R9-I1. The image "check" is run by the computer that writes the stick; on the default path that is the online computer, so the check is theatre, and Guided neither steers to the stronger route nor records which route was taken

- **Where:**
  - §4.6.2 "Getting it" (L391-398): "The image is checked against a signed release hash; the signing key's fingerprint and the hash are printed on step 1's card **and** confirmed on a second device … since a hash shown by the online app alone is not a check";
  - "where possible" (L391-392);
  - "What you will need" (L405-406: "an x86 computer (or a second computer)");
  - §10.1 L1095-1096;
  - §14 item 5 L1214-1215.
- **Problem:**
  - **What the second device confirms.** A phone confirms that the *published hash value* matches the one the online app displays. It does not confirm that the *bytes on the stick* match that hash.
  - **Where the real comparison runs.** Hashing the download or the written stick happens on the computer that writes it, and so does checking the signature. For most first-time creators the offline computer is the online one rebooted (R5-B), and that computer also downloads and writes the stick.
    - A compromised online computer hashes the honest file, writes a tampered one, and reports a match.
    - Or it shows the right hash beside a wrong check.
    - The phone step then adds confidence without adding protection, which is the "misleading text" failure: the card calls the image "checked".
  - **The guide line is not enough.** L396-398 says it plainly ("only as trustworthy as that computer"). But it is a guide line, not a choice the user makes. Guided does not:
    - ask which computer wrote the stick;
    - make the stronger route the default;
    - tell a one-computer creator that the residual applies to *them*.
  - **What a bad image can do.** Every cold seed passes through this image: the closing sitting, Load a seed, provisioning, payloads. It can also engrave public plates whose strings differ from the card while its own closing runs pass. Heirs then hold steel for a wallet the set does not control (SYSW §5.4's own funds-loss case; see R9-M12 for the cross-check). Draft 10 states that residual in §10.1 but gives the user no way to avoid it on the common path.
- **Fix:**
  1. Reword "checked": the check is only as good as the machine that runs `sha256`/`minisign` on the **written stick**. The second device confirms the number, not the bytes.
  2. In Guided, step 1 asks how the stick will be written. Three answers:
     - **"on another computer"**: recommended; any computer the online one has never touched, for example a cheap used laptop that then becomes the offline computer. It downloads, verifies and writes.
     - **"a stick from a trusted person"**: they verified it.
     - **"on this computer"**: allowed, with the residual stated as an accepted risk the user ticks. The tick is recorded in the profile and named in the kit notes.
  3. Where a second computer is not possible, offer a read-back on a different device than the writer. For example, hash the written stick's partition on any second machine.
  4. In §10.1, say that the residual is *largest* on the one-computer path.

#### R9-I2. The "one-way" plan drive is enforced by the image it is meant to contain; "even a bad image has no route out" is false, and typed failure detail is a second covert channel

- **Where:**
  - §4.6.2 "Channels: one way only" (L505-515): "which the sitting mounts **read-only** (`noexec,nodev,nosuid`) … a drive a sitting has mounted read-write never goes back … so even a bad image has no route out";
  - §10.1 L1095-1096 ("why the plan drive is one-way");
  - result codes L477-479 ("A failed run's detail … is typed as text");
  - L514-515 ("wipe both drives").
- **Problem:**
  - **The read-only mount is a software promise.** A tampered image can:
    - mount the plan drive read-write;
    - write seed material into unallocated blocks, slack space or a hidden file;
    - leave the FAT looking untouched.
  - **The drive still returns.** The plan drive is reused for the next plan, and "freshly formatted" is done *by the online computer*. A format does not erase blocks, and malware reads the raw device before formatting it. So R8-C1's exfiltration route is still open in exactly the case the rule targets: a bad image. The same flaw was in my R8 fix (b).
  - **Typed failure detail.** "A failed run's detail (the failing seats and plates) is typed as text" is free text, carried by the user's keystrokes into the online computer. A bad image can fail a run on purpose and show "detail" that encodes seed bits as plausible seat and plate labels. Pass codes cannot carry data, because the online app recomputes them. Free-text detail can.
  - **The sitting drive.** "Wipe both drives" does not say where. Wiping the sitting drive on the online computer sends it back, which breaks the rule.
- **Fix:**
  1. **Make the one-way rule physical.** Either:
     - the plan drive has a hardware write-protect switch, set *on the online computer* after the plan is written and before it goes near the offline computer (the same kind of stick §4.6.2 already asks for the image); or
     - plan drives are single-use and never return (cheap, but tedious).

     The guide says why: "the offline computer must not be able to write it".
  2. **Restate the claim.** "A read-only mount stops an honest image writing by accident; the switch stops a bad one." Mirror this in §10.1.
  3. **Failure detail as a pick list.** Failure detail is entered by picking from the plan's own seats and plates (a fixed menu the online app builds), never free text. Unknown detail maps to "run the sitting again".
  4. **Wipe the sitting drive in a sitting.** It is wiped on the offline computer, never on the online one. The abandon list (L1046) says the same.

#### R9-I3. Nothing installs the fork firmware on a retail SeedHammer, and the provisioning sitting, the image check and fork updates have no failure path; a blocked creator falls back on the daily-computer route that B7-C1 closed

- **Where:**
  - §4.4 provisioning (L232-243): "burns the fork's key if absent, marks every free boot-key slot `KEY_INVALID`, and reads back …";
  - rules (L228): "fork firmware updates run only through the offline computer";
  - image check (L244-254): "verifies flash … against the **signed** image";
  - §8.1 L995-999;
  - step 3 L985.
- **Source facts (verified):**
  - A retail unit runs SeedHammer's factory image under secure boot (HARDWARE_INVENTORY L64-70).
  - The runbook's own flow is burn, then build, sign and flash (RUNBOOK L21-25, steps 4-6). It runs from a developer machine (`nix develop`, L14-17), which for a creator is the daily computer.
- **Problem:**
  1. **No first install.** Provisioning burns the key, but no step flashes the fork's signed image. A freshly provisioned unit still runs SeedHammer's factory firmware, so it **fails** the image check and step 3 stays shut. The spec offers nothing to do next.
     - "Updates" are routed through the offline computer, but the *first* install is not an update.
     - The documented way to do it (mnemonic-engrave's runbook and quickstart) runs on a developer machine.
     - A first-time creator who follows the only instructions that exist connects the SeedHammer in BOOTSEL to the online computer. That is exactly B7-C1.
  2. **No failure rows:**
     - **Image check.** A mismatch can mean a benign stale file, an old official release, or an attack. The OTP state can also differ from the record: a key or flag the creator did not burn. Today step 3 just stays shut. Nothing says:
       - re-flash from the offline computer and check again (flash mismatch only);
       - retire the engraver, never type a seed into it again, and treat every seed typed into it since its last passing check as exposed (OTP mismatch);
       - with a remake plan if a set is not yet funded, or a move if it is.
     - **Provisioning.** A partial OTP write is irreversible, so it needs its own row. Examples: the key is burned but `KEY_INVALID` fails, or the read-back differs.
- **Fix:**
  1. The provisioning sitting ends by **installing the fork's signed image** from the Sitting image, which carries it (see R9-M10 on pinning). Then it runs the image check. Its result code covers all three: key, flags, image.
  2. §4.4 says plainly that upstream's and the runbook's flashing route on a daily computer must not be used for a Refugium engraver.
  3. Give the image check and provisioning a failure table, each row with a next action and with the exposure rule above. Provisioning re-reads the OTP state before each irreversible write, as the runbook does (L170-176).

### Minor

- **R9-M1. The power rule says "never a computer port", but the image check and every payload cycle run on the offline computer's port**
  - **Where:** L228-230 vs L245-246 and L279-280. The image check holds BOOTSEL "while connecting it to the offline computer"; a payload cycle "writes in BOOTSEL on bus power".
  - **Problem:** a careful user reads "never a computer port" and refuses step 6, or concludes the rule is loose.
  - **Fix:** "powered only from its own USB-PD wall supply, except while connected to the offline Sitting computer for an image check, provisioning or a payload write; never on any other computer's port".
- **R9-M2. The check-sheet contents list omits the plate codes**
  - **Where:** the list at L483-493 vs L465-466 ("in a row the sheet reserves per letter").
  - **Problem:** the sheet is "written by hand", so nothing reserves a row unless the guide draws one. The list is what the guide will print.
  - **Fix:**
    - add "each creator-made seed's plate code, one row per letter, written from the SeedHammer's summary screen";
    - say the codes may be crossed out after mint.
- **R9-M3. The provisioning and image-check result codes have no defined inputs; the board is not pinned by CHIPID**
  - **Where:** L237-238, L251-253; §8.1 L995-999. RUNBOOK L118-145 and L286-289 (verified): CHIPID is "the only discriminator".
  - **Problem:**
    - The online app never sees the engraver, so it can recompute these codes only from data it has. With no inputs defined, the code is effectively a constant, which one forum post makes skippable.
    - The image check compares against "the provisioning record". That record is not bound to a board and has no stated home.
    - Neither sitting says it enters BOOTSEL by the button.
  - **Fix:**
    - Provisioning reads the CHIPID, pins it in the provisioning record (sitting drive, plus the CHIPID's last 8 characters on the check sheet), and binds every OTP write with `--ser`.
    - The code hashes the CHIPID with the fork key hash (provisioning), or with the plan id (image check). The user types the CHIPID's 8 characters into step 1 once, which is public.
    - Both sittings use the button route and refuse a different CHIPID.
- **R9-M4. Image-check freshness across a multi-session seed sitting**
  - **Where:** §8.1 L998-999 ("for this sitting"); Resume L632-639.
  - **Problem:**
    - The seed sitting can stop and resume on another day (L632).
    - Nothing says whether a resumed session needs a new image check.
    - Nothing says what custody the SeedHammer needs between the check and the first typed word.
  - **Fix:**
    - The check is valid for one continuous session in the user's custody.
    - Any resume, and any time the unit was out of sight or connected to anything, needs a new check first. Resume says so.
- **R9-M5. The image check verifies the image, not the whole flash (*inferred*)**
  - **Where:** L247-252.
  - **Problem:**
    - `picotool verify` against a UF2 covers that image's ranges.
    - An RP2350 can boot from a partition table, with A/B images (*inferred*: not read in SeedHammer's layout). A second image could sit elsewhere in flash, such as an older official SeedHammer-signed release that slot 0 still accepts. So could a stale or hostile payload at `0x10D00000`.
  - **Fix:**
    - The check also reads the partition table, if any.
    - It confirms that flash outside the image and the payload region is blank or matches the release.
    - It confirms that the payload region is wiped before a secret sitting.
    - The plan confirms the layout.
- **R9-M6. "Not to leave a payload loaded" cannot be followed for a one-payload set**
  - **Where:** L270-272 vs L274-276 and L411-413. A `3of5-2heirs` set is one payload and "a day or more of engraver time". The *pending* choice is not argued.
  - **Problem:**
    - The cleartext strings stay in flash overnight at least.
    - The guide forbids exactly that and gives no rule for the night.
  - **Fix:** either
    - say what to do between engraving days: the SeedHammer stays in the creator's custody, unplugged, and the payload is overwritten if it will be out of custody; or
    - let the library cut the queue into per-day payloads at card boundaries (mk1 plates and card copies may sit in different payloads; one card's chunks never split).
- **R9-M7. The camera rule has no same-hardware form**
  - **Where:** L432-436 vs L399-402.
  - **Problem:** when the offline computer *is* the online hardware, "the online computer is closed, or its camera covered" is impossible during a sitting on it.
  - **Fix:** "When the sitting runs on the online computer's own hardware, cover its camera and microphone anyway (the stated firmware residual)".
- **R9-M8. The kit-note line beside each ms1 plate still describes only codex32**
  - **Where:** L641-649; QR L297-305 (*pending* SeedQR).
  - **Problem:** an heir decades later with a damaged plate meets a QR, and the note does not say what it holds.
  - **Fix:** if SeedQR is adopted, the line adds:
    - which form it is (standard digit SeedQR or CompactSeedQR);
    - that it gives the 24 words and no passphrase;
    - that it is read by a signer's camera, never a phone.

    The mr1 thread owns the wording, with §14 item 13.
- **R9-M9. A holder's own engraver has rules but no gate**
  - **Where:** L230-231; step 2 L984; §4.6.5 Holders L739-749.
  - **Problem:**
    - A holder who engraves their own ms1 plate on their own SeedHammer must run an irreversible provisioning on their unit, plus an image check, for someone else's setup.
    - Neither feeds any result code, so the rule is unenforced.
    - The burden is not shown in step 2.
  - **Fix:**
    - The holder's plan lists both sittings, and their result codes join the holder's step-9 gate.
    - Or Guided defaults holders to "engrave at the creator's sitting" and shows the cost of the alternative.
- **R9-M10. The image check's reference is "a key-specific file the user carries"; nothing pins which file**
  - **Where:** L248-250; "fork firmware updates" L228.
  - **Problem:**
    - If the Sitting image accepts any carried signed file as both update and reference, a compromised online computer that supplies the file can substitute an older official SeedHammer release. Slot 0 stays valid (L239-241), so it boots and the check passes.
    - The spec says "only the image check catches it", but as written the check would not.
  - **Fix:**
    - The Sitting image release pins the expected fork image hash, or a list of accepted hashes.
    - The image check refuses an image whose signature is by slot 0.
    - An update brings a new Sitting image release, or a signed manifest the Sitting image verifies.
- **R9-M11. Step 1 gates on an irreversible OTP burn before the user has a plan**
  - **Where:** §8.1 L995-996; the step-1 card L417-418.
  - **Problem:**
    - Step 1 is network and preset. A creator trying signet first, or still choosing a preset, must burn OTP on the engraver before seeing step 2's seed and plate counts.
    - Provisioning is needed only before step 3.
  - **Fix:**
    - Step 1's card names provisioning.
    - The gate moves to step 3, next to the image check.
- **R9-M12. The payload digest is only compared with the image that packed it; the online app could supply an independent one**
  - **Where:** L266-269; SYSW §5.4: the digest is a hash over the public records (`MNEMBLOB/pub/v1`), so any copy of the library computes it from the strings.
  - **Problem:**
    - The comparison catches corruption, not a bad image that swaps a string. That is SYSW's own funds-loss case: steel for a wallet the user does not control.
    - The closing sitting cannot catch it, because it runs in the same image.
  - **Fix:**
    - The online app computes the same digest from the card and mk1 strings it minted. The user writes its first 2 groups on the check sheet.
    - At load, the user compares the SeedHammer's digest with **both** the sitting's and the sheet's.
    - This costs one line and closes the bad-image, wrong-plate path for public plates.

### Nit

- **R9-N1.** L245-246 "holds the BOOTSEL button". On the unit the runbook used, it is "physically labelled **reset**" on the control board (RUNBOOK L178-181). Name the label, and say where the button is, or that the case must be opened, once the plan confirms it.
- **R9-N2.** L394 "printed on step 1's card". The card is shown by the online app. Say "shown on step 1's card", or print it, but either way it is the online app's copy.
- **R9-N3.** L410 "you can stop after any run" now sits beside the unbroken final words phase (L414-417). Scope it: "(except the final words phase)".
- **R9-N4.** L403-404: kit notes name the image's hash "so an heir boots the same image". They should also say where a copy of the image is kept, and that the plates do not depend on it: any codex32 decoder plus md/mk tools suffice (L645-648). The heir recovery journey is §13, but the kit note is v1.
