# Walk-2 PR 3 plan: the open points decided (D24-E34)

- Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr3`, branch `plan/walk2-pr3`, from 638c308.
  Brief: coordinator `briefs/walk2-pr3-plan-decide.md` (Opus, high), under Brian's autonomy
  grant through walk-2 PR 3 (2026-10-21). Every decision below is PROVISIONAL owed-to-brian.
- Commits: e89d0e2 `spec: D24-E34 walk-2 PR 3 open points (PROVISIONAL)` (UI spec and
  FOLLOWUPS); 3207104 `plan: walk-2 PR 3 cites D24-E34` (plan, coverage map, witness map,
  checker, gate; the gate's output is in its body); this report.
- Order of preference (the brief): what the concept canvas (`project/Plates.dc.html`, read
  from a scratchpad copy of the approved canvas) or the app's screens already do, then what
  fails closed, then the smaller build. The author's recommendations were a starting point;
  there were none recorded per OP.

## Decisions

| OP | Decision | Reason | D24-E34 item | Rows |
|---|---|---|---|---|
| OP-1 (spec r2 N-1, closed) | The heir-1 wait line is shown as written between its outer quotes, `<W>` filled: inner double quotes and backticks shown; "(§5.4)" leaves the shown text (the spec sentence now reads "…rounded down, and…", the §5.4 reference moved after it). `HEIR1_WAIT_SENTENCE` = "Heir 1's wait is 65,535 blocks (`older(65535)`): "<W>" as Refugium writes it, rounded down, and "about 410 days" as mr writes it; at 9 minutes per block it is 409.6 days." | The app shows backticks in every text the spec quotes with them (`mr_panel` legend lines, row 4's lead); the quotes set apart the two writings of one wait; the holder has no §5.4. The text is now in the spec verbatim, so `create_pr3_texts_are_the_specs` checks it | (1) | `step1_details_lines`, `create_pr3_texts_are_the_specs`, `create_step1_details_on_screen` |
| OP-2 | Card tile mark "◊" (U+25CA), Cinzel 700 20 px | The concept's diamond in the face §8.3 gives; U+25C8 is in no shipped face and no font is added (G-18). Font check re-run (below): "◊" is in all seven shipped faces, Cinzel-700 included; U+25C8 in none | (2) | `step5_kit_cards_example`, `create_pr3_texts_are_the_specs`, `create_step5_kits_on_screen` |
| OP-3 | In a sealed kit the bag (card tile, then key tiles) first, then the seed tiles in mr's order, tops level with the bag's tiles | The canvas's `heirKit` draws the sealed mr1 plate first and the ms1 plate after it, every tile on one line; the bag is one outline, so card and keys stand together and the card leads, as in mr's order | (3) | `create_step5_kits_on_screen` |
| OP-4 | A kit card is a `groupbox` (Slint 1.18.1 `AccessibleRole::Groupbox`, checked in `i-slint-common` 1.18.1 `enums.rs`), label its title, description the role line, "SEALED" or the no-card line, and the count line joined by `\n`; no Tab stop itself; a plain "Kit" card has no description | D24-E33 (7) already joins a card's description by `\n`; the card holds a button and a block, so a group, not a text leaf; a summary that is no control takes no Tab stop | (4) | `step5_kit_cards_example`, `step5_kit_cards_executor`, `step5_read_kits_rules`, `create_step5_kits_on_screen` |
| OP-5 | Seat, Seed, Held by cells and Key record "not yet" / "mk1 plate": Plex Sans 14 px 400 `text` | §8.3 gives the card the glance card's look, and `GlanceCard` draws every cell Plex Sans `body-min` `Theme.text`; only the fingerprint (value) and "entered…" (hint) have roles of their own | (5) | `create_step4_summary_on_screen` |
| OP-6 | `HeirCard::Executor(None)` shows "<row title>'s card: no way of keeping it is chosen (step 2)" | `inputs()` sends `executor:` with no helper for it, as for a lost executor, which mr refuses at step 3 [D24-E33 (8)]; any other line would name a mode mr will not mint | (6) | `mint_summary_heir_modes` |
| OP-7 | A seat line whose seat `<j>` the setup lacks, or whose `<L>` no kit holds, is its own to-do, verbatim | Fails closed: says exactly what mr printed (the brief's rule for summaries), where a check line would name no seat or no holder. Widened from OP-7's seat case to the empty-holder case, same rule | (7) | `minted_todo_list` |
| OP-8 | "SEALED" in Plex Sans (`Theme.body`) | §5.2 keeps Plex Mono off labels; §8.3 gives the tag the "Selected" chip's values (12 px 600 0.72 px), which `ShapeCard` draws in `Theme.body`; the canvas's Plex Mono 8 px tag is already departed from in size and weight | (8) | `create_step5_kits_on_screen`, `round_type_roles` (S9) |
| OP-9 | A Mint that gives Minted calls `to-step-top()`: the step's first line at the top of the view (content-y 0 wide; the stacked rail out of view narrow) | The app opens every step so (`CreateScreen.to-step-top`, walk 1 N-1, whole-diff r1 I-1); the page's own top would show the rail, not the Minted section, on a narrow window | (9) | `create_minted_section_on_screen` |

No OP was left undecided.

## Spec and FOLLOWUPS (e89d0e2)

- Header: erratum D24-E34, items (1) to (9) with their whys, before "Build impact (walk-2 PR
  3)"; the list of draft 24's changes reads "D24-E1 to D24-E30 and D24-E32 to D24-E34". The
  header names the concept's mark by code point only, so "◈" is nowhere in the spec (a stale
  `CARD_MARK` fails `create_pr3_texts_are_the_specs`).
- Body, each marked once `[D24-E34 (n)]`: §8.3 "Step 1's details" (1), "The summary before
  Mint" item 2 (5) and item 3 (6), Minted item 4's seat lines (7), the Minted paragraph (9),
  "A kit card" tiles (2), bag (3), tag (8), spoken (4).
- FOLLOWUPS `walk2-fix-provisional`: lines `OP-1 [PR 3, D24-E34 (1)]` to `OP-9 [PR 3,
  D24-E34 (9)]`, each with decision, alternative and switch; its Source line names them.
  `walk2-pr3-spec-r2-deferred-minors`: N-1 closed by D24-E34 (1); still deferred M-1 to M-4.
- Rulings vs the spec: no ruling of Brian's in the brief. D24-E34 adds text; (1) moves
  "(§5.4)" out of the quoted line (the reading N-1 asked for), the only reworded sentence.

## Plan (3207104)

"Open points, decided by D24-E34" replaces "Open points (the build STOPs at each)"; each
step's opening paragraph cites its items; PROVISIONAL gains nine switch rows; Names fixes the
decided texts, `KitCard.spoken`, the cells' looks, `KitCardView`'s order, `groupbox` and tag
face, `todo_line`'s verbatim cases and the scroll. 12 row entries tightened, 13 new Catches
tags (9 modelled), 10 new Build mutants, 14 witness lines added and 1 re-anchored; coverage
map 8 OP tags replaced by rows, 6 lines added, 2 re-quoted (172 lines). The implementer
protocol STOPs on any point D24-E34 does not decide. Checker part `e34` replaces `open
points`; fonts check the decided mark (`--card-mark` replaces `--strict-fonts`).

## Machine checks (run, output)

`FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/plan-gate-walk2-pr3.sh`, exit 0 (full
output in 3207104's message):

```
plan-walk2-pr3-check: 110 passed, 0 failed
PASS spec-walk2-pr3-check.py --followups: 139 ok, none FAIL
PASS ci/code-docs-check.sh: code-docs check: ok (208 code files, 346 docs files, 21 listed as code)
PASS ci/run-decision-test.sh: run-decision tests: 75 passed, 0 failed
PASS red proof e34-uncited: exit 1, FAIL e34: OP-7 → D24-E34 (7) names S4, whose opening paragraph does not cite it
PASS red proof e34-op-unmapped: exit 1, FAIL e34: OP-10 is cited but not mapped
PASS red proof e34-row-uncited: exit 1, FAIL e34: OP-6's row mint_summary_heir_modes does not cite D24-E34 (6)
PASS red proof e34-row-mutant-unnamed: exit 1, FAIL mutants: mint_summary_heir_modes: the row's Catches cell does not name mutant 'none-no-line'
PASS red proof e34-model-value-moved: exit 1, FAIL mutants: minted_todo_list: value 'seat 0\'s line with B → "" (no kit holds B) → the line itself' the mode…
PASS red proof e34-followups: exit 1, e34: FOLLOWUPS walk2-fix-provisional has no line OP-5 [PR 3, D24-E34 (5)] (owed-to-brian)
PASS red proof card-mark-concept: exit 1, FAIL fonts: Cinzel-700.ttf lacks ['◈'] of 'ABCDEFGHIJKLMNOP◈'
… (the 14 other checker red proofs, all PASS)
PASS filter S1 … S9 parse; matches 2, 2, 0, 4, 0, 7, 0, 5, 9 (the rewritten rows that exist now)
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
plan-gate-walk2-pr3: 35 passed, 0 failed
```

RED proof of a new row: `e34-row-mutant-unnamed` (the plan with "(none-no-line) …" removed
from `mint_summary_heir_modes`' Catches cell exits 1 naming it) and `e34-model-value-moved`
(`minted_todo_list`'s new no-holder value changed exits 1). The new models, run on the rows'
values: every one of the 9 new modelled mutants fails its row (`section-ref-shown`,
`marks-dropped`, `none-no-line`, `none-kept-by-blank`, `unnamed-seat-blank`,
`no-holder-blank`, `spoken-space-joined`, `spoken-no-tag`, `spoken-no-card-line`).

Font coverage (the author's `cmap` reader on `crates/mr-gui/ui/fonts`): U+25CA in
Cinzel-600, Cinzel-700, IBMPlexMono-Medium, IBMPlexMono-Regular, IBMPlexSans-400/500/600;
U+25C8, U+25C6, U+25C7, U+2666, U+2756, U+2726 in none. The checker's fonts part: "64 new
texts in their faces, D24-E34 (2)'s '◊' in Cinzel 700 and the spec; the concept's U+25C8 in
no shipped face and not in the spec".

Separately: `python3 scripts/spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md` exit 0,
139 ok; `python3 design/agent-reports/ui-spec-create-restore-cite-check.py` exit 0, "mr
citations: 52, misses: 0", "rpc misses: 0"; `bash ci/code-docs-check.sh` ok;
`bash ci/run-decision-test.sh` 75 passed (both also inside the gate).

## Not covered

Whether D24-E34's decisions are the right ones (PROVISIONAL owed-to-brian); layout values
the rows state (the seed tile 8 px right of the bag and level with its tiles, the narrow
scroll; only the build measures them, and a differing measure is a STOP); whether a screen
row can fail (build mutants at GREEN); whether a witness line's state truly shows its
mutant's element; the full suite, Windows and xvfb jobs (no product code changes).
