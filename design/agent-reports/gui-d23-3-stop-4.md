# GUI D23-3 STOP 4: "the sibling question is answered" with only a tick

Raised by the D23-3 implementer (Opus). Ruling PMD-7d against PMD-2.

## Question

Step 2's Continue is enabled "only when every row has a role, every seat a
letter, and the sibling question is answered" (PMD-7d). This round the
sibling question is only a tick (PMD-2). When is it "answered"?

## Where the spec and the rulings contradict each other

- PMD-7d (plan "D23 rulings"; row `create_step2_complete`): "step 2 is
  complete when every row has a role, every seat a letter, and the sibling
  question is answered (Continue enabled); mr judges the rest at step 3's
  path call."
- PMD-2 (folded, §8.3 step 2): "no sibling list is offered this round, so
  `sibling`, `sibling_keys`, `card_order` and `key_owner` stay at their
  defaults and, without the tick, mr's refusal stands". Row
  `create_step2_sibling_list`: "only the tick; without it, mr's refusal
  stands".
- With a tick alone, "answered" can only mean "ticked"; then Continue is
  disabled without the tick, and mr's refusal can never stand (step 3's path
  call, which shows it, is never reached). With both answers possible, the
  question needs a second answer whose text the spec does not give.

## Options

- **A.** The question counts as answered whatever the tick's state (an
  unticked box is the answer "there are other cards"); without the tick,
  mr's sibling refusal shows at step 3's path line ("Correct what mr names
  before the paths can be shown.") and at Mint.
- **B.** Answered means ticked: Continue is disabled until the tick (a
  disabled-Continue reason text is then needed, and PMD-2's "mr's refusal
  stands" is unreachable).
- **C.** Two answers, the tick and a second choice with its own text (not in
  the spec).

## Recommendation

A: it adds no text, keeps PMD-2's refusal reachable, and every journey still
fails closed (mr refuses without the attestation).

## Provisional build (replaced by the ruling)

A: `CreateModel::step2_complete` checks roles and seat letters only.
`create_step2_complete` asserts those parts and leaves out the sibling part;
`create_step2_sibling_list` (mr's refusal stands without the tick) passes
under A. Switch to B: add `&& self.sibling` to `step2_complete` and a
reason text.

Every other row continues.
