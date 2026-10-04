R6-A: 0 Critical / 5 Important / 16 Minor / 6 Nit

# R6 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 7 (64711b7)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 861 lines. "UI Lnn" is a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` at master 384a9a1 ("mr1 Lnn").
- **Build:** `/home/claude/mr-build` at 2a5ff12.
- **Firmware** (shallow clones in the reviewer's scratchpad):
  - Coldcard 3e32e32 (5.6.3 / 1.5.3Q);
  - Jade 9432657;
  - SeedHammer II ea4b65b.
- Facts read in source give file and line. Inferences are marked **(inferred)**.

---

## Part 1. R5 disposition

### R5-A

| R5-A id | Verdict | Notes |
|---|---|---|
| C1 `--hot-on` unbuildable for cheap-wallet-only setups | **HELD for the default; residual** | §4.6.1 L233-238 adopts fix option 1: only the first setup carries `--hot-child`. That matches mr1 L8061-8067 and L10994-10996. Residual, new as R6-I2: the spec still says a later setup **with a hot seat** "uses `--hot-on`" (§12 L795-797, §4.6.1 L237-238). After cheap-wallet-only first setups, no card qualifies for `--hot-on`, so mr's search mints a second child, which mr puts on a separate device. The §4.1 `hot_child` row also misses two of mr's `--hot-on` preconditions (R6-M7). |
| I1 SeedHammer has no camera | HELD | §4.4 L191-197, §4.6 L226-227, §4.6.2 L287-288, §14 items 4 and 8. Residual: the "read-back" claim also assumes a sensor the device lacks (R6-M6). |
| I2 a Go second implementation | HELD | §4.6 "Who does what" L220-227 and §14 item 8. Residuals: D14's row still says the SeedHammer "runs the closing check" (R6-M11). §4.1 L84-87 still states the no-re-implementation rule with no exception for the SeedHammer's letter and set check (Nit, R6-N4). |
| I3 `kc:`, kit-sheet lines, sealed-heir run | **PARTLY HELD** | Held: `kc:` is gone; kit sheets carry "seat key:" lines (L413, L421); the sealed and executor-mode `--seat-lines` run is in the closing sitting (L411-413). Not held: the holder `sc:` read-back (R6-I3); §9's naming (L689-691, R6-M3); `--seat-lines` as a prerequisite, which the build lacks (R6-M2). |
| I4 12-word remakes | HELD | §4.6.3 L326-328: cold seeds are 24 words (*pending*), and the loss of up to 4 bits is stated correctly (log₂16). The 12-word hot child is kept, as mr1 L6305-6306 allows. |
| I5 compromise vs mr1 §7a | **HELD in structure; residuals** | Scope, order, signing on a clean signer, `--sibling`, `--retire-child`, the newest-card input and the new device are now correct (L545-573). Residuals are in R6-M7: destination (a)'s conditions, the payer line, the "no `--hot-on`" rule, and the replacement rule for several sets. |
| I6 hot-seed field floor | **PARTLY HELD** | Held: length and index are typed, and "at or below" is right. Not held: the 0…15 range; mr's *first* free index above the floor; "floor" vs "history floor"; retired children (R6-I4). |
| I7 device slots and word source | **PARTLY HELD** | Held: the load schedule and "Load a seed from its plate" (§4.6.6). Wrong device fact: Coldcard temporary seeds live in RAM, and only one is active at a time (R6-I1). |
| M1 letter odds | HELD | Checked: 1−16!/((16−n)!·16ⁿ) gives 17.97 %, 33.35 %, 50.0 % and 78.5 % for n = 3, 4, 5, 7. Expected seeds made for 7 is Σ16/(16−k) = 8.83. Nit R6-N5 on "the hot child's" letter. |
| M2 Coldcard floor | HELD | 6.6.1QX is named (`releases/signatures.txt` L21). The gate runs before seeds are made. User entropy is required: `History-Mk.md` L77, "Newly generated master seeds, Temporary Seeds, and CCC key C now **require**" user entropy. |
| M3 Jade unlock bound to one interface | **NOT HELD** | §4.3 L165-173 is unchanged. It also still says "step 4 needs USB"; the export moved to step 3 (R6-M1). |
| M4 live vs pre-flight | HELD | §8.2 L662-663. |
| M5 parent rules | HELD | §4.6.4 L375-380 matches mr1 L10960-10963. |
| M6 hot device check | HELD | Check sheet L294; step 9 L633. A BIP 86 tab needs only `<addr86>`, which mr1 L10978-10981 accepts. |
| M7 passphrase entry, NFC | HELD | §4.4 L196-197 and §4.6.2 L279-280. |
| M8 Jade-made seeds | PARTLY HELD | "Type while the Jade shows it" is in (L330-332). The PIN-server step, or a temporary wallet, needed to keep a Jade seed is still not named (R6-M15). |
| M9 §4.1 `hot_child` row | HELD, small residual | R6-M7. |
| N1 D-table order | HELD | |
| N2 menu paths | HELD | Checked: Coldcard `shared/flow.py:428` shows "Derive Seed B85" on the Mk and "Derive Seeds (BIP-85)" on the Q, in `AdvancedNormalMenu`. Jade `main/ui/dashboard.c:343-351` shows Options > Wallet > BIP85. |

### R5-B (factual findings only)

| R5-B id | Verdict | Notes |
|---|---|---|
| C1 written anchor for steps 8 and 9 | HELD in form | Check sheet L289-297; step 8 L632; step 9 L633. How each device shows "its own address view at the planned index" is a device fact the spec leaves open (R6-M12). On the bech32 strength claim, see R6-N3. |
| I1 sealed heir uses `--seat-lines` | HELD in the closing sitting | It does not hold in the holder paragraph (R6-I3). |
| I3 paper transcripts | HELD | "Never via paper" (L330-332). |
| I4 entropy gate timing | HELD | L311-322. |
| I5 device slots | PARTLY HELD | See R6-I1. |
| I6 no plate-to-words sitting | HELD | §4.6.6 L436-440. §12 L791-792 still says "Keys for signing seeds come from their signers" (R6-M9). |
| I7 fingerprint before passphrase | HELD (moot) | The SeedHammer no longer shows a fingerprint, and L341-343 says a letter does not depend on the passphrase, which is true (mr1 L6283-6285: top 4 bits of the entropy). Residual: L335-337 still matches reused seeds "by fingerprint" on the SeedHammer (R6-M4). |
| I8 holder letters first | HELD | L333-335 and step 2. |
| I9 compromise | HELD in structure | See R5-A I5. |
| I10 open-from-plates restore | HELD | L804-807. The restore check names a fingerprint that the card does not carry (R6-M8). |
| M2 clear after the closing sitting | **HELD as text, wrong in fact** | R6-I1. |
| M5 step-9 member fixed at step 4 | HELD, with one residual | R6-M13. |
| M12 dice route | HELD, wording wrong | R6-M5. |
| N1, N2, N3 | HELD | |

**Regressions:** none. One new defect comes from draft-7 text: the hot-seat `--hot-on` route in §12 (R6-I2).

---

## Part 2. New findings

### Critical

None.

### Important

#### R6-I1. Coldcard temporary seeds are held in RAM, so heir and plate-only seeds cannot stay in a "temporary slot" until the closing sitting, and only one is active at a time

**Where:**
- §4.6.3 item 2 "Device slots" (L344-348);
- item 4 (L356-358);
- step 2's load schedule (L626);
- §14 item 9 (L850-851), which contradicts item 4 in any case.

**What is true** (Coldcard 3e32e32):
- `shared/seed.py:1610-1620` shows a warning before any temporary seed: "Temporary seed is a secret completely separate from the master seed, typically held in device RAM and not persisted between reboots in the Secure Element. Enable the Seed Vault feature to store these secrets longer-term."
- On the Mk4 and Mk5, power comes over USB, so unplugging the device reboots it. The Q reboots too on logout or idle timeout (inferred).
- Seed Vault is **off by default** (`shared/flow.py:345-351`, "Default Off"). Its own warning reads: "Seed Vault is encrypted (AES-256-CTR) by your seed, but not held directly inside secure elements. Backups are required after any change to vault! Recommended for experiments or temporary use."
- One secret is active at a time. Making a second temporary seed replaces the first unless Seed Vault saved it.
- What does work:
  - **USB `xpub` with a temporary seed active works.** `handle_xpub` (`shared/usb.py:1029-1051`) derives from `stash.SensitiveValues()`, which is the secret currently in effect. It accepts a hardened custom path.
  - **Only a firmware upgrade is blocked** while a temporary seed is active (`usb.py:995`, `assert not pa.tmp_value`).

**Consequence:**
- Steps 4, 5 and 6 (mint, plate plan, engraving the public plates) sit between the seed sitting and step 7, which can be days away. Holding heir seeds "in their temporary slot … so a mint or closing failure needs no reload" is impossible without Seed Vault.
- With Seed Vault, every heir seed is stored outside the secure element on the creator's signer, under a vendor warning. D13/§10.3 never weighed this.
- The load schedule "any other seed … is made as a Coldcard temporary seed" works only as a strict sequence: make, type into the SeedHammer, export over USB, discard, then the next seed.

**Fix:**
- Item 4: "A seed made as a Coldcard temporary seed is gone at the next power-off. Export its key in the same session. A mint or closing failure that needs it reloads it from its plate (§4.6.6)."
- Seed Vault: either forbid it or list it as an explicit option with the vendor's warning, and add it to abandon (§8.2).
- Step 2's schedule orders the temporary seeds one at a time.
- Make §14 item 9 agree with item 4.

#### R6-I2. A later setup with a hot seat cannot use `--hot-on` when the earlier setups are cheap-wallet-only; mr then mints a second child for a second device

**Where:**
- §12 L795-797: "a later setup with a hot seat uses `--hot-on` … waits for §14 item 7";
- §4.6.1 L237-238: "Setups with a hot seat follow mr's `--hot-on` rules";
- §4.6.1 L231 "Its one seed";
- D14.

**What is true:**
- `--hot-on <id>` needs a hot seat on the named card. mr1 L8061-8067: "checks on that card, from its template, that the seat X fills there passes the hot-seat test … and refuses otherwise".
- Without `--hot-on`, `--hot-child` searches and "takes the first index above the floor" (mr1 L8212-8215). Card 1's child entry counts toward the floor even on a cheap-wallet-only card (mr1 L8195-8199: "a cheap-wallet-only card counts").
- So the hot-seat setup gets X₂ ≠ X. mr1 L8117-8119 says such a child is "loaded on a device of its own", and `create` prints "on a device that holds no other `mr` hot child" (mr1 L10956-10958).
- The app, whose "one seed" is X, cannot hold X₂ under mr's rule. Waiting for item 7 does not change this; it is a format rule, not a missing public-record form.

**Fix:** state the real rule. A hot seat shares X only when the card that carries X has a hot seat. Two ways to meet that:
- the first setup with the spending wallet is itself the hot-seat setup; or
- the hot-seat setup's child goes on a second hot device outside this app.

Otherwise refuse a hot seat in a later setup unless an earlier card with a hot seat carries X. Correct §12 L795-797 and §4.6.1 L237-238 to match.

#### R6-I3. The holder's `sc:` read-back compares against a line that no kit sheet carries, and a sealed heir's run prints no `sc:` at all

**Where:**
- §4.6.5 Holders (L427-432): "They read their seat's `sc:` line (from their own run) to the creator, who compares it with the line on that kit's sheet";
- step 7 L631, "the `sc:` comparison";
- §12 L794: "the heir's own holder sitting (reading back an `sc:` line)".

**What is true:**
- **A sealed or executor-mode heir.** `verify --seat-lines` prints "seed <n> → seat @<i> (agrees with its seat-key line)" or a failure (mr1 L11891-11913). It prints no `sc:`. Their kit sheet carries "seat key:" lines, which hold xpub text, not `sc:` (mr1 L6836-6849).
- **An open heir or co-signer.** `verify --keys` prints `sc:` per **mk1 plate** (mr1 L12164-12166). A kit never holds an mk1 plate for a seat whose seed it holds (mr1 L3790), so their run prints no `sc:` for their own seat. Their own seat's `sc:` comes from `mr member --as policy` (mr1 L12150-12160).
- No kit sheet in mr carries per-seat `sc:` lines, so "the line on that kit's sheet" does not exist. mr's comparison is against the creator's run's `sc:` for that seat's mk1 plate (`verify --keys`). mr1 L12169-12171: "between participants, and against a plate, the seat check".
- mr's open-holder run also takes a **device record** (`--keys THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD`, mr1 L9582-9583), which the spec omits.
- **§12 is unbuildable as written.** A new setup needs the heir seed's **key record** at the new seat's path, `m/Pr'/coin'/(32r+i)'`. An `sc:` is an 80-bit hash and cannot be minted from.

**Fix:**
- **Sealed or executor-mode holders:** report the pass line of `--seat-lines`. There is nothing to read back.
- **Open holders:** run `member --as policy` (or the sitting's equivalent) for their seat, and read its `sc:`. The creator compares it with the `sc:` that the creator's closing sitting printed for that seat's mk1 plate. Record that value on the creator's check sheet, so it outlives the sitting.
- **§12:** the heir's sitting returns a key record (`[fp/path]xpub`) at the new seat's path, typed into the online app. Any `sc:` is only a cross-check.

#### R6-I4. The hot-seed field still accepts indexes that mr never selects

**Where:** §4.6.4 L386-392.

**What is true** (mr1 L10925-10955, L8195-8221, L4256-4258):
- **Range.** The child index is in **0 … 15**. The search "never takes an index from 16 on". The child entry stores i in **4 bits**. `--retire-child` takes "i one of 0 … 15".
  - Jade's BIP85 menu accepts an index below 1,000,000 (`main/process/mnemonic.c`, `BIP85_INDEX_MAX`). Coldcard accepts at least 0-9999 by default (inferred from the "B85 Idx Values" toggle, `shared/flow.py:376`).
  - The spec sets no upper bound. A child at 16 or above cannot be named on a card, and the field would take it.
- **First, not any.** mr takes "the **first** index i in 0 … 15 whose child's letter is free … above the floor". "The user then tries the next index" works only if the user starts at floor + 1. The field must require that index and reject a higher free one, unless §14 item 7 changes this rule in mr.
- **Which floor.**
  - The search is bounded by the **floor**: every given card's child entry, confirmed or not, and every `--retire-child`.
  - The **history floor** counts history inputs only, and serves `--hot-on` and the invariant (mr1 L8199-8210).
  - The spec names the history floor for the search, so an unconfirmed card's child could be re-used.
  - Retired children from the kit notes (`--retire-child`) are not listed as a floor source.
  - `--first-hot-child` is an attestation that there is no history, not a floor source.

**Fix:** the field:
- accepts only i in 0…15;
- computes mr's floor from every card in the bundle and every `--retire-child` in the kit notes;
- for a first child, uses `--first-hot-child <L>` with mr's prints;
- requires i to be the first index above that floor whose child's letter is free, shown to the user as "use index <i>";
- refuses any other index with mr's text.

#### R6-I5. The SeedHammer cannot read back an engraved plate; "read-back" must be typed, and the spec does not say so

**Where:**
- §4.6.3 item 3 (L349-355): "engraves each ms1 plate and reads it back (checksum, letter)";
- §14 item 8, "read-back";
- §4.6.2 L278 "the plate in progress".

**What is true** (SeedHammer ea4b65b):
- The device's only inputs are an FT6x36 touch panel and an ST25R3916 NFC reader (`cmd/controller/platform_sh2.go`). It has no camera or optical sensor.
- `gui/gui.go:1740-1765` (`backupWalletFlow`) and `engraveObjectFlow` (L1689) engrave and return. No verify flow exists anywhere in `gui/`: a grep for "verify" or "read back" finds none.
- An ms1 string for 256 bits of entropy is about 74 characters (48 data + header + 13 checksum; inferred from BIP 93 lengths).
- The gate "SeedHammer holds the words … until every plate is verified" therefore depends on a step that has no defined input.

**Fix:**
- Item 3 and §14 item 8: "read-back = the user types the engraved string from the steel on the touchscreen; the fork checks checksum, letter and equality with the held seed".
- Step 1's "what you will need" card counts this typing.
- Until the fork has the feature, the plate is checked by typing it in the offline sitting.

### Minor

- **R6-M1. Jade's unlock-source binding, and a stale step number** (§4.3 L171-173, not held from R5-M3).
  - Jade checks `KEYCHAIN_UNLOCKED_BY_MESSAGE_SOURCE` (`main/process/process_utils.h:103-106`; used in `get_xpubs.c:18`). A QR-mode unlock sets `SOURCE_INTERNAL` (`dashboard.c:734`). So a QR-unlocked Jade answers no USB `get_xpub`.
  - "Step 4 needs USB" should read step 3.
  - Fix: add the binding to the §4.3 pending decision, and say step 3.

- **R6-M2. `--seat-lines` and the "seat key:" prefix are missing from the build.**
  - Build 2a5ff12 has no `--seat-lines` in `mr-cli`. Its kit notes print "seat @i (letter L): …" with no "seat key:" prefix (`crates/mr-codec/tests/m10a_kits.rs:574-583`).
  - mr's `--seat-lines` "reads only the lines that begin 'seat key:'" (mr1 L11889-11892).
  - Fix: §14 item 5 lists `--seat-lines` and the r114 "seat key:" rename as M0 work.

- **R6-M3. §9 calls the kit-sheet lines "seat check:" lines** (L689-691). mr's lines are "seat key:" lines; "seat check" is mr's name for `sc:` (mr1 L6836-6840, L12151-12153).
  - mr's sealed-heir passphrase rule is also missing: "the holder of a seed with a passphrase leaves it out and compares the xpub their signer shows at the line's origin path with the line" (mr1 L6852-6855, L9608-9610). §4.6.5's fallback (L414-416) covers `--seeds` runs only.
  - Fix: rename to "seat-key lines" in §9. Add the xpub-on-signer comparison for a passphrase seed in a `--seat-lines` run.

- **R6-M4. The SeedHammer cannot match a reused seed "by fingerprint"** (L335-337).
  - Its plan holds only a seed count and the letters in use (L287-288).
  - A fingerprint depends on the passphrase, which it never takes (L341-343, §4.4).
  - Fix: reused seeds are not made or typed in the seed sitting. The plan lists them as letters in use, marked "reused". The online app matches them by fingerprint against the export.

- **R6-M5. Coldcard dice do not "compute the last word"** (L324-325).
  - What dice do on a Coldcard:
    - `new_from_dice` (`shared/seed.py:520-541`) hashes the rolls into the entropy and makes every word. It needs 50 rolls for 12 words and 99 for 24 (L448).
    - mr1 L6315-6317 agrees: "Every dice feature surveyed hashes the rolls with SHA-256 into the entropy".
    - The menu offers "12/24 Word Dice Roll" both as a master seed and as a temporary seed (L1589-1590).
  - A clash with a master signing seed: "wiped from its device" (L338) means wiping a master seed, which L348 forbids. The Coldcard has "Lock Down Seed", which turns a temporary seed into the master (`shared/flow.py:336`).
  - Fix:
    - Say "dice entered on a Coldcard, which hashes them into the whole seed".
    - Make each seed as a temporary seed first, and lock it down only after the letter check passes.

- **R6-M6. Step 6 says public plates are "checked by the engraver's own confirmation"** (L630).
  - Upstream gives only the end of the engraving job; it does not check what was cut. R6-I5 applies.
  - Fix: say "engraving completed", and leave the checking to step 7's typed read-back, which the spec already has.

- **R6-M7. Residuals of §7 and §4.1 against mr1 §7a and §5c.**
  - (a) needs "already in every kit", and "a path of your own cold keys … open from the moment the funds arrive". It must never be a member whose remaining paths are only an heir's or a co-signer quorum (mr1 L13583-13596). Take it from that setup's Receive with its guardrails.
  - (0) misses "tell every payer not to reuse one it already has" (mr1 L13542-13543).
  - (3) misses:
    - "Pass no `--hot-on` for any card whose child was on the lost device";
    - the several-sets rule: the first replacement takes X′, and later ones use `--hot-on <first new set>` (mr1 L13626-13634).
  - §4.1's `hot_child` row misses two `--hot-on` preconditions:
    - the named card given as `--sibling` or `--bundle-card`;
    - the child's letter free on this card (mr1 L8064, L8076-8083).

- **R6-M8. The spending-wallet restore checks a fingerprint the card does not carry** (§4.6.6 L446-449).
  - A child entry holds the parent letter, length, 4-bit index and the child's letter (mr1 L4256-4262). It holds no fingerprint.
  - The Fingerprints TLV covers seats only, and on a cheap-wallet-only card the child fills none.
  - Fix: check the parent letter, length, index and child letter, then the first BIP 86 address against `export`'s printed one.

- **R6-M9. Two errors in §12.**
  - L792-793: "that plate is in the heir's kit, possibly sealed". In sealed mode the heir's ms1 plate stays **outside** the bag (§9 L687-688; mr1 §5c).
  - L791-792: "Keys for signing seeds come from their signers" ignores plate-only seeds. They are loaded from their plate (§4.6.6).
  - Fix both.

- **R6-M10. §14 item 9 contradicts §4.6.3 item 4.**
  - Item 9 has heir seeds "wiped once the plate is verified".
  - Item 4 has them wiped "after the closing sitting passes".
  - Fix: align the two after R6-I1.

- **R6-M11. D14's row** (L67) says the SeedHammer "runs the closing check". §4.6 L222-224 and step 7 put the closing runs on the offline computer.
  - Fix: annotate the ruling with "until the fork has them, with vectors (§4.6)".

- **R6-M12. "The device's own address view at the planned index" is not one thing on these devices** (step 8 L632, step 9).
  - **Jade.** It has no address browser for registered wallets. A registered-wallet address is shown when the host asks (`get_receive_address`) or found by a QR scan search (`main/qrmode.c:613-700`, "verify a registered wallet address?"). Both are computed by Jade, which is what matters.
  - **Coldcard.**
    - The Address Explorer starts at index 0.
    - A start index needs the "AE Start Index" toggle, which is off by default (`shared/flow.py:370-374`, `address_explorer.py:229`). This applies to release firmware.
    - The Edge miniscript wallet explorer was not checked: this clone is not the Edge branch (inferred to be similar).
  - Fix: give the route per device:
    - Jade: host-requested display over USB;
    - Coldcard: the wallet's explorer, plus the toggle when the index is not 0, or the USB show-address command.

- **R6-M13. Step 9 contradicts itself** (L633).
  - It says both "`current` at the setup's lead picks the epoch" and "The member and index are the ones fixed at step 4".
  - If the tip has crossed an epoch's lead window since step 4, `current` returns another member.
  - Fix: step 9 re-runs `current`. On a difference it refuses, and offers the address-check sitting for the new member.

- **R6-M14. "Boots on … Intel Macs" is too broad** (§4.6.2 L267). (Inferred, from Apple's Startup Security Utility documentation; no source read.)
  - T2 Intel Macs (2018-2020) disallow booting from external media by default.
  - Their default Secure Boot ("Full Security") boots only Apple- or Microsoft-signed systems.
  - Fix: name the Startup Security Utility settings, or list T2 Macs with Apple Silicon as needing a second computer.

- **R6-M15. A Jade seed persists only after its PIN-server `setpin` exchange** (`auth_user.c:364-374`, per R5).
  - Otherwise it is a temporary signer.
  - Step 3's seed-on-Jade route depends on the pending §4.3 decision, and step 3 does not say so.
  - Fix: name the dependency in §4.6.3 and on step 1's card.

- **R6-M16. The passphrase fallback needs the device record inside the sitting** (L414-416).
  - mr confirms a passphrase seed's seats "by its (their) device record(s) in `--keys`" (mr1 L9600-9604). That record sits in the online app, from the step-3 export.
  - Fix: §4.6.5 Input lists device records, typed or carried on the plan drive.
  - Also mr's clause for the hot child's parent with a passphrase: "give the hot child's own words in place of seed <n>" (mr1 L9611-9614), for Advanced hot seats.

### Nit

- **R6-N1.** §14 item 7 L839 cites mr1 L10994-10996 for "a hot seat on both cards". Those lines cover only `--hot-on` needing `--hot` on this card. Add mr1 L8061-8067 for the named card.
- **R6-N2.** The online-computer "load schedule" (step 2, §4.6.3) rests on signer facts: Coldcard temporary seeds, Jade's one wallet. By §4.1's own split (`registration_name` lives in an app crate because device rules are signer facts), the schedule belongs in an app crate, not in `create_plan`.
- **R6-N3.** Check sheet (L293): "the first … 10 characters" of an address include a fixed prefix: 4 characters for "bc1q"/"tb1q"/"bc1p", 6 for "bcrt1q". That leaves 16 or 14 free characters (80 or 70 bits), not 20. Say "the 10 characters after the prefix" if the R5-B 100-bit argument is intended. 80 bits matches mr's own `sc:` judgment (mr1 L12159-12160).
- **R6-N4.** §4.1 L84-87 still says the GUI side never re-implements mr logic. The SeedHammer's letter and set check is mr's "seat maps and letters" logic in Go. Mention the §4.6 exception there.
- **R6-N5.** L333-334 lists "the hot child's" letter among letters in use. On the first setup the child does not exist yet: mr picks its index so that its letter is free among the cold seeds (mr1 L10927-10929). Say "for later setups".
- **R6-N6.** The check sheet's spending-wallet line, step 9's spending-wallet tick and step 9's kit-note device line apply only to the setup that carries the child (§4.6.1). Say so, so later cheap-wallet-only setups do not look for them.

---

## Part 3. Facts checked and found right (no finding)

- **Coldcard advisory** (`releases/ChangeLog.md` L1-12): floors 5.6.0 / 1.5.0Q / 4.2.0 / 6.6.0. The first releases after them are 5.6.1, 1.5.1Q (2026-08-20), 6.6.1X and 6.6.1QX (2026-08-31) (`signatures.txt` L20-25). No Edge release after 6.6.1X/QX is listed.
- **Coldcard USB:**
  - `vers` returns the human version string, so step 3's read works (`usb.py:530-540`).
  - `xpub` requires the encrypted channel and derives from the active secret, the temporary seed included (`usb.py:545-547, 1029-1051`).
- **Coldcard "View Secret"** is the menu label (`flow.py:332`). From 5.6.2 it shows the xprv when a passphrase is active (`History-Mk.md`).
- **Coldcard "Import Codex32"** imports `ms1` as a raw master seed. 5.6.3's ChangeLog: "raw master seeds as `ms1`", with word wallets as `cw1`.
- **Jade:**
  - BIP85: 12 or 24 words; index below `BIP85_INDEX_MAX`; English only.
  - Menu path Options > Wallet > BIP85.
- **SeedHammer II:**
  - Touch, LCD and NFC; no camera.
  - Word entry for 12 or 24 words (`gui/gui.go:539`); codex32 entry (L623).
  - No passphrase entry.
- **mr1 §7a** (L13512-13647):
  - The spec's scope sentence follows mr1 L13521-13523.
  - The order (0)-(4) follows mr's.
  - Destination order (a)/(c), with no (b) in a race, matches.
  - `--compromised` with `--sibling` and not `--bundle-card` matches.
  - The new child goes on a new device.
  - `--compromised` and `--retire-child` both need `--hot-child` (mr1 L8221-8226); the spec's step (3) makes a new child, so this holds.
- **mr's closing checklist** (mr1 L9569-9625):
  - The set run, the open-holder kit runs, the sealed/executor `--seat-lines` run "without opening the bag", the per-seed extra-plate run, the passphrase fallback and `--digest` per kit copy all match §4.6.5. Exceptions are R6-M3 and R6-M16.
  - `--digest` exists in the build (`mr-cli/src/verify.rs:30`).
- **The 24-word rule and the 4-bit cost:** mr1 L6293-6313.
- **mr's hot device check accepts a BIP 86 match alone** (mr1 L10976-10981).
- **mr reserves BIP-85 indexes 0 … 15 of a parent** (mr1 L3816-3818, L10964-10966).
