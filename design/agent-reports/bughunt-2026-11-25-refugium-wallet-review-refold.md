# Fold check: Fable F1 (refugium-wallet, branch claude/project-thread-utm1aa, head 815f8a0)

Read-only. Commits checked: 1e40640 (fix), bc53e38 (Cargo.toml comment only, confirmed: no non-comment line changes), 815f8a0 (docs).

Verdict: F1 closed. 0 Critical, 0 Important, 1 Minor, 1 Nit.

## Does 1e40640 close F1

Yes.
- `crates/refugium-view/src/send/build.rs:627`: `b.pays(&call.pay_to, call.amount, change.as_deref())`. The `pay` binding from `validateaddress`'s `address` field is deleted.
- `pays` (`build.rs:156-175`) compares by `same_address`, which compares `script_of` of both sides; `script_of` (`build.rs:422`) parses the address locally with rust-bitcoin (`Address::from_str(..).assume_checked().script_pubkey()`). So the paid output is compared, by script, with a script derived locally from the typed Pay to (trimmed, `send/mod.rs:319,920`).
- The output side is bound too: `sound()` requires `bytes_agree`, which checks that each output of the PSBT bytes has the script `script_of(decoded address)` and the decoded sats (`build.rs:478-482`). So the saved bytes pay the typed script, not just `decodepsbt`'s text.
- Remaining uses of `validateaddress`: only `isvalid` (`build.rs:563-574`), which can only refuse. `getaddressinfo` is still called with the typed Pay to and only feeds the informational `ismine` note (`send/mod.rs:618`), nothing the user approves. `walletcreatefundedpsbt` is asked to pay `call.pay_to` (`build.rs:613-617`), unchanged. No other use of the node's address string remains on the Send path.
- The new test rows (`tests/send.rs` in `send_build_psbt_checked`): (a) typed PAY, validateaddress FOREIGN, PSBT and decode paying FOREIGN: refused with PSBT_CHECK_FAILED, nothing to save; (b) Pay to in capitals, validateaddress echoes capitals, PSBT pays PAY: kept; (c) capitals typed, validateaddress FOREIGN, PSBT pays FOREIGN: refused. Row (a) would fail against the old code by inspection (old `pay` = FOREIGN, PSBT pays FOREIGN, `pays` true, Review kept). I did not rerun the pre-fix tree (read-only brief); Fable's probe log already shows that.

## Other PSBT producers

Confirmed as claimed. The only `walletcreatefundedpsbt` caller is `fund` in `send/build.rs`, reached by Send's `calls`, `sweep` and `fund_set`.
- Refresh the wait / Move forward: `action/job.rs:186-196`. `address` is mr's `api.address(...)` value, accepted only when it equals Core's unused address string (`(0, Some(a)) if a == core_address`), else Disagree. `sweep` pays it and `b.sweeps_to(&address)` requires `sound()` plus one non-change output with that script.
- Move-in: `action/job.rs:286-294`, the same pattern with `fund_set`.
- Send change: `change_address` (`build.rs:341-355`) uses the same mr-equals-Core pattern; `pays` requires the change output (if any) to have that script.
All targets are mr-derived addresses, not values only the node supplies.

## Did the fix add a defect

No. Probed rust-bitcoin 0.32.102 (the locked version) with `script_of` copied exactly, in a scratch crate outside the repo (`scratchpad/addrprobe`):
- signet P2WPKH, P2WSH, P2TR (bech32m): lowercase and all-uppercase both parse to the same script.
- P2SH (`2M...`) and P2PKH (`m...`) parse; base58 uppercased does not (it is a different string Core also rejects, so not a form a user would get accepted anywhere).
- mixed-case bech32: rejected (BIP-173; Core also rejects it, so `validateaddress` would already have said invalid).
- leading space, `bitcoin:` URI, empty: no parse. Pay to is trimmed before the Build, and the others are refused by Core first; at worst a Mismatch, never a pay to something else.
- No panic paths: `script_of` returns Option, `same_address` needs both Some, no unwrap added.
- Tests: `cargo test --locked -j 2 -p refugium-view --test send --test variants_move_in --lib` (CARGO_INCREMENTAL=0, debug profile): lib 29 passed, send 60 passed (includes `send_build_psbt_checked`), variants_move_in 63 passed, 0 failed. Log: `scratchpad/refold-send.log`.

## Findings

### M1 (Minor, not introduced by the fold): Pay to's network is checked only by the node
`script_of` uses `assume_checked()`, and its doc says Pay to's network was checked by `validateaddress`. A node that answers `isvalid: true` for a mainnet `bc1q...` typed on signet passes: the probe shows `bc1qw508...v8f3t4` gives the same script as `tb1qw508...kxpjzsx`. The PSBT still pays exactly the script the user typed, so the node cannot redirect funds this way; it can only fail to catch the user's own wrong-network address. The wallet is signet-only (`mr_network` returns `NETWORK`, regtest under the test feature), so the stakes are small. A cheap local guard would be `Address::from_str(pay_to)?.require_network(net)` before the Build, so the network check would not depend on the node. Can go in FOLLOWUPS.

### N1 (Nit): the refusal for a Pay to that Core accepts and rust-bitcoin cannot parse would read "PSBT check failed" rather than "Pay to invalid". I found no realistic form that does this (all signet types parse), so this is only a note.
