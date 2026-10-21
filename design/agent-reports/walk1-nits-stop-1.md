# walk1-nits STOP 1: the round screens on a narrow window (walk1 N-8, N-1)

Taken PROVISIONAL as recommended (option A); listed in FOLLOWUPS
`walk1-nits-provisional` for Brian.

## Question

N-8: at the AppWindow's minimum, 360 x 560, Create's and Restore's fixed
280 px step rail left the page 80 px, and Create's rail (9 steps and its
note) was taller than the window, which pushed the status bar off it (also
at a tiled 1176 x 625). §6 says "On a narrow window the sidebar and the
wizard's step rail stack above the content." It does not say whether the
stacked rail scrolls with the step or stays fixed above it, nor where a
step opens (N-1 asks that each step open "scrolled to the top"). Create's
rail alone is about 510 px tall at 360 px wide, more than the room between
the header and the status bar (about 390 px), so a rail fixed above the
step leaves no page at all.

## Spec

§6 Navigation (stacking on a narrow window; no size); §5.5 (keyboard
operation, visible focus ring). The AppWindow's minimum, 360 x 560, is the
only minimum in the code (walk1-im STOP 2, ratified as option B).

## Options

- **A (recommended, built).** Below `Theme.narrow-below` (960 px, the
  shell's own narrow threshold) the rail stacks above the step inside the
  page's scroll, as the stand-in wizard already does on a narrow window. A
  step opens with its own first line at the page's top; the rail is just
  above it, reached by scrolling up or by Shift+Tab. At 960 px and wider the
  rail sits beside the page in its own scroller, so a rail taller than the
  window scrolls instead of pushing the status bar off. Below 480 px the
  flow header's brand shows its shield only, so "Back to start" fits.
- **B.** A compact rail: numbered step tabs in one row above the page (each
  still named "Step N, title, state"), the current step's title beside them.
  Costs about 60 px of height; a new component and a new look for the rail.
- **C.** The rail folded behind a "Steps" button above the page. Hides the
  step states until pressed.

## Recommendation

A: it is §6's stacking, reuses the rail as it is, matches the stand-in
wizard's narrow layout, and opening at the step's own first line meets N-1
on every width. Checked by rows `walk1_n8_every_screen_fits_minimum_window`
(every tour screen at 360 x 560 and 1176 x 625: the whole status bar in the
window, unclipped; every control inside the width), `walk1_n1_steps_open_at_top`
(Create and Restore at 1512 x 700 and 360 x 560), and the I-1 reach rows at
360 x 560.
