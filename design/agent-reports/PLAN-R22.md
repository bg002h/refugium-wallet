# PLAN-R22: full review of plan draft 8 at 15a4b54 (owner read 45c3fe4 fold, 06:30Z restructure)

Scope: the whole of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 15a4b54, branch
`claude/project-thread-rcj081`. I checked it against the UI spec at the same commit (S),
`OWNER-READ-45c3fe4.md`, and the UI brainstorm ruling 2026-10-05 06:30Z (with 04:15Z,
04:40Z and 04:55Z for context). I also checked `git diff fa950e2 15a4b54` and the script
`design/agent-reports/PLAN-R15-revid-vectors.py`.

## What I verified

- **Vectors.** I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py`. Every id
  and status in P §3b (V1 to V13, V18 to V21) matches the script. V1's preimage (866
  bytes) and V3's preimage (967 bytes) match the script byte for byte, and their SHA-256
  prefixes give 0833bcf14fbd482b and 64e8fb37bd09e010. I recounted V1's length by hand
  (31 header bytes plus 167 rows of 5 bytes). The masks are 0xfffffe, 0xff9fff and
  0xfff0f0. The left-out rows are 0x090 to 0x0bf and 0xf82 to 0xf85. Page-lock addressing
  is right: V5 starts page 61 at 0xffa, and V21 puts page 0's `LOCK1` at 0xf81.
- **External facts, against the authoritative sources.** I fetched the sources on
  2026-10-05:
  - pico-sdk master `otp_data.h`;
  - pico-bootrom-rp2350 master `usb_device.c` and `varm_otp.c`;
  - picotool 2.3.1 `main.cpp`.

  Each is byte-identical to the scratch copies the plan's reviews used. Every row address
  and bit position in the §3b table is correct (`CRIT1` bits 0 to 6, `BOOT_FLAGS0` bits
  5/13/14, `BOOT_FLAGS1` 3:0/11:8/18:16/19, `USB_BOOT_FLAGS` bits 22 and 11, and the
  page-lock fields). The cited source lines say what the plan claims:
  - main.cpp L1379/L1474 (raw 24-bit get and set), L5474-5486 (`otp_calculate_ecc`, the
    same as the script's), L9247 (display flip only when both bits are set), and
    L9333/L9378 (`bEcc`);
  - varm_otp.c L287-293 and L394-397 (BRP), and L410-411 (ECC read);
  - usb_device.c L1116 (address 0), L1124/L1153 (ECC reads), and L1758 (per-bit majority).
- **§6.** The table has 60 phases, F9a and F9b included. Every dependency it names is a
  phase. A DFS finds no cycle, and every phase is upstream of R4. Every phase body's
  Depends line agrees with its §6 row: I checked H0, S3, S4, S7, S7b, F9a, F9b, E3b and R2.
- **Table integrity.** Between fa950e2 and 15a4b54, every fold table R0 to R20 is
  unchanged. The rows that changed are the §0 spec row, the §3a white-label cell, the §3b
  rows 06:30Z touches, §4's F row, the §6 rows for H0/F9a/F9b/S3/S7/R2, the new S4 table
  and the new owner-read table. Every table has the same column count in every row.
- **Fold coverage.** Each of I1 to I6, M1 to M16, N1 to N5 and the 06:30Z items
  (simplifications, F9 split, re-sign loop, H0 on S1, the `rehearsal` feature dropped,
  "V1 to V15", the `KEY_VALID` cell) has a row in §10's "Owner read 45c3fe4" table. The
  body carries each of these folds, except for the items below.
- **Interpretive points.** Each is judged in the findings or at the end.

## Critical

None. Every outcome row that can reach a seed passes through the image check, and the code
the fork demands stays tied to a passing check.

## Important

**R22-I1. The image-check order lets a rogue key be condemned as (iii) instead of (i), and
nothing sets a precedence among C5 to C8 (P:1370-1372, 1433-1439, 1470-1474; S:625-627).**
- The image check evaluates C1 to C4 "in order, before the others", so C2 (no id) and C3
  (an id that differs) decide before C5. Both are sub-id (iii), which only asks the
  exposure question, and a "No" exposes nothing.
- Any BOOTSEL host that burns its own key into slot 2 or 3 can also flip a revision bit:
  - since 06:30Z, any lock bit on a page provisioning never writes counts;
  - so does a bit of slot 0's key rows, or an unnamed `CRIT1` bit;
  - locking a revision row's page against reading also works (S:592-593 notes that a host
    can do this).

  Its id then differs from the check sheet (C3) or cannot be computed (C2). The board is
  condemned (iii), not (i).
- (i) exists precisely because "the check cannot tell a third party from the Sitting
  image" (S:630-632; 04:15Z item 2). Against a bad image, the user's custody answer is the
  wrong control, so the attacker chooses their own exposure rule. This is the
  exposure-cleared class of owner I3.
- The same order contradicts trigger p2. P:1470-1472 says the rehearsal key "in any key
  slot, slot 0 included … rows P4 and C5, sub-id (i), whatever its revision id". At the
  image check, slot 0's rows are revision rows, so a rehearsal key there changes the id,
  and C3 (iii) decides first.
- Among C5 to C8, "the first row that applies decides" does not say whether table order
  applies to C5 to C11. Whichever row is picked changes the sub-id and the exposure:
  - (i) against (ii) against (iii);
  - C7 (no verdict) against C6 or C8.
- P2's "the fixed bits hold the complete provisioning sequence" (P:1424, 1364-1366) does
  not say whether extra set fixed bits still count as complete. That decides whether a
  seeded board with a slot-2 key goes to the precheck (P4, (i), fixed bits first) or to
  the image check (where C2/C3 can come first).

Fix (RULE, needs a ruling):
- Keep 04:40Z's "(b) condemns before any other verdict", but give the sub-id by the widest
  exposure that applies. The image check still evaluates the readable fixed bits (C5's key
  faults) and the flash (C6) when C2 or C3 condemns, and the result is (i) if any key fault
  applies, else (ii) if C6 applies, else (iii).
- State that C5 to C11 are evaluated in table order after C1 to C4, with C7 applying only
  when none of C5, C6 or C8 applies. Precedence by widest exposure gives the same result.
- Define P2 as "every step's target bits set". Any other fixed-bit difference is then
  judged at the image check under the rule above.
- Add S4 tests: a slot-2 key plus a flipped revision bit gives (i); a slot-2 key plus an
  unreadable revision row gives (i); C6 plus C8 gives (ii).
- Mirror this in S §4.4's evaluation-order sentence.

**R22-I2. The resume rule contradicts the spec, and as worded it runs the install's PD
boot before slot 1's key is valid (P:1383-1385; S:511-512; §10 M11 row P:2509).**
- P says: "A resumed run erases the explicit range and installs the image again before
  its next OTP write, whatever the prefix."
- S says: "A resumed run repeats steps 2 and 4, which write no OTP, and skips OTP writes
  already complete (*default*)". That means each step runs in its own place: erase, then
  the rest of the key step, then install and PD boot (step 4), then step 5.
- Take a prefix inside the key step (some of slot 1's rows written, valid bit clear).
  Under P's wording, the "next OTP write" is a key row, so the install, and with it
  step 4's PD boot check (S4's "image install and PD boot check", P:1346), runs before
  slot 1 is valid. Under secure boot, a fork-signed image does not boot with only slot 0
  valid. The PD boot fails, and P9 retires the board ("an install whose verify or PD boot
  keeps failing").
- Mimics never run the PD boot row (P:1458-1459), so P1's mimic tests cannot catch this.
  It would first show on a real board (S4's development board or S7b's #4), after an
  interruption during the key step.
- On the interpretive point: as worded, this is not sound, and it changes a rule beyond
  the ruling. The spec's *default* is the version to adopt.

Fix: replace the sentence with the spec's rule. A resumed run first erases the explicit
range (step 2), completes the incomplete OTP step, and then reinstalls and PD-boots the
image (step 4) in its fixed place, whatever the prefix. OTP writes already complete are
skipped. Then:
- add a P1 test: a prefix inside the key step resumes with the erase first and the
  install after the valid bit;
- correct the M11 fold row.

## Minor

**R22-M1 (RULE). `SECURE_BOOT_ENABLE` is classed fixed and attributed to 06:30Z, but the
ruling's list does not include it, and the plan, unlike the spec, does not mark it
pending (P:237, P:396, §9 P:1836-1877; S:427-428).**
- 06:30Z item 4 says: "Fixed bits are only the bits provisioning writes or must find
  empty". `SECURE_BOOT_ENABLE` is neither: provisioning must find it *set*.
- Keeping it fixed is the fail-safe reading. As a revision bit, a recorded revision with
  secure boot off would be provisioned, and the boot key and `DISABLE_OTP_BOOT` would then
  protect nothing. So on the interpretive point, the choice is sound on safety.
- But it is a rule beyond the ruling. The spec says "*pending* … stays fixed until Brian
  rules", while P's table cell cites "06:30Z" as if the ruling had decided it, and §9 has
  no item asking for that ruling (§10's I4 row does say "pending a ruling").

Fix:
- P:396: "fixed (must be found set; kept fixed pending Brian's ruling, since 06:30Z's list
  does not name it)".
- Make the same change at P:237.
- Add a §9 "asked now" item.

**R22-M2 (RULE). The page locks of pages 1 and 2 stay fixed even if provisioning has no
page-lock step (P:410, P:237-238).**
- 06:30Z makes "the locks it writes" fixed. If H0 finds that retail equals the provisioned
  value, provisioning writes no lock, and the ruling then makes pages 1 and 2 revision
  bits, like every other page.
- Keeping them fixed is stricter. A new retail batch with a different page-1 or page-2
  lock is then condemned (iii) at P6, where the ruling refuses it at P7. That is the
  honest-unit case owner I4 targeted.
- Pages 1 and 2 hold the key and boot-flag rows, so keeping them fixed may well be right.
  But the plan does not flag it as a choice for Brian.

Fix: either follow the ruling (the cell would say "fixed if provisioning writes them;
otherwise revision rows, with the script's `LOCKED_BY_PROVISIONING` emptied and every id
recomputed"), or keep them fixed and add the question to the §9 item from M1, naming the
P6/P7 consequence in risk 9's known limitation.

**R22-M3 (RULE). P7's definition of a white-label anomaly drops "buffer-cap overruns",
which 06:30Z names and the spec keeps (P:324-330, P:1429, §10 P:2497; S:653).**
- The ruling's list reads "not-clean, unreadable or uncorrectable walked rows, pointer
  into fixed rows, buffer-cap overruns".
- P §3b item 5 and row P7 omit the last. The fold row says the buffer table was dropped.
- S row P7 still lists "a buffer-cap overrun". S has also removed the boot-read subset
  (S fold row at S:2322), so it no longer defines the term.
- The two "one table" rows therefore differ in their condition, which is the drift
  06:30Z item 6 meant to stop. P7's Done-when has no overrun vector.

Fix: choose one of these.
- Keep the class. Define an overrun in §3b item 5 as a string definition whose character
  count exceeds the A4 boot ROM's buffer for its index. The R19-M1 fold row lists those
  caps with their sources (pico-bootrom-rp2350 c6cdb17), still pending H0. Add a refused
  vector, and add it to P7's list.
- Or ask Brian to confirm that the term is moot now that every walked row is hashed, and
  delete it from S row P7.

**R22-M4. "BOOTSEL not seen" has one A7 id for P8, C10 and C11, so A9 cannot tell C10's
"try again" from C11's Retired (P:1096, 1430, 1441-1442, A9 P:1177-1180, 1224-1226).**
- C11 changes the registry: Retired, plus the exposure question. C10 does not.
- Both rows end a check without a pass, so both are picks in the fixed menu (S:622-624).
  With one id, A9 either retires a seeded board on every transient C10 or never does.
  A9's test, "'BOOTSEL not seen' on a board with seeds records it Retired", reads as the
  first. That is fail-safe, but it makes C10 meaningless online and makes the ruling's
  "after the button route and cable steps" unenforced.
- Two more gaps:
  - When BOOTSEL is not seen, no CHIPID is read, so the plan should say how the pick
    names the engraver. For example, the user types the CHIPID and check characters
    from the check sheet.
  - Can a board Retired by C11 later return if an image check passes? The no-downgrade
    rule is silent on Retired becoming provisioned.

Fix:
- Give C11 its own A7 id, "BOOTSEL still not seen after the button route and cable
  steps".
- State that C10 makes no registry change.
- State how A9 binds the pick to a CHIPID.
- State that C11's Retired is final, or say when it is not.
- Mirror this in S's C10/C11 rows.

**R22-M5. A7's menu ids and S4's A7 id column are not the same enumerated set, so "S4's
rows equal A7's menu ids" cannot be checked (P:1084-1101, 1421-1442, 1486, A7 Done-when
P:1120).**
- A7's prose lists seven ids: Mismatch (i) to (iii), plus four of the menu's own rows.
- The column also holds "the CHIPID row" (C1), "the spec's benign rows" (C7, a plural
  with no count), "none" (P3, C9) and "—" (P1, P2).
- A7's (i) line attributes "an OTP state change on the same CHIPID between reads" to
  "S4 rows P4 and C5", but C5 has no between-reads case.

Fix:
- Give the column exact ids: one each for C1 and for each benign case of C7, or one C7
  id with a stated variant field.
- Use one spelling for "no pick".
- Make A7's list name every id in the column.
- Cite "P4" alone for the between-reads case.

**R22-M6. No-id form for P4 at the precheck (P:1099-1102, P:351-354, P:1426).**
- §3b says that "a fixed-bit fault condemns before the id is computed (S4 rows P4, P6).
  Every no-id case uses A7's CHIPID-only form."
- But A7's list of no-id rows is "P6 and C2, and P7 for an unreadable walked row". It
  omits P4.
- P4 at the re-reads (steps 3 and 5) does have an id, from the precheck.
- The implementer cannot tell what P4 shows at the precheck. A9's "each condemned no-id
  case" test does not list it either.

Fix: add "P4 at the precheck" to A7's no-id list and to its test. Also state that P4 at a
re-read shows the precheck's id.

**R22-M7. S4's "Order" paragraph leaves out the erase, and the order sentence leaves out
C10 (P:1358-1372).**
- The order goes "CHIPID read; the precheck; then the provisioning writes …: the slot-1
  key rows; …; the image install". The explicit-range erase (spec step 2, row P5) is never
  placed, so R22-I2's resume fix has nothing to cite.
- "The precheck reads every row first, then evaluates P3 to P7": P3 is a re-read row and
  never applies at the precheck itself.
- C10 (BOOTSEL not seen) must come before C1, since nothing can be read without BOOTSEL.

Fix:
- Insert "the erase (step 2)" before the key rows.
- Write "evaluates P4 to P7 (P3 and P4 again at each re-read)".
- Add "C10 first, since nothing is read without BOOTSEL".
- Mirror the order sentence in S:625-627.

**R22-M8. The board for S4's real-board run is no longer named, and #1 or #3 may be the
only candidates (P:1749-1772, S4 Depends P:1480-1484, Done-when P:1494-1496).**
- Draft 8 before the fold said "#2 if it is". Now any development board with a recorded
  id qualifies.
- After E3b, #1 holds the key, its valid bit and `DISABLE_OTP_BOOT`. With no page-lock
  step, that is a complete sequence, so P2 sends it straight to the image check. Its
  install, PD boot row and provisioning writes are never run, which S4's Done-when
  requires ("the PD boot row proved on the development board above; then that board
  provisioned").
- §7 keeps #3 "untouched … as the reserve". If the two matching boards are #1 and #3,
  the plan cannot proceed as written.

Fix: in §7 and S4, name the run's board: "#2 if its id is recorded; otherwise #3, which
then stops being the reserve; never #1 after E3b, unless a page-lock step leaves it a
prefix; otherwise the bought sealed unit". Then say which board is the reserve.

**R22-M9. A9 has no test that "condemned is terminal" also refuses non-downgrade records
(A9 P:1160-1163, Done-when P:1221-1223).**
- The tests cover a refused or unprovisioned record arriving on a condemned, provisioned,
  Retired or seeded CHIPID.
- Nothing tests that a later Retired or provisioned record, or C4's "id noted", is refused
  on a condemned CHIPID.
- 06:30Z item 2 says "condemned is terminal", and that covers every state.

Fix: add a test that any record other than a further condemned outcome is rejected on a
CHIPID recorded condemned.

## Nit

- **R22-N1.** E4b: "Only F9b, and S7, wait on E4b" (P:879-880). S7b also depends on E4b
  (P:1531, §6). Add S7b.
- **R22-N2.** §0's spec row says the 06:30Z spec side is "folded in the working tree after
  draft 22" (P:53). It is committed at 15a4b54. Name the commit.
- **R22-N3.** §3b says "A row of the table below that is not a walked row and that the
  host cannot read leaves no id" (P:350-351). Slots 1 to 3 and the page locks of pages 1
  and 2 are rows of that table, but they are outside the id's row set. Write "a row of the
  id's row set (item 4)", as the script's docstring does.
- **R22-N4.** S's owner-read preamble says "The rehearsal key condemned as (i) (plan P2)"
  (S:2302). S4 row P2 is now the complete sequence. Write "(plan trigger p2; rows P4 and
  C5)".
- **R22-N5.** The retail-mimic preparation writes "slot 0's key hash with its valid bit"
  as one of "that id's revision rows" (P:1448-1449). Slot 0's `KEY_VALID` bit is a fixed
  bit that the preparation writes with the retail fixed rows. Move the valid bit to that
  clause.
- **R22-N6.** C8's "any OTP row it cannot read" (P:1439; S:663) overlaps C2's "a revision
  row it cannot read". The order resolves it, but under "each rule stated once" C8 should
  read "any other OTP row it cannot read (fixed-only rows; C2 takes revision rows)".

## The interpretive points

| Point | Verdict |
|---|---|
| `SECURE_BOOT_ENABLE` kept fixed (must be found set) | Sound on safety; RULE. Needs Brian's ruling and the *pending* mark the spec has (R22-M1) |
| Pages 1 and 2 locks fixed even with no page-lock step | RULE: stricter than 06:30Z's "the locks it writes"; flag it for Brian (R22-M2) |
| An unreadable non-walked row at the precheck still condemns (iii) (P6) | Sound. 04:55Z R32-M5 keeps unreadable §3b revision rows condemned. 06:30Z's simplification covers only white-label anomalies, and R20-M1 makes the address row a plain revision row when it is not walked (V20) |
| Resume erases and reinstalls before the next OTP write | Unsound as worded; RULE. Contradicts the spec's *default* and PD-boots before slot 1 is valid (R22-I2) |
| A key in slot 2 or 3 is (i) | Sound: 04:40Z part D (any key fault is (i)); 04:15Z item 2 (rogue key) |
| No precedence among C5 to C8 when several apply | Unsound: the sub-id, and so the exposure, depends on it; needs a rule (R22-I1) |
| Mimic verdicts in a separate signet profile | Sound: 06:30Z allows "define … or drop it"; dropping the feature and isolating the verdicts in a separate profile keeps #4's entry clean |

## Notes (no finding)

- "Every table row provoked" is achievable as the table is written. Each row has a mimic
  or injection test, apart from the online halves of C3, C4 and C11, which A9 tests. P5's
  refused range is provokable through a partition table or an injected refusal. C5's p2
  case runs in the production profile on a spoofed, unlisted CHIPID.
- Erratum 7, §3a, A7, A9, risk 9, §7 and §9 item 10 now cite row ids. Apart from the
  items above, I found no restatement that conflicts with the table.

Tally: 0C/2I/9M/6N
