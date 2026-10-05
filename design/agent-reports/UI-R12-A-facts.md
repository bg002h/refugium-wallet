R12-A: 0 Critical / 0 Important / 2 Minor / 3 Nit

# R12 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 13 (22ee0cd)

"Lnn" is a line of the spec at 22ee0cd. Diff read: f80e718..22ee0cd.

Source read: mr1 spec (not needed this round, no mr1 text changed), mnemonic-engrave `RUNBOOK_custom_boot_key.md`, `HARDWARE_INVENTORY.md`, `otp_data.h` (scratchpad), seedhammer `driver/otp/otp.go`, Coldcard `shared/seed.py`. Not read: RP2350 bootrom source and datasheet, picotool source, SD spec. Those claims stay (inferred).

## Answer

Draft 13 fixes every R11 factual finding. The new technical text checks out against source: the key-verify-then-valid order, the `2e8a:000f` id, the page-lock values, the CHIPID spelling, the unreadable-row rule, the Coldcard dice claim. No Critical or Important. Two Minors, both small: one over-claim that the fold copied from R11-B, and one hole in provisioning step 3 on a half-burned unit. Three Nits.

## Part 1. Disposition of R11 findings

### R11-A

| id | Verdict | Where in draft 13 |
|---|---|---|
| M1 re-read before each irreversible write | HELD | L323 (step 3) and L330 (step 5) re-read CHIPID and OTP and refuse a change. Matches RUNBOOK L172-174, L190-192. |
| M2 verify key before `KEY_VALID` | HELD | L323-326: write, read back all 16 rows, then set the bit, read back the three `BOOT_FLAGS1` copies. Matches `otp_data.h` L743-752 and RUNBOOK L340, L363. The "reads back wrong" row says do not set the bit. See R12-M2 for a gap. |
| M3 precheck gaps | HELD | L315-319: `KEY_INVALID` clear for slots 0 and 1, `ENABLE_OTP_BOOT` clear, page locks at retail values. "Trusts the unit's state as received" is stated. |
| M4 page locks, unreadable rows | HELD | L302-306: lock rows in the expected state; any unreadable row is a mismatch. Matches `otp_data.h` `LOCK_BL` 0x3 (L3189-3196) and HWINV L86-89. |
| M5 fork CHIPID spelling | HELD | L289-293 and L1551: fork converts to picotool's spelling, with a shared test vector. Conversion is possible: rows 0-3 are bits 15:0 to 63:48 (`otp_data.h` L30-61), so picotool `09f50bf63e8d6f46` is rows 3,2,1,0 and the word-reversed form is rows 0..3 (RUNBOOK L141-145). Tense nit in R12-N1. |
| M6 holder CHIPID | HELD | Holder reports CHIPID with check characters before the plan is issued; lowest seat used. Design text, no source claim. |
| M7 boot partition wording | HELD | L585-590 now says the disk and boot partition are routes on the same hardware, and the firmware variables are the part no disk removal reaches. Marked (inferred). |
| N1 BOOTSEL watch id | HELD | L253-254 uses `2e8a:000f`, cites the runbook. Matches RUNBOOK L184 and HWINV L15. Wording nit in R12-N2. |
| N2 "seconds" | HELD | L451-452: 32-bit prefix grindable in seconds, 64 bits rejected on cost. |
| N3 lost sitting drive | HELD | L294-295: "costs only its resume strings and payload files". |
| N4 SD lock tab inferred | HELD | L763-764 marked (inferred). |
| N5 failed slot-1 burn, key identity | HELD | Fingerprint `846aa289…` named "if the Refugium fork keeps that key" (L298-299); the retire cost is stated as the default and compared with the runbook (L346-ish row). Matches RUNBOOK L527-531. |

### R11-B (factual parts)

| id | Verdict | Notes |
|---|---|---|
| I1 bad image can re-key the engraver | HELD, with one over-claim | New "What the checks below can and cannot catch" bullet and custody rule. BOOTSEL host can burn a key and install firmware: matches EPD L407-411 and RUNBOOK L357-382. The `KEY_INVALID` sentence is too broad (R12-M1). |
| M1 CHIPID check characters, refusal under image check | HELD | Check characters are a design choice. The row is now under the image check. |
| M2 lost or refused code, resume | HELD | Design text. No source claim. |
| M3 forgotten wipe row | HELD | Row added; step 6 tick added. Wipe is a host raw image with no `MNEMSYSW` magic (R11-A part 3). |
| M4 exposure question | HELD | Question rewritten; official release recognised by signature (inferred, no source says the check can do it). |
| M5 holder inputs, third state | HELD | Design text. |
| M6 key-record binding | HELD | Moved to the online app's USB export. |
| M7 plan stick before step 3 | HELD | "No plan stick is needed". Design text. |
| M8 Sitting image updates | HELD | Design text. |
| M9 digest mismatch loop | HELD | Row rewritten (L1276 step 6). |
| M10 BOOTSEL not seen | HELD | Exit row and case-opening statement added. |
| M11 check before a payload cycle | HELD | L477 area. |
| N1-N8 | HELD | N5 plan id as 4 words, N7 plan-stick wipe, N8 one button entry all present. |

### Regressions introduced by draft 13

None of substance. R12-M1 is a copied over-claim, R12-M2 a pre-existing gap now visible.

## Part 2. New findings

### Critical

None.

### Important

None.

### Minor

#### R12-M1. "`KEY_INVALID` does not stop this" is true only when the bad image does the provisioning

- **Where:** L277-281 ("`KEY_INVALID` does not stop this, since the image does the provisioning"); L341-343 ("Neither setting stops a bad Sitting image, which does the provisioning itself"). Copied from R11-B-I1.
- **What is true:** `KEY_INVALID` bits 2 and 3 (`otp_data.h` L725-732, L741-744): a key in an invalid slot is ignored, and the bits only go from 0 to 1. After an honest provisioning with Advanced on, slots 0 and 1 hold keys and slots 2 and 3 are invalid. A bad image that arrives later, at an image check or a payload write, has no free slot to burn into and cannot install firmware that secure boot will run. So for that case `KEY_INVALID` does stop the re-key. It fails only when the bad image is the one that provisions, or when the unit was not provisioned by an honest image. (Adding bits to slot 1's hash rows to build a different key is a preimage problem; (inferred).)
- **Fix:** L280: "does not stop a bad image that does the provisioning itself; it does stop a bad image that arrives after an honest provisioning". L342: same. The Advanced text then has a real benefit stated, not only a cost.

#### R12-M2. Step 3 skips setting `KEY_VALID` when slot 1 already holds the fork's key but is not yet valid

- **Where:** L315-316 (precheck allows "slot 1 is empty or holds the fork's"); L323-326 ("If slot 1 is empty: write … read back … and only then set slot 1's `KEY_VALID` bit").
- **What is true:** a unit interrupted after the hash rows were written and verified but before the valid bit was set (power loss, cable pulled) has the fork's key in slot 1 and `KEY_VALID` 0x1. It passes the precheck. Step 3's condition "slot 1 is empty" is false, so the valid bit is never set. Step 4 then fails to boot the fork image, or step 6's image check reads `KEY_VALID` 0x1 against the expected 0x3 and the unit is retired. RUNBOOK L527-531: "the device is unaffected until a valid bit is set", so this unit is recoverable.
- **Fix:** step 3: "If slot 1 is empty, write and read back its rows. If slot 1 holds the fork's key and its valid bit is clear, read back the rows, then set the bit." Add that state to the precheck's allowed list.

### Nit

- **R12-N1. "the fork, which reads its CHIPID from OTP rows" (L290) is stated as present fact.** HWINV L98-99: "the fork carries no board-unique field anywhere". `driver/otp/otp.go:17` defines `CHIPID0 = 0x000` as a constant and the ROM's `otp_access` can read it, so it is feasible, but no source shows the fork doing it. Fix: "will read" and mark (inferred), as L1551 can say "reads" only once built.
- **R12-N2. "or any other board in BOOTSEL" (L255) overstates the match.** `2e8a:000f` is the RP2350 BOOTSEL id (RUNBOOK L184). An RP2040 board in BOOTSEL uses a different id (inferred; not read). Fix: "or any other RP2350 board in BOOTSEL".
- **R12-N3. "page locks hold their retail values" is stricter than the runbook.** RUNBOOK L210-217: only `LOCK_S` or `LOCK_BL` non-zero, or `KEY_R`/`KEY_W` set in `LOCK0`, disqualifies a unit. The retail value `0x040404` was read on the three bench boards (HWINV L86-89), so "retail" is an observed value, not a documented one. A healthy unit with another `LOCK_NS` would be refused. Fix: either say "the values observed on three retail units" or use the runbook's disqualifying test.

## Facts checked and found right (new in draft 13)

- Key verify before valid bit: `otp_data.h` L743-752; RUNBOOK L340, L363.
- `BOOT_FLAGS1` has three copies, rows 0x4b, 24 bits wide (`otp_data.h` L677-680; RUNBOOK L218, L375-382).
- A BOOTSEL host can lock page 2 against the bootloader (`PAGE2_LOCK1.LOCK_BL` = 0x3, `otp_data.h` L3189-3196); lock rows only advance (L3200-3205).
- RP2350 BOOTSEL USB id `2e8a:000f`: RUNBOOK L184; HWINV L15.
- Retail page locks `LOCK0` 0, `LOCK1` 0x040404: HWINV L88; RUNBOOK L210-215.
- Runbook's `KEY_INVALID` warning concerns slot 0 only (RUNBOOK L516-522); the spec sets `KEY_INVALID` on slots 2 and 3 only, so it does not contradict it. "In no runbook yet" is accurate: the runbook discusses `KEY_INVALID` only to forbid revoking slot 0, and has no `DISABLE_OTP_BOOT` text.
- Coldcard dice: the rolls are hashed with SHA-256 into the seed (`shared/seed.py` `add_dice_rolls` L451, `approve_word_list` L1048-1058), so "hashes the rolls into the whole seed" holds. The 12-word seed is the first 16 bytes.
- D14 and D17 quotes of Brian: settled, not re-checked.
