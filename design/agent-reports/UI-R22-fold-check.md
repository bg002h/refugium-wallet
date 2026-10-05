# UI spec fold check R22 (re-check of draft 22, e40455b)

Tally: 0C/0I/7M/4N

Lnn = line of design/SPEC_ui_refugium_wallet.md at e40455b; "plan Lnn" = line of
design/IMPLEMENTATION_PLAN_mr_gui_v1.md (draft 8) at e40455b. Read: `git diff e96d8b2 e40455b`
for both files, UI-R21-fold-check.md, PLAN-R8.md, spec header (L69-83), §4.4 (L300-590),
§4.6.2 "Later releases" (L796-808) and check sheet (L944-950), §12 (L1760-1771), §15 R20/R21
tables (L1920-1948); plan header, §0, erratum 7, §3a, H0, E3a/E3b, A7, A9a, A9, A10, A11, S4,
§10 R8 table. The 03:40Z ruling text itself was not read (no thread access; hearthbot tools
not used), so "faithful" means consistent with the confirmed reading in the task, the spec's
§15 R21 table and the plan's §10 R8 table.

## Answer

1. Folds. Every R21 id (I1, M1-M4, N1, N2) and plan R8-M4 has a §15 row, and each row's
   claimed text is present. The 03:40Z rulings are reflected in §4.4:
   - expected OTP state: registry = CHIPID + pair + state (L362-364, L395-396); reference
     retail unit defined (L380-383); recorded row sets ship in the signed Sitting release,
     later pairs only via a later signed release (L387-390); unrecorded pair: not condemned,
     not provisioned, engraves nothing (L391-394); white label claiming an unrecorded
     version "is such a pair" (L394, R21-M2);
   - image check (a) no registry lookup, fork-keyed + unrecorded pair condemned (L400-404);
     (b) pair on the check sheet beside the CHIPID, shown by the check, different pair for
     the same CHIPID condemned (L404-407); a different CHIPID follows the CHIPID row
     (L407-409); "unknown engraver" is gone from normative text (only in §15 history rows);
   - precheck reads all rows, then revision-independent rows (fault condemns), then the pair
     (unrecorded: not provisioned), then per-revision rows (condemn) (L425-437);
   - exposure question at the precheck only if the registry shows the CHIPID took seeds
     (L438-441);
   - outcomes condemned / not provisioned / retired in step 1, the failure rows (L475-476)
     and "Retired" (L492-502); "may still engrave public plates" is attached only to
     retired (L492, L500), the step-1 clause removed;
   - §4.6.2 check sheet carries the pair (L947-949); header (L78-82) names R21 and 03:40Z;
     §15 R20-M2 row marks the 03:25Z sentence as replaced.
   Residual gaps are Minors R22-M1 to M7 below (data path for "took seeds", the registry
   "only"/"no record" wording, how the pair reaches the online app, image-check failure rows,
   CHIPID-vs-OTP verdict order, a public-plates allowance outside "retired", and the precheck
   message).
2. No rule change beyond the rulings found. The consent text is untouched except the §12
   rewrap (L1763-1770, wording identical): consent now only for `--reorder-slot` and
   `--lockup-slot`; never for `--lockup-no-window` or `--open-slot`; re-entering kit-note
   lines in every case; the "consents entered" mark (set at create, asked once after a
   restore, "lines lost"/"none" set it). One new rewrap leftover (R22-N1).
3. Plan agreement (S4 plan L841-944, H0 plan L244-271, A9 plan L703-754, A11 plan L764-775,
   §3a plan L206, erratum 7 plan L162-170): agree on the pair, reference data in the signed
   release, precheck order, the three outcomes, the exposure-question condition, (a)+(b),
   "different CHIPID not condemned", check-sheet pair line (A11), registry pair (A9).
   R21-M3, M4, N2 are folded on the plan side (S1, A9/M0b, erratum 7 "board version").
   Differences: A9 stores "taken seeds", which the spec's registry "only" list omits
   (R22-M2); H0's "a board never becomes its own reference" has no spec counterpart (R22-N3);
   plan §0 baseline row is stale again (R22-N2).
4. External facts: the diff adds no new external fact. Its new content is process data
   (reference-unit rule, release-carried row sets, check-sheet pair) internal to the project.
   The silicon-revision source (`picotool info -a`, boot ROM byte 0x13) was verified against
   picotool `main.cpp` in R21 and PLAN-R8 and is unchanged, so no WebFetch was needed.

## Findings

### Minor

- **R22-M1. The precheck's exposure question depends on registry data the offline precheck
  does not have, and the spec does not say where it is asked** (§4.4 step 1 L437-441; plan S4
  L862-866, A9 L707-711).
  - Spec: "The exposure question (image check, below) is asked here only when the registry
    shows this CHIPID has already taken seeds". "Here" is the provisioning precheck on the
    offline computer. The registry is the online app's, and §4.4 (a) states the offline side
    makes "no registry lookup". This is a smaller copy of R21-I1.
  - The plan has an implicit path: S4 hands each row's outcome as an A7 menu id to A9, which
    holds the "taken seeds" flag. The spec says nothing of it.
  - Fix: say the precheck shows the condemnation and its row id; the online app, when the
    user enters it against that CHIPID, asks the exposure question only if its registry shows
    the CHIPID has taken seeds.

- **R22-M2. The registry and "no record" wording still contradict the folded rules**
  (§4.4 L360-364 vs L404-407 and L438-440; plan A9 L707-711).
  - L360-361: the expected state is fixed so that "no record of a unit's own values needs
    keeping". But (b) now requires the unit's own pair to be written on the check sheet at
    provisioning and compared at every image check. That is exactly such a record (R21-I1
    raised this sentence).
  - L362-364: "the engraver registry records **only** each engraver's CHIPID, its pair and
    its state". L439-440 needs "the registry shows this CHIPID has already taken seeds", and
    plan A9 stores that flag (plus custody ticks and misengraving count). Taken seeds is not
    one of the states (provisioned, retired, condemned, unprovisioned).
  - Fix: "no record of a unit's OTP row values needs keeping; its pair is written on the
    check sheet"; drop "only" or add "whether it has taken seeds".

- **R22-M3. No step puts the pair into the online app, yet the spec compares the check sheet
  with "the online app's copy" and the registry holds the pair** (§4.4 L348-351, L395-397,
  L404-405; §4.6.2 L947-949; plan A9 L707, A11 L767-768).
  - The CHIPID paragraph has the user type the CHIPID (with check characters) into the online
    app. For the pair, §4.4 says only "the user also writes the pair on the check sheet".
  - Yet the check-sheet item says the pair is "compared with the online app's copy", and the
    registry "keeps it unprovisioned with its pair". Neither the spec nor the plan (A9 stores
    it, A11 prints a line for it) says how the pair is entered: typed, with or without check
    characters, at the precheck screen.
  - Fix: one clause. At provisioning, the user types the pair the precheck shows into the
    online app beside the CHIPID, including for a refused, unrecorded pair. Then A9 gains the
    corresponding entry.

- **R22-M4. The image check's Failures list has no row for the two new pair outcomes**
  (§4.4 Failures L552-590 vs L400-407; plan S4 L915-916 "S4's failure rows and A7's menu ids
  are the same set", §10 R8-M8 "no new A7 row").
  - (a) A fork-keyed board with an unrecorded pair, and (b) a pair differing from the check
    sheet for the same CHIPID, are stated as "condemned" only in the expected-state
    paragraph. The Failures list has a row for a different CHIPID (L553) but none for a
    different pair.
  - (b) is a user comparison, so the check cannot select it itself. The user needs a row,
    text and menu id to report it, and its exposure handling is unstated. It is presumably
    "Other OTP differences keep the question" (L585-587), since a pair change on the same
    chip means a white-label row changed. Without a row, A7's fixed menu and A9's mapping
    have nothing to use for it.
  - Fix: add a row "The pair shown differs from the check sheet (same CHIPID): an OTP
    mismatch; the engraver is condemned, and the custody question decides exposure as for
    other OTP differences". Say that (a) reports as the OTP-mismatch row.

- **R22-M5. Order between the user's CHIPID comparison and the check's own OTP verdict is
  unstated, so "a different CHIPID is not condemned" can conflict with the check's automatic
  result** (§4.4 L400-409, L522-523, L553-555, L577; plan S4 L878-883).
  - The check does not know the check-sheet CHIPID (no plan stick; only the plan id and
    session are typed). It compares OTP rows automatically. A wrong board connected by
    mistake therefore gets its OTP verdict regardless:
    - a retail unit has slot 1 empty and `KEY_VALID` 0x1 ("An OTP mismatch ... condemned",
      L577);
    - a pre-keyed board such as SeedHammer #3, or one keyed outside Refugium, may carry the
      fork key with an unrecorded pair ((a): condemned).
  - The ruling (and plan S4 "A different CHIPID ... is not condemned") says such a board
    follows the CHIPID row. (a)'s premise ("its pair was recorded when it was provisioned")
    holds only for boards provisioned by a Refugium precheck, not for #1-#3 (plan L1162-1171).
  - Fix: state that the check shows the CHIPID and pair and asks the user to confirm them
    against the check sheet before it evaluates or reports any OTP row. On a different
    CHIPID it stops at the CHIPID row and records no verdict for either engraver.

- **R22-M6. The provisioning "BOOTSEL not seen" row still allows public plates for a unit
  that is neither retired nor provisioned** (§4.4 L477-479 vs L499-502 and the confirmed
  reading "may still engrave public plates" only for retired).
  - The row says: after repeated failure, "Engrave public plates only; ms1 plates need
    another provisioned SeedHammer ...". During provisioning a unit that never reached
    BOOTSEL has had no precheck and no fork image. By the 03:40Z rule for an unrecorded pair
    ("not provisioned ... engraves nothing"), it cannot take Refugium payloads.
  - The row is pre-existing text, but it now sits outside the three-outcome set (condemned,
    not provisioned, retired) that the ruling establishes.
  - Fix: name its outcome. It is not provisioned: engraves nothing until BOOTSEL is reached,
    a helper reaches the button, or another unit is used. Alternatively, ask the thread
    whether it is "retired".

- **R22-M7. The precheck's condemned message is the old non-condemned text** (§4.4 step 1
  L437-438 vs L495-497).
  - Step 1 still shows only "Someone has changed this SeedHammer. Never type a seed into
    it." That message used to be followed by the removed "(It may still engrave public
    plates ...)".
  - Under the ruling a precheck fault is condemned, whose text is "Never use this SeedHammer
    again for any plate; destroy its flash chip ...". The step-1 message alone still implies
    public plates are fine.
  - Fix: follow it with the condemned text, or say "condemned (below)" as the image-check
    rows do.

### Nit

- **R22-N1. New rewrap leftover from the R21-N1 fold** (§4.6.2 L800-802: "... older than" /
  "its" / "own [R17-M4]. ..."). §15 says "Later releases" was rewrapped, but the rewrap left
  a one-word line. Short fragments also remain in the expected-OTP-state paragraph that §15
  says was rewrapped (L370 "...cannot answer", L415 "... `DEBUG_DISABLE`"). Cosmetic.
- **R22-N2. Plan §0 baseline row stale again** (plan L36). It says draft 22 folds "R20, and
  the UI brainstorm rulings of 03:07Z and 03:25Z". Draft 22 now also folds R21 and the
  03:40Z ruling (spec header L78-82). The R8-N1 fold row (plan L1536, "§0 row names
  everything draft 22 folds") is therefore no longer true.
- **R22-N3. The reference-unit rule is looser in the spec than in the plan** (§4.4 L380-383;
  plan H0 L256-263).
  - "None touching a compared row" is literally false for #1-#3: slot 1's key rows and
    valid bit are compared by the precheck (L429). The plan says those writes are allowed.
    The spec should say "none touching a per-revision row".
  - The plan's "A board never becomes its own reference" (03:40Z per §10 R8-M2) has no
    spec sentence. L397-398 ("if the board's rows then differ from that read") implies it,
    but does not say it.
- **R22-N4. §4.6.2 "Later releases" does not list new pair records among what later releases
  carry** (L797: "fork updates, fixes, an heir's recovery decades on"), though §4.4 L388-390
  points there for them. Add "recorded retail row sets for new board revisions".

## Confirmed correct (no finding)

- §15 R21 table (L1934-1947): rows for I1, M1-M4, N1, N2 and plan R8-M4; plan-side rows defer
  to the plan R8 table, which has them (plan L1519-1541).
- Precheck: "So a rogue key on an unrecorded revision is condemned" (L436-437) matches plan
  S4 Done-when "a rogue key on a board of an unrecorded pair condemned (the key slots are
  evaluated first)".
- Erratum 7 now says "board version" and "the pair" (R21-N2 folded). §3a row and S4 match the
  spec on order, outcomes, (a), (b), and the release-carried reference data.
- A11's check-sheet line for the pair matches spec §4.6.2 L947-949. A9's registry holds the
  pair for every engraver, as spec L395-396 says.
- No dangling references: §4.6.2 "Later releases" exists (L796). "The image check's CHIPID
  row below" resolves to L553.

## Findings list

- R22-M1 precheck exposure question needs online registry data; where it is asked unstated
- R22-M2 "no record of a unit's own values" and registry "only" vs check-sheet pair and
  taken-seeds flag
- R22-M3 no step enters the pair into the online app
- R22-M4 image-check Failures lacks rows for (a)/(b) pair outcomes; exposure handling
  unstated
- R22-M5 CHIPID comparison vs automatic OTP verdict order; (a)'s premise fails for
  pre-keyed boards
- R22-M6 provisioning "BOOTSEL not seen" allows public plates outside "retired"
- R22-M7 precheck condemned message is the old non-condemned text
- R22-N1 new rewrap leftover L801 ("its"), fragments L370/L415
- R22-N2 plan §0 UI baseline row stale (R21, 03:40Z)
- R22-N3 reference-unit wording ("compared row"); "never its own reference" missing in spec
- R22-N4 "Later releases" omits new pair records
