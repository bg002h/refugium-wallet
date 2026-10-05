# R0-1 review: SPEC_desktop_app.md (DRAFT r1): completeness, consistency, funds safety

Reviewer: independent adversarial subagent, 2026-10-05. Lens: completeness, consistency and funds safety.
Spec under review: `/mnt/project-files/desktop-app/SPEC_desktop_app.md` (357 lines, DA-1..DA-40, Q-A1..Q-A9).

**Sources read:** the spec in full; `spike/REVIEW.md` and `spike/REPRO-REPORT.md` in full; `ui-brainstorm/IDEAS.md`; `ui-brainstorm/SPEC_ui_refugium_wallet.md` (an early UI-spec draft; the green draft 21 lives in `bg002h/refugium-wallet`, which I can't see); memory `MEMORY.md`, `refugium-desktop-framework.md`, `refugium-ui-brainstorm.md`, and grep passes over `refugium-m15-signet-rehearsal.md`, `refugium-spec-thread-status.md` and the build-status and rulings files.

**Limitation:** I could read only §1 and the start of §2 of `RECOMMENDATION.md`. A tool-permission denial blocked the rest, and I did not try to get around it. So I checked the spec against RECOMMENDATION.md only through what the spec, REVIEW.md and memory say about it.

**Tally: 6 Critical, 17 Important, 12 Minor.**

---

## Critical

### C1. Repository, crate and binary names contradict Brian's decisions, and the spec doesn't fit the existing green build plan

- **Location:** §3.1 (the "app lives in `bg002h/mnemonic-refugium`" paragraph, the `refugium-app` row), DA-4, Q-A9, and §13 Milestones.
- **Problem:**
  - Memory records Brian's 2026-10-04 decisions:
    - The GUI is **`mr-gui`** (UI spec D8, "Binary and crate: `mr-gui`").
    - It lives in the **private repo `bg002h/refugium-wallet`**. Brian created that repo, and UI-spec open question 1 is closed on it.
  - A green build plan already exists: `refugium-wallet/design/IMPLEMENTATION_PLAN_mr_gui_v1.md`, draft 7 at f929084. It is framework-neutral, has a **framework gate G** before the screen phases, and has lanes M/E/F/A/S/U/R, H0, S7 "Sitting release" and so on.
  - The spec instead:
    - puts a crate named `refugium-app` into `mnemonic-refugium`;
    - says "this session cannot see that repo";
    - defines its own milestones D0–D5. D2 ("Read-only dashboard") and D3 ("Create wizard Steps I to VII") duplicate the plan's U lanes and could contradict them.
- **Why it matters:** a plan written from this spec would put code in the wrong repo under the wrong name. It would also fork the delivery schedule away from a plan that already passed six review rounds. As written, the spec can't serve as the basis for a plan.
- **Fix:**
  - Rewrite §3.1's intro: "The app is the `mr-gui` binary in the private repo `bg002h/refugium-wallet` (UI spec D8, §3). It depends on the library crates of `bg002h/mnemonic-refugium` (the `mr` library behind `mr-cli`), `md-codec` and the mk/ms codecs, pinned by git rev in `Cargo.lock`. Moving library code between repos is the build thread's decision (Q-A9)."
  - Rename `refugium-app` to `mr-gui` throughout.
  - Add a "Relationship to the build plan" subsection under §13: "`IMPLEMENTATION_PLAN_mr_gui_v1.md` owns sequencing. This spec supplies the requirements that the plan's gate G and its build/release lanes must meet. D0, D1 and D4 become inputs to gate G and to the release lane. D2, D3 and D5 are deleted here, or reduced to 'the plan's U lanes MUST satisfy DA-x'."
  - Q-A9 also has to say how cross-repo library pinning works when the libs and the app live in different repos. That affects DA-5 and reproducibility.

### C2. DA-11's seed model contradicts Brian's rulings, and the one seed the app does hold has no storage requirement

- **Location:** DA-7, DA-11.
- **Problem:** Brian ruled on 2026-10-04 at 22:31, 22:32, 22:34, 22:56 and 2026-10-05 00:39:
  - The app is **seed-free by default**, and seeds are made on hardware wallets.
  - The seed steps (making and checking ms1 plates, deriving the hot child, recovery from plates) run in a separate **offline Sitting**, on a **separate offline computer** or on the SeedHammer fork.
  - The online app may hold **exactly one seed**: the hot wallet's BIP-85 child, typed in once and **kept for all setups** (spec-thread memory: "app keeps one hot child for every setup, UI spec §4.6.1").

  DA-11 says seed material is in memory "while Create mints or checks seeds, or while a software signing step … is running". That has the online app minting and checking cold seeds, which Brian ruled out. It also says nothing about the persisted hot seed. Meanwhile DA-7 says the wallet file "MUST NOT contain seeds … or anything that can spend". The hot seed has to be stored somewhere, and the spec never says where, how it is encrypted at rest, or how it is unlocked.
- **Why it matters:** this is the only spend-capable secret on the online machine. Leaving its custody unspecified is a direct funds risk. And the wrong DA-11 wording would let a plan build cold-seed minting into the online app.
- **Fix:** replace DA-11's first bullet with:
  - "**DA-11a** The online app never generates, imports, displays or checks a cold seed. Those steps run only in the offline Sitting (UI spec; D17), which is a separate release (see DA-new-Sitting)."
  - "**DA-11b** The only secret the online app holds is the hot wallet's BIP-85 child seed (UI spec §4.6.1). It is stored [in a separate file / OS keystore: decision Q-A10], encrypted at rest with a key derived from a user passphrase by [Argon2id, parameters pinned]. It is decrypted only for a signing step and wiped afterwards. It MUST NOT be in the wallet file (DA-7). Its loss MUST be recoverable from the creator's cold seed via the Sitting."
  - Add Q-A10: "Hot-seed storage and unlock: separate encrypted file vs OS keychain; passphrase policy; relationship to `IDEA_deniable_wallet_file.md`." Owner: Brian, UI thread.

### C3. SeedHammer I/O from the online app contradicts the custody rule, and DA-24 calls a decided transport "unknown"

- **Location:** §3.1 (the `refugium-engrave` row, linked into the app), DA-6 ("engraving"), DA-24, Q-A4.
- **Problem:**
  - Memory, 2026-10-04 23:21, 23:47, R7-C1, and 2026-10-05 00:39:
    - The SeedHammer II gets data over USB in the mnemonic-engrave **systemwide container**, as UF2 in BOOTSEL.
    - **Only the OFFLINE Sitting computer ever connects the SeedHammer. It never connects to the online computer**, because BOOTSEL lets a host burn a boot key.
    - SH2 is read-only. Its payload is overwritten by a wipe payload after engraving.
  - The spec instead:
    - links `refugium-engrave` into the online app;
    - lists engraving as an online-app worker task (DA-6);
    - says the app "MUST verify each plate after engraving by reading it back", though SH2 can't be read back. Verification is by camera scan or typing (UI spec step V).
    - files the transport as Q-A4 "not yet known".
- **Why it matters:** if the online app talks to the engraver, a compromised online host could re-key the engraver, and that device later handles every seed. That is a funds-loss path the owner explicitly closed.
- **Fix:**
  - Replace DA-24 with: "**DA-24** The online app MUST NOT open any connection to a SeedHammer, and MUST NOT link code that can write UF2/BOOTSEL payloads. Engraving, the systemwide container (mnemonic-engrave `SPEC_systemwide_payloads.md`) and the wipe payload belong to the Sitting release. Plate verification (UI spec step V) is by camera scan or typed entry, on the computer the UI spec names."
  - Move `refugium-engrave` to a Sitting-only binary.
  - Add a CI check that `mr-gui`'s dependency graph does not contain it (`cargo tree -e normal` gate).
  - Close Q-A4, or narrow it to "plate read-back input method (camera/QR) on each platform".

### C4. There is no threat model, so §4 "Security model" can't be checked as complete

- **Location:** §4.
- **Problem:** §4 lists controls (no webview, network allowlist, zeroize, cargo-deny), but it never says:
  - which adversaries the controls are meant to defeat;
  - what is trusted (host OS? Core node? the signer screen?);
  - which loss scenarios are in or out of scope.

  Without that, gaps can't be found systematically. Several are listed under C5, I6–I10 and I12.
- **Why it matters:** this app handles real mainnet funds for decades. A reviewer or planner can't tell whether, for example, a malware-infected online host is in scope. It must be: that is the whole reason signers exist.
- **Fix:** add §4.0 "Threat model".
  - **Assets:**
    - spend authority (cold seeds on signers and plates; the hot seed in the app);
    - wallet privacy (descriptors, xpubs, labels);
    - integrity of deadlines (epoch moves);
    - integrity of the release binary.
  - **Adversaries:**
    - (A1) malware on the online computer, including clipboard and screen readers, other processes on the same user session, and AT-SPI/UIA clients;
    - (A2) a lying or stale Bitcoin Core node or RPC endpoint;
    - (A3) a network observer between the app and a remote node;
    - (A4) a compromised build input or toolchain;
    - (A5) a compromised release-signing key or download mirror;
    - (A6) physical access to a powered-off computer (disk, swap, crash dumps);
    - (A7) a malicious USB device posing as a signer.
  - **Trust anchors:**
    - Signer screens are the only trusted display for addresses and transactions.
    - Plates are the root of recovery.
    - The online host is assumed possibly compromised for confidentiality but must not be able to redirect funds without the user seeing it on a signer screen.
  - **Out of scope:** state-level hardware implants, $5-wrench attacks, and anything already covered by the mr1 spec.
  - Then map each DA-9..DA-15 control to the adversary it serves.

### C5. Nothing guards against a stale or lying node showing wrong deadlines or balances

- **Location:** DA-22, §5/§7. Partly covered by the UI spec's "Amounts and dates are never invented: before the node is synced the dashboard says so".
- **Problem:**
  - Refugium's safety depends on moving coins before an `after()` deadline or `older()` wait opens a heir or co-signer path. The dashboard's "which epochs are funded" and "Move soon" come entirely from the node's tip height, its UTXO set and its clock.
  - DA-22 checks only `chain`. It does not require any of these:
    - refusing to show deadlines while `initialblockdownload` is true, or while `verificationprogress` is low;
    - comparing the tip's `mediantime` and `time` to the local clock, and warning past a bound (say, tip older than 2 hours);
    - handling pruned nodes, where `scantxoutset` works but rescans need blocks;
    - warning about a non-loopback endpoint as an integrity problem, not only a privacy one;
    - treating a node it has never seen as untrusted.
  - A stale node, which is likely when a node is started after ten years idle, would show "safe" for an epoch that is already open to heirs.
- **Why it matters:** a wrong "safe until" display can lead the creator to skip a move. Co-signers or heirs then gain the ability to spend, and that is a funds-loss path.
- **Fix:** add to DA-22:
  - "It MUST NOT show any balance, funded state, deadline or 'safe until' while the node reports `initialblockdownload=true`, while the headers and blocks counts differ, or while the tip block time is more than [2 h] behind the system clock. In that state it MUST show 'Node not synced: numbers hidden' with the node's progress."
  - "When the system clock and the tip disagree by more than [N hours] in either direction, it MUST warn and name both."
  - "Deadline arithmetic (height vs. time `after()`, `older()` in blocks) MUST come from library functions tested against regtest (DA-38). The view model MUST NOT recompute it."
  - "On a pruned node, it MUST say which scans are impossible rather than showing zero."

### C6. The offline Sitting release, a hard owner requirement, is not covered by the build and reproducibility requirements

- **Location:** whole spec. §1 Goals and §8 cover only the online app.
- **Problem:**
  - Brian requires that seed steps run on a **separate offline computer**, from a Sitting image or live USB (D17, 2026-10-05 00:39). On that image:
    - network hardware with a bound driver refuses to run ("Driverless is safe", 01:55);
    - T2 Macs are not supported (01:55).
  - The build plan has an "S7 Sitting release".
  - This spec, titled "how the app is built, structured, secured, packaged, signed and released", never mentions the Sitting binary or image. It doesn't say:
    - whether the Sitting binary or image is built by the same flake;
    - whether it falls under DA-29/DA-31 reproducibility and multi-builder signing;
    - how it is packaged (an ISO? a live-USB image?) or verified;
    - which platforms it runs on.
  - Brian's "deterministic builds on all platforms" applies to the binary that touches seeds above all.
- **Why it matters:** the artifact that handles every cold seed is the one with no build, provenance or verification requirements. That breaks a stated owner requirement, and it is the highest-value supply-chain target.
- **Fix:** add §8a "Sitting release":
  - "**DA-41** The offline Sitting (binary and, if shipped, bootable image) is built by the same flake, under DA-21, DA-26..DA-29 and DA-31. Its artifacts are listed in the same signed `SHA256SUMS`."
  - "**DA-42** The Sitting binary refuses to run when any network driver is bound or any non-loopback interface exists (ruling 2026-10-05 01:55; no override). It contains no RPC client code (`cargo tree` gate)."
  - "**DA-43** Supported Sitting hardware and OS (T2 Macs excluded, ruling 01:55) are listed in the release notes."
  - If the build plan already owns this, say so explicitly in §1's scope note, and list DA-21..DA-34 as applying to it.

---

## Important

### I1. DA-23 and DA-25 include Jade, but Brian has deferred Jade

- **Location:** §3.1 (`refugium-signers` "Coldcard and Jade"), DA-23, DA-25 (Jade rules, `dialout`).
- **Problem:**
  - Brian, 2026-10-05 02:45: "skip Jade for now; support for his other hardware wallets comes later." He also skipped Coldcard Q.
  - Jade also needs **internet access to a PIN server** (M15 memory), which DA-10's network allowlist forbids. The plan's §9 lists "Jade PIN server" as an undecided item.
- **Fix:**
  - "v1.0 signers: Coldcard Mk4/Mk5 on EDGE firmware ≥ 6.6.1X (the M15-proven set). Jade and Coldcard Q are deferred (Brian, 2026-10-05). Adding a signer that needs network access (Jade PIN server) requires amending DA-10."
  - Move the Jade udev and `dialout` text into a "when Jade is added" note.

### I2. Name-aware Coldcard signing through async-hwi is assumed, not verified

- **Location:** DA-23, the §3.1 `refugium-signers` row.
- **Problem:**
  - M15 found two things:
    - Coldcard USB signing picks the first matching registered wallet unless the `stxn` command carries the wallet name;
    - HWI 3.2.0 does not send the name. The rehearsal needed a custom `cc_named_sign.py`.
  - The spec says it will be "wrapping Wizardsardine's `async-hwi` … including name-aware registration and signing". Whether async-hwi sends the wallet name in `stxn` is an external fact, and the spec doesn't verify it against async-hwi's source.
- **Why it matters:** with the wrong wallet selected, signing fails with "spk mismatch", or signs under the wrong name. Members with the same keys on the same chains are indistinguishable over USB.
- **Fix:**
  - Add Q-A11: "Does async-hwi's Coldcard path send the wallet name in `stxn`? If not: upstream patch, or a local fork pinned by rev, and the BSD-3 notice."
  - Add to DA-23: "Signing a multi-member card over USB MUST name the wallet. A signer path that cannot name it MUST refuse and direct the user to the device-menu 'Sign PSBT' route."

### I3. Addresses aren't required to be verified on the signer, and PSBT checks have no content

- **Location:** DA-4 (it mentions "PSBT construction and checks" only), DA-15, §7.
- **Problem:**
  - No DA requirement says:
    - every receive address MUST be offered for display on a signer before first use (the UI spec says "offered"; this spec owns the security model);
    - a send MUST be checked against the signer's screen;
    - the app MUST check that change outputs belong to the same member descriptor before showing "change";
    - fee caps apply (absolute and as a percentage);
    - every PSBT input must carry the full derivation and the witness UTXO;
    - a PSBT coming back from a signer must be compared with the one that was sent, apart from the signatures.
  - DA-15 is only a SHOULD, and it does nothing about clipboard hijacking on paste.
- **Fix:**
  - Add DA-15a: "The app MUST treat a signer screen as the only trusted display. It MUST offer 'Show on signer' for every receive address and record whether the user did so."
  - Add DA-15b: "Before passing a PSBT to a signer, it MUST check, using library functions shared with `mr-cli`:
    - change outputs derive from the spending member's descriptor;
    - total fee ≤ [cap], with an explicit override;
    - each input has its UTXO and full origin.
    On return, it MUST check that the unsigned transaction is unchanged."
  - Change DA-15 to: "When the user pastes a destination address, the app MUST show it in full, grouped into 4-character chunks, and tell the user to compare it with the source and with the signer's screen. When it copies, it MUST read the clipboard back and warn on a mismatch."
  - If these rules live in the mr1 or UI spec, cite the section instead. Right now nobody owns them.

### I4. Opening the app after ten years: OS support, Core RPC drift and toolchain longevity are not addressed

- **Location:** §1 (once a decade), §2, DA-22, DA-26.
- **Problem:** the owner says the app is opened about once a decade. The spec says nothing about:
  - **OS drift:**
    - Windows 10 left support on 2025-10-14, so the spec's minimum is already unsupported.
    - macOS 11 is unsupported by Apple.
    - Apple is phasing out Rosetta, which matters once x86_64 slices are all an old Mac can run.
    - glibc 2.28 distros are past end of life.
    - Over a decade the binary may stop running at all.
  - **Core RPC drift:** `scantxoutset`, `importdescriptors` and cookie-auth behaviour may change. "Works with Core's minimum supported version" says nothing about the maximum.
  - **Long-term rebuildability:**
    - `releases.nixos.org` tarballs, crates.io, the `git+https` inputs, `static.rust-lang.org` toolchain binaries and the Xcode download behind an Apple ID could all be gone by then.
    - The REPRO report notes the Windows fix "relies on rustc internals", so the toolchain can't simply be upgraded later.
  - **App age warning:** a ten-year-old binary should say how old it is.
- **Fix:** add §7a "Longevity".
  - "**DA-44** Each release MUST publish a source bundle that rebuilds offline: the git tree, the vendored crates, and a Nix store export (`nix-store --export` of the build closure, or `nix flake archive` output plus a substitute cache). It is mirrored by every builder (DA-31), so a rebuild in 10+ years does not depend on any third-party host. (The macOS SDK is excluded by licence; see Q-A12.)"
  - "**DA-45** On start, the app shows its build date. If that is more than [2] years ago, it advises checking for a newer verified release, without fetching anything (DA-14)."
  - "**DA-46** The app MUST report the node's version and refuse, with a named reason, any RPC whose response shape it does not recognise, rather than misparsing it. The CLI remains the documented fallback (DA-8)."
  - "**DA-47** Every release's recovery manual says how to recover with `mr-cli` alone and with a current Bitcoin Core alone (descriptors from the plates)."
  - Re-examine the §2 minimums against the vendors' support dates, and record the decision.

### I5. The wallet file has no integrity, backup, migration or loss-impact requirements

- **Location:** DA-7, DA-8.
- **Problem:**
  - DA-8 says "versioned and documented", but nothing covers:
    - **atomic writes** (temp file, fsync, rename);
    - **a backup copy kept on each write**;
    - **a forward-compatibility policy:** newer apps read every older version forever, and an older app refuses a newer file with a clear message and never rewrites it;
    - **migration:** never in place without keeping the original;
    - a **single-instance lock**, so two app instances or app plus CLI can't write at once;
    - **what is lost if the file is lost:** labels, signer registration state, "Kept at" notes, possibly epoch history;
    - whether everything else can be rebuilt from the plates.
  - The once-a-decade user is the most likely to have lost or corrupted the file.
- **Fix:**
  - "**DA-8a** Writes are atomic (temp, fsync, rename), and the previous version is kept as `<name>.bak`."
  - "**DA-8b** Every app version MUST read every earlier file version. A file with a newer version is opened read-only with a warning. Migration writes a new file and keeps the old one."
  - "**DA-8c** One process may hold the file open for writing, enforced by an OS file lock shared with `mr-cli`."
  - "**DA-8d** The spec lists which fields can be rebuilt from plates and node, and which cannot (labels, 'Kept at'). The app prompts the user to export a backup of the latter after every change."
  - Plus a test: a fuzzed or truncated file never panics and is never silently overwritten.

### I6. Memory hygiene: zeroize alone can't deliver DA-11's promise

- **Location:** DA-11.
- **Problem:** "held in `zeroize` types and wiped" doesn't cover copies of a typed seed (the hot seed per C2, or seeds in the Sitting) made by:
  - Slint `SharedString` and `TextInput` internals and undo buffers;
  - IME and compose buffers;
  - AccessKit node values;
  - winit event strings;
  - allocator reuse;
  - swap and hibernation files;
  - core dumps and Windows Error Reporting minidumps.

  "MUST NEVER be written to disk … crash reports" can't be guaranteed under swap or hibernation, and isn't testable as written.
- **Fix:**
  - "**DA-11c** While seed material is in memory, the process disables core dumps (`prctl(PR_SET_DUMPABLE,0)` and `RLIMIT_CORE=0` on Linux; WER excluded via `WerAddExcludedApplication` or `SetErrorMode` on Windows; `RLIMIT_CORE` on macOS). It `mlock`s the zeroize buffers where the OS allows, and states the residual risk (UI toolkit string copies, swap, hibernation) in the user documentation."
  - "Seed entry uses a dedicated input widget that stores words in a zeroizing buffer, not `TextInput`, if Slint permits. Otherwise this is a known limitation recorded in the threat model."
  - Testability: "A test dumps process memory after a sitting (Linux `/proc/self/mem` or gcore under a test flag) and asserts the test seed's words are absent." Or state openly that this can't be tested.

### I7. Screen capture and the accessibility tree can leak secrets; DA-11 covers only half of this

- **Location:** DA-11, last bullet; Q-A1.
- **Problem:**
  - There is no requirement to exclude secret-bearing windows from screen capture or sharing:
    - Windows `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`;
    - macOS `NSWindow.sharingType = .none`;
    - Wayland has no general API; X11 has none at all.
  - On Linux, AT-SPI exposes the accessibility tree to **every process in the session over D-Bus**, so hiding the "value" matters most there.
  - Q-A1 is framed only as an accessibility trade-off, not as a confidentiality one.
- **Fix:**
  - "**DA-11d** Windows that show secret material request capture exclusion where the platform offers it. Where it doesn't (X11, Wayland), the screen warns 'other programs on this computer can see this screen'."
  - Reword Q-A1: "Any assistive-technology client can read the accessibility tree (on Linux, any process in the session). Options: no value exposed; value exposed only on explicit 'read word n aloud'; …"

### I8. Logging and crash handling are undefined

- **Location:** DA-10, DA-11, DA-17; REVIEW I2 (`.expect()` in main).
- **Problem:**
  - "No crash upload" is stated, but local behaviour isn't. With `panic = "abort"` (DA-27) and the Windows GUI subsystem (DA-17), a panic is a **silent disappearance**. REVIEW I2 called this out.
  - Nothing says what is logged, where, at what level, or with what retention.
  - Descriptors, xpubs, addresses and amounts in a log file are a full privacy leak of the wallet history. They never expire, and they end up in bug reports.
- **Fix:**
  - "**DA-48** Logging: off by default. When enabled, logs go only to a user-chosen file and contain no seeds, xpubs, descriptors, addresses, amounts or labels (redacted at the type level by a `Redacted<T>` wrapper whose `Debug`/`Display` prints `[redacted]`). Log level and location are shown in Settings."
  - "**DA-49** A panic hook (installed before the event loop) shows a native message box with the error class and the version, writes nothing secret, and asks the user to restart. Production code uses no `unwrap`/`expect` outside tests (clippy `unwrap_used`/`expect_used` deny in `mr-gui` and the libs)."
  - "Missing runtime libraries (REVIEW I1, C1) produce a readable message naming the package, not a panic."

### I9. Seed languages and fonts: the embedded fonts can't show every seed language Brian admitted

- **Location:** DA-19, §1 non-goals.
- **Problem:**
  - Memory: "Non-English seeds: never translated (`--seed-language` / `--accept-seed-language`)", and spec PR 38 adds kit notes for `--seed-language`. So non-English BIP-39 seeds exist in the system.
  - The app may show seed words (hot seed entry, Sitting), plate strings and kit notes. IBM Plex Sans/Mono and Cinzel do not cover Japanese, Chinese or Korean, and DA-10 forbids fetching system fonts at run time.
  - Japanese BIP-39 also uses the ideographic space (U+3000) and needs NFKD handling.
  - Nothing says whether the UI itself is localised (English only for v1?), and no IME support is required.
- **Fix:**
  - "**DA-19a** v1.0 UI language: English only (localisation is a non-goal for v1; strings are kept in one table so they can be translated later)."
  - "**DA-19b** Seed-word display and entry support exactly the BIP-39 languages the mr1 spec accepts. Either the build embeds a pinned OFL/Apache font that covers them (e.g. Noto Sans CJK subset, pinned hash), or the app refuses seed entry in a language it can't render, citing `--seed-language`."
  - "Input normalises to NFKD per BIP-39. A test covers every admitted wordlist round-tripping through the entry widget."
  - Check the IME behaviour of the Slint text input on all three platforms.

### I10. Network selection and mainnet vs. test networks are underspecified

- **Location:** DA-22, DA-38.
- **Problem:**
  - DA-22 refuses a mismatch, but nothing says:
    - which networks the app supports (mainnet, signet, testnet4, regtest; the build defaults to `--network main`);
    - how a wallet's network is chosen and recorded;
    - whether non-mainnet modes are **visibly marked** on every screen;
    - whether a mainnet wallet file can ever be opened against a test node or the reverse.
  - Memory also notes that addresses given without a network now ask for one (spec PR 35).
  - A tester moving from signet rehearsals to mainnet, or the reverse, needs an unmistakable visual mode.
- **Fix:** "**DA-22a** Supported networks: mainnet, signet, testnet4, regtest. The network is fixed in the wallet file at creation. Any non-mainnet session shows a persistent coloured banner naming the network (not amber, which is reserved for action). Mainnet shows no banner. Address entry rejects addresses of another network with the network named."

### I11. Build-tool supply chain: reproducibility across builders sharing one Nix substituter doesn't detect a compromised compiler

- **Location:** DA-26, DA-29, DA-31.
- **Problem:**
  - REVIEW.md says: "A and B shared one Nix store, so the toolchain binaries were the same bytes".
  - The flake fetches prebuilt binaries from `cache.nixos.org` (mingw gcc 16.2, among others), and rust-overlay fetches prebuilt rustc from `static.rust-lang.org`.
  - Two builders that both substitute from those caches only reproduce each other. A compromised substitute or toolchain binary would match on both.
  - Bitcoin Core's Guix approach answers this with a full-source bootstrap. The spec doesn't state the trust roots it accepts.
  - Also, DA-31's first builder is 13764k. That machine is also the dev box and hosts the self-hosted CI runners, so it is a single point of compromise.
- **Fix:**
  - "**DA-31a** At least one builder per release builds with `--option substitute false` (everything from source above the Nix bootstrap seed), or the spec explicitly accepts `cache.nixos.org` and `static.rust-lang.org` as trust roots and says so in the release notes."
  - "**DA-31b** The two builders MUST NOT share a Nix store, an operating-system install or an administrator account. The CI runner on 13764k is not a builder."
  - Add Q-A13: "Full-source bootstrap (Guix-style) before FOSS release?"

### I12. Release verification and signing keys over the decade, including for heirs

- **Location:** DA-34, DA-35.
- **Problem:**
  - Release-signing keys (PGP/minisign per builder) have no:
    - publication anchor;
    - rotation or expiry policy;
    - link to the physical kits.
  - An heir, or the creator in ten years, needs to know which keys to trust **without trusting the download site**.
  - DA-34's "the About screen shows … the hash of its binary" can be faked by a malicious binary, and a user might take it as verification.
- **Fix:**
  - "**DA-35a** Builder key fingerprints are committed to the repo, printed in the recovery manual, and printed on every kit sheet the app generates. Key rotation is announced by a statement signed with the old key."
  - Change DA-34's last bullet to: "The About screen shows version and commit for support. It MUST say that self-reported hashes are not a verification and point to the verification guide."

### I13. Linux portability is claimed down to glibc 2.28 but has only been tested on Ubuntu 24.04; the AppImage library policy is undefined

- **Location:** §2 table, DA-1, DA-2, §9 AppImage row.
- **Problem:**
  - REVIEW I1 found that the portable binary **panics** on a stock Ubuntu 24.04 desktop without `libxkbcommon-x11-0`/`libxcb-xkb1`. Its "Not verified" list includes older distros, Wayland sessions and NVIDIA.
  - DA-2 only "documents" the libraries.
  - It doesn't say:
    - whether the AppImage **bundles** these libraries (the normal AppImage practice);
    - whether the `.deb` declares them as `Depends:`;
    - whether CI runs the binary on the oldest claimed distro.
  - Debian 10 and Ubuntu 18.10 are also long past end of life, so naming them as the floor reads as a support promise.
- **Fix:**
  - "**DA-2a** The `.deb` declares every `dlopen`ed library in `Depends:`. The AppImage bundles libxkbcommon(-x11) and libxcb-xkb (pinned from nixpkgs, built against glibc ≤ 2.28) and relies on the host only for libGL/EGL, libX11/Wayland and fontconfig."
  - "**DA-2b** CI smoke-opens a real window (Xvfb and a headless Wayland compositor such as `weston --backend=headless`) in containers for the oldest claimed distro (RHEL 8 / Rocky 8 or Debian 10) and for current Ubuntu and Fedora."
  - Put that in DA-36's Linux VM list.
  - Restate §2's floor as "glibc 2.28 ABI floor; supported distros are those still in vendor support".

### I14. Flatpak and Snap: the owner asked for them to be explored, but the spec has no justified decision

- **Location:** §9 Linux row ("Flathub later (optional); no Snap").
- **Problem:**
  - Brian asked to "explore Flatpak/AppImage/Snap". The spec states the outcome without reasons. The reasons are presumably in RECOMMENDATION.md, which I couldn't fully read.
  - Flatpak also has a funds-relevant constraint: USB HID access for Coldcard needs `--device=all`, which weakens the sandbox. Builds on Flathub's infrastructure are not covered by DA-29/DA-31.
- **Fix:** add a §9 note: "Snap: not shipped because [reason from RECOMMENDATION §x]. Flatpak: deferred because Flathub builds are outside DA-29/DA-31 and signer access needs `--device=all`. Revisit after v1.0." Cite the RECOMMENDATION section.

### I15. Hardware I/O beyond USB isn't covered: camera, QR, SD-card PSBT files, printing and exports

- **Location:** §7, DA-10.
- **Problem:**
  - The UI spec's step V reads plates back "camera or typed".
  - Signers are used "over USB, SD card or QR" (early UI spec §4), and M15 used Coldcard virtual-disk import.
  - IDEAS has printable kit pages.
  - The spec has no requirements for:
    - camera access, with its platform permissions and the macOS hardened-runtime camera entitlement (affects DA-33 signing);
    - QR decoding as an attack surface: a malformed QR must not panic the parser; this needs fuzzing;
    - file exports (PSBT, wallet-file backup, PDF kit sheets), which hold descriptors and may land in cloud-synced folders;
    - printing, where network printers and spoolers keep copies.
- **Fix:**
  - "**DA-50** Camera/QR: the decoder is a pinned pure-Rust crate, fuzzed in CI. The macOS bundle declares `NSCameraUsageDescription` and the hardened-runtime camera entitlement."
  - "**DA-51** Every export (PSBT file, backup, kit PDF) shows what it contains and its privacy class before writing. It is never written to a default cloud-synced location without a warning. Printing warns that printers and spoolers may keep copies."
  - If any of this is Sitting-only, say so.

### I16. Requirements that can't be tested as written

- **Location:** DA-5, DA-6, DA-11 (first bullet), DA-18, DA-20 ("which the ice palette was chosen to allow"), DA-37.
- **Problem and fix:**
  - **DA-5** ("identical results"): add "verified by a differential test corpus. Each CLI golden vector (M0-pre golden corpus in the plan) is run through the app's view-model layer and the outputs compared."
  - **DA-6** ("cancellable where the underlying operation allows it"): list the operations and say which are cancellable: scantxoutset (`abort`), signer wait, rescans.
  - **DA-11**: see I6.
  - **DA-18** ("render correctly"): define correct as "no clipped or overlapping text, matching the golden layout at each scale". Note that the golden images (DA-37) come only from the software renderer, so femtovg/GPU output on real drivers is checked only by the manual screenshots, which have to be reviewed by a person at D-milestones.
  - **DA-20** contrast: "an automated contrast check over the theme tokens".
  - **DA-37**: golden images catch visual change, not **wrong numbers**. Add "**DA-37a** View-model formatting (sats/BTC, heights vs dates, Roman numeral to epoch index, address chunking, 'safe until') is unit- and property-tested. An amount is never shown without its unit, and units never switch silently."

### I17. Missing open questions: the Xcode SDK licence, and a Q-A5 conflict with the CI Mac

- **Location:** §14, DA-30, DA-36.
- **Problem:**
  - Memory lists "Xcode SDK licence" as open for Brian. Apple's Xcode/SDK agreement restricts use to Apple-branded hardware, so cross-building on the Linux box raises a licence question the spec doesn't mention.
  - The 2017 Intel Mac tops out at **macOS 13** (memory). If Q-A5 goes to a macOS 14 minimum, the CI Mac can't run the app at all, and the macOS 11 minimum in §2 breaks DA-36.
  - DA-30 also implies that the SDK version forces the minimum macOS. Normally `MACOSX_DEPLOYMENT_TARGET` sets the minimum independently, within the SDK's supported range. This needs checking against Apple's documentation, not inferring from Bitcoin Core's choice.
- **Fix:**
  - Add Q-A12: "Xcode SDK licence terms for cross-building on non-Apple hardware: accept, or build macOS on a Mac?" Owner: Brian.
  - Add to Q-A5: "SDK version and deployment target are separate choices; verify the chosen SDK's lowest supported deployment target. Any minimum above macOS 13 retires the 2017 Mac as a smoke tester."

---

## Minor

- **M1. Numbering order.**
  - DA-21 is defined in §8, after DA-22..DA-25 in §7, but DA-12 cites it earlier.
  - Renumber in document order, or add a note that numbers are stable ids, not order.
- **M2. `SOURCE_DATE_EPOCH` is ambiguous.**
  - DA-27 says "a fixed `SOURCE_DATE_EPOCH`".
  - REVIEW Minor notes that the spike uses `=1` while RECOMMENDATION says "from the commit time". The `.deb`, tar and AppImage mtimes inherit whichever is chosen.
  - Pick one and state it: e.g. "the release tag's commit time, read from git".
- **M3. DA-25 privilege escalation.**
  - "Offers to install them … names the command it will run" implies the GUI elevates (pkexec/sudo).
  - Safer: "shows the exact command for the user to run in a terminal. The app never requests elevation."
- **M4. DA-10, remote RPC.**
  - Core RPC has no TLS. For non-loopback endpoints, add "recommend an SSH tunnel or WireGuard; never send credentials to a non-RFC1918, non-loopback address without a second confirmation."
  - Also: "hostnames are resolved once and the resolved address is shown".
- **M5. DA-22 and Brian's node.**
  - Brian runs Bitcoin Satellite, a Core fork (v0.2.4), whose version string won't match Core's numbering.
  - Make version detection capability-based (probe the RPCs the app needs), not version-number based, or name the forks the app supports.
- **M6. Windows ABI.**
  - REVIEW notes that the `.exe` imports legacy `msvcrt.dll`. Record whether that is acceptable for a decade-long target, or whether a UCRT mingw toolchain is preferred.
  - Note SmartScreen reputation for a rarely downloaded signed binary.
- **M7. Notarization and reproducibility.**
  - Stapling a notarization ticket changes the bundle.
  - DA-33 should say the stapled ticket is part of the detached signature set re-attached by builders, so `SHA256SUMS` of the shipped zip stays reproducible.
- **M8. DA-26 records an environment workaround.**
  - "`github:` inputs failed through the cloud proxy" is a recon fact, not a requirement.
  - Keep the requirement (immutable URLs, `narHash`) and move the anecdote to a footnote.
- **M9. Over-specification.**
  - §11's specific runner topology (Windows VM, 2017 Mac) and DA-12's exact Slint feature list are plan/config detail. They belong in the plan, or should be stated as "MUST NOT enable features that download at build time or pull in Qt/Skia", with the current list as informative.
  - Keep the a11y-feature lesson (REVIEW I4) as a MUST.
- **M10. Traceability table.**
  - Add a short table in §1: owner requirement → DA ids / non-goal → owning spec. Rows:
    - one codebase (§3);
    - deterministic (§8);
    - distro-independent (DA-1/2, §9);
    - beautiful (UI thread; DA-16 fallback must keep the theme legible);
    - creator/Create first (plan);
    - wizard/advanced/manual (UI spec);
    - dashboard (UI spec; C5);
    - once a decade (I4);
    - mainnet (C4/C5);
    - private then FOSS (DA-39, plus M11);
    - process (§13).
  - This makes the gaps above visible.
- **M11. Private until ready.**
  - DA-31 publishes signatures to a `refugium.sigs` repo and DA-34 a release page. State that both stay private until the FOSS release, and that "independent builders" can only become independent once the source is public.
  - The `cargo-deny` licence allowlist (DA-13) must not foreclose the eventual FOSS licence (Q-A7).
- **M12. Scope precedence.**
  - DA-20 (EpochCard labels, "Move soon"), DA-24 ("Create step V") and DA-11 (seed a11y) overlap with the UI spec.
  - Add to the scope note: "Where this spec and the UI spec or mr1 spec disagree, the UI spec rules on screens and flows, the mr1 spec on wallet semantics, and this spec on build, platform and security controls. Conflicts are raised as errata, not resolved silently."

---

## REVIEW.md lessons: capture check

| REVIEW item | Captured? |
|---|---|
| C1 Nix binary can't open a window | Yes, DA-3 (don't ship it). Its fix (wrapper or RUNPATH) is moot. |
| I1 runtime dlopen libs, panic on stock Ubuntu | Partly. DA-2 only documents. Needs I13 and I8 (no panic on a missing lib). |
| I2 no renderer fallback, `.expect()` | Partly. DA-16 covers the fallback; the `.expect()` and panic visibility need I8. |
| I3 a11y unwired | Yes, DA-20. |
| I4 feature rule drops a11y; iOS needs Skia | Yes, DA-12. |
| I5 linker wrapper fragile | Yes, DA-28 and DA-29. Add "recheck the wrapper on every Rust upgrade" (REPRO "Not verified") as a DA-28 bullet. |
| Minor SOURCE_DATE_EPOCH mismatch | No (M2). |
| Minor legacy msvcrt, CUI subsystem | CUI yes (DA-17). msvcrt no (M6). |
| Not verified: second machine/toolchain provenance | Partly. DA-31 exists; the trust-root gap is I11. |
| Not verified: older distros, Wayland, NVIDIA, real GPU | Partly. DA-18 covers Wayland and HiDPI; older distros and real-GPU checks need I13 and I16. |
| Not verified: mockup look comparison | No. Add to D0/gate G: "side-by-side comparison with the approved mockup, signed off by Brian". "Beautiful" is a stated owner requirement, and this is the only check of it. |
