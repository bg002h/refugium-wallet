Fold of the W2 plan rulings P1, P2, P4, P5 and the A8 tests-that-change finding.
Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Worktree /scratch/cache/wt-rw-w2-plan, branch plan/w2-mr-gui-sitting, fold commit 25d8736 (on 19241b0). Report uncommitted.

## Ruling -> change (file:line at 25d8736, `design/PLAN_w2_mr_gui_sitting.md` unless named)
- STOP-P1 RULED (b) (architect, `architect-w2-plan-stops.md@a72f1b8` L22-53): heading and body of STOP-P1 use the architect's texts (STOP-P1 section, about L58-64); the `w2_draft_schema2` rows in the legs table (about L207) and the A8 RED table (about L330) use the architect's replacement lines word for word. No spec change (spec L528 already reads `hot` as "phase B").
- STOP-P2 RULED (a) (Brian, `coordinator/status/w2-plan-rulings.md`): heading marked RULED; body states W2-P-01 and W2-P-02 always and that no leg is held; row `w2p_page_texts` (A1 table) now catches either text left as Q3 or Q1 when every seed is W2-S-00.
- STOP-P4 RULED (a) (architect L55-65): heading and body marked; errata table heading "ruled (a)". No table row changes (the table was already written to (a)).
- STOP-P5 RULED (a) (architect L67-93): heading and body marked; the "three tests are the same either way" sentence replaced by the architect's four-test text; A8 row `save_file.rs changes` now also catches `sitting` left out of a Preset draft; the "Rewritten at A8" sentence names all four tests; CHANGE A8 is `4 slp1_draft_roundtrip slp1_draft_schema_refusals slp1_t14_no_create_draft slp1_draft_fields_accounted` (the architect's line).
- "STOP and report" bullet "Pending rulings ..." now says all five are ruled.
- `design/FOLLOWUPS.md`: `w2-build-11-draft-texts-tests` and `w2-build-12-phone-wallet` Owed lines carry the P1/P5 facts (owner entries only; no status change).
- STOP-P3 texts untouched (git diff shows no hunk in them). Spec unchanged, so the coverage TSV is unchanged (no renumbering was owed).

## Tests that change at A8 (grep and run evidence)
Grep of the real sources (`crates/*/tests`, `crates/*/src`): only `crates/refugium-view/tests/save_file.rs` and `src/create/draft.rs` mention a draft `schema`. In save_file.rs: `slp1_draft_roundtrip` L1976 asserts `["schema"] == 1`; `slp1_draft_fields_accounted` L2046-2066 lists the `top` key set; `slp1_draft_schema_refusals` L2194 refuses schema 2; `slp1_t14_no_create_draft` L2403 sets `schema` 2 as the future draft. Other `to_draft`/`from_draft` users (create_menu.rs L651, L678; create_round.rs L6472, L6481; mr-gui save_load_behaviour.rs L950) only round-trip or pass the bytes on.
Run (the architect's scratch copy `/scratch/cache/arch-w2-stops`, plant: SCHEMA 2, `"sitting": {}` in every draft, no `hot`; the stricter shape of P1 (b) + P5 (a)): `cargo nextest run --locked -p refugium-view -p mr-gui --no-fail-fast -j 8`, log `/scratch/cache/fold-w2-probe-all.log`: `1082 tests run: 1078 passed (5 slow), 4 failed, 20 skipped`. The four: slp1_draft_schema_refusals, slp1_draft_fields_accounted, slp1_draft_roundtrip, slp1_t14_no_create_draft. So the CHANGE A8 line is complete; no further test changes from P1 or P5. (The copy also holds the architect's scratch test `zz_missing_key`, which passed.)
P2 effect on existing tests: `s5_order_explanation` (W2-P-02) is already on the A1 CHANGE line; no new entry.

## Gates (once, to files)
- `plan-w2-gate.sh static` (`/scratch/cache/fold-w2-gate2.txt`): `ok plan-w2-check.py: RESULT ok`, `ok ci/code-docs-check.sh`, `RESULT ok (static)`; spec gate line `0 failure(s)`.
- `bash scripts/spec-gate-w2.sh` (`/scratch/cache/fold-w2-specgate.txt`): `spec-gate-w2: cites 58, quotes 22, symbols 28, file keys and flags 63, texts 70, trace rows 48, stops 12, build impact 19; 0 failure(s)`.
- No gate check changed.

## STOPs / questions (none blocks the fold)
1. Minor, spec wording, not edited: spec W2-1 (SPEC L76-78) ends "are not shown when no seed is a sitting seed (the step is then today's step 4)". Under STOP-P2 (a) the step is then today's step 4 in its headings (row `w2_page_all_records`) but with W2-P-01 and W2-P-02, not Q3 and Q1. The ruling did not ask for a spec erratum and a wording is a product point, so I left it. Does Brian want an erratum (for example "... today's step 4 but for its two texts")?

Counts: Critical 0, Important 0, Minor 1, Nit 0. Rulings folded: P1 (b), P2 (a), P4 (a), P5 (a); A8 CHANGE line 3 -> 4 tests.
