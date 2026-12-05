# FIX_cx1205_rw_send: Send's PSBT bytes check covers locktime, sequence, prevout script and sighash 0; the fee previews count every witness byte

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-05. Base: origin/main `a7ed491b`.
Source that binds: coordinator `agent-reports/grade-codex-audit-1205.md` (rows rwb-2, rwb-3a, rwb-3b; "Answers" 1 and 2;
"FIX documents" item 1). Background: coordinator `agent-reports/triage-codex-audit2-rwb-1205.md` and its scratch
`/scratch/cache/triage2-rwb/` (the RED tests reused here under the grading's row names). Audit: Codex audit 2026-12-05.

## 0. Track

Small-fix. Class **B** (funds path): `crates/refugium-view/src/send/build.rs` and `send/rate.rs` are rw funds paths
(`coordinator/scripts/review-class.sh` on the scratch diff: "B funds path (2 files)", "D tests/docs/evidence"); the
grading's class is B. Review: s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against
mutation-gate survivors.

No new holder-visible text (section 2). No `mr` or `md-cli` flag or printed text changes, so no toolkit manual
lockstep. No `.github/` change. Merge order: this FIX merges FIRST of the four rw cx1205 FIXes (funds path). It and
FIX-rw-create-1205 both edit `design/SPEC_ui_refugium_wallet.md`; the second to merge rebases its spec hunk.

## 1. The items (all still open on origin/main `a7ed491b`; evidence: the RED rows of section 7 fail there)

- **rwb-2 (I; the locktime and sequence parts are I, the prevout-script and sighash-0 parts M; all four fixed here).**
  `bytes_agree_at` (`crates/refugium-view/src/send/build.rs:440-480@a7ed491b`) checks the kept PSBT bytes against
  `decodepsbt` and `listunspent` but never compares `unsigned_tx.lock_time` or any `txin.sequence` with what Build asked
  for (`"locktime": 0` at `build.rs:741@a7ed491b`, `"replaceable": true` at `build.rs:727@a7ed491b`); it accepts
  sighash type 0 on any input (`build.rs:462@a7ed491b`, `matches!(t.to_u32(), 0 | 1)`), though 0 (SIGHASH_DEFAULT)
  exists only for taproot; and `Unspent` (`build.rs:351-359@a7ed491b`) holds no script, so `witness_utxo.script_pubkey`
  is never compared with `listunspent`'s `scriptPubKey`. A node-altered nSequence or nLockTime makes `older()` and
  `after()` paths satisfiable, so the Review's printed "This PSBT can be signed only by a path that spends at any time"
  (`send/texts.rs:86-93@a7ed491b`, `not_signed` at :88) would be false. The grading's answer 1: the node is not trusted for the bytes handed
  to the signer (`build.rs:426-436@a7ed491b`, "so that no check reads only the node's account of them").
- **rwb-3a (M).** `estimate_vsize` (`crates/refugium-view/src/send/rate.rs:85-106@a7ed491b`) adds
  `max_weight_to_satisfy()` plus `41 * 4` per input (`rate.rs:99@a7ed491b`). `max_weight_to_satisfy` excludes the
  witness's item-count byte, so the estimate is 1 WU per input below a serialized worst-case transaction (132 vB, not
  133, at one input). Display only: it feeds `picture::Facts` (`action/mod.rs:1020-1024, 1177-1181@a7ed491b`).
- **rwb-3b (M).** The Review's paid fee rate takes the unsigned weight from `decodepsbt`'s `tx.weight`
  (`build.rs:770@a7ed491b`, `tx_weight` at `build.rs:490-494@a7ed491b`) though the PSBT bytes are already parsed
  locally. A node that misreports `tx.weight` changes the printed rate.

## 2. What the holder sees

Nothing new is worded. DECIDED (reason: the refusals already exist and say the true thing):

- A PSBT whose bytes fail any new check (locktime not 0, a sequence not 0xfffffffd, a `witness_utxo` script that is not
  `listunspent`'s `scriptPubKey` for that coin, sighash 0 on a non-taproot input) is refused exactly as a bytes mismatch
  is today: Send shows `variants::PSBT_CHECK_FAILED` (T-VM-35, `crates/refugium-view/src/variants.rs:56@a7ed491b`,
  "Bitcoin Core built a transaction that does not match what this screen shows, so Refugium did not keep it. Nothing was
  saved."); no Review, no Save, no PSBT kept. Refresh the wait, Move forward and the move-in (`sweeps_to`, same
  `fund`) show their existing T-VM-35 too (`action/job.rs:203-204, 304-305@a7ed491b`).
- A `listunspent` entry without a readable `scriptPubKey` (no field, or text that is not hex) makes
  `listunspent`'s result unreadable, as a missing `amount` does today (`build.rs:361-379@a7ed491b`): Send shows the
  existing unreadable text "Bitcoin Core answered listunspent with an error: HTTP 200."
  (`balance/read.rs:129-135@a7ed491b`). DECIDED: required, not optional (reason: the field is now an input to a funds
  check, like `amount`; `desc` stays optional only because it is display-only. Core 31.1's `listunspent` always returns
  it, and the 25 Core 31.1 regtest rows pass with it required, section 8. Core 26.0 (the floor) also always returns it
  (`src/wallet/rpc/coins.cpp:705@v26.0`), and its `walletcreatefundedpsbt` keeps the requested locktime and gives every
  input 0xfffffffd (`src/wallet/spend.cpp:1322-1388@v26.0`). The five Build rows of section 8 pass on Core 26.0 too (run by
  the FIX review, `/scratch/cache/rvfix-rw-send/logs/regtest26-send.log`).
- The Review's fee line: unchanged on an honest node (Core's `tx.weight` is the bytes' weight). Only a node that
  misreports `tx.weight` sees a different (now correct) rate.
- The move-in, Refresh and Move forward "about <FEE>" estimate: up to 1 vB per input larger, rounded up (at most
  `rate` x 1 vB more per input; for example 132 -> 133 vB at one input of the test descriptor).

No WORDING_REVIEW rows are proposed (no new or changed text).

## 3. Spec delta

### 3.1 `design/SPEC_ui_refugium_wallet.md` §12.3 Review (line 6290@a7ed491b)

Old:

> up, the weight being `decodepsbt`'s `tx.weight` + 2 + each input's witness), in thousandths of a sat/vB rounded

New:

> up, the weight being the unsigned transaction's weight read from the result's `psbt` bytes (not `decodepsbt`'s
> `tx.weight`) + 2 + each input's witness), in thousandths of a sat/vB rounded

### 3.2 `design/SPEC_ui_refugium_wallet.md` §12.3, a new paragraph

Inserted after the paragraph that ends `include more coins manually").` (line 6283@a7ed491b) and before
"**Review.**" (line 6285@a7ed491b). There is no old text: the bytes check (bug hunt 2026-11-25 fix review r3 F1) is
specified today only in the code comment `build.rs:426-436@a7ed491b`. New:

> **The bytes check.** Before the Review shows, the result's `psbt` bytes (what is kept, saved and handed to the
> signer) must be the transaction Build asked for and `decodepsbt` described; Refugium does not read them only through
> the node's account. The bytes parse as a BIP 174 PSBT whose unsigned transaction has `locktime` 0 and spends
> `decodepsbt`'s `tx.vin` in order; every input's sequence is 0xfffffffd (`replaceable` true with no locktime); every
> input carries a `witness_utxo` whose amount is `decodepsbt`'s and `listunspent`'s for that output and whose script is
> `listunspent`'s `scriptPubKey` for that output; an input that carries `non_witness_utxo` has it be the transaction it
> spends, whose output at the input's `vout` is exactly the `witness_utxo`; an input's sighash type, when given, is
> SIGHASH_ALL (1), or SIGHASH_DEFAULT (0) only when its `witness_utxo` script is taproot (P2TR); and the outputs are
> `decodepsbt`'s, in order, by script and exact satoshis. When any of these fails, Build stops, no PSBT is kept, and
> the screen shows T-VM-35 (`SPEC_variants_move_in.md` VM-11). A `listunspent` entry with no `scriptPubKey`, or whose
> `scriptPubKey` is not hex, makes `listunspent`'s result unreadable (the Balance read's text: "Bitcoin Core answered
> listunspent with an error: HTTP 200."). (Codex audit 2026-12-05 rwb-2.)

### 3.3 `design/SPEC_variants_move_in.md` VM-7 step 6 (lines 250-252@a7ed491b)

DECIDED (reason: the move-in builds through the same `fund`, so the new refusals reach it; the spec must say so).

Old:

> 6. `decodepsbt`, then two checks before step 2 shows: the decoded transaction's inputs are exactly the move set's
>    outpoints, and it has exactly one output, paying the target address. When either fails, Build stops, no PSBT is
>    kept, and step 1 shows T-VM-35 under the buttons.

New:

> 6. `decodepsbt`, then three checks before step 2 shows: the decoded transaction's inputs are exactly the move set's
>    outpoints, it has exactly one output, paying the target address, and the PSBT bytes pass the bytes check of
>    `SPEC_ui_refugium_wallet.md` §12.3. When any fails, Build stops, no PSBT is kept, and step 1 shows T-VM-35 under
>    the buttons.

rwb-3a has no spec sentence: the estimate's formula is specified only by the `estimate_vsize` doc comment
(`rate.rs:79-84@a7ed491b`), which changes in section 4.

## 4. Code delta (the builder writes it; the scratch diff that ran is `/scratch/cache/cx1205-rw-send/scratch-all.diff`)

`crates/refugium-view/src/send/build.rs`:
1. `Unspent` gains `spk: ScriptBuf` (doc: "`listunspent`'s `scriptPubKey`: the bytes check compares each input's
   `witness_utxo` script with it"). `unspent()` reads it as `ScriptBuf::from_hex(&text(e, "scriptPubKey")?).ok()?`
   (required, like `amount`).
2. `bytes_agree_at`: `tx.lock_time == LockTime::ZERO`; per input `txin.sequence == Sequence::ENABLE_RBF_NO_LOCKTIME`
   (0xfffffffd); `utxo.script_pubkey == coin.spk`; the sighash arm becomes `0 => utxo.script_pubkey.is_p2tr()`,
   `1 => true`, else false. The `bytes_agree` doc comment (`build.rs:426-436@a7ed491b`) lists the new conditions in
   the order of section 3.2, and the sighash comment says why 0 is taproot-only (BIP 341 SIGHASH_DEFAULT).
3. `fund`: `vsize` from the local bytes, `Psbt::deserialize(&psbt).ok().map(|p| p.unsigned_tx.weight().to_wu())`;
   delete `tx_weight` (`build.rs:490-494@a7ed491b`, then unused).

`crates/refugium-view/src/send/rate.rs`: `estimate_vsize`'s per-input term adds `41 * 4 + 1` (the witness's item-count
byte, which `max_weight_to_satisfy` leaves out); its doc comment says "per input 41 non-witness bytes plus its witness,
the witness's item count included".

## 5. New rows (the test function carries the row name)

| Row | File | What it pins |
|---|---|---|
| cx1205_rwb2_psbt_semantics_checked | `crates/refugium-view/tests/send.rs` | honest bytes keep the Review; explicit sighash 0 on P2WSH, locktime 500,000, sequence 0xffffffff, sequence 1 (a relative lock of 1 block) on the second input, a `witness_utxo` script that is not the coin's each give `[PSBT_CHECK_FAILED]` and no Review; a `listunspent` without `scriptPubKey` gives `["Bitcoin Core answered listunspent with an error: HTTP 200."]` and no Review |
| cx1205_rwb3_estimate_not_below_serialized | `crates/refugium-view/src/send/rate.rs` (`#[cfg(test)] mod tests`: `estimate_vsize` is private) | for 1 to 4 inputs the estimate is at least the vsize of a serialized transaction whose inputs carry the descriptor's worst-case witness |
| cx1205_rwb3_review_rate_from_local_psbt | `crates/refugium-view/tests/send.rs` | the fee line is "Fee: 0.00000364 sBTC (2.246 sat/vB)" (fixture bytes weigh 500 WU) whether `decodepsbt` reports 500, 4500, or no `tx.weight` |

The tests as they ran are in the scratch diff (section 4).

## 6. Tests that change (measured: section 7's run with the fix and the fixture change fails exactly these five)

- `send::rate::tests::confirm_fee_estimate_vsize_exact` (`rate.rs:142-147@a7ed491b`): re-pinned `[132, 211, 289,
  368]` -> `[133, 211, 290, 369]` (the grading's numbers; measured).
- `rate_fee_line` (`tests/send.rs:2006-2077@a7ed491b`): doc comment becomes `/// A Build of member (0, 0) whose one output carries \`desc\` and whose
  \`decodepsbt\` reports \`weight\` as \`tx.weight\`; the Review's fee line. The Review reads the weight from the PSBT bytes,
  not \`weight\` (cx1205 rwb-3b); the fixture bytes (1 input, a P2WPKH Pay to and a P2WSH change) weigh 500 WU.`
- The four `review_fee_line_*` rows get fixtures whose bytes carry the weight: each passes `Some(500)` (the bytes'
  weight, an honest node) and a fee that is Core's fee at the typed rate for the largest satisfaction at 500 WU, so
  each row keeps its meaning. Sizes measured by the code's own `vsize` and `max_weight_to_satisfy` (scratch print,
  `/scratch/cache/cx1205-rw-send/sizes.log`): OR_D any-time 162 vB, largest 170; OR_I 189 and 189; OR_D_PKH 160 and
  169. The old fixtures check out the same way (364 = 2 x 182 at 548 WU; 237 = 1.5 x 158 and 276 = 2 x 138 at 376 WU).
  - `review_fee_line_paid_rate_above_typed` (`:2082`): `Some(548), "0.00000364", "2"` -> `Some(500), "0.00000340",
    "2"`; expected `"Fee: 0.00000340 sBTC (2.098 sat/vB)"` (340000 / 162 = 2098.7, rounded down).
  - `review_fee_line_rate_is_typed_when_any_time_is_largest` (`:2091`): `Some(376), "0.00000237", "1.5"` ->
    `Some(500), "0.00000378", "2"`; expected `"Fee: 0.00000378 sBTC (2.000 sat/vB)"`. DECIDED: typed 2 replaces 1.5
    (reason: at 189 vB, 1.5 sat/vB is 283.5 sat, which Core rounds up to 284, giving 1.502; the row's meaning is that
    the paid rate equals the typed one, which needs a fee exactly typed x vsize).
  - `review_fee_line_range_two_any_time_parts` (`:2106`): `Some(376), "0.00000276", "2"` -> `Some(500), "0.00000338",
    "2"`; expected `"Fee: 0.00000338 sBTC (2.000 to 2.112 sat/vB, by the path that signs)"` (338000 / 160 = 2112.5).
  - `review_fee_line_omits_rate_when_not_computable` (`:2122`): the "no weight" case is removed (a missing `tx.weight`
    no longer makes the rate not computable; `cx1205_rwb3_review_rate_from_local_psbt` now pins that case); the other
    two cases pass `Some(500)` for `Some(548)`; doc comment drops "a missing `tx.weight`".
- Fixtures (no row's assertion changes): every scripted `listunspent` entry carries `"scriptPubKey":
  "0020" + "07" x 32` (the hex of `send_support::coin_script()`, the script every fixture PSBT's `witness_utxo` uses),
  inserted before `"parent_descs"`, at: `crates/refugium-view/tests/send_support/mod.rs:199` (`out_desc`),
  `tests/balance_support/mod.rs:117`, `crates/mr-gui/src/test_hooks.rs:266`, `crates/mr-gui/tests/create_6_9_help.rs:214`,
  `scp_create_finish.rs:551`, `variants_move_in_behaviour.rs:277`, `grid_behaviour.rs:206`,
  `screens_plan_behaviour.rs:568, 1975, 2577, 3329, 3484, 4757`, `send_behaviour.rs:126`, `round_screens.rs:201` (all
  `@a7ed491b`). Without it 107 rows fail on the fix (measured, `green-strict.log`); with it, none but the five above.
  DECIDED: `balance_support` and `test_hooks` get it too (reason: every scripted `listunspent` looks like Core's).

## 7. RED rows (run on unmodified origin/main `a7ed491b` with only the section 5 rows and the section 6 fixture change added)

Command (from the worktree root; cargo-env-standard-1124; `run.sh` = `. ~/bin/jobserver-env && env -u DISPLAY -u
WAYLAND_DISPLAY CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=line-tables-only CARGO_PROFILE_TEST_DEBUG=line-tables-only
build-at-const-path nix develop .# -c cargo nextest run --locked --no-fail-fast --build-jobs 6 -j 6 "$@"`):

    run.sh -p refugium-view -E 'test(/cx1205_rwb/)'

Output (`/scratch/cache/cx1205-rw-send/red-final.log`), each fails for the stated reason:

    FAIL refugium-view send::rate::tests::cx1205_rwb3_estimate_not_below_serialized
      panicked at crates/refugium-view/src/send/rate.rs:195:13:
      n=1: estimate 132 < serialized 133
    FAIL refugium-view::send cx1205_rwb3_review_rate_from_local_psbt
      panicked at crates/refugium-view/tests/send.rs:3220:5:
      assertion `left == right` failed: a tx.weight 4000 WU above the bytes'
        left: "Fee: 0.00000364 sBTC (0.313 sat/vB)"
       right: "Fee: 0.00000364 sBTC (2.246 sat/vB)"
    FAIL refugium-view::send cx1205_rwb2_psbt_semantics_checked
      panicked at crates/refugium-view/tests/send.rs:3202:5:
      "explicit zero sighash on P2WSH: (review shown, result) = (true, []), want (false, [\"Bitcoin Core built a transaction that does not match what this screen shows, so Refugium did not keep it. Nothing was saved.\"])",
      "locktime not the requested 0: (review shown, result) = (true, []), want (false, [<the same text>])",
      "sequence final, not the requested replaceable: (review shown, result) = (true, []), want (false, [<the same text>])",
      "sequence 1 on the second input (older(1) satisfiable): (review shown, result) = (true, []), want (false, [<the same text>])",
      "witness_utxo script not the selected coin's: (review shown, result) = (true, []), want (false, [<the same text>])",
      "listunspent entry without scriptPubKey: (review shown, result) = (true, []), want (false, [\"Bitcoin Core answered listunspent with an error: HTTP 200.\"])",
    Summary 3 tests run: 0 passed, 3 failed, 1434 skipped

The "control" case keeps its Review on both sides (it is not in the list).

GREEN (the section 4 scratch fix applied, same command): 3 tests run: 3 passed (`green-final.log`). With the fix and
the section 6 fixture change, the whole workspace (`run.sh --workspace`, `green-fixtures.log`): 2415 run, 2410 passed,
5 failed, the five of section 6 and no other; after their re-pins, `run.sh -p refugium-view` (`green-rv.log`): 1436
run, 1436 passed; then the three rows plus the re-pinned five and `send_build_psbt_*` (`green-rows.log`): 10 run, 10
passed. mr-gui was not changed after the workspace run. All logs are under `/scratch/cache/cx1205-rw-send/`. The
scratch changes were then removed; the worktree holds only this document.

## 8. Honest Core passes the new checks (the grading's gate)

Run with the section 4 scratch fix (scriptPubKey required) applied, on Bitcoin Core 31.1 fetched and SHA-256-checked
by the repo's own `ci/regtest/get-core.sh 31.1 /scratch/cache/bitcoin-core-cache`:

    . ~/bin/jobserver-env && build-at-const-path nix develop .# -c bash scripts/regtest.sh <cache>/run.tCsw2G/bitcoin-31.1/bin

    regtest: Core 310100: 25 of 25 rows passed

(log `/scratch/cache/cx1205-rw-send/regtest-green-310100.log`: Summary "25 tests run: 25 passed".) The rows that run
Build through `bytes_agree` on real Core 31.1 bytes and require the Review or the saved PSBT:
`regtest_send_psbt_member_inputs_only`, `regtest_send_everything_no_change` (send-all), `regtest_amount_strings_accepted`,
`regtest_send_change_stays_in_its_refuge` (each unwraps `v.review`) and `vm_regtest_move_in` (saves the move-in's PSBT,
so `sweeps_to` passed). So Core's honest `walletcreatefundedpsbt` with `"locktime": 0` and `"replaceable": true` gives
locktime 0 and every sequence 0xfffffffd, its `listunspent` gives `scriptPubKey`, and its `witness_utxo` scripts equal
it. The grading names 13 real-Core rows; this run is the repo's whole Core 31.1 set (`EXPECT_310100=25` in
`scripts/regtest.sh`), which contains them. The builder re-runs it on the head (the nightly `regtest` CI job runs the
same script).

## 9. Coverage map (ruling or spec sentence -> row)

| Ruling / sentence | Row |
|---|---|
| §12.3 bytes check: locktime 0 | cx1205_rwb2_psbt_semantics_checked "locktime not the requested 0" |
| §12.3 bytes check: every sequence 0xfffffffd | cx1205_rwb2_psbt_semantics_checked "sequence final, not the requested replaceable", "sequence 1 on the second input (older(1) satisfiable)" |
| §12.3 bytes check: `witness_utxo` script is `listunspent`'s `scriptPubKey` | cx1205_rwb2_psbt_semantics_checked "witness_utxo script not the selected coin's" |
| §12.3: a `listunspent` entry without `scriptPubKey` is unreadable | cx1205_rwb2_psbt_semantics_checked "listunspent entry without scriptPubKey" |
| §12.3 bytes check: sighash 0 only for taproot | cx1205_rwb2_psbt_semantics_checked "explicit zero sighash on P2WSH" |
| §12.3 bytes check: honest bytes keep the Review | cx1205_rwb2_psbt_semantics_checked "control"; the 25 Core 31.1 regtest rows (section 8) |
| §12.3 Review: weight from the `psbt` bytes | cx1205_rwb3_review_rate_from_local_psbt; the four `review_fee_line_*` rows |
| VM-7 step 6: the bytes check refuses the move-in | the existing `vm_build_psbt_bytes_lie_stops` (same `bytes_agree`, now with the new conditions) and section 8's `vm_regtest_*` row |
| rwb-3a: the estimate counts the witness's item count | cx1205_rwb3_estimate_not_below_serialized; confirm_fee_estimate_vsize_exact |

## 10. Gate

The repo's full CI on the head (`ci/` jobs: fmt, clippy `-D warnings` including the `test-regtest` features, the
workspace nextest run, the doc checks), plus `scripts/regtest.sh <Core 31.1 bin dir>` (25 of 25) as in section 8.
`tx_weight`'s removal keeps clippy's dead-code lint clean.

## 11. FOLLOWUPS

None proposed. The grading routed rwb-2, rwb-3a and rwb-3b to this FIX; the triage's two proposed lines
(`cx1205-rwb2-psbt-semantics`, `cx1205-rwb3-fee-weight`) are not filed, because this document tracks them.

## 12. Not in this FIX

Taproot inputs (From lists only `wsh(` members, MD23-17; the sighash-0 rule names taproot only so the check is right if
that changes). Any other rwb item (rwb-1 and rwb-4 have their own FIXes).
