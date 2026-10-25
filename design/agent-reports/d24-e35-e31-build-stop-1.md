# D24-E35 + E31 build: STOP 1 (S2 RED, the "both open" blocks check at 1440 x 2400)

Branch `build/d24-e35-e31` (draft PR #60), head at the STOP: S1 GREEN (`3f47105`).
S0 and S1 are closed (RED and GREEN pushed, each GREEN with its full gate green).
S2 is written but not committed: the STOP is on its RED rows' form.

## The point the plan leaves open

Plan S2: "RED, `crates/mr-gui/tests/round_screens.rs` (each row at 1440 x 2400, and
through `check_blocks` closed and open, R-5)", and row
`create_remint_refused_warnings_on_screen`: "`check_blocks` with both \"Show details\"
closed and both open (`create-warning` ×4, `create-refused-warning` ×2)". R-5: each on-screen
row of S2 and S3 runs `check_blocks(<row name>, &app, &mut failures)` with its "Show
details" closed and again open.

Measured (this tree, S2 GREEN code applied, uncommitted): on the place 5 window (the
`--same-seed` fixture minted at a tip of height 100, its re-Mint refused), with both
disclosures open the Minted panel is about 10,000 px tall: the upper "Hide details" is at
y = 1375 and the lower (under "This Mint was refused") at y = 11448, with the step's action
bar at y = 32934 on a 40000 px window. At 1440 x 2400 everything below the window is not
in the testing backend's accessibility tree, so `check_blocks` cannot see "This Mint was
refused"'s blocks and fails:

```
place 5, open: blocks [16 blocks], the inventory's [18]
  missing on screen: create-refused-mint-lead "mr refused to mint this card. One seed fills
  Key 1 of 3 and Key 2 of 3, …", create-refused-lead "mr: seats @0 and @1 hold one seed …"
```

(and `open_all_details` cannot reach the lower "Show details" either: once the upper opens,
the lower button is below the window, so only the Minted panel opens). Places 1 and 3 fit:
their closed and open checks pass at 1440 x 2400, and so does place 5's closed check.

So the row as written (1440 x 2400 AND both open) cannot pass with any implementation: a
stated layout assumption that differs from the measured layout (plan "Implementer protocol"
STOP list). Not a guess I may make.

## Options

- **(A, recommended)** The three S2 rows (and S3's two, by R-5) measure their order, looks,
  icon and note at 1440 x 2400 as written, and run R-5's `check_blocks` closed and open on
  `app_with`'s own 1440 x 40000 window (the window `round_screens_selectable_blocks`'s tour
  runs `check_blocks` on; R-1 names it "no page scrolls"): the shared helper
  `blocks_closed_and_open` sets the window to 1440 x 40000 and pumps once before the closed
  check. Measured with S2 GREEN: all three S2 rows pass; every S2 build mutant fails its row
  (below).
- (B) Only place 5's row moves to 1440 x 40000 for `check_blocks`; places 1 and 3 stay at
  2400 throughout (both pass at 2400). Same coverage, two forms.
- (C) Place 5 opens one disclosure at a time (upper open with lower closed, then upper closed
  with lower open), each checked at 2400. Departs from the row's "both open".

## Evidence: S2 with option (A), everything else as the plan writes it

S2 filter (6 rows) with S2 GREEN code and (A): 6 passed. At RED (stubs: `CrWarning`, the
bridge properties unset, `CreateBridge.warnings: [CrWarning]` mapped `w.text`):
`round_blocks_keep_their_look` fails ("no `create-path-warning := ` in round/create.slint",
and the shown and refused ids), the three on-screen rows fail ("place 1 W1: no block
\"warning: tip height 100 …\"", "place 1: the bridge's tip-note is \"\"", …),
`round_screens_selectable_blocks` and `create_minted_warnings_on_screen` pass (rewrites that
follow the type change).

S2 build mutants (scratch, each alone, (A) in place, rows = the three on-screen rows):

| Mutant | Row that fails | Failing assertion |
|---|---|---|
| path repeater after its `DetailsButton` | `create_step3_warnings_on_screen` | "place 1: the note (Some(826.6)) not above Show details (Some(680.6))" |
| shown repeater after its `DetailsButton` | `create_refused_warnings_on_screen` | "place 3: the note (Some(1052.0)) not above Show details (Some(910.0))" |
| refused repeater after its `DetailsButton` | `create_remint_refused_warnings_on_screen` | "This Mint was refused: the note (Some(2038.4)) not above Show details (Some(1896.4))" |
| `if w.note:` dropped at `create-path-tip-note` | `create_step3_warnings_on_screen` | "place 1: 2 tip notes, not 1" |
| `create-shown-tip-note` a `SelectableText` | `create_refused_warnings_on_screen` | "place 3: the note's look: \"In Refugium the tip comes from …\"" (and the note becomes a block in `check_blocks`) |
| `path-warnings` set only in path state 2 | `create_step3_warnings_on_screen` | "place 1 W1: no block \"warning: tip height 100 …\"" |
| `create-minted-tip-note` `if true:` | `create_remint_refused_warnings_on_screen` | "Minted: 4 tip notes, not 1" |

## State for the resume

- Worktree `/scratch/code/shibboleth/rw-build-d24-e35-e31`, uncommitted: S2's RED rows
  and rewrites (plan's form, 2400 throughout), S2's GREEN code (`create.slint` repeaters,
  `warning_rows`, `tip-note`), the e35 check's three row flips. The same as a patch:
  `/scratch/code/shibboleth/rw-build-d24-e35-e31-logs/s2-wip.patch` (against `3f47105`).
- On a ruling the resume splits it into `RED(S2)` (the rows, the stubs) and `GREEN(S2)`, with
  the ruling's form in the RED commit.
- Nothing else is open: S3 and S4 have not started. xdotool from the flake's locked nixpkgs
  builds here (`/nix/store/hb8zd1rp98jychmdvl7iinr76mkdbsis-xdotool-4.20260303.1`), so S4's
  Xvfb rows can run locally.
