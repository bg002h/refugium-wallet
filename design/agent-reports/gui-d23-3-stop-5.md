# GUI D23-3 STOP 5: the `--keys` legend on the wrong-path refusal

Raised by the D23-3 implementer (Opus): a row's expected value that the
build contradicts ("Implementer protocol (D23)").

## Question

§8.3's code 1 example (a record exported at another seat's path) says the
refusal shows "with the `--keys` legend line". At mr 922027fe the panel of
that refusal names no `--keys`, so §4.1.1's legend rule shows no `--keys`
line. Which binds?

## Where the spec contradicts the build (and itself)

- §8.3 "What step 4 shows from the `Outcome`", code 1: "Example: a record
  exported at another seat's path, mr's line "seat @<i>: <the record> is at
  <its path>, not at this seat's path <the seat's path>" …, with the
  `--keys` legend line."
- §4.1.1 "Where mr names a flag": "Every screen that shows a panel also
  shows, under it, the legend line for each flag the panel's text contains
  … (only the lines whose flag occurs)".
- Run at 922027fe (`api::create`, the example's request with `REC1`'s record
  without its `@1=` label at seat @0, `REC1` at seat @1): code 1; stdout is
  the preset line, the privacy line and `tip = 324,700, …`; stderr is "mr:
  seat @0: record 1 is at m/270028'/1'/1', not at this seat's path
  m/270028'/1'/0'; it is the same key as typed @1's: one key fills one seat;
  give each seat its own key; see "If a seat's key is in doubt" in `mr
  --help`". No line contains `--keys`. The text at 94757414
  (`crates/mr-cli/src/create.rs:1567`, the spec's citation) has no `--keys`
  either. Row `create_step4_wrong_path_refusal` expects "the `--keys`
  legend".

## Options

- **A.** §4.1.1's rule binds: no `--keys` line here; the row drops "the
  `--keys` legend".
- **B.** Step 4's code 1 state always shows the `--keys` legend line (a rule
  of its own beside §4.1.1's).
- **C.** Step 4 shows the `--keys` legend line whenever the failure line names
  a seat's key or path (a text test the spec does not give).

## Recommendation

A: §4.1.1's rule is the one every screen follows and needs no text test; the
refusal's own text tells the holder what to correct.

## Provisional build (replaced by the ruling)

A (the stand-in, §4.1.1's rule unchanged): `create_step4_wrong_path_refusal`
asserts the refusal state and mr's line, and leaves out the legend part.
Switch to B: in `refugium_view::create`, add the `--keys` line to the
legend of a Mint's refused state.

Every other row continues.
