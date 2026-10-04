R3-A: 0 Critical / 7 Important / 8 Minor / 4 Nit

# R3 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 4 (eca7151)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 550 lines. "UI Lnn" = a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` at 7433a91 ("mr1 Lnn"); build `/home/claude/mr-build` at 2a5ff12.
- **External sources read for this round** (shallow clones, 2026-10-04):
  - Blockstream Jade master 9432657;
  - Coldcard firmware master 3e32e32 (tag 2026-09-30 v5.6.3), plus `edge/shared/usb.py`;
  - `mr-build/scripts/signet-rehearsal/cc_named_sign.py`, which cites `usb.py:581-590` at the v6.6.1X tag for the named `stxn`.
- Where a claim is inferred rather than read in source, it says so.

---

## Part 1. R2-A disposition

| R2 id | Verdict | Notes |
|---|---|---|
| A2-I1 heir modes | HELD | §9 L414-422 matches the spec thread's definition. Executor: the heir's kit holds their ms1 plus a note; the helper kit holds the card plus one mk1 plate per seat. Sealed: the bag holds the card, the kit's mk1 plates and the re-mint sheet. The contents are deferred to `build_kits` and mr1 §5c (still unpushed, which is allowed). The new passphrase sentence (L418-419) is correct: a seat check is SHA-256("mr1/sc" ‖ chain code ‖ key) (mr1 L1128-1131), so it does give an offline passphrase test. |
| A2-I2 md-signer-compat | HELD | Dropped. Step 4's pre-flight uses `create_plan`'s per-member warnings plus a real registration. |
| A2-I3 card engraving route | HELD | §4.4 L177-180 takes option (a): the step is blocked, and the port is a prerequisite (§14 item 5). |
| A2-M1 line count | HELD | Checked again: `create.rs` + `create/*` = 6,518 lines; `mr-cli/src` = 16,261; `verify.rs` = 405. |
| A2-M2 24-word rule | HELD | Step 3 L372. |
| A2-M3 one-seed extras | HELD | Step 5 L374. |
| A2-M4 pre-flight vs step 7 | HELD | Step 7 L376 adopts the step-4 registration. |
| A2-M5 names | HELD | Jade's `MAX_DESCRIPTOR_NAME_SIZE 16` (`main/descriptor.h:11`, terminator included) confirms ≤ 15. |
| A2-M6 channels | HELD | |
| A2-M7 hot-child plate | HELD | Step 3 L372 and §10.1 L433. |
| A2-M8 resume | HELD in form | The new resume text makes a claim that is not always true: see R3-M5. |
| A2-M9 control-edge | HELD | #5F80AE is 3.63:1 on `panel-raised` and 3.55:1 on the glow. The figure on `panel` is 4.47, not 4.5: see R3-N1. |
| A2-M10 app logic | HELD | §4.1 L103-106. |
| A2-M11 Jade policy form | HELD | |
| A2-M12 sealed verify | HELD in form | It is undermined by R3-I1: the "verify run per kit" now has no seeds. |
| A2-N1 to N4 | HELD | 511 characters, X/QX, the quorum / non-quorum terms (§7 L318-320), and D-1 pointing to step 8. |
| R1 leftovers (A-I10 network modes, A-I11 tip, B-I2 signer-made seed route) | HELD | §4.3 L145-151, §4.2 L138-139, step 3 L372. |

**R2-A disposition:** 16 held, 0 not held, 0 regressed. Two fixes (A2-M8, A2-M12) are weakened by the new D13 material, reported below.

---

## Part 2. Key claims (a) to (e)

**(a) One account xpub per seat covers every epoch and slot: TRUE.**
- mr1 §2 L3782-3784: "Members differ only in the unhardened branch (`/<M;N>/*`), so every member uses the same account xpubs."
- The path is `m/Pr'/coin'/(32·r + i)'` (mr1 L4350-4366). A new xpub is needed only for a new **round**: a sibling-card collision, or a move to a new set (mr1 L4359-4366).
- Two caveats, both seedless when the seed is on its signer:
  - A move, or a second setup that reuses a seed at the same seat and round, needs a fresh export at the new round.
  - The online app needs a signer export over USB for that, not a seed.
- So "the online app needs no seed for future epochs" holds.

**(b) `create` with only `--keys` plus letters, no `--seeds`: SUPPORTED today, with checks lost.**
- The synopsis (mr1 L10165-10184) makes `--seeds` optional and `--keys` mandatory always (L10199-10203: "a seed never supplies a cold seat's key").
- Letters come from `--seat-map` or `--word1` (L6290-6300).
- The build prints "seat map unverified" (`mr-codec/src/seating.rs:3791`) and "BIP-85 children cannot be detected" (`hot.rs:573`).
- What is lost, or degraded to a print (see R3-I3):
  - (1) letters checked against seeds: per seat, "letter <L> typed, not checked against a seed … must run `mr verify` …" (L6371-6382);
  - (2) BIP-85 child on a cold seat: the refusal becomes a print (L7553-7561);
  - (3) the 12-word refusal: "without `--seeds` the refusal cannot fire" (L6196-6198);
  - (4) a seed that derives no seat's key, or a seed with a seat's fingerprint but another key (L10193-10200, L6319-6338);
  - (5) **on a `--no-fingerprints` card, `create` refuses every unconfirmed seat** unless `--accept-typed-letter @j` or `--word1` is given (L6383-6389);
  - (6) **`--hot-child` cannot run at all.** The parent "must be given in `--seeds` (the only way to derive the child)" (L7910-7912, L10657-10660). Also lost: parent confirmation of sibling cards' child entries (`create/hotrun.rs:385`, `:448`), the no-seat parent's passphrase typed twice (`hotrun.rs:353`), and the "parent is not a detected child" test (L8406-8409);
  - (7) the non-English consent is per seed.
- The same-seed guardrail survives: it is decided by fingerprint first (L7531-7536), and records carry fingerprints.

**(c) The hot child and its letter need the parent seed: TRUE.**
- BIP-85 derives along the hardened path `m/83696968'/39'/0'/{12,24}'/i'` from the parent's private key, so no xpub can produce it.
- The letter is the top 4 bits of the child's entropy (word 1), so it needs the child's words.
- Exception: a signer with a BIP-85 menu can show the child's words, which can then be typed (see (e)). The online app can recheck the child's letter from the typed hot seed. It cannot confirm that the words are child i of that parent.

**(d) Does the chain (ms1 plate → seed → key record → signer export → card) cover mr verify with seeds? Not as written.**
- The chain does cover:
  - plate = seed: the read-back in the sitting;
  - seed + passphrase → key: `seat_records`;
  - signer = sitting: step 4 compares xpub and fingerprint;
  - the card's keys = the records: `verify_set --keys`.
- What `mr verify --seeds --keys` also checks, and the draft does not name:
  - the card's **seat map letter** for each seat against the seed's letter (mr1 L11510-11520, "card letter <M> for seat <i>, seed <n> has letter <I> …"). Keys-only verify never reads letters, and mr says "a letter check alone passes on a swapped seat map" (L6395-6397). The chain needs an explicit "record letter = card seat-map letter, record fingerprint = card Fingerprints TLV, per seat" comparison.
  - the hot seat filled from the parent's child (L11475-11478). Covered only by trusting the sitting's public record.
  - mr's three **closing-checklist runs need seeds and the engraved card together** (mr1 L9316-9343, L11005-11010):
    - "unrecoverable until … `mr verify … --set-id <id> --seeds SEEDS_YOU_HOLD --keys …` passes" ("comparing the seeds with the keys is the only check that the seat map and the passphrases are right");
    - the per-kit run;
    - the per-seed extra-plate rehearsal `--seeds EVERY_SEED_BUT_L --keys EVERY_EXTRA_PLATE` (L6704-6713).
  - In draft 4 the card is minted (step 4) and engraved (step 6) **after** the only sitting (step 3). So none of these can run as mr prints them. See R3-I1.

**(e) Coldcard and Jade: showing seed words and deriving BIP-85 children.**
- Coldcard:
  - **View Secret** under Danger Zone > Seed Functions (`shared/flow.py:331-332`).
  - **Derive Seed B85** ("Derive Seeds (BIP-85)" on the Q) under Advanced/Tools (`flow.py:428`), at `m/83696968h/…`, offering 12, 18 and 24 words (`drv_entro.py:51,59`).
- Jade:
  - **no screen shows the stored recovery phrase.** The Wallet menu is Export Xpub, Registered Wallets and BIP85; the Device menu is Settings, Factory Reset and Info (`main/ui/dashboard.c:332-378`).
  - It **does** derive BIP-85 children on the device: Options > Wallet > BIP85 offers 12 or 24 words and an index, then shows the words (`main/process/mnemonic.c:1735-1811`).
- Both derive from the active wallet, so a BIP-39 passphrase in force applies. That matches mr1 L10690 ("derives the child with the parent's passphrase"). This last point is inferred from the menu flow, not traced through the derivation code.

---

## Part 3. New findings

### Critical

None.

### Important

#### R3-I1: mr's seed-and-card checks cannot run anywhere in draft 4's flow, and §8.1 gates on them
- **Where:**
  - step 6 L375 ("verify_set … (keys only: the chain is …), the extra-plate rehearsal per seed, and a verify run per kit");
  - §8.1 L382-384 ("every extra-plate rehearsal and computed kit verify passes, and every closing-checklist item before registration is ticked");
  - §4.6 L191-195.
- **What is true:**
  - mr's closing checklist (mr1 L11005-11010, L9316-9343) contains three runs that each need **seeds plus the engraved card**:
    - the set-level `--seeds SEEDS_YOU_HOLD --keys …`;
    - per kit, `--seeds THEIR_OWN_SEED --keys …`;
    - per seed L, `--seeds EVERY_SEED_BUT_L --keys EVERY_EXTRA_PLATE`.
  - The creator's kit holds no mk1 plate (mr1 L6672-6674), so a keys-only "kit verify" of it checks only the card.
  - In draft 4:
    - the only sitting (step 3) comes before the card exists (step 4 mints it);
    - the extra mk1 plates are engraved in step 6;
    - the online app holds no cold seed.
  - So the checks step 6 promises cannot be computed, and the checklist items §8.1 requires cannot be ticked.
  - The "chain" substitute also omits the seat-map letter check: Part 2 (d).
- **Fix:** Pick one and state it.
  - (A, recommended) Add a **closing sitting** after step 6. The online app exports the card strings, every mk1 plate string and the records (all public). The sitting reads each seed from its **engraved ms1 plate**, plus the passphrase, and runs `verify_set` with seeds:
    - the set-level run;
    - each kit's run;
    - each per-seed extra-plate rehearsal, exactly as mr prints them.
    
    It exports a pass/fail record. This also proves plate → card directly, which is the strongest form. (`mr verify` takes no passphrase in the build yet, mr1 L9336-9343; the library form must, or follow mr's device-record fallback.)
  - (B) Define seed-free equivalents. They are: per seat, record letter = card seat-map letter; record fingerprint = card TLV; record xpub = signer export = the card's seat; each extra plate seats to its seat. Then raise them in §14 item 7 as a substitute that the mr1 thread must accept, since mr1's texts name `--seeds`.
  - Either way, step 6 and §8.1 must say which closing-checklist items are satisfied how.

#### R3-I2: "Key records (mk1 strings)" cannot exist before the card is minted
- **Where:**
  - §4.6 L211-212 ("key records (mk1 strings) a holder or a sitting produced");
  - step 4 L373 ("the holder's sitting record or key record (an mk1 string)").
- **What is true:**
  - An mk1 plate carries the stub that `mk encode --from-md1` mints from the (0, 0) md1 card (mr1 §2 L3786-3812: "the plates can be minted after the card"). A stub mismatch is a `create` refusal (L3822-3826).
  - Before minting, a key is a `[fingerprint/path]xpub` **record** (mr1 L3853-3860: records "carry no stub", accepted by `create`, `upgrade` and `verify`).
  - After minting, `member` and `address` let a record only *confirm* a seed, never fill a seat (mr1 L7084-7086). So for Receive and registration, the online app needs the set's mk1 strings, or library calls that take xpubs directly.
- **Fix:**
  - Say "key records (`[fp/path]xpub`, the form `mk encode` takes)" in both places.
  - Add: "after minting, the library mints the set's mk1 strings (`--from-md1`), which step 6 engraves and the app keeps as the set's public keys".

#### R3-I3: "`create` from public records" omits the checks a seed-free mint loses, and where each moves
- **Where:** §4.1 L99-101 (`seat_records`, `hot_child`, `create` from public records); §14 item 7, L545-548.
- **What is true:** See Part 2 (b). A seed-free `create` today:
  - prints "seat map unverified" and per-seat "not checked against a seed" lines naming a `mr verify --seeds` run;
  - prints instead of refusing a BIP-85 child on a cold seat (that test needs every seat's xpub, co-signers' included, beside each creator seed's 32 children);
  - cannot fire the 12-word refusal;
  - **refuses every seat on a `--no-fingerprints` card** unless `--accept-typed-letter` or `--word1` (which reveals 11 bits of word 1);
  - cannot run `--hot-child` at all. The child's history checks also need the parent:
    - the sibling card's child entry is this seed's child;
    - `--first-hot-child` disproved by a sibling's entry;
    - the no-seat parent's passphrase typed twice;
    - the parent is not itself a detected child.
- **Fix:**
  - In §4.1, list these checks under `seat_records` and `hot_child` (sitting).
  - Give the sitting plan what they need: every seat's xpub or record (co-signers' and holders' included), the sibling and bundle cards, and the history inputs.
  - State that the online mint requires the Fingerprints TLV, or shows mr's `--accept-typed-letter` text ("on this card a wrong letter cannot be corrected at recovery").
  - Map each "not checked against a seed" print to the R3-I1 closing check.
  - In §14 item 7, say the mr1 change is needed only for the hot child. The rest already works seed-free, as prints.

#### R3-I4: `plates_to_destroy`'s dependency text is wrong for mk1 plates
- **Where:** §8.2 L394-396 ("mk1 plates on seed, passphrase and seat path").
- **What is true:**
  - Every mk1 plate carries the card's (0, 0) stub. On a keyless card that is md's template id, computed from the (0, 0) template, which holds the epoch-0 `after()` and `older()` literals and slot 0's row. On a keyed card it is the `WalletPolicyId` (mr1 L3786-3800, L3801-3812).
  - So a change of preset, template, Δ-independent epoch-0 locks or slot-0 row invalidates **every** mk1 plate, extra plates included.
  - The fingerprint shown on a plate also depends on the Fingerprints TLV choice (L5172-5178).
- **Fix:** "mk1 plates on their seat's key (seed, passphrase, seat, round) and on the card's (0, 0) stub (the template at epoch 0, or the policy id on a keyed card)". Or drop the parenthetical and defer to the library.

#### R3-I5: D-4's plate re-check would need ms1 strings in the online app
- **Where:** §7 D-4, L343-346 ("A re-check reuses step 6's read-back"), against D13 L62 and §4.6 L207-210.
- **What is true:**
  - Step 6 no longer handles ms1 plates (L375).
  - The online app refuses any input that parses as an ms1 string.
  - So a re-check of the user's own ms1 plates cannot reuse step 6. A builder following D-4 would either break D13 or find the paste filter blocking the re-check.
- **Fix:**
  - "mk1 plates and the card are re-checked here; ms1 plates are re-checked in an offline sitting, which returns 'verified <date>' in its sitting record."
  - The re-check interval applies to both.

#### R3-I6: `lettered_seed` as a format-library function contradicts mr1's "`mr` never generates a seed"
- **Where:**
  - §4.1 L98 (`lettered_seed`, a "Format library function");
  - step 3 L372 ("at least 128 random bits from the OS CSPRNG").
- **What is true:**
  - mr1 L10746-10748: "`mr` never generates a seed: entropy comes from the device or from dice, as in §5c". Also the refusal texts at L10212 and L10217.
  - §5c's lettered-seed method (L6178-6230) is "dice or the device supply the rest".
  - Putting CSPRNG seed generation in `mr-codec` makes the format library do what the format spec says it never does. A "made here" seed is a GUI decision outside mr1.
- **Fix:**
  - Move `lettered_seed` to the app's GUI-free crates (sitting only).
  - Mark "made here" as an app decision beyond mr1 (*pending* the spec thread if Brian wants mr1 to bless it).
  - Have the library supply only the check: the letter, word 1 in its block, the chosen-bits cap advice.

#### R3-I7: The pending "Jade in QR mode only" option cannot export keys at the Refugium path, and a SeedQR Jade holds no seed between sittings
- **Where:** §4.3 L153-155 (PIN server options), against §4.3 L165-166, step 4 L373 and §4.6 L225-229.
- **What is true:**
  - mr1 L4377-4382: "Coldcard (edge) and Jade in QR mode have no air-gapped menu export at a custom path … (Jade's QR export takes only a script type and an account), so their keys at Pr come over USB or the API only".
  - A QR-only Jade can therefore never pass step 4's "export each cold seat's xpub at its Refugium path over USB".
  - Jade's QR connect menu offers "Scan SeedQR" (`dashboard.c:186-187`). A Jade used that way is stateless, so "between sittings, seeds live only on their signers" fails for it. This is inferred from the menu, not traced in the storage code.
- **Fix:** Add both consequences to the decision card. If QR-only is chosen, the Jade seat's key comes from the sitting's record only, with no device cross-check. Its seed then lives nowhere between sittings, so it must be engraved and verified in the same sitting that makes it.

### Minor

- **R3-M1: Letters cannot be checked against a signer export.**
  - Where: §4.6 L213-214 ("checks them against what each signer exports") and step 4 L373 ("check it, its fingerprint and its letter").
  - What is true: a signer exports an xpub and a master fingerprint. The letter is the top 4 bits of the seed's entropy, which no signer reports.
  - Fix: "check the xpub and fingerprint; the letter is the sitting's, bound to that key by the record". Plus R3-I1's card seat-map comparison.
- **R3-M2: The sitting plan is incomplete for the hot child, and rounds can change after the sitting.**
  - Where: §4.6 L230-232.
  - What is true: the hot-child search counts as taken the cold seats' letters **and every lettered bundle entry's letter**. Its floor comes from `--sibling` and `--bundle-card` child entries, `--retire-child` and `--compromised` (mr1 L7914-7955, L10660-10684). `--hot @j` needs the hot seat's index and round. Also, `create`'s sibling check can demand a round bump (mr1 L4359-4362) after the sitting has computed records at round 0.
  - Fix: the plan carries the bundle entries, the sibling and bundle cards, the retire and compromised lists, and `--hot` with its seat. Run the sibling check online before exporting the plan, so the rounds are final. Otherwise a round bump re-exports keys from the signers.
- **R3-M3: The interface test as worded refuses most ordinary computers.**
  - Where: §4.6 L217-219 and §10.1 L447-448.
  - What is true (inferred, not tested here): macOS keeps non-loopback interfaces up by default (`awdl0`, `llw0`, `utun*`, `anpi*`), Windows has virtual adapters, and a Wi-Fi interface can be administratively up with no association.
  - Fix: define the test as an interface with carrier or association **or** a routable address, with Wi-Fi and Bluetooth radios off (rfkill where available). Give a per-OS guide.
- **R3-M4: Jade has no view-seed screen, so the written copy is the only copy of an unengraved Jade seed.**
  - Where: §4.6 L226-229 ("from their written copy or the signer's own view-seed screen, where it has one") and §10.1 L451-454.
  - What is true: Coldcard has View Secret (`flow.py:332`); Jade has none (Part 2 (e)). A sitting-made seed loaded only onto a Jade, whose plate was not yet verified, survives a crash only in a hand-written copy. §10.1's list of ways a secret leaves the sitting omits that copy. No funds are at risk yet, since nothing is minted.
  - Fix: name Coldcard and Jade explicitly. Either engrave and verify the ms1 plate before loading a Jade, or list the written copy as an exit with its own destroy step.
- **R3-M5: §8.2 resume overstates that the seeds are on their signers.**
  - Where: §8.2 L400-402 ("those seeds are on their signers (§4.6)").
  - What is true: that holds only for a seed loaded before the sitting ended. A seed made in the sitting and not yet loaded is gone. Its letter is still free, so a new seed is simply made.
  - Fix: "… for the seeds whose plates are not yet verified: a seed already loaded is read from its signer or its written copy; one not yet loaded is made again".
- **R3-M6: §14 item 5's prerequisites omit item 7.**
  - Where: §14 items 5 and 7.
  - What is true: until `create` takes the hot child's public record, a Create with a spending wallet cannot mint in the online app (Part 2 (b)(6)).
  - Fix: list item 7 under item 5, for setups with a spending wallet.
- **R3-M7: D13's "fresh hot seed" alternative is outside mr1's hot wallet.**
  - Where: §4.6 L205-206 and §14 item 2.
  - What is true: mr1 removed `--hot-seed` (r21). The hot seed "is always a BIP-85 child of a cold seed" (L7562-7565, L10741-10746). An independent hot wallet is named with `--bundle-account <letter>:86:0`, a seed that fills no seat. It needs its own ms1 plate and is given to `create` in `--seeds` (L3724-3729), which D13 forbids online.
  - Fix: the decision card says the alternative gets no hot entry. It is covered by the heir's scan only through a lettered bundle entry, whose seed must pass through a sitting like a cold seed.
- **R3-M8: §14 item 7's "child derived by a signer's own BIP-85 menu" is possible, but costs checks.**
  - Where: §14 item 7, L547-548.
  - What is true: verified in source: Coldcard "Derive Seed B85" (12, 18 or 24 words) and Jade "BIP85" (12 or 24 words, any index). Costs:
    - mr's search needs each candidate child's letter, so the user may read several indexes from the device;
    - Coldcard's 18-word option is outside mr's convention (mr1 L3732-3736);
    - parent confirmation of sibling cards cannot be done.
  - Fix: say so in item 7.

### Nit

- **R3-N1:** §5.1 L257. `control-edge` #5F80AE on `panel` #0B1628 is **4.47:1**, not 4.5:1. That is still above 3:1 for a non-text control, so write "4.4:1".
- **R3-N2:** §4.3 L146-147. Coldcard's Testnet Mode offers Bitcoin, Testnet4 and Regtest (`flow.py:365`). A regtest profile (Advanced) needs "Regtest". Name both.
- **R3-N3:** §4.6 L223 says the sitting "stores nothing", but L239-242 has it write the sitting record to a removable drive. Say "stores nothing but the sitting record, which the user saves".
- **R3-N4:** Step 8 L377 says "about 410 days" after each deposit. §5.4 says durations round down in the "after N days" family: 65,535 × 9 min = 409.6 days, so 409. mr's preset table also says "about 410" (mr1 L10253). Take the text from the library and drop the literal.

---

R2-A disposition: 16 held / 0 not held / 0 regressed (A2-M8 and A2-M12 weakened by D13, see R3-M5 and R3-I1).
New C/I/M/N = 0/7/8/4
