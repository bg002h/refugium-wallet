# PLAN — signet walk 2, PR 3: plain summaries (slim)

**What this is.** The build plan for errata D24-E20, D24-E25's summary, D24-E26 to D24-E29 of
`design/SPEC_ui_refugium_wallet.md` (with their r1 and r2 folds): signet walk 2 findings W-6,
W-21, W-24, W-25, W-26, W-29, W-30, the "Show details" part of W-31, W-39, W-40 and W-41. PR 4
(W-38, D24-E31) is not in it. It is a **slim plan**: the spec holds every decision, text,
refusal and case; this plan holds order, tests, gates, commit shapes and the names the
implementer would otherwise choose (types, functions, files, components, bridge properties).
Where the plan and the spec disagree, the spec wins and the plan is the defect. The points the
plan's author found the spec leaves open are decided by spec erratum D24-E34 (PROVISIONAL
owed-to-brian) and listed under "Open points, decided by D24-E34", with the steps that build
each. Any other open point the implementer finds is a STOP.

**Starts from.** refugium-wallet main 787c938 (PR 54, the walk-2 PR 3 spec; reviewed r1 and
r2, 0 C / 0 I at r2 after its fold; walk-2 PRs 1 and 2's builds are in it). mnemonic-refugium
is not touched (no `mr` call, flag or text changes; mr-codec stays at 922027fe). Slint 1.18.1
(`Cargo.lock`). Every mr text quoted below was printed by `mr` built at 922027fe (`mr
--version`: `mr 0.1.0-dev (922027fe)`), run 2026-10-22 with the example's records (§8.3's
example, `REC0`, `REC1`, tip 324,700 / 1,790,985,704); `scripts/plan-walk2-pr3-check.py`
re-runs them (part "facts").

**Who builds it.** One Opus implementer (high effort), in one git worktree off `/tmp`,
test-first: each step's RED commit, then its GREEN commit, in the order below. It follows
`coordinator/RULES.md` and "Implementer protocol" here.

**What the build changes** (and nothing else): `crates/refugium-view` (`mr_panel`'s legend
contexts; the `create` model: step 1's details, the disclosures' states, step 3's path line and
seat blocks, step 4's summary, refusal lead and Minted section, the save dialog's name, step 5's
kit cards, the action bar's step 5), `crates/mr-gui` (the round's Create screen in
`ui/round/create.slint`, the shared parts in `ui/round/parts.slint`, the controller
`src/create_round.rs`), their tests and FOLLOWUPS. No crate is added to the graph and no
`Cargo.toml` changes. No golden changes (no golden shows a round Create screen;
`tests/screenshots.rs` passes unchanged). Restore, Balance, Receive, Send, the Node screen and
the stand-in wizard do not change.

## Build impact closure

Each item of FOLLOWUPS `walk2-pr3-build-impact` (the spec header's "Build impact (walk-2 PR
3)") closes in the GREEN commit of the step named here; that commit flips its FOLLOWUPS line
from `owed-to-build` to `closed (<sha>)`.

| Item | Erratum | What | Step |
|---|---|---|---|
| 1 | D24-E20 | the "Show details" disclosures of steps 1, 3, 4 and 5, closed at start, kept for the session; every panel of steps 3 and 4 inside one with its legend | S9 |
| 2 | D24-E20 | step 1's cards without mr's description; step 1's "Show details" | S6 |
| 3 | D24-E20 | step 3's panel under "Show details"; "Path: see Show details"; step 3's other results without step 4's lead | S6 |
| 4 | D24-E25 | "What Mint makes" with its Copy, not while Minted; the first-word checks under it | S7 |
| 5 | D24-E26 | a refused Mint's lead and "Correct it at step <n>, then press Mint again.", on a first Mint and a re-Mint | S8 |
| 6 | D24-E27 | the Minted section in its order, shown from the page's top | S8 |
| 7 | D24-E27 | the save dialog's `kit-notes-<set id>.txt` and "Saved to <path>." | S8 |
| 8 | D24-E28 | step 5's kit cards, the plate total, the mk1 note, the disclosures, the end note, Save in the bar; the "<token>: <name>" lines gone | S9 |
| 9 | D24-E29 | Create's legend lines, before Minted and on Minted | S8 |
| 10 | D24-E25, D24-E27 | the Key record column from `KeyField::record()`; step 4's order before and on Minted | S8 |
| 11 | D24-E27 | the Mint request's tip kept with the card; a refused re-Mint changes nothing of the section | S8 |
| 12 | D24-E28 | the singular plate count and count line; the no-card line and plate count not blocks | S9 |

## PROVISIONAL items

Built as the spec writes them (FOLLOWUPS `walk2-fix-provisional`, owed-to-brian). The switch
column is where the build keeps each, so a later ruling is one place.

| Item | Built in | Switch in the build |
|---|---|---|
| P-7b | S1, S6 | `CreateModel::step1_details` and `HEIR1_WAIT_SENTENCE`; `cards::preset_card`'s `spoken` |
| P-14 | S3, S7, S8 | `create::refusal::lead_of` and the `LEAD_*` texts; `CORRECT_AT_STEP` |
| P-15 | S4, S8 | `MintedView` and `CreateModel::todo`; the `MintedSection` component in `ui/round/create.slint`; `minted::placeholder_legend` |
| P-16 | S4, S8 | `create::texts::SAVE_DEFAULT_NAME`, `KEEP_COPY_TEXT`, `SAVED_TO`; `CreateModel::save_dialog_path`, `saved_to` |
| P-17 | S5, S9 | `create::kits::read`, `CreateModel::step5`; the `Step5` and `KitCardView` components |
| P-18d | S3, S7, S8, S9 | the `MintSummaryCard` component (no block, its Copy); `create-who-can-spend`, `create-todo` blocks; `KitCardView` (no block but the notes) |
| P-20 | S1 | `refugium_view::mr_panel::legend_line`'s `Create` and `Minted` arms |
| P-22 | S3, S7 | `create::summary` (`MintSummary`, `key_record_cell`) and `CreateModel::mint_summary` |
| P-23 | S1, S6, S8, S9 | `create::Disclosure`, `CreateModel::details_open` / `toggle_details`; the `DetailsButton` component |
| P-24 | S8 | the order of `Step4`'s parts under the Minted section in `ui/round/create.slint` |
| D24-E34 (1) | S1, S5, S6 | `create::texts::HEIR1_WAIT_SENTENCE` |
| D24-E34 (2) | S5, S9 | `create::texts::CARD_MARK` |
| D24-E34 (3) | S9 | `KitCardView`'s tile row (the bag, then the seed tiles) |
| D24-E34 (4) | S5, S9 | `kits::KitCard.spoken`; `KitCardView`'s `accessible-role` and `accessible-description` |
| D24-E34 (5) | S7 | `MintSummaryCard`'s cell `Text`s |
| D24-E34 (6) | S3 | `create::summary`'s heir lines (`HEIR_NO_MODE`) |
| D24-E34 (7) | S4 | `create::minted::todo_line` |
| D24-E34 (8) | S9 | the tag `Text` in `KitCardView` (`Theme.body`) |
| D24-E34 (9) | S8 | `CreateScreen`'s `changed CreateBridge.minted-count` handler (`to-step-top()`) |

## Readings adopted (cited; not choices)

- **R-1** (FOLLOWUPS `walk2-pr3-spec-r1-deferred-minors` M-4, adopted by the brief): step 5's
  per-kit "Show this kit's notes" keeps its state **by the kit's token**: after a re-Mint that
  changes the kits, a card takes the state of the kit with its token, and a kit with a new token
  starts closed. `Disclosure::KitNotes(String)`. Rows `create_disclosures_state`,
  `create_step5_disclosures_on_screen`.
- **R-2** A disclosure is not one of "steps 1 to 3's inputs" (D23-3 STOP 8): it changes nothing
  a call sends, so it stays enabled while a Mint runs, and toggling it is no change (no
  generation move, no card cleared). Rows `create_disclosures_state`,
  `create_step1_details_on_screen`.
- **R-3** D24-E33 (19)'s rule ("In mr's text shown in Plex Mono, "Δ" … is shown and copied as
  "∆"") covers every Plex Mono display of mr's text this PR adds: a kit's notes, a plain kit's
  lines, the closing checklist and mr's other plate lines each pass through
  `mr_panel::for_mono` (at mr 922027fe none of these lines holds "Δ": the plan gate's font
  check reads them). Row `create_step5_disclosures_on_screen`.
- **R-4** A refused Mint's lead is read from the setup as it is when shown (seat names and row
  titles of the current setup): "a line naming a seat or token this setup does not have matches
  no row". Row `mint_refusal_lead`.
- **R-5** Step 3 has one "Show details" (the path call's result, whichever it is); step 4 has
  three, each its own state: a code 1 or 2 result's before Minted, the Minted section's, and
  "This Mint was refused"'s ("its own "Show details""). Rows `create_disclosures_state`,
  `create_remint_refused_on_screen`.
- **R-6** The placeholder legend's words are exactly the words its lines list (`KEY_1`,
  `KEY_2`, never `KEY_3`): "A word not listed has no line." Row `minted_placeholder_legend`.
- **R-7** Step 5's bar Save is step 4's "Save as text file…": the same dialog, replace question,
  gate and "Saved to" (§8.3 "The action bar"); the bar's primary button that saves sends
  `bar-primary-to` −1. Rows `create_action_bar`, `create_step5_bar_save_on_screen`.

## Open points, decided by D24-E34

The plan's author found these points open in the spec; spec erratum D24-E34 decides each
(PROVISIONAL owed-to-brian, FOLLOWUPS `walk2-fix-provisional` lines "OP-n [PR 3, …]"; record
`design/agent-reports/walk2-pr3-plan-decide.md`). Each line names the item, the steps that
build it and the rows that test it. A point found during the build that is not here is a STOP.

- **OP-1** → D24-E34 (1) (S1, S5, S6; FOLLOWUPS `walk2-pr3-spec-r2-deferred-minors` N-1, closed
  by it): `HEIR1_WAIT_SENTENCE` is "Heir 1's wait is 65,535 blocks (`older(65535)`): "<W>" as Refugium writes it, rounded down, and "about 410 days" as mr writes it; at 9 minutes per block it is 409.6 days.", filled with `<W>`: its inner double quotes and its
  backticks are shown, "(§5.4)" is not. Rows `step1_details_lines`,
  `create_pr3_texts_are_the_specs`, `create_step1_details_on_screen`.
- **OP-2** → D24-E34 (2) (S5, S9): `CARD_MARK` is "◊" (U+25CA), Cinzel 700 20 px; the concept's
  U+25C8 is in no shipped face (the plan gate measures both). Rows `step5_kit_cards_example`,
  `create_pr3_texts_are_the_specs`, `create_step5_kits_on_screen`.
- **OP-3** → D24-E34 (3) (S9): in a sealed kit the bag (the card tile, then the key tiles) stands
  first and the seed tiles after it, in mr's order, their tops level with the tiles in the bag.
  Row `create_step5_kits_on_screen`.
- **OP-4** → D24-E34 (4) (S5, S9): a kit card is a `groupbox`, its accessible label its title,
  its description `KitCard.spoken` (the role line, "SEALED" or the no-card line, and the count
  line, joined by `"\n"`; empty on a plain "Kit" card), no Tab stop itself. Rows
  `step5_kit_cards_example`, `step5_kit_cards_executor`, `step5_read_kits_rules`,
  `create_step5_kits_on_screen`.
- **OP-5** → D24-E34 (5) (S7): "What Mint makes"' Seat, Seed and Held by cells and the Key
  record cells "not yet" and "mk1 plate" are Plex Sans 14 px 400 `text` (the glance card's
  cells); the fingerprint Plex Mono 14 px `text`, "entered (mr reads it at Mint)" the hint role.
  Row `create_step4_summary_on_screen`.
- **OP-6** → D24-E34 (6) (S3): `HeirCard::Executor(None)` gives "<row title>'s card: no way of
  keeping it is chosen (step 2)", as a mode naming a row no longer an Executor. Row
  `mint_summary_heir_modes`.
- **OP-7** → D24-E34 (7) (S4): a seat line whose `<j>` is no seat of the setup, or whose letter
  no kit holds, is its own to-do, verbatim. Row `minted_todo_list`.
- **OP-8** → D24-E34 (8) (S9): the "SEALED" tag is Plex Sans (`Theme.body`). Rows
  `create_step5_kits_on_screen`, `round_type_roles`.
- **OP-9** → D24-E34 (9) (S8): a Mint that gives Minted calls `to-step-top()`: the step's first
  line at the top of the view, the stacked rail out of view on a narrow window. Row
  `create_minted_section_on_screen`.

**Deferred minors not adopted** (each built as the spec writes it; none is a STOP; they stay
open for Brian in FOLLOWUPS): `walk2-pr3-spec-r1-deferred-minors` M-1 (`classic`'s heir line),
M-2 (the placeholder legend's closing claim omits `X`, `I`, `N`), M-3 (step 5 shows no legend for
its notes' placeholders), M-5 (secret-handling class: "Keep a copy"'s "no seed, no passphrase"),
the r1 ungraded concern (row 4's reason line); `walk2-pr3-spec-r2-deferred-minors` M-1 (stale
`create.rs` and `kitrun.rs` cites: the build reads the real code), M-2 (the Minted `--set-id`
legend says "(in the kit notes)"), M-3 (re-grade of r1 M-1), M-4 (row 3's remedy). r1 M-4 is
R-1; r2 N-1 is OP-1 (closed by D24-E34 (1)).

## Names, crates and seams (fixed here, not by the implementer)

*refugium-view, `mr_panel`.*
- `LegendContext` gains `Create` (Create's steps 3 and 4 before Minted: step 3's path call, a
  code 1 or 2 Mint, "This Mint was refused"); `Minted` now reads Create's Minted lines
  (§4.1.1 "Create's legend lines" [D24-E29]). `legend_line` arms: `("--keys", Create)` "`--keys`
  is the Key record field of each seat at step 3."; `("--seat-check", Create)` "`--seat-check`:
  Create does not ask for it."; `("--digest", Create)` "`--digest`: Create does not ask for
  it."; `Create`'s `--set-id`, `--seeds` and `mr repair` as `Default`'s; `("--keys", Minted)`
  "`--keys` (in the kit notes): the mk1 plates or key records each holder gives `mr` at their
  own kit."; `("--seat-check", Minted)` "`--seat-check` (in the kit notes): the seat-check values
  each holder's kit notes give."; `("--digest", Minted)` "`--digest` (in the kit notes): this
  card's digest, shown above as Card digest."; `("--set-id", Minted)` "`--set-id` (in the kit
  notes): this card's set id, shown above as Set id."; `Minted`'s `--seeds` unchanged; `mr
  repair` as `Default`'s. `Default` and `Restore` unchanged.

*refugium-view, `create`.*
- `texts.rs` gains, each a `pub const` holding the spec's text verbatim (templates keep the
  spec's placeholders, filled with `crate::wizard::texts::fill`): `SHOW_DETAILS` ("Show
  details"), `HIDE_DETAILS` ("Hide details"), `STEP1_DETAILS_LINE` ("<mr's name>: <mr's
  description>"), `HEIR1_WAIT_SENTENCE` (D24-E34 (1): "Heir 1's wait is 65,535 blocks (`older(65535)`): "<W>" as Refugium writes it, rounded down, and "about 410 days" as mr writes it; at 9 minutes per block it is 409.6 days."); `PATH_SEE_DETAILS` ("Path: see Show details");
  `SUMMARY_TITLE` ("What Mint makes"), `SUMMARY_HEADERS: [&str; 4]` (["Seat", "Seed", "Held
  by", "Key record"]), `KEY_NOT_YET` ("not yet"), `KEY_MK1` ("mk1 plate"), `KEY_ENTERED`
  ("entered (mr reads it at Mint)"), `HEIR_SEALED`, `HEIR_OPEN`, `HEIR_EXECUTOR`,
  `HEIR_NO_MODE`, `SUMMARY_KITS` ("Mint makes one card (mr1) and the kit notes of each person at
  step 2: <k> kits."), `SUMMARY_COPY_SPOKEN` ("Copy What Mint makes"); `MINT_REFUSED` ("mr
  refused to mint this card."), `LEAD_WRONG_PATH`, `LEAD_ONE_SEED_TWO_LETTERS`,
  `LEAD_TWO_SEEDS_ONE_LETTER`, `LEAD_SAME_SEED`, `LEAD_UNUSED_LETTER` (the five rows' leads),
  `CORRECT_AT_STEP` ("Correct it at step <n>, then press Mint again."); `MINTED_HEADLINE`
  ("Card minted"), `SET_LINE` ("Set <set id>, minted at block <h>."), `WHO_CAN_SPEND` ("Who
  can spend, and when"), `TODO_TITLE` ("To do before the first deposit"), `TODO_SAVE`,
  `TODO_SEAT`, `TODO_ENGRAVE`, `TODO_SPOKEN` ("To do: "), `KEEP_COPY_TITLE` ("Keep a copy"),
  `KEEP_COPY_TEXT`, `SAVED_TO` ("Saved to <path>."), `PLACEHOLDER_INTRO`, `PLACEHOLDER_LINES:
  [(&[&str], &str); 12]` (each line with its words, in the legend's order); `PLATES_TO_ENGRAVE`
  ("Plates to engrave: <total>"), `KIT_TITLE` ("<row title>'s kit"), `KIT_PLAIN_TITLE`
  ("Kit"), `KIT_ROLE_LINE` ("<role> · <token> in mr's text"), `SEALED_TAG` ("SEALED"),
  `NO_CARD_LINE` ("The card and this heir's key plates are in <the Executor row's title>'s
  kit."), `SHOW_KIT_NOTES` ("Show this kit's notes"), `HIDE_KIT_NOTES` ("Hide this kit's
  notes"), `CHECKLIST_SENTENCE` ("Before the first deposit, every item of the closing checklist
  must be done."), `SHOW_CHECKLIST` ("Show the closing checklist"), `HIDE_CHECKLIST` ("Hide the
  closing checklist"), `SHOW_OTHER_LINES` ("Show mr's other plate lines"), `HIDE_OTHER_LINES`
  ("Hide mr's other plate lines"), `END_NOTE` ("Create ends here in this version: engraving,
  the closing sitting, signer registration and the first address are not part of it."),
  `TILE_KINDS: [&str; 3]` (["MR1", "MS1", "MK1"]), `CARD_MARK` ("◊", U+25CA: D24-E34 (2)); and
  `WALK2_PR3_SPEC: &[(&str, &str)]`, every one of these as (its § and name, its text), which `create_pr3_texts_are_the_specs` reads.
  `SAVE_DEFAULT_NAME` becomes "kit-notes-<set id>.txt". `PATH_HEADING` (S6 GREEN),
  `MINTED_TEXT` (S8 GREEN), `KITS_HEADING` and `CHECKLIST_HEADING` (S9 GREEN) are deleted, each
  with the screen that shows it, and `CreateModel::texts()` drops them.
- `cards.rs`: `PresetCard` keeps `description` (the card no longer shows it from S6;
  `step1_details` reads `TEMPLATE_PRESETS`); `spoken` is the blurb, each line's `text` and
  the `heir_note` when there is one, joined by `"\n"` (§8.3 "Step 1's cards" [D24-E20]).
- New `create/summary.rs`: `pub struct MintSummary { pub title: String, pub lines:
  Vec<cards::CardLine>, pub rows: Vec<SummaryRow>, pub heirs: Vec<String>, pub kits: String,
  pub copy_text: String }`, `pub struct SummaryRow { pub seat: String, pub seed: String, pub
  held_by: String, pub key_record: String, pub key_kind: KeyKind }`, `pub enum KeyKind {
  Fingerprint, Mk1Plate, Entered, NotYet }`, `pub fn key_record_cell(record: Option<&str>) ->
  (String, KeyKind)` (`record` the text after the field's `@<j>=`), `pub fn kits_sentence(k:
  usize) -> String` ("1 kit" when `k` is 1). An heir whose mode is `HeirCard::Executor(None)`
  gets `HEIR_NO_MODE`'s line, as a mode naming a row no longer an Executor (D24-E34 (6)).
- New `create/refusal.rs`: `pub struct Lead { pub text: String, pub step: Option<u8> }` with
  `pub fn reason(&self) -> String` (`CORRECT_AT_STEP` filled with `step`, else
  `mr_panel::REFUSED_REASON`); `pub fn lead_of(model: &CreateModel, shown: &Shown) ->
  Option<Lead>` (`None` unless `shown.state()` is `CallState::Refused`; R-4).
- New `create/minted.rs`: `pub fn who_can_spend(preset: &str, dating: Dating) -> Vec<String>`;
  `pub fn is_set_end(line: &str) -> bool` (§8.3's pattern, anchored at both ends); `pub fn
  placeholder_legend(text: &str) -> Vec<&'static str>` (R-6); `pub fn todo_line(line: &str,
  seat_names: &[String], holders: &dyn Fn(char) -> String) -> String` (the line itself when
  `seat_names` has no seat `<j>` or `holders(<L>)` is empty: D24-E34 (7)).
- New `create/kits.rs`: `pub struct KitContext { pub titles: Vec<(String, String)>, pub
  seat_names: Vec<String>, pub seat_letters: Vec<Option<char>> }` (token, row title);
  `pub struct Kits { pub total: Option<String>, pub cards: Vec<KitCard>, pub other_lines:
  Vec<String> }`; `pub struct KitCard { pub token: String, pub title: String, pub plates:
  String, pub role_line: String, pub tiles: Vec<Tile>, pub sealed: bool, pub no_card_line:
  Option<String>, pub count_line: String, pub notes: Vec<String>, pub plain: bool, pub spoken:
  String }` (`spoken` the accessible description of D24-E34 (4): the role line, then "SEALED" or
  the no-card line, then the count line, joined by `"\n"`; empty on a plain card); `pub struct Tile { pub kind: TileKind, pub mark: String }`; `pub enum TileKind {
  Card, Seed, Key }`; `pub fn read(plate_lines: &[String], ctx: &KitContext) -> Kits`.
- `run.rs`: `Called` gains `pub(crate) tip: Option<Tip>`, the request's tip (`run_mint`: the
  job's `run.tip()`; `run_path_call`: the session tip).
- `mod.rs`: `pub enum Disclosure { Step1, Step3, Step4Result, Minted, Refused, KitNotes(String),
  Checklist, OtherLines }` (`Clone, Debug, PartialEq, Eq, PartialOrd, Ord`);
  `CreateModel::details_open(&self, d: &Disclosure) -> bool`, `toggle_details(&mut self, d:
  Disclosure)` (a private `open_details: BTreeSet<Disclosure>`; no call, no change: R-2);
  `step1_details(&self) -> Vec<String>`; `PathLine::Paths { line: String, panel: Panel, legend:
  Vec<&'static str> }` (the heading field goes; `legend` is the panel's, `LegendContext::Create`)
  and `PathLine::Other`'s `legend` the `Create` context's; `SeatBlock` gains `pub see_details:
  bool`; `mint_summary(&self, dating: Dating) -> Option<MintSummary>` (`None` while Minted);
  `MintedView` gains `pub tip: Tip`, `pub set_line: String`, `pub
  who_can_spend: Vec<String>`, `pub warnings: Vec<String>`, `pub placeholders: Vec<&'static
  str>` (its `legend` the `Minted` context's) and loses `amber` at S8 GREEN; `todo(&self) -> Vec<String>`; `saved_to(&self) ->
  Option<String>` (the "Saved to <path>." text); `mints_minted(&self) -> u64` (counts Mints that
  gave a card: the screen's scroll trigger; it scrolls to where a step opens, D24-E34 (9)); `save_dialog_path(&self, home: &Path) ->
  Option<PathBuf>` (`None` with no card); `step5(&self) -> Option<Step5>` with `pub struct
  Step5 { pub total: Option<String>, pub cards: Vec<kits::KitCard>, pub mk_note: &'static str,
  pub checklist: Vec<String>, pub other_lines: Vec<String>, pub end_note: &'static str }` (its
  old `tokens`, `kits` and `note` stay until S9 GREEN); `action_bar` on step 5 (S9): `primary` "Save as text file…" (`opens: None`), enabled and reason
  by `save_gate()` (R-7).

*mr-gui.*
- `ui/round/parts.slint`: new `DetailsButton` (an `IceButton` in a left-aligned
  `HorizontalLayout`, `expandable: true`, `expanded: root.open`; `in property <bool> open`, `in
  property <string> show-label: "Show details"`, `in property <string> hide-label: "Hide
  details"`; its label `root.open ? root.hide-label : root.show-label`; `callback toggled`);
  each use site draws its content with `if <open>:` after it (no `@children` in a
  conditional). `SelectableNotice` gains `in property <string> spoken` (its input's accessible
  label when not empty).
- `ui/round/create.slint` structs: `CrPreset` loses `description`; `CrSeat` gains
  `see-details: bool`; new `CrSummaryRow` (`seat`, `seed`, `held-by`, `key-record`,
  `key-kind: int`: 0 fingerprint, 1 mk1 plate, 2 entered, 3 not yet), `CrTile` (`kind: int` 0
  card, 1 seed, 2 key; `label`, `mark`), `CrKit` (`token`, `title`, `plates`, `role-line`,
  `tiles: [CrTile]`, `sealed`, `no-card-line`, `count-line`, `notes` (one block's text),
  `notes-open`, `plain`, `spoken`). `CreateBridge` gains `step1-details: [string]`,
  `step1-details-open`, `step3-details-open`, `result-details-open`, `minted-details-open`,
  `refused-details-open`, `checklist-open`, `other-lines-open`; `summary-shown`,
  `summary-preset`, `summary-lines: [CrCardLine]`, `summary-rows: [CrSummaryRow]`,
  `summary-heirs: [string]`, `summary-kits`, `summary-copy`; `mint-lead` (the plain lead notice
  before Minted), `refused-mint-lead`; `set-line`, `who-can-spend` (one block's text), `todos:
  [string]`, `warnings: [string]`, `keep-copy-text`, `saved-to`, `placeholder-legend:
  [string]`, `minted-count: int`; `plates-total`, `kit-cards: [CrKit]`, `checklist-sentence`,
  `other-lines-text`, `has-other-lines`, `end-note`; callbacks `toggle-details(string)` (keys
  "step1", "step3", "result", "minted", "refused", "checklist", "other", "kit:<token>") and
  `copy-summary()`. It loses `minted-text`, `amber`, `path-legend`, `tokens`, `tokens-text`,
  `kits`, `kits-text`, `kits-heading`, `checklist-heading`. `path-text` keeps mr's line in state
  1 (no element draws it outside the panel); `path-panel` is set in states 1 and 2.
  `bar-primary-to`: −1 for step 5's Save (R-7).
- Components: `Step1` ends with a `DetailsButton` and, open, one `Muted` per
  `step1-details` line. `KeySeatBlock` shows `PATH_SEE_DETAILS` in a `Muted` when its
  `see-details` (no `SelectableText`). `Step3` drops `create-paths` and the path heading; under
  the seat blocks (and, for another result, its heading "Correct what mr names before the paths can be shown." and `create-path-lead` notices), while
  `path-state` is 1 or 2, a `DetailsButton` and, open, `MrPanel { view: path-panel }`.
  `MintSummaryCard` (the glance card's ground, border, radius and padding; its table in a plain
  `Rectangle` sized to its layout's preferred height, as `GlanceCard`'s; columns, with `w` the
  card's inner width: Seat `(w - 112px) * 2 / 5.4`, Seed 64 px, Held by `(w - 112px) * 2 / 5.4`,
  Key record `(w - 112px) * 1.4 / 5.4`, 16 px apart, each cell `wrap: word-wrap`; an
  `IceButton` "Copy" spoken `SUMMARY_COPY_SPOKEN`, `copy-summary()`; the Seat, Seed and Held by
  cells and the Key record cells of kinds 1 and 3 Plex Sans `body-min` 400 `Theme.text`, kind 0
  Plex Mono `body-min` `Theme.text`, kind 2 a `Muted`: D24-E34 (5)). `MintedSection` (the
  headline `HorizontalLayout` of a 16 px `Icon` `WizIcons.check` stroke `Theme.ice` and a
  `SectionTitle`; `create-set-line` `SelectableText` Plex Sans `body-size` `text`; the three
  values as today; `SectionTitle` "Who can spend, and when" and `create-who-can-spend`
  `SelectableText` Plex Sans `body-size`; `SectionTitle` "To do before the first deposit" and
  one `create-todo` `SelectableNotice` per to-do (icon `M12 5a7 7 0 1 1 0 14a7 7 0 1 1 0-14z`,
  `icon-color: Theme.control-edge`, `color: Theme.text`, `font-size: Theme.body-size`,
  `spoken: "To do: " + text`); one `create-warning` `SelectableNotice` per warning (amber,
  `body-min`); `SectionTitle` "Keep a copy", its text (a `Text`, Plex Sans `body-size`
  `text`), the two buttons and their reasons as today, then `create-saved-to` (a
  `SelectableNotice` with `WizIcons.check`, `icon-color: Theme.ice`, `color: Theme.text`,
  `font-size: Theme.body-size`) when `saved-to` is not empty; a `DetailsButton` and, open,
  `MrPanel { view: minted-panel }` then one `Muted` per `placeholder-legend` line). `Step4`'s
  order: before Minted the `StepHead`, `MintSummaryCard`, `FirstWordChecks`, `NodeOpener`,
  `MrWorking`, `create-job-text`, the consents, `create-guided-consent`, then the result part
  (`create-mint-lead`, `create-shown-lead` notices, the reason `Muted`, a `DetailsButton` and,
  open, `MrPanel`); on Minted the `StepHead`, `MintedSection`, `FirstWordChecks`, `NodeOpener`,
  `MrWorking`, `create-job-text`, the consents, `create-guided-consent`, then "This Mint was
  refused" (`SectionTitle`, `create-refused-mint-lead`, `create-refused-lead` notices, its
  reason `Muted`, its own `DetailsButton` and, open, `MrPanel`). `Step5`: `create-plate-total`
  (`SelectableText` Plex Sans `body-size`), the kit grid (a plain `Rectangle` holding the rows,
  as `Step1`'s cards: per row `max(1, min(3, floor((width + 16px) / 266px)))`, 16 px apart),
  `MK_ENCODE_NOTE` (`Muted`), `CHECKLIST_SENTENCE` (`Text`, body), a `DetailsButton` (its
  labels `SHOW_CHECKLIST` / `HIDE_CHECKLIST`) and, open, `create-checklist`; while
  `has-other-lines`, a `DetailsButton` (`SHOW_OTHER_LINES` / `HIDE_OTHER_LINES`) and, open,
  `create-other-lines`; `END_NOTE` (`Muted`); `create-step5-saved-to` as step 4's.
  `KitCardView` (`panel` ground, 1 px `line` border, radius 16 px, padding 20 px, 14 px
  between parts; the title line a `HorizontalLayout` of a `SectionTitle` (stretch 1) and the
  plate count (`Muted`, right-aligned); the role line `Muted`; the tiles in a plain `Rectangle`
  holding a `FlexboxLayout` (`spacing: 8px`, `alignment: start`), the `Rectangle`'s
  `min-height` the layout's preferred height, as `PillRow`; `PlateTile` 58 × 72 px, radius
  6 px, `@linear-gradient(135deg, …)` grounds, kind text Plex Mono 12 px letter spacing
  0.96 px, mark Cinzel 700 20 px, both `#1D2A3C`, `accessible-role: none`; a sealed kit's bag:
  a `VerticalLayout` of the "SEALED" `Text` (12 px 600, letter spacing 0.72 px,
  `Theme.heir`, `Theme.body`: D24-E34 (8)) over a `Rectangle` (2 px `Theme.heir` border, radius 10 px,
  padding 6 px) holding the card and key tiles, first in the tile row, then the seed tiles, their
  tops level with the bag's tiles (D24-E34 (3)); the card's `Rectangle` `accessible-role: groupbox`,
  `accessible-label` its title, `accessible-description` its `spoken`, no focus of its own
  (D24-E34 (4)); the no-card line and count line `Muted`; a `DetailsButton`
  (`SHOW_KIT_NOTES` / `HIDE_KIT_NOTES`) and, open, `create-kit-notes` (`SelectableText`, Plex
  Mono); a plain kit: title "Kit" and `create-plain-kit` (`SelectableText`, Plex Mono) only).
  `CreateScreen`: `changed CreateBridge.minted-count => { root.to-step-top(); }` (D24-E34 (9)).
- `create_round.rs`: `set_texts` sets `keep-copy-text`, `checklist-sentence`, `end-note`;
  `refresh` fills every new property; `toggle-details` maps its key to a `Disclosure` and calls
  `toggle_details` (no `editable` check: R-2); `copy-summary` runs `RoundBridge.copy` with
  `summary-copy`; the bar's `bar-primary-to` −1 on step 5 opens the save dialog as
  `open-save`; `open-save` uses `save_dialog_path(&home)` (`None`: nothing opens);
  `panel_view` for the path panel and both refusal panels with `LegendContext::Create`, the
  minted panel with `LegendContext::Minted`; every Plex Mono mr text through
  `mr_panel::for_mono` (R-3).

**Test seams.** Nothing reaches a real node, clipboard or config folder.
- *The model.* `crates/refugium-view/tests/create_round.rs` keeps its `Recorder` (the real
  `api::create`, or a queued `Fake`), `connected(..)`, `mint`, `mint_at` and `example()`; the
  pure rules are tested on their functions (`summary::key_record_cell`, `minted::who_can_spend`,
  `minted::is_set_end`, `minted::placeholder_legend`, `minted::todo_line`, `kits::read` with a
  `KitContext`), every other row through the model on real mr runs.
- *Dating.* `who_can_spend` and `mint_summary` take a `Dating`: the rows give
  `Dating::Live(Tip { height: 327_424, time: 1_792_634_352 })` and `Dating::Unknown`.
- *The clipboard.* `create_step4_summary_on_screen` installs a recording clipboard with
  `mr_gui::round_fields::install(&app, ..)` after the shell's, as PR 2's
  `create_step2_glance_on_screen` does.
- *Disclosures on screen.* Rows open a disclosure by pressing its button where one is on
  screen, else with `CreateBridge`'s `invoke_toggle_details(<key>)`. The tour (`round_screens.rs`)
  opens disclosures as fixture rule F-2 says.
- *"Path: see Show details" on screen.* Real mr's line names every seat, so the row sets the
  `see-details` field of a row of `CreateBridge.seats` (`slint::Model::set_row_data`) and
  pumps once before reading.
- *Stubs at RED.* A RED commit adds each new function, type, field, bridge property and
  callback its rows name, with a body that returns the type's default (empty, `None`, `false`,
  0) and a callback that does nothing, so every row compiles and fails on its assertion. A
  compile failure is not an accepted RED.

## Existing tests it contradicts

The plan's greps, re-run by `scripts/plan-walk2-pr3-check.py` on the tree (counts are hits per
file); each listed file follows its rule. A test is deleted only where a named new row replaces
it. No golden changes.

- grep `Export each seat's key at this path`, in `crates`
- grep `create-paths`, in `crates/mr-gui`
- grep `get_path_legend`, in `crates/mr-gui/tests`
- grep `KEYS_LEGEND`, in `crates/refugium-view/tests/create_round.rs crates/mr-gui/tests/create_round_behaviour.rs`
- grep `MINTED_TEXT`, in `crates`
- grep `exist only on this screen`, in `crates`
- grep `create-minted-text`, in `crates/mr-gui`
- grep `create-amber`, in `crates/mr-gui`
- grep `.amber`, in `crates/refugium-view/tests/create_round.rs`
- grep `kit-notes.txt`, in `crates`
- grep `KITS_HEADING`, in `crates`
- grep `CHECKLIST_HEADING`, in `crates`
- grep `"Kits"`, in `crates/mr-gui/tests`
- grep `"Closing checklist"`, in `crates/mr-gui/tests`
- grep `create-plate-plan`, in `crates/mr-gui`
- grep `get_tokens`, in `crates/mr-gui/tests`
- grep `create-kits`, in `crates/mr-gui`
- grep `"What mr printed"`, in `crates/mr-gui/tests`
- grep `card.description`, in `crates/mr-gui/tests`
- grep `LegendContext::Minted`, in `crates`
- grep `copy_all_reach(&app, "Save as text file…")`, in `crates/mr-gui/tests`
- grep `step 5: Back only`, in `crates/mr-gui/tests`
- grep `assert_eq!(bar.primary, None);`, in `crates/refugium-view/tests`
- grep `create-checklist`, in `crates/mr-gui`
- grep `save_dialog_path(&`, in `crates/refugium-view/tests/create_round.rs crates/mr-gui/src/create_round.rs`
- grep `visit("Create step`, in `crates/mr-gui/tests`
- grep `b.get_amber()`, in `crates/mr-gui/tests/create_round_behaviour.rs`
- grep `s.tokens`, in `crates/refugium-view/tests`
- grep `c.description`, in `crates/refugium-view/tests`
- grep `Save as text file…`, in `crates/mr-gui/tests crates/refugium-view/tests`
- grep `"Copy all"`, in `crates/mr-gui/tests`
- grep `Print…`, in `crates/mr-gui/tests crates/refugium-view/tests`
- grep `"Card digest"`, in `crates/mr-gui/tests crates/refugium-view/tests`
- grep `create-shown-lead`, in `crates/mr-gui/tests`
- grep `create-refused-lead`, in `crates/mr-gui/tests`
- grep `create-path-lead`, in `crates/mr-gui/tests`

| File | Hits | Grep | Rule |
|---|---|---|---|
| `crates/mr-gui/tests/create_round_behaviour.rs` | 2 | G1 | S6 RED: `create_screens_render_model` (its step 3 part, row below) and `create_step3_page_on_screen` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G1 | S6 RED: `round_type_roles` (row below): the text leaves its section titles and its seen list |
| `crates/refugium-view/src/create/mod.rs` | 1 | G1 | S2 GREEN: `PathLine::Paths`' heading field goes |
| `crates/refugium-view/src/create/texts.rs` | 1 | G1 | S6 GREEN: `PATH_HEADING` deleted |
| `crates/refugium-view/tests/create_round.rs` | 1 | G1 | S2 RED: `create_step3_path_line` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G2 | S6 RED: `round_blocks_keep_their_look` (`LOOKS_S5B`'s `create-paths` row, two hits) and `round_screens_selectable_blocks` (its expected block, one hit) (rows below) |
| `crates/mr-gui/ui/round/create.slint` | 1 | G2 | S6 GREEN: gone |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 2 | G3 | S6 RED: `fold_r1_i3_path_line_once_synced` (row below) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 3 | G4 | S6 RED: `fold_r1_i3_path_line_once_synced`'s `KEYS_LEGEND` becomes the `Create` `--keys` line (row below) |
| `crates/refugium-view/tests/create_round.rs` | 3 | G4 | S2 RED: `stop_5_wrong_path_refusal_no_keys_legend` (row below) |
| `crates/refugium-view/src/create/mod.rs` | 1 | G5 | S8 GREEN: `texts()` drops it |
| `crates/refugium-view/src/create/texts.rs` | 1 | G5 | S8 GREEN: deleted |
| `crates/refugium-view/tests/create_round.rs` | 1 | G5 | S4 RED: `create_step4_minted` (row below) |
| `crates/mr-gui/src/create_round.rs` | 1 | G5 | S8 GREEN: `set_minted_text` goes with the property |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G6 | S8 RED: `create_screens_render_model`'s step 4 part (row below) |
| `crates/refugium-view/src/create/texts.rs` | 1 | G6 | S8 GREEN: deleted with `MINTED_TEXT` |
| `crates/refugium-view/tests/create_round.rs` | 1 | G6 | S4 RED: `create_step4_minted` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G7 | S8 RED: `round_blocks_keep_their_look` (its `LOOKS_S5B` row, two hits) and `round_screens_selectable_blocks` (its expected block, one hit) (rows below) |
| `crates/mr-gui/ui/round/create.slint` | 1 | G7 | S8 GREEN: gone |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G8 | S8 RED: `round_blocks_keep_their_look` (its `LOOKS_S5B` row, two hits) and `round_screens_selectable_blocks` (its expected block, one hit) (rows below) |
| `crates/mr-gui/ui/round/create.slint` | 1 | G8 | S8 GREEN: gone |
| `crates/refugium-view/tests/create_round.rs` | 4 | G9 | S4 RED: `create_step4_typed_letter_amber` (row below) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 3 | G10 | S4 RED: `create_print_button` (row below); `ratify_item_34_save_dialog_waits_guided_text` unchanged (its path is a scratch file it names) |
| `crates/refugium-view/src/create/mod.rs` | 1 | G10 | S4 GREEN: the doc comment of `save_dialog_path` |
| `crates/refugium-view/src/create/texts.rs` | 1 | G10 | S4 GREEN: `SAVE_DEFAULT_NAME` "kit-notes-<set id>.txt" |
| `crates/refugium-view/tests/create_round.rs` | 5 | G10 | S4 RED: `create_step4_save_text_file` (row below); `stop_7_save_dialog_texts` unchanged (`replace_question` of a path it names) |
| `crates/mr-gui/src/create_round.rs` | 1 | G11 | S9 GREEN: gone with `kits-heading` |
| `crates/refugium-view/src/create/mod.rs` | 1 | G11 | S9 GREEN: `texts()` drops it |
| `crates/refugium-view/src/create/texts.rs` | 1 | G11 | S9 GREEN: deleted |
| `crates/refugium-view/tests/create_round.rs` | 1 | G11 | S9 RED: `create_step5_kits` (row below) |
| `crates/mr-gui/src/create_round.rs` | 1 | G12 | S9 GREEN: gone with `checklist-heading` |
| `crates/refugium-view/src/create/mod.rs` | 1 | G12 | S9 GREEN: `texts()` drops it |
| `crates/refugium-view/src/create/texts.rs` | 1 | G12 | S9 GREEN: deleted |
| `crates/refugium-view/tests/create_round.rs` | 1 | G12 | S9 RED: `create_step5_closing_checklist` (row below) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G13 | S9 RED: `create_screens_render_model`'s step 5 part (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G13 | S9 RED: `round_type_roles` (row below) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G14 | S9 RED: `create_screens_render_model`'s step 5 part (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G14 | S9 RED: `round_type_roles` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G15 | S9 RED: `round_blocks_keep_their_look` (its `LOOKS_S5B` row, two hits) and `round_screens_selectable_blocks` (its expected block, one hit) (rows below) |
| `crates/mr-gui/ui/round/create.slint` | 1 | G15 | S9 GREEN: gone |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G16 | S9 RED: `round_type_roles` (its "plate plan" look goes) and `round_screens_selectable_blocks` (`create-plate-plan`'s expected block goes) (rows below) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G17 | S9 RED: `round_blocks_keep_their_look` (its `LOOKS_S5B` row, two hits) and `round_screens_selectable_blocks` (its expected block, one hit) (rows below) |
| `crates/mr-gui/ui/round/create.slint` | 1 | G17 | S9 GREEN: gone (`create-kit-notes` per kit) |
| `crates/mr-gui/tests/common/mod.rs` | 1 | G18 | unchanged (a doc comment) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G18 | S8 RED: `create_screens_render_model`'s step 4 part presses Minted's "Show details" first (row below) |
| `crates/mr-gui/tests/restore_behaviour.rs` | 1 | G18 | unchanged (Restore's panel) |
| `crates/mr-gui/tests/round_fields.rs` | 1 | G18 | unchanged (the parts harness's panel) |
| `crates/mr-gui/tests/round_screens.rs` | 7 | G18 | S6 and S8 RED: `round_type_roles` (rows below: its section text, its doc comment and its seen list, five hits); the doc comments of `stops` and `mr_panel_widget_lines` unchanged |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G19 | S6 RED: `create_step1_cards_on_screen` (row below) |
| `crates/mr-gui/src/create_round.rs` | 1 | G20 | unchanged: the minted panel keeps `LegendContext::Minted` (its lines change at S1 GREEN) |
| `crates/refugium-view/src/create/mod.rs` | 1 | G20 | unchanged: `MintedView.legend`'s call |
| `crates/refugium-view/src/mr_panel.rs` | 1 | G20 | S1 GREEN: the `Minted` arms |
| `crates/refugium-view/tests/mr_panel.rs` | 1 | G20 | S1 RED: `legend_minted_seeds_variant` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G21 | S8 RED: `walk1_i1_save_by_tab_from_copy_all` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G22 | S9 RED: `create_action_bar_on_screen` (row below) |
| `crates/refugium-view/tests/create_round.rs` | 1 | G23 | S9 RED: `create_action_bar` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G24 | S9 RED: `round_screens_selectable_blocks` (its expected block, while open; row below); `round_blocks_keep_their_look`'s `create-checklist` row unchanged (two hits) |
| `crates/mr-gui/ui/round/create.slint` | 1 | G24 | S9 GREEN: under "Show the closing checklist" |
| `crates/mr-gui/src/create_round.rs` | 1 | G25 | S4 GREEN: `open-save` takes the `Option` |
| `crates/refugium-view/tests/create_round.rs` | 1 | G25 | S4 RED: `create_step4_save_text_file` (row below) |
| `crates/mr-gui/tests/round_screens.rs` | 7 | G26 | the tour: fixture rule F-2 (S6, S8, S9 RED) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G27 | S8 RED: `create_screens_render_model`'s step 4 part (row below) |
| `crates/refugium-view/tests/create_round.rs` | 1 | G28 | S9 RED: `create_step5_token_names` deleted (the `tokens` field goes at S9 GREEN) |
| `crates/refugium-view/tests/create_round.rs` | 1 | G29 | unchanged: `step1_preset_cards` (row below) keeps it (`PresetCard` keeps `description`) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 7 | G30 | S4 RED: `create_print_button` (row below); unchanged: `stop_2_save_waits_on_screen` and `ratify_item_34_guided_consent_text` (each its doc comment and its button), `ratify_item_34_save_dialog_waits_guided_text` and `create_step3_tick_keeps_card_on_screen`, each on step 4, whose one "Save as text file…" stays (under "Keep a copy") |
| `crates/mr-gui/tests/round_screens.rs` | 5 | G30 | S8 RED: `walk1_i1_save_by_tab_from_copy_all` (row below, two hits); unchanged: `tour`, `walk1_m3_disabled_buttons_accessible_state` and `walk1_n4_save_dialog_path_field_fills`, each pressing step 4's |
| `crates/refugium-view/tests/create_round.rs` | 1 | G30 | unchanged: `create_step4_minted`'s `SAVE_LABEL` |
| `crates/mr-gui/tests/round_fields.rs` | 1 | G31 | unchanged (the parts harness's panel) |
| `crates/mr-gui/tests/round_screens.rs` | 6 | G31 | unchanged: `copy_all_reach` and `tab_until` (their Create caller is rewritten at S8) |
| `crates/mr-gui/tests/atspi_state.rs` | 2 | G32 | unchanged: step 4's "Print…" stays, disabled |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 4 | G32 | S4 RED: `create_print_button` (row below; its "Print…" part unchanged); the constant's hit unchanged |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G32 | unchanged: `walk1_m3_disabled_buttons_accessible_state` |
| `crates/refugium-view/tests/create_round.rs` | 1 | G32 | unchanged: `create_step4_minted`'s `PRINT_LABEL` |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G33 | S8 RED: `create_screens_render_model` (row below; the label stays) |
| `crates/mr-gui/tests/restore_behaviour.rs` | 1 | G33 | unchanged (Restore's) |
| `crates/refugium-view/tests/create_round.rs` | 1 | G33 | unchanged: `create_step4_minted`'s `DIGEST_LABEL` |
| `crates/refugium-view/tests/restore_check.rs` | 1 | G33 | unchanged (Restore's) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G34 | S8 RED: `round_screens_selectable_blocks`' expected blocks gain `create-mint-lead` beside it (row below); `LOOKS_S5B`'s `create-shown-lead` row unchanged (two hits) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G35 | S8 RED: `round_screens_selectable_blocks`' expected blocks gain `create-refused-mint-lead` beside it (row below); `LOOKS_S5B`'s `create-refused-lead` row unchanged (two hits) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G36 | unchanged: the failure lines of another step 3 result stay outside the disclosure (`expected_blocks`' hit and `LOOKS_S5B`'s row) |

Rules for what the greps cannot list (each change is named in its RED commit's message):
- **F-1** (the tour's windows; S6 to S9 RED). Every test that walks `tour` is expected to pass
  at each GREEN with the content each step adds (see the last item of this list); the rows below
  rewrite `round_type_roles`, `round_screens_selectable_blocks` and `round_blocks_keep_their_look`
  where they list Create's looks or blocks; `round_screens_fonts` walks the new texts unchanged.
- **F-2** (the tour opens the disclosures; `round_screens.rs`'s `tour`). S6 RED: before
  `visit("Create step 1, Advanced", …)`, `c.invoke_toggle_details("step1".into())`; before
  `visit("Create step 3", …)`, `c.invoke_toggle_details("step3".into())`. S8 RED: before
  `visit("Create step 4, Minted", …)`, `c.invoke_toggle_details("minted".into())`. S9 RED:
  before `visit("Create step 5", …)`, `c.invoke_toggle_details("kit:creator".into())`,
  `("checklist")` and `("other")`. "Create step 1, Guided" and "Create step 4" keep every
  disclosure closed. Nothing else in `tour` changes.
- **F-3** (`refused_remint`, `round_screens.rs`): unchanged; from S8 its window shows the
  Minted section and "This Mint was refused" with both "Show details" closed.
- `round_screens_contrast`, `round_screens_min_target`, `round_screens_accessible_names`,
  `round_screens_keyboard`, `walk1_n1_steps_open_at_top`, `walk1_n2_not_reachable_text_once_on_the_page`,
  `walk1_n3_text_clear_of_buttons`, `walk1_n4_save_dialog_path_field_fills`,
  `walk1_n7_mint_reason_names_restores_card`, `walk1_n8_every_screen_fits_minimum_window`,
  `walk1_i1_watch_by_tab_from_copy_all`, `walk1_i1_panel_text_and_icons`,
  `mr_panel_widget_lines`, `round_fields_take_seed_rule`, `create_step4_first_words_on_screen`,
  `create_step3_tick_keeps_card_on_screen`, `stop_2_save_waits_on_screen`,
  `ratify_item_34_guided_consent_text`, `ratify_item_34_save_dialog_waits_guided_text`,
  `create_close_question_unsaved`, `stop_8_inputs_disabled_during_mint`,
  `create_step3_path_line_other_result`, `create_step4_wrong_path_refusal`,
  `create_step4_minted_seeds_legend`, `create_remint_failure_keeps_card`,
  `stop_3_refused_panel_goes`, `stop_2_untick_keeps_card_save_waits`, `tests/fonts.rs`,
  `tests/screenshots.rs`, `tests/wizard_*.rs` and every Restore, Balance, Receive and Send test
  are expected to pass unchanged. If one fails, the implementer reports which assertion and
  STOPs; it does not loosen it. A test the builder must change that this section does not list
  is a STOP.

## Steps

Each step: its RED commit (the rows, failing; the rewritten tests), then its GREEN commit (code
until every row of the step and the whole suite pass). The filter line runs exactly the step's
rows; the phase-close count is the number of rows in the step's tables, and a short or empty
count is a FAIL. A row's **Catches** cell names the wrong implementation its values are chosen
to fail on; for the pure rules, `scripts/plan-walk2-pr3-check.py` runs a model of each named
mutant (its tag in parentheses) against the row's values (part "mutants"). Every other named
mutant, in a Catches cell or a "Build mutants" list, has a line in
`design/PLAN_walk2_pr3-witnesses.tsv` naming the part of the row's Expected that shows the
element the mutant changes (part "witnesses"). For the screen rows, the step's "Build mutants"
list is run by the implementer at GREEN in a scratch copy (never committed): each mutant applied
alone, the row run, the failing assertion line quoted in the GREEN commit message.

### S1. Legend lines, step 1's details, the disclosures: the model (D24-E20, D24-E29)

Cites R-1, R-2 and D24-E34 (1). Spec: §4.1.1 "Showing an `Outcome`", "\"Show details\"", "Where mr
names a flag", "Create's legend lines"; §8 (the plain summary paragraph); §8.3 "Step 1's cards"
(the description sentence), "Step 1's details".

RED, `crates/refugium-view/tests/mr_panel.rs` and `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `legend_create_lines` | Create's lines before Minted | `legend("--keys --seat-check --digest --set-id --seeds mr repair", LegendContext::Create)` is exactly ["`--keys` is the Key record field of each seat at step 3.", "`--seat-check`: Create does not ask for it.", "`--digest`: Create does not ask for it.", "`--set-id`: this version does not ask for it.", "`--seeds`: Refugium never takes a seed on this computer (D13); give the seat's mk1 plate or key record instead.", "`mr repair`: not part of this version: re-read the string from the steel and type it again."]; `legend("x --keys y", Create)` is ["`--keys` is the Key record field of each seat at step 3."]; `Default`'s six lines unchanged | (create-as-default) Create's `--keys` "is the field Plates and key records."; (create-seat-check-default) "`--seat-check` is the field Seat checks." on Create; (create-seeds-minted) the Minted `--seeds` line before Minted |
| `legend_minted_lines` | Create's lines on Minted | `legend("--keys --seat-check --digest --set-id --seeds mr repair", LegendContext::Minted)` is exactly ["`--keys` (in the kit notes): the mk1 plates or key records each holder gives `mr` at their own kit.", "`--seat-check` (in the kit notes): the seat-check values each holder's kit notes give.", "`--digest` (in the kit notes): this card's digest, shown above as Card digest.", "`--set-id` (in the kit notes): this card's set id, shown above as Set id.", the Minted `--seeds` line ("`--seeds` (in the kit notes): a check each holder runs …"), the `mr repair` line]; `Restore`'s lines unchanged | (minted-keys-default) "`--keys` is the field Plates and key records." on Minted; (minted-set-id-default) "`--set-id`: this version does not ask for it." on Minted; (minted-digest-create) "`--digest`: Create does not ask for it." on Minted |
| `legend_minted_seeds_variant` | (rewritten) the Minted `--keys` line | its panel's `legend(Minted)` is ["`--keys` (in the kit notes): the mk1 plates or key records each holder gives `mr` at their own kit.", the Minted `--seeds` line]; the `Default` assertion unchanged | |
| `step1_details_lines` | "Step 1's details": one line per offered preset, then heir 1's sentence | `CreateModel::new()` (Guided): `step1_details()` is ["owner-heir: the owner spends any time, the heir after the epoch deadline", "2of3-heir: 2-of-3, or the heir after the deadline", "3of5-2heirs: 3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline", `HEIR1_WAIT_SENTENCE`]; after `set_level(Level::Advanced)`: 7 lines, the presets in the order owner-heir, owner-heir-tr, 2of3-heir, 2of3-heir-tr, 3of5-2heirs, 3of5-2heirs-tr, each "<name>: <its TEMPLATE_PRESETS description>", then `HEIR1_WAIT_SENTENCE` filled, exactly "Heir 1's wait is 65,535 blocks (`older(65535)`): "409 days" as Refugium writes it, rounded down, and "about 410 days" as mr writes it; at 9 minutes per block it is 409.6 days." (D24-E34 (1)) | (no-tr-lines) Advanced's lines without the `-tr` forms; (sentence-first) the sentence before the lines; (title-not-name) "Owner and heir: …" in place of mr's name; (section-ref-shown) the sentence holding "(§5.4)"; (marks-dropped) the sentence without its inner quotes and backticks |
| `step1_preset_cards` | (rewritten) a card's spoken description without mr's | each `spoken` loses its last line: `owner-heir` with `Dating::Unknown` "One seed for you, one for your heir. Simple, and a good first setup.\nYou: any time\nYour heir: from block 1,260,000"; `3of5-2heirs` "Five key holders, and two heirs with different waits.\nAny 3 of 5 keys: any time\nHeir 1 alone: 409 days after each deposit\nHeir 2 alone: from block 1,260,000\nHeir 1's wait starts again with each deposit: the key holders must move each deposit within 409 days, or heir 1 can spend it."; `description` unchanged (`PresetCard` keeps it; the card stops showing it at S6); titles, lines and heir notes unchanged | (spoken-with-description) mr's description still the last line |
| `create_disclosures_state` | "Each disclosure is closed when Refugium starts, keeps its own state for the session … and makes no call"; R-1, R-2, R-5 | `CreateModel::new()`: `details_open` false for `Step1`, `Step3`, `Step4Result`, `Minted`, `Refused`, `KitNotes("creator")`, `Checklist`, `OtherLines`; `toggle_details(Step3)` → `Step3` true, every other false; again → false; with `Step3` and `Minted` open: `choose_preset("2of3-heir")` (a step 1 change), `open_step(1)` → both still open; `example()` minted on `connected(..)` with `Minted` open, then Ben renamed "Bo" (the card cleared) and Mint again → `Minted` still open; `KitNotes("heir1")` opened, then Eve added as Executor, Ben's mode `HeirCard::Executor(Some(eve))`, both records typed again (the added row cleared them) and Mint again → `KitNotes("heir1")` still open, `KitNotes("helper1")` false; `toggle_details` on a Minted card → `minted()` kept, `step_open(5)` true, no `api::create` call (the `Recorder`'s calls unchanged); a Mint begun (`begin_mint`), `toggle_details(Step1)`, then `finish_mint` with its result → Minted (not dropped as a changed input) | (shared-state) one state for every disclosure: `Step3` opening `Minted`; (closed-on-change) `Step3` closed by the step 1 change; (kit-reset-on-remint) every kit's state reset when a Mint gives a card; (toggle-is-change) the Minted card cleared by a toggle |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=legend_create_lines) | test(=legend_minted_lines) | test(=legend_minted_seeds_variant) | test(=step1_details_lines) | test(=step1_preset_cards) | test(=create_disclosures_state)'` (6 rows).

GREEN: `mr_panel`'s contexts; `Disclosure`, `details_open`, `toggle_details`,
`step1_details`, `spoken` without mr's description (mr-gui's `ShapeCard` still draws
`description` until S6 GREEN).
Commits: `RED(S1): legend lines, step 1's details, disclosures`; `GREEN(S1): legend lines,
step 1's details, disclosures`.

### S2. Step 3's model (D24-E20, D24-E29)

Spec: §8.3 "The path for each seat" (from "Step 3 shows, after its intro"), §4.1.1 "Create's
legend lines".

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `step3_path_line_panel` | step 3's "Show details" holds every line the path call printed, then its legend | `example()` on a Synced node (`connected(..)`) after `open_step3` on the real mr: `path_line` is `PathLine::Paths { line, panel, legend }`; `line` begins "mr: create needs a key for every seat:"; `panel.lines()` are, in order, "template preset owner-heir, in the stored numbering: wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))", the line beginning "privacy: every preset's lock is `after(1260000)`", a line beginning "tip = ", and `line` (4 lines); `legend` is ["`--keys` is the Key record field of each seat at step 3."] | (line-only-panel) the panel holding mr's line alone; (default-legend) "`--keys` is the field Plates and key records." |
| `step3_path_see_details` | "while mr's line is shown but does not hold "typed @<j> at ", the block shows "Path: see Show details"" | `owner_heir()` with `api.fake(Fake::Refused("create needs a key for every seat: --keys @j=KEY …, typed @0 at m/270028'/1'/0'; `mr` never generates a seed"))`, `open_step3` on a Synced node: `seat_blocks(node)` seat 0 `path` "m/270028'/1'/0'", `see_details` false; seat 1 `path` `None`, `see_details` true; the real mr's line (no fake): both paths given, both `see_details` false; the node then Node not reachable: both `None`, both false; a result `Fake::Refused("x")`: both `None`, both false | (hint-while-waiting) `see_details` true while the node is not Synced; (hint-on-other) `see_details` true on another result; (hint-always) `see_details` on seat 0 too |
| `create_step3_path_line` | (rewritten) no heading; Create's legend | its `PathLine::Paths { heading, line, legend }` match becomes `PathLine::Paths { line, legend, .. }`; the heading assertion goes; `legend` is ["`--keys` is the Key record field of each seat at step 3."]; the rest unchanged | |
| `stop_5_wrong_path_refusal_no_keys_legend` | (rewritten) Create's `--keys` line | `KEYS_LEGEND` becomes "`--keys` is the Key record field of each seat at step 3."; its last assertion reads `legend(LegendContext::Create)`; the rest unchanged | |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=step3_path_line_panel) | test(=step3_path_see_details) | test(=create_step3_path_line) | test(=stop_5_wrong_path_refusal_no_keys_legend)'` (4 rows).

GREEN: `PathLine`, `SeatBlock.see_details`, `run::Called.tip`. Until S6 GREEN the screen keeps
its step 3 as before: `PATH_HEADING` stays, and the controller sets `path-heading` to it and
`path-legend` to `mr_panel::legend(&line, LegendContext::Default)` in state 1. Commits: `RED(S2): step
3's model`; `GREEN(S2): step 3's model` (item 3 closes at S6).

### S3. Step 4 before Mint: the summary and the refusal's lead, the model (D24-E25, D24-E26)

Cites R-4 and D24-E34 (6). Spec: §8.3 "The summary before Mint", "What step 4 shows from the
`Outcome`" (code 1 and its table), "Tokens, not names".

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `mint_summary_example` | "What Mint makes": items 1 to 5 | `example()`, `mint_summary(Dating::Unknown)`: `title` "Owner and heir"; `lines` "You: any time" (`heir` false), "Your heir: from block 1,260,000" (`heir` true); `rows` ("Owner", "B", "Ann", "9a6a2580", `Fingerprint`) and ("Heir", "P", "Ben", "5d388376", `Fingerprint`); `heirs` ["Ben's card: sealed in a bag in their kit"]; `kits` "Mint makes one card (mr1) and the kit notes of each person at step 2: 2 kits."; `copy_text` exactly "What Mint makes\nOwner and heir\nYou: any time\nYour heir: from block 1,260,000\nOwner: seed B; held by Ann; key record 9a6a2580\nHeir: seed P; held by Ben; key record 5d388376\nBen's card: sealed in a bag in their kit\nMint makes one card (mr1) and the kit notes of each person at step 2: 2 kits."; with `Dating::Live(Tip { height: 327_424, time: 1_792_634_352 })` the heir line "Your heir: from block 1,260,000, about Oct 2042"; `owner_heir()` (no record): both Key record cells "not yet"; minted on `connected(..)` → `None`; Ben renamed "Bo" (the card cleared) → `Some`, its heir line "Bo's card: sealed in a bag in their kit"; no `api::create` call made by `mint_summary` | (copy-no-title) the copy without its first line; (summary-while-minted) `Some` while Minted; (heir-line-token) "heir1's card: …" |
| `mint_summary_key_record_cell` | the Key record column, from the record's text only | `summary::key_record_cell`: `Some("[9a6a2580/270028h/1h/0h]tpubDCCa6we…")` → ("9a6a2580", `Fingerprint`); `Some("[9A6A2580]tpubDCCa6we…")` → ("9a6a2580", `Fingerprint`); `Some("[9a6a258/270028h]tpubDCCa6we…")` → ("entered (mr reads it at Mint)", `Entered`); `Some("[9a6a25801/270028h]tpubDCCa6we…")` → `Entered`; `Some("[9g6a2580/270028h]tpubDCCa6we…")` → `Entered`; `Some("tpubDCCa6we…")` → `Entered`; `Some("MK1 QXYZ")` → ("mk1 plate", `Mk1Plate`); `Some("mk1qxyz")` → `Mk1Plate`; `None` → ("not yet", `NotYet`); through the model: seat 0's field refused (a `vpub…` key) → "not yet"; seat 0's field holding `PLATE0` (an mk1 plate) → "mk1 plate" | (upper-kept) "9A6A2580"; (slash-only) "[9A6A2580]…" → entered; (mk1-lower-only) "MK1 QXYZ" → entered; (hex-any-length) "9a6a258" taken |
| `mint_summary_heir_modes` | item 3's lines; item 4's count | `example()` with Eve added, role Executor, name "Eve", and `set_heir_card(ben, HeirCard::Executor(Some(eve)))`: `heirs` ["Ben's card: kept by Eve"], `kits` "… at step 2: 3 kits."; `HeirCard::Open` → "Ben's card: open in their kit"; Executor(Some(eve)) and Eve then takes the Co-signer role → "Ben's card: no way of keeping it is chosen (step 2)"; Eve removed → the same text; a one-row setup (`owner-heir`, Ann the Creator holding B and P, seats B, P) → `heirs` [], `kits` "Mint makes one card (mr1) and the kit notes of each person at step 2: 1 kit."; `HeirCard::Executor(None)` → "Ben's card: no way of keeping it is chosen (step 2)" (D24-E34 (6)) | (executor-row-token) "kept by helper1"; (one-kits) "1 kits"; (mode-fallback-sealed) "sealed in a bag" for the lost mode; (none-no-line) no line for the heir whose mode names no row; (none-kept-by-blank) "Ben's card: kept by " with no title |
| `mint_refusal_lead` | code 1's lead, its five rows and their step | on `example()` (seats Owner and Heir; Ann `creator`, Ben `heir1`), `refusal::lead_of(&m, &Shown::new(1, Panel::new("", "", "mr: <L>\n")))` for each `<L>`: "seat @0: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; seat @1: record 2 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; see \"If a seat's key is in doubt\" in `mr --help`" → text "mr refused to mint this card. Owner, Heir: the key record is not at the seat's path. Export each again from its seed's hardware wallet, at the path step 3 shows for its seat, and paste it there.", step 3, `reason()` "Correct it at step 3, then press Mint again."; "seat @1: record 2 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; it is the same key as typed @0's: one key fills one seat; give each seat its own key; see …" → "mr refused to mint this card. Heir: the key record is not at the seat's path. …", step 3; "seats @0 and @1: equal master fingerprints need one letter, not B and C" → "mr refused to mint this card. The key records for Owner and Heir come from one seed (they have the same master fingerprint), but step 2 gives the two seats different seeds, B and C. Paste each seat's key record from the hardware wallet that holds that seat's own seed. If one seed is meant to fill both seats, choose it for both at step 2 (Advanced).", step 3; "seat @0 and seat @1 are two different seeds with letter B: make a new seed for one of them with a free letter; an heir holding both could not tell them apart" → "mr refused to mint this card. Owner and Heir both have seed B at step 2, but their key records come from two different seeds. Choose another seed for one of them at step 2.", step 2; "seats @0 and @1 hold one seed (equal master fingerprints) inside one `thresh`: one seed then supplies several of the signatures the path requires, so the quorum is weaker than it looks; pass `--same-seed` to accept" → "mr refused to mint this card. One seed fills Owner and Heir, which sign together, so the quorum is weaker than it looks. Choose another seed for one of them at step 2, or, in Advanced, tick `--same-seed` above to accept it.", step 2; "role heir1 lists seed O, which no seat of this card uses and no bundle entry names; the seats of this card use letters B, P: …" → "mr refused to mint this card. Ben (heir1)'s kit lists seed O, but no seat uses seed O. Choose seed O for a seat at step 2, or untick it.", step 2; "create refused (constructed)" → "mr refused to mint this card.", step `None`, `reason()` "mr refused: correct what its text names, then try again."; "seat @5: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/5'" → no row; "role heir9 lists seed O, which no seat of this card uses" → no row; two failure lines, "create refused (constructed)" then row 3's → row 3's lead; two failure lines, row 5's then row 3's → row 5's lead; a code 2 `Shown` → `None` | (last-match) the last matching line's row; (seat-not-in-setup) the @5 line matched with an empty seat name; (reason-kept) §4.1.1's reason beside a matching row; (first-line-only) only the first failure line read |
| `mint_refusal_lead_on_mint` | the lead on a first Mint and on "This Mint was refused" | `owner_heir()` with seat 0's field `REC1` without its `@1=` and seat 1's `REC0` without its `@0=` (records swapped), minted on the real mr: `lead_of(&m, m.mint_shown().unwrap())` text begins "mr refused to mint this card. Owner, Heir: the key record is not at the seat's path.", step 3; `same_seed_fixture("2of3-heir")` minted (refused: mr names `--same-seed`) → its lead "mr refused to mint this card. One seed fills Key 1 of 3 and Key 2 of 3, which sign together, so the quorum is weaker than it looks. Choose another seed for one of them at step 2, or, in Advanced, tick `--same-seed` above to accept it.", step 2; the consent ticked (Minted), unticked, Mint again → `refused()` `Some`, `lead_of(&m, m.refused().unwrap())` the same text and step, `minted()` kept | (lead-before-minted-only) no lead for "This Mint was refused" |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=mint_summary_example) | test(=mint_summary_key_record_cell) | test(=mint_summary_heir_modes) | test(=mint_refusal_lead) | test(=mint_refusal_lead_on_mint)'` (5 rows).

GREEN: `create/summary.rs`, `create/refusal.rs`, `mint_summary`, the texts. Commits:
`RED(S3): step 4's summary and lead`; `GREEN(S3): step 4's summary and lead` (items 4 and 5
close at S7 and S8).

### S4. The Minted section and the save: the model (D24-E27)

Cites D24-E34 (7). Spec: §8.3 "Minted's seat lines", "What step 4 shows from the `Outcome`" (code 0
with a card, items 1 to 7, the placeholder legend, the re-Mint paragraph), "Gating this round"
(the close question).

RED, `crates/refugium-view/tests/create_round.rs` and `crates/mr-gui/tests/create_round_behaviour.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `minted_set_line_and_tip` | the set line's `<h>` and `<D>`, kept with the card | `example()` minted at `TIP` (324,700 / 1,790,985,704) on `connected(100)`: `minted().set_line` "Set c28a084c0fcb06a1, minted at block 324,700."; `who_can_spend` ["You: any time (Owner)", "Your heir: from block 1,260,000, about Oct 2042 (Heir)"] (dated at the Mint's tip, not the session tip at height 100); minted again at `Tip { blocks: 324_800, mediantime: 1_791_045_704 }` (the same card) → "Set c28a084c0fcb06a1, minted at block 324,800."; then a Mint at `Tip { blocks: 324_900, mediantime: 1_791_105_704 }` answered `Fake::Refused("x")` → `refused()` `Some`, the set line still "… minted at block 324,800.", `who_can_spend` and `todo()` unchanged | (session-tip) `<D>` dated at the session tip; (first-mint-tip) 324,700 kept after the second Mint; (refusal-moves-tip) the refused Mint's 324,900 |
| `minted_who_can_spend_rule` | "Who can spend, and when": step 1's lines with their seats | `minted::who_can_spend`: `owner-heir` at `Dating::Live(Tip { height: 327_424, time: 1_792_634_352 })` → ["You: any time (Owner)", "Your heir: from block 1,260,000, about Oct 2042 (Heir)"]; `2of3-heir`, `Dating::Unknown` → ["Any 2 of 3 keys: any time (Key 1 of 3, Key 2 of 3, Key 3 of 3)", "Your heir: from block 1,260,000 (Heir)"]; `3of5-2heirs`, `Dating::Unknown` → ["Any 3 of 5 keys: any time (Key 1 of 5, Key 2 of 5, Key 3 of 5, Key 4 of 5, Key 5 of 5)", "Heir 1 alone: 409 days after each deposit (Heir 1)", "Heir 2 alone: from block 1,260,000 (Heir 2)"]; `owner-heir-tr` as `owner-heir` | (no-seat-names) lines without " (…)"; (heir-covers-quorum) "Heir 1" naming the Key seats; (tr-none) empty for a `-tr` form |
| `minted_todo_list` | "To do before the first deposit" | `example()` minted: `todo()` is ["Save the card and its kit notes (Keep a copy, below): until you do, they exist only on this screen.", "Ann: check Owner (seed B) with your own seed, on your own offline computer. The command is in mr's text (Show details, below) and in step 5's closing checklist.", "Ben: check Heir (seed P) with your own seed, on your own offline computer. The command is in mr's text (Show details, below) and in step 5's closing checklist.", "Engrave the card and each kit's plates, and do every item of the closing checklist: step 5 shows both."]; after `save` to a scratch path → the first line gone (3 lines); `minted::todo_line("seat 0: letter B typed, not checked against a seed (block `avoid` … `cable`): …", ["Owner", "Heir"], B → "Ann, Ben")` → "Ann, Ben: check Owner (seed B) with your own seed, …"; `todo_line("seat 0: letter B typed, checked", …)` → the line itself; `todo_line("seat 5: letter B typed, not checked against a seed (block `avoid` … `cable`): …", ["Owner", "Heir"], B → "Ann, Ben")` → the line itself (D24-E34 (7)); seat 0's line with B → "" (no kit holds B) → the line itself | (save-line-kept) the save to-do after the save; (seat-number) "check seat 0"; (holders-token) "creator: check Owner …"; (unnamed-seat-blank) "Ann, Ben: check  (seed B) …" with no seat name; (no-holder-blank) ": check Owner (seed B) …" with no holder |
| `minted_warnings_set_end` | item 5: warnings, but mr's set-end line | `minted::is_set_end`: "warning: slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 9999)" true; "warning: slots 0-16 end at epoch 7,610 (height 499,988,960, ≈ after the year 9999)" true; "warning: slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 2099)" false; the first line plus " (again)" false; "warning: key @0 alone spends now" false; `example()` minted: `warnings` []; `example()` with `set_level(Level::Advanced)`, `choose_slot_table(SlotTable::Classic)`, its two records typed again, minted: `warnings` is one line, beginning "warning: `--preset classic` repeats rows on this template:" | (prefix-only) every "warning: slot" line taken as the set-end; (no-anchor) the line with trailing text taken; (set-end-kept) the set-end line in `warnings` |
| `minted_placeholder_legend` | the placeholder legend's rule | `minted::placeholder_legend`: on `example()`'s Minted panel text (`minted().panel.copy_all()`) → [`PLACEHOLDER_INTRO`, then the lines of MR1_CARD, NEW_CARD, SEEDS…, THEIR_KIT_PLATES…, KEY_1…, THEIR_KIT_SEAT_CHECKS, THEIR_KIT_SEAT_LINES, XPUB…, LANGUAGE, HEIGHT…, LEAD] (12 lines; no EXECUTOR_KIT_PLATES line) and `minted().placeholders` the same; "run MR1_CARD now" → [intro, the MR1_CARD line]; "LEAD then MR1_CARD" → [intro, the MR1_CARD line, the LEAD line]; "MR1_CARDS" → []; "XMR1_CARD" → []; "the lead" → []; "" → []; "EXECUTOR_KIT_SEAT_CHECKS" → [intro, the EXECUTOR_KIT_PLATES line]; "FP" → [intro, the XPUB line]; "KEY_3" → [] (R-6) | (substring) "MR1_CARDS" giving the MR1_CARD line; (text-order) the LEAD line before the MR1_CARD line; (intro-always) the intro with no word; (case-blind) "the lead" giving the LEAD line |
| `minted_save_name_and_saved_to` | the dialog's `kit-notes-<set id>.txt`; "Saved to <path>." | before Minted `save_dialog_path(home)` `None`; `example()` minted: `Some(home.join("kit-notes-c28a084c0fcb06a1.txt"))`; `saved_to()` `None`; `save(<scratch>/a.txt, false)` → `Saved`, `saved_to()` "Saved to <scratch>/a.txt."; `save(<scratch>/b.txt, false)` → "Saved to <scratch>/b.txt."; minted again at `TIP` (the same card) → kept; a Mint answered `Fake::Refused("x")` → kept; Ben renamed "Bo" (the card cleared) → `None` | (default-name) "kit-notes.txt"; (saved-to-kept-on-change) "Saved to" after the change; (first-path-kept) a.txt after the second save |
| `create_step4_minted` | (rewritten) no `MINTED_TEXT` | its `MINTED_TEXT` assertion goes; the rest unchanged | |
| `create_step4_typed_letter_amber` | (rewritten) the seat lines are to-dos, not amber | `v.amber` goes: `m.todo()[1]` and `[2]` are the Ann and Ben check lines of `minted_todo_list`; mr's two seat lines still in the panel | |
| `create_step4_save_text_file` | (rewritten) the dialog's name | `save_dialog_path(&home)` is `Some(home.join("kit-notes-c28a084c0fcb06a1.txt"))`; the path saved to that one; the rest unchanged | |
| `create_print_button` | (rewritten) the dialog's name (S4 GREEN opens the dialog at it) | the path field's value ends with "kit-notes-c28a084c0fcb06a1.txt"; the scratch path it saves to unchanged | |

Filter: `cargo nextest run --locked --workspace -E 'test(=minted_set_line_and_tip) | test(=minted_who_can_spend_rule) | test(=minted_todo_list) | test(=minted_warnings_set_end) | test(=minted_placeholder_legend) | test(=minted_save_name_and_saved_to) | test(=create_step4_minted) | test(=create_step4_typed_letter_amber) | test(=create_step4_save_text_file) | test(=create_print_button)'` (10 rows).

GREEN: `create/minted.rs`, `MintedView`'s new fields, `todo`, `saved_to`, `mints_minted`,
`save_dialog_path` (mr-gui's `open-save` takes its `Option`: the dialog opens at the new name
from here, hence `create_print_button` in this step); `MintedView.amber` and `MINTED_TEXT` stay
until S8 GREEN, which drops them with the screen that shows them. Commits: `RED(S4): the Minted section's model`;
`GREEN(S4): the Minted section's model` (items 6, 7 and 11 close at S8).

### S5. Step 5's model (D24-E28)

Cites D24-E34 (1), (2) and (4). Spec: §8.3 "What step 5 shows" (items 1 to 6, "Reading a kit", "A kit
card"), "Tokens, not names".

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `step5_kit_cards_example` | the kit cards of the example | `minted_example()`'s `step5()`: `total` "Plates to engrave: 6"; card 1: `token` "creator", `title` "Ann's kit", `plates` "3 plates", `role_line` "Creator · creator in mr's text", tiles `Card` "◊" (D24-E34 (2)), `Seed` "B", `Key` "P", `sealed` false, `no_card_line` `None`, `count_line` "3 plates: the card; seed plate B; key plate for Heir", `notes` mr's lines from "kit creator (creator):" to its last indented line, then "kit creator, ms1 plate of seed B: engrave letter B as a plain label next to this ms1 plate", the line beginning "kit creator, ms1 plate of seed B: to mint it", the line beginning "kit mk1 plate for seat @1: " (it ends "(kit creator)"); card 2: "Ben's kit", "3 plates", "Heir · heir1 in mr's text", tiles `Card`, `Seed` "P", `Key` "B", `sealed` true, `count_line` "3 plates: the card; seed plate P; key plate for Owner", its notes ending with the line beginning "kit mk1 plate for seat @0: "; `spoken` (D24-E34 (4)): card 1's "Creator · creator in mr's text\n3 plates: the card; seed plate B; key plate for Heir", card 2's "Heir · heir1 in mr's text\nSEALED\n3 plates: the card; seed plate P; key plate for Owner"; `other_lines` "2 kit mk1 plates + 0 extra plates", the line beginning "never store an mk1 plate", the line beginning "if this set replaces another", "spending cost of member (0, 0):", its three indented lines and "the policy has 2 keys" (8 lines); `checklist` as before; `mk_note` the `mk encode` note; `end_note` "Create ends here in this version: engraving, the closing sitting, signer registration and the first address are not part of it." | (key-mark-kit-seed) the key tile's mark the kit's own seed (B on Ann's kit); (count-seat-numbers) "key plate for @1"; (total-mk1-only) "Plates to engrave: 2"; (mk1-line-first-kit) seat @0's mk1 line in Ann's notes; (mark-unshipped) the card mark "◈"; (spoken-space-joined) the parts joined by " "; (spoken-no-tag) card 2's without "SEALED" |
| `step5_kit_cards_executor` | an executor-mode heir's kit and its executor's | `example()` with Eve (Executor, "Eve") and Ben's mode `HeirCard::Executor(Some(eve))`, both records typed again (the added row cleared them), minted: `total` "Plates to engrave: 7"; Ann's kit "3 plates", count "3 plates: the card; seed plate B; key plate for Heir"; Ben's kit `plates` "1 plate", tiles `Seed` "P" alone, `sealed` false, `no_card_line` "The card and this heir's key plates are in Eve's kit.", `count_line` "1 plate: seed plate P"; Eve's kit `title` "Eve's kit", `role_line` "Executor · helper1 in mr's text", tiles `Card`, `Key` "B", `Key` "P", `count_line` "3 plates: the card; key plates for Owner, Heir"; the line beginning "kit mk1 plate for seat @1: " (it ends "(kits creator, helper1: one plate each)") in both Ann's and Eve's notes; Ben's `spoken` "Heir · heir1 in mr's text\nThe card and this heir's key plates are in Eve's kit.\n1 plate: seed plate P" (D24-E34 (4)) | (plural-one) "1 plates"; (no-card-token) "in helper1's kit"; (mk1-shared-first-only) the shared line in Ann's notes alone; (spoken-no-card-line) Ben's `spoken` without the no-card line |
| `step5_read_kits_rules` | "Reading a kit", the plain card and the total, on constructed lines | `kits::read(lines, ctx)` with `ctx.titles` [("creator", "Ann"), ("heir1", "Ben")], seat names ["Owner", "Heir"], letters [B, P]: a kit "kit cosigner9 (co-signer):" with "  ms1 plates: seed C", "  mk1 plates: none", a later "kit cosigner9, ms1 plate of seed C: engrave letter C as a plain label next to this ms1 plate" and "1 kit mk1 plate + 0 extra plates" → a card `plain` true, `title` "Kit", no tiles, `spoken` "" (D24-E34 (4)), `notes` its first four lines; `total` `None` (a plain card); a kit "kit creator (creator):" with "  mk1 plates: none" and no `ms1 plates:` line → plain; with no "<k> kit mk1 plates + <e> extra plates" line → `total` `None`; one card "kit creator (creator):", "  ms1 plates: seed B", "  mk1 plates: seat @1" and the line "1 kit mk1 plate + 1 extra plate" → `total` "Plates to engrave: 4" (3 + 1); a later "kit creator: keep this" → in creator's notes; "kit mk1 plate for seat @0: `mk encode …` (kits creator, heir1: one plate each)" → in both kits' notes; "the policy has 2 keys" → `other_lines` | (plain-total-kept) a total with a plain card; (header-only-notes) the plain card without its later line; (colon-form-missed) "kit creator: keep this" in `other_lines`; (extra-ignored) "Plates to engrave: 3"; (plain-spoken-lines) the plain card's `spoken` its lines |
| `create_pr3_texts_are_the_specs` | every new text verbatim from the spec | `create::WALK2_PR3_SPEC` names every text constant of "Names" (`texts.rs`), `HEIR1_WAIT_SENTENCE` and `CARD_MARK` (D24-E34 (1), (2)) included; each text, its placeholders kept, occurs in `design/SPEC_ui_refugium_wallet.md` whitespace-normalised (the test file's `spec_folded()`), as `create_texts_are_the_specs` reads `WALK2_SPEC` | (text-typo) a text one character off the spec's, e.g. "Saved to <path>" without its full stop; (sentence-section-ref) `HEIR1_WAIT_SENTENCE` still holding "(§5.4)"; (mark-unshipped-const) `CARD_MARK` "◈" |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=step5_kit_cards_example) | test(=step5_kit_cards_executor) | test(=step5_read_kits_rules) | test(=create_pr3_texts_are_the_specs)'` (4 rows).

GREEN: `create/kits.rs`, `Step5`'s new fields (`total`, `cards`, `mk_note`, `other_lines`,
`end_note`); its old `tokens`, `kits` and `note`, and `KITS_HEADING` and `CHECKLIST_HEADING`,
stay until S9 GREEN, which drops them with the screen that shows them. Commits: `RED(S5): step
5's model`; `GREEN(S5): step 5's model` (items 8 and 12 close at S9).

### S6. Step 1's and step 3's screens, the disclosure button (D24-E20, D24-E29)

Cites R-2 and D24-E34 (1). Spec: §4.1.1 "\"Show details\""; §8.3 "Step 1's cards" (the description),
"Step 1's details", "The path for each seat" (the seat blocks' Path lines, "Show details", the
heading gone, another result). Fixture rule F-2's S6 part applies in this RED commit.

RED, `crates/mr-gui/tests/create_round_behaviour.rs` (the new rows, which use `open_create` and
`fill_steps_1_and_2`, and its rewritten rows) and `crates/mr-gui/tests/round_screens.rs` (its
rewritten rows):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step1_details_on_screen` | step 1's "Show details": closed at start, its lines, its place, no call | Create step 1, Guided: one button labelled "Show details", accessible role button, `accessible-expandable` true, `accessible-expanded` false; no text "owner-heir: the owner spends any time, the heir after the epoch deadline" on screen; pressed → labelled "Hide details", expanded true, the four lines of `step1_details` shown in order, each Plex Sans 14 px `text-muted`, the last one's text exactly `step1_details`' last, its inner quotes and backticks shown (D24-E34 (1)), the first one's top below the last `ShapeCard`'s bottom; Advanced → seven lines, the first below the slot table's last pill; pressed again → no line; opened, then steps 2 and 1 opened again → still open; no line held by a `TextInput` (not blocks); `RoundBridge.mr-running` stays 0 and the script gets no call by a press | |
| `create_step1_cards_on_screen` | (rewritten) no mr description on a card | its expected order loses `card.description`; no text of `TEMPLATE_PRESETS`' third fields inside a `ShapeCard`; each card's accessible description its `spoken` (S1's) | |
| `create_step3_details_on_screen` | step 3 with the panel under "Show details", the heading gone, the hint | Create step 3 (`fill_steps_1_and_2`, Synced): no text "Export each seat's key at this path" and no "What mr printed"; each seat block's Path line ("Path:" and `create-seat-path`); one "Show details" button, its top below Heir's key field and above "Other Refugium cards"; pressed → "What mr printed" (one `MrPanel`) whose lines' block holds the template line, the privacy line and mr's line, and under it the one legend line "`--keys` is the Key record field of each seat at step 3." (Plex Sans 14 px `text-muted`); seat 1's `CrSeat.see-details` set true (Test seams) → Heir's block shows "Path: see Show details" in Plex Sans 14 px `text-muted`, no `TextInput` holding it | |
| `create_step3_page_on_screen` | (rewritten) the step's order with the button | its tops list: "the paths' heading", "mr's line" and "the legend" go; "Show details" (the button's top) between Heir's key field and "Other Refugium cards"; the rest unchanged | |
| `fold_r1_i3_path_line_once_synced` | (rewritten) the line in the panel | before reading, `b.invoke_toggle_details("step3".into())` once (the state then holds for each case: one window per case opens it); `get_path_legend()` becomes `get_path_panel().legend`; `KEYS_LEGEND` "`--keys` is the Key record field of each seat at step 3."; `has_label(&app, &line)` unchanged (the panel's top notice holds the line) | |
| `create_screens_render_model` | (rewritten, step 3 part) | its step 3 part: no "Export each seat's key at this path"; `press(&app, "Show details")` before reading mr's line; the legend text "`--keys` is the Key record field of each seat at step 3."; steps 1, 2, 4 and 5 parts unchanged | |
| `round_screens_selectable_blocks` | (rewritten, step 3) | its expected blocks for Create step 3: no `create-paths`; with step 3's details open (F-2) the path panel's blocks (`panel_blocks(&c.get_path_panel(), …)`) in state 1 as in state 2; Step 1's details lines are no blocks | |
| `round_type_roles` | (rewritten, step 3) | its `section_texts` and its seen list lose "Export each seat's key at this path"; ("Create", "What mr printed") is also seen on Create step 3 with its details open (F-2); the rest unchanged | |
| `round_blocks_keep_their_look` | (rewritten, step 3) | `LOOKS_S5B`'s `create-paths` row goes; the rest unchanged | |

Build mutants (S6 GREEN): the step 1 lines drawn while closed
(`create_step1_details_on_screen`); the `DetailsButton` without `expandable`
(`create_step1_details_on_screen`); step 1's details above the cards
(`create_step1_details_on_screen`); `ShapeCard` still drawing `CrPreset.description`
(`create_step1_cards_on_screen`); step 3's `MrPanel` drawn outside the disclosure
(`create_step3_details_on_screen`); the path panel with `LegendContext::Default`
(`create_step3_details_on_screen`); "Path: see Show details" a `SelectableText`
(`create_step3_details_on_screen`); step 3's "Show details" above the seat blocks
(`create_step3_details_on_screen`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_step1_details_on_screen) | test(=create_step1_cards_on_screen) | test(=create_step3_details_on_screen) | test(=create_step3_page_on_screen) | test(=fold_r1_i3_path_line_once_synced) | test(=create_screens_render_model) | test(=round_screens_selectable_blocks) | test(=round_type_roles) | test(=round_blocks_keep_their_look)'` (9 rows).

Commits: `RED(S6): step 1's and step 3's screens`; `GREEN(S6): step 1's and step 3's
screens`, closes build impact 2 and 3.

### S7. Step 4 before Mint: the summary, the order, the lead on screen (D24-E25, D24-E26)

Cites D24-E34 (5). Spec: §8.3 "The summary before Mint" (items 1 to 5, its look, "not selectable
blocks", the order before Minted), "First-word checks" (its place), "What step 4 shows from the
`Outcome`" (code 1's parts, code 2).

RED, `crates/mr-gui/tests/create_round_behaviour.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step4_summary_on_screen` | "What Mint makes": its parts, look, columns, Copy, not blocks | Create step 4 (`fill_steps_1_and_2`, the example's records, Synced) at 1440 wide: "What Mint makes" (Cinzel 19 px 600) on a `Theme.panel` rectangle with a 1 px `Theme.line` border, radius 16 px; under it "Owner and heir" (Plex Sans 15 px 600), "You: any time" and the heir line as `mint_summary` gives it at the session tip ("Your heir: from block 1,260,000, about <month year>"; Plex Sans 14 px, each beside its 8 px dot); the headers "SEAT", "SEED", "HELD BY", "KEY RECORD" (12 px, letter spacing 1.44 px, `#8FA8C8`); the row "Owner", "B", "Ann", "9a6a2580" (the fingerprint Plex Mono 14 px `text`) and "Heir", "P", "Ben", "5d388376"; the column widths, with `w` the table's width: Seed 64 px, Seat and Held by `(w - 112) * 2 / 5.4`, Key record `(w - 112) * 1.4 / 5.4` (± 0.5 px); "Ben's card: sealed in a bag in their kit"; "Mint makes one card (mr1) and the kit notes of each person at step 2: 2 kits."; "Copy" (accessible label "Copy What Mint makes") puts `mint_summary`'s `copy_text` on the recording clipboard; no `TextInput` holds any of these texts; the Seat, Seed and Held by cells Plex Sans 14 px 400 `text`; Heir's key field emptied → its Key record cell "not yet", and Owner's holding "mk1qxyz" → "mk1 plate", each Plex Sans 14 px 400 `text` (D24-E34 (5)); after the Mint (Minted) no "What Mint makes" | |
| `create_step4_order_on_screen` | step 4's order before Minted; a refused Mint's lead, reason and "Show details" | Create step 4 with the records swapped (seat 0's field `REC1` without `@1=`, seat 1's `REC0` without `@0=`) and Mint pressed (code 1): top to bottom the `PageIntro`, "What Mint makes", the first-word text, the plain lead notice (a `SelectableNotice`, amber, 14 px, its text "mr refused to mint this card. Owner, Heir: the key record is not at the seat's path. Export each again from its seed's hardware wallet, at the path step 3 shows for its seat, and paste it there."), the failure line's notice (beginning "mr: seat @0: record 1 is at"), the reason "Correct it at step 3, then press Mint again." (Plex Sans 14 px `text-muted`, no `TextInput` holds it), a "Show details" button; no "What mr printed" until it is pressed, then one `MrPanel` under it whose legend lines are the `Create` context's (none of the Default `--keys` line); Mint enabled | |

Build mutants (S7 GREEN): `MintSummaryCard` shown while Minted (`create_step4_summary_on_screen`);
the Copy text without its title line (`create_step4_summary_on_screen`); the Seed column at the
2 : 2 : 1.4 share and Key record 64 px (`create_step4_summary_on_screen`); the fingerprint cell
Plex Sans (`create_step4_summary_on_screen`); the result part above "What Mint makes"
(`create_step4_order_on_screen`); the reason left as §4.1.1's
(`create_step4_order_on_screen`); the refusal panel outside its disclosure
(`create_step4_order_on_screen`); "not yet" in the hint role (`create_step4_summary_on_screen`);
"mk1 plate" in the hint role (`create_step4_summary_on_screen`); the Held by cells Plex Mono
(`create_step4_summary_on_screen`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_step4_summary_on_screen) | test(=create_step4_order_on_screen)'` (2 rows).

Commits: `RED(S7): step 4's summary and order`; `GREEN(S7): step 4's summary and order`,
closes build impact 4.

### S8. The Minted section and "This Mint was refused" on screen (D24-E26, D24-E27, D24-E29)

Cites R-5, R-6 and D24-E34 (9). Spec: §8.3 "What step 4 shows from the `Outcome`" (Minted items 1 to 7,
the order after the Minted section, the placeholder legend, the re-Mint paragraph), §4.1.1
"Create's legend lines" (Minted), §5.2's section-title row. Fixture rule F-2's S8 part applies in
this RED commit.

RED, `crates/mr-gui/tests/round_screens.rs` (the new rows, which use `minted_example()`,
`refused_remint()` and `app_with`) and `crates/mr-gui/tests/create_round_behaviour.rs` (its
rewritten rows):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_minted_section_on_screen` | Minted's items 1 to 7 in order, their looks and blocks; shown from the top | `minted_example()` at 1440 × 2400: top to bottom the 16 px `Icon` (`d` `M5 12l5 5 9-10`, stroke `Theme.ice`) left of "Card minted" (Cinzel 19 px), `create-set-line` "Set c28a084c0fcb06a1, minted at block 324,700." (Plex Sans 15 px `text`, a block), "Set id" and `create-set-id`, "Card digest" and `create-digest`, "Card" and `create-card`, "Who can spend, and when" (Cinzel 19 px), `create-who-can-spend` holding "You: any time (Owner)\nYour heir: from block 1,260,000, about Oct 2042 (Heir)" (Plex Sans 15 px, one block), "To do before the first deposit" (Cinzel 19 px), four `create-todo` blocks in `todo()`'s order, each with an `Icon` (`d` `M12 5a7 7 0 1 1 0 14a7 7 0 1 1 0-14z`, 14 px, stroke `Theme.control-edge`), its text Plex Sans 15 px `text`, its accessible label "To do: " and its text; no `create-warning` (the example's one warning is the set-end line) and no text "warning: slot 0 ends at epoch 7,610" outside the closed details; "Keep a copy" (Cinzel 19 px), its text "The file holds the card, every kit's notes and the public keys: …" (Plex Sans 15 px `text`, no `TextInput`), "Save as text file…", "Print…" (disabled) and the print reason; then "Show details" (closed: no "What mr printed"); then the first-word text; no text "This card and its kit notes exist only on this screen" anywhere; a second window at 1440 × 560: Create step 4 with the page scrolled to its end (`content-y` at its lowest, below 0), Mint pressed → the page's `content-y` back at the step's top (0 at this width); a third window at 565 × 560 (narrow: the rail stacked above the step), the same → the step's first line at the top of the view (`opens_at_top(&app, "Check, then mint the card")`), the rail out of view, `content-y` not 0 (D24-E34 (9)) | |
| `create_minted_details_on_screen` | Minted's "Show details": the panel, Create's Minted legend, the placeholder legend | `minted_example()`, Minted's "Show details" pressed: one `MrPanel`, under it the legend lines "`--keys` (in the kit notes): …", "`--seat-check` (in the kit notes): …", "`--digest` (in the kit notes): …", "`--set-id` (in the kit notes): …", "`--seeds` (in the kit notes): …" in that order, then `minted().placeholders`' 12 lines in order, each Plex Sans 14 px `text-muted`, no `TextInput` holding any; the first-word text below the last of them | |
| `create_minted_save_on_screen` | the dialog's name; "Saved to <path>."; the save to-do | `minted_example()`: "Save as text file…" → the dialog's path field value ends with "kit-notes-c28a084c0fcb06a1.txt"; a scratch path typed, "Save" → `create-saved-to` "Saved to <that path>." with an `Icon` `M5 12l5 5 9-10` stroke `Theme.ice`, Plex Sans 15 px `text`, under the two buttons; three `create-todo` blocks (the save line gone); step 5 shows the same text in `create-step5-saved-to`, last on the page | |
| `create_minted_warnings_on_screen` | item 5: a warning in amber, the set-end line only in the panel | Create in Advanced, slot table `classic`, the example's rows and records, minted: one `create-warning` (amber, 14 px, its icon) beginning "warning: `--preset classic` repeats rows on this template:", between the last `create-todo` and "Keep a copy"; no block or text outside the closed details begins "warning: slots 0-16 end at epoch" | |
| `create_remint_refused_on_screen` | "This Mint was refused" under the Minted section, its lead, reason and own "Show details" | `refused_remint()`: the Minted section first; "This Mint was refused" (Cinzel 19 px) below the `--same-seed` tick; under it `create-refused-mint-lead` "mr refused to mint this card. One seed fills Key 1 of 3 and Key 2 of 3, which sign together, so the quorum is weaker than it looks. Choose another seed for one of them at step 2, or, in Advanced, tick `--same-seed` above to accept it.", the failure line's notice, "Correct it at step 2, then press Mint again."; two "Show details" buttons, both closed; pressing the lower opens only it (one `MrPanel`, below "This Mint was refused") | |
| `walk1_i1_save_by_tab_from_copy_all` | (rewritten) Save is above the panel | Create's case: Minted's "Show details" opened; `tab_until(&app, "Save as text file…", 400)` reaches it with no "Copy all" before it and every ring in view, at each `WALK1_SIZES`; Restore's case unchanged | |
| `create_screens_render_model` | (rewritten, step 4 part) | its step 4 part: "What mr printed" read after `press(&app, "Show details")`; the `MINTED_TEXT` and `get_amber()` assertions go; the four to-do texts shown; steps 1 to 3 and 5 unchanged | |
| `round_type_roles` | (rewritten, step 4) | its `section_texts` gain "What Mint makes", "Card minted", "Who can spend, and when", "To do before the first deposit" and "Keep a copy"; its seen list: ("Create", "What mr printed") from Minted's open details (F-2), ("Create", "This Mint was refused"), ("Create", "Card minted"), ("Create", "What Mint makes"); every Create text's look also allows the to-do mark's text (Plex Sans 15 px `text`) and the fingerprint cell (Plex Mono 14 px `text`) | |
| `round_screens_selectable_blocks` | (rewritten, step 4) | its expected blocks for Create step 4 Minted: `create-set-line`, `create-set-id`, `create-digest`, `create-card`, `create-who-can-spend`, each `create-todo`, each `create-warning`, `create-saved-to` when shown, and the minted panel's blocks while Minted's details are open (F-2); before Minted with a code 1 result: `create-mint-lead`, each `create-shown-lead`, the panel's blocks when open; "This Mint was refused": `create-refused-mint-lead`, each `create-refused-lead`; no `create-amber`, no `create-minted-text` | |
| `round_blocks_keep_their_look` | (rewritten) the new blocks' looks | LOOKS rows: `create-set-line` and `create-who-can-spend` (`SelectableText`, `Theme.body`, `Theme.body-size`, `Theme.text`); `create-todo` (`SelectableNotice`, `Theme.body`, `Theme.body-size`, `Theme.text`); `create-warning`, `create-mint-lead`, `create-refused-mint-lead` (`SelectableNotice`, `Theme.body`, `Theme.body-min`, `Theme.amber`); `create-saved-to` (`SelectableNotice`, `Theme.body`, `Theme.body-size`, `Theme.text`); the rows `create-amber` and `create-minted-text` go | |

Build mutants (S8 GREEN): the to-do notices amber (`create_minted_section_on_screen`); the
Minted section below the first-word checks (`create_minted_section_on_screen`); the page left
where it was after a Mint (`create_minted_section_on_screen`); a to-do's accessible label without
"To do: " (`create_minted_section_on_screen`); the minted panel with `LegendContext::Default`
(`create_minted_details_on_screen`); the placeholder legend above the panel
(`create_minted_details_on_screen`); `save_dialog_path`'s old name
(`create_minted_save_on_screen`); "Saved to" shown before a save
(`create_minted_save_on_screen`); the set-end line kept among the warnings
(`create_minted_warnings_on_screen`); the warnings above the to-do list
(`create_minted_warnings_on_screen`); one state for both "Show details" of step 4
(`create_remint_refused_on_screen`); "This Mint was refused" above the consents
(`create_remint_refused_on_screen`); the page set to `content-y` 0 on a Mint
(`create_minted_section_on_screen`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_minted_section_on_screen) | test(=create_minted_details_on_screen) | test(=create_minted_save_on_screen) | test(=create_minted_warnings_on_screen) | test(=create_remint_refused_on_screen) | test(=walk1_i1_save_by_tab_from_copy_all) | test(=create_screens_render_model) | test(=round_type_roles) | test(=round_screens_selectable_blocks) | test(=round_blocks_keep_their_look)'` (10 rows).

Commits: `RED(S8): the Minted section on screen`; `GREEN(S8): the Minted section on screen`,
closes build impact 5, 6, 7, 9, 10 and 11.

### S9. Step 5's screen and the bar's Save (D24-E28)

Cites R-1, R-3, R-7 and D24-E34 (2), (3), (4) and (8). Spec: §8.3 "What step 5 shows" (items 1 to 6,
"A kit card"), "The action bar" (step 5), "Gating this round" (Save's gate), "Tokens, not
names", §5.2's section-title row (a kit card's title), §5.3 "Plates". Fixture rule F-2's S9
part applies in this RED commit; `create_step5_token_names` (refugium-view) is deleted in it (the
`tokens` field goes at S9 GREEN; `create_step5_kits_on_screen` shows no "creator: Ann").

RED, `crates/mr-gui/tests/round_screens.rs` (the new screen rows, which use `minted_example()`,
`refused_remint()` and `app_with`), `crates/mr-gui/tests/create_round_behaviour.rs` (its
rewritten row) and `crates/refugium-view/tests/create_round.rs` (the model rows):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step5_kits_on_screen` | step 5's items 1 to 6 in order; a kit card's parts, looks and blocks | `minted_example()`, step 5, at 1440 wide: under the intro `create-plate-total` "Plates to engrave: 6" (Plex Sans 15 px `text`, a block); two `KitCardView`s side by side (per row `floor((w + 16) / 266)`, 1 to 3, 16 px apart; also at 565 px wide, narrow, where the step's content is 525 px wide: two in a row), each `Theme.panel` with a 1 px `Theme.line` border, radius 16 px; Ann's: "Ann's kit" (Cinzel 19 px) and "3 plates" (Plex Sans 14 px `text-muted`) on one line, the count's right edge at the card's inner right (± 0.5 px); "Creator · creator in mr's text" (Plex Sans 14 px `text-muted`); three `PlateTile`s 58 × 72 px, 8 px apart, kinds "MR1", "MS1", "MK1" (Plex Mono 12 px, letter spacing 0.96 px, `#1D2A3C`), marks (Cinzel 700 20 px, `#1D2A3C`) "◊" (D24-E34 (2)), "B", "P"; "3 plates: the card; seed plate B; key plate for Heir" (Plex Sans 14 px `text-muted`); "Show this kit's notes" (closed); Ben's: "SEALED" (12 px 600, letter spacing 0.72 px, `Theme.heir`, Plex Sans: D24-E34 (8)) above a rectangle with a 2 px `Theme.heir` border, radius 10 px, holding the card and key tiles 6 px inside it, then the seed tile (MS1, "P") after the bag (D24-E34 (3)): its left edge 8 px right of the bag's outline (± 0.5 px), its top level with the card tile's (± 0.5 px); each card an element with accessible role `groupbox`, its accessible label its title and its accessible description its `spoken` (D24-E34 (4)), not a Tab stop; no tile and no text of a card's title, plate count, role line, tag, no-card line or count line is a `TextInput` or a Tab stop; under the cards the `mk encode` note (Plex Sans 14 px `text-muted`), "Before the first deposit, every item of the closing checklist must be done." (Plex Sans 15 px `text`, no `TextInput`), "Show the closing checklist", "Show mr's other plate lines", then the end note (Plex Sans 14 px `text-muted`) last; no text "creator: Ann", "Kits" or "Closing checklist" | |
| `create_step5_disclosures_on_screen` | each named disclosure, its own state; the notes one Plex Mono block | `minted_example()`, step 5: Ann's "Show this kit's notes" pressed → labelled "Hide this kit's notes", `create-kit-notes` (one `TextInput`, Plex Mono 14 px `text`) holding Ann's `notes` joined by line breaks, each through `for_mono` (R-3); Ben's still closed; "Show the closing checklist" → "Hide the closing checklist" and `create-checklist` holding the checklist; "Show mr's other plate lines" → `create-other-lines` holding its 8 lines; step 4 and step 5 opened again → the three still open, Ben's still closed | |
| `create_step5_executor_on_screen` | an executor-mode heir's card | Create with Eve (role Executor, name "Eve") and Ben's mode the executor pill naming Eve, the example's records, minted, step 5: "Plates to engrave: 7"; Ben's card "1 plate", one tile (MS1, "P"), "The card and this heir's key plates are in Eve's kit." (Plex Sans 14 px `text-muted`, no `TextInput`), "1 plate: seed plate P", no "SEALED"; Eve's card "Executor · helper1 in mr's text" | |
| `create_step5_bar_save_on_screen` | Save in step 5's bar | `minted_example()`, step 5: the `ActionBar`'s buttons "Back to Check and mint" (left) and "Save as text file…" (right, primary); pressing it opens the save dialog at "kit-notes-c28a084c0fcb06a1.txt"; no "Save as text file…" inside the page's `RoundPage` on step 5; `refused_remint()`'s card with the consent unticked, step 5: the bar's Save disabled, its accessible description and the bar's reason "Tick the consent again to save this card." | |
| `create_action_bar_on_screen` | (rewritten) step 5's bar | "step 5: Back only" becomes "step 5: Back and Save": the bar's buttons "Back to Check and mint" and "Save as text file…"; the rest unchanged | |
| `create_screens_render_model` | (rewritten, step 5 part) | its step 5 list: "Kits", "Closing checklist", "creator: Ann", "heir1: Ben" and "kit creator (creator):" go; "Plates to engrave: 6", "Ann's kit", "Ben's kit", "Creator · creator in mr's text", the `mk encode` note and "Show the closing checklist" come in; "closing checklist:" read after pressing "Show the closing checklist" | |
| `round_type_roles` | (rewritten, step 5) | the "plate plan" look and its `found` entry go; every Create text's look also allows the tile kind (Plex Mono 12 px 400, 0.96 px, `#1D2A3C`), the tile mark (Cinzel 700 20 px, `#1D2A3C`) and the tag (Plex Sans 12 px 600, 0.72 px, `Theme.heir`: D24-E34 (8)); its seen list gains ("Create", "Ann's kit"); "Kits" and "Closing checklist" leave its section texts and seen list | |
| `round_screens_selectable_blocks` | (rewritten, step 5) | its expected blocks for Create step 5: `create-plate-total`; with F-2's disclosures open, `create-kit-notes` (Ann's), `create-checklist`, `create-other-lines`; `create-step5-saved-to` when shown; no `create-plate-plan`, no `create-kits` | |
| `round_blocks_keep_their_look` | (rewritten, step 5) | `LOOKS_S5B` gains `create-plate-total` (`SelectableText`, `Theme.body`, `Theme.body-size`, `Theme.text`), `create-kit-notes`, `create-plain-kit` and `create-other-lines` (`SelectableText`, `Theme.mono`, `Theme.body-min`, `Theme.text`) and `create-step5-saved-to` (as `create-saved-to`); its `create-plate-plan` and `create-kits` rows go; `create-checklist`'s row unchanged | |
| `step5_bar_save_gate` | step 5's bar: Save, its gate and reason | `same_seed_fixture("2of3-heir")` minted under `--same-seed` (Advanced), `open_step(5)`: `action_bar(node).primary` is "Save as text file…", `opens` `None`, enabled, `reason` `None`; the consent unticked → primary disabled, reason "Tick the consent again to save this card."; `set_level(Level::Guided)` → reason "Switch to Advanced and tick the consent again to save this card." | (save-gate-ignored) Save enabled with the consent unticked; (guided-text-advanced) the Advanced text in Guided |
| `create_action_bar` | (rewritten) step 5's primary | its last part: on step 5, `bar.primary` is `Some(btn("Save as text file…", None, true))` and `bar.reason` `None`; the rest unchanged | |
| `create_step5_kits` | (rewritten) the kit lines in the cards' notes | `KITS_HEADING` goes; each line of `out[first..end]` that begins "kit " or two spaces is in some card's `notes` or in `other_lines` | |
| `create_step5_closing_checklist` | (rewritten) no heading | `CHECKLIST_HEADING` goes; the rest unchanged | |
| `create_step5_mk_encode_note` | (rewritten) the note's place | `s.note` becomes `s.mk_note`; the `mk encode` line is in a card's `notes` (`s.cards`), not `s.kits` | |

Build mutants (S9 GREEN): the plate count left of the title (`create_step5_kits_on_screen`);
tiles 44 × 44 px (`create_step5_kits_on_screen`); the bag without its tag
(`create_step5_kits_on_screen`); the tile kind text Plex Sans (`create_step5_kits_on_screen`);
266 px per card as 276 px (`create_step5_kits_on_screen`); one state for every kit's notes
(`create_step5_disclosures_on_screen`); the no-card line a `SelectableText`
(`create_step5_executor_on_screen`); Save drawn in the page, not the bar
(`create_step5_bar_save_on_screen`); the bar's Save enabled whatever the gate
(`create_step5_bar_save_on_screen`); `action_bar` giving step 5's Save no reason while it waits
(`step5_bar_save_gate`); the card mark "◈" (`create_step5_kits_on_screen`); the tag Plex Mono
(`create_step5_kits_on_screen`); the seed tile inside the bag (`create_step5_kits_on_screen`);
the seed tile before the bag (`create_step5_kits_on_screen`); the seed tile's top at the tag's
top (`create_step5_kits_on_screen`); the kit card's accessible role `text`
(`create_step5_kits_on_screen`).

Filter: `cargo nextest run --locked --workspace -E 'test(=create_step5_kits_on_screen) | test(=create_step5_disclosures_on_screen) | test(=create_step5_executor_on_screen) | test(=create_step5_bar_save_on_screen) | test(=create_action_bar_on_screen) | test(=create_screens_render_model) | test(=round_type_roles) | test(=round_screens_selectable_blocks) | test(=round_blocks_keep_their_look) | test(=step5_bar_save_gate) | test(=create_action_bar) | test(=create_step5_kits) | test(=create_step5_closing_checklist) | test(=create_step5_mk_encode_note)'` (14 rows).

GREEN also drops `Step5`'s `tokens`, `kits` and `note`, `KITS_HEADING` and
`CHECKLIST_HEADING`, and gives `action_bar` step 5's Save (R-7). Commits: `RED(S9): step 5's
screen`; `GREEN(S9): step 5's screen`, closes build impact 1, 8 and 12.

### S10. Close

No new rows. The whole gate (below) on the final head, `scripts/xvfb-tests.sh` and
`scripts/regtest.sh` on Core 31.1 and 26.0 (unchanged counts: no node behaviour changes);
`create_pr3_texts_are_the_specs` still passes with `HEIR1_WAIT_SENTENCE` and `CARD_MARK` (D24-E34 (1), (2)) among its texts;
FOLLOWUPS: every `walk2-pr3-build-impact` line closed with its GREEN sha. Commit: `FOLLOWUPS: walk-2 PR 3 build closes`. Then the mandatory whole-diff
adversarial review (`design/agent-reports/whole-diff-walk2-pr3.md`), dispatched by the
coordinator.

## Selectable blocks this PR adds and removes

Added (each a block by §5.5's rule, as the spec says): `create-mint-lead`,
`create-refused-mint-lead` (the plain lead, amber), `create-set-line`, `create-who-can-spend`,
`create-todo` (each, with its mark), `create-warning` (each, amber), `create-saved-to`,
`create-step5-saved-to`, `create-plate-total`, `create-kit-notes` (each open kit),
`create-plain-kit`, `create-other-lines`. Moved under a disclosure: `create-checklist`, every
Create panel's blocks. Removed: `create-paths`, `create-amber`, `create-minted-text`,
`create-plate-plan`, `create-kits`. Not blocks (the spec says so): step 1's details lines, the
"Show details" buttons, "Path: see Show details", "What Mint makes"' texts, the reason lines,
the headline, the section titles, "Keep a copy"'s text, the placeholder legend and legend lines,
a kit card's title, plate count, role line, tag, tiles, no-card line and count line, the
checklist sentence, the `mk encode` note and the end note.

## Gates (every step close, and every fold)

From the repo root, inside `nix develop .#`, captured once to a file and grepped: `cargo
nextest run --locked --workspace --all-targets --no-fail-fast`; `cargo test --locked
--workspace --doc`; `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets
-- -D warnings`; the same clippy with `--target x86_64-pc-windows-gnu`; `bash
scripts/deny.sh --self-test`; `bash scripts/codec-check.sh`; `bash
scripts/check-unwrap-deny.sh`; `bash ci/code-docs-check.sh`; `bash ci/run-decision-test.sh`;
`python3 scripts/spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md`; the step's filter
line with its row count quoted in the GREEN commit; at S6 to S10 also `nix develop .#xvfb -c
scripts/xvfb-tests.sh`; at S10 `scripts/regtest.sh <core-31.1-bin>` and `<core-26.0-bin>`. The
Windows job runs in CI on the draft PR; it must be green before the PR leaves draft. A red gate
is a blocking finding.

## Implementer protocol

- Read `coordinator/RULES.md`, the spec errata D24-E20 and D24-E25 to D24-E29 and the sections
  they cite, erratum D24-E34 (which decides OP-1 to OP-9), and this plan. Work in one worktree, never
  under `/tmp`; target dirs off `/tmp`.
- Steps in order: S1, S2, S3, S4, S5, S6, S7, S8, S9, S10. RED then GREEN; the RED commit's rows
  fail for the reason their Catches cell gives (quote one failure line per row in the RED commit
  message); a rewritten row may pass at RED where its rewrite only follows a fixture rule, and
  the RED message says so.
- STOP and report (to `design/agent-reports/walk2-pr3-stop-<n>.md`, then wait) on: any point
  the spec leaves open that D24-E34 does not decide; an existing test outside "Existing tests it contradicts" that fails or that the builder
  must change (a test this plan does not list is a STOP, never a silent edit); a build mutant
  that does not fail its row; a measured layout value, or a Slint behaviour a row states, that
  differs from the row's; a character of a new text missing from the font its role uses.
- Wrap every part that holds a `FlexboxLayout`, or a text with a `max-width`, in a plain
  `Rectangle` sized to the part's preferred height (the kit tiles' row, the kit grid, the
  summary's table): Slint 1.18.1 passes a child's max-width up through layouts (walk-2 PR 2:
  `PageIntro`'s 680 px, the `PillRow` that narrowed step 2's column).
- Never loosen a test to make it pass; never change spec text; Minors and Nits found go to
  FOLLOWUPS (`deferred-minor`, owning phase).
- Report at the end: `design/agent-reports/walk2-pr3-build.md` (per step: commits, filter
  counts, build mutants' failure lines, gate output), committed on its own.

## The plan's own gate

`FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/plan-gate-walk2-pr3.sh` (from the repo root; the
scripts do not name the follow-ups file, so `ci/code-docs-check.sh` keeps it a docs file, and
the gate fails without it) runs `python3 scripts/plan-walk2-pr3-check.py check --followups …` (coverage, build impact, PROVISIONAL items, readings
R-1's source, the open points and erratum D24-E34, existing tests, row names, filters, mutants, screen mutants, the
mutant witnesses (`design/PLAN_walk2_pr3-witnesses.tsv`), quoted texts, font coverage of every
new text in the face its role uses, and the mr facts the rows quote; its header lists each),
`python3 scripts/spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md`, `bash
ci/code-docs-check.sh`, `bash ci/run-decision-test.sh`, every step's filter line through `cargo
nextest list` (it must parse, and match exactly the rows the plan marks "rewritten"), and its red
proofs: the checker on broken copies of the plan, the coverage map, the witness map and the
follow-ups file, and on the concept's card mark (`--card-mark`), each exiting 1 with the
failure it must name, and a broken filter expression, which nextest must
refuse. The coverage map is `design/PLAN_walk2_pr3-coverage.tsv` (file, section, spec quote, row
or owner tag). What it does not cover is printed as its last line. This PR also lists the plan's
three files in `ci/run-decision.sh`'s `CODE_DOCS` and `.github/workflows/ci.yml`'s path filters
(the checker reads them), as PR 2's plan did.
