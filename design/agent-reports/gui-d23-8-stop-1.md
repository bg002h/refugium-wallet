# GUI D23-8 STOP 1: what opens the Node screen from a screen that needs the node

Implementer: Opus (plan lane D23, phase D23-8). Not built: no option is
picked here. The row `round_entry_points` stays red on this point only.

## Question

UI §4.2.1 says the Node screen is "Opened from the start screen's 'Connect
to your node' and from any screen that needs the node while it is not
Synced." Plan row `round_entry_points` asks for it from Create steps 3 and
4, Restore's Check, Balance, Receive and Send, with the node Not connected
and Node not reachable. What control opens it there: its form, its label,
where it sits, and in which states it shows?

## Where the spec is silent

- §4.2.1 "Screen 'Node'": "Opened from the start screen's 'Connect to your
  node' and from any screen that needs the node while it is not Synced."
  It names the start screen's control only.
- §4.2.1 Node not reachable: its text shows "on the Node screen, on the
  status bar's state, and in place of every amount and address on every
  screen that shows node data … with 'Retry'". Retry runs a Connect (row
  N7); it does not open the Node screen. Not connected has no text and no
  Retry.
- §8.3 Gating gives step 3's not-Synced text ("The path for each seat's
  key shows once your node is synced (Node: <state>).") and Mint's ("Mint
  waits for … a synced node (Node: <state>)."). Neither names a control.
- §12.2 items 1 and 2, and §12.3 ("Send is enabled only while Balance shows
  amounts; otherwise it is disabled with Balance's text"), give texts only.
- Restore is the one screen that has it: §12.1's step table makes step 1
  the Node screen, and its rail reaches step 1 from step 5 (built in D23-4;
  `round_entry_points` passes for both Restore cases).

## Options

- A. A button "Connect to your node" (the start screen's label) beside the
  not-Synced text on each of these screens: Create steps 3 and 4 (beside
  the path line's and Mint's waiting texts), Balance, Receive and Send
  (beside the text shown in place of amounts), shown whenever the node is
  not Synced. It navigates to the Node screen and makes no call.
- B. The status bar's node state becomes a button on every round screen
  (accessible name, for example, "Node: <state>"), opening the Node
  screen, in every state.
- C. A, and also a Retry on Balance, Receive and Send in Node not reachable
  (§4.2.1's "with 'Retry'" on every screen that shows node data; FOLLOWUPS
  `gui-d23-6-whole-diff-deferred-minors` M3 notes neither screen has one).

## Recommendation

C. A gives one control with a label the holder has already seen on the
start screen, at the place the waiting text tells them the node is the
problem, and it reaches the Node screen's Port and Cookie file, which
Retry cannot change. The Retry part is §4.2.1's own text, so C also closes
d23-6 M3. B adds a control to every screen, Synced included, that the spec
does not mention.

## What continues

Every other row of D23-8 is built without this point:
`round_screens_contrast`, `round_screens_min_target`,
`round_screens_keyboard`, `round_screens_accessible_names`,
`round_no_call_on_mock_time`, `xvfb_round_restore_window`, and the parts of
`round_entry_points` before the Node-screen cases (the start screen, the
stand-ins behind the test hooks, Balance from step 6's Continue).

The row finds the opener whatever its name (`node_screen_openers` presses
each control of the screen in a window drawn afresh and checks that the
Node screen's Port, Cookie file and Connect show), so no row text changes
for A, B or C. With no option built it fails on ten cases: Create steps 3
and 4, Balance, Receive and Send, each Not connected and Node not
reachable. Balance, Receive and Send Not connected are reached by the
`invoke_navigate` hook only: Balance opens only from step 6 at Watching,
which needs a Connect, and nothing returns the node to Not connected.
