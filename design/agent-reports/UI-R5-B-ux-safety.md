R5-B: 1 Critical / 10 Important / 12 Minor / 3 Nit

# R5 review, lens B (UX and safety): SPEC_ui_refugium_wallet.md draft 6

- **Spec:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, draft 6 (4fd0133, 791 lines). "Lnn" is a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` (master 384a9a1). Passages read for this round:
  - §7a "Hot device lost or stolen" (L13512-13640);
  - the closing checklist's holder and sealed-heir clauses (L9580-9630);
  - §5c *Heir card modes* (L6788-6830);
  - the letter and 12-word rules (L6285-6310: the letter is the top 4 bits of the entropy, so there are 16 letters, capped at 16 letters and 16 seeds, L118);
  - the r36 `kc:` key check and its replacement in r37 by the seat check `sc:` (L1075-1135).
- **Previous round:** `UI-R4-B-ux-safety.md` (disposition in Part 1). I read R4-A for context.
- **Owner rulings respected:** desktop first; creator first; Guided/Advanced/Manual; dashboard; heir cards sealed by default; Origin; D13; D14 (random word 1, SeedHammer check with remakes, offline-computer fallback, one shared BIP-85 hot child typed into the app). No finding re-argues a ruling. Findings that touch D14 target the text as written, where it leaves a hole.

**Answer:** Draft 6 fixes R4-B's three Criticals in intent. One of the three still fails on the route most users will take first:

- **The fallback sitting.** The fork does not yet have the closing-sitting features, so for now the closing sitting runs as a live system on the user's own computer. On that route the closing sitting's screen no longer exists when steps 8 and 9 ask the user to tick the signer against it. Nothing is written down to compare against, so the R4-C1 anchor is gone (R5-C1).

The Important findings are concentrated in D14's new material:

- paper copies of seed words that nothing tracks;
- a Coldcard entropy gate that runs after the plates are cut;
- the device juggling needed to load heir and plate-only seeds;
- no way to get words back from an ms1 plate to load a signer;
- a fingerprint shown before the passphrase is applied;
- letter clashes with seeds that holders make;
- a sealed-heir check that hands the heir the card, against mr1;
- a policy-check paper that has no path after a legitimate edit or a loss;
- a compromise flow that marks setups compromised that mr1 says are not, and runs the sweep on the compromised host;
- "Open from plates" restoring a hot child that may be compromised.

---

## Part 1. R4-B disposition

| R4 id | Verdict | Notes |
|---|---|---|
| R4-C1 registered policy anchored only online | **NOT HELD on the fallback route; held in form on the SeedHammer route** | §4.6.5 "What to register" (L387-392), step 8 (L574) and step 9 tick the signer against "the closing sitting's screen". On the default fallback (a live system on the user's own computer, §4.6.2) that screen is gone once the user reboots online. The R4 fix's paper "address check" line was dropped, so nothing offline is left to compare with. Guided also adopts the step-4 pre-flight registration, made before the closing sitting, and says nothing about how the user sees an adopted registration on the device. Step 8 also asks the user to tick `kc:`, which mr1 r37 retired and which no signer shows. See R5-C1 and R5-M9. |
| R4-C2 edit or abandon destroys a live card | HELD | §8.2 L603-605: the setup is live at its first registration, read-only, no plate of it on a destroy list, abandon for drafts only. Residual: a live setup that was never funded can never be retired (R5-M11). |
| R4-C3 compromise flow contradicts mr1 §7a | **PARTLY HELD** | Stop-receiving, destination first, race wording, `--compromised` and `--retire-child`, and kit labels are all present (L503-515). Still wrong against mr1 (R5-I9):
- Setups where the child is only the cheap wallet are marked COMPROMISED, but mr1 L13521-13523 says such a card keeps its members.
- The steps run in the wrong order: the cheap wallet is swept before the hot-path race.
- The hot-path sweep is signed on the compromised computer, where mr1 requires "a clean signer, never from the lost device's backup".
- The flow cannot be reached when the computer was lost. |
| R4-I1 no Send | HELD | §7 L497-502. Residuals in R5-M4: the clipboard re-read is theatre, and change is unspecified. |
| R4-I2 holder checks | **PARTLY HELD; REGRESSED for sealed heirs** | `sc:` replaces the invented digest, and a holder closing sitting is defined (L398-402). But "A sealed heir who made their own seed does this before the bag is sealed" makes the heir type the card and every mk1 plate. That hands the heir the set, which sealed mode exists to prevent. mr1 L9586-9590 has a sealed heir run `--seat-lines` "without opening the bag" (R5-I1). |
| R4-I3 policy confirmation by memory | HELD, residual | "Policy check" words on paper, recomputed in the closing sitting, which refuses on a mismatch (L276-280, L384-385). R4-I3's fallback for a legitimate edit (a word confirmation with the diff) was dropped, and a lost paper is not covered either (R5-I2). |
| R4-I4 type every public plate twice | HELD, residual | Typed once, in the closing sitting (step 6 L572). Public results are saved incrementally (L270-272). The "what you will need" card names only the route and a wired keyboard, with no plate count or time estimate (R5-M10). Where the SeedHammer stores those saved strings is a privacy question (R5-M3). |
| R4-I5 any edit refuses every record | HELD | §8.2 L600-602: only the named seeds are refused. A conflict with the policy-check paper is new (R5-I2). |
| R4-I6 fewer devices than signing seeds | PARTLY HELD | Plate-only seeds and the below-quorum refusal are in (L316-319). §12 L728 still says "Keys for signing seeds come from their signers", and nothing says how a plate-only seed is loaded from its plate (R5-I6). |
| R4-I7 resume asks only about plates | HELD | L342-347 asks "Is it on a signer?", with Coldcard View Secret opened before the passphrase and a Jade wiped. |
| R4-I8 Apple Silicon, Secure Boot, Bluetooth | HELD, residual | Boot support stated, wired keyboard on the step-1 card. No route is named for an Apple-Silicon-only creator while the fork lacks a feature (R5-M10). |
| R4-I9 second setup needs heirs' plates | HELD | §12 L729-733: the heir's plate is in their kit, possibly sealed; the plan offers the heir's own holder sitting or a new heir seed. |
| R4-I10 non-English seeds | HELD | Refused in v1 Create (L307-310). |
| R4-I11 prerequisites | HELD | Q5 lists item 11 or mr's fallback. I confirmed §5c is merged in mr1 (L6788 on). |
| R4-I12 abandon and shared child | HELD | L615-617. |
| R4-M1 ceiling amount | HELD | L493-496. |
| R4-M2 footer | HELD | L81. |
| R4-M3 Jade made-on-signer | HELD (by D14) | The plate-before-load rule is gone, and resume wipes a Jade seed that has no plate. |
| R4-M4 drive mount | HELD | L289-291 (noexec, nodev, nosuid; read by name). |
| R4-M5 holder keys at import | HELD | §4.6.3 item 6. |
| R4-M6 holders need an engraver | HELD | Step 2. |
| R4-M7 hot-field paste | HELD | It refuses paste. |
| R4-M8 compromise scope | HELD | §4.6.1 and the step-9 device line. |
| R4-M9 open-from-plates leads to the spending wallet | HELD, but now unsafe after a loss (R5-I10) | |
| R4-M10 D-2 blocking states | HELD | |
| R4-N1 record digest | HELD (moot) | Replaced by the policy check. |
| R4-N2 Kept-at hint | HELD | |
| R4-N3 §10.3 rule cite | HELD | L293 cites rule 2. |

**Regressions:** one. The sealed heir's own check (R4-I2 → R5-I1) now exposes the card to the heir.

---

## Part 2. New findings

### Critical

#### R5-C1. On the fallback route, steps 8 and 9 tick the signer against a closing-sitting screen that no longer exists; the R4-C1 anchor is lost and the steps cannot honestly be completed

- **Where:** §4.6.5 "What to register" (L387-392); step 8 (L574); step 9 (L575: "ticked against the closing sitting's first address"); §8.1 (L589-590); §4.6.2 "Where" (L255-262, fallback = "a live system started with networking off").
- **Problem:**
  - Until the SeedHammer fork has the closing-sitting runs (§14 item 8), the closing sitting runs on the fallback. For most creators the fallback is their own online computer booted into the Refugium Sitting image. Step 8 runs in the online app, so the user must reboot, and the sitting's screen is then gone.
  - The spec gives no artefact to carry across the reboot. The R4-C1 fix had "a short address check … onto the user's paper" and "One computer: the paper line"; draft 6 dropped it.
  - The user then has two choices:
    - re-open a closing sitting for every device registration, which needs every seed again, since the closing sitting holds the seeds; or
    - tick without comparing.

    The first is a dead end for ordinary users. The second restores R4-C1's loss-of-funds attack: a forged registration keeps the creator's key, the device and the online app agree, and the first deposit goes to the attacker's quorum.
  - Guided step 8 "adopts" the registration made in step 4's pre-flight, before the closing sitting existed. The import screen that showed the keys is long past, and the spec does not say what the user looks at on the device to tick it.
  - The tick list includes "`kc:`". mr1 r37 M-1 (L1128-1132) replaced `kc:` with `sc:`, and "signers never show a seat check" (L1134). The user is asked to tick a value the device cannot show, which trains them to tick without looking.
  - The comparison itself is "each seat's xpub text", about 111 characters per seat for 3 to 5 seats on every device. That is the heaviest comparison in the product, and it sits at the point where users are most tempted to skim.
- **Fix:**
  - Make the anchor a **written address check** that works for both routes:
    - For each member steps 8 and 9 will use, the closing sitting shows the address at the exact index step 9 will hand out (carried in the plan from step 4, R5-M5), as its first 10 and last 10 characters in grouped large type.
    - The user writes this line on the policy-check paper.
    - The 20 bech32 characters are 100 bits. Matching them would need a forged key set ground to 2^100, so no attacker can register a forged policy that still matches.
  - Step 8 then asks: register, then open the device's own address view of that registered wallet (Coldcard: the registered miniscript wallet's address explorer; Jade: the registered wallet's verify-address), and tick that its address equals **the paper line**.
  - This covers adopted step-4 registrations the same way. The xpub-by-xpub comparison stays as an Advanced option, against the sitting screen on the SeedHammer route only.
  - Step 9 ticks against the same paper line.
  - Drop `kc:` from L389, L574 and L778.
  - The address-check sitting for later members is seed-free (the card typed from steel), so it can run without the seeds. Say so.

### Important

#### R5-I1. A sealed heir's own check makes them type the card and every mk1 plate, handing them the set; mr1 checks a sealed heir by seat lines without opening the bag

- **Where:** §4.6.5 Holders (L398-402: "A sealed heir who made their own seed does this before the bag is sealed"); §9 sealed (L620-627); mr1 L9586-9590.
- **Problem:**
  - The holder closing sitting takes "their kit's card copy, their kit's mk1 plates and their seed". For a sealed heir, those are the bag's contents.
  - Running it before sealing means the heir reads, and could keep, the card and every xpub. That is the privacy D11 makes the default. The heir may also have kept the strings in their sitting's saved public results (§4.6.2, R5-M3).
  - mr1's own instruction for such an heir is `mr verify --seeds THEIR_OWN_SEED --seat-lines THEIR_KIT_SEAT_LINES` "at their kit, without opening the bag", and the creator seals the bag only after the creator's own run.
- **Fix:** For a sealed or executor-mode heir, the holder closing sitting takes only the heir's seed and their kit sheet's seat-key lines, which are outside the bag and were verified by the creator's closing sitting before sealing (L394-396). It runs mr's `--seat-lines` check and reads the `sc:` line aloud. The heir never handles the bag's contents, and the creator seals the bag. Same treatment for an executor-mode heir.

#### R5-I2. The policy-check paper has no path when it is lost or after a legitimate edit between sittings, so the closing sitting refuses for good

- **Where:** §4.6.2 Policy words (L276-280); §4.6.5 Policy (L384-385); §8.2 draft edits (L596-602).
- **Problem:**
  - The closing sitting "refuses on a mismatch". A draft edit allowed by §8.2 after the seed sitting (an heir height, a slot row, a card mode) changes the template's settings, so the recomputed check differs from the paper. §8.2 says only the named seeds need a new sitting, so nothing produces a new paper. The creator is stuck.
  - Lost paper is the same dead end. The only escape is an unstated re-run of the seed sitting, which means typing every seed again.
- **Fix:**
  - Any sitting can issue a new policy check. A **policy sitting** (seed-free: the plan only) shows the new plan in words, together with the diff in words from the old one when the old paper is at hand, and prints a new check after the user confirms.
  - §8.2 lists "new policy check" among the results an edit invalidates.
  - The closing sitting's refusal names this route.
  - On a lost paper, the same route applies, with plan-in-words confirmation (as R4-I3 proposed).

#### R5-I3. D14's "take the words to the SeedHammer" creates a paper copy of every cold seed, heirs' included, which no rule tracks or destroys

- **Where:** §4.6.3 items 1-3 (L295-326); D14; §8.2 abandon list (L609-617); §10.1 "A secret leaves a sitting only by …" (L262-266).
- **Problem:**
  - A Coldcard or Jade generate flow shows the words once, for the user to write down; Jade has no later view. Dice also produce words on paper.
  - In D14's flow these words must reach the SeedHammer, and in practice that means a paper transcript. Heir seeds get one too, and so does every remade seed after a letter clash, including the discarded one.
  - Nothing names these papers, says when to destroy them, or lists them under abandon. D13's invariant ("between sittings seeds live only on signers or their plate") is silently broken. A drawer of 24-word papers is the classic way seeds get exposed.
- **Fix:**
  - The guide prefers device-to-SeedHammer side by side: type each word into the SeedHammer while the device shows it. For Jade, do it during the generate flow's backup screen.
  - Where paper is used, item 3 asks "Did you write these words on paper?". After that seed's plate is verified (item 5), the sitting shows "Destroy the paper for seed <L> now", with a tick.
  - A remade seed's paper gets "destroy now: that seed is discarded".
  - Abandon and resume list any outstanding transcripts.

#### R5-I4. The Coldcard entropy gate runs at step 4, after the plates are engraved, and checks the current firmware, not the firmware that made the seed

- **Where:** §4.6.3 item 1 Coldcard advisory (L299-306: "step 4 reads each Coldcard's firmware version over USB and refuses a Coldcard below the floor"); step 4 (L570).
- **Problem:**
  - A seed made in step 3 on an old Coldcard is engraved in step 3 and is refused only at step 4. The plates are already cut, and the spec gives no destroy instruction for them.
  - A user who updates the firmware between generating and step 4 passes the check, although the seed came from the weak release.
  - The spec leaves open where "The guide asks, for every seed" happens. If it happens online, it is after the fact; if it happens in the sitting, the sitting cannot know which device made the seed.
- **Fix:**
  - Move the gate **before generation**. Step 2 (or the step-1 "what you will need" card) connects each Coldcard that will make seeds, reads its version and refuses below the floor ("update first, then make the seeds").
  - The SeedHammer check (item 3) asks per seed "made on which device, and at which firmware?" and refuses a pre-floor Coldcard seed before engraving.
  - Step 4's read stays as a backstop, and its refusal names the plates to destroy.
  - Holder plans carry the same question.

#### R5-I5. Loading and exporting seeds needs more device slots than the user has, and the spec never says how

- **Where:** §4.6.3 item 2 (L312-319: "Every cold seed … is on a signer at least once … An heir's seed … is wiped from the device after … step 4's export"); step 2 device count; step 4 (L570).
- **Problem:**
  - A Coldcard or Jade holds one master seed. A one-person `3of5-2heirs` creator with three devices must:
    - make five seeds;
    - keep three on devices;
    - load the two heir seeds (and any plate-only signing seed) onto a device that already holds a signing seed, in order to export them over USB (Refugium-path keys come over USB only, §4.3).
  - That means wiping and reloading a signing seed (typing it again), or a feature the spec never names. Generation has the same problem: the heir seeds are made "by the device's ordinary generate flow", which replaces the master seed.
  - Step 2's "number of devices" does not count these temporary loads. The user finds out mid-step-4, and the guided path is the riskiest one: wiping a signing seed.
- **Fix:**
  - Name the mechanism per device:
    - Coldcard: Temporary Seed (generate or import words as a temporary seed, export, then clear it), which leaves the master untouched.
    - Jade: its temporary-signer mode, if confirmed against the firmware; otherwise a dedicated spare device.
  - `create_plan` returns a load schedule, which step 2 shows ("seed E: generate as a temporary seed on Coldcard 1 …").
  - The "wipe" in item 2 and step 4 becomes "clear the temporary seed" where applicable.
  - Never guide the user to wipe a master signing seed in order to load another.

#### R5-I6. No sitting turns an ms1 plate back into words, yet plate-only signing, heir loads for a later setup, signer replacement and heir recovery all need words on a signer

- **Where:** §4.6.3 item 2 "plate-only (loaded only to sign)"; "Never Import Codex32 … load a seed by typing its words" (L349-353); §12 L728-733; §4.6.6; §13.
- **Problem:**
  - A Refugium ms1 plate carries a codex32 string (`entr`), not words. The spec forbids Coldcard's Import Codex32 (correctly) and says "type its words".
  - No screen anywhere produces those words from a plate. A plate-only signing seed therefore cannot be loaded to sign. A replacement signer after a device failure cannot be loaded either. An heir decades later has only the plate and the instruction "type the words".
  - §12 still says "Keys for signing seeds come from their signers", which is wrong for plate-only seeds (R4-I6 residual).
- **Fix:**
  - Add §4.6.6 **Load a seed from its plate**: a sitting on the SeedHammer (fork feature, §14 item 8) or the fallback.
    - The user types the ms1 string; the sitting checks letter and fingerprint against the plan or card.
    - It shows the words one screen at a time, for typing straight into the signer (or into Coldcard as a Temporary Seed, R5-I5). Nothing is written down.
    - It ends with "clear the seed from the signer after signing" for a plate-only seed.
  - Kit notes and the Recovery manual name this route (and `ms-cli` as its out-of-app equivalent).
  - §12 routes plate-only seeds to it.

#### R5-I7. The seed sitting shows each seed's fingerprint before its passphrase is applied, so every passphrase seed then fails step 4 with "do not continue"

- **Where:** §4.6.3 item 3 (L320-326: "shows each seed's letter and fingerprint") before item 4 Passphrase (L327-330); item 7 result (L338-339); step 4 failure row "the seed or passphrase on this device is not seed <L>; do not continue".
- **Problem:** The master fingerprint depends on the passphrase. Following the order as written, the user types the no-passphrase fingerprint into the online app. The signer exports with the passphrase active, so step 4 refuses with its gravest text, and the spec gives no way out.
- **Fix:**
  - Item 3 shows letter and fingerprint per seed for the clash check, with the label "without passphrase".
  - After item 4, item 7's result per seed is the fingerprint **with** its passphrase, labelled "fingerprint (with passphrase)".
  - Step 4's field label says which fingerprint to type, and the mismatch text first asks "Is the passphrase on the device the one entered in the sitting?".

#### R5-I8. Letter clashes with holder-made seeds have no defined order or owner, and a holder's existing seed cannot be remade

- **Where:** §4.6.3 item 3 ("no letter is one the user's other seeds already use (the plan lists them)"); step 2 "made … by its holder (their own device and their own sitting)"; §4.6.1 Letters; mr1 L6285-6290 (the letter is the top 4 bits of the entropy: 16 letters).
- **Problem:**
  - With 16 letters and random word 1, two seeds of a seven-seed set collide about 78% of the time (1 − 15·14·13·12·11·10/16⁶). For five seeds the figure is 50%.
  - The creator's sitting can check only the creator's own seeds and the letters already listed. A holder who makes a seed later, in their own sitting, does not know the creator's letters, or makes their seed first.
  - The clash then surfaces at import in step 4, after one side's plates are engraved. It needs a back-and-forth between two people that the spec does not describe.
  - A co-signer bringing an **existing** seed cannot change its letter at all.
- **Fix:**
  - Order the work: holders' seeds first (or their letters typed into the plan as they arrive). The creator's sitting plan then lists every holder letter, and the creator remakes on a clash, since the creator's seeds are not yet engraved.
  - The holder plan lists every letter already taken, and the holder's sitting runs the same check before engraving.
  - A holder's existing seed always wins, and the clash text names the creator's seed to remake.
  - Step 2 shows "letters free: N of 16", and warns when the set will exhaust them (R5-M1).

#### R5-I9. "This computer compromised" still departs from mr1 §7a in scope, order and signing place, and is reachable only on the compromised computer

- **Where:** §7 (L503-515); mr1 §7a L13512-13640.
- **Problem:**
  - **Scope.** Step (0) marks COMPROMISED "every setup where the child fills a seat, **or is the cheap wallet**". mr1: "A card whose child entry names X but where X fills no seat (a cheap-wallet-only card) keeps its members … only steps (2) and (3) apply to it." Under the shared child, every setup with the spending-wallet toggle is cheap-wallet-linked. The flow therefore:
    - forbids receiving on every setup;
    - writes COMPROMISED labels (which tell later users and heirs to pass `--compromised`) on kits that are not compromised;
    - removes every (a) destination, forcing an untracked waypoint (c).

    This contradicts the format, and the format wins.
  - **Order.** mr1 step (1) sweeps every UTXO whose hot path is open, by any path open now and preferring a cold path, before (2) the cheap wallet. The spec sweeps the small hot wallet at (2) and leaves the big race to (3), under "move every cold coin by mr's move procedure". The move procedure is a Recovery manual page of commands (§7 "Move coins"), not a race tool.
  - **Signing place.** mr1 signs the hot-path sweep with X "re-derived … on a clean signer, never from the lost device's backup". The spec runs the whole action inside the app on the computer it has just declared compromised. There, malware can rewrite the hot-wallet and hot-path sweep transactions, which have no signer screen. It can also mark nothing at all.
  - **Reachability.** "Lost or stolen" (mr1's title) means the app is gone. Nothing outside this computer starts the flow (see R5-I10).
- **Fix:**
  - (0) Mark only the setups where the child fills a seat. Cheap-wallet-only setups get mr's steps (2) and (3) only, keep receiving, and are offered as destination (a).
  - Order the flow as mr1 does: destination (c) prepared first; then (1), the hot-path and cold-path sweeps of open UTXOs; then (2), the cheap wallet.
  - Every signature by X, and the cheap-wallet sweep, happen on a **clean** computer or signer: a fresh install, "Open from plates", and the child re-derived on the parent's signer. The screen says so up front: "Do not sign from this computer".
  - Add an entry point on the start screen and in "Open from plates": "My old computer was lost, stolen or compromised".
  - Include mr1's "tell every payer not to reuse one it already has".

#### R5-I10. "Open a setup from its plates" ends with "Restore your spending wallet", which after a lost or stolen computer restores the thief's child

- **Where:** §12 L738-741; §4.6.6 L409-411; §10.3 L288-290 (passphrase text promises the spending wallet back).
- **Problem:**
  - §12 names this as "how a user returns after losing the computer". In exactly that case mr1 §7a treats every child that was on the device as the thief's, even under an encrypted profile file.
  - The guided ending re-installs that child as the hot wallet and its hot seat. That restarts receiving into a compromised wallet and setup, and skips step (0).
- **Fix:**
  - "Open from plates" first asks "Why are you reopening? (new computer by choice / old computer lost, stolen, broken beyond doubt, or possibly compromised)".
  - Any answer but "by choice, and the old computer is wiped or in my hands" leads to R5-I9's flow, not to the restore.
  - §10.3's passphrase text adds "unless the computer was lost: then follow 'Computer lost or compromised'".

### Minor

- **R5-M1. Letter exhaustion and remake guidance.**
  - Problem: there are only 16 letters (mr1 L118), and each later seed of a growing bundle needs on average 16/free attempts. Item 3's example remakes "seed 5" without saying which seed of a clash should go. A reused seed from another setup, which is the same seed, must not count as a clash.
  - Fix: step 2 shows free letters and the expected remakes. The clash text prefers remaking the most recently made seed that has no plate and no holder. Seeds listed in the plan are matched by fingerprint, so a listed seed is "same seed", not "clash".
- **R5-M2. Step 4 wipes heir and plate-only seeds before the mint and before the closing sitting** (L570, item 2).
  - Problem: a mint refusal (a round collision, L568) or a closing-sitting failure then means loading those seeds from their plates again, which is extra secret handling.
  - Fix: clear them after the closing sitting passes. D13 already allows a seed on a signer between sittings.
- **R5-M3. Public results saved on the SeedHammer are the whole set's xpubs.**
  - Problem: §4.6.2 saves the plan (every xpub) and typed public plate strings as they are made. On a SeedHammer that is often lent, or later used by an heir, this reveals every coin, defeating sealed mode.
  - Fix: the saved results go to the drive, or to SeedHammer storage that the sitting erases at its end ("erase this setup's data from the engraver"). Abandon lists them.
- **R5-M4. Send's clipboard re-read is theatre** (L500-502).
  - Problem: a clipboard swapper swaps at copy time, so a re-read at confirm time matches the swapped text. On a compromised host, the screen itself lies.
  - Fix: keep the full grouped display, drop the claim, and state the limit: "this computer cannot protect an outgoing payment from itself; keep only small amounts here". Also specify change to a fresh internal BIP 86 index and a fee-rate floor for the race case.
- **R5-M5. The sitting's "first address" needs the exact member and index.**
  - Problem: `current` needs a tip and the index store moves, so the closing sitting cannot compute either. If step 9 runs later and picks another member or index, the tick fails.
  - Fix: step 4 fixes the step-9 member and index in the plan. Step 9 hands out exactly that. A different choice needs the address-check sitting.
- **R5-M6. The holder's `sc:` read-aloud has no counterpart once the creator's sitting is closed** (L398-402).
  - Problem: the creator's screen is gone when the holder calls later.
  - Fix: the comparison is against the creator's kit sheet line, which the closing sitting already verified against the steel before sealing.
- **R5-M7. Misleading lines in §12 and §4.6.6.**
  - Problem: §12 L733 says that until item 7 "the parent's plate goes to a sitting too", but `create` runs online in step 4, so no sitting helps; Create with a spending wallet simply waits for item 7. §4.6.6's "after the closing-style check" in the online field is undefined.
  - Fix: say "blocked until item 7". The online field's check is letter and fingerprint against the card's child entry.
- **R5-M8. The default sitting route has no accessibility path.**
  - Problem: the screen reader exists only on the Refugium Sitting image (L258-259, L273), while D14 makes the SeedHammer the default.
  - Fix: §5.5 and §4.6.2 say a user who needs a screen reader takes the fallback for every sitting. The step-1 card asks.
- **R5-M9. `kc:` is retired.** mr1 r37 M-1 replaced `kc:` with `sc:`, and signers show neither (L1128-1134).
  - Fix: remove `kc:` from L389, L574 and L778. Use `sc:` only between participants and plates.
- **R5-M10. "What you will need" residuals.**
  - Problem: the card names only the route and a wired keyboard. An Apple-Silicon-only creator gets "cannot boot it" with no route named for features the fork lacks.
  - Fix: add plates per sitting, typing volume and time per sitting, and for Apple Silicon "a second x86 computer, or wait for the SeedHammer feature".
- **R5-M11. A live setup that was never funded cannot be retired.**
  - Problem: §8.2 refuses abandon on a live setup, so a setup registered by mistake, with nothing received, sits on the dashboard for ever.
  - Fix: allow "Retire (keep every plate)", which hides it from Receive and keeps the watch, under mr's keep-the-card rule.
- **R5-M12. "With dice" is underspecified** (item 1).
  - Problem: a hand-rolled seed needs its checksum word computed somewhere offline.
  - Fix: name the route (Coldcard's dice entry, or the SeedHammer or fallback computing the last word), never the online app.

### Nit

- **R5-N1.** L245 says "8-digit fingerprint"; a fingerprint is 8 hex characters. A user will hunt for digits. Say "8-character (0-9, a-f)".
- **R5-N2.** The 6-word policy check is easy to mistake, decades later, for a seed fragment, and it trips any 6-BIP-39-word filter if it is ever typed. Use a word list disjoint from BIP-39, or label the paper "Policy check, not a seed".
- **R5-N3.** In §2's table D14 sits between D11 and D12. Order the rows by number.
