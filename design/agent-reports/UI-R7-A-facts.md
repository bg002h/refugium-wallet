R7-A: 0 Critical / 4 Important / 8 Minor / 3 Nit

# R7 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 8 (1d542b4)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 1061 lines. "UI Lnn" is a line of that file.
- **Ground truth:**
  - mr1 spec, `mnemonic-refugium/design/SPEC_refugium_mr1.md` at master 384a9a1 ("mr1 Lnn");
  - build `/home/claude/mr-build` at 2a5ff12;
  - mnemonic-engrave at ba03958: `design/SPEC_encrypted_payload_delivery.md` ("EPD"), `design/SPEC_systemwide_payloads.md` ("SYSW"), and `crates/me-cli/src/seal/*`, `sysw/*`.
- **Firmware** (read-only clones in the scratchpad): Coldcard 3e32e32 (5.6.3); Jade 9432657; SeedHammer II upstream ea4b65b.
- Facts read in source carry a file and line. Anything not read in source is marked **(inferred)**.

---

## Part 1. R6 disposition

### R6-A

| R6-A id | Verdict | Notes |
|---|---|---|
| I1 Coldcard temporary seeds are RAM-only | **HELD in text, broken by a regression** | §4.6.3 item 6 (UI L447-454), item 8 (L466-469), §10.3 (L940-942) and §14 item 9 (L1048-1051) now say: one at a time, made, typed, checked and exported in one go, Seed Vault off. But draft 8's new words/export split unplugs the signer between the words and the export (L418-419, L437-438). On a Mk4 or Mk5 that is a power cycle, so the temporary seed is gone before its export (R7-I1). |
| I2 `--hot-on` for a later hot seat | HELD | §4.6.1 L270-276, §12 L984-986, step 2 L806 match mr1 L8061-8067: a hot seat on the named card. |
| I3 holder `sc:` | HELD | Sealed and executor-mode heirs report the `--seat-lines` pass line (L572-574). Open holders read `sc:` from `member --as policy` and compare it with the closing sitting's `sc:` for that seat's mk1 plate (L575-579; mr1 L12150-12166). The device record is in (L576). §12 returns a key record (L982-984). New, smaller: what goes into the holder's result code (R7-M6). |
| I4 hot-seed index | HELD | L503-510 match mr1 L8190-8219: 0…15, a floor from every card plus `--retire-child`, `--first-hot-child`, the first free index, all others refused. |
| I5 typed read-back | HELD | §4.4 L225-230, §4.6.3 item 7 L458-465, §14 item 8. |
| M1 Jade unlock binding, step number | HELD | L180-183. |
| M2 `--seat-lines` missing from the build | HELD | §14 item 5 L1020-1021. |
| M3 §9 "seat key:" naming, passphrase rule | HELD | L875-878. |
| M4 reused seeds matched by fingerprint on the SeedHammer | HELD | L294-297, L432-433. |
| M5 dice wording | HELD | L420-421. Masters-first ordering is in L444-446; see R7-N2. |
| M6 "engraving completed" | HELD | L229-230, step 6 L810. |
| M7 §7a residuals and the `hot_child` row | HELD, one residual | (a)'s conditions, the payer line, "no `--hot-on`" and the row's preconditions are all in (L720-721, L730-735, L747; §4.1 L115). The several-new-sets sentence is unconditional (R7-M8). |
| M8 restore checks a fingerprint | HELD | L601-604. |
| M9 two errors in §12 | HELD | L978-984. |
| M10 §14 item 9 vs item 4 | HELD | |
| M11 D14 row | HELD | L74. |
| M12 address view per device | HELD | L195-200. |
| M13 step 9 vs `current` | HELD | L813, §8.1 L829-830. |
| M14 T2 Macs | HELD | L307-312, *inferred* as marked. |
| M15 Jade seed persistence | HELD | L181-183, L455-456. |
| M16 device records in the sitting | HELD | L378-379, L532, L549-551. |
| N1 to N6 | HELD | N3: "the 10 characters after its prefix and its last 10" (L364-365) gives 20 free characters, so 100 bits is right. |

### R6-B (factual findings)

| R6-B id | Verdict | Notes |
|---|---|---|
| I1 words shown beside the online computer | HELD as written; **regression** | The two phases are in (L386-388, L417-441). The "signer unplugged" clause breaks Coldcard Mk4/Mk5 temporary seeds (R7-I1). |
| I2 Seed Vault | HELD | Off by default. Advanced adds a per-seed tick, a D-2 reminder and an abandon line (L451-454, step 7 L811, §8.2 L863). Coldcard facts confirmed: Seed Vault is "Default Off" (`shared/flow.py:345-351`). |
| I3 result codes, stale keys on resume | HELD in form | L341-352, L478-479, §8.1 L819-820. How sound the plate code is: R7-M5. |
| I4 parentage before live | HELD | L511-519, §8.1 L823-825, §7 L793-794. |
| I5 compromise runs off the suspect computer | HELD | L707-712, L722-725. |
| I6 waypoint watched | HELD | L737-741. |
| I7 resumable closing sitting | HELD | L536-540, L317-319. |
| I8 holder-made sealed seat bound by machine | HELD in intent | L554-558. "Compares it with the steel card" names a key the default card does not carry (R7-M7). |
| I9 holders first | HELD | L403-409, §8.1 L817-818. |
| M1, M2, M3, M4, M5, M6, M7, M9, M10, M11, M12, M13, M14 | HELD | |
| M8 accessibility | HELD | L320-324, L667-670. |
| M15 kit note for heirs without tools | **HELD in form, wrong in fact** | The new line says the plate carries "BIP-39 entropy (16 or 32 bytes)". A Refugium ms1 payload is `0x00` ‖ entropy, 17 or 33 bytes (R7-I4). |
| N1 to N4 | HELD | |

**Regressions in draft 8:**
- **R7-I1.** The words/export split's "signer unplugged" kills Mk4/Mk5 temporary seeds.
- **R7-I4.** The new kit-note line gives the wrong byte count.
- **R7-I2, R7-I3, R7-M1 to M4.** The new §4.4 USB channel text misstates what mnemonic-engrave's payload can carry and how it is driven.

---

## Part 2. New findings

### Critical

None.

### Important

#### R7-I1. "The signer is unplugged from the online computer" for the words phase destroys a Coldcard Mk4/Mk5 temporary seed before its export

**Where:**
- §4.6.3 item 4 (UI L417-419): "The signer is unplugged from the online computer."
- Item 5 (L437-438): "the user plugs it into the online computer, which exports the key".
- Item 6 (L447-450): temporary seeds are "made, typed, letter-checked and exported in one go".
- Step 3 row (L807).

**What is true:**
- **The Mk4 and Mk5 have no battery.**
  - `shared/version.py:90` sets `has_battery = False`.
  - Only the Q build sets it true (L100-105, `LCD_TEAR` probe).
  - The Mk5 is the Mk4 build with `STRAP_MK5` (L112-118).
  - So a Mk4 or Mk5 runs only while its USB-C cable carries power. Unplugging it is a power-off.
- **A temporary seed does not survive a power-off.**
  - It is held in RAM: `pincodes.py:119`, `self.tmp_value = False # simulated SE, in-ram only`.
  - The warning shown before any temporary seed says "held in device RAM and not persisted between reboots" (`shared/seed.py:1610-1620`, R6-I1).
  - Seed Vault, which would keep it, is off by the spec's own default (L451).
- **The sequence the spec describes therefore fails.** For the default route of every heir seed and every plate-only seed (L447), the user does this on a Mk4 or Mk5:
  1. make the temporary seed with the signer unplugged from the online computer (powered from elsewhere);
  2. type it into the SeedHammer;
  3. plug the signer into the online computer for the export.

  Step 3 cuts the power, so the seed is gone before its key is exported. Meanwhile the SeedHammer holds the words and letter of a seed that no device can now export. The user must remake the seed, and the letter odds of L434-436 apply again.
- **The idle timeout also ends it** (inferred for this case). The default idle timeout is 4 hours (`shared/ux.py:15`, `DEFAULT_IDLE_TIMEOUT = 4*3600`). `idle_logout` calls `logout_now` → `clean_shutdown()` ("wipe memory and lock up", `actions.py:492-495`; `ux.py:268-290`). A long words phase or remake loop can reach that too.
- **The Q** runs on batteries, so it can be unplugged safely. Jade has a battery (inferred).

**Fix:** state the device rule in item 4 and in the load schedule.
- For a temporary seed on a Mk4 or Mk5, the signer stays connected to the online computer through the words phase, with the lid closed or the camera covered. The words never cross USB; the threat B6-I1 fixed is optical.
- Alternatively, make it on a Q running on batteries, or on a spare device.
- "Unplugged" stays the rule for master seeds, which persist.
- The step-3 guide warns not to replug a Mk4/Mk5 while a temporary seed is active.
- The load schedule (an app crate) needs this device fact.

#### R7-I2. One sealed payload carries at most 24 records and 8191 bytes; a setup's public plates need several payload cycles, which §4.4 and step 6 do not describe

**Where:**
- §4.4 USB channel (UI L212-224): "a sealed payload … the app erases the region … once step 6 has engraved the payload".
- Step 6 (L810): "sent to the SeedHammer as an encrypted USB payload (§4.4), whose flash region the app erases when the queue is done".

**What is true:**
- **Record cap.** EPD §6.4 (L871-873): "`1 <= record_count <= 24`, counted across both sections together". The code agrees: `crates/me-cli/src/seal/container.rs:10` `MAX_RECORDS: usize = 24`, enforced at `seal/mod.rs:271`.
- **Byte cap.** `ct_len <= 8191` (EPD §6.2; `seal/wire.rs:21` `MAX_SECTION_LEN: u32 = 8191`, "stays FROZEN", `sysw/wire.rs:48`).
- **Each chunk is its own record.** EPD's measured table counts an mk1 card as 2 records (single-sig bip84: "mk1 2") and a 2-of-3 as 15 records (EPD §6.4 L889-893, §10.2.2).
- **The spec's own count exceeds the cap.** §14 item 6 (L1023-1025) puts the `3of5-2heirs` preset at about 63 plates. Its public plates, each kit's card copy plus every mk1 plate, number well over 24 even at one record per plate. At about two records per mk1 plate (inferred from EPD's table) that is over 100 records and over 11 KB, so at least five payloads (inferred).
- **What each payload costs** (EPD §4, §9, §10.2):
  1. reconnect the SeedHammer to the computer;
  2. BOOTSEL write;
  3. move the cable to the 20-28 V USB-PD supply;
  4. type 12 words, then a ~31 s KDF;
  5. cut the plates;
  6. reconnect to the computer to erase, or to write the next payload.
- **Records must be canonical:** lowercase, unbroken, no display groups (EPD §6.4 L774-830). The app's sealer must never take mr's grouped plate form (`mk encode --group-size`, mr1 L9950-9953).

**Fix:**
- §4.4 and step 6 describe a **queue of payloads**: at most 24 records and 8191 bytes each, records in canonical lowercase form, each payload's plates listed by the app.
- The app erases the region after the last payload and at abandon, and states the cable moves.
- The step-1 card counts the payload cycles.
- Or ask the mnemonic-engrave thread for a larger container (SYSW raised its own cap to 32,734 bytes, `sysw/wire.rs:40`), and see R7-I3.

#### R7-I3. The named container (Sealed Payload, EPD) is frozen by its operator; new record classes such as mr1 go to the systemwide container, not EPD's classifier

**Where:**
- §4.4 L212-224: "mnemonic-engrave's record format (`design/SPEC_encrypted_payload_delivery.md`) … **mr1 records must be added**".
- §14 item 4 (L1012-1014): "Needs mr1 records admitted by the payload's classifier".
- §14 item 8 (L1044).

**What is true:**
- SYSW §1 decision 1 (L26-28): "**Sealed Payload is frozen.** It keeps its wipes, idle timer and KDF exactly as shipped."
- SYSW §4.1 (L544-546): "the operator froze Sealed Payload, and widening the format it depends on would unfreeze it through the back door."
- SYSW §13 D8 (L1591): "Not a general unfreeze — anything touching a body, a signature or an output still requires a fresh ruling".
- **Precedent.** The last new constellation record class, `mt1`, was sent to the systemwide container. `me hash` refuses it with "mt1 records belong to the systemwide container (`me sysw pack`), not the frozen sealed payload" (FOLLOWUPS.md L12362).
- **The EPD allow-list** is md1/mk1 (`mdmkText`), ms1 and BIP-39, and "every other classification … MUST be treated as 'payload unreadable'" (EPD §10.2.1 L1371-1380).
- **The systemwide container** (`MNEMSYSW` at `0x10D00000`, SYSW §4) is the one with widened admission (SYSW §5.3) and routing to programs other than the engraver (SYSW §2.2 item 3).
- **This is a ruling for Brian, not an implementation detail.** Brian's 23:21 ruling named "mnemonic-engrave's record format". That project's own rule sends mr1 to SYSW, or needs a fresh ruling to unfreeze EPD.

**Fix:** §4.4 and §14 item 4 name the choice and mark it *pending*:
- mr1 records in the systemwide container (its region, magic, admission and session rules, SYSW §3-§5); or
- an explicit operator ruling unfreezing Sealed Payload for mr1.

Add the matching item to mnemonic-engrave's FOLLOWUPS as a cross-repo entry.

#### R7-I4. The new kit-note line gives the wrong payload length for a Refugium ms1 plate

**Where:** §4.6.3 "Never Import Codex32" (UI L485-488): "This plate is BIP-93 codex32 carrying BIP-39 entropy (16 or 32 bytes): any codex32 decoder plus BIP-39 gives the words".

**What is true:**
- mr1 L3619-3624: a Refugium ms1 plate is "threshold `0`, share index `s` and id `entr`, whose payload is BIP-39 entropy behind a prefix byte". The kinds are `0x00` ‖ entropy (**17, 21, 25, 29 or 33 bytes**) and `0x02` ‖ language ‖ entropy. This was confirmed against ms-codec source (mr1 L13974-13978).
- The fork's encoder agrees: EPD §10.2.1a says `codex32.EncodeMS1` "tops out at 75 characters". 3 + 1 + 4 + 1 header characters + ⌈264/5⌉ = 53 data characters + 13 checksum characters = 75, which is 33 bytes.
- **The effect on an heir.** A generic BIP-93 decoder returns 17 or 33 bytes. A BIP-39 library refuses those lengths. An heir following the note decades later must guess which byte to drop. Dropping the last byte instead of the leading `0x00` gives valid-looking wrong words: a silent wrong wallet.

**Fix:** "BIP-93 codex32 (id `entr`) whose payload is one byte `00` followed by the BIP-39 entropy (16 or 32 bytes): drop that first byte, then BIP-39 gives the words. Never import it as a codex32 master secret."
- Mention the `0x02` language form, or say Create refuses it (L425).
- This is mr's kit text territory, so route it through the mr1 thread too (§14 item 13).

### Minor

- **R7-M1. The seed sitting's plan cannot "ride the same payload"** (§4.4 L222-223; §4.6.2 L339-340; §14 item 8 L1037-1038).
  - **Not an admissible record.** "seed count, letters in use" is no md1/mk1/ms1/BIP-39 record, so the allow-list rejects the whole payload (EPD §10.2.1 L1371-1380).
  - **Sealed Payload only engraves.** It "can do exactly one thing with what it finds — engrave it" (SYSW §0). It cannot feed a seed-sitting program.
  - **The order does not allow it.** The seed sitting is step 3 and the step-6 payload is made after the step-4 mint, so it cannot be "the same" payload.
  - **Exposure** (inferred). The plan riding a payload also connects the SeedHammer in BOOTSEL to the distrusted online computer before the seed sitting. In BOOTSEL a host can read and write all flash, and secure boot gates booting, not writing (EPD §2.2 item 2, §3.1).
  - **Fix:**
    - type the plan on the touchscreen in v1;
    - if a payload route is wanted, name SYSW and a new record class;
    - say the SeedHammer is connected to the online computer only after its seed sitting.

- **R7-M2. The SeedHammer cannot erase its own data; the cable and power sequence is not stated** (§4.6.2 L333-336, "on the SeedHammer, erased from it at the end of the sitting"; §14 item 8 L1044-1045, "erasing the setup's data at the end"; §4.4 L212-220).
  - **No firmware flash writes.** EPD §4.1: "The firmware never writes flash. … No erase driver"; "Wipe is a host command, `picotool erase -r`". Anything the fork keeps is in RAM until power-off, plus the host-written region.
  - **Power.** The app cannot run on computer power (EPD §4 L448-451; upstream `cmd/controller/platform_sh2.go:428-440`). When the supply is not a 20-28 V PD contract, `monitorPowerSupply` reboots into BOOTSEL. So:
    - the write happens on the computer's bus power;
    - the engraving happens after moving the cable to the PD supply;
    - the erase needs the machine reconnected to a computer.
  - **Fix:**
    - §4.6.2 says "power off" for the seed sitting's data, and "reconnect to this computer to erase the payload region" for the payload;
    - drop "erasing" from the fork's feature list, or call it a power-off;
    - §4.4 gives the cable moves.

- **R7-M3. Writing the payload needs `picotool` or a PICOBOOT implementation, and neither is in M0** (§4.1 L86-93 "never shells out to a CLI", app crates L119-123; §14 item 5).
  - **Sealing is reachable as a library.** `me seal` is a library function: `mnemonic_engrave::seal::seal` (`crates/me-cli/src/lib.rs:26`, `seal/mod.rs:125`).
  - **Loading is not.** EPD §9 mandates `picotool load --verify` and says MSD drag-and-drop "MUST NOT be documented as supported until tested" (EPD §3.1 L410-417).
  - **What that costs** (inferred):
    - the app must bundle a C++ `picotool` built under D2, or implement the PICOBOOT USB protocol in Rust;
    - Linux needs udev access;
    - Windows needs a driver for the RP2350 boot interface.
  - **Fix:** list "payload writer (PICOBOOT or bundled picotool), per platform" as a prerequisite in §14 item 5, and say which route.

- **R7-M4. The payload passphrase is 12 BIP-39 words shown on the online computer** (§4.4 L215-216).
  - **What it is.** EPD §8: "A 12-word BIP-39 mnemonic, generated by the host", typed on the device's existing seed-entry keyboard (`gui/gui.go:968`). The app then displays exactly what its own guard calls "seed words" (L280-288), and the user types it the way a seed is typed. §4.6.2's check sheet avoids BIP-39 words for this reason (L353-355).
  - **The payload is public data, so the passphrase need not be kept.**
  - **Fix:**
    - show it labelled "engraver unlock words: not a seed, do not write down", and only until the unlock;
    - never print it;
    - the generator follows EPD §8: CSPRNG, never user-supplied.

- **R7-M5. The plate result code does not show that the read-back happened, and is visible elsewhere** (§4.6.2 L345-349; §4.6.3 item 9 L470-471; §8.1 L819-820).
  - **It is a function of the words alone.** The code is `<letter>-<master fingerprint>`. The SeedHammer can compute it from the words: upstream already does (`gui/gui.go:454-491`, `masterFingerprintFor` = `bip32.Fingerprint` of the no-passphrase master). So it does not depend on the typed plate read-back unless the fork shows it only after the read-back passes, and the spec does not say that.
  - **Its parts are shown elsewhere.** The same 8 hex digits show on a Coldcard's View Identity (`flow.py:300, 429`), and the online app has them in the key record it just exported. Typing them in skips the step.
  - **For a passphrase seed it checks only the letter,** which the user already typed in the export phase (L438-439).
  - **Fix:**
    - the fork shows the code only after the typed read-back of that plate passes;
    - the online app never displays a seed's fingerprint before its code is entered;
    - for a passphrase seed, the code adds a value only the SeedHammer has after the read-back, for example a hash of the plan id with the checked string. Otherwise state that the gate is the letter only.

- **R7-M6. A holder's result code has inputs their sitting may not have** (§4.6.2 L350-351; §4.6.5 L572-574).
  - The closing-run code hashes the plan id and the card digest.
  - A sealed or executor-mode heir's `--seat-lines` run "reads no card" (mr1 L6853-6854), and the holder has no plan drive.
  - The card digest is printed on the kit sheet (L530), but the plan id is not said to be anywhere the holder has.
  - **Fix:** print the plan id on each kit sheet, or define the holder code over the kit-sheet digest and seat number.

- **R7-M7. "Compares it with the steel card": the default card carries no xpub** (§4.6.5 L554-558).
  - Step 4 mints with the Fingerprints TLV (*default*, L808). That records fingerprints, not keys. Seat keys come from mk1 plates (mr1 L780, L840).
  - mr's own check of a sealed bag is "the creator checks the whole card, each bag's mk1 plates included" (mr1 L6858-6859).
  - **Fix:** the typed "seat key:" xpub is compared with that seat's key as the set-level run seats it: its mk1 plate, typed from the steel and verified against the card. The card's fingerprint for that seat is compared too, where the line prints one.

- **R7-M8. §7 (3), "later ones use `--hot-on` with the first new set", is unconditional** (L748-750).
  - mr1 L13626-13634 gives this for "When X served several sets through `--hot-on`". `--hot-on` needs a hot seat on both cards (mr1 L8061-8067; UI §4.1 L115, §4.6.1 L271-276).
  - mr's own fallback reads: "if `create` refuses that `--hot-on` because a newer card exists, drop `--hot-on`: this replacement takes its own child and its own device". This app holds one child, so it cannot follow that fallback.
  - **Fix:**
    - a replacement with a hot seat uses `--hot-on <first new set>` only when that set has a hot seat;
    - a cheap-wallet-only replacement carries no child (§4.6.1);
    - where mr's fallback would mint a second child, Refugium refuses and says why, as §4.6.1 does.

### Nit

- **R7-N1.** L345-346, "first 8 hex of the … master fingerprint": a master fingerprint is 4 bytes, so 8 hex digits is all of it. Say "the master fingerprint (8 hex)".
- **R7-N2.** L444-446. The masters-first rationale cites Destroy Seed, and that holds: its confirm text says "Saved temporary seed settings and Seed Vault are lost" (`actions.py:597-602`). "Lock Down Seed" (`convert_ephemeral_to_master`, `actions.py:549-567`) erases them too. With Seed Vault off and temporary seeds discarded at export, the ordering matters only for the Advanced Seed Vault case. Say so, so a reader does not think a RAM temporary seed is at risk.
- **R7-N3.** L221-222: "admits md1, mk1, ms1 and BIP-39 records" holds for the **encrypted** section only. The public section admits md1/mk1 only, and only as card sets that decode (EPD §10.2.1 table). Refugium uses the encrypted section, so this is only precision. EPD itself is inconsistent here: §6.4 L855 says a BIP-39 record is rejected, while §10.2.1's table admits it.

---

## Part 3. Facts checked and found right

- **§4.4 placement.** EPD §6.3 lets the encrypted section carry md1/mk1. `me seal` encrypts every record by default; `--plaintext` opts a record out (EPD §9).
- **Authentication.** With the card and mk1 strings in the encrypted section, the GCM tag authenticates every record (EPD §6.1a). With `pub_len = 0` the device shows no public-data hash (EPD §10.2 step 3), so nothing needs recording.
- **"Treat the ciphertext as published"** is EPD §2.2 item 2, verbatim in substance: `picotool save -a` over BOOTSEL.
- **The host erase** is `picotool erase -r 0x10E00000 0x10E10000` (EPD §9; validated in §3.1).
- **Region and power.** The region is `0x10E00000`, 64 KiB (EPD §5). The write happens in BOOTSEL on bus power (EPD §4).
- **The passphrase** is generated by the host and never user-supplied (EPD §2.2 item 1, §8). `seal/passphrase.rs` generates 12 words.
- **The sealer is a public Rust library function** (`mnemonic_engrave::seal::seal`, `seal/mod.rs:125`), so §4.1's no-shell-out rule can hold for sealing.
- **The SeedHammer can compute the no-passphrase master fingerprint from BIP-39 words:** upstream `gui/gui.go:482-491`, used on its seed plates at L455.
- **Coldcard facts:**
  - temporary seeds can be made on a device with a PIN and no master (`flow.py:299-302`);
  - Seed Vault is "Default Off" (`flow.py:345-351`);
  - Destroy Seed exists only when a real master exists and no temporary seed is active (`flow.py:93-95, 335`), and it erases Seed Vault;
  - USB `xpub` derives from the active secret (R6, `usb.py:1029-1051`).
- **mr's same-seed guardrail** (mr1 L7773-7800): refused inside one `thresh` or multi, or across one conjunction, unless `--same-seed`; fingerprints decide first. Reuse across separate alternatives is allowed. §4.6.3 item 3 matches, and "path = seat" matches the seat-indexed Refugium path.
- **mr's floor rules** (mr1 L8190-8219), `--first-hot-child`'s refusal beside other history (mr1 L8285-8300), and indexes 0…15 all match §4.6.4.
- **§7 against mr1 §7a** (L13512-13640). These match:
  - scope, including that cheap-wallet-only cards keep their members and only (2) and (3) apply;
  - the label and payer line in (0);
  - "by any path open now";
  - the destination order (a)/(c), never (b) in a race, never an heir-only or unassemblable quorum;
  - (3)'s `--compromised` with `--sibling` (not `--bundle-card`), `--retire-child` for every child on the device, the newest card with a child of X's parent, and no `--hot-on` for those cards;
  - the new child on a new device.

  The exception is R7-M8.
- **Closing checklist** (mr1 L9569-9625):
  - the sealed and executor-mode `--seat-lines` run;
  - the open-holder `--keys … DEVICE_RECORD` run;
  - the passphrase fallback, including the hot-child-parent clause;
  - the per-seed extra-plate run;
  - `--digest` per kit copy.

  All match §4.6.5.
- **`sc:`** is 80 bits from the key and chain code, printed by `member --as policy` and by `verify --keys` beside each plate (mr1 L12150-12166). The holder comparison in §4.6.5 matches.
- **Address fragment:** 20 free characters, about 100 bits (L364-365).
- **Preset numbers:** `after(1260000)`, Δ 65,536 and `older(65535)` (mr1 L200-210).
