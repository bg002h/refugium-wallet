# Walk-2 PR 1 plan: the open points decided (D24-E32)

- Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr1`, branch `plan/walk2-pr1`, from
  12a6d1b. Brief: coordinator `briefs/walk2-pr1-plan-decide.md` (Opus, high), under
  Brian's autonomy grant through walk-2 PR 3 (2026-10-21). Every decision below is
  PROVISIONAL owed-to-brian.
- Commits: 17ecef1 `spec: D24-E32 walk-2 PR 1 open points (PROVISIONAL)` (UI spec and
  FOLLOWUPS); 03b4a89 `plan: walk-2 PR 1 cites D24-E32` (plan, coverage map, checker,
  gate; the gate's output is in its body); this report.
- Order of preference for each choice (the brief): what the app's screens already do,
  then what fails closed, then the smaller build.

## Decisions

| OP | Decision | Reason | D24-E32 item | Rows |
|---|---|---|---|---|
| OP-1 (r1 M-2) | The start-up try ending while the Node screen is shown keeps the place recorded when it opened | The Node screen did not open again; a reset sends a holder who came from Create or Restore to the start screen | (1) | `continue_place_kept_when_node_reopens` (new, S3), `continue_after_synced_connect` (case added, S4b) |
| OP-2 (r2 M-3) | Focus moves to "Continue to <place>" only when the Node screen is shown as the Connect gives Synced; after the holder left it, none, then or later | A move on the screen the holder went to takes the focus from under them; while Synced no screen offers the Node screen's opener, so a deferred move would rarely land | (2) | `synced_after_leaving_node_moves_no_focus` (new, S4b) |
| OP-3 (r1 M-3) | Written: `\n` after every line. Read: `str::lines` (a `\r` before `\n` dropped, the last line with or without `\n`); blank, `\r`-holding and repeated lines skipped; not UTF-8 = unreadable; `\n` and `\r` are a path's line breaks | Rust's `str::lines` reads so (smaller build); a CRLF file still reads; a skipped line costs at most a remembered path | (3) | `remembered_file_details` (new, S2), `remember_skips_unrememberable` (`\r` case added) |
| OP-4 (r2 M-4) | Check mark `M5 12l5 5 9-10` (the app's `WizIcons.check`), 14 px, `ice`, placed as `ActionNotice` places its icon; text Plex Sans, `body-size`, `text` | The app already draws its check mark with that path (r2's path would be a second one); the line takes the place of the state's text, an amber notice of `body-size` | (4) | `round_blocks_keep_their_look` (S5a) |
| OP-5 (r2 M-1) | The status bar's block does not scroll the page (r2's fix text) | The page would scroll toward a block that is not in it; `GuardedField` already has `in-page` for the same reason | (5) | `status_bar_state_text_block` (S5a) |
| OP-6 (r1 N-3) | Keep the text cursor; no code | It marks where Shift and the arrow keys start a selection, which a read-only `TextInput` still makes (`items/text.rs` L1033-1043) | (6) | `selectable_text_shift_arrow_selects` (new, S5a) |
| OP-7 | A list of amber notices: one block per notice | Each notice keeps its icon by staying whole (one `TextInput` has one colour); today's `for … ActionNotice` loops stay loops | (7) | `round_screens_selectable_blocks` (S5b) |
| OP-8 | Reasons under disabled controls: not blocks | The control already speaks the reason as its description (`reason:` / `accessible-description`) | (8) | same |
| OP-9 | Job and mr-call lines: not blocks, anywhere | The Node form names its own a hint; one rule everywhere | (9) | same |
| OP-10 | Legends: not blocks | Refugium's fixed explanation, not mr's output | (10) | same |
| OP-11 | Preset descriptions, letter hint, mk1 note, "Shown until …": not blocks | Fixed explanatory wording | (11) | same |
| OP-12 | Read line, Core line, Send's saved lines (one block): blocks; elapsed-time lines: not | The first hold this session's values; a line redrawn from the clock loses a selection at each redraw | (12) | same |
| OP-13 | Restore step 6's state name: not a block | A state's name, as the status bar's | (13) | same |
| OP-14 | Create step 5's plate-plan tokens, kit lines, checklist lines: one block per list; step 2's token (a row label) and letter table (same for every setup): not | Values and mr's printed lines vs labels and a fixed table; a list is one Tab stop | (14) | same |
| OP-15 (r1 design concern) | Balance: member label one block, its two amounts one block on one line (three spaces between); Send's From tick-box labels: not blocks | Two Tab stops per member shown instead of three; members with no funds stay folded; a tick box's text is its control's label | (15) | same |
| OP-16 | Dialog questions: not blocks | The path the replace question names is in the dialog's own field | (16) | same |
| OP-17 | Network band and tagline: not blocks | Fixed labels | (17) | same |
| OP-18 | Waiting texts (Create step 3's path line, Send's "No member has confirmed funds yet."): not blocks | Fixed wording standing in for a result | (18) | same |
| OP-19 | "Network: signet" a note's look; first-run line body text, no icon, not amber; list heading a field label's look, not a block | Amber is only for what needs action, and the U1 text under Connect is amber and carries the actions; the others take existing notes' and labels' looks | (19) | `round_blocks_keep_their_look` (S5a) |
| OP-20 (r1 N-4) | The path on its own line, as wide as the column; "Use this file" and "Forget" under it | A wrapping path beside buttons is measured at the row's width (`Footer`'s comment); §4.2.1 wraps every text inside the column | (20) | `node_screen_remembered_list` (S4c) |

OP-7 to OP-18 follow one rule, now in §5.5: a text is a block when it holds this
setup's, this node's or this session's own value or result; a fixed kind (title,
intro, description, legend, note, hint, disabled control's reason, job or mr-call
line, waiting text, dialog question, state name, band, tagline, control label, row
label, a table the same for every setup) is not, nor is a line redrawn from the clock;
consecutive lines of one list with one look are one block; each amber notice is its
own block. The plan's inventory carries each element's answer with its item.

No OP was left undecided.

## Spec and FOLLOWUPS (17ecef1)

- Header: erratum D24-E32, items (1) to (20), each with its why; "D24-E1 to D24-E17,
  D24-E30 and D24-E32 are its only changes". Body: §4.2.1 "Layout", "Connected",
  "Remembered cookie files", "The first-run line" and §5.5 "Selectable text" carry the
  items, marked `[D24-E32 (n)]`.
- FOLLOWUPS `walk2-fix-provisional`: OP-1 to OP-20, each with decision, alternative and
  switch. Deferred minors marked closed: `walk2-pr1-spec-r1-deferred-minors` M-2 (OP-1),
  M-3 (OP-3), N-3 (OP-6), N-4 (OP-20), the design concern (answered by (7) to (18));
  `walk2-pr1-spec-r2-deferred-minors` M-1 (OP-5), M-3 (OP-2), M-4 (OP-4, with the app's
  own path, not the fix text's).
- Rulings vs the spec: no ruling in the brief contradicts spec text; D24-E32 adds text
  only, and changes no earlier sentence's meaning.

## Plan (03b4a89)

New rows: `remembered_file_details` (S2), `continue_place_kept_when_node_reopens` (S3),
`synced_after_leaving_node_moves_no_focus` (S4b), `selectable_text_shift_arrow_selects`
(S5a). Extended rows: `remember_skips_unrememberable`, `continue_after_synced_connect`,
`node_screen_remembered_list`, `status_bar_state_text_block`,
`round_blocks_keep_their_look`, `round_screens_selectable_blocks`. Filters: S2 10 rows,
S3 3, S4b 5, S5a 14. Build mutants added per step. Inventory: no OP verdict left.
Coverage map: OP tags replaced by rows, 16 new lines for the body sentences. Checker:
mutant models for the new pure rows, part `e32`; gate: red proof `e32-cite-missing`.

## Machine checks (run, output)

`bash scripts/plan-gate-walk2-pr1.sh`, exit 0 (in full in 03b4a89's message):

```
plan-walk2-pr1-check: 57 passed, 0 failed
PASS ci/code-docs-check.sh: code-docs check: ok (197 code files, 307 docs files, 14 listed as code)
PASS ci/run-decision-test.sh: run-decision tests: 68 passed, 0 failed
PASS red proof … (sentence-unmapped, quote-not-in-spec, mutant-unnamed, inventory-row-missing, filter-short, e32-cite-missing)
PASS filter S1..S5b parses; matches 1, 0, 0, 3, 0, 0, 0, 2 (the rewritten rows that exist now)
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
plan-gate-walk2-pr1: 18 passed, 0 failed
```

RED proof of a new row: the plan with `(keep-dupes) ` removed from
`remembered_file_details`' Catches cell, `GATE_PARTS=static PLAN=<copy>`: exit 1,
`FAIL mutants: remembered_file_details: the row's Catches cell does not name mutant
'keep-dupes'`, `plan-gate-walk2-pr1: 8 passed, 1 failed (checker)`. The model on the
row's first value: right `['/a', '/b', '/c']`; lf-only `[]`; keep-blank `['/a', '',
'/b', '/c']`; keep-dupes `['/a', '/b', '/a', '/c']`; keep-cr-line `['/a', '/b',
'/x\ry', '/c']`; need-final-lf `['/a', '/b']`.

Cite check `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0,
`mr citations: 53, misses: 0`, `rpc misses: 0`. wizard_texts (`cargo nextest run
--locked -p refugium-view -E 'binary(wizard_texts)'`): `9 tests run: 9 passed`.
FOLLOWUPS OP lines (one-off grep, each `- OP-n [PR 1, D24-E32 (n)`): 20 of 20. The Slint
facts cited ((6), the plan's `items/text.rs` L1033-1043 and L1236-1247) were read in
the registry copy of `i-slint-core` 1.18.1.

## Not covered

The gate does not check: whether a row's Expected is what the spec means beyond the
quoted texts; layout values; whether a screen row can fail (build mutants at GREEN);
the full suite, Windows and xvfb jobs; the FOLLOWUPS OP lines (the checker does not
read FOLLOWUPS, which is not on CI's code-docs list; checked once above). Not
machine-checked: that every disabled control on a round screen speaks its reason as
its description (read for Mint, Print, Check, Watch, step 6's actions, Refresh, the
From tick boxes and Manual); that Create step 4 at 1440 x 560 can scroll (the row
asserts it and STOPs otherwise).

Note: the author report says 156 inventory elements; the checker counts 157 at
12a6d1b and now (the plan names no count).
