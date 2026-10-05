# UI spec fold check R29 (re-check of draft 22, 3ccea43)

Reviewer: independent adversarial re-check. Scope: `design/SPEC_ui_refugium_wallet.md` at
3ccea43 (UI spec draft 22), the fold of R28 (`UI-R28-fold-check.md`), plan review R15's
N1 (`PLAN-R15.md`) and the UI brainstorm ruling 2026-10-05 04:55Z (with the 04:40Z ruling
and its refinement as background), diffed against 1bb7207; tables compared with 1bb7207;
agreement with `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 3ccea43 (§3b, H0, S3, S4,
S7, A7, A9). Line numbers are the spec at 3ccea43 (the working tree is identical) unless
marked "plan".

## 1. Fold completeness

| Input | Spec text | §15 R28 row | Verdict |
|---|---|---|---|
| R28-M1 | L445-453 "for an id with no record, until a record arrives"; "A known id whose revision rows differ ... stays unprovisioned under every release"; Failures L594-597 | L2257 | OK |
| R28-M2 | Steps 3 and 5 (L549-551, L563-565), Failures L592-594: different CHIPID stops with no verdict; OTP change on the same CHIPID is (i) | L2258 | OK (citation R29-N4) |
| R28-M3 | L631-634: precheck refusal "not provisioned"; image-check refusal leaves registry state | L2259 | OK |
| R28-N1 | L419-421 "the first 64 bits of SHA-256 over the canonical revision encoding plan §3b defines (...)" | L2260 | OK |
| R28-N2 | L441-442 "04:40Z (refinement) replaces 04:15Z's third-unit step" | L2261 | OK |
| R28-N3 | R27 preamble L2233-2237, no filename, rewrapped | L2262 | OK |
| R28-N4 | R27 table: Reading 1 row L2250; R27-N4 row label L2247 names plan R14-N5 | L2263 | OK |
| R28-N5 | R27 preamble L2236-2237 marks R26-I2/R26-M3 wording superseded | L2264 | OK (similar gap one table later, R29-N3) |
| plan R15-N1 | L438-441 "the one exception to the two-unit rule is a ruling by Brian ... on whether that phase may proceed with the single-unit id" | L2265 | Folded; wording diverges from plan (R29-M1) |
| 04:55Z byte-exact definition, vectors, display | L421-422 "Its byte-exact encoding, test vectors and display form are plan §3b's" | L2266 | Folded by reference; one leftover input definition contradicts §3b (R29-I1) |
| 04:55Z raw inputs primary | L423-427 | L2267 | OK (R29-N1 on "rows" vs "inputs") |
| 04:55Z unreadable revision row | Step 1 L513-516; Failures L590-592 | L2268 | Folded; position in the precheck order missing (R29-M2) |
| 04:55Z R28-M2 revert | as R28-M2 | L2269 | OK |

The header (L107-111) names R28, plan R15-N1 and 04:55Z correctly.

## 2. Revision-id rules across the spec

- Recording (two-unit rule): L427-431, one statement; the exception at L438-441. The
  recording sentence itself is not qualified by the exception (R29-M1).
- Brian's single exception: only when no second unit can be found and it blocks a phase
  (S7, #4). Scope matches the refinement; what the ruling decides differs from plan H0
  and S7 (R29-M1).
- Precheck "Refused: revision unknown" vs image-check "Image check: revision unknown":
  L443-453, L536-541, L594-597, L631-634 vs L672-680. Consistent, separate picks, R28-M3
  fixed.
- Unreadable revision row at the precheck: (iii) at L513-514 and L590-592; image check
  "an unreadable OTP row" (iii) at L755-756, "Any OTP row the check cannot read counts
  as a mismatch" at L481-482. Consistent in outcome; ordering gap R29-M2.
- Different CHIPID between reads: no verdict (L549-551, L563-565, L593-594, L667-669).
  OTP change on the same CHIPID: (i) (same lines, L735). Two places still say an
  unqualified "state change between reads" (R29-N6).
- Raw inputs as primary record: L423-427. Consistent with plan §3b, H0 and S3, except
  that recording refuses on "revision rows" where the plan says "inputs" (R29-N1).

## 3. Plan agreement (3ccea43)

- §3b (plan L230-395): the silicon revision is the token `A` plus the boot ROM version
  byte at 0x13, "never picotool's printed text"; the spec still says "as `picotool info
  -a` reports it" (R29-I1). Display: "written like the CHIPID (16 characters, four bits
  each, most significant first)"; the spec defers (acceptable) but its user-facing
  places do not state the length (R29-N5). "A revision row the precheck cannot read
  leaves no id" (R29-M2).
- H0 (plan L433-497): raw inputs primary, recomputation until S7 signs, retail read of
  every compared row, spec change before S4 ships: agrees with spec L423-427 and
  L513-516. Brian's ruling decides "whether that id is recorded from its single read,
  named as an exception in the reference record, or the phase waits": spec differs
  (R29-M1). H0 now records the sealed-unit step (R15-M3); the spec still marks it
  *inferred* (R29-N2).
- S3 (plan L1098-1139): refuses an id already present "with different inputs (silicon
  revision, board version or rows)"; the spec says "different revision rows" (R29-N1).
- S4 (plan L1140-1360): fixed bits first, then the id; an unreadable revision row leaves
  no id, (iii); CHIPID split at re-reads "confirmed by 04:55Z"; R28-M1 text. Agrees,
  except R29-M2 (order) and R29-N4 (citation).
- S7 (plan L1375-1390): #4's exact id must be in S7's signed reference data; Brian rules
  whether #4's id is recorded from its single read. Spec's "may proceed with the
  single-unit id" does not say the id is recorded (R29-M1).
- A7 (plan L911-945): check characters over CHIPID and id; separate picks; V1 to V6
  vectors; unreadable row test. Agrees.
- A9 (plan L966-985): registry states and the two refusals. Agrees.

## 4. Table integrity vs 1bb7207

1bb7207 has 14 tables, 3ccea43 has 15. Tables 1 to 13 are byte-identical. Table 14 (§15
R27) changed only as intended: the R27-N4 row's label gained "/ plan R14-N5", and one row
was added (Reading 1). The new table 15 (§15 R28, L2255-2269) has header, separator and
13 rows (8 R28 findings, plan R15-N1, 4 items of 04:55Z), 2 columns throughout. No
ragged rows, no table flattened.

## 5. New meaning beyond the rulings

R29-M1: "on whether that phase may proceed with the single-unit id" can be read as Brian
letting S7 proceed without the id being recorded, which neither the refinement nor plan
R15-N1 (or the plan's S7 Done-when) allows. R29-I1 is a leftover, not a new rule, but it
leaves the spec defining an input the 04:55Z ruling expressly excluded. Nothing else in
the diff changes a rule beyond its cited finding or ruling.

## Findings

### R29-I1. The spec still defines the silicon revision as picotool's report, which 04:55Z and plan §3b exclude

Location: spec L416-417: "its silicon revision, read from the chip as `picotool info -a`
reports it, never from the white-label structure". Against: 04:55Z ("silicon revision
as a defined token (not picotool text)"); plan §3b item 2 (plan L245-251): "`A` followed
by the decimal value of the boot ROM's version byte at address 0x13 ... never picotool's
printed text"; plan S4 L1154-1155 "§3b's token, from the boot ROM's version byte".

Evidence: the next sentence (L421-422) defers the byte-exact encoding to §3b, but this
sentence still names the input's source and form, and names the one the ruling ruled
out. An implementer following the spec hashes picotool's text (e.g. `A2` from
`info -a`'s output format, which may change between picotool versions) and gets ids
that do not reproduce §3b's vectors: the R15-I1 class of divergence the 04:55Z ruling
was made to close. The §15 row L2266 claims the 04:55Z encoding item folded.

Fix: "its silicon revision, as plan §3b's token (`A` and the boot ROM's version byte,
read from the chip in BOOTSEL; never picotool's printed text and never the white-label
structure) (UI brainstorm ruling 2026-10-05 04:55Z)", and add it to the L2266 row.

### R29-M1. Brian's exception: the spec does not say his ruling records the id, and the recording rule is not qualified

Location: spec L438-441 ("on whether that phase may proceed with the single-unit id");
L427-429 ("A revision id is recorded once two qualifying units ... produce that exact
id", unqualified); §15 row L2265. Against: plan H0 L475-478 ("whether that id is
recorded from its single read, named as an exception in the reference record, or the
phase waits for another board"); plan S7 L1380-1383 and its Done-when ("#4's exact
revision id is in S7's signed reference data"); plan §3a row and §3b ("or by Brian's
ruling under H0 (a single read, named as an exception in the reference record)").

Evidence: R15-N1's fix asked for two things: say what the ruling decides (record from a
single read, named as an exception, or wait) and qualify "recorded once two qualifying
units ..." with "or by Brian's ruling under H0". The spec did neither exactly. "Proceed
with the single-unit id" leaves open whether the id is recorded; since a board's id must
be recorded for its precheck not to be refused, and S7 cannot be signed without #4's id
in its reference data, a reading where the phase proceeds without recording is
incoherent, and a reading where it is recorded silently contradicts the unqualified
L427 sentence. The plan is exact; the spec is not.

Fix: L427: "A revision id is recorded once two qualifying units, read independently,
produce that exact id, or by Brian's ruling below". L440-441: "on whether that id is
recorded from its single read, named as an exception in the reference record, or the
phase waits for another board [plan R15-N1]". Update row L2265 to match.

### R29-M2. Precheck order: the spec shows the revision id before the rows are read and does not place the unreadable-row case; the plan computes the id after the fixed bits, and an unreadable revision row leaves no id

Location: spec L498-500 ("It shows the CHIPID and the revision id (above), then reads
every row, then evaluates them in this order"); L513-514 (unreadable revision row added
to the sub-id list, with no position); L536-541 ("Only then the revision id"). Against:
plan S4 L1190-1191 and L1210-1213 ("reads every row first, then evaluates the fixed
bits ... After the fixed bits the precheck computes the revision id from what it read; a
revision row it cannot read leaves no id and condemns the engraver, sub-id (iii)"); plan
§3b L285-287.

Evidence: the id is computed from revision rows, so it cannot be shown before they are
read, and with an unreadable revision row there is no id (and no CHIPID-plus-id check
characters, L364-365) to show. The spec does not say where the unreadable-row
condemnation sits relative to the fixed bits: with a rogue key and an unreadable
revision row, the plan's order gives (i) (fixed bits first, "A rogue key on an unknown
revision is still condemned, since the fixed bits come first"), but the spec's list
leaves (i) vs (iii) open, and the sub-id drives the offline row and the online pick.

Fix: L498-500: "It reads every row, shows the CHIPID, then evaluates them in this order
..."; at L536-537: "Only then the revision id, computed from what it read and shown
beside the CHIPID with their check characters; a revision row it cannot read leaves no
id and condemns the engraver, sub-id (iii) (UI brainstorm ruling 2026-10-05 04:55Z)";
and move the unreadable-row clause out of L513-514's list (or keep it there with "after
the fixed bits").

### R29-N1. Recording refuses on "revision rows"; plan S3/§3b refuse on any differing input

Location: spec L430-431 ("Recording refuses an id already recorded with different
revision rows"). Against: plan §3b L292-293 and S3 L1117-1119 ("refuses to record an id
already present with different inputs (silicon revision, board version or rows)", plus
the load-time recomputation).

With raw inputs now the primary record (L423-427), the spec's narrower wording is a
drift. Fix: "with different inputs (silicon revision, board version or revision rows)".

### R29-N2. Stale "*inferred* until the plan records them" on the sealed-unit step

Location: spec L434-436. Plan H0 L463-467 now records the step (R15-M3: a new sealed
retail unit read before any other use; same id makes the second read, otherwise a new
revision). Fix: drop "(*inferred* until the plan records them)" and cite plan H0.

### R29-N3. §15 R27 rows superseded by the R28 fold are unmarked

Location: L2242 (R27-M2 row: "at least 64 bits ... canonical revision-bit encoding ...
shown in the same form as the CHIPID check characters") and L2247 (R27-N4 row: "steps 3
and 5: any change condemns the engraver"). R28-N1, the 04:55Z display row (L2266) and
R28-M2 (L2258) replace both. The plan marks its equivalent R14 row as history (plan
L2228); the spec's R28 preamble (L2251-2253) does not. Fix: add to the R28 preamble
"The R27-M2 row's id wording and the R27-N4 row's 'any change condemns' are superseded
by it; those rows stay as history".

### R29-N4. The CHIPID split cites only R28-M2, not the 04:55Z confirmation

Location: steps 3 and 5 (L549-551, L563-565), Failures L593-594, row L2258 ("04:40Z,
part D"). Plan S4 L1199-1200 cites "UI brainstorm ruling 2026-10-05 04:40Z, part D,
confirmed by 04:55Z". Fix: add "(UI brainstorm ruling 2026-10-05 04:40Z, part D,
confirmed by 04:55Z)" in the live text and row L2258.

### R29-N5. The revision id's written form is not stated where the user writes it

Location: check sheet L1122 ("the engraver's CHIPID (all 16 characters) and its revision
id"); CHIPID paragraph L362-366. Plan §3b L282-284: the id is "written like the CHIPID
(16 characters, four bits each, most significant first)". Deferring to §3b is fine for
the encoding, but the check sheet is UI. Fix: "and its revision id (16 characters,
written like the CHIPID, plan §3b)".

### R29-N6. Two places keep an unqualified "state change between reads"

Location: L511 (step 1 sub-id list: "and so is a state change between reads") and L620
(Retired: "An engraver with a precheck fault, a state change between reads ..."). After
R28-M2 a CHIPID change between reads gives no verdict, so "state" means the OTP state of
the same CHIPID. Fix: "an OTP state change on the same CHIPID between reads" at both.

## Findings list

- R29-I1 silicon revision still "as `picotool info -a` reports it", contradicting 04:55Z and plan §3b's token (L416-417)
- R29-M1 Brian's exception: spec says "may proceed with the single-unit id", not "recorded from its single read, named as an exception"; L427 recording rule unqualified (L427-429, L438-441, L2265)
- R29-M2 precheck shows the revision id before reading rows and does not place the unreadable-revision-row (iii) after the fixed bits; plan: id after fixed bits, unreadable row leaves no id (L498-500, L513-514, L536-541)
- R29-N1 recording refuses "different revision rows" vs plan's "different inputs" (L430-431)
- R29-N2 stale "*inferred* until the plan records them" on the sealed-unit step (L434-436)
- R29-N3 R27-M2 and R27-N4 rows superseded by the R28 fold, unmarked (L2242, L2247, L2251-2253)
- R29-N4 CHIPID split lacks the 04:55Z confirmation citation (L549-551, L563-565, L593-594, L2258)
- R29-N5 revision id's 16-character written form not stated on the check sheet (L1122)
- R29-N6 unqualified "state change between reads" (L511, L620)

Tally: 0C/1I/2M/6N
