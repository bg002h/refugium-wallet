# GUI D23-2 STOPs 1 to 3: decisions

Decided by the coordinator's decision agent (Opus), acting for the coordinator
under the autonomy Brian granted through lane D23's final merge, not for Brian.
Inputs: `gui-d23-2-stop-1.md`, `-stop-2.md`, `-stop-3.md`, the build report
`gui-d23-2-build.md`, plan lane D23 ("Implementer protocol (D23)", "D23
rulings": no ruling names any of these points), and UI spec draft 24 §4.2.1
with errata D24-E1 and D24-E2 (neither touches these points). Each PROVISIONAL
decision has a line in FOLLOWUPS `gui-d23-2-provisional-stops`
(status `owed-to-brian`) for Brian to ratify.

| STOP | Class | Decision |
|---|---|---|
| 1 Port text that is not a port | PROVISIONAL | Option A, with Fee rate's form: accepted when the text, spaces removed at both ends, is digits only and from 1 to 65535; otherwise "Port: from 1 to 65535." under the field, Connect and every Retry disabled, node state unchanged |
| 2 No reply on a Connect call after check 2 | BOUND | Option A: U2 (no reply) or U3 (HTTP 503, body not JSON-RPC) on any call of the Connect (the stand-in) |
| 3a Form of "the HTTP status" / "code and message" | PROVISIONAL | A1: `HTTP 500`; `-5 Invalid Bitcoin address` (the stand-in) |
| 3b Check 9's join | PROVISIONAL | B1: a line break (the stand-in) |
| 3c A null-`error` result missing a field a check reads | PROVISIONAL | C1: as a body that is not a JSON-RPC reply at HTTP 200 (the stand-in) |

## STOP 1: the Port field holds text that is not a port

**Class: PROVISIONAL.** §4.2.1 gives only "Port | number, default `38332`" and
no accept rule, text or state for other text; no ruling names it (FOLLOWUPS
`gui-plan-d23-r3-deferred-minors` tests M-1 records the gap).

**Nearest analogous wording** (§12.3 "Fields", the spec's only other number
field with an accept rule): "Fee rate | sat/vB, the text (spaces removed at both
ends) matching `^[0-9]+(\.[0-9]{1,3})?$`, from 1 to 1000 | "Fee rate: from 1 to
1000 sat/vB, digits with "." as the decimal point, at most 3 decimals."", and
"Build PSBT", "enabled when … Amount (or "Send everything") and Fee rate are each
accepted".

**Decision.** Option A, built on that analogue:

- Port is accepted when its text, spaces removed at both ends, is one or more
  ASCII digits (`^[0-9]+$`) whose value is from 1 to 65535 (leading zeros read
  as Fee rate's "007" is: `038332` is 38332). A sign (`+38332`), an inner space,
  any other character, empty, `0` and `70000` are not accepted.
- While Port is not accepted, the Node screen shows under the field "Port: from
  1 to 65535." (Fee rate's text with its field, range and no decimal clauses),
  and Connect and every Retry are disabled (Retry "run[s] a Connect with the Node
  screen's values", §4.2.1 Connect). No call is made and the node state does
  not change ("editing a Node screen field leaves it as it is", §4.2.1 Node
  states). "Not used until you press Connect." still shows under Port by its own
  rule (Synced and Port differs from the latest Connect's), which binds.

**Why.** It fails closed before any call. Option B gives U2, whose text says no
node answered, which did not happen, and whose "127.0.0.1:abc" is not an
address. Option C (or the stand-in: disabled, no text) leaves a holder with a
disabled Connect and no reason, while the spec's analogous field gives its
refusal text. The text reuses the Fee rate text's form and adds no word but the
field's name and range.

**Changed from the stand-in.** The stand-in parsed with Rust's `u16` parser,
which takes a leading `+` (`+38332` was accepted), and showed no text. Built:
`Node::port` checks digits only; `refugium_node::node::PORT_REFUSAL`,
`Node::port_refusal()`, `NodeBridge.port-refusal` and its line under the field.

**Alternative.** No text (the stand-in's behaviour), or other words: change
`PORT_REFUSAL` (one constant) or have `port_refusal()` return `None`.

## STOP 2: no reply to a Connect call after check 2

**Class: BOUND.** §4.2.1 defines the Node error case by its parenthetical:
"At Connect, any other failure of a call in checks 2a to 9 (an HTTP reply whose
body is not a JSON-RPC reply, or an RPC error other than those above) gives the
state **Node error**: "The node at 127.0.0.1:<port> answered with an error: <the
HTTP status, or the RPC error's code and message, verbatim>.""

No reply is neither of the two kinds the parenthetical names, and Node error's
text has a slot for only those two (an HTTP status or an RPC error's code and
message), so reading 1 cannot be built without a text the spec does not give.
Check 2 is stated of the connection, not of one call: "An HTTP connection to
127.0.0.1:<port> answers: not no reply (the connection is refused, its 10-second
connect timeout passes, or it closes before a reply), and not an HTTP 503 reply
whose body is not a JSON-RPC reply | Node not reachable | reason U2 (no reply)
or U3 (HTTP 503)", and U2's "When" is "no HTTP reply (check 2, row R4)" with no
method named. Read whole, the text gives U2 or U3 on whichever call of the
Connect meets it, as row R4 does "on every call" after a Connect.

**Decision.** Option A, which the stand-in already builds
(`checks::other_failure`). Tests added assert it on `getblockchaininfo` and
`listwallets`.

**Alternative** (if Brian reads "any other failure" as reading 1): Node error
with a slot text he gives; `checks::other_failure` and `reply::error_detail`'s
`NoReply` arm change. Not filed as provisional: the text decides it.

## STOP 3: text forms

**Class: PROVISIONAL** for (a), (b) and (c): §4.2.1 names what is shown ("the
HTTP status", "the RPC error's code and message, verbatim", "mr's line, verbatim
… then "Refugium needs an unpruned node."") but not its written form, and no
ruling does.

**(a) Decision A1.** The HTTP status is written `HTTP <status>` (`HTTP 500`);
an RPC error's code and message are the code, one space, then the message
verbatim (`-5 Invalid Bitcoin address`). So Node error reads "The node at
127.0.0.1:38332 answered with an error: HTTP 500." or "… with an error: -1
unexpected failure.", R10 "Bitcoin Core answered getreceivedbyaddress with an
error: -5 Invalid Bitcoin address.", R8 "Bitcoin Core refused importdescriptors:
HTTP 500" and R9 "Bitcoin Core refused: HTTP 500".
*Cite:* the spec writes every status as `HTTP <code>` ("HTTP 401", "HTTP 503",
"HTTP 500", "HTTP 404", §4.2.1 throughout), and every RPC error as its code,
then its message ("-5 "Invalid Bitcoin address" (row R10)", "-28 "Loading
banlist…"", "-4 "Wallet already loading."", §4.2.1's run notes), the quotes
there marking literal text as everywhere in the spec; its display texts show
a message unquoted (U4 "Bitcoin Core is starting: <its error message,
verbatim>"). A2 adds a reason phrase Core's body does not carry into the
classification and a word ("error"); A3 drops "HTTP", which a bare "500" leaves
unexplained.
*Alternative:* A2 or A3: `reply::http_status_text` and `reply::error_detail`
(one line each) and the added rows' expected strings.

**(b) Decision B1.** A line break between mr's line and "Refugium needs an
unpruned node.".
*Cite:* mr's line is one line of mr's output (`rescan_prerequisites` returns it
as its own entry, which `check_9_pruned` reads), and the spec shows mr's lines
"one line per line" ("Showing an `Outcome`", §4.1.1). Where the spec means a
space join it writes the space into the quote (R9: ""Bitcoin Core refused: " and
its error message"); check 9's quotes have none. mr's line begins in lower case
and is not a sentence, so a space join reads as one malformed sentence.
*Alternative:* B2 (one space): `checks::PRUNED_TEXT`'s `\n` and the
`check_9_pruned` / `node_screen_state_text_and_retry` expected strings.

**(c) Decision C1.** A JSON-RPC reply with a null `error` whose result lacks a
field a check reads, or has it with another JSON type (`getnetworkinfo`'s
`version`; `getblockchaininfo`'s `chain`, `blocks`, `headers`, `time`,
`mediantime`, `initialblockdownload`, `pruned`), is classified as a body that is
not a JSON-RPC reply at HTTP 200: at a Connect, Node error "… answered with an
error: HTTP 200."; on a job's tip read, row R10 "Bitcoin Core answered
getblockchaininfo with an error: HTTP 200.". `signet_challenge` stays optional
(Core before 29.0 and regtest give none).
*Cite:* the spec's only class for a reply whose body the checks cannot read is
"an HTTP reply whose body is not a JSON-RPC reply" (Node error at a Connect,
R8 to R10 after it), shown by "the HTTP status"; R11 "its result is used"
presumes a result that can be used. It fails closed (no state a check did not
reach), keeps Retry, and adds no text. C2 needs a text the spec does not give.
*Alternative:* C2, a text of its own: `checks::connect`'s two `let … else`
arms and `reply::classify`'s `chain_info` `None` arm.

## Tests (TDD)

Added rows (not in the plan's tables; each named for its STOP):

- `stop_1_port_accepts_1_to_65535` (`crates/refugium-node/tests/checks.rs`):
  the accept rule, the text, Connect refused with no call and no state change.
  Fails on the stand-in (`+38332` accepted; no `port_refusal`).
- `stop_1_node_screen_port_refusal` (`crates/mr-gui/tests/node_screen.rs`): the
  text under Port, Connect and Retry disabled, the state unchanged, no call.
  Fails on the stand-in (no text).
- `stop_2_later_call_no_reply_is_check_2` (`checks.rs`): no reply and HTTP 503
  (no JSON-RPC body) on `getblockchaininfo` and on `listwallets` give U2 / U3.
  Equals the stand-in.
- `stop_3_node_error_detail_form` (`checks.rs`): Node error's exact texts for
  HTTP 500 and `-1 unexpected failure`. Equals the stand-in.
- `stop_3_result_missing_field_is_http_200` (`checks.rs`): `version` missing,
  `pruned` missing and `blocks` of another type give Node error "HTTP 200".
  Equals the stand-in.
- `stop_3_reply_detail_forms` (`crates/refugium-node/tests/replies.rs`): R8, R9
  and R10's exact texts for an HTTP 500 body and for `-5 Invalid Bitcoin
  address`, and R10 at HTTP 200 for a tip read missing a field. Equals the
  stand-in.

(b) is asserted exactly by the planned rows `check_9_pruned` and
`node_screen_state_text_and_retry`, unchanged.
