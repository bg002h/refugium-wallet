# D24-E35 (warnings above the "Show details" fold): spec author record

Author: Opus, high effort, 2026-10-25. Branch `spec/warnings-above-fold` from main 5699e02,
worktree `/scratch/code/shibboleth/rw-spec-warnings-fold`.

Commits:
- 57deeef `spec: D24-E35 warnings above the details fold` (spec, FOLLOWUPS,
  `scripts/spec-d24-e35-check.py`)
- d895cf8 `scripts: plan-gate headers say they are plan-time`
- this record, committed alone.

## What changed

**D24-E35 (a), Brian 2026-10-25.** On Create, each `warning: ` line of a result whose
panel is inside a "Show details" also shows outside it, directly above the button.
On 5699e02, five places showed such lines only inside a closed disclosure (found by
grepping `DetailsButton`/`MrPanel` in `ui/round/*.slint` and the spec):

1. Step 3, mr's path line (`PathLine::Paths`): seat blocks, then "Show details".
2. Step 3, any other result (`PathLine::Other`): heading and failure lines (or usage
   text), then "Show details".
3. Step 4 before Minted, code 1 (`shown`): lead, failure lines, reason line, then
   "Show details" (`Disclosure::Step4Result`).
4. Step 4 before Minted, code 2 (or shown as 2): usage text, then "Show details".
5. Step 4 on Minted, "This Mint was refused" (`refused`): heading, lead, failure
   lines, reason line, then its own "Show details" (`Disclosure::Refused`).

None elsewhere. The Minted section already lifts its warning lines (item 5). Step 1's
details make no call. Step 5's disclosures hold stdout lines, and mr prints every
`warning: ` line on stderr (mr-codec 922027fe `app/common.rs` `Report::warn`
L712-718, `Report::printed` L836-842, cite checked by the script). The Node screen's
disclosure holds the signet challenge. Restore, Balance, Receive and Send have no
disclosure around their panel.

Spec text:
- Header: "D24-E32 to D24-E35".
- The erratum block, after PR 3's build impact: (a), (b) and Build impact 1 to 4.
- §4.1.1: one sentence in "Show details", plus a new paragraph "Warnings above the
  fold", which defines "the warning lines". These are the panel's `warning: ` lines in
  panel order, except the set-end line. Each is mr's whole line verbatim, prefix kept,
  and its own selectable block, spoken as its text. Look: an amber notice at
  `body-min` (Plex Sans 14 px, 400, `amber`, warning icon), as Minted's item 5 lines and
  the failure lines are drawn. The lines stay in the panel too.
- §8.3 "The path for each seat": places 1 and 2, with the run example at height 100.
- §8.3 code 1: place 3, plus the height-100 example on row 1's refusal.
- Code 2: place 4.
- "This Mint was refused": place 5.

Order, in every place: after the result's other parts, directly above the button.

**D24-E35 (b), Brian 2026-10-23 (plan r1 M-4).** This is a new §8.3 bullet. A step 1
change clears a code 1 or code 2 result shown before Minted. A step 1 change is a
preset or slot table change, including Advanced to Guided changing either, as
`set_level` / `choose_preset` / `choose_slot_table` call `step1_changed`, read on
5699e02. Steps 2 and 3 keep the result, because `changed()` does not touch `shown`. The
next Mint replaces it, with its result or its job text (`finish_mint`). This was built
in PR 3 (S3, row `create_step1_change_clears_shown`), so it has no build item.
FOLLOWUPS M-7 is closed.

**Ruling 3.** I added one header line to each of `scripts/plan-gate-walk2-pr{1,2,3}.sh`,
with the plan merge commits 586d934, df9e05e and 3f14286 (`git log --merges`). There is
one deviation, below.

**FOLLOWUPS:**
- New entry `d24-e35-build-impact`, items 1 to 4, owed-to-build.
- `walk2-fix-provisional`: P-25 to P-27 added, owed-to-brian, and its Source line notes
  them.
- `walk2-pr3-build-deferred-minors` M-7: closed by D24-E35 (b).
- `whole-diff-walk2-pr3-deferred-minors`: the design concern is marked ruled.

## PROVISIONAL owed-to-brian (3)

- **P-25: where the lines go.** Directly above each disclosure's button, after the
  result's other parts: under the last seat block, under the failure lines or usage
  text, or under the reason line. The alternative is first in each result.
- **P-26: what the lines say and how they look.** mr's whole line verbatim, with
  `warning: ` kept. Why: the icon has `accessible-role: none`, so the prefix is what a
  screen reader hears; the failure lines also keep `mr: `. Each line is its own amber
  `body-min` Plex Sans block, Minted's item 5 look. It is not Plex Mono, because §5.2's
  verbatim row lists its texts and a notice is a notice. The alternatives are to drop
  the prefix, or to use Plex Mono.
- **P-27: the set-end line stays in the panel only**, as on Minted. No refusal or path
  call run printed it, so this rule decides a case nobody has seen. The alternative is
  to show every `warning: ` line, which is the ruling's letter.

## Rulings against the spec

- (a): the ruling contradicts spec text, because §4.1.1 and §8.3 put these lines only
  in the panel. Erratum D24-E35 (a) is written.
- (b): no spec text said it; it is recorded as D24-E35 (b).
- Ruling 3 (scripts): no spec text affected.

## Deviation (not a STOP; proceeded)

Ruling 3's text "it fails by design once this PR's build lands" reads **"it fails on
purpose once …"**. The policy job's `ci/code-docs-check.sh` (rule 2) fails any `.sh` file
that holds the word `design`: the verbatim line gave 3 FAILs, one per script, and the
reworded line gives `ok`. Brian may prefer another word.

## Machine checks (run on the final tree)

- `python3 scripts/spec-d24-e35-check.py --followups design/FOLLOWUPS.md`: **87 ok, 0
  FAIL, exit 0.** What it checks against mr (on PATH, `mr 0.1.0-dev (922027fe)`):
  - The path call, row 1's refusal and row 4's refusal, with slot tables `none` and
    `classic`. At height 100, each prints exactly the two tip warnings the spec quotes;
    at 324,700, none. None of them prints the set-end line.
  - Minted at height 100 prints the two tip warnings and then one set-end line on
    stderr, and no stdout line begins `warning: `.

  The script also checks the cite, the tree facts (`Icon` role, `SelectableNotice`
  defaults, and that the named tests and fakes exist while the new rows do not), every
  spec sentence, and the FOLLOWUPS lines.
- RED: the same script on 5699e02's spec and FOLLOWUPS gives **33 FAIL, exit 1**. One
  spec mutant ("stand between" changed to "stand after" in place 2) gives
  `FAIL spec text, place 2`, exit 1.
- `python3 scripts/spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md`: 139 ok,
  exit 0. Its quoted sentences still hold.
- `cargo nextest run --locked -p refugium-view --no-fail-fast`: 382 passed. This
  covers `wizard_texts` and `create_round`'s `spec_folded` checks, which read the spec.
- `bash ci/code-docs-check.sh`: ok (213 code files). `bash ci/run-decision-test.sh`:
  75 passed.
- `bash -n` on the three plan-gate scripts: ok, ok, ok. `python3 -m py_compile` on the
  new script: ok.
- Plan gates, `GATE_PARTS=static`. They already fail on 5699e02, by design (ruling 3).
  - PR 1: no new FAIL.
  - PR 2: 2 new coverage FAILs, for the two new step 3 sentences.
  - PR 3: 3 new coverage FAILs and 5 new impact FAILs. The new build-impact numbering
    (1 to 4) is read as a continuation of PR 3's list.

  These are plan-time maps of earlier PRs. No plan maps D24-E35 yet; its plan will.

## TRACE / quote allowlist

This repo has no TRACE file and no quote allowlist. Its quote checks are the plan
gates' coverage maps, which are plan-time (above). No spec text that a CI-run test
quotes was changed (refugium-view's 382 pass), so nothing is stranded.

## Not covered

- Layout, focus order and rendering: no code changes in this PR. The build's rows
  (build impact 1 to 3) check these.
- The English of the texts.
- Whether a refusal after mr's slot guard could print the set-end line. P-27 decides
  that case; it was not seen in any run.

## STOPs

None.
