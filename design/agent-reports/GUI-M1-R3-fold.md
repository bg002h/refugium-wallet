# GUI-M1 R3 fold: R3-I1 (a standing refusal bypassed through the step rail)

**Branch:** `gui-fold3`, from `785ca42`. **Review:** `GUI-M1-R3.md`, finding R3-I1.
**Folded:** R3-I1, with the reviewer's preferred option plus defence in depth.
**Not folded:** R3-M1 (see the end). The other R3 Minors and Nits are out of scope for this fold.

## What was wrong

The rail's reach (`furthest`) was taken from A9's answer only after a change (`apply`).

- A consent kept the old reach.
- A withdrawal kept it too.
- So did the step-entered answer.

Because of this, a consent withdrawn on a revisited step left the rail open past the refusal that stood again. Continue on the later step then went on, so Mint could open over a plan mr refuses.

## What changed

### A consent and a withdrawal are changes, answered by `SafetyModel::change`

- `crates/refugium-view/src/wizard/view.rs:261`: `Edit` gains `Consent(usize)` and `Withdraw(usize)`.
- `view.rs:292-296`: the separate `SafetyModel::consent` and `SafetyModel::withdraw` methods are removed. The trait is now `entered` + `change`. Its docs say the answered draft's `reached` is the reach the rail opens.
- `crates/refugium-view/src/wizard/machine.rs:417` (`ask`): one path asks A9 for an edit and takes its answer.
  - With no consequence, the answer applies at once.
  - With a consequence, it waits in `Pending::Edit` for the user to confirm, as before.
  - `make_change` (`:406`) keeps its "revisited steps only" check and then calls `ask`.
- `resolve` (`:537`, the consent branch) now calls `ask(Edit::Consent(i))`, and `withdraw` (`:557`) calls `ask(Edit::Withdraw(i))`.
  - The reach after a consent or withdrawal is therefore A9's, exactly as after any other change.
  - After engraving, a consent or withdrawal on a revisited step shows its plate cost, with "Keep everything" to undo it, through the existing dialog.
- `machine.rs:446` (`take_reach`): the one place the reach is read from A9's draft. It is used by `apply` and by `proceed`.
- `machine.rs:323-340` (`proceed`): when `entered` answers a draft, the reach is taken from that answer (R3-I1's third path).

### Defence in depth: forward navigation never passes a standing refusal

The navigation decides no rule here. It reads only the refusals and verdicts A9 last answered.

- `machine.rs:262` (`pass_verdict`) is the old Continue check for one step: its refusals, its own action gate, then the next step's entry gate.
- `machine.rs:285` (`earlier_refusal`) finds a refusal still standing on any step before a given one.
- `machine.rs:247` (`continue_verdict`): the current step's verdict, then `earlier_refusal`.
  - The messages for the current step are unchanged.
  - A refusal on an earlier step now also closes Continue. The reason names that step and quotes the refusal.
- `machine.rs:305` (`forward_verdict`), used by `can_visit` (`:359`) and `go_to` (`:369`):
  - A forward rail move must be able to pass every step from the current one up to its target, and no earlier refusal may stand.
  - `go_to` returns `WizardError::Blocked(reason)`, and `can_visit` is false, so the rail item is not clickable.
  - Back is unaffected.
- `crates/refugium-view/src/wizard/texts.rs:134` adds `EARLIER_REFUSAL`, "Step <n>, <step>, has a refusal standing: <refusal>". It is a composed text, listed in `COMPOSED` for the UI owner (U0).

### Stand-in A9

`crates/refugium-view/src/fixtures/wizard.rs:896`:

- `StandInA9::change` handles `Consent` and `Withdraw` using the same moves as before (`consent`/`withdraw` helpers at `:938`/`:954`). Like every stand-in edit, it answers `reached = step` and the sample plate consequence.
- `entered` answers `reached = max(reached, step)` with its live draft.

## Tests (TDD: written first, seen failing, then fixed)

### refugium-view, `crates/refugium-view/tests/wizard_model.rs`

Five tests were added. Before the fix, all five failed (`fold3-logs/red-model.log`: 28 run, 5 failed).

- `withdrawing_a_consent_on_a_revisited_step_closes_the_rail_past_it` (`:503`): the R3 repro, inverted.
  - Steps: consent, step 3, back to step 2, withdraw.
  - Checks: the reach is step 2 and step 3 is Locked. `can_visit(3)` is false, `go_to(3)` and `go_to(4)` fail, and `proceed` is Blocked.
- `a_withdrawal_after_engraving_shows_its_plate_cost` (`:545`):
  - The withdrawal waits in `Pending::Edit` with A9's `plates_to_destroy` (both card copies).
  - The changed draft shows the refusal standing.
  - "Keep everything" keeps the consent and the reach.
  - Confirming closes the rail past step 2 and takes A9's plate marks.
- `a_consent_on_a_revisited_step_after_engraving_shows_its_cost` (`:580`).
- `the_rail_and_continue_never_pass_a_standing_refusal` (`:597`): the defence in depth.
  - The draft is resumed at step 3 with step 2's refusal standing.
  - Continue is closed with a reason that quotes the refusal.
  - From step 1 the rail reaches step 2 but not step 3, and `go_to(3)` is `Blocked(reason)`.
- `the_reach_after_entering_a_step_is_a9s` (`:644`): an A9 whose `entered` answers a lower reach. The rail follows it.

Existing test doubles were adapted to the trait change. No assertion was changed, weakened or removed.

- `ScriptedA9`: its former `consent` body now answers `Edit::Consent` in `change` with no consequence, and `Edit::Withdraw` likewise. The "consent can expose another refusal" test runs unchanged.

### mr-gui, `crates/mr-gui/tests/wizard_behaviour.rs:185`

`the_rail_never_passes_a_withdrawn_consents_refusal`, on the testing backend:

1. Consent at step 2 in Advanced, then Continue to step 3.
2. Rail to step 2, then Withdraw: Continue is disabled.
3. Click step 3 on the rail: the wizard stays on step 2, and the item reads "not reached yet".
4. `invoke_go_to(3)` on the bridge directly also stays on step 2, and so does Continue.

Against the pre-fix model this test failed at the rail click (`fold3-logs/red-gui-old.log`, line 201 assertion).

No golden screenshot changed: the screenshot tests passed without regeneration.

## Gate (each run once, logs in `/home/claude/target/fold3-logs/`)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | rc 0, no warnings |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | **168 run, 168 passed, 4 skipped** (the ignored Xvfb tests; R3's baseline was 162 + the 6 new tests) |
| `bash scripts/check-unwrap-deny.sh` | rc 0: static checks pass; both planted unwraps fail clippy; the unplanted tree passes |
| `nix develop .# -c cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings` | rc 0, no warnings (the only warning is Nix's "Git tree is dirty") |

After the nextest run, a test helper's doc comment was reworded. `fmt --check` was re-run on it and gave rc 0. The Windows clippy and unwrap-deny runs postdate that edit. The first Windows clippy attempt filled the disk (the Linux `target/` held 17 GB). I deleted that `target/` after the Linux gates passed, then re-ran this check once, cleanly.

## R3-M1: not folded

Making a step-8 registration live at once needs an event that does not exist yet. There is no registration action in the wizard (A3b is deferred), so there is nothing for a `refresh`/registration hook to answer to.

Adding one now would mean three new things:

- a stand-in "register" control;
- a new `SafetyModel` entry point;
- a change to the stand-in's "live on entering step 9" sample, together with its screen tests.

That is more than a small, clean fold. It is left for A3b/A9 as R3-M1 describes.

The trait shape has moved a step in the right direction: every A9 answer now arrives through `change` or `entered`, and both feed the reach and `live` from A9's draft. A registration hook would be one more answer of the same kind.
