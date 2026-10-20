# GUI D23-2 STOP 2: no reply to a Connect call after check 2

Implementer: Opus (plan lane D23, phase D23-2, "Implementer protocol").
Raised from FOLLOWUPS `ui-spec-d24-r2-node-restore-deferred-minors` M-1
[→ D23-2], which this phase owns: the spec's text gives two readings, and
the build must pick one to code the Connect.

## Question

At a Connect, `getnetworkinfo` answered (checks 2, 2a, 3 and 4 passed), then
a later call of the same Connect (`getblockchaininfo` or `listwallets`) gets
no HTTP reply (connection refused, the connect timeout passes, or it closes
before a reply; Core stopped between two calls), or an HTTP 503 whose body is
not a JSON-RPC reply. Which state does the Connect give: Node not reachable
(reason U2 or U3, check 2) or Node error?

## Where the spec reads two ways (UI spec draft 24, §4.2.1)

- Check 2: "An HTTP connection to 127.0.0.1:<port> answers: not no reply (the
  connection is refused, its 10-second connect timeout passes, or it closes
  before a reply), and not an HTTP 503 reply whose body is not a JSON-RPC
  reply | Node not reachable | reason U2 (no reply) or U3 (HTTP 503)".
- "At Connect, any other failure of a call in checks 2a to 9 (an HTTP reply
  whose body is not a JSON-RPC reply, or an RPC error other than those above)
  gives the state **Node error**: "The node at 127.0.0.1:<port> answered with
  an error: <the HTTP status, or the RPC error's code and message,
  verbatim>.""

Reading 1 (the review's, FOLLOWUPS M-1): no reply on a later call is "any
other failure", so Node error; but Node error's template has a slot only for
an HTTP status or an RPC error, and there is neither.
Reading 2 (the parenthetical): "any other failure" is defined as "an HTTP
reply whose body is not a JSON-RPC reply, or an RPC error"; no reply is
neither, so it stays check 2's failure on whichever call meets it: U2 (or U3
for the 503).

## Options

A. Reading 2: U2 (no reply) or U3 (HTTP 503) on any call of the Connect.
B. Reading 1: Node error, with a text for the slot Brian gives (for example
   "no reply").

## Recommendation

A: it needs no new text, it matches the same failure on a job after a Connect
(row R4: U2 or U3 "on every call"), and its advice ("Start Bitcoin Core …, or
correct the port") is right for a node that stopped. Both fail closed with
Retry.

## What the build does meanwhile (provisional, to be replaced by the ruling)

Option A: `refugium_node::checks::connect` maps `Failure::NoReply` to U2 and
an HTTP 503 with a non-JSON-RPC body to U3 on every call of the Connect
(`other_failure`). No row asserts a later call's no reply; `check_2_not_reachable`
and `check_2_http_503_shutting_down` test the first call, as their rows say.
Option B changes `other_failure` and adds the text.

## What continues

Everything: no D23-2 row depends on this point.
