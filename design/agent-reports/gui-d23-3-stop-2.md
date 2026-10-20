# GUI D23-3 STOP 2: unticking a consent, or Advanced to Guided, on a Minted card

Raised by the D23-3 implementer (Opus). FOLLOWUPS
`gui-plan-d24-r3-deferred-minors` M-2 ("Owner D23-3: a STOP if the build
meets it"). The build meets it: a ticked consent is a box the holder can
untick, and the header switch goes from Advanced to Guided at any step.

## Question

A card is Minted with a consent ticked (for example `--same-seed`). The
holder then (a) unticks it, or (b) switches Advanced to Guided on a `wsh`
preset with slot table `none`, where PMD-7i drops the ticks with no step 1
change. Does the Minted card clear, stay, or does the untick run a Mint?

## Where the spec is silent or contradicts itself

- §8.3 "Gating this round": "Any change after Minted returns the wizard to
  step 4 and clears the card from the screen", and in the same paragraph "A
  Minted card stays on screen through every node state change …: only a
  change to steps 1 to 3 clears it." A consent is a step 4 input, so the
  first sentence clears the card and the second keeps it.
- §8.3 "Consents at step 4" [D24-E1] names only the tick ("the tick runs a
  Mint"), not an untick. PMD-7i: "Advanced to Guided: … ticked consents drop".

## Options

- **A.** The card stays ("only a change to steps 1 to 3 clears it"); the
  consent is unset for the next Mint; no job runs.
- **B.** The card clears ("Any change after Minted"), step 5 closes.
- **C.** The untick runs a Mint job with the field unset (as the tick does),
  and its result replaces or keeps the card by rulings MR-2 and MR-3.

## Recommendation

B: the card on screen then always matches the inputs the next Mint would
use, which is what MR-2's justification relies on ("the kept card always
matches the current inputs"); A leaves a card minted with a consent the
inputs no longer hold, and its kit notes' re-mint lines name `--same-seed`.

## Provisional build (replaced by the ruling)

A (the stand-in, the least change): `CreateModel::untick_consent` and
`set_level(Level::Guided)`'s consent drop change only the consent fields;
the card, its saved mark and step 5 stay. Switch to B: call the model's
`clear_card` in both; to C: make `untick_consent` a Mint job as
`begin_consent` is.

No row asserts any option. Every other row continues.
