R4-A: 1 Critical / 3 Important / 10 Minor / 6 Nit

# R4 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 5 (084e007)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 752 lines. "UI Lnn" is a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` at 7433a91 ("mr1 Lnn"). Build: `/home/claude/mr-build` at 2a5ff12.
- **Firmware sources:** shallow clones made 2026-10-04 into the reviewer's scratch directory.
  - Blockstream Jade master 9432657 (2026-09-30).
  - Coldcard firmware master 3e32e32 (2026-09-30, release 5.6.3 / 1.5.3Q), including `releases/ChangeLog.md`, `History-Mk.md` and `signatures.txt`.
- **Read in source** (file and line given in each finding):
  - Coldcard: the entropy advisory, Codex32 import, View Secret, Derive Seed B85 and Testnet Mode.
  - Jade: the BIP85 menu and its derivation, the QR-mode menus, and the registration limits.
- Anything I only infer says so.

---

## Part 1. R3 disposition

### R3-A

| R3-A id | Verdict | Notes |
|---|---|---|
| I1 seed checks after the card | HELD | §4.6.5 adds the closing sitting and step 7. §8.1 gates step 8 on its record, and the seed-needing checklist items are ticked only by that record (UI L376-379). Residuals: R4-M4 (`verify` passphrase is not a listed prerequisite, and mr1's interim fallback is ignored) and R4-M3 (child detection is not part of `mr verify`). |
| I2 key records before mint | HELD | UI L230-234 now says `[fingerprint/path]xpub`, and the mk1 strings are minted after the card with `--from-md1`. This matches mr1 L3786-3812 and L3853-3860. |
| I3 seed-free mint losses | HELD | The §4.1 rows (L101-104) list the right losses and give each one a home. The seed plan carries every known seat key, the bundle entries, the sibling and bundle cards and the history inputs (L278-283). The Fingerprints TLV is the default (L539), which matches mr1 L6342 ("which is the default"). Residuals: R4-M3 (detection timing) and R4-M9 (an mr-fixed text is reworded). |
| I4 `plates_to_destroy` mk1 dependency | HELD | UI L565-569 matches mr1 L3789-3803. The stub is the template id, computed from the template alone, including the epoch-0 literals, or the `WalletPolicyId` on a keyed card. |
| I5 D-4 ms1 re-check | HELD | D-4 (L505-508) and §4.6.6 (L386-387). |
| I6 `lettered_seed` | HELD | It is now an app crate (L109-111). `letter_check` is in the library, and the question is §14 item 10. |
| I7 Jade QR-only | HELD | Both costs are stated (L159-165). The fact can now be upgraded from "inferred": Jade's own QR-mode screen reads "Save and encrypt wallet with PIN or scan a SeedQR every session?" (`main/ui/dashboard.c:243-249`). The option as worded misses QR PIN Unlock (R4-M6). |
| M1 letters vs signer | HELD | L235-237 and step 4. |
| M2 sitting plan completeness, rounds | HELD in form | The plan is complete. "Rounds are final" overstates what a step-2 sibling check can know (R4-M2). |
| M3 network test | HELD, with a wording defect | The new definition refuses on loopback (R4-M1). |
| M4 Jade written copy | HELD | Rule 4 (L311-312) loads a Jade only after its plate is verified. "Written copy" is gone (L323). |
| M5 resume | HELD | §4.6.3 rules 1 and 7, and §8.2 L575-577. |
| M6 item 5 omits item 7 | HELD | L729-732. |
| M7 fresh hot seed | HELD | §14 item 2 is closed. |
| M8 signer BIP-85 costs | HELD | §14 item 7 and §4.6.4 route 1. The Q's menu label differs (R4-N4). |
| N1 4.47:1 | HELD | L410. |
| N2 Regtest | PARTLY | Step 4's failure table names Testnet4 and Regtest. §4.3 L151-152 still names only Testnet4 (R4-N1). |
| N3 "stores nothing" | HELD | L255-256. |
| N4 durations from the library | PARTLY | D-3 and step 9 are fixed. Step 1 still writes a literal, "about 409 days" (R4-N2). |

### R3-B (factual findings)

| R3-B id | Verdict | Notes |
|---|---|---|
| C1 card check off the online computer | HELD | Closing sitting (§4.6.5), plan-first confirmation (L258-260) and record digest (L271-274). |
| C2 ms1 plates gate | HELD | Step 4's mint is disabled and §8.1's first bullet. |
| I1 drive channel | HELD | L261-270. |
| I2 crashed sitting | HELD | Rule 1, and rule 7 (*pending*). Rule 7's Coldcard route has a passphrase catch (R4-M7). |
| I3 seed-dependent refusals | HELD | See R3-A I3 above. |
| I4 signer count, heir seeds | HELD | Rule 4 and step 2. This changes a fact §4.6's preamble still states (R4-M8). |
| I5 exposure text | HELD | L224-229. |
| I6 hot seat, compromise flow | HELD in form | The flow contradicts mr1 §7a's "Hot device lost or stolen" recipe (R4-I1). |
| I7 one seed, purpose | HELD | BIP 86 account 0 matches mr1 L3477-3478. One child per profile through `--hot-on` creates R4-I2. |
| I8 restoring the spending wallet | HELD | §4.6.6. |
| I9 hot words across the reboot | HELD | §4.6.4. |
| I10 sitting environment | HELD | Live image. Loopback wording: R4-M1. |
| I11 to I15 | HELD | |
| M1, M2, M8 | HELD | |

Totals: R3-A 17 held (2 with residuals noted), 2 partly, 0 not held, 0 regressed. One wording defect was introduced (R4-M1). R3-B factual items all held, two with new factual defects (R4-I1, R4-I2).

---

## Part 2. New findings

### Critical

#### R4-C1. Coldcard's 2026 entropy advisory: seeds generated on Coldcards from 2021 to July 2026 must not be used, and the spec's "existing" and "made on the signer" routes let them in

**Where:**
- §4.6.3 rule 2, "Existing" and "Made on the signer" (UI L296-303), the latter "with mr1's throwaway-seed warning".
- Step 2 (L537).
- §4.3, which names Coldcard as a signer but sets no minimum firmware.

**What is true** (read in source, Coldcard `releases/ChangeLog.md` L1-12 at 3e32e32):
> "## July 2026 Security Advisory — Versions from 2021 to July 2026 had a bug which produced poor entropy. Any secrets generated on a COLDCARD in that period should be regenerated and funds moved on chain **immediately**. Master seeds can only be trusted from releases **after** these levels: 5.6.0 (Mk4, MK5), 1.5.0Q (Q1), 4.2.0 (Mk3), 6.6.0 (Edge Mk/Q)."

The fixes are in `History-Mk.md` "5.6.1 - 2026-08-20". That release is "Improvements to Entropy Generation", and it now requires user-supplied entropy for new master seeds and temporary seeds. The Edge builds 6.6.0X and 6.6.1X are dated 2026-07-31 and 2026-08-31 in `signatures.txt`.

**Consequences:**
- A user's "existing" seed made on a Coldcard in that period is now a known-weak key.
- mr1's "throwaway seed" method takes words 2-23 from a seed the device generated (mr1 L6215-6225). On an affected Coldcard, that method yields a weak cold seed.
- Either seed can fill a seat in a vault meant to last decades, and theft of it is a loss of funds.
- The spec requires Coldcard EDGE but sets no version floor. mr1's firmware facts (L6206-6225) predate the advisory.
- Not affected: completing word 24 from 23 user-supplied words (a checksum only), and BIP-85 derivation (deterministic, but only as strong as its parent).

**Fix:**
1. For an "existing" seed, the sitting asks where and when it was generated. A seed generated on a Coldcard before the fixed releases is refused as a cold seed. The text cites Coinkite's advisory and says: "make a new seed for letter <L>; if it guards coins elsewhere, move them".
2. "Made on the signer" on a Coldcard requires firmware strictly after the advisory's levels: Mk4/Mk5 at least 5.6.1, Q at least 1.5.1Q, Edge at least 6.6.1X. The word "after" in the advisory is ambiguous about the boundary release (6.6.0X itself), so ask Coinkite or take the next release. Step 4 reads the firmware version over USB and refuses a seed whose record says "made on this signer" if the version is below the floor.
3. Tell the mr1 thread, whose "Firmware facts" list must carry the advisory.
4. Re-check Jade, SeedSigner, Passport, BitBox02 and Krux for similar advisories before v1. This review did not.

### Important

#### R4-I1. "Spending wallet compromised" (§7) contradicts mr1's "Hot device lost or stolen" recipe

**Where:** §7 L481-484: "guides the sweep to a fresh child, the child's retirement (`--retire-child`, in a sitting), and, for a setup with a hot seat in its template, opens the move procedure".

**What is true** (mr1 §7a L13197-13327):
- Step (2): "Sweep whatever the cheap hot wallet still holds if you can race the thief, to (a) or (c), and count it as lost". The destinations are a member of another uncompromised card, or a plain cold single-sig waypoint. It is never a new hot child.
- A new child exists only through step (3), a **new set**. That set is made by `create` with `--hot-child`, `--retire-child <parent>/<len>/<i>` for every child that was on the device, and `--compromised <id>` given as `--sibling` for every compromised card. No `--hot-on` to any card whose child was on the device is allowed.
- A cheap-wallet-only card (the UI's default, with no hot seat) "keeps its members … only steps (2) and (3) apply to it". So the new spending wallet still comes from a new card. A child made outside a card's bundle entry is outside the heir's scan and the reserved-index convention (mr1 L3736-3745: "No new wallet may live at a reserved index").
- With one child shared by `--hot-on` (the UI's recommended option), "the first new set takes the new child X′ by the search, and each later replacement is made with `--hot-on <first new set>`" (L13319-13325).
- `--retire-child` is not a stand-alone retirement. It is an input to that `create`, and it is refused without `--hot-child` (L7960-7962).
- The kit notes need the device's line ("device <name>: child <len>/<i> of seed <L>; sets …"). For Refugium, that device is the online computer.

**Fix:**
- Rewrite the action to follow mr1 §7a:
  1. Sweep the hot wallet to a cold destination, (a) or (c), and count the balance as lost.
  2. Stop receiving to it.
  3. Make a replacement card per setup that names the child. That is a seed sitting running `hot_child` with `--retire-child`, `--compromised` and the newest card, then a mint and the closing sitting. The first replacement takes X′ and later ones take `--hot-on` of the first.
  4. For setups where the child fills a seat, open the move procedure, with its deadlines.
- Name the online computer as "the device" in the kit-note line.

#### R4-I2. Reusing the shared hot child (`--hot-on`) still needs the parent seed and a history input, so §12's "no seed sitting" is wrong for setups with a spending wallet

**Where:**
- §12 L700-706: "no seed sitting is needed (unless a new seed, a seed on no signer, or a new hot child is) … a new setup reuses it by mr's `--hot-on`".
- §4.6.1 L215-216, the recommended one-child option.
- §14 item 7, L736-743: "Only `--hot-child` needs the parent seed today".

**What is true:**
- `--hot-on` is a form of `--hot-child`, not an alternative to it. mr1 L8006-8008: "Every `create` or `upgrade` with `--hot-child <L>`, `--hot-on` included, refuses unless it has at least one history input for parent L". `--hot-child` "must be given in `--seeds` (the only way to derive the child)" (L7907-7909).
- With `--hot-on`, "its card must hold the child at the history floor" (L7956-7957). Deciding that relies on parent confirmation of the given cards' child entries ("Disproof wins over `--compromised`", L7987-7994), which needs the parent.
- So under D13, each new setup that reuses the child needs one of these:
  - a seed sitting (`hot_child` in its `--hot-on` form, reading the parent from its ms1 plate or its signer);
  - or an mr1 change that also covers `--hot-on` from the child's public record. Parent confirmation and the floor check then move to the sitting.

**Fix:**
- §12: "a new setup with the spending wallet always needs a seed sitting for the parent (`hot_child` with `--hot-on`), unless §14 item 7 is extended to `--hot-on`".
- Item 7: name `--hot-on` beside `--hot-child`.
- §4.1 `hot_child`: list the `--hot-on` form and its floor check.

#### R4-I3. Coldcard's new "Import Codex32" reads an ms1 string as a raw BIP-32 master seed, which is a different wallet from the Refugium ms1 plate's BIP-39 seed

**Where:**
- §4.6.3 rule 4 (per-device loading guides) and rule 7 (a later sitting reading the signer).
- §4.3 (Coldcard channels).
- §14 item 8 (encoding ms1 on a device).
- §13 and §11 (heir recovery that loads a replacement signer from plates).

**What is true** (read in source):
- Coldcard 5.6.3 / 1.5.3Q adds "Codex32 (BIP-93) secrets … Word wallets split as `cw1`, raw master seeds as `ms1`" (`releases/ChangeLog.md` L22-26).
- Its import path stores an `ms1` secret share as a raw master secret. In `shared/stash.py:67-82`, an HRP other than `cx`/`cw` gives `nv[0] = len(seed)`, the raw master-secret form, not the BIP-39 words form `0x80|…`. The menu is under Advanced > Codex32 > Import Codex32 (`shared/seed.py:1625-1645`, `actions.py:1514-1541`).
- A Refugium ms1 plate holds BIP-39 **entropy** (id `entr`, mr1 L6170-6176).
- So a Coldcard loaded from a Refugium ms1 plate through Import Codex32 gets a different master key: a different fingerprint and every xpub different. A BIP-39 passphrase cannot apply either.
- Step 4's key comparison would catch it before minting. A later re-load, after a lost signer or by an heir, would produce "wrong wallet" errors at the worst moment.
- mr1 has no text about this (grep for "Import Codex32"/"cw1" finds nothing).

**Fix:**
- Every Coldcard guide says: "load seed <L> by typing its 24 words (Import Existing), never by Import Codex32: Coldcard reads ms1 as a raw master seed, which is another wallet".
- Add the same line to the Recovery manual.
- Tell the mr1 and ms1 threads. A Coldcard `cw1` share is the BIP-39-preserving form, which ms1 is not.
- §14 item 8 notes that the device-side encoding must preserve BIP-39 entropy semantics.

### Minor

- **R4-M1. The network test refuses every computer as worded.**
  - Where: §4.6.2 L246-248, "any address that is not link-local".
  - What is true: loopback addresses (127.0.0.1, ::1) are not link-local, so the sitting would never start.
  - Fix: "any address on a non-loopback interface that is not link-local".

- **R4-M2. "Rounds are final" before any key exists.**
  - Where: step 2 L537 and §4.6.3 L279-280.
  - What is true: mr's sibling test (mr1 L10462-10479) compares, in order:
    1. every known key with every new seat's key;
    2. (fingerprint, origin path) when both cards declare fingerprints;
    3. only then (letter, path).
  - At step 2, a seed made in the coming sitting has no key or fingerprint yet, so only the letter fallback can run. For an md1 sibling, which has no seat map, the test refuses as "cannot tell" unless the new seat's key is known.
  - Fix: step 2 runs a conservative pre-check. A (letter, path) match counts as a collision and bumps the round. Existing seeds use their stored records. An md1 sibling needs `--sibling-keys` plus the reused seed's stored record. Say that the mint's own sibling check must then pass, and that a refusal there sends signing seats back to a USB export and seats with no signer back to a sitting.

- **R4-M3. BIP-85 child detection on cold seats is a `create` check, not part of `mr verify`, and it should run before minting.**
  - Where: §4.1 L103 and §4.6.5 L371-373.
  - What is true:
    - mr1 L3763-3766 makes `create` derive each given seed's children and refuse a child on a cold seat. "Without the seeds it prints that children cannot be detected" (build: `hot.rs:579 child_on_cold_seat`; the snapshots print "BIP-85 children cannot be detected…").
    - `mr verify` does no such check (build `verify.rs:232-382`; mr1 L11462-11560).
    - mr's refusal has no override (UI §10.2).
    - The seed sitting already holds every seed and every seat key it computes, plus the plan's other seat keys. So it can refuse before the card and plates are engraved, where the closing sitting finds it only afterwards.
  - Fix:
    - Add child detection to `seat_records` (seed sitting).
    - Keep it in the closing sitting as a re-check.
    - Label it in §4.1 as a `create` check reused, not "mr's closing runs".

- **R4-M4. `verify` with passphrases is not in the prerequisite list, and mr1's interim fallback is not mentioned.**
  - Where: §4.6.5 L378-379, §14 items 5 and 11.
  - What is true: mr1 L9339-9346 already prints a fallback while `mr verify` takes no passphrase: "leave seed <n> out of `--seeds` in every `mr verify` run above and confirm seat(s) @<i>… by its (their) device record(s) in `--keys`". For the hot parent, it says "give the hot child's own words in place of seed <n>".
  - Fix: either list item 11 under item 5 (for any setup with a passphrase seed), or let the closing sitting use mr's fallback until item 11 ships. Note that the fallback confirms those seats by device record, not by seed.

- **R4-M5. The closing sitting types "the `mr1` card", but every kit holds its own engraved copy.**
  - Where: §4.6.5 L358-360.
  - What is true: mr's checklist (mr1 L9356-9361) records the card digest in every kit and checks "each kit's card with `mr verify MR1_CARD --network <net> --digest DIGEST`". Each sealed heir bag holds a copy.
  - Fix: each per-kit run types that kit's copy, or the closing sitting runs `--digest` per copy. Step 6's online read-back alone leaves a copy unchecked off the online computer. Also print the card digest on each kit sheet.

- **R4-M6. The Jade QR-mode option is incomplete.**
  - Where: §4.3 L159-165.
  - What is true (`main/ui/dashboard.c:178-189`, `main/qrmode.c:1599-1838`): QR Mode offers "QR PIN Unlock" as well as "Scan SeedQR".
    - QR PIN Unlock keeps a PIN-encrypted seed. Its PIN-server exchange runs through QR codes and a web page (blkstrm.com/qrpin) on another, online device. That is still a network PIN server.
    - SeedQR mode keeps no seed. It needs a SeedQR, or the words typed at every session, so the seed does **not** live "only on its plate": the SeedQR is another secret copy, which no plate inventory or destroy list names.
  - Fix: split the option into "QR PIN Unlock (seed stored; PIN server reached by a phone or browser)" and "SeedQR (stateless; a SeedQR is an extra secret copy, listed with its storage and destroy rules)". Drop "inferred": the confirm screen's text states it.

- **R4-M7. Coldcard's View Secret shows an xprv, not words, while a BIP-39 passphrase is in effect.**
  - Where: §4.6.3 rule 7 L320-322 ("read from that signer's view-seed screen (Coldcard has one)").
  - What is true: `shared/actions.py:679-688`: "instead just calculated seed + passphrase = extended privkey for all BIP39 passphrase wallets". With a passphrase active, the screen gives no words to type into the sitting.
  - Fix: the guide says to restart the Coldcard and open View Secret before applying the passphrase. Also, Coldcard 5.6.2 rejects non-ASCII passphrases ("Reject non-ASCII BIP-39 passphrases", `History-Mk.md` 5.6.2). mr1 allows NFKD Unicode (L3606-3607), so the sitting's passphrase field warns or refuses when the seed will be loaded on a Coldcard. Jade's on-device keyboard limits are inferred, not read.

- **R4-M8. §4.6's preamble is now false for seeds on no signer.**
  - Where: L205-206 ("A new key round (a move, or a seed reused at the same seat) is a fresh USB export from the signer, not a seed").
  - What is true: since draft 5, heir seeds and other non-signing seeds are never loaded (rule 4, L308-310). A new round for them needs a sitting that reads the ms1 plate.
  - Fix: "… from the signer for a signing seed; for a seed on no signer, a seed sitting reading its ms1 plate".

- **R4-M9. Step 4 rewrites a text mr fixes.**
  - Where: L539, "mr's 'typed, not checked' letter lines become 'checked in the closing sitting'".
  - What is true: mr1 L6371-6382 fixes that text, and §4.1 L77-79 says the GUI shows every text mr1 fixes.
  - Fix: show mr's line verbatim, with the app's annotation beside it ("the closing sitting runs this check, step 7"), or have the library grow the variant.

- **R4-M10. The spending-wallet compromise flow lacks the device line.**
  - Where: §7 and §10.3.
  - What is true: mr1 L13199-13201 keys the recovery recipe on the device line ("device <name>: child <len>/<i> of seed <L>; sets …") in the creator's kit notes. The app's own computer is that device, so the profile name or machine should be recorded in that line at step 9.
  - Fix: step 9 records the device name for `build_kits`' kit notes. This item folds into R4-I1 if that is fixed as a whole.

### Nit

- **R4-N1.** §4.3 L151-152 still says "Testnet Mode (Testnet4)" only. Coldcard's toggle is `['Bitcoin', 'Testnet4', 'Regtest']` (`shared/flow.py:365`). Match step 4.
- **R4-N2.** Step 1 L536 writes "about 409 days" as a literal. mr prints "Δ = 65,536 blocks ≈ 409.6 days" (mr1 L10233). Take the text from the library, as D-3 and step 9 now do.
- **R4-N3.** "Record digest" and "6-word digest" (§4.6.2 L271, §4.6.6) sit beside mr's **card digest** (mr1 §3, `--digest`). Rename the app's version to something like "record words" so that kit sheets and the Recovery manual never confuse the two.
- **R4-N4.** §4.6.4 L341: the Q's menu is "Derive Seeds (BIP-85)". "Derive Seed B85" is the Mk label (`flow.py:428`). Name both.
- **R4-N5.** §4.6.3: rule 4 (signer) comes before rule 5 (plate), but rule 4 itself says a Jade seed is loaded only after rule 5. Reorder, or say "for a Jade, after rule 5".
- **R4-N6.** §4.6.3 rule 6 (L316-317) omits "a seed with a seat's fingerprint but another key", which §4.1's `seat_records` row (L101) lists. Make them agree.

---

## Part 3. Facts checked and found right (no finding)

- **mr verify `--seeds`.** It checks seat-map letters against seeds ("card letter <M> for seat <i>, seed <n> has letter <I> …", mr1 L11536-11541) and fingerprints (seating by Fingerprints TLV). It requires every seed-supplied seat to be confirmed by a key (L11549-11558). It seats the hot seat from the parent's child (L11500-11504). So §4.6.5's list is mr's, apart from R4-M3.
- **Closing checklist runs.** These are the set-level run (`SEEDS_YOU_HOLD`), the per-kit run (`THEIR_OWN_SEED --keys THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD`) and the per-seed extra-plate rehearsal (`EVERY_SEED_BUT_L --keys EVERY_EXTRA_PLATE`) (mr1 L9316-9336, L6703-6713). §4.6.5 matches.
- **mk1 stub.** It is the template id, or the `WalletPolicyId` on a keyed card, and on a keyed card the template id also matches (mr1 L3789-3811). §8.2 is correct.
- **Seed-free create.** It needs `--keys` plus letters from `--seat-map`/`--word1`, prints "seat map unverified", and refuses on `--no-fingerprints` without `--accept-typed-letter` (mr1 L6290-6389). The Fingerprints TLV is the default. §4.1 and §14 item 7 are correct, with R4-I2's `--hot-on` exception.
- **BIP-85.** The path is `m/83696968'/39'/0'/{12,24}'/{i}'`, English, i = 0 … 15 reserved, with no child passphrase (mr1 L3705-3737). The hot wallet is BIP 86 account 0 (L3477).
- **Jade BIP85.** It offers 12 or 24 words and an index below 1,000,000 (`main/process/mnemonic.c:31, 1735-1811`). It derives from `keychain_get()->xprv` (`main/wallet.c:1536-1550`), so an active passphrase applies (inferred from the keychain being the passphrase wallet).
- **Coldcard BIP-85.** It offers 12, 18 and 24 words and an index up to 9,999 by default (`drv_entro.py:51-64`, `ux.py:352-358`). An index of 0 … 15 is reachable on both devices.
- **Jade registrations.** `MAX_DESCRIPTOR_REGISTRATIONS 16` and a 16-byte name buffer (`main/descriptor.h:11,14`). Jade has no screen that shows the recovery phrase.
- **Coldcard firmware.** View Secret is under Danger Zone > Seed Functions (`flow.py:331-332`). Release firmware has no miniscript menu, which is consistent with "EDGE needed".
- **Preset deadline.** It is `after(1260000)` in every preset, and `3of5-2heirs` adds `older(65535)` (mr1 L10249-10253). The preset Δ defaults to 65,536 (L10453).
- **Mainnet.** `Error::MainnetUntilPr` exists (`mr-codec/src/network.rs:70`).
