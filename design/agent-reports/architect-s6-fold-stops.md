architect s6-fold-stops: 3 answered; 1 prior rulings changed (architect-s6-wholediff-i1.md Q3's number S6-W6 becomes S6-W7)

# Architect: the three STOPs of the S6 whole-diff fold (rw#88)

Inputs read: design/agent-reports/fold-s6-wholediff.md (STOP 1-3), architect-s6-wholediff-i1.md Q3
(L154-160), /scratch/cache/s6-fold-logs/green.txt (`RESULT: 2 failure(s)`: the five DISP FAILs and
"red proof: deleted coverage line did not fail as expected (rc=1)"). Scope: the three STOPs only; the
fold itself is not reviewed. Verified on a copy (below), the real worktree untouched.

## STOP 1. s1 M-1 is S6-W7; `s6-wording-review` reopens

Answer. The M-1 item (S6-T2's "A person's kit lets them recover what their own spending paths reach.")
is **S6-W7**. `s6-wording-review` **reopens** (Status `open`) and holds both owed wordings, S6-W6 and S6-W7,
with a sentence recording that S6-W1 to S6-W5 landed in PR 161. The plan's DISP `s6-wording-review` text
changes to "S6-W1 to S6-W5 landed (PR 161); S6-W6 (below) and S6-W7 (FOLLOWUPS entry) owed"
(state stays `parked`). DISP s6-spec-r1-m4 and s6-spec-r3-m7 do not change.

Why. S6-W6 is taken: FOLLOWUPS s6-spec-r3-m7 (L2949, "PROVISIONAL as S6-W6"), PLAN L196 and L225.
No S6-W7 exists anywhere (grep of design/ in the worktree; mnemonic-refugium design/WORDING_REVIEW.md
at 240b4235 has only S6-W1..W5, L2349-2357). Q3's "as S6-W6" was a numbering slip by the reviewer and
the prior ruling, not a choice, so the next free number is the only sound answer. Reopening: the entry
says closed with W1..W5, but PLAN L179 already DISPs it `parked` as the home of "S6-W6 (below)"; while it
is closed, S6-W6 lives only in a deferred-minor entry owned by "S6 build" (s6-spec-r3-m7), which the
coordinator would not read at landing. One open entry naming both is the fewest steps and keeps the
WORDING_REVIEW hand-off in one place; a new second entry was rejected (two homes for one list).
`Status: open` is plain, as all 17 open entries in the file are (no `open (...)` form exists); the
landed fact moves into Owed. Edits: Appendix A E1-E4. Fold needed: yes (these lines only).

## STOP 2. DISP lines for the five new entries: all `parked`, owner as each entry names it

Answer (Appendix A E5, after `DISP s6-no-card-line-executor-kit`):
```
DISP s6-kit-save-target-key parked the next phase that touches create_round.rs (deferred-minor, whole-diff-s6-s1.md M-2, architect-s6-wholediff-i1.md Q2)
DISP s6-whole-diff-s1-n1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s1.md N-1)
DISP s6-whole-diff-s1-n2 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s1.md N-2)
DISP s6-whole-diff-s2-m1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s2.md M1)
DISP s6-whole-diff-s2-n1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s2.md N1)
```
Why. The plan defines "parked" as "the owner is another stage; the owner is named" (PLAN L170-172), and
each entry is `deferred-minor` with an owning phase outside this build (FOLLOWUPS diff, entries at the
file's end). None is built by the fold, so `applied`/`closed` would be false; none is moot. The checker
regex is `^DISP (s6-[a-z0-9-]+) (applied|parked|closed|moot)\b` (check.py L253); the slugs keep the `s6-`
prefix (renaming them would hide them from this check). Fold needed: yes (five plan lines).

## STOP 3. Fold the new S6-1 line into line 5; the gate's proof stays `sed '5d'`

Answer. Neither offered option: the new last coverage line `unchanged but for §S6-6's extra-plate lines
S6-1 s6_creator_only_kit_save_holds_extra_plates` is removed, and its row joins line 5, which quotes the
same unit (spec L74-76, S6-1 item 4):
`4. The mk1 note, the closing checklist sentence<TAB>S6-1<TAB>s6_creator_only_kit_save_holds_extra_plates,NOT:unchanged from step 5 (SPEC_ui §8.3 items 3 to 5)`.
The plan's Coverage map sentence "Not this plan's: S6-1 items 2, 4 and 5" becomes "items 2 and 5, and
item 4 but for its extra-plate lines" (E8), since item 4 is now partly this plan's. The gate script is
not edited.

Why. A coverage line covers the unit its quote sits in (check.py L218-222); any quote for the new line
must sit in item 4 (the only place "unchanged but for §S6-6's extra-plate lines" occurs, spec L75), so
"change the new line's quote" cannot avoid covering line 5's unit. Moving the proof to another line
(e.g. `6d`) works today but leaves a unit with two lines, and the proof breaks again whenever someone
adds a second line to that unit; it also edits a gate. With one line per unit (as PLAN L447 describes
the map), `sed '5d'` uncovers item 4 again: on the copy, `COV=<5d copy> plan-w14s2-s6-check.py` gives
`FAIL spec unit at line 74 has no coverage line: '4. The mk1 note, the closing checklist sentence and
its disc'`, rc 1, the same message the fold report shows at HEAD. The test is still used (by line 5 and
by the S6-6 E11 line), so the "every S6-11 test is used" check holds. Smaller: one line fewer, no script
edit. Fold needed: yes (E6-E8).

## Verification (scratch copy)

Copy: /scratch/cache/whole-diff-s6/stops/wt (rsync -a of the worktree without its 64G `target/`; its own
copy of the git worktree dir at /scratch/cache/whole-diff-s6/stops/gitdir, so no git call touches the real
worktree's index). Applied Appendix A with the Appendix B applier: E1..E8 "applied" (each old occurs
exactly once in the current working-tree files). Plan check alone: `plan check: 10 rows, 4 CHANGE, 49 spec
units, 82 coverage lines, 54 follow-ups, 0 failure(s)`, rc 0.

Gate, the plan's Gates env (L474-476), with CARGO_TARGET_DIR a fresh /scratch/cache/whole-diff-s6/stops/target
(not the plan's shared /scratch/cache/w14s2-s6-build-out/target, so the copy cannot reuse or poison the
build's artefacts under the same workspace-relative paths; see build report "CI run 42475984620 diagnosis"):
`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md SPEC_UI=design/SPEC_ui_refugium_wallet.md
CARGO_TARGET_DIR=/scratch/cache/whole-diff-s6/stops/target OUT=/scratch/cache/whole-diff-s6/stops/gate-out2
scripts/plan-w14s2-s6-gate.sh green > /scratch/cache/whole-diff-s6/stops/gate.out 2>&1`

Result (grep of gate.out): no FAIL line; part 1 `plan check: 10 rows, 4 CHANGE, 49 spec units, 82 coverage
lines, 54 follow-ups, 0 failure(s)`; part 3 `ok   red proof: deleted coverage line fails (has no coverage
line)` and the other seven red proofs ok; spec gate 52 ok lines; filters G0-G7 and CHANGE lists ok; GREEN
G0-G7 ok; ci fmt, nextest, doc, clippy, clippy-windows, deny-self-test, codec-check (+self-test),
unwrap-deny, run-decision-test, code-docs-check all ok; `812 tests run: 812 passed (1 slow), 15 skipped`;
47 `ok` lines.

RESULT: 0 failure(s)

## Notes for the coordinator (not rulings)
- The mutation gate is still owed after the fold commit (fold report "Not run"); unchanged by these edits.
- Observation only, not reviewed: PLAN L451 says "the spec's 48 units" while the checker counts 49 after
  the fold's S6-E11 paragraph; prose, no gate reads it.
- Brian's alone: none.

## Open questions
None.

## Essential files
- /scratch/cache/build-w14s2-s6/design/FOLLOWUPS.md:2807-2814 (s6-wording-review), 2943-2949 (s6-spec-r3-m7), 4204-4242 (the five new entries)
- /scratch/cache/build-w14s2-s6/design/PLAN_w14s2_s6.md:170-210 (DISP block), 447-455 (Coverage map)
- /scratch/cache/build-w14s2-s6/design/PLAN_w14s2_s6-coverage.tsv:5, 82-83
- /scratch/cache/build-w14s2-s6/design/SPEC_w14s2_s6_kits.md:74-76
- /scratch/cache/build-w14s2-s6/scripts/plan-w14s2-s6-check.py:208-240, 253-260
- /scratch/cache/build-w14s2-s6/scripts/plan-w14s2-s6-gate.sh:60-88

## Appendix A: exact edits (old between `<<<` and `>>>`, new after `>>>`; files relative to the worktree; copy between the ~~~~ fences verbatim, it is the applier's input `edits.txt`; E6 and E7 hold literal TAB characters, as the TSV does; a copy is at /scratch/cache/whole-diff-s6/stops/tools/edits.txt)

~~~~
@@@ E1 design/FOLLOWUPS.md (s6-wording-review Status: reopen)
<<<
- Status: closed (mnemonic-refugium PR 161, merge 240b4235: S6-W1 to S6-W5 in design/WORDING_REVIEW.md@240b4235:L2349)
>>>
- Status: open
@@@ E2 design/FOLLOWUPS.md (s6-wording-review Source)
<<<
- Source: design/SPEC_w14s2_s6_kits.md §S6-6, §S6-4, §S6-12 item 5 (auto-approved, Brian 2026-10-14)
>>>
- Source: design/SPEC_w14s2_s6_kits.md §S6-6, §S6-4, §S6-12 item 5 (auto-approved, Brian 2026-10-14); S6-W6 design/agent-reports/review-w14s2-s6-spec-r3.md M-7 (FOLLOWUPS s6-spec-r3-m7); S6-W7 design/agent-reports/whole-diff-s6-s1.md M-1 (ruling architect-s6-wholediff-i1.md Q3, number architect-s6-fold-stops.md STOP 1)
@@@ E3 design/FOLLOWUPS.md (s6-wording-review Owed: landed part, S6-W6, S6-W7)
<<<
(§S6-4, PROVISIONAL layout).
>>>
(§S6-4, PROVISIONAL layout). S6-W1 to S6-W5 landed (mnemonic-refugium PR 161, merge 240b4235: design/WORDING_REVIEW.md@240b4235:L2349). Still owed, the coordinator adds them at the S6 landing: S6-W6 Build my own's step 5 "Keep a copy" text ends "Each holder needs their own kit's part (step 5 shows which)." but its kits are on step 6 (FOLLOWUPS s6-spec-r3-m7; plan S6-W6). S6-W7 S6-T2's "A person's kit lets them recover what their own spending paths reach." (§S6-2, Brian's walk-ruled words, K1) overstates an Executor-mode heir's kit (one seed plate; mr's notes say "this kit alone cannot find this set's funds: the card is with executor helper1" in probe heir-m15d) and the Executor's kit (it signs nothing); the card's no-card line corrects it on the same page, so it fails closed; not changed in S6.
@@@ E4 design/PLAN_w14s2_s6.md (DISP s6-wording-review)
<<<
S6-W1 to S6-W5 and S6-W6 (below)
>>>
S6-W1 to S6-W5 landed (PR 161); S6-W6 (below) and S6-W7 (FOLLOWUPS entry) owed
@@@ E5 design/PLAN_w14s2_s6.md (DISP lines for the five new entries)
<<<
DISP s6-no-card-line-executor-kit closed GREEN G2 (filed by S0 F1)
>>>
DISP s6-no-card-line-executor-kit closed GREEN G2 (filed by S0 F1)
DISP s6-kit-save-target-key parked the next phase that touches create_round.rs (deferred-minor, whole-diff-s6-s1.md M-2, architect-s6-wholediff-i1.md Q2)
DISP s6-whole-diff-s1-n1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s1.md N-1)
DISP s6-whole-diff-s1-n2 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s1.md N-2)
DISP s6-whole-diff-s2-m1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s2.md M1)
DISP s6-whole-diff-s2-n1 parked W14S2 end-of-cycle (deferred-minor, whole-diff-s6-s2.md N1)
@@@ E6 design/PLAN_w14s2_s6-coverage.tsv (line 5: S6-1 item 4 gains the I-1 row)
<<<
4. The mk1 note, the closing checklist sentence	S6-1	NOT:unchanged from step 5 (SPEC_ui §8.3 items 3 to 5)
>>>
4. The mk1 note, the closing checklist sentence	S6-1	s6_creator_only_kit_save_holds_extra_plates,NOT:unchanged from step 5 (SPEC_ui §8.3 items 3 to 5)
@@@ E7 design/PLAN_w14s2_s6-coverage.tsv (last line: the second S6-1 item 4 line removed)
<<<
s6_creator_only_kit_save_holds_extra_plates,GATE:S6-M10
unchanged but for §S6-6's extra-plate lines	S6-1	s6_creator_only_kit_save_holds_extra_plates
>>>
s6_creator_only_kit_save_holds_extra_plates,GATE:S6-M10
@@@ E8 design/PLAN_w14s2_s6.md (Coverage map: item 4 is no longer wholly not this plan's)
<<<
plan's: S6-1 items 2, 4 and 5 (unchanged from step 5, SPEC_ui section 8.3); the PROVISIONAL words (WORDING_
>>>
plan's: S6-1 items 2 and 5, and item 4 but for its extra-plate lines (unchanged from step 5, SPEC_ui section 8.3); the PROVISIONAL words (WORDING_
@@@ END
~~~~

## Appendix B: applier (`apply.py`, the same as architect-w14s4-spec-stops.md Appendix B; run: `python3 -I apply.py <worktree> edits.txt`)

~~~~python
import re, sys
root, edits = sys.argv[1], sys.argv[2]
txt = open(edits, encoding="utf-8").read()
parts = re.split(r"^@@@ ", txt, flags=re.M)[1:]
for part in parts:
    head, _, body = part.partition("\n")
    if head.startswith("END"): break
    eid, path = head.split(" ")[:2]
    old = body.split("<<<\n",1)[1].split("\n>>>\n",1)[0]
    new = body.split("\n>>>\n",1)[1].rstrip("\n")
    f = root + "/" + path
    s = open(f, encoding="utf-8").read()
    n = s.count(old)
    if n != 1: print(f"{eid}: old occurs {n} times"); sys.exit(1)
    s = s.replace(old, new, 1); open(f, "w", encoding="utf-8").write(s)
    print(f"{eid}: applied")
~~~~

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit; 3 STOPs answered; 1 prior ruling changed (a number only); gate RESULT: 0 failure(s).
