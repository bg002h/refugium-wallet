# D24-E35 + E31 build report

Plan `design/PLAN_d24_e35_e31.md`, brief `coordinator/briefs/d24-e35-e31-build.md`. Branch
`build/d24-e35-e31`, draft PR #60, from main afbfdce9. Steps S0 to S5 in order, each RED
then GREEN. Every GREEN's full gate was green before it was pushed.

One STOP was raised: STOP 1, at S2 RED (`d24-e35-e31-build-stop-1.md`, 64fb6c4). It was ruled
(A) by the Opus decider (`d24-e35-e31-build-stop-1-ruling.md`, 2fe1a2d, cherry-picked verbatim).
Each S2 and S3 row takes its measures at 1440 x 2400. It then runs R-5's `check_blocks` closed
and open, as its last call, on `app_with`'s 1440 x 40000 window (`blocks_closed_and_open`, the
ruling's exact text). The ruling corrected two of the STOP's numbers: the lower disclosure is
at y = 11589, and place 5 shows 16 of 20 blocks.

## Per step

| Step | RED | GREEN | Filter (rows matched, TRACE count) | Closes |
|---|---|---|---|---|
| S0 | 1e08cc9 | b164683 | 1 run, 1 passed (1) | d24-e35-build-impact 8 |
| S1 | ddac3fc | 3f47105 | 6 run, 6 passed (6) | (none) |
| S2 | ebe8e28 | e6b6eb3 | 6 run, 6 passed (6) | d24-e35-build-impact 1 to 4 |
| S3 | 28069d8 | c25e44e | 2 run, 2 passed (2) | d24-e35-build-impact 5 to 7 |
| S4 | 1de8b20 | 65488fe | 11 run, 11 passed (11); Xvfb 5 run, 5 passed (5) | walk2-pr4-build-impact 1 to 6 |
| S5 | (none) | 71e729c `FOLLOWUPS: D24-E35 + E31 build closes` | (no new rows) | every line `closed (<GREEN sha>)`, both Status lines, the spec checks' S5 flips |

Each RED commit's message quotes one failure line per row. Rows that passed at RED are named
there, as the protocol allows:
- S1: `step3_path_line_panel`, `minted_warnings_set_end` (rewrites that only follow the type
  change).
- S2: `round_screens_selectable_blocks`, `create_minted_warnings_on_screen` (rewrites that only
  follow the type change).
- S4: `route_all_is_the_ui_route_enum` (data), plus the taken rows with empty Catches:
  `w38_minted_tab_order_forward_and_mirrors_backtab`,
  `w38_event_stream_release_delivered_tab_forward` and `w38_real_x11_shift_tab_on_minted`.

At RED, each of the four wired Xvfb rows failed with "…: 3. Shift+Tab -> stop 2: the resync
record [] holds no SHIFT then empty". The RED run used xdotool from the flake's locked nixpkgs.

## Build mutants (scratch, each alone, never committed; failing line quoted)

- S2. Each mutant fails its row:
  - path, shown and refused repeaters after their `DetailsButton`: "place 1: the note
    (Some(826.6)) not above Show details (Some(680.6))", and the same for place 3 and for
    "This Mint was refused".
  - `if w.note:` dropped: "place 1: 2 tip notes, not 1".
  - shown note as a `SelectableText`: "place 3: the note's look: …".
  - `path-warnings` in state 2 only: "place 1 W1: no block …".
  - Minted note `if true:`: "Minted: 4 tip notes, not 1".
- S3:
  - `set_api` a no-op: "another result left: 1 right: 2", and the usage row fails too.
  - `shown-warnings` set only for Refused: "place 4 W1: no block …".
  - `path-warnings` in state 1 only: "place 2 W1: no block …".
- S4:
  - Filter only under `notifier.is_err()`: both femtovg wired rows fail ("resync record []").
  - Filter without `resync`: all four wired rows fail.
  - `resync` releasing only `ShiftR`: the item 3 RED row ("the first Tab after Shift+Tab goes
    forward") and the Ctrl, Alt, Super, held-modifier and every-screen rows fail.
  - `releases_for` without the swap: "releases_for(ModifiersState(CONTROL), true)".
  - `Route::ALL` without `Send`: "ViewRoute::ALL against bridge.slint's Route".
  - `resync` with no releases: every-screen row "Start: 4. Tab -> stop 3".
  - late-report (`key --delay 80 shift Tab`): all four wired rows fail at key 3, e.g. "Start:
    3. Shift+Tab -> stop 2: \"Create a setup\", not \"Open a setup from its plates\"".

The every-screen row matches "Measured":
- Start and Send: keys 1 to 4, 3 stops.
- OpenFromPlates and ReportCompromise: 1 stop each ("Back to start"), reported per OP-2 (A).
- The other 13 routes: keys 1 to 5.

## Gate on the final head (71e729c), each job captured once to a file

- `cargo nextest run --locked --workspace --all-targets --no-fail-fast`: 697 run, 697
  passed, 14 skipped.
- These exited 0: doc tests, `cargo fmt --all --check`, clippy -D warnings (host and
  `--target x86_64-pc-windows-gnu`), `deny.sh --self-test`, `codec-check.sh` (and
  `--self-test`), `check-unwrap-deny.sh`, `ci/code-docs-check.sh`, `ci/run-decision-test.sh`,
  and both spec checks with `--followups`.
- `nix develop .#xvfb -c scripts/xvfb-tests.sh`: 9 of 9 passed.
- `nix develop .#xvfb -c scripts/w38-xvfb-diag.sh`: 5 of 5 passed, with xdotool from the
  flake's `W38_XDOTOOL`.
- `scripts/regtest.sh` on Core 31.1: 16 of 16 rows passed.
- `scripts/regtest.sh` on Core 26.0: the first run failed
  `regtest_rescan_ruling_earlier_session_sources`. The cause was `bitcoin-cli -rpcwait
  -rpcwaittimeout=60 getblockcount`: "Could not connect to the server", so bitcoind did not
  come up within 60 s at load average about 57. A single rerun passed 3 of 3 rows. This build
  changes no node code.
- The regtest job's clippy with test-regtest features, and its two "no test-regtest" checks:
  each exit 0.

CI on PR #60 at 71e729c (run 40245711171) is all green: run decision, linux, windows, policy,
regtest, and real windows (Xvfb). The Xvfb job ran `w38-xvfb-diag.sh` and got 5 of 5. The RED
heads' runs failed by design.

## CI files

This PR changes CI files, in GREEN(S4) and as the PR description says:
- `.github/workflows/ci.yml`: the `xvfb` job runs `scripts/w38-xvfb-diag.sh`.
- `flake.nix`: the `xvfb` shell gains `pkgs.xdotool` and `W38_XDOTOOL`.

## Notes

- I changed no test outside "Existing tests it contradicts". In `w38_xvfb.rs`, which is new to
  this tree and comes from 3f9f9a6, `focused`'s stop rule is factored into `is_stop`, and
  `stop_count` shares it. `focused` behaves the same.
- The spec checks' "new row written" flips are per row, in the RED commit that writes each
  row. The S5 item regex keeps the item's `(… ,` shape: `\((closed \(<sha>\))[,)]`.
- Deferred minors filed: none.
- Next: the mandatory whole-diff adversarial review
  (`design/agent-reports/whole-diff-d24-e35-e31.md`), which the coordinator dispatches.
