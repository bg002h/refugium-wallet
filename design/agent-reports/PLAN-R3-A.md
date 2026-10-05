# PLAN-R3-A: facts and feasibility review of IMPLEMENTATION_PLAN_mr_gui_v1.md (draft 4)

Reviewer: independent adversarial reviewer, lens A (facts and feasibility), round R3, 2026-10-05.

**Inputs**
- Plan: draft 4, refugium-wallet main 4dbc7f7. Diff read against draft 3 (818a4fe).
- UI spec: draft 20.
- Prior report: PLAN-R2-A (0C/5I/6M/5N).

**Sources checked**
- mr build `mr-head` 5bb4eea (`MR/`).
- mr1 master 6605fdbf.
- mnemonic-engrave ba03958 (`ME/`).
- Fork be00ef8 (`FORK/`).
- Pimoroni product pages and forum (web).
- Local experiments with cargo and rustc 1.97.

## Verdict

**NOT GREEN: 0 Critical, 2 Important, 6 Minor, 1 Nit.**

R2-A I1, I2, I4 and I5 are folded correctly, with one exception: the board draft 4 names for I5's fold cannot be bought at the stepping it requires (I1 below). The I3 fold (the D13 boundary) is the right shape. But it cannot be drawn "by module" on mr-codec's actual layout, and A0d's API check, as worded, misses seed-capable items (I2 below).

## 1. R2-A Importants: fold check

| R2-A | Draft-4 fold | Status |
|---|---|---|
| I1 boot ROM refusal | S4: every erase, read and verify uses the explicit 16 MB range; a refused range counts as an unknown image (condemned); `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE` and `FLASH_DEVINFO` are compared with H0's retail values; S4 tests a partition-table image; UI draft 20 §4.4 (UI:357-361) | **Closed.** S4 covers the per-session image check, since S4 owns "provisioning and image check". The §3a row is stale (m5). |
| I2 A0/S1 used M0d's feature early | A0d (Depends A0, M0d); A0 has no dependencies; S1 builds its placeholder without the feature until A0d | **Closed.** Scripted check: H0 → A3a → A0 → (none). H0 no longer waits on the M0 chain. |
| I3 one `Seed` type | M0d draws the boundary "by module"; `hot_public_record` is the one online seed call; A0d adds a rustdoc-JSON API listing | **Partly closed. See I2.** |
| I4 me commits per mr-codec rev | E1: injected validator, and me's library has no mr-codec dependency; E2: the md-codec bump rule | **Closed.** Experiment: an optional dependency behind an unenabled feature of a dependency does not enter the app's `Cargo.lock`, so the codec check stays clean. md-codec is still a git rev on both sides (mr `6cf6599` = 0.48.4; me `cf35d61` = 0.47.0, `ME/crates/me-cli/Cargo.toml:35`). So the codec check is red until E2 re-pins me. E2's Done-when already requires one md-codec. The process rule is acceptable, as option (d). On the trait's shape, see m3. |
| I5 Pico Plus 2 fails precheck | S4 retail-mimic preparation, A4 stepping, PD row on SeedHammer #2 only, E3a rehearsal profile, §9 item 5 | **Mechanism closed. The part is not:** see I1. |

## Important

### I1. "Pico Plus 2 boards (A4 stepping)" cannot be bought: Pimoroni's Pico Plus 2 ships A2, and only the Pico Plus 2 **W** is A4 (P:614-617, §7 board table P:815-818, §3a P:170)

**Evidence.**
- shop.pimoroni.com/products/pimoroni-pico-plus-2 says: "Current stock uses the A2 version of RP2350, which is affected by the RP2350-E9 erratum".
- forums.pimoroni.com/t/…/28654 (2026-02-03, Pimoroni staff) says: "Current stock of Pico Plus 2 is still A2 … I wouldn't expect us be making a new batch of those for some time". A new batch of the Plus 2 **W** "will use the revised chip".
- shop.pimoroni.com/products/pimoroni-pico-plus-2-w says: "The current batch uses the latest A4 stepping of RP2350". That board is an RP2350B with 16 MB QSPI flash and 8 MB PSRAM, plus an RM2 radio.

**Why it matters.**
- The A4 requirement is legitimate:
  - SeedHammers are A4 (`ME/design/HARDWARE_INVENTORY.md:25-26`);
  - picotool's erase path differs on A2;
  - A2 and A4 boot ROMs differ.
- But S4's mimic step "runs only on Pico Plus 2 boards (A4 stepping)". As written, its Done-when ("a retail-mimic Pico Plus 2") cannot be met with a part that can be ordered today. An implementer who buys a "Pico Plus 2" gets A2 boards. Either the A4 gate silently lapses, or the rehearsal stalls.

**Fix.**
- Name the Pico Plus 2 W (A4, 16 MB RP2350B), or "any 16 MB RP2350B board at A4", in S4, §3a and §7.
- Make "revision: A4" from `picotool info -a` the mimic script's first refusal.
- Note the W's PSRAM (CS1) and RM2: the mimic must still write retail `FLASH_DEVINFO` (m4); the radio is irrelevant in BOOTSEL.
- §9 item 5 names the part.

### I2. The D13 boundary cannot be drawn "by module" on mr-codec's actual layout, and A0d's API check, as worded, passes a build that keeps seed-capable primitives (P:280-292, P:422-430)

**Evidence: modules mix the online and the gated items.**
- `Seed` appears in `bip85`, `export`, `history`, `hot`, `kits`, `seatkey`, `plates` and `seeds` (grep of `MR/crates/mr-codec/src`). Each of these modules also holds items the online build needs:
  - `hot.rs`: `hot_seat_test`, `with_hot_letter`, `opens_soon`, `derivation_path`;
  - `history.rs`: `HistoryCard`, `disproof_text`;
  - `export.rs`: every descriptor and scan helper;
  - `seeds.rs`: `SeedLanguage`, `match_word` (`:480`, word-by-word entry in the hot-seed field), `valid_lists` (`:588`), `letter_of` (`:1374`), `word1_letter` and `check_word1` (`:1567-1590`), and `looks_like_seed` (`:1023`, M0f's matcher).
- So the gate is per item (`#[cfg(feature = "sitting")]` on dozens of items across about eight modules), plus making `Seed` itself non-public without the feature. Removing modules does not do it.

**Evidence: items A0d's wording does not catch.**
- `Seed::from_entropy(language, entropy: &[u8], passphrase: &str) -> Result<Seed>` (`seeds.rs:673`) is a public constructor. It *returns* a `Seed` from raw entropy; it does not *accept* one.
- `bip85::derive_entropy(master: &Xpriv, …)` and `bip85::bip39_entropy(master: &Xpriv, …)` (`bip85.rs:64`, `:82`) are seed-engine primitives over a master private key. None of `Seed`, `SeedSet`, a passphrase or an ms1 string appears in them.

**Evidence: type-blindness.**
- "A passphrase or an ms1 string" is `&str` in every signature (`read_ms1(n, s: &str)` `:402`; `join_ms1_groups(&[&str])` `:362`; `from_entropy`'s `passphrase: &str`).
- A rustdoc-JSON listing cannot tell these from any other `&str`. The check can only work by parameter-name heuristics.

**Evidence: toolchain.** rustdoc JSON is unstable. On rustc 1.97, `cargo rustdoc -- --output-format json` fails with "the -Z unstable-options flag must be passed". The plan pins stable 1.92 (P:409), so A0d needs a pinned nightly (or `RUSTC_BOOTSTRAP`), and the JSON format version moves between nightlies.

**Fix.**
- M0d states that the gate is per item, and that `Seed`, `SeedSet` and every `Xpriv`-taking item are not public without `sitting`.
- A0d asserts that no public item (functions, methods, trait impls, fields) *mentions* `Seed`, `SeedSet`, `Xpriv` or BIP-85 entropy in inputs **or outputs**, except `hot_public_record`. It adds a committed allowlist with a disposition for every public item taking `&str`, `String`, `&[&str]` or `&[u8]` in `seeds`, `bip85`, `kits`, `seatkey` and `hot`. A new such item fails CI until it is reviewed.
- Pin the nightly that produces the listing (or use `cargo public-api` with a pinned nightly).

## Minor

**m1. `hot_public_record(words) -> HotRecord` cannot do the "index check" or produce the "hot seat key" from words alone (P:282-285).**
- A BIP-85 child's words do not encode its index, so the online build can check only a stated index against a floor.
- mr's floor is `history::floors(parent: &Seed, …)` (`history.rs:477`). It confirms or disproves each card with the parent seed, so under I2 it is gated.
- UI §4.6.4 wants a seed-free floor "from every card … (confirmed or not)", which no phase delivers.
- The hot seat key needs the card's hot-seat path and the network.

**Fix:** a seed-free `hot_floor(cards, retired, parent_letter)` in M0c or M0d (conservative: no disproof), and `hot_public_record(words, index, hot_seat_path, network)`. Note that the online floor can exceed mr's when a card would be disproved.

**m2. `letter_check` ("a seed's letter … and fingerprint", UI:161) carries no Online or Sitting label.** M0c lists it ungated. A fingerprint needs the whole seed, so either it is a second online seed call (against "exactly one") or it is sitting-only. State which. A word-1-only form gives the letter without the fingerprint.

**m3. E1's "validator … a trait object" must be more than a validity predicate (P:322-328).**
- me's md1 and mk1 admission needs chunk identity, to group a set (`chunk_key`, `ME/…/sysw/record.rs:269-…`), and a set-level decode verdict for the partial-set rule (`mdmk_unconfirmed_why`).
- The injection must also reach `classify_with`. Today `classify(record)` is context-free and has 41 callers. `Admission` derives `Copy`, `Default` and `PartialEq` (`sysw/mod.rs:281-300`), so a `&dyn` field breaks `PartialEq`.
- A trait with `is_mr1`, `chunk_key` and `decode_set` suffices; say so, and say where it is threaded (a parameter or a process-global registration).
- me's own release builds and CI must enable `mr1-cli`, or the `me` binary cannot pack mr1.

**m4. The retail-mimic list (key, secure boot, white label, page locks) omits rows the precheck now compares (P:609-616).**
- The omitted rows are:
  - `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE` and `FLASH_DEVINFO`, added by draft 4 itself;
  - the full `CRIT1` value;
  - `USB_BOOT_FLAGS`;
  - the white-label raw-row layout.
- The factory path is firmware-side: `LockBoot` → `writeOTPValues` → `otp.EnableSecureBoot` (`FORK/cmd/controller/platform_sh2.go:553-560`, `:724-752`). It writes strings in its own order and row placement (`driver/otp/otp.go` `WriteWhiteLabelString`), and it never writes the page locks.
- So the mimic's source must be H0's raw read, not "as the factory does". Its read-back must be the precheck itself.
- This becomes Important if H0 finds `FLASH_DEVINFO_ENABLE` set on retail: the I5 unreachability would then return.

**m5. The §3a row (P:170) is stale.** It still says "the top sector is erased" unconditionally, and its Done-when names a "Pico Plus 2". It should point to S4's refusal rule and the A4 board.

**m6. Mimic boards: which key goes in slot 1, and custody.** With SeedHammer's production hash in slot 0 and, if S4 burns it, the fork key `846aa289…` in slot 1, a mimic board passes the precheck and image check and is distinguishable only by CHIPID. Record each mimic board's CHIPID in the inventory as rehearsal-only, and dispose of the boards. If a rehearsal key goes in slot 1 instead, S4 needs a profile row for it.

## Nit

**n1.** S7 is placed between S4 and S5 in the text (P:626).

## 2. Claims verified correct

- **`FLASH_DEVINFO` and `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE`** are real boot-ROM inputs (R2-A citations). The default CS0 is 16 MB when the flag is clear.
- **Board version.** `boardVersion()` gives "5" on RP235xB (`platform_sh2.go:755-766`). The SeedHammer production key hash `c8314536…` is public (`:72`) and burnable.
- **Retail OTP state.** Retail pages 1 and 2 have `LOCK1` = 0x040404: `LOCK_NS` read-only and `LOCK_BL` clear (`HARDWARE_INVENTORY.md:88`). So the bootloader can still write, and the mimic and the later S4 burns stay feasible.
- **§6 table against the Depends lines.** All 58 rows match the body's Depends lines (scripted), A0d and S7 included.
- **Cycles.** No cycle. Every phase is upstream of R4 (F8 is outside the table).
- **Chain lengths.** The longest chain is 13 phases to R2 and 15 to R4.
- **S7.** Coherent: its dependencies (S3, U4, A0d, F9) feed R2 and R4, and its go-ahead is in §9 item 13.

## Totals

Critical 0 · Important 2 · Minor 6 · Nit 1.
