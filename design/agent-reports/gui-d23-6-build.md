# GUI D23-6 build report: Balance and Receive

Implementer: Opus, one implementer (plan lane D23, "Implementer protocol").
Branch `build/d23-6` off `origin/main` babe4de (PR #32 merge), worktree
`/scratch/code/shibboleth/rw-build-d23-6`, target dir
`/scratch/code/shibboleth/rw-build-d23-6-target`. Draft PR #34 (no `.github/`
change; no golden changed).

## Outcome

All 23 planned rows written by their exact names (21 default, 2 regtest),
failing at RED (they do not compile), passing at GREEN; 1 row added for STOP 2.
Two STOPs, both built provisionally with option A. Every gate job green locally
on c1f5e5f (the code head). Mutation pass: 18 wrong implementations named by
the rows' Catches cells (plus one for STOP 2) each make their row fail.

Pin check: mnemonic-refugium `origin/master` is 922027fe, the plan's pin.

## Rows: planned vs written vs added

| File | Planned | Written | RED | GREEN |
|---|---|---|---|---|
| `crates/refugium-view/tests/balance.rs` | 9 | 9 | does not compile | pass |
| `crates/refugium-view/tests/receive.rs` | 11 | 11 (+1 added) | does not compile | pass |
| `crates/mr-gui/tests/balance_behaviour.rs` | 1 | 1 | does not compile | pass |
| `crates/refugium-view/tests/regtest_balance.rs` | 2 | 2 | does not compile | pass (31.1) |

Planned 23, written 23, added 1 (`stop_2_address_not_kept_across_runs`, STOP 2).
No row passed at RED. `receive_shown_only_when` is written to plan review r3
tests I-1's fix text (FOLLOWUPS `gui-plan-d24-r3-tests-i1-owed-to-build`, now
closed): each of items 1 to 8 starts from Address ready and is reached by the
event the report lists. Shared fixtures: `tests/balance_support/mod.rs`; D23-5's
regtest harness moved unchanged to `tests/regtest_support/mod.rs` (its rows still
pass on both Cores).

RED test code fixed in GREEN, no assertion's meaning changed: the "calls after
`n`" helper skipped by call count while `n` was an event count (it could have
hidden a call in `receive_shown_only_when`); `receive_not_tied_repeats_line`
rewritten to STOP 1's provisional option A; one clippy `from_ref`.

## STOPs

1. `design/agent-reports/gui-d23-6-stop-1.md`: **the build contradicts the row.**
   After "Checked, not every seat tied" (S5-2), mr 922027fe's `api::address`
   refuses with code 1 for every seat combination tried, so Address ready's
   repeated verify line (§12.2, MD23-10) cannot show. It fails closed (mr's
   refusal state, no address). Provisional A: the row pins mr's refusal on the
   real call, and the spec's repeat on a constructed code-0 outcome.
2. `design/agent-reports/gui-d23-6-stop-2.md`: **the spec is silent.** Does
   Receive's earlier address come back once Balance shows amounts again after a
   new run reached Watching? Provisional A: no address until the next Receive
   read (opening Receive always reads). Added row
   `stop_2_address_not_kept_across_runs`.

## What GREEN built

- refugium-view `balance`: `BalanceModel` ("What Balance shows", conditions
  then items 1 to 8, first that applies; Refresh's gate); the Balance read job
  (`run_read`: `getblockchaininfo`, `getwalletinfo` on N, and only with
  `scanning` false `listunspent [0]` and `getbalances`); `sats`/`sbtc` (decimal
  text to satoshis, never `f64`); the `parent_descs` split, member rows and the
  fold, the `getbalances` line; the Receive read job (`run_receive`: R, the
  smallest unused index 0 to 999, `api::address` at this read's tip, item 4's
  states, PMD-7b with no call); `AddressApi`/`RealAddressApi`.
- refugium-view `restore`: a run counter and `WatchStamp` (a read counts only
  after the latest run reached Watching), the kept results' inputs and S5-2
  line, `latest_run_lines` (item 5's text).
- refugium-node: `ScriptedCore::reply_text` (debug-only fake).
- mr-gui: `balance_round.rs`, `ui/round/balance.slint`, routes `Balance` and
  `RoundReceive`; Restore step 6's Continue opens Balance; Receive's Copy goes
  through `RoundBridge.copy-excluded` (`Clipboard::set_text_excluded`, arboard's
  `exclude_from_history` on Linux, Windows and macOS) with
  `round_timers::ClipboardClear` (60 s, clears only if the clipboard still holds
  the address). chrono 0.4.45 becomes a direct mr-gui dependency for the read
  line's local `hh:mm` (already in the graph through Slint with `clock` on;
  Cargo.lock gains one line).
- `scripts/regtest.sh`: `EXPECT_310100=10` (26.0 stays 2).

## Readings taken (for the reviewer; not STOPs)

1. Receive's read runs only while Balance shows amounts (§12.2's parenthesis),
   so its Refresh is disabled with Balance's text in items 1 to 8 (item 8
   included); `receive_shown_only_when` requires no Receive call there.
2. Refresh disabled "with the text above": the item's lines joined by line
   breaks; while a job runs, that job's line.
3. Going Back from Receive to Balance opens Balance, so it reads (as from
   Restore's Continue).
4. A result a read cannot use (a missing field, an amount that is not decimal
   text) shows as row R10's text with "HTTP 200", as D23-2 STOP 3 (c) did.
5. A negative `getbalances` difference is shown with a minus sign.
6. A Receive read ended by row R10 or R14 replaces only Receive's address;
   Balance keeps its latest read's amounts.
7. With no member (0, 0) receive descriptor, the Receive read takes the job
   lock and ends with no Core call.
8. The S5-2 line Address ready repeats is the kept results' Check's, not a later
   Check's (row E4 keeps the kept results).
9. The read line's `<blocks>` has no thousands separator ("block 324700", as the
   plan's example).

## FOLLOWUPS reconciliation (owning phase D23-6)

Recorded on each line in `design/FOLLOWUPS.md` (commit d399264), 18 lines plus
the owed-to-build entry:

- Done with their rows: gui-plan-d23-r1 tests M-6, tests M-7 (via N-3's minus
  sign), gui-plan-d23-r2 tests M-7 (`amount` and `getbalances` through a read; `fee`, `value`
  are D23-7's), tests M-8, tests M-10 (Receive half), d24 tests M-5,
  gui-plan-d23-r2 build M-5 (clipboard seam), gui-plan-d24-r2 tests M-5
  (Receive's Refresh per item); `gui-plan-d24-r3-tests-i1-owed-to-build` closed.
- Confirmed: tests M-1 (no refresh timer), build N-2 (arboard excludes on all
  three OSes, no STOP).
- Built as the item's suggestion, spec text still deferred: d24 r1
  create-balance-send N-1, N-2, N-3; d24 r2 node-restore M-5.
- Still deferred (spec text frozen at draft 24, no build effect): r2 restore M1
  (locked outputs), d24 r1 create-balance-send M-2 and d24 r2 node-restore M-6
  (the read line has no date), tests N-2's `receive_open_rows_never` half
  (vacuous while slot 0 only).

## Gate (phase close)

Local, on c1f5e5f, each job run once, logs under
`/scratch/code/shibboleth/rw-d23-6-logs/gate/`:

```
fmt exit=0
nextest exit=0          Summary [ 24.767s] 452 tests run: 452 passed, 4 skipped
doc exit=0
clippy exit=0
clippy-win exit=0       (x86_64-pc-windows-gnu)
deny exit=0             advisories ok, bans ok, sources ok; self-test passed
codec exit=0
codec-self exit=0
unwrap exit=0           unwrap-deny: static checks passed
xvfb exit=0             Summary [ 6.955s] 4 tests run: 4 passed, 0 skipped
regtest31 exit=0        regtest: Core 310100: 10 of 10 rows passed
regtest26 exit=0        regtest: Core 260000: 2 of 2 rows passed
regtest-clippy exit=0
tree exit=0             (release graph enables no test-regtest)
toml exit=0             (no Cargo.toml enables test-regtest)
rows exit=0             Starting 21 tests across 3 binaries (1 test and 42 binaries skipped)
                        Summary [ 6.175s] 21 tests run: 21 passed, 1 skipped
stop-rows exit=0        1 test run: 1 passed
```

The phase's rows, by `python3 scripts/plan-d23-coverage.py
design/IMPLEMENTATION_PLAN_mr_gui_v1.md --filters D23-6`: "default 21" and
"regtest 2"; nextest started 21, the planned count; regtest.sh's own count check
passed (31.1: 10 = 8 earlier + 2 new; 26.0: 2, unchanged). The windows and g13
jobs are CI-only; PR CI is not waited on (Brian 2026-10-20).

Mutation pass (`/scratch/code/shibboleth/rw-d23-6-logs/mut/`): 18 Catches
mutants killed (list order, amounts during 5a's rescan, a read skipping
`scanning`, Refresh during a Mint, a stamp without the run, amounts kept after
E18, step 5's export in place of the kept results', `f64` amounts, 0
confirmations as Confirmed, change not with its member, no negative line, the
session tip in the address request, R of any chain, `minconf` 1, Receive gated
on Synced alone, code 0 with no value as Ready, no repeated S5-2 line); one
first-try mutant was too weak (it left the E18 clear in place) and the full
form was killed; one survivor exposed STOP 2, whose row now kills it.

## Measurement points

- Commits (`git log babe4de..`): RED 1 (2b9fa2b); GREEN 1 (46e9c30); added row
  1 (c1f5e5f); STOP files 2 (b4a1faa, 730da9b); FOLLOWUPS 1 (d399264); this
  report 1. No re-bless.
- RED rows: planned 23, written 23, added 1.
- STOPs: 2 (stop-1 contradicts the build; stop-2 silent); rulings pending.
- Gate failures before the first green gate, by job (all before the GREEN
  commit; the phase-close gate passed on its first run): rows 1 (four row
  failures on first GREEN run: three from the RED helper's event/call count,
  one STOP 1), clippy 2 (`cloned_ref_to_slice_refs` in a RED row; a complex
  type), mutation 1 survivor (STOP 2).
- Size (`git diff --stat babe4de..c1f5e5f`): 38 files changed, 5124
  insertions(+), 392 deletions(-) (36 files, +4998 / -392 outside `design/`;
  no PNG).
- Tests added: 24 (21 default, 2 regtest, 1 added row).
- Wall-clock: branch 2026-10-20 14:21 -0700; RED 14:43; GREEN 15:02; local gate
  green 15:08; draft PR #34 15:09; merge pending.
