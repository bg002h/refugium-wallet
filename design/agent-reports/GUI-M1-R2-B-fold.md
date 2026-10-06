# GUI-M1 R2, lens B: fold report

Input: `design/agent-reports/GUI-M1-R2-B.md` (0C / 9I / 11M / 4N, with its "Spec gaps"
section). Worktree branch `gui-fold2` from `d771844`. Each finding was checked against the
code at `d771844`, UI spec (§4.2, §5, §7, §8, §8.1, §8.2, §9, §10.1 to §10.3), plan (Lane U,
A2, A4, A9a, A9) and the mr library at `a63892c` before it was folded.

Commits:

- **C1** `a2e0785`: refugium-view (wizard and dashboard models, fixtures, their tests).
- **C2** `47b9e84`: mr-gui (wizard and dashboard wiring, Slint screens, tests,
  goldens).
- **C3**: this report.

Scope stayed as agreed: screens render typed view models fed from fixtures; no rule
logic in the screens or in the navigation.

## Findings

| Id | Verdict | Evidence (at `d771844`) | Fix | Commit |
|---|---|---|---|---|
| B-I1 | Confirmed | `format::when(_, None)` returned the bare height; `epoch_view` left the date empty with no tip; `tests/dashboard_format.rs` and `tests/dashboard_model.rs` asserted the dates were absent. §4.2 "No node at all" requires them, labelled. | `DashboardData::stored_tip` (the last tip A1 saw, stored with the profile by A2; owner question 10 default) and `format::Dating {Live, Stored, Unknown}`. `when`/`date_line` label every stored-tip date "(estimated, no node)". Both tests inverted; the regtest fixture carries a stored tip. Column dates wrap. Screen test: every date on the no-node profile is labelled. | C1, C2 |
| B-I2 | Confirmed | `wizard.rs` rendered `draft.preset_notes`, computed once for the draft's preset; `PresetView` had no notes; no to-deadline alternative existed. | `PresetView::notes` (mr-cli `preset_notes`, verbatim) and `PresetView::alternative`; the screen shows the **selected** preset's notes and alternative. Screen test: picking `3of5-2heirs` shows `MR_HEIR1_DUTY` and the alternative; `owner-heir` shows only the privacy note. | C1, C2 |
| B-I3 | Confirmed | Blurbs were the spike's words; "An heir steps in if the keys are lost" contradicts mr's "2-of-3, or the heir after the deadline" (mr-cli `create.rs:358-389`). | `MR_PRESET_DESCRIPTIONS`, copied verbatim from `TEMPLATE_PRESETS` at `a63892c`, pinned by `tests/wizard_texts.rs::preset_descriptions_are_mrs_verbatim`; blurb = mr's description (owner question 11 default). Card titles are unchanged (the mockup's). | C1 |
| B-I4 | Confirmed | `machine.rs`: `Live` only when `furthest > RegisterSigners` or on leaving step 8; `DraftView` had no lifecycle field. | `DraftView::live` (A9 over A2's registration records). The machine reads it (`lifecycle()`, `draft_only()`); it never sets it. Fixture `registered_at_8_draft` (resumed at 8, one registration, live). Tests: model and screen refuse Abandon, edit, Back and the rail. | C1, C2 |
| B-I5 | Confirmed | `request_edit` showed the per-draft `plates_to_destroy` before any change; the amber confirm was primary; there was no field for seeds, the policy sitting or registrations. | The change is made first: `SafetyModel::change` returns `Change {draft, consequence: Option<EditConsequence {plates_to_destroy, seeds_to_reexport, policy_sitting, registrations_to_delete}>}`. With a consequence the change waits, and the screen shows the changed draft with each line. "Keep everything" (primary, frost) undoes it; "Go on with this change" is secondary (no amber fill). Picking another preset on a revisited step 1 is a real change through the same call. | C1, C2 |
| B-I6 | Confirmed | `confirm()` reset `started`/`completed` on every plate. | Removed. The machine never touches `plates`; it takes A9's draft as answered. Test with a scripted A9 (`a_change_takes_a9s_draft_marks_and_reach_unchanged`): a mark A9 keeps stays. | C1 |
| B-I7 | Confirmed | Consents cleared refusals locally (`consented` set); any edit relocked every later step; "engraved" read as `started`. | The navigation asks `SafetyModel` (plan A9) and reads the answers: `consent`/`withdraw` return the re-run draft, `change` returns the reach and cost, `entered` may return a new draft. The machine keeps cursor, rail, switch, preset pick and the pending dialog. `fixtures::wizard::StandInA9` is the hand-written stand-in. Test: a consent that exposes a second refusal keeps Continue closed. | C1 |
| B-I8 | Confirmed | `ReceiveData` had Ready, HolderSitting, RegisterFirst, Refused only; testnet4 "Practice vault" (opened from plates) went straight to a refusal. | `ReceiveData::{Ready {handout_lines}, ConsentLinesNeeded, OpenMemberConfirm {who_and_when}, LongestLeadOffer {mr_text, lead_days, handout_lines}, Stopped, Retired}` and `SetupData::state` (`Live`/`Retired`/`Compromised`). `ReceiveView::lines` renders mr's lines with the address. Fixtures: Practice vault asks for the consent lines; testnet4 adds a compromised and an open-member setup, signet a longest-lead setup, regtest a retired one; Family vault's Ready carries mr's `older_lines` text. Screen test walks every state. | C1, C2 |
| B-I9 | Confirmed | `wizard::install` always used `store_clean()`; the guidance appeared only in the wizard and only when a test injected a store. | The profile's stored record (`fixtures::wizard::store_for(profile)`; testnet4 holds the unfinished plate) feeds both: a D-2 item at profile open (`NextAction::UnfinishedPlate`, first and prominent) and the wizard's card. The wizard controller is per profile. Tests: Overview at start shows it (`an_unfinished_plate_shows_on_the_overview_at_start`); the wizard on that profile shows it; mainnet shows none. | C1, C2 |
| B-M1 | Confirmed | `HEIR_DEADLINE = "… about Sep 2032"`; mr's rule at the mainnet tip gives Aug 2031; steps 1 and 2 had no stand-in marker. | Sample dates worded from `MAINNET_TIP` through mr's `height_when`; steps 1 and 2 carry a "Sample data" note. | C1 |
| B-M2 | Confirmed | Step 9's ceiling was the literal "0.01000000 BTC". | `clean_draft_for(unit)`; the controller builds the draft in the open profile's unit. | C1, C2 |
| B-M3 | Confirmed | D-1 dots: spending wallet and waypoint amber, every setup ice. | Spending wallet and waypoint neutral (their actions are D-2's amber items); a setup ice only when `funded_members > 0`. | C1 |
| B-M4 | Confirmed, partly folded | The hot-seat line showed in Advanced on every step 2, its `<date>` a bare height. | Shown only on the draft with a hot seat (`refusals_draft`, seat @2), filled "block 1,260,000, about Aug 2031". The confirm control itself is A9's record: left as a TODO(plan A9). | C1 |
| B-M5 | Confirmed | A consented refusal vanished with no record and no undo. | `StepView::consented` (A9's), listed as "Consented: <flag>" with the refusal it answered and a Withdraw button, in every level. Whether a flag needs an attestation step stays with A9a (gap 8). | C1, C2 |
| B-M6 | Confirmed | `when` and `epoch_view` re-implemented "reached"; no open-row case. | `format::height_when` calls `mr_codec::tip::height_when` and rewords only its date; `Opening::OpenRow` renders mr's "any time, an open row". | C1 |
| B-M7 | Confirmed | Re-check availability derived from kind and `HeldBy`; no sealed field. | `PlateData::recheck: Recheck {None, TypedHere, InSitting(L)}` and `sealed: bool`, both A2's; the view only words them. A sealed mk1 plate in the mainnet fixture shows "· in a sealed bag" and no action. | C1 |
| B-M8 | Confirmed | Only the next step's entry gated the primary action; `step4(false)` unused. | `StepView::action_verdict` checked before the next entry gate; `mint_waiting_draft` closes Mint with the missing letter named (wording pending U0). Model and screen tests. | C1, C2 |
| B-M9 | Confirmed | Step 6's row dropped "if custody was broken, run an image check, rows C6 and C7, before the cycle is run again"; the guidance pointed to step 6 only. | `CUSTODY_BROKEN` (verbatim, in `SPEC`, checked against the spec) added to the row and the guidance; the guidance adds the sitting's resume and wipe rules (pending U0). | C1 |
| B-M10 | Confirmed | No `TEST_CHAIN_NOTE` on test chains. | `DashboardData::test_chain`; `DashboardView::dates_note` is mr's `tip::TEST_CHAIN_NOTE`, shown above the horizon on every non-mainnet profile with dates. | C1, C2 |
| B-M11 | Confirmed | Signet "2 of 3, one heir" has a relative heir path, unlike mr's `2of3-heir`. | Shape renamed "Manual template: 2 of 3, one heir". | C1 |
| B-N1 | Confirmed, not folded | Backticks are mr's own Markdown. | Left for U0 (monospace or not); mr's text stays verbatim. | — |
| B-N2 | Confirmed | Two button labels were Slint literals. | `texts::SPENDING_RECEIVE_BUTTON`, `SPENDING_SEND_BUTTON` (pending U0), passed through `DashTexts`. | C1, C2 |
| B-N3 | Confirmed | The step kicker was spoken "STEP VI OF IX". | Kicker keeps the mockup's numeral visually; its accessible label is "Step 6 of 9" (`texts::STEP_SPOKEN`). | C2 |
| B-N4 | Confirmed | The preset card's label omitted its paths. | `WizPreset::spoken`: title, mr name, mr's description, then each path. | C2 |
| Fold-found | Layout bug | With the B-I8 setups, testnet4's six D-1 cards in one row pushed the page wider than the window and the header's "New setup" off-screen (the accessibility and profile-switch tests caught it). | `DashboardBridge::balance-rows`: four cards to a row on wide windows (`src/dashboard.rs`, `dashboard.slint`). | C2 |
| Goldens note | Not a finding | Continue below the fold at 1440×1080. | Not changed (scroll test covers it); left for U0. | — |

## Owner-question defaults applied (Brian may overrule)

Each lives in one place so a change is cheap:

1. **Bars**: Open solid, every other amber state hatched, as built
   (`EpochStatus::hatched`).
2. **D-2**: one prominent earliest item, the others listed below it, as built (the
   screen styles item 0; A2's order). The §10.3 plate item is listed first (it is due now).
3. Pending-U0 wording: every new text is in `wizard/texts.rs` `COMPOSED` or marked
   "Pending U0" in `dashboard/texts.rs`.
4. **Plate guidance**: at profile open as a D-2 item and in the wizard, from the stored
   record (`fixtures::wizard::store_for`, `dashboard::fixtures::unfinished_plates`).
5. **Guidance wording**: asks whether the SeedHammer finished and showed the digest; if
   yes, mark it; if not or unsure, it is spoiled (`texts::PLATE_GUIDANCE_ASK`, pending U0).
6. **"A plate not marked"** = started and never marked (`PlateMark::unfinished`).
7. **Roman step numerals** kept (`texts::STEP_KICKER`), spoken in Arabic (B-N3).
8. **Consents** only in Advanced and Manual (`DetailLevel::at_least_advanced`).
9. **"verified <date>"** as a UTC calendar date in words, "verified 20 Aug 2025"
   (`format::record_date`).
10. **No-node tip**: the last tip A1 saw, stored with the profile; label "estimated, no
    node" (`format::ESTIMATED_NO_NODE`).
11. **Preset blurbs**: mr's descriptions (`MR_PRESET_DESCRIPTIONS`).

## New spec gap found while folding

- **The to-deadline alternative (UI §8 step 1, B2-C1)** has no preset-level wording in mr
  at `a63892c`: the library words "use a to-deadline row" only in `current`'s per-path
  warning (mr-codec `current.rs` `older_lines`), which fires only when the wait is below
  the lead (409 days against the default 180-day lead: never for the preset). The fixture
  shows that warning's text filled for heir 1 (`@5`) with a sample lead of 1y, as mr's own
  tests do (`fixtures::wizard::mr_to_deadline_alternative`). Plan M0b should give the
  preset its own library-worded alternative.

## Shared-file edits

None outside the assigned files. No edit to `src/shell.rs`, `src/screenshot.rs`,
`src/child.rs`, `flake.nix`, `scripts/`, CI, `tests/xvfb.rs` or `tests/launcher_windows.rs`.
The per-profile wizard session lives in `src/wizard.rs` (`Controller::for_profile`, reset
in `wizard::refresh` when the active profile changes).

## Checks

Run once and captured to a file, then grepped (`CARGO_TARGET_DIR=/home/claude/target/fold2`,
line-tables-only debug info, never `--release`). The disk is shared and nearly full, so
dependencies were built without debug info and the binaries stripped
(`--config profile.{dev,test}.package."*".debug=false`, `strip="debuginfo"`,
`CARGO_INCREMENTAL=0`). Debug assertions stayed on.

- `cargo fmt --all --check`: two whitespace diffs in this fold's own files, fixed by
  `cargo fmt` (no code change), then clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean.
- `cargo nextest run --locked --workspace`: 162 run, 162 passed, 4 skipped (the
  `#[ignore]`d xvfb and launcher tests, which belong to the other agent: not run, not touched).
- `scripts/check-unwrap-deny.sh`: pass. `scripts/codec-check.sh`: pass.
- Goldens regenerated (`REFUGIUM_UPDATE_GOLDENS=1`, scales 1, 1.5 and 2): only `wizard-*`
  and `dashboard-*` changed or were added; no `shell-*` or `message-*` golden changed.
