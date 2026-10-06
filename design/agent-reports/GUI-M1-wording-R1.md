# GUI-M1 wording, R1: independent adversarial review

- Change: `git diff f37c73b ede8606`, bg002h/refugium-wallet, checkout `/home/claude/wt/rw`
  (detached at ede8606).
- What it does: Arabic step names wherever text is spoken, and a spoken reason on
  the rail.
- Implementer's report: `design/agent-reports/GUI-M1-wording-impl.md`.
- Owner decision (Brian, 2026-10-06): "say 'Step 2' wherever text is spoken, and give
  the rail a spoken reason". Plate-cost rules are unchanged.
- Review type: read-only. No checkout was edited. The property test and golden
  crops below ran in a throwaway copy, `/home/claude/scratch-rw-review`, which
  was deleted afterwards.

## Verdict

**0 Critical, 0 Important, 3 Minor, 3 Nit.** The change does what the owner
decided. It does not change which moves are refused. No test was weakened.
Every gate passes (see Gates). It can merge as is. The Minor findings are about
wording and can be fixed in this change or later.

## (1) Spoken text: no Roman step numerals

- **Every `Step::numeral()` call site:**
  - `crates/mr-gui/src/wizard.rs:285`: the rail disc. Its Slint element is
    `Disc`, `accessible-role: none`, in `parts.slint:213` and `:221`.
  - `wizard.rs:296`: the step kicker. Its `Text` is
    `accessible-label: WizardBridge.step-spoken` (`create.slint:142-144`),
    which is `STEP_SPOKEN`, "Step <n> of 9", Arabic.

  Both are visual only. They keep the mockup's look, and the golden crops
  confirm that the kicker and the discs are pixel-identical.
- **Every spoken text that names a step now uses Arabic:**
  - `RESUMED_AT`, through `resume_note` (`machine.rs:221-224`);
  - `REVISITING`, through `texts::revisiting`;
  - the `ReturnTo` button, through `texts::back_to_step`, which serves both as
    the button's label and its accessible label;
  - `EARLIER_REFUSAL` (already Arabic);
  - `NOT_REACHED` (new);
  - the rail label `"Step " + number` (`parts.slint:262`).
- **Other sources:** a grep of `crates/` for `step <Roman>` outside tests finds
  nothing. Fixture refusal and gate texts name steps in Arabic: `GATE_STEP7`
  reads "Step 7 opens when step 6 …".
- **Spec:**
  - `SPEC_ui_refugium_wallet.md` §8 quotes only Arabic step references.
  - `SPEC_framework_slint.md` quotes no step numeral.
  - The new behaviour test walks the whole accessibility tree. It checks every
    label and description for "step" followed by a Roman numeral.

## (2) visit_refusal and visit_check against go_to and can_visit

By reading the code:

- `go_to` is `idle()?`, then `current → Ok`, then `visit_check`.
- `visit_check` is `draft_only()?`, which starts with `idle()?`, then
  `NotReached`, then `forward_verdict`.

So for any step other than the current one, `go_to`'s error is exactly
`visit_check`'s error. `visit_refusal` maps every variant `visit_check` can
produce (`Closed`, `Pending`, `Live`, `NotReached`, `Blocked`). The `_` arm is
reached only by `Closed`. `can_visit` is `step != current && visit_check.is_ok()`.

I also checked this exhaustively, in a scratch copy, with a throwaway test.

**Drafts:**
- the six wizard fixtures;
- 512 synthetic drafts:
  - a refusal on every subset of the nine steps, some steps with two
    refusals;
  - action gates and entry gates on varying steps.

**States:** for each draft, every step as the resume point (`reached` set to
it), and from there:
- the base state;
- every revisit of an earlier step;
- the revisit plus `request_edit` (pending or applied);
- `request_abandon` (pending);
- confirmed abandon (closed);
- proceeding as far as Continue allows, which includes going live and
  finishing.

**Checks:** 502,686 (state, step) pairs, all passing:
- For the current step, `visit_refusal` is `None` and `can_visit` is false.
- Otherwise, `go_to` on a clone returns `Ok` exactly when `visit_refusal` is
  `None` and `can_visit` is true.
- On `Ok`, the clone moved. On `Err(e)`, `visit_refusal` is the mapped text
  of `e`, and the clone did not move.

Navigation decides no rules: the reason is always `go_to`'s own answer.

## (3) forward_verdict wording change

- **Behaviour is unchanged.** `named_refusal(s)` is `Some` exactly when
  `s.refusals` is non-empty, and in that case `pass_verdict(s)` is already
  `Closed`. The substitution therefore swaps one closed verdict for another and
  never changes which one is open. `find` keeps its order.
- **Empirically:**
  - Over the same 502,686 pairs, the old `forward_verdict` (re-created in
    scratch) and the new one agree on `is_open()` every time.
  - The text differs in 25,086 pairs. In 12,489 of those, the old text was
    `SEVERAL_REFUSALS`.
- **Spec-quoted text:** none changed. `EARLIER_REFUSAL`, `NOT_REACHED`,
  `ANSWER_FIRST`, `SETUP_CLOSED` and `BACK_TO_STEP` are composed texts, listed
  in `COMPOSED` for the U0 sign-off. `ANSWER_FIRST` and `SETUP_CLOSED` are
  byte-identical to the literals they replace.

## (4) Tests and goldens

**The three updated assertions still assert the same thing, in the new form:**

| Test | Before | Now |
|---|---|---|
| `resume_opens_at_the_last_step` | `"Resumed at step VI, Engrave."` | `"… step 6 …"` |
| `a_consent_is_offered_in_advanced_only` | presses `Back to step II, …` | presses `Back to step 2, …`; also asserts the Roman label is absent (stronger) |
| `resume_shows_its_step_and_the_closed_gate` | `step VI` | `step 6`; also asserts the Roman text is absent |

No other assertion was removed or loosened. The new tests add coverage.

**Goldens:** 9 files changed, 3 shots × 3 scales. Every other golden is
untouched. Pixel diffs against the old goldens:

- `wizard-step6-resumed` and `wizard-abandon-confirm`: the bounding box is the
  resume note's tail only (1x `(493,138)-(567,151)` and `(493,288)-(567,301)`).
- `wizard-step2-edit-confirm`: the box spans the resume note and the revisit
  note. A diff mask of the crop shows changed pixels only in those two note
  lines.
- The kicker, the discs and the layout are unchanged.

## Findings

### Minor 1. Continue and the rail's next step can speak different reasons for the same refused move

- **Where:** `crates/refugium-view/src/wizard/machine.rs:324-339`
  (`forward_verdict`) and `:256-266` (`continue_verdict`).
- **Scenario:** the user is on step k, k's own refusal or gate is closed, and
  a refusal also stands on an earlier step j.
  - `continue_verdict` checks `pass_verdict(current)` first, so it gives k's
    reason.
  - `forward_verdict` checks `earlier_refusal(current)` first, so the rail item
    for k+1 speaks j's reason.
  - Example: `override_draft` resumed at step 5, then revisiting step 4.
    Continue says "Coldcard 2 refused the draft registration of member (0, 0).",
    while rail item 5 says "Step 2, People and roles, has a refusal standing:
    seed E has 12 words …".
  - Across the scratch run, 6,949 (state, next-step) pairs differ this way.
- **Impact:** both reasons are true, and the move is refused either way. But
  the implementer's report and the docs of `visit_refusal` and
  `EARLIER_REFUSAL` say the rail's reason is "the same reason Continue shows".
  `the_rail_refusal_is_the_models_reason` checks this only in a state where
  the two coincide. The ordering is older than this change, but the change is
  what makes it audible.
- **Fix:** in `forward_verdict`, check `pass_verdict(self.current)` before
  `earlier_refusal(self.current)`, the same order as `continue_verdict`; the
  set of refused moves stays identical. Alternatively, make the doc claim
  conditional. Add a test row: refusals on the current step and an earlier
  step, then assert that `visit_refusal(next)` equals Continue's reason.

### Minor 2. A step with several refusals is spoken as "has a refusal standing" with only the first one

- **Where:** `machine.rs:305-317` (`named_refusal`), now also used by the rail
  through `forward_verdict:333-336`.
- **Scenario:** `refusals_draft()` at step 1. Step 2 holds 3 refusals, and
  rail item 3 says "Step 2, People and roles, has a refusal standing: heir
  dana's kit …". Two other refusals go unmentioned.
- **Before:** "3 refusals above stand: …", which was wrong in its own way:
  "above" refers to a screen the user is not on.
- **Impact:** Continue's `EARLIER_REFUSAL` already does this from a later step,
  so this is consistent, but it understates what blocks the move.
- **Fix:** when `refusals.len() > 1`, add the count, for example "Step 2,
  People and roles, has 3 refusals standing, the first: …". Put it in
  `COMPOSED` for U0. Optional.

### Minor 3. The rail speaks "Answer the confirmation above first." where "above" can be wrong

- **Where:** `machine.rs:404` (`WizardError::Pending => texts::ANSWER_FIRST`)
  and `texts.rs:157`.
- **Scenario:** a change or abandon confirmation is pending. Every
  non-current rail item now has the description "Answer the confirmation
  above first.".
  - The confirmation is an `AmberCard` in the content column
    (`create.slint:205`). It is beside the rail, and at narrow widths the rail
    stacks *above* the content (`create.slint:7`; framework spec, line
    1329), so "above" points the wrong way.
  - For Continue, which sits below the card, "above" was right.
- **Fix:** a rail-specific text without the direction, for example "Answer the
  confirmation first.", or remove "above" from `ANSWER_FIRST`. Either way, list
  it in `COMPOSED`.

### Nit 1. The not-reached description repeats the label

- **Where:** `texts.rs:154-155`, `parts.slint:293-295`.
- The label is already "Step 4, Check and mint, not reached yet". The
  description repeats "Step 4, Check and mint, is not reached yet: Continue
  opens each step in turn.", so a screen reader says the step's name and state
  twice.
- **Fix:** drop the prefix from `NOT_REACHED` and keep "Continue opens each
  step in turn.". Optional; this is a U0 wording call.

### Nit 2. A live setup speaks `LIVE_READ_ONLY` on all eight non-current rail items

- **Where:** `machine.rs:403`.
- The note on the page already says it. This is correct but repetitive for a
  screen-reader user moving through the rail. Optional: give the rail a short
  form, such as "Read-only: this setup is live."

### Nit 3. Spec D12 and the visual Roman numerals disagree

- **Where:** `design/SPEC_ui_refugium_wallet.md:263`. D12 says "Wizard steps
  are numbered in Arabic numerals (1 to 9 since draft 5), so they never read as
  epochs." The kicker (`STEP II OF IX`) and the disc are Roman by the owner's
  question-7 default, kept by today's decision.
- The implementer's report says "Spec wording notes: None needed". Strictly,
  D12 now needs a note that the kicker and disc are a visual exception and
  everything spoken is Arabic. Sighted users also now see "step 2" in the notes
  next to "STEP II OF IX" in the kicker. That follows from the owner's
  decision, not from a defect.
- **Fix:** add a one-line spec note or FOLLOWUPS entry at the next spec PR.

## (5) Regressions elsewhere

None found:
- The dashboard's epoch numerals are untouched.
- `back()` keeps the same semantics: it goes through `go_to`, whose order is
  unchanged (`idle`, then current, then `visit_check`).
- `can_visit`'s truth table is unchanged: same checks, same order.
- `step_state` is untouched.
- The new `WizRailItem.refusal` field is filled at the only construction site
  (`wizard.rs:283-292`).
- The tab branch of `RailStep` (visitable or current) sets no description, so
  takeable and current items stay silent, as the behaviour test asserts.

## Gates (each run once, logged to `/home/claude/reviews/logs-wording-R1/`, then grepped)

| Gate | Result | Log |
|---|---|---|
| `cargo fmt --all --check` | exit 0, no output | `fmt.log` |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | exit 0, 0 warnings or errors | `clippy.log` |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | exit 0: 184 run, 184 passed, 4 skipped (the ignored xvfb rows) | `nextest.log` |
| `bash scripts/check-unwrap-deny.sh` | exit 0: both planted unwraps fail clippy, and the clean tree passes | `unwrap.log` |
| `nix … develop path:/home/claude/wt/rw# -c cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings` | exit 0, 0 warnings or errors | `clippy-win.log` |

- Order: run sequentially by `logs-wording-R1/gates.sh`.
- `CARGO_TARGET_DIR=/home/claude/target/rw`: deleted before the Windows run
  and again after it.
- The scratch copy and its target (`/home/claude/target/rw-scratch`) are
  deleted.
- No `--release` was used.
