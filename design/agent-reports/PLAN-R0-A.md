# PLAN-R0-A: facts and feasibility review of IMPLEMENTATION_PLAN_mr_gui_v1.md (draft 1)

Reviewer: independent adversarial reviewer (lens A, facts and feasibility), 2026-10-05.
Plan: `refugium-wallet` `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 117abda (cited as `P:<line>`).
UI spec: draft 17, d2cd925 (cited as `UI:<line>`).
Trees checked:
- mr build `mr-head` at 5bb4eea (`MR/`), and the mr1 spec on `origin/master` 1f53d2e, read from `/home/claude/mnemonic-refugium` (`mr1@1f53d2e:<line>`).
- mnemonic-engrave at ba03958, `/home/claude/bg002h/mnemonic-engrave` (`ME/`). The clone exists, so the recon notes were not relied on for it.
- SeedHammer fork at be00ef8 (`FORK/`).
- Upstream: picotool 2.2.0-a4 and 2.3.1 sources, pico-sdk 2.2.0 `otp_data.h`, nixpkgs (branches nixos-25.11, nixos-26.05 and nixos-unstable), Bitcoin Core release notes 24.0.1 to 31.0, the corepc READMEs, rust-bitcoincore-rpc on GitHub, async-hwi master (46e5af7, 2026-08-24), nusb `src/lib.rs`, crates.io API metadata, the rhboot/shim-review README and Apple forum thread 808016.

## Verdict

**NOT GREEN: 0 Critical, 6 Important, 14 Minor, 5 Nit.**

Most concrete claims hold against the source. The Important findings are:
- the M0 safety net is weaker than the plan says;
- some dependencies are missing from the critical path, including the phase that makes the fork safe to take seeds;
- several items the spec hands to "the plan" are not addressed;
- one infeasible memory-locking step;
- a picotool version mismatch on the irreversible OTP path.

## Claims verified as correct (no action)

- mr-cli `create.rs` plus `create/*` is 6,626 lines, and `run_numbered` is at `MR/crates/mr-cli/src/create.rs:1391`. The CLI has 1,324 integration and 17 unit `#[test]`s, which is 1,341. The vector corpus is 432 files. Toolchain `channel = "1.85.0"`, `rust-version = "1.85"`. md-codec is git rev `6cf6599…` (0.48.4). The miniscript `[patch.crates-io]` is rev `ff4732e…` (`MR/Cargo.toml`).
- No library code mints mk1. `mk_encode_lines` prints commands (`MR/crates/mr-cli/src/create/kitrun.rs:341`). mr-codec uses `mk_codec` only to decode (`plates.rs:301,336,392`).
- `--seat-lines` and `seatkey::PREFIX = "seat key:"` are built (`MR/crates/mr-codec/src/seatkey.rs:23`, `MR/crates/mr-cli/src/verify.rs:22-28,243`). UI erratum 2 is correct and needed.
- `HotRequest.parent: &Seed` (`MR/crates/mr-codec/src/history.rs:625-627`). `MainnetUntilPr` (`network.rs:70`) and `PROVISIONAL_PR = 499` (`layout.rs:231`) are still in the build.
- FOLLOWUP `mr-m11-passphrase-prompt` is open and is a build item, not a spec item (`MR/design/FOLLOWUPS.md:866-874`). M0d may close it without an mr1 change.
- mr1 master 1f53d2e carries PR 35: 270028 on the card, `MainnetUntilPr` retired, path `m/270028'/c'/(32·r_i + i)'` (`mr1@1f53d2e:3595-3650, 4765`). UI erratum 1 is correct and needed.
- mnemonic-engrave:
  - md-codec rev `cf35d61a` (0.47.0) and ms-codec git `e5dff6f9` (`ME/crates/me-cli/Cargo.toml:35,74`);
  - `Class` has no mr1 arm (`ME/crates/me-cli/src/sysw/record.rs:49-80`);
  - `public_data_hash` hashes `records.len() as u8` (`sysw/pubhash.rs:27`), so the 255 cap is needed and is not enforced;
  - no `DISABLE_OTP_BOOT` anywhere in `ME/scripts`;
  - `--sh2-verify-valid` dies on `KEY_INVALID != 0` (`ME/scripts/pico2-bootkey-rehearsal.sh:716-717, 828-829`).
- Fork:
  - the NFC `lock-boot` and `FOREVERLAURA!` commands are present (`FORK/gui/gui.go:2266-2271`);
  - `LockBoot` writes white-label strings and a boot key, then enables secure boot (`FORK/cmd/controller/platform_sh2.go:553-561, 724-752`);
  - `copy-signature` hard-codes upstream's pubkey (`FORK/flake.nix:147-155`);
  - `cmd/emu` exists.
- RP2350 facts, from pico-sdk 2.2.0 `otp_data.h`:
  - `BOOT_FLAGS0` row 0x48 (copies 0x49, 0x4a);
  - `DISABLE_OTP_BOOT` = 0x2000, `ENABLE_OTP_BOOT` = 0x4000;
  - `BOOT_FLAGS1` row 0x4b, `KEY_VALID` bits 0x00f, `KEY_INVALID` bits 0xf00;
  - `CHIPID0` row 0, `BOOTKEY0_0` row 0x80.
  
  The spec's `KEY_VALID` 0x3 and `KEY_INVALID` 0xC are consistent with slots 0 and 1 in use and slots 2 and 3 empty.
- BOOTSEL id: `VENDOR_ID_RASPBERRY_PI 0x2e8au`, `PRODUCT_ID_RP2350_USBBOOT 0x000fu` (picotool 2.3.1 `picoboot_connection/picoboot_connection.h:19,25`). picotool 2.3.1 `erase`: "Erase all of flash memory. This is the default" (`main.cpp:1129`).
- Core:
  - no JSON-RPC over a Unix socket. 30.0's `-ipcbind=unix` is the IPC mining interface (release-notes-30.0.md:120-133), and 31.0 adds nothing for RPC. Erratum 3 is correct.
  - miniscript in Taproot is in 26.0: "Miniscript expressions can now be used in Taproot descriptors for all RPCs" and `finalizepsbt` for tap leaves (release-notes-26.0.md:83-85, 240).
- `bitcoincore-rpc`: "This repository has been archived as of 2025-11-25". corepc's top README: "Please do not use `corepc-client` in production" (but see M5).
- async-hwi 0.0.32:
  - the `jade` feature pulls `reqwest` unconditionally (Cargo.toml `jade = [..., "reqwest"]`);
  - `src/jade/pinserver.rs:24-29` POSTs to the URL the Jade supplies;
  - Coldcard signs with `sign_psbt_miniscript(.., wallet_name)` and shows an address by wallet name (`src/coldcard.rs:81-134`);
  - defaults include ledger, specter, bitbox and service.
- nusb 0.2.7 (2026-08-03, rust-version 1.85): `list_devices` and `watch_devices` are gated `cfg(any(linux, macos, windows))` (`src/lib.rs:229-399`).
- shim-review README: "As of 27 June 2026, shims sent to Microsoft can only be signed by the Microsoft UEFI CA 2023". It also requires a legal entity, an EV certificate and verification of the security contacts. Erratum 9's "never our own shim" is sound.
- Apple FB21115847 (forum thread 808016): QuickTime (ScreenCaptureKit) captures `NSWindowSharingNone` windows. Erratum 8's wording is justified.
- Crate metadata (crates.io): argon2 0.6.0 and chacha20poly1305 0.11.0 (both rust-version 1.85); jsonrpc and corepc-types 0.21.0 / 0.16.0 (CC0); minisign-verify 0.3.0; slint 1.18.1 with **rust-version 1.92**.

## Important

### I-1. M0's "byte-identical" safety net is not what the CLI tests check (P:47-49, P:150, P:158-159, P:164-165)

**Claim.** "The 1,341 CLI tests pin the texts, so `mr-cli` rebuilt on the library can be checked byte for byte". M0a and M0c are "Done when … byte-identical".

**Evidence.**
- Most CLI tests assert substrings. `MR/crates/mr-cli/tests` holds 843 `contains(` assertions.
- Only 24 golden snapshots exist (`insta`, `tests/snapshots/m11_golden__*`, `m12_golden`).
- One `assert_eq!` compares a whole text.

So a library move that changes ordering, adds or drops a line, changes whitespace or reorders warnings passes most tests. M0b is a Risk-set move of the minting sequence (about 5-6k lines). The test count will also differ once M-1 lands (PR 32-35 add and re-pin tests).

**Fix.** Add a phase M0-pre:
1. Before any move, run every CLI test invocation (and the agent journey corpus) through the pre-M0 binary.
2. Record exact stdout, stderr and exit code into a golden corpus. A harness that wraps `CARGO_BIN_EXE_mr` can do this.
3. Make "byte-identical" mean "zero diff against that corpus" for M0a to M0f.

Also drop the hard number 1,341 in favour of "the full suite at the M-1 close".

### I-2. The fork's safety profile (F7) and the mr1 port (F1) and numbered groups (F6) are not on the critical path; S3 can pin an image without them (P:207-221, P:285-288, P:339-353)

**Claim.**
- F7 is "Refugium build profile: NFC off while a secret is held; `lock-boot` and the QA command removed; passphrase entry off".
- S3 "the pinned fork image hash … Depends: E4".
- The graph has only "A7 ─ F2..F5", and S6 depends on F2-F5.

**Evidence.**
- The graph (P:339-348) has no node for F1, F6 or F7.
- S3 depends only on E4, so the Sitting release can pin a fork image built before F7. Seed sittings (S6, U4, R2) then run on firmware that still has the NFC `lock-boot` OTP writer (`FORK/gui/gui.go:2268`, which calls `AddBootKey` and `EnableSecureBoot`, `platform_sh2.go:553-561, 724-752`) and the `FOREVERLAURA!` QA program. On such firmware the NFC radio is not off while a seed is held: single-sig verify runs the NFC gatherer after the seed is typed (recon, `gui/singlesig_verify.go:102,145`).
- S5's "Done when: tested on a provisioned SeedHammer" engraves an mr1 card, which needs F1.
- U3's step-7 spot-check names "group 7" on the steel, which needs F6.

**Fix.**
- Add F1 → S5, F6 → U3 and F7 → (the pinned release in S3) to the graph.
- State that the image a Sitting release pins (S3) must be a fork build with F1-F7 (or at least F2-F5 and F7), released under E4's procedure.
- Gate S6 and R2 on that release.

### I-3. M0e (minting from the hot child's public record) is a dead end in the graph although v1's default Create needs it (P:172-173, P:341)

**Claim.** M0e "Waits on the mr1 spec change". The graph draws `└─ M0e (after mr1 spec change)` with no outgoing edge.

**Evidence.**
- The spending wallet is on by default. Cheap-wallet-only setups are the default, and the first setup carries `--hot-child` (UI:595-603).
- UI §14 item 5 lists item 7 as a prerequisite "for any setup with a spending wallet" (UI:1590-1593).
- `--hot-child` needs the parent seed (`MR/crates/mr-codec/src/history.rs:625-627`).
- There is no FOLLOWUP for the spec change in the mr repo (recon §3, item 7).

So U3 (step 4's online mint) and R2 cannot complete the default journey without M0e. The plan has no owner date for the mr1 change and no fallback, and M0e has no Done-when.

**Fix.**
- Draw M0e → U3 and M0e → R2.
- Add "mr1 spec change for the hot child's public record" to §9 Decisions, or as an explicit cross-repo ask with a FOLLOWUP pair.
- Give M0e a Done-when (vectors, plus the closing-sitting parentage check in M0d).
- State the fallback if the change slips: v1 without a spending wallet, or the hot child minted in a sitting.

### I-4. Items the UI spec delegates to "the plan" are not decided or scheduled

**Claim.** The plan covers "everything below the screens … in full" (P:4-6).

**Evidence.** The spec leaves these to the plan, and none of them is decided or given a phase:
- the page-lock values "the plan fixes from the runbook" (UI:330);
- whole-flash erase tool support and "whether the top sector stays" (UI:349, 428). The source answer is that `picotool erase` with no range erases all flash; `-r` keeps a range;
- the BOOTSEL-vs-reset button test and "whether the case must be opened … before Create ships" (UI:409-418);
- the Coldcard Edge miniscript explorer route (UI:237);
- the tested write-protect stick models (UI:817);
- the Coldcard Q temporary-seed SeedQR fingerprint check (UI:1335);
- the KDF parameters, passphrase strength floor and auto-lock timeout (UI:1497-1498);
- the T2-Mac decision (UI:648). Erratum 10 lists three alternatives instead of choosing one.

**Fix.** Add a §3a "Spec items this plan decides" with an answer or an owning phase and a Done-when for each. For example:
- erase and top sector go in S4, recorded with a `picotool save -a` dump on a Pico 2;
- the button test goes in E3 or S4 on SeedHammer #1;
- the stick models go in S2;
- the KDF parameters go in A5, with a benchmark;
- the Edge explorer route and the Q SeedQR check go in an early hardware spike (see M12).

### I-5. `mlockall` on the Linux online app is infeasible as written (P:253-254)

**Claim.** A5: "secret buffers (zeroize, memory locking, `mlockall` on Linux)".

**Evidence.**
- `mlockall(MCL_CURRENT|MCL_FUTURE)` locks the whole address space. For an unprivileged process it fails with ENOMEM when that exceeds `RLIMIT_MEMLOCK` (man mlockall(2)). With `MCL_FUTURE`, later mappings fail instead.
- The default limit since Linux 5.16 is 8 MiB (the default `MLOCK_LIMIT` was raised to 8 MiB). A Slint/winit/femtovg GUI with fonts, GPU buffers and a tokio runtime is far above that.
- The spec asks only for "zeroizing, memory-locked buffers" (UI:1433), not whole-process locking. The `mlockall` came from the infra recon's proposal (R-app-infra §2).

**Fix.**
- Replace it with per-buffer `mlock`/`VirtualLock` on a small secret arena (crate `region` 4.0.1 or `memsec`).
- Add `madvise(MADV_DONTDUMP)` and `prctl(PR_SET_DUMPABLE, 0)`.
- Treat a lock failure as a stated warning, not a crash.
- Keep "no swap" for the Sitting image (S1).
- Done-when: a test that the secret arena is locked, and that the app starts under the default 8 MiB limit.

### I-6. "picotool 2.3.1 from nixpkgs" is not on any stable NixOS branch, and the OTP tooling was verified on 2.2.0-a4 (P:83-85, P:276-278, P:192-196, P:290-295)

**Claim.** The image is "a NixOS image … (the 25.11 minimal ISO has been rebuilt bit for bit) … picotool 2.3.1 from nixpkgs".

**Evidence.**
- `pkgs/by-name/pi/picotool/package.nix` has `version = "2.2.0-a4"` on nixos-25.11 and on nixos-26.05, and `version = "2.3.1"` only on nixos-unstable.
- mnemonic-engrave's runbook and rehearsal field names were checked against 2.2.0-a4 (recon R-engrave-fork §2, "picotool version used").
- `main.cpp` grows from 8,907 lines (2.2.0-a4) to 10,478 lines (2.3.1).
- The bit-for-bit evidence is for the stable 25.11 minimal ISO, not for an unstable channel with a custom kernel, Xorg and Orca.

On the irreversible path, E3 rehearses with one picotool and S4 ships another.

**Fix.**
- Pin a single picotool version (a nixpkgs rev, or an overlay of 2.3.1 on a stable base) shared by E3's rehearsal, S4, the fork's `nix develop` and the Sitting image.
- Re-verify the OTP field names, `otp set` copy behaviour and `erase` semantics on that version.
- Make S1's Done-when the reproducibility of *this* image config, and do not lean on the 25.11 result.

## Minor

**M1. E1's dependency on mr-codec is unstated, and two mr-codec copies are possible (P:184-186, P:372-375).** An mr1 validator in me will most likely take mr-codec by git rev, as the recon proposes. I checked with cargo 1.97 that two git revs of the same `0.1.0-dev` crate coexist in one lockfile. So nothing forces me's mr-codec rev to match `mr-gui`'s, and me could admit mr1 strings under different string-layer rules than the minting library. **Fix:** E1 states how me validates mr1. If it uses mr-codec, add a CI check in `refugium-wallet` that the resolved graph has exactly one `mr-codec`. Extend risk 3 to mr-codec, ms-codec (0.9 against git 0.10) and md-codec.

**M2. E2's "lean feature set without aes-gcm" is harder than stated (P:188-190).** `sysw::pack` and `open` call `seal::crypto` (AES-256-GCM, `ME/crates/me-cli/src/sysw/mod.rs:8-9, 646-648, 696-699`). `rpassword` is used by a library module (`ME/crates/me-cli/src/descriptor/gate.rs`). me's Cargo.toml has no `[features]` today. **Fix:** E2 states that the sealed path stays (aes-gcm is small), or cfg-gates it with `open` refusing sealed blobs in the lean build. It moves clap and rpassword out of library modules.

**M3. A3's "async-hwi's simulators where they exist" means none for this scope (P:242-246).** async-hwi has simulator transports for Specter and Ledger only (`src/lib.rs:213-230`, `src/service.rs:647-693`). Neither Coldcard (HID only, via `coldcard` 0.13) nor Jade has one. As written, a Risk-set phase has no pre-hardware test. **Fix:**
- test A3 against the `HWI` trait with a mock device that replays recorded Coldcard and Jade transcripts;
- add Jade's QEMU emulator over TCP if async-hwi's Jade transport can reach it, or a small serial-over-TCP shim;
- run a hardware spike early (M12), not only at R2.

**M4. The Core floor of 26.0 is untested, and Core before 29 refuses the `<M;N>` spelling (P:77-78, P:232-235).** mr1 records Core 25.0 refusing multipath (`<64;65>`) in `getdescriptorinfo`, with v29.0 the first to take multipath. Only 25.0, 30.99 and 31.1 were run (`mr1@1f53d2e:14100-14110, 14221-14227`). A1 tests only 31.1. **Fix:** A1 imports split-chain descriptors (mr `export --as descriptor` form) for every version. Its Done-when adds a regtest row on 26.0 (the floor) as well as 31.1.

**M5. The corepc-client note is partly stale (P:74-76).** `client/README.md` at corepc master now says "An async client intended for production (`client-async`)", against the top README's "do not use `corepc-client` in production". The in-house client is still a sound choice, but the plan's reason should cite the top README and note the conflict.

**M6. Erratum 12's "a separate file on the stick" is underspecified (P:116-117, P:285-287).**
- A Sitting stick is the image written raw over the whole device, and the hash covers its first N bytes (UI:670-674).
- A "file" needs a filesystem. Adding a partition after the fact edits the partition table, which lies inside the hashed N bytes.
- **Fix:** define it as one of:
  - a length-prefixed signed blob at byte offset N, read raw;
  - a partition pre-declared in the image's own table at offset ≥ N with a fixed size;
  - a file on a plan stick.
  
  Say how a first-time downloader gets it alongside the image.

**M7. Erratum 7 leaves the white-label decision open, and white-label rows can change the BOOTSEL USB id (P:105-107).**
- The RP2350 white-label table includes `INDEX_USB_DEVICE_VID_VALUE`/`PID_VALUE` (`FORK/driver/otp/otp.go:22-29`, `USB_BOOT_FLAGS` 0x059, `USB_WHITE_LABEL_ADDR` 0x05c).
- A host that sets them changes what BOOTSEL enumerates as. A8's `2e8a:000f` watcher would then miss it, and picotool would not find the board without `--vid/--pid`.
- **Fix:** decide in the plan. Compare `USB_BOOT_FLAGS` and the white-label table to the retail state recorded in HARDWARE_INVENTORY. An unexpected VID/PID override counts as an OTP mismatch (condemned). "BOOTSEL not seen" gets a hint to run `picotool info` with the board's CHIPID.

**M8. PR 35's other retirement is missing from erratum 1 (P:93-95).** PR 35 also retires `NetworkNotGiven`, "so a run with no `--network` is a mainnet run", and adds `TlvHandoutNetworkNotGiven` (`mr1@1f53d2e:3633-3642`). **Fix:** M0's API takes `Network` as a required typed argument on every call, never an `Option` that defaults to mainnet. Add a test that each library entry point refuses to run without it. Note this in erratum 1.

**M9. The manual lockstep rule omits M-1 (P:179-180).** PRs 32-35 add `--check-all-epochs`, change `member`/`address` hand-out behaviour and require "the toolkit manual `45-mr.md` in lockstep" (`mr1@1f53d2e:3528-3529, 3647`). **Fix:** extend the rule to M-1.

**M10. The order graph has errors (P:339-353).**
- E3 is drawn after S3, though E3 lists no dependency on it.
- E1's dependency on M-1 is not drawn.
- Lane A is drawn as one chain A0→A1→A2→A3→A4→A5→A8, though A5 and A8 do not depend on A1 to A4.
- A6 is not drawn after A0.

**Fix:** redraw from each phase's own Depends line. As drawn, the chain stretches the critical path and hides parallel work.

**M11. Erratum 9's Debian shim plus MOK route has SBAT and CA caveats (P:109-110).**
- Debian's shim refuses second stages without an acceptable `.sbat` section. The NixOS-built GRUB and kernel must carry SBAT metadata and be signed by the MOK key.
- Which Microsoft CA signed the shim (2011 or 2023) decides whether a given used laptop boots it.
- SBAT revocations that other OSes wrote to NVRAM can block older shim or GRUB generations.

**Fix:** S1 lists these as the Advanced route's checks, and its Done-when boots the route on one target laptop.

**M12. Q35's signer test is left to R2 (P:332-334).** mr1 keeps "its signer test … for v1" (`mr1@1f53d2e:3620`). Export, registration, address display and signing at `m/270028'/…` on Coldcard EDGE and Jade is a design-level dependency. If a device refuses it, U3 and A3 are rework. **Fix:** add an early hardware spike after M-1 and before U3. Fold in the spec's Edge explorer route and Coldcard Q SeedQR items (I-4).

**M13. R2's Jade leg depends on §9 decision 3 (P:332-333, P:388).** Jade is gated off until the PIN-server decision, but R2 requires "real Coldcard and Jade devices". **Fix:** make R2's Jade leg conditional on decision 3, or name it as a dependency.

**M14. M0f's seed-shaped-text matcher does not implement the spec's rule as is (P:175-177).** mr's matcher counts list-word tokens and runs of 3 or more words or near words, with glued and Han cases (`common.rs:630-1060`). The spec's online rule is "a run of 6 or more BIP-39 words, or the prefix `ms1`, whatever the checksum" (UI:612-619). **Fix:** M0f exposes the matcher with parameters, and A2 or U1 adds tests at the spec's 6-word and `ms1` thresholds.

## Nit

**N1 (P:52-53, P:99-100).** The hand-out refusal without `--reorder-slot` came in PR 32 (`667ed60` "… hand-out reorder refusal"). PR 33 (`7217c39`) only recorded the ruling to keep it at every hand-out. Also, erratum 4's "steps 4 and 9": the refusal is at `member`/`address`, that is step 9 and any step-4 draft that uses `member`.

**N2 (P:48, P:158).** The 1,341 count includes about 36 `#[ignore]` attributes (Core regtest rows), and it changes after M-1.

**N3 (P:225-226).** "Resolve the spike's 1.92 pin" is not a conflict. mr-codec's `rust-version = "1.85"` is a floor, and slint 1.18.1 declares rust-version 1.92 (crates.io), so the app pins 1.92 or later. Its toolchain choice follows G, so A0 does depend on G in part.

**N4 (P:270-271).** A8 could also watch `2e8a:0003` (RP2040 BOOTSEL, same header line 20) and the fork's runtime VID:PID, as recon R-app-infra §4 suggests.

**N5 (P:75-76).** Liana's use of `jsonrpc` was taken from the recon and not re-checked here. The decision does not depend on it.

## Totals

Critical 0 · Important 6 · Minor 14 · Nit 5.
