# Fix fold 1: Xvfb stale locks, `plant_last` (PR 44, branch fix/xvfb-stale-locks)

Base head c576d84; code head 801992d. Author: Sonnet 5.5.

## Defect
CI run 39649839288, job "real windows (Xvfb)": a runner with stale dead-pid
`/tmp/.X<n>-lock` + `/tmp/.X11-unix/X<n>` pairs on every number of the scan made
`plant_last` (tests `a_lock_naming_a_live_process_is_kept_and_its_number_skipped`,
`an_unparsable_lock_or_a_lone_socket_is_kept_and_its_number_skipped`) panic
"no free display number to plant on" (xvfb.rs:785). `plant_last` planted only on
numbers with no files.

## Fix
`plant_last` (the only planting helper with that rule) now finds the last number
for which `claim(n) && planted.plant(n, lock, true)`. `claim` is the harness's
own reclaim (dead pid = parses, positive, kill(pid,0) is ESRCH); no copy of the
logic. Live/unknown locks and lone sockets are skipped untouched. The flock
serialisation (`one_at_a_time`) is unchanged.

## RED (on c576d84 plus the new test only)
New test `plant_last_reclaims_a_stale_number_when_every_number_is_taken`: fills
every number of this process's scan with a dead-pid pair (`Planted` guard
removes them on any path), asserts every number has a lock, then calls
`plant_last` with a live lock and with a lone socket.

    FAIL mr-gui::xvfb plant_last_reclaims_a_stale_number_when_every_number_is_taken
    thread ... panicked at crates/mr-gui/tests/xvfb.rs:785:10:
    no free display number to plant on

(log: rw-fix-xvfb-logs/fold1/red.log)

## GREEN
`scripts/xvfb-tests.sh` (via `nix develop .#xvfb`): 9 tests run: 9 passed,
including the new test and both tests named above.

/tmp check (before/after listings in fold1/tmp-before.txt, tmp-after.txt):
`/tmp/.X0-lock` and `/tmp/.X11-unix/X0_` unchanged (mtime 2026-10-17 17:04:57);
no file for a number < 40 changed. The only differences are the removal of
`/tmp/.X440-lock` and `X440`, a dead-pid pair left by an earlier session's
killed run, reclaimed by the harness's `claim` as designed, and the directories'
mtimes.

## Gate (logs under rw-fix-xvfb-logs/fold1/, each run once)
- fmt `cargo fmt --all --check`: exit 0
- nextest `--locked --workspace --all-targets --no-fail-fast`: 527 passed, 9 skipped (the 9 are the ignored xvfb rows, run above)
- doctest `cargo test --locked --workspace --doc`: exit 0
- clippy `-D warnings`: exit 0
- clippy `--target x86_64-pc-windows-gnu -D warnings`: exit 0
- `scripts/deny.sh --self-test`: exit 0
- `scripts/codec-check.sh` and `--self-test`: exit 0
- `scripts/check-unwrap-deny.sh`: exit 0
Not run here: the `windows` job (needs a Windows host) and `regtest` (needs
Core binaries); the change touches neither.
