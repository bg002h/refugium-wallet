# Walk-2 PR 2 plan: the open points decided (D24-E33)

- Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr2`, branch `plan/walk2-pr2`, from
  744960f. Brief: coordinator `briefs/walk2-pr2-plan-decide.md` (Opus, high), under
  Brian's autonomy grant through walk-2 PR 3 (2026-10-21). Every decision below is
  PROVISIONAL owed-to-brian.
- Commits: 056a278 `spec: D24-E33 walk-2 PR 2 open points (PROVISIONAL)` (UI spec and
  FOLLOWUPS); 65907e5 `plan: walk-2 PR 2 cites D24-E33` (plan, coverage map, witness
  map, checker, gate; the gate's output is in its body); this report.
- Order of preference for each choice (the brief): what the approved concept canvas or
  the app's screens already do, then what fails closed, then the smaller build. For the
  type-size points (OP-2, OP-3, OP-5, OP-6, OP-15, OP-17) the canvas
  (https://claude.ai/artifact/QxUR3e8JftLsjoyyL2pE74, `project/*.dc.html`, read with the
  Artifact tool) was read first.

## Decisions

| OP | Decision | Reason | D24-E33 item | Rows |
|---|---|---|---|---|
| OP-1 | Status bar state name Plex Sans 14 px 500 `text` only on the round's footers (`round`); the stand-in shell's footer keeps Plex Mono | §5.2 binds this round's screens; the stand-in label is profile chrome, not a node state; eight dashboard and stand-in golden sets stay | (1) | `round_type_roles` (S4: shot `dashboard-overview-signet`'s footer label Plex Mono) |
| OP-2 | Amber notices keep their sizes: a state's or result's text `body-size` (15 px), every other amber notice `body-min` (14 px); step 2's gate notices and the cleared-keys notice 14 px. §5.2's body-row "notices" are non-amber ones | The canvas's one amber notice (`Seeds.dc.html`) is 13 px, which §5.2's minimum makes 14; the app already sizes them so (job, Minted, interrupted and amber result lines set `Theme.body-size`; refusals, leads and panel top lines use `SelectableNotice`'s `body-min` default); §5.5 [D24-E30] keeps a block's size; no component changes. Departs from the author's recommendation (a), 15 px for all | (2) | `round_type_roles`, `round_blocks_keep_their_look` (S4, S7) |
| OP-3 | Restore step 2's "Card strings" field text Plex Mono 14 px | A field that takes a value; every round field is `GuardedField` at `body-min`; the canvas's template field is 14 px Plex Mono; "card strings 15 px" is card strings shown as a value | (3) | `round_type_roles` |
| OP-4 | Rail titles and disc numerals unchanged | The canvas's rail has the same sizes and faces (14 px titles, Cinzel 700 12 px discs); `RailBody` and `Disc` are shared with the stand-in wizard, whose goldens stay | (4) | `round_type_roles` |
| OP-5 | CSS's line height: `line-height-factor` 1.55 / 1.3 (intro), 1.5 / 1.3 (blurb) | The canvas is HTML (`line-height: 1.55` / `1.5` on the font size); Plex Sans's natural line height is 1.3 em (checker fact) and Slint's factor multiplies it | (5) | `create_page_heads_on_screen`, `create_step1_cards_on_screen` |
| OP-6 | 26 px under the title on Restore's step pages (no intro) | The canvas puts its 26 px as `main`'s `gap` after the head block, whatever the head's last line | (6) | `create_page_heads_on_screen` |
| OP-7 | Card description: blurb, each path line, the heir-1 line where shown, mr's description, joined by `\n` | The order the card shows them; the app already joins a gate's lines with `\n` for a control's description (`Gate::off(lines.join("\n"))`) | (7) | `step1_preset_cards` (S3, exact strings), `create_step1_cards_on_screen` |
| OP-8 (r1 M-4) | The heir keeps `Executor(Some(id))`: no pill chosen, no mode line; chosen again if that row is an Executor again; step 2's gate does not wait; step 3's path call shows mr's refusal | The controller already chooses no pill (`selected: mode == HeirCard::Executor(Some(*h))` over Executor rows) and `inputs()` already sends `executor:` with no helper; it fails closed: mr 922027fe, run, exits 1 at the path call with "mr: \`--heir-card\` value 1: the executor names no helper role (the run declares no helper role)" (heir-card check `app/create.rs` L1837 before the keys check L2018); falling back to Sealed would pick a mode the holder did not choose | (8) | `step2_letter_loss` (S1), `create_step2_rows_on_screen` (S7) |
| OP-9 (r1 M-5) | One hint line per disabled letter, in letter order; a letter several seats chose names the first in seat order | Each line answers one pill, which speaks the same line | (9) | `step2_seat_choices`, `create_step2_seat_pickers_on_screen` |
| OP-10 (r2 M-3) | Only a step 1 change that clears a key field holding text replaces a step 2 notice; one that clears none leaves it | The step 1 text says step 1 cleared every record, false after a change that cleared none; the notice's first sentence starts it only on such a change | (10) | `step2_cleared_notice` (new case, modelled) |
| OP-11 (r1 M-3) | "Other Refugium cards" last on step 3 whatever the path line shows (r1's fix text) | Mint waits for the tick, so it stays answerable in every state, as at step 2 before | (11) | `create_step3_page_on_screen` |
| OP-12 | "Path:" a field label (not a block); the path alone a Plex Mono 14 px block 8 px to its right | A block is one read-only input with one face; §5.2 keeps Plex Mono for values; a label is not a block | (12) | `create_step3_page_on_screen`, `round_screens_selectable_blocks`, `round_blocks_keep_their_look` |
| OP-13 | The canvas's seat table: Seed 64 px; Seat, Spends, Held by 2 : 1.4 : 2 of the rest; 16 px gaps; cells wrap | §8.3 takes the headers "as the concept's seat table" (`People.dc.html`: `64px minmax(0, 2fr) minmax(0, 1.4fr) minmax(0, 2fr)`, gap 16 px), whose letter column is the seed's. Departs from the author's recommendation (equal quarters) | (13) | `create_step2_glance_on_screen` |
| OP-14 | Pills wrap, left-aligned, 8 px apart along and between lines (`FlexboxLayout`) | The letter ticks already wrap (walk 1 N-8), every screen fits the minimum window; Slint 1.18.1's `FlexboxLayout` wraps: a probe component built in `mr-gui` (`cargo check -p mr-gui` exit 0), and the same probe with an unknown element in its place failed (exit 101), tree restored | (14) | `create_step2_rows_on_screen`, `create_step2_seat_pickers_on_screen` |
| OP-15 | "What mr printed" Cinzel 19 px everywhere, Balance, Receive and Send included | §5.2's table names it; one component (`MrPanel`, 18 px today) draws it everywhere | (15) | `round_type_roles` |
| OP-16 | Re-pressing the chosen seed pill does nothing and is no change | One-of-N choices keep the chosen one; an unchoose would clear a key record without asking | (16) | `step2_seat_choices`, `create_step2_seat_pickers_on_screen` |
| OP-17 | Step 5's "<token>: <name>" block Plex Sans 14 px 400 `text` | §5.2 keeps Plex Mono off names and roles; Refugium composes these lines (`Step5.tokens`), not mr; the block keeps its size | (17) | `round_type_roles`, `round_blocks_keep_their_look` |

No OP was left undecided.

## Spec and FOLLOWUPS (056a278)

- Header: erratum D24-E33, items (1) to (17), each with its why, before "Build impact
  (walk-2 PR 2)"; the list of draft 24's changes adds D24-E33. Body, each marked
  `[D24-E33 (n)]`: §5.2 "Type roles" ((1) to (6), (15), (17)); §8.3 "Step 1's cards"
  (7), "Step 2's page" ((8), (9), (13), (14), (16)), "Cleared keys notice" (10), "The
  path for each seat" (12), "Other Refugium cards" (11); §12.1 (6).
- FOLLOWUPS `walk2-fix-provisional`: lines `OP-1 [PR 2, D24-E33 (1)]` to `OP-17 [PR 2,
  D24-E33 (17)]`, each with decision, alternative and switch; its Source line names them.
  Closed: `walk2-pr2-spec-r1-deferred-minors` M-3 (OP-11), M-4 (OP-8), M-5 (OP-9);
  `walk2-pr2-spec-r2-deferred-minors` M-3 (OP-10).
- Rulings vs the spec: the brief carries no ruling of Brian's. D24-E33 adds text and
  changes no earlier sentence's wording; item (2) reads §5.2's body row "notices" as
  non-amber notices (a reading written as text, not a new rule), and (10) narrows
  "a later step 1 change replaces it" to a change that clears a field holding text.

## Plan (65907e5)

No new rows; 14 row entries (13 rows; `round_blocks_keep_their_look` at S4 and S7) extended where their OP's text was (S1 `step2_seat_choices`,
`step2_letter_loss`, `step2_cleared_notice`; S3 `step1_preset_cards`; S4
`create_page_heads_on_screen`, `round_type_roles`, `round_blocks_keep_their_look`; S6
`create_step1_cards_on_screen`; S7 `create_step2_glance_on_screen`,
`create_step2_rows_on_screen`, `create_step2_seat_pickers_on_screen`,
`round_blocks_keep_their_look`; S8 `create_step3_page_on_screen`,
`round_screens_selectable_blocks`), with 20 new Catches tags and 11 new Build mutants,
28 witness lines added and 3 re-anchored. "Open points, decided by D24-E33" replaces "Open points"; each
step's opening paragraph cites its items; the PROVISIONAL table gains D24-E33's
switches; Names fixes `PillRow`, `GlanceCard`'s widths, `KeySeatBlock`'s Path line,
`Footer`'s family by `round`, `StepHead`'s gap, `spoken`'s join. Coverage map: OP tags
replaced by rows, 18 lines added for E33's body sentences (277 sentences, 22 regions).
Checker: part `e33` replaces `open points`; `m_card` models `spoken`, `m_notice` the
step 1 change that clears nothing; facts re-read mr's preset descriptions (cargo git
checkout of mnemonic-refugium 922027fe) and Slint 1.18.1's `FlexboxLayout`.

## Machine checks (run, output)

`bash scripts/plan-gate-walk2-pr2.sh`, exit 0 (in full in 65907e5's message):

```
plan-walk2-pr2-check: 88 passed, 0 failed
PASS ci/code-docs-check.sh: code-docs check: ok (203 code files, 326 docs files, 18 listed as code)
PASS ci/run-decision-test.sh: run-decision tests: 72 passed, 0 failed
PASS red proof … (sentence-unmapped, quote-not-in-spec, mutant-unnamed, model-value-moved, filter-short,
     impact-unclosed, provisional-missing, e33-uncited, e33-cite-missing, e33-row-mutant-unnamed,
     e33-model-value-moved, reading-uncited, quote-dropped, existing-row-missing, catches-unwitnessed,
     e33-catches-unwitnessed, build-unwitnessed, witness-state-moved)
PASS filter S1..S8 parses; matches 2, 5, 0, 2, 1, 3, 3, 4 (the rewritten rows that exist now)
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
plan-gate-walk2-pr2: 30 passed, 0 failed
```

RED proof of a new row (in the gate, `e33-row-mutant-unnamed`): the plan with
"(spoken-no-heir-note) `spoken` without the heir-1 line; " removed from
`step1_preset_cards`' Catches cell: exit 1, `FAIL mutants: step1_preset_cards: the row's
Catches cell does not name mutant 'spoken-no-heir-note'`, `plan-walk2-pr2-check: 88
passed, 1 failed`. The models on the new values: `step2_cleared_notice`'s events (seat 0,
seat 1, a step 1 change clearing nothing): right "A change cleared the key record of
Owner, Heir at step 3: paste each again there."; any-step1-replaces "A change at step 1
cleared every key record at step 3: paste each again there.". `step1_preset_cards`'
`3of5-2heirs` `spoken`: right joined by `\n` with the heir-1 line; spoken-no-heir-note
without it; spoken-space-joined joined by " ".

Cite check `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0,
`mr citations: 53, misses: 0`, `rpc misses: 0`. wizard_texts (`cargo nextest run
--locked -p refugium-view -E 'binary(wizard_texts)'`): `9 tests run: 9 passed`. FOLLOWUPS
OP lines (grep `^- OP-[0-9]* \[PR 2, D24-E33`): 17 of 17. mr 922027fe, run for (8): with
`--heir-card heir1=executor:` and no helper role, exit 1 with the refusal quoted above;
with `helper1=helper` and `executor:helper1`, the path line "create needs a key for every
seat".

## Not covered

The gate does not check: whether a row's Expected is what the spec means beyond the
quoted texts and the modelled rules; layout values (the glance widths, the 360 px pill
wrap, the 26 px gap; only the build measures them, and a differing measure is a STOP);
whether a screen row can fail (build mutants at GREEN); the full suite, Windows and xvfb
jobs; the FOLLOWUPS OP lines (FOLLOWUPS is not on CI's code-docs list; counted once
above); whether D24-E33's decisions are the right ones (PROVISIONAL owed-to-brian). Not
machine-checked: that the four role pills take two lines at 360 x 560 (estimated from
label widths; `create_step2_rows_on_screen` asserts it and STOPs otherwise).
