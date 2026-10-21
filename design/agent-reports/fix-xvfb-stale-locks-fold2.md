# PR #44 fold 2 (code head 7447513)

Folds only r2's I1 (`whole-diff-fix-xvfb-stale-locks-r2.md`). Not folded: r2 M1 and every r1 Minor.

## Change
`plant_last_reclaims_a_stale_number_when_every_number_is_taken` (crates/mr-gui/tests/xvfb.rs): the strict
"every number has a lock" loop is replaced by the sibling's tolerance. A number counts as covered if this test
planted it or its lock names a dead pid (`already_stale`); the test requires `covered >= SCAN - 20`, as
`starts_past_stale_locks_and_leaves_no_lock_or_socket_of_its_own` does. No other line changed.

## Mutation A (scratch copy /scratch/code/shibboleth/rw-fix-xvfb-fold2-mut, worktree untouched)
`plant_last` reverted to `.find(|&n| planted.plant(n, lock, true))` with the folded test. Log: fold2/mutA.log.

    FAIL mr-gui::xvfb plant_last_reclaims_a_stale_number_when_every_number_is_taken
    panicked at crates/mr-gui/tests/xvfb.rs:789:10:
    no free display number to plant on

## Flake check
`scripts/xvfb-tests.sh` full, 10 runs (fold2/run-1..10.log): 10 of 10 exit 0, each "9 tests run: 9 passed".
/tmp: `/tmp/.X0-lock` and `/tmp/.X11-unix/X0_` unchanged (inode, size, mtime). Every lock/socket for a number
< 40 identical before and after (fold2/low-before.txt, low-after.txt; diff empty). Total locks 144 -> 118:
the harness's `claim` reclaiming dead-pid pairs, as designed. No `.reclaim-*` leftovers.

## Gate (each once, logs under fold2/)
- fmt: exit 0
- nextest --locked --workspace --all-targets --no-fail-fast: 527 passed, 9 skipped (the ignored xvfb rows, run above)
- doctest: exit 0
- clippy -D warnings: exit 0; clippy --target x86_64-pc-windows-gnu -D warnings: exit 0
  (the only "warning" line in each log is nix's "Git tree is dirty", from running before the commit)
- scripts/deny.sh --self-test, scripts/codec-check.sh and --self-test, scripts/check-unwrap-deny.sh: exit 0
Not run: the `windows` job (needs Windows) and `regtest` (needs Core); untouched.
