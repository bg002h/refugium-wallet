**⚠** r3: 0C/4I/6M/4N
# Review r3 (final): screens-plan slim build plan at 267f7f5

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Worktree /scratch/cache/review-screens-plan-r3/wt (detached 267f7f5).
Scope: brief coordinator/briefs/review-screens-plan-r3.md.

## Findings (appended as found)

### I-1 [pre-existing] G1's one RED plant (h + N - 1) does not make three of its four rows fail, or not for their stated reason

Location: design/PLAN_screens_plan.md:507-509 (G1 lead "Each RED plants the off-by-one the lock-kind report names (the
opening at h + N minus 1) and fails at `testmempoolaccept`") against the rows at :515-517.

Failure: G1 comes after B1-E3, so the computation the four regtest rows exercise is already shipped and correct; the
only thing that makes a G1 RED fail is the plant, and the lead names one plant for every row. Followed literally:
- `scpp_regtest_height_floor` (RED cell "opens at h + N"): its fixture must have the floor later than h + N (else the
  row cannot tell "the later" from h + N). With h + N - 1 planted the open height is max(h + N - 1, floor) = floor,
  unchanged: the RED PASSES, and the printed "4 tests run, 4 failed" is not what nextest prints.
- `scpp_regtest_unordered` (RED cell "one text only"): the B1 card (`after(1260000)` beside `after(2000000000)`,
  coordinator agent-reports/architect-lock-kind-sweep-truth.md:35) has no block wait, so the h + N plant does not
  touch it; the B2 and S4 legs fail on a height one block early, not on "one text only".
- `scpp_regtest_refresh_recompute` (RED cell "the old value stays"): the plant gives a next-oldest opening one block
  early; nothing makes the old value stay.
The builder then has to choose a plant per row (a judgement call) or record a RED that does not fail as stated.
The rows' "catches" cells already name the right mutant for each (carried value, the earlier of the two, picking one
lock), matching their RED cells, so the fix is a text change.

Fix (owed-to-build through a FOLLOWUPS `owed-to-build` line on G1; fold-check format):

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    RED plants the off-by-one the lock-kind report names (the opening at h + N minus 1) and fails at `testmempoolaccept`
    @@ old
    RED plants the off-by-one the lock-kind report names (the opening at h + N minus 1) and fails at `testmempoolaccept`
    of the heir spend at the named height; GREEN is the shipped computation. Then `scpp_walk_start_to_finish`: Restore,
    @@ new
    RED plants, in the shipped computation, the mutant its row's "catches" cell names and fails for the reason its "RED
    fails because" cell gives: `scpp_regtest_coin_opening` the off-by-one the lock-kind report names (the opening at
    h + N minus 1), failing at `testmempoolaccept` of the heir spend at the named height; `scpp_regtest_refresh_recompute`
    a card value carried from the read before the refresh; `scpp_regtest_height_floor` the earlier of h + N and the
    floor, on a fixture whose floor is later than h + N; `scpp_regtest_unordered` one lock's text only. GREEN is the
    shipped computation. Then `scpp_walk_start_to_finish`: Restore,
    @@ end

### I-2 [pre-existing] D3's RED row `scp_send_change_refusal_is_not_fallback` passes on D2's head

Location: design/PLAN_screens_plan.md:413 (row, RED cell "the stub falls back") and :417 (FILTER D3, 4 names).

Failure: the row (SPEC:506) is "fake d = 2 and a refusal of the epoch-2 change AddressRequest: Build stops with mr's
refusal text, shows no T-SD-09 block, and sends no second AddressRequest". At D3's RED, D2 is GREEN, so the change
request already goes to epoch d = 2, and the built refusal path stops Build with mr's text after one request:
crates/refugium-view/src/send/build.rs:223-233 (`change_address`: one `api.address`, any non-zero code is
`Stop::Outcome(Outcome::Refused { shown })`, no retry). D3's RED stub for the fallback block is empty by the plan's own
rule (PLAN:15-16, no `unimplemented!()`), so no T-SD-09 block shows. Every assertion of the row holds: the RED passes,
and D3's RED command prints "4 tests run: 1 passed, 3 failed", not the stated "N tests run, N failed". "The stub falls
back" describes a stub the plan forbids. The row is a guard against a D3 mutant; it can only fail before D2.

Fix (owed-to-build through a FOLLOWUPS `owed-to-build` line on D2; moves the row to D2, where the RED fails on epoch 0,
and keeps D3's mutant run):

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    | scpp_send_change_everything_no_change | D2 | with the everything choice on, Build sends no epoch call and no change request and builds as built (no change) | the stub always asks for change | asking d when nothing needs change |
    @@ old
    @@ new
    | scp_send_change_refusal_is_not_fallback | D2 | TRACE, asserting the one AddressRequest sent has epoch 2 | the one AddressRequest has epoch 0 (Q-20 at 331d9c50) and no epoch call is made | a retry at epoch e after the refusal; D3's GREEN commit runs it again against D3's planted mutant, treating any refusal as "no epoch" |
    @@ end
    @@ file design/PLAN_screens_plan.md
    @@ anchor
    FILTER D2 refugium-view screens_plan 4 scp_send_change_in_deposit_epoch
    @@ old
    FILTER D2 refugium-view screens_plan 4 scp_send_change_in_deposit_epoch scp_send_change_d_refused scpp_send_change_everything_no_change scpp_send_change_mark_stays
    @@ new
    FILTER D2 refugium-view screens_plan 5 scp_send_change_in_deposit_epoch scp_send_change_d_refused scpp_send_change_everything_no_change scpp_send_change_mark_stays scp_send_change_refusal_is_not_fallback
    @@ end
    @@ file design/PLAN_screens_plan.md
    @@ anchor
    | scp_send_change_refusal_is_not_fallback | D3 | TRACE | the stub falls back | treating any refusal as "no epoch" |
    @@ old
    | scp_send_change_fallback | D3 | TRACE | no block is shown | `accept_deadline` true on the first Build; keeping the acknowledgement across Back |
    | scp_send_change_refusal_is_not_fallback | D3 | TRACE | the stub falls back | treating any refusal as "no epoch" |
    @@ new
    | scp_send_change_fallback | D3 | TRACE | no block is shown | `accept_deadline` true on the first Build; keeping the acknowledgement across Back |
    @@ end
    @@ file design/PLAN_screens_plan.md
    @@ anchor
    FILTER D3 refugium-view screens_plan 4 scp_send_change_fallback
    @@ old
    FILTER D3 refugium-view screens_plan 4 scp_send_change_fallback scp_send_change_refusal_is_not_fallback scpp_fallback_next_build_cases scpp_fallback_texts_calendar
    @@ new
    FILTER D3 refugium-view screens_plan 3 scp_send_change_fallback scpp_fallback_next_build_cases scpp_fallback_texts_calendar
    @@ end

### I-3 [fold efffe45] No row tests the r2 I-2 rule "a refresh with d none at Continue goes on" (missing case)

Location: design/PLAN_screens_plan.md:450 (E2 lead, last sentence "Refresh the wait is off only for d refused ... with d
none it stays on and Continue goes on to the kind check") and :460 (`scpp_continue_action_off_to_wallet`, whose only
refresh leg is d refused); SPEC:174 last sentence; coverage line 174 "When the new values leave the action off" maps
only that row.

Failure: the E2 rows give the action-off check three cases: Move forward with d none (off), refresh with d refused
(off), and the kind check with d = 2 throughout (`scp_continue_rereads_kind`, `scpp_continue_kind_changed_replaces_held`).
No row has a refresh whose Continue reads d none. The obvious build, one "action off" test `d none or refused` shared by
both actions (the R3 table row itself says "d moved to none or refused", PLAN:89), passes every E2 row, and then sends
a holder who presses Continue on Refresh the wait with no deposit epoch back to the wallet screen, where Refresh the
wait is ON (SP-8: off only for d refused) with no off reason to show; each retry bounces the same way. That is the case
the refresh exists for (every epoch open or inside the lead, SP-2 "Kinds when d(k) is none": Refresh the wait keeps the
block of e's kind), and the holder cannot refresh. It is also the steady state: with d none at step 1 and at Continue
(SPEC:508 `scp_no_deposit_epoch_kinds` opens that step 1 but never presses Continue), every refresh bounces. The GREEN mutant runs cannot find it either: no row's "catches" names it.

Fix (owed-to-build through a FOLLOWUPS `owed-to-build` line on E2; a leg on the existing row, so FILTER E2 stays 8):

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    | Build hands out to step 1's target | staying on step 1;
    @@ old
    (Continue's values replaced refuge 0's held values, SP-7) | Build hands out to step 1's target | staying on step 1; the button left on; T-AC-33 shown on the wallet; the wallet opened again shows Move forward on |
    @@ new
    (Continue's values replaced refuge 0's held values, SP-7); and a refresh of (0, 1) with o = 1, d = 2 at step 1 (inside the lead, the tick box ticked) and o = 1, d none at Continue's calls does not leave step 1: Refresh the wait stays on (SPEC SP-11: off only for d refused), epoch 1 is inside the lead at both reads (SP-2 "Kinds when d(k) is none"), so Build sends the AddressRequest for epoch 1 with `accept_deadline` true and T-AC-33 is not shown | Build hands out to step 1's target | staying on step 1; the button left on; T-AC-33 shown on the wallet; the wallet opened again shows Move forward on; treating d none as off for a refresh |
    @@ end

### I-4 [pre-existing] The per-step gate command fails as printed

Location: design/PLAN_screens_plan.md:103 ("`scripts/plan-screens-gate.sh built` with `STEPS="<step>"` for the counts").

Failure: the gate requires PLAN, SPEC, COV and FOLLOWUPS (scripts/plan-screens-gate.sh:31-33) and the step line sets
none of them. Run as printed at 267f7f5 from the worktree root with those variables unset:
`STEPS="A1" scripts/plan-screens-gate.sh built` prints `FAIL environment variable PLAN not set` and exits 2. Every
step of every phase runs this line first. The only other place that names the variables (:591, "env `PLAN SPEC COV
FOLLOWUPS`") gives no values, so the builder has to choose them.

Fix (owed-to-build through a FOLLOWUPS `owed-to-build` line on A1, the first step to run it):

    @@ file design/PLAN_screens_plan.md
    @@ anchor
    `scripts/plan-screens-gate.sh built` with `STEPS="<step>"` for the counts; the step's RED command is its FILTER line
    @@ old
    `scripts/plan-screens-gate.sh built` with `STEPS="<step>"` for the counts; the step's RED command is its FILTER line
    @@ new
    `PLAN=design/PLAN_screens_plan.md SPEC=design/SPEC_screens_plan.md COV=design/PLAN_screens_plan-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md STEPS="<step>" bash scripts/plan-screens-gate.sh built`
    (one line) for the counts; the step's RED command is its FILTER line
    @@ end

The fix's command was run as printed with `STEPS="A4"` (result under "Commands run" below).

### Minors (one line each; each fails closed and needs two or more unusual conditions, or is process only)

- M-1 [fold efffe45] PLAN:461 `scpp_continue_kind_changed_replaces_held` RED cell "Continue keeps the held values": at E2's RED, Continue's body is a stub that reads nothing and shows nothing, so the row fails on its first leg (no T-AC-33), not on held values (the class of filed `screens-plan-plan-r1-m1`; same at :454 "`accept_deadline` false" and :456 "the call has a change address", where no request or call is made at all) [pre-existing for :454/:456]. Fix: "the stub Continue makes no reads and shows no T-AC-33".
- M-2 [fold r1 1af7c83, kept by efffe45] PLAN:460 `scpp_continue_action_off_to_wallet`, d-refused leg: the row does not assert mr's panel on the wallet it lands on, but T-WS-19 (SPEC:246) ends "mr refused, as shown below". A build that holds "refused" without Continue's failure passes the row and shows T-WS-19 pointing at nothing (two conditions: d refused at Continue but not at step 1; the build drops the failure). Fix: add "with mr's panel of Continue's refused call once under the buttons".
- M-3 [pre-existing] PLAN:604-612 "The full gate (every CI job)" omits three steps of CI's `regtest` job: `cargo clippy --locked -p refugium-node -p refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest --all-targets -- -D warnings` and the two "test-regtest" graph checks (.github/workflows/ci.yml:472-480). G1's new `regtest_screens` target is linted only by that clippy line. Fails closed on the head's CI.
- M-4 [pre-existing] PLAN:551 closes "screens-save-note-kind (SP-22)" at GREEN F1, but design/FOLLOWUPS.md has no `## screens-save-note-kind` entry (only SPEC:565 names it). F is blocked on the notes erratum. Fix: file the entry, or say F1's commit files and closes it.
- M-5 [pre-existing] PLAN:458 `scpp_continue_target_hand_out` "shape k (Some(1) for refuge 1)" names no refuge-1 case; both its fixtures are refuge 0 ((0, 0), (0, 2)). The builder has to make up the refuge-1 wallet and d. Fix: "and Move forward from (1, 0) with d(1) = 2 sends epoch 2 with `shape` Some(1)".

### Nits

- N-1 [pre-existing] PLAN:33-34, :41, :107-110 still say phase 0 "waits on mr#201 landing"; it landed (mr master merge 6a5d05c9eb58c22fb149b37edade7c04a51a23f5, 2026-11-19) and P1 can name that rev. Add that this pin does NOT carry R2's mr change (mr 6a5d05c9 crates/mr-codec/src/guard.rs:2385 is still `if v < now`), so R2's "until the pin carries it" stays in force after P1.
- N-2 [fold r1 1af7c83] PLAN:340, :386 "appends the leg to the row's TRACE Rule cell, the Quote cell unchanged": SP-20's columns are name | rule | expected (SPEC:482); there is no Quote cell, and "Rule cell" can be read as the `rule` column (which holds "SP-9") or the expected cell. Say "the expected cell".
- N-3 [fold r1, efffe45] PLAN:89, :450, :460 "wallet (k, e) drawn for (or shows for) the new read": SPEC:174 says "drawn for the new values"; Continue makes no balance read, and "new read" can be taken as running one. Use "the new values".
- N-4 [pre-existing] PLAN:104 "expected "N tests run, N failed"" is not nextest's line ("N tests run: 0 passed, N failed, 0 skipped"); filed `screens-plan-plan-r2-n1` names only :521.

## Mandatory checks

### 2. Case table (RED before its GREEN; code at 267f7f5 unless named)

| row (step) | before GREEN | after GREEN | verdict |
|---|---|---|---|
| scpp_r14_balance_button (A1) | refugium-node/src/job.rs:108 maps BalanceRead and ReceiveRead to "Refresh" | the job carries the pressed button | fails as stated |
| scp_breadcrumb_and_esc (A4, gui) | the only Esc handler is crates/mr-gui/ui/round/modal.slint:31-32; no wallet route (route.rs:5-68 has no Wallet) | SP-5's Esc table | fails as stated |
| scp_deposit_epoch_at_lead_180 (B2) | no `first_receivable_epoch` call in crates/*/src (grep: none) | the read job's two calls | fails on "no request", as stated |
| scpp_wallet_notes_by_kind (B3a) | no wallet module (crates/refugium-view/src has none); the RED stub returns no note | one note by kind | fails as stated; rows assert H above blocks only (R2) |
| scp_receive_hands_out_deposit_epoch, refuge-1 leg (C2) | balance/receive.rs:164-167 `request()` has `epoch: 0` | epoch d(k) | fails (the shape part: filed plan-r1-m2's class) |
| scp_send_change_in_deposit_epoch (D2) | send/build.rs:170 `epoch: 0` | epoch max(e, d) | fails as stated |
| scp_send_change_fallback (D3) | no fallback block in send/ | the block | fails as stated |
| scp_send_change_refusal_is_not_fallback (D3) | D2's GREEN plus build.rs:223-233 (one request, refusal stops Build); the empty stub shows no block | same | PASSES at its RED: I-2 |
| scp_continue_rereads_kind (E2) | Continue's stub sends nothing: "no AddressRequest" holds, the typed-sentence block and T-AC-33 do not | re-read and redraw | fails |
| scpp_continue_action_off_to_wallet (E2) | stub stays on step 1 | wallet (0, 1) with the button off | fails on the route (filed plan-r1-m1) |
| scpp_continue_kind_changed_replaces_held (E2, new) | stub: no T-AC-33 on the first Continue | the held values replaced; the second step 1 drawn for o = 2 and its Continue hands out | fails, not for the stated reason (M-1); distinguishes the "keeps the held values" mutant at both later legs |
| scpp_regtest_coin_opening (G1) | the plant h + N - 1: success check at tip h + N - 2, next block h + N - 1, Core refuses (tx_verify.cpp:155 `nCoinHeight + N - 1`, :101 `>= block.nHeight`; validation.cpp:266 tip + 1) | shipped h + N | fails as stated |
| scpp_regtest_height_floor (G1) | the same plant with a floor later than h + N: max(h + N - 1, floor) = floor | same | PASSES at its RED: I-1 |
| scpp_epoch_api_typed_none (P2) | P1's adapter maps mr 6a5d05c9's `Ok((0, None))` (api.rs:302-311, E89) to refused | typed none | fails as stated |

### Minor found by running the pin (appended)

- M-6 [pre-existing] PLAN:126 `CHANGE P1 refugium-view create_menu 3 ...` omits `s4_minted_who_can_spend` (crates/refugium-view/tests/create_menu.rs:4048), which reads mr's own `create` output and changes with the pin alone. Run: a scratch worktree at 267f7f5 with only the mr-codec rev moved to 6a5d05c9eb58c22fb149b37edade7c04a51a23f5 (Cargo.toml and Cargo.lock), `nix develop .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`: "1358 tests run: 1357 passed (3 slow), 1 failed, 20 skipped", the one failure `refugium-view::create_menu s4_minted_who_can_spend` at create_menu.rs:4067, left "spending path 2: @1 (creator) alone, 61,215 blocks (382 to 468 days) after each deposit", right "... 382 days after each deposit". Fails closed (the phase's full gate), the class of filed `screens-plan-plan-r1-m8` (SP-19's grep list is incomplete). Fix: "CHANGE P1 refugium-view create_menu 4 s4_editor_field_refusals s4_path_summaries s4_what_mint_makes s4_minted_who_can_spend". The run also shows the pin compiles with no rw change (no epoch seam exists before B2), so P1's "minimal compile fix" is empty when P1 precedes B2.

### 1. Commands run as printed (scratch builds at 267f7f5, own CARGO_TARGET_DIR under /scratch/cache/review-screens-plan-r3/; outputs in /scratch/cache/review-screens-plan-r3/out/)

- `plan-screens-gate.sh static` (brief's env): `RESULT ok (static)`. `red-proof`: 8 of 8 probes caught, `RESULT ok (red-proof)`.
- `plan-screens-gate.sh built` (every step): `RESULT FAIL (built): 34`, all of them expected before the build: 31 FILTER
  lines "nextest list failed" because `screens_plan`, `screens_plan_behaviour` and `regtest_screens` do not exist yet
  (every FILTER row is new and cannot run until its RED commit); the pin check (still f2ec1a65, P1 moves it); the two
  regtest.sh checks (EXPECT_310100=17, FILTER not widened, G1 changes them). All 22 CHANGE lines matched their counts
  (P1 11, A1 7, A4 1, C2 1, D1 1, D2 2), plus "no docs/manual path" and the four `lock-kind-*` FOLLOWUPS entries ok.
- The per-step line as printed (PLAN:103), `STEPS="A1" scripts/plan-screens-gate.sh built`: `FAIL environment
  variable PLAN not set`, exit 2 (I-4). I-4's one-line fix command, run with `STEPS="A4"` on the fixed copy: static ok,
  `CHANGE A4 shell_model: 1 of 1`, the A4 FILTER's target not yet there (expected), `RESULT FAIL (built): 1`.
  A first draft of the I-4 fix that broke the command over two lines failed the same way when copied; the fix text in
  I-4 is now one line.
- G1's widened Core 31.1 FILTER, listed with regtest.sh's packages and features: 17 tests, today's 17 rows (no
  `scpp_regtest_` row yet). `scripts/regtest.sh <Core 31.1 bin dir>` (Core v31.1.0 from ci/regtest/get-core.sh's cache):
  "regtest: Core 310100: 17 of 17 rows passed". G1's RED command as printed, with that bin dir:
  exit 101, "no test target named `regtest_screens`" (new; runnable only at G1's RED).
- The pin: 267f7f5 with only the mr-codec rev moved to mr#201's merge 6a5d05c9 (patch section unchanged, Cargo.lock
  otherwise unchanged): workspace nextest "1358 tests run: 1357 passed, 1 failed", the failure unlisted (M-6).
- P1's five SP-23 strings checked against mr 6a5d05c9 `hot::blocks_wait_text` (hot.rs:671-694; 540/660 s, floor/ceil):
  1, 7, 160, 52,560, 65,535 give the plan's five texts exactly.
- Every fix text in this report applied (fold-check semantics) to a scratch copy (/scratch/cache/review-screens-plan-r3/wtfix)
  with M-6's CHANGE line: `RESULT ok (static)`, `RESULT ok (red-proof)`.

### 3. Advice lens

- T-AC-33 ("The chain moved since you opened this screen. Check what changes and confirm again."): reached only by a
  changed kind or target with the action still on; its remedy (step 1 redrawn, the acknowledgement cleared) is right,
  and the r2 M-2 ruling makes a step 1 opened again start from those values, so the second Continue cannot show it
  again for the same move (row `scpp_continue_kind_changed_replaces_held` checks both legs). It is not shown on the R3
  wallet (rows check). OK.
- T-SD-10 as Move forward's off reason after an R3 Continue: true for d none (SP-2: every deadline past or within
  the lead). OK. A refresh with d none must not get here (I-3).
- T-WS-19 after an R3 Continue with d refused: "as shown below" needs mr's panel on that wallet; not asserted (M-2).
- `<W>` stub label: SP-2's "<R>, <E>", dev-only, no new text id, reached by rows only through the open-wallet entry. OK.

### 4. Fold consistency (r1 and r2 texts with each other and the untouched text)

SP-7 (SPEC:117), SP-11 (SPEC:174), the R3 row (PLAN:89), the E2 lead (PLAN:449-450), the B2 row (PLAN:272) and the E2
rows agree: both Continue outcomes that stop (action off, T-AC-33) replace refuge k's held d, o and tip; the action-off
check comes first; Refresh the wait is off only for d refused. Gaps: no row for "a refresh with d none goes on" (I-3);
"new read" against the spec's "new values" (N-3). The r1 fold's E2-in-B2 clause stays as filed (`screens-plan-plan-r2-m1`).

### 5. Lesson 193

C2 and D2 append legs to SP-20 cells; the per-step built gate runs the spec gate and the coverage quote check, so the
rule is met once I-4's command runs (it does not as printed). Phase F's save-load spec edit: filed `screens-plan-plan-r1-m6`.
UI spec errata (E1-E12) are read at a fixed commit by the spec gate; three rw tests read the UI spec from the working
tree (tests/wizard_texts.rs:8-15, tests/create_round.rs:2533-2537 and :2655-2660), and the phase's full nextest runs them.

### 6. External facts

Saved under /scratch/cache/review-screens-plan-r3/ext/ (raw files): BIP 68 L51 (a block lock n "can be included n blocks
after the mining date of the output"); Core v31.1 src/consensus/tx_verify.cpp:21 `IsFinalTx` (`nLockTime < nBlockHeight`),
:155 `nMinHeight = nCoinHeight + N - 1`, :101 refuses when `lockPair.first >= block.nHeight`; src/validation.cpp:164,
:266 (`CheckFinalTxAtTip` and `CheckSequenceLocksAtTip` use tip + 1). G1's row (PLAN:514) matches all of them: a
block wait opening X = h + N is accepted at tip X - 1 and refused at X - 2; `from height` H at tip H and refused at
H - 1 (as r2 found). src/wallet/rpc/spend.cpp:1657-1716 `walletcreatefundedpsbt`: `add_inputs` defaults to false when
inputs are given, `changeAddress` and `subtractFeeFromOutputs` are accepted options (the `send` RPC's
PreventOutdatedOptions refusal, :152-169, does not apply), matching E2's call and the built Send.

## Fold accounting

Of 0 C / 4 I / 6 M / 4 N: from fold efffe45/267f7f5 (texts Claude Sonnet 5.5 reviewer and coordinator Claude Opus 5.5,
transcribed by Claude Haiku): I-3, M-1 (its new-row part), N-3 (shared with r1): 3. From the r1 fold 1af7c83 (Opus
architect and coordinator texts, Haiku folder): M-2, N-2 (and N-3's first half): 2. Pre-existing (plan author Claude
Sonnet 5.5): I-1, I-2, I-4, M-3, M-4, M-5, M-6, N-1, N-4: 9.

Round-3 rule: each I is a text fix with its exact fix text above, to be owned by the build through a FOLLOWUPS
`owed-to-build` line (I-1 on G1, I-2 on D2, I-3 on E2, I-4 on A1). No I needs a choice.

## Design concern (ungraded)

R2's mr change (a height deadline equal to the tip is past) has no owner: mr master has no FOLLOWUPS entry for it, and
mr#201 (6a5d05c9) does not carry it (guard.rs:2385 `if v < now`). Until it lands, a live wallet whose epoch deadline
height equals the tip reaches `wait_text(0)`, and mr's `hot::blocks_wait_text` has `debug_assert!(blocks >= 1)`
(hot.rs:672), which panics in debug and test builds and prints "0 blocks (0 to 0 minutes)" in release.

0 C / 4 I / 6 M / 4 N (Claude Opus 5.5, claude-opus-5-5)
