**⚠ Red CI job on the PR-event run 42619821949: `linux (nextest, ...)` failed on `mr-gui::save_load_behaviour slp1_gui_save_off_ui_thread` (timing assert, 116.6 ms vs the 100 ms limit; looks like a CI-load flake, details below). The workflow_dispatch run 42619831472 on the same head is green on all six jobs. Also: one mutation survivor (not hardened, as briefed): crates/mr-gui/src/create_round.rs:604:32 replace `&&` with `||` in `start_due_path_call`; and one gate deviation to confirm: `plan-saveload-gate.sh green` cannot end at 0 failures on a P1-only tree (29 failures, all P2-P7 by design).**

# Fold saveload whole-diff r1 (F1-F9, with the r1b addendum)

Worktree /scratch/cache/build-saveload-p1, branch build/saveload-p1 (rw#86 DRAFT, not undrafted, not merged). Base a65f698 (architect r1b). Head **4c7deb00c42f280bbc0ad81dd1fd648749bb4373** (pushed, `origin/build/saveload-p1` equals it). Two commits, none amended:
- 631e74f `RED wd-r1: ...` (rows, spec SL-E20, plan and coverage bookkeeping)
- 4c7deb0 `GREEN wd-r1: ...` (file.rs, model.rs, mr-gui create_round.rs and save_load.rs, plan-saveload-gate.sh)


## Earlier STOP and its resolution
First pass stopped: 7 of the architect's 40 F6 plants survived `slp1_draft_inputs_survive` (draft.rs 145, 154, 202, 214, 215, 279, 285). The architect's r1b addendum adds a block to the `bmo_every_field` fixture. I applied it exactly. Result with the runner retargeted to the worktree (log /scratch/cache/wdr1/plants-r1b-wt.log): **40 of 40 plants fail the row (`0 passed, 1 failed`, 40 lines); the unplanted test passes** (P1b: 35 pass in green-view.log). Placement: the SL-E20 lines are at the end of the Writing paragraph (after head L128) and The lock paragraph (after head L140), no blank line before, as the coordinator ruled.

## RED seen (on a65f698 behaviour, before GREEN)
- view rows (`cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file <rows>`, /scratch/cache/wdr1/red-view.log): `slp1_tmp_left_over_replaced` (`left: 4194336 right: 10`), `slp1_tmp_symlink_refused` (`the save went through the link`), `slp1_tmp_in_the_way_t17_names_it`, `slp1_symlinked_file_one_lock` (`second window on the target opened: true; link still a link: false; target got the save: false`), `slp1_symlinked_file_texts` (`Autosave is on: work.dat.` vs `real.dat.`).
- Guards that pass unplanted by the architect's design, shown RED under a plant: `slp1_create_rechecks_before_rename` (file.rs:384 `return Err(CreateError::Exists)` -> `let _ = 0;` fails, plant-recheck.log), `slp1_texts_match_spec` (T6 with a final period fails, plant-texts.log).
- mr-gui row (nix develop, /scratch/cache/wdr1/red-gui.log): `slp1_gui_reopen_runs_calls` FAILED at save_load_behaviour.rs:737, `after reopen the path line is: "The path for each seat's key shows once your node is synced (Node: Synced)."`.
GREEN: all of the above pass (green-view.log, green-gui.log).

## Gate on the final head (captured once: /scratch/cache/wdr1/gate-green.txt)
`nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md OUT=/scratch/cache/wdr1/gate-green bash scripts/plan-saveload-gate.sh green`:
- ok FILTER P1a 33/33, P1b 35/35, P1c 11/11, P1d 1/1; ok GREEN P1a-P1d and `checker --after P1a..P1d`; spec gate 0 failures.
- ok ci: fmt, nextest (934 tests run: 934 passed, 16 skipped), doc, clippy, clippy-windows, deny-self-test, codec-check, codec-check-self-test, unwrap-deny, run-decision-test, code-docs-check.
- **RESULT: 29 failure(s)**, all of them P2-P7 on a P1-only tree: FILTER P2-P7 "lists 0 of N", GREEN P2-P7, `checker --after P4..P7`, GONE SL-E14, CRATE zxcvbn. The brief's "green must end RESULT: 0 failure(s)" cannot hold until P2-P7 are built; I followed the architect's F9 gate (static 0 failures, P1a-P1d ok, full CI list) and say so here. Please confirm.

## Mutation gate (base a65f698e06639f725acbe62a96dc6468e2825509, MUTATION_GATE_JOBS=2; /scratch/cache/mutation-gate/saveload-wd-r1; log /scratch/cache/wdr1/mut.txt)
17 mutants: pass 1 12 caught, 4 unviable, 1 missed; pass 2 (whole workspace) the one still MISSED. Gate line: `caught 16, MISSED 1, timeout 0, unviable 0`. SIGKILL grep of the log: 0. Survivor (not hardened):
- crates/mr-gui/src/create_round.rs:604:32 replace `&&` with `||` in `start_due_path_call` (`ctl.paths_running == 0 && ctl.node.with_ref(...path_call_due...)`).

## CI
Run 42619831472 (workflow_dispatch, head 4c7deb0): **all six jobs success**: run decision; linux (nextest, clippy, clippy windows-gnu, fmt); real windows (Xvfb); deny, codec check, unwrap deny; regtest (Core 31.1 and 26.0); windows (nextest, clippy; x86_64-pc-windows-gnu).

Run 42619821949 (pull_request event, same head 4c7deb0, started by the push): **failure**. Jobs: run decision success; real windows (Xvfb) success; regtest success; deny, codec check, unwrap deny success; windows (nextest, clippy) skipped; **linux (nextest, clippy, clippy windows-gnu, fmt) failure**: 934 tests run, 933 passed, 1 failed: `mr-gui::save_load_behaviour slp1_gui_save_off_ui_thread` at save_load_behaviour.rs:585, `the field waited 116.622149ms on the save` (limit 100 ms). Reading, not verified by a rerun: that test and its 100 ms limit are not in the fold diff (the fold touched only `slp1_gui_reopen_runs_calls` in that file), it passed in my local gate (934 passed) and in the dispatched run, and the failure came while the runner was executing several slow mr-gui tests. I did not rerun the job; the coordinator may want `gh run rerun 42619821949 --failed` to confirm the flake, and a FOLLOWUPS line for the 100 ms wall-clock limit.

## Decisions to confirm (not blocking)
- FOLLOWUPS slug for the architect's Minor (save_file.rs:1463 no-op `set_refuge_classic`): I chose `saveload-whole-diff-r1b-m1` (convention `saveload-<review>-<id>`), `deferred-minor`, with a `DISP saveload-whole-diff-r1b-m1 park after v0 (...)` line in the plan (the plan's DISP/CLOSE rule needs one). Not folded.
- `plan-saveload-gate.sh` line 62 (F8): the CLOSE check now reads only `owed-to-build` entries.
- Mutation-gate run logged by the script to coordinator `reports/mutation-gate-runs.tsv` (left uncommitted there; that tree has other uncommitted changes that are not mine).

Counts: 0 STOP open (1 resolved); 0 C / 0 I found by me (the red CI job is reported above); 1 mutation survivor (listed, not hardened); gate RESULT 29 failure(s), all P2-P7 by design; CI: dispatched run 6 of 6 jobs green, PR-event run 1 job red (`slp1_gui_save_off_ui_thread` 116.6 ms vs 100 ms, suspected flake); 2 commits pushed, 0 amended.
