# GUI D23-6 STOPs 1 and 2: decisions

Decided by the coordinator's decision agent (Opus), acting for the coordinator
under the autonomy Brian granted through lane D23's final merge, not for Brian.
Inputs: `gui-d23-6-stop-1.md`, `gui-d23-6-stop-2.md`, the build report
`gui-d23-6-build.md`, plan lane D23 (phase D23-6, "Implementer protocol (D23)",
"D23 rulings"), UI spec draft 24 §12.1 step 5's table, §12.2 and MD23-10, with
errata D24-E1 to D24-E4 (none touches §12.2), and FOLLOWUPS
`gui-d23-2-provisional-stops` to `gui-d23-4-provisional-stops` (no decision here
contradicts one of those). The PROVISIONAL decision has a line in FOLLOWUPS
`gui-d23-6-provisional-stops` (status `owed-to-brian`).

No STOP is PARKED: neither option chosen hands out an address mr and Core did
not both derive, and neither changes what mr is given.

| STOP | Class | Decision | Build |
|---|---|---|---|
| 1 Address ready after "Checked, not every seat tied" | BOUND (§12.2 item 4 and Address ready); the spec's note filed for the spec thread | A: mr's refusal state on the real call; the repeat on Address ready as written | the stand-in; one assertion added (a surviving mutant) |
| 2 Receive's earlier address after a new Watching | PROVISIONAL | A: an address is shown only when its Receive read was made after the latest run reached Watching | the stand-in; its row kills the mutant |

## STOP 1: Address ready after "Checked, not every seat tied"

**Class: BOUND.** Two §12.2 rules decide it, each applied as written:

- Receive item 4: "code 1 or 2, §4.1.1's states and no address."
- Address ready: "After a step 5 state of "Checked, not every seat tied", the
  amber block also repeats verify's last line."

At mr 922027fe `api::address` refuses a seat that verify calls only filled
(code 1, "mr: seat @0: filled by plate 1, but nothing on this card ties this
key to this wallet: …"), so after S5-2 item 4 applies and Address ready is not
reached; the repeat rule stays the model's for Address ready if it is ever
reached after S5-2. Checked here: mr's hand-out refusal is a rule of mr's own
spec (§5c; `crates/mr-cli/tests/jf6_items.rs` at 922027fe pins "filled by plate
2, but nothing on this card ties" with code 1 for `member`), and the GUI takes
mk1 plates only (§4.1.1 `verify_set`: "the card, mk1 plates and seat checks"),
so every untied seat the GUI can meet is a plate seat that mr refuses. The
row's case (a) runs the real mr and passes. It fails closed: no address, and
mr's own line names the seat check to give.

**Decision.** Option A, as built: `receive_not_tied_repeats_line` case (a)
pins the refusal on the real mr after a real S5-2 Check; case (b) pins the
repeat on a constructed code-0 outcome after the same Check; case (c) no repeat
after S5-1.

**Added assertion.** A mutant that also repeats verify's last line beside mr's
refusal (item 4's state) survived every row. Item 4 gives "§4.1.1's states",
whose panel is shown unchanged (§4.1.1: "Nothing in the panel is reworded,
merged or dropped"); the repeat belongs to Address ready alone. Case (a) now
asserts the amber block is empty with the refusal.

**Why not B or C.** B deletes spec text, which a build decision cannot do; C
leaves a failing row. MD23-10 (a)'s "repeat the line beside Receive" is not met
for a holder at 922027fe, who sees mr's refusal instead: filed for the spec
thread as FOLLOWUPS `gui-d23-6-stop-1-spec-text` (the note the STOP proposes),
spec text only.

**Alternative.** None within the spec. If mr later hands out an address for a
filled seat, case (a) fails and case (b)'s path becomes the real one.

## STOP 2: Receive's earlier address after a new run reaches Watching

**Class: PROVISIONAL.** §12.2 does not say whether an address that left the
screen comes back. "It shows an address only while Balance shows amounts"
gives a necessary condition, not a sufficient one. "The address stays on screen
until the next Receive read" describes an address while it is on screen (its
row, `receive_same_until_payment`, catches draft 23's re-read by itself); while
Balance showed no amounts the address was already off screen ("Balance's text
in its place"), so the sentence does not say it returns. A literal joint
reading gives B, but neither sentence is written for this moment.

**Nearest wording.** §12.2 "Reads": "No amount read before the latest run
reached Watching is ever shown: a read counts only when it was made after it
(an import or rescan that ended moments before may have found more than an
earlier read saw)." The reason given applies word for word to item 2's
`getreceivedbyaddress` 0, which is what makes an address "unused"; and a
Receive read runs "under the same conditions as Balance's read".

**Decision.** Option A, as built: an address is shown only when its Receive
read was made after the latest run reached Watching (the read's watch stamp,
run, node results epoch and inputs' generation, equals the current one);
otherwise Receive shows no address until opening Receive or its Refresh reads.
Row `stop_2_address_not_kept_across_runs` (E12, and E25 then E13); removing
the stamp filter in `BalanceModel::receive` makes it fail (run here).

**Why.** Correct and fail-closed first: B can hand out as unused an address
whose "unused" was read before an import or rescan found more, or on another
node (E25), so its payment may already exist; A never does. Holder work: none
extra, since opening Receive always reads (the screen is empty only while that
read runs) and the earlier address, still unused, comes back at that read. A
also matches the spec's own rule for amounts.

**Alternative.** B: the earlier address comes back once Balance shows amounts
again, until the next Receive read. Switch: drop the
`.filter(|r| Some(r.stamp) == stamp)` on `self.recv` in
`refugium_view::balance::BalanceModel::receive`; row
`stop_2_address_not_kept_across_runs` then expects Address ready with the
earlier address before the new read.
