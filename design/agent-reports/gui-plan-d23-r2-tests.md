r2-tests: 0C/3I/11M/1N

# GUI plan draft 9 (lane D23), review r2, slice `tests`

Reviewer: Opus, medium effort. Read-only on `plan/ui-create-restore` at 3b05fbf (base
54d35b3). Scope: the coverage table and every RED row against spec draft 23's §4.2.1
checks table, "Replies after Connect" R0 to R11, Reconnecting, Give-up and "One Core
job at a time", §12.1 steps 1 to 6 and the table "Step 6's run state, per wallet N"
(E1 to E28; the brief's "E1-E26" is read as the whole table), rulings (A)/(B), §12.2,
§12.3 and §8.3 steps 1 to 5.

## What was run

- `python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md --check`:
  `ok: 273 tests, D23-0 7, D23-1 17, D23-2 54, D23-3 50, D23-4 26, D23-5 53, D23-6 27,
  D23-7 33, D23-8 6`.
- mr-cli built from `git archive 922027fe` (`cargo build --locked -p mr-cli`,
  `CARGO_TARGET_DIR=/scratch/code/shibboleth/review-gui-plan-r2-tests-target`):
  `mr verify --help` has `--keys`, `--seat-check`, `--digest`, `--set-id`, `--seeds`
  (the six legend flags, with `mr repair`); `mr create --help` has `--same-seed`,
  `--reorder-slot`, `--lockup-slot`, `--lockup-no-window`,
  `--no-other-cards-on-these-paths` (the four consents and the tick).
- `scripts/xvfb-tests.sh` runs `cargo nextest run --locked -p mr-gui --test xvfb
  --run-ignored only --no-fail-fast --no-tests=fail "$@"`, so D23-8's printed `-E
  'test(=xvfb_round_restore_window)'` reaches nextest and the row's file
  `crates/mr-gui/tests/xvfb.rs` is the binary it selects.
- The regtest gate's `cargo tree --locked -p mr-gui -e normal,build,features --target
  all | grep -c test-regtest` runs and prints 0 at 3b05fbf (no such feature yet).
- `cargo nextest run --help` has `--run-ignored <WHICH>` and `--no-tests <ACTION>`.
- At 922027fe `ExportRequest` has no `digest` field, so
  `restore_request_fields_exhaustive` cannot send the digest to export by mistake;
  `mr_codec::export::rescan_prerequisites(Network)[2]` is public and holds check 9's
  line (with two leading spaces), so `check_9_pruned` can compare against it.
- The build dirs `/scratch/code/shibboleth/review-gui-plan-r2-tests-target` and
  `/scratch/code/shibboleth/review-gui-plan-r2-tests-src` are left for the coordinator
  to delete (this session's hook blocks recursive deletes).

r1's C/I in this slice, checked against the fold record: I-1 (D23-2 asserts only
`refugium-node` values; the later-phase rows exist), I-2, I-3 (the case list for each
row), I-4, I-5 (ruling R2, both rows), I-6 (the fixture is gate-run), I-7, I-8, I-9 and
I-10 are fixed as the record says. I-1's rule ("A row's effect on a screen or a
machine that a later phase builds is a row of that phase") is still broken in three
places D23-2 does not cover: I-1 below, M-1 and M-3.

## Important

### I-1 [pre-existing] A Rescan's end refreshing Balance is assigned to a phase without Balance, and no D23-6 row pins it

Location: D23-5 `run_e13_end_without_error` ("FOLLOWUPS r7 restore M1 (Rescan's end
sets N Watching and leaves the open screen; Balance refreshes)"); the reconciliation
row "r7 restore M1 … Assigned: N becomes Watching; the open screen stays, Balance
refreshes | D23-5"; D23-6 `balance_rescan` ("its end clears N's amber text only") and
`balance_refresh` ("on open, on Refresh, every 60 seconds while open").

Balance is built in D23-6, so `run_e13` cannot assert a Balance refresh, and no D23-6
row asserts one. Failure: the holder presses Rescan on Balance for a 5a wallet. During
the Rescan the 60-second refresh still runs (a Rescan is not a run, §4.2.1 "One Core
job at a time") and reads `listunspent` while Core is part way through, but PMD-7p hides
the amounts. At E13 the amber text is cleared and check 10 reads `scanning` false (E26),
so Balance shows the amounts it read last: partial, now with no amber text, for up to
60 seconds. An implementation that reuses its last read passes `balance_rescan`,
`balance_refresh` and `balance_no_amounts_during_rescan`. That is short amounts with
the warning gone: a wrong result.

Fix: in `balance_rescan`, after "its end clears N's amber text only", add: "; when it
ends without an error (E13) Balance refreshes at once: `listunspent` and `getbalances`
are read again after the last `rescanblockchain` returns, and no amount read before
or during the Rescan is shown after it (a scripted Core whose `listunspent` changes
between a mid-Rescan read and the end)". In `run_e13_end_without_error`'s Pins cell,
replace "Balance refreshes" with "Balance's refresh: `balance_rescan`, D23-6". In the
reconciliation row, set Phase to "D23-5, D23-6" and Test to
"`run_e13_end_without_error`, `balance_rescan`".

### I-2 [fold] RCV-0's "shown only while §12.2's amounts would be" has no test

Location: D23-6 Goal (`RCV-0` "Receive's first paragraph (shown only while §12.2's
amounts would be, and item 5a's amber text while it holds)"); coverage row RCV-0 →
`receive_amber_earlier_scan` only; `receive_hidden_while_check10_fails` (check 10
only); `balance_r1_text` (Reconnecting, Give-up, R10).

The fold made RCV-0 the plan's id for Receive's first paragraph and decided that
Receive hides its address whenever Balance hides amounts. Only the amber half has a
row. No row covers Receive with no kept results, with N not Watching (Import failed,
Core refused, Wallet unusable, a run in progress: PMD-7o), during a Rescan or between
its passes (PMD-7p), or with the node not Synced. `--check` passes because RCV-0 has
one test. Failure: N's import failed (E14: "N import unfinished" set, no amber, since
5a never ran) while kept results exist. The holder opens Receive from a Balance screen
left open earlier. Receive runs `deriveaddresses`/`getreceivedbyaddress` on a wallet
whose scan never finished, gets 0 for an index that was paid, and shows Address ready
for a used address, with no amber text. Receive's rule ("the smallest `i` … is 0")
then gives a wrong result. Nothing fails closed: mr and Core agree on the address.

Fix: add to `receive.rs`, D23-6, Pins `RCV-0; PMD-7o, PMD-7p`:
`receive_shown_only_when` | RCV-0; PMD-7o, PMD-7p | in each state where
`balance_shown_only_when`, `balance_amounts_while_watching` and
`balance_no_amounts_during_rescan` show no amounts (node not Synced; no kept results,
the check-again text; N in each state other than Watching and Watching, earlier scan;
a Rescan running, between its passes too), Receive shows that same text in place of
the address, and the scripted Core receives no `deriveaddresses` or
`getreceivedbyaddress` and no `api::address` call is made; each case is named in its
assertion message. Add the row to the coverage table under RCV-0.

### I-3 [fold] The close question after a save is not tied to the card that was saved

Location: D23-3 `create_step4_save_text_file` ("after a save the close question counts
the card as saved (closing asks nothing)"); `create_close_question_unsaved`;
`create_change_after_minted`.

§8.3 asks the close question for "a Minted card not saved", and the card is the only
record of the setup this round ("exist only on this screen"). The rows test one card:
saved (no question) and never saved (question). An implementation with one session
flag, "a save happened", passes all three rows. Failure: the holder mints, saves
`kit-notes.txt`, changes a seat's letter or an heir's card mode (`create_change_after_minted`
clears the card), mints again (a different card), and closes. Refugium asks nothing.
The new card and its kit notes are lost, and the holder keeps a file for the earlier
card, believing it is the current one. That is data loss.

Fix: append to `create_step4_save_text_file`'s Expected: "; after a save, a change
(`create_change_after_minted`) and a new Mint, closing asks the close question again,
and saving that card ends it; a Mint again with no change (`create_step4_mint_twice`,
the same card) keeps it saved".

## Minor

- M-1 [pre-existing] Rows of D23-2 (`reconnecting_end_runs_no_step6`: "check 10 and the
  refresh wait for the next Watching") and D23-5 (E16, E25's "check 10 and §12.2's
  refresh stop until a run next reaches Watching") pin a refresh that D23-6 builds.
  `balance_refresh` does not say the refresh does not run during a run or Reconnecting,
  or that it starts again only at the next Watching. The effect is extra calls whose
  results nothing shows (check-again text or hidden amounts). Fix: add both to
  `balance_refresh`.
- M-2 [pre-existing; restated by the fold] `one_core_job_at_a_time` says that while any
  job holds the `JobLock`, the lock "refuses a job of every kind", Reconnecting
  included. E18 starts Reconnecting while a run, a Rescan or a Check is in progress,
  and ends that job while its call or mr worker may still be running (a Rescan's
  `rescanblockchain` has no read timeout). The row does not say how Reconnecting takes
  the lock. `run_e18` pins the outcome in the machine, so a gap here is a STOP, not a
  silent defect. Fix: "the lock refuses a job requested by an input; a reply of row R1
  to R4 ends the holder's job and installs Reconnecting at once, including with a
  fake Rescan whose call is still in flight (its reply is R0's)".
- M-3 [pre-existing, 373c36a] `receive_descriptor_r` (D23-6) asserts PMD-7b's "Receive
  and Send's change step stopped with it", but Send is D23-7, and `send_change_address`
  has no No member (0, 0) case. This fails closed: `api::address` at member (0, 0)
  refuses or disagrees with any other descriptor Core derives. Fix: add the PMD-7b case
  to `send_change_address`.
- M-4 [pre-existing] `reply_r4_no_reply` lacks R4's "its 10-second connect timeout
  passes" case as a classification (beyond r1 tests M-2's constant). `reply_r9_not_built`
  and `reply_r10_node_error` lack the "body that is not a JSON-RPC reply → the HTTP
  status" case. Each misclassification fails closed. Conditions: a loopback port that
  drops SYNs, or a proxy-style non-JSON error body on a wallet call.
- M-5 [fold] `watch_5b_progress` gives 5b's first pass item 6's poll (PMD-7n), but
  `watch_poll_replies` (PMD-7l: poll replies other than R1 to R4 and R11 are ignored)
  names item 6 only. Conditions: a non-R1-R4 error to `getwalletinfo` during 5b, and an
  implementer who reads 5b's poll as not item 6's. Fix: add a 5b case to
  `watch_poll_replies`.
- M-6 [pre-existing] `regtest_restart_gives_reconnecting` expects "the old cookie 401
  (R1)", but the client re-reads the cookie before every request
  (`cookie_read_before_every_request`), so it never sends the old one. As written the
  row cannot pass, and the implementer would STOP. Fix: send the old cookie in a raw
  request made by the test, and classify that reply through the client's classifier.
- M-7 [pre-existing] `amounts_from_decimal_text` lists four field kinds and five values,
  but does not say that each value goes through each field. An implementation exact on
  `amount` and using `f64` for `fee` or `value` passes, and Review's fee or output is
  then 1 sat off. Fix: "each value through each of `amount`, `fee`, `value` and
  `getbalances`' `mine.trusted`".
- M-8 [pre-existing] Check 10 runs "each time §12.2's screens open or refresh"
  (§4.2.1). No D23-6 row asserts a `getwalletinfo` before each open, Refresh and
  60-second refresh. An implementation that caches check 10's last pass shows amounts
  during a scan started outside Refugium. Fix: add it to `balance_refresh`.
- M-9 [pre-existing] `send_save_binary` names `unsigned.psbt`, but not PMD-4's home
  directory or "Go back writes nothing", which `create_step4_save_text_file` pins for
  the text file.
- M-10 [pre-existing] `send_disabled_states` has no Give-up case (Balance and Receive
  have one in `balance_r1_text`). Send stays disabled either way: kept results were
  cleared by E18. This fails closed.
- M-11 [pre-existing] Advice lens: PMD-7h's "This key is labelled for seat @<k>: paste
  it into that seat's field." has no field to paste into when `k` is past the
  template's last seat (a record from a larger setup). It fails closed (refused).
  Conditions: a labelled record from another setup with more seats, pasted into this
  one.

## Nit

- N-1 [pre-existing] §8.3's "Step 3 names no `mr` command for making a record" and
  step 5's "'Kept at' and the running total … are not shown" have no row (negative
  text rules; `create_screens_render_model`'s spot checks could hold them).

## Re-grade of deferred minors whose text the r1 fold changed

- `gui-plan-d23-r1-deferred-minors` tests M-3 (`send_fee_field`, which the fold
  extended with the 1.15 case): still Minor. A value past `u64` needs a fee of 17 or
  more digits. A wrapped value is lower than the one typed and shows in Review.
- `ui-spec-d23-r5-deferred-minors` restore M2 (R8's shutdown parenthetical; R8 changed
  by D23-E6 and R4 by D23-E5): still Minor. At shutdown Core's 503 is now R4, and the
  -1 abort texts stay R8 (Core refused, with Retry), which fails closed.
- No other open deferred minor in this slice had its text changed by 074e187.

## Design concern (ungraded)

Send's enablement follows check 10, Reconnecting and kept results only (§12.3).
PMD-7o/7p hide Balance's amounts while N is not Watching and between Rescan passes, but
Send's From list still shows confirmed sums, and "Send everything" still uses them, in
those states.
