# refugium-wallet fix branch review r1

**Scope.** I reviewed `claude/project-thread-utm1aa` at 6681bec, diffed against the merge base 4c15de8 (4 commits: 71a2306, 22e579a, 456fd35, 6681bec). The work was read-only.

**Verdict.** 0 Critical, 0 Important, 5 Minor, 2 Nit. All three findings are fixed. I found no false acceptance and no false refusal of an honest Core PSBT.

## Tests I ran
I used `CARGO_INCREMENTAL=0 cargo test --locked -j 2 -p refugium-view --test create_6_9 --test send --test screens_plan`.
- create_6_9: 52 passed. send: 114 passed. screens_plan: 59 passed. Nothing failed.
- These new rows passed by name: `c69p_d_first_address_of_another_card_dropped`, `c69p_d_first_address_stale_generation_dropped`, `c69p_d_held_inputs_refuse_foreign_record`, `send_build_psbt_checked`, `scpp_continue_psbt_checked`.
- The log is at /tmp/claude-0/-home-user/efb9fedd-ab0a-5019-871b-00d31aeaaeb6/scratchpad/rw-review-tests.log.

**The mr-gui tests did NOT run here.** The `mr-gui-ui` crate was killed for lack of memory (rustc SIGKILL) while it compiled. That happened twice, at `-j 2` and at `-j 1`, on a 15 GB box. So these four tests, which use the changed fixtures, were not run by me:
- `send_behaviour::send_screen_builds_and_saves`
- `screens_plan_behaviour::scpp_walk_refresh`
- `screens_plan_behaviour::scpp_walk_move_forward`
- `screens_plan_behaviour::scpp_send_texts_on_screen`

They stay for the final full-suite run.

## Q1. Is each finding fixed?

### wallet#1: fixed
- **The fix.** `finish_first_address` (`crates/refugium-view/src/create/first_address.rs:349-360`) now drops a result in two cases. The first is a generation mismatch. The second is a card digest that differs from `m.view.digest`. The digest is the same value `finish_source` gives (`create/mod.rs:4746`), and `held.digest` is copied from it. The check on the chosen wallet (k, e) is kept after these two.
- **The node lock.** `node.finish_job(ticket, end)` still runs before any early return, so the lock is always given back. Both new rows assert `node.running() == None`.
- **The tick.** `set_first_address_tick` accepts a tick only when `m.late.first` is Ready (`first_address.rs:270-277`). A dropped result never sets `first`, so no tick can be accepted.
- **Paths.**
  - Generation moves only at `create/mod.rs:919`, together with `clear_card()`. So any step 1-3 edit, a switch between Build my own and the preset, or a key edit already removes the Minted card. The result would be dropped anyway (`minted` is None).
  - A draft that is loaded gets `self.generation + 1` (`draft.rs:368`).
  - A re-mint cannot run while the job holds the node lock.
  - Back and forward navigation changes neither the generation nor the card. The result is valid then, and it is kept.
- **Can the drop discard a valid result?** In theory: the same card is reopened at another generation, and its result is dropped. That only costs another press, so it fails safe.
- **The opposite coincidence.** A reopened model could reach the same generation with the same digest. It then holds the same card with the same (k, e), so the address is the same and correct. The digest check is what matters across models, since `end_item` resets the generation to 0 and the replay bumps it again.

### wallet#3: fixed, and the checks are correct
**Refresh and Move forward** (`action/job.rs:193-197`) and **the move-in** (`:293-295`) now use `Built::sweeps_to(address)` (`send/build.rs:116-118`). It requires:
- `spent_matches`;
- exactly one output;
- that output's address equal to the address mr and Core agreed on;
- that output not marked change.

**Send** (`send/build.rs:124-142`, called at `:525`) uses `pays`:
- `spent_matches` must hold.
- **With an amount:** exactly one non-change output, to `pay`, at exactly `amount` integer sats. There is at most one change output, and it must equal the cross-checked change address.
- **Send everything:** exactly one output, to `pay`, not change.

**Inputs.** `decoded_vin` compares `tx.vin` with the given outputs as sorted lists (`:740-745`).
- A duplicate, extra or missing input changes the length or the content, so it is refused.
- Honest Core with `add_inputs` false always spends every preset input, so honest PSBTs pass.

**Amounts.** They are compared as integer sats parsed from Core's decimal text (`sats`). No float is used.

**Address normalisation.**
- Pay to is compared in the form `validateaddress` returns (`:470-474`). Core gives `EncodeDestination`, which is lowercase bech32, the same encoder `decodepsbt` uses. So a Pay to typed in uppercase bech32 is accepted, and base58 stays case-exact.
- A different encoding of the same script cannot arise: each script has one canonical encoding.
- The change and target addresses are mr's output, which is already required to equal Core's `deriveaddresses` string. So they are in Core's form too.

**OP_RETURN and zero-value outputs.**
- An OP_RETURN output has no `scriptPubKey.address`. `decoded()` (`:363-370`) then returns None, the result is `Unreadable(DecodePsbt)`, and the PSBT is refused. That was already so before this branch.
- An extra zero-value output to an address is a second payee or a second change output, so it is refused (Mismatch).

**No false refusal of an honest Core PSBT.**
- Dust change dropped: `changepos -1`, one output. Accepted.
- Change present: two outputs, change at `changepos`. Accepted.
- Sweep: `subtractFeeFromOutputs [0]`, no change. Accepted.

**Stale results.** A Mismatch replaces Send's `result` with text. Unlike Unreadable, it does not keep the earlier Review beside it, so no stale Review can be saved. In the action, `step2 = None` is set before the match (`action/mod.rs:547`).

**Fixtures.**
- The new `vin` lists are realistic. `decodepsbt`'s `tx.vin` entries carry `txid` and `vout` (plus `scriptSig`, `txinwitness` and `sequence`, which are ignored here).
- `script_decode` now numbers vouts 0, 1, 2 to match `outputs_confirmed()` (txid 1 vout 0, txid 2 vout 1). The mr-gui fixtures use txid 1 and 2 at vout 0. They match their own `listunspent` only if those fixtures list them so. I could not run them (see above).
- The fixtures used to send `vin: []`. That passed before only because Send never read `spent_matches`. The changes hide nothing.
- The validate fixture returns `address`, so the uppercase case relies on Core writing the address in lowercase, which it does.

### X3: fixed
- **The pin.** 25051a06 is the tip of mnemonic-refugium `origin/master` and is on its first-parent history.
- **md-codec.** At that commit mr-codec pins md-codec c8bb97a5 (0.48.5), which is what Cargo.lock now resolves.
- **miniscript.** The `[patch.crates-io]` rev at 25051a06 is `ff4732e5f75aa555682343cb180fa72ee3e8e9d5`, equal to the wallet's `Cargo.toml:57` and to the lock entry.
- **Cargo.lock.** It moves only md-codec and mr-codec. The new `getrandom 0.3.4` edge is to a package already in the lock.
- **The `record_plates` change.** `finish.rs:64` now prefixes `mr: `, which matches `mr_panel::FAILURE_PREFIX` and every other mr refusal.
  - Its consumers take the string as a note or a gate reason: Restore's `set_finish_note` (`mr-gui/src/restore_round.rs:116`), `Gate::off` (`first_address.rs:310`) and `registration_file` (`register.rs:628`).
  - The structured value, the exit status and the Io/report split are untouched. The output contract is kept.

**Is 25051a06 the right pin for now?** Yes. It is master, and the refugium fix branch (head 21be1e28, md-codec c8cde234 / 0.48.7) is not merged yet.

**Pin move owed after refugium's PR merges.**
- Move `mr-codec` to that merge commit, which brings md-codec c8cde234 (0.48.7) and the refugium#1 and #2 fixes.
- Re-check that the miniscript patch rev is still ff4732e5. It is at the fix branch head.
- Update `Cargo.lock` with `--locked` builds, and re-run the parity rows.

**Merge order.**
1. This wallet PR (pinned at master 25051a06). It can merge independently.
2. The refugium fix PR.
3. A follow-up wallet pin-bump PR. Alternatively, hold this PR and re-pin before merging.

Never pin the wallet to an unmerged refugium branch rev.

## Q2. Do any invariants change?
None regress:
- **Result invalidation.** It is strengthened: a Mismatch clears Send's Review and step 2.
- **Descriptor membership.** Untouched.
- **The address cross-check.** Unchanged, and now also enforced on the PSBT outputs.
- **Exact integer sats.** Kept.
- **Unsigned-PSBT save semantics.** Unchanged. A Mismatch leaves no saveable PSBT: the tests assert `save_label == None` and `psbt().is_none()`.

## Q3. Do the new tests fail without the fix, and are there false passes?
- **Send and Refresh/Move.** The mismatch cases assert the exact `PSBT_CHECK_FAILED` text, which only `Outcome::Mismatch` produces. Without the fix they would keep a Review or reach step 2, so they would fail. The honest cases guard against false refusal.
- **wallet#1 rows.** The stale-generation row pins the generation branch on its own (it asserts the same digest).
- **X3 row.** It is discriminating: it asserts both the refusal and its prefix.
- Gaps are listed as M3 below.

## Q4. Is the wallet#4 non-fix reasonable?
Yes. Measured at opt-level 2, the pauses are 4.3 ms or less (`record_plates`) and 0.9 ms or less (epoch). The fix would mean new pending states on four screens. See M4: it should be tracked.

## Findings

### M1 (Minor): fees are not checked for consistency
- **Where:** `send/build.rs:124-142` and `:116-118`.
- **Problem:** Neither `pays` nor `sweeps_to` checks that `inputs_sum == sum(outputs) + fee`. Neither is the fee bounded for Send everything or a sweep, where the single output's value is otherwise unchecked.
- **Scenario:** A buggy Core returns a sweep output smaller than its input sum, with a matching small `fee` field. The Review shows a fee that differs from the real one.
  - The signer sees the real values.
  - The fee warning (`fee*10 > paid`) uses Core's `fee`, not the computed one.
- **Fix:** Add `inputs_sum.checked_sub(outputs_sum) == Some(fee)` to both checks. All values are already decoded.

### M2 (Minor): the PR body says a FOLLOWUP is closed, but FOLLOWUPS is unchanged
- **Problem:** The PR body says the branch "closes FOLLOWUPS `rw146-s1-m1-record-plates-prefix`". But `design/FOLLOWUPS.md:8786` still says `status=open`, and the diff touches nothing under `design/`.
- **Fix:** Mark it `status=closed@22e579a` in this PR.

### M3 (Minor): test gaps
- **The digest branch** (`first_address.rs:357-359`) is probably never the deciding check. The preset model and the Build-my-own model almost certainly differ in generation, so removing the digest check would likely leave every row green. Yet this branch is the real guard when a reopened model's generation coincides.
  - Fix: add a row that sets B's generation equal to A's, or hands A's done to B after aligning its generation. Or assert in the existing row that the generations are equal.
- **The move-in's new "not change" condition** has no row.
  - Fix: add a move-in case with `changepos 0`.

### M4 (Minor): the wallet#4 non-fix and the E101 follow-up are not tracked
- **wallet#4:** The non-fix with its timings is only in the PR body. File a FOLLOWUPS line, such as `rw-bughunt-1125-wallet4-ui-thread-mr-calls`, with the timings and the suggested first move (`create_round.rs maybe_start_finish`).
- **E101:** The pin bump now brings E101 (3344f8a). That is the trigger of the open `rw-mrgui-card-check-row` (grade I, funds, `FOLLOWUPS.md:8908`), which waits for "rw pins mr-codec at the seat-swap-verify build". mr now prints the card check, and step 5 still hides it. Not a regression, but the PR body should say the item is now owed.

### M5 (Minor): the owed second pin move is missing from the PR body
- **Problem:** "Follow-ups in other repos" does not mention the second pin move or the merge order (Q1 X3 above).
- **Fix:** Add one line: "after mnemonic-refugium's fix PR merges, move the mr-codec pin to its merge commit (md-codec c8cde234 / 0.48.7; miniscript ff4732e5 unchanged)".

### N1 (Nit): a missing `address` fails closed
- **Where:** `send/build.rs:472-474`.
- **Behaviour:** If `validateaddress` ever returns no `address`, the check falls back to the typed text. An uppercase Pay to would then be refused. This fails closed and is fine.
- **Fix (optional):** Lowercase a bech32 Pay to in that fallback.

### N2 (Nit): the PR body's test claim is wider than this review could confirm
- The PR body says the changed mr-gui fixtures' tests pass. I could not reproduce that: `mr-gui-ui` was OOM-killed at build.
- Keep them in the end-of-work full suite (nextest, one process per test).
