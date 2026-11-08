# Whole-diff review W14S2 S5 (rw#83 head 9b348db, toolkit#146 head cfb56ca8) - Sonnet slice, medium

No Critical, no Important. Previous-round fix attribution: not a re-review (first whole-diff); 0 findings from a fix commit.

## Q1. Mutation survivors (all three equivalent / unreachable; no Opus slice needed)

1. seedpage.rs:181:66 `l * 128` -> `l + 128` and `l / 128`: this is the `unwrap_or(l * 128)` fallback of
   `all.iter().position(|w| *w == first)`. `first` comes from `mr_codec::seeds::block_bounds(l)` and is a word of the same
   English list, so `position` is always `Some`; the fallback never runs. Unreachable, not a test gap. Minor: the dead
   fallback could be an `.expect("block start is in the list")` or dropped, so the mutant cannot exist (then a wrong block
   start would panic instead of showing a wrong block silently).
2. checks.rs:33:30 `== PathKind::Emergency` -> `!=`: `Phase.seeds` is only ever compared by equality inside `covers`
   (`i.seeds.contains(s)`, checks.rs:61). Inverting the flag for every path keeps the same partition (emergency vs not), so
   every `covers`/`dominates` result is unchanged. Equivalent. RAN: planted the mutant at line 33 in a detached worktree
   of 9b348db, `cargo nextest run --locked -p refugium-view -j 4`: 473 run, 473 passed (mutant survives; no test can tell,
   since the flag is private and used only for equality). Maps to no S5-n rule or TRACE row. Minor: the `(RowId, bool)`
   could be `(RowId, PathKind==Emergency)` as is; no change needed.

mr-gui: 6 caught, 0 missed, 0 SIGKILL: nothing to grade.

## Q2. Tests-can-fail

The S5 holder texts are pinned in create_menu.rs:5531-5547 as independent literals (T_LEAD ... T_RREM), not read back from
the `seedpage` constants, and the expected piece lists (`seed_pieces`) are built from them with `<L>` substituted; a
changed word in any constant fails. So the tests assert the spec text, not non-empty/no-panic. S5's own tests are 13 `s5*`
fns plus the changed s4 ones. I did not mutate beyond the gate's 155 caught. Nothing weak found in the sampled tests.

## Q3. Static read vs SPEC S5-13 and the 3C page

- S5-13 item 2 against 3C: word 1 by 7 flips; words 2-23 by pills / coins (11 bits) / dice (1-4 = 2 bits 00-11, 5 = 0,
  6 = 1; overshoot keeps only the first bit, no carry); word 24 by 3 flips among final-word's 8; signer line with the
  EDGE firmware text: all present and word-for-word equal to the GUI SIGNER constant. No mr/md-cli flag change.
- The dice rule is unbiased (bit count of a roll does not depend on the bits; 1-4 vs 5/6 symmetric in the first bit), so
  dropping the second bit adds no bias. Not re-ruled.
- The pill row follows mr's rules (take one, toss, word facing up, put back).
- GUI S1 sends the holder to the page by its title "Making a lettered seed"; the page's H1 is that title. The link
  `#mnemonic-final-word` resolves to `## mnemonic final-word` at 41-mnemonic.md:2001 (single-document build).

Minors (advice lens):
- M1: 3C "Word 24" says "Put words 1 to 23 in a file" and runs `... < seed-B.txt` but never says how to make the file
  (the GUI S1 gives `cat > seed-<L>.txt`; a holder reading only the manual page has no command). Suggested sentence, not run
  (page text, markdownlint/cspell not re-run): "Make the file by running `cat > seed-B.txt`, typing the 23 words, pressing
  Enter, then Ctrl-D."
- M2: 3C says the wizard shows the block "under 'Your seeds'"; the spec's disclosure is titled "Show letter <L>'s 128 words"
  inside the seed block (S5-5 item 3). Name the disclosure.
- M3: 3C command uses `--language english`, the GUI commands omit it (default english): harmless, text differs.
- M4: toolkit flag-coverage and the windows CI job not run locally (per brief); not assessed.

Scratch worktree /scratch/cache/wd-s5 removed.

0 C / 0 I / 4 M / 0 N
