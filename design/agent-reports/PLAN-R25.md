# PLAN-R25: full adversarial review of plan draft 8 at db4a686 (R24 and 07:25Z/07:40Z/07:45Z folds)

Scope: the whole of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at db4a686, branch
`claude/project-thread-rcj081`. I checked it against:
- the UI spec (S) at the same commit, especially §4.4 step 6, the registry paragraph
  (S:446-475), "Engraver outcomes" and its table (S:793-886);
- `PLAN-R24.md`;
- the verbatim rulings 07:25Z, 07:40Z, 07:45Z, and 07:50Z, which arrived during the
  review (the no-id lock reading). The scratchpad also holds 07:15Z and 07:20Z, which I
  re-read for C5 and P7;
- `design/agent-reports/PLAN-R15-revid-vectors.py`;
- `design/FOLLOWUPS.md`.

This review was read-only apart from this report. Line numbers are P's and S's at db4a686.

## What I verified

- **Vectors.** I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py`. It left
  no `__pycache__`.
  - Every id and status quoted in §3b and A7 matches the script:
    - V1 to V13 and V18 to V26;
    - V24 is refused with id 0833bcf14fbd482b;
    - V18 and V22 are refused with no id;
    - V19, V20, V23, V25 and V26 are unreadable with no id;
    - D1 baefe977b39639d0, D2 999ad18a1ce00898, D3 d613a8db26c860c3 (outside §3b's set:
      True), D4 37470a520caaea7c;
    - D5 is None.
  - V1's preimage (866 bytes) and V3's (967 bytes), as printed in P:500-527 and P:535-565,
    are byte-identical to the script's output. Their SHA-256 prefixes are 0833bcf14fbd482b
    and 64e8fb37bd09e010.
  - The masks 0xfffffe, 0xff9fff and 0xfff0f0 equal the script's `MASK`.
  - The script reports 3877 rows outside §3b's set for V1 (4096 − 219).
- **§6.** I parsed the table:
  - 60 phases.
  - Every dependency is a phase or one of four external gates: Brian, §9 item 4, §9 item 5
    and the mr1 spec change.
  - A DFS finds no cycle, and every phase is upstream of R4.
  - The body Depends lines of F9a, F9b, A9, A10, A11, S3, S4, S5, S7, H0, A7, E4a and R2
    agree with their §6 rows.
- **S4 against S §4.4.** I compared rows P1 to P9 and C1 to C12 cell by cell: conditions,
  outcomes, sub-ids, exposure, texts, the "provisioning in progress"/"provisioned" states,
  the closing-check rule and C12. They agree, except for the items below (R25-I1, M3, M4,
  M8, M10).
  - The severity order (C10, C1, C12; then C2 to C9 by (i) > (ii) > (iii) > Retired (C11) >
    C4; C7 and C9 before C4; both shown) is the same in both.
- **Cross-references.**
  - Every row id P*/C* cited exists. §9 item 16 and §10 R24 exist.
  - The V and D numbers cited exist.
- **FOLLOWUPS.** The entry `mr-gui-f9-no-otp-rollback` exists (P cites 05cc6f4, the commit
  that added it). Its Companion line names mnemonic-engrave F-707 at "commit 35daadb, PR 9".
  P cites ccdf915 instead (R25-M9).
- **External facts.** All were fetched from raw.githubusercontent.com in this round.
  - **picotool 2.3.1 `main.cpp`** (identical to the copy earlier rounds used):
    - `otp dump`'s CLI is at L1410-1439: raw is the default ("Get raw 24-bit values. This
      is the default"), and the doc string is "Dump entire OTP".
    - `do_ecc` is set at L9333 and `bEcc` at L9378.
    - With `--output`, the BIN is written instead of the listing (L9410-9437), and an
      unreadable row prints `XXXXXXXX`.
    - `OTP_PAGE_COUNT` and `OTP_PAGE_ROWS` are both 64, so `OTP_ROW_COUNT` is 4096
      (L90-92). `OTP_SPECIAL_PAGES` is 3.
    - `seal --rollback` with no rows defaults to `DEFAULT_BOOT_VERSION0/1` (L6148-6152).
    - **New this round:** `info` prints "rollback version" and "rollback rows" only when
      the version item lists OTP rows (L3789-3797), and "tbyb: not bought" for a TBYB
      image (L3721-3723). Basic `info` shows only the best block; `-m`/`-a` shows every
      block (L4072-4097).
  - **pico-sdk master `otp_data.h`**:
    - `DEFAULT_BOOT_VERSION0` is at 0x04e and `DEFAULT_BOOT_VERSION1` at 0x051, so rows
      0x04e to 0x053, RBIT-3.
    - `ROLLBACK_REQUIRED` is `BOOT_FLAGS0` bit 11. Its description reads "Require binaries
      to have a rollback version. Set automatically the first time a binary with a
      rollback version is booted."
    - `PAGE0_LOCK1` holds `LOCK_S` (bits 1:0; 1 = "can be read by Secure software, but can
      not be written"), `LOCK_NS` (bits 3:2; "READ_WRITE and READ_ONLY are equivalent in
      hardware") and `LOCK_BL` (bits 5:4), with copies R1 at 15:8 and R2 at 23:16.
      So the plan's reading of 0x040404 is right.
    - `NUM_GPIOS` is at 0x018.
  - **pico-bootrom-rp2350 `src/main/arm/varm_launch_image.c`**, master and tag `A4`, which
    are byte-identical:
    - L416-423 is the new fact. With secure boot on and `ROLLBACK_REQUIRED` set, a hardened
      assert requires `image_def->core.rollback_version` to be non-zero.
    - L434-441: the OTP write at boot needs `rollback_version_otp_info.row`, which means the
      image lists rows. A TBYB image defers the write; it is not done at boot.
    - L111-145: the buy burns the thermometer bit, then `ROLLBACK_REQUIRED`.
  - **pico-bootrom-rp2350 master `varm_otp.c`** L287-293 and L392-398, and **`usb_device.c`**
    L1114-1117 and L1755-1762: as P cites them.
- **UNVERIFIED:**
  - whether any retail SeedHammer has `ROLLBACK_REQUIRED` or rollback rows set, that is,
    whether a published upstream release carries a rollback version. GitHub access to
    `seedhammer/seedhammer` is not enabled in this session;
  - the RP2350 datasheet (not fetched);
  - the retail value of page 0's `LOCK1`.

## Critical

None.

## Important

**R25-I1. A9 forbids a seed session on a CHIPID in progress, but the spec's step 6 keeps
the one-button flow, which opens step 3 before the closing check.**

- Location: P:1400-1403 ("while a CHIPID shows provisioning in progress, A9 opens no seed
  session for it"); A9 Done-when P:1519-1520 ("a P1 entry is recorded as provisioning in
  progress, opens no seed session").
- Contradicted by S:680-684 (step 6): "If the user types the CHIPID and revision id into
  Refugium when the precheck shows them and opens step 3 before this check, the check takes
  that session's plan id and number and its code serves the seed session too, so one button
  entry does both."
- Problem:
  - Under the spec, a session number is issued for a CHIPID that is still in progress, and
    the closing check's code serves it.
  - Under the plan, A9 refuses to open that session.
  - No ruling makes the plan's gate. 07:40Z item 5 says only that an image check on a board
    still in progress refuses with "finish provisioning", and that "provisioned" is set
    only after the closing check. The gate came from R24-M4's suggested fix.
  - The difference matters elsewhere too:
    - 07:10Z item 2 marks the CHIPID as having taken seeds when its session number is
      issued. Under the spec flow, an in-progress CHIPID can carry seeds, which changes
      exposure, no-downgrade and C11 handling.
    - The A9 property test "no sequence opens step 4 ... with a code missing" is built
      differently in each case.
  - The two documents can therefore be built two ways.
- Fix, either:
  - (a) Align the plan with the spec. A9 may issue a session number for a CHIPID in
    progress. The closing check then carries that session's code. A9 accepts that code
    only together with the closing values, which are accepted once and make the CHIPID
    provisioned, and opens step 4 only after that. Add a test: the one-button flow, with
    the CHIPID marked as having taken seeds at issue.
  - (b) Keep the plan's gate, and file a spec change deleting S:680-684's one-button
    sentence.
- **Rule flag:** (b) changes a spec rule. It needs the owner or the spec round to choose.

**R25-I2. A retail unit with `ROLLBACK_REQUIRED` set cannot boot a v1 fork image, which
carries no rollback version. The plan has H0 record the bit but defines no consequence.
Such a board passes P1, has its slot-1 key burned, then fails step 4 and is retired (P9).**

- Location:
  - H0, P:757-759 and its Done-when P:845-846 ("the rollback rows (0x04e to 0x053) and
    `ROLLBACK_REQUIRED` are recorded per unit");
  - §3b's table, P:468 (`ROLLBACK_REQUIRED` is a revision bit);
  - P1/P9; §1 and §9 item 16 (no rollback version in v1).
- Fact (pico-bootrom-rp2350 `varm_launch_image.c` L416-423, identical at tag `A4`):
  - With secure boot on and `BOOT_FLAGS0.ROLLBACK_REQUIRED` set, the boot ROM asserts that
    the image has a non-zero rollback version.
  - `otp_data.h`: the bit is "Set automatically the first time a binary with a rollback
    version is booted".
  - SeedHammers ship with secure boot on (§3b table).
- Problem:
  - Suppose upstream SeedHammer firmware ever booted with a rollback version on a unit. The
    spec says published releases are UNVERIFIED (S:858).
  - That unit then has `ROLLBACK_REQUIRED` set. It is only a revision bit, so the precheck
    accepts it once its id is recorded.
  - Provisioning burns slot 1's key rows and `KEY_VALID` (irreversible). Step 4's PD boot
    of the v1 fork image (no rollback version, 07:40Z item 1) then always fails, and row P9
    retires an honest board.
  - If H0 finds the bit set on retail units, every v1 board fails this way. 07:40Z item 1's
    choice of no rollback version is then incompatible with the retail fleet.
  - S4's claim that an honest unit "is never condemned" (P:1683-1687) does not cover
    retirement after an irreversible burn.
- Fix:
  - H0's Done-when: if any retail unit reads `ROLLBACK_REQUIRED` set, file a spec change
    before S4 and F9a ship.
  - Until that is ruled, the precheck refuses, before any write, a board with
    `ROLLBACK_REQUIRED` set (by majority of its three copies). This is a new P7 cause or a
    fixed bit that must be found clear.
  - Add a test.
- **Rule flag:** reclassifying `ROLLBACK_REQUIRED`, which is a revision bit by 04:15Z's
  default, or adding a P7 cause, changes a rule. So does reconsidering 07:40Z item 1 if
  retail units have the bit set. Both need an owner ruling.

## Minor

**R25-M1. The 07:50Z ruling is not cited. The text still calls the no-id lock reading
pending.**
- Location:
  - P:397-400: "until the owner rules (flagged back, §10 R24), this plan compares each of
    its locks with that lock row's value in any recorded revision, draft 8's reading";
  - the §10 R24 "Flagged back" row (P:3067) and its "07:25Z item (a)" row ("For a board with
    no id, see 'Flagged back'");
  - the script's `RETAIL_LOCK` comment ("the plan's interim reading ... pending the owner,
    §10 R24").
- Problem: 07:50Z rules exactly this reading, for the no-id case only, with V19 and V20
  unchanged (P6). The behaviour is right; the citation and the "pending" wording are stale.
- Fix: replace "until the owner rules ... draft 8's reading" with "as UI brainstorm ruling
  2026-10-05 07:50Z rules (the no-id case only)". Add a fold row for 07:50Z. Update the
  script comment.

**R25-M2. An id-bearing board whose id has no record, with an unreadable fixed row or row
outside §3b's set: P6 or P7?**
- Location:
  - P:392-397: "a fixed-bit fault condemns before the id is computed (S4 rows P4, P6) ... a
    board whose id has no record is already refused (P7)";
  - S4 Order P:1708-1711: "The precheck reads every row first, then evaluates P4, P6 and P7
    in order ... so the fixed bits are evaluated before any id is computed";
  - row P6 P:1806 (no exception stated).
- Problem:
  - P6's unreadable-row branch needs the lock's retail value. By 07:25Z(a) that is the
    record of the board's own revision id, so the id must be computed and looked up first.
  - 07:25Z(a) says that when the id is unknown the board is already refused, which makes
    the outcome P7.
  - But the Order paragraph and the P6 cell say P6 is evaluated before any id. An
    implementer could take the page 1 and 2 locks (fixed rows with one retail value)
    without the id and condemn (P6).
  - Neither the vectors nor the tests cover the case: V24 and V25 use V1's id as the
    recorded one.
- Fix:
  - In P6's cell and the Order paragraph, say that the unreadable-row branch uses the
    board's own id's record, and that an unrecorded id sends the board to P7 (07:25Z(a)),
    while key faults and fixed-bit values still go first.
  - Add a test: V25's shape on a board whose id is not recorded gives P7.

**R25-M3. A9's no-downgrade rule omits "provisioning in progress", which the spec
includes. The P7 path on an in-progress board then loops.**
- Location: P:1390-1394 ("a CHIPID recorded provisioned, Retired, or as having taken seeds
  is never overwritten by an unprovisioned or refused record"). S:450-453: "a CHIPID
  recorded as in progress, provisioned or retired, or as having taken seeds, is never
  overwritten".
- Problem:
  - Under the plan, a P7 refusal typed for an in-progress CHIPID downgrades it to
    unprovisioned. Under the spec, it is rejected and the user is sent to an image check.
  - That image check is C12 (prefix, no sheet values), which "decides alone" and sends the
    user back to the precheck, which gives P7 again. No row breaks the loop.
  - Such a board is one changed between an interrupted run and its resume, for example a
    written row outside §3b's set.
- Fix:
  - Add "provisioning in progress" to A9's no-downgrade list, with a test.
  - State the exit for an in-progress board that resumes into P7: recorded as refused while
    keeping in progress, or C12 not applying when the precheck refused. Mirror the choice
    in S.

**R25-M4. A9's and P2's acceptance clauses lack the spec's closing-check exception. A
closing check that ends in C4 is undefined.**
- Location:
  - A9 P:1405-1408: "a passing or C4 image-check result for a CHIPID the registry does not
    hold as provisioned (a CHIPID with no entry, or a board first met with a complete
    sequence, S4 row P2) is refused";
  - P2's Outcome cell P:1802: "a passing or C4 result for a CHIPID the registry does not
    hold as provisioned is refused online".
- Problem:
  - Read literally, both refuse the closing check of an in-progress CHIPID, since such a
    CHIPID is not provisioned. That contradicts P:1396-1399.
  - The spec words it as "holds neither as provisioned nor, for the closing check alone, as
    in progress" (S:459-461) and, in P2, "A result with the sheet's values".
  - It is also unstated whether a closing check that ends in C4 (a P2 board checked under a
    release that lacks its id) makes the CHIPID provisioned, given that C4 "leaves the
    state unchanged" and A9 "accepts once".
- Fix:
  - Use the spec's wording in both places.
  - State that only a passing closing check makes the CHIPID provisioned. A C4 closing
    check records nothing and leaves the entry in progress, with no value consumed.
  - Add a test.

**R25-M5. The PD-boot dump test "on a mimic" contradicts the plan's own statement that a
mimic has no PD boot.**
- Location:
  - S4 Done-when P:1878-1880: "the full dump read before and after step 4's PD boot
    byte-identical, on the development board and on a mimic";
  - P:1841-1842: "the PD boot row runs only on a SeedHammer whose revision id is
    recorded";
  - P:1885-1886: "a bare board has no PD supply or display".
- Fix: "on the development board (step 4's PD boot), and on a mimic after a secure boot of
  the rehearsal-signed image (no PD)". Or drop the mimic.

**R25-M6. P7 refuses only a *non-erased* row outside §3b's set, but C5 condemns any row
that differs from the reference. An erased row where the record holds a value passes the
precheck and is condemned (i) at the closing check.**
- Location: §3b P:664-669; row P7 P:1807 ("not erased and does not hold the value
  recorded"); row C5 P:1814 ("differs from the signed release's reference").
- Problem:
  - Suppose a recorded id carries a non-empty row outside §3b's set (beyond the per-chip
    rows), and a later retail unit of that id has the row erased.
  - That unit passes P1, is burned, and is condemned (i) by C5 at its closing check.
  - This contradicts P:1683-1687 ("an honest unit ... is never condemned").
  - H0 expects such rows to be empty, which keeps the case unlikely. But nothing gates it:
    H0's Done-when records non-empty rows, it does not refuse them.
- Fix: P7 also refuses a row whose value differs from the record when the record is
  non-zero, so the precheck and C5 use the same comparison. Or H0 files a spec change if any
  id's record has a non-empty row outside §3b's set other than per-chip rows.
- **Rule flag:** the first option changes 07:15Z's "not erased and not recorded" wording.
  It needs an owner ruling.

**R25-M7. The offline side of the closing check has no S4 test.**
- Location: rows P2 and C12 and the S4 Done-when (P:1802, 1821, 1870-1888); the rule at
  P:1722-1731.
- Problem:
  - No S4 test shows that the closing check:
    - at the end of a run, and after P2 with an empty sheet, displays the dump hash
      (D-vector computed) and the `KEY_INVALID` value it read;
    - and compares neither, so no C3 or C8 is raised from sheet values.
  - The A9 tests cover only the online acceptance.
- Fix: add both cases to P2's and P1's Done-when, plus one with sheet values present that
  does compare.

**R25-M8. Which values the user types online after an ordinary image check differs between
the documents.**
- Location: A9 P:1420-1422: "the `KEY_INVALID` value the check read and the dump hash it
  showed"; S:775-777: "the `KEY_INVALID` value and the dump hash the check took from the
  check sheet".
- Problem:
  - The plan has the check show the board's values. The spec has the user type the sheet's
    values.
  - The two can be built differently (what the screen shows, what the user types), and
    §3b (P:687-688) never says an ordinary check displays its recomputed hash.
- Fix: adopt the spec's wording, and state what the ordinary check's screen shows.

**R25-M9. The FOLLOWUPS companion is cited with the wrong commit.**
- Location: §4 row P:705: "companion mnemonic-engrave F-707 (ccdf915); the fork-side
  entry is filed by the UI brainstorm thread".
- Problem:
  - ccdf915 is this repo's commit that added the Companion line.
  - The entry itself (FOLLOWUPS.md:124) gives F-707 as "bg002h/mnemonic-engrave, commit
    35daadb, PR 9".
  - "the fork-side entry is filed by the UI brainstorm thread" leaves unclear whether
    F-707 is that fork-side entry. The entry's tier names bg002h/seedhammer, but its
    companion lives in mnemonic-engrave.
- Fix: "companion mnemonic-engrave F-707 (35daadb, PR 9; Companion line here at
  ccdf915)", and say whether a separate entry in the fork's tracker is still to be filed.

**R25-M10. The plan gives C10 a menu id. The spec says C10 is not a pick.**
- Location:
  - A7 id column for C10 (P:1819): "BOOTSEL not seen (offline only)";
  - A7 menu ids P:1305;
  - A9 test P:1514: "that a C10 pick records nothing".
- Contradicted by S:795-796: "each row that ends a check without a pass is a pick ...
  except P3, P8, C10 and C12, which record nothing [R37-N4]".
- Fix: give C10 "—" in the A7 column (its offline text stays). Replace the A9 test with
  "no C10 pick exists". Or file a spec ask.

## Nit

- **R25-N1.** The header (P:44-48) lists the 07:25Z and 07:40Z folds but not 07:45Z, which
  §10 R24 and the body cite. §0's spec row (P:62) still says "07:25Z and 07:40Z, with R37,
  are being folded by the spec's own round", but the spec folded them at bad77ef, and
  07:45Z at 836e973.
- **R25-N2.** D5 (P:614-615) and A7 (P:1336) say an unreadable row is "condemned or refused
  (P6, P7 or C8)". C2 (an unreadable row of the id's row set at the image check) is
  missing.
- **R25-N3.** Risk 9 (P:2208-2213) says an unrecorded id is "lifted, when a later signed
  Sitting release records that id". The collision guard is such an id (P7) and is
  permanent (07:45Z item 3). Add the exception.
- **R25-N4.** The reason given in E4a (P:1058-1059) is "the boot ROM would write OTP when it
  boots one" for "an OTP rollback version or a TBYB flag". For a TBYB image the boot ROM
  defers the write to the image's explicit buy (`varm_launch_image.c` L434-445,
  `s_varm_api_explicit_buy`), and a TBYB image alone writes no OTP. Reword: "a rollback
  version makes the boot ROM write OTP at boot, or at the image's buy when TBYB is set".
  §3b P:252 and the Resume paragraph P:1748-1749 cite only F9a; add F9b, the release S7
  pins.
- **R25-N5.** F9a's and F9b's Done-when use "the pinned picotool" (E3a's pin), but neither
  F9a nor F9b, nor §6, has an E3a edge. Only Lane F's preamble mentions the flake adopting
  the pin. Add "E3a (picotool pin)" to F9a's Depends and §6.
- **R25-N6.** §3b P:685-687, "A check runs as provisioning's closing check only while A9's
  registry shows that CHIPID's provisioning in progress", reads as an offline registry
  lookup (S:700: the check "makes no registry lookup"). S4 P:1725-1731 gets it right. Say
  "is accepted as the closing check only while ...".
- **R25-N7.** The F9a release check: `picotool info` prints "rollback version" only when
  the version item lists OTP rows (main.cpp L3789-3797). Basic `info` shows only the best
  block (L4094-4097). Name the exact check: `info -a` (or `-m`), no "rollback version" or
  "tbyb" line in any block. The boot ROM writes only when rows are listed
  (`varm_launch_image.c` L434), so this suffices for "no OTP write". But
  `ROLLBACK_REQUIRED`'s requirement (R25-I2) tests the non-zero version itself.
- **R25-N8.** These need spec-side asks, not plan edits:
  - S's P7 cell (S:849), "a page whose lock differs from the retail value recorded for the
    board's own revision id", lacks 07:50Z's no-id clause, and V22 is a no-id case.
  - The R25-I1 contradiction with S:680-684.
  - R25-M3's in-progress P7 loop.
- **R25-N9.** C12 (P:1821) applies to "a prefix ... short of the complete sequence". A
  retail board with an empty sheet and no OTP writes (the empty prefix) also matches it,
  and is told to "finish provisioning" a board never started. Say "a prefix, the empty one
  included", or route the retail case to C1's "provision this one".

## Flagged as needing an owner ruling (would change a rule's meaning)

- **R25-I1.** Only if the plan's gate is kept, option (b), which deletes the spec's
  one-button flow.
- **R25-I2.** How to treat `ROLLBACK_REQUIRED` set at retail: a refusal before any write
  (a new P7 cause, or a fixed bit that must be found clear), or reconsidering 07:40Z item 1
  if retail units carry it.
- **R25-M6.** Making P7 refuse an erased row where the record is non-zero changes 07:15Z's
  "not erased and not recorded" wording. The alternative, an H0 gate, does not need a
  ruling.

## Known open points (not counted)

- The no-id retail-lock reading is now decided by 07:50Z. The surrounding text agrees with
  it in substance; only the citation and "pending" wording remain (R25-M1). §3b, P6, P7,
  V19, V20 and V22 are consistent with it.
- The page-0 write lock (*likely* clear at retail, fallback per 07:45Z item 2), the
  0x040404 inference, `INFO_CRC`'s byte-address reading and H0's exact per-chip list are
  marked *likely*, *inferred* or pending H0, and the text around them is consistent.

## Notes (no finding)

- The R24 fold rows match the body for R24-I1, M1 to M13, N1 to N6, R37-I2 and R37-M7.
- C3's 07:45Z item 4 text and A7's 07:45Z item 1 reason text are present verbatim in
  intent.
- The 07:40Z items 2, 3, 6 and 7 are folded in A9, A11 and P9.

Tally: 0C/2I/10M/9N
