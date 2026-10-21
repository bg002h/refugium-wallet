# walk1 nits build report: N-1 to N-8

Implementer: Opus, one implementer, unattended. Branch `fix/walk1-nits` off
`main` 75ded54 (PR #40 merge), worktree `/scratch/code/shibboleth/rw-fix-walk1-nits`,
target `/scratch/code/shibboleth/rw-fix-walk1-nits-target`, logs
`/scratch/code/shibboleth/rw-walk1-nits-logs/`. Draft PR #41.

Commits:
- 883cd03: errata D24-E7 to D24-E9, FOLLOWUPS, STOP 1.
- 92590f9: RED.
- 6ee6535: GREEN.
- f3e8d60: one more width for row N-1, from the mutation pass.
- This report, in a commit of its own.

No golden changed, so there is no re-bless commit.

Errata numbering: PR #39 (`fix/rescan-offer`) now holds D24-E6. When this
work started, PR #39 and main each had their own D24-E5. So this PR's errata
are D24-E7, D24-E8 and D24-E9. Erratum D24-E7 says that D24-E6 belongs to
PR #39. Expect append conflicts with #39 in the errata paragraph and its
"D24-E1 to D24-E9" line, and at the end of FOLLOWUPS.

## Per nit

### N-1: a step opens scrolled to the last step's position

- **Fix:** `CreateScreen` and `RestoreScreen` have `changed step`. It sets
  the page's `content-y` to 0 on a wide window. On a narrow window, where
  the rail sits inside the page (N-8), it sets `-steps.y`, so the step's
  own first line is at the top. On a narrow window the page's content height
  is at least `steps.y` plus the page's height, so a short step can still
  scroll to the top.
- **Row:** `walk1_n1_steps_open_at_top`, at 1512x700, 1000x700 and 360x560.
  - Create: Tab to Continue on step 4 Minted, then Space, opens "Plate plan".
    The rail (`open-step`) from a scrolled step 4 opens "People and roles".
  - Restore: the rail from scrolled step 5 Checked opens "Plates". Tab to
    step 4's Continue, then Space, opens "Check".
  - Each heading must be in view, within 40 px of the page's top.
- **Test note:** the testing backend runs `changed` handlers only on events
  or mock time, so the row calls `mock_elapsed_time(0)`. The real event loop
  runs them on every pass.
- **RED reason:** "Continue to step 5: 0 step headings in view (none: the
  page is scrolled past it)". At 360x560 the RED is the N-8 failure.

### N-2: Node not reachable's text three times on Balance and Receive

- **Decision, from the spec.** §4.2.1 requires the text in place of every
  amount and address, and on the status bar (ruling B), each with "Retry".
  §12.2 says Refresh is "disabled with the text above (MD24-5)". "The text
  above" is that same in-place text, and it is shown just under Refresh. So
  the spec names one text, not a separate reason line.
- **Fix:** the separate reason line is dropped only when Refresh's reason
  equals the in-place text. That is `RefreshRow.show-reason`, set from Rust
  (`refresh-reason-shown` and `recv-refresh-reason-shown` in
  `balance_round.rs`).
- **What stays:**
  - Refresh keeps the text as its reason (its accessible description).
  - Both Retry buttons stay, one on the page and one on the status bar. §4.2.1
    requires each.
  - "Connect to your node" stays (STOP 1 (a), ratified).
  - While a job runs, the reason is the job's line, which differs from the
    in-place text, so its line still shows.
- **Row:** `walk1_n2_not_reachable_text_once_on_the_page`. On Balance and
  Receive, the page shows the text once. The status bar shows it once.
  Refresh's description is the text. There is one Retry on the page and one
  on the bar.
- **RED reason:** "Balance: the text 2 times on the page", and the same for
  Receive.

### N-3: Receive in U1, the text overlaps Retry and "Connect to your node"

- **Cause:** Receive placed `TextLines` straight in the page's layout. There
  its wrapped lines were measured as one line. Measured at 600 px: a text at
  y 288 with h 59, and Retry at y 326. Balance, where `TextLines` sits under
  `if`, laid out correctly.
- **Fix:** `if BalanceBridge.recv-lines.length > 0: TextLines`.
- **Row:** `walk1_n3_text_clear_of_buttons`.
  - It uses `page_overlaps`, built like `bar_clipped`: no two page texts or
    controls intersect, unless one is nested in the other.
  - Balance, Receive and Send with the node lost, at 1512 and 600 wide.
  - Every tour screen except the dialogs, at 1512x1230 and 720x1080.
- **RED reason:** "Receive, node lost, at 600x1230: Text … at (32, 288)
  536x59 overlaps Button "Retry" at (32, 326)" and "Connect to your node".

### N-4: the save dialog's path field is about 200 px wide

- **Fix:** `Modal` is 720 px wide (`preferred-width` and `max-width`), with
  16 px padding on each side, so it narrows with the window. This fixes
  Create's and Send's save dialogs. The close question uses the same `Modal`.
- **Row:** `walk1_n4_save_dialog_path_field_fills`. Create's and Send's
  dialogs, at 1512x1230 and 360x560. The field must be at least
  min(720, w - 32) - 72 px wide and must stay inside the window.
- **RED reason:** "the path field is 150 px wide in a 1512x1230 window, not
  648".

### N-5: §6 "This round" mentions a sidebar

- **Fix:** erratum D24-E7, text only, not PROVISIONAL. §6 now says: "This
  round has no sidebar: Balance opens from Restore step 6's 'Continue' at
  Watching, and Receive and Send open from Balance [D24-E7]."
- **Row:** none (spec text).

### N-6: "its last line above" points at a line below

- **Fix:** erratum D24-E8, PROVISIONAL. The spec text and
  `refugium_view::restore::texts::NOT_TIED_TEXT` change together.
- **Rows (changed):** `check_s5_2_not_every_seat_tied` (refugium-view
  restore_check). It is RED on the old text.

### N-7: on Create, "the card" in the Run's line reads as the minted card

- **Fix:** erratum D24-E9, PROVISIONAL. The Check's line, the Run's line and
  the Run's waiting line now say "Restore's card, plates and seat checks"
  (`refugium_node::job`).
  - I changed the Check's line as well as the Run's. It holds the same words
    and is shown in the same places, including beside Mint.
  - The waiting line's D24-E5 wording was ratified. Only its "The card"
    changes.
- **Rows:**
  - New: `walk1_n7_mint_reason_names_restores_card`. During a held run,
    Create step 4's Mint reason and its accessible description must equal the
    new Run line.
  - Changed: `one_core_job_at_a_time`, `create_step4_mint_disabled`,
    `create_consent_tick_is_a_mint`, `check_export_after_verify_only` and
    `walk1_m2_wallet_file_wait_line`, plus `watch_support::RUN_LINE`.
- **RED reason:** the old line, compared with the new one.

### N-8: small windows clip the status bar, and the rail leaves an 80 px page

- **Fix, layout:** the narrow layout is walk1-nits STOP 1, option A,
  PROVISIONAL.
  - Below 960 px (`Theme.narrow-below`), Create's and Restore's rails
    (`CreateRail`, `RestoreRail`) stack above the step inside the page's
    scroll.
  - At 960 px and wider, the rail sits beside the page in its own
    `Flickable`. A rail taller than the window then scrolls instead of
    pushing the status bar off. This was the 1176x625 case.
  - Restore step 1 is the Node screen's form (`NodeForm`, split out of
    `NodeScreen`) inside Restore's page, followed by its Continue.
  - Below 480 px the flow header's brand shows its shield only, so "Back to
    start" fits.
- **Fix, Create step 2:** the seed letters wrap into rows, 60 px per letter.
  The rows sit in a rectangle with its own minimum width. Before this, one
  row of letters made step 2's whole page wider than a 1176 px window.
- **Fix, pages that stopped short** (found on the way, measured): Create
  step 4 Minted could not scroll to "Continue" at 1000 px and at 360 px wide.
  This happens on main too, at 1000 px. The page's summed height came out
  short in two places:
  1. `ActionNotice`, an icon and a wrapping text in a `HorizontalLayout`,
     measured its text at the whole row's width, one line short. It is now
     a rectangle with the text at its own width. Measured at 1000 px: the
     body height went from 10033 to 10124, and "Continue" came into reach.
  2. `PanelLines` took its preferred height from its bands. It is now the
     larger of the text's height and the bands' height. Measured at 360 px:
     the page end went from 20367 to 20462, which equals Continue's bottom
     plus the padding.
- **Rows:**
  - New: `walk1_n8_every_screen_fits_minimum_window`. Every tour screen, at
    360x560 and at 1176x625: the whole status bar is in the window and
    nothing on it is clipped. At the same widths with a tall window, every
    control is inside the window's width.
  - Re-run at 360x560 (STOP 2 of walk1-im): `walk1_i1_save_by_tab_from_copy_all`
    and `walk1_i1_watch_by_tab_from_copy_all`. `WALK1_SIZES` now also holds
    `(MIN_W, MIN_H)`.
  - Status-bar rows at 360x560:
    - `fold_i1_status_bar_not_reachable_text_and_retry` (now 360x560, with
      a new `bar_outside_window` check).
    - `fold_i1_status_bar_every_retry_state_text_and_retry` (the Node and
      start screens, at 1440 and at 360x560). This row passed at RED,
      because those screens already fit.
- **RED reasons:**
  - "Create step 1, Guided at 1176x625: the status bar at (0, 599) 1176x52
    is outside the 1176x625 window".
  - "Create step 1 … at 360x560: no status bar in the window".
  - "Restore step 2 at width 360: TextInput "Card strings" at x 324..502
    leaves the window".
  - "Create step 2 at width 1176: Checkbox "O" at x 1168..1212 leaves the
    window".
  - "Button "Back to start" at x 322..366 leaves the window".
  - The reach rows at 360x560: "no Footer on CreateSetup" and "0 visible
    focus rings".

## Provisional choices (Brian ratifies in one batch; FOLLOWUPS `walk1-nits-provisional`)

1. **D24-E8 (N-6).**
   - Old: "mr checked the card and the plates, but nothing ties every seat's
     key to this wallet: its last line above says which and why. You can
     watch this setup. Before anyone deposits, add the seat checks from your
     kit notes (step 4) and check again."
   - New: "… nothing ties every seat's key to this wallet: the last line of
     the first panel below says which and why. …", with the rest unchanged.
2. **D24-E9 (N-7).** "The card, plates and seat checks" becomes "Restore's
   card, plates and seat checks" in three lines:
   - Check: "mr is checking this setup. Restore's card, plates and seat
     checks can change when it ends."
   - Run: "Bitcoin Core is setting up this setup's wallet. Restore's card,
     plates and seat checks can change when it ends."
   - Run waiting: "… press 'Create the wallet' or 'Back'. Restore's card,
     plates and seat checks can change after that."
3. **STOP 1, option A (N-8, N-1).** The narrow layout as above (stacked rail
   inside the page below 960 px, step opens at its own first line, brand
   shield below 480 px). The alternatives were B, a compact one-row rail,
   and C, a rail folded behind a "Steps" button.

The N-2 reading is decided from the spec, not provisional. If Brian reads
"disabled with the text above" as needing its own line, the switch is
`RefreshRow.show-reason`.

## Ratified (this PR's FOLLOWUPS commit)

- `walk1-provisional-wordings` (D24-E5) is ratified.
- `walk1-provisional-stops` (STOP 1 option A, STOP 2 option B) is ratified.
- The patch's removal is the new open entry `walk1-accesskit-patch-drop`.
  The owner is the GUI build lane, in the PR that upgrades Slint.

## Mutation pass (on the GREEN tree; each mutant applied, its row run, restored)

| Mutant | Row | Result |
|---|---|---|
| no `changed step` reset (Create) | `walk1_n1_steps_open_at_top` | killed (heading scrolled past) |
| reason line always shown | `walk1_n2_…` | killed (text 2 times) |
| Receive's `TextLines` not under `if` | `walk1_n3_…` | killed (overlaps Retry) |
| `Modal` without `preferred-width` | `walk1_n4_…` | killed (150 px field) |
| Create's rail never stacks | `walk1_n8_…` | killed (letters past 360) |
| `PanelLines` preferred from bands only | `walk1_n1_…` | killed (Continue out of view at 360x560) |
| main's `ActionNotice` (`HorizontalLayout`) | `walk1_n1_…` | killed (after adding 1000x700 in f3e8d60) |

Before f3e8d60 the `PanelLines` mutant survived the reach row
`walk1_i1_save_by_tab_from_copy_all`, because Save sits above the region the
mutant cuts off. Row N-1, which Tabs to Continue, kills it.

## Gate

Full gate on 6ee6535 (clean tree; logs
`/scratch/code/shibboleth/rw-walk1-nits-logs/gate/`, script `../gate.sh`).
Every step ran in `nix develop .#`, each once to its own log:

```
fmt exit=0 (2s)
nextest exit=0 (230s)
doc exit=0 (3s)
clippy exit=0 (45s)
clippy-win exit=0 (64s)
deny exit=0 (7s)
codec exit=0 (0s)
codec-self exit=0 (0s)
unwrap exit=0 (102s)
xvfb exit=0 (47s)
regtest31 exit=0 (65s)
regtest26 exit=0 (6s)
regtest-clippy exit=0 (3s)
tree exit=0 (1s)
toml exit=0 (0s)
new-rows exit=0 (91s)
changed-rows exit=0 (7s)
patch-diff exit=0 (0s)
nix-build exit=0 (295s)

nextest:  Summary [  87.523s] 516 tests run: 516 passed (1 slow), 5 skipped
new-rows: Starting 6 tests across 1 binary (20 tests and 48 binaries skipped)
new-rows: Summary [  15.943s] 6 tests run: 6 passed, 20 skipped
changed:  Starting 10 tests across 4 binaries (109 tests and 45 binaries skipped)
changed:  Summary [   5.483s] 10 tests run: 10 passed, 109 skipped
xvfb:     Summary [  15.544s] 5 tests run: 5 passed, 0 skipped
regtest: Core 260000: 2 of 2 rows passed
regtest: Core 310100: 13 of 13 rows passed
nix-build: /nix/store/52wrv3hs1xkg7l3g4vgg73rgskzrkkha-mr-gui-portable-0.1.0-dev
```

- New rows by exact name: 6 matched, 6 passed.
- Changed rows by exact name: 10 matched, 10 passed. Those are 5 in
  round_screens, 1 in jobs, 2 in restore_check and 2 in create_round.
- f3e8d60 changes only `round_screens.rs`. On it I ran fmt 0, clippy 0,
  clippy windows-gnu 0, and round_screens 26 of 26 passed (logs `gate2/`).
- RED check on 92590f9, with the GREEN changes stashed: 15 rows failed for
  the reasons above, and `fold_i1_status_bar_every_retry_state_text_and_retry`
  passed (log `red-final.log`).

## Not done here

- The `windows` and `g13` CI jobs run on PR CI. I did not wait for them, as
  the brief says.
- The stand-in wizard (`ui/wizard/create.slint`) is reached only through the
  test hooks. It already stacks its rail on a narrow window, and I did not
  change it.
- The worktree holds an older stash, `stash@{0}: WIP on (no branch): f51b915`.
  It was there before this work, and I left it alone.

## `git diff --stat 75ded54..f3e8d60`

```
 crates/mr-gui/src/balance_round.rs              |   6 +
 crates/mr-gui/tests/round_screens.rs            | 448 +++++++++++++++++++++++-
 crates/mr-gui/ui/round/balance.slint            |  17 +-
 crates/mr-gui/ui/round/create.slint             | 130 +++++--
 crates/mr-gui/ui/round/node.slint               | 133 +++----
 crates/mr-gui/ui/round/parts.slint              |   8 +-
 crates/mr-gui/ui/round/restore.slint            |  97 +++--
 crates/mr-gui/ui/shell.slint                    |   5 +-
 crates/mr-gui/ui/widgets.slint                  |  23 +-
 crates/refugium-node/src/job.rs                 |  19 +-
 crates/refugium-node/tests/jobs.rs              |   4 +-
 crates/refugium-view/src/restore/texts.rs       |   2 +-
 crates/refugium-view/tests/create_round.rs      |   2 +-
 crates/refugium-view/tests/restore_check.rs     |   4 +-
 crates/refugium-view/tests/watch_support/mod.rs |   2 +-
 design/FOLLOWUPS.md                             |  30 +-
 design/SPEC_ui_refugium_wallet.md               |  40 ++-
 design/agent-reports/walk1-nits-stop-1.md       |  49 +++
 18 files changed, 841 insertions(+), 178 deletions(-)
```
