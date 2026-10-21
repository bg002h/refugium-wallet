wd-d23-8-r2: 0C/0I/1M/1N

# Whole-diff adversarial review r2, GUI lane D23 phase D23-8 (PR #38)

Reviewer: Opus, medium, independent. Head c5c9167, base 329a11c6; fold diff
452d3c6..ddb00b3 in depth, whole phase diff per the mandatory checks. Read-only
in `rw-build-d23-8`; builds, tests and mutants ran on a separate clone
(`review-d23-8-src`) inside `nix develop .#`, target dir `review-d23-8-target`;
both removed afterwards.

## Verdict

No Critical, no Important. The fold closes r1 I-1 under ruling B: every round
screen's status bar shows the state's name and, whenever `NodeBridge.show-retry`
holds (all states but Synced and Not connected), the state's text and one
"Retry". That Retry is enabled exactly by `NodeBridge.can-connect`, runs
`NodeBridge.connect()` (the Node screen's Connect), shows the running job's line
beside it, and leaves the open screen. Both new rows fail under every mutant I
tried.

## Fold (452d3c6..ddb00b3)

- **Spec vs code.** §4.2.1 "on the status bar's state … its text is …, with
  'Retry'" and §12.1 row E18 are met for Node not reachable. Ruling B extends
  this to the other Retry states. "The status bar shows the node state's name"
  still holds in every state. The bar's Retry is also bound by §4.2.1's "every
  Retry … disabled, with the running job's line beside it". Only a Connect can
  run in a non-Synced state, and the row asserts the Retry is disabled with
  "Refugium is connecting to Bitcoin Core." while that Connect runs.
- **Mutants (each applied to `ui/shell.slint` on the clone, both fold rows
  run, file restored).** All 7 killed:
  - min-height line removed: both rows FAIL ("Node too old at 360: the bar clips"; not-reachable row at its 360 px clip check);
  - `enabled: !NodeBridge.job-running` instead of `can-connect`: FAIL "Node: Retry with no port";
  - job line never shown (`if false`): FAIL at the job-line assertion;
  - bar shown in Node not reachable only (option A): FAIL "Node: the text in [\"Wrong network\", …]";
  - Retry also navigates to Node: both FAIL "the open screen";
  - bar also shown in Not connected: FAIL at the Not connected case;
  - Retry does nothing: both FAIL "the status bar's Retry runs a Connect".
- **Clipping at real sizes (probe).** Pruned, a 399-character Node error and
  Node not reachable U2 were each probed at 360x560, 800x600, 1440x1080 and
  360x40000, on the Node screen and the start screen. Retry was inside the bar
  and inside the window in every case, with `bar_clipped` empty. The one limit
  found is M-1.
- **Re-grade of r1's deferred minors whose ground the fold touched.**
  - M-1 (modals do not trap Tab) stays M. The bar's Retry sits behind the modals too, but no modal opens while the node is in a Retry state: no job runs while a save dialog or the close question is open, so the state cannot leave Synced.
  - M-2 (no job line beside Send's own Retry) stays M. The bar now shows the line on Send, which mitigates it.
  - M-3 (Retry disabled with no reason while Port is empty) stays M. The bar adds another such Retry on every round screen, but it needs the same two conditions (a bad Port edited after a Connect, then the node lost).
  - M-4 and N-1: their text and ground are unchanged.

## Whole phase (329a11c6..c5c9167)

- **Rows.** All 7 planned rows exist under their exact names (6 in
  `round_screens.rs`, `xvfb_round_restore_window` in `xvfb.rs`), plus 2 added,
  3 `stop_1_*` and 2 `fold_i1_*`.
- **RED check (84d8a32, run on the clone).**
  - `round_screens_min_target` fails as the build report says: Port and Cookie file are 696x19.
  - `round_screens_keyboard` fails: 0 visible focus rings.
  - `round_entry_points` fails: no control opens the Node screen.
  - `round_screens_contrast`, `round_screens_accessible_names`, `round_no_call_on_mock_time` and the 2 added rows pass, as reported (the protocol allows it). Their mutation kills are in the build report, and r1 checked them.
  - The xvfb row's RED (no hook) was not re-run.
- **Head.** `cargo nextest run --locked --workspace`: 502 run, 502 passed, 5
  skipped (matches the fold report).
- **Pins.** The diff touches no `Cargo.toml`, `Cargo.lock` or vendor file.
- **Test hook.** `scripted_node` and `walk_restore_set` are
  `#[cfg(debug_assertions)]` with no-op release arms.
- **Readings.** Readings 1 and 2 were checked against §5.5. Unchanged from r1:
  reading 1 is r1 M-1 (deferred), and reading 2 is consistent.
- **Advice lens.** The bar repeats texts that already exist, and each text's
  "press Retry" can be done on the bar. "Correct the port" and U5's cookie
  refusal lead to the Node screen through the opener, or through the start
  screen's "Connect to your node". No path gives a wrong card, address or seat
  binding: the bar's Retry only runs the Node screen's Connect.

## Minor

- **M-1 [build], caused by the fold (Opus high).** The bar has no height
  bound, and Node error repeats Core's message verbatim. At 360x560 on the
  start screen, the bar's height was:
  - 402 px for a 799-character message;
  - the whole window (560 px) at about 1,400 characters, which hides the start screen's content;
  - at about 2,400 characters, Retry falls outside the window (`bar_clipped` reports it).

  The rows check clipping only in a 40000 px tall window, so they cannot see a
  bar that outgrows the window. It fails closed, and it needs two unusual
  conditions: a Core error message over about 1,400 characters, and a window
  near the minimum size. A larger window recovers.
- **N-1 [plan], caused by the fold.** On Create steps 1 and 2 and Restore steps
  2 to 4, the bar now shows "… or correct the port" with no opener on the
  screen. Port is reached through "Back to start" and then "Connect to your
  node". Inputs are kept, so the only cost is extra presses.
