# GUI M1 shell: R1 fold report

Folds `design/agent-reports/GUI-M1-shell-R1.md` (0 Critical / 11 Important / 14 Minor / 6 Nit) into `mr-gui`
on branch `gui-fix1` (base `1dd8e7f`). Every finding was checked against the code and the authoritative sources
before acting:
- Slint 1.18.1 and i-slint-core 1.18.1 in `~/.cargo/registry`;
- Nix 2.34.6 source (`src/libstore/unix/build/derivation-builder.cc`, `src/libstore/daemon.cc`,
  `src/libfetchers/git-utils.cc`) plus probes on Nix 2.34.6 here;
- cargo-deny 0.20.2 source (`src/git.rs`, `src/advisories/helpers/db.rs`);
- GitHub Actions tag refs (`git ls-remote`).

Commits on top of `1dd8e7f`:

| Commit | Content |
|---|---|
| `30f1c62` | I1, I2, I3, the wizard/dashboard scrolling risk, M2, M3, M9, M11 (`--check-libs`), N1, N3, N6 |
| `1c13e1f` | M1, I9 |
| `9a2b7d3` | I4, M4 |
| `ddcd13f` | I5, I6, I7, I8 (CI, flake, `g13-repro.sh`, `g8-portable-check.sh`, `ci-fetch.sh`) |
| `2fc3060` | I10, I11, M7, M11 (README), M12 (documented) |
| `7e79e96` | G-13 finding from the first real run: crane-utils' build dir remapped |
| (last) | this report |

## Findings

| Id | Verdict | Evidence | Fix |
|---|---|---|---|
| I1 | Confirmed | `supervise` threw away a `FirstFrame` that `drain()` read after `try_wait` saw the exit. Reproduced deterministically with a fake `Supervised` child that exits with the record already queued. | `30f1c62`. `drain` returns whether it saw the frame; that case is `AfterFrame { ran_for: 0 }`. Tests: unit `first_frame_then_immediate_exit_is_after_the_frame`; integration `signal_then_immediate_exit_is_never_a_start_failure` (200 real children). |
| I2 | Confirmed | `refresh()` never cleared `active_profile`; the sidebar was shown on `open-from-plates` and `report-compromise`. | `30f1c62`. `AppView::shows_profile_chrome`. The start flows get a `StartFlowHeader` (brand and "Back to start"), with no sidebar, band or footer. Tests: `start_flows_carry_no_profile_chrome` (model), `start_flows_show_no_profile_chrome` (rendered tree), and a new golden `shell-open-from-plates`. |
| I3 | Confirmed | `if !root.narrow: Text { tagline }`. | `30f1c62`. The narrow footer wraps the tagline onto a second line. Test: `narrow_footer_keeps_the_tagline`. |
| Wizard/dashboard scroll risk | Confirmed (a real bug, not the suspected one) | From the Slint source: focus does scroll. `publish_focus_item` calls `try_scroll_into_visible` on every accepted focus-in, Tab included, and that calls `Flickable::reveal_points` on each Flickable ancestor. It can only scroll as far as `content-height`. The shell's Flickable got `content-height` from `Content`'s preferred height, which is 0 (Content is not a layout). The wizard's `StepBody` also under-reported its height (1012 against 1050 px), so its last rows and the Continue button were unreachable by wheel and by Tab. The focus ring was also clipped by 4 px at the viewport edges. | `30f1c62`. The wizard has its own Flickable over a real layout. `StepBody` has an end-marker min-height; vertical centring is removed. Each FocusScope covers its ring. Test: new `tests/scroll.rs`, at 1440x1080 and 720x1080, for the dashboard, the long refusals step and every step of the clean draft. Each Tab must leave exactly one ring inside the content area above the footer, every control must be reached, and the wheel must reach the last control. Headless only; see "Not verified here". |
| I4 | Confirmed | cargo-deny 0.20.2 `git.rs` `fetch_repo` does `clone --depth=1 --branch main`, or `fetch --depth=1 +main:main` then `reset --hard FETCH_HEAD`, so only upstream's tip is present. | `9a2b7d3`. `deny.sh` fetches the pinned commit by id, checks out `--detach`, and verifies `HEAD == pin`. It sets FETCH_HEAD's mtime (cargo-deny's staleness clock, `get_fetch_time`) to now, because the age that matters is the commit's, which the script checks itself. Verified with a pin three commits behind upstream's tip, from an empty db dir. |
| I5 | Confirmed | Workflow-level `env` held `GIT_CONFIG_KEY_0` with the token. Actions were pinned by tag or branch. | `ddcd13f`. No secret in workflow or job env. One `Fetch dependencies` step per job runs `scripts/ci-fetch.sh` with `MR_READ_TOKEN` in that step's env only. It tries the runner's own credentials first (`git ls-remote`, prompts and ssh in batch mode), then the token through `GIT_CONFIG_*` scoped to the mnemonic-refugium URL, and fails with a clear message when neither reads the repo. It then runs `cargo fetch --locked` for all targets (and with `--nix` evaluates the flake, which puts the mr-codec git input in Nix's git cache: Nix 2.34 fetches remotes with the git CLI, `git-utils.cc`). Every later step runs with `CARGO_NET_OFFLINE=true`. `persist-credentials: false` on checkout. Every third-party action is pinned by commit SHA: checkout v4.4.0, upload-artifact v4.6.2, rust-cache v2.9.2, install-nix-action v31.11.1; taiki-e was already pinned. dtolnay is dropped for plain `rustup`. The coordinator's CI evidence is covered too: (1) deny failed offline because the git dep was never fetched, and the policy job now fetches first; (2) clippy failed because fontconfig was not found on the self-hosted VM, and every Linux job now runs in the flake devShell (`nix develop .# -c …`), with no apt step. |
| I6 | Confirmed | Probed here: Nix clears the builder environment (TZ never arrives). `impure-env` reaches fixed-output derivations only (`derivation-builder.cc`). With `build-users-group = nixbld`, an unsandboxed build still runs as nixbld. | `ddcd13f`. `g13-repro.sh` rewritten (design below). The variations are now real and asserted from the builds' own `g13-probe:` lines, which `preBuild` prints. Seen here: A `uid=1000 tz=UTC dir=/build`; B `uid=0 tz=JST dir=/var/lib/refugium-g13-build/nix-…`. The script fails if any of uid, zone or build dir is the same in A and B. |
| I7 | Confirmed | `mkdir /var/lib/...` needs root; restricted options can be ignored with a warning (`daemon.cc`: "ignoring the client-specified setting"). | `ddcd13f`. The build dir must already exist, be owned by the caller, not be world-writable, and sort after `/nix`; the script checks each and fails otherwise (an admin creates it once; the hosted path does it with sudo). Neither clean store goes through the daemon (A is a chroot store, B a local store inside a namespace), so trusted-users plays no part. A log containing "ignoring the client-specified setting" or "ignoring untrusted" still fails the run. A is forced `--option sandbox true`. Missing Nix, flakes or user namespaces fail loudly. |
| I8 | Confirmed | `.#linux-portable` had never been built; there was no G-8 gate. | `ddcd13f`. `.#linux-portable` is now the default package and the first G-13 target. Built here (`/nix/store/34wdfy2l…-mr-gui-portable-0.1.0-dev`); it passes the new `scripts/g8-portable-check.sh`: highest `GLIBC_2.28`; `DT_NEEDED` = libfontconfig, libm, libc, libpthread, libdl; interpreter `/lib64/ld-linux-x86-64.so.2`; no RUNPATH. It runs on this Ubuntu host. Self-test: the Nix-native build fails it (GLIBC_2.43, `/nix/store` interpreter and RUNPATH), and CI runs that as `--expect-fail`. The Nix-native output is renamed `.#linux-nix-native` and labelled "not shipped; Sitting image only". |
| I9 | Confirmed | Every launcher test used `assume-window-system` plus a message-child hook; `xvfb-smoke.sh` was not in CI. | `1c13e1f`. New `tests/xvfb.rs` (4 tests, `#[ignore]`d, run by `scripts/xvfb-tests.sh`, CI job `xvfb` in `nix develop .#xvfb`). It runs the real launcher, real UI child (femtovg, and software) and real message-only child under Xvfb. Two debug-only hooks fail at the first real draw or crash 300 ms after it. The message window is found on the Xvfb framebuffer (XWD) and compared pixel for pixel with a headless render of the spec's text; a one-character mutation of the text is caught ("6 pixels differ"). Any file under HOME, XDG or TMPDIR fails, and so does any helper being run. |
| I10 | Confirmed | Only the size of `shell-start` was checked at 1.5x and 2x, and nothing checked fallback. | `2fc3060`. Goldens for all 32 screens at 1, 1.5 and 2 (96 PNGs, png `Compression::High`, 32 MB; the re-encoded 1x goldens are pixel-identical to the old ones). Each scale is its own test. New `tests/fonts.rs` walks every rendered screen's item tree (i-slint-core `HasFont::font_request`, so inherited families and weights resolve as Slint resolves them). Each text item's face is matched among the app's own TTFs by name-table family and OS/2 weight, and every character must be in that face's cmap (skrifa). Mutations caught: a CJK character in the tagline; a `font-family: "DejaVu Sans"`. |
| I11 | Confirmed | `tests/launcher.rs` is Linux-only; the Windows CI ran the MSVC host. | `2fc3060`. New `tests/launcher_windows.rs`. A `message-box-readback` debug hook reads the real `MessageBoxW` window's caption and text back (`FindWindowExW` with class `#32770` and this process's pid, `GetDlgItemTextW(0xFFFF)`) and closes it. The tests compare them with `texts::crash_message` and `start_failure_message`, and add the clean run, no-write, and G-5a's three console cases (redirected; terminal, by `CreateProcessW` with no handles under a fresh console, read back with `ReadConsoleOutputCharacterW`; Explorer, with no console). The CI `windows` job runs the `1.92.0-x86_64-pc-windows-gnu` host toolchain with `--target x86_64-pc-windows-gnu`. Here: cross-built in the devShell and run under Wine 11.0 + Xvfb, where all 5 pass. A caption mutation fails two of them. It found a real issue: see "G-5a child console" below. |
| M1 | Confirmed | 1.18.1 `winitwindowadapter.rs`: the filter runs before `draw()`; `renderer/sw.rs` returns `Ok` without a surface. | `1c13e1f`. The software path signals from a zero-delay timer only if the window is then visible with a non-zero size. The femtovg path signals after `AfterRendering`. A draw error exits the loop before the timer's turn. **Addendum change proposed** (below). |
| M2 | Confirmed | `lines()` stopped at the first non-UTF-8 byte. | `30f1c62`. `read_until(b'\n')` with lossy decoding. Test `non_utf8_output_does_not_stop_the_reader`. |
| M3 | Confirmed | `eprintln!` panics on a closed stderr. | `30f1c62`. `diagnostics::to_stderr` and `to_stdout` ignore write errors. Test `a_closed_stderr_does_not_stop_the_message`. |
| M4 | Confirmed | Fixed-string grep matched the comment in `lib.rs`; the glob skipped nested modules. | `9a2b7d3`. A line-anchored regex, over every `.rs` file under `src/` (a nested module carries its own deny, which is stricter than "children of a denied module"). Mutations caught: a commented-out deny; a new `src/zz/mod.rs`. |
| M5 | Confirmed, not folded | The pair list is hand-written. | Open. Deriving the pairs from the rendered tree needs each Text's nearest opaque ancestor background, through Slint internals. That is not cheap, so it is left to the next pass. |
| M6 | Partly folded | | `tests/scroll.rs` Tab-traverses the dashboard and the wizard at 720 px too. The narrow shell start screen and the message window's Close button are still not traversed. Open. |
| M7 | Confirmed | UI §5.1: "every amber state also has an icon". | `2fc3060`. New `ActionNotice` widget (amber warning icon and amber text), used for the testnet3 notice in the sidebar and on the start card. The goldens show it. |
| M8 | Confirmed, not folded | The G-3 font sha256s and the instancing script are not in the repo. | Open: the implementer's notes holding them are not available here. |
| M9 | Confirmed | wayland-sys 0.31 `cursor.rs` `expect`s `libwayland-cursor.so.0`; `libwayland-egl` is GL-only. | `30f1c62`. `libwayland-cursor.so.0` is in the Wayland set (with its packages); `libwayland-egl.so.1` moved to the Wayland GL set. **Addendum change proposed.** |
| M10 | Confirmed, not folded | `.#linux-nix-native` has no RUNPATH for the dlopen'd set. | Open. It is relabelled not-shipped; the `patchelf --add-rpath` fix belongs with the Sitting image work (G-15), where it can be tested on NixOS. |
| M11 | Confirmed | | `30f1c62`: `--check-libs` exits 1 when the window-system set is incomplete (tests `check_libs_prints_the_sets` and `check_libs_without_a_display_fails`). `2fc3060`: the README states the residuals (fontconfig and GL shader caches, `--screenshot` output, OS crash collectors) and replaces `xvfb-smoke.sh` with `xvfb-tests.sh`. |
| M12 | Confirmed | | `2fc3060`. Documented in the README and here: the no-write tests watch the user's own directories, not systemd-coredump, apport or WER. Plan A5 must close that. |
| M13 | Confirmed, not folded | | Open A0 work: the vector-replay test crate, and running mr-codec's tests on 1.92.0. |
| M14 | Confirmed, not folded | | Open. `accessibility.rs` gained the start-flow case only. |
| N1 | Confirmed | | `30f1c62`. The scale must be in [0.5, 4], or the usage text is shown. |
| N2 | Confirmed | | Documented here: a child exiting 0 before its signal is treated as a failure, so the software UI is tried once. A user closing the window in the first moments sees it reopen once. Left as is; the UI owner may decide. |
| N3 | Confirmed | | `30f1c62`. The tautology was removed; `software_switch_by_environment` checks the status and that nothing was written. |
| N4 | Confirmed, accepted | | `codec-check.sh --self-test` stays synthetic. A real duplicate needs a second git source of a codec in the lock. |
| N5 | Confirmed, question | | `NetworkBand` is a tag at 13 px; UI §5.2 says 12 px for tags. The UI owner should choose. Not changed (it would move every non-mainnet golden). |
| N6 | Confirmed | | `30f1c62`. `ran_for` is taken before the drain. |

## G-13 as built (I6, I7, I8)

For each target, two clones of HEAD at different paths each build in their own clean, empty store. Substitution
from cache.nixos.org is allowed; G-13 covers what is not substituted.

- **A** is a chroot store, `--store <work>/store-a --option sandbox true`. A diverted store always builds sandboxed
  (2.34 `derivation-builder.cc`). The builder runs as uid 1000, in `/build`, with no `/etc/localtime` (UTC).
- **B** runs inside `unshare -Urm`.
  - An empty directory is bind-mounted over `/nix`, seeded only with this Nix's closure (`nix-store --dump-db` /
    `--load-db`).
  - It is used as a local store with `sandbox = false`, `build-users-group =` (empty) and
    `build-dir = /var/lib/refugium-g13-build`.
  - A different zoneinfo file (Asia/Tokyo) is bind-mounted over the target of `/etc/localtime`.
  - The builder runs as the namespace's uid 0, in `/var/lib/refugium-g13-build/nix-…`, in JST.
- **Asserted:**
  - the flake's derivations print `g13-probe: uid= tz= dir=`, and A and B must differ in all three, with B under the
    build dir;
  - the `.drv` paths of both checkouts must be equal, and so must the output paths;
  - every path each store built itself (`ultimate` in `nix path-info --all --json`, `.drv` excluded) must exist in
    both stores with the same NAR hash; otherwise the run fails and diffoscope runs when installed;
  - then G-8's gates run on the portable binary.
- **Probed here** with a tiny flake (stdenv derivations):
  - the honest target is identical in both stores (2 locally built paths each);
  - planted outputs embedding `date +%Z`, `id -u` or `$PWD` each fail with their NAR hashes listed.
- **The real run here**, `linux-portable windows`, at `2fc3060` (about 1.5 h on 4 cores):
  - every precondition passed;
  - the probes differed as required (A `uid=1000 tz=UTC dir=/build/source`; B `uid=0 tz=JST
    dir=/var/lib/refugium-g13-build/nix-…/source`);
  - each store built 967 paths itself;
  - 966 were identical, including both shipped binaries (`mr-gui-portable` sha256 `84c3650d…` in both stores) and
    the whole vendor tree;
  - **one differed, and the gate failed as it should**: `crane-utils-0.0.1`, crane's own helper tools (build-time
    only, not shipped), whose panic paths embed `$NIX_BUILD_TOP` (`/build/cargo-vendor-dir/...` against
    `/var/lib/refugium-g13-build/nix-…/cargo-vendor-dir/...`).

  This is exactly what G-13's "every non-Refugium derivation" clause is for; the old top-level `--rebuild` could not
  have seen it.
  - Fixed in `7e79e96`: crane's scope is overridden so `craneUtils` builds with
    `--remap-path-prefix=$NIX_BUILD_TOP=/build`. A sandboxed build followed by an unsandboxed `--rebuild` with
    `build-dir=/var/lib/refugium-g13-build` now agrees.
  - Re-run at `7e79e96`: **passed**, exit 0. The probes differed again; each store built 967 paths, all with
    identical NAR hashes. G-8 passed on the portable binary (highest `GLIBC_2.28`; `DT_NEEDED` libfontconfig, libm,
    libc, libpthread, libdl; `/lib64` interpreter; no RUNPATH). `SHA256SUMS`:
    `84c3650dbb288cd441c00f311925292db2a4dc7a04625a09f5a5420ff9864282  linux-portable/bin/mr-gui` and
    `d495a1ed763753520527674d64a651fdc1a811a2700a0813af2cfcf8a8144308  windows/bin/mr-gui.exe`.
    `linux-nix-native` (not shipped) was not run here, for time; CI runs all three targets.

## Proposed addendum changes (for the addendum owner; the addendum is not edited here)

1. **G-13, the second build.** Replace "a `--rebuild` from a second checkout" with "a fresh build, from a second
   checkout, in a second clean, empty store". `nix build --rebuild` needs the outputs already valid in the same store
   (the opposite of "clean, empty"), and it rebuilds only the top derivation. Comparing the NAR hash of every locally
   built path across the two stores is stronger.
2. **G-13, "a different TZ".** Name the mechanism: the zone comes from `/etc/localtime`, which an unsandboxed builder
   reads. The TZ variable cannot be used: Nix clears the builder's environment, and `impure-env` reaches only
   fixed-output derivations.
3. **G-13, "a different user".** Under a sandbox the builder is uid 1000. Unsandboxed with no build users, it is the
   invoking uid, made uid 0 by a user namespace. State that variation, and add the asserted `g13-probe` line as the
   evidence the variations happened.
4. **G-13 preconditions** for the CI host:
   - unprivileged user namespaces (on Ubuntu 24.04, `kernel.apparmor_restrict_unprivileged_userns=0` or an AppArmor
     profile for the runner);
   - a runner-owned `/var/lib/refugium-g13-build` (0755) created by an admin;
   - network access to cache.nixos.org.

   Trusted-users is no longer needed, since neither store goes through the daemon.
5. **G-4, the software renderer's first-frame rule (M1).**
   - femtovg: signal after `AfterRendering`.
   - Software: signal from a zero-delay timer armed at the first `RedrawRequested`, and only if the window is then
     visible with a non-zero size. A draw error ends the loop before that timer runs.

   This replaces the documented "Resized-based" rule.
6. **G-8, the Wayland set (M9).**
   - The window-system set is `libwayland-client.so.0`, `libwayland-cursor.so.0` (winit's sctk `expect`s it) and
     `libxkbcommon.so.0`.
   - `libwayland-egl.so.1` belongs to the GL set (with `libEGL.so.1`), so a missing GL library alone does not end the
     start.
7. **G-5a, the child's console.** Replace "so the child never calls `AttachConsole` itself" with "the child applies
   the launcher's same unusable-handle check to the stderr it inherited, and attaches to its parent's (the launcher's)
   console only when that check fails". Under Wine 11 the inherited console handle failed the check, and the child's
   lines were lost until the child attached (`tests/launcher_windows.rs`
   `diagnostic_from_a_terminal_and_from_explorer` fails without it). Real Windows 10 and 11 may never take the branch;
   the native CI run will show it.
8. **G-18, the empty fontconfig.** Restate the existing deviation: "an empty configuration" is impossible because
   fontique 0.11.1 panics with no font at all (`fontconfig.rs:685`). The configuration lists only the app's own font
   directory. Fallback is then detected per text item against its own face's cmap (`tests/fonts.rs`), not by fontconfig.
9. **G-8's CI gates** also check the interpreter (`/lib64/ld-linux-x86-64.so.2`) and the absence of RUNPATH/RPATH,
   which G-8 states but did not list as gates.

## Checks (captured once to a file)

One script (`final.sh`, scratch) ran every check once at `2fc3060` into one log, then grepped. Every step exited 0:

| Check | Result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` (Linux) | clean |
| the same with `--target x86_64-pc-windows-gnu`, in `nix develop` | clean |
| `cargo nextest run --locked --workspace --all-targets` | 142 passed, 4 skipped (the Xvfb tests, run next) |
| `cargo test --doc` | ok |
| `scripts/xvfb-tests.sh` (host Xvfb, Ubuntu Mesa via `LD_LIBRARY_PATH`) | 4 passed |
| `codec-check.sh`, `--self-test` | ok |
| `deny.sh --self-test` | advisories, bans, sources ok; planted ban fails |
| `check-unwrap-deny.sh` | static ok; planted unwraps fail clippy in mr-gui and refugium-view |
| `launcher_windows` cross-built in the devShell, run under Wine 11.0 + Xvfb | 5 passed |
| `g8-portable-check.sh` on the built `.#linux-portable` | passed (and the Nix-native build fails it, as it must) |
| `g13-repro.sh linux-portable windows` at `2fc3060` | failed on `crane-utils` (a real finding, fixed in `7e79e96`) |
| `g13-repro.sh linux-portable windows` at `7e79e96` | passed: 967 locally built paths identical in both clean stores |

The build profile was `CARGO_PROFILE_{DEV,TEST}_DEBUG=line-tables-only` from the environment (disk; test binaries
were about 580 MB each with full debug info). This does not change `debug_assertions` or `opt-level`.

## Not verified here, and why

- **The GitHub Actions workflow itself.** It has not been run here. It is YAML-valid; the action SHAs come from
  `git ls-remote`. The jobs' commands were run locally: `ci-fetch.sh` and its failure message, `deny.sh`, codec-check,
  unwrap-deny, the devShell `cargo clippy --target x86_64-pc-windows-gnu`, and the G-13 mechanism.
- **Native Windows.**
  - `tests/launcher_windows.rs` passed under Wine 11.0 only, not on Windows 10 or 11.
  - The console tests depend on console semantics that Wine only approximates, notably whether an inherited console
    handle is writable by an unattached GUI child (proposed change 7).
  - The native CI `windows` job is the real check.
  - That job's use of the gnu host toolchain on the self-hosted VM is unverified. It assumes `rustup` exists there
    ~~and that the toolchain's self-contained mingw linker suffices; no C dependency needs a separate gcc on Windows,
    as far as the build graph shows.~~ **[Correction, GUI-M1-ci-fix.md: wrong.** secp256k1-sys (via bitcoin 0.32)
    compiles C through cc-rs, and rust-mingw's gcc only links; raw-dylib (windows-link) also needs dlltool and `as`
    on PATH. The job now provides a pinned MinGW-w64 (`scripts/ci-windows-mingw.sh`); R2 A-I2.**]**
- **A real-window Tab and scroll check under Xvfb.**
  - `tests/scroll.rs` runs on the headless software platform.
  - The behaviour under test (`try_scroll_into_visible`, `reveal_points`, Flickable geometry) is i-slint-core code
    shared by every backend, so a winit-backed run would exercise the same logic. No such run was made.
- **The Xvfb CI job's devShell.** It was evaluated but not realised here (disk). The local Xvfb run used the host's
  Xvfb and a Mesa from Ubuntu packages. The devShell's Mesa/EGL vendor paths are taken from nixpkgs' layout, not
  exercised. **[Added, GUI-M1-ci-fix.md:** realised since, the devShell failed all 4 tests on fontconfig cache writes
  (its `makeFontsConf` file scanned host font dirs and had no cache valid for fontconfig 2.18). The host run passed
  only because `/var/cache/fontconfig` already held version-12 caches. Fixed in `flake.nix`; R2 A-I1.**]**
- **G-13 on the self-hosted runner.** Whether its kernel or AppArmor allows `unshare -Urm` is unknown; the script
  fails loudly if not. The hosted path relaxes AppArmor with sudo.
- **M10** (Nix-native RUNPATH on NixOS), **M5**, **M8**, **M13** and **M14** remain open as listed.
