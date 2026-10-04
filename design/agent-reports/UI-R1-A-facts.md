# R1 review, lens A (facts and consistency): SPEC_ui_refugium_wallet.md

- **Spec under review:** `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` at 9fafadd (182 lines).
- **Checked against:**
  - mr1 spec `design/SPEC_refugium_mr1.md`, mnemonic-refugium master 7433a91;
  - the build, `/home/claude/mr-build` at 2a5ff12 (crates `mr-cli` and `mr-codec`, and `scripts/signet-rehearsal`);
  - project memory in `/tmp/claude/memory/team/silo/*.md`;
  - `ui-brainstorm/IDEAS.md` and `desktop-app/RECOMMENDATION.md`.
- **Line numbers:** "UI Lnn" is a line of the UI spec. "mr1 Lnn" is a line of the mr1 spec.
- **Sources for external facts:** facts about Coldcard, Jade, BIP-39, BIP-85 and BIP-86 come from the repos' recorded source reads and device runs: the mr1 spec's own citations, the M15 scripts and the M15 memory. No claim here rests only on plausibility.

---

## Critical

### A-C1 — The dashboard and epoch columns ignore per-UTXO `older()` heir paths
- **Severity:** Critical.
- **Where:** UI L89-91 (epoch column: "the date it opens to heirs"), L113-117 (D-2 banner and D-3 horizon), L131 (the 3-of-5 preset).
- **What the UI says:** Each epoch has one date at which it "opens to heirs". The banner (D-2) is driven by "chain height and each setup's lead time" with "`mr current` semantics". The status tags are Open to heirs, Move soon, Funded and Empty.
- **What is true:**
  - The `3of5-2heirs` preset that step I offers gives heir 1 `older(65535)`.
  - That lock is relative and per UTXO, and it does not move with the epoch. Heir 1 can spend each UTXO about 410 days (at 9 min/block) after it confirms, whatever epoch it sits in. The quorum must spend or refresh every UTXO before then.
  - `mr current` measures absolute locks only. Relative locks get just a separate warning ("path <keys> opens about N days after each deposit confirms: spend or refresh each UTXO before then").
  - So under this preset, a column marked "Funded" with a far-off heir date can already be spendable by heir 1. No epoch move fixes that; only a per-UTXO refresh does.
  - Any user template or slot row with an `older()` path has the same gap.
- **Evidence:**
  - mr1 L10251 (preset table row (c): "per UTXO: the quorum refreshes each within about 410 days");
  - mr1 ~L10380-10385 ("it does not move with the epoch, so each UTXO must be spent or refresh");
  - mr1 L11989-12030 (`current` "measures absolute locks only" and the relative-lock warning);
  - build `crates/mr-cli/src/create.rs` L1110-1119 (`preset_notes`: "heir 1's `older(65535)` does not move with the epoch: the quorum must spend or refresh each UTXO within about 410 days");
  - mr1 §7a "per-UTXO deadlines".
- **Fix:**
  - Add a per-UTXO deadline model next to the per-epoch one. For every `older()` path of every funded member, track each UTXO's confirmation height and its opening (height plus the wait).
  - Drive D-2 from the earliest of the epoch deadline and the per-UTXO openings, with a "refresh these UTXOs" action.
  - Mark an epoch column "Open to heirs" or "Move soon" when any of its UTXOs is near or past its own opening.
  - State in §7 that `mr current` alone is not enough for templates with `older()` paths.

---

## Important

### A-I1 — Crate names, and the "the library grows it first" boundary
- **Severity:** Important.
- **Where:** UI L48-51.
- **What the UI says:** `mr-gui` "links the library crates (`md-codec`, the `mr` library behind `mr-cli`)" and "never re-implements template walking, member derivation, guardrails or plate encoding".
- **What is true:**
  - The library crate is **`mr-codec`** (lib name `mr_codec`). The ms1 and mk1 plates come from **`ms-codec`** and **`mk-codec`**. `mr-codec` depends on both, and `mr` prints `mk encode` commands for the mk1 plates rather than writing the strings itself.
  - Much of `create` is not in the library. It lives in the **binary** crate, about 16k lines across `crates/mr-cli/src/create.rs` and `create/{hotrun,kitrun,policy,seedrun,sibling,uprun}.rs`. That code includes:
    - the template presets themselves (`TEMPLATE_PRESETS`, `preset_named`, `preset_menu`, `preset_notes`);
    - the role table;
    - the same-seed quorum guardrail (`same_seed_quorum`);
    - seat-map parsing;
    - the unnamed-seed refusals;
    - the cross-card hot/cold check (`crosscard_impossible`);
    - the hot-child run.
  - The mr1 spec §1 also says that address handout, relict tracking, sweep PSBTs, presigned moves and signer registration "belong to the later Refugium wallet app". None of them exists in any library.
- **Evidence:**
  - `crates/mr-codec/Cargo.toml` (name `mr-codec`; deps `mk-codec` and `ms-codec`);
  - `crates/mr-cli/src/create.rs` L296 (`pub const TEMPLATE_PRESETS`), L916 (`same_seed_quorum`), L1133 (`preset_named`), L2730;
  - `crates/mr-codec/src/kits.rs` L13-14 ("The `mk encode` commands and the CLI flags are M11–M13's");
  - mr1 L3432-3440.
- **Fix:**
  - Name the crates: `md-codec`, `mr-codec`, `mk-codec` and `ms-codec`.
  - State as a prerequisite that `create`'s orchestration (presets, role checks, seat-map and seed checks, hot-child run, closing checklist) moves from `mr-cli` into `mr-codec` before the GUI is built.
  - List the app-only pieces (PSBTs, registration, RPC, address-index tracking) as new GUI-free crates, not as "library" features that already exist.

### A-I2 — Mainnet minting is refused by the build until the purpose number is assigned
- **Severity:** Important.
- **Where:** UI L5-21 and L109-137. Mainnet is implied throughout (BTC balances, "Create is the first journey"). There is no network selector.
- **What is true:** The Refugium purpose `Pr` is provisional (499; mr1 §9 Q35, BIP number still needed). While it is provisional, `create` and `upgrade` refuse `--network main` with `Error::MainnetUntilPr`. Every first-journey Create that the UI describes is therefore signet/testnet/regtest only today.
- **Evidence:**
  - build `crates/mr-codec/src/network.rs` L56-72 (`check_mint_allowed`: `Network::Main if pr_is_provisional => Err(Error::MainnetUntilPr)`);
  - `crates/mr-codec/src/corpus.rs` L22 (`DERIVATION_PROVISIONAL_NOTICE`);
  - MEMORY.md ("BIP number still needed (Q35)").
- **Fix:** Add a network choice to the wizard and the footer. State that a mainnet Create is blocked until Q35 closes, and say what the app shows meanwhile. Make sure the dashboard never presents signet coins as BTC.

### A-I3 — Step I presets are incomplete: slot table, `wsh`/`-tr`, epoch-0 deadline, Δ and Jade
- **Severity:** Important.
- **Where:** UI L131.
- **What the UI says:** "Offer the three presets (owner + heir; 2-of-3 + heir; 3-of-5 + heir 1 `older(65535)` + heir 2 `after(1,260,000)`), each with its spending paths in words and the plates it needs".
- **What is true:**
  - The presets are named `owner-heir`, `2of3-heir` and `3of5-2heirs`. Each has a `-tr` twin (six in the build).
  - **Every** preset uses `after(1260000)`, not only the 3-of-5. This is the **epoch-0 value**, and it shifts by Δ every epoch. A preset also sets `delta_blocks` = 65,536 (≈ 409.6 days) unless Δ is given.
  - **A preset fixes no slot table.** `--slots <file>` or `--preset none|classic` must still be given; "there is no silent default". With `classic`, the `3of5-2heirs` preset also needs `--reorder-slot`. `classic` is refused on a lockless template.
  - Jade cannot sign any `-tr` preset's tap leaves.
  - `create` prints a privacy note: the preset deadlines mark a spend as a Refugium preset and reveal its epoch.
  - "The plates it needs" cannot be known at step I. The plates depend on the `--role` inputs, the extra-plate rule and the card's chunk count.
- **Evidence:**
  - mr1 L10227-10260 (preset prose and table);
  - mr1 L10396-10401 ("The preset writes nothing on the card beyond its template and its default `delta_blocks` …, and fixes no slot table … with `classic`, `3of5-2heirs` needs `--reorder-slot`");
  - mr1 L5968-6000 (§5b presets);
  - mr1 ~L10340 (Jade tap-leaf line);
  - build `create.rs` L296 (6 presets) and L1105 (`PRESET_PRIVACY`).
- **Fix:**
  - Step I or II must choose the slot table: Guided picks `none` or `classic`, Advanced edits rows. Step I also chooses `wsh` (the default) or `-tr`, with the Jade warning.
  - Show `after()` on all three presets as "the first epoch's deadline, then every Δ ≈ 409.6 days".
  - Show the privacy note.
  - Defer the plate count to step IV.

### A-I4 — Making a lettered seed: neither "generate here" nor "generate on the signer" works as written
- **Severity:** Important.
- **Where:** UI L133.
- **What the UI says:** "Per seat: generate here (optional dice), generate on the signer, or …".
- **What is true:**
  - A seat's letter is the block of word 1. **Dice cannot fix a word**: every dice feature surveyed hashes the rolls with SHA-256.
  - A seed generated normally on a Coldcard or Jade gets a **random** letter. Three random seeds share a letter about 18% of the time, and `create` then refuses ("make a new seed for one of them with a free letter").
  - Specter DIY and Krux can make a lettered seed on the device. On Coldcard, BitBox02, Jade (Advanced), SeedSigner, Passport and Krux, the user supplies word 1 (chosen) plus words 2-23 (random, not chosen), and the device completes word 24. Words 2-23 may come from a throwaway seed generated on the device, which is then wiped.
  - At most 11 chosen words or 128 chosen bits. `create` can only print this cap as advice.
  - Letters should be distinct across **every seed the heir will hold together**, not just this card's.
  - `mr` "never generates a seed", and `mr-codec` has no seed-generation API. "Generate here" is therefore new security-critical code, which §4 says must live in the library first.
- **Evidence:**
  - mr1 L6150-6157 (18% and the refusal);
  - mr1 L6178-6230 ("Making a lettered seed", firmware facts read from source);
  - mr1 L6327-6334 (letters distinct across seeds held together);
  - build `create.rs` L1018 and L1068 ("`mr` never generates a seed");
  - memory `refugium-seed-letters.md`.
- **Fix:**
  - Rewrite step III as: choose a free letter; choose word 1 from that block; then either (a) "on the signer: enter word 1 plus 22 random words, and let the device finish word 24" with per-device instructions, or (b) generate in the app with a library API that fixes word 1 and uses at least 128 random bits.
  - Accept an existing seed with whatever letter it has, and refuse a collision.
  - Drop "optional dice" or say what the dice feed.

### A-I5 — The 12-word rule is stated backwards
- **Severity:** Important.
- **Where:** UI L133.
- **What the UI says:** "Refuse an ordinary 12-word seed for a lettered seat".
- **What is true:**
  - Every seat is lettered, because every seed has a letter.
  - `create` refuses **any** given 12-word seed unless `--accept-12-word <n>` is given. That override exists precisely for an *ordinary* 12-word seed, one whose word 1 came at random and so lost nothing.
  - What is ruled out is a 12-word seed with a **chosen** word 1 (117 random bits). `mr` cannot tell the two apart, so it refuses both and takes the override.
  - A 12-word BIP-85 hot child needs no flag.
  - The UI's wording would lead a builder either to refuse randomly-lettered 12-word seeds with no override, or to accept chosen ones.
- **Evidence:** mr1 L6185-6205 ("refuses a 12-word seed it is given … unless given `--accept-12-word <n>` … 'only for a seed whose word 1 came at random; a chosen word 1 leaves 117 random bits'" and "A 12-word hot child (`--hot-child`) needs no flag").
- **Fix:** "A 12-word seed is refused unless its holder confirms that word 1 was not chosen (the `--accept-12-word` override, with mr's text). A chosen-letter seed must be 24 words. The hot child is exempt."

### A-I6 — The spending (hot) wallet rules are missing or misstated
- **Severity:** Important.
- **Where:** UI L93 (dashed tile), L132 ("Optional spending wallet" as a seat row), L133 ("(spending wallet only) a BIP 85 child of the creator's seed"), L137 ("A tab for the spending wallet").
- **What is true:**
  - The hot seed is **always** a BIP-85 child of a cold seed. It is not one choice among three: generating it here or on the signer is not allowed.
  - Its parent is any cold seed given in `--seeds`, not necessarily "the creator's":
    - `create` refuses a parent that an heir lists, or that no role lists;
    - it warns when a co-signer lists the parent.
  - The child index is the first in 0…15 whose letter is free on the card, above the parent's floor. A **history input is mandatory**: `--first-hot-child`, `--retire-child`, or the newest sibling card.
  - The hot letter can never fill a cold seat.
  - There are two forms:
    - (1) the **cheap wallet**: a plain BIP 86 key-path account 0 on the child, outside the template, which registers nowhere and never migrates;
    - (2) optionally, a **hot seat** `pk(@X)` in the template, allowed only where @X passes the hot-seat test (one occurrence, alone in a key-only branch, no `thresh`).
  - Neither multi-key preset has such a branch. On `owner-heir` the only possible hot seat is `--hot @0`, which leaves **no cold owner key** (mr1 L475, L8478). So for presets, "spending wallet" means the cheap wallet. It is not a row in the seat table.
  - An heir listing `hot` needs `--heir-holds-hot-path` when the hot path spends at slot 0 today.
  - The closing checklist has a **required** step: before the first deposit, the hot device's first receive address must equal one of four addresses, account 0 at BIP 86, 84, 49 or 44. Many phone wallets default to BIP 84.
- **Evidence:**
  - mr1 L7564-7660 (hot seat and hot wallet, hot-seat test, cheap wallet);
  - mr1 L7906-7925 (first free index 0…15);
  - mr1 L10656-10716 (parent rules, history input, four-purpose check);
  - mr1 L6420-6600 (`--heir-holds-hot-path`);
  - MEMORY.md ("the hot letter can never fill a cold seat"; "An heir holds the hot seed only with `--heir-holds-hot-path`").
- **Fix:**
  - Step II: the spending wallet is a toggle ("cheap spending wallet from a BIP-85 child of seed <L>"), not a seat row. A hot seat in the template appears only in Advanced or Manual, and only when the template passes the hot-seat test.
  - Step III: show the derived child and its index, and ask for the history input.
  - Step VII: the spending-wallet tab shows the four first addresses and requires the hot-device match.
  - Enforce the parent and heir rules in step IV.

### A-I7 — Extra mk1 plates are mandatory, not "on by default"
- **Severity:** Important.
- **Where:** UI L134 ("Extra mk1 plates on by default when the creator's kit holds every seed").
- **What is true:**
  - When the creator lists every seed, `create` **mints** one extra mk1 plate per seat, the hot seat included. There is no opt-out flag (owner ruling C1).
  - The extras are not kit plates: the creator's kit still holds none.
  - No extra plate is minted for a seat the card's Pubkeys TLV keys.
  - Each extra plate is stored with the ms1 plate of the **next seat's different seed**, never with its own seed. A one-seed card puts it at a place of its own.
  - The read-back rehearsal is one `mr verify … --seeds EVERY_SEED_BUT_L --keys EVERY_EXTRA_PLATE` per seed L, run before storing the extras.
- **Evidence:**
  - mr1 L6662-6730 ("Extra plates");
  - mr1 L3452-3462 (§1a);
  - build `crates/mr-codec/src/kits.rs` L9-11 and L36 (`EVERY_XPUB`);
  - MEMORY.md (C1 ruling).
- **Fix:**
  - Make the extras a fixed, non-optional section of the plate plan, each with its storage place pre-filled from the library.
  - Add the per-seed rehearsal to step V.
  - Remove any toggle.

### A-I8 — The open-slot guardrail uses retired terms and the wrong reason
- **Severity:** Important.
- **Where:** UI L160-162.
- **What the UI says:** "Addresses in all-open or one-branch-open slots are Advanced-only and need an explicit confirmation that states the reason (a single heir key can spend there)."
- **What is true:**
  - "All open" and "one-branch-open" named rows of the old fixed 32-slot table. The owner superseded that table on 2026-09-27 with the card-carried slot table.
  - Today a member is **open** when any of its paths opens within the short-delay threshold (2016 blocks, or 2016·ρ on the time axis) of the tip while slot 0's same path does not, or opens earlier than slot 0's by more than the threshold.
  - `member` and `address` then refuse without `--open-slot`. A member with a clamped lock also needs `--accept-clamped`.
  - An own-wallet (marked) row whose consent bit `create` set skips the test at hand-out, but still prints each such path.
  - The reason is "some key can spend sooner than the template allows". That key is often not an heir's: it can be a co-signer's, the owner's own, or the hot key.
  - Also, "every mr guardrail is surfaced, never bypassed" (L160) should note that several refusals have **no** override, for example:
    - an heir kit that spends today;
    - a hot letter on a cold seat;
    - a repeated placeholder.
- **Evidence:**
  - mr1 L8911-8925 (short locks / open member);
  - mr1 L8829-8870 (own-wallet rows and the consent bit);
  - memory `refugium-seed-reuse.md` ("DECIDED … the card-carried slot table + seat map design SUPERSEDES the fixed 32-slot table (halving ladder / all open / one-branch-open)").
- **Fix:** Restate the rule in the open-test terms. Show the keys and the opening time `mr` prints. Keep the confirmation explicit. List which refusals have no override.

### A-I9 — Roman numerals cannot express epoch 0, which every `mr` print uses
- **Severity:** Important.
- **Where:** UI L35 (D9 "Roman numerals everywhere"), L90, L114, L136 ("Family vault · III").
- **What is true:**
  - mr epochs start at **0**: member (0, 0), `--epoch 0`, `current`'s "slot S: epoch E", and "epoch 0 is the card's first".
  - Kit notes, the closing checklist, `decode`, `current` and every sweep command the heir holds print Arabic epoch numbers from 0.
  - Roman numerals have no zero. Mapping epoch 0 to "I" puts every epoch one off from the plates, kit notes and commands an heir or a recovery manual will follow.
  - The wizard's own steps are also numbered I-VII (UI L97), which collides with "Epoch III" in the same screens.
- **Evidence:**
  - mr1 L11989-12100 (`current` texts; "epoch 0 is the card's first");
  - mr1 §5 "Deriving a member: epoch e, slot s";
  - mr1 L9127-9200 ("(0, 0) deadlines").
- **Fix:**
  - Define the mapping explicitly in the spec. Either show the Arabic epoch number beside the numeral wherever a command, kit note or plate is involved, or give epoch 0 its own glyph and number the rest so that numeral n is mr epoch n.
  - Number the wizard steps differently.

### A-I10 — Signer facts are wrong or incomplete (Coldcard and Jade)
- **Severity:** Important.
- **Where:** UI L54-56, L117 (D-5), L136.
- **(a) Coldcard picks the first matching wallet on every route, not just USB.**
  - **What is true:** The Coldcard picks the first registered wallet whose key origins match on **every** route: microSD, Virtual Disk, NFC, QR and USB. It ignores `<M;N>`.
  - Signing "by wallet name" therefore means starting from the member's own wallet menu (Settings > Multisig/Miniscript > <wallet> > Sign PSBT), or a USB host sending `stxn` with the name. HWI 3.2.0 sends no name.
  - The wallet is fixed per PSBT, so a spend gathering several members' UTXOs needs **one PSBT per member**.
- **(b) The example wallet name "Family vault · III" is not valid on either device.**
  - Coldcard names are 1-30 **printable ASCII** characters, and a '.' truncates the name at import. The "·" is non-ASCII.
  - Jade names must be under 16 characters. "Family vault · III" is 18.
- **(c) Coldcard miniscript needs EDGE firmware.**
  - Miniscript is on Coldcard **EDGE** firmware only (6.4.0X and later; the run used 6.6.1X).
  - Release firmware refuses: 5.5.0 refused with "unsupported descriptor" on the device, and 5.6.3 and 1.5.3Q are expected to refuse.
  - Testnet use needs Danger Zone > Testnet Mode.
- **(d) Jade limits.**
  - Jade signs `wsh()` only; it cannot co-sign any tap leaf.
  - It holds **at most 16 registrations across all its wallets**. One `classic` card has 16 + L slots per epoch, each its own policy.
  - It allows at most 15 keys, a 512-byte template and depth 12.
  - It has no SD-card slot.
  - It needs a PIN server reached over the network. That conflicts with UI L52-53 ("only the user's own Bitcoin Core node … no third-party servers") unless the app relays to a self-hosted PIN server.
- **(e) Key export at the Refugium path.** Exporting each seat's key at `m/Pr'/coin'/(32r+i)'` has **no air-gapped menu route** on Coldcard, or on Jade in QR mode. Keys at Pr come over USB or the API only.
- **Evidence:**
  - mr1 L2975-2995 and L13515-13530 (Coldcard M15 finding, all routes, `stxn`, `MAX_NAME_LEN` 30, one PSBT per member);
  - mr1 L13500-13512 and ~L10340-10370 (Jade wsh-only, 16 registrations, 15 keys, 512/depth-12);
  - mr1 L4372-4385 (no air-gapped export at a custom path);
  - mr1 L11005-11020 (closing-checklist Coldcard line);
  - build `scripts/signet-rehearsal/cc_named_sign.py` L21 and L31-38 (1-30 printable ASCII);
  - build `scripts/signet-rehearsal/run.sh` L81-93 and L117 (dot truncates; Jade names under 16 characters);
  - memory `refugium-m15-signet-rehearsal.md` (EDGE only; Jade pinserver; 5.5.0 refusal).
- **Fix:**
  - Restate the signing rule as "from the member's wallet menu, or USB `stxn` with its name; one PSBT per member".
  - Give a name rule (ASCII, no '.', ≤ 15 characters for Jade, ≤ 30 for Coldcard), for example `FamVault-e3s0`.
  - Require Coldcard EDGE.
  - Add the Jade limits and a PIN-server decision.
  - State that key export at Pr is USB only on these two devices.

### A-I11 — The wizard omits inputs that `create` requires
- **Severity:** Important.
- **Where:** UI L129-137.
- **What is true:** `create` refuses without each of these:
  - `--keys` for **every cold seat**: the xpub each seat's signer exports at `m/Pr'/coin'/(32r+i)'`. "A seed never supplies a cold seat's key"; even with `--seeds`, the keys must come from the signers.
  - The tip `--height` and `--time`.
  - The **sibling question**: every existing mr1 or md1 card on these paths, or `--no-other-cards-on-these-paths`.
  - A `--role` for every participant, with exactly one creator.
  - The slot table (A-I3).
  - The hot-child history input, when a spending wallet is used (A-I6).
- **Missing steps:** No step of I-VII collects the keys from the signers, or asks the sibling question. Step VI ("Register signers") comes *after* the plates are engraved in step V, but the card cannot be minted, and so not engraved, without the keys.
- **Evidence:**
  - mr1 L10165-10230 (`create` synopsis; "create needs a key for every seat …"; "`--keys` is mandatory with `--seeds` too");
  - mr1 L10470-10490 ("The sibling question is mandatory");
  - build `create.rs` L1018.
- **Fix:**
  - Add a "Collect keys" step before the plate plan: export each seat's xpub over USB, check its fingerprint and letter, then mint the card.
  - Add the sibling question with an "I have no other cards on these paths" attestation.
  - Re-order so that registration on the signers (or at least key export) comes before engraving.

### A-I12 — Per-plate checks do not replace the set-level `mr verify` and the closing checklist
- **Severity:** Important.
- **Where:** UI L135 and L137.
- **What the UI says:** Step V checks each plate's checksum, letter and seed. Step VII then shows the first address.
- **What is true:**
  - `create` ends by saying the set is "unrecoverable until this card is engraved and `mr verify MR1_CARD --network <net> --set-id <id> --seeds SEEDS_YOU_HOLD --keys RECORDS_OR_PLATES_FOR_EVERY_SEAT` passes". The `--keys` are needed because a swapped seat map passes a letter-only check.
  - A seat whose letter was typed rather than confirmed needs its holder's own `mr verify` at their kit before the first deposit.
  - The closing checklist adds, in a fixed order:
    - the extra-plate rehearsals (A-I7);
    - "register the policy on a signer and check the first `mr address` on its screen";
    - the Jade line and the Coldcard line;
    - the migrate-on-spend text;
    - the hot-device check.
- **Evidence:**
  - mr1 L9315-9330 ("Unengraved sets");
  - mr1 L6370-6395 (typed letters; "always with `--keys`");
  - mr1 L11005-11020 (closing checklist).
- **Fix:**
  - Make step V end with the set-level verify, run through the library with every seat's plate or record, plus the extra-plate rehearsals.
  - Gate step VII on all closing-checklist items, in mr's order.

### A-I13 — "One bundle with 1 `mr1` card serves all setups" contradicts the multi-setup dashboard
- **Severity:** Important.
- **Where:** UI L20-21, compared with L105 ("Setups"), L111 ("each cold setup with its shape"), L182.
- **What is true:**
  - An `mr1` card is **one template on one key set**. A bundle is "the plates of one set's participants: `mr1` cards, ms1 seed plates and mk1 plates".
  - Setups of different shapes (say a 2-of-3 and an owner-heir) need **separate cards**. The card's bundle list can name sibling cards and accounts.
  - Several "setups" can share one card only as slot rows of one template, marked as own-wallet rows.
  - Successor sets and rotation are deferred to `DRAFT_refugium_rotation.md`.
  - The product vision in MEMORY.md is an aspiration. The UI states it as a fact, beside a dashboard that lists setups of different shapes.
- **Evidence:**
  - mr1 L3446-3452 (§1a bundle definition);
  - mr1 §2 and §3 (bundle list);
  - mr1 L8829 (own-wallet rows);
  - mr1 L8618 (§5d successor deferred);
  - memory `refugium-lockless-templates.md` ("one-card-per-key-set drives rotation cost").
- **Fix:**
  - Define "setup" as one `mr1` card (one template), or as one own-wallet row.
  - Restate §1 as one plate *set* per setup, sharing seeds (ms1) across cards through letters.
  - Note what the bundle list does.

### A-I14 — "Seeds are never exported" conflicts with engraving and with loading the hot child
- **Severity:** Important.
- **Where:** UI L57 and L135 (SeedHammer engraves the plates), compared with L165 ("Seeds are never exported, copied to the clipboard or screenshotted by the app").
- **What is true:**
  - Each ms1 plate must reach the SeedHammer somehow. So must the hot child's words, which go onto the hot device.
  - `create` prints the child's words for the device.
  - The UI never says how the secret leaves the app: by hand on the engraver's own keypad, or as an on-screen QR the engraver scans.
  - Either route is a secret channel, and a builder has to choose one.
- **Evidence:**
  - mr1 L10690-10697 (the child's words printed beside its path, "use child <len>/<i> … for nothing else");
  - mr1 §1a ms1 plates;
  - MEMORY.md (the SeedHammer fork engraves the plates).
- **Fix:**
  - Name the one allowed secret channel for each plate kind and for the hot child, and the screen rules that go with it.
  - Reword L165 as "never leaves the app except through <channel>".

---

## Minor

### A-M1 — The letter is word 1's block, not its initial
- **Where:** UI L93 and L133.
- **What the UI says:** A seed's letter is shown on a tile, and step III would "Highlight word 1 as the letter word".
- **What is true:**
  - Only 707 of the 2,048 words begin with their own block's letter: `dog` is E, `hello` G, `moon` I.
  - `create` prints the block table (A = abandon–avocado … P = useless–zoo) and "letter I: word 1 `moon`, block `length` … `morning`".
  - Non-English seeds are shown by index range instead.
- **Evidence:** mr1 L6069-6085 and L6136-6140; stress-2 I5.
- **Fix:** Next to the tile, show the block's first and last words. Never derive the letter from the initial.

### A-M2 — "Executor" is mr1's `helper` role, and its kit is more than the card
- **Where:** UI L134, L150-151, L179.
- **What is true:**
  - The mr1 roles are `creator`, `heir`, `cosigner` and `helper` ("a lawyer or executor, say").
  - A helper's kit holds the card **and one mk1 plate for every seat**, and no seed. Open question 4 is therefore partly answered already.
  - "Executor holds" changes the one-kit rule for heirs: the card moves out of the heir's kit, and mk1 plates are not mentioned. That is a change to the library's `build_kits`, which §4 requires to happen in the library first.
- **Evidence:** mr1 L6656-6660; `crates/mr-codec/src/kits.rs` L5-8.
- **Fix:** Map the executor onto `helper`. List the kit contents precisely. Mark the executor and sealed modes as pending the mr1 fold and the kits.rs change.

### A-M3 — Step VII's epoch rule does not match `mr current`
- **Where:** UI L137.
- **What the UI says:** "The nearest epoch that stays the owner's alone for at least the lead time … the date it stays private until".
- **What is true:**
  - `current` returns the nearest epoch whose every **absolute** lock in slot S is at least L away, converting at 540 s per block.
  - It never goes below `--min-lead` (default 30 days). It caps at the heir's default-scan horizon e_hi unless `--beyond-horizon` is given. It only warns about relative locks.
  - In 2-of-3 and 3-of-5 there is no "owner alone".
  - "Private" is the wrong word: the address is not private, it is not yet spendable by other paths.
- **Evidence:** mr1 L11989-12030; mr1 L9238-9265 (e_hi guardrail).
- **Fix:** Use mr's definition and texts. Name the slot (0). Replace "stays private until" with "no other path can spend before".

### A-M4 — Dates must follow mr's 9-minute rule
- **Where:** UI L90, L114 ("in about 3 months").
- **What is true:** mr prints every future date at 9 minutes per block, so dates err early. Heights are authoritative. Durations follow the "after N days" family, rounded down.
- **Evidence:** mr1 L9266-9270.
- **Fix:** State the rule in §7 and §10. Show the height beside each date.

### A-M5 — Registrations and hand-outs are per member (epoch, slot), not per epoch
- **Where:** UI L117 and L136.
- **What the UI says:** "Which epochs each signer has registered"; a "signer-by-epoch grid".
- **What is true:** Each (epoch, slot) member is its own BIP 388 policy and its own registration. A `classic` table has 16 + L slots, which collides with Jade's cap of 16 (A-I10).
- **Evidence:** mr1 L13550-13560 (Q5: "every member is a distinct policy needing its own registration").
- **Fix:** Make the grid signer × member. Show slots, or state that only slot 0 is registered by default.

### A-M6 — Heir tiles in amber break the amber rule
- **Where:** UI L80 vs L93.
- **What the UI says:** Amber is "**Only** for things needing action" (L80), yet heirs' letter tiles are amber (L93).
- **Fix:** Give heirs their own non-action token or border style.

### A-M7 — Amber and ice do not differ in lightness
- **Where:** UI L82.
- **What the UI says:** "Amber and ice differ in lightness as well as hue".
- **What is true:**
  - Relative luminance is #7CC4FF 0.510 and #F2B35B 0.519, a contrast ratio of **1.02:1** between them.
  - Both are ≈9.7:1 on `panel`.
  - Only the text tag separates the two states for colour-blind users.
- **Evidence:** WCAG relative-luminance computation in this review.
- **Fix:** Drop the claim, or darken or lighten one of the two.

### A-M8 — Plate read-back promises things nothing implements
- **Where:** UI L135.
- **What the UI says:** Plates are read back by camera, and the check includes "same seed as step III".
- **What is true:**
  - No library or tool reads an engraved steel plate by camera. That needs OCR, or a QR the engraver would also have to cut.
  - For a seed generated on the signer, the app never saw the seed. The check can compare only the fingerprint, the xpub at the seat's path, and the letter.
  - Q33: `create` tells the user to engrave the seed letter as a plain label beside each ms1 plate. The UI omits this.
- **Evidence:** mr1 L6160-6168 (Q33 label); `crates/mr-codec/src/lib` (no plate-image API).
- **Fix:** Make typed read-back the baseline and camera read-back a later item. Specify the check per plate kind. Add the letter label.

### A-M9 — A sealed card next to its ms1 plate still allows offline passphrase tests
- **Where:** UI L148-149.
- **What is true:**
  - On a card with fingerprints (the default), a kit's card lets a thief of the kit test passphrase guesses offline.
  - mr's kit note advises keeping the card apart from the kit's ms1 plates.
  - A tamper-evident envelope shows *that* it was opened. It does not stop that test.
- **Evidence:** `crates/mr-codec/src/kits.rs` L32-33 (`PASSPHRASE_TEST_NOTE`).
- **Fix:** Carry mr's note into the sealed mode, and suggest storing the envelope apart from the ms1 plate.

### A-M10 — The app cannot turn the network off
- **Where:** UI L133.
- **What the UI says:** "Network off while seed words are on screen".
- **What is true:** The app cannot switch the OS network off.
- **Fix:** Say what the app actually does: disconnect RPC, and refuse to show seed words while a network interface is up, or warn.

---

## Nits

### A-N1 — The epoch-0 deadline is shown only on the 3-of-5 preset
- **Where:** UI L131.
- **Detail:** `after(1,260,000)` appears only beside the 3-of-5 preset, as if it were fixed. It is the epoch-0 value of all three presets.

### A-N2 — Signer channels are listed too broadly
- **Where:** UI L54.
- **What the UI says:** "Coldcard and Jade over USB, SD card or QR".
- **What is true:** Jade has no SD slot. The Coldcard Mk5 has no QR; the Coldcard Q does.

### A-N3 — D3 points to a section that does not cover packaging
- **Where:** UI L29.
- **What the UI says:** D3 says Linux packaging is covered in "see §4".
- **What is true:** §4 does not discuss packaging. The framework recommendation is tarball + AppImage, plus a .deb for the udev rules, Flathub later, and no Snap.
- **Evidence:** RECOMMENDATION.md §1.

### A-N4 — The non-English seed path is missing
- **Where:** UI L133.
- **What is true:** Non-English seeds need `--accept-seed-language`, show their letter by index range, and are best avoided for lettered seeds ("Make a lettered seed in English"). The UI does not mention any of this.
- **Evidence:** mr1 L6087-6100.

---

C/I/M/N = 1/14/10/4
