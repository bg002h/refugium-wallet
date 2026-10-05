# UI spec review R39 (full adversarial review of DRAFT 22 at 50d2acc)

Scope: the whole of `design/SPEC_ui_refugium_wallet.md` (S) at 50d2acc (branch
claude/project-thread-rcj081), with the focus on §4.4 (provisioning, the registry, the
expected OTP state and the "Engraver outcomes" table P1 to P9 and C1 to C12).

Checked against:
- the build plan `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 50d2acc: §3b (the
  bit table, "The full dump", "Page 0's per-chip rows", "Every other row outside §3b's
  set", "The dump hash"), H0, F2, F9a/F9b, A7, A9, A10, A11 and S4 (Order, Resume,
  Accepted key, Codes and records, the outcome table, the Done-when);
- `UI-R38-review.md`, the previous round, and §15's R38 table and 08:10Z addendum;
- the UI brainstorm rulings 2026-10-05 07:25Z, 07:40Z, 07:45Z, 07:50Z, 08:05Z and 08:10Z
  (verbatim in the scratchpad), and 08:15Z (verbatim in the scratchpad, sent by the
  coordinator during this review; treated as decided, and reported where S does not yet
  state it).

Read-only, except for this report. Nothing is committed.

Rulings cited as "UI brainstorm ruling 2026-10-05 HH:MMZ" are treated as decided and not
re-litigated. Items marked *pending H0*, *likely*, *default* or UNVERIFIED are not
counted. The three holder-flow points the brief listed as known pending (when the
holder's provisioning number reaches them, how the holder's closing code is checked,
and the window start for a board with a session number but no passing check) were ruled
at 08:15Z during this review. Since S does not yet state that ruling, they are counted
as findings (R39-I1, R39-M1), as the coordinator asked.

## Counts

**0 Critical / 3 Important / 7 Minor / 9 Nit.**

Findings that would change a rule's meaning, or touch the owner's own wording, and so
need an owner ruling or confirmation (marked **RULE** below):
- **R39-M2**: whether a board Retired by P9 after a session number was issued gets the
  exposure question, as 08:10Z item 7 gives a P7-retired board. The P9 row says "None".
- **R39-M5** (wording only): the adopted `ROLLBACK_REQUIRED` text is factually wrong when
  the bit is set in only one or two of its three copies. The routing (any copy, P7,
  permanent) is ruled and is not questioned here.

R39-I1 and R39-M1 only fold the 08:15Z ruling. They change existing text (the holder
bullet, the holder-report exemption in the registry and C3, the window-start rule), but
they apply a ruling and change no rule of the owner's.

## External facts checked

Each was fetched this round from raw.githubusercontent.com.

**pico-sdk master, `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h`** (the
fetch cannot confirm the commit S pins, 079c6f3):
- **Row addresses.**
  - `CHIPID0` to `3` are 0x000 to 0x003 and `RANDID0` to `7` are 0x004 to 0x00b.
  - `ROSC_CALIB` is 0x010, `LPOSC_CALIB` 0x011, `NUM_GPIOS` 0x018, and `INFO_CRC0` and
    `INFO_CRC1` 0x036 and 0x037. This confirms S:540-543.
  - `BOOT_FLAGS0` is 0x048.
  - `DEFAULT_BOOT_VERSION0`, with R1 and R2, is 0x04e to 0x050, and
    `DEFAULT_BOOT_VERSION1` is 0x051 to 0x053. This confirms S:588.
  - `PAGE0_LOCK0` is 0xf80, `PAGE0_LOCK1` 0xf81 and `PAGE63_LOCK1` 0xfff, so the OTP has
    4096 rows (S:561).
- **Bit fields.**
  - `BOOT_FLAGS0_ROLLBACK_REQUIRED` is bit 11 (0x800), with the text "Require binaries
    to have a rollback version. Set automatically the first time a binary with a
    rollback version is booted." This confirms S:577-578 and S:611.
  - `PAGE0_LOCK1.LOCK_S` is bits 1:0. At 0x1 its text is "Page can be read by Secure
    software, but can not be written", and 0x2 "Behaves the same as INACCESSIBLE".
  - `LOCK_BL` is bits 5:4: "Dummy lock bits reserved for bootloaders ... No hardware
    effect".
  - `LOCK_NS` is bits 3:2: "READ_WRITE and READ_ONLY are equivalent in hardware".
  - These confirm S:547-550.
- **Lock-row text.** The lock row's description also says "Locks are stored with 3-way
  majority vote encoding" (R1 at bits 15:8 and R2 at 23:16 are redundant copies of bits
  7:0); see R39-N6. Every lock row "is always readable, and is write-protected by its own
  permissions".

**pico-bootrom-rp2350, tag `A4`** (`varm_launch_image.c` is byte-identical on master):
- **Writing `ROLLBACK_REQUIRED`.**
  - `s_varm_crit_buy_update_otp_version` (L111-145) writes the thermometer bit, then
    `ROLLBACK_REQUIRED` through `s_varm_crit_update_rbit3` (L128), except for a chained
    image.
  - `s_varm_crit_update_rbit3` (L40-54) sets the bit in all three copies (`words[0..2]`).
- **Reading and enforcing it.**
  - The launch check (L416-423) refuses an image with no rollback version when the bit
    is set under secure boot.
  - The version is applied only when `always->secure` is set and the IMAGE_DEF lists
    rows, and only for a non-TBYB image (L433-446).
  - `varm_otp.c` L429-434: `s_varm_step_safe_otp_read_rbit3_guarded` reads such flags by
    per-bit majority, `(a&b)|(b&c)|(c&a)`.
  - This is the basis of R39-M5.
- **Version-downgrade erase.**
  - `varm_flash_boot.c` L216-328 (S4 cites L236-327): `version_downgrade_erase_flash_addr`
    is set only in branches where `ctx->flash_update_boot_offset` equals the slot's or
    partition's start.
  - `varm_launch_image.c` L206-212 clears the address for a block that is not the flash
    update, and refuses to boot a TBYB image that is not the flash update.
  - L23-32 performs the erase at buy.
  - This confirms S:572-575 ("set only for the flash-update boot's block and cleared
    otherwise").

**picotool 2.3.1 `main.cpp`**:
- **`load -x` boot type.** L5378-5389: `load -x` of an image whose start is in flash sends
  `REBOOT2_FLAG_REBOOT_TYPE_FLASH_UPDATE` (L5388). This confirms S:576-577 and P S4 Order.
- **`info` lines.**
  - L3721-3723: "tbyb: not bought".
  - L3731-3736: a "partition table" line for a partition-table block.
  - L3789-3797: "rollback version" and "rollback rows" whenever the version item lists OTP
    rows.
  - These confirm P F9a's release check (S:581-582).

**BIPs (bitcoin/bips master)**:
- BIP-85's BIP-39 application path is `m/83696968'/39'/{language}'/{words}'/{index}'`,
  with 12, 18 and 24-word test vectors. This matches S §4.6.4.
- BIP-39 uses the 2048-word list, so SeedQR indices run 0 to 2047. This matches S §4.6.3.

**UNVERIFIED this round**:
- the RP2350 datasheet (not fetched): the per-chip row list, page 0's retail lock value,
  and how the lock copies vote in hardware (the header says majority);
- whether the fork image carries a partition table (S already marks this UNVERIFIED);
- whether published upstream SeedHammer releases carry a rollback version (S already
  says so);
- whether any boot path other than a flash-update boot can set the downgrade-erase
  address on a board with no partition table. The source read shows none, but only
  `varm_flash_boot.c` and `varm_launch_image.c` were read.

## Important

**R39-I1. S does not state the 08:15Z holder flow. As written, the holder's
provisioning number arrives with the holder's plan, after the provisioning that needs
it; and the holder's report is "not a closing check", although 08:15Z checks its closing
code against the number.**
- **Location**:
  - S:394-397: "The provisioning number a holder's own provisioning needs at step 1
    (below) is issued by the creator's online app ... and goes to the holder with the
    holder's plan (UI brainstorm ruling 2026-10-05 08:10Z, item 1)";
  - S:397-400 (the holder's guide order): "provision, report the CHIPID, revision id,
    `KEY_INVALID` value and dump hash ..., receive the printed plan, run the image check,
    then the seed session";
  - S:379-383: before the plan, the holder reports the CHIPID, revision id,
    `KEY_INVALID` and dump hash, with no closing code;
  - S:489-491: provisioned "when a holder's report (which carries both) is verified";
  - S:516-518: "a holder's verified report is exempt from both rules (it is not a
    closing check, and makes its CHIPID provisioned)";
  - C3 Condition (S:968): "a holder's verified report is not a closing check here";
  - the header (S:158-160) and §15's 08:10Z item 1 row (S:2883);
  - P A9 holder gates (P:1606-1618, "goes to the holder with the holder's plan"),
    P A9 (P:1540-1546) and its test (P:1699-1702, "is delivered with that holder's plan");
  - P A11 (P:1736-1738): the holder's check-sheet lines are printed on the holder plan
    page.
- **Problem**:
  - The holder needs the number before step 1, but under S it reaches them only with the
    plan. The plan is issued after the report, which comes after provisioning, so the
    holder's provisioning cannot start.
  - 08:15Z rules the order:
    1. the holder reports the precheck's CHIPID and id;
    2. the creator types them, and the app returns the number, which goes back with the
       guide or kit before step 1;
    3. the holder provisions, then reports the closing values and the closing code;
    4. the plan is issued after that, and 07:40Z #2's seeds-taken mark stays at plan
       issue.
  - 08:15Z item 2 checks the holder's closing code against the number, and a mismatch is
    refused and typed again.
  - So the holder's report is now a closing check bound to an in-progress entry in the
    creator's registry. S's exemption and C3's "not a closing check here" now contradict
    the ruling.
  - Because the holder's check-sheet lines are printed on the plan page (P A11), the
    holder would have no check sheet to write the closing values on.
- **Fix**:
  - **Holder bullet.** Restate it per 08:15Z:
    - the holder reports the precheck's CHIPID and revision id, with check characters,
      first;
    - the creator types them, and the online app records the CHIPID as provisioning in
      progress (holder-owned) and returns the number, which goes to the holder with the
      guide or kit, before step 1;
    - after provisioning, the holder reports the closing check's `KEY_INVALID` value,
      dump hash and closing code;
    - the online app accepts them only with a code that matches the number (a mismatch is
      refused and typed again, 08:15Z item 2), and the CHIPID becomes provisioned;
    - the plan is then issued, and the CHIPID is marked as having taken seeds at that
      issue (07:40Z item 2).
  - **Guide order.** "Report the precheck's CHIPID and revision id, receive the
    provisioning number, provision, report the closing values and closing code, receive
    the printed plan, run the image check, then the seed session."
  - **Registry and C3.** Replace the holder exemption with "a holder's closing report is
    the closing check for its in-progress, holder-owned entry, under the same rules"
    (or state precisely which rule still exempts it).
  - **Header and §15.** Cite 08:15Z, and mark the 08:10Z item 1 row "superseded by
    08:15Z".
  - **Plan side.** Change A9's holder gates and test, and A11: the holder's check sheet,
    with the CHIPID, id, dump-hash and `KEY_INVALID` lines, travels with the guide or kit
    before provisioning, not on the plan page.

**R39-I2. A holder's closing check has no defined code. S's "Its code" puts the holder
id and seat number into every holder code, but under 08:15Z the holder has neither when
the closing check runs.**
- **Location**:
  - S:858-860: "Its code hashes the plan id (for a holder, the holder id and seat
    number), the CHIPID it read and the session number ..., and, at provisioning's
    closing check, the provisioning number";
  - S:1356-1360 (§4.6.2): "A holder's image check, which runs before mint and so before
    any kit sheet exists, uses the holder id from the holder's plan instead";
  - S:819-825 (the image check's typed inputs: "a holder: the holder id and seat number
    from their printed plan");
  - P A7 (P:1350-1357: "the image-check code (and its holder form: holder id and seat
    number, no session number)", and the closing code over the number and the CHIPID,
    plus the session when one is open);
  - P F2 (P:1144-1147).
- **Problem**:
  - Under 08:15Z the holder's plan, which carries the holder id and seat number, is
    issued only after the closing values and code are accepted. At the holder's closing
    check, neither value exists.
  - Implementers can read S two ways:
    - the holder's closing code is A7's closing code without a session (number and
      CHIPID only);
    - the holder's closing check needs a holder id and seat number, which the creator
      would then have to issue before the plan.
  - Neither A7 nor F2 has a holder closing-code variant or vector.
- **Fix**:
  - In "Its code", add: "a holder's provisioning closing check, which runs before the
    holder's plan exists, takes neither the holder id nor the seat number: its code is
    the closing code over the provisioning number and the CHIPID it read, as for a
    creator's closing check with no session (08:15Z)".
  - Qualify §4.6.2's holder sentence ("a holder's image check after the plan is
    issued").
  - In the typed-input list, say the holder's closing check takes only the provisioning
    number.
  - Plan: add A7 vectors for the holder's closing code and an A9 test (accepted with the
    matching number; refused and typed again with another).

**R39-I3. In the one-button flow the fork cannot check the combined code. The closing
check's code folds in the provisioning number, but the fork recomputes the session code
only from its CHIPID and the plan typed on it, and the provisioning number is not part
of that plan.**
- **Location**:
  - S:780-786 (step 6): "The user may open step 3 once the precheck's entry is in: the
    check then also takes that session's plan id and number, and its one code serves the
    seed session too, so one button entry does both";
  - S:776-780: the closing check's "code hashes the provisioning number from step 1 ...
    and the CHIPID it read";
  - S:862-864: "**The fork demands that code** at plan entry before it takes a seed word,
    recomputing it from its own CHIPID and the plan typed on it";
  - S:1324-1329 (§4.6.2 "The plan comes first"): the SeedHammer's plan is "the plan id
    ..., the session number, the number of seeds, the letters already in use and the
    session's image-check code";
  - P A7 (P:1353-1357: the closing code covers the number, the CHIPID and the session's
    plan id and number);
  - P F2 (P:1144-1147: plan entry has no provisioning number);
  - P A9 (P:1529-1533).
- **Problem**:
  - When step 3 is opened before the closing check, the one code shown covers the
    provisioning number, the CHIPID, the plan id and the session number.
  - The fork demands that code and recomputes it from its CHIPID and the typed plan. The
    typed plan carries no provisioning number, so the fork's recomputation can never
    match.
  - The flow 08:05Z item 3 keeps is therefore unbuildable as specified. Implementers
    would either add the number to the fork's plan entry or show two codes, and the
    online app, F2's vectors and the fork would differ.
- **Fix**: choose one and state it in S (step 6, "Its code", §4.6.2 "The plan comes
  first", §14 item 8) and in P (A7, F2, A9):
  - (a) when a session is opened before the closing check, the fork's plan entry also
    takes the provisioning number, and the fork recomputes the closing code (F2 gains
    the field, and A7 adds vectors); or
  - (b) the closing check shows two codes: the closing code, typed online, and the
    session's ordinary image-check code, typed on the fork. This drops the "one button
    entry" wording.

  Option (a) keeps every ruled behaviour, the one-button flow included. Option (b)
  changes S's own (non-ruled) one-entry wording. Neither changes a ruling.

## Minor

**R39-M1. The 08:15Z window start (from the session number's issue) is not stated. The
spec's general rule and its fill-in text give "provisioning" for a board with a session
number but no passing check, and P A9 already says "from the session's issue".**
- **Location**:
  - S:896-898: "every other exposure window ... starts at the last passing check, or at
    provisioning if there is none";
  - S:935-937: the question filled in as "provisioning, <date>";
  - S:482-487 (registry: the P7-retired board with a session number gets the exposure
    question "as for any retired board that has taken seeds");
  - S:784-786 (step 6: "counts as having taken seeds from the session's issue");
  - P A9 (P:1499: "counted from the session's issue"; P:1534: a failed closing check's
    exposure "counted from the session's issue").
- **Problem**:
  - For an in-progress board, "provisioning" has no defined date: provisioning has not
    finished, and P1's entry is not a check.
  - 08:15Z item 3 rules that the window counts from the session number's issue.
  - S and P now differ.
- **Fix**: after S:898, add: "For a CHIPID with a session number issued and no passing
  check (provisioning in progress: a failed closing check, or a P7 retirement after
  issue), the window starts at that session number's issue, and the question names
  'session N, issued <date>' (UI brainstorm ruling 2026-10-05 08:15Z, item 3)". Cite it
  in the registry's P7-retired sentence and in the P7 Exposure cell.

**R39-M2 (RULE). A P9 retirement after a session number was issued has "None (no
seeds)" exposure, while a P7 retirement in the same situation gets the exposure
question.**
- **Location**:
  - P9 row (S:965), Exposure "None (no seeds)";
  - P7 row Exposure (S:963) and the registry (S:481-487);
  - Retired (S:992-999), which gives a P9 board "if the registry shows it has taken
    seeds" the condemned custody and disposal;
  - P S4 P9 (P:2019, Exposure "None").
- **Problem**:
  - With the one-button flow, a session number can be issued while provisioning is in
    progress, and a resumed run can then hit P9.
  - 08:10Z item 7 says that for a board retired after issue, "the exposure question is
    asked as for any retired board that has taken seeds". C11 asks it too.
  - P9's cell says None, and the registry's "Exposure applies only when the registry
    shows the CHIPID has taken seeds" (S:918-920) points the other way. So a P9 board
    with seeds gets the custody and disposal of a seeded board but not its exposure
    question.
  - No seed can have been typed, since no code exists before a passing closing check.
    The difference therefore only matters for consistency, but it can be built two ways.
- **Fix**: owner to confirm. Either give P9 the same Exposure as P7 ("None (no seeds);
  after a session number was issued for the CHIPID, the exposure question, as for any
  retired board that has taken seeds, counted from that issue"), or state in the
  Retired paragraph that a P9 retirement never asks it, and why.

**R39-M3. When a P7 board has both a permanent cause and one that may lift, S does not
say which cause it shows or whether the refusal is permanent. For a board in progress,
that decides between Retired and staying in progress.**
- **Location**: P7 Outcome and user text (S:963); the registry (S:474-481: "for a cause
  that may lift, the state stays in progress ...; for a permanent cause, the CHIPID is
  Retired"); the revision-bits carve-out (S:654-658).
- **Problem**:
  - S settles exactly one combination: an unknown id with an unreadable row under a
    per-revision lock shows the unknown-id cause (R38-M3).
  - It does not settle the others, for example `ROLLBACK_REQUIRED` set with an unknown
    id, a white-label anomaly whose unrecorded board version gives an unknown id, or a
    differing outside row with the collision guard. For each, the screen could show
    either text, and the registry could retire the CHIPID or keep it in progress.
- **Fix**: add to P7's Outcome: "When several causes apply, the refusal is permanent if
  any permanent cause applies (white-label anomaly, an unreadable row that is judged,
  `ROLLBACK_REQUIRED`, the collision guard), and the screen shows every cause, permanent
  first; an unreadable row that is not judged (unknown id, R38-M3) does not count as
  permanent." Add a P A9/A7 test with two causes.

**R39-M4. P7 keeps a stale clause from 07:15Z. "Plan H0 confirms retail units leave the
other rows empty" no longer matches 08:05Z item 4 or plan H0, which records the
non-empty rows per revision id.**
- **Location**: P7 Condition (S:963): "a row outside plan §3b's set whose value differs
  from the value recorded for the revision id, erased where the record holds none, page
  0's per-chip rows excepted (plan H0 confirms retail units leave the other rows empty)";
  compare P H0 (P:800-802 and P:889-891: "recording every non-empty row outside §3b's
  set per revision id") and P §3b (P:704-713).
- **Problem**:
  - Under 07:15Z the rule was "not erased and not recorded", so H0 had to confirm that
    retail rows were empty.
  - Under 08:05Z item 4 a non-empty retail row is simply recorded for its id.
  - Read literally, the parenthetical makes a non-empty retail row an H0 failure, a
    third way to read H0's Done-when.
- **Fix**: replace it with "(plan H0 records each revision's non-empty rows outside §3b's
  set from retail units)". Check §15's 07:15Z row, which is history, for the same wording.

**R39-M5 (RULE, wording only). The adopted `ROLLBACK_REQUIRED` text is false when the bit
is set in only one or two copies. S also does not say whether it replaces P7's single
headline or is the guide's per-cause text.**
- **Location**:
  - P7 user text (S:963): "For `ROLLBACK_REQUIRED` set, the text reads 'This SeedHammer
    has run firmware with a rollback version, so it can never boot Refugium's engraver
    firmware'";
  - fixed bits (S:611-617), "set in any of its three copies";
  - P A7 (P:1374-1386: "one displayed text ... and a cause field ... that picks the
    guide's text per cause").
- **Problem**:
  - **Accuracy.**
    - The boot ROM sets the bit in all three copies at once (`s_varm_crit_update_rbit3`,
      `varm_launch_image.c` L40-54) and reads it by majority (`varm_otp.c` L429-434).
    - So a bit set in one copy was not set by running rollback-versioned firmware, and
      it does not stop the fork booting (the majority reads clear).
    - The text's two claims ("has run firmware with a rollback version", "can never
      boot") are then both wrong.
    - The routing (any copy, permanent P7, 08:10Z item 3) is ruled and is not
      questioned.
  - **Placement.**
    - S's "the text reads" can mean that this text replaces "This SeedHammer's revision
      can't be checked by this Sitting release."
    - P A7 keeps that headline and makes this the guide text.
    - Under P's reading, a board with a recorded revision is told its "revision can't be
      checked".
- **Fix**:
  - **Placement.** State that the `ROLLBACK_REQUIRED` text replaces the headline for this
    cause, and align A7.
  - **Wording, owner to confirm.** For example: "This SeedHammer's OTP is set to require
    firmware with a rollback version, so it cannot be used for Refugium's engraver
    firmware".
  - Alternatively, keep the ruled text for all three copies set, and add a variant for a
    partial set ("This SeedHammer's OTP has been changed in a way Refugium cannot
    accept").

**R39-M6. The user texts of P1 and P2 do not mention the provisioning number, which is
now the user's main action at both rows.**
- **Location**: P1 "What the user sees and does" (S:957): "Steps 2 to 6"; P2 (S:958):
  "Goes to the image check (step 6). With no values on the check sheet it runs as
  provisioning's closing check ..."; compare step 1 (S:723-726) and step 6 (S:776-778).
- **Problem**:
  - The brief asks every user text to match its row. At P1 the Sitting now waits for the
    user to type the CHIPID and revision id online and type back the number (Guided
    waits).
  - At a P2 closing check the user must type the number again.
  - Neither cell says so, though both cells are the rows' user-facing scripts.
- **Fix**:
  - P1: "Type the CHIPID and revision id into Refugium, then type the provisioning number
    it shows into the Sitting; steps 2 to 6 follow."
  - P2: add "(type the provisioning number Refugium shows for this CHIPID)".

**R39-M7. S gives no recovery when the Sitting holds the wrong provisioning number. The
closing code is "refused and typed again", which cannot succeed; P A9 says the closing
check is run again with the number shown.**
- **Location**: S:499-501 ("a code that does not match is refused and typed again,
  never accepted, and is not row C3"); C3 Condition (S:968); compare P A9 (P:1521-1523:
  "a closing check run with a wrong number is run again with the number the online app
  shows").
- **Problem**:
  - If the number typed at step 1 (or again at a P2 or lost-drive closing check) was
    wrong, for example another CHIPID's, every closing code the Sitting shows carries it.
    Typing the code again is refused forever.
  - S's user has no next step. P has one, but S, which owns the user-facing texts, does
    not.
- **Fix**: after "typed again", add: "Refused again, the online app shows this CHIPID's
  provisioning number and says: run the closing check again and type this number into
  it".

## Nit

**R39-N1.**
- **Location**: S:576-581.
- **Problem**:
  - The sentence says picotool's `load -x` requests a flash-update boot, "so step 4 never
    boots that way", then calls "whether S4's picotool route performs a flash-update
    boot" UNVERIFIED.
  - P S4 now fixes the route (P:1879-1883: S4 never runs `load -x` or a flash-update
    reboot) and tests it (P:2092-2093: the command log holds neither).
  - What remains unverified is only the fork image's partition table.
- **Fix**: drop "and so is whether S4's picotool route performs a flash-update boot", or
  replace it with "plan S4 never runs `load -x` or a flash-update reboot, and tests its
  command log". Do the same in §15's R38-N8 row, or mark that row as history.

**R39-N2.**
- **Location**: S:505-506, against C4 (S:969).
- **Problem**: S:505-506 says a closing check that ends in C4 "records nothing", while C4
  says "registry state unchanged, id noted". P has the same pair (P:1525-1526 and
  P:2023).
- **Fix**: "records no state change (the id is noted, as at C4)", or drop "id noted" for a
  closing check.

**R39-N3.**
- **Location**: C3 (S:968).
- **Problem**:
  - C3's Check column, "Image check, then online", does not cover its new case: a precheck
    entry re-typed online with a differing revision id (08:10Z item 8). No image check is
    involved.
  - Its user text has no clause for that case, so a user who re-typed after a resumed
    precheck sees only the condemned text.
- **Fix**:
  - Check column: "Image check, then online; or the online precheck entry".
  - User text: "for a re-typed precheck entry, the revision id now differs from the one
    this board's provisioning started with".

**R39-N4.**
- **Location**: S:499-501 and C3 (S:968).
- **Problem**: S does not order the two online tests for closing values on a CHIPID not in
  progress (provisioned, or with no entry): the C3 state test, or "a code that does not
  match is refused and typed again". P S4 (P:1931-1932) and A9 (P:1523-1524) apply the
  state test first.
- **Fix**: "for a CHIPID in progress, a code that does not match ...; for a CHIPID in any
  other state, closing values are row C3 whatever the code".

**R39-N5.**
- **Location**: §8 step 6 (S:1963).
- **Problem**: The second ending tick has no opening quotation mark: `or overwrite
  failed; the SeedHammer is kept at least as carefully as an ms1 plate, never where one
  is kept"`.
- **Fix**: open the quotation before "overwrite failed".

**R39-N6.**
- **Location**: S:550-551 and P §3b (P:337-338, P:513), against `otp_data.h`.
- **Problem**: Both documents say H0 "confirms from the datasheet how the three copies
  are combined". `otp_data.h` already says, for every lock row, "Locks are stored with
  3-way majority vote encoding".
- **Fix**: cite that ("per-bit majority, `otp_data.h`; H0 confirms against the
  datasheet").

**R39-N7.**
- **Location**: S's provisioning-number text (S:493-501).
- **Problem**: S says nothing about check characters on the provisioning number, while P
  A7 and S4 give it check characters, checked when it is typed into the Sitting
  (P:1352, P:1869).
- **Fix**: "a short provisioning number, with check characters (A7)".

**R39-N8.**
- **Location**: S:496, S:394, S:1417-1419 and §8.1 (S:1970-1971).
- **Problem**: "Step 1" names both wizard step 1 and provisioning step 1 (the precheck).
  §8.1 says of wizard step 1 that "nothing about it [provisioning] is needed at step 1",
  while the number "is typed into the Sitting image at step 1".
- **Fix**: write "provisioning step 1" (or "the precheck") wherever the number is meant.

**R39-N9.** Plan-side differences (for the plan thread):
- **P C7** (P:2026): "which C3 and C5 then find". S's C7 (S:972) and §15's plan R25-I2 row
  add C8 through `ROLLBACK_REQUIRED`. P's C7 omits it.
- **P C3 Condition** (P:2022): the 08:10Z item 8 case (a re-typed precheck entry with a
  differing id) is not listed. A9 has it (P:1515-1517).
- **P §3b's table** (P:512) states the retail page 1 and 2 locks ("`LOCK0` 0 and `LOCK1`
  0x040404") without S's "likely, pending plan H0" (S:626-627).
- **P A10** (P:1716-1717): "typed at the closing check and after each image check". S's
  wording after R38-N1 is "entered at provisioning's closing check or in a holder's
  report, and afterwards only compared".

## Known pending points (not counted)

- **Page 0's write lock at retail** (*likely* unlocked, pending H0) and its fallback.
  - S states them consistently with 07:25Z and 07:45Z: S:551-558, the fixed-bit list
    S:607-610, the custody bullet S:418-420, and P §3b and H0.
  - Until H0, every honest board would fail P6 on "page 0's write lock found clear" (P
    P6's test list). The fallback covers this, as R38 noted.
- **The fork image's partition table** (UNVERIFIED): P F9a/F9b's release check refuses
  one (`info -a`, verified above), which is a sound check.
- **The 08:15Z holder points** were pending at the brief and are ruled now. They are
  counted (R39-I1, R39-M1). R39-I2 is a consequence of 08:15Z that the ruling does not
  settle.

## Judgements (the brief's checklist)

| Item | Verdict |
|---|---|
| §4.4 table P1 to P9 and C1 to C12 against plan S4, row by row | **Match**: P1 to P8 and C1, C2, C4 to C6 and C8 to C12, in condition, outcome, sub-id and exposure. S's P1 and P2 user texts omit the number (R39-M6). **P7**: P's Condition, Outcome and Exposure match S, apart from S's stale H0 clause (R39-M4). **P9**: both say "None", which conflicts with 08:10Z item 7's reasoning (R39-M2). **Plan-side differences**: C3 (08:10Z #8 missing in P's condition) and C7 (C8 missing in P) (R39-N9). |
| Severity order | S and P agree: C10, then C1, then C12 (alone); then C2 to C9 collected: (i), (ii), (iii), Retired (C11, decided before C2), C7/C9 before C4, then C4; the widest window; every sub-id recorded. No contradiction. |
| Registry states and transitions | **States**: unprovisioned, in progress, provisioned, retired, condemned. **Transitions**: in progress at P1's entry; provisioned only at an accepted closing check or holder report; P5/P9 during provisioning; P7-in-progress by cause; no-downgrade with the P7 exception. These are consistent in S and P. **Gaps**: the holder transitions do not follow 08:15Z (R39-I1); C4's "records nothing" against "id noted" (R39-N2); the test order for closing values on a CHIPID not in progress (R39-N4). |
| Provisioning number, closing code, one-button flow | The number is issued at the P1 entry, required before any write, the same on re-entry, folded into the closing code, "refused and typed again", and "guards against mistakes, not a user who lies". S and P agree. **Gaps**: the one-button combined code cannot be checked by the fork (R39-I3); no recovery from a wrong number (R39-M7); no holder closing-code form (R39-I2); check characters (R39-N7). |
| P7 per-cause permanence | Permanent: white-label anomaly, unreadable row, collision guard, `ROLLBACK_REQUIRED`. May lift: unknown id, outside-row values. Consistent in Outcome, user text, the registry and P A7/A9. **Gaps**: precedence among several causes (R39-M3); the rollback text's accuracy and placement (R39-M5). |
| Page 0's per-chip carve-out, `LOCK_S` guard and fallback | The row list matches `otp_data.h`. The rows are excluded from P7 and C5 and stay in the dump hash and C1. The guard is `LOCK_S` read-only or stricter, `LOCK_BL` excluded (verified). The fallback makes the bits revision bits. S, P §3b and H0 are consistent; the only point is a citation (R39-N6). |
| No rollback, no TBYB, no partition table, normal power-on boot | Stated in Expected OTP state, step 4, C7, §13, §14 item 8, P S4 and P F9a/F9b. The boot-ROM and picotool facts were verified above. The S4-route UNVERIFIED wording is stale (R39-N1). |
| Typed-return counts | Four in §4.6.2 (S:1407-1419), four in §10.1 (S:2091-2100) and four in P A10. They are consistent, and the provisioning number is correctly named as adding no return. §4.6.3 item 9 and §8.1 list the same values ("showed or took"). Only P A10's timing wording differs (R39-N9). |
| User texts against rows | P4, P5, P6, C1 to C12, Condemned, the Retired texts (P9, P7 and C11) and the exposure question and its holder variant match their rows. **Open**: P1 and P2 (R39-M6); the P7 rollback text (R39-M5); the C3 re-entry case (R39-N3); §8 step 6's quote mark (R39-N5). |
| Cross-references | Every § and row id cited resolves: §4.6.2 "Later releases" and "Channels", §4.6.6, §8 step 7, §10.4, §12, §13, §14 items 5 and 8, rows P1 to P9 and C1 to C12, plan §3a, §3b item 5, H0, S3, S4, S7, F9a and F9b. FOLLOWUPS `mr-gui-f9-no-otp-rollback` exists (design/FOLLOWUPS.md:111), and 1ed0eae is the commit that changed it. **Ambiguous**: "step 1" (R39-N8). |
| §15 fold tables against the body | The R38 table and the 08:10Z addendum describe the body accurately. The 08:10Z item 1 row, and the header's matching clause, are now superseded by 08:15Z (R39-I1). The R38-N8 row repeats the stale S4-route UNVERIFIED (R39-N1). |
