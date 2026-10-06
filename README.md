# Refugium

Timelocked cold storage. A desktop wallet (`mr-gui`) for the `mr1` wallet-set format
from [mnemonic-refugium](https://github.com/bg002h/mnemonic-refugium): one engraved
bundle backs up every epoch of a wallet set, and the app shows where your coins rest
and what to do before each epoch opens to your heirs.

Status: design. Process: brainstorm, spec, plan, then code.

- UI spec (draft): [design/SPEC_ui_refugium_wallet.md](design/SPEC_ui_refugium_wallet.md)
- Mockups (sample data): https://claude.ai/artifact/QxUR3e8JftLsjoyyL2pE74
- Logo concept: [design/assets/refugium-logo-concept.png](design/assets/refugium-logo-concept.png)

Private until ready. Handles mainnet funds.

## Build, run and test (`mr-gui`, milestone M1: the shell)

The workspace pins Rust 1.92.0 (`rust-toolchain.toml`) and Slint 1.18.1. It
depends on `mr-codec` from the private mnemonic-refugium repo by git rev, fetched
through the git CLI (`.cargo/config.toml`), so your git credentials must reach it.
On Linux the build links libfontconfig (Debian: `libfontconfig1-dev`).

```sh
cargo run -p mr-gui                       # the launcher; it starts the UI child
cargo run -p mr-gui -- --software-render  # skip femtovg (OpenGL)
cargo run -p mr-gui -- --diagnostic       # progress and failures on stderr
cargo run -p mr-gui -- --check-libs       # Linux: report missing window-system/GL libraries
cargo run -p mr-gui -- --screenshot DIR [SCALE]   # headless PNGs of the shell screens
```

The app writes no log file and no settings. A crash or a failed start shows a
short message window (or the stderr text) and nothing else. It is not true that
nothing at all touches the disk: UI §10.3's residuals remain (fontconfig's cache,
and on some drivers a GL shader cache), and `--screenshot DIR` writes its PNGs to
DIR. A crash under `panic = "abort"` may also leave a core dump or WER report
where the OS keeps them (plan A5 turns those off); the no-write tests watch the
user's own directories only.

Tests (debug profile at `opt-level = 2`, so `debug_assertions` and the
test hooks stay on; never use `--release` for tests):

```sh
cargo nextest run --locked                     # behaviour, accessibility, keyboard, scrolling,
                                               # contrast, fonts (G-18 fallback), launcher,
                                               # screenshot goldens at 1x, 1.5x and 2x
REFUGIUM_UPDATE_GOLDENS=1 cargo nextest run --locked -E 'binary(screenshots)'
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
scripts/deny.sh [--self-test]                  # cargo-deny, pinned advisory DB, offline
scripts/codec-check.sh [--self-test]           # one copy of each codec (ms-codec excepted)
scripts/check-unwrap-deny.sh [--static-only]   # unwrap/expect denied per module
nix develop .#xvfb -c scripts/xvfb-tests.sh    # real windows under Xvfb: crash, start
                                               # failure, message window, nothing written
scripts/g13-repro.sh [target ...]              # G-13: two clean stores per target (needs Nix,
                                               # user namespaces, /var/lib/refugium-g13-build)
scripts/g8-portable-check.sh BINARY            # G-8: glibc <= 2.28, DT_NEEDED allow-list
scripts/ci-fetch.sh [--nix]                    # CI: the one online, credentialed step
```

Windows: `tests/launcher_windows.rs` drives the real `MessageBoxW` (read back
through a debug-only hook) and G-5a's three console cases. CI runs it natively on
the `x86_64-pc-windows-gnu` host toolchain. Locally it cross-builds in the devShell
(`cargo test --target x86_64-pc-windows-gnu -p mr-gui --test launcher_windows
--no-run`) and runs under Wine with an X server (an approximation of Windows).

Reproducible release builds come from the flake: `nix build .#linux-portable`
(the shipped Linux binary: zig, glibc 2.28 baseline) and `nix build .#windows`
(x86_64-pc-windows-gnu through mingw). `.#linux-nix-native` is the Sitting
image's Nix-native build and is never shipped to ordinary distros (G-8). From a `git
worktree`, use a clone or `path:` (Nix's libgit2 cannot read worktree objects).
`nix develop` gives a shell with the pinned toolchain, pkg-config, fontconfig,
cargo-nextest, cargo-deny and the mingw cross compiler (CI's Linux jobs run in it);
`nix develop .#xvfb` adds Xvfb, the X11 set, Mesa and a private fontconfig.
