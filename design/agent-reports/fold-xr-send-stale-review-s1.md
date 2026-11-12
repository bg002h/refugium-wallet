STOP-1 resolved by the coordinator's ruling (see "After the ruling"); no open STOP.

# fold-xr-send-stale-review-s1

Branch `fix/xr-send-stale-review`. Fold commit 96df79f75dd5afbc8b2fa9e5df5624f317c08162 (on a2f2c01c; main not merged). Logs: /scratch/cache/fold-xr-send-stale-review-s1/ (`all.log`, `selftest.log`, and the gate's output dirs).

## Items
1. Exact texts: applied (title, L3, L7 bullet, section 1 item and block table, section 2 "Spends" sentence, case rows 3-6 and new rows 8-9, "Why hidden", the new-line paragraph, section 3 S1 (the "P-1 (proposed)" note dropped; heading now `**S1 (L6122-6123, §12.3 Build).**`), section 4 prose, section 5 prose, section 8, section 10 F1/F2 with F3 deleted, section 11). Readings taken from the text, none changing wording the architect gave:
   - Row 4: `no text beside a Review` replaced by `COINS_GONE_TEXT in Build's result area` (the ruling says the line replaces it); row 5 cell gets the same phrase appended.
   - S1: "the two old lines" read as old line 1, and old line 2 cut at "writes."; the architect's lines follow, ending with the old `A Core reply to any of these calls is`.
   - Section 5 prose sentence reshaped around the architect's phrase (three helpers, nine rows, COINS_GONE in send_support/mod.rs).
   - New rows 3, 6, 8, 9 carry the row names without backticks, as the architect typed them.
2. D and R blocks: replaced; `cmp` of the extracted blocks against `new-fix-D-send.diff` and `new-fix-R-rows.diff` is identical. Counts by command: 3 read helpers, 9 rows in the R block.
3. Case table, section 6, RED table, coverage map: done. Section 6 unchanged (the architect names no change to it; T block unchanged). Section 7 now has one RED command on the family filter (RED-2 retired, since the architect fixed the filter `test(/^stop_1_/)`).
4. Gate: six plants (PVIEW, PPSBT, PREAD, PANY, PUNCONF, PNOTEXT) replace the two old; header rewritten (modes, plants, does-NOT-cover: the fewer-outputs and "proposed wording" clauses removed). Plants as in `plants2.sh`.
5. Author report: section "After architect s1" added (three lines).

## STOP-1: self-test (not decided, left)
Gate `self-test` plants PVIEW on the proof tree with `stop_1_refresh_from_member_gone_drops_review` stripped of its `v.review.is_none()` and `v.save_label.is_none()` assertions. With the new R block that row still fails under PVIEW, on its new `assert_eq!(v.result, owned(&[COINS_GONE]), "the coins-gone line")`. Measured (`selftest/self-pview.txt`): `13 tests run: 7 passed, 6 failed`, the same as plain PVIEW; so the broken row no longer lets PVIEW through, and the designed line `FAIL PVIEW (broken row): ... should fail` is not printed. The gate's `self-test` exits 1 only because I left the expected count at the designed `13 tests run: 8 passed, 5 failed` (a guess, not a measurement); the architect's "count re-measured" cannot be pasted as a pass. Question for the architect: which assertions does the broken row lose (also the result assertion?), and what count then holds. FIX section 9 records this as a known gap.

## RED and GREEN (gate `all`, `all.log`)
- RED tree (base + R + T): `13 tests run: 7 passed, 6 failed`; panics `no Review` (gone_drops, other_member_left), `gone: no Review`, `no Saved lines`, `spent: no Review`, `fewer: no Review`; the three guards pass. Matches `red-base.log`.
- GREEN: `13 tests run: 13 passed`.
- Plants (passed/failed): PVIEW 7/6; PPSBT 10/3; PREAD 12/1 (build_after_older_read); PANY 7/6; PUNCONF 12/1 ("unconfirmed: no Review"); PNOTEXT 10/3. All match `plants2.out`; none survived.
- CI jobs on the applied tree: fmt, workspace nextest `1063 tests run: 1063 passed (6 slow), 16 skipped`, mr-gui sitting `334 tests run: 334 passed (2 slow), 15 skipped`, doc tests, four clippy runs (plain, sitting, windows target, regtest), regtest graph checks, deny/codec/sitting/unwrap/run-decision/code-docs scripts: all ok.
- `RESULT: 0 failure(s)`, exit 0 (`all.log`).
- `self-test`: `RESULT: 1 failure(s)`, exit 1 (see STOP-1). Note: it ran before the section 9 known-gap paragraph and the author-report section were added; `all` ran after them (prose only, blocks unchanged).

## Not run
Windows native job, xvfb, regtest (scripts/regtest.sh), the G-13 workflow (CI on the head). Nothing pushed by me before the commit of this report.

## After the ruling (STOP-1)
The broken copy in `self-test` now also loses `assert_eq!(v.result, owned(&[COINS_GONE]), ...)`. Measured (`selftest2.log`, exit 1): `ok   PVIEW (broken row): fails (13 tests run: 8 passed, 5 failed)` and `FAIL PVIEW (broken row): stop_1_refresh_from_member_gone_drops_review should fail`; `RESULT: 1 failure(s)`. Exit 1 is for the designed reason. FIX section 9: known-gap note removed, description made true. Only the self-test path and section 9 prose changed (the blocks and the `all` path untouched), so `all` was not re-run.

0 C / 0 I / 0 M / 0 N
