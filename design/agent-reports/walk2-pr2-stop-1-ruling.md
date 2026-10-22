# walk-2 PR 2 build: STOP 1 ruling

Ruled by an Opus decision agent (high effort), under Brian's 2026-10-21 autonomy grant.
Inputs: `design/agent-reports/walk2-pr2-stop-1.md` (head 3172273), the S1 GREEN candidate
(`refs/wip/walk2-pr2-s1-green`, 87f27a4; the same content as the worktree's uncommitted
diff), `design/PLAN_walk2_pr2.md` ("Names", "Existing tests it contradicts", S1, S7,
"Implementer protocol"), and spec §4.6.1 "No other field takes a seed" and §8.3 /
D24-E23 / D24-E33 (16).

**Spec text needed: none.** Neither failure shows the spec giving the holder a wrong
result. Test 1 is a defect in the plan's interim mapping. Test 2 is a test fixture that
assumed the old gate. So no erratum and no FOLLOWUPS line.

## Machine checks run for this ruling

All of these ran in a throwaway worktree (`/scratch/code/shibboleth/rw-stop1-probe`,
removed afterwards) at the candidate. The build worktree and the wip ref were not
touched.

- Both failures reproduced at the candidate, with the report's panics (round_screens.rs:389
  and :4772, "Seat @0's seed letter" kept "B", "Seat @1's seed letter" kept "P").
- Candidate plus both changes below: `cargo fmt --all --check` passed. `cargo clippy
  --locked -p mr-gui --all-targets -- -D warnings` passed. `cargo nextest run --locked
  --workspace --all-targets --no-fail-fast` gave **605 run, 605 passed**, 9 skipped.
- Test 2's rewrite at the RED head 96a8a0f (no GREEN) fails at round_screens.rs:373
  ("called `Option::unwrap()` on a `None` value": F-1's start row against the RED stub).
- Mutant (create-bar-no-band): Create's `Footer` in `shell.slint` given `band: "";`.
  With the rewrite, the test fails at `Not connected, Create step 4: the status bar's
  texts` (left `["Not connected", "Cold keys stay on your signers and plates"]`).
- `python3 scripts/plan-walk2-pr2-check.py check` passed 89, failed 0 at df9e05e, both
  before and after the plan addendum below was applied.
- Seen in passing and not part of this STOP: workspace clippy fails on the RED commit's
  `crates/refugium-view/tests/create_round.rs:981` (`clippy::type_complexity`, the
  `cases` array type). The S1 GREEN gate's workspace clippy will report it. Fix it there
  with a `type` alias, not an `allow`.

## 1. `round_fields_take_seed_rule`: option (b), narrowed

**Ruling.** The test stays unchanged. The controller's S1 interim leaves a seat's letter
field empty after an empty edit. The reason: §4.6.1 says every field "refuses and clears"
seed words, and the plan's mapping refills the field from the model right after the
guard clears it. That makes the plan the defect, and this is the smallest change that
keeps every guarantee the test checks.

Options not taken:
- (a) would leave a red test at five step closes, which the gates forbid.
- (c) would pull S7's page work forward.
- Skipping the letter field in the tour would loosen the test.

**Exact behaviour (S1's GREEN owns it; S7's GREEN deletes it with the field).**
- `Ctl` gains `seat_text_empty: BTreeSet<usize>`, empty at `install`.
- `set-seat-letter(i, t)` with an empty `t` inserts `i` into the set and chooses nothing.
- `set-seat-letter(i, t)` with a non-empty `t` removes `i` from the set, then calls
  `choose_seat_seed(i, <first char, upper-cased>)` as now.
- Nothing else touches the set.
- `seats(..)` fills `CrSeat.letter` with "" for a seat in the set, and otherwise from
  `seat_letter` as now.
- The model's seed is unchanged throughout.

The code, as run:

```rust
// Ctl
    /// Until S7: the seats whose letter field was last edited to "".
    seat_text_empty: std::collections::BTreeSet<usize>,
// install: seat_text_empty: std::collections::BTreeSet::new(),
// on_set_seat_letter, after the editable check:
        if let Ok(seat) = usize::try_from(seat) {
            let mut ctl = c.borrow_mut();
            if let Some(l) = text.chars().next() {
                ctl.seat_text_empty.remove(&seat);
                ctl.model.choose_seat_seed(seat, l.to_ascii_uppercase());
            } else {
                ctl.seat_text_empty.insert(seat);
            }
        }
// seats(model, empty: &BTreeSet<usize>):
                letter: (!empty.contains(&s))
                    .then(|| model.seat_letter(s))
                    .flatten()
                    .map(String::from)
                    .unwrap_or_default()
                    .into(),
// refresh: sync(&ctl.seats, seats(m, &ctl.seat_text_empty));
```

**What it still catches.** The plan's original mapping is the mutant (refill): the field
is refilled from `seat_letter` after the guard's refusal. That mutant is the candidate
itself, and it fails with `Create step 2: "Seat @0's seed letter" kept "B"`.

No witness line is needed. The test is not a step row, and the plan's witness rule only
covers mutants named in a Catches cell or in a "Build mutants" list.

## 2. `status_bar_name_only_on_node_form`: option (a), a new window per state

**Ruling.** Rewrite the test's last part so each state gets its own window. The model is
right: §8.3 / D24-E23 say Create keeps its entries through Back to start. On one window,
the second `create_steps_1_and_2` unticks Ann's B. With no kit holding B, the seat loses
its seed, so step 2's gate correctly keeps step 3 shut.

The test never checked anything across the two states on one window: each state still
starts Not connected, and Synced still comes from `start_up`. Moving the window into the
loop therefore keeps every assertion.

Options not taken:
- (b) would change a helper shared by about 20 callers.
- Skipping steps 1 and 2 when step 2's gate already passes would add a branch to shared
  helpers.

**Exact change** (`crates/mr-gui/tests/round_screens.rs`, the last part):

```rust
    // Synced and Not connected: the name only everywhere, each on a new
    // window (Create keeps its entries through Back to start).
    for name in ["Not connected", "Synced"] {
        let sc = ScriptedCore::new().synced(now());
        let app = app_with(&sc, &TestClock::default());
        if name == "Synced" {
```

The two lines `let sc = ScriptedCore::new().synced(now());` and `let app =
app_with(&sc, &TestClock::default());` that stood before the loop are deleted. The rest
of the test is unchanged.

**New Expected.** For each of "Not connected" and "Synced", on a new window, the status
bar reads exactly `[name, "Network: Signet", FOOTER_TAGLINE]` with no Retry at each of:
- the start screen;
- the Node screen;
- Restore;
- Create step 4 (reached through `create_step4`).

**What it still catches.** (create-bar-no-band): Create's `Footer` with `band: ""`. It
fails at `Not connected, Create step 4: the status bar's texts`, as run above. No
witness line is needed, for the same reason as in test 1.

**Commit.** This is its own commit, after `RED(S1): step 2's model` and before
`GREEN(S1)`: `RED(S1): status_bar_name_only_on_node_form on a window per state (STOP 1)`.
At that commit the test fails on F-1's start row (round_screens.rs:373), like the other
F-1 tests at RED. The commit message says so, and the test passes at `GREEN(S1)`.

## 3. Plan addendum (verbatim; the plan checker passes with it)

In "Names", `create_round.rs` bullet, replace

```
  c)` for the first character of `t`, upper-cased, fills `CrSeat.letter` from
  `seat_letter` and leaves `letter-refusal` empty, so the build keeps compiling until
  S7 replaces them;
```

with

```
  c)` for the first character of `t`, upper-cased, fills `CrSeat.letter` from
  `seat_letter` (but "" for a seat in `Ctl`'s new `seat_text_empty: BTreeSet<usize>`:
  an empty `t` inserts the seat and chooses nothing, a non-empty `t` removes it, then
  chooses; nothing else touches the set; STOP 1 ruling, §4.6.1 "refuses and clears")
  and leaves `letter-refusal` empty, so the build keeps compiling until S7 replaces
  them (S7's GREEN deletes `seat_text_empty` with the field);
```

In "Existing tests it contradicts", after the bullet `**S1 RED**:
create_round_behaviour.rs's create_screens_render_model …`, add:

```
- **STOP 1, `status_bar_name_only_on_node_form`** (`round_screens.rs`; its own commit
  `RED(S1): status_bar_name_only_on_node_form on a window per state (STOP 1)`, after
  `RED(S1): step 2's model` and before `GREEN(S1)`). Its last part ("Synced and Not
  connected") makes `let sc = ScriptedCore::new().synced(now());` and `let app =
  app_with(&sc, &TestClock::default());` inside the `for name in ["Not connected",
  "Synced"]` loop, one new window per state, in place of one window before the loop
  (Create keeps its entries through Back to start, so a second `create_steps_1_and_2`
  on one window unticks Ann's B and step 2's gate keeps step 3 shut); every assertion
  and its order unchanged. It fails at that commit on F-1's start row, as the other
  F-1 tests at RED, and passes at `GREEN(S1)`.
- **STOP 1, `round_fields_take_seed_rule`** (`round_screens.rs`): unchanged, and passes
  at every GREEN: the seed rule's `edited("")` leaves a seat's letter field empty (the
  `seat_text_empty` interim in "Names", `create_round.rs`); from S7 the field is gone.
```

## 4. Spec erratum

None needed. There is no D24-E33 sub-item and no FOLLOWUPS line.
