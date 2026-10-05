# UI spec review R40 (full adversarial review of DRAFT 22 at 6ea90f0)

Scope: the whole of `design/SPEC_ui_refugium_wallet.md` (S) at 6ea90f0 (branch
claude/project-thread-rcj081), focused on §4.4: provisioning, the registry, the expected
OTP state, and the "Engraver outcomes" table P1 to P9 and C1 to C12.

Checked against:
- the build plan `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 6ea90f0, in the
  sections S cites: §3b (the bit table, "The full dump", "Page 0's per-chip rows",
  "Every other row outside §3b's set", "The dump hash"), H0, F2, F9a/F9b, A7, A9, A10,
  A11 and S4 (Order, Resume, Accepted key, Codes and records, the outcome table, the
  Done-when);
- `UI-R39-review.md`, the previous round, and §15's R39 table and its 08:35Z addendum;
- the UI brainstorm rulings 2026-10-05 07:25Z, 07:40Z, 07:45Z, 07:50Z, 08:05Z, 08:10Z
  (with its update), 08:15Z, 08:30Z and 08:35Z, and the fork thread's 08:19Z report
  (`fork-f707-0819.md`, relayed data, not a ruling), all verbatim in the scratchpad.

This review is read-only apart from this report. Nothing is committed.

Rulings cited as "UI brainstorm ruling 2026-10-05 HH:MMZ" are treated as decided and are
not re-litigated. Items marked *pending H0*, *likely*, *default* or UNVERIFIED are known
and are not counted. Fold-table rows marked superseded or "kept as history" are not
counted.

## Counts

**0 Critical / 0 Important / 7 Minor / 7 Nit.**

Findings that would change a rule's meaning, or need an owner reading, are marked
**RULE** below:
- **R40-M7, alternative fix only.** The wording fix proposed first changes no rule. The
  alternative, letting the online app give back the registered closing values for a
  provisioned CHIPID whose sheet was lost, would narrow 08:35Z item 1 and needs Brian.
- **R40-M3, reading only.** "From the session number's issue" (08:15Z item 3) must say
  which number when several were issued. Taking the first issued number is the
  conservative reading, and P already uses it. It changes no rule, but it is a reading of
  a ruling, so it is flagged for confirmation.

No other finding changes a rule.

## External facts checked

Each of the following was fetched this round from raw.githubusercontent.com.

**TinyGo, tag `v0.41.1`, `targets/rp2350_embedded_block.s`:**
- The block is `0xffffded3`, `0x10210142`, `0x000001ff`, `0x00000000`, `0xab123579`.
- That is one item of type `0x42` (size 1, flags `0x1021`), then `0xff` (LAST, size 1),
  the link word and the end marker.
- This confirms S:653-661 ("exactly one picobin block, with only an `IMAGE_TYPE` item and
  the last item") and the fork report's "IMAGE_DEF and LAST".

**pico-sdk master, `src/common/boot_picobin_headers/include/boot/picobin.h`:**
- `PICOBIN_BLOCK_ITEM_1BS_IMAGE_TYPE` is 0x42, `PICOBIN_BLOCK_ITEM_1BS_VERSION` 0x48 and
  `PICOBIN_BLOCK_ITEM_PARTITION_TABLE` 0x0a.
- `PICOBIN_IMAGE_TYPE_EXE_TBYB_BITS` is 0x8000.
- So the flags `0x1021` (EXE, security S, Arm, RP2350) leave TBYB clear. This confirms
  S:658-661.

**pico-sdk master, `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h`:**
- **Row addresses.**
  - `CHIPID0` to `CHIPID3` are 0x000 to 0x003, and `RANDID0` to `RANDID7` are 0x004 to
    0x00b.
  - `ROSC_CALIB` is 0x010, `LPOSC_CALIB` 0x011, `NUM_GPIOS` 0x018, and `INFO_CRC0` and
    `INFO_CRC1` 0x036 and 0x037. This confirms S:611-615.
  - `DEFAULT_BOOT_VERSION0` and its copies are 0x04e to 0x050, and
    `DEFAULT_BOOT_VERSION1` is 0x051 to 0x053. This confirms S:670.
  - `PAGE0_LOCK0` is 0xf80, `PAGE0_LOCK1` 0xf81 and `PAGE63_LOCK1` 0xfff. This confirms
    4096 rows (S:633-634).
- **`BOOT_FLAGS0_ROLLBACK_REQUIRED`.** It is bit 11 (0x800): "Require binaries to have a
  rollback version. Set automatically the first time a binary with a rollback version is
  booted". This confirms S:651-653 and S:693.
- **Page 0's lock fields.**
  - `PAGE0_LOCK1.LOCK_S` is bits 1:0, and its value 0x1 reads "Page can be read by Secure
    software, but can not be written".
  - `LOCK_BL` is bits 5:4: "Dummy lock bits reserved for bootloaders ... No hardware
    effect".
  - The lock row's description reads "Locks are stored with 3-way majority vote encoding,
    so that bits can be set independently. This OTP location is always readable".
  - These confirm S:617-624.

**pico-bootrom-rp2350, tag `A4`, `src/main/arm/varm_launch_image.c` L415-446:**
- The launch asserts `has_rollback_version` OR NOT(secure AND `ROLLBACK_REQUIRED`). So
  once the bit is set, an image with no rollback version is refused under secure boot.
- The OTP version update runs only when `always->secure` is set, a rollback row is listed
  and the image is not TBYB-flagged.
- These confirm S:644-646 and S:694-696.

**picotool 2.3.1, `main.cpp`:**
- L3721-3723 print "tbyb: not bought" for a TBYB image.
- L3730-3736 print a "partition table" line for a partition-table block.
- L3789-3797 print "rollback version" and "rollback rows" only when the version item
  lists OTP rows.
- L5378-5389: `load -x` of a flash image sends `REBOOT2_FLAG_REBOOT_TYPE_FLASH_UPDATE`.
- These confirm S:649-651 and P F9a.

**Not re-fetched this round** (R39 verified them, and S has not changed in these places):
- `varm_flash_boot.c`'s downgrade-erase branches;
- `varm_otp.c`'s majority read;
- BIP-85 and BIP-39.

**UNVERIFIED** (could not be checked here):
- the RP2350 datasheet: the per-chip row list, page 0's retail lock value, and whether a
  PICOBOOT OTP write honours `LOCK_S`. S already defers all three to H0.
- the fork's flake, its `picotool seal --sign --clear` call, and the sealed image. S marks
  these UNVERIFIED and makes the F9 release check the proof.
- the fork repo itself at c0f9379 and mnemonic-engrave 3098076 / PR 10. These are relayed
  by the fork thread.

## Critical

None.

## Important

None.

## Minor

**R40-M1. S says the holder's provisioning number reaches them "before provisioning step
1". But provisioning step 1 is the precheck, which the holder must run first to have a
CHIPID to report.**
- **Location**:
  - S:398-399: "printed on the holder's own check sheet, which goes back to the holder
    with the guide or kit before provisioning step 1";
  - S:422-426: "The provisioning number a holder's own provisioning needs at provisioning
    step 1 ... reaches the holder before provisioning step 1, not with the plan";
  - header S:166-167: "the provisioning number back before provisioning step 1";
  - S:552-553: "The precheck entry is required before provisioning step 1 writes
    anything". Step 1 is the read-only precheck and never writes.
  - P A9 holder gates (P:1698-1699) quotes "the spec's 'before provisioning step 1'".
- **Problem**:
  - Since R39-N8, "provisioning step 1" means the precheck (S:795, §8.1 S:2095-2097). The
    holder runs it, reports its CHIPID and revision id, and only then is the number
    issued. So the number cannot arrive before step 1.
  - 08:35Z holder-flow item 2 places it exactly: after the read-only precheck, before
    the first provisioning write. S states that correctly at S:400-401, S:429-430 and
    S:556-558.
  - The three "before provisioning step 1" clauses contradict those sentences, and P
    copies one of them.
  - The same sentences say the number travels "with the guide or kit". The guide's first
    instruction is to run the precheck (S:427-428), so the guide must reach the holder
    before the number does. S never says when the holder gets the guide.
- **Fix**:
  - Replace each "before provisioning step 1" with "after the holder's read-only precheck
    and before provisioning's first write (UI brainstorm ruling 2026-10-05 08:35Z,
    holder-flow item 2)". At S:552 write "before provisioning writes anything".
  - Say that the holder's guide (or kit) reaches them before the precheck, and that the
    holder's check sheet carrying the number follows it once the creator has typed the
    precheck entry.
  - Plan side: A9's quotation follows.

**R40-M2. S's holder check sheet is a handwritten sheet on which the holder writes the
CHIPID and revision id. P A11's is a printed page that already carries them. S's list of
what goes on "the paper" omits the provisioning number.**
- **Location**:
  - S:403-406: "the holder writes the CHIPID, revision id and the two closing values on
    their own check sheet, whose blank lines come with the guide or kit";
  - S:397-398: the number "printed on the holder's own check sheet";
  - §4.6.2 "The paper" (S:1483-1502): the check sheet is "written by hand", and its list
    has no provisioning number and no holder sheet;
  - P A11 (P:1854-1862): the holder's check sheet is "a page of its own ... printed once
    the creator has typed the holder's precheck entry ... it carries the holder's CHIPID
    and revision id with their check characters, the provisioning number with its check
    characters", and the holder writes only the closing values.
- **Problem**:
  - The two documents build the holder's check sheet two ways:
    - S: the holder copies the CHIPID and id by hand. They would need some other paper at
      the precheck, since the sheet comes later.
    - P: the sheet arrives with the CHIPID and id printed, and the holder compares them,
      the online app's copy, against the board at the closing check (C1).
  - With P's version the holder's C1 comparison is against a printed copy of what they
    reported. With S's it is against what they wrote down.
  - §4.6.2's description of the check sheet ("written by hand"; CHIPID and revision id
    written "at the precheck") does not fit either version for a holder.
  - P A9 (P:1702) adds that "a holder who stopped there re-runs the read-only precheck and
    types it". S never says how the holder's Sitting gets across the wait for the number
    (a re-run precheck, or the Sitting left waiting).
- **Fix**:
  - Pick P's form, which matches 08:35Z's "printed on the holder's own check sheet". At
    S:403-406, write "the holder's own check sheet, printed by the creator's online app
    with the CHIPID, revision id and provisioning number (each with check characters),
    and blank lines for the two closing values".
  - Add to §4.6.2 "The paper": "a holder's check sheet is printed (holder bullet, §4.4):
    it carries the provisioning number, and the holder writes only the closing values
    on it".
  - Add P's re-run sentence: "a holder who stopped after the precheck runs it again and
    then types the number".

**R40-M3 (RULE, reading only). For a CHIPID with several session numbers issued and no
passing check, S's window start ("that session number's issue") can be read two ways.
P says "its first session number". Row C11's Exposure cell still says only "from its
last passing check".**
- **Location**:
  - S:1006-1010: "For a CHIPID with a session number issued and no passing check ...
    every window, (i)'s included, starts at that session number's issue, and the
    question names 'session N, issued <date>'";
  - S:541-543 (registry), S:881-883 (step 6), S:1115-1117 (Retired), and the P7 and P9
    Exposure cells ("counted from that issue");
  - C11 Exposure (S:1089): "When retired: the exposure question, counted from its last
    passing check";
  - P A9 (P:1650-1653: "starts at the issue of its first session number"; P:1673-1674:
    C11 "or, with none, from its first session number's issue");
  - P S4 C11 (P:2165).
- **Problem**:
  - Every Start or Resume in step 3 issues a new session number (S:967-969), and step 3
    may open as soon as the precheck entry is in (S:870-871). So a board in progress can
    have several numbers issued before its closing check passes.
  - 07:10Z marks the CHIPID as having taken seeds at the first issue. "That session
    number" could mean the first number or the latest one. The latest would shorten the
    window.
  - C11's cell, read on its own, gives "provisioning" for a board with no passing check,
    under the general rule's fallback. S's general sentence does cover C11, so the cell
    and P's C11 row disagree only in wording.
- **Fix**:
  - At S:1008-1009, write "starts at the issue of the first session number issued for
    it", and use the same words in the registry, step 6, Retired, P7, P9 and C11.
  - Make C11's Exposure cell: "When retired: the exposure question, counted from its last
    passing check, or, with none, from its first session number's issue".
  - Owner to confirm the "first" reading of 08:15Z item 3.

**R40-M4. S does not say what the online app does with a precheck entry (row P1) typed
for a CHIPID it already holds as provisioned, condemned or unprovisioned. It settles only
Retired (refused) and in progress (same number, or C3).**
- **Location**:
  - S:517-526 (no-downgrade rule; Retired refused at P1);
  - S:571-574 (in progress: same number; a differing id is C3);
  - S:545-547 ("becomes provisioning in progress when its entry is typed from a precheck
    that passes");
  - P A9 (P:1537-1545) has the same gap: its no-downgrade list covers only "an
    unprovisioned or refused record", and a P1 entry is neither.
- **Problem**:
  - An honestly provisioned board cannot pass the precheck again: it is a complete
    sequence (P2), and OTP bits cannot be cleared. So a P1 entry for a provisioned CHIPID
    is a mistyped CHIPID, another board, or a lie.
  - As written, an implementer may:
    - set the CHIPID back to in progress and issue a number. That is a downgrade, which
      would let a later closing check overwrite the registered dump hash.
    - refuse the entry;
    - treat it as C3.
  - Condemned is "terminal", which suggests refusal, but no sentence says so for P1.
  - A CHIPID recorded unprovisioned (a P7 whose cause may lift) should presumably take a
    P1 entry once a later release records its id. S does not say so either.
- **Fix**: add to the registry: "A precheck entry for a CHIPID held as provisioned or
  condemned is refused, issues no number and points the user to the guide (this board
  is not the one Refugium holds under that CHIPID, or the CHIPID was mistyped); for a
  CHIPID recorded unprovisioned, it is recorded as provisioning in progress like a new
  entry." Plan A9 adds the matching tests.

**R40-M5. The no-downgrade rule tells the user to run an image check when a refused or
unprovisioned record is typed for a Retired CHIPID. But a Retired board does nothing in
Refugium, and no image check can lift it.**
- **Location**:
  - S:517-521: "a CHIPID recorded as in progress, provisioned or retired, or as having
    taken seeds, is never overwritten by an unprovisioned or refused record ...; the
    online app rejects such an entry and points the user to an image check";
  - compare S:521-526 ("Retired is terminal for every cause ...: no later release, image
    check or entry lifts it"), S:1100-1109 ("A retired board does nothing in Refugium";
    "no Retired text offers any exit") and S:452-454 (the online app refuses a passing
    result for a Retired CHIPID);
  - P A9 (P:1537-1541) has the same text.
- **Problem**:
  - For a Retired CHIPID, the pointer sends the user to a check whose passing result the
    online app then refuses. That is a dead end, and the instruction is misleading.
  - The 08:35Z ruling asked that no Retired path suggest a way back.
- **Fix**: "... rejects such an entry and points the user to an image check, or, for a
  Retired CHIPID, shows the Retired text for its cause (no image check applies)". Align
  P A9.

**R40-M6. The "lost or refused code" text sends the user to an ordinary image check. For
the one session opened at a closing check, that check's result is refused: the online
app accepts that session's code only with the closing code, and refuses any passing
result other than the closing check's while the CHIPID is in progress.**
- **Location**:
  - S:975-983: "Lost or refused the code for session N? Run an image check on the offline
    computer and type session N; it shows that session's code";
  - S:878-880: "The online app accepts that session's code only together with the
    matching closing code and the closing values";
  - S:581-583: a passing result is accepted "for a CHIPID it holds neither as provisioned
    nor, for the closing check alone, as in progress";
  - S:567-570: the wrong-number recovery covers only the closing code;
  - S:918-923: the image check's inputs: "marks that the sheet has none yet (provisioning
    not finished ...)";
  - P A9 (P:1610-1611): "A9 refuses any passing or C4 result but the closing check's for
    a CHIPID in progress".
- **Problem**:
  - Suppose the user loses the two codes of a one-button closing check, or has them
    refused, after writing the closing values on the sheet.
  - Following the text, they run an ordinary image check. It now takes the sheet's values
    and shows only the session code. The online app refuses that code without a closing
    code, and refuses the passing result because the CHIPID is in progress. The disabled
    mint reason then repeats.
  - The way out is to run the closing check again, marking "none yet" although the sheet
    now has values. S never says so, and the input rule reads as if a sheet with values
    rules that out.
- **Fix**: add to the lost-code text: "If session N was opened at provisioning's closing
  check (the CHIPID is still in progress in Refugium), run the closing check again,
  typing the provisioning number and session N; it shows both codes again". Say in step
  6 that a closing check may be re-run while the entry is in progress, whatever the
  sheet already holds. P A9 adds a test.

**R40-M7 (RULE for the alternative fix only). C3's lost-sheet reason, "a lost sheet cannot
be told from a board provisioned elsewhere", is wrong for a CHIPID the registry holds as
provisioned. Since 08:35Z item 1, that case is C3 too.**
- **Location**:
  - C3 user text (S:1081): "a board found complete with no `KEY_INVALID` value or dump
    hash on its sheet is accepted only while Refugium shows its provisioning in progress,
    since a lost sheet cannot be told from a board provisioned elsewhere";
  - step 6 (S:865-870) and P2 (S:1071): "no number" applies when the "entry is not in
    progress", which includes provisioned.
- **Problem**:
  - For a provisioned CHIPID, Refugium does know the board was provisioned here: it holds
    its revision id, `KEY_INVALID` value and dump hash.
  - The real reason for refusing a second closing check is that it compares nothing. It
    would accept whatever the board holds now as the new reference, so a change since
    provisioning would go unseen.
  - A user who lost their sheet is told something visibly untrue about their own board,
    in a text that condemns it.
- **Fix**:
  - **Wording only, no rule change.** For a CHIPID held as provisioned: "a closing check
    compares nothing with the board's registered state, so on a provisioned board it
    would accept any change made since; a lost sheet therefore condemns it". Keep the
    current reason for a CHIPID with no entry.
  - **Alternative (RULE, needs Brian).** For a provisioned CHIPID, the online app shows
    the registered `KEY_INVALID` value and dump hash, so that the user can write a new
    sheet and run an ordinary image check. This would narrow 08:35Z item 1 to CHIPIDs
    with no entry.

## Nit

**R40-N1.**
- **Location**: S:1055-1059: "A holder's code carries no session number and the creator's
  app does not know the holder's provisioning date, so for a holder's engraver the window
  starts at the issue of that holder's plan".
- **Problem**:
  - Under 08:15Z, the creator's app records the holder's precheck entry and accepts the
    holder's closing report. So it does know when the holder's provisioning finished.
  - The rule is unaffected, since no seed can be typed before plan issue. Only the stated
    reason is out of date.
- **Fix**: "A holder's code carries no session number and the holder takes no seed before
  their plan is issued (holder bullet), so ...".

**R40-N2.**
- **Location**:
  - §4.6.3 item 9 (S:1678-1684);
  - §8 step 3 row (S:2085: "the user types the session's image-check code and each
    plate's result code here");
  - §8.1 step 3 bullet (S:2101-2104: "its own code for the fork and the closing code for
    the online app").
- **Problem**:
  - Neither of the first two lists the closing code that a session opened at the closing
    check also needs.
  - The §8.1 sentence reads as if the session code goes only to the fork. Under
    S:878-880 and §8.1's step 4 bullet, it is typed online too.
- **Fix**: in item 9 and the step 3 row, add "and, for a session opened at provisioning's
  closing check, its closing code with the closing values". In §8.1, write "two codes
  there, the session's own code (typed on the fork, and online with the closing code)
  and the closing code".

**R40-N3.**
- **Location**: P7 user text (S:1076): "Recorded unprovisioned, with the id or by the
  CHIPID-only form."
- **Problem**: The sentence is unconditional, while the Outcome cell records a CHIPID in
  progress by its cause, and possibly as Retired.
- **Fix**: "For a CHIPID not in progress, recorded unprovisioned, ...".

**R40-N4.**
- **Location**: S:563-565: "closing values for a CHIPID not in progress (provisioned,
  retired, condemned or with no entry) are row C3".
- **Problem**: The list leaves out unprovisioned, a CHIPID that a P7 recorded. P A9 says
  "any state but in progress".
- **Fix**: add "unprovisioned", or write "in any state but in progress".

**R40-N5.**
- **Location**: P2 user text (S:1071): "type the provisioning number Refugium shows for
  this CHIPID, or mark 'no number' when it shows none".
- **Problem**: A holder is not at Refugium. Their number is on their own check sheet.
  P1's cell has a holder variant, but P2's does not.
- **Fix**: add "(a holder: the number on their own check sheet)".

**R40-N6. §15 drift.**
- **§15 intro (S:2467-2470).** Its list of rulings ends "... 08:10Z, 08:15Z and 08:30Z"
  and leaves out 08:35Z, which the header (S:173-176) and the R39 addendum fold.
- **R38 table, "plan R25-I2" row (S:2998).** It still gives the old text, "This
  SeedHammer has run firmware with a rollback version …", which 08:30Z item 6 replaced
  (the R39-M5 row). The R39 table's list of superseded rows (S:3034-3036) does not name
  this row.
- **R38 addendum, "Plan cross-file ask (plan R25-M4)" row (S:3025).** It says "a closing
  check that ends in C4 records nothing", which R39-N2 changed to "records no state change
  (the id is noted)". It is not marked either.
- **Fix**: name 08:35Z in the intro, and mark both rows "superseded (R39 table); kept as
  history".

**R40-N7. Sub-id (i)'s displayed reason is worded differently in S and P.**
- S (S:1034-1036): "an added or changed boot key slot, a rehearsal key, or a written row
  outside §3b's set, or an OTP change between the provisioning reads". This is 07:45Z's
  list with 08:05Z's clause appended, giving a double "or".
- P A7 (P:1410-1411): "an added or changed boot key slot, a rehearsal key, a written row
  outside §3b's set, or an OTP change between the provisioning reads".
- P A7 calls this the shown text, so the two should be one string.
- **Fix**: use P's single list in S, and note that it merges 07:45Z item 1 and 08:05Z item
  5 without changing either.

**Plan-side differences (for the plan thread, not counted):**
- **A9 (P:1656).** The fill-in reads "since provisioning, <date>", but the question
  already says "since". S has "provisioning, <date>" (S:1048).
- **A11 against S.** A11 prints the holder's CHIPID and id; S has the holder write them
  (R40-M2).
- **A9 holder gates (P:1698-1699).** They quote "before provisioning step 1" (R40-M1).
- **The P1 entry for a provisioned or condemned CHIPID (R40-M4)** and **the one-button
  lost-code path (R40-M6)** need A9 tests.

## Judgements (the brief's checklist)

| Item | Verdict |
|---|---|
| §4.4 table P1 to P9 and C1 to C12 against P S4, row by row | **Match** in condition, outcome, sub-id and exposure for P1 to P9 and C1 to C10 and C12. This includes the P1 number gate ("no erase and no OTP write before a number"), P2's "no number" leading to C3, P7's per-cause permanence and precedence and its rollback text, P9's exposure after a session issue and its terminal state, C3's added clauses (re-typed entry, test order, holder report), and C7's mention of C8. **C11**: P adds "or, with none, from its first session number's issue", and S's cell does not (R40-M3). |
| Severity order | S (S:1016-1029) and P S4 Order (P:2035-2045) agree: C10, then C1, then C12 (alone); then C2 to C9 collected: (i), (ii), (iii), Retired (C11, decided before C2), C7/C9 before C4, then C4; the widest window; every sub-id recorded. Precheck: P4, P6, P7, with `ROLLBACK_REQUIRED` seen with the fixed bits but routed to P7 after P6. No contradiction. |
| Registry states and transitions | **States**: unprovisioned, in progress, provisioned, Retired, condemned. **Terminal**: condemned, and Retired for every cause (P7, P9, C11), with P1 refused for Retired. Consistent across S's registry, the custody bullet, Retired, the P1/P9/C11 cells, §10.1, §15 and P A9/§3b. **Custody exit**: only provisioned with seeds; an in-progress board reaches it via an accepted closing check and then a later pass. Consistent. **Gaps**: a P1 entry on a provisioned, condemned or unprovisioned CHIPID (R40-M4); the "image check" pointer for a Retired CHIPID (R40-M5). |
| Provisioning number flow | Asked after the read-only precheck and before the first write (S:556-559, S:805-811, P S4 Order and Codes). The holder's number is on the holder's own check sheet. It is the same number on re-entry, carries check characters, and a differing re-typed id is C3. The test order is state first, then a mismatch refused and typed again, then the "run the closing check again" recovery. **Gaps**: "before provisioning step 1" (R40-M1); the holder sheet's form (R40-M2). |
| Closing code and session code | Two codes once in a board's life at a one-button closing check. The number is never in the session code, and the session code is accepted online only with the closing code. Consistent in S (step 6, "Its code", §4.6.2 Channels, §8.1) and P (A7, F2, A9, A10, S4). **Holder closing code**: over the number and the CHIPID, with no holder id or seat number (S:964-967, S:1479-1482, P A7). **Gaps**: the lost-code path (R40-M6); the wording of the step-3 lists (R40-N2). |
| Exposure windows | (i) from provisioning; the others from the last passing check; with no passing check and a session issued, from the issue; a holder's from plan issue. P7, P9 and C11 Retired with seeds ask the question. **Gaps**: which issue (R40-M3); a stale holder rationale (R40-N1). |
| P7 causes, precedence and texts | **Permanent**: white-label anomaly, an unreadable row that is judged, the collision guard, `ROLLBACK_REQUIRED`. **May lift**: unknown id, an outside row differing from the record. The permanent cause wins, every cause is shown with the permanent one first, and the "later release" line is suppressed when a permanent cause applies or the CHIPID is Retired. The rollback text matches 08:30Z item 6 under P7's headline. Consistent with P S4 P7 and A7. **Open**: N3 only. |
| Page-0 carve-out and `LOCK_S` guard | The per-chip rows match `otp_data.h` (verified above). They are excluded from P7 and C5, and kept in the dump hash and C1. The guard is `LOCK_S` read-only or stricter, with `LOCK_BL` excluded and the copies combined by majority (verified). The fallback (per-chip-rows hash, sub-id (i), the write lock becoming a revision bit) is the same in S, P §3b and H0. Page 0's retail unlock is *likely* and pending H0 (not counted). |
| No rollback, no TBYB, no partition table, power-on boot | Stated in Expected OTP state, step 4, C7, §13, §14 item 8, P S4 and P F9a/F9b. The boot-ROM, picobin, TinyGo and picotool facts were verified above. The sealed image is UNVERIFIED and proved by F9's `info -a` check (known). |
| Typed-return counts | Four in §4.6.2 (S:1529-1546), four in §10.1 (S:2222-2231) and four in P A10. The number, the closing code and the one-button session code are correctly said to add no return. Consistent. |
| User texts against rows | P1, P3 to P6, P8, P9, C1 to C12, Condemned, the Retired texts, the exposure question and its holder and session variants match their rows. **Open**: R40-M5 (Retired pointer), R40-M6 (lost code), R40-M7 (C3's lost-sheet reason), R40-N3, R40-N5. |
| Cross-references | Every § and row id cited resolves: §4.3 "Address view", §4.4 "Its code" and "What the checks ...", §4.6.2 "Getting it", "Later releases", "Channels" and "Where secrets are shown", §8 steps, §10.1, §13, §14 items 5 and 8, rows P1 to P9 and C1 to C12, and plan §3a, §3b item 5, H0, S3, S4, S7, F2, F9a and F9b, trigger p2. FOLLOWUPS `mr-gui-f9-no-otp-rollback` is at design/FOLLOWUPS.md:111, and 1ed0eae is "FOLLOWUPS: no partition table, power-on boot (08:10Z)". |
| §15 tables against the body | The R39 table and its 08:35Z addendum describe the body accurately. **Drift**: two R38-era rows are not marked superseded, and the intro omits 08:35Z (R40-N6). |
