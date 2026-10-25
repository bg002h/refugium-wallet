# D24-E35 + E31 plan: author record

Author: Opus, high effort, 2026-10-25. Brief `coordinator/briefs/d24-e35-e31-plan.md`. Worktree
`/scratch/code/shibboleth/rw-plan-d24-e35-e31`, branch `plan/d24-e35-e31` off main a9ee567. Plan
commit bbdc4d1.

## What the plan commit holds

- `design/PLAN_d24_e35_e31.md`: the slim plan. Steps S0 (mr-codec to #108's merge commit
  eddde265), S1 (warning lines and the tip note, the model), S2 (places 1, 3, 5 and Minted's note
  on screen), S3 (the `CreateHandle::set_api` seam; places 2 and 4), S4 (D24-E31: `modifiers.rs`,
  the one filter, every w38 row, REQUIRED (a) to (c), the CI and flake change), S5 (close). 31 RED
  rows (22 new, 5 rewritten, 4 taken from 3f9f9a6), each new one with its Catches cell; the build-impact
  closure table (d24-e35 items 1 to 8, walk2-pr4 items 1 to 6); PROVISIONAL P-25 to P-28 with
  their switches; readings R-1 to R-7; existing tests (14 greps); the spec-check flips table;
  the "Measured" stop table.
- `design/PLAN_d24_e35_e31-coverage.tsv`: 120 map lines covering 121 sentences in 15 spec regions
  (UI header errata D24-E35 and D24-E31, §4.1.1, §5.5, §8.3; framework G-1, G-4, §3).
- `scripts/plan-d24-e35-e31-check.py`, `scripts/plan-gate-d24-e35-e31.sh`,
  `scripts/plan-d24-e35-e31-measure.rs` (the measurement, copied into `crates/mr-gui/tests/` for
  one gate run, then removed).
- FOLLOWUPS `slint-modifier-release-upstream`: Status filed, slint-ui/slint #14429 (2026-10-25,
  master 8e5a10b5 re-checked), with `scripts/spec-d24-e31-check.py`'s pin of that entry changed
  from "open" to the filed line (it would otherwise go red).
- `ci/run-decision.sh` `CODE_DOCS` and `.github/workflows/ci.yml`'s two path filters list the
  plan and its map (the checker reads them). **A CI file change**; the PR says so.

## REQUIRED LINES against the spec

- (a) M-2 (wired rows name the screen, first assert >= 3 stops): no spec text affected (combined
  r2 checked that item 6 leaves room). Start has exactly 3 stops (measured).
- (b) the headless all-screens row and Start/Mint page real-window rows per renderer: no spec text
  affected, except two points it leaves open (OP-2 below; R-3 names the screen list: the build
  adds `Route::ALL`, kept equal to `ui/bridge.slint`'s `Route` enum by a row, since the app has
  no list today).
- (c) the five-key Tab form: contradicts D24-E31 item 6's four-key list for the Start rows (OP-1).

## Open points (named, not decided; the build waits for both)

- OP-1: D24-E31 item 6's Start rows ("four keys: Tab, Tab, shift+Tab, Tab", `s3 == s1`, `s4 ==
  s2`) against REQUIRED (c)'s form. (A) item 6 as written, the form elsewhere; (B) a spec erratum
  giving the Start rows the form. Recommended (B). Rows written in (B).
- OP-2: REQUIRED (b) "asserts >= 2 focus stops each" against OpenFromPlates and ReportCompromise,
  which have one stop ("Back to start", measured). (A) one-stop routes asserted and reported, not
  Tab-tested; (B) as written, both fail; (C) skip the stand-in routes. Recommended (A). Row
  written in (A).

## Gate (full run, bbdc4d1's tree)

`FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/plan-gate-d24-e35-e31.sh`: **29 passed, 0 failed**.
Checker 34 passed; spec-d24-e35-check 133 ok; spec-d24-e31-check 119 ok; code-docs-check ok;
run-decision tests 77 passed; `gh pr view 108 … --json mergeCommit` gives eddde265…, merge-base
--is-ancestor exit 0; 15 red proofs each exit 1 with their named failure (unmapped sentence, quote
not in spec, unnamed mutant, moved row value, short filter, unclosed impact item, missing P row,
reworded REQUIRED line, wrong grep count, stale flip text, OP without recommendation, moved mr
text, unfiled upstream entry, missing glyph, measure count moved) plus nextest refusing a broken
expression; every step's filter parses in `cargo nextest list` and matches its rows in the tree
today (0, 2, 3, 0, 0); the measurement matches "Measured" on all 18 screens.

## Not covered (the gate's last line)

Whether a row's Expected is what the spec means beyond the quoted texts, the modelled rules and
the measured stops; layout values and Slint behaviour on screen; whether a screen row can fail
(the build mutants at each GREEN show it); the real-window rows under Xvfb and the CI xvfb step
(no xdotool in this gate); the full suite, Windows and regtest jobs (no product code in this PR);
whether OP-1 and OP-2 are ruled as recommended; FOLLOWUPS wording beyond the checked lines.

## Notes for the reviewer

- mr's first tip warning is quoted with eddde265's " days"; the checker re-runs mr 922027fe and
  reads eddde265's `tip.rs` from the mnemonic-refugium checkout beside this repo.
- The `--same-seed` Minted card at height 100 prints `W1`, `W2`, the set-end line, then two
  same-seed warnings: the case that separates "note under the last tip warning" from "note under
  the last line" (rows `create_tip_note_under_last_tip_warning`,
  `create_remint_refused_warnings_on_screen`).
- Under X11 the Shift release arrives, so the wired rows' Tab stops pass without the filter;
  `resync_record()` (SHIFT then empty) is what fails a missing filter there. The Tab stops catch
  a late report (Shift reported up before Tab).
- Known CI flakes noted in the plan, not planned around: `regtest_scanning_ends_run`; Windows'
  "bash startup failure" installing nextest.
