# GUI D23-3 whole-diff r1 fold (I-1, I-2, I-3)

Folder: Opus, acting for the coordinator under the D23 autonomy Brian granted
through the lane's final merge, not for Brian. Input:
`design/agent-reports/whole-diff-gui-d23-3.md` (0 C / 3 I / 3 M / 2 N); this
fold covers I-1 to I-3 only. M-1 to M-3 and N-1, N-2 are not folded here.

Branch `build/d23-3` (PR #26, draft), worktree
`/scratch/code/shibboleth/rw-build-d23-3`, target dir
`/scratch/code/shibboleth/rw-build-d23-3-target`.

## Commits

| Commit | What |
|---|---|
| 2806bb0 | merge origin/main 82498f9a (PR #27, the http.rs reply cap): no conflict |
| 70f93ba | RED: I-1's row extended; rows `fold_r1_i2_close_question_on_every_route`, `fold_r1_i3_path_line_once_synced` added |
| 4b509bc | GREEN: the window-level close question (I-2); the path line call once Synced (I-3) |
| 6740753 | FOLLOWUPS: `ui-spec-d24-r1-create-balance-send` M-3 marked built (I-3) |

## I-1: `create_step3_path_line_waits_for_synced` misses its mutant

**Fix (test only).** The row keeps its Not connected, Node not reachable
(check 1) and Syncing cases and adds Node not reachable reached from a
Synced node with a session tip: `connected(100)`, then a row R1 reply to a
fake Balance read (`balance_read_fails`, HTTP 401), asserting the session
tip is kept, then step 3 opened on a fresh `owner_heir()` model: the
waiting text "… (Node: Node not reachable)." and no `api::create` call.

**RED.** The row passes at RED and at GREEN (the build has both `Synced`
guards); its proof is the mutation.

**Mutation A** (scratch worktree at 70f93ba, its own target dir, both
removed afterwards): both `Synced` guards removed, in
`CreateModel::path_call` and `CreateModel::path_line`.
`cargo nextest run --locked -p refugium-view -E 'binary(create_round)'`:
58 run, 56 passed, 2 failed: `create_step3_path_line_waits_for_synced`
(create_round.rs:799, the new case: `left: Paths { heading: "Export each
seat's key at this path", … }`) and `create_waits_when_not_synced`. The row
now fails on the mutant its Catches cell names.

## I-2: the close question shows only on Create

**Spec.** §8.3 What step 4 shows, Minted: "Closing Refugium with a Minted
card not saved asks "Close Refugium? The card is not saved anywhere." with
"Close" and "Go back" (*default*)." The subject is closing Refugium, from
whatever screen is open; §8.3's journey row "closes Refugium after Minted,
nothing saved | warning | the close question above" is the same. The spec
gives no route change on a close request, so routing to Create first would
be a behaviour the implementer protocol does not let a build choose.
Chosen: the window-level modal.

**Fix.** The close question moves out of `CreateScreen` into an exported
`CloseQuestion` component (`crates/mr-gui/ui/round/create.slint`, same
texts and buttons), shown by `AppWindow` as its last child
(`if CreateBridge.close-asking: CloseQuestion { }`,
`crates/mr-gui/ui/shell.slint`) over whichever screen is open. The
controller (`on_close_requested`, `close-now`, `close-back`) is unchanged.

**Row** `fold_r1_i2_close_question_on_every_route`
(`crates/mr-gui/tests/create_round_behaviour.rs`): Minted, not saved; on
the start screen and on the Node screen (each case named), a close request
leaves the window shown with the question, "Close" and "Go back"; "Go back"
removes it and keeps the screen and the card; then "Close" from the Node
screen closes the window. RED: fails "start screen: no close question".
GREEN: passes.

## I-3: step 3's path line never shows after the node becomes Synced

**Decision: BOUND.** The spec decides the outcome. The call list in
"The path for each seat" ("When step 3 opens, and again after any change
to steps 1 or 2, Refugium calls `api::create` …") does not name this
moment, but:

- §8.3 Gating this round: "step 3's path line ("The path for each seat")
  also waits for a Synced node". Waiting for a state ends when the state
  holds.
- §8.3 The path for each seat: "While the node is not Synced …, step 3
  shows "The path for each seat's key shows once your node is synced
  (Node: <state>)."". The screen's own text promises the path line once
  Synced.
- Plan row `create_waits_when_not_synced`: "after a Connect gives Synced,
  … step 3's path line is shown again".

The path line exists only as the result of that call, so the only build
that meets these texts makes the call when the node becomes Synced while
step 3 waits. Leaving it waiting contradicts the text it shows. No other
option meets the spec, so there is no PROVISIONAL line in
`gui-d23-3-provisional-stops`. The spec sentence the spec thread's
deferred Minor proposes ("and when the node state becomes Synced while
step 3 is open", FOLLOWUPS `ui-spec-d24-r1-create-balance-send` M-3) is
still to add; that line now records the build meeting it.

**Fix.** `CreateModel::path_call_due(&Node)`
(`crates/refugium-view/src/create/mod.rs`): a path call when step 3 is the
step shown, the node is Synced and there is no result for steps 1 and 2 as
they are (`path_call`'s own guards then apply). In
`crates/mr-gui/src/create_round.rs` the node's change listener (it runs
after every Connect and job, whatever the route) starts that call when it
is due and no path call is running (`paths_running`, counted at start and
at each result), then redraws. So the Synced Connect made from the Node
screen gives the path line by the time the holder returns to Create. A
result already held is not called again (paths do not depend on the tip).

**Row** `fold_r1_i3_path_line_once_synced`: started Not connected, Create
filled to step 3, which shows "… (Node: Not connected)."; then a Connect
giving Synced, in two named cases: from the Node screen's Connect, then
back to Create; and the start-up Connect while Create is shown. Afterwards
step 3 is still the step shown, `path_state` 1, the line begins
`mr: create needs a key for every seat:` and is on screen, and the legend
is exactly the `--keys` line. RED: fails "Connect from the Node screen:
The path for each seat's key shows once your node is synced (Node:
Synced)." GREEN: passes.

## Gate (local, on 4b509bc, the code head; each run once, logs in
`rw-build-d23-3-target/gate-r1fold/`)

Pinned toolchain: Rust 1.92.0 (`rust-toolchain.toml`) through
`nix develop .#`; xvfb through `nix develop .#xvfb`; Cores by
`ci/regtest/get-core.sh` (pinned SHA-256).

```
fmt exit=0
nextest exit=0        Summary [ 17.309s] 346 tests run: 346 passed, 4 skipped
doc exit=0
clippy exit=0
clippy-win exit=0     (x86_64-pc-windows-gnu)
deny-self-test exit=0
codec-check exit=0
codec-check-self-test exit=0
unwrap-deny exit=0
xvfb exit=0           Summary [ 7.212s] 4 tests run: 4 passed, 0 skipped
regtest-31.1 exit=0   regtest: Core 310100: 2 of 2 rows passed
regtest-26.0 exit=0   regtest: Core 260000: 1 of 1 rows passed
regtest-clippy exit=0
release-graph-no-test-regtest exit=0
cargo-toml-no-test-regtest exit=0
rows exit=0           Starting 53 tests across 2 binaries; 53 run: 53 passed
rows-extra exit=0     Starting 12 tests across 38 binaries; 12 run: 12 passed
```

`rows` is the command `python3 scripts/plan-d23-coverage.py
design/IMPLEMENTATION_PLAN_mr_gui_v1.md --filters D23-3` prints ("default
53"): 53 started, the planned count. `rows-extra`, by exact name: the 9 STOP
rows (`stop_1` to `stop_7`, both `stop_8`), the added
`node_screen_gated_during_mint` and the 2 fold rows: 12 started, 12 passed.
53 + 12 = 65, every test in `create_round` and `create_round_behaviour`.
Workspace nextest went from 327 run (build report, ea49ccb) to 346: the 9
STOP rows added after ea49ccb, PR #27's 8 tests (`#[test]` lines added in
`6d39a039..82498f9a`) and the 2 fold rows.

## CI (PR #26, head 6740753)

- CI run 39427095089: success (linux, windows, real windows (Xvfb),
  regtest, deny / codec check / unwrap deny).
- G-13 run 39427095086: success (G-13 reproducibility + G-8: linux-portable,
  windows, linux-nix-native), completed 2026-10-20 13:52 UTC.
