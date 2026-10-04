# SPEC — Refugium Wallet desktop UI (`mr-gui`)

> **Status: DRAFT 5 (2026-10-04).** Draft 1 (9fafadd) came from the UI brainstorm
> with Brian. Draft 2 (2cb9d22) folded review round R1 (`design/agent-reports/UI-R1-*`).
> Draft 3 (921d353) folded round R2 (`UI-R2-A-facts.md`: 0 C / 3 I;
> `UI-R2-B-ux-safety.md`: 1 C / 12 I) and Brian's epoch-numeral ruling. Draft 4 folds
> Brian's seed-handling rulings (D13: the online app holds no cold seed, only the
> hot wallet's; cold-seed steps run in an offline sitting; between sittings seeds live
> only on signers). Draft 4 is eca7151. Draft 5 folds round R3
> (`UI-R3-A-facts.md`: 0 C / 7 I; `UI-R3-B-ux-safety.md`: 2 C / 14 I), cited as
> [A3-I1], [B3-C1] and so on. Not yet re-reviewed.
> Decisions are Brian's unless marked *default* (chosen by the author, open to change)
> or *pending* (a question is with Brian).
> The format spec is `bg002h/mnemonic-refugium` `design/SPEC_refugium_mr1.md`
> ("mr1 spec"). Wherever this spec and the mr1 spec disagree, the mr1 spec wins and
> this spec is wrong.
> Mockups: https://claude.ai/artifact/QxUR3e8JftLsjoyyL2pE74 (sample data; drawn
> before R1, so their kits, step order and seed screens are out of date).
> Process: this spec, review to 0 Critical / 0 Important, then a plan, then code.

## 1. Goal

A desktop wallet that turns the `mr1` wallet-set format into something a person can
set up once and trust for decades. Users transact maybe once a decade, so the app has
two faces:

- a **dashboard** that shows where every coin rests (cold setups and a cheap spending
  wallet), which epochs inside the horizon are funded, and what must happen before
  which deadline; and
- a **recovery manual that happens to be software** (§11): every screen says what you
  hold, what it unlocks and when, and what to do next.

A **setup** is one `mr1` card: one template on one key set [A-I13]. Setups share seeds
through seed letters, so one person's ms1 plates serve all their setups; each setup adds
its own card and mk1 plates. The product aim is a bundle that changes rarely across
decades (one card per setup, the same ms1 plates throughout). The app must be
beautiful.

The online app never holds a cold seed (D13, §4.6): it works from public keys, and
cold signing happens on hardware signers. Its one seed is the cheap spending wallet's.
The few steps that need a cold seed run in separate offline sittings.

The app's own file is a convenience, never a backup: losing it, or its passphrase,
loses names, places and records, never funds, and a setup can be reopened from its
plates (§12) [B2-I9].

## 2. Product decisions

| # | Decision |
|---|---|
| D1 | Desktop first. One codebase for Linux, macOS and Windows. |
| D2 | Deterministic (reproducible) builds on all three platforms. |
| D3 | Linux ships distro-independent binaries. Packaging is the framework thread's (*pending*: its recommendation is tarball + AppImage, a .deb for udev rules, Flathub later, no Snap). |
| D4 | Mobile later, as a separate app. |
| D5 | The creator is the first user, and Create is the first journey. No users exist until v1.0.1 is published. |
| D6 | Every flow has a guided wizard, with Advanced and Manual options. |
| D7 | A dashboard is required (§7). |
| D8 | Binary and crate **`mr-gui`**, matching the `m*-cli` pattern. Display name **Refugium**. |
| D9 | Epochs are Roman numerals. Epoch 0 is **Origin**, drawn with the shield glyph; numeral n is mr epoch n (Brian, 2026-10-04 22:12) (§5.4). |
| D10 | Dark theme first; a light theme later. |
| D11 | Heir cards are **sealed** by default (§9). |
| D12 | Wizard steps are numbered in Arabic numerals (1 to 9 since draft 5), so they never read as epochs. |
| D13 | **No cold seed on the online computer; offline sitting for cold seeds** (Brian, 2026-10-04 22:31). The online app never accepts a cold seed, BIP-39 passphrase or ms1 string. Its **one exception is the hot wallet's seed** (Brian, 22:32): the app holds that one seed and signs the spending wallet with it (§4.6). Making seeds, engraving and checking ms1 plates, deriving the hot child and mr's checks of seeds against the card run in **offline sittings** (§4.6), on an air-gapped computer or a live system. Not chosen: running the whole app offline (it loses the node and dashboard), or typing seeds on the online computer. |

## 3. Naming and repository

- Binary and crate: `mr-gui`. Window and menu title: "Refugium". Tagline: "Timelocked
  cold storage".
- Repository: `bg002h/refugium-wallet`, private.

## 4. Architecture

### 4.1 Library boundary [A-I1, B-I15, A2-M1, A2-M10]

`mr-gui` links `md-codec`, `mr-codec`, `mk-codec` and `ms-codec`. It never shells out
to a CLI and never re-implements anything the mr1 spec defines: template walking,
presets, admission, roles and kits, seat maps and letters, guardrails, member
derivation, plate encoding, verify, the closing checklist, `current` and every text
the mr1 spec fixes. If the GUI needs something no library has, a library grows it
first, so `mr` and `mr-gui` cannot disagree.

**Prerequisite milestone (M0).** Much of the logic the GUI needs lives in the `mr-cli`
binary today: about 6.5k lines of `create` orchestration (`create.rs` and `create/*`:
presets, role table, seat-map parsing, the same-seed quorum guardrail, unnamed-seed
refusals, the cross-card hot/cold check, the hot-child run) and the set-level verify
(`verify.rs`), out of about 16k lines in `mr-cli`. M0 moves what the table below needs
into `mr-codec` (or a new library crate), with `mr-cli` rebuilt on top, before GUI work
starts.

| Format library function | Purpose |
|---|---|
| `create_plan` | Validate a draft setup; return refusals, warnings, notes and per-member signer warnings (Jade, key caps) with mr's texts |
| `build_kits` | Kit contents per role and heir card mode, extra-plate placement and labels |
| `closing_checklist` | The ordered checklist and kit notes, seat-check lines included |
| `verify_set`, `verify_plate` | Set-level `mr verify` and per-plate checks, returning the failing seats and plates |
| `plates_to_destroy` | Given a change to a draft, which engraved plates it invalidates |
| `current` | Absolute-lock epoch choice, plus per-path relative-lock waits and warnings |
| `index_check` | mr's scan-range check and warnings for a hand-out index |
| `plates_to_destroy` also returns | Which seeds need a new seed sitting after a change (§8.2) |
| `letter_check` | A seed's letter, word 1 in its block, and mr's chosen-bits cap advice (generation itself is the app's, below) [A3-I6] |
| `seat_records` | Sitting only. From a seed, passphrase and seed plan: each seat's key record (`[fp/path]xpub`), master fingerprint, letter and seat-check line; and the checks a seed-free mint can only print: letter against seed, the 12-word refusal, the language consent, "a seed that derives no seat's key", and a seed with a seat's fingerprint but another key [A3-I3] |
| `hot_child` | Sitting only. The BIP-85 hot child under mr's history rules, with the checks that need the parent: the sibling card's child entry is this seed's, `--first-hot-child` disproof, the no-seat parent's passphrase typed twice, the parent is not a detected child. Returns the words and the public record (index, letter, fingerprint, BIP 86 account xpub, hot seat key, four first addresses) |
| `verify_set` with seeds | Sitting only. mr's closing runs (set, per kit, per-seed extra-plate rehearsal), plus seat-map letters and Fingerprints TLV against the seeds, BIP-85 child detection on cold seats, and the hot seat against the parent's child; takes passphrases |
| `create` from public records | Online. Mint from key records and the hot child's public record, with no seed in the call. Everything but the hot child already mints seed-free today, as prints; the hot child needs an mr1 change (§14 item 7) [A3-I3] |

**App crates** (GUI-free crates in this repo, testable without a window): Core RPC and
the watch wallet; PSBTs; signer transport; `registration_name` (device name rules are
signer facts, not format); the used-address-index store; encrypted local state;
calendar and print export; `lettered_seed` (making a seed with a chosen word 1 from
the OS CSPRNG, sitting only), which mr1 does not do (`mr` never generates a seed)
[A3-I6].

### 4.2 Networks, profiles and the node [B-I7, A-I2, B2-I1, B2-I12]

- **One network per profile.** A profile is one Bitcoin network with its own encrypted
  file, node connection and setups. The start screen picks the profile; totals, setups
  and exports never cross profiles. Create offers mainnet, signet and (Advanced)
  testnet and regtest. While the Refugium purpose number is provisional (mr1 §9 Q35),
  `mr-codec` refuses to mint on mainnet (`Error::MainnetUntilPr`); step 1 says so.
- **Network band.** A non-mainnet profile shows a persistent band in the `network`
  token (§5.1) naming the network. Units: mainnet BTC, signet sBTC, testnet tBTC,
  regtest rBTC.
- **One node.** The only network peer is the user's own Bitcoin Core node over RPC: a
  local socket or `127.0.0.1`, or a remote node only over Tor or an SSH tunnel after the
  user acknowledges that its operator learns every address of the setup. Cookie
  authentication by default; a stored password lives in the encrypted file (§10.3). No
  other server, no telemetry, no auto-update.
- **Watch wallet** (*default*). A watch-only descriptor wallet in Core holds every
  member of each setup inside its horizon, each descriptor ranged at least over the
  heir's default scan range (0..999), so the dashboard and an heir's scan agree. The
  wallet gets a neutral name (never "Refugium" or the setup name). The app checks at
  connect that Core supports miniscript descriptor wallets and refuses older versions
  with the version it needs. Shown once, in words: Core's wallet file then holds every
  xpub, balance and transaction of the setup, unencrypted [B2-M4]. Import and rescan
  show progress.
- **Node states**, each with its own text and no balances: not reachable; wrong
  credentials; wrong network for this profile; initial block download or headers ahead
  of blocks; tip older than 2 hours; pruned below the setup's birth height; wallets
  disabled; rescan in progress (with progress); **this app's tip anchor is old** (mr's
  tip check refuses an honest tip on an old release: mr's texts, advice to install a
  current release, and in Advanced mr's override with its scan warning). "Synced"
  means none of these.
- **The tip** for minting comes from the node (`getblockchaininfo` blocks and
  mediantime), read once at step 4 from a synced node. Without one, minting waits.
- **No node at all.** The dashboard still shows every stored deadline height with its
  estimated date, labelled "estimated, no node", and never an amount.

### 4.3 Signers [A-I10, B-I5, A2-M5, A2-M6, A2-M11]

- **Coldcard** (Mk4, Mk5, Q) needs an **EDGE** build (X, or QX on the Q) for
  miniscript; release firmware refuses. On signet or testnet it must be in Danger
  Zone > Testnet Mode (Testnet4), or it fails "wrong chain". **Jade** signs `wsh()`
  only (no tap leaves), holds at most 16 registrations in total across all setups,
  and allows at most 15 keys, a 511-character policy template and depth 12. Jade has
  no signet setting and uses its testnet mode. The app registers on Jade with keys
  passed separately (the BIP 388 policy form), which mr's per-member warning assumes.
  Other devices are later.
- **Jade PIN server**: Jade needs a PIN server reached over the network, which
  conflicts with §4.2. *Pending*: self-hosted PIN server, the app as relay, or Jade in
  QR mode only. The QR-only option costs two things the decision must state: Jade's QR
  export takes only a script type and an account, so it cannot export a key at the
  Refugium path and step 4 cannot cross-check that seat (its key comes from the seed
  record alone); and a Jade used by scanning a SeedQR keeps no seed, so its seed lives
  only on its plate between sittings and must be finished in the sitting that makes it
  (inferred from Jade's menu, not traced in its storage code) [A3-I7].
- **Signing by name.** Coldcard picks the first registered wallet whose key origins
  match on every route. So the app signs each PSBT over USB with `stxn` carrying the
  member's wallet name, or tells the user to start from that member's wallet menu.
  One PSBT per member, never one spanning members.
- **Wallet names** from `registration_name`: letters, digits, `-` and `_` only, at
  most 15 characters on Jade and 30 on Coldcard, unique per member (for example
  `FamVault-e3s0`). On Coldcard, register by USB, microSD or Virtual Disk file (the
  name is the file name up to its first dot). A Coldcard QR import names the wallet by
  checksum, so the app records the name the device shows.
- **Channels.** Coldcard: USB, microSD, Virtual Disk and NFC; the Q adds QR. Jade: USB
  and QR. Keys at the Refugium path `m/Pr'/coin'/(32r+i)'` come over USB only on both.
- **Trust on a later host.** Every registration screen tells the user to compare the
  fingerprints and keys the device shows with the setup's plate data before
  approving. After a file registration, the app tells the user to delete the file.

### 4.4 SeedHammer [B-I3, A-I14, A2-I3]

- The engraver receives each plate's string by one named channel per plate kind
  (*pending*: QR shown on this screen for the engraver's camera, or typed on the
  engraver). ms1 plates are engraved from a sitting, so the engraver is brought to the
  sitting computer for them; the card and mk1 plates are engraved from the online app.
  A secret string is shown only on that channel's screen, only while that plate is
  being sent.
- **Blocker:** engraving the `mr1` card needs the `mr1` port in the SeedHammer fork,
  which does not exist yet, and mr1 documents no other route. Until the port ships,
  step 6 cannot finish for the card, so Create cannot reach registration. The port is
  a prerequisite milestone alongside M0. (Mainnet is blocked until Q35 anyway.)

### 4.5 Framework

The thread "App framework and reproducible builds" owns the framework and the build
pipeline (`desktop-app/RECOMMENDATION.md`). Its recommendation, *pending* Brian's
decision, is Slint (pure Rust) confirmed by a spike, with one Nix flake cross-building
all three platforms. This spec is framework-neutral.

### 4.6 Online app and offline sittings (D13) [R3]

**Why this works.** Daily use and every future epoch need only public keys: members
differ only in the unhardened branch (`/<M;N>/*`), so each seat's one account xpub
covers every epoch and slot (mr1 spec §2). A new key round (a move, or a seed reused at
the same seat) is a fresh USB export from the signer, not a seed [A3 (a)]. Signing
happens on the signer. A cold seed is needed only to make it, to engrave and check its
ms1 plate, to derive the hot child, and for mr's checks that compare seeds with the card.
Those run in **offline sittings**.

#### 4.6.1 The online app

- **Its one seed is the hot wallet's** (Brian, 2026-10-04 22:32 and 22:34, "Child from
  sitting"): the BIP-85 child mr1 makes for the cheap spending wallet. *Pending*
  (decision card): one child shared by every setup of the profile (mr's `--hot-on`),
  so the app holds exactly one seed (recommended), or one child per setup. The seed
  arrives through the **hot-seed field**, once (§4.6.4). The field accepts only the seed
  whose public record a sitting exported (same fingerprint and BIP 86 account xpub). The
  app keeps it in the encrypted profile file (§10.3), signs the spending wallet's
  transactions with it, and uses BIP 86 account 0, the purpose mr writes [B3-I7].
- **No other field takes a seed.** Any field except the hot-seed field and the two
  passphrase fields (profile passphrase, RPC password; masked, kept out of history)
  refuses and clears text holding a run of 6 or more BIP-39 words, or the prefix `ms1`,
  whatever the checksum, and clears the clipboard after a paste [B3-I5, B3-M8]. The text
  says what already happened: "This looks like seed words. Refugium never takes cold
  seeds here. If these are the words of one of your cold seeds, treat that seed as
  exposed: before any deposit, make a new seed for its letter in a sitting; if the setup
  holds coins, plan a move (Recovery manual)." The hot-seed field refuses a seed that is
  not the expected child with the same text.
- **Keys** come from signers over USB at the Refugium path, and from **key records**:
  `[fingerprint/path]xpub`, the form `mk encode` takes, written by sittings [A3-I2].
  After minting, the library mints the set's mk1 strings (`--from-md1`); step 6
  engraves them, and the app keeps them as the set's public keys for Receive and
  registration.
- A signer reports an xpub and a master fingerprint, never a letter. Letters come from
  the sitting record, bound there to their key, and are checked against the card's seat
  map by the closing sitting [A3-M1].

#### 4.6.2 Sitting rules (both kinds)

- **Where.** A computer that is never online, or a live system started with networking
  off. *Default*: the project ships a reproducible minimal live image, **Refugium
  Sitting**, with `mr-gui`, its fonts and a screen reader, no network drivers loaded
  and no automount, built by the same pipeline as D2 [B3-I10, B3-M5]. Step 3 links a
  guide per platform for users who prefer their own offline computer.
- **Network refusal.** "Network up" means any non-loopback interface with carrier or
  association, any address that is not link-local, any default route, or a Wi-Fi or
  Bluetooth radio that is not blocked or off. The sitting refuses to start while any of
  these holds, names what it saw and how to turn it off on that platform, and re-checks
  while it runs; if one comes up, it blanks every secret, shows one non-secret screen
  (the plate in progress, if any) and stops. There is no override. The check is
  reliable on the live image; on other systems the guide says what it cannot see
  [B3-I10, A3-M3]. If the sitting finds an online profile on this computer, it warns
  that this computer has been online.
- **Memory only.** A sitting stores nothing except the sitting record the user saves
  [A3-N3]: no profile, log or crash report. Secrets follow §10.1. The screen-reader
  opt-in for secret widgets is offered here, where nothing else is online [B3-M5].
- **The plan comes first.** A sitting opens by showing its plan in the library's step 1
  words ("You are making seeds for: 3 of 5, heirs after block H …", network, seats,
  letters) and asks the user to confirm it before any seed is typed [B3-C1, B3-M3].
- **The channel** (*default*): a dedicated, freshly formatted removable drive. The
  sitting reads only the plan file by name and writes only the record file. Plan and
  record carry a random plan id, the network, the profile id and the draft revision;
  each has one canonical encoding, parsed strictly (any unexpected byte refuses). The
  online app refuses a record whose id or revision is not the current draft's ("this
  record belongs to another plan") and checks every key record against the plan's seats
  and paths. After import the app says to delete both files and reformat the drive; the
  drive is on the abandon list. The files hold every xpub of the setup, so they are as
  private as the card. QR transfer replaces the drive once camera support exists (§13)
  [B3-I1].
- **Record digest.** Each sitting ends by showing a 6-word digest of its record, which
  the user writes down. The online app shows the digest of what it imported, and the
  user types the written one before the app uses the record [B3-C1]. The paper holds no
  secret.

#### 4.6.3 Seed sitting (wizard step 3)

Input: the **seed plan**: plan id and revision, network, the template and its step 1
summary, every seat with its index and round (final: the online app runs mr's sibling
check before exporting, so no round bump comes later), each seed's letter and whether it
signs at slot 0, every seat key already known (co-signers' and holders' records), the
bundle entries and sibling and bundle cards, and the hot-child inputs (`--hot` and its
seat, parent, history input, `--retire-child`, `--compromised`) [A3-M2, A3-I3].

Per seed, in order:

1. **Resume check.** "Do you already have a steel ms1 plate for seed <L>?" If yes, the
   seed is read from that plate and the plate is read back and kept, never engraved
   again. If a plate was being engraved when an earlier sitting stopped: "Destroy it
   first: it holds part of seed <L>" [B3-I2].
2. **The seed**, by one of three methods (the same labels everywhere [B3-N4]):
   - **Made here**: 24 words, word 1 chosen from the letter's block, at least 128
     random bits from the OS CSPRNG, optional dice hashed into that output and never
     setting word 1. This is the app's own decision, outside mr1, whose `mr` never
     generates a seed (*pending*, §14) [A3-I6].
   - **Made on the signer**: a per-device guide (enter word 1 and 22 random words, let
     the device finish word 24, with mr1's throwaway-seed warning), then typed into the
     sitting to engrave its plate [A-I11].
   - **Existing**: typed, or read from its ms1 plate. A 12-word seed is refused unless
     its holder confirms word 1 was not chosen (mr's `--accept-12-word` text); a
     non-English seed shows mr's consent text [A2-M2]. A seed whose letter is not the
     plan's gets "this seed has letter <M>, not <L>: change it in step 2 and export a
     new plan" [B3-M2].
   Krux and Specter DIY, if used, are one more device that has seen the seed, and the
   screen says so [B2-M8].
3. **Passphrase**: masked, entered twice, with a reveal toggle, under mr's
   storage-separation rules [B2-I7].
4. **Signer.** Only a seed that signs at slot 0 is loaded onto a signer (per-device
   guide). Step 2 shows how many signers the plan needs. An heir's seed, or any seed that
   never signs at slot 0, is not loaded; its key comes from the record [B3-I4]. A seed
   for a Jade is loaded only after its plate is verified, since Jade cannot show a seed
   again [A3-M4].
5. **ms1 plate**: engraved, then read back by typing (checksum, letter, fingerprint; the
   expected string is never shown). A spoiled plate is destroyed before a retry
   ("deform or grind it; it holds seed <L>").
6. **Checks with the seed** (`seat_records`): its key record at each of its seats, the
   letter, mr's 12-word and language rules, and "a seed that derives no seat's key".
7. **Record entry**, written only once the plate is verified. *Pending* (decision card)
   for a seed whose sitting stops before its plate is verified: recommended, a seed
   that signs is kept on its signer and finished in a later sitting, read from that
   signer's view-seed screen (Coldcard has one; Jade has none, hence rule 4); an heir's
   seed is discarded and made again, since nothing is funded yet. "Written copy" is
   never suggested [B3-I2, A3-M5].

**Hot child** (when the setup has a spending wallet): `hot_child` searches mr's index
under the history inputs, shows the index and letter, and writes the child's public
record (index, letter, fingerprint, BIP 86 account xpub, the hot seat's key if any,
the four first addresses) before any words are shown. The words are offered for the
hot-seed field (§4.6.4) and can be shown again until the sitting ends; they are
engraved only when a role lists `hot` [A2-M7, B3-M4].

**Output: the seed record**: per seed, its key records, letter, fingerprint and "plate
verified"; the hot child's public record; the digest.

#### 4.6.4 Getting the hot seed into the online app [B3-I9]

The words must cross from the sitting to the online app's hot-seed field. Three routes,
in order of preference:

1. **From the signer** (*default* when the parent seed is on a Coldcard or Jade, with
   its passphrase active): the device's own BIP-85 menu (Coldcard "Derive Seed B85",
   Jade "BIP85") at the index the sitting showed, typed from the device screen.
   Coldcard's 18-word option is outside mr's convention and is not offered [A3-M8].
2. **Two computers**: the sitting stays open on the offline one while the words are
   typed into the online one.
3. **One computer** (the live image on the online machine): the words go on paper,
   are typed after restarting, and the paper is then destroyed, a checklist item with
   its own tick.

In every route the field checks the result against the child's public record.

#### 4.6.5 Closing sitting (wizard step 7) [B3-C1, A3-I1]

This is the only check of the minted card against the seeds that runs off the online
computer, and mr's closing checklist requires it ("comparing the seeds with the keys is
the only check that the seat map and the passphrases are right").

Input: the **closing plan**: plan id and revision, and the template summary. The
`mr1` card is **typed from the steel**, not carried on the drive, and so are the mk1
plates the runs need (extra plates included).

The sitting reads each seed **from its engraved ms1 plate** with its passphrase (which
also rehearses recovery), shows the policy in the library's step 1 words for the user to
confirm against what they set up, and runs, through `verify_set` with seeds, exactly
the runs mr's closing checklist prints:

- the set-level run with every seed the creator holds;
- each kit's run with its own seeds;
- each per-seed extra-plate rehearsal (`--seeds EVERY_SEED_BUT_L --keys
  EVERY_EXTRA_PLATE`);
- the checks a seed-free mint could only print (§4.1): each seat's letter and
  fingerprint against the card's seat map and Fingerprints TLV, a BIP-85 child of a
  given seed on a cold seat, and the hot seat filled from the parent's child [A3-I3,
  B3-I3].

Output: the **closing record**: pass, or the failing seats and plates mapped to an
action, plus the digest. Each closing-checklist item that needs seeds is ticked only by
this record; the online app never offers a manual tick for one. (mr's `verify` takes no
passphrase in the build yet; the library form must take one, mr1 §7 [A3-I1].)

Holder seats: the holder's own run at their kit, as mr prints it, is their closing check;
it gates step 9 (§8.1).

#### 4.6.6 Other sittings

- **Plate re-check** (D-4): an ms1 plate is re-checked only in a sitting, which writes
  "plate <L> verified <date>" to a record [B3-I13, A3-I5].
- **Holder sitting**: a **holder plan** carries only that holder's seats (index, round,
  network, letter): no other seat, no hot-child data, no siblings. The holder's record
  holds only their key records. Step 4's out-of-band check compares a 6-word digest of
  the holder's xpub, read aloud from the holder's sitting screen, not the fingerprint
  alone. The record is public but reveals that holder's key, so the channel options say
  so [B3-I11].
- **Restore the spending wallet** after "Open a setup from its plates" (§12): a sitting
  derives the child from seed <L>'s ms1 plate, or the signer's BIP-85 menu is used
  (§4.6.4), and its public record lets the hot-seed field accept it [B3-I8].

## 5. Visual language

Approved by Brian on the first mockup ("perfect", 2026-10-04). Measured to WCAG 2.2 AA.

### 5.1 Colour (dark theme)

| Token | Value | Use |
|---|---|---|
| `ground` | `#050B17` | Window background, soft radial glow `#0F2A4D` at the top |
| `panel` | `#0B1628` | Cards and sections |
| `panel-raised` | `#12284A` | Selected card, current step |
| `line` | `#16294A` / `#1C3354` | Decorative dividers only |
| `control-edge` | `#5F80AE` | Borders of inputs, toggles and empty cells: 4.47:1 on `panel`, 3.6:1 on `panel-raised` (controls need 3:1) and the glow [B2-M1] |
| `text` | `#E8F3FF` | Body text (17.5:1 on `ground`) |
| `text-muted` | `#B7CBE4` | Secondary text (10.9:1 on `panel`); `#8FA8C8` only for captions of 12 px or more on `panel` (7.4:1) |
| `frost` | `#CFE9FF` | Primary buttons, dark text `#05213F` |
| `ice` | `#7CC4FF` / `#9DD3FF` | Accents, links, focus ring on dark grounds, "funded" |
| `amber` | `#F2B35B` | **Only** for things that need the user to act |
| `heir` | *default* `#C9B6F2` | Heir role tiles and the sealed-card outline (not an action) |
| `network` | *default* text `#9FF0CF` on `#0E3A31` | The non-mainnet band (9.5:1) |

Several of these colours share a luminance (amber, ice and heir are within 1.02:1), so
colour never carries meaning alone [A-M7, B-I13, B2-M2]: every amber state also has an
icon and, on bars, a hatched fill; every role tile carries a text tag ("Heir",
"Co-signer", "You", "Executor"). The focus ring on a `frost` button is a 2 px `ground`
ring inside a 2 px `ice` ring.

### 5.2 Type

Cinzel (display headings and every epoch numeral), IBM Plex Sans (body), IBM Plex Mono
(amounts, heights, addresses, plate strings). All three are OFL fonts, bundled in the
binary so builds stay reproducible and offline. Cinzel has no lowercase: headings render
as small caps by design. Minimum sizes: 14 px body, 12 px tags.

### 5.3 Motifs

- **Epoch columns:** a numeral, a bar for funds held, the next date any non-quorum path
  opens, and a status tag (§7).
- **Seed letters:** a square tile with the letter in Cinzel, its role tag, and the
  first and last words of its BIP-39 block; the letter is never derived from word 1's
  initial [A-M1].
- **Plates:** steel tiles in three tints: `mr1` silver, `ms1` warm brass (a secret),
  `mk1` cool blue (public). A sealed bag gets a dashed `heir` outline and a SEALED tag.

### 5.4 Numbers, dates and epochs [A-I9, A-M4, B-I14, B2-M12]

- Every date, duration and block-to-time conversion comes from the library, with mr's
  rules (dates at 9 minutes per block, durations rounded down in the "after N days"
  family). The height is shown beside every date. The UI never converts blocks to time.
- Dates read "about Mon YYYY" in UTC, English month names in v1.
- Amounts always show 8 decimals with "." as separator, whatever the locale.
- **Epochs:** epoch 0 is **Origin**, drawn with the shield glyph; numeral n is mr
  epoch n, so the app always agrees with plates, kit notes and heir commands. On-screen
  text writes "Epoch III"; wherever a command or kit note is shown it adds "(mr epoch
  3)". Numerals above XXXIX switch to Arabic numbers.
- Every numeral has an accessible name ("Epoch 3", "Origin epoch").

### 5.5 Accessibility

Text at 4.5:1 or better and controls at 3:1; targets of at least 44 px; full keyboard
operation with a visible focus ring; real buttons, inputs and labels; screen-reader
names for every icon-only control. Secret widgets are the one exception (§10.1).

## 6. Navigation

Start screen: pick a profile (§4.2), or open a setup from its plates (§12). Then a left
sidebar: Overview, Receive, Epochs, Setups, Plates & kits, Signers, Recovery manual.
The footer shows the node state, the network band when not mainnet, and "Keys stay on
your signers". On a narrow window the sidebar and the wizard's step rail stack above
the content.

## 7. Dashboard

- **Terms.** A setup's **quorum path** is the path or paths the library marks as the
  signer quorum at slot 0 (the owner in `owner-heir`; 2 of 3 or 3 of 5 in the others),
  worded by mr. Every other path is a **non-quorum path** [B2-I11, A2-N3].
- **D-1 Balances:** total; each setup with its shape and funded-member count; the
  spending wallet (BIP 86 account 0 of the hot seed), with the note "kept on this
  online computer: hold small amounts only".
- **Hot-balance ceiling** (*default* 0.01 BTC, editable, set at step 9): above it, D-2
  shows "Move the excess to cold", with an address from Receive. A single receive into
  the hot wallet above the ceiling is warned before the address is shown [B3-I6,
  B3-M7].
- **Spending wallet compromised** (an action on the spending wallet): guides the sweep
  to a fresh child, the child's retirement (`--retire-child`, in a sitting), and, for a
  setup with a hot seat in its template, opens the move procedure for every cold coin
  before the hot path opens [B3-I6].
- **Epoch status tags** [B2-I11], each with icon and colour:

  | Tag | Trigger | Style |
  |---|---|---|
  | Empty | No coins | Neutral, `control-edge` outline |
  | Funded | Coins, and no non-quorum path opens inside the lead | `ice` |
  | Refresh soon | A coin's relative-lock path opens inside the lead | `amber`, clock icon, hatched bar |
  | Move soon | The epoch's absolute lock opens inside the lead | `amber`, arrow icon, hatched bar |
  | Open | A non-quorum path can spend some coins now | `amber`, warning icon, solid bar |

- **D-2 Next action banner** (amber): the earliest Refresh soon, Move soon or Open coin
  among **funded** epochs; a deposit whose deadline is not yet on the user's calendar
  (§11); a signer gap (D-5); a plate re-check the user scheduled. With none of these,
  no banner. Example: "Heir 1 can spend 0.30000000 sBTC in Epoch III from block H,
  about Mon YYYY: refresh these coins before then."
- **D-3 Epoch horizon** per setup: one column per epoch in the horizon, starting at
  Origin. A column's date is the earliest moment any non-quorum path can spend any of
  its coins, absolute or relative. Selecting a column lists each path in words with
  its own opening, every duration from the library ("Heir 2 alone: from block H";
  "Heir 1 alone: <library duration> after each deposit, earliest block H") [A3-N4].
- **D-4 Plates:** plates the user holds show "verified <date>" from step 6 or 7 or a
  later re-check. The card and mk1 plates are re-checked here with step 6's read-back;
  an ms1 plate only in a sitting ("Check plate <L> in an offline sitting"), whose
  record returns "verified <date>" [B3-I13, A3-I5]. Optional re-check interval
  (*default*: none, so no nag) [B2-M9]. Plates in other kits show "verified at
  creation, held by <kit>" in a neutral style. Nobody is asked to open a sealed bag.
- **D-5 Signers:** registrations as recorded by this app (devices do not report them).
  A gap is when the member `current` would hand out next is registered on fewer
  signers than its quorum needs [B2-I4].
- **Lead time** (*default*): 180 days, editable per setup, never below mr's
  `--min-lead` floor and always below the shortest relative wait of the setup (the
  editor shows mr's warning otherwise) [B2-M5].
- **Move coins.** "Plan the move" opens the Recovery manual page for that setup's move
  procedure (mr1 §7a) with the library's commands filled in. A guided move flow is
  later.
- **Receive** (sidebar, per setup) [B2-I4]: runs `current` at the lead, the index
  store and `index_check`, and the open-member guardrail (§10.2). If the chosen member
  is not registered on a quorum of signers, it offers "Register this member" (the
  step 8 flow) first. Then "Show on signer" before any copy (as step 9).
- **Receive for the spending wallet** [B3-M9]: a fresh BIP 86 index, shown on screen
  (there is no signer), the ceiling warning above, and the clipboard rule.

## 8. Create wizard

A header switch picks the detail level: **Guided** (default), **Advanced** (adds the
numbers and the slot table) and **Manual** (write your own template; the library checks
admission). Every plate list, count, kit, refusal, warning and note comes from the
library (§4.1); the UI never composes them.

| Step | Screen | Must |
|---|---|---|
| 1 | Setup | Profile network (§4.2). A preset (`owner-heir`, `2of3-heir`, `3of5-2heirs`, each `wsh` by default or `-tr` in Advanced with "Jade cannot sign tap leaves") or Manual. Every preset's heir deadline is `after(1,260,000)` at Origin, moving by Δ (default 65,536 blocks, about 409 days) each epoch; `3of5-2heirs` adds heir 1's `older(65535)` (the library's duration after each deposit), and shows mr's alternative (a to-deadline row) worded by the library [B2-C1]. The slot table: Guided uses `none`; Advanced offers `classic` (with `--reorder-slot` where mr requires it) or edited rows. mr's preset privacy note. No plate count yet. |
| 2 | People and roles | One participant per row: role (creator, co-signer, heir, or helper shown as "Executor"), the letters their kit holds, a name kept only in the encrypted file. Per seed: its letter (free, distinct across every seed one person holds together), chosen with the 16-block table beside it ("for an existing seed, find its word 1 here") [B3-M2], and whether it is made **in this creator's sitting** or **by its holder** (on their own device and in their own sitting, never on this computer) [B2-I2]. The number of signers the plan needs (one per seed that signs at slot 0) [B3-I4]. Each heir's card mode (§9). The spending wallet is a toggle, not a seat: "a cheap spending wallet from a BIP-85 child of seed <L>", parent chosen under mr's parent rules. A hot seat in the template only in Advanced or Manual, only where the hot-seat test passes, and only after the confirmation "This seat's seed lives in Refugium on this online computer. Whoever steals it can spend these coins by this path from <date>" [B3-I6]. The sibling question: list every other mr1 or md1 card on these paths, or attest there are none; mr's sibling check runs here, so rounds are final before the plan is exported [A3-M2]. |
| 3 | Seed sitting | The online app exports the seed plan (and a holder plan per holder) and waits; the sitting runs as §4.6.3 says. Back online, the app shows the seed record in full, takes the typed digest, imports it, and takes the hot seed through the hot-seed field (§4.6.4). |
| 4 | Keys and mint | Read the tip from the synced node (§4.2). Export each signing seat's xpub at its Refugium path over USB and check the xpub and fingerprint against the seed record (a signer reports no letter). Seats whose seed is on no signer (heirs) are keyed by the seed record alone, checked later by the closing sitting. For a seed held by its holder: the holder brings the device, or the app imports the holder's record and compares the 6-word key digest out of band (§4.6.6) [B2-I2, B3-I11]. Failure table, each row with the device's or library's text and a next action [B2-I5]: device not found; locked; Coldcard not on EDGE; Coldcard not in Testnet Mode (Testnet4 on signet or testnet, Regtest on regtest) [A3-N2]; Jade cannot reach its PIN server; key or fingerprint differs from the seed record ("the seed or passphrase on this device is not seed <L>; do not continue"); two seats return the same key. Pre-flight [A2-I2, B2-I3]: the library's per-member signer warnings (`create_plan`), then one real registration on each chosen device of the member step 9 will hand out (computed now with `current`), named by `registration_name`, counting Jade registrations already recorded for other setups, and an address shown on the device compared with the library's. A refusal returns to step 1 or 2 with the device's reason. **Mint** is disabled until every seed made in the creator's sitting shows "plate verified" in the record; the disabled reason names the letters still missing ("Seed C has no verified plate yet: run a sitting for seed C") [B3-C2]. The online mint uses the Fingerprints TLV (*default*), so mr's "typed, not checked" letter lines become "checked in the closing sitting" [A3-I3]. Then the library mints the card and the set's mk1 strings and shows the set id. |
| 5 | Plate plan | The kits from `build_kits` (one kit rule, mr1 §1a; heir card modes, §9). The extra mk1 plates (mandatory when the creator lists every seed; none for seats the card keys) appear attached to the ms1 plate the library names, or, on a one-seed card, as a place of their own with mr's label; never as a separate kit [A2-M3]. Each ms1 plate carries its letter label (Q33) and shows "engraved and verified in the sitting" or "engraved by <holder>". "Kept at" is optional free text with the hint "use a code only you understand". A running total. |
| 6 | Engrave and verify | A queue of the public plates (the card and the mk1 plates; ms1 plates were done in the sitting). Each plate is engraved, then read back by typing what the steel says (camera read-back is later). Checks per kind: checksum, and the key or card it must equal. Advance only when every check passes. Failure table: engraver disconnect, jam or power loss; read-back mismatch. The step ends with `verify_set` with keys only, the online part of the closing checks; a failure maps the library's failing seats and plates to an action: "re-engrave plate X (destroy the old one)" or "back to step 4: the card is wrong" [B2-I6]. Kit sheets: the library's closing checklist and kit notes, printable per kit (§10.4). |
| 7 | Closing sitting | The online app exports the closing plan and waits; the sitting runs as §4.6.5 says, with the card and mk1 plates typed from the steel and the seeds read from their ms1 plates. Back online, the app takes the typed digest and imports the closing record. A failure maps to the same actions as step 6. A sealed kit is sealed only after this pass; its kit sheet carries the seat-check lines [A2-M12]. A kit whose seed is held by its holder gets a checklist item the holder attests to: their own run at their kit, which names their ms1 plate as engraved and read back [B3-C2]. |
| 8 | Register signers | A grid of signer × member. Guided registers the member step 9 will hand out (already done in step 4, adopted here, not repeated); Advanced may add members and slots [A-M5, B2-I3]. Names from `registration_name`. The compare-on-device prompt and file deletion (§4.3). A refusal shows the device's text, offers another signer model, and states that no address is offered until a quorum is registered. |
| 9 | First address | The library's `current` at the setup's lead picks the epoch (slot 0); the index store and `index_check` pick the index. The address is shown on a signer first; the on-screen text and Copy unlock after the user confirms the two match [B2-M6]. Both limits in words, with every duration from the library: "No non-quorum path can spend before block H (about Mon YYYY); heir 1 can spend this deposit <library duration> after it confirms: write that date on your deadline sheet" [B2-C1, A3-N4]. A copied address is excluded from clipboard history and cleared after 60 seconds. The calendar export (§11) is offered here. Spending-wallet tab: its first BIP 86 address and the hot-balance ceiling (§7). |

### 8.1 Gating [B-C4, B3-C2]

- Step 4 mints only when every seed made in the creator's sitting has a verified ms1
  plate in an imported, digest-confirmed seed record.
- Step 5 opens only after step 4 has minted the card.
- Step 7 opens only when every plate engraved online is verified and step 6's
  `verify_set` passes.
- Step 8 opens only when the closing record passes and every closing-checklist item
  before registration is ticked (items needing seeds by the closing record only).
- Kits whose seed is held by a holder do not block step 8; their attested run gates
  step 9, following mr's checklist ("before the first deposit") [B2-I2].
- Step 9 offers an address only for a member registered on a quorum of signers, and
  only after the device check above.
- A disabled "Continue" always shows its reason in text. There is no "continue
  without verifying".

### 8.2 Resume, edit and abandon [B-I16, B2-I6, A2-M8, B3-I12, B3-I14]

- Every step can be revisited. A change after the first plate is engraved shows the
  plates `plates_to_destroy` names, and the user confirms before going on. An ms1 plate
  depends only on its seed; mk1 plates on their seat's key (seed, passphrase, seat,
  round) and on the card's (0, 0) stub, so a change of preset, template, epoch-0 lock or
  slot-0 row invalidates every mk1 plate; the card depends on everything. The library
  returns the list; the UI does not compute it [A3-I4].
- The same call returns which seeds need a new seed sitting (a change of seats, rounds,
  letters, a passphrase, the hot-child inputs or the network): "seeds A and C need a new
  sitting". The change bumps the draft revision, so an old record is refused [B3-I14].
- A pre-flight or step-8 registration the change invalidates is listed for deletion on
  its device, with a per-device guide.
- Crash or quit: the online app holds no cold secret, so it resumes at its last step,
  treating an interrupted engraving as spoiled. A sitting that stopped early follows
  §4.6.3's resume check.
- **Abandon** is refused while any member or the hot wallet has a balance or history,
  until the user sweeps. Otherwise it discards the hot seed if one was entered and lists
  every copy outside the app, each with a guide: plates engraved for this draft
  (`plates_to_destroy` over "this draft to nothing"), never an ms1 plate whose letter
  another setup, bundle entry or profile uses ("keep plate <L>: it serves <setup
  code>"); seeds loaded onto signers (wipe unless another setup uses them); kits, cards
  and mk1 plates already handed to holders, and holders' registrations; the plan and
  record files on the drive; any paper copy of the hot words; device registrations to
  delete; printed kit sheets to shred; calendar events to remove; the Core watch wallet
  to unload.

## 9. Heir privacy (ruling 2026-10-04) [A2-I1]

Anyone who can recover alone can see every coin, since each address commits to every
key, and loose mk1 plates plus a guessable preset template would let an heir find every
address. So the choice is when an heir gets what reveals the set. Per heir:

- **Sealed** (default): a tamper-evident bag in the heir's kit holds what reveals the
  set (the card, the kit's mk1 plates and the re-mint sheet); the heir's ms1 plate and
  notes stay outside. The heir can recover alone; opening the bag early leaves a
  trace. The heir checks their seed against the "seat check:" lines on their kit
  sheet. A bag does not stop an offline passphrase test, so for a passphrase seed the
  bag and the seat-check lines are stored apart from that ms1 plate.
- **Executor holds:** the heir's kit holds their ms1 plate and a note naming the
  executor. The executor is mr1's **helper** role: the card and one mk1 plate per
  seat, no seed. The executor can see every coin.
- **Open:** the kit as mr1's one kit rule makes it.

Exact kit contents are the mr1 spec's (§5c "Heir card modes", being folded by the spec
thread) and come from `build_kits`; this section only names the modes. A cryptographic
split of the card (K-of-N shares) is a possible v0.2 item.

## 10. Secrets and safety

### 10.1 Secret handling [B-C3, B2-I7]

Secrets are seeds, BIP-39 passphrases, the hot child's words and ms1 plate strings.
Cold ones exist only in offline sittings; the online app holds only the hot seed
(§4.6). The rules below apply to both, except where a rule names the sitting.

- Secrets live in zeroizing, memory-locked buffers. Core dumps and crash reporting are
  disabled while any secret is held.
- Secret screens exclude the window from capture (Windows display affinity, macOS
  sharing type none). Linux cannot, so the screen says so.
- Secret widgets are left out of the accessibility tree unless the user turns that on
  for the screen, with a warning that other programs can read it.
- Secret fields disable spellcheck, autocomplete and IME learning; passphrase fields
  are masked.
- Camera frames (when camera read-back arrives) are never written to disk and are
  dropped after decoding.
- **Network check, not a claim**: a sitting refuses to run while the network is up, as
  §4.6.2 defines it. The online app shows the hot seed's words only on an
  explicit "show my spending wallet's words" screen, which warns that this computer
  is online.
- A secret leaves a sitting only by: the engraver channel (§4.4), the user loading a
  seed onto a signer, and the hot child's display, from which, on one computer, the
  user may copy the hot words to paper that is destroyed after use (§4.6.4) [B3-I9].
  The hot seed leaves the online app only by that words screen. Never the clipboard, a
  file, a print or a screenshot; sitting records are public by construction and
  encoded canonically (§4.6.2).

### 10.2 Guardrails [A-I8]

- Every mr guardrail is shown with mr's text. A member is **open** when one of its
  paths opens within the short-delay threshold of the tip while slot 0's does not, or
  earlier than slot 0's by more than the threshold. Handing out its address needs an
  explicit confirmation in Advanced, showing which keys can spend and when. A clamped
  lock needs its own confirmation.
- Refusals with no override in mr have none here: an heir kit that spends today, a hot
  letter on a cold seat, a repeated placeholder, among others.
- Amounts and dates are never invented: without a usable node the app shows §4.2's
  states instead.

### 10.3 Local state [B-C3, B-I12, B2-I8, B2-M11]

- Everything the app stores (draft setups, names, "Kept at", RPC credentials, node,
  registration and index records) is one file per profile, encrypted under a
  passphrase the user types (Argon2id, then an AEAD). It lives in a non-synced
  application-data folder, marked for exclusion from Time Machine and File History,
  with the exclusion checked at each start. The plan sets the KDF parameters, the
  passphrase strength floor and the auto-lock timeout.
- The passphrase screen says: "Forgetting this passphrase loses names, places and
  records here, never funds: your plates restore every setup, and your spending wallet
  comes back from seed <L>'s plate through a sitting." [B3-M6]
- **Cold seeds are never stored** by either mode. Between sittings a seed lives only on
  its signer (Brian, "Signer-held only", 2026-10-04 22:31) or its verified ms1 plate;
  heir seeds follow §4.6.3 rule 7 (*pending*). The hot seed is the one
  secret in the profile file. Because that file sits on an online computer, the hot
  wallet should hold only small amounts, and the dashboard says so beside its balance.

### 10.4 Printed and exported pages [B2-M10, B2-I10]

Every printed or exported page (kit sheets, Recovery manual pages, deadline sheets,
calendar files) carries no names, no "Kept at" and no secret values: a passphrase or
PIN is named as existing, never written. Print preview warns that print spools may keep
copies.

## 11. Recovery manual and reminders [B-I11, B-I8, B2-C1, B2-I10]

- **Recovery manual** (sidebar), per setup: what each kit holds and can or cannot
  restore (mr1 §1a); which secrets are on no plate; every deadline; the mr1 §7a spend,
  sweep and move commands filled in for this setup, with mr epoch numbers.
- **Reminders.** The app cannot remind anyone while closed, so it exports reminders:
  - At step 9, a calendar file (`.ics`) with an event at each epoch deadline minus the
    lead and another at the deadline itself, plus, for setups with a relative-lock
    path, a **recurring check-in** every (shortest relative wait minus the lead):
    "If you deposited to <code> since your last check, open Refugium or refresh those
    coins."
  - When the app first sees a deposit confirm on a member with a relative-lock path,
    D-2 shows "Add this deposit's deadline to your calendar", offering a fresh `.ics`
    and a printable line. It stays until the user does one or dismisses it with a
    typed confirmation.
  - A printed deadline sheet with the same dates.
  - Event fields: a neutral title the user chooses (*default* "Refugium check" may be
    renamed to anything), the date, and in the description only the height and the
    action, with a setup code the user chose. Never amounts, names, addresses, txids,
    the word "bitcoin" or "Kept at". The export screen warns that calendar services
    read event text.
  - No screen promises "Refugium will remind you" unless the user made one of these.

## 12. Several setups, and reopening a setup [B-I10, B2-I9]

- "New setup" starts from the existing bundle. When every signing seed is already on
  a signer and its letter is recorded, keys come from the signers at the new seats'
  paths and no seed sitting is needed (unless a new seed, a seed on no signer, or a
  new hot child is); otherwise a seed sitting reads seeds from their ms1 plates. The
  closing sitting (step 7) is always needed: it is mr's check of the new card against
  the seeds. With one shared hot child (*pending*), a new setup reuses it by mr's
  `--hot-on`. Step 5 shows only the new plates needed
  (the new card and its mk1 plates). The bundle list on the card names sibling cards.
- **Open a setup from its plates** (v1, watch-only): the `mr1` card strings plus the
  seats' keys from mk1 plates or the card (public data only, no seed). It rebuilds the
  deadlines, the watch wallet and the dashboard; D-5 reads "unknown, re-check your
  signers". This is how a user returns after losing the computer or the app passphrase.
- Moving a set to new keys (successor sets) follows mr1's rotation draft and is later.

## 13. Later (not in this spec)

Recovery journey for heirs (spending from plates, using the offline sitting to read
ms1 plates); QR transfer between sitting and online app; a guided move-coins flow; the travel
presign flow; upgrading an existing md1 wallet; camera read-back of plates; light theme;
mobile app.

## 14. Open questions and prerequisites

1. GUI framework (framework thread; Slint spike recommended).
2. (closed) Hot seed source: the sitting's BIP-85 child (Brian, 2026-10-04 22:34,
   "Child from sitting"). A fresh seed would have been outside mr1's hot wallet
   (`--hot-seed` was removed; the hot seed is always a BIP-85 child) [B3-M1, A3-M7].
3. Jade PIN server (§4.3), with the QR-only costs stated.
4. SeedHammer channel per plate kind (§4.4).
5. Prerequisites before Create can finish: M0 (§4.1), the `mr1` port in the
   SeedHammer fork (§4.4), item 7 for any setup with a spending wallet, the Refugium
   Sitting live image (§4.6.2), and for mainnet the Refugium purpose number (Q35)
   [B3-I15, A3-M6].
6. Whether a keyed card (Pubkeys TLV) could replace most mk1 plates in kits, to cut
   the plate count (about 63 for the 3-of-5 preset). A format question for the spec
   thread.
7. (mr1 spec thread, told 2026-10-04) Minting from public records. Every other seat
   already mints seed-free (`--keys` with letters from `--seat-map` or `--word1`), with
   the losses §4.1 lists moved to the sittings. Only `--hot-child` needs the parent
   seed today. The online app needs `create` to take the child's public record from a
   sitting instead. A child read from a signer's BIP-85 menu (§4.6.4) costs checks:
   mr's search needs each candidate child's letter, so the user may read several
   indexes, and sibling cards' child entries cannot be confirmed; route 1 therefore
   uses the index the sitting already found [A3-M8].
8. Whether the SeedHammer fork can encode ms1 plates on the device from typed words,
   which would let a seed made on a signer skip the sitting for engraving.
9. (Brian, decision cards) Heir seeds whose sitting stops before their plate is
   verified (§4.6.3 rule 7), and one shared hot child versus one per setup (§4.6.1).
10. (mr1 spec thread) "Made here" seeds: the app generates seeds, which mr1 says `mr`
    never does. Whether mr1 should bless the app's method or leave it app-only
    [A3-I6].
11. (mr1 spec thread) `verify` with passphrases: the closing sitting needs the
    library's verify to take a passphrase, which the build's `mr verify` does not yet.
