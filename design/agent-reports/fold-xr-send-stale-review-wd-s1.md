# Fold report: whole-diff s1 into rw#112 (FIX xr send stale review)

Base head 47b7e92f. Commits: RED 0068cb0, GREEN c717570, filings 207958b, this report last.

## I-1 text (Brian's wording of 2026-11-12, word for word from the brief)
Places changed (all five hits of the old sentence; grep over the whole tree, target/ and .git excluded, found no other, none in scripts/, crates/mr-gui or snapshots):
1. `crates/refugium-view/tests/send_support/mod.rs` (COINS_GONE) - RED commit.
2. `crates/refugium-view/src/send/texts.rs` (COINS_GONE_TEXT).
3. `design/SPEC_ui_refugium_wallet.md` (S1's quoted sentence, ~L6129). The spec names no ruler, so no attribution added there.
4. `design/FIX_xr_send_stale_review.md`: section 2 line 50, section 3 quote line 70, the two diff blocks (lines 404, 794). Line 50 also records that the wording is Brian's of 2026-11-12 (whole-diff s1 I-1).
Rust string continuations were kept; the FIX blocks keep their line counts (hunk headers unchanged).
`grep -rn "Build a new one\." crates design/SPEC_ui_refugium_wallet.md`: nothing.

## Results
- RED: `Summary [0.634s] 13/18 tests run: 11 passed, 2 failed, 34 skipped` (fail-fast; stop_1_refresh_from_member_gone_drops_review and stop_1_refresh_fewer_outputs_drops_review failed).
- GREEN, same command (with --no-fail-fast): `Summary [0.792s] 18 tests run: 18 passed, 34 skipped`.
- `FIX=design/FIX_xr_send_stale_review.md BASE=367d54d scripts/xr-send-stale-review-fix-gate.sh all`: `RESULT: 0 failure(s)`; RED stage 8 passed/10 failed and the seven plants' counts are unchanged (PVIEW 9/9, PPSBT 12/6, PREAD 16/2, PANY 11/7, PUNCONF 17/1, PSWAP 17/1, PNOTEXT 14/4); no count in the document needed updating.
- `self-test`: `RESULT: 1 failure(s)` then `self-test: the one expected FAIL line was printed`.
- Gate's CI stage on the proof tree (BASE plus the document's blocks, not the head checkout): `1075 tests run: 1075 passed (4 slow), 16 skipped` (workspace nextest) and `341 tests run: 341 passed` (mr-gui sitting); doc tests, clippy (workspace, sitting, windows-gnu, regtest) and the other listed CI steps all ok.
- At the head: `cargo fmt --all --check` rc=0; `cargo clippy --locked --workspace --all-targets -- -D warnings` and the `-p mr-gui --features sitting` form both finished clean. I did not run a separate workspace nextest on the head checkout; the gate's run is on the proof tree, whose code equals the head's production code by construction.
- `git diff 47b7e92f..HEAD --stat` (before this report): 5 files changed, 21 insertions, 7 deletions.

## Filings
`design/FOLLOWUPS.md`, deferred-minor, before `xr-create-fields-wd-m1`: `xr-send-stale-review-wd-s1-m1` (M-1) and `xr-send-stale-review-wd-s1-n1` (N-1); owning phase "xr-2026-11-11 rw minors batch" as r1-m3 has it.

## STOPs
None. No change under `crates/*/src` beyond the one constant.

0 Critical, 0 Important, 0 Minor.
