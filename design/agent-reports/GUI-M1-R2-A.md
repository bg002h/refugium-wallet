# GUI-M1 review R2, lens A (code, build, CI, R1 fold)

Scope: `git diff 5b8b456..431653e` of bg002h/refugium-wallet (branch `claude/project-thread-oljm4c`): the shell, the dashboard and the create wizard on stand-in data, and the fold of R1. Agreed deferrals are not counted as findings: secret widget, A5, A8, A1, A2, A9, vendoring, G-13a, G-10a static Nix, macOS.

**Counts: Critical 0 / Important 3 / Minor 9 / Nit 3**

## What I ran

All runs used a private worktree at 431653e with `CARGO_TARGET_DIR=/home/claude/target/r2a*` and line-tables-only debuginfo, never `--release`. The worktree and target directories are removed. Logs are in `/home/claude/reviews/r2a-logs/`.

**Gate on the host (rustup 1.92.0)**, one script, one log (`gate.log`):

| Step | Result |
|---|---|
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo nextest run --locked --workspace --no-fail-fast` | **142 passed, 4 skipped** (the Xvfb tests), exit 0 |
| `scripts/codec-check.sh` | exit 0 |
| `scripts/check-unwrap-deny.sh` | exit 0: static checks pass; the planted unwrap fails clippy in `shell.rs` and in `refugium-view/src/app.rs`; the unplanted tree passes |
| `scripts/xvfb-tests.sh` (host Xvfb) | **0/4**. This is a host limitation: the host lacks `libxkbcommon-x11.so.0` and `libxcb-xkb.so.1`, and the launcher correctly shows the start-failure text. Not counted as a finding. |

**In the flake's CI shell** (`nix develop path:…#xvfb`, the Nix toolchain, `nixrun.log`):

| Step | Result |
|---|---|
| `scripts/xvfb-tests.sh` | **0/4 passed**. All four fail on fontconfig cache files written under XDG_CACHE_HOME; see A-I1. |
| `cargo nextest run -p mr-gui --test screenshots --test fonts` | **5/5 passed**: goldens at 1x, 1.5x and 2x, and the fallback-face check |
| A manual launcher run under that shell's Xvfb with `--diagnostic` | `femtovg child ended: AfterFrame { success: true … }`, so llvmpipe GL works there |

**Other checks:**
- **Action pins.** I resolved each pinned action SHA against its tag with `git ls-remote`. checkout v4.4.0, install-nix-action v31.11.1, upload-artifact v4.6.2 and install-action v2.87.20 match their tags. For rust-cache v2.9.2 the pin is the peeled commit of an annotated tag. All five are correct.
- **Advisory database pin.** I fetched the pinned commit by SHA from an empty repo, which works. Its commit date is 2026-10-03.
- **Sources read for external facts:**
  - cargo-deny 0.20.2: `advisories/helpers/db.rs` and `git.rs`;
  - cc 1.6.0 compiler selection;
  - Nix 2.34.6 `libfetchers/git-utils.cc` (`runProgram` for `git fetch` inherits the environment, so `GIT_CONFIG_*` reaches it);
  - nixpkgs (the pinned tarball): `mesa/default.nix` (the EGL vendor JSON path is right) and the generated `fonts.conf`.
- **Not re-run.** I did not re-run `g13-repro.sh` (about 1.5 h, and disk was at 7–16 GB free). Its logic is reviewed below.

## R1 fold: claimed fixes checked

| R1 | Verdict |
|---|---|
| I1 launcher race | **Real.** `drain` reports the frame, and the exit branch returns `AfterFrame{ran_for:0}`. The unit test uses a fake child that queues records at exit, and the integration test runs 200 real `sh` children. No regression found. |
| I2 profile chrome on start flows | **Real.** `refresh` clears `active_profile`, and `shows_profile_chrome` is tested on the model and on the rendered tree. |
| I3 narrow footer | **Real** (test plus golden). |
| Scroll / Flickable | Tests present and passing (headless only, as the fold states). |
| I4 deny.sh | **Real.** cargo-deny 0.20.2 reads the working tree (`Database::open` walks `crates/`) and takes staleness from FETCH_HEAD's mtime (`git.rs get_fetch_time`). The script checks out the pin by id, verifies HEAD and checks the commit's own age. See A-M5 for the 30-day expiry. |
| I5 credential scoping | **Real.** No secret in workflow or job env. The token is in the env of the "Fetch dependencies" step only, and goes into `GIT_CONFIG_*` inside `ci-fetch.sh`'s own process, rewriting only the mnemonic-refugium URL. Cargo uses the git CLI (`.cargo/config.toml` `git-fetch-with-cli`), so the rewrite applies. Later steps are offline, and no action receives the token. Checkout uses `persist-credentials: false`. Pins are verified above. |
| I6/I7 G-13 | The script is honest about what it varies. The uid, zone and build dir are asserted from the builder's own `g13-probe` lines, with A sandboxed in `/build`, UTC, uid 1000, and B unsandboxed in a userns as uid 0 in Asia/Tokyo under `G13_BUILD_DIR`. Every `ultimate` path is compared by NAR hash across two clean stores, the `.drv` and output paths must be equal, and Nix's "ignoring … setting" warnings fail the run. "Different user" means a different builder uid of the same real account; the fold proposes that wording to the addendum owner. See A-M1 and A-M2. |
| I8 G-8 | `g8-portable-check.sh` checks the GLIBC ceiling, the DT_NEEDED allow-list, the interpreter and the absence of RUNPATH/RPATH, and has a `--expect-fail` self-test in CI. Fine. |
| I9 Xvfb | The tests are real and the comparison is pixel-exact. **The CI job fails in its own shell** (A-I1), and femtovg is not asserted (A-M3). |
| I10 goldens and fallback | **Real**, and they pass under two different builds (host rustup with Ubuntu fontconfig, and the Nix toolchain with Nix fontconfig). See "Goldens" below. |
| I11 Windows | The tests exist. The child console fallback is a G-5a deviation, and its test cannot tell a crash from a start failure (A-I3). The CI windows job's C toolchain is unprovided (A-I2). |
| M1, M2, M3, M4, M7, M9, M11, N1, N3, N6 | Checked in the code; they match the fold. M5, M6, M8, M10, M13 and M14 remain open, as the fold says. |

**Goldens (about 32 MB): deterministic across machines?**

The software path rasterises with zeno/swash and tiny-skia. Both use compile-time target features only. In the dependency graph, runtime CPU dispatch exists only in:
- moxcms and pxfm (FMA), which run only for ICC transforms. `ui/img/logo.png` has no iCCP, gAMA or cHRM chunk; it has IHDR, caBX, IDAT and IEND.
- libm detection, which affects only `fma` and is correctly rounded either way.
- memchr, sha2, crc32 and adler, which do not affect pixels.

Fonts are embedded, and the test pins `FONTCONFIG_FILE` to the app's own font directory. The goldens matched byte-for-byte under two different toolchain builds and fontconfig libraries. My judgement is that the CI flake risk is low. The remaining risk is a different rustc/LLVM, which the exact pin rules out.

---

## Important

### A-I1. The CI `xvfb` job fails in its own devShell: fontconfig writes caches into XDG_CACHE_HOME, and the shell's fonts.conf is not "a fontconfig file of its own (no host fonts)"
`flake.nix:206,220`; `.github/workflows/ci.yml:160`; `crates/mr-gui/tests/xvfb.rs:44` (`FONTCONFIG_FILE` passed through), `:215`

**What is wrong.**
- `FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts ]; }` generates a full default configuration. It contains:
  - `<cachedir prefix="xdg">fontconfig</cachedir>` and `/var/cache/fontconfig`;
  - `<include ignore_missing="yes">/etc/fonts/conf.d</include>`;
  - `<dir>/usr/share/fonts</dir>`, `/usr/local/share/fonts`, `~/.nix-profile/...` and `<dir prefix="xdg">fonts</dir>`.

  So the host's fonts and the host's conf.d are included. Nothing is prebuilt: the flake comment says "prebuilt caches", and the fold says "a fontconfig with prebuilt caches", but neither is true.
- When the UI child starts, Nix's fontconfig 2.18 builds its caches into the sandbox's XDG cache.

**Reproduced.** `nix develop path:<worktree>#xvfb -c scripts/xvfb-tests.sh` gave **0/4**. Every test panics at `xvfb.rs:215`, "files written by the launcher or its children", listing 33 files under `watched/cache/fontconfig/` (`CACHEDIR.TAG`, `*-x86_64.cache-9..12`). The message-window pixel comparisons had already passed by then. The fold's "4 passed" was measured on the host (Ubuntu Xvfb and Mesa through `LD_LIBRARY_PATH`), not in the shell CI uses.

**Failure scenario.** The `xvfb` job is red on every push, on both the self-hosted runner and `ubuntu-latest` (both have `/usr/share/fonts`). Either the job gets ignored or disabled, and G-4/G-5a's real-window gate is lost, or every merge is blocked.

**Fix.**
- Give the xvfb shell a hand-written fonts.conf: `<dir>` for one store font dir only, no `<include>`, and a `<cachedir>` pointing at a store path built with `fc-cache` in a derivation, so the cache is read-only and current. Or have `xvfb.rs` write its own config, as `screenshots.rs` does.
- Then decide explicitly whether the test should exempt the README's documented fontconfig residual on real systems. At present the test says "no residual is exempt" and the README says one is.

### A-I2. The Windows CI job builds C (secp256k1-sys) with the gnu host toolchain, but nothing provides a mingw `gcc`; the fold's "no C dependency needs a separate gcc on Windows" is wrong
`.github/workflows/ci.yml:94,104` (and the prerequisites comment, `:31-35`); `design/agent-reports/GUI-M1-shell-R1-fold.md:184`

**What is wrong.**
- `cargo tree -p mr-gui --target x86_64-pc-windows-gnu -e build,normal -i cc` shows this chain: `cc 1.6.0` ← `secp256k1-sys 0.10.1` ← `secp256k1 0.29.1` ← `bitcoin 0.32.102`. bitcoin in turn comes in through md-codec, miniscript, mk-codec and mr-codec.
- For a `windows-gnu` target, cc 1.6.0 picks `gcc` (`lib.rs:3584`). rustup's `rust-mingw` puts a linker in `rustlib/.../self-contained`, which cc does not search, and it is not on PATH.
- The job previously ran the MSVC host, where `cl.exe` from the VM's build tools served. After the switch to the gnu host, no step installs or checks a mingw-w64 gcc. The self-hosted prerequisites list Nix, userns and the G-13 dir for Linux, and nothing for Windows.

**Failure scenario.** On the self-hosted Windows VM without mingw-w64 on PATH, `secp256k1-sys`'s build script fails ("failed to find tool gcc"). The job is red from its first run, whichever way the tests are written. `windows-latest` probably passes, since its image ships mingw-w64 on PATH, so the two runner modes diverge.

**Fix.**
- Provision a pinned mingw-w64 (for example an MSYS2 package pinned by version and hash, or a pinned llvm-mingw zip) in a step.
- Set `CC_x86_64_pc_windows_gnu` and `AR_x86_64_pc_windows_gnu` to it, and assert `"$CC" --version` in the step.
- List it in the self-hosted prerequisites, and correct the fold report.

### A-I3. The Windows child's console fallback deviates from G-5a, and the test meant to cover it cannot tell a crash from a start failure, so the one failure mode it introduces is invisible
`crates/mr-gui/src/child.rs:139` (calls `diagnostics::attach_parent_console_if_needed` in the UI child); `crates/mr-gui/tests/launcher_windows.rs:387,395`

**What is wrong.**
- The addendum's G-5a says "the launcher hands its stderr to the UI child … so the child never calls `AttachConsole` itself". The fold implements the opposite ahead of the owner's ruling (proposed change 7).
- The child's stdout is the launcher's record pipe. If `AttachConsole` rebinds STD_OUTPUT as well as STD_ERROR, the first-frame and panic records go to the console. Microsoft's `AttachConsole` documentation does not say whether existing valid standard handles are kept. Rust's `Stdout` calls `GetStdHandle` on each write.
- The test that is supposed to prove the fallback works, `diagnostic_from_a_terminal_and_from_explorer`, checks only:
  - exit code 1;
  - that `refugium: panic at` appears on the console;
  - and, for Explorer, exit code 1 again.

  A start failure also exits 1, and the software child prints the same panic line. The fold's "all 5 pass under Wine" therefore does not show that the frame record still reached the launcher.

**Failure scenario.** On Windows, `mr-gui --diagnostic` from cmd where the child takes the fallback:
1. The femtovg UI draws, and its `refugium-first-frame` goes to the console.
2. The launcher times out after 20 s and kills a working UI.
3. It starts the software UI, which fails the same way.
4. It shows "Refugium could not start on this computer" for a crash, or for a healthy app.

The test stays green.

**Fix.**
- In the child, save `GetStdHandle(STD_OUTPUT_HANDLE)` (and input) before `AttachConsole` and restore it with `SetStdHandle` afterwards. That is cheap and certain.
- In the terminal and Explorer cases, assert the verdict: the console screen contains `texts::CRASH_HEADLINE` and `femtovg child ended: AfterFrame`, and not `START_FAILURE_HEADLINE`.
- Keep the deviation flagged for the addendum owner until it is ruled on.

---

## Minor

### A-M1. `g13-repro.sh` defaults to a target that no longer exists
`scripts/g13-repro.sh:54,59` (usage comment and `targets=(linux-portable windows linux)`)

`.#linux` was renamed `.#linux-nix-native`. A bare `scripts/g13-repro.sh`, which is what the README shows for local use, fails at `nix eval .#packages.x86_64-linux.linux.drvPath` after cloning two checkouts.

**Fix.** Default to `linux-portable windows linux-nix-native`.

### A-M2. The G-13 job runs host tools outside any devShell, unlike every other Linux job
`.github/workflows/ci.yml:186-187`

- `scripts/ci-fetch.sh --nix` runs `cargo fetch --locked` on the bare runner, so it needs cargo on the host. The Nix build does not need that fetch at all.
- `g13-repro.sh` needs `python3`, `unshare`, `git`, and `objdump`/`readelf` for G-8.

The workflow's own comment says the self-hosted VM has its tools only through the flake, and the prerequisites list none of these. On a VM without rustup, the job dies at "Fetch dependencies" before G-13 starts.

**Fix.** Give `ci-fetch.sh` a `--nix-only` mode, or run the step in `nix develop .#`. Run g13 under `nix shell` for python3 and binutils, or list them as prerequisites.

### A-M3. The Xvfb tests do not require the femtovg path to have run
`crates/mr-gui/tests/xvfb.rs:384-392`

`crash_after_a_real_frame…` accepts "child ended: AfterFrame" from either renderer, and checks the hint only `if` femtovg drew. If GL breaks in the CI shell (an EGL vendor path or Mesa layout change), the real-window femtovg coverage disappears silently. It works today: I ran it, and femtovg drew under llvmpipe.

**Fix.** In the xvfb shell, require `femtovg child ended: AfterFrame` and the hint, for example behind an env flag the shell sets.

### A-M4. On an error, supervision returns without killing the child, so two UIs can run at once
`crates/mr-gui/src/launcher.rs:299,316,333` (`child.wait_exit()?`, `child.poll_exit()?`) and `:197-203`

An `Err` from `try_wait` or `wait` is propagated with the child still alive. `run` maps the error to `BeforeFrame` and starts the next renderer. That breaks G-4's "Two UIs never run at once". It is rare (EINTR is handled by std; ECHILD is not expected), but the fix is cheap.

**Fix.** On any error inside `supervise_process`, `kill_now()` and a best-effort wait before returning.

### A-M5. The pinned advisory database expires on 2026-11-02, and CI turns red then, without warning
`scripts/deny.sh:14-15`

The pin `ef6173cb` is from 2026-10-03, and `MAX_AGE_DAYS=30`. This is intended, but nothing announces it. On that date the policy job fails for every PR until someone bumps the pin.

**Fix.** Print the expiry date on every run. Add a scheduled workflow, or a warning at 21 days.

### A-M6. The Windows no-write check cannot see writes made through the Known Folder API
`crates/mr-gui/tests/launcher_windows.rs:48-72`

The sandbox redirects `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `TEMP` and `TMP` by environment. `SHGetKnownFolderPath`/`SHGetFolderPath` ignore those variables and return the real profile. A dependency writing a cache that way (graphics drivers, accesskit, a crash collector) writes to the real profile, and the test passes.

**Fix.** Also snapshot the real `%LOCALAPPDATA%` and `%APPDATA%` trees (names and mtimes) before and after. Or run the tests as a throwaway user.

### A-M7. The logo embedded in the shipped binary carries a 21 KB C2PA provenance manifest
`crates/mr-gui/ui/img/logo.png`

The PNG has a `caBX` chunk containing a C2PA claim: "ChatGPT / gpt-image", "OpenAI OpCo, LLC", trufo.ai signing certificates, and timestamps from 2026-10-02/03. The file is 1.7 MB and is embedded (`EmbedFiles`). This is provenance and licensing metadata in a release artifact that nobody has decided on. It is deterministic, so it does not affect G-13.

**Fix.** Make a recorded decision. Either strip the ancillary chunks (and downscale the asset) or keep them deliberately, and confirm the image's licence alongside the fonts' OFL files.

### A-M8. Stand-in balances render, unmarked, in any build, including `.#linux-portable`
`crates/mr-gui/src/child.rs` (`shell::install(&app, refugium_view::fixtures::profiles())`); `ui/dashboard/dashboard.slint`

The wizard shows a "STAND-IN" note card. The dashboard shows fixture profiles, balances and epochs with no on-screen marker, and nothing prevents a release build from shipping them. No address is ever shown (verified: there is no bc1/tb1 string in the sources), so there is no direct funds risk. A tester's screenshot or a pre-release build can still be mistaken for real data.

**Fix.**
- Show a visible stand-in banner on the dashboard.
- Gate the fixtures behind a `stand-in` cargo feature that the release flake derivations reject. For example, a `--release` build fails with `compile_error!` unless A1/A2 are wired, or the flake asserts the feature is off.

### A-M9. The unwrap gate can be bypassed by a local `#[allow]`, and the check does not look for one
`scripts/check-unwrap-deny.sh:30-45`

The modules use `#![deny(...)]`, which an item-level `#[allow(clippy::unwrap_used)]` overrides silently. The script checks only that the deny line is present. Today the only `allow` is in `launcher.rs:572`, on a `#[cfg(test)]` module, which is legitimate.

**Fix.** Fail on any `allow(clippy::unwrap_used` or `allow(clippy::expect_used` in `crates/*/src` that is not inside a `#[cfg(test)]` module.

## Nit

### A-N1. A dependency writes to stderr without `--diagnostic`
Observed under Xvfb: "Error watching for xdg desktop settings: Failed to connect to address `unix:path=/run/user/0/bus`…". It comes from a dependency (the D-Bus settings watch) and appears without `--diagnostic`. It is harmless and holds no wallet data, but G-5a says diagnostics are written only on request. Note it or filter it.

### A-N2. A missed fixture lookup renders the wrong screen silently
`crates/mr-gui/src/screenshot.rs:103-121`

`open()` renders the start screen when the fixture lookup or navigation fails. After a fixture rename followed by `REFUGIUM_UPDATE_GOLDENS=1`, a golden can freeze the wrong screen under the right name.

**Fix.** Make the harness fail when a shot's set-up fails.

### A-N3. Doc-only PRs get no CI run
`.github/workflows/ci.yml:38-41`

`paths-ignore: ['**/*.md']` means README-only PRs get no CI run. If branch protection later requires these checks, such PRs are blocked. Both repos are private, so fork-PR exposure of the self-hosted runners does not apply.
