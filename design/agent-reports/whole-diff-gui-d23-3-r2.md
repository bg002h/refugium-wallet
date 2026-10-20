wd-d23-3-r2: 0C/0I/2M/0N

# Whole-diff adversarial review r2: GUI lane D23, phase D23-3 (PR #26, build/d23-3)

Reviewer: Opus, independent of the implementer, the STOP decision agent and
the r1 folder. Head 6321491 (code head 6740753), PR diff against the
merge-base with origin/main (82498f9a, after merge 2806bb0). Read-only in the
worktree; builds and mutations ran on a scratch clone at 6321491
(`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-d23-3-target`), both
removed afterwards. CI on the new head was not checked (per the dispatch).

Inputs: r1 report `whole-diff-gui-d23-3.md` (0 C / 3 I / 3 M / 2 N); fold
report `gui-d23-3-r1-fold.md` (commits 70f93ba RED, 4b509bc GREEN, 6740753
FOLLOWUPS).

## Machine checks run

- Baseline at 6321491, through `nix develop .#`:
  `cargo nextest run --locked -p refugium-view -p mr-gui -E 'binary(create_round) | binary(create_round_behaviour)'`:
  65 run, 65 passed (the 63 of r1 plus the two fold rows).
- PR diff scope: `git diff origin/main...HEAD` holds no `refugium-node/src/http.rs`
  or `transport.rs` change; the merged PR #27 is outside this PR's diff.
- Mutations (scratch clone, each reverted, one run each, `--no-fail-fast`):
  - M1, the node change listener never starts the due call (`if false && due`):
    `fold_r1_i3_path_line_once_synced` fails (only it).
  - M2, the window-level `if CreateBridge.close-asking: CloseQuestion { }`
    removed from `shell.slint`: `fold_r1_i2_close_question_on_every_route`,
    `create_close_question_unsaved`, `create_print_button` fail.
  - M3, r1's mutation A (both `Synced` guards removed from `path_call` and
    `path_line`): `create_step3_path_line_waits_for_synced` and
    `create_waits_when_not_synced` fail. I-1 is closed: the row now fails on
    the mutant its Catches cell names.
  - M4, the path result handler never decrements `paths_running`: all 65
    pass (M-1 below).

## Fold closure (r1 I-1 to I-3)

- I-1: closed. The added case (Synced Connect, R1 reply to a Balance read,
  session tip kept, fresh model opens step 3) is the case r1 asked for; M3
  shows it biting.
- I-2: closed. The modal left `CreateScreen` (no second copy remains) and is
  `AppWindow`'s last child, so it draws over every route, including the
  profile-chrome layouts; `Modal`'s full-size `TouchArea` blocks the screen
  under it. The row covers Start and Node, "Go back" keeping route and card,
  and "Close" closing. The controller is unchanged.
- I-3: closed. BOUND is sound: §8.3 Gating ("step 3's path line … also waits
  for a Synced node") and the waiting text itself ("shows once your node is
  synced") admit only a build that calls once Synced; the plan row
  `create_waits_when_not_synced` says the same. `path_call_due` reuses
  `path_call`'s guards (Synced, session tip), adds `current == 3` and no
  held result; the listener runs on every node change (Connect, Retry,
  jobs), whatever the route, with no Core call. A Mint's node changes do not
  trigger it (step 4 is current). FOLLOWUPS M-3 is annotated, the spec
  sentence still owed to the spec thread.

## Critical

None.

## Important

None.

## Minor

- M-1 [build] [fold] No row reaches `paths_running`'s bookkeeping: with the
  result handler's decrement removed (M4) every test passes, though the
  counter then stays above 0 after the session's first path call and the
  I-3 call never fires again. A second-cycle case in
  `fold_r1_i3_path_line_once_synced` (path shown while Synced, step 2
  changed, node not Synced, Continue to step 3, then Synced) would catch it.
- M-2 [build] [fold] The due call is checked only on a node change, not when
  a path result arrives: if a Synced change lands while a stale call (made
  before a later step 1 or 2 change) is still running, the due call is
  skipped and the dropped stale result does not re-check, so step 3 stays
  "(Node: Synced)" waiting until step 2's Continue. Needs a step change
  inside a path call's run plus step 3 reopened while not Synced plus the
  Synced change before the stale result returns; nothing wrong is shown.
  Fix: after the `path_rx` loop, start the call when `path_call_due` and no
  call runs.

## Nit

None.

## Checks with no finding

1. Spec vs code: the fold's two behaviours meet §8.3 Minted (the close
   question on closing Refugium) and §8.3 Gating / "The path for each seat"
   as quoted above. The rest of the phase diff is unchanged since r1 apart
   from the fold; r1's spec checks stand.
2. RED/GREEN honesty: 70f93ba adds only test text; the two new rows fail at
   RED for the reasons the fold report names (I-2 "no close question",
   I-3 the "(Node: Synced)" waiting text), shown by M1 and M2 failing the
   same rows at head; the I-1 extension passes at RED by design, its proof
   being M3.
3. False PASS: M1 to M3 each fail the row the fold names; M4 is M-1.
4. Pins: no dependency change in the fold; Cargo.lock untouched by it.
5. Advice lens: no new text; the close question's text and buttons are
   unchanged, now reachable on every route (r1 I-2's dead close button is
   gone).
6. Readings: the fold adds none beyond the I-3 BOUND decision, checked above.
7. STOPs: no STOP decision changed; none lets a Mint past an mr refusal.
8. `flake.nix`: untouched since r1.

Fold accounting: 0 C / 0 I from the r1 fold (authored by Opus, high); both
Minors come from the fold, none pre-existed. r1's M-1 to M-3 and N-1, N-2
remain as r1 filed them (not re-raised).
