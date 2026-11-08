**⚠ STOP P1 and P2 (two product points the plan pre-answers, need confirmation); rw's `cargo doc -D warnings` fails at base; mr's four older plan gates still lack the doc step.**

# Plan author report: W-14 stage 4 (PR rw#90)

Files: `design/PLAN_w14s4.md`, `design/PLAN_w14s4-coverage.tsv`, `scripts/plan-w14s4-check.py`,
`scripts/plan-w14s4-gate.sh`; `ci/run-decision.sh` and both `ci.yml` path filters (push and pull_request)
gain the spec, plan and coverage files (the PR body says it edits ci/ and the filters); FOLLOWUPS: bi-10 and
bi-11 closed, `w14s4-rw-doc-baseline` filed. Coordinator branch: one commit (catalog rows for the new gate,
checker and the owed `w14s4-spec-gate.sh`), not pushed.

## STOPs (question, options, recommendation)

- **P1 (r2-m2).** When a core cannot read `in/root-1.draws` or `in/root-1.passphrase`, is the file deleted?
  Options: (a) deleted, as on any refusal; (b) kept. Plan writes (a) (row `w14s4_unreadable_file_deletes`).
  Recommendation (a): a file the core cannot read feeds nothing, and keeping it leaves secrets on the RAM disk.
- **P2 (r2-m3).** The double-launch race loser: step 2 failing because another app holds the lock. Options: (a)
  fall through to the next place (the spec as written); (b) show S4-T32. Plan keeps (a). Recommendation (a): rare,
  no data risk after r2 I-1; (b) is a spec change.
- **P3 (conditional).** If Slint 1.18.1 keeps a pasted line break in a single-line field, row
  `w14s4_slint_paste_space` fails and the build stops (the spec does not say what the core does with an LF).

## Findings

- Important: rw `cargo doc --no-deps` with `RUSTDOCFLAGS="-D warnings"` fails at base `a7fbb7e` (refugium-view 66
  errors, mr-gui 2, refugium-node 2, measured by the gate's own counting; an earlier workspace-wide run counted
  84/5/2 including repeats). The gate ratchets per crate (no rise) and proves the ratchet fails one above the base;
  the cleanup is filed as `w14s4-rw-doc-baseline`. rw CI has no doc job.
- Important: mr's four older plan gates (`plan-w14s3-gate.sh`, `plan-gift-excision-gate.sh`,
  `plan-fixed-excision-gate.sh`, `plan-w14s2-s2-gate.sh`) still lack the `-D warnings` doc step (mr FOLLOWUPS
  `plan-gate-cargo-doc-warnings`); bi-10 was closed on this plan's gate only, as the brief says.
- Spec erratum PE-1: the spec's RED command `--test w14s4_root_texts` cannot work (mr-codec's tests are one binary,
  `codec_tests`). The plan prints `--test codec_tests -E 'test(~w14s4_app_root_texts_public)'` and applies the
  edit to S4-3 and S4-22 in B0 (checker `EDIT PE-1`).
- The spec has two identical "Existing tests that change: none." lines (S4-3 and S4-17); the coverage map pins
  the S4-3 one by line number (a fourth TSV field).
- `w14s4_online_binary_lacks_sitting_texts` and `w14s4_launcher_waits_killed_child` pass before their step
  (GREEN-only, each with a named mutant); `ci/code-docs-exempt.txt` does not exist, so the CODE_DOCS list is used.

## Rulings made by the plan (not in the spec)

Nine added rows each tied to a FOLLOWUPS entry; `ScriptedIo` as the mr-gui `Io`; a running-core count for the
core wait; a generation counter checked before the words write; `dir::start(places)`, `start_with` hook and
`run_with` seams; module and const names (`T<n>`, `R<n>`, `X<n>`); the rustdoc ratchet. All in "Names the plan decides".

## Gate output

- `static` on the finished plan: `RESULT PASS (static)` (plan checks 27 rows, 98 units, 98 coverage lines, 31
  follow-ups, 0 failures; spec gate and `--self-test`; 9 checker red proofs and the doc-ratchet proof).
- `build` on unmodified main (`a7fbb7e`): `RESULT FAIL (build)`: mr-codec rev does not contain 08b6ccb7; the six
  FILTER lines list 0 of 1, 1, 8, 5, 9, 2; `texts.rs` does not exist; the three doc ratchets pass at base.
- `ci/code-docs-check.sh`: ok; `ci/run-decision-test.sh`: 91 passed.

## What the gate does not cover

Meaning of a row beyond the spec gate's cross-checks; layout, colours, spoken form; the PROVISIONAL `gui`
wording; a sentence inside a unit the coverage author did not list; regtest, Windows, macOS and xvfb jobs; planted
mutants and the mutation gate; the four older mr gates; rw's rustdoc errors beyond the ratchet. The `partA`, `red`
and `green` modes were not run (nothing is built); only `static` and `build` were.

Counts: Critical 0, Important 2, Minor 0 (plus 3 STOPs).
