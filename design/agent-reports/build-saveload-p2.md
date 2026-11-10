**⚠ STOP-class open point: r2s2-m4 and r2s2-n1 not fixed (no test name in the plan); and workflow_dispatch CI run 42671202303 shows conclusion failure with only 3 of the jobs created (same-head pull_request run 42667886951 is fully green).**

# build-saveload-p2 report

Worktree /scratch/cache/build-saveload-p2, branch build/saveload-p2 (from origin/main 57f8425c). Draft PR 95.

## Step 0 (commit f8c8fc1)
`plan: re-own P1 whole-diff Minors to P2`: DISP r2s2-{m1,m3,m4,m5,n1} `apply P2` (they read `apply P1a|P1b|P1c`, not literally `P1x`); the five FOLLOWUPS entries "Owning phase: save/load v0 build, P2". Gate `static`: `ok FOLLOWUPS: 65 entries dispositioned, 9 closing lines`, `RESULT: 0 failure(s)` (the gate did not refuse P2 DISPs).

## RED (commit 5b1d2e4)
`red P2`: `ok RED P2-save_file: 3 rows run, all fail`; `ok RED P2-save_load_behaviour: 1 rows run, all fail`; `RESULT: 0 failure(s)`. Each fails on its assertion (the field shows SL-3's start, not the last path). No stubs were needed: the rows use the P1 public API only.

## GREEN
- New `crates/refugium-view/src/saveload/last.rs` (private module): `read` (Open dialog start), `write` (tmp, write, flush, rename via the P1 `write_tmp`/`finish_rename`, now `pub(super)`). `OpenDialog::new` uses it; `CreateJob::run` and `OpenJob::run` write it on the worker after Ok.
- Minors fixed: r2s2-m1 (slp1_tmp_symlink_refused pins `CreateError::TmpInTheWay`; the FOLLOWUPS text says `SaveError`, but `OpenFile::create` returns `CreateError`), r2s2-m3 (D-6 states "a `step` outside 1 to 6"; slp1_draft_schema_refusals gains step 7 and step 0), r2s2-m5 (bound 100 ms -> 500 ms, plan row text too), plan-r2-m2 (row text "home, XDG and APPDATA"), plan-r2-m5 (Names bullet: "every gui row that builds `SaveServices` builds them with a test ConfigEnv under CARGO_TARGET_TMPDIR"). All five FOLLOWUPS entries `closed (GREEN P2)`.
- Named plants (uncommitted, restored): m1 plant = `write_tmp` returns `TmpError::Write` for a non-regular `.tmp` -> slp1_tmp_symlink_refused FAILS ("the save went through the link, or refused with another error"). m3 plant = clamp the step to 1..=6 instead of refusing -> slp1_draft_schema_refusals FAILS (step 7 draft loaded).
- Earlier row changed (allowed): slp1_residual_writes_named expects `last-save-path` (path computed with `config_dir(ConfigOs::this(), &env)`, so it holds on every OS).
- SL-E9 P2 clause: SPEC_ui section 10.3 "This round" now says "exactly seven kinds of file" and lists `last-save-path` / `last-save-path.tmp` (and "the last save file's path" in the stores-nothing sentence). `spec-gates.sh`: all 5 passed after the edit. The MANUAL line has no verbatim text; the phase review reads it.

## GREEN gate and local CI (head 2b549e1)
`green-group P2` (nix develop): GREEN P2-save_file 3 pass; P2-save_load_behaviour 1 pass; change-behaviour 1, change-keyboard 1, change-round_screens 3, change-create_round_behaviour 3; checker --after P2; RESULT: 0 failure(s).
Local CI inside `nix develop .# -c` (CI's own wrapper): fmt, nextest --workspace --all-targets -j 8 (940 passed, 16 skipped), doc tests, clippy and clippy x86_64-pc-windows-gnu (-D warnings), ci/code-docs-check.sh, ci/run-decision-test.sh, scripts/check-unwrap-deny.sh: all rc 0. `scripts/spec-gates.sh`: all 5 passed. main has no `sitting` feature, so no second clippy run. origin/main did not move (57f8425c): no merge commit.
No mutation gate run (not in the brief).

## CI (head 2b549e17d8d84fed59c6330a679eb9992a48b590, draft PR 95)
- pull_request run 42667886951: **success**. run decision success; deny, codec check, unwrap deny success; linux (nextest, clippy, clippy windows-gnu, fmt) success; regtest (Core 31.1 and 26.0) success; real windows (Xvfb) success; windows (nextest, clippy; x86_64-pc-windows-gnu) skipped (draft PR, per ci.yml's `if`).
- workflow_dispatch run 42671202303 (`gh workflow run ci.yml --ref build/saveload-p2`): conclusion **failure**, but only three jobs were ever created: run decision success, regtest success, real windows (Xvfb) success. linux, windows, deny and policy jobs do not exist in that run; `--log-failed` prints nothing; the check suite has no failed check run and no annotation beyond the Node 20 deprecation notice. I could not find the cause (jobs not scheduled while the same-head pull_request run held the self-hosted runners is my guess, unverified). I did not rerun it. The same-head pull_request run covers every job and is green.

## Questions / judgement calls for the controller (nothing here was decided silently)
1. **r2s2-m4 and r2s2-n1 are NOT fixed; both remain `deferred-minor`, Owning phase P2.** Their DISP lines name no row and the plan names no test for them: m4 (T10 names the typed path, not `self.resolved`, in `OpenDialog::finish`, model.rs) needs a test whose name and home I would have to choose; n1 ("a row for mints_minted carried on load") needs a new row name. The code for n1 already carries it (`draft.rs` sets `m.mints_minted = self.mints_minted`; the FOLLOWUPS cites lines 324-327 as "not carried", which is about the draft, not the model). Question: name the test (or say "extend slp1_symlinked_file_texts / slp1_draft_load_drops_old_mint"), or re-own both to "end of save/load cycle".
2. SL-E9 P2 clause wording in SPEC_ui section 10.3 is mine (the erratum gives the content, the MANUAL line gives no verbatim text): "exactly seven kinds", one new clause for `last-save-path` / `last-save-path.tmp`, and "the last save file's path" added to the "stores nothing between sessions but" list. Phase review reads it.
3. `last-save-path` details the spec does not state, chosen minimally: the line is `<path>\n`; the reader accepts a missing line end and `\r\n`; an empty, unreadable or non-UTF-8 file, or a path that is no longer a regular file, falls back to SL-3's start; a path with a line end or non-UTF-8 is not kept; a failed write is silent and never fails the save or open (no text exists for it); the app-data folder is created (`create_dir_all`, as the scan record does) when the first save went elsewhere; the Open path stored is the resolved one (a symlink is resolved), the first-save path is the typed one made absolute; the write runs on the worker thread after `Ok` (so also for an open that then ends in T14, whose file did open).
4. m1: the FOLLOWUPS text names `SaveError::TmpInTheWay`, the test's call returns `CreateError::TmpInTheWay`; I pinned the latter.
5. r2-m5 plan sentence says "every gui row that builds `SaveServices`" because `sl1_open_button` deliberately uses the app's own services (it never opens a dialog).

Counts: Critical 0, Important 1 (dispatch CI run red, cause unknown), Minor 0 (open questions: 1 STOP-class item, 4 judgement notes).
