# GUI plan draft 9 (lane D23), review r2 fold

Author: Opus, medium effort (Brian approved, 2026-10-19), from the brief
`coordinator/briefs/gui-plan-d23-r2-fold.md`. Fold commit ceb7fe8 on
`plan/ui-create-restore` (PR #21), from 1cdac7f. Reports folded:
`gui-plan-d23-r2-tests.md` (0C/3I/11M/1N) and `gui-plan-d23-r2-build.md`
(0C/2I/5M/2N); 5 Importants, no overlaps.

## Per finding

| Finding | Fixed how | Deviation, and why |
|---|---|---|
| tests I-1 | `balance_rescan` (D23-6) gains the reviewer's clause: at E13 Balance refreshes at once, `listunspent` and `getbalances` read again after the last `rescanblockchain`, no amount read before or during the Rescan shown after it (scripted Core whose `listunspent` changes mid-Rescan); `run_e13_end_without_error`'s Pins say "Balance's refresh: `balance_rescan`, D23-6"; reconciliation r7 restore M1 is "D23-5, D23-6" with both tests | none in the plan; the spec lists Balance's refresh triggers and a Rescan's end is not one, so it is spec erratum D23-E12 |
| tests I-2 | new row `receive_shown_only_when` (`receive.rs`, D23-6, Pins `RCV-0; PMD-7o, PMD-7p; D23-E13`), the reviewer's text; the coverage table lists it under RCV-0 | none in the plan; the spec's Receive paragraph names only check 10, so the rule is spec erratum D23-E13 |
| tests I-3 | `create_step4_save_text_file`'s Expected gains the reviewer's clause (save, change, new Mint: the question again; Mint twice: still saved) | none |
| build I-1 | ruling R4 (Brian, the reviewer's rule) in "D23 rulings"; a new paragraph "Existing tests and goldens" after "Test conventions" with the rule, the hooks named (`shell::install(&app, fixtures::profiles())`, `invoke_open_profile(<i>)`, `invoke_navigate`, `wizard::load`/`with_model`, the screenshot harness's shots) and the inventory table; D23-2 changes the start screen, D23-3 adds "Create a setup", D23-4 points "Open a setup from its plates" at Restore; each phase's commits name the re-bless commit | the reviewer had "Create a setup" open the stand-in wizard from D23-2; the stand-in wizard needs an open profile (`navigation_needs_a_profile`) and §6 "This round" has no profile picker, so the button is added in D23-3 instead. D23-3's goal no longer says the existing wizard "becomes" the round's Create: under R4 the stand-in wizard is kept and the round's Create is a new route, so no wizard test contradicts the round and none is rewritten (the reviewer's "a wizard test walking steps 6 to 9 or the stand-in Mint" assumed the wizard was converted). D23-3's GREEN no longer allows removing stand-in texts (R4 keeps them) |
| build I-2 | `scripts/regtest.sh` is printed in full in "Test conventions" (the reviewer's step 4: nextest's exit status first, then the `Summary` line's run and passed counts against `EXPECT_`; the passed line only after both); D23-2's GREEN quotes a real red run (a scratch edit of `regtest_core31_checks_pass`'s expected version); the `regtest` gate row says the same | the reviewer's red run "with `RW_CORE_VERSION` forced wrong" cannot be done from outside, since the script sets it from `bitcoind -version`; the scratch edit gives the same failing row. The script is printed whole (not described) so the gate can extract and run it |

## Inventory (build I-1)

Found by the grep the plan names (`grep -rlE '<pattern>' crates/*/tests --include='*.rs'`,
the same pattern after `#[cfg(test)]` in `crates/*/src/**/*.rs`, `git ls-files
'crates/mr-gui/tests/goldens/*.png'`): 13 test files (12 under `tests/`, plus
`crates/mr-gui/src/shell.rs`'s test module) and 36 goldens (108 PNGs). Dispositions:
rewritten 2 files (`behaviour.rs`: `start_screen_lists_every_profile` in D23-2 and
D23-3, `start_actions_need_no_profile` in D23-4; `keyboard.rs`:
`keyboard_only_from_start_to_a_screen` in D23-2 and D23-3); re-pointed to the hooks in
D23-2, assertions unchanged, 5 files (`behaviour.rs`, `dashboard_behaviour.rs`,
`scroll.rs`, `wizard_keyboard.rs`, `wizard_behaviour.rs`); kept 6 (`accessibility.rs`,
`dashboard_accessibility.rs`, `wizard_accessibility.rs`, `shell_model.rs`,
`wizard_model.rs`, `shell.rs`'s `routes_round_trip`, extended when a route is added);
`wizard_texts.rs` its D23-0 paths only; goldens `shell-start` and `shell-start-narrow`
re-blessed in D23-2 and D23-3, the other 34 kept. No test is deleted. The gate re-runs
the greps, checks every hit is listed and each listed file's `#[test]` count equals
the table's (`scripts/plan-d23-inventory.py`).

## Placement moves (brief step 3)

Every row and follow-up assignment was read against the phase list; phase references
are now machine-checked (`scripts/plan-d23-placement.py`: 48 references, 0
misplaced). Moves:

1. `restore_rail_six_steps`: D23-4 to D23-5 (the rail's step 6 is built in D23-5; it
   also asserts step 6 renders the model). D23-4's `restore_screens_render_model` says
   steps 1 to 5. Counts: D23-4 26 to 25, D23-5 53 to 54.
2. `reconnecting_end_runs_no_step6` (D23-2): "check 10 and the refresh wait for the next
   Watching" moved to `run_e16_reconnecting_ends` (D23-5) and `balance_refresh` (D23-6);
   D23-2 asserts the paused flag and that no run job is requested.
3. `node_screen_only_when_defaults_fail` (D23-2): "from any screen needing the node"
   moved to `round_entry_points` (D23-8), which names those screens.
4. `watch_item8_watching` (D23-5): "Continue opens §12.2" moved to `round_entry_points`
   (D23-8); D23-5 asserts Continue enabled.
5. `receive_descriptor_r` (D23-6): Send's change step under PMD-7b moved to
   `send_change_address` (D23-7); reconciliation r1 restore M6 is "D23-6, D23-7".
6. `run_e13_end_without_error` (D23-5): Balance's refresh moved to `balance_rescan`
   (D23-6), as tests I-1.
7. `restore_run.rs`'s preamble: a cell's effect on §12.2's or §12.3's screens is asserted
   in D23-5 as the machine's output value, on the screens by D23-6 and D23-7's rows.
8. D23-1: `legend_minted_seeds_variant` and `legend_restore_variants` assert `mr_panel`'s
   context values (the screens are D23-3's and D23-4's rows); D23-1 builds the guarded
   text field as one shared Slint component and `seed_rule_clears_clipboard_after_paste`
   tests it alone.

Moves 2, 5 and 8 also do what r2 tests M-1, tests M-3 and build M-5 asked; FOLLOWUPS
says so on those lines. The follow-up assignments of the reconciliation table and of
`gui-plan-d23-r1-deferred-minors` were checked: only r1 restore M6 and r7 restore M1
needed a second phase. Coverage: 274 tests (was 273).

## Rulings against the spec

| Ruling or fix | Spec |
|---|---|
| R4 (existing tests and goldens) | no spec text affected (§6 "This round" already has no profile picker and no lost-computer report, which the start-screen rewrites assert) |
| tests I-1 | D23-E12, §12.2 Balance's refresh bullet. Why: the last mid-Rescan read would show partial amounts with no warning for up to 60 seconds |
| tests I-2 | D23-E13, §12.2 Receive's first paragraph. Why: a scan not done gives 0 for a paid index, so a used address would be handed out |
| tests I-3 | no spec text affected (§8.3 already says "a Minted card not saved") |
| build I-2 | no spec text affected |
| placement moves | no spec text affected |

The spec's errata header now says the list also holds the plan's review folds' errata.

## Gate output (`KEEP_TARGET=1 scripts/plan-gate-d23.sh`, on 1cdac7f plus the fold's diff, before the fold commit)

The first full run failed 16 checks: on a cold target dir, `cargo build -p mr-cli -p
mr-codec --example d23_record` builds only the example (cargo's `--example` selects
targets for every package), so no `mr` binary existed; r1's run passed on a warm
target. The script now builds `mr-cli` and the example separately. Second run, in
full (cargo's "Git tree is dirty" warnings removed):

```
Preparing worktree (detached HEAD 1cdac7f)
PASS working tree's diff applied to the scratch tree
Preparing worktree (detached HEAD 922027fe)
plan-gate-d23: refugium-wallet 1cdac7f plus 4 uncommitted files, mr 922027fe, plan design/IMPLEMENTATION_PLAN_mr_gui_v1.md
PASS D23-0 lock diff is mr-codec's source line only
PASS D23-0 wizard_texts.rs: 2 paths repointed
PASS linux: fmt
PASS linux: nextest (full)
     Summary [  13.831s] 189 tests run: 189 passed, 4 skipped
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
  D23-2 default 50: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(transport) & (test(=rpc_request_is
  D23-2 regtest 4: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_core31_checks_pass, regtest_co
PASS D23-2 default filter parses (0 of its rows exist yet)
PASS D23-2 as printed fails closed before its files exist
PASS D23-2 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-3 default 50: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(create_round) & (test(=create_step
PASS D23-3 default filter parses (0 of its rows exist yet)
PASS D23-3 as printed fails closed before its files exist
  D23-4 default 25: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(restore_check) & (test(=restore_ca
PASS D23-4 default filter parses (0 of its rows exist yet)
PASS D23-4 as printed fails closed before its files exist
  D23-5 default 48: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(restore_watch) & (test(=watch_item
  D23-5 regtest 6: scripts/regtest.sh <core-bin-dir> on Core 31.1 and 26.0 (rows: regtest_restore_fresh_watching, regtes
PASS D23-5 default filter parses (0 of its rows exist yet)
PASS D23-5 as printed fails closed before its files exist
PASS D23-5 regtest rows listed (run by scripts/regtest.sh, D23-2)
  D23-6 default 26: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(balance) & (test(=balance_shown_on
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
plan-d23-coverage: ok: 274 tests, D23-0 7, D23-1 17, D23-2 54, D23-3 50, D23-4 25, D23-5 54, D23-6 28, D23-7 33, D23-8 6
PASS coverage --check
plan-d23-placement: 48 phase references checked, 0 misplaced
PASS placement check
plan-d23-inventory: 13 test files hit, 13 listed, 36 goldens (108 files), 0 problems
PASS inventory: every grep hit listed, counts equal
    regtest: Core 310100: 3 of 3 rows passed
PASS regtest.sh Core 31.1, rows pass (exit 0)
    regtest: Core 260000: 1 of 1 rows passed
PASS regtest.sh Core 26.0, rows pass (exit 0)
    regtest: FAIL [   0.003s] (1/3) refugium-node::regtest_node regtest_core31_checks_pass
    regtest: Core 310100: nextest exited 100 (log: target/regtest-310100.log)
PASS regtest.sh RED: a failing row (exit 1)
PASS RED: that run printed 'Starting 3 tests' (the old Starting-count check would have passed it)
    regtest: Core 310100: 3 rows run, 3 passed, expected 4 (log: target/regtest-310100.log)
PASS regtest.sh RED: a wrong count (exit 1)
    regtest: /scratch/code/shibboleth/rw-plan-gate-d23-regtest-stub/bin25: not Core 31.1.0 or 26.0.0
PASS regtest.sh RED: not Core 31.1 or 26.0 (exit 1)
PASS RED coverage --check (a row renamed): exit 1: plan-d23-coverage: the plan's coverage table is stale; regenerate it
PASS RED placement (a reconciliation phase wrong): exit 1: plan-d23-placement: MISPLACED reconciliation r7 restore M1 (Rescan's end screen): `balance_rescan` is D23-6, text says D23-5
PASS RED inventory (scroll.rs's row removed): exit 1: plan-d23-inventory: MISSING crates/mr-gui/tests/scroll.rs: a grep hit not in the inventory table
PASS RED codec-check (two mr-codec copies): exit 1: codec-check: 2 copies of mr-codec:
PASS RED check-unwrap-deny (refugium-view's deny removed): exit 1: unwrap-deny: crates/refugium-view/Cargo.toml does not deny clippy::unwrap_used
PASS RED deny (png banned): exit 2: error[banned]: crate 'png = 0.18.1' is explicitly banned
PASS RED xvfb-tests (a row that does not exist): exit 4: error: no tests to run
PASS RED g13-repro (no G13_BUILD_DIR): exit 2: g13: G13_BUILD_DIR=/scratch/code/shibboleth/rw-plan-gate-d23-no-such-dir does not exist; an admin creates it once, owned by the CI user, mode 0755
PASS RED cite check (a citation past the file's end): exit 1: MISS range crates/mr-codec/src/export.rs:999999-
PASS RED plan-gate-d23.sh itself (static part, scroll.rs's inventory row removed): exit 1: FAIL inventory
  inner: FAIL inventory
  inner: plan-gate-d23: 12 passed, 1 failed (inventory)
NOT COVERED: scripts/regtest.sh on a real Core (its block runs here on stub crates and fake bitcoind binaries only), ci/regtest/get-core.sh and the regtest job (written in D23-2); the windows job (needs a Windows host) and g13 (self-hosted: its preflight red proof and syntax only); whether any RED row can fail or its Expected matches the spec, and whether a row asserts only what its phase builds (the placement check reads phase references, not Expected cells); whether each inventory disposition is right; rows the fixtures above do not name (check_plate_of_another_wallet has no fixture, FOLLOWUPS tests M-5); the Slint screens.
plan-gate-d23: 89 passed, 0 failed
```

Red proofs are in the output above: `scripts/regtest.sh` as printed, extracted and run
on stub `refugium-node`/`refugium-view` crates, exits 1 on a failing row (`regtest:
FAIL … regtest_core31_checks_pass`, "nextest exited 100", while nextest had printed
`Starting 3 tests`, which the old check would have passed), on a wrong count and on a
wrong Core; `plan-d23-coverage.py --check`, `plan-d23-placement.py`,
`plan-d23-inventory.py`, `codec-check.sh`, `check-unwrap-deny.sh`, `deny.sh`,
`xvfb-tests.sh`, `g13-repro.sh` (preflight) and the cite check each exit non-zero on
one broken input with the line shown; and `plan-gate-d23.sh` itself, static part on a
plan copy with `scroll.rs`'s inventory row removed, exits 1 with `FAIL inventory` (12
passed, 1 failed). `ci/regtest/get-core.sh` is written in D23-2 and has no red proof
here.

## STOPs

None.

## Not covered

From the script: scripts/regtest.sh on a real Core (its block runs here on stub crates
and fake bitcoind binaries only), ci/regtest/get-core.sh and the regtest job (written
in D23-2); the windows job (needs a Windows host) and g13 (self-hosted: its preflight
red proof and syntax only); whether any RED row can fail or its Expected matches the
spec, and whether a row asserts only what its phase builds (the placement check reads
phase references, not Expected cells); whether each inventory disposition is right;
rows the fixtures above do not name (check_plate_of_another_wallet has no fixture,
FOLLOWUPS tests M-5); the Slint screens.

Minors and Nits of both reports are in `design/FOLLOWUPS.md`
`gui-plan-d23-r2-deferred-minors` (status `deferred-minor`, owning phase per item), not
fixed, except where a placement move covered one (above). The gate's target dir,
logs and scratch worktrees were removed with `rm -r` after the run.
