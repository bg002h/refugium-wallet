wd-fix-xvfb-stale-locks: 0C/0I/5M/5N

# Whole-diff review r1: PR #44 (Xvfb harness: reclaim stale locks, SIGTERM)

Reviewer: Opus, medium. Code head 09ed5ca, base origin/main (f282255). Diff: crates/mr-gui/tests/xvfb.rs only.
Method: read the whole diff; baseline and 7 mutations each run once through `nix develop .#xvfb -c scripts/xvfb-tests.sh` on a scratch copy (git archive of 09ed5ca), own CARGO_TARGET_DIR; one direct Xvfb probe on a free number (:630, no -displayfd). Logs: /scratch/code/shibboleth/review-xvfb-mut/*.log, /scratch/code/shibboleth/review-xvfb-base.log.

## Answer to the one question

- Live lock/socket: no realistic path. The only ways the harness can touch a live server's files are sub-millisecond TOCTOU windows that need a concurrent X server start on the same number plus a scheduler stall (M1 below). Persistent loss of a live lock needs a third creator inside the rename-to-hard_link window. Xvfb's own LockServer has the same race class (it reads, kill(pid,0), then unlinks with no re-check), so the harness is not worse than X itself. Live pids, unparsable/empty/0/-1 locks and lone sockets are all skipped, and none of them is ever written.
- CI unable to start: no. Dead-pid pairs are reclaimed (mutation M1 below fails test (a) with "no Xvfb display could be started"). After SIGTERM, Xvfb removes its own lock and socket (builder's SIGKILL mutation; my probe also left nothing).
- Leaks: every Drop/panic/early-return path inside start_scan and in the tests drops `Xvfb`, which runs stop() (SIGTERM, then 5 s, then SIGKILL, then reap). panic=abort is set only for the release profile. What remains is a test process that is SIGKILLed or aborts (M4 below). That was there before this PR.
- Tests that cannot fail: none is vacuous in this environment. Several branches have no test (M2, N3; the recheck and put-back cannot be tested).

Baseline: 8 tests run: 8 passed. /tmp after all runs: no new lock, socket or `.reclaim-*` file. The runs reclaimed 35 earlier dead-pid locks and their sockets, all at numbers of 118 or above.

Mutations (each a single change in claim/pid_is_gone):
| # | mutation | result |
|---|---|---|
| M1 | dead-pid lock treated as skip | KILLED: (a) "no Xvfb display could be started" |
| M2 | pid_is_gone = any kill error (EPERM counts as gone) | SURVIVED 8/8 |
| M3 | no lock => try even with a lone socket | KILLED: (c) "lone socket: the harness used a held number" |
| M4 | no re-check after the rename | SURVIVED (race-only, expected) |
| M5 | stale socket not removed | SURVIVED (Xvfb replaces it itself) |
| M6 | `pid <= 0` guard removed | SURVIVED (kill(0,0) and kill(-1,0) succeed, so these are skipped anyway) |
| M7 | no hard_link put-back | SURVIVED (race-only, expected) |

## Critical / Important

None.

## Minor

- M1 claim(): removing the files is redundant, and it is the only source of new races. Probe: a dead-pid lock plus a plain-file socket at :630, then `Xvfb :630` started, took the number (lock rewritten with its own pid, socket replaced) and removed both on SIGTERM. Mutation M5 survives for the same reason. The remaining windows: (i) a live server's lock made after the read is renamed aside, and it is lost if someone else links a lock in before the hard_link; (ii) remove_file(socket) runs after the lock path is already empty, so it can unlink a socket that a new server just bound. Both need a concurrent start on the same n and a stall. Possible fix (it would need Brian to amend ruling C): for a dead-pid lock, return true and touch nothing, and let Xvfb's LockServer reclaim it.
- M2 The EPERM rule in ruling C has no test: the `r == -1` mutation passes 8/8. Add a case to (b): a lock naming pid 1 (EPERM for non-root; skip it when euid is 0), which must be kept and skipped.
- M3 Test (a) never asserts that the display it got was one of the stale numbers. With 20 numbers of slack, a parallel xvfb test that frees a number lets it pass without reclaiming anything. Fix: assert that `n` is in `planted.made` or was already stale.
- M4 If a test process is SIGKILLed or aborts (for example a CI cancel that SIGKILLs, or a stack overflow), its Xvfb is orphaned, stays alive, and holds its number for good. That lock names a live pid, so it is never reclaimed. Pre-existing. A fix is prctl(PR_SET_PDEATHSIG, SIGTERM) in a pre_exec.
- M5 pid_is_gone does not see pid namespaces. Where /tmp is shared with a container running an X server, that server's lock pid can be ESRCH on the host, and the harness deletes its lock and socket. X's own LockServer has the same blind spot. Document it, or accept it.

## Nit

- N1 stop(): if try_wait returns Err, the function returns without signalling or reaping.
- N2 If the process dies between the rename and remove_file(aside), it leaves `/tmp/.X<n>-lock.reclaim-<pid>` behind.
- N3 The `pid <= 0` guard is untested (M6 survives). It is harmless.
- N4 fbdir is shared across numbers and across start_scan calls in one Sandbox (the (c) loop). An Xvfb that lost the race can be reported ready if another server's socket exists and an old Xvfb_screen0 header is still there. Pre-existing. The tests that are affected do not depend on it.
- N5 Planted::drop reads the lock and then unlinks the socket. A parallel (non-flocked) xvfb test's server that takes that number between those two calls can lose its socket. Test-only, microsecond window.
