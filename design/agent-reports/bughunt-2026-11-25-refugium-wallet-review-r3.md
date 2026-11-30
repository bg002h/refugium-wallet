# refugium-wallet fold review r3 (e85df8c..6334dc4: 10d59e3, 6334dc4)

0 Critical, 1 Important, 1 Minor, 3 Nit.

The fold fixes r2 F1 as r2 asked. The Important finding is a gap that was already there before this fold, not a regression. Every value check, including the new `balances`, reads `decodepsbt`'s JSON, which is a node reply. It never reads the PSBT bytes that the wallet keeps and hands to the signer. So "a lying node" is caught only when its lie is inconsistent across its own replies.

## Checks

1. **F1 fixed (against an inconsistent or buggy node): yes.**
   - **The new check.** `Built::balances` (build.rs:128-136) requires `inputs_sum == selected_sum`. It also requires `inputs_sum.checked_sub(sum(outputs)) == Some(fee)`. The output sum is a `try_fold` with `checked_add`, so an overflow gives `None`, which is never equal to `Some(fee)`. All values are `u64` satoshis from `balance::amount::sats`. That function parses the decimal text exactly: no floats, no sign, no exponent, at most 8 decimals, checked mul/add.
   - **A `fee` that is absent, negative, an exponent or a float** gives `None`, so the result is `Unreadable(WalletCreateFundedPsbt)` and nothing is kept.
   - **Inputs.** Any input without `witness_utxo`, including one with only `non_witness_utxo`, makes `decoded()` return `None`, so the result is `Unreadable(DecodePsbt)`. This behaviour predates the fold and fails closed.
   - **`selected_sum`** is the `listunspent` sum of exactly `mine`, the coins given as inputs. Together with `spent_matches` (vin equals `mine` as a sorted multiset), it ties the decoded input total to those coins.
   - **Duplicate inputs.** A duplicated `listunspent` entry would need a duplicated vin to match. That transaction is consensus-invalid, so no funds are at risk.
   - **Paths.** All of them go through the check:
     - Send with an amount and Send everything: `calls` calls `b.pays(...)`, which calls `balances()` (build.rs:545, 145).
     - Refresh the wait and Move forward: `sweep` then `b.sweeps_to(&address)` (action/job.rs:196).
     - Move-in: `fund_set` then `sweeps_to` (action/job.rs:294).
     - `fund` has no other caller, so no `Built` escapes unchecked.
2. **No false refusal of an honest Core PSBT.**
   - **Core's `fee`.** The `fee` of `walletcreatefundedpsbt` is the fee `CreateTransaction` returns. That is the selected value minus the output value, and it includes dust change that was dropped (with `changepos` -1). With `subtractFeeFromOutputs` it still equals inputs minus outputs.
   - **Input amounts.** `witness_utxo.amount` is the coin's value, the same value `listunspent` gives.
   - **`decodepsbt`'s own `fee`** is not read, so it cannot disagree.
   - **Amount text.** Amounts are 8-decimal JSON text (`ValueFromAmount`), read exactly.
   - **One theoretical case.** `fund` re-folds `selected_sum` with overflow mapped to `Unreadable(ListUnspent)`. That cannot happen, because every caller already folded the same coins.
3. **Fixtures: they changed only to balance, and the Fee line is not weakened.**
   - **`send_review` and `stop_2_review_line_forms`.** The fee went from 0.00049999 to 0.00050000, with 200,000 in and 150,000 out and no change. The old fixtures were unbalanced by 1 sat. The Fee line still shows Core's `fee` with 8 decimals, and the fee warning still fires (500,000 > 150,000).
   - **`rate_fee_line`.** Only the change value moved (50,000 - fee). The asserted fee and rate lines depend on `fee` and the weight, not on the change. The fee strings passed are all 8-decimal ("0.00000364", "0.00000237", "0.00000276"), so the helper's frac parse is right for them.
4. **Tests.**
   - **Each new case breaks only the balance.** Analytically, every other check passes in each new case:
     - Send "everything, output short of the fee": 200,000 - 150,000 ≠ 141.
     - Send "tiny change, fee field low": 200,000 - 150,500 ≠ 141.
     - Send "inputs other than listunspent's": 210,000 in, 209,859 out, fee 141, so the values balance; only `selected_sum` fails.
     - `scpp_continue_psbt_checked`: the new rows 5 and 6 break the same two conditions.
     - `vm_build_decoded_fee_lie_stops`: the same two conditions.
   - **The checks can be mutated apart.** Removing either conjunct of `balances` fails at least one case.
   - **The honest cases are asserted kept.** Send's "honest" and "everything, honest", scpp row 1, and the existing move-in rows. So `balances` cannot be trivially false.
   - **The older cases stay single-cause.** I re-checked each one ("another amount", "an output more", "everything, with change"): each still balances, so each still tests only its own condition.
   - **Not executed by me:** a red run without the fix. Read-only review; the author reports that it failed.
   - **Run** (`CARGO_INCREMENTAL=0 cargo test --locked -j 2 -p refugium-view --test send --test screens_plan --test variants_move_in`): send 59 passed, screens_plan 114 passed, variants_move_in 62 passed, 0 failed. These match the PR body.
5. **FOLLOWUPS and PR body.**
   - **FOLLOWUPS.** `rw-bughunt-1125-psbt-fee-sum` is now `closed@10d59e3 grade=I` with the r2 note, and it is accurate. The wallet#4 entry is re-graded M, matching r2 F2.
   - **Saved r2 report.** It matches the scratchpad r2.
   - **PR body.** It starts with the attribution comment, then the "Requested by" line. It ends with the Claude Code footer and the session link. The F1 row's description is accurate. See F2 and N1 for the body's defects.

## Findings

**F1 (Important, pre-existing, not introduced by this fold): every PSBT check trusts `decodepsbt`'s JSON, not the PSBT bytes.**
- **Where.** `fund` (build.rs:670-713) keeps `psbt` from the base64 of `walletcreatefundedpsbt`. It then asks the same node to `decodepsbt` that base64. The following are all read from that reply and never from `psbt`:
  - `outputs`, `inputs_sum` and `spent_matches`;
  - and so `pays`, `sweeps_to` and the new `balances`.
- **How a lying node gets through.** A malicious node returns a real PSBT that pays an attacker address, or that hides a large fee. With it, it returns a fabricated `decodepsbt` that describes an honest, balanced transaction. Every wallet#3 and F1 check passes, and the Review shows the fiction.
- **What the fix covers.** F1's fix (and wallet#3's) therefore defends against a buggy node, whose replies are mutually inconsistent. It does not defend against a lying node, which is the threat model r2 F1 named.
- **Related.** `rw-fee-rate-node-binding` (FOLLOWUPS:8734) already logs the same class for the weight only ("take the weight from the PSBT bytes").
- **Fix (cheap).**
  - **Parse locally.** `miniscript` (a normal dependency) re-exports `bitcoin` 0.32. Parse `miniscript::bitcoin::Psbt::deserialize(&psbt)`. Take the outputs from `unsigned_tx.output`, with addresses from `Address::from_script(.., Network::Signet)`. Take the vin from `unsigned_tx.input`, and the input amounts from each input's `witness_utxo`. Then require `psbt.fee()? == fee`, or drop `decodepsbt` for the checks entirely.
  - **Also bind `non_witness_utxo` where present.** Check `compute_txid() == prevout.txid` and that its output's value equals `witness_utxo.value`. Core's signer prefers `non_witness_utxo` over `witness_utxo` for a segwit v0 input. So a PSBT whose `witness_utxo` understates a coin that the node also under-reported in `listunspent` would still be signed validly, at the real (larger) fee.
- **Bounds.** The node must lie on purpose. Addresses are mr-cross-checked only against Core's own replies. The offline signer is expected to show the real outputs and fee, which this repo cannot verify.
- **Action.** Fix in this PR, or log it as a FOLLOWUP at grade I (kind=funds), for example by widening `rw-fee-rate-node-binding`. In either case, the PR body should not imply that a lying node is now caught. Today it says the check stops "a lying or buggy node"; it stops a buggy one.

**F2 (Minor): the r2 F1 row in the PR body is not part of the Findings table.** A blank line separates it from the table, so GitHub renders it as a paragraph of literal pipes. Remove the blank line.

**N1 (Nit): the PR body's intro is out of date.** It says "Fixes three of the four findings … one commit per finding, a clippy follow-up, and the r1 fold (docs only)". It omits the F1 fix commit and the r2 fold. The F1 row's own text is right.

**N2 (Nit): `balances` checks the input total, not each input.** A per-input check of `decodepsbt` `inputs[i].witness_utxo.amount` against the `listunspent` amount of `tx.vin[i]` would be stricter. With only the total checked, amounts swapped between two inputs still pass. A segwit signer that uses `witness_utxo` then produces invalid signatures, so this is not a funds loss. It is subsumed by F1's local-parse fix.

**N3 (Nit): no row asserts the fail-closed parses.** No row covers a missing or negative `fee`, or an input with only `non_witness_utxo`. All three give `Unreadable` by construction (`sats` and `decoded()`); this was true before the fold.
