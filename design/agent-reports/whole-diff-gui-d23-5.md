wd-d23-5: 0C/0I/2M/2N

# Whole-diff adversarial review: GUI lane D23, phase 5 (Restore step 6)

Reviewer: Opus, medium. PR #32 (draft), branch `build/d23-5`, head ffa3d5e,
base ba4eab52. Read-only in the worktree; builds and mutations ran on
`git archive` copies with `CARGO_TARGET_DIR=/scratch/code/shibboleth/review-d23-5-target`
(removed afterwards). Spec: UI draft 24 §12.1 ("One setup per session", step 6
items 1 to 8, "Elapsed-time display", "Core errors in step 6", "Step 6's run
state"), §4.2.1 "Replies after Connect"; plan lane D23 "D23-5", "crates and
seams", "gates", "Implementer protocol".

## Verdict

The diff builds what D23-5 owns. No Critical, no Important.

## Mandatory checks

1. **Spec vs code.** `restore::run` sends items 2 to 7 in the spec's order:
   listwallets; listwalletdir, then loadwallet (with -35 going on at item 4,
   R6/E20) or the wallet-file screen, then createwallet with exactly the five
   named arguments; item 4's two flags (`private_keys_enabled` false AND
   `descriptors` true); item 5's `scanning` not `false` gives Scanning with
   `floor(progress × 100)` read from the decimal text; missing by exact
   `desc` with checksum; 5a/5b by "scanned"; item 6 in batches of
   1,000 with mr's own `import_object`; item 7 reads `txcount` before the
   first import or 5a rescan and after the last, rescans while it rose, then
   reads the cookie with nothing sent (R12/R13 → E18). `restore::watch` holds
   the session facts as one set: the session's setup is set on `Usable`
   (item 4 passed) and never cleared; "scanned" is tied to the node's results
   epoch, which moves on a Connect (E25) and on any job's R1–R4/R12/R13
   (E18), is cleared before the first import call and set only on E13.
   Kept results are set at E5 only, cleared by E1 (generation), E8, E18 and
   E25 (epoch). E29's gate and text, E6's gate (Before taken literally),
   E3's "Watch this setup" after a newer Check (serial), and the elapsed
   display (start at the first long call, kept across item 7 passes, gone at
   the run's end, `h` and two-digit `mm` rounded down) match. Every step 6
   text in `restore/texts.rs` is verbatim with §12.1 (checked line by line).
   `round_timers.rs` holds the one redraw timer; it reads the
   `MonotonicClock` given to `shell::install` and makes no call.
2. **RED/GREEN honesty.** All 55 rows exist by exact plan name (19
   `restore_watch`, 28 `restore_run`, 6 `regtest_restore`, 2
   `restore_behaviour`; `plan-d23-coverage.py --filters D23-5` prints 49
   default + 6 regtest). At RED b6b3b7e (checked out as an archive):
   `refugium-view`'s two files fail to compile (E0432/E0425: no `Step6State`,
   `Amounts`, `run_watch`, `Progress`, …); `restore_rail_six_steps` fails "no
   rail tab \"Step 6, Watch wallet, reached\"" and
   `elapsed_display_redraw_no_call` fails at `invoke_open_step(6)`, the
   reasons the build report names. At head both refugium-view files pass (47
   of 47 here); the GUI rows pass.
3. **False PASS.** Eleven mutations on a scratch copy, each caught:
   | Mutation | Failing rows |
   |---|---|
   | "scanned" not cleared before the first import | e11, e14, facts_session, item6_import_objects |
   | no cookie read after item 7 | e18, item7_cookie_after_last_reply |
   | E29 gate removed | e05, e29, item4_sets_session_setup |
   | 5a rescan given a `start_height` | e11, journey_then_restart, item5a |
   | percentage rounded to nearest | item5_scanning |
   | 5a "before" read after the first rescan | 13 rows incl. watch_5a_txcount |
   | "scanned" kept across E18/E25 (epoch ignored) | e11, e18, e25, facts_session, journey_then_restart |
   | E8 Back keeps kept results | e08 |
   | elapsed start reset at each item 7 pass | elapsed_display_text |
   | item 4 tests only `private_keys_enabled` | e09, item4_wallet_unusable |
   | GUI: the redraw timer never starts | elapsed_display_redraw_no_call |
   Rows not mutated here each have a plain value a wrong build fails (named
   call lists, exact params, exact texts, exact states).
4. **Pins.** No new crate. `serde_json` moves from dev- to normal dependency
   of refugium-view at the version already in the graph, with `raw_value`
   (as refugium-node); `Cargo.lock` unchanged in the diff. The regtest target
   is declared with `required-features = ["test-regtest"]`; no Cargo.toml
   enables the feature. `scripts/regtest.sh` changes only `EXPECT_310100=8`,
   `EXPECT_260000=2`, the counts the plan names for D23-5.
5. **Advice lens.** Every new text is the spec's verbatim; no new command is
   printed. Followed literally: the one-setup text (close and reopen) is the
   only path and is correct; "Check again" after Scanning re-enters item 2
   and gives 5a when the scan has ended; "Try again"/"Retry" use the kept
   results (asserted with a newer 4-descriptor Check). Wallet unusable's
   "rename or unload it" remains FOLLOWUPS M-3 (deferred, spec frozen).
6. **Readings.** The twelve readings in `gui-d23-5-build.md` were each set
   against §12.1 and none contradicts it: two `getwalletinfo` calls for items
   4 and 5 (the spec lists them as two items); item 7's own "before" read;
   the wallet-file screen shown until a creation (E7's "not shown again"
   follows "Create the wallet"); "Watch this setup" disabled with the node
   text when no results (FOLLOWUPS M-5's suggestion, no contradiction with
   E1/E18/E25); the Run job's line for items 2 to 5; Watching's Continue
   logs until D23-6; the flow's Back hidden on the wallet-file screen (its
   "Back" is E8); an unreadable result as Core refused (D23-2 STOP 3's
   provisional pattern); E6's Before taken literally; a failed thread spawn
   as E8; facts applied as progress arrives.

## Findings

None Critical or Important.

- M1 [build] `restore/run.rs` `item_6`: an import entry with no `success`
  field counts as failed (the spec says "`success` false") and shows an empty
  message line; Core always sends `success`, so no result changes.
- M2 [build] `watch_item5_scanning`'s "no call in the next 6 seconds" runs
  on the pure model, whose run is synchronous on the test thread, so it can
  fail only on a model that spawns its own poll; a GUI-layer re-read would
  pass it (D23-8's `round_no_call_on_mock_time` timer scan is the backstop).
- N1 [build] Reading 10: after a newer Check `again_gate` stays enabled while
  step 6 shows "Watch this setup" (E3), so the gate is true for a button not
  on screen; harmless.
- N2 [build] At Wallet unusable step 6 shows no button; after renaming the
  wallet in Core the holder goes back to step 5's "Watch this setup" (the
  spec gives E9 no button, so not a defect; part of FOLLOWUPS M-3's "names no
  next step").
