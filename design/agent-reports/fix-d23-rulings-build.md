# Fix PR: D23-3 rulings (Brian 2026-10-20), build report

PR #30 (draft), branch `fix/d23-rulings` from main 993ad270. Implementer:
one session on Opus, in worktree `/scratch/code/shibboleth/rw-fix-d23-rulings`.

## Commits

| sha | what |
| --- | --- |
| fe7ee64 | test(RED): new rows plus the stubs they need to build (`SAVE_WAITS_CONSENT`, `save_gate` always on, `SaveResult::Waits`, bridge `save-enabled`/`save-reason` not wired) |
| 50fec84079f613460126af44545ba365262ea97e | fix(GREEN): STOP 2 A′, STOP 6 keep numbers |
| f46ba30 | test: `settle` quits the event loop at most once (with its FOLLOWUPS entry) |
| 909b459 | docs: FOLLOWUPS rulings, `gui-d23-3-stop-5-spec-text`, errata D24-E3 and D24-E4 |
| (this commit) | this report |

## Rows and the reason each failed at RED

- `stop_2_untick_keeps_card_save_waits` (crates/refugium-view/tests/create_round.rs; replaces `stop_2_untick_clears_card`). It failed at "(a) the card is kept": left `None`, right `Some("a7ff7335fd5c15ce")`, because the stand-in's untick cleared the card. It checks: (a) after the untick the card, step 5 (open and shown) and the key fields are kept; `save_gate` is off with exactly "Tick the consent again to save this card."; `save()` gives `Waits` and writes nothing; the re-tick (`tick_consent`) brings Save back with no `api::create` call, no Core call and no job, and `save()` then gives `Saved`. (b) Advanced → Guided: the card is kept and Save waits. Back in Advanced, Save still waits and the tick is offered unticked; ticking restores Save with no calls. (c) Advanced → Guided with no tick keeps the card, and Save stays enabled.
- `stop_2_save_waits_on_screen` (crates/mr-gui/tests/create_round_behaviour.rs; new). It failed at "the card is cleared" after the untick on the screens. It checks: Save's button is disabled, its accessible description is the text and the text shows under it; after the re-tick Save is enabled, no job runs, and the Core call count is unchanged.
- `stop_6_tokens_keep_numbers` (create_round.rs; replaces `stop_6_tokens_renumber`). It failed because, after heir2 was removed, heir3's token was `Some("heir2")` instead of `Some("heir3")`. It checks: heir1, heir2, heir3, then remove heir2, gives heir1 and heir3 (in the request too). Adding an heir gives heir2. Removing heir1 and adding one gives heir1. It also covers a role change: heir3 changed to co-signer becomes cosigner1, and the next heir takes heir3.

## What changed (GREEN)

- `CreateModel::untick_consent` and `set_level` no longer call `changed(false)` when a consent drops. A step 1 change in `set_level` still calls `step1_changed`.
- `Minted.consents` records the consents a card was minted under. They come from the call's own inputs (`MintDone.consents`), not from the ticks at the time it finishes.
- `save_gate()` is off while any of those consents is unticked; `save()` then returns `SaveResult::Waits`.
- `begin_consent` now returns `Result<Option<MintCall>, Gate>`. It gives `Ok(None)`, and starts no job, for a re-tick of a consent the kept card was minted under. STOP 1's gate still comes first. `tick_consent` and the GUI's `start_mint` handle `None`. One existing test line takes the new `Option` (signature change only).
- Screens: Save's `WizButton` takes `save-enabled` and `save-reason`, the reason shows as a Muted line under the buttons, and `open-save` refuses while the gate is off.
- STOP 6: `Row.number` is set by `set_role` when a row takes a role it does not already hold, to the lowest number no other row holds for that role. `token()` returns it.

## Gate (one capture, on 909b459)

Every step exited 0:

- `cargo fmt --all --check`
- `cargo nextest run --locked --workspace --all-targets --no-fail-fast`: 347 passed, 4 skipped
- `cargo test --locked --workspace --doc` (0 doctests)
- `cargo clippy --locked --workspace --all-targets -- -D warnings`, and the same with `--target x86_64-pc-windows-gnu`
- `scripts/deny.sh --self-test` (advisories, bans and sources ok; self-test passed)
- `scripts/codec-check.sh` and its `--self-test`
- `scripts/check-unwrap-deny.sh`
- `.#xvfb scripts/xvfb-tests.sh`: 4 of 4
- the regtest job's clippy with test-regtest, and the "no release graph enables test-regtest" check
- `scripts/regtest.sh` on Core 31.1 (2 of 2 rows) and on Core 26.0 (1 of 1)

Not run locally: the native Windows job and `g13.yml` (G-13 and G-8).

Flake stress: `cargo nextest run --locked -p mr-gui --test create_round_behaviour --test node_screen --stress-count 100` passed 100 of 100 iterations, 14 tests each.

## Flake cause (confirmed in the source)

In `i-slint-backend-testing` 1.18.1, `testing_backend.rs` `run_event_loop` queues each `quit_event_loop()` as an `Event::Quit` and stops at the first one it pops. The Repeated timer could queue a second quit while other events still sat ahead of the first. The leftover quit then ended the next `settle` at once. Fixed in both copies (`create_round_behaviour.rs`, `node_screen.rs`). `worker.rs` quits from one-shot callbacks and is unchanged.

## Points for the coordinator (no STOP raised)

1. **D24-E4 was added although the brief said "only if spec text implies renumbering".** The spec does not imply renumbering, but "numbered in the order the rows were added" is false once a number is reused (heir2 added after heir3), so the ruling-needs-erratum rule applies. The erratum is text only and can be dropped if unwanted.
2. **The re-tick still takes STOP 1's gate** (Mint's gate, as ratified "the tick takes Mint's gate"). While the node is not Synced or a job runs, the tick box is disabled for the untick and the re-tick alike, so Save waits until the node is Synced. I kept the ratified behaviour rather than choosing a new one.
3. **A role change counts as "newly roled".** Heir → co-signer frees the heir number and takes the lowest free co-signer number. The row pins this.
4. **STOP 3's panel and the re-tick.** A "This Mint was refused" panel from a re-Mint made while the consent was unticked stays after a re-tick (neither a Mint start nor a card clear, so ratified STOP 3 leaves it).
5. **Not changed:** d23-2 M-5 (deferred-minor) still says it "rides with" the now-closed d23-2 section. The plan's historical "errata D24-E1 and D24-E2" lines were also left as they are.
6. There is no `scripts/trace-quote-check.py` in this repo, so no allowlist change.
