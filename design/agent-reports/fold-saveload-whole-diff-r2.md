# Fold: save/load whole-diff r2 s2 I-1 (Sonnet, effort high)

Worktree /scratch/cache/build-saveload-p1, branch build/saveload-p1 (rw#86 DRAFT), base d35a2ce, final head
f2d8a6db750e43f95f448f7259a6b70aa1894b64. No STOP. `fix-all.diff` applied exactly (split by file: tests, plan and
TSV in the RED commit, model.rs in the GREEN commit). Nothing undrafted or merged.

## Commits (each pushed with `git push origin HEAD:build/saveload-p1`, never amended)
- 05f16ea `RED wd-r2:` tests slp1_open_first_create_item and slp1_open_saves_to_opened_item, plan index/FILTER/Expected rows, coverage TSV line 50.
- 8e35cd4 `GREEN wd-r2:` model.rs (`SaveSession::install` takes the item id; `OpenDialog::finish` passes the opened item's id).
- f2d8a6d `followups: wd-r2 Minors/Nits` 8 FOLLOWUPS entries and 8 plan DISP lines.

## RED runs (in the RED commit message; logs in /scratch/cache/fold-wd-r2/)
- slp1_open_saves_to_opened_item at head, unplanted: FAIL at save_file.rs:2501:5 (saved_at 1000 vs 5); 0 passed, 1 failed.
- slp1_open_first_create_item under M4 (`.find(|_| true)` in install), reverted: FAIL at save_file.rs:2444:5; 0 passed, 1 failed.
- slp1_open_first_create_item under M5 (`if false {` in finish), reverted: FAIL at save_file.rs:2429:5; 0 passed, 1 failed.
- GREEN: `cargo nextest run --locked --no-fail-fast -p refugium-view`: 588 tests run: 588 passed (1 slow), 1 skipped.

## Minors/Nits filed (FOLLOWUPS `saveload-whole-diff-<slug>`, all deferred-minor; DISP in the plan)
| slug | source | owning phase / DISP |
|---|---|---|
| r2s1-n1 | r2-s1 N-1 hard links, two locks | after P1 / park after v0 |
| r2s2-m1 | M-1 slp1_tmp_symlink_refused pins only is_err | P1a / apply P1a |
| r2s2-m2 | M-2 F5 save-merge append untested | P3 / apply P3 |
| r2s2-m3 | M-3 D2 draft step range | P1b / apply P1b |
| r2s2-m4 | M-4 T10 names resolved path in a race | P1b / apply P1b |
| r2s2-m5 | M-5 100 ms flake bound | P1c / apply P1c |
| r2s2-n1 | N-1 D4 mints_minted not carried | P1b / apply P1b |
| r2s2-n2 | N-2 gh rerun line lacks -R | after P1 / park after v0 |

Judgement note for the controller: the brief said "owning phase per the existing convention". I took the phase of
the row or code each item concerns (apply Pn), and `park after v0` (as r1b-m1 did) for the two items with nothing to
build in P1 (hard links outside SL-E20; a wording in a report). M-2 is P3 because the report says it is unreachable
in P1 after the fix. The plan checker requires `apply <group> ...`, so the DISP text starts with the group. Change
the phases if you rule otherwise.

## Gate on the final head f2d8a6d (each run once, to a file in /scratch/cache/fold-wd-r2/)
- `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static` (gate-static.log): RESULT 0 failure(s) (65 entries dispositioned).
- green-group P1a, P1b, P1d, and P1c under `nix develop .# -c`: each RESULT 0 failure(s).
- `cargo fmt --check`: rc 0. `cargo clippy --locked --workspace --all-targets -- -D warnings`: rc 0.
- `nix develop .# -c cargo nextest run --workspace --locked --no-fail-fast`: 936 tests run: 936 passed (4 slow), 16 skipped.
- `bash ci/code-docs-check.sh`: ok (252 code files, 530 docs files, 26 listed as code).
- Not run: the full `green` (P2-P7 unbuilt, as the brief says).

## Mutation gate (vs d35a2ceaa8e83e0f30a1f9989f065b28b0c43909, default jobs)
`MUTATION_GATE_OUT=/scratch/cache/mutation-gate/saveload-wd-r2`: 8 mutants, 8 caught, 0 MISSED, 0 timeout, 0 unviable; 8 min.
Survivors: none (missed list /scratch/cache/mutation-gate/saveload-wd-r2/mutants.out/missed.txt is empty). The script
also appended a row to the coordinator's `reports/mutation-gate-runs.tsv` (uncommitted there).

## CI (gh pr checks 86 --watch, PR head f2d8a6d, draft)
- real windows (Xvfb): pass 4m43s
- deny, codec check, unwrap deny: pass 15m34s
- linux (nextest, clippy, clippy windows-gnu, fmt): pass 17m29s
- regtest (Core 31.1 and 26.0): pass 4m49s
- windows (nextest, clippy; x86_64-pc-windows-gnu): skipping
- run decision: pass 8s
Run: https://github.com/bg002h/refugium-wallet/actions/runs/42630118469

0 Critical, 0 Important, 0 Minor, 0 Nit found by this fold (8 Minors/Nits filed from the reviews).
