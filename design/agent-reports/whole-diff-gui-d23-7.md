wd-d23-7: 0C/0I/3M/3N

# Whole-diff review: GUI lane D23, phase D23-7 (Send, one unsigned PSBT)

Reviewer: Opus, medium, independent. PR #35 (draft), `build/d23-7`, head fdead93,
base 0f5b15c6. Read-only in `/scratch/code/shibboleth/rw-build-d23-7`. I ran the
mutants on a `git archive` copy at `/scratch/code/shibboleth/review-d23-7-src`, with
target `/scratch/code/shibboleth/review-d23-7-target`. I removed both afterwards.

The one question: does this diff build what D23-7 requires by UI spec §12.3 (draft
24), and could any test or gate in it pass when it should fail? **Yes, it builds
§12.3. I found no test that cannot fail. I found one boundary gap (M-1).**

## Mandatory checks

1. **Spec vs code.** I read §12.3 against `refugium-view/src/send/{mod,build,amounts,texts}.rs`
   and `mr-gui` (`balance_round.rs`, `ui/round/send.slint`). They match the spec:
   - Send's gate is Balance's `item.is_none()`, and Balance's text is shown otherwise.
   - From comes from Balance's latest read (`latest_counted`). It makes no call. The `tr(` text is checked first (PMD-7g).
   - Each field's regex, bounds and refusal text are verbatim. Amounts are parsed from text with no `f64`, and the strings are formatted as the spec says.
   - Build's gate shows the job's line first.
   - The call order is `getblockchaininfo`, `validateaddress`, `getaddressinfo` on N (only after `isvalid` true), the change step (Receive items 1 to 4 at Build's tip, `change` true), `listunspent [1]`, `walletcreatefundedpsbt`, `decodepsbt`.
   - The sum check comes before funding.
   - The named arguments match exactly. `subtractFeeFromOutputs [0]` is set only with "Send everything".
   - Not built uses R9's text. The Review marks the change at `changepos`. The fee warning fires on strictly more than a tenth of the non-change outputs.
   - Save writes the base64-decoded bytes, with default `unsigned.psbt`, a replace question, "Saved to <path>." and the same-coins line.
   - A field change drops the Review and PSBT. E18 drops them too. The fields are editable and Build is enabled after any refusal or error.
2. **RED/GREEN honesty.** RED 9c88282 holds all 30 `send.rs` rows and all 3 `regtest_send.rs` rows by their exact plan names. They do not compile at RED because there is no `send` module, which the protocol allows. At HEAD, `send` runs 36 of 36 passed: 30 planned, 1 added and 5 STOP rows. `routes_round_trip` came in its own commit (N-3).
3. **False PASS.** Every row has a named mutant: the implementer's 22+2 and the decision agent's 7. I ran three more:
   - `listunspent` `minconf` 1 changed to 0: killed by `send_build_order`.
   - `NotBuilt` routed through `keep_beside` (option C for R9): killed by `stop_1_rebuild_state_drops_review`.
   - The sum check `sum < a` changed to `sum <= a`: **survives**, see M-1.

   Per row, the mutants caught:

   | Rows | Mutant caught |
   |---|---|
   | `send_review` | change marked off `changepos` |
   | `send_review_fee_warning` | paid sum that includes the change |
   | `send_amount_field` | `<` for `<=` at the sum (case "2") |
   | `send_fee_field` | an exclusive 1 or 1000 bound |
   | `send_one_member_per_psbt` | `parent_descs` filter dropped |
   | `send_not_signed_documentation` | wrong join or place |
   | `send_payto_ismine_warning` | `ismine` ignored |
   | `send_change_drops_psbt` | any one of the six `changed()` calls removed |

   No row cannot fail. See N-1 on one half of `send_payto_checked_by_build_only`.
4. **Pins.** `base64 = "0.23.1"` matches `Cargo.lock` (one version in the graph, one dependency line added, no package). `EXPECT_310100` is 13 and `EXPECT_260000` is 2, as the plan's D23-7 numbers say.
5. **Advice lens.** I followed each text through:
   - R14's "…then press Build PSBT." names the right button. It stays correct beside a kept Review.
   - The sum-check Amount text names Build's own sum, so typing at most that sum and pressing Build works.
   - Pay to's refusal clears on a change.
   - Each text is verbatim. None gives a wrong card, address or binding.
   - User work: STOP 1 (b) and (c) keep an unsaved PSBT through a passing refusal, so no Build is needed again.
6. **Readings 1 to 9** of the build report are consistent with §12.3:
   - Reading 4: Amount and Fee rate trim only spaces, as §12.3 says.
   - Reading 5: a member that is neither `wsh(` nor `tr(` is greyed with no text. The spec gives no text, and mr makes no such member.
   - Reading 7: count and sum come from `decodepsbt` `witness_utxo`, which every `wsh(` input carries.
   - Reading 9: the change step runs with "Send everything", as written. The FOLLOWUPS r3 send M-3 entry stays deferred.

   No reading is wrong.
7. **STOP decisions.**
   - 1 (b), 1 (c) and 2 are fairly PROVISIONAL, and none gives a wrong address, card or seat binding.
   - 1 (a) BOUND: see M-3.
   - **The 1 (c) funds cases**, where a refused rebuild (R10, R14, unreadable) keeps the earlier Review and the holder then saves it:
     - **Different recipients or amounts than the fields show: impossible.** Every `edit_*`, `choose_from` and `set_everything` refuses while `building`. Every accepted change calls `changed()`. The Slint fields write only through those calls. So a kept Review was always built from the exact field values now shown.
     - **Another node or run: impossible.**
       - A Connect (E25) or Node not reachable (E18, R1 to R4, R12, R13) moves the node's results epoch.
       - A new run moves `runs`, and an input change moves `generation`.
       - `shown_result` filters on the `WatchStamp` (run, epoch, generation), which never repeats.
       - A Core restart changes the cookie (R13), so it drops.
     - **Inputs spent: possible, so the PSBT can be stale.** Example: the holder already signed and broadcast this PSBT, or another one, from elsewhere, and then R10 hits `decodepsbt` after a successful funding. A signer then signs a transaction that conflicts, and nodes reject it at broadcast.
     - **Funds risk: none.** It is unsigned and pays the same recipients, amounts and setup change. At worst it is a double-spend, which cannot confirm twice. The "same coins" line documents this. The same staleness already applies to any Review left on screen with no rebuild, as the spec accepts.
     - **Conclusion:** stale, never wrong for funds. Not C or I.

## Critical / Important

None.

## Minor

- M-1 [build] The `send_build_sum_changed` boundary is untested. The mutant `sum < a` → `sum <= a` survives every row, and it would refuse a Build whose `listunspent` sum equals Amount ("at most 0.00150000" for a typed 0.0015). Add a case where the sum equals Amount and the Build reaches `walletcreatefundedpsbt`.
- M-2 [build] A good Balance read under the same Watching shows the Review and Save again whatever the new amounts are. This is STOP 1 (b), and it also holds with no gap. If From's member is no longer listed, the Review shows with nothing chosen and Build disabled. If its sum fell below Amount, the Amount refusal shows beside a Review built with that Amount. The PSBT is stale, not wrong (inputs possibly spent). Attach this to the (b) item owed to Brian.
- M-3 [build/decision] STOP 1 (a) is classed BOUND on §12.2 "Reads" ("a read counts only when it was made after it"), whose "read" is §12.2's Balance or Receive read, not a Build. The outcome (drop) is the fail-closed one, and E18's "as row E1" supports it. Still, the quote does not bind a Build by itself. List (a) with the PROVISIONAL items for Brian.

## Nit

- N-1 [build] The focus-loss half of `send_payto_checked_by_build_only` cannot fail at model level, because `edit_*` takes no `Core`. `send.slint` has no focus-loss callback, so there is no defect, and the row's second half (`validateaddress` once, right after the tip read) can fail.
- N-2 [build] `begin_build` returns `Err(gate)` with `enabled: true` when the stamp or kept inputs are missing. The GUI then logs and does nothing. This is unreachable while Watching.
- N-3 [build] `routes_round_trip` gained `Route::Send` in its own commit 683ad7d, not in the RED commit (plan "Existing tests"). The implementer reported this.
