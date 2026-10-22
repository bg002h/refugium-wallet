# Walk-2 PR 2 plan, review r1 fold

- Folder: Opus, high effort (autonomy grant, Brian 2026-10-21). Worktree
  `/scratch/code/shibboleth/rw-plan-walk2-pr2`, branch `plan/walk2-pr2`, from 29a0193.
- Input: `design/agent-reports/walk2-pr2-plan-r1.md` (0 C / 5 I / 8 M / 1 N, persisted
  verbatim in 29a0193, not edited here).
- Fold commit: 4b1cfb1 `plan: walk-2 PR 2 r1 fold (0 C / 5 I)`.

## Findings

Each fact was re-checked against the code before folding. The proof runs used a scratch
worktree (`rw-plan-walk2-pr2-fold-proof`, never committed, removed afterwards).

- **I-1 folded as the reviewer wrote it.** The G1 row for `crates/refugium-view/tests/create_round.rs`
  now gives the rewrites of `create_step2_seat_map` and `create_step3_path_line`: Advanced
  first, kits ticked before the seats, then `assert!(m.choose_seat_seed(seat, l))` with
  B, B, F, P. Proof: a scratch `choose_seat_seed` with the plan's semantics on today's
  model. The r0 rule fails both tests (`i1_seat_map_r0_rule`: "seat 0 B", since no kit
  holds B; `i1_path_line_r0_rule`: "seat 1 B", refused in Guided). The fold's rewrites
  pass. With the RED stub (`false`), both fold rewrites fail on "seat 0 B".
- **I-2 folded as the reviewer wrote it.** Sign in with becomes its own element,
  `node-signin := VerticalLayout` holding `signin-value := SelectableText` (Plex Sans,
  `body-size`, `text`). `ShownValue` is unchanged. The fold also updates R-4, the G10
  rule, the S4 row `round_blocks_keep_their_look` and the S4 build mutant (`signin-value`
  in Mono), and adds a witness line. Proof: with r0's `value-family`, `element_at` reads
  `font-family` "root.value-family" from the one `value-block` that both LOOKS rows
  name. Against today's source, the fold's row fails: `look_of` gives "no `signin-value := `
  in round/node.slint".
- **I-3 folded.** `create-card` sets `font-size: Theme.body-size` ("Names" and the
  PROVISIONAL row (3)). The fold adds grep G18 `"create-card"` (round_screens.rs, 3 hits)
  with its S4 RED rule, the LOOKS expectation in `round_blocks_keep_their_look`, the S4
  build mutant (`create-card` left at `body-min`, `round_type_roles`) and a witness
  line. The reviewer's "existing-tests line" is G18, because the table's rows must come
  from greps. Proof: `look_of("round/create.slint", "create-card")` gives
  `Theme.body-min` today, so the row fails until GREEN.
- **I-4 folded as the reviewer wrote it, with one new PROVISIONAL item.** The fold changes
  the following:
  - `round_type_roles` accepts a tick's check mark (Plex Sans 14 px 400 `on-frost`).
  - It checks no fully transparent text (`PanelRow`'s layout copy, never drawn).
  - At S4 its list part skips "Create step 2".
  - S7 RED adds the row `round_type_roles` (rewritten) with "Create step 2" included,
    catching (token-shown). It has a witness line, and S7's filter is now 11 rows.

  Proof: a scratch test walked every text item on the tour's Create and Restore windows
  today and found:
  - (a) the row tokens "creator" and "heir1", Plex Mono 15 `#B7CBE4`, on Create step 2;
  - (b) 3 check marks, Plex Sans 14 `#05213F`;
  - (c) 445 fully transparent texts.

  §5.2's table and r0's list accept none of these looks. Every other unique look today
  is either one S4 changes or one the list names (header, rail, buttons, values, labels,
  amber notices). No fourth case was found.
- **I-5 folded with the plan-side fix: the spec already says this, so the plan was the
  defect.** §12.1 gives 26 px "with no intro" right after naming step 1's "Node", and
  §5.2 says the same for "a step page with no intro (Restore, §12.1)".
  - `NodeForm` puts the kicker and title in one `VerticalLayout` (spacing 8 px,
    `padding-bottom` 6 px when `kicker` is set) inside `NodeColumn`'s 20 px. Restore step
    1 gets 26 px; the Node screen keeps 20 px.
  - The fold updates R-4, the PROVISIONAL row (6) and the expectation in
    `create_page_heads_on_screen`, and adds an S4 build mutant (20 px whatever `kicker`)
    with a witness line.
  - Proof: the gap under "Node" measured today is 20 px on both Restore step 1 and the
    Node screen (Synced): title bottom 159, "Network: signet" top 179.

No finding was left unfolded. Every fact held.

## New PROVISIONAL item

- **D24-E33 (18) (R1-1), PROVISIONAL owed-to-brian.** A tick's check mark (the "✓" a
  ticked box draws) keeps its look: Plex Sans 14 px, 400, `on-frost`.
  - Why: §5.2's table gives the box's mark no role, and I-4's fold has to name its look.
    The smaller build keeps it.
  - Alternatives: the body role (15 px), or an icon in place of the glyph.
  - Switch: `TickBox`'s check mark `Text` in `ui/round/create.slint`.
  - Where it is recorded: spec header item (18), the §5.2 sentence marked
    [D24-E33 (18)], FOLLOWUPS `walk2-fix-provisional` line R1-1 [PR 2], the plan's
    PROVISIONAL row and its "Open points" intro, and S4's opening cites (18).
- The skip of fully transparent text is a reading of the row's scope (an invisible
  layout copy draws no text) and needs no spec text.

## Minors and Nit

M-1 to M-8, N-1 and the design concern were not folded. They are filed in FOLLOWUPS
`walk2-pr2-plan-r1-deferred-minors` (deferred-minor, owning phase walk-2 PR 2's build).

## Machine checks

- `bash scripts/plan-gate-walk2-pr2.sh` exited 0: "plan-walk2-pr2-check: 89 passed, 0
  failed"; "plan-gate-walk2-pr2: 37 passed, 0 failed" (S7's filter parses and matches
  3). The static parts re-run on 4b1cfb1 gave 28 passed, 0 failed.
- The checker's e33 part now holds fold items (`E33_FOLD = {18: "R1-1"}`). Each item
  needs a "PROVISIONAL items" row, and a fold item must be named, with its FOLLOWUPS
  label, in "Open points".
- New red proofs, each exiting 1 with its failure line:
  - r1-e33-fold-unrowed: "D24-E33 (18) has no row in 'PROVISIONAL items'"
  - r1-e33-fold-unnamed: "… does not name D24-E33 (18) and its line R1-1"
  - r1-filter-s7-short: "S7's filter names ['round_type_roles'] unlike its tables"
  - r1-existing-g18-missing: "existing G18 ('"create-card"'): tree … vs table {}"
  - r1-sentence-unmapped: "no map line for sentence … A tick's check mark keeps its look"
  - r1-s7-row-unwitnessed: "S7 round_type_roles: Catches item '(token-shown) …' has no
    witness line"
  - r1-build-unwitnessed: "S4 round_blocks_keep_their_look: named 1 times in Build
    mutants, 0 witness lines from them"
- e33-cite-missing now uses (19), because (18) exists.
- Row RED proofs against the current code are under "Findings" (I-1 to I-5).
- Cite check (`design/agent-reports/ui-spec-create-restore-cite-check.py`): mr citations
  53, misses 0; rpc misses 0.
- `ci/code-docs-check.sh`: ok (203 code files, 328 docs files, 18 listed as code).
- `ci/run-decision-test.sh`: 72 passed, 0 failed.
- wizard_texts: 9 tests run, 9 passed.
- Not covered (the gate's own line): whether a row's Expected is what the spec means
  beyond quoted texts and modelled rules; whether witness states truly show their
  mutants; layout values and Slint behaviour; whether a screen row can fail (the build
  mutants at GREEN); the full suite, Windows and xvfb; whether D24-E33's decisions are
  right (PROVISIONAL).
