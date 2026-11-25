# refugium-wallet final review (Fable): claude/project-thread-utm1aa at f4355d4

Base: merge-base with origin/main = `4c15de8`. Reviewed `4c15de8..f4355d4` (11 commits). The docs-only commit `9d0c30c` (r4 fold) landed on top during the review and is ignored, except where its FOLLOWUPS text is corrected below.

**Counts: 0 Critical, 1 Important, 2 Minor, 1 Nit.** One logged item (r4 M2) has a wrong premise and is corrected in its own section; it is not counted again.

Verdict: do not open as it stands. F1 is a one-line fix plus one test row, and I ran both.

## Findings

### F1 (Important): Send binds the paid output to the node's `validateaddress` reply, not to the Pay to the user typed

- **Where.** `crates/refugium-view/src/send/build.rs:575-580` (`pay` is taken from `validateaddress`'s `address` field) and `:630` (`b.pays(&pay, …)`).
- **What happens.** Every other target in this PR is bound to something the node does not control: the change and the sweep target to mr's own derivation, the amount to the typed Amount. Pay to is the exception. `pays` compares the output's script with `pay`, and `pay` is whatever string the node returned from `validateaddress`. The typed text (`call.pay_to`) is used only as a fallback when that field is missing.
- **Failure scenario.** The user types address X. A lying node answers `validateaddress` with `{"isvalid": true, "address": Y}`, builds a PSBT paying Y, and describes it honestly in `decodepsbt`. `bytes_agree`, `spent_matches`, `balances` and `pays` all pass. The Review is kept, Save is offered, and the saved bytes pay Y.
- **Reproduced.** A scratch test in a throwaway copy of the tree (not committed, since removed): Pay to typed `PAY`, `script_validate(&sc, FOREIGN, true)`, PSBT and decode paying `FOREIGN`. Result: `review=Some(...)` with the first output line `tb1qcx9z…hrp: 0.00150000 sBTC`, `save=Some("Save unsigned PSBT…")`. Log: `/tmp/claude-0/-home-user/efb9fedd-ab0a-5019-871b-00d31aeaaeb6/scratchpad/fable-probe.log`.
- **What limits it.** The Review does show Y, so the screen and the saved bytes agree. The loss needs a user who does not re-read the address on the Review against the Pay to field above it. That is why this is Important and not Critical.
- **Why it still matters.** It is the same class as r3 F1, which was graded Important: a check that reads the node's account in place of an independent value. The on-screen text for a refused build says the transaction "does not match what this screen shows", which a user will take to cover Pay to.
- **Why the indirection is no longer needed.** `validateaddress`'s form was used in `456fd35` so that a bech32 address typed in capitals still matched as a string. Since `89adaae` the comparison is by script (`same_address`), and `script_of` parses capitals itself.
- **Fix (verified).** Call `b.pays(&call.pay_to, call.amount, change.as_deref())` and delete `pay`. With that change in the throwaway copy, `send` gave 61 passed, 0 failed: the scratch row passes and so does the existing capitals case in `send_build_psbt_checked`. Log: `/tmp/claude-0/-home-user/efb9fedd-ab0a-5019-871b-00d31aeaaeb6/scratchpad/fable-probe-fix.log`. Add the scratch row as a permanent case (the node's `validateaddress` naming another address, PSBT and decode paying it: refused).

### F2 (Minor): the PR body states the Pay to binding more strongly than the code holds

Follows from F1; fixing F1 makes both statements true.

- **Findings table, wallet#3 row.** "Its one non-change output must pay Pay to" is false against a lying node: it must pay what `validateaddress` returned.
- **"What a lying node can and cannot do after r3".** The "It can no longer" list is literally true (it speaks of what the Review shows), but the "It still can" list omits the substitution above. As written the section reads as a complete account, and it is not.

### F3 (Minor): FOLLOWUPS `rw-bughunt-1125-real-core-psbt-row` (added in `9d0c30c`) states a false fact

- **Where.** `design/FOLLOWUPS.md`, the r4 M2 entry: "no regtest row runs Build".
- **What is true.** `crates/refugium-view/tests/regtest_send.rs` has four `#[ignore]`d rows that run `send::run_build` against a real Bitcoin Core, save the PSBT and decode the saved file (`regtest_send_psbt_member_inputs_only`, `regtest_send_everything_no_change`, `regtest_amount_strings_accepted`, `regtest_send_change_stays_in_its_refuge`). `regtest_variants.rs` runs the action round the same way. See the next section for what to do with them.
- **Fix.** Reword the entry: the rows exist and were not run for this PR.

### F4 (Nit): the pin comment and PR body describe the mr-codec move as security fixes only

- **Where.** `Cargo.toml:43-48` and the X3 row of the PR body.
- **What.** `2c67cebf..25051a06` is 158 commits. Besides the fixes listed, it brings E100 (retired cards count for the heir tests), E103 (any opening of the thief's keys is urgent), `export --next` filling from shape 0, and a rewrite of `sitting/sealed.rs` (`seal`/`open`/`plate_digest` removed, `pack_public`/`open_public` added).
- **Effect on the wallet.** None found. The wallet uses only `public_data_hash` and `format_hash` from that module, and both are unchanged byte for byte.

## Correction to a logged item: real-Core coverage is a merge gate, not a test to write

r4 M2 graded this Minor on the premise that no row exists. The rows exist (F3). What is missing is a run.

- **State.** `bytes_agree` has only ever seen PSBTs made by rust-bitcoin 0.32. CI's `regtest` job is nightly-only (`.github/workflows/ci.yml:481-492`), so the PR's own CI run will not exercise it against Core, and "a red nightly run gates nothing".
- **Risk.** If real Core output trips a check, every Send, Refresh the wait, Move forward and move-in on `main` shows `PSBT_CHECK_FAILED`. That fails closed: no funds move, but the wallet cannot spend.
- **My reading.** It should pass. For a watch-only descriptor wallet's `wsh` input, Core's `FillPSBT` sets `non_witness_utxo` from the wallet transaction and `witness_utxo` from the same output, writes no sighash field, and prints lower-case txids. I could not run it: there is no `bitcoind` here.
- **Action.** Before merge, dispatch the `ci` workflow on this branch with `full: true`, or run `scripts/regtest.sh <core-bin-dir>` locally. This is one run, not new code.

## What I checked and found sound

- **Bytes binding.** Read `bytes_agree_at` (`build.rs:447-484`) against every producer of `Built`: Send amount mode and Send everything (`build.rs:630`), Refresh and Move forward (`action/job.rs:196`), move-in (`action/job.rs:294`). `fund` has no other caller. The bytes kept in `Built.psbt` are the bytes parsed, and `save` writes those same bytes (`send/mod.rs:1141`, `action/mod.rs:654`).
- **Change position lies.** In amount mode the outputs are partitioned by the node's `changepos`, but the paid one must be at Pay to for exactly Amount and the change one at mr's cross-checked address, so mislabelling gains nothing.
- **Sweep targets.** Refresh, Move forward and move-in compare against the address mr derived and Core agreed on, not a node string.
- **Exact satoshis.** `balance::amount::sats` parses digits only, at most 8 decimals, with checked arithmetic; no float. All sums are `checked_add`/`checked_sub`.
- **Stale results.** `edit_pay_to`, `edit_amount`, `edit_fee` and `set_everything` are refused while building and call `changed()` otherwise. A build that ends in Mismatch replaces an earlier kept Review (it does not go through `keep_beside`). `finish_build` still drops a result for a reopened Send.
- **Stranding.** Mismatch gives a text result in Send and in the action round with `step2` unset; the job lock is returned first in both, so Build or Continue can be pressed again.
- **wallet#1.** `finish_first_address` returns the node lock before either drop. The stamp's digest is the same field the check reads (`m.view.digest`, via `finish_source`), so an own result cannot be dropped by a format difference; the positive rows confirm it.
- **X3.** `25051a06` is the tip of mnemonic-refugium `origin/master` on its first-parent line in the local checkout. Its workspace patches miniscript to `ff4732e5`, equal to the wallet's. `Cargo.lock` changes only `md-codec` and `mr-codec` (plus `getrandom` in mr-codec's dependency list, already locked).
- **Fixture data as real.** No `src` change touches the dashboard or wizard fixture routes.
- **Vacuous tests.** The lying cases keep `decodepsbt` honest and vary only the bytes, each breaking one condition; the honest cases are kept alongside. I did not re-run the author's mutations.

## Tests run

From the real checkout (at `9d0c30c`, code identical to `f4355d4`), `CARGO_INCREMENTAL=0 cargo test --locked --offline -j 2 --no-fail-fast -p refugium-view`:

| Test file | Passed | Failed |
|---|---|---|
| `send` | 60 | 0 |
| `screens_plan` | 115 | 0 |
| `variants_move_in` | 63 | 0 |
| `create_6_9` | 52 | 0 |

These match the PR body. Not run: mr-gui (memory), the `#[ignore]`d regtest rows (no Core), clippy, fmt, the doc job.

## One thing I did to the build directory

My scratch copy shared `/home/user/refugium-wallet/target`. Cargo gave the copy's `refugium-view` and `refugium-node` the same artifact hashes as the real checkout, so for a few minutes the real target held a library built from my modified `build.rs` and a `send` binary containing my scratch test, and cargo treated them as fresh. I deleted the six affected fingerprint directories and rebuilt from the real checkout; the table above is from that rebuild, and the `send` binary no longer lists the scratch test. Side effect: the next `cargo test` there will relink the other dependents of `refugium-view` (the remaining refugium-view test binaries and mr-gui's). The working tree itself was never touched.
