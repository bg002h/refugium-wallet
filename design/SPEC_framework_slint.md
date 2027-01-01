# SPEC — `mr-gui` framework addendum: Slint and reproducible builds (gate G)

> **Status: DRAFT 30, 2026-10-05, post-merge owner sync.** Draft 30 records Brian's
> 13:51Z ruling: macOS is a tier 2 build priority (§1 "Platform tiers"), so gate G
> closes on Linux and Windows and G-14 moves out of it, and his 13:52Z answer on O-13:
> v1.0 ships without waiting for macOS. Draft 29 records Brian's
> 11:07Z answers: ship the .deb (O-6), the Sitting image is not an embedded system
> (O-5), and the permanent macOS half of G-13 runs on the 13764k self-hosted runner
> (O-1). Draft 27 records the
> UI brainstorm rulings of 09:50Z and 09:55Z on P-23 (option (b), S7 archive contents),
> and Brian's acceptance of P-13 (10:35Z), which closes O-11. Draft 28 records Brian's
> 11:00Z answers on O-1, O-2, O-5 and O-6. Draft 22 closed the R0 loop
> at 0 Critical / 0 Important (R0-20) and merged as refugium-wallet PR 3 (head
> 12d81b1, merge a8dd5f2). The owners then folded §10 into the UI spec and the plan on
> refugium-wallet PR 2 (branch `claude/project-thread-rcj081`) and sent back rulings
> and defects. Draft 23 recorded those rulings (§8, §10) and fixed the defects. Draft
> 24 folds review R0-21 of draft 23
> (`agent-reports/framework-slint/R0-21-owner-sync.md`, 0C/2I/6M/5N, cited
> [R21-x]) against the owner documents at 6cc002b (UI spec draft 22, plan draft 8),
> with the UI brainstorm ruling of 2026-10-05 09:20Z and two asks from that thread.
> Draft 25 folds review R0-22
> (`agent-reports/framework-slint/R0-22-owner-sync.md`, 0C/3I/5M/2N, cited
> [R22-x]) and re-syncs to the owner documents at d376ce1 (UI spec draft 22, plan
> draft 8), with the UI brainstorm rulings of 2026-10-05 09:25Z and 09:30Z [R22-N2].
> Draft 26 folds review R0-23
> (`agent-reports/framework-slint/R0-23-owner-sync.md`, 0C/1I/1M/2N, cited
> [R23-x]) and re-syncs to the owner documents at b115fed, with the UI brainstorm
> ruling of 2026-10-05 09:45Z [R23-I1]. Its fold rows are §9 "Owner sync 2026-10-05".
>
> **Review history.** Drafts 2 to 22 folded review rounds R0-1 to R0-20. The reports
> are in `agent-reports/framework-slint/`. Citations: [C-x] and [F-x] are
> R0-1-completeness and R0-1-facts; [C2-x] and [F2-x] are R0-2's consistency and
> facts reports; [Rn-x] is round R0-n. Draft 1 was a standalone app spec
> (`/mnt/project-files/desktop-app/SPEC_desktop_app.r1-superseded.md`); R0-1 found it
> duplicated and contradicted the UI spec and the plan, so draft 2 narrowed it to what
> the plan's **gate G** needs. The fold table is §9.
>
> Written by the framework thread. The UI spec (§4.5) calls it "App framework and
> reproducible builds"; its session title is "Desktop app framework and reproducible
> builds". It is one thread [C2-N1].
>
> **Precedence.** `SPEC_ui_refugium_wallet.md` (the UI spec) and
> `IMPLEMENTATION_PLAN_mr_gui_v1.md` (the plan) govern. This addendum only says
> how their requirements are met in Slint, and how the builds are made reproducible.
> Where this addendum seems to contradict them, they win and this addendum is wrong.
> Where this addendum needs a change in them, it does not make it: §10 lists each
> proposed change for their owners, and §8 lists what needs Brian's decision.
>
> **Evidence:** `/mnt/project-files/desktop-app/` holds RECOMMENDATION.md, research/,
> spike/ (source with flake, REPRO-REPORT.md, the independent REVIEW.md, screenshots)
> and reviews/.
>
> Requirements are numbered `G-n`. Numbers are stable ids, not order: a rule added
> later gets a letter suffix (G-5a, G-10a) rather than a renumbering.

## 1. Decision record (for plan gate G and §9 item 1; UI spec §4.5 and §14 item 1)

- **2026-10-05 03:41 UTC:** Brian adopted **Slint** for `mr-gui` (decision card in the
  framework thread, after the spike). The fallbacks were iced, then Tauri. The
  reasons, from RECOMMENDATION.md:
  - Tauri's bundler is not deterministic: MSI gets random WiX GUIDs and the
    AppImage runtime is unpinned.
  - Tauri depends on the host's WebKitGTK on Linux, and brings a web engine and an
    npm tree into a wallet.
  - iced lacks screen-reader support and a mobile path.
  - Slint met the looks bar (Brian: "The images are beautiful", 01:17).
- **Where the decision is recorded** [C2-I1]. The owners folded it on refugium-wallet
  PR 2: UI §4.5 and §14 item 1, and the plan's gate G and §9 item 1 (§10 P-1 to P-5).
  P-1's folded text still says the flake cross-builds all three platforms; the
  correction is in §10 P-1 (owner sync).
- **Spike results (2026-10-05):**
  - Linux (Nix-native, and portable glibc 2.28) and Windows (mingw-w64) rebuilt
    **bit-identically**.
  - The test covered a full recompile, a second checkout at another path, another
    user and another time zone. An independent review confirmed it on the final
    source (REVIEW.md).
  - **macOS was not attempted** (it needs Apple's SDK).
- **Platform tiers (Brian 2026-10-05 13:51Z: "Let's put Mac as a tier 2 build
  priority").**
  - **Tier 1: Linux and Windows.** They gate every milestone: gate G, plan A0, every
    S-phase Done-when that names a platform, and every release.
  - **Tier 2: macOS.** The flake keeps the macOS target and every macOS rule in this
    addendum (G-9, G-10a's Apple SDK rule, G-13, G-14, G-17). macOS work starts once
    the tier 1 work in hand allows, and macOS failures never block a tier 1
    milestone. A macOS build ships only after G-14 and G-17's macOS rows pass.
  - **v1.0 ships on Linux and Windows without waiting for macOS** (Brian 2026-10-05
    13:52Z, O-13). macOS joins the first release after its G-14 and G-17 pass.
- **When gate G closes** [C2-I2]. The plan's gate G needs Brian's recorded choice, the
  reproducible build on the platforms it covers, and the Slint licence choice. This
  addendum therefore proposes that gate G closes when all of these hold:
  1. the decision is folded into the plan and the UI spec (P-1 to P-5). Met: folded
     on refugium-wallet PR 2 [R21-M4];
  2. the tier 1 reproducible builds hold: Linux and Windows bit-identical. Met by the
     spike (above), to be re-run on the A0 flake. G-14 (macOS) is **not** part of
     gate G, since macOS is tier 2 (Brian 2026-10-05 13:51Z);
  3. Brian has decided the licence (O-5). Met: royalty-free 2.0 (Brian 2026-10-05 11:00Z).

  An arm64 start on real Apple hardware is **not** part of gate G either. It is in
  G-17, before the first release that carries macOS. Brian has an Apple Silicon Mac available occasionally
  for testing (Brian 2026-10-05 11:00Z; O-2), which serves G-17.
- **Slint licence: royalty-free 2.0** (plan gate G; O-5; decided, Brian 2026-10-05 11:00Z) [C2-I2, C2-N3]. The royalty-free licence
  2.0 was recommended. It leaves Refugium's own licence free (MIT/Unlicense like the
  sibling repos, or anything else). Its one condition is attribution, by either:
  - (a) the `AboutSlint` widget in an About screen reachable from the top-level menu;
    or
  - (b) the "Made with Slint" badge on the public download page.

  With the royalty-free licence chosen, this addendum uses **(b)** [C2-M9, R3-N3]. UI §6 has no About screen, and `AboutSlint`
  opens `https://slint.dev` in the browser when clicked. That is a second server,
  against UI §4.2, and pointless on the Sitting image. Option (a) needs the UI owner
  to add an About screen and a variant without the link.

  The royalty-free licence excludes use "within Embedded Systems". The Sitting image
  (G-15) is a single-purpose OS on an ordinary PC. **Decided (Brian 2026-10-05
  11:07Z): it is not an embedded system**, so the royalty-free licence covers it
  (O-5) [F2-M9].

  GPLv3 is the alternative; it makes every shipped binary GPLv3 as a whole. Slint
  also ships a commercial licence (`LicenseRef-Slint-Software-3.0`), listed for
  completeness [F2-N2]. This is the thread's reading of Slint's LICENSE.md and the
  licence texts, not legal advice.
- **D3 Linux packaging (UI spec D3, plan §9 item 11, O-6)** [C2-N3]. Brian approved the
  tarball and the AppImage (Brian 2026-10-05 11:00Z) and the .deb (11:07Z). Decided:
  - a tarball and an AppImage, plus a .deb that installs udev rules for signers only
    (G-16);
  - Flathub as a later, optional channel;
  - no Snap.

  Snap is out for four reasons:
  - Snap's `hidraw` and `serial-port` slots exist only on Ubuntu Core devices.
  - On desktop, `raw-usb` needs store approval or a manual `snap connect`.
  - The hidden `~/.bitcoin/.cookie` needs `personal-files`.
  - Snap has no reproducibility programme.

  Flatpak was explored, with three findings:
  - Coldcard over the USB portal is **inferred, not tested** [F2-M8]. The portal hands
    over a libusb file descriptor, but async-hwi's `coldcard` dependency builds hidapi
    with its `linux-static-hidraw` backend. So it would need a libusb hidapi build and
    code changes.
  - Jade (USB serial) realistically needs `--device=all`. (Moot for v1, which is
    Coldcard only, G-6a.)
  - Flathub signs the build, so our attestations wouldn't cover it.

  (research/03-linux-packaging.md.) The .deb is decided (Brian 2026-10-05 11:07Z; O-6).
- **Architectures** [C2-M15]. As proposed, v1 ships x86_64 only on Linux and Windows,
  and universal2 (x86_64 and arm64) on macOS. There is no Linux aarch64 and no Windows
  on Arm. UI D1 says only "Linux, macOS and Windows", so this scope is O-8.

## 2. Slint configuration

- **G-1 Features:**
  - `slint = { version = "=1.18.1", default-features = false }` with exactly
    `std`, `compat-1-2`, `accessibility`, `backend-winit`, `renderer-femtovg`,
    `renderer-software` and `unstable-winit-030` [C2-I6, F2-I1].
  - `unstable-winit-030` exposes `slint::winit_030::WinitWindowAccessor`, which §3's
    capture-exclusion and IME rows need, and §3's keyboard row for its modifier resync
    (`on_winit_window_event` and winit's `ModifiersChanged`, UI §5.5 [D24-E31]). It is an
    unstable API tied to winit 0.30, and
    upstream says it "may be removed or changed in future minor releases". The
    `=1.18.1` pin holds it. Any Slint upgrade, or any winit change underneath it,
    re-checks that the accessor, `on_winit_window_event` and `Window::set_content_protected`
    still exist and re-runs U1's capture and IME tests and the D24-E31 rows (UI spec,
    "Build impact (walk-2 PR 4)"). The feature only exposes winit, which
    `backend-winit` already builds, so it adds no download at build time (G-10).
  - The Qt backend and `renderer-skia` stay off. Skia's build normally downloads
    prebuilt binaries, which breaks G-10.
  - A Slint upgrade is a deliberate change. It re-runs the G-13 reproducibility
    gate and the G-18 screenshot goldens [C2-M2].
- **G-2 Resources:** images and the app's own fonts are embedded at build time
  (`slint_build::CompilerConfiguration::embed_resources(EmbedResourcesKind::EmbedFiles)`),
  so every glyph Refugium's own text needs comes from the binary (UI spec §5.2)
  [C2-M3, F2-M1].
  - Slint still enumerates system fonts for fallback (fontconfig on Linux, hence
    libfontconfig in G-8). A glyph missing from the embedded fonts would come from the
    host. G-18 therefore checks that the goldens use no fallback face, by rendering
    under an empty `FONTCONFIG_FILE`.
  - Slint honours `SLINT_DEFAULT_FONT`, a font file path taken from the environment.
    The launcher (G-4) clears it before starting the UI.
- **G-3 Fonts:**
  - Cinzel (600 and 700) and IBM Plex Sans (400, 500 and 600) are static instances
    made from the upstream variable fonts by a script pinned in the flake (fontTools
    `varLib.instancer`, then the name-table normalisation the spike used). IBM Plex
    Mono (400 and 500) uses the upstream static TTFs [F2-M2].
  - Each source font's sha256 is recorded, and so is each shipped font's.
  - The OFL licence files ship in every package.
  - Non-English seed wordlists are out of v1 Create (plan §1). When they arrive,
    fonts covering their scripts will be needed, and that is a G-1/G-3 change.
- **G-4 Renderer fallback** [C2-I5, C2-M7, F2-M7, F2-N4, R3-I2, R3-I4, R3-M2, R3-M3,
  R3-N4, R4-I1, R4-M1, R4-M2, R4-M3, R4-M4, R4-M5, R4-N2, R5-I1, R5-M1, R5-M3, R5-N1,
  R5-N3, R6-M1, R6-M2, R6-M3, R6-M4, R6-N1, R6-N2, R7-M1, R7-N2, R7-N3, R8-M1, R8-N1, R8-N4]:
  - `mr-gui` MUST start without OpenGL, which happens in VMs, RDP sessions, basic
    drivers, wine and some live images (the Sitting image included). The spike
    panicked here (REVIEW.md I2).
  - The fallback can't happen inside the running process. The GL context fails
    inside the event loop, after `set_platform` and winit's one-per-process event
    loop are already used, and `panic = "abort"` rules out catching a panic
    [F-C2].
  - So `mr-gui` starts through a launcher step in the same binary. The launcher is
    the parent process; the UI runs in a child. The launcher never opens a window
    itself: any window it needs comes from a child (the UI, or the message-only
    child below).
    1. The launcher checks the runtime libraries the UI will `dlopen` (G-8). It
       checks the X11 set or the Wayland set, according to the session
       (`WAYLAND_DISPLAY` or `DISPLAY`), not both [F2-I4]. The check is a `dlopen`
       of each soname, and **any** failure (not found, unreadable, not a valid
       library) counts as missing; it is not a file-existence probe [R10-M3]. If the window-system set
       is incomplete, the start ends here: the launcher shows the missing-library
       message (below) and exits with a non-zero status. It does not go on to step 2
       [R4-N2]. A missing GL library alone does not end the start: step 2 is skipped
       and the software child starts directly.
    2. It starts the real UI with femtovg in a child process. The child signals
       "first frame" to the launcher over a pipe.
    3. If the child exits before that signal, or sends nothing within a fixed
       timeout, the launcher kills it and waits for it to exit. Only then does it
       start the UI again with the software renderer. So two UIs never run at once.
       No secret is held before the first frame, so the restart loses nothing.
    4. If the software child also exits, or times out, before its signal, there is
       no third try. The launcher shows the start-failure message (G-5a) and exits
       with a non-zero status.
  - **The first-frame signal, per renderer** [R3-M2, R4-M1, R5-M1]. The aim is that
    the signal means a frame reached the screen, so that a failure at present counts
    as a start failure and gets the software retry. In Slint 1.18.1 and winit 0.30.13
    the signal is **weaker than that**, and this addendum says so rather than
    promising it:
    - **femtovg:** Slint notifies `AfterRendering` **before** it presents the surface
      (the buffer swap). So the child does not signal from that callback itself.
      Inside the first `AfterRendering` callback it starts a zero-delay
      `slint::Timer`, which fires in a later event-loop iteration, and signals from
      that timer. In the normal path that is after the present.
    - **femtovg on X11, Windows and macOS:** Slint pre-renders the first frame before
      the window is mapped and discards that draw's result. A first present that
      **returns an error** is therefore swallowed: the timer still fires, the child
      signals, and the next draw's failure ends the event loop after the signal. Only
      a first present that panics or aborts is caught as a start failure.
    - **software:** the software renderer does not implement the rendering notifier
      (it returns `Unsupported`). The child signals from a zero-delay timer started in
      the first winit `Resized` event it observes through the accessor, which is
      after the window and its softbuffer surface exist (a surface-creation error
      exits before any signal). On X11, Windows and macOS the pre-render has run by
      then. On Wayland, winit's first configure emits `Resized` and the first redraw
      in the same event-loop iteration, so a zero-delay timer started in that
      `Resized` fires in the next iteration, after the first draw [R6-M2]. That filter is
      the window's one winit event filter: Slint 1.18.1 keeps one per window, and a second
      `on_winit_window_event` replaces the first (`i-slint-backend-winit` `lib.rs`
      L1213-1226). It also carries §3's modifier resync, and it is installed for every
      renderer, the femtovg child's window and the message-only child's included [D24-E31].
    - **Residual, stated** [R6-M1, R6-M2]: on X11, Windows and macOS, Slint discards
      the result of the first, pre-mapped draw for **every** renderer, so a first
      present that returns an error is swallowed, for the femtovg child and the
      software child alike. That, and any later present failure, is reported as a
      **crash** (G-5a), not retried in software. No secret is at risk: none is held
      before the first frame. To soften this, on Linux and Windows, a crash within a
      few seconds of the first frame, when hardware graphics (the femtovg child) were
      in use, adds the hint to try `--software-render` (wording: P-16) [R7-N3,
      R8-N4]. A crash of the software child, or a start failure, never adds it: the
      software renderer has already been tried [R6-M3].
    - The child sends the same signal format for both renderers.
  - Both children select the backend with
    `BackendSelector::new().backend_name("winit")`, with `renderer_name("femtovg")` or
    `renderer_name("software")` [R3-N4]. The renderer choice reaches the child as a
    launcher argument, not as `SLINT_BACKEND`, which anything the UI spawns would
    inherit.
  - **The decision is made afresh at every start. Nothing is persisted.** There is no
    flag file and no stored "previous start failed". A file read before any profile
    is unlocked would be a second, unencrypted store, which UI §10.3 does not allow,
    and on the Sitting image it would break plan S2's no-write test.
  - **Caches the child would write** [R3-I4]. The launcher writes nothing, but the
    GL and font stack inside the UI child can:
    - Mesa writes a shader disk cache under `$XDG_CACHE_HOME` when femtovg compiles
      its shaders, on hardware drivers and llvmpipe alike. The launcher sets
      `MESA_SHADER_CACHE_DISABLE=true` and `MESA_GLSL_CACHE_DISABLE=true` (older Mesa)
      for the child, and `__GL_SHADER_DISK_CACHE=0` for NVIDIA's own driver.
    - fontconfig writes a per-user cache under `~/.cache/fontconfig` when it scans a
      font directory that has no valid cache. On the Sitting image, the image ships
      prebuilt fontconfig caches in its closure, so nothing should be written. The
      user cache directory is also on tmpfs (G-15), but only as a second line of
      defence: the no-write test still fails on any file written there [R4-M4]. On an
      ordinary Linux host, a fontconfig user cache is the host's shared, non-secret
      font cache, which every app on the host writes. It is stated as a residual
      (P-16).
    - On Windows and macOS, the GPU driver's own shader cache is outside the app's
      control and non-secret. On macOS, AppKit may also write saved window state
      (`~/Library/Saved Application State/<bundle-id>.savedState`), since winit
      0.30.13 never sets `NSWindow.restorable` to `NO` and has no setter for it. So
      product code has one direct `objc2` use [R5-M3, R6-N1]: three messages, on the
      main thread. raw-window-handle's `AppKitWindowHandle` carries only the `NSView`,
      so it sends `window` to the view, `setRestorable:` with `NO` to the window, then
      `isRestorable` to read it back. The `objc2` and `objc2-app-kit` versions are
      pinned to the ones winit 0.30.13 uses (0.5.2 and 0.2.2), so no second copy is
      linked. If the read-back is not `NO`, saved state
      stays a residual on that system. This is the macOS counterpart of §3's one
      read-only `GetWindowDisplayAffinity` call. What each platform actually writes is
      measured in G-17, and P-16's residual list (UI §10.3) is the measured list
      [R4-M5].
  - A user can force the software renderer with a command-line flag
    (`--software-render`) or the environment variable `REFUGIUM_SOFTWARE_RENDER=1`.
    The launcher reads it; the child never sees it. There is no UI control for it,
    because UI §6 has no settings screen. The UI owner ruled "none" on §10 P-17: no
    UI control.
  - **How the launcher shows a message** (a crash, a start failure or a missing
    library) [R4-I1]:
    - **Windows:** the launcher has no console (G-5), so the message is a
      `MessageBoxW`, which needs no extra library.
    - **Linux, window-system set present:** the launcher starts a **message-only
      child**: the same binary, with `renderer_name("software")`, holding no secret
      and loading no profile, which draws the message in a small window with one
      button and exits when it is closed. This is the first choice for every crash and
      start-failure message on an ordinary desktop and in the Sitting image's kiosk.
      The message also goes to stderr.
    - **If the message-only child fails too** [R5-I1]. It uses the same winit and
      software stack that may just have failed (window or surface creation, a refused
      X connection, a Wayland compositor rejecting the surface, a hang before the
      first draw, or the X server going away). So it sends its own first-frame
      signal, by the software rule above, with its own timeout. It exits with status
      0 only when the user closes it. If it times out before its signal, or ends in
      **any way other than status 0** (a non-zero status, or death by a signal:
      `panic = "abort"` ends in `SIGABRT`; Rust's `ExitStatus::success()` covers
      both), before or after its signal, the launcher kills it if needed and falls
      through to the helper chain below, and then to stderr only. That covers a
      swallowed first present too [R6-M1, R7-N2]. If the user had already seen the
      window, the helper shows the same message again; that is harmless.
    - **Linux, window-system set missing** (any of the X11 or Wayland set, G-8): no
      winit window can open, under any renderer (REVIEW.md I1 shows the panic under
      `winit-software` too), so the message-only child cannot work either. The
      launcher then tries helpers in order, if installed: `zenity`, `kdialog`,
      `xmessage`, then `notify-send`. **Any of them may fail for the same reason**
      [R4-M2]: `zenity` (GTK), `kdialog` (Qt) and `xmessage` (Xaw) are X11 clients
      that link libX11, and Qt's xcb plugin also needs libxkbcommon-x11 and
      libxcb-xkb, the spike's exact failure. Only `notify-send` avoids the X
      libraries, and it needs a running notification daemon. The modal helpers come
      first because a notification bubble times out. A failing helper falls through
      to the next. The message always goes to stderr too. It names each missing
      soname and its Debian and Fedora package.
    - **Linux, only GL missing:** the software child starts and the app runs. No
      message is needed beyond a note in the UI's diagnostics.
    - **macOS:** GL is always present and the window-system libraries are part of the
      OS, so the missing-library path does not arise. Crash and start-failure
      messages are shown by `osascript` from the parent, which does not make the
      parent an app or add a Dock icon [R4-M3]. The text is passed as an argument,
      never spliced into the script:
      `osascript -e 'on run argv' -e 'display alert (item 1 of argv)' -e 'end run' "$msg"`
      [R5-N1]. There is no `--`: osascript(1) does not document it, and the message
      always starts with "Refugium" [R6-N2].
  - **How each package avoids that path.** The .deb declares the libraries in
    `Depends:` (G-8), so the package manager installs them. The AppImage bundles
    none of them (packaging spec, WP-D4). It and the tarball carry a desktop entry
    and a README that names `mr-gui --check-libs`, which prints the missing sonames
    and packages in a terminal.
  - **Residual** [R3-I2, R5-I1]: on Linux the user sees nothing, and the message is
    only on stderr, when both of these hold:
    - no message window can open: the window-system libraries are missing (in
      practice, the tarball on a bare host), **or** they are present but the
      winit and software stack fails for the message-only child as well;
    - and no helper works: none is installed, or each fails for the same reason
      (the X-based helpers share the X connection and libraries).

    In the Sitting kiosk, which carries no helper, the second case is silent. Release
    notes say so, and say to start from a terminal if Refugium does not appear.
  - **macOS and the two-process launcher** [R3-M3, R4-M3]. On macOS the parent never
    creates an `NSApplication`, and it starts the bundle's executable again as the
    windowed child. The parent stays, for G-5a's crash message, which it shows with
    `osascript` (above). G-14's real-Mac start checks how the Dock shows it (one icon,
    no lasting bounce), that the child is activated, and that a forced crash shows the
    alert with the expected text [R6-N2]. If the Dock check fails, macOS skips the probe and runs femtovg in one
    process (GL is always present there), and G-5a's crash message on macOS is then
    an item for this thread before G-14 closes.
  - **Tests** force each path [R8-N1]:
    - missing GL;
    - a missing xkbcommon-x11. It asserts the visible outcome: with a fake helper on
      `PATH`, the helper is called with the message; with a fake helper that fails,
      the next one is tried; with none, the message is on stderr and the exit status
      is non-zero [R4-M2];
    - a femtovg child that dies before its signal, or at its first present, by a
      panic and by an injected `Err` return. The `Err` case asserts the stated
      residual [R5-M1]. Its mechanism is in the next bullet;
    - a femtovg child that signals late. It asserts that only one UI runs;
    - a software child that also fails;
    - a forced crash after the first frame, which must show the message-only child's
      window, **including on the Sitting configuration** [R4-I1];
    - a forced start failure in which the software stack is broken for **every**
      child, the message-only child included. It asserts that a fake helper is
      called, and with none, that the message is on stderr [R5-I1];
    - the flag and the environment variable.
  - **How the injected `Err` is produced** [R6-M4, R7-M1, R8-M1]. A test wrapper
    `libEGL.so.1` is placed first on the library path, under Xvfb with llvmpipe.
    - Its `eglSwapBuffers` returns `EGL_FALSE` on its first call. Its `eglGetError`
      then returns `EGL_BAD_SURFACE` once, right after that failure. glutin calls
      `eglGetError` on `EGL_FALSE` and treats `EGL_SUCCESS` as success, so without
      this the frame would silently not be presented and no `Err` would reach Slint.
    - Every other call is forwarded. The wrapper reaches the real libEGL by absolute
      path, not by the `libEGL.so.1` soname, which would resolve to itself.
    - **GLX is disabled for this test** (Xvfb started with `-extension GLX`). With GLX
      present, glutin prefers GLX over EGL on X11, presents through `glXSwapBuffers`,
      and never calls the wrapper. Optionally, a GLX case injects an X error instead.
    - An `LD_PRELOAD` shim would not work: glutin resolves EGL symbols with `dlsym` on
      a library it opened itself. Patching Slint would not test the shipped code.
  - **No-write test** [R3-I4, R4-M4, R4-M5]: on every path, **the launcher and the UI
    child** (and the message-only child, and each helper the launcher runs) write no
    file outside the stated residuals [R5-N3].
    On the Sitting configuration there are no residuals: any file written, the tmpfs
    cache directory included, fails the test. On Linux it runs in CI; on Windows and
    macOS it runs in G-17, which measures the residual list.
- **G-5 Windows subsystem:** `#![windows_subsystem = "windows"]` on `mr-gui`, so no
  console window opens. The CLI stays a console binary. The CRT is mingw's
  `msvcrt.dll`; whether to move to UCRT is open item O-3.
- **G-5a Crashes and logging** [C2-I10, C-I8, R3-I3, R3-M5]. G-5 (no console) and G-11
  (`panic = "abort"`) together turn a panic into a silent disappearance (REVIEW.md
  I2). So:
  - The UI child installs a panic hook before the event loop. It writes a fixed,
    short record to the launcher's pipe: the version, and the source file and line of
    the panic. It never writes the panic payload, which could hold data.
  - The launcher sees the child exit abnormally, after its first-frame signal, and
    shows a message. Before the signal (both renderers failed, G-4) it shows a
    start-failure message instead. It shows either through G-4's message path:
    `MessageBoxW` on Windows; on Linux the message-only child when the window-system
    libraries are present (the Sitting kiosk included), and the helpers only when
    they are missing; `osascript` on macOS [R4-I1].
  - **What the message may say** [R3-I3]. The launcher cannot know what the app was
    doing, so the message claims nothing about the state of funds, plates or the
    engraver. It says that Refugium stopped unexpectedly, and gives the version and
    the file and line. A crash after a broadcast, or during a sitting's payload write,
    needs state-specific guidance. The SeedHammer is said to engrave on its own USB-PD
    supply, disconnected from both computers, so a crash would interrupt a payload
    write, never an engraving (UI §10.3, R41-M5) [R21-M3]. **That is unverified**
    until the plan's R2 rehearsal checks the device (UI brainstorm ruling 2026-10-05
    09:30Z, item 1; RC28-M3) [R22-M2]. Until then, no crash text may claim anything
    about an engraving either. **Adopted by the UI owner** (P-16, UI
    §10.3) [R4-M6]: the app gives that guidance on its **next start**, from the
    profile's or the sitting drive's state (for example: check the node for the
    transaction; on the Sitting, follow the resume and wipe rules). The sitting half
    rides on the existing Resume state. The send half depends on lane A recording a
    pending broadcast in the profile **before** `sendrawtransaction`, which plan A4
    now holds (§10 P-21, adopted) [R21-M4]. The exact wording of both messages, and
    that next-start guidance, are the UI owner's copy (UI §10.3, from P-16). This
    addendum fixes only the content rule.
  - No text the hook or the launcher writes holds a secret, a descriptor, an xpub, an
    address, an amount or a label.
  - **No log file is written.** UI §10.3 allows one encrypted file per profile and
    nothing else, so a log file would be a second store. Diagnostics go to stderr
    only, and only with `--diagnostic`. Values of wallet types are redacted at the
    type level: their `Debug` and `Display` print `[redacted]`.
  - **`--diagnostic` on Windows** (owner sync, [R21-M1]). `mr-gui` is a
    `windows_subsystem = "windows"` binary (G-5), so it has no console, and its
    standard handles are invalid unless its parent passed them down. Diagnostics
    come mostly from the UI child, whose parent is G-4's launcher, not the shell. So:
    - **The launcher** checks `GetStdHandle(STD_ERROR_HANDLE)` first. The handle is
      unusable if the call returns `NULL` or `INVALID_HANDLE_VALUE`, or if
      `GetFileType` on it returns `FILE_TYPE_UNKNOWN` with `GetLastError()` other
      than `NO_ERROR` (a GUI process started from a console on Windows 8 or later
      can hold a non-null handle it cannot write to) [R22-M5]. Then it calls
      `AttachConsole(ATTACH_PARENT_PROCESS)`; Microsoft's
      `AttachConsole` documentation names this as the call for `/SUBSYSTEM:WINDOWS`
      programs, whose handles are valid at start only when inherited. If stderr is
      already valid (redirected, as in `mr-gui --diagnostic 2> diag.txt`), it does
      not call it.
    - **The launcher hands its stderr to the UI child** by handle inheritance, so the
      child never calls `AttachConsole` itself. The handle must be inheritable, and the
      child is started by `CreateProcess` with `bInheritHandles` set and the handle in
      `STARTUPINFO.hStdError` (`STARTF_USESTDHANDLES`). Rust's `Command` with
      `Stdio::inherit()` does this; a hand-written spawn must too [R22-M5].
    - Started from a terminal, stderr reaches that console. The shell does not wait
      for a windowed program, so the output can mix with the prompt;
      `start /wait mr-gui --diagnostic` in `cmd` avoids that. Started any other way
      (from Explorer, say), the call fails, no console is created, and **stderr is
      lost**, unless the parent redirected it.
    - U1 tests three cases, each for output from the **child**: from a terminal,
      redirected to a file, and from Explorer (output lost, nothing else changes).
  - **No `unwrap` or `expect` in hand-written code** [R3-M5]. clippy's
    `unwrap_used` and `expect_used` are denied in `mr-gui`'s hand-written modules,
    outside tests. They are not denied crate-wide: the module that
    `slint::include_modules!` generates allows only `clippy::all`, `pedantic` and
    `nursery`, and emits `.unwrap()` in many places. U1 checks that the deny builds
    cleanly beside the generated code. The same rule for lane A's crates is proposed
    to the plan (§10 P-20).
  - Core dumps and crash reporting stay off while a secret is held (UI §10.1, plan
    A5).
  - UI §10.3 holds the logging and crash-message rule (P-16, adopted with owner
    edits).
- **G-6 UI thread:** lane A's calls that block (RPC, signer I/O, scans, key
  derivation) run off the UI thread. Results come back with
  `slint::invoke_from_event_loop`. Screens hold no rules of their own (plan lane U).
- **G-6a async-hwi** [C2-I8, C2-N2, F-C1]: `default-features = false`, with only
  the `coldcard` feature (which also turns on async-hwi's `regex`).
  - **Why defaults must be off.** async-hwi 0.0.32's `Cargo.toml` (crates.io and the
    `wizardsardine/async-hwi` repository, checked 2026-10-05) sets
    `default = ["ledger", "specter", "coldcard", "bitbox", "jade", "service"]`, and
    `service` itself turns on all five device features. Its `jade` feature carries
    an HTTPS client (`reqwest`) for Blockstream's PIN server.
  - **v1 is Coldcard only, and Jade is deferred** (Brian, decision card 2026-10-05
    03:41Z). **Jade is simply absent from v1, not behind an off-by-default feature**
    (UI brainstorm ruling 2026-10-05 06:36Z, as plan §9 item 3 states) [R21-M6]. UI
    §4.3, §14 item 3 and plan §9 item 3 already said so, so no owner text changed
    (§10 P-13a) [R21-N5]. `mr-gui` has no `jade` feature.
  - A CI check beside plan A0d's feature-graph check fails any release build whose
    graph enables an async-hwi feature other than `coldcard` and `regex`, or
    contains `reqwest`.
- **G-7 (note, not a requirement) Mobile:** Slint's iOS backend needs Skia (REVIEW.md
  I4). That is the mobile app's problem and does not affect desktop.

## 3. How the UI spec's widget rules map to Slint (feeds plan U1 and U4)

The UI spec sets the rules. Each row says how Slint meets the rule, and what U1 (and
U4, for the Sitting's screens) must prove with a test.

**Secret screens** [C2-C1, C2-I7, R3-I1]. These rows apply to every element that
takes or shows a secret, input and display alike. The list is closed **by rule**, not
by enumeration: a secret screen is every screen that UI §4.6.2's "Where secrets are
shown" rule names (it names "every sitting in §4.6.6"), plus the online hot-seed
screens. A screen the UI owner adds later is covered without a change here. The
screens known today:

- On the online computer:
  - the hot-seed field (UI §4.6.4), including the words already typed into it;
  - the "show my spending wallet's words" screen (UI §10.1).
- On the Sitting image (U4):
  - seed, BIP-39 passphrase and ms1 entry;
  - the derived hot child's words on the fallback (UI §4.6.4);
  - ms1 strings during plate re-checks (UI §4.6.6);
  - **the seed words shown by "Load a seed from its plate" (UI §4.6.6)**, the one
    screen that displays a full cold seed as words, for typing into a signer (plan
    S6);
  - every other sitting in UI §4.6.6, wherever it takes or shows a secret.
- **Not a Sitting screen:** Resume's View Secret (described in UI §4.6.3 "Resume",
  named by §4.6.2's "Where secrets are shown" rule) is the Coldcard's own screen, on
  the device [R21-N1]. The app draws nothing for it, so no row below applies.
- **Adopted by the UI owner (P-12):** the profile passphrase and the RPC password (UI
  §4.2, §10.3) use the custom widget too, though they are not "secrets" under UI
  §10.1's definition.

| UI spec rule | Slint mechanism | U1/U4 test |
|---|---|---|
| §10.1 **Secret text field**: zeroizing, memory-locked buffer; stock inputs don't wipe | Stock `TextInput` keeps its text in a `SharedString` that is never wiped, so it is **not used** on a secret screen. U1 builds a custom widget: a `FocusScope` that takes key events; a Rust-side zeroizing, `mlock`ed buffer (A5's arena) that holds the **only persistent copy**; and a rendered mask or partial view, drawn from callbacks that return only what is displayed. **Residual** [F2-M6]: each keystroke passes through winit's `KeyEvent.text` (`String`) and Slint's `KeyEvent.text` (`SharedString`), and neither is wiped. Any unmasked partial view (a typed word) is a `SharedString` too. So single keystrokes and single displayed words can survive in freed memory. Brian accepted this residual (P-13, 10:35Z; O-11 closed). | Memory scan after entry and clear. It fails if the full secret, or any run of two or more consecutive words of it, is in the process heap outside the locked arena. A5's arena is excluded while it legitimately holds the secret: the field while it is live, and the hot seed after unlock, for signing (plan A5, UI §4.6.1) [C2-M13]. Single-keystroke and single-word residues are measured and reported, not failed. The scan runs **in-process**, in a test build, reading the process's own memory (`/proc/self/mem` or the allocator's arenas), so A5's `prctl(PR_SET_DUMPABLE, 0)` stays on. A separate test checks that the release build sets the process non-dumpable [R3-M7]. |
| §10.1 **Secret display** (words or ms1 strings shown, not typed) [C2-C1] | Drawn by a `SecretText` component fed from a Rust callback that reads the locked buffer. The full secret is never assembled into one string outside the arena: each word is its own short-lived `SharedString`. The model is cleared and the component dropped when the screen closes. **Accessibility** (UI §10.1 as amended, R41-M1) [R21-I2]: by default the display is in the tree, by its role and a per-word label such as "Word 3, hidden", with no value and no word count; the word count and the words are exposed only after the per-screen opt-in (UI brainstorm ruling 2026-10-05 09:30Z, item 2; RC28-M5) [R22-I2]. So every `Text` that draws a word sets `accessible-role: none`, and a wrapper per word carries the non-secret label (see the accessibility row). **Residual:** each shown word is an unwiped `SharedString`, and the renderer's text-shaping caches may hold it, until the memory is reused. Brian accepted this residual (P-13, 10:35Z), so words are not rasterised. | The same memory scan, run after each display screen closes. The accessibility-tree test below, on every display screen. |
| §10.1 spellcheck, autocomplete and IME learning off; passphrase masked | The custom widget does no text-shaping input of its own. In Slint 1.18.1 the IME is enabled only when a `TextInput` requests it (`InputMethodRequest::Enable`), so it stays off for the custom widget. U1 also calls winit's `set_ime_allowed(false)` through the `unstable-winit-030` accessor (G-1) while the widget has focus. Masking is in the widget's render. | Per-platform check that the IME candidate window doesn't open in the secret widget. |
| §10.1 **capture exclusion** (Windows display affinity; macOS sharing type none, which some capture tools ignore; Linux cannot) | `app.window().with_winit_window(\|w\| w.set_content_protected(true))`, through winit 0.30's own call [F2-I1]. On Windows, winit calls `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)`. On macOS it sets `NSWindowSharingNone`. On X11 and Wayland it does nothing. There is no hand-written FFI to set it. The only direct `objc2` use in product code is G-4's `restorable` setting (three messages). Both renderers' children select the winit backend (G-4). **Order** [R3-M1]: in winit 0.30.13 the call runs synchronously on the UI thread (Windows and Linux always; macOS when already on the main thread, where Slint's callbacks run). So the order is the app's: on the UI thread, `set_content_protected(true)` runs **before** the secret model is filled. **Fail closed:** `with_winit_window` returns `None` when no winit window exists yet; then the secret is not shown. Protection is removed after the screen closes. Slint 1.18.1's popups are child windows, so the window-level setting covers them. **Checking that it holds:** winit discards `SetWindowDisplayAffinity`'s return value. So product code makes exactly one direct `windows-sys` call, `GetWindowDisplayAffinity`, read-only, on the HWND from winit's `HasWindowHandle`. If it returns `WDA_EXCLUDEFROMCAPTURE`, the screen states the exclusion. If it returns `WDA_MONITOR` (Windows before 10 version 2004, where the requested value acts as `WDA_MONITOR`), the screen says the window shows black in captures. Otherwise the screen says that exclusion is not in force, as on Linux. Microsoft documents the pre-2004 behaviour but not what `GetWindowDisplayAffinity` returns there, so the `WDA_MONITOR` branch is a reasonable guess: the pre-2004 test records the value it observes [R5-N2]. This case is moot if O-7 sets Windows 10 22H2 [R4-M8]. **Windows:** `WDA_EXCLUDEFROMCAPTURE` removes the window from captures; it does not blacken it. Before Windows 10 version 2004 it acts as `WDA_MONITOR`, and the window shows black. It works only while DWM composes the desktop, and Microsoft gives "no guarantee". winit ignores the return value, so U1 verifies with `GetWindowDisplayAffinity`. **macOS: best effort.** winit's own docs say `NSWindowSharingNone` does not stop every app (QuickTime is named), and Apple has an open investigation into ScreenCaptureKit (FB21115847). [F2-I2] | **Windows** (10 version 2004 or later): `GetWindowDisplayAffinity` returns `WDA_EXCLUDEFROMCAPTURE`, and the secret window's pixels are absent from a full-desktop capture. On an earlier build the window is black. **macOS:** both `screencapture` and a ScreenCaptureKit-based recorder (QuickTime, or the screenshot toolbar's recording); the result is recorded, not assumed. **Every platform:** the screen's own text says what holds on this system, as UI §10.1 requires. On Linux: no exclusion. On macOS: "the system is asked to exclude this window; some recording tools ignore it". On Windows: the exclusion, with the pre-2004 black window if G-9's minimum allows such builds [C2-M4]. |
| §10.1 a secret field or secret display is **exposed without its value** by default; its value only after the per-screen opt-in (P-14, adopted; R41-M1 for displays) [R21-I2] | Three facts of Slint 1.18.1 shape this [F2-I3]. First, `accessible-role` must be a compile-time constant, so the opt-in **cannot** change the role at run time. It uses two variants, selected with `if opted-in : …`. The default variant exposes the field by its role (`text-input`) and a non-secret label naming the field, for example "Passphrase, hidden", without its value or its length, so a screen-reader user can find the focused field (P-14, adopted) [R21-N2]. A secret display's default variant exposes each word by its role and a label such as "Word 3, hidden", without the word or the word count (UI §10.1, R41-M1; 09:30Z item 2, RC28-M5) [R21-I2, R22-I2]. The other variant carries the opted-in value (with the length, or the word count and the words). Second, role `none` does **not** hide an element's children: the bridge walks through it to accessible descendants. Third, every `Text` element automatically gets `accessible-role: text` and `accessible-label: <its text>`, and the bridge puts that label in the node's value. So inside a secret widget or `SecretText`, **every** `Text` sets `accessible-role: none` explicitly, or carries an explicit non-secret label such as "Word 3, hidden". The mask can also be drawn with `Path` or `Rectangle` elements. Stock `TextInput` is never used for secrets. Its text is an unwiped `SharedString`, and its raw value is the Slint `accessible-value` property, which the testing and introspection APIs see. In 1.18.1 the AccessKit node itself is masked for `input-type: password` [F-I8, F2-M4]. | Tree walk on **every secret screen** in the list above, with and without the opt-in, at both layers of G-20. It fails if any node's label, value or description holds a run of two or more consecutive words of the test vector, or a full ms1 string of it; or if any node inside a secret element holds any single test-vector word or the prefix `ms1`; or if, without the opt-in, a secret field or a secret display is missing from the tree, a field's label states a length, or a display's label holds a word or states the word count [R21-I2, R22-I2]. The test vectors use uncommon BIP-39 words (not the `abandon … about` vector), so ordinary labels such as "about" or "Type your ms1 string" do not trip it [R3-M6]. |
| §5.5 keyboard operation, focus ring, real buttons and labels, names for icon-only controls; contrast; target size | Every interactive element: a `FocusScope` (or a std widget that has one), `accessible-role`, `accessible-label`, `accessible-action-default`, and a visible focus ring. **One-of-N choices** (presets, epochs, Guided/Advanced/Manual) use selection semantics (`accessible-item-selectable` / `accessible-item-selected`, or tab and radio roles), never checkboxes [F-I9]. True on/off toggles set `accessible-checkable: true` with `accessible-checked` (REVIEW.md I3: `checked` is dropped without `checkable`). A status shown as a tag is part of the spoken label. Contrast comes from the `Theme` tokens; target size from each control's geometry [C2-M5]. **Selectable text** (UI §5.5 [D24-E30]) is a read-only `TextInput`, one per block, holding all the block's lines: Slint 1.18.1 gives a `TextInput` a Tab stop whenever it is enabled, read-only or not, and offers no `focus-on-tab-navigation` on it (`i-slint-core` `items/text.rs` L1225-1247; only `FocusScope` has it, `items/input_items.rs` L564, L784), so a block per line would be a Tab stop per line (walk 1 I-1); a focused read-only `TextInput` ignores Tab, so Tab moves on (`items/text.rs` L1077-1084); its select-all and copy shortcuts work read-only (L1089-1096); a middle-click pastes the selection clipboard even when read-only (L954-968, `insert` L1943-1987) and cuts the `text:` binding, so each block restores its text in `edited` and on every change of its value (UI §5.5 [walk2 r1 C-1]); a page's `Flickable` keeps `mouse-drag-pan-enabled` at its default `true` (`i-slint-compiler` `builtin_elements.rs` L1505), so on a page that scrolls a press that moves more than 8 px within 500 ms pans and a press held still that long then selects (`items/flickable.rs` L382-386, L739-750, L797-816; UI §5.5 "Mouse selection on a page that scrolls" [walk2 r1 I-1], PROVISIONAL P-18b). **Modifier keys** (UI §5.5 [D24-E31]): Slint 1.18.1 builds its Shift, Ctrl, Alt and Meta state from key events alone (`i-slint-core` `input.rs` L415-428, called at `window.rs` L1268) and drops a key event it cannot name (`i-slint-backend-winit` `winitwindowadapter.rs` L1395), such as a Shift release winit names `Caps_Lock` (`i-slint-common` `key_codes.rs` L44: no winit name); it never reads winit's `ModifiersChanged`. So each window's one winit event filter (G-4), on `ModifiersChanged(m)`, sends Slint a key release for each Slint modifier key whose platform modifier `m.state()` gives as up: `Shift` and `ShiftR` for Shift, `Alt` for Alt (Slint names both Alt keys `Alt`, `key_codes.rs` L42), and, off macOS, `Control` and `ControlR` for Ctrl and `Meta` and `MetaR` for Super; on macOS, where Slint's winit backend turns Ctrl into its `Meta` and Cmd into its `Control` (`winitwindowadapter.rs` L1326-1341), `Meta` and `MetaR` for Ctrl and `Control` and `ControlR` for Cmd. A release Slint already agrees with only sets its state up again; no element in `ui/` handles key releases. The filter sends no press and returns `Propagate` for every event, so Slint still handles each one (`winitwindowadapter.rs` L1258-1265). AltGr is left alone: winit's `ModifiersState` has no AltGr. | Per screen (plan lane U's Done-when): keyboard-only traversal test; accessibility-tree dump (G-20); a contrast check over every foreground and background token pair a screen uses (text 4.5:1, controls 3:1); a minimum-target assertion of 44 px on every interactive element's geometry, read from the headless platform's real layout (G-19). Modifier keys: the D24-E31 rows (UI spec, "Build impact (walk-2 PR 4)"): the release table, the dropped-release and held-modifier event streams, and the filter in a real winit window under Xvfb with each renderer. **Paging keys** (UI §5.5 [W3a-E1]): Slint 1.18.1 gives a key to each `capture-key-pressed` from the window down to the focused item, then to the focused item and up through each `key-pressed`, and drops it when nothing has the focus (`i-slint-core` `window.rs` L1324-1347); before that it drops the focus of a focused item clipped out of view, a Flickable's clip included, and that key goes nowhere (L1305-1309, `item_tree.rs` L410-419). A `TextInput` accepts every cursor move, read-only or not, moved or not (`items/text.rs` L1033-1042): Home and End are line moves off Apple (L1383-1386), Ctrl+Home and Ctrl+End text moves off macOS (`input.rs` L1198-1210), Page Up and Page Down move by `page-height` less a line and not at all when that is not positive (L1635-1650); `page-height` defaults to 0 (`i-slint-compiler` `builtin_elements.rs` L2287) and no input in `ui/` sets it. So each screen sits in one `PageKeys` FocusScope (`ui/widgets.slint`; `focus-on-tab-navigation` and `focus-on-click` false, no accessible role) that takes Page Up and Page Down in `capture-key-pressed` and Home and End in `key-pressed`, sets its page's `content-y` (`Paging.target`) and then takes the focus. Dialogs are not inside any screen's PageKeys (`shell.slint`). Test column, paging keys: tests/page_keys.rs, scroll.rs, round_screens.rs, selectable_drag.rs. |
| §5.4 every epoch numeral has an accessible name | `accessible-label: "Epoch 3"` / `"Origin epoch"` on the numeral's element | Accessibility-tree dump |
| §5.1/§5.2 tokens | One `Theme` global holding the tokens (as in the spike's `ui/theme.slint`) | Screenshot goldens (G-18) |

## 4. Platforms and runtime dependencies

- **G-8 Linux:**
  - The shipped binary is the **portable** build:
    `cargo zigbuild --target x86_64-unknown-linux-gnu.2.28`, interpreter
    `/lib64/ld-linux-x86-64.so.2`, no RUNPATH.
  - A CI gate fails on any `GLIBC_` symbol version above 2.28 (`objdump -T`).
  - The Nix-native binary is never shipped **to ordinary distros** [C2-I4]. Its
    interpreter and RUNPATH point into `/nix/store`, and it cannot open a window on an
    ordinary distro (REVIEW.md C1). The one exception is the Sitting image, a NixOS
    image, which carries the Nix-native build (G-15).
  - **Linked** libraries (`DT_NEEDED`) must match an allow-list in CI:
    libfontconfig, libudev (pulled in by hidapi and serialport [F-I5]), libm, libc,
    libpthread, libdl, libgcc_s and the interpreter itself (`ld-linux-x86-64.so.2`, which
    `mr-sitting` also names as a library).
  - **libudev and glibc 2.28** [F2-M10]. The portable build links against a libudev
    from the flake, which was itself built against a newer glibc. The linker may then
    reject it against zig's 2.28 stubs. The spike had no signer crates, so this is
    unverified. The portable build is re-checked as soon as `refugium-signers`
    (hidapi, serialport) is linked.
  - **Loaded at run time** (`dlopen`), by soname [F2-I4]:
    - X11: libX11.so.6, libX11-xcb.so.1, libXcursor.so.1, libXi.so.6,
      libxkbcommon.so.0, libxkbcommon-x11.so.0 and its own dependency libxcb-xkb.so.1.
      Every library in the X11 set is fatal if missing: winit aborts without the
      first four, and xkbcommon-dl panics without libxkbcommon-x11 (REVIEW.md I1)
      [R3-M4]. None of them is optional in the launcher's check.
    - GL: libEGL.so.1, or libGL.so.1 for GLX.
    - Wayland: libwayland-client.so.0, libwayland-egl.so.1 and libxkbcommon.so.0.
  - CI derives this list mechanically: the `lib*.so*` strings in the binary, plus
    `ldd` of each one found, on the G-17 distros. The result feeds the .deb's
    `Depends:` and the launcher's check (G-4). On Debian and Ubuntu these are separate
    packages (`libx11-6`, `libx11-xcb1`, `libxcb-xkb1`, `libxkbcommon-x11-0`, `libegl1`,
    `libwayland-egl1` and so on).
  - The AppImage bundles nothing: the default desktops hold the whole set (packaging
    spec, WP-D4).
  - **Architecture:** x86_64 only, as proposed (O-8) [C2-M15].
- **G-9 Windows and macOS minimums** [C2-M8, F2-M3]:
  - Rust 1.92's tiers: `x86_64-pc-windows-gnu` is Tier 1 (Windows 10+);
    `aarch64-apple-darwin` is Tier 1 (macOS 11+); `x86_64-apple-darwin` is **Tier 2**
    (macOS 10.12+). So the Intel half of the universal binary is built but not tested
    upstream. Refugium's own tests (G-17) must cover it.
  - Slint tests only on macOS versions their vendor still supports (14, 15 and 26
    at 1.18) [F-I7]. Windows 10 (Home, Pro) follows the Modern Lifecycle Policy:
    it reached end of support on 14 October 2025, 22H2 is its final version, and
    consumer Extended Security Updates end on 13 October 2026 [R3-M8, R4-M7]. A
    Windows 10 minimum (O-7) is therefore a promise beyond the vendor's own support.
    Slint still lists Windows 10 as tested.
  - Capture exclusion (§3) needs Windows 10 version 2004 or later. This addendum
    proposes Windows 10 22H2 as the minimum (O-7).
  - The minimum macOS is the deployment target (`MACOSX_DEPLOYMENT_TARGET`). It is
    separate from the SDK version: Xcode 26's SDK can still target macOS 11 [F-C3].
  - The minimums are a support promise for a wallet opened once a decade. So they go
    to Brian (O-7), not to this thread.
  - Release notes record both minimums, what was actually tested, and each vendor's
    support status.

## 5. Reproducible builds

- **G-10 Hermetic inputs:**
  - One Nix flake, `flake.lock` committed.
  - Inputs come only from immutable URLs pinned by `narHash`.¹
  - Rust is pinned exactly to **1.92.0** by `rust-toolchain.toml`, which is the
    number plan A0 cites [C2-M14]. Crates are vendored by crane `vendorCargoDeps`, and
    builds run with `--locked --offline`.
  - Nothing downloads at build time, including `build.rs` scripts and `-sys` crates.
  - **Trust note** (R0-1 I11): every builder takes the same prebuilt toolchains from
    cache.nixos.org and static.rust-lang.org, so a compromised compiler would
    reproduce everywhere. A from-source rebuild (`--option substitute false`) by at
    least one builder before v1.0.1 is open item O-4.

  ¹ In the spike these were a `releases.nixos.org` nixpkgs tarball, and crane and
  rust-overlay by `git+https` rev, because `github:` inputs failed through the cloud
  proxy. That is an environment fact, not a requirement [C2-N4].
- **G-10a Rebuilding a decade later** [C2-I12, C-I4, R3-I5, R3-M9, R4-I2, R5-I2,
  R5-M2, R6-I1, R6-I2, R6-N3, R7-I1, R7-M2, R7-M3, R7-N1, R8-I1, R8-M2, R8-M3, R8-M4,
  R8-N2, R9-I1, R9-M2, R9-M3, R9-N1, R10-I1, R10-M1, R10-N1, R10-N2, R11-I1, R11-M2,
  R11-M3, R11-N1, R11-N2, R12-I1, R12-M1, R12-M2, R12-M3, R12-N1, R12-N2, R12-N3,
  R13-I1, R13-M1, R13-M2, R13-N1, R13-N2, R14-I1, R14-I2, R14-M1, R14-N1, R14-N2,
  R15-I1, R15-N1, R16-I1, R16-M1, R17-I1, R17-I2, R18-I1, R18-N1,
  R19-I1, R19-M1, R20-M1, R20-M2, R20-N1, R20-N2].
  G-10 makes builds
  hermetic but not durable: every input sits on a third-party host. **The goal:** from
  the archive alone, with no network and no other download, anyone with an x86_64
  Linux machine that still runs the archived static Nix can check the archive against
  the signed archive attestation, evaluate the archived repository, and rebuild every output
  built from Refugium's source, bit for bit. The limits are stated below: macOS (the
  SDK, and a Darwin Nix under one O-1 option), the prebuilt toolchains (G-10's trust
  note), and a fallback if the archived Nix stops running.
  - **Refugium-built derivations, defined by the flake.** The flake exposes an
    attribute, `refugiumSources`, listing the store path of every Refugium source it
    creates: each `lib.fileset.toSource` (or `cleanCargoSource`) result and each repo
    path literal, such as the font-instancing script. A derivation is
    **Refugium-built** when its `.drv` closure has one of those paths among its input
    sources. (Matching on the flake's `self` path does not work: a filtered source is a
    new store path with no reference back to `self`.) Any derivation that depends on
    a Refugium-built one is itself Refugium-built. Two CI checks guard the
    definition:
    - a self-check fails if the Refugium-built set is empty, or if any release
      derivation is not in it;
    - **a perturbation check** [R7-M2, R8-M2] catches repo content that enters a
      build without being listed, for example a path literal the author forgot, or a
      file inlined with `builtins.readFile`. How the copy is made: CI creates a
      temporary branch from the release commit, changes every tracked file
      harmlessly (a trailing newline; a trailing comment in Nix files), and
      **commits** it with the release commit's committer date. Evaluated as a git
      flake, the copy is clean, so `self.rev` exists (it differs, as any commit's
      does) and `self.lastModified`, and therefore `SOURCE_DATE_EPOCH`, is unchanged.
      Every derivation whose `.drv` path changes must be Refugium-built, or the check
      fails. The branch is never pushed.
    - **Residual of the perturbation check** [R8-M2]: content that reaches a
      derivation only through a reader that normalises it (`lib.fileContents` strips
      a trailing newline; `fromTOML` and `fromJSON` ignore whitespace and comments)
      is not caught, because a semantic no-op leaves the parsed value unchanged. A
      version read from `Cargo.toml` is the typical case. What slips through is a
      small output reused from the archive rather than rebuilt. Flake review checks
      that such parsed values flow only into Refugium-built derivations.
  - **Who makes the archive** [R10-I1]. **One named release builder** makes it, for
    each release: the bundle, the export, `archive-paths.json` and
    `release-drvs.txt`, and writes `ARCHIVE-SHA256SUMS` (below). Who that is, is
    Brian's call with O-10. The other builders do not make their own archives; they
    verify this one before signing (below). So no two builders need to produce
    identical archive files.
  - **What the archive holds:**
    1. a `git bundle` of the repository at the release tag, made from a fresh
       `--no-local` clone at the tag. It is not an exported tree [R7-M3]: evaluating
       it as a git flake gives the same `self.rev` and `self.lastModified` as the
       release build, and G-11's `SOURCE_DATE_EPOCH` depends on the tag commit;
    2. the flake's locked input trees (nixpkgs, crane, rust-overlay), from
       `nix flake archive --json`, so the flake evaluates offline: Nix uses a locked
       input when the store path its `narHash` names is valid;
    3. **the export**, a `nix-store --export` stream of a set defined by the `.drv`
       closure of the release derivations, not by what happens to be valid in the
       release builder's store [R10-I1]: every `.drv` file in that closure, every
       input source (Refugium's own sources included, which the fallback needs),
       **every output of every non-Refugium-built derivation** in it, and the locked
       input trees of item 2 (`nix flake archive`'s paths, which are not input
       sources of any derivation) [R11-M2]. The flake's own `self` source path, which
       `nix flake archive` also lists, is **not** in the set: the bundle carries the
       source [R12-N3]. That holds because the flake never makes `self` an input
       source: `"${self}"` (as in `src = self;` or `"${self}/Cargo.lock"`) is
       forbidden, and Refugium sources enter only through `refugiumSources` (filtered
       sources and path literals, which are new store paths). A CI lint flags
       string interpolation of `self` itself (`"${self}"`, `src = self`) in the
       flake's Nix files; it allows `self.rev`, `self.lastModified` (for
       `SOURCE_DATE_EPOCH`) and `builtins.path { path = self; … }` only with a filter
       or a `name` other than `source`, and only when its result is listed in
       `refugiumSources`. (With `name = "source"` and no filter it returns `self`'s
       own path.) The lint is a heuristic; the real guard is the definition check,
       which asserts that `self`'s path is in no `.drv`'s input sources [R13-M1,
       R14-N2, R15-N1].
       **Excluded:** every output path the Apple SDK rule below refuses. The rule
       never refuses `.drv` files or input sources, so every `.drv` file and input
       source above stays in the export. No allow-listed item is in the export
       [R12-M1, R13-I1, R14-I1, R14-I2, R16-I1, R17-I1]. The release builder
       realises all of those outputs first, which also fetches every fixed-output
       source (the Rust toolchain tarballs, the crates crane vendors, and every
       nixpkgs source tarball down to the bootstrap). No Refugium-built output is in
       it. A rebuilt archive therefore has a predictable
       content set, though its bytes need not match another builder's. **A CI check
       asserts the definition** [R11-M3]: the export's paths equal that set exactly,
       so every fixed-output path is present and no Refugium-built output is. It runs
       in the release builder's job and in the verifying builders' check 3 (below).
       It also runs the Apple SDK rule's check below, content scan included, on
       every path of the export [R13-I1, R14-I1, R15-I1, R16-I1, R17-I2];
    4. **a statically linked Nix** [R7-I1, R8-I1, R12-I1]: `pkgsStatic.nix` from the
       pinned nixpkgs (or the remedy chosen under "The static-Nix precondition"
       below), which CI and the builders use. Evaluation results (lock-file
       handling, `builtins.path` and fileset store-path naming) can change between
       Nix versions, so the rebuild uses this binary rather than a later Nix. It is
       in the archive twice: as a **plain file**, `bin/nix`, at the archive's top
       level (a static ELF that runs from anywhere, so no other Nix is needed to read
       the export; it is a multi-call binary, so the import runs it as `nix-store`
       through a symlink); and inside the export, where its `.drv` closure and
       outputs are added **explicitly** by the same rule as item 3. It exists for
       Linux only (see the macOS note below);
    5. the two record files below.
  - **The Apple SDK rule, stated once** [R12-M1, R13-I1, R14-I1, R14-I2, R15-I1,
    R16-I1, R16-M1, R17-I1, R17-I2, R18-I1]. G-10a, G-14 and every upload, cache-push and
    `nix copy` check use this rule, under both O-1 options.
    - **Apple SDK sources** are listed in a maintained list in the flake, by `.drv`
      name and URL: the flake's own Xcode SDK (`requireFile` of the `.xip`, G-14);
      nixpkgs' `apple-sdk` fetch (`fetchSDK`, a `fetchurl` of
      `CLTools_macOSNMOS_SDK.pkg` from `swcdn.apple.com`, which the Darwin stdenv adds
      to every Darwin derivation); and any other Apple SDK fetch. A CI check fails if
      any fixed-output derivation in the release closure fetches from an Apple domain,
      or is a `requireFile`, and is not on the list.
    - **The rule.** Any **output path** that is exported, uploaded, pushed or copied,
      and whose derivation's build-time (`.drv`) closure contains an Apple SDK source,
      is **refused**, whether it is Refugium-built or not. The sources' own outputs
      are refused too. **`.drv` files and input sources are not outputs and are never
      refused by this rule:** they hold no SDK bytes (a `requireFile` `.drv` carries
      only a hash and a name), and the import and step 5 need them. They are still
      subject to the content scan [R18-N1].
      ("Apple SDK content" below means such an output.) The rule is over the build-time
      closure, not the run-time one: an unpack or sysroot derivation copies SDK
      content without referring to the source's store path, so a run-time-closure
      rule would let it through. A Refugium-built sysroot unpack is refused like any
      other.
    - **The only exception** is a path on the **allow-list** that also passes the
      content scan below. The allow-list is a fixed list of derivation names in the
      flake, not a definition: Refugium's macOS release outputs (`Refugium.app` and
      its zip, G-16), and, under "On a Mac" only, the Darwin Nix store-path tarball
      ("macOS and the static Nix" below). Adding a name is a spec change.
    - **Why the allow-list may ship.** This is reasoning, not legal advice. Linking a
      binary against the SDK's stubs and headers is ordinary binary distribution. It
      is what Apple's developer guidance describes for shipping Mac apps, and the
      official Nix installer tarball for macOS is built the same way. The binary
      holds compiled code, not the SDK's files. The final word is Brian's, under O-1.
    - **The check:** every exported, uploaded, pushed or copied output path whose
      derivation's `.drv` closure contains an Apple SDK source is on the allow-list
      by derivation name. And, as a **heuristic** backstop, **every** exported,
      uploaded, pushed or copied path (`.drv` files, sources and allow-listed items
      included) passes the content scan below [R17-I2]. The scan catches SDK files
      from a source not on the list when they arrive as a tree, or inside a tar or
      zip file [R19-I1].
    - **The content scan** [R18-I1, R19-I1] looks at the **file names** inside each
      path (its NAR's file tree), never at file contents. It also lists the **member
      names of every tar file (any compression) and zip file** it finds, recursively
      for nested archives, and applies the same test to them. It recognises an
      archive by its **magic bytes** (the gzip, xz, zstd and bzip2 headers, the
      ustar header, the zip local-file header), never by its file name, so a
      `.crate`, `.jar` or renamed fetch is still listed [R20-M1]. That covers the
      Darwin Nix tarball and the `.app`'s zip directly. It cannot list `.xip`,
      `.pkg` or `.dmg` files. An SDK in one of those is caught **only** by the Apple
      SDK source list; the CI check on Apple-domain and `requireFile` fetches is the
      guard there. **Residual** [R20-M2]: a `.pkg`, `.xip` or `.dmg` mirrored on a
      non-Apple domain is not caught; source review is the only guard. A `.drv`
      file is a single file with no tree, so it is scanned only for completeness
      and cannot hit. A **hit** is the real SDK shape: a directory named
      `MacOSX*.sdk` that contains
      `SDKSettings.json` or `SDKSettings.plist`, together with a `usr/include`
      directory holding **more than 50** header files (`*.h`, counted recursively).
      A real SDK holds thousands. These thresholds are part of the spec; changing
      them is a spec change.
      - **A hit fails the job.** The response is one of two, after review:
        - if the files are a genuine Apple SDK, add its source to the Apple SDK
          source list above; or
        - record a reviewed, **named exemption**: a store-path name plus an inner
          path (so it cannot cover another derivation's output), and the reason,
          kept in a fixed list in the flake. Adding one is a spec change, like the
          allow-list. The list starts empty [R19-M1]. For a hit inside an archive,
          the inner path runs through the members, with `!/` after each archive,
          for example `foo.tar.gz!/a/b.zip!/c/MacOSX14.sdk` [R20-N1].
      - **Never add a source to the list in response to a hit on a Linux build
        input.** That would refuse every output built from it, Linux release
        outputs included, and break item 3's offline rebuild. A hit there is either
        an exemption or a real defect to remove from the build.
      - **A near-miss the shape test already avoids** [R19-M1]: the llvm-project
        clang test fixtures (`clang/test/Driver/Inputs/MacOSX*.sdk`, in the sources
        zig (G-8) builds from) are `MacOSX*.sdk` directories with no headers under
        `usr/include`. They cannot hit, so they need no exemption.
    - **Why the export still imports without it.** A kept output's run-time
      references are a subset of the run-time closure of its inputs, plus its input
      sources and its own outputs [R14-N1]. None of those is Apple SDK content, since
      a derivation depending on a source is itself excluded, and no allow-listed item
      is in the export. `.drv` files refer only
      to `.drv` files and input sources, never to outputs.
    - **How the flake's own SDK enters.** Only as the output of the `requireFile`
      derivation, never as a bare store path (`builtins.storePath`, or a literal path
      string in `SDKROOT`) [R13-N2]. An importer supplies nothing for the Linux
      rebuild. For a macOS rebuild under O-1's Linux cross-build option, the importer
      downloads the same Xcode `.xip` with their own Apple ID and adds it with
      `nix-store --add-fixed`; its hash must match the `requireFile` hash. **When**
      [R13-M2, R14-M1]: after step 0 (adding it earlier would break step 0's set
      equality) and before step 2, in step 5 likewise after its step 0, and only
      where macOS outputs are rebuilt. A Linux-only rebuild builds the Linux release
      derivations and matches the Linux lines of the first attestation's
      `SHA256SUMS`. A CI runner may hold the SDK for this only on Brian's own 13764k
      runner (O-1, decided 11:07Z).
    - **Under "On a Mac"** (O-1): the Darwin stdenv pulls nixpkgs' `apple-sdk` into
      every Darwin derivation, so practically every non-Refugium Darwin output is
      Apple SDK content. The Darwin Nix tarball is the one exception, as an
      allow-listed item; it is archived as a file, not in the export. The Darwin half
      of the archive then holds only `.drv` files and sources, and rebuilding it needs
      Apple's downloads (the `.xip` and `swcdn.apple.com`'s package) and a rebuild of
      the Darwin stdenv chain. Those `.drv` files and sources are kept, since the rule
      never refuses them [R17-I1].
  - **The static-Nix precondition** [R12-I1]. A static Nix that builds, and
    reproduces, at the pinned nixpkgs is an **explicit precondition for choosing the
    pin**. It is checked in plan A0's first CI run (§10 P-22).
    - **A fact, recorded:** at the spike's pin (nixos-26.11pre1084968),
      `pkgsStatic.nix` 2.34.8 does **not** build. In `nix-util-static`, meson finds no
      `close_range`, and the fallback calls `syscall(SYS_close_range, …)`, which musl
      does not declare. It is not on cache.nixos.org because it fails, not because
      it is uncached.
    - **Remedies, in order of preference:** (1) move the pin to one where the static
      build works; (2) use another `nixVersions.*` attribute that builds statically
      at the pin; (3) apply an upstream patch fetched as a fixed-output path
      (`fetchpatch` with a hash), so the derivation stays non-Refugium-built.
    - **A repo-local patch is not allowed** for `bin/nix`. A patch file in the repo is
      a Refugium source, so every derivation depending on it would be
      Refugium-built, leaving `bin/nix` out of the export by item 3's rule.
    - **If the static Nix does not reproduce across builders** (check 1 fails), a
      new archive does not help. The remedy is to fix its reproducibility, or to
      switch to another remedy above. Nothing is signed meanwhile. G-13's one-machine,
      two-store comparison is the only evidence before check 1 that it reproduces;
      cross-builder reproducibility is first tested by check 1. That is fail-closed.
  - **The record files** [R7-M3, R8-I1, R9-I1, R10-M1]:
    - `release-drvs.txt`: each release derivation's `.drv` path, the tag's commit id,
      and the `.drv` and output paths of the static Nix (item 4) [R13-N1].
    - `archive-paths.json`: the canonical list of every store path in the export.
      Its form is fixed: a JSON array of objects with exactly two keys, `path` (the
      full store path) and `narHash` (in SRI form, `sha256-…`), sorted by `path`, one
      object per line, no other fields. The release builder produces it with
      `bin/nix path-info`'s version-2 JSON form (`--json --json-format 2` in Nix
      2.34; both flags are needed) [R11-N1], normalised by a pinned script. If a
      static-Nix remedy changes the Nix version, these flags are rechecked against
      it [R13-N1]. Any other
      Nix's output (step 5) is converted to the same form before comparing. Fields
      that differ between stores (`registrationTime`, `signatures`, `ultimate`,
      `ca`) are never in it.
  - **Two attested files, one signature** [R10-I1, R11-I1, R12-M3]:
    - **The first attestation's `SHA256SUMS`** (§6) covers the **release binaries
      only** (the unsigned artifacts). In G-10a, "`SHA256SUMS`" always means this
      file, never the second attestation's. Each builder writes its own from its own
      independent build, and the files
      must match **whole**, as plans A0 and R1 expect.
    - **`ARCHIVE-SHA256SUMS`** is written by the release builder. It lists the sha256
      of every archive file: the bundle, the export stream, `bin/nix`,
      `archive-paths.json` and `release-drvs.txt` (and the Darwin tarball, under the
      "On a Mac" option).
    - **How both are signed together.** The release builder writes a small manifest,
      `ATTESTATION-1`, holding the release tag and the sha256 of the first
      attestation's `SHA256SUMS` and of `ARCHIVE-SHA256SUMS`. Each signer makes **one
      detached signature over `ATTESTATION-1`**, and over nothing else. A signature
      on either file alone is not a valid attestation. So every signer vouches for
      the same binaries and the same archive bytes.
  - **What every other builder checks before signing** [R10-I1, R11-I1]. The order
    matters: nothing from the archive runs before check 1.
    1. **Its own `bin/nix`, independently.** With its own Nix, online, in its own
       separate clean store, into which nothing from the archive has been imported,
       it builds the static Nix and compares the result with the archive's
       `bin/nix`, byte for byte. Only if they match may `bin/nix` run. (Built in a
       store that step 0 had filled, the output would be the release builder's own,
       and the comparison would be vacuous.) **Substitution** [R12-M2]: this build
       substitutes from cache.nixos.org only, or from no cache, and never from a
       cache the release builder or CI can write to. It confirms from
       `nix build --dry-run`'s "will be built" list that every derivation in the
       chain not on cache.nixos.org was built locally. The same rule applies to
       check 5's independent build and to G-13a's builders.
    2. **The archive files are the attested ones.** It computes the sha256 of the
       exact archive files it is checking and requires them to match
       `ARCHIVE-SHA256SUMS` byte for byte.
    3. **Steps 0 and 1, and the archive's definition,** in a fresh, empty, offline
       store, with `bin/nix`: step 0 below passes; step 1 passes (the bundle's
       commit id, then evaluation, which also yields `refugiumSources`); and only
       then are the export's paths compared with the closure-defined set (item 3)
       [R12-N2].
    4. **Its own evaluation.** Its own clone of the repository, at the tag, has the
       commit id in `release-drvs.txt`, and its own evaluation of that clone gives
       exactly the `.drv` paths in `release-drvs.txt`.
    5. **Its own build, and the archive's rebuild.** Its own independent build
       (G-13a), with its own Nix and store, online, gives a `SHA256SUMS` that matches
       the release builder's whole. Steps 2 and 3 below, continued in check 3's
       store, give the same release binaries [R12-N1].

    Then it signs `ATTESTATION-1`. A builder whose check fails does not sign. If the
    cause is in the archive, the release builder makes a new archive, which every
    builder checks again. If check 1 fails, see "The static-Nix precondition": a new
    archive does not help [R12-I1].
  - **The CI rebuild, and a decade-later rebuild** (the same procedure, in two modes)
    [R11-I1]:
    - **Pre-signing mode**, on an unsigned release candidate: it skips only the
      signature verification. It still checks every archive file against
      `ARCHIVE-SHA256SUMS`.
    - **Post-release mode**, for every later rebuild: the signatures over
      `ATTESTATION-1` are required.

    Every command
    passes `--extra-experimental-features 'nix-command flakes'` and an explicit
    `--store` pointing at an **empty** local store [R9-N1]: a fresh static Nix has no
    `nix.conf`, and without `/nix` it would otherwise fall back to a chroot store
    under `~/.local/share/nix/root`. The store directory must not be world-writable
    or under a world-writable directory (Nix refuses `/tmp`), no component of its
    path may be a symlink (on some hosts `/home` or the workspace is one) [R11-N2],
    and a chroot store
    built as non-root also needs user namespaces, so CI runs this as root in a fresh
    VM [R10-N2]. The network is off and `--option substituters ''` is set.
    - **First, check the attestation** [R10-N1, R11-I1, R12-M3]: in post-release
      mode, verify the signatures over `ATTESTATION-1` (at least two builders), and
      that it names the sha256 of the first attestation's `SHA256SUMS` and of
      `ARCHIVE-SHA256SUMS`; in both modes, check the sha256 of every archive file
      against `ARCHIVE-SHA256SUMS`. Only then run `bin/nix`.
    0. **Import and check the export** [R9-I1, R10-N1]. Import the export stream.
       List every valid path in the store with its NAR hash (`path-info --all`, in
       the canonical form above) and compare with `archive-paths.json` for **set
       equality**: a NAR hash that differs, a path the record does not list, or a
       listed path that is missing, fails the job, and the store is discarded.
       `nix-store --import` alone checks only that each path is self-consistent, so
       this comparison is what makes the archive's contents trustworthy.
    1. **Evaluate.** Clone the bundle, then check out the tag (the bundle holds the
       tag but no `HEAD`) [R8-N2]. The checked-out commit must equal the commit id in
       `release-drvs.txt` [R10-N1]. From that flake reference, the evaluated release
       `.drv` paths must equal those in `release-drvs.txt`. This shows that the
       repository evaluates to the recorded derivations; step 0 shows the archive
       holds them, byte for byte.
    2. **Dry run.** Where macOS outputs are rebuilt, the SDK has been added just before
       this step ("The Apple SDK rule"). `nix build --dry-run` lists what "will be
       built" on stderr; the exit status says nothing, so the job parses that list.
       Every Refugium-built `.drv` of the release derivations being rebuilt (all of
       them, or the Linux ones when the SDK is absent) must be in it [R14-M1]: this is
       the check that catches any Refugium-built output
       that slipped into the archive. As a structured cross-check for the release
       outputs only, `nix path-info` must fail for each of them [R7-N1].
    3. **Build.** A plain `nix build`. The result must match G-13 and the first
       attestation's `SHA256SUMS`: the release builder's unsigned copy in pre-signing
       mode, the copy named in the signed `ATTESTATION-1` after [R12-M3].
    4. **Optionally, `nix build --rebuild`** as a determinism check. It cannot come
       before step 3: `--rebuild` and `--check` fail when the outputs are not yet
       valid.
    5. **The fallback path** [R8-M3]. It is for the case where `bin/nix` cannot run (a
       future kernel or sandbox), so CI tests it with a **different** Nix: the CI
       host's current Nix, whose version the job records. If that ever equals
       `bin/nix`'s version, the job says the fallback was not exercised. In a second
       empty store, with that Nix: run step 0 (converting its `path-info` output to
       the canonical form), add the SDK where macOS is rebuilt, then realise the
       `.drv` paths from `release-drvs.txt` being rebuilt (all of them, or the Linux
       ones when the SDK is absent) directly (`nix-store -r`), with no evaluation
       [R14-M1]. The result must match G-13
       too. This path needs a Nix that still reads the export format and `.drv`
       files. Both have been stable so far, which is a reason to expect it to work,
       not a guarantee.
  - **Trust and size.** The archive carries the prebuilt toolchains the builds use,
    so it inherits G-10's trust note and O-4: the checks show the archive is the one
    the builders signed, not that those toolchains are honest. Every fixed-output
    source is in it, so O-4's from-source rebuild has its sources offline; CI does
    not test that path. The archive's size (expected in the gigabytes, larger now
    that every non-Refugium output is in it) is measured at the first release and
    stated in the release notes.
  - **Until the first public release** every builder mirrors the archive privately; it
    is not published, like the signatures (§6). Plan R4 publishes it with the first
    public release, and every builder mirrors it from then on (UI brainstorm ruling
    2026-10-05 09:20Z, item 2, on P-8) [R21-M2]. Whether v1.0.1 is that release is
    Brian's call (O-12).
  - The Xcode SDK is excluded by licence (O-1). macOS rebuilds therefore depend on
    Apple's download staying available, and release notes say so.
  - **macOS and the static Nix** [R8-M4, R9-M3, R10-I1]. nixpkgs builds a static Nix
    for Linux only, and macOS does not support fully static binaries. Under O-1's
    Linux cross-build option, the macOS outputs are built on Linux, so `bin/nix`
    covers them. Under the "On a Mac" option, the macOS release derivations are
    `*-darwin` derivations, which the Linux `bin/nix` cannot build. That half of
    G-10a then archives a Darwin Nix as a **store-path tarball** that unpacks into
    `/nix/store` without Nix. The tarball is **built as a Nix derivation**, as Nix's
    own `binaryTarball` is, so it reproduces like any other output; its sha256 is in
    `ARCHIVE-SHA256SUMS`. Its `.drv` closure holds nixpkgs' `apple-sdk`, so the Apple
    SDK rule refuses it unless it is on the allow-list. It is, so it is archived (as
    a file, not in the export) only after the content scan passes on it, which lists
    the tarball's members [R15-I1, R16-M1, R19-I1]. Its rebuild depends on a macOS
    that still runs that dynamically linked Nix, as well as on Apple's SDK download.
    O-1 lists this.
  - Plan R4 holds this rule (§10 P-8, folded on PR 2; its mirror wording follows the
    09:20Z ruling, item 2).
- **G-11 Build settings:**
  - `SOURCE_DATE_EPOCH` is the commit time of the release tag, read from git
    (`git log -1 --format=%ct <tag>`) [C2-M11]. The spike's value of 1 is for the spike
    only. Every packaging timestamp (G-16) uses it.
  - `--remap-path-prefix` for the source dir, `CARGO_HOME` and the vendor dir.
  - Release profile: `codegen-units = 1`, `lto = "fat"`, `panic = "abort"`,
    `strip = true`.
  - **Stripping and plan A0d** [C2-M6]. A0d checks M0d's marker on the release
    invocation "unstripped". That check runs on the release invocation with
    `strip = false` (and no `--strip-all`, G-12), with every other setting identical.
    The shipped binary is stripped.
  - Each target is one derivation with no separately cached deps-only build: crane's
    deps tarball was not deterministic in the spike.
- **G-12 Windows linker:**
  - mingw-w64 with `-Wl,--no-insert-timestamp -Wl,--strip-all`.
  - The `deterministicMingwLinker` wrapper makes rustc's `$TMPDIR/rustc*` raw-dylib
    import libraries relative, so GNU ld's path sort (`SORT(*)(.idata$N)`) can't
    change import order.
  - The wrapper MUST also expand `@response-file` arguments. It MUST fail the build
    on any argument that contains `$TMPDIR` but does not match the handled form
    (REVIEW.md I5). Each Rust upgrade re-runs G-13.
- **G-13 Reproducibility gate (CI, permanent):**
  - Every release-candidate build is built twice.
  - **Locally compiled non-Refugium derivations** [R9-M2, R10-M2, R12-I1]. The
    archived static Nix (G-10a) is not on cache.nixos.org at the spike's pin because
    it fails to build there (G-10a, "The static-Nix precondition"). Whichever remedy
    is chosen, it may well be compiled locally, with its separately built
    components (`nix-store-static`, `nix-expr-static`, `nix-cmd-static`,
    `nix-main-static`). Other non-Refugium derivations may be compiled locally too. A
    `--rebuild` of the
    top derivation would re-run only its final link. So G-13 builds every
    non-Refugium derivation that is not substituted, the static Nix (G-10a item 4)
    and its whole chain included [R13-N1], in **two clean, empty stores**, and
    compares the NAR hashes of
    every output. Any difference fails the job.
  - The first build is sandboxed.
  - The second is a `--rebuild` from a second checkout at a different path,
    unsandboxed, with a build dir that sorts after `/nix`, a different user and a
    different `TZ`.
  - Any difference fails the job and attaches a diffoscope report.
  - This condition exposed the Windows import-order bug, so it never leaves CI.
  - **G-13 is a regression gate on one machine.** For the release-candidate builds it
    shares one Nix store and the same toolchain bytes [R11-N3]. It catches
    non-determinism, but it is not a second builder [R12-N4].
    It complements the plan's two-builder check (A0, R1, S1, S7, F9a, F9b) and never
    replaces it, except under G-13a's interim while O-10 is open, which covers A0,
    S1's pre-release builds and F9a's pre-release fork builds only. Both are needed
    for S7's signed image, for R1 and for F9b [C2-I3, R21-M2, R22-M1].
  - **The fork's flake** (`bg002h/seedhammer`, plans F9a and F9b) [R22-M1]. The plan
    gates F9a on this one-machine gate and F9b on G-13a's builders (UI brainstorm
    ruling 2026-10-05 09:30Z, item 3). G-13's rule applies to it as written: two
    clean stores, a `--rebuild` from a second checkout, and every locally built
    output's NAR hash compared. The static-Nix parts (G-10a item 4) do not apply,
    since no G-10a archive is made for the fork (G-15).
- **G-13a Builder independence** [C2-I3, C-I11]. The builders whose `SHA256SUMS`
  plans A0, R1, S1 and S7 compare, and those who reproduce the fork's unsigned image
  for plans F9a and F9b [R22-M1]:
  - do not share a Nix store, an OS install or an admin account;
  - the CI runner is not a builder;
  - before signing, check the named release builder's archive as G-10a sets out
    ("What every other builder checks before signing"). The builders do not each
    make an archive [R10-I1]. This bullet does not apply to F9a and F9b, which have
    no G-10a archive (G-15).

  **Ruling for the wallet's packages** (Brian 2026-12-27 21:26Z, "b and c", on question 5 of
  the packaging spec). Before he signs a version whose number has no `-alpha.`, three
  machines give the same `SHA256SUMS`: his computer 13764k; a second computer of his, with an
  OS install, a Nix store and an admin account of its own, which nothing on 13764k can sign
  in to; and GitHub's runner. For plan R1 this takes the place of the second bullet above:
  there the runner counts. The signed image (S7) and the fork image (F9b) keep all three
  bullets, and O-10 stays open for them and for the named release builder. Where this document
  (the interim below, O-10, §10 P-7) or the implementation plan's R1 says that R1 waits for a
  second builder to be named, or that the CI runner is not a builder, this ruling goes before
  it for the wallet's packages.

  Who the second builder is, is Brian's call (O-10). Plan R1 holds this rule (§10
  P-7, folded on PR 2). **Interim while O-10 is open** (UI brainstorm ruling
  2026-10-05 09:20Z, item 1, on P-6, and 09:30Z, item 3) [R21-M2, R22-M1]: plan
  A0, S1's pre-release builds (the H0 offline computer and the rehearsals) and F9a's
  pre-release fork builds (the rehearsal images) pass on G-13 alone. Only S7's signed
  image, R1 and the release-signed fork image (F9b) need the second builder; they
  cannot pass until it is named.
- **G-14 macOS (one of gate G's three closing conditions, §1)** [R3-N1]**:**
  - Cross-build `x86_64-apple-darwin` and `aarch64-apple-darwin` with
    `cargo zigbuild`. `SDKROOT` comes from an Xcode SDK added to the store with
    `nix-store --add-fixed` (Liana's method), and the flake takes it only as the
    output of a `requireFile` fixed-output derivation, never as a bare store path
    (G-10a) [R12-M1]. Join the two with `llvm-lipo` into
    universal2 and bundle `Refugium.app`.
  - **No debug-map paths** [F2-I5]. The link adds `-C link-arg=-Wl,-S`. Without it,
    zig writes the absolute path of each input object into the debug-map stabs when
    any input carries debug info, and Rust's std rlibs do. A later strip does not
    repair this: the `LC_UUID` and the signature hashes were computed before it. The
    spike's zig 0.16.0 accepted `-Wl,-S` and produced path-independent output.
  - **The ad-hoc signature:** zig 0.16 rejects `-no_adhoc_codesign`, so the arm64
    slice always carries an ad-hoc signature [F-I4]. That signature is a content hash.
    It is deterministic only with the rule above, and only if the binary keeps its
    name: the signature's identifier is the output file name. So the binary's name is
    fixed from link to signing.
  - **Done when, per slice, before `llvm-lipo`:** two builds of each slice, at
    different paths, match. Then the same G-13 gate applies to the universal `.app`.
  - **Where it builds is Brian's call (O-1)** [F-I1, F2-I6]. The Xcode and Apple
    SDKs Agreement (EA2002, 06/08/2026) says: "You agree not to install, use or run
    the Apple Software … on any non-Apple-branded computer or device, or to enable
    others to do so" [F2-N3]. It also forbids uploading the software to, or hosting it
    on, any website or server. Two options:
    - **Linux cross-build:** Bitcoin Core and Liana accept the licence reading this
      needs.
    - **On a Mac:** the same flake, on the 2017 Mac (Xcode 15.2, which can still
      target macOS 11) or an Apple Silicon Mac.
  - **G-13 for macOS.** A Linux CI runner holding the SDK is itself a use on a
    non-Apple computer, and possibly hosting on a server. **Decided (Brian 2026-10-05
    11:07Z, O-1):** the permanent macOS half of G-13 runs on the self-hosted runner on
    Brian's own 13764k. That runner holds an SDK Brian downloaded with his own Apple
    ID, the same use he accepted for a builder under the Linux cross-build. It is not
    a hosted server, and the Apple SDK rule (G-10a) still bars uploading, caching or
    copying the SDK or any path whose `.drv` closure holds it, CI artefacts included.
  - Either way:
    - **Each builder downloads the `.xip` with their own Apple ID** and checks the
      pinned sha256. Brian cannot hand his copy over: that would be redistribution.
    - The SDK is never committed.
    - No store path containing it is pushed to any binary cache, because pushing it
      would redistribute it.
    - **CI enforces this** with G-10a's Apple SDK rule: every upload, cache push and
      `nix copy` is refused if any output path in it has an Apple SDK source in its
      derivation's `.drv` closure, Refugium-built or not, unless that path is on the
      allow-list by derivation name. `.drv` files and input sources are never refused
      by this rule. And every path pushed, uploaded or copied, allow-listed or not,
      `.drv` files and sources included, must pass the heuristic content scan (G-10a
      "The content scan": file names only, including tar and zip member names, with
      its named exemptions) [R18-I1, R19-I1, R20-N2]. So
      the `.app` and its zip may be uploaded; a sysroot or per-slice build may not. A
      run-time-closure check would miss an unpacked SDK [R14-I1, R15-I1, R16-I1,
      R17-I1, R17-I2].
  - **Plan A0's Done-when covers Linux and Windows only** [C2-I2]. macOS is tier 2
    (§1 "Platform tiers"), so A0's macOS leg is follow-on work, not part of A0 (§10
    P-6).
  - Done when per-slice builds match, two builds of the universal `.app` match, and
    the app starts on a real Mac. The 2017 Intel Mac runs x86_64 only, so an arm64
    start needs an Apple Silicon machine (O-2). That start is part of G-17. G-14 gates
    the first release carrying macOS, not gate G (§1 "Platform tiers"). The real-Mac start also checks G-4's two-process launcher:
    one Dock icon, no lasting bounce, and the child window activated [R3-M3].
- **G-15 Sitting image** [C2-I4, C2-M10]. The Refugium Sitting image (plan lane S) is a
  NixOS image from the same flake (plan §2, S1). It runs this same `mr-gui` built with
  the `sitting` feature.
  - **It carries the Nix-native build, not the portable one.** A NixOS system has no
    loader at `/lib64/ld-linux-x86-64.so.2` (only a stub, unless nix-ld is set up), and
    its X11, xkbcommon and GL libraries are not on any default `dlopen` path. So the
    portable binary would not start. The image carries the Nix-native `mr-gui`
    (`sitting` feature), wrapped with its runtime library path, inside the image
    closure. This is the one exception to G-8's "never shipped".
  - It is covered by G-13 and by the plan's two-builder image hash (S1, S7). A0d's
    checks run on its invocation.
  - **What G-10a's offline source archive covers of S7** (UI brainstorm thread ask,
    owner sync) [R22-I3]. It covers **the `mr-gui` Sitting OS image derivation, and
    only when S7 builds it from the release tag that the archive records**. Then the
    image is a Linux release derivation from the same flake: it is listed in that
    archive's `release-drvs.txt`, its `.drv` closure is in the export set, and the
    offline rebuild (G-10a steps 2 and 3) rebuilds it and matches its line in
    `SHA256SUMS`. S7 has its own two-builder step and a re-sign loop (R4 publishes
    the last S7 release R2 passed), so this does not hold by itself. **Ruled (UI
    brainstorm 09:50Z, §10 P-23 option (b)):** each S7 release gets its own G-10a
    archive from the named release builder, and S7's Done-when names it. R1 need not
    come before S7; the two stay parallel inputs to R2.
    **Ruled (09:55Z):** S7's archive carries its own `ATTESTATION-1`, as G-10a's
    does, and holds the Sitting image's full source closure: the nixpkgs pin and
    derivation sources, `mr-gui` and the Sitting crates at the signed commit, their
    vendored Rust dependencies, and the static Nix. It does not hold the F9b
    firmware, which the fork archives. Each re-sign of S7 gets its own archive.
  - **What the archive does not cover** [R22-I3]. S7's release file (plan S3, S7)
    also packs the F9b firmware image, a signed trailer and manifest, and H0's
    reference data. None of these is built by this flake:
    - the F9b UF2 is built in `bg002h/seedhammer` from the fork's own flake, with
      TinyGo 0.41.1, and ships signed. Its sources and toolchain are in no G-10a
      export, so the offline rebuild does not reach the firmware that engraves;
    - the signed trailer and manifest carry signatures, and H0's reference data is
      measured on hardware; none is rebuilt from source.

    **Ruled (09:50Z, §10 P-23):** the fork's release (F9b) gets its own offline
    source archive in `bg002h/seedhammer`, tracked in the fork's F-703.
  - **Nothing in the covered image is unexportable**, by rule and by check:
    - it is built for Linux only, so its `.drv` closure holds no Apple SDK source,
      and G-10a's Apple SDK rule and content scan run on the export as for every
      release;
    - **licences** [R22-M4]: the flake does not set `allowUnfree`. It sets
      `allowUnfreePredicate` to admit only the package names on a fixed list in the
      flake, and only when **every** licence in that package's `meta.license` is
      redistributable. A list licence is read element by element (`lib.toList` with
      `all`); a compound expression (`AND`, `OR`, `WITH`, where the pinned nixpkgs
      has them) is read through every licence it names, and all must be
      redistributable [R23-M1]. nixpkgs' own `check-meta` then refuses, at
      evaluation, any other unfree package in the release closure. Adding a name is
      a spec change.
    - **No `meta.license`**: `check-meta` treats such a package as free. So an
      evaluation-time walk of the release closure's package `meta` fails on any
      package with no `meta.license`, unless it is on the same named list with a
      stated reason. Fetchers and raw `derivation`s, which carry no `meta`, are
      sources and are covered by the export as sources [R23-M1]. (The export
      itself holds `.drv` files and sources with no licence metadata, so it is not
      the place to check.)
    - the image holds no secret: secrets enter only at a sitting, on the sitting
      drive.

    This is a rule for S1 and S7 to meet. No image exists yet, so it is not yet
    checked on a real one.
  - It uses the software-renderer fallback (G-4) for machines without GL. Neither the
    launcher nor the UI child may write outside S2's allowed paths [R3-I4]. The
    launcher disables the Mesa shader cache for the child (G-4). The image ships
    prebuilt fontconfig caches in its closure, and the user's cache directory
    (`XDG_CACHE_HOME`) is on tmpfs. G-4's no-write test runs on this configuration,
    so the gap shows before plan S2 rather than at it. A tmpfs write still fails it
    [R4-M4].
  - A crash or start failure in the kiosk is shown by G-4's message-only child,
    which needs only the libraries the image already carries; no helper is needed in
    the image [R4-I1].
  - Its accessibility relies on AccessKit's AT-SPI bridge (UI spec §5.5: the image
    carries a screen reader). In the Xorg kiosk that needs `at-spi2-core`'s bus
    launched in the session, with toolkit accessibility on. That is an S1
    configuration item (§10 P-10), so S1's accessibility re-check after G tests the
    real path.
  - picotool's udev rule exists only in this image (plan S1), never in the online
    packages (G-16).
  - The image is not an "embedded system" under the royalty-free licence (Brian
    2026-10-05 11:07Z, O-5).

## 6. Packaging and signing (feeds plan R1)

- **What an alpha for test coins may leave out** (packaging spec, WP-D17). Until the first
  version whose number has no `-alpha.`, a release needs of plan R1 and of G-13a, G-16 and
  G-17 only this: the same bytes from GitHub's machine and from Brian's computer; one
  signature by Brian over `SHA256SUMS`; the window tests of the packaging spec's section 7;
  no udev rule and no NSIS installer. The third machine (G-13a's ruling), `ATTESTATION-1`, the source
  archive, the refreshed tip anchor, the rest of G-17, the rule and the installer are owed
  before the first other version.

- **G-16 Packaging inside the flake.** The tarball and the AppImage are approved (Brian 2026-10-05 11:00Z;
  O-6), and so is the .deb (11:07Z) [C2-M7].
  - **Tarball:** `LC_ALL=C tar --sort=name --mtime=@$SOURCE_DATE_EPOCH --owner=0
    --group=0 --numeric-owner` with a pinned GNU tar, then `gzip -n`. If the POSIX
    format is used, add `--pax-option=exthdr.name=%d/PaxHeaders/%f,delete=atime,delete=ctime`.
  - **AppImage:** a type2 runtime pinned by hash from a dated release (never
    `continuous`), or built from source in the flake. squashfs with a fixed mtime and
    file order. FUSE is still needed at run time; `--appimage-extract-and-run` is the
    documented fallback.
  - **.deb:** built with `SOURCE_DATE_EPOCH`. Its `Depends:` comes from G-8's
    mechanical list.
  - **The .deb's udev rules cover signers only** [C2-I9]: Coldcard's HID ids (v1 is
    Coldcard only, G-6a). They never match
    USB vendor `2e8a` (the RP2350 and RP2040 BOOTSEL ids). UI §4.4 says the SeedHammer
    never connects to the online computer, and plan A8 needs only enumeration, not
    device access. A CI test greps the packaged rules for `2e8a` and fails on a match.
    picotool's rule is only in the Sitting image (G-15).
  - The package manager installs the rules. The app never requests elevation (no
    pkexec or sudo); where a step needs root, it shows the exact command for the user
    to run.
  - **Windows:** a zip and an NSIS installer. No MSI. The pinned nixpkgs NSIS must
    carry the `SOURCE_DATE_EPOCH` fix (bitcoin#20937); the plan checks this in R1.
    Files packed by `File` come from normalised inputs.
  - **macOS:** a deterministic zip of `Refugium.app`, not a `hdiutil` dmg.
  - Every packaging step is inside G-13.
- **G-17 Real-window test** (plan R1 before release) [F-I7, F-I10, C2-M8, F2-M10,
  R4-M5, R6-M5, R10-M3, R11-M1, R12-M4]:
  - **Linux:** the portable binary and the AppImage open a real window, render in
    GL and in software, and are captured from the compositor at scale factors 1.0,
    1.5 and 2.0, on X11 and Wayland. Distros: the oldest supported glibc (Debian 10
    or RHEL 8 class; the first Ubuntu LTS at 2.28 or above is 20.04), a current
    Ubuntu LTS, Fedora and Arch.
  - **Windows:** the stated minimum (O-7; proposed Windows 10 22H2) and a current
    Windows 11, in VMs, plus a real machine before v1.0.1.
  - **macOS:** the oldest macOS actually supported (O-1, O-7), plus a current one. The
    test machine must run exactly the minimum. The 2017 Mac can be reinstalled down to
    11, but cannot run 14 or later, so a minimum of 14 or above needs another Mac. The
    x86_64 slice is tested here because it is only Tier 2 upstream (G-9).
  - **arm64 start on Apple Silicon** (O-2), as proposed in §1.
  - **No-write test on each platform** [R4-M5]: G-4's no-write test runs on the
    Windows and macOS machines above. What it finds is the measured residual list
    that P-16 cites.
  - **Real helpers** [R6-M5, R7-N4, R8-N3, R9-M1]: G-4's tests use fake helpers. On one
    Linux distro here, with the real `zenity`, `kdialog`, `xmessage` and `notify-send`
    installed, the missing-library path runs once per helper under the no-write test.
    Set-up:
    - the helpers share `/usr/bin`, so each run uses a `PATH` made of per-helper
      directories that hold only the chosen helper's wrapper (below);
    - the missing library is hidden from the launcher's check only, not from the
      helper: GTK's `zenity` links libXcursor, and Qt's `kdialog` needs
      libxkbcommon-x11. A library path cannot hide an installed library: ld.so
      still searches the system directories, even with `--inhibit-cache` [R9-M1].
      So the real library is first copied to a private directory. The launcher then
      runs in a mount namespace in which the soname's file is bind-mounted over by an
      empty file. Each per-helper `PATH` entry is a wrapper script that sets
      `LD_LIBRARY_PATH` to the private copy, for that helper only, and runs the real
      helper;
    - **privileges** [R10-M3]: `unshare -m` fails for an ordinary user. A user
      namespace (`unshare -m -r`) is no way round it on Ubuntu 23.10 and later, whose
      default `kernel.apparmor_restrict_unprivileged_userns=1` leaves it without
      capabilities, so the bind mount fails. So the run is set up as root (or in a
      CI container with the privileges to mount): root creates the namespace and the
      bind mount, then drops to the test user (`setpriv --reuid … --regid …
      --init-groups`) before starting the launcher. The mount namespace survives
      the change of user. `setpriv` keeps root's environment, so it runs the launcher
      through `env -i` with the test user's environment set explicitly [R11-M1,
      R12-M4]: `PATH` (the chosen helper's per-helper directory only), `HOME`,
      `USER`, `LANG` and `LC_ALL` as used in the session, `XDG_RUNTIME_DIR`,
      `XDG_CONFIG_HOME` and `XDG_CACHE_HOME` (if set), `DBUS_SESSION_BUS_ADDRESS`,
      `DISPLAY` or `WAYLAND_DISPLAY`, and `XAUTHORITY`. Without `PATH`, the launcher
      would fall back to `/bin:/usr/bin` and could run an unwrapped helper with no
      error. `env` and the launcher are run by absolute path. The run asserts that
      `$HOME` is the test user's home before the launcher starts, and asserts which
      helper ran: the wrapper writes a marker to a pipe the test holds, outside the
      no-write scope. Otherwise the helpers' writes would fail silently under
      `/root`, and P-16's measured list would be short with no error. The launcher,
      the helpers and the no-write test then run as that user, with the user's
      session bus and display;
    - the empty file makes `dlopen` fail with "file too short", not "not found".
      That works because G-4's check is a `dlopen` that treats any failure as a
      missing library (G-4 step 1);
    - a notification daemon runs for the `notify-send` case.

    What the real helpers write is added to P-16's list.
- **Signing (plan R1, Brian's typed go-ahead)** [F-I2, F-I3, F-I12]:
  - Detached signatures, as Bitcoin Core does. **Two attestations per release:** one
    `SHA256SUMS` over the unsigned build, and one after every builder has
    re-attached the signatures. Both are signed by at least two builders (G-13a).
    The first attestation's `SHA256SUMS` covers the release binaries only, and every
    builder's must match whole. It is attested together with G-10a's
    `ARCHIVE-SHA256SUMS`, which the release builder writes and which lists the
    sha256 of every file of the offline archive (the bundle, the export stream,
    `bin/nix`, `archive-paths.json` and `release-drvs.txt`). Each signer makes one
    detached signature over G-10a's manifest `ATTESTATION-1`, which names the release
    tag and both files' sha256. Each signer checks the archive first, as G-10a sets
    out [R7-M3, R8-I1, R9-I1, R10-I1, R11-I1, R12-M3].
  - **Private until the FOSS release** [C2-M7, C-M11]. The signatures repository and
    the attestations stay private until the source is published. Builders become
    independent in the public sense only once the source is public.
  - **Windows order:**
    1. Sign `mr-gui.exe` with Authenticode via `osslsigncode`. Extract the
       signature, keep it in the signatures repo, and have every builder re-attach
       it.
    2. Build the zip and the NSIS installer from the signed exe. The NSIS
       uninstaller is signed in its own round, which takes two `makensis` passes
       [F2-M11]. NSIS's `!uninstfinalize` runs a command after the uninstaller exe is
       generated, during the `makensis` run. In the first pass, the hook copies the
       unsigned uninstaller out for the signer. In the second pass, on the builders,
       the hook runs `osslsigncode attach-signature -sigin …`. The uninstaller's
       detached signature is kept in the signatures repo.
    3. Sign the installer the same way.
  - **Certificates:** code-signing certificates issued from 1 March 2026 last at most
    460 days, so renewals are planned. Timestamped signatures stay valid. osslsigncode
    reaches a hardware key through PKCS#11.
  - **macOS:** use **signapple**, the only tool we found that extracts and re-applies
    detached signatures [F2-N1].
    - Use the hardened runtime and notarize.
    - **Staple the ticket into `Refugium.app`** before zipping, since Apple can't
      staple a zip. The detached-signature set carries the stapled ticket, so an app
      opened offline years later still passes Gatekeeper.
  - Certificates and keys are plan §9 item 4.

## 7. Tests specific to the framework (feeds plan lane U's Done-when)

- **G-18 Screenshot harness:**
  - The spike's headless `--screenshot DIR SCALE` mode becomes the test harness.
    It uses a software-renderer platform, so no display is needed.
  - **Every screen** renders at fixed sizes, including a narrow window where the
    sidebar and the wizard's step rail stack above the content (UI §6), and at scales
    1.0, 1.5 and 2.0. Each is compared with committed golden images [C2-M5].
  - The goldens are a **Linux reference** [C2-M12]. The spike's PNGs from Linux and
    from the `.exe` under wine were byte-identical, but the software renderer calls
    platform `libm`, so macOS and aarch64 may differ.
  - Goldens are rendered under an empty `FONTCONFIG_FILE`, and the run fails if any
    fallback face is used (G-2).
  - Goldens catch visual drift only. Correctness of numbers stays with lane A's
    tests.
- **G-19 Behaviour tests:** Slint's testing backend (`i-slint-backend-testing`), where
  it covers the interaction, otherwise the headless platform driven from Rust
  [C2-M12].
  - It is an internal crate outside semver, so it is a dev-dependency pinned to
    `=1.18.1`.
  - It measures text with a fixed font size, so it is not used for layout
    assertions. The 44 px target check (§3) reads element geometry from the real
    layout of the headless platform.
- **G-20 Accessibility-tree dump** [F2-M5, C2-M12]. Two layers, per screen, used by
  lane U's checks and by §3's secret tests:
  1. A testing-backend walk over every element's `accessible_label`,
     `accessible_value` and `accessible_description`. This sees the Slint-level
     properties, including `TextInput`'s raw value.
  2. A real-window dump of what the bridge exports: Xvfb with an AT-SPI bus, read
     with pyatspi; UI Automation on Windows. Only this layer shows the AccessKit tree,
     which exists only once an assistive-technology client activates it.

  The secret tests run on both layers.

## 8. Open items

| Id | Item | Owner |
|---|---|---|
| O-1 | macOS. **Decided (Brian 2026-10-05 11:00Z): cross-build on Linux (G-14).** So the "On a Mac" consequences below do not apply: no archived Darwin Nix, and the static Linux Nix covers the macOS outputs (G-10a). Each builder downloads its own Xcode SDK with its own Apple ID, on non-Apple hardware, which Brian accepts under the Xcode licence. **CI host decided (Brian 2026-10-05 11:07Z):** the permanent macOS half of G-13 runs on the self-hosted runner on 13764k, which holds Brian's own SDK download (G-14). **Still open (this thread):** which Xcode SDK, and which deployment target. The SDK version does not set the minimum: Bitcoin Core builds with the 26.1.1 SDK and targets 14, and Liana builds with 12.2 and targets 11. Plan A0 covers Linux and Windows only, since macOS is tier 2 (§1) [C2-I2, F2-I6]. **Hardware and accounts each option implies** [R3-M11]: under "On a Mac", an archived dynamic Darwin Nix for G-10a's macOS rebuild, which then depends on a macOS that runs it [R8-M4]; because the Darwin stdenv pulls nixpkgs' `apple-sdk`, a Darwin half of the archive that holds only `.drv` files and sources, so rebuilding it needs Apple's downloads and a rebuild of the Darwin stdenv chain (G-10a "The Apple SDK rule") [R14-I2]; that the release `.app`, its zip and that Darwin Nix tarball are the Apple SDK rule's allow-list and may ship after the content scan, which the addendum argues is ordinary binary distribution but which is not legal advice and is Brian's to confirm [R15-I1]; and a macOS CI runner for the permanent G-13 half (it is not a builder, G-13a), and a Mac for each builder; under either option, an Apple ID for each builder. | This thread (SDK and target) |
| O-2 | An Apple Silicon Mac for arm64 checks. **Decided (Brian 2026-10-05 11:00Z):** one is available occasionally for testing. The arm64 start stays in G-17, not gate G. **Closed.** | Closed |
| O-3 | mingw CRT: `msvcrt.dll` (now) or UCRT | this thread, before R1 |
| O-4 | A from-source toolchain rebuild by one builder before v1.0.1 (G-10 trust note). Folded into plan R1's Done-when (§10 P-7, PR 2) | plan R1 |
| O-5 | Slint licence. **Decided (Brian 2026-10-05 11:00Z): royalty-free 2.0**, attribution by the "Made with Slint" badge on the download page (§1). **Decided (11:07Z):** the Sitting image is not an "embedded system" under that licence [F2-M9, F2-N2] | Closed |
| O-6 | D3 packaging (§1). **Decided (Brian 2026-10-05 11:00Z):** tarball and AppImage approved. **Decided (11:07Z):** ship the .deb with signer udev rules | Closed |
| O-7 | OS minimums, a decade-long promise: glibc 2.28, the Windows build (proposed Windows 10 22H2, its final version; capture exclusion needs 2004 or later; Windows 10 Home and Pro reached end of support on 14 October 2025, and consumer ESU ends on 13 October 2026, so this minimum outlives the vendor's support [R4-M7]) and the macOS deployment target (with O-1) [C2-M8] | Brian |
| O-8 | Architectures: x86_64 only on Linux and Windows, universal2 on macOS (no Linux aarch64, no Windows on Arm) [C2-M15]. UI D1 and the plan's A0 and R1 carry it as the proposed default, pending this item (P-18) | Brian (UI D1) |
| O-9 | **Closed (decided).** Is Jade in v1? No: v1 is Coldcard only, and Jade is absent from v1, with no off-by-default feature (Coldcard only and Jade deferred: Brian, decision card 2026-10-05 03:41Z; no off-by-default feature: UI brainstorm ruling 2026-10-05 06:36Z). UI §4.3, §14 item 3 and plan §9 item 3 already said so, so no owner text changed. G-6a and G-16 follow it [C2-I8, R21-M6, R21-N5] | Brian (decided) |
| O-10 | Who the second builder is, under G-13a's independence rules [C2-I3] (for the wallet's packages answered 2026-12-27, see G-13a's ruling); and who the named release builder is, who makes G-10a's archive [R10-I1]. Until this is decided, plan A0 cannot meet P-6's two-builder Done-when. Interim (UI brainstorm ruling 2026-10-05 09:20Z, item 1, on P-6): A0, S1's pre-release builds (the H0 offline computer and the rehearsals) and F9a's pre-release fork builds (09:30Z, item 3) pass on G-13 alone, and add the independent rebuild once O-10 is decided; only S7's signed image, R1 and the release-signed fork image (F9b) need the second builder (G-13a) [R3-M10, R21-M2, R22-M1] | Brian |
| O-11 | Secret scope and residuals. **Decided:** the profile passphrase and the RPC password use the secret widget (P-12, adopted); a secret field is exposed without its value, labelled for example "Passphrase, hidden", its length only after the opt-in (P-14, adopted; 09:20Z item 4); a secret display likewise, labelled for example "Word 3, hidden", its word count and words only after the opt-in (UI §10.1, R41-M1; 09:30Z item 2) [R22-I2]; the stated residuals of §3's secret field and secret display are accepted, and words are not rasterised (P-13, adopted; Brian's card 10:35Z) [C2-C1, C2-I7, F2-I3, F2-M6]. **Closed.** | Closed (Brian 10:35Z) |
| O-12 | Is v1.0.1 the FOSS release? It decides when G-10a's archive, the signatures and the attestations become public (§6). UI brainstorm ruling 2026-10-05 09:20Z, item 2, on P-8: R4 publishes the archive with the first public release, and every builder mirrors it [R3-M9] | Brian |
| O-13 | macOS is tier 2 (decided, Brian 2026-10-05 13:51Z). **Decided (Brian 2026-10-05 13:52Z):** v1.0 ships on Linux and Windows without waiting for macOS; macOS joins the first release after G-14 and G-17 pass (§1 "Platform tiers") | Closed |

## 9. Fold table

### R0-1 (drafts 2 and 3; rows corrected in draft 4 [C2-M1])

| Finding | Where it went |
|---|---|
| R0-1-completeness C1–C3, C6 (wrong repo and name, seed model, SeedHammer, Sitting) | Draft 2 narrowed to gate G under the UI spec and plan; G-15 covers the Sitting build. C3's CI gate (no payload-writing code in the online graph) is asked of plan A0d (§10 P-9), was pending; folded on PR 2 (see owner sync) |
| R0-1-completeness C4, C5, I2, I3, I5, I10, I12, I15 (threat model, node, signing checks, wallet file, networks, release keys, other I/O) | Owned by the UI spec (§4.2, §4.3, §10) and plan (A, R); not restated here |
| R0-1-completeness I1 (Jade deferred) | G-6a and O-9: the 02:45 ruling is not in the owning documents, so it is raised, not handed over [C2-I8] |
| R0-1-completeness I4 (a decade later) | G-9 and O-7 (OS minimums); G-10a (offline rebuild) |
| R0-1-completeness I6 (memory hygiene) | §3 secret rows, with stated residuals (O-11) |
| R0-1-completeness I7 (capture, accessibility tree) | §3 capture and accessibility rows |
| R0-1-completeness I8 (logging, crashes) | G-5a; P-16 for the UI owner |
| R0-1-completeness I9 (fonts, seed languages) | G-3 (non-English wordlists out of v1 Create) |
| R0-1-completeness I11 (trust roots, builder independence) | G-10 trust note, O-4, G-13a, O-10 |
| R0-1-completeness I13 (Linux portability) | G-8, G-17 |
| R0-1-completeness I14 (Flatpak, Snap) | §1 D3 note |
| R0-1-completeness I16 (testable requirements) | G-18 to G-20 |
| R0-1-completeness I17 (Xcode licence, CI Mac) | G-14, O-1 |
| R0-1-completeness M2 (`SOURCE_DATE_EPOCH`) | G-11 |
| R0-1-completeness M3 (no GUI elevation) | G-16 |
| R0-1-completeness M6 (msvcrt) | O-3. The SmartScreen note is deferred to plan R1 |
| R0-1-completeness M7 (stapling) | §6 Signing |
| R0-1-completeness M8 (proxy anecdote) | G-10 footnote |
| R0-1-completeness M11 (private until FOSS) | §6 Signing |
| R0-1-completeness M12 (precedence) | Header precedence note |
| R0-1-completeness M1, M4, M5, M9, M10 | M1 moot (stable ids, header). M4 and M5 belong to UI §4.2. M9: the exact feature list is kept on purpose (G-1). M10 (traceability table): deferred, not folded |
| R0-1-completeness REVIEW capture: mockup comparison | Asked of the plan (§10 P-11): Brian signs off U1's shell side by side with the mockup |
| R0-1-facts C1 (Jade PIN server) | G-6a; the decision stays with plan §9 item 3 and O-9 |
| R0-1-facts C2 (in-process fallback impossible) | G-4 launcher |
| R0-1-facts C3 (SDK ≠ minimum) | G-9, O-1 |
| R0-1-facts I1 (Xcode licence) | G-14 (with the CI closure check restored in draft 4), O-1 |
| R0-1-facts I2, I3, I12 (staple, signapple, signing order) | §6 Signing |
| R0-1-facts I4 (zig ad-hoc) | G-14 |
| R0-1-facts I5 (libudev) | G-8 (with the glibc 2.28 re-check added in draft 4) |
| R0-1-facts I6 (cargo-deny advisories) | Asked of plan A0 (§10 P-9), was pending; folded on PR 2 (see owner sync) |
| R0-1-facts I7, I10 | G-9, G-17 (Windows minimum added in draft 4) |
| R0-1-facts I8, I9 | §3 table |
| R0-1-facts I11 (Core discovery) | Asked of UI §4.2 and plan A1 (§10 P-15), was pending; folded on PR 2 (see owner sync) |
| R0-1-facts Minors 2, 3, 4, 5, 6, 7, 8, 9, 11, 13 | 2: G-17. 3: G-9. 4: §1 licence. 5: G-19. 6: G-18. 7: G-16 AppImage. 8: G-16 NSIS. 9: G-16 tarball. 11: §6 certificates. 13: G-9 |
| R0-1-facts Minors 1, 10, 12 | Moot after the narrowing |

### R0-2 (draft 4)

| Finding | Where it went |
|---|---|
| C2-C1 secret display not mapped | §3 "Secret screens" list and the secret-display row; accessibility row extended to every secret screen; residual stated (O-11, P-13) |
| C2-I1 decision recorded only here | §1 "Where the decision is recorded"; §10 P-1 to P-5, P-19 |
| C2-I2 gate G closure, O-1 blocks A0 | §1 "When gate G closes"; licence cited to plan gate G; O-1, O-2; G-14; §10 P-6 |
| C2-I3 one machine is not two builders | G-13 last bullet; G-13a; O-10; §10 P-7 |
| C2-I4 portable binary on NixOS | G-8, G-15 (Nix-native in the image) |
| C2-I5 persistent renderer flag | G-4: probe each start, nothing persisted, CLI flag or environment variable; UI control offered as §10 P-17 |
| C2-I6 G-1 lacks the window accessor feature | G-1 `unstable-winit-030` |
| C2-I7 which fields use the custom widget | §3 "Secret screens"; O-11; §10 P-12 |
| C2-I8 Jade conditional on the UI spec | G-6a (off by default, never in release, CI check); O-9; §10 P-13a |
| C2-I9 .deb udev rules | G-16 (signers only, never `2e8a`, CI grep); G-15 |
| C2-I10 logging and panic visibility | G-5a; §10 P-16 |
| C2-I11 hand-overs no owner holds | O-4 → P-7; G-17 → P-7; R0-1-facts I6 → P-9; R0-1-facts I11 → P-15; C3's gate → P-9. Fold rows now say "asked of …, pending" |
| C2-I12 decade-later rebuild | G-10a; §10 P-8 |
| C2-M1 fold table garbled | §9 R0-1 table rewritten, one row per finding, with live Minors placed |
| C2-M2 G-11 → G-13 | G-1 |
| C2-M3 G-2 overclaims | G-2 |
| C2-M4 capture row incomplete | §3 capture row (macOS caveat, Windows 2004); G-9; O-7 |
| C2-M5 contrast, targets, narrow layout, per screen | §3 §5.5 row; G-18; G-19 |
| C2-M6 stripping vs A0d marker | G-11 |
| C2-M7 pending choices written as decided | G-16 (plan default), G-4, §6 Signing (private until FOSS) |
| C2-M8 platform facts and OS floor | G-9, G-17, O-7 |
| C2-M9 AboutSlint | §1 licence (option b); O-5 |
| C2-M10 AT-SPI bus in the kiosk | G-15; §10 P-10 |
| C2-M11 `SOURCE_DATE_EPOCH` | G-11 |
| C2-M12 test harness | G-18, G-19, G-20 |
| C2-M13 memory scan and A5's arena | §3 secret-field row |
| C2-M14 toolchain number | G-10; §10 P-6 |
| C2-M15 architecture scope | §1, G-8, O-8; §10 P-18 |
| C2-N1 thread name | Header |
| C2-N2 G-6a and G-7 placement | G-6a moved to §2 with its id kept; G-7 marked as a note |
| C2-N3 §1 citations | §1 (O-5, O-6, "UI spec D3") |
| C2-N4 proxy anecdote | G-10 footnote |
| F2-I1 winit accessor feature; `set_content_protected` | G-1; §3 capture row |
| F2-I2 capture test oracle | §3 capture row |
| F2-I3 accessibility mechanism | §3 accessibility row; O-11; §10 P-14 |
| F2-I4 runtime libraries | G-8; G-4 (X11 or Wayland set) |
| F2-I5 macOS path-dependence | G-14 (`-Wl,-S`, fixed name, per-slice match) |
| F2-I6 SDK licence vs CI | G-14; O-1 |
| F2-M1 system fonts | G-2, G-18 |
| F2-M2 Plex Mono static | G-3 |
| F2-M3 x86_64-apple-darwin Tier 2 | G-9 |
| F2-M4 TextInput rationale | §3 accessibility row |
| F2-M5 tree dump layers | G-20 |
| F2-M6 "only copy" | §3 secret-field row ("only persistent copy", residual) |
| F2-M7 launcher details | G-4 (`MessageBoxW`; first-frame probe) |
| F2-M8 Flatpak USB portal inferred | §1 D3 note |
| F2-M9 embedded-system exclusion | §1 licence; O-5; G-15 |
| F2-M10 libudev and Windows 10 test | G-8; G-17 |
| F2-M11 NSIS `!uninstfinalize` | §6 Signing |
| F2-N1 "only tool" | §6 Signing |
| F2-N2 third licence | §1; O-5 |
| F2-N3 exact licence quote | G-14 |
| F2-N4 `SLINT_BACKEND` inherited | G-4 (launcher argument to `BackendSelector`) |

### R0-3 (draft 5)

| Finding | Where it went |
|---|---|
| R3-I1 "Load a seed from its plate" missing | §3 "Secret screens": closed by UI §4.6.2's rule, with that screen named |
| R3-I2 Linux error window needs the missing libraries | G-4: a helper chain for the missing-library case (corrected in draft 6: the helpers may need the same libraries, R4-M2), stderr, `--check-libs`, per-package avoidance, stated residual, visible-outcome test |
| R3-I3 crash message claims false facts | G-5a: no state claims; next-start guidance; the wording moved to §10 P-16 |
| R3-I4 caches written by the UI child | G-4 (Mesa and NVIDIA cache variables; no-write test covers the child); G-15 (prebuilt fontconfig caches, tmpfs cache dir); §10 P-10, P-16 |
| R3-I5 offline archive and vacuous CI check | G-10a: full build-time closure; `nix flake archive` ruled insufficient; size stated; empty store, substituters off |
| R3-M1 capture order, `None`, unreported failure | §3 capture row: protect before filling the model; fail closed on `None`; one read-only `GetWindowDisplayAffinity` call |
| R3-M2 launcher state machine | G-4: kill on timeout, no third try, first-frame signal per renderer; G-5a start-failure message |
| R3-M3 macOS two-process launcher | G-4; G-14 real-Mac start check |
| R3-M4 every X11 library fatal | G-8 |
| R3-M5 clippy deny vs generated code | G-5a (hand-written modules only); §10 P-20 |
| R3-M6 tree-walk oracle false positives | §3 accessibility row test |
| R3-M7 memory scan vs non-dumpable | §3 secret-field row test |
| R3-M8 Windows 10 dates | G-9 |
| R3-M9 archive vs private-until-FOSS | G-10a; O-12 |
| R3-M10 P-6 depends on O-10 | O-10 interim; §10 P-6 |
| R3-M11 hardware and accounts for Brian | O-1 |
| R3-N1 G-14 heading | G-14 |
| R3-N2 fold rows missing P-19, P-18 | §9 R0-2 rows C2-I1 and C2-M15 |
| R3-N3 "uses (b)" while open | §1 licence |
| R3-N4 backend selection for both children | G-4; §3 capture row |

### R0-4 (draft 6)

| Finding | Where it went |
|---|---|
| R4-I1 Linux crash window removed by the R0-3 fold | G-4 "How the launcher shows a message": a message-only child (software renderer, no secret) when the window-system libraries are present, the Sitting kiosk included; helpers only when they are missing; G-5a; G-15; test on the Sitting configuration |
| R4-I2 export includes the release outputs | G-10a: the export excludes the release outputs and Refugium's own derivation outputs, with a CI check; the job asserts each release derivation was built (draft 7 replaced the `--rebuild` guard and the build-log oracle, R5-I2) |
| R4-M1 first-frame signal before present | G-4: femtovg signals from a timer started inside the first `AfterRendering`; software after the first size change; residual stated |
| R4-M2 helper library claims | G-4: helpers need X11 (and Qt needs xkbcommon-x11); modal helpers first; any may fail; failing-helper test |
| R4-M3 macOS crash message mechanism | G-4: `osascript` alert from the parent, checked in G-14's real-Mac start |
| R4-M4 tmpfs vs S2's allowlist | G-4, G-15 (tmpfs is a second line of defence; the test still fails); P-16 |
| R4-M5 residual list unmeasured on Windows and macOS | G-4 (macOS saved state, `restorable`); G-17 no-write test per platform; P-16 "as measured" |
| R4-M6 next-start guidance as decided | G-5a marked as a proposal; §10 P-16 note; new P-21 (pending-broadcast record) |
| R4-M7 Windows 10 lifecycle | G-9; O-7 |
| R4-M8 runtime affinity check before 2004 | §3 capture row (`WDA_MONITOR` means black in captures) |
| R4-N1 P-5 "draft 4" | P-5 "the adopted draft" |
| R4-N2 failed library check ends the start | G-4 step 1 |

### R0-5 (draft 7)

| Finding | Where it went |
|---|---|
| R5-I1 start-failure message drawn by the renderer that just failed | G-4: the message-only child has its own first-frame signal and timeout, then the helper chain, then stderr; new test with the software stack broken for every child; residual restated (two silent cases, the Sitting kiosk included) |
| R5-I2 `--rebuild`/`--check` cannot run in an empty store | G-10a: `--dry-run` "will be built" list asserted first, then a plain build, then an optional `--rebuild`; build logs no longer the oracle |
| R5-M1 first-frame guarantee overstated | G-4: weaker guarantee stated per platform (pre-mapped femtovg frame on X11, Windows and macOS; Wayland, corrected in draft 8 by R6-M2); software signal tied to the first winit `Resized`; residual stated; test injects an `Err` present; P-16 names `--software-render` |
| R5-M2 archive misses source tarballs | G-10a: every fixed-output derivation realised before export, with a CI check; "built from Refugium's own source" defined (replaced in draft 8 by `refugiumSources`, R6-I2) |
| R5-M3 `restorable` needs objc2 | G-4: one direct `objc2` call, main thread, read back with `isRestorable`; §3 capture row updated |
| R5-N1 `osascript` quoting | G-4 (`on run argv`) |
| R5-N2 pre-2004 return value undocumented | §3 capture row: the test records the observed value |
| R5-N3 helpers not in the no-write test | G-4 no-write test; P-16 note |

### R0-6 (draft 8)

| Finding | Where it went |
|---|---|
| R6-I1 archive lacks the flake's input trees | G-10a: the `nix flake archive` paths are part 2 of the archive; every CI step starts from the archived git tree's flake reference; evaluated release `.drv` paths must equal the recorded ones |
| R6-I2 "contains `self`" matches nothing | G-10a: the flake exposes `refugiumSources`; Refugium-built means a `.drv` closure with one of them as an input source; CI self-check (non-empty, covers every release derivation); dry-run assertion widened to every Refugium-built `.drv` |
| R6-M1 swallowed first present in the software and message children | G-4: residual covers every renderer; the message-only child's non-zero exit at any time means failure and falls through to helpers |
| R6-M2 Wayland residual overstated | G-4: Wayland's first `Resized` and redraw share an iteration, so the timer fires after the first draw; residual corrected |
| R6-M3 `--software-render` hint on a start failure | G-4 (femtovg crash only); P-16 (start failure points to `--diagnostic`) |
| R6-M4 injected `Err` mechanism | G-4 tests: wrapper `libEGL.so.1` first on the library path, Xvfb with llvmpipe |
| R6-M5 real helpers never measured | G-17 "Real helpers" run under the no-write test |
| R6-N1 three `objc2` messages; version pin | G-4; §3 capture row |
| R6-N2 `--` in osascript | G-4 (dropped); G-14 check asserts the alert text |
| R6-N3 dry-run oracle on stderr | G-10a step 2 (parse stderr; `nix path-info` cross-check) |

G-10a was also restructured in draft 8 into a goal, the definition, three archive
parts, the fetch rule and four CI steps. **Correction (R7-I1):** that restructuring
did drop one thing. Draft 7 listed the `.drv` files in the archive, and draft 8 did
not. Draft 9 restores them, with a fallback rebuild from them (G-10a step 5).

### R0-7 (draft 9)

| Finding | Where it went |
|---|---|
| R7-I1 no Nix in the archive; `.drv` files dropped | G-10a: archive part 4, a static Nix (`pkgsStatic.nix`), version in the release notes, used by every CI step; part 3 lists the `.drv` files again; step 5 rebuilds from them with no evaluation; the R0-6 fold-table claim corrected |
| R7-M1 injected `Err` never reaches EGL | G-4 tests: Xvfb `-extension GLX`; the wrapper reaches the real libEGL by absolute path; optional GLX X-error case |
| R7-M2 content bypassing `refugiumSources` | G-10a perturbation check |
| R7-M3 git tree vs bundle; where the recorded paths live | G-10a part 1 (`git bundle`); `release-drvs.txt` under the first attestation (G-10a, §6 Signing) |
| R7-N1 step 2 cross-check scope | G-10a step 2 |
| R7-N2 exit rule and signals | G-4 (any end other than status 0, `SIGABRT` included; repeat message harmless) |
| R7-N3 hint wording differs | G-4 and P-16: "within a few seconds of the first frame", on Linux and Windows (G-4 aligned fully in draft 10, R8-N4) |
| R7-N4 real-helper set-up | G-17 "Real helpers" |

### R0-8 (draft 10)

| Finding | Where it went |
|---|---|
| R8-I1 archived Nix unreachable and unattested | G-10a part 4: `bin/nix` as a plain static file, which does the import; its closure added to the export explicitly; its sha256 and its `.drv` and output paths in `release-drvs.txt` under the first attestation, checked before it runs; builders write the record with it (draft 12 moved `bin/nix`'s sha256 from `release-drvs.txt` to the attested sums, and draft 13 to `ARCHIVE-SHA256SUMS`, R10-I1, R11-I1) |
| R8-M1 `eglGetError` | G-4 "How the injected `Err` is produced" |
| R8-M2 perturbation copy and normalising readers | G-10a: committed temporary branch with the release commit's date; residual for normalising readers stated |
| R8-M3 fallback tested with the same Nix | G-10a step 5: the CI host's current Nix, version recorded |
| R8-M4 static Nix is Linux-only | G-10a macOS note; O-1 |
| R8-N1 garbled test list | G-4: tests as a list; the `Err` mechanism in its own bullet |
| R8-N2 bundle has no `HEAD` | G-10a: clone, then check out the tag |
| R8-N3 real-helper set-up | G-17: per-helper `PATH` directories; `ld.so --inhibit-cache --library-path` (replaced in draft 11, R9-M1) |
| R8-N4 hint wording | G-4 now matches P-16 |

### R0-9 (draft 11)

| Finding | Where it went |
|---|---|
| R9-I1 archive contents not bound by a signed record (redesigned in draft 12, R10-I1) | G-10a: `archive-paths.json` (every archived store path with its NAR hash, the bundle's sha256 and commit) under the first attestation; new CI step 0 compares every imported path, refuses unlisted ones, and runs in the fallback too; step 1 reworded; §6 Signing |
| R9-M1 `ld.so` cannot hide a system library | G-17: private copy, mount namespace with the soname bind-mounted over, per-helper wrapper scripts |
| R9-M2 `bin/nix` must reproduce | G-13 builds `pkgsStatic.nix` twice; G-13a compares the record files; G-10a: a mismatch blocks signing (draft 12 replaced this with two clean stores and one release builder, R10-I1, R10-M2) |
| R9-M3 Darwin Nix bootstrap | G-10a macOS note: a store-path tarball that unpacks without Nix, its sha256 recorded |
| R9-N1 flags and store | G-10a CI rebuild: `--extra-experimental-features 'nix-command flakes'` and an explicit `--store` |

**Overclaim pass over G-10a** (asked with R0-9). Corrected:
- the goal now names its preconditions (an x86_64 Linux machine that runs the
  archived Nix) and points to the stated limits;
- step 1 says what it shows (the repository evaluates to the recorded derivations);
  step 0 shows the archive holds them;
- the fallback's dependence on a stable export format is "a reason to expect it to
  work, not a guarantee";
- "Trust and size" says step 0 proves the archive is the signed one, not that the
  prebuilt toolchains are honest, and that O-4's from-source path has its sources
  offline but is not tested by CI;
- "nothing is lost" was dropped from the perturbation residual.

### R0-10 (draft 12)

| Finding | Where it went |
|---|---|
| R10-I1 builders cannot produce identical record files | G-10a redesigned: one named release builder makes the archive (O-10); the export set is defined from the `.drv` closure (every non-Refugium output realised), not from store state; the bundle comes from a fresh `--no-local` clone; the attestation's `SHA256SUMS` covers every archive file by hash; every other builder checks the archive (its own `bin/nix`, step 0, its own `.drv` paths and commit, an offline rebuild with the same `SHA256SUMS`) before signing; the Darwin tarball is a Nix derivation; G-13a and §6 Signing updated |
| R10-M1 record format undefined | G-10a: canonical sorted `{path, narHash}` list from the version-2 JSON form, other Nix output converted; store-dependent fields excluded; `release-drvs.txt` contents restated |
| R10-M2 `--rebuild` re-checks only the final link | G-13: every locally compiled non-Refugium derivation, `pkgsStatic.nix`'s chain included, built in two clean stores and compared |
| R10-M3 `unshare` privileges; empty-file check | G-17: root (or a privileged CI container) sets up the namespace, then `setpriv` to the test user; Ubuntu's userns restriction stated; G-4 step 1: the check is a `dlopen` and any failure counts as missing |
| R10-N1 step 0 details | G-10a: attestation signatures and archive-file hashes checked first; step 0 set equality (missing paths fail); step 1 compares the commit id |
| R10-N2 chroot store location | G-10a: not under a world-writable directory; root in a fresh VM |

### R0-11 (draft 13)

| Finding | Where it went |
|---|---|
| R11-I1 checks not bound to what is signed; signatures needed before they exist | G-10a: two signed files, `SHA256SUMS` (release binaries only, each builder's, matching whole) and `ARCHIVE-SHA256SUMS` (the release builder's, every archive file); a signature is valid only over both; checks before signing renumbered 1 to 5, with check 1 building `pkgsStatic.nix` in a separate clean store before anything from the archive runs and check 2 hashing the exact files checked against `ARCHIVE-SHA256SUMS`; the CI rebuild has a pre-signing mode (signature check skipped, file hashes still checked) and a post-release mode; §6 Signing updated. P-6 and P-7 needed no change: neither compares whole files |
| R11-M1 `setpriv` keeps root's environment | G-17: `env -i` with the test user's variables; `$HOME` asserted |
| R11-M2 locked input trees fell out | G-10a item 3: the export includes them, so `archive-paths.json`, step 0 and `ARCHIVE-SHA256SUMS` cover them |
| R11-M3 definition check dropped | G-10a item 3: the export's paths must equal the closure-defined set; run by the release builder and in check 3 |
| R11-N1 `--json --json-format 2` | G-10a |
| R11-N2 symlinks on the store path | G-10a |
| R11-N3 G-13's "one Nix store" | G-13 |
| R11-N4 R8-I1 fold row | Annotated |

### R0-12 (draft 14)

| Finding | Where it went |
|---|---|
| R12-I1 static Nix does not build at the pin | G-10a "The static-Nix precondition": recorded failure at the spike's pin; precondition for choosing the pin, checked in plan A0's first CI run (§10 P-22); remedies in order (move the pin; another `nixVersions.*`; an upstream patch via `fetchpatch`); no repo-local patch; check 1 failure handled by fixing reproducibility or switching remedy, nothing signed meanwhile; G-13 wording corrected |
| R12-M1 Xcode SDK as an input source | G-10a "The Xcode SDK in the closure" (now "Apple SDK content", draft 16; "The Apple SDK rule", draft 18) (`requireFile` only; outputs whose closure contains it excluded, redefined over the `.drv` closure in draft 15, R13-I1; what an importer supplies); item 3; G-14 |
| R12-M2 check 1 vacuous through substitution | G-10a check 1: cache.nixos.org only or no cache, never a writable project cache; dry-run confirmation; same for check 5 and G-13a |
| R12-M3 joint signature; three "`SHA256SUMS`" | G-10a: one detached signature per signer over `ATTESTATION-1` (tag plus both files' sha256); "the first attestation's `SHA256SUMS`" throughout G-10a; §6 Signing |
| R12-M4 `env -i` drops `PATH` | G-17: per-helper `PATH`, locale, absolute paths, marker asserting which helper ran |
| R12-N1 check 5's fresh store | G-10a check 5 continues in check 3's store |
| R12-N2 definition check needs evaluation | G-10a check 3 runs step 1 first |
| R12-N3 `self` in `nix flake archive` | G-10a item 3: excluded |
| R12-N4 long lines | Wrapped |

### R0-13 (draft 15)

| Finding | Where it went |
|---|---|
| R13-I1 run-time closure would ship SDK content | G-10a item 3 and "The Xcode SDK in the closure": exclusion over the `.drv` closure of the `requireFile` `.drv`; why the export still imports; CI asserts no excluded output is exported, plus a labelled heuristic scan for SDK content |
| R13-M1 `self` as an input source | G-10a item 3: `self` interpolation forbidden, with a CI lint and a definition-check assertion |
| R13-M2 when the SDK is added | G-10a: after step 0, before step 2, only where macOS outputs are rebuilt; step 2 notes it; tied to O-1 |
| R13-N1 `pkgsStatic.nix` named where a remedy may differ | `release-drvs.txt`, G-13: "the static Nix"; JSON flags rechecked on a version change |
| R13-N2 `SDKROOT` wording | G-10a: "a literal path string in `SDKROOT`" |

### R0-14 (draft 16)

| Finding | Where it went |
|---|---|
| R14-I1 G-14's push check used the run-time closure | G-10a "Apple SDK content: the one definition" (split into two classes in draft 17, R15-I1; one rule with an allow-list in draft 18, R16-I1); G-14's upload, cache-push and `nix copy` check now uses it |
| R14-I2 nixpkgs' `apple-sdk` under "On a Mac" | The same definition: a maintained list of Apple SDK sources (`requireFile` `.xip`, nixpkgs' `apple-sdk` fetch, any other), a CI check that no Apple-domain fetch is unlisted, outputs excluded by `.drv` closure under both O-1 options; the "On a Mac" consequence stated in G-10a and O-1 |
| R14-M1 step 2 and step 5 scope | G-10a steps 2 and 5: scoped to the release derivations being rebuilt; step 5 adds the SDK after its step 0 |
| R14-N1 run-time reference wording | G-10a "Why the export still imports" |
| R14-N2 what the `self` lint allows | G-10a item 3 |

### R0-15 (draft 17)

| Finding | Where it went |
|---|---|
| R15-I1 the one definition caught shipped binaries and the Darwin Nix tarball | G-10a splits it into two classes: "Apple SDK content" (non-Refugium-built outputs whose `.drv` closure holds an Apple SDK source, plus the sources; never exported, uploaded, pushed or copied) and "built against the SDK" (allow-list: the `.app`, its zip, and under "On a Mac" the Darwin Nix tarball; published only after the content scan). A reasoning note, not legal advice. G-14's upload check, G-10a's check, "macOS and the static Nix" and O-1 use the two classes; Brian decides under O-1 |
| R15-N1 `builtins.path { path = self; }` allowance | G-10a item 3: only with a filter or a name other than `source`, and listed in `refugiumSources` |

### R0-16 (draft 18)

| Finding | Where it went |
|---|---|
| R16-I1 Refugium-built SDK paths fell into neither class | G-10a "The Apple SDK rule, stated once": any exported, uploaded, pushed or copied path whose `.drv` closure holds an Apple SDK source is refused, Refugium-built or not, unless it is on the allow-list (a fixed list of derivation names) and passes the content scan; the check clause is no longer circular. G-14, G-10a item 3 and O-1 use the rule |
| R16-M1 the check refused the allow-listed Darwin Nix tarball | The same rule: the allow-list is the sole exception; "macOS and the static Nix" says the tarball is refused unless allow-listed, and is archived as a file, not in the export |

### R0-17 (draft 19)

| Finding | Where it went |
|---|---|
| R17-I1 the rule refused `.drv` files | G-10a "The rule" and "The check" apply to output paths only; `.drv` files and input sources are never refused (no SDK bytes; the import and step 5 need them). Item 3 keeps every `.drv` file and input source; "Under On a Mac" says they are kept; G-14 says the same |
| R17-I2 the scan ran only on flagged paths | G-10a "The check", item 3 and G-14: the scan runs on every exported, uploaded, pushed or copied path, `.drv` files, sources and allow-listed items included; a hit fails the job and the source is added to the list |

### R0-18 (draft 20)

| Finding | Where it went |
|---|---|
| R18-I1 the widened scan false-positives, and "add the source" was the only response | G-10a "The content scan": file names in each path's NAR, never contents (a `.drv` cannot hit); a hit is a `MacOSX*.sdk` directory with `SDKSettings.json` or `.plist` and a `usr/include` of more than 50 headers; a hit fails the job; the response is a genuine source added to the list, or a reviewed named exemption (path pattern plus reason, in the flake, a spec change); never add a source for a hit on a Linux build input; the llvm-project clang fixtures pre-seeded as the first exemption (removed in draft 21, R19-M1). G-14 cites it |
| R18-N1 "They still pass the content scan" | G-10a "The rule": "They are still subject to the content scan" |

### R0-19 (draft 21)

| Finding | Where it went |
|---|---|
| R19-I1 a file-name scan cannot see inside archives | G-10a "The content scan" also lists the member names of tar (any compression) and zip files, recursively, with the same shape test, so it covers the Darwin Nix tarball and the `.app`'s zip directly; `.xip`, `.pkg` and `.dmg` are caught only by the source list and its Apple-domain and `requireFile` CI check. "The check" claims tar and zip only; "macOS and the static Nix" says the scan lists the tarball's members |
| R19-M1 the pre-seeded llvm exemption could not hit | Exemption removed; the list starts empty; an exemption is a store-path name plus an inner path, with a reason; the llvm fixtures are named as a near-miss the shape test already avoids |

### R0-20 (draft 22)

R0-20 found 0 Critical and 0 Important findings, so the R0 loop is closed.

| Finding | Where it went |
|---|---|
| R20-M1 how the scan recognises an archive | G-10a "The content scan": by magic bytes, never by file name |
| R20-M2 non-Apple mirror of a `.pkg`, `.xip` or `.dmg` | G-10a "The content scan": stated as a residual; source review is the only guard |
| R20-N1 exemptions inside nested archives | G-10a: the inner path runs through members with `!/` after each archive |
| R20-N2 G-14's citation | G-14 cites R19-I1 and mentions tar and zip member names |

### Owner sync 2026-10-05 (draft 23)

The UI brainstorm thread, which owns the UI spec and the plan, folded §10 on
refugium-wallet PR 2 (branch `claude/project-thread-rcj081`) and sent back these
rulings and defects.

| Ruling or defect | Where it went |
|---|---|
| P-12, P-14, P-16 adopted (P-14's label "Passphrase, hidden", length only after the opt-in; P-16 with four owner edits, corrected in draft 24, R21-M3) | §10 rulings; §3's list and accessibility row; G-5a; O-11 |
| P-13 waits on Brian (adopted 10:35Z, draft 27) | §10 P-13; O-11 |
| P-13a: Jade absent from v1, Coldcard only, no off-by-default feature | §10 P-13a; G-6a, G-16, O-9 (closed), P-7; §1's Flatpak note marked moot |
| P-17 none | §10 P-17; G-4 |
| P-18 the proposed default, pending O-8 | §10 P-18; O-8 |
| P-6's interim covers A0 and the pre-release S1 builds; S7 and R1 depend on O-10 | §10 P-6; G-13a; O-10 |
| R4 publishes the archive with the first public release (O-12); every builder mirrors it | G-10a; §10 P-8; O-12 |
| Owner documents folded on PR 2 | Header; §1 "Where the decision is recorded"; §10 intro |
| 1. stale draft references and "pending" markers | Header compacted (review history in one paragraph; owner draft numbers dropped from Precedence); "pending" removed from P-12, P-14, P-16, P-17, O-4, O-9, O-11 |
| 2. §3 accessibility row said "exposes nothing" | §3: the default variant exposes role and "Passphrase, hidden", no value or length; the test fails if a field is missing or its label states a length |
| 3. Jade in G-6a, G-16, O-9, P-7 | Removed. G-6a: `default-features = false`, `coldcard` only; async-hwi 0.0.32's defaults (`ledger`, `specter`, `coldcard`, `bitbox`, `jade`, `service`) cited from its `Cargo.toml`; the CI check fails on any other async-hwi feature or `reqwest` |
| 4. P-9's `--disable-fetch` | Root `--offline` (`cargo deny --offline check`); 0.20.0 removed `--disable-fetch` (CHANGELOG, PR #881, checked) |
| 5. P-8 vs G-10a on publication | Both: private mirroring by every builder until the first public release, then published with it (O-12), every builder mirroring |
| 6. G-13a's interim | G-13a names A0 and the pre-release S1 builds; S7 and R1 depend on O-10 |
| 7. P-7 and P-8 lacked the archive and `ATTESTATION-1` | P-7: the release builder makes the archive, the others check it, each signs `ATTESTATION-1`, at least two signatures. P-8: published with `ARCHIVE-SHA256SUMS`, `ATTESTATION-1` and its signatures |
| 8. P-15 custom signets | Checked: `signet_challenge` is in v29.0's `getblockchaininfo`, not in v28.x. Draft 23's "signet needs Core 29.0" choice was withdrawn in draft 24 (R21-I1). Draft 25 (R22-I1): plan A1's block-1 method (09:25Z, item 1) governed; `getblocktemplate`'s `signet_challenge` was an information note (AD7). Draft 26 (R23-I1): the note was adopted at 09:45Z, item 1; A1 and UI §4.2 use `getblocktemplate` on 26.0 to 28.x; only an `rpcwhitelist` line remains |
| 9. P-1 implied macOS was cross-built | P-1: macOS cross-building was never attempted |
| 10. Windows `--diagnostic` has no console | G-5a: `AttachConsole(ATTACH_PARENT_PROCESS)` when started from a terminal; otherwise stderr is lost unless redirected (Microsoft's `AttachConsole` docs, checked) |
| 11. View Secret listed as a Sitting screen | §3: moved out of the list; it is the Coldcard's own screen, on the device |

### R0-21 owner-sync review and the 09:20Z asks (draft 24)

Review `agent-reports/framework-slint/R0-21-owner-sync.md` (0C/2I/6M/5N),
checked against the owner documents at 6cc002b.

| Finding | Where it went |
|---|---|
| R21-I1 "signet needs Core 29.0" against UI §4.2; `testnet4` at 26.0 | §10 P-15: the choice withdrawn; signet keeps the 26.0 floor; `getblocktemplate`'s `signet_challenge` (since before v26.0, checked in v26.0 `mining.cpp`) proposed to A1, `getblockchaininfo`'s from v29.0, a 26.0 fixture, the `rpcwhitelist` refusal case; `testnet4` only from Core 28.0. §10 intro; owner-sync row 8 |
| R21-I2 secret displays left out of the tree | §3 "Secret display" row and the accessibility row: in the tree by default with labels such as "Word 3 of 24, hidden", the words only after the opt-in (UI §10.1, R41-M1); the test fails if a display is missing or a label holds a word; P-14 ruling; O-11 (label now "Word 3, hidden", draft 25, R22-I2) |
| R21-M1 `--diagnostic` and the two-process launcher | G-5a: the launcher calls `AttachConsole` only when its stderr is null or invalid, and hands stderr to the child by inheritance; three U1 cases, checked on the child's output |
| R21-M2 G-13 "never replaces"; ruling ids | G-13 qualified by G-13a's interim; 09:20Z items 1 and 2 cited in G-10a, G-13a, O-10, O-12, P-6 and P-8 |
| R21-M3 P-16's owner edits | P-16 ruling lists four edits (R41-M5, M6, N1, N6); G-5a and P-16's reason drop "or engraving" |
| R21-M4 stale "pending" and "asks" | G-5a (P-21 now in plan A4); §1 gate G item 1 marked met; three historical fold rows annotated |
| R21-M5 cargo-deny history and floor | P-9: the root `--offline` works on 0.19.x and 0.20.x; no version floor; metadata offline holds because A0 vendors |
| R21-M6 the no-feature ruling's source | G-6a, O-9, P-13a: Coldcard only from Brian's 03:41Z card; "simply absent" from the 06:36Z ruling |
| R21-N1 View Secret's section | §3: UI §4.6.3 "Resume", named by §4.6.2's rule |
| R21-N2 "the" label | §3: "a non-secret label naming the field, for example" |
| R21-N3 P-1 cross-building | P-1: builds Linux natively and cross-builds Windows |
| R21-N4 O-8 wording | O-8: "UI D1 and the plan's A0 and R1" |
| R21-N5 "folded on PR 2" for P-13a; `ATTESTATION-1`'s tag | G-6a, O-9: no owner text changed; P-7 names the release tag |
| 09:20Z ask: interim scope | G-13a, G-13, O-10, P-6: A0 and S1's pre-release builds (the H0 offline computer and the rehearsals) on G-13 alone; only S7's signed image and R1 need the second builder |
| 09:20Z ask: does G-10a cover S7's image | G-15: yes; a release derivation listed in `release-drvs.txt` and rebuilt offline; no Apple SDK source (Linux only), no unfree non-redistributable licence (new CI check), no secret. A rule for S1 and S7, not yet checked on a real image |

### R0-22 owner-sync review (draft 25)

Review `agent-reports/framework-slint/R0-22-owner-sync.md` (0C/3I/5M/2N),
checked against the owner documents at d376ce1.

| Finding | Where it went |
|---|---|
| R22-I1 P-15 against plan A1's block-1 method | §10 P-15: A1's method (PLAN-R28-M3, 09:25Z item 1) recorded as governing; an information note answering AD7 (v26.0 `mining.cpp` L704 and L943 to L944, `chainparams.h` L101, the same through v28.2; the private-signet and pinned-hash consequences; `rpcwhitelist`); a proposal, not a rule. §10 intro; owner-sync row 8 |
| R22-I2 "Word 3 of 24, hidden" | "Word 3, hidden", word count and words only after the opt-in (09:30Z item 2, RC28-M5): §3 Secret display row, accessibility row (twice), O-11, P-14; the test also fails on a word count before the opt-in |
| R22-I3 G-15's archive answer | G-15: covers the `mr-gui` Sitting OS image only when S7 builds it from the archive's release tag; the F9b UF2, the signed trailer and manifest and H0's reference data are outside it; new §10 P-23 to S7 and F9b |
| R22-M1 F9a and F9b gates | G-13 (the fork's flake under G-13's rule), G-13a (builder list, the interim, the archive bullet not applying), O-10, P-6; 09:30Z item 3 |
| R22-M2 USB-PD claim | G-5a and P-16: unverified until R2 (09:30Z item 1, RC28-M3); G-5a's content rule keeps engraving out of any claim until then |
| R22-M3 P-7, P-8, P-9 folded | §10 intro and the three rulings: folded at d376ce1 (PLAN-R28-M10, PLAN-R28-I2, PLAN-R28-N2) |
| R22-M4 licence check | G-15: `allowUnfreePredicate` over a named list in the flake, `meta.license.redistributable` required, `check-meta` refusing anything else at evaluation |
| R22-M5 Windows handle test and inheritance | G-5a: `NULL`, `INVALID_HANDLE_VALUE`, or `GetFileType` `FILE_TYPE_UNKNOWN` with an error; `CreateProcess` with `bInheritHandles` and `STARTUPINFO.hStdError`, or Rust's `Stdio::inherit()` |
| R22-N1 "pending (folded …)" | The three fold rows read "was pending; folded on PR 2" |
| R22-N2 owner head and rulings | Header names d376ce1 and cites 09:25Z and 09:30Z |

### Brian 13:51Z (draft 30)

| Item | Where folded |
|---|---|
| macOS is a tier 2 build priority | §1 "Platform tiers" (new); §1 gate G item 2 (tier 1 builds; G-14 out); G-14 A0 and Done-when notes; §8 O-1; §8 O-13 (new) |
| O-13 (13:52Z): v1.0 ships without macOS | §1 "Platform tiers"; §8 O-13 closed |

### Brian 11:07Z (draft 29)

| Item | Where folded |
|---|---|
| O-6: ship the .deb | §1 D3 bullet; G-16; §8 O-6 closed |
| O-5: Sitting image is not an embedded system | §1 licence bullet; G-15; §8 O-5 closed |
| O-1: permanent macOS G-13 on the 13764k runner | G-14 "G-13 for macOS"; §8 O-1 (SDK and target left, this thread's) |

### Brian 11:00Z (draft 28)

| Item | Where folded |
|---|---|
| O-1: cross-build macOS on Linux | §8 O-1 (decided; SDK, target and the macOS G-13 CI host still open) |
| O-2: Apple Silicon Mac available occasionally | §1 gate G note; §8 O-2 closed; arm64 start stays in G-17 |
| O-5: royalty-free licence | §1 licence bullet and gate G item 3 (met); §8 O-5 (embedded question still open) |
| O-6: tarball and AppImage approved | §1 D3 bullet; G-16; §8 O-6 (.deb still open) |

### UI brainstorm 09:50Z, 09:55Z and Brian 10:35Z (draft 27)

| Item | Where folded |
|---|---|
| P-23 ruled option (b) | G-15 (S7 archive per release, F9b archive in the fork via F-703); §10 P-23 ruling line |
| P-13 adopted (Brian 10:35Z) | §10 P-13 ruling; O-11 closed; §3 secret field and secret display rows (no rasterising) |
| P-23 09:55Z: S7 archive contents | G-15 and §10 P-23: own `ATTESTATION-1`, full source closure, no F9b, one archive per re-sign |

### R0-23 owner-sync review and 09:45Z (draft 26)

Review `agent-reports/framework-slint/R0-23-owner-sync.md` (0C/1I/1M/2N),
checked against the owner documents at b115fed.

| Finding or ruling | Where it went |
|---|---|
| UI brainstorm ruling 2026-10-05 09:45Z, item 1 (A1 tells signets apart by `getblocktemplate` on Core 26.0 to 28.x; the block-1 fallback and pinned hash removed) | §10 P-15 governing text and ruling; §10 intro; owner-sync row 8; header |
| R23-I1 P-15 stale against b115fed | §10 P-15: the AD7 note marked adopted; the governing text is A1's and UI §4.2's; one-line `rpcwhitelist` proposal; header re-synced to b115fed |
| R23-M1 list, compound and missing licences | G-15: every licence in a list or compound expression must be redistributable; a package with no `meta.license` fails the evaluation walk unless named on the list with a reason |
| R23-N1 P-23(a)'s ordering | §10 P-23: under the first option, R1's set includes the Sitting image and S7 follows R1; the second keeps them parallel |
| R23-N2 P-15's line numbers | Dropped; the plan's citations govern |

Not folded: R0-1-completeness M10 (traceability table) and the SmartScreen note
(R0-1-completeness M6), both deferred. Every R0-2 to R0-20 finding is folded or sent
to an owner in §10, and every owner-sync ruling and defect is folded above.

## 10. Proposed changes to the owning documents

This addendum does not edit the UI spec or the plan. Each item below is a proposed
edit for their owners: the document, the section, the current text, the proposed
text, and the reason. Items that need Brian's decision say so and cite the O-n.

**Owner rulings (owner sync 2026-10-05).** The owners folded this section into the UI
spec and the plan on refugium-wallet PR 2 (branch `claude/project-thread-rcj081`).
P-1 to P-11, P-15 and P-19 to P-22 were adopted as proposed, with the exceptions
below. Each item below carries its ruling. Where an item's text here differs from
what the owners folded, the owners' text governs; the corrections sent back with
draft 23 (P-1, P-7, P-8, P-9, P-15) were proposals again. At d376ce1 the plan has
folded P-7, P-8 and P-9 (PLAN-R28-M10, PLAN-R28-I2, PLAN-R28-N2) [R22-M3]; P-1's
correction is still open. P-15's information note was adopted at b115fed (UI
brainstorm ruling 2026-10-05 09:45Z, item 1); only a one-line `rpcwhitelist` proposal
remains [R23-I1]. P-23 is new.

**P-1. UI spec §4.5 Framework** [C2-I1]
- Current: "Its recommendation, *pending* Brian's decision, is Slint (pure Rust)
  confirmed by a spike, with one Nix flake cross-building all three platforms. This
  spec is framework-neutral."
- Proposed: "Brian adopted Slint (pure Rust) on 2026-10-05 at 03:41 UTC, after the
  spike, with one Nix flake that builds Linux natively and cross-builds Windows,
  both reproducibly. macOS
  cross-building was never attempted; it waits on the Xcode SDK question (addendum
  G-14, O-1). How this spec's rules
  are met in Slint, and how builds are made reproducible, is in
  `design/SPEC_framework_slint.md`, which this spec governs. The rest of this spec
  stays framework-neutral."
- Reason: the decision is otherwise recorded only in a subordinate document.
- Ruling: adopted and folded (UI §4.5), with the earlier wording "cross-building all
  three platforms". Correction sent back (owner sync): the spike never attempted a
  macOS build (§1 "Spike results").

**P-2. UI spec §14 item 1** [C2-I1]
- Current: "GUI framework (framework thread; Slint spike recommended)."
- Proposed: "(closed by Brian, 2026-10-05 03:41) GUI framework: Slint
  (`SPEC_framework_slint.md`). Still open under the plan's gate G: macOS builds
  (addendum G-14, O-1) and the Slint licence (addendum O-5)."
- Reason: as P-1.

**P-3. Plan, Gate G** [C2-I1, C2-I2]
- Current: "Done when: Brian's choice is recorded here and the framework's
  reproducible build passes on all three platforms."
- Proposed: append "Recorded: Slint (Brian, 2026-10-05 03:41 UTC; addendum
  `design/SPEC_framework_slint.md`). Linux and Windows pass. Still open: macOS
  (addendum G-14) and the licence (addendum O-5). The arm64 start on Apple hardware is
  in R1 (addendum G-17), unless Brian puts it here (addendum O-2)."
- Reason: gate G's Done-when requires the choice recorded in the plan.

**P-4. Plan §9 item 1** [C2-I1]
- Current: "The GUI framework (gate G), when the framework thread reports."
- Proposed: "(settled 2026-10-05 03:41) The GUI framework: Slint. Still asked under
  gate G: the Slint licence and where macOS builds (addendum O-5, O-1)."
- Reason: as P-3.

**P-5. Plan §0 Baselines** [C2-I1]
- Current: the row "Framework spike | `/mnt/project-files/desktop-app/` … | 2026-10-05".
- Proposed: add a row "Framework addendum | `bg002h/refugium-wallet`
  `design/SPEC_framework_slint.md` | the adopted draft (its commit, once made)"
  [R4-N1].
- Reason: U1 to U6 and R1 cite the addendum's G-n rules.

**P-6. Plan A0** [C2-I2, C2-M14]
- Current: "Depends: none (the toolchain number is fixed after G; until then 1.92).
  Done when: two builds of the headless binary match on each platform; …"
- Proposed: "Depends: none. The toolchain is Rust 1.92.0 (addendum G-10). Done when:
  two builders (addendum G-13a) produce the same headless binary on Linux and
  Windows; the macOS leg follows once Brian decides the Xcode licence question
  (addendum O-1); the addendum's one-machine G-13 gate runs in CI alongside, and
  never replaces, the two-builder check; until Brian names the second builder
  (addendum O-10), A0 passes on G-13 alone and adds the independent rebuild once
  he has; …"
- Reason: an A0 implementer would otherwise cross-build with the SDK before the
  licence ruling, and might treat G-13 as A0's two-builder check. The interim keeps
  A0's "Depends: none" true while O-10 is open [R3-M10].
- Ruling: adopted with its interim (UI brainstorm ruling 2026-10-05 09:20Z, item 1)
  [R21-M2]. The interim covers A0 and S1's pre-release builds (the H0 offline
  computer and the rehearsals), and, by the 09:30Z ruling, item 3, F9a's pre-release
  fork builds. Only S7's signed image, R1 and F9b need the second builder (G-13a)
  [R22-M1].

**P-7. Plan R1 Done-when** [C2-I3, C2-I11, C2-I9]
- Current: "Done when: two builders match on every unsigned artifact; signatures
  verify; A0's codec check, A0d's D13 checks and U0's verbatim-string test pass on the
  release invocation."
- Proposed: append "; the builders meet addendum G-13a (no shared Nix store, OS
  install or admin account; the CI runner is not a builder); addendum G-17's
  real-window tests pass on every listed platform; one builder has rebuilt the
  toolchain from source (addendum O-4) before v1.0.1; the .deb's udev rules match no
  `2e8a` id (addendum G-16); the named release builder (addendum O-10) has made
  addendum G-10a's offline archive and its `ARCHIVE-SHA256SUMS`; every other builder
  has passed G-10a's checks before signing; and each builder has signed
  `ATTESTATION-1` (which holds the release tag and the sha256 of the first
  attestation's `SHA256SUMS` and of `ARCHIVE-SHA256SUMS`), with at least two
  builders' signatures over it." [R21-N5]
- Reason: these were "handed over" to R1, which does not list them.
- Ruling: adopted and folded, without the Jade clause, since v1 is Coldcard only
  (P-13a). The archive and `ATTESTATION-1` clauses were added in draft 23; the plan
  folded them into R1 at d376ce1 (PLAN-R28-M10) [R22-M3].

**P-8. Plan R4** [C2-I12]
- Proposed: until the first public release, every builder mirrors addendum G-10a's
  offline source archive privately. R4 publishes it with the first public release
  (addendum O-12) and with each public release after it, together with
  `ARCHIVE-SHA256SUMS`, `ATTESTATION-1` and the builders' signatures over it (made in
  R1, P-7). Every builder mirrors it.
- Reason: UI D2's "anyone can rebuild" has nothing behind it once third-party hosts
  drift.
- Ruling: adopted. R4 publishes the archive with the first public release (O-12),
  and every builder mirrors it (UI brainstorm ruling 2026-10-05 09:20Z, item 2)
  [R21-M2]. The `ATTESTATION-1` clause was added in draft 23; the plan folded R4's
  wording at d376ce1 (PLAN-R28-I2) [R22-M3]
  (owner sync).

**P-9. Plan A0 and A0d (supply chain and online graph)** [C2-I11]
- Proposed for A0: "cargo-deny with advisories and `[bans]`, the advisory database
  pinned (`db-path`, a `maximum-db-staleness`, and no fetching: cargo-deny's root
  `--offline` flag, as in `cargo deny --offline check`), run outside the hermetic
  build." (R0-1-facts I6.) The root `--offline` works on cargo-deny 0.19.x and
  0.20.x alike; 0.20.0 removed only the `check` subcommand's `--disable-fetch`
  (CHANGELOG, PR #881; checked 2026-10-05). No version floor is needed: A0 uses the
  form its pinned cargo-deny takes, as the plan already says. A root `--offline` also
  makes cargo's metadata step offline, which holds because A0 vendors its
  dependencies [R21-M5].
- Proposed for A0d: "the online graph contains no payload-writing code: S5's payload
  writer and the picotool wrappers are behind the `sitting` feature, and the
  feature-graph check fails if they appear in the online build." (R0-1-completeness
  C3.)
- Reason: neither is in A0 or A0d today, though the earlier fold said they were.
- Ruling: adopted, and folded with the root `--offline` at d376ce1 (PLAN-R28-N2)
  [R22-M3]. The owner flagged `--disable-fetch` as removed; this draft uses
  `--offline` (owner sync).

**P-10. Plan S1** [C2-I4, C2-M10]
- Current: "a placeholder binary until U4 (built with `mr-codec`'s `sitting` feature
  from A0d on); picotool's udev rule."
- Proposed: "a placeholder binary until U4, then the Nix-native `mr-gui` (`sitting`
  feature) wrapped with its runtime library path inside the image closure (addendum
  G-15); `at-spi2-core`'s bus launched in the kiosk session with toolkit
  accessibility on; prebuilt fontconfig caches in the closure and `XDG_CACHE_HOME`
  on tmpfs; picotool's udev rule, which exists only in this image."
- Reason: the portable binary cannot start on NixOS, Orca needs the AT-SPI bus, and
  a fontconfig cache written at run time would fail S2's no-write test [R3-I4].

**P-11. Plan lane U Done-when** (R0-1-completeness REVIEW capture)
- Proposed: add to U1 "a side-by-side comparison of the shell with the approved
  mockup, signed off by Brian".
- Reason: "beautiful" is an owner requirement, and this is its only check.

**P-12. UI spec §10.1, secret fields** [C2-I7] (adopted, O-11)
- Current: "Secret text fields are a custom widget that keeps its text in a
  zeroizing, memory-locked buffer, since stock text inputs do not wipe [P-E8]."
- Proposed: append "The profile passphrase and the RPC password (§4.6.1) use the same
  widget, though they are not secrets in the sense above."
- Reason: otherwise they land on stock `TextInput`, whose raw value is an unwiped
  `SharedString` exposed as the Slint `accessible-value`. The alternative is to accept
  stock `TextInput` for them, with that leak stated.
- Ruling: adopted (UI §10.1, citing §4.2 and §10.3 for the two fields).

**P-13. UI spec §10.1, residuals** [C2-C1, F2-M6] (adopted, O-11)
- Proposed: a new bullet: "Residual: the framework's key events and the words a
  screen displays pass through strings the app cannot wipe. Single keystrokes and
  single displayed words may survive in freed memory until it is reused. No full
  secret is ever assembled outside the locked buffer. Core dumps stay off while a
  secret is held."
- Reason: "Secrets live in zeroizing, memory-locked buffers" is not literally
  achievable for display and key events in Slint. The alternative for display is
  rasterising words in Rust (addendum §3).
- Ruling: adopted. Brian accepted it on a decision card (2026-10-05 10:35Z). The
  keystroke and display residual stands, and words are not rasterised.

**P-13a. UI spec §4.3 and §14 item 3; plan §9 item 3** [C2-I8] (decided, O-9)
- Ruling: already settled. v1 is Coldcard only and Jade is deferred (Brian, decision
  card 2026-10-05 03:41Z). Jade is simply absent from v1, with no off-by-default
  feature (UI brainstorm ruling 2026-10-05 06:36Z, as plan §9 item 3 states) [R21-M6].
  The owners' documents already said so, so no text changed there. This draft removes
  Jade from G-6a, G-16, O-9 and P-7 (owner sync).

**P-14. UI spec §10.1, accessibility of secret fields** [F2-I3] (adopted, O-11)
- Current: "Secret widgets are left out of the accessibility tree unless the user turns
  that on for the screen, with a warning that other programs can read it."
- Proposed (optional): "By default a secret field is exposed without its value (its
  role and a label such as 'Passphrase, 14 characters, hidden'), so a screen-reader
  user can find it. Its value is exposed only after the opt-in."
- Reason: with the field absent from the tree, a screen-reader user cannot find the
  focused field.
- Ruling: adopted, and amended by UI brainstorm ruling 2026-10-05 09:20Z, item 4
  (R41-N8): the default label is, for example, "Passphrase, hidden"; the length is
  shown only after the opt-in. UI §10.1 extends the same rule to secret displays
  (R41-M1), with the label "Word 3, hidden" by default and the word count and the
  words only after the opt-in (UI brainstorm ruling 2026-10-05 09:30Z, item 2;
  RC28-M5). §3's rows follow both [R21-I2, R22-I2].

**P-15. UI spec §4.2 and plan A1, Core discovery** [C2-I11] (R0-1-facts I11)
- Proposed: the cookie is in the network-specific directory (or `-rpccookiefile`);
  on Windows the datadir moved to `%LOCALAPPDATA%\Bitcoin` in Core 28, so both are
  checked; an unreadable cookie gives a clear error and the `rpcauth` path; the chain
  map keeps `test` and `testnet4` apart, and custom signets are told apart.
- **The governing text is plan A1's and UI §4.2's, as of b115fed** (UI brainstorm
  ruling 2026-10-05 09:45Z, item 1, which replaces 09:25Z's block-1 fallback)
  [R23-I1]. On Core 29.0 and later, A1 reads `signet_challenge` from
  `getblockchaininfo`. On Core 26.0 to 28.x, it calls `getblocktemplate` with rules
  `["segwit","signet"]`, which returns `signet_challenge` and on a non-main chain
  skips the not-connected and initial-download guards. There is no block-1 hash and
  no pinned default-signet hash. Signet keeps the 26.0 floor.
- **The AD7 information note of draft 25 was adopted** by that ruling. Its source
  facts are the plan's now, with the plan's line citations (Core v26.0 to v28.2
  `src/rpc/mining.cpp`) [R23-N2].
- **Proposed to plan A1 (one line):** a node whose `rpcwhitelist` omits
  `getblocktemplate` for Refugium's RPC user cannot be told apart on 26.0 to 28.x,
  so A1 refuses it and names what it shows then.
  Separately, `testnet4` exists only from Core 28.0 (UI §4.2, R41-M4): a Core 26.0 or
  27.x node serves only testnet3.
- Reason: these were "handed over" to UI §4.2, which does not cover them.
- Ruling: adopted and folded (UI §4.2, plan A1); the AD7 note adopted at 09:45Z, item
  1 [R23-I1]. Only the `rpcwhitelist` line above is still a proposal.

**P-16. UI spec §10.1 or §10.3, crashes, logging and caches** [C2-I10, R3-I3, R3-I4,
R4-M4, R4-M5, R4-M6, R5-M1, R5-N3, R6-M3, R7-N3]
- Proposed, a new bullet: "No log file is written. Diagnostics go to the terminal
  only, on request, with wallet data redacted. A crash shows: 'Refugium stopped
  unexpectedly.' with the version and the source location, and nothing else: it
  never says what did or did not happen. If Refugium fails to start, it says:
  'Refugium could not start on this computer.' with the same details, and on Linux
  points to running `mr-gui --diagnostic` from a terminal (and to the missing-library
  guidance when that was the cause). On Linux and Windows, a crash within a few
  seconds of the first frame, when hardware graphics were in use, adds: 'Try starting
  it with --software-render.' It
  is never added to a start failure, since simple graphics were already tried. On
  the next
  start, when the profile or the sitting drive shows work in progress, Refugium says
  what to check: after a send, look up the transaction on the node before sending
  again; in a sitting, follow the resume and wipe rules (§4.6.2), and treat a plate
  being engraved at the crash as §4.4 directs."
- Proposed, a new bullet on residual writes: "Outside the profile file, the only
  things written on an online computer are the host's shared, non-secret caches, as
  measured on each platform in the addendum's G-17: today expected to be the
  fontconfig user cache on Linux, the GPU driver's shader cache on Windows and macOS,
  and, unless the app turns it off, macOS's saved window state. A sitting writes
  nothing outside the sitting drive, tmpfs included." [R4-M4, R4-M5]
- Note for the owner [R5-N3]: on the Linux missing-library path only, the launcher may
  run a desktop helper (`zenity`, `kdialog`, `xmessage`, `notify-send`), and such a
  helper may write its own toolkit state (for example KDE's KConfig). G-4's no-write
  test covers the helpers, and whatever it finds is added to this list.
- The next-start guidance above is a proposal that depends on P-21: without a
  pending-broadcast record, the app cannot know a send was in flight [R4-M6].
- Reason: the framework settings (no console, abort on panic) make a crash silent,
  and no owner text covers it (addendum G-5a). A fixed crash text must not claim
  "nothing was sent" or "plates are unaffected": both are false after a broadcast, or
  during a payload write. The SeedHammer is said to engrave on its own USB-PD supply,
  so a crash would interrupt a payload write, never an engraving (owner edit R41-M5);
  that claim is unverified until the plan's R2 rehearsal, and if R2 finds otherwise,
  "or an engraving" goes back in (09:30Z, item 1) [R22-M2]. The copy is the owner's,
  so the addendum only proposes it.
- Ruling: adopted as the owner's copy (UI §10.3), with four owner edits under UI
  brainstorm ruling 2026-10-05 09:20Z [R21-M3]: R41-M5 (item 5: corrected pointers,
  and a crash interrupts a payload write, never an engraving, so the closing
  sentence drops "or an engraving"); R41-M6 (item 5: "A sitting writes no file
  outside the sitting drive", with the writes its steps name excluded); R41-N1 (item
  5: "nothing else but the documented hints"); and R41-N6 (the "Note for the owner"
  dropped, and "the addendum's G-4 no-write test" written). UI brainstorm ruling
  2026-10-05 09:30Z, item 1, confirms the edits beyond R41's proposals as owner edits
  and marks the USB-PD claim unverified until R2 (RC28-M3) [R22-M2]. The owner's
  text governs. G-5a follows R41-M5, with that caveat.

**P-17. UI spec §6, software rendering** [C2-I5] (ruled: none)
- Proposed: none, unless the owner wants a visible control. If so: "The start screen
  offers 'Start with simple graphics' when the last start in this session failed;
  nothing is stored."
- Reason: the addendum offers the choice only as a command-line flag or environment
  variable (G-4), because UI §6 has no settings screen and UI §10.3 allows no
  unencrypted store.
- Ruling: none. No visible control; the flag and the environment variable stand.

**P-18. UI spec D1, architectures** [C2-M15] (the proposed default, pending O-8)
- Proposed: "D1 … Linux and Windows on x86_64; macOS universal (x86_64 and arm64)."
- Reason: the build ships those only, and D1 does not say so.
- Ruling: folded as the proposed default, pending Brian (O-8).

**P-19. Plan §8 risk 7** [C2-I1]
- Current: "Reproducible builds not yet proven for the GUI framework (gate G) or the
  Sitting image as configured (S1)."
- Proposed: "Reproducible builds proven for Linux and Windows in the spike; macOS not
  yet (addendum G-14), nor the Sitting image as configured (S1)."
- Reason: brings the risk up to date with the spike.

**P-20. Plan lane A, no `unwrap` or `expect`** [R3-M5]
- Proposed: lane A's crates deny clippy's `unwrap_used` and `expect_used` outside
  tests, as `mr-gui`'s hand-written modules do (addendum G-5a).
- Reason: a panic in a lane A crate is the same silent crash, but those crates are
  lane A's, not this addendum's.

**P-21. Plan lane A (A2, A4) and U2, a pending-broadcast record** [R4-M6]
- Proposed: before `sendrawtransaction`, lane A writes a "broadcast pending" record
  (the txid, no other wallet data beyond what the profile already holds) into the
  encrypted profile, and clears it once the node accepts or rejects the transaction.
  On start, a record still present means a send may or may not have gone out: U2
  shows the UI owner's next-start text (P-16) and looks the txid up on the node
  before offering to send again.
- Reason: G-5a's crash message cannot know whether a payment was broadcast, and a
  user told nothing may pay twice. No plan step records this today. The UI owner's
  copy (P-16) depends on it.

**P-22. Plan A0, the static-Nix precondition for the nixpkgs pin** [R12-I1]
- Proposed: add to A0's Done-when: "the pinned nixpkgs builds a static Nix
  (addendum G-10a item 4) twice in clean stores with identical output, checked in
  A0's first CI run; if it does not, the pin moves, or an addendum G-10a remedy is
  applied, before the pin is accepted."
- Reason: at the spike's pin the static Nix does not build (musl lacks
  `SYS_close_range`), and the offline archive, its checks before signing and the
  decade-later rebuild all depend on that binary.

**P-23. Plan S7 and F9b, what the offline source archive covers** [R22-I3]
- Proposed for S7: "S7's OS image is built from R1's release tag, and its image hash
  equals its line in R1's `SHA256SUMS`, so R1's G-10a archive rebuilds it. If an S7
  release is built from another tag (R2's re-sign loop), the named release builder
  makes a G-10a archive for that release, and S7's Done-when names it." Under the
  first option, R1's release set must include the Sitting image, and S7 waits for
  R1's tag: S7 then follows R1 instead of running beside it as a parallel input to R2
  (plan §6). The second option keeps them parallel, at the cost of an archive per S7
  release [R23-N1].
- Proposed for F9b (or the fork's tracker): the fork's release gets the same offline
  source archive treatment in `bg002h/seedhammer` (its sources, TinyGo 0.41.1 and
  the fork flake's inputs), or it states its own rebuild limits. Until one is
  decided, it is a residual for Brian.
- **Ruling (UI brainstorm 2026-10-05 09:50Z): option (b).** Each S7 release gets its
  own G-10a archive, and R1 need not come before S7. F9b gets its own offline source
  archive in the fork, added to the fork's F-703. Option (a) is withdrawn.
- **Ruling (09:55Z):** S7's archive carries its own `ATTESTATION-1` and holds the
  Sitting image's full source closure (nixpkgs pin and derivation sources, `mr-gui`
  and the Sitting crates at the signed commit, vendored Rust dependencies, the static
  Nix), not the F9b firmware. Each S7 re-sign gets its own archive.
- Reason: G-10a's archive is per release tag and per flake. S7 has its own step and
  a re-sign loop, and its release file packs the F9b UF2, a signed trailer and
  manifest, and H0's reference data, none of which this flake builds (addendum
  G-15).
