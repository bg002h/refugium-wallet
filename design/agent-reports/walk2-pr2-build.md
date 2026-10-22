# walk-2 PR 2 build report (Create look and flow)

Plan `design/PLAN_walk2_pr2.md` (with the STOP 1 to 4 rulings' addenda), from
refugium-wallet main df9e05e, branch `build/walk2-pr2`, draft PR #53. One implementer,
one worktree (`/scratch/code/shibboleth/rw-build-walk2-pr2`, target dir off `/tmp`), RED
then GREEN per step, each pushed. Every gate below ran inside `nix develop .#` (Rust
1.92.0), captured once to a file and grepped. "Gate" means: `cargo nextest run --locked
--workspace --all-targets --no-fail-fast`, `cargo test --locked --workspace --doc`, `cargo
fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, the
same clippy with `--target x86_64-pc-windows-gnu`, `bash scripts/deny.sh --self-test`, `bash
scripts/codec-check.sh`, `bash scripts/check-unwrap-deny.sh`, `bash ci/code-docs-check.sh`,
`bash ci/run-decision-test.sh`; from S4 also `nix develop .#xvfb -c scripts/xvfb-tests.sh`.
Build mutants ran in a scratch copy with its own target dir, each alone, never committed.

## S1. Step 2's model (D24-E23)

- Commits: 96a8a0f RED; d9fb546 RED (STOP 1's test rewrite and plan addendum); 2dde004
  GREEN.
- Filter: 12 rows; RED 12 failed; GREEN 12 passed.
- STOP 1 (ruled): `round_fields_take_seed_rule` (the interim letter field: the
  `seat_text_empty` interim until S7) and `status_bar_name_only_on_node_form` (a window per
  state); the clippy type alias in `step2_gate_order`.
- Gate (2dde004): nextest 605 run, 605 passed, 9 skipped; every other job exit 0.

## S2. Steps 3 and 4's model, Mint's gate (D24-E24, D24-E25)

- Commits: bedc10a RED; 379d9cd GREEN.
- Filter: 12 rows; RED 8 failed, 4 rewritten rows passed (their rewrite only follows the
  plan's rules); GREEN 12 passed.
- Gate (379d9cd): nextest 612/612; every other job exit 0.

## S3. Numerals, heads, rail, bar, cards: the model (D24-E18, D24-E21, D24-E22)

- Commits: 90786ef RED; 2bf74f3 GREEN.
- Filter: 7 rows; RED 7 failed; GREEN 7 passed.
- Gate (2bf74f3): nextest 619/619; every other job exit 0.

## S4. Numerals, kickers, page heads, type roles, the status bar (D24-E18, D24-E19)

- Commits: b9476ec RED; STOP 2: 97242a4 spec D24-E33 (19), a8e3455 plan addendum, f401f28
  RED (`status_bar_state_text_block`'s marker, `mr_panel_mono_substitutes`); ec16336 GREEN;
  de869d8 goldens (`shell-start`, `shell-start-narrow` at 1x, 1.5x, 2x only).
- Filter: 7 rows; RED 7 failed; GREEN 7 passed.
- Build mutants (17), each failing its row: `CrRail.numeral` the number
  (round_rail_roman_discs "the discs read [\"1\", …]"); NodeForm's kicker always
  (round_step_kickers "Node screen, Node not reachable: a step kicker"); StepKicker's label
  its text ("the kicker spoken \"STEP I OF IX\", not \"Step 1 of 9\""); PageIntro without
  max-width (create_page_heads_on_screen "the intro 1546 px wide"); its factor 1.55 ("the
  intro's line-height-factor 1.55"); StepHead 18 px with no intro ("Restore step 2: under
  the title: 18, not 26"); Restore's titles at 20 px (round_type_roles "Restore step 2: not
  one page title"); GuardedField's font-family ignored ("the Name field: \"Ann\": IBM Plex
  Mono"); the state name left mono; the state name Plex Sans whatever `round`
  ("dashboard-overview-signet: the footer's label: … IBM Plex Sans"); create-plate-plan
  mono; the Card strings field at body-size ("… 15.0"); StepKicker "Inter"
  (round_screens_fonts "asks for \"Inter\""); create-card body-min ("the card strings: …
  14.0"); NodeForm 20 px whatever kicker ("Restore step 1: under the title: 20, not 26");
  signin-value mono (round_blocks_keep_their_look); `panel_view` without `for_mono`
  (round_screens_fonts "… lacks {'Δ'}").
- Gate (de869d8): nextest 625/625, 9 skipped; xvfb 9/9; every other job exit 0.

## S5. The action bar and the rail (D24-E21)

- Commits: a817b41 RED; STOP 3: f9ea684 plan addendum, ba61eab RED (page_nodes, focused,
  step 4's head until S8); c346412 RED (`create_action_bar_keyboard` checks the page's last
  stop: the bar-before-page mutant passed the row as first coded); f70f5df GREEN.
- Filter: 4 rows; RED 4 failed; GREEN 4 passed.
- Build mutants (5), each failing its row: ActionBar inside body ("1440 x 700: 0 action
  bars"); the reason beside at every width ("360 x 560: the reason not above the
  buttons"); the bar before the page ("the stop before Back, \"Step 5, Plate plan,
  reached\" … is not the page's"); status words for state words ("Step 1, Setup, , done");
  the bar over the page's bottom (walk1_n3 "… overlaps Button \"Back to Setup\"").
- Gate (f70f5df's code): nextest 628/628; xvfb 9/9; every other job exit 0.

## S6. Step 1's cards (D24-E22)

- Commits: a04bca0 RED; db3abe6 RED (the row's lookups: glow at the card's rect, the heir
  line among texts, "plate" as a word); 93ec18c GREEN.
- Filter: 6 rows; RED 5 failed, `round_screens_contrast` (rewritten) passed; GREEN 6 passed.
- Build mutants (7), each failing its row: the border `line` at rest; the chip removed;
  the role checkbox; the blurb factor 1.5; per-row without the 16 px ("576: 1 cards a
  row, not 2"); clamped to 2 ("1156: 2 cards a row, not 3"); unframed slot pills.
- Gate (93ec18c): nextest 631/631; xvfb 9/9; every other job exit 0 (clippy after a type
  alias and a collapsed `if` in the new test code).

## S7. Step 2's page (D24-E23)

- Commits: aceafba RED (F-2's bridge half); 72d8d30 RED (rows at 360 px on a tall window;
  the new window its own script); STOP 4: 057d722 plan addendum, 5defcb8 RED
  (`create_screens_render_model` opens the letter table; `create_action_bar_keyboard`
  counts the reason's stops); afa9f85 GREEN (with STOP 4 D-7: step 1's slot pills in a
  PillRow).
- Filter: 11 rows; RED 11 failed; GREEN 11 passed.
- Build mutants (12), each failing its row: GlanceCard below the seats; cells as
  SelectableText ("a text input in the card"); equal quarters ("the Seed column 364.5 px
  wide"); the token kept; ticks on an Executor row; Remove an IceButton ("border_width:
  1.0"); role pills in a HorizontalLayout ("the four pills on 1 line"); Sealed as fallback;
  letter-table-open local ("closed after Back to start"); the letter field kept; seat
  notices under the row cards; the notice drawn only by Step2 ("step 1: no notice under the
  intro").
- Gate (afa9f85): nextest 638/638; xvfb 9/9; every other job exit 0.

## S8. Steps 3 and 4's pages (D24-E24, D24-E25)

- Commits: 352b4d5 RED (with STOP 3's A6 row); 4c92a9f RED (the row measures below the
  tick's bottom, not its check mark); 03fd67d GREEN.
- Filter: 8 rows; RED 8 failed; GREEN 8 passed.
- Build mutants (6), each failing its row: no Path line ("not on step 3: [\"Owner's
  path\"]"); the tick's old label ("not on step 3: [\"the tick\"]"); OtherCards only beside
  the paths ("waiting: (Some(627.0), None, None, None)"); "Path:" inside the block; Mint
  without the tick's wait (create_step3_tick_keeps_card_on_screen: Mint enabled);
  FirstWordChecks not drawn ("(None, [None, None])").
- Gate (03fd67d): nextest 641/641, 9 skipped; xvfb 9/9; every other job exit 0.

## S9. Close

- 987128a: FOLLOWUPS `walk2-pr2-build-impact` items 1 to 7 closed by their GREEN shas;
  `walk2-pr2-build-deferred-minors` filed.
- `scripts/regtest.sh`: Core 31.1 16 of 16, Core 26.0 3 of 3 (unchanged counts).
- CI on 987128a (run 39869008934): success, every job: linux (nextest, clippy, clippy
  windows-gnu, fmt), windows (nextest, clippy; x86_64-pc-windows-gnu), real windows (Xvfb),
  regtest (Core 31.1 and 26.0), deny / codec check / unwrap deny, run decision.

## STOPs

STOP 1 (S1), STOP 2 (S4: mr's "Δ" not in Plex Mono, D24-E33 (19); a test's old marker),
STOP 3 (S5: page nodes under the bar; step 4's head until S8), STOP 4 (S7: the letter
table's disclosure). Each report and ruling is in `design/agent-reports/`; each ruling's
plan, spec and FOLLOWUPS text is committed verbatim.

## Build details beyond the plan's names (all accepted by the rulings)

PageIntro and PillRow each sit in a plain Rectangle (a layout's width limit is the least of
its children's in Slint 1.18.1); `src/wizard.rs` names `status: WizRailStatus::None`;
the round_screens `focused` helper's 4 px tie-break; MrWorking only while an mr call runs;
step 2's ticks placed by index (a nested count repeater rebuilt them on a keyboard toggle);
row and seat models kept in place; PersonCard's property `person`; stop_8 finds the seed
pill by its spoken label.

## Deferred minors filed

`walk2-pr2-build-deferred-minors`: M-1 (`round_type_roles` sees "What mr printed" on
Create, Restore and Receive only), M-2 (the bar's empty reason text in the accessibility
tree). STOP 2's `walk2-pr2-build-stop-2-deferred-minors` (mr's "σ", "⁺") was filed by its
spec commit.
