# Walk-2 PR 1 plan, r2 fold (`design/PLAN_walk2_pr1.md`, fold commits 8d55252 and b1a6e0b)

- Author: Opus, high effort, under Brian's autonomy grant (2026-10-21). Brief: coordinator
  `briefs/walk2-pr1-plan-r2-fold.md`. Input: `design/agent-reports/walk2-pr1-plan-r2.md`
  (0 C / 4 I / 3 M / 1 N, at 553e163; not edited).
- All four Importants were re-verified against the tree (48d9f8b code) and folded. No
  spec text changed: no fix needed any. No new PROVISIONAL item.

## Findings

- I-1 (folded, fix text as given): verified. `node.rs` `differs_note` returns a note only
  while Synced and the field differs; `node.slint` L142 shows the job line only
  `if NodeBridge.job-running`; `Node::begin` leaves the state and `latest` alone. The
  Synced state now edits Cookie file to `/other` and then holds a Connect. The fake's
  `read_cookie` ignores the path, so the Connect reaches its first call. S5a gains the
  Build mutant "the running job's line a `SelectableText`".
- I-2 (folded, fix text as given, with "a new window" added): verified. `restore_round.rs`
  L128-137 `on_opened` calls only `RestoreModel::open`, which gives step 2 while Synced
  (`restore/mod.rs` L255-261). `inputs_gate` is off while `job_line()` is some
  (L314-318). `app_with` starts no start-up try, so the order can be done.
- I-3 (folded, fix text as given): verified, spec §4.2.1: the challenge shows under "Show
  details", closed at start.
- I-4 (folded, fix text as given, plus one test of the same class): verified
  (`round_screens.rs` L3194-3196). A grep for the class found one more test:
  `walk1_i1_panel_text_and_icons` (L3460-3463) asserts "one read-only text input for the
  panel". Its panel has a `mr: no --keys` top line, so a `SelectableNotice` top line would
  make that two. Folded as a rule: count only the input holding `copy_all()`. Greps G9
  (`== Some("Text")`), G10 (`"ActionNotice"`) and G11
  (`accessible_read_only() == Some(true)`) now list every hit with a rule. Both tests are
  now rewritten rows in S5b's table and filter (6 rows; nextest matches 4 now).
  "Names" says `SelectableNotice`'s `TextInput` has `accessible-role: text` and
  `accessible-label` set to its text, which the new lookup and
  `round_fields_take_seed_rule`'s field filter both need. The checker read grep ids as
  `G\d`, so G10 and G11 rows went unread; it now reads `G\d+`.
- M-1, M-2, M-3, N-1: not folded. They are filed in FOLLOWUPS
  `walk2-pr1-plan-r2-deferred-minors` (deferred-minor).

## Class sweep (r2 I-1 to I-3: a row whose states never show its mutant's element)

Every RED row was checked. Each named mutant (each Catches item and each Build mutant)
now has a line in `design/PLAN_walk2_pr1-witnesses.tsv` (116 lines). Each line names the
state, value or source read in the row's Expected that shows the element the mutant
changes. The one exception is a Catches item the checker's mutant models already prove
(part "mutants"). The new checker part "witnesses" machine-checks three things. Each
line's mutant is quoted from the row's Catches cell or from the step's Build mutants. Its
state is quoted from the row's Expected. Every Catches item, and every Build-mutant
mention of a row, has a witness. Whether the quoted state really shows the element is
still a reviewer's call.

The sweep fixed these rows (beyond I-1 to I-3):
- `node_form_selectable_blocks`: the Catches item "a block per line" could not fail,
  because no Node form text has two lines. It is dropped.
- `round_screens_selectable_blocks`: (elapsed-block) could not fail, because the tour
  shows no elapsed-time line (`watch.rs` L716: only while a long run runs). The row now
  also checks `held_run(Held::Rescan)`'s window. Its (reason-block) witness, Create step
  1's Manual reason, is now named in Expected. Its Build mutants must pick an S row and
  an N row that the row's states show.
- `node_screen_keeps_focused_block_in_view`: the row now first asserts that the page
  scrolls (STOP if not), as `status_bar_state_text_block` already did.
- `selectable_text_quick_drag_pans`: the note "a guard row" moves out of its own Catches
  item. It was not a mutant.

Rows checked, as row: the state that shows the mutant's element (the full map is in the
TSV):
- S1: `cookie_read_failure_kinds`: models, plus the folder text `Is a directory (os
  error 21)`. `cookie_read_real_files`: the `ff fe` file. `check_1_cookie_missing_u1`:
  U1's whole text, "nothing after it", no request. `check_1_cookie_unreadable_u1a`: the
  `ff fe` case and the folder ending. `reply_r12_cookie_missing`: the removed cookie, no
  request. `reply_r12_cookie_unreadable_u1a`: the folder of the same name.
  `job_check_cookie_u1a`: `CookieUnreadable` gives U1a.
  `node_screen_state_text_and_retry`: U1 without the wrapper.
- S2: `remembered_file_format`: `/b c`, `/é` and the first line.
  `remembered_bad_first_line`: `refugium cookie paths 2`.
  `file_store_writes_tmp_then_renames`: `.tmp` made a folder, and `missing/` created.
  `node_remembers_on_synced`: models, plus the start-up Synced and /b vs /z.
  `first_run_line_rule`: models, plus `begin_connect` → none. `remembered_rows_and_use`:
  rows [/b, /c], and /zzz vs /c. `remember_moves_to_top`,
  `remember_skips_unrememberable`, `remembered_file_details` and
  `default_prefers_remembered_existing`: models.
- S3: `connected_line_text`, `continue_place_kept_when_node_reopens` and
  `continue_place_labels`: models.
- S4a: `node_form_column_width_set`: 1890 before a Connect.
  `node_form_texts_wrap_inside`: the 300-character U1 text. `node_form_order`: Tip old
  with Show details pressed (I-3), and "Network: signet" in every state.
  `node_form_show_details`: the Synced challenge hidden, expandable, and still open after
  re-opening. `status_bar_name_only_on_node_form`: models, plus Restore step 1.
- S4b: `node_screen_connected_line`: Restore step 1 with no Continue, and Node not
  reachable with no line. `connect_secondary_while_synced`: Tab to Connect after Synced.
  `continue_after_synced_connect`: the focus ring on Continue, Restore step 3 (I-2),
  Balance's read, and the held-try Create case.
  `synced_after_leaving_node_moves_no_focus`: "Back to start", then the release.
- S4c: `node_screen_remembered_list`: the field A with row B, the buttons' tops below the
  path, no Core call, the accessible label. `node_screen_first_run_line`: checked while
  held. `node_screen_reads_store_once`: `loads()` 1, `saved().len()` 3, `fail_saves`.
  `config_dir_is_the_scan_records_folder`: `/x/refugium`.
- S5a: the nine harness rows: `SelectableHarness`, with the `tall`, mock-time and
  source-read clauses of each. `selectable_text_middle_click_keeps_value`: each listed
  component, the value reset, and the source read. `node_form_selectable_blocks`: the
  `/other` edit, the held Connect (I-1), and U1 with no store.
  `node_screen_keeps_focused_block_in_view`: the scroll assertion.
  `status_bar_state_text_block`: the name, the `Footer` input, and the scrolling page.
  `round_blocks_keep_their_look`: the source read of each id.
- S5b: `round_screens_selectable_blocks`: the tour screens, Create step 5's lists,
  Receive's two-line amber block, the member rows, Create step 1's Manual reason, and
  `held_run(Held::Rescan)`. `round_blocks_keep_their_look` (rewritten): the source read.
- No named mutant (rewritten, empty Catches): `fold_i1_status_bar_not_reachable_text_and_retry`,
  `fold_i1_status_bar_every_retry_state_text_and_retry`, `node_form_order` (S4b, S4c),
  `walk1_i1_save_by_tab_from_copy_all`, `walk1_i1_watch_by_tab_from_copy_all`,
  `mr_panel_widget_lines`, `walk1_i1_panel_text_and_icons`.

## Observation (not folded, not new: for the coordinator)

On the Node form, a seed-rule refusal under Port or Cookie file comes from
`GuardedField`'s notice. The inventory row parts.slint:127 makes it a block (S, "every
refusal"). But §5.5's Node form list ("the selectable blocks are exactly: …") does not
name it. This predates the fold and no row exercises it. I-4's fold only fixes the step
where it converts (S5b).

## Machine checks run (output pasted)

```
$ bash scripts/plan-gate-walk2-pr1.sh        (exit 0, at b1a6e0b, clean tree)
PASS checker: plan-walk2-pr1-check: 64 passed, 0 failed
PASS witnesses: 116 map lines anchored in their rows; all 105 Catches items and every Build mutant witnessed
PASS existing G9 ('== Some("Text")'): 1 hits in 1 files, all listed
PASS existing G10 ('"ActionNotice"'): 2 hits in 1 files, all listed
PASS existing G11 ('accessible_read_only() == Some(true)'): 2 hits in 2 files, all listed
PASS filters: S5b's filter names exactly its 6 rows (4 exist in the tree now)
PASS ci/code-docs-check.sh: code-docs check: ok (197 code files, 312 docs files, 15 listed as code)
PASS ci/run-decision-test.sh: run-decision tests: 69 passed, 0 failed
PASS red proof i1-reverted: exit 1, FAIL witnesses: map line 95: S5a node_form_selectable_blocks: state 'then Cookie file edited to `/other` (the
PASS red proof i2-reverted: exit 1, FAIL witnesses: map line 48: S4b continue_after_synced_connect: state 'pressed: Restore step 3, the card kept'
PASS red proof i3-reverted: exit 1, FAIL witnesses: map line 34: S4a node_form_order: state 'then "Show details" pressed: the challenge line "Sign
PASS red proof elapsed-reverted: exit 1, FAIL witnesses: map line 118: S5b round_screens_selectable_blocks: state "`held_run(Held::Rescan)`'s window (
PASS red proof catches-unwitnessed: exit 1, FAIL witnesses: S5a node_form_selectable_blocks: Catches item 'a block per line' has no witness line
PASS red proof build-unwitnessed: exit 1, FAIL witnesses: S5a node_form_selectable_blocks: named 3 times in Build mutants, 2 witness lines from them
PASS red proof g11-row-missing: exit 1, FAIL existing G11 ('accessible_read_only() == Some(true)'): tree {...} vs table {...}
PASS red proof i4-row-unfiltered: exit 1, FAIL filters: S5b's filter names ['mr_panel_widget_lines', 'walk1_i1_panel_text_and_icons'] unlike its tables
PASS filter S1..S5b parse; match 1, 0, 0, 3, 0, 0, 0, 4
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
plan-gate-walk2-pr1: 29 passed, 0 failed          (the nine earlier red proofs still pass)
$ python3 design/agent-reports/ui-spec-create-restore-cite-check.py
mr citations: 53, misses: 0; rpc misses: 0 (exit 0)
$ cargo nextest run --locked -p refugium-view -E 'binary(wizard_texts)'   (nix develop .#)
9 tests run: 9 passed, 0 skipped
```

Correction: 8d55252 alone fails `ci/code-docs-check.sh`
(`FAIL design/PLAN_walk2_pr1-witnesses.tsv is named here, but ci/run-decision.sh's
CODE_DOCS does not list it`). The fold's first gate run had the map untracked, so the
check did not see it. b1a6e0b lists the map in `ci/run-decision.sh`'s `CODE_DOCS` and in
ci.yml's push and pull_request path filters, as the coverage map is listed. That is a CI
file change, so the PR description must say so. The run above is at b1a6e0b. The gate
also went red once while the fold was written. Two red proofs had bad patterns
(`plan-gate-walk2-pr1: 17 passed, 2 failed (red proof i1-reverted red proof
elapsed-reverted)`); both were fixed before the run above. Windows: the fold touches no
`#[cfg]`-gated row (r2 M-1 is deferred), so no Windows compile was run.

Not covered (the gate's NOT COVERED line): whether a row's Expected is what the spec means
beyond the quoted texts; whether a witness line's state really shows its mutant's element
(the map is anchored in the rows, not proved); layout values; whether a screen row can
fail (the build mutants at GREEN show it); the full suite, Windows and xvfb jobs;
FOLLOWUPS' OP lines.
