# Plan review R14 (re-check of draft 8, ad31378)

Tally: 0C/0I/4M/6N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at ad31378 (diff from 7692576), checked
against UI brainstorm ruling 2026-10-05 04:40Z (and earlier rulings 03:40Z to 04:30Z),
`PLAN-R13.md`, `UI-R26-fold-check.md` and UI spec draft 22 at ad31378 (§4.4, §4.6.2,
§13). Line numbers are those at ad31378.

## Summary

The 04:40Z sweep is substantively complete. Every live section the brief names (§3a, §3b,
errata 7 and 12, H0, E4a, A7, A9, A11, S3, S4, S7, S7b, R2, §7, §8 risks 2/9/15, §9 items
10 and 15) uses "revision id" consistently. None of them still relies on pair, variant or
the retired-key outcome. The retired-key-hash field stays in erratum 12 and S3, empty in
v1. Rotation is one deferred §9 item 15. Any key fault and any state change between reads
is (i). "refused: revision unknown" is one A7 id. Every R13 and R26 finding has a row in
the R13 fold table.

Markdown integrity is good. Every table in 677e907 is still present, and no row is lost
except intended renames and removals: §3a "White-label rows" became "White-label and
other retail OTP rows", the Coldcard/Jade row became Coldcard only, E4 split into
E4a/E4b, and "A5, A8" was split. The §3b table was flattened into one line at 7692576. It
is restored as a 16-row table at ad31378. Its cells match 7912ec7 except the R12-N3
page-lock edit, and the flattened 7692576 text cell for cell. The 04:40Z sweep dropped no
row. The errata, risks and §9 numbered lists are continuous (1 to 12, 1 to 15, 1 to 15).
The phase bullet lists and the status blockquote render. The lines that start with `#2's`
or `#3 ` are not ATX headings, because no space follows the `#`.

§6 matches every phase's Depends line (scripted comparison). A DFS over §6 finds no
cycle, and every dependency names a phase in the table.

Four Minors remain:
- A7 and A9 disagree on what the shared "revision unknown" pick records at the image
  check.
- No phase defines the revision-id function, although H0 must use it.
- The R13 preamble says the superseded historical rows are marked, but many are not.
- S4's literal "any hash other than the pinned one" condemns a partly written pinned key,
  where the spec says "or a prefix of it".

## Findings

### R14-M1. A7 and A9 disagree on what the shared "refused: revision unknown" pick records at the image check
Location: A7 L778-782; A9 registry bullet L819-826; S4 L1077-1080. Spec §4.4 L426-431 and
the image-check Failures row L650-655 (draft 22, ad31378).

Evidence:
- A7 says the menu row is "one id for the precheck and the image check, recorded online
  as unprovisioned with the revision id noted".
- A9's registry lists "unprovisioned when the precheck refused it as 'revision unknown'".
  That covers only the precheck.
- At the image check, this outcome happens to a board that is already provisioned. For
  example, a board provisioned under a later release is checked under an older one. S4
  tells the user to "use the release you provisioned with or a later one". A board that
  may have taken seeds could therefore be demoted to "unprovisioned" by the A7 wording.
  A9 does not define this transition at all.
- The spec records "unprovisioned" only in the precheck paragraph. Its image-check row
  says only that the pick is "the same as the precheck's".
- 04:40Z part C speaks of "one precheck outcome".

Effect: A9's required test "per image-check failure row's outcome" has no defined
expected state for this pick. An implementer has to guess whether a provisioned engraver
with seeds loses its provisioned state.

Fix: state in A7 and A9 that the shared pick recorded after an image check leaves the
registry state and seed history unchanged. It notes only the revision id and that no seed
was typed. "Unprovisioned" applies only when the precheck refused the board. Add an A9
test for this. If the brainstorm thread meant otherwise, send it there. Spec-side
companion: §4.4 image-check row.

### R14-M2. No phase owns the revision-id function, though H0, A7, A11, S3 and S4 all depend on it
Location: §3b L228-230; H0 L317-321 and L344; A7 L770; S3 L959-962; S4 L992-995 and
L1093-1099.

Evidence:
- The revision id is "a short hash over the silicon revision, the board version and the
  full revision-bit set". The plan defines it in prose only.
- No phase delivers the function, with its hash, length, encoding, bit-set serialisation
  and the spelling users write and type, together with vectors.
- A7 ("pure functions with JSON vectors, so the fork, the Sitting and the online
  spot-check compute the same codes") computes check characters over the revision id. A7
  does not define the id itself.
- H0 "records each board's revision id", but H0 depends only on M-1, A3a and E3a, not A7.
- The id is written on check sheets, typed into A9, and used as the key of signed,
  append-only reference data (S3). Changing its definition after H0 or S7 would therefore
  invalidate recorded ids.
- A related gap: the mimic-preparation script "refuses any board whose silicon revision
  is not that id's". That needs the record to carry the id's inputs, the silicon revision
  and the board version. The reference data is described only as "the revision rows,
  keyed by revision id", and the silicon revision is not a revision row.

Fix:
- Give A7 (or S4) the revision-id function with vectors.
- Either make H0 record the raw inputs, with the id computed by that function, or add an
  A7 edge to H0 for the id.
- State that each reference record carries the silicon revision and the board version
  alongside the revision rows.

### R14-M3. The R13 preamble says superseded historical rows are marked, but most are not
Location: §10 R13 preamble L1958-1961 ("Live text no longer uses 'pair', 'variant' or the
retired-key outcome; historical fold rows that used them are marked").

Evidence: these rows still state pair-, variant- or retired-key rules without any 04:40Z
superseded note:
- R7-M7
- R8-I1, R8-M1, R8-M2, R8-M3, R8-M4, R8-M8, R8-N2
- R9-M1, R9-M2, R9-M3, R9-M4, R9-N4, R9-N6
- R22-M3, R22-M4, R22-M5, R22-N3
- the §9 item 10 row
- R10-M6, R10-M9, R10-N5
- R23-N3
- R11-M6
- R12-M2 / R25-M5 ("a hash other than the pinned one and not on the retired list is
  sub-id (i); the retired case is its own row")
- R25-M1 ("after the pair check")

The rows that are marked are R11-M5, R11-M7, R12-I2, R12-N4, R12-N7, R25-I1 and R25-N2.

R12-M2 is the substantive case: it describes a retired-list rule and an S4 row that no
longer exist. A reader who checks a fold row against S4 would find a contradiction.

Fix:
- Add "(superseded by 04:40Z, see R13)" to R12-M2 and R25-M1 at least.
- Then either mark the rest, or reword the preamble: "historical fold rows record the
  terms of their time; the rules they state are replaced where 04:40Z differs, see R13".

### R14-M4. S4's slot-1 rule, read literally, condemns a partly written pinned key; the spec says "or a prefix of it"
Location: S4 L1027-1028 ("In v1 any slot-1 key other than the pinned hash, with or
without its valid bit, is sub-id (i)"). S4 Done-when L1144-1146 ("a board whose slot 1
holds any hash other than the one the release pins, with or without its valid bit,
condemned as sub-id (i)"). Spec §4.4 step 1 L500-504: "any slot-1 key other than the
pinned hash **or a prefix of it**, with or without its valid bit, and key rows other than
the pinned hash with slot 1's valid bit set, are a rogue key".

Evidence:
- The same S4 paragraph accepts a partly written pinned key as a resumable prefix.
- The Done-when tests "a partly written key row read and completed raw".
- A partly written pinned key is literally "a hash other than the one the release pins".
- The plan's sentence therefore contradicts its own prefix rule.
- Its wording also diverges from the spec, which states both halves: prefix allowed
  only with the valid bit clear, and a set valid bit with any non-pinned rows is a rogue
  key.

Fix: use the spec's wording in both S4 sentences: "other than the pinned hash or a
prefix of it (valid bit clear)". Keep the "set valid bit with other key rows" test as is.

### R14-N1. A7's list sentence is broken by the 04:40Z insertions
Location: A7 L780-786.

Evidence:
- One clause runs `…recorded online as unprovisioned with the revision id noted, UI
  brainstorm ruling 2026-10-05 04:40Z) for "BOOTSEL not seen" … and for "Retired"`. A
  comma or "and" is missing before "for 'BOOTSEL not seen'".
- In the next clause, `…; there is no retired-key id in v1 (UI brainstorm ruling
  2026-10-05 04:40Z), the policy check, the address lines, and the printed grouping…`,
  A7's deliverable list resumes inside the "no retired-key id" clause.

Fix:
- Add the missing comma.
- Turn "there is no retired-key id in v1" into a parenthesis or a separate sentence.
- Restart the deliverable list with "; and A7 also holds the policy check, …".

### R14-N2. Leftover pre-04:40Z wording in H0 and the "disagree" sentences
Location: H0 Delivers L340 ("by row address and per board revision"). H0 L328-330, §7
L1440, risk 2 L1451, §9 item 10 L1524 ("two reads disagree … a third sealed unit").

Evidence:
- "Per board revision" should be "per revision id".
- Under 04:40Z, two reads that disagree simply give two different revision ids, each with
  one read. The third sealed unit then makes up a second read for one of them, so
  "disagree" is now just a special case of "fewer than two qualifying units". The text is
  not wrong, and it matches spec L419-422, but it repeats a 04:15Z mechanism that the
  revision id absorbs.

Fix: "per revision id" in H0 Delivers. Optionally reword "if the second read gives
another revision id" to say that each id still needs its second read.

### R14-N3. The §1 out-of-v1 list and the §0 baseline row lag the spec
Location: §1 L59-64. §0 UI-spec row L44.

Evidence:
- Spec §13 L1906-1909 now lists "fork key rotation, one design item for Brian". The
  plan's "Out of v1 (UI spec §13)" list omits it. It is in §9 item 15 only.
- The §0 row for draft 22 names the rulings of 03:07Z to 03:55Z. Draft 22 has since
  folded 04:00Z, 04:15Z (with addendum), 04:30Z and 04:40Z (spec status L94-102).

Fix:
- Add "fork key rotation (§9 item 15)" to §1's out-of-v1 list.
- Extend the §0 row's ruling list.

### R14-N4. "Pair" survives in live text in another sense, against the preamble's literal claim
Location: §4 table L271-274 ("FOLLOWUPS pair"). §6 L1393 ("so no pair waits on the
other").

Evidence: these use "pair" to mean "two items", not the revision pair, so they are
harmless. But the R13 preamble claims "Live text no longer uses 'pair'", and a grep-based
sweep check trips on them.

Fix: §6 "so neither waits on the other". Leave the FOLLOWUPS term.

### R14-N5. Spec-side wording to send to the UI thread
Location: spec §4.4 provisioning Failures, first bullet, L554-557. Spec §4.4 expected-state
image-check paragraph, L441-450.

Evidence:
- "a precheck fault, or the state changed between reads (sub-id (i)): condemned" reads
  as if every precheck fault is (i). Step 1, L481-485, and plan S4 L1029-1032 split faults
  into (i), (ii) and (iii).
- The image-check paragraph describes (b), then (a), then "a revision id the running
  release has no record of is refused". Plan S4 L1074-1082 orders (b), then the refusal,
  then (a). (a) needs the reference for that id, so the refusal must come before it.
  The plan's order is the necessary one, and the spec's prose order differs.

Fix (spec thread):
- "a precheck fault (by its sub-id), or the state changed between reads (sub-id (i))".
- Move the "refused" sentence before "Then (a)".

### R14-N6. S4's production-profile triggers reuse the labels (i) and (ii)
Location: S4 L1116-1122. The sentence reads "(ii) The rehearsal key hash … condemned
(UI §4.4's unexpected-key rule) as sub-id (i)".

Evidence: in the same paragraph, the trigger labels (i) and (ii) collide with the
OTP-mismatch sub-ids (i), (ii) and (iii) that the 04:15Z to 04:40Z folds made central.
This predates 04:40Z, but it is now confusing.

Fix: label the triggers (1) and (2), or "first trigger" and "second trigger".

## Checks with no finding

- 04:40Z A:
  - no retired-key state, A7 id, precheck row, image-check row or S4 test remains in live
    text;
  - any slot-1 key other than the pinned hash is (i) (apart from the prefix wording,
    R14-M4);
  - the retired-key-hash field is empty in v1 (erratum 12, S3, E4a);
  - one deferred §9 item 15 is merged with the slot-2 item;
  - the S3 Done-when keeps the tampered retired-key field test, which is still
    meaningful for an empty, signed field.
- 04:40Z B:
  - the revision id's definition and inputs are identical across §3b, §3a, erratum 7, H0
    and S4;
  - check characters are computed over the CHIPID and the revision id (A7, A11, A9 holder
    gates);
  - the two-unit rule is per revision id (H0, §7, risk 9);
  - a different id on the same CHIPID is (iii) (§3b, §3a, A7, S4 and its Done-when);
  - an unknown id is refused at both checks;
  - (a) is checked against the reference for that id;
  - the S7 Depends and Done-when require #4's exact revision id, and S7b follows them.
- 04:40Z C: one outcome, "refused: revision unknown", with one A7 id, recorded
  unprovisioned at the precheck (but see R14-M1 for the image check).
- 04:40Z D:
  - A7 and S4 make any key fault (valid bit without a matching hash included) and any
    state change between reads (i);
  - the S4 Done-when has "a state changed between reads shown as (i)" and "each precheck
    fault shown with its sub-id by name".
- Spec agreement (draft 22): §4.6.2's manifest list (a pinned key hash, a retired-key
  list empty in v1, reference data keyed by revision id, read only from the signed
  manifest) matches erratum 12 and S3. §13's rotation item matches §9 item 15. The §4.4
  revision-id definition, the two-read rule, the "refused: revision unknown" precheck
  outcome, the image check's (b) and (a), the sub-id definitions, the single Retired
  state with the custody rule, and the R13-M2 offline image-suspect follow-up for (i)
  and (ii) all match S4, A7 and A9, except R14-M1, R14-M4 and the spec-side N5.
- No rule change beyond the rulings was found in the 7692576 to ad31378 diff. The other
  edits are R13-N1 (Brian in R2 Depends and the §6 R2 row), R13-N5 (§9 item 13), R13-N6
  (R2's online-app `rehearsal` test build), R13-N8 (risk 9) and R13-M2 (the offline
  follow-up for (ii)). Each one matches its finding.
