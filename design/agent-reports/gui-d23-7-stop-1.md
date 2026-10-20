# GUI D23-7 STOP 1: which events drop a PSBT not yet saved

Implementer: Opus (plan lane D23, phase D23-7). Built provisionally with
option A; nothing here is decided by the implementer. FOLLOWUPS
`ui-spec-d24-r1-create-balance-send-deferred-minors` M-8 is this point.

## Question

§12.3 names two events that remove the Review block and drop a PSBT not yet
saved: a change to a field, and row E18 (Node not reachable). Which other
events do, and what does a later Build that ends without a PSBT do to an
earlier Review?

## Where the spec is silent

- §12.3 Build: "Any later change to From, Pay to, Amount, "Send everything"
  or Fee rate removes the Review block and the PSBT (a PSBT not yet saved is
  dropped) and enables Build again; Save is never shown without the Review
  of the PSBT it writes."
- §12.3 journey JS-12: "Node not reachable, Send disabled, its fields kept, a
  PSBT not yet saved dropped (§12.1 row E18)".
- §12.3: "Send is enabled only while Balance shows amounts (§12.2 "What
  Balance shows"); otherwise it is disabled with Balance's text." It does not
  say whether the Review comes back when Send is enabled again.
- §4.2.1 rows R9, R10, R14: their text is shown "in place of that job's
  result"; whether an earlier Build's Review stays beside it is not said.

Three cases are undecided:

- (a) rows E1 (an input change), E8 (Back at the wallet-file screen), E25 (a
  Connect) and a new run: the kept results go, so Balance shows no amounts
  and Send is disabled; after Check and "Watch this setup" reach Watching
  again and a Balance read, does the old Review come back?
- (b) Balance's items 6 and 7 (a Balance Refresh that found `scanning`, or
  ended by row R10 or R14): Send is disabled while the same Watching stands;
  after a good Refresh, does the Review come back?
- (c) "Build PSBT" pressed again (no field change) and that Build ending
  without a PSBT (rows R9, R10, R14, `isvalid` false, the sum check, a change
  step state): does the earlier Review stay?

## Options

- A (built): a Build's result is shown only while the run's Watching it was
  built under stands (the stamp §12.2 already uses for "No amount read before
  the latest run reached Watching is ever shown"). So (a) drops it, as E18
  does; (b) hides it while Send is disabled and shows it again after a good
  Refresh under the same Watching; (c) the later Build's result replaces it
  (the Review is dropped, its text or the field's refusal shown).
- B: drop the PSBT whenever Send is disabled, for any reason (a, b and c all
  drop).
- C: drop only on a field change and row E18; keep it through (a), (b) and
  (c), shown again whenever Send is enabled.

## Recommendation

A. It fails closed: a PSBT built from a wallet state that a later run or a
Connect has replaced is never offered for Save; (b) changes no wallet state
(Balance only re-read); (c) shows one Build's result at a time, as "in
place of that job's result" reads. C would offer, after a Connect to another
node, a PSBT built against the old one.

## What continues

Every D23-7 row: none asserts (a), (b) or (c) beyond row E18
(`send_node_not_reachable_drops_unsaved`, which passes under A, B and C).
The provisional build is `SendModel::shown_result` and `finish_build` in
`crates/refugium-view/src/send/mod.rs`; B or C is a change there and a row.
