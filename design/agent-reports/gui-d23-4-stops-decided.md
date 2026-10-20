# GUI D23-4 STOPs 1 to 3: decisions

Decided by the coordinator's decision agent (Opus), acting for the coordinator
under the autonomy Brian granted through lane D23's final merge, not for Brian.
Inputs: `gui-d23-4-stop-1.md` to `-stop-3.md`, the build report
`gui-d23-4-build.md`, plan lane D23 (phase D23-4, "Implementer protocol (D23)",
"D23 rulings"), UI spec draft 24 §4.1.1, §4.6.1 and §12.1 with errata D24-E1 to
D24-E4 (none touches §12.1), and FOLLOWUPS `gui-d23-2-provisional-stops` and
`gui-d23-3-provisional-stops` (no decision here contradicts one of those).
Each PROVISIONAL decision has a line in FOLLOWUPS `gui-d23-4-provisional-stops`
(status `owed-to-brian`).

No STOP is PARKED: none of them changes what mr is given or what it decides.
Every option chosen sends mr nothing the holder has not typed and shows mr's
outcome as §12.1's step 5 table maps it.

| STOP | Class | Decision | Build |
|---|---|---|---|
| 1 Another wallet's plate; JR-7 "without one, amber" | BOUND (step 5's table); JR-7's text filed for the spec thread | A: `OTHER1` gives the row's two outcomes; `FOREIGN1` pins mr's refusal with and without seat checks | the stand-in; one row added |
| 2 `<n>` in "Line <n>" / "Entry <n>" after an empty value | PROVISIONAL | A: `<n>` counts every line and entry shown, empty ones included | the stand-in; one row added |
| 3(i) What "not kept" keeps | PROVISIONAL | A: the field keeps the text as typed; the refused line gives no request value | the stand-in; one row added |
| 3(ii) Check while a value is refused or no card line is given | PROVISIONAL | A: Check disabled, with the first refusal's text (card lines, digest, plates, seat checks); no text for a missing card | the stand-in; one row added |

## STOP 1: another wallet's plate, and JR-7's "without one, amber"

**Class: BOUND** for what Refugium shows; the journey row's text is wrong
against mr at the pin and is filed for the spec thread.

**What binds.** §12.1 "Step 5, Check", the state table: "code 1 or 2 | not run |
§4.1.1's refusal or usage state, for verify", and "code 0, stdout's last line
begins `verify: passed, but ` … | **Checked, not every seat tied** (amber)".
§4.1.1: "Nothing in the panel is reworded, merged or dropped". The state is
decided by mr's code and last line, never by Refugium; no product code depends
on which plate is typed.

**Where the spec is wrong.** §12.1 "Journey decisions", step 3: "types a plate
of another wallet | refusal | with a seat check, mr refuses the key; without
one, mr's verify last line says the seat is only filled (amber state)". Run by
this agent on `mr 0.1.0-dev (922027fe)`, `mr verify CARD --network signet
--keys "@0=PLATE0" "@1=<plate>"` with and without `--seat-check SC0
--seat-check SC1`:

| Plate at @1 | No seat check | With seat checks |
|---|---|---|
| `OTHER1` (a foreign key under the card's declared fingerprint 5d388376) | exit 0, "verify: passed, but seats @0, @1 are only filled: …" | exit 1, "mr: seat @1: plate 2 has sc:2048-1dbe-…, not `--seat-check` value 2: its key half differs …" |
| `FOREIGN1` (the same key under its own fingerprint 9a6a2580) | exit 1, "mr: the seating rule fails: plate 2 at seat @1's path m/270028'/1'/1' carries fingerprint 9a6a2580, but the card declares 5d388376 for seat @1: most likely another wallet's plate, …" | exit 1, the same line |

The restore set's card declares fingerprints, so another wallet's plate made
the ordinary way (`FOREIGN1`) is refused at verify either way; JR-7's amber
outcome needs a card made with `--no-fingerprints`, or a plate minted under the
declared fingerprint over a foreign key (`OTHER1`). The GUI shows mr's state in
every case, so the defect is in the journey row's description of mr, not in
the build. Per the coordinator's instruction, no GUI behaviour is invented to
match the row: filed as FOLLOWUPS `gui-d23-4-stop-1-spec-text` (owner: spec
thread).

**Decision.** Option A. `check_plate_of_another_wallet` keeps `OTHER1` for the
row's two outcomes (the plan's Expected, "with a seat check: refused; without:
S5-2", which only `OTHER1` gives) and its `FOREIGN1` case without a seat check;
the added row `stop_1_foreign_plate_refused_either_way` pins `FOREIGN1`'s
refusal with seat checks too, the claim the spec-text item rests on.

**Why.** A pins both outcomes the spec names on a plate that gives them, and the
case a holder actually meets. B would leave the realistic case unpinned and the
spec's wrong text unchallenged; C drops half of the plan's row.

**Alternative.** B (`OTHER1` only): delete the `FOREIGN1` case and the added row.
C (`FOREIGN1` only): replace `OTHER1` in the row's first two cases.

## STOP 2: "Line <n>" and "Entry <n>" after a dropped empty value

**Class: PROVISIONAL.** §12.1 "What each field accepts" drops "a blank
Card-strings line, or an empty plate or seat-check entry" and gives "Line <n> is
not a card string …" and "Entry <n> is …" without saying what `<n>` counts.

**Nearest wording.** The texts themselves: "Line <n>" and "Entry <n>" name a
line of the field and an entry on the screen. "Dropped" in the same paragraph
is said of the request ("it carries no data"), not of the field: the field
still shows the blank line or the empty entry box.

**Decision.** Option A: `<n>` is the line's place in Card strings and the
entry's place among the Plate entries, counting blank lines and empty entries
(1 first).

**Why.** The holder finds the refused value where the text points; with B a
blank line or an empty entry above it makes the number point at the wrong one.
Both options fail closed (a refused value is never sent); A is the less
surprising. mr's own "plate <n>" numbering (the values sent) is not affected:
no request is sent while a refusal shows (STOP 3).

**Alternative.** B (count only non-empty values): number the filtered values
in `RestoreModel::card_lines` and `RestoreModel::plate_refusal` (and
`plate_values`' `plate_check` call) instead of the field's indices; row
`stop_2_numbers_count_empty_values` then expects "Line 1" / "Entry 1".

## STOP 3: a refused or missing value at Check, and what "not kept" keeps

**Class: PROVISIONAL** for both parts. §12.1: "The line is not echoed or kept."
says neither that the field is cleared nor when; it says nothing of Check while
a value is refused, or while no card line is given.

### 3(i) The field

**Nearest wording.** §4.6.1 "No other field takes a seed" says "refuses and
clears" where a field is to be cleared, and §12.1 quotes it so ("it refuses and
clears seed words or an `ms1` string"); the card-line rule, a few lines below,
does not say "clears". §4.1.1's usage state: "The screen's inputs stay as
typed." "Not echoed" is met by the refusal text, which quotes nothing of the
line.

**Decision.** Option A: the field keeps the text as typed, the refusal shows
under it, and the refused line gives no request value ("not kept": not kept as
a value, not sent).

**Why.** Nothing invalid reaches mr either way (fail-closed); A never destroys
the holder's typing, and a line typed by hand from the steel begins `m`, so a
rule that removed refused text could not run per keystroke anyway (the STOP's
point). B would remove text the holder may only have mistyped, at a press whose
effect the spec does not describe.

**Alternative.** B (remove the refused lines when Check or step 2's Continue is
pressed): clear them in `RestoreModel::begin_check` and in the step 2 Continue
handler; row `stop_3_refused_line_stays_typed` then expects the field without
them.

### 3(ii) Check

**Nearest wording.** §4.1.1: "A request the GUI cannot fill that way is not
sent." mr's parser never hands over an empty `card` (usage error, exit 2), and
never a value Refugium refused. §12.1's seat-check rule is the one case the spec
decides: "on `Err(text)` the field shows `text` verbatim and Continue is
disabled". §12.1's only text beside a disabled Check is "Check waits for a
synced node (Node: <state>).", a node text; the spec has no text for a missing
card, so none is invented.

**Decision.** Option A: Check is disabled while any value of steps 2 to 4 is
refused, or no card line is given; beside it, the first refusal's text (card
lines, then the digest, then plate entries, then seat checks: the steps'
order); no text when only the card is missing. The running job's line and the
not-Synced text come first (build reading 4).

**Why.** A sends nothing the GUI could not fill as mr's parser would, and reuses
the refusal texts the spec gives. C would run verify without a value the holder
typed (a refused plate becomes mr's "no seed and no plate given" for that seat,
pointing at the wrong cause). B needs a text of the spec thread's; until one is
ruled, A.

**Alternative.** B (a text for both cases, e.g. one for the missing card): give
`RestoreModel::check_gate`'s `None` arm a reason. C (run with refused values
left out): drop the `first_refusal` test in `RestoreModel::inputs`; row
`stop_3_check_disabled_while_refused` then fails.

## Tests

Each decision equals the stand-in, so each added row asserts it and a mutation
of the stand-in makes it fail (mutations applied, run, reverted; results in the
code commit's message):

| Row (`crates/refugium-view/tests/restore_check.rs`) | Decision | Mutation that fails it |
|---|---|---|
| `stop_1_foreign_plate_refused_either_way` | STOP 1 A | a verify code 1 shown as S5-2 (`state_of`) |
| `stop_2_numbers_count_empty_values` | STOP 2 A | B: number only the non-empty card lines |
| `stop_3_refused_line_stays_typed` | STOP 3(i) A | B: `begin_check` clears the refused lines |
| `stop_3_check_disabled_while_refused` | STOP 3(ii) A | C: `inputs` ignores refusals (also fails `stop_3_refused_line_stays_typed`: the refused line's Check runs) |
