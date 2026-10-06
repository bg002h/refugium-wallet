# GUI-M1 — shell implementation report (implementer subagent)

Branch `gui-shell` in worktree `/home/claude/wt/shell`, from refugium-wallet main
`5b8b456`. Scope: plan A0 (subset) + U1 (subset) as briefed. Not pushed.

Commits: `fa7b771` shell; `4dbe421` flake + G-13 script; `6f6e291` G-13 builds A from
a clone; `22f9c9c` deny/codec/unwrap/xvfb scripts + software first-frame fix;
`ace2b3e` CI + README; `86a2d87` G-13 build dir fix; this report.

## File map

- Root: `Cargo.toml` (workspace, resolver 3; slint `=1.18.1` with exactly G-1's
  features `std, compat-1-2, accessibility, backend-winit, renderer-femtovg,
  renderer-software, unstable-winit-030`; mr-codec git rev `a63892cc`,
  `default-features = false`; miniscript `[patch]` repeated at `ff4732e5`; dev/test
  `opt-level = 2`; release per G-11; deliberately no `[workspace.lints]`),
  `rust-toolchain.toml` (1.92.0, linux-gnu + windows-gnu), `.cargo/config.toml`
  (`git-fetch-with-cli`), `clippy.toml`, `deny.toml`, `flake.nix`/`flake.lock`,
  `.github/workflows/ci.yml`, README section "Build, run and test".
- `crates/refugium-view` (no Slint; unwrap/expect denied in `[lints.clippy]`):
  `network.rs`, `node.rs`, `profile.rs` (band label, testnet3 notice), `route.rs`,
  `app.rs` (AppView, navigation, footer), `texts.rs` (G-5a/§10.3 texts, package map),
  `fixtures.rs`, empty `dashboard/` and `wizard/` modules for the parallel agents;
  `tests/shell_model.rs`.
- `crates/mr-gui` (bin + lib; `#![windows_subsystem = "windows"]`; per-module
  `#![deny(clippy::unwrap_used, clippy::expect_used)]`, `ui.rs` = generated module
  only): `args.rs`, `launcher.rs` (G-4 supervision, G-5a messages), `child.rs`
  (UI child, panic hook, first-frame signal), `message_child.rs`, `protocol.rs`,
  `libcheck.rs` (G-8 dlopen check), `diagnostics.rs` (`--diagnostic`, Windows
  console attach), `test_hooks.rs` (debug_assertions only), `shell.rs`, `worker.rs`
  (G-6), `screenshot.rs`, `dashboard.rs`/`wizard.rs` stubs. UI: `ui/theme.slint`
  (§5.1 tokens, 44 px min target), `widgets.slint`, `bridge.slint`, `start.slint`,
  `shell.slint`, `message.slint`, `screens/placeholder.slint`,
  `dashboard/dashboard.slint`, `wizard/create.slint` (separate files per later
  agent), `fonts/` (7 TTFs + OFL texts), `img/logo.png`. Tests: `behaviour`,
  `accessibility`, `keyboard`, `contrast`, `worker`, `launcher`, `screenshots`
  (+ 8 goldens at 1x).
- Scripts: `deny.sh`, `codec-check.sh`, `check-unwrap-deny.sh`, `g13-repro.sh`,
  `xvfb-smoke.sh`.

## Commands run (final, captured once to `/home/claude/target/logs/final.log`)

| Command | Result |
|---|---|
| `cargo +1.92.0 fmt --check` | exit 0 |
| `cargo +1.92.0 clippy --locked --all-targets -- -D warnings` | exit 0, 0 warnings |
| `cargo +1.92.0 nextest run --locked --no-fail-fast` | 57 run, 57 passed, 0 skipped (40 mr-gui, 17 refugium-view) |
| `cargo +1.92.0 test --locked --doc --workspace` | exit 0 (0 doc-tests) |
| `scripts/codec-check.sh` / `--self-test` | one copy each of mr-codec, md-codec 0.48.4, mk-codec 0.5.0; ms-codec 0.9.0 listed as exception / self-test passed |
| `scripts/deny.sh` / `--self-test` | "advisories ok, bans ok, sources ok" (DB `ef6173cb`, 2 days old) / planted ban fails |
| `scripts/check-unwrap-deny.sh` | planted unwrap fails in mr-gui `shell.rs` and refugium-view `app.rs`; unplanted tree incl. generated module passes |

Also run:
- Windows clippy: `nix develop path:<worktree> -c cargo clippy --locked --all-targets
  --target x86_64-pc-windows-gnu -- -D warnings` (Nix rust 1.92.0 + mingw): exit 0,
  0 warnings (log `/home/claude/target/logs/win-clippy.log`).
- `scripts/xvfb-smoke.sh` under Xvfb with the G-8 libraries extracted from Debian debs
  (`LD_LIBRARY_PATH`): femtovg and `--software-render` both "first frame, crash,
  message window: ok". Without the extracted libraries, `--check-libs`/start names
  `libxkbcommon-x11.so.0` and `libxcb-xkb.so.1` with their packages and exits 1.
- G-13: see "G-13 outcome" below.

## Plan/spec ids covered

Plan A0 (subset): toolchain, workspace, miniscript `[patch]`, per-crate/per-module
unwrap deny (PLAN-R28-M7) with planted-unwrap check, cargo-deny `--offline` with
pinned DB and `[bans]` (P-9, PLAN-R28-N2), codec check with ms-codec exception, Nix
flake Linux + Windows mingw, G-13 one-machine gate, nextest in CI. Plan U1 (subset):
theme tokens (UI §5.1), fonts + OFL (G-2, G-3), navigation, profile switching,
networks and band, testnet4 label, Core 26/27 testnet3 notice (fixture-fed), footer.
Framework addendum: G-1, G-2, G-4 (renderer fallback, per-renderer first-frame
signal, 20 s timeout, 5 s hint window), G-5, G-5a (crash and start-failure texts
verbatim, no payload, no log file, message-only child, Windows console attach),
G-6 (UI-thread pattern), G-8 (library check + package names), G-10/G-11/G-12 (flake),
G-13, G-18 (goldens), §7 tests (a11y dump, contrast, 44 px, keyboard + focus ring).
TODO hooks left for the secret widget, A5, A8, A1.

## Deferred

- Vendored dependencies (A0 says vendored; not committed — ~600 crates; the flake
  vendors via crane at build time). Vector-replay test crate; mr-codec tests on 1.92.
- G-13a two-builder check (O-10 open); static Nix / G-10a archive; macOS tier 2 (G-14).
- G-20 layer-2 AT-SPI dump (only the testing-backend dump, layer 1, is done).
- Goldens committed at 1x only; 1.5x and 2x checked for size, not pixels.
- G-3 font-instancing script (the spike's instanced TTFs are copied, sha256s in the
  impl notes; the script that produces them is not ported).
- Secret widget, A5 (core dumps off while a secret is held), A8 (BOOTSEL watcher),
  A1 (node/profile files): TODO hooks only. Dashboard and wizard are placeholders.
- CI is written but has not run (not pushed). Unverified there: hosted-runner apt
  package `libfontconfig1-dev`, Nix fetching the private mr-codec repo inside
  `nix build` on CI, the `MR_READ_TOKEN` secret, `cachix/install-nix-action@v31`.

## Contradictions found in spec/plan

1. **G-18 "empty FONTCONFIG_FILE"**: fontique 0.11.1 panics with an empty fontconfig
   (`fontconfig.rs:685`, `font_sort(..).unwrap()` → `NoMatch`). The goldens use a
   fontconfig that lists only `ui/fonts`, which still proves no system fallback.
2. **G-4 software first-frame signal via `Resized`**: no `Resized` arrives under Xvfb
   without a window manager, so the software child timed out. `set_rendering_notifier`
   returns `Unsupported` for software (core `renderer.rs` default); the signal now
   comes from the first `RedrawRequested` seen through `on_winit_window_event`
   (winit 1.18.1 `dispatch_winit_window_event` runs the filter before `draw()`), via a
   zero-delay timer. Verified under Xvfb. The addendum text should be updated.
3. `on_winit_window_event` holds ONE filter per window (`window_event_filter: Cell`);
   later users (U1's IME switch) must chain the first-frame filter. Noted in code.
4. **cargo-deny staleness**: `maximum-db-staleness` is measured from FETCH_HEAD's
   mtime, not the advisory commit's age, so it never trips on a freshly fetched old
   pin. `deny.sh` checks the commit date itself (30 days).
5. Nix's libgit2 cannot read a `git worktree`'s objects; G-13 builds both A and B
   from clones, and the devShell is entered with `path:`.
6. G-13's original B build dir `/var/tmp/...` is refused by Nix ("Path \"/var/tmp\"
   is world-writable or a symlink"); the default is now `/var/lib/refugium-g13-build`
   (still sorts after `/nix`), and a failed B build is reported as a failure, not as
   non-reproducibility.

## Deviations from the brief / open wording

- Linux start-failure pointer ("To see why, run mr-gui --diagnostic from a terminal.")
  and the missing-libraries lead are my wording, pending the UI owner.
- Fedora package names in `packages_for` are unverified (Debian ones checked with
  `dpkg -S`/apt). RUSTSEC-2026-0192 (ttf-parser unmaintained, via winit's
  sctk-adwaita) ignored in `deny.toml` with a reason.
- Slint itself prints "Error watching for xdg desktop settings…" on stderr without
  D-Bus; third-party stderr, not a file, so the no-log rule holds.
- mr-codec has no `sitting` feature yet, so "without sitting" holds trivially.

## G-13 outcome

`G13_WORK=/home/claude/target/g13 scripts/g13-repro.sh linux windows` at HEAD
`86a2d87` (log `/home/claude/target/g13logs/run4.log`), exit 0: for each target, A =
sandboxed `nix build` from a clone; B = `nix build --rebuild` from a second clone at a
deeper path, unsandboxed (root), build dir `/var/lib/refugium-g13-build`,
`TZ=Asia/Tokyo`; `.drv` paths equal; Nix reported both rebuilds identical.

    af4426df6a03c357b872a0504f6f3c016adf0ed6889371768e679206e712da66  linux/bin/mr-gui
    8fbe4c790ec73e757c9797f5d849b500136944f6ce827f13a3645274330475aa  windows/bin/mr-gui.exe

Same machine, same store: this is the one-machine gate only, not G-13a. The flake sets
`SOURCE_DATE_EPOCH = self.lastModified`, so these hashes belong to `86a2d87`; later
commits (this report) change the epoch and therefore the bytes. Earlier attempts:
run 1 failed (libgit2 and the worktree), run 2 was stopped (stale HEAD), run 3 failed
on the `/var/tmp` build dir (contradiction 6).
