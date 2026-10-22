# PLAN — signet walk 2, PR 2: Create look and flow (slim)

**What this is.** The build plan for errata D24-E18, D24-E19, D24-E21 to D24-E24,
D24-E25's first-word checks and D24-E33 of `design/SPEC_ui_refugium_wallet.md` (with their
r1 and r2 folds): signet walk 2 findings W-4, W-5, W-7 to W-11, W-13, W-15 to W-20, W-22, W-23,
W-27 (its step 4 part), W-28 and W-35 to W-37. PR 3 (plain summaries, W-24, W-25, W-31)
and W-38 are not in it. It is a **slim plan**: the spec holds every decision, text,
refusal and case; this plan holds order, tests, gates, commit shapes and the names the
implementer would otherwise choose (types, functions, files, components, bridge
properties). Where the plan and the spec disagree, the spec wins and the plan is the
defect. The points the plan's author found the spec left open (OP-1 to OP-17) are
decided by spec erratum D24-E33 (PROVISIONAL owed-to-brian); "Open points, decided by
D24-E33" maps each to its item and its rows, and names the one point review r1's fold
left open (D24-E33 (18)). Any other open point the implementer finds is a STOP.

**Starts from.** refugium-wallet main d6643a1 (PR 51, the walk-2 PR 2 spec; reviewed
r1 to r3, 0 C / 0 I at r3; walk-2 PR 1's build is in it). mnemonic-refugium is not
touched (no `mr` call, flag or text changes; mr-codec stays at 922027fe). Slint 1.18.1
(`Cargo.lock`); the Slint facts below were read from the registry copy of
`i-slint-compiler` 1.18.1 (`builtin_elements.rs` L1100-1117: `line-height-factor`, "the
factor is relative to the natural line height, not the font size") and of the fonts in
`crates/mr-gui/ui/fonts` (IBM Plex Sans and Plex Mono: `hhea` ascender 1025, descender
-275, line gap 0 on 1000 units, so a natural line height of 1.3 em).

**Who builds it.** One Opus implementer (high effort), in one git worktree off `/tmp`,
test-first: each step's RED commit, then its GREEN commit, in the order below. It
follows `coordinator/RULES.md` and "Implementer protocol" here.

**What the build changes** (and nothing else): `crates/refugium-view` (the `create`
model: step 2's rows, seats, gate and notices; step 3's seat blocks and the
other-cards tick; step 4's first-word checks and Mint's gate; the page heads, the rail,
the action bar, step 1's cards; `restore`'s numerals and kicker; `mr_panel`'s Plex Mono
substitute, D24-E33 (19)), `crates/mr-gui` (the
round's Create and Restore screens, the shared round parts, the rail's parts in
`ui/wizard/parts.slint`, the Node form's title and Sign in with value, the Balance,
Receive and Send titles, the status bar's state name, the controllers
`create_round.rs` and `restore_round.rs`), their tests, two golden sets
(`shell-start`, `shell-start-narrow`), and FOLLOWUPS. No crate is added to the graph and
no `Cargo.toml` changes. The stand-in wizard (`ui/wizard/create.slint`,
`src/wizard.rs`) and its goldens do not change (but for one line: `src/wizard.rs`'s
`WizRailItem` struct literal names `status: WizRailStatus::None`, with its import, at S5
GREEN, STOP 3): what it shares with the round's rail
(`RailStep`, `RailBody`, `Disc`, `WizRailItem`) takes new fields whose defaults draw
what it draws today.

## Build impact closure

Each item of FOLLOWUPS `walk2-pr2-build-impact` (the spec header's "Build impact
(walk-2 PR 2)") closes in the GREEN commit of the step named here; that commit flips its
FOLLOWUPS line from `owed-to-build` to `closed (<sha>)`.

| Item | Erratum | What | Step |
|---|---|---|---|
| 1 | D24-E18 | Roman numerals in Create's and Restore's rail discs; each step page's kicker with its spoken form | S4 |
| 2 | D24-E19 | the type roles on every round screen and the status bar; `#8FA8C8` for the kicker; the Name field and Sign in with's value in Plex Sans; the font test walks the round screens | S4 |
| 3 | D24-E21 | Create's step titles and intros, the action bar, the old in-page Continue buttons and Mint gone, the rail's note and statuses | S5 |
| 4 | D24-E22 | step 1's preset cards, their grid, the detail switch's pill group, framed slot-table pills | S6 |
| 5 | D24-E23 | step 2 as §8.3 "Step 2's page", its gate and notices, the cleared-keys notice | S7 |
| 6 | D24-E24 | step 3's seat blocks and paths, the key-record text, "Other Refugium cards" and its tick, the path call always attesting, Mint's other-cards wait | S8 |
| 7 | D24-E25 | step 4's first-word ticks, kept per letter, and Mint's wait for them | S8 |

## PROVISIONAL items

Built as the spec writes them (FOLLOWUPS `walk2-fix-provisional`, owed-to-brian). The
switch column is where the build keeps each, so a later ruling is one place.

| Item | Built in | Switch in the build |
|---|---|---|
| P-6 | S3, S4 | `refugium_view::create::texts::PAGE_TITLES` and `PAGE_INTROS` |
| P-7 | S3, S6 | `refugium_view::create::cards::preset_card` and the `CARD_*` texts |
| P-8 | S1, S7 | `refugium_view::create::seats::seat_name` and `seat_spends`; the step 2 texts and the cleared-keys notice's texts in `create::texts` |
| P-8b | S1 | `CreateModel::cleared_notice` (the step 1 text replacing a step 2 one) and `CLEARED_STEP1` |
| P-8c | S1 | `create::seats::heir_any_time_seats` and the `HEIR_ANY_TIME` text in `CreateModel::step2_gate` |
| P-9 | S1, S7 | `create::texts::SEALED_LINE`, `OPEN_LINE`, `EXECUTOR_LINE` |
| P-10 | S7 | `LETTER_HELP` and its place in `Step2` (`ui/round/create.slint`), the `LetterTableDisclosure` component |
| P-11 | S2, S8 | `OTHER_CARDS_TITLE`, `OTHER_CARDS_TEXT`, `SIBLING_TICK`, `MINT_WAITS_OTHER_CARDS`; the `OtherCards` component's place in `Step3` |
| P-12 | S2, S8 | `create::texts::KEY_RECORD_TEXT` |
| P-13 | S2, S8 | `CreateModel::mint_gate`'s order, `first_word_checks`, `set_first_word_tick`; `FIRST_WORD_TEXT`, `FIRST_WORD_LABEL`, `MINT_WAITS_FIRST_WORDS` |
| P-18c | S1, S7 | `CreateModel::glance` and the `GlanceCard` component |
| P-19 | S3, S5 | `CreateModel::rail` (`RailItem.status`) and `RAIL_NOTE` |
| P-21 | S3, S5 | `CreateModel::action_bar` and the `ActionBar` component |
| D24-E33 (1) | S4 | `Footer` in `ui/shell.slint`: the state name's `font-family` and `font-weight` by `round` |
| D24-E33 (2) | S4, S7 | `SelectableNotice`'s `font-size` default (`Theme.body-min`) and each instance's `font-size: Theme.body-size` |
| D24-E33 (3) | S4 | Restore step 2's `GuardedField` keeps its `Theme.body-min`; `create-card`'s `font-size: Theme.body-size` in `ui/round/create.slint` |
| D24-E33 (4) | S4 | none: `RailBody` and `Disc` in `ui/wizard/parts.slint` keep their looks |
| D24-E33 (5) | S4, S6 | `PageIntro`'s and `ShapeCard`'s blurb's `line-height-factor` |
| D24-E33 (6) | S4 | `StepHead`'s gap under a title with no intro; `NodeForm`'s head's `padding-bottom` (6 px when `kicker` is not empty) |
| D24-E33 (7) | S3 | `refugium_view::create::cards::preset_card`'s `spoken` |
| D24-E33 (8) | S1, S7 | `CreateModel`'s kept `HeirCard::Executor(Some(id))` and `create_round.rs`'s mode pills and `CrRow.mode-line` |
| D24-E33 (9) | S1, S7 | `CreateModel::seat_choices`' `reason` and `CrSeat.disabled-reasons` |
| D24-E33 (10) | S1 | `CreateModel::cleared_notice`: which step 1 change replaces a step 2 text |
| D24-E33 (11) | S8 | `OtherCards`' place in `Step3` |
| D24-E33 (12) | S8 | `KeySeatBlock`'s Path line |
| D24-E33 (13) | S7 | `GlanceCard`'s column widths |
| D24-E33 (14) | S7 | the `PillRow` component |
| D24-E33 (15) | S4 | `MrPanel`'s title (`SectionTitle`) |
| D24-E33 (16) | S1, S7 | `CreateModel::choose_seat_seed` on the seat's own letter |
| D24-E33 (17) | S4 | `create-plate-plan`'s `font-family` in `ui/round/create.slint` |
| D24-E33 (18) | S4 | none: `TickBox`'s check mark `Text` in `ui/round/create.slint` keeps its look; `round_type_roles`' list of other looks |
| D24-E33 (19) | S4 | `refugium_view::mr_panel::MONO_SUBSTITUTES` and `for_mono`, applied by `mr_gui::round_fields::panel_view` |

## Readings adopted (cited; not choices)

- **R-1** (FOLLOWUPS `walk2-pr2-spec-r3-deferred-minors` M-1, adopted by the brief):
  "An heir's seeds"'s "<seat names> are those seats' names" means the seats of that
  list it fills, in seat order: the any-time seats the heir's letters fill, never its
  heir seats. Rows `step2_heir_seeds_rule`, `step2_gate_order`.
- **R-2** (FOLLOWUPS `walk2-pr2-spec-r3-deferred-minors` M-2, adopted by the brief): the
  second-Creator notice
  ("Only one person can be the Creator: pick another role for <row title>.") shows
  under every Creator row after the first, each naming its own row. The gate's reason
  in the bar names the second row in order. Rows `step2_gate_notices`,
  `create_step2_gate_on_screen`.
- **R-3** "Cards per row: the width they are given" is the width of the step's content
  column inside its padding (the width every other part of the step page is given;
  `walk2-pr2-spec-r1-deferred-minors` N-1 asks only that the spec name it).
- **R-4** "Balance, Receive, Send and the Node screen take the page title role for their
  titles and have no kicker; their texts are otherwise unchanged": on those four
  screens only the title changes, plus the two texts §5.2 names there by face: the Node
  form's Sign in with value and the status bar's state name. Sign in with's value keeps
  its size (`Theme.body-size`) and weight and takes Plex Sans (its own `SelectableText`,
  `signin-value`, "Names"). The status bar's state
  name takes §5.2's row ("Status bar state name": Plex Sans, 14 px, 500, `text`). The
  Node form is one component (`NodeForm`), so on Restore step 1 it is the same: only its
  title, the kicker above it and the 26 px under the title (§12.1, D24-E33 (6)) change
  there; the Node screen keeps its 20 px.
- **R-5** Create step 2's Name field: only its face changes ("is Plex Sans"); its size
  stays every field's (`Theme.body-min`).
- **R-6** A row with no role is not an Executor's, so "every row but an Executor's has
  at least one ticked letter" applies to it: a role-less row with no tick shows both the
  role notice (under its card) and the seeds notice (under its ticks); the bar's reason
  is the first of the order.
- **R-7** The other-cards tick sits at step 3, so it is one of "steps 1 to 3's inputs"
  that D23-3 STOP 8 disables while a Mint runs (`CreateModel::inputs_gate`); the
  first-word ticks sit at step 4 and are not (STOP 8 names steps 1 to 3), and a tick
  during a Mint changes nothing that Mint sends.
- **R-8** The glance card's "Copy" puts its text on the clipboard as "Copy all" does
  (`RoundBridge.copy`); the spec gives it no clipboard rule of its own
  (`walk2-pr2-spec-r1-deferred-minors` M-6 is a privacy item, never gating).
- **R-9** `<D>`'s `dating` is `Dating::Live(Tip { height: blocks, time: mediantime })`
  whenever the node has a session tip (`Node::session_tip()`), whatever its state
  now, and `Dating::Unknown` when it has none ("from the session tip …, or
  `Dating::Unknown` when there is none").
- **R-10** The letter table disclosure "keeps its state for the session": one state,
  `CreateBridge.letter-table-open` (the bridge lives as long as the window; the
  screen is drawn again on every visit).
- **R-11** "Step 3 (and so step 4) opens … when" step 2's gate passes:
  `step_open(3)` and `step_open(4)` are `preset chosen && step2_gate().enabled`;
  step 5 as today (Minted).
- **R-12** A rail row's spoken status follows its state words: "Step 2, People and
  roles, current step, done" ("spoken ', done' after the row's state").
- **R-13** A tick that changes no seat's letter (ticking a letter, or unticking one
  another kit still holds) is "any other step 2 change": it keeps the key fields and,
  as every step 2 change does today, clears a Minted card.

## Open points, decided by D24-E33

The plan's author found these points open in the spec; spec erratum D24-E33 decides each
(PROVISIONAL owed-to-brian, FOLLOWUPS `walk2-fix-provisional` lines "OP-n [PR 2, …]";
record `design/agent-reports/walk2-pr2-plan-decide.md`). Each line names the item, the
steps that build it and the rows that test it. Review r1's fold left one more point open,
decided by D24-E33 (18) (S4; FOLLOWUPS `walk2-fix-provisional` line "R1-1 [PR 2, …]";
record `design/agent-reports/walk2-pr2-plan-r1-fold.md`): a tick's check mark keeps its
look, Plex Sans 14 px 400 `on-frost`; row `round_type_roles`. Build STOP 2 left one
more, decided by D24-E33 (19) (S4; FOLLOWUPS `walk2-fix-provisional` line
"STOP2-1 [PR 2, …]"; record `design/agent-reports/walk2-pr2-stop-2-ruling.md`): in
mr's text shown in Plex Mono, "Δ" (U+0394) is shown and copied as "∆" (U+2206);
row `round_screens_fonts`. A point found during the build that is not here is a STOP.

- **OP-1** → D24-E33 (1) (S4): the status bar's state name Plex Sans 14 px 500 `text` on
  this round's screens (`Footer` with `round`); the stand-in shell's footer keeps Plex
  Mono 14 px. Row `round_type_roles`.
- **OP-2** → D24-E33 (2) (S4, S7): amber notices keep their sizes: a state's or result's
  text `body-size`, every other one `body-min`; step 2's gate notices and the
  cleared-keys notice `body-min`. Rows `round_type_roles`, `round_blocks_keep_their_look`.
- **OP-3** → D24-E33 (3) (S4): Restore step 2's "Card strings" field text Plex Mono
  14 px. Row `round_type_roles`.
- **OP-4** → D24-E33 (4) (S4): the rail's titles (Plex Sans 14 px, 600 current, 400
  otherwise) and disc numerals (Cinzel 700 12 px) unchanged. Row `round_type_roles`.
- **OP-5** → D24-E33 (5) (S4, S6): CSS's line height: `line-height-factor` 1.55 / 1.3
  for the intro, 1.5 / 1.3 for a card's blurb. Rows `create_page_heads_on_screen`,
  `create_step1_cards_on_screen`.
- **OP-6** → D24-E33 (6) (S4): 26 px under a page title with no intro (Restore). Row
  `create_page_heads_on_screen`.
- **OP-7** → D24-E33 (7) (S3, S6): a card's spoken description: blurb, each path line,
  the heir-1 line where shown, mr's description, joined by `\n`. Rows
  `step1_preset_cards`, `create_step1_cards_on_screen`.
- **OP-8** → D24-E33 (8) (S1, S7; spec r1 M-4): an heir's mode naming a row no longer an
  Executor is kept, no pill chosen, no mode line; chosen again when that row is an
  Executor again; step 3's path call then shows mr's refusal. Rows `step2_letter_loss`,
  `create_step2_rows_on_screen`.
- **OP-9** → D24-E33 (9) (S1, S7; spec r1 M-5): Guided's reasons one line per disabled
  letter, in letter order, each naming the first seat in seat order that chose it. Rows
  `step2_seat_choices`, `create_step2_seat_pickers_on_screen`.
- **OP-10** → D24-E33 (10) (S1; spec r2 M-3): only a step 1 change that clears a key
  field holding text replaces a step 2 notice. Row `step2_cleared_notice`.
- **OP-11** → D24-E33 (11) (S8; spec r1 M-3): "Other Refugium cards" last on step 3
  whatever the path line shows. Row `create_step3_page_on_screen`.
- **OP-12** → D24-E33 (12) (S8): "Path:" a field label, the path alone a Plex Mono
  block 8 px to its right. Rows `create_step3_page_on_screen`,
  `round_screens_selectable_blocks`, `round_blocks_keep_their_look`.
- **OP-13** → D24-E33 (13) (S7): the glance card's columns as the concept's seat table
  (Seed 64 px; Seat, Spends, Held by 2 : 1.4 : 2 of the rest; 16 px gaps). Row
  `create_step2_glance_on_screen`.
- **OP-14** → D24-E33 (14) (S7): pills wrap, left-aligned, 8 px apart along and between
  lines. Rows `create_step2_rows_on_screen`, `create_step2_seat_pickers_on_screen`.
- **OP-15** → D24-E33 (15) (S4): "What mr printed" Cinzel 19 px everywhere, Balance,
  Receive and Send included. Row `round_type_roles`.
- **OP-16** → D24-E33 (16) (S1, S7): pressing a seat's chosen seed pill again does
  nothing and is no change. Rows `step2_seat_choices`,
  `create_step2_seat_pickers_on_screen`.
- **OP-17** → D24-E33 (17) (S4): Create step 5's "<token>: <name>" block Plex Sans 14 px
  `text`. Rows `round_type_roles`, `round_blocks_keep_their_look`.

## Names, crates and seams (fixed here, not by the implementer)

*refugium-view, `create`.*
- `texts.rs` gains, each a `pub const` holding the spec's text verbatim (templates keep
  the spec's placeholders, filled with `crate::wizard::texts::fill`): `PAGE_TITLES:
  [&str; 5]`, `PAGE_INTROS: [&str; 5]` (P-6); `KICKER = "STEP <n in Roman> OF IX"`,
  `KICKER_SPOKEN = "Step <n> of 9"`; `RAIL_NOTE`; `PICK_SHAPE_FIRST` ("Pick a shape for
  this setup first."); `CARD_TITLES`, `CARD_BLURBS`, `CARD_LINES` (by `wsh` preset),
  `TAPROOT_SUFFIX` (" (taproot)"), `HEIR1_NOTE` (P-7); `GLANCE_TITLE`, `GLANCE_HEADERS:
  [&str; 4]`, `NOT_CHOSEN`, `NOBODY_YET`, `GLANCE_GUIDED`, `GLANCE_ADVANCED`, `COPY_LABEL`,
  `COPY_SPOKEN`, `PEOPLE_INSTRUCTION`, `LETTER_HELP` (replaces `LETTER_HINT`),
  `SHOW_LETTER_TABLE`, `HIDE_LETTER_TABLE`, `ROLE_LABEL`, `NAME_LABEL`, `SEEDS_LABEL`,
  `HEIR_MODE_LABEL`, `SEALED_LINE`, `OPEN_LINE`, `EXECUTOR_LINE`, `REMOVE_SPOKEN`,
  `ADD_PARTICIPANT`, `NEW_PARTICIPANT`, `SEATS_INSTRUCTION`, `NO_TICKED_LETTER`,
  `SEED_PILL` ("<L> · <…>"), `SEED_PILL_SPOKEN`, `GUIDED_LETTER_REASON`; the gate's
  `ADD_PARTICIPANT_FIRST`, `PICK_ROLE`, `MAKE_CREATOR`, `ONLY_ONE_CREATOR`,
  `TICK_SEEDS`, `CHOOSE_SEED`, `LETTER_FILLS_NO_SEAT`, `HEIR_ANY_TIME`; the cleared-keys
  notice's `CLEARED_STEP1`, `CLEARED_SEATS` (P-8, P-8b, P-8c, P-9, P-10);
  `KEY_RECORD_TEXT`, `KEY_RECORD_LABEL`, `KEY_RECORD_SPOKEN`, `PATH_LABEL` ("Path:"),
  `SEAT_BLOCK_LINE` (P-12); `OTHER_CARDS_TITLE`, `OTHER_CARDS_TEXT`, `SIBLING_TICK` (its
  new text), `MINT_WAITS_OTHER_CARDS` (P-11); `FIRST_WORD_TEXT`, `FIRST_WORD_LABEL`,
  `MINT_WAITS_FIRST_WORDS` (P-13); and `WALK2_SPEC: &[(&str, &str)]`, every one of these
  as (its § and name, its text), which `create_texts_are_the_specs` reads.
  `LETTER_HINT` and `LETTER_REFUSAL` are deleted. `kicker(n: u8) -> String` and
  `kicker_spoken(n: u8) -> String` fill `KICKER` (with
  `dashboard::format::epoch_numeral`) and `KICKER_SPOKEN`.
- `restore::texts` gains `KICKER = "STEP <n in Roman> OF VI"`, `KICKER_SPOKEN = "Step
  <n> of 6"`, `kicker(n)`, `kicker_spoken(n)`.
- New `create/seats.rs`: `seat_name(preset: &str, seat: usize) -> Option<&'static str>`,
  `seat_spends(preset: &str, seat: usize, dating: Dating) -> Option<String>` (each `-tr`
  form as its `wsh` form; `None` past the template's seats); `any_time_seats(preset) ->
  (Vec<usize>, usize)` (the "any time" seats and how many of them an heir may not fill:
  Owner 1, `2of3-heir` 2, `3of5-2heirs` 3); `heir_any_time_seats(preset, filled: &[usize])
  -> Vec<usize>` (empty when the rule passes; else the any-time seats among `filled`, in
  seat order: R-1); `seat_path(line: &str, seat: usize) -> Option<String>` (§8.3 "A
  seat's path is read from mr's line").
- New `create/cards.rs`: `pub struct PresetCard { pub name: &'static str, pub title:
  String, pub blurb: &'static str, pub lines: Vec<CardLine>, pub heir_note:
  Option<String>, pub description: &'static str, pub spoken: String }`, `pub struct
  CardLine { pub text: String, pub heir: bool }`, `preset_card(name: &str, dating:
  Dating) -> Option<PresetCard>`; `dating(node: &Node) -> Dating` (R-9). `spoken` is the
  card's accessible description, D24-E33 (7): the blurb, each line's `text`, the
  `heir_note` when there is one, and `description`, joined by `"\n"`.
- `CreateModel` (in `create/mod.rs`): `new()` holds one row whose role is Creator
  (number 0, nothing cleared); `row_title(id) -> String`; `set_role(id, Role::Helper)`
  unticks every letter of the row, each with an untick's effects; `toggle_kit_letter`
  does nothing on an Executor row; a letter no kit holds any longer leaves every seat
  that chose it with no seed and clears its key field (an untick, a removal, the
  Executor role); an heir's `HeirCard::Executor(Some(id))` is kept whatever role `id`
  takes or when it is removed (D24-E33 (8): `inputs()` already sends `executor:` with no
  helper then); `choose_seat_seed(seat: usize, letter: char) -> bool` (false, nothing
  changed, for a letter no kit holds, or in Guided one another seat chose; true and no
  change (no `changed`, the generation unmoved) for the seat's own letter, D24-E33 (16);
  the seat's key field clears when its letter changes) replaces `set_seat_letter`, `seat_letter_text`
  and `seat_letter_refusal`; `seat_choices(seat) -> Vec<SeatChoice>` with `pub struct
  SeatChoice { pub letter: char, pub label: String, pub spoken: String, pub chosen:
  bool, pub enabled: bool, pub reason: Option<String> }` (a disabled letter's `reason`
  names the first seat in seat order that chose it, D24-E33 (9)); `seat_names() -> Vec<String>`;
  `step2_gate() -> Gate` replaces `step2_complete()`; `row_notices(id) -> RowNotices`
  with `pub struct RowNotices { pub card: Vec<String>, pub ticks: Vec<String> }`;
  `seat_notice(seat) -> Option<String>`; `glance(dating) -> Glance` with `pub struct
  Glance { pub rows: Vec<[String; 4]>, pub sentence: String, pub copy_text: String }`;
  `cleared_notice() -> Option<String>` (set by a change that clears a field holding text,
  `None` once `open_step(3)` succeeds; a step 1 change replaces a step 2 text only when it
  clears a field holding text, D24-E33 (10)); `seat_blocks(node) -> Vec<SeatBlock>` with `pub
  struct SeatBlock { pub line: String, pub path: Option<String>, pub key_spoken: String
  }`; `set_sibling_tick` is no change (no `changed`, the generation unmoved);
  `first_word_checks() -> Vec<FirstWordCheck>` with `pub struct FirstWordCheck { pub
  letter: char, pub label: String, pub ticked: bool }`; `set_first_word_tick(letter:
  char, ticked: bool)` (no change); `mint_gate` in §8.3's order; `rail()` with `RailItem`
  gaining `pub numeral: String` and `pub status: RailStatus` (`pub enum RailStatus {
  None, Done, Attention }`), and a private `mint_cleared: bool` (set when a change
  clears a Minted card, reset by the next Minted); `page_title(n)`, `page_intro(n)`;
  `action_bar(node) -> ActionBar` with `pub struct ActionBar { pub back:
  Option<BarButton>, pub primary: Option<BarButton>, pub mint_secondary:
  Option<BarButton>, pub reason: Option<String> }` and `pub struct BarButton { pub label:
  String, pub opens: Option<u8>, pub enabled: bool }` (`opens` `None` for Mint);
  `preset_cards(dating) -> Vec<(PresetCard, bool)>` (the offered presets, selected or
  not). `run::Inputs` loses `sibling`; `Inputs::request` sets
  `no_other_cards_on_these_paths = true` always.
- `restore`: `RestoreModel::rail()` fills `numeral` (I to VI) and `status:
  RailStatus::None`.
- `mr_panel` (D24-E33 (19), STOP 2 ruling) gains, after `COPY_ALL`: `pub const
  MONO_SUBSTITUTES: [(char, char); 1] = [('\u{0394}', '\u{2206}')];` and `pub fn
  for_mono(text: &str) -> String` (each character that is a `MONO_SUBSTITUTES` first
  replaced by its second, every other kept). `Panel` and `copy_all` do not change.

*mr-gui.*
- `round_fields::panel_view` (D24-E33 (19)): each `PanelLine.text` is
  `mr_panel::for_mono(&l.text)` and `copy_text` is `mr_panel::for_mono(&panel.copy_all())`;
  `top`, `legend` and the title unchanged.
- `ui/round/parts.slint` gains the type-role components (each a `Text` with §5.2's row,
  `wrap: word-wrap`): `StepKicker` (Plex Sans 12 px 400, `letter-spacing` 2.16 px,
  `Theme.caption`, `accessible-role: text`, `in property <string> spoken` as its
  `accessible-label`), `PageTitle` (Cinzel 34 px 600, 1.36 px, `Theme.text`),
  `PageIntro` (Plex Sans 15 px 400, `Theme.text-muted`, `max-width` 680 px,
  `line-height-factor: 1.55 / 1.3`, D24-E33 (5)), `SectionTitle` (Cinzel 19 px 600, 0.57 px,
  `Theme.text`), `RowTitle` (Plex Sans 15 px 600, `Theme.text`), and `StepHead` (a
  `VerticalLayout` of a `StepKicker`, a `PageTitle` and, when its `intro` is not empty, a
  `PageIntro`, 8 px apart, with 26 px under the intro, or under the title when `intro`
  is empty, D24-E33 (6)); `Pill`
  (`label`, `spoken` (its accessible label when not empty), `chosen`, `enabled`,
  `framed`; `accessible-role: tab` with `accessible-item-selectable` and
  `accessible-item-selected`: §3's one-of-N rule; 44 px high, radius 9 px, 14 px weight
  500; framed: `Theme.panel` ground and a 1 px `Theme.control-edge` border at rest;
  chosen: `Theme.frost` with `Theme.on-frost` text) and `PillGroup` (`Theme.panel`
  ground, 1 px `Theme.line` border, radius 12 px, 4 px padding and spacing).
  `GuardedField` gains `in property <string> font-family: Theme.mono` and `in property
  <string> spoken` (its input's accessible label when not empty). `MrPanel`'s title
  becomes a `SectionTitle` on every screen (D24-E33 (15)). `SelectableNotice`'s default
  `font-size` stays `Theme.body-min`, and the instances that set `Theme.body-size` keep
  it (D24-E33 (2)). New `PillRow` (a `Rectangle` holding a `FlexboxLayout` at its width,
  `spacing: 8px`, `alignment: start`, the `Rectangle`'s `min-height` the layout's preferred
  height; Slint 1.18.1 `builtin_elements.rs` L2762-2766, built in `mr-gui` by the
  D24-E33 probe) holds step 2's role, mode and seed pills and, from S7, step 1's
  slot-table pills (D24-E33 (14)).
- `ui/wizard/parts.slint`: `export enum WizRailStatus { none, done, attention }`;
  `WizRailItem` gains `status: WizRailStatus` (default `none`); `RailBody` draws, after
  the title, the 16 px `WizIcons.check` in `Theme.ice` when `status == done` (and when
  `state == done`, as today) and the 16 px `WizIcons.warning` in `Theme.amber` when
  `status == attention`; `RailStep`'s spoken label adds ", done" or ", needs
  attention" after its state words (R-12). The stand-in wizard sets no status (its Rust
  struct literal names `status: WizRailStatus::None`, STOP 3).
- `ui/round/create.slint`: `CrRail` gains `numeral: string` and `status: int` (0 none,
  1 done, 2 attention); `CrPreset` gains `title`, `blurb`, `lines: [CrCardLine]`
  (`text`, `heir: bool`), `heir-note`, `description`, `spoken` (it keeps `name` and
  `selected`); `CrRow` gains `title`, `remove-spoken`, `is-executor`, `mode-line`,
  `card-notices: [string]`, `tick-notices: [string]` and loses `token`; `CrSeat` gains
  `name`, `spends`, `choices: [CrSeedChoice]` (`letter`, `label`, `spoken`, `chosen`,
  `enabled`, `reason`), `seat-notice`, `disabled-reasons: [string]`, `block-line`,
  `path`, `key-spoken` and loses `letter-label`, `letter`, `letter-refusal` (S7); its
  `key-label` becomes `KEY_RECORD_LABEL` ("Key record", S8: no Create text shows "Seat
  @<j>"); new structs
  `CrGlanceRow` (`seat`, `spends`, `seed`, `held-by`), `CrFirstWord` (`letter`, `label`,
  `ticked`). `CreateBridge` gains `kicker`, `kicker-spoken`, `page-title`,
  `page-intro`, `rail-note`, the bar (`bar-back-label`, `bar-back-to: int` (0 none),
  `bar-primary-label`, `bar-primary-to: int` (0 Mint), `bar-show-primary`,
  `bar-primary-enabled`, `bar-mint-secondary`, `bar-mint-enabled`, `bar-reason`),
  `cleared-notice`, `glance-rows`, `glance-sentence`, `glance-copy`, `letter-help`,
  `letter-table-open` (`in-out`), `key-record-text`, `other-cards-title`,
  `other-cards-text`, `first-word-text`, `first-words`, and callbacks
  `choose-seed(int, string)` (replaces `set-seat-letter`), `toggle-first-word(string)`,
  `copy-glance()`. `next-open` and `letter-hint` go. Components: `ActionBar` (outside
  the page's `RoundPage`, between it and the status bar; across the page column, across
  the window when narrow), `CreateRail` (the note under `steps-reason`), `ShapeCard` (a
  step 1 card: `accessible-role: radio-button`, `accessible-checkable: true`,
  `accessible-checked`, `accessible-label` its title, `accessible-description` its
  `spoken`), `GlanceCard`, `PersonCard`, `LetterTableDisclosure` (a button with
  `accessible-expandable: true` and `accessible-expanded`), `SeatPicker`, `KeySeatBlock`,
  `OtherCards`, `FirstWordChecks`. Each step component starts with a `StepHead`; the
  `Section` and `Continue` components and step 4's in-page `WizButton` Mint go.
  Element ids of the new selectable blocks: `create-cleared-notice`,
  `create-gate-notice`, `create-seat-path`. `GlanceCard`'s columns, with `w` the card's
  inner width: Seat `(w - 112px) * 2 / 5.4`, Spends `(w - 112px) * 1.4 / 5.4`, Seed
  64 px, Held by `(w - 112px) * 2 / 5.4`, 16 px between columns, each cell `wrap:
  word-wrap` (D24-E33 (13)). `KeySeatBlock`'s Path line: a `HorizontalLayout`
  (`spacing: 8px`) of a `Text` "Path:" (Plex Sans, `Theme.body-min`, `Theme.text-muted`)
  and `create-seat-path`, a `SelectableText` holding the path alone (D24-E33 (12)).
  `OtherCards` is `Step3`'s last child in every state of the path line (D24-E33 (11)).
  `ShapeCard`'s blurb `line-height-factor: 1.5 / 1.3` (D24-E33 (5)). `create-plate-plan`
  sets `font-family: Theme.body` (D24-E33 (17)). `create-card` (step 4's card strings)
  sets `font-size: Theme.body-size` (§5.2 "card strings 15 px", D24-E33 (3)). `TickBox`'s
  check mark `Text` is unchanged (D24-E33 (18)). `PersonCard`'s mode line shows
  `CrRow.mode-line`, which `create_round.rs` fills with the chosen mode pill's line and
  leaves empty when no pill is chosen (D24-E33 (8)); `SeatPicker` shows
  `CrSeat.disabled-reasons`, the `reason`s of the seat's disabled choices in letter
  order, one hint line each (D24-E33 (9)).
- `ui/round/restore.slint`: each step starts with a `StepHead` (no intro): steps 2 to 6
  with their rail titles, step 1 through `NodeForm`'s new `in property <string> kicker`
  and `kicker-spoken` (empty on the Node screen: no kicker there); `Section` goes.
  `node.slint`'s "Node" title, `balance.slint`'s and `send.slint`'s `Section` titles
  become `PageTitle`s. `NodeForm` puts 26 px under its title when `kicker` is not empty
  (Restore step 1, D24-E33 (6)) and 20 px otherwise (the Node screen keeps its look): the
  kicker and the title sit in one `VerticalLayout` (`spacing: 8px`, `padding-bottom:
  root.kicker != "" ? 6px : 0px`) inside `NodeColumn`'s 20 px spacing. `ShownValue` is
  unchanged (Address). Sign in with is no longer a `ShownValue` (R-4): `node-signin :=
  VerticalLayout { spacing: 6px; }` holding the same label `Text` as `ShownValue`'s and
  `signin-value := SelectableText { text: "Cookie file"; font-family: Theme.body;
  font-size: Theme.body-size; color: Theme.text; min-width: 0px; }`. `shell.slint`'s `Footer` state name
  takes `font-family: root.round ? Theme.body : Theme.mono` and `font-weight: root.round
  ? 500 : 400` (D24-E33 (1)). Restore step 2's "Card strings" `GuardedField` and the
  rail's `RailBody` and `Disc` keep their looks (D24-E33 (3), (4)).
- `create_round.rs`: S1's GREEN maps `set-seat-letter(i, t)` to `choose_seat_seed(i,
  c)` for the first character of `t`, upper-cased, fills `CrSeat.letter` from
  `seat_letter` (but "" for a seat in `Ctl`'s new `seat_text_empty: BTreeSet<usize>`:
  an empty `t` inserts the seat and chooses nothing, a non-empty `t` removes it, then
  chooses; nothing else touches the set; STOP 1 ruling, §4.6.1 "refuses and clears")
  and leaves `letter-refusal` empty, so the build keeps compiling until S7 replaces
  them (S7's GREEN deletes `seat_text_empty` with the field); S2's GREEN wires `toggle-first-word` and `first-words` (no
  element shows them until S8), so the fixtures can tick them; `copy-glance` runs
  `RoundBridge.copy(glance-copy)` (R-8).

**Test seams.** Nothing reaches a real node, a real clipboard or a real config folder.
- *The model.* `create_round.rs` (refugium-view) keeps its `Recorder` (the real
  `api::create`, or a queued `Fake`) and `connected(..)` nodes; every new model row
  uses them. `Fake::Refused` stands in for mr's sibling refusal where a test used an
  unticked box to get one (Mint can no longer run unticked).
- *Dating.* `preset_card` and `seat_spends` take a `Dating`, so the rows give
  `Dating::Live(Tip { height: 327_424, time: 1_792_634_352 })` and `Dating::Unknown`
  directly; `cards::dating` is tested on `connected(..)` nodes.
- *The clipboard.* `create_step2_glance_on_screen` installs a recording clipboard with
  `mr_gui::round_fields::install(&app, ..)` after the shell's, as
  `tests/balance_behaviour.rs`'s `Recording` does.
- *Looks.* `round_type_roles` and `round_screens_fonts` read each text item's font
  request (`i_slint_core::item_rendering::HasFont::font_request`: family, weight,
  pixel size, letter spacing) and colour from the item tree, as `tests/fonts.rs` does;
  `fonts.rs`'s `faces`, `face_for`, `texts` and `needs_glyph` move to `tests/common/mod.rs`
  in S4's RED commit (`fonts.rs` then uses them from there; its two tests are unchanged).
- *Stubs at RED.* A RED commit adds each new function, type, field, bridge property and
  callback its rows name, with a body that returns the type's default (empty, `None`,
  `false`, 0) and a callback that does nothing, so every row compiles and fails on its
  assertion (walk2-pr1-plan-r1-deferred-minors M-5). A compile failure is not an
  accepted RED.
- Each `tests/<file>.rs` is its own nextest binary (this repo has no `tests/all.rs`).

## Existing tests it contradicts

The plan's greps, re-run by `scripts/plan-walk2-pr2-check.py` on the tree (counts are
hits per file); each listed file follows its rule. A test is deleted only where a named
new row replaces it; goldens are re-blessed only when changed, in their own commit
(`shell-start` and `shell-start-narrow` at 1x, 1.5x and 2x: their status bar's state name,
"Not connected", takes Plex Sans, S4; no other golden shows a round screen).

- grep `set_seat_letter`, in `crates`
- grep `LETTER_HINT`, in `crates`
- grep `LETTER_REFUSAL`, in `crates`
- grep `No other card of mine uses these keys`, in `crates`
- grep `step2_complete`, in `crates`
- grep `set_sibling_tick(false)`, in `crates`
- grep `"creator".into()`, in `crates/mr-gui/tests`
- grep `Role::Creator`, in `crates/refugium-view/tests`
- grep `"Section"`, in `crates/mr-gui/tests`
- grep `"node-signin"`, in `crates/mr-gui/tests`
- grep `create-letter-refusal`, in `crates/mr-gui`
- grep `'s seed letter`, in `crates`
- grep `"Remove"`, in `crates/mr-gui`
- grep `tab_to(&app, "Continue")`, in `crates/mr-gui/tests`
- grep `invoke_set_sibling(true)`, in `crates/mr-gui/tests`
- grep `("frost", &["on-frost"])`, in `crates/mr-gui/tests`
- grep `font-size: 20px`, in `crates/mr-gui/ui/round`
- grep `"create-card"`, in `crates/mr-gui/tests`

| File | Hits | Grep | Rule |
|---|---|---|---|
| `crates/mr-gui/src/create_round.rs` | 2 | G1 | S1 GREEN: `set-seat-letter` mapped to `choose_seat_seed` ("Names"); S7 GREEN: `choose-seed` |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 5 | G1 | S7 RED: F-2's bridge half |
| `crates/mr-gui/tests/node_screen.rs` | 2 | G1 | S7 RED: F-2's bridge half |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G1 | S7 RED: F-2's bridge half |
| `crates/refugium-view/src/create/mod.rs` | 1 | G1 | S1 GREEN: replaced by `choose_seat_seed` |
| `crates/refugium-view/tests/create_round.rs` | 15 | G1 | S1 RED: F-2; `create_step2_letter_field` deleted, replaced by `step2_seat_choices`; `create_step2_complete` deleted, replaced by `step2_gate_order`; `create_key_cleared_on_letter_change` and `create_cleared_text_lifetime` and `create_change_after_minted`'s "step 2 letter" case first tick the new letter in the kit F-2 names; `create_step2_seat_map`: after `choose_preset`, `m.set_level(Level::Advanced)` first, then ticks B and F in the start row's kit and P in a second row's (role Heir) before the seats; the letters upper case; expected `seat_map` "B,B,F,P" unchanged; `create_step3_path_line`: before the step 1 change, `m.set_level(Level::Advanced)`; the Co-signer row with F is added and ticked before the seats loop, and the loop calls `assert!(m.choose_seat_seed(seat, l))` with 'B', 'B', 'F', 'P'; the rest unchanged (Advanced is what the fixture already means: B on two seats is the same-seed shape) |
| `crates/refugium-view/tests/watch_support/mod.rs` | 2 | G1 | S1 RED: F-2 |
| `crates/mr-gui/src/create_round.rs` | 1 | G2 | S1 GREEN: `letter-hint` set from `LETTER_HELP` (S7 renames the property `letter-help`) |
| `crates/refugium-view/src/create/mod.rs` | 1 | G2 | S1 GREEN: `texts()` lists `LETTER_HELP` |
| `crates/refugium-view/src/create/texts.rs` | 1 | G2 | S1 GREEN: deleted (`LETTER_HELP`) |
| `crates/refugium-view/tests/create_round.rs` | 1 | G2 | S1 RED: `create_step2_letter_table` (row below) |
| `crates/refugium-view/src/create/mod.rs` | 3 | G3 | S1 GREEN: deleted with the letter field |
| `crates/refugium-view/src/create/texts.rs` | 1 | G3 | S1 GREEN: deleted |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 2 | G4 | S2 RED: `SIBLING_TICK`'s new text ("No other mr1 or md1 card of mine is on these paths") in `create_screens_render_model` and `stop_8_inputs_disabled_during_mint` (the tick is still drawn at step 2 until S8; S8's RED moves both looks to step 3, rows below) |
| `crates/refugium-view/src/create/texts.rs` | 1 | G4 | S2 GREEN: `SIBLING_TICK`'s new text |
| `crates/refugium-view/tests/create_round.rs` | 1 | G4 | S2 RED: `create_step2_sibling_tick` (row below) |
| `crates/refugium-view/src/create/mod.rs` | 2 | G5 | S1 GREEN: `step2_gate` |
| `crates/refugium-view/tests/create_round.rs` | 7 | G5 | S1 RED: `create_step2_complete` deleted (replaced by `step2_gate_order`); `stop_4_unticked_sibling_is_an_answer` (row below) |
| `crates/refugium-view/tests/create_round.rs` | 7 | G6 | S2 RED: `create_step2_sibling_tick`, `create_step2_sibling_list`, `create_step4_consents`, `create_step4_guided_consent_text`, `create_change_after_minted` (rows below); `create_keys_kept_on_other_step2_change` unchanged (the untick still keeps the keys); `stop_4_unticked_sibling_is_an_answer` as its G5 line |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G7 | S1 RED: F-1 |
| `crates/mr-gui/tests/node_screen.rs` | 1 | G7 | S1 RED: F-1 |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G7 | S1 RED: F-1 |
| `crates/refugium-view/tests/create_round.rs` | 5 | G8 | S1 RED: F-1 |
| `crates/refugium-view/tests/watch_support/mod.rs` | 1 | G8 | S1 RED: F-1 |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G9 | S4 RED: F-5 (`walk1_n1_steps_open_at_top`, row below) |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G10 | S4 RED: `round_blocks_keep_their_look`'s LOOKS row `node-signin` names element `signin-value`, Plex Sans (R-4; row below); the selectable-blocks list unchanged |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G11 | S7 RED: `round_screens_selectable_blocks`' step 2 expectation (row below): no `create-letter-refusal`; `create-gate-notice` and `create-cleared-notice` |
| `crates/mr-gui/ui/round/create.slint` | 1 | G11 | S7 GREEN: gone with the letter field |
| `crates/mr-gui/src/create_round.rs` | 1 | G12 | S7 GREEN: `CrSeat.letter-label` gone |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G12 | S7 RED: `stop_8_inputs_disabled_during_mint` (row below) |
| `crates/refugium-view/src/create/mod.rs` | 1 | G12 | S1 GREEN: the doc comment goes with `set_seat_letter` |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 1 | G13 | S7 RED: `stop_8_inputs_disabled_during_mint` looks for the button spoken "Remove Ann" (row below) |
| `crates/mr-gui/ui/round/create.slint` | 1 | G13 | S7 GREEN: the quiet Remove (`PersonCard`) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G14 | S5 RED: F-4 (`walk1_n1_steps_open_at_top`: Create's two `tab_to(&app, "Continue")` become "Continue to Plate plan"; the third is Restore's, unchanged) |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 4 | G15 | S2 RED: F-3 after each |
| `crates/mr-gui/tests/node_screen.rs` | 1 | G15 | S2 RED: F-3 after it |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G15 | S2 RED: F-3 after it |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G16 | S6 RED: `round_screens_contrast` (row below) |
| `crates/mr-gui/ui/round/balance.slint` | 1 | G17 | S4 GREEN: its `Section` becomes `PageTitle` |
| `crates/mr-gui/ui/round/create.slint` | 1 | G17 | S4 GREEN: `Section` goes (`StepHead`) |
| `crates/mr-gui/ui/round/restore.slint` | 1 | G17 | S4 GREEN: `Section` goes (`StepHead`) |
| `crates/mr-gui/ui/round/send.slint` | 1 | G17 | S4 GREEN: its `Section` becomes `PageTitle` |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G18 | S4 RED: `round_blocks_keep_their_look`'s LOOKS row `create-card` takes `Theme.body-size` (D24-E33 (3); row below); the selectable-blocks list unchanged |

Rules for what the greps cannot list (each change is named in its RED commit's
message):
- **F-1** (the start row; S1 RED). Code that builds step 2's rows from a fresh Create
  uses the start row as the first row it adds: in the model `m.participants()[0]` in
  place of the first `m.add_participant()`; on the bridge
  `slint::Model::row_data(&b.get_rows(), 0).unwrap().id` in place of the first
  `b.invoke_add_participant()`; the `set_role` that follows is kept (a no-op for
  Creator). Nothing else in the test changes.
- **F-2** (the seat's seed). In the model (S1 RED): `assert_eq!(m.set_seat_letter(s,
  "X"), None)` becomes `assert!(m.choose_seat_seed(s, 'X'))`. On the bridge (S7 RED):
  `b.invoke_set_seat_letter(i, "X".into())` becomes `b.invoke_choose_seed(i,
  "X".into())` (until then S1's controller maps the old callback). Where X is ticked in
  no kit at that point, the test first ticks X in the kit of the row that holds the seat's present
  letter (in `example()`: Ann's for seat 0, Ben's for seat 1); a lower-case X becomes
  upper case.
- **F-3** (the first-word ticks; S2 RED). Every fixture or test that sets the
  other-cards tick then ticks each first-word check, after its seats are chosen: in the
  model `for c in m.first_word_checks() { m.set_first_word_tick(c.letter, true) }`; on
  the bridge, for each row of `b.get_first_words()`,
  `b.invoke_toggle_first_word(row.letter)`.
- **F-4** (the bar; S5 RED). A press of Create's in-page "Continue" becomes a press of
  the bar's "Continue to <the next rail title>" (step 4 Minted: "Continue to Plate
  plan"); Mint keeps its label "Mint".
- **S1 RED**: `create_round_behaviour.rs`'s `create_screens_render_model` looks for
  `create::LETTER_HELP` (the whole help: `shows_line` matches a whole label) in place of
  the old hint text, which S1's GREEN replaces on screen.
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
- **STOP 2, `status_bar_state_text_block`** (`round_screens.rs`; its own commit
  `RED(S4): status_bar_state_text_block's marker, and mr_panel_mono_substitutes (STOP
  2)`, after `RED(S4): numerals, kickers, heads, type roles` and before `GREEN(S4)`). Its
  scroll marker inside `RoundPage` is the element spoken "Who holds each seat?" (step
  2's `PageTitle`, F-5) in place of "People and roles" (the old `Section`), and its
  `expect` reads "the step's page title in the page"; every assertion and its order
  unchanged. It fails at that commit (no `PageTitle` before GREEN: "the step's page
  title in the page") and passes at `GREEN(S4)`.
- **STOP 2, `mr_panel_mono_substitutes`** (`crates/refugium-view/tests/mr_panel.rs`, new,
  in the same commit; D24-E33 (19)): `MONO_SUBSTITUTES` is `[('\u{0394}',
  '\u{2206}')]`; `for_mono("Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from
  the preset")` is the same text with "∆" (U+2206) first; `for_mono("σ_base … § → ≈ ·
  abc")` is unchanged. At that commit the file does not build (no `for_mono`); it
  passes at `GREEN(S4)`. It is not a step row (S4's filter keeps its 7 rows).
- **STOP 3, `page_nodes`** (`round_screens.rs`'s helper, used by
  `walk1_n2_not_reachable_text_once_on_the_page` and, through `page_overlaps`, by
  `walk1_n3_text_clear_of_buttons`; its own commit `RED(S5): page_nodes, focused and
  step 4's head until S8 (STOP 3)`, after `RED(S5): the action bar and the rail` and
  before `GREEN(S5)`). A node held by a `RoundPage` (a descendant of an element
  `ElementHandle::find_by_element_type_name(app, "RoundPage")` returns) is kept when
  its top and bottom lie within the band between the flow's header and the status bar
  and within that page's own top and bottom (each ± 0.5 px): the part of the page its
  `Flickable` draws. A node held by no `RoundPage` keeps the band alone, as today. No x
  filter is added. Every assertion of both tests and its order unchanged. It passes at
  that commit and at `GREEN(S5)`.
- **STOP 3, `focused`** (`round_screens.rs`, in the same commit): when more than one stop
  lies inside the one visible ring, the focused stop is the one the ring sits 4 px
  around (its x and y the ring's plus 4 px, its width and height the ring's less 8 px,
  each within 1 px: `FocusRing`'s "x/y -4px, its own size + 8px"); one stop inside the
  ring is taken as before; any other case is the error as before. No assertion changes.
- **STOP 3, `create_page_heads_on_screen`** (`round_screens.rs`, in the same commit): on
  the tour window "Create step 4" only, while nothing stands under the intro
  (`next_top` finds no element), the intro's 26 px is not measured; an element under
  it is measured at 26 px as before, and every other check, and every other window
  ("Create step 4, Minted" included), is unchanged. From S5 to S7 that window's page
  holds its head alone (§8.3 "The action bar": step 4's in-page Mint is gone; "First-word
  checks" come at S8). S8's RED removes the exemption (row there).
- **STOP 4, `create_screens_render_model`** (`create_round_behaviour.rs`; its own commit
  `RED(S7): create_screens_render_model opens the letter table; create_action_bar_keyboard
  counts the reason's stops (STOP 4)`, after `RED(S7): step 2's page` and its row fix,
  before `GREEN(S7)`). Its step 2 part presses "Show the letter table"
  (`press(&app, "Show the letter table")`) after `fill_steps_1_and_2(&app)` and before
  reading the table: the table is closed when Refugium starts (§8.3 "Step 2's page", item
  2; R-10). Every assertion and its order unchanged. It fails at that commit (no such
  button) and passes at `GREEN(S7)`. It is not a step row (S7's filter keeps its 11
  rows); the table's mutants (the table not drawn when open, its header line dropped)
  fail its header line.
- **STOP 4, `create_action_bar_keyboard`** (`round_screens.rs`, in the same commit). Its
  step 2 part keeps "the reason is no Tab stop" for the bar's reason alone: no element
  inside `ActionBar` labelled with the reason has an `INTERACTIVE` role or is a
  `TextInput`, and the reason's text is exactly one stop of the Tab walk (step 2's gate
  notice under Creator's ticks, an amber block and so a stop, D24-E32 (7)). Every other
  assertion and its order unchanged. It fails at that commit on its count (no gate notice
  is drawn before GREEN: 0) and passes at `GREEN(S7)`.
- **F-5** (the step's head; S4 RED). `round_screens.rs`'s `step_heading` finds
  `PageTitle` (one on screen); `opens_at_top` checks that the one `StepKicker` is inside
  the content area within 40 px of its top and that the `PageTitle`'s label is the
  title; Create's titles become the page titles (`PAGE_TITLES`: "Who can spend, and
  when?", "Who holds each seat?", "Check, then mint the card", "What each kit gets"),
  Restore's stay its rail titles.
- `round_screens_keyboard`, `round_screens_min_target`, `round_screens_accessible_names`,
  `walk1_n2_not_reachable_text_once_on_the_page`, `walk1_n3_text_clear_of_buttons`,
  `walk1_n8_every_screen_fits_minimum_window`, `walk1_i1_save_by_tab_from_copy_all`,
  `walk1_n7_mint_reason_names_restores_card`, `tests/fonts.rs`, `tests/wizard_*.rs`
  and `tests/screenshots.rs` (but for the two re-blessed golden sets) are expected to
  pass unchanged (from S5, `walk1_n2_*` and `walk1_n3_*` with STOP 3's `page_nodes`,
  and every test that calls `focused` with STOP 3's `focused`). If one fails, the
  implementer reports which assertion and STOPs; it
  does not loosen it.

## Steps

Each step: its RED commit (the rows, failing; the rewritten tests), then its GREEN commit
(code until every row of the step and the whole suite pass). The filter line runs exactly
the step's rows; the phase-close count is the number of rows in the step's tables, and a
short or empty count is a FAIL. A row's **Catches** cell names the wrong implementation
its values are chosen to fail on; for the pure rules, `scripts/plan-walk2-pr2-check.py`
runs a model of each named mutant (its tag in parentheses) against the row's values
(part "mutants"). Every other named mutant, in a Catches cell or a "Build mutants" list,
has a line in `design/PLAN_walk2_pr2-witnesses.tsv` naming the part of the row's Expected
that shows the element the mutant changes (part "witnesses"). For the screen rows, the
step's "Build mutants" list is run by the implementer at GREEN in a scratch copy (never
committed): each mutant applied alone, the row run, the failing assertion line quoted in
the GREEN commit message.

### S1. Step 2's model (D24-E23)

Cites R-1, R-2, R-6, R-13 and D24-E33 (8), (9), (10) and (16).
Spec: §8.3 the step table's row 2, "Step 2's page", "Seat names", "Step 2's gate", "An
heir's seeds", "Cleared keys notice", "Key fields after a change", the journey rows at
step 2. Names: "refugium-view, `create`" above. Fixture rule F-1 (in every crate) and
F-2's model half apply in this RED commit.

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `step2_starts_with_one_creator` | "A new Create starts with one row whose role is Creator" | `CreateModel::new()`: `participants()` has one row; its role `Creator`, token `creator`, kit empty, name empty, `row_title` "Creator"; after `choose_preset("owner-heir")` no key field shows the Cleared text and `cleared_notice()` is `None`; `step2_gate()` reason "Tick the seeds Creator keeps, or remove them." | (empty-start) no row: the reason "Add a participant first."; (unroled-start) a row with no role: its title "New participant" |
| `step2_row_titles` | the row title | `row_title` of: Creator named "Ann" → "Ann"; empty-named rows → "Creator", "Co-signer 1", "Co-signer 2", "Heir 1", "Executor 1"; a row with no role → "New participant"; after Co-signer 1 is removed, the other still "Co-signer 2" | (token-title) the token, "cosigner1"; (no-number) "Co-signer"; (renumber) "Co-signer 1" after the removal |
| `step2_seat_choices` | seats choose among the kits' letters; Guided's disabled letters | `owner-heir`, Guided, Ann (Creator, B) and Ben (Heir, P): `seat_choices(0)` is B labelled "B · Ann" spoken "Seed B, kept by Ann", then P "P · Ben", in letter order, none chosen; `choose_seat_seed(0, 'C')` → false, seat 0 has none; `choose_seat_seed(0, 'B')` → true; then `seat_choices(1)`'s B is disabled with reason "Seed B already fills Owner. In Guided each seat has its own seed." and `choose_seat_seed(1, 'B')` → false; Ben ticks B too: B's label "B · Ann, Ben"; in Advanced `choose_seat_seed(1, 'B')` → true; back to Guided: seats 0 and 1 keep B; with no letter ticked in any kit `seat_choices(0)` is empty; D24-E33 (9): `2of3-heir`, Advanced, Ann (Creator, B and C), Cy (Co-signer, D), Ben (Heir, P), seats B, B, C, P, then Guided: `seat_choices(3)`'s disabled letters are B then C, B's reason "Seed B already fills Key 1 of 3. In Guided each seat has its own seed." and C's "Seed C already fills Key 3 of 3. In Guided each seat has its own seed."; D24-E33 (16): `example()` minted, step 5 open: `choose_seat_seed(0, 'B')` (seat 0's own letter) → true, `minted()` kept, both key records kept, `cleared_notice()` `None` | (any-letter) A to P offered (`choose_seat_seed(0, 'C')` true); (guided-shares) Guided letting seat 1 take B; (switch-drops) the shared B dropped at the switch to Guided; (holders-by-token) "B · creator"; (last-seat-named) "Seed B already fills Key 2 of 3."; (reselect-is-change) the card cleared by seat 0 choosing its own B again |
| `step2_letter_loss` | a letter no kit holds; the Executor role | from `example()` (keys given): Ben unticks P → seat 1 has no seed, its key field shows the Cleared text, seat 0's record kept; Ben ticks P again → seat 1 still has none; Ann and Ben both tick C and seat 0 chooses C (F-2's order), then Ann unticks C → seat 0 keeps C; Ben removed → seat 0 has none and every key field shows the Cleared text; a fresh `example()`: Ben takes the Executor role → his kit is empty, seat 1 has no seed, key 1 cleared; `toggle_kit_letter(ben, 'P')` then leaves his kit empty; D24-E33 (8): a fresh `example()`, Eve added with the Executor role and `set_heir_card(ben, HeirCard::Executor(Some(eve)))`: Eve takes the Co-signer role and ticks B → `heir_card(ben)` still `HeirCard::Executor(Some(eve))` and `path_request(TIP).heir_card` ["heir1=executor:"]; `open_step3` on the real mr on a Synced node (`connected(..)`) → `PathLine::Other`, its `shown.lead()` holding "mr: `--heir-card` value 1: the executor names no helper role (the run declares no helper role)"; Eve takes the Executor role again → `path_request(TIP).heir_card` ["heir1=executor:helper1"] | (orphan-kept) seat 1 keeping P after the untick; (executor-keeps-ticks) the Executor's kit still [P]; (any-untick-clears) seat 0 losing C while Ben holds it; (fallback-sealed) Ben's mode Sealed once Eve is a Co-signer ("heir1=sealed"); (executor-forgotten) the mode not back once Eve is an Executor again |
| `step2_seat_names_and_spends` | "Seat names": names and Spends | `seat_name`, `seat_spends` with `Dating::Live(Tip { height: 327_424, time: 1_792_634_352 })`: `owner-heir` @0 "Owner" "Alone, any time", @1 "Heir" "Alone, from block 1,260,000, about Oct 2042"; with `Dating::Unknown` @1 "Alone, from block 1,260,000"; `2of3-heir` @0 to @2 "Key 1 of 3" to "Key 3 of 3", each "With any 1 other key, any time", @3 "Heir"; `3of5-2heirs` @0 to @4 "Key 1 of 5" to "Key 5 of 5", each "With any 2 other keys, any time", @5 "Heir 1" "Alone, 409 days after each deposit", @6 "Heir 2"; each `-tr` form the same as its `wsh` form; `3of5-2heirs` @7 → `None` | (seat-number) "Seat @0"; (tr-none) `None` for a `-tr` form; (quorum-off-by-one) "With any 2 other keys" on `2of3-heir` |
| `step2_gate_order` | the gate, its texts, the first-of order | `owner-heir`, `step2_gate()` reason for: no row → "Add a participant first."; Ann (Creator, B) and a role-less row, seats B and none → "Pick a role for New participant."; Ann as Heir alone → "Make one person the Creator: the one making this setup, who keeps a seed of it."; Ann (Creator, B) and Cy (Creator, P), seats B, P → "Only one person can be the Creator: pick another role for Cy."; Ann (Creator, no tick) and Ben (Heir, P), seats none, P → "Tick the seeds Ann keeps, or remove them."; Ann (B), Ben (Heir, P), Eve (Executor), seats B, none → "Choose the seed for Heir."; Ann (B, C), Ben (P), seats B, P → "Seed C in Ann's kit fills no seat: choose it for a seat, or untick it."; Ann (B), Ben (Heir, B and P), seats B, P → "An heir cannot keep seeds that spend at any time: Ben keeps the seeds of Owner. Untick some of them, or pick another role for Ben."; Ann (B, C), Ben (B, P), seats B, P → the letter text first; Ann (B), Ben (P), seats B, P → enabled, no reason; `step_open(3)` follows the gate (R-11) | (seat-first) the seat item before the seeds item; (executor-needs-seed) Eve's empty kit failing; (first-creator-named) "pick another role for Ann."; (names-all-filled) "Ben keeps the seeds of Owner, Heir"; (heir-before-letter) the heir text before the letter text |
| `step2_gate_notices` | "one notice per item that fails", under the item it names; R-2, R-6 | three empty-named Creator rows, the second and third `row_notices(id).card` each ["Only one person can be the Creator: pick another role for Creator."], the first none; Ann (Creator, B, C, D) with seats B, none: Ann's `ticks` ["Seed C in Ann's kit fills no seat: choose it for a seat, or untick it.", "Seed D in Ann's kit fills no seat: choose it for a seat, or untick it."], `seat_notice(1)` "Choose the seed for Heir.", `seat_notice(0)` `None`; a role-less row with no tick: `card` ["Pick a role for New participant."] and `ticks` ["Tick the seeds New participant keeps, or remove them."]; Ben (Heir, B, P) with seats B, P: Ben's `ticks` holds the heir text; with no row, and with no Creator, no `row_notices` and no `seat_notice` holds "Add a participant first." or "Make one person the Creator" | (second-only) the notice under the second Creator row alone; (first-letter-only) one letter notice for Ann; (notice-for-no-creator) the no-Creator text under a row |
| `step2_heir_seeds_rule` | "An heir's seeds"; R-1 | `heir_any_time_seats(preset, filled)`: `owner-heir` [0, 1] → [0] (named "Owner"); `owner-heir` [1] → []; `2of3-heir` [1] → []; `2of3-heir` [1, 2] → [1, 2] ("Key 2 of 3, Key 3 of 3"); `3of5-2heirs` [1, 2] → []; `3of5-2heirs` [1, 2, 3] → [1, 2, 3] ("Key 2 of 5, Key 3 of 5, Key 4 of 5"); `3of5-2heirs` [5, 6] → []; `owner-heir-tr` [0] → [0]; `3of5-2heirs-tr` [0, 1, 2, 6] → [0, 1, 2]; and `step2_gate()` on `2of3-heir`, Guided, with Ann (Creator, B) and Ben (Heir, C, D and P), seats B, C, D, P: "An heir cannot keep seeds that spend at any time: Ben keeps the seeds of Key 2 of 3, Key 3 of 3. Untick some of them, or pick another role for Ben." | (names-all-filled) the heir seats named too; (threshold-off) `3of5-2heirs` refusing two Key seats; (tr-exempt) a `-tr` form passing |
| `step2_cleared_notice` | the cleared-keys notice; P-8, P-8b | `example()` (keys given), each sequence from a fresh one: seat 1 chooses O (Ben ticks O first) → "A change cleared the key record of Heir at step 3: paste each again there."; then seat 0 chooses C (Ann ticks C first) → "… of Owner, Heir at step 3 …"; then seat 0's key typed again (REC0) and `choose_slot_table(Classic)` after `set_level(Advanced)` (a step 1 change clearing a field that held text) → "A change at step 1 cleared every key record at step 3: paste each again there."; a fresh one: the same slot-table change → the step 1 text, then seat 0's key typed again and seat 0 chooses C (Ann ticks C first) → still the step 1 text; a fresh one: seat 1 chooses O, then the gate made to pass and `open_step(3)` → `None`; a fresh `owner_heir()` (no key typed): seat 1 chooses O → `None`; D24-E33 (10): a fresh `example()`: seat 0 chooses C and seat 1 chooses O (Ann ticks C and Ben ticks O first) → "… of Owner, Heir at step 3 …"; then `set_level(Advanced)` and `choose_slot_table(Classic)` (a step 1 change; both key fields show the Cleared text, none holds text) → still "A change cleared the key record of Owner, Heir at step 3: paste each again there." | (change-order) "of Heir, Owner"; (step2-replaces) the step 2 text after the step 1 text; (kept-after-open) the notice after step 3 opened; (any-change) a notice though no field held text; (any-step1-replaces) the step 1 text after a step 1 change that cleared no field holding text |
| `step2_glance` | "Your setup at a glance": rows, sentence, Copy's text | `owner_heir()` before any seat is chosen, `Dating::Unknown`: rows ["Owner", "Alone, any time", "not chosen", "nobody yet"], ["Heir", "Alone, from block 1,260,000", "not chosen", "nobody yet"]; seats B and P chosen: ["Owner", "Alone, any time", "B", "Ann"], ["Heir", "Alone, from block 1,260,000", "P", "Ben"]; Ben ticks B too: Owner's "Held by" "Ann, Ben"; `sentence` "This shape has 2 seats. In Guided each seat needs its own seed phrase."; Advanced: "This shape has 2 seats. One seed may fill several seats, with mr's consent at step 4."; `copy_text` in Guided with B and P (Ben not holding B) exactly "Your setup at a glance\nOwner: spends Alone, any time; seed B; held by Ann\nHeir: spends Alone, from block 1,260,000; seed P; held by Ben\nThis shape has 2 seats. In Guided each seat needs its own seed phrase." | (holders-by-token) "creator" as a holder; (copy-no-sentence) the copy without the last line; (empty-seed) an empty seed cell in place of "not chosen" |
| `create_step2_letter_table` | (rewritten) the letter help in place of the hint | its last assertion compares `create::LETTER_HELP` with the spec's help text ("Tick the letter of each seed phrase this person keeps in their kit. … and the card must be minted again."); the table part unchanged | |
| `stop_4_unticked_sibling_is_an_answer` | (rewritten) the tick is no part of step 2's gate | `step2_complete()` becomes `step2_gate().enabled`; otherwise unchanged | |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=step2_starts_with_one_creator) | test(=step2_row_titles) | test(=step2_seat_choices) | test(=step2_letter_loss) | test(=step2_seat_names_and_spends) | test(=step2_gate_order) | test(=step2_gate_notices) | test(=step2_heir_seeds_rule) | test(=step2_cleared_notice) | test(=step2_glance) | test(=create_step2_letter_table) | test(=stop_4_unticked_sibling_is_an_answer)'` (12 rows).

GREEN: `create/seats.rs`, `CreateModel`'s step 2 as "Names", the texts; mr-gui's
controller as "Names" (`set-seat-letter` mapped). Commits: `RED(S1): step 2's model`;
`GREEN(S1): step 2's model` (item 5 closes at S7).

### S2. Steps 3 and 4's model, Mint's gate (D24-E24, D24-E25)

Cites R-7. Spec: §8.3 the step table's row 3, "The path for each seat" (from "Step 3
shows, after its intro"), "Other Refugium cards", "First-word checks", "Gating this
round", "Key fields after a change". Fixture rule F-3 applies in this RED commit.

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `step3_seat_path_parse` | "A seat's path is read from mr's line" | with L1 = "mr: create needs a key for every seat: typed @0 at m/270028'/1'/0', typed @1 at m/270028'/1'/1'; `mr` never generates a seed" and L2 = the same with "typed @10 at m/270028'/1'/10', typed @1 at m/270028'/1'/1';": `seat_path(L1, 0)` "m/270028'/1'/0'", `seat_path(L1, 1)` "m/270028'/1'/1'", `seat_path(L1, 2)` `None`, `seat_path(L2, 1)` "m/270028'/1'/1'" | (greedy-semicolon) stopping only at `;`; (comma-only) stopping only at `, `; (no-at) matching `typed @1` without ` at ` |
| `step3_seat_blocks` | step 3's seat blocks | `example()` on a Synced node after its path call: `seat_blocks` lines "Owner · seed B · Ann" and "Heir · seed P · Ben", paths "m/270028'/1'/0'" and "m/270028'/1'/1'", `key_spoken` "Key record for Owner" and "Key record for Heir"; the node then Node not reachable: both paths `None`; a path call answered by `Fake::Refused("x")` (the "Correct what mr names" state): both paths `None` | (path-while-waiting) a path kept from the earlier result while the node is not Synced; (seat-number-line) "Seat @0 · seed B · Ann" |
| `step3_path_call_attests` | the path call always attests; Mint's request too | with the tick ticked and unticked: `path_request(TIP).no_other_cards_on_these_paths` true and `mint_request(TIP).no_other_cards_on_these_paths` true; `example()` unticked, `open_step3` on the real mr: `path_line` is `PathLine::Paths` (mr's "mr: create needs a key for every seat:" line), not the sibling refusal | (tick-driven) the field taken from the tick (the unticked path line then mr's "mr: the sibling question is mandatory") |
| `step3_other_cards_tick_no_change` | "Ticking or unticking it runs no call and is not a change after Minted" | `example()` minted, step 5 open: untick → `minted()` kept, `step_open(5)` true, both records kept, `save_gate().enabled` true, no `api::create` call; tick again: the same; a Mint begun (`begin_mint`), the tick toggled twice, then `finish_mint` with its result → Minted (not dropped as a changed input) | (tick-is-change) the card cleared by the untick, as today's `set_sibling_tick` does |
| `mint_gate_order` | Mint's gate, §8.3's order | `example()` with F-3's ticks, on a Synced node, `mint_gate(node).reason`: a Mint job running → its line "Refugium is minting the card."; no job, tick unticked → "Mint waits for your answer about other cards (step 3)."; tick ticked, one first-word check unticked → "Mint waits until you tick each seed's first-word check."; both ticked, seat 1's key field empty → "Mint waits for a key record for every seat and a synced node (Node: Synced)."; all given → enabled; with the tick unticked and a key missing → the other-cards text; a consent offer's gate equals Mint's | (first-word-before-cards) the first-word text first; (keys-before-ticks) the key-record text first; (job-after-ticks) the job's line after the ticks' texts |
| `first_word_checks_rule` | one tick per distinct seat letter, first-use order, kept per letter | `2of3-heir`, Advanced: Ann (Creator, B and C), Cy (Co-signer, D), Ben (Heir, O and P); seats C, B, C, P: `first_word_checks` labels "Seed C (Ann): its first word is between cactus and copper", "Seed B (Ann): its first word is between avoid and cable", "Seed P (Ben): its first word is between useless and zoo", in that order, none ticked; tick C and P; seat 3 chooses O → checks C (ticked), B, O (unticked), P gone; seat 3 chooses P again → P unticked; Ann renamed "Anne" → C still ticked, label "Seed C (Anne): …"; Cy ticks C → C still ticked, label "Seed C (Anne, Cy): …" | (alphabetical) the order B, C, P; (per-seat) four ticks; (sticky) P back ticked |
| `first_word_ticks_no_change` | a first-word tick is no change after Minted | `example()` minted, step 5 open: untick B's check → card kept, step 5 open, save enabled, no call; Mint now disabled with "Mint waits until you tick each seed's first-word check." | (tick-is-change) the card cleared by the untick |
| `create_step2_sibling_tick` | (rewritten) the request always attests; the tick's new text | `mint_request(TIP).no_other_cards_on_these_paths` true ticked and unticked; `create::SIBLING_TICK` is "No other mr1 or md1 card of mine is on these paths" | |
| `create_step2_sibling_list` | (rewritten) no sibling list | its first loop unchanged; the unticked path line and Mint part deleted (replaced by `step3_path_call_attests` and `mint_gate_order`) | |
| `create_step4_consents` | (rewritten) a refusal naming no consent from the recorder | the two unticked Mints get mr's refusal from `api.fake(Fake::Refused("the sibling question is mandatory: pass every existing mr1 or md1 card of yours on these origin paths with --sibling CARD, or attest there is none with --no-other-cards-on-these-paths"))` with the tick ticked; the rest unchanged | |
| `create_step4_guided_consent_text` | (rewritten) as `create_step4_consents` | its unticked Mint likewise | |
| `create_change_after_minted` | (rewritten) the tick is no longer a change | the "step 2 sibling" case deleted (replaced by `step3_other_cards_tick_no_change`); "step 2 letter" per F-2 | |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=step3_seat_path_parse) | test(=step3_seat_blocks) | test(=step3_path_call_attests) | test(=step3_other_cards_tick_no_change) | test(=mint_gate_order) | test(=first_word_checks_rule) | test(=first_word_ticks_no_change) | test(=create_step2_sibling_tick) | test(=create_step2_sibling_list) | test(=create_step4_consents) | test(=create_step4_guided_consent_text) | test(=create_change_after_minted)'` (12 rows).

GREEN: as "Names"; mr-gui wires `toggle-first-word` and `first-words`. Commits:
`RED(S2): steps 3 and 4's model`; `GREEN(S2): steps 3 and 4's model` (items 6 and 7
close at S8).

### S3. Numerals, page heads, rail, action bar, step 1's cards: the model (D24-E18, D24-E21, D24-E22)

Cites D24-E33 (7). Spec: §8.3 "Numerals", "Each step's page", "The action bar", "The rail", "Step 1's
cards"; §12.1's rail paragraph.

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_texts_are_the_specs` | every new text verbatim | each `(at, text)` of `create::texts::WALK2_SPEC` and of `restore::texts::KICKER`, `KICKER_SPOKEN` occurs in `design/SPEC_ui_refugium_wallet.md` with whitespace folded (as `wizard_texts.rs` reads it); `WALK2_SPEC` holds every constant "Names" lists for `texts.rs` | a constant with a word changed (one of `PAGE_INTROS` with "Pick a shape" for "Pick one shape") |
| `create_kickers_and_numerals` | Roman discs and kickers, Arabic speech | `create::kicker(1)` "STEP I OF IX", `kicker(2)` "STEP II OF IX", `kicker(5)` "STEP V OF IX", `kicker_spoken(2)` "Step 2 of 9"; `restore::texts::kicker(6)` "STEP VI OF VI", `kicker_spoken(6)` "Step 6 of 6"; `CreateModel::rail()` numerals "I" to "IX" (6 to 9 too), `number` 1 to 9; `RestoreModel::rail()` numerals "I" to "VI" | (arabic-disc) numeral "1"; (spoken-roman) "Step II of 9"; (create-of-six) "STEP II OF VI" on Create |
| `create_page_heads` | each step's page title and intro | `page_title(1)` to `page_title(5)` and `page_intro(1)` to `page_intro(5)` as §8.3's table; the rail's titles stay "Setup", "People and roles", "Seeds and keys", "Check and mint", "Plate plan" | (rail-title-as-page-title) `page_title(1)` "Setup" |
| `create_rail_statuses` | the rail's statuses | `rail()` statuses of steps 1 to 5: a new model → all `None`; `owner-heir` chosen → step 1 `Done` (it is the current step: a status shows there too), the rest `None`; `owner_heir()` → steps 1, 2 `Done`, 3 `None`; with both records and the tick unticked → 3 `None`; ticked → 3 `Done`; Ben unticks P after the records were given (gate failing) → 2 `None`, 3 `None` (not reached); Ben ticks P and seat 1 chooses P again → 3 `Attention` (the Cleared text shows); minted → 4 `Done`, 5 `None`; then seat 1's key field edited (the card cleared) → 4 `Attention`; Mint again → 4 `Done`; steps 6 to 9 `None` | (attention-unreached) step 3 `Attention` while it cannot be opened; (done-keys-only) step 3 `Done` with the tick unticked; (sticky-attention) step 4 `Attention` after the next Minted; (current-no-status) no status on the current step |
| `create_action_bar` | the bar's buttons and reason, by step | `action_bar(node)`: step 1 no preset → back none, primary "Continue to People and roles" disabled, reason "Pick a shape for this setup first."; step 2 → back "Back to Setup", primary "Continue to Seeds and keys" with `step2_gate`'s reason; step 3 → "Back to People and roles", "Continue to Check and mint" enabled, no reason; step 4 before Minted → "Back to Seeds and keys", primary "Mint" (`opens` `None`) with `mint_gate`'s reason; step 4 Minted → primary "Continue to Plate plan" enabled, `mint_secondary` "Mint" with `mint_gate`'s state; step 5 → "Back to Check and mint", no primary | (page-title-label) "Continue to Who holds each seat?"; (no-mint-when-minted) no Mint secondary once Minted; (reason-on-step3) a reason on step 3 |
| `step1_preset_cards` | the cards' data | `preset_card` with `Dating::Unknown`: `owner-heir` title "Owner and heir", blurb "One seed for you, one for your heir. Simple, and a good first setup.", lines ("You: any time", not heir), ("Your heir: from block 1,260,000", heir); `2of3-heir` "2-of-3 and heir", lines "Any 2 of 3 keys: any time", "Your heir: from block 1,260,000"; `3of5-2heirs` "3-of-5 and two heirs", lines "Any 3 of 5 keys: any time", "Heir 1 alone: 409 days after each deposit", "Heir 2 alone: from block 1,260,000", `heir_note` "Heir 1's wait starts again with each deposit: the key holders must move each deposit within 409 days, or heir 1 can spend it."; with `Dating::Live(Tip { height: 327_424, time: 1_792_634_352 })`: "Your heir: from block 1,260,000, about Oct 2042"; `owner-heir-tr`'s title "Owner and heir (taproot)", its blurb and lines `owner-heir`'s; each `description` the third field of `TEMPLATE_PRESETS`; `heir_note` `None` but on the two `3of5-2heirs` cards; `preset_cards` in Guided three, in Advanced six (each followed by its `-tr` form); `spoken` (D24-E33 (7)): `owner-heir` with `Dating::Unknown` exactly "One seed for you, one for your heir. Simple, and a good first setup.\nYou: any time\nYour heir: from block 1,260,000\nthe owner spends any time, the heir after the epoch deadline"; `3of5-2heirs` with `Dating::Unknown` exactly "Five key holders, and two heirs with different waits.\nAny 3 of 5 keys: any time\nHeir 1 alone: 409 days after each deposit\nHeir 2 alone: from block 1,260,000\nHeir 1's wait starts again with each deposit: the key holders must move each deposit within 409 days, or heir 1 can spend it.\n3-of-5, or heir 1 after older(65535) (per UTXO: the quorum refreshes each within about 410 days), or heir 2 after the deadline" | (no-taproot) the `-tr` title without " (taproot)"; (heir-note-all) a heir-1 line on every card; (name-as-title) "owner-heir" as the title; (spoken-no-heir-note) `spoken` without the heir-1 line; (spoken-space-joined) the parts joined by " " |
| `create_dating_from_session_tip` | R-9 | `cards::dating`: a new node → `Dating::Unknown`; after a Synced Connect at blocks 100 / mediantime M → `Live(Tip { height: 100, time: M })`; that node then Node not reachable (a failed Balance read) → still `Live` with the same tip | (synced-only) `Unknown` once the node is not Synced |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=create_texts_are_the_specs) | test(=create_kickers_and_numerals) | test(=create_page_heads) | test(=create_rail_statuses) | test(=create_action_bar) | test(=step1_preset_cards) | test(=create_dating_from_session_tip)'` (7 rows).

Commits: `RED(S3): numerals, heads, rail, bar, cards: model`; `GREEN(S3): numerals,
heads, rail, bar, cards: model` (items 1, 3 and 4 close at S4, S5, S6).

### S4. Numerals, kickers, page heads, type roles, the status bar (D24-E18, D24-E19)

Cites R-4, R-5 and D24-E33 (1) to (6), (15), (17), (18) and (19). Spec: §5.1's
`text-muted` row, §5.2 "Type roles", §8.3 "Numerals" and "Each step's page", §12.1's
rail paragraph. Fixture rule F-5 applies in this RED commit; `fonts.rs`'s helpers move
to `tests/common/mod.rs` ("Test seams").

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `round_rail_roman_discs` | Roman discs; the rail still spoken in Arabic | in the tour's "Create step 2" and "Restore step 2" windows: the rail's disc texts top to bottom "I" to "IX" (Create; the disabled 6 to 9 too) and "I" to "VI" (Restore); each step's accessible label starts "Step <n>, <title>, <state>" with Arabic `n` ("Step 2, People and roles, current step" on Create, which S5 extends with its status; "Step 2, Card, current step" on Restore) | (arabic-disc) disc text "1"; (spoken-roman) "Step II, People and roles, current step" |
| `round_step_kickers` | each step page's kicker, spoken; none on the four other screens | Create steps 1 to 5 and Restore steps 1 to 6 (the tour's windows, Restore step 1 opened from the rail): exactly one `StepKicker`, its text `kicker(n)` and accessible label `kicker_spoken(n)`, above the `PageTitle` (smaller y) and no other text of the step page above it; on Restore step 1 the title "Node"; the Node screen (both tour windows), Balance, Receive and Send: no `StepKicker` | (kicker-on-node-screen) a kicker on the Node screen; (spoken-text) the label "STEP II OF IX" |
| `create_page_heads_on_screen` | the page head's texts and spacing | at 1890 x 1400, each Create step: the `PageTitle`'s text `page_title(n)`, the `PageIntro`'s `page_intro(n)`; the kicker's bottom to the title's top 8 px (0.5), the title's bottom to the intro's top 8 px, the intro's bottom to the next element's top 26 px; the intro at most 680 px wide; its `line-height-factor` 1.55 / 1.3 (± 0.001, D24-E33 (5)); each Restore step 2 to 6: the title its rail title, no `PageIntro`, the title's bottom to the next element's top 26 px (D24-E33 (6)); Restore step 1: the title "Node"'s bottom to the next element's top 26 px; the Node screen (both tour windows): 20 px (D24-E33 (6), R-4) | (intro-full-width) an intro as wide as the column; (rail-title) "Setup" as step 1's title; (factor-as-written) the intro's `line-height-factor` 1.55; (restore-gap-18) 18 px under Restore's title |
| `round_type_roles` | §5.2's roles on the round's screens and the status bar; R-4, R-5 | each screen of the tour (and Restore step 1): the kicker's look Plex Sans 12 px 400, letter spacing 2.16 px, `#8FA8C8`; every `PageTitle` (Create, Restore, Node, Balance, Receive, Send) Cinzel 34 px 600, 1.36 px, `text`; every `PageIntro` Plex Sans 15 px 400, `text-muted`; the section titles "What mr printed" (on Create, Restore, Balance, Receive and Send: D24-E33 (15)), "Export each seat's key at this path", "This Mint was refused", "Kits" and "Closing checklist" Cinzel 19 px 600, 0.57 px; Create step 4's card strings Plex Mono 15 px; Restore step 2's "Card strings" field text Plex Mono 14 px (D24-E33 (3)); step 2's Name field's text Plex Sans; the Node form's "Cookie file" (Sign in with) Plex Sans at `body-size`; the status bar's state name Plex Sans 14 px 500 `text`; in the shot `dashboard-overview-signet` of `mr_gui::screenshot::render_all_with` (the stand-in shell, `round: false`) the footer's label Plex Mono 14 px 400 (D24-E33 (1)); and on Create and Restore (but the Node form on Restore step 1, R-4) every text item's look is a row of §5.2's table, a look §8.3 gives (the "Selected" chip, the glance card's column headers, a card's path lines in the body role at 14 px), the Name field's text (Plex Sans 14 px, R-5), an amber notice's (`amber`; `body-size` for the running job's text, the Minted text, an interrupted result and an amber result line, `body-min` for every other: D24-E33 (2)), step 5's "<token>: <name>" block's (Plex Sans 14 px 400 `text`: D24-E33 (17)), or one of: the rail's numerals (Cinzel 700 12 px) and titles (Plex Sans 14 px, 600 on the current step, 400 otherwise: D24-E33 (4)), button labels, the header's and the status bar's other texts, a tick's check mark (Plex Sans 14 px 400 `on-frost`: D24-E33 (18)); no text item whose colour is fully transparent is checked (`PanelRow`'s layout copy, never drawn); at S4 this part skips the window "Create step 2" (its row token goes at S7) | (section-20) Restore's titles left at 20 px; (mono-name) the Name field in Plex Mono; (mono-status) the state name in Plex Mono; (muted-kicker) the kicker `text-muted`; (panel-18) "What mr printed" at 18 px; (footer-all-sans) the stand-in footer's label in Plex Sans; (strings-15) the "Card strings" field at 15 px; (rail-label-role) the rail's titles `text-muted` 400 on the current step; (mono-plate-plan) the "<token>: <name>" block in Plex Mono |
| `round_screens_fonts` | G-18 on the round's screens ("the font test walks the round screens") | every text item of every tour window is drawn from one of the app's own faces, every character in that face's cmap (`common::face_for`, as `fonts.rs`) | a text asking for a family the app does not ship |
| `walk1_n1_steps_open_at_top` | (rewritten) F-5 | as today with F-5's `step_heading` and `opens_at_top`, Create's titles the page titles | |
| `round_blocks_keep_their_look` | (rewritten) R-4, D24-E33 (2), (3) and (17) | LOOKS row `node-signin` names element `signin-value`: `SelectableText`, `Theme.body`, `Theme.body-size`, `Theme.text`; `node-address` unchanged (`value-block`, `Theme.mono`); `create-card` Plex Mono, `body-size`, `text` (D24-E33 (3)); the amber notices' sizes as today (D24-E33 (2)); `create-plate-plan` Plex Sans, `body-min`, `text` (D24-E33 (17)) | |

Build mutants (S4 GREEN): `CrRail.numeral` filled with the number
(`round_rail_roman_discs`); `NodeForm` drawing its kicker whatever `kicker` holds
(`round_step_kickers`, the Node screen); `StepKicker`'s label its text
(`round_step_kickers`); `PageIntro` without `max-width`, and its `line-height-factor`
1.55, and `StepHead` with 18 px under a title with no intro
(`create_page_heads_on_screen`, each alone); Restore's titles left `font-size: 20px`, and
`GuardedField`'s `font-family` ignored, and the `Footer` state name left
`Theme.mono`, and the `Footer` state name `Theme.body` whatever `round`, and
`create-plate-plan` left `Theme.mono`, and Restore's "Card strings" field at
`Theme.body-size` (`round_type_roles`, each alone); `StepKicker` with `font-family:
"Inter"` (`round_screens_fonts`); `round_fields::panel_view` drawing mr's lines without
`mr_panel::for_mono` (`round_screens_fonts`); `create-card` left at `Theme.body-min`
(`round_type_roles`); `NodeForm` with 20 px under its title whatever `kicker`
(`create_page_heads_on_screen`); `signin-value` with `font-family: Theme.mono`
(`round_blocks_keep_their_look`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=round_rail_roman_discs) | test(=round_step_kickers) | test(=create_page_heads_on_screen) | test(=round_type_roles) | test(=round_screens_fonts) | test(=walk1_n1_steps_open_at_top) | test(=round_blocks_keep_their_look)'` (7 rows).

GREEN also re-blesses `shell-start` and `shell-start-narrow` in their own commit
(`goldens: walk-2 PR 2 status bar state name`), right after the GREEN commit; the step's
gate runs on that commit. Commits:
`RED(S4): numerals, kickers, heads, type roles`; `GREEN(S4): numerals, kickers, heads,
type roles`, closes build impact 1 and 2.

### S5. The action bar and the rail (D24-E21)

Spec: §8.3 "The action bar", "The rail", the journey row "2 to 5 | presses 'Back to …'".
Fixture rule F-4 applies in this RED commit.

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_action_bar_on_screen` | the bar's place, look, buttons and reason | Create step 2 at 1440 x 700 with eight rows (the page scrolls): one `ActionBar`; scrolling the page by a wheel of -400 px leaves the bar's y unchanged; its bottom is the status bar's top (0.5 px); its x range is the page column's (from the rail's right edge to the window's); height at least 72 px; `Theme.panel` ground; Back "Back to Setup" 20 px from its left, "Continue to Seeds and keys" 20 px from its right; while the gate fails, the reason text between them, right of Back and left of Continue; at 959 x 625 (narrow) the bar spans the window; at 360 x 560 the reason above both buttons (its bottom above their tops) and the bar taller than at 1440; step 4 Minted: "Mint" left of "Continue to Plate plan"; step 5: Back only; no button labelled "Continue" or "Mint" inside the page's `RoundPage` on any step; Restore's steps 2 to 6 show no `ActionBar` | (bar-in-page) the bar inside the page's scroll (its y moves); (reason-beside-narrow) the reason beside the buttons at 360 px; (in-page-continue) an in-page Continue left on a step |
| `create_action_bar_keyboard` | "Keyboard order: the page's controls first, then Back, then the bar's right buttons from left to right"; the reason spoken | Create step 4 Minted: from the page's last stop, Tab focuses "Back to Seeds and keys", then "Mint", then "Continue to Plate plan"; Shift+Tab from Back returns to the page's last stop; step 2 with the gate failing: "Continue to Seeds and keys"'s accessible description is the bar's reason; the bar's reason is no Tab stop (from S7, step 2's gate notice with the same text is one stop in the page, STOP 4) | (bar-first) the bar's buttons before the page's controls |
| `create_rail_on_screen` | the rail's note and statuses | Create step 2 (`owner_heir` filled through the bridge): under the steps and their reason line (its top below that line's bottom), the note "Go back to any step you have reached: what you entered is kept, also through Back to start, until you close Refugium." in the hint role (Plex Sans 14 px, `text-muted`), no Tab stop; step 1's row after its title a 16 px `Icon` with `d` `M5 12l5 5 9-10`, stroke `Theme.ice`, its label "Step 1, Setup, reached, done"; step 2's label "Step 2, People and roles, current step, done" with the same icon; after Ben ticks O, seat 1 chooses O (its typed record cleared) and Ben unticks P (the gate passing again): step 3's label "Step 3, Seeds and keys, reached, needs attention" with a 16 px warning icon in `Theme.amber`; the discs keep their numerals; the stand-in wizard's rail labels unchanged (`wizard_behaviour.rs` passes) | (status-replaces-state) ", done" in place of "current step"; (no-status-current) no status on the current step |
| `walk1_n1_steps_open_at_top` | (rewritten) F-4 | Create's two `tab_to(&app, "Continue")` presses become "Continue to Plate plan" | |

Build mutants (S5 GREEN): `ActionBar` placed inside `body` (`create_action_bar_on_screen`);
the reason kept beside the buttons at every width (`create_action_bar_on_screen`); the bar
before the page in the window's tree (`create_action_bar_keyboard`); `RailStep`'s status
words in place of its state words (`create_rail_on_screen`); the wide layout's
`ActionBar` drawn over the page's bottom, the page reaching the status bar
(`walk1_n3_text_clear_of_buttons`, STOP 3).

S5 GREEN also draws step 3's and step 4's `MrWorking` only while an mr call runs (`if
RoundBridge.mr-running > 0: MrWorking { }`), so an empty one takes none of the step's
18 px spacing (STOP 3).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_action_bar_on_screen) | test(=create_action_bar_keyboard) | test(=create_rail_on_screen) | test(=walk1_n1_steps_open_at_top)'` (4 rows).

Commits: `RED(S5): the action bar and the rail`; `GREEN(S5): the action bar and the
rail`, closes build impact 3.

### S6. Step 1's cards (D24-E22)

Cites R-3 and D24-E33 (5) and (7). Spec: §8.3 "Step 1's cards"; the
framework addendum §3's one-of-N rule.

RED, `crates/mr-gui/tests/create_round_behaviour.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step1_cards_on_screen` | the cards: role, name, look, choice | Create step 1, Guided: three `RadioButton`s labelled "Owner and heir", "2-of-3 and heir", "3-of-5 and two heirs", each `accessible-description` its `spoken` (D24-E33 (7)), none checked; each blurb's `line-height-factor` 1.5 / 1.3 (± 0.001, D24-E33 (5)); at rest each a `Theme.panel` ground and a 1 px `Theme.control-edge` border, radius 16 px; pressing "2-of-3 and heir" checks it (`preset()` `2of3-heir`): `Theme.panel-raised` ground, 1 px `Theme.ice` border, a drop shadow of 28 px blur in `Theme.ice` at 22 % and no offset, and a "Selected" chip after the title (Plex Sans 12 px 600, `on-frost` on `ice-light`); the card holds its title (Cinzel 19 px), blurb, an 8 px dot and text per line (`ice` dot for "Any 2 of 3 keys: any time", `heir` for "Your heir: from …"), mr's description last; the `3of5-2heirs` card its heir-1 line; Advanced: six cards, "Owner and heir (taproot)" after "Owner and heir"; the cards' texts are no Tab stops; no text on step 1 holds "plate" (no plate count) | (no-frame) a card with no border at rest; (colour-only) no "Selected" chip; (checkbox-role) the checkbox role; (blurb-factor-as-written) the blurb's factor 1.5 |
| `create_step1_cards_per_row` | cards per row: (the width + 16) / 276, rounded down, 1 to 3; equal widths, 16 px gaps, row heights | the content column's width W read from the layout at window widths 576, 575 (narrow) and 1156, 1155: W 536 → 2 cards a row, 535 → 1, 812 → 3, 811 → 2; at 1890, 3 per row; in each row the cards are equally wide (0.5 px), 16 px apart, as tall as the row's tallest; rows 16 px apart | (no-plus-16) W / 276; (max-2) at most 2 a row |
| `create_step1_pills_on_screen` | the detail switch's pill group; framed slot-table pills | the group: `Theme.panel` ground, 1 px `Theme.line` border, radius 12 px, 4 px padding; Guided and Advanced `Tab`s 44 px high, the chosen one `Theme.frost` with `on-frost` text; Manual at half opacity, its reason under the group in the hint role; Advanced: the slot table's pills "none" and "classic", each with a 1 px `Theme.control-edge` border and `Theme.panel` ground at rest | (unframed-slot) slot-table pills with no border |
| `create_screens_render_model` | (rewritten) step 1 shows the cards' titles | its step 1 loop looks for "Owner and heir", "2-of-3 and heir", "3-of-5 and two heirs" (not mr's names) and "Owner and heir (taproot)" absent in Guided | |
| `stop_8_inputs_disabled_during_mint` | (rewritten) the presets are radio buttons | `disabled(AccessibleRole::Tab, "2of3-heir")` becomes `disabled(AccessibleRole::RadioButton, "2-of-3 and heir")` | |

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `round_screens_contrast` | (rewritten) the chip and the dots | `fills` gains `("ice-light", &["on-frost"])` (the "Selected" chip); a new list `decorations` (`heir`: the 8 px dots, "decorative, the text carries the meaning") is left out of `grounds` as `separators` are | |

Build mutants (S6 GREEN): `ShapeCard`'s border `Theme.line` at rest, and its chip
removed, and its role `checkbox`, and its blurb's `line-height-factor: 1.5`
(`create_step1_cards_on_screen`, each alone);
`per-row` without the 16 px, and clamped to 2 (`create_step1_cards_per_row`, each
alone); the slot table's `Pill`s with `framed: false` (`create_step1_pills_on_screen`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_step1_cards_on_screen) | test(=create_step1_cards_per_row) | test(=create_step1_pills_on_screen) | test(=create_screens_render_model) | test(=stop_8_inputs_disabled_during_mint) | test(=round_screens_contrast)'` (6 rows).

Commits: `RED(S6): step 1's cards`; `GREEN(S6): step 1's cards`, closes build impact 4.

### S7. Step 2's page (D24-E23)

Cites R-2, R-6, R-8, R-10 and D24-E33 (2), (8), (9), (13), (14) and (16).
Spec: §8.3 "Step 2's page", "Seat names", "Step 2's gate", "Cleared keys notice". F-2's
bridge half applies in this RED commit.

RED, `crates/mr-gui/tests/create_round_behaviour.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step2_page_order` | the page's order | the example with its records, then at step 2 Ben ticks O and seat 1 chooses O (the cleared-keys notice shows): tops increasing: kicker, title, intro, the notice, "Your setup at a glance", "Add each person who keeps a seed, starting with yourself. Pick their role and type their name.", the letter help, "Show the letter table", Ann's card, Ben's card, "Add a participant", "Choose the seed that fills each seat.", Owner's seat block, Heir's | (seats-first) the seat blocks above the people |
| `create_step2_glance_on_screen` | the glance card, its Copy, not selectable | the card's title "Your setup at a glance" (Cinzel 19 px); headers "SEAT", "SPENDS", "SEED", "HELD BY" (Plex Sans 12 px, letter spacing 1.44 px, `#8FA8C8`); rows as `glance` gives, in four columns: at 1890 x 1400 the Seed column 64 px wide (0.5 px), Seat, Spends and Held by 2 : 1.4 : 2 of the rest (each within 1 px), 16 px between columns (D24-E33 (13)); the sentence; a `Button` labelled "Copy Your setup at a glance" whose press puts `glance(..).copy_text` on the recording clipboard (R-8); no read-only `TextInput` inside the card | (cells-selectable) the cells as selectable blocks; (equal-quarters) four equal columns |
| `create_step2_rows_on_screen` | a row's card | Ann's card: "Ann" (Plex Sans 15 px 600), a `Button` labelled "Remove Ann" at its line's right end with no border and a transparent ground at rest, 44 px high; "Role" and four `Tab`s Creator, Co-signer, Heir, Executor, each with a 1 px `Theme.control-edge` border at rest, Creator `Theme.frost`; "Name" and its field (Plex Sans); "Seeds this person keeps" and 16 `Checkbox`es A to P; no text "creator" shown; Eve (Executor): no checkbox in her card; Ben (Heir): "How this heir's card is kept", `Tab`s Sealed, Open, "Executor: Eve", and under them the Sealed line ("The heir's kit keeps the card and its key plates in a sealed, tamper-evident bag until they are needed. …"); pressing "Executor: Eve" shows "Eve keeps the heir's card in their kit and gives it to the heir when it is needed. …"; Eve then takes the Co-signer role (D24-E33 (8)): Ben's card shows Sealed and Open, neither chosen, and no mode line; Eve takes the Executor role again: "Executor: Eve" chosen and its line shown; at 360 px wide (a 360 x 40000 window, so the testing backend finds every card; the wrap depends on the width alone, D24-E33 (14)) each of Ann's role pills lies inside her card's 16 px padding, the four take two lines or more, pills on one line are 8 px apart, and a line's top is 8 px below the bottom of the line above | (token-shown) the token text "creator" shown; (executor-ticks) checkboxes on Eve's card; (bordered-remove) Remove with a border; (mode-falls-to-sealed) Sealed chosen once Eve is a Co-signer; (pills-one-line) the role pills on one line past the card's edge at 360 px |
| `create_step2_letter_table_disclosure` | "Show the letter table"; R-10 | a `Button` "Show the letter table", `accessible-expandable` true, expanded false, no table line shown; pressed → labelled "Hide the letter table", expanded true, "  A: abandon … avocado" to "  P: useless … zoo" and the header line shown (Plex Mono); "Back to start", "Create a setup" → still open; a new window → closed; no mr call by any press (`RoundBridge.mr-running` stays 0) | (always-open) the table shown at start; (reset-on-reopen) closed after Back to start |
| `create_step2_seat_pickers_on_screen` | the seat blocks | Owner's block: "Owner" (600), "Alone, any time" (hint), `Tab`s labelled "B · Ann" and "P · Ben", spoken "Seed B, kept by Ann" and "Seed P, kept by Ben"; pressing "B · Ann" chooses B (chosen, `frost`); Heir's block in Guided: "B · Ann" disabled, its description "Seed B already fills Owner. In Guided each seat has its own seed.", under the block one hint line, "Seed B already fills Owner. In Guided each seat has its own seed." (one per disabled letter, D24-E33 (9)); pressing "B · Ann" on Owner's block again leaves it chosen and seat 0's seed B (D24-E33 (16)); at 360 px wide (a 360 x 40000 window) each seed pill inside its block (D24-E33 (14)); a fresh step 2 with no tick: each block "Tick a seed letter for a person above first."; no `TextInput` labelled "Seat @0's seed letter" | (typed-field) the letter field still there; (reselect-unchooses) "B · Ann" unchosen by its second press |
| `create_step2_gate_on_screen` | the gate on screen: the bar's reason, the notices | three Creator rows, the second named "Cy": the bar's reason "Only one person can be the Creator: pick another role for Cy."; amber `SelectableNotice`s `create-gate-notice` under the second and third cards (R-2); Ann with C unused: the letter notice under Ann's ticks; a seat with no seed: "Choose the seed for Heir." under Heir's block; no row: "Add a participant first." in the bar and no notice | (notice-misplaced) the seat notice under a row's card |
| `create_cleared_notice_on_screen` | the cleared-keys notice on steps 1 and 2 | the example with its records; seat 1 chooses O (Ben ticks O): step 2 shows `create-cleared-notice` "A change cleared the key record of Heir at step 3: paste each again there." under the intro; step 1 shows it too; Ben unticks P (the gate passing) and step 3 is opened → gone from steps 1 and 2 | (step2-only) the notice on step 2 alone |
| `stop_8_inputs_disabled_during_mint` | (rewritten) step 2's new controls | step 2's checks: the button "Remove Ann", the `Tab` "Heir", the `TextInput` "Name", the `Tab` shown "B · Ann", found by its accessible label "Seed B, kept by Ann" (in place of "Seat @0's seed letter"), each disabled | |

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `round_screens_selectable_blocks` | (rewritten) step 2's blocks | step 2: `create-gate-notice` per notice and `create-cleared-notice` when shown; no `create-letter-refusal`; the glance card, the help, the table, the mode lines and the seat blocks' texts are not blocks | |
| `round_blocks_keep_their_look` | (rewritten) the new ids | `create-gate-notice` and `create-cleared-notice`: amber notice, `body-min` (D24-E33 (2)); `create-letter-refusal` gone | |
| `round_type_roles` | (rewritten) the list part walks "Create step 2" too | as S4's, with "Create step 2" included | (token-shown) the token `Text` kept |

Build mutants (S7 GREEN): `GlanceCard` below the seat blocks (`create_step2_page_order`);
the glance cells as `SelectableText`, and `GlanceCard`'s columns equal quarters
(`create_step2_glance_on_screen`, each alone); the row's token `Text` kept, and the ticks
shown on an Executor row, and Remove an `IceButton`, and the role pills in a
`HorizontalLayout`, and the mode pills' Sealed chosen when no Executor matches
(`create_step2_rows_on_screen`, each alone); `letter-table-open` a property of
`Step2` (`create_step2_letter_table_disclosure`); the old letter field kept
(`create_step2_seat_pickers_on_screen`); the seat notices under the row cards
(`create_step2_gate_on_screen`); the notice drawn only by `Step2`
(`create_cleared_notice_on_screen`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_step2_page_order) | test(=create_step2_glance_on_screen) | test(=create_step2_rows_on_screen) | test(=create_step2_letter_table_disclosure) | test(=create_step2_seat_pickers_on_screen) | test(=create_step2_gate_on_screen) | test(=create_cleared_notice_on_screen) | test(=stop_8_inputs_disabled_during_mint) | test(=round_screens_selectable_blocks) | test(=round_blocks_keep_their_look) | test(=round_type_roles)'` (11 rows).

Commits: `RED(S7): step 2's page`; `GREEN(S7): step 2's page`, closes build impact 5.

### S8. Steps 3 and 4's pages (D24-E24, D24-E25)

Cites R-7 and D24-E33 (11) and (12). Spec: §8.3 "The path for each
seat" (from "Step 3 shows, after its intro"), "Other Refugium cards", "First-word checks".

RED, `crates/mr-gui/tests/create_round_behaviour.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step3_page_on_screen` | step 3's order, blocks, labels; D24-E33 (11), (12) | the example at step 3, Synced: tops increasing: kicker, title, intro, the key-record text (hint role), Owner's block ("Owner · seed B · Ann" Plex Sans 15 px 600; "Path:" (Plex Sans 14 px `text-muted`, not a block) and, 8 px to its right on its line, the path `m/270028'/1'/0'` (`create-seat-path`, Plex Mono 14 px, the path alone: D24-E33 (12)); the field labelled "Key record", its input spoken "Key record for Owner"), Heir's block, "Export each seat's key at this path" and mr's line, its legend, "Other Refugium cards" (Cinzel 19 px), its text (hint), the `Checkbox` "No other mr1 or md1 card of mine is on these paths"; the node then Node not reachable: no "Path:" line, the waiting text, then "Other Refugium cards", its text and its tick, still the page's last elements (D24-E33 (11)) | (no-path-lines) the seat blocks with no Path lines; (old-tick-label) "No other card of mine uses these keys"; (cards-hidden-waiting) "Other Refugium cards" gone while step 3 waits; (path-in-block) "Path:" inside `create-seat-path`'s text |
| `create_step3_tick_keeps_card_on_screen` | the tick is no change on screen | the example Minted; "Back to Seeds and keys" pressed (step 3), the tick unticked: step 4 still shows the card ("Set id" `c28a084c0fcb06a1`), "Save as text file…" enabled, the rail's step 4 "done", step 3 no status; Mint disabled with "Mint waits for your answer about other cards (step 3)." | (tick-clears) the card cleared |
| `create_step4_first_words_on_screen` | step 4's text and ticks; Mint's wait | the example at step 4 without F-3's ticks: under the intro the text "Refugium cannot see your seeds, so it cannot check their letters. Tick each line once that seed's holder has checked that its first word falls between the two words shown:" then `Checkbox`es "Seed B (Ann): its first word is between avoid and cable" and "Seed P (Ben): its first word is between useless and zoo"; the bar's Mint disabled with "Mint waits until you tick each seed's first-word check."; both ticked → Mint enabled; no mr call and no Core call by a tick | (ticks-missing) no checkbox, Mint enabled |
| `create_screens_render_model` | (rewritten) step 3's texts | the tick looked for at step 3 with its new text; `create::KEY_RECORD_TEXT` shown (the whole text: `shows_line` matches a whole label) | |
| `stop_8_inputs_disabled_during_mint` | (rewritten) step 3's controls | the `TextInput` spoken "Key record for Owner" (for "Seat @0's key record") and the `Checkbox` "No other mr1 or md1 card of mine is on these paths", at step 3, each disabled (R-7) | |

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `round_screens_selectable_blocks` | (rewritten) step 3's blocks | step 3: `create-seat-path` per Path line, holding the path alone (D24-E33 (12)) and `create-paths` as before; the seat lines, the key-record text, the "Other Refugium cards" texts and step 4's first-word texts are not blocks | |
| `round_blocks_keep_their_look` | (rewritten) `create-seat-path` | Plex Mono, `body-min`, `text` | |
| `create_page_heads_on_screen` | (rewritten) step 4's head over its first-word text (STOP 3) | STOP 3's exemption removed: on the tour window "Create step 4" the intro's bottom to the next element's top (the first-word text) 26 px, as on every other Create step; the rest unchanged | |

Build mutants (S8 GREEN): `KeySeatBlock` without its Path line, and the tick's label
left `SIBLING_TICK`'s old text, and `OtherCards` drawn only beside the paths, and
"Path:" put inside `create-seat-path`'s text (`create_step3_page_on_screen`, each alone); the bar's
Mint given `mint_gate` without the tick's wait (`create_step3_tick_keeps_card_on_screen`);
`FirstWordChecks` not drawn (`create_step4_first_words_on_screen`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_step3_page_on_screen) | test(=create_step3_tick_keeps_card_on_screen) | test(=create_step4_first_words_on_screen) | test(=create_screens_render_model) | test(=stop_8_inputs_disabled_during_mint) | test(=round_screens_selectable_blocks) | test(=round_blocks_keep_their_look) | test(=create_page_heads_on_screen)'` (8 rows).

Commits: `RED(S8): steps 3 and 4's pages`; `GREEN(S8): steps 3 and 4's pages`, closes build
impact 6 and 7.

### S9. Close

No new rows. The whole gate (below) on the final head, `scripts/xvfb-tests.sh` and
`scripts/regtest.sh` on Core 31.1 and 26.0 (unchanged counts: no node behaviour
changes); FOLLOWUPS: every `walk2-pr2-build-impact` line closed with its GREEN sha; the
`walk2-pr2-spec-r*-deferred-minors` items D24-E33 answered are already marked closed (its spec commit). Commit:
`FOLLOWUPS: walk-2 PR 2 build closes`. Then the mandatory whole-diff adversarial review
(`design/agent-reports/whole-diff-walk2-pr2.md`), dispatched by the coordinator.

## Selectable blocks this PR adds and removes

Added (each a block by §5.5's rule, as the spec says): `create-cleared-notice` (the
cleared-keys notice, amber), `create-gate-notice` (each of step 2's gate notices, amber,
one block per notice: D24-E32 (7)), `create-seat-path` (each Path line's path alone, D24-E33 (12)).
Removed: `create-letter-refusal`. Not blocks (the spec says so): the kicker, page titles
and intros, the rail's note, the bar's reason, step 1's texts, the glance card's texts,
the letter help and table, the mode lines, Guided's disabled-letter reasons, the seat
blocks' first lines, the key-record text, "Other Refugium cards"' title and text, step
4's first-word text and labels, and every button, tick and pill label.

## Gates (every step close, and every fold)

From the repo root, inside `nix develop .#`, captured once to a file and grepped:
`cargo nextest run --locked --workspace --all-targets --no-fail-fast`; `cargo test
--locked --workspace --doc`; `cargo fmt --all --check`; `cargo clippy --locked
--workspace --all-targets -- -D warnings`; the same clippy with `--target
x86_64-pc-windows-gnu`; `bash scripts/deny.sh --self-test`; `bash
scripts/codec-check.sh`; `bash scripts/check-unwrap-deny.sh`; `bash
ci/code-docs-check.sh`; `bash ci/run-decision-test.sh`; the step's filter line with
its row count quoted in the GREEN commit; at S4 to S9 also `nix develop .#xvfb -c
scripts/xvfb-tests.sh`; at S9 `scripts/regtest.sh <core-31.1-bin>` and
`<core-26.0-bin>`. The Windows job runs in CI on the draft PR; it must be green before
the PR leaves draft. A red gate is a blocking finding.

## Implementer protocol

- Read `coordinator/RULES.md`, the spec errata D24-E18, D24-E19, D24-E21 to D24-E25
  and the sections they cite, erratum D24-E33 (the open points' decisions), and this plan. Work in one
  worktree, never under `/tmp`; target dirs off `/tmp`.
- Steps in order: S1, S2, S3, S4, S5, S6, S7, S8, S9. RED then GREEN; the RED commit's
  rows fail for the reason their Catches cell gives (quote one failure line per row in
  the RED commit message); the rewritten rows may pass at RED where their rewrite only
  follows a fixture rule, and the RED message says so; and a test whose fixture F-1 to F-3
  rewrote may fail at RED (the fixture already expects the new model: F-1's start row, F-3's
  callback stub): the RED message lists those, and each passes at GREEN.
- STOP and report (to `design/agent-reports/walk2-pr2-stop-<n>.md`, then wait) on: any
  point the spec leaves open that D24-E33 does not decide; an existing test outside "Existing tests it contradicts" that fails; a build
  mutant that does not fail its row; a measured layout value, or a Slint behaviour a row
  states, that differs from the row's.
- Never loosen a test to make it pass; never change spec text; Minors and Nits found go
  to FOLLOWUPS (`deferred-minor`, owning phase).
- Report at the end: `design/agent-reports/walk2-pr2-build.md` (per step: commits,
  filter counts, build mutants' failure lines, gate output), committed on its own.

## The plan's own gate

`scripts/plan-gate-walk2-pr2.sh` (from the repo root) runs `python3
scripts/plan-walk2-pr2-check.py check` (coverage, build impact, PROVISIONAL items,
readings R-1 and R-2's sources, open points, existing tests, row names, filters,
mutants, screen mutants, the mutant witnesses (`design/PLAN_walk2_pr2-witnesses.tsv`),
quoted texts; its header lists each), `bash ci/code-docs-check.sh`, `bash
ci/run-decision-test.sh`, every step's filter line through `cargo nextest list` (it must
parse, and match exactly the rows the plan marks "rewritten"), and its red proofs: the
checker on broken copies of the plan, the coverage map and the witness map, each exiting
1 with the failure it must name, and a broken filter expression, which nextest must
refuse. The coverage map is `design/PLAN_walk2_pr2-coverage.tsv` (file, section, spec
quote, row or owner tag). What it does not cover is printed as its last line.
