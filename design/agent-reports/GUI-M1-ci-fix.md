# GUI-M1 CI fix: run 37449468008 (head c755e58), plus R2 A-I1..A-I3 and the A-M items in the same files

Branch `gui-ci`, worktree `/home/claude/wt/ci`. All local runs: `CARGO_TARGET_DIR=/home/claude/target/ci`,
line-tables-only debuginfo, debug profile (never `--release`). Logs: `/home/claude/scratch-ci/logs/`
(`verify2.log` is the final single capture of every changed job that can run here).

Run 37449468008 on c755e58: `linux` passed; `windows`, `real windows (Xvfb)`, `deny, codec check, unwrap deny`
and `G-13 + G-8` failed. Four separate root causes, below, then the review items.

## 1. windows: `error calling dlltool 'dlltool.exe': program not found`

**Root cause (evidence).**
- windows-link 0.2.1 (under windows-result 0.4.1 and windows-strings 0.5.1) links with `kind = "raw-dylib"`. On a
  `*-windows-gnu` target rustc writes those import libraries with binutils' dlltool
  (rustc 1.92.0 `compiler/rustc_codegen_ssa/src/back/archive.rs`, `create_dll_import_lib` →
  `create_mingw_dll_import_lib`). It finds dlltool ONLY via `-C dlltool=` or PATH (`find_binutils_dlltool`,
  lines 273-307); it never looks in the toolchain's own `self-contained` dir.
- rust-mingw 1.92.0 (`rust-mingw-1.92.0-x86_64-pc-windows-gnu.tar.xz`, sha256 `24877371…294e`, matching
  static.rust-lang.org's `.sha256`) does ship `lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained/dlltool.exe`,
  GNU Binutils 2.42, but no `as.exe`. GNU dlltool runs the assembler (binutils `dlltool.c`: `gen_lib_file` →
  `make_head`/`make_tail` → `assemble_file` → `run(as_name)`, `as_name = deduce_name("as")`: next to dlltool,
  else PATH). Under Wine, rust-mingw's dlltool alone, with rustc's exact arguments, fails with
  `dlltool.exe: CreateProcess` (and still leaves a partial `libprobe.a`).
- A second gap, found by R2 (A-I2) and confirmed with `cargo tree --target x86_64-pc-windows-gnu -i cc`:
  `secp256k1-sys 0.10.1` (← secp256k1 ← bitcoin 0.32 ← md-codec, mk-codec, mr-codec, miniscript) compiles C with
  cc 1.6.0, which picks `gcc`. rust-mingw's `x86_64-w64-mingw32-gcc.exe` is a link driver only (its
  `GCC-WARNING.txt`: "cannot be used for compiling C files"). The job would have failed there next.

**Fix.** `scripts/ci-windows-mingw.sh`, a new step in the windows job right after the toolchain install:
- Downloads the MinGW-w64 build Rust 1.92.0's own CI uses for its windows-gnu dist
  (`src/ci/scripts/install-mingw.sh`: `x86_64-14.1.0-release-posix-seh-msvcrt-rt_v12-rev0.7z`, from
  niXman/mingw-builds-binaries), pinned by sha256 (`bc0de432…4df1`), and 7-Zip's standalone `7zr.exe` 25.01
  (ip7z/7zip GitHub release, sha256 `27cbe3d5…0875`) to extract it, so nothing depends on which formats the host's
  `tar.exe` reads.
- The extracted tree (13,506 files) is pinned too, by one digest over every file (sha256 of the C-sorted
  `sha256sum` list, `98470afe…adf5`), checked after extraction and on every cache hit; a partial or altered cache is
  rebuilt. Cache: `$RUNNER_TOOL_CACHE/refugium-mingw/<rel>` (runner-writable; no admin).
- Its `dlltool.exe` and `libwinpthread-1.dll` are byte-identical to rust-mingw 1.92.0's (sha256 `e0873d70…`,
  `bdc356a5…`); the script asserts that against the installed toolchain when the component is present.
- Smoke tests before the build: dlltool exactly as rustc invokes it (any stderr is a failure, as in rustc), and
  `x86_64-w64-mingw32-gcc -c` on a C file. Then `bin` goes on PATH (`$GITHUB_PATH`) and
  `CC_x86_64_pc_windows_gnu`/`AR_x86_64_pc_windows_gnu` are set to it (`$GITHUB_ENV`), so cc-rs never picks
  another MinGW (windows-latest ships one). With this gcc on PATH, rustc links through it rather than the
  self-contained copy (`link.rs` `detect_self_contained_mingw`), the normal windows-gnu set-up. The shipped Windows
  binary is unaffected: it is the flake's cross build (G-12).

**Checkout's safe.directory.** Not a failure: both the main and post `actions/checkout` steps logged
`##[error]error: could not lock config file C:\ci\wallet-git\gitconfig: Permission denied` and continued
("Failed to initialize safe directory", step conclusion success). checkout overrides HOME for a temporary global
config, but `GIT_CONFIG_GLOBAL` takes precedence, so it tried the read-only file. It is not needed: the runner user
owns the workspace (`scripts/ci-fetch.sh`'s `git rev-parse` in the repo succeeded in the same job, and it fails the
job on "dubious ownership"). The windows checkout now passes `set-safe-directory: false`, which skips both the main
and the post step's write (checked in checkout's source at the pinned SHA, `src/git-source-provider.ts`:
`if (settings.setSafeDirectory)` and `stateHelper.PostSetSafeDirectory`). Nothing writes the read-only file.

**Verified here.**
- Under Wine 11.0 (pinned nixpkgs): the script's real logic, with only the `.exe` invocations prefixed by `wine`:
  fresh install (download, both sha256s, 7zr extraction, tree digest), cache hit, and a corrupted cache file (rebuilt).
  dlltool with rustc's arguments writes an import library with empty stderr; gcc compiles C; the rust-mingw
  equality check passes.
- The negative control above (rust-mingw's dlltool without `as`) fails.
- The workspace's Windows build (`cargo test --no-run --target x86_64-pc-windows-gnu`, raw-dylib and secp256k1-sys
  included) builds in the flake devShell (`verify2.log`).

**Only the real runner can confirm:** that `7zr.exe`, `sha256sum`, `xargs`, `/usr/bin/find`, `/usr/bin/sort` and
`curl` behave in Git for Windows' bash as here; the first-run extraction time (Defender scans 13.5k files); that
rustc, cc-rs and the link succeed natively; and that no ##[error] annotation remains from checkout.

## 2. real windows (Xvfb): all 4 tests fail on fontconfig cache files

**Root cause (evidence).**
- The UI's fontique 0.11.1 (`src/backend/fontconfig.rs`) runs `FcInitLoadConfig` then `FcConfigBuildFonts`.
  fontconfig 2.18.3 (the shell's, cache version 12, `meson.build: cacheversion = 12`) rebuilds the cache of every
  font dir without a valid one and writes it to the first writable `<cachedir>` (`fccache.c` `FcDirCacheWrite`), with
  `CACHEDIR.TAG` and compatibility symlinks `cache-9..11` (`FC_CACHE_MIN_COMPAT_VERSION` 9). Hence 4 files per dir.
- The xvfb shell's `FONTCONFIG_FILE` came from `pkgs.makeFontsConf`, which (its source, pinned nixpkgs) emits
  `<cachedir prefix="xdg">` first, `/var/cache/fontconfig`, `<include>/etc/fonts/conf.d`, and `<dir>`s for
  `/usr/share/fonts`, `/usr/local/share/fonts`, `~/.nix-profile/…`, the xdg font dir and two DejaVu store dirs.
  So it scanned the host's fonts, read the host's config, and had no prebuilt cache. The flake comment ("no host
  fonts") and the script comment ("prebuilt caches") were both wrong (R2 A-I1).
- Why local runs passed: this host's `/var/cache/fontconfig` already held `*.cache-12` files written at 08:30 today
  by an earlier root run, so every dir had a valid cache. The runner (non-root) has only Ubuntu's 2.15 caches.
- Reproduced here with no system cache (a private mount namespace binds an empty dir over
  `/var/cache/fontconfig`): 0/4, 117 files under `watched/cache/fontconfig/` (`xvfb-before.log`).

**What the spec says, and the decision.** UI §10.3 "Residual writes" (P-16) expects "the fontconfig user cache on
Linux" as a host's shared, non-secret cache, measured per platform by G-17; G-2 requires system fonts for fallback.
So the app must not stop fontconfig from scanning the user's fonts (that would drop G-2's fallback for user-typed
text), and fontique offers no hook between `FcInitLoadConfig` and `FcConfigBuildFonts` to make the build read-only.
On a real desktop the cache write happens only when the host's cache is stale. The test's job is to catch the
APP's own writes, so the test environment must be hermetic and complete, not the test weakened: no exemption is
added, and the test still fails on every file.

**Fix (`flake.nix`, xvfb shell).** A fonts.conf of its own: `<include>` of fontconfig's own `conf.d` only (no
`/etc/fonts`), `<dir>` the DejaVu store dir only (no host dirs), `<cachedir>` a store path built by this
fontconfig's `fc-cache` for exactly that dir (`pkgs.makeFontsCache`, as NixOS does), and the xdg cachedir LAST and
writable on purpose: if a cache were ever missing or stale, fontconfig would write there and the tests would fail,
rather than the gap going unseen. Comments corrected (`flake.nix`, `scripts/xvfb-tests.sh`).

**Two more Xvfb fixes found while verifying.**
- A real race in the test: `expected_message` called `headless_window()` (Slint's `set_platform`) again whenever the
  real window's size changed while it was being mapped, and the second call panics "The platform has already been
  initialized" (seen once in `verify.log`). The headless window is now made once per process (`thread_local`
  `OnceCell`) and reused.
- R2 A-M3: the xvfb shell sets `REFUGIUM_XVFB_EXPECT_FEMTOVG=1` (llvmpipe gives GL there), and the crash test then
  requires `femtovg child ended: AfterFrame` and the software-render hint, so a broken GL stack can no longer pass
  through the software fallback unseen.

**Verified here.** With the empty `/var/cache/fontconfig`: 4/4 (`xvfb-after.log`) and 3 more runs in `verify2.log`.
Negative control: the same config minus the store `<cachedir>` fails `a_real_session_writes_nothing` with the cache
files listed (`xvfb-negative.log`). **Runner-only:** the job itself (Nix 2.35, non-root).

## 3. deny, codec check, unwrap deny: `codec-check: 2 copies of mr-codec`

**Root cause.** A false positive. CI sets `CARGO_TERM_COLOR=always`, so `cargo tree` coloured the "(*)" marker of a
package already printed (`mr-codec … \e[33m\e[2m(*)\e[39m\e[22m` in the log). The script's `sed 's/ (\*)$//'` did not
match, and one copy showed as two. Reproduced here with `CARGO_TERM_COLOR=always`: exit 1, same output.

**Fix.** `cargo tree --color never` in `scripts/codec-check.sh`, and `cargo clippy --color never` for the log that
`scripts/check-unwrap-deny.sh` greps (same latent class). Verified with `CARGO_TERM_COLOR=always`: codec-check,
its self-test, deny self-test and unwrap-deny all pass (`verify2.log`).

## 4. G-13 + G-8: `unshare -Urm fails: unprivileged user namespaces are disabled`

**Root cause.** A host prerequisite the workflow already lists: Ubuntu 24.04's
`kernel.apparmor_restrict_unprivileged_userns=1` (default) denies capabilities in unprivileged user namespaces.
B runs in `unshare -Urm`; A, a chroot store built by a non-root Nix in its sandbox, very likely needs them too
(not verified here: this host runs as root). The script's precondition check failed exactly as designed. This cannot be
fixed in the repo without bypassing the host's security policy, so it is left to the owner. G-13 is not weakened.

**Owner action needed (admin, on the Linux VM, with your typed approval):**
```
echo 'kernel.apparmor_restrict_unprivileged_userns = 0' | sudo tee /etc/sysctl.d/60-refugium-g13-userns.conf
sudo sysctl --system
sudo install -d -m 0755 -o runner -g runner /var/lib/refugium-g13-build   # if not done yet
```
(The hosted path already runs the same sysctl.) A narrower alternative is an AppArmor profile granting `userns,` to
the host's `/usr/bin/unshare` and to the Nix binary, but the Nix store path changes on every Nix upgrade, so the
sysctl is the maintainable choice on a dedicated CI VM.

**Repo changes.** `g13-repro.sh` now reports ALL missing host preconditions at once (userns, build dir, zoneinfo,
/etc/localtime), so one admin round fixes every gap; checked here with a fake failing `unshare` and a missing build
dir and zone (all three reported, exit 2). R2 A-M1: the default target list is `linux-portable windows
linux-nix-native` (`.#linux` no longer exists). R2 A-M2: the job's fetch, G-13 and G-8 steps run in a new
`devShells.g13` (cargo, python3, git, binutils, file), not on the runner's tools; Nix and `unshare` stay the host's
on purpose (B's store is seeded with the running Nix's closure; an AppArmor exception would name `/usr/bin/unshare`).
**Runner-only:** the whole G-13 run (about 1.5 h; not re-run here).

## R2 A-I3: the child's AttachConsole fallback could take the launcher's record pipe

- **Fix (`diagnostics.rs`, `child.rs`).** The UI child now calls `attach_parent_console_for_stderr_if_needed`, which
  saves `STD_INPUT_HANDLE` and `STD_OUTPUT_HANDLE` before `AttachConsole` and restores them with `SetStdHandle`
  after, so only stderr can move to the console; stdout stays the record pipe. The launcher's call is unchanged.
- **Test (`tests/launcher_windows.rs`).** `diagnostic_from_a_terminal_and_from_explorer` now asserts the verdict, not
  only exit 1. The message box is read from OUTSIDE the process (`FindWindowExW` by the child pid from
  `CreateProcessW`, caption and static text, then `WM_CLOSE`), because a launcher started without handles has no
  stdout for the `message-box-readback` hook. Terminal and Explorer: the box says `CRASH_HEADLINE`, never
  `START_FAILURE_HEADLINE`. Terminal: the console also shows `child ended: AfterFrame`, the crash headline and not the
  start-failure one. The clean Explorer run must show no box. A lost frame record would now turn the verdict into a
  start failure and fail the test.
- **Found and fixed while verifying under Wine:** `diagnostic_redirected_reaches_the_file` failed 1 run in 3 because
  the launcher and the child, sharing one stderr, interleaved mid-line ("refugium: refugium: child panic at …"):
  Rust's stderr is unbuffered and `write_fmt` writes piece by piece. `to_stderr`/`to_stdout` now format first and
  write once. Also, the outside reader first met the box before `MessageBoxW` had set its caption; it now waits for a
  visible box with caption and text.
- **Verified here:** cross-built in the devShell, run under Wine 11.0 + Xvfb: 5/5 in 6 consecutive runs.
  Wine does not show whether real Windows rebinds stdout on `AttachConsole`, so the save/restore is defensive and
  the native job is the real check.
- **Proposed addendum change (not an edit).** G-5a says "so the child never calls `AttachConsole` itself". Proposed:
  "the child applies the launcher's unusable-handle check to the stderr it inherited, and attaches to its parent's
  (the launcher's) console only when that check fails, keeping its stdin and stdout (the launcher's record pipe)
  as they were". This extends the fold report's proposed change 7; it stays a deviation until the addendum owner
  rules.

## R2 minors in the files touched

- **A-M6 (Known Folder writes).** The Windows no-write check now also snapshots the REAL `%LOCALAPPDATA%` and
  `%APPDATA%` (path, size, mtime; the harness's temp and target dirs left out) and fails on any file added or
  changed during a test. **Runner-only, and may go red:** if the GPU driver's shader cache (a §10.3 residual) or a
  runner process writes there during the run, the test lists the paths; that is a G-17 measurement for the owner,
  not something to exempt silently.
- **A-M9 (local allow).** `check-unwrap-deny.sh` now fails on any `allow`/`expect` of `clippy::unwrap_used`,
  `expect_used` or `restriction` in `crates/*/src` or `build.rs`, unless it is an outer attribute of a `mod` whose
  attributes include `#[cfg(test)]`; inner `#![allow]` always fails. Checked on a scratch copy: four planted forms
  fail, a `#[cfg(test)] mod` passes, the tree passes (works with mawk and gawk).
- A-M1, A-M2, A-M3: above.
- **Correction to GUI-M1-shell-R1-fold.md:** its claim that no C dependency needs gcc on Windows is struck through
  and corrected, and its Xvfb-devShell open item notes the A-I1 finding.

## Local verification (`verify2.log`, one capture)

fmt; nextest (workspace, all targets); doctests; clippy native and `--target x86_64-pc-windows-gnu`; the Windows
cross build of all targets; deny self-test, codec-check (+ self-test) and unwrap-deny with `CARGO_TERM_COLOR=always`;
`bash -n` of the new script; the g13 shell's tools; `scripts/xvfb-tests.sh` three times with no system font cache.

| Step | Result |
|---|---|
| `cargo fmt --all --check` | 0 |
| `cargo nextest run --locked --workspace --all-targets` | 142 passed, 4 skipped (the Xvfb tests, run below). In `verify2.log` this step hit "No space left on device" (the disk is shared); re-run alone after freeing my scratch: `verify2-nextest-rerun.log` |
| `cargo test --doc` | 0 |
| clippy native / `--target x86_64-pc-windows-gnu`, `-D warnings` | 0 / 0 |
| `cargo test --all-targets --target x86_64-pc-windows-gnu --no-run` (devShell) | 0 |
| deny `--self-test`, codec-check, codec-check `--self-test`, unwrap-deny (all with `CARGO_TERM_COLOR=always`) | 0, 0, 0, 0 |
| `scripts/xvfb-tests.sh`, empty `/var/cache/fontconfig`, x3 | 4/4, 4/4, 4/4 |
| `tests/launcher_windows.rs` under Wine 11.0 + Xvfb (separate logs `wine-lw-b1..6.log`) | 5/5 in 6 runs |
| `ci-windows-mingw.sh` under Wine (fresh, cached, corrupted cache) | 0, 0, 0 |

## Needs the real runners

1. Windows: the MinGW step (download, 7zr, digest, smoke tests) and the native build, tests (including the new
   verdict and Known-Folder assertions) and clippy; checkout without ##[error] annotations.
2. Linux Xvfb job in its devShell as the non-root runner.
3. The policy job with the colour fix.
4. G-13: blocked until the owner applies the userns sysctl (above); then the full run and the g13 devShell.
