# walk-2 PR 2 build: STOP 2 (S4 GREEN: a missing glyph, and one test outside the plan's list)

**Where.** Branch `build/walk2-pr2`, after `RED(S4): numerals, kickers, heads, type roles`
(b9476ec). The S4 GREEN candidate is written and not committed: it is the worktree's
uncommitted diff (`/scratch/code/shibboleth/rw-build-walk2-pr2`) and, as a backup, the local
ref `refs/wip/walk2-pr2-s4-green` (36d8e233, not pushed).

**State of the candidate.** S4's filter: 7 rows run, 6 passed, 1 failed
(`round_screens_fonts`, item 1 below). Whole suite (`cargo nextest run --locked --workspace
--all-targets --no-fail-fast`): 624 run, 619 passed, 5 failed: item 1, item 2, and the three
`screenshots` rows, which fail only on `shell-start` and `shell-start-narrow` (2099 pixels at
1x each: the status bar's state name now Plex Sans 500), the two golden sets the plan has
re-blessed in their own commit after S4's GREEN.

**S4's build mutants at the candidate** (scratch copy, own target dir, each alone): all 16
fail their rows. M1 `CrRail.numeral` the number: "Create step 2: the discs read [\"1\", …]".
M2 NodeForm's kicker always drawn: "Node screen, Node not reachable: a step kicker". M3
`StepKicker`'s label its text: "the kicker spoken \"STEP I OF IX\", not \"Step 1 of 9\"". M4
`PageIntro` without `max-width`: "the intro 1546 px wide". M5 factor 1.55: "the intro's
line-height-factor 1.55". M6 `StepHead` 18 px with no intro: "Restore step 2: under the
title: 18, not 26". M7 Restore's titles left at 20 px: "Restore step 2: not one page title";
"not a type role: \"Card\": Cinzel 600 20 …". M8 `GuardedField`'s `font-family` ignored: "the
Name field: \"Ann\": IBM Plex Mono". M9 state name left mono: "the status bar's state name:
… IBM Plex Mono". M10 state name Plex Sans whatever `round`: "dashboard-overview-signet: the
footer's label: … IBM Plex Sans". M11 `create-plate-plan` mono: "the <token>: <name> block: …
IBM Plex Mono". M12 the field at `body-size`: "Restore's Card strings field: … 15.0". M13
`StepKicker` "Inter": "\"STEP I OF IX\" asks for \"Inter\", which the app does not ship". M14
`create-card` `body-min`: "the card strings: … 14.0". M15 NodeForm 20 px whatever `kicker`:
"Restore step 1: under the title: 20, not 26". M16 `signin-value` mono: "node-signin
(round/node.slint signin-value): [… \"Theme.mono\" …]".

## 1. `round_screens_fonts`: mr's kit notes hold "Δ", which the shipped Plex Mono lacks

```
fallback faces would be used (G-18):
Create step 4, Minted: "Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset" in IBMPlexMono-Regular.ttf lacks {'Δ'}
Create, the save dialog: (the same line, the panel still drawn under the dialog)
```

(The panel's one selectable block, which holds every line, fails the same way.) The row
(plan S4: "every text item of every tour window is drawn from one of the app's own faces,
every character in that face's cmap") cannot pass with the faces in `crates/mr-gui/ui/fonts`:
the Minted panel ("What mr printed") shows mr's kit notes verbatim in Plex Mono (§5.2: mr's
text shown verbatim is a value, Plex Mono), and mr's notes at 922027fe print "Δ = 65,536
blocks ≈ 409.6 days …". `IBMPlexMono-Regular.ttf` as shipped maps no "Δ" (U+0394); "≈"
it maps. This is the app today, not this build: `tests/fonts.rs` walks only the screenshot
screens, which show no Minted panel, so G-18 never saw a round screen until this row.

Options seen (not chosen):
- (a) Ship a Plex Mono file that maps U+0394 (not checked here whether an IBM Plex Mono
  release does; a font file under `ui/fonts`, its OFL licence already there; no
  `Cargo.toml` change). Touches the build's reproducibility inputs (the fonts are
  embedded).
- (b) The row exempts mr's verbatim text (the panel's lines) from the cmap check, or exempts
  this one character, with the fallback face named; G-18 then has an exception on round
  screens.
- (c) Draw the panel's lines in a face that has "Δ" (contrary to §5.2's Plex Mono for mr's
  verbatim text).
- (d) The row's fixture avoids the Minted panel (it would then not walk the screens the plan
  names).

## 2. `status_bar_state_text_block` (not in "Existing tests it contradicts")

```
panicked at crates/mr-gui/tests/round_screens.rs:2397:10:
the step's heading in the page
```

The test (walk-2 PR 1, D24-E32 (5)) finds, inside Create step 2's `RoundPage`, the element
spoken exactly "People and roles" (the old `Section` heading) as a marker for the page's
scroll position. Step 2's page title is now "Who holds each seat?" (§8.3 "Each step's page";
F-5 rewrites only `walk1_n1_steps_open_at_top`'s titles). The rail still speaks "Step 2,
People and roles, …", but at 1440 x 560 the rail is not inside the page.

Option seen (not chosen): the marker becomes the page title "Who holds each seat?" (or the
step's `PageTitle` element); every assertion unchanged.

## 3. Build details the decider may want (not STOPs)

- **PageIntro's 680 px.** As "Names" writes it, `PageIntro`'s `max-width: 680px` inside
  `StepHead`'s `VerticalLayout` narrowed the whole step column to 680 px: Slint 1.18.1's
  cross-axis limit of a layout is the least of its children's (`i-slint-core` 1.18.1
  `layout.rs` `box_layout_info_ortho`, `LayoutInfo::merge`: `max: self.max.min(other.max)`),
  and the page then no longer filled the window (`walk1_n1_steps_open_at_top`'s wheel missed
  the page). The candidate keeps `max-width: 680px` on `PageIntro` and sets it in a plain
  `Rectangle` (whose limits are its own, the pattern step 2's letter rows already use), so the
  intro is at most 680 px and the page fills the window. No row's value changes.
- **Test seams** (in `RED(S4)`'s message): the window resized to 1890 x 1400 per measure and
  back to the tour's 1440 x 40000; the stand-in dashboard shot built as `render_all_with`
  builds it, inside the testing backend; "What mr printed" required on Create, Restore and
  Receive (Balance has no panel; Send shows one only after a refused Build).
