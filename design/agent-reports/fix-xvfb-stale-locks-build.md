# fix-xvfb-stale-locks build report

PR: https://github.com/bg002h/refugium-wallet/pull/44 (draft). Branch fix/xvfb-stale-locks, off origin/main f282255; code head 09ed5ca (this report is the next commit). PR #43 closed with the requested comment, branch fix/xvfb-displayfd kept.
Change: crates/mr-gui/tests/xvfb.rs only. libc 0.2 was already a mr-gui dependency (no new crate). Logs: /scratch/code/shibboleth/rw-fix-xvfb-logs/c/.
Note: the repo has no CLAUDE.md on origin/main (only .claude/settings.json); I followed the task brief and the parent CLAUDE.md files.

## STOPs

None. Two implementation details beyond the brief, both inside "reclaim a dead-pid lock":
1. The reclaim moves the lock aside with rename (atomic), re-reads it, and removes it only if it still holds the stale text; otherwise it hard-links it back and skips the number. Without this, two processes that both read the same stale lock could delete the live lock the winner's Xvfb had just made.
2. The new stale-lock tests take a flock for their whole run and plant from the far end of the scan. Without it they raced each other (see "Race found" below).

## What changed

- claim(n): free number (no lock, no socket) -> try; lock pid positive and kill(pid,0)=ESRCH -> reclaim, try; every other case (live, EPERM, empty, unparsable, 0, -1, unreadable, lone socket) -> skip, remove nothing. Range unchanged (40 + pid % 400, 200 numbers). The "lost a race, try next" path is kept.
- Xvfb::stop: SIGTERM, wait up to 5 s, SIGKILL; used by Drop (so every early exit and panic). Not signalled if already reaped.
- Tests (all `#[ignore]`, run by scripts/xvfb-tests.sh): starts_past_stale_locks_and_leaves_no_lock_or_socket_of_its_own (a), a_lock_naming_a_live_process_is_kept_and_its_number_skipped (b, the test's own pid), an_unparsable_lock_or_a_lone_socket_is_kept_and_its_number_skipped (c: "not-a-pid", empty, "0", "-1", lone socket). Dead pid = a spawned `true`, waited, asserted ESRCH. A Planted guard removes every pre-created file on drop, leaving a number alone if its lock now holds someone else's text.

## RED (old harness behaviour, final tests)

red.log (new tests with claim() = old skip-if-exists rule and SIGKILL stop; xvfb.rs.red):
`FAIL [0.278s] mr-gui::xvfb starts_past_stale_locks_and_leaves_no_lock_or_socket_of_its_own`
`panicked at crates/mr-gui/tests/xvfb.rs:149:9: no Xvfb display could be started`
Summary: 8 tests run: 7 passed, 1 failed. (b) and (c) pass on the old rule by design: they guard that the new reclaim never removes a live or unknown lock. The SIGTERM half of (a) is proven by mutation: with SIGKILL in stop(), (a) fails with `the stopped server left its lock /tmp/.X309-lock` (mutation-sigkill.log).

## GREEN

xvfb.log (nix develop .#xvfb -c scripts/xvfb-tests.sh): `Summary [15.469s] 8 tests run: 8 passed, 0 skipped`. Also 6 full runs after the flock fix and 3 more at the end, all 8/8.

## Race found while building (fixed in the tests)

Run concurrently, the stale-lock tests failed ("garbage: lock changed"): (a)'s Xvfb took a number the garbage-lock test had just planted, because Xvfb itself replaces an unparsable lock it finds. Fix: flock around the three tests and planting from the far end of the scan. Reproduced before, 9 clean runs after.

## /tmp before/after (this desktop host)

Listings: tmp-before.txt, tmp-after.txt, post3.txt. Before the work: 233 locks, 119 sockets. After the final 3 clean runs of the script: 194 locks, 94 sockets. Compared before vs after: 64 files removed, all stale dead-pid files reclaimed by the harness (pids verified dead); 0 changed, 0 new; nothing for a number < 40 touched; no live-pid lock removed; :0 (/tmp/.X0-lock, X0_) unchanged. The GREEN runs leave no files of their own.
Debris I caused and removed by hand (59 dead-pid lock/socket files): the RED, SIGKILL-mutation and one killed-gate runs ran the old SIGKILL behaviour and leaked pairs, exactly the CI bug. I removed only files that were new since the before-snapshot with a dead pid.

## Gate (logs in c/, each run once; gate-summary.txt all exit 0)

- fmt 0 (after cargo fmt on the new test code); clippy -D warnings 0; clippy windows-gnu 0.
- nextest workspace --all-targets --no-fail-fast: `527 tests run: 527 passed (1 slow), 8 skipped` (the 8 skipped are the xvfb tests, run by the script).
- doc tests: all ok (0 tests). deny.sh --self-test, codec-check.sh, codec-check.sh --self-test, check-unwrap-deny.sh: exit 0.
- xvfb job: 8 of 8 (above).
- regtest job: Core 31.1 `16 of 16 rows passed`, Core 26.0 `3 of 3 rows passed`, test-regtest clippy 0, release-graph check 0, Cargo.toml grep no match. Core dirs were the SHA-256-checked ones get-core.sh fetched for PR 43's gate (reused, not re-downloaded).
- Not run: the windows job (needs the Windows VM; its clippy step is covered by the windows-gnu clippy) and the G-13 job (g13.yml; needs /var/lib/refugium-g13-build, which does not exist here; the change is a test file outside the shipped binary).
