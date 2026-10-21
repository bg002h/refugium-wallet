# GUI D23-8 build report: round close, per-screen checks

Implementer: Opus, one implementer (plan lane D23, "Implementer protocol").
Branch `build/d23-8` off `origin/main` 329a11c (PR #35 merge), worktree
`/scratch/code/shibboleth/rw-build-d23-8`, target dir
`/scratch/code/shibboleth/rw-build-d23-8-target`. Draft PR #38 (no `.github/`
change; no golden changed).

## Outcome

All 7 planned rows are written by their exact names, and I added 2 rows. Six
planned rows pass at GREEN. `round_entry_points` passes up to its Node-screen
cases and stays red on those, because of STOP 1. STOP 1 is not built and no
option is picked. Every other gate job is green on 2ba90d8.

The signet walk with Brian (D23-8's second half) is the coordinator's. It is
not in this build, and its report (`gui-d23-signet-walk.md`) is not here.

Pin check: mnemonic-refugium `origin/master` is 922027fe, the plan's pin.

## Rows: planned vs written vs added

| Row | File | RED (84d8a32) | GREEN (1d8d888) |
|---|---|---|---|
| `round_screens_contrast` | `round_screens.rs` | passes (reported) | passes |
| `round_screens_min_target` | `round_screens.rs` | fails: one-line fields 19 px high; single-letter tick boxes 38 to 43 px wide | passes |
| `round_screens_keyboard` | `round_screens.rs` | fails: Tab focuses selectable panel and Review lines with no ring | passes |
| `round_screens_accessible_names` | `round_screens.rs` | passes (reported) | passes |
| `round_entry_points` | `round_screens.rs` | fails: no control opens the Node screen from 10 cases | fails on the same 10 cases (STOP 1) |
| `round_no_call_on_mock_time` | `round_screens.rs` | passes (reported): 59 cases and the scan | passes |
| `xvfb_round_restore_window` | `xvfb.rs` (`#[ignore]`d) | fails: no hook, so no walk | passes |
| added `round_fields_take_seed_rule` | `round_screens.rs` | passes (reported) | passes |
| added `mr_panel_widget_lines` | `round_screens.rs` | passes (reported) | passes |

Planned 7, written 7, added 2:
- `round_fields_take_seed_rule` covers FOLLOWUPS gui-plan-d23-r1 tests M-1. It tries every enabled field on every screen of the tour.
- `mr_panel_widget_lines` covers gui-d23-1 M-4, which names D23-8 as its backstop.

How the rows are built:
- **The tour.** Rows 2 to 4, the seed-rule row and part of `round_entry_points` share one tour (`tour`). It walks one window through every screen the round adds, with a scripted Core and the real `api` calls:
  - the Node screen, Node not reachable and Synced, then the start screen;
  - Create steps 1 (Guided, Advanced) to 5, its save dialog and the close question;
  - Restore steps 1 to 6, including the wallet-file screen and Watching;
  - Balance, Receive, and Send with a Review and its save dialog.
- **Contrast.** The row reads the `Theme` tokens that the round's `.slint` sources draw with. It covers the round screens' files, the start screen, and the shared widgets and wizard parts they import, including multi-line values. Every text token must reach 4.5:1 and every control token 3:1 on every ground. A fill must also pair with its own text. A token the test cannot read fails.
- **Keyboard.** Tab stops are the controls plus the selectable text lines (read-only text inputs). Each Tab must show exactly one ring around one stop, every stop must be reached once, and the traversal must wrap.
- **No call on mock time.** The row runs 59 cases, each named: 43 at rest and 16 in progress, exactly the plan row's list. For each case it:
  - advances the test clock by 61 minutes, then the mock time by 61 minutes;
  - waits 150 ms and then 300 ms of real time, so a worker that a timer started can reach the fake;
  - asserts that the Core events are unchanged and the accessible screen is unchanged. The one allowed change is `Elapsed: 0 h 00 min` becoming `Elapsed: 1 h 01 min`, and that line must show exactly in the 9 cases that have it.

  The source scan uses the plan's four patterns, at `child.rs` 5 and `launcher.rs` 4. It also scans the wider pattern set from FOLLOWUPS M-4, unioned with the four. That set's base counts are from `git grep -c -E` at b11fae88: `child.rs` 6 and `launcher.rs` 4. A third check finds `Timer {` elements under `ui/`.
- **Entry points.** The row finds the Node-screen opener whatever its name. It presses each control of the case's screen in a freshly drawn window and checks that the Node screen's Port, Cookie file and Connect show. So no row text changes for any STOP 1 option.

## STOPs

1. `design/agent-reports/gui-d23-8-stop-1.md` (9af2157). The spec is silent. UI §4.2.1 opens the Node screen "from any screen that needs the node while it is not Synced" and names no control.
   - Options: A, a "Connect to your node" button beside each not-Synced text; B, the status bar's state as a button; C, A plus a Retry on Balance, Receive and Send in Node not reachable (which §4.2.1's "with 'Retry'" already asks for, d23-6 M3). I recommend C.
   - Restore's two cases pass already: step 1 is the Node screen.
   - Balance, Receive and Send in Not connected are reachable only through the `invoke_navigate` hook.
   - Not built; `round_entry_points` fails on those 10 cases only.

## What GREEN built (1d8d888)

- **One-line fields (`GuardedField`).** The text input fills its 44 px frame, with its text centred. Before, the input was 19 px high, so most of the frame took no press (§5.5).
- **`TickBox`.** It has `min-width: Theme.min-target`.
- **`SelectableText` (round/parts.slint).** The panel "What mr printed" lines and Send's Review lines (`Mono`) are read-only text inputs that take Tab focus. They now draw the focus ring while focused.
- **The debug-only hook `scripted-core-restore-set` (`src/test_hooks.rs`).**
  - `scripted_node()` gives a ScriptedCore that serves checks 1 to 9, a Check, step 6 and a Balance read for the restore set. The descriptors come from mr's export at startup, and the tips use `SystemClock.now()`.
  - `walk_restore_set` drives Restore to Watching, then Balance, then Send. It advances as each job ends, from the node's and Restore's change listeners through `invoke_from_event_loop`, with no timer. It reports each stage on stderr.
  - Release builds compile neither part. Clippy on mr-gui with `debug-assertions=false` passes.
- **`shell::install_round`.** It returns the node and Restore handles. `shell::install` keeps its signature and callers, and `child.rs` uses `install_round`.

## Readings (for the reviewer; not STOPs)

1. A modal (the save dialogs, the close question) blocks the pointer but not Tab. A keyboard user can reach and press controls behind it. The spec does not decide focus trapping. I did not change it, and the keyboard row counts those controls as stops.
2. Selectable text taking Tab focus is kept, now with a ring. The alternative was to drop it from the Tab order, which Slint 1.18's `TextInput` cannot do without disabling selection.

## FOLLOWUPS (2ba90d8)

- **Filed:** `gui-d23-3-whole-diff-deferred-minors`, with M-1 to M-3, N-1 and N-2 (re-grade process note 1).
- **Closed, each citing its fixing commit (process note 2):**
  - gui-plan-d23-r1 build M1: cdf177b.
  - gui-plan-d23-r2 build M-1: 561fc24.
  - gui-plan-d23-r2 build M-2: 4d90a95.
  - gui-plan-d24-r1 build M-4: 561fc24, and 1d8d888 for the hook.
  - gui-d23-1 M-4: closed by `mr_panel_widget_lines`.
- **D23-8's own items:**
  - r1 tests M-1: done.
  - d24-r2 tests M-4: done for D23-8's scan. Still open: an edit inside child.rs that keeps its counts, and D23-2's own scan.
  - d24-r1 tests N-1: done for D23-8's scan.
  - d24-r3 N-1: still deferred.
  - d23-r3 build M-2: not this phase's; it belongs to the coordinator's walk.
  - d23-5 M2 and d23-6 M2: backstops built.
  - d23-6 M3: points to STOP 1.
- **D23 close items:**
  - r1 build N1: done (the Status line).
  - r1 build N2: done in part.
  - r1 build M2 (the deny.sh pin): not bumped, as the brief said; it goes stale on 2026-11-02.
- STOP 1 has no FOLLOWUPS entry yet; the coordinator files the ruling entry as in earlier phases.

## Mutation pass (on 1d8d888; each mutant applied, its row run, the file restored)

16 mutants, all killed:

| Mutant | Row | Result |
|---|---|---|
| A repeated `slint::Timer` in `round_timers.rs` that re-runs a Connect | `round_no_call_on_mock_time` | killed: "a call on mock time" |
| The same timer, refreshing Balance | `round_no_call_on_mock_time` | killed: "a call on mock time" |
| A `getwalletinfo` poll from the elapsed redraw, so only while a run runs | `round_no_call_on_mock_time` | killed: "a call on mock time" |
| `slint::Timer` in `balance_round.rs` | `round_no_call_on_mock_time` | killed: "the four patterns" |
| `use slint::{Timer as …}` in `node_screen.rs`, which the four patterns miss | `round_no_call_on_mock_time` | killed: "the wider patterns" |
| A Slint `Timer {}` in `balance.slint` that refreshes | `round_no_call_on_mock_time` | killed: "a Slint Timer element" |
| `TickBox` without its min-width | `round_screens_min_target` | killed |
| The one-line input back at its preferred height | `round_screens_min_target` | killed |
| `SelectableText` without its ring | `round_screens_keyboard` | killed |
| Muted text in `control-edge` | `round_screens_contrast` | killed |
| Receive's Copy with an empty label | `round_screens_accessible_names` | killed |
| Step 6's Continue without `opened()` | `round_entry_points` | killed, by the tour's "Balance has amounts" assertion before the row's own call check |
| A fourth start-screen button | `round_entry_points` | killed: "the start screen's controls" |
| The guard's refusal off | `round_fields_take_seed_rule` | killed |
| No warning icon | `mr_panel_widget_lines` | killed |
| The hook serves no Balance read | `xvfb_round_restore_window` | killed: no amounts, Send disabled |

## Gate (phase close, on 2ba90d8; logs `/scratch/code/shibboleth/rw-d23-8-logs/gate/`)

```
fmt exit=0          nextest exit=100      doc exit=0           clippy exit=0
clippy-win exit=0   deny exit=0           codec exit=0         codec-self exit=0
unwrap exit=0       xvfb exit=0           regtest31 exit=0     regtest26 exit=0
regtest-clippy exit=0  tree exit=0        toml exit=0
rows exit=100       rows-xvfb exit=0      added-rows exit=0
nextest:  Starting 497 tests across 48 binaries (5 tests skipped)
          497 tests run: 496 passed, 1 failed (round_entry_points: STOP 1's 10 cases)
xvfb:     5 tests run: 5 passed
regtest:  Core 310100: 13 of 13 rows passed; Core 260000: 2 of 2 rows passed
rows:     Starting 6 tests (plan: 6 default rows) -> 5 passed, 1 failed (round_entry_points, STOP 1)
rows-xvfb: Starting 1 test (plan: 1 xvfb row) -> 1 passed
added:    Starting 2 tests -> 2 passed
```

The row counts match the plan: 6 default rows and 1 xvfb row, as printed by
`scripts/plan-d23-coverage.py --filters D23-8`. D23-8 adds no regtest row. The
`windows` and `g13` jobs run on PR CI; I did not wait for them, as the brief
says.

## Measurement points

- **Commits:**
  - RED 84d8a32.
  - STOP 9af2157.
  - GREEN 1d8d888.
  - FOLLOWUPS 2ba90d8.
  - This report, plus the metrics row.
- **Gate failures before the first green, by job:**
  - My own RED test defects, fixed before the RED commit:
    - contrast: two classification mistakes, the focus ring's inner ground ring and the network band counted as a control;
    - rows: a held-job wait that required no mr call, but a Check holds its mr worker across its tip read.
  - GREEN: 1 build failure (`accessible-role: text` resolved to the new `text` property) and 1 layout failure (a `TextInput` in a bare `Rectangle` got width 0), each fixed before the GREEN commit.
  - The phase-close gate's only red is STOP 1's row.
- **Size:** 10 files, +3074 / -44 (`round_screens.rs` alone is +2547; 1 STOP file; no PNG).
- **Tests added:** 9 (7 planned rows, 2 added rows).
- **Wall-clock:** branch 2026-10-20 17:33 -0700; RED 18:05; GREEN 18:18; mutation pass and gate until 19:05; merge pending.
