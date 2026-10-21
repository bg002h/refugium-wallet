# fix-xvfb-displayfd build report

PR: https://github.com/bg002h/refugium-wallet/pull/43 (draft). Branch fix/xvfb-displayfd, code head eb8a4db (off origin/main f282255).
Change: crates/mr-gui/tests/xvfb.rs only. Logs: /scratch/code/shibboleth/rw-fix-xvfb-logs/.

## STOPs / things Brian must decide (read first)

1. **Premise of the ruling is wrong for the pinned Xvfb.** xorg-server 21.1.24
   ignores lock files under `-displayfd`: it does not check, remove or write
   /tmp/.X<n>-lock. It takes the first display whose abstract and path sockets
   it can bind. Measured in a private /tmp (exp.sh in the logs dir): stale locks
   for 0..9 plus a live lock on 10 gave display 0, and every lock file was
   unchanged before and after SIGTERM. Consequences:
   - The fix still cures the CI failure (stale locks and sockets no longer block).
   - Test step 3's "its own /tmp/.X<n>-lock is gone" cannot hold (no own lock
     exists; the pre-created stale one stays). I changed the assertion to: after
     drop, the socket is gone, and the lock file is either absent or exactly the
     stale one the test wrote. Test renamed
     `starts_past_stale_locks_and_leaves_no_lock_or_socket_of_its_own`. Overruling
     this is a one-line edit.
2. **Hazard on a desktop box: -displayfd Xvfb can hijack a live :0.** It does not
   consult lock files, and Hyprland's Xwayland listens on the path socket only,
   so Xvfb took :0 and unlinked /tmp/.X11-unix/X0. This happened on Brian's
   machine (13764k or this box) during my local runs: **/tmp/.X11-unix/X0 is now
   missing** (X0_ remains; Xwayland pid 2152 and Hyprland still hold the
   listening fds). New X11 clients may fail to connect to :0 until it is restored.
   Restore attempt `ln -s X0_ /tmp/.X11-unix/X0` was refused by the permission
   classifier, so it is NOT done; Brian may run it himself, or restart the
   session. CI VMs are headless, so CI is unaffected. Recommendation: on a
   desktop host run scripts/xvfb-tests.sh inside a private /tmp (I used
   `unshare -Urm bash -c 'mount -t tmpfs tmpfs /tmp && scripts/xvfb-tests.sh'`);
   or decide whether the harness should refuse a display number whose
   /tmp/.X<n>-lock names a live pid.
3. Not run locally: windows job (needs the Windows VM; its clippy step is the
   linux job's windows-gnu clippy, run), G-13 job (needs /var/lib/refugium-g13-build,
   an admin-made dir that does not exist on this box; the change is a test file,
   not in the shipped binary).

## RED (old harness, final test)

red-final.log: `FAIL [0.006s] mr-gui::xvfb starts_past_stale_locks_and_leaves_no_lock_or_socket_of_its_own`
`panicked at crates/mr-gui/tests/xvfb.rs:99:9: no Xvfb display could be started`
(the first, pre-adaptation version of the test failed identically: red.log).

## GREEN

green-xvfb.log (scripts/xvfb-tests.sh via `nix develop .#xvfb`, private /tmp):
`Summary [15.440s] 6 tests run: 6 passed, 0 skipped`.
Implementation: pipe2(O_CLOEXEC), CLOEXEC cleared on the write end only in
pre_exec, `-displayfd <fd>`, poll+read with 10 s timeout, parent closes its write
end, readiness check kept; Drop and every panic path stop Xvfb with SIGTERM, wait
5 s, then SIGKILL. libc 0.2 was already a mr-gui dependency (no new crate).
Panic messages: "no Xvfb display could be started: ..." with the exit status.

## Gate (every log under the logs dir; each run once)

- fmt: exit 0. clippy -D warnings: exit 0. clippy windows-gnu: exit 0.
- nextest workspace all-targets --no-fail-fast: `527 tests run: 527 passed (1 slow), 6 skipped` (the 6 skipped are the xvfb tests, run by the xvfb script above).
- doc tests: all `ok` (0 tests).
- deny.sh --self-test, codec-check.sh, codec-check.sh --self-test, check-unwrap-deny.sh: all exit 0 (gate-summary.txt).
- regtest job: Core 31.1 `16 of 16 rows passed`, Core 26.0 `3 of 3 rows passed`, test-regtest clippy exit 0, release-graph check exit 0, Cargo.toml grep none.
- xvfb job: see GREEN.
