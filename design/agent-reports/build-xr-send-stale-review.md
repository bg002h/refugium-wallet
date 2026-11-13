# Build report: FIX xr send stale review (rw-7)

Branch `fix/xr-send-stale-review`; merge of origin/main (b45fdf86) 367d54d; RED a24df88; GREEN 67af850; sha fill-in 5077708 (this report's commit is the head).

## Gate stages (after the merge, BASE = the merge commit)
- Blocks `fix-D-send`, `fix-R-rows`, `fix-T-doc` all applied; no conflict, no STOP on a block.
- Gate `all`: `RESULT: 0 failure(s)`; red and proof stages, seven plants each caught (PVIEW 9 passed/9 failed, PPSBT 12/6, PREAD 16/2, PANY 11/7, PUNCONF 17/1, PSWAP 17/1, PNOTEXT 14/4).

## RED (a24df88, blocks fix-R-rows and fix-T-doc)
`Summary [ 1.856s] 18 tests run: 8 passed, 10 failed, 34 skipped`. Failing: stop_1_refresh_other_member_left_drops_review, stop_1_refresh_fewer_outputs_returns_shows_review, stop_1_gone_then_failed_read_then_good, stop_1_refresh_fewer_outputs_drops_review, stop_1_refresh_from_member_returns_shows_review, stop_1_rebuild_fail_after_gone_shows_reason, stop_1_refresh_from_member_gone_hides_saved_lines, stop_1_saved_lines_hidden_fewer, stop_1_refresh_from_member_gone_drops_review, stop_1_swap_same_count_hidden. Gate line: `RED-1 stop_1_ family: fails (18 tests run: 8 passed, 10 failed ...)`.

## GREEN (67af850)
Block fix-D-send, spec delta S1, section 10 FOLLOWUPS edits. Gate line: `GREEN RED-1 stop_1_ family: 18 tests run: 18 passed`.

## Full local CI on the final code head (logs in /scratch/cache/build-xr-send-stale-review/)
All rc=0: fmt; nextest workspace (1075 passed, 13 slow, one row 507 s under load: s4_refuges_gate_order, passed); nextest mr-gui sitting (341 passed); doc tests; clippy workspace; clippy sitting; clippy windows-gnu target; deny self-test; codec-check and self-test; sitting-feature-check and self-test; check-unwrap-deny and its plant-target test; ci/run-decision-test.sh; ci/code-docs-check.sh; xvfb-tests.sh; w38-xvfb-diag.sh; regtest.sh on Core 31.1 and 26.0; regtest clippy; no-test-regtest-in-release-graph check and Cargo.toml grep.
Not run: the windows job (native MinGW nextest and doc tests; the clippy for that target did run), the G-13 workflow (CI on the PR head). No mutation gate run.

## Decisions to confirm (not STOPs; each followed the FIX text literally)
1. F3 ("appended after F2's entry"): placed immediately after the F2 entry's block (before `xr-create-fields-wd-m1`), not at the end of the file.
2. F2's `<sha>` is the GREEN commit's own sha, unknowable inside it: GREEN carries `<sha>`; the next commit (5077708) fills in `67af850`.

## STOPs
None.

0 Critical, 0 Important, 0 Minor.
