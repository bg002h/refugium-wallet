r1: 0C/0I/4M/2N

# D24-E35 (warnings above the "Show details" fold): spec review r1

Reviewer: Opus, medium effort, 2026-10-25. Independent, read-only, in the detached
worktree `/scratch/code/shibboleth/rw-spec-warnings-fold-r1` (PR #57, branch
`spec/warnings-above-fold`, head 4f50bfe; fold commit 57deeef, plan-gate headers d895cf8,
author record 4f50bfe), against main 5699e02. Fold author: Opus, high effort. Brief:
`refugium-coordinator/coordinator/briefs/warnings-above-fold-spec-r1.md`.

## The one question

Does D24-E35 carry Brian's rulings correctly and completely, so that Sonnet can build it
with no judgement? The rulings are (1) mr's `warning: ` lines of a refused Mint and of
step 3's path call show above the "Show details" fold, and (2) any step 1 change clears
`shown`. And is there no case where a holder misses a warning, or sees one from a stale
call?

**Answer: yes, at 0 Critical / 0 Important.** I found all five places, and the code on
5699e02 agrees that there are no others. The order, look, block status and the (b) case
table all match the code. The Minors below are a stale-tip edge, a false parenthetical
in build impact item 4, test coverage for places 2 and 4, and mr's flag advice above the
fold.

## Machine checks run

- `python3 scripts/spec-d24-e35-check.py --followups design/FOLLOWUPS.md` on 4f50bfe:
  exit 0, 87 `ok`, 0 other lines (captured once to a file, then grepped). `mr` on PATH is
  `mr 0.1.0-dev (922027fe)`.
- I ran mr myself (`mr create --network signet --height 100 --time 1790985704 …
  owner-heir`). stderr has exactly two `warning: ` lines, and their starts match the
  spec's quotes. Each is a single line: tip.rs L236-269 builds them with no `\n`, so
  splitting the panel cannot leave a continuation line without the prefix.
- Cite: mnemonic-refugium 922027fe `app/common.rs` has `Report::warn` at L712-718, and
  `printed` puts `format!("warning: {w}")` on `Stream::Stderr` at L836-842. `warn_each`
  at L721 feeds the same `warnings` list, so the same stream. Step 5 reads
  `Minted::stdout` only (`create/mod.rs` `step5`, `let out = &m.stdout`).

## Hunt: every place a `warning: ` line hides in a closed disclosure (5699e02)

I grepped the code: `DetailsButton`, `expandable: true` and `MrPanel {` in `crates/mr-gui/ui/**`.

| Disclosure | Holds mr output? | D24-E35 |
|---|---|---|
| step 1 details (`Disclosure::Step1`) | no (Refugium's `TEMPLATE_PRESETS` copy) | listed, none |
| letter table (`LetterTableDisclosure`, create.slint L757) | no (`letter_table()`, fixed text) | not listed (N-1) |
| step 3 (`step3`), `PathLine::Paths` | path call panel | place 1 |
| step 3 (`step3`), `PathLine::Other` | path call panel | place 2 |
| step 4 `result`, code 1 | Mint panel | place 3 |
| step 4 `result`, code 2 / shown as 2 | Mint panel | place 4 |
| step 4 `minted` | Minted panel | item 5 already lifts all but the set-end line (N-2) |
| step 4 `refused` | refused re-Mint panel | place 5 |
| step 5 checklist / other lines / kit notes | Minted stdout only | listed, none |
| Node screen | signet challenge | listed, none |
| Restore `panels`, `interrupted-panel`; Balance/Receive `panel`; Send `panel` | yes | no disclosure around them (restore.slint L281-284, balance.slint L302, send.slint L174) |

`MrPanel` itself holds no inner collapse: `top` holds only `mr: ` lines (`Panel::top`
filters `Mark::Failure`). So no `warning: ` line reaches a failure line, and there is no
duplicate above the fold beyond the one the spec states (shown twice while the
disclosure is open).

## Case table: D24-E35 (a), order (spec quote → slint/model on 5699e02)

| Place | Spec order | Code anchor | Decided? |
|---|---|---|---|
| 1 step 3 Paths | seat blocks, warning lines, button ("directly above its button") | `Step3`: seats, `MrWorking`?, button | yes (lines go after `MrWorking` too, since they are "directly above") |
| 2 step 3 Other | heading, failure lines or usage text, warning lines, button | `path-state == 2` block, then button | yes |
| 3 step 4 code 1 | lead, failure lines, reason, warning lines, button | `has-shown` block | yes |
| 4 step 4 code 2 | usage text, warning lines, button | `has-shown`; `continue_reason` is None for code 2 | yes |
| 5 refused | heading, lead, failure lines/usage text, reason, warning lines, button | `has-refused` block | yes (by the general "after the result's other parts" rule) |
| Waiting (`path` kept, node not Synced) | nothing shown | `PathLine::Waiting` | yes |
| panel with only the set-end line | none | `minted::is_set_end` | yes (P-27) |

## Case table: D24-E35 (b)

| Input | Spec | Code (5699e02) |
|---|---|---|
| preset changed | clears `shown` | `choose_preset` → `step1_changed` → `shown = None` |
| slot table changed | clears | `choose_slot_table` → `step1_changed` |
| Advanced→Guided changing preset or slot | clears | `set_level` → `step1_changed` when `step1` |
| Advanced→Guided changing neither (consents drop) | keeps (not a step 1 change) | `set_level`, no `step1_changed` |
| Guided→Advanced | keeps | no change |
| step 2 / step 3 change | keeps | `changed()` clears `minted`, `refused`, not `shown` |
| next Mint: code 0 / code 1-2 / job reply | replaced | `take_result` / `finish_mint` |
| Mint whose inputs changed while it ran | n/a (only a step 1 change can, and it already cleared it) | early return |

The seat names in a lead come from the preset only (`seat_name_of`), so a step 2 rename
cannot leave a lead that names the wrong seats. Keeping the result on step 2 or 3 is
therefore sound.

## Create-input table, run what you print, advice lens

- The erratum prints no command for the holder. The `mr create …` runs in the check
  script are author-side and executed (above). No create-input table applies.
- The build-impact rows are named with fixtures (`connected(100)`, `refused_remint()`).
  `connected(blocks)` exists (`create_round.rs` L120), as does `refused_remint()`
  (`round_screens.rs` L6476). mr-gui's start-up `ScriptedCore::synced(now())` and `tip()`
  are at 324,700, so the height-100 screen rows need a new tip fixture. That is plan
  work, and it is buildable.
- Advice lens: the spec adds no new advice text. The lifted lines are mr's, and one of
  them carries advice (M-4).

## Findings

### Critical
None.

### Important
None.

### Minor
- **M-1 [fold]** Step 3's warning lines can come from a stale tip. `path` is kept until a
  step 1 or 2 change (`path_call_due` requires `path.is_none()`), and the session tip
  moves on each Mint and Connect. So the lines can show tip warnings that are no longer
  true. This needs two conditions: (1) a Synced signet node whose tip disagrees with
  mr's anchor by more than 180 days (unreachable through checks 5-7 on a real node;
  fixtures only), and (2) a later tip change with steps 1 and 2 unchanged. It also weakens
  the premise of `ui-spec-d24-r2-node-restore-deferred-minors` M-4 ("that line does not
  depend on the tip"), which I re-grade as still Minor. Optional text: "the path call's
  warning lines are those of the call as made, at the tip its panel's `tip =` line names".
- **M-2 [fold]** Build impact item 4's "(none fails at 5699e02's fixtures, whose tips are
  324,700 …)" is false for refugium-view. `tests/create_round.rs` has 59 `connected(100)`
  uses, and their path calls print both tip warnings (`step3_path_line_panel`'s own
  comment says so). I found no existing assertion that would break (the `PathLine`
  equality at L2694 is `Waiting`; the `mint_shown().lead()` checks are unaffected), so it
  fails closed. Fix: say "mr-gui's fixtures are at 324,700; refugium-view's
  `connected(100)` path calls print the two tip warnings, and no existing assertion reads
  them".
- **M-3 [fold]** No named row pins place 2 (step 3 `PathLine::Other`) or place 4 (code 2
  at step 4) on screen. Item 1's "a constructed code 1 panel" does not say whether it
  holds mr's path line (Paths or Other). A build that omits or misplaces place 2's lines
  passes every named row. The plan's coverage gate should catch this. Fix in the plan: one
  mr-gui row per place.
- **M-4 [fold]** Advice lens. mr's second tip warning says "check `--height` and `--time`
  … or `--accept-tip`". Create does not expose these flags, and §4.1.1's legend list has
  none of them. Above the fold, no legend stands beside the line. This is the same as
  Minted item 5 today. Conditions: the same as M-1 (1). The tool fails closed: no card is
  made from a wrong tip.

### Nit
- **N-1 [fold]** The "No other disclosure holds one" list in D24-E35 (a) omits the letter
  table's disclosure (`LetterTableDisclosure`: Refugium's fixed `letter_table()`, no call).
- **N-2 [fold]** "The Minted section already shows its lines (item 5) and is unchanged":
  this is true except for the set-end line, which stays inside Minted's closed "Show
  details" (P-15, P-27). Say "its lines but the set-end line".

## Deferred minors in touched text

`walk2-pr3-build-deferred-minors` M-7 is closed by (b), correctly. The design-concern
line of `whole-diff-walk2-pr3-deferred-minors` is marked ruled. No open `deferred-minor`
whose text this fold changed grades C or I.

## Design concern (ungraded)
- mr's first tip warning ends "…, more than 180" with no unit (mr-codec 922027fe tip.rs
  L236-238). This is mr's text. Refugium shows it verbatim and it is now above the fold.
