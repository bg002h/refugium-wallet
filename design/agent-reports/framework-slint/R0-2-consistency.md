# R0-2 review: SPEC_framework_slint.md (DRAFT 3): consistency

Reviewer: independent adversarial subagent, 2026-10-05. Lens: consistency with the governing documents.
Under review: `refugium-wallet/design/SPEC_framework_slint.md` (DRAFT 3; identical to `/mnt/project-files/desktop-app/SPEC_framework_slint.draft3.md`).
Governing documents, read in full or in every section the addendum touches: `SPEC_ui_refugium_wallet.md` (draft 21, "UI"), `IMPLEMENTATION_PLAN_mr_gui_v1.md` (draft 7, "Plan"). Also checked: `reviews/R0-1-completeness.md` and `reviews/R0-1-facts.md`.
Refs: "Add." is the addendum. "UI §x" and "Plan §x" are the governing documents. No file was edited.

**Tally: 1 Critical, 12 Important, 15 Minor, 4 Nit.**

---

## Critical

### C1. Secret *display* is not mapped. Slint's defaults put any displayed secret into an unwiped string and into the accessibility tree.

- **Where.**
  - Add. §3 table, rows 1 and 4.
  - UI §10.1: "Secrets live in zeroizing, memory-locked buffers"; "Secret widgets are left out of the accessibility tree unless the user turns that on"; the "show my spending wallet's words" screen.
  - UI §4.6.4: the hot-seed field is typed word by word and names an index, and the fallback derives the child on the offline computer and shows its words.
  - UI §4.6.6: sittings that load and re-check plates.
  - Plan U1 and U4.
- **Problem.**
  - The addendum maps only secret *input*: "Stock `TextInput` … is not used for secrets". Several screens *show* a secret:
    - the hot seed's words screen on the online computer;
    - the words already typed into the hot-seed field (UI never requires seed words to be masked; only passphrases are);
    - on the Sitting, the derived hot child's words (§4.6.4 fallback) and ms1 strings during plate re-checks.
  - In Slint 1.18.1, every `Text` element gets `accessible-label: text` from the compiler's lowering pass (R0-1-facts I8, `lower_accessibility.rs:62-90`). Its string is also a `SharedString` that is never wiped.
  - So an implementer who follows the addendum and renders those words with `Text` breaks two UI §10.1 rules:
    - On the online computer, any UIA/AT-SPI client can read the hot seed.
    - On the Sitting image, Orca speaks cold-seed words aloud with no opt-in. That also breaks UI §4.6.2 "Where secrets are shown".
  - The addendum's own claim "Any text the renderer holds is the display string, never the secret" is false whenever the display string *is* the secret, as with unmasked words. Its U1 memory-scan test would then fail, or would be written to exclude those screens.
- **Fix.** Add a row "§10.1 secret *display*", or widen row 1 to every element that shows a secret:
  - Secret words and strings are drawn by the same custom widget or by a custom element. It holds no `SharedString` copy beyond a transient one per frame (state the residual), or it renders glyph by glyph from the locked buffer.
  - Every such element sets `accessible-role: none`, or an explicit non-secret `accessible-label` such as "word 3 of 24, hidden", which overrides the lowered default.
  - Extend the U1 tree-walk test to walk every screen in the "secret screens" list (hot words screen, hot-seed field, Sitting fallback, §4.6.6 sittings). It fails if any node holds a BIP-39 word of the test vector, or an `ms1` prefix.
  - If a transient copy can't be avoided, say so as a residual that UI §10.1's owner must accept. Don't present it as meeting the rule.

---

## Important

### I1. The Slint decision is recorded only in the addendum. By the addendum's own precedence clause, the owners' "pending" text wins.

- **Where.**
  - Add. header ("Precedence … they win") and §1.
  - UI §4.5 ("Its recommendation, *pending* Brian's decision … This spec is framework-neutral") and UI §14 item 1 (open).
  - Plan Gate G ("Done when: Brian's choice is recorded **here**"), Plan §9 item 1 ("Asked now"), Plan §0 baselines, Plan §8 risk 7.
- **Problem.**
  - The 03:41 decision appears only in Add. §1. Every governing text still says "pending".
  - Under the addendum's own precedence rule ("where this addendum seems to contradict them, they win"), Slint is therefore formally undecided.
  - Plan gate G's Done-when also requires the choice to be recorded *in the plan*.
- **Fix.** Add an "Errata for the owners" list to the addendum, to go to the UI and plan threads (FOLLOWUPS pair, plan §4 cross-repo rule):
  - UI §4.5: "Slint, adopted by Brian 2026-10-05 03:41; addendum `SPEC_framework_slint.md`"; close §14 item 1.
  - Plan Gate G and §9 item 1: decision recorded, with what stays open (G-14, licence).
  - Plan §0: add the addendum as a baseline.
  - Plan A0: the toolchain number (see M14).
  - Until those land, say in §1 that the decision is "recorded here, to be folded into UI §4.5 and the plan's gate G".

### I2. The closure conditions for gate G are incomplete, and O-1 also blocks plan A0, not only gate G.

- **Where.**
  - Add. §1 ("gate G stays open until G-14 passes"; "Slint licence: open (plan §9)"), G-14 Done-when, §8 O-1, O-2, O-5.
  - Plan Gate G ("Also the Slint licence choice"), Plan A0 ("the Nix flake building a headless binary for … macOS (universal) … Done when: two builds … match on each platform"; Depends: none, start at once, §6).
- **Problem.**
  - Plan gate G includes the licence choice. The addendum names only G-14 as the remaining gate condition, and O-5 isn't tied to gate G.
  - "plan §9" holds no licence item: §9 item 1 is the framework. The licence sits in the gate G paragraph.
  - G-14's Done-when ("starts on a real Mac … arm64 needs an Apple Silicon machine (O-2)") leaves open whether gate G waits for an arm64 start (O-2) or only for x86_64.
  - O-1 (whether the Xcode SDK may be used on Linux at all) is Brian's call. But plan A0 starts now and must build macOS. An A0 implementer would cross-build with the SDK on Linux before Brian has ruled on the licence.
- **Fix.**
  - State gate G as closing when G-14 passes **and** O-5 is decided. Say whether O-2 belongs in gate G or is deferred to R1/G-17.
  - Cite "plan Gate G" for the licence, not §9.
  - Add to O-1: "Plan A0's macOS leg waits for O-1's licence half. Until then A0's Done-when covers Linux and Windows only." Send this to the plan as an erratum.

### I3. G-13 calls one machine's double build "plan A0's 'two builds match'". The plan requires two builders, and R0-1 I11's builder-independence half was dropped.

- **Where.**
  - Add. G-13 ("is plan A0's 'two builds match' made concrete"), G-10 trust note, §9 fold row "I11 → G-10 trust note, O-4".
  - Plan A0 ("a reproducibility check (two builders, same SHA256SUMS) from day one"), Plan R1 ("two builders match on every unsigned artifact"), Plan S1 and S7 ("two builders produce the same image hash").
  - R0-1-completeness I11 (DA-31b: builders must not share a Nix store, OS install or admin account; the CI runner on 13764k is not a builder).
- **Problem.**
  - G-13 is one CI host building twice, with the same Nix store and the same toolchain bytes. That catches non-determinism, but it is not a second builder.
  - Calling it A0's check "made concrete" invites an implementer to treat it as meeting A0, R1 and S7.
  - The fold sends I11 to the trust note and O-4 only. The independence rules for builders appear nowhere, in the addendum or the plan.
- **Fix.**
  - Reword G-13: "G-13 complements, and never replaces, the plan's two-builder check (A0, R1, S1, S7)."
  - Add a G-n, or a plan erratum, for builder independence: separate Nix stores, OS installs and admin accounts, and the CI runner is not a builder. Its owner is the plan (R1) or Brian (who the second builder is).

### I4. G-15 runs the *portable* Linux binary inside the Sitting image, a NixOS image where that binary can't start. That also contradicts G-8.

- **Where.**
  - Add. G-15 ("the portable Linux target"), G-8 ("interpreter `/lib64/ld-linux-x86-64.so.2` … The Nix-native binary is never shipped").
  - Plan §2 ("The Sitting image fits best as a NixOS image from the same flake"), Plan S1 and S7.
  - UI §4.6.2 (the Refugium Sitting image is built by the D2 pipeline).
- **Problem.**
  - A NixOS system has no loader at `/lib64/ld-linux-x86-64.so.2` (only a stub, unless nix-ld is configured). Its X11, xkbcommon and GL libraries are not on any default `dlopen` path.
  - So the portable binary, with no RUNPATH, won't start on the image. The binary that fits is the Nix-native one, wrapped with its library path, which is exactly what G-8 says is "never shipped".
  - An S1/S7 implementer is left with two contradictory rules.
- **Fix.**
  - G-8: "Never shipped *to ordinary distros*."
  - G-15: "The Sitting image carries the Nix-native `mr-gui` (sitting feature) from the same flake, wrapped with its runtime library path, inside the image closure. G-13 and the plan's two-builder image hash (S1, S7) cover it."
  - If the portable binary is wanted there for parity, say so and add nix-ld to S1's configuration, as a plan erratum.

### I5. G-4 invents a persistent plaintext flag and a user setting that conflict with UI §10.3, UI §6 and plan S2's no-write test.

- **Where.**
  - Add. G-4 ("when the user chose software rendering … It records that previous failure in a small local flag").
  - UI §10.3 ("Everything the app stores … is one file per profile, encrypted"), UI §6 (navigation has no Settings or preferences screen), UI §4.6.2 ("No sitting writes a secret"; the sitting drive is the only writable store).
  - Plan S2 Done-when ("a test that no file is written outside the sitting drive's allowed paths").
- **Problem.**
  - The flag, and the stored "user chose software rendering" choice, are read *before* any profile is unlocked. So they can't live in the encrypted profile file, and they are an unencrypted second store that UI §10.3 doesn't allow for.
  - On the Sitting image, writing the flag anywhere outside the sitting drive fails S2's test. The addendum doesn't say where it goes.
  - The user choice implies a UI control that UI §6 doesn't have.
- **Fix.**
  - Specify the flag's location and content per platform: one non-secret byte, in the OS's per-user config dir. On the Sitting image: tmpfs only, never persisted, or an allowed path on the sitting drive that S2's allowlist names.
  - Raise an erratum to UI §10.3: "apart from a non-secret renderer flag".
  - Make "choose software rendering" a command-line flag or environment variable, not a UI control, unless the UI owner adds one.

### I6. G-1's "exactly" feature list leaves out the Slint feature needed for the native window handle that the capture-exclusion row relies on.

- **Where.**
  - Add. G-1 ("exactly `std`, `compat-1-2`, `accessibility`, `backend-winit`, `renderer-femtovg` and `renderer-software`").
  - Add. §3 row 3 ("Native window handle through Slint's winit accessor") and row 2 (IME not engaged).
  - UI §10.1 (capture exclusion; IME learning off). Plan U1.
- **Problem.**
  - In Slint 1.x, `slint::winit_030::WinitWindowAccessor` exists only with the `unstable-winit-030` feature, and `Window::window_handle()` only with `raw-window-handle-06`.
  - With G-1's exact list, U1 can't reach the HWND or NSWindow for `SetWindowDisplayAffinity` or `sharingType`. Nor can it call winit's `set_ime_allowed(false)` for the secret widget.
  - Either G-1 or the §3 table is unimplementable as written.
- **Fix.**
  - Add the needed feature to G-1, with a note: `unstable-*` features carry no semver promise, which the `=1.18.1` pin already covers, and any upgrade re-runs U1's capture and IME tests.
  - Or name `raw-window-handle-06` and use the raw handle.
  - Check that neither feature pulls in a download-at-build dependency (G-10).

### I7. The addendum doesn't say which fields use the custom widget. The UI spec's two masked passphrase fields would land on stock `TextInput`, which leaks to the accessibility tree.

- **Where.**
  - Add. §3 rows 1, 2 and 4 ("Stock `TextInput` is never used for secrets").
  - UI §10.1 (defines secrets as "seeds, BIP-39 passphrases, the hot child's words and ms1 plate strings"), UI §4.6.1 ("the two passphrase fields (profile passphrase, RPC password; masked, kept out of history)").
  - R0-1-facts I8 (stock `TextInput` exposes `accessible-value` even with `input-type: password`).
- **Problem.**
  - The profile passphrase decrypts the file that holds the hot seed (UI §10.3). The RPC password is a credential. Neither is a "secret" under UI §10.1's definition.
  - An implementer following the addendum would therefore use stock `TextInput` with `input-type: password`. Its value is then readable by any UIA/AT-SPI client and stays in an unwiped `SharedString`.
  - Whether these fields get secret treatment is the UI owner's decision, not the framework's. The addendum neither raises it nor maps it.
- **Fix.**
  - List the fields that use the custom widget: the hot-seed field, the Sitting's seed, passphrase and ms1 entry, **and** (proposed) the profile passphrase and the RPC password.
  - File a UI §10.1 erratum asking the owner to include the profile passphrase and the RPC password in "secrets", or to accept stock `TextInput` for them with the stated leak.

### I8. G-6a makes Jade conditional on the UI spec, where the plan gates it behind an off-by-default feature. Brian's Jade deferral, handed to the UI spec, is not recorded there.

- **Where.**
  - Add. G-6a ("only the `coldcard` and (if UI spec §4.3 keeps Jade) `jade` features").
  - UI §4.2 ("No other server"), UI §4.3 (Jade kept, PIN server *pending*), UI §14 items 3 and 12.
  - Plan A3a ("Jade behind a feature until §14 item 3 is decided and Jade's own entropy advisories … are checked"), Plan §8 risk 6 ("Jade stays off by default"), Plan §9 item 3.
  - R0-1-completeness I1 (Brian, 02:45: "skip Jade for now"); Add. §9 fold row (I1 "owned by the UI spec (§4.3)").
- **Problem.**
  - UI §4.3 *does* keep Jade. Read literally, G-6a therefore enables async-hwi's `jade` feature, and with it reqwest, rustls and the PIN-server POST (R0-1-facts C1), in the online release build. That contradicts plan A3a, risk 6 and UI §4.2, while §9 item 3 is undecided.
  - Separately, the 02:45 ruling that R0-1 I1 cites isn't in UI draft 21 or plan draft 7. Both still plan Jade in H0, U0 and R2. The fold table says the UI spec owns it, but the UI spec never received it.
- **Fix.**
  - G-6a: "`mr-gui` exposes a `jade` cargo feature, off by default and in every release invocation, which enables async-hwi `jade`. Plan A0d's feature-graph check (or a sibling check) fails a release build whose graph contains `reqwest` or async-hwi `jade` until plan §9 item 3 is decided."
  - Raise the 02:45 ruling to Brian, or to the UI thread, as an open question ("Is Jade in v1?"). Don't mark it as handed over.

### I9. The .deb's "udev rules" are unspecified. They must not open the RP2350 BOOTSEL ids on the online computer.

- **Where.**
  - Add. G-8 (".deb declares them"), G-16 ("The .deb … installs the udev rules"), §1 D3.
  - UI §4.4 ("Never connected to the online computer … only the offline Sitting computer ever connects to the SeedHammer"), UI D3.
  - Plan S1 ("picotool's udev rule", Sitting only), Plan A8 (BOOTSEL watcher, detection only).
- **Problem.**
  - The usual picotool and mnemonic-engrave setups install a udev rule that grants user access to `2e8a:000f`/`0003`. If the online .deb ships "the udev rules" for the project, an implementer may include it.
  - That would give a user process on the online computer write access to a SeedHammer in BOOTSEL, the very path UI §4.4 closes.
  - A8 needs only enumeration (sysfs/netlink), not device access.
- **Fix.** Add to G-16:
  - "The online .deb's udev rules cover signers only (Coldcard HID; Jade serial, if O-…/§9 item 3 enables it). They never match vendor `2e8a`. A CI test greps the packaged rules for `2e8a`."
  - "picotool's rule exists only in the Sitting image (plan S1)."

### I10. Logging and panic visibility (R0-1 I8) were "handed over" to owners that don't cover them, though the framework settings cause the silent crash.

- **Where.**
  - Add. §9 fold row (I8 "owned by UI §10 and plan A, R"), G-5 (`windows_subsystem = "windows"`), G-11 (`panic = "abort"`), G-4 (missing-library message only).
  - UI §10.1 (only "crash reporting disabled while any secret is held"). The plan has no logging or panic-hook item; a grep of both documents for "log" and "panic" finds nothing relevant.
- **Problem.**
  - With the GUI subsystem and abort-on-panic, any panic after start-up is a silent disappearance (REVIEW.md I2).
  - Nothing in the UI spec or the plan says:
    - what is logged, or where;
    - that descriptors, xpubs, addresses and amounts never reach a log;
    - that a panic hook shows a message.
  - These are framework-adjacent choices (G-5 and G-11 create the problem), so the hand-over isn't received.
- **Fix.** Either add G-21:
  - a panic hook installed before the event loop that shows a native message (`MessageBoxW` on Windows, since there is no console);
  - no secret and no wallet data in its text;
  - logging off by default, with redaction at the type level;

  or file it explicitly with the plan (A5 or U1) and the UI owner as an erratum, and correct the fold row.

### I11. Other items the fold marks "handed over" that no owner holds.

- **Where.** Add. §8 O-4 ("plan R1"), G-17 ("plan R1 before release"), §9 rows "R0-1-facts I6 → Plan A0", "R0-1-facts I11 → UI spec §4.2 owner", "C1–C3, C6 … narrowed". Plan R1, A0, A1 and A0d; UI §4.2.
- **Problem.** Each target lacks the item:
  - **O-4** (a from-source toolchain rebuild before v1.0.1): plan R1 doesn't list it.
  - **G-17** (the real-window test on distros, X11 and Wayland, and the scale factors): plan R1's Done-when has no such row.
  - **R0-1-facts I6** (cargo-deny advisories and `[bans]`, plus where the advisory DB comes from): plan A0 has a codec-copy check and no cargo-deny at all.
  - **R0-1-facts I11** (the network-specific cookie directory; the Windows datadir moved in Core 28; an unreadable cookie means the `rpcauth` path; testnet vs testnet4 vs custom signet): UI §4.2 and plan A1 cover none of it.
  - **R0-1-completeness C3's** requested CI gate, that the online graph holds no payload-writing code: A0d checks only `mr-codec`'s `sitting` feature. The S5 payload writer and picotool wrappers are not gated out of the online build.
- **Fix.** Collect these in the "Errata for the owners" list (I1), each as a FOLLOWUPS pair or a plan-thread ask, and correct the fold rows to say "asked of …, pending". Or keep them in the addendum as G-n requirements that the plan's R1 and A0 then cite.

### I12. Rebuilding a release a decade later (R0-1 I4) is in this addendum's own scope and is not addressed.

- **Where.**
  - Add. G-10, §9 fold row (I4 → "G-9").
  - UI §1 ("trust for decades"), UI D2. Plan R1 and R4.
  - R0-1-completeness I4 (source bundle, offline rebuild, store export).
- **Problem.**
  - G-10 makes builds hermetic but not durable. Every input sits on a third-party host: the `releases.nixos.org` tarball, `git+https` revs, crates.io, toolchains from static.rust-lang.org, and binaries from cache.nixos.org.
  - G-9 answers only the OS-minimum half of I4.
  - D2's claim that anyone can rebuild bit for bit, for an app opened once a decade, has nothing behind it after those hosts drift.
- **Fix.** Add G-n: "Each published release also publishes, and every builder mirrors, a source archive that rebuilds offline: the git tree, vendored crates, and a `nix flake archive` or a store export of the build closure. The Xcode SDK is excluded by licence (O-1), so macOS rebuildability depends on Apple's download staying available." Have plan R4 cite it.

---

## Minor

- **M1. The fold table is garbled.**
  - Add. §9 row "I4, I7, I13, I14, I16, I17 | G-9, G-3, G-8, G-17, §1 D3 note, G-18 to G-20, O-1" reads positionally as I7 → G-3 (fonts). But I7 is capture and accessibility, which §3 rows 3 and 4 cover. I9 (fonts) sits in the "owned by the UI spec" row although G-3 is what handles it.
  - R0-1-completeness's Minors M1–M12 and its REVIEW capture table are not accounted for. Still live: M2 `SOURCE_DATE_EPOCH`; M3 no GUI elevation; M8 the anecdote; M11 attestations private until the FOSS release; and the mockup look comparison signed off by Brian.
  - The "Minors hand-off" for R0-1-facts is not defined. Several facts Minors still apply: tier 2 for `x86_64-apple-darwin` (M8 here), AboutSlint opening a URL (M9), the testing backend pinned `=1.18.1`, goldens per platform (M12), the NSIS `SOURCE_DATE_EPOCH` patch, `LC_ALL=C` for tar, and 460-day certificates.
  - **Fix:** one row per finding, and list which Minors stay live and where they go.
- **M2. G-1's cross-reference is wrong.** "re-runs the G-11 reproducibility gate" should read G-13. G-11 is build settings.
- **M3. G-2 overclaims.** It says the app "loads nothing from disk … to draw itself", yet G-8 links `libfontconfig`, which Slint uses for system font fallback.
  - **Fix:** turn system font fallback off (for example, no fontconfig, embedded fonts only), or reword G-2 to "every glyph Refugium's own text needs is embedded; fallback may read system fonts".
- **M4. The capture-exclusion row is incomplete.**
  - UI §10.1 requires that "The screen says what holds on this system" on every platform. The U1 test checks the stated limit on Linux only, but macOS ("some capture tools ignore") needs its caveat too.
  - `WDA_EXCLUDEFROMCAPTURE` needs Windows 10 version 2004 or later. G-9's "Windows 10" floor should name the build, or the screen should state the fallback.
- **M5. U1 and U-lane checks the addendum doesn't map.**
  - UI §5.5 and plan lane U's Done-when (contrast 4.5:1 and 3:1, 44 px targets): Add. §3's §5.5 row doesn't map these, and G-18 to G-20 name no mechanism.
  - UI §6's narrow-window layout (sidebar and step rail stacked) isn't among G-18's "fixed sizes".
  - G-18 says "key screens" where plan lane U requires checks "per screen".
- **M6. Stripping vs the A0d marker check.** G-11 (`strip = true`) and G-12 (`--strip-all`) produce stripped release binaries. Plan A0d checks M0d's marker "on the exact release invocations … (unstripped)".
  - **Fix:** say that A0d's marker check runs on the release invocation with `strip = false` and otherwise identical settings, or by a byte-content scan that survives stripping.
- **M7. Pending choices are written as decided.**
  - G-16's Linux formats are listed as requirements while O-6 (D3, UI D3 *pending*) is open. Mark them as the plan §9 item 11 default.
  - G-4's "user chose software rendering" has no owner decision behind it (see I5).
  - §6 signing should say the attestations and signatures repo stay private until the FOSS release (R0-1 M11).
- **M8. Platform facts and the OS floor.**
  - G-9's "Rust 1.92's tier-1 targets allow … macOS 11" is wrong for the x86_64 slice: `x86_64-apple-darwin` is Tier 2 (10.12+) (R0-1-facts Minor 3). Say so, because the universal binary includes it.
  - G-17's "oldest macOS actually supported" has no test machine if O-1 picks 11: the 2017 Mac stops at 13.
  - G-17 names no Windows 10 smoke test (R0-1-facts I7).
  - These OS floors are a decade-long support promise (R0-1 I4: "record the decision"). Suggest the minimums go to Brian with O-1, rather than "this thread".
- **M9. The licence's AboutSlint route doesn't fit the UI spec.**
  - Under §1's licence note, option (a), `AboutSlint` in an About screen, needs a screen that UI §6 doesn't have.
  - `AboutSlint` also opens `https://slint.dev` in the browser when clicked (R0-1-facts Minor 4), against UI §4.2 "No other server", and on the Sitting image.
  - **Fix:** state that the royalty-free licence would use option (b), the download-page badge, unless the UI owner adds an About screen without the link.
  - Also ask, as part of O-5, whether the dedicated Sitting image counts as an "embedded system" under the royalty-free licence's exclusions.
- **M10. The Sitting image's accessibility bus.** G-15 relies on AccessKit's AT-SPI bridge in an Xorg kiosk (plan S1). That needs `at-spi2-core`'s bus launched in the kiosk session, with toolkit accessibility enabled.
  - **Fix:** cite it as an S1 configuration item, so S1's re-check after G tests the real path.
- **M11. `SOURCE_DATE_EPOCH` is still ambiguous** (R0-1 M2). G-11 says "a fixed `SOURCE_DATE_EPOCH` (the spike uses 1)". G-16 then stamps tarball, .deb and AppImage mtimes in 1970.
  - **Fix:** pick one, such as the release tag's commit time, and state it.
- **M12. The test harness is underspecified.**
  - G-19 should pin `i-slint-backend-testing` as a dev-dependency `=1.18.1` and not use it for layout (R0-1-facts Minor 5).
  - G-20 names no mechanism for the AccessKit dump: a walk of Slint's properties, or a real AT-SPI/UIA dump. Only the latter shows what the bridge exports, which is what row 4 of the §3 table must prove.
  - G-18's goldens should be declared a Linux reference. macOS and aarch64 libm may differ (R0-1-facts Minor 6).
- **M13. The U1 memory-scan test needs another exception.** In the §3 table, row 1, the test should also allow A5's locked arena: after unlock the hot seed is legitimately held there for signing (plan A5, UI §4.6.1). Otherwise the test is unsatisfiable on the online app.
- **M14. A0's toolchain number is never stated.** Plan A0 says "the toolchain number is fixed after G". The addendum pins it only indirectly ("Rust is pinned exactly by `rust-toolchain.toml`"; "Rust 1.92" appears in G-9).
  - **Fix:** state the exact version (1.92.x) in G-10 so A0 can cite it.
- **M15. Architecture scope is decided silently.** Add. G-8 and G-16 ship x86_64 only on Linux and Windows. UI D1 says only "Linux, macOS and Windows".
  - **Fix:** state the architectures as a scope choice: no Linux aarch64, no Windows on Arm. Ask Brian if he hasn't ruled.

---

## Nit

- **N1.** The thread name differs. The addendum has "Desktop app framework and reproducible builds"; UI §4.5 has "App framework and reproducible builds".
- **N2.** G-6a (a dependency rule) and G-7 (a mobile note, not a requirement) sit in §3, the widget map, and G-6a breaks the G-n sequence. Move G-6a to §2 or §4 as a full number, and mark G-7 as a note.
- **N3.** §1 doesn't cite O-5 or O-6 for the licence and D3 items it calls open. "UI spec D2/D3" should be "D3".
- **N4.** G-10 still carries the proxy anecdote ("`github:` inputs failed through the cloud proxy") inside a requirement (R0-1 M8). Make it a footnote.

---

C/I/M/N: 1/12/15/4
