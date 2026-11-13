# Fold r1 into FIX_mr_codec_pin_3815bb4e (fold commit 2218b20)

Line numbers are those of `design/FIX_mr_codec_pin_3815bb4e.md` at the fold commit.

## Edits
- A (I-1): item 6 bullet replaced (L250); section 3 intro sentence replaced (L176); "only the classic-slots warning has a row" (L252); new section 2b (L119-172: diff block `fix-R-row-2`, commands, RED and GREEN lines); section 4 "Two tests ... 1086" (L266); section 8 step 1 (L394); second FOLLOWUPS entry `rw-classic-warning-shapes-keywords` (L311). Section 8 step 2 also now says "section 2's GREEN line and section 2b's" and "entries" (needed by the second row and the plural entries; wording mine, not in the report).
- B (I-2): section 6 sentence replaced and the 13-command block (L278-298); the line about the two Core directories and the reviewer's run, "This fold did not rerun the block" (L298); section 8 step 3 (L396).
- C.1: section 2 block is `row1b.diff` (L62-117); the name is `step5_verify_line_glosses_seeds_you_hold` in sections 2, 5 and the commands. The "Name:" sentence (L66) said "the name is the author's"; I rewrote it to say the name is given by review r1 (ruling 1, M-8). The RED line now quotes the new panic site (`create_round.rs:6516:5`, message "the checklist's first line: " and the line).
- C.2: `rw-changelog-stale-pin` (L303): Owning phase and Fix line as the report gives; the Fix line's backticks are unescaped because it sits in a code fence.
- C.3: nothing changed.
- D: nine entries L319-390 (`-m1 -m2 -m3 -m4 -m5 -m6 -m9 -n2 -n3`), all `deferred-minor`, owning phase `xr-2026-11-11 rw minors batch`, each ending "Not fixed." Tier reads "(Minor, unfixed)" for the M entries and "(Nit, unfixed)" for N-2 and N-3 (my choice: it restates the review's grade). The M-6 Owed line restates M-6 plus the subset list from I-2.
- E: `red-row-1.diff` and `red-row-2.diff` copied to `/scratch/cache/rw-pin-3815bb4e/`; the "same diff" sentences are at L103 and L158 and the commands at L108-111 and L163-166. Old `red-row.diff` left in place, no longer named.
- F: plant row `1b` added at L273 (the bump undone, section 2b's row: its failing line). Label "1b" is mine.

## Run (scratch detached worktree of ca7d9bd0, `/scratch/cache/rw-pin-3815bb4e/fold-wt`, script `fold-run.sh`, logs `logs/fold_row{1,2}_{red,green}.log`)
I ran the two printed command blocks one after the other in the one worktree, resetting between them (`git apply -R`), rather than the brief's "both rows, then the bump" order: each section prints its own apply, run, bump, run.
- `FAIL [   0.036s] (1/1) refugium-view::create_round step5_verify_line_glosses_seeds_you_hold`; `Summary [   0.037s] 1 test run: 0 passed, 1 failed, 124 skipped`
- `PASS [   0.038s] (1/1) refugium-view::create_round step5_verify_line_glosses_seeds_you_hold`; `Summary [   0.038s] 1 test run: 1 passed, 124 skipped`
- `FAIL [   0.038s] (1/1) refugium-view::create_menu s4_advanced_classic_refuge_warns_repeated_rows` (panic `create_menu.rs:7242:5`, left 0 right 1); `Summary [   0.038s] 1 test run: 0 passed, 1 failed, 104 skipped`
- `PASS [   0.034s] (1/1) refugium-view::create_menu s4_advanced_classic_refuge_warns_repeated_rows`; `Summary [   0.034s] 1 test run: 1 passed, 104 skipped`
- `bash ci/code-docs-check.sh` in the branch worktree: `code-docs check: ok (269 code files, 600 docs files, 26 listed as code)`.
- `cmp red-row-1.diff row1b.diff` and `cmp red-row-2.diff row2.diff`: equal (no output). The diff blocks in the document, extracted, are also byte-equal to the two files.
- The 13-command block was not rerun.

## Point to rule on (not a STOP on the edits)
- C.1 says `grep -c pin_3815bb4e` on the document prints 0. It prints 2: L1 (the title) and L309 both name the document's own file `FIX_mr_codec_pin_3815bb4e`. The old row name and the filter are gone (`grep -c 'pin_3815bb4e_verify\|create_round pin_3815bb4e'` prints 0). I did not rename the document.
- The trailer: both commits were first made with a Co-Authored-By line that named a model; the controller rewrote both messages to the brief's two trailer lines before pushing.

STOPs: none.

C / I / M / N: 0 / 0 / 1 / 1 (the grep count; the trailer conflict)
