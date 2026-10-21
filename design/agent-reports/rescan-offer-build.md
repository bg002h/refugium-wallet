# Rescan offer build: reconnect offers a rescan instead of forcing one

Implementer: Opus, one implementer. Branch `fix/rescan-offer` off main 926db85, worktree
`/scratch/code/shibboleth/rw-fix-rescan-offer`, target `/scratch/code/shibboleth/rw-fix-rescan-offer-target`.
Draft PR #39. Commits: spec erratum + FOLLOWUPS + STOPs 1012a31, RED 781e6fa, GREEN 43b5431,
GREEN clippy fix 9a0850d.

## Rulings

Brian 2026-10-21, verbatim: "Reconnecting should not force a rescan but if scan not completed
recently it should offer one." and (binding) "Recently means during that session or within 24 hours".
Spec erratum D24-E6 quotes both and marks every body change `[D24-E6]`.

## Definition, and why

- **No rescan, no offer.** The session fact "scanned" holds. It holds when this wallet's import or
  rescan ended without an error in this session (row E13, after item 7's cookie read), under a Connect
  with the same port and cookie file. A Connect (E25), a Core restart, and a reply of row R1 to R4, R12
  or R13 (E18) leave it. They still clear steps 5 and 6's results, so the holder presses Check and
  "Watch this setup" again, with no rescan.
- **Offer.** "Scanned" does not hold and nothing is missing (item 5a, row E11). The run reaches
  Watching with no further call. It never rescans by itself.
- **A scan cut short is not completed.** An import (item 6) or a rescan (item 5c) clears "scanned"
  when it starts, and only row E13 sets it. A restart (R4, R12, R13 including item 7's cookie read)
  or an abort (R8) therefore never sets it.
- **Why facts and no clock.** Core reports whether a scan runs, not when one ended (below). So within
  a session Refugium uses its own record of a run's end, and needs no 24-hour clock.
- **PROVISIONAL, STOP 1** (`rescan-offer-stop-1.md`). An earlier session's scan is never known:
  MD23-5 stores nothing between sessions, and Core reports no scan's end. So a wallet from an earlier
  session always gets the offer, even when its scan ended within 24 hours. That is an extra offer,
  never a missing one. Alternatives: B a state file (breaks MD23-5), C a label in Core's wallet,
  D reading Core's debug.log.
- **PROVISIONAL, STOP 2** (`rescan-offer-stop-2.md`). A Connect on another port or cookie file does
  not keep "scanned", because another node's wallet N is another file.

## Core facts (RPC help on the signet node, Core 31.1; and Core 26.0 on a throwaway regtest node)

- **`getwalletinfo`, Core 31.1:**
  - `"scanning" : { (json object) current scanning details, or false if no scan is in progress`
  - `"duration" : n, (numeric) elapsed seconds since scan start`
  - `"progress" : n (numeric) scanning progress percentage [0.0, 1.0]`
  - `"birthtime" : xxx, (numeric, optional) The start time for blocks scanning. It could be modified by (re)importing any descriptor with an earlier timestamp.`
  - `"lastprocessedblock" : { (json object) hash and height of the block this information was generated on`
- **Core 26.0** (version 260000): the same `scanning` and `lastprocessedblock` lines, and no `birthtime`.
- **The walk's wallet `watch-c28a084c`** (31.1 signet): `"scanning": false`, `"birthtime": 1`, and
  `lastprocessedblock` height 327319, which is the tip. So `lastprocessedblock` follows the tip
  whether or not a scan ended, and `birthtime` is a start time.
- **`rescanblockchain`:** `1. start_height (numeric, optional, default=0)`; `Note: Use "getwalletinfo" to query the scanning progress.`
- **`abortrescan`:** `Stops current wallet rescan triggered by an RPC call, e.g. by a rescanblockchain call.`
- **`importdescriptors`:** `This call can take over an hour to complete if using an early timestamp; during that time, other rpc calls may report that the imported keys, addresses or scripts exist but related transactions are still missing.`

None of these reports whether or when a past scan completed.

## Offer (all PROVISIONAL wording)

- **Where.** Restore step 6, under "Watching", in amber, with the button **"Rescan the chain"**.
  The button is not primary; Continue is primary and enabled.
- **Offer text:** "Refugium has no record that Bitcoin Core finished a scan of the chain for this
  setup's wallet in this session or the last 24 hours. If a scan was cut short, amounts and addresses
  can miss payments. A rescan scans the whole chain again: hours without `-blockfilterindex=1`, and
  amounts and addresses wait until it ends. You can go on watching without one."
- **Pressing the button** (row E35) starts one run from item 2. With nothing missing, that run does
  exactly one `rescanblockchain` with no arguments, then item 7's passes (row E36). While it runs,
  step 6 shows the rescan text in amber, with the elapsed-time display: "Bitcoin Core is scanning the
  whole chain for this setup's wallet again, as you asked (hours without `-blockfilterindex=1`).
  Amounts and addresses show when it ends." When it ends without an error: Watching, "scanned" set,
  no offer.
- **Declining** is Continue or nothing. Watching goes on and Balance reads amounts. The offer stays
  on step 6 until a scan ends in this session.
- **Offer note,** on Balance, Receive and Send, in amber, while the offer stands: "Refugium has no
  record that Bitcoin Core finished a scan of the chain for this setup's wallet in this session or the
  last 24 hours, so these amounts and addresses can miss payments. Restore, step 6, offers a rescan."

## Rows (new; test comments cite "rescan ruling 2026-10-21")

| Row | File | RED (781e6fa) | GREEN (9a0850d) |
|---|---|---|---|
| `rescan_ruling_reconnect_after_scan_no_offer` | refugium-view tests/rescan_offer.rs | fails ("scanned" cleared by E25/E18) | passes |
| `rescan_ruling_earlier_session_offers` | same | fails (run goes on to item 5a's rescan calls) | passes |
| `rescan_ruling_other_node_offers` | same | fails | passes |
| `rescan_ruling_offer_press_rescans_once` | same | fails | passes |
| `rescan_ruling_decline_keeps_watching` | same | fails | passes |
| `rescan_ruling_cut_scan_not_completed` | same | fails | passes |
| `rescan_ruling_offer_on_step6` | mr-gui tests/restore_behaviour.rs | fails (no offer label) | passes |
| `regtest_rescan_ruling_reconnect_no_rescan` | refugium-view tests/regtest_restore.rs | fails on Core 31.1: `RescanBlockchain` after a Connect | passes |
| `regtest_rescan_ruling_offer_then_one_rescan` | same | fails on Core 31.1: `RescanBlockchain` in a new session | passes |

Mutants run against the six rescan_offer rows; all three were killed:
- never offer: killed by 5 rows;
- the old forced rescan: killed by 6;
- "scanned" ignoring port and cookie: killed by `rescan_ruling_other_node_offers`.

## Tests that pinned the forced rescan, and what replaced them

Every one asserted the old rule (B/S2) that a run with "scanned" not held rescans by itself, or that
rows E18 and E25 clear "scanned". The rescan ruling reverses both.

**Renamed** (the frozen plan's coverage table names the old names; no CI job checks them):

| Old name | New name | Now asserts |
|---|---|---|
| `run_e11_rescan_by_itself` | `run_e11_offer_no_rescan` | the offer, no rescan; "after row E18" is now a violated case: no offer |
| `watch_item5a_rescan_by_itself` | `watch_item5c_rescan_on_press` | the offer first; the rescan only on "Rescan the chain" |
| `watch_5a_txcount` | `watch_5c_txcount` | item 7's rule after item 5c's rescan |
| `regtest_restore_second_session_rescans` | `regtest_restore_second_session_offers` | a new session gives the offer, with no `rescanblockchain` |

**Cases rewritten in place.** Unless a line says otherwise, each case now presses "Rescan the chain"
after the offer, or expects the offer in place of the forced rescan.

- **restore_run.rs**
  - `run_e12_watching_scanned`: the violated case now offers.
  - `run_e13_end_without_error`: case 5c, and the violated case.
  - `run_e18_node_not_reachable`: "scanned" stays, except after a run's import.
  - `run_e20_r6_loaded`: drops the unused rescan script.
  - `run_e22_r8_core_refused`: `rescanblockchain` is reached through the press.
  - `run_e25_connect`: "scanned" stays.
  - `run_e26_r11_no_run`: the violated case.
  - `run_facts_session`: E18 and E25 leave "scanned".
  - `run_journey_seat_checks_then_restart`: no rescan, no offer.
- **restore_watch.rs**
  - the session-two screen case;
  - `watch_item6_no_percentage` (2);
  - the two-sessions tip case;
  - `elapsed_display_text` (5c).
- **balance.rs:** `balance_shown_only_when` (3), and the E13 case in the read-stamp row.
- **send.rs:** item 3, and the JS-12/E18 journey (no rescan).
- **receive.rs:** the item 3 case, and STOP 2's E25 case.
- **regtest_restore.rs**
  - `regtest_scanning_ends_run`: Check again gives the offer.
  - `regtest_restart_during_import`: the offer, with no rescan.
- **mr-gui**
  - `elapsed_display_redraw_no_call`: its 5c case presses the button.
  - `round_no_call_on_mock_time`: `Held::Rescan` presses it. Its case count is unchanged, and Balance, Receive and Send show the rescan text.

## Gate (on 9a0850d; logs `/scratch/code/shibboleth/rw-fix-rescan-offer-logs/gate/`)

```
fmt exit=0 (1s)
nextest exit=0 (80s)
doc exit=0 (3s)
clippy exit=0 (26s)
clippy-win exit=0 (37s)
deny exit=0 (2s)
codec exit=0 (0s)
codec-self exit=0 (0s)
unwrap exit=0 (70s)
xvfb exit=0 (33s)
regtest31 exit=0 (8s)
regtest26 exit=0 (4s)
regtest-clippy exit=0 (0s)
tree exit=0 (0s)
toml exit=0 (0s)
rows exit=0 (73s)
regtest-rows exit=0 (8s)
done
nextest:      509 tests run: 509 passed, 5 skipped
xvfb:         5 tests run: 5 passed
regtest:      Core 310100: 15 of 15 rows passed; Core 260000: 2 of 2 rows passed
rows:         Starting 7 tests -> 7 passed (6 rescan_offer + rescan_ruling_offer_on_step6)
regtest-rows: Starting 2 tests -> 2 passed (Core 31.1)
```

Notes on the gate:
- The first gate run, on 43b5431, failed clippy on one unused `mut` in a new row. 9a0850d fixes it,
  and the whole gate was run again.
- `scripts/regtest.sh` now expects 15 rows on Core 31.1 (13 before, plus 2).
- I did not wait for PR CI.

## Notes for the coordinator

- **Possible conflict.** The erratum id is D24-E6, and the header now says "D24-E1 to D24-E6". If
  `fix/walk1-im` also takes E5, the later merge renumbers it.
- **Not touched:**
  - the frozen plan's coverage tables, which still name the four old test names above;
  - the spec header's historical S2 and (B) text: D24-E6 says what it replaces.

## `git diff --stat 926db85..9a0850d`

```
 crates/mr-gui/src/balance_round.rs              |   2 +
 crates/mr-gui/src/restore_round.rs              |   5 +
 crates/mr-gui/tests/restore_behaviour.rs        | 116 +++++++-
 crates/mr-gui/tests/round_screens.rs            |  44 +--
 crates/mr-gui/ui/round/balance.slint            |   5 +
 crates/mr-gui/ui/round/restore.slint            |   4 +-
 crates/mr-gui/ui/round/send.slint               |   1 +
 crates/refugium-node/src/node.rs                |  11 +-
 crates/refugium-view/src/balance/mod.rs         |   8 +-
 crates/refugium-view/src/restore/run.rs         |  34 +--
 crates/refugium-view/src/restore/texts.rs       |  26 +-
 crates/refugium-view/src/restore/watch.rs       | 150 +++++++++--
 crates/refugium-view/src/send/mod.rs            |   2 +-
 crates/refugium-view/tests/balance.rs           |  42 ++-
 crates/refugium-view/tests/receive.rs           |  24 +-
 crates/refugium-view/tests/regtest_restore.rs   | 125 ++++++++-
 crates/refugium-view/tests/rescan_offer.rs      | 344 ++++++++++++++++++++++++
 crates/refugium-view/tests/restore_run.rs       | 206 +++++++-------
 crates/refugium-view/tests/restore_watch.rs     |  57 ++--
 crates/refugium-view/tests/send.rs              |  25 +-
 crates/refugium-view/tests/watch_support/mod.rs |  24 +-
 design/FOLLOWUPS.md                             |  14 +
 design/SPEC_ui_refugium_wallet.md               | 150 ++++++++---
 design/agent-reports/rescan-offer-stop-1.md     |  62 +++++
 design/agent-reports/rescan-offer-stop-2.md     |  29 ++
 scripts/regtest.sh                              |   2 +-
 26 files changed, 1232 insertions(+), 280 deletions(-)
```
