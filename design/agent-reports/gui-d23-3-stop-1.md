# GUI D23-3 STOP 1: the consent tick while the node is not Synced

Raised by the D23-3 implementer (Opus). The plan names this point as known
("Implementer protocol (D23)", *Known open points*; FOLLOWUPS
`gui-plan-d24-r1-deferred-minors` tests M-1 and build M-2): "a STOP before
its GREEN".

## Question

At step 4, after a Mint that mr refused for want of a consent, the node
leaves Synced (a row R1 to R4, R12 or R13 reply to another job, or a Connect
that does not give Synced). What does the consent tick do?

## Where the spec is silent

- §8.3 "Consents at step 4" [D24-E1]: "the tick runs a Mint (§4.2.1 jobs
  table: its own `getblockchaininfo` tip read and checks 5 to 7, row R14,
  then `api::create`) with the field set, never a bare `api::create` call."
- §8.3 "Gating this round": "step 4's Mint is enabled when every seat has a
  key record, the node is Synced and no job runs (§4.2.1), otherwise disabled
  with "Mint waits for a key record for every seat and a synced node (Node:
  <state>)." or, while a job runs, with that job's line". It names Mint only.
- §4.2.1 "One Core job at a time": "While a job runs, every input that starts
  a job is disabled, with the running job's line beside it: … Create's Mint
  and step 4's consent ticks [D24-E1]". It covers a running job, not a node
  that is not Synced.
- §4.2.1 "Which values a job uses": "a job other than a Connect runs only
  while the node is Synced". So a tick cannot run its Mint then, but no text
  says whether it is disabled or records the consent.

## Options

- **A.** The tick is disabled, as Mint is, with Mint's text "Mint waits for a
  key record for every seat and a synced node (Node: <state>)."; the consent
  is not recorded.
- **B.** The tick records the consent (the field set for the next Mint) and
  runs no job; Mint then waits as the gating says.

## Recommendation

A: the tick is an input that starts a Mint job, and a job other than a
Connect runs only while Synced; A treats it exactly as Mint, so no consent is
recorded that the holder has not seen mr act on, and its text already exists.

## Provisional build (replaced by the ruling)

A (the stand-in): `refugium_view::create::CreateModel::consent_offers` gives
each tick Mint's gate (`mint_gate`), so while the node is not Synced the tick
is disabled with Mint's waits text, and `begin_consent` returns that gate
without ticking. Switch to B: in `begin_consent`, set the tick before the
gate check and return `Ok` with no job when only the node state refuses.

No row asserts either option. Every other row continues.
