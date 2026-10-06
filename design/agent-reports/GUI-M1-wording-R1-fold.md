# GUI-M1 wording, R1 fold

Folds the Minor and Nit findings of `GUI-M1-wording-R1.md` (branch fold-wording, from ede8606).

## Per finding

- **M1 (fixed).** `forward_verdict` (machine.rs) now checks `pass_verdict(current)` first, then
  `earlier_refusal(current)`, then the steps strictly between current and target: the order of
  `continue_verdict`. The set of refused moves is unchanged (same checks, same union; only which
  closed reason is reported first). Test `the_rail_and_continue_give_the_same_reason_for_the_next_step`
  (override_draft resumed at step 5, revisit step 4): Continue's reason equals rail item 5's, the
  move is not visitable and `go_to` still returns `Blocked(reason)`. Written first; it failed
  (left: step 2's refusal, right: "Coldcard 2 refused the draft registration ...") before the fix.
- **M2 (fixed).** New `texts::EARLIER_SEVERAL_REFUSALS` = "Step <n>, <step>, has <count> refusals
  standing; the first: <refusal>", in `COMPOSED`. `named_refusal` uses it when a step has more than
  one refusal. Test `a_step_with_several_refusals_is_named_with_their_count` (refusals_draft: step 2
  holds 3).
- **M3 (fixed).** `ANSWER_FIRST` is now "Answer the confirmation first."; the one asserting test
  (wizard_model.rs) updated. No golden contains it.
- **N1 (left).** Dropping the prefix from `NOT_REACHED` changes spoken text the owner has just
  signed off as a U0 wording call, and its tests assert the full text; not trivial.
- **N2 (left).** A shorter rail form of `LIVE_READ_ONLY` is a new text and a design choice; the
  review marks it optional and the current text is correct.
- **N3 (done).** One sentence added to the D12 row of `design/SPEC_ui_refugium_wallet.md`: the step
  kicker and rail disc keep Roman numerals as a visual choice, all spoken text is Arabic (Brian,
  2026-10-06 16:19Z, "Recommended set").

## Goldens

No golden changed (the screenshots test passes at all scales without regeneration).

## Gates (logs in /home/claude/reviews/logs-fold/)

- `cargo fmt --all --check`: pass (one rustfmt fix to the new test applied first).
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo nextest run --locked --no-fail-fast`: 186 run, 186 passed, 4 skipped (ignored xvfb rows).
- `nix develop .#xvfb -c scripts/xvfb-tests.sh`: 4 run, 4 passed.
- `scripts/check-unwrap-deny.sh`: pass.
- Windows-gnu clippy via nix: pass, 0 warnings.
- No `--release`. `/home/claude/target/fold` deleted afterwards.
