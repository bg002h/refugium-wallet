# R0-1 review: external facts and feasibility

**Spec:** `SPEC_desktop_app.md` (DRAFT r1, 2026-10-05).
**Reviewer:** independent adversarial subagent, 2026-10-05.
**Lens:** whether the external and technical claims are true, and whether the requirements can be met.
**Method:**
- Primary sources only: the Slint 1.18.1, winit 0.30.13 and AccessKit crate sources, which sit unpacked in `~/.cargo/registry`; the Rust platform-support page; Apple developer docs and the Xcode SLA; the CA/B Forum CSBR; bitcoincore.org; and the upstream repos of async-hwi, hidapi, signapple, osslsigncode and cargo-deny/-about.
- One empirical test with the spike's pinned zig 0.16.0.
- I did not rely on the spec's own background docs except to find claims to check.

## Critical

### C1. DA-10 and DA-23 contradict each other for Jade. A USB Jade cannot be unlocked without a network call to Blockstream's PIN server.
- **What the spec says.** DA-10 says the app "MUST connect only to the Bitcoin Core RPC endpoint". DA-23 and §3.1 say Jade goes through async-hwi over USB serial.
- **Evidence:**
  - Jade API docs ([Blockstream/Jade docs/index.rst](https://raw.githubusercontent.com/Blockstream/Jade/master/docs/index.rst)) say: "A call to 'auth_user' is required to unlock a Jade wallet". Jade answers with an `http_request` aimed at `https://jadepin.blockstream.com/get_pin` (or an onion URL). It also says: "The 'data' should be sent (as json) to the url provided … and the response body forwarded to the 'pin' Jade method." The host makes this call, not the device.
  - async-hwi does the same. `Cargo.toml` has `jade = [..., "reqwest"]` and `reqwest = { version = "0.11", default-features = false, features = ["json", "rustls-tls"] }`. `src/jade/pinserver.rs` POSTs to the URL Jade supplies, using `reqwest::Client`.
- **Why it is Critical.** As written, DA-10 and Jade-over-USB support cannot both hold. The Jade feature also brings an HTTPS client (reqwest, rustls, ring) into `refugium-signers`, which DA-13 says must be justified.
- **Fix.** Decide explicitly, as a new open question, and amend DA-10:
  - **(a)** Allow exactly one more outbound endpoint: the Jade blind-oracle URL. It is user-configurable, with Blockstream's as the default or a self-hosted "personal blind oracle", has an optional SOCKS/Tor proxy, and shows a visible prompt before each call.
  - **(b)** Support Jade only in modes that need no oracle from the host: QR or air-gapped mode, or Blockstream's "Temporary Signer", where the seed is entered each session. For a wallet opened once a decade, Temporary Signer may fit anyway.
  - **(c)** Drop Jade-over-USB.
  - Whichever is chosen, build async-hwi with `default-features = false, features = ["coldcard"(, "jade")]`. The default set is `ledger, specter, coldcard, bitbox, jade, service`, and it would pull in Ledger, BitBox (with its `simulator` feature) and Specter code.

### C2. DA-16: the fallback cannot happen inside the running process. The GL failure surfaces after the backend is fixed and the only event loop has been used.
- **What the spec says.** "If the femtovg (GL) backend fails to start, the app MUST fall back to the winit software renderer … instead of panicking."
- **Evidence from the Slint 1.18.1 and winit 0.30.13 sources:**
  - **Slint's built-in fallback does not cover this failure.** `i-slint-backend-winit-1.18.1/lib.rs:894-923` `create_window_adapter` falls back (`try_create_window_with_fallback_renderer`) only when `create_renderer()` returns `Err`. For femtovg that constructor is `GlutinFemtoVGRenderer::new_suspended`, which creates no GL context.
  - **The GL context is created later.** That happens in `renderer.resume()`, called from `WinitWindowAdapter::ensure_window` (`winitwindowadapter.rs:636`) inside the running event loop. The error ("Error creating OpenGL display … with glutin", `renderer/femtovg/glcontext.rs:96`) is stored as `loop_error` and returned from `run()`. That matches the spike's panic at `dashboard.run().expect("run")`.
  - **Nothing can be re-selected afterwards.** `slint::platform::set_platform` returns `SetPlatformError::AlreadySet` on a second call (`i-slint-core-1.18.1/platform.rs:259-262`). winit refuses a second event loop: `if EVENT_LOOP_CREATED.swap(true, …) { return Err(EventLoopError::RecreationAttempt) }` (`winit-0.30.13/src/event_loop.rs:118-119`).
  - **A panic cannot be caught.** DA-27 sets `panic = "abort"`, so `catch_unwind` cannot recover. REVIEW I1's `libxkbcommon-x11` failure is a *panic* inside `xkbcommon-dl`, not an `Err`, so that case also aborts.
- **Fix.** Name a mechanism that works across processes:
  - On an `Err` from `run()` (or a non-zero exit of a child), re-exec self with `SLINT_BACKEND=winit-software`. Use an argv/env guard against loops, and keep a persisted "GL failed last time" flag so the next launch selects `BackendSelector::new().backend_name("winit".into()).renderer_name("software".into())` up front.
  - Alternatively, run a short GL probe in a child process before selecting the backend.
  - For missing X11 or xkbcommon libraries, which neither renderer survives, a re-exec'd child must turn the abort into a readable message that names the missing package. On Windows it uses a `MessageBoxW`, because DA-17 hides the console.
  - DA-16's test must force the real failure, for example by hiding libEGL/libGL or using Mesa's `MESA_LOADER_DRIVER_OVERRIDE`/`LIBGL_ALWAYS_SOFTWARE` misconfiguration under Xvfb, or wine without GL. Only then does it cover the re-exec path.

### C3. Q-A5 and DA-30 confuse the SDK version with the deployment target, so the open decision is framed wrongly.
- **What the spec says.** "Bitcoin Core uses 26.1.1 with a macOS 14 minimum, which would conflict with the macOS 11 minimum in §2." Q-A5: "Which Xcode SDK version, and therefore which minimum macOS version?"
- **Evidence:**
  - Apple's Xcode support table ([developer.apple.com/support/xcode](https://developer.apple.com/support/xcode/)): Xcode 26.6 supports deployment targets "macOS 11-26.5", and Xcode 16.x supports "macOS 10.13–15".
  - Bitcoin Core's 14.0 minimum is its own choice. [`depends/hosts/darwin.mk`](https://raw.githubusercontent.com/bitcoin/bitcoin/master/depends/hosts/darwin.mk) sets `OSX_MIN_VERSION=14.0` separately from `XCODE_VERSION=26.1.1`.
  - Notarization only needs "Link against the macOS 10.9 or later SDK" ([Apple: Notarizing macOS software](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)).
- **Fix.**
  - Rewrite Q-A5 as two separate choices:
    1. Which SDK: pick a current one, e.g. the same Xcode 26.1.1 Bitcoin Core pins, so builders share one download.
    2. Which `MACOSX_DEPLOYMENT_TARGET`: 11.0 is allowed by every Xcode from 12.2 to 26.x.
  - The real constraints on the minimum are Slint/winit's own support (see I7) and whether you can test on that OS.

## Important

### I1. The Xcode and Apple SDKs Agreement forbids use on non-Apple hardware, and the spec does not say so.
- **What the spec says.** DA-30 builds macOS releases on Linux (the 13764k box and a second machine) with an Xcode SDK.
- **Evidence.** The [Xcode SLA](https://www.apple.com/legal/sla/docs/xcode.pdf) says: "You agree not to install, use or run the Apple Software … on any non-Apple-branded computer or device". It also forbids "upload to or host on any website or server … redistribute". Bitcoin Core and Liana accept this risk, but the spec presents the method as unproblematic.
- **This also weakens a stated goal.** §1's "Anyone can rebuild a release bit for bit" is not true for macOS without that legal caveat and an Apple ID.
- **A second risk.** An SDK added with `nix-store --add-fixed` is an ordinary store path. If any builder's store is ever pushed to a binary cache (Cachix, a `nix copy` to CI, `nix-serve`), the SDK is redistributed.
- **Fix.**
  - State the licence position explicitly as a decision for Brian, and add it to Q-A7 or a new Q.
  - Narrow the §1 goal for macOS.
  - Add a DA-30 rule: SDK store paths MUST never be pushed to any cache. CI enforces this with a closure check of anything it uploads.

### I2. macOS notarization: the spec leaves out stapling, and a `.zip` cannot be stapled.
- **What the spec says.** DA-33 says sign and notarize. §9 ships `refugium-<v>-macos.zip`.
- **Evidence.** Apple's [Customizing the notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow) says: "While you can notarize a ZIP archive, you can't staple to it directly. Instead, run `stapler` against each item … Then create a new ZIP file containing the stapled items." Without a stapled ticket, "Gatekeeper finds the ticket online". The app is opened once a decade, possibly on an offline machine, so it must not depend on that online lookup.
- **Fix.** In DA-33, require stapling the ticket into `Refugium.app` before the zip is made. The stapled ticket is a file inside the bundle, so it must be part of the detached-signature payload in `refugium-detached-sigs`, so that builders' zips stay bit-identical. Add "offline Gatekeeper launch" to D1's done-when.

### I3. Only signapple can apply detached signatures. rcodesign has no equivalent.
- **What the spec says.** DA-33: "notarize with `rcodesign` or `signapple` (D1 picks one), using detached signatures".
- **Evidence:**
  - The [signapple README](https://raw.githubusercontent.com/achow101/signapple/master/README.md) lists `verify, sign, dump, apply, info, notarize`. `apply` "attaches detached signatures". `sign` has `--hardened-runtime`, and `notarize` submits and staples.
  - The [apple-codesign / rcodesign docs](https://docs.rs/apple-codesign) cover signing (YubiKey, remote signing), notarization and stapling from Linux. They describe no extract/apply step for detached signatures in the Bitcoin Core sense.
- **Fix.** Name signapple for the detached-signature workflow, since it is Bitcoin Core's tool. rcodesign stays an option only for notarization, or with a custom extract/apply step that D1 must build and test.

### I4. DA-30's `-no_adhoc_codesign` is rejected by the spike's pinned zig, and arm64 output is always ad-hoc signed.
- **Empirical test:**
  - `zig 0.16.0` (`/nix/store/qsk2…-zig-0.16.0`) with `zig cc -target aarch64-macos.11.0 -Wl,-no_adhoc_codesign` fails with `error: unsupported linker arg: -no_adhoc_codesign`. x86_64 behaves the same.
  - Without the flag, the arm64 output contains `LC_CODE_SIGNATURE` (ad-hoc) and the x86_64 output does not.
  - `strings` on the zig binary shows no `no_adhoc` option at all. Untested: the same flag passed through cargo-zigbuild, which forwards link args to `zig cc`.
- **Fix.** Delete the first alternative. Specify that the arm64 slice carries a deterministic ad-hoc signature that the release signature replaces. Alternatively, switch the macOS linker to `ld64.lld` (Bitcoin Core) if `-no_adhoc_codesign` is really wanted.

### I5. Runtime-library and dependency gaps in DA-1 and DA-2 that the signer stack brings in.
- **libudev is a hard dependency on Linux:**
  - hidapi's `linux-static-hidraw` feature (async-hwi enables it, and so does `coldcard` 0.13's default) runs `pkg_config::probe_library("libudev")` ([hidapi-rs build.rs](https://raw.githubusercontent.com/ruabmbua/hidapi-rs/master/build.rs)).
  - serialport (Jade, via `tokio-serial`) has `default = ["libudev"]`.
  - So `libudev.so.1` becomes a **NEEDED** (linked, not dlopen'ed) library of the portable binary.
- **Gaps this leaves:**
  - DA-2 does not list libudev.
  - The zigbuild link step must find a libudev in the flake.
  - The glibc-2.28 claim has not been checked against this extra library.
- **Fix:**
  - Add libudev to DA-2.
  - Extend the DA-1 CI gate to list `NEEDED` entries and compare them with an allow-list. The list is libc, libm, libpthread, libdl, libfontconfig, libudev and anything else made explicit.
  - Pin async-hwi features as in C1.

### I6. DA-13 cargo-deny leaves out the checks that matter most for a wallet.
- **What the spec says.** Registries, git revs, yanked crates and licences. All four exist:
  - `[sources] unknown-registry/unknown-git = "deny"`
  - `required-git-spec = "rev"`
  - `[advisories] yanked = "deny"`
  - see [cargo-deny sources config](https://embarkstudios.github.io/cargo-deny/checks/sources/cfg.html) and [advisories config](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html)
- **What is missing:**
  - RustSec vulnerability and unmaintained advisories.
  - `[bans]`, for example banning `openssl-sys`, webview crates (DA-9), `skia-bindings` on desktop (DA-12), and duplicate versions of `bitcoin` or `secp256k1`.
- **Network access.** The advisory and yanked checks need the network by default: they fetch the RustSec DB and read the index. CI must run them outside the hermetic build, or with a pinned `db-path` and `--disable-fetch` plus a `maximum-db-staleness`.
- **Fix:**
  - Add "advisories = deny (vulnerability, unmaintained, unsound)" and a `[bans]` list to DA-13.
  - Say where the advisory DB comes from.
  - Note that async-hwi declares only `license-file`, with no SPDX `license`. The file is BSD-3-Clause, which I verified, but cargo-deny and cargo-about must detect or clarify it.

### I7. The minimum OS versions are outside Slint's stated support, and nothing tests them.
- **What Slint says:**
  - Slint "aim[s] to support every operating system version that its vendor still supports at the time of a Slint release" ([Slint desktop platforms](https://docs.slint.dev/latest/docs/slint/guide/platforms/desktop/general/)).
  - macOS: tested only on "macOS 14 Sonoma", "macOS 15 Sequoia" and "macOS 26", all on aarch64 ([macOS page](https://docs.slint.dev/latest/docs/slint/guide/platforms/desktop/macos/general/)).
  - Linux: "should run on the most recent LTS or newer" ([Linux page](https://docs.slint.dev/latest/docs/slint/guide/platforms/desktop/linux/general/)).
- **Why the spec's minimums are a problem:**
  - macOS 11 is no longer supported by Apple.
  - Debian 10 and Ubuntu 18.10 are end-of-life.
  - DA-36's 2017 Intel Mac runs Ventura (13, according to research/02), so no machine tests macOS 11. No CI target tests glibc 2.28 (Debian 10 or RHEL 8 / Rocky 8).
  - REVIEW.md ran the portable binary only on Ubuntu 24.04.
- **Fix.** Either raise the minimums to what is tested, or add to DA-36 a smoke test on each stated minimum: a Rocky 8 or Debian 10 VM with a real X11 or Wayland window, macOS 11 (VM or hardware), and Windows 10 22H2. State that these minimums are Refugium's own commitment beyond Slint's.

### I8. DA-11 and DA-20: Slint exposes seed text to the accessibility tree by default, even in password fields.
- **Evidence from the source:**
  - `i-slint-compiler-1.18.1/passes/lower_accessibility.rs:62-90`: every `Text` gets `accessible-label: text` and role `text`. Every `TextInput` gets `accessible-value: text` whatever its `input-type`, including `password`.
  - The winit AccessKit bridge then calls `node.set_value(...)` (`accesskit.rs:745-852`). I found no masking for `Role::PasswordInput`.
  - On Windows, UI Automation lets other processes on the desktop query this tree. On Linux, AT-SPI does the same once the accessibility bus is active.
- **Fix.** Replace "where the platform allows it" with a concrete rule. Every element that renders seed words MUST override `accessible-value`/`accessible-label`, for example to "word 3 of 12, hidden", or set `accessible-role: none`. A test MUST walk the AccessKit tree (Slint testing backend or an AccessKit dump) and fail if it finds any BIP-39 word from a test vector.

### I9. DA-20 prescribes the wrong accessibility semantics for selection.
- **The problem.** "Selectable items set `accessible-checkable: true` as well as `accessible-checked`." In 1.18.1 checkable/checked map to AccessKit `set_toggled` (`accesskit.rs:780-785`), which is checkbox semantics: a screen reader says "checked" or "not checked".
- **What fits better.** A one-of-N choice (preset, epoch, mode) is better expressed with `accessible-role: radio-button` inside `radio-group`, or `list-item` with `accessible-item-selectable`/`accessible-item-selected` (→ `set_selected`, `accesskit.rs:890-898`). Tabs need item-selectable/selected, as REVIEW I3 noted.
- **Fix.**
  - Specify: toggles use checkable/checked; one-of-N choices use radio-button/radio-group or item-selectable/selected; tabs use `tab` plus item-selected.
  - Add "custom interactive elements define `accessible-action-default`".

### I10. DA-18's screenshot test cannot show X11, Wayland or HiDPI behaviour.
- **The problem.** The spike's `--screenshot` uses `MinimalSoftwareWindow` with a custom `Platform` (`spike/src/src/screenshot.rs`). It never touches winit, the display server or the real scale factor. That is the same blind spot REVIEW C1 exposed.
- **Fix.** Specify real-window capture for DA-18:
  - X11: Xvfb plus `import`/`xwd`, with `SLINT_SCALE_FACTOR` set to 1, 1.5 and 2.
  - Wayland: a headless compositor (weston `--backend=headless` or `sway` headless) plus `grim`.
  - Keep the headless goldens (DA-37) as a separate, layout-only check.

### I11. Bitcoin Core discovery details that DA-22 gets wrong or leaves out.
- **Cookie location.** `.cookie` sits in the *network-specific* directory: datadir, or `testnet3/`, `testnet4/`, `signet/`, `regtest/`. It "can be specified by `-rpccookiefile`" ([doc/files.md](https://raw.githubusercontent.com/bitcoin/bitcoin/master/doc/files.md)).
- **Windows datadir.** It moved to `%LOCALAPPDATA%\Bitcoin` in Core 28.0 ("moved from …\AppData\Roaming\Bitcoin to …\AppData\Local\Bitcoin", [28.0 release notes](https://bitcoincore.org/en/releases/28.0/)), so discovery must check both.
- **Cookie readability.** If Core runs as another user (a system service), the cookie is not readable. The app needs a clear error and an `rpcauth` path.
- **Chain values.** `chain` takes "main, test, testnet4, signet, regtest" ([getblockchaininfo](https://bitcoincore.org/en/doc/29.0.0/rpc/blockchain/getblockchaininfo/)). The comparison needs an explicit map to the wallet's network, with test and testnet4 kept distinct. "signet" does not tell custom signets apart, which matters for the M15 signet rehearsal.
- **Scan cancellation.** `scantxoutset` supports `start`/`abort`/`status` ([doc](https://bitcoincore.org/en/doc/29.0.0/rpc/blockchain/scantxoutset/)), so DA-6's cancellable-scan requirement is achievable. It needs a second concurrent RPC connection, which is worth saying.
- **Fix.** Add these to DA-22.

### I12. The signing and release order is under-specified.
- **The gaps:**
  - DA-31 publishes "when at least two builders' SHA256SUMS match". With detached signatures there must be two attestations: an unsigned build (before the signer acts) and a signed one (after re-attaching). This mirrors Bitcoin Core's `noncodesigned.SHA256SUMS` / `all.SHA256SUMS` in guix.sigs.
  - §9 says only the *installer* is built after the inner exe is signed. The Windows `.zip` must also contain the signed exe.
  - The NSIS uninstaller that makensis generates stays unsigned unless an `!uninstfinalize` round is added.
- **Fix.** Specify the two-phase attestation and the full Windows order: sign exe → zip and installer (and uninstaller) → sign installer → re-attach all.

## Minor

1. **Requirement numbering.** DA-21 is defined in §8 after DA-22 to DA-25, but DA-12 cites it first. Renumber, or move DA-21 into §4 next to DA-12/DA-13.
2. **§2 glibc row.** The mapping is correct: Debian 10 = 2.28, Ubuntu 18.10 = 2.28, RHEL 8 = 2.28. But Ubuntu 18.10 is a non-LTS release that went EOL in 2019. 18.04 LTS has glibc 2.27, so the first Ubuntu LTS that qualifies is 20.04. Say "Ubuntu 20.04 LTS" to avoid implying 18.04 works.
3. **Rust tiers.** On the [Rust platform-support page](https://doc.rust-lang.org/nightly/rustc/platform-support.html), `x86_64-apple-darwin` is now **Tier 2** ("64-bit macOS (10.12+, Sierra+)"). `aarch64-apple-darwin` is Tier 1 "(11.0+, Big Sur+)", and `x86_64-pc-windows-gnu` is Tier 1 "(Windows 10+, Windows Server 2016+)". The x86_64 half of universal2 is therefore not tested upstream. Note it in §2.
4. **DA-39 licence.** The Royalty-free 2.0 licence (`slint-1.18.1/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` §2) allows **either** (a) `AboutSlint` in an About screen reachable from the top-level menu (else the splash screen), **or** (b) the attribution badge on the public download page. "MUST then show AboutSlint" is stricter than the licence, which is fine as a choice, but say so. Also, `AboutSlint` contains a `TouchArea` that calls `Platform.open-url("https://slint.dev")` (`widgets/common/about-slint.slint`). A click opens the system browser. Note this against DA-10, or use option (b).
5. **Slint testing backend (DA-37).** It is `i-slint-backend-testing`, an internal crate whose README says it "does not follow the semver convention … can only be used with `version = "=x.y.z"`". Mock time needs its `internal` feature, and "text is measured by a fixed font size". Specify it as a dev-dependency pinned to `=1.18.1`, and don't use it for layout assertions.
6. **DA-37 golden images.** Wine on the same x86 CPU is one data point. The software renderer calls platform `libm` (glibc, wine's msvcrt or Apple libm) for trig and transcendental functions, so macOS/aarch64 goldens may differ. Keep goldens per platform, or a single Linux reference.
7. **AppImage.** [type2-runtime](https://github.com/AppImage/type2-runtime/releases) has dated tags (e.g. `20251108`) as well as the rolling `continuous`. Pin a dated asset by hash, or build it from source in the flake, and never use `continuous`. FUSE is still needed at run time, with `--appimage-extract-and-run` as the fallback; document this.
8. **NSIS.** Upstream NSIS was not reproducible without a `SOURCE_DATE_EPOCH` patch ([bitcoin#20937](https://mirror.b10c.me/bitcoin-bitcoin/20937/), which cites kichik/nsis#13). Verify that the pinned nixpkgs NSIS includes it. File timestamps embedded by `File` (SetDateSave) also need normalised inputs.
9. **tar.** Add `LC_ALL=C` and, if the POSIX format is used, `--pax-option=exthdr.name=%d/PaxHeaders/%f,delete=atime,delete=ctime`. Pin the GNU tar version. The flags the spec lists are correct.
10. **MSI.** The statement "random WiX GUIDs" is simplified. With `*`, WiX generates a fresh PackageCode each build, and the MSI's OLE compound file and summary info carry timestamps. The conclusion (no MSI) stands.
11. **DA-35.** The HSM requirement is correct: CSBR §6.2.7.4, effective 1 June 2023, "Subscriber's Private Key is generated, stored, and used in a suitable Hardware Crypto Module" ([CSBR v3.11.0](https://raw.githubusercontent.com/cabforum/code-signing/main/docs/CSBR.md)). Two additions:
    - Code-signing certificates issued from 1 March 2026 are limited to **460 days** (§6.3.2), so plan for renewals. Timestamped signatures stay valid.
    - osslsigncode reaches HSMs and cloud KMS through its PKCS#11 engine or provider. Alternatively, any tool may sign, and osslsigncode only extracts and attaches.
12. **§2 status column.** "MUST, pending milestone D1" mixes a hard requirement with a contingency. Say what happens if D1 fails.
13. **Windows 10.** Microsoft ended mainstream support on 14 Oct 2025. Slint still lists Windows 10 x86-64 as tested, so the minimum is fine, but note it.

## Verified correct

- **Slint 1.18.1 crate APIs:**
  - `slint::invoke_from_event_loop` exists (`i-slint-core/api.rs:1286`).
  - `EmbedResourcesKind::EmbedFiles` exists (`slint-build/lib.rs:88`).
  - The feature names `std`, `compat-1-2`, `accessibility`, `backend-winit`, `renderer-femtovg` and `renderer-software` all exist. `backend-winit` enables both x11 and wayland.
  - The default set is `std, backend-default, renderer-femtovg, renderer-software, accessibility, compat-1-2, system-tray`, as REVIEW I4 said.
  - `SLINT_BACKEND=winit-software` parses to backend winit with the software renderer (`lib.rs:1291`).
  - `BackendSelector` exists as the programmatic equivalent.
  - The `AboutSlint` widget exists.
- **Slint behaviour:**
  - `accessible-checked` is dropped unless `accessible-checkable` is set (`accesskit.rs:780-785`).
  - iOS needs Skia: `i-slint-backend-winit` Cargo.toml line 242 has an unconditional `i-slint-renderer-skia` for `target_vendor="apple", not(macos)`.
- **Rust:** x86_64-pc-windows-gnu is Tier 1 with Windows 10+. aarch64-apple-darwin is Tier 1 with macOS 11+.
- **glibc:** the 2.28 distro mapping holds, and the cargo-zigbuild `.2.28` suffix works (the spike verified it: objdump max `GLIBC_2.28`).
- **Bitcoin Core:** its macOS toolchain pins Xcode 26.1.1 with `OSX_MIN_VERSION=14.0`, and the SDK is "free to download, but not redistributable". Core 31.1 exists. `.cookie`, `getblockchaininfo.chain` and `scantxoutset` with descriptors, abort and status all exist.
- **Liana** uses `Xcode_12.2.xip` (sha256 pinned) and `nix-store --add-fixed --recursive sha256 Xcode.app`.
- **Notarization** requires hardened runtime, Developer ID, a secure timestamp, no get-task-allow and SDK ≥ 10.9.
- **osslsigncode** has `extract-signature`/`attach-signature` and PKCS#11 support.
- **signapple** has sign/apply/notarize with `--hardened-runtime`.
- **cargo-deny** can deny unknown registries and unknown git sources, require git `rev`, and deny yanked crates. **cargo-about** has `--offline`/`--frozen`.
- **async-hwi licence** is BSD 3-Clause (LICENSE file), and it has `coldcard` and `jade` features. The `coldcard` crate is MIT.

## Could not verify

- Whether Slint 1.18.1, winit, objc2 and AccessKit-macOS build and link against the **Xcode 12.2 (macOS 11.0) SDK**: the newer frameworks or symbols may need a newer SDK. D1 should test this, which is another reason to use a current SDK with deployment target 11.0 (C3).
- Liana's `MACOSX_DEPLOYMENT_TARGET=11.0` and its lipo step. Its reproducible README does not state them, so research/02 is the only source.
- Whether cargo-zigbuild filters `-no_adhoc_codesign` before `zig cc`. Only `zig cc` was tested.
- Whether Skia's build always downloads binaries. The claim is plausible, and the spec avoids Skia either way.
- The GL failure on real Windows (Basic Display Adapter or RDP). Only wine was tested.
- Whether nixpkgs' NSIS carries the SOURCE_DATE_EPOCH fix.
- Whether `llvm-lipo` output is deterministic. It is assumed and widely relied on, but not tested here.
- Whether Jade needs udev rules, as opposed to the `dialout` group alone. The `dialout`/`uucp` statement is consistent with USB-serial devices.
