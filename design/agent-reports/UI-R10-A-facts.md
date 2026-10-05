R10-A: 0 Critical / 2 Important / 9 Minor / 8 Nit

# R10 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 11 (a3a32f8)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 1343 lines. "Lnn" is a line of that file at a3a32f8.
- **Ground truth read this round:**
  - mr1 spec `mnemonic-refugium/design/SPEC_refugium_mr1.md` at 384a9a1 ("mr1 Lnn").
  - mnemonic-engrave at ba03958:
    - `design/SPEC_systemwide_payloads.md` ("SYSW");
    - `design/SPEC_encrypted_payload_delivery.md` ("EPD");
    - `design/RUNBOOK_custom_boot_key.md` ("RUNBOOK");
    - `design/HARDWARE_INVENTORY.md` ("HWINV");
    - `crates/me-cli/src/sysw/{mod.rs,pubhash.rs,wire.rs}`.
  - Firmware clones:
    - Coldcard 3e32e32, tag `2026-09-30T2026-v5.6.3`;
    - Jade 9432657;
    - SeedHammer II upstream ea4b65b.
  - RP2350 OTP: pico-sdk `otp_data.h`, the copy in the session scratchpad.
- **Not fetched this round:** the RP2350 datasheet, the bootrom source, the SD Association Physical Layer specification and the UEFI specification (the proxy returned 403 last round). Claims resting on them are marked **(inferred)** or "general platform fact".

**Answer.** Draft 11 holds almost every R9-A finding and every factual R9-B finding. Most of its new text checks out against source:
- `DISABLE_OTP_BOOT` and its precedence;
- the RBIT-3 rows;
- CHIPID binding through `--ser`;
- the `DEBUG_DISABLE` reason;
- Standard SeedQR and what each reader does;
- Coldcard's "Failed to import";
- the cleartext systemwide container.

No Critical. Two Importants:

1. **The online app cannot compute the payload digest from "the strings it minted" alone.** The digest is a hash over the payload's exact ordered record list and its record count. It therefore depends on how the sitting orders and cuts the queue, and on the mr1 record form, which does not exist yet. Unless the online app fixes each payload's record list, its number will not match, and users learn that digest mismatches are normal. That is the failure EPD §6.6 warns about.
2. **Removing or encrypting the internal disk does not close the same-hardware route out.** A bad image on the online computer's own hardware can:
   - write UEFI NVRAM variables, which the online OS can read;
   - write the unencrypted EFI system partition, which the next online boot runs.

   Neither is "firmware-level compromise". Both are ordinary capabilities of any root process.

The Minors include three fact problems in the new provisioning and image-check text:
- the planned button test cannot tell a BOOTSEL button from a reset button;
- `KEY_INVALID` is burned before the fork image has been shown to boot, which spends the runbook's only recovery for a bad key slot;
- the provisioning step never states the OTP state it expects to find first.

---

## Part 1. Disposition

### R9-A

| R9-A id | Verdict | Notes |
|---|---|---|
| I1 "no route out" false | **PARTLY HELD** | (1) Claim replaced: "A read-only mount stops an honest image writing by accident; only hardware stops a bad one" (L574-575). (2) Plan drive with a hardware write-protect switch, or a new stick per crossing (L575-578). But the *inferred* note on whether a stick's controller honours the switch was dropped (R10-M8). (3) Same hardware: L458-463 now says a bad image would ignore the mount rule. Its remedy "removed or fully encrypted" does not close the route (R10-I2). (4) Failure detail is a pick list (L541-544). The key record is called "checked" (L583-584), but no check is defined (R10-M9). (5) §10.1 residual line: L1172-1176. |
| M1 Standard SeedQR | **HELD** | L343-348: Standard named, the Q cannot read Compact, a new fork layout, the QR encoded from the held words with vectors. §14 item 8 L1320-1324 lists the layout, the summary screen and the word list. |
| M2 Jade cannot read public QRs | **HELD** | L349-351. |
| M3 Import Codex32 reason | **HELD** | L713-716. Residual: version naming (R10-N1). |
| M4 power rule | **HELD** | L235-238. |
| M5 provisioning gate | **HELD** | L263-265 and §14 item 5 L1291-1293 gate on a Pico 2 rehearsal and then one SeedHammer. HWINV is cited for the burns already done (L252-253). All three copies are written and read back (L254-255). Residual: ordering (R10-M2). |
| M6 `DEBUG_DISABLE` reason | **HELD** | L259-261. Matches EPD L2183-2187 and EPD L72-78. |
| M7 OTP boot | **HELD** | L253-254 sets `DISABLE_OTP_BOOT`. That makes the boot-order question moot. |
| M8 button label and route | **PARTLY HELD** | The label and the code's name are given (L272-274), and the plan confirms the wiring (L276-279). The distinguishing test is wrong as written: a held reset button also keeps the app from starting (R10-M1). The fault is in R9-A's own proposed test. |
| M9 hash off the online computer | **HELD** | L443-457: three routes; the hash is taken on the written stick. Residual: "partition" (R10-N5). |
| M10 code inputs, CHIPID | **HELD, residual** | CHIPID is read, pinned, and binds every OTP write; 8 characters are typed (L248-250, L258, L280, L289). The online app has only those 8 characters, and the expected "read-back state" is not defined (R10-M5). The image-check code has no per-session input (R10-M6). |
| N1 mr1 records, false-flag rule | **HELD** | L302-304, L307-308. |
| N2 heading | **HELD** | L319. |
| N3 `picotool verify` ranges | **HELD** | L284-286. Residual: "blank" outside the image (R10-M7). |
| N4 17 or 33 scope | **HELD in §4.6.3** | L719-720. §14 item 13 L1342-1343 still says "17 or 33 bytes" (R10-N3). |

### R9-B (factual findings)

| R9-B id | Verdict | Notes |
|---|---|---|
| I1 the check runs on the writer | **HELD** | L443-457; §10.1 L1175-1176. |
| I2 software one-way | **PARTLY HELD** | As for R9-A I1. "Wipe the sitting drive only on the offline computer" is held (L581-582). |
| I3 no first install, no failure path | **HELD, residual** | Install at L256-257. The runbook route is never used (L232-234). Failure rows at L265-267 and L289-293. Residual: provisioning lists only two failures, and never states the OTP state it must find before it writes (R10-M4). |
| M1 power rule | **HELD** | L235-238. |
| M2 plate codes on the check sheet | **HELD** | L559-560. |
| M3 CHIPID, button route | **HELD** | L247-250, L280. See R10-M5. |
| M4 freshness | **HELD** | L269-271; §8.1 L1075-1076. The code cannot enforce it (R10-M6). |
| M5 whole-flash check | **PARTLY HELD** | L284-286. The (inferred) layout question and "the plan confirms the layout" were dropped. "Blank" may be false on a retail unit (R10-M7). |
| M6 overnight payload | **HELD** | L313-317. |
| M7 camera rule, same hardware | **HELD** | L462-463. |
| M8 kit note on the QR | **HELD** | L356-357, L722-723. Residual: "24 words" (R10-N4). |
| M9 holder's engraver | **HELD** | L239-242. |
| M10 pinned reference | **PARTLY HELD** | Pin and slot-0 refusal (L281-283). Not stated: a fork update must ship as a new Sitting image release, since the pin lives there (R10-N8). |
| M11 gate at step 3 | **HELD** | §8.1 L1070-1072; L481-482. |
| M12 independent digest | **HELD in intent** | L308-313. The mechanism is underdetermined (R10-I1). |
| N1 button label | **HELD** | L272-274. Minor: R10-N6. |
| N2 "shown" | **HELD** | L455. |
| N3 stop scope | **HELD** | L473-474. |
| N4 image copy | **HELD** | L464-466. |

### Regressions introduced by draft 11

1. **R10-I1.** "The online app computes it too from the strings it minted" (L309-310). The digest depends on the payload's record order, its cut and the mr1 record form, none of which the online app holds.
2. **R10-I2.** "The internal disk should be removed or fully encrypted" (L459-460) leaves NVRAM and the EFI system partition as routes out.
3. **R10-M1.** The button test (L276-278) cannot discriminate.
4. **R10-M2.** `KEY_INVALID` is burned before the fork image boots (L251-257).
5. **R10-M5 and R10-M6.** The new code inputs: an 8-character CHIPID the code "hashes" in full, and an image-check code that is constant across sessions.
6. **R10-M7.** "Flash outside the image and the payload region is blank" (L285-286).
7. **R10-M9.** "Fixed-format key records it checks (§12)" (L583-584): §12 defines no check.
8. **R10-N2.** §14 item 4 L1283-1284 still offers sealing, which Brian closed at 00:13.

---

## Part 2. New findings

### Critical

None.

### Important

#### R10-I1. The online app cannot reproduce the payload digest from the minted strings alone: the digest covers each payload's exact ordered record list and count

**Where:**
- §4.4 L306-313: "the payload's digest … is a hash of the public records, so **the online app computes it too** from the strings it minted, and the user writes its first 2 groups on the check sheet; at load the user compares the SeedHammer's digest with both the sitting's and the sheet's".
- L319-324: the library "may cut the queue at card boundaries (for example per engraving day)".
- §4.6.2 L561-562: "the first 2 groups of each payload's digest, from the online app".
- §4.1 L98-104 and L132-134: `mr-gui` links md, mr, mk and ms codecs; "the SeedHammer payload writer, which runs only in the offline sitting".

**What is true:**
- **The digest's inputs.** `sysw::pubhash::public_data_hash` is `SHA-256("MNEMSYSW/pub/v1" ‖ 0x00 ‖ sealed ‖ (records.len() as u8) ‖ records.join("\n"))[..16]` (`crates/me-cli/src/sysw/pubhash.rs:16-31`). This is EPD §6.6's construction with its own label (EPD L916-931).
- **The digest depends on:**
  - **Order.** The digest covers the records LF-joined in payload order. `pack` keeps the caller's order (`sysw/mod.rs:593-617`, `split`). A different order gives a different digest.
  - **Membership and count.** The record count is bound in on purpose, "so a removed record is visible" (EPD L942-951). So each payload's digest depends on exactly where the queue was cut.
  - **Record form.** Records are hashed byte for byte as packed. mr1 records need a new class that does not exist yet (§14 item 4). Their packed string form, for example any class prefix, is not defined.
- **The online app holds none of these.** It does not know the order the sitting will pack, the cut "per engraving day", or the mr1 record form. Two honest implementations will disagree unless the plan fixes all three.
- **Mismatches would teach users to ignore the check.** That is the outcome EPD warns against: "teaching the operator that mismatches are normal, which disarms the single control §6.6 exists to be" (EPD L820-822, L954-956; SYSW §5.4 quotes it). Here the digest is the only check against a bad Sitting image swapping an mk1 string, which is SYSW §5.4's own funds-loss case.
- **The online app needs mnemonic-engrave code.** Computing the digest requires `mnemonic_engrave::sysw::pubhash` (public: `sysw/mod.rs:23`) or a re-implementation with vectors. §4.1 does not list it.

**Fix:**
1. **The online app fixes the payload plan.** It decides each payload's ordered record list: where the cut falls, and the canonical lowercase strings in their new-class form. It writes that list to the plan drive as a payload manifest.
2. **The sitting packs exactly the manifest**, refusing to reorder or re-cut. The sitting's own display and the online app's sheet value then agree by construction.
3. **§4.1 names the dependency:** the online app links `mnemonic_engrave::sysw::pubhash` (digest only, not the writer), held to the container's vectors.
4. **§14 item 4's cross-repo ask** adds the mr1 record's packed string form to the new class's definition.

#### R10-I2. Removing or encrypting the internal disk does not close the same-hardware route out: UEFI NVRAM and the EFI system partition remain

**Where:**
- §4.6.2 "Same hardware" L458-463: "since a bad image would ignore that, step 1's card says the internal disk should be removed or fully encrypted, and that a separate computer is stronger: firmware-level compromise survives a reboot (*inferred* unlikely, not excluded)".
- §10.1 L1175-1176.

**What is true:** These are general platform facts, not read in source this round; the UEFI specification could not be fetched.
- **NVRAM variables are an ordinary channel.** UEFI non-volatile variables with runtime access can be written from a running OS (the UEFI SetVariable runtime service). Linux exposes them read-write to root at `/sys/firmware/efi/efivars`, and Windows and macOS read them too. A bad Sitting image on the online computer's hardware can store seed bytes in a variable, and the online OS can read it at its next boot. This needs no firmware compromise, and removing the disk does not stop it.
- **Full-disk encryption leaves the boot path writable.** BitLocker, LUKS and FileVault all leave the EFI system partition unencrypted, and a Linux `/boot` is often unencrypted too. A bad image can write there. The next online boot runs that code, which can then read anything left in NVRAM or on the stick. "Fully encrypted" therefore does not stop a write that the online side later executes. It only stops the image reading the online OS's files.
- **Why it matters.** The text calls the remaining risk "firmware-level compromise … unlikely". The true residual is a routine capability of any root process on the same machine. Whether the user picks a separate computer turns on this point.

**Fix:**
1. Replace the sentence with what is true: "On the online computer's own hardware a bad image can leave data where the online system will find it: firmware variables, the boot partition, the disk. Removing the disk closes only the last."
2. Make "a separate offline computer" the recommendation wherever the stick-writing choice is offered (L446-453). Keep same-hardware as an accepted risk that the user ticks, recorded like "on this computer".
3. Drop "or fully encrypted" as a remedy.
4. In §10.1, name NVRAM as the reason the one-computer path is weakest.

### Minor

#### R10-M1. The button test cannot tell a BOOTSEL button from a reset button

- **Where:** L276-278: "held while powering from the PD supply, a true BOOTSEL button keeps the app from starting (*inferred*)".
- **What is true:**
  - **Holding either button keeps the app from starting.** A button on RUN (reset) holds the chip in reset for as long as it is held, so the app does not start either. RP2350 BOOTSEL is sampled once at boot, from the QSPI chip-select line. The RUNBOOK says so: "Only the moment of power-up matters — there is no need to keep holding it" (RUNBOOK L180-181). The RUN behaviour is a general RP2350 fact (*inferred*; datasheet not fetched).
  - **The difference shows at release.** After a BOOTSEL entry, the chip stays in the boot ROM (dark screen). After a reset, the app starts as soon as the button is let go.
  - **A computer port also cannot tell them apart.** On bus power the firmware reboots into BOOTSEL by itself (`cmd/controller/platform_sh2.go:428-441`).
- **Fix:** "Hold it while connecting the PD supply, then release. A BOOTSEL button leaves the screen dark until power is removed. A reset button lets the app start on release."

#### R10-M2. `KEY_INVALID` is burned before the fork image has booted, which spends the runbook's recovery for a bad key slot

- **Where:** L251-257. The order is: burn the key, mark the free slots `KEY_INVALID`, set `DISABLE_OTP_BOOT`, then install the image and check it.
- **What is true:**
  - **The spare slots are the recovery.** The runbook's recovery for a failed key slot is the next free slot: "that slot is dead forever. Move to the next free slot" (RUNBOOK L530-532).
  - **Some failures appear only at boot.** The bootrom's signature check is the final test. RUNBOOK step 6 judges boot "on MACHINE power" (L459-474).
  - **Burning first removes that recovery** before the key has been shown to work. `otp_data.h` (BOOT_FLAGS1 `KEY_VALID`) warns that a bad key can leave the device unable to boot its image.
- **Fix:** order the sitting as:
  1. burn and verify the key;
  2. install the fork image;
  3. confirm it boots on PD power;
  4. then set `KEY_INVALID` on the remaining slots and `DISABLE_OTP_BOOT`;
  5. then run the image check.

#### R10-M3. "A read-back that differs after a partial irreversible write retires the engraver" is too strict for the flag rows

- **Where:** L265-267.
- **What is true:**
  - **The flag rows are raw, not ECC.** `BOOT_FLAGS0` and `BOOT_FLAGS1` are RBIT-3 rows (`otp_data.h`: BOOT_FLAGS0 row 0x48 with copies 0x49-0x4a; BOOT_FLAGS1 row 0x4b with copies 0x4c-0x4d). OTP bits only go from 0 to 1. A raw row can gain further bits later (*inferred*, general RP2350 OTP behaviour).
  - **A missing bit can be completed.** If one copy lacks a `KEY_INVALID` or `DISABLE_OTP_BOOT` bit, that bit can be written again.
  - **What is final.** An unintended bit that is set is final. So are faults in the ECC key-hash rows.
- **Fix:** split the row.
  - A missing intended bit in a flag copy: write it again and re-read.
  - An unintended bit set, or a key-row mismatch: retire.

#### R10-M4. Provisioning never states the OTP state it must find before writing; a slot already holding a foreign key would be baselined, not refused

- **Where:** L251-255 ("burns the fork's key if absent; marks every **free** boot-key slot `KEY_INVALID`"); L287-288 (the image check compares against "the provisioning record").
- **What is true:**
  - **What the runbook asserts first.** Its precheck asserts all of these before any write:
    - slot 0 holds SeedHammer's `signKeyHash` `c8314536…319a473b` (`platform_sh2.go:70`);
    - `SECURE_BOOT_ENABLE = 1`;
    - `KEY_VALID = 0x1`, `KEY_INVALID = 0`;
    - slots 1-3 empty across all 16 rows;
    - the page-lock state.

    Sources: RUNBOOK L195-215, L202; HWINV L86-89 records the retail state.
  - **What the spec checks instead.** It says only "free".
  - **The risk.** A unit whose slot 2 already holds a valid key (for example after an earlier BOOTSEL session on a daily computer, B7-C1's case) has no free slot 2. That key stays valid, the provisioning record captures it as normal, and the image check's "OTP mismatch" can then never fire. `KEY_INVALID` can revoke a valid slot: "Mark a boot key as invalid … The bootrom will ignore any boot key marked as invalid" (`otp_data.h`, BOOT_FLAGS1_KEY_INVALID).
- **Fix:** before any write, require:
  - slot 0 = SeedHammer's hash;
  - the fork key's slot either empty or equal to the fork hash;
  - every other slot empty and not `KEY_VALID`.

  Any other state refuses, and the engraver is treated as possibly compromised: "never type a seed into it". Add this as a failure row.

#### R10-M5. The provisioning code "hashes the CHIPID", but the online app holds only 8 characters of it and no defined "read-back state"

- **Where:** L248-250 (the user types the CHIPID's last 8 characters), L258 ("hashes the CHIPID with the fork key hash and the read-back state"), §8.1 L1070-1072.
- **What is true:**
  - **CHIPID length.** CHIPID is 64 bits, 16 hex characters. The USB serial is that value in uppercase (HWINV L91-92).
  - **What the online app can recompute.** Only what it has: the 8 typed characters, the fork key hash, and an expected state it can derive.
  - **The expected state is undefined.** It is "slot 0 = SeedHammer, slot n = fork, others `KEY_INVALID`, `DISABLE_OTP_BOOT` set", but the slot holding the fork key is not fixed. The bench boards use slot 1 (HWINV L22-24).
- **Fix:**
  - Define the code over the same 8 characters the user typed (or have the user type all 16).
  - Define a canonical expected state: fork key in slot 1, `KEY_VALID = 0x3`, `KEY_INVALID = 0xC`, `DISABLE_OTP_BOOT` set in all three `BOOT_FLAGS0` copies.
  - Have the sitting refuse to show a code for any other state.

#### R10-M6. The image-check code is the same for every session, so "for this session" cannot be checked

- **Where:** L268-271 (valid for one continuous session; a resume needs a new one); L289 ("hashes the plan id and the CHIPID"); §8.1 L1075-1076 ("the image check's code is in for this session").
- **What is true:** Both inputs are fixed for a plan and an engraver. The code from the first session therefore opens step 3 again after a resume without any new check. That is the "skipped step" result codes exist to stop (L520-523).
- **Fix:**
  - The online app shows a session number for each opening of step 3, and the user types it into the image check.
  - The code hashes the plan id, the CHIPID and that number.
  - The online app accepts only the current number.

#### R10-M7. "Flash outside the image and the payload region is blank" may fail on an honest retail unit

- **Where:** L284-286.
- **What is true:**
  - **What `picotool load` touches.** It writes, and erases, only the sectors its UF2 covers (*inferred*: picotool's documented behaviour).
  - **What else may already be in flash.** A retail unit's factory image (HWINV L72-81) may be longer than the fork image. Other content may also already be there, such as a Sealed Payload at `0x10E00000` on a unit that has used EPD (HWINV L57-58). Either would be left in place.
  - **The cost.** An honest unit then fails "blank" every time, which teaches users to override the check.
  - **What "overwritten" can mean.** The payload region after `me sysw wipe` is "a raw region image … carrying no magic", and a reader reports "no payload" (SYSW §5.5 L852-858). "Overwritten" can only be checked as "holds no `MNEMSYSW` container".
- **Fix:**
  - Provisioning erases the whole flash before installing the image (*inferred* tool support; for the plan to confirm).
  - The image check then expects:
    - erased (`0xFF`) outside the image and the payload region;
    - no `MNEMSYSW` magic in the payload region;
    - no Sealed Payload magic at `0x10E00000`.

#### R10-M8. The plan drive's write-protect switch: say what kind, and that whether its controller enforces it is untested

- **Where:** L574-578.
- **What is true:**
  - **An SD card's lock tab is advisory.** The SD Association's Physical Layer Simplified Specification says the host is responsible for honouring the mechanical write-protect switch; the card's own circuitry does not see it (not fetched this round; widely quoted). An SD card's tab is therefore exactly the software promise draft 11 rejects.
  - **A USB stick's switch is unverified.** Some sticks enforce the switch in their controller. Others may only report write protection to the host (*inferred*).
  - **The dropped note.** R9-A I1's fix asked for the *inferred* note and a plan test. Draft 11 dropped both.
- **Fix:**
  - "A USB stick whose controller enforces the switch, never an SD card's lock tab (*inferred*)".
  - The plan tests a named model with a raw write as root: `blockdev --setrw` and then `dd`.

#### R10-M9. "Fixed-format key records it checks (§12)" overstates: §12 defines no check, and a key record carries 256 free bits

- **Where:**
  - L583-584: "Nothing returns to the online app but what the user types: pass codes it recomputes, picks from fixed menus, and fixed-format key records it checks (§12)".
  - §12 L1249-1251: an heir's sitting returns a key record, typed into the online app.
  - L533-535: a passphrase seed's plate code is checked "letter only".
- **What is true:**
  - **A key record has free bits.** A key record `[fp/path]xpub` contains a 32-byte chain code and a 33-byte key (BIP 32 serialization). A format check cannot constrain either.
  - **Nothing checks it.** §12 says only that the record is typed. The seed is on no signer, so no device can export the same path to compare. A record composed by a bad image can therefore carry about 256 bits per crossing, undetected.
  - **Passphrase-seed plate codes are free too.** Their four code words are not recomputed by the online app.
  - **Picks are not zero-bit.** A pick list carries a few bits per failed run.
- **Fix:**
  - Say which returns are recomputed (zero bits) and which are not: a holder's key record and a passphrase seed's plate code.
  - Name those as the remaining typed channel in §10.1.
  - Where possible, bind the key record later: the holder's own signer exports the same path at the holder's closing sitting.

### Nit

- **R10-N1. Version naming** (L715-716, "Coldcard 5.6.3 refuses … by the Q's QR scan"). The source tag `2026-09-30T2026-v5.6.3` is released as 5.6.3 for Mk and 1.5.3Q for the Q (`releases/ChangeLog.md` L41, L48). Say "5.6.3 and 1.5.3Q". The code path is `shared/stash.py:80-82` and `shared/actions.py:1539-1541`.
- **R10-N2. Stale sealing sentence.** §14 item 4 L1283-1284, "If Brian chooses sealing for public records (§4.4), that joins the same ask", is stale. D16 (L87) and L317-318 record "Cleartext, then wipe". Delete it.
- **R10-N3. §14 item 13 length.** L1342-1343 still says "17 or 33 bytes". Scope it as §4.6.3 does (L719-720), or give mr1's general form: 17-33 bytes, plus the `0x02` language form (mr1 L3622-3627).
- **R10-N4. "The 24 words".** L357, "a Standard SeedQR of the 24 words", is wrong for a 12-word override seed (D15) and for a holder's seed of another length. Say "of the seed's words", as the kit-note line at L722-723 already does.
- **R10-N5. Hash the image, not a partition.** L452-453, "hash the written stick's partition". A live image is normally written whole-device, partition table included. The check is the hash of the device's first *image-length* bytes, compared with the release hash.
- **R10-N6. One unit, not units.** L273, "labelled **reset** on the units mnemonic-engrave used". RUNBOOK records it for one unit: "on the unit used here, 2026-08-03" (RUNBOOK L179-180).
- **R10-N7. The count byte wraps.** `public_record_count` is one byte (`pubhash.rs:27`, `records.len() as u8`), so it wraps above 255 records. When the library cuts the queue, keep each payload at 255 records or fewer, so the count still shows a removed record. A `3of5-2heirs` set is well under that (about 63 plates, §14 item 6).
- **R10-N8. Fork updates.** The pin lives in the Sitting image release (L281-283), so a fork update means a new Sitting image release. The standing rule at L232 should say so (R9-B M10's last clause).

---

## Part 3. Facts checked and found right

**RP2350 OTP (`otp_data.h`)**
- `BOOT_FLAGS0.DISABLE_OTP_BOOT`, bit 13: "Takes precedence over ENABLE_OTP_BOOT". `ENABLE_OTP_BOOT` (bit 14) loads an OTP image into SRAM. BOOT_FLAGS0: "Disables always supersede enables". So L253-254 is right.
- `BOOT_FLAGS0` and `BOOT_FLAGS1` are both RBIT-3, with redundant rows 0x49-0x4a and 0x4c-0x4d. "All three copies of each redundant row" (L254-255) is right.
- `KEY_INVALID`, bits 8-11: "it's recommended to mark any boot key slots you don't intend to use as KEY_INVALID, so that spurious keys can not be installed at a later time". This matches L246 and L253.
- `KEY_VALID` is ignored when `KEY_INVALID` is set.
- The boot-key hashes are in OTP page 2.

**Boards and runbook (HWINV, RUNBOOK)**
- Three SeedHammer II boards carry the fork key in slot 1, with `KEY_VALID = 0x3` and slot 0 left valid (HWINV L22-24, L77-84). This matches L252-253.
- The USB serial is the CHIPID, uppercased. `--ser` is compared with `strcmp`, and a miss is refused with exit 249. CHIPID is "the only discriminator" (HWINV L91-96). This matches L248-249 and L280.
- The button is labelled **reset** on the unit used, and the code calls it the BOOTSEL button (RUNBOOK L178-181; `platform_sh2.go:437-438`).
- On non-PD power the firmware calls `rebootIntoBOOTSEL()`, and both routes show `RP2350 Boot` (`platform_sh2.go:413-441`; RUNBOOK L459-474).
- The runbook has no `KEY_INVALID` or `DISABLE_OTP_BOOT` step (RUNBOOK L49, L516-523), so "in no runbook yet" (L263-264) is right.
- `DEBUG_DISABLE` stays clear by recorded decision, and SWD reads SRAM (EPD L2183-2187, L72-78).
- Slot 0 left valid lets official releases boot (RUNBOOK L516-523). A two-key unit shows "(UNLOCKED)" (`gui/gui.go:2372`; RUNBOOK L505-511). This is consistent with L261-263.
- The flashed file is the signed UF2 (RUNBOOK L456).

**Systemwide container**
- The digest construction, the 8 groups of 4, and the label `MNEMSYSW/pub/v1` (`pubhash.rs`).
- Unsealed `pack` puts everything in cleartext (`sysw/mod.rs:465-477`).
- The cap is 32,734 bytes and the region `0x10D00000`, 64 KiB (`wire.rs`).
- `me sysw wipe` writes a full-region raw image with no magic (SYSW §5.5).

**QR**
- Upstream SeedHammer encodes a Standard SeedQR as 4-digit indices at error-correction level M (`seedqr/seedqr.go:24-33`; `gui/gui.go:459`). It also has `CompactQR`, unused on plates.
- The Coldcard Q decodes digit QRs as SeedQR words (`shared/decoders.py:89-95`) and lists "SeedQR (but not Compact SeedQR)" (`docs/limitations.md:187`).
- Jade answers unknown text with "Unhandled QR payload" (`main/qrmode.c:1066-1067`).

**Codex32 and Coldcard**
- HRP `ms` requires a payload of 16, 32 or 64 bytes (`stash.py:80-82`), and `import_codex32_as_secret` reports "Failed to import" (`actions.py:1539-1541`). So a Refugium 17- or 33-byte plate is refused, as L715 says. Coldcard's own BIP-39 form uses a separate HRP, `cw` (`stash.py:76-79`), not `ms`.
- mr1: "ms1 is not BIP 93's `ms`", which is a raw BIP-32 master seed of 16-64 bytes. A Refugium plate is `0x00` ‖ entropy (17-33 bytes) or `0x02` ‖ language ‖ entropy (mr1 L3614-3627). The kit note at L718-723 is right for Create's seeds.

**Other new text**
- The power rule exception (L235-238) matches the image-check and payload steps.
- The check-sheet contents (L559-562) now include the plate codes, the CHIPID and the digest groups.
- §8.1's step-3 gate (L1070-1076) matches §4.4.
- §14 item 5's prerequisites (L1291-1293) match §4.4.
- §14 item 8 (L1314-1324) lists everything A9-M1 asked for.
