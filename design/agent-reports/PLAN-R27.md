# PLAN-R27: full adversarial review of plan draft 8 at 6ea90f0 (PLAN-R26, 08:15Z, 08:30Z and 08:35Z folds)

Scope: the whole of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 6ea90f0, branch
`claude/project-thread-rcj081`. I checked it against:
- the UI spec (S) at the same commit, especially §4.4: the holder bullet, the custody
  bullet, the registry, steps 1 to 6, "Its code", the exposure rules, the "Engraver
  outcomes" table (P1 to P9, C1 to C12) and the Condemned and Retired texts;
- `PLAN-R26.md` and its fold table (P §10, "PLAN-R26" and the 08:35Z addendum);
- `design/FOLLOWUPS.md`;
- the verbatim rulings 07:25Z, 07:40Z, 07:45Z, 07:50Z, 08:05Z, 08:10Z (with readings 7
  and 8), 08:15Z, 08:30Z and 08:35Z (both messages), and the fork thread's report of
  08:19Z (data, not a ruling).

Nothing in either document was edited and nothing was committed. Line numbers are P's
and S's at 6ea90f0. (During the fetches below, a mis-scoped `cd` briefly wrote nine
downloaded source files into the repo root; they were moved to the scratchpad at once
and `git status` is clean.)

## What I verified

- **Vectors.** I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py`
  (exit 0). No `__pycache__` was left anywhere under `design/`.
  - Every id and status in §3b and A7 matches the script:
    - V1 0833bcf14fbd482b, V2 = V1, V3 64e8fb37bd09e010, V4 9d6de337405f3e88,
      V5 9f13b9da98d8e446, V6 f2a45ae169f0974e, V7 0aa2af0722fa921e,
      V8 26edf673bf5aa735;
    - V9 c468289a5dffe292 refused, V10 23459dabfb87eab9, V11 fd2cc672988dae21 refused,
      V12 ac2cf5a05f7ae582 refused, V13 5eacffe70c88760e refused;
    - V18 and V22 refused with no id; V19, V20, V23, V25 and V26 unreadable with no id;
    - V21 16ef455f84786156; V24 refused with id 0833bcf14fbd482b;
    - V27 0833bcf14fbd482b (V1's id, bit 11 masked);
    - D1 baefe977b39639d0, D2 999ad18a1ce00898, D3 d613a8db26c860c3 (outside §3b's set:
      True), D4 37470a520caaea7c, D5 None.
  - The preimages printed at P:552-579 (V1, 866 bytes) and P:587-617 (V3, 967 bytes)
    are byte-identical to the script's output, compared by program. Their SHA-256
    prefixes are the ids.
  - Masks: `CRIT1` 0xfffffe, `BOOT_FLAGS0` 0xff97ff (bits 11, 13 and 14 cleared; the
    script prints `ff97ff`), `BOOT_FLAGS1` 0xfff0f0, as §3b item 4 says.
  - 3877 rows are outside §3b's set for V1 and 3857 for V3.
  - §3b's status lists (P:542-543) and A7's vector list (P:1458-1472) agree with the
    script's statuses.
- **§6.** I parsed the table programmatically.
  - 60 phases.
  - Every dependency is a phase or one of four external gates: Brian, §9 item 4, §9
    item 5 and the mr1 spec change.
  - A DFS finds no cycle, and every phase is upstream of R4.
  - The H0 → F9a edge is present (P:2434), and F9a's body Depends agrees (P:1197-1198).
    H0's upstream is {M-1, A3a, A0, E3a, S1}, none of them downstream of F9a.
  - I spot-checked the body Depends lines of F9a, S4, A9, A10, A11 and U3 against §6;
    they agree.
- **S4 against S §4.4, row by row** (P1 to P9, C1 to C12). The conditions, outcomes,
  sub-ids, exposure, A7 ids and texts agree, apart from R27-M3, R27-N3 and R27-N4. As
  before, the plan's "By sub-id" exposure cells are its stated convention for the
  spec's per-sub-id text.
- **Severity order.** It is the same in both documents (P:2035-2041; S:1016-1028):
  - C10 first, then C1, then C12, which decides alone;
  - then, among C2 to C9: (i) > (ii) > (iii) > Retired (only C11, decided before C2) > C4;
  - C7 and C9 decide only when no condemning row applies, and before C4; when both
    apply, both are shown.
- **Registry states and transitions.** I walked every one:
  - none → in progress (P1 entry; for a holder, the creator typing the holder's entry);
  - in progress → provisioned (a passing closing check, or a holder's closing report,
    accepted with the matching closing code);
  - in progress → condemned (P4 at a re-read, P5, a failed closing check, the re-typed
    entry with a differing id);
  - in progress → Retired:
    - by P9 or a permanent P7, with exposure only if a session number was issued;
    - by C11 with seeds;
  - in progress stays in progress (a liftable P7, a C4 closing check, C12, a mismatched
    closing code);
  - none or unprovisioned → unprovisioned (P7);
  - provisioned → condemned, or Retired (C11);
  - Retired, by every cause, terminal: a P1 entry is refused with "This SeedHammer was
    retired" and no number;
  - condemned terminal.
  Gaps: R27-M5 (what a condemned result does to a Retired CHIPID) and R27-M6 (session
  numbers for a condemned or Retired CHIPID).
- **Custody exit.**
  - §3b (P:760-768) and A9 (P:1564-1567) scope it to provisioned with seeds, creator- or
    holder-owned. Condemned and Retired never get it; in progress reaches it only through
    a passing closing check. That is consistent with 08:35Z and S:436-457.
  - Gap: R27-M7, how the exit is "offered".
- **Provisioning number, creator and holder.** I checked A7, A9 (provisioning bullet,
  holder gates (1) to (4)), A10, A11, S4's Order and Codes paragraphs, rows P1 and P2,
  and their tests against 08:05Z #2, 08:10Z, 08:15Z #1 and #2, 08:30Z #2 and 08:35Z's
  holder-flow items 1 and 2.
  - The order is correct: precheck entry, number, step 1's first write, closing report,
    then plan issue with the seeds-taken mark.
  - The number is printed on the holder's own check sheet and asked for after the
    read-only precheck.
  - Gaps: R27-M2, R27-M4 and R27-M10.
- **Closing code against session code (08:30Z #1).**
  - Two codes appear once in the board's life.
  - The number is folded into the closing code only, never into a session code (A7
    P:1396-1401, S4 P:2057-2060, A10 P:1838-1839, F2 P:1171-1173).
  - A9 accepts the session code only with the matching closing code (P:1604-1607). A7
    has a vector showing that the session code does not change with the number
    (P:1481-1484).
  - Gap: R27-M1, when the closing code is shown.
- **Exposure windows.**
  - A9 P:1644-1676: (i) counts from provisioning; the others from the last passing
    check or provisioning; a CHIPID with no passing check that is not yet provisioned
    counts from its first session number's issue (08:15Z #3).
  - A holder's window runs from plan issue. C11 runs from the last passing check, or
    from the first session's issue. P7 and P9 retirements after a session's issue count
    from that issue (08:10Z #7, 08:30Z #3).
  - Gap: R27-M8.
- **A Done-when test for every rule.** Each of 08:15Z #1 to #3, 08:30Z #1 to #6 and
  08:35Z (items 1 and 2, the custody exit, holder-flow items 1 and 2) has an A7, A9,
  A10, A11 or S4 test. Gaps: R27-M9 and R27-M10.
- **Cross-references.**
  - §9 items 2 to 16 cited all exist.
  - Every PLAN-R26-* id cited exists in `PLAN-R26.md`, and every spec R39-* id cited
    exists in S §15 R39.
  - P1 to P9, C1 to C12, V1 to V13, V18 to V27 and D1 to D5 all exist; V14 to V17 are
    cited only as retired.
  - FOLLOWUPS `mr-gui-f9-no-otp-rollback` exists (P:778). See R27-N5.
- **External facts.** Fetched this round from raw.githubusercontent.com.
  - **picotool 2.3.1 `main.cpp`:**
    - L1410-1439: `otp dump`, `--raw` "This is the default", `--output` "Output BIN
      file", "Dump entire OTP";
    - L9331-9442:
      - pages 0 to 60 are read a page at a time and the last three a row at a time
        (`OTP_SPECIAL_PAGES` 3, L93);
      - a `PICOBOOT_NOT_PERMITTED` page or row prints `XXXXXXXX`, and any other error is
        rethrown;
      - `bEcc` is set at L9333 and L9378;
      - `--output` writes the BIN and skips the listing, a refused row staying 0 from
        the zeroed buffer;
    - L3721-3723: "tbyb", "not bought";
    - L3730-3736: a partition-table item prints "partition table" unconditionally at
      L3736;
    - L3789-3797: "rollback version" and "rollback rows" are printed only when
      `otp_rows` is non-empty;
    - L4072-4097: `-m`/`-a` walk every block in the first 0x1000 bytes, and basic info
      shows the best block;
    - L5378-5389: `load -x` of a flash image sends `REBOOT2_FLAG_REBOOT_TYPE_FLASH_UPDATE`;
    - L6148-6152: `seal --rollback` defaults to `DEFAULT_BOOT_VERSION0/1` rows;
    - L5474-5486: `otp_calculate_ecc`;
    - L9247: the display flip only when both bits 23:22 are set;
    - L2344-2349: the ROM version byte is read at 0x13;
    - `model/model.h` L329-338: A2 and A4 named.
  - **pico-bootrom-rp2350 `src/main/arm/varm_launch_image.c`, tag `A4` and master,
    byte-identical (`cmp`):**
    - L111-145: `s_varm_crit_buy_update_otp_version` writes the thermometer bit, then
      `ROLLBACK_REQUIRED` unless the image is chained;
    - L416-423: the secure-boot assert, `has_rollback_version` or not
      `ROLLBACK_REQUIRED`;
    - L434-445: the OTP write needs `rollback_version_otp_info.row`, and a TBYB image
      defers it.
  - **pico-bootrom-rp2350 tag `A4` `varm_flash_boot.c`:**
    `version_downgrade_erase_flash_addr` is declared at L236, set only against
    `flash_update_boot_offset` (L240-296) and stored at L327.
  - **pico-bootrom-rp2350 master:** `varm_otp.c` L287-293 (BRP) and L394-397;
    `nsboot/native/usb_device.c` L1116, L1124, L1153 and L1755-1762 (per-bit majority).
  - **pico-sdk master `otp_data.h`:**
    - `BOOT_FLAGS0` 0x048, `ROLLBACK_REQUIRED_BITS` 0x800, "Require binaries to have a
      rollback version. Set automatically ...";
    - `DEFAULT_BOOT_VERSION0` 0x04e and `DEFAULT_BOOT_VERSION1` 0x051;
    - `PAGE0_LOCK0` 0xf80 and `PAGE0_LOCK1`: "Locks are stored with 3-way majority vote
      encoding, so that bits can be set independently", "This OTP location is always
      readable";
    - `LOCK_BL` "Dummy lock bits ... No hardware effect";
    - `LOCK_NS` "READ_WRITE and READ_ONLY are equivalent in hardware";
    - `LOCK_S` 0x1 "can be read by Secure software, but can not be written";
    - R1 and R2 are "Redundant copy of bits 7:0", so `LOCK_S` is copied at 9:8 and
      17:16.
  - **pico-sdk master `picobin.h`:** `IMAGE_TYPE` 0x42, `VERSION` 0x48,
    `PARTITION_TABLE` 0x0a, `2BS_LAST` 0xff, `TBYB_BITS` 0x8000.
  - **TinyGo v0.41.1 `targets/rp2350_embedded_block.s`:** `0xffffded3`, `0x10210142`
    (item 0x42, flags 0x1021, TBYB clear), `0x000001ff` (LAST), link 0, `0xab123579`.
    So there is no partition table or version item.
  - **bg002h/mnemonic-engrave at 3098076, `design/FOLLOWUPS.md` F-707:** it carries the
    partition-table extension and the c0f9379 measurement, as the plan's §4 row and F9a
    say.
  - **bg002h/seedhammer at c0f9379, `flake.nix` L121:**
    `picotool seal --sign --clear --quiet`, so neither `--rollback` nor a partition
    table. This confirms the plan's "the flake's seal call passes no partition table".
    The flake uses `${pkgs.picotool}`, not yet E3a's pin, which is an item of
    `mr-gui-f-refugium-features`.
- **UNVERIFIED:**
  - the RP2350 datasheet (not fetched);
  - the sealed fork image (no picotool run here);
  - retail values of `ROLLBACK_REQUIRED`, the page-0 lock and pages 1 and 2's locks;
  - the `INFO_CRC` byte-address reading.
  The plan marks each *likely*, *inferred*, pending H0 or UNVERIFIED.

## Critical

None.

## Important

None.

## Minor

**R27-M1. Whether the closing code (and the closing values) is shown when the closing
check does not pass can be built two ways.**
- Location: S4 Order, P:2056-2060 ("the closing check always shows A7's closing code,
  over the provisioning number and the CHIPID it read"); S4 Codes, P:2113-2116
  ("Provisioning's closing image check (step 6) also shows the dump hash ..., the
  `KEY_INVALID` value it read and the closing code"); A7, P:1390-1392. Against: S4,
  P:2073-2074 ("A board none of whose C rows applies passes the image check: seeds may
  be typed and the code is shown"); A9, P:1597-1598 ("only a passing closing check makes
  the CHIPID provisioned").
- Problem:
  - The closing code hashes only the number and the CHIPID (08:30Z #1). Both are fixed
    from step 1, so the code says nothing about the check's outcome.
  - If "always" means on every outcome, then a closing check that ends in C2 to C8, or
    in C4, still shows a closing code, and possibly a dump hash.
  - A user who types those values with the code makes A9 record the CHIPID
    provisioned. That is the very mistake the binding is meant to stop (08:05Z #2,
    "guards against mistakes"). A9 cannot tell a passing closing check from a failed
    one.
  - The C4 rule (records nothing, number not consumed, P:1598-1599) also assumes that
    no code is typed.
- Fix:
  - Say that the closing code, the dump hash and the `KEY_INVALID` value are shown only
    when the closing check passes, as the ordinary code is. A failed or C4 closing check
    shows its row and pick and no closing code.
  - Read "always" as "in place of the ordinary code, on a pass".
  - Add an S4 test: a closing check provoked into C5, and one into C4, shows no closing
    code.

**R27-M2. The "no number" closing-code form is used by S4 and A9 but not defined in A7.**
- Location: S4, P:2054-2056 ("the code is then marked 'no number'"); A9, P:1589 ("a
  code marked 'no number' included") and its test, P:1813-1815; row P2, P:2147. A7
  defines only the closing code "over the provisioning number and the CHIPID it read and
  nothing else" (P:1390-1392), and its vectors (P:1478-1484) include no "no number" case.
- Problem:
  - A7 is the one source of codes for the Sitting and the online app.
  - Neither the input encoding of a missing number (a distinct mark, or a zero number)
    nor the displayed mark is defined. Either can be built.
  - With a zero number, a no-number code could collide with a real issued number's
    code.
  - S4's test "run with no number, its code marked 'no number'" has no vector to compare
    against.
- Fix: A7 defines the no-number closing code (for example, a distinct domain or flag
  byte and a visible mark) and states that it can never equal a numbered code. Add A7
  vectors: no-number differs from every numbered code for the same CHIPID, and the mark
  is shown. Add an A9 test that A9 recognises the mark.

**R27-M3. P7's "permanent cause wins" omits the spec's carve-out for an unreadable row
that is not judged under the unknown-id cause.**
- Location:
  - A9, P:1551-1554: "for a permanent cause (a white-label anomaly, an unreadable row,
    the collision guard, `ROLLBACK_REQUIRED` set), which wins when causes of both kinds
    apply";
  - A7, P:1427-1435;
  - S4 row P7's Outcome, P:2152.
  - Spec row P7's Outcome, S:1076: "the refusal is permanent if any permanent cause
    applies (an unreadable row not judged, under the unknown-id cause, does not count as
    permanent [R38-M3])", and S §15 R39-M3.
- Problem: on an unrecorded id, an unreadable row under a per-revision lock is "not
  judged" (P:436-439, P:2031-2033). The plan's cause lists name "an unreadable row" as
  permanent without that exception, so the in-progress P7 rule can be built two ways:
  - as the spec intends: stay in progress, liftable, so a later release judges the row;
  - Retired for good, which is terminal (08:35Z #2), so a board the next release would
    accept is lost.
  The P7 and A9 tests do not cover the case.
- Fix: copy the spec's parenthesis into A7's cause field, A9's in-progress P7 bullet and
  row P7. Add an A9/P7 test: a CHIPID in progress, an unrecorded id, row 0x0c0
  unreadable under a page-3 lock that differs from its retail value. It stays in
  progress with the unknown-id cause shown, and is not Retired.

**R27-M4. The holder's check sheet is printed with the CHIPID and revision id in the
plan, but the spec has the holder write them on blank lines.**
- Location: A11, P:1854-1862: the holder's check sheet "carries the holder's CHIPID and
  revision id with their check characters, the provisioning number ..., and the same
  per-engraver lines, on which the holder writes the dump hash and `KEY_INVALID` value".
  Spec holder bullet, S:404-406: "the holder writes the CHIPID, revision id and the two
  closing values on their own check sheet, whose blank lines come with the guide or kit".
- Problem:
  - The two documents disagree on what is printed and what the holder writes.
  - It matters because the check sheet is the independent copy that C1 and the online
    comparison check against: "the check sheet is then compared with the online app's
    copy" (S §4.4, CHIPID bullet).
  - A sheet printed from the creator's typing compares the app's copy with itself.
  - S4's Codes paragraph (P:2104-2106) also has the user write the CHIPID and id on the
    check sheet at the precheck, before the holder's sheet exists.
- Fix: choose one wording and mirror it:
  - (a) Preferred, the spec's: A11 prints the number with its check characters and
    blank lines for the CHIPID, revision id, dump hash and `KEY_INVALID`. The holder
    copies the CHIPID and id from their own precheck screen and compares them with the
    printed number's CHIPID line, if one is kept.
  - (b) Keep the plan's printed lines, as a spec change.
  Update A11's test.
- Rule flag (soft): (b) changes the spec's holder-sheet wording. 08:35Z holder-flow #1
  rules only where the number goes.

**R27-M5. What a condemned result does to a Retired CHIPID is ambiguous.**
- Location:
  - A9, P:1588-1590: "a closing-check result for a CHIPID in any state but in progress
    is S4 row C3, condemned (iii)";
  - A9, P:1624-1625: "a condemned outcome for any CHIPID is recorded condemned";
  - A9's state list, P:1529: "Retired is terminal for every cause".
  - Spec S:582-583: closing values for a CHIPID "provisioned, retired, condemned or with
    no entry" are row C3.
  - Spec S:523-526: Retired is terminal, "no later release, image check or entry lifts
    it".
- Problem: a Retired CHIPID given a C3 (or any condemned pick) can be built two ways:
  - Retired → condemned (condemning is not "lifting"), with the C3 exposure question;
  - Retired kept, the outcome noted beside it.
  The custody text, the exposure question's window and the A9 tests differ between the
  two. The no-downgrade list (P:1537-1545) covers only "unprovisioned or refused"
  records, so it does not settle this.
- Fix: state the rule. One reading: a condemned outcome on a Retired CHIPID changes it
  to condemned (both terminal, condemned the more severe), and its exposure follows the
  Retired window rules. Add an A9 test.
- **Rule flag:** what "terminal" (08:35Z #2) allows here needs the owner's reading.

**R27-M6. No rule stops A9 issuing a session number (Start or Resume) for a CHIPID that
is condemned or Retired, and issuing one marks the CHIPID as having taken seeds.**
- Location:
  - A9, P:1628-1631: "the CHIPID is marked as having taken seeds as soon as A9 issues a
    session number for it (Start or Resume), before any code or comparison";
  - A9, P:1601-1604 (issue while in progress);
  - spec §8.1, S:2098-2105: step 3 opens when "the engraver's CHIPID and revision id
    are in, from the precheck entry";
  - the 08:35Z fold row (P, PLAN-R26 addendum): "Unprovisioned, or no entry, never
    takes seeds".
- Problem:
  - The step-3 gate checks only that an entry exists, not its state.
  - Take a board Retired by P9 or a permanent P7 with no session number, which carries
    no exposure and no condemned custody (08:10Z #7). A later Start or Resume would mark
    it as having taken seeds.
  - That changes it to the "Retired with seeds" custody: destroy the whole control
    board, and the exposure question (P:1568-1575). No seed was ever typed, since the
    fork demands a passing check's code.
  - The same holds for a condemned CHIPID.
  - The consistency claim behind the 08:35Z custody scoping also relies on a gate that
    is not written down.
- Fix: A9 issues a session number only for a CHIPID in progress or provisioned, and
  refuses Start or Resume for one condemned or Retired, pointing to "ms1 plates wait for
  a newly provisioned SeedHammer". Add an A9 test.

**R27-M7. How the custody exit is "offered" is not defined, and A9's test depends on
something A9 cannot know.**
- Location:
  - A9, P:1564-1567: "the custody exit (a passing image check from a later,
    independently obtained Sitting release ...) is offered only for a CHIPID
    provisioned that has taken seeds";
  - A9 test, P:1805-1807: "the custody exit is offered for a provisioned CHIPID with
    seeds after a passing check from a later release".
  - A10, P:1828-1833: the typed returns carry no Sitting release identity.
  - Spec S:439-445 and S:466-469: the exit is a custody rule in the kit notes, and the
    online app "accepts the passing result only for a CHIPID it holds as provisioned".
- Problem:
  - Nothing typed online tells A9 which release ran the check, so "after a passing
    check from a later release" is not observable.
  - Two builds are possible:
    - (a) the exit is guide and kit-note text shown for the eligible state;
    - (b) an online action after a passing check, gated on a user confirmation.
  - No registry field records that the exit was taken.
- Fix:
  - State that the exit is the custody text (kit notes and the engraver's registry
    view) shown only for provisioned with seeds, and never in the Condemned or Retired
    texts.
  - Optionally add a user-ticked "checked with a later, independently obtained release"
    after a passing check, recorded beside the entry.
  - Rewrite the A9 test to what A9 can observe.

**R27-M8. The start of "since provisioning" is undefined for a board provisioned by a
one-button closing check, so sub-id (i) can miss that session's seeds.**
- Location: A9, P:1644-1654: "(i) every seed since provisioning is exposed by itself
  ... sub-id (i) counts from provisioning ... or at provisioning if there is none"; the
  08:15Z clause applies only to a CHIPID "not yet provisioned". Spec S:1004-1010.
- Problem:
  - In the one-button flow the session number is issued while the CHIPID is in
    progress, before provisioning. The fork then takes that session's seeds after the
    closing check passes offline, often before the closing values are typed online.
  - Once the CHIPID is provisioned, a later (i) condemnation (C5, P4 does not apply)
    counts "every seed since provisioning".
  - If "provisioning" is A9's acceptance time, or sessions issued after it, the
    one-button session falls outside the window. Its seeds would not be marked exposed,
    though (i) is the rogue-key case.
  - The question text's "since provisioning, <date>" (P:1655-1656) has the same
    ambiguity.
- Fix: define provisioning's start for windows as the P1 entry (or the issue of the
  first session number, whichever is earlier), so every session issued for the CHIPID
  counts. Add an A9 test: a one-button-provisioned CHIPID later condemned (i) exposes
  the one-button session's seeds.

**R27-M9. "A later release may know the revision" is suppressed for a Retired CHIPID in
A7, but only A9 can know the CHIPID is Retired, and no test covers it.**
- Location: A7, P:1421-1425: "a later release may know the revision, a line never shown
  when a permanent cause also applies or the CHIPID is Retired"; A7's Done-when,
  P:1476-1477, tests "each cause's guide text" only. Spec P7 user text, S:1076.
- Problem:
  - A7 is shared with the offline Sitting, which makes no registry lookup (P:753), so
    its P7 screen cannot know the CHIPID is Retired.
  - It is unclear whether the line is suppressed online only (A9, from the registry)
    or must never appear offline either. That is two builds.
  - The 08:35Z suppression (P, PLAN-R26 addendum, row 1) has no test.
- Fix: say that the permanent-cause suppression is A7's (offline and online), and the
  Retired suppression is A9's, online. Add tests: A7, a permanent and a liftable cause
  with no "later release" line; A9, a liftable P7 pick for a Retired CHIPID shown
  without it.

**R27-M10. The lost-sheet rule (08:35Z #1) is written and tested only for a CHIPID with
no entry; the usual lost-sheet board is provisioned.**
- Location:
  - S4 Order, P:2054-2056: "or none when the online app shows none (a CHIPID with no
    entry: the code is then marked 'no number' and A9 records C3 (iii)";
  - A9, P:1589-1590: "(a board met complete with no entry, its sheet lost ...)";
  - A9 test, P:1813-1815: "records C3 (iii) for a CHIPID with no entry".
  - 08:35Z #1: "If the check sheet is lost on a complete board, the closing check runs
    with 'no number' marked, and the app records C3 (iii)".
  - Spec S:577-579 lists "provisioned, retired, condemned or with no entry".
- Problem:
  - A user who provisioned the board and then lost the sheet has a provisioned
    CHIPID. That is the main case 07:45Z #4's text addresses.
  - The general state-first rule covers it (P:1588), but the parentheticals narrow the
    description, and no test provokes it.
  - "A Done-when test for every rule" is not met for the provisioned case.
- Fix: widen both parentheticals to "a CHIPID not in progress (provisioned, Retired,
  condemned or with no entry)". Add an A9 test: a provisioned CHIPID with a "no number"
  closing result gives C3 (iii), with C3's lost-sheet text.

## Nit

- **R27-N1.** §0's spec row, P:87, still ends "08:15Z and 08:30Z, with R39, are being
  folded by the spec's own round (PLAN-R26-N1)". The spec folded them at e282f10 and
  08:35Z at 6ea90f0 (its header and §15 R39 addendum). Name the commits.
- **R27-N2.** These fold rows contradict 08:30Z #1 or 08:35Z holder-flow #1, and none is
  marked superseded:
  - R25-I1 / R38-I3 (P:3435): "the closing code carrying the session";
  - R38-I2 (P:3456): "folded into A7's closing code (over the number and the CHIPID,
    and the session when one is open ...)" and "A11 is unchanged: the spec puts no
    number on the check sheet";
  - "Spec R38 fold" (P:3460): the holder's number *pending*.
  Mark each superseded, as PLAN-R26-N8 did.
- **R27-N3.** Row P1's Outcome (P:2146) omits two things the spec's P1 row carries
  (S:1068):
  - "a precheck entry for a Retired CHIPID is refused". Row P9 states it, but for P9
    only;
  - the holder variant ("a holder reports the CHIPID and revision id to the creator,
    who sends the number back").
  Add both, citing A9.
- **R27-N4.** Row C3 (P:2157) omits the spec's text for a re-typed precheck entry
  (S:1072, R39-N3): "the revision id now differs from the one this board's provisioning
  started with". Add it to the Outcome cell and to the A9 test of the re-typed entry.
- **R27-N5.** FOLLOWUPS `mr-gui-f9-no-otp-rollback` (FOLLOWUPS L126-128) still says
  "Whether the current fork image has a partition table is UNVERIFIED". It does not
  carry 08:19Z's result (unsealed images at c0f9379 have none; the sealed image is
  UNVERIFIED). The plan's §4 row (P:778) cites 1ed0eae and ccdf915 but not da2be7e, the
  commit that updated the Companion line with 3098076.
- **R27-N6 (spec side).** S:1055-1057 gives as the reason for the holder's window "the
  creator's app does not know the holder's provisioning date". Since 08:15Z the app
  records the holder's closing report, so it does know. The rule (window from plan
  issue) is unchanged; drop or reword the reason.
- **R27-N7 (spec side).** S:1008, "starts at that session number's issue", against
  P:1652, "the issue of its first session number". A Resume while in progress issues a
  further number, and the plan's "first" is the widest window. Align the spec on
  "first".

## Flagged as possibly changing a rule's meaning

- **R27-M5:** whether a condemned result (C3 or any condemned pick) on a Retired CHIPID
  changes it to condemned, or leaves it Retired. This turns on what 08:35Z #2's
  "terminal" allows.
- **R27-M4**, option (b) only: printing the holder's CHIPID and revision id on their
  check sheet changes the spec's "the holder writes ... whose blank lines come with the
  guide or kit". Option (a) needs no ruling.

The other findings close gaps or ambiguities within the existing rulings and need no
ruling. R27-M1 follows the image check's own "the code is shown" on a pass. R27-M6 and
R27-M8 follow 07:10Z #2 and 08:15Z #3.

## Spec-side asks (mirror)

- S:404-406: the holder's sheet, printed against blank lines (R27-M4).
- S:523-526 and S:582-583: a condemned result on a Retired CHIPID (R27-M5).
- §8.1 step 3: the session-number gate for a condemned or Retired engraver (R27-M6).
- S:1004-1010: provisioning's start for windows in the one-button flow (R27-M8).
- S:1055-1057 and S:1008 (R27-N6, R27-N7).

## Known open points (not counted)

- The page-0 write lock (*likely* clear at retail; the 07:45Z fallback), the 0x040404
  inference, `INFO_CRC`'s byte addresses, H0's exact per-chip list, retail
  `ROLLBACK_REQUIRED`, and the sealed image's partition table. They are marked *likely*,
  pending H0 or UNVERIFIED, and the text around each is consistent.

## Notes (no finding)

- The PLAN-R26 fold rows match the body for I1 to I3, M1 to M10 and N1 to N9, except
  N1's §0 text (R27-N1).
- 08:15Z, 08:30Z (items 1 to 6) and 08:35Z (both messages) are folded with no
  contradiction found beyond the items above.
- The custody exit is kept, not deleted, which is consistent with 08:35Z's instruction:
  it still applies to provisioned with seeds.

Tally: 0C/0I/10M/7N
