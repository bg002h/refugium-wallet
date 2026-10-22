# walk-2 PR 2 build: STOP 3 (S5 GREEN: walk1_n3 counts page nodes the bar now covers)

**Where.** Branch `build/walk2-pr2`, after `RED(S5): the action bar and the rail`
(a817b41). Before it: the STOP 2 commits, `GREEN(S4)` (ec16336) and the golden re-bless
(de869d8). The S4 gate on de869d8 is green: nextest 625/625, 9 skipped; xvfb 9/9; doc
tests, fmt, clippy on host and on x86_64-pc-windows-gnu, deny self-test, codec,
unwrap-deny, code-docs, decision test: each exit 0. The S5 GREEN candidate is uncommitted:
the worktree's diff and the local ref `refs/wip/walk2-pr2-s5-green` (265093f0, not
pushed).

**State of the candidate.** S5's filter: 4 rows run, 4 passed. Whole suite: 628 run, 626
passed, 2 failed (below). The candidate's ActionBar sits outside the page's `RoundPage`,
between it and the status bar, across the page's column (the window when narrow), as
"Names" and §8.3 "The action bar" put it.

## 1. `walk1_n3_text_clear_of_buttons` (in the plan's "expected to pass unchanged" list)

```
panicked at crates/mr-gui/tests/round_screens.rs:5831:5:
texts and controls clear of each other (walk1 N-3):
Create step 1, Guided at 720x1080: Tab "owner-heir" at (20, 930) 103x44 overlaps Text "Pick a shape for this setup first." at (36, 961.5) 414x19
Create step 2 at 1512x1230: Text "Tick the letter of each seed phrase this" at (312, 1094) 1168x55 overlaps Button "Back to Setup" at (300, 1120) 132x44
Create step 2 at 720x1080: TextInput "Name" at (48, 908) 624x44 overlaps Button "Back to Setup" at (20, 949) 132x44
Create step 4, Minted at 720x1080: Text "mr1q2qyytesqqsgqprl6hkvsyppqqxpxpgnxjakq" at (20, 935) 680x20 overlaps Button "Back to Seeds and keys" at (20, 949) 197x44
(and the same pairs with "Continue to Seeds and keys", "Mint", "Continue to Plate plan", and the bar's reason text)
```

Cause: `page_overlaps` takes `page_nodes`, every accessible node between the header's
bottom and the status bar's top. Each pair it reports is a page node that lies below the
page's visible bottom (the `RoundPage` clips it, so it is not drawn there) and a node of
the action bar, which now fills that band above the status bar. Before S5 the page reached
the status bar, so nothing else stood in that band. Nothing visible overlaps: the bar is
outside the page and the page is clipped at the bar's top. The test is in the plan's list
of tests "expected to pass unchanged", whose rule is "the implementer reports which
assertion and STOPs; it does not loosen it".

Options seen (not chosen):
- (a) `page_nodes` (a helper shared by `walk1_n2_*`, `walk1_n3_*` and others) keeps only
  the nodes inside the visible part of the page that holds them (its `RoundPage`'s rect),
  plus the nodes outside any page (the bar's). Every assertion stays the same; the band the
  bar covers counts only the bar's nodes.
- (b) The content area's bottom becomes the bar's top on Create, and the bar's own nodes
  are checked against each other separately.
- (c) The bar inside the page (contradicts §8.3 "outside its scroll"; the plan's mutant
  "ActionBar placed inside body" is exactly this).

## 2. `create_page_heads_on_screen` (S4's row): Create step 4 has nothing under its intro until S8

```
panicked at crates/mr-gui/tests/round_screens.rs:6266:5:
Create step 4: nothing under the intro
```

S5 removes step 4's in-page Mint (§8.3 "The in-page 'Continue' buttons and step 4's
in-page Mint are gone"). Until S8 adds the first-word text and ticks under the intro, step
4 before Minted (the tour's "Create step 4": Synced, no job, no consent offered) shows its
head and nothing else. So the row's "the intro's bottom to the next element's top 26 px"
has no next element at S5 to S7. (The Minted window passes: 26 px.)

Options seen (not chosen):
- (a) The row checks the 26 px when an element stands under the intro and accepts an empty
  page after the head (the rule is then vacuous there); from S8 step 4 always has its
  first-word text, so the check binds again.
- (b) The row skips "Create step 4" until S8 (and S8's RED restores it).

## 3. Build details the decider may want (not STOPs)

- **`src/wizard.rs` gains one line.** "Names" gives `WizRailItem` a `status` field and says
  the stand-in wizard's `src/wizard.rs` does not change. The stand-in builds `WizRailItem`
  with a Rust struct literal, which does not compile without the new field, so the
  candidate adds `status: WizRailStatus::None` there (with its import). The stand-in draws
  and speaks as before; `wizard_*` tests and the goldens pass unchanged.
- **The `focused` helper** (`round_screens.rs`), used to identify the focused stop by the
  ring, failed in `create_action_bar_keyboard` and the F-4 rewrite of `walk1_n1`: the
  Minted panel's block ring (about 6000 px, clipped by the page) also encloses the bar's
  buttons. The candidate adds a tie-break: when several stops lie inside the ring, the stop
  the ring sits 4 px around is the focused one; one stop inside the ring is taken as
  before. No assertion changes. The same family of geometry as item 1, so the decider may
  prefer one rule for both.
- Step 3 and step 4's `MrWorking` shows only while an mr call runs (an empty one took the
  step's 18 px spacing, so the next element stood 44 px under the head).
