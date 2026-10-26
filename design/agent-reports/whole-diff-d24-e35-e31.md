whole-diff-d24-e35-e31: 0C/1I/3M/0N

# Whole-diff adversarial review: D24-E35 + D24-E31 build (PR #60)

Reviewer: Opus, medium effort. Diff `afbfdce9..4e0ebc7` (code head 71e729c), detached
worktree `/scratch/code/shibboleth/rw-wd-d24-e35-e31`. Brief:
`coordinator/briefs/whole-diff-d24-e35-e31.md`.

## Gate run by the reviewer (each once, captured)

- `nix develop .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast`:
  697 run, 697 passed, 14 skipped (matches the builder).
- `spec-d24-e35-check.py --followups design/FOLLOWUPS.md` and `spec-d24-e31-check.py
  --followups …`: both exit 0, no FAIL line.
- mr-codec rev `eddde265af1b…` is an ancestor of mnemonic-refugium `origin/master` (exit 0);
  `Cargo.lock` changes only mr-codec's `source` line.
- Not re-run (settled by the brief): Xvfb 9/9 and w38 5/5, regtest, CI.

## Verified, no finding

- `modifiers::releases_for` / `resync` / `resync_record` match item 1 exactly (order, macOS
  swap matching Slint's `is_apple_platform` Cmd->Control mapping in `winitwindowadapter.rs`
  L1326, no AltGr, releases only). Slint's `state_update` (`i-slint-core` `input.rs` L415)
  clears only the left/right fields named, so a release of `Alt` leaves `altgr`; a held
  modifier is never released because releases are computed only from bits the report gives
  as up. A double release (delivered release + resync) only re-sets a false field and
  delivers a `KeyReleased` to the focused item; no `key-released` handler exists in
  `crates/mr-gui/ui` (only `key-pressed`), and Slint's `TextInput` release path only calls
  `key-released`.
- Re-entrancy: Slint `take()`s the filter while it runs (`dispatch_winit_window_event`), and
  `resync` dispatches straight to `WindowInner`, never back through winit; `Propagate` always.
- The filter is now installed outside `if notifier.is_err()`, the first-frame branch is
  byte-for-byte the old one under `unsupported &&`; `tests/xvfb.rs` is untouched; both arm
  sites (`child.rs` L209, `message_child.rs` L42) go through it.
- Warning lines: `warning_lines` reads every panel line beginning `warning: ` but the set-end
  line, verbatim; the four repeaters each stand directly before their `DetailsButton` (or
  where `create-warning` stood); `TIP_PREFIXES` covers every tip warning mr-codec eddde265
  prints (`tip.rs` L237, L249, L257, L265). The mr-gui rows compare on-screen text to
  `TIP_W1`/`TIP_W2` on real-mr places 1, 3, 5, so the screen equals what mr printed.
- STOP 1 helper: `check_blocks` compares the accessibility tree with `expected_blocks` (bridge
  state); a 40000 px window can only add tree nodes, and every order/look/note measure stays
  at 2400. No block can be hidden by it. Ruling (A) binds.
- Every-screen row reads `Route::ALL`, and `route_all_is_the_ui_route_enum` ties it to
  `bridge.slint`'s enum both ways with a dedup check; each route asserts it is shown; every
  key's stop is asserted (keys 3 and 4 by equality to stops 2 and 3, the others by
  distinctness).
- Wired rows: screen asserted first, `stop_count >= 3`, every read compared to the label,
  resync record SHIFT then empty; `--no-tests=fail`, and an empty xdotool exits 1, so the CI
  step cannot pass without running the five rows.
- FOLLOWUPS: each `closed (<sha>)` names the GREEN commit the plan's closure table gives
  (b164683 S0; e6b6eb3 S2 items 1-4; c25e44e S3 items 5-7; 65488fe S4 items 1-6), and each
  commit carries its item.

## Important

### I-1 [plan-inherited; build by Opus high] The every-screen row stops Tab-testing any route that shrinks to one stop, and passes

Location: `crates/mr-gui/tests/round_screens.rs`, `w38_tab_form` (the `if n == 1` branch) and
`w38_every_screen_shift_tab_back_one_forward_one`.

Failure scenario: OP-2 (A) carved out "the two one-stop routes, `OpenFromPlates` and
`ReportCompromise` (the stand-in screens)". The row instead exempts *any* route with one stop
whose stop is "Back to start": it returns `"<r>: 1 stop, no Tab order to test"` and the
caller only `eprintln!`s the list, which nextest hides on a pass. If a regression leaves, say,
Send or Node rendering only its "Back to start" button, that route silently leaves the Tab
form and REQUIRED (b)'s ">= 2 focus stops each" is never asserted for it; the row stays green.
That is the "list that can silently shrink" false PASS the brief names, and it is a gate that
cannot fail on the defect it exists for.

Fix text (verified by the reviewer: passes on 4e0ebc7; with `ReportCompromise` removed from
the expected list it fails with `the one-stop routes (OP-2 (A))`). Replace the row's body with:

```rust
    let report: Vec<String> = ViewRoute::ALL.into_iter().map(w38_tab_form).collect();
    eprintln!("{}", report.join("\n"));
    // OP-2 (A): exactly the two stand-in screens have one stop; any other
    // route that shrinks to one stop fails here rather than going untested.
    let one_stop: Vec<&str> = report
        .iter()
        .filter(|l| l.ends_with(": 1 stop, no Tab order to test"))
        .map(String::as_str)
        .collect();
    assert_eq!(
        one_stop,
        [
            "OpenFromPlates: 1 stop, no Tab order to test",
            "ReportCompromise: 1 stop, no Tab order to test",
        ],
        "the one-stop routes (OP-2 (A))"
    );
```

## Minor (one line each)

- M-1: No row arms the product filter with `ui_child = true` or on `MessageWindow` (the wired
  rows pass `false` on `AppWindow`), so a filter that called `resync` only when `!ui_child`
  would pass every row; conditions: a mutant keyed on `ui_child`, never seen in review.
- M-2: `open_all_details` loops forever if a "Show details" press does not open its panel
  (a hang, not a false PASS; nextest has no default timeout); bound the loop by the count of
  closed buttons found first.
- M-3: §5.5 "a report that agrees with Refugium's state changes nothing … no text changes, no
  control acts" is pinned only for focus moves (item 5 (e)); the redundant `KeyReleased`
  delivered to a focused `TextInput` is unpinned (no app `key-released` handler today).

Design note (ungraded): the headless rows reach `resync` directly, not through the winit
filter; only the four Xvfb rows prove the wiring, so CI's `xvfb` job is the sole guard of item 2.
