# GUI plan lane D23 (draft 10), Mint rulings fold: record

Author: Opus, high effort (Brian approved 2026-10-19). Brief:
`refugium-coordinator/coordinator/briefs/gui-plan-d24-mint-rulings.md`. Worktree
`/scratch/code/shibboleth/rw-plan-create-restore`, branch `plan/ui-create-restore`
(PR #21), from 8d53911.

| Commit | What |
|---|---|
| eb76699 | the fold: plan lane D23, spec erratum D24-E1, FOLLOWUPS, the gate's new fixture and the mutant entries |
| (this) | this record |

The FOLLOWUPS tags say "plan fold of the Mint rulings; its sha is in this record"
because a commit cannot name its own sha: the fold is **eb76699**.

## 1. Per ruling

| Ruling | Spec text affected? | Rows |
|---|---|---|
| MR-1 (the consent tick runs a Mint job) | **Yes: erratum D24-E1**, one commit with the fold. §8.3 "Consents at step 4" said "the tick re-runs `api::create` with the field set", which reads as a bare call; §4.2.1's three lists of the actions that start a job ("No background watching", the jobs table's Mint "Started by", and the inputs disabled while a job runs) left the tick out. Now: the tick runs a Mint (its own `getblockchaininfo` tip read and checks 5 to 7, row R14, then `api::create`), never a bare call, and it is in all three lists, each marked `[D24-E1]`; the status block lists D24-E1 with its **Why:** from the ruling. | new D23-3 row `create_consent_tick_is_a_mint` |
| MR-2 (a failed re-Mint keeps the earlier card) | **No spec text affected.** Condition confirmed: §8.3 Gating already decides the clearing: "Any change after Minted returns the wizard to step 4 and clears the card from the screen" and "only a change to steps 1 to 3 clears it". Rows E24 and E34 put the error "in place of that job's result", and a job that ends with no result has none, so the ruling decides a point the text left open and contradicts none of it. | new D23-3 row `create_remint_failure_keeps_card`; `create_mint_tip_read_fails`'s "undecided … no case here" note now points to it |

Other plan text changed with them: the plan's status line; the lane's "frozen" sentence
(the one exception is D24-E1); "Starts from" (`git diff b11fae88` on the spec now shows
only D24-E1's lines, checked); the source table's spec line; "D23 rulings" (new MR-1,
folded via D24-E1, and MR-2, stands); the reconciliation table (M-5 settled by MR-1,
N-4 and M-7 by MR-2, each naming its row); the coverage table, regenerated (R10, R14,
E24, E34, JOB-1, JOB-2 gain the new rows); and the `--same-seed` fixture paragraph (mr
exits 1 with the same last line at the tip 324,699 / 1,790,985,104).

FOLLOWUPS: `ui-spec-d24-r1-create-balance-send-deferred-minors` M-5 (`[settled by
MR-1 …: erratum D24-E1; create_consent_tick_is_a_mint]`), N-4 and
`ui-spec-d24-r2-node-restore-deferred-minors` M-7 (`[settled by MR-2 …: no spec text
affected; create_remint_failure_keeps_card]`).

## 2. The rows (D23-3, `crates/refugium-view/tests/create_round.rs`)

**`create_consent_tick_is_a_mint`** (MR-1). The `--same-seed` fixture: a first Mint at
tip 324,699 gives mr's refusal and the tick. (a) The tick makes its own
`getblockchaininfo` call first, then `api::create` with `same_seed` set at that reply's
tip (`height` 324,700, `time` 1,790,985,704), and mints `a7ff7335fd5c15ce`; Mint's line
while it runs. (b) The tick's read fails check 5, 6 or 7: no `api::create` call, R14's
text with "press Mint", Mint enabled again, node Synced, the tick still ticked, and the
next Mint uses `same_seed`. (c) The tick is disabled while a fake Run holds the lock.
Catches: a bare `api::create` at the last Mint's tip (`height` 324,699, no read of its
own, a card minted in case (b)); a tick left enabled while another job runs.

The two tips are needed because mr gives the same card at both (run on the installed mr
922027fe: set id `a7ff7335fd5c15ce` and digest `10f0160bf51b65c7` at 324,699 /
1,790,985,104 and at 324,700 / 1,790,985,704). So the row asserts `api::create`'s
`height` and `time` (the seam `create_step4_request_tip` already uses), not the card.
The gate now runs the refusal at 324,699 as a fixture.

**`create_remint_failure_keeps_card`** (MR-2). The API spec's example, Minted
(`c28a084c0fcb06a1`), not saved; Mint again, its `getblockchaininfo` gets (a) an RPC
error (R10) or (b) check 6 failing (R14): no `api::create` call, the row's text, Mint
enabled again, and the card, its panel, step 5, "Save as text file…" (writing the
earlier card's lines) and the close question all as before. (c) After a save, closing
asks nothing. (d) A step 1 change then clears the card (step 4, no card, step 5 closed).
Catches: a failed re-Mint that clears the card or puts its error in the card's place;
a kept card that a later change to steps 1 to 3 does not clear.

Each row's mutants failing it (`python3 scripts/plan-d23-mutants.py
design/IMPLEMENTATION_PLAN_mr_gui_v1.md -v`, the two rows' lines):

```
  create_consent_tick_is_a_mint: mutant "a bare api::create at the last Mint's tip" fails 4 of 5 cases, e.g. pass gives (False, 324699, 1790985104, 'a7ff7335fd5c15ce', 'R, the row expects (True, 324700, 1790985704, 'a7ff7335fd5c15ce', 'Re
  create_consent_tick_is_a_mint: mutant "the tick left enabled while another job runs" fails 1 of 5 cases, e.g. run gives ('enabled', None, 1), the row expects ('disabled', "Bitcoin Core is setting up this setu
  create_remint_failure_keeps_card: mutant "the failure's text in the card's place (card cleared)" fails 3 of 4 cases, e.g. R10 gives (0, 'Bitcoin Core answered getblockchaininfo with , the row expects (0, 'Bitcoin Core answered getblockchaininfo with 
  create_remint_failure_keeps_card: mutant "a kept card a later step 1 change does not clear" fails 1 of 4 cases, e.g. change gives ('step 4', 'c28a084c0fcb06a1', 'closed'), the row expects ('step 4', None, 'closed')
plan-d23-mutants: 119 rows new or changed since 21fd767, 119 with a Catches cell, 152 mutants run against their rows' values, 40 spec texts checked; 0 problems
```

## 3. Gate

`python3 scripts/plan-d23-mutants.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md`: 0
problems (above). `bash scripts/plan-gate-d23.sh` (full, no `KEEP_TARGET`), run on
8d53911 plus the fold's diff (the content of eb76699), `CARGO_TARGET_DIR`
`/scratch/code/shibboleth/rw-plan-gate-d23-target`, which the gate removed at its end
with `rm -r` (checked: it is gone). New this fold: the fixture
`create_consent_tick_is_a_mint: --same-seed refusal at 324,699`. The "inner: FAIL"
lines are part 7's red proof of the gate itself (a plan copy with a stale id and an
inventory row removed must fail exactly `refs` and `inventory`), as designed.

Full output (cargo's "Git tree is dirty" lines and blank lines removed):

```
Preparing worktree (detached HEAD 8d53911)
PASS working tree's diff applied to the scratch tree
Preparing worktree (detached HEAD 922027fe)
plan-gate-d23: refugium-wallet 8d53911 plus 5 uncommitted files, mr 922027fe, plan design/IMPLEMENTATION_PLAN_mr_gui_v1.md
PASS D23-0 lock diff is mr-codec's source line only
PASS D23-0 wizard_texts.rs: 2 paths repointed
PASS linux: fmt
PASS linux: nextest (full)
     Summary [  13.196s] 189 tests run: 189 passed, 4 skipped
PASS linux: nextest 0 failures
PASS linux: doc tests
PASS linux: clippy
PASS linux: clippy windows-gnu
PASS policy: deny --self-test
PASS policy: codec-check
PASS policy: codec-check --self-test
PASS policy: check-unwrap-deny
PASS xvfb: scripts/xvfb-tests.sh
PASS g13: scripts/g13-repro.sh parses (bash -n)
PASS regtest: nextest has --run-ignored
PASS regtest: nextest has --no-tests
PASS regtest: nextest has --no-fail-fast
PASS regtest: nextest has --features
PASS regtest: cargo tree feature check prints 0
PASS D23-0 wizard_texts filter runs
PASS D23-0 wizard_texts filter: 2 tests
PASS filter form on worker.rs: 1
PASS xvfb filter form (--run-ignored only): 1
PASS an #[ignore]d test without --run-ignored: 0 (why the xvfb form passes it)
  D23-0 default 7: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(mr_api_smoke) & (test(=api_create_s
PASS D23-0 default filter parses (0 of its rows exist yet)
PASS D23-0 as printed fails closed before its files exist
  D23-1 default 17: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(mr_panel) & (test(=panel_lines_in_
PASS D23-1 default filter parses (0 of its rows exist yet)
PASS D23-1 as printed fails closed before its files exist
  D23-2 default 49: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(transport) & (test(=rpc_request_is
  D23-2 regtest 3: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_core31_checks_pass, regtest_co
PASS D23-2 default filter parses (0 of its rows exist yet)
PASS D23-2 as printed fails closed before its files exist
PASS D23-2 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-3 default 53: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(create_round) & (test(=create_step
PASS D23-3 default filter parses (0 of its rows exist yet)
PASS D23-3 as printed fails closed before its files exist
  D23-4 default 25: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(restore_check) & (test(=restore_ca
PASS D23-4 default filter parses (0 of its rows exist yet)
PASS D23-4 as printed fails closed before its files exist
  D23-5 default 49: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(restore_watch) & (test(=watch_item
  D23-5 regtest 6: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_restore_fresh_watching, regtes
PASS D23-5 default filter parses (0 of its rows exist yet)
PASS D23-5 as printed fails closed before its files exist
PASS D23-5 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-6 default 21: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(balance) & (test(=balance_shown_on
  D23-6 regtest 2: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_receive_pay_next_index, regtes
PASS D23-6 default filter parses (0 of its rows exist yet)
PASS D23-6 as printed fails closed before its files exist
PASS D23-6 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-7 default 30: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(send) & (test(=send_disabled_state
  D23-7 regtest 3: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_send_psbt_member_inputs_only, 
PASS D23-7 default filter parses (0 of its rows exist yet)
PASS D23-7 as printed fails closed before its files exist
PASS D23-7 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-8 default 5: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(round_screens) & (test(=round_scree
  D23-8 xvfb 1: nix develop .#xvfb -c scripts/xvfb-tests.sh -E 'test(=xvfb_round_restore_window)'
PASS D23-8 default filter parses (0 of its rows exist yet)
PASS D23-8 as printed fails closed before its files exist
PASS D23-8 xvfb filter parses (0 rows exist yet)
PASS mr 922027fe builds
PASS mr --version names 922027fe
PASS record derivation reproduces the API spec's REC0 and REC1
PASS plan's same-seed record @1=[9a6a2580/270028h/1h/1h]tpu… matches
PASS plan's same-seed record @2=[8c7e2500/270028h/1h/2h]tpu… matches
PASS plan's same-seed record @3=[5d388376/270028h/1h/3h]tpu… matches
PASS fixture api_create_spec_example_card: set id (exit 0)
PASS fixture api_create_spec_example_card: digest (exit 0)
PASS fixture create_step3_path_line (no keys) (exit 1)
PASS fixture create_step4_wrong_path_refusal (REC1's record at @0) (exit 1)
PASS fixture create_step4_consents: --same-seed refusal (exit 1)
PASS fixture create_consent_tick_is_a_mint: --same-seed refusal at 324,699 (exit 1)
PASS fixture create_step4_consents: mints with same_seed (set id) (exit 0)
PASS fixture create_step4_consents: mints with same_seed (digest) (exit 0)
PASS fixture check_s5_1_checked (exit 0)
PASS fixture check_s5_2_not_every_seat_tied (exit 0)
PASS fixture check_missing_plate_refused_at_verify (exit 1)
PASS fixture check_s5_5_verify_refused (checksum) (exit 1)
PASS fixture restore_set_id_in_digest (exit 1)
PASS fixture check_wrong_digest (exit 1)
PASS fixture check_plates_unbound_any_order (exit 0)
PASS fixture api_address_restore_set_index0 (exit 0)
cite-check: mr citations: 53, misses: 0 ; rpc misses: 0
PASS cite check
plan-d23-coverage: ok: 271 tests, D23-0 7, D23-1 17, D23-2 52, D23-3 53, D23-4 25, D23-5 55, D23-6 23, D23-7 33, D23-8 6
PASS coverage --check
plan-d23-placement: 48 phase references checked, 0 misplaced
PASS placement check
plan-d23-refs: 61 spec ids checked against draft 24 (E 24, R 12, N 7, U 7, CHK 11 rows), 52 journey rows (JC 12, JR 26, JS 14), 13 stale-name patterns; 0 problems
PASS refs: no stale rule, every cited id and journey id is draft 24's
plan-d23-mutants: 119 rows new or changed since 21fd767, 119 with a Catches cell, 152 mutants run against their rows' values, 40 spec texts checked; 0 problems
  mutant lines: 152
PASS mutants: every new or changed row's named mutant fails its values
plan-d23-inventory: 13 test files hit, 13 listed, 36 goldens (108 files), 0 problems
PASS inventory: every grep hit listed, counts equal
    regtest: Core 310100: 2 of 2 rows passed
PASS regtest.sh Core 31.1, rows pass (exit 0)
    regtest: Core 260000: 1 of 1 rows passed
PASS regtest.sh Core 26.0, rows pass (exit 0)
    regtest: FAIL [   0.003s] (1/2) refugium-node::regtest_node regtest_core31_checks_pass
    regtest: Core 310100: nextest exited 100 (log: target/regtest-310100.log)
PASS regtest.sh RED: a failing row (exit 1)
PASS RED: that run printed 'Starting 2 tests' (the old Starting-count check would have passed it)
    regtest: Core 310100: 2 rows run, 2 passed, expected 3 (log: target/regtest-310100.log)
PASS regtest.sh RED: a wrong count (exit 1)
    regtest: /scratch/code/shibboleth/rw-plan-gate-d23-regtest-stub/bin25: not Core 31.1.0 or 26.0.0
PASS regtest.sh RED: not Core 31.1 or 26.0 (exit 1)
PASS RED coverage --check (a row renamed): exit 1: plan-d23-coverage: the plan's coverage table is stale; regenerate it
PASS RED placement (a reconciliation phase wrong): exit 1: plan-d23-placement: MISPLACED reconciliation r1 restore M6 (no member (0, 0) descript: `send_change_address` is D23-7, text says D23-6
PASS RED inventory (scroll.rs's row removed): exit 1: plan-d23-inventory: MISSING crates/mr-gui/tests/scroll.rs: a grep hit not in the inventory table
PASS RED refs (a stale id: draft 23's E21): exit 1: plan-d23-refs: MISSING E21: not a row of draft 24's run-state table
PASS RED refs (a deleted rule named: Reconnecting): exit 1: plan-d23-refs: STALE "Reconnecting": | `balance_uses_kept_results_export` | BAL-1; FOLLOWUPS r8 restore M2 | after a Check while Watching (E4), and
PASS RED refs (a journey row not the spec's): exit 1: plan-d23-refs: JOURNEY JR-25: plan has ('JR-25', 'after 6', 'stops Bitcoin Core'), the spec gives ('JR-25', 'after 6', 'stops Bitcoin Core and does not start it again')
PASS RED mutants (a new row's Catches emptied): exit 1: plan-d23-mutants: FAIL send_fee_field: new or changed since draft 9 and has no Catches cell
PASS RED mutants (send_fee_field's values back to draft 9's 1.15: r3 tests I-1): exit 1: plan-d23-mutants: FAIL send_fee_field: mutant "f64, truncated" passes every case (the row cannot fail on it)
PASS RED mutants (send_fee_field's Expected back to draft 9's text: no longer a changed row): exit 1: plan-d23-mutants: FAIL send_fee_field: stale entry (the row is gone, or unchanged since draft 9)
PASS RED codec-check (two mr-codec copies): exit 1: codec-check: 2 copies of mr-codec:
PASS RED check-unwrap-deny (refugium-view's deny removed): exit 1: unwrap-deny: crates/refugium-view/Cargo.toml does not deny clippy::unwrap_used
PASS RED deny (png banned): exit 2: error[banned]: crate 'png = 0.18.1' is explicitly banned
PASS RED xvfb-tests (a row that does not exist): exit 4: error: no tests to run
PASS RED g13-repro (no G13_BUILD_DIR): exit 2: g13: G13_BUILD_DIR=/scratch/code/shibboleth/rw-plan-gate-d23-no-such-dir does not exist; an admin creates it once, owned by the CI user, mode 0755
PASS RED cite check (a citation past the file's end): exit 1: MISS range crates/mr-codec/src/export.rs:999999-
PASS RED plan-gate-d23.sh itself (static part, a stale id E21 and scroll.rs's inventory row removed): exit 1: FAIL refs
PASS RED the same inner run also failed the inventory
  inner: FAIL refs
  inner: FAIL inventory
  inner: plan-gate-d23: 10 passed, 2 failed (refs inventory)
NOT COVERED: scripts/regtest.sh on a real Core (its block runs here on stub crates and fake bitcoind binaries only), ci/regtest/get-core.sh and the regtest job (written in D23-2); the windows job (needs a Windows host) and g13 (self-hosted: its preflight red proof and syntax only); whether a RED row's Expected matches the spec (the mutant check runs a hand-written one-row model of the spec per new or changed row and shows the named mutant failing the row's values, not that the model is the spec or that the implementer's test asserts them; rows unchanged since draft 9 have no mutant), and whether a row asserts only what its phase builds (the placement check reads phase references, not Expected cells); whether a cited id is the right one for its row (the refs check proves only that it exists in draft 24) and stale names outside its pattern list; whether each inventory disposition is right; rows the fixtures above do not name (check_plate_of_another_wallet has no fixture, FOLLOWUPS tests M-5); the Slint screens.
plan-gate-d23: 99 passed, 0 failed
```

## 4. STOPs

None. MR-2's condition holds (§8.3 Gating decides the clearing on a change to steps 1
to 3), and neither row needed a decision beyond MR-1 and MR-2: each case is the ruling
plus spec text (§4.2.1 "While a job runs, every input that starts a job is disabled";
§8.3 "Ticked consents are kept with the draft for this session"; §8.3 Minted's close
question).

Open points the build may meet (not STOPs: no row asserts them; under the implementer
protocol each is a D23-3 STOP if the build needs it):

- The consent tick while the node is not Synced (for example Node not reachable after
  another job's R1 reply). A Mint job runs only while Synced (§4.2.1 "Which values a
  job uses"), but the spec does not say whether the tick is then disabled with Mint's
  "Mint waits for …" text, or records the consent without running a job. D24-E1 does
  not decide it.
- A re-Mint on a Minted card that ends in mr's code 1 or code 2 (possible only if the
  later tip changes mr's answer). MR-2 keeps the card, but the spec does not say where
  §4.1.1's refusal state and its panel show beside the kept card's panel, or which
  panel "Save as text file…" writes. Neither row has such a case.

## 5. Not covered

The gate's NOT COVERED line (above) applies. Also: the row models in
`plan-d23-mutants.py` are hand readings of the spec, not the build; no review has run
on this fold.
