# D24-E35 + E31 build STOP 1: ruling

STOP: `design/agent-reports/d24-e35-e31-build-stop-1.md` (branch `build/d24-e35-e31`, 64fb6c4).
Decider: Opus, medium effort.

## Ruling: (A)

Each S2 row (and each S3 row, by R-5) takes its measures (order, looks, icons, the note) at
1440 x 2400 as the plan writes them. It then runs R-5's `check_blocks` closed and again open on
`app_with`'s own 1440 x 40000 window, which is the window the tour
(`round_screens_selectable_blocks`) uses for `check_blocks`. Read the plan's S2/S3 header
"each row at 1440 x 2400, and through `check_blocks` closed and open" this way: 2400 for the
measures, and the tour's window for the blocks check. The plan text is not changed. This ruling
is the reading, and the `RED(S2)` commit message cites it.

This does not change anything the holder sees: only a test's window size changes. It does not
need Brian.

## Exact text for the builder

Replace `blocks_closed_and_open` in `crates/mr-gui/tests/round_screens.rs` with:

```rust
/// R-5 (build STOP 1 ruling): `check_blocks` closed and open on `app_with`'s
/// 1440 x 40000 window, the tour's, so that no block is below the window; the
/// row's measures stay at 1440 x 2400. Each row calls this last, after its
/// measures.
fn blocks_closed_and_open(name: &str, app: &AppWindow, failures: &mut Vec<String>) {
    app.window()
        .set_size(slint::LogicalSize::new(1440.0, 40000.0));
    pump_once();
    check_blocks(&format!("{name}, closed"), app, failures);
    open_all_details(app);
    check_blocks(&format!("{name}, open"), app, failures);
}
```

Binding rules:
- In every S2 and S3 on-screen row, `blocks_closed_and_open` is the last call before the row's
  `failures` assertion. No measure is taken after it, because the window is 40000 from then on.
- The rows, their named mutants and the TRACE rows do not change. No row is added or dropped.

## Why

- **No block is left unchecked.** At 2400 the testing backend leaves out of the accessibility
  tree whatever lies below the window, so place 5 "both open" cannot pass with any
  implementation. At 40000 every block is in the tree. `check_blocks` compares the screen with
  `expected_blocks`, which comes from the bridge state, not the window. So a bigger window can
  only add blocks that the check sees. It cannot hide one.
- **Every row can still fail on its named mutant.** Each mutant in the STOP's table fails on a
  measure taken at 2400, which (A) leaves alone. (note-block) also shows up in `check_blocks`,
  and it still does at 40000.
- **It matches the existing tour.** The tour runs `check_blocks` on `app_with`'s 1440 x 40000
  window. R-1 measures on that same window.
- **(B)** gives the same coverage with two forms of one helper. That adds a per-place choice
  with nothing to gain from it. **(C)** never checks the "both open" state the row names
  (Minted's `create-warning` ×4 together with `create-refused-warning` ×2). So C weakens the
  row instead of fixing how it is measured.

## Verified independently (fresh worktree `rw-stop1-decide` at 64fb6c4 + `s2-wip.patch`)

I added a temporary diagnostic to `blocks_closed_and_open` (not committed) and ran
`cargo nextest run --locked -p mr-gui -E 'test(/warnings_on_screen$/)'`:

| Row | at 2400, open | after resize to 40000 + open_all | `check_blocks` at 40000 |
|---|---|---|---|
| place 1 | 6 = 6 | 6 = 6 | 0 failures |
| place 3 | 6 = 6 | 6 = 6 | 0 failures |
| place 5 | 16 on screen, inventory 20; only the upper "Hide details" (y = 1420) is in the tree | 22 = 22; "Hide details" at y = 1420 and y = 11592 | 0 failures |

At 40000, with only the upper disclosure open, the lower "Show details" is at y = 11589. It is
absent at 2400, which confirms the STOP's mechanism. Two of the STOP's numbers are off, and
neither changes the ruling:
- It says the lower disclosure is at y = 11448. I measured y = 11589 for the button.
- It says 16 blocks against an inventory of 18, with two missing. I found 16 against 20, with
  four missing: `create-refused-mint-lead`, `create-refused-lead` and `create-refused-warning`
  ×2.

The resume should not repeat the STOP's two numbers.
