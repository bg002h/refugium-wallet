# refugium-wallet fold review r4 (6334dc4..f4355d4: 89adaae, 084aa63, 244467b, f4355d4)

**Counts: 0 Critical, 0 Important, 2 Minor, 3 Nit.**

r3 F1 is fixed. The checks now bind to the bytes that are kept, saved and signed. The sighash check is correct and accepts what an honest `walletcreatefundedpsbt` returns. I found no path where unchecked bytes are kept, shown or saved. No check compares a value to itself. The fixtures are not vacuous. The PR body's "What a lying node can and cannot do after r3" section matches the code.

## Checks

### 1. F1 fixed: yes

**The binding.** `fund` (crates/refugium-view/src/send/build.rs:781) computes `bytes_agree(&psbt, &raw, &outputs, mine)` over the `psbt` that `Built` then holds. `Built::sound()` (build.rs:132-134) is `bytes_agree && spent_matches && balances()`. Both `pays` (build.rs:157) and `sweeps_to` (build.rs:123-125) gate on it.

`bytes_agree_at` (build.rs:447-484) compares three independent sources, never one value with itself:
- **The bytes themselves.** It parses them locally with `Psbt::deserialize`. Anything unparseable is refused.
- **vin.** The bytes' `unsigned_tx.input[i].previous_output` must equal decodepsbt's `tx.vin[i]`, in order, with equal counts (`tx.input`, `p.inputs`, decoded vin and decoded amounts). decodepsbt's vin must equal `mine` as a multiset (`spent_matches`). So the bytes spend exactly the chosen coins.
- **Per-input amount.** Bytes `witness_utxo.value` must equal decodepsbt's amount, which must equal the `listunspent` amount for that outpoint (`mine.find`). This closes N2 as well.
- **`non_witness_utxo`, where present.** `compute_txid()` must equal the bytes' prevout txid, and `output[vout]` must equal `witness_utxo`, the whole `TxOut` including its script. It is not just the value.
- **Outputs.** Count, order, exact sats, and `script_pubkey == script_of(decodepsbt address)`.

**The fee is bound by chaining.** The bytes' input amounts are decodepsbt's, and decodepsbt's are `listunspent`'s. The bytes' outputs are decodepsbt's outputs. `balances()` requires decodepsbt in − out == Core's `fee`, so bytes in − out == the fee shown. This is equivalent to r3's suggested `psbt.fee() == fee`.

**Failure path.** `pays` or `sweeps_to` false gives `Outcome::Mismatch`:
- In Send, `Shows::Text([PSBT_CHECK_FAILED])` (send/mod.rs:1055-1057). `psbt()`/`save()` read only `Shows::Built` (send/mod.rs:1119, 1141), so there is nothing to save.
- In the action round, `result = [PSBT_CHECK_FAILED]` with `step2` unset (action/mod.rs:607-609). `psbt()`/`save()` need `step2` (action/mod.rs:643, 654).

**Every producer of `Built` is gated.** I checked all of them:
- Send, both the amount mode and Send everything: build.rs:630.
- Refresh the wait and Move forward: action/job.rs:196.
- Move-in: action/job.rs:294.
- `fund` has no other caller.

### 2. Sighash check: correct

`input.sighash_type.is_none_or(|t| matches!(t.to_u32(), 0 | 1))` (build.rs:466-470).
- `to_u32` is the raw PSBT value. So 0x81, 0x82, 0x02, 0x03 and any value with high bits set are refused, and only an absent field, 0 or 1 passes.
- An honest `walletcreatefundedpsbt` does not sign (it calls FillPSBT with sign=false and no explicit sighash) and writes no `PSBT_IN_SIGHASH_TYPE`. If it ever wrote DEFAULT or ALL, both are accepted. So there is no false refusal.
- `is_none_or` needs Rust 1.82. The workspace MSRV is 1.92.

Other honest-Core points:
- Core lists `txid` as lowercase display-order hex, which is the same as rust-bitcoin's `Display`.
- For segwit v0 inputs Core carries both `witness_utxo` and the full previous transaction. These are consistent, so the `non_witness_utxo` check passes.
- Requiring `witness_utxo` predates the fold (decodepsbt side).

### 3. No defect added on the safety path

- **Fail-closed cases.**
  - A decodepsbt output with no address makes `decoded` fail, giving Unreadable.
  - An unreadable address in the bytes check makes `script_of` give None, so the check fails.
  - An out-of-range vout makes `get` give None, so the check fails.
- **Address comparisons.** `same_address` compares scripts. That loosens the earlier string equality, but only in a way that cannot change where the money goes (see M1).

### 4. Fixtures and tests

**refugium-view.** The new rows are `send_build_psbt_bytes_checked`, `scpp_continue_psbt_bytes_checked` and `vm_build_psbt_bytes_lie_stops`.
- **decodepsbt is honest; only the bytes lie.** Each failing case breaks one condition:
  - another address
  - a hidden fee
  - an extra output
  - another outpoint
  - no `witness_utxo`
  - other per-input amounts
  - swapped amounts
  - SIGHASH 0x82
  - garbage bytes
  - a `non_witness_utxo` from another transaction
  - a `non_witness_utxo` holding more than `witness_utxo`
- **Positive cases are kept.** The honest case, SIGHASH_ALL, the honest `non_witness_utxo` case, and the move-in honest case, which asserts `psbt() == Some(bytes)`.
- **Failing cases.** They assert `PSBT_CHECK_FAILED` and that there is no save label or held PSBT.
- **Older rows.** They were moved to `script_built`, which builds bytes from the same outputs and inputs as the decode. So they still test their original decodepsbt-level condition, with the bytes check passing.

**mr-gui (f4355d4).** I decoded the three new base64 PSBTs:
- `PSBT_B64`/`SEND_PSBT`:
  - vin (…0001:0, …0002:0)
  - `witness_utxo` 150,000 and 50,000
  - outputs 150,000 to P2WPKH `751e76e8…` (BIP 173 PAY) and 49,859 to P2WSH `a4c71865…`
- `SWEEP_PSBT`: the same inputs, and one output of 199,859 to P2WSH `0f4ab44b…`.

The tests assert that the run-time derived change and target addresses equal the constants. If either script were wrong, `bytes_agree` would fail the test rather than let it pass.

**Run here.** `CARGO_INCREMENTAL=0 cargo test --locked -j 2 -p refugium-view --test send --test screens_plan --test variants_move_in` gave:
- send: 60 passed
- screens_plan: 115 passed
- variants_move_in: 63 passed
- 0 failed

This matches the PR body. I did not build mr-gui (memory and disk: 4.5 GB free). I did not run mutations, because this was a read-only review; the author reports four.

### 5. Docs (PR body section and FOLLOWUPS)

**"It can no longer".** Each bullet holds against the code. "Pays an address … other than the Review shows" is true by script (see M1).

**"It still can".** It is accurate and complete for what I found:
- **Consistent under-reporting.** BIP 143 commits to the input's amount and BIP 341 to all amounts. The exception of a signer using its own previous transaction is real.
- **The unbound fields.** `witness_utxo` script, `bip32_derivation`, version, locktime, sequence, and weight/`desc`.

**FOLLOWUPS.** `rw-bughunt-1125-psbt-bytes-binding`, `-psbt-per-input`, `-payto-fallback-case` (closed@89adaae), `-psbt-unbound-fields` (M, open) and the `rw-fee-rate-node-binding` note match the code.

## Findings

### M1 (Minor): the Review shows decodepsbt's address string, which is now bound only by script
- **Where.** send/mod.rs:342 (`output_line(&o.address, …)`) and action/mod.rs:694. The binding is at build.rs:422-431 and 480-481.
- **What changed.** Since 89adaae, `pays`/`sweeps_to` and the bytes check compare scripts. `script_of` uses `assume_checked`, so a node may return, for the same script:
  - the mainnet form, `bc1…`;
  - an uppercase form;
  - a base58 address with another network's prefix.
- **The effect.** The Review then shows a string other than the Pay to the user typed, or the cross-checked change or target address. The money still goes to the right script, so there is no funds loss, and a strange `bc1` string is more likely to alarm than mislead.
- **Why it matters anyway.** The Review is the user's verification surface, and before the fold an exact string was required there.
- **Fix.** Render each output's address from the bytes' `script_pubkey` with `Address::from_script(.., Network::Signet)`. Alternatively, show the typed or cross-checked string, which is equal by script.

### M2 (Minor): `bytes_agree` has never seen bytes from a real Bitcoin Core
- **Coverage.** Every fixture is built by rust-bitcoin 0.32 (`send_support::psbt_bytes`, and the mr-gui constants generated the same way). No regtest row runs Build: `regtest_restore.rs` and `regtest_node.rs` do not call `walletcreatefundedpsbt`.
- **The risk.** If something in Core's real output trips a check, every Send, Refresh, Move forward and move-in shows `PSBT_CHECK_FAILED`. This fails closed, so it is denial of service, not loss. Candidates:
  - global xpubs or taproot fields that `Psbt::deserialize` rejects;
  - an address form `script_of` cannot parse;
  - a `non_witness_utxo` that differs from what is expected.
- **Fix.** Add a regtest Send row under `scripts/regtest-spend`/CI's regtest job, or a captured real Core `walletcreatefundedpsbt` and decodepsbt pair for a wsh input as a fixture, before relying on this on signet.

### N1 (Nit): stale doc comment
- **Where.** crates/mr-gui/tests/round_screens.rs:61-62.
- **What.** The old "BIP 174's magic and two more bytes, as `walletcreatefundedpsbt` gives them in base64." was left in place. It now prefixes `CHANGE0`'s doc comment.

### N2 (Nit): no row keeps a PSBT whose input says `SIGHASH_DEFAULT` (0)
- **Where.** send.rs `send_build_psbt_bytes_checked`.
- **What.** Only ALL (1) is asserted kept. A mutation to `matches!(.., 1)` would pass every row.

### N3 (Nit): the sweep and move-in rows have no positive `non_witness_utxo` case
- **What.** Only Send's row covers an honest `non_witness_utxo`. A check that wrongly refused `non_witness_utxo` only on the sweep path is not possible with the shared `bytes_agree`, so this is just coverage symmetry.
