# R0-2 review: external facts (draft 3 of the Slint framework addendum)

**Spec:** `SPEC_framework_slint.md` (DRAFT 3, 2026-10-05). The copy at `/mnt/project-files/desktop-app/SPEC_framework_slint.draft3.md` is byte-identical to `/home/claude/refugium-wallet/design/SPEC_framework_slint.md`.
**Reviewer:** independent adversarial subagent, round R0-2, FACTS lens, 2026-10-05.
**Method:**
- **Slint, winit, AccessKit and fontique:** the unpacked crate sources of Slint 1.18.1, winit 0.30.13 and fontique 0.11.1 in `~/.cargo/registry/src/index.crates.io-*/`.
- **Upstream sources:** rustc 1.92.0 (`link.rs`, `platform-support.md`), the mingw-w64 binutils 2.46 linker script in the Nix store, snapd's `interfaces/builtin/*.go`, signapple, osslsigncode, AppImage type2-runtime and Liana's `nix/liana.nix`, plus the crates.io API for async-hwi 0.0.32 and coldcard 0.13.0.
- **Vendor documentation:** Microsoft Learn (`SetWindowDisplayAffinity`), Apple's Xcode support table and the Xcode and Apple SDKs Agreement (EA2002, 06/08/2026), the snapcraft interface reference and the NSIS docs.
- **Empirical tests:** I ran the spike's pinned `zig-0.16.0` and the Rust 1.92 `rust-objcopy` from the Nix store.
- **The draft itself** was used only to find claims to check.

## Fold check of R0-1-facts

| R0-1 item | Folded correctly? |
|---|---|
| C1 Jade PIN server | Yes. G-6a states the reqwest HTTPS client and defers the decision to plan §9 item 3. The async-hwi feature facts match crates.io (`default = [ledger, specter, coldcard, bitbox, jade, service]`; `jade` pulls `reqwest`). |
| C2 in-process fallback | Yes. G-4 is now a launcher and child-process mechanism. The details are in M7 and I4. |
| C3 SDK vs deployment target | Yes. G-9 and O-1 match Apple's table: Xcode 26.1.1 targets macOS 11–26.1, and Xcode 15.2 targets 10.13–14.2. Liana's `MACOSX_DEPLOYMENT_TARGET=11.0` and Xcode 12.2 are now verified (`nix/liana.nix:64-69`). |
| I1 Xcode licence | **Partly.** The licence is stated, but the "never push to a cache" rule has no enforcement. The text also does not reconcile the licence with the G-13 CI gate (I6). |
| I2 staple | Yes. signapple has `notarize --detach` and `--staple-only`. |
| I3 signapple | Yes. "The only tool" is wording (N1). |
| I4 zig ad-hoc | Yes. I confirmed that zig 0.16.0 rejects `-no_adhoc_codesign`, that the arm64 output carries `LC_CODE_SIGNATURE` and that the x86_64 output does not. But "expected to be deterministic" is only conditionally true (I5). |
| I5 libudev | **Partly.** libudev is on the allow-list, but the link-time and glibc-2.28 question is not carried over (M10). |
| I7 minimums | **Partly.** G-17 tests the oldest glibc and the oldest macOS, but not the Windows 10 minimum (M10). |
| I8 TextInput in the tree | The rule is right, but its rationale is now partly outdated for 1.18.1 (M4). |
| I9 selection semantics | Yes. Every property named exists in 1.18.1 (`typeregister.rs:271-299`). |
| I10 real-window test | Yes (G-17). |
| I12 signing order | Yes. One NSIS mechanics note remains (M11). |

## Critical

None.

## Important

### I1. §2 G-1 vs §3 capture exclusion: the "exactly these features" list leaves out the feature that makes the winit window reachable, so the capture-exclusion row cannot compile.
- **Claim.** G-1 says `default-features = false` with "exactly" `std, compat-1-2, accessibility, backend-winit, renderer-femtovg, renderer-software`. §3 says "Native window handle through Slint's winit accessor".
- **Source.**
  - `slint-1.18.1/lib.rs:663-726`: `#[cfg(feature = "unstable-winit-030")] pub mod winit_030 { … WinitWindowAccessor … }`. Its own doc says `slint = { version = "~1.18", features = ["unstable-winit-030"] }`, and that "this module … may be removed or changed in future minor releases".
  - The alternative raw handle, `Window::window_handle()`, is gated on `raw-window-handle-06` (`i-slint-core-1.18.1/api.rs:811-813`).
  - Neither feature is in the G-1 list.
- **There is also a simpler mechanism than raw FFI.** winit 0.30.13 already implements exactly the two calls the spec describes:
  - `Window::set_content_protected(bool)` and `WindowAttributes::with_content_protected` (`winit-0.30.13/src/window.rs:426,1397`).
  - Windows: `SetWindowDisplayAffinity(hwnd, if protected { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE })` (`src/platform_impl/windows/window.rs:1029-1036`).
  - macOS: `setSharingType(NSWindowSharingNone)` (`src/platform_impl/macos/window_delegate.rs:1695-1701`).
  - X11 and Wayland: no-op (`x11/window.rs:1909`, `wayland/window/mod.rs:710`), which confirms "Linux cannot".
- **Fix.**
  - Add `unstable-winit-030` to G-1, with a note that it is an unstable API tied to winit 0.30, so a Slint upgrade re-checks it (already covered by the `=1.18.1` pin and the G-1 upgrade rule).
  - In §3, specify `app.window().with_winit_window(|w| w.set_content_protected(true))` rather than hand-written `SetWindowDisplayAffinity`/`NSWindow` FFI. This avoids `unsafe` and direct `windows-sys`/`objc2` dependencies.
  - Optionally set it from window creation with `BackendSelector::with_winit_window_attributes_hook`.
  - The winit docs also say the backend must be selected as winit (`BackendSelector::new().backend_name("winit")`). That composes with G-4, since `SLINT_BACKEND` still supplies the renderer: `i-slint-backend-selector-1.18.1/api.rs:278-289`.

### I2. §3 capture-exclusion test oracle: on Windows, `WDA_EXCLUDEFROMCAPTURE` does not make the capture black. macOS exclusion is best-effort.
- **Claim.** "Windows: a screenshot of a secret screen comes back black. macOS: manual check with screencapture."
- **What Microsoft says** ([SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity)):
  - `WDA_MONITOR`: "the window appears with no content", which is the black case.
  - `WDA_EXCLUDEFROMCAPTURE`: "the window does not appear at all". The capture shows what lies behind it.
  - "Setting the display affinity to WDA_EXCLUDEFROMCAPTURE on previous version of Windows [before 10 2004] will behave as if WDA_MONITOR is applied."
  - It "works only when the Desktop Window Manager (DWM) is composing the desktop", and "there is no guarantee".
  - The handle must be a top-level window of the current process. winit ignores the BOOL return value.
- **macOS.**
  - winit's own doc (`window.rs:1388-1391`) says `NSWindowSharingNone` "doesn't completely prevent all apps from reading the window content, for instance, QuickTime".
  - Apple DTS has an open investigation on ScreenCaptureKit and `NSWindowSharingNone` ([forum thread 808016](https://developer.apple.com/forums/thread/808016), FB21115847).
  - A `screencapture` check therefore does not prove that recorders are excluded.
- **Fix.**
  - Windows test: assert that the secret window's pixels are absent from a full-desktop capture (Windows ≥ 10 2004), or black (earlier builds), and that `GetWindowDisplayAffinity` returns `WDA_EXCLUDEFROMCAPTURE`.
  - Check the return value: call through winit, then verify with `GetWindowDisplayAffinity`.
  - Apply the protection before the first frame of secret content: winit queues it on the main thread (`maybe_queue_on_main`).
  - State in §3 that macOS exclusion is best-effort, and that the UI spec's on-screen limit text applies to macOS as well as Linux. Test with both `screencapture` and a ScreenCaptureKit-based recorder (for example QuickTime or the screenshot toolbar's recording).

### I3. §3 secret-widget accessibility: the described mechanism does not work as written in Slint 1.18.1.
- **Claim.** "Its accessible role is set so assistive tech skips it, and on opt-in it exposes the value."
- **Source.**
  - **The role cannot change at run time.** `i-slint-compiler-1.18.1/passes/lower_accessibility.rs:22-35`: "The `accessible-role` property must be a constant expression", which is a compile error otherwise. With `accessible-role: none` (value 0) the pass returns early, so no other `accessible-*` property on that element is wired.
  - **Role `none` does not hide descendants.** `i-slint-core-1.18.1/accessibility.rs:84-114` (`accessible_descendents`) walks *through* non-accessible items to their accessible children.
  - **Every `Text` element is automatically accessible.** `lower_accessibility.rs:63-75` binds `accessible-role: text` and `accessible-label: text` to every `Text`, and the bridge puts that label in the node *value* (`i-slint-backend-winit-1.18.1/accesskit.rs`, `if role == Role::Label { node.set_value(label) }`).
  - So a `FocusScope` with role none whose mask or partial view is drawn with `Text` children still exposes the displayed string, including any revealed characters or a partial word.
- **Fix.**
  - Specify that opt-in uses two compile-time variants selected with `if opted-in : …` (for example one accessible element with `accessible-role: text-input` and a label, and one without), not a run-time role change.
  - Specify that every `Text` inside the secret widget sets `accessible-role: none` explicitly, or the mask is drawn with `Path` or `Rectangle` elements.
  - Consider exposing the field *without* its value (role `text-input`, label "Passphrase, 14 characters, hidden") instead of dropping it entirely. A screen-reader user otherwise cannot find the focused field. That is a UI-spec question, so raise it with the UI spec owner.
  - Keep the tree-walk test. It will catch the `Text` leak only if it runs against the real AccessKit tree (M5).

### I4. §4 G-8 runtime-library list is incomplete. The missing libraries are separate Debian packages, so the .deb dependencies and the G-4 launcher check would both miss them.
- **Claim.** dlopen list: "libX11, libXcursor, libXi, libxkbcommon and libxkbcommon-x11, and EGL/GL or the Wayland client libraries."
- **Source.**
  - **libX11-xcb is mandatory on X11.** `winit-0.30.13/src/platform_impl/linux/x11/xdisplay.rs:71-74` opens `Xlib::open()`, `Xcursor::open()`, `Xlib_xcb::open()` (`libX11-xcb.so.1`) and `XInput2::open()`, and any failure aborts with "Failed to load one of xlib's shared libraries" (REVIEW.md C1).
  - **libxkbcommon-x11 has a dependency of its own.** It needs `libxcb-xkb.so.1` as one of its NEEDED libraries. REVIEW.md I1 had to supply `libxcb-xkb1` as well.
  - **GL:** glutin loads `libEGL.so.1` (`glutin-0.32.3/src/api/egl/mod.rs:39`) and `libGL.so.1` for GLX.
  - **Wayland:** `libwayland-client.so.0` and `libwayland-egl.so.1` (from `wayland-sys` sonames).
  - **Packaging.** On Debian and Ubuntu these are separate packages (`libx11-xcb1`, `libxcb-xkb1`, `libegl1`, `libwayland-egl1`) from `libx11-6` and `libxkbcommon0`.
- **Fix.**
  - Write the list out by soname: libX11.so.6, libX11-xcb.so.1, libXcursor.so.1, libXi.so.6, libxkbcommon.so.0, libxkbcommon-x11.so.0 (and its libxcb-xkb.so.1), libEGL.so.1 and/or libGL.so.1, libwayland-client.so.0, libwayland-egl.so.1.
  - Derive it mechanically in CI: `strings` on the binary for `lib*.so*` plus a `ldd` of each found library on the test distros. Feed it to the .deb `Depends:` and to the launcher's check.
  - The launcher should check the X11 set or the Wayland set according to the session (`WAYLAND_DISPLAY`/`DISPLAY`), not both.

### I5. §5 G-14: the arm64 ad-hoc signature (and the whole Mach-O) is not path-independent when any input object carries debug info. A `strip` after linking does not repair it.
- **Claim.** "That signature is a content hash, expected to be deterministic. G-13 shows whether it is."
- **Empirical test** (zig 0.16.0 from the spike's store path, `zig cc -target aarch64-macos.11.0`, same source, two build directories):

  | Build | Result |
  |---|---|
  | `-g` | The outputs differ (185 bytes). Debug-map stabs (`N_OSO`) carry the absolute object path, for example `…/zl/o/<hash>/h.o`. |
  | `-g`, then `rust-objcopy --strip-all` (what rustc 1.92 does for `strip = true` on Darwin; `link.rs:1022-1036`) | Still differs: 48 bytes in `LC_UUID` and in the code-signature hashes. The UUID was computed before the strip. |
  | `-g -Wl,-S` | Identical across paths, with no paths in the binary. |
  | `-g0` | Identical across paths. |

  Rust's shipped std rlibs carry line-table debuginfo, so the rustc link inputs (including the fat-LTO object under `target/…/deps/`, a build-dir path that `--remap-path-prefix` does not touch) are likely to trigger this.
- **Also observed.** The ad-hoc signature's identifier is the output file name (`app` vs `other` gave different signatures). rustc links to `deps/<crate>-<metadata-hash>`, which is stable, but any rename before signing changes it.
- **Why it matters.** Liana never sees this, because it builds only in the Nix sandbox (`/build`). G-13's second build at another path will. That is the same class of bug as the Windows import order.
- **Fix.**
  - In G-14, add `-C link-arg=-Wl,-S` (zig accepted it here and produced path-independent output) or otherwise ensure no stabs.
  - Keep the binary name fixed through to signing.
  - Make "two builds at different paths match" an explicit G-14 done-when line *before* llvm-lipo, not only after it.

### I6. §5 G-13/G-14 vs the Xcode SDK licence: the permanent CI gate puts the SDK on a server. The text does not say how each builder lawfully obtains it.
- **Claim.** G-14 says "The same G-13 gate applies", and G-13 is "CI, permanent". G-14 says "Brian downloads the `.xip` with his Apple ID … No store path containing it is pushed to any binary cache."
- **Source.** The [Xcode and Apple SDKs Agreement](https://www.apple.com/legal/sla/docs/xcode.pdf) (EA2002, 06/08/2026) says:
  - "You agree not to install, use or run the Apple Software … on any non-Apple-branded computer or device, or to enable others to do so."
  - "You agree not to … upload to or host on any website or server … redistribute … or to enable others to do so."
- **The gaps:**
  - A Linux CI runner holding the SDK is both of these. The "On a Mac" option of O-1 needs a macOS CI runner to keep G-13 in CI.
  - G-11 and the signing section need "every builder" to reproduce, and each builder needs its *own* Apple-ID download. Brian cannot hand his copy over, since that would be redistribution.
  - R0-1-facts I1's enforcement fix (a CI closure check of anything uploaded) was dropped.
- **Fix.**
  - In O-1, state where the macOS half of G-13 runs, for each option.
  - Add "each builder downloads the `.xip` with their own Apple ID and checks the pinned sha256".
  - Restore the CI closure check: refuse to upload any closure containing the SDK's store path.

## Minor

**M1. §2 G-2: "the app loads nothing from disk … to draw itself" is not true for fonts.**
- **Source.**
  - `i-slint-common-1.18.1/sharedfontique.rs:21` creates the collection with `system_fonts: true`, and `:81-82` honours `SLINT_DEFAULT_FONT` (a font file path from the environment).
  - fontique's default `system` feature links `yeslogic-fontconfig-sys`. That is why libfontconfig is in G-8's NEEDED list.
  - Any glyph missing from the embedded fonts falls back to host fonts, so both the rendering and the G-18 goldens can vary by host.
- **Fix.**
  - Reword G-2: "images and the app's fonts are embedded; Slint still enumerates system fonts for fallback (fontconfig on Linux)".
  - Add a check that the goldens use no fallback face, for example by rendering under an empty `FONTCONFIG_FILE`.
  - Have the launcher clear `SLINT_DEFAULT_FONT`.

**M2. §2 G-3: IBM Plex Mono is not made from a variable font.**
- **Evidence.** Cinzel-600/700 and IBMPlexSans-400/500/600 contain a residual `STAT` table and no `fvar` (they were instanced). IBMPlexMono-Regular/Medium have neither, and their names follow upstream's static naming. They are upstream static TTFs.
- **Fix.** Say "Cinzel and Plex Sans are instanced from the variable fonts; Plex Mono uses the upstream static TTFs". Record a sha256 for each.

**M3. §4 G-9: "Rust 1.92's tier-1 targets allow Windows 10 and macOS 11" is wrong for the Intel half of universal2.**
- **Source.** `rust-lang/rust@1.92.0 src/doc/rustc/src/platform-support.md`:
  - `aarch64-apple-darwin` is Tier 1 "(11.0+, Big Sur+)".
  - `x86_64-pc-windows-gnu` is Tier 1 "(Windows 10+ …)".
  - `x86_64-apple-darwin` is **Tier 2** "(10.12+, Sierra+)" (line 107).
- **Fix.** State the x86_64 slice's Tier 2 status. This was R0-1 Minor 3, not folded.

**M4. §3 [F-I8] rationale partly outdated for 1.18.1.**
- **Source.**
  - `lower_accessibility.rs` still binds `accessible-value: text` for every `TextInput`, so the raw text is in the Slint-level property, which the testing backend and the systest/MCP introspection see.
  - But the winit AccessKit bridge then overwrites the node value with the *displayed* string: `i-slint-core-1.18.1/textlayout/sharedparley/accessibility.rs:69-76`, "The displayed text, not `accessible-value`: that one is the raw `text`, which for a password field would hand out the characters themselves". Text runs are masked too (`:187-235`). Password inputs map to `Role::PasswordInput` (`accesskit.rs:709`).
- **Fix.** Keep the rule. Change the reason to: "`TextInput`'s text is an unwiped `SharedString`, and its raw value is exposed as the Slint `accessible-value` property (testing and introspection APIs). The AccessKit node is masked for `input-type: password` in 1.18.1."

**M5. §3 and §7 G-20: how the "AccessKit tree dump" is produced is not specified, and the obvious tool does not see AccessKit.**
- **Source.** `i-slint-backend-testing-1.18.1/search_api.rs:607-869` exposes Slint-level `accessible_*` properties per element, not the AccessKit tree. The AccessKit tree (with the displayed-text override in M4 and the `Text`→value mapping in I3) exists only in the winit backend, and only once an assistive-technology client activates it.
- **Fix.** Specify two layers:
  1. A testing-backend walk over every element's `accessible_label`/`accessible_value`/`accessible_description`.
  2. A real-window dump: Xvfb with an AT-SPI bus, read with pyatspi or `accerciser`; UIA on Windows.

  The secret test (I3) must run on both.

**M6. §3 secret field: "the only copy" is not literally true.**
- **The gaps.**
  - Each keystroke passes through winit's `KeyEvent.text` (`String`) and Slint's `KeyEvent.text` (`SharedString`) into the `FocusScope` callback, and none of these are wiped.
  - Any revealed or partial-view display string is likewise a `SharedString`.
- **Fix.** Reword to "the only *persistent* copy". Bound the test to the full secret and to any displayed fragment, and accept single-keystroke residues explicitly, or treat them as a residual risk in the UI spec.

**M7. §2 G-4 launcher details.**
- **Windows messages.** With `windows_subsystem = "windows"` (G-5), the launcher's "readable message" on Windows must be a `MessageBoxW`, since there is no console.
- **The probe.** A GL probe that only creates an EGL display can pass while femtovg's context creation still fails. The most faithful probe is the real UI started with femtovg in a child, reporting "first frame presented" over a pipe.
- **Fix.** Say both in G-4.

**M8. §1 Flatpak: "it works for Coldcard over the USB portal" is stated as fact. The research note marks it inferred (`03-linux-packaging.md:45`, **[I]**).**
- **Why it does not apply to this build.**
  - The portal hands over a libusb fd, which needs hidapi's *libusb* backend and `hid_libusb_wrap_sys_device`.
  - async-hwi's `coldcard` dependency builds hidapi with `linux-static-hidraw`: the crates.io API gives coldcard 0.13.0 `default = ["linux-static-hidraw"]`, and async-hwi's own `hidapi` dependency has `features = ["linux-static-hidraw"]`.
  - So with the G-6a feature set it would not work without code changes.
- **Fix.** Say "might work with a libusb hidapi build (untested)".

**M9. §1 licence: the royalty-free licence's Embedded System exclusion should be checked against the Sitting image (G-15).**
- **Source.** `slint-1.18.1/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` §3: "The License does not permit the use of the Software within Embedded Systems … a computer system designed to perform a specific task within a larger mechanical or electrical system."
- A bootable live image on an ordinary PC probably isn't that, but it is a single-purpose appliance OS.
- **Fix.** Add a line to O-5 so Brian's decision covers it.

**M10. R0-1 residues not carried into this draft.**
- **(a) libudev at link time** (R0-1 I5). `cargo zigbuild …gnu.2.28` must link against a libudev from the flake that was itself built against a newer glibc. lld may reject that library's undefined `GLIBC_2.3x` references against zig's 2.28 stubs. This is unverified, because the spike had no signer crates. Add to G-8: "the portable build is re-checked once `refugium-signers` (hidapi, serialport) is linked".
- **(b) Windows 10 minimum** (R0-1 I7). G-17 tests the oldest glibc and the oldest macOS, but not Windows 10 (22H2), which is the stated minimum. Add it.

**M11. §6 NSIS uninstaller signing.**
- **Source.** NSIS's `!uninstfinalize` "will execute 'command' … after the uninstaller EXE has been generated", during the makensis run ([NSIS docs, ch. 5](https://nsis.sourceforge.io/Docs/Chapter5.html)).
- So "signed in its own round before it is packed" means two makensis passes:
  1. The hook copies the unsigned uninstaller out for the signer.
  2. On the builders, the hook runs `osslsigncode attach-signature -sigin …` (which exists: `osslsigncode.c:3745,3838`).
- **Fix.** Spell this out, so the uninstaller's detached signature is part of the signatures repo.

## Nit

- **N1. §6.** "signapple, the only tool that extracts and re-applies detached signatures": say "the only one we found". rcodesign has no apply step (R0-1 I3), but "only" is unprovable.
- **N2. §1 and O-5.** Slint ships a third licence, `LicenseRef-Slint-Software-3.0` (commercial), in the same crate (`slint-1.18.1/LICENSES/`). O-5 lists two options; mention the third for completeness.
- **N3. §5 G-14.** The licence quote "only 'on Apple-branded' computers" paraphrases. The actual text is "not … install, use or run the Apple Software … on any non-Apple-branded computer or device" (EA2002, 06/08/2026). Quote it exactly.
- **N4. §2 G-4.** Passing the choice as `SLINT_BACKEND=winit-software` works: `parse_backend_env_var` gives backend winit with the software renderer, and `BackendSelector` falls back to the env var for whatever is unset (`api.rs:278-289`). But it is inherited by anything the UI spawns, for example the browser that `AboutSlint` opens. A launcher argument mapped to `BackendSelector::new().backend_name("winit").renderer_name("software")` is tidier.

## Verified correct

- **Slint 1.18.1 build configuration:**
  - All six G-1 feature names exist. `compat-1-2` implies the mandatory `compat-1-18` (`lib.rs:209-213`).
  - `EmbedResourcesKind::EmbedFiles` and `CompilerConfiguration::embed_resources` exist (`slint-build/lib.rs:80-95,168-180`).
  - `SLINT_BACKEND=winit-software` is valid.
  - The `renderer-skia` feature is off in the G-1 set.
- **Slint 1.18.1 accessibility:**
  - All accessibility properties named in §3 exist: `accessible-checkable`, `accessible-checked`, `accessible-item-selectable`, `accessible-item-selected`, `accessible-action-default` and `accessible-label`/`-value`.
  - The roles `tab`, `radio-button`, `radio-group`, `list-item` and `none` exist.
  - Checked is dropped without checkable, and item-selected maps to `set_selected` (`accesskit.rs`).
- **Slint 1.18.1 behaviour:**
  - The IME is enabled only on a `TextInput` `InputMethodRequest::Enable` (`winitwindowadapter.rs:2114-2134`), consistent with §3's IME row.
  - winit popups in 1.18.1 are child windows (only `ChildWindow` is handled in the bridge), so window-level capture exclusion covers them.
- **Windows:**
  - `WDA_EXCLUDEFROMCAPTURE` exists from Windows 10 2004. `NSWindowSharingNone` exists. There is no X11 or Wayland equivalent (winit no-ops).
  - **GNU ld idata sort:** `SORT(*)(.idata$2…$7)` in `x86_64-w64-mingw32-binutils-2.46/…/ldscripts/i386pep.x:159-173`.
  - `--no-insert-timestamp` gave PE timestamp 0 in the spike.
  - `#![windows_subsystem = "windows"]` is the correct attribute.
- **macOS:**
  - zig 0.16.0 rejects `-no_adhoc_codesign`. The arm64 output is ad-hoc signed and the x86_64 output is not.
  - Liana uses Xcode 12.2, `MACOSX_DEPLOYMENT_TARGET=11.0`, cargo-zigbuild and `nix-store --add-fixed`.
  - **Xcode table:** 15.2 needs Ventura 13.5 and targets 10.13–14.2. 26.1.1 targets 11–26.1.
  - **signapple:** `sign --detach`, `--hardened-runtime`, `apply`, `notarize --detach/--staple-only`, and universal-binary `.<arch>sign` files.
- **Signing and packaging tools:**
  - osslsigncode has `extract-signature`, `attach-signature` and PKCS#11 provider support.
  - The AppImage type2-runtime is statically linked (musl) and GPG-signed.
- **Snap:**
  - `hidraw` and `serial-port` slots are `slot-snap-type: [core, gadget]` with `deny-auto-connection`. There is no implicit slot on classic, so they don't exist on desktop distros.
  - `raw-usb` and `personal-files` have `deny-auto-connection: true` (manual connect or store grant). personal-files is for top-level hidden home directories and needs an approved snap declaration.
- **Licence:** Royalty-free 2.0 §2 allows either (a) `AboutSlint` from the top-level menu (else the splash screen) or (b) the badge on a public page.
- **async-hwi 0.0.32:** the default set and the `jade` → `reqwest` dependency are as stated.

---
C/I/M/N: 0/6/11/4
