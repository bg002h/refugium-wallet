r1: 0C/0I/1M/0N

# walk-2 PR 2 whole-diff adversarial review r1

PR #53, `git diff df9e05e...0f2711e` (code head 03fd67d, FOLLOWUPS close 987128a). Reviewer:
Opus, medium effort, read-only apart from one scratch probe test that was never committed
and has been removed. The gate is settled (builder's run plus CI run 39869008934), so it was
not re-run. The probe ran `cargo nextest` for `refugium-view` alone, with a target directory
off `/tmp` that has been removed.

## The one question

Does the build do what D24-E18, E19, E21 to E24, E25's first-word part and E33 (with their
folds) and the plan with the STOP 1 to 4 addenda say, with no wrong result for the holder,
and can each test fail on the wrong code it names? **Yes.** No Critical or Important finding.

## What was checked, and how

- **Step 2's gate** (`CreateModel::step2_gate`). Checked against §8.3 "Step 2's gate" item by
  item. The first-of order is no row, role, no Creator, second Creator, seeds, seat, letter,
  heir. Letters are checked by row, then letter (`BTreeSet` order). The heir row is the
  first Heir row in order. `row_notices` puts the role and second-Creator texts under the
  card, and the seeds, letter and heir texts under the ticks. Both exempt texts are left out.
- **Seat pickers** (`seat_choices`, `choose_seat_seed`).
  - A pill is offered for each ticked letter only.
  - In Guided, a letter another seat chose is disabled, and its reason names the first such
    seat in seat order. Advanced disables nothing.
  - Pressing a seat's chosen pill again returns true and makes no change (E33 (16)).
  - A changed letter clears only that seat's key field.
  - Bridge: `choose-seed(root.index, c.letter)` passes the seat's repeater index, which is the
    model's seat index (one `CreateBridge.seats` list feeds both step 2 and step 3).
    `edit-key(i, …)` uses the same index. No path binds a seat to another seat's letter or key.
- **A seat's seed when its letter is no longer held.** `letter_loss` runs on all three
  triggers the spec names: the last untick (`toggle_kit_letter`), a row removed
  (`remove_participant`), and a row given the Executor role (`set_role`, which first clears
  the row's letters). Each affected seat goes to `None` and its key field is cleared.
  `step2_letter_loss` covers all three and the "still held by another kit" case. An Executor
  row refuses ticks.
- **Executor and heir rules.**
  - An heir keeps a mode whose row is no longer an Executor: no pill is chosen, no mode line
    shows, the request sends `executor:`, and mr refuses as E33 (8) says (tested).
  - The mode pills now carry row titles, not tokens.
  - `heir_any_time_seats`: Owner on `owner-heir` (limit 1); 2 of the Key seats on `2of3-heir`;
    3 on `3of5-2heirs`. `-tr` forms map to their `wsh` form. Heir and Heir 1/2 seats are
    never counted.
- **Two Creators.** The gate blocks step 3 before any call, so the duplicate `creator` token
  never reaches mr.
- **Step 3's path parse** (`seats::seat_path`). Checked against mr's builder at
  mnemonic-refugium `crates/mr-cli/src/create.rs:1196-1207`.
  - mr prints exactly one `typed @{j} at <path>` per seat, joined by ", ", then a ";". Paths
    are `m/270028'/1'/<j>'`, with no ", " or ";" inside them.
  - At most 7 seats, so `@1` can never be read as a prefix of `@1x`.
  - The parse reads `PathLine::Paths` only, from the model's raw line (not the display copy).
  - A stale or other result gives no Path line (tested in `step3_seat_path_parse`).
- **The other-cards tick.**
  - `run.rs` sends `no_other_cards_on_these_paths = true` in every request.
  - Mint, and every consent tick (`begin_consent`), go through `mint_gate`, which refuses
    while the tick is unticked. So a card is minted only on the holder's attestation; the
    path call mints nothing (§8.3, MD-5).
  - The tick is no change after Minted, as the spec says. A Mint already begun keeps the
    answer given when it was pressed (tested).
  - **Not wrong for the holder** in any case found.
- **First-word ticks.**
  - `changed()` drops a tick whose letter fills no seat. A letter that comes back starts
    unticked. Every seat-changing path (seed choice, letter loss, a step 1 resize) calls
    `changed()`.
  - `set_first_word_tick` ignores letters that fill no seat.
  - `mint_gate`'s order is: job, other cards, first words, records or node (spec "Gating this
    round").
  - The ticks are not inputs; a Mint does not disable them (R-7).
  - Tests: `first_word_checks_rule` and `mint_gate_order` fail on a tick that survives a
    letter leaving and on a Mint without the ticks. The builder's S8 mutant (Mint without
    the tick's wait) was caught.
- **Δ to ∆.**
  - `for_mono` is applied only in `round_fields::panel_view`, to the displayed lines and to
    the Copy all text.
  - Save writes `CreateModel::save_text` (the model's own lines, unchanged).
  - No request field, path parse or saved text goes through it.
  - mr's Δ appears only in descriptive text (`create.rs:3580` "Δ = … blocks"), never in a
    command the holder would paste back.
- **The action bar.**
  - It is outside `RoundPage` and after the page in the tree, so Tab visits the page's
    controls, then Back, then the right buttons left to right. It is window-wide in the
    narrow layout.
  - Its reason sits beside the buttons, or stacks above them when the room is under 160 px.
    A disabled button also speaks the reason as its description.
  - Step 3 never needs a reason, since step 4 opens with step 3. Step 4 once Minted shows
    Mint as the secondary button with Mint's reason.
  - The in-page Continue and Mint buttons are gone. No new focus trap is visible, so the
    W-38 class is not made worse by anything this diff adds.
- **Rail statuses.** These match P-19. Step 4 needs attention from a cleared Minted card
  (`mint_cleared`) until the next Minted.
- **The cleared-keys notice.** It is cleared by `open_step(3)` only. A step 1 change that
  clears no text leaves it alone (E33 (10)).
- **Advice lens.** I followed each new text: the gate texts, the seat reasons, the
  cleared-keys texts, "Mint waits for …", the first-word labels, the key-record text, the
  "Other Refugium cards" text, and the heir mode lines. Each leads to an action the screen
  offers. None prints a command. The one defect found is M-1.

## Critical

None.

## Important

None.

## Minor

- M-1 [build; the spec does not decide this case] The cleared-keys notice can name no seat.
  - **What happens.** `cleared_notice` drops seat indices that are at or past the current
    preset's seat count, so a shrinking preset change that clears no text leaves "A change
    cleared the key record of  at step 3: paste each again there." (an empty list).
  - **Probe, run.** On 2of3-heir, records at seats 2 and 3 only. Add a participant: the
    notice names "Key 3 of 3, Heir". Then pick owner-heir at step 1: the notice prints with
    the empty list.
  - **Why Minor.** It fails closed: every field is empty, Mint waits and no command is
    printed. It needs (1) records only on seats past the new preset's count, (2) a step 2
    change that clears them, and (3) a later step 1 shrink.
  - **Fix.** Drop the notice when no named seat is left (`None` when `names` is empty), or
    have the spec decide the case.

## Nit

None.

## Design concern (ungraded)

- A preset change keeps each seat's seed letter by seat index, so a letter can now fill a
  seat with a different name and role. For example, on a change from `2of3-heir` to
  `3of5-2heirs`, the heir's letter at the old Heir seat (@3) becomes "Key 4 of 5". The
  glance card shows it. This behaviour predates this PR, and the spec does not decide it.
