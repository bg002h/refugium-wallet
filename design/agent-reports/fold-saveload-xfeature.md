# Fold: save/load xfeature I-1/I-2 (Haiku folder)

**⚠ STOP before push and PR: the gate `plan-saveload-gate.sh build` exits 1 (10 failures, FILTER P3 to P7). The brief requires all gates to pass; push and draft PR are held.**

Brief: /scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-saveload-xfeature.md
Worktree: /scratch/cache/review-saveload-xfeature/wt, branch fix/saveload-xfeature
Base: 65c4c9a (report commit on top of 311fbeda)

## Commits (local, not pushed)

- 6b14f7d test: save/load cross-feature I-1/I-2 RED (architect Appendix A, `git apply` of xa.diff)
- 227c8ef fix: save/load cross-feature I-1 (.tmp never removed, T17b) and I-2 (exports refuse the open save file, T29)
  (architect Appendix B, `git apply` of xb.diff, then the fold items below)

## Working notes (appended as found)

- Source checks: xa.diff and xb.diff are byte-identical to the fenced diff blocks of architect Appendix A (line 177 to 535) and Appendix B (line 539 to 1113).
- RED (commit 1). Run as printed, all seven rows fail with the architect's panic messages (only the target-dir path differs):
  - refugium-view: `5 tests run: 0 passed, 5 failed, 207 skipped` (rc 100). Failing: slp1_lock_name_drops_trailing_dots (`"w.dat."`), slp1_tmp_in_the_way_t17_names_it (`File exists (os error 17)`), slp1_tmp_left_over_refused (`matches!(r, Err(CreateError::TmpInTheWay(_)))`), slp1_opened_tmp_file_survives_other_save, xf_card_text_at_save_tmp_survives_autosave.
  - mr-gui: `2 tests run: 0 passed, 2 failed, 13 skipped` (rc 100). Failing: slp1_gui_export_refuses_open_file (`the Replace question was asked for an open save file`), send_screen_builds_and_saves (`the open save file was not refused`).
  - Logs: /scratch/cache/fold-saveload-xfeature/red-1.log and red-2.log.
- GREEN patch: xb.diff applied on top of the RED commit with no conflict (12 files).
- Fold texts were extracted by script from the brief and from review-saveload-xfeature-fix.md, not retyped: /scratch/cache/fold-saveload-xfeature/fold.py writes texts.json; /scratch/cache/fold-saveload-xfeature/apply_fold.py applies them, each anchor asserted to occur once.
- Fold incident (recovered, no lasting effect): the first run of apply_fold.py failed at a bad row lookup after it had already written FOLLOWUPS.md and save_load_behaviour.rs, which duplicated the M-1 block. I reset the four fold-touched files to HEAD plus xb.diff (`git checkout HEAD -- <4 files>`, then `git apply --include=...`), fixed the lookup, and re-ran the fold once. Final counts: M-1 block 1, `saveload-xfeature-q2` or `WORKDA~1` lines 2, `T17b naming it` 1, `^DISP saveload-xfeature-q2` 1, `24 texts` in PLAN line 636 1.
- Interpretation points, disclosed (none change text):
  1. Brief item 1 (FOLLOWUPS r2s1-n1 Owed append): applied as the brief's text between its outer backticks, including the leading space.
  2. F item 2 entry: F's fenced block sits inside a 3-space list indent; the 3 leading spaces were stripped so `## saveload-xfeature-q2` starts at column 0, and the entry was placed before `## s6-no-card-line-executor-kit` with one blank line after it.
  3. F M-1 test block: F's 2-space list indent stripped so the Rust keeps its 4-space function indent; inserted directly after the `assert!(b.get_save_ask_replace(), "a closed save file is not open");` line at save_load_behaviour.rs:836 (the only match).
  4. F M-2: the quoted replacement is wrapped across two lines in the report (`and` / `T29`); joined with one space. The quoted text is one line in the brief's sense, so this is the same text.
  5. The plan row for M-1: the first match of `| \`slp1_gui_export_refuses_open_file\` |` is the index row (line 483), not the test-table row. The text was inserted only in the test-table row (line 653), after `not T15 or T16 (SL-E23)`, which occurs once in that row.
- Gate runs (CARGO_TARGET_DIR /scratch/cache/fold-saveload-xfeature/target; logs in /scratch/cache/fold-saveload-xfeature/g-*.log):
  - `cargo fmt --check`: rc 0.
  - `cargo clippy --locked --workspace --all-targets -- -D warnings`: rc 0.
  - `cargo nextest run --locked -j 8 --no-fail-fast -p refugium-view -p mr-gui`: rc 0, `864 tests run: 864 passed (1 slow), 16 skipped`.
  - `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static`: rc 0, `FOLLOWUPS: 67 entries dispositioned, 12 closing lines`, `ERRATA: 23 errata`, `RESULT: 0 failure(s)`.
  - `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh build`: **rc 1, `RESULT: 10 failure(s)`**. All ten are `FAIL FILTER P3 lists 0 of N` through `FILTER P7 lists 0 of N` (P3 12 and 5, P4 6 and 4, P5 5 and 6, P6 2 and 1, P7 2 and 1). The P3 rows name tests such as `sl3_list` and `slp3_name_follows_entry`; grep over `crates/` finds none of `sl3_list`, `slp3_name_follows_entry`, `sl4_`, `slp5_`, `slp6_`, `slp7_`. Groups P1a to P2 all list in full (`ok`, 10 lines). The build gate was not in the architect's GREEN run (the architect ran `static` only). None of my edits touch P3 to P7 rows or tests.
  - `grep -c 'saveload-xfeature-q2\|WORKDA~1' design/FOLLOWUPS.md`: 2.

## Findings

### I-1 (Important) Gate `build` is red, so push and draft PR are held

The brief says "All must pass" and then push and open the draft PR. The `build` mode of the plan's gate exits 1 with ten FILTER rows of later phases (P3 to P7) listing zero tests, because those phases' tests have not been written. This is not caused by this fold. Whether `build` is meant to pass before P3 is a plan question for Brian or the coordinator: options are (a) run and report `static` only as this phase's gate, (b) the FILTER rows for P3 to P7 are scoped to later phases, or (c) something else. I did not choose, and did not change the plan's FILTER rows.

Held for the coordinator: `git push origin HEAD:fix/saveload-xfeature` and the draft PR to main. Nothing has been pushed. The local branch head is 227c8ef.

### M-1 (Minor) Commit-message gate line for `build`

The GREEN commit message records the `build` result (rc 1) as-is, so the red is visible in the history rather than hidden.

## Verdict

Local commits 6b14f7d (RED) and 227c8ef (GREEN) are in place. All fold texts applied; `fmt`, `clippy`, `nextest` (864 passed), `static`, and the FOLLOWUPS grep (2) pass. `build` fails on P3 to P7 names that do not exist yet. Push and PR are held pending that decision.

Critical 0, Important 1, Minor 1, Nit 0
