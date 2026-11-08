# Fold report: W-14 s4 plan r3 (I-1 fix text; Minors filed)

Source: design/agent-reports/review-w14s4-plan-r3.md (0C/1I/4M/1N). Brief:
briefs/fold-w14s4-plan-r3.md. Branch plan/w14s4-root (PR rw#90), fold commit f9f11ee.

## Applied

- I-1, fix 1 (scripts/plan-w14s4-gate.sh, header comment): old `# design/FOLLOWUPS.md); OUT (output dir`
  matched once; replaced by the report's new text. Matched exactly, no whitespace normalisation needed.
- I-1, fix 2 (scripts/plan-w14s4-gate.sh L36): old `export FOLLOWUPS=${FOLLOWUPS:-design/FOLLOWUPS.md}`
  matched once; replaced by the report's two-line new text. Matched exactly.

## Filed (design/FOLLOWUPS.md, deferred-minor, unfixed, owner "W-14 s4 build")

- w14s4-plan-r3-m1 (M-1), w14s4-plan-r3-m2 (M-2), w14s4-plan-r3-m3 (M-3), w14s4-plan-r3-m4 (M-4), w14s4-plan-r3-n1 (N-1).
- Each entry quotes the finding text from the report in the "Owed:" line, in the existing entry format.

## DISP lines (design/PLAN_w14s4.md, "Deferred minors: disposition", after the last w14s4-plan-r2 line)

- DISP w14s4-plan-r3-m1 parked W-14 s4 build (sitting-feature files lack cfg gate; featureless workspace build fails)
- DISP w14s4-plan-r3-m2 parked W-14 s4 build (Cargo.lock refresh command not printed under --locked)
- DISP w14s4-plan-r3-m3 parked W-14 s4 build (only static command printed; MR and MR_BUILD_REV exports unstated)
- DISP w14s4-plan-r3-m4 parked W-14 s4 build (each_filter hides checker errors; build mode can pass with zero filters)
- DISP w14s4-plan-r3-n1 parked W-14 s4 build (tempfile-style directory could read as adding tempfile crate)

## Checks

- `bash ci/code-docs-check.sh` -> `code-docs check: ok (255 code files, 473 docs files, 37 listed as code)`.
  Log: /scratch/cache/w14s4-plan-logs/fold-r3-code-docs.log
- `MR=$(which mr) bash scripts/plan-w14s4-gate.sh static` -> `RESULT PASS (static)`, 0 failure(s), rc 0.
  Log: /scratch/cache/w14s4-plan-logs/fold-r3-static.log

## Commits

- f9f11ee fold: W-14 s4 plan r3 (I-1 fix text; Minors filed)
- This report is committed in its own commit after the fold.
- Both commits pushed to plan/w14s4-root (PR rw#90). Not merged, not undrafted.

0 STOP / 1 I applied / 4 M + 1 N filed
