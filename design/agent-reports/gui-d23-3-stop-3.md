# GUI D23-3 STOP 3: when the "This Mint was refused" panel goes

Raised by the D23-3 implementer (Opus). FOLLOWUPS
`gui-plan-d24-r2-deferred-minors` tests M-1 ("a STOP before GREEN if the
build needs it"). The build needs it: the panel is state the screen holds.

## Question

Ruling MR-3 (erratum D24-E2) shows a re-Mint's refusal as its own panel,
headed "This Mint was refused", below a kept Minted card. When does that
panel go?

## Where the spec is silent

§8.3 "What step 4 shows from the `Outcome`" [D24-E2]: "§4.1.1's refusal
state shows below the kept card's panel as its own panel, headed "This Mint
was refused" …, not in the card's place." Nothing says when it is removed:
at the next Mint job's start, at its result, or at a change to steps 1 to 3
that clears the card (which would otherwise leave the panel with no card
above it).

## Options

- **A.** It goes when the next Mint job starts (the Mint button or a consent
  tick), and when a change to steps 1 to 3 clears the card (the plan
  reviewer's suggested ruling text: "the refusal panel goes when the next
  Mint job starts, and when a change to steps 1 to 3 clears the card").
- **B.** It goes only when the next Mint job ends (replaced by that result),
  and when the card clears.
- **C.** It stays until the card clears.

## Recommendation

A: a running Mint's line then never shows beside the previous Mint's
refusal, and no refusal panel is left with no card above it.

## Provisional build (replaced by the ruling)

A: `CreateModel::begin_mint` (every Mint job, ticks included) and
`clear_card` drop it. Switch to B: drop it in `finish_mint` instead of
`begin_mint`; to C: only in `clear_card`. A case (g') for
`create_remint_failure_keeps_card` waits on the ruling.

Every row continues; none asserts when the panel goes.
