# walk-2 PR 1 build STOP 2: ruling

Decider: Opus, under Brian's autonomy grant (2026-10-21). Brief:
`coordinator/briefs/walk2-pr1-stop-2-decide.md`. Report:
`design/agent-reports/walk2-pr1-stop-2.md` (head `03b3f39`, S5a GREEN WIP uncommitted).

## 1. Ruling

**B, on Create step 2.** Run the row on Create step 2 at 1440 x 560. The spec is
right. The plan picked a screen whose content fits in its page, so no mutant can
move it.

- **No spec text is needed.** §5.5 and D24-E32 (5) ("the status bar's block is
  outside the page: focusing it does not scroll the page") give the holder the
  right result. The defect is the plan row's choice of screen.
- **A is rejected.** At 360 x 560 the shell puts the sidebar and `Content` in its
  own narrow `Flickable` (`shell.slint`, `profile-chrome && narrow`). The round
  page sits under the sidebar, and the step's heading is not in the visible tree
  (`s5a-stop2-360.txt`). With two scrollers, it is unclear which one "the page"
  is.
- **C cannot be done.** 560 px is the AppWindow's `min-height` (`shell.slint`
  L281), so there is no shorter window.
- **Review r1 M-4 is folded here.** M-4 was deferred: "the page at its top"
  against "Tab to the block". Re-graded on a page that scrolls, it is
  Important. Forward Tab passes the page's controls, and focusing them scrolls the
  page before the block is reached, so the GREEN code would fail the row. The
  replacement row uses M-4's own fix: with nothing focused, Shift+Tab twice.

### Measured

These were measured on the S5a GREEN WIP (`s5a-green-wip.patch` on `03b3f39`),
in a scratch worktree. The build worktree was not touched.

In every state below: Node not reachable, 1440 x 560, one bar block, and the page
at (280, 86), 1160 x 351.

| State | Wheel -200 px moves the heading | Most the page scrolls |
|---|---|---|
| Create step 1 | 118 to 6 | 112 px |
| **Create step 2** | **118 to -82** | **1044 px** |
| Create step 3 | 118 to -29 | 147 px |
| Create step 4 | none | 0 px |
| Restore step 2 | 118 to 91 | 27 px |
| Restore step 3 | 118 to 26 | 92 px |
| Restore step 4 | 118 to 80 | 38 px |
| Restore step 5 | none | 0 px |

Shift+Tab with nothing focused, the same on every screen:

1. The first press focuses the bar's Retry (`IceButton`). The heading stays at
   y 118.
2. The second press focuses the bar's block: a `TextInput` whose value is U2's
   text. The heading stays at y 118.
3. The third press focuses the page's last control. On Create step 2 that is
   "Continue", and the heading moves to y -906.

The third press is why forward Tab (M-4) cannot keep "the page at its top".

**The (in-page) mutant was run.** It sets `in-page: true` on `bar-state` in
`shell.slint`. On Create step 2, the second Shift+Tab moves the heading from
y 118 to y 47. The row as replaced fails, as it should. Create step 3 gives the
same result.

**The plan checker was run on the replacement below**
(`python3 scripts/plan-walk2-pr1-check.py check`). "witnesses: 117 map lines
anchored in their rows; all 105 Catches items and every Build mutant witnessed"
still passes. Its failure set is the same as the unedited head's: the "names"
failures, which are expected mid-build.

Logs are in `/scratch/code/shibboleth/rw-walk2-pr1-logs/`:

- `stop2-ruling-measure.log`
- `stop2-ruling-measure-inpage-mutant.log`
- `stop2-ruling-plan-check.log`
- `stop2-ruling-measure-test.diff`: the WIP plus the scratch `zz_*` measuring
  tests, against `03b3f39`. It is not for commit.

## 2. Replacement text

### Plan row

`design/PLAN_walk2_pr1.md`, S5a, `round_screens.rs` table. Replace the whole row
with:

```
| `status_bar_state_text_block` | "The status bar's state text is one selectable block; its state name is not."; D24-E32 (5) | Node not reachable on Create step 2 (UI §8.3's example's steps 1 and 2, `create_steps_1_and_2`): inside `Footer`, one read-only `TextInput` holding the state's text; the state's name a plain `Text`; at 1440 x 560, the page at its top and able to scroll (the row first asserts that a wheel of -200 px over the page moves the step's heading "People and roles" up, then that a wheel back returns it to its top; if not, the implementer STOPs); then, with nothing focused, Shift+Tab focuses the bar's Retry and a second Shift+Tab focuses the block (Tab reaches the block), and after each the heading's y (the page's `content-y`) is unchanged | the name made a block; the text left a plain `Text`; (in-page) the bar's block setting `PanelFocus` (the page scrolls toward it) |
```

The row's four parts:

- **State:** Node not reachable (`failing(Method::GetNetworkInfo, Failure::NoReply)`,
  `start_up`, then `create_steps_1_and_2`).
- **Window:** 1440 x 560.
- **Expected:** as in the row above.
- **Catches:** unchanged.

### Build mutant the row catches

Use the step's existing mutant: "the `Footer`'s block with `in-page: true`". In
`crates/mr-gui/ui/shell.slint`, set `bar-state := SelectableText { … in-page:
true; }`.

- **Measured result:** after the second Shift+Tab, the heading is at y 47, not
  y 118.
- **Screen state that shows the mutant's element:** Create step 2 at
  1440 x 560, Node not reachable. The bar's block is shown, and the page is at
  its top with up to 1044 px to scroll.

The step's other named mutant for this row, "the state name a `SelectableText`",
is caught on any screen by "the state's name a plain `Text`". Create step 2
shows the name.

### Witness lines

In `design/PLAN_walk2_pr1-witnesses.tsv`, replace lines 104 to 108 with the
following. The fields are tab-separated. Lines 104, 105 and 107 are unchanged;
106 and 108 are new.

```
S5a	status_bar_state_text_block	the name made a block	the state's name a plain `Text`
S5a	status_bar_state_text_block	the text left a plain `Text`	inside `Footer`, one read-only `TextInput` holding the state's text
S5a	status_bar_state_text_block	the bar's block setting `PanelFocus`	at 1440 x 560, the page at its top and able to scroll
S5a	status_bar_state_text_block	the state name a `SelectableText`	the state's name a plain `Text`
S5a	status_bar_state_text_block	the `Footer`'s block with `in-page: true`	at 1440 x 560, the page at its top and able to scroll
```

### For the implementer

The test drops its forward-Tab loop. The marker is the heading "People and
roles", inside the `RoundPage`.

To press Shift+Tab, call
`common::press(app.window(), slint::platform::Key::Backtab)` and then
`pump_once()`. After each press, check `focused(&app)`:

- after the first: `type_name == "IceButton"`, label "Retry"
- after the second: `type_name == "TextInput"`, value `NOT_REACHABLE_U2`

After each press, also check that the heading's y equals its y at the top.

No other S5a row changes.

## 3. Spec text

None. No erratum and no FOLLOWUPS line. M-4 (review r1, `design/FOLLOWUPS.md`
L1203) is closed by this row's replacement once its GREEN commit lands.
