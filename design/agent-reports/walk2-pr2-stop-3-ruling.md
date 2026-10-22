# walk-2 PR 2 build: STOP 3 ruling

Ruled by an Opus decision agent (high effort), under Brian's 2026-10-21 autonomy grant.
Inputs: `design/agent-reports/walk2-pr2-stop-3.md` (head 2814904), the S5 GREEN candidate
(`refs/wip/walk2-pr2-s5-green`, 265093f0; the worktree's uncommitted diff, neither
touched), `design/PLAN_walk2_pr2.md` (S4, S5, S8, "Existing tests it contradicts", the
witness rule, "Implementer protocol"), spec §8.3 "Each step's page", "The action bar",
"The rail", "First-word checks", D24-E21, D24-E23, D24-E25, D24-E33.

**Spec text needed: no.** Both failures are plan defects: the plan's "expected to pass
unchanged" list did not foresee that a test helper's band (header to status bar) would
take in the bar §8.3 puts there, and S4's row was not told that S5 empties step 4 under
its intro until S8 draws "First-word checks". The spec gives the holder the right result
in both (the bar outside the page's scroll, the page clipped at the bar; step 4 shows its
head alone only between two build steps, never in a shipped build). No erratum, no
FOLLOWUPS line.

## Machine checks run for this ruling

All in throwaway worktrees `/scratch/code/shibboleth/rw-probe-stop3` (the candidate,
checked out from the wip ref) and `/scratch/code/shibboleth/rw-probe-stop3-plan` (df9e05e
with 2814904's plan, maps, spec, FOLLOWUPS and checker), own target dir; all removed
afterwards. Commands inside `nix develop .#`.

- **Candidate + the three test changes below** (section 4's code): `cargo nextest run
  --locked --workspace --all-targets --no-fail-fast`: **628 run, 628 passed**, 9 skipped
  (`walk1_n3_text_clear_of_buttons`, `walk1_n2_not_reachable_text_once_on_the_page`,
  `create_page_heads_on_screen`, `round_screens_keyboard`, `create_action_bar_keyboard`,
  `walk1_n1_steps_open_at_top` among them). `cargo clippy --locked -p mr-gui --tests --
  -D warnings`: exit 0. `rustfmt --edition 2024 --check` on the file: exit 0.
- **At `RED(S5)` a817b41's code + the same test file** (the STOP 3 commit's position):
  `cargo nextest run --locked -p mr-gui --no-fail-fast`: 188 run, 184 passed, 4 failed,
  the four S5 RED rows only (`create_action_bar_on_screen`, `create_action_bar_keyboard`,
  `create_rail_on_screen`, `walk1_n1_steps_open_at_top`). With the final helper, the five
  tests it touches (`walk1_n2_*`, `walk1_n3_*`, `create_page_heads_on_screen`,
  `round_screens_keyboard`, `walk1_i1_save_by_tab_from_copy_all`): 5 run, 5 passed.
- **Mutant (bar over the page)**: `create.slint`'s wide `if !root.narrow: ActionBar { }`
  replaced by `if !root.narrow: Rectangle { height: 0px; ActionBar { y: -88px; width:
  parent.width; height: 88px; } }` (the page reaches the status bar, the bar drawn over
  its last 88 px). `walk1_n3_text_clear_of_buttons` fails at round_screens.rs:5871:5,
  "Create step 2 at 1512x1230: Text "Tick the letter of each seed phrase this" at (312,
  1094) 1168x55 overlaps Button "Back to Setup" at (300, 1112) 132x44". Note:
  `create_action_bar_on_screen` passes under this mutant, so `walk1_n3` is the row that
  guards "the page is clipped at the bar's top".
- **Plan gate, static part** (`rw-probe-stop3-plan`): `python3
  scripts/plan-walk2-pr2-check.py check` 89 passed, 0 failed before the addendum and 89
  passed, 0 failed after all seven edits of section 3. Red proof: with
  `test(=create_page_heads_on_screen)` dropped from S8's filter, "FAIL filters: S8's
  filter names ['create_page_heads_on_screen'] unlike its tables" (88 / 1). `bash
  ci/code-docs-check.sh`: ok.

## 1. `walk1_n3_text_clear_of_buttons`: count what the page draws

**Ruling: option (a), narrowed to the y axis.** `page_nodes` keeps a node a `RoundPage`
holds only inside that page's visible top and bottom; every other node keeps today's
band. Reason: the nodes reported are not drawn (the `Flickable` clips them at the bar's
top, §8.3 "outside its scroll"), and before S5 the same nodes fell outside the band too;
the rule is exactly today's wherever a page reaches the status bar.

Why not the others: (b) changes the band only on Create and adds a second check for the
bar's nodes, a larger change for the same set. (c) contradicts §8.3 and is S5's own
build mutant. A clip in x as well is not taken: it would drop a node wider than its page,
which today's test sees.

**What it still catches.** Every overlap it caught before (a wrapping text measured short
drawn over what follows, inside a page: walk1 N-3), and now also the bar drawn over the
page's bottom (mutant above: fails). Nothing visible is dropped: a page node is dropped
only where its page does not draw it.

**The exact change** (test helper, `round_screens.rs`; its own commit before
`GREEN(S5)`, section 3): a node that is a descendant of an element
`ElementHandle::find_by_element_type_name(app, "RoundPage")` returns is kept when its top
and bottom lie within the band (the flow header's bottom to the `Footer`'s top) and within
that page's own top and bottom, each ± 0.5 px. A node no `RoundPage` holds keeps the band
alone. No x filter. Its doc comment says so. Every assertion of `walk1_n2_*` and
`walk1_n3_*` and its order unchanged. No witness line: `walk1_n3_*` is not a step row (the
witness map takes only a step's RED rows), so the new S5 build mutant is witnessed by its
GREEN failure line, as every screen mutant is.

## 2. `create_page_heads_on_screen`: step 4's head alone from S5 to S7

**Ruling: option (b), narrowed to the one measure and the one window.** On the tour
window "Create step 4" only, while nothing stands under the intro, the 26 px is not
measured; S8's RED removes that. Reason: from S5 to S7 the spec's step 4 (Synced, no job,
no consent) is its head alone (§8.3 "step 4's in-page Mint are gone"; "First-word checks"
come at S8), so the rule has no element to measure there; (a) would leave the rule
vacuous on every window for good, which lets a page that lost its content pass.

**What it still checks from S5 to S7.** Every other measure of "Create step 4" (title,
intro, kicker to title 8 px, title to intro 8 px, width at most 680 px, the factor), and
the 26 px under step 4's intro on "Create step 4, Minted" (26 px at the candidate) and on
every other Create and Restore window. Its named mutants are unchanged: (intro-full-width),
(rail-title), (factor-as-written), (restore-gap-18), and S4's build mutants, each shown on
windows the exemption does not touch; their witness lines stand as they are.

**The exact change** (`round_screens.rs`, the same commit):
- S5 (until S8's RED): `next_top(&page, bottom(&intro))` returning none is an error on
  every window but "Create step 4", where it is skipped; a value is measured at 26 px
  on every window, that one included.
- S8 RED: the exemption is removed (the line as at S4). It fails at `RED(S8)` with
  "Create step 4: nothing under the intro" (the first-word text is not drawn yet; this is
  S8's build mutant "`FirstWordChecks` not drawn" seen from the head) and passes at
  `GREEN(S8)`: the first-word text 26 px under the intro.
- How S5 closes green: with the exemption the row passes at `GREEN(S5)` (628 / 628 above),
  and at S6 and S7, which do not touch step 4.

## 3. The three deviations

- **`src/wizard.rs`, `status: WizRailStatus::None` and its import: accept.** Rust needs
  every field of a struct literal; it is the plan's "the stand-in wizard sets no status"
  written in the only way that compiles. The stand-in draws and speaks as before (its
  tests and goldens pass). Recorded in the plan (A1, A2 below); owned by `GREEN(S5)`.
- **The `focused` tie-break: accept, as written in the candidate.** Every `FocusRing` in
  the app is placed 4 px outside what it rings ("x/y -4px, its own size + 8px",
  `ui/widgets.slint` L12; 14 uses, grepped; two, `round/parts.slint` L158 and L440, ring
  an input inside its row, where a non-snug ring simply leaves the error as today), so
  the stop the ring sits 4 px around is the focused one. It only resolves a
  case that was an error; one stop inside is taken as before, and a ring around several
  stops with none snug is still the error, so it cannot pass a wrong focus. Same family as
  item 1 (a page node's ring clipped by its page), but clipping the ring would also need
  clipping each stop, a larger change. It moves out of the GREEN diff into the STOP 3
  test commit (A3).
- **`MrWorking` drawn only while an mr call runs: accept.** §4.1.1's line is shown only
  while an mr call runs; an empty `MrWorking` drew nothing but took 18 px of the step's
  spacing, which puts the next element 44 px under the head where §8.3 wants 26. Owned by
  `GREEN(S5)` (A5).

## 4. The plan addendum (verbatim; checked by the plan gate as above)

**A1**, "What the build changes", replace "`src/wizard.rs`) and its goldens do not change:
what it shares with the round's rail" with:

```
`src/wizard.rs`) and its goldens do not change (but for one line: `src/wizard.rs`'s
`WizRailItem` struct literal names `status: WizRailStatus::None`, with its import, at S5
GREEN, STOP 3): what it shares with the round's rail
```

**A2**, "Names", `ui/wizard/parts.slint`, replace "attention" after its state words
(R-12). The stand-in wizard sets no status." with:

```
attention" after its state words (R-12). The stand-in wizard sets no status (its Rust
  struct literal names `status: WizRailStatus::None`, STOP 3).
```

**A3**, "Existing tests it contradicts", after the bullet ending "passes at `GREEN(S4)`.
It is not a step row (S4's filter keeps its 7 rows).", add:

```
- **STOP 3, `page_nodes`** (`round_screens.rs`'s helper, used by
  `walk1_n2_not_reachable_text_once_on_the_page` and, through `page_overlaps`, by
  `walk1_n3_text_clear_of_buttons`; its own commit `RED(S5): page_nodes, focused and
  step 4's head until S8 (STOP 3)`, after `RED(S5): the action bar and the rail` and
  before `GREEN(S5)`). A node held by a `RoundPage` (a descendant of an element
  `ElementHandle::find_by_element_type_name(app, "RoundPage")` returns) is kept when
  its top and bottom lie within the band between the flow's header and the status bar
  and within that page's own top and bottom (each ± 0.5 px): the part of the page its
  `Flickable` draws. A node held by no `RoundPage` keeps the band alone, as today. No x
  filter is added. Every assertion of both tests and its order unchanged. It passes at
  that commit and at `GREEN(S5)`.
- **STOP 3, `focused`** (`round_screens.rs`, in the same commit): when more than one stop
  lies inside the one visible ring, the focused stop is the one the ring sits 4 px
  around (its x and y the ring's plus 4 px, its width and height the ring's less 8 px,
  each within 1 px: `FocusRing`'s "x/y -4px, its own size + 8px"); one stop inside the
  ring is taken as before; any other case is the error as before. No assertion changes.
- **STOP 3, `create_page_heads_on_screen`** (`round_screens.rs`, in the same commit): on
  the tour window "Create step 4" only, while nothing stands under the intro
  (`next_top` finds no element), the intro's 26 px is not measured; an element under
  it is measured at 26 px as before, and every other check, and every other window
  ("Create step 4, Minted" included), is unchanged. From S5 to S7 that window's page
  holds its head alone (§8.3 "The action bar": step 4's in-page Mint is gone; "First-word
  checks" come at S8). S8's RED removes the exemption (row there).
```

**A4**, the "expected to pass unchanged" bullet, replace "pass unchanged. If one fails,
the implementer reports which assertion and STOPs; it" with:

```
  pass unchanged (from S5, `walk1_n2_*` and `walk1_n3_*` with STOP 3's `page_nodes`,
  and every test that calls `focused` with STOP 3's `focused`). If one fails, the
  implementer reports which assertion and STOPs; it
```

**A5**, S5, replace the end of its Build mutants list, "words in place of its state words
(`create_rail_on_screen`)." and its line break, with:

```
words in place of its state words (`create_rail_on_screen`); the wide layout's
`ActionBar` drawn over the page's bottom, the page reaching the status bar
(`walk1_n3_text_clear_of_buttons`, STOP 3).

S5 GREEN also draws step 3's and step 4's `MrWorking` only while an mr call runs (`if
RoundBridge.mr-running > 0: MrWorking { }`), so an empty one takes none of the step's
18 px spacing (STOP 3).
```

**A6**, S8's `round_screens.rs` table, after the row `round_blocks_keep_their_look`
(rewritten) `create-seat-path`, add:

```
| `create_page_heads_on_screen` | (rewritten) step 4's head over its first-word text (STOP 3) | STOP 3's exemption removed: on the tour window "Create step 4" the intro's bottom to the next element's top (the first-word text) 26 px, as on every other Create step; the rest unchanged | |
```

**A7**, S8's filter: append ` | test(=create_page_heads_on_screen)` after
`test(=round_blocks_keep_their_look)` and change "(7 rows)" to "(8 rows)". The `RED(S8)`
message lists this row as failing at RED ("Create step 4: nothing under the intro").

## 5. Reference code (machine-checked above; the builder may write its own to the same rule)

`page_nodes`, after `let bottom = …;`:

```rust
    // Each node a round page holds, with that page's top and bottom: a page
    // (a `Flickable`) draws only what lies inside it (walk-2 PR 2, STOP 3).
    let mut held: Vec<(common::Node, f32, f32)> = Vec::new();
    for p in ElementHandle::find_by_element_type_name(app, "RoundPage") {
        let (py, ph) = (p.absolute_position().y, p.size().height);
        p.visit_descendants(|e| {
            if let Some(role) = e.accessible_role()
                && role != AccessibleRole::None
            {
                let (pos, size) = (e.absolute_position(), e.size());
                let n = common::Node {
                    role,
                    label: e.accessible_label().unwrap_or_default().to_string(),
                    value: String::new(),
                    description: String::new(),
                    x: pos.x,
                    y: pos.y,
                    w: size.width,
                    h: size.height,
                    type_name: String::new(),
                };
                held.push((n, py, py + ph));
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
    }
    let same = |a: &common::Node, b: &common::Node| {
        a.role == b.role
            && a.label == b.label
            && (a.x - b.x).abs() < 0.01
            && (a.y - b.y).abs() < 0.01
            && (a.w - b.w).abs() < 0.01
            && (a.h - b.h).abs() < 0.01
    };
    common::dump(app)
        .into_iter()
        .filter(|n| {
            let (lo, hi) = held
                .iter()
                .find(|(h, _, _)| same(h, n))
                .map_or((top, bottom), |(_, pt, pb)| (top.max(*pt), bottom.min(*pb)));
            n.y >= lo - 0.5 && n.y + n.h <= hi + 0.5
        })
        .collect()
```

`create_page_heads_on_screen`, in place of the two lines measuring under the intro (with a
comment naming STOP 3 and S8):

```rust
                match next_top(&page, bottom(&intro)) {
                    Some(next) => near(next - bottom(&intro), 26.0, "under the intro")?,
                    None if name == "Create step 4" => {}
                    None => return Err("nothing under the intro".to_owned()),
                }
```

`focused`: the candidate's tie-break as it stands in the worktree.
