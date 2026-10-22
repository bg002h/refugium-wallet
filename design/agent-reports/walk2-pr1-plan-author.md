# Plan author report: signet walk 2, PR 1 (Node, selectable text)

- Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr1`, branch `plan/walk2-pr1`, off
  origin/main 48d9f8b. Brief: coordinator `briefs/walk2-pr1-plan.md` (with
  `author-brief-template.md`).
- Plan commit: e3e9ed2 (`plan: walk-2 PR 1 slim plan`, gate output in its body).
- Files: `design/PLAN_walk2_pr1.md` (the plan), `design/PLAN_walk2_pr1-coverage.tsv`
  (the coverage map), `scripts/plan-gate-walk2-pr1.sh` (the gate),
  `scripts/plan-walk2-pr1-check.py` (its static checks, stdlib only), and CI files:
  `ci/run-decision.sh` CODE_DOCS and `.github/workflows/ci.yml`'s push and
  pull_request path filters gain the three docs files the scripts read
  (`design/PLAN_walk2_pr1.md`, `design/PLAN_walk2_pr1-coverage.tsv`,
  `design/SPEC_framework_slint.md`), as `ci/code-docs-check.sh` requires.

## What the plan holds

| Part | What |
|---|---|
| Build impact closure | spec header items 1 to 8 (FOLLOWUPS `walk2-pr1-build-impact`) → S4a (1, 2, 3), S1 (4), S4b (5), S4c (6), S5b (7), S5a (8), each closed by its step's GREEN commit |
| PROVISIONAL items | P-1 to P-5, P-18, P-18b built as written; each with its switch location in the build |
| Names and seams | every new type, function, file, Slint component and bridge property (for example `Failure::CookieMissing` / `CookieUnreadable(CookieReadError)`, `Reason::U1a`, `refugium_node::remembered` with `PathStore`, `FileStore`, `MemoryStore`, `config_dir`, `AppView::continue_to`, `SelectableText` / `SelectableNotice` / `PanelLines` as the only read-only `TextInput` holders, `SelectableHarness`); test seams (constructed `io::Error`s, `MemoryStore`, a selection-clipboard platform in its own binary `selection_paste.rs`, mock time in its own binary `selectable_drag.rs`) |
| Readings R-1 to R-9 | points the plan reads from spec text or a record, each cited (e.g. R-1: "the error's text, as the system gives it" is `io::Error`'s `Display`, as the spec author measured) |
| Open points OP-1 to OP-20 | the spec leaves them; the plan decides none (below) |
| Existing tests | 8 greps re-run by the checker, every hit file listed with a rule; rules for what greps cannot list (`has_label` → `shows_line`; tests expected unchanged, STOP if one fails) |
| Steps | S1 (U1/U1a, 8 rows), S2 (remembered model, 9), S3 (Connected line, place, 2), S4a (layout, status bar, 8), S4b (Connected, Continue, 4), S4c (remembered on screen, 5), S5a (selectable parts, Node form, status bar, 13), S5b (other round screens, 4), S6 (close). 49 distinct rows, 5 of them rewrites of tree tests; each with Catches; screen steps list build mutants run at GREEN |
| Selectable text inventory | all 156 text elements of `ui/round/*.slint` and the `Footer` at 48d9f8b by file:line, each S (block id and look), N (kind) or OP-n |

## Gate output

`scripts/plan-gate-walk2-pr1.sh` on the committed tree, exit 0 (per-row lines elided):

```
plan-walk2-pr1-check: 45 passed, 0 failed
PASS coverage map: all 140 quotes occur in their spec
PASS coverage: every one of 102 sentences in 16 regions has a map line
PASS coverage map: every target is a RED row or an owner tag
PASS coverage: each of 49 RED rows is named by a map line
PASS impact: items 1 to 8 each close in a defined step's GREEN commit
PASS provisional: P-1 to P-5, P-18 and P-18b each have a row
PASS existing G1..G8: every grep hit listed with its count (8 lines)
PASS inventory: all 156 text elements of ui/round/*.slint and the Footer have a row
PASS inventory: each of 156 rows has a verdict
PASS names: 49 distinct RED rows (53 table rows); 5 rewrite tests of the tree, the rest are new
PASS filters: S1..S5b: each step's filter names exactly its rows (8 lines)
PASS mutants: 19 lines, each named mutant fails its row's values
PASS quotes: 20 texts occur verbatim in the spec and in the plan
PASS ci/code-docs-check.sh: code-docs check: ok (197 code files, 306 docs files, 14 listed as code)
PASS ci/run-decision-test.sh: run-decision tests: 68 passed, 0 failed
PASS red proof sentence-unmapped / quote-not-in-spec / mutant-unnamed / inventory-row-missing / filter-short: each exit 1 with its line
PASS filter S1..S5b parses; matches the rewritten rows that exist now (1, 0, 0, 3, 0, 0, 0, 2)
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
plan-gate-walk2-pr1: 17 passed, 0 failed
```

The gate shown going RED as a whole: `GATE_PARTS=static PLAN=<copy with "(kind-first) "
removed>` exits 1: `FAIL mutants: cookie_read_failure_kinds: the row's Catches cell
does not name mutant 'kind-first'`, `plan-gate-walk2-pr1: 7 passed, 1 failed
(checker)`. It also caught two of the author's own slips before commit: a hand-guessed
inventory line (`shell.slint:186`, the band is at :185) and a commit-message line
break that hid "closes build impact 6".

## Rulings and the spec

The brief carries no ruling. No spec text affected. The plan writes no erratum; every
point it needed the spec to decide and found undecided is an open point.

## Open points (STOPs for the build; each with its step)

OP-1 (S3, S4b; r1 M-2) "Continue to <place>" when the start-up try ends on an open Node
screen. OP-2 (S4b; r2 M-3) the focus when the holder left the Node screen before Synced.
OP-3 (S2, S4c; r1 M-3) `cookie-paths` details: blank, duplicate, CRLF, unterminated and
non-UTF-8 lines; the written line ends; whether "\r" is a line break. OP-4 (S4b; r2 M-4)
the Connected line's icon path, size and text look. OP-5 (S5a; r2 M-1) whether the
status bar's block scrolls the page. OP-6 (S5a; r1 N-3) the blinking cursor in a block.
OP-7 to OP-18 (S5b) E30's borderline texts by group: lists of amber notices (one block or
one per notice), reasons under disabled controls, job lines off the Node form, legends,
explanatory notes, result lines with values, Restore step 6's state name, identifier and
table texts, amounts inside labels and controls, dialog questions, the status bar's band
and tagline, waiting texts. OP-19 (S4a, S4c) the look of the form's new texts ("Network:
signet", the first-run line, the list heading). OP-20 (S4c; r1 N-4) a remembered path's
buttons beside or under it.

## Not covered (for the review brief)

The gate does not check: whether a row's Expected is what the spec means beyond the 20
quoted texts; layout values (the plan derives 720/536/560 px and states that a measured
difference is a STOP); whether a screen row can fail (build mutants at each GREEN);
Slint behaviours the drag, click and keyboard rows state (the protocol makes a
difference a STOP); the full suite, Windows and xvfb jobs (no code changes; CI runs
them on the PR, whose CI-file change is the CODE_DOCS listing).
