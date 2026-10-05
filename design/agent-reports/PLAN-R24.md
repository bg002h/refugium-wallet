# PLAN-R24: full review of plan draft 8 at 15d51bf (R23 and 07:00Z to 07:20Z folds)

Scope: the whole of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 15d51bf, branch
`claude/project-thread-rcj081`. I checked it against:
- the UI spec at the same commit (S), §4.4 in particular ("Expected OTP state", steps 1 to
  6, "Engraver outcomes" S:700-779);
- `PLAN-R23.md` and `RULINGS-0440Z-0455Z-verbatim.md`;
- the rulings as the plan cites them (07:00Z, 07:10Z, 07:15Z, 07:20Z);
- `design/agent-reports/PLAN-R15-revid-vectors.py`.

The review was read-only, apart from this report. Line numbers are P's and S's at
15d51bf.

## What I verified

- **Vectors.** I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py` (no
  `__pycache__` left).
  - Every id and status in P §3b matches the script: V1 to V13 and V18 to V25, and the
    dump hashes D1 to D4. V24 is refused with V1's id, 0833bcf14fbd482b. V18 and V22 are
    refused with no id. V19, V20, V23 and V25 are unreadable with no id.
  - V1's preimage (866 bytes) and V3's (967 bytes), as P prints them, are byte-identical
    to the script's output. Their SHA-256 prefixes are 0833bcf14fbd482b and
    64e8fb37bd09e010.
  - The masks 0xfffffe, 0xff9fff and 0xfff0f0 equal the script's `MASK`.
  - The vector addresses are right: page 1's LOCK0 (0xf82) and page 62's LOCK1 (0xffd)
    in V23, page 2's LOCK0 (0xf84) for slot-3 row 0x0b0 in V24, and page 0's LOCK1
    (0xf81) for CRIT0 copy 0x03a in V22.
  - The script prints a D5 that P does not list (see R24-N2).
  - §3b's set holds 219 rows. The script reports 3877 rows outside it for V1, and
    4096 − 219 = 3877.
- **§6.**
  - I parsed the table. It has 60 phases. Every dependency it names is a phase or one of
    four external gates: Brian, §9 item 4, §9 item 5 and the mr1 spec change.
  - A DFS finds no cycle, and every phase is upstream of R4.
  - I spot-checked the body Depends lines of H0, S3, S4, S5, A9, A10 and U3, and they
    agree with their §6 rows.
- **Cross-references.**
  - Every "row P*/C*" names an existing row.
  - Every V number in use exists. V14 to V17c are named only as retired.
  - Risks 1 to 15, §9 items 2 to 15, errata 4, 7, 9, 11 and 12, and §10's R23 table all
    resolve.
- **S4 against S §4.4.** I compared the rows, checks, outcomes, sub-ids, exposure and A7
  ids one by one. They agree, except for R24-M1, R24-M6, R24-M13 and the spec-side items
  in R24-N7.
  - The severity order is the same in both, apart from C7 with C9 (R24-M13).
  - P's Order paragraph states C10, then C1, then C2 to C9, as S does.
- **External facts**, all against raw source:
  - **picotool 2.3.1 `main.cpp`**, from raw.githubusercontent.com, tag 2.3.1, identical
    to the copy prior rounds used:
    - `otp dump`'s CLI is at L1410-1439: raw is the default, and the doc string is "Dump
      entire OTP".
    - In `otp_dump_command::execute` (L9331-9442), `do_ecc` is set at L9333 and `bEcc`
      at L9378.
    - Pages 0 to 60 are read per page and the last three pages per row
      (`OTP_SPECIAL_PAGES` 3).
    - `PICOBOOT_NOT_PERMITTED` is recorded per page or row, and any other error is
      rethrown.
    - The listing prints `XXXXXXXX` for such a row. With `--output`, the BIN is written
      instead of the listing, never both (see R24-M12).
    - `otp get -r` is at L1379, `otp set -r` at L1474 and `otp_calculate_ecc` at
      L5474-5486. The BRP flip in the `otp get` display is at L9247.
    - `determine_chip_revision` reads byte 0x13 (L2344 onward), and `revision_name` is
      in `model/model.h`.
    - `seal --rollback` with no rows defaults to `DEFAULT_BOOT_VERSION0` and `1`
      (L6148-6152).
  - **pico-sdk master `otp_data.h`**:
    - `SECURE_BOOT_ENABLE` is `CRIT1` bit 0. `DISABLE_OTP_BOOT` is `BOOT_FLAGS0` bit 13,
      `ENABLE_OTP_BOOT` bit 14 and `ROLLBACK_REQUIRED` bit 11.
    - `KEY_VALID` is `BOOT_FLAGS1` bits 3:0 and `KEY_INVALID` bits 11:8.
    - The `USB_BOOT_FLAGS` valid bits are bit 22 (address) and bit 11 (SCSI version).
      The white-label index 11 is `SCSI_INQUIRY_VERSION_STRDEF`.
    - There are 128 lock rows (0xf80 to 0xfff). Each says "This OTP location is always
      readable".
    - The CHIPID, RANDID, `ROSC_CALIB`, `LPOSC_CALIB` and `INFO_CRC` descriptions are as
      quoted.
    - Two further facts, used below: `NUM_GPIOS` (0x018), whose description reads
      "Should read 48 in the QFN80 package"; and `DEFAULT_BOOT_VERSION0/1` (0x04e to
      0x053), "Default boot version thermometer counter".
  - **pico-bootrom-rp2350 master `src/main/arm/varm_launch_image.c`**:
    - L434-441: on a secure boot of an image whose rollback version names OTP rows, the
      boot ROM records a pending OTP update.
    - L111-145, `s_varm_crit_buy_update_otp_version`: it burns the thermometer bit, then
      sets `BOOT_FLAGS0.ROLLBACK_REQUIRED`.
    - Both writes happen at boot, with no host involved (R24-I1).
  - **UNVERIFIED**:
    - whether the fork's signed image, or upstream SeedHammer's, carries a rollback
      version;
    - that the A4 ROM (tag `A4`, c6cdb17) has the same rollback code as master (I read
      master only);
    - the RP2350 datasheet, which I did not fetch;
    - which rows a retail unit's boot ROM refuses in BOOTSEL.

## Critical

None.

## Important

**R24-I1. The boot ROM writes OTP when it boots a signed image that carries a rollback
version. The plan asserts that step 4 writes no OTP, and nothing stops the fork image
from carrying one (P:1525-1526 "the image install and PD boot check (step 4, no OTP
write)"; P:1568 "repeats steps 2 and 4, which write no OTP"; P:242 revision bits "never
written by provisioning"; P:1519-1521 honest unit "never condemned"; R2's re-sign loop
P:1822 "re-imaged ... (no OTP write)"; F9a/F9b P:1014-1023).**

- The fact (pico-bootrom-rp2350 master, `varm_launch_image.c` L111-145 and L434-441):
  - When secure boot is on, and SeedHammers ship with `SECURE_BOOT_ENABLE` set (§3b
    table), booting an image with a rollback version burns a bit of the image's rollback
    rows.
  - picotool's default rows are `DEFAULT_BOOT_VERSION0/1`, 0x04e to 0x053, which lie
    outside §3b's set (`seal`, main.cpp L6148-6152).
  - The boot ROM also sets `BOOT_FLAGS0.ROLLBACK_REQUIRED` (bit 11), a revision bit in
    §3b's id.
- If the fork image carries a rollback version:
  - **Every honest provisioning condemns itself.** Step 4's PD boot writes OTP. Step 5's
    re-read then sees "an OTP change on the same CHIPID between reads other than this
    run's own writes", which is P4, condemned (i).
  - If that were somehow passed, the closing image check would find the id changed
    (C3) and a row outside §3b's set changed (C5, (i)).
  - Any later fork release with a higher rollback version, installed by R2's re-sign
    loop or by a fork update shipped as a new Sitting release, condemns every board it
    boots on at its next image check (C3, C5, dump hash).
- Upstream SeedHammer firmware booted at retail would likewise leave thermometer bits
  and `ROLLBACK_REQUIRED` that vary with the unit's firmware history. That gives more
  "revision unknown" ids, which is fail-safe but worth H0 knowing.
- No passage names rollback versions. F9a's and F9b's Done-when do not check for one,
  and S4 has no test that a PD boot leaves the full dump unchanged.
- Whether the fork image carries a rollback version is UNVERIFIED (the fork's signing
  path is not in the recon). The text's "no OTP write" is therefore unproven, not
  merely loose.

Fix:
- F9a and F9b Done-when: the signed image carries no rollback version (and no
  TBYB-deferred "buy"), checked with the pinned picotool's `info`.
- E4a's release procedure states the rule.
- S4 Done-when: the full dump before and after step 4's PD boot is byte-identical, on
  the development board and on a mimic.
- H0 reads `DEFAULT_BOOT_VERSION0/1` and `ROLLBACK_REQUIRED` on retail units and
  records whether upstream firmware burns them.
- Change "no OTP write" at P:1526 and P:1568 to "no OTP write by the host; the image
  carries no rollback version (F9a), so its boot writes none".
- **Needs an owner ruling** if anti-rollback for fork images is wanted, since that would
  make boot-ROM writes a legitimate change between reads and at the image check (a rule
  change to P4, C3, C5 and the dump hash).

## Minor

**R24-M1. P8 contradicts the spec's P8 for a board that has taken seeds (P:1625
"nothing recorded online, since no CHIPID was read"; S:747 "a board that has taken seeds
goes to C10 and C11 ... it is reported online as row C11, and the guide says so
[R36-M11]").**

- The plan's §10 R23 table files R36-M11 under "R36 others: spec only". But the spec's
  row changes what A7, A9 and the guide do, so it is not spec-only.

Fix:
- Add the spec's clause to P8's Exposure and Outcome cells.
- Add an A9 test: a P8 on a CHIPID with seeds is entered as the C11 pick.

**R24-M2. A11's check sheet has no line for the dump hash or the `KEY_INVALID` value
(P:1403-1405; 07:15Z: "the check sheet carries its hash"; P:598-601 and the S4 codes
paragraph P:1589-1591).**

- A11 adds only the revision-id line, and its Done-when tests nothing new. The user is
  told to write both values on a sheet that has no place for them.

Fix:
- A11: lines for the dump hash, with A7's check characters, and for the `KEY_INVALID`
  value (clear or 0xC) beside each engraver's CHIPID.
- Add a Done-when test.

**R24-M3. Holder-owned boards have no recorded `KEY_INVALID` or dump hash, but A9 still
compares them (P:1299-1303 "with the id the user types the `KEY_INVALID` value the check
read, which A9 compares with the recorded one"; holder gates P:1335-1339 "compared as
above"; P:1283-1285 a holder's report creates a provisioned entry).**

- A holder's CHIPID report carries only the CHIPID and the revision id (S:2170, R22-M3
  fold). So for a holder entry A9 has no value to compare with, and this can be built in
  two ways: skip the check, or refuse the holder's result.
- The offline check on the holder's side is fine, since the holder has their own sheet.

Fix (**needs an owner ruling** if the holder's report must grow):
- Either the holder's report also carries `KEY_INVALID` and the dump hash,
- or A9 skips the `KEY_INVALID` comparison for holder-owned entries, with a test.
- Mirror the choice in S.

**R24-M4. A board met with the complete sequence (P2) and no dump hash on its sheet can
be built two ways (P:1551-1555 "except at provisioning's closing image check, which
produces both"; P:1286-1289; A9 P:1260-1266).**

- A run interrupted after step 5's writes but before step 6 has a registry entry, typed
  at the P1 precheck and so provisioned, but no dump hash and no `KEY_INVALID` on its
  sheet.
- On reconnection it is P2, and goes to "the image check". Nothing says whether that
  check is provisioning's closing check (it produces the hash and value) or an ordinary
  one (it needs them and cannot run).
- A9 also has no state for "provisioned, sheet values not yet typed", and no gate that
  keeps a seed session from opening before they are typed.

Fix:
- State that the image check after P2 on a CHIPID whose registry entry lacks the dump
  hash is the closing check, and that A9 accepts the hash and value from it once.
- Or state that such a board is treated as P9 or condemned (**owner ruling** if so).
- Add a gate in A9, with tests.

**R24-M5. A7's list of no-id cases says "P7 for an unreadable row", but V24 shows that
case with an id (P:1205-1207; P:568-570 V24 "refused, with an id ... 0833bcf14fbd482b";
P7 outcome P:1624 "with the id noted, or by the CHIPID-only form").**

- An unreadable fixed row, or a row outside §3b's set, under a differing lock leaves the
  id computable, because that row is not in the id's row set.
- So A7 and S4 can show either the CHIPID-only form or the id, and A9 receives one or
  the other.

Fix: write "P7 for an unreadable walked row or row of the id's row set (V18, V22); an
unreadable row outside the id's row set (V24) keeps its id". Add the expected form to
A7's V24 test.

**R24-M6. An unreadable lock row on pages 0 or 3 to 63 at the image check goes to C8 by
§3b, but it has no id, and C8 does not produce the CHIPID-only form (P:578-580 "at the
image check (iii) (C8)"; C8 P:1634 "(a row outside the id's row set, a lock row
included, 07:15Z; C2 takes the rest)"; C2 P:1628 "a revision row it cannot read"; A7
P:1205).**

- The lock rows of every page except 1 and 2 are revision rows, so they are inside the
  id's row set. C8's parenthetical is therefore wrong for them, and C2 also matches.
- Both outcomes are (iii), but the display form and the matched row differ.

Fix:
- C8: "a lock row of pages 1 and 2, or of any page, using the CHIPID-only form when no
  id exists".
- Or route a revision-row lock to C2.
- Name the choice in A7's no-id list.

**R24-M7. Several of the new 07:15Z rules have no Done-when test.**

- An unreadable row outside §3b's set at the precheck: P6 under the retail lock and P7
  under a differing lock (P:592-594). P6's tests list V19, V20, V23 and V25, and P7's
  the vectors, and none of these is outside §3b's set.
- The same row at the image check (C8). C8's tests name only a lock row.
- The listing's `XXXXXXXX` mark is read as unreadable, never as 0 (erased). This is the
  property that P:585-587 relies on: a refused row reads as 0 in the BIN and would pass
  as erased.

Fix:
- Add an injected row, for example 0x0c0 unreadable, to the P6, P7 and C8 tests.
- Add a parser test on a captured `otp dump` listing with an `XXXXXXXX` page and an
  `XXXXXXXX` row.

**R24-M8. `NUM_GPIOS` (0x018) is written at manufacture, but the plan and H0 expect every
row outside §3b's set except the per-chip ones to be empty (P:589 "H0 confirms retail
units leave those rows empty"; H0 P:670-673 and its Done-when P:751-753; per-chip
paragraph P:609-616).**

- `otp_data.h` says it "Should read 48 in the QFN80 package". The RP2350B is QFN80, so
  every retail unit has a non-zero row 0x018.
- This is not the open per-chip-rows point, since the value is per package, and the
  per-id record mechanism handles it.
- But H0's Done-when, "rows outside §3b's set are empty, or that is filed as a spec
  change", is now known to fail. The per-chip paragraph's list of rows "written at
  manufacture" is also incomplete.
- Rows 0x00c to 0x00f, 0x012 to 0x017 and 0x019 to 0x035 have no names in the header,
  and whether they are factory-written is UNVERIFIED.

Fix:
- Reword to "H0 records every non-empty row outside §3b's set per revision id; rows
  expected non-empty include `NUM_GPIOS`".
- Have H0 list page 0's factory rows from the datasheet.
- Name `NUM_GPIOS` in the per-chip paragraph as per-package, not per-chip.

**R24-M9. The retail-mimic preparation writes only §3b's rows, but the precheck and the
image check now compare every other row with the id's reference (P:1639-1648; P7
P:1624; C5 P:1631).**

- If H0 finds any non-empty row outside §3b's set on the chosen id (R24-M8: at least
  `NUM_GPIOS`, though the Pico Plus 2 W's RP2350B probably already reads 48), the
  mimic's other rows must match it too. Otherwise "an honestly provisioned mimic
  passing the image check" (S4 Done-when) fails at P7 or C5.
- The per-chip rows themselves are the open point.

Fix: the preparation script refuses a board whose rows outside §3b's set (apart from
the per-chip rows, pending) differ from the id's record where they cannot be written,
and writes them where they can. Add this to its gate tests.

**R24-M10. A7's description of sub-id (i) omits C5's new 07:15Z cause (P:1183-1185
"(i) a key fault, the rehearsal key on an unlisted CHIPID (S4 rows P4 and C5), or an
OTP state change on the same CHIPID between reads (P4)"; C5 P:1631).**

- The menu text the user picks from does not describe "a row outside §3b's set changed
  since provisioning". That is (i), with exposure from provisioning.

Fix: add "or an OTP row outside §3b's set that differs from the release's reference
(C5)".

**R24-M11. The scope of the re-reads at steps 3 and 5 is not stated (P:1530-1531
"re-reads the CHIPID and the OTP state"; P4 P:1621).**

- 07:15Z puts the full dump in "both checks". The re-reads are neither check.
- They can be built over §3b's set or over every row. Only the full-dump version
  catches a write to a user row between reads at P4. Otherwise it is caught later, at
  C5, with the same sub-id.

Fix: state "the re-reads read the full dump", or state that they read §3b's set and C5
catches the rest.

**R24-M12. `otp dump` produces either the BIN (`--output`) or the listing, never both in
one run (main.cpp L9410-9437). The plan's wording allows a two-run build (P:585-587
"S4 never takes a row's value from that file without the listing's marks").**

- A BIN read paired with a listing from a second read would join two reads of the board.

Fix: "S4 parses the listing of a single `otp dump` run (no `--output`); the BIN form is
never used".

**R24-M13. When C7 and C9 both apply, the spec says what happens and the plan does not
(S:712-714 "when both apply both are shown: install the pinned image, write the wipe
payload, then check again"; P:1546-1547).**

- The plan says only that C7 and C9 decide before C4. A build could show just one of
  them.

Fix: add the spec's sentence to S4's Order paragraph, and one test with both rows
applying.

## Nit

- **R24-N1.** §0's spec row (P:57) ends "07:00Z to 07:20Z at acfe330", but 15d51bf
  changed the spec again (the registry's full-dump wording, S:442-446). Name 15d51bf.
- **R24-N2.** The script prints "D5 dump hash of V25 None", and P lists only D1 to D4.
  §3b does not say that the dump hash is undefined when a row cannot be read. List D5,
  or state that an unreadable row leaves no dump hash (the board is condemned anyway at
  P6/P7 or C8).
- **R24-N3.** The collision guard (P7, P:1624 "a recorded id whose preimage differs ...
  is such an id") is filed under "for an id with no record, until a later signed Sitting
  release records it". But S3 refuses to record an id already present with a different
  preimage (P:1475-1477), so no later release can lift it. The guide's "a later release
  may know" is then false for this cause. Call it permanent. It is reachable only by a
  64-bit collision.
- **R24-N4.** An unreadable walked row that is also a lock row (a V5-shape structure on
  0xffa to 0xfff) meets both P7 ("unreadable" walked row) and the lock-row rule (P6).
  The P4, P6, P7 order makes it P6, and the script does too (`LOCKROWS & unread` is
  checked first). Say so in §3b and add a vector.
- **R24-N5.** Erratum 12 (P:212-213) and S3 (P:1472) ship "the recorded retail lock
  values" as their own field. §3b (P:571-573) defines the retail value from the
  records' lock rows. Say that the field is derived from the records (or the reverse),
  so the two cannot disagree.
- **R24-N6.** "A P9-retired CHIPID's custody checks are recorded by these rules"
  (P:1289-1290) points to no rule. A P9 board cannot pass an image check (S:788-790).
  Name the rule, or drop the clause.
- **R24-N7.** These need spec-side cross-file asks, not plan edits:
  - S's P6 (S:745) covers unreadable rows "a fixed-bit row or a plan §3b revision row"
    only. It omits rows outside §3b's set, which the plan routes by the same lock split.
  - S's C8 (S:756) says "a row with only fixed bits". It omits rows outside §3b's set
    and the pages 0 and 3 to 63 lock rows (R24-M6).
  - S's P7 user text (S:746), "For an id with no record only", contradicts its own
    Outcome cell and 07:20Z item 2 for a non-erased row outside §3b's set. The plan's A7
    cause list (P:1192-1197) is the right one.

## Flagged as needing an owner ruling (would change a rule's meaning)

- R24-I1, only if anti-rollback is wanted for fork images. Otherwise the fix is an
  implementation constraint on F9a and F9b.
- R24-M3, if the holder's CHIPID report must carry `KEY_INVALID` and the dump hash.
- R24-M4, if a P2 board without sheet values is to be refused or condemned rather than
  closed out.

## Known open points (not counted)

- **(1) Page 0's per-chip rows.** The text around this point is consistent with the
  pending mark in §3b and H0. But several passages state the rule without the pending
  carve-out, and as written they refuse every honest board:
  - row P7 (P:1624) and row C5 (P:1631);
  - S3's Done-when (P:1499-1500), which both "accepts two reads whose raw rows differ
    only in fixed bits (as #1 and a sealed retail unit)" and "refuses two reads that
    differ on a row outside §3b's set". Two units always differ in CHIPID and RANDID.
  - H0's Done-when (P:751-753).

  When the ruling lands, these need the carve-out. `NUM_GPIOS` (R24-M8) is a separate,
  per-package matter.
- **(2) The full dump's channel online.** A9 (P:1263-1266) and §3b (P:598-600) say the
  registry keeps the full dump, and they flag the missing channel. A10 (P:1395-1396)
  says only typed codes cross. The text is consistent with the flag.
- **Not counted, for the record.** The scratchpad holds a verbatim "UI brainstorm ruling
  2026-10-05 07:25Z" (received 07:21:48Z, after 15d51bf). It settles both points:
  - per-chip rows are out of P7 and C5 but in the dump hash, with page 0's write lock
    as a fixed bit;
  - the registry keeps the dump hash, never the dump.

  Its item (a) also replaces this plan's "some revision" reading of the retail lock
  value with "the value recorded for that board's own revision id" (P:571-575). I did
  not treat it as decided, since the plan does not cite it. The next fold must update
  §3b, the script's `RETAIL_LOCK` comment, P6 and P7.

## Notes (no finding)

- The R23 fold table's rows match the body in every case I checked: R23-I1 (P2 and the
  Order and Resume paragraphs), M1 to M8, N1 to N8, R36-I2, and the 07:00Z to 07:20Z
  items.
- The C11 tests at a wipe, the codeless-check window test, the per-row sub-id test and
  the session-number seed mark (07:10Z item 2) are present in A9's Done-when.
- The severity order and the "C7 and C9 before C4" wording agree with S. C1 after C10 is
  stated in both.

Tally: 0C/1I/13M/7N
