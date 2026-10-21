# GUI D23-8 STOPs decided

Decision agent: Opus, acting for the coordinator under the D23 autonomy (not
Brian). Decides `gui-d23-8-stop-1.md` (the only STOP of D23-8). Built on
`build/d23-8` after this report's commit; PROVISIONAL parts are listed in
FOLLOWUPS `gui-d23-8-provisional-stops` (status `owed-to-brian`).

STOP 1 asks three things at once, so it is decided in three parts.

## STOP 1 (a): the control that opens the Node screen

**Class: PROVISIONAL. Option A.**

Where the spec is silent: UI §4.2.1 "Screen 'Node'": "Opened from the start
screen's 'Connect to your node' and from any screen that needs the node while
it is not Synced." It binds *that* the Node screen opens from those screens
and *when* (while not Synced), and names a control for the start screen only.
§8.3 "Gating this round", §12.2 items 1 and 2 and §12.3 ("Send is enabled only
while Balance shows amounts; otherwise it is disabled with Balance's text")
give texts only.

Decision: a button labelled **"Connect to your node"** (the start screen's own
label, UI §6 "This round", ruling PMD-6; no new text), shown

- on Create step 3, under the path line's waiting text;
- on Create step 4, under Mint's text;
- on Balance and on Receive, under the text shown in place of the amounts or
  the address;
- on Send, under Balance's text shown in place of the fields;

whenever the node state is not Synced (every state but Synced, Not connected
included: §4.2.1's "while it is not Synced"), and hidden while Synced. Pressing
it opens the Node screen and makes no Core call. It starts no job, so it is
never disabled. Leaving a screen this way discards nothing: Create keeps its
steps' inputs (the window's Create state is not reset by navigation), and
"Create a setup" from the start screen returns to them.

Restore's Check needs no new control: §12.1's step table makes Restore's step
1 the Node screen, reached from step 5 by the step rail (built in D23-4;
`round_entry_points` passes both Restore cases already).

Why A: it is fail-closed (navigation only, no call, no state change), costs
one press, sits where the waiting text tells the holder the node is the
problem, and reuses the label the holder already met on the start screen for
the same action (the start screen's button also only opens the Node screen,
asserted by `round_entry_points`). It reaches Port and Cookie file, which a
Retry cannot change.

Alternative: B, the status bar's node state as a button on every round screen
(accessible name "Node: <state>"), in every state, Synced included (a control
the spec does not mention, on screens that do not need the node). Switch: drop
`NodeOpener` from `create.slint`, `balance.slint` and `send.slint` and make the
`Footer`'s state a button in `shell.slint`; `round_entry_points` finds the
opener whatever its name, so no row text changes.

## STOP 1 (b): Retry on Balance, Receive and Send in Node not reachable

**Class: BOUND.** UI §4.2.1 "Node not reachable": "On the Node screen, on the
status bar's state, and in place of every amount and address on every screen
that shows node data, its text is 'Refugium cannot reach Bitcoin Core:
<reason>. Press Retry when Bitcoin Core is running.', with 'Retry'."

Balance (amounts), Receive (the address) and Send (From's confirmed sums, and
"disabled with Balance's text", §12.3) show node data, so each shows a
**"Retry"** button beside Node not reachable's text. Its behaviour is the
spec's: it runs a Connect with the Node screen's values (§4.2.1 row N7, §12.1
row E25); it is disabled while any job runs or while Port holds no port
("every Retry", §4.2.1 "One Core job at a time"; D23-2 STOP 1, ratified),
i.e. exactly when the Node screen's own Retry is (`NodeBridge.can-connect`);
the screen stays open; after a Connect that gives Synced the screen shows
§12.2's check-again text (row E25). This also closes FOLLOWUPS
`gui-d23-6-whole-diff-deferred-minors` M3's point that neither screen has one.

Not in scope: the status bar shows the state's name (§4.2.1 "The status bar
shows the node state's name", built since D23-2); this decision does not change
it.

## STOP 1 (c): Retry beside the other node states' texts there

**Class: PROVISIONAL.** §12.2 item 1 shows "the node state's text (Node not
reachable's, or a check's, §4.2.1)" in place of the amounts, and Receive and
Send show Balance's text. The texts of Wrong network, Syncing, Tip old and
Wallets disabled tell the holder to "press Retry" (§4.2.1 checks table; Node
too old's, Pruned's and Node error's do not), and §4.2.1 says "Every state but Synced shows 'Retry', which runs a
Connect". The spec places that sentence in the Connect paragraph, so whether
it binds the Retry on Balance, Receive and Send is not explicit.

Decision: the Retry of (b) shows beside every node state's text on those
screens, that is whenever the state shows Retry on the Node screen
(`NodeState::shows_retry`: every state but Synced and Not connected), with (b)'s
behaviour. Why: four of these texts tell the holder to "press Retry" on the
screen that shows them; a Retry there costs one press and no navigation, and it is the
same control (b) binds for Node not reachable, so the screens treat every
state's text alike.

Alternative: Retry only in Node not reachable; in the other states the holder
reaches Retry through the Node screen (part (a)'s button). Switch: show the
Retry only while `NodeBridge.state-name == "Node not reachable"` in
`NodeRetry` (`ui/round/node.slint`); row `stop_1_retry_beside_check_state_text`
then expects no Retry.

## PARKED

None. No option of STOP 1 can give a wrong card, address, seat binding or
funds: (a) only navigates, and (b) and (c) run a Connect, which the Node
screen's own Retry already runs with the same values.

## Rows

- `round_entry_points` (the plan's row, unchanged): its ten Node-screen cases
  pass with (a).
- `stop_1_node_opener_only_while_not_synced` (added): no "Connect to your node"
  on Create steps 3 and 4, Balance, Receive and Send while Synced; on Create
  step 4 Not connected it opens the Node screen with no call, and Create keeps
  its key fields when reopened from the start screen.
- `stop_1_retry_beside_node_text` (added, (b)): Balance, Receive and Send in
  Node not reachable each show an enabled Retry; pressing it runs a Connect's
  calls, keeps the screen, gives Synced and the check-again text.
- `stop_1_retry_beside_check_state_text` (added, (c)): Balance in Wrong network
  shows the state's text and a Retry.
