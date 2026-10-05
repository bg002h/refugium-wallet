# UI spec fold check R30 (re-check of draft 22, 6985014)

Reviewer: independent adversarial re-check. Scope: `design/SPEC_ui_refugium_wallet.md` at
6985014 (UI spec draft 22), the fold of R29 (`UI-R29-fold-check.md`), the spec mirror of
plan review R16 (`PLAN-R16.md`; R16-I1 and R16-M2 as ruled), and the UI brainstorm
rulings 2026-10-05 04:40Z (with its refinement) and 04:55Z (with its addenda and R16
rulings), diffed against 3ccea43. Tables are compared with 3ccea43. Agreement is checked
against `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 6985014 (§3b, §3a, H0, S3, S4, S7,
A7, A9). Line numbers are the spec at 6985014 unless marked "plan". The working tree is
clean against 6985014.

## 1. Fold completeness

| Input | Spec text | §15 row | Verdict |
|---|---|---|---|
| R29-I1 silicon revision token | L418-421 "as plan §3b's token (`A` and the boot ROM's version byte at 0x13, read from the chip in BOOTSEL; never picotool's printed text and never the white-label structure)" | L2304; L2294 updated | OK |
| R29-M1 Brian's exception | L432-434 "or by Brian's typed ruling below"; L445-450 "a single-read record for #4 happens only on that ruling, naming #4's CHIPID and the revision id ... never a default, and without it the phase waits" | L2305 | Folded; scope narrower in the plan (R30-M3); the R28 row it supersedes is unmarked (R30-N3) |
| R29-M2 precheck order | Step 1 L509-511 "reads every row first, shows the CHIPID, then evaluates"; L522-523 unreadable row "found after the fixed bits (below)"; L549-553 id after the fixed bits, unreadable row leaves no id, (iii) | L2306 | Folded; opens a gap on the no-id paths (R30-M2) |
| R29-N1 recording inputs | L437-439 "different inputs (silicon revision, board version or revision rows)" | L2307 | OK as worded; comparison form not mirrored from plan R16-M1 (R30-M1) |
| R29-N2 stale *inferred* | L442-444 "as plan H0 records" | L2308 | OK |
| R29-N3 R27 rows superseded | R28 preamble L2280-2281 | L2309 | OK |
| R29-N4 CHIPID split citation | L567-569, L582-583, L611-612; row L2284 | L2310 | OK |
| R29-N5 written form | Check sheet L1148-1149 "(16 characters, written like the CHIPID, plan §3b)" | L2311 | OK |
| R29-N6 "state change" | L522-524, L643-645, L759-761 | L2312 | OK in the spec; plan still unqualified (R30-N5) |
| 04:55Z addendum, copies raw | L426-428 | L2313 | OK |
| R16 mirror (R16-M2 ruling): pointer into a fixed / provisioning-written row | L455-458 (revision-id paragraph), L553-557 (step 1), L615-620 (Failures, with "plan H0 confirms retail units never point there" and "cannot arise at the image check") | L2314 | Folded; consequence for the board's future not stated (R30-M4); term vs plan (R30-N2) |
| R16 mirror (R16-I1 ruling): ECC rows as full raw 24 bits | Not stated in the spec; L423-425 defers the encoding to plan §3b | L2314 | OK: the spec states no ECC form, so nothing contradicts §3b; "full revision-bit set" is true again under 24 raw bits |

The header (L111-114) names R29 and the addendum, but not the R16 mirror (R30-N4).

## 2. Revision-id rules across the spec

- **Revision id inputs.** L418-425: §3b's token, white-label board version, revision-bit
  set, first 64 bits of SHA-256, encoding plan §3b's. Consistent everywhere it appears
  (CHIPID paragraph L363-369, check sheet L1148-1149, image check L478-480).
- **Recording.** One statement (L432-439), qualified by Brian's typed ruling; the
  exception at L445-450. Consistent internally; scope vs plan in R30-M3.
- **Precheck order.** Read every row, show the CHIPID, fixed bits, then the id
  (unreadable revision row: no id, (iii)), then the refusals. L509-553 and the
  Failures (L607-620) agree. A rogue key with an unreadable revision row is (i)
  (fixed bits first), as the §15 row says. What the offline computer shows and what
  the online app accepts when there is no id is unstated (R30-M2).
- **Two "revision unknown" picks.** Precheck "Refused: revision unknown" (L455-466,
  L553-557, L615-620, L660-662) vs "Image check: revision unknown" (L484-486, L660-662,
  image-check Failures). Separate picks, registry effects as ruled. Consistent.
- **CHIPID change vs same-CHIPID OTP change.** Steps 3 and 5, Failures, "Retired",
  (i), the image check's CHIPID row: no verdict vs (i). Consistent in the spec.
- **Raw inputs as primary record.** L428-431. The plan now separates H0's raw inputs
  (primary record) from the shipped reference record (the preimage, raw reads as
  provenance), and compares by preimage bytes (R30-M1).
- **Silicon revision token.** L418-421; §15 L2294, L2304. Consistent; "decimal" is left
  to §3b (acceptable).

## 3. Plan agreement (6985014)

- **§3b** (plan L238-345). Token, framing, copies raw, 24-bit ECC rows, item 5's
  precheck refusal, display, unreadable row: agree with the spec, except: §3b item 5's
  set is "a row with a fixed bit (`CRIT1`, `BOOT_FLAGS0`, `BOOT_FLAGS1`, the boot keys
  or the page locks, which include every row provisioning writes)", the spec's is "a
  plan §3b fixed row or any row provisioning writes" (R30-N2); §3b L324-333 "Every
  comparison of revision data is byte equality of this encoding" and "each record
  carries that preimage, with H0's raw reads as provenance" have no spec counterpart
  (R30-M1); §3b L334-336 "a single-read record for #4's id" (R30-M3).
- **§3a** row (plan L229). Agrees, including "for #4's id only" (R30-M3) and the
  pointer refusal.
- **H0** (plan L505-560). Raw inputs primary, recomputation until S7, retail reads every
  compared row, no retail pointer onto a fixed-bit row (else a spec change before S4
  ships), the sealed-unit step, Brian's typed ruling for #4. Agrees; the spec states
  the H0 pointer check only in the Failures bullet, without "else a spec change before
  S4 ships" (folded into R30-M4's fix).
- **S3** (plan L1190-1225). Builder compares by preimage (R16-M1), records carry the two
  CHIPIDs or the named exception (R16-N2): the spec's "different inputs ... revision
  rows" is compatible only if "revision rows" means §3b's encoded rows (R30-M1).
- **S4** (plan L1236-1330). Read first, fixed bits, then id; unreadable row no id,
  (iii); pointer refusal "as below", cannot arise at the image check; CHIPID split
  "confirmed by 04:55Z". Agrees. Plan L1281 and L1321 still say "a state that changes
  between reads" (R30-N5).
- **S7** (plan L1472-1474). "#4's id ... only on his typed ruling naming #4's CHIPID and
  the revision id, never by default". Agrees with spec L445-450.
- **A7** (plan L990-1031). Separate picks, check characters over CHIPID and id, V1-V9,
  V5/V9 flagged for the precheck refusal, unreadable-row test. Agrees; plan L1001-1003
  "a state that changes between reads" (R30-N5). No A7 id or check-character form for a
  precheck outcome without an id (R30-M2).
- **A9** (plan L1051-1062, L1108-1110). Registry states and both refusals agree. The
  registry entry is "typed by the user from the offline computer's provisioning screen
  and verified by their check characters": there is no form for a CHIPID with no id
  (R30-M2).

## 4. Table integrity vs 3ccea43

3ccea43 has 15 tables, 6985014 has 16. Tables 1 to 14 are byte-identical. Table 15 (§15
R28) changed only as intended: two cells (the R28-M2 row adds "confirmed by 04:55Z"; the
04:55Z display-form row adds the silicon-revision token), same 15 lines. Its preamble
gained the R29-N3 sentence. The new table 16 (§15 R29, L2302-2314) has header,
separator and 11 rows (9 R29 findings, the addendum row, the R16 mirror row), 2 columns
throughout. No ragged rows, no table flattened. The R29 preamble line L2299 is 136
characters, unwrapped (R30-N3).

## 5. New meaning beyond the rulings

- The R16-M2 refusal is folded as "Refused: revision unknown", whose prose
  (L466-468, "A board whose id has no record can be provisioned once its revision id is
  recorded") and displayed text ("cannot check this board's revision yet") tell the
  user to wait. For a pointer-refused board no record ever helps under §3b item 5's
  unconditional rule, so the spec implies a remedy the ruling does not give (R30-M4).
- The R29-M2 fold makes the id absent on two condemned paths (fixed-bit fault before the
  id; unreadable revision row). The spec's CHIPID entry rule (L363-369) still requires
  the id and check characters over both, so the condemned outcome has no stated way into
  the online app (R30-M2). This is a consequence of the ruled order, not a new rule, but
  the spec must close it.
- Nothing else in the diff changes a rule beyond its cited finding or ruling.

## Findings

### R30-M1. The spec does not mirror plan R16-M1: comparisons are byte equality of §3b's encoding, and the shipped record carries the preimage with raw reads as provenance

Location: spec L428-431 ("The reference record's primary content is the raw inputs,
every row read and every copy; revision ids are derived from them"); L437-439
("Recording refuses an id already recorded with different inputs (silicon revision,
board version or revision rows)"); L456, L555, L618 ("the board's revision rows differ
from its reference"); L487-490 and L694-696 ((a) "the revision rows the reference for
that revision id"). Against: plan §3b L324-333 ("Every comparison of revision data is
byte equality of this encoding (the id's preimage)": recording, S3's load check, the
precheck's "rows differ", (a); "each record carries that preimage, with H0's raw reads
as provenance"); S3 L1197-1199 and Done-when L1215-1220 ("accepts two reads whose raw
rows differ only in fixed bits (as #1 and a sealed retail unit)").

Evidence: `BOOT_FLAGS0`, `BOOT_FLAGS1` and `CRIT1` mix fixed and revision bits. #1 to #3
have slot 1's `KEY_VALID` set in `BOOT_FLAGS1`; a sealed retail unit does not. If the
spec's "revision rows" or "raw inputs" are compared raw, recording refuses the second
read of H0's planned pairs, and (a) on a provisioned board compares `BOOT_FLAGS0`/`1` with
`DISABLE_OTP_BOOT` and `KEY_VALID` now set against a retail-read reference, condemning
an honest board as (iii). The spec says "the split is per bit" (L386-387), so a careful
reader masks, but the comparison form is now a byte-level rule in the plan and the spec
never points at it. Also, "the reference record's primary content is the raw inputs"
differs from the plan, where H0's raw inputs are the primary record (04:55Z) and the
shipped reference record carries the preimage with the raw reads as provenance.

Fix: after L431 add: "Every comparison of revision data (recording, the precheck's
'revision rows differ from its reference' and the image check's (a)) is byte equality
of plan §3b's encoding (the id's preimage), so fixed bits in shared rows never take
part [plan R16-M1]." At L428 read "H0's raw inputs, every row read and every copy, are
the primary record; the reference record carries the id's preimage, with those reads as
provenance" (UI brainstorm ruling 2026-10-05 04:55Z). Add a §15 row.

### R30-M2. With the id now computed after the fixed bits, a condemned precheck may have no id, but the spec's CHIPID entry still requires the id and check characters over both

Location: spec L363-369 (CHIPID "together with the engraver's revision id ..., followed
by 4 check characters from a hash of both"; "types both, with the check characters, into
the online app, which verifies them"); step 1 L509-511 and L549-553 (fixed-bit faults
condemn before the id; "a revision row it cannot read leaves no id and condemns");
L561-563, L651-655 (exposure handled online "when the user records the outcome", by
CHIPID). Against: plan A9 L1053-1055 (registry entry "typed ... and verified by their
check characters (A7)"); A7 L994-995 (check characters over CHIPID and id together);
S4 L1297-1299.

Evidence: after the R29-M2 fold, two condemned paths show only the CHIPID: an
unreadable revision row (no id by 04:55Z), and any fixed-bit fault, where "Only then the
revision id" reads as the id never being computed. A precheck can condemn a board that
has taken seeds (a provisioned board whose fixed bits were later altered is not a prefix
of the writes, so it reaches the precheck's condemnation, not the image check). The
online app must then find the CHIPID in its registry to run the exposure handling, but
the only entry form the spec defines needs an id and check characters over both. Neither
the spec nor the plan says what the offline computer shows or what the online app
accepts in that case. The image check has the same shape for an unreadable revision row
(L498-499 "Any OTP row the check cannot read counts as a mismatch", while L478-480 show
the id first), predating this diff.

Fix: state in §4.4 step 1 (and the image check's first paragraph): "On a condemned
precheck the revision id is still computed when every revision row reads, and shown with
the CHIPID and their check characters; when a revision row cannot be read, the offline
computer shows the CHIPID with check characters over the CHIPID and a fixed no-id
marker, and the online app accepts that form only with a condemned pick." The exact form
is a design choice: if it goes beyond the 04:55Z ruling, send it to the UI brainstorm
thread. Mirror in plan A7 (check-character form, test) and A9 (registry entry).

### R30-M3. Brian's single-read exception: the spec scopes it to "a given id" that blocks "a phase", the plan to #4's id only

Location: spec L445-450 ("the one exception to the two-unit rule is Brian's typed
ruling, only when no second unit with a given id can be found and that blocks a phase
(plan S7, for #4): a single-read record for #4 happens only on that ruling ..."), and
L432-434 ("or by Brian's typed ruling below"). Against: plan §3a row L229 ("or, for #4's
id only, on Brian's typed ruling"), H0 L535-537 ("or, for #4's id only, by Brian's typed
ruling below"), S3 L1199-1201 and §3b L329-331 (the named exception is "Brian's typed
ruling naming #4's CHIPID and the revision id"; the builder refuses a record with
neither two reads nor that exception); the R29-M1 wording ("single-read record for #4
only").

Evidence: in the spec, "(plan S7, for #4)" can be read as an example, so a single-read
record for another id that blocks another phase (for instance S4's real-board run, if
#1 to #3 turn out to have different ids) is within Brian's power; the plan's S3 builder
would refuse such a record, since the only exception it accepts names #4's CHIPID. The
spec follows the refinement's general wording; the plan follows the narrower R29-M1
wording. The two now differ on which records can exist.

Fix: L445-447: "the one exception to the two-unit rule is for #4's id only (plan S7):
when no second unit with #4's id can be found, a single-read record happens only on
Brian's typed ruling naming #4's CHIPID and the revision id ...". If Brian means the
general form, the plan's §3a, H0, §3b and S3 must widen instead; either way say which in
§15.

### R30-M4. A board refused for its white-label pointer is told it can wait for a record, but no record ever lifts that refusal

Location: spec L455-458 (pointer case joins "Refused: revision unknown"), L459-460
(displayed text "This Sitting release cannot check this board's revision yet"),
L464-468 ("for an id with no record, until a record arrives"; "A board whose id has no
record can be provisioned once its revision id is recorded"), Failures L615-620 (only
the id cases get a duration). Against: UI brainstorm ruling 2026-10-05 04:55Z (R16-M2:
the pointer case is refused at the precheck, unconditionally); plan §3b item 5
L301-306; H0 L527-530 (no retail unit points there, "a unit that does is filed as a
spec change before S4 ships").

Evidence: the pointer refusal does not depend on whether the id is recorded. A
pointer-refused board whose id has no record falls under L466-467 ("can be provisioned
once its revision id is recorded"), which is false, and the online app's "unprovisioned
with its revision id noted" invites the user to wait for a later release. This is the
R28-M1 class (a refused board told to wait) on the new case. The spec also drops the
plan's "else a spec change before S4 ships" from the H0 check, which is what tells the
reader the case is not expected to be remedied by data.

Fix: after L468 add: "A board refused because its white-label structure or a string
reaches a plan §3b fixed row or a row provisioning writes stays unprovisioned under
every release, whatever is recorded for its id; plan H0 confirms no retail unit points
there, and a retail unit that does is filed as a spec change before plan S4 ships (UI
brainstorm ruling 2026-10-05 04:55Z)." In the Failures bullet add "for a pointer case,
under every release". Consider having the precheck text say "cannot check this board"
without "yet" for this case and the known-id case (a text choice; brainstorm if it
changes the pick). Optionally note in §4.4 that recording refuses such an id (plan S3
does not yet; mirror there).

### R30-N1. The revision-id paragraph's refusal sentence lost its grammar

Location: L455-458: "If this release has no record of it, or the id is known but the
board's revision rows differ from its reference, or a white-label pointer, or any string
it reaches, landing in a plan §3b fixed row ..., the precheck's one outcome is ...".

The third alternative has no verb after "If". Fix: "..., or the board's white-label
pointer, or any string it reaches, lands in a plan §3b fixed row or any row provisioning
writes (...), the precheck's one outcome is ...". Same shape at L553-555 ("One this
release has no record of, ..., or a white-label pointer ... landing in ..., is Refused")
reads acceptably as a list of cases but can take the same "a board whose pointer ...
lands in" form.

### R30-N2. "plan §3b fixed row" is not §3b's term; §3b item 5 says "a row with a fixed bit"

Location: L457, L556, L616-617. Against: plan §3b item 5 L301-304 ("a row with a fixed
bit (`CRIT1`, `BOOT_FLAGS0`, `BOOT_FLAGS1`, the boot keys or the page locks, which
include every row provisioning writes)"), S4 L1300-1301, §3a row.

§3b classes bits, not rows, and never defines "fixed row"; the spec's own "Fixed rows"
list (L398-411) names "secure boot" but also lists "any `CRIT1` bits provisioning leaves
alone" under revision rows, so whether a structure on `CRIT1` (not written by
provisioning) is refused is a reading choice. The plan refuses it. Fix: "lands on a row
with a fixed bit (plan §3b item 5; every row provisioning writes is one)" at all three
places, and in the L2314 row.

### R30-N3. §15 R29 preamble: doubled word, unwrapped line, unnamed R16 rulings, unmarked superseded R28 row

Location: L2299-2300 ("with the UI brainstorm ruling 2026-10-05 04:55Z ruling and its
addendum:", 136 characters); L2293 (R28 table: "plan R15-N1 what Brian rules on ... on
whether that phase may proceed with the single-unit id").

The preamble repeats "ruling", is not wrapped at the file's width, does not name the
R16 rulings although the table carries an R16 mirror row, and does not mark the R28
"plan R15-N1" row as superseded by R29-M1 (the R28 preamble does this for R27 rows,
R29-N3). Fix: "Re-check R29 (`UI-R29-fold-check.md`: 0 C / 1 I / 2 M / 6 N) on draft 22,
with the UI brainstorm ruling 2026-10-05 04:55Z, its addendum and its R16 rulings (plan
review R16, `PLAN-R16.md`). The R28 table's plan R15-N1 row ('may proceed with the
single-unit id') is superseded by R29-M1; it stays as history.", wrapped.

### R30-N4. The header does not name the R16 mirror

Location: L111-114. The R29 sentence lists the token, the typed exception, the order
and the raw copies, but not the precheck refusal for a white-label pointer onto a fixed
or provisioning-written row (R16-M2 ruling), which is the one new rule outcome in this
diff. Fix: add "and, from plan review R16's rulings, the precheck refusal for a
white-label pointer onto a fixed or provisioning-written row".

### R30-N5. Plan-side: three places still say an unqualified "state that changes between reads"

Location: plan A7 L1001-1003, S4 L1280-1281, S4 L1320-1321. The spec qualified the same
phrase (R29-N6: "an OTP state change on the same CHIPID between reads"); the plan's S4
re-read sentence L1286-1291 already splits the cases, but these three summary phrases
do not, so A7's (i) id description and S4's outcome summary read as if a CHIPID change
were (i). Fix (plan): "an OTP state change on the same CHIPID between reads" at all
three, citing UI R29-N6.

## Findings list

- R30-M1 spec does not mirror plan R16-M1: comparisons by §3b's encoded bytes; shipped record carries preimage, raw reads as provenance (L428-439, L456, L487-490, L555, L618, L694-696)
- R30-M2 condemned precheck can have no id (fixed-bit fault before the id, unreadable revision row), but CHIPID entry requires the id and check characters over both; no form stated (L363-369, L509-553)
- R30-M3 Brian's single-read exception scoped to "a given id"/"a phase" in the spec, "#4's id only" in plan §3a, H0, §3b, S3 (L432-434, L445-450)
- R30-M4 pointer-refused board told to wait for a record ("can be provisioned once its revision id is recorded", "yet"); no record lifts it; H0's "else a spec change" missing (L455-468, L615-620)
- R30-N1 refusal sentence in the revision-id paragraph has no verb for the pointer case (L455-458)
- R30-N2 "plan §3b fixed row" vs §3b item 5's "a row with a fixed bit" (L457, L556, L616-617, L2314)
- R30-N3 R29 preamble: doubled "ruling", 136-char line, R16 rulings unnamed, superseded R28 plan R15-N1 row unmarked (L2293, L2299-2300)
- R30-N4 header omits the R16 pointer refusal (L111-114)
- R30-N5 plan-side: unqualified "state that changes between reads" (plan L1001-1003, L1280-1281, L1320-1321)

Tally: 0C/0I/4M/5N
