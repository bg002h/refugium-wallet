wd-fix-d23-rulings: 0C/0I/4M/3N

# Whole-diff adversarial review: refugium-wallet PR #30 `fix/d23-rulings`

Reviewer: independent, Opus. Head 3f693ca (code 909b459), base origin/main 993ad270.
Question: does the diff implement Brian's 2026-10-20 rulings exactly, and can any of
its tests pass when they should fail?

Answer: yes, it implements them; no Critical or Important found. Every new row
fails under a targeted mutation, and RED fails for the reasons the commit states.

## What I executed (scratch copies under a separate target dir, not the worktree)

Filter for every run: `cargo nextest run --locked --no-fail-fast -p refugium-view -p mr-gui -E 'test(/stop_2_|stop_6_/)'`, 3 rows matched.
Each copy had its own `CARGO_TARGET_DIR`. A first pass that shared one target dir
across `git archive` copies silently reused green's refugium-view build, so its RED
and view-mutant results were invalid and were thrown away.

| copy | result |
| --- | --- |
| green 909b459 | 3/3 PASS |
| RED fe7ee64 | 3/3 FAIL: `stop_6_tokens_keep_numbers` left `Some("heir2")`, right `Some("heir3")`; `stop_2_untick_keeps_card_save_waits` "(a) the card is kept", left `None`; `stop_2_save_waits_on_screen` "the card is cleared". These match the commit message. |
| mut1: delete the `save_gate` check in `CreateModel::save` | `stop_2_untick_keeps_card_save_waits` FAIL (left `Saved`, right `Waits`) |
| mut2: `lowest_free_number` starts at the role's count + 1 (no reuse) | `stop_6_tokens_keep_numbers` FAIL (left `heir4`, right `heir2`) |
| mut3: `refresh` sets `save-enabled` to true always | `stop_2_save_waits_on_screen` FAIL (create_round_behaviour.rs:614) |
| mut4: `retick = false` (the re-tick always runs a Mint) | view row FAIL "(a) no Core call" 6 vs 5; GUI row FAIL "the re-tick started a job" |

Both replaced rows exist by exact name: `stop_2_untick_keeps_card_save_waits` (create_round.rs:2094) and `stop_6_tokens_keep_numbers` (:2296). The old names `stop_2_untick_clears_card` and `stop_6_tokens_renumber` are gone from the code.
CI on the head was still pending when I checked (`gh pr checks 30`): deny and windows had passed; linux, Xvfb, regtest and G-13 were pending.

## Rulings checked against the code

- **STOP 2 A′.** `untick_consent` and `set_level(Guided)` no longer call `changed`, so the card, step 5 and the key fields stay (a `set_level` that changes step 1 still clears the card through `step1_changed`, as before). `Minted.consents` comes from `MintDone.consents`, which is the call's inputs. `save_gate` is off while any consent in `m.consents` is unticked, with exactly "Tick the consent again to save this card." (`texts.rs` `SAVE_WAITS_CONSENT`, asserted verbatim in both rows). There are three paths to Save, and all three are gated:
  - the button: slint `enabled` and `reason`, with `accessible-action-default`, key-pressed and TouchArea all checking `root.enabled`;
  - `on_open_save`: the Rust guard;
  - the dialog's Save and Replace: `CreateModel::save` returns `Waits` before the exists/AskReplace check, so `replace=true` cannot bypass it.

  The close question has no Save. A re-tick of a consent the card was minted under returns `Ok(None)` with no job and no mr call (mut4 proves the row can fail), and it goes through `mint_gate` first (ratified choice 2). An untick during a running Mint no longer bumps `generation`, so that result is taken with `consents` from the call and Save waits. This is consistent with A′: no card is saved under a withdrawn consent.
- **Refused panel (ratified choice 4).** `begin_mint` clears `refused`; a refused re-Mint made while unticked keeps the card and sets `refused`; the re-tick (`Ok(None)`) does not touch `refused`.
- **STOP 6.** `Row.number` is set only in `set_role`, and only when the role changes. A role change frees the old number and takes the lowest free number of the new role (ratified choice 3). `token()` is the only producer of tokens. It feeds `inputs()` (`--role` and `--heir-card`, executor helper token), `Step5.tokens`, and the GUI's participant token and "Executor:" label. Kit notes and legends are mr's stdout, built from those same tokens. mr-codec's `parse_role` (pin 922027f, kits.rs:224) accepts any name, so gaps and out-of-order tokens are valid input.
- **settle flake.** In both timer-based copies (`create_round_behaviour.rs`, `node_screen.rs`), `quit_event_loop` is called at most once per `settle`, and the timer stops after the loop. `worker.rs` quits from one-shot callbacks and has no timer, so it needed no change. No other timer-driven copy exists in `crates/mr-gui/tests`.
- **Errata and FOLLOWUPS.** D24-E3 and D24-E4, and the §8.3 edits, match the code (except M-2). The FOLLOWUPS closures cite GREEN 50fec84079f613460126af44545ba365262ea97e, which is a real commit on the branch.

## Critical / Important

None.

## Minor

- M-1 (advice lens) After Advanced→Guided drops a consent, Guided shows no tick, and `guided_consent_text` is silent because `latest_names_consent` is false after a Minted result. So "Tick the consent again to save this card." cannot be done where it is shown unless the holder thinks to switch to Advanced. It fails closed (Save disabled). Conditions: (1) the setup needed a consent, which is Advanced only; (2) the holder switched to Guided after Minting. The wording is Brian's, so a fix would be a "Switch to Advanced…" line in Guided, at his word.
- M-2 The text of D24-E3 and of §8.3 Gating ("ticking it again enables Save and runs no Mint job") leaves out two ratified choices: the re-tick still takes Mint's gate (choice 2), and a refused panel stays after the re-tick (choice 4).
- M-3 FOLLOWUPS `gui-settle-early-quit-flake` is closed by commit subject only; it should cite f46ba30.
- M-4 Two paths have no row. First, `set_role` with the role the row already holds keeps the number (deleting the early return lets a re-picked heir3 become heir1; `picked` can resend the same role). Second, the Rust guard in `on_open_save`: mut1 shows only the view row covers the model gate, and nothing covers this guard.

## Nit

- N-1 The doc comment on `begin_consent` says "the inputs are then the card's again". That is not exact when a consent the card was not minted under is also ticked (an older state: a refused tick keeps the card).
- N-2 `r.id != except` in `lowest_free_number` is dead code: `set_role`'s early return means the row never holds `role`.
- N-3 "the consent" is singular even when two of the card's consents are unticked (the ticks show which ones).
