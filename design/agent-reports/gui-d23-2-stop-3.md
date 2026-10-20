# GUI D23-2 STOP 3: the form of "the HTTP status" and "the code and message" in texts

Implementer: Opus (plan lane D23, phase D23-2, "Implementer protocol": the
implementer never chooses text). Three text forms the spec leaves open, each
needed by a D23-2 text.

## Questions

(a) In Node error, rows R8, R9 and R10, how are "the HTTP status" and "the RPC
error's code and message, verbatim" written?

(b) Check 9's text is "mr's line, verbatim … then "Refugium needs an unpruned
node."": what separates the two (a line break, a space)?

(c) A reply that is a JSON-RPC reply with a null `error` but whose result lacks
a field a check reads (for example `getnetworkinfo` with no `version`): which
state or row, and what text?

## Where the spec is silent (UI spec draft 24, §4.2.1)

- Node error: "The node at 127.0.0.1:<port> answered with an error: <the HTTP
  status, or the RPC error's code and message, verbatim>."
- R8: ""Bitcoin Core refused <method>: <error.message>" verbatim (for a body
  that is not a JSON-RPC reply: the HTTP status)".
- R9: ""Bitcoin Core refused: " and its error message verbatim (the HTTP status
  for a body that is not a JSON-RPC reply)".
- R10: ""Bitcoin Core answered <method> with an error: <the RPC error's code
  and message, verbatim>." (for a body that is not a JSON-RPC reply: the HTTP
  status)".
- Check 9: "mr's line, verbatim: "an unpruned node (…)" (…), then "Refugium
  needs an unpruned node.""
- (c): the checks table and "Replies after Connect" classify RPC errors and
  bodies that are not JSON-RPC replies; neither names a well-formed reply
  missing a field (Core always sends these fields, so this is a malformed
  node or a proxy).

## Options

(a) A1: `HTTP 500` and `-5 Invalid Bitcoin address` (code, a space, the
message). A2: `HTTP 500 Internal Server Error` (the status line's code and
reason) and `error -5: Invalid Bitcoin address`. A3: `500` and `-5: Invalid
Bitcoin address`.
(b) B1: a line break (mr's line is a line of mr's output). B2: one space.
(c) C1: as a body that is not a JSON-RPC reply, with HTTP status 200 (Node
error at a Connect, R10 for a job's tip read). C2: a text of its own.

## Recommendation

A1, B1, C1: each adds no word to the spec's texts.

## What the build does meanwhile (provisional, to be replaced by the ruling)

A1, B1 and C1: `refugium_node::reply::error_detail` and `http_status_text`
(one place each), `refugium_node::checks::PRUNED_TEXT`, and the `chain_info`
/ `version` reads in `checks::connect` and `reply::classify`. The rows assert
what the spec fixes (the lead text, that the status or the code and message
appear; `check_9_pruned` asserts B1 and mr's line against mr-codec's own),
so a ruling of A2/A3 or B2 changes those constants and one assertion.

## What continues

Everything: every D23-2 row is built and passes.
