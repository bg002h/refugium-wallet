r1: 0C/0I/4M/2N

# Walk-2 PR 3 plan review r1

- Reviewer: Opus 5.5, medium effort, fresh context. Brief
  `coordinator/briefs/walk2-pr3-plan-r1.md`; template `review-brief-template.md`.
- Artifact: refugium-wallet PR #55, `plan/walk2-pr3` at 172fd42 (`design/PLAN_walk2_pr3.md`,
  its coverage and witness maps, D24-E34 in `design/SPEC_ui_refugium_wallet.md`, FOLLOWUPS
  lines OP-1 to OP-9 [PR 3]). Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr3-r1`.
- Plan and E34 author: Opus 5.5, high effort (author record, decide record).

## Answer to the one question

Yes. An Opus implementer can build PR 3 from the plan and the spec at 172fd42 step by step
without a decision that changes what the holder sees or what mr is sent; the four Minors below
are mechanics the implementer can settle by the rows that measure them (each fails closed: a
row fails or the protocol STOPs). Every RED row's Catches mutant was checked against its
Expected (model rows by the checker's models; screen rows and build mutants by reading the
row against the mutant): each named mutant changes a value or position the row asserts.
D24-E34 is consistent with the rest of the spec, and none of its nine PROVISIONAL items gives
a wrong result: (6) and (7) fail closed (a line that says what mr will refuse, or mr's own
line verbatim), and (7)'s widened case is unreachable while Minted (a step 2 change clears the
card, `letter_loss` empties a seat no kit holds).

## Machine checks run (this review)

- `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/plan-gate-walk2-pr3.sh`: exit 0,
  "plan-walk2-pr3-check: 110 passed, 0 failed", "plan-gate-walk2-pr3: 35 passed, 0 failed",
  `mr 0.1.0-dev (922027fe)` on PATH (facts part run, not a NOTE).
- `mr create` at 324,800 / 1,791,045,704 with the example: set id `c28a084c0fcb06a1`, digest
  `7cd98b1f15bf0b1b` (the "same card" of `minted_set_line_and_tip` holds); the executor run's
  kit lines (`card: none (… executor helper1)`, `mk1 plates: seats @0, @1`) read as
  `step5_kit_cards_executor` says.
- Font cmaps (checker's `cmap`): IBM Plex Sans 400 maps ≈ Δ ∆ · … ◊ (the new Plex Sans
  `create-warning` and verbatim to-do lines can show any mr warning glyph); Plex Mono lacks Δ
  (R-3's `for_mono` covers it); Cinzel 700 maps ◊.
- Every script and command the plan prints exists (`scripts/regtest.sh`, `xvfb-tests.sh`,
  `deny.sh --self-test`, `codec-check.sh`, `check-unwrap-deny.sh`, `ci/*`); the filters parse
  (gate).
- `round_screens_contrast` reads `Theme.heir` as a new text and border colour (the tag, the
  bag): `#C9B6F2` passes 4.5:1 on every ground the round sources use (`panel-raised` the
  lightest, gate-measured); the tile texts are literals the test does not read.
- Existing tests outside the 36 greps that the change could reach were read:
  `create_step4_first_words_on_screen`, `stop_8_inputs_disabled_during_mint`,
  `walk1_n1_steps_open_at_top`, `walk1_n4_save_dialog_path_field_fills`,
  `create_action_bar_keyboard`, `round_screens_keyboard` / `_accessible_names` /
  `_min_target` (`groupbox` is not in `INTERACTIVE`), `node_screen.rs`'s Create walk,
  `create_step4_minted_seeds_legend`, `create_step3_path_line_other_result`. None contradicts
  the plan.

## Critical and Important

None.

## Minor (one line each)

- M-1 [pre-existing in the plan, e05d2bd/3207104; Opus high]: "Stubs at RED" gives a stub the
  type's default, but two existing items change shape at RED: `save_dialog_path` (→
  `Option`, S4: a `None` stub makes `open-save` open nothing, failing `create_print_button` for
  the wrong reason and the unlisted save-dialog tests at RED) and `PathLine::Paths` gaining
  `panel` (S2: `create_round.rs` L931-935 destructures it exhaustively, so mr-gui stops
  compiling); say the RED body keeps today's behaviour in the new type
  (`Some(home.join(SAVE_DEFAULT_NAME))`) and the RED commit may add `..` to the controller's
  pattern. Fails closed (compile error or STOP).
- M-2 [plan]: step 5's bar Save: the controller sets `bar-primary-to` from `opens`
  (`map_or(0, …)`, `create_round.rs` L856), `None` for both Mint and Save, and the bar's
  `clicked` (create.slint L1190-1194) calls `mint()` on 0; the plan names −1 but not the rule
  that sets it (step 5) nor the Slint branch (`-1 ⇒ open-save()`); `create_step5_bar_save_on_screen`
  catches a miss.
- M-3 [plan; E34 (3)]: the bag's geometry is not fixed: a `Rectangle` has no `padding` (an
  inner layout is needed), "6 px from the tiles" may be from the outline's outer edge (the
  row's "6 px inside it") or from the 2 px stroke's inner edge (the concept's CSS `padding: 6px`
  inside its `border`, 8 px from the outer edge); the tag-to-outline gap and the mechanism that
  levels the seed tiles' tops with the bag's tiles are unsaid. Visual only; the rows measure it
  and a differing measure is a STOP.
- M-4 [plan R-4]: a code 1 `shown` survives every change (`changed()` clears `minted` and
  `refused`, never `shown`), so after a step 1 preset change the lead names the new preset's
  seats for mr's old line (row 3: "Key 1 of 3 and Key 2 of 3 both have seed B …") above
  failure lines about the old setup. Conditions: a refused Mint; a preset change and the
  records typed again before the next Mint. No wrong card (the next Mint runs mr); a spec
  question (clear `shown` on a step 1 change, or read the lead at the Mint).

## Nit (one line each)

- N-1: `MintedView.tip: Tip` and `Called.tip: Option<Tip>`: two `Tip` types are in scope
  (`refugium_node::node::Tip { blocks, mediantime }`, `dashboard::format`'s `Tip { height,
  time }`); name which (no row reads the field).
- N-2: `fold_r1_i3_path_line_once_synced`'s rewrite says "once (the state then holds for each
  case: one window per case opens it)": each case's window needs its own toggle.

## Deferred minors in touched text (re-graded)

- `walk2-pr3-spec-r1-deferred-minors` M-3 (step 5's notes hold placeholders with no legend):
  D24-E34 (2), (3), (4), (8) touch the kit card text; still Minor (the legend is one press away
  under step 4's Minted "Show details"; nothing wrong is shown).
- `walk2-pr3-spec-r2-deferred-minors` N-1: closed by D24-E34 (1) as recorded; the body text
  matches E34 (1)'s example.
- The r2 fold's singular "1 plate" (1ae7757, read as new text): consistent with mr 922027fe's
  executor run and with the rows; no finding.

## Design concern (ungraded)

None.
