**⚠ 5 STOPs pending a ruling (STOP-P1 to STOP-P5); none blocks phase D or step A1.**

# W2 slim plan: author report

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch `plan/w2-mr-gui-sitting` from rw origin/main 4d3d21af
(PR #129 MERGED, checked with `gh pr view 129`). Plan commit b641a38; coordinator catalog commit d9fd6e2fb.

## What was written
- `design/PLAN_w2_mr_gui_sitting.md`: phases D (D1-D5), A (A1-A10), B (B1-B5); the 48 spec rows plus 25 plan rows
  (`w2p_`), 14 plan legs, split-row table, test seams, tests that change, FOLLOWUPS closing table, errata table, gate.
- `design/PLAN_w2_mr_gui_sitting-coverage.tsv`: 388 lines (W2-0..W2-15, the 69 W2-17 ids, W2-21/23/25/26 items).
- `scripts/plan-w2-gate.sh` and `scripts/plan-w2-check.py`; rw `scripts/README.md` rows; catalog rows for them and
  for the missing `spec-gate-w2.sh` (coordinator repo).

## Order and funds-path
D (small, no pin, removes the sitting CI steps) then A then B. Holder-testable mr-gui soonest: step A1 (the new step 4
page, needs no pin and no W1 work); it does not merge alone, so the phase A branch is pushed after A1 for the
controller to build (M1). M2 (cold flow end to end) is after A6 and needs W1 items 4-11, 16, 17. Funds-path (class B)
expected: A2 (pin), A6 (Mint request), A9 (Receive, label rerun), B2 (hot_* and the first_hot_child attestation), B3
(I8 closing check). Phase D is not.

## Gate output (static, run once to a file)
    ok   spec gate: spec-gate-w2: cites 54, quotes 22, symbols 27, file keys and flags 63, texts 69, trace rows 48, stops 12, build impact 19; 0 failure(s)
    ok   spec gate self-test
    ok   plan-w2-check.py: RESULT ok   (48 spec rows, 25 plan rows, 73 in exactly one FILTER; 388 coverage lines; 53 FOLLOWUPS entries; E-W2-1..11)
    ok   ci/code-docs-check.sh
    RESULT ok (static)
Red proof (`red-proof` mode), each exit 1:
    quote-altered: FAIL coverage quote not in the spec: it writes I1, starts `mr-sitting sit` ...
    filter-name: FAIL FILTER A1 names w2_page_partz, in neither the spec nor the plan
    count-short: FAIL FILTER A1 w2_sitting: count 18 but 19 names
    row-uncovered: FAIL spec rows no coverage line uses: w2_networked_warns
    code-fence: FAIL the plan holds a code fence
    (the first run caught 4 of 5; the quote-altered plant edited an unchecked column; fixed and rerun: 5 of 5)
Built mode run once with STEPS=A1: `ok CHANGE A1 create_menu: 12 of 12`, `ok CHANGE A1 create_menu_behaviour: 3 of 3`,
`FAIL FILTER A1 refugium-view w2_sitting: nextest list failed` (no such target yet), exit 1.

## Probe run for the tests-that-change list
On a copy of main, the first-free-letter line skipped A; 615 Create-suite tests, 6 failed. One is spec-named
(`s5p_seed_block_on_screen`); five are in the letters class and were added to the A1 CHANGE lines: `s4p_seat_blocks`,
`s4_seat_derivation`, `s4_seed_letters`, `s5_role_seeds`, `s4p_seeds_on_screen` (log
`/scratch/cache/rw-w2-plan-logs/exp-letters.txt`; the copy and its branch were removed).

## STOPs (question, options, recommendation; the plan is written to the recommendation)
- **STOP-P1** `hot` object in a schema-2 draft written before phase B: (a) phase A writes `hot` with defaults, (b)
  omit and read a missing `hot` as defaults. Recommend (a). Blocks only A8's `hot` assertions.
- **STOP-P2** title text (Q3 or W2-P-01) and S5-2's closing paragraph (Q1 or W2-P-02) when no seed is a sitting seed:
  (a) always W2-P-01 and W2-P-02, (b) today's texts then. Recommend (a). Blocks only `w2p_page_texts`'s all-records leg.
- **STOP-P3** Export with no folder chosen and node not Synced: (a) refuse first (W2-X-01), (b) picker first.
  Recommend (a). No row blocked (rows and leg L1 use a Synced node).
- **STOP-P4** who applies errata E-W2-1..8 to the shipped specs: (a) the step that makes each true (the plan's
  errata table), (b) one docs commit. Recommend (a).
- **STOP-P5** does a Preset entry draft carry `sitting` at schema 2: (a) every schema-2 draft, (b) Build my own only.
  Recommend (a). The three `save_file.rs` tests that change are the same either way.

## Notes for the coordinator (not STOPs)
- **The spec's W2-26 asks the plan to list the class-rule tests "from a RED run of both suites".** That run needs the A1
  model. The plan probes the letters class (above) and makes the A1 RED commit produce the full list as a file; a failing
  test outside the two classes is a STOP. The records class is therefore unlisted by name.
- This spec's TRACE has no Quote cell; the plan treats a row's "Covers" section as the scope for plan legs.
- The FOLLOWUPS file gives the `w2-r3-*` minors the owner "W2 plan"; the brief gives them to the build review; the plan lists them as review-owned. `w2-r3-m-2` suggests a leg on `w2_brought_letter_read` whose expected output the spec does not decide, so it is not a leg.
- Spec cell `<what differs>` (W2-HB-04) has no decided wording; leg L5 asserts only that it holds the field word (`root`, `letters`, `key`, `record`, `hot`).
- A `Sitting-only` FOLLOWUPS closure at D4 cannot be fully scripted (the gate checks `w14s4-*` entries naming only the Sitting build); the build lists each one it closes.
- Read-only-folder and spawn rows are `cfg(unix)` or Linux-only seams; the Windows job gets twins that use a missing folder.

## Not covered by the gate (for the review brief)
Whether a row's expected output is what the spec means beyond the quotes; planted-mutant runs (each GREEN message
carries them); layout, colours, spoken form; a real terminal, `mr-sitting` or node; the toolkit manual (no change
expected; built mode checks only that the diff has no `docs/manual` path); a spec sentence the coverage author did not
list (the 388 lines are hand-chosen quotes; the gate proves each exists and every spec row is used, not that no sentence
was skipped); `.github` beyond the phase D greps; the windows, xvfb and regtest jobs.

Counts: Critical 0, Important 0, STOPs 5 (pending), deferred notes 6.
