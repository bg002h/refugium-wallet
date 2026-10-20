wd-d23-6: 0C/0I/5M/2N

# Whole-diff adversarial review: GUI lane D23, phase 6 (Balance and Receive)

Reviewer: Opus, medium. PR #34 (draft), branch `build/d23-6`, head 61c1a1b, base
babe4def. Read-only in `/scratch/code/shibboleth/rw-build-d23-6`. Mutants were run
on a `git archive` copy with its own target dir; both were removed afterwards.

## The one question

The diff builds what phase 6 requires by UI spec draft 24 §12.2. No row or gate
in it can pass when it should fail on anything this phase owns. There are no
Critical or Important findings.

## Mandatory checks

1. **Spec against code.** The read order is `getblockchaininfo`, `getwalletinfo`
   on N, then `listunspent [0]` and `getbalances` only when `scanning` is the text
   `false`. Items 1 to 8 are taken in order, first match wins. Amounts are parsed
   from decimal text, never through `f64`. The `parent_descs` split uses the
   descriptor exactly, checksum included. Member rows follow export order, with
   the change chain counted under its member, and members with no funds are
   folded. The `getbalances` line is trusted plus pending minus the members'
   total. The read line uses the read's own `blocks`.

   Receive's items 1 to 4: R is the first `member (0, 0) ` descriptor with
   `change` false. The index search runs 0 to 999 with minconf 0 on N.
   `api::address` gets the kept inputs, epoch 0, slot 0, index i, `change` false,
   this read's `blocks` and `mediantime`, and everything else at its default.
   Code 0 with no value or a different address is Addresses disagree. Codes 1 and
   2 give §4.1.1's states.

   The amber block on Address ready and the until-payment text are as written.
   Copy is excluded from clipboard history, with a 60-second clear done by a
   `slint::Timer` in `round_timers.rs`. Every text in `balance/texts.rs` matches
   §12.2 verbatim. The model has no timer and reads no clock.

2. **RED and GREEN.** RED commit 2b9fa2b has all 23 planned rows by their exact
   names: balance 9, receive 11, balance_behaviour 1, regtest_balance 2. Each new
   target fails to compile because the `balance` module, the new routes,
   `set_text_excluded` and `reply_text` are missing. RED's only non-test change
   is two `Route` lines in the `#[cfg(test)]` `routes_round_trip`.

   Test code changed after RED, in ways the build report discloses:
   - the event-count helper bug was fixed (`methods_from`);
   - `receive_not_tied_repeats_line` was rewritten to STOP 1 option A;
   - one clippy `from_ref` change.

   No assertion was weakened. Rerun at 61c1a1b, balance and receive give 21 of 21
   passing.

3. **False PASS.** I ran two new mutants on a scratch copy of the workspace's
   refugium-view tests. Both were killed:
   - Folding a member that has Unconfirmed only (`partition` on `confirmed > 0`)
     is killed by `receive_open_rows_never`.
   - Removing the job-lock check from `receive_gate` is killed by
     `receive_shown_only_when`.

   The implementer's 18 Catches mutants are recorded in the build report. For each
   row I could name a mutant it catches, for example `minconf` 1, the session tip
   in the request, and amounts shown during item 5a's rescan. Two clauses are weak:
   see M1 and M2.

4. **Pins.** mr-codec is still 922027fe. arboard is 3.6.1 and was already locked.
   `chrono` 0.4.45 was already in the graph, and `Cargo.lock` gains only the
   dependency edge (N2). `EXPECT_310100=10` and `EXPECT_260000=2` match the plan's
   "D23-6 10 and 2".

5. **Advice lens and holder work.** See M3, M4 and M5.

6. **Readings 1 to 9.** All are consistent with §12.2:
   - 1 is §12.2's parenthesis "(Balance showing amounts)".
   - 2 is MD24-5.
   - 3: going Back from Receive opens Balance, and Balance reads when it opens.
   - 4 follows D23-2 STOP 3 (c).
   - 5: "the first minus the second" can be negative.
   - 6: item 7 names "Balance's latest read", and a Receive read is not one.
   - 7 is PMD-7b.
   - 8: E1 clears the kept results on any input change, so the kept inputs equal
     the fields.
   - 9 is `<blocks>` as a placeholder.

   None is a wrong reading.

7. **STOP decisions.**
   - **STOP 1, BOUND, confirmed.** §12.2 item 4 ("code 1 or 2, §4.1.1's states and
     no address") binds the refusal. mr's refusal is intended:
     - mnemonic-refugium 922027fe `design/SPEC_refugium_mr1.md` §5c (around L17403)
       says "An **untied seat** (above), with or without `--seeds`, is refused,
       whatever else the run is given".
     - `crates/mr-cli/tests/jf6_items.rs` (`jf6_s50_1_*`) pins code 1 and
       "filled by plate <k>, but nothing on this card ties".

     It is not a defect in how the GUI calls mr. `receive_api_address_request`
     asserts that the request carries `seat_checks` [SC0, SC1] and both `@j=` plate
     keys, and with both seat checks the real call gives the address (STOP 1's
     table, and S5-1 Address ready in `receive_address_ready`).
   - **STOP 2, PROVISIONAL A.** It hands out no wrong address. It only withholds an
     address whose "unused" finding is older than the latest Watching, and it fails
     closed.

## Findings

### Critical

None.

### Important

None.

### Minor

- **M1 [plan]** `regtest_balance_split`'s values cannot catch the mutant its own
  Catches cell names ("Confirmed taken from `getbalances`' `mine.trusted`"). Wallet N
  is watch-only and funded only by the foreign `funder` wallet, so `mine.trusted`
  is exactly the 100,000 confirmed. The mutant is still killed by
  `balance_filter_and_split`, whose scripted trusted value is 2.40300000 against a
  Confirmed of 300,000.
- **M2 [plan]** The "no call in the next 6 seconds, none at +61 minutes" clauses of
  `balance_reads` and `receive_same_until_payment` cannot fail in refugium-view: the
  model has no thread or timer, and `balance()` and `receive()` take `&self` with no
  `Core`. The real guard is D23-8's `round_no_call_on_mock_time`. The two 6-second
  sleeps add about 13 s of wall time.
- **M3 [plan]** In place of the amounts and the address, Balance and Receive show
  Node not reachable's "… Press Retry when Bitcoin Core is running." (§4.2.1:
  "with 'Retry'"), but neither screen has a Retry. The holder must go back to the
  start screen and open the Node screen. `balance_node_not_reachable` asserts
  "Retry" only as `node.state().shows_retry()`. D23-8's `round_entry_points` (the
  Node screen opening from Balance and Receive) should assert that Retry is
  reachable from both screens.
- **M4 [build]** Receive's Waiting state (STOP 2) draws a blank screen, with no text
  and no address, whenever opening Receive made no read. That happens when Receive
  is pressed while Balance's read from Continue or Back still runs (the job lock).
  When that read ends, Receive stays blank with Refresh enabled until the holder
  presses it. STOP 2's "costs nothing visible" does not hold on this path. It fails
  closed.
- **M5 [plan]** Holder work after S5-2 (STOP 1). The holder watches (a full import
  run), opens Receive, and gets mr's untied-seat refusal. Adding the seat check
  then changes an input (E1), which clears the kept results, so Check and "Watch
  this setup" must run again. FOLLOWUPS `gui-d23-6-stop-1-spec-text` should
  consider telling the holder at step 5 or 6, before Watch, that Receive will
  refuse until the seat checks are given.

### Nit

- **N1 [build]** While Balance shows an item's text, Refresh is disabled with that
  same text (MD24-5). `RefreshRow` prints the reason under the button, so the text
  appears twice on Balance and on Receive.
- **N2 [build]** `chrono` 0.4.45 becomes a direct `mr-gui` dependency for the read
  line's local `hh:mm`. It was already in the graph through Slint and nothing new
  is built, but the plan's crate table does not name it.
