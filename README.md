# Refugium

<!-- packaging/CAUTION.txt holds the same words, for the packages: change both. -->
> [!CAUTION]
> **Do not use this wallet. You can lose all your bitcoin.**
>
> This is unfinished alpha software. It has not been audited, it has known, unfixed defects, some of them in how it handles secrets, and more that
> nobody has found yet. File and card formats change without notice, and a backup made today may be unreadable tomorrow. There is no
> support and no promise that anything works.
>
> - Never enter a real seed phrase, private key or passphrase.
> - Never send real bitcoin to an address it shows.
> - Test seeds on signet or testnet only.
>
> The source is public so that it can be read, not so that it can be used. If you are looking for a wallet, please choose another one.

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

Timelocked cold storage. A desktop wallet (`mr-gui`) for the `mr1` wallet-set format
from [mnemonic-refugium](https://github.com/bg002h/mnemonic-refugium): one engraved
bundle backs up every epoch of a wallet set, and the app shows where your coins rest
and what to do before each epoch opens to your heirs.

Status: early implementation, pre-release 0.1.0-alpha.1 (not v0.1.0). The connected Signet and Testnet4 windows support public setup
creation (with the engrave step and the hand-off to the offline Sitting),
restore/watch, balance, receive and unsigned PSBT export, and Create and Restore
work can be kept in password-sealed save files. Profile dashboards and the older
wizard still use fixtures; encrypted profile storage and device integration
remain separate planned work.
Process: brainstorm, spec, plan, then code.

## Download

The files are on the [releases page](https://github.com/bg002h/refugium-wallet/releases).
They are alphas for test coins: the caution at the top of this page is meant for them.

| Your computer | Take the file that ends in |
|---|---|
| Windows 10 or 11, 64-bit | `windows-x86_64.zip` |
| Debian, Ubuntu, Mint, 64-bit PC | `linux-x86_64.deb` |
| Another Linux, 64-bit PC | `linux-x86_64.AppImage` or `linux-x86_64.tar.gz` |

The `.deb` and the `.tar.gz` also hold `mr-sitting`, the program that makes the seeds. It is meant for a computer with no
network: copy the `.tar.gz` there. The `.AppImage` and the file for Windows do not hold it.

There is no version for macOS, phones or ARM computers. The files named "Source code" are put there by GitHub: they are
not the wallet.

### Check the download

1. From the releases page save three files into one empty folder: the one for your computer, `SHA256SUMS` and `SHA256SUMS.minisig`.
2. Get the program [minisign](https://jedisct1.github.io/minisign/).
   - Debian 12, Ubuntu 24.04 and newer: `sudo apt install minisign`.
   - Another Linux: the package `minisign` of your system, or the file that ends in `linux.tar.gz` from its page: unpack it, copy `minisign`
     from the folder `x86_64` into your folder, and type `./minisign` in place of `minisign`.
   - Windows: the file that ends in `win64.zip` from its page. Unpack it and copy `minisign.exe` from the folder `x86_64` into your folder.
3. In that folder run this in a terminal. On Windows use PowerShell and type `.\minisign` in place of `minisign`.

   ```sh
   minisign -Vm SHA256SUMS -P @RELEASE_KEY@
   ```

   It must say `Signature and comment signature verified`, and after `Trusted comment:` the version that you downloaded.
   The long name at the end of the command is our release key.
4. On Linux run `sha256sum --ignore-missing -c SHA256SUMS`. It must say `OK` after the name of your file.
   On Windows run `Get-FileHash .\* | Format-List`, then `type SHA256SUMS`, and compare the long number of your file with
   the one beside its name; capital letters do not matter.

If any step says something else, do not open the file. Step 4 alone proves nothing: if you cannot do step 3, do not open the file.

**Compare the release key with paper.** If you have a page for a person of your kit that was printed earlier, check by the
steps and the key on that page, not by these. If its key is not the one above, stop: do not open the file. If this is
your first download, these steps show that the file is the one we signed only as long as nobody has changed this page. Ask a second person, on another
computer, to read you the key from this page before you print a page for anybody.

### Start it

- `.zip`: right-click it, choose Extract All, open the folder and start `mr-gui.exe`. Windows warns, because we have no
  certificate: choose "More info", then "Run anyway", but only after the check. It is tried on Windows Server 2025, not
  yet on Windows 10 or 11.
- `.deb`: `sudo apt install ./<file>`, then choose Refugium Wallet in the menu of programs.
- `.AppImage`: `chmod +x <file>`, then `./<file>`. If it speaks of FUSE: `./<file> --appimage-extract-and-run`.
- `.tar.gz`: unpack it, open the folder and start `mr-gui`. `mr-sitting` runs in a terminal in the same folder: `./mr-sitting --help`.

For the USB stick in a kit: copy the `.zip`, the `.tar.gz`, `SHA256SUMS` and `SHA256SUMS.minisig` onto it, and beside
them the `README.txt` out of each of the two, renamed `README-Windows.txt` and `README-Linux.txt`.

[![Made with Slint](packaging/made-with-slint.png)](https://slint.dev)

Developers and new agents should start with [AGENTS.md](AGENTS.md), which routes
to [CLAUDE.md](CLAUDE.md) (this repository's rules, gates and known hazards) and
to the shared Refugium architecture guide.

- UI spec (draft): [design/SPEC_ui_refugium_wallet.md](design/SPEC_ui_refugium_wallet.md)
- Logo concept: [design/assets/refugium-logo-concept.png](design/assets/refugium-logo-concept.png)

The connected workflow supports Signet and Testnet4.

The desktop opens on Signet. Choose **Open Testnet4 window** on Start or launch
`mr-gui --network testnet4`. Each window uses its selected chain throughout
Create, Restore, Receive and transaction preparation. Connect the Testnet4
window to an unpruned Bitcoin Core 29 or newer running with `-testnet4 -server`.
The default RPC port is 48332. The default cookie is in Core's
`testnet4/.cookie` and Testnet4 settings live in the `testnet4` subdirectory of
the application config folder.

### Check custody (test wallets)

The creation summary shows how many signatures each spending path requires and whose keys derive from root 1. Someone holding the root words and applicable passphrases can regenerate those children's keys. An independently held child passphrase changes who can sign. Rehearse both loss and recovery using the backups that each holder will actually keep.

Compare the full registered policy and the receive address at a recorded index on an independent signer. Keep the plan and hand-back private: their public keys, paths and labels link people to wallets. Enter test root words, test child words and test passphrases only in the offline sitting helper.

## Build, run and test (`mr-gui`)

The workspace pins Rust 1.92.0 (`rust-toolchain.toml`) and Slint 1.18.1. It
depends on `mr-codec` from the mnemonic-refugium repo by git rev, fetched
through the git CLI (`.cargo/config.toml`). The public checkout needs no credentials.
On Linux the build links libfontconfig (Debian: `libfontconfig1-dev`).

```sh
cargo run -p mr-gui                       # the launcher; it starts the UI child
cargo run -p mr-gui -- --software-render  # skip femtovg (OpenGL)
cargo run -p mr-gui -- --diagnostic       # progress and failures on stderr
cargo run -p mr-gui -- --check-libs       # Linux: report missing window-system/GL libraries
cargo run -p mr-gui -- --screenshot DIR [SCALE]   # headless PNGs of the shell screens
cargo run -p mr-gui -- --version          # version and the commit it was built from
```

**The offline Sitting.** The seeds are made by `mr-sitting`, from
mnemonic-refugium (its README has the install line), not by mr-gui. The Linux
`.tar.gz` and `.deb` hold it; the `.AppImage` does not. Create
exports a plan and starts `mr-sitting sit` in a terminal: mr-gui looks for
`mr-sitting` in its own folder first, then for it and for
`x-terminal-emulator` on its `PATH` (absolute entries only)
and runs `mr-sitting` with that `PATH` and an otherwise cleared environment, so
`x-terminal-emulator` must be on that `PATH`, and `mr-sitting` there or beside mr-gui; when either is missing, or off Linux, it shows the
command to copy and run yourself. It then reads the hand-back the sitting
writes. In step 6, mr-gui saves the kit payload plan file, which `mr-sitting
kit-write --kit FILE` writes to the SeedHammer (in BOOTSEL mode, with picotool
on `PATH`) on the offline computer.

The app writes no application log file. In its platform config directory
(Unix `$XDG_CONFIG_HOME/refugium/`, else `~/.config/refugium/`; macOS
`~/Library/Application Support/Refugium/`; Windows `%APPDATA%\Refugium\`) it
keeps:

- `cookie-paths`: remembered cookie-file paths (not cookie contents);
- `app-settings` (and its `app-settings.lock`): the hover-definitions switch and
  whether the intro showed.

Neither names a Refugium. What the app reads from the chain, the grid's order and
the dismissed banners are kept in the save file only; without one they last until
the app closes.

Explicit saves write, where the holder chooses: password-sealed save files
(Argon2id and XChaCha20-Poly1305, always 4,194,336 bytes, mode 0600 on Unix)
holding Create and Restore work, kit notes, kit payload plans, the Sitting's
plan files, signer registration files and binary unsigned PSBTs. The app makes no
wallet in Bitcoin Core and uses none there: it reads the blocks, and Core's log
names no payment and no address of yours because of it. These stores are distinct
from the planned encrypted profile storage.

**What the app cannot remove.** Memory that the system wrote to swap, the
desktop's list of recent files, what a clipboard manager has already kept, text
you selected and copied with the keyboard, after a crash of the app the clipboard
itself, old copies in backups, a printer's queue, on Windows and macOS the
system's own report after a crash of the app, the history of a browser in which
you open a saved page, and the history of a terminal into which you paste the
sitting command. The save file itself shows, by its size, that somebody uses
Refugium Wallet.

A crash or failed start is reported through a short message window or stderr.
Fontconfig and some GL drivers can also write caches, and `--screenshot DIR`
writes PNGs to DIR. A crash under `panic = "abort"` may leave a core dump or WER
report where the OS keeps it (plan A5 turns those off). Historical shell no-write
tests are not a claim that the connected workflow writes no state.

Tests (debug profile at `opt-level = 2`, so `debug_assertions` and the
test hooks stay on; never use `--release` for tests):

```sh
cargo nextest run --locked                     # behaviour, accessibility, keyboard, scrolling,
                                               # contrast, fonts (G-18 fallback), launcher,
                                               # screenshot goldens at 1x, 1.5x and 2x
REFUGIUM_UPDATE_GOLDENS=1 cargo nextest run --locked -E 'binary(gui_tests) & test(/^screenshots::/)'
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
scripts/deny.sh [--self-test]                  # cargo-deny, pinned advisory DB, offline; MR_SOURCE=DIR: mr-sitting's crates too
scripts/codec-check.sh [--self-test]           # one copy of each codec (ms-codec excepted)
scripts/check-unwrap-deny.sh [--static-only]   # unwrap/expect denied per module
nix develop .#xvfb -c scripts/xvfb-tests.sh    # real windows under Xvfb: crash, start
                                               # failure, message window, nothing written
scripts/g13-repro.sh [target ...]              # G-13: two clean stores per target (needs Nix,
                                               # user namespaces, /var/lib/refugium-g13-build)
scripts/g8-portable-check.sh BINARY            # G-8: glibc <= 2.28, DT_NEEDED allow-list
scripts/ci-fetch.sh [--nix]                    # CI: the one online step
scripts/packages-install-test.sh DIR COMMIT IMAGE  # the Linux packages in a container
scripts/regtest.sh <core-bin-dir>              # the ignored regtest rows on Bitcoin Core
                                               # 32.1.0, 31.1.0 or 29.0.0 (CI: the nightly regtest job)
```

This block lists the scripts a contributor runs to check a change; `scripts/` also holds other CI helpers, design-plan gate scripts and manual drills that it does not list.

Windows: `crates/mr-gui/tests/launcher_windows.rs` drives the real `MessageBoxW` (read back
through a debug-only hook) and G-5a's three console cases. CI runs it natively on
the `x86_64-pc-windows-gnu` host toolchain. Locally the entire gui_tests target cross-builds in the devShell
(`cargo test --target x86_64-pc-windows-gnu -p mr-gui --test gui_tests
--no-run`). The launcher cases run under Wine with an X server (an approximation of Windows).

Reproducible release builds come from the flake: `nix build .#linux-portable`
(the shipped Linux binary: zig, glibc 2.28 baseline) and `nix build .#windows`
(x86_64-pc-windows-gnu through mingw). `nix build .#release-linux` and
`.#release-windows` pack them into the files people download (`packaging/`). `.#linux-nix-native` is the Sitting
image's Nix-native build and is never shipped to ordinary distros (G-8). From a `git
worktree`, use a clone or `path:` (Nix's libgit2 cannot read worktree objects).
`nix develop` gives a shell with the pinned toolchain, pkg-config, fontconfig,
cargo-nextest, cargo-deny and the mingw cross compiler (CI's Linux jobs run in it);
`nix develop .#xvfb` adds Xvfb, the X11 set, Mesa and a private fontconfig.

## Licence

At your option, the [MIT License](LICENSE) or the [Unlicense](UNLICENSE): SPDX `MIT OR Unlicense`. This covers this repository's
own code and text. Other people's work in it keeps its own terms: the fonts in `crates/mr-gui-ui/ui/fonts/` (see the
licence files beside them) and `third_party/accesskit_atspi_common/` (`MIT OR Apache-2.0`).
