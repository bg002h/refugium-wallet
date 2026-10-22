# walk-2 PR 2 build: STOP 1 (S1 GREEN, two existing tests outside the plan's list fail)

**Where.** Branch `build/walk2-pr2`, after `RED(S1): step 2's model` (96a8a0f). The S1
GREEN candidate is written but not committed: it is the worktree's uncommitted diff
(`/scratch/code/shibboleth/rw-build-walk2-pr2`) and, as a backup, the local ref
`refs/wip/walk2-pr2-s1-green` (87f27a45, a `git stash create` commit; not pushed).

**Rule.** Plan "Implementer protocol": STOP on "an existing test outside 'Existing tests it
contradicts' that fails". Neither test below is named there, and neither is listed as
expected to pass unchanged either.

**State of the candidate.** S1's filter: 12 rows run, 12 passed. Whole suite
(`cargo nextest run --locked --workspace --all-targets --no-fail-fast`): 605 run, 603
passed, 2 failed, 9 skipped. The two failures:

## 1. `mr-gui::round_screens round_fields_take_seed_rule`

```
panicked at crates/mr-gui/tests/round_screens.rs:4772:5:
fields that take seed words:
Create step 2: "Seat @0's seed letter" kept "B"
Create step 2: "Seat @1's seed letter" kept "P"
```

Cause: the plan's S1 interim mapping ("Names", `create_round.rs`: "S1's GREEN maps
`set-seat-letter(i, t)` to `choose_seat_seed(i, c)` for the first character of `t`,
upper-cased, fills `CrSeat.letter` from `seat_letter` and leaves `letter-refusal`
empty"). The test types seed words into each field; `GuardedField`'s seed rule empties the
field and calls `edited("")`. An empty text has no first character, so nothing is chosen;
the seat keeps its seed (B, P), and the refresh writes `seat_letter` back into the field.
Before, `set_seat_letter("")` emptied the seat's letter and the field. The letter field
goes at S7 (`create-letter-refusal` and the field removed; the test's wanted-fields list
does not name it), so from S7 the test is expected to pass again.

Options seen (not chosen):
- (a) Accept it as failing at the S1 to S6 GREENs (an interim of the plan's own mapping),
  listed in each GREEN message, passing again from S7.
- (b) Controller-only interim: `CrSeat.letter` shows the text as last typed (empty after
  the guard's refusal) instead of `seat_letter`; the model's seed is unchanged. Departs
  from the plan's "fills `CrSeat.letter` from `seat_letter`".
- (c) Remove the letter field before S7.

## 2. `mr-gui::round_screens status_bar_name_only_on_node_form`

```
panicked at crates/mr-gui/tests/round_screens.rs:389:5:
assertion failed: app.global::<CreateBridge>().invoke_open_step(3)
```

Cause: the test's last part runs `create_step4(&app)` twice on one window (the loop over
"Not connected" then "Synced"). Create's entries are kept through Back to start, so the
second `create_steps_1_and_2` (F-1 applied) toggles Ann's B off (B leaves seat 0: §8.3 "a
letter no kit holds any longer"), adds a second heir row and ticks P on it, and its
`set_seat_letter(0, "B")` chooses nothing (no kit holds B). Step 2's gate then fails
("Tick the seeds Ann keeps, or remove them."), so step 3 does not open. Before, the old
gate (`step2_complete`: roles and letters only) passed with the doubled rows.

Options seen (not chosen):
- (a) Rewrite the test: its second Create run on a fresh window, or skip filling steps 1
  and 2 when step 2's gate already passes (`b.invoke_open_step(3)` first).
- (b) Make `create_steps_1_and_2` idempotent (tick a letter only when not ticked, use the
  existing heir row).

Both are test changes outside "Existing tests it contradicts"; the build does not choose
between them. Every other test of the suite passes at the candidate.
