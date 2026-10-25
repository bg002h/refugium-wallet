# walk-2 PR 3 build report (plain summaries)

Plan `design/PLAN_walk2_pr3.md` (D24-E20, D24-E25's summary, D24-E26 to D24-E29, with
D24-E34's open points), from refugium-wallet main 3f14286, branch `build/walk2-pr3`, draft
PR #56. One implementer (Opus, high), one worktree (`/scratch/code/shibboleth/rw-build-walk2-pr3`,
target dir `/scratch/code/shibboleth/rw-build-walk2-pr3-target`), RED then GREEN per step,
each pushed. Every gate ran inside `nix develop .#` (Rust 1.92.0), captured once to a file
and grepped. "Gate" means: `cargo nextest run --locked --workspace --all-targets
--no-fail-fast`, `cargo test --locked --workspace --doc`, `cargo fmt --all --check`, `cargo
clippy --locked --workspace --all-targets -- -D warnings`, the same clippy with `--target
x86_64-pc-windows-gnu`, `bash scripts/deny.sh --self-test`, `bash scripts/codec-check.sh`,
`bash scripts/check-unwrap-deny.sh`, `bash ci/code-docs-check.sh`, `bash
ci/run-decision-test.sh`, `python3 scripts/spec-walk2-pr3-check.py --followups
design/FOLLOWUPS.md`; from S6 also `nix develop .#xvfb -c scripts/xvfb-tests.sh`. Build
mutants ran in two scratch copies (`/scratch/code/shibboleth/rw-walk2-pr3-mutants`, `…2`,
own target dirs), each applied alone, never committed; each GREEN message quotes the
failing assertion line of every mutant.

## S1. Legend lines, step 1's details, the disclosures: the model

- Commits: 94e4b5c RED; 813c5af GREEN.
- Filter: 6 rows; RED 6 failed; GREEN 6 passed.
- Gate (813c5af): nextest 645/645, 9 skipped; every other job exit 0.

## S2. Step 3's model

- Commits: 1003fa5 RED (stubs per plan r1 M-1: `PathLine::Paths` reshaped, the controller
  keeping PATH_HEADING and the Default legend until S6); 5c96b30 GREEN.
- Filter: 4 rows; RED 4 failed; GREEN 4 passed.
- `step3_path_line_panel` runs at the example's tip (`connected(TIP.blocks)`, the plan's
  `connected(..)`): at height 100 mr adds two tip warnings (6 lines, not the row's 4).
- Gate (5c96b30): nextest 647/647; every other job exit 0.

## S3. Step 4 before Mint: the summary and the refusal's lead, the model

- Commits: ed34357 RED; dc16c53 GREEN.
- Filter: 6 rows (the plan's 5 and the coordinator-added `create_step1_change_clears_shown`,
  Brian's ruling on plan r1 M-4: any step 1 change also clears `shown`); RED 6 failed;
  GREEN 6 passed.
- Gate (dc16c53): nextest 653/653; every other job exit 0.

## S4. The Minted section and the save: the model

- Commits: 11f2e01 RED (`save_dialog_path` -> Option keeping today's name, plan r1 M-1);
  6476161 GREEN.
- Filter: 10 rows; RED 9 failed, `create_step4_minted` (rewritten: only drops the
  MINTED_TEXT assertion) passed; GREEN 10 passed.
- Gate (6476161): nextest 659/659; every other job exit 0.

## S5. Step 5's model

- Commits: 31f96ff RED; c7b5b27 GREEN.
- Filter: 4 rows; RED 4 failed; GREEN 4 passed.
- `create_pr3_texts_are_the_specs` finds each text between its quotes (or backticks) in the
  folded spec: a substring search passed the plan's (text-typo) mutant ("Saved to <path>"
  without its full stop); checked, the row now fails it. The three step 5 "Hide …" labels
  are not quoted in the spec (it gives them by "read \"Hide\" in place of \"Show\""), so
  the row finds each as its "Show …" text (deferred minor M-5).
- Gate (c7b5b27): nextest 663/663; every other job exit 0.

## S6. Step 1's and step 3's screens, the disclosure button

- Commits: 1e7fc76 RED (F-2's S6 part); 92adcd5 GREEN.
- Filter: 9 rows; RED 8 failed, `round_blocks_keep_their_look` (rewritten: drops a row)
  passed; GREEN 9 passed.
- Build mutants (8), each failing its row: step 1's lines drawn while closed ("a details
  line shown while closed"); DetailsButton without `expandable` ("left: Some(false)
  right: Some(true)"); step 1's details above the cards ("the first line at Some(451.0),
  not below the cards (882)"); ShapeCard drawing the description ("owner-heir's card shows
  mr's description"); step 3's MrPanel outside the disclosure ("\"What mr printed\" shown
  while closed"); the path panel with LegendContext::Default ("Create's legend: None");
  "Path: see Show details" a SelectableText ("\"Path: see Show details\": Some(TextItem
  …)"); step 3's "Show details" above the seat blocks ("\"Show details\" at 347, not
  between Heir's field (711) and Other Refugium cards (739)").
- Gate (92adcd5): nextest 665/665, 9 skipped; xvfb 9/9; every other job exit 0.

## S7. Step 4 before Mint: the summary, the order, the lead on screen

- Commits: 19d7341 RED; 373f219 GREEN.
- Filter: 2 rows; RED 2 failed; GREEN 2 passed.
- Build mutants (10), each failing its row: the card while Minted; the Copy text without
  its title; Seed at the share and Key record 64 px ("the SEED column 244.74074 px wide,
  not 64"); the fingerprint Plex Sans; the result part above "What Mint makes" ("the
  first-word text not above the lead"); the reason left as §4.1.1's ("not on step 4:
  [\"the reason\"]"); the refusal panel outside its disclosure; "not yet" and "mk1 plate"
  in the hint role; the Held by cells Plex Mono ("the cell \"Ann\": … IBM Plex Mono"; its
  first patch hit the glance card's identical line and passed, the patch aimed at the
  summary fails the row).
- Gate (373f219): nextest 667/667; xvfb 9/9; every other job exit 0.

## S8. The Minted section and "This Mint was refused" on screen

- Commits: fadf433 RED (F-2's S8 part); 17de98c GREEN.
- Filter: 10 rows; RED 10 failed; GREEN 10 passed.
- Step 5 gained `create-step5-saved-to` at S8 (`create_minted_save_on_screen` reads it
  then); S9's Step5 keeps it last.
- Build mutants (13), each failing its row: the to-dos amber; the Minted section below
  the first-word checks; the page left where it was after a Mint ("0 step headings in
  view"); a to-do spoken without "To do: "; the page set to content-y 0 ("Mint at 565x560
  (narrow): 0 step headings in view"); the minted panel Default ("not shown: [\"`--keys`
  (in the kit notes): \", …]"); the placeholder legend above the panel; the old save name
  ("the dialog at \"/home/bcg/kit-notes.txt\""); "Saved to" before a save; the set-end
  line among the warnings; the warnings above the to-dos; one state for both step 4
  disclosures ("the lower opened: 2 panels"); "This Mint was refused" above the consents.
- Gate (17de98c): nextest 672/672; xvfb 9/9; every other job exit 0.

## S9. Step 5's screen and the bar's Save

- Commits: 3db4c01 RED (F-2's S9 part; `create_step5_token_names` deleted); ee08048 GREEN.
- Filter: 14 rows; RED 11 failed, 3 rewritten model rows (`create_step5_kits`,
  `create_step5_closing_checklist`, `create_step5_mk_encode_note`) passed (they read S5's
  fields only); GREEN 14 passed.
- A repeater's hidden slot (a tile the bag holds; a seed slot inside the bag) took the
  flex and box spacing (16 px gaps): the sealed row spaces its tiles by their own padding
  (deferred minor M-1). `create_step5_kits_on_screen` also measures the bag's two tiles
  8 px apart; `create_step5_disclosures_on_screen` runs at 1440 × 40000 (opened notes
  pushed the buttons out of view).
- Build mutants (16), each failing its row: count left of the title; 44 × 44 tiles; the
  bag without its tag; the kind text Plex Sans; 276 px per card ("565 px: not two in a
  row"); one state for every kit's notes ("Ben's opened too"); the no-card line a block;
  Save in the page ("the bar: [\"Back to Check and mint\", \"\"]"); the bar's Save enabled
  whatever the gate; no reason while Save waits (`step5_bar_save_gate`); the mark "◈"; the
  tag Plex Mono; the seed tile inside the bag; the seed tile before the bag; the seed
  tile's top at the tag's top; the card's role `text`.
- Gate (ee08048): nextest 676/676; xvfb 9/9; every other job exit 0.

## S10. Close

- e8aec16: `scripts/spec-walk2-pr3-check.py` accepted build impact item 12 only at
  "(owed-to-build)"; S10 flips it, so the check now takes "owed-to-build" or "closed
  (<sha>)" (red proof: a mangled status fails it). A gate script change, its own commit.
- cbe4b86: FOLLOWUPS `walk2-pr3-build-impact` items 1 to 12 closed by their GREEN shas;
  `walk2-pr3-build-deferred-minors` filed (M-1 to M-7).
- Gate (cbe4b86): nextest 676/676, 9 skipped; xvfb 9/9; doc, fmt, clippy, clippy
  x86_64-pc-windows-gnu, deny --self-test, codec-check, check-unwrap-deny,
  code-docs-check, run-decision-test, spec-walk2-pr3-check (139 ok): each exit 0.
  `create_pr3_texts_are_the_specs` passes with HEIR1_WAIT_SENTENCE and CARD_MARK.
- `scripts/regtest.sh`: Core 31.1 16 of 16, Core 26.0 3 of 3 (unchanged counts).
- CI on cbe4b86 (run 40180465166): success, every job: linux (nextest, clippy, clippy
  windows-gnu, fmt), windows (nextest, clippy; x86_64-pc-windows-gnu), real windows
  (Xvfb), regtest (Core 31.1 and 26.0), deny / codec check / unwrap deny, run decision.
  (Run 40178546404 on RED(S9) 3db4c01 failed its rows, as a RED commit does.)

## STOPs

None raised. Judgement calls made without a STOP (each recorded above and in FOLLOWUPS
`walk2-pr3-build-deferred-minors`): the S2 row's tip, the S5 row's quote search and its
"Hide" rule, the `refused-reason` bridge property (M-3), the sealed row's padding
spacing (M-1, M-2), a kit naming an unknown seat drawn plain (M-6), the spec checker's
item 12 status (S10).

## Build details beyond the plan's names

`refused-reason` (CreateBridge); `CreateBridge.step1-details-open` /
`step3-details-open` and the other open flags as the plan names them; `disclosure()` in
the controller maps toggle-details' keys; `KitCardView.bag-tiles-top` (28 px); the
sealed row's `spacing-horizontal: 0px`; Step 5's `create-step5-saved-to` from S8.

## Deferred minors filed

`walk2-pr3-build-deferred-minors` M-1 to M-7 (FOLLOWUPS): M-1 a wrapped seed tile in a
sealed kit keeps its 8 px left padding; M-2 the 28 px seed-tile offset rests on a 16 px
tag line and a 6 px gap (plan r1 M-3's unsaid gap); M-3 `refused-reason`; M-4 Slint
literals for new texts; M-5 the derived "Hide …" labels; M-6 an unknown seat reads plain;
M-7 the coordinator-added row awaits its spec record.
