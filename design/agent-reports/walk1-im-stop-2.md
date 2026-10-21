# walk1-im STOP 2: "the spec's minimum window" (walk1 I-1)

Taken PROVISIONAL as recommended (option B); listed in FOLLOWUPS
`walk1-provisional-stops` for Brian.

## Question

The brief asks that Create step 4's "Save as text file…" be reachable by Tab
"at a normal window size (1512x1230 and the spec's minimum window)". The spec
names no minimum window (§5.5 and §6 give none; the plan neither). The only
minimum in the code is the AppWindow's `min-width: 360px; min-height: 560px`
(`crates/mr-gui/ui/shell.slint`).

At 360 x 560 the round screens cannot pass for reasons outside I-1:

- Create and Restore keep a fixed 280 px step rail beside the page, so the
  page is 80 px wide; a panel's "Copy all" lies outside it, and Tab focus on
  it is not in view (measured on this build, Restore step 5 Checked).
- Create's rail (9 steps and its note) is taller than 560 px less the header
  and status bar, so the window's layout pushes the status bar off the
  window and the page's lower part lies below it, where Slint does not move
  Tab focus (`is_visible_or_clipped_by_flickable`). This is the walk's N-8
  (Create step 1 cuts off the status bar at 1176 x 625), a Nit for the later
  PR; §6 says "On a narrow window the sidebar and the wizard's step rail
  stack above", which the round screens do not do yet.

## Spec

§5.5 "full keyboard operation with a visible focus ring"; §6 the narrow
window's stacked rail. No size.

## Options

- **A.** Test at 360 x 560 and fix the rail here (stack it, or let it
  scroll). Widens this PR into N-8, which the brief puts in the later PR.
- **B (recommended, built).** Test at 1512 x 1230 and at 720 x 1080, the
  narrow window the repo's keyboard-reach tests already use
  (`mr_gui::screenshot::NARROW`, `tests/scroll.rs`). Record that the
  AppWindow minimum fails on the rail (N-8), so the N-8 fix re-runs
  `walk1_i1_save_by_tab_from_copy_all` and
  `walk1_i1_watch_by_tab_from_copy_all` at 360 x 560.
- **C.** Raise the AppWindow minimum to a size the rail fits. A product
  change nobody asked for.

## Recommendation

B: it tests what I-1 changed at the sizes the repo already treats as normal
and narrow, keeps N-8 in its own PR, and leaves a concrete re-test for it.
