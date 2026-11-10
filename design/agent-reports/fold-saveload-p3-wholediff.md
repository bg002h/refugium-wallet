**⚠ Gate failures: `cargo fmt --check` (10 diffs, one in s1 production code at save_load.rs:639); `plan-saveload-gate.sh static` and `green-group P3` (13 and 5 entries with no DISP disposition line). Pushed anyway; see the steps below.**

# Fold: save/load P3 whole-diff s1 + s2 (Haiku)

Brief: /scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-saveload-p3-wholediff.md
Worktree: /scratch/cache/build-saveload-p3/wt (branch build/saveload-p3, head 9062235 at start)
Sources: design/agent-reports/whole-diff-saveload-p3-s1.md (fix.patch at /scratch/cache/whole-diff-saveload-p3-s1/fix.patch),
design/agent-reports/whole-diff-saveload-p3-s2.md (test texts, Appendix A/B/C).

## Toolchain

- Host `cargo` is 1.85.0; the pin (rust-toolchain.toml) is 1.92.0. All builds and tests run under `nix develop .#`
  (`/scratch/cache/build-saveload-p3/fold-red-cargo-version.txt`).

## Step 1: RED tests added (unfixed code)

Added as printed (copied from the report files by line range, not retyped):
- crates/refugium-view/tests/save_file.rs: `("T8c", T8C), ("T22", T22), ("T28", T28),` after `("T29", T29),` in `slp1_texts_match_spec` (s2 I-1);
  s2 Appendix A tests 1-5 (`s2_close_without_saving_goes_when_a_save_starts`, `s2_close_whose_save_finds_the_file_changed_shows_no_button`,
  `s2_new_item_after_close_is_a_create_draft_item`, `s2_open_saved_work_with_input_and_no_item_is_t8c`,
  `s2_stale_last_save_path_tmp_is_removed_and_the_record_written`).
- crates/mr-gui/tests/save_load_behaviour.rs: the four-line assert from s2 I-6 after `assert_eq!(button(&app), 1, "no Close without saving");`
  in `slp3_close_without_saving`; s2 Appendix B `slp3_gui_failed_delete`; s2 Appendix C `slp3_gui_list_row_lines`; and the five
  `s1_red_*` tests from the s1 reviewer's copy (`/scratch/cache/whole-diff-saveload-p3-s1/wt/crates/mr-gui/tests/save_load_behaviour.rs`
  L1381-1475, the probe tests above them excluded).
- Judgement: the brief names "the report's RED tests for I-1..I-4", but the s1 report's RED set has five rows (its M-1 row
  `s1_red_go_back_waits_for_delete` is in the same patch). I added all five, as the report ran them (5 tests, red-gui2.log).
  Flagged for the coordinator.

RED run on the unfixed head (`nix develop .# -c cargo nextest run --locked -j 8 ...`):

- refugium-view `save_file` (`/scratch/cache/build-saveload-p3/fold-red-view.log`), filter `test(/^s2_/) | test(slp1_texts_match_spec)`:
  `6 tests run: 6 passed`. All PASS on the head, as expected: the s2 kill tests target mutants that the head already kills
  (s2 report: V5, V9, V39, V44, I-7 mutant), and the I-1 text pins match the head's texts.
- mr-gui `save_load_behaviour` (`/scratch/cache/build-saveload-p3/fold-red-gui.log`), filter `test(/^s1_red_/)` plus
  `slp3_gui_failed_delete`, `slp3_gui_list_row_lines`, `slp3_close_without_saving`: `8 tests run: 3 passed, 5 failed`.
  - FAIL `s1_red_cws_not_during_autosave`: "the saved item was overwritten by a fresh Create" (matches the s1 report).
  - FAIL `s1_red_cws_button_stays_without_change`: "the button went with no change" (matches).
  - FAIL `s1_red_delete_question_not_moved`: "the question now names C, a row the holder did not press" (matches).
  - FAIL `s1_red_close_keeps_edit_during_save`: "the change made during the Close's save was dropped" (matches).
  - FAIL `s1_red_go_back_waits_for_delete`: "the list went while the Delete ran" (matches; M-1 row).
  - PASS `slp3_gui_failed_delete`, `slp3_gui_list_row_lines`, `slp3_close_without_saving` (expected: their planted faults G1, G4, G8, G11-G13, G2 are not on the head; the s2 report records them killed on the mutants).
- Planted-fault output of the s2 report is not re-run here (the brief asks for the report's output to be recorded): V5 `assertion failed: "the button is still shown while the later save runs"`;
  V9 `"a button for a file that is gone"`; V39 `"a Create draft item is kind 1"`; V44 `"a list over Create's unsaved input"`; I-7 `"a stale .tmp stopped the last-file record"`; G1/G4 `FAIL slp3_gui_failed_delete`; G8/G11/G12/G13 `FAIL slp3_gui_list_row_lines`; G2 `slp3_close_without_saving` (`1 test run: 0 passed, 1 failed`).

## Step 2: s1 patch applied, GREEN (commit 78c265e, "fold: P3 whole-diff s1 I-1..I-4 + M-1")

- `git apply --check` then `git apply` of `/scratch/cache/whole-diff-saveload-p3-s1/fix.patch`: clean, 2 files, 44 insertions, 6 deletions
  (save_load.rs, saveload/model.rs). The patch was applied verbatim.
- Same tests, GREEN:
  - refugium-view `save_file` (`/scratch/cache/build-saveload-p3/fold-green-view.log`): `6 tests run: 6 passed`.
  - mr-gui `save_load_behaviour` (`/scratch/cache/build-saveload-p3/fold-green-gui.log`): `8 tests run: 8 passed`
    (the five `s1_red_*` now pass, and so do the three slp3 rows).
- No s2-vs-s1 conflict: every s2 test passes on the patched tree, so the STOP condition in the brief did not apply.
- Mutation gate: the brief's gate list does not name `scripts/mutation-gate.sh`, and RULES-main-detail asks for it before review. Not run in this fold; the coordinator decides whether the whole-diff review needs it.

## Step 3: deferred-minor entries (commit 1176094, "bookkeeping: P3 whole-diff s1+s2 Minors and Nits filed as deferred-minor (saveload-p4)")

- 13 entries appended to `design/FOLLOWUPS.md`, owner `saveload-p4`, one per report id:
  `saveload-whole-diff-p3-s1-m2`, `-s1-n1`, `-s1-n2`, `-s1-n3`, `-s1-n4`;
  `saveload-whole-diff-p3-s2-m1` .. `-s2-m6`, `-s2-n1`, `-s2-n2`.
- Judgement: s2 N-1 (rename `s2_` tests to `slp3_`) is filed, not done, since the brief gives the tests as printed.
- Judgement: s2 M-6 is a spec decision ("Spec decision: a Delete variant of T20/T17b, or a one-line note in SL-E24a"). It is filed as deferred-minor per the brief, not decided here.

## Step 4: gate (captured to `/scratch/cache/build-saveload-p3/`, head 1176094)

- `gate-fmt.log`: **rc=1**. 10 diffs. One is in production code, `crates/mr-gui/src/save_load.rs:639`, from the s1 patch line
  `ctl.save.closing_item = !closed && ...` (rustfmt wants it joined onto one line; the base file is fmt-clean at 9062235, checked with edition 2024).
  The other nine are in the printed test texts (`save_load_behaviour.rs` 1270, 1283, 1305, 1321, 1336, 1361, 1391; `save_file.rs` 4877, 4894).
  Per the brief's rule that given texts are not reflowed, nothing was reformatted. **Needs a coordinator decision.**
- `gate-clippy.log`: rc=0 (`--workspace --all-targets -- -D warnings`).
- `gate-nextest.log`: rc=0, `981 tests run: 981 passed (3 slow), 16 skipped`.
- `gate-plan-static.log`: **rc=1**. Parts 2 and 3 pass (spec gate 0 failures; self-test; 13 red proofs ok). Part 1 fails with
  13 `FAIL deferred-minor with no disposition` lines, one per new entry. The checker (`scripts/plan-saveload-gate.sh` line 62) requires a
  `DISP <entry-id> <apply|park> ...` line in `design/PLAN_gui_save_load_v0.md` for each new deferred entry. The brief does not name that plan file,
  and the DISP wording is a decision per entry (apply or park), so I stopped and did not add lines. **Needs a decision: write DISP lines (and which verb for each), or the checker rule changes.**
- `gate-plan-green-p3.log`: **rc=1**. The GREEN P3 rows pass (save_file 11, save_load_behaviour 6, change-behaviour 1, change-keyboard 1,
  change-round_screens 3, change-create_round_behaviour 3). The checker fails `--after P3` on the five s1 entries (`-s1-m2`..`-s1-n4`). The s2 entries are not reported by this run; the reason is not known and was not checked.

The gate summary lines were added to the step-3 commit message (amend, before push), as the brief allows.

## Step 5: push

- `git push origin HEAD`: `9062235..1176094  HEAD -> build/saveload-p3`. `git ls-remote` confirms origin's head is 1176094.
  The push ran with a failing static gate (see above) and was made because the brief orders it after the capture. Not merged, not tagged; `.github/` not touched.
- The report file is the only uncommitted file in the worktree.

⚠ Gate failures: `cargo fmt --check` (10 diffs, one in s1 production code); `plan-saveload-gate.sh static` and `green-group P3` (13 and 5 entries without a DISP disposition line). Also the s1 probe-test and mutation-gate questions above.

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit new findings in this fold; 13 filed as deferred-minor (s1 M-2, N-1..N-4; s2 M-1..M-6, N-1, N-2); 3 gate failures (fmt, plan static, plan green-group P3).
