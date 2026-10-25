# Walk-2 PR 3 whole-diff r2 fold (r2 M-1)

Implementer: Sonnet, high. Brief: `coordinator/briefs/walk2-pr3-whole-diff-r2-fold.md`.
Start head 5aad808 (build/walk2-pr3). Fold commit 0ae94a0 (test only); FOLLOWUPS commit follows it.

## Change
- `crates/refugium-view/tests/create_round.rs`: new `Fake::SameSetId` (set id
  `c28a084c0fcb06a1`, the example's; digest `0000000000000003`; strings `mr1sameset`).
  In `minted_save_name_and_saved_to`, after the save to `c.txt`: Mint it, assert
  `saved_to()` is `None` and `todo()[0]` is `TODO_SAVE_LINE`; then re-Mint the example,
  save to `d.txt`, so the closing `set_name` check still clears a real path.
- No product code and no other test changed.

## Mutant
`same_card` = `v.set_id == c.set_id` -> the new assertion FAILS:
`create_round.rs:3395:5: assertion left == right failed: a Mint giving another card with the same set id drops it` (left `Some("Saved to .../c.txt.")`, right `None`). Reverted (`git status` clean).

## Gate
nextest 676 passed (9 skipped); fmt ok; clippy native and `--target x86_64-pc-windows-gnu`
`-D warnings` ok in `nix develop .#`; `spec-walk2-pr3-check.py` ok (also with `--followups`);
`ci/code-docs-check.sh` ok.

## STOPs
None.
