# PLAN-R26: full adversarial review of plan draft 8 at 50d2acc (R25, 07:50Z, 08:05Z and 08:10Z folds)

Scope: the whole of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 50d2acc, branch
`claude/project-thread-rcj081`. I checked it against:
- the UI spec (S) at the same commit, especially §4.4: the holder bullet, the registry,
  steps 1 to 6, "Its code", the exposure rules and the "Engraver outcomes" table;
- `PLAN-R25.md`;
- `design/FOLLOWUPS.md`;
- the verbatim rulings 07:25Z, 07:40Z, 07:45Z, 07:50Z, 08:05Z and 08:10Z, and 08:15Z,
  which arrived during the review. The coordinator said 08:15Z is decided and that I
  should report where the plan does not yet state it.

This review was read-only apart from this report. Nothing was committed. Line numbers
are P's and S's at 50d2acc.

**Id note.** This plan's fold tables already cite the UI fold check's "R26-I1",
"R26-M1" and so on (P:2937-2954). Cite this report's findings as PLAN-R26-* to avoid a
clash (see R26-N9).

## What I verified

- **Vectors.** I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py` (exit
  0). It left no `__pycache__`.
  - Every id and status quoted in §3b and A7 matches the script:
    - V1 0833bcf14fbd482b, V2 = V1, V3 64e8fb37bd09e010, V4 9d6de337405f3e88,
      V5 9f13b9da98d8e446, V6 f2a45ae169f0974e, V7 0aa2af0722fa921e,
      V8 26edf673bf5aa735;
    - V9 c468289a5dffe292 refused, V10 23459dabfb87eab9, V11 fd2cc672988dae21 refused,
      V12 ac2cf5a05f7ae582 refused, V13 5eacffe70c88760e refused;
    - V18 and V22 refused with no id; V19, V20, V23, V25 and V26 unreadable with no id;
    - V21 16ef455f84786156; V24 refused with id 0833bcf14fbd482b;
    - V27 0833bcf14fbd482b (V1's id);
    - D1 baefe977b39639d0, D2 999ad18a1ce00898, D3 d613a8db26c860c3 (outside §3b's set:
      True), D4 37470a520caaea7c, D5 None.
  - V1's preimage (866 bytes) and V3's (967 bytes), as printed in P:535-601, are
    byte-identical to the script's output. Their SHA-256 prefixes are the ids.
  - Masks: the script's `MASK` gives `CRIT1` 0xfffffe, `BOOT_FLAGS0` 0xff97ff (bits 11,
    13 and 14 cleared) and `BOOT_FLAGS1` 0xfff0f0, as §3b item 4 says. 0xff9fff with
    bit 11 cleared is 0xff97ff. Only V27 sets bit 11.
  - 3877 rows outside §3b's set for V1 and 3857 for V3.
- **§6.** I parsed the table.
  - 60 phases.
  - Every dependency is a phase or one of four external gates: Brian, §9 item 4, §9
    item 5 and the mr1 spec change.
  - A DFS finds no cycle, and every phase is upstream of R4.
  - The body Depends lines of F9a, H0, S4, S5, S6, S7, S7b, A9, A10, U0, U2, U5, R1, R3
    and R4 agree with §6 (R3 and R4 add "Brian" in §6 only, by §6's rule). See R26-M1
    for an edge the H0 text implies but §6 lacks.
- **S4 against S §4.4.** I compared rows P1 to P9 and C1 to C12 cell by cell:
  conditions, outcomes, sub-ids, exposure, texts, and the "in progress", "provisioned",
  "Retired" and "condemned" states.
  - The plan's "By sub-id" exposure cells are its stated convention for S's per-sub-id
    text.
  - The rows agree except for the items below: R26-M2, M3, M6, M7, N4.
  - The severity order is the same in both documents: C10, C1, C12; then C2 to C9 by
    (i) > (ii) > (iii) > Retired (C11, decided before C2) > C4; C7 and C9 decide only
    when no condemning row applies, and before C4; when both apply, both are shown.
- **Registry transitions.** I walked every state and transition:
  - none → in progress (P1 entry);
  - in progress → provisioned (closing check accepted);
  - in progress → condemned (P4 at a re-read, P5, a failed closing check, the C3
    re-typed id);
  - in progress → Retired (P9; permanent P7; C11 with seeds);
  - in progress stays in progress (liftable P7, C4 closing check, C12);
  - none or unprovisioned → unprovisioned (P7);
  - provisioned → condemned or Retired (C11).
  Gaps: R26-M4 and R26-M10.
- **Provisioning number and closing code.** Checked in A7, A9, A10, S4's Order, Codes,
  P1 and P2 cells, and the Done-when tests. Gaps: R26-I3 and R26-M9; holder side R26-I1
  and R26-I2.
- **Cross-references.**
  - §9 items 1 to 16 exist, and every "§9 item N" cited resolves.
  - Every row id P1 to P9 and C1 to C12 cited exists. Every V and D cited exists; V14
    to V17 are cited only as retired.
  - FOLLOWUPS `mr-gui-f9-no-otp-rollback` exists. It was added at 05cc6f4, its
    Companion line at ccdf915, and its partition-table and power-on text at 1ed0eae, as
    the §4 row says.
- **External facts.** All were fetched this round from raw.githubusercontent.com.
  - **picotool 2.3.1 `main.cpp`:**
    - L1410-1437: `otp dump`, `--output` "Output BIN file", "Dump entire OTP";
    - L3721-3723: "tbyb: not bought";
    - L3730-3736: a partition-table block prints "partition table";
    - L3789-3797: "rollback version" and "rollback rows" are printed only when the
      version item lists OTP rows;
    - L4072-4097: `-m`/`-a` walk every block; basic `info` shows only the best block;
    - L5378-5389: `load -x` of a flash image sends `REBOOT2_FLAG_REBOOT_TYPE_FLASH_UPDATE`;
    - L6148-6152: `seal --rollback` defaults its rows to `DEFAULT_BOOT_VERSION0/1`;
    - L9410-9416: with `--output`, the BIN is written.
    All as P cites them.
  - **pico-sdk master `otp_data.h`:**
    - `BOOT_FLAGS0` 0x048 (R1 0x049, R2 0x04a): `ROLLBACK_REQUIRED` bit 11 (mask
      0x800), "Require binaries to have a rollback version. Set automatically ...";
      `DISABLE_OTP_BOOT` bit 13; `ENABLE_OTP_BOOT` bit 14; bits 1 to 10, 12 and 15 to
      21 as §3b's table names them.
    - `BOOT_FLAGS1`: `KEY_VALID` 3:0, `KEY_INVALID` 11:8, `DOUBLE_TAP_DELAY` 18:16,
      `DOUBLE_TAP` 19.
    - `CRIT1`: bits 0 to 6 as the table names them.
    - `DEFAULT_BOOT_VERSION0` 0x04e to 0x050 and `DEFAULT_BOOT_VERSION1` 0x051 to
      0x053.
    - `FLASH_DEVINFO` 0x054, `USB_BOOT_FLAGS` 0x059, `USB_WHITE_LABEL_ADDR` 0x05c.
    - `PAGE0_LOCK0` 0xf80, `PAGE0_LOCK1` 0xf81: `LOCK_S` 1:0 (0 read-write, 1
      read-only, 2 reserved, 3 inaccessible), `LOCK_NS` 3:2, `LOCK_BL` 5:4, R1 15:8,
      R2 23:16; "READ_WRITE and READ_ONLY are equivalent in hardware" (`LOCK_NS`).
    - `ROSC_CALIB` 0x010, `LPOSC_CALIB` 0x011, `NUM_GPIOS` 0x018, `INFO_CRC0` and
      `INFO_CRC1` 0x036 and 0x037.
  - **pico-bootrom-rp2350 `src/main/arm/varm_launch_image.c`, tag `A4` and master,
    byte-identical (`cmp`):**
    - L416-425: under secure boot with `ROLLBACK_REQUIRED` set, a hardened assert
      requires a non-zero `rollback_version`;
    - L434-445: the OTP write needs `rollback_version_otp_info.row`, and a TBYB image
      defers it;
    - L113-145: the buy writes the thermometer bit, then `ROLLBACK_REQUIRED`, except
      for a chained image.
  - **pico-bootrom-rp2350 tag `A4` `varm_flash_boot.c`:** L236-327 sets
    `version_downgrade_erase_flash_addr` only when the flash-update boot offset matches
    a slot, as P cites.
- **UNVERIFIED:**
  - the RP2350 datasheet (not fetched);
  - whether any retail SeedHammer has `ROLLBACK_REQUIRED` or rollback rows set;
  - whether the fork image carries a partition table (`bg002h/seedhammer` was not
    read);
  - the retail `LOCK1` value.
  The plan marks each of these *likely*, *inferred*, pending H0 or UNVERIFIED.

## Critical

None.

## Important

**R26-I1. The holder's provisioning number reaches the holder "with the holder's plan",
which is after the step 1 that needs it. 08:15Z item 1 sends it with the guide or kit
before step 1, and issues the plan only after the closing report.**

- Location:
  - A9 holder gates, P:1612-1615: "the provisioning number a holder's own provisioning
    needs at step 1 is issued by the creator's online app, which holds the holder's
    precheck entry, and goes to the holder with the holder's plan";
  - A9 test, P:1699-1702: "... is delivered with that holder's plan";
  - header P:56-57 and fold row P:3328 ("which goes to the holder with the holder's
    plan").
  - Spec mirror: S:394-397. S:398-400 gives the holder's guide order: "provision,
    report the CHIPID, revision id, `KEY_INVALID` value and dump hash, receive the
    printed plan".
- Problem:
  - The text contradicts itself. The number is needed at step 1, before any write
    (S4 Order, P:1866-1873). The guide order puts the plan after provisioning, and the
    plan is "issued" only after the report is "checked" (P:1610-1611). So a holder
    following the plan never has the number at step 1.
  - It also contradicts 08:15Z item 1. The order there is:
    1. the holder reports the precheck CHIPID and revision id;
    2. the creator types them, and the app returns the number;
    3. the number goes back with the guide or kit, before step 1;
    4. the holder provisions, then reports the closing values and the closing code;
    5. only then is the plan issued.
  - The plan has a single holder report, carrying the id and both closing lines. The
    ruling has two typed transfers: the precheck entry, then the closing report.
  - How the number travels "with the guide or kit" is not stated: printed by A11, or
    told. A10 forbids it on the plan stick. The R38-I2 fold row says "A11 is
    unchanged".
- Fix:
  - Restate A9's holder gates in 08:15Z's order: the precheck entry is typed by the
    creator and returns the number; the number goes to the holder with the guide or
    kit before step 1; the closing report comes next; the plan is issued only after
    the closing report is accepted; the seeds-taken mark stays at plan issue
    (07:40Z #2, as 08:15Z keeps it).
  - Say how the number travels. If it is printed on the holder's kit or guide page,
    A11 needs that line and a test.
  - Replace the A9 test "delivered with that holder's plan" with "delivered before step
    1, before the plan".
  - Mirror the change into S:394-400 as a spec ask.

**R26-I2. The holder's closing code is never checked against the number. A9 still treats
the holder's report as exempt from the closing-check rules, and defines no state for a
holder's CHIPID between its precheck entry and the report. 08:15Z item 2 rules that the
app checks the holder's closing code against the number, and refuses a mismatch to be
typed again.**

- Location:
  - P:1540-1546: "a holder's report, once verified, is held as provisioned,
    holder-owned ...; a holder's report is exempt";
  - P:1606-1611: the report's lines are the CHIPID, the revision id, `KEY_INVALID` and
    the dump hash, with no code;
  - A7, P:1349-1357: the holder code form is "holder id and seat number, no session
    number", and the closing code is defined only over the number, the CHIPID and an
    optional session;
  - A9 tests P:1672-1673 ("a verified holder's report is held as provisioned and its
    result accepted").
  - Spec mirror: C3's cell, S:968 ("a holder's verified report is not a closing check
    here"), and S:516-518.
- Problem: the following can each be built two ways.
  1. Whether the holder's report carries a closing code, and whether A9 checks it
     against the number it issued. The plan says no, against 08:15Z item 2.
  2. Whether a holder's CHIPID is "provisioning in progress" from the creator's typing
     of the precheck entry. If so, the no-downgrade list, the in-progress P7 rule and
     "closing values accepted once" apply to it. If not, it moves straight from no
     entry to provisioned.
  3. What the holder's closing code hashes. Under 08:15Z the holder has no plan at the
     closing check, so the plan's holder form (holder id and seat number) cannot be
     the input. Neither A7's vectors nor F2's "holder variants" define a holder
     closing code.
- Fix:
  - A9: the creator's typing of the holder's precheck entry records the CHIPID as
    provisioning in progress, holder-owned, and returns the number. The holder's
    closing report (closing values plus closing code) is accepted once, only while in
    progress and only with a code carrying that number; a mismatch is refused and
    typed again, never C3 (08:15Z item 2; 08:10Z reading 5).
  - Drop or narrow "a holder's report is exempt" to what still holds.
  - A7: define the holder closing code as the number plus the CHIPID, with no plan
    fields, and add vectors.
  - A9 tests: a holder's closing code with a matching number is accepted; with another
    number it is refused and typed again.
  - Spec ask: C3's cell and the registry's "exempt" sentence.

**R26-I3. In the one-button flow the closing check's single code includes the
provisioning number, but the fork recomputes the session code from its own CHIPID and
the plan typed on it. The fork is never given the number, so it cannot recompute or
accept that code.**

- Location:
  - A7 P:1352-1357: the closing code is "computed over the provisioning number and the
    CHIPID it read, and, when step 3 opened a seed session before the check, that
    session's plan id and number too";
  - S4 P:1928-1930, the same;
  - A9 P:1529-1533: "accepts that session's code only together with the closing values,
    the closing code carrying the session's plan id and number";
  - F2 P:1144-1147: plan entry is "plan id as 4 words, session number, seed count,
    letters in use", with no provisioning number. Its Done-when is "A7's code vectors,
    holder variants included".
  - Spec: S:780-782 ("its one code serves the seed session too, so one button entry
    does both") and S:858-864 ("The fork demands that code at plan entry ...,
    recomputing it from its own CHIPID and the plan typed on it").
- Problem:
  - The one code must be typed on the fork, which recomputes it before taking a seed
    word.
  - It hashes a number the fork never receives. A10 forbids the number on the plan
    stick, and F2 has no field for it.
  - So either the fork refuses every one-button session, or the implementer silently
    picks one of two designs: (a) the fork's plan entry takes the number, or (b) the
    closing check shows two codes.
  - No A7 vector covers the fork side, and no F2 test covers it.
- Fix, either:
  - (a) Preferred. F2's plan entry takes the provisioning number when the session is a
    one-button session, and recomputes the closing code. Add A7 vectors "fork side,
    one-button session" and an F2 test.
  - (b) The closing check shows two codes, the closing code and the session's ordinary
    code.
  Mirror the choice in S:780-782 and S:858-864.
- **Rule flag:** (b) changes the spec's "its one code serves the seed session too, so
  one button entry does both" and 08:05Z item 2's single folded code. It needs an owner
  ruling. (a) does not.

## Minor

**R26-M1. H0's Done-when makes F9a wait on H0's `ROLLBACK_REQUIRED` reading, but F9a's
Depends and §6 have no H0 edge.**
- Location: H0 P:898-900 ("07:40Z item 1 ... is reconsidered by the owner before S4 and
  F9a ship, and S4 and F9a wait"); F9a Depends P:1170-1171; §6 F9a row.
- Problem: S4 already depends on H0. F9a does not, so the critical-path table lets F9a
  sign before H0 reads retail units.
- Fix: add "H0 (the `ROLLBACK_REQUIRED` reading only)" to F9a's Depends and §6. I
  checked that this adds no cycle: H0's upstream is M-1, A3a, E3a, S1 and §9 item 5,
  none of them downstream of F9a.

**R26-M2. The general exposure-window rule still starts "at provisioning if there is
none". 08:15Z item 3 and 08:05Z item 3 start it at the session number's issue for a
board that has a session but has never passed a check or finished provisioning.**
- Location:
  - A9 P:1569-1574: "every other window starts at the last check ... or at provisioning
    if there is none"; the question names "since provisioning, <date>";
  - C11's exposure cell P:2030 ("counted from its last passing check");
  - P5's "By sub-id" ((ii): "since the last passing image check");
  - spec S:896-898 and S:936.
- Problem:
  - P:1499 and P:1534 do count from the session's issue, but only for a permanent P7
    and a failed closing check.
  - Other cases on an in-progress CHIPID with a session issued (the one-button flow)
    have no passing check and no provisioning date:
    - C11 at the closing check;
    - P5 at step 2 or 4 after step 3 opened;
    - C2, C3, C5, C6 or C8 at the closing check.
  - For these, the general rule and the question's "since provisioning, <date>" text
    are undefined.
- Fix: one sentence in A9's exposure bullet: for a CHIPID with no passing check that is
  not yet provisioned, every window, (i)'s included, starts at the issue of its first
  session number, and the question names that session (08:15Z item 3; 08:05Z item 3).
  Cite 08:15Z item 3 at P:1499. Add a test for C11 at a one-button closing check. Spec
  ask for S:896-898.

**R26-M3. P9 after a session issue carries no exposure question, where P7 in the same
situation does (08:10Z item 7).**
- Location: row P9's exposure cell, P:2019 ("None"; S:965 "None (no seeds)"); A9
  P:1502-1507 (P9 or P7 with seeds: custody and disposal only); P7 cell P:2017 and A9
  P:1495-1501 (exposure question when a session was issued).
- Problem:
  - In the one-button flow a session can be issued before step 3's key burn, and P9
    can follow at step 3, 4 or 5.
  - Both boards are marked as having taken seeds, both get the condemned custody, and
    neither ever passed a check.
  - Only P7 asks the exposure question. "None (no seeds)" contradicts the registry's
    "has taken seeds" mark.
- Fix: either P9's exposure cell matches P7's (the exposure question, counted from the
  session's issue, when one was issued), or the cell states "None, even with a session
  issued" and gives the reason (no seed is taken before a passing check). Add an A9
  test.
- **Rule flag:** 08:10Z item 7 rules only P7. Extending it to P9, or excluding P9
  explicitly, needs the owner.

**R26-M4. The cause of a P7 retirement is named three ways.**
- Location:
  - A9's state list, P:1469-1475: Retired causes are "provisioning" (P9) and "BOOTSEL"
    (C11) only;
  - A9 P:1493: "recorded Retired by P7 (the spec's 'retired by P7' text, P7's text plus
    P9's sentence)";
  - fold row R25-M3, P:3307: "Retired, cause "provisioning", no exposure";
  - S:986-987 records Retired "with its row, P7, P9 or C11".
- Problem: the cause field drives the Retired text, which differs for P7 (P7's text plus
  P9's sentence) and for P9. An implementer reading the state list or the fold row gives
  a P7 retirement cause "provisioning" and P9's text.
- Fix: add a third cause, "P7" ("revision"), to A9's state list with its text. Mark the
  R25-M3 fold row as superseded by 08:10Z item 7.

**R26-M5. No precedence among P7's causes when several apply.**
- Location: P7's cell P:2017; A7 P:1375-1386; A9 P:1486-1501. S's P7 cell is the same.
- Problem:
  - P7 shows one cause, but a board can match several. The likeliest pair is a
    white-label anomaly together with an id that has no record; another is
    `ROLLBACK_REQUIRED` set on a board with an unrecorded id.
  - The cause decides whether the refusal is permanent, which guide text is shown, and,
    on a CHIPID in progress, whether the board stays in progress or is Retired.
- Fix: state that when several causes apply, a permanent cause wins and is the one
  shown and recorded, listing the others if wanted. Add a test (V9's shape on an
  unrecorded id).
- Rule flag: probably not, since a permanent cause is permanent either way. Confirm with
  the owner if any other order is intended.

**R26-M6. S4's C3 row omits two clauses of the spec's C3 cell.**
- Location: P:2022 compared with S:968.
- Problem: the S4 table claims each rule is "stated here once". The spec's C3 also has:
  - "a precheck entry typed again for a CHIPID in progress with a revision id that
    differs from the entry's" (08:10Z item 8);
  - "a closing code that does not match the provisioning number is not C3: it is
    refused and typed again" (08:10Z reading 5);
  - the holder exclusion, which R26-I2 changes.
  A9 carries the first two, but the S4 row, which A7's menu and S4's tests mirror, does
  not.
- Fix: add both clauses to C3's condition cell, and a C3 Done-when entry citing A9's
  tests.

**R26-M7. No Done-when test for `ROLLBACK_REQUIRED` set at the image check (C8).**
- Location: row C8, P:2027. The condition includes `ROLLBACK_REQUIRED` (08:05Z item 1;
  08:10Z reading 3); the Done-when lists a fixed and a revision row changed, a
  `KEY_INVALID` difference, unreadable lock rows, row 0x0c0 and `FLASH_DEVINFO`.
- Fix: add "`ROLLBACK_REQUIRED` set in one copy, and in all three, on a provisioned
  mimic: C8, (iii)".

**R26-M8. V27's claimed S4 outcome contradicts §3b's own fixture note.**
- Location: V27, P:653-656 ("S4's precheck refuses it (P7, permanent) on the fixed bits,
  before the id is used"); P7's Done-when, P:2017 ("`ROLLBACK_REQUIRED` set in one copy
  and in all three (V27's rows) refused before any write").
- Contradicted by P:434-438: the vectors' page 0 lock of 0 "has the write lock clear,
  which S4's precheck finds first as a fixed-bit fault (P6), so the vectors test the id
  function alone".
- Problem: the order is P4, P6, P7, so V27 as written (V1 plus bit 11) is P6 at S4. A
  test author who injects "V27's rows" literally gets P6 and either fails or "fixes" the
  order.
- Fix: in V27, say "on a board whose other fixed bits are retail (page 0's write lock
  set), S4's precheck refuses it (P7)". In P7's Done-when, say "bit 11 set on an
  otherwise retail mimic".

**R26-M9. A complete board met with an empty sheet and no entry in progress (a lost
sheet) has no number for its closing check, and the order of A9's two closing checks is
unstated.**
- Location:
  - S4 P:1924-1928 ("typing the provisioning number again as the online app shows it");
  - P2's cell P:2012;
  - A9 P:1517-1524, which says two things: values with a code carrying another number,
    or none, "are refused, record nothing and are typed again, never C3"; and "a
    closing-check result for a CHIPID in any other state is S4 row C3".
- Problem:
  - Offline: the online app shows a number only for a CHIPID in progress, so this user
    has none to type. The documents do not say whether the Sitting runs the closing
    check without a number (a code with a "no number" mark) or refuses it, which leaves
    the user stuck.
  - Online: a CHIPID not in progress has no number, so every code "carries another
    number, or none". Checking the number first gives "refused, typed again" forever.
    Checking the state first gives C3, which 07:40Z item 4 and 07:45Z item 4 (C3's
    lost-sheet text) require.
- Fix:
  - A9 checks the state first: a closing-check result for a CHIPID not in progress is
    C3, whatever its code. The number is checked only for a CHIPID in progress.
  - S4: on a P2 board, the closing check runs without a number when none is typed,
    showing a code that marks "no number", which A9 records as C3 unless the CHIPID is
    in progress.
  - Add tests. Spec ask for step 6.

**R26-M10. A P1 entry typed for a CHIPID Retired by P9 is neither accepted nor refused
by any rule.**
- Location: A9's no-downgrade list, P:1479-1485, which bans only unprovisioned or
  refused records; A9 P:1510-1513; row P9 P:2019.
- Problem:
  - A P9 board often still holds a prefix (for example slot 1's key and valid bit after
    an install whose PD boot keeps failing), so re-running provisioning on it gives P1.
  - The P1 entry is neither unprovisioned nor refused, so nothing stops A9 moving the
    board from Retired to in progress and issuing a number.
  - C11's Retired is "final". P9's text says "cannot be used in Refugium" but is not
    stated as terminal.
- Fix: state that Retired (every cause) is terminal for A9. A P1 entry for a Retired
  CHIPID is rejected with the Retired text. Add a test.
- **Rule flag:** whether a P9 retirement is terminal is not ruled. The "does nothing in
  Refugium" wording of 07:40Z item 7 suggests it is, but confirm with the owner.

## Nit

- **R26-N1.** §0's spec row (P:73) still says "07:50Z and 08:05Z, with R38, are being
  folded by the spec's own round, and 08:10Z with them". The spec folded them at
  60e250a and 50d2acc. The R25-N1 fold row (P:3317) claims §0 was brought up to date.
- **R26-N2.** Risk 9 (P:2420-2421) says "a non-erased row outside §3b's set whose value
  differs from the record". Since 08:05Z item 4, an erased row where the record holds a
  value is refused too. Drop "non-erased".
- **R26-N3.** §9 item 16 (P:2505-2506) calls anti-rollback "a rule change to P4, C3, C5
  and the dump hash". It now also changes P7 and C8, the `ROLLBACK_REQUIRED` causes.
- **R26-N4.** C7's condition (P:2026) says booting a rollback-version official release
  "writes OTP, which C3 and C5 then find". The spec (S:972) adds C8 through
  `ROLLBACK_REQUIRED`. Align.
- **R26-N5.** A9 P:1533, "step 4 opens only once they are accepted", sits inside the
  provisioning bullet, where "step 4" reads as provisioning's install step. Say "Create
  step 4 (mint)".
- **R26-N6.** A9 P:1540-1541, "a later P5 or P9 changes a CHIPID's state", is attached
  to a verified holder's report. P5 and P9 arise only during provisioning, before any
  report. The spec says "a P5 or P9 during provisioning changes the in-progress
  state". Separately, A9 P:1466-1467 says the CHIPID-only form records P7 "recorded
  unprovisioned", which lacks the in-progress exception two bullets later.
- **R26-N7.** P:1499 cites 08:05Z item 3 for the window of a P7 retirement after a
  session issue. 08:15Z item 3 is the ruling for exactly that case; cite it.
- **R26-N8.** The fold rows R23-M6 (P:3215, "provisioned when typed from a passing
  precheck (P1)") and R25-M3 (P:3307, cause "provisioning", no exposure) are superseded,
  by R24-M4/07:40Z and by 08:10Z item 7. Mark them superseded so a reader of §10 does
  not build from them.
- **R26-N9.** This plan already uses "R26-*" for the UI fold check R26 (P:2937-2954).
  Cite this round's findings as PLAN-R26-*.

## Flagged as needing an owner ruling (would change a rule's meaning)

- **R26-I3**, option (b) only: two codes at the closing check replace the spec's "one
  code serves the seed session too" and 08:05Z item 2's single folded code. Option (a)
  needs no ruling.
- **R26-M3:** whether a P9 retirement after a session issue asks the exposure question,
  as 08:10Z item 7 rules for P7, or explicitly does not.
- **R26-M10:** whether Retired by P9 is terminal, so that A9 rejects a later P1 entry.
- **R26-M5** (soft): precedence among P7's causes. Permanent-first seems implied, but
  confirm.

R26-I1 and R26-I2 are now decided by 08:15Z. They need folding, not a ruling.

## Spec-side asks (mirror)

- S:394-400: the holder's number delivery and guide order (R26-I1).
- S:968 and S:516-518: the holder exemption and the closing code (R26-I2).
- S:780-782 and S:858-864: the fork side of the one-button code (R26-I3).
- S:896-898 and S:936: the window start for a board with a session but no passing check
  (R26-M2).
- S:965: P9's exposure cell (R26-M3).
- P7's cause precedence (R26-M5).
- Step 6, lost-sheet closing check (R26-M9).

## Known open points (not counted)

- The page-0 write lock (*likely* clear at retail; the fallback per 07:45Z item 2), the
  0x040404 inference, `INFO_CRC`'s byte-address reading, H0's exact per-chip list, and
  the partition-table point (UNVERIFIED; H0 or F9 confirms). The text around each is
  consistent.
- The holder-flow ordering, the holder closing-code check and the window start were
  pending at the brief, and 08:15Z has now ruled them. They are counted above (R26-I1,
  R26-I2, R26-M2) because the plan does not yet state them, as the coordinator asked.

## Notes (no finding)

- The R25 fold rows match the body for R25-I1, I2, M1 to M10 and N1 to N9 (except
  R26-N1's §0 point). R38-I2 and M9 are present in A7, A9, A10 and S4.
- 08:10Z items 1 to 8 are folded, apart from the holder delivery that 08:15Z replaced
  (R26-I1).
- 07:25Z, 07:40Z, 07:45Z, 07:50Z and 08:05Z: no contradiction found beyond the items
  above.

Tally: 0C/3I/10M/9N
