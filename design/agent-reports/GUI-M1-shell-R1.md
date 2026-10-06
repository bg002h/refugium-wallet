# GUI-M1 shell, review R1 (independent adversarial execution review)

Scope: `git diff 5b8b456..205bf2d` of bg002h/refugium-wallet (branch `claude/project-thread-oljm4c`), judged against
the plan (A0, U1, lane U Done-when, §7), the framework addendum (G-1..G-20) and the UI spec (§4.2, §5, §6, §10.1,
§10.3, P-16). Agreed deferrals (secret widget, A5, A8, A1, vendoring, G-13a, G-10a static Nix, macOS, placeholder
dashboard and wizard) are not counted as findings.

**Counts: Critical 0 / Important 11 / Minor 14 / Nit 6**

## What I ran

Run in worktree `/home/claude/wt/review-shell` at 205bf2d with `CARGO_TARGET_DIR=/home/claude/target/review`:

- `cargo nextest run --locked -p refugium-view`: 17/17 passed.
- `scripts/check-unwrap-deny.sh --static-only`: passed.
- `scripts/codec-check.sh`: one copy each of mr-codec, md-codec 0.48.4 and mk-codec 0.5.0; ms-codec 0.9.0 listed.
- `cargo tree -e features -i slint`: exactly G-1's features. No Qt, Skia or reqwest in the linux normal graph.
  skia-bindings is in `Cargo.lock` only for iOS targets.
- I did not build mr-gui or run its tests. The disk had 8.5 GB free and was shrinking under the two other builds, and
  the implementer's target directory is 7.7 GB. So its "57 passed" claim is not independently confirmed.
- Nix probe on this machine (Nix 2.34.6, root, `build-users-group = nixbld`). I ran
  `TZ=Asia/Tokyo nix build --option sandbox false` on a probe derivation. In the builder, `TZ` was unset, `id -u` was
  `30001` (nixbld) and `date +%Z` was `UTC`.
- The advisory-db clone that the implementer's `deny.sh` used is shallow (`is-shallow-repository` = true, 1 commit),
  and upstream `main` is currently exactly the pinned commit.
- Sources read: cargo-deny 0.20.2 (`src/git.rs` `fetch_repo`), i-slint-backend-winit 1.18.1
  (`winitwindowadapter.rs` `dispatch_winit_window_event`, `draw`) and wayland-sys 0.31.11 (`src/cursor.rs`), all
  from the cargo registry.

---

## Important

### I1. The launcher can classify a crash right after the first frame as a start failure (race)
`crates/mr-gui/src/launcher.rs:277` and `:322`

**What is wrong.** `supervise` loops in this order: `recv_timeout(50ms)`, then `try_wait()`. Suppose the child
writes `refugium-first-frame` and exits within the gap after `recv_timeout` returned `Timeout`. Then `try_wait` sees
the exit first, and `drain()` throws the `FirstFrame` record away (`Ok(Record::FirstFrame) => {}`). The result is
`BeforeFrame`.

**Failure scenario.** G-4's own residual case: a first present that fails is swallowed, the signal is sent, and the
next draw ends the loop. That is exactly "signal, then exit at once".
- The verdict becomes a femtovg start failure.
- The launcher then starts the software UI a second time, after a frame was already on screen, instead of showing
  G-5a's crash text with the `--software-render` hint.
- The test `provoked_crash_shows_the_crash_text_verbatim` provokes this exact pattern (FirstFrame, then an immediate
  panic), so it is racy and can flake.

**Fix.** Make `drain` report whether it saw `FirstFrame`. In the `try_wait` branch, return `AfterFrame` (with
`ran_for` of about 0) when it did. Add a test whose child writes the record and calls `exit` in the same instant,
looped many times.

### I2. "Open a setup from its plates" and "Report a lost or compromised computer" show a stale or empty profile's chrome
`crates/mr-gui/src/shell.rs:67`; `crates/mr-gui/ui/shell.slint:212`, `:237`

**What is wrong.**
- The window shows the Sidebar and Footer for every route other than `start`, including `open-from-plates` and
  `report-compromise`. Those routes need no profile.
- `refresh()` sets `active_profile` only when one is open, and never clears it.

**Failure scenario.**
1. Open "Family vault" (mainnet), press "Switch profile", then choose "Open a setup from its plates".
2. The sidebar still names "Family vault" and "Mainnet" (or a testnet profile and its testnet3 notice), although no
   profile is open.
3. All seven destinations are shown and focusable, but each is silently refused by `AppView::navigate` (only a
   `diag!` line).
4. On a first visit (no profile ever opened) the sidebar shows an empty name and network.

UI §4.2 says one network per profile and that nothing crosses profiles. This chrome tells the user they are in the
wrong network's profile. The behaviour test `start_actions_need_no_profile` asserts only the route.

**Fix.**
- Clear `active_profile` (and the band and node label) when no profile is open.
- Render the start screen's own flows without the profile sidebar (for example a back-to-start header).
- Add a test that opens a profile, switches back, opens "Open a setup from its plates", and asserts that no profile
  name, band or sidebar destination is present.

### I3. The narrow layout drops the footer tagline that UI §6 requires
`crates/mr-gui/ui/shell.slint:176`

**What is wrong.** `if !root.narrow: Text { text: root.tagline; }`. UI §6 says: "The footer shows the node state,
the network band when not mainnet, and 'Cold keys stay on your signers and plates'". The narrow-window exception
covers only "the sidebar and the wizard's step rail stack above the content".

**Failure scenario.** At 720 px wide, the tagline is absent. The golden `shell-epochs-testnet4-narrow@1x.png` freezes
that omission.

**Fix.** Wrap the footer onto two lines in the narrow layout instead of dropping the text. Add a narrow-layout
behaviour assertion that the tagline is present.

### I4. `deny.sh` stops working as soon as the RustSec database moves past the pin
`scripts/deny.sh:23`, `:26`

**What is wrong.** cargo-deny 0.20.2 fetches the database with `git clone --depth=1 --branch main` and, on an
existing clone, `git fetch --depth=1 … +main:main` followed by `git reset --hard FETCH_HEAD` (`src/git.rs`
`fetch_repo`). Only the newest `main` commit is ever present. When the pinned `ef6173cb…` is not that commit, the
`git checkout --force $ADVISORY_DB_REV` that follows fails, and `set -e` aborts the script.

**Failure scenario.**
- `actions/checkout` cleans the workspace, which deletes `target/advisory-dbs`, so every CI run starts from a fresh
  shallow clone.
- The policy job is red from the first upstream advisory commit after the pin, which is usually within hours.
- It passed for the implementer only because the pin is upstream's current tip (verified: the local clone is shallow
  with 1 commit, and `ls-remote` main is `ef6173cb`).

**Fix.**
- Fetch the pin explicitly and check it out, for example:
  `git init $db; git -C $db fetch --depth=1 https://github.com/rustsec/advisory-db $ADVISORY_DB_REV; git checkout FETCH_HEAD`.
  GitHub serves fetch by SHA.
- Or keep a full clone outside `target/`.
- `touch FETCH_HEAD` after the checkout so that cargo-deny's staleness check measures this run.
- Add a self-test that fails if HEAD is not the pin.

### I5. `MR_READ_TOKEN` is placed in the environment of every step, every build script and every third-party action
`.github/workflows/ci.yml:39-41`

**What is wrong.** The token is in workflow-level `env` (`GIT_CONFIG_KEY_0: url.https://x-access-token:${{ secrets.MR_READ_TOKEN }}@github.com/.insteadOf`), so every process of every job inherits it:
- the build script of every one of the roughly 600 dependencies;
- every test binary;
- `cargo deny`;
- Nix (g13);
- actions pinned only by mutable tags or branches: `dtolnay/rust-toolchain@1.92.0` (a branch),
  `Swatinem/rust-cache@v2`, `cachix/install-nix-action@v31`, `actions/upload-artifact@v4`.

**Failure scenario.** A compromised crate `build.rs`, or a retagged action, reads `GIT_CONFIG_KEY_0` and exfiltrates
a token that can read the private mnemonic-refugium. GitHub's log masking does not help: the secret is never
printed, it is read from the environment.

**Fix.**
- Remove it from workflow-level `env`.
- Add one step per job, before any build, that runs `cargo fetch --locked` (and, for g13, pre-fetches the git input)
  with the token in that step's `env` only.
- Then run the builds with `CARGO_NET_OFFLINE=true`.
- Pin every third-party action by commit SHA, as is already done for taiki-e.

### I6. G-13's "different user" and "different TZ" variations do not happen, and the report says they do
`scripts/g13-repro.sh:62-64`; impl report "G-13 outcome"

**What is wrong.**
- Nix builds from a cleared environment, so `TZ=Asia/Tokyo nix build …` never reaches the builder.
- With `build-users-group = nixbld`, an unsandboxed build still runs as a nixbld user, not as root.
- Verified here: a probe built with `TZ=Asia/Tokyo --option sandbox false` saw `TZ` unset, uid 30001 (nixbld) and
  `date +%Z` = UTC.
- The report's "unsandboxed (root)" and "TZ=Asia/Tokyo" are therefore false. A time zone or user dependence in the
  build (an embedded local time, a uid in an archive) would pass G-13.

**Fix.**
- Set the variation inside the derivation for build B only, for example an overridden derivation or an environment
  passed through `impure-env` (needs the `configurable-impure-env` experimental feature).
- Or run B as a different OS user with a separate single-user store.
- Assert the variation from within the build log: print `date +%Z` and `id -u` in `preBuild` and check A ≠ B.

### I7. The G-13 CI job cannot run on either runner type, and its restricted options can be ignored silently
`scripts/g13-repro.sh:38`; `.github/workflows/ci.yml:136-149`

**What is wrong.**
- `mkdir -p /var/lib/refugium-g13-build` needs root. The self-hosted Linux VM's runner user has no sudo
  (mnemonic-refugium's ci.yml says so), and a hosted runner user cannot write `/var/lib` either. So the job fails
  with "Permission denied" before any build.
- If it did get that far as a non-trusted user of a multi-user daemon, `--option sandbox false` and
  `--option build-dir` are restricted settings. Nix ignores them with only a warning, so build B would silently be a
  sandboxed rebuild in the default directory, and the job would report "identical".
- Build A does not force `--option sandbox true`.
- Nix on the self-hosted VM is asserted in a comment but not verified.

**Fix.**
- Use a build directory the runner can create, sorting after `/nix` (for example `$HOME`-relative under `/var/lib`
  provisioned once by the admin, or `/opt/…`), created by setup, not by the script.
- Fail if the B log contains `ignoring the client-specified setting`.
- Pass `--option sandbox true` for A.
- Make the runner user a trusted user (documented in the runner README).

### I8. G-13 tests a binary that is never shipped and never builds the one that is
`flake.nix:146-162`; `.github/workflows/ci.yml:149`; `scripts/g13-repro.sh:21`

**What is wrong.**
- The gate compares `.#linux`, the Nix-native build, which G-8 says is never shipped to ordinary distros.
- The shipped Linux binary is `.#linux-portable` (zigbuild, glibc 2.28). It is not in the G-13 run. It is not in
  the Nix store at all, so it has never been built, and nothing in CI builds it.
- G-8's CI gates (no `GLIBC_` symbol version above 2.28, the `DT_NEEDED` allow-list) do not exist.
- G-13's "build every non-substituted non-Refugium derivation in two clean, empty stores" is not done. Only the top
  derivation is rebuilt; the vendor directory and any locally built toolchain parts are built once, if at all.

**Failure scenario.** A non-reproducible or glibc-incompatible portable binary would ship with a green G-13. Plan
A0's Done-when ("two builders produce the same headless binary on Linux and Windows") would be met on the wrong
artifact.

**Fix.**
- Add `linux-portable` to the G-13 targets and the CI matrix.
- Add the `objdump -T` GLIBC gate and the `DT_NEEDED` allow-list over it.
- Either implement the two-clean-stores rebuild, or record the gap explicitly as a deviation for the owners.

### I9. The real message-only child and the no-write test of the real UI child are not exercised in CI
`crates/mr-gui/tests/launcher.rs` (every test); `scripts/xvfb-smoke.sh:127-132`; `.github/workflows/ci.yml`

**What is wrong.**
- Every launcher test passes `assume-window-system` and either `message-child-fail` or `message-child-ok`. The
  message-only child never creates a window in any test.
- The UI child never gets past `provoked()`, which runs before `select_backend`. So "no file written" is asserted
  only for the launcher and for children that exit before Slint, fontconfig or Mesa start.
- The only real-window check is `xvfb-smoke.sh`:
  - CI does not run it;
  - it covers only the crash path, not a start failure;
  - it checks only the headline on stderr, not the message window's text;
  - its no-write check only prints a warning (exit status 0).
- Plan U1's Done-when needs "a provoked crash and a provoked start failure show the spec's texts verbatim, with no
  log file written … through the message-only child". G-4's tests need "a forced crash after the first frame, which
  must show the message-only child's window" and "No-write test … On Linux it runs in CI".

**Fix.**
- Add an Xvfb CI job (the self-hosted VM or hosted with `xvfb`) that runs a debug binary with real children for the
  crash and the start failure, using a hook that panics after `app.run()` has drawn.
- Read the message window's text through the testing or introspection API, or a golden of the real window.
- Fail on any file under the watched HOME/XDG dirs other than the stated residuals (the fontconfig cache).

### I10. G-18 compares goldens at 1.0x only and does not detect font fallback
`crates/mr-gui/tests/screenshots.rs:283`, `:343`

**What is wrong.**
- G-18 says every screen is rendered at 1.0, 1.5 and 2.0 and "Each is compared with committed golden images". At
  1.5x and 2x only the size of `shell-start` and the file count are checked.
- G-18 also says "the run fails if any fallback face is used". With a fontconfig that lists `ui/fonts`, a glyph
  missing from Plex Sans is silently drawn from Plex Mono or Cinzel, and nothing fails.
- Neither deviation is among the agreed deferrals.

**Failure scenario.** A HiDPI layout regression (rounding or clipping at 1.5x) ships unnoticed. A glyph the body font
lacks renders in the wrong face, and the golden is simply regenerated to include it.

**Fix.**
- Commit 1.5x and 2x goldens.
- To detect fallback, scan every `Text` string in the rendered tree against each element's own font's cmap (for
  example with `ttf-parser` over the embedded TTFs), or render once more with only the declared family per element.

### I11. Windows paths are untested, and Windows CI does not build the shipped target
`crates/mr-gui/tests/launcher.rs:8` (`#![cfg(target_os = "linux")]`); `screenshots.rs:229`; `ci.yml:64`, `:100`

**What is wrong.**
- `MessageBoxW`, `AttachConsole` and G-5a's required three Windows cases for the child's `--diagnostic` output
  (terminal, redirected, Explorer) have no test.
- On Windows the launcher test file compiles to nothing.
- The Windows CI jobs install `dtolnay/rust-toolchain@1.92.0` for the host default, `x86_64-pc-windows-msvc`. Tests
  and clippy therefore run against the MSVC CRT and linker, not the shipped `x86_64-pc-windows-gnu` (G-5, G-12).
- The gnu clippy run in the report was local, through `nix develop`, and is not in CI.

**Fix.**
- Run the Windows jobs with `--target x86_64-pc-windows-gnu`, or pin the gnu host toolchain.
- Port the launcher tests to Windows: fake the message box through a hook and assert the text.
- Add the three G-5a console cases as a Windows-only test that spawns the binary with redirected or inherited
  handles.

---

## Minor

**M1. The software first-frame signal is armed before the draw** (`crates/mr-gui/src/child.rs:69`).
`dispatch_winit_window_event` runs the filter before `draw()` (winitwindowadapter.rs, 1.18.1). So the zero-delay
timer is armed even when that draw returns `Err`, or `DrawOutcome::Skipped`/`Occluded` (no frame presented).
- If timers run before the loop exits, the software child "signals" with no frame. A first-draw failure is then
  reported as "stopped unexpectedly" rather than "could not start".
- This is a change to G-4's documented rule (Resized-based, "a surface-creation error exits before any signal"),
  flagged by the implementer but not yet in the addendum.
- Fix: arm the timer on the second `RedrawRequested`, or after the first one whose next event-loop turn still has a
  live window and no loop error. Get the addendum updated by its owner.

**M2. One non-UTF-8 byte on the child's stdout stops supervision** (`launcher.rs:304`).
`BufReader::lines()` returns `Err` on invalid UTF-8 and the reader thread `break`s.
- The `FirstFrame` record is never seen, so a working UI is killed at the 20 s timeout and restarted in software,
  possibly while the user is typing.
- Fix: read with `split(b'\n')`, decode lossily and never stop on an error.

**M3. Panic paths in hand-written output.** `eprintln!`, `print!` and `println!` panic when the write fails (EPIPE;
Rust ignores SIGPIPE).
- `launcher.rs:332` prints to stderr before showing the window. With stderr a closed pipe, the launcher aborts and
  no message is shown.
- `diagnostics.rs:24` runs inside the panic hook (`child.rs:33`), so a failed write there turns into a double panic.
- `args.rs:114`, `:120` and `:130` have the same problem.
- Fix: `let _ = writeln!(std::io::stderr(), …)`, and show the platform message first.

**M4. `check-unwrap-deny.sh` static check is weak** (`scripts/check-unwrap-deny.sh:24`, `:35`).
- `grep -qF "$DENY"` passes when the attribute text appears in a comment (as it does in `lib.rs`'s doc).
- The glob `crates/mr-gui/src/*.rs` skips `src/<mod>/mod.rs` and nested files, which the dashboard and wizard work
  may add.
- Fix: match `^#!\[deny\(clippy::unwrap_used, clippy::expect_used\)\]` as a line, and walk `src/**/*.rs`, excluding
  only files reached as children of a module that already carries the deny.

**M5. The contrast check is a hand-written pair list** (`tests/contrast.rs:141-212`).
It says "every foreground and background token pair the shell uses", but:
- it is not derived from the screens;
- it omits `glow-mid`, the middle of the gradient that start-screen text sits on;
- it would not see a colour literal or a token added in a screen.

Fix: walk the rendered tree, take each `Text` colour and its nearest opaque ancestor background, and check those
pairs; keep the token table as a fallback.

**M6. Keyboard traversal is tested only at 1440×1080 and only on the shell** (`tests/keyboard.rs`). Neither the
narrow layout (stacked sidebar inside a Flickable) nor the message window's Close button is traversed.

**M7. Amber text with no icon** (`ui/shell.slint:54`, `ui/start.slint:66`). The testnet3 notice is amber with no
icon. UI §5.1 says amber is "only for things that need the user to act" and "every amber state also has an icon".
Either add the icon or use `text-muted`.

**M8. G-3 records are missing.** G-3's source and shipped font sha256s and the pinned instancing script are not in
the repo. The report says they are in "impl notes" outside the repo. This is not an agreed deferral.

**M9. Spec-level gaps in G-8's Wayland set, to send to the addendum owner** (`libcheck.rs:34`).
- winit, through sctk and wayland-cursor, uses `wayland-sys` with `dlopen`, and `wayland_cursor_handle()` `expect`s
  `libwayland-cursor.so.0` (wayland-sys 0.31.11 `src/cursor.rs:61`). The set does not check it, so its absence shows
  up as an unexplained start failure.
- The set also makes `libwayland-egl.so.1` fatal, although only GL needs it. That contradicts "a missing GL library
  alone does not end the start".

**M10. `.#linux` cannot open a window, even on NixOS** (`flake.nix:73-77`). The dlopen'd X11, Wayland and GL
libraries are not in its RUNPATH, and nothing wraps it. The libcheck would then report them missing. G-15 (the
Sitting image) depends on this output. Fix: `postFixup` with `patchelf --add-rpath` over the runtime set.

**M11. Overclaims in the README and the report.**
- README:31 says "Nothing is written to disk". UI §10.3's residuals (fontconfig cache, shader caches) and
  `--screenshot` both write.
- The report says `--check-libs` "exits 1" with libraries missing. `args.rs` returns `SUCCESS` unconditionally.
  Make it exit non-zero when the window-system set is incomplete, which helps the tarball README's guidance.

**M12. The no-write sandbox cannot see system crash collectors.** With `panic = "abort"`, a real UI crash raises
SIGABRT, which systemd-coredump or apport (Linux) and WER (Windows) can write to system directories outside the
watched tree. A5 is deferred, but the no-write test should state that it does not cover this, and A5 must close it.

**M13. A0 items missing beyond the agreed deferrals.** The vector-replay test crate and running mr-codec's tests on
1.92.0 are A0 items. They are neither done nor in the agreed deferral list. Record them as open A0 work.

**M14. A11y dump layer 1 only.** That is acknowledged. But `accessibility.rs` also never asserts the documented role
of the start screen's own flows (they are plain buttons), and never checks the narrow layout's Flickable children for
names. Extend the checks to the narrow shots.

## Nits

- **N1.** `args.rs:149`: `--screenshot DIR SCALE` accepts NaN, negative or huge scales. `capture` then makes a 0×0
  buffer or attempts a multi-GB allocation (abort). Clamp the scale to [0.5, 4].
- **N2.** `launcher.rs:291`: a child that exits 0 before its signal (the user closes the window in the first moments)
  is a "failure", so a second (software) window opens. Treat status 0 before the signal as clean only if a window was
  shown, or document it.
- **N3.** `tests/launcher.rs:341` (`sandbox_is_inside_the_target_dir`) asserts a tautology.
  `software_switch_by_environment` (`:173`) does not call `assert_nothing_written` or check the exit status.
- **N4.** `codec-check.sh --self-test` proves failure only on a synthetic list, not on a real duplicated dependency
  graph. That is acceptable, but the plan's wording is "fails on a deliberately duplicated codec".
- **N5.** `widgets.slint`: `NetworkBand` text is 13 px. UI §5.2 sets 14 px for body and 12 px for tags; say which
  this is.
- **N6.** `launcher.rs:263-268`: `ran_for` is measured after `drain()` (up to 1 s), so the 5 s hint window is
  measured slightly late. Take `Instant::now()` right after `wait()`.

## Implementer claims checked

| Claim | Status |
|---|---|
| Texts verbatim | **Verified** character by character: §10.3's three sentences, §4.2's testnet3 text, §6's tagline, §5.1's token values. |
| G-1 features | **Verified**. |
| Per-module deny, with no deny on `ui.rs` | **Verified**. |
| G-13 "unsandboxed (root)" and "TZ=Asia/Tokyo" | **False** (I6). |
| deny.sh pinned database | Works only while the pin is upstream's tip (I4). |
| "Nothing is written" | Not established for the real UI child (I9). |
| 57 tests passed | Not re-run for mr-gui (disk). |
