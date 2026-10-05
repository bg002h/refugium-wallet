# Plan review R12 (re-check of draft 8, 7912ec7)

Tally: 0C/2I/5M/7N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 7912ec7, diff from 529fc08. Checked
against the UI brainstorm rulings 2026-10-05 04:00Z and 04:15Z (scratchpad copies
`ruling-0400.md` and `ruling-0415.md`), `PLAN-R11.md`, `UI-R24-fold-check.md`, and UI spec
draft 22 (§4.4, §4.6.2, §8, §13). Not re-raised (already with the owner): the A7 id for the
retired-key outcome, and how the precheck treats a retired key with its valid bit set.

## What holds

- S7b exists, is irreversible with a go-ahead naming #4's CHIPID and each step, and has a
  §6 row (S7, E4b, H0). R2 and R3 depend on it. S4's Depends and Done-when no longer
  include the #4 run. §6 has no cycle: S7b's inputs are S7 (S3, U4 and through U4 S4),
  E4b and H0, and nothing upstream of S7 depends on S7b. The long pole, risks 2, 14 and
  15, and the §7 board table name S7b.
- S4 prefix rule: per-row-write granularity, partial copies included, the
  resumable-step rule, the fixed order (key rows, `KEY_VALID`, image install,
  `DISABLE_OTP_BOOT` x3, Advanced `KEY_INVALID`, page locks only where provisioned
  differs from retail), "pinned hash with valid bit set = step done" (stated as widening
  03:51Z on purpose), "set valid bit with other key rows = sub-id (i)", "complete
  sequence goes to the image check". All match ruling 04:15Z item 3 and spec §4.4
  step 1, step 3 and step 5. The Done-when rows cover each one.
- A7: three sub-ids with their own ids, "not sure" maps to (i), with a test. There are
  separate rows for "pair unknown" and "BOOTSEL not seen". A9 lists the sub-id exposure
  rules.
- §3b: unclassified bits are revision bits. The 04:15Z citation is on every formerly
  fail-closed row. The `otp_data.h` source is marked *inferred*, and the datasheet check
  is moved into H0's Done-when.
- H0: #1 to #3 qualify. When reads disagree, a third sealed unit is read, then Brian
  rules. #4's first read is on the offline computer, with the pinned picotool and
  BOOTSEL by the button.
- S3 and erratum 12: the signed manifest carries the pinned key hash, the retired-key
  list and the reference data. Tamper tests cover the key hash, the list and the
  reference data. The superset test is present.
- E4a points "rotation" at the retired-key list and §9 item 15. §9 item 15 is filed under
  "Deferred past v1", which matches spec §13.
- R2 says that #4 runs only the passing path and non-destructive refusals.
- External facts spot-checked:
  - `otp_data.h` (local copy of pico-sdk 079c6f3): `CRIT0` is 0x038 (`ARM_DISABLE` bit 0,
    `RISCV_DISABLE` bit 1). `BOOT_FLAGS0` and its copies `_R1` and `_R2` are
    0x048/0x049/0x04a. `DISABLE_OTP_BOOT` is bit 13 and `ENABLE_OTP_BOOT` is bit 14.
    `KEY_INVALID` is bits 11:8 and `DOUBLE_TAP` is bit 19. The boot keys run 0x080 to
    0x0bf. `FLASH_DEVINFO` is 0x054, `USB_WHITE_LABEL_ADDR` is 0x05c and `PAGE0_LOCK1` is
    0xf81. The header says only "AUTOMATICALLY GENERATED", so marking it *inferred* is
    correct.
  - picotool README (raspberrypi/picotool master), fetched: the `otp` commands write RP2350
    OTP on a device selected in BOOTSEL, and "once a bit has been changed from 0 to 1, it
    cannot be changed back". This supports both new claims: "a host in BOOTSEL can write
    OTP" and "OTP bits only go 0 to 1".

## Important

**R12-I1. S4 still states the retired fail-closed rule.** Location: S4, lines 970 to 976.
S4 says "classed per bit in §3b, where any bit not yet classified is fixed at its retail
value (UI brainstorm ruling 2026-10-05 04:00Z)". Its revision-row list is still the old
one ("`USB_BOOT_FLAGS`, … `FLASH_DEVINFO`, and any `CRIT1` bits provisioning leaves
alone"). Ruling 04:15Z item 4 replaces 04:00Z's fail-closed default. §3b (line 226), the
§3a row (line 217) and spec §4.4 all say that unclassified bits are revision bits. S4 is
the phase the implementer builds from. Taken as written, it makes `CRIT0`, most of
`BOOT_FLAGS0` and part of `BOOT_FLAGS1` fixed at retail. A new retail revision would then
be condemned at the precheck instead of refused as an unrecorded pair, which is the exact
outcome R11-M6 and the ruling removed. The R11-M6 fold row claims "§3b, §3a" and does not
name S4, so this sentence was missed. Fix:
- replace the clause with 04:15Z's rule;
- add "and every bit not otherwise classified (§3b)" to S4's revision-row list.

**R12-I2. S7 has no gate requiring #4's pair in its reference data.** Locations: S7
Depends (line 1141), S7b Depends (line 1151), and the R10-M9 fold row. S7b depends on
"H0 (#4's pair recorded in S7's reference data)". That condition is about what S7
contains, and S7 is signed under the release key, which is irreversible. Before draft 8,
S4's Depends carried "the run under the release, #4's pair recorded". That edge was
dropped with the #4 run, and nothing moved it onto S7. S7 depends on H0 only through S4,
and S4's Depends now asks only for "a real SeedHammer's pair recorded". If #4's pair is
not one of #1 to #3's and its second read (or the third, on disagreement) is still
pending when S7 is signed:
- S7b's precheck answers "cannot check this board revision yet";
- R2 and R3 are blocked until a second irreversible S7 signing.

Fix: add to S7's Depends and Done-when "#4's pair recorded and present in the release's
reference data (H0)". Leave S7b's H0 edge as the check that it is there.

## Minor

**R12-M1. The sub-id exposure rule is folded only half-way, so S4 and A9 contradict
spec draft 22.**
- In A9 (lines 803 to 815), the new sub-id text is followed by the unchanged 04:00Z
  sentence: "whenever the user records a condemned outcome for a CHIPID, the app asks the
  exposure question if so". S4 (lines 1019 to 1023) carries only the old sentence.
- Spec §4.4 "Retired" (draft 22) now says that when the CHIPID has taken seeds, the app
  "handles exposure by the OTP-mismatch row's sub-id: (i) and (ii) by their own rule,
  (iii) by the exposure question". Otherwise it records the engraver condemned without
  asking.
- As written, the plan asks the exposure question for (i) and (ii) as well. That
  contradicts "(i) decides exposure by itself" (ruling 04:15Z item 2).

Fix: reword both places to the spec's form.

**R12-M2. S4's Done-when on a foreign slot-1 hash ignores the retired-key list.** Lines
1106 to 1109 say: "a board whose slot 1 holds a hash other than the one the release pins
condemned (at the precheck, and at the image check by the OTP-mismatch row …)". At the
image check, a hash on the release's retired list is retired, not condemned (ruling 04:15Z
item 5; S4 line 1038; spec §4.4 sub-id (i): "neither the pinned key nor one the release
retires"). A later row in the same Done-when ("an engraver with a retired key retired at
the image check") contradicts this one. Fix: qualify the row as "other than the pinned
one and not on the release's retired list", and name sub-id (i).

**R12-M3. §9 item 13 does not list S7b's OTP writes.** §9 item 13 (line 1460) lists
"OTP writes (E3b, S4, R2, R3)". S7b is now the irreversible OTP phase for #4, under a
typed go-ahead naming its CHIPID and each step. Also, R2's "OTP steps under Brian's typed
go-ahead" (line 1252) no longer has an OTP write on #4 to cover: #4 is provisioned in S7b,
and the mimic burns fall under §9 item 5. The R11-I1 fold row does not claim §9, but the
list is now incomplete. Fix: add S7b to item 13, and say what R2's OTP go-ahead covers, or
drop it.

**R12-M4. Buying the third sealed unit is in no plan or decision list.** H0 now reads a
third sealed unit when two reads disagree, and Brian rules if that does not settle it
(ruling 04:15Z item 4). None of the following say this:
- the §7 board table (line 1375: "A second new sealed SeedHammer is bought only if …");
- §9 item 10 ("a second new sealed unit is bought if …");
- risk 2;
- H0's Done-when, whose pending list names only "#4's read, or the second new sealed
  unit".

The "only if" in §7 contradicts the new rule outright. Fix: add "or a third if two reads
disagree, then Brian's ruling" to all four. A pending third read, or a pending ruling,
also blocks S7 (R12-I2).

**R12-M5. R2's condemned step-7 outcomes on "a mimic" have no route as written.** R2
(lines 1229 to 1232 and 1236) puts condemned step-7 outcomes on "a mimic or the
emulator". This is a fold of ruling 04:15Z item 6. The step-7 condemned outcome is a
substituted plate found by the spot-check, and it is recorded against the engraver's
CHIPID in A9's registry. A mimic cannot take seeds or engrave under S7's release:
- S4's production profile refuses a listed CHIPID at its first row;
- it gives that board no registry entry.

R2 says how the image-check rows run on a mimic (a `rehearsal` test build, since S7's
release refuses listed CHIPIDs). It says nothing for step 7. Fix: state the route, for
example:
- the A9 registry and spot-check run against a mimic CHIPID in a `rehearsal` test build;
- or the emulator.

Also state that a condemned verdict is never recorded against #4's CHIPID, since that
would make it unusable for R3.

## Nits

**R12-N1.** S4 line 1042: a sentence starts in lower case ("the menu's own rows are …").
It also cites only 04:00Z, but the "BOOTSEL not seen" row with its own id comes from the
R11-M5 fold and A7.

**R12-N2.** Superseded fold rows are not marked, which is the same class as R11-N1:
- R10-M3 ("unclassified bits fail-closed", line 1806) is superseded by R11-M6;
- R10-M9 ("S4 Depends: the run under the release needs #4's pair recorded", line 1812)
  is superseded by R11-I1/S7b.

**R12-N3.** §3b page-lock row (line 256): "the retail value (0x040404)" is retail `LOCK1`
for OTP pages 1 and 2 only (spec §4.4: "retail: `LOCK1` 0x040404, `LOCK0` 0"). The row
covers `LOCK0` and `LOCK1` of all 64 pages. Say "pages 1 and 2's `LOCK1`" and give
`LOCK0` 0.

**R12-N4.** These add to the known open question on the retired-key outcome:
- A9's registry states (provisioned, retired, condemned, unprovisioned) give "retired"
  only one meaning. S4 line 1016 says "a retired board may still engrave public plates",
  but a retired-key engraver engraves none. The registry needs to tell the two apart, or
  the step-6 engraving gate cannot apply the difference.
- The image check's order between the retired-key row and "pair unknown to this release"
  is unstated. (b) is stated to come first.

**R12-N5.** §6's S7b row omits "Brian", while R3 and R4 list him for their typed
go-aheads. S7 and S4 also omit him, so the convention is mixed. Either add him to every
irreversible row or to none.

**R12-N6.** Risk 4 ("OTP steps are irreversible and untested on SeedHammer (E3b, S4)")
does not name S7b, the first OTP run under the v1 key.

**R12-N7.** This is a residual that follows from the ruling, not a fold error. Revision
bits are keyed by the pair (silicon revision, white-label board version). A new
production run that changes an unclassified bit (for example a `CRIT1` glitch bit or a
`BOOT_FLAGS0` bit) without changing the white-label board version stays on a recorded
pair. The precheck then condemns it as a revision-row mismatch, while ruling 04:15Z item
4 says that such a unit is "an unrecorded pair, refused". Consider stating this residual
in §8, or in H0's notes, so that a condemned honest retail unit is recognised.

## Findings list

- R12-I1 S4 lines 970 to 976 still state 04:00Z's fail-closed rule and the old revision-row list.
- R12-I2 S7 is signed without a gate requiring #4's pair in its reference data; the gate was lost with the S4 edge.
- R12-M1 S4 and A9 still "ask the exposure question" for every condemned outcome; spec draft 22 handles exposure by sub-id.
- R12-M2 S4's Done-when condemns any non-pinned slot-1 hash at the image check, contradicting the retired-key list.
- R12-M3 §9 item 13 omits S7b's OTP writes; R2's OTP go-ahead covers nothing on #4.
- R12-M4 The third sealed unit and Brian's ruling are missing from §7, §9 item 10, risk 2 and H0's pending list.
- R12-M5 R2's step-7 condemned outcomes on a mimic have no stated route.
- R12-N1 S4 sentence starts in lower case and has a thin citation.
- R12-N2 R10-M3 and R10-M9 fold rows are not marked superseded.
- R12-N3 §3b's 0x040404 is pages 1 and 2's `LOCK1` only.
- R12-N4 Registry "retired" has two meanings; the retired-key row's order against pair-unknown is unstated (adds to the known open question).
- R12-N5 §6 S7b row omits Brian (mixed convention).
- R12-N6 Risk 4 omits S7b.
- R12-N7 Residual: a revision-bit change without a white-label change condemns honest units.
