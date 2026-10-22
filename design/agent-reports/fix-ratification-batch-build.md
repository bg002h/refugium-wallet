# Build report: ratification batch 2026-10-21 (32 ratified, 4 changed)

- Branch: `fix/ratification-batch`, off origin/main `6a4ab2c`.
- Ruling: Brian 2026-10-21, typed "Yes". The 32 items the recs file marks "Ratify" are ratified as built. Items 15, 29, 34 and 36 are built with the recs file's exact strings. The walk1 N-2 reading (`RefreshRow.show-reason`) is also ratified, with no code change. Sources: the coordinator's `status/ratification-batch-2026-10-21.md` and `-recs.md`.
- Code head (gated): `748d704`. This report is added by the commit that follows it.
- Commits:
  - `4b2e329` spec errata
  - `afad2e7` RED: 5 rows, 0 pass
  - `bb99587` GREEN
  - `748d704` FOLLOWUPS

## What changed

| Item | Switch (as the recs file names it) | New string |
|---|---|---|
| 15 | `Liveness::NotRunning` arm of `lock_wait_lines`, `crates/refugium-view/src/restore/texts.rs` | "The lock file names Refugium process <pid> on this computer (<host>), which is no longer running, so another process holds the lock now." |
| 29 | `RestoreModel::check_gate`'s `None` arm, `crates/refugium-view/src/restore/mod.rs`, which now gives the new `CHECK_WAITS_CARD` (texts.rs) | "Check waits for the card: type or paste its strings at step 2." |
| 34 | the `SAVE_WAITS_CONSENT` use in `CreateModel::save_gate`, `crates/refugium-view/src/create/mod.rs`. In Guided it gives the new `SAVE_WAITS_CONSENT_GUIDED` (create/texts.rs, also listed in `CreateModel::texts`); Advanced keeps `SAVE_WAITS_CONSENT`. | "Switch to Advanced and tick the consent again to save this card." |
| 36 | `NOT_TIED_TEXT`, `crates/refugium-view/src/restore/texts.rs` | "mr checked the card and the plates, but nothing ties every seat's key to this wallet: the last line of the first panel below says which and why. You can watch this setup, but Receive can refuse to give an address until the seat checks are added. Before anyone deposits, add the seat checks from your kit notes (step 4) and check again." |

Three existing rows pinned the old strings word for word, so they now pin the new ones:
- `stop_2_untick_keeps_card_save_waits` (b), the Guided case: refugium-view `tests/create_round.rs`.
- `lock_diag_liveness_other_host`, the NotRunning line: `tests/lock_diag.rs`.
- `check_s5_2_not_every_seat_tied`, the `NOT_TIED` constant: `tests/restore_check.rs`.

`stop_3_check_disabled_while_refused`'s no-card case now expects item 29's text. Nothing else in it changed.

## Spec errata (`design/SPEC_ui_refugium_wallet.md`)

Errata on main before this PR: D24-E1 to D24-E10. No open PR held a number.

| Erratum | Change |
|---|---|
| D24-E8 | Amended for item 36. The §12.1 step 5 table row is updated. |
| D24-E10 | Amended for item 15. The "Two Refugium processes" body text is updated. |
| D24-E11 (new) | Item 29. A journey row is added after "runs Check with the node not Synced". |
| D24-E12 (new) | Item 34; it amends D24-E3. The §8.3 "Gating this round" text is updated. |

- Each erratum quotes its string exactly and cites "Brian 2026-10-21 ratification batch item N".
- The header line now reads "D24-E1 to D24-E12 are its only changes".
- PROVISIONAL markers were changed to "ratified", as `e1ef1f1` did for D24-E8 and D24-E9. This covers D24-E10's header and its body markers (items 10 to 26), and D24-E6's PROVISIONAL parts and their body markers (items 1 to 4, 7 and 8). The only PROVISIONAL left in the spec is D24-E5. It is not in this batch, and it is walk1-nits whole-diff M-2, a deferred minor.

## FOLLOWUPS (`design/FOLLOWUPS.md`)

Every line cites "Brian 2026-10-21 ratification batch". No owed-to-brian entry is left.

**Ratified as built (32 items):**

| Slug | Items | What changed in the entry |
|---|---|---|
| `rescan-offer-provisional` | 1 to 8 | status closed; 8 PROVISIONAL bullets now RATIFIED |
| `rescan-offer-review-deferred-minors` | 6 | r1 M1 annotated |
| `walk1-nits-provisional` | 9 | STOP 1 now RATIFIED |
| `pr-d-lock-diag-provisional` | 10 to 14, 16 to 26 | status closed |
| `gui-d23-4-provisional-stops` | 27, 28 | status closed |
| `gui-d23-6-provisional-stops` | 30 | status closed |
| `gui-d23-7-provisional-stops` | 31 to 33 | status closed |
| `gui-d23-7-whole-diff-deferred-minors` | 31 | M-2 annotated |
| `gui-d23-2-whole-diff-deferred-minors` | 35 | M-5 annotated; owning phase changed |

**Changed and closed by GREEN `bb99587` (4 items):**

| Slug | Item | Line closed |
|---|---|---|
| `pr-d-lock-diag-provisional` | 15 | "Holder, not running" |
| `pr-d-lock-diag-r1-deferred-minors` | 15 | M1 |
| `gui-d23-4-provisional-stops` | 29 | STOP 3(ii), switched to B |
| `fix-d23-rulings-whole-diff-deferred-minors` | 34 | M-1 |
| `gui-d23-6-whole-diff-deferred-minors` | 36 | M5 |

**Updated, left open:** `gui-d23-6-stop-1-spec-text` (item 36). See STOP 3.

**No FOLLOWUPS entry:** the walk1 N-2 reading. It has no owed entry, so nothing was flipped.

## Gate (head `748d704`, each run captured once to a file)

Linux job:

| Check | Result |
|---|---|
| `cargo fmt --all --check` | 0 |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | 551 run, 551 passed, 9 skipped |
| `cargo test --locked --workspace --doc` | 0 (0 doctests) |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | 0 |
| the same clippy with `--target x86_64-pc-windows-gnu` | 0 |

Policy job: `scripts/deny.sh --self-test`, `scripts/codec-check.sh`, `codec-check.sh --self-test`, `scripts/check-unwrap-deny.sh`, `ci/run-decision-test.sh` and `ci/code-docs-check.sh` all exit 0.

Xvfb job: `nix develop .#xvfb -c scripts/xvfb-tests.sh` exits 0, 9 of 9 passed.

Regtest job:

| Check | Result |
|---|---|
| `scripts/regtest.sh`, Core 31.1 | 16 of 16 rows passed |
| `scripts/regtest.sh`, Core 26.0 | 3 of 3 rows passed |
| clippy with the `test-regtest` features | 0 |
| no release graph enables `test-regtest` | 0 |
| no Cargo.toml dependency enables `test-regtest` | 0 |

Not run locally:
- **Windows job:** native `x86_64-pc-windows-gnu` nextest, doc and clippy. The cross clippy above passed; the PR's CI runs this job.
- **G-13:** dispatched before merge only.

New rows by exact name (`-E 'test(/(^|::)(ratify_item_15_lock_holder_gone_text|ratify_item_29_check_waits_for_card|ratify_item_34_guided_consent_text|ratify_item_36_not_tied_warns_receive)$/)'`): **4 run, 4 passed**. All four are in mr-gui: 15, 29 and 36 in `tests/restore_behaviour.rs`, 34 in `tests/create_round_behaviour.rs`. They run on the window, so each new string is asserted where the holder sees it:
- 29: the Check button's description and the text under it.
- 34: Save's description and the text under it.
- 36: step 5's text.
- 15: step 6's holder line.

RED (`afad2e7`): 5 run, 0 passed. Each row failed at its new-string assertion:
- 15: "who holds it, named process gone"
- 29: description was ""
- 34: description was the Advanced text
- 36: step 5 showed the old text
- `stop_3_check_disabled_while_refused` case 4: got `None`

## STOPs (built everything else; nothing chosen for these)

1. **PROVISIONAL markers in code comments are not flipped.** Comments and test doc lines that name now-ratified items still say PROVISIONAL. Examples:
   - `restore/texts.rs` "Erratum D24-E10 (PROVISIONAL wording)"
   - `restore/scan_record.rs`
   - `restore/lock_diag.rs`
   - `restore/run.rs`
   - `send/texts.rs`
   - `send/mod.rs`
   - `restore/mod.rs` header
   - tests `rescan_offer.rs`, `lock_diag.rs`, `receive.rs`, `send.rs`, `restore_check.rs` STOP 2 and 3(i)
   - mr-gui `restore_behaviour.rs`

   `e1ef1f1` flipped `job.rs` comments for D24-E8 and D24-E9. The brief, however, says GREEN changes nothing but the 4 switches. Decide: flip them in a follow-up commit, or leave them.
2. **The save dialog's own wait text.** `crates/mr-gui/src/create_round.rs:518` (`SaveResult::Waits`) sets `SAVE_WAITS_CONSENT` whatever the level. The recs file does not name it as a switch, so it is unchanged. It is reached only when "Save" is pressed in the save dialog after the gate has gone off. The dialog opens only while the gate is on (`on_open_save`). Decide: should it show the Guided text in Guided?
3. **`gui-d23-6-stop-1-spec-text`: close or update.** The recs file says only that item 36 "pairs with" it. Item 36 warns at step 5, but it does not correct §12.2 Address ready's or MD23-10 (a)'s repeated-line text, which is what the entry is about. So the entry was updated with a cross-reference and left open. Decide: close it, or leave it open for the spec thread.

## STOP rulings (Brian 2026-10-21: "I agree with your recommendations")

- **STOP 1: flip the markers.** `ac808f7` is comment-only; every changed line is a `//` comment, checked with `git diff -U0`. It flips each now-ratified PROVISIONAL marker listed in STOP 1 to "ratified" and cites "Brian 2026-10-21 ratification batch". That is 46 comments in 13 files:
  - refugium-view `src/restore/{mod,lock_diag,run,scan_record,texts}.rs` and `src/send/{mod,texts}.rs`
  - tests `lock_diag.rs`, `receive.rs`, `rescan_offer.rs`, `restore_check.rs` and `send.rs`
  - mr-gui `tests/restore_behaviour.rs`

  The `restore/mod.rs` header now also says that STOP 3(ii)'s no-card case is switched (D24-E11). PROVISIONAL markers for D23-2, D23-3 and D23-8 are untouched, because those items are not in this batch.
- **STOP 2: Guided text in the save dialog.** RED `4da2e4f` adds the row `ratify_item_34_save_dialog_waits_guided_text` in mr-gui `tests/create_round_behaviour.rs`. It failed at its Guided assertion and got "Tick the consent again to save this card." (1 run, 0 passed). GREEN `f6f8504` changes `SaveResult::Waits` in `crates/mr-gui/src/create_round.rs`: it shows `SAVE_WAITS_CONSENT_GUIDED` in Guided, and Advanced keeps `SAVE_WAITS_CONSENT`.
- **STOP 3: no change.** `gui-d23-6-stop-1-spec-text` stays open, as built.

Gate re-run on `ac808f7`, captured once to a file. All 17 steps exit 0:

| Check | Result |
|---|---|
| nextest | 552 run, 552 passed, 9 skipped |
| doc, fmt, clippy (native and windows-gnu) | pass |
| policy job (6 steps) | pass |
| xvfb | 9/9 |
| regtest, Core 31.1 | 16/16 |
| regtest, Core 26.0 | 3/3 |
| regtest clippy and the two `test-regtest` checks | pass |
| 5 new rows by exact name | 5 run, 5 passed |
