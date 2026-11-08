**⚠ STOP: three points the brief and the patches leave undecided. Nothing is committed or pushed; the working tree holds the fold, uncommitted.**

# fold-s6-wholediff

## Done (all in the worktree /scratch/cache/build-w14s2-s6, head 2306932, uncommitted)
- Step 1: fold-docs.patch and fold-code.patch applied (docs first; code patch split only to take the RED row: tests dir first, then src).
  RED as printed: `cargo nextest run --locked -p refugium-view --test create_menu -E 'test(=s6_creator_only_kit_save_holds_extra_plates)' -j 8` ->
  `Alice's kit notes lack "extra plate, set " (in mr's order)`, `1 test run: 0 passed, 1 failed` (logs/red1.txt). After src: `1 passed` (green1.txt).
- Step 2: s2 I1 leg added after the `made_jobs` assertion in s6_kit_page_on_screen. With create_round.rs:463 `||`->`&&`: FAIL, panic "open-kit-save opened the dialog while a consent waits" (red2.txt); reverted: 1 passed (green2.txt).
- Step 3: FOLLOWUPS entries added (end of file): s6-kit-save-target-key, s6-whole-diff-s1-n1, s6-whole-diff-s1-n2, s6-whole-diff-s2-m1, s6-whole-diff-s2-n1. The patches filed none of these.
- Gates (logs under /scratch/cache/s6-fold-logs): full nextest `812 tests run: 812 passed (1 slow), 15 skipped`; clippy rc 0; fmt rc 0; ci/code-docs-check.sh rc 0; S6 spec gate rc 0.

## STOPs (questions)
1. **S6-W6 name collision (step 3, s1 M-1).** The brief and architect Q3 say file s1 M-1 as S6-W6 in `s6-wording-review`. But S6-W6 is already taken: FOLLOWUPS `s6-spec-r3-m7` (L2949) and PLAN DISP lines (L179, 184, DISP s6-spec-r3-m7) use S6-W6 for Build my own's "Keep a copy" pointer wording. Which number does the Q2-M-1 item get (S6-W7?), and does the plan's "S6-W1 to S6-W5 and S6-W6" DISP text change? Also `s6-wording-review` is Status closed (PR 161, S6-W1..W5); should it reopen? Not filed; I removed my trial edit.
2. **DISP lines.** `scripts/plan-w14s2-s6-gate.sh green` FAILs "FOLLOWUPS entry <5 new slugs> has no DISP line": every `## s6-` entry needs a `DISP <name> <applied|parked|closed|moot> ...` line in design/PLAN_w14s2_s6.md. Neither brief nor patch gives them. I tried (scratch copy only) `parked` lines with the owners named in the entries; the checker then passes. Needs your approval of state and wording, or a ruling that the new entries use another slug prefix.
3. **Red proof broken by the architect's coverage lines.** The gate's part 3 "deleted coverage line" (`sed '5d'` of PLAN_w14s2_s6-coverage.tsv) now does not fail: the new line `unchanged but for §S6-6's extra-plate lines` (S6-1) also covers the spec unit that line 5 covered ("4. The mk1 note, the closing checklist sentence..."), so the deletion is no longer uncovered. Proved: the same sed at HEAD fails with "spec unit at line 74 has no coverage line". Fix needs a choice: change the new line's quote so it covers no other unit, or change the gate's deleted line number (and its comment). Gate `green` result: `RESULT: 2 failure(s)` (plan checks: the 5 DISP; red proof). All other stages incl. full CI passed.

## Not run
- Mutation gate: not run to a result. It diffs against the worktree and aborted ("Diff content doesn't match source file ... kits.rs line 244") because the fold is uncommitted. Needs the fold commit first; rerun after the three rulings.
- Commits, push: none.

C / I / M / N: 0 / 0 / 0 / 0 (STOP: 3 questions)
