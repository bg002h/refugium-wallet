R5-A: 1 Critical / 7 Important / 9 Minor / 2 Nit

# R5 review, lens A (facts): SPEC_ui_refugium_wallet.md, draft 6 (4fd0133)

- **Spec under review:** `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, 792 lines. "UI Lnn" is a line of that file.
- **Ground truth:** `mnemonic-refugium/design/SPEC_refugium_mr1.md` at master 384a9a1 ("mr1 Lnn"). Build: `/home/claude/mr-build` at 2a5ff12.
- **Firmware sources** (shallow clones in the reviewer's scratchpad):
  - Coldcard firmware 3e32e32 (release 5.6.3 / 1.5.3Q).
  - Blockstream Jade 9432657.
  - SeedHammer II firmware, `github.com/seedhammer/seedhammer` ea4b65b (2026-07-14), cloned for this round.
- Facts read in source give the file and line. Inferences say so.

---

## Part 1. R4 disposition

### R4-A

| R4-A id | Verdict | Notes |
|---|---|---|
| C1 Coldcard entropy advisory | HELD, small residual | §4.6.3 rule 1 (UI L299-308) and the step 4 failure row. The floors 5.6.1, 1.5.1Q and 6.6.1X match `releases/signatures.txt`, but the Q's Edge build is named **6.6.1QX** (`2026-08-31T1604-v6.6.1QX-q1-coldcard.dfu`), which the spec does not name. The firmware check also comes too late (R5-M2). mr1 still carries no advisory text (no grep hit for "advisory"). |
| I1 compromise flow vs mr1 §7a | PARTLY HELD | Steps (0) to (4) now exist (UI L503-515). Rendering defects remain: R5-I5. |
| I2 `--hot-on` needs the parent | HELD in §4.6.4, §12, §14 item 7, §4.1 `create` row | Fix item 3 was not applied: the §4.1 `hot_child` row (L108) still lists no `--hot-on` form or floor check (R5-M9). R5-C1 supersedes most of this, because `--hot-on` cannot apply to the default setups at all. |
| I3 Import Codex32 | HELD | §4.6.3 (L350-353), §14 items 8 and 13. |
| M1 loopback | HELD | L262-264. |
| M2 rounds pre-check | HELD | Step 2 (L568). |
| M3 child detection | HELD | §4.1 `seat_records`, §4.6.3 rule 6, §4.6.5. |
| M4 verify passphrase | HELD | §4.6.5 (L384-386), §14 item 5. |
| M5 per-copy digest | HELD | §4.6.5 Input (L374-376) and the step 6 kit sheets. |
| M6 Jade QR modes | HELD | L165-171. There is a new USB-binding fact (R5-M3). |
| M7 View Secret, non-ASCII | HELD | Resume (L343-348) and rule 4 (L327-329). Coldcard `History-Mk.md` 5.6.2: "Reject non-ASCII BIP-39 passphrases (USB, saved-passphrase recall, and note/password lanes)". |
| M8 preamble | HELD | L211-213. |
| M9 verbatim "typed, not checked" | HELD | L246-248. |
| M10 device line | HELD | Step 9 (L575). |
| N1 Regtest | HELD | L156-157. |
| N2 409 days literal | HELD | Step 1 now has the library word the duration. |
| N3 "digest" naming | HELD | "Policy check" (L276-279). |
| N4 Q menu label | HELD | L357-358. |
| N5 rule order | MOOT | The rules were rewritten. The Jade case reappears as R5-M8. |
| N6 rule 6 list | HELD | L333-336. |

### R4-B (factual findings)

| R4-B id | Verdict | Notes |
|---|---|---|
| C1 policy anchored offline | HELD in form | §4.6.5 "What to register" and steps 8 and 9 tick against the sitting. It introduces a stale fact, mr's `kc:` (R5-I3). |
| C2 live setups | HELD | §8.2 (L603-605). It has a definitional clash with the step 4 pre-flight (R5-M4). |
| C3 compromise | PARTLY HELD | See R5-I5. |
| I1 Send | HELD | L497-502. |
| I2 `sc:` and the holder sitting | PARTLY HELD | `sc:` is adopted. The sealed-heir check and the kit-sheet lines are not mr's (R5-I3). |
| I6 fewer devices | HELD in form | The plate-only rule exists. Reloading a seed for export has no word source (R5-I7). |
| I7 resume | HELD | L342-348. |
| I8 sitting route | HELD | L255-261, with the SeedHammer as default. Its capabilities are misstated (R5-I1). |
| I9 heir plates for a second setup | HELD | §12 (L728-732). |
| I10 non-English | HELD | Rule 1, last bullet. |
| I11 prerequisites | HELD | §14 item 5. The heir card modes are merged in mr1 384a9a1 (§5c, mr1 L6795-6830, checked). |
| I12 abandon and the shared seed | HELD as text | It assumes a sharing that mr does not support for default setups (R5-C1). |
| M2, M7, M8, M9, M10, N2, N3 | HELD | |
| M3 Jade "made on signer" | SUPERSEDED by D14 | Jade-made seeds are allowed again, with a gap (R5-M8). |

Totals:
- R4-A: 17 held (1 with a small residual), 1 partly held, 1 held with an unapplied fix item, 1 moot, 0 regressed.
- R4-B factual items: held or held in form, except C3 and I2 (partly held).
- New defects introduced by draft 6 text: `kc:` (R5-I3), and "below the floor" (R5-I6).

---

## Part 2. New findings

### Critical

#### R5-C1. mr's `--hot-on` requires a hot seat, so the "one shared child through `--hot-on`" cannot be built for the default setup, which has none

**Where:**
- D14 (UI L67).
- §4.6.1 L220-226: "shared by every setup of the profile through mr's `--hot-on`".
- §4.6.4 L365-367.
- §7 step (4) L513-514: "later setups reuse that new child by `--hot-on`".
- §8.2 abandon L615-616.
- §12 L732-734.
- §14 items 2 and 7.
- Step 2 L568: "The spending wallet is a toggle, not a seat". That makes a cheap-wallet-only card the default.

**What is true:**
- mr1 L10994-10996: "`--hot` without `--hot-child`, and `--hot-on` without `--hot`, are the argument parser's usage errors (exit 2)".
- Build `crates/mr-cli/src/create.rs:204-206`: `#[arg(long, value_name = "set-id", requires = "hot")] pub hot_on`.
- The card that `--hot-on` names must have a hot seat too. mr1 L8061-8070 ("A hot seed that is also the **hot seat** of another card … checks on that card, from its template, that the seat X fills there passes the hot-seat test"). mr1 L8126-8131 refuses "a card with no hot seat or a hot seat failing the hot-seat test". The hint is printed "only when the new card has a hot seat and that card has one" (L8429-8432).
- Without `--hot-on`, every `create` with `--hot-child` searches, and the search takes "the **first index above the floor**" (L8212-8215). The previous card is a mandatory history input, so its child index is the floor. A second cheap-wallet-only setup therefore gets a **new** child, X₂ ≠ X₁. That is a second spending wallet, not a shared one.
- mr1 L8117-8121: "A live device whose child is below the floor serves only the sets it already serves; a new set gets a new child from the search, loaded on a device of its own".
- mr1 L8430-8445 ("One device, one child") asks for each child on its own device.

**Consequences:**
- The recommended configuration cannot be minted as specified. The library refuses with a usage error.
- If the builder falls back to plain `--hot-child`, the app holds several children on one device, against mr's one-device rule.
- These text claims then become false: §4.6.1 ("its one seed"), §8.2 abandon, the D-1 balance ("the spending wallet"), and §7's compromise scope.
- This is unbuildable as specified.

**Fix** (pick one, and state it in D14):
1. **One card carries the child.** The first setup with the spending wallet mints `--hot-child` (with `--first-hot-child`, or with the newest card as history). Every later cheap-wallet-only setup mints **without** `--hot-child`, so the spending wallet stays the bundle entry of that one card.
   - The later setups' kit notes say which set holds it.
   - `--bundle-card` of the first card lists it, if wanted.
   - A later setup **with a hot seat** uses `--hot-on` only when it names a card that also has a hot seat. Otherwise it gets its own child (mr's rule).
   - Rewrite §7 (4), §8.2 abandon and §12 to match.
2. **Or** ask the mr1 spec thread (as §14 item 7 is) to allow `--hot-on` without `--hot`, naming a cheap-wallet-only card. Mark D14's sharing *pending* until that ships.

Either way, add `--hot-on`'s real preconditions to §4.1's `hot_child` and `create` rows: `--hot`, a named card with a hot seat, the child at the history floor, and the card given as `--sibling`/`--bundle-card`.

### Important

#### R5-I1. The SeedHammer has no camera; its input channels are NFC and the touchscreen

**Where:**
- §4.6.2 L252-253: "It is offline by design, has a camera for plan QR codes".
- §4.6.2 Channels L280-281: "a QR shown on the online screen (SeedHammer's camera)".
- §4.4 L189-191: "QR shown on this screen for the engraver's camera".
- §14 item 8: "read the plan QR".
- Step 3 (L569): "shows the plan as a QR".

**What is true** (SeedHammer II firmware ea4b65b):
- The controller's platform file `cmd/controller/platform_sh2.go:20-23, 251-269` brings up three peripherals and no camera:
  - an ILI9488 LCD (`driver/ili9488`);
  - an FT6x36 capacitive touch controller (`driver/ft6x36`);
  - an ST25R3916 NFC reader (`driver/st25r3916`).
- `driver/` has no camera or image-sensor driver.
- `gui/scan.go:27-71` parses what the "nfc poller" reads: BIP-39, a descriptor or codex32.
- Typed input is on-screen keyboards: `inputWordsFlow` for 12 or 24 words (`gui/gui.go:539`), and `inputCodex32Flow` (`gui/gui.go:623`), whose menu entry is commented out at L1807.
- `cameraTheme` in `gui/theme.go` is a leftover colour set, not a device. The camera belonged to the first SeedHammer, which was Raspberry Pi based (inferred from the leftover).

**Fix:**
- Replace every "camera/QR" channel to the SeedHammer with **NFC** or typing:
  - an NDEF tag written by a phone or a USB NFC writer. The plan holds xpubs, so name what that relay learns;
  - or the plan typed on the touchscreen.
- Keep QR only for the offline-computer fallback, if that computer has a camera.
- Restate §14 item 8 as "read the plan over NFC".
- Since the SeedHammer has an NFC radio, §4.6.2's radio rule should say that NFC is idle while any secret is held (R5-M7).

#### R5-I2. D14 puts mr's seed checks and closing runs on the SeedHammer, which is a Go/TinyGo firmware; that is a second implementation, which §4.1 forbids

**Where:**
- §4.1 L81-86: "never re-implements anything the mr1 spec defines … so `mr` and `mr-gui` cannot disagree".
- D14.
- §4.6.2 Where.
- §14 item 8: `seat_records`' checks, "the closing sitting's runs, policy check, `sc:` … lines and first addresses".

**What is true:**
- The SeedHammer II firmware is Go, built with TinyGo for an RP2350 (`README.md`, `cmd/controller/platform_sh2.go`, `debug_sh2.go`).
- The fork named in the project notes is Go too: its `gui` package has 886 Go test functions (descriptor-mnemonic `CLAUDE.md`).
- `mr-codec`, `md-codec` and miniscript are Rust.
- Running `verify_set`, `seat_records` and the closing checklist on the device means one of two things:
  - a Go port of large parts of mr: admission, seating, the Fingerprints TLV, BIP-85 child detection, member derivation and `sc:`;
  - or Rust on the RP2350 linked into the firmware.
- The spec says neither.
- §4.4 already calls the card port a blocker. The sitting features are much larger than that port.

**Fix:**
- §4.1 states the exception and its guard: a SeedHammer-side implementation is checked against `mr-codec` by shared test vectors (the cross-repo vector pattern the constellation already uses).
- Or limit the SeedHammer to what needs no mr logic:
  - word entry;
  - letter and fingerprint;
  - the count and distinct-letter check;
  - ms1 encoding and engraving.
- The `seat_records` checks and the closing runs then stay on the fallback computer, running `mr-gui`/`mr-codec`, until a port with vectors exists.
- Put this in §14 item 5 as a prerequisite.

#### R5-I3. mr's `kc:` no longer exists, and the kit-sheet lines and sealed-heir run are rendered wrong

**Where:**
- §4.6.5 "What to register" L389: "with mr's `kc:` key check".
- Step 8 L574: "each seat's xpub and `kc:`".
- §14 item 8: "`sc:` and `kc:` lines".
- §4.6.5 "Kit sheets" L392-393: "each kit's seat-check (`sc:`) lines, which the user compares with the printed kit sheets".
- §9 L627-628: "the 'seat check:' lines on their kit sheet".
- §4.6.5 Runs L381-383.
- Holders L398-403: "reads their seat's `sc:` line … the line the creator's closing sitting shows from the steel card".

**What is true:**
- **`kc:` was replaced by `sc:`** in mr1 r37 M-1 (L1128-1131, L1162-1169): "the r36 key check `kc:<8 hex>` becomes the **seat check** `sc:`". The build prints only `sc:` (`crates/mr-codec/src/render.rs:584`) and has no `kc:` anywhere.
- Signers never show a seat check (mr1 L12178-12182). On the device screen the participant compares **xpub text** with a trusted run's printed xpub text. `sc:` is for comparisons between participants and against plates.
- The **kit-sheet lines** for sealed and executor heirs are **seat-key lines**, "seat key: seat @<i> (letter <L>): origin path m/…, xpub <xpub>[, fingerprint <fp>]" (mr1 L6836-6849). The heir checks them with `mr verify --network <net> --seeds THEIR_OWN_SEED --seat-lines THEIR_KIT_SEAT_LINES` (L6849-6851, L11892).
- That run is a **line of mr's closing checklist** (mr1 L9583-9589). §4.6.5's list of runs omits it.
  - If the app prints `sc:` lines on kit sheets, an heir decades later has a sheet that `mr verify --seat-lines` cannot read.
  - The build at 2a5ff12 does not yet implement `--seat-lines` (no grep hit).
- **Where `sc:` is printed:**
  - by `member --as policy` per carried seat;
  - by `verify --keys` per **plate** ("plate 2 → seat @2, sc:…");
  - by `verify` per Pubkeys-TLV seat (mr1 L12169-12172).
- A holder's own seat is filled by their seed, and their kit holds no mk1 plate for it (a kit "never carries an mk1 plate for a seat whose seed it holds", L3790). So the holder's per-kit run is not specified to print their own seat's `sc:`, and the card carries no xpub for that seat unless it is keyed. The creator's value comes from the holder's mk1 plate (steel) in `--keys`, not from "the steel card".

**Fix:**
- Delete `kc:` everywhere. Step 8 and "What to register" tick the **xpub text** the sitting prints against the signer's screen.
- Kit sheets carry mr's seat-key lines verbatim (from `build_kits`).
- §4.6.5 adds the sealed/executor heir run (`--seat-lines`), done in the sitting for creator-made heir seeds and at the heir's kit for heir-made seeds.
- §9 says "seat-key lines".
- The holder compares `sc:` from their own `mr member --as policy` run (or a sitting equivalent) with the `sc:` the creator's sitting prints for that seat's **mk1 plate**.
- Add `--seat-lines` to the M0 prerequisites, because the build lacks it.

#### R5-I4. 12-word cold seeds remade until their letter is free break mr's 128-bit rule, and the quoted mr text is not mr's

**Where:** §4.6.3 rule 1 L296-298 ("So 12-word seeds are allowed (mr's `--accept-12-word` confirmation: "word 1 was not chosen")") and rule 3 (remake on a clash).

**What is true:**
- mr1 L6280-6313 sets the rule: at least 128 bits of a seed's entropy stay random.
- A 12-word seed has exactly 128. mr explicitly counts **picking word 1 at random among the letter's block** as fixing 4 bits, leaving 124 bits, "still below 128 … so the refusal stands" (L6309-6313).
- Rule 3's "remake until the letter is free" is rejection sampling on the top 4 bits. With k letters already taken, the kept seed is uniform over 2¹²⁸·(16−k)/16 values, so its entropy is 128 − log₂(16/(16−k)):

  | k (letters taken) | Bits left |
  |---|---|
  | 1 | 127.9 |
  | 4 | 127.6 |
  | 8 | 127.0 |
  | 12 | 126.0 |
  | 15 | 124.0 |

- Any seed kept *because* its letter was free is conditioned this way, even one that passed first time. Only a seed accepted unconditionally keeps 128.
- The flag's real print is "only for a seed whose word 1 came at random; a chosen word 1 leaves 117 random bits: make a 24-word seed instead" (L6306-6308). The spec's "word 1 was not chosen" is not mr's text, and §4.1 requires mr's texts.
- For 24-word seeds the loss is immaterial (252 or more bits).

**Fix:**
- Either cold seeds are 24 words in Create, and the hot child stays the only 12-word seed (mr needs no flag for it, L6316-6317);
- or take to Brian and the mr1 thread that remade 12-word seeds lose up to log₂(16/(16−k)) bits, and have mr's flag text cover that case.
- Show mr's flag text verbatim.

#### R5-I5. "This computer compromised" still departs from mr1 §7a on scope, order and destination

**Where:** §7 L503-515.

**What is true** (mr1 L13512-13647):

1. **Scope.** Only "every card on which X fills **any seat**" is compromised. A cheap-wallet-only card "keeps its members, which X cannot spend; only steps (2) and (3) apply to it" (L13521-13523).
   - The UI marks "every setup where the child … is the cheap wallet" COMPROMISED and refuses its Receive.
   - Under the default (cheap-wallet-only) setups that blocks every one of the user's setups as destination (a), which mr allows. It pushes the user to waypoint (c) for nothing, and puts wrong COMPROMISED labels on kits.
2. **Order.** mr's step (1) is the race on **cold coins** whose hot path is open now, or opens before the new set is in every kit: "every epoch shares the hot seat's xpub, so check every funded member", relative locks per UTXO (L13563-13568). Step (2), the cheap wallet, comes after, "if you can race the thief".
   - The UI sweeps the pocket-money wallet first, at its (2), and the cold race comes later, at (3).
   - The UI also limits the race to "where the hot path is already open at slot 0". mr's rule covers every row and epoch that keeps the path, and paths opening before the new set exists.
3. **"Move every cold coin by mr's move procedure"** (UI (3)) is wrong for a compromised card. "From now on the compromised card's own migration does not apply … 'Moving to a new set''s migration inside the old set [is] forbidden on it" (L13612-13617). Funds go only by the destination rule. Rest that can wait goes into the new set at step (4).
4. **Step (3)/(4) inputs.** Each compromised card is given with `--compromised` **and as `--sibling`, not `--bundle-card`**. `--retire-child` is given for **every** child on the device's line (every child ever in this app). The newest card with a child of the parent is given too. No `--hot-on` is passed for any card whose child was on the device. The new child goes on a **new device** (L13620-13643).
5. **Signing the race.** mr re-derives X from the parent "on a clean signer, never from the lost device's backup" (L13573-13577). The UI's sweep is signed by the app on the computer it has just declared compromised, where a swapped destination is the obvious attack.

**Fix:**
- (0) Mark COMPROMISED only the setups where the child fills a seat. Cheap-wallet-only setups stay usable destinations.
- (1) List and race the cold UTXOs at risk, first, to (a) or (c).
- (2) Sweep the spending wallet, signed on a clean device from the parent's BIP-85 child (or say plainly that signing here risks a swapped destination).
- (3) Create the replacement with mr's full input list (point 4).
- (4) Move the rest by the destination rule.
- Drop "by mr's move procedure" for compromised setups.

#### R5-I6. The hot-seed field's "index floor" check cannot be done from the words, and its comparison is the wrong way round

**Where:**
- §4.6.1 L236-238: "It refuses a seed whose letter is not free or whose index is below mr's history floor".
- §4.6.4 L360-362: "refuses one that is not free or below mr's floor".

**What is true:**
- **The index is not in the words.** A BIP-85 child mnemonic carries no index or parent. The app can compute the child's letter, fingerprint and BIP 86 xpub from the words alone. Only the parent can tie them to index i (that tie is the closing sitting's job, L238). So the field must **take the length and index typed by the user** (the signer's BIP-85 screen shows the index the user entered: Jade `main/process/mnemonic.c:1786-1788`). The floor check applies to that claim, not to the words.
- **"Below" is wrong.**
  - The search takes "the **first index above the floor**" and "passes over every index at or below the floor" (mr1 L8212-8215).
  - `--hot-on` takes exactly the child **at** the history floor (L8091-8093, L8219-8221).
  - A new child at the floor index is refused. After a compromise that index is the retired, stolen child (L8098-8101).
  - "Not below the floor" would accept X itself. The mint would still refuse it if the public-record `create` (§14 item 7) keeps mr's rule, but the field must say "at or below".
- **Which floor the online app can compute.** From public cards it can take each child entry's (parent letter, length, index) and every `--retire-child`. That gives mr's **floor**.
  - The **history floor** counts only cards whose parent is confirmed or the owner's own (L8201-8206). Confirmation needs the parent's xpub or the Fingerprints TLV compared with the derived child, so the online app must ask mr's own-card question ("is set <id> your own card …", L8380-8385) or defer.
  - With no prior card it needs `--first-hot-child <L>`, with its kit-note print (L8293-8308). The spec never mentions it.
- **"Free"** means not the parent's letter, no seat's letter on the card, and no lettered bundle entry's letter (L8175-8181).

**Fix:**
- The field takes length, index and words.
- It refuses an index at or below the floor computed from the profile's cards and retired children, with mr's text.
- It asks mr's own-card question, or uses `--first-hot-child` with mr's prints for a first child.
- It defines "free" as mr does.
- The closing sitting confirms both the parentage and the index.

#### R5-I7. Step 4 needs every seed on a device at once, and a seed reloaded for export has no source of words

**Where:**
- §4.6.3 rule 2 L312-319.
- Step 4 L570.
- §4.6.3 "Never Import Codex32" L350-353: "load a seed by typing its words".
- §10.1 L661-662.

**What is true:**
- Seeds are made on devices before the sitting (rule 1). Step 4's USB export comes after the sitting, and heir seeds are wiped only "after … step 4's export is done". So every seed must sit on some device from creation to step 4.
  - A Jade holds one wallet.
  - A Coldcard holds one master seed plus Seed Vault/temporary seeds (`releases/ChangeLog.md`, "Seed Vault names for temporary seed fingerprints").
  - With fewer devices than seeds (the plate-only case rule 2 itself names), a seed must be reloaded for step 4.
- A Refugium ms1 plate holds codex32-encoded **entropy**, not words (mr1 §1a). Coldcard's Import Codex32 gives the wrong wallet (R4-I3). Jade has no codex32 import.
- So "load by typing its words" needs the words from somewhere:
  - a sitting screen that decodes plate <L> and shows its words, which nothing in §4.6 or §14 item 8 defines;
  - or a paper copy, which the spec avoids.

**Fix:**
- Step 2 counts device slots, with a Coldcard's Seed Vault counting.
- Step 3's guide orders making and exporting so that each seed is exported before its device is reused. Or step 4's export moves into the sitting window.
- Add a sitting **"show words of plate <L> to load a signer"** screen (secret, §10.1 rules) to §4.6.3 and §14 item 8.
- §10.1's exits name it.

### Minor

- **R5-M1. Random letters: give the collision odds, and widen "letters already used".**
  - Where: D14, §4.6.3 rule 3. The spec states no rate.
  - What is true: n random seeds share a letter with probability 1 − 16!/((16−n)!·16ⁿ). The spec should print these:

    | Seeds | P(two share a letter) | Expected seeds made |
    |---|---|---|
    | 3 | 18.0 % (mr1 L6276-6278 agrees) | 3.21 |
    | 4 | 33.3 % | 4.44 |
    | 5 | 50.0 % | 5.77 |
    | 7 | 78.5 % | 8.83 |

  - "Already used" must include:
    - the hot child's letter;
    - every lettered bundle entry;
    - letters an heir holds across cards (mr1 L6418-6424).
  - The whole bundle is capped at 16 letters.
  - Fix: state the odds in step 2's "what you will need", and list those letters in the plan.

- **R5-M2. Coldcard floor detail.**
  - Where: L302-307.
  - What is true:
    - The Q's Edge release is 6.6.1QX (`signatures.txt` L21), and step 4's version parser must accept it.
    - A Coldcard that signs Refugium policies runs Edge, so for signers only the 6.6.1X/6.6.1QX floor applies.
    - From 5.6.1/1.5.1Q, new seeds **require** user entropy: 65 or more key presses, dice or coins (`History-Mk.md` 5.6.1). The guide should say so.
    - Step 4 reads the version after the seeds were made and engraved, and today's version does not show the version that made the seed.
  - Fix: name 6.6.1QX. Move the floor check to the step 2/3 guide, before seeds are made, and keep step 4's check as a backstop.

- **R5-M3. Jade binds its unlock to one interface.**
  - Where: §4.3 L165-171 ("step 4 needs USB for that seat").
  - What is true:
    - Every Jade signing request checks `KEYCHAIN_UNLOCKED_BY_MESSAGE_SOURCE` (`main/process/process_utils.h:103-106`, used by `get_xpubs.c`).
    - A QR-mode unlock sets `SOURCE_INTERNAL` (`main/process/dashboard.c:734`).
    - So a Jade unlocked in either QR mode answers no USB request. For the USB export it must be unlocked over USB. A PIN-stored wallet then needs the PIN server through the host, which is the network dependency QR PIN Unlock was meant to avoid. A temporary (SeedQR or typed) wallet binds to USB without one (inferred from `auth_user.c:311`).
  - Fix: add this cost to the §4.3 *pending* decision.

- **R5-M4. "Live at first registration" vs the step 4 pre-flight.**
  - Where: §8.2 L603 and step 4 L570.
  - What is true: step 4 makes "one real registration on each chosen device" before plates exist, so by §8.2's definition the setup is live (read-only) at step 4.
  - Fix: "live at its first registration in step 8 or later; step 4's pre-flight registrations are draft registrations, listed for deletion on a change".

- **R5-M5. The hot parent's rules are missing.**
  - Where: §4.6.4.
  - What is true:
    - mr refuses a parent that an heir lists or that no role lists. It warns for a parent that alone satisfies a cold single-key path, and for one a co-signer lists (mr1 L10960-10963, L3870-3876).
    - Indexes 0-15 of the parent are reserved. A BIP-85 wallet the user already keeps at 0-15 (the usual first choice on these menus) must be backed up by its own letter or swept (L3833-3852).
  - Fix: step 2 picks the parent among the creator's own seeds, with mr's texts. The §4.6.4 guide asks whether the parent's BIP-85 menu was used before.

- **R5-M6. mr's "hot device check" is not mapped.**
  - Where: §4.6.5, step 9.
  - What is true: the closing checklist requires "before the first deposit to the cheap hot wallet, check that the hot device's first receive address is one of <addr86> … <addr44> … master fingerprint <fp>" (mr1 L10975-10984, L11301).
  - Fix: the closing sitting shows the child's four first addresses and fingerprint derived from the parent, and the user ticks them against the spending-wallet tab. This is also the check that parent and index are right (R5-I6).

- **R5-M7. SeedHammer: passphrase entry and the NFC radio.**
  - Where: §14 item 8, §4.6.2.
  - What is true: rule 4 needs a per-seed BIP-39 passphrase to compute fingerprints and keys. The upstream firmware has no passphrase entry, only the word and codex32 keyboards (`gui/gui.go:539, 623`). The device has an active NFC radio (ST25R3916, which can also emulate a card; inferred from the part's datasheet class).
  - Fix: item 8 lists passphrase entry. §4.6.2 requires NFC off while any secret is held.

- **R5-M8. Jade-made seeds: how the words reach the sitting.**
  - Where: rule 1.
  - What is true: Jade shows a new wallet's words only during creation (`display_confirm_mnemonic`). It has no later view screen. Persisting a PIN wallet needs the PIN-server `setpin` exchange (`auth_user.c:364-374`).
  - Fix: say "type the words into the SeedHammer while the Jade shows them at creation, no paper". Name the PIN-server step, or a temporary wallet, consistent with §4.3's pending choice.

- **R5-M9. §4.1 `hot_child` row** (L108) still lacks the `--hot-on` form and its floor check (R4-I2 fix item 3). Fold into R5-C1's precondition list.

### Nit

- **R5-N1.** The D-table order runs D11, D14, D12, D13 (L66-69). Sort it.
- **R5-N2.** §4.6.4: Jade's menu path is Options > Wallet > BIP85 (`main/ui/dashboard.c:343-351`). Coldcard's is Advanced/Tools > Derive Seed B85. Give paths, not only labels.

---

## Part 3. Facts checked and found right (no finding)

- **Coldcard advisory text and floors:** `releases/ChangeLog.md` L1-12. Fixes are in 5.6.1/1.5.1Q (2026-08-20), with Edge 6.6.1X/QX on 2026-08-31.
- **Non-ASCII passphrase rejection from 5.6.2:** `History-Mk.md` L53-55, `History-Q.md` L55.
- **Coldcard BIP-85 wraps an active passphrase:** `shared/drv_entro.py:40-46` ("You have a BIP-39 passphrase set right now and so it will be wrapped into the new secret"). It offers 12, 18 and 24 words (L51-52), and the path is `m/83696968h/39h/0h/{n}h/{i}h` (L57-64).
- **Coldcard USB `xpub`:**
  - It takes any path up to `MAX_PATH_DEPTH` over the encrypted USB channel (`shared/usb.py:545-547`, `shared/utils.py:268-312`).
  - Hardened custom paths are accepted.
  - The master `m` is allowed, so the master fingerprint is obtainable.
- **Jade USB `get_xpub`:**
  - It takes any path, the root included, with no on-screen step (`main/process/get_xpubs.c:22-36`).
  - It checks only network consistency and the unlock source (R5-M3).
- **Jade BIP85:** Options > Wallet > BIP85. It offers 12 or 24 words and an index below 1,000,000, displays the words, and supports English only (`main/process/mnemonic.c:1733-1806`).
- **Jade entropy advisory:** none in Jade's `CHANGELOG.md` (grep "entropy": only improvements, L26, L525, L618). §14 item 12 may record that Jade's changelog was read.
- **mr's closing checklist** (mr1 L9569-9628, L11286-11302):
  - the set-level run, the per-kit runs, the sealed-heir `--seat-lines` run (missing in the UI, R5-I3) and the per-seed extra-plate run;
  - the passphrase fallback;
  - the signet rehearsal per non-English seed;
  - "record the set id and the card digest in every kit … check each kit's card with `mr verify MR1_CARD --network <net> --digest DIGEST`";
  - the registration line, the Jade and Coldcard lines, migrate-on-spend, the hot device check and the signer-screen line.
  - §4.6.5's `--digest` per copy matches.
- **`--accept-12-word <n>`:** the flag is per seed, by position in `--seeds`. Without `--seeds` the refusal cannot fire and the rule is printed, so the seed-free online mint needs no flag. A 12-word hot child needs none.
- **mr1 §7a steps (0)-(4):** as cited in R5-I5. The kit label text is "COMPROMISED: device <name> with hot child <len>/<i> of seed <L> lost <date> …" (L13537-13544).
- **BIP-85 reservation:** indexes 0-15, both lengths share one floor (L8187-8192).
