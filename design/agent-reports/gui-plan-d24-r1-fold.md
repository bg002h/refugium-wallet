# GUI plan lane D23 (draft 10), review r1 fold: record

Author: Opus, high effort (Brian approved 2026-10-19). Brief:
`refugium-coordinator/coordinator/briefs/gui-plan-d24-r1-fold.md`. Worktree
`/scratch/code/shibboleth/rw-plan-create-restore`, branch `plan/ui-create-restore`
(PR #21), from 4467eb8. Reports folded: `gui-plan-d24-r1-tests.md` (0C/4I/9M/1N) and
`gui-plan-d24-r1-build.md` (0C/0I/5M/1N).

| Commit | What |
|---|---|
| 3714000 | the fold: plan lane D23, spec erratum D24-E2, FOLLOWUPS, the mutant entries, the new `scripts/plan-d23-timers.py` and its gate wiring |
| (this) | this record |

The fold was committed once as cd92125 and pushed, then amended to 3714000 (pushed
with `--force-with-lease` on the PR branch, so the fold stays one commit): after the
first gate run I found I had narrowed I-2's Node-screen cases to two states (see I-2
below). The gate was re-run in full on the amended content; its output is below.

## 1. Per finding

| Finding | Fixed how | Deviation from the reviewer's text, and why |
|---|---|---|
| tests I-1 (`elapsed_display_redraw_no_call` cannot pass on the fixed seam) | "Test seams", *Clocks*: `mr-gui` reads both elapsed-time clock values from a `MonotonicClock` it is given (a trait in `mr-gui`, one method, the time since a fixed start as a `Duration`); production reads `std::time::Instant`, tests pass a test clock. The row advances the test clock by 61 s, then `i_slint_backend_testing::mock_elapsed_time` by 61 s. Catches adds the `Instant` reader. Checked here: Slint 1.18.1 `testing_backend.rs` L50-60 moves only the animation tick and fires timers; `duration_since_start` (L226-234) returns the tick under mock time, `Instant` otherwise | Two additions the reviewer's text left open, both seam decisions this plan fixes: (1) where the clock comes from: a second new parameter of `shell::install`, added with the node factory in D23-2 (every existing call passes the production clock in D23-2's RED commit), so no phase re-touches every call later; the crates table and "Existing tests and goldens" say the same; (2) the order: the test clock first, then the mock time, since a redraw timer that fires on the mock time while the test clock is still at 0 shows "0 h 00 min" and would fail a correct build |
| tests I-2 (S1 has no pin in `mr-gui`) | New D23-8 row `round_no_call_on_mock_time` (`crates/mr-gui/tests/round_screens.rs`): every round screen at rest, each case named, the test clock and then the mock time each advanced by 61 minutes: no call, no amount, address or state changed; and a source scan. The crates table now fixes both of `mr-gui`'s timers as `slint::Timer`s in `crates/mr-gui/src/round_timers.rs`. D23-8's GREEN now counts seven rows; the coverage table is regenerated (NODE-1 and RCV-7 gain the row) | (1) The reviewer's scan ("`crates/mr-gui/src/` holds `slint::Timer` or `Timer::` only at the elapsed-time redraw and the clipboard clear") fails on the base at once: b11fae88 already has 9 matching lines, `child.rs` 5 (lane A's first-frame `Timer::single_shot` and its crash and close-after test hooks' timers and `thread::sleep`) and `launcher.rs` 4 (the parent launcher's `recv_timeout` and `sleep`), none a Core call. The row freezes those two files at their base counts and allows new timer lines only in `round_timers.rs`; new script `scripts/plan-d23-timers.py` recounts the base with `git grep` and fails unless the row prints those counts (gate part 4, with a red proof in part 7). (2) It uses all four of `no_timer_in_node_or_models`' patterns, not two, and adds "no Slint `Timer` element under `crates/mr-gui/ui/`" (none at the base), since a `.slint` `Timer {}` is the other way to write one. (3) States: the reviewer's list, with "the check-again text" given its §12.2 item number (2), Receive "at Address ready" and Send "with a Review" in the spec's words; the Node screen in Synced, Not connected, Node not reachable (N3, N6), Node error (N5) and each check 4 to 9 failing (N4), the reviewer's "each failing state" (my first commit had only two of them, which misses a Connect re-run started only while Syncing; the amend added them and that mutant) |
| tests I-3 (`no_read_timeout` passes any timeout over 12 s) | The reviewer's fix text: the configured read timeout is none (`read_timeout()` is `Ok(None)` on the stream it sends on), and a 12-second reply is used; Catches: a read timeout of any length | none |
| tests I-4 (re-Mint ending in mr code 1 or 2) | Ruling MR-3 (Brian 2026-10-19), erratum D24-E2 (below). `create_remint_failure_keeps_card` gains (e) code 1, card not saved, and (f) code 2, card saved, each a constructed `Outcome` (as `create_step4_code0_no_card_as_2`'s) after a tip read that passes: the kept card, its panel, step 5 and Save stay; a second panel "This Mint was refused" below the kept card's panel with the failure line(s) (and, for code 2, §4.1.1's code-2 text); Save writes exactly the kept card's panel lines; closing asks in (e) and not in (f). Catches adds Save writing the latest panel and a refusal that drops the saved mark. "D23 rulings" gains MR-3. *Known open points* now names the one open point, the consent tick while not Synced (tests M-1), as a D23-3 STOP, and says the re-Mint cases are decided | The saved/unsaved split across (e) and (f) is mine (the brief asked for "(e) code 1 and (f) code 2"; putting the save state on different cases tests both halves of MR-3's close rule without a seventh case). The failure lines are constructed (`mr: create refused (constructed)`, `mr: usage (constructed)`): no fixture at 922027fe makes mr refuse a re-Mint it accepted (build M-3) |
| tests M-1 to M-9, N-1; build M-1 to M-5, N-1 | Not fixed: `design/FOLLOWUPS.md` `gui-plan-d24-r1-deferred-minors`, one line per id with its owning phase. build M-1 (the stale *Known open points* example) and build M-3 (the re-Mint refusal) are marked settled by this fold: both are the same text as I-4's fix. build M-4 (the wall clock for `mr-gui`'s screen tests) stays open: I-1's monotonic clock does not answer it | none |

## 2. MR-3 against draft 24's text

**Yes, it contradicts it: erratum D24-E2, in the fold commit.** §4.1.1's code 1 puts
"the failure line(s) first, then the panel" and keeps "Continue" disabled, and §8.3's
Code 1 bullet makes the screen that refusal state; on a Minted card MR-3 puts the kept
card first, the refusal below it as its own panel, and (with MR-2) keeps step 5 open.
§8.3's "writes the panel's lines" names one panel where two are now shown. The close
question already reads "a Minted card not saved", so it needed no change. D24-E2 adds
one bullet to §8.3 "What step 4 shows from the `Outcome`" (marked `[D24-E2]`) and a
status note with its **Why:** from the ruling; the header now says D24-E1 and D24-E2
are draft 24's only changes, and the plan's frozen-spec sentences say the same.

## 3. Machine checks

`python3 scripts/plan-d23-mutants.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md -v`, the
new and changed rows' lines (each mutant failing its row; the I-1 and I-2 mutants are
wrong builds of `mr-gui`):

```
  no_read_timeout: mutant "a 30-second read timeout" fails 1 of 2 cases, e.g. configured gives 30, the row expects None
  no_read_timeout: mutant "a 1-hour read timeout" fails 1 of 2 cases, e.g. configured gives 3600, the row expects None
  create_remint_failure_keeps_card: mutant "the failure's text in the card's place (card cleared)" fails 5 of 6 cases, e.g. R10 gives (0, 'Bitcoin Core answered getblockchaininfo with , the row expects (0, 'Bitcoin Core answered getblockchaininfo with 
  create_remint_failure_keeps_card: mutant "a kept card a later step 1 change does not clear" fails 1 of 6 cases, e.g. change gives ('step 4', 'c28a084c0fcb06a1', 'closed'), the row expects ('step 4', None, 'closed')
  create_remint_failure_keeps_card: mutant "a refusal whose lines Save writes (the latest panel's)" fails 2 of 6 cases, e.g. e gives (1, ('This Mint was refused', 'mr: create refused , the row expects (1, ('This Mint was refused', 'mr: create refused 
  create_remint_failure_keeps_card: mutant "a refusal that drops the kept card's saved mark" fails 1 of 6 cases, e.g. f gives (1, ('This Mint was refused', 'Refugium built a re, the row expects (1, ('This Mint was refused', 'Refugium built a re
  elapsed_display_redraw_no_call: mutant "a redraw that reads Core" fails 1 of 1 cases, e.g. 61 gives ('Elapsed: 0 h 01 min', 1), the row expects ('Elapsed: 0 h 01 min', 0)
  elapsed_display_redraw_no_call: mutant "a display never redrawn" fails 1 of 1 cases, e.g. 61 gives ('Elapsed: 0 h 00 min', 0), the row expects ('Elapsed: 0 h 01 min', 0)
  elapsed_display_redraw_no_call: mutant "a redraw that reads std::time::Instant, not the clock it is given" fails 1 of 1 cases, e.g. 61 gives ('Elapsed: 0 h 00 min', 0), the row expects ('Elapsed: 0 h 01 min', 0)
  round_no_call_on_mock_time: mutant "a Balance refresh timer in round_timers.rs" fails 22 of 23 cases, e.g. Node Synced gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a refresh timer in another file under crates/mr-gui/src/" fails 23 of 23 cases, e.g. Node Synced gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a Connect re-run timer added to child.rs" fails 1 of 23 cases, e.g. scan gives fail, the row expects pass
  round_no_call_on_mock_time: mutant "a Slint Timer element in a .slint file" fails 23 of 23 cases, e.g. Node Synced gives (1, 'changed'), the row expects (0, 'unchanged')
  round_no_call_on_mock_time: mutant "a Connect re-run timer started only while Syncing" fails 1 of 23 cases, e.g. Node check 6 failing (N4) gives (1, 'changed'), the row expects (0, 'unchanged')
plan-d23-mutants: 121 rows new or changed since 21fd767, 121 with a Catches cell, 162 mutants run against their rows' values, 42 spec texts checked; 0 problems
```

`bash scripts/plan-gate-d23.sh` (full, no `KEEP_TARGET`), run on cd92125 plus the
amend's diff (the content of 3714000), `CARGO_TARGET_DIR`
`/scratch/code/shibboleth/rw-plan-gate-d23-target`, which the gate removed at its end
with `rm -r` (checked: gone). New this fold: the `timers` check and its red proof.
The "inner: FAIL" and "regtest: FAIL" lines are the gate's own red proofs, as
designed. Output, cargo's "Git tree is dirty" lines and blank lines removed:

```
Preparing worktree (detached HEAD cd92125)
PASS working tree's diff applied to the scratch tree
Preparing worktree (detached HEAD 922027fe)
plan-gate-d23: refugium-wallet cd92125 plus 2 uncommitted files, mr 922027fe, plan design/IMPLEMENTATION_PLAN_mr_gui_v1.md
PASS D23-0 lock diff is mr-codec's source line only
PASS D23-0 wizard_texts.rs: 2 paths repointed
PASS linux: fmt
PASS linux: nextest (full)
     Summary [  13.384s] 189 tests run: 189 passed, 4 skipped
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
  D23-8 default 6: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(round_screens) & (test(=round_scree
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
plan-d23-coverage: ok: 272 tests, D23-0 7, D23-1 17, D23-2 52, D23-3 53, D23-4 25, D23-5 55, D23-6 23, D23-7 33, D23-8 7
PASS coverage --check
plan-d23-placement: 50 phase references checked, 0 misplaced
PASS placement check
plan-d23-refs: 61 spec ids checked against draft 24 (E 24, R 12, N 7, U 7, CHK 11 rows), 52 journey rows (JC 12, JR 26, JS 14), 13 stale-name patterns; 0 problems
PASS refs: no stale rule, every cited id and journey id is draft 24's
plan-d23-mutants: 121 rows new or changed since 21fd767, 121 with a Catches cell, 162 mutants run against their rows' values, 42 spec texts checked; 0 problems
  mutant lines: 162
PASS mutants: every new or changed row's named mutant fails its values
plan-d23-timers: at b11fae88, crates/mr-gui/src/ timer lines: `child.rs` 5 and `launcher.rs` 4; 0 problems
PASS timers: the base's mr-gui timer lines are the ones round_no_call_on_mock_time prints
plan-d23-inventory: 13 test files hit, 13 listed, 36 goldens (108 files), 0 problems
PASS inventory: every grep hit listed, counts equal
    regtest: Core 310100: 2 of 2 rows passed
PASS regtest.sh Core 31.1, rows pass (exit 0)
    regtest: Core 260000: 1 of 1 rows passed
PASS regtest.sh Core 26.0, rows pass (exit 0)
    regtest: FAIL [   0.003s] (2/2) refugium-node::regtest_node regtest_core31_checks_pass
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
PASS RED timers (round_no_call_on_mock_time's child.rs count 4, the base has 5): exit 1: plan-d23-timers: FAIL the row does not print the base's counts: want "counts of matching lines, `child.rs` 5 and `launcher.rs` 4 ("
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
  inner: plan-gate-d23: 11 passed, 2 failed (refs inventory)
NOT COVERED: scripts/regtest.sh on a real Core (its block runs here on stub crates and fake bitcoind binaries only), ci/regtest/get-core.sh and the regtest job (written in D23-2); the windows job (needs a Windows host) and g13 (self-hosted: its preflight red proof and syntax only); whether a RED row's Expected matches the spec (the mutant check runs a hand-written one-row model of the spec per new or changed row and shows the named mutant failing the row's values, not that the model is the spec or that the implementer's test asserts them; rows unchanged since draft 9 have no mutant), and whether a row asserts only what its phase builds (the placement check reads phase references, not Expected cells); whether a cited id is the right one for its row (the refs check proves only that it exists in draft 24) and stale names outside its pattern list; whether each inventory disposition is right; rows the fixtures above do not name (check_plate_of_another_wallet has no fixture, FOLLOWUPS tests M-5); timers written outside the four scanned patterns (the timer baseline counts only those); the Slint screens.
plan-gate-d23: 101 passed, 0 failed
```

## 4. STOPs

None. Every fix is the reviewer's text, a ruling (MR-2, MR-3) or a seam decision
this plan already owns ("fixed here, not by the implementer"), each named above.

Open points the build may meet (not STOPs here: no row asserts them):

- The consent tick while the node is not Synced (tests M-1, build M-2): *Known open
  points* names it as a D23-3 STOP before GREEN.
- MR-3 does not say when the "This Mint was refused" panel goes (at the next Mint's
  result, or at a change to steps 1 to 3 that clears the card). No row asserts it;
  under the implementer protocol it is a D23-3 STOP if the build needs it.

## 5. Not covered

The gate's NOT COVERED line (above), which now also names timers written outside the
four scanned patterns. Also: the I-2 row's states are the ones the reviewer and this
fold listed; the mutant models are hand readings, not the build; no review has run
on this fold.
