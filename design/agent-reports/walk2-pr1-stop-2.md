# walk-2 PR 1 build, STOP 2: `status_bar_state_text_block`'s page cannot scroll

Raised by the walk-2 PR 1 build implementer at S5a GREEN. The branch is
`build/walk2-pr1` (draft PR #50), at head `05d44c3`, RED(S5a). S5a's GREEN code
is written but not committed. It is in the worktree
`/scratch/code/shibboleth/rw-build-walk2-pr1` and saved as
`/scratch/code/shibboleth/rw-walk2-pr1-logs/s5a-green-wip.patch`, which applies
on `05d44c3`. On that WIP, 13 of S5a's 14 rows pass. This row is the only one
left.

## The point

Plan S5a, row `status_bar_state_text_block`, Expected:

> Node not reachable on Create step 4: … at 1440 x 560, the page at its top and
> able to scroll (the row first asserts the content is taller than the page; if
> it is not, the implementer STOPs), Tab to the block leaves the page's
> `content-y` unchanged

At 1440 x 560, in Node not reachable (U2), Create step 4's content is not
taller than its page. So the plan's own instruction applies: STOP.

## Measured (on the S5a GREEN WIP)

- The page (`RoundPage`, Create) is at x 280, y 86, size 1160 x 351 px. So its
  view ends at y 437. The status bar is tall in this state: it holds U2's text
  and Retry.
- The page holds four accessible elements:
  - "Check and mint" at y 118
  - "Mint" at y 163, height 44
  - Mint's reason at y 225, height 19
  - "Connect to your node" at y 262, height 44, so it ends at y 306
- The content therefore ends at about 306 px plus the step's padding, inside
  the view.
- A wheel of -200 px over the page leaves the heading at y 118. Nothing
  scrolls.
- At 360 x 560 (narrow), the step's heading is no longer in the page's visible
  tree. The rail stacks inside the page and pushes the step below the view, so
  the page can scroll there. I did not finish that variant.
- The rest of the row passes on the WIP up to this assert:
  - one block holding the state's text
  - the name a plain `Text`
  - Tab reaches the block (checked in an earlier run)

Logs: `rw-walk2-pr1-logs/s5a-g2.txt` and `s5a-stop2-360.txt`.

The test cannot read the content's height through the tree search, because the
search skips what the page clips. The row checks "able to scroll" with a
wheel: the content must move, then scroll back to the top.

## Options for the decider

- **A.** Keep Create step 4 and run the D24-E32 (5) part at the AppWindow's
  minimum, 360 x 560. There the stacked rail makes the page scroll. The row
  keeps its Catches: (in-page) the bar's block setting `PanelFocus` scrolls the
  page toward it.
- **B.** Keep 1440 x 560 on a taller screen in Node not reachable, for example
  Restore step 2 with a card typed, or Create step 3. That needs measuring
  first.
- **C.** Keep 1440 x 560 on Create step 4 with a shorter window height, if one
  makes the content taller than the page.

S5a's build mutants are not run yet. Its GREEN commit waits on this ruling.

## Other test-mechanics notes on S5a's GREEN WIP

These were not loosened. Each is how the row is read.

- **`selectable_text_middle_click_keeps_value`.** This binary's own platform
  has no event loop. After setting the new value, the test calls
  `slint::platform::update_timers_and_animations()` so that `changed`
  handlers run.
- **`node_screen_keeps_focused_block_in_view`.** It reads the set of blocks at
  1440 x 1400 before shrinking to 560 px. The tree search skips blocks the
  page clips.
- **`SelectableText` and `SelectableNotice` have no base element.** They are
  `export component X { … }`, because Rectangle already has a `color`
  property, a deprecated alias of `background`. The plan's `color` look
  property can't be declared on a component based on Rectangle, and `Empty`
  is not exported in 1.18.
