# Whole-diff review: Receive asks mr's first receivable epoch at its own tip

- Diff: `main..claude/project-thread-xmm60t` in refugium-wallet (commits `c117e58`, `dc41840`)
- FOLLOWUP: `receive-refusal-printed-command-fails`
- Reviewer: independent adversarial execution review (Claude Opus 5.5), 2026-11-28. Read-only apart from this report.
- mr-codec checked at the pinned rev `2c67cebfae99…` (refugium-wallet `Cargo.lock:2984`), read with `git show 2c67cebf:…` in `/home/user/mnemonic-refugium`.

## Result

**0 Critical, 0 Important, 6 Minor.**

The fix does what it claims. No path can now show a wrong address. A correct address is withheld only where mr would refuse it (e < d), or where the tip went backwards (e > d, M4), which matches what the wallet screen already does.

## What was run

- `cargo test --locked -j 4 -p refugium-view --test receive --test screens_plan`: 16 + 113 passed.
- `cargo test --locked -j 4 -p refugium-view` (every target): all passed except two `save_file` rows (`sl1_export_identity_unreadable_refuses`, `slzero_preview_and_save_leave_no_heap_copy`). The diff does not touch `save_file.rs`. Both rows pass when run alone, so they are interference from the parallel run (heap-copy count, planted path, running as uid 0), not this diff.
- `cargo clippy --locked -j 4 -p refugium-view --all-targets -- -D warnings`: clean. `cargo fmt --check -p refugium-view`: clean.
- Every run used `CARGO_PROFILE_{DEV,TEST}_DEBUG=line-tables-only`. That changes debuginfo only.

## What was verified, with no finding

1. **The comparison and shapes.** `read::first_epoch` (`balance/read.rs:508-532`) sends `shape: (k > 0).then_some(k)`, the same value as `receive::request` (`receive.rs:282`). Both requests carry the same `tip` (`blocks`/`mediantime`, `accept_tip: false`) and the same lead: `LEAD_DAYS` = 180 (`epoch.rs:8`) against the request's literal `min_lead: 180`, both read through `Lead::from_days`. In mr-codec, `card_shape(card, None)` is shape 0 (`app/common.rs:1594-1598`), so on a card with several shapes refuge 0 and shape 0 agree. The refuge index k selects `kept.refuges[k]`, `wallet_descriptor(…, k, e)` and the shape, the same k that Balance's read uses (`read.rs:419`). `Epoch(d) if d == e` compares two `u64`s.
2. **Which wallets reach a Receive read.** `ShowNext` is pressed only while the actions card enables Receive (`mr-gui/src/balance_round.rs:236-251`). The card enables Receive only for e == d(k) (`wallet/actions.rs:110-127`). Recheck balance chains a Receive read only for a wallet whose Receive panel shows an address (`chain_wallet`, `balance/mod.rs:1075-1078`), and such an address was handed out at e == d(k) as it stood then. So a wallet with e > d(k) reaches the read only after the tip went backwards (M4). The wallet screen never offers Receive for e != d. Create step 9 accepts e >= first (`create/first_address.rs:193-199`), but it shows its address in the Create flow, not in `self.recv`.
3. **Calls and the job's end.** The new early return sits after `getblockchaininfo` and before any `deriveaddresses` or `getreceivedbyaddress` call. The test `receive_epoch_moved_not_deposit_epoch` asserts that only `GetBlockchainInfo` was called. `calls` returns `Ok(Outcome::NotDepositEpoch)`, and `run_receive` (`receive.rs:399-405`) still calls `job.end()`. `finish_receive` (`mod.rs:1004-1036`) finishes the ticket, clears `chain` and stores the outcome under the read's stamp and wallet. That test also asserts `node.running() == None`. `NoMember` (no R) is still decided before any call (`receive.rs:396-397`).
4. **Stubs.** Both stubs default to `Epoch(0)`: `Constructed.first` and `Recording`'s empty `Vec`. Every existing Receive row that uses a stub runs on wallet (0, 0) of `amounts_a`/`watching_descs(wallet_descs(0, 0))`, where d = 0 = e, so those rows take the unchanged path. The only test that hands out at e != 0 is `scp_receive_hands_out_deposit_epoch`. Its setup now sets d = [2, 3] to match the wallets it opens, and its assertions are unchanged: still exactly one `api::address` request per wallet, with the same epoch, slot, shape, change, index and guards. No assertion was weakened. `Recording` reads d by `req.shape.unwrap_or(0)`, which is correct for shape k. The rows `scpp_recheck_reruns_receive` and `scpp_r14_receive_buttons` (screens_plan) run with `REAL` (`RealAddressApi`). So the real `api::first_receivable_epoch` now runs on the test card, answers 0, and the address still shows.
5. **The mr-codec claim.** At `2c67cebf`, `api::first_receivable_epoch` (`api.rs:348-360`) runs `app::address::first_receivable_epoch` (`app/address.rs:302-321`). That function reads the card and chain, runs the chain checks, the AT1/AT2 note step (`chain_handout_steps(…, false, …)` returns before AT6/AT3), `card_shape`, `TipRequest::check`, `set_evaluator` and `try_first_receivable_epoch` (`eval.rs:970-1014`, whose only error is `TipLeadOverflow`). In mr-codec's `src`, the printed `--lead L` appears only in `handout::current_command` (`handout.rs:1876-1897`). Its callers are `deadline_current_line` (`handout.rs:229`, called from `app/address.rs:174` and `app/member.rs:202`) and `migrating_lines` (`app/address.rs:159`). None of them runs on the `first_receivable_epoch` path. The other `--lead` texts (`app/create/policy.rs:254`, `app/create/uprun.rs:840`, `current.rs:518`) belong to `create`/`upgrade` and `current`. **The claim holds.** The fix also relies on the spec's statement that the first receivable epoch "is the earliest epoch the deadline guardrail (§6) lets slot 0 hand out" (`SPEC_refugium_mr1.md:13594-13600` at `2c67cebf`). `deadline_verdict` (`guard.rs:2342-2410`) and `try_first_receivable_epoch` compute this two different ways, and nothing in this diff checks that they agree. Under that spec rule, e == d(k) means the deadline guard passes at e, so the `--lead L` line cannot appear.
6. **The other `api::address` paths.**
   - Create step 9 (`create/first_address.rs:192-201`) asks `first_epoch` at the same tip and refuses `first > e`, so it hands out only at e >= first.
   - The action Continue (`action/job.rs:136-181`) asks d and o at its own tip and hands out at `target_epoch`. Refresh targets e, with `accept_deadline` true for Open or InsideLead and e >= d otherwise. Move targets d or e + 1, both >= d. A changed kind or target stops the job before any hand-out.
   - Move-in (`action/job.rs:215-278`) has the same pattern on (k, e).
   - Send's change step (`send/build.rs:362-405`) uses c = max(e, d(k)) at Build's tip, or (k, e) with `accept_deadline` when d is none.
   None of these four can ask for an epoch below d without `accept_deadline`. With `accept_deadline`, the deadline guard does not refuse, so `deadline_current_line` has nothing to report.
7. **Funds safety.** The change only adds a return before the hand-out. `Ready` still requires mr's address to equal Core's (`receive.rs:376-384`), and nothing else changed. No new address source exists.
8. **The refused branch.** The wallet screen's d-refused display is T-WS-19 as Receive's line (`actions.rs:112-113`), with mr's line once under the buttons (`balance_round.rs:1689-1696`). The Receive panel now shows `[d_unknown(R), line]`, and the GUI draws every line (`rest_block`, `amber` false). The words are the same texts in the same order, and "as shown below" points at the line that follows. The GUI ignores `ReceiveView.state` and draws `lines`, so the new variant needs no change in mr-gui (no exhaustive match on `ReceiveState` exists outside refugium-view).

## Critical

None.

## Important

None.

## Minor

### M1. The Receive panel contradicts the actions card until the next Recheck balance read
- `crates/refugium-view/src/balance/mod.rs:1195-1211`, `crates/refugium-view/src/balance/receive.rs:358-366`
- **Scenario.** Balance's read held d(0) = 0. The tip passes epoch 0's deadline. The holder presses Receive on wallet (0, 0). The panel now shows T-WS-16, "<R> takes deposits in Epoch I now, not here.", but the actions card still has Receive on (it is drawn from the held d) and has no T-WS-17 "Open Epoch I" button. Each further Receive press gives the same text. Only a Recheck balance read moves the card, as the second half of `receive_epoch_moved_not_deposit_epoch` shows, and nothing on the screen says to press it. Plan B2 says this is intended: "a Receive read refreshes neither" d nor o (`design/PLAN_screens_plan.md:269`). It is safe (fail-closed), but T-WS-16 appears without the button it normally comes with.
- **Fix.** Ask Brian for a wording ruling. Either (a) hold the new d the way Continue does (`replace_epochs`, `action/mod.rs:540`; o would also need asking), which needs a plan or spec change, or (b) add the Recheck hint after T-WS-16 in the panel. At minimum, pin the current behaviour with a row asserting that the card's Receive stays on after `NotDepositEpoch`, so a later change is deliberate.

### M2. A tip out of `u32` range now says "mr refused" when mr was never asked
- `crates/refugium-view/src/balance/read.rs:516-518`, `crates/refugium-view/src/balance/receive.rs:358`
- **Scenario.** Before the diff, a tip whose `blocks` or `mediantime` does not fit in `u32` ended the Receive read through `request(…)` returning `None`, giving `Unreadable(GetBlockchainInfo)` and that row's text. It now ends through `first_epoch`, which returns `Refused("the tip is out of range")` and so `d_unknown`: "…cannot tell which epoch… mr refused, as shown below." Mr made no such refusal. The case is practically unreachable (height above 4·10⁹, or mediantime after 2106). Balance's read already behaves this way.
- **Fix.** In `calls`, convert the tip once before `first_epoch` and map a failure to `Outcome::Unreadable(Method::GetBlockchainInfo)` as before. Or leave it, and record it with the Balance-read case.

### M3. `Refused("")` leaves T-WS-19 pointing at nothing
- `crates/refugium-view/src/balance/mod.rs:1203-1209`. The empty line comes from `AddressApi`'s default (`receive.rs:51-52`) and from `RealAddressApi` when stderr is empty (`receive.rs:85-87`).
- **Scenario.** The answer is `Refused(String::new())`. The panel shows only "…mr refused, as shown below." with nothing below it. The wallet screen's own panel has the same gap (`wallet_refusal` gives `""`), so this keeps parity rather than adding a regression. The real API should always print a `mr:` line, so this is mostly a stub concern.
- **Fix.** Optional: a fallback line, or a debug assertion that the real API's refusal line is not empty.

### M4. A tip that goes backwards withholds an address mr would hand out
- `crates/refugium-view/src/balance/receive.rs:359`
- **Scenario.** An address was shown for (k, e) at e = d. The node then reports a lower tip: a reorg past a deadline boundary in extreme cases, or a different node behind the first. A Recheck-chained Receive read gets d < e. Before the diff, `api::address` at e passed (its deadline is further out). Now the panel shows T-WS-16 pointing at the lower epoch. This is consistent with the wallet screen, which turns Receive off for e != d at that tip, and it is fail-closed. No test covers d < e.
- **Fix.** Accept it as intended and add a row with `Constructed::…first(Epoch(e - 1))` on an e >= 1 wallet, or compare `d <= e` and say why. Equality is the conservative choice and matches SP-9.

### M5. The FOLLOWUP is marked fixed without saying where the spec row it owed stands
- `design/FOLLOWUPS.md:5862-5868`
- **Scenario.** "Owed" says "The track's spec owes a row: Receive and change never ask mr for an epoch below the first receivable one". The new Status says fixed and names four test rows, but does not say whether that spec row has been written. The spec, `design/SPEC_receive_refuges_epochs.md`, is not in this repo. The entry `screens-plan-r2-n2-until-next-recheck-read` (`FOLLOWUPS.md:8149`) still gives "Fails closed (mr's deadline guard refuses a stale hand-out)" as its rationale, which is no longer how Receive fails closed. The coordinator's source entry (I-1) also needs the commit noted.
- **Fix.** Add a line to Status saying whether the spec row is written, and where, or that it is still owed. Update the N-2 rationale ("Receive now asks d at its own tip, `c117e58`"). Note the resolving commit on the coordinator side.

### M6. Test gaps
- `crates/refugium-view/tests/receive.rs:744-899`
- The new rows drive the test-only `begin_receive` on (0, 0) only.
- No row covers the production path: a Recheck balance press, then `chain_follow_up`, then a Receive read on a wallet whose d moved, which is the FOLLOWUP's actual race. No row covers k > 0, so the `Some(k)` shape on `first_receivable_epoch` is checked only through `Recording` in `scp_receive_hands_out_deposit_epoch`, which does not assert the shape that request carried.
- `AskingFirst` does not assert the network passed.
- **Fix.** Add one row through `set_chain` → `read` → `chain_follow_up` → `begin_receive_wallet(…, Recheck)` with `first(Epoch(1))`. Add one row on (1, d) asserting `shape == Some(1)` on the `first_receivable_epoch` request, and that refuge 1's name appears in T-WS-16.
