# GUI D23-5 build report: Restore step 6: the watch wallet and its run state

Implementer: Opus, one implementer (plan lane D23, "Implementer protocol").
Branch `build/d23-5` off `origin/main` ba4eab5 (PR #31 merge), worktree
`/scratch/code/shibboleth/rw-build-d23-5`, target dir
`/scratch/code/shibboleth/rw-build-d23-5-target`. Draft PR #32 (no
`.github/` change; no golden changed).

## Outcome

All 55 planned rows written by their exact names (49 default, 6 regtest),
failing at RED, passing at GREEN; no row added, no STOP. Every gate job
green locally on ad6cbd9 (the code head). Mutation pass: 17 of 17 wrong
implementations named by the rows' Catches cells make their row fail.

Pin check: mnemonic-refugium `origin/master` is 922027fe, the plan's pin.
Facts run before RED on `mr` 922027fe: the restore set's export at
324,700 / 1,790,985,704 gives 34 descriptors; on `--network regtest` the same
34 (only the network and bitcoin.conf lines differ), so the regtest rows use
the signet card on `Network::Regtest` (PMD-1's fallback not needed).

## Rows: planned vs written vs added

| File | Planned | Written | RED | GREEN |
|---|---|---|---|---|
| `crates/refugium-view/tests/restore_watch.rs` | 19 | 19 | does not compile | pass |
| `crates/refugium-view/tests/restore_run.rs` | 28 | 28 | does not compile | pass |
| `crates/refugium-view/tests/regtest_restore.rs` | 6 | 6 | does not compile | pass (31.1: 6; 26.0: 1) |
| `crates/mr-gui/tests/restore_behaviour.rs` | 2 | 2 | compile, fail (step 6 cannot be opened: no rail tab "Step 6, Watch wallet, reached"; `invoke_open_step(6)` false) | pass |

Planned 55, written 55, added 0. No row passed at RED. Shared fixtures:
`crates/refugium-view/tests/watch_support/mod.rs` (the restore set, a
constructed `SetApi`/`MintApi` for the other-setup and fast rows, a live run
on its own thread whose progress the test feeds by hand).

FOLLOWUPS-driven cases inside planned rows (no new row): consent ticks in
`run_inputs_disabled_per_job` (d24-r1 tests M-2); a new run's own start after
row E6 in `elapsed_display_text` (M-6); steps 1 to 4 by the rail and the
flow's Back in `run_e02` (M-8); tips 324,700 and 324,701 in
`watch_each_session_current_tip` (r3 N-1, d24-r2 N-1); window-holding
fixtures with bounded attempts in the race rows (r1 tests M-8).

RED test code fixed in GREEN, no assertion's meaning changed:
`Live::wait_call` waits for a call this run made (it matched the previous
run's last call); `run_e06`'s count is the last import's (the first run of
"Try again" imports too); `run_e26`'s Check case asserts the kept results'
Watching (after a Check, step 6 shows "Watch this setup", row E3);
`watch_item5_scanning` counts calls after the run; `restore_rail_six_steps`
waits for the wallet-file screen with `settle_until` (the waiting run holds
the job lock); clippy (a boxed enum variant, a type alias, a redundant
closure).

## What GREEN built

- refugium-node: `Core::call_named` (createwallet's five named arguments, a
  JSON-RPC `params` object) and `Core::check_cookie` (item 7's cookie read,
  nothing sent), on HttpCore, ScriptedCore (`Event::NamedCall`,
  `Event::CookieCheck`, `cookie_check`) and the screenshot harness's NoCalls;
  `JobRun::call_named`, `JobRun::check_cookie` (rows R12, R13).
- refugium-view: `restore::run` (items 2 to 7 as the Run job; `run_watch`,
  `Progress`, `wallet_name`; `scanning.progress` read from its decimal text);
  `restore::watch` (the state machine: the session facts, "scanned" held by
  the node's results epoch, the kept results, step 6's view, `amounts` as the
  machine's output for §12.2/§12.3); Check moved to `restore::check` with
  PMD-1's `mr_network`; step 6 opens from the rail; the flow's Back; texts in
  `restore::texts`. serde_json becomes a normal dependency (same version,
  already in the graph, Cargo.lock unchanged).
- mr-gui: `round_timers.rs` (`ElapsedRedraw`, the once-a-minute redraw);
  `restore_round.rs` runs each run on a worker, progress and end back in order
  on the UI thread, stamped with the `MonotonicClock` `shell::install` is
  given; `ui/round/restore.slint` Step6 and the flow's Back.
- scripts/regtest.sh: `EXPECT_310100=8`, `EXPECT_260000=2`.

## Readings taken (for the reviewer; not STOPs)

Each is a reading of the spec's text, recorded so the whole-diff review can
re-grade it; none changes a text, a refusal or a state the spec gives.

1. Items 4 and 5 are two `getwalletinfo` calls, as §12.1 lists them (item 4
   the wallet's kind, item 5 its `scanning`).
2. Item 7's "read `txcount` before the import's first call (for 5a: before its
   first `rescanblockchain`)" is its own `getwalletinfo`, sent just before that
   call (after `listdescriptors`); item 5's read is not reused.
3. The wallet-file screen shows before the session's first creation: "Back"
   (row E8) creates nothing, so the next run that would create N shows it
   again; only "Create the wallet" (row E7) marks it shown for the session.
4. With no step 6 results (rows E1, E18, E25), step 6 shows "Watch this
   setup", disabled, and, while the node is not Synced, the node state's text
   above it (FOLLOWUPS `ui-spec-d24-r1-node-restore-deferred-minors` M-5's
   suggestion; §12.1 after item 8 names Node not reachable as a run's end
   state).
5. Step 6 shows the Run job's line (§4.2.1) for the items that have no text of
   their own (items 2 to 5); mr's `-blockfilterindex=1` line stays shown from
   before the first import call through the import and item 7's passes.
6. Watching shows the state's name, "Watching", and enables step 6's
   Continue; until D23-6 builds §12.2 the press only logs.
7. "Watch this setup" pressed on step 5 starts the run and opens step 6.
8. The flow's own Back (rows E2, E3: "the step rail or the flow's own Back")
   is a "Back" button on steps 2 to 6, opening the step before; it is hidden
   while step 6 shows the wallet-file screen, whose "Back" is row E8's answer.
9. A result the run cannot read (a null-`error` reply missing a field the run
   reads) ends the run in Core refused with the HTTP-status text "HTTP 200",
   as D23-2 STOP 3 (c), provisional, did for a tip read. `getwalletinfo`
   with no `private_keys_enabled` or `descriptors` is Wallet unusable (item
   4's "otherwise"); with no `scanning` it is Scanning at 0 % (item 5's "not
   `false`"). Core 26.0 and 31.1 send every field (the regtest rows).
10. Row E6's gate follows its Before literally (latest run ended Import
    failed, Core refused or Scanning; kept results; Synced; no job), also
    after a newer Check, when step 6 shows "Watch this setup" instead (row
    E3), so its button is not on screen.
11. A run whose worker thread cannot start gives the lock back and ends as
    row E8 (no call, kept results cleared).
12. The session facts the run changes are applied as its progress arrives
    ("scanned" cleared before the first import call, the session's setup set
    when item 4 passes), and E13's "scanned" on its end.

## STOPs

None. The readings above are the points a reviewer may re-grade.

## FOLLOWUPS reconciliation (owning phase D23-5)

Recorded on each line in `design/FOLLOWUPS.md` (commit bbc1293), 24 lines:

- Done, with their rows: r1 restore M4, r2 restore M2 (5a), r11 restore M1,
  r11 restore N1 (PMD-7q); plan reviews r1 tests M-8 and M-12, r3 tests N-1,
  d24-r1 tests M-2, M-6, M-8, d24-r2 tests N-1.
- Confirmed by a row (closed earlier): r5 send M-3, r7 restore M3, r8 restore
  M3 (the r9 must-decide entry is already closed).
- Still deferred (spec text frozen at draft 24, no build effect): r1 restore
  M3, r2 restore M5, r5 restore M2, r10 restore N1, r3 tests M-7, d24-r1
  node-restore M-3, M-4, M-5 (built as its suggestion, reading 4), M-7, M-8
  (built on `std::time::Instant`).

## Gate (phase close)

Local, on ad6cbd9, each run once, logs under
`/scratch/code/shibboleth/rw-d23-5-logs/gate/`:

```
fmt exit=0
nextest exit=0          Summary [ 23.080s] 430 tests run: 430 passed, 4 skipped
doc exit=0
clippy exit=0
clippy-win exit=0       (x86_64-pc-windows-gnu)
deny exit=0             advisories ok, bans ok, sources ok; self-test passed
codec exit=0
codec-self exit=0
unwrap exit=0           planted unwraps fail; the unplanted tree passes
xvfb exit=0             Summary [ 8.757s] 4 tests run: 4 passed, 0 skipped
regtest31 exit=0        regtest: Core 310100: 8 of 8 rows passed
regtest26 exit=0        regtest: Core 260000: 2 of 2 rows passed
regtest-clippy exit=0
tree exit=0             (release graph enables no test-regtest)
toml exit=0             (no Cargo.toml enables test-regtest)
rows exit=0             Starting 49 tests across 3 binaries (1 test and 39 binaries skipped)
                        Summary [ 18.655s] 49 tests run: 49 passed, 1 skipped
```

The phase's rows, by `python3 scripts/plan-d23-coverage.py
design/IMPLEMENTATION_PLAN_mr_gui_v1.md --filters D23-5`: "default 49" and
"regtest 6"; nextest started 49, the planned count; regtest.sh's own count
check passed on both Cores (8 = 2 earlier + 6 new; 2 = 1 + 1). The regtest
rows also passed three more times on 31.1 with no retry taken. The windows
and g13 jobs are CI-only; PR CI is not waited on (Brian 2026-10-20).

## Measurement points

- Commits (`git log ba4eab5..`): RED 1 (b6b3b7e); GREEN 2 (c3c61eb machine,
  ad6cbd9 wiring and screen); FOLLOWUPS 1 (bbc1293); this report 1. No
  re-bless, no STOP file.
- RED rows: planned 55, written 55, added 0.
- STOPs: 0.
- Gate failures before the first green gate, by job (all before or between
  the GREEN commits; the phase-close gate passed on its first run): rows 2
  (model rows: the four RED test defects above; GUI: `settle` on a waiting
  run), clippy 3 (collapsible `if`; large enum variant; redundant closure
  and type complexity), unwrap 1 (run before `round_timers.rs` was tracked:
  the planted copy takes tracked files only).
- Size (`git diff --stat ba4eab5..ad6cbd9`): 23 files changed, 6373
  insertions(+), 243 deletions(-) (no PNG).
- Tests added: 55 (49 default, 6 regtest).
- Wall-clock: branch 2026-10-20 12:36 -0700; RED 13:06; GREEN 13:17 and
  13:25; local gate green 13:32; draft PR #32 13:36; merge pending.
