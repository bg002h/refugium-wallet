wd-fix-xvfb-stale-locks-r3: 0C/0I/1M/0N

# PR #44 fold 2 review r3 (fold-scoped): 801992d..7447513

Reviewer: Opus, medium effort. Head fef3402 (code 7447513). Scratch copy via `git archive 7447513` under
/scratch/code/shibboleth/review-xvfb3-target (removed at the end); the worktree was not touched.

## Answer to the one question

- **Can the test still fail for the defect?** Yes. The 20 tolerated numbers cannot be free numbers. A
  number with no lock and no socket at precondition time is planted by `stale.plant` (`create_new`), so it
  counts as covered. An uncovered number is one that holds something `plant` refuses and that is not a
  dead-pid lock: a live server's lock, an unparsable lock, a lone socket, or a lock caught mid-rename by a
  parallel `claim`. Mutation A's `plant_last` (no `claim`) cannot plant on any of those either. So the
  tolerance itself admits no vacuous pass. The only path to one is a number that becomes free after the
  loop has passed it (M1).
- **Mutation A, verified here.** Scratch copy with `.find(|&n| planted.plant(n, lock, true))`, full
  `scripts/xvfb-tests.sh`: 8 passed, 1 failed. The failure is `plant_last_reclaims_a_stale_number_when_every_number_is_taken`,
  panicked at xvfb.rs:789:10 ("no free display number to plant on"). That is RED, as the fold report says.
- **Flake.** r2's I1 is gone. A number that a parallel `claim` takes from this test after planting was
  already counted when it was planted. One that a parallel `claim` has mid-rename is absorbed by the 20-number
  slack, the same slack the sibling `starts_past_stale_locks...` test has used without a flake. No new
  strict assertion was added. Unmodified 7447513 passed 3 of 3 full script runs here (9/9 each), on top of
  the fold's 10 of 10.

## Minor

- **M1 (mostly pre-existing; the fold widens it slightly).** If a parallel test's server exits, or its
  `claim` removes a dead pair and then its Xvfb loses the number, between the precondition and the two
  `plant_last` calls, that number is free. Mutation A would then succeed on it without reclaiming. A vacuous
  pass needs two such free numbers (`n` and `m`) in this pid's range within a window of milliseconds. The
  strict loop before the fold had the same post-check window. The fold adds only numbers freed during the
  loop, which used to fail as a flake and now pass. The test filtered alone, or in any run without that
  timing, always catches the defect. A direct check (that `n` is one of `stale.made`) would close this, but it
  would bring back a flake under the real code.

r2 M1 and r1's deferred Minors: the fold did not raise any of them to C or I.
