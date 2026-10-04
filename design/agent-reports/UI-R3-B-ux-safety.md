R3-B: 2 Critical / 14 Important / 9 Minor / 4 Nit

# R3 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 4

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 4 (eca7151, 550 lines). "Lnn" is a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` (14,183 lines). Passages read: §1a kits and BIP-85 convention (L3470-3520, L3675-3770), lettered seeds (L6150-6240), extra-plate rehearsal (L6695-6720), seat guardrails and the hot seed (L7540-7600, L7900-7960), "Unengraved sets" (L9305-9370), the closing checklist (L11000-11025), and restoring the cheap hot wallet (L12225-12290).
- **Previous rounds:** `UI-R2-B-ux-safety.md` (the disposition below), plus R1-B, R1-A and R2-A for context.
- **Owner rulings respected:** desktop first; creator first; Guided, Advanced and Manual; dashboard; sealed heir cards; Origin; D13 (no cold seed online, an offline sitting with a network refusal, signer-held seeds between sittings, one hot seed in the app). No finding re-argues a ruling. Where a ruling *as written* opens a hole, the finding says so and fixes it inside the ruling.
- **Contrast:** recomputed with the WCAG 2.x formula.

**Answer:** Draft 4 fixes every R2-B Critical and Important in substance. The new D13 material is the right direction, but it moves mr1's one seed-to-card check (`mr verify --seeds`) off every computer. It also leaves the ms1 plates, the only seed backups, out of every gate. Both are loss-of-funds paths. Most Important findings sit in the sitting lifecycle: what crosses the removable drive, crashes, signer counts, holders' sittings and re-checks. The others concern the hot seed now living on an online computer.

---

## Part 1. R2-B disposition

| R2 id | Verdict | Notes |
|---|---|---|
| B2-C1 per-deposit heir reminder | HELD | §11 (L495-504): a recurring check-in every (shortest wait − lead), the D-2 "add this deposit's deadline" item with a typed dismissal, the step-8 sentence (L377) and step 1's to-deadline alternative (L370). |
| B2-I1 networks mix | HELD | §4.2 profiles (L110-117), `network` token, units. |
| B2-I2 holder-held seats | HELD, residual | Step 2 (L371), step 4 (L373), step 6 attestation (L375) and §8.1 (L385-386). Residual: the out-of-band check compares only the fingerprint, which a forged record can carry (R3-I11). |
| B2-I3 pre-flight lifecycle | HELD | Step 4 registers `current`'s member, step 7 adopts it, §8.2 deletes it, Jade's count is kept, and step 7 has a refusal row. |
| B2-I4 Receive and later members | HELD | §7 Receive (L356-359), D-5 measured against `current` (L347-349). |
| B2-I5 step 4 failures | HELD | Failure table at L373. |
| B2-I6 verify failure, invalidation, abandon | HELD, residual | `verify_set` mapping (L375), `plates_to_destroy` (L95, L394), abandon list (L403-406). Abandon has new gaps under D13 and §12 (R3-I12). |
| B2-I7 passphrases | HELD | §10.1 (L433), the step 3 masked field, §10.4. |
| B2-I8 seeds between sittings | SUPERSEDED by D13, residual | Cold seeds are never stored (L478). The crash rule moved to the sitting, where it has new gaps (R3-I2). |
| B2-I9 reopening a setup | HELD, residual | §12 "Open a setup from its plates" and the passphrase text. The hot wallet cannot be brought back into a reopened profile (R3-I8). |
| B2-I10 `.ics` content | HELD | L506-510. |
| B2-I11 tags, quorum path | HELD | §7 terms and tag table. |
| B2-I12 tip source, tip anchor | HELD | L138-139, L134-137. |
| B2-M1 control-edge | HELD (Nit) | `#5F80AE` measures 4.47:1 on `panel` (the spec says 4.5:1), 3.63:1 on `panel-raised` and 3.55:1 on the glow. All are at least 3:1, which is what controls need. Fix the stated figure (R3-N1). |
| B2-M2 heir hue | HELD | Text tags on every role tile (L267-269). |
| B2-M3 band and units | HELD | |
| B2-M4 Core wallet | HELD | |
| B2-M5 lead cap | HELD | |
| B2-M6 step 8 wording | HELD | |
| B2-M7 hot words shown once | PARTLY | Step 3 shows the words for typing into the app, but does not say they can be shown again until the sitting ends (R3-M4). |
| B2-M8 Krux and Specter | HELD | |
| B2-M9 re-check | HELD for public plates; an ms1 re-check has no route under D13 (R3-I13). |
| B2-M10 printing | HELD | §10.4. |
| B2-M11 KDF details | HELD (owner named: the plan) | |
| B2-M12 numerals | HELD | D9, §5.4. |
| B2-N1, N2, N3 | HELD | |

Totals: held 22, held with residual 4 (I2, I6, I8, I9), partly 1 (M7), not held 0, regressed 0.

---

## Part 2. New findings

### Critical

#### R3-C1. Under D13 nothing checks the minted card against the seeds outside the online computer, so online malware can swap keys or the policy undetected

- **Where:** §4.6 (L189-243), step 3 (L372, the sitting plan), step 4 (L373), step 6 (L375, "`verify_set` … keys only: the chain is ms1 plate to seed in the sitting, seed to key record, key record to the signer's export, key to card"), §8.1, §4.3 "Trust on a later host" (L167-169).
- **Problem:**
  - mr1 makes `mr verify MR1_CARD --seeds SEEDS_YOU_HOLD --keys …` the gate before a set is recoverable, "since comparing the seeds with the keys is the only check that the seat map and the passphrases are right" (mr1 L9318-9323). Its extra-plate rehearsal is also a run with seeds (L6703-6715).
  - D13 replaces the seed link with "seed to key record" inside the sitting. Every later link then runs on the online computer: import of the sitting record, the USB export from the signer, the mint, and the typed read-back of the steel card. That computer is exactly the one D13 treats as untrusted.
  - **Attack.** Malware edits the sitting record on the drive, or the app's memory after import, and puts its own xpub on a seat whose signer is not at the desk. Good targets are an heir seat (made in the creator's sitting, never registered) or the second and third co-signer seats of a 2-of-3. It can keep the true fingerprint, because an xpub's origin fingerprint is unauthenticated metadata.
    - The card is minted and engraved from that record.
    - Step 6 "verifies" the steel card against the same forged record.
    - The creator's Coldcard accepts the registration, because its own key is in the policy, and its address matches the app's.
    - The mk1 plates, kit sheets and seat-check lines all agree with the forgery.
  - Result: the heir path, or the quorum, belongs to the attacker. Funds are lost at the heir deadline, or at once for a quorum swap. The sealed heir kit is "verified before it is sealed" by the same online app (L375), so the heir never detects it either.
  - The sitting plan carries no template (L231-232), so the sitting cannot show the policy for confirmation either. Malware could make the heir deadline "now", or turn 3-of-5 into 1-of-5, and only the device's registration screen stands in the way.
- **Fix (inside D13, no cold seed online):**
  1. **Add a card-check sitting** after step 6 and before step 7 opens: an offline sitting that takes the `mr1` card **typed from the steel** and the seeds, either kept in memory from step 3 when the sitting runs on a second computer and stays open through steps 4-6, or typed again from the ms1 plates, which also rehearses recovery. It runs `verify_set` **with seeds**, which is mr's own command. It shows the policy in the library's step 1 words (thresholds, heirs, every deadline) for the user to confirm, and produces a "card checked offline" line in a small sitting record. §8.1 gates step 7 on it. This is also the honest home for the closing checklist's `--seeds` items (R3-I3).
  2. Add the **template and the step 1 summary to the sitting plan**, and have the sitting show it in words before any seed is typed ("You are making seeds for: 3 of 5, heirs after block H …").
  3. The step 3 sitting shows a short **record digest** (for example 6 words) that the user writes down. The online app shows the digest of what it imported, and the user must type it before step 4 continues. That catches tampering in transit. The card-check sitting catches anything after import.
  4. Holder seats: see R3-I11. The holder's own seeded `mr verify` is the check there, and it already gates step 8. Keep that.

#### R3-C2. No gate requires the ms1 plates, the only seed backups, to exist and be verified before minting or the first address

- **Where:** §8.1 (L381-390), step 3 (L372), §4.6 output (L239-241, "which ms1 plates were verified"), step 5 (L374), §8.2 (L399-402).
- **Problem:**
  - §8.1's gates speak only of "every plate engraved **here**", meaning the online queue of the card and mk1 plates. ms1 plates are engraved in the sitting, and nothing consumes the sitting record's "which ms1 plates were verified".
  - §8.2 expects a sitting to end early with some plates unverified. Its record (or a later one) can then be imported with seeds that have no plate. Step 4 mints, step 6 passes (keys only), and step 8 hands out an address.
  - That seed then exists only on one signer, D13's "signer-held only". When the signer fails, is reset after wrong PINs, or is lost, the seat is gone. In `owner-heir` the owner's coins wait for the heir path. If it was the heir's seed, the heir path is dead. In 2-of-3, one more loss loses everything.
  - Step 5's "engraved and verified in the sitting" label suggests this cannot happen. Nothing makes it so.
- **Fix:**
  - Step 4's mint is disabled until the imported records show, for every seed marked "made in this creator's sitting", an ms1 plate that was engraved and read back (checksum, letter, fingerprint). The disabled reason names the letters still missing: "Seed C has no verified plate yet: run a sitting for seed C."
  - For holder seeds, the holder's attestation (L375) must name the ms1 plate as well as `mr verify`, and §8.1's step 8 gate covers it.
  - The sitting refuses to write a record entry for a seed whose plate was not verified, or writes it as "plate not verified", which the online app treats as blocking.

### Important

#### R3-I1. The removable drive is a two-way, unauthenticated channel: malware in, secrets out, swapped or stale files, and xpubs left behind for decades

- **Where:** §4.6 "Input", "Output", "Channel" (L230-243), step 3 (L372).
- **Problem:**
  - **In.** A drive that has been on the online computer is mounted on the sitting system, which holds every seed. A live system's automounter, indexer and thumbnailers parse every file on it. The plan parser itself runs inside the secret-holding process. The spec sets no rule for either.
  - **Out.** A compromised sitting system can write seeds to the drive: in extra files, slack space, or extra or reordered fields of a "plain text" record. The online app's "shows it in full before importing" invites the user to read a long file but checks no structure.
  - **Swap or stale.** Nothing binds a record to its plan or draft. An old record, another profile's record or another network's record can be imported. Step 4's USB comparison catches most of these for seats whose signer is present, but not for holder seats or seats checked by record alone.
  - **Privacy.** The plan and the record hold every seat's xpub, the hot child's xpub and its four addresses, the structure, and sibling-card history inputs. Whoever finds that stick in a drawer sees every coin, which is the same exposure §9 builds sealed bags to prevent. Nothing tells the user to wipe it. Abandon does not list it (R3-I12).
- **Fix:**
  - Plan and record carry a plan id (random), network, profile id and draft revision. The app refuses a record whose id or revision is not the current draft's ("this record belongs to another plan").
  - The record has one canonical encoding. The online app rejects any byte the library did not expect, and checks every key record against the plan's seat paths and letters.
  - Recommend a dedicated, freshly formatted drive. The sitting reads only the plan file by name, from a drive it does not let the OS auto-index (where the live image allows; see R3-I10). The guide says to turn off automount and preview on the online side.
  - After import, the app tells the user to delete both files and reformat the drive, and lists the drive under abandon.
  - Long term: QR is already in §13. Name it as the preferred channel once camera support exists.
  - Pair with R3-C1's record digest.

#### R3-I2. A sitting that crashes or stops mid-way: partial or duplicate ms1 plates, unknown progress, and seeds that cannot be re-entered

- **Where:** §4.6 (L225-229), §8.2 (L399-402), §10.1.
- **Problem:**
  - The sitting "stores nothing", so after a crash or a network blank-out (L218-219), nobody knows which ms1 plates were engraved, half-engraved or verified. The online app "tracks only which plates are still to do", but learns that only from a record that was never written.
  - Re-running the sitting "for the seeds whose plates are not yet verified" therefore covers every seed. The guided flow would **engrave a second ms1 plate** for a seed whose first plate already exists. An untracked extra copy of a secret then exists, and nothing says to destroy it. A plate cut off mid-engrave holds part of a seed and is never named as spoiled. §8.2's spoiled-plate rule covers only online plates.
  - "Type that seed again (from their written copy or the signer's own view-seed screen, where it has one)": nothing earlier tells the user to make a written copy. A paper copy of a cold seed is a new, unlisted secret with no destruction rule. Some signers have no view-seed screen, and the spec's own "where it has one" admits this. For a seed made on such a signer, before its plate was finished, the seed can no longer be read anywhere, and the spec gives no next step.
- **Fix:**
  - A new sitting starts by asking, per seed in the plan: "Do you already have a steel ms1 plate for seed <L>?" If yes, the seed is read from that plate ("existing, from its ms1 plate"), and the plate is read back and kept, not re-engraved. If a plate was being engraved when the last sitting stopped, show "destroy it: it holds part of seed <L>" before anything else.
  - Delete "written copy". Name the re-entry sources: the plate, then the signer's view screen.
  - Where neither exists, the guide says: "seed <L> cannot be recovered: wipe it from <device> and make a new seed with letter <L>". The plan is then unchanged, because the letter and seat stay the same.
  - On a network blank-out, before stopping, the sitting shows one non-secret screen: which plate was in progress, if any.

#### R3-I3. mr's seed-dependent refusals and the closing checklist's `--seeds` items have no home in the D13 flow

- **Where:** §4.1 (`create` from public records, L101), step 3, step 4 mint, §8.1 ("every closing-checklist item before registration is ticked"), §14 Q7.
- **Problem:**
  - Several mr guardrails fire only when `create` is given the seeds.
    - BIP-85 children detection refuses a child on a cold seat. "Otherwise it prints 'BIP-85 children cannot be detected'" (mr1 L7550-7560).
    - The letter check by derivation, and the "passphrase missing or wrong" refusal (L6230-6240).
    - The 12-word refusal. Step 3 does move this one into the sitting.
  - Minting from public records online silently drops the first two.
  - The library's closing checklist, shown verbatim (§4.1), contains "`mr verify MR1_CARD … --seeds SEEDS_YOU_HOLD …`" and the per-seed rehearsal "`--seeds EVERY_SEED_BUT_L`" (mr1 L9318-9335). §8.1 makes ticking them a gate, but the online app has no seeds and no screen to run them. Users will either be stuck or tick items they never ran.
- **Fix:**
  - The sitting runs every seed-dependent check of `create_plan` over the seeds it holds and the plan's seats: child detection against every seat key in the plan, the letter check and the passphrase check. It writes the result into the record. The online mint shows "checked in the sitting" for them, instead of mr's "cannot be detected" line.
  - Map each checklist item that needs seeds to the card-check sitting (R3-C1), which ticks it by its record. The online app never offers a manual tick for them.

#### R3-I4. "Each seed is loaded onto its signer" assumes one signer per seed, including heirs' seeds, and the spec never counts the devices or says what to do with fewer

- **Where:** §4.6 (L225-229, L233-236), step 3 (L372), §12 (L515-519), abandon (L403-406).
- **Problem:**
  - Every seed made in the creator's sitting is loaded onto "its signer" before engraving. `3of5-2heirs` made by one creator is 7 seeds, so 7 Coldcards or Jades. Most users own one or two.
  - Heir seeds do not sign before recovery and need no signer at all for step 4: their key comes from the sitting record. Loading them anyway puts an unneeded copy of the heir's seed on a device the creator keeps, beside the creator's own.
  - If the user wipes and reloads one device per seed, which is the natural workaround, the spec's later assumptions break:
    - §8.2 "those seeds are on their signers";
    - §12 "every seed already on a signer" means no sitting;
    - abandon's "wipe unless reused".
- **Fix:**
  - Step 2 shows the signer count the plan needs, and which seeds must stay on a signer: the quorum's signing seeds.
  - An heir's seed, or any seed that never signs at slot 0, is not loaded onto a signer. Its key comes from the sitting record, and between sittings it lives only on its ms1 plate. That is still within "no cold seed online".
  - A seed loaded and then wiped is recorded as "plate only". §12 and §8.2 route it to a sitting that reads its ms1 plate.
  - If Brian intends "Signer-held only" to cover heir seeds too, ask him: the ruling as written forces either 7 devices or extra copies.

#### R3-I5. A refused seed has already been exposed to the online computer, and the texts do not say so; detection is also too narrow

- **Where:** §4.6 (L201-210), §10.1.
- **Problem:**
  - The hot-seed field "refuses a cold seed". The global filter says "This looks like a seed … use an offline sitting." By then the words have passed through the keyboard, the IME, possibly the clipboard (for a paste) and process memory of an online machine. The refusal prevents storage, not exposure, and the text implies the seed is safe.
  - "Parses as a BIP-39 phrase" needs a valid checksum. A seed with one typo, 23 of 24 words, or a phrase split across fields passes the filter and is stored in a free-text field ("Kept at", a name) in the profile file.
- **Fix:**
  - The refusal text adds the consequence and the remedy: "If these are the words of one of your cold seeds, treat that seed as exposed: before any deposit, make a new seed for its letter in a sitting; if the setup holds coins, plan a move (Recovery manual)." It links to the move procedure. For a paste, it clears the clipboard.
  - Detect on a run of 6 or more BIP-39 words, or an `ms1` prefix, whether or not the checksum is valid. Exempt the app's profile passphrase field, where a diceware phrase is legitimate (R3-M8).

#### R3-I6. The online hot seed: a hot seat in the template becomes an online path to cold coins, and there is no compromise flow or amount limit

- **Where:** step 2 (L371, "a hot seat in the template only in Advanced or Manual"), §4.6 (L198-206), §10.3 (L478-481), §7.
- **Problem:**
  - mr1 designed `@X` for "a hot device". D13 makes the online desktop that device, permanently. With a hot seat in the template, whoever steals the profile file and its passphrase (keylogger, malware) can spend **cold** coins by the hot path when its lock opens. No screen says so.
  - No flow exists for "my spending wallet may be compromised": sweep the hot wallet, retire the child (`--retire-child`, mr1 L7950-7960), and, with a hot seat, move every cold coin before the hot path opens.
  - "The hot wallet should hold only small amounts, and the dashboard says so beside its balance" gives no threshold and no action.
- **Fix:**
  - When Advanced or Manual adds a hot seat, show: "This seat's seed lives in Refugium on this online computer. Whoever steals it can spend these coins by this path from <date>." It needs an explicit confirmation.
  - Add a "Spending wallet compromised" action. It guides the sweep and the child retirement (a sitting), and opens the Move procedure for any setup with a hot seat.
  - Add a user-set ceiling for the hot balance (*default*, for example 0.01 BTC). Above it, an amber D-2 item offers "Move the excess to cold" with an address from Receive.

#### R3-I7. "Exactly one seed" conflicts with one spending wallet per setup, and step 8's purpose question no longer fits an app-held seed

- **Where:** §1 (L38-40), D13, §4.6 (L198), step 2 (L371, toggle per setup), §4.6 work ("Per setup with a spending wallet: derive the hot child"), §12 ("unless a new seed or hot child is"), D-1 and step 8 (L377).
- **Problem:**
  - Each setup with the toggle gets its own hot child, so the app ends up with several seeds. mr1 also allows reusing one child on a later card (`--hot-on`, L7932-7936). The spec picks neither.
  - The hot field matches "the seed whose public record the sitting exported", in the singular.
  - Step 8 asks "which of four addresses your hot wallet shows". When the app *is* the hot wallet, the purpose is the one mr wrote (BIP 86, mr1 L12260-12266), and the question is meaningless or invites a mismatch.
- **Fix:**
  - Decide (ask Brian): one hot wallet per profile, reused by later setups through `--hot-on`, or one per setup with D13's "one seed" reworded as "only hot seeds".
  - Step 8's purpose question applies only when the user chose "another wallet". An app-held seed uses BIP 86 account 0.

#### R3-I8. The spending wallet cannot be brought back into the app after "Open a setup from its plates", and the hot field has nothing to match

- **Where:** §12 (L520-523), §4.6 hot field, §10.3 passphrase text (L476-477).
- **Problem:**
  - After a lost computer or a forgotten passphrase, the reopened profile is watch-only and has no sitting record of the hot child. The hot field "accepts only the seed whose public record the sitting exported", so the user cannot restore their spending wallet in Refugium at all.
  - The card's bundle list names the child (`A/24/i:86:0`), but its xpub needs the parent seed.
  - The passphrase text promises "your plates restore everything", which is untrue in this app.
- **Fix:** "Open from plates" ends with "Restore your spending wallet". It exports a sitting plan with the child entry from the card. The sitting derives the child from seed <L>'s ms1 plate, or the user uses the signer's BIP-85 menu (§14 Q7), and writes its public record. The field then accepts it. Also show mr's restore line ("restore this wallet in any BIP 86 wallet …", mr1 L12270-12280) as the out-of-app route.

#### R3-I9. On one computer (the recommended live USB), the hot words can only cross the reboot on paper

- **Where:** §4.6 (L221-222, L236-238), step 3 (L372, "Back online, the app … takes the hot seed in its one field").
- **Problem:**
  - With the live-USB option, the sitting and the online app run on the same machine at different times. The sitting's memory is gone before the online app starts.
  - The 12 or 24 hot words must therefore be written down. This creates a paper copy of the hot seed, which, through BIP-85, is tied to a cold parent's letter. The spec never asks for it, never names it, and never says to destroy it.
- **Fix:**
  - Step 3 asks whether the sitting will run on this computer or another. On this computer, the guide says: "write the spending wallet's words on paper, type them into Refugium after restarting, then destroy the paper", with a checklist tick.
  - Better: offer deriving the child on the signer (Coldcard's BIP-85 menu, §14 Q7) and typing it from the device screen into the online app, which needs no paper.

#### R3-I10. The first-time creator has no route to a sitting environment, and "an interface is up" is undefined, so the sitting may never start

- **Where:** §4.6 (L216-224), D13, D2 and D3 (builds), step 3.
- **Problem:**
  - Guided Create depends on the user producing an air-gapped computer or "a live USB system started with networking off", and getting `mr-gui` onto it. The spec names no image and no procedure, and gives the reproducible-build promise (D2) no live image. A first-time creator stops at step 3.
  - "Refuses while any non-loopback network interface is up", with no override.
    - Ordinary macOS installs typically keep virtual interfaces administratively UP even with Wi-Fi off (`utun*`, `awdl0`, `llw0`, `bridge0`).
    - Windows keeps virtual adapters (Hyper-V vEthernet, VPN TAP, Bluetooth PAN).
    - A Linux live system's NIC can be admin-UP with no carrier.
  - Depending on the definition, the check either refuses on nearly every Mac and many PCs, a dead end with no override, or is trivially satisfied.
- **Fix:**
  - Define "network up" precisely: any non-loopback interface with carrier or link, or with a non-link-local address, or any default route, or a wireless radio that is not rfkill-blocked or off. Name the platforms where the check is reliable.
  - Step 3 offers a guide per platform. Better, ship a reproducible minimal live image (part of D2) with no network stack or with networking disabled, carrying `mr-gui`, its fonts and a screen reader (R3-M5).
  - The refusal screen names the interface it saw and how to turn it off on that OS.

#### R3-I11. Holders' own sittings: no holder plan, no transfer channel, and a fingerprint-only out-of-band check

- **Where:** step 2 (L371, "in their own sitting"), step 4 (L373), §4.6 Input.
- **Problem:**
  - The only plan the spec defines is the creator's full plan: every seat, letter, round, hot-child parent and sibling history. Giving that to a co-signer or an heir reveals the whole structure.
  - Nothing says how a holder obtains a plan, which binary or computer they use, or how their record travels back. Email is the likely default, and it is open to tampering in transit.
  - Step 4's out-of-band check "asks for the fingerprint to be confirmed". A substituted mk1 record can carry the true fingerprint in its origin with the attacker's xpub, so the check passes. The holder's seeded `mr verify` at their kit (§8.1, step 8 gate) does catch it later, but only after the card and every plate are engraved.
- **Fix:**
  - Add a **holder plan**: only that holder's seats (seat index, round, network and letter). No other seat, no hot-child data, no siblings.
  - The holder's sitting record holds only their key records.
  - The out-of-band check compares a short digest of the xpub (for example the first and last 8 characters, or a word digest), read aloud from the holder's sitting screen, not the fingerprint alone.
  - Name the channel options and their privacy. The record is public but reveals that holder's key.

#### R3-I12. Abandon can destroy plates of seeds shared with other setups, and misses holders, drive files and funds

- **Where:** §8.2 Abandon (L403-406), §12 (seeds shared across setups, L515-519).
- **Problem:**
  - "Engraved plates to destroy" does not exclude **ms1 plates of seeds that serve another setup** (§12's whole point) or another bundle account. Abandoning a second setup could guide the user to destroy the only backup of a funded first setup.
  - "Wipe unless reused" covers signers but not plates.
  - Also missing from the list:
    - kits, cards or mk1 plates already handed to holders;
    - holders' registrations;
    - the plan and record files on the drive (R3-I1);
    - the paper copy of hot words (R3-I9).
  - No funds check: abandon after a test deposit to a member or to the hot wallet would wipe its seeds.
- **Fix:**
  - The destroy list is exactly `plates_to_destroy` over "this draft → nothing", restricted to plates engraved for this draft, and never an ms1 plate whose letter any other setup, bundle entry or profile uses ("keep plate <L>: it serves <setup code>").
  - Add the missing items.
  - Abandon is refused while any member or the hot wallet has a balance or history, until the user sweeps.

#### R3-I13. Re-checking an ms1 plate has no route under D13

- **Where:** D-4 (L343-346, "A re-check reuses step 6's read-back"), D-2 ("a plate re-check the user scheduled").
- **Problem:** Step 6's read-back runs in the online app and covers only public plates. Re-checking an ms1 plate there means typing a secret into the online app, which D13 forbids and §4.6's filter refuses (after exposure, R3-I5). So scheduled ms1 re-checks either never complete or lead the user to type a seed online.
- **Fix:** For an ms1 plate, D-4 and D-2 send the user to a sitting ("Check plate <L> in an offline sitting"). That sitting reads it back and writes a record line "plate <L> verified <date>", which the app imports. The online re-check is only for `mr1` and `mk1` plates.

#### R3-I14. Editing after the sitting: which changes need a new sitting, and when the old record goes stale

- **Where:** §8.2 Edit (L394-398), step 3.
- **Problem:** §8.2 lists plates to destroy, but not that changing seats, rounds, letters, a passphrase, the hot-child parent, history input or network invalidates the **seat records** and the hot child. Seats moved in step 2 after step 3 leave the app holding records for the wrong paths.
- **Fix:** `plates_to_destroy` (or a companion `records_to_redo`) also returns which seeds need a new sitting. The edit confirmation says "seeds A and C need a new sitting", and bumps the plan revision so the old record is refused (R3-I1).

#### R3-I15. The prerequisite list omits "mint from public records", without which Create cannot finish under D13

- **Where:** §14 Q5 (L540-541) and Q7 (L545-548), §4.1 (L101).
- **Problem:** `create` today needs the hot child's parent seed. Under D13 the online app never has it, so a setup with a spending wallet cannot be minted. The same applies to any seat whose seed-only checks D13 moves (R3-I3). Q5, the list of prerequisites "before Create can finish", leaves this out, so a plan could start without it.
- **Fix:** Add the mr1 change (create from key records plus the child's public record, and the seed-dependent checks as a sitting-side `create_plan` part) to Q5 and M0.

### Minor

- **R3-M1. The hot-seed alternative conflicts with mr1.** §4.6 L204-206 and §14 Q2 offer "a fresh seed made on the computer". mr1's ruling (§9 Q25, L7567, L3478) is that the hot seed "is always a BIP-85 child of a cold seed". A fresh seed is outside the bundle's restore, needs its own ms1 plate and lettered entry, and would need engraving from the online app. **Fix:** the decision card states this conflict, and that mr1 wins unless the spec thread changes it.
- **R3-M2. An existing seed's letter at step 2.** The online app must assign the letter of an "existing" seed before the sitting, but never sees its word 1. A mistake is found only in the sitting, which cannot change the plan, so the user goes back online, re-exports, and runs the sitting again. **Fix:** step 2 shows the 16-block table ("find word 1 of this seed in this table; pick its letter"), and the sitting's mismatch text names the right letter and the step to fix.
- **R3-M3. The sitting does not show the plan before work starts.** Covered in R3-C1 fix 2, but a minimum is needed even without the template: show network, seats and letters, and require a confirmation before the first seed is typed.
- **R3-M4 (B2-M7 residual). Hot words shown once.** Say the hot words can be shown again until the sitting ends, and that the public record is written before the words are dropped.
- **R3-M5. Accessibility in the sitting.** A blind or low-vision creator on a live USB needs a screen reader present on that system. §10.1 hides secret widgets from the accessibility tree unless enabled. **Fix:** the sitting guide names a live system with a screen reader, and allows the opt-in in the sitting, where no other program is online.
- **R3-M6. The passphrase text.** L476-477 "never funds: your plates restore everything". Add: "your spending wallet comes back from seed <L>'s plate".
- **R3-M7. The hot balance warning is advisory only.** It is folded into R3-I6. If R3-I6's ceiling is rejected, at least warn when a single receive into the hot wallet exceeds the ceiling.
- **R3-M8. False positives in the seed filter.** A diceware profile passphrase or an RPC password made of BIP-39 words passes the checksum about 1 time in 16 (12 words) and would be refused as "a seed". Exempt those fields from the filter, but keep them masked and out of history.
- **R3-M9. The spending wallet has no Receive.** §7 Receive is per setup. Specify Receive for the spending wallet: a fresh BIP 86 index, show-on-screen, and the clipboard rule.

### Nit

- **R3-N1.** §5.1 L257: `control-edge` measures 4.47:1 on `panel`, not 4.5:1. Controls need only 3:1, so state "4.47:1".
- **R3-N2.** The header (L9-10) still says "Not yet re-reviewed"; update it after R3.
- **R3-N3.** Step 3's table cell (L372) is about 330 words of mixed sitting and online actions. Move the sitting procedure into §4.6 as a numbered list and keep the step cell as pointers. Builders will miss clauses.
- **R3-N4.** §4.6 L233 "type a seed made on a signer or an existing one" and step 3's three methods name the same thing three ways. Use step 3's labels ("made here", "made on the signer", "existing") everywhere.
