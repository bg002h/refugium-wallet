# UI spec fold check R28 (re-check of draft 22, 1bb7207)

Reviewer: independent adversarial re-check. Scope: `design/SPEC_ui_refugium_wallet.md` at
1bb7207 (UI spec draft 22), the fold of R27 (`UI-R27-fold-check.md`), plan review R14's
N5 (`PLAN-R14.md`) and the UI brainstorm ruling 2026-10-05 04:40Z with its refinement
(recording rule, R27-M2 ruling, R14-M1 ruling), diffed against ad31378; tables compared
with ad31378; agreement with `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 1bb7207 (§3b,
H0, S3, S4, A7, A9). Line numbers are the files at 1bb7207 (the working-tree spec is
identical to 1bb7207).

## 1. Fold completeness

| Input | Spec text | §15 R27 row | Verdict |
|---|---|---|---|
| R27-M1 / R14-N5 (order) | L456-467: (b) first, "even when the release also has no record of that id"; then unknown for an id matching the sheet; then (a). Failures row L670-671 qualified "matches the check sheet" | L2216 | OK |
| R14-N5 (Failures "(sub-id (i))") | L573-574 "a precheck fault (by its sub-id) ... [R27-N4, plan R14-N5]" | folded under R27-N4 row L2222, which does not name R14-N5 | OK (R28-N4) |
| R27-M2 + its ruling | L413-419 id length and form; L423-424 recording refuses different rows; L436-439, L523-526, L574-576 precheck refusal; L464-467 image check (a), (iii) | L2217 | Folded; consequence gap R28-M1 |
| Refinement: recording rule | L420-433: recorded once two qualifying units produce that exact id; different ids are different revisions; no third-unit step; Brian only when no second unit and it blocks a phase (S7, #4) | L2218 | OK (citation R28-N2) |
| Refinement: Reading 1 (single "Retired") | L596-598 "v1's only retired state, with its own pick" (already so at ad31378) | none | OK text, no row (R28-N4) |
| R14-M1 ruling (image-check unknown) | L670-677: own pick "Image check: revision unknown", no seed, no plates, registry state unchanged, id noted, "use the release this SeedHammer was provisioned with, or a later one", separate from the precheck's | L2221 (as R27-N3) | OK; one stale sentence elsewhere (R28-M3) |
| R27-N1 | L2187-2192 | L2219 | OK (R28-N5 for the R26 rows this fold supersedes) |
| R27-N2 | L98-100 | L2220 | OK |
| R27-N3 | settled by R14-M1 ruling as two picks | L2221 | OK |
| R27-N4 | L535-536, L548-549, L573-574 | L2222 | OK as worded; meaning issue R28-M2 |
| R27-N5 | L713-716 | L2223 | OK |

## 2. Revision-id rules across the spec

- Recording: L420-433 is the only place stating the rule; L382 says "recorded under the
  two-read rule below" (consistent by reference). No "third", "further sealed",
  "disagree" or "short hash" remains in live text (grep; only §15 history rows L2121,
  L2161, L2184, L2197). OK.
- Id length and form: L415-419 ("at least 64 bits of SHA-256 ... shown in the same form
  as the CHIPID check characters"). Plan §3b fixes exactly the first 64 bits. Consistent
  with the ruling; wording drift R28-N1.
- Recording refuses an id with different rows: L423-424. OK.
- Precheck "Refused: revision unknown" (unknown id, or known id with different rows),
  recorded unprovisioned with id noted, own pick: L436-444, L523-526, L573-576. OK, but
  its "yet / until a record arrives / once recorded" wording does not fit the known-id
  case (R28-M1).
- Image check "Image check: revision unknown": no seed, no plates, registry unchanged, id
  noted, provisioning release or later, own pick: L670-677. OK; L613-615 contradicts it
  (R28-M3).
- Image-check order (b), unknown, (a): L458-467 and L670-671; (iii)(a)/(b) at L731-733;
  condemned list L597-599. OK.
- Steps 3 and 5 condemn as (i): L535-536, L548-549; Failures L573-574. OK (R28-M2 on the
  CHIPID half).

## 3. Plan agreement (1bb7207)

- §3b (L224-250): first 64 bits of SHA-256 over the canonical revision encoding (domain
  tag, silicon revision, board version, masked revision bits, white-label bytes), same
  form as A7's CHIPID check characters, recording refuses different rows, known id with
  different rows refused, (b) catches a moved board. Agrees, except R28-N1 wording and
  R28-M1 (shared).
- H0 (L325-367): two qualifying units with that exact id; different ids are different
  revisions; Brian only when no second unit with #4's id and it blocks S7; replaces
  04:15Z's third-unit step. Agrees with spec L420-433.
- S3 (L983-985): reference data in the signed manifest, keyed by id, with raw inputs.
  Agrees with spec L932-939, L951-953.
- S4 (L1016-1205): precheck refusal for both cases (L1072-1078), steps 3/5 condemn as (i)
  incl. CHIPID change (L1059-1061), image-check order (L1099-1114), tests (L1181-1199).
  Agrees with spec; shares R28-M1 (L1077-1078 "the id becomes a recorded entry only under
  H0's two-unit rule, in a later signed Sitting release") and R28-M2.
- A7 (L782-800): one check-character computation over CHIPID and id; separate ids for
  "Refused: revision unknown" and "Image check: revision unknown"; Retired own id.
  Agrees.
- A9 (L839-846, L895-899): registry CHIPID, revision id, state; precheck refusal records
  unprovisioned with id noted; image-check unknown leaves state and seed history
  unchanged; test that recording refuses different rows. Agrees.
- §3a row L223 and erratum L176-181 say an unknown id "is provisioned later once its
  values ship"; this omits the known-id case (part of R28-M1).

## 4. Table integrity vs ad31378

All 13 tables of ad31378 are present at 1bb7207 and byte-identical (§2 decisions 19
lines, §4.1 library 18, §5.1 colour 14, §8 wizard 11, nine §15 tables). The one new
table (§15 R27, L2214-2223) has header, separator and 8 rows, uniform 2 columns. No
table flattened or lost rows.

## 5. New meaning beyond the rulings

Only R28-M2 (a CHIPID change between reads now condemns). R28-M1 is a consequence of the
R27-M2 ruling that the fold did not carry through. The rest of the diff matches its
cited finding or ruling.

## Findings

### R28-M1. A known id whose rows differ is refused as if a later record could fix it; recording forbids that record

Location: spec L436-446 ("cannot check this board's revision yet", "engraves nothing
until a record arrives", "can be provisioned once its revision id is recorded"),
L523-526, L573-576; plan S4 L1076-1078, §3a row L223 ("is provisioned later once its
values ship"), erratum L178-180.

Evidence. The R27-M2 ruling routes "a known id whose revision rows differ from its
reference" to "Refused: revision unknown", and also says "recording refuses an id
already recorded with different revision rows" (spec L423-424, plan §3b L241-242). That
id is already recorded, and no release can record it with this board's rows. So the
text "yet", "until a record arrives" and "once its revision id is recorded" is false for
this case. The board stays unprovisioned under every release. The user is told to wait
for something that cannot come. With a 64-bit id an accidental collision is negligible,
so this case is in practice a crafted collision.

Fix (no new rule): limit the "yet / until a record arrives / once recorded" sentences to
an id with no record. Add one sentence: "A known id whose revision rows differ from its
reference is never recorded for those rows (recording refuses it), so the board stays
unprovisioned under every release". Do the same in plan S4 L1077-1078, the §3a row and
the erratum. If the shared pick text should differ for this case (no "yet"), that is a
text choice for the UI brainstorm thread. The ruling fixes only the outcome.

### R28-M2. Steps 3 and 5 now condemn on a CHIPID change, which conflicts with the CHIPID row's "no verdict"

Location: spec L535-536 ("Re-read the CHIPID and the OTP state; any change since the
precheck condemns the engraver, sub-id (i)"), L548-549, L573-574; plan S4 L1059-1061,
plan §15 L2046.

Evidence. 04:40Z part D says "A state change between reads is also (i)". Before this
fold, steps 3 and 5 read "Re-read the CHIPID and the OTP state, refusing any change". The
R27-N4 fold turned the whole clause into a condemnation, so a different CHIPID now
condemns. A different CHIPID means a different board, for example the user swapped
units. Elsewhere the spec handles that with no verdict ("No verdict is recorded for
either engraver", L666-669, R22-M5). Under the new wording an honest retail unit
connected by mistake gets "destroy its flash chip". It is also unclear which CHIPID's
registry entry takes the (i) verdict and its exposure rule.

Fix: split the clause in both files. "A different CHIPID stops provisioning with no
verdict (as the image check's CHIPID row); a change in the OTP state of the same CHIPID
condemns the engraver, sub-id (i)". If condemning on a CHIPID change is intended, send
it to the UI brainstorm thread, since it goes beyond 04:40Z part D.

### R28-M3. The Retired paragraph says a board "refused as revision unknown" is not provisioned, which is wrong for the image-check refusal

Location: spec L613-615: "A board refused as revision unknown is neither: the board is
not provisioned and engraves nothing (UI brainstorm ruling 2026-10-05 03:40Z)".

Evidence. There are now two refusals. L463 calls the image-check one "refused, not
condemned", and L670-675 says that board's "registry state stays as it is". That board
is provisioned. The sentence predates the split and now reads as covering both cases.

Fix: "A board Refused: revision unknown at the precheck is neither: it is not
provisioned and engraves nothing (UI brainstorm rulings 2026-10-05 03:40Z and 04:40Z);
Image check: revision unknown leaves the registry state as it is (below)".

### R28-N1. Id wording drifts from plan §3b

Location: spec L413-418 ("at least 64 bits of SHA-256 over the canonical revision-bit
encoding plan §3b defines"); plan §3b L231-238 ("the first 64 bits of SHA-256 over the
canonical revision encoding": domain tag, silicon revision, board version, masked
revision bits, white-label bytes).

"Revision-bit encoding" can be read as hashing the bit set alone. "At least" is the
ruling's bound, but plan §3b fixes the length. Fix: "the first 64 bits of SHA-256 over
the canonical revision encoding plan §3b defines (silicon revision, board version and
revision-bit set)".

### R28-N2. "No third-unit step" cites 04:15Z, the ruling that created that step

Location: spec L431-433 "(UI brainstorm rulings 2026-10-05 04:15Z and 04:40Z)". Plan H0
L345-346 says "04:40Z, which replaces 04:15Z's third-unit step". Fix: use the plan's
wording.

### R28-N3. §15 R27 preamble cites a scratchpad filename and is overlong

Location: L2210-2212: "refinement (`ruling-0440-refinement.md`: ...". That file is not
in the repo, and the brief says to cite the ruling as "UI brainstorm ruling 2026-10-05
04:40Z". L2211 is 119 characters, against the ~88 wrap elsewhere. Fix: drop the
filename and rewrap.

### R28-N4. §15 R27 table: two inputs lack an explicit row or citation

Location: L2214-2223. The refinement's "Reading 1 (single 'Retired' name) confirmed" has
no row (no text change was needed, but the check asks for a row per ruling item).
R14-N5's first bullet (the Failures "(sub-id (i))" placement) is folded under the R27-N4
row, which does not name R14-N5, while the R27-M1 row's label claims R14-N5 for the
order alone. Fix: add a row "04:40Z refinement, Reading 1 | confirmed; §4.4 Retired
already one state with its own pick, no change", and add "/ plan R14-N5" to the R27-N4
row's label.

### R28-N5. Two R26 rows now describe superseded text, unmarked

Location: L2197 (R26-I2: "a short hash") and L2200 (R26-M3: "the image check's
unknown-id row uses the same pick"). The R27 fold replaced both: the id is at least 64
bits of SHA-256, and the image check has its own pick. The R27-N3 row says "not unified"
but does not name the R26-M3 row. Fix: in the R27 preamble add "the R26-I2 'short hash'
and R26-M3 'same pick' wording is superseded; those rows stay as history".

## Findings list

- R28-M1 known-id/different-rows refusal is told "yet" / "until a record arrives" / "once recorded", but recording refuses that id forever (spec L436-446, L523-526, L573-576; plan S4 L1076-1078, §3a L223, erratum L178-180)
- R28-M2 steps 3/5 now condemn (i) on a CHIPID change, conflicting with the CHIPID row's "no verdict"; goes beyond 04:40Z D (spec L535-536, L548-549, L573-574; plan S4 L1059-1061)
- R28-M3 Retired paragraph "refused as revision unknown ... not provisioned" wrongly covers the image-check refusal (L613-615)
- R28-N1 "at least 64 bits ... canonical revision-bit encoding" vs plan's "first 64 bits ... canonical revision encoding" (L413-418)
- R28-N2 "no third-unit step" cites 04:15Z (L431-433)
- R28-N3 §15 R27 preamble cites scratchpad filename, 119-char line (L2210-2212)
- R28-N4 no §15 row for refinement Reading 1; R14-N5 first bullet not named in R27-N4 row (L2214-2223)
- R28-N5 R26-I2 "short hash" and R26-M3 "same pick" rows superseded but unmarked (L2197, L2200)

Tally: 0C/0I/3M/5N
