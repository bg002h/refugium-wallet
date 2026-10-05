# PLAN-R1-A: facts and feasibility review of IMPLEMENTATION_PLAN_mr_gui_v1.md (draft 2)

Reviewer: independent adversarial reviewer (lens A, facts and feasibility), round R1, 2026-10-05.

**Inputs**
- Plan: `refugium-wallet` main 6be9497, `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 2, cited `P:<line>`.
- UI spec: draft 18, cited `UI:<line>`.
- Previous round: `PLAN-R0-A.md` (0C/6I/14M/5N).

**Trees and sources**
- mr build `mr-head` 5bb4eea (`MR/`).
- mnemonic-engrave ba03958 (`ME/`).
- SeedHammer fork be00ef8 (`FORK/`).
- picotool sources at tags 2.3.1 and 2.2.0-a4 (`main.cpp`).
- nixpkgs `picotool` and `pico-sdk` package.nix on nixos-26.05 and nixos-unstable.
- async-hwi master (`src/lib.rs`, `src/jade/mod.rs`).
- The Blockstream/Jade README.
- TinyGo v0.41.1 (`targets/*.json`, `src/machine/board_pico_plus2.go`).
- rhboot/shim main `pe.c`.
- Bitcoin Core `doc/descriptors.md` at v26.0 to v29.0, and the release-notes index.
- Linux `Documentation/admin-guide/sysctl/fs.rst`.
- MicrosoftDocs sdk-api (VirtualLock, SetProcessWorkingSetSizeEx).
- The balena-io/etcher settings.
- crates.io API.

**Measurements made for this review**
- An Argon2id timing run: argon2 0.5, opt-level 2, on a 2.8 GHz Xeon VM.
- A reachability and cycle check of the §6 edge table, scripted.

## Verdict

**NOT GREEN: 0 Critical, 6 Important, 11 Minor, 5 Nit.**

Draft 2 closes most of R0-A. The new concrete claims mostly hold. The exceptions:
- §3a's whole-flash erase row rests on a picotool heuristic. Applied to erased flash, the heuristic makes `save -a` fail outright, and a crafted image can make `erase` stop at 8 MiB.
- The D13 `sitting` feature has no owner in the repo where the code lives, Cargo feature unification can defeat it, and its symbol-table test is vacuous.
- ms-codec cannot be single-copy without an unowned normative change to mr.
- The S4 rehearsal board cannot hold the payload region it checks.
- The §6 table has no cycle, but S4, S5, E3a, E3b and U0 feed nothing on the way to release.
- The Advanced shim route needs a MOK signing key inside an image that S1 says two builders reproduce bit for bit, and §9 has no decision for that key.

## 1. R0-A findings: fold check

| R0-A | Fold in draft 2 | Status |
|---|---|---|
| I-1 byte-identical net | M0-pre golden corpus (P:222-226); every M0x exit uses it | **Closed.** mr has no randomness or clock reads in `crates/*/src` (grep for `OsRng`, `getrandom`, `rand::`, `SystemTime`, `Instant::now`: none), so "replays green twice" is achievable. |
| I-2 F1/F6/F7 off the graph | F9 release; F1→S5, F1..F7→F9→S3; cut line (P:44-49) | **Closed** for F1 and F7. F6 has a residue: A9 consumes F6's group-numbering vectors but does not depend on F6, and no Rust owner is named (see m11). |
| I-3 M0e dead end | Exit, edges to U3 and R2, FOLLOWUPS id, §9 item 6 | **Closed.** |
| I-4 spec items left to the plan | §3a table, H0 | **Partly closed.** The erase/top-sector row is factually wrong (I1). The other rows are owned. |
| I-5 `mlockall` | A5 page-locked arena | **Closed.** Residues are in m4. |
| I-6 picotool version | One pinned picotool (S1); E3a re-verifies | **Mostly closed.** Residues are in m6. |
| M1 mr-codec copies | E1 uses the app's rev; A0 CI check | **Closed** for mr-codec. It exposes a new problem for ms-codec (I4). |
| M2 E2 aes-gcm | Sealed path stays | **Closed.** But R0's premise "rpassword in a library module" was wrong, so E2's "move clap and rpassword out of library modules" is a no-op (m5). |
| M3 simulators | Transcripts at the `HWI` trait; Jade QEMU | **Closed** (n3 is a nit). |
| M4 Core floor | A1 tests 26.0 and 31.1; 25.x refused; split chains | **Closed.** Re-verified: `NUM;NUM` first appears in `doc/descriptors.md` at v29.0 (0 hits at v26.0, v27.0, v28.0; 1 at v29.0). `release-notes-31.1.md` exists. |
| M5 corepc note | §2 | **Closed.** |
| M6 erratum 12 file | Trailer at offset N | **Partly closed.** How a reader finds N is unresolved (m1). |
| M7 white-label | Erratum 7 decided | **Partly closed.** The "retail state recorded in the hardware inventory" does not exist for these rows (m2). |
| M8 NetworkNotGiven | Erratum 1, M0b | **Closed.** |
| M9 manual rule M-1 | §4 | **Closed.** |
| M10 graph errors | §6 edge table | **Partly closed.** No cycle, but there are dead ends and implicit edges (I5). |
| M11 SBAT | Erratum 9, S1 | **Closed** as stated, with a new feasibility gap (I6) and a nit (n2). |
| M12 Q35 signer test | H0 | **Closed.** |
| M13 R2 Jade | Conditional | **Closed.** |
| M14 matcher thresholds | M0f | **Closed.** |
| N1-N3, N5 | Erratum 4, counts, A0, §2 | **Closed.** |
| N4 BOOTSEL ids | A8 | **Partly closed.** The "fork's runtime id" is the BOOTSEL id itself (m3). |

## 2. New claims verified as correct (no action)

- **Crates (crates.io API):**
  - argon2 0.6.0 (rust 1.85);
  - **zxcvbn 3.1.1** (MIT, rust-version 1.66; scores 0-4, so "score 3 or more" is expressible);
  - `region` 4.0.1 (rust 1.85);
  - `memsec` 0.7.0;
  - chacha20poly1305 0.11.0;
  - nusb 0.2.7;
  - slint 1.18.1 with rust-version **1.92**.
- **Windows VirtualLock.** "The maximum number of pages that a process can lock is equal to the number of pages in its minimum working set minus a small overhead". The default minimum working set is "50 pages (… 204,800 bytes …)" (sdk-api `nf-memoryapi-virtuallock.md:88-89`, `nf-memoryapi-setprocessworkingsetsizeex.md:80`). A small arena fits. Calling `SetProcessWorkingSetSize` would add headroom.
- **Core.** Multipath appears only from v29.0 (above). Miniscript in Taproot is in 26.0 (`release-notes-26.0.md:83, 240`).
- **async-hwi.**
  - `#[async_trait] pub trait HWI: Debug` has eight methods, all of them implementable by a mock (`src/lib.rs:77-95`).
  - `jade::Transport` is a `pub` trait (`src/jade/mod.rs:389-395`), and `Jade::new(transport)` is `pub` (`:45-46`).
  - Only `SerialTransport` ships (`:397-463`).
- **Jade QEMU emulator exists.** Blockstream/Jade README:260-291: `docker build -t jade-qemu -f Dockerfile.qemu .`, `-p 30121:30121`, "talk to the emulated jade via serial over tcp … `tcp:localhost:30121`".
- **RP2350 white-label.**
  - `USB_BOOT_FLAGS = 0x059`, `USB_WHITE_LABEL_ADDR = 0x05c`, `WHITE_LABEL_ADDR_VALID = 1<<22`, and `INDEX_USB_DEVICE_VID_VALUE`/`PID_VALUE` at indexes 0 and 1 (`FORK/driver/otp/otp.go:20-43`).
  - Upstream's factory `writeOTPValues` writes volume label, redirect URL and name, model, board id, and SCSI vendor, product and version, **not** VID/PID (`FORK/cmd/controller/platform_sh2.go:724-752`). So a retail SeedHammer's BOOTSEL stays at `2e8a:000f`.
- **Toolchain.** mr is workspace `resolver = "3"`, `edition = "2024"`, `rust-version = "1.85"`, toolchain `1.85.0` (`MR/Cargo.toml`, `MR/rust-toolchain.toml`). These build on 1.92. The miniscript `[patch]` rev `ff4732e…` is identical in mr and me (`ME/Cargo.toml`), so one root patch in the app serves both.
- **me facts.**
  - md-codec rev `cf35d61a` resolves to 0.47.0, and mr's resolves to 0.48.4 (both Cargo.lock files).
  - Region padding is done in `main.rs` (`ME/crates/me-cli/src/main.rs:1923-1940`), so "region padding as a library function" is real work.
  - `sysw::pack` and `open` use aes-gcm.
- **Shim and SBAT.** shim `pe.c:489-496`: "SBAT is mandatory for binaries loaded by shim, but optional for binaries loaded outside of shim but verified via the protocol". GRUB needs `.sbat`, as erratum 9 says.
- **picotool.**
  - `erase` help: "Erase all of flash memory. This is the default" (2.3.1 `main.cpp:1129`; 2.2.0-a4 `:880`).
  - `save -a/--all`: "Save all of flash memory" (2.3.1 `:1069`).
  - Both options exist. Their actual behaviour is in I1.
- **nixpkgs.** picotool 2.3.1 is on nixos-unstable only; nixos-26.05 has 2.2.0-a4.

## Important

### I1. §3a's erase row is wrong: picotool's "all flash" is a heuristic. `save -a` fails on erased flash, and a crafted image can make `erase` stop at 8 MiB (P:159, P:519-520)

**Claim.**
- "`picotool erase` with no range erases all flash, top sector included … S4 uses it and checks with a full `picotool save -a` dump".
- Done when: "Dump on a Pico 2 shows all 0xFF".

**Evidence.**
- Both `erase` and `save --all` take their end address from `guess_flash_size` (2.3.1 `main.cpp:5163-5167` erase, `:4987-4991` save; identical in 2.2.0-a4 `:2840-2860`, `:4713-4717`).
- `guess_flash_size` (2.3.1 `:3176-3197`):
  ```
  // Check that flash is not erased …
  auto first_two_pages = access.read_vector<uint8_t>(FLASH_START, 2 * PAGE_SIZE);
  bool all_match = std::equal(first_two_pages.begin(), … + PAGE_SIZE, … + PAGE_SIZE);
  if (all_match) { return 0; }
  // Read at decreasing power-of-two addresses until we don't see the boot pages again
  const int max_size = 8 * 1024 * 1024;
  for (size = max_size; size >= min_size; size >>= 1) {
      auto new_pages = access.read_vector<uint8_t>(FLASH_START + size, 2 * PAGE_SIZE);
      if (!std::equal(first_two_pages.begin(), first_two_pages.end(), new_pages.begin())) break;
  }
  return size * 2;
  ```

**Consequences.**
1. After a full erase, page 0 equals page 1 (all 0xFF), so the size is 0. Then `save -a` fails with "Cannot determine the flash size, so cannot save the entirety of flash, try --range." (`:4989-4990`). The Done-when cannot be executed as written.
2. `erase` likewise refuses on already-erased flash, or on any image whose first two 256-byte pages are equal (`:5165-5166`).
3. **The size is inferred from the flash contents.** An image that places a copy of its first 512 bytes at offset 8 MiB makes the probe "see the boot pages again" at 8 MiB, break at 4 MiB, and return 8 MiB. "Erase all" then erases only `0x10000000-0x10800000` on the 16 MB SeedHammer, and leaves the upper half untouched. That half includes the payload region at `0x10E00000` and the top sector. This is the image a hostile engraver would carry.
4. "Dump on a Pico 2" checks a 4 MB part. The SeedHammer is 16 MB (`ME/design/HARDWARE_INVENTORY.md:25-27`).

**Fix.**
- S4 and E3a always pass an explicit range: `picotool erase -r 0x10000000 0x11000000` and `picotool save -r 0x10000000 0x11000000`. The size comes from the board type recorded in the hardware inventory, never from `info`'s "flash size", which uses the same guess (`:4231`).
- Verify every byte is 0xFF after the erase.
- §3a's answer becomes "explicit-range erase of all 16 MiB". The top sector is erased. `picotool load` ignores the RP2350-E10 absolute block (`:3320-3324`), so the expected map after install keeps the top sector erased.
- Rehearse on a 16 MB RP2350B (see I2).

### I2. S4's rehearsal board cannot hold the region it checks (P:521-526, P:674)

**Claim.**
- S4 checks "the flash map and OTP state (no `MNEMSYSW` before a secret session)".
- Its Done-when: "rehearsed end to end on Pico 2 boards with every failure row provoked".
- §7: "Pico 2 boards: OTP rehearsals (E3a, S4)".

**Evidence.**
- `ME/design/HARDWARE_INVENTORY.md:109-115` on the rehearsal Pico 2: "**4 MB, so `0x10E00000` does not exist on it** and an XIP read there aliases to `0x10200000` … a `sealread` run on this board reports 'no payload at 0x10e00000 — CLEAN state', which is a correct-*looking* answer from the wrong address."
- Lines 150-154: "Closing F-73 needs a 16 MB RP2350**B**: a Pico Plus 2 … or the SH2".

So the failure rows "stale `MNEMSYSW` in the payload region", "Sealed Payload present" and "interrupted install" are false-green on the plan's rehearsal hardware. This is a Risk-set, irreversible phase.

**Fix.**
- Name a 16 MB RP2350B board (Pico Plus 2, the fork's own build target `pico-plus2`, `FORK/flake.nix:80`) as S4's rehearsal consumable.
- Keep 4 MB Pico 2 boards for OTP-only E3a.
- Add a Done-when row: "a payload planted at `0x10E00000` is found".

### I3. The D13 `sitting` feature has no owner where the code lives, unification can defeat it, and the symbol-table test is unsound (P:363-369, P:253-258, P:286-288)

**Claim.**
- "the seed-taking calls (`seat_records`, `verify_set` with seeds, `hot_child`, plate loading) live behind a cargo feature `sitting` that only the Sitting image's build enables".
- "a test over the online build's symbol table finds no `sitting` entry point".

**Evidence.**
1. **The code lives elsewhere.** Those calls are M0d deliverables in `mr-codec` (`mnemonic-refugium`). `mr-codec` has no `[features]` (`MR/crates/mr-codec/Cargo.toml`), and M0d does not mention a feature. `mr-cli` needs the calls, so the feature will either be default-on or be enabled by `mr-cli`.
2. **Feature unification.** Cargo enables the union of features across every dependent in one build (resolver 2 and 3 alike). E1 makes `mnemonic-engrave` depend on `mr-codec` by git rev (P:288). Unless me uses `default-features = false` and never enables `sitting`, the online `mr-gui` binary gets the seed-taking calls back through me, silently. Any `--workspace` or `--all-features` build of the release target does the same.
3. **The test.**
   - A release binary is normally stripped.
   - Inlined and generic functions leave no symbol.
   - Mangled names need demangling.

   So "no `sitting` symbol found" passes vacuously. It also passes when the code is present under another name. A negative test with no positive control proves nothing.

**Fix.**
- M0d defines `mr-codec`'s `sitting` feature, off by default, with `mr-cli` enabling it. E1 depends on `mr-codec` with `default-features = false`.
- A0 replaces the symbol test with:
  - (a) a CI check on the resolved feature graph of the exact release invocation (`cargo tree -e features -i mr-codec -p mr-gui --target …`, or `cargo metadata`) that fails if `sitting` is on;
  - (b) a compile-fail test (trybuild) calling `seat_records` without the feature;
  - (c) if a binary check is kept, a `#[used]` marker static under the feature, checked present in the sitting build (positive control) and absent in the online build, on the unstripped artifact.

### I4. One copy of ms-codec is unachievable without an unowned, normative change to mr (P:286-291, P:362, P:687-689)

**Claim.**
- E1's Done-when: "the app's CI check (A0) finds exactly one `mr-codec`, one `md-codec` and one `ms-codec`".
- E2 aligns only md-codec.
- Risk 3 says "E2 aligns md-codec; A0's CI check refuses more than one copy of each".

**Evidence.**
- mr uses `ms-codec = "0.9"`, which resolves to crates.io 0.9.0 (`MR/Cargo.toml`; `MR/Cargo.lock:459-461`).
- me uses ms-codec by git `e5dff6f9`, which is 0.10.0 (`ME/crates/me-cli/Cargo.toml`; `ME/Cargo.lock:618-620`).
- Different sources are different packages to Cargo, so two copies are inevitable.
- me needs 0.10 (the hash kinds, F-546, per its Cargo.toml comment). Aligning therefore means moving `mr-codec` to the ms-codec 0.10 git rev, which changes mr's normative ms1 handling (re-minted vectors, Risk set).
- No phase owns this, and no FOLLOWUPS id in §4 covers it.

**Fix.** Do one of:
- add an M-lane item ("mr-codec on ms-codec 0.10 by rev", Risk set, vectors re-minted, FOLLOWUPS pair) before E1 and A6;
- or relax the A0 check to "one copy per codec that crosses a type boundary", with ms-codec named and justified.

Also add mk-codec (0.5 on both sides, which matches today) and mt-codec (git, me only) to the check's documented list.

### I5. The §6 edge table has no cycle, but S4, S5, E3a, E3b and U0 are upstream of nothing, and the stated long pole ends at a phase nothing needs (P:604-658)

**Evidence.** I scripted the table as written: there is no cycle. The phases **not upstream of R4** are A4, A5, A8, A11, M0f, E3a, E3b, S4, S5 and U0. Some of these are covered only by the U rows' "the lane-A models each renders", which is not an edge.

- **R2** rehearses "the image-check failure rows" and SeedHammer provisioning (P:595-596). It depends on S3 and S6 but not on S4 (provisioning) or S5 (payload writer). Nothing reaches them.
- **Long pole (1)** is "… F9 → S3 → S4 → S5" (P:655). In the table S5 has no successor, so the stated critical path contradicts the table it claims to be taken from.
- **U0** (guide content with a fact review) gates nothing. Neither U3 nor R1 depends on it.
- Depends text and the table diverge:
  - S2 uses "write-protect stick models from H0" (P:503) but lists no H0.
  - S4's SeedHammer #2 run needs H0's button row and should follow E3b ("First real SeedHammer"), but depends on neither.
  - R1 names "§9 item 4" (P:588), which is not in the table.
  - E3a says "Depends: none" but "Uses the pinned picotool (S1)" (P:303-304), while S1's choice of picotool depends on E3a's finding (P:489-491).

**Fix.**
- Add S4 → S5 → R2, U0 → U3 and U0 → R1, H0 → S2, H0 and E3b → S4 (the real-board run), and §9-4 → R1.
- Write the U rows' inputs out: U1 ← A5, M0f; U2 ← A2, A4; U4 ← S2, S4, S5, S6; U5 ← A11, M0g.
- Make E3a own the picotool pin decision and S1 consume it.

### I6. The Advanced shim route needs a MOK-signed GRUB and kernel inside an image two builders reproduce, and §9 has no MOK key decision (P:137-140, P:494-498, P:715-716)

**Claim.** S1 says "Secure Boot off by default; the Advanced Debian-shim route with SBAT metadata". Its Done-when: "two builders produce the same image hash for this configuration … and the shim route boots on one".

**Evidence.**
- Shim verifies the second stage against the enrolled MOK, so the GRUB EFI binary (and, through the protocol, the kernel) must be Authenticode-signed with Refugium's MOK private key.
- If the same image serves both routes, those signatures sit inside the hashed N bytes. Then either both builders hold the MOK private key, or the build has an unsigned-then-attach split. That split is the same problem E4 and `copy-signature` solve for the fork (ME's inventory: "The signed artifact is not byte-reproducible").
- The key is also a long-lived root: every user who enrolls it lets anything signed by it boot under Secure Boot on that laptop.
- §9 item 4 names only Apple, Windows and minisign keys.

**Fix.**
- S1 states the mechanism: a separate shim-route image, or a deterministic detached-signature attach step with the reproducible check on the unsigned form.
- §9 gains "MOK key holder, custody and revocation".
- Alternatively, defer the shim route out of v1. Secure Boot off is already the default.

## Minor

**m1. Erratum 12: a reader cannot find a trailer whose location it learns from the trailer (P:147-152, P:509-515).**
- "Trailer at byte offset N (a fixed magic, a length, the manifest naming N …)". A file reader can seek from EOF, but a block-device reader (the installed image checking a *new* stick, UI:697-699) must already know N.
- Scanning for the magic is unsafe: the image itself contains the verifier, and with it the magic constant.
- A NixOS isohybrid image's ISO9660 volume size is not N either, because the appended ESP lies after it.

**Fix:** derive N from the image's own partition table (end of the last partition, padded to a stated alignment), and require the trailer's N to equal it. Or carry N at a fixed offset inside the image (it is known before the trailer exists).

Also add an S3 Done-when row: write the release with each recommended tool (dd, Raspberry Pi Imager, Rufus DD mode, Etcher), then read the trailer back raw. Etcher defaults to `autoBlockmapping: true` (etcher `lib/gui/app/models/settings.ts:81`), which writes a block map rather than the raw file, so whether bytes past the last partition survive must be tested, not assumed.

**m2. The retail white-label and `USB_BOOT_FLAGS` baseline that erratum 7 compares against is not recorded (P:131-134).**
- `ME/design/HARDWARE_INVENTORY.md` records retail `KEY_VALID`, `KEY_INVALID`, `PAGE1/2_LOCK0/1`, CRIT1 and `BOOT_FLAGS1` (`:86-89`), but no `USB_BOOT_FLAGS` copies and no white-label table.
- Retail units do carry white-label strings: the SCSI inquiry reads `SH / SHII / 5` (`:75`), and the version string depends on the package (`platform_sh2.go:755-766`).
- Without a baseline, "any override counts as an OTP mismatch" condemns every retail unit, or the implementer guesses.

**Fix:** E3a and E3b record `USB_BOOT_FLAGS` ×3, row `0x05c` and the white-label table (raw) on #1 to #3 and on each new retail board, into the inventory. The rule compares against that record, per package variant.

**m3. A8's "fork's runtime id" is `2e8a:000f`, the BOOTSEL id itself (P:433-436).**
- The fork builds with `-target pico-plus2` and no `-serial` override in `build-firmware` (`FORK/flake.nix:80, 118`), and the rp2350 target defaults to `"serial": "usb"` (TinyGo `targets/rp2350.json`).
- TinyGo's `board_pico_plus2.go:90-93` sets `usb_VID = 0x2E8A`, `usb_PID = 0x000F`.
- So a running fork SeedHammer plugged into a computer enumerates a CDC device with the same VID:PID as RP2350 BOOTSEL.

**Fix:** A8 classifies by interface (BOOTSEL has the PICOBOOT vendor interface and MSC; runtime has CDC), not by VID:PID. Alternatively, F7 sets a distinct runtime PID or turns USB serial off in the Refugium build.

**m4. A5's dump controls are incomplete, and its memlock test is now vacuous (P:410-415).**
- `prctl(PR_SET_DUMPABLE, 0)` does not stop dumps where `fs.suid_dumpable = 2`. Linux `fs.rst:264-267`: "Any binary which normally would not be dumped is dumped anyway, but only if the `core_pattern` … is set to either a pipe handler or a fully qualified path". Apport-based distributions run in that mode.
- Windows (WER LocalDumps) and macOS have no mechanism named.
- With whole-process locking gone, "starts under the default 8 MiB `RLIMIT_MEMLOCK`" cannot fail.

**Fix:**
- Add `setrlimit(RLIMIT_CORE, 0)`, which systemd-coredump and apport honour, plus a Windows WER exclusion and the macOS equivalent.
- Test at 64 KiB (the pre-5.16 default, still seen on older LTS installs).
- Add a test that forces a lock failure and asserts the stated warning.

**m5. E2's "clap and rpassword moved out of library modules" is a no-op (P:69-71, P:293-294).**
- `grep -rn "rpassword\|use clap\|clap::" ME/crates/me-cli/src` hits only `main.rs` (e.g. `main.rs:1809`).
- `lib.rs` has no clap. `mnemonic-io-lib` uses neither.
- R0-A M2's "rpassword in `descriptor/gate.rs`" was wrong.
- The real cost is that `[dependencies]` are shared by lib and bin.

**Fix:** E2 makes clap and rpassword optional behind a `cli` feature, with `required-features = ["cli"]` on `[[bin]] me`. Correct §2.

**m6. The single picotool pin needs more than an overlay of picotool (P:488-491).**
- nixos-unstable bumps `pico-sdk` to 2.3.1 together with picotool 2.3.1. nixos-26.05 has pico-sdk 2.2.0, and picotool builds against `${pico-sdk}/lib/pico-sdk` (package.nix:35, 42).
- The fork's flake uses its own `pkgs.picotool` for `seal` (`FORK/flake.nix:120`), so "shared by … the fork's `nix develop`" is a cross-repo change no F phase lists.

**Fix:** S1 and E3a overlay pico-sdk with picotool, and an F-lane item adopts the pin.

**m7. §7 board table: "If E4 picks a new key, boards #1 to #3 cannot take it (slot 1 is taken)" is a spec rule, not a hardware fact (P:678-679, P:308-310).**
- Slots 2 and 3 are empty on all three boards (inventory `:86-88`, `:25-27`). A new key could go to slot 2, with slot 1 revoked by its `KEY_INVALID` bit.
- Only the spec's precheck ("slots 2 and 3 are empty and not valid", UI:357-358) forbids that.
- Separately, E3b lists "key burn" for #1, but under the default (keep `846aa289…`) #1 already holds it in slot 1 (inventory `:25`).

**Fix:** §9 item 10 offers "change the spec's slot rule" as an alternative to buying boards. E3b's step list depends on E4's outcome.

**m8. F7's build test checks strings, not the capability (P:341-345).**
- The dangerous path is `Platform.LockBoot` → `otp.WriteWhiteLabel*`, `AddBootKey`, `EnableSecureBoot` (`FORK/gui/gui.go:2266-2274`; `platform_sh2.go:724-752`).
- Removing the strings `lock-boot` and `FOREVERLAURA!` leaves the writer linkable from any other caller.

**Fix:** a build tag removes `LockBoot` and the OTP write functions from the Refugium build, so a reference fails to compile. The binary check looks for those ELF symbols, with a positive control on the upstream-profile build.

**m9. A9a's "a test fails on a new `CreateArgs` field" has no mechanism across repos (P:438-442).** `mr-cli` is binary-only (`MR/crates/mr-cli/src` has `main.rs` and no `lib.rs`), so `refugium-wallet` cannot name `CreateArgs`.

**Fix:** the test lives in `mr-cli` (clap `Command::get_arguments()` against the table file), or it diffs `mr create --help` from the pinned binary.

**m10. The app's lockfile is not the one the vectors were proven under (P:357-362).**
- The app resolves its own `bitcoin 0.32.x`, `secp256k1`, `miniscript` (patched), `mk-codec` and so on. mr pins only `bip39 =2.2.2` exactly.
- "mr-codec's tests also run on it" covers the toolchain, not the resolved versions. `cargo test` cannot run a git dependency's tests from the app workspace.

**Fix:** A0 adds a vector-replay test crate in the app workspace over mr-codec's published corpus and me's container vectors, run under the app's `Cargo.lock`.

**m11. Group numbering has no named Rust owner (P:338-340, P:453-455).**
- F6's Done-when is "group-numbering vectors that the step-7 spot-check (A9) uses".
- Lane F says each feature "lands first in Rust with vectors".
- A9 does not depend on F6.

**Fix:** state that M0g's chunked-card layout defines the group numbering and its vectors. A9 and F6 both consume them.

## Nit

**n1 (P:302).** "picotool's majority vote hides unequal copies" overstates it. `otp get` prints `(WARNING - REDUNDANT ROWS AREN'T EQUAL)` next to the majority `VALUE` (2.3.1 `main.cpp:9263-9281`). It hides the inequality only from a script that parses `VALUE`. The plan's raw-read design is still right.

**n2 (P:138, UI:668).** "whose GRUB and kernel carry SBAT metadata": the kernel needs none when GRUB verifies it through shim's protocol (shim `pe.c:491-496`). Only GRUB (and anything shim loads directly) must carry it.

**n3 (P:399-400).** "Jade's QEMU emulator if its transport reaches it": it does not out of the box. async-hwi ships only `SerialTransport`, and the emulator speaks serial over TCP on 30121. A3 should name an in-house `impl jade::Transport` over `TcpStream`, which the public trait allows.

**n4 (P:273-276).** M0g lists `repair` and the chunked-card layout as calls "mr has only as CLI text or not at all". `mr-codec` already has `repair.rs` (`mr_codec::repair::Repair`, used by `mr-cli/src/repair.rs:47`), `chunked.rs`, and an `export.rs` scan plan (`CORE_RANGE = [0, 999]`, the 1,000-index windows), which A1 can reuse. The work is wrapping them, not writing them.

**n5 (P:167).** KDF sanity:
- Measured on a 2.8 GHz Xeon VM: Argon2id m=256 MiB, t=3, p=1 took **1.66 s** (argon2 0.5, opt-level 2; m=64 MiB took 0.13 s).
- A slow old laptop will take several seconds, so "raised until … at least 1 s on the slowest supported machine" never raises anything.
- Define "slowest supported machine", add an upper bound (for example ≤ 5 s there), and state that the parameters are stored in the file header so they can be raised later.

## Totals

Critical 0 · Important 6 · Minor 11 · Nit 5.
