# GUI-M1 wording: Arabic step names where spoken, and the rail's spoken reason

Branch `gui-wording` off `main` f37c73b (PR 15 merged). Implementer's report.

## Owner decision implemented

Brian, 2026-10-06 16:19Z (card): "Keep 1 and 2, say 'Step 2' wherever text is
spoken, and give the rail a spoken reason."

1. Every text a screen reader announces names a wizard step by its Arabic
   number. Purely visual design elements keep the approved mockup's Roman
   numerals: the step kicker (`STEP II OF IX`, already spoken as `Step 2 of 9`
   through `STEP_SPOKEN`) and the rail's numeral disc (`accessible-role: none`;
   the rail item is already spoken as `Step 2, People and roles, …`).
2. A rail step the rail cannot take carries, as its accessible description,
   the reason the model gives. The rail has no tooltip, so only the
   description changes. Navigation decides nothing: the reason comes from
   the new `WizardModel::visit_refusal`, which reads the same check as
   `go_to`.

## Audit of `numeral()` and spoken text

| Use | Spoken? | Before | Now |
|---|---|---|---|
| `wizard.rs:285` rail disc (`WizRailItem.numeral`) | no (`accessible-role: none`) | Roman | Roman (kept) |
| `wizard.rs:296` step kicker | no (spoken via `STEP_SPOKEN`, Arabic) | Roman | Roman (kept) |
| `wizard.rs:378` refusal's `ReturnTo` button | yes (button label) | `Back to step II, …` | `texts::back_to_step` → `Back to step 2, …` |
| `wizard.rs:456` revisit note (`REVISITING`) | yes (NoteCard label) | `You are back at step II.` | `texts::revisiting` → `step 2` |
| `machine.rs:223` resume note (`RESUMED_AT`) | yes (NoteCard label) | `Resumed at step VI, Engrave.` | `step 6` |
| `machine.rs` `EARLIER_REFUSAL` | yes | already Arabic | unchanged |
| `parts.slint` rail item label | yes | already Arabic (`"Step " + number`) | unchanged |

`Step::numeral()` (`step.rs:56-61`) is now documented as visual only.
Dashboard epoch numerals are not wizard steps and are out of scope.

## Changes

- `crates/refugium-view/src/wizard/texts.rs`
  - `:12` imports `Step`.
  - `:154-159` new `NOT_REACHED` ("Step <n>, <step>, is not reached yet:
    Continue opens each step in turn."), `ANSWER_FIRST` and `SETUP_CLOSED`
    (the latter two were inline literals in `continue_verdict`).
  - `:210-225` new `BACK_TO_STEP` and the helpers `revisiting(step)` and
    `back_to_step(step)`, which fill in the Arabic number.
  - The four new texts are listed in `COMPOSED` (`:118-121`), marked for U0
    because they are the wizard's own words. The `EARLIER_REFUSAL`,
    `RESUMED_AT` and `REVISITING` docs now record the decision.
- `crates/refugium-view/src/wizard/machine.rs`
  - `:223` `resume_note` uses `at.number()`.
  - `:305` new `named_refusal(step)`, shared by `earlier_refusal`, so a
    refusal is named with its step in one place.
  - `:323` `forward_verdict`: a refusal on a step the rail would pass, other
    than the one on screen, is now named with its step (`EARLIER_REFUSAL`).
    This is the same wording Continue uses from a later step. Without it,
    the rail at step 1 would have spoken step 2's bare refusal with no step
    named. Which moves are refused is unchanged; only the reason's wording
    changed.
  - `:389` new `pub fn visit_refusal(step) -> Option<String>`. It returns
    `None` for the current step and for any step the rail can take.
    Otherwise it returns `go_to`'s reason:
    - `Blocked(r)` gives `r`.
    - `NotReached` gives `NOT_REACHED`.
    - `Live` gives `LIVE_READ_ONLY`.
    - `Pending` gives `ANSWER_FIRST`.
    - Closed gives `SETUP_CLOSED`.
  - `:411` new private `visit_check(step)`, which holds the shared checks
    (draft only, reached, forward verdict). `can_visit` and `go_to` both use
    it now, so the rail's reason and its refusal cannot drift apart.
- `crates/refugium-view/src/wizard/step.rs:56-58`: doc only.
- `crates/mr-gui/src/wizard.rs:285-291`: the rail item carries
  `refusal: m.visit_refusal(s)`. `:378` uses `texts::back_to_step`. `:456`
  uses `texts::revisiting`.
- `crates/mr-gui/ui/wizard/parts.slint:43-45`: new `WizRailItem.refusal`.
  `:295`: the non-takeable rail item (role `text`) has
  `accessible-description: root.item.refusal`.

## Tests (written first; RED was a compile failure of the model tests, logged
in `wording-logs/red-model.log`; the first GREEN run also failed
`the_rail_refusal_is_the_models_reason` on the bare reason at step 1, which led
to the `forward_verdict` naming above)

`crates/refugium-view/tests/wizard_model.rs`:
- `resume_opens_at_the_last_step` (`:301`): its expected note is now
  `Resumed at step 6, Engrave.` This updates the assertion to the owner's
  decision. The test is not weakened.
- `has_roman` and `has_roman_finds_a_roman_step_and_not_an_arabic_one`
  (`:855`, `:861`).
- `spoken_step_texts_use_arabic_numbers` (`:868`): checks `revisiting`,
  `back_to_step` and `resume_note` for all nine steps.
- `every_refusal_and_rail_reason_speaks_arabic` (`:896`): checks every
  Continue verdict and every `visit_refusal`, over five fixture drafts at
  every step.
- `the_rail_refusal_is_the_models_reason` (`:925`):
  - the rail's reason equals `go_to`'s `Blocked` reason and Continue's words;
  - an unreached step gets `NOT_REACHED`;
  - `can_visit` agrees with `visit_refusal` on every step.
- `a_live_setups_rail_says_it_is_read_only` (`:973`).

`crates/mr-gui/tests/wizard_behaviour.rs`:
- `a_consent_is_offered_in_advanced_only` (`:142`): now presses
  `Back to step 2, People and roles`, and asserts that the Roman label is
  gone.
- `the_rail_speaks_the_models_reason_when_it_refuses_a_step` (`:213`), checked
  on the accessibility tree:
  - Takeable rail items, and the current one, have no description.
  - The item past the standing refusal has role text, and its description
    equals Continue's.
  - The unreached item's description is `NOT_REACHED`.
  - The revisit note reads `REVISITING: You are back at step 1. …`.
  - No label or description names a step with a Roman numeral
    (`names_a_roman_step`, `:275`).
- `resume_shows_its_step_and_the_closed_gate` (`:342`): `step 6`.
- `a_live_setup_is_read_only` (`:446`): the rail item's description is
  `LIVE_READ_ONLY`.

## Goldens

Three wizard shots changed at all three scales (1x, 1.5x, 2x). The only
difference is the note text, which now uses Arabic numbers:
- `wizard-step6-resumed` and `wizard-abandon-confirm`: the resume note's
  `step VI` became `step 6`.
- `wizard-step2-edit-confirm`: the resume note, plus the revisit note's
  `step II` became `step 2`.

The kicker (`STEP II OF IX`) and the rail discs are unchanged; I compared a
before/after crop. I regenerated only these with `REFUGIUM_UPDATE_GOLDENS=1
cargo nextest run --locked -E 'binary(screenshots)'`, and no other golden
changed.

## Spec wording notes

None needed. Every spoken step reference in `design/SPEC_ui_refugium_wallet.md`
§8 is already Arabic ("step 4", "step 9"). The Roman numerals appear only in
the code's mockup-derived kicker and disc, which stay as they are.
`SPEC_framework_slint.md` quotes no step numeral. The new composed texts
(`NOT_REACHED`, `ANSWER_FIRST`, `SETUP_CLOSED`, `BACK_TO_STEP`) are in
`COMPOSED` for the UI owner's U0 confirmation.

## Gate (each once; logs in `/home/claude/target/wording-logs/`)

| Gate | Result | Log |
|---|---|---|
| `cargo fmt --all --check` | pass (exit 0) | `fmt.log` |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | pass, 0 warnings | `clippy.log` |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | 184 run: 184 passed, 4 skipped (the ignored xvfb rows) | `nextest.log` |
| `bash scripts/check-unwrap-deny.sh` | pass (planted unwraps fail; clean tree passes) | `unwrap-deny.log` |
| `nix develop …# -c cargo clippy … --target x86_64-pc-windows-gnu -- -D warnings` | pass, 0 warnings | `clippy-windows.log` |
| `nix develop …#xvfb -c scripts/xvfb-tests.sh` | 4 run: 4 passed, 0 skipped | `xvfb.log` |

I deleted the Linux target before the Windows clippy run (only 2 GB of disk was
free), and deleted it again after the Windows run and after xvfb.
