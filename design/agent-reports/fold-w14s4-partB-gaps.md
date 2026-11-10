**⚠ Open question (not applied): two close-question doc edits from architect report item 2 are not in the brief's list, so they were not applied. The coordinator must decide them.**

fold-w14s4-partB-gaps: the words-24 leg (Q1) and the close-in-place leg (Q2) of architect-w14s4-partB-gaps are folded into branch build/w14s4-sitting (PR #94). Code, tests and the named doc edits are in; the GREEN gates pass.

Inputs: /scratch/code/shibboleth/refugium-coordinator/coordinator/agent-reports/architect-w14s4-partB-gaps.md (items 1, 2, 4); /scratch/cache/arch-w14s4-gaps/words24-close.patch (sha256 as given by the architect, applied with `git apply --include`). Worktree: /scratch/cache/w14s4-build-fold, started DETACHED at 8e1a6d7. The directory /scratch/cache/w14s4-build was not touched.

## Commits

| sha | subject |
|---|---|
| 6e5657b | w14s4 gaps RED: words-24 leg and close-in-place leg (test file only) |
| 967ce61 | w14s4 gaps GREEN: words file must hold 24 words (S4-T27); close question in place; r2-m1 closed |
| (this report) | fold report, third commit, pushed the same way |

Push: `git push origin HEAD:build/w14s4-sitting` gave `8e1a6d7..967ce61  HEAD -> build/w14s4-sitting`. `git ls-remote` confirms `967ce610ef654965567f1c5a0ce0858ff259163b`. No force push.

## Commit 1 (RED): test hunks only

`git apply --include='crates/mr-gui/tests/sitting_screen.rs' <patch>`. Command: `cargo nextest run --locked -p mr-gui --features sitting --test sitting_screen -j 8 > gaps-red.txt`. Result lines:

- `FAIL [   0.162s] (11/11) mr-gui::sitting_screen w14s4_words_view_rows`
- `thread 'w14s4_words_view_rows' (2916534) panicked at crates/mr-gui/tests/sitting_screen.rs:690:9:`
- `23 words`
- `Summary [   0.200s] 11 tests run: 10 passed, 1 failed, 0 skipped`
- `w14s4_close_asks` PASS (expected)

The words leg fails as the report expects, so the brief's STOP did not apply.

## Commit 2 (GREEN)

Code: `git apply --include` for root.rs and texts.rs (the rest of the patch). The fix: `root::words_view` refuses a words file that does not hold exactly 24 words (split at white space), with S4-T27's form and `texts::NOT_WORDS`.

Doc edits, each anchor found once, exact text from the report, done by a script that takes each text from the report by line number and asserts the anchor count is 1:

1. Spec S4-10 line (old line 340): replaced with the report's full text (report L41).
2. Spec S4-17 `w14s4_words_view_rows` row: report L44 appended before the closing ` |`.
3. Spec S4-12 "Closing asks first": report L97 sentence inserted after "question." (same line, not reflowed).
4. Plan Names: report L49 bullet added after the NOT_LETTERS bullet.
5. Plan B5 (words leg only): report L51 text appended to the bullet.
6. Plan closing table: row `| \`w14s4-r2-m1-sitting-start-rows\` | GREEN B3 |` added after the r3-i1 row.
7. FOLLOWUPS `w14s4-r2-m1-sitting-start-rows`: `- Status: deferred-minor` -> `- Status: closed (GREEN B3)`.

Gate results (each to a file under /scratch/cache/w14s4-build-logs/):

- `gaps-green-nextest.txt` (`--test sitting_screen`): `Summary [   0.244s] 11 tests run: 11 passed, 0 skipped`. Exit 0.
- `gaps-green-full.txt` (`-p mr-gui --features sitting`, the report's "275 passed" command; the brief's command covers only one binary): `Summary [ 116.661s] 275 tests run: 275 passed (2 slow), 15 skipped`. Exit 0.
- `gaps-clippy.txt` (`cargo clippy --locked -p mr-gui --features sitting --all-targets -- -D warnings`): exit 0, `Finished \`dev\` profile`.
- `gaps-fmt.txt` (`cargo fmt --check`): exit 0, no output.
- `gaps-plancheck.txt` (`python3 scripts/plan-w14s4-check.py --want-post-edits`, usage `[--want-post-edits] [--filters]`; env PLAN, SPEC, COV, FOLLOWUPS set to the worktree's design files): `plan check: 27 rows, 7 FILTER, 98 spec units, 98 coverage lines, 48 follow-ups, 0 failure(s)`. Exit 0.

## Not applied (open question)

Report item 2 has two more edits that the brief's list does not name, so I did not apply them:

- Spec S4-17 `w14s4_close_asks` row (report L101): append `; raised over the words view, the question replaces the words and S4-T30 shows the words view again`.
- Plan B5, the close leg (report L103): "Leg (first, before any window hides): raised over G-1's words view, S4-T28 shows ..." appended to the B5 bullet.

I read the brief's "B5 leg" as the words leg (report Q1 L51), which I applied. If the coordinator wants the close-question leg in the plan and the spec row too, that is a follow-up doc edit with the exact text in report L99-L103. The code and the test leg for the close question are in place (test `w14s4_close_asks`, first leg, passes).

## Notes

- The S4-12 sentence sits on the same line as "question." (no reflow), so that line is now long. This is the report's text, not a reflow.
- The architect's report says the close-question leg is "GREEN only"; the RED run agrees (PASS before the code change).

0C/1I/0M/0N
