# Fold of Opus review r1 into FIX xr send stale review (rw-7)

Branch `fix/xr-send-stale-review`, fold commit e8e4f98bb2e79a13bb29c10d920f59332f873b86 (on 12bc955c; main not merged). Logs: /scratch/cache/fold-xr-send-stale-review-r1/ (all2.log = full gate, st.log = self-test).

## Items (place in `design/FIX_xr_send_stale_review.md` unless stated)
1. I-1: block `fix-D-send`, the guarded view arm binds `failed`, `v.result = [COINS_GONE_TEXT]` then `v.result.extend(failed.iter().cloned())`; the hunk headers of the D block recounted. Section 2 gets the order sentence (COINS_GONE first, then failed lines; coordinator ruling) and table row 14.
   cmp: blocks applied to the base give `send/mod.rs` that is byte-equal: `cmp mod.rs.blocks /scratch/cache/review-fix-xr-send-stale-review/mod.rs.myfix` printed nothing (exit 0).
2. Rows: block `fix-R-rows` adds helper `read_fewer_spent` and the five `stop_1_` rows as run (prefix rename only: `stop_1_swap_same_count_hidden`, `stop_1_saved_lines_hidden_fewer`, `stop_1_gone_then_failed_read_then_good`, `stop_1_second_build_after_gone_shows_new_review`, `stop_1_rebuild_fail_after_gone_shows_reason`). One edit beyond the rename: rustfmt wrapped one `assert!` in `stop_1_gone_then_failed_read_then_good` (the gate's fmt job failed on it in the first run). The rebuild row asserts "any line contains `more than 2 hours old`" as run (the review's prose said `[COINS_GONE, <R14 text>]`; the row as run was kept) and keeps its `eprintln!`. Sections 1, 4 intro, 7, 8 re-made (13 becomes 18 rows; fourteen rows and four helpers in the R block).
3. Gate `scripts/xr-send-stale-review-fix-gate.sh`: PVIEW sed takes the `} if self.coins_gone(...) => {` pattern (FIX section 7 too); PSWAP added (a four-line sed replacing the membership test with the From member's count against `spent.len()`); all expected lines and `row_fails` lists re-measured; new constants for the five rows.
4. M-4: `self-test` exits 0 exactly when the one FAIL line (`PVIEW (broken row): stop_1_refresh_from_member_gone_drops_review should fail`) is printed and the failure count is 1; `bad()` also writes `fail-lines.txt`. Shown by a trial: with the old count string it printed 2 failures and exited 1. Gate header and FIX section 9 say so. (First wording "designed" tripped `code-docs-check` ("design" in a script); reworded "expected".)
5. M-2: block `fix-T-doc` and the GONE row's doc take the review's text. N-1: F1 says "a Balance read that ended after the Build".
6. M-3: FOLLOWUPS block F3 in section 10: entry `xr-send-stale-review-r1-m3` (deferred-minor; Owning phase "xr-2026-11-11 rw minors batch", the repo file's wording; Source the review's M-3). Section 8 also lists the cell as "none".

## Measured lines (gate, 18 rows)
- RED-1 (blocks R+T, no D): `18 tests run: 8 passed, 10 failed`; new failures: swap (`swap: no Review`), saved_lines_hidden_fewer (`no Saved lines`), gone_then_failed_read_then_good (`fewer again: no PSBT`), rebuild_fail_after_gone (`rebuild failed: no Review`); `stop_1_second_build_after_gone_shows_new_review` passes on the base (guard).
- Proof: `18 tests run: 18 passed`.
- PVIEW `9 passed, 9 failed` (the six plus rebuild_fail, saved_lines_fewer, swap); PPSBT `12 passed, 6 failed` (fewer_outputs_drops, gone_drops, other_member_left, swap, gone_then_failed, rebuild_fail); PREAD `16 passed, 2 failed` (build_after_older_read, second_build_after_gone); PANY `11 passed, 7 failed` (the six plus gone_then_failed); PUNCONF `17 passed, 1 failed`; PSWAP `17 passed, 1 failed` (swap_same_count_hidden only); PNOTEXT `14 passed, 4 failed` (the three plus saved_lines_fewer).
- self-test PVIEW (broken row): `18 tests run: 10 passed, 8 failed`.

## Gate results
- `FIX=design/FIX_xr_send_stale_review.md nix develop .# -c bash scripts/xr-send-stale-review-fix-gate.sh all` -> `RESULT: 0 failure(s)`, exit 0 (81 ok lines; CI jobs fmt, nextest `1068 tests run: 1068 passed`, nextest-sitting `334 tests run: 334 passed`, doc, clippy, clippy-sitting, clippy-windows, regtest checks, codec-check, sitting-feature-check, unwrap-deny, run-decision-test, code-docs all ok).
- `self-test` -> `RESULT: 1 failure(s)`, exit 0, "the one expected FAIL line was printed".
- `nix develop .# -c bash ci/code-docs-check.sh` -> ok.

## Not run / STOP
- Not run: the windows nextest, xvfb and regtest jobs and the CI workflow on the head (the gate header lists them).
- No STOP. Notes for the coordinator: the FOLLOWUPS F3 "Tier" line is my wording in the entry form; the GONE row's doc keeps its sentence "Here no member has one" after the new text.

C / I / M / N: 0 / 0 / 0 / 0
