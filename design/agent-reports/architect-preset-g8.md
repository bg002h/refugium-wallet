architect preset-g8: 3 answered; 1 prior rulings changed

# Architect: Preset build G8 STOP + G7 survivor (rw#87)

Scratch: `git worktree add --detach /scratch/cache/arch-preset-g8 c279361` plus the implementer's uncommitted G8 diff
(`git diff` of /scratch/cache/build-preset, applied with `git apply`; still byte-identical at the end of this run).
The build worktree was not edited, apart from this file. Gate outputs: /scratch/cache/arch-preset-g8-out/{before,after,final,final2,plantP1,plantP2,plantP3}.

## Q1. What the two FOLLOWUPS red proofs run against after G8

**Answer: a copy of FOLLOWUPS made by the gate that reopens the entry. Both proofs keep their entry and their removed
line, and gain a control.** The proof removes the DISP or CLOSE line from a PLAN copy *and* runs against a FOLLOWUPS copy whose
entry status is reset (`deferred-minor`, `owed-to-build`). The expected text now names the entry, so an unrelated
failure such as `s6-preset-kit-save` cannot pass the proof by accident. A control checks that each copy really
reopens its entry and that the copy with the plan's line in place gives no failure for it.

Why: the checker only asks for a DISP/CLOSE line for entries that are still open (plan-preset-check.py:254-263). G8 closes
both entries (FOLLOWUPS `preset-s4-minors-build` "closed (GREEN G2 96ad0ed)", `preset-spec-r3-m1-...` "closed (GREEN G4
c1e25e7)"), so removing the line changes nothing. Reproduced: `before` run, `FAIL red proof: removed disposition did not fail
as expected (rc=0)` and the same for "removed closing line", RESULT 2. A copy of FOLLOWUPS works before and after G8: it was also
run against `git show HEAD:design/FOLLOWUPS.md` and all proofs passed. Fixed open entries would not last: parked owners move at
landing, and no `owed-to-build` entry remains. Rejected: retiring the proofs (that leaves checks 5's two fail paths unproven);
pointing at a live parked entry (it breaks when the owner moves, and there is no CLOSE case).

Each proof can still fail (plants made in the scratch checker or gate, then reverted):
- P1 `fail("deferred-minor with no disposition: " + n)` -> `pass`: `FAIL red proof: removed disposition did not fail as expected (rc=0)`, RESULT 1.
- P2 `fail("owed-to-build %s has no CLOSE line" % n)` -> `pass`: `FAIL red proof: removed closing line did not fail as expected (rc=0)`, RESULT 1.
- P3 the fu-close sed targets `preset-s4-minors-buildX` (no reopen): `FAIL red proof control: an entry is not reopened, or fails with its line in place` and `FAIL red proof: removed closing line ...`, RESULT 2.

**Edit 1, scripts/plan-preset-gate.sh** (in part_static). After the line `  grep -v '^CLOSE preset-s4-minors-build ' "$PLAN" > "$w/plan-close"` insert:
```
  # G8 closes both entries; the two proofs reopen theirs in a copy of FOLLOWUPS so they hold before and after G8
  sed '/^## preset-spec-r3-m1-pm3-notice-seat-set$/,/^## /s/^- Status: .*/- Status: deferred-minor/' "$FOLLOWUPS" > "$w/fu-disp"
  sed '/^## preset-s4-minors-build$/,/^## /s/^- Status: .*/- Status: owed-to-build/' "$FOLLOWUPS" > "$w/fu-close"
```
Replace the two lines `  prove "removed disposition" ...` and `  prove "removed closing line" ...` with:
```
  # control: each copy holds its entry reopened, and with the plan's line in place the checker names no failure for it
  reopened() { awk -v n="$2" '$0=="## "n{e=1;next} /^## /{e=0} e&&/^- Status: /{print $3}' "$1"; }
  [ "$(reopened "$w/fu-disp" preset-spec-r3-m1-pm3-notice-seat-set)" = deferred-minor ] && [ "$(reopened "$w/fu-close" preset-s4-minors-build)" = owed-to-build ] \
    && ! env FOLLOWUPS="$w/fu-disp" python3 -I scripts/plan-preset-check.py 2>&1 | grep -q 'preset-spec-r3-m1-pm3-notice-seat-set' \
    && ! env FOLLOWUPS="$w/fu-close" python3 -I scripts/plan-preset-check.py 2>&1 | grep -q 'preset-s4-minors-build' \
    && good "red proof control: the reopened entries pass with their DISP and CLOSE lines" || bad "red proof control: an entry is not reopened, or fails with its line in place"
  prove "removed disposition" "deferred-minor with no disposition: preset-spec-r3-m1-pm3-notice-seat-set" PLAN="$w/plan-disp" FOLLOWUPS="$w/fu-disp"
  prove "removed closing line" "owed-to-build preset-s4-minors-build has no CLOSE line" PLAN="$w/plan-close" FOLLOWUPS="$w/fu-close"
```
**Edit 2, PLAN `## Gates`**: replace `  red proofs of the checker (broken copies of the coverage file and the plan must fail).` with
```
  red proofs of the checker (broken copies of the coverage file and the plan must fail; the "removed
  disposition" and "removed closing line" proofs run against a copy of FOLLOWUPS that reopens their
  entry, so they still fail after G8 closes it, and a control shows the copy passes with the line in place).
```
**Edit 3, PLAN `### G8 Housekeeping`**: after `not edit it).` (the end of the paragraph) append
` G8's commit also carries \`scripts/plan-preset-gate.sh\`'s FOLLOWUPS-copy red proofs (architect-preset-g8 Q1).`
The fold goes into G8's commit, so no separate fold is needed.

Dry run, scratch copy = the G8 edits plus Edits 1-6 (`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh static`, rc=0):
```
== part 1: plan checks          (7 ok lines; "ok   FOLLOWUPS: 6 entries dispositioned, 4 closing lines")
RESULT: 0 failure(s)
== part 2: the spec gate
ok   spec gate: 112 ok lines
ok   spec gate self-test
== part 3: red proofs of the checker
ok   red proof: deleted coverage line fails (spec units without a coverage line)
ok   red proof: bad coverage quote fails (coverage quote not on line)
ok   red proof: bad coverage row fails (is not in the index)
ok   red proof: wrong row name fails (index pm_ rows differ)
ok   red proof control: the reopened entries pass with their DISP and CLOSE lines
ok   red proof: removed disposition fails (deferred-minor with no disposition: preset-spec-r3-m1-pm3-notice-seat-set)
ok   red proof: removed closing line fails (owed-to-build preset-s4-minors-build has no CLOSE line)
ok   red proof: removed CHANGE line fails (CHANGE lines differ)
ok   red proof: CHANGE name not a fn fails (CHANGE test is no fn)
ok   red proof: removed VIA line fails (is a helper with no VIA line)
ok   red proof: removed FILTER line fails (FILTER and KILL union differs)
ok   red proof: QUOTE not in the spec fails (not in the spec)
ok   red proof: DISP parked to the r1 fold fails (parked to the plan's own r1 fold)
RESULT: 0 failure(s)
```
`s6-preset-kit-save` does not fail: the implementer's G8 DISP line for it satisfies check 5.

## Q2. sync_bands `&&` -> `||` (create_round.rs:1338:37 at c279361; 1294:37 at 6e89edcd)

**Answer: equivalent.** Why (from the code, not the report): the closure at create_round.rs:1335-1341 only decides whether
`w.pills = keep(&o.pills, &w.pills)` runs for the part at the same index. `keep` (830-838) syncs the old model to the new rows
when the old one is a `VecModel` and otherwise returns `new`. Either way the pills' *contents* equal `want`. Only model
identity changes. All eight `CrEdPart` constructions are at 875-976 (grep `CrEdPart {`). Their (kind, id) pairs are People (0,0),
Keys (1,0), (1,1) and (1,0), Units (2,0) with `pills(..)`, DecayWait (3,0), Wait (4,1), NotBefore (5,2) with `pills(..)`.
The rest use `base` = `CrEdPart::default()`, whose `pills` is an empty `ModelRc` that does not downcast to `VecModel`.
The mutant differs from the original only when exactly one of kind and id matches, and that matters only when `o` holds
a `VecModel`, which means `o` is Units or NotBefore. No other part has id 2 or kind 5, so NotBefore never qualifies.
For Units, `w` is People, Keys(1,0) or DecayWait. That part then holds Units' emptied `VecModel` in place of an empty
default, and nothing draws it: pills are drawn only at create.slint:1357-1366 (`if root.part.kind == 2`) and 1393-1398
(`kind == 5 && on`). If a Units part later replaces such a part, it reuses that model, synced to the same two pills, inside
an `if kind == 2` block created fresh because the kind changed. Focus and the drawn pills are the same as the original's.
The `sync` row compare (781) always sets the row, because kind or id differs. A test could only see the difference by
comparing `ModelRc` pointers, which is not behaviour. It survived at RED and at GREEN, as the report says. I did not
re-run it, because the ruling rests on the code above.

**Prior ruling changed (1):** architect-s4-close Edit 62 owed "rows that kill ... 1294:37". No row can kill an equivalent
mutant, so that item could never close honestly. It is replaced by the equivalence record below. The other three mutants are
still owed and are killed.

**Edit 4, FOLLOWUPS `## s4-mut-gui-focus-survivors`**: replace `- Status: closed (GREEN G7 c279361)` with
`- Status: closed (GREEN G7 c279361: kill rows for 1294:27, 1294:45, 1331:62; 1294:37 \`&&\` to \`||\` is equivalent, architect-preset-g8 Q2)`
**Edit 5, PLAN `**Kill rows** (G7)` bullet**: replace `  function name since the lines move): each must make exactly its row fail; the build report lists the` / `  four runs.` with
```
  function name since the lines move): each must make exactly its row fail, except the `sync_bands`
  part closure's `&&` to `||`, which is equivalent (architect-preset-g8 Q2: only Units, kind 2 id 0, and
  Not before, kind 5 id 2, carry pills, and no other part shares kind 2, kind 5 or id 2, so the mutant
  changes only which empty or synced pills model a part holds, never what a drawn pill shows or where
  the focus is); the build report lists the four runs.
```
The implementer's IMPORTANT is therefore resolved and is not a defect. Fold: G8 commit.

## Q3. The implementer's own G8 choices

1. `closed (GREEN <G> <short sha>)` for apply G0 to G7: bookkeeping, left alone. Machine-checked: every DISP apply/CLOSE
   entry carries its own group, and each sha resolves to that group's commit (G0 0798707, which is titled "G0: ..." rather than "GREEN G0").
   G6 entries are still open.
2. Park owner = the plan's text after `park`, verbatim: bookkeeping and what G8's paragraph says. Left alone.
3. `s4-spec-r1-m6` (owner already "S3 spec (...)") and `preset-mr-heir-check-per-kit` (closed) left as they were. Bookkeeping, left alone.
   This was the only mismatch the check found, and it is this expected one.
4. FIX duplicate: **completed (Minor).** The implementer dropped L998's "RED tree"/"Proof tree" sentences but kept its
   "A plant is a one-line edit ..." sentence, which repeats the next paragraph's "A plant is a one-line `sed -i` edit ...".
   So "plant" is still defined twice, with different wording. DISP s4-close-fix-r1-n1 says "drop the duplicate definition line".
   **Edit 6, FIX_w14s2_s4_close.md §7**: replace `... The gate runs each one as printed. A plant is a one-line edit the gate makes and then reverts.`
   with `... The gate runs each one as printed.` (the first line of §7, as G8 left it). This is not a product point.
5. The two S6 DISP lines added at G8 rather than "by the commit that brings S6 in": bookkeeping, and the text matches the ruled
   lines. The plan paragraph saying otherwise is stale. **Edit 7, PLAN Dispositions**: replace
   `The` / `commit that brings S6 in (G0 when S6 is on main at the start, else the merge before G6's RED) adds these` / `two lines here, as ruled`
   with `The` / `S6 spec fold put both entries in FOLLOWUPS before S6 merged, so G8 added the two lines above (architect-preset-g8` / `Q3), as ruled`.
   (Applied in scratch; the static run above includes it.)
None of the five decides a product point.

Not asked, open for the G7 review (not ruled here): the report says G7 dropped the 360 px role-pill wrap leg from
`create_step2_rows_on_screen`, and that the cursor leg of `pm_step2_multi_role_on_screen` is now a source check. Both narrow
plan row legs. The G7 reviewer or the next architect batch should confirm them against PLAN "Row legs".

## Essential files
- /scratch/cache/build-preset/scripts/plan-preset-gate.sh:60-95 (part_static red proofs)
- /scratch/cache/build-preset/scripts/plan-preset-check.py:236-275 (check 5)
- /scratch/cache/build-preset/crates/mr-gui/src/create_round.rs:775-838, 871-980, 1331-1365
- /scratch/cache/build-preset/crates/mr-gui/ui/round/create.slint:1357-1400
- /scratch/cache/build-preset/design/PLAN_preset_multi_role.md:231-238, 456-461, 477-553, 575-582
- /scratch/cache/build-preset/design/FOLLOWUPS.md:2487-2493 (s4-mut-gui-focus-survivors)
- /scratch/cache/build-preset/design/FIX_w14s2_s4_close.md:998-1002

Counts: answered 3; prior rulings changed 1; Critical 0, Important 0, Minor 2 (Q3.4, Q3.5), open notes 1 (G7 legs).
