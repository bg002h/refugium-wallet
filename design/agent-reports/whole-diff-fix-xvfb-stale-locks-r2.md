wd-fix-xvfb-stale-locks-r2: 0C/1I/1M/0N

# PR #44 fold 1 review r2 (fold-scoped): c576d84..801992d

Reviewer: Opus, medium effort. Head ebc9633 (code 801992d). Scratch copy via `git archive 801992d`
under /scratch/code/shibboleth/review-xvfb2-target (removed at the end); the worktree was not touched.

## Answer to the one question

- Do stale pairs block the tests? No. `plant_last` now runs each number through the harness's own `claim`
  before `plant`. Mutation A below shows the new test is a real RED.
- Is a live or unknown lock ever removed? Not on `plant_last`'s path. `claim` removes only a lock whose pid
  parses, is positive and gets ESRCH. A free number returns true and nothing is touched. A live, EPERM,
  unparsable, empty or unreadable lock, or a lone socket, returns false and nothing is touched. `plant` uses
  `create_new`, so it never overwrites.
- Can the "kept and skipped" tests pass vacuously? No. The planted number `n` is the first one
  `start_scan(n, 50)` tries, and mutation C shows the lone-socket rule is enforced.
- The fold does add a flaky assertion (I1).

## Important

**I1 (caused by the fold): the new test's "every number has a lock" assertion races the parallel xvfb tests,
so the CI xvfb job fails intermittently.** It failed 1 time in 5 full runs of `scripts/xvfb-tests.sh` on
unmodified 801992d:

    FAIL [0.011s] (1/9) mr-gui::xvfb plant_last_reclaims_a_stale_number_when_every_number_is_taken
    panicked at crates/mr-gui/tests/xvfb.rs:809:9:
    number 434 has no lock: the scan is not full

- **Cause.** nextest runs the 9 xvfb tests as concurrent processes. Their scans overlap, since each one is
  `40 + pid%400 .. +200`. `one_at_a_time` serialises only the four stale-lock tests. Ordinary tests
  (`a_real_session_writes_nothing` and others) call `Xvfb::start` → `claim` at the same moment. `claim`
  reclaims one of the dead pairs this test has just planted and removes its lock. Xvfb has not yet written its
  own lock. The loop at xvfb.rs:806-811 then sees a number with no lock.
- **Precedent.** The pre-existing `starts_past_stale_locks...` test tolerates exactly this
  (`covered >= SCAN - 20`, counting `already_stale`). The new test asserts all 200 numbers strictly.
- **Likelihood test.** The failure is closed: no false PASS. But the printed CI command `scripts/xvfb-tests.sh`
  fails as printed under ordinary conditions, so this is not Minor.
- **Fix direction.** Drop the strict fullness loop, or make it tolerant like the sibling test. Mutation A
  already proves the RED: on the old code, a scan with every number taken panics in `plant_last`. Another
  option is to check fullness only as a precondition, retrying or skipping the assert for numbers a parallel
  server took (that is, a lock that is no longer the planted dead text). The test must not fail on that.

## Minor

- **M1 (pre-existing mechanism in `Planted::drop`; the fold widens exposure, does not cause it).** `drop`
  reads the lock and, if it is absent, removes the lock and socket paths. A parallel harness can claim a
  planted dead number and its Xvfb can create a lock or socket between that read and the removal. `drop` then
  deletes a live server's lock or socket. The window is microseconds. The new test plants on all 200 numbers
  while the non-serialised tests run, so it adds a second test exposed to this. The worst effect seen is that
  the other test's start times out on that number and moves to the next one.

## Mutations (scratch copy; the four stale-lock tests filtered via `scripts/xvfb-tests.sh -E ...`)

| id | change | result |
|---|---|---|
| A | revert the fold (`find(\|&n\| planted.plant(..))`) | new test FAIL at :789 "no free display number" (RED confirmed). The other 3 pass: this host's 168 stale pairs did not fill the pid's range |
| B | `plant_last` removes any lock and socket unconditionally instead of `claim` | new test FAIL at :822 (`assert_ne!(m, n)`): removing a live lock is caught |
| C | `claim` reclaims a lone socket | `an_unparsable_lock_or_a_lone_socket...` FAIL at :867 |
| D | `plant_last` also admits lockless lone-socket numbers | all pass. This mutant is equivalent: `plant`'s `create_new` on the socket refuses, so nothing changes |

Baseline: 9/9. Repeats: 4 more full runs gave 3 at 9/9 and 1 at 8/9 (I1).
`/tmp/.X0-lock` and `/tmp/.X11-unix/X0_`: inode, mtime and size are the same before and after all runs.
No `.reclaim-*` files were left behind. The stale lock count fell from 168 to 144, which is the harness's own
`claim` reclaiming dead pairs, as designed.

r1's deferred M1-M5/N1-N5: the fold did not raise any of them to C or I.
