R11-A: 0 Critical / 0 Important / 7 Minor / 5 Nit

# R11 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 12 (f80e718)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md` at f80e718, 1478 lines. "Lnn" is a line of that file.
- **Ground truth read this round:**
  - mr1 spec `mnemonic-refugium/design/SPEC_refugium_mr1.md` at 384a9a1 ("mr1 Lnn").
  - mnemonic-engrave at ba03958:
    - `design/SPEC_systemwide_payloads.md` ("SYSW");
    - `design/SPEC_encrypted_payload_delivery.md` ("EPD");
    - `design/RUNBOOK_custom_boot_key.md` ("RUNBOOK");
    - `design/HARDWARE_INVENTORY.md` ("HWINV");
    - `crates/me-cli/src/sysw/{mod.rs,pubhash.rs,wire.rs,overwrite.rs,record.rs}`, `crates/me-cli/Cargo.toml`.
  - SeedHammer II upstream ea4b65b (`cmd/controller/platform_sh2.go`, `seedqr/seedqr.go`).
  - Coldcard 3e32e32 (`releases/ChangeLog.md`, `shared/stash.py`).
  - pico-sdk `otp_data.h` (scratchpad copy).
- **Could not read:** the RP2350 bootrom source (`bootrom.zip` in the scratchpad is a GitHub access-error JSON, not an archive) and the RP2350 datasheet. Boot-order claims (OTP boot versus a BOOTSEL entry) stay **(inferred)**. SD and UEFI behaviour also stay general platform facts, not read in source.
- **Settled rulings respected:** D1-D16 and Brian's 00:14 note. D17 is reviewed as written.

**Answer.** Draft 12 fixes every R10-A finding and every factual R10-B finding. The new text mostly checks out against source:
- the canonical OTP state (`KEY_VALID` 0x3, `KEY_INVALID` 0xC);
- the CHIPID spelling;
- the digest construction and its 255-record limit;
- the flash map;
- the wipe as a host-written raw region image;
- the SeedQR digits sentence;
- the button test.

No Critical and no Important. The seven Minors are all in the new engraver text:
- **Draft 11 text lost in the fold.** Draft 11 re-read OTP before each irreversible write. Draft 12 reads it once, before a power cycle.
- **Key burn order.** Step 3 never says to verify the key before setting its `KEY_VALID` bit. `otp_data.h` warns that getting this order wrong can brick the unit.
- **Page locks missing.** Neither the precheck nor the expected state names the OTP page locks. A BOOTSEL host can lock page 2 against the bootloader, so a slot-2 key it burned cannot be read back.
- **CHIPID spelling on the fork.** The fork recomputes the code from its own CHIPID, but nothing says which spelling it uses.
- **Holder's CHIPID.** The creator's app has no source for it.
- **Same-hardware text.** It contradicts itself about the boot partition. The boot partition is on the internal disk, so removing the disk closes it. That was R10-A's own wording, and the fold copied it.

---

## Part 1. Disposition of R10 findings

### R10-A

| R10-A id | Verdict | Where in draft 12 |
|---|---|---|
| I1 digest needs a fixed record list | **HELD** | L372-385: the payload manifest fixes order and cut; the sitting packs exactly it; all 8 groups go on the sheet. §4.1 L142-144 names `sysw::pubhash`. §14 item 4 L1414-1415 adds the mr1 packed form. Checked: unsealed `pack` keeps caller order for non-secret classes (`sysw/mod.rs:592-617`); `MdMk` is not secret (`record.rs:92-101`). |
| I2 NVRAM and ESP routes | **HELD, residual** | D17 L95; L511-517; §10.1 L1299-1307. "Fully encrypted" is gone. Residual: the boot partition sits on the disk, so the text now contradicts itself (R11-M7). |
| M1 button test | **HELD** | L329-331: hold, release, a BOOTSEL button leaves the screen dark. |
| M2 `KEY_INVALID` before first boot | **HELD** | L285-292: the image boots on PD before `DISABLE_OTP_BOOT` and the optional `KEY_INVALID`. |
| M3 flag rows can be completed | **HELD** | L308-311. |
| M4 precheck before any write | **HELD as asked, residual** | L280-284. It omits page locks, `KEY_INVALID` for slots 0-1 and the OTP-boot rows (R11-M3). |
| M5 canonical state, full CHIPID | **HELD** | L258-271: fork key in slot 1, `KEY_VALID` 0x3, `KEY_INVALID` 0xC with Advanced; all 16 characters typed and hashed. |
| M6 session number | **HELD, residual** | L344-351, L619-621, §8.1 L1197-1203. A holder's code has none (stated at L350-351). |
| M7 whole-flash erase, expected map | **HELD** | L285-286, L337-341. |
| M8 write-protect switch | **HELD** | L679-689: controller-enforced, tested models, `blockdev --setrw` then `dd`, never an SD lock tab, the sitting refuses a writable stick. Nit: the SD claim is not marked *inferred* (R11-N4). |
| M9 key records are free bits | **HELD** | L693-698; §10.1 L1302-1304. |
| N1 Coldcard version naming | **HELD** | L836 "5.6.3 and 1.5.3Q" (`releases/ChangeLog.md` L41, L48). |
| N2 stale sealing sentence | **HELD** | §14 item 4 L1410-1415 no longer offers sealing. |
| N3 §14 item 13 length | **HELD** | L1474-1476. |
| N4 "the 24 words" | **HELD** | L436 "of the seed's words". |
| N5 hash the first N bytes | **HELD** | L543-547. |
| N6 one unit | **HELD** | L325. |
| N7 count byte wraps | **HELD** | L401-402. |
| N8 fork update is a new release | **HELD** | L241-244. |

### R10-B (factual and safety findings)

| R10-B id | Verdict | Where in draft 12 |
|---|---|---|
| I1 32-bit anchor; online app cannot compute | **HELD** | L375-385 (all 8 groups, the manifest, compared on the SeedHammer's screen); L666-667. Nit on the "seconds" wording (R11-N2). |
| I2 same hardware | **HELD, residual** | D17; L525-528 adds disk removal, unplug rules and the BitLocker key; L249-252 adds the BOOTSEL watch. Residuals: R11-M7, R11-N1. |
| I3 switch unqualified | **HELD** | L682-689. |
| I4 proportion | **HELD** | The provisioning code is gone (L293-296). The gate moves onto the fork (L346-348). `KEY_INVALID` is now Advanced (L298-303). There is one shopping list (L556-583), and retirement has a non-upstream exit (L316-319). |
| M1 CHIPID spelling and length | **HELD on the host side** | L258-263. The fork side is not stated (R11-M5). |
| M2 flash check fails honest units | **HELD** | L285-286, L337-341. |
| M3 provisioning failure rows | **HELD** | L305-319. |
| M4 code cannot enforce one session | **HELD** | L344-346. |
| M5 holders | **HELD, residual** | L253-257, L648-652, L737-741, L1210-1213. The holder's CHIPID has no source (R11-M6). |
| M6 abandon list, lost record | **HELD** | L1249-1250; L263-264 drops the record. Overclaim at L263 (R11-N3). |
| M7 shopping list | **HELD** | L556-583. |
| M8 BitLocker | **HELD for the same-computer path** | L527-528. Moot under D17's default. |
| M9 second-machine hash | **HELD** | L543-547. |
| M10 SeedQR line, §14 | **HELD** | L843-847; §14 item 13 L1476-1478. |
| M11 flash-mismatch rows | **HELD** | L352-359. |
| M12 switch left off | **HELD** | L686-689. |
| N1 named expected state | **HELD** | L265-271. |
| N2 step 3 row | **HELD** | L1183. |
| N3 way out after an official release | **HELD** | L355-357. |

### Regressions introduced by draft 12

1. **R11-M1.** Draft 11's "re-reads the OTP state before each irreversible write" was dropped. Steps 4-5 now power-cycle the unit between reads and writes.
2. **R11-M7.** L515-517 says "removing the disk closes only the last [route]". §10.1 L1305-1307 says nothing closes the boot-partition route. But L526 already requires the disk removed, and the boot partition is on that disk.

---

## Part 2. New findings

### Critical

None.

### Important

None.

### Minor

#### R11-M1. Draft 12 dropped the OTP re-read before each irreversible write, and the PD boot test now sits between the precheck and the flag writes

- **Where:** L277-292. Step 1's precheck runs once. Step 4 boots the image on the PD supply, which takes the unit out of BOOTSEL. Step 5 then writes `DISABLE_OTP_BOOT` (and `KEY_INVALID`). Draft 11 said "it re-reads the OTP state before each irreversible write" (a3a32f8 L251).
- **What is true:**
  - **The runbook re-reads before acting.** "Re-run it again immediately before step 2, so the state you act on is the state you just read" (RUNBOOK L172-174).
  - **The CHIPID must be re-checked too.** CHIPID is "the only discriminator left" between boards (HWINV L94-96). The step-5 write follows a re-entry into BOOTSEL, so it is a fresh connection.
  - **A wrong board answers convincingly.** "Unplug every other RP2350 board first … A wrong-but-plausible device answers these reads with exactly the values you expect to see" (RUNBOOK L190-192).
- **Fix:** add a line before step 3 and again before step 5. "Before each irreversible write the sitting re-reads the CHIPID and the OTP state and refuses any change from what it last read (after step 4, the expected change is the fork image booting, not OTP)."

#### R11-M2. Step 3 does not say to verify the key before setting its `KEY_VALID` bit

- **Where:** L287-288: "Burn the fork's key into slot 1 if absent and read it back". The `KEY_VALID` write is never named. L268 only gives the end state, 0x3.
- **What is true:**
  - **`otp_data.h` is explicit about the order.** "Verify keys after programming, before setting the KEY_VALID bits -- a boot key with uncorrectable ECC faults will render your device unbootable if secure boot is enabled" (`otp_data.h` L743-752, `BOOT_FLAGS1_KEY_VALID`).
  - **The runbook splits it into two steps.** "Step 3 — Verify, then mark the slot valid" (RUNBOOK L340), with `picotool otp set -s BOOT_FLAGS1.KEY_VALID 0x2` for slot 1 (RUNBOOK L363).
  - **A bad burn is harmless until the valid bit is set.** "The device is unaffected until a valid bit is set" (RUNBOOK L527-531).
- **Fix:** split step 3 into three parts:
  1. write the slot-1 hash rows;
  2. read back all 16 rows against the fork hash;
  3. only then set `KEY_VALID` bit 1 (0x2), and read back all three `BOOT_FLAGS1` copies.

  Then make the "key read-back differs" row say: "do not set the valid bit; retire".

#### R11-M3. The precheck omits the page locks, the `KEY_INVALID` bits of slots 0 and 1, and the OTP-boot rows

- **Where:** L280-284.
- **What is true:**
  - **What the runbook precheck asserts** (RUNBOOK L202-218):
    - `KEY_INVALID` = 0;
    - the page permissions. A retail unit reads `PAGE1_LOCK1 = PAGE2_LOCK1 = 0x040404` and `LOCK0 = 0` (HWINV L86-89). "Only `LOCK_S`/`LOCK_BL` non-zero, or `KEY_R`/`KEY_W` set in the `LOCK0` rows, disqualifies the device."
  - **What the spec does not check:**
    - **Slot 1 already invalid.** A unit with `KEY_INVALID` bit 1 set passes the spec's precheck. Its fork key can then never become valid, because "Boot keys are considered valid only when KEY_VALID is set and KEY_INVALID is clear" (`otp_data.h` L741-744). The unit would fail only at step 4, as an install failure.
    - **Locked pages.** A unit with locked pages passes too, and fails at the first write.
  - **The precheck cannot defend itself.** The spec gives `DISABLE_OTP_BOOT`'s purpose as "OTP-booted code cannot answer in the boot ROM's place" (L269-271). But the precheck runs before that bit is set. On a unit where `ENABLE_OTP_BOOT` (`otp_data.h` L505-519) is already set with an image in OTP, the precheck may be answered by that code (*inferred*: the bootrom's boot order was not read). So the precheck trusts the unit's state at receipt.
- **Fix:**
  - Add to the precheck:
    - `KEY_INVALID` = 0 for slots 0 and 1;
    - `ENABLE_OTP_BOOT` clear in all three `BOOT_FLAGS0` copies;
    - the page-lock rows at their retail values (HWINV L88).
  - Say in one line that provisioning trusts the unit's OTP state at receipt (*inferred*), as the runbook does.

#### R11-M4. The expected state names no page locks, so a BOOTSEL host can hide a key it burned; an unreadable row must count as a mismatch

- **Where:** L265-271 (expected state); L342-343 (the image check reads the boot-key hashes and flags); L352-359 (failure rows cover only "mismatch").
- **What is true:**
  - **A free slot can still be burned.** Without the Advanced hardening, a BOOTSEL host can burn its key into slot 2 or 3 and set `KEY_VALID` there. That is the case L298-300 says the image check "detects".
  - **The same host can make page 2 unreadable to the bootloader.** `PAGE2_LOCK1.LOCK_BL` = 0x3 means "Bootloader does not permit user access to this page" (`otp_data.h` L3189-3196). The boot-key hashes live in page 2 (`otp_data.h` L716-724). Lock rows are thermometer-coded and only advance (`otp_data.h` `LOCK_NS` description, L3200-3205).
  - **The result.** picotool then gets a read refusal, not a wrong value (*inferred*: picotool reads OTP through the USB bootloader). The spec's failure rows do not say what a read refusal means.
- **Fix:**
  - Add the page-lock rows for pages 1 and 2 (`LOCK0` = 0, `LOCK1` = 0x040404) to the expected state.
  - Say: "any OTP row that cannot be read counts as an OTP mismatch".

#### R11-M5. The fork recomputes the code "from its own CHIPID", but its natural spelling of the CHIPID is not the one every code hashes

- **Where:** L258-263 (codes hash the picotool spelling); L346-348 (the fork recomputes "from its own CHIPID"); §14 item 8 L1455-1456.
- **What is true:**
  - **Firmware reads OTP rows.** The upstream firmware reads OTP at runtime through the ROM's `otp_access` (`driver/otp/otp_rp2350.go:35-44`; `platform_sh2.go:712-740` reads the boot keys). So a fork can read CHIPID rows 0x00-0x03 (`otp_data.h` L30-61) (*inferred* for the CHIPID rows).
  - **Two spellings.** Reassembling those rows gives the word-reversed spelling, while `--ser` and picotool use another: "`picotool info -a` prints `0x09f50bf63e8d6f46`; this script reassembles OTP rows into a word-reversed form `6f463e8d0bf609f5`" (RUNBOOK L141-145; HWINV L103-105).
  - **No CHIPID in the fork today.** "the fork carries no board-unique field anywhere" (HWINV L98-99).
  - **The result.** A fork that hashes the row order would never match the offline computer's code.
- **Fix:** in §4.4 and §14 item 8, say that the fork hashes the picotool spelling (16 uppercase hex characters, no `0x`), and that a shared test vector covers both sides.

#### R11-M6. A holder's codes hash their engraver's CHIPID, but the creator's app has no way to learn it

- **Where:** L253-257; L344 ("for a holder, the holder id and seat number, the CHIPID"); §8.1 L1210-1213 (the holder's image-check code gates step 9 in the creator's app); L261-262 (the CHIPID is typed "into the online app once"; that is the creator's own engraver).
- **What is true:** the creator's online app must recompute the holder's code to accept it. For that it needs the holder's CHIPID. Nothing says how the holder reports it (typed with the code, or in the holder's plan request), or which seat is used when one holder seed fills several seats (§4.6.3 item 3, L742-747).
- **Fix:**
  - The holder reports their engraver's CHIPID (public) once, before their image check. The creator types it into the holder's plan.
  - The code uses the lowest seat the holder's seed fills.

#### R11-M7. Same hardware: the boot partition is on the internal disk, so "removing the disk closes only the last" and §10.1's "nothing closes" contradict L526

- **Where:** L515-517: "(firmware variables, the boot partition, the disk), and removing the disk closes only the last". §10.1 L1305-1307: "that path adds firmware variables and the boot partition as routes …, which nothing on that machine closes". L526 already requires "the internal disk removed".
- **What is true** (general platform fact, not read in source; R10-A I2 had the same slip, and B10-I2 had it right):
  - **Removing the disk closes the boot partition route too.** The EFI system partition and an unencrypted `/boot` normally live on the internal disk.
  - **What the disk does not hold.** The UEFI variables live in the firmware's flash, so they are the route that removal does not close. So do the drives and the SeedHammer if they are plugged in when the normal system boots. L527 already handles those.
- **Fix:**
  - L515-517: "removing the disk closes the boot partition and the disk, not the firmware variables".
  - §10.1: "that path adds firmware variables as a route to the online system, which nothing on that machine closes".

### Nit

- **R11-N1. The BOOTSEL watch can name the product id, and the source.**
  - **Where:** L249-250, "Raspberry Pi's vendor id 0x2E8A, *inferred*".
  - **What is true:**
    - The id is in source, not inferred: `lsusb` "must show `2e8a:000f ... RP2350 Boot`", and "That device ID *is* the bootrom's BOOTSEL identity" (RUNBOOK L184-188; HWINV L15).
    - Vendor 0x2E8A alone also matches any Raspberry Pi device running its own firmware. That false alarm would teach users to dismiss the warning.
    - SeedHammer's white-label OTP writes no USB ids (`platform_sh2.go:676-686`), so a retail unit shows the stock pair.
  - **Fix:** "a USB device `2e8a:000f` (RP2350 BOOTSEL; RUNBOOK)".
- **R11-N2. "A shorter prefix can be ground in seconds … rejects 64 bits and fewer"** (L381-383).
  - **What is true:** EPD prices 64 bits at "≈2.4×10⁵ GPU-hours — $60k–$250k of rented GPU, weeks on a thousand cards". It rejects 64 bits because that is within an attacker's budget, not because it takes seconds (EPD L961-981). Seconds is true for the old 2-group (32-bit) prefix.
  - **Fix:** "the old 2-group prefix can be ground in seconds, and even 64 bits is within an attacker's budget, which is why …".
- **R11-N3. "A lost sitting drive loses nothing"** (L263).
  - **What is true:** the sitting drive also holds the typed public strings saved for resume and the payload files (L690-691, L897-898). Losing it means typing those again.
  - **Fix:** "a lost sitting drive loses no record an image check needs".
- **R11-N4. The SD lock-tab claim is not marked *inferred*** (L685-686, "which only the card reader and host honour").
  - **What is true:** the SD Physical Layer specification was not read in any round. The USB-stick claim beside it is marked *inferred*.
  - **Fix:** mark the SD claim *inferred* as well.
- **R11-N5. A failed slot-1 burn retires the unit, which is stricter than the runbook, and "the fork's key" is not identified.**
  - **What is true:**
    - **The runbook's recovery.** For a failed slot verify the runbook says "Move to the next free slot (you start with three). The device is unaffected until a valid bit is set" (RUNBOOK L527-531). With `KEY_INVALID` now off by default, slots 2-3 remain for that.
    - **Which key.** L287-288's "already done on three SeedHammer boards" holds only if the Refugium fork signs with mnemonic-engrave's key (fingerprint `846aa289…cabb4`, HWINV L40-49, L77-80).
  - **Fix:**
    - Name the key by its fingerprint, or say "if the Refugium fork uses mnemonic-engrave's key".
    - Either accept "retire" as a deliberate cost of a fixed state, or allow a second canonical state (fork key in slot 2, slot 1 never valid).

---

## Part 3. Facts checked and found right

**RP2350 OTP (`otp_data.h`)**
- `KEY_VALID` is `BOOT_FLAGS1` bits 0-3 and `KEY_INVALID` is bits 8-11 (L729, L755). So 0x3 means slots 0 and 1, and 0xC means slots 2 and 3 (L268, L271).
- "A KEY_VALID bit is ignored if the corresponding KEY_INVALID bit is set" (L741-744). This supports "slots 2 and 3 empty and not valid".
- The `KEY_INVALID` recommendation text (L725-727) matches the Advanced rationale (L298-300).
- `DISABLE_OTP_BOOT` "Takes precedence over ENABLE_OTP_BOOT" (L525). `BOOT_FLAGS0` is row 0x48 with redundant copies (L446). This matches L269-270.
- `CRIT1.SECURE_BOOT_ENABLE` is bit 0 of row 0x40 (L314, L366). This matches "secure boot is on".
- `DEBUG_DISABLE` is a separate `CRIT1` bit (L346); L272-274 keeps it clear by recorded decision.

**Boards, runbook and upstream firmware**
- **Slot 0.** It holds `signKeyHash` `c8314536…319a473b` (`platform_sh2.go:70`). Leaving it valid keeps official releases bootable (RUNBOOK L514-523). This matches L266-267.
- **The three bench boards.** They carry the fork key in slot 1 with `KEY_VALID` 0x3 (HWINV L25-27, L77-82). This matches L287-288.
- **CHIPID spelling.** The picotool spelling, uppercased and without `0x`, is what `--ser` takes. The word-reversed form exists and is not interchangeable (RUNBOOK L141-145; HWINV L91-96). This matches L259-260. CHIPID rows are 0x00-0x03, 16 bits each, so 64 bits and 16 hex characters (`otp_data.h` L30-61).
- **The BOOTSEL button.** Only the moment of power-up matters (RUNBOOK L179-181), consistent with "connect, then release" (L326). It is labelled **reset** on one unit (RUNBOOK L178-180). This matches L325.
- **Bus power.** On insufficient power the firmware calls `rebootIntoBOOTSEL()` (`platform_sh2.go:428-441`). The app needs a 20-28 V PD contract (EPD L447-451). This matches L247-248 and the payload cycle (L404-407).
- **Official releases.** Upstream's `isSecureBootEnabled` requires SeedHammer's key to be the only valid key (`platform_sh2.go:712-740`). A two-key unit therefore still enforces signatures; it only loses the on-screen attestation (RUNBOOK L505-511). So "the image check refuses them" is the right control for official releases.

**Flash, payloads and the wipe**
- **The firmware never writes flash.** "Read-only XIP. No erase driver" (EPD L455). SYSW D10 withdrew the device erase item: "the firmware never writes flash … Overwriting the region stays a HOST operation (`me sysw wipe`)" (SYSW L1593). This matches L390-395, L608-609 and L352-353.
- **The wipe.** `me sysw wipe` writes a full-region raw image with no magic, random by default (`sysw/overwrite.rs:3-6, 17-22, 31-38`; SYSW L852-863). So "no `MNEMSYSW` container" is the right test for an overwritten region (L339-341).
- **Regions.** The systemwide region is `0x10D00000`, 64 KiB (`wire.rs` `REGION_ADDR`, `REGION_LEN`). Sealed Payload is `0x10E00000`-`0x10E10000`. The top sector `0x10FFF000` must stay clear (SYSW L515-528). This matches L337-341 and L366-368.
- **The section cap.** It is 32,734 bytes (`wire.rs` `MAX_SECTION_LEN`). The header has no record-count field (`wire.rs` `Header`). This matches L397.
- **The digest.**
  - It is `SHA-256("MNEMSYSW/pub/v1" ‖ 0x00 ‖ sealed ‖ (records.len() as u8) ‖ records.join("\n"))[..16]`, shown as 8 groups of 4 hex (`pubhash.rs:16-45`). That supports "8 groups of 4 hex, 128 bits" (L375) and the 255-record limit (L401-402).
  - The crate exposes it as `mnemonic_engrave::sysw::pubhash` (`Cargo.toml` `[lib] name = "mnemonic_engrave"`; `sysw/mod.rs:23`), as §4.1 L142-144 says.
- **Pack order.** Unsealed `pack` keeps the caller's order for non-secret classes. Only secret classes are moved after the public ones, and only `hash:` records are rewritten (`sysw/mod.rs:592-617`, `466-473`; `record.rs:92-101`). So "the sitting packs exactly the manifest" can hold for md1, mk1 and a non-secret mr1 class (L374, L378-379).
- **Once per payload.** The digest is compared once per payload and is shown whenever `pub_len > 0` (SYSW §5.4 L717-760). The SeedHammer's screen is the comparison point. A 128-bit display is required (EPD L961-981).
- **A split card set.** It loads with a false secret flag, because an unconfirmed `MdMk` counts as secret for flags (SYSW L509-511; `record.rs` `Mt` doc comment). This matches L400-401.

**QR and codex32**
- **Standard SeedQR.** It is `%04d` of each word's index (`seedqr/seedqr.go:22-32`). So "four digits per word (96 digits for 24 words), each the word's position, 0 to 2047, in the English BIP-39 list" (L843-846) is right.
- **Payload lengths.** `0x00` ‖ entropy is 17-33 bytes, so 33 for 24 words and 17 for 12. mr1 also has a `0x02` language form (mr1 L3622-3627). This matches L839-842 and §14 item 13.
- **Coldcard.** It names its releases 5.6.3 (Mk) and 1.5.3Q (Q) (`releases/ChangeLog.md` L41, L48). HRP `ms` requires a 16-, 32- or 64-byte seed (`shared/stash.py:80-82`). This matches L836.
