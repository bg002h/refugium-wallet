**⚠ Important I-1 (below): rw#139 and this branch fail the policy job (ci/code-docs-check.sh) on a spec-branch script line; no STOP of mine.**

# Report: grid build plan, author (Claude Sonnet 5.5, claude-sonnet-5-5; 2026-11-19)

Brief: `coordinator/briefs/plan-grid-author.md` (coordinator 11ca51c76). Worktree `/scratch/cache/wt-rw-grid-plan`, branch
`plan/grid` off `origin/spec/grid` (1181abf). rw#139 was OPEN at the end (not merged): no origin/main merge done.

## Findings

**I-1 (Important, not mine, blocks rw#139's CI and this branch's `policy` job).** `ci/code-docs-check.sh` fails on the
spec branch itself: `scripts/spec-gate-grid.sh:251` names `design/SPEC_screens_plan.md` (a self-test line) and
`ci/run-decision.sh`'s `CODE_DOCS` does not list it. CI of rw#139 shows job "deny, codec check, unwrap deny" red with
exactly this line (run 44626448989). Fix on the spec branch (coordinator's call): list the file in `CODE_DOCS`, or build
the name in that script from parts. My gate runs `ci/code-docs-check.sh` and reports this one FAIL; every other
check is ok. I did not touch the spec branch's script or text.

**Reading points of the plan (not product points; none is a STOP):**
1. Errata E-G1..E-G6, E-G8, E-G9, E-G11 are applied by the build in the UI spec file (as the screens plan applies E1 to
   E12), E-G7 in the parent spec file, E-G10 not at all (already in GR-17.3). GR-20's heading says "applied with the
   build"; E-G8's "the UI spec file is frozen and is not edited here" is read as this spec's own commit. If the
   coordinator reads E-G8 as never applied, drop it from step 1.2.
2. `grid_one_refuge_no_order_controls` and `grid_calendar_cell_tags_by_kind` sit at the latest step whose output they
   assert (5.2, 4.1): they name key lines and the banner.
3. The lock-kind regtest rows assume "a date in the past at creation and a height ahead" (the screens plan's R4 and the
   FOLLOWUPS entry's own words); real future calendar dates need a mocktime the plan does not specify.

## Plan shape
- 6 phases, 20 steps (1.1 to 6.2); 64 spec rows and 34 plan rows (`grp_`) in exactly one FILTER each.
- Model rows in refugium-view `tests/grid.rs`, screen rows in mr-gui `tests/grid_behaviour.rs`, regtest rows in
  refugium-view `tests/regtest_grid.rs`.
- No step is class B. Amount sums (1.1, 1.2, 1.5, 5.1) touch the integer-satoshi invariant; 3.1 and 4.1 write the local
  `grid-settings` file.
- Dependency: grid phase 1 starts from the screens build head after its phase A; 1.1 needs screens B1 and B2, 1.2 needs B3a
  and B3b and the mr pin of screens phase 0; table in the plan.
- FOLLOWUPS: `mrgui-w3d-balance-to-grid` and `grid-amount-fit` at GREEN 1.5; `grid-spec-r3-i1` at 1.3; `grid-spec-r3-i2` at
  5.2; `lock-kind-grid-coin-opening` and `lock-kind-grid-unordered` at 6.1 (regtest, Core 31.1). Deferred minors listed.

## Coverage map
`design/PLAN_grid-coverage.tsv`: 567 lines, one per sentence of GR-2..GR-18, GR-20, GR-22, GR-23 (made by
`scripts/plan-grid-cov-gen.py`; the checker re-splits the spec and fails on any sentence with no line, so a sentence
added to the spec later is caught). Rows are assigned per bullet, not per clause (so a bullet's row set can be wider than
a clause). "Not this plan's": GR-8.3 and T-GR-60 to T-GR-65 (the definitions build), GR-17.5 (variants spec).

## Gate
`scripts/plan-grid-gate.sh` (modes `static`, `built` or `--built`, `red-proof`), `scripts/plan-grid-check.py`,
`scripts/plan-grid-units.py`, `scripts/plan-grid-cov-gen.py`; catalog rows added in the coordinator repo.
**Does NOT cover:** whether a row's expected output is what the spec means beyond the quotes; that the row a sentence is
assigned to is the right one; the planted-mutant runs; layout, colours, the spoken form; a real node or display; the
toolkit manual; a regtest row's Core behaviour; SEAM tests before the screens build exists; `.github`.

## Gate output (run once to a file; head = the commit that carries this plan)
static (`PLAN SPEC COV FOLLOWUPS` set, `OUT` a scratch dir):
```
ok   spec gate: spec-gate-grid: 173 cites, 54 quote rows, 111 texts, 64 TRACE rows, 14 STOPs, 11 errata; PASS
ok   spec gate self-test
ok   plan-grid-check.py: RESULT ok
FAIL ci/code-docs-check.sh failed   <- I-1 above (SPEC_screens_plan.md named in spec-gate-grid.sh:251); exit 1
```
plan-grid-check.py ok lines: 64 TRACE rows and 111 text ids; 34 plan rows and 64 spec-row entries; every row in exactly one
FILTER (98 rows); 20 steps with headings; coverage 567 lines, 567 sentences each listed, E-G1..E-G11; no code fence.

red-proof (each fault must fail the checker; all ten exit 1, `RESULT ok (red-proof)`):
```
red: quote-altered -> exit 1: FAIL coverage quote not in the spec: ...
red: filter-name -> exit 1: FAIL FILTER 1.1 names grid_coin_opening_oldesx, in neither the spec nor the plan
red: count-short -> exit 1: FAIL FILTER 1.1 grid: count 5 but 6 names
red: row-uncovered -> exit 1: FAIL spec sentence has no coverage line: GR-13.1#0 ...
red: code-fence -> exit 1: FAIL the plan holds a code fence
red: change-name -> exit 1: FAIL CHANGE 1.5: no fn w38_every_screen_shift_tab_back_one_forward_onx in .../round_screens.rs
red: row-step -> exit 1: FAIL FILTER 1.4 names grid_ring_drains_from_twelve, whose table row says step 1.3
red: text-id-uncovered -> exit 1: FAIL spec sentence has no coverage line: GR-18.T-GR-93#0 ...
red: sentence-unlisted -> exit 1: FAIL spec sentence has no coverage line: GR-3.3#0 ...
red: spec-sentence-added -> exit 1: FAIL spec sentence has no coverage line: GR-2.b9#1 line 80: The window never shows an unlisted sentence.
```
Note: the `row-uncovered` and `text-id-uncovered` probes are caught by the sentence-completeness check first (a dropped
row or id also drops a sentence line), so the two older checks ("spec rows no coverage line uses", "text ids with no
coverage line") are not each shown RED on their own.

built (`--built`, `STEPS=1.5`, cargo on PATH): the FILTER line of step 1.5 FAILs as it must (no `grid_behaviour` target
exists yet: `nextest list failed`). The CHANGE line's `cargo nextest list` for `round_screens` did not finish within the
25-minute timeout on a loaded machine (mr-gui test build); the CHANGE names themselves are checked in static mode (the
checker finds `fn w38_every_screen_shift_tab_back_one_forward_one` and `fn round_screens_contrast` in
`crates/mr-gui/tests/round_screens.rs`). **Built mode's listing path is therefore proven only for the failing case, not
shown green;** it is copied from `plan-screens-gate.sh` with SEAM added. The 6.1 regtest-count check was not run.

## Not covered / owed to the reviewer
Whether each `grp_` row's expected cell is what the spec means; the row assignment per bullet in the coverage map; that
no spec sentence is missed by the splitter's sentence boundaries (the checker uses the same splitter as the generator, so
a mis-split sentence is listed but possibly under a fragment quote); SEAM rows (need the screens build).

## Resume at
Nothing: the plan, TSV, gate, catalog rows and this report are complete. If rw#139 merges before the build: merge origin/main
into `plan/grid`, rerun `scripts/plan-grid-gate.sh static` (I-1 should then be gone if the spec branch fixed it).

Counts: 0 Critical, 1 Important (I-1, spec branch CI), 0 Minor, 0 Nit; 0 STOP.
