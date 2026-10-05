# UI spec review R38 (full adversarial review of DRAFT 22 at db4a686)

Scope: the whole of `design/SPEC_ui_refugium_wallet.md` (S) at db4a686 (branch
claude/project-thread-rcj081). The focus is §4.4, especially the "Engraver outcomes"
table (P1 to P9, C1 to C12).

Checked against:
- the build plan `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at db4a686: §3b (with
  "The full dump", "Page 0's per-chip rows", "Every other row outside §3b's set" and
  "The dump hash"), S4 (Order, Resume, Codes and records, the outcome table, the
  Done-when), S5, A7, A9, A10, A11, F9a/F9b, and the R24 fold table;
- `UI-R37-review.md`, the previous round;
- the UI brainstorm rulings 2026-10-05 07:25Z, 07:40Z and 07:45Z (verbatim in the
  scratchpad), and 07:50Z (verbatim in the scratchpad, sent by the coordinator mid-review).

Read-only, except for this report. Nothing is committed.

Rulings cited as "UI brainstorm ruling 2026-10-05 HH:MMZ" are treated as decided. Items
marked *pending H0*, *likely* or *default* are not counted. The previously pending point
(a board with no revision id under 07:25Z (a)'s "board's own revision id" retail-lock
rule) was ruled at 07:50Z during this review; the spec does not yet state that ruling,
so it is a finding (R38-I1), as the coordinator asked.

## Counts

**0 Critical / 3 Important / 12 Minor / 8 Nit.**

Findings that would change a rule's meaning, and so need an owner ruling (marked
**RULE** below):
- **R38-I2**: whether the online app must hold a CHIPID's precheck entry *before* its
  closing check runs, and how it can know. As written, either an honest user who types
  late is condemned, or 07:40Z item 4's guard (and R35-M7's "buy new and sealed"
  refusal) can be bypassed by typing a "precheck" entry after the fact.
- **R38-I3** (only if the owner prefers the plan's reading): whether a seed session may
  open while the registry shows provisioning in progress. The spec allows it, and the
  plan forbids it.
- **R38-M8**: the precheck accepts an *erased* row outside plan §3b's set where the
  reference records a non-zero value, and the closing check then condemns the board as
  (i).
- **R38-M9**: sub-id (i)'s reason, which 07:45Z item 1 says "names exactly" what P4 and C5
  send to (i), does not cover P4's "OTP change between reads" in a row inside §3b's set.

## External facts checked

Each was fetched this round from raw.githubusercontent.com.

**pico-sdk master `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h`**
(master, not the pinned 079c6f3):
- **Row addresses.**
  - `CHIPID0` 0x000, `RANDID0` 0x004, `RANDID7` 0x00b, `ROSC_CALIB` 0x010,
    `LPOSC_CALIB` 0x011, `NUM_GPIOS` 0x018, `INFO_CRC0` 0x036, `INFO_CRC1` 0x037;
  - `FLASH_DEVINFO` 0x054, `USB_BOOT_FLAGS` 0x059, `USB_WHITE_LABEL_ADDR` 0x05c,
    `BOOTKEY0_0` 0x080, `BOOTKEY3_15` 0x0bf;
  - `DEFAULT_BOOT_VERSION0` 0x04e (R1 0x04f, R2 0x050), `DEFAULT_BOOT_VERSION1` 0x051
    (R1 0x052, R2 0x053): S's "rows 0x04e to 0x053" is correct;
  - `PAGE0_LOCK0` 0xf80, `PAGE0_LOCK1` 0xf81, and the last lock row 0xfff, so the OTP is
    rows 0x000 to 0xfff, 4096 rows (S:498-500).
- **Bit fields.**
  - `CRIT1.SECURE_BOOT_ENABLE` is 0x1;
  - `BOOT_FLAGS0`: `ENABLE_OTP_BOOT` 0x4000, `DISABLE_OTP_BOOT` 0x2000,
    `ROLLBACK_REQUIRED` 0x800;
  - `BOOT_FLAGS1`: `KEY_VALID` 0x00f, `KEY_INVALID` 0xf00.
- **Quoted text.**
  - `ROLLBACK_REQUIRED`: "Require binaries to have a rollback version. Set automatically
    the first time a binary with a rollback version is booted." This matches S:510-511.
  - `PAGE0_LOCK1` fields:
    - `LOCK_S` (bits 1:0): 0 "fully accessible by Secure software", 1 "can be read by
      Secure software, but can not be written";
    - `LOCK_NS` (bits 3:2): "READ_WRITE and READ_ONLY are equivalent in hardware";
    - `LOCK_BL` (bits 5:4): "Dummy lock bits reserved for bootloaders ... **No hardware
      effect**".
    - So 0x040404 (`LOCK_NS` = 1 in all three copies, `LOCK_S` = `LOCK_BL` = 0) leaves
      page 0 writable. S:494-496 ("would leave page 0 not write-locked") is correct.
    - `LOCK_BL`'s "no hardware effect" is the basis of **R38-M1**.
  - Every lock row "is always readable, and is write-protected by its own permissions".

**pico-bootrom-rp2350 master, `src/main/arm/varm_launch_image.c`**:
- **Rollback writes.**
  - L433-441: on a secure boot of an image whose IMAGE_DEF has
    `rollback_version_otp_info.row`, a non-TBYB image has its OTP version applied at
    once (`s_varm_crit_buy_update_otp_version(false)`).
  - L111-140: that function writes the thermometer bit and then sets
    `ROLLBACK_REQUIRED` (L128), except for a chained image (L133).
- **TBYB.**
  - L147-184: `s_varm_api_explicit_buy`, called by a TBYB image, clears the TBYB flag in
    flash (L159-180).
  - L213-216: a TBYB image that is not the flash update is not booted at all.
  - S:507-509 ("clears a TBYB image's flag in flash on its buy") is correct.
- **Implicit-buy erase.** L23-32 and L446-449: on the implicit buy of a non-TBYB image,
  the boot ROM also erases the sector at `version_downgrade_erase_flash_addr` if one is
  set. L206-212 clear that address unless this is a flash-update boot. See **R38-N8**.

**picotool 2.3.1 `main.cpp`**:
- `info` prints "tbyb: not bought" for a TBYB image (L3721-3723), and "rollback
  version" and "rollback rows" whenever the version item carries OTP rows
  (L3790-3797). This confirms that the pinned picotool's `info` can enforce 07:40Z item 1
  (S:511-512).
- `seal --rollback` defaults its rows to `DEFAULT_BOOT_VERSION0_ROW` and
  `DEFAULT_BOOT_VERSION1_ROW` (L6148-6152).
- "Cannot modify OTP ECC row(s)" (L9719) and "Dump entire OTP" (L1437) are present.

**picotool 2.3.1 `picoboot_connection/picoboot_connection.h`**: `VENDOR_ID_RASPBERRY_PI
0x2e8a`, `PRODUCT_ID_RP2350_USBBOOT 0x000f`. This confirms S:360.

**BIPs (bitcoin/bips master)**:
- BIP-39's table: ENT 256, CS 8, MS 24.
- BIP-85: `m/83696968'/39'/{language}'/{words}'/{index}'`.
- Both match S.

**UNVERIFIED this round**:
- the RP2350 datasheet (not fetched): the exact page-0 write-lock bits, the per-chip row
  list, and the retail lock values, all already pending H0;
- whether picotool's `load`/`reboot` path used by S4 performs a flash-update boot (R38-N8);
- whether the fork image carries a partition table;
- whether any published upstream SeedHammer release carries a rollback version (S already
  says UNVERIFIED);
- the CHIPID's BOOTSEL serial spelling, Standard SeedQR's format and the Coldcard facts
  (not re-checked; outside this round's focus).

## Important

**R38-I1. The spec does not state the 07:50Z ruling. For a board with no revision id, its
P6 and P7 conditions and the revision-bits paragraph point to "the board's own revision
id", which does not exist. §15 says nothing is pending.**
- **Location**:
  - S:568-571 (revision bits): "A lock holds its retail value when it equals the value
    recorded for that board's own revision id ...; a board whose id has no record is
    already refused (row P7)";
  - S:848 (P6: "cannot be read under its page's retail lock");
  - S:849 (P7: "a row that cannot be read on a page whose lock differs from the retail
    value recorded for the board's own revision id");
  - S:2695 (§15 R37: "Pending | None");
  - S:144-151 (header).
- **Problem**:
  - An unreadable row of the id's row set (V19, V20, V22) leaves the board with no id. P6
    and P7 must then decide by that row's page lock.
  - The only rule S gives compares the lock with the record of "the board's own revision
    id". Read literally, that rule cannot be applied, or it sends every such board to
    "already refused", which turns V19's and V20's condemnations into refusals.
  - 07:50Z rules: "When a board has no id, a lock holds its retail value if it equals that
    row's value in any recorded revision. This applies only to the no-id case. An
    unreadable id row under a retail lock therefore stays P6 (condemned), and V19 and V20
    do not change."
  - The plan already implements this as its interim reading (P:396-401, "until the owner
    rules"), and its R24 table has a "Flagged back" row (P:3068). The spec has neither.
- **Fix**:
  - After S:571, add: "When the board has no revision id (a row of the id's row set
    cannot be read), a lock holds its retail value when it equals that lock row's value
    in any recorded revision; this applies only to the no-id case, so an unreadable row of
    the id's row set under such a lock stays P6, condemned (iii) (UI brainstorm ruling
    2026-10-05 07:50Z)."
  - In P7, write "the retail value recorded for the board's own revision id, or, for a
    board with no id, in any recorded revision (07:50Z)".
  - Add 07:50Z to the header, to the §15 intro and to a §15 row.
  - Plan side: cite 07:50Z at P:396-401 in place of "until the owner rules", and close
    the "Flagged back" row.

**R38-I2 (RULE). Nothing requires the precheck entry to be typed before the closing
check, yet the closing check is accepted only while the registry shows "provisioning in
progress". The spec can be built in two ways: one condemns honest users, the other
voids the guard.**
- **Location**:
  - S:454-457 ("A CHIPID becomes provisioning in progress when its entry is typed from a
    precheck that passes (row P1)");
  - S:676-684 (step 6: "The online app accepts it as the closing check only while the
    registry shows that CHIPID's provisioning in progress ... **If** the user types the
    CHIPID and revision id into Refugium when the precheck shows them ... and opens step
    3 before this check");
  - S:426-428 ("The user writes both on the check sheet at provisioning and types both
    ... into the online app", with no time given);
  - C3 (S:854);
  - S:459-461 and the R35-M7 refusal.
- **Problem**:
  - Step 6's "If" makes typing at the precheck optional. Provisioning (steps 1 to 6) runs
    offline in one sitting, and every value is on the check sheet afterwards. The guide
    never tells the creator to type the precheck entry online before step 6.
  - **Build A**: the online app rejects closing values for a CHIPID with no entry. A
    creator who types the CHIPID, the id and the closing values together after
    provisioning gets C3 (iii), and a new, honest board is condemned.
  - **Build B**: the online app lets the user type the "precheck entry" late (the CHIPID
    and id are on the sheet, and any image check shows them) and then the closing values.
    Then:
    - a board provisioned elsewhere (bought used, never in this registry, sheet lost or
      never made) passes as a fresh closing check;
    - this defeats 07:40Z item 4's purpose and C3's own text ("a lost sheet cannot be
      told from a board provisioned elsewhere");
    - it also defeats R35-M7's "buy the SeedHammer new and sealed" refusal.
  - The online app cannot tell when the precheck ran, because the offline side sends
    nothing that binds the closing check to the precheck entry.
- **Fix**:
  - State the order: "the precheck's CHIPID and revision id are typed into Refugium
    before provisioning continues past step 1 (Guided waits for it), and the closing
    check's values are accepted only for an entry made earlier".
  - To make the order enforceable, bind the two halves. For example, at the P1 entry the
    online app shows a short provisioning number, the user types it into the closing
    check, and the closing values carry check characters over it.
  - Either fix changes the offline flow, so it needs an owner ruling.
  - At minimum, drop the "If" at S:680 and tell the user to type the precheck's values at
    once.

**R38-I3. Plan A9 forbids any seed session while provisioning is in progress. Spec step 6
and §8.1 allow step 3 to open, and a session to start, before the closing check.**
- **Location**:
  - S:680-684 (step 6: "opens step 3 before this check, the check takes that session's
    plan id and number and its code serves the seed session too, so one button entry does
    both");
  - S:1846-1848 (§8.1: step 3 opens when "the engraver's CHIPID and revision id are in");
  - P A9 (P:1395-1397): "while a CHIPID shows provisioning in progress, A9 opens no seed
    session for it and refuses any passing or C4 result but the closing check's".
- **Problem**:
  - The two documents contradict each other. Under P, the spec's "one button entry does
    both" route is impossible: Start is refused while the CHIPID is in progress.
  - S also relies on the route elsewhere. 07:40Z item 2's marking at session issue, and
    the in-progress Start that marks seeds as taken, both assume it.
  - An implementer following P removes a user flow that S specifies. One following S
    breaks P's A9 tests.
- **Fix**: align P A9 with S. Allow Start for an in-progress CHIPID, and accept the
  closing check's code for that session. If the owner prefers P's restriction, delete
  S:680-684's sentence and add "provisioned" to §8.1's step-3 gate; that choice is a
  ruling.

## Minor

**R38-M1. As worded, the page-0 guard may protect against BOOTSEL hosts only, not the
firmware it names.**
- **Location**: S:487-489 ("page 0's write lock, as the factory sets it, is a fixed bit
  that must be found set ..., so firmware cannot write those rows"); S:533-536 ("the bits
  of page 0's lock rows that deny writes; plan H0 names them"); P §3b item 4 (P:313-315,
  candidates `LOCK_S` and `LOCK_BL`).
- **Problem**:
  - Per `otp_data.h`, `LOCK_BL` has "No hardware effect": only the boot ROM honours it, for
    PICOBOOT. Firmware runs as Secure code and is stopped only by `LOCK_S` at read-only or
    stricter.
  - If H0 names only the `LOCK_BL` bits (a plausible reading of "the bootloader's own
    permissions"), the guard passes while firmware can still write page 0's per-chip rows.
    Those rows are excluded from P7 and C5. A change there shows only as C3 (iii) through
    the dump hash, not as the (i) that 07:25Z's fallback assigns to the same event.
- **Fix**: "page 0's write lock: `LOCK_S` at read-only or stricter, in the copies the
  hardware votes on (plan H0 confirms from the datasheet), which blocks Secure software
  (firmware and the boot ROM alike); `LOCK_BL` alone does not count". Mirror the change in
  P §3b.

**R38-M2. An in-progress CHIPID that the resumed precheck refuses (P7) gets stuck. The
no-downgrade rule rejects the refusal and points to an image check, the image check
gives C12, and C12 points back to the precheck.**
- **Location**: S:449-453 ("a CHIPID recorded as in progress ... is never overwritten by
  an unprovisioned or refused record ...; the online app rejects such an entry and points
  the user to an image check"); C12 (S:863); P7 (S:849).
- **Problem**:
  - A resume can hit P7: for example, the user resumes with an older Sitting release that
    lacks the id, or a row outside §3b's set was written while the run was interrupted.
  - The online app rejects the P7 record and sends the user to an image check. The image
    check, on a prefix board with no sheet values, gives C12 ("run provisioning again"),
    and provisioning gives P7 again.
  - No text gets the user out of this loop.
  - P A9 (P:1379-1382) omits "in progress" from the no-downgrade list, so the two
    documents also differ here.
- **Fix**: for an in-progress CHIPID, record a P7 refusal by its cause instead of
  rejecting it:
  - a cause that may lift: the state stays in progress, and the user is told to use the
    release the run started with, or a later one;
  - a permanent cause: Retired.
  - Align P A9's list either way.

**R38-M3. A board whose revision id has no record and that also has an unreadable row
outside the id's row set has two P7 causes, one that lifts and one that is permanent.
S does not say which cause the screen shows.**
- **Location**: S:568-571 ("a board whose id has no record is already refused"); P7
  Outcome and user text (S:849).
- **Problem**:
  - A permanent "unreadable row" cause needs the lock compared with the id's record, and
    that record does not exist. "Already refused" gives no cause.
  - The user can be shown "a later release may know the revision" or "use another
    SeedHammer". The later release could also turn the board into a P6 condemnation.
- **Fix**:
  - "When the id has no record, an unreadable row is not yet judged; the refusal shows the
    unknown-id cause (a later release may know the revision), and the later release
    judges the row by that id's lock record (P6 or P7)."
  - Add a plan test.

**R38-M4. The holder bullet's per-session return omits the `KEY_INVALID` value and the
dump hash, and it is unclear where the holder types the revision id.**
- **Location**: S:373-379 ("listing what the holder types on their fork at plan entry:
  ... the code their own image check shows ... Beside that code the holder types the
  revision id the check showed ..., and the creator's online app compares it with the
  reported id (rows C3 and C4)"), against S:1853-1856 (§8.1 holder gate: "with the
  revision id, `KEY_INVALID` value and dump hash beside it") and S:773-777.
- **Problem**:
  - The bullet counts only the id beside the code, while §4.4 and §8.1 require all three
    values.
  - "Beside that code the holder types", right after "types on their fork", reads as
    typing into the fork, which has no use for the revision id. The value goes to the
    creator's online app.
- **Fix**: "Beside that code, in the report the creator types into the online app, the
  holder gives the revision id the check showed, with its check characters, and the
  `KEY_INVALID` value and dump hash it took from their check sheet; the online app
  compares them with the reported ones (rows C3 and C4)".

**R38-M5. The exposure question cannot be filled in for a holder's engraver.**
- **Location**: S:828-832 ("The online app fills in that check by session number and date,
  or 'provisioning, <date>'"; then the holder clause); S:761 ("A holder's code carries no
  session number"); P A9 (P:1424-1425).
- **Problem**:
  - A holder's passing check has no session number.
  - The creator's app does not know the holder's provisioning date. It knows only the
    date the report was typed.
  - So the question's "<the last passing check>" has no defined text for a holder's
    engraver.
- **Fix**: "for a holder's engraver: 'the check <holder> reported on <date typed>', or
  'the report of <holder>'s provisioning, typed <date>'". Mirror the change in P A9.

**R38-M6. It is unclear whether the holder's report is exempt from C3's "closing check
outside provisioning" clause.**
- **Location**: S:459-466 (one sentence: the refusal of passing and C4 results; "a board
  met with a complete sequence ... is accepted as the closing check only while the
  registry shows its provisioning in progress, and is otherwise row C3"; "a holder's
  report is exempt from this refusal"); C3 (S:854).
- **Problem**:
  - The holder's report carries a closing check's values for a CHIPID the creator's
    registry never held as in progress.
  - "This refusal" can refer to the first clause only or to both. C3's Condition has no
    holder exception.
  - Read literally, C3 condemns every holder's engraver at the report.
- **Fix**:
  - Add to C3's Condition: "(a holder's verified report is not a closing check here; it
    makes its CHIPID provisioned, §4.4 holder bullet)".
  - Reword S:464: "a holder's report is exempt from both rules".

**R38-M7. S and P name different sources for the `KEY_INVALID` value and dump hash typed
online after an image check.**
- **Location**: S:775-777 ("the `KEY_INVALID` value and the dump hash the check took from
  the check sheet"), §4.6.3 item 9 (S:1429), against P A9 (P:1407-1409: "the `KEY_INVALID`
  value the check read and the dump hash it showed").
- **Problem**:
  - One reading types the sheet's values. The other types the board's values, and for
    the dump hash it requires the check to show a recomputed hash on a non-closing
    check, which S never says it does.
  - A passing check gives the same result either way. A condemned or C4 entry does not.
  - Which value C3's online comparison sees depends on the reading.
- **Fix**: pick one, the sheet's values (S's reading, which makes the online comparison
  sheet against registry). Align P A9 with "taken from the check sheet; at the closing
  check, the values it showed".

**R38-M8 (RULE). The precheck accepts an erased row outside plan §3b's set even where the
reference records a non-zero value. The closing check then condemns that board as (i).**
- **Location**: S:478-481 ("must be erased or hold the value recorded for the revision id
  at the precheck (row P7), and must equal the signed release's reference for the
  revision id at the image check (row C5)"); P7 and C5 (S:849, S:856); P §3b
  (P:416-424).
- **Problem**:
  - Take a row outside §3b's set that is not a per-chip row, where H0's two reads
    recorded a non-zero value V, and a unit of that id whose row is erased.
  - The unit passes the precheck (erased). At step 6, C5 finds the row differing from the
    reference V and condemns it, (i), the most severe sub-id.
  - So an unrecorded variation on a unit that passed the precheck is condemned rather
    than refused, unlike 03:10Z's "refused, not condemned" principle and S4's "an honest
    unit ... is never condemned".
  - The rule's own wording (07:15Z, 07:20Z) causes this, so the fix needs a ruling.
- **Fix**: owner to rule. Either the precheck accepts "erased" only where the reference
  records nothing (otherwise P7), or C5 accepts "erased or the reference". The first keeps
  C5 strict.

**R38-M9 (RULE). Sub-id (i)'s reason does not cover P4's "OTP change between reads" in a
row inside §3b's set, although 07:45Z item 1 says it "names exactly what C5 and P4 send to
(i)", and P A7 repeats "exactly".**
- **Location**: S:815-820 ("since a BOOTSEL host made an added or changed boot key slot, a
  rehearsal key, or a written row outside §3b's set"); P4 (S:846: "or an OTP change on the
  same CHIPID between reads other than this run's own writes"); P A7 (P:1283-1289).
- **Problem**:
  - P4 sends any change between reads to (i). That includes a revision bit (for example
    `CRIT0`, `USB_BOOT_FLAGS` or a page lock) or a fixed row that is not a key slot.
  - The reason text names neither, so it is not exact, against the ruling's premise.
  - The text is the owner's own wording, and the routing is fixed by 07:45Z.
- **Fix**: owner to choose:
  - extend the reason: "... a written row outside §3b's set, or any OTP change between
    provisioning's reads"; or
  - accept the reason as non-exhaustive, and drop "exactly" from P A7.

**R38-M10. The header and the §15 intro do not name the 07:45Z ruling, which the draft
folds.**
- **Location**: S:144-151 (header: "... 07:25Z (...) and 07:40Z (...)"); S:2203-2208
  (§15 intro list ends "07:25Z and 07:40Z").
- **Problem**:
  - 07:45Z is folded (§15 addendum S:2697-2704; body cites at S:494-496, S:545, S:819,
    S:849, S:854), but the two lists that name each folded ruling omit it.
  - This is the same class as R37-M11.
- **Fix**: add "and 07:45Z (sub-id (i)'s reason, page 0's lock as likely unlocked and the
  fallback's revision-bit consequence, the collision guard as permanent, C3's text for a
  closing check outside provisioning)" to both lists. Add 07:50Z when R38-I1 is folded.

**R38-M11. §8 step 6's overwrite-failed custody text is weaker than the custody bullet,
for an engraver that has taken seeds.**
- **Location**: §8 table row 6 (S:1837): "if it keeps failing, keep it with the set's
  public plates, never where an ms1 plate is kept"; the step-6 tick "the SeedHammer is
  kept in custody, away from the ms1 plates". Compare S:386-388: "an engraver that has
  taken seeds is kept at least as carefully as an ms1 plate, and never where one of the
  set's ms1 plates is kept".
- **Problem**:
  - Every engraver at step 6 has taken seeds at step 3, so the custody bullet applies.
  - "Keep it with the set's public plates" sets a lower level than "at least as
    carefully as an ms1 plate". The Condemned text was raised to that level in R37-M5;
    this text was not.
- **Fix**: "keep it at least as carefully as an ms1 plate, never where one is kept (§4.4),
  and away from nothing else it could reveal". The tick should read the same.

**R38-M12. A board marked as having taken seeds while provisioning is in progress, and
then retired at P9, gets a custody rule it can never exit and no disposal rule.**
- **Location**:
  - S:779-782 (seeds marked at Start or Resume);
  - S:680-684 (step 3 may open before the closing check);
  - Retired by P9 (S:875-877: "if it has taken seeds, the custody rule above");
  - custody bullet (S:388-396: the exit is a passing image check, and disposal is stated
    only for condemned or C11-retired boards).
- **Problem**:
  - Under S (see R38-I3), a Start before the closing check marks the CHIPID. A later P9
    retires it with "taken seeds" set, although no seed could have been typed: no code
    exists before the closing check passes.
  - Its custody exit, a passing image check, is unreachable on a P9 board, and no
    disposal rule covers it, so the user is told to keep it forever.
- **Fix**:
  - Mark seeds only for a CHIPID that is provisioned or whose session's check is the
    closing check, or say that a P9 board's mark imposes nothing.
  - Alternatively, extend the disposal rule to "retired by P9 after taking seeds".
  - Resolve this together with R38-I3.

## Nit

**R38-N1.** The typed-returns counts disagree in their details. §4.6.2 (S:1291-1294)
says the fourth return is "64 bits, never recomputed online, typed at provisioning's
closing check and after each image check". §10.1 (S:1970-1972) and P A10 say "about 65
bits"; §10.1 also says "typed once at provisioning". Neither names the holder's report,
which carries the same values from the holder's image. Fix: use "about 65 bits (the
64-bit dump hash and one bit of `KEY_INVALID`), entered at provisioning's closing check
or in a holder's report, and afterwards only compared" in all three places.

**R38-N2.** §4.6.3 item 9 (S:1429) reads "the `KEY_INVALID` value and dump hash the check
took from the check sheet". When the session's check is provisioning's closing check
(S:680-684), the check shows those values; it does not take them. §8.1 step 4 (S:1854)
says "showed or took". Fix: use "showed or took" in item 9 too.

**R38-N3.** C12's text (S:863) says "the registry stays at provisioning in progress". For
a CHIPID never typed online (see R38-I2), the registry holds no such state. Fix: "the
registry entry, if any, is unchanged".

**R38-N4.** S:458, "a later P5 or P9 changes it": since 07:40Z item 5, "provisioned" can
no longer come before P5 or P9, so "later" now means after P1's in-progress entry. Fix:
"a P5 or P9 during provisioning changes the in-progress state (condemned or Retired)".

**R38-N5.** S:816-817: "a BOOTSEL host made an added or changed boot key slot, a
rehearsal key, or a written row" does not parse ("made a rehearsal key"). Fix: "since a
BOOTSEL host is the cause of an added or changed boot key slot, a rehearsal key, or a
written row outside §3b's set". Keep the ruling's quoted phrase intact.

**R38-N6.** Plan side:
- P's R24 preamble (P:3029-3033) says "so no Pending row remains", yet the table ends
  with a "Flagged back" row (P:3068).
- P §3b (P:396-401) still says "until the owner rules".
- Both are settled by 07:50Z (R38-I1). Fix them in the same pass.

**R38-N7.** The exposure question for a holder's engraver (S:822-832) still names "the
offline Sitting computer" and "this online computer". For the holder these are the
holder's own offline computer and any computer. Fix: after "Ask <holder> before you
answer", say "their own offline Sitting computer".

**R38-N8 (external fact, partly UNVERIFIED).** S:506-507 says that booting the fork image
"writes neither OTP nor flash" given no rollback version and no TBYB flag.
- Per `varm_launch_image.c` L23-32 and L446-449, an implicit buy can also erase the sector
  at `version_downgrade_erase_flash_addr`. That address is cleared unless the boot is a
  flash-update boot (L206-212), and it is set by the A/B-partition version logic.
- An image with no partition table, booted by a normal reboot, is unaffected. Neither
  condition is stated in S or P, and S4's before-and-after test compares only the OTP
  dump.
- Fix: add "and no partition table (no A/B slots), booted by a normal reboot", or extend
  the S4 test to the flash map. Whether S4's picotool route performs a flash-update boot is
  UNVERIFIED.

## Known pending points (not counted)

- **Page 0's write lock found set at retail.** S:541 and S:556 require page 0's write
  lock to be set at retail and when provisioned. S:494-496 and S:544-545 mark the
  inferred retail value as likely leaving page 0 unlocked, and the source supports that
  inference (above).
  - Until H0, every honest board would fail P6 ("page 0's write lock found clear" is in
    P's P6 test list). The 07:45Z fallback covers this.
  - The custody bullet (S:397-399, "page 0's per-chip rows, which page 0's factory write
    lock keeps from any write, excepted") states the lock as fact, not *likely*. Consider
    "(which page 0's factory write lock, if H0 confirms it, keeps from any write)".
- **The no-id retail-lock point** is now ruled (07:50Z) and is counted as R38-I1.

## Judgements (the brief's checklist)

| Item | Verdict |
|---|---|
| §4.4 table against P S4, row by row | P1, P2, P3, P5, P8, P9, C1, C2, C4 to C6 and C8 to C12 match in condition, outcome, sub-id and exposure. P4: S omits P's "slot 0 included" ("any key slot" covers it), which is acceptable. P6 and P7 match P apart from the no-id lock rule (R38-I1). C3 matches, apart from the holder-report exemption (R38-M6). C7 matches. P's A9 differs on seed sessions in progress (R38-I3), on typed-value sources (R38-M7), and on the no-downgrade list (R38-M2). |
| Severity order | Consistent in S and P: C10, C1, C12 (alone), then C2 to C9 collected: (i), (ii), (iii), Retired (C11, decided before C2), C7/C9 before C4, C4. No contradiction found. |
| Registry states and the closing-check rule | The states (unprovisioned, in progress, provisioned, retired, condemned) and the closing check only while in progress are stated consistently. The rule is not enforceable as written (R38-I2). There is a stuck loop (R38-M2) and stale "later" wording (R38-N4). |
| Holder flow | CHIPID marked at plan issue (S:371-373, S:781-782), the creator answers the question and asks the holder first (S:830-832), and four values reported (S:366-370, S:380). Gaps: the per-session return (R38-M4), the question's fill-in (R38-M5), the C3 exemption (R38-M6). |
| "Four typed returns" | §4.6.2, §10.1 and P A10 all count four, and §4.6.3 item 9 and §8.1 list the values. Bit counts and timing wording differ (R38-N1), and item 9 says "took" where §8.1 says "showed or took" (R38-N2). |
| P7 per-cause permanence | Outcome and user text agree: white-label anomaly, unreadable row and collision guard are permanent; an unknown id and unrecorded outside-row values may lift (07:20Z, 07:45Z item 3). Gap: an unknown id with an unreadable row (R38-M3). |
| Page 0 per-chip carve-out, guard and fallback | The carve-out is consistent across the custody bullet, Expected OTP state, P7, C5 and P §3b. The fallback states the revision-bit consequence (07:45Z item 2). The guard's bits are underspecified against firmware (R38-M1). |
| No-rollback/no-TBYB constraint | Stated in Expected OTP state, step 4, C7, §13 and §14 item 8, and matches P F9a/F9b, S4 and H0. Boot-ROM and picotool facts verified. The partition-table caveat is open (R38-N8). |
| User-facing texts against rows | P7, C3 (closing-check text), C12, Condemned, Retired by P9 and C11 match their rows. Open: holder exposure text (R38-M5, R38-N7), step-6 custody (R38-M11), (i) reason grammar (R38-N5). |
| Cross-references | Every row id cited exists. "C1 to C12" is used where needed. §4.6.2 "Later releases", §8 step 6/7, §13, §14 items 5 and 8, plan §3a/§3b item 5, F9a/F9b, S3/S4/S7 and H0 resolve. |
| §15 against the body | The R37 table and the 07:45Z addendum describe the body accurately, except "Pending: None" (R38-I1) and the missing 07:45Z in the intro (R38-M10). |
