r1: 0C/0I/2M/1N

# Whole-diff adversarial review r1: walk-2 PR 3 build (refugium-wallet PR #56)

Reviewer: Opus, medium effort (Brian's go 2026-10-25). Diff `3f14286...e106b26` (code head
cbe4b86), read in a fresh detached worktree `/scratch/code/shibboleth/rw-build-walk2-pr3-r1`.
Brief: `refugium-coordinator/coordinator/briefs/walk2-pr3-whole-diff.md`.

## The one question

Does the build do what D24-E20, D24-E25 (summary) to D24-E29 and D24-E34 OP-1..9 and the plan
say, with no wrong result for the holder, and can each test fail on the wrong code it names?
**Yes.** No Critical and no Important finding. Two Minors and one Nit, below.

## What I checked, and how

- Read the whole model diff (`create/{mod,refusal,summary,minted,kits,run,cards,texts}.rs`,
  `mr_panel.rs`), the controller (`mr-gui/src/create_round.rs`) and both Slint files against
  spec §4.1.1 ("Showing an `Outcome`", "Show details", "Where mr names a flag", "Create's
  legend lines") and §8.3 (step 1's cards and details, the path for each seat, the summary
  before Mint, what step 4 shows from the `Outcome`, the refusal table, what step 5 shows,
  Gating).
- Baseline `cargo nextest run --locked -p refugium-view`: 382/382 pass. Then three model
  mutants, each applied alone and reverted (worktree clean afterwards):
  - step 1 change no longer clears `shown` (M-4 ruling) -> `create_step1_change_clears_shown`
    FAILS (381/382).
  - refusal row 1 matching a clause naming a seat this setup lacks (`unwrap_or_default`) ->
    `mint_refusal_lead` FAILS (381/382).
  - "Saved to" kept from any kept card, not only the same card -> **survives** (382/382):
    Minor M-1.
- `scripts/spec-walk2-pr3-check.py` (e8aec16) red proof on mangled copies of FOLLOWUPS item 12:
  `closed (ee08048)` exit 0; `deferred-minor`, `closed (nosha)`, `closed ()` each exit 1 with
  one FAIL.
- Every gate the brief lists as settled was not re-run.

## Hunt targets (brief), each ruled

- **Lead and summaries naming the wrong seats, letters or setup after a change.** The lead is
  re-read from the setup each refresh (R-4). Seat names come from the preset only, and a step 1
  change clears `shown` (M-4). Letters in leads 2 and 3 come from mr's line, so they always
  agree with the failure line under them. Row 5's row title comes from the token: a rename
  gives the same row's new name, and a removed token matches no row (plain lead). Row 5 is a
  fallback that step 2's gate stops before a Mint. Any change clears the Minted card and
  `refused` (`clear_card`), so the to-dos (current `seat_names()` and `holders()`) and step 5
  (current titles and letters) can never mix setups. The changes that keep the card
  (consents, the other-cards tick, first-word ticks) do not touch names, letters or roles.
  "What Mint makes" is rebuilt on every refresh. No stale lead or summary found.
- **Minted section and Save.** `saved_path` is set only on `Ok` from `std::fs::write`, to the
  path the dialog's field gave. It is kept on a same-card Mint and on a refused one, and goes
  with `clear_card`. `save_dialog_path` returns `None` with no card, and `open-save` then opens
  nothing. Step 5's bar sets `bar-primary-to` -1 on step 5, and the Slint bar routes -1 to
  `open-save`, which checks `save_text()` and `save_gate()` first. The bar's enabled flag and
  reason are `save_gate()`'s. Correct.
- **Disclosures hiding what the holder must see.** Failure lines, the plain lead, the reason
  line, a code 2 usage text, the job text, the Guided consent text, Minted's `warning:` lines
  (all but the set-end line) and Save's reasons all stand outside every disclosure. Only mr's
  panels, legends, the placeholder legend, the kit notes, the checklist and the other plate
  lines are behind one, as the spec says.
- **`refused-reason`.** It is computed on every refresh from the current `refused`. `refused`
  is cleared at `begin_mint`, on a card and on any change, so it cannot show an earlier Mint's
  reason.
- **Slint literals vs texts.rs vs spec.** Every new Slint literal matches its constant and the
  spec character for character ("Path: see Show details", "What Mint makes", "Copy" / "Copy
  What Mint makes", "Card minted", "Who can spend, and when", "To do before the first deposit",
  "To do: ", "Keep a copy", "SEALED", and the six Show/Hide labels). Already filed as deferred
  M-4.
- **Advice lens.** I followed each new text literally. TODO_SAVE ("Keep a copy, below") and
  TODO_SEAT ("Show details, below") point at parts that are below. TODO_ENGRAVE points at step
  5. LEAD_WRONG_PATH's "the path step 3 shows" is the Path line, or "Path: see Show details".
  LEAD_SAME_SEED's "tick `--same-seed` above": the consent tick sits above both result parts,
  and in Guided the lead says "in Advanced" and the Guided consent text shows. Each
  CORRECT_AT_STEP step is the step the lead names. None gives a wrong card, a wrong seat
  binding or an unrunnable command.

## Judgement calls (builder, no STOP): rulings

1. e8aec16 (item 12 accepts `closed (<sha>)`): **keep.** It still fails on a wrong status (red
   proof above). Its weakness is M-2.
2. `create_pr3_texts_are_the_specs` matching between quotes: **keep.** It is stricter: it
   catches the plan's (text-typo) mutant, which a plain substring search passed.
3. Step 5 "Hide …" labels found through the spec's Hide-for-Show rule: **keep.** That is the
   spec's own rule (§4.1.1), and it is deferred M-5.
4. `step3_path_line_panel` at tip 324,700: **keep.** At that tip the row's 4 lines are what mr
   prints. Height 100 adds two tip warnings (N-1).
5. `create-step5-saved-to` added at S8: **keep.** Order only. The S9 layout keeps it last, as
   item 6 says.

## Deferred minors re-graded

`walk2-pr3-build-deferred-minors` M-1 to M-7 and `walk2-pr3-plan-r1-deferred-minors`: none is
now C or I. M-6 (a kit naming an unknown seat is drawn plain) fails safe and cannot be reached
while mr's seats are the preset's.

## Findings

- **M-1** [fold S4/S8, Opus high]: spec §8.3 Minted item 6, "it goes when … a Mint gives another
  card", is not pinned. The mutant `saved_path = self.minted.as_ref().and_then(|m|
  m.saved_path.clone())` passes all 382 refugium-view tests. The code is correct (`same.and_then`).
  Fix: add to `minted_save_name_and_saved_to` a queued `Fake` Mint that gives a different card
  after a save, and assert `saved_to()` is `None` and `todo()[0]` is the save line.
- **M-2** [fold e8aec16, Opus high]: the item 12 check accepts any 7- to 40-character hex string
  as the sha. It does not check that the sha is item 12's GREEN (ee08048) or that the commit
  exists. A wrong status still fails.
- **N-1** [fold S2, Opus high]: `step3_path_line_panel` runs at `connected(TIP.blocks)`, not the
  plan's `connected(..)`. The row's 4-line count holds only at that tip. Correct, but the plan
  row's text does not say so.

## Design concern (ungraded)

The `warning: ` lines of a refused Mint, and of step 3's path call (for example mr's tip
warnings at a low height), are shown only inside the closed "Show details". The spec decides
this. Only Minted lifts warnings out.
