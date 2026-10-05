# PLAN-R2-A: facts and feasibility review of IMPLEMENTATION_PLAN_mr_gui_v1.md (draft 3)

Reviewer: independent adversarial reviewer, lens A (facts and feasibility), round R2, 2026-10-05.

**Inputs**
- Plan: `refugium-wallet` main 818a4fe, draft 3, cited `P:<line>`. Diff read against draft 2 (6be9497).
- UI spec: draft 19, cited `UI:<line>`.
- Prior report: PLAN-R1-A.md (0C/6I/11M/5N).

**Sources checked**
- mr build `mr-head` 5bb4eea (`MR/`).
- mr1 master `origin/master` (now 6605fdbf, PR 37; the plan's baseline is 1f53d2e).
- mnemonic-engrave ba03958 (`ME/`).
- Fork be00ef8 (`FORK/`).
- picotool sources at tags 2.3.1 and 2.2.0-a4 (`main.cpp`, `model/`).
- raspberrypi/pico-bootrom-rp2350 master (`BR/`).
- TinyGo v0.41.1 `targets/` and `src/machine/board_pico_plus2.go`.
- async-hwi master.
- The Rust Reference `src/abi.md`.

**Experiments**
- A scripted cycle and reachability check of the §6 table.
- A local Cargo experiment (cargo 1.97) on git-rev duplication and `[patch]`.

## Verdict

**NOT GREEN: 0 Critical, 5 Important, 6 Minor, 5 Nit.**

All six R1-A Importants are folded, and the folds are correct as far as they go. Draft 3's new mechanisms open five gaps:
- The explicit-range erase still depends on what the flash image permits. The RP2350 boot ROM checks partition-table permissions on every BOOTSEL erase and read.
- The D13 feature is consumed by A0 and S1 before M0d creates it.
- The D13 boundary ("calls that take a cold seed") cannot be drawn on mr-codec's single `Seed` type. The online app needs that type for the hot seed.
- "One mr-codec copy" needs a lockstep mnemonic-engrave commit for every mr-codec rev the app takes. Cargo's `[patch]` cannot bridge it; this was checked.
- A fresh Pico Plus 2 cannot pass S4's precheck, so the end-to-end rehearsal is not executable as written.

## 1. R1-A Importants: fold check

| R1-A | Draft-3 fold | Status |
|---|---|---|
| I1 heuristic erase | §3a explicit range `-r 0x10000000 0x11000000`, `save -r`, 8 MiB boot-page test (P:165, P:580-582) | **Closed as to the heuristic.** Verified: with `-r`, neither 2.3.1 nor 2.2.0-a4 calls `guess_flash_size` (2.3.1 `main.cpp:5154-5159` erase, `:4949-4962` save; 2.2.0-a4 the same branch). The range check accepts the end address: `get_memory_type` treats `addr <= flash_end()` as flash, and `FLASH_END_RP2350 = 0x12000000` (`model/addresses.h:10`, `model/model.h` flash case). Erase rounds to 4096-byte sectors and save to 256-byte pages. **New residual: I1 below** (the boot ROM can still refuse the range). |
| I2 4 MB rehearsal board | Pico Plus 2 for S4, planted payload at `0x10E00000`, §7 board table, §9 item 5 (P:580-583, P:760-762, P:812) | **Closed as to flash size.** Verified: TinyGo `targets/pico-plus2.json` has `"inherits": ["rp2350b"]` and `--defsym=__flash_size=16M`. **New residual: I5** (the board cannot pass the precheck). |
| I3 D13 feature | M0d `sitting` feature in mr-codec, off by default, `mr-cli` enables it; compile-fail test; E1 `default-features = false`; A0 runs `cargo tree -e features` on the release invocation, plus a `#[used]` marker as positive and negative control; R1 re-runs it (P:271-280, P:307-310, P:395-402, P:653) | **Mechanism correct.** Resolver 2 and 3 unify features only across the packages selected for the build, and never fold dev-dependency features into a normal build. So the online `mr-gui` gets `sitting` only if a selected package enables it, and the release-invocation check catches that. Note that me's `default-features = false` is not what keeps `sitting` off, since it is off by default anyway; what keeps it off is that nothing enables it. **Residuals: I2, I3, m1, m2.** |
| I4 ms-codec copies | A0 names ms-codec as the exception: no type crosses (P:391-395); risk 3 | **Closed.** Verified: mr has `ms-codec = "0.9"` (crates.io) and me has git `e5dff6f9` (0.10). me's library exposes no item that names an `ms_codec` type (`grep "pub.*ms_codec" ME/crates/me-cli/src` finds nothing; every use is internal: `seal/record.rs`, `sysw/mod.rs`, `bundle.rs`, `composer_records.rs`). The app hands me only public strings. Scope nit at n2. |
| I5 graph dead ends | §6 rewritten | **Closed.** See §3: no cycle, and every phase except F8 is upstream of R4. |
| I6 shim route | Not in v1 (erratum 9, P:143-146, P:545; UI draft 19 §4.6.2) | **Closed.** |

## 2. New draft-3 claims verified as correct

- **TinyGo runtime USB id (A8, P:479-480).**
  - `targets/rp2350.json` has `"serial": "usb"`.
  - `targets/rp2350b.json` and `pico-plus2.json` have `"serial-port": ["2e8a:000f"]`.
  - `board_pico_plus2.go:91-92` sets `usb_VID = 0x2E8A`, `usb_PID = 0x000F`.
  - The fork pins TinyGo to tag v0.41.1 (`FORK/flake.nix:43-56`). `build-firmware` passes no `-serial` flag (`:80`, `:118`); only `flash-firmware` uses `-serial=uart` (`:144`).
  - So the claim is true.
- **Pico Plus 2 is a 16 MB RP2350B.** Verified (above, and `ME/design/HARDWARE_INVENTORY.md:150-154`).
- **`--lockup-slot` and `--lockup-no-window`.**
  - Both exist in mr1 master: `create` synopsis `SPEC_refugium_mr1.md:11027-11028`; `member` `:12666`; `address` `:12968-12969`; the hand-out re-test `:9773-9797`; kit notes naming the per-row hand-out consents `:11665-11666`.
  - Both are built in `mr-head` (`MR/crates/mr-cli/src/handout.rs:77-104`, `GuardArgs`).
- **Jade QEMU over TCP (A3a).** async-hwi `src/jade/mod.rs`:
  - `#[async_trait] pub trait Transport: Debug` with one generic `request` method (`:388-395`);
  - `pub mod api` (`:1`);
  - `pub enum JadeError` (`:514`);
  - `Jade::new(transport)` is `pub` (`:45-53`).

  An in-house `TcpStream` transport is implementable. The Blockstream/Jade README documents serial over TCP on port 30121 (R1-A).
- **Modem driver names (S1, UI draft 19).** `option`, `qcserial`, `qmi_wwan`, `cdc_mbim` and `cdc_acm` are real Linux module names. `ppp` is `CONFIG_PPP` / `ppp_generic`; see n1.
- **A9a's `mr create --help` test.** Feasible. `CreateArgs` (`MR/crates/mr-cli/src/create.rs:58`) has no `hide = true` argument. The only hidden item is the `Vectors` subcommand (`main.rs:115`). The global `--network` (`main.rs:43`, `default_value = "main"`) appears in subcommand help. The cycle in A9a's Done-when is separate (m4).
- **`cargo tree -e features -i mr-codec`.** This is a valid invocation. It honours `-p`, `--target`, `--features` and `--no-default-features`, so it can mirror a release invocation.
- **Erratum 7, "one string is the board revision".** `FORK/cmd/controller/platform_sh2.go:755-766`: `boardVersion()` returns the stored SCSI version string, otherwise "4" for RP235xA and "5" for RP235xB. It is the package, which retail SeedHammers share ("5").

## Important

### I1. The explicit-range erase and the image check's flash read can be refused by the flash image: the boot ROM enforces partition-table NSBOOT permissions and OTP flash bounds (P:165, P:572-583; UI:370, UI:446-449)

**Claim.**
- §3a: "S4 always passes an explicit range … `picotool erase -r 0x10000000 0x11000000`, then `picotool save -r` over the same range; the top sector is erased".
- S4: "explicit-range whole-flash erase (§3a)".

**Evidence.** Every BOOTSEL (PICOBOOT/nsboot) flash erase, read and program goes through the boot ROM's checked flash call at the "bootloader" security level:
- `BR/src/main/arm/varm_s_from_ns_hardened_buffer_wrappers.S:148-191`: `s_from_nsboot_varm_flash_sector_erase`, `_read_data` and `_page_program` each use `CFLASH_SECLEVEL_VALUE_BOOTLOADER`.
- That call checks the span against the resident partition table's NSBOOT permission bits and returns `BOOTROM_ERROR_NOT_PERMITTED` on a miss (`BR/src/main/arm/varm_checked_flash.c:85-97`).
- Unpartitioned space takes its permissions from the partition table's own `unpartitioned_space_permissions_and_flags` (`varm_flash_permissions.h:53-65`).
- The span must also lie inside the flash size the boot ROM believes, taken from OTP `FLASH_DEVINFO` when `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE` is set, and otherwise defaulting to CS0 = 16M:
  - `varm_generic_flash.c:722-735`;
  - `native_generic_flash.h:98-112`;
  - `varm_boot_path.c:721-728`.
- picotool knows about this. It prints NSBOOT permissions (`main.cpp` 2.3.1 `:3590-3601`) and reports "flash size … not determined due to access permissions" (`:4105`, `:4242`).

**Consequences.**
1. An image that ships a partition table denying NSBOOT write (on a partition, or on unpartitioned space, which also covers the sector the table sits in) makes `erase -r` stop partway. picotool throws at the first refused sector.
2. Denying NSBOOT read makes `save -r` and `picotool verify` fail.
3. An OTP `FLASH_DEVINFO` with CS0 below 16 MB makes every access above that size out of bounds. The precheck list (UI:363-369, P:325-326) does not include `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE` or `FLASH_DEVINFO`.

All of these fail loudly, not silently. But §3a's "always … the top sector is erased" is false for exactly the hostile image the check exists for. Neither the spec's provisioning failure list (UI:403-414) nor the image-check rows (UI:466-500) say what an erase refused, or a flash range that cannot be read, means. An implementer could map it to "install again" (UI:411) or to "retired" instead of condemned. A board in this state also cannot be recovered with picotool.

**Fix.**
- §3a and S4: any refused erase, read or verify in the range (NOT_PERMITTED or out of bounds) counts as an unknown image, so the engraver is condemned. This mirrors "any OTP row the check cannot read counts as a mismatch" (UI:352-353).
- Add `BOOT_FLAGS0` (the `FLASH_DEVINFO_ENABLE` bit) and `FLASH_DEVINFO` to the expected OTP state, with H0 recording the retail values.
- S4's Done-when provokes an image whose partition table denies NSBOOT write or read on unpartitioned space and on the payload region.
- State that the per-session image check also reads by explicit range, never `save -a`.
- File the row as a spec change (UI §4.4).

### I2. A0 and S1 consume M0d's `sitting` feature, but neither depends on M0d. This also puts H0 behind the library chain (P:395-402, P:539-546, P:685, P:703-706, P:716, P:742-744)

**Claim.**
- A0: "Depends: none". Its Done-when includes "the D13 checks run in CI, the D13 checks failing on a deliberately mis-featured build", plus a `#[used]` marker "present in the Sitting build".
- S1: "`mr-gui` built with `mr-codec`'s `sitting` feature (a placeholder binary until U4)", depending on A0 and E3a.
- §6 lists A0 as "start at once".

**Evidence.**
- The feature is created by M0d (P:271-277). `mr-codec` has no `[features]` table today (`MR/crates/mr-codec/Cargo.toml`).
- Cargo refuses a dependency declaration that names a feature the package does not have, so the Sitting build cannot be expressed until M0d's rev exists. Neither can A0's positive control.
- No phase delivers the marker static. To prove that *mr-codec's* feature resolved, it must live in mr-codec, and M0d's Delivers/Done-when do not list it.
- Edges: A3a depends on A0 (P:431, P:706), and H0 depends on A3a (P:217, P:685). If A0 waits for its Done-when, H0 (Brian's bench, which gates E3b, A3b, S2, S4, U0 and U3) waits on M-1 → M0-pre → M0a → M0b → M0c → M0d. The plan instead wants H0 "early" (P:169, P:791-792).

**Fix.**
- Split the phase: A0 keeps the workspace, reproducibility and codec checks; a new A0d ("D13 checks", Depends M0d) gates S1's Sitting configuration, U4 and R1.
- M0d delivers the marker in `mr-codec` under `sitting`.
- Add M0d → A0d → S1 (or let S1 build its placeholder without the feature and add the feature at A0d) to the §6 table.

### I3. The D13 boundary, "every call that takes a cold seed … sits behind `sitting`", cannot be drawn on mr-codec's API: the online app needs the same seed type for the hot seed (P:275-277, P:282-286, P:395-399; UI:114, UI:1047-1058)

**Evidence.**
- mr-codec has one `Seed` type for every seed (`MR/crates/mr-codec/src/seeds.rs:646`). It is parsed by `read_seeds` (`:1128`) and `read_ms1` (`:402`).
- The hot-child calls take it:
  - `hot_entry(parent_letter, child: &Seed)` (`hot.rs:292`);
  - `hot_child_choice` (`hot.rs:275`);
  - `Seed::xpub_at` (`seeds.rs:740`);
  - `letter_of` (`seeds.rs:1374`).
- UI §4.6.4 requires the **online** app to take the hot child's words in the hot-seed field and compute:
  - its letter ("When the typed child's letter is not free, the field says so");
  - the index against mr's floor;
  - the public record (index, letter, fingerprint, first BIP 86 address) that the plan carries (UI:1047-1058).
- M0e mints from that public record online.
- mr1's `create`, `member` and `address` also accept `--seeds`/`--passphrase` (mr1 master `:11033`, `:12662`, `:12964`). M0b and M0c move those verbs into the library before M0d exists, so seed-taking entry points land ungated first.

Whether a seed is "cold" is a property of the caller, not of the type. The implementer must therefore either:
- gate `Seed` and `read_seeds`, which breaks the hot-seed field and M0e; or
- leave them ungated, so the online binary keeps a general BIP-39 seed reader, and A0's check proves only that a named feature is off.

**Fix.** M0d names the single seed call the online build keeps, for example `hot_public_record(words) -> HotRecord`: one seed, no passphrase, no `SeedSet`, no ms1. Everything else goes behind `sitting` by module:
- `read_seeds`, `SeedSet` and `read_ms1`;
- the passphrase paths;
- the seed variants of `create`, `hand_out` and `verify_set`.

A0d adds a public-API listing of `mr-codec` without `sitting` (rustdoc JSON or `cargo public-api`) and asserts that no other item accepts `Seed`, `SeedSet`, a passphrase or an ms1 string.

### I4. "One `mr-codec` copy" requires an mnemonic-engrave commit for every mr-codec rev the app takes, and Cargo `[patch]` cannot bridge two revs of one git source (P:307-312, P:391-392, P:463)

**Claim.** E1: "me validates mr1 strings through `mr-codec` by git rev … the rev matches the app's". A0's check fails on more than one copy.

**Evidence (local experiment, cargo 1.97).**
- An app depending on `dep` at rev R2, plus a path crate `me` depending on the same git URL at rev R1, gives two packages. `cargo tree -d` lists both `dep?rev=aa39…` and `dep?rev=d6b5…`.
- Adding `[patch."<same url>"] dep = { git = "<same url>", rev = R2 }` is refused: `error: patch for 'dep' points to the same source, but patches must point to different sources`.
- Cargo canonicalises a trailing `.git` and GitHub case, so respelling the URL does not help either.

The app moves mr-codec through M-1, M0a, M0b, M0c, M0d, M0f, M0g and M0e, plus fixes. A6 and E1 put me in the graph from A6 onwards, so each move needs a reviewed commit in mnemonic-engrave (E-lane thread) before A0's check is green again. md-codec has the same coupling through E2. No phase, FOLLOWUPS id or risk owns this recurring step.

**Fix.** Pick one:
- (a) me's mr1 admission takes a validator the app injects (a trait or function value), so me has no mr-codec dependency;
- (b) split the mr1 string layer, frozen at M-1 as E1 already assumes ("string layer stable"), into its own small crate that me and mr-codec both use, so its rev rarely moves;
- (c) the app depends on a vendored path copy of mr-codec and patches me's git source with it (a different source, which Cargo accepts), with A0 checking that the path copy equals the pinned rev;
- (d) make the lockstep bump an explicit exit item of each M0x phase with an owner.

### I5. A fresh Pico Plus 2 cannot pass S4's precheck, so "rehearsed end to end on a … Pico Plus 2" is not executable as written (P:572-583, P:760-762; UI:344-353, UI:363-369)

**Claim.** S4's Done-when: rehearsed end to end on a 16 MB RP2350B (Pico Plus 2) with every failure row provoked, then on SeedHammer #2.

**Evidence.** The precheck refuses anything but the retail SeedHammer state:
- slot 0 holds SeedHammer's hash;
- secure boot is on;
- slots 2 and 3 are empty;
- `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR` and the white-label structure hold the retail values H0 records (UI:344-353, UI:363-369).

A new Pico Plus 2 has an empty slot 0, secure boot off and no white label, so step 1 refuses it ("Someone has changed this SeedHammer"). Steps 2 to 6 and every later failure row are then unreachable.

Making the board look retail is feasible but irreversible, and no phase lists it:
- burn the public SeedHammer production key hash `c8314536…` (`signKeyHash`, `platform_sh2.go:72`, per `ME/design/HARDWARE_INVENTORY.md`) into slot 0, with its valid bit;
- turn on secure boot;
- write the white-label structure as the factory does (`writeOTPValues`, `platform_sh2.go:724-752`). `boardVersion` gives "5" on RP235xB, so the strings can match.
- Copy the retail page-lock state (`PAGE1/2_LOCK1 = 0x040404`, inventory).

E3a's precheck rehearsal on a **4 MB Pico 2** cannot ever match: RP235xA yields board version "4", not the retail "5". mnemonic-engrave's own precedent used rehearsal keys, which is a separate expected-state profile.

Two other gaps:
- "Image install and PD boot check" has no PD supply or display on a bare board.
- The stepping is unpinned. SeedHammers are rev A4, and picotool applies the RP2350-E10 workaround only on A2 (`main.cpp` 2.3.1, `erase_command::execute`: `if (model->chip_revision() == rp2350_a2) con.exit_xip()`).

**Fix.**
- S4 (and E3a) gain a "retail-mimic preparation" step with its own script and read-back.
- Or define a rehearsal expected-state profile, and state which rows it cannot prove.
- §7 requires A4-stepping boards.
- The PD-boot row is proved only on SeedHammer #2.
- §9 item 5 covers the extra burns.

## Minor

**m1. The `#[used]` positive control may fail on a correct Sitting build (P:398-399).** The Rust Reference (`src/abi.md`, `abi.used.intro`): `#[used]` "forces a static to be kept in the output object file (.o, .rlib, etc., excluding final binaries) … The linker, however, is still free to remove it." rustc links binaries with section garbage collection, so an unreferenced marker in a dependency rlib can vanish from the Sitting binary. That is fail-closed (CI red), but it is a check that cannot pass reliably.

**Fix:** reference the marker from sitting-only code that `main` reaches (for example `std::hint::black_box(&MARKER)` in the Sitting entry), or drop the binary control and rely on the feature graph plus I3's public-API listing.

**m2. M0d's compile-fail test fails under mr's own suite invocation (P:278-280).** In mr's workspace, `cargo nextest run --workspace` selects `mr-cli`, which enables `sitting`, so `mr-codec` is built with the feature (unification across selected packages). The trybuild "absent without the feature" case then compiles and fails.

**Fix:** run that test as `-p mr-codec` (no `mr-cli` selected) in a separate CI job, and say so in M0d.

**m3. `hand_out`'s guard list and A2's "two ways out" do not match mr1 and the library's `Consents` (P:262-269, P:420-424).**
- `mr-cli`'s `GuardArgs` carries seven consents: `open_slot`, `accept_clamped`, `reorder_slot`, `lockup_slot`, `lockup_no_window`, `accept_deadline`, `beyond_horizon` (`handout.rs:77-118`). mr1 also has `--accept-unconfirmed-seeds` and `--compromised` on `member` and `address` (`:12662-12668`).
- M0c's tests cover four of these; the deadline guardrail (mr1 `:9926-9944`) and the e_hi refusal (`:10030-10052`) are untested.
- A2's "a refusal carries its two ways out ('consent now' in Advanced …)" read generically would offer `--accept-deadline` or `--beyond-horizon` as "consent now". UI §7 Receive limits it to the reorder and lock-up refusals (UI:1351-1355).

**Fix:** a disposition row per hand-out consent (recorded, confirmed per hand-out, or never offered), and M0c tests for each refusal.

**m4. A9a's Done-when forms a cycle with M0b (P:487-490, P:688).** "M0b's API carries exactly the offered flags" cannot hold before M0b exists, and M0b depends on A9a. Move that clause to M0b's Done-when.

**m5. E3a's "explicit-range erase and save (§3a)" on 4 MB Pico 2 boards passes vacuously (P:327-330).**
- The boot ROM's default device info is CS0 = 16M (`BR/src/main/native/native_generic_flash.h:98-102`), so a 16 MiB range is in bounds on a 4 MB part.
- Addresses alias, which is the inventory's documented trap (`HARDWARE_INVENTORY.md:109-115`). The dump reads all 0xFF from aliases.

**Fix:** on Pico 2 boards, use a 4 MiB range or no erase at all. The 16 MiB erase is proved only on the Pico Plus 2 (S4).

**m6. A3a's "transcript recorder around the transport" does not exist for Coldcard (P:427-432).** async-hwi's `Coldcard` wraps `coldcard::Coldcard` over hidapi directly (`src/coldcard.rs:15-46`). Only Jade has a `Transport` trait. Coldcard transcripts must be recorded at the `HWI` trait. State it, so that H0 records at that layer.

## Nit

**n1 (P:540-542, UI §4.6.2).** S1's list says "USB-serial modem drivers", while UI draft 19 names `option`, `qcserial` and `cdc_acm`. `cdc_acm` is a USB class driver, not a usb-serial one. PCIe WWAN modems (`iosm`, `mtk_t7xx`, `mhi_net`) appear only under "WWAN". Give the kernel-config test the exact symbols: `USB_SERIAL_OPTION`, `USB_SERIAL_QUALCOMM`, `USB_ACM`, `USB_NET_QMI_WWAN`, `USB_NET_CDC_MBIM`, `PPP`, `WWAN`, `MHI_NET`, `THUNDERBOLT_NET`, `FIREWIRE_NET`, `USB_USBNET`.

**n2 (P:393-395).** "the online app never handles an ms1 string": the Sitting build also links both ms-codec copies (M0d's ms1 calls through mr-codec 0.9; A6/S5 through me 0.10). The no-crossing argument still holds there, so say "neither build passes an ms-codec type between them".

**n3 (P:23).** mr1 master has moved to 6605fdbf (PR 37) since the 1f53d2e baseline. M-1's re-validation should pick up PRs 36 and 37.

**n4 (P:739).** "M-1 → E2/E1": E2 does not depend on M-1 (P:317, P:695).

**n5 (P:505, P:713).** A9's Coldcard advisory consumes "the version read by A3b", but A9 does not list A3b. This is fine if the advisory is tested from fixtures; say so.

## 3. §6 table check

- **Table against Depends lines.** Each row matches its phase's Depends line: M0b, M0e, E1, E3b, F9, A2, A3b, A6, A7, A9, A10, A11, S1 to S6, U0 to U6 and R1 to R2 were all compared.
- **Cycles.** Scripted check: no cycle. Every phase is upstream of R4 except F8, as P:735 says.
- **Longest chain.** The longest chain to R2 is 13 phases: M-1 → M0-pre → M0a → M0b → M0c → M0g → A2 → A9 → S4 → S5 → U4 → R1 → R2. That is long pole (2) joined to (1)'s tail, consistent with P:739-742.
- **Divergences are in hidden inputs, not the table.**
  - M0d feeds A0's D13 checks and S1 (I2).
  - M0b ↔ A9a through A9a's Done-when (m4).
  - A3b → A9 (n5).

## Totals

Critical 0 · Important 5 · Minor 6 · Nit 5.
