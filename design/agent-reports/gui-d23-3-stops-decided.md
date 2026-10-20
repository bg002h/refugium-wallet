# GUI D23-3 STOPs 1 to 8: decisions

Decided by the coordinator's decision agent (Opus), acting for the coordinator
under the autonomy Brian granted through lane D23's final merge, not for Brian.
Inputs: `gui-d23-3-stop-1.md` to `-stop-8.md`, the build report
`gui-d23-3-build.md`, plan lane D23 (phase D23-3, "Implementer protocol (D23)",
"D23 rulings"), UI spec draft 24 §4.1.1, §4.2.1 and §8.3 with errata D24-E1 and
D24-E2, FOLLOWUPS `gui-d23-2-provisional-stops` (no decision here contradicts
one of those), `gui-plan-d24-r1-deferred-minors` tests M-1 / build M-2,
`gui-plan-d24-r2-deferred-minors` tests M-1, `gui-plan-d24-r3-deferred-minors`
M-2 and `gui-plan-d23-r3-deferred-minors` tests M-3. Each PROVISIONAL decision
has a line in FOLLOWUPS `gui-d23-3-provisional-stops` (status `owed-to-brian`).

No STOP is PARKED: for each, at least one option risks no wrong card, address,
seat binding or funds. Options that would let a Mint go past a refusal mr
gives, or show a legend line for a flag the panel does not name (STOP 4's B
and C in effect, STOP 5's B and C), are not chosen.

| STOP | Class | Decision | Build |
|---|---|---|---|
| 1 Consent tick while not Synced | PROVISIONAL | A: the tick is disabled with Mint's waits text; no consent recorded | the stand-in |
| 2 Untick, or Advanced to Guided dropping a tick, on a Minted card | PROVISIONAL | B: the card clears, step 5 closes | changed |
| 3 When "This Mint was refused" goes | PROVISIONAL | A: when the next Mint job starts, and when the card clears | the stand-in |
| 4 "The sibling question is answered" with only a tick | BOUND | A: answered whether ticked or not; without the tick mr's refusal shows | the stand-in |
| 5 `--keys` legend on the wrong-path refusal | BOUND | A: §4.1.1's rule; no `--keys` line when the panel names no `--keys` | the stand-in |
| 6 Tokens after a row is removed | PROVISIONAL | A: renumber among the rows there now | the stand-in |
| 7a The save dialog's way back | BOUND | "Go back" | the stand-in |
| 7b-d Field label, replace question, failed write | PROVISIONAL | "Save to"; "A file already exists at <path>. Replace it?" with "Replace"; "Refugium could not write <path>: <the OS error>.", dialog kept open, card not saved | the stand-in |
| 8 A change to steps 1 to 3 while a Mint runs | PROVISIONAL | C: steps 1 to 3's inputs disabled while a Mint runs, with Mint's line | changed (A's check kept as a defence) |

## STOP 1: the consent tick while the node is not Synced

**Class: PROVISIONAL.** The plan names this point as undecided ("Implementer
protocol (D23)", *Known open points*: "neither the spec nor a ruling decides
it"). §8.3 Gating gates "step 4's Mint" only; §4.2.1 "One Core job at a time"
covers the ticks only while a job runs.

**Nearest wording.** §8.3 [D24-E1]: "the tick runs a Mint (§4.2.1 jobs table
…)"; §4.2.1 "Which values a job uses": "a job other than a Connect runs only
while the node is Synced: … §8.3's Mint gating"; §4.2.1 lists "Create's Mint
and step 4's consent ticks" together as inputs that start a job.

**Decision.** Option A: while the node is not Synced the tick takes Mint's
gate: disabled, with "Mint waits for a key record for every seat and a synced
node (Node: <state>)."; pressing it records no consent and makes no call.

**Why.** The tick is a Mint (D24-E1), and a Mint cannot run then; A treats it
exactly as Mint is treated, reuses Mint's text, and records no consent the
holder has not seen mr act on (fail-closed). B would record a consent with no
Mint, a state the spec does not describe and whose next Mint would carry a
consent the holder ticked without seeing its effect.

**Alternative.** B (record the consent, no job): in `CreateModel::begin_consent`
set the tick before the gate check and return no job when only the node state
refuses; `consent_offers` then gives the box its own enabled gate.

## STOP 2: unticking a consent, or Advanced to Guided, on a Minted card

**Class: PROVISIONAL.** §8.3 Gating contradicts itself for a step 4 input:
"Any change after Minted returns the wizard to step 4 and clears the card from
the screen" and, of node state changes, "only a change to steps 1 to 3 clears
it". D24-E1 names only the tick. FOLLOWUPS `gui-plan-d24-r3-deferred-minors`
M-2 records the gap ("a STOP if the build meets it"; it does).

**Nearest wording.** Ruling MR-2's justification: "A change to steps 1 to 3
still clears the card, so the kept card always matches the current inputs";
§8.3 Gating "Any change after Minted … clears the card"; "only a change to
steps 1 to 3 clears it" is said of node state changes ("A Minted card stays on
screen through every node state change …").

**Decision.** Option B: an untick of a ticked consent, and Advanced to Guided
when it drops a ticked consent (PMD-7i), are a change after Minted: the card
and any "This Mint was refused" panel clear, step 5 closes and a step shown
past 4 falls back to 4. The key fields are kept (a consent is not a step 1 or
2 change). Advanced to Guided that drops no ticked consent and changes no
step 1 field changes nothing.

**Why.** The card on screen then always matches what the next Mint would send
(MR-2's invariant), so the holder cannot save kit notes whose re-mint line
names `--same-seed` after withdrawing that consent. It fails closed: the
holder presses Mint again, and mr refuses or mints for the inputs as they are.
A keeps a card minted under a consent the inputs no longer hold. C runs a Mint
that mr refuses (without the consent) and, under MR-3, keeps the card anyway,
so it ends as A with a refusal panel.

**Changed from the stand-in** (A). Built: `untick_consent` and
`set_level(Level::Guided)` call the model's change path when a ticked consent
drops.

**Alternative.** A: drop those calls (the consent changes only). C: make
`untick_consent` a Mint job as `begin_consent` is.

## STOP 3: when the "This Mint was refused" panel goes

**Class: PROVISIONAL.** §8.3 [D24-E2] says where the panel shows, not when it
goes; FOLLOWUPS `gui-plan-d24-r2-deferred-minors` tests M-1 records the gap.

**Nearest wording.** The plan reviewer's suggested ruling text, recorded in
that FOLLOWUPS line for Brian: "the refusal panel goes when the next Mint job
starts, and when a change to steps 1 to 3 clears the card".

**Decision.** Option A, that text: the panel goes when the next Mint job
starts (Mint, or a consent tick), and whenever the card clears.

**Why.** A running Mint's line never shows beside an earlier Mint's refusal,
a Mint that then ends by row R10 or R14 shows only its own text, and no
refusal panel is left with no card above it.

**Alternative.** B: drop it in `finish_mint` instead of `begin_mint`. C: only
in `clear_card`.

## STOP 4: "the sibling question is answered" with only a tick

**Class: BOUND.** Read with the folded spec text and the plan's two rows, only
option A meets every binding text:

- §8.3 step 2 (PMD-2, folded; the spec binds): "`no_other_cards_on_these_paths`
  = true when the holder ticks "No other card of mine uses these keys"; no
  sibling list is offered this round, so … without the tick, mr's refusal
  stands".
- Row `create_step2_sibling_list` (PMD-2): "only the tick; without it, mr's
  refusal stands". It is reached only through step 3's path call or step 4's
  Mint, both behind step 2's Continue.
- PMD-7d (stands) and row `create_step2_complete`: "Continue is enabled only
  when every row has a role, every seat a letter, and the sibling question is
  answered".

The question's only form this round is one tick box, whose two states are its
two answers ("No other card of mine uses these keys", or not). Under B
("answered" means ticked) Continue stays disabled without the tick, so mr's
refusal without it can never be reached, contradicting the folded text and
failing `create_step2_sibling_list`; B also needs a disabled-Continue reason
the spec does not give. C needs a second choice and its text, which the spec
does not give and the implementer protocol forbids inventing.

**Decision.** Option A: the question counts as answered whatever the tick's
state; without the tick, mr's refusal shows at step 3's path line ("Correct
what mr names before the paths can be shown.") and at Mint. No Mint goes past
it: mr refuses until the holder ticks.

**Alternative** (if Brian rules otherwise): B, add `&& self.sibling` to
`CreateModel::step2_complete` plus a reason text he gives. Not filed as
provisional: the texts decide it.

## STOP 5: the `--keys` legend on the wrong-path refusal

**Class: BOUND.** §8.3 "What step 4 shows from the `Outcome`" defines the
state: "Code 1: the refusal state of §4.1.1." §4.1.1 "Where mr names a flag":
"Every screen that shows a panel also shows, under it, the legend line for each
flag the panel's text contains … (only the lines whose flag occurs)". §8.3's
example clause ("… with the `--keys` legend line") and its journey row ("mr's
refusal (code 1) with the `--keys` legend") describe what that rule yields on
the premise that mr's text names `--keys`; at 94757414
(`crates/mr-cli/src/create.rs:1567`, the spec's citation) and at the pin
922027fe it does not (the implementer's run, `gui-d23-3-stop-5.md`; re-asserted
by the test below on the real call). The rule the state is defined by binds;
the clause is a stale description of mr's text.

**Decision.** Option A: no `--keys` legend line on this refusal while its
panel names no `--keys`; the line shows whenever a panel does name it (step 3's
path line does). B and C would show a legend for a flag the panel does not
name, and C needs a text test the spec does not give.

**Note for the spec thread** (not a build change): §8.3's code 1 example and
its journey row "record exported at another seat's path or network" say "with
the `--keys` legend", which mr's text at the cited commit does not produce.

**Alternative.** B: add the `--keys` line to the legend of a Mint's refused
state (`create_round.rs`'s `shown` panel draw).

## STOP 6: tokens after a participant row is removed

**Class: PROVISIONAL.** §8.3 "Tokens, not names": "`cosigner1`, `cosigner2`, …;
`heir1`, `heir2`, …; `helper1`, … (numbered in the order the rows were
added)". Both options fit "in the order the rows were added"; none says
whether a removed row's number is reused.

**Decision.** Option A: each role's rows now present are numbered 1, 2, … in
the order they were added (heir2 becomes heir1 when heir1's row goes).

**Why.** The spec lists tokens as gapless sequences ("`heir1`, `heir2`, …"),
and step 5's "<token>: <name>" lines then read in order. No wrong binding
either way: removing a row clears every key field (§8.3 "Key fields after a
change") and clears a Minted card, so one Mint always gets one consistent set
of tokens, letters and keys.

**Alternative.** B (keep numbers, gaps allowed): store the number in the row
when `set_role` first gives it that role, and have `CreateModel::token` return
it.

## STOP 7: the save dialog's texts

**7a "Go back": BOUND.** Row `create_step4_save_text_file`: "an existing file
at the path asks before replacing it, and "Go back" writes nothing"; §8.3's
close question uses the same word for not acting ("with "Close" and "Go
back"").

**7b to 7d: PROVISIONAL.** §8.3 Minted ("the save dialog starts at
`kit-notes.txt` in the home directory and asks before replacing a file") and
PMD-4 ("a path field with the default name in the home directory, "Save", and
the replace question") give no field label, no words for the replace question
or its confirm button, and no failure text.

- **7b** the path field's label: "Save to" (the nearest spec wording is
  §12.3's "Saved to <path>." after a PSBT save).
- **7c** the replace question: "A file already exists at <path>. Replace it?",
  with "Replace" (confirms) and "Go back" (returns to the dialog, writes
  nothing).
- **7d** a write that fails: "Refugium could not write <path>: <the OS
  error>." under the field; the dialog stays open and the card does not count
  as saved, so closing still asks the close question. Form after §12.1 step 6
  item 6's "Bitcoin Core could not import a descriptor:" and its verbatim
  error.

**Why.** Each names the act in the spec's own words, and a failed write fails
closed (nothing counts as saved).

**Alternative.** Other words: the constants `SAVE_FIELD_LABEL`,
`REPLACE_LABEL`, `replace_question`, `save_failed` in
`refugium_view::create::texts` (and the dialog's literal "Replace" in
`create.slint`).

**Noted, not decided** (not raised by the STOP): §12.3 shows "Saved to
<path>." after a PSBT save; §8.3 gives Create's save no such line, and the
build shows none (the dialog closes).

## STOP 8: a change to steps 1 to 3 while a Mint job runs

**Class: PROVISIONAL.** §4.2.1's list of inputs disabled while a job runs
names "the Node screen's fields and Restore steps 2 to 4's fields (§12.1 row
E2)", not Create's step 1 to 3 inputs; no text says what a Mint ending after
such a change shows.

**Nearest wording.** §4.2.1 "One Core job at a time": "so are the Node
screen's fields and Restore steps 2 to 4's fields (§12.1 row E2)"; row E2:
"that step, with its fields and every job's input disabled …, and the running
job's line (§4.2.1 jobs table)"; MR-2's "the kept card always matches the
current inputs".

**Decision.** Option C: while a Mint job runs, every step 1 to 3 input (the
Guided/Advanced switch, presets, slot table, add and remove participant, role,
name, kit letters, heir card mode, seat letters, the sibling tick, the key
fields) is disabled, and steps 1 to 3 show Mint's line "Refugium is minting the
card." The steps can still be opened (as row E2). Inputs stay enabled while any
other job runs (no other job's result depends on them). The model's generation
check (the stand-in A: a Mint's result is dropped when its inputs changed
while it ran) is kept as a defence; through the screens it can no longer fire.

**Why.** It mirrors the spec's analogue for Restore (row E2), keeps MR-2's
invariant without throwing away a result the holder waited for, and reuses an
existing line. B is excluded: it shows a card that does not match the inputs
on screen (a wrong-card risk). A fails closed but makes a Mint the holder
waited for end with nothing shown.

**Changed from the stand-in** (A). Built: `CreateModel::inputs_gate`,
`CreateBridge.inputs-enabled` / `inputs-reason`, every step 1 to 3 input bound
to it (`ModeTab` gains an `enabled` property, default true), and the bridge
refusing step 1 to 3 callbacks while the gate is off.

**Alternative.** A: remove the gate (`inputs_gate` always on); B: also remove
the generation check in `finish_mint`.

## Tests (TDD)

Added rows, each named for its STOP (not in the plan's tables; the phase's 53
planned rows are unchanged):

- `stop_1_tick_waits_when_not_synced` (`crates/refugium-view/tests/create_round.rs`):
  after the `--same-seed` refusal, a row R1 reply to a fake Balance read: the
  tick disabled with Mint's waits text (Node not reachable), pressing it
  records nothing and makes no call; after a Connect, enabled. Equals the
  stand-in; option B fails it. (FOLLOWUPS `gui-plan-d24-r1-deferred-minors`
  tests M-1's case (d).)
- `stop_2_untick_clears_card`: minted under `--same-seed`: the untick clears
  the card and closes step 5, keys kept; Advanced to Guided on `2of3-heir`
  (slot `none`) with the tick: the same; Advanced to Guided with no tick keeps
  a card. Fails on the stand-in.
- `stop_3_refused_panel_goes`: the panel gone once the next Mint job has
  started (before it ends), after a re-Mint ending by row R14 (card kept, no
  panel), and after a step 3 change. Equals the stand-in; B and C fail it.
- `stop_4_unticked_sibling_is_an_answer`: step 2 complete and step 3 open
  without the tick. Equals the stand-in; B fails it.
- `stop_5_wrong_path_refusal_no_keys_legend`: on the real call, the refusal's
  panel names no `--keys` and its legend has no `--keys` line; step 3's path
  line, which names `--keys`, has it. Equals the stand-in.
- `stop_6_tokens_renumber`: heir1 and heir2, heir1's row removed: the other
  is `heir1`, in the request too. Equals the stand-in; B fails it.
- `stop_7_save_dialog_texts`: the four texts, and a write into a missing
  directory: the failure text with the OS error, not saved, closing still
  asks. Equals the stand-in.
- `stop_8_inputs_gate_during_mint` (model): disabled with Mint's line while a
  Mint holds the lock, enabled while a Run does and after the Mint. Fails on
  the stand-in (no gate).
- `stop_8_inputs_disabled_during_mint`
  (`crates/mr-gui/tests/create_round_behaviour.rs`): during a held Mint, step 1
  to 3 inputs are disabled with Mint's line, a preset change is refused, and
  the Mint's card is shown when it ends. Fails on the stand-in.
