# GUI D23-2 STOP 1: the Port field holds text that is not a port

Implementer: Opus (plan lane D23, phase D23-2, "Implementer protocol").
Raised from FOLLOWUPS `gui-plan-d23-r3-deferred-minors` tests M-1 [D23-2]
("Node screen Port: a text that is not a number from 1 to 65535 has no
decided text or state"), which this phase owns and cannot build without a
decision.

## Question

What does the Node screen do when the Port field holds text that is not a
whole number from 1 to 65535 (empty, `abc`, `0`, `70000`, ` 38332x`), and the
holder presses Connect or Retry?

## Where the spec is silent (UI spec draft 24, §4.2.1)

- Node fields: "Port | number, default `38332` (Core's signet RPC port, …)".
- Connect: "The Node screen's "Connect", and the "Retry" of every node state,
  run a Connect with the Node screen's values."
- "Which values a job uses": "A Connect uses the Node screen's Port and Cookie
  file as they are when it starts."

No text, state or refusal is given for a Port that is not a number, and the
checks table starts at the cookie (check 1), so no check names it. The seed
rule (§4.6.1) also clears the field when a refused text is pasted into it,
which leaves it empty.

## Options

A. Connect and every Retry are disabled while Port is not a whole number from
   1 to 65535, with a text under the field (for example "Port is a number
   from 1 to 65535."). The node state does not change.
B. Connect runs and gives Node not reachable with reason U2, the port shown as
   typed ("no node answers at 127.0.0.1:abc. …, or correct the port").
C. The field accepts only digits (other keys are dropped), and Connect is
   disabled while it is empty or out of range, with no text.

## Recommendation

A: it fails closed before any call, keeps the node state's meaning (U2 says a
node did not answer, which is not what happened), and the text tells the
holder what to correct. It needs Brian's words for the text.

## What the build does meanwhile (provisional, to be replaced by the ruling)

`refugium_node::node::Node::port()` reads the field as a `u16` other than 0
(surrounding spaces trimmed); `begin_connect` refuses with
`Refusal::PortInvalid` otherwise, and `can_connect()` is false, so the Node
screen's Connect and Retry are disabled. No text is shown (none is decided).
The node state is unchanged. No row asserts this; every D23-2 row is built
and passes, none touching this point. Changing to the ruling touches
`Node::port`, `Node::can_connect`, `node_screen.rs`'s refresh and
`ui/round/node.slint` only.

## What continues

Everything: no D23-2 row depends on this point.
