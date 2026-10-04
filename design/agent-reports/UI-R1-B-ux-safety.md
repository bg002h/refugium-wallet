# R1 review, lens B (UX, safety, completeness): SPEC_ui_refugium_wallet.md

- Spec: `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` at `9fafadd` (182 lines).
- Also read: the eight mockup sources (`Main`, `Create`, `People`, `Seeds`, `Plates`, `Engrave`, `Signers`, `Address` `.dc.html`); the format spec `mnemonic-refugium/design/SPEC_refugium_mr1.md` (§1, §1a, §5c "Kits by role", "Making a lettered seed", "Extra plates", §6 "Unengraved sets", §7 `current`); team memory (`MEMORY.md`, `refugium-ui-brainstorm.md`, `refugium-seed-letters.md`, `refugium-desktop-framework.md`); `desktop-app/RECOMMENDATION.md`; the crate layout of `mr-build/crates`.
- Question asked: could a team build from this spec without guessing, and would building it exactly keep funds, privacy and recovery safe?
- **Answer: not yet.** The visual language is well specified. The safety-critical behaviour is mostly missing or contradicted, especially in steps III to VII and on the dashboard. Four findings would lose funds or break recovery if a builder followed the spec and mockups as written.

Line numbers refer to the spec file at `9fafadd`.

---

## Critical

### B-C1. Kits contain no mk1 plates for the other seats, so heirs and co-signers cannot rebuild an address

**Where:** §8 step I (L131, "the plates it needs"), step IV (L134), §9 Sealed (L148-149, "The heir can recover alone"), the mockups `Create` (preset plate lines) and `Plates` (kit contents and counts).

**Problem:** The format spec's single kit rule (§1a and §5c "Kits by role") says that **a kit holds the ms1 plates of the letters its role lists, the card, and one mk1 plate for every other seat**. An address needs every xpub, including the keys that never sign. The mockups break this rule:
- Each co-signer kit holds only the card and their own ms1 plate (2 plates).
- Each heir kit holds only the card and their own ms1 plate.
- The executor kit holds only the card. The format spec's "helper" role holds the card **and an mk1 plate for every seat**.
- The preset lines ("1 mr1 card · 2 seed plates", "1 mr1 card · 7 seed plates · key plates for co-signers") undercount in the same way.
- For the Family vault preset the mockup total is 27 plates. The format spec's rule gives about 63: creator 8, four co-signers at 8 each, two heirs at 8 each, plus 7 extra plates. The exact number depends on whether the card's Pubkeys TLV keys any seats.

**Why it matters:** An heir whose kit holds only a card and one seed cannot derive a single address of the set. The "Sealed" promise that the heir can recover alone would be false. Heirs would hold no funds they could find. That is broken recovery, and it surfaces only after the owner has died.

**Fix:**
- State in §8 that every plate list, plate count and kit composition shown in steps I and IV comes from the `mr` library's kit computation (the `create` role and kit logic). The UI never composes kits itself.
- State the one kit rule in a sentence, and cite the format spec section.
- Correct the preset plate lines and the `Plates` mockup.
- If the plate count is a UX problem, step IV can offer keying seats on the card (Pubkeys TLV) where the format spec allows it. That trade-off belongs to the format spec and must not be invented in the UI.

### B-C2. The dashboard and step VII ignore relative-lock (`older()`) heir paths

**Where:** §7 D-2 (L113-115, "uses `mr current` semantics"), D-3 (L116-117), §8 step VII (L137, "stays the owner's alone for at least the lead time"), the `Main` mockup (status "Funded. Nothing to do until late 2027"), the `Address` mockup ("Yours alone until about [DATE]").

**Problem:** In the Family vault preset, heir 1 spends by `older(65535)`, so heir 1 can spend **each coin about 409-455 days after it confirms, in every epoch**. The format spec's `current` (§7) measures **absolute locks only**. For each `older()` path it separately prints "path <keys> opens about N days after each deposit confirms: spend or refresh each UTXO before then", and it warns when that wait is below the lead.

The spec ties D-2 to `current` semantics, and the mockups label epochs III and IV "Funded. Nothing to do." Built that way, the banner would never warn that heir 1's per-UTXO path is about to open. Step VII's "yours alone until <date>" is also false for any template with an `older()` heir path.

There is a second error in the units. The mockup prints "455 days", which is 65535 blocks at 600 s per block. `current` prints days at 540 s per block, which gives about 409 days. So the UI and the CLI would disagree by about 46 days on a deadline.

**Why it matters:** The owner believes the coins are untouchable until 2027, but an heir can sweep them roughly 13 months after deposit. That is premature inheritance or theft, and possibly a family dispute. It is exactly the class of event the app exists to prevent.

**Fix:**
- D-2 and the epoch status tags must be driven by both sources:
  - the absolute-lock answer, from `current`; and
  - for every `older()` path, each UTXO's own maturity (confirmation height + wait).

  The UI should show "Heir 1 can spend 0.30 BTC of Epoch III from block H (about DATE): refresh before then" in amber. It must never show "Nothing to do" while any UTXO's relative path opens inside the lead.
- Step VII must state both limits: "Heirs: heir 2 from <epoch date>; heir 1 about N days after this deposit confirms."
- Specify that every day count and date comes from the library, using the library's own block-time rate for each purpose (540 s in `current`, 600 s for hand-out, 660 s for the open test). The UI must never convert blocks to time itself.

### B-C3. The secret-material lifecycle is unspecified, and parts of it are unsafe by default

**Where:** §8 step III (L133), the closing paragraph of §8 (L139-140, "Leaving the wizard keeps its state on this computer, encrypted (*open*)"), step V (L135), §10 (L165), §12 Q3; the `Seeds` mockup ("Write nothing down yet: the plate in step V is the backup"); the `Engrave` mockup (the ms1 string shown on screen during the check).

**Problem:** The spec commits to persisting wizard state, which includes every seed after step III, while leaving the encryption design *open*. It is silent on all of the following:
- **Memory:** zeroize, `mlock`/`VirtualLock`, no swap, disabled core dumps and crash reports, and the risk of hibernation.
- **OS screen capture and recording:** Windows `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`, macOS `NSWindow.sharingType = .none`, and on Linux nothing is possible, so the UI must warn. The current wording, "never screenshotted *by the app*", promises nothing useful.
- **The accessibility tree:** AccessKit exposes words to AT-SPI, which on Linux any process of the user can read. This clashes directly with §5's screen-reader promise.
- **Input:** IME, autocorrect, spellcheck and text prediction learning seed words in the typed read-back fields.
- **Camera:** the frames that capture ms1 plates in step V, which are a secret image pipeline.
- **The network:** how "Network off" is achieved or checked. The app cannot switch off the OS network, and the `Seeds` mockup header *claims* the network is off.
- **Step V:** it puts the secret back in memory, but the network-off rule covers step III only.
- **Single copy:** the mockup tells the user to write nothing down, so between step III and the end of step V the app's state is the **only** copy of every seed. That is the one window where a crash, or a failed persistence path, loses seeds. If persistence works, it leaves every seed of the set on disk under an undecided scheme.
- **Cleanup:** nothing says when persisted secrets are deleted (after V? after VII? on abandon?), or that deletion of a file is not secure erasure on an SSD.
- **On-screen strings:** the `Engrave` mockup shows the expected `ms1…` string while the user is asked to type what the plate says. That exposes the secret and invites copying from the screen instead of the steel.

**Why it matters:** A secret leak covers every seed of every seat, including the heirs' seeds, on one computer. Separately, a resume path that silently lost the seeds would leave half-engraved plates of seeds that no longer exist.

**Fix:** Add a §10a "Secret handling" section that makes these normative rules:
- Secrets live in zeroizing, `mlock`ed buffers.
- Core dumps and crash reporting are disabled while secrets are held.
- Window capture exclusion is on during secret screens (Windows and macOS), with a warning on Linux.
- Secret widgets are excluded from the accessibility tree unless the user turns that on per screen, with a warning.
- Spellcheck, IME learning and autocomplete are off on secret fields.
- Camera frames are never written to disk, and buffers are dropped after decoding.
- "Network off" is a **check**: refuse to show secrets while a non-loopback interface is up, or show that it is up, never claim it is off. Node RPC is paused during steps III and V.
- The expected secret is never shown during read-back. Show only the letter and the check results.
- Decide Q3 **before** the plan:
  - (a) Seeds are never persisted. Leaving after step III discards them, and restarting returns to step III with a clear warning. **Or**
  - (b) Seeds are persisted under a stated passphrase-derived scheme (named KDF and AEAD) and deleted when step V completes.

  Option (a) is simpler and fits the "Write nothing down" UX only if steps III to V complete in one sitting. If so, say so on the screen.

### B-C4. Nothing stops the user getting an address before the backup and signers are proven

**Where:** §8 table (steps V-VII, L135-137); the `Engrave`, `Seeds` and `Signers` mockups, which all show an enabled "Continue" button whatever the state.

**Problem:** The format spec (§6 "Unengraved sets") says a set "is unrecoverable until this card is engraved and `mr verify … --seeds … --keys …` passes". Its closing checklist adds:
- a verify run for each kit;
- an extra-plate cross-verify run for each seed;
- recording the set id and card digest in every kit;
- a signet rehearsal for non-English seeds.

The UI spec says only "A plate counts only once verified" (L135). It never says that step VI or VII is blocked until every plate and the card are verified, or that step VII's address must belong to an epoch registered on at least the spending quorum of signers.

**Why it matters:** A user can fund an address of a set whose card or plates were never proven, or which their signers cannot sign. That is funds loss, or funds stuck until a later registration that may fail.

**Fix:** Add gating rules to §8:
- Step VI opens only when every plate in the plan is verified, the card verify passes, and the extra-plate cross-verify passes. The library runs all of these.
- Step VII's address is offered only for an epoch registered on enough signers to satisfy the owner's path, and only after "Show on signer" has been confirmed once for the first address.
- Each "Continue" stays disabled with a text reason, never only greyed out.
- Advanced may allow "Continue without verifying" only with a typed confirmation that quotes the format spec's "unrecoverable" sentence. Preferably it is not allowed at all.

---

## Important

### B-I1. Placement of the extra mk1 plates contradicts the format spec

**Where:** §8 step IV (L134); the `Plates` mockup ("Extra key plates" as one kit with one "Kept at" and `[BANK BOX]`).

**Problem:** The format spec (§5c "Extra plates") says that each seat @j's extra plate is **stored with the creator's copy of the ms1 plate of the next seat in seat order whose seed differs**. It is never stored with its own seed, and the extras are never kept together. The mockup puts all seven extra plates in one place. The spec text "stored away from that seat's seed" is not the rule either.

**Why it matters:**
- Losing the bank box loses every extra plate at once.
- A builder would also drop the per-plate labels the format spec requires ("keep away from seed <L>"), and the creator's kit note mapping each seed to its seats' places.

**Fix:** Step IV shows the extra plates as attachments of the creator's ms1 plates, with labels taken from the library. Remove the separate "Extra key plates" kit, or show it as a reading of the library's placement.

### B-I2. Step III's seed sources contradict the letter rules and the mockups

**Where:** §8 step III (L133); the `Seeds` mockup.

**Problem:**
- **"Generate on the signer":** the format spec, citing firmware source, says no Coldcard or Jade can generate a seed with a chosen letter. The user must choose word 1, take 22 random words from somewhere else, and let the device finish word 24 (Jade only in Advanced). Specter DIY and Krux can do it on the device. The mockup says "The seed never touches this computer". Yet step V must check "same seed as step III", and engraving and camera read-back of the ms1 plate put the seed on this computer anyway.
- **Dice:** "Optional dice" is unspecified. Rolls must never fix word 1's bits, and must mix with the OS CSPRNG rather than replace it. The spec says nothing about how many rolls, bias handling, or how the letter's 4 bits are combined.
- **12 words:** the `Seeds` mockup shows **12 words** for a lettered cold seat, the very case the spec refuses. Its reason, "can't hold a letter", is also wrong. Every seed has a letter. The format spec refuses a 12-word seed with a *chosen* letter because it keeps only 117 random bits.
- **Letters:** nothing says who assigns the letters (B, F, G, M, N, O, P in the mockups), or whether the user may pick them.
- **Reuse:** there is no "use an existing lettered seed (read its ms1 plate)" option. Without it, "New setup" cannot reuse the one bundle (see B-I10).

**Fix:**
- Rewrite step III as three methods:
  - **Generated here:** 24 words, the letter in the top 4 bits, the remaining 252 bits from the OS CSPRNG, optionally mixed with dice (specify how).
  - **Made on the signer:** a guided 23-word procedure per device model, with the throwaway-seed warning from the format spec. The seed is then typed or scanned once for the ms1 plate, and the screen says plainly that this happens.
  - **Existing seed:** read an ms1 plate or type the words.
- Fix the mockup to 24 words.
- State how letters are assigned.

### B-I3. Engraving: the transport, firmware support and failure paths are undefined

**Where:** §4 (L57), §8 step V (L135); the `Engrave` mockup ("SeedHammer connected").

**Problem:** The spec never says how a seed reaches the SeedHammer: USB, a QR code shown on this screen for the engraver's camera, or something else. Each has a different secret exposure. Team memory says "mr1 needs Go port in SeedHammer fork", so card engraving depends on firmware that does not exist yet. The spec also gives no states for:
- the engraver disconnecting or jamming mid-plate;
- a power loss;
- a read-back that fails because the camera cannot focus, or a typo;
- a "same seed" mismatch.

Nothing tells the user that a failed or mis-engraved **ms1 plate is a live secret** that must be destroyed, nor tracks that it was destroyed. "Engrave again" quietly consumes a new blank. The mockup's "Plate checks out, next plate" button looks active before all three checks pass.

**Fix:**
- Specify the transport and its secret handling.
- List the firmware dependency as a blocker.
- Add a failure table covering abort, retry, mismatch and camera failure, with a "Destroy this plate" step that the user must confirm before the next attempt (wording such as "deform or grind the plate; it holds seed <L>").
- Disable the advance button until every check passes.

### B-I4. No step loads the seeds onto signers, and nothing checks the signers before engraving

**Where:** §8 steps III, VI (L133, L136).

**Problem:**
- **No loading step:** for a seed "generated here", nothing says how it gets onto the Coldcard or Jade that will sign. Typing 24 words from the screen into each device is a missing step with its own risk.
- **No compatibility check:** step VI runs **after** every plate is engraved. If a signer refuses the policy (miniscript support, firmware version, key-count or script-size limits), 27 to 63 plates are already steel for a set nobody can sign.

**Fix:**
- Add a step "Load seeds onto signers", or a sub-step in III.
- Add a pre-flight in step IV: register epoch 0 (or a dry-run policy) on each chosen signer, or check it against `md-signer-compat`, before "Start engraving".

### B-I5. Signer registration: name limits, host trust, and the meaning of D-5

**Where:** §4 (L54-56), §7 D-5 (L120), §8 step VI (L136).

**Problem:**
- **Names:** wallet names like "Family vault · III" contain a non-ASCII middle dot and can be long. Devices limit wallet names (Coldcard's documented limit for multisig names is short and ASCII; confirm the miniscript limits from firmware source). Truncation can make two epochs collide, and since signing is *by name* (the M15 finding), a collision picks the wrong wallet.
- **Host trust:** when the user registers epochs "years from now" on a possibly compromised host, nothing tells them to compare the xpubs or fingerprints the device shows against the card or plates. Without that, "Show on signer" verifies only an attacker-registered policy.
- **D-5 data:** devices do not report their registrations to the app, so "which epochs each signer has registered" comes from the app's own records and can be stale (device wiped or replaced).
- **Gaps:** "gaps" is undefined. A 3-of-5 needs at least 3 signers registered for an epoch, and heirs' devices are not registered at creation at all.
- **SD cards:** registration by SD card leaves descriptor files on the card.

**Fix:**
- Define a name scheme that is ASCII only, has a length budget, carries a unique epoch suffix, and is checked by the library for each device model.
- Add a "compare what the device shows" step against plate or card data.
- Label D-5 "recorded by this app", and define a gap as fewer than the quorum.
- Tell the user to wipe the SD card file after registration.

### B-I6. The format spec's closing checklist, passphrases, PINs and rehearsal are missing

**Where:** §8 overall; §10.

**Problem:** The UI spec never mentions:
- **BIP-39 passphrases:** whether Create offers them, and the format spec's storage-separation and kit-note rules for passphrase seeds.
- **Secrets on no plate:** passphrases and PINs ("the heir needs them from you").
- **Records:** the set id, card digest and horizon recorded in every kit.
- **Verify runs:** the verify run for each kit holder, and the extra-plate cross-verify.
- **Kit notes:** the notes the format spec prints for each kit.
- **Signet:** the signet rehearsal the format spec recommends ("Rehearse before mainnet"). There is also no network selector and no signet mode, although the creator is the first user and will be rehearsing.

**Fix:**
- Add step V½ or VIII, "Kit sheets and checklist", which renders the library's closing checklist and kit notes for each kit.
- Add a passphrase decision to step III, following the format spec's rules.
- Add a network choice (mainnet or signet) to step I, as an Advanced option with signet visibly themed.

### B-I7. Bitcoin Core node: missing states, data source and privacy

**Where:** §4 (L52-53), §6 (L106), §7, §10 (L166-167).

**Problem:**
- **States:** "Synced" is not defined (`initialblockdownload`, headers equal blocks, tip age). There are no states for:
  - a node that cannot be reached;
  - wrong RPC credentials;
  - a node on the wrong network (a signet node with a mainnet card);
  - a pruned node;
  - a node with wallets disabled;
  - a rescan in progress.
  A balance of 0 during a rescan *is* an invented number.
- **Data source:** nothing says how balances are obtained. One choice is a watch-only descriptor wallet in Core holding every epoch and slot (horizon × slots × gap). That stores the whole set's xpubs in the node's wallet file. The other is `scantxoutset`, which shows no history.
- **Remote node:** the RPC is plaintext HTTP on a remote node (LAN, Umbrel and similar), which leaks credentials and xpubs.
- **Credentials:** cookie or user/password, and where they are stored, is not said.
- **"Never invent" can hide deadlines:** once a decade the user may open the app with no node at all, and the dashboard would then show nothing. Yet the deadlines are the most important thing it has to say.

**Fix:**
- Add a node state table covering each case above.
- Choose the data mechanism, and state its privacy cost.
- Allow only a local socket, `127.0.0.1`, or a user-acknowledged remote over Tor or SSH.
- When there is no node, show the **stored deadline heights and their estimated dates, labelled "estimated, no node"**, but never amounts.

### B-I8. No reminder mechanism, and no default lead time (Q5)

**Where:** §7 D-2, §8 step VII, §12 Q5; the `Address` mockup ("Refugium will remind you to move it forward before then"; "at least a year").

**Problem:** The app is offline, has no auto-update and is opened maybe once a decade. Nothing in the spec can actually remind anyone. The lead time drives step VII and D-2 but is left *open*, and the mockup hard-codes "a year". The format spec's `current --min-lead` defaults to 30 days.

**Fix:**
- Decide Q5 before the plan.
- Specify the reminder channels:
  - an `.ics` calendar export with each deadline minus the lead, and per-UTXO `older()` maturity reminders;
  - a printed deadline sheet in the Recovery manual;
  - optionally an OS-scheduled notification.
- Remove "Refugium will remind you" unless one of these exists.

### B-I9. The dashboard's main action points to a flow that is out of scope

**Where:** §7 D-2 (L113-115), §11 (L171-172); the `Main` mockup ("Plan the move").

**Problem:** The amber banner tells the user to move coins forward, but moving is "Later". The first heir deadline of a real setup can arrive before "Later" ships.

**Fix:**
- In scope: the banner links to a Recovery manual page that renders the format spec's §7a manual move procedure for this setup, with the library's `mr` commands filled in.
- Or bring a minimal move flow into this spec.

### B-I10. Multiple setups and the one-bundle vision are left open

**Where:** §1 (L20-21), §7 D-1 and D-3, §12 Q6.

**Problem:** D-1 already shows several setups ("Across 2 setups"), while Q6 asks how. The product vision is that **one bundle serves every setup across time**. Yet "New setup" runs the same wizard, which mints new seeds and plates, and has no "reuse my existing seeds and plates" path. Nothing says how a second card relates to the first: the bundle list, sibling cards, or which extra plates are re-minted.

**Fix:**
- Decide Q6.
- Specify "New setup" as "existing bundle → new card": the seeds come from the existing plates, and step IV shows **only the new plates needed**, usually one card per kit.

### B-I11. The "Recovery manual" screen is undefined

**Where:** §1 (L17-18), §6 (L105).

**Problem:** It is a sidebar item and half of the product's identity, but no section says what it holds, whether it prints, or what it may reveal.

**Fix:** Define its contents. For each setup:
- what each kit holds;
- what each kit can and cannot restore (format spec §1a);
- the §7a spend and sweep commands;
- deadlines (see B-I8);
- secrets that are on no plate.

Also state its privacy rules. No names or "Kept at" should appear on any page meant to be printed for a kit, and a print preview should warn that printer spools may keep copies.

### B-I12. Local metadata adds up to a treasure map

**Where:** §8 steps II and IV (L132, L134), §12 Q3.

**Problem:** The holders' names, "Kept at" for every kit, the seat map and the watch-only data together tell a thief where every plate is and who holds it, sitting beside the balance. The spec says only that this is "stored locally". The encryption is open, and the data may share a file with the seeds (see B-C3).

**Fix:**
- Make "Kept at" optional and free text, with a hint: "use a code only you understand".
- Encrypt this metadata under the same decided scheme, never in plain config.
- Exclude it from logs and crash reports.
- State whether it appears on any printed or exported page (it should not).

### B-I13. The amber and ice rules contradict themselves, and one claim is false

**Where:** §5 (L80-83, L92-96).

**Problem:**
- **"Only for action" is broken by the spec itself:** amber is reserved "**Only** for things needing action", yet the spec makes heirs' letter tiles amber and gives the sealed card a dashed amber outline. Neither needs any action. The `Engrave` mockup also uses amber for "Check", a normal in-progress state.
- **The lightness claim is false:** "Amber and ice differ in lightness as well as hue" is wrong. Measured, `#F2B35B` against `#7CC4FF` is **1.02:1**, and against `#9DD3FF` it is 1.16:1, with relative luminance 0.519 against 0.510. They differ in hue only. Tritanopes and grayscale viewers lose the difference. The epoch bars, which carry no text, depend on it.

**Fix:**
- Give heirs and the sealed card a third, non-action colour, or a neutral border plus a role glyph.
- Keep amber for action only.
- Delete the lightness claim.
- Require every amber state to carry an icon or shape (for example a hatched bar fill), not just a text tag elsewhere on the card.

### B-I14. Determinism and localisation of dates, numbers and epoch numerals are unspecified

**Where:** §2 D9, §5 Type (L85-87), §7 D-3.

**Problem:**
- **Dates:** block heights turn into dates ("Opens Jan 2027") with no stated rate, rounding rule or time zone.
- **Time locks:** time-based locks need median-time-past semantics.
- **Locale:** amounts and dates depend on the locale (decimal separators, month names).
- **Epoch 0 and the off-by-one:** Roman numerals have no zero, but the format spec has an epoch 0 ("epoch 0 is the card's first"). Nothing says whether "Epoch I" is format epoch 0 or epoch 1. A user typing an `mr --epoch` value from the Recovery manual would then be off by one.
- **Long horizons:** with short epoch spacing the numerals become unwieldy (XLVIII).

**Fix:**
- All dates come from the library, as "about Mon YYYY", in UTC or the local zone (choose one), with English month names in v1.
- Amounts are always shown to 8 decimal places with a "." separator, independent of locale.
- Define the epoch mapping, and show the numeral and the `mr` index together wherever a command is shown ("Epoch III (mr epoch 2)").
- Cap numerals at a stated maximum, or switch to Arabic numerals above it.

### B-I15. The library boundary assumes an API that does not exist

**Where:** §4 (L48-51).

**Problem:** About 16,000 lines of create, upgrade, export, kit, hand-out and texts orchestration live in the **`mr-cli` binary crate** (`create.rs` is 2,771 lines and `vocab.rs` 767), not in `mr-codec`. Seed generation (letters, dice) is not in the library at all. The rule "the library grows it first" is right, but the spec does not count the extraction work, the API surface it needs, or who owns it.

**Fix:** Add a §4 item listing the library API the GUI needs:
- `create_plan`
- `kits`
- `closing_checklist`
- `current_with_relative_locks`
- `handout`
- `verify_plate`
- `generate_lettered_seed`
- `registration_name`

Add a prerequisite milestone that moves this code from `mr-cli` into a library crate, with the CLI rebased on top of it.

### B-I16. Wizard resume, edit and abandon semantics are missing

**Where:** §8 (L139-140).

**Problem:** The spec does not define:
- which steps can be re-entered;
- what editing step II or IV after plates are engraved does (it invalidates the card);
- what happens on a crash in the middle of step V (which plates are verified, and whether the engraver state is still known);
- what "Cancel" or "abandon" does after secrets or plates exist.

**Fix:** Add a state table with resume points.
- Any change to the template, seats, seeds or roles after the first plate is engraved invalidates the plates. The app lists the plates to destroy, and the user must confirm.
- Abandon means: discard the secrets, list the engraved plates to destroy, and keep nothing.

### B-I17. Plate verification on the dashboard conflicts with sealed and distributed kits

**Where:** §7 D-4 (L118-119).

**Problem:** The dashboard says "unverified plates in amber; Check a plate now". Most plates live in kits held by other people, and the heirs' cards are **sealed**. Checking a sealed card means opening the tamper-evident envelope. The amber state would never clear, and the dashboard teaches the user to ignore amber.

**Fix:**
- Track verification only for plates the user holds.
- Show distributed and sealed plates as "verified at creation, held by kit X" in a neutral style.
- Never ask the user to unseal a card to check it.
- Define "last verified".

### B-I18. The spending wallet: who holds the key, and how it is signed?

**Where:** §1 (L15-16), §6 ("Offline signing only", L106-107), §8 steps II, III and VII; the `Address` mockup.

**Problem:** The hot BIP-85 child is "for everyday payments". The spec does not say whether `mr-gui` holds its seed (which would make the app a hot wallet with a seed on disk, against §10 L165), whether a phone wallet holds it, or how its balance is read. The footer says "Offline signing only". The format spec's BIP-85 rules are also missing:
- the child depends on its parent's passphrase;
- indexes 0 to 15 are reserved;
- the parent must not be a seed an heir holds.

**Fix:** State that the hot child's seed is shown once, to be loaded into an external hot wallet, and never stored. The app tracks the balance by xpub only. Cite the format spec's BIP-85 rules, which the library enforces.

---

## Minor

### B-M1. Non-text contrast fails WCAG 1.4.11

**Where:** §5 Accessibility (L99-101).

**Problem:** Text contrast passes everywhere:

| Pair | Ratio |
|---|---|
| `text` on `ground` | 17.5:1 |
| `text-muted` `#8FA8C8` on `panel` | 7.42:1 |
| `text-muted` `#8FA8C8` on `panel-raised` | 6.02:1 |
| `#B7CBE4` on `panel` | 10.9:1 |
| `frost` button text | 12.9:1 |
| amber on `panel` | 9.81:1 |
| ice on `panel` | 9.66:1 |
| SEALED tag `#6B4A1A` on `#FFD9A0` | 5.99:1 |

But the `line` tokens and the mockup borders that bound inputs, toggles and empty tags are 1.25:1 (`#16294A`), 1.42:1 (`#1C3354`), 1.68:1 (`#2A3E5E`) and 2.0:1 (`#2A4A75`) against `panel`. All are below 3:1. The "Kept at" and holder-name inputs, and the empty signer cells, would be hard to find.

**Fix:** Add "UI component boundaries and focus indicators of 3:1 or better". Use a border of at least about `#4A6A95` for interactive controls.

### B-M2. Text sizes are too small

**Where:** The mockups (the SEALED tag at 8 px, tags at 10-11 px).

**Fix:** Set a minimum text size in §5, for example 12 px for tags and 14 px for body text.

### B-M3. Screen readers will read the Roman numerals as letters

**Where:** D9.

**Problem:** "I", "V" and "X" are read as letters.

**Fix:** Every numeral gets an accessible name, such as "Epoch 3".

### B-M4. The clipboard can leak addresses

**Where:** The `Address` mockup "Copy address".

**Problem:** Windows clipboard history and cloud sync, and clipboard-hijacking malware.

**Fix:** Mark the copy as excluded from history (`ExcludeClipboardContentFromMonitorProcessing` / `CanIncludeInClipboardHistory=0`), clear it after 60 s, and put "verify on signer" before copy.

### B-M5. Address index and scan range

**Where:** §8 step VII.

**Problem:** Hand-out must avoid reusing addresses, and must stay inside the heir's default scan range (the format spec's `export` scan).

**Fix:** State that the library's hand-out chooses the index. The UI never increments it itself.

### B-M6. Executor kit wording and privacy

**Where:** §9 (L150-151).

**Problem:** The executor is the format spec's **helper** role, so the executor kit holds mk1 plates for every seat as well as the card (see B-C1). An executor can also see every coin, but the mockup only says "Private, but recovery needs them".

**Fix:** Name the role mapping, and add "the executor can see every coin".

### B-M7. Legacy and mismatched mockup text

**Problem:** The `Create` Manual panel says "32 slots per epoch", which is the superseded fixed slot table. The preset template uses `multi(…)` with `pk`, where the format spec's preset uses `thresh(3,pk,s:pk…)` and `pkh` heirs.

**Fix:** Take the preset strings and the admission summary from the library.

### B-M8. Seed languages

**Problem:** The format spec supports non-English seeds with consent and a signer-compatibility warning. The UI never mentions them.

**Fix:** State that v1 generates English only, and that reading an existing non-English plate shows the library's consent text.

### B-M9. The footer text "Offline signing only" is ambiguous

**Where:** §6.

**Problem:** USB signing is not offline in the usual sense.

**Fix:** Say "Keys stay on your signers".

### B-M10. D3 is stale

**Where:** D3 (L29).

**Problem:** It says "see §4", but §4 does not resolve the question. The framework thread recommends tarball and AppImage first, `.deb` second, Flathub later, and skipping Snap.

**Fix:** Update D3 or mark it pending.

### B-M11. Rounded amounts hide sats

**Where:** D-1 and D-3.

**Problem:** "0.42 BTC" style rounding in the mockups hides sats.

**Fix:** Always show 8 decimals in Plex Mono, with optional grouping.

---

## Nit

### B-N1. Cinzel has no lowercase

**Where:** §5 Type.

**Problem:** Sentence-case headings will render as small caps.

**Fix:** Note it so the builder does not "fix" it.

### B-N2. The narrow-window rule covers only the sidebar

**Where:** §6 (L107).

**Fix:** Also say what the wizard's step rail does on a narrow window.

### B-N3. Accessibility could name its own test

**Where:** §5 (L99-101).

**Fix:** Name the measurement method (WCAG 2.2 AA) so a future light theme is held to the same test.

---

C/I/M/N = 4/18/11/3
