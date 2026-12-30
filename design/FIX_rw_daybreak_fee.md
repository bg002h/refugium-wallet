# FIX_rw_daybreak_fee: the Review shows a paid fee rate only when it is measured from this payment's own coins and paths

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14.
- Base: refugium-wallet `origin/main` at `e20d6b2d` ("Merge pull request #310 ..."). Line numbers below are at that commit.
- Source that binds: coordinator `agent-reports/grade-daybreak-rw-1214.md`: "Final grades" (RW-04, RW-05, RW-06, RW-07),
  "Ruling on wrong data", "S-FEE", "PR plan" row 6 (`rw-2`), "Proposed FOLLOWUPS lines". Triage: coordinator
  `agent-reports/triage-daybreak-rw-a-1214.md` (rows RW-04..RW-07).
- Code source: the external audit's current layer `rw-current.patch` (sha256 `4045bb3d...2bb9`,
  `/scratch/code/codex-tmp/daybreak-2026-12-13/integration-2026-12-14/delivery/patches/`). Only the hunks named in section 4
  are taken. Everything else in that patch belongs to other rows (rw-1, rw-3, rw-4, rw-5, rw-7) and is NOT part of this fix.

## 0. Track

Small-fix (grade PR plan row 6). No flag, no command, no new holder text. One holder-visible behaviour changes: in three
more cases the Review's fee line shows the existing no-rate form. One spec sentence changes (S-FEE).

Review class **B** (funds path), computed: `coordinator/scripts/review-class.sh` on a temporary commit of exactly the
section 4 and 5 hunks (`57192cdf`, never pushed, reset afterwards) printed:

    B funds path (2 files):
      crates/refugium-view/src/send/build.rs
      crates/refugium-view/src/send/rate.rs
    D tests/docs/evidence (3 files):
      crates/refugium-view/tests/screens_plan.rs
      crates/refugium-view/tests/send.rs
      design/SPEC_ui_refugium_wallet.md
    REVIEW: s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors.

The grade's class is "B computed; B+A". The A lens covers the fee line the holder reads; no text string changes.

## 1. The items (all open on `e20d6b2d`; the RED rows of section 6 fail there)

| id | grade | FOLLOWUPS | defect on `e20d6b2d` |
|---|---|---|---|
| RW-04 | I | `rw-fee-rate-node-binding` (line 8783, M to I) | `send/build.rs:775` hands every `listunspent` `desc` to the rate estimate, without checking that the descriptor produces that coin's script. A node whose `desc` describes a different script makes the Review state a rate the payment does not pay. |
| RW-05 | I | `rw-fee-rate-wsh-only` (8782, M to I) | `send/rate.rs:27-29` `input_weight` sizes any descriptor (`sh(wsh(..))`, `sh(..)`, `pkh`, `wpkh`) as if it were native P2WSH, with no scriptSig. The rate shown is above the paid one. |
| RW-06 | I | `rw-fee-rate-action-no-label` (8784, M to I) | `send/rate.rs:65-77` `shown` returns one value when the any-time part count is 0. The action panels (`action/mod.rs:572-585`) pass 0 when the source wallet's label is not available (`unwrap_or_default`). Then one value shows where a range may apply. |
| RW-07 | N (FALSE POSITIVE, coverage) | `rw-bughunt-1125-psbt-fail-closed-rows` (9127, N) | No defect. No row pins the fail-closed reads of a missing, negative or exponent `walletcreatefundedpsbt` `fee` or of a `decodepsbt` input with only `non_witness_utxo`. |

RW-07 stays in this PR. It is a test-only row in `tests/send.rs` beside the Build rows this PR already edits, it guards the
same Build job, and it closes FOLLOWUPS line 9127 (grade "Astra's test row as is", closed by rw-2). It does not go RED on
`e20d6b2d`: the refusals it pins already exist. Section 6.2 shows its teeth by two plants instead.

The grade rules all three fee readouts wrong data ("Ruling on wrong data"): the Review states the rate as fact, and Brian
asked for exactly that figure ("show actual fee rate too", 2026-11-20). RW-04, RW-05 and RW-06 stay Important.

## 2. What the holder sees

The Send Review (UI §12.3) and the action panels' step 2 Review (SP-11 and VM-7, which reuse "the built Review lines")
show one fee line. Its three forms exist today and none of them changes:

- `Fee: <fee> sBTC (<rate> sat/vB)`
- `Fee: <fee> sBTC (<typed> to <rate> sat/vB, by the path that signs)`
- `Fee: <fee> sBTC` (no rate)

After the fix the third form, with no rate, also shows when:
1. an input's `desc` does not produce that input's script (RW-04);
2. an input's `desc` is not a native `wsh(` descriptor (RW-05);
3. the any-time part count is 0, for example an action panel whose source wallet's label is not available (RW-06).

The exact fee is unchanged in every case. No WORDING_REVIEW row: no wording is added or changed.

Observation for the reviewer, not a change here: the no-rate form says nothing about why the rate is missing. That is
today's spec'd form (D23-7 STOP 2 and §12.3) and S-FEE keeps it.

## 3. Spec delta (S-FEE; exact, from the grade)

`design/SPEC_ui_refugium_wallet.md` §12.3 Review, line 6307. Replace the sentence

    When an input has no `desc` or no such path can be planned: "Fee: <fee> sBTC".

with

    When an input has no `desc`, an input's `desc` is not a native `wsh(` descriptor or does not produce that input's script, the From
    member's label has no part that ends ` any time`, or no such path can be planned: "Fee: <fee> sBTC".

Keep the rest of line 6307 unchanged: the parenthesis "(Brian 2026-11-20, "show actual fee rate too"; ...)" follows on
the same line. Wrap it as the spec wraps, at about 120 columns. No other spec, plan or TRACE file changes. The action
panels' Reviews take this rule through SP-11 and VM-7 ("the built Review lines").

## 4. Code delta (the builder writes it; the scratch diff that ran is `/scratch/cache/fix-rw-daybreak-fee/logs/intended.diff`)

Take these hunks of `rw-current.patch` and no others:

- `crates/refugium-view/src/send/rate.rs`: all three hunks (patch lines 1559-1637).
  - `input_weight` returns `None` unless the parsed descriptor is `Descriptor::Wsh` (RW-05).
  - `shown` returns `None` when `any_time_parts == 0` (RW-06).
  - The two unit rows of section 5.
  - `estimate_vsize` (step 1's fee estimate) calls `input_weight_of` directly, so it is unchanged.
- `crates/refugium-view/src/send/build.rs`: ONLY the `let descs` part of the hunk at patch line 1438 (`@@ -772,12 +793,23 @@`).
  - Each `mine` entry keeps its `desc` only when the parsed `Descriptor<DefiniteDescriptorKey>` has a `script_pubkey()` equal
    to that entry's `spk` (the `listunspent` `scriptPubKey`); otherwise that input is `None`, so `vsize` is `None` (RW-04).
  - `bytes_agree` already binds `spk` to the PSBT input's `witness_utxo` script.
  - Do NOT take that hunk's `lock_height` argument to `bytes_agree`, or any other build.rs hunk: `reached_height`,
    `owner_heir_shape`, `lock_height` and the locktime doc are RW-02 (rw-7).
- Update the doc comments of `input_weight`, `vsize` and `shown` to state the new `None` cases. Code comments are the
  builder's wording.

## 5. Rows (the test function carries the row name)

New:

| row | file | asserts |
|---|---|---|
| `paid_rate_needs_native_wsh_on_every_input` | `src/send/rate.rs` tests | `vsize` is `Some` for a native `wsh(..)` input, and `None` when a second input is `sh(wsh(..))`, `sh(pk(..))`, `pkh(..)` or `wpkh(..)` (each parses). |
| `paid_rate_needs_path_information` | `src/send/rate.rs` tests | `shown(300, Some(100), 2000, 0)` is `None`; with 1 part `One(3000)`; with 2 parts `Range { typed: 2000, paid: 3000 }`. |
| `review_hides_rate_for_another_coin_script` | `tests/send.rs` | A Build whose coin's `desc` (`RATE_OR_D`) does not produce the coin's script gives the same fee line as a coin with no `desc`. |
| `send_build_requires_readable_fee_and_witness_amount` | `tests/send.rs` (after `send_build_psbt_checked`) | Missing, negative and exponent `fee` each give "Bitcoin Core answered walletcreatefundedpsbt with an error: HTTP 200."; a `decodepsbt` input with only `non_witness_utxo` gives "Bitcoin Core answered decodepsbt with an error: HTTP 200."; no Review and no Save in any case (RW-07). |

`tests/send.rs` hunks: both, patch lines 1833-1990. `rate.rs` rows: inside the rate.rs hunk above.

## 6. RED rows and plants (run on `e20d6b2d` with only the section 5 rows and the section 7 fixture changes added)

### 6.1 RED

Command (from the worktree, cargo environment per coordinator `briefs/cargo-env-standard-1124.md`):

    . ~/bin/jobserver-env && build-at-const-path nix develop .# -c cargo nextest run --locked -p refugium-view --build-jobs 6 -j 6 --no-fail-fast -E 'test(=review_hides_rate_for_another_coin_script) | test(=send::rate::tests::paid_rate_needs_native_wsh_on_every_input) | test(=send::rate::tests::paid_rate_needs_path_information) | test(=send_build_requires_readable_fee_and_witness_amount)'

Result, rc=100:

    FAIL refugium-view send::rate::tests::paid_rate_needs_path_information
      left: Some(One(3000))
     right: None
    FAIL refugium-view send::rate::tests::paid_rate_needs_native_wsh_on_every_input
      left: Some(201)
     right: None
    FAIL refugium-view::send review_hides_rate_for_another_coin_script
      left: "Fee: 0.00000364 sBTC (2.246 sat/vB)"
     right: "Fee: 0.00000364 sBTC"
    PASS refugium-view::send send_build_requires_readable_fee_and_witness_amount
    Summary 4 tests run: 1 passed, 3 failed

### 6.2 RW-07's plants (the builder repeats them, then reverts)

Plants on the section 4 tree, each run with `-E 'test(=send_build_requires_readable_fee_and_witness_amount)'`:

- P1, `send/build.rs:755-758`: the `fee` read's `.ok_or(unreadable(Method::WalletCreateFundedPsbt))?` becomes `.unwrap_or(0)`.
  Result: rc=100, the row FAILS at `tests/send.rs:1002`.
- P2, `send/build.rs:411` (`decoded_amounts`): an input with no `witness_utxo` amount reads as 0 instead of making the
  list `None`. Result: rc=100, the row FAILS with `non_witness_utxo only`. Left is "Bitcoin Core built a transaction that
  does not match what this screen shows, so Refugium did not keep it. Nothing was saved."; right is "Bitcoin Core answered
  decodepsbt with an error: HTTP 200.".

### 6.3 GREEN

- The section 6.1 command on the section 4 tree: all 4 rows PASS.
- `cargo nextest run --locked -p refugium-view` on the section 4 tree without the section 7 change: 1442 run, 1441 passed,
  1 failed, `scpp_action_step2_fee_rate`. That is the test that changes (section 7).
- Regtest, Core 31.1, `scripts/regtest.sh` (Core from `ci/regtest/get-core.sh 31.1`, SHA-256 checked) on the section 4
  and 5 tree: rc=0, "regtest: Core 310100: 25 of 25 rows passed".
  - `regtest_send_change_stays_in_its_refuge` (`tests/regtest_send.rs:402`) PASS. It requires the
    `(<rate> sat/vB)` form from real Core replies (lines 446-471).
  - So an honest node's `listunspent` `desc` produces the coin's script, and RW-04's binding keeps the rate for it.

## 7. Tests that change (measured: section 6.3's run fails exactly this one without it)

- `tests/screens_plan.rs` `scpp_action_step2_fee_rate` (line 4950): its fixture coin's `desc` did not produce the coin's
  script. It now binds the coin's `scriptPubKey` and the PSBT input's `witness_utxo` script to the descriptor's script.
  The asserted line `Fee: 0.00000209 sBTC (1.595 sat/vB)` is unchanged. Take the hunks at patch lines 1783 and 1809 only;
  the hunk at 1746 (`scpp_recheck_drops_receive_when_balance_rules_it_out`) is rw-4's.
- `tests/send.rs` helper `rate_fee_line` (line 2010) becomes a wrapper of `rate_fee_line_for_script(.., matches_coin)`. That
  helper binds the coin script and the PSBT bytes' `witness_utxo` script to the `desc` when `matches_coin` is true. Every
  existing caller (`review_fee_line_*`, `cx1205_rwb3_review_rate_from_local_psbt`) keeps its asserted line.

## 8. Holder-visible screens and the drivers (journey CI rule)

Changed: the fee line of the Send Review and of the action step 2 Review, in the three cases of section 2. Nothing else.

Grep on `origin/main` `e20d6b2d`, run:

    git grep -n -i 'sat/vB\|"Fee:\|Fee: \|fee rate\|fee_rate\|by the path' origin/main -- scripts ci

Hits: `ci/fresh-recovery/issue_cli.py:230` (`"fee_rate=2",`, an mr CLI argument) and `scripts/visible_wallet_journey.py:246`
(`self.field("Fee rate", "2")`, types the field). Neither reads the fee line.
- `visible_wallet_journey.py` presses "Review and check" (:209) and "Save unsigned PSBT…" (:248) and reads `unsigned.psbt`.
- `scripts/offline-sitting-journey.py`, `scripts/offline_sitting_gui.py`, `scripts/recovery-drill.sh`,
  `scripts/creator-sheet-drill.sh`, `scripts/regtest.sh` and `ci/regtest/`: no hit.

Expected driver result: unchanged, every driver passes as on `e20d6b2d`. The one CI row that reads the fee line,
`regtest_send_change_stays_in_its_refuge`, passes (section 6.3). No mr `crates/` change and no launcher change, so no helper
re-pin and no drill or fresh-recovery run is owed by this PR.

## 9. Coverage map (ruling or spec sentence -> row)

| ruling / sentence | row |
|---|---|
| S-FEE "an input's `desc` ... does not produce that input's script" (RW-04) | `review_hides_rate_for_another_coin_script`; `regtest_send_change_stays_in_its_refuge` (honest Core keeps the rate) |
| S-FEE "an input's `desc` is not a native `wsh(` descriptor" (RW-05) | `paid_rate_needs_native_wsh_on_every_input` |
| Action Step 2 only, no path ending in ` any time` (RW-06). Send cannot select this source. | `paid_rate_needs_path_information` (count 0) |
| S-FEE "has no `desc`" and "no such path can be planned" (unchanged) | `review_fee_line_omits_rate_when_not_computable` (existing) |
| one value and range forms unchanged | `review_fee_line_paid_rate_above_typed`, `review_fee_line_range_two_any_time_parts`, `paid_rate_needs_path_information` (counts 1, 2), `scpp_action_step2_fee_rate` |
| RW-07 fail-closed reads | `send_build_requires_readable_fee_and_witness_amount` + plants P1, P2 |

## 10. Gate

Full CI for rw (`receipt = full`), on the PR head:

    BUILD_GATE_REPO=refugium-wallet bash <coordinator>/scripts/build-gate.sh <worktree> origin/main

(the `[refugium-wallet]` section of `coordinator/scripts/build-gate.conf`: fmt, clippy, nextest, doc tests, xvfb tests,
w38 diag, clippy for mr-gui-ui, the deny, codec and unwrap-deny checks and their self-tests, run-decision, code-docs,
clippy-regtest, the two no-regtest guards, and mutation, which prints SKIP while it is paused). Then `gate-receipt.sh check` exits 0 on the head. Also run
`scripts/regtest.sh` on Core 31.1 (section 6.3): 25 of 25. The regtest job is nightly in CI, so it is run by hand here.

Measured by this author on temporary commit `57192cdf` (the section 4 and 5 hunks on `e20d6b2d`): `build-gate.sh` exit 0. Its summary:
`PASS` toolchain 1.92.0, fmt, clippy, nextest ("2403 tests run, 2403 passed (6 slow), 26 skipped"), doc-tests, xvfb-tests,
w38-diag, clippy-gui-ui, deny-self-test, codec-check, codec-check-self-test, unwrap-deny, unwrap-deny-plant,
run-decision-test, code-docs, clippy-regtest, no-regtest-in-release and no-regtest-dep;
`SKIP mutation (paused until 2099-12-31, Brian 2026-12-04: not incomplete)`. Not run here: the Windows and macOS jobs. The
builder's head needs its own run; this one only shows that the intended hunks pass.

## 11. Proposed FOLLOWUPS lines (listed only; direct-pushed to rw `design/FOLLOWUPS.md` after this PR merges, `<merge>` = the merge sha)

    - [rw-fee-rate-wsh-only] status=closed@<merge> grade=I kind=funds owner=none filed=2026-11-21 src=agent-reports/review-rw159-classb-s1.md#m1 repo=rw :: send/rate.rs input_weight sizes non-wsh descs (sh, sh(wsh), pkh, wpkh) without their scriptSig, so a non-wsh listunspent desc shows a rate above the paid one; return None unless Descriptor::Wsh. (2026-12-14: Daybreak RW-05, graded I as wrong data; fixed by rw-2, FIX_rw_daybreak_fee.md.)
    - [rw-fee-rate-node-binding] status=closed@<merge> grade=I kind=funds owner=none filed=2026-11-21 src=agent-reports/review-rw159-classb-s1.md#m2 repo=rw :: Review's paid rate trusts node-said listunspent desc and decodepsbt tx.weight and never checks the input count; bind each desc's script_pubkey to the PSBT input's witness_utxo, take the weight from the PSBT bytes, and drop the rate on any mismatch. (2026-11-25: since 89adaae the PSBT bytes are parsed locally and bound to decodepsbt's vin, input amounts and outputs (bug hunt r3 F1), so the input count is checked; the weight and the desc are still the node's.) (2026-12-14: Daybreak RW-04, graded I as wrong data; the weight was already read from the PSBT bytes (cx1205); fixed by rw-2, FIX_rw_daybreak_fee.md.)
    - [rw-fee-rate-action-no-label] status=closed@<merge> grade=I kind=ux owner=none filed=2026-11-21 src=agent-reports/review-rw159-classb-s1.md#m3 repo=rw :: action/mod.rs Step2 any_time falls back to empty and the fee line then shows one value where a range may apply; built_rate should return None when any_time_parts is 0. (2026-12-14: Daybreak RW-06, graded I as wrong data; fixed by rw-2, FIX_rw_daybreak_fee.md.)
    - [rw-bughunt-1125-psbt-fail-closed-rows] status=closed@<merge> grade=N kind=test owner=none filed=2026-11-25 src=coordinator/agent-reports/bughunt-2026-11-25-refugium-wallet-review-r3.md#n3 repo=rw :: no row asserts the fail-closed parses of a missing, negative or exponent walletcreatefundedpsbt fee (Unreadable) or of a decodepsbt input carrying only non_witness_utxo (Unreadable); all fail closed by construction (sats, decoded_amounts). Bytes whose input lacks witness_utxo now have a row (send_build_psbt_bytes_checked). (2026-12-14: row send_build_requires_readable_fee_and_witness_amount, Daybreak RW-07, rw-2.)

No new open line.

## 12. Not in this FIX

- RW-02's `after()` locktime (`reached_height`, `lock_height`) and the fee range R2c: rw-7, which builds on this rate.rs.
- Any other hunk of `rw-current.patch`.
- `estimate_vsize` (step 1's fee estimate): unchanged; it sizes the wallet's own descriptor, not a node's `desc`.
