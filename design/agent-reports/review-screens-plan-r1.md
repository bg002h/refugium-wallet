**⚠ r1: 0C/6I/8M/2N**

# Review r1: screens-plan slim build plan at 0b07872

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Read-only worktree /scratch/cache/review-screens-plan-r1/wt
at 0b07872; scratch target /scratch/cache/review-screens-plan-r1/target. Fix commit under review: 0b07872, Haiku folder
(claude-haiku-5-5) of texts by the architect and the coordinator (claude-opus-5-5); earlier commits c84a448/dc2fcff/88c8032
by the Sonnet plan author (claude-sonnet-5-5, medium).

External facts checked against raw text (saved in /scratch/cache/review-screens-plan-r1/ext/): BIP 68
(bip-0068.mediawiki), Core v31.1 src/consensus/tx_verify.cpp and src/validation.cpp.

## Findings

### I-1 [pre-existing] G1's `testmempoolaccept` procedure, read literally, fails the correct opening height and passes the planted mutant

Location: design/PLAN_screens_plan.md:505-513 (G1 paragraph "Each RED plants the off-by-one ... fails at
`testmempoolaccept` of the heir spend at the named height" and row `scpp_regtest_coin_opening`: "name heights at which
`testmempoolaccept` of an heir spend succeeds, and fails one block earlier").

Failure: `testmempoolaccept` judges the spend for the NEXT block. Core v31.1 `validation.cpp` `CheckSequenceLocksAtTip`:
`index.nHeight = tip->nHeight + 1;`; `tx_verify.cpp` `CalculateSequenceLocks`:
`nMinHeight = std::max(nMinHeight, nCoinHeight + (int)(txin.nSequence & CTxIn::SEQUENCE_LOCKTIME_MASK) - 1);` and
`EvaluateSequenceLocks`: `if (lockPair.first >= block.nHeight ...) return false;`. So a coin confirmed at h with an
`older(N)` heir part is accepted when the tip is h + N - 1 (mined in block h + N, which is the spec's open height h + N,
SP-2 "A coin's opening"). Reading "at the named height" as "with the tip at the named height" (the only reading
`testmempoolaccept` offers, as it takes no height): for the correct name X = h + N the call one block earlier (tip
h + N - 1) SUCCEEDS, so the GREEN row fails; for the planted X' = h + N - 1 the call at tip X' succeeds and at tip
X' - 1 = h + N - 2 fails, so the planted mutant PASSES. The lock kinds also differ: for `from height H` (`after(H)`,
nLockTime H) `IsFinalTx` needs `nLockTime < nBlockHeight` and `CheckFinalTxAtTip` uses tip + 1, so the spend is
accepted at tip H and refused at tip H - 1 (SP-2's open height H is the tip axis there). One uniform "succeeds at X,
fails at X - 1" cannot be right for both kinds; an implementer must choose the procedure, and the obvious reading
inverts the row. The FOLLOWUPS source line ("RED at h + N - 1 too", lock-kind-coin-opening) inherits the same
ambiguity. A GREEN that goes red on correct code invites "fixing" the shown opening to h + N - 1, which contradicts
B1's `scpp_coin_open_height`.

Fix (one cell; exact text):

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    name heights at which `testmempoolaccept`
    @@ old
    T-WS-07, the T-WS-13 rows, T-RC-12 and T-WS-34 name heights at which `testmempoolaccept` of an heir spend succeeds, and fails one block earlier
    @@ new
    T-WS-07, the T-WS-13 rows, T-RC-12 and T-WS-34 name heights X such that `testmempoolaccept` (which judges the next block, tip + 1) of an heir spend succeeds with the tip at X - 1 and fails with the tip at X - 2 for a block wait (BIP 68: final in block h + N), and succeeds with the tip at X and fails with the tip at X - 1 for a `from height` lock (`IsFinalTx`: nLockTime below the block's height)
    @@ end

The G1 paragraph's "fails at `testmempoolaccept` of the heir spend at the named height" then reads as this row's
procedure: the planted name h + N - 1 is caught because its success check runs at tip h + N - 2, where Core refuses.
Not runnable here (needs the G1 rows and Core 31.1); the arithmetic is from the Core lines quoted.

Aggravating: PLAN:565 (deferred-minors list, `lock-kind-relative-due-off-by-one`) says G1 "settle[s] it; if the real
node says the spend is allowed one block earlier than the text, the text is the build's defect". By the Core lines
above the node WILL accept at tip h + N - 1, so that sentence directs the implementer to change the shown opening to
h + N - 1 (the very mutant the G1 RED plants, and against B1's `scpp_coin_open_height` and SP-2's h + N): a judgement
call the plan hands over. The filed entries cover the spec's due boundary; this finding is the plan's test procedure
and that sentence. Second fix: replace "if the real node says the spend is allowed one block earlier than the text, the
text is the build's defect" with "Core accepts the spend at tip h + N - 1 (mined in block h + N, the text's height);
the G1 rows assert that, and a change of the due boundary is the spec's, not the build's"; run
`grep -c 'the text is the build' design/PLAN_screens_plan.md` (1 at 0b07872, run).

### I-2 [fold 0b07872; survives the R3 revision fc] R3's "wallet (k, e) drawn for the new read" contradicts the held-values rule; which values the wallet (and every later screen) uses is undecided

Judged with the coordinator's R3-revised fix texts (/scratch/cache/arch-screens-plan-q/r3-revised.fc, 5 fixes) applied.

Location: design/PLAN_screens_plan.md:450 (E2 paragraph, R3 sentence; the revised fix keeps "drawn for the new read") and
:460 (row `scpp_continue_action_off_to_wallet`: "wallet (0, 1) shows for the new read") against :272 (B2 row
`scpp_epoch_values_until_next_recheck`: "the d, o and tip of the latest Recheck balance read stay in use by every
screen until the next one; a Receive read and a Build do not replace them") and spec SP-7 (SPEC:117: "the dashboard,
the picker and every wallet and action screen use these values and this tip until the next read").

Failure: Continue's Build reads its own tip, d and o. If, per B2 and SP-7, the wallet keeps the latest Recheck balance
values (d = 2 in the row's fixture), wallet (0, 1)'s Move forward is ON again with T-AC-06, so "the action's button off
with its own off reason (T-SD-10)" cannot be drawn. If Continue's values are drawn, the implementer must decide alone
whether they replace the held values for refuge k (so the dashboard, picker, Receive and every other wallet of refuge k
change too, which `scpp_epoch_values_until_next_recheck` forbids for a Build) or apply to this one drawing only (so
leaving and re-opening the wallet shows the action ON again with the stale d, inviting the same failing Continue). A
product point the ruling does not decide.

Fix: STOP for a ruling; recommended text once ruled (option: Continue's reads count as a read for refuge k):

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    a Receive read and a Build do not replace them (a Build reads its own tip, SP-10, SP-11)
    @@ old
    a Receive read and a Build do not replace them (a Build reads its own tip, SP-10, SP-11)
    @@ new
    a Receive read and a Send Build do not replace them (a Build reads its own tip, SP-10, SP-11); a Continue whose reads leave the action off replaces refuge k's d, o and tip with its own (ruling R3)
    @@ end
    @@ file design/PLAN_screens_plan.md
    @@ anchor
    shows wallet (k, e) drawn for the new read,
    @@ old
    shows wallet (k, e) drawn for the new read,
    @@ new
    shows wallet (k, e) drawn for the new read (its d, o and tip now replace refuge k's held values for every screen until the next Recheck balance read),
    @@ end

plus a leg in `scpp_continue_action_off_to_wallet`: "after Back to the dashboard and re-opening wallet (0, 1), Move
forward is still off with T-SD-10". The anchors do not overlap the revised fc's E2 fix (its old text starts at "the
action's button off"); `grep -c` of each anchor = 1 at 0b07872 (run). SP-7 needs the same exception (see I-5).

### I-5 [the R3 revision fc, on 0b07872] with the T-AC-33 cell reverted, R3 has no spec text, and SP-11's own sentence prescribes the opposite screen

Location: SPEC:174 (SP-11 Continue: "when e's kind or Move forward's target differs from step 1's, Build stops before
any hand-out, step 1 is drawn again for the new values with its acknowledgement cleared, and T-AC-33 shows under the
buttons") against PLAN:450/:460 after the revised fc (leave step 1, wallet (k, e), own off reason, no T-AC-33).

Failure: d(k) moving from 2 to none changes Move forward's target from d(k) to none ("target differs"), so the spec
literally requires step 1 redrawn with T-AC-33; the plan requires leaving step 1 for the wallet with no T-AC-33. The
fc's fifth fix reverts the only spec text that carried R3, and the plan's preamble (PLAN:10) says "Where plan and spec
disagree the spec wins and the plan is the defect": an implementer following the plan's own rule builds the old
behaviour and fails the R3 row; one following the row breaks the spec. The coverage line for T-AC-33 (fc fix 4) drops
the row, and no coverage line maps the R3 behaviour to any spec sentence.

Fix (spec erratum in the same fold, one insertion after the SP-11 sentence; exact text):

    @@ file design/SPEC_screens_plan.md
    @@ anchor
    step 1 is drawn again for the new values with its acknowledgement cleared, and T-AC-33 shows under the buttons (architect r1 I-3).
    @@ old
    step 1 is drawn again for the new values with its acknowledgement cleared, and T-AC-33 shows under the buttons (architect r1 I-3).
    @@ new
    step 1 is drawn again for the new values with its acknowledgement cleared, and T-AC-33 shows under the buttons (architect r1 I-3). When the new values leave the action off (d(k) none or refused), Build stops before any hand-out, step 1 is left and wallet (k, e) shows, drawn for the new values, with the action's button off and its own off reason (T-SD-10 or T-WS-19) and no T-AC-33 (ruling R3, Brian 2026-11-19, revised).
    @@ end

and a coverage line for the new sentence owned by `scpp_continue_action_off_to_wallet` (the gate's quote check then
runs on it: `plan-screens-gate.sh static`). The anchor occurs once in SPEC at 0b07872 (`grep -c` = 1, run). This is a
spec change: the coordinator's call whether it needs a ruling beyond R3.

### I-3 [fold 0b07872] B3a's closing clause is inverted: "no step asserts H above `blocks`"

Location: design/PLAN_screens_plan.md:279 (B3a lead, fold text).

Failure: read literally it forbids asserting the H-above-`blocks` case, which is the only case the plan builds:
B1's `scpp_days_to_date` (":255 `wait_text(H - blocks)` for H above blocks") and B3a's `scpp_wallet_notes_by_kind`
(T-WS-06's `<DAYS TO DATE>`) assert exactly that. An implementer following the sentence would drop or weaken the
`<DAYS TO DATE>` legs of B1, B3a, D3 (T-SD-12) and E1 (T-AC-27, T-AC-28); one following the rows contradicts it. The
ruling R2 brief text says the equal case is the one not built or tested.

Fix:

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    no step asserts H above `blocks`.
    @@ old
    no step asserts H above `blocks`.
    @@ new
    every row asserts H above `blocks` only, and no step builds or asserts H equal to `blocks` until that pin.
    @@ end

(`grep -c 'no step asserts H above `blocks`.' design/PLAN_screens_plan.md` = 1 at 0b07872, run.)

### I-4 [pre-existing] the gate's G1 regtest-count check cannot fail, and the widened FILTER (fold) is unchecked

Location: scripts/plan-screens-gate.sh:95 (`[ "$e" -ge "$n" ] && ok "regtest.sh EXPECT_310100=$e covers the $n new
rows"`); PLAN:506 (fold: "`EXPECT_310100` raised by 4 and its Core 31.1 `FILTER` widened to ...").

Failure: `EXPECT_310100` is 17 today and n is 4, so `17 -ge 4` passes on the UNMODIFIED regtest.sh: a G1 build that
forgets both the raise and the FILTER widening gets "ok" from `built` mode (STEPS=G1). Without the widened FILTER,
`regtest.sh` never selects the four `scpp_regtest_*` rows (its filter is `test(/^regtest_/) - ...`), so the owed
lock-kind rows never run on Core and the count still matches 17: a claimed-done check that is false. Run at 0b07872:
`n=4 e=17 b=17`, current check "ok".

Fix (gate script; exact text):

    @@ file scripts/plan-screens-gate.sh
    @@ anchor
    [ "$e" -ge "$n" ] && ok
    @@ old
        [ "$e" -ge "$n" ] && ok "regtest.sh EXPECT_310100=$e covers the $n new rows" || fail "regtest.sh EXPECT_310100=$e is below the $n new G1 rows"
    @@ new
        b=$(git show "${BASE:-origin/main}":scripts/regtest.sh | grep -E '^EXPECT_310100=' | cut -d= -f2)
        [ "$e" -eq $((b + n)) ] && ok "regtest.sh EXPECT_310100=$e is the base's $b plus the $n new rows" || fail "regtest.sh EXPECT_310100=$e, expected $((b + n)) (base $b plus $n)"
        grep -qF 'test(/^scpp_regtest_/)' scripts/regtest.sh && ok "regtest.sh's Core 31.1 FILTER selects scpp_regtest_" || fail "regtest.sh's FILTER does not select the scpp_regtest_ rows"
    @@ end

RED run at 0b07872 (those lines, by hand, in the review worktree): "FAIL new: EXPECT_310100=17, expected 21" and
"FAIL new: regtest.sh FILTER lacks scpp_regtest_". Add a red-proof probe for it in the same commit.

### I-6 [pre-existing] the printed RED command form cannot run the G1 regtest rows, and its nearest runnable form false-PASSes without a node

Location: PLAN:103-105 ("the step's RED command is its FILTER line as `cargo nextest run --locked -p <pkg> --test
<target> -E 'test(=a) | test(=b)'`, expected "N tests run, N failed"") applied to `FILTER G1 refugium-view
regtest_screens 4 ...` (PLAN:519); G1 (PLAN:505-509) names `scripts/regtest.sh` only for the full run.

Failure (run at 0b07872 inside `nix develop .#`, on the existing target `regtest_send` since `regtest_screens` does not
exist yet): as printed, `cargo nextest run --locked -p refugium-view --test regtest_send -E
"test(=regtest_send_everything_no_change)"` exits 101: "target `regtest_send` in package `refugium-view` requires the
features: `test-regtest`". Adding `--features test-regtest`: "0 tests run: 0 passed, 4 skipped ... error: no tests to
run" (the rows are `#[ignore]`d). Adding `--run-ignored only` with no `RW_BITCOIN_BIN`: "1 test run: 1 passed" (the
row's `Regtest::start` returns `None` and the test returns early, tests/regtest_support/mod.rs:36-47), so a G1 RED would
show "4 passed" for an unbuilt computation. The implementer must invent the command. `scripts/regtest.sh` runs all 21
rows and does not print "4 failed" as the RED expects.

Fix (insertion after the G1 FILTER line; exact text):

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    FILTER G1 refugium-view regtest_screens 4 scpp_regtest_coin_opening
    @@ old
    @@ new
    G1's RED and GREEN command for these four rows (Core 31.1 from `ci/regtest/get-core.sh 31.1`; without `RW_REQUIRE_BITCOIND=1` a missing node passes): `RW_BITCOIN_BIN=<core 31.1 bin dir> RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 cargo nextest run --locked -p refugium-view --features test-regtest --run-ignored only --test regtest_screens -E 'test(=scpp_regtest_coin_opening) | test(=scpp_regtest_refresh_recompute) | test(=scpp_regtest_height_floor) | test(=scpp_regtest_unordered)'`, expected "4 tests run, 4 failed" at RED; then `scripts/regtest.sh <core 31.1 bin dir>` at GREEN.
    @@ end

Run (same form on today's `regtest_send` row, Core 31.1 from the cached tarball, SHA256 checked): "1 test run: 1
passed" with the node; with `RW_BITCOIN_BIN=/nonexistent RW_REQUIRE_BITCOIND=1`: "FAIL ... error: test run failed"
(the required node fails closed). The widened Core 31.1 FILTER of the fold, listed with `--run-ignored only` and the
regtest features, selects exactly today's 17 rows (= `EXPECT_310100`), so it adds only the `scpp_regtest_` rows.

## Minor

- M-1 [fold 0b07872] PLAN:460 `scpp_continue_action_off_to_wallet` "RED fails because Build hands out to step 1's target": at E2's RED Continue's body is a stub that sends nothing, so the row's first leg ("no AddressRequest is sent") PASSES on the stub and the row fails later, on the route (still step 1). The R3-revised fc keeps this cell. Fix: "RED fails because the stub stays on step 1 (no wallet screen)"; order the route assertion first.
- M-2 [pre-existing] PLAN:385 D2 leg "RED state: `shape` None": built Send already passes the From member's shape (crates/refugium-view/src/send/mod.rs:632 `shape_of(&item.label)`, :662 `shape: shape.filter(|k| *k != 0)`; send/build.rs:162-170 `change_request(.., shape, ..)`), so the RED request has `shape` Some(1) and fails on `epoch` 0 (vs 3). Fix: "RED state: `epoch` 0 (Q-20), `shape` already Some(1)"; the "shape fixed at 0" mutant is still caught.
- M-3 [pre-existing] PLAN:289, :305, :306 "stub shows T-WS-07", "Move forward is on", "Refresh is on" contradict the plan's own stub rule (PLAN:15-16, stubs return empty / `false`): an empty stub shows no card and leaves both buttons off; each row still fails, on the empty `<WAIT>` text or the missing T-AC-08 / T-AC-05 reason. Fix the three cells to "stub `<WAIT>` is empty", "no T-AC-08 reason", "no T-AC-05 reason".
- M-4 [fold 0b07872] PLAN:88 R2 names "B3a (T-WS-06, T-WS-29, row `scpp_days_to_date`)" but that row is B1's (PLAN:255). Fix: "B1 (row `scpp_days_to_date`) and B3a (T-WS-06, T-WS-29)".
- M-5 [fold 0b07872] the closing commit of `screens-plan-r1-m4-days-to-date-zero` ("the B3a commit made once the pin carries the mr fix", PLAN table and R5) has no step, FILTER, row name or pin check: the build can end with no owner scheduling it. Two conditions (mr fix lands after the build; nobody re-reads R5). Fix: a step "P3 (after mr's R2 fix lands): repin, add the equal-case legs to `scpp_days_to_date`, T-SD-12, T-AC-27, T-AC-28 rows", or a FOLLOWUPS line owned by the repin.
- M-6 [pre-existing] Phase F amends design/SPEC_gui_save_load_v0.md (E11), which scripts/spec-saveload-gate.sh and scripts/plan-saveload-check.py quote-check (not in CI, ci/run-decision.sh:105-106); F does not say to run them (lesson 193). F is blocked on the notes erratum, which rewrites F. Fix: F's lead adds "run scripts/spec-saveload-gate.sh and the save-load plan gate after E11".
- M-7 [pre-existing] SPEC:156 SP-10 Change says "with the everything choice on, Build needs no d(k) and runs as built", but the built Build always makes the change request (send/build.rs:322 `change_address(..)` and :344 `changeAddress`, also with everything; regtest_send.rs:214), while the binding TRACE rule (SPEC:505, "With the everything choice: no block and no change request") and PLAN's `scpp_send_change_everything_no_change` say none. The plan follows the TRACE row (binding), so no build choice; record a spec wording erratum ("runs as built, without the change request").

- M-8 [pre-existing] the CHANGE lines omit tests the steps must rewrite: round_screens.rs `continue_after_synced_connect` (2305), `fold_i1_status_bar_not_reachable_text_and_retry` (1742), `status_bar_name_only_on_node_form` (2176), `stop_1_retry_beside_node_text` (1577) hold `Route::Balance` (A1) and the first and last `Route::RoundReceive` (C2, "Continue to Balance"/"Continue to Receive" presses), and C2 lists no round_screens test though SP-19 names its 9 `RoundReceive` sites (`round_entry_points`, `round_no_call_on_mock_time` hold 2 each and are listed at A1 only). Fails closed (the variant removals break the build), but the gate's counts do not cover them. Fix: add `CHANGE A1 mr-gui round_screens` names (fold_i1..., status_bar_name_only_on_node_form, continue_after_synced_connect, stop_1_retry_beside_node_text) and a `CHANGE C2 mr-gui round_screens 4 round_entry_points round_no_call_on_mock_time continue_after_synced_connect stop_1_retry_beside_node_text`.
## Nit

- N-1 [pre-existing] PLAN:3-5 "rw#140 was OPEN when this was written; when it merges, merge origin/main": done at bbc4976; drop the sentence.
- N-2 [pre-existing] SPEC:431 E12 reuses `<W>` for `wait_text(N)` while SP-2 (SPEC:81) and ruling R1's stub label use `<W>` = "<R>, <E>"; name E12's placeholder `<WAIT>` (P1 applies E12, A4 uses `<W>`).

## Mandatory checks

1. Create-input table. CHANGE lines (22, existing tests): every name is one `#[test] fn` in its target file and each
   printed count equals its names (source count, run at 0b07872; the scratch `cargo nextest list --workspace` inside
   `nix develop .#` with `$HOME/.cargo/bin` first failed listing mr-gui binaries on `libfontconfig.so.1`, and a re-run
   outside nix timed out on a full rebuild at load 241, so the mr-gui names are source-checked only). Gaps: M-8.
   FILTER lines: every FILTER row is new (screens_plan, screens_plan_behaviour, regtest_screens do not exist yet) and
   cannot be listed until its RED commit. regtest.sh widened FILTER: listed, exactly today's 17 rows (I-6 run).
   Printed RED form for G1: fails as printed (I-6).
2. Case table (RED before GREEN, code cited):
   - A1 `scpp_r14_balance_button`: refugium-node/src/job.rs:108 maps BalanceRead and ReceiveRead to "Refresh": fails; GREEN names the pressed button. OK.
   - A2 `scp_window_min_and_top_bar`: ui/shell.slint:329 `min-width: 360px`: fails until 960. OK.
   - A4 `scpp_stub_grid_opens_wallet`: route.rs has no `Route::Wallet` (route.rs:38-68), stub entry does nothing: fails. OK.
   - B2 `scp_deposit_epoch_at_lead_180`: no `first_receivable_epoch` call anywhere in crates/*/src: fails on "no request". OK.
   - B3a `scp_seconds_wait_has_no_open_height`: fails on the empty `<WAIT>`, not on T-WS-07 (M-3).
   - B3b `scp_move_forward_off_one_epoch`, `scp_refresh_off_date_wallet`: fail on the missing reason, not "is on" (M-3).
   - C2 `scp_receive_hands_out_deposit_epoch` refuge-1 leg: balance/receive.rs:164-170 `request()` has `epoch: 0`, no shape (None): fails as stated. OK.
   - D2 `scp_send_change_in_deposit_epoch` leg: send/build.rs:162-170 `epoch: 0`, shape already Some(1): fails on epoch (M-2).
   - D2 `scpp_send_change_everything_no_change`: send/build.rs:322 always calls `change_address`: fails as stated. OK.
   - D3 `scp_send_change_fallback`: no fallback block in send/: fails. Equal-H leg excluded per R2 (B3a lead, I-3).
   - E2 `scpp_continue_action_off_to_wallet`: fails on the route, not as stated (M-1); behaviour undecided (I-2, I-5).
   - G1 `scpp_regtest_coin_opening`: literal procedure inverts (I-1); command unrunnable / false PASS (I-6).
   - P1 `scpp_wait_text_is_library_form`: mr build/mr-wait-range hot.rs:671 `blocks_wait_text` gives the five SP-23 strings (hand-computed from its formula: 540/660 s, floor/ceil): GREEN reachable; RED on today's "328 days". OK.
   No RED row passes on unmodified code; several state the wrong reason (M-1, M-2, M-3).
3. Advice lens: `<W>` stub label is SP-2's "<R>, <E>", no new text, unreachable by rows (N-2 on the E12 name clash).
   T-AC-33 on the wallet: withdrawn by the coordinator's R3 revision; judged with that fc applied (I-2, I-5 remain).
4. Run what you print: `plan-screens-gate.sh red-proof` run: 8/8 probes caught, "RESULT ok (red-proof)". Static not
   re-run (brief: machine-checked). Built mode not run: its FILTER rows do not exist yet; CHANGE counts source-checked.
   Every fix command above was run (grep counts, the I-4 check, the I-6 command forms on Core 31.1).
5. Deferred minors in touched text: `screens-plan-r1-m4-days-to-date-zero` and `screens-plan-r2-m7-continue-action-off-screen`
   moved from "listed" to "planned" by the fold; m4's close has no step (M-5: two conditions, fails closed: Minor);
   m7's close is E2, whose behaviour I-2/I-5 leave undecided.
6. Lesson 193: C2 and D2 append legs to SP-20 Rule cells; every step runs `plan-screens-gate.sh built`, whose static
   part runs the spec gate and the coverage quote check: satisfied. Phase F's save-load spec edit: M-6.
7. External facts: BIP 68 L51 and Core v31.1 tx_verify.cpp (`nCoinHeight + ... - 1`, `lockPair.first >= block.nHeight`,
   `IsFinalTx` `nLockTime < nBlockHeight`) and validation.cpp (`CheckSequenceLocksAtTip`/`CheckFinalTxAtTip` use tip + 1)
   saved under /scratch/cache/review-screens-plan-r1/ext/: I-1. `walletcreatefundedpsbt` and `getaddressinfo` use in the
   plan matches the built code (send/build.rs:340-346: `add_inputs` false, `changeAddress`, `subtractFeeFromOutputs`);
   SP-11's no-`changeAddress` / no-`getaddressinfo` legs are spec, unchanged.

Fix-commit provenance: of 6 I, 8 M, 2 N: from fold 0b07872 (Haiku folder, claude-haiku-5-5, texts by claude-opus-5-5):
I-2, I-3, M-1, M-4, M-5 (5); from the coordinator's R3-revision fc (not yet committed): I-5 (1); the rest pre-existing
(Sonnet plan author, claude-sonnet-5-5, medium).

Design concern (ungraded): SP-2 names a block wait's opening h + N on the mined-block axis but `from height H` on the
tip axis (spend first mineable in H + 1), so "the later of the two" (height floor) can name H when the truth is H + 1;
filed in part as lock-kind-relative-due-off-by-one.

Reviewer: Claude Opus 5.5 (claude-opus-5-5).
C / I / M / N: 0 / 6 / 8 / 2
