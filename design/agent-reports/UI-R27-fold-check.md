# UI spec fold check R27 (re-check of draft 22, ad31378)

Tally: 0C/0I/2M/5N

Reviewer: independent adversarial re-check. Scope: `design/SPEC_ui_refugium_wallet.md` at
ad31378 (UI spec draft 22), the fold of R26 (`UI-R26-fold-check.md`) and the UI brainstorm
ruling 2026-10-05 04:40Z, diffed against 7692576; tables compared with 677e907; agreement
with `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 8 (S3, S4, S7, A7, A9, H0, §3b, §9).
Line numbers are the file at ad31378.

## 1. 04:40Z sweep: completeness and consistency

Searched every line before §15 (L1999) for `pair`, `variant`, `retired`, `retire`,
`earlier key`, `earlier fork`. Results:

| Place | Required by 04:40Z | Found | Verdict |
|---|---|---|---|
| CHIPID paragraph | CHIPID and revision id, check characters over both, online app stores it | L351-366 | OK |
| Expected OTP state / registry | revision id on check sheet; registry holds CHIPID, revision id, state | L367-382 | OK |
| Fixed rows, slot 1 | any other slot-1 key, with or without valid bit, is (i) | L388-394 | OK |
| Revision id definition, reference data | short hash over silicon revision, board version, full revision-bit set; keyed by id; two-unit rule per id | L407-418 | OK |
| Two-read disagreement (fold addition) | different ids: neither recorded, further sealed unit, then Brian | L418-421 | OK, matches plan H0 L328-331 |
| Precheck refusal | one outcome "refused: revision unknown", unprovisioned with id noted, own pick | L424-432, L505-507 | OK |
| Image check | computes id, shows beside CHIPID, same CHIPID other id is (iii); unknown id refused | L432-449, L612-628, L650-654, L706-707 | OK (order: R27-M1) |
| Precheck sub-ids | any key fault incl. valid bit without hash is (i); state change between reads is (i) | L481-485 | OK |
| Retired | single state "Retired", own pick, custody rule kept | L574-594 | OK |
| (i) definition | slot-1 key other than pinned, any key fault, state change | L687-692 | OK |
| Holder report | CHIPID and revision id | L314, L319 | OK |
| Provisioning step 6 | CHIPID and revision id typed | L537 | OK |
| Check sheet (§4.6.3) | CHIPID and revision id with check characters | L1074-1077 | OK |
| §4.6.2 typed returns, §10.1 | CHIPID and revision id | L1106-1108, L1776 | OK |
| Online entry (§8 step 3, §8.1 gate, abandon list) | CHIPID and revision id | L1645, L1659, L1715 | OK |
| Manifest | pinned fork key hash, retired-key list (empty in v1), reference data keyed by revision id; read only from signed manifest | L905-914, L927-930 | OK, matches plan erratum 12 and S3 |
| §13 | one rotation item (retired-key outcome with precedence and flash rules, plus slot 2) | L1906-1909 | OK, matches plan §9 item 15 |

No live text before §15 relies on pair, variant, or the retired-key outcome. The only
pre-§15 hits are the header blockquote's history of earlier rulings (L76-98, see
R27-N2) and the unrelated child/setup "retire" senses (L1289, L1536, L1585, L1703).

## 2. Markdown integrity

Every table was extracted by contiguous `|` lines from 677e907, 7692576 and ad31378.

- 677e907 has 4 tables; ad31378 has those same 4 plus 9 in §15 (13 total; 7692576 had 12).
- §2 decisions (19 lines), §5.1 colour (14) and §8 wizard (11): same first-column keys,
  no rows lost, column counts uniform. The wizard table differs from 677e907 in content
  only (step 3's "CHIPID and revision id" in this fold, earlier folds' edits before).
- §4.1 library table: 17 to 18 lines; the added row is `hand_out` [R18-M5] and
  `create_plan` lost "Jade" (Coldcard-only ruling), both intended earlier folds.
- The 8 §15 tables present at 7692576 are byte-identical at ad31378. The new R26 table
  (15 lines) has a header, separator and 13 rows, uniform 2 columns, and covers every
  R26 finding (I1, I2, M1 to M3, N1 to N6) plus plan R13-M4, R13-N7 and the 04:40Z
  manifest/§13 row.

No table is flattened, and none lost rows unintentionally.

## 3. Contradictions, references, rule drift

Diff 7692576..ad31378 touches only §-header blockquote, §4.4, §4.6.2, §4.6.3 check
sheet, §10.1 channels, §8 step 3 / §8.1 / abandon list, §10 (L1776), §13, and §15. No
hunk touches consent-now scope (L1595-1612), the consents-entered mark (L1620, L1887),
Coldcard-only (§4.3, §13, §14), or one fork key per release (L388-391: "each Sitting
release pins exactly one, and no release accepts two keys"). All intact.

The R26-N6 fold (picotool 2.3.1 `otp set` refuses ECC writes to a partly written row)
keeps the *inferred* marker, matching plan S4's "S4 confirms it on a mimic". OK.

Findings below.

## 4. Plan agreement (draft 8)

- **S3** (L944-978): manifest fields, empty retired-key field, reference data keyed by
  revision id, append-only, tamper tests. Agrees with spec L905-930.
- **S4** (L980-1170): revision id definition, precheck order, (i) breadth, one
  "refused: revision unknown", Retired state, image check. Agrees except the image
  check's evaluation order (R27-M1).
- **S7 / S7b** (L1188-1210): #4's exact revision id in the signed reference data. The
  spec says nothing of S7 (correct, plan-side); the spec's "recorded revision ids ship
  inside the signed Sitting release" (L421-423) agrees.
- **A7** (L765-793): one id for "refused: revision unknown" at precheck and image check,
  a "Retired" id, no retired-key id, check characters over CHIPID and revision id.
  Agrees with spec L429-430, L653, L576.
- **A9** (L817-830): registry holds CHIPID, revision id, state incl. "unprovisioned ...
  with the revision id noted" and Retired with custody rule. Agrees.
- **H0** (L305-350): two-unit rule per revision id, disagreeing reads go to a third
  sealed unit, then Brian. Agrees with the folded spec sentence L418-421.
- **§3b** (L222-240): revision id hash inputs, keyed reference data, moved board caught
  as (iii). Agrees.
- **§9 item 15** (L1539-1542): rotation as one deferred item. Agrees with spec §13.

## Findings

### R27-M1. Image check: the spec does not state that (b) precedes "refused: revision unknown"; the plan does

Location: spec §4.4 L441-449 and the Failures row L650-654; plan S4 L1071-1082 and its
Done-when L1163-1164.

Evidence. Spec: "For the same CHIPID, a different revision id is a mismatch (b), sub-id
(iii), and the engraver is condemned. Then (a): ... A revision id the running Sitting
release has no record of is refused, not condemned (below)". The refusal sentence sits
after (a), and the Failures row "A revision id the running Sitting release has no record
of: refused: revision unknown, not condemned" carries no "for an id that matches the
check sheet" qualifier. Plan S4: "(b) ... condemned, before any other verdict ... Then a
revision id the running Sitting release has no record of is refused ... Then (a)", and
its Done-when tests "a revision id that differs from the sheet and is also unknown to the
release condemned by (b)".

Why it matters now. Under the pair rule, flipping a revision bit left the pair known, so
the two outcomes rarely met. Under the revision id, flipping any revision bit (the very
move 04:40Z part B is meant to catch) yields an id that both differs from the sheet and
is unknown to the release. The spec's "user compares ... before any automatic verdict"
implies (b) wins, but the order sentence and the unqualified Failures row allow reading
it as a refusal (not condemned, no exposure). Fix: in L445-449 state the plan's order
((b), then "refused: revision unknown", then (a)), and qualify the Failures row ("whose
revision id matches the check sheet").

### R27-M2. A recorded revision id whose revision rows differ from its reference has no stated outcome at the precheck

Location: spec L407-411, L505-508; plan S4 L1044-1050, H0 L320-331.

Evidence. The revision id is a "short hash" over the revision-bit set; the precheck text
now says only "The revision rows of a recorded id then match its reference" (L507-508),
a statement, not a rule. With a short hash, two different revision-bit sets can share an
id (by chance across production runs, or chosen by a supply-chain party that can set
revision bits before sale). At the image check (a) catches it (condemned); at the
precheck neither spec nor plan says whether such a board is refused, condemned, or
passes. Before 04:40Z this case was the "variant" refusal; the ruling removed the variant
but did not say what replaces its precheck half for a colliding id. Fix (needs Brian's
word if it adds a rule): either say the precheck compares the full rows and treats a
mismatch under a known id as "refused: revision unknown", or fix the id length so a
collision is negligible and have H0/S3 refuse to record an id that collides with a
different recorded bit set.

### R27-N1. §15's R26 preamble lists the superseded history rows incompletely

Location: L2160-2163. It names "the R25, 04:15Z-item-5, addendum and 04:30Z-item-2/4
rows" as describing gone text. Also superseded by 04:40Z but not named: "04:30Z item 7
revision-bit variants" (L2160 in the 04:30Z table), "04:15Z item 4" ("recorded per
pair"), and the R21 to R23 rows that use "pair" (R21-M2, R22-M2 to M5, R22-N3, R23-M2,
R23-N2, R23-N3). The R26-I2 row's "'Pair' and 'variant' swept from all live text" covers
the meaning; add "and every earlier row using 'pair' or 'variant'" to the preamble.

### R27-N2. Header blockquote still describes earlier rulings with "pair", "retired fork keys" and "two retired states"

Location: L76-98. This is history and is followed by the 04:40Z sentence (L98-102), so it
is not live text. A reader skimming the header meets "the two retired states" and
"append-only pair records" before learning both are gone. Optional: append "(now the
revision id; no retired-key outcome in v1)" after the 03:40Z to 04:30Z list.

### R27-N3. One pick, two offline texts for "refused: revision unknown"

Location: precheck L426-427 ("This Sitting release cannot check this board's revision
yet") vs image check L651-652 ("This Sitting release does not know this board's
revision; use the release you provisioned with or a later one"). Plan A7 gives one id
for both; differing texts per context are reasonable, but the spec should say the pick
is shared and the texts differ by place (L653 says "the same as the precheck's" for the
pick only). Cosmetic.

### R27-N4. "(sub-id (i))" in the provisioning Failures bullet reads as covering every precheck fault

Location: L554-556: "a precheck fault, or the state changed between reads (sub-id (i)):
condemned". A precheck fault takes (i), (ii) or (iii) per L481-485. Suggest "a precheck
fault (by its sub-id), or the state changed between reads (sub-id (i)): condemned".
Relatedly, steps 3 and 5 (L519, L528) still say "refusing any change", where the
outcome is condemned as (i); "condemning (sub-id (i))" would match.

### R27-N5. (i)'s explanation no longer covers all of (i)

Location: L692-695: "a BOOTSEL host burned a key, and the check cannot tell whether that
host was a third party or the Sitting image". After 04:40Z part D, (i) also holds a
state change between reads and a valid bit without a matching hash, which are not "a
key burned". The exposure rule (every seed since provisioning) still fits (a BOOTSEL
host had the unit), so only the wording lags: "a BOOTSEL host changed the key state or
the OTP between reads".

## Findings list

- R27-M1 spec image check orders "(b), then (a), then refused-unknown" and its Failures row is unqualified; plan S4 orders (b), refused-unknown, (a) and tests "differs and unknown" as (b); under the revision id a flipped revision bit is both, so the spec should state (b) first (L441-449, L650-654; plan S4 L1071-1082, L1163)
- R27-M2 a known (short-hash) revision id whose revision rows differ from its reference has no precheck outcome after the variant refusal was removed; L507-508 is descriptive only (spec L407-411, L505-508; plan S4, H0)
- R27-N1 §15 R26 preamble names only the retired-key history rows as superseded; 04:30Z item 7, 04:15Z item 4 and R21 to R23 "pair" rows also are (L2160-2163)
- R27-N2 header blockquote history still says "pair", "two retired states" without a pointer to the revision id (L76-98)
- R27-N3 one pick, two different offline texts for "refused: revision unknown" (L426-427 vs L651-652)
- R27-N4 "(sub-id (i))" placement in the Failures bullet reads as all precheck faults; steps 3 and 5 still say "refusing" for a change now condemned as (i) (L554-556, L519, L528)
- R27-N5 (i)'s "a BOOTSEL host burned a key" explanation does not cover state change between reads or a valid bit without a hash (L692-695)

Sweep (item 1): complete. Tables (item 2): intact. Earlier rules (item 3): intact, no rule
changes beyond 04:40Z and R26 except the gap in R27-M2. Plan agreement (item 4): agrees
except R27-M1.
