# GUI D23-4 STOP 2: "Line <n>" and "Entry <n>" after a dropped blank

Raised by the D23-4 implementer (Opus). FOLLOWUPS
`gui-plan-d23-r3-deferred-minors` tests M-2 [D23-4] ("'Line <n>' and 'Entry
<n>' after blank lines are dropped: whether `<n>` counts the dropped ones").

## Question

Card strings holds a blank line, then a line that is not a card string. Is the
refusal "Line 2 …" (its place in the field) or "Line 1 …" (its place among the
values sent)? The same for a plate entry after an empty entry ("Entry <n> …").

## Where the spec is silent

§12.1 "What each field accepts": "A value left empty (a blank Card-strings line,
or an empty plate or seat-check entry) is dropped, not refused …"; "A card line
must begin `mr1` in either case; otherwise: 'Line <n> is not a card string: a
card string begins with mr1.'"; "… is refused with: 'Entry <n> is a key record.
…'"; "Any other entry: 'Entry <n> is not an mk1 plate (it begins mk1).'" It does
not say what `<n>` counts once an empty value is dropped.

## Options

- **A.** `<n>` is the line's or entry's place on the screen, counting blank
  lines and empty entries (the holder finds it where they look).
- **B.** `<n>` is its place among the values left after the empty ones are
  dropped.

## Recommendation

A: the text points the holder at what they see; with B a blank line above the
bad one makes the number point at the wrong line.

## Provisional build (replaced by the ruling)

A: `refugium_view::restore` numbers each card line by its line in the field
(1 first, every line counted) and each plate entry by its entry (1 first,
every entry counted). Switch to B: count only non-empty values in
`RestoreModel::card_refusals` and `RestoreModel::plate_refusal`. No row asserts
either option (the rows' refused values have no empty value before them).
Every other row continues.
