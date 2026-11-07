**⚠ r2: 0C/1I/5M/3N**

# Review: Preset multi-role plan r2 (Sonnet, medium)

Artifact: refugium-wallet PR #82, fold commit 959ba93 (script-applied from the Opus architect appendix, 73 edits + Step T) and the text it touches. Worktree /scratch/cache/wt-rw-preset-plan.
Fold accounting: all findings below are [fold] (959ba93; Opus architect appendix, applied by script); 0 pre-existing counted.

## Checks run
- Transcription: re-applied the appendix to a `git archive 2c21470` copy with scripts/apply-architect-appendix.py ("73 edits applied"); `cmp` of the six touched files against 959ba93 = identical. The fold is a faithful copy of the architect text. Every finding below is therefore an architect-text defect, not an applier defect.
- `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh static`: rc 0, 0 failures, 12 red proofs ok incl. the new "DISP parked to the r1 fold". Without FOLLOWUPS the gate prints its usage and exits 2.
- `red G3` as printed: runs, fails only because the rows are not written yet (expected).
- G0 (3) grep run as printed on HEAD and on origin/build/w14s2-s5 (git grep, same patterns): every hit maps to a CHANGE/CHANGE+ name (s4_people_gate_order G4, s4_picker_type_gating, gate_limit_legs, s4p_page_intros_and_statuses, s4_secondary_date_mint_refusal G2, s5p_too_many_seeds via the new CHANGE+ line). A repo-wide grep of S5 for the A16 and A15 old texts also finds only tests in CHANGE lines (create_round.rs 1089/1141 = step2_gate_order/step2_gate_notices G4; mr-gui 1956-1975 = create_step2_gate_on_screen G7).
- Kill rows: every API the two new rows name exists on S5 (`CreateHandle::set_api`/`set_clock`, `MovedClock`, `bmo_at_step5`, `TIP_AGE_LIMIT_SECS`, `on_open_step`'s `ok && n ==` at create_round.rs:366, `start_mint` `clock.as_ref()` at :632). Traced both planted mutants: `||` makes opening step 1/2 call `start_path_call` (count 1, not 0); `&SystemClock` makes `JobRun` refuse the 1-day-old tip so `run.tip()` is None and `api.create` is not called (run_mint, run.rs:283-289). Both rows fail on their mutant as described. (Rows are not written yet; traced, not run.)
- Advice lens: A16 "untick Creator for <row title>" (second Creator row, items 4 before 5): follows to a legal state in Preset and Build my own (Creator checkbox always enabled, spec :102). PT-4/PT-5 on Co-signer+Executor name the seat-holding role ("untick Co-signer"): correct. A15 groups: only the two heir pills can share a reason, so the ", "/" and " join for 3+ names is unreachable. G6 no-card line verified against S6 spec (SPEC_w14s2_s6_kits.md:138, S6-E7) and PM-08 rows: "Bob's kit (Executor)" / "Bob's kit" correct.
- Fix texts below were applied to a scratch copy and the static gate re-run: 0 failures.

## Important

### I-1 [fold] G8 (and G6-last) must write `closed (GREEN <G> <sha>)` with "G8's own" sha, which a commit cannot contain
- Where: PLAN_preset_multi_role.md:214-217 (G8 text from Edit 13), reached also by :94-98 (G6's GREEN writes `s4-wd-s1-m1-kit-notes-disclosure` and `preset-spec-r1-m3-k2-nocard-kit-title` lines when G6 runs last) and by every `apply G8 close:` DISP (e.g. s4-close-fix-r1-n1, n2, preset-architect-walk-cites, r1-n1, r2-m1, r2-n1).
- Failure: the entry is written inside the commit whose sha it must name. A sha of the commit being made is unknowable; the implementer must choose (amend and rewrite the sha, a follow-up commit, a placeholder, the parent sha). Each choice yields a wrong or unverifiable citation, and G8 is "a single commit". Existing FOLLOWUPS entries use `closed (GREEN G5)` with no sha, so the new form is also new convention.
- Fix text (PLAN:214-217): replace "<sha> that GREEN commit, G8's own for\n`apply G8`;" with
  "<sha> that GREEN commit; for `apply G8` (and for G6's lines when G6 runs last, whose GREEN commit writes them) a commit cannot name its own sha, so the entry reads `- Status: closed (GREEN <G>)`, as existing entries do;"
  (Applied to a scratch copy; plan gate static: 0 failures.)

## Minors
- M-1 [fold] Stale counts and a stale group after the row move: PLAN:130 "plus the seven changed `create_menu` tests" (8 CHANGE G2 lines now, and the new row `pm_s4_picker_reason_lines` is not named; fix: "plus `pm_s4_picker_reason_lines` and the eight changed `create_menu` tests"); PLAN:147 "adds the eight G3 rows" (nine since `pm_row_title_lists` moved; fix: "nine"); PLAN:406 "`pm_row_title_lists` (G5)" (fix: "(G3)"); PLAN:82 group table "| G5 | the request, item 4, row-title lists |" (fix: drop ", row-title lists"). The gate (FILTER/index) catches a missing row, so this misleads rather than breaks.
- M-2 [fold] New row `pm_s4_picker_reason_lines` has no entry in "Row legs" (what it asserts beyond the spec cell and the wrong build it catches); the brief's test "fails on the wrong implementation it names" has nothing to test. Fix: add after the `pm_s4_classic_needs_lock` leg: "- **`pm_s4_picker_reason_lines`** (G2). Legs as the spec cell. RED: the stub panics. Catches one line per disabled pill instead of per distinct reason, lines not in `PathKind::ALL` order, and the heir pills' old text \"For one heir: tick one person.\"."
- M-3 [fold] Kill-row text not updated for the two added rows: gate header scripts/plan-preset-gate.sh:20 "the four kill-row mutants" and PLAN:415-419 ("the build report lists the four runs") still count only the first two rows' mutants; the two new rows' mutants (`||`, `&SystemClock`) are in no "planted mutants / build report" list. Fix: "the six kill-row mutants" and "the build report lists the six runs (the four above and the two below)".
- M-4 [fold] SPEC_preset_multi_role.md:518 (PM-10, closed spec) still says `create_texts_are_the_specs` "loses the retired item 4 text"; the fold's PLAN:126 now says G1 does not touch it (it lives in `WALK2_PR3_SPEC`, tested by `create_pr3_texts_are_the_specs`, G5). Contradiction a G1 implementer can trip on. Fix: add to PLAN:126 "(this overrides spec PM-10's 'loses the retired item 4 text' for `create_texts_are_the_specs`; G5 deletes it from `WALK2_PR3_SPEC`)".
- M-5 [fold] G6-last merge (PLAN:88-98): "resolve conflicts keeping both sides" cannot hold when S6's new tests/code call Row API G3 deleted (`set_role`, `role`); the merge commit then does not compile and the only instruction is the generic STOP. Say so: "S6 code or tests that call a G3-deleted item are ported to the new API in this commit (a STOP only if a test's expectation, not its call, changes)", the wording already used at PLAN:~372.

## Nits
- N-1 PLAN:128 heading "(PM-13 A1, A2, A4, A7, A11, A12)" omits A15, which G2 now implements.
- N-2 `picker_reason_lines()` with the picker closed: undecided (the natural result is an empty Vec).
- N-3 `pmp_gui_mint_worker_clock` needs a `script()` variant with the Mint tip time at the clock's time and "makes one create call" means a count delta after the earlier path call; one sentence would settle both.

## Parks / design (ungraded)
- The two S6 DISP lines are quoted across a line break in PLAN:~337-341 ("each on its own line" says it).

C / I / M / N
0 / 1 / 5 / 3
