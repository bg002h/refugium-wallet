# Plan author report: signet walk 2, PR 2 (Create look and flow)

- Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr2`, branch `plan/walk2-pr2`, off
  origin/main d6643a1 (PR 51, the walk-2 PR 2 spec). Brief: coordinator
  `briefs/walk2-pr2-plan.md` (with `author-brief-template.md`). Author: Opus, high.
- Plan commit: 78afeff (`plan: walk-2 PR 2 slim plan`, gate output in its body).
- Files: `design/PLAN_walk2_pr2.md` (the plan), `design/PLAN_walk2_pr2-coverage.tsv`
  (the coverage map), `design/PLAN_walk2_pr2-witnesses.tsv` (the witness map),
  `scripts/plan-gate-walk2-pr2.sh` (the gate), `scripts/plan-walk2-pr2-check.py` (its
  static checks, stdlib only, from PR 1's checker), and CI files: `ci/run-decision.sh`
  CODE_DOCS and `.github/workflows/ci.yml`'s push and pull_request path filters gain the
  plan's three docs files, which the checker reads (`ci/code-docs-check.sh` requires it).

## What the plan holds

| Part | What |
|---|---|
| Build impact closure | spec header items 1 to 7 (FOLLOWUPS `walk2-pr2-build-impact`) → S4 (1, 2), S5 (3), S6 (4), S7 (5), S8 (6, 7), each closed by its step's GREEN commit |
| PROVISIONAL items | P-6 to P-13, P-8b, P-8c, P-18c, P-19, P-21 built as written, each with its switch in the build |
| Readings R-1 to R-13 | R-1 and R-2 are the brief's adopted r3 M-1 and M-2 (quoted below); the others read spec text (e.g. R-4: Balance, Receive, Send and the Node screen change only their titles, Sign in with's face and the status bar name; R-9: `<D>` from the session tip whatever the state) |
| Open points OP-1 to OP-17 | the spec leaves them; the plan decides none (below) |
| Names and seams | every new type, function, file, text constant, Slint component, struct field and bridge property; stubs at RED (no compile-failure REDs); recording clipboard; `Dating` given directly; the font helpers moved to `tests/common` |
| Existing tests | 17 greps re-run by the checker, every hit file with a rule; fixture rules F-1 (the start Creator row), F-2 (a seat's seed chosen), F-3 (first-word ticks), F-4 (the bar's Continue), F-5 (the step head) for what greps cannot list; the S1/S2 rules that keep the whole suite green at each GREEN (the hint text, the tick's new label) |
| Steps | S1 step 2 model (12 rows), S2 steps 3-4 model (12), S3 numerals/heads/rail/bar/cards model (7), S4 numerals, kickers, type roles (7), S5 action bar and rail (4), S6 step 1 cards (6), S7 step 2 page (10), S8 steps 3-4 pages (7), S9 close. 58 distinct rows, 13 of them rewrites of tree tests; model rows' mutants modelled by the checker, screen steps' Build mutants listed and witnessed |
| Selectable blocks | added `create-cleared-notice`, `create-gate-notice`, `create-seat-path`; removed `create-letter-refusal`; the not-blocks the spec names |

## Gate output

`scripts/plan-gate-walk2-pr2.sh` on the committed tree, exit 0:

```
plan-walk2-pr2-check: 85 passed, 0 failed
PASS checker: plan-walk2-pr2-check: 85 passed, 0 failed
PASS ci/code-docs-check.sh: code-docs check: ok (202 code files, 325 docs files, 18 listed as code)
PASS ci/run-decision-test.sh: run-decision tests: 72 passed, 0 failed
PASS red proof sentence-unmapped / quote-not-in-spec / mutant-unnamed / model-value-moved /
     filter-short / impact-unclosed / provisional-missing / op-uncited / reading-uncited /
     quote-dropped / existing-row-missing / catches-unwitnessed / build-unwitnessed /
     witness-state-moved: each exit 1 with its line (14 lines)
PASS filter S1..S8 parses; matches the rewritten rows that exist now (2, 5, 0, 2, 1, 3, 3, 4)
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
plan-gate-walk2-pr2: 26 passed, 0 failed
```

The checker's 85 passes: coverage (259 quotes in the spec; all 259 sentences of 22
regions mapped; every target a row or owner tag; each of 58 rows mapped), impact,
provisional, 17 existing greps, names (58 rows, 66 table rows, 13 rewrites), 8 filters,
47 mutant lines (15 modelled rows: every named mutant fails the row's values, every value
the model uses is in the row), screen mutants, witnesses (85 map lines; all 101 Catches
items and every Build mutant witnessed), quotes (34 texts), readings, open points, facts
(`Theme.caption` #8FA8C8 at 8.07, 5.90, 7.42:1 on ground, glow, panel as §5.1 says; the
role fonts shipped; Plex Sans's natural line height 1.3 em; `WizIcons.check`; the BIP-39
block words of the rows, from the registry's bip39 2.2.2).

The gate shown going RED as a whole: `GATE_PARTS=static PLAN=<copy with "(seat-first) "
removed>` exits 1: `FAIL mutants: step2_gate_order: the row's Catches cell does not name
mutant 'seat-first'`, `FAIL witnesses: S1 step2_gate_order: Catches item 'the seat item
before the seeds item' has no witness line`, `plan-gate-walk2-pr2: 15 passed, 2 failed
(checker red proof mutant-unnamed)`. It caught the author's own slips before commit: a
Catches cell whose `";"` split one item in two, two red proofs whose expected line was
wrong, an S4 cite written as a range, and the R-2 cite.

Not covered (the gate's last line; the review brief should name it): whether a row's
Expected is what the spec means beyond the quoted texts and the modelled rules; whether
a witness line's state truly shows its mutant's element; layout values and Slint
behaviour (only the build measures them); whether a screen row can fail (the build
mutants at each GREEN show it); the full suite, Windows and xvfb jobs (no code changes);
the FOLLOWUPS entries the readings cite (FOLLOWUPS is not on CI's code-docs list; quoted
here instead); the open points' recommendations.

## Rulings and the spec

The brief carries no ruling of Brian's. It adopts two readings, which are the plan's R-1
and R-2; no spec text is affected (each reads existing spec text, the way the r3
reviewer's fix text says), so no erratum is written. Verbatim, FOLLOWUPS
`walk2-pr2-spec-r3-deferred-minors`:

- M-1 [fold]: "<seat names> are those seats' names" can read as every seat the heir's
  letters fill (Owner, Heir) or only the any-time ones (Owner); say "the seats of that
  list it fills, in seat order".
- M-2 [fold]: with three or more Creator rows, "one notice per item that fails" leaves
  open whether every Creator row after the first shows the second-Creator notice or only
  the second row; say "under every Creator row after the first".

## Open points (STOPs for the build; each with its step and the recommendation)

OP-1 (S4) the stand-in shell's footer label: round footers only (rec.) or every footer.
OP-2 (S4) amber notices on Create and Restore: 15 px ("Body, notices", rec.) or keep 14 px
refusals. OP-3 (S4) Restore's "Card strings" field: 14 px (rec.) or 15 px. OP-4 (S4) rail
titles and disc numerals: unchanged (rec.). OP-5 (S4, S6) "line height ×1.55/×1.5": CSS
meaning, Slint factor 1.192/1.154 (rec.), or the factor as written. OP-6 (S4) Restore's gap
under a title with no intro: 26 px (rec.). OP-7 (S6) a card's spoken description: blurb,
lines, heir-1 line, mr's description, joined by "\n" (rec.). OP-8 (S1, S7; r1 M-4) an heir
whose Executor left the role: no pill, no line (rec.). OP-9 (S1, S7; r1 M-5) Guided's
disabled-letter reasons: one line per letter, first seat (rec.). OP-10 (S1; r2 M-3) a step 1
change that clears nothing while a step 2 notice shows: no replacement (rec.). OP-11 (S8;
r1 M-3) "Other Refugium cards" while waiting: last on step 3 (rec.). OP-12 (S8) the Path
line's two faces: "Path:" plain, the path a Mono block (rec.). OP-13 (S7) glance column
widths: equal quarters (rec.). OP-14 (S7) pills wrapping at narrow widths: wrap (rec.).
OP-15 (S4) "What mr printed" on Balance/Receive/Send: 19 px everywhere (rec.). OP-16 (S1,
S7) pressing a chosen seed pill: nothing (rec.). OP-17 (S4) step 5's "<token>: <name>"
block's face: Plex Sans (rec.).

As with PR 1 (D24-E32), the build can start only after these are ruled; S2, S3 and S5 need
none of them, S1 needs OP-8, OP-9, OP-10, OP-16.
