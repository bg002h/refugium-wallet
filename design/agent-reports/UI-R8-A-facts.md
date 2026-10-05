R8-A: 0 Critical / 3 Important / 7 Minor / 5 Nit

# R8 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 9 (49d19b5)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 1180 lines. "UI Lnn" is a line of that file at 49d19b5.
- **Ground truth:**
  - mr1 spec `mnemonic-refugium/design/SPEC_refugium_mr1.md` at 384a9a1 ("mr1 Lnn"); build `/home/claude/mr-build`.
  - mnemonic-engrave at ba03958: `design/SPEC_systemwide_payloads.md` ("SYSW"), `design/SPEC_encrypted_payload_delivery.md` ("EPD"), `design/RUNBOOK_custom_boot_key.md` ("RUNBOOK"), `design/HARDWARE_INVENTORY.md`, `design/MNEMONIC-INTEGRATION.md`, `design/IMPLEMENTATION_PLAN_systemwide_payloads.md`, and the Rust in `crates/me-cli/src/{main.rs,sysw/*}`.
  - Firmware clones: Coldcard 3e32e32 (5.6.3), Jade, SeedHammer II upstream ea4b65b.
  - RP2350 OTP semantics: pico-sdk `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h` (master, fetched 2026-10-04; its field descriptions are the datasheet's register text) ("otp_data.h Lnn").
- Facts read in source carry a file and line. Anything not read in source is marked **(inferred)**.

---

## Part 1. R7 disposition

### R7-A

| R7-A id | Verdict | Notes |
|---|---|---|
| I1 Mk4/Mk5 unplug kills temporary seed | **HELD** | UI L499-505: the signer stays on its cable; the "do not unplug" line; USB Port toggle as *default*. Source now settles most of the *inferred* clause (R8-N1). |
| I2 payload caps, queue | **HELD, residual** | Queue, canonical records, erase after the last payload, step-1 cycle count (L249-257, L262). Residual: the SYSW cap is stated as "set by its spec", and it is very different from Sealed Payload's (R8-M5). |
| I3 Sealed Payload frozen | **HELD** | Brian ruled the systemwide container (D16, L80; L239-244). But the text built on that ruling carries EPD's sealing model into a container that does not seal public records (R8-I1). The SYSW status line is also wrong (R8-M1). |
| I4 kit-note byte count | **HELD** | L579-583: "one byte 00 followed by the BIP-39 entropy (17 or 33 bytes in all) … drop the leading 00 byte". Matches mr1 L3619-3624. See R8-N5. |
| M1 plan does not ride the payload | **HELD** | L266-267, L402-405, §14 item 8 L1154-1155. |
| M2 SeedHammer cannot erase; cable sequence | **HELD** | L254-257, L392-401, §14 item 8 L1161-1163. |
| M3 PICOBOOT writer | **HELD** | L263-265, §14 item 5 L1136-1137. |
| M4 passphrase label | **HELD in form, moot in fact** | L258-261. A Refugium payload carries no secret record, so `me sysw pack` ignores any passphrase and nothing is unlocked (R8-I1). |
| M5 plate code | **PARTLY HELD** | Shown only after the read-back; the app never shows the fingerprint first (L410-415). New problem: the passphrase-seed clause asks for a "letter part" of a hash (R8-M3). |
| M6 holder code inputs | **HELD** | L423-425. |
| M7 card carries no xpub | **HELD** | L653-657: compared with the seat's mk1 plate, typed and verified against the card, plus the card's fingerprint. |
| M8 §7 (3) `--hot-on` | **HELD** | L852-856 matches mr1 L13634-13640, conditioned on a hot seat on the first new set. |
| N1 "first 8 hex" | **HELD** | L411. |
| N2 masters-first rationale | **HELD** | L533-536. |
| N3 encrypted-section admission | **Moot** | The container changed. In SYSW, public classes always go to the cleartext section (R8-I1). |

### R7-B (factual findings)

| R7-B id | Verdict | Notes |
|---|---|---|
| C1 BOOTSEL on the distrusted computer | **HELD, residual** | Never connected to the online computer (L218-223). The offline host seals and writes (L233-238, step 6 L919). OTP lockdown and image check are prerequisites (L224-232, §14 item 5). Residuals: the image check trusts whatever answers as BOOTSEL (R8-I2); it is compared with the wrong file (R8-M2); the lockdown's costs and gaps are not stated (R8-M4). |
| I1 Mk4/Mk5 unplug | **HELD** | As for A7-I1. |
| I2 where secrets are shown | **HELD** | L385-391; item 7 L548-558; §4.6.4 L597-599. |
| I3 SeedHammer custody and power-off | **HELD** | L392-401; item 7 L555-558; item 9 L563-564. Matches EPD §2.3 L346-363. |
| I4 Receive before step 9 | **HELD** | §7 L894-897, §8.1 L941-943. |
| M1 passphrase parent | **HELD** | L610-613. |
| M2 delivery passphrase | **HELD in form, moot** | As for A7-M4 (R8-I1). |
| M3 payload limits, step-6 mechanics | **HELD** | L249-257. Caps: R8-M5. |
| M4 engraving hours | **HELD** | L367-370. "About 21 minutes for one cut" is EPD L88, L191, L352-353. |
| M5 guessable plate code | **PARTLY HELD** | As A7-M5 (R8-M3). |
| M6 failure detail | **HELD** | L420-422. |
| M7 `--seat-lines` from the printed sheet | **HELD** | L659-661. |
| M8 one seed at several seats | **HELD** | L492-495. |
| M9 holder clash | **HELD** | L483-484. |
| M10 plate-only signing line | **HELD** | L695-697. |
| M11 "no seed reaches any computer" | **HELD** | L215-216. |
| N1-N3 | **HELD** | L411; L437-439 (`tb1p`, `bcrt1q` listed); L497-499. |

### Regressions introduced by draft 9

1. **R8-I1.** The systemwide-container text keeps EPD's model: a sealed payload, an "encrypted section only" rule and a 12-word unlock code. SYSW encrypts only secret-class records. A payload of card and mk1 strings is cleartext, and `me sysw pack` ignores the passphrase.
2. **R8-I2.** The new image check relies on `picotool verify` being answered by the boot ROM. The normal way the machine reaches BOOTSEL on a computer is a firmware-initiated reboot.
3. **R8-I3.** The new QR-on-plates text (D15, L274-278) sends a reader to "a signer". A Coldcard Q's general QR scan imports an `ms1` QR as a raw Codex32 master: the Import Codex32 hazard by a new route.
4. **R8-M1.** "That spec is still a draft before its first review, with no code yet" is false.
5. **R8-M2, M3, M4, M6, M7.** These are smaller errors in the new §4.4, §4.6.2 and step-3 text.

---

## Part 2. New findings

### Critical

None.

### Important

#### R8-I1. The systemwide container never encrypts md1/mk1 (or any public) records: there is no sealed variant for Refugium's payload, no "encrypted section", and no unlock code

**Where:**
- §4.4 L239-241: "its sealed variant, which unlocks once per session".
- L245-248 "**Encrypted section only.** The card and mk1 strings never go in a cleartext section … The ciphertext is treated as published".
- L258-261 "**The unlock code** is the payload's generated passphrase: 12 BIP-39 words".
- L254-257 ("type the unlock code").
- Step 6 L919 ("its delivery code").
- §14 item 4 L1124-1128.

**What is true:**
- **SYSW sorts records by class, and only secret classes are sealed.**
  - `split()` puts a record into the encrypted part only when `classify_with(&r, adm).is_secret()` (`crates/me-cli/src/sysw/mod.rs:592-603`).
  - `is_secret()` is true only for Mnemonic, Codex32Secret, Passphrase, Preimage and Phrase (`sysw/record.rs:92-101`). `MdMk`, `Descriptor` and `Address` are "deliberately NOT" secret: "a leak costs privacy rather than funds" (`record.rs:109-111`).
  - The test `sealed_round_trips_with_the_secret_encrypted` asserts "the md1 stays public" (`sysw/mod.rs:745`).
- **A payload with no secret record is not sealed at all.** `me sysw pack` prints "NOT SEALED — no record in this payload is secret material, so there is nothing to encrypt. The container is cleartext", and adds "{flag} is IGNORED here, deliberately … a passphrase would have opened nothing and protected nothing" (`crates/me-cli/src/main.rs:2589-2604`). `Header::sealed()` is `ct_len > 0` (`sysw/wire.rs:119-121`).
- **Authentication for public records is the operator-compared digest, not an AEAD tag.**
  - With `pub_len > 0` the device shows EPD §6.6's 16-byte digest at load. The operator compares it with the one `me sysw pack` prints to stderr, once per payload (SYSW §5.4 L717-787, table L732-736; §5.6 L929-932; `[compared]` §12.2 L1478-1488).
  - The display form is 8 groups of 4 hex (SYSW §2.1 table, citing EPD §6.6).
- **Unconfirmed card sets are flagged as secret.** `[mdmk-decode]` (SYSW §12.6 L1545-1556): a `ClassMDMK` record whose card set does not reassemble and decode in the same payload counts as SECRET for the flags. The load then shows F1, "this secret is unencrypted in flash" (§3.3.3 L500).
- **So the text as written cannot be built.** On SYSW as it stands, Refugium's set-revealing xpubs sit in **cleartext** at `0x10D00000` until wiped. There is no unlock code to show. The control the user needs is a digest comparison, which the spec never mentions.

**Fix:**
1. Rewrite L245-261 and step 6 for SYSW as it is:
   - the payload is cleartext;
   - the sitting shows the payload digest (8 groups of 4 hex), and the user compares it on the SeedHammer at load;
   - the region is wiped right after the last plate, as now.
   - Drop "unlock code" and "delivery code", or keep them only under the next point.
2. If the xpubs must not sit in cleartext flash (the reason L245-247 gives), that is a new ask for mnemonic-engrave's cross-repo entry (§14 item 4). It needs either:
   - a `pack` option that seals public classes too (EPD's `me seal` default); or
   - an mr1/mk1-for-Refugium class that SYSW treats as secret for sealing.

   Mark it *pending* Brian. Name the `[mdmk-decode]` rule for the mr1 class in the same ask.
3. Never split one card's chunks across payloads (R8-M5), or the load raises F1 falsely.

#### R8-I2. The image check is only as good as the BOOTSEL entry, and the ordinary entry on a computer is a reboot the running firmware performs

**Where:** §4.4 L229-232 ("verifies the flash image … (`picotool verify`, read by the boot ROM) and reads the boot-key slots"); L218-221 ("the running firmware cannot prove which image it is"); step 3 L916; L254-255.

**What is true:**
- **Firmware-initiated BOOTSEL.** On a computer port without a 20-28 V PD contract, the running firmware itself calls `rebootIntoBOOTSEL()`: it writes watchdog scratch registers and calls `machine.CPUReset()` (upstream `cmd/controller/platform_sh2.go:413-425`, called at L439; RUNBOOK L464-466). Firmware that is already hostile need not do that. It can stay running and answer the host itself.
- **The trustworthy route is the button.** MNEMONIC-INTEGRATION.md L94-96 says `picotool verify` is trustworthy "because the mask ROM does the reading — the firmware is not running to lie about itself". That holds only when the boot ROM really took BOOTSEL: cold power-up with the BOOTSEL button held. RUNBOOK L178-181: "hold the button on the control board while connecting USB … labelled **reset** … Only the moment of power-up matters".
- **A USB ID check proves nothing** (inferred). RUNBOOK L183-187 treats `2e8a:000f RP2350 Boot` as proof. A USB device's firmware chooses its own VID/PID and could present that ID and a PICOBOOT-shaped interface. A malicious image could then answer `picotool verify` and `otp get` reads with the expected bytes.
- **Flag a pending check.** Whether the button is reachable without opening the enclosure is not in any document read (inferred: "on the control board").

**Fix:** §4.4 states that the image check:
- starts from a powered-off machine;
- enters BOOTSEL by holding the BOOTSEL/reset button at power-up, never via the firmware's own reboot on bus power;
- counts as passed only on that route.

If the button is inside the case, say so and give the step. The step-3 result code covers the route ("button-entered BOOTSEL" ticked).

#### R8-I3. "Read by another offline device with a camera (a signer …)": a Coldcard Q's general QR scan turns an `ms1` QR into a raw Codex32 master, the Import Codex32 hazard by a new route

**Where:** D15 L79 ("Steel plates carry QR codes against damage"); §4.4 L274-278 ("read by another offline device with a camera (a signer or the offline computer) … Which plates carry which QR form is the fork's and the plan's"); "Never Import Codex32" L575-583.

**What is true:**
- **Recognition.** On the Q, `decode_qr_result` → `decode_secret` recognises any QR beginning `ms1`/`cx1`/`cw1` as `'codex32'` (Coldcard `shared/decoders.py:72-78`, reached from L173-177).
- **Import.** `scan_anything` then calls `import_codex32_as_secret(value, tmp, 'Codex32 from QR')` (`shared/ux_q1.py:938-1003`). That is the same function as the menu import. It encodes the share as the device secret: `seed.SecretStash.encode(codex32=share)`, then either `set_ephemeral_seed` or `set_seed_value` (`shared/actions.py:1514-1536`).
- **The result is the hazard L575-577 forbids.** An `ms1` plate's QR, scanned on a Q, silently loads a different wallet. On a Q with no seed yet it becomes the master. The kit notes' "type the words" rule does not mention QR.
- **Exposure.** A damaged plate is exactly when a QR is used, so an heir has no other route.

**Fix:**
- Decide the ms1 plate's QR form now, not "the fork's and the plan's". Either:
  - the QR holds the BIP-39 words (SeedQR/CompactSeedQR, which the Q imports correctly as `'words'`); or
  - the QR holds the `ms1` string and the guides and kit notes say "never scan this QR on a Coldcard: it imports it as a different wallet; decode it on the offline computer".
- Route the wording to the mr1 thread with §14 item 13.
- Jade's handling of an `ms1` QR was not read (inferred: not supported).

### Minor

- **R8-M1. SYSW is not "a draft before its first review, with no code yet"** (L243-244; §14 item 4 L1127-1128, "That spec must pass its own review first").
  - **Review.** SYSW went through R0 rounds 0-6 (`design/agent-reports/systemwide-payloads-spec-R0-round0..6.md`; round 6 verdict "0 Critical, 1 Important, 2 Minor, 1 Nit", L244). The implementation plan reads "Spec … at `08d3239`, R0-closed" (`IMPLEMENTATION_PLAN_systemwide_payloads.md` L3).
  - **Code.** It is implemented: `crates/me-cli/src/sysw/*`, `me sysw pack|wipe|show`, and fork stages 1-13 (`agent-reports/sysw-stages-*-impl-log.md`). The delivery command was rehearsed on hardware (SYSW §5.6 L946-954).
  - **Why the error.** Only SYSW's header (L3-5, "DRAFT, pre-R0") is stale.
  - **Fix:** "reviewed (R0-closed) and shipped; admitting mr1 needs a new class under its §5.3 Rust-first rule, with vectors". Drop "must pass its own review first".

- **R8-M2. The image is verified against the *signed* UF2, not "the reproducible fork build"** (L229-231).
  - **What is flashed.** The flake's build ends with `picosign sign -clear`, which zeroes the signature (RUNBOOK L36-38). What is flashed is the owner-signed file: `picotool load --verify ${FW%.uf2}.signed.uf2 # the SIGNED file` (RUNBOOK L455-456). MNEMONIC-INTEGRATION L94 likewise says `picotool verify <signed.uf2>`.
  - **What that means.** The reproducible build alone will not match flash. The reference is the reproducible image plus the owner's signature: a key-specific file the user must carry to the offline computer.
  - **Fix:** say "against the signed image built from the reproducible fork build (its unsigned part re-derivable by anyone, the signature checked against the slot's key hash)".

- **R8-M3. "For a passphrase seed the app can check only the letter part" cannot work with a hashed code** (L410-417).
  - **Why.** The code is "4 words from a hash of the plan id, the letter and the seed's no-passphrase master fingerprint". A hash has no separable letter part. For a passphrase seed the online app has only the passphrase fingerprint (from the key record), so it can recompute nothing.
  - **Fix:**
    - make the code `<letter>` plus 4 hash words, so the letter is checkable on its own; or
    - for passphrase seeds, have the export also report the no-passphrase fingerprint, or accept any 4 words and say so.
  - Also name the plate code's word list. It is computed on the SeedHammer, so the fork must carry it.

- **R8-M4. OTP lockdown: costs and gaps not stated** (L224-228; §14 item 5).
  - **Confirmed now.** `KEY_INVALID` (BOOT_FLAGS1 bits 8-11) "Mark a boot key as invalid, or prevent it from ever becoming valid … recommended to mark any boot key slots you don't intend to use as KEY_INVALID, so that spurious keys can not be installed at a later time" (otp_data.h, `OTP_DATA_BOOT_FLAGS1_KEY_INVALID`). `LOCK_BL` is a bootloader-honoured field with "No hardware effect" (otp_data.h `PAGE2_LOCK1_LOCK_BL`).
  - **Gaps and costs:**
    - **Slot 0 stays valid.** mnemonic-engrave keeps SeedHammer's own key valid on purpose (RUNBOOK L516-523; HARDWARE_INVENTORY L76-81, `KEY_VALID = 0x3`). So a BOOTSEL host can still load **any official SeedHammer-signed release**, older ones included. Lockdown does not stop that; only the image check catches it.
    - **No recovery from a lost signing key.** Invalidating the free slots removes RUNBOOK's recovery for a lost signing key ("Burn a fresh key into the next slot", RUNBOOK L535-537). It is irreversible.
    - **Two flags must stay clear.** EPD §12 item 4 (L2183-2186) records that `DEBUG_DISABLE` and `DISABLE_BOOTSEL_*` are incompatible with payload delivery, so the lockdown must not set them.
  - **Fix:**
    - state these three points;
    - have the image check also read `KEY_VALID`/`KEY_INVALID` and `BOOT_FLAGS0`'s OTP-boot bits (`ENABLE_OTP_BOOT`/`DISABLE_OTP_BOOT`, otp_data.h). OTP boot loads code from OTP into SRAM, so a check of flash alone does not cover it.
    - Lower the *inferred* tag to "bit layout confirmed in pico-sdk; lockdown untested on a SeedHammer".

- **R8-M5. SYSW's caps, and card sets split across payloads** (L249-253; step 1 card L370).
  - **The caps.** SYSW's section cap is **32,734 bytes** (`sysw/wire.rs:40-60`, "RAISED from 8191"), inside a 64 KiB region. `pack` has no record-count cap; it checks only iterations, passphrase and region bounds (`sysw/mod.rs:466-520, 659-668`). A `3of5-2heirs` set's public strings are about 116 records and well under 32 KB (inferred, from EPD's 2 records per mk1 card), so it most likely fits **one** payload.
  - **Splitting.** Under `[mdmk-decode]` (R8-I1), a card set split across payloads loads with a false "secret unencrypted" flag.
  - **Fix:**
    - state SYSW's caps by number;
    - say the library never splits one card's chunks across payloads;
    - have step 1 count cycles from the real cap.

- **R8-M6. The engraver gates are not in §8.1, and step 1 has no input for the lockdown state** (§8.1 L926-927; step 3 L916; §4.6.2 L370-371; §4.4 L227-228).
  - **§8.1.** Step 3's row says it opens only after the offline image and boot-key check, but §8.1 does not list that gate.
  - **Step 1.** Step 1's card "refuses an engraver whose provisioning state is unknown". The online computer never connects to the SeedHammer (L218), so it can learn that state only from a sitting.
  - **Fix:**
    - add the check's result code to §8.1's step-3 gate;
    - define an "engraver check" sitting, one or more per engraver, whose result code records the lockdown (and the slot hashes) for step 1.

- **R8-M7. "Read by … the offline computer" contradicts §13 and §10.1** (L277).
  - "Camera read-back of plates" is listed as **later** (§13 L1116), and §10.1 L1016 says "when camera read-back arrives". The Refugium Sitting image has no QR-reading feature in v1.
  - **Fix:** say v1 reads plate QRs only with a named signer (R8-I3's caveat applies), or move QR read-back into v1 scope.

### Nit

- **R8-N1. The Coldcard USB Port toggle is applied live, without a reboot** (L502-504, "whether that keeps a temporary seed is *inferred*").
  - **Path.** The path is right: `SettingsMenu` → `MenuItem('Hardware On/Off', menu=HWTogglesMenu)` → `ToggleMenuItem('USB Port', 'du', ['Default On', 'Disable USB'], … on_change=change_usb_disable)` (Coldcard `shared/flow.py:135-138, 190-192`).
  - **Live effect.** `change_usb_disable` calls `disable_usb()`/`enable_usb()` at once (`shared/actions.py:2452-2463`). `disable_usb` is `pyb.usb_mode(None)` (`shared/usb.py:141-149`): data only, no reset, so RAM and the temporary seed are untouched. No predicate hides the menu while a temporary seed is active.
  - **Fix:** narrow the *inferred* to "confirm on hardware".
- **R8-N2.** mr's flag is `--accept-12-word <n>`, per seed (mr1 L369, L6303; `create.rs:180` `Vec<usize>`; text in `seedrun.rs:22`). L511 and D15 L79 write it bare.
- **R8-N3. Where the plate codes go between power-off and the online computer** (L397-398, L548-550, L563-564).
  - Plate codes show on the SeedHammer only after each read-back, the machine must be off before the online computer opens, and the codes are typed into the online app afterwards. So they must be written down in between.
  - **Fix:** say where, for example on the check sheet, which uses the same non-BIP-39 list.
- **R8-N4. SYSW's region is overwritten, not erased** (L237-238, L400-401, step 6 L919, §8.2 L974).
  - SYSW's own route is `me sysw wipe --out wipe.bin` (default fill **random**) then `picotool load --verify -t bin -o 0x10D00000` (SYSW §5.5 L838-891, §5.6 L939-944). `picotool erase -r` also works physically, but SYSW chose the overwrite.
  - **Fix:** name the route.
- **R8-N5. Why "17 or 33 bytes" holds** (L580-581). It is true because Create takes only 24 words, or 12 by override (D15). mr accepts 17/21/25/29/33-byte `0x00` plates (mr1 L3621). If Guided ever admits an existing holder seed of 15, 18 or 21 words, the note is wrong. Say the note reflects Create's rule.

---

## Part 3. Facts checked and found right

**Boot keys and BOOTSEL**
- "In BOOTSEL a USB host can read and write flash and … burn its own boot key" (L218-221):
  - RUNBOOK L46-50: four slots, `driver/otp/` never writes page locks, `DEBUG_DISABLE`, `KEY_INVALID` or BOOTSEL-disable flags, "PICOBOOT/OTP access over plain USB stays open on a sealed unit";
  - pristine retail state is `LOCK_BL=0` (RUNBOOK L209-215; HARDWARE_INVENTORY L84-87);
  - a sealed RP2350 accepts a spare-slot write (RUNBOOK L566-571, demonstrated on a Pico 2).
- "The running firmware cannot prove which image it is": MNEMONIC-INTEGRATION L89-91; EPD §2.2 item 7.
- `KEY_INVALID` is the right "free slots invalidated" mechanism (otp_data.h; R8-M4).

**Payload writing and cycle**
- `picotool verify` exists and is the documented attestation route (MNEMONIC-INTEGRATION L94-96), with R8-I2's caveat.
- Payload writing is a host operation in BOOTSEL on bus power; the firmware never writes flash:
  - EPD §4 L432, L447-451; §4.1 L455-458;
  - SYSW §13 D10 L1593;
  - SYSW §5.6 L939-944 (`picotool load --verify -t bin -o 0x10D00000`).
- The cycle matches EPD §4: start powered off, BOOTSEL write, move to the 20-28 V PD supply, engrave, reconnect.

**Systemwide container**
- Its own region `0x10D00000`-`0x10D10000`, magic `MNEMSYSW` (SYSW §4 L515-519, §4.1; `sysw/wire.rs:9-18`).
- The sealed variant unlocks once per session; the store lives until power-off (SYSW §1 decision 5 L43-44; §3.2 L255-257; §3.2.1 L294-300).
- Sealed Payload stays frozen (SYSW §1 decision 1).
- mt1 precedent: `seal/record.rs:173`, "mt1 records belong to the systemwide container (`me sysw pack`)".
- Passphrase modes: none, user-supplied (BIP-39 words only since 2026-08-12), generated 2-24 words with default 12 (SYSW §1 decision 8 and its narrowing; `sysw/wire.rs:25-27`; §5.6 table). Moot for Refugium (R8-I1).
- Records must be canonical (EPD §6.4, inherited by SYSW §5.3.1). Sealed Payload's caps of 24 records and 8191 bytes are right as stated.

**SeedHammer power and memory**
- "Firmware never writes flash; RAM until power-off; do not leave it; power it off" (L392-398) matches EPD §2.3 L346-363 and §4.1.
- No upstream BIP-39 passphrase entry (no `passphrase` in upstream `gui/*.go`).
- The no-passphrase master fingerprint is computable on the SeedHammer (upstream `gui/gui.go:482-491`).

**Coldcard**
- Mk4/Mk5 have no battery, the Q does (R7, `shared/version.py`).
- The USB Port toggle path and its live effect (R8-N1).
- Entropy advisory levels 5.6.0 / 1.5.0Q / 4.2.0 / 6.6.0 (Coldcard `releases/ChangeLog.md:1-9`).
- Derive Seed B85 / Derive Seeds (BIP-85) label (`shared/flow.py:428`).

**Jade**
- The BIP85 menu offers 12 or 24 words (Jade `main/ui/mnemonic.c:113-121`; dashboard "BIP85" `main/ui/dashboard.c:349`).

**mr1 rules**
- Hot child length: `--hot-child <letter>:<12|24>`; a 12-word derived child needs no `--accept-12-word` (mr1 L124, L6313-6314, L8708-8709). §4.6.4 L595-597 matches.
- 12-word cold seeds: mr's rule text "a 12-word seed needs `--accept-12-word N`: only for a seed whose word 1 came at random" (`seedrun.rs:22`). Refugium's random word 1 satisfies it.
- §7 (3): `--hot-on <first new set>` only where it has a hot seat, otherwise refuse (mr1 L13634-13640; `--hot-on` preconditions mr1 L8061-8067, L10994-10996).
- Kit-note payload: `0x00` ‖ entropy, id `entr`, threshold 0, share `s` (mr1 L3619-3624). Coldcard's Import Codex32 is a raw-master import (`shared/actions.py:1514-1536`).
- §4.6.5 seat-key lines compared with the seat's mk1 plate and the card's fingerprint. This matches mr's sealed-bag check, "the creator checks the whole card, each bag's mk1 plates included" (mr1 L6858-6859, per R7).
