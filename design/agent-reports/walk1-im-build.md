# walk1 fixes build report: I-1, M-1, M-2, M-3

Implementer: Opus, one implementer, unattended. Branch `fix/walk1-im` off
`main` 926db85 (PR #38 merge), worktree `/scratch/code/shibboleth/rw-fix-walk1-im`,
target `/scratch/code/shibboleth/rw-fix-walk1-im-target`, logs
`/scratch/code/shibboleth/rw-walk1-im-logs/`. Nits are not touched.

Commits: RED 844ae35; STOP reports 4957a40; GREEN 4c9b537; spec erratum and
FOLLOWUPS 06a2492; this report on its own. Draft PR #40.

## I-1: Create step 4 "Save as text file…" unreachable by Tab (Important)

- **Cause** (two parts, both measured):
  1. Each panel line was its own read-only `TextInput` (`SelectableText`), one
     Tab stop per line: 169 selectable stops on Create step 4 Minted for one
     panel, 107 on Restore step 5 Checked for two.
  2. Slint 1.18.1 scrolls a Flickable to a focused item only when the whole
     item fits (`Flickable::choose_min_move` returns no move otherwise), and
     then flush with the edge. A wrapped `printf` line taller than the page
     took the focus off-screen. So at 1512x1230 the focus was lost after 119
     Tabs, Save never reached; Restore lost it after 95. This matches the walk.
     Also seen: an item scrolled flush with the edge had its ring (4 px
     outside it) cut by 3 px at the footer.
- **Fix** (`ui/round/parts.slint`):
  - **`PanelLines`.** A panel's lines are now one read-only `TextInput`. Its
    text is the panel's copy text (the lines joined with `\n`), so the panel
    is one Tab stop. The text can still be selected by mouse and by keyboard,
    across lines. Under it is one band per line (`PanelRow`) that carries the
    amber warning icon. Each band takes its line's wrapped height from an
    unseen copy of the line: a disabled, unnamed `TextInput` with the same
    font and width, so a long unbroken token wraps the same way. It is no Tab
    stop and nothing for a screen reader. A first try with `Text` copies
    failed: a `Text`'s min-width is its longest word, which pushed the panel
    off the page and hid "Copy all".
  - **Send's Review** is one `SelectableText` (new `SendBridge.review-text`,
    set in `balance_round.rs`).
  - **`RoundPage`** is a `Flickable` used by Create, Restore, Send, Balance,
    Receive and the parts harness. When a selectable text takes the focus
    (`PanelFocus`, set from `changed has-focus`), the page keeps it 8 px
    inside the page. When the text is taller than the page, the page shows
    its top. The dashboard's `DashFocus` uses the same pattern.
  - Every screen that uses the part is covered: the Create step 3 path panel,
    the step 4 shown, minted and refused panels (the minted panel holds the
    kit notes), the Restore step 5 panels and interrupted panel, the Send
    panel and Review, and the Receive panel.
- **Rows:**
  - `walk1_i1_save_by_tab_from_copy_all` and
    `walk1_i1_watch_by_tab_from_copy_all` run at 1512x1230 and 720x1080. Each
    Tabs from the window's start to the target, and each Tab's ring must be
    in view. The target must come within 2 Tabs per "Copy all" passed.
  - **Why the bound is 2 per panel:** a panel costs exactly its "Copy all"
    and its one text stop. Nothing else on these screens sits between the
    first "Copy all" and Save or Watch.
  - `walk1_i1_one_stop_per_panel`: on every tour screen, the selectable text
    stops are at most the panels plus one Review.
  - `walk1_i1_panel_text_and_icons`: one read-only input whose value is every
    line; the panel stays inside the window with a long unbroken token; the
    band heights sum to the input's height; the icon is on the warning band.
- **RED reason (844ae35):**
  - Save and Watch: focus lost after 119 (Create) and 95 (Restore) Tabs, not
    reached.
  - One stop per panel: "169 selectable text stops for 1 panel(s)".
  - Panel text: 4 read-only inputs for one panel.
- **Changed existing rows:**
  - `mr_panel_widget_lines` now checks one text and a band per line.
  - `restore_screens_render_model` and `send_screen_builds_and_saves` find
    panel and Review lines with the new `common::shows_line`.
- **Accessibility note:** a screen reader now gets one text node per panel
  holding every line, in place of one node per line. The lines no longer have
  6 px gaps between them.

## M-1: Create step 2, a pick with Space sends focus to the window's start

- **Cause:** `CrRow` carries `roles`, `letters` and `modes` as fresh `ModelRc`s
  on every refresh. `ModelRc` compares by pointer, so `sync` replaced the row,
  each inner repeater saw a new model and drew its controls again, and the
  focused one was destroyed.
- **Fix:** `create_round.rs` `sync_rows` / `keep`. A row that keeps its id
  keeps its three inner models, which are synced row by row in place. The
  controls stay the same elements, so the focus stays on the one pressed.
- **Row:** `walk1_m1_pick_keeps_focus`. It covers a role (Heir), a seed letter
  (B) and an heir card (Open), each pressed with Space. Focus must stay on the
  control (told by label and role, because the row moves when its token
  appears), and the next Tab must reach the row's next stop.
- **RED reason:** after each Space, "0 visible focus rings".

## M-2: a run waiting at the wallet-file screen says "Bitcoin Core is setting up…"

- **Spec model:** §12.1 says "waiting at item 3's screen is part of it" (the
  run is in progress), and row E2 shows "the running job's line". No spec text
  names a line for the waiting state, so new wording was needed: erratum
  D24-E5, PROVISIONAL.
- **State:** unchanged and bound by E2. The fields and every job input stay
  disabled.
- **Text:**
  - Old: "Bitcoin Core is setting up this setup's wallet. The card, plates and
    seat checks can change when it ends."
  - New: "Refugium is waiting for your answer about Bitcoin Core's wallet
    file: open Restore, step 6, and press 'Create the wallet' or 'Back'. The
    card, plates and seat checks can change after that."
  - It names "Restore, step 6" because Create, which shows it beside Mint,
    has a step 6 of its own. This is the same style as the check-again text's
    "(Restore, step 5)".
- **Scope:** every place that shows the running job's line, since this
  changes the jobs table's Run line. That is Restore steps 1 to 4, Check,
  Create's Mint and consent ticks, Refresh, Build and §12.2 item 4.
- **Fix:**
  - `refugium-node` has `job::RUN_WAITS_LINE` and `Node::set_run_waits`.
    `job_line` and the Busy refusal use it while the Run waits.
  - It is cleared when the job ends or is abandoned.
  - `RestoreModel::finish_run` sets it on a pause, and
    `begin_create_the_wallet` clears it.
  - Balance item 4 reads `node.job_line()`.
- **Rows:**
  - `walk1_m2_wallet_file_wait_line` (GUI): steps 2 to 4, Check and the Node
    screen show the new line; "Back" ends the run and the line goes.
  - `run_e02_open_step_during_job_disabled` was updated to D24-E5.
  - `run_e07_create_the_wallet` now asserts the waiting line, then the Run's
    own line once "Create the wallet" goes on.
- **RED reason:** steps 2 to 4, Check and the Node screen all showed the old
  Run line.
- **Spec and FOLLOWUPS:**
  - `design/SPEC_ui_refugium_wallet.md`: D24-E5 is added to the errata
    paragraph, the jobs table row Run and row E2.
  - FOLLOWUPS `walk1-provisional-wordings` (owed-to-brian) holds the old and
    new text.

## M-3: disabled buttons report enabled over AT-SPI

- **Cause** (STOP 1, `walk1-im-stop-1.md`):
  - Slint's side is already right. Every button binds `accessible-enabled`,
    and Slint marks the AccessKit node disabled.
  - The defect is in `accesskit_atspi_common` 0.19.1, which Slint's
    accessibility stack resolves under the pin. Its `state()` gives
    `Enabled | Sensitive` to every disabled node whose role has no read-only
    state (Button, Tab).
  - Upstream fixed it by 0.21.0. No 0.19.x has the fix.
- **Fix (PROVISIONAL, option A):**
  - `third_party/accesskit_atspi_common` is the crates.io 0.19.1 source with
    upstream 0.21.0's `state()` hunk, wired through `[patch.crates-io]` and
    excluded from the workspace members.
  - Provenance: the `.crate` sha256 equals the `Cargo.lock` checksum
    (`023da0e5…d636`), and `src/` differs from the registry copy only by the
    hunk (gate step `patch-diff`).
- **Rows:**
  - `walk1_m3_atspi_disabled_button_state` (`tests/atspi_state.rs`, linux):
    the adapter's AT-SPI states for "Mint", "Print…", "Watch this setup" and
    a "Guided" tab, each disabled and enabled.
  - `walk1_m3_disabled_buttons_accessible_state` (testing backend): Watch
    before and after a Check; Check while a run waits; Mint while a run waits
    and after it ends; Print… and Save on a Minted card.
- **RED reason:** each disabled control reported `Enabled | Sensitive`. The
  testing-backend row passes at RED (reported), as the cause predicts.

## Provisional choices (Brian ratifies in one batch)

1. **D24-E5 wording (M-2).** The old and new text are above, in FOLLOWUPS
   `walk1-provisional-wordings`.
2. **STOP 1 (M-3), option A.** A workspace patch of `accesskit_atspi_common`
   0.19.1 with upstream's hunk. Alternative B: no patch until a Slint upgrade.
   Listed in FOLLOWUPS `walk1-provisional-stops`.
3. **STOP 2 (I-1), option B.** "The spec's minimum window" is read as
   720x1080 (`NARROW`), because the spec names none.
   - At the AppWindow minimum, 360x560, the fixed 280 px rail leaves the page
     80 px.
   - Create's rail also pushes the status bar off the window. This is walk
     N-8.
   - The N-8 fix re-runs both reach rows at 360x560. Listed in FOLLOWUPS
     `walk1-provisional-stops`.

## Mutation pass (on the GREEN tree; each mutant applied, its rows run, restored)

| Mutant | Rows | Result |
|---|---|---|
| `RoundPage`'s reveal returns at once | the two reach rows | killed (Watch at 720x1080: the panel's ring out of view) |
| `sync_rows` back to `sync` | `walk1_m1_pick_keeps_focus` | killed (0 rings after Space) |
| `set_run_waits(true)` removed | `walk1_m2_…`, `run_e02_…` | killed (old line) |
| `set_run_waits(false)` in "Create the wallet" removed | `run_e07_…` | killed ("going on" shows the waiting line) |
| band copies as `Text` | `walk1_i1_one_stop_per_panel` | killed (panel pushed wide, "Copy all" hidden) |
| Review back to one stop per line | `walk1_i1_one_stop_per_panel` | killed (5 stops for 1 Review) |

## Gate

Gate on 06a2492 (clean tree; logs `/scratch/code/shibboleth/rw-walk1-im-logs/gate/`, script `../gate.sh`), every step in `nix develop .#` (Rust 1.92.0), each run once to its own log:

```
fmt exit=0 (2s)
nextest exit=0 (229s)
doc exit=0 (3s)
clippy exit=0 (35s)
clippy-win exit=0 (34s)
deny exit=0 (3s)
codec exit=0 (1s)
codec-self exit=0 (0s)
unwrap exit=0 (55s)
xvfb exit=0 (34s)
regtest31 exit=0 (17s)
regtest26 exit=0 (3s)
regtest-clippy exit=0 (2s)
tree exit=0 (0s)
toml exit=0 (0s)
new-rows exit=0 (38s)
changed-rows exit=0 (2s)
patch-diff exit=0 (0s)
nix-build exit=0 (238s)

    Starting 510 tests across 49 binaries (5 tests skipped)
nextest:   Summary [  62.037s] 510 tests run: 510 passed (1 slow), 5 skipped
new-rows:  Starting 8 tests across 2 binaries (13 tests and 47 binaries skipped)
new-rows:  Summary [   3.165s] 8 tests run: 8 passed, 13 skipped
changed:   Starting 5 tests across 4 binaries (47 tests and 45 binaries skipped)
changed:   Summary [   1.572s] 5 tests run: 5 passed, 47 skipped
xvfb:      Summary [  15.435s] 5 tests run: 5 passed, 0 skipped
regtest: Core 260000: 2 of 2 rows passed
regtest: Core 310100: 13 of 13 rows passed
patch-diff: src/ differs from crates.io 0.19.1 only in node.rs state() (the 0.21.0 hunk)
nix-build: /nix/store/77fj91ipb7zl0r4d66cxfd2qa2w8b0sv-mr-gui-portable-0.1.0-dev
```

New rows by exact name: 8 matched (7 in `round_screens`, 1 in `atspi_state`), 8 passed. Changed existing rows: 5 matched, 5 passed.

## Not done here

- The `windows` and `g13` CI jobs run on PR CI. I did not wait for them, as
  the brief says. `nix build .#linux-portable` ran locally (gate step
  `nix-build`), which covers crane vendoring of the patched path crate.
- This is a change to `Cargo.toml` dependencies (a `[patch]`), with no
  `.github/` change.

## `git diff --stat 926db85..HEAD` (before this report)

```
 Cargo.lock                                         |    4 +-
 Cargo.toml                                         |   10 +
 crates/mr-gui/Cargo.toml                           |    7 +
 crates/mr-gui/src/balance_round.rs                 |   13 +-
 crates/mr-gui/src/create_round.rs                  |   34 +-
 crates/mr-gui/tests/atspi_state.rs                 |  119 ++
 crates/mr-gui/tests/common/mod.rs                  |   21 +
 crates/mr-gui/tests/restore_behaviour.rs           |    2 +-
 crates/mr-gui/tests/round_screens.rs               |  526 +++++-
 crates/mr-gui/tests/send_behaviour.rs              |    2 +-
 crates/mr-gui/ui/round/balance.slint               |    6 +-
 crates/mr-gui/ui/round/create.slint                |    4 +-
 crates/mr-gui/ui/round/harness.slint               |    4 +-
 crates/mr-gui/ui/round/parts.slint                 |  106 +-
 crates/mr-gui/ui/round/restore.slint               |    4 +-
 crates/mr-gui/ui/round/send.slint                  |   11 +-
 crates/refugium-node/src/job.rs                    |    8 +
 crates/refugium-node/src/node.rs                   |   29 +-
 crates/refugium-view/src/balance/mod.rs            |    5 +-
 crates/refugium-view/src/restore/watch.rs          |    5 +-
 crates/refugium-view/tests/restore_run.rs          |   40 +-
 design/FOLLOWUPS.md                                |   22 +
 design/SPEC_ui_refugium_wallet.md                  |   25 +-
 design/agent-reports/walk1-im-stop-1.md            |   87 +
 design/agent-reports/walk1-im-stop-2.md            |   48 +
 third_party/accesskit_atspi_common/Cargo.toml      |   62 +
 third_party/accesskit_atspi_common/README.md       |    3 +
 third_party/accesskit_atspi_common/src/action.rs   |   14 +
 third_party/accesskit_atspi_common/src/adapter.rs  |  822 +++++++++
 third_party/accesskit_atspi_common/src/callback.rs |   15 +
 third_party/accesskit_atspi_common/src/context.rs  |  122 ++
 third_party/accesskit_atspi_common/src/error.rs    |   33 +
 third_party/accesskit_atspi_common/src/events.rs   |   69 +
 third_party/accesskit_atspi_common/src/filters.rs  |    6 +
 third_party/accesskit_atspi_common/src/lib.rs      |   33 +
 third_party/accesskit_atspi_common/src/node.rs     | 1946 ++++++++++++++++++++
 third_party/accesskit_atspi_common/src/rect.rs     |   37 +
 .../accesskit_atspi_common/src/simplified.rs       |  901 +++++++++
 .../accesskit_atspi_common/src/text_attributes.rs  |   79 +
 third_party/accesskit_atspi_common/src/util.rs     |  134 ++
 40 files changed, 5341 insertions(+), 77 deletions(-)
```
