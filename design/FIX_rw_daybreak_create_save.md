# FIX_rw_daybreak_create_save: Daybreak rw-4, create, save and import (RW-08, 09, 10, 11, 12, 13, 16, 17)

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14. FIX author for PR plan row rw-4 of
  `coordinator/agent-reports/grade-daybreak-rw-1214.md` (the grade). Brief `coordinator/briefs/author-fix-rw-daybreak-1214.md`.
- Track: small fix (the grade's PR plan row 8). No flag, command, exit code or mr change. One new holder text (RF-G4u),
  one BW spec row (in the coordinator repo, section 4), the approve note's new draw-time condition (RW-12), and RF-G10 in one
  more case (RW-11).
- Base: refugium-wallet `main` at `e20d6b2d57dbcc6f9cc89913d6687bdf702f89d0` (Merge #310). Every line number below is on
  that commit.
- Sources (binding): the grade ("Final grades" rows RW-08..13, 16, 17; "RW-13 ruling and holder text" R13a-R13c; "Rulings on
  the triage open questions"; "PR plan" row rw-4; "Proposed FOLLOWUPS lines"); the triage halves
  `coordinator/agent-reports/triage-daybreak-rw-a-1214.md` (RW-08..12) and `-b-1214.md` (RW-13, 16, 17); the other AI's current
  layer `rw-current.patch` (sha256 `4045bb3d5e29ea6e6954a29dcbf8ac3569caea860fe30aa5dd05b72b0b152bb9`, read only, outside
  every repo). This doc takes only this row's hunks of that layer; where the grade departs from it, the grade wins (RW-13).
- The whole intended change is Appendix A, a `git diff` against the base. Section 9 gives the command that applies it.

## 1. Scope, grades and what is left out

| id | grade (the grade's table) | class | what this PR does |
|---|---|---|---|
| RW-08 | M | B | `BalanceModel::chain_follow_up` chains the Receive read only while the wallet's Receive control is on; otherwise it forgets the Receive hand-out (layer hunk, as is). |
| RW-09 | M (test coverage) | D | Layer's rewrite of `scpp_walk_start_to_finish` (old body kept as `scpp_header_receive_later_epoch`), with its Build step reworked so all four plants fail it (section 6.3). |
| RW-10 | N (unreachable in production) | B | `Walk::set_epoch` clears the old member's address and line on a real epoch change; `answer_addr` refuses a match with no first address; a walk-address reply for another epoch is dropped (layer hunks, as is). |
| RW-11 | M, non-secret | C | A Save whose job cannot start takes the Save dialog's cancel path (`invoke_save_cancel`), so the waiting approval is dropped and RF-G10 shows (layer hunk), plus a debug-only fault hook for its RED row. |
| RW-12 | I | C | The approve note shows only for a held, unchanged approval whose current draft is in the open file (layer hunk, as is). |
| RW-13 | I | B+A | RF-G4u: an item state not in BW 4.4's list, or a later `refugium-sitting-receipt-` format, AFTER RF-G5 and the integrity block, gets the new text R13c instead of RF-G4 (the grade's placement and text, not the layer's). |
| RW-16 | N, secret (listed) | C | `SaveDialog::weak_warning_for(&str, Network)`; the Password warning no longer builds a probe `SaveDialog` per keystroke (layer hunks, as is). |
| RW-17 | N (docs) | D | IMPLEMENTATION_PLAN PMD-7r line points at E6 and §4.6.1 (layer hunk, as is). |

Left out on purpose (other rows of the PR plan or ruled out):
- `offline.rs` layer hunk 2 and `w2_sitting.rs` layer hunk 3 (`rv_approval_names_receipt_states` pre-D28 printed refusal): RW-14,
  ruled wontfix ("accept, as main does", grade triage B Q3).
- `screens_plan.rs` layer hunk 2 (`scpp_action_step2_fee_rate`): RW-04, rw-2.
- `w2_sitting_behaviour.rs` (all four hunks), `w2_sitting_wiring.rs` hunk 1 (the `MR_SITTING` stub's `--sitting-format` line),
  `sitting_spawn.rs`, `recovery_support/ceremony.rs`: RW-01, rw-1.
- The layer's own RW-13 text ("This version of Refugium Wallet does not recognize a backup status. ...") and its test
  `rv_import_preserves_backups_on_an_unknown_receipt_state`: replaced by R13c and the six rows of sections 6.1 and 6.2.

## 2. Hunks shared with rw-1 (rw-1 lands first)

Measured against the layer's rw-1 hunks (no rw-1 branch exists on origin at 2026-12-14; `git ls-remote --heads origin` lists
only `fix/rw-daybreak-heir-payment` for Daybreak):

| file | rw-1 hunk (layer) | rw-4 hunk (this doc) | overlap |
|---|---|---|---|
| `crates/mr-gui/tests/w2_sitting_wiring.rs` | `@@ -544,6 +544,7 @@`: one line in `MR_SITTING` (the stub answers `--sitting-format`) | `@@ -2308,0 +2309,76 @@`: two new tests after `approve_without_save_file_opens_save_first` | none textually (about 1,760 lines apart). Behaviour: `cancelled_approval_is_not_resumed_by_ordinary_save` launches a sitting through this stub; after rw-1 the launcher asks `--sitting-format` first, which rw-1's stub line answers. Rebase only. |
| `crates/mr-gui/tests/w2_sitting_behaviour.rs` | four hunks (SCRIPT, MR_SITTING, the exit-codes stub, a new test) | none | none |
| `crates/refugium-view/tests/w2_sitting.rs` | none in the layer | `@@ -5452,0 +5453,92 @@` (RW-13 rows) and `@@ -6277,0 +6370,2 @@` (RW-10 line in `rw2_receive_limit_of_the_imported_card`) | none |
| `crates/mr-gui/src/save_load.rs` | none | `:259-266` (RW-16), `:934` (RW-11 hook), `:1084-1086` (RW-11) | none |

Correction to the grade's PR plan note ("rw-4 and rw-1 both edit tests/w2_sitting.rs and w2_sitting_behaviour.rs"): on the
layer, the one file both rows edit is `crates/mr-gui/tests/w2_sitting_wiring.rs`. If rw-1's own FIX doc adds a hunk to
`w2_sitting.rs` or `w2_sitting_behaviour.rs`, the rw-4 builder rebases onto it; the rows here do not read either file's launcher
constants.

## 3. Decisions (binding on the build)

D1 (RW-08). Replace `chain_follow_up`'s body (balance/mod.rs:1094-1105) with the layer's: it returns `Some((k, e))` only when
`self.wallet_actions(restore, node, k, e, "").controls.first()` is enabled (the same control as the wallet's Receive button),
else calls `self.forget_receive()` and returns `None`. Holder-visible effect: after "Recheck balance", a wallet whose Receive is
now off shows no Receive address and its Receive control shows its existing off reason; no new text.

D2 (RW-09). `scpp_walk_start_to_finish` becomes the layer's walk (Receive on the wallet screen, Send, Build, Save, the SHA-256 of
the saved file, Back, Refresh the wait) PLUS this doc's Build-step assertion: exactly one `walletcreatefundedpsbt` NamedCall in
`ScriptedCore::events()`, with `locktime` 0, `outputs` `[{SEND_PAY: "0.00150000"}]`, `options.fee_rate` `"1.500"` and the two
coins `{txid: 64-hex 1, vout 0}`, `{txid: 64-hex 2, vout 0}`. Without it the locktime plant passed (section 6.3). The old body is
kept as `scpp_header_receive_later_epoch`.

D3 (RW-10). The layer's walk.rs and walk_address.rs hunks as is: `answer_addr(.., true)` returns `None` while the refuge's
`first_address` is empty; `set_epoch` changes nothing when the epoch is the same, and on a change clears `first_address` and
removes the refuge's line; `WalkAddressDone` carries the requested epoch `e` and `finish_walk_address` drops a reply whose refuge
is now at another epoch. Production cannot reach it today (`Walk::set_epoch` has no non-test caller; the Addr screen offers only
Skip and Back with no address, walk.rs:820-830); it is defence in depth.

D4 (RW-11). `save_press` (save_load.rs:1081-1086): when `spawn` returns false, call `b.invoke_save_cancel()` and `return`
(the cancel handler at :287-306 clears the dialog, `after`, `save_as`, `save_as_waiting` and `approve_after_save`, shows RF-G10
when an approval was waiting, and refreshes). The RED row needs `spawn` to fail on demand: a debug-only hook in
`crate::test_hooks`, `SAVE_JOB_NOT_STARTED = "save-job-not-started"`, read at the top of `spawn` (save_load.rs:934): when on,
`diag!("save job not started: test hook")` and return false. Mechanism note: the grade asked for "a `#[cfg(test)]` seam"; the
row is an integration test (`tests/all.rs`, binary `gui_tests`), which compiles the library without `cfg(test)`, so the seam
follows `test_hooks`' existing rule instead (compiled in only with debug assertions; a release build reads no variable,
test_hooks.rs:1-6). No holder text: RF-G10 is the existing "Not approved: save the Refugium to a file to approve it."

D5 (RW-12). The approve note (create_round.rs:2346-2353) shows `create::approve_saved_note(<file name>)` only when ALL hold:
the model holds a retained offline approval (`retained_offline_approval().is_some()`); the settings did not change since it
(`!offline_approval_changed()`); a save file is open and has a name; the last save did not fail (`!save_failed()`); and the
open file holds the current Create draft (`!is_due(&Zeroizing::new(m.to_draft()))`). Otherwise the note is empty. Text
unchanged (SH-5).
- Draw-time note (the grade's reviewer check, measured here): the check serializes the Create draft on every Create redraw.
  A temporary probe (not committed) on `w2_sitting`'s `b_rig()` model (an exported approval held) measured
  `draft_bytes=4471 n=1000 total_ms=113 per_call_us=113` under the test profile (opt-level 2), so about 0.11 ms per redraw.
  The same refresh already serializes the draft once for autosave (`autosave_due_with`, save_load.rs:686-688); this adds a
  second. Residue: the draft bytes are wrapped in `Zeroizing`, and the serializer's freed intermediate buffers go through
  mr-gui's `ZeroFree` allocator, whose row `zero_free_residue::zf_create_draft_frees_no_name` builds and drops a Create draft and
  finds no freed block holding a typed name (it runs in the gate; section 8). No plain-String copy outlives the call.

D6 (RW-13, the grade's R13a-R13c, verbatim where quoted).
- Text (new constant `RF_G4U` in create/sitting/offline.rs, R13c): "This result was written by a newer mr-sitting than this
  Refugium Wallet reads, so it is not taken. Keep every plate and paper of that sitting, and the result file. Update Refugium
  Wallet, then import the same result file." (39 words, `wc -w`.)
- Placement (R13a): in `check_sitting_receipt`, after RF-G5 (returned at offline.rs:71) and after the items/digest/network/wallet_check
  block (offline.rs:86-96), immediately before the "Items 0..n-1" loop (offline.rs:97), so before the state rule (:133).
- Format (R13b): the `format` test leaves the block. After the block: `format` equal to `refugium-sitting-receipt-1` goes on;
  a string that begins `refugium-sitting-receipt-` and is not that one gets RF-G4u (including `refugium-sitting-receipt-` with
  nothing after it, and `-2`, `-10`); every other value (another string, a number, null, missing) gets RF-G4. The format test
  runs before the state test, so an unreadable format with an unknown state keeps RF-G4 ("Every other format keeps RF-G4").
- State (R13b): any item (inventory items and SI-7b items alike) whose `state` is a string not in `RECEIPT_STATES`
  (`verified`, `printed-not-read-back`, `skipped-test-network`) gets RF-G4u. A missing or non-string state is not a state of a
  later writer: the state rule gives RF-G4, as today (the layer's test, kept).
- Effects named: an altered result (any integrity-block failure) keeps RF-G4 whatever state or format it also carries; a skip on
  main keeps RF-G5. Every RF-G4 case on main that has neither an unknown string state nor a later-family format keeps RF-G4
  (the existing table rows of `rv_import_refuses_incomplete_receipt`, w2_sitting.rs:5325-5432, pass unchanged).

D7 (RW-16). The layer's two hunks as is: `SaveDialog::weak_warning_for(password: &str, network) -> Option<&'static str>`
(saveload/model.rs, `weak_warning` calls it), and `on_password_warning` (save_load.rs:259-266) calls
`SaveDialog::weak_warning_for(text.as_str(), session_network())`. The warning texts T26/T27 do not change. The residue the
grade names (the Slint SharedString, zxcvbn's state) stays under `saveload-whole-diff-p6p7-s1-m3` (FOLLOWUPS:5269), which stays
open.

D8 (RW-17). design/IMPLEMENTATION_PLAN_mr_gui_v1.md:4450-4451 becomes the layer's two lines: "  - **7r** uses the
case-insensitive BIP-39 English word list. See" / "    architect-secmn-stops-rw-1206 E6 and §4.6.1 for word boundaries and
list numbers."

## 4. Spec delta: BW spec row RF-G4u (coordinator repo, after rw-4 merges)

`SPEC_backup_workflow_v0_1.md` lives only in the coordinator repo (`coordinator/design/`; refugium-wallet has no copy:
`git ls-files design | grep -i backup_workflow` in rw prints nothing). As with the print-purge companion (coordinator commit
2e5c4ac3d, "SPEC_backup_workflow ... companion (FIX_mr_print_purge S4; mr#317 merged ...)"), the coordinator commits it after
the rw-4 PR merges, citing the merge sha. Exact edits (line numbers at coordinator HEAD 3c048b28c):
- S1, line 555: "`restorable` not checked). Anything else: RF-G4 (RF-G5 is checked first, 3.3.1);" becomes
  "`restorable` not checked). Anything else: RF-G4 (RF-G5 is checked first, 3.3.1; an item `state` not in 4.4's list, or a
  receipt format of a later version, after the checks above: RF-G4u);" (the grade's text, verbatim).
- S2, after the RF-G4 row at line 591, a new row:
  `| RF-G4u | import, a result of a later mr-sitting (an item `state` not in 4.4's list, or a receipt format that begins
  `refugium-sitting-receipt-` other than `-1`) | "This result was written by a newer mr-sitting than this Refugium Wallet reads,
  so it is not taken. Keep every plate and paper of that sitting, and the result file. Update Refugium Wallet, then import the
  same result file." | Sitting page |` (the case column's wording is this author's; the text column is R13c).
- S3, line 400: `receipt checks (section 4.4, RF-G5 checked first, then RF-G4)` becomes `receipt checks (section 4.4, RF-G5 checked
  first, then RF-G4, then RF-G4u)` (ruling F4).
- S4, `design/PLAN_backup_workflow_v0_1-coverage.tsv`, a new line after line 159 (the RF-G4 row), three tab-separated columns:
  the first 60 characters of the S2 row, `5`, and `owner:rw-4 refugium-view tests/w2_sitting.rs rv_import_unknown_state_keeps_backups,
  rv_import_later_receipt_format_keeps_backups, rv_import_unknown_state_after_integrity, rv_import_unknown_state_skip_on_main_rf_g5,
  rv_import_non_text_state_rf_g4, rv_import_other_receipt_format_rf_g4` (the `owner:` form: the cov stage takes only plan-row ids
  otherwise). Column 1 is exactly: `| RF-G4u | import, a result of a later mr-sitting (an item `
  Line 400's existing TSV quote (TSV:106) stays a prefix of the new line, so it needs no change.
- The plan gate's `spec` and `cov` stages already fail at coordinator HEAD (BASE spec blob drift; TSV:135); the companion commit shows no NEW cov failure.

## 5. Holder-visible changes and the journey drivers (journey CI rule)

Greps on rw `origin/main` (e20d6b2d), files `scripts/offline-sitting-journey.py scripts/offline_sitting_gui.py
scripts/visible_wallet_journey.py ci/fresh-recovery ci/regtest`, `git grep -n -E "<pattern>" origin/main -- <files>`:

| change | pattern | hits | expected driver result |
|---|---|---|---|
| RF-G4u new (import refusal) | `newer mr-sitting`, `Keep every plate\|Update Refugium Wallet` | none | unchanged: no driver imports a result with an unknown state or a later format |
| RF-G4 no longer shown for those two cases | `RF-G\|RF_G\|not taken\|Destroy every plate` | none | unchanged |
| approve note shown later (RW-12) | `approve_note\|approve-note\|approval is saved` | none | unchanged: offline_sitting_gui.py:479-498 presses "Approve and start sitting", saves in the dialog and waits for the launch; it never reads the note |
| RF-G10 on a Save whose job cannot start (RW-11) | `Not approved: save` | none | unchanged: drivers never make a thread spawn fail |
| Receive address dropped when a Recheck rules Receive out (RW-08) | `Recheck balance`, `Receive` | visible_wallet_journey.py:240 presses "Recheck balance" then "Send"; :216-229 read the first Receive address BEFORE the recheck | unchanged: nothing reads the address after the recheck |
| Password warning (RW-16) | `weak\|T26\|T27\|password` | only ci/fresh-recovery/fresh/oracle.py:56-58 (`tweak`, unrelated) | unchanged; texts T26/T27 unchanged |
| walk Addr screen (RW-10) | n/a | n/a | unreachable in production (D3) |

No file under mr's helper pathspec (`.cargo Cargo.toml Cargo.lock rust-toolchain.toml vendor crates` of mnemonic-refugium)
changes, and neither does the launcher (`sitting_spawn.rs`) or `ci/regtest/recovery-helper.rev`: no helper re-pin, no drill or
fresh-recovery run is owed by this PR (the grade's PR plan row: "No re-pin"). The toolkit manual quotes none of these texts
(triage A "Compatibility"); no mr or md-cli flag or printed text changes, so no manual lockstep.

## 6. TRACE rows (RED seen to fail on the base with the tests applied, GREEN on the full change)

Commands (from the worktree, per `coordinator/briefs/cargo-env-standard-1124.md`: `CARGO_BUILD_JOBS=6
CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only`, `. ~/bin/jobserver-env && build-at-const-path`):
- V: `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 --no-fail-fast -p refugium-view --test w2_sitting --test screens_plan --test create_6_9 --test walk_address_job -E 'test(/^rv_import_unknown_state|^rv_import_later_receipt|^rv_import_other_receipt|^rv_import_non_text_state|^scpp_recheck_drops_receive_when_balance_rules_it_out$|^rv_epoch_change_reapplies_limit$|^walk_address_|^rw2_receive_limit_of_the_imported_card$/)'`
- G: `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 --no-fail-fast -p mr-gui --test gui_tests -E 'test(/::(approve_note_waits_for_the_approval|cancelled_approval_is_not_resumed_by_ordinary_save|save_job_not_started_drops_the_waiting_approval|scpp_walk_start_to_finish|scpp_header_receive_later_epoch)$/)'`
- S: `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 -p refugium-view --test save_file -E 'test(=slp7_weak_rule)'`

### 6.1 RED rows (base e20d6b2d + the tests and the D4 hook only)

| row | file | RED on base (pasted) |
|---|---|---|
| `rv_import_unknown_state_keeps_backups` (RW-13) | refugium-view tests/w2_sitting.rs | `left: Err("This result does not show every backup checked in the sitting, ...` `right: Err("This result was written by a newer mr-sitting ...")` |
| `rv_import_later_receipt_format_keeps_backups` (RW-13) | same | same left/right as above |
| `scpp_recheck_drops_receive_when_balance_rules_it_out` (RW-08) | tests/screens_plan.rs | `left: Some((0, 0))` `right: None` |
| `rv_epoch_change_reapplies_limit` (RW-10, changed row) | tests/create_6_9.rs | `panicked at crates/refugium-view/tests/create_6_9.rs:680:5: assertion failed: w.input().refuges[0].first_address.is_empty()` |
| `walk_address_refusal_expires_with_its_epoch` (RW-10) | tests/walk_address_job.rs | `:134:5: assertion failed: m.walk_address_due(0, &node)` |
| `walk_address_result_belongs_to_its_requested_epoch` (RW-10) | same | `:154:9: assertion failed: m.walk_address_due(0, &node)` |
| `approve_note_waits_for_the_approval` (RW-12, renamed from `approve_note_names_the_saved_file`) | mr-gui tests/create_round_behaviour.rs | `:2123:5: assertion ... failed: only a draft was saved` `left: "This approval is saved in pw14.refugium. ..."` `right: ""` |
| `cancelled_approval_is_not_resumed_by_ordinary_save` (RW-12) | mr-gui tests/w2_sitting_wiring.rs | `:2387:5` `left: "This approval is saved in w2-test.refugium. ..."` `right: ""` |
| `save_job_not_started_drops_the_waiting_approval` (RW-11) | same | `:2358:5: an unrelated Save resumed the approval: ` |
| `slp7_weak_rule` (RW-16, changed row) | refugium-view tests/save_file.rs | does not compile on the base: no function `weak_warning_for` (E0599), RUN-S below |

Measured (author's runs; logs in /scratch/cache/fix-rw-daybreak-create-save/scratch, not committed):
- V on base + tests (before `rv_import_non_text_state_rf_g4` was added): rc=100, "10 tests run: 4 passed, 6 failed, 335 skipped"
  (the six RED rows above in refugium-view; passing: the three RW-13 guards and `rw2_receive_limit_of_the_imported_card`).
  `rv_import_non_text_state_rf_g4` then ran alone on the same base: PASS (a guard) (11 run, 5 passed, with it).
- G on base + tests + hook: rc=100, "5 tests run: 2 passed, 3 failed, 846 skipped" (the three mr-gui RED rows above;
  `scpp_walk_start_to_finish` and `scpp_header_receive_later_epoch` pass: test-only change).
- RUN-S: see section 6.4.

### 6.2 Guard rows (pass on the base and after; they fail on a wrong placement)

| row | asserts | seen to fail |
|---|---|---|
| `rv_import_unknown_state_after_integrity` (R13a) | `flip_digit(core_sha256)` plus an unknown state, and plus a later format: RF-G4 | with the layer's placement (offline.rs hunk 1 of the layer, before the block) applied instead of D6: FAIL `:5499:5`, `left: Err("This version of Refugium Wallet does not recognize a backup status. ...` (rc=100; the grade's probe (a) reproduced) |
| `rv_import_unknown_state_skip_on_main_rf_g5` (R13a) | skip on main plus an unknown state: RF-G5 | passes under both placements (RF-G5 is first in both) |
| `rv_import_other_receipt_format_rf_g4` (R13b) | formats `refugium-sitting-receipt`, `other-receipt-2`, `2`, null: RF-G4, also with an unknown state beside | with the layer's placement: FAIL `:5541:9` (the unknown state wins over a bad format there) |
| `rv_import_non_text_state_rf_g4` (D6 State) | state `7` and null: RF-G4 | passes under both placements |
| `rw2_receive_limit_of_the_imported_card` (RW-10, changed: one `set_first_address(0, "tb1qexample")` line) | the walk counts after OP-ADDR | without the new line it fails once D3 is in (`answer_addr` refuses a match with no address) |

Layer-placement run (rc=100): "6 tests run: 2 passed, 4 failed" (`rv_import_later_receipt_format_keeps_backups`,
`rv_import_unknown_state_after_integrity`, `rv_import_unknown_state_keeps_backups`, `rv_import_other_receipt_format_rf_g4` fail).

### 6.3 RW-09 plants (the grade: each must fail `scpp_walk_start_to_finish`)

Each plant edits one source file, runs `G` filtered to `test(=screens_plan_behaviour::scpp_walk_start_to_finish)`, and restores
the file. Results with D2 (the reworked Build step) in the test:
| plant | edit | result |
|---|---|---|
| P0 none | — | PASS, rc=0 |
| P1 Receive wiring | mr-gui/src/balance_round.rs `on_show_address`: `if on {` -> `if false && on {` | FAIL rc=100, `:204:9: timed out: Origin's first address` |
| P2 Build | refugium-view/src/send/build.rs:747 `json!(0)` -> `json!(1)` (locktime) | FAIL rc=100, `:3631:5` (the request's locktime) |
| P3 Save's written bytes | refugium-view/src/send/mod.rs:1152 `write_private(path, &bytes)` -> `Ok::<(), std::io::Error>(())` (nothing written) | FAIL rc=100, `:3648:37` NotFound |
| P4 the saved PSBT's hash | same line, the PSBT written as hex text | FAIL rc=100, `:3649:5` (SHA-256) |
With the layer's test as is (no D2), P2 PASSED (rc=0): that is why D2 exists. P1, P3, P4 failed it the same way.

### 6.4 RW-16 and RW-17

- RUN-S on the base with the save_file.rs hunk: compile error E0599 (no `weak_warning_for` on `SaveDialog`); GREEN: PASS.
- RW-17 (prose): `grep -c 'words split on whitespace' design/IMPLEMENTATION_PLAN_mr_gui_v1.md` prints 1 on the base, 0 after.

### 6.5 GREEN (the full change, Appendix A)

On the full change (Appendix A), from the worktree with the cargo env above (logs not committed):
- `nix develop .# -c cargo fmt --all --check`: rc=0 (after `rustfmt` on the new w2_sitting_wiring.rs rows; the first run, rc=1,
  showed only those rows).
- `nix develop .# -c cargo clippy --locked --workspace --exclude mr-gui-ui --all-targets -- -D warnings`: rc=0.
- `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 --no-fail-fast --workspace --exclude mr-gui-ui --all-targets`:
  rc=0, "Summary [ 205.456s] 2411 tests run: 2411 passed (1 slow), 26 skipped". Every row of 6.1 and 6.2 passes in it, and
  `zero_free_residue zf_create_draft_frees_no_name` (D5) passes.
This is not the full gate (section 8).

## 7. Tests that change

- mr-gui tests/create_round_behaviour.rs: `approve_note_names_the_saved_file` is renamed `approve_note_waits_for_the_approval`
  and now asserts an empty note after a draft-only save (RW-12).
- mr-gui tests/screens_plan_behaviour.rs: the old `scpp_walk_start_to_finish` body becomes `scpp_header_receive_later_epoch`;
  a new `scpp_walk_start_to_finish` (D2).
- mr-gui tests/w2_sitting_wiring.rs: two new rows (RW-11, RW-12).
- refugium-view tests/create_6_9.rs `rv_epoch_change_reapplies_limit`: new assertions for D3.
- refugium-view tests/w2_sitting.rs: six new RW-13 rows and helpers `RF_G4U`, `refused_with`; one line in
  `rw2_receive_limit_of_the_imported_card` (D3).
- refugium-view tests/walk_address_job.rs: two new rows (RW-10). tests/screens_plan.rs: one new row (RW-08). tests/save_file.rs:
  `slp7_weak_rule` also checks `weak_warning_for` (RW-16).

## 8. Build gate and review class

- Gate (the builder, on the PR head; full CI as `scripts/build-gate.conf` `[refugium-wallet]` defines it, receipt = full):
  `/scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/build-gate.sh <worktree> e20d6b2d` (or the rebased base),
  output to a file and grep `^(PASS|FAIL|SKIP) `; exit 0 needed. It includes fmt, clippy `-D warnings`, the workspace nextest
  (with `zero_free_residue`), the doc tests, the xvfb rows, the regtest clippy and guards, and mutation.
- Review class: `review-class.sh` on a temporary commit of Appendix A (then reset): rc=0, "B funds path (4 files): balance/mod.rs,
  create/sitting/offline.rs, create/walk.rs, create/walk_address.rs; C other production (4 files): create_round.rs, save_load.rs,
  test_hooks.rs, saveload/model.rs; D tests/docs/evidence (9 files)", "REVIEW: s1 Opus design/threat slice with executed probes;
  s2 Sonnet tests-can-fail against mutation-gate survivors".
  Upward override: +A for RW-13 (new holder text RF-G4u in `create/sitting/offline.rs`, a class-B path the script's class-A list
  does not see). So B+A: s1 Opus executed advice + design, s2 Sonnet tests-can-fail against mutation survivors.

## 9. Applying Appendix A

From a fresh worktree at the base: `awk '/^```diff rw-4$/{f=1;next} /^```$/{f=0} f' design/FIX_rw_daybreak_create_save.md > /scratch/cache/<dir>/rw4.patch && git apply --check /scratch/cache/<dir>/rw4.patch && git apply /scratch/cache/<dir>/rw4.patch`
(run by the author on a clean checkout of e20d6b2d: the extract is byte-identical (`cmp`) to `git diff e20d6b2d` of the prototype, and `git apply --check` rc=0; the prototype is that diff, formatted after the GREEN nextest run (rustfmt touched only the new wiring rows)). Build order for RED-then-GREEN: tests and the D4 hook
first (section 6.1), then the source hunks.

## 10. WORDING_REVIEW row (mnemonic-refugium design/WORDING_REVIEW.md; direct-pushed after the PR merges, not in this PR)

- **RW4-W1** (rw import refusal RF-G4u, `check_sitting_receipt` in crates/refugium-view/src/create/sitting/offline.rs; source:
  refugium-wallet design/FIX_rw_daybreak_create_save.md D6, coordinator agent-reports/grade-daybreak-rw-1214.md R13c; status:
  PROPOSED): > "This result was written by a newer mr-sitting than this Refugium Wallet reads, so it is not taken. Keep every
  plate and paper of that sitting, and the result file. Update Refugium Wallet, then import the same result file."

RW-11 shows the existing RF-G10 in one more case and RW-12 shows the existing SH-5 note in fewer cases: no new wording.

## 11. FOLLOWUPS lines (listed only; direct-pushed after the PR merges, never in this PR)

New line (the grade's, verbatim):

    - [rw-save-spawn-failure-silent] status=open grade=N kind=ux owner=none filed=2026-12-14 src=coordinator/agent-reports/grade-daybreak-rw-1214.md#final-grades repo=rw :: A save job that cannot start logs "save job not started" (save_load.rs:934-954) and shows the holder nothing.

Status lines (append-only; `<sha>` is the rw-4 merge commit, filled at push time):

    - [rw143-s1-m1-chained-receive-on-check] status=closed@<sha> grade=M kind=ux owner=screens-plan filed=2026-11-21 repo=rw :: Recheck balance chains Receive only while the wallet's Receive control is on (2026-12-14: closed by rw-4 RW-08).
    - [rw143-s2-m1-walk-row-receive-here] status=closed@<sha> grade=M kind=test owner=none filed=2026-11-21 repo=rw :: scpp_walk_start_to_finish walks the wallet's Receive, Build, Save and the saved PSBT's hash; four plants fail it (2026-12-14: closed by rw-4 RW-09).
    - [rw1-approve-note-early] status=closed@<sha> grade=I kind=ux owner=bw-rw-2 filed=2026-12-09 repo=rw :: The approve note shows only for a held, unchanged approval saved in the open file (2026-12-14: regraded M->I by grade-daybreak-rw-1214, closed by rw-4 RW-12).
    - [rw1-approve-after-save-stale] status=closed@<sha> grade=M kind=ux owner=bw-rw-2 filed=2026-12-09 repo=rw :: A Save whose job cannot start takes the cancel path and drops the waiting approval (2026-12-14: closed by rw-4 RW-11).
    - [rw-rfg4-unknown-state] status=closed@<sha> grade=I kind=ux owner=none filed=2026-12-12 repo=rw :: A later receipt state or format gets RF-G4u after the integrity checks, never RF-G4's destroy advice (2026-12-14: regraded M->I by grade-daybreak-rw-1214, closed by rw-4 RW-13).
    - [rw-pmd7r-record-stale] status=closed@<sha> grade=N kind=docs owner=none filed=2026-12-07 repo=rw :: PMD-7r points at E6 and §4.6.1 (2026-12-14: regraded M->N by grade-daybreak-rw-1214, closed by rw-4 RW-17).

`saveload-whole-diff-p6p7-s1-m3` (FOLLOWUPS:5269, old format) stays open and is not touched (the grade).

## 12. Secret findings

RW-16 is the one secret item (listed, not counted; the grade's line): the probe copy was already `Zeroizing`
(saveload/model.rs:246, :288-290); this PR removes the probe `SaveDialog` per keystroke. The Slint SharedString and zxcvbn's
copies stay under row 864 of secret-criticals.md. No new secret finding.

## 13. What this doc does not cover

- The full CI gate on the PR head (the builder's; section 8), mutation survivors, the Windows job and the xvfb rows.
- rw-1's final hunks (no rw-1 branch exists yet; section 2 uses the layer's).
- The coordinator commit of section 4 and the direct pushes of sections 10 and 11.

## Appendix A: the change (`git diff e20d6b2d`)

```diff rw-4
diff --git c/crates/mr-gui/src/create_round.rs w/crates/mr-gui/src/create_round.rs
index da25e282..fdc454e3 100644
--- c/crates/mr-gui/src/create_round.rs
+++ w/crates/mr-gui/src/create_round.rs
@@ -2346,7 +2346,16 @@ fn draw(app: &AppWindow, c: &Shared) {
     public_kit::close_stale(app, ctl);
     let m = &ctl.model;
     b.set_approve_note(
-        if ctl.save.session.is_open() && !ctl.save.session.file_name().is_empty() {
+        if m.retained_offline_approval().is_some()
+            && !m.offline_approval_changed()
+            && ctl.save.session.is_open()
+            && !ctl.save.session.file_name().is_empty()
+            && !ctl.save.session.save_failed()
+            && !ctl
+                .save
+                .session
+                .is_due(&zeroize::Zeroizing::new(m.to_draft()))
+        {
             create::approve_saved_note(ctl.save.session.file_name())
         } else {
             String::new()
diff --git c/crates/mr-gui/src/save_load.rs w/crates/mr-gui/src/save_load.rs
index 36316778..e8c7c2d4 100644
--- c/crates/mr-gui/src/save_load.rs
+++ w/crates/mr-gui/src/save_load.rs
@@ -256,12 +256,8 @@ pub(crate) fn wire(app: &AppWindow, ctl: &Shared) {
         probe.set_path(&text);
         probe.synced_warning().unwrap_or_default().into()
     });
-    let svc = ctl.borrow().save.svc.clone();
-    b.on_password_warning(move |text| {
-        let mut probe = SaveDialog::new(&svc.borrow());
-        probe.set_password(&text);
-        probe
-            .weak_warning(session_network())
+    b.on_password_warning(|text| {
+        SaveDialog::weak_warning_for(text.as_str(), session_network())
             .unwrap_or_default()
             .into()
     });
@@ -932,6 +928,10 @@ fn delete_confirm(app: &AppWindow, c: &Shared) {
 
 /// Run `work` on a worker thread; its result comes back through `jobs_ended`.
 fn spawn(app: &AppWindow, c: &Shared, work: impl FnOnce() -> JobDone + Send + 'static) -> bool {
+    if crate::test_hooks::on(crate::test_hooks::SAVE_JOB_NOT_STARTED) {
+        diag!("save job not started: test hook");
+        return false;
+    }
     let tx = c.borrow().save.tx.clone();
     let weak = app.as_weak();
     let started = worker::spawn_blocking(work, move |done| {
@@ -1081,9 +1081,10 @@ fn save_press(app: &AppWindow, c: &Shared) {
     if let Some(job) = job
         && !spawn(app, c, move || JobDone::Create(job.run()))
     {
-        c.borrow_mut().save.save_dialog = None;
-        b.set_save_open(false);
-        clear_save_fields(app);
+        // The failed job cannot finish. Take the cancel path so the pending
+        // approval cannot be resumed by a later, unrelated successful Save.
+        b.invoke_save_cancel();
+        return;
     }
     refresh(app, c);
 }
diff --git c/crates/mr-gui/src/test_hooks.rs w/crates/mr-gui/src/test_hooks.rs
index 0e5653a5..5a68b224 100644
--- c/crates/mr-gui/src/test_hooks.rs
+++ w/crates/mr-gui/src/test_hooks.rs
@@ -47,6 +47,10 @@ pub const MESSAGE_CHILD_FAIL: &str = "message-child-fail";
 /// The message-only child signals and exits 0, as if the user closed it.
 pub const MESSAGE_CHILD_OK: &str = "message-child-ok";
 
+/// Every save-dialog job fails to start, as if the OS refused the thread (`save_load::spawn`
+/// returns false; rw-4 RW-11).
+pub const SAVE_JOB_NOT_STARTED: &str = "save-job-not-started";
+
 /// The three-panel intro shows by itself on Start (debug builds: only with this hook on, so
 /// the tests that drive the real binary, which click and count files on Start, see none).
 pub const INTRO_AUTO: &str = "intro-auto";
diff --git c/crates/mr-gui/tests/create_round_behaviour.rs w/crates/mr-gui/tests/create_round_behaviour.rs
index dac780d9..32fa6942 100644
--- c/crates/mr-gui/tests/create_round_behaviour.rs
+++ w/crates/mr-gui/tests/create_round_behaviour.rs
@@ -2097,9 +2097,9 @@ fn c3d_item1_g5_n9_create_rail_compact() {
         assert!(*h < 60.0, "rail item {h} px tall is stretched");
     }
 }
-/// Pw14 (SH-5): once the Refugium is saved, the sitting page's note names the saved file.
+/// Pw14 (SH-5): saving a draft does not mean an approval was made.
 #[test]
-fn approve_note_names_the_saved_file() {
+fn approve_note_waits_for_the_approval() {
     let sc = script();
     let app = open_create(&sc);
     let b = app.global::<CreateBridge>();
@@ -2120,11 +2120,7 @@ fn approve_note_names_the_saved_file() {
     }
     assert!(!sl.get_save_open(), "{}", sl.get_save_message());
     let _ = dir;
-    assert_eq!(
-        b.get_approve_note().as_str(),
-        create::approve_saved_note("pw14.refugium"),
-    );
-    assert!(b.get_approve_note().contains("This approval is saved in pw14.refugium. After the sitting, open that file: it finds the result by itself."));
+    assert_eq!(b.get_approve_note().as_str(), "", "only a draft was saved");
 }
 
 /// R35 (RW-2 C): the Open walk reopens at the first screen neither done nor skipped, never
diff --git c/crates/mr-gui/tests/screens_plan_behaviour.rs w/crates/mr-gui/tests/screens_plan_behaviour.rs
index 5ab6d081..a1e4db60 100644
--- c/crates/mr-gui/tests/screens_plan_behaviour.rs
+++ w/crates/mr-gui/tests/screens_plan_behaviour.rs
@@ -3553,11 +3553,9 @@ fn scpp_walk_move_forward() {
     pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
 }
 
-/// The whole walk (plan G1): Restore, Open your Refugium, the dashboard, a stub cell, the
-/// wallet, Receive here, Send, Back, Refresh the wait, with the scripted core; each step is found
-/// by its route and its title.
+/// Keep the dashboard shortcut to a different deposit epoch as a separate routing check.
 #[test]
-fn scpp_walk_start_to_finish() {
+fn scpp_header_receive_later_epoch() {
     use refugium_view::balance::FirstEpoch::Epoch;
     let (app, sc) = wait_wallet_at(Epoch(2), Epoch(1), Some(a_of(0)));
     assert_eq!(
@@ -3580,14 +3578,81 @@ fn scpp_walk_start_to_finish() {
         a_of(0),
         "the hand-out of wallet (0, 2)"
     );
-    app.global::<ShellBridge>().invoke_close_page();
-    pump_until(&app, "the dashboard", |a| route(a) == Route::Dashboard);
-    open_first_wallet(&app);
-    // Send, then Back to the wallet.
+    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 2);
+}
+
+/// Plan G1, rw143-s2-m1: from the restored wallet's cell to Receive, Send and Refresh the wait
+/// without reopening the wallet. Use Origin's real address and change derivations.
+#[test]
+fn scpp_walk_start_to_finish() {
+    use refugium_view::balance::FirstEpoch::Epoch;
+    use sha2::{Digest, Sha256};
+
+    let (app, sc) = wait_wallet_at(Epoch(0), Epoch(0), None);
+    assert_eq!(route(&app), Route::Wallet);
+    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 0);
+    assert_eq!(count_of(&app, T_RH_01), 1);
+    add_receive_read(&sc);
+    press(&app, T_RH_02);
+    pump_until(&app, "Origin's first address", |a| {
+        idle(a) && !a.global::<BalanceBridge>().get_address().is_empty()
+    });
+    assert_eq!(
+        app.global::<BalanceBridge>().get_address().as_str(),
+        RECEIVE0
+    );
+    assert!(common::shows_line(&app, RECEIVE0));
+
     press(&app, "Send");
     pump_until(&app, "Send", |a| route(a) == Route::RoundSend);
-    app.global::<ShellBridge>().invoke_close_page();
+    let send = app.global::<mr_gui::ui::SendBridge>();
+    send.invoke_pay_to_edited(SEND_PAY.into());
+    send.invoke_amount_edited("0.0015".into());
+    send.invoke_fee_edited("1.5".into());
+    script_send_build(&sc);
+    press(&app, "Build PSBT");
+    pump_until(&app, "payment review", |a| idle(a) && send.get_has_review());
+    // Build asked Core to fund exactly this payment: both of Origin's coins, the payee and
+    // amount typed, locktime 0 and the typed rate (the scripted reply does not depend on it).
+    let funded: Vec<serde_json::Map<String, serde_json::Value>> = sc
+        .events()
+        .into_iter()
+        .filter_map(|e| match e {
+            refugium_node::fake::Event::NamedCall {
+                method: Method::WalletCreateFundedPsbt,
+                params,
+                ..
+            } => Some(params),
+            _ => None,
+        })
+        .collect();
+    assert_eq!(funded.len(), 1, "one Build request");
+    let req = &funded[0];
+    assert_eq!(req["locktime"], json!(0));
+    assert_eq!(req["outputs"], json!([{ SEND_PAY: "0.00150000" }]));
+    assert_eq!(req["options"]["fee_rate"], json!("1.500"));
+    assert_eq!(
+        req["inputs"],
+        json!([
+            { "txid": format!("{:064x}", 1), "vout": 0 },
+            { "txid": format!("{:064x}", 2), "vout": 0 },
+        ])
+    );
+    press(&app, "Save unsigned PSBT…");
+    pump_until(&app, "the save dialog", |_| send.get_save_open());
+    let path = root("send").join("unsigned.psbt");
+    send.set_save_path(path.display().to_string().into());
+    press(&app, "Save");
+    pump_until(&app, "saved", |_| !send.get_save_open());
+    // SHA-256 of the decoded public SEND_PSBT fixture, including payee and change.
+    let bytes = std::fs::read(path).unwrap();
+    assert_eq!(
+        format!("{:x}", Sha256::digest(&bytes)),
+        "e4960555ad62983fc83aef47fa9b538003949f71e09be4637731ff62c98a99b1"
+    );
+    press(&app, "Back to Origin");
     pump_until(&app, "the wallet", |a| route(a) == Route::Wallet);
+    assert_eq!(app.global::<ShellBridge>().get_wallet_e(), 0);
     // Refresh the wait: step 1, titled T-AC-01.
     press(&app, "Refresh the wait");
     pump_until(&app, "step 1", |a| route(a) == Route::RoundRefresh);
diff --git c/crates/mr-gui/tests/w2_sitting_wiring.rs w/crates/mr-gui/tests/w2_sitting_wiring.rs
index 8ab9f556..9285374f 100644
--- c/crates/mr-gui/tests/w2_sitting_wiring.rs
+++ w/crates/mr-gui/tests/w2_sitting_wiring.rs
@@ -2306,6 +2306,104 @@ fn approve_without_save_file_opens_save_first() {
     assert_eq!(approvals(), 1);
 }
 
+/// rw-4 RW-11 (`rw1-approve-after-save-stale`): Approve's Save whose job cannot start ends as a
+/// cancel (RF-G10); a later, unrelated Save does not resume the approval.
+#[test]
+fn save_job_not_started_drops_the_waiting_approval() {
+    let (r, d) = guide_rig();
+    let b = r.app.global::<CreateBridge>();
+    let sl = r.app.global::<SaveLoadBridge>();
+    let approvals = || {
+        std::fs::read_dir(&d.0)
+            .unwrap()
+            .filter(|e| {
+                e.as_ref()
+                    .unwrap()
+                    .file_name()
+                    .to_string_lossy()
+                    .starts_with("refugium-approval-")
+            })
+            .count()
+    };
+    b.invoke_review_offline(b.get_offline_height(), b.get_offline_time());
+    b.invoke_approve_offline();
+    assert!(sl.get_save_open(), "the Save dialog opens first");
+    let first = TempDir::new();
+    sl.set_save_to(
+        first
+            .0
+            .join("w2-spawn.refugium")
+            .display()
+            .to_string()
+            .into(),
+    );
+    sl.set_save_password("correct horse".into());
+    sl.set_save_again("correct horse".into());
+    // SAFETY: nextest runs this test alone in its process; no other thread reads the variable.
+    unsafe {
+        std::env::set_var(
+            mr_gui::test_hooks::HOOK_VAR,
+            mr_gui::test_hooks::SAVE_JOB_NOT_STARTED,
+        )
+    };
+    sl.invoke_save_press();
+    // SAFETY: as above.
+    unsafe { std::env::remove_var(mr_gui::test_hooks::HOOK_VAR) };
+    assert!(
+        !sl.get_save_open(),
+        "the dialog closes when its job cannot start"
+    );
+    let shown = b.get_offline_message().to_string();
+    let _dir = save_to_file(&r);
+    assert!(
+        b.get_sitting_guide_open(),
+        "an unrelated Save resumed the approval: {}",
+        b.get_offline_message()
+    );
+    assert_eq!(
+        approvals(),
+        0,
+        "no approval after the job that did not start"
+    );
+    assert_eq!(
+        shown,
+        "Not approved: save the Refugium to a file to approve it."
+    );
+}
+
+/// An abandoned approval save must not launch a sitting after another Save.
+/// Only an explicit fresh approval can put the approval in the saved draft.
+#[test]
+fn cancelled_approval_is_not_resumed_by_ordinary_save() {
+    let (r, _d) = guide_rig();
+    let b = r.app.global::<CreateBridge>();
+    let sl = r.app.global::<SaveLoadBridge>();
+    b.invoke_review_offline(b.get_offline_height(), b.get_offline_time());
+    b.invoke_approve_offline();
+    assert!(sl.get_save_open());
+    sl.invoke_save_cancel();
+    let _dir = save_to_file(&r);
+    assert!(b.get_sitting_guide_open());
+    assert_eq!(b.get_approve_note().as_str(), "");
+    r.create
+        .with_model(&r.app, |m| assert!(m.retained_offline_approval().is_none()));
+
+    b.invoke_approve_offline();
+    let until = Instant::now() + Duration::from_secs(60);
+    while sl.get_running() && Instant::now() < until {
+        slint::quit_event_loop().unwrap();
+        slint::run_event_loop_until_quit().unwrap();
+        std::thread::sleep(Duration::from_millis(5));
+    }
+    assert!(!sl.get_running());
+    assert!(!b.get_sitting_guide_open(), "{}", b.get_offline_message());
+    assert_eq!(
+        b.get_approve_note().as_str(),
+        refugium_view::create::approve_saved_note("w2-test.refugium")
+    );
+    assert!(b.get_approve_note().contains("This approval is saved in w2-test.refugium. After the sitting, open that file: it finds the result by itself."));
+}
+
 // ---- rw#257 fold (Brian 2026-12-06): the guide's chain reference and the retained approval ----
 
 fn guide_rig() -> (Rig, TempDir) {
diff --git c/crates/refugium-view/src/balance/mod.rs w/crates/refugium-view/src/balance/mod.rs
index 143a8563..345bb48c 100644
--- c/crates/refugium-view/src/balance/mod.rs
+++ w/crates/refugium-view/src/balance/mod.rs
@@ -1091,15 +1091,21 @@ impl BalanceModel {
         self.chain = wallet;
     }
 
-    /// After a chained Balance read ended: the wallet to run the Receive read for when the read
-    /// ended with amounts; `None` (and the chain dropped) otherwise. The chain stays set while
-    /// the Receive read runs, so that Recheck balance stays dimmed; its end drops it.
+    /// Recheck balance chains to Receive only while the refreshed wallet still accepts deposits.
+    /// Keep the chain until the Receive read ends so that Recheck balance stays dimmed (SP-7).
     pub fn chain_follow_up(&mut self, restore: &RestoreModel, node: &Node) -> Option<(usize, u64)> {
-        let wallet = self.chain?;
-        if self.latest_counted(restore, node).is_some() {
-            Some(wallet)
+        let (k, e) = self.chain?;
+        // The same control as the wallet's Receive button. The title only formats off reasons.
+        if self
+            .wallet_actions(restore, node, k, e, "")
+            .controls
+            .first()
+            .is_some_and(|control| control.enabled)
+        {
+            Some((k, e))
         } else {
-            self.chain = None;
+            // A later read must not bring back an address we could no longer recheck.
+            self.forget_receive();
             None
         }
     }
diff --git c/crates/refugium-view/src/create/sitting/offline.rs w/crates/refugium-view/src/create/sitting/offline.rs
index 0a6a5773..0ac38952 100644
--- c/crates/refugium-view/src/create/sitting/offline.rs
+++ w/crates/refugium-view/src/create/sitting/offline.rs
@@ -20,6 +20,9 @@ const RF_G2: &str = "This result comes from an older mr-sitting and carries no b
 const RF_G3: &str = "This result is for another approval, not the one this Refugium exported.";
 /// RF-G4: the receipt is incomplete or wrong.
 const RF_G4: &str = "This result does not show every backup checked in the sitting, so it is not taken. Run the sitting again from the same approval. Destroy every plate and paper of the seeds made in that sitting. A plate or paper made there for a seed you brought is still a backup of that seed: keep it unless you still hold that seed's own backup. Destroy that sitting's recovery sheet if one was made, and delete every photo of it.";
+/// RF-G4u: the result of a later mr-sitting (an item `state` not in spec 4.4's list, or a later
+/// receipt format); it keeps the backups that sitting checked (rw-4 RW-13).
+const RF_G4U: &str = "This result was written by a newer mr-sitting than this Refugium Wallet reads, so it is not taken. Keep every plate and paper of that sitting, and the result file. Update Refugium Wallet, then import the same result file.";
 /// RF-G5: backups skipped on main.
 const RF_G5: &str = "The sitting skipped backups on mainnet, which mr-sitting never allows: this result is not taken.";
 /// RF-G6: another result is already accepted (the kept text, then the PARK-1 sentence).
@@ -44,6 +47,11 @@ const PRINTED: &str = "printed-not-read-back";
 /// Spec 4.1 `receipt_states` (D28): every receipt `state` this Refugium Wallet takes at import.
 /// mr-sitting offers the printed read-back skip only when the approval names PRINTED here.
 const RECEIPT_STATES: [&str; 3] = ["verified", PRINTED, SKIPPED];
+/// The receipt format this Refugium Wallet reads. Another format that begins
+/// [`RECEIPT_FORMAT_FAMILY`] is a later mr-sitting's (RF-G4u); any other format is RF-G4.
+const RECEIPT_FORMAT: &str = "refugium-sitting-receipt-1";
+/// The prefix every receipt format of mr-sitting begins with.
+const RECEIPT_FORMAT_FAMILY: &str = "refugium-sitting-receipt-";
 
 /// Whether `a` is the approval `made`, or `made` without `receipt_states` (an approval written by a
 /// Refugium Wallet from before D28, spec 4.1: still prepared, finalized and imported).
@@ -56,7 +64,7 @@ fn same_approval(made: &Value, a: &Value) -> bool {
 }
 
 /// Spec 4.4's import checks on a result's receipt, in the order of 3.3.1: RF-G5 first, then
-/// RF-G4. `core` is the result's `core`; `plan_network` is the network line of the approval's
+/// RF-G4, with RF-G4u after the integrity block (rw-4 RW-13). `core` is the result's `core`; `plan_network` is the network line of the approval's
 /// plan (`main`, `signet`, `testnet`, `regtest`). Returns the number of `items[]`.
 pub fn check_sitting_receipt(
     core: &Value,
@@ -83,8 +91,7 @@ pub fn check_sitting_receipt(
     else {
         return wrong();
     };
-    if receipt["format"] != "refugium-sitting-receipt-1"
-        || receipt["core_sha256"] != digest(core)
+    if receipt["core_sha256"] != digest(core)
         || receipt["inventory_sha256"] != hash(inventory.as_bytes())
         || receipt["network"] != plan_network
         || !["main", "signet", "testnet", "regtest"].contains(&plan_network)
@@ -94,6 +101,24 @@ pub fn check_sitting_receipt(
     {
         return wrong();
     }
+    // RF-G4u, only after RF-G5 and the integrity block above (BW 4.4): a later receipt format, or
+    // an item state this version does not know, is a newer mr-sitting's result. Its backups were
+    // checked, so the holder keeps them and updates. Any other format stays RF-G4.
+    let format = receipt["format"].as_str().unwrap_or_default();
+    if format != RECEIPT_FORMAT {
+        return if format.starts_with(RECEIPT_FORMAT_FAMILY) {
+            Err(RF_G4U.into())
+        } else {
+            wrong()
+        };
+    }
+    if items.iter().any(|i| {
+        i["state"]
+            .as_str()
+            .is_some_and(|state| !RECEIPT_STATES.contains(&state))
+    }) {
+        return Err(RF_G4U.into());
+    }
     // Items 0..n-1: one per inventory item, with its kit and label.
     for (i, (item, t)) in items.iter().zip(&triples).enumerate() {
         // A printed item's read-back may be skipped only for a public string of the inventory
diff --git c/crates/refugium-view/src/create/walk.rs w/crates/refugium-view/src/create/walk.rs
index e5d0cb0b..62dedc05 100644
--- c/crates/refugium-view/src/create/walk.rs
+++ w/crates/refugium-view/src/create/walk.rs
@@ -847,10 +847,13 @@ impl Walk {
         ))
     }
 
-    /// The answer to OP-ADDR for refuge `refuge`; returns the text shown after it (`None` when the
-    /// seed's fingerprint did not match: nothing is shown and nothing counts).
+    /// A device counts only after its fingerprint and the current member's first address match.
     pub fn answer_addr(&mut self, letter: char, refuge: usize, matched: bool) -> Option<String> {
-        let epoch = self.input.refuges.get(refuge)?.epoch;
+        let r = self.input.refuges.get(refuge)?;
+        if matched && r.first_address.is_empty() {
+            return None;
+        }
+        let epoch = r.epoch;
         let d = self.device_mut(letter);
         if !d.fp_matched {
             return None;
@@ -1071,8 +1074,13 @@ impl Walk {
     /// The refuge moved to another epoch (a new lock period): counts of the earlier epoch no
     /// longer count.
     pub fn set_epoch(&mut self, refuge: usize, epoch: u64) {
-        if let Some(r) = self.input.refuges.get_mut(refuge) {
+        if let Some(r) = self.input.refuges.get_mut(refuge)
+            && r.epoch != epoch
+        {
             r.epoch = epoch;
+            // Neither the old member's address nor its refusal applies to the new member.
+            r.first_address.clear();
+            self.lines.remove(&refuge);
         }
     }
 
diff --git c/crates/refugium-view/src/create/walk_address.rs w/crates/refugium-view/src/create/walk_address.rs
index bea84e60..5b4ee253 100644
--- c/crates/refugium-view/src/create/walk_address.rs
+++ w/crates/refugium-view/src/create/walk_address.rs
@@ -64,6 +64,7 @@ pub struct WalkAddressDone {
     /// The address, or the line to show in its place; `None` when a reply ended the job.
     result: Option<Result<String, String>>,
     k: usize,
+    e: u64,
     generation: u64,
     digest: String,
 }
@@ -97,6 +98,7 @@ pub fn run_walk_address(
         end,
         result,
         k,
+        e,
         generation,
         digest,
     }
@@ -247,6 +249,7 @@ impl CreateModel {
             end,
             result,
             k,
+            e,
             generation,
             digest,
         } = done;
@@ -257,17 +260,13 @@ impl CreateModel {
         if self.minted.as_ref().is_none_or(|m| m.view.digest != digest) {
             return;
         }
+        let Some(w) = self.walk_mut() else { return };
+        if w.input().refuges.get(k).is_none_or(|r| r.epoch != e) {
+            return;
+        }
         match result {
-            Some(Ok(address)) => {
-                if let Some(w) = self.walk_mut() {
-                    w.set_first_address(k, &address);
-                }
-            }
-            Some(Err(line)) => {
-                if let Some(w) = self.walk_mut() {
-                    w.set_address_line(k, &line);
-                }
-            }
+            Some(Ok(address)) => w.set_first_address(k, &address),
+            Some(Err(line)) => w.set_address_line(k, &line),
             None => {}
         }
     }
diff --git c/crates/refugium-view/src/saveload/model.rs w/crates/refugium-view/src/saveload/model.rs
index 224fe6a4..71e05d5e 100644
--- c/crates/refugium-view/src/saveload/model.rs
+++ w/crates/refugium-view/src/saveload/model.rs
@@ -320,7 +320,15 @@ impl SaveDialog {
 
     /// T26 on Signet, else T27, while "Password" is weak (SL-13, SL-E26); it blocks nothing.
     pub fn weak_warning(&self, network: mr_codec::api::Network) -> Option<&'static str> {
-        weak_password(&self.password).then_some(if network == mr_codec::api::Network::Signet {
+        Self::weak_warning_for(&self.password, network)
+    }
+
+    /// Evaluate an edit in place so the GUI need not copy it into a second dialog.
+    pub fn weak_warning_for(
+        password: &str,
+        network: mr_codec::api::Network,
+    ) -> Option<&'static str> {
+        weak_password(password).then_some(if network == mr_codec::api::Network::Signet {
             T26
         } else {
             T27
diff --git c/crates/refugium-view/tests/create_6_9.rs w/crates/refugium-view/tests/create_6_9.rs
index 74dc9512..146021f9 100644
--- c/crates/refugium-view/tests/create_6_9.rs
+++ w/crates/refugium-view/tests/create_6_9.rs
@@ -674,7 +674,12 @@ fn rv_epoch_change_reapplies_limit() {
     wcount(&mut w, 'A', 0);
     wcount(&mut w, 'B', 0);
     assert_eq!(w.receive_limit(0), None);
+    w.set_epoch(0, 0);
+    assert_eq!(w.input().refuges[0].first_address, "tb1qsavings0");
     w.set_epoch(0, 1);
+    assert!(w.input().refuges[0].first_address.is_empty());
+    assert_eq!(w.seed_buttons(SeedScreen::Addr('A', 0)), ["Skip", "Back"]);
+    assert!(w.answer_addr('A', 0, true).is_none());
     assert_eq!(
         w.receive_limit(0),
         Some(1),
@@ -687,7 +692,12 @@ fn rv_epoch_change_reapplies_limit() {
         "Savings moved to new addresses (a new lock period). Register its new spending rules on your devices and match its new first address; until then only its new first address is shown."
     );
     assert!(!w.is_counted('A', 0), "counts are keyed by epoch");
-    // Counted again at e+1: the limit lifts.
+    // Counted again against the new address at e+1: the limit lifts.
+    w.set_first_address(0, "tb1qsavings1");
+    assert!(
+        w.seed_text(SeedScreen::Addr('A', 0))
+            .ends_with("tb1qsavings1")
+    );
     wcount(&mut w, 'A', 0);
     wcount(&mut w, 'B', 0);
     assert_eq!(w.receive_limit(0), None);
diff --git c/crates/refugium-view/tests/save_file.rs w/crates/refugium-view/tests/save_file.rs
index bb9d328d..c323c991 100644
--- c/crates/refugium-view/tests/save_file.rs
+++ w/crates/refugium-view/tests/save_file.rs
@@ -3640,12 +3640,26 @@ fn slp7_weak_rule() {
     let mut d = SaveDialog::new(&svc);
     d.set_password("correcthorse");
     assert_eq!(d.weak_warning(Network::Signet), Some(texts::T26));
+    assert_eq!(
+        SaveDialog::weak_warning_for("correcthorse", Network::Signet),
+        Some(texts::T26)
+    );
     for n in [Network::Main, Network::Testnet, Network::Regtest] {
         assert_eq!(d.weak_warning(n), Some(texts::T27), "{n:?}");
+        assert_eq!(
+            SaveDialog::weak_warning_for("correcthorse", n),
+            Some(texts::T27),
+            "{n:?}"
+        );
     }
     d.set_password("horsestaple9");
     for n in Network::ALL {
         assert_eq!(d.weak_warning(n), None, "{n:?}");
+        assert_eq!(
+            SaveDialog::weak_warning_for("horsestaple9", n),
+            None,
+            "{n:?}"
+        );
     }
 }
 
diff --git c/crates/refugium-view/tests/screens_plan.rs w/crates/refugium-view/tests/screens_plan.rs
index b32e1e95..a3156330 100644
--- c/crates/refugium-view/tests/screens_plan.rs
+++ w/crates/refugium-view/tests/screens_plan.rs
@@ -2346,6 +2346,36 @@ fn scpp_recheck_reruns_receive() {
     assert!(b.refresh_gate(&m, &node).enabled);
 }
 
+/// rw143-s1-m1: the Balance read itself can already rule out Receive, even with amounts.
+#[test]
+fn scpp_recheck_drops_receive_when_balance_rules_it_out() {
+    for d in [
+        FirstEpoch::Epoch(1),
+        FirstEpoch::None,
+        FirstEpoch::Refused("mr: no".into()),
+    ] {
+        let (mut b, m, mut node, sc, _) = address_ready();
+        let wallet = b.chain_wallet(&m, &node);
+        assert_eq!(wallet, Some((0, 0)));
+        b.set_chain(wallet);
+        script_read_a(&sc);
+        let api = Constructed::none().first(d);
+        b.read(&m, &mut node, &mut sc.clone(), &CLOCK, AT, &api)
+            .unwrap();
+        assert!(view(&b, &m, &node).sums.is_some());
+        assert!(!b.wallet_actions(&m, &node, 0, 0, "Origin").controls[0].enabled);
+        assert_eq!(b.chain_follow_up(&m, &node), None);
+        assert!(b.refresh_gate(&m, &node).enabled);
+
+        // Even if Origin becomes eligible again, a fresh Receive press is required.
+        script_read_a(&sc);
+        read(&mut b, &m, &mut node, &sc).unwrap();
+        assert!(b.wallet_actions(&m, &node, 0, 0, "Origin").controls[0].enabled);
+        assert_eq!(b.chain_follow_up(&m, &node), None);
+        assert!(receive_view(&b, &m, &node).address.is_none());
+    }
+}
+
 /// FOLLOWUP `receive-refusal-printed-command-fails`, the race through Recheck balance: an address
 /// shows for (0, 0); the press's Balance read ends with amounts and chains the Receive read, whose
 /// own tip has passed epoch 0's deadline (mr's first receivable epoch is 1 there). The chained read
diff --git c/crates/refugium-view/tests/w2_sitting.rs w/crates/refugium-view/tests/w2_sitting.rs
index f05fa5b4..c042a764 100644
--- c/crates/refugium-view/tests/w2_sitting.rs
+++ w/crates/refugium-view/tests/w2_sitting.rs
@@ -5450,6 +5450,98 @@ fn rv_import_takes_complete_receipt() {
     );
 }
 
+/// RF-G4u (BW 4.4, rw-4 RW-13 R13c): a later mr-sitting's result is refused without telling the
+/// holder to destroy the backups it checked.
+const RF_G4U: &str = "This result was written by a newer mr-sitting than this Refugium Wallet reads, so it is not taken. Keep every plate and paper of that sitting, and the result file. Update Refugium Wallet, then import the same result file.";
+
+/// The import refused `file` with `want` and took nothing.
+#[track_caller]
+fn refused_with(ex: &mut Ex, file: &serde_json::Value, want: &str) {
+    assert_eq!(ex.m.import_offline_result(file), Err(want.to_owned()));
+    assert!(ex.m.minted().is_none());
+    assert!(ex.m.import_banner().is_none());
+    assert!(ex.m.offline_result_check().is_none());
+}
+
+/// RW-13 R13b/R13c: an intact result with an item state not in 4.4's list gets RF-G4u.
+#[test]
+fn rv_import_unknown_state_keeps_backups() {
+    let (mut ex, _d, a, h) = b_rig();
+    let mut file = v2_result(&a, &h);
+    file["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
+    refused_with(&mut ex, &file, RF_G4U);
+}
+
+/// RW-13 R13b: an intact result whose receipt format is a later `refugium-sitting-receipt-`
+/// version gets RF-G4u.
+#[test]
+fn rv_import_later_receipt_format_keeps_backups() {
+    let (mut ex, _d, a, h) = b_rig();
+    for format in [
+        "refugium-sitting-receipt-2",
+        "refugium-sitting-receipt-10",
+        "refugium-sitting-receipt-",
+    ] {
+        let mut file = v2_result(&a, &h);
+        file["receipt"]["format"] = serde_json::json!(format);
+        refused_with(&mut ex, &file, RF_G4U);
+    }
+}
+
+/// RW-13 R13a: the integrity block runs first, so an altered result keeps RF-G4 whatever state
+/// or later format it also carries.
+#[test]
+fn rv_import_unknown_state_after_integrity() {
+    let (mut ex, _d, a, h) = b_rig();
+    let good = v2_result(&a, &h);
+    let mut state = flip_digit(&good, "core_sha256");
+    state["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
+    refused_with(&mut ex, &state, RF_G4);
+    let mut format = flip_digit(&good, "core_sha256");
+    format["receipt"]["format"] = serde_json::json!("refugium-sitting-receipt-2");
+    refused_with(&mut ex, &format, RF_G4);
+}
+
+/// RW-13 R13a: RF-G5 stays first: a skip on main with an unknown state gets RF-G5.
+#[test]
+fn rv_import_unknown_state_skip_on_main_rf_g5() {
+    let (mut ex, _d, a, h) = b_rig();
+    let mut file = v2_result(&a, &h);
+    file["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
+    file["receipt"]["network"] = serde_json::json!("main");
+    file["receipt"]["test_network_skip"] = serde_json::json!(true);
+    refused_with(&mut ex, &file, RF_G5);
+}
+
+/// RW-13: a missing or non-text item state is no later mr-sitting's state: RF-G4.
+#[test]
+fn rv_import_non_text_state_rf_g4() {
+    let (mut ex, _d, a, h) = b_rig();
+    for state in [serde_json::json!(7), serde_json::Value::Null] {
+        let mut file = v2_result(&a, &h);
+        file["receipt"]["items"][0]["state"] = state;
+        refused_with(&mut ex, &file, RF_G4);
+    }
+}
+
+/// RW-13 R13b: every other receipt format keeps RF-G4, an unknown state beside it included.
+#[test]
+fn rv_import_other_receipt_format_rf_g4() {
+    let (mut ex, _d, a, h) = b_rig();
+    for format in [
+        serde_json::json!("refugium-sitting-receipt"),
+        serde_json::json!("other-receipt-2"),
+        serde_json::json!(2),
+        serde_json::Value::Null,
+    ] {
+        let mut file = v2_result(&a, &h);
+        file["receipt"]["format"] = format.clone();
+        refused_with(&mut ex, &file, RF_G4);
+        file["receipt"]["items"][0]["state"] = serde_json::json!("new-receipt-state");
+        refused_with(&mut ex, &file, RF_G4);
+    }
+}
+
 /// R21 (RF-G5): a skip on main is refused with RF-G5, not RF-G4.
 #[test]
 fn rv_import_skipped_on_main_refused() {
@@ -6275,6 +6367,8 @@ fn rw2_receive_limit_of_the_imported_card() {
             .is_none()
     );
     let letters = m.walk().unwrap().input().refuges[0].seat_letters.clone();
+    // Stand in for the completed OP-ADDR read before matching any device.
+    m.walk_mut().unwrap().set_first_address(0, "tb1qexample");
     for l in letters {
         let w = m.walk_mut().unwrap();
         let _ = w.answer_fp(l, true);
diff --git c/crates/refugium-view/tests/walk_address_job.rs w/crates/refugium-view/tests/walk_address_job.rs
index 85affbb9..3803dce5 100644
--- c/crates/refugium-view/tests/walk_address_job.rs
+++ w/crates/refugium-view/tests/walk_address_job.rs
@@ -123,6 +123,38 @@ fn rw2_gap2a_job_shows_the_address_only_when_core_agrees() {
     assert!(shown.ends_with(MR_ADDRESS), "{shown}");
 }
 
+#[test]
+fn walk_address_refusal_expires_with_its_epoch() {
+    let mut m = model(true);
+    let (node, _sc) = connected(324_700);
+    m.walk_mut().unwrap().set_address_line(0, "refused");
+    m.walk_mut().unwrap().set_epoch(0, 0);
+    assert!(!m.walk_address_due(0, &node));
+    m.walk_mut().unwrap().set_epoch(0, 1);
+    assert!(m.walk_address_due(0, &node));
+}
+
+/// A reply for the previous member cannot supply a new member's address or prevent its read.
+#[test]
+fn walk_address_result_belongs_to_its_requested_epoch() {
+    for address in [MR_ADDRESS, "tb1qcorederivation"] {
+        let mut m = model(true);
+        let (mut node, sc) = connected(324_700);
+        sc.reply(
+            Method::GetBlockchainInfo,
+            tip_reply(324_700, u64::from(support::TIP_TIME)),
+        );
+        sc.reply(Method::DeriveAddresses, serde_json::json!([address]));
+        let call = m.begin_walk_address(&mut node, 0).unwrap();
+        let mut core = sc.clone();
+        let done =
+            big(|| run_walk_address(call, &mut core, &CLOCK, &Api { first: 0 }, &RestoreRealApi));
+        m.walk_mut().unwrap().set_epoch(0, 1);
+        m.finish_walk_address(&mut node, done);
+        assert!(m.walk_address_due(0, &node));
+    }
+}
+
 /// Gap 2a: the wallet's first deadline is too close (mr's first receivable epoch is later than
 /// the walk's): the page shows `FIRST_ADDRESS_TOO_CLOSE` with the tip, never an address (the old
 /// `c69_register_epoch_refused_at_mint_tip`).
diff --git c/design/IMPLEMENTATION_PLAN_mr_gui_v1.md w/design/IMPLEMENTATION_PLAN_mr_gui_v1.md
index b21f3dc6..068badb0 100644
--- c/design/IMPLEMENTATION_PLAN_mr_gui_v1.md
+++ w/design/IMPLEMENTATION_PLAN_mr_gui_v1.md
@@ -4447,8 +4447,8 @@ binds; **Superseded**: draft 24 removed or replaced what it ruled).
   - **7q** (r11 restore N1); stands: row E24 for a Check: this Check's "Set id" and
     "Card digest" lines are not shown (step 5 shows its state and results from before
     this Check was pressed, as draft 24's E24 says).
-  - **7r** (none; found writing this plan); stands: the seed rule's word list: the
-    BIP-39 English list, case-insensitive, words split on whitespace.
+  - **7r** uses the case-insensitive BIP-39 English word list. See
+    architect-secmn-stops-rw-1206 E6 and §4.6.1 for word boundaries and list numbers.
   - **7s** (r4 send M-4); stands: Pay to: spaces and line breaks removed at both ends
     before `validateaddress`.
 - **Rulings on plan review r1 (Brian 2026-10-19).**
```
