# GUI D23-7 STOP 2: the Review block's line forms

Implementer: Opus (plan lane D23, phase D23-7). Built provisionally with
option A; nothing here is decided by the implementer.

## Question

What words and forms do the Review block's lines take: each output, the
change mark's place, the fee, and the inputs' count and sum?

## Where the spec is silent

§12.3 Review: "From the result and `decodepsbt`: each output's address and
amount, the change output (at `changepos`; none when it is -1) marked
"Change, back to this setup", the fee (the result's `fee`) and the inputs'
count and sum." Only "Change, back to this setup", the fee warning and the
"Not signed. …" text are given verbatim; no label, order or form for the
other lines. (D23-3 STOP 7 was the same kind of point for the save dialog.)

## Options

- A (built, `crates/refugium-view/src/send/texts.rs`, `output_line`,
  `fee_line`, `inputs_line`), in this order, amounts with 8 decimals and
  "sBTC" (§5.4):
  - each output, in the PSBT's order: `<address>: <amount> sBTC`, the change
    as `<address>: <amount> sBTC (Change, back to this setup)`;
  - `Fee: <amount> sBTC`;
  - `Inputs: <count>, <sum> sBTC`;
  - the fee warning when it applies;
  - the "Not signed. …" text, last.
- B: a two-column table (address | amount) with "Fee" and "Inputs" rows.
- C: other words the spec thread chooses.

## Recommendation

A, with the nouns the spec itself uses ("fee", "inputs"); each line selectable
text, so the address can be compared character by character against a
signer's screen.

## What continues

Every D23-7 row: `send_review` asserts the Review's values (outputs,
change, fee, inputs' count and sum, the "Not signed" text) and only that the
change's line holds its address and the mark; it does not pin A's words.
