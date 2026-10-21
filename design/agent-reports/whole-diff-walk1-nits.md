wd-walk1-nits: 0C/2I/3M/1N

# Whole-diff adversarial review: PR #41 "GUI: signet walk 1 nits (N-1..N-8)"

Reviewer: Opus, medium effort, independent. Diff 75ded546..58cc849 (code head f3e8d60). Read-only
in the worktree; every build and mutation ran in scratch copies made with `git archive`.

## What was run

- GREEN (f3e8d60): the round_screens, jobs, restore_check and create_round binaries gave 119 of 119 passed.
- RED (92590f9, tests only on main's code, in a target dir of its own): 15 failed. They are the 6 new
  rows, plus walk1_i1_save/watch_by_tab_from_copy_all, fold_i1_status_bar_not_reachable_text_and_retry,
  walk1_m2_wallet_file_wait_line, one_core_job_at_a_time, create_step4_mint_disabled,
  create_consent_tick_is_a_mint, check_export_after_verify_only and check_s5_2_not_every_seat_tied.
  fold_i1_status_bar_every_retry_state_text_and_retry passed, as the report says. The RED reasons quoted
  in the build report reproduce (for example "0 step headings in view", "the text 2 times on the page",
  "150 px wide … not 648", "status bar at (0, 599) 1176x52 is outside").
  Caution for future reviewers: a RED copy that shares a target dir with GREEN is silently stale. Cargo
  reused the GREEN refugium-node and refugium-view builds, because archive mtimes are older, and N-7 then
  "passed" at RED. Use a separate CARGO_TARGET_DIR, or touch the files.
- Mutations (applied together on a copy; the whole mr-gui suite, 147 tests):
  - A: Restore's `changed step` removed. Killed by walk1_n1 ("Check" heading at y 150, top 86).
  - C: `StartFlowHeader.compact` always false. Killed by walk1_n8 ("Back to start" at x 322..366).
  - D: seed letters' `per-row` fixed at 100. Killed by walk1_n8 (Checkbox "O" past 1176, "F" past 360).
  - B: `set_refresh_reason_shown(false)` and `set_recv_refresh_reason_shown(false)`. SURVIVED: see I-2.
- Probes (scratch tests):
  - Every tour screen at widths 360, 479, 480, 959 and 960, height 560: status bar in the window and
    unclipped, no page overlaps (page_overlaps), every control inside the width. All passed.
  - First open of Create and Restore at a narrow width: see I-1.

## Findings

### I-1 (Important): below 960 px, a screen's first step does not open at its top

- **Where:** ui/round/create.slint `CreateScreen` and ui/round/restore.slint `RestoreScreen`.
  `changed step => { page.content-y = root.narrow ? -steps.y : 0px; }` runs only when the step
  changes. A screen is created by `if ShellBridge.route == …` (shell.slint:325, 337) with its step
  already set: Create at 1, and Restore at 2 when Synced (`RestoreBridge.opened()` runs before
  `navigate`). So the first step opens with the stacked rail at the top and the step below it.
  Crossing 960 px while a step is open does not re-scroll either.
- **Measured (probe, window sized before opening; content area 86..487 at 360x560, 86..552 at
  959x625):**

  | Window | Create opens on step 1 | Restore opens on step 2 |
  |---|---|---|
  | 360x560 | no step heading in view, only the rail | "Card" at y 431 |
  | 959x625 | no step heading in view, only the rail | "Card" at y 431 |
  | 720x1080 | "Setup" at y 598 | "Card" at y 431 |
  | 1512x700 | "Setup" at y 118 | "Card" at y 118 |

  At 360x560 and at 959x625, Tab to "Card strings" leaves its ring 14 px under the status bar: ring
  (16, 398) h 103, content bottom 487.
- **Failure scenario:** a holder with a half-screen tiled window (any width under 960) opens
  "Create a setup". The page shows only the 9-step rail. The step's content, the preset choice, is
  below the fold until they scroll or Tab through the rail.
- **Why Important:** the build's provisional STOP 1 option A, which Brian is asked to ratify
  (FOLLOWUPS `walk1-nits-provisional`, `walk1-nits-stop-1.md`), says "a step opens with its own first
  line at the page's top". The build does not do that on the commonest entry to both screens.
  Likelihood test: it fails closed and no printed command fails, but it needs only one condition, a
  window narrower than 960 px. So the usual grade applies. walk1_n1 covers step changes only, never a
  first open.
- **Fix:**
  1. Move the scroll into one function. Call it from `changed step`, from `changed narrow`, and once
     after the first layout, for example from `init` (deferred one event-loop pass if `steps.y` is not
     resolved yet).
  2. Extend `walk1_n1_steps_open_at_top`: size the window first, then open Create from the start
     screen and Restore by "Open a setup from its plates" (Synced, step 2), and assert opens_at_top at
     each of N_SIZES. Also add a resize from 1512 to 360 on an open step.

### I-2 (Important): the new "reason stays when it differs" branch of N-2 is untested (mutant survives)

- **Where:** crates/mr-gui/src/balance_round.rs:635 and 655 (`refresh-reason-shown`,
  `recv-refresh-reason-shown`), and ui/round/balance.slint `RefreshRow.show-reason`.
- **Mutant:** both setters forced to `false`, so Refresh's reason line is never shown. The whole
  mr-gui suite passes (145 of 147; the 2 failures are mutants A, C and D only).
- **Failure scenario:** a later change hides the reason whenever it is not equal to the in-place text.
  §12.2 "While another job runs, opening reads nothing and Refresh is disabled with that job's line"
  then fails silently, for example Balance with amounts shown while a Check or a Receive read runs. Refresh
  is greyed with no visible why. The build report states "While a job runs, the reason is the job's
  line … so its line still shows", but no row checks it. walk1_n2 tests only the equal case, and
  Refresh's accessible description does not catch a missing visible line.
- **Fix:** add a case to walk1_n2 (or a sibling row) with a held job while Balance and Receive are
  open: Refresh disabled, its reason equal to the job's line, and that line present once as a page
  Text. Re-run the mutant to confirm it is killed.

### Minor

- M-1: D24-E8's "the last line of the first panel below" is not verify's `verify: passed, but …` line
  when verify writes to stderr. The panel lists stdout, then stderr (refugium-view mr_panel.rs
  `Panel::new`), and verify warns for card warnings and per-shape owner-policy warnings
  (mr-cli verify.rs:602-611). The last line is then a `warning:` line. Inherited from "its last line".
  It fails closed. It needs a card that carries such a warning and an untied seat; the §8.3 card prints
  no stderr (walk tree-44).
- M-2: the spec's D24-E5 still reads "PROVISIONAL: … not yet ruled by Brian"
  (SPEC_ui_refugium_wallet.md:320). This PR flips FOLLOWUPS `walk1-provisional-wordings` to ratified and
  job.rs says "ratified by Brian 2026-10-21".
- M-3: N-2 removes the repeat only on exact equality. In §12.2 item 4 (a run in progress), Refresh's
  reason (the Run's line) still repeats the first in-place line ("<Run's line>" then "Amounts show when
  it ends."). That is allowed by the spec, and is the same triple-text shape the walk flagged.

### Nit

- N-1: in the narrow layout, `content-height: max(body.height, steps.y + self.height)` leaves up to a
  window's height of blank page under a short step. It is by design, for scroll-to-top.

## Mandatory checks: results

1. **Each nit:**
   - N-1: fixed for step changes; first open not covered (I-1).
   - N-2: the reading is checked against §12.2 "disabled with the text above (MD24-5)" and §4.2.1 "in
     place of every amount … with Retry". The single in-place text plus Refresh's description satisfies
     both, and both Retry buttons are kept. The reading is correct; its test gap is I-2.
   - N-3 and N-4: fixed. Overlaps and the field width hold at every probed width.
   - N-5: text only, correct.
   - N-6: correct for typical cards (M-1). The legend line sits outside the panel frame (parts.slint
     MrPanel), so verify's last line is the panel's last line.
   - N-7: correct at every display of the Check and Run lines.
   - N-8: status bar and widths hold at 360, 479, 480, 959, 960, 1176x625 and 1512x1230.
2. **Layout:** no clipped bar, no overlaps, no control past the width at the edges. The I-1 reach rows
   pass at 360x560. Focus scroll-into-view has a 14 px miss on Restore's first field at first open
   (I-1).
   - The ActionNotice base change (HorizontalLayout to Rectangle): every use sits in a vertical
     layout, so its width comes from the parent. Safe.
   - The main-branch fix (Create step 4 Minted could not reach Continue): the PanelLines and
     ActionNotice height changes are sound. The builder's mutants kill both via walk1_n1 at 1000x700
     and 360x560.
3. **RED/GREEN:** honest. Clean RED: 15 failed for the stated reasons. 3 of 4 mutants were killed; B
   survived (I-2).
4. **Advice lens:**
   - E8: followable, except in the stderr case (M-1).
   - E9: the three lines read correctly beside Mint, on Restore and on the Node screen.
     RUN_WAITS_LINE's "open Restore, step 6, and press 'Create the wallet' or 'Back'" names real
     controls.
   - N-6's string equals the spec table's text exactly.
5. **FOLLOWUPS:**
   - `walk1-provisional-wordings` and `walk1-provisional-stops` are flipped to ratified with a source
     quote.
   - `walk1-accesskit-patch-drop` is filed, with owner "the GUI build lane, in the PR that upgrades
     Slint" and an owning phase.
   - The spec's D24-E5 mark is stale (M-2).
