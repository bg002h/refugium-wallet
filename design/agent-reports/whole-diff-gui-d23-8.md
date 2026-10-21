wd-d23-8: 0C/1I/4M/1N

# Whole-diff adversarial review, GUI lane D23 phase D23-8 (PR #38)

Reviewer: Opus, medium, independent. Diff 329a11c6..694844f6 (`build/d23-8`),
read-only in `/scratch/code/shibboleth/rw-build-d23-8`. Builds, tests and
mutants ran on a separate clone (`review-d23-8-src`) inside `nix develop .#`
(rustc 1.92.0), with target dir `review-d23-8-target`. Both were removed
afterwards.

## Verdict

No Critical findings. One Important finding, tagged [plan]: the status bar is
missing Node not reachable's text and its Retry. The coordinator asked for this
one to be graded (extra item 1). The phase's own build meets its rows. Every
planned row exists under its exact name, every row passes at head, and each of
the five mutants I ran was killed.

## What was checked

- **Rows.** The RED commit 84d8a32 holds the 7 planned rows under their exact
  plan names, plus 2 added rows, and only test files. Head adds 3 `stop_1_*`
  rows. At head, `binary(round_screens)` ran 11 tests: 11 passed.
- **Rows that passed at RED.** Three passed at RED (`round_screens_contrast`,
  `round_screens_accessible_names`, `round_no_call_on_mock_time`). The build
  report says so, as the implementer protocol allows ("a row that passes at
  RED is reported"). The implementer's mutation pass kills each of them.
- **`round_entry_points` at GREEN.** It failed at GREEN 1d8d888 on STOP 1's ten
  cases, and its text did not change at 8143170 (that commit only appends the
  `stop_1_*` rows). The xvfb row's only change between RED and GREEN is its
  launch timeout, from 60 s to 15 s.
- **Mutants.** I applied each one to the clone, ran its row, and restored the
  file. All 5 were killed:
  - the opener on Create step 3 shown while Synced: `stop_1_node_opener_only_while_not_synced` FAIL;
  - no opener on Create step 3: `round_entry_points` FAIL;
  - Retry that does nothing: `stop_1_retry_beside_node_text` FAIL;
  - Retry always enabled, so two Connects could run: `stop_1_retry_beside_node_text` FAIL;
  - Retry only in Node not reachable (the switch for STOP 1 (c)): `stop_1_retry_beside_check_state_text` FAIL.
- **Pins.** The diff touches no `Cargo.toml`, `Cargo.lock` or vendor file. The
  build report's mr pin (922027fe) matches the plan.
- **Readings.**
  - Reading 2 (selectable text takes Tab focus, now with a ring) is consistent
    with §5.5.
  - Reading 1 (modals do not trap focus) leaves §5.5 met in the letter, since
    every control can be operated from the keyboard. See M-1.
- **Advice lens (extra item 3).** I followed the opener "Connect to your node"
  and the new Retry in every state they show:
  - **Not connected:** the opener shows and Retry does not, which matches the
    Node screen.
  - **Node not reachable, reasons U1 to U7:** Retry and the opener both show.
    "Press Retry when Bitcoin Core is running" is runnable on the screen. For
    U2's "correct the port" and U5's cookie refusal, the opener reaches Port
    and Cookie file.
  - **Wrong network, Syncing, Tip old, Wallets disabled:** each text's "press
    Retry" is runnable on the screen.
  - **Node too old, Pruned, Node error:** Retry shows although their texts do
    not mention it. This is harmless, and it matches the Node screen.
  - **Create steps 3 and 4:** the opener leads to Node, then Connect, then
    "Back to start", then "Create a setup", and returns to the same step with
    the key fields kept (`stop_1_node_opener_only_while_not_synced` asserts
    step 4).
  - **Retry on Balance, Receive or Send that gives Synced:** the screen shows
    the check-again text. Its advice is runnable: Back to start, "Open a setup
    from its plates", then the rail to step 5. The inputs are kept, so no work
    is redone.
  - **While Synced:** no opener shows. An R14 text ("press Mint", "press
    Refresh", "press Build PSBT") names a button that is on that screen.

  No option gives a wrong card, address or seat binding. The opener only
  navigates, and Retry runs the same Connect as the Node screen's own Retry.

## Important

### I-1 [plan] The status bar shows only the state's name; §4.2.1 and §12.1 row E18 put Node not reachable's text and Retry there too (extra item 1)

- **Location.**
  - `crates/mr-gui/ui/shell.slint` `Footer` (`node-label: NodeBridge.state-name`), built in D23-2.
  - Plan row `node_screen_state_text_and_retry` (D23-2) pins only "the status bar shows the state's name".
  - No row of lane D23 pins the text or the Retry on the status bar.
- **What the spec says.**
  - §4.2.1 "Node not reachable": "On the Node screen, on the status bar's
    state, and in place of every amount and address on every screen that
    shows node data, its text is 'Refugium cannot reach Bitcoin Core:
    <reason>. Press Retry when Bitcoin Core is running.', with 'Retry'."
  - §12.1 row E18 repeats it: "Node not reachable's text, … on the Node screen
    and on the status bar".
  - §4.2.1 later also says "The status bar shows the node state's name." The
    two sentences can both hold: the name always, and in Node not reachable
    also the text with Retry. The build meets only the second sentence.
- **Failure scenario.** Core stops while the holder is on the start screen,
  Create steps 1 and 2, or Restore steps 2 to 4. The status bar reads "Node
  not reachable" with no reason and no Retry. The reason (for example U2's
  "correct the port", or U5's cookie refusal) and the Retry the spec puts
  there are reachable only by going back to start and then "Connect to your
  node".
- **Grade.** No wrong result: the tool fails closed. The likelihood test does
  not demote it, though. Node not reachable is the most common lost-node
  state (Core not running), so condition 3 fails. The status bar is not in
  STOP 1's scope, which is why the decider left it alone. D23-8 is the
  round's close, and no later phase of this lane owns it, so it is graded
  here. It is a defect in plan text: no row asks for it.
- **Fix.** Either of these:
  - (a) A D23-8 fold: while the state is Node not reachable, the status bar's
    state shows its text and a "Retry" with the Node screen's Retry behaviour
    (`NodeBridge.can-connect`; it runs a Connect), and a row pins it on a
    screen that shows no node data.
  - (b) A spec ruling, owed to Brian, that "The status bar shows the node
    state's name" governs. §4.2.1's "on the status bar's state" and E18's
    "and on the status bar" would then be struck as errata. The spec must
    decide which before the round closes.

## Minor

- **M-1 [build]** Modals (Send's and Create's save dialogs, the close question)
  block the pointer but not Tab. A keyboard user can press controls behind
  them, and `round_screens_keyboard` counts those controls as stops, so the
  row pins the leak. It fails closed. Reading 1 decides nothing the spec
  decides.
- **M-2 [build]** Send shows no running job's line beside its new Retry while
  the Connect that Retry started runs. A probe run on the clone found "Refugium
  is connecting to Bitcoin Core." on Balance and Receive (their Refresh row),
  but not on Send. §4.2.1 asks for "every Retry … disabled, with the running
  job's line beside it". It is Minor by the likelihood test:
  - it fails closed;
  - it prints no command;
  - it needs the node lost on Send AND a Connect slow enough to notice (a node
    that accepts the connection but hangs).
- **M-3 [build]** The new Retry on Balance, Receive and Send is disabled with
  no reason while Port holds no port. The reason shows only on the Node
  screen. This needs a bad Port edited after Watching AND the node lost
  afterwards.
- **M-4 [build]** `xvfb_round_restore_window`'s hook drives the walk through
  bridge callbacks (`invoke_opened`, `invoke_navigate`, `invoke_send_opened`),
  not through step 6's Continue or Balance's Send button. A broken button
  handler would pass this row. In-process, `round_entry_points` covers
  Continue.

## Nit

- **N-1 [plan]** From Balance after Retry gives Synced, the check-again text
  sends the holder to Restore step 5. Balance has no route there except "Back
  to start" and "Open a setup from its plates", which opens at step 2 while
  Synced, and then the rail to step 5. That is two extra presses, and no work
  is lost.
