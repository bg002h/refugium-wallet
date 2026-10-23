# walk-2 PR 3 plan: author record

Author: Opus 5.5, high effort, under Brian's autonomy grant (2026-10-21). Brief
`coordinator/briefs/walk2-pr3-plan.md`; template `coordinator/briefs/author-brief-template.md`.
Worktree `/scratch/code/shibboleth/rw-plan-walk2-pr3`, branch `plan/walk2-pr3`, off origin/main
787c938 (PR 54, the PR 3 spec). Plan commit e05d2bd (`plan: walk-2 PR 3 slim plan`).

## What was written

- `design/PLAN_walk2_pr3.md`: the slim plan for D24-E20, D24-E25's summary, D24-E26 to D24-E29
  (W-6, W-21, W-24, W-25, W-26, W-29, W-30, W-31's "Show details" part, W-39, W-40, W-41).
  Ten steps: S1 to S5 the refugium-view model (legend contexts, step 1's details and the
  disclosures' states; step 3's panel and "Path: see Show details"; "What Mint makes" and the
  refusal lead; the Minted section and the save; step 5's kit cards), S6 to S9 the mr-gui
  screens (steps 1 and 3; step 4 before Mint; the Minted section and "This Mint was refused";
  step 5 and the bar's Save), S10 close. 56 distinct RED rows in 64 table rows (21 rewrite
  tests of the tree), each with Pins, Expected and Catches; Build mutants for S6 to S9.
- Build impact closure: each of the 12 `walk2-pr3-build-impact` items maps to the GREEN commit
  that closes it (S6: 2, 3; S7: 4; S8: 5, 6, 7, 9, 10, 11; S9: 1, 8, 12).
- PROVISIONAL items P-7b, P-14 to P-17, P-18d, P-20, P-22 to P-24: built as written, each with
  its switch.
- `design/PLAN_walk2_pr3-coverage.tsv`: 166 lines covering all 168 sentences of 22 spec regions
  (§4.1.1, §5.2, §8, §8.3 and the framework addendum's selectable-text row).
- `design/PLAN_walk2_pr3-witnesses.tsv`: 62 lines; every Catches item not modelled and every
  Build mutant is anchored in its row's Expected.
- `scripts/plan-walk2-pr3-check.py` (stdlib only) and `scripts/plan-gate-walk2-pr3.sh`.
- `ci/run-decision.sh` CODE_DOCS and `.github/workflows/ci.yml` path filters list the plan's
  three files (the checker reads them), as PR 2's plan did. This is a CI-file change; the PR
  description says so (RULES "CI files in a PR").

## The brief's lessons, as built

- **Tests outside the contradicts list** (3 of PR 2's 4 STOPs): "Existing tests it contradicts"
  holds 36 greps (re-run by the checker against the tree, hit counts per file) over every text,
  heading, element id, bridge property, label and control PR 3 changes, moves or hides
  ("Export each seat's key at this path", `create-paths`, `MINTED_TEXT`, the amber seat lines,
  `kit-notes.txt`, "Kits", "Closing checklist", the "<token>: <name>" lines, mr's card
  description, "What mr printed", "Copy all", "Save as text file…", "Print…", "Card digest",
  the lead ids, the legend texts, the tour's visits, `assert_eq!(bar.primary, None)`, …), each
  hit's file with its rule (rewritten in a named RED commit, or unchanged with its reason). The
  `LOOKS_S5B` table and the tour helper are listed. The builder rule: a test it must change that
  the plan does not list is a STOP.
- **Every GREEN keeps the suite green.** Model changes that screens show are held back until
  the screen step that rewrites their tests: `PATH_HEADING` and the Default legend on step 3
  until S6; `MintedView.amber` and `MINTED_TEXT` until S8; `Step5`'s old fields and the two
  headings until S9; the bar's step 5 Save in S9. `create_print_button` moves to S4, where the
  dialog's name changes.
- **Slint max-width**: the kit tiles' `FlexboxLayout`, the kit grid and the summary's table are
  wrapped in plain `Rectangle`s (Names; Implementer protocol).
- **Glyph coverage**: part "fonts" checks 63 new texts in the face their role uses, and mr's
  Minted, kit and path-call text in Plex Mono after `for_mono` (warnings in Plex Sans). It
  found that "◈" (the card tile's mark, Cinzel 700) is in no shipped face: OP-2.

## Readings (cited; not choices)

R-1 adopts `walk2-pr3-spec-r1-deferred-minors` M-4 (a kit's notes keep their state by the kit's
token). R-2 to R-7 read the spec's own words: disclosures are not STOP 8's inputs (R-2); D24-E33
(19)'s `for_mono` covers the new Plex Mono texts (R-3); the lead reads the current setup (R-4);
step 4's three disclosures (R-5); the placeholder words are those listed (R-6); the bar's Save is
step 4's (R-7). No ruling was given in the brief, so no spec text is affected.

## Open points (STOP; decided by none)

OP-1 the step 1 heir-1 sentence's shown characters (r2 N-1; no suggested reading); OP-2 "◈" in
no shipped font; OP-3 a sealed kit's seed tiles beside the bag; OP-4 a kit card's accessible role
and how its description joins; OP-5 the look of the summary's other cells; OP-6 the heir line for
`HeirCard::Executor(None)`; OP-7 a to-do seat line naming a seat the setup lacks; OP-8 the
"SEALED" tag's face; OP-9 "shown from its top" on a narrow window. Deferred minors not adopted
(built as written, no STOP): r1 M-1, M-2, M-3, M-5, the r1 ungraded concern; r2 M-1 to M-4.

## Gate output (on the committed plan, e05d2bd's tree)

`FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/plan-gate-walk2-pr3.sh`: exit 0, 31 passed, 0
failed. The checker: 101 passed, 0 failed (42 mutant lines, 36 existing-test greps, and):

```
PASS coverage: every one of 168 sentences in 22 regions has a map line
PASS impact: items 1 to 12 each close in their step's GREEN commit
PASS names: 56 distinct RED rows (64 table rows); 21 rewrite tests of the tree, the rest are new
PASS screen mutants: every RED row of the 4 steps with Build mutants is named by one
PASS witnesses: 62 map lines anchored in their rows; all 67 Catches items and every Build mutant witnessed
PASS quotes: 41 texts occur verbatim in the spec and in the plan
PASS open points: OP-1 to OP-9 each with their steps (citing them) and rows; every cited OP defined; every deferred minor of spec r1 and r2 placed
PASS fonts: 63 new texts in their faces; OP-2's '◈' in no shipped face; mr's texts in Plex Mono (after for_mono) and its warnings in Plex Sans
PASS facts: … mr 922027fe's path call panel, the five rows' failure lines, the example's 12 placeholder lines and kit cards, the executor run's kit cards and the classic run's one warning are the rows'
PASS spec-walk2-pr3-check.py --followups: 139 ok, none FAIL
PASS ci/code-docs-check.sh: code-docs check: ok (208 code files, 345 docs files, 21 listed as code)
PASS ci/run-decision-test.sh: run-decision tests: 75 passed, 0 failed
PASS filter S1 … S9 parse; each matches exactly the step's rewritten rows in the tree (2, 2, 0, 4, 0, 7, 0, 5, 9)
PASS red proof broken-filter: nextest exits non-zero,   error: expected expression
```

Red proofs (each the checker exiting 1 with the named line): sentence-unmapped,
quote-not-in-spec, mutant-unnamed, model-value-moved, filter-short, impact-unclosed,
provisional-missing, op-uncited, op-undefined, minor-unplaced, reading-uncited, quote-dropped,
existing-row-missing, catches-unwitnessed, build-unwitnessed, witness-state-moved, fonts-strict
(`--strict-fonts`: "Cinzel-700.ttf lacks ['◈']"). The whole gate going red: on a plan copy with
one filter test dropped, exit 1 with "FAIL filters: S2's filter names ['step3_path_see_details']
unlike its tables"; without `FOLLOWUPS_FILE`, exit 1 with "FAIL FOLLOWUPS_FILE: set
FOLLOWUPS_FILE to the follow-ups file".

## Not covered (for the review brief)

Whether a row's Expected is what the spec means beyond the quoted texts, the modelled rules and
the mr facts; whether a witness line's state truly shows its mutant's element; layout values
and Slint behaviour (only the build measures them); whether a screen row can fail (the build
mutants at each GREEN show it); the full suite, Windows and xvfb jobs (no product code changes;
CI runs them on the PR); the open points' answers; FOLLOWUPS entries beyond the ids the
deferred-minors check reads. The mr facts need `mr` 922027fe on PATH (else a NOTE, not a pass).
