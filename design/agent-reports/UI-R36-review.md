# UI spec review R36 (full review of DRAFT 22 at 261d588)

Scope: the whole of `design/SPEC_ui_refugium_wallet.md` (S) at 261d588 (branch
claude/project-thread-rcj081). Checked against:
- `UI-R35-review.md` and `PLAN-R22.md`;
- the UI brainstorm rulings 2026-10-05 06:30Z, 06:45Z (with its point-3 clarification)
  and 06:55Z, the earlier rulings, and `RULINGS-0440Z-0455Z-verbatim.md`;
- `git diff 15a4b54 261d588`;
- the plan `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 261d588: §3b, H0, A7, A9, S4
  (Order paragraph and outcome table) and S5.

Read-only, except for this report.

## Summary

The fold is complete at the level of the §15 table:
- Every R35 finding (I1 to I5, M1 to M11, N1 to N6) has a row.
- So do the spec-side items of plan R22 (I1, I2, M1 to M4, M6, M7, N4, N6) and each of
  06:45Z #1 to #7 (including the point-3 clarification) and 06:55Z A to F.
- The severity order is stated once, above the table. P6 and P7 carry 06:55Z C's
  page-lock split. `SECURE_BOOT_ENABLE` is a named fixed bit, no longer *pending*.
  "Buffer-cap overrun" is gone from every rule; it survives only in history rows.

Table integrity:
- Every pipe-table row outside the outcome table and §15 is byte-identical to 15a4b54,
  with three exceptions, each intended: the §8 step 6 cell (pointer text only: "§4.4
  rows C10 and C11"), and the R18-M8 and 04:30Z item 7 history rows (03:07Z changed to
  03:10Z).
- Every table has a consistent column count (scripted check).

Two Important gaps remain:
1. **"Has taken seeds" can be missing when it matters.** Seeds are marked only when a
   session's code is typed, and that happens at the end of the session. An interrupted
   first session, followed by a condemned resume check, therefore skips exposure.
2. **The disposal rule ("destroy its flash chip") does not cover OTP.** Firmware can write
   OTP, so a bad image can keep seeds there.

The remaining findings are mostly about precedence edges and where the spec and the plan
diverge.

## Judgements requested

| Item | Verdict |
|---|---|
| Severity order ranks outcomes; C7 and C9 decide only when no condemning row applies (S:658-664) | **Sound** for the condemning rows. It follows 06:55Z A verbatim and is fail-safe. Three gaps remain (R36-M1): C4 is ranked but left out of the evaluated set "C2, C3 and C5 to C9"; neither C4 against C7/C9 nor C7 against C9 is ordered; and "retired" is ranked although no row in the set retires (N1). The plan fills the first two ("every row from C2 to C9 … C7 and C9 … before C4", P:1425-1431), so the documents disagree. |
| Codeless checks type the id alone but do not reset exposure windows (S:641-650) | **Sound.** This is 06:55Z B and E as written, and it is fail-safe: a window can only widen. A codeless check still catches C3 online. One clarity gap: the user is not told which check counts as "passing" (R36-M10). |
| C11 has its own Retired text (*default*) and is disposed of by destroying the flash chip (S:703, 710-715) | **Text and terminality: sound.** They are consistent with 06:30Z #3 ("no seeds, no plates"), the custody rule's unreachable exit, and P A9 and S4 C11. **Disposal: unsound** (R36-I2): the flash chip is not the only place a bad image can keep seeds, and this applies to Condemned too. "Kept as an ms1 plate is" is ambiguous (R36-M9). |
| P7's "page whose lock differs from the retail value" for pages provisioning never writes (S:690) | **Sound in effect.** The board has no seeds, so a refusal costs nothing, and it is ruled (06:55Z C). But the spec never defines "retail value" for a lock that is a revision bit. The plan does (H0's read across recorded retail units, P:351-356), and the definition breaks if two recorded revisions differ there. The outcome when the lock row itself cannot be read is not defined. The plan's P6 also condemns a fixed row under a non-retail lock, which the spec refuses (R36-M4). P7's Outcome cell does not give the permanence of this cause (R36-M5). |
| History rows: 03:07Z edited to 03:10Z in place in §15; the plan keeps its history rows (S:2414; P:2596) | **Acceptable**, since 06:45Z #7 says "align drafts to the log's time", and a citation alias is not a content change. But the documents now follow different conventions, and the mechanical replacement made the owner M5 row read "the 03:10Z/03:10 spelling", which no longer means anything (R36-N2). |

## Important

**R36-I1 (RULE). An interrupted first session, followed by a condemned resume check,
loses its exposure handling. Seeds are marked as taken only when a code is typed, and
the code is typed only at the end of the session.**
- S:643-644 and 06:55Z B: "Typing a session's code marks the CHIPID as having taken
  seeds".
- §4.6.3 item 9 (S:1253-1257) has the code typed after the session, accepted after the
  "SeedHammer powered off" tick.
- A Resume gets a new session number and a new image check (S:574-576, 622-624). Nothing
  requires the stopped session's code before that.
- Exposure applies "only when the registry shows the CHIPID has taken seeds; otherwise
  the outcome is recorded without asking" (S:664-666).
- Scenario: session 1's check passes, and seeds are typed and engraved. The sitting
  stops before the result is typed. Resume (session 2): its image check finds C5 (a
  rogue key).
  - The registry shows no seeds, so the board is recorded condemned with no exposure.
  - §4.6.3's resume then keeps every seed "on a signer" or "already engraved"
    (S:1259-1263). The seeds a re-keyed board saw go to mint.
- The same happens when session 1's code is lost and the "lost code" re-check
  (S:629-637) condemns.
- P A9 (P:1199-1203) has the same rule.

Fix (needs a ruling, since it goes beyond 06:55Z B). Either:
- (a) the online app marks the CHIPID as having taken seeds when it issues a session
  number for it (Start or Resume). This over-marks a session whose check failed, which
  only adds an exposure question; or
- (b) a Resume, or any later outcome entry for that CHIPID, first asks for the stopped
  session's code. Without it, the stopped session is asked "Did the SeedHammer take any
  seed in session N?", where "Yes" and "I don't know" mark seeds taken.

Mirror the choice in P A9 with a test.

**R36-I2 (RULE/*default*). The disposal and custody-exit rules protect only the flash
chip. A bad image's firmware can also keep seeds in the RP2350's OTP.**
- Where the rule appears:
  - S:370: "destroyed (its flash chip)";
  - the Condemned text (S:705-706) and C11's Retired text (S:713-714): "destroy its
    flash chip";
  - the custody exit: "or that release has erased its flash" (S:366-367), and §10.1
    S:1794-1797: "can keep them in its flash … checks or erases it".
- Why that is not enough:
  - The RP2350's OTP is writable by Secure firmware (the boot ROM's OTP access) on any
    page provisioning does not lock. Provisioning locks only pages 1 and 2.
  - A few user rows hold a set's seeds, and a page lock can then hide them.
- The custody rule's own premise is that "a bad image can re-key the engraver"
  (S:1793-1796). So a disposed board whose flash chip is destroyed, or a board handed on
  after its flash was erased, may still carry every seed.
- This matters most for (iii) or C11 answered "No", where nothing is moved.
- An honest later image check would see changed revision rows (C8 or C2). An erase alone
  does not clear OTP.

Fix (*default*, confirm with Brian):
- "Destroy its control board (the RP2350 chip, whose OTP its firmware can write, and the
  flash chip)" in S:370, S:705-706 and S:713-714.
- The custody exit becomes "an image check from a later, independently obtained release
  passes on it". Drop "or erased its flash", or make it "erased its flash and passed that
  release's image check".
- §10.1 S:1794: "in its flash or its OTP".
- Mirror in P A9 and S4 C11 ("disposed of by destroying its flash chip", P:1182-1183,
  P:1504).

## Minor

**R36-M1. C4's place in the severity order is undefined in the spec and differs from the
plan.**
- S:660-663: "among C2, C3 and C5 to C9 every row that applies is found … then revision
  unknown (C4); a row that condemns nothing (C7, C9) decides only when no condemning row
  applies".
- C4 is ranked but is not among the rows evaluated, so an implementation may stop at C4
  without looking for C5. C4 (no verdict) against C7 (which asks the exposure question)
  is not ordered either.
- P S4 "Order" (P:1425-1431) evaluates "every row from C2 to C9" and puts C7 and C9
  "before C4".
- Whether C7 or C9 decides when both apply is unstated, although both actions are needed.

Fix: in S:660 write "among C2 to C9 every row that applies is found". Add "C7 and C9
decide before C4, and when both apply both are shown (install the pinned image, write the
wipe payload, then check again)", as in the plan.

**R36-M2. "Every exposure window starts at the last such check" (S:649-650) contradicts
(i).** Sub-id (i) is "every seed since provisioning" (P4, C5; S:687, 697), and 06:55Z B
defines only where a "last passing check" window starts. Fix: "every exposure window
that counts from the last passing check (rows P5, C6, C7, C11 and the exposure question)
starts at the last such check, or at provisioning if there is none". P A9 (P:1208) words
this correctly ("a 'passing check' for every exposure window is…").

**R36-M3 (RULE). The page-lock step for pages 1 and 2 is removed in the spec but must be
added in the plan, in the same case.**
- S:552-554 keeps 04:15Z: "if plan H0 confirms their retail values equal the provisioned
  ones, this step is removed".
- S:555-557 adds a spec change only "if H0 finds the sequence has no lock step where one
  is needed".
- P §3b (P:423) and H0 (P:673-676) read 06:45Z #2 as "if H0 finds that provisioning has
  no page-lock step (the retail values equal the provisioned ones) … a spec change adding
  the lock step is filed", and say this "replaces 04:15Z's removal of the step". P:1411
  says "if H0 finds no page-lock step is needed, a spec change adding one is filed".
- So for the same H0 finding the spec drops the step and the plan files a change to
  add one. That implies provisioned locks stricter than retail.

Fix: ask what 06:45Z #2's "has no page-lock step" means. Then either delete S:553-554's
removal clause and say it is replaced, or change the plan's parenthetical and P:1411.

**R36-M4. P6 and P7: the spec leaves the "retail value" of a revision-bit lock undefined,
and spec and plan split differently on a fixed row under a non-retail lock.**
- **Undefined value.**
  - Pages provisioning never writes have revision-bit locks with no retail value in §4.4
    (S:457-461); only pages 1 and 2 have one (S:449-451).
  - The plan defines it as "H0's read of it on the retail units recorded so far (pending
    H0; the vectors take 0)" (P:353-355). That is undefined once two recorded revisions
    differ on a lock.
- **The lock row itself.** For page p the lock rows are 0xf80+2p and 0xf81+2p; pages 1
  and 2's fixed locks sit in page 62, whose own lock is a revision bit. If that lock row
  cannot be read, neither document says whether the case is P6 or P7.
- **Fixed rows.**
  - The spec's P6 condemns a fixed-bit row only when it is unreadable "under its page's
    retail lock". Otherwise it falls to P7 (refused), which is 06:55Z C taken literally.
  - P S4 P6 (P:1490) condemns "a fixed row the host cannot read" whatever the lock, and
    restricts P7's lock case to "a row of the id's row set".
  - They differ for the page-1/2 lock rows (0xf82 to 0xf85) under a changed page-62
    lock. Whether such a lock can hide those rows is pending H0.

Fix:
- Have §4.4 define a revision-bit lock's retail value: one value per page, recorded in
  §3b from H0. If recorded revisions differ, a spec change before S4.
- State that an unreadable lock row is P6 (fail-safe). An unreadable page-62 lock row
  means the page-1/2 fixed lock rows cannot be read.
- Align the plan's P6 and P7 with the spec (06:55Z C is the later ruling), or ask Brian
  whether 06:45Z #3's "holding fixed bits … condemns" survives for a lock that differs.

**R36-M5. P7's Outcome cell gives no permanence for the lock cause.** S:690's Outcome
reads "permanent for a white-label anomaly; for an id with no record, until a later
release records it". A row unreadable under a different lock has no id, so no later
release can record it. The user cell treats every other cause as permanent, but the
Outcome cell does not. Fix: "permanent for a white-label anomaly or an unreadable row".

**R36-M6. "Every matching sub-id is recorded on the entry" (S:663-664) has no input
path.**
- The offline row "shows the sub-id by name" (singular), and the online menu "asks for
  it" (S:678-679).
- With C5 and C8 both applying, nothing says the offline screen lists both, or that the
  online pick can carry more than one.

Fix: the offline row names every matching sub-id, most severe first. The online menu
takes the most severe as the pick, and each further sub-id as an extra tick from the
same fixed menu. Mirror in P A7 and A9.

**R36-M7. The registry's move to "provisioned" is never defined, and the new refusal rule
depends on it.**
- S:420-422: the online app "refuses an image-check result for a CHIPID it does not hold
  as provisioned".
- Yet no sentence says when a CHIPID becomes provisioned:
  - The user types the CHIPID and id "at provisioning" (S:394-397), when the precheck
    shows them, before any write.
  - Step 6's pass, which "ends provisioning", is never reported online ("There is no
    provisioning code or gate", S:562).
- Holders' engravers are only "reported" (S:349-351), yet their typed ids are compared
  under rows C3 and C4.
- Taken literally, the rule also refuses a condemned outcome for an unknown CHIPID, so
  the board never gets a terminal record.

Fix:
- An entry typed from a P1 precheck, or a holder's verified report, is recorded as
  provisioned. A later P5 or P9 changes it.
- The refusal applies to passing and C4 results only. A condemned outcome for any CHIPID
  is recorded condemned.

Mirror in P A9 (P:1190-1193).

**R36-M8. The optional `KEY_INVALID` leaves "complete sequence" and the image check's
expected value undefined.**
- P2 is "every bit of provisioning's writes is set" (S:515-516, 685), and Advanced
  `KEY_INVALID` is one of those writes "only if chosen" (S:522-523).
- Suppose an honest board was provisioned without the hardening and a later run has it
  chosen. The board is not complete, and with its page locks written after a clear
  `KEY_INVALID`, the precheck sees an out-of-order state. That is P6, and an honest board
  is condemned.
- The image check expects `KEY_INVALID` 0xC "with the Advanced hardening" (S:455-456),
  but nothing records per board whether it was chosen.

Fix:
- The complete sequence is every mandatory write, with `KEY_INVALID` clear or 0xC.
- The image check accepts either value, since OTP cannot go from 0xC back to clear.
- Mirror in P §3b's `KEY_INVALID` row and S4.

**R36-M9. C11's custody wording can be read as "keep it with the ms1 plates."** S:715
reads "until disposal it is kept as an ms1 plate is". The custody rule is "at least as
carefully as an ms1 plate, and never where one of the set's ms1 plates is kept"
(S:363-364), and the Condemned text says "keep it away from the ms1 plates". Fix: "until
disposal it is kept at least as carefully as an ms1 plate, never where one is kept".

**R36-M10. The exposure question refers to a "last passing check" the user cannot
identify.** Online, a passing check is one whose code and typed id were both accepted
(S:648-650). Codeless checks, and checks whose results were never typed, do not count.
The question asks about "any session since the last passing check" (S:671-673), and a
user will count a codeless check they ran. Fix: the online app names that check in the
question, by session number and date (or "since provisioning, <date>"). Mirror in P A9.

**R36-M11. P8 assumes a new board.** P8's Exposure cell is "None (no seeds)" (S:691).
06:30Z #3 is stated for any board that has taken seeds. If a user runs provisioning on an
engraver that has taken seeds, a re-run the spec now routes to the image check (P2), and
BOOTSEL never answers, the result is P8. Nothing is recorded, and there is no Retired
outcome and no exposure question. Fix: P8's cell adds "if this SeedHammer has already
taken seeds, report it online as C11 (row C11)". The guide says the same.

## Nit

**R36-N1.** "Then retired" in the severity order (S:661) ranks an outcome that no row in
"C2, C3 and C5 to C9" produces. C11, the only image-check retirement, reads nothing.
Either drop "retired" or say it orders C11 against a later entry for the same CHIPID.
The plan has the same wording.

**R36-N2.** Because of the in-place 03:07Z to 03:10Z edit, the owner M5 row (S:2363) now
reads "… and the 03:10Z/03:10 spelling", which no longer means anything. The plan kept
its history rows and added a note instead (P:2596). Restore that one cell to "03:07Z/03:10",
the question it recorded. Then state in the 06:45Z #7 row that the spec's history rows
were aliased and the plan's were not.

**R36-N3.** The pass outcome is not stated once as such. The plan says "A board none of
whose C rows applies passes the image check: seeds may be typed and the code is shown"
(P:1432-1433). Add the same sentence above the spec's table.

**R36-N4.** Small cross-document differences in the outcome rows:
- P S4 C10 and C11 (P:1503-1504) and S5 name only "a payload write", while the spec says
  "a payload write or wipe".
- P P9 (P:1492) omits the spec's "`KEY_VALID` bit" (R35-N3).
- The spec's C11 does not say how the online app identifies the engraver when nothing
  was read. The plan's A7 cell does: by the CHIPID and revision id from the check sheet,
  with their check characters.

Align each.

**R36-N5.** Superseded history is only partly marked:
- The owner M13 row's Fold cell (S:2367) still lists "a buffer-cap overrun" as part of
  the rule. Its label notes the drop, which is enough.
- The "06:30Z CHIPID-only form" row (S:2370, "rows P6, P7 and C2") is superseded by
  R35-M4, but the R35 preamble (S:2377-2379) names only the secure-boot, precheck-order
  and buffer-cap rows as superseded. Add it.

**R36-N6.** A P9-Retired board "may still engrave public plates" (S:710-711). But each
payload cycle needs an image check when the unit left custody "since its last passing
image check" (S:769-770, 577). A P9 board never had a passing check, and it cannot pass
one (its fixed bits are not provisioned, so C5 or C8). State that a P9 board engraves
public plates only while it stays in the user's custody, or that the custody check does
not apply to it.

Tally: 0C/2I/11M/6N
