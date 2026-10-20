# GUI D23-4 STOP 3: a refused or missing value at Check, and what "not kept" keeps

Raised by the D23-4 implementer (Opus). The build meets it at step 2's first
edit and at step 5's Check.

## Question

(i) A card line that does not begin `mr1` "is not echoed or kept": does the
field keep the holder's text, or is the line removed from the field? (ii) While
a typed value is refused (a card line, the card digest, a plate entry, a seat
check), or no card line is given at all, what does Check do, and what text
shows beside it?

## Where the spec is silent

§12.1 "What each field accepts": "A card line must begin `mr1` in either case;
otherwise: 'Line <n> is not a card string: a card string begins with mr1.' The
line is not echoed or kept." Only the seat check says what the screen does
next: "on `Err(text)` the field shows `text` verbatim and Continue is
disabled". §4.1.1: "A request the GUI cannot fill that way is not sent." mr's
parser never hands over an empty `card` (`mr verify` with no card is a usage
error, exit 2: "the following required arguments were not provided: <mr1>...").
§12.1 gives Check one disabled text only, "Check waits for a synced node (Node:
<state>)." The rule cannot be run on every keystroke and remove the line: a
card typed by hand from the steel begins "m", which does not begin `mr1`.

## Options

(i) the field:

- **A.** The field keeps the text as typed; the refusal shows under it; the
  refused line gives no request value ("not kept" = not sent).
- **B.** The refused line is removed from the field when Check is pressed (or
  when step 2's Continue is pressed), and its refusal stays.

(ii) Check:

- **A.** Check is disabled while any value of steps 2 to 4 is refused or no card
  line is given (§4.1.1: not sent), with the first refusal text (card lines,
  then digest, then plate entries, then seat checks) beside it, and no text for
  a missing card.
- **B.** As A, with a text of the spec thread's for both cases.
- **C.** Check runs with the refused values left out; no card line at all
  disables it.

## Recommendation

(i) A and (ii) B: nothing invalid reaches mr, the holder's typing is never
destroyed, and a disabled Check always says why. Until a text is ruled, (ii) A.

## Provisional build (replaced by the ruling)

(i) A, (ii) A: `RestoreModel::check_gate` (after the running job's line and
the not-Synced text) is disabled while `RestoreModel::verify_request` gives
`None`, its reason `RestoreModel::first_refusal`. Switch (i) to B: clear the
refused lines in `RestoreModel::begin_check`. Switch (ii) to C: drop the refusal
test in `verify_request`. No row asserts these choices (rows assert the
refusal texts, that refused values are not request values, and Check's two
spec texts). Every other row continues.
