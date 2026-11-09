**⚠ Important: G7's call-site list was incomplete. Two UI-driven tests (Heir role pill as a Tab) and three invoke sites were missing. Fixed by the fold below.**
architect preset-g7: 2 answered; 0 prior rulings changed

# Architect: Preset build G7 STOP (rw#87)

Inputs: briefs/architect-standing.md, architect-q-preset-g7.md; build-preset.md "Continuation from G2";
PLAN_preset_multi_role.md G3 (144-156), G7 (194-209), STOP (48-53), CHANGE/CHANGE+ (312-367); SPEC PM-1 (67-139),
PM-3 (165-203); SPEC_ui 4600-4614; scripts/plan-preset-gate.sh, plan-preset-check.py; mr-gui create_round.rs
202-245, create.slint 515-517, 1137-1143. Scratch: /scratch/cache/arch-preset-g7 (`wt`, `dry` = detached
worktrees at 8560990; build-preset untouched apart from this report).

## Q1. Old callbacks: keep or replace?

**Answer: (b) replace.** `set-role` and `toggle-letter` are deleted. Every test that calls them is listed as
CHANGE+ G7 and changes its calls by one mechanical rule. A new `common::role_index` maps role words to
indexes. The gate also lists and runs the round_screens and node_screen CHANGE tests.

Why: G3 already ruled the same thing for the model: "The retired `role`, `set_role` ... are deleted, not
kept as shims" (plan 155-156). The plan's compile-forced rule (365-367) adds callers as CHANGE+, and it is
a STOP only if an expectation changes. Option (a) would leave a production callback the holder can no
longer reach. About 75 tests (the shim log below) would then drive step 2 through that shim instead of
through the holder's checkboxes. That is a coverage gap in the tests, which is a defect class Brian ranks
first. Holder-visible behaviour is the spec's under both options, because only test calls change.

Measured, not assumed:
- **Census.** `grep invoke_set_role|invoke_toggle_letter` over mr-gui tests finds 46 call lines in 16 fns.
  The STOP's list missed create_round_behaviour.rs 1715 and 1724 (in `create_step2_rows_on_screen`, already
  CHANGE G7) and round_screens.rs 8225 (`create_step5_executor_on_screen`).
- **Shim log.** I added logging to the scratch bridge (`on_set_role` and `on_toggle_letter` log the row's
  roles first) and ran `create_round_behaviour`, `node_screen` and `round_screens`: `112 tests run: 109
  passed, 3 failed`. The 3 failures are the known G7 CHANGE tests. The log has 609 calls from 75 tests:
  - Every SET is on a row holding no role or the same role, with two exceptions.
    - `create_step2_rows_on_screen`: Cosigner, disabled on owner-heir, so a no-op either way. Already
      CHANGE.
    - **`walk1_m1_pick_keeps_focus` (round_screens.rs 5427)**: Heir on a Creator row. The test presses
      Space on the role pill, found as `("Heir", AccessibleRole::Tab)` (5441).
  - Every TOG is on a row whose roles are exactly [Creator], [Heir] or [Cosigner] (147 + 151 + 7). The old
    bridge's "first non-Executor role" is therefore always the role the test gave the row.
  - So the tick-then-untick never mattered at any invoke site.
- **UI-driven sites** (missed by the STOP, so a G7 GREEN STOP was coming). `walk1_m1_pick_keeps_focus`, and
  `stop_8_inputs_disabled_during_mint` (create_round_behaviour.rs 456: `disabled(AccessibleRole::Tab,
  "Heir")`). PM-1 item 2 turns the pill into a checkbox, and Build my own's `TickBox` is
  `accessible-role: checkbox` (create.slint 550) labelled `r.label()`. So the expectation change is spec-made
  and exact: Tab becomes Checkbox, label "Heir" kept. No other test finds a role control by its role word
  (grep `"(Creator|Co-signer|Heir|Executor)"` outside invoke calls: only these two and lines 1621/1632 of
  CHANGE `create_step2_rows_on_screen`).

**The rule for each call site** (the plan text is in the script below):
- `invoke_set_role(r, X)` becomes `invoke_tick_row_role(r, common::role_index(X), true)`.
- `invoke_toggle_letter(r, L)` becomes `invoke_toggle_row_letter(r, common::role_index(X), L)`, X the role
  the test gave row r.
- New `pub fn role_index(role: &str) -> i32` in tests/common/mod.rs: creator 0, cosigner 1, heir 2,
  helper 3, panic otherwise. The module already has `#![allow(dead_code)]`.
- If a row holds another role at the call, that is a STOP.
- The helpers change the same way: `fill_steps_1_and_2`, `step2_with`, `create_steps_1_and_2`,
  `refused_remint_on`, `walk_to_minted`. Tests that reach the callbacks only through these helpers get no
  CHANGE+ line, as G3's helpers did (plan 364-365).
- The two Tab sites become Checkbox.
- The calls change in G7's RED commit, because they are compile-forced.

**What changes** (fold needed; one anchored script; each old text must match exactly once, or for the
loop exactly twice): `/scratch/cache/arch-preset-g7/bin/apply-g7-callsites.py <repo root>`
(sha256 556976c0…):
- PLAN P1: the "What the build changes" list names the mr-gui test files and `role_index`.
- PLAN P2: the G7 S5-overlap line.
- PLAN P3: G7 gains the rule above.
- PLAN P4: 12 CHANGE+ G7 lines.
  - create_round_behaviour: `create_step2_page_order`, `create_cleared_notice_on_screen`,
    `create_step4_first_words_on_screen`, `stop_2_save_waits_on_screen`,
    `ratify_item_34_guided_consent_text`, `ratify_item_34_save_dialog_waits_guided_text`,
    `stop_8_inputs_disabled_during_mint`.
  - round_screens: `create_rail_on_screen`, `create_step5_executor_on_screen`, `walk1_m1_pick_keeps_focus`.
  - node_screen: `node_states_6_7_9_reach_other_screens`.
  - w38_xvfb: `w38_real_x11_shift_tab_on_minted`.
- PLAN P5: the compile-forced sentence (366) also covers G7.
- PLAN P6: see Q2, call 6.
- GATE: both CHANGE loops (lines 109 and 144) add `gui:round_screens gui:node_screen`. The header names
  w38_xvfb's CHANGE+ as name-checked only. Its test is `#[ignore]` (w38_xvfb.rs 119) and runs in CI's xvfb
  job.
- The diff is in /scratch/cache/arch-preset-g7/plan-g7.diff (118 lines).

**Gate dry runs** (worktree `dry`, after the script printed "applied 6 plan edits and 2 gate edits"):
- `static`, as asked: `ok CHANGE lines equal PM-10's existing table (21) plus 32 CHANGE+` (20 before).
  - FAILs are the same as the baseline below: s6-preset-kit-save plus the spec gate and its self-test.
  - With the 6 stale cites re-pointed (dry copy only): `FAIL deferred-minor with no disposition:
    s6-preset-kit-save` and `RESULT: 1 failure(s)` (the expected one).
  - Red proof: renaming the new CHANGE+ to `create_rail_on_screen_x` gives `FAIL CHANGE test is no fn in
    gui round_screens: create_rail_on_screen_x`.
- `build` (in `wt`, plan and gate copied over): `ok CHANGE tests of round_screens: 3/3 listed`, `ok ...
  node_screen: 1/1 listed`, create_round_behaviour 12/12. The only FAILs are the not-yet-written FILTER G6
  and G7 and KILL G7 rows, as expected before RED G6 and RED G7.

**Finding (Minor; owed by the resumed build).** The baseline `static` on 8560990 has **3** FAILs, not 1.
The spec gate and its self-test fail on 6 stale cites into src, at SPEC_preset_multi_role.md 162, 163,
285, 602, 603 and 620:
- mod.rs:2107 becomes 2291 (`pub fn set_heir_card`).
- mod.rs:3481 becomes 3772 (the summary's `match r.heir_card {`; 2859 is `inputs`').
- mod.rs:2768 becomes 3059.
- path.rs:402 becomes 404.

The cites have been stale since GREEN G2 96ad0ed (`set_heir_card` moved 2107, then 2157, then 2291):
`green-group` does not run the spec gate, so no GREEN saw it, and the closing `green` would have caught it.
Ruling: the build re-points these cites in its own commit before RED G7, anchors unchanged. The dry run
above shows that this alone leaves s6 as the only failure.

## Q2. The 10 judgement calls

**Answer: none decides an open product point. Call 6 is a plan typo, fixed by P6. Nothing else changes.**
- 1 and 2 (item 6 per empty set; items 4 and 5 under every row they apply to; the bar names the first):
  decided by PM-3 items 6 and 4-5 ("per ticked ... role", "under the set it names", "under the row's card")
  with "one notice per item that fails, as today" (spec 199-200; SPEC_ui 4612-4614). On main today every
  qualifying row gets its own notice: `row_notices` is per row, uses `later_creators()` for every later
  Creator, and includes `needs_seeds` (main mod.rs 2397-2415).
- 3: spec 181 and 186 say "Executor included". Decided.
- 4: spec 201, verbatim. Decided.
- 5: PM-1 item 4 says one set per ticked seat-holding role. Decided.
- 6: the plan's "eight" (line 146) means G3's rows, not PM-3's items. FILTER G3 names nine rows, so the
  plan is wrong. Nit; P6 fixes it to "nine".
- 7 and 9: test fixtures, which are code choices. Call 9 keeps the leg's meaning ("a row no longer an
  Executor"). Its expected lines are unchanged, which I checked against main's 2139-2144.
- 8: the comment now names "What each kit gets" and "Check, then mint the card", the real step titles
  (texts.rs 280-281). This is plan 177-179, and a comment, not text the holder sees.
- 10: the interim bridge (DISP preset-plan-r3-m5). G7 supersedes it under Q1.

Not decided here, because they are not needed: no product text, order or edge case is open.

Counts: questions 2 answered; prior rulings changed 0; Critical 0, Important 1 (incomplete G7 call-site
list, fixed by the fold), Minor 1 (stale spec cites since GREEN G2), Nit 1 (plan "eight").

## Essential files
- /scratch/cache/arch-preset-g7/bin/apply-g7-callsites.py:1-87
- design/PLAN_preset_multi_role.md:144-156, 194-209, 312-367
- crates/mr-gui/src/create_round.rs:202-245
- crates/mr-gui/tests/create_round_behaviour.rs:116-130, 440-460, 1342-1360, 1705-1730
- crates/mr-gui/tests/round_screens.rs:399-415, 5426-5445, 6564-6590, 8216-8230
- design/SPEC_preset_multi_role.md:160-163, 283-286, 600-604, 618-621
