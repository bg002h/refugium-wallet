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

Nothing is written to disk: no log file, no settings. A crash or a failed start
shows a short message window (or the stderr text) and nothing else.

Tests (debug profile at `opt-level = 2`, so `debug_assertions` and the
test hooks stay on; never use `--release` for tests):

```sh
cargo nextest run --locked                     # behaviour, accessibility, keyboard,
                                               # contrast, launcher, screenshot goldens
REFUGIUM_UPDATE_GOLDENS=1 cargo nextest run --locked -E 'binary(screenshots)'
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
scripts/deny.sh [--self-test]                  # cargo-deny, pinned advisory DB, offline
scripts/codec-check.sh [--self-test]           # one copy of each codec (ms-codec excepted)
scripts/check-unwrap-deny.sh                   # unwrap/expect denied per module
scripts/xvfb-smoke.sh target/debug/mr-gui      # real window under Xvfb: crash path
scripts/g13-repro.sh [linux] [windows]         # Nix reproducibility gate (needs Nix)
```

Reproducible release builds come from the flake: `nix build .#linux`,
`nix build .#windows` (x86_64-pc-windows-gnu through mingw). From a `git
worktree`, use a clone or `path:` (Nix's libgit2 cannot read worktree objects).
`nix develop` gives a shell with the mingw cross compiler for
`cargo clippy --target x86_64-pc-windows-gnu`.
