# GUI-M1 — create wizard implementation report (implementer subagent)

Branch `gui-wizard` in worktree `/home/claude/wt/wizard`, from `205bf2d` (the shell).
Scope: plan U3 (UI §8, steps 1 to 9), on stand-in data (Brian's choice): the real A9
model needs the mr library API (M0), not built yet. Not pushed.

## What was built

- **refugium-view `wizard`** (no Slint):
  - `step.rs`: the nine steps (titles verbatim from UI §8's table), the
    Guided/Advanced/Manual switch, mr's three presets (`-tr` names).
  - `view.rs`: the typed model A9 and the library will fill (`DraftView`, `StepView`,
    `Section`/`Line` with tone and text tag, `Refusal` with source and way out:
    no override / consent flag / return to step, `Verdict`, `PresetView`,
    `PlateMark`, `AbandonItem`); each field names the plan id that will supply it.
  - `machine.rs`: the navigation state machine, citing the spec lines it implements:
    Continue gated by the next step's §8.1 entry verdict and by every standing
    refusal, with the reason in text; consents only in Advanced (A9a), never where mr
    has no override (§10.2); a ReturnTo refusal goes back (§8 step 4); every reached
    step revisitable in a draft; a change of a passed step applies at once before any
    plate, or after one waits for confirmation of `plates_to_destroy` (§8.2); live from
    leaving step 8, then read-only; resume at the last step; abandon for drafts only,
    with the abandon list; preset and `-tr` only at step 1 before it is passed.
  - `store.rs`: UI §10.3's next-start plate guidance over A2's (fixture) store.
  - `texts.rs`: 19 verbatim spec texts (checked against the spec by a test) and the
    wizard's own composed words, listed apart for U0.
- **refugium-view `fixtures::wizard`**: four drafts — clean `owner-heir` (walks 1 to 9),
  `2of3-heir` with three refusals at once on step 2 (none overridable), `3of5-2heirs`
  with mr's 12-word refusal cleared by `--accept-12-word E` in Advanced plus a step-4
  device refusal back to step 2, and an `owner-heir` draft resumed at step 6 with a
  plate started and not marked "engraving completed" and step 7's gate closed; two
  stores (one unfinished plate / none). mr's texts copied from mnemonic-refugium
  `a63892c` (mr-cli presets and privacy note; mr-codec refusals).
- **mr-gui**: `ui/wizard/parts.slint` (WizButton with a focusable disabled state and
  its reason as description, ModeTab, RailStep, PresetCard as radio button, LineRow,
  SectionCard, AmberCard, NoteCard, SecretPlaceholder), `ui/wizard/create.slint`
  (WizardBridge; header with Leave/Abandon and the switch; guidance and resume
  notes; step rail stacked above the content when narrow; per-step body), and
  `src/wizard.rs` (controller, push of the model, `load`/`with_model` for tests and
  shots, 16 screenshot states). Steps needing minting, sittings, engraving, signers or
  kit sheets render the spec's texts from fixtures under a "STAND-IN" note naming the
  plan id; the hot-seed field is a marked placeholder, never a text input.

## File map

- `crates/refugium-view/src/wizard/{mod,step,view,machine,store,texts}.rs`
- `crates/refugium-view/src/fixtures/wizard.rs`
- `crates/refugium-view/tests/{wizard_model,wizard_texts}.rs`
- `crates/mr-gui/src/wizard.rs`, `crates/mr-gui/ui/wizard/{create,parts}.slint`
- `crates/mr-gui/tests/{wizard_behaviour,wizard_accessibility,wizard_keyboard,wizard_contrast}.rs`
- `crates/mr-gui/tests/goldens/wizard-*@1x.png` (17: the shell's
  `wizard-create-mainnet` regenerated, 16 new)

## Shared-file edits (all minimal, additive)

1. `crates/mr-gui/src/screenshot.rs`, `render_all`: `for shot in SHOTS` →
   `for shot in SHOTS.iter().chain(crate::wizard::SHOTS)`. The dashboard work may
   touch the same line.
2. `crates/mr-gui/tests/behaviour.rs`, `new_setup_opens_the_wizard_and_cancel_returns`:
   the label "Cancel" → "Leave for now" (leaving keeps the draft, UI §8.2 Resume;
   "Cancel" read as discarding).
3. `crates/refugium-view/src/fixtures.rs`: appended `pub mod wizard;`.

Not touched: shell.slint, app.slint (the wizard's structs reach Rust without being
re-exported), bridge.slint, widgets.slint, theme.slint, route.rs, Cargo.toml,
Cargo.lock. No dependency added. No other screen's golden moved (the golden test
compares them byte-for-byte and passes).

## Commands (final, captured once to `/home/claude/target/wizard-logs/final.log`)

`CARGO_TARGET_DIR=/home/claude/target/wizard`.

| Command | Result |
|---|---|
| `cargo +1.92.0 fmt --check` | exit 0 |
| `cargo +1.92.0 clippy --locked --all-targets -- -D warnings` | exit 0 |
| `cargo +1.92.0 nextest run --locked --no-fail-fast --workspace` | 95 run, 95 passed, 0 skipped |
| `scripts/codec-check.sh` | exit 0 (one copy each; ms-codec exception) |
| `scripts/check-unwrap-deny.sh` | exit 0 after `git add` (the script copies `git ls-files`; run before staging it failed only because the new modules were untracked) |
| `scripts/xvfb-smoke.sh` (femtovg, `--software-render`), G-8 libraries from `/tmp/claude-0/debs` | both "first frame, crash, message window: ok" |

New tests: refugium-view 20 (17 state machine, 3 texts); mr-gui 18 (13 behaviour,
1 accessibility over all 16 wizard states, 3 keyboard, 1 contrast).

## Spec / plan ids covered

UI §8 table steps 1 to 9 (rendered from fixtures), header switch; §8.1 gate verdicts
rendered, disabled Continue with its reason in text, no "continue without verifying";
§8.2 revisit, edit with `plates_to_destroy` confirmation, live read-only, resume,
abandon list; §10.2 no override where mr has none; §10.1 no stock input for a secret
(placeholder only); §10.3 next-start plate guidance (U3 Done-when RC28-M4, tested
both ways against a fixture flag); §5.1 colour never alone (icons on amber/done/
outstanding lines, text tags on roles); §5.5 and addendum §3 (names, 44 px, keyboard
with ring, one-of-N as tab/radio with selection state); §6 rail stacks when narrow;
G-18 goldens per step at 1x (1.5x/2x rendered and size-checked by the shell test);
G-19 behaviour tests; G-20 layer 1 dump; plan U3, lane U per-screen Done-when.

## Deferred (TODO hooks name the plan id)

- The real A9 gates and verdicts, M0b `create_plan`/`build_kits`/`plates_to_destroy`,
  A2 store persistence, A9a Manual template entry (shown read-only), A3b signer
  texts, A7 codes, A10 plan stick, A11 kit sheets and calendar, S5/S6 sittings.
- Every typed entry (CHIPID and revision id, result codes, spot-check groups, consent
  lines) and every tick is rendered as a status line from the fixture, not an input.
- The secret widget (U1/A5): a marked placeholder at step 3's hot-seed field.
- §12 new setup from the existing bundle; the engraver registry screens.
- G-20 layer 2 (AT-SPI); 1.5x/2x pixel goldens.

## Contradictions and gaps found

1. **§10.3 plate guidance words.** The spec fixes what it points to ("treat a plate
   not shown as 'engraving completed' as §8 step 6, §8.2 and §4.6.3 'Resume'
   direct"), not its words. The lead is composed (`PLATE_GUIDANCE_LEAD`), followed
   by §8 step 6's verbatim "the plate is spoiled, as the resume rule treats an
   interrupted engraving: destroy it and engrave it again". For U0.
2. **§10.3 vs §8 step 6.** §10.3 says a crash interrupts a payload write, never an
   engraving; yet the guidance treats every unmarked plate as spoiled. A plate fully
   engraved whose mark was never set (app closed) would be destroyed needlessly.
   §4.6.3's resume reads a seed plate back instead; the online case has no read-back.
3. **"A plate not marked".** Read as "started in step 6 and not marked"; read
   literally, every draft before step 6 would show the guidance.
4. **"At the next start".** The marks live in the encrypted profile store, readable
   only once a profile is open; the guidance is shown in the wizard. Showing it on the
   Overview (D-2) is the dashboard's, and §7's D-2 list does not name it.
5. **Step numerals.** The approved mockup has seven steps; the spec nine. The rail
   keeps the mockup's Roman numerals in Cinzel, which §5.2/§5.4 reserve visually for
   epochs ("Epoch III"); a confusion risk for U0.
6. **Live.** §8.2: live "at its first registration in step 8"; with registration
   stand-in, the model makes the setup live on leaving step 8.
7. **Consents in Guided.** The spec does not say whether `--accept-12-word` is Guided;
   A9a's table offers flags in Advanced, so Guided shows "This consent is offered in
   Advanced." Manual is treated as a superset of Advanced (§8 step 2: "only in
   Advanced or Manual").
8. **Testing API and scrolling.** `i-slint-backend-testing` skips elements a
   Flickable clips away (`ItemRc::is_visible`), so behaviour, keyboard and
   accessibility tests use a 4000 px tall window; real focus traversal scrolls the
   focused item into view (core `window.rs` `publish_focus_item` →
   `try_scroll_into_visible`).
9. **Coordinator note, not re-verified here.** The dashboard work reports that Tab
   does not scroll a Flickable to the focused control and that `if`/`for` children add
   nothing to a parent's layout size. Against item 8: 1.18.1's core does call
   `try_scroll_into_visible` on focus-in; the wizard's `if`/`for` children all sit
   inside layouts (where repeaters count), and the goldens show the step bodies laid
   out in full. Whether the shell's Flickable lets a long wizard step scroll to its
   end, and whether Tab reveals the bottom actions on a real window, was not checked
   under Xvfb; to confirm at merge, and give the wizard its own Flickable and an
   explicit scroll if either fails.
