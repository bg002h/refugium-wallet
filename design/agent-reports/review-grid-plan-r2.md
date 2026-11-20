**⚠** r2: 0C / 1I / 4M / 1N (Important: I-1, E-G7 wording fails the parent gate)

# Review r2: rw grid build plan (plan/grid at 7747f77)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), agent type reviewer, 2026-11-19. Scratch worktree
/scratch/cache/review-grid-plan-r2/wt (detached 7747f77), own CARGO_TARGET_DIR /scratch/cache/review-grid-plan-r2/target.
Scope: `git diff fef6bee..7747f77` (PLAN_grid.md, FOLLOWUPS.md) plus touched text. Fold texts were by Claude Opus 5.5
(claude-opus-5-5, the r1 reviewer), applied by the coordinator.

## Findings

### I-1 (Important) 1.2 E-G7 prose: followed literally, the parent's spec gate FAILS
design/PLAN_grid.md:127-132 (the F-I6 sentence). It says "the parent names no T-GR id: the cell's line is written as the
short form ...". An implementer who replaces SP-6's "its cell adds the line T-DB-04" (parent :111) with the short form
alone (the only reading the sentence gives; it never says to keep T-DB-04 named) gets, run as printed
(`bash scripts/spec-gate-screens-plan.sh <edited copy>`, copy at /scratch/cache/review-grid-plan-r2/parent111.md):
`FAIL texts: T-DB-04 defined but never named outside its table` / `spec-gate-screens-plan: FAIL`
(T-DB-04 is named only at parent :111 and in its :206 table row). The r1 wording that was run to PASS
(/scratch/cache/review-grid-plan-r1/eg7/eg7c.md: "in the grid cell the line reads the short form ... (design/SPEC_grid.md
GR-18), and the full T-DB-04 stays in the cell's hover card") kept T-DB-04 named; the fold's plan text dropped that. It is
not silent (the GREEN requires PASS), but the implementer must find the cure by trial and could also edit the :206 row
(E-G7's "T-DB-04 row"), which breaks the SP-15 quote Q-05 pinned to its text. Closes r1 I-6 only in part.
Fix (fold-check.sh format; anchors count 1 at 7747f77; the wording's gate result was run: eg7c.md PASS, rerun by me):

```
gate: PLAN=design/PLAN_grid.md SPEC=design/SPEC_grid.md COV=design/PLAN_grid-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-grid-gate.sh static > /scratch/cache/review-grid-plan-r2/fixgate.out 2>&1; tail -1 /scratch/cache/review-grid-plan-r2/fixgate.out
expect: RESULT ok (static)

@@ file design/PLAN_grid.md
@@ anchor
no T-GR id: the cell's line is written as the short form "opens about <Mon> <YYYY> at the latest" (design/SPEC_grid.md
@@ old
no T-GR id: the cell's line is written as the short form "opens about <Mon> <YYYY> at the latest" (design/SPEC_grid.md
GR-18); the GREEN runs
@@ new
no T-GR id. SP-6's line (parent :111) is written "in the grid cell the line reads the short form "opens about <Mon> <YYYY>
at the latest" (design/SPEC_grid.md GR-18), and the full T-DB-04 stays in the cell's hover card", so it still names T-DB-04
(a T-DB-04 named nowhere outside its table fails the gate); the T-DB-04 table row (parent :206) and its quote row keep
their text; the GREEN runs
@@ end
```
(The fold-check old block spans two lines; the second line's anchor-free tail "GR-18); the GREEN runs" is unique, count 1.)

### M-1 (Minor) 1.1 `grp_calendar_cell_hp`: "52,559.5, not rounded" reads as a fractional Hp
design/PLAN_grid.md:121. The row says Hp = tip + 52,559 and also "31,535,700 / 600 = 52,559.5, not rounded": a reader can take
"not rounded" as "Hp keeps .5". Heights are integers; say "integer division, remainder dropped (52,559; a rounded 52,560 or a
kept .5 fails)". Arithmetic checked: 1,893,456,000 = 2030-01-01 00:00 UTC and +31,536,000 = 2031-01-01 (`date -u -d @`), so
31,535,700 / 600 = 52,559.5. The planted "rounding" now fails (round-half-up and half-even both give 52,560). Closes r1 I-3.

### M-2 (Minor) 6.1: the two acceptance rules, by lock kind, meet at a tie for `grp_regtest_wait_cell_floor`
design/PLAN_grid.md:377-383. Accepting tip = max(h + N - 1, H). F = max(h + N, H). When H = h + N the accepting tip is F
(from-height rule), not F - 1, though a wait is in play. The row does not fix its fixture; say "the rule of the lock that is
later; at a tie (H = h + N) the `from height` rule" or keep H different from h + N. Core text checked against
v31.1 consensus/tx_verify.cpp (L21 `nLockTime < nBlockHeight` final; L90 `nMinHeight = nCoinHeight + nSequence - 1`; L101
fails when `lockPair.first >= block.nHeight`): wait succeeds with tip F - 1, fails at F - 2; from-height succeeds at tip F,
fails at F - 1. The fold's two rules are correct and match screens G1 (PLAN_screens_plan.md:514). Closes r1 I-2.

### M-3 (Minor) 1.5 `grid_crumb_row_focus` "in view" has no stated geometry at 1.5
design/PLAN_grid.md:203; SPEC_grid.md:518 ("in view"). At 1.5 the window sits at its start (first drawn cell at the left edge),
but whether refuge 2's row is below the page fold, and whether 1.5's focus-row entry scrolls vertically, is not stated; the RED
reason "no cell is named T-GR-56" holds either way (the stub has no such cell), so the row fails at RED as intended. Say
"the fixture puts refuge 2 inside the page's first screen, or the entry scrolls it in". Closes r1 I-5 (moved row, RED reason now true).

### M-4 (Minor) FOLLOWUPS grid-plan-r1-deferred-minors: the first characters of every cited file name are eaten
design/FOLLOWUPS.md (appended block, lines under "Owed:"): "esign/PLAN_grid.md:327" (m1), "LAN:118" (m2, m3, m4, m6, m7, n1, n2),
"PEC_grid.md:432" (m5). The source report writes `design/PLAN_grid.md`, `PLAN`, `SPEC_grid.md`. A transcription fault (leading
d / P / S lost); a grep for `PLAN:` or `SPEC_grid.md:432` in the entry misses. Restore the names.

### N-1 (Nit) 4.1 `grp_banner_texts_and_set` catches cell still reads "counting variant coins in another cell"
design/PLAN_grid.md:333. With the count now in wallets, the catch that matters is the old "<COUNT> cells" (one cell, wallet
and variant both holding coins, must give T-GR-69 "2 wallets"); add it to the catches cell.

## Judgement per fix (r1 I-1..I-8)
- I-1 (6.1 filter and command): closed. The filter text `(test(/^regtest_/) | test(/^scpp_regtest_/) | test(/^grp_regtest_/)) -
  test(=regtest_core26_checks_pass)` was run as `cargo nextest list` on regtest_balance (valid filterset, lists the regtest rows);
  the printed command shape (RW_BITCOIN_BIN, RW_REQUIRE_BITCOIND=1, RW_CORE_VERSION=310100, `--features test-regtest
  --run-ignored only --test T -E ...`) was run with Core 31.1 (tarball from /scratch/cache/bitcoin-core-cache) on two real rows:
  "2 tests run: 2 passed". `regtest_grid` itself does not exist until 6.1 (the plan creates its `[[test]]`, PLAN :25), so
  "3 tests run, 3 failed" cannot be run here. Text matches screens G1 (PLAN_screens_plan.md:507, :521); "raised by 3" matches 3 rows.
- I-2: closed (M-2 note).
- I-3: closed (M-1 note).
- I-4: closed. Moving `grp_focus_after_read` to 3.2: FILTER 3.2 now lists 5 names (count 5 correct); 3.2 RED has no button so it
  fails; the 3.2 sentence "drawn at every K" keeps 5.2's RED valid; no other plan text asserts K = 1 earlier (grep "K = 1").
- I-5: closed (M-3). FILTER 1.5 count 8 correct (8 names), FILTER 2.3 count 1 correct; the coverage tsv still maps the rows
  (it keys by row, not step).
- I-6: open, see I-1 above.
- I-7: closed. The injection (override = ConfigEnv xdg_config_home through a regular file; `config_dir` joins `refugium`, so
  `create_dir_all` fails ENOTDIR as last.rs:45-47 does) fails the write; observables (session order applies, nothing shown, no
  panic, no file) are stated; the 4.1 Dismiss leg is stated.
- I-8: closed for the count (wallets, GR-12.2 / T-GR-69 / GR-2) and the STOP-P1 line (PLAN :85); the STOP's ruling itself is the
  architect's and not judged. No other plan text still says "No ruling is owed" (grep).
- Gates run: `bash scripts/plan-grid-gate.sh static` (env PLAN/SPEC/COV/FOLLOWUPS set) -> `RESULT ok (static)`;
  `bash scripts/spec-gate-screens-plan.sh design/SPEC_screens_plan.md` -> `spec-gate-screens-plan: PASS` (unedited parent).

## Fold accounting
All 6 (I-1, M-1 to M-4, N-1) come from the fold commits a390f5e and 7747f77 (texts by Claude
Opus 5.5, claude-opus-5-5; applied by the coordinator): I-1 from a390f5e (F-I6 text), M-1, M-2, M-3, N-1 from a390f5e, M-4 from 7747f77.
No finding comes from untouched text.

0 C / 1 I / 4 M / 1 N
