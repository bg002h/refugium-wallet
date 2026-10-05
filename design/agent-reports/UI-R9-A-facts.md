R9-A: 0 Critical / 1 Important / 10 Minor / 4 Nit

# R9 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 10 (2e8859f)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 1258 lines. "UI Lnn" is a line of that file at 2e8859f.
- **Ground truth:**
  - mr1 spec `mnemonic-refugium/design/SPEC_refugium_mr1.md` at 384a9a1 ("mr1 Lnn").
  - mnemonic-engrave at ba03958: `design/SPEC_systemwide_payloads.md` ("SYSW"), `design/SPEC_encrypted_payload_delivery.md` ("EPD"), `design/RUNBOOK_custom_boot_key.md` ("RUNBOOK"), `design/HARDWARE_INVENTORY.md` ("HWINV"), `design/MNEMONIC-INTEGRATION.md`, and `crates/me-cli/src/{lib.rs,main.rs,sysw/*}`.
  - Firmware clones: Coldcard 3e32e32 (5.6.3), Jade 9432657, SeedHammer II upstream ea4b65b.
  - RP2350 OTP: pico-sdk `otp_data.h` (the copy the R8 reviewer fetched, in the session scratchpad). The RP2350 datasheet and the bootrom source could not be fetched this round (proxy 403), so boot-order claims below are marked **(inferred)**.
- Facts read in source carry a file and line. Anything not read in source is marked **(inferred)**.

**Answer.** Draft 10 holds every R8-A finding and every factual R8-B finding. Its new text is mostly right against source: the systemwide container's cleartext and digest model, the 32,734-byte cap, `me sysw wipe`, `KEY_INVALID`, the button route, the signed image, and the Coldcard Q's ms1 routing. There is one Important. The new one-way channel claims "even a bad image has no route out", but every mechanism behind that claim (the read-only mount, "never goes back", no internal disk) is enforced by the image it is meant to guard against. The Minors are a SeedQR form the spec never names (the Q reads only Standard SeedQR), a power rule that contradicts the bus-power steps, a provisioning gate aimed at the wrong runbook state, a wrong reason for keeping `DEBUG_DISABLE` clear, OTP flags left writable, and smaller points.

---

## Part 1. R8 disposition

### R8-A

| R8-A id | Verdict | Notes |
|---|---|---|
| I1 cleartext container, no unlock code | **HELD** | UI L266-273: cleartext, digest of 8 groups of 4 hex compared at load, no unlock code, `me sysw wipe` random fill, the sealing question *pending*. No "unlock code", "delivery code", "sealed variant" or "encrypted section" remains (grep). Step 6 L988 and §14 item 4 L1199-1204 match. Residual: "md1 and mk1 records" should read mr1 and mk1 (N1). |
| I2 image check trusts whatever answers as BOOTSEL | **HELD, residual** | UI L244-254: start powered off, button held at connect, a firmware reboot never counts, a tick, reachability for the plan. Residuals: the button is labelled "reset" on the unit and the user cannot see which route was taken (M8); OTP boot precedence and OTP flags left writable (M7). |
| I3 ms1 QR on a Coldcard Q | **HELD** | UI L297-305: SeedQR on ms1 plates (*pending*), never an `ms1` QR. **Correction to R8-A's premise:** on 5.6.3 a Refugium `ms1` (17- or 33-byte payload) does not load a different wallet. It fails with "Failed to import" (M3), as R8-B M1 said. The rule stands either way. Residual: the Standard/Compact form is unnamed (M1). |
| M1 SYSW status | **HELD** | UI L263-264, §14 item 4. |
| M2 signed image | **HELD** | UI L248-250. Matches RUNBOOK L455-456 (`picotool load --verify ${FW%.uf2}.signed.uf2`). |
| M3 plate-code letter part | **HELD** | UI L460-474: `<letter>` plus 4 words from the check-sheet list; letter only for passphrase seeds. |
| M4 lockdown costs and gaps | **HELD, residual** | UI L232-243 states all three points, `KEY_INVALID`, and the OTP-boot read-back. Residuals: the gate "until the runbook has run on hardware" is already met, and the runbook has no `KEY_INVALID` step (M5); the `DEBUG_DISABLE` reason is wrong (M6). |
| M5 caps, no split | **HELD** | UI L274-278. 32,734 matches `sysw/wire.rs` (`MAX_SECTION_LEN = (65536-52-16)/2`). See N1 and N2. |
| M6 engraver gates in §8.1; step 1's input | **HELD** | §8.1 L995-999; provisioning sitting L232-243. The code's inputs are undefined (M10). |
| M7 offline computer as QR reader | **HELD** | UI L301-302, §13 L1191. For public plates, Jade cannot read the QR (M2). |
| N1 Coldcard USB toggle live | **HELD** | UI L566-569. |
| N2 `--accept-12-word <n>` | **HELD** | UI L83, L576. |
| N3 where plate codes go | **HELD** | UI L464-467: a summary screen and a check-sheet row per letter. |
| N4 overwrite, not erase | **HELD** | UI L271, L282. |
| N5 "17 or 33" reflects Create's rule | **HELD, residual** | UI L647. Holder-made existing seeds are not covered (N4). |

### R8-B (factual findings)

| R8-B id | Verdict | Notes |
|---|---|---|
| C1 Sitting image provenance | **PARTLY HELD** | (a) provenance L391-398, (c) same hardware L399-402, (d) kit notes and §10.1 L403-404, L1095-1096: held. (b) the one-way channel L505-515 is held in form, but the claim it ends on is false (R9-I1). |
| I1 plate codes have no carrier | **HELD** | Summary screen, check-sheet row, re-check that recomputes the code (L464-474, §4.6.6 L764-766). |
| I2 lockdown has no procedure | **HELD, residual** | Provisioning sitting L232-243; three standing rules L227-231. Source note: R8-B cited RUNBOOK L3 "not yet executed on hardware". That header is stale: HWINV L22-24 records three SeedHammer boards burned (2026-08-03 and 2026-09-17). See M5. |
| M1 Q and an ms1 QR | **HELD** | UI L297-305. R8-B's "Failed to import" premise is right (M3). |
| M2 SYSW caps | **HELD** | L274-278. |
| M3 delivery code across days | **Moot** | No code exists (cleartext). |
| M4 step-6 payload rows | **HELD** | L988. |
| M5 holder never runs their sitting | **HELD** | L961-964. |
| M6 final words phase | **HELD** | L414-417. |
| M7 image check scope | **HELD** | L244. |
| M8 holder's own engraver | **HELD** | L230-231. |
| M9 holder clash | **HELD** | L544-548. |
| M10 §8.1 gates | **HELD** | L995-1007. |
| N1 hot-child carve-out | **HELD** | L439-441. |
| N2 plan id in the SeedHammer's plan | **HELD** | L454, §14 item 8 L1232-1233. |
| N3 writer on the Sitting image | **HELD** | L284-285. |
| N4 overwrite | **HELD** | L271. |

### Regressions introduced by draft 10

1. **R9-I1.** "So even a bad image has no route out" (L511) is false. The read-only mount, "never goes back" and "mounts no internal disk" are enforced by the image under suspicion, and the plan drive does go back.
2. **R9-M4.** "Powered only from its own USB-PD wall supply, never a computer port" (L228-230) contradicts the image check and every payload cycle. Both run on the offline computer's bus power.
3. **R9-M5.** The provisioning prerequisite waits on a runbook that has already run on three SeedHammers, and that runbook has no `KEY_INVALID` step.
4. **R9-M6.** "`DEBUG_DISABLE` … which payload delivery needs": delivery uses PICOBOOT, not SWD.
5. **R9-M1, M2, M3.** The new QR text does not name Standard SeedQR. It names signers as public-plate readers, though Jade cannot read them. The Import Codex32 reason it relies on is wrong for 5.6.3.

---

## Part 2. New findings

### Critical

None.

### Important

#### R9-I1. "Even a bad image has no route out" is false: the one-way rules are enforced by the image they guard against

**Where:**
- §4.6.2 "Channels: one way only" L505-515: the plan drive is mounted "**read-only** (`noexec,nodev,nosuid`)"; "a drive a sitting has mounted read-write never goes back"; "so even a bad image has no route out".
- §4.6.2 "Same hardware" L399-402: "the image mounts no internal disk and uses no swap".
- §10.1 L1095-1096: "why the plan drive is one-way".
- Failure detail typed as free text, L477-479.
- §12 L1169-1171: a holder's sitting returns a key record typed into the online app.

**What is true:**
- **A mount option is the kernel's promise, and the kernel is the image's.** A tampered Refugium Sitting image (B8-C1's threat) chooses its own mount flags. It can mount the plan drive read-write, write seeds into free space, slack or a hidden file, and report a read-only mount. The user cannot see the difference (inferred, general OS fact).
- **The plan drive goes back.** Draft 10 says the online app writes "each plan to a freshly formatted plan drive". The plan drive also carries step 6's public strings and the step-3 device records (L513-514, L988), so the same stick crosses repeatedly. "Freshly formatted" is done by the online computer, which can read the stick before it formats it. Formatting does not clear unallocated blocks either.
- **Whether "a drive a sitting has mounted read-write" ever happened is known only to the image.** So the rule "never goes back" cannot be applied by the user.
- **Same hardware.** When the offline computer is the online one rebooted, a bad image can write to the internal disk, which the online OS reads at its next boot. "Mounts no internal disk" is again the image's own promise. The text gives only firmware compromise as the reason a separate computer is stronger.
- **Typed channels carry attacker-chosen text.** A failed run's detail (L477-479) is free text the image composes. A holder sitting's key record (§12) is about 110 characters the online app cannot check. Each is a low-bandwidth but repeatable route out (inferred).

**Fix:**
1. Replace "so even a bad image has no route out" with what is true: "against a bad image, the plan drive's route back is closed only by hardware".
2. *Default*: the plan drive is a USB stick with a **write-protect switch**, set on the online computer before the stick leaves it. Whether a stick's controller honours the switch against the host is *inferred* and for the plan to test. Otherwise, use a new stick per crossing, never returned.
3. Same hardware: say that a bad image can also write to the internal disk. The stronger choice is a separate computer, or a computer with its internal disk removed or encrypted with a key the image never sees.
4. Make every typed return fixed-format and checkable:
   - result codes as now;
   - failure detail as codes from a closed list (seat number, plate id), not free text;
   - a holder's key record checked against the holder's mk1 plate in the closing sitting before mint.
5. §10.1 states the residual in one line.

### Minor

- **R9-M1. Name Standard SeedQR. The Coldcard Q cannot read Compact SeedQR, and the QR is never checked** (§4.4 L294-300; §14 item 8 L1232-1243).
  - **What is true:**
    - **Coldcard Q.** It decodes Standard SeedQR (digits) as words (Coldcard `shared/decoders.py:89-95`). Its own list says "SeedQR (but not Compact SeedQR)" and "binary QR codes are not supported" (`docs/limitations.md:187-188`).
    - **Jade.** It reads both: compact first, then standard (Jade `main/process/mnemonic.c:1340-1344`).
    - **Upstream SeedHammer.** It already engraves a **Standard** SeedQR (`seedqr.QR`, 4-digit indices, `qr.M`) on its BIP-39 seed plate (`gui/gui.go:459`; `seedqr/seedqr.go` `QR`). Its codex32 plate (`backup.SeedString`, `backup/backup.go:25-30`) has no QR field.
    - **So the ms1 plate is a new layout.** The ms1 string plus a SeedQR is a new fork layout, and §14 item 8 does not list it, or the summary screen, or the check-sheet word list the fork must carry for the plate code.
    - **The QR is unchecked.** The typed read-back (L617-619) checks the string only, never the QR.
  - **Fix:**
    - say "Standard SeedQR (as upstream engraves; the Q cannot read Compact)";
    - add to §14 item 8 the ms1-plus-SeedQR layout, the summary screen and the word list;
    - require the fork to encode the QR from the same held mnemonic that passed the read-back, with test vectors.

- **R9-M2. Jade cannot read a public plate's QR** (§4.4 L301-303, "Public plates' QRs are read the same way").
  - **Jade.** A scanned text that is not a PSBT, a descriptor or a mnemonic ends in "Unhandled QR payload" (Jade `main/qrmode.c:1066-1067`).
  - **Coldcard Q.** It shows unknown text as text (`ux_q1.py:1047-1049`, `ux_visualize_textqr`). Mk4 and Mk5 have no camera.
  - **Fix:** "in v1, a public plate's QR is read only on a Coldcard Q, which shows it as text to type; Jade cannot read it".

- **R9-M3. Import Codex32 on 5.6.3 refuses a Refugium plate; it does not "make a different wallet"** (§4.6.3 L641-643; §14 item 13 L1255-1256).
  - **Payload size.** A Refugium ms1 payload is `0x00` ‖ entropy, 17 or 33 bytes (mr1 L3622-3623).
  - **What Coldcard does.** `SecretStash.encode` asserts `len(seed) in (16, 32, 64)` for HRP `ms` (`shared/stash.py:80-82`), and `import_codex32_as_secret` reports "Failed to import" (`shared/actions.py:1539-1541`). That holds for both the menu and the Q's QR route (`ux_q1.py:1000-1003`).
  - **The rule stands.** The rule is right; its reason is not. A future firmware that accepted 17- or 33-byte payloads would make a different wallet.
  - **Fix:** "Coldcard refuses it today ('Failed to import'); any codex32 import reads ms1 as a raw master secret, which is not what the plate holds, so type the words".

- **R9-M4. The power rule contradicts the bus-power steps** (§4.4 L228-230 vs L244-246 and L279-281).
  - **The conflict.** "Powered only from its own USB-PD wall supply, never a computer port" conflicts with the image check (button held "while connecting it to the offline computer") and each payload cycle ("writes in BOOTSEL on bus power"). BOOTSEL runs on bus power and the app does not (EPD L446-451).
  - **Fix:** "never from any computer port but the offline Sitting computer's, and from that only for BOOTSEL work".

- **R9-M5. The provisioning gate waits on the wrong thing** (§4.4 L241-243; §14 item 5 L1211-1212).
  - **The runbook has already run.** RUNBOOK's header still reads "not yet executed on hardware" (RUNBOOK L3), but the procedure has run on three SeedHammer II boards. #1 was burned 2026-08-03; #2 and #3 were burned 2026-09-17, with slot 1 verified, `KEY_VALID = 0x3` and `KEY_INVALID = 0` (HWINV L22-24, L77-89).
  - **The runbook has no `KEY_INVALID` step.** It treats `KEY_INVALID` only as the slot-0 revoke it forbids (RUNBOOK L46-52, step 7 L520-527).
  - **What is untested.** The step draft 10 adds, invalidating the free slots, is therefore untested on any board.
  - **Redundant rows.** `BOOT_FLAGS1` is RBIT-3, and the runbook reads all three copies (RUNBOOK L222-223).
  - **Fix:** gate on "the `KEY_INVALID` step rehearsed on a Pico 2 and then run on one SeedHammer". Write and read back all three `BOOT_FLAGS1` copies. Cite HWINV for the key burn already done.

- **R9-M6. `DEBUG_DISABLE` is not something "payload delivery needs"** (§4.4 L236-237).
  - **What it is.** `CRIT1.DEBUG_DISABLE` closes SWD. Delivery is PICOBOOT in BOOTSEL (SYSW §5.6, `picotool load … -o 0x10D00000`).
  - **Why it matters.** With debug open, "SWD reads SRAM directly" while the SeedHammer holds a seed (EPD L72-78). The units measure `debug enable: 1` (HWINV L33).
  - **Where the wording comes from.** EPD's recorded decision groups the two flags (EPD L2183-2187), which is where the wording comes from.
  - **Fix:** give the true reason: "SWD stays open by mnemonic-engrave's recorded decision; the physical-custody rule is the control". Optionally ask mnemonic-engrave whether provisioning may set `DEBUG_DISABLE` (*inferred* to leave PICOBOOT working).

- **R9-M7. OTP pages stay writable after provisioning, and OTP boot's order against the BOOTSEL button is unverified** (§4.4 L233-237, L250-252).
  - **Pages stay writable.** Provisioning writes `KEY_INVALID` but locks no page. Retail state is `LOCK_BL = 0` (HWINV L86-88). So a later BOOTSEL host can still set any `BOOT_FLAGS0` bit, `ENABLE_OTP_BOOT` among them. That bit loads an image from OTP into SRAM (otp_data.h `BOOT_FLAGS0_ENABLE_OTP_BOOT`).
  - **What the image check assumes.** The image check reads those bits. That helps only if the boot ROM, not OTP-booted code, answers a button-entered BOOTSEL. Whether the button pre-empts OTP boot, and whether secure boot requires the OTP image to be signed, could not be read this round (*inferred*).
  - **Fix:** have the provisioning sitting set `DISABLE_OTP_BOOT`, which "takes precedence over ENABLE_OTP_BOOT" (otp_data.h `BOOT_FLAGS0_DISABLE_OTP_BOOT`). That makes the question moot. Or lock pages 1-2 against bootloader writes (`LOCK_BL`), after checking that payload delivery needs no OTP write. The plan confirms the datasheet's boot order.

- **R9-M8. The button is labelled "reset", and the user cannot tell which route they took** (§4.4 L244-254).
  - **The label.** RUNBOOK L178-181: "hold the button on the control board … The manual calls it the firmware button; on the unit used here … it is physically labelled **reset**". Upstream code calls it the "BOOTSEL button" (`cmd/controller/platform_sh2.go:437-438`).
  - **Both routes look the same.** On bus power the firmware reboots into BOOTSEL before it configures the LCD (RUNBOOK L462-468; `platform_sh2.go:428-441`). A button entry and a firmware entry therefore both give a dark screen and `RP2350 Boot`. The tick rests on the button really driving the boot ROM's BOOTSEL input (QSPI SS) and not RUN (*inferred*).
  - **Fix:**
    - name the button as labelled;
    - the plan confirms its wiring;
    - add a one-time distinguishing test (*inferred*): hold it while powering from the PD supply. A true BOOTSEL button keeps the app from starting; a reset button does not.

- **R9-M9. The Sitting image's hash must be computed off the online computer** (§4.6.2 L391-398).
  - **The gap.** "The image is checked against a signed release hash … confirmed on a second device." What is confirmed elsewhere is the *expected* hash. The *actual* hash of the downloaded file or the written stick is computed by whichever computer runs the check. On the online computer, that is the distrusted machine's word again.
  - **Fix:** say the hash and signature are checked on the computer that writes the stick, which is not the online one where possible. Otherwise check the stick on a second computer before first boot.

- **R9-M10. The provisioning and image-check result codes have no defined inputs** (§4.4 L237-238, L252-253; §8.1 L995-999).
  - **Why the scheme does not fit.** Plate and run codes hash the plan id (L460-476). The provisioning sitting is "once per engraver" and serves later setups, so it cannot hash a plan id.
  - **What step 1 lacks.** Step 1 must accept the code "for the engraver the plan names", but nothing identifies an engraver to the online app. HWINV L95-101: CHIPID is "the only discriminator" between boards that run the same fork image. `picotool info` shows it in BOOTSEL, and it is the USB serial.
  - **Fix:** the provisioning code hashes the CHIPID and the read-back slot state. Step 1 records the CHIPID, typed. The image check's code hashes the plan id and the same CHIPID, so the checked engraver is the provisioned one.

### Nit

- **R9-N1.** L266-267 says "md1 and mk1 records travel in cleartext". The payload holds the **mr1** card and mk1 strings. mr1 needs a new class (§14 item 4), and its cleartext status depends on that class not being secret. `[mdmk-decode]`'s false-flag rule (L277) is defined for `ClassMDMK` only (SYSW §12.6 L1545-1556), so say the new class must adopt it.
- **R9-N2.** The heading "One card per payload, never split" (L274) reads as one card copy per payload. The body means one set per payload, with no card's chunks split. Say "One set per payload where it fits; never split a card".
- **R9-N3.** `picotool verify` compares only the ranges the UF2 covers. The payload regions at `0x10D00000` and `0x10E00000` are outside them, which is harmless for boot. Say so, so nobody reads "flash verified" as the whole chip.
- **R9-N4.** The kit note's "17 or 33 bytes" (L646-647) holds for creator-made seeds. A holder's existing seed (§4.6.3 item 2) may be 15, 18 or 21 words, and mr accepts 17-33-byte `0x00` plates (mr1 L3622-3623). Scope the note to Create's seeds or give the general rule.

---

## Part 3. Facts checked and found right

**Systemwide container (mnemonic-engrave ba03958)**
- Only secret classes are sealed. A public-only payload is cleartext, so no unlock code exists: R8-A I1's sources, plus SYSW §5.4's table (L741-745).
- The digest is shown when `pub_len > 0`, compared once per payload (SYSW §5.4 L717-787). It uses EPD §6.6's display form, "first 16 bytes, 8 groups of 4" (SYSW L153; EPD L929). `me sysw pack` prints it to stderr (SYSW L919-922). The device's display was confirmed on hardware (SYSW L946-951). Declining the comparison unloads the payload (SYSW §13 D13).
- Section cap 32,734 bytes, region 64 KiB, magic `MNEMSYSW`, region address `0x10D00000` (`sysw/wire.rs`, const-asserted). No record-count constant.
- `me sysw wipe` writes a full-region image with default fill `random`, delivered by the same `picotool load` (SYSW §5.5 L838-870, §5.6 L939-944). The firmware never writes flash (SYSW D10).
- Linkable as a library: `crates/me-cli` has `[lib] name = "mnemonic_engrave"` with `pub mod sysw` (`Cargo.toml`, `lib.rs`). `sysw::pack`, `pack_with` and `open` are public (`sysw/mod.rs:409-676`).
- `[mdmk-decode]`: an unconfirmed `ClassMDMK` record counts as secret for F1 (SYSW §3.3.3 L496-510, §12.6).

**Boot keys, OTP, BOOTSEL**
- Four slots; `KEY_VALID` bits 0-3, `KEY_INVALID` bits 8-11 (RUNBOOK open item 2; otp_data.h).
- `KEY_INVALID` "prevent[s] it from ever becoming valid"; "Boot keys are considered valid only when KEY_VALID is set and KEY_INVALID is clear" (otp_data.h `BOOT_FLAGS1`).
- Invalidating the free slots removes the lost-key recovery ("Burn a fresh key into the next slot", RUNBOOK L535-537), as UI L233-234 says.
- Slot 0 left valid keeps official releases bootable (RUNBOOK step 7 L520-527, open item 5), so "any official SeedHammer-signed release" is a real gap (UI L239-241).
- The flashed file is the signed UF2 (RUNBOOK L455-456). The build is reproducible to a CI artifact (RUNBOOK L107-113).
- On non-PD power the firmware calls `rebootIntoBOOTSEL()` itself (`platform_sh2.go:413-441`), so "on non-PD power it drops into BOOTSEL by itself" is right.
- "The running firmware cannot prove which image it is"; `picotool verify` is trustworthy only when the mask ROM reads (MNEMONIC-INTEGRATION §5).
- The procedure has run on SeedHammer hardware (HWINV L22-24); see M5.

**Coldcard (5.6.3)**
- The Q's QR scan routes `ms1`/`cx1`/`cw1` to `import_codex32_as_secret` (`decoders.py:72-78`, `ux_q1.py:1000-1003`), as UI L298-299 says.
- Standard SeedQR is decoded as words and loaded: as a temporary seed from the main menu's Scan Any QR, or as master on a blank Q (`decoders.py:89-95`; `ux_q1.py:983-990`; `flow.py:454, 573`). So "the Coldcard Q … restore[s] the right wallet" holds for Standard SeedQR. Seed lengths are 12, 18 and 24 (`stash.py:18`).
- USB Port toggle (UI L566-569): as R8-A N1.

**Jade**
- Reads Standard and Compact SeedQR (`mnemonic.c:1303-1344`); offers "Scan SeedQR" at unlock (`ui/dashboard.c:187, 250-254`).

**SeedHammer II upstream (ea4b65b)**
- No camera; touchscreen and NFC (as before).
- Computes the no-passphrase master fingerprint from the words (`gui/gui.go:454-491`, `masterFingerprintFor`), so the plate code is computable on the device (UI L462-463).
- Engraves a Standard SeedQR on BIP-39 plates (`gui/gui.go:459`).

**mr1**
- ms1 payload `0x00` ‖ entropy, 17-33 bytes; `0x02` form for non-English (mr1 L3614-3627). "17 or 33" is right for Create's 24-word or 12-word seeds.
- `--accept-12-word <n>` per seed (as R8-A).

**Other draft-10 text checked**
- The plate code is the letter plus 4 words. The online app can recompute it only for a no-passphrase seed, since the export's `[fp/path]` fingerprint is the passphrase one otherwise (UI L467-471). That logic is sound.
- The digest, the overwrite and the cycle order in step 6 (L988) match SYSW §5.6.
- §13 still lists camera read-back as later, consistent with UI L301-302.
