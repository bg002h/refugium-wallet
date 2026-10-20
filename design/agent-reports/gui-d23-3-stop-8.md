# GUI D23-3 STOP 8: a change to steps 1 to 3 while a Mint job runs

Raised by the D23-3 implementer (Opus) while building GREEN. The build meets
it: Create's step 1 to 3 inputs are not among the inputs a running job
disables, so the holder can change one while a Mint's `getblockchaininfo` or
`api::create` runs.

## Question

A Mint job runs. Before it ends, the holder changes a step 1 to 3 input (a
preset, a letter, a name, a key field). The job then ends with a card, or
with mr's refusal, for the inputs as they were when Mint was pressed. What
does step 4 show?

## Where the spec is silent

- §4.2.1 "One Core job at a time": "While a job runs, every input that starts
  a job is disabled … so are the Node screen's fields and Restore steps 2 to
  4's fields (§12.1 row E2)". Create's fields are not listed.
- §8.3 Gating: "Any change after Minted returns the wizard to step 4 and
  clears the card"; ruling MR-2's justification: "the kept card always
  matches the current inputs". A Mint that ends after the change is neither
  "after Minted" nor covered by MR-2.

## Options

- **A.** The job's result is not shown (no card, no refusal state); the job
  still ends (the node takes its end, row N6 and the session tip as usual).
  The holder presses Mint again.
- **B.** The result is shown as usual: a card that does not match the inputs
  on screen until the next change clears it.
- **C.** Create's step 1 to 3 inputs are disabled while a Mint runs, with
  Mint's line, as Restore's are during its jobs.

## Recommendation

C: it keeps MR-2's invariant without dropping a result the holder waited for,
and it mirrors §12.1 row E2. A is the smallest safe stand-in.

## Provisional build (replaced by the ruling)

A: every change to steps 1 to 3 moves the model's generation, and
`CreateModel::finish_mint` drops the result of a job begun at an earlier
generation (`job_text` cleared, nothing else changed). Switch to B: remove
that check; to C: disable step 1 to 3's fields while `Node::running()` is
`Some(JobKind::Mint)`.

No row asserts any option. Every row continues.
