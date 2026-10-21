# GUI D23-8 fold STOP 1: the other Retry states on the status bar

Raised by the D23-8 r1 fold (whole-diff r1 I-1, folded at Brian's word
2026-10-21, option A). Not decided by the fold: owed to Brian or the
coordinator.

## The question

Does the status bar show the state's text and "Retry" in the node states other
than Node not reachable that show "Retry" on the Node screen (Node too old,
Wrong network, Syncing, Tip old, Wallets disabled, Pruned, Node error)?

## What the spec says

- §4.2.1 "Node not reachable": "On the Node screen, on the status bar's state,
  and in place of every amount and address on every screen that shows node
  data, its text is 'Refugium cannot reach Bitcoin Core: <reason>. Press Retry
  when Bitcoin Core is running.', with 'Retry'." This names Node not reachable
  only.
- §12.1 row E18 repeats it for Node not reachable: "… on the Node screen and on
  the status bar".
- §4.2.1, after the checks table: "Every state but Synced shows 'Retry', which
  runs a Connect; none re-runs by itself." It does not say where.
- §4.2.1, later: "The status bar shows the node state's name."

So the spec binds the text and Retry on the status bar for Node not reachable,
and is silent on the other states there. This is the same silence STOP 1 (c)
met for Balance, Receive and Send (`gui-d23-8-stops-decided.md`).

## What the fold built

Option A below: the status bar shows Node not reachable's text and Retry, and
only the state's name in every other state. Row
`fold_i1_status_bar_not_reachable_text_and_retry` pins Not connected and
Synced (name only) and Node not reachable (name, text, Retry); it does not pin
the other states either way.

## Options

- **A. Node not reachable only (built).** The other states show only their
  name on the status bar, as "The status bar shows the node state's name"
  says. Their text and Retry show on the Node screen and, by STOP 1 (c), in
  place of the amounts, address or fields on Balance, Receive and Send.
  Switch: none.
- **B. Every state that shows Retry on the Node screen.** The status bar shows
  the state's text and Retry whenever `NodeState::shows_retry` holds (every
  state but Synced and Not connected), as STOP 1 (c) reads "Every state but
  Synced shows 'Retry'" for Balance, Receive and Send. Switch: in
  `crates/mr-gui/ui/shell.slint` `Footer`, change
  `if root.round && NodeBridge.not-reachable:` to
  `if root.round && NodeBridge.show-retry:`; drop `NodeBridge.not-reachable`
  (`ui/round/node.slint`, `src/node_screen.rs` `refresh`) if nothing else reads
  it; add a Wrong network case (text and Retry on the status bar) to the row.

## Recommendation: A

- It is what the spec writes: the status bar sentence is in Node not
  reachable's paragraph and in row E18, and the general rule for the bar is the
  state's name.
- Node not reachable is the one state a later job gives on any screen (rows R1
  to R4, R12, R13, row N6), so it is the one the holder meets away from the
  Node screen with no text in front of them. The other states come only from a
  Connect, which the holder starts on the Node screen (text and Retry there) or
  from a Retry beside a text (Balance, Receive, Send, the status bar's own);
  the status bar's name then says which state it is, and "Connect to your node"
  or the start screen reaches its text.
- It fails closed either way: no option gives a wrong card, address, seat
  binding or funds; a Retry only runs the Connect the Node screen's runs.

B is consistent with STOP 1 (c) (every state's text beside its Retry), and a
holder who pressed the status bar's Retry on the start screen and got Wrong
network sees only "Wrong network" there; B shows its text and Retry in place.
