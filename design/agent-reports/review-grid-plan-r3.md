**⚠ r3: 0C/1I/5M/1N**
# Review: grid plan round 3 (final), refugium-wallet plan/grid at 1139533

Reviewer: Claude Opus 5.5 (claude-opus-5-5), agent type reviewer. Worktree /scratch/cache/review-grid-plan-r3/wt
(detached 1139533). Scope: git diff origin/main..1139533 (whole artifact), extra attention 75e4fde, 16547b4, 1139533.

## Findings (appended as found)

### M-1 [fold 1139533, Opus author claude-opus-5-5] GR-10.5 banner-focus rule: the read leg has no row and, for a read without amounts, no target
SPEC_grid.md:183 (1139533): "When a banner holding focus goes (its Dismiss, or a read that leaves it nothing to show),
focus moves to the other banner's first button when that banner is shown ..., else to the panel's first Tab stop of
item 1." (a) PLAN_grid.md:367 `grp_banner_on_screen` tests only the Dismiss leg ("focus on a Dismiss that hides its
banner moves ..."); no row reaches the read leg (coverage maps line 183 per bullet, so the gate passes). (b) A read that
ends without amounts removes both banners (GR-12.1 "in the latest read") and draws no panel (SPEC_grid.md:87 "Without a
read with amounts none of this is drawn"), so "the panel's first Tab stop" does not exist; the sibling rule for focus in
the panel sends it to Recheck balance (T-RB-01). Minor by the likelihood test: focus loss only, no wrong text, and it
needs (1) keyboard focus on a banner while a read is running and (2) that read removing the banner (a spent coin, or a
read that fails). Fix (for the build's FOLLOWUPS): GR-10.5 add "(to Recheck balance, T-RB-01, when the read ended
without amounts)" after "the panel's first Tab stop of item 1"; `grp_banner_on_screen` add the leg "a read that leaves
the focused Main banner nothing to show moves focus to the variant banner's T-GR-71".

### M-2 [fold 1139533] `grid_banner_confirmed_over_own_coins` leaves h free, so its <HEIGHT> mutant can survive
SPEC_grid.md:526: "an arrived coin in wallet (1, 0) confirmed at height h, and at slot 1 of cell (0, 0) one arrived coin
confirmed at h + 10". Cell (0, 0)'s epoch date is tip - 20,000 and (1, 0)'s is tip - 40,000 (GR-23 fixture); with h in
[tip - 40,000, tip - 20,010) the "h + 10" coin is not arrived, the row still passes, and the planted mutant "<HEIGHT>
judged over every arrived coin" (PLAN:357 catches cell) is not caught. Fix: "confirmed at height h = tip - 100".

### M-3 [pre-existing] `grid_tab_order` does not say no banner is shown
SPEC_grid.md:529 "Tab from How Refugium works reaches: T-GR-03 (when shown), the order button, ..."; the GR-23
fixture does not fix coin heights, and a fixture coin confirmed at or above its open epoch's date (Family vault's epoch 0
opens at tip - 20,000) shows a Main banner, so Tab reaches its T-GR-70 first (GR-10.1) and the row fails as written.
Fix: "with no arrived coin (no banner), Tab from How Refugium works reaches: ...".

### M-4 [pre-existing] Plan header names the spec as rw#139 head 1181abf "final"
PLAN_grid.md:3-5: "Spec: `design/SPEC_grid.md` (rw#139, branch `spec/grid`, head 1181abf, final) ... When rw#139 merges,
merge origin/main into this branch". rw#139 merged (5da7204, an ancestor of 1139533) and the binding spec is now this
branch's (folds 7 and 8: T-GR-117 to T-GR-119, two banners), which the screens build head the grid starts from does not
hold until plan/grid lands on main. Fails closed (4.1's rows name T-GR ids the older spec lacks). Fix: "Spec:
`design/SPEC_grid.md` as amended on `plan/grid` (folds 7 and 8, to 1139533); the grid build starts after plan/grid is on
main and the screens build head has merged it."

### M-5 [pre-existing] "The full gate (every CI job)" omits the regtest job's three other steps
PLAN_grid.md:504-510 lists `regtest` as `scripts/regtest.sh` only; .github/workflows/ci.yml:474-482 also runs
`cargo clippy --locked -p refugium-node -p refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest
--all-targets -- -D warnings` (the only clippy that sees 6.1's new `required-features` target `regtest_grid`), the
`cargo tree ... | grep -c test-regtest` = 0 check and the Cargo.toml `features = [..test-regtest..]` grep. CI on the head
catches it. Fix: append those three to the `regtest` item.

### I-1 [pre-existing, plan author 72ba9be Sonnet claude-sonnet-5-5 medium] Every step's gate command fails as printed
PLAN_grid.md:116-117 "**Gate commands every step runs** ...: `scripts/plan-grid-gate.sh built` with `STEPS="<step>"`
for the counts". At 1139533 `scripts/plan-grid-gate.sh` is mode 100644 (`git ls-files -s`; 32 of the 33 other
`scripts/*.sh` are 100755), so the printed command gives `Permission denied`, exit 126 (run: `STEPS="4.1"
scripts/plan-grid-gate.sh built`); with `bash` but as printed it gives `FAIL environment variable PLAN not set`, exit 2
(the env is named only at :491). The same holds for the full gate's `ci/code-docs-check.sh` (PLAN:508; mode 100644 on
main too; `ci/code-docs-check.sh` -> "permission denied", exit 126; CI runs `bash ci/code-docs-check.sh`). Failure: a
Sonnet step runs the printed gate, gets 126, and either stops or improvises the form (a judgement call the one question
forbids). Earlier rounds ran the gate as `bash` with the env set, so did not see it. Build owns: no (a plan text fix,
before the build). Fix text (fold-check format, both anchors count 1 at 1139533; file
/scratch/cache/review-grid-plan-r3/fix/fixtexts.txt):

```
@@ file design/PLAN_grid.md
@@ anchor
`scripts/plan-grid-gate.sh built` with `STEPS="<step>"` for the counts
@@ old
`scripts/plan-grid-gate.sh built` with `STEPS="<step>"` for the counts
@@ new
`PLAN=design/PLAN_grid.md SPEC=design/SPEC_grid.md COV=design/PLAN_grid-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md STEPS="<step>" bash scripts/plan-grid-gate.sh built` (the script is not executable: run it with `bash`) for the counts
@@ end
@@ file design/PLAN_grid.md
@@ anchor
`ci/run-decision-test.sh`, `ci/code-docs-check.sh`); `xvfb`
@@ old
`ci/run-decision-test.sh`, `ci/code-docs-check.sh`); `xvfb`
@@ new
`ci/run-decision-test.sh`, `bash ci/code-docs-check.sh` (not executable)); `xvfb`
@@ end
```
Applied on a scratch copy (/scratch/cache/review-grid-plan-r3/fixwt): `plan-grid-gate.sh static` -> `RESULT ok (static)`;
`spec-gate-grid.sh design/SPEC_grid.md` -> PASS (180 cites, 58 quote rows, 114 texts, 69 TRACE rows, 14 STOPs, 12
errata); `bash ci/code-docs-check.sh` exit 0. (Alternative fix, not text: `git update-index --chmod=+x` on both scripts.)

## Judgement of the 1139533 author calls (made without a STOP)
- Per-banner heading T-GR-66: the author brief (coordinator briefs/author-grid-two-banners.md:22) delegated "heading
  T-GR-66 on each or not"; each is "a separate notice" (Q-57); consistent with GR-11 (each banner one block with its
  heading). Faithful, buildable.
- 16 px gap: `space-5` = 16 px in DR R22 (space-1..9 = 4, 8, 10, 12, 16, ...); faithful to style.
- Each banner its own GR-11 block: follows from "two SEPARATE notices". Fine.
- A cell of both kinds counts once in each banner: follows Q-58 ("judged ONLY over its own coins"); tested by
  grid_banner_both_stacked's second read. Fine.
- Dismiss per banner, a banner returns only on a new coin of its own kind: follows "each is dismissed on its own" and
  GRID WALK Q8 (b); tested by grid_banner_dismiss_each. Fine.
- One shared dismissed list per Refugium, file format unchanged: technical (a coin is one banner's only, by the
  script that holds it); GR-21 item 6 states it. Fine.
- GR-10.1 Tab order (Main Open, Main Dismiss, variant Dismiss, panel): the visual order top to bottom, left to right;
  not a choice. Fine; asserted by grp_banner_on_screen.
- GR-10.5 focus when a banner goes: a holder-visible focus target the rulings do not settle. This spec put every
  comparable focus target to Brian (STOP-G7 focus when an arrow disables itself; STOP-G10 focus on opening), so this is
  a design question (below), not a text finding. The text itself is buildable except for the no-amounts read (M-1).

## Design questions (to the architect; no fix text, each needs a choice)
- DQ-1 [fold 1139533] GR-10.5 (SPEC_grid.md:183) focus when a banner goes (to the other banner's first button, else the
  panel's first Tab stop) was decided by the author without a STOP; this spec routed every comparable focus target to
  Brian (STOP-G7, STOP-G10). Confirm or re-rule; also decide the no-amounts read (M-1 (b)).
- DQ-2 [pre-existing GR-12.1 rule; reached by the fold's new texts T-GR-117/118 (16547b4) and kept by 1139533's rewrite]
  An arrived coin is judged by the epoch being open and the coin's confirmation against H, never by the coin's own
  opening. For a **floored wait** (GR-2, SPEC_grid.md:75: "a part with both is a floored wait"; e.g. the
  grid_wait_cell_floor label `@1 each UTXO's confirmation + 52,560 blocks and from height 1,260,000`) or a **calendar
  floor**, a coin that arrives after the epoch opened opens only at h + N, yet T-GR-67/69/117/119 say "Your heirs can
  spend these coins now" and T-GR-68/118 "Once it confirms your heirs can spend it at once" (false by N blocks, about a
  year at 52,560). Such a label also has no date part, so it has no epoch date H (SP-2: H is read from date parts only)
  and a confirmed coin's arrival test ("at or above the epoch date H") has no H to compare with: undecided for the
  build. Options: (a) an arrived coin also needs its own opening (GR-2) at or below `blocks`, or unconfirmed with the
  cell's label having a date part; (b) floored cells raise no banner; (c) a floor body text (Brian's wording). Plan 4.1
  then gains a row. Not counted as C/I (needs a choice), but it is a wrong holder-visible claim, not a style point.

### N-1 [pre-existing] RED expected text is not nextest's
PLAN_grid.md:118 and :419 expect "N tests run, N failed"; nextest prints "N tests run: 0 passed, N failed" (r2 report
:78 quotes "2 tests run: 2 passed"), so a literal grep of the printed expectation never matches. Fix: expect
"N tests run: 0 passed, N failed".
I-1 fix run as printed (STEPS="4.1", plus OUT for the record) in the scratch copy: spec gate PASS, self-test ok,
plan-grid-check.py RESULT ok, code-docs ok, `FAIL FILTER 4.1 refugium-view grid: nextest list failed` (error: no test
target named `grid`, expected before the build), `ok no docs/manual path`, `RESULT FAIL (built): 1`: the command runs;
its only failure is the expected pre-build one. Output /scratch/cache/review-grid-plan-r3/fix/red.out.

## Commands run as printed
- `PLAN=design/PLAN_grid.md SPEC=design/SPEC_grid.md COV=design/PLAN_grid-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md
  bash scripts/plan-grid-gate.sh built` at 1139533 (own CARGO_TARGET_DIR): `RESULT FAIL (built): 22`, the same kind
  as 8bfbcd6: 21 FILTER/SEAM lines "no test target named" (`grid` 6, `grid_behaviour` 13, `regtest_grid` 1,
  `screens_plan_behaviour` 1) plus `EXPECT_310100=17 is below base '17' plus 3 new 6.1 rows`; `ok CHANGE 1.5
  round_screens: 2 of 2`; `ok no docs/manual path`. No failure of a different kind. Output
  /scratch/cache/review-grid-plan-r3/built.out.
- `python3 -I scripts/plan-grid-cov-gen.py design/SPEC_grid.md` regenerated output is byte-identical to
  design/PLAN_grid-coverage.tsv.
- Every full-gate script the plan names exists (PLAN:504-510); `.github/workflows/ci.yml` checked against the list
  (M-5). `scripts/plan-grid-gate.sh` and `ci/code-docs-check.sh` as printed: exit 126 (I-1).
- 75e4fde ruling legs checked against GR-3.6 (grp_back_past_row_end: X = max(d = 2, last funded) = 2 after the read,
  so X + 1 = (0, 3): right), GR-9.5/9.6 (Q4) and GR-10.5 (Q5); no finding.

## Fold accounting
- 75e4fde (r2 reviewer Sonnet claude-sonnet-5-5 texts + architect Opus claude-opus-5-5 texts, applied by the
  coordinator): 0C/0I/0M/0N.
- 16547b4 (Opus author claude-opus-5-5): 0C/0I/0M/0N (its T-GR-117/118 inherit DQ-2's pre-existing arrival rule).
- 1139533 (Opus author claude-opus-5-5): 0C/0I/2M/0N (M-1, M-2) and DQ-1.
- Pre-existing: 0C/1I/3M/1N (I-1 from plan author 72ba9be, Sonnet claude-sonnet-5-5 medium; M-3, M-4, M-5, N-1).

Reviewer: Claude Opus 5.5 (claude-opus-5-5).
C / I / M / N: 0 / 1 / 5 / 1 (Claude Opus 5.5, claude-opus-5-5)
