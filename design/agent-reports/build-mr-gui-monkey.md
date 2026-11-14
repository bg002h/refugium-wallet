**⚠ Real findings below: 2 reproducible (a `parley` overflow panic; a UI-thread stall of more than 20 s) and 1 panic seen once that does not replay. All "reported, ungraded"; none fixed.**

# Build report: mr-gui monkey test (crash testing, part 2)

Branch `test/mr-gui-monkey` in `/scratch/cache/wt-rw-monkey`, from `origin/main` be2b1567bb92654bd58e3efecaf5b24337dcba57. Not pushed. Test code only: `crates/mr-gui/tests/monkey.rs` (new), `crates/mr-gui/tests/xvfb.rs` (four ignored rows added), `crates/mr-gui/tests/monkey_findings/*.log` (replay logs of the findings), and a comment in `scripts/xvfb-tests.sh`. No change to `crates/*/src/`, any manifest, `Cargo.lock`, `flake.nix` or `.github/`.

## What was built

### Part (a): `crates/mr-gui/tests/monkey.rs`

- The real `AppWindow` on the headless platform (mock time), installed by `shell::install_round` with the scripted fake node (`ScriptedCore`, the same script the Restore-to-Balance tests use). The one seam swapped is the clipboard: an in-memory one replaces the system clipboard, and the walk process has no DISPLAY, so it can never reach a desktop clipboard or window.
- Every walk is its own process (the test binary re-run at `monkey_walk`), HOME, USERPROFILE, APPDATA, the XDG folders, TMPDIR and the working directory in a fresh folder under `CARGO_TARGET_TMPDIR/monkey-sandbox/`, no DISPLAY, no network (the app only ever sees the fake node). A panic hook (any thread) and a watchdog thread end the process with status 101 and print: why, `seed N action M (prepared state P)`, the action-log path, the replay command, the last 50 actions (each cut at 300 characters), and for a panic its backtrace. The full log is `actions.log`, one action per line, written and flushed before each action runs (so it ends with the failing action).
- Oracle (decided, not widened): a panic anywhere (debug assertions and overflow checks are on in the test profile), one action not returning within 20 s (the action includes the look at the screen after it, where layout runs; the failure line also prints wall and the process's CPU time, so a busy action can be told from a starved machine), resident memory above 2 GiB (`/proc/self/status`, Linux; read every 50 ms by the watchdog).
- Actions, from a seeded splitmix64 generator (no new crate): press (the element's default action) any element in the accessibility tree whose role is interactive, enabled or not, by role, label (or element id) and nth; pointer click (left, right, middle); increment/decrement of sliders and spinboxes; type into any text element, either by setting the value or by clicking the field and typing it key by key; keys Tab, Shift+Tab, Return, Escape, Space, the arrows, Home, End, Page Up/Down, Backspace, Delete, select-all, copy, cut, paste; settle (run the event loop until the jobs and the app's worker threads are idle); advance (mock time and the app clock by 1, 5, 59, 61 or 3600 s, then run the due timers); resize; open profile (the shell's `open-profile` callback); navigate (the shell's `navigate` callback to a route by name). Step, level, route and tab switches come from pressing the controls that offer them (rail, level pills, tabs, sidebar).
- Typed text: the published BIP-39 vectors; the restore set's card, plates, seat checks, key record, digest, a signet address, a PSBT; a valid value with one character changed, dropped or doubled; empty; one character; 100,000 characters; 0, -1, 2^31, 2^32, 2^63, 2^64; control characters, a byte-order mark, right-to-left text, combining marks, emoji. Signet only, nothing secret.
- Replay: `MONKEY_SEED=<n> MONKEY_ACTIONS=<k>` runs one walk; `MONKEY_REPLAY=<log file>` replays a log exactly (the log header carries the seed and the prepared state); `MONKEY_OUT=<dir>` keeps the walk's files there. Both go through the test `monkey_env`.
- Prepared states (seed % 6), because plain pressing cannot supply a valid card, plates, seat checks or a watched setup: 0 the start screen; 1 Restore with the restore set typed, at the Check step; 2 Create with a preset chosen, at step 2; 3 Balance, after a Restore of the set to Watching; 4 the first profile's dashboard; 5 the Node screen.
- Default run (`monkey_default_run`, part of the normal nextest run): 16 fixed seeds (1 to 16) of 2,000 actions, 8 walks at a time, then seed 1 again to assert that the same seed and count give a byte-identical action log, then the coverage floor: every route in `refugium_view::route::Route::ALL` (17) must have been entered, else it fails; it prints the "does NOT cover" line (below). The permanent row `the_same_seed_gives_the_same_action_list` also asserts generator determinism in-process on the fake target and that every log line parses back to the action that wrote it.
- Judgement calls (no product point): (1) `OpenFromPlates` and `Send` are not offered by any control that a walk can press (`OpenFromPlates` is reached only by `navigate`; no walk pressed its way to `Send` from Balance under the scripted node), so the floor counts routes entered by any action, and the report line lists routes entered only through the shell's `navigate` callback. (2) The sandbox's own folder name is replaced by `$HOME` in element names (the Node screen offers a cookie path under HOME), so a log replays from any folder. (3) The default run's walks type 10,000 characters where the long run types 100,000 (finding F2 below: at 100,000 the result depends on machine load; the knob is `DEFAULT_LONG_TEXT` in `monkey.rs`, the fix of F2 sets it back). (4) The first run of the walk found its determinism broken by worker threads whose result landed after a different action under load; `settle` now also waits for the app's `refugium-*` worker threads to end (Linux), and 12 concurrent runs of one seed then gave 12 identical logs.

### Part (b): `crates/mr-gui/tests/xvfb.rs`, four `#[ignore]`d rows, run by `scripts/xvfb-tests.sh` (no change to the script but its header comment)

The debug `mr-gui` launcher (`--software-render`) with its real UI child under Xvfb; a seeded stream of X key and pointer events (key presses, pointer moves with clicks of buttons 1 and 3, scroll, drags, typed text including digits at the limits, RTL, combining marks and emoji) through `xdotool` (XTEST; it is in the flake's `xvfb` shell, so no crate and no workflow change; the app window is given the X input focus first, as the W-38 rows do). 12 s of events per row, about 23 s for the four in parallel.

- `monkey_real_window_clean_sandbox`, `monkey_real_window_read_only_config_folder` (XDG_CONFIG_HOME mode 0555), `monkey_real_window_node_address_nothing_listens` (Tab x5 reaches the Node screen's Port field, then `1`: node address 127.0.0.1:1; the keystroke count was measured in a headless run of this build, and the port is not read back, so if the UI moves the field the walk simply runs on), `monkey_real_window_ui_child_killed_mid_walk` (SIGKILL to the launcher's child halfway).
- Oracle: FAILS if the launcher ends before the walk does or by a signal, with a code other than 0 (a clean session; as `a_real_session_writes_nothing`) or, for the killed child, other than 1 with UI §10.3's crash message printed and drawn exactly in a real window (as `shows_the_message`); if stderr holds "panicked at", "internal error" or `RUST_BACKTRACE`; if a clean-setup run shows a crash or start-failure headline; if a desktop helper ran; or if no `xdotool` run succeeded (an empty walk is a failure, not a pass).
- Not asserted: that nothing is written (a walk may legitimately write).

## Default run and the cannot-fail proofs

Final head, standalone, unloaded (`cargo nextest run --locked -p mr-gui --test monkey -j 8 --no-capture`, file `/scratch/cache/mr-gui-monkey/logs/final-monkey4.txt`):

```
monkey default run: 16 walks x 2000 actions in 45.392719816s; routes entered 17/17
        PASS [  45.401s] (4/7) mr-gui::monkey monkey_default_run
     Summary [  48.009s] 7 tests run: 7 passed, 0 skipped
```

Inside the full workspace suite of the gate (`gate5`, other tests running at once): `PASS [ 56.184s] mr-gui::monkey monkey_default_run` (and 72 s in the `sitting` suite). Under a deliberate load of average 20 to 35 (24 busy loops) it passed twice, in 52 s and 63 s. The same walk code at 100,000-character texts failed the default run under load twice (seeds 2 and 13, finding F2), which is why the default run uses 10,000.

### Proof 1 (permanent rows, in `monkey.rs`), the driver against a fake target

The same `walk` driver and failure path, pointed at a fake target of three plain buttons and one marked control, run as its own process:

- `cannot_fail_a_panic_on_a_marked_control_fails_and_replays`: exit 101, `MONKEY FAIL: panic at crates/mr-gui/tests/monkey.rs:<line>: the marked control was pressed`, `seed 7 action 27 (prepared state 1)`, the last action line `press Button 0 BOOM`; then the log replayed in a second process: exit 101, the same `seed 7 action 27`.
- `cannot_fail_a_control_that_never_returns_trips_the_action_cap` (cap shortened to 700 ms by the row): `MONKEY FAIL: one action did not return within 700ms (wall 701ms, process cpu 0 ms)`, `seed 9 action 13`, last action `press Button 0 HANG`; replayed: the same.
- `cannot_fail_memory_over_the_cap_fails` (an extra row; cap set to 40 MB, the marked control holds 64 MB): `MONKEY FAIL: resident memory 79660 kB is above the cap of 40000 kB`, last action `press Button 0 HOG`.

### Proof 2 (one-off plants), run on the final test code

In-process walk: `panic!("PLANTED monkey proof")` as the first line of the `on_switch_profile` handler in `crates/mr-gui/src/shell.rs`. Default run output (full file `/scratch/cache/mr-gui-monkey/logs/plant2.txt`):

```
MONKEY FAIL: panic at crates/mr-gui/src/shell.rs:81: PLANTED monkey proof
seed 1 action 17 (prepared state 1)
...  (seeds 2, 3, 4 ... fail the same way: actions 43, 5, 2)
```

Replay of seed 4's printed log (`MONKEY_REPLAY=<log> cargo nextest run --locked -p mr-gui --test monkey monkey_env --no-capture`): `MONKEY FAIL: panic at crates/mr-gui/src/shell.rs:81: PLANTED monkey proof` / `seed 4 action 2 (prepared state 4)`, one test run, 0 passed 1 failed. Then `git checkout -- crates/mr-gui/src/shell.rs`; `git status --short` showed no change to that file.

Real-window walk: the same style of plant in `on_switch_profile` (the Back-to-start button the first Tab reaches on the Node screen) on an earlier build of the rows: `monkey_real_window_clean_sandbox` and `monkey_real_window_read_only_config_folder` failed with `the launcher ended in the middle of the walk: ExitStatus(unix_wait_status(256))` and `Refugium stopped unexpectedly. Version 0.1.0-alpha.1, at crates/mr-gui/src/shell.rs:81` (file `/scratch/cache/mr-gui-monkey/logs/plant-xvfb.txt`; the other two rows did not press that control in their 12 s). Restored with `git checkout`. (The first version of the rows passed with the plant in: the key events were not reaching the window until `windowfocus` was added; that is why every batch now refocuses the window, and why an empty walk fails.)

## Coverage reached and the "does NOT cover" line

Over the default run's 16 walks (the printed line, in full):

```
monkey does NOT cover: routes never entered []; routes entered only by the shell's navigate callback, no control press ["OpenFromPlates", "Send"]; steps never shown ["CreateSetup:step 4", "CreateSetup:step 5", "CreateSetup:step 6", "CreateSetup:step 7", "CreateSetup:step 8", "CreateSetup:step 9", "CreateWizard:step 3", "CreateWizard:step 4", "CreateWizard:step 5", "CreateWizard:step 6", "CreateWizard:step 7", "CreateWizard:step 8", "CreateWizard:step 9"]; 950 of 1475 controls seen were never pressed (e.g. ["Button|Add: 2137a84b584e5429 alone, any time", ...]); the Sitting build (feature `sitting`, its own window; not walked); real windows (Xvfb: see the ignored rows of xvfb.rs); a real node (only the scripted fake); the release profile (panic=abort); right answers, texts and layout (crashes only). Starting states: walks start from 6 prepared states chosen by seed % 6 (the start screen; Restore with the restore set typed; Create with a preset chosen; Balance after a Restore to Watching; the first profile's dashboard; the Node screen), because plain pressing cannot supply a valid card, plates or seat checks
```

Floor: all 17 routes of `Route::ALL` entered (the run fails otherwise). Create steps 6 to 9 are disabled in the screen's design (steps 1 to 5 are live), so "never shown" for them is not a gap in the walk; the wizard stand-in's steps 3 to 9 and Create steps 4 and 5 were not reached in 16 x 2,000 actions. Over the 122 completed long-run walks (200 seeds x 5,000 actions, below): 17/17 routes, Create steps 1 to 5, Restore steps 1 to 6, wizard steps 1 to 3; 8,412 distinct controls seen, 2,294 pressed.

## Full local gate

One run of every `ci.yml` job this change can reach, on head `cb781f7` (script outside the repo; output `/scratch/cache/mr-gui-monkey/logs/gate5.txt`; each step's exit code, all 0):

- fmt `cargo fmt --all --check`: 0
- `cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`: 0, `1097 tests run: 1097 passed (1 slow), 20 skipped`
- `cargo nextest run --locked -p mr-gui --features sitting --all-targets --no-fail-fast -j 8`: 0, `348 tests run: 348 passed (2 slow), 19 skipped`
- `cargo test --locked --workspace --doc`: 0
- clippy `--workspace --all-targets -D warnings`, `-p mr-gui --features sitting`, and `--target x86_64-pc-windows-gnu`: 0, 0, 0
- policy job: `scripts/deny.sh --self-test`, `codec-check.sh` and `--self-test`, `sitting-feature-check.sh` and `--self-test`, `check-unwrap-deny.sh`, `check-unwrap-deny-plant-target-test.sh`, `ci/run-decision-test.sh`, `ci/code-docs-check.sh`: all 0
- xvfb job: `nix develop .#xvfb -c scripts/xvfb-tests.sh`: 0, `13 tests run: 13 passed` (the nine existing real-window rows and the four monkey rows); `scripts/w38-xvfb-diag.sh`: 0, `6 tests run: 6 passed`

Not run here: the `windows` job's nextest (no Windows runner on this box; the Windows clippy target above does compile the new tests; on Windows the memory rule reads 0 and is not checked, and the walk's `/proc` use is Linux-only), and the `regtest` job (needs a bitcoind; this change touches no `src/`). The gate was re-run after each edit of the test code (five runs); the first four are superseded.

## Long run

200 seeds (1000 to 1199) of 5,000 actions, 8 at a time, `nice -n 19`, long-text length 100,000, one `monkey_env` per seed; output in `/scratch/cache/mr-gui-monkey/runs/long-20261113/` (`run-<seed>.txt`, `exit-<seed>.txt`, `env-seed-<seed>/actions.log`, `coverage.txt` and the walk's `stderr.txt`). The binary is the one built from the walk code of this head (the later edits to the test file changed only the default run's seed list, comments and the default run's text length).

| | walks |
|---|---|
| completed all 5,000 actions | 122 |
| failed: one action did not return within 20 s | 78 |
| failed: a panic | 0 |
| failed: memory over 2 GiB | 0 |

Every one of the 78 stalls is finding F2: each log holds a 100,000-character value set into a text field (48 stall at that very action; 30 later, in an action while the value was still in a field); 71 of the 78 had the 100,000-character value in a `Name` or "Save to" field, 7 in "Card strings", "Cookie file" or "Port" and then typed key by key into it. The failure line prints the process's CPU time: 41 of the 78 used 15 s or more of the 20 s (busy), 37 used less (starved at nice 19 on a box with load of about 20, and borderline). No walk failed any other way.

An earlier long run of the same 200 seeds (`/scratch/cache/mr-gui-monkey/runs/long-20261113-first-superseded/`, on a build before `settle` waited for worker threads and before the CPU figure was printed) gave 155 completed, 44 stalls and 1 panic (finding F3, seed 1180); it is kept for that panic only.

## Findings (reported, ungraded; no product code edited)

All three are in code the walk does not own. No product code was edited. Logs are in `crates/mr-gui/tests/monkey_findings/` (committed); replay each with
`MONKEY_REPLAY=/scratch/cache/wt-rw-monkey/crates/mr-gui/tests/monkey_findings/<file> cargo nextest run --locked -p mr-gui --test monkey monkey_env --no-capture`.

**F1. `parley` 0.11.1 `src/shape/mod.rs:270`, "attempt to add with overflow"** (reproducible; file `parley-cluster-overflow.log`; `seed 3 action 155 (prepared state 3)`, the same at once from seeds 3, 7 and 8 of the first default list). Cause, read in the dependency: `let mut map_len: u8` (line 240) counts the characters of one shaping cluster; a letter followed by 300 combining marks (`e` + U+0301 x 300, set as the value of a `TextInput` such as Create's `Name`) overflows it, and the panic comes on the next layout. In the release profile (`panic = "abort"`, no overflow checks) the counter wraps instead of panicking; what happens then was not tested. The walk's "combining marks" text is held at 200 marks (`COMBINING_MARKS` in `monkey.rs`, comment names this finding) so the walk can go past it; the fix raises it to 300. The dependency is Slint's text stack (Cargo.lock: parley 0.11.1), so the fix is an upgrade or a guard in the field.

**F2. A 100,000-character value in a text field stalls the UI thread** (reproducible; files `create-name-100k-stall.log`, `seed-8-after-create-name-100k.log`). `seed 1000 action 534 (prepared state 4)`: `type set rep:100000:1 TextInput 0 Name`; replay prints `MONKEY FAIL: one action did not return within 20s (wall 20.0098s, process cpu 20000 ms)` (CPU-bound, 99% of one core, at normal priority). With the cap lifted the same replay ran 153 s in total, so that one action took about two minutes in the test profile (opt-level 2, debug assertions). Every later action takes as long while the value is in a field (it is laid out again each time). It is a freeze, not a crash; in the release build the time may differ and was not measured. 78 of 200 long-run walks ended on it. Because it is borderline, the default run types 10,000 characters instead (`DEFAULT_LONG_TEXT`), or the default run would pass or fail by machine load.

**F3. A panic seen once, not reproduced** (file `overflow-seen-once-not-reproduced.log`). In the first long run, `seed 1180 action 442 (prepared state 4)`: `panic at /rustc/.../library/core/src/iter/traits/accum.rs:204: attempt to multiply with overflow`, the last action `type set rep:100000:mk1 TextInput 0 Password, hidden`; the panic hook then printed no backtrace (the hook did not capture one yet), so the caller is unknown. The log replays clean (16 of 16 replays at head, and 3 of 3 re-runs of the seed); the first long run's settle did not wait for worker threads, so a race is the likely cause. In the second long run (settle waits for workers) 0 of 200 walks panicked. The hook now prints a backtrace on any panic, so a repeat names its caller. Not graded; listed for the record.

## STOPs

None. (No undecided product point; part (b) needed no new crate.)

Counts: Critical 0, Important 0 (graded); reported, ungraded findings 3 (2 reproducible: F1 parley overflow panic, F2 UI-thread stall; 1 seen once: F3).
