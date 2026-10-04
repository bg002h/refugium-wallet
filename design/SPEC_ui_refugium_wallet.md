# SPEC — Refugium Wallet desktop UI (`mr-gui`)

> **Status: DRAFT 2 (2026-10-04).** Draft 1 (9fafadd) came from the UI brainstorm
> with Brian. Draft 2 folds review round R1: `design/agent-reports/UI-R1-A-facts.md`
> (1 C / 14 I) and `UI-R1-B-ux-safety.md` (4 C / 18 I). Finding ids are cited inline
> as [A-I3], [B-C1] and so on. Not yet re-reviewed.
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

## 2. Product decisions

| # | Decision |
|---|---|
| D1 | Desktop first. One codebase for Linux, macOS and Windows. |
| D2 | Deterministic (reproducible) builds on all three platforms. |
| D3 | Linux ships distro-independent binaries. Packaging is the framework thread's (*pending*: its recommendation is tarball + AppImage, a .deb for udev rules, Flathub later, no Snap) [A-N3, B-M10]. |
| D4 | Mobile later, as a separate app. |
| D5 | The creator is the first user, and Create is the first journey. No users exist until v1.0.1 is published. |
| D6 | Every flow has a guided wizard, with Advanced and Manual options. |
| D7 | A dashboard is required (§7). |
| D8 | Binary and crate **`mr-gui`**, matching the `m*-cli` pattern. Display name **Refugium**. |
| D9 | Epochs are shown as Roman numerals, echoing the logo's clock face. Mapping to mr's epoch numbers: *pending* (§5.4). |
| D10 | Dark theme first; a light theme later. |
| D11 | Heir cards are **sealed** in the heir's kit by default (§9). |
| D12 | Wizard steps are numbered 1 to 8 in Arabic numerals, so they never read as epochs [A-I9]. |

## 3. Naming and repository

- Binary and crate: `mr-gui`. Window and menu title: "Refugium". Tagline: "Timelocked
  cold storage".
- Repository: `bg002h/refugium-wallet`, private.

## 4. Architecture

### 4.1 Library boundary [A-I1, B-I15]

`mr-gui` links `md-codec`, `mr-codec`, `mk-codec` and `ms-codec`. It never shells out
to a CLI and never re-implements anything the mr1 spec defines: template walking,
presets, admission, roles and kits, seat maps and letters, guardrails, member
derivation, plate encoding, verify, the closing checklist, `current` and every text
the mr1 spec fixes. If the GUI needs something no library has, a library grows it
first, so `mr` and `mr-gui` cannot disagree.

**Prerequisite milestone (M0).** About 16k lines of `create` orchestration live in the
`mr-cli` binary today (`crates/mr-cli/src/create.rs` and `create/*`): the presets, the
role table, seat-map parsing, the same-seed quorum guardrail, the unnamed-seed
refusals, the cross-card hot/cold check and the hot-child run. M0 moves them into
`mr-codec` (or a new library crate) with `mr-cli` rebuilt on top, before GUI work
starts. The API the GUI needs, at least:

| Function | Purpose |
|---|---|
| `create_plan` | Validate a draft setup and return refusals, warnings and notes with mr's texts |
| `build_kits` | Kit contents per role, extra-plate placement and labels |
| `closing_checklist` | The ordered checklist and kit notes |
| `verify_set`, `verify_plate` | Set-level `mr verify` and per-plate checks |
| `current` | Absolute-lock epoch choice, plus per-path relative-lock waits |
| `handout` | The next unused address index for a member |
| `registration_name` | A device-legal, unique wallet name per member and device model |
| `lettered_seed` | Make a seed with a chosen word 1 (§8 step 3) |

New code that is not about the format (Core RPC, PSBTs, signer transport, the watch
wallet, encrypted local state) goes in GUI-free crates of this repo, never in
`mr-gui` itself, so it can be tested without a window.

### 4.2 Network and node [B-I7, A-I2]

- **Bitcoin networks.** Create offers mainnet, signet, testnet and regtest (Advanced).
  While the Refugium purpose number is provisional (mr1 §9 Q35), `mr-codec` refuses to
  mint on mainnet (`Error::MainnetUntilPr`), and the app says so on step 1 rather than
  hiding mainnet. A non-mainnet app shows a persistent coloured band naming the
  network, and amounts read "sBTC" or "tBTC", never "BTC".
- **One node.** The only network peer is the user's own Bitcoin Core node over RPC.
  Allowed: a local socket or `127.0.0.1`. A remote node is allowed only over Tor or an
  SSH tunnel, after the user acknowledges that its operator learns every address of
  the setup. Cookie authentication by default; a stored password is kept in the
  encrypted local state (§10.3). No other server, no telemetry, no auto-update.
- **Data source** (*default*). A watch-only descriptor wallet in Core holds every
  member of each setup inside its horizon. Its cost is stated on screen once: the
  node's wallet file then holds every xpub of the setup. History needs it;
  `scantxoutset` is used only for recovery scans.
- **Node states** the app must show, each with its own text and no balances: not
  reachable; wrong credentials; wrong network for this setup; initial block download
  or headers ahead of blocks; tip older than 2 hours; pruned below the setup's birth
  height; wallets disabled; rescan in progress (with progress). "Synced" means none
  of these.
- **No node at all.** The dashboard still shows every stored deadline height with its
  estimated date, labelled "estimated, no node", and never an amount.

### 4.3 Signers [A-I10, B-I5]

- **Coldcard** (Mk4, Mk5, Q) requires **EDGE** firmware (6.4.0X or later) for
  miniscript; release firmware refuses. **Jade** signs `wsh()` only (no tap leaves),
  holds at most 16 registrations in total, and allows at most 15 keys, a 512-byte
  template and depth 12. Other devices are later.
- **Jade PIN server**: Jade needs a PIN server reached over the network, which
  conflicts with §4.2. *Pending*: self-hosted PIN server, the app as relay, or Jade in
  QR mode only.
- **Signing by name.** Coldcard picks the first registered wallet whose key origins
  match on every route (USB, microSD, NFC, QR). So the app signs each PSBT either over
  USB with `stxn` carrying the member's wallet name, or tells the user to start from
  that member's wallet menu. One PSBT per member, never one spanning members.
- **Wallet names** come from `registration_name`: printable ASCII, no `.`, at most 15
  characters on Jade and 30 on Coldcard, unique per member, for example
  `FamVault-e3s0`. Never "Family vault · III".
- **Keys** at the Refugium path `m/Pr'/coin'/(32r+i)'` come over USB only; neither
  device has an air-gapped menu route for that path. Channels: Coldcard Mk4/Mk5 USB
  and microSD; Coldcard Q adds QR; Jade USB and QR (no SD slot).
- **Trust on a later host.** Every registration screen tells the user to compare the
  fingerprints and keys the device shows with the setup's plate data before
  approving. After an SD-card registration, the app tells the user to delete the file
  from the card.

### 4.4 SeedHammer [B-I3, A-I14]

- The engraver receives each plate's string by one named channel per plate kind
  (*pending*: QR shown on this screen for the engraver's camera, or typed on the
  engraver). The app shows a secret string only on that channel's screen, only while
  that plate is being sent, and never anywhere else.
- **Blocker:** engraving the `mr1` card needs the `mr1` port in the SeedHammer fork,
  which does not exist yet. Until it does, the card is engraved by a route the mr1
  spec documents, and step 6 says so.

### 4.5 Framework

The thread "App framework and reproducible builds" owns the framework and the build
pipeline (`desktop-app/RECOMMENDATION.md`). Its recommendation, *pending* Brian's
decision, is Slint (pure Rust) confirmed by a spike, with one Nix flake cross-building
all three platforms. This spec is framework-neutral: the mockups are HTML, and nothing
here needs a web engine.

## 5. Visual language

Approved by Brian on the first mockup ("perfect", 2026-10-04). Measured to WCAG 2.2 AA
[B-N3].

### 5.1 Colour (dark theme)

| Token | Value | Use |
|---|---|---|
| `ground` | `#050B17` | Window background, soft radial glow `#0F2A4D` at the top |
| `panel` | `#0B1628` | Cards and sections |
| `panel-raised` | `#12284A` | Selected card, current step |
| `line` | `#16294A` / `#1C3354` | Decorative dividers only |
| `control-edge` | `#4A6A95` | Borders of inputs, toggles, empty cells: at least 3:1 on `panel` [B-M1] |
| `text` | `#E8F3FF` | Body text (17.5:1 on `ground`) |
| `text-muted` | `#8FA8C8` / `#B7CBE4` | Secondary text (7.4:1 and 10.9:1 on `panel`) |
| `frost` | `#CFE9FF` | Primary buttons, dark text `#05213F` |
| `ice` | `#7CC4FF` / `#9DD3FF` | Accents, links, focus ring, "funded" |
| `amber` | `#F2B35B` | **Only** for things that need the user to act |
| `heir` | *default* `#C9B6F2` | Heir role tiles and the sealed-card outline (not an action) |

Amber and ice have almost the same luminance (1.02:1) [A-M7, B-I13], so colour never
carries a state alone: every amber state also has an icon (a clock or warning glyph)
and, on bars, a hatched fill. Heir tiles and the sealed card use the `heir` token,
never amber [A-M6].

### 5.2 Type

Cinzel (display headings and every epoch numeral), IBM Plex Sans (body), IBM Plex Mono
(amounts, heights, addresses, plate strings). All three are OFL fonts, bundled in the
binary so builds stay reproducible and offline. Cinzel has no lowercase: headings render
as small caps by design [B-N1]. Minimum sizes: 14 px body, 12 px tags [B-M2].

### 5.3 Motifs

- **Epoch columns:** a numeral, a bar for funds held, the next date any path opens, and
  a status tag with icon (§7).
- **Seed letters:** a square tile with the letter in Cinzel and, beside it, the first
  and last words of its BIP-39 block [A-M1]; the letter is never derived from word 1's
  initial. Owner and co-signer tiles use an ice border, heir tiles the `heir` token,
  the spending wallet a dashed border.
- **Plates:** steel tiles in three tints: `mr1` silver, `ms1` warm brass (a secret),
  `mk1` cool blue (public). A sealed card gets a dashed `heir` outline and a SEALED tag.

### 5.4 Numbers, dates and epochs [A-I9, A-M4, B-I14, B-M11]

- Every date, duration and block-to-time conversion comes from the library, with mr's
  rules (dates at 9 minutes per block, durations rounded down in the "after N days"
  family). The height is shown beside every date. The UI never converts blocks to time
  itself.
- Dates read "about Mon YYYY" in UTC, English month names in v1.
- Amounts always show 8 decimals with "." as separator, whatever the locale.
- **Epoch mapping** (*pending*, decision card): recommended, epoch 0 is named
  **Origin** and drawn with the shield glyph, and numeral n is mr epoch n, so the app
  always agrees with plates, kit notes and heir commands. Wherever a command is shown,
  the mr epoch number is printed beside the numeral. Numerals above XXXIX switch to
  Arabic numbers.
- Every numeral has an accessible name ("Epoch 3") [B-M3].

### 5.5 Accessibility

Text at 4.5:1 or better and controls at 3:1; targets of at least 44 px; full keyboard
operation with a visible focus ring; real buttons, inputs and labels; screen-reader
names for every icon-only control. Secret widgets are the one exception (§10.1).

## 6. Navigation

A left sidebar: Overview, Epochs, Setups, Plates & kits, Signers, Recovery manual. The
footer shows the node state (§4.2), the network band when not mainnet, and "Keys stay
on your signers" [B-M9]. On a narrow window the sidebar and the wizard's step rail stack
above the content [B-N2].

## 7. Dashboard

- **D-1 Balances:** total; each setup with its shape and funded-member count; the
  spending wallet (watched by xpub only, §8 step 3).
- **D-2 Next action banner** (amber), the earliest of [A-C1, B-C2]:
  - an epoch whose absolute lock opens inside the lead time (`current` semantics);
  - any UTXO whose relative-lock path (`older()`) opens inside the lead time, counted
    from that UTXO's own confirmation height ("Heir 1 can spend 0.30000000 sBTC of
    Epoch 3 from block H, about Mon YYYY: refresh these coins before then");
  - an unverified plate the user holds, or a signer gap (D-5).

  The banner never says "nothing to do" while any of these is inside the lead.
- **D-3 Epoch horizon** per setup: one column per epoch in the horizon. A column's
  date is the earliest moment any non-owner path can spend any of its coins, absolute
  or relative. Selecting a column lists each spending path in words with its own
  opening ("Heir 2 alone: from block H"; "Heir 1 alone: about 410 days after each
  deposit, earliest block H").
- **D-4 Plates:** only the plates the user holds are tracked for verification. Plates
  in other people's kits show "verified at creation, held by <kit>" in a neutral
  style. The app never asks anyone to open a sealed card to check it [B-I17].
- **D-5 Signers:** registrations as recorded by this app (devices do not report
  them). A gap is a member that fewer signers than its owner-path quorum have
  registered [B-I5].
- **Lead time** (*default*): 180 days, editable per setup; never below mr's
  `--min-lead` floor [B-I8, A-M3].
- **Move coins.** "Plan the move" opens the Recovery manual page for that setup's
  manual move procedure (mr1 §7a), with the library's commands filled in. A guided
  move flow is later (§13) [B-I9].

## 8. Create wizard

A header switch picks the detail level: **Guided** (default), **Advanced** (adds the
numbers and the slot table) and **Manual** (write your own template; the library checks
admission). Every plate list, count, kit, refusal, warning and note comes from the
library (§4.1); the UI never composes them.

| Step | Screen | Must |
|---|---|---|
| 1 | Setup | Network (§4.2). A preset (`owner-heir`, `2of3-heir`, `3of5-2heirs`, each `wsh` by default or `-tr` in Advanced with "Jade cannot sign tap leaves") or Manual. Every preset's heir deadline is `after(1,260,000)` at epoch 0, moving by Δ (default 65,536 blocks, about 409 days) each epoch; `3of5-2heirs` adds heir 1's `older(65535)`, about 410 days after each deposit [A-I3, A-N1]. The slot table: Guided uses `none`; Advanced offers `classic` (with `--reorder-slot` where mr requires it) or edited rows. Show mr's preset privacy note. No plate count yet. |
| 2 | People and roles | One participant per row: role (creator, co-signer, heir, helper, shown as "executor" with mr's role named), the letters their kit holds, a name kept only on this computer. Each heir's card mode (§9). The spending wallet is a toggle, not a seat: "a cheap spending wallet from a BIP-85 child of seed <L>", parent chosen under mr's parent rules; a hot seat in the template only in Advanced or Manual and only where the hot-seat test passes [A-I6]. The sibling question: list every other mr1 or md1 card on these paths, or attest there are none [A-I11]. |
| 3 | Seeds | Per seat: choose a free letter (distinct across every seed one person will hold together) and word 1 from its block. Then one of: **made here** (`lettered_seed`: 24 words, word 1 fixed, at least 128 random bits from the OS CSPRNG; optional dice are hashed into the CSPRNG output and never set word 1); **made on the signer** (a per-device guide: enter word 1 and 22 random words, let the device finish word 24, with mr1's throwaway-seed warning; Specter DIY and Krux can do it directly); **existing seed** (typed, or from its ms1 plate). A 12-word seed is refused unless its holder confirms word 1 was not chosen (mr's `--accept-12-word` text); a chosen letter needs 24 words; a 12-word hot child is exempt [A-I4, A-I5, B-I2]. A BIP-39 passphrase per seed, with mr's storage-separation rules and kit notes [B-I6]. Generated seeds are English; an existing non-English seed shows mr's consent text [A-N4, B-M8]. The hot child: derived with mr's history input (first child, retire, or newest sibling card) and index shown; its words are shown once for loading into an external hot wallet and are never stored [B-I18]. Every seed made here is then loaded onto its signer by the user, with a per-device guide [B-I4]. |
| 4 | Keys and check | Export each cold seat's xpub at its Refugium path over USB; check its fingerprint and letter against step 3 [A-I11]. Pre-flight: register member (0, 0) slot 0 on each chosen signer (or check it with `md-signer-compat`), and check Coldcard EDGE and the Jade limits, before any plate exists [B-I4]. Then the library mints the card and shows the set id. |
| 5 | Plate plan | The kits from `build_kits`: each kit holds the ms1 plates of the letters its role lists, the card, and one mk1 plate for every other seat (mr1 §1a) [B-C1]. The extra mk1 plates (mandatory when the creator lists every seed; none for seats the card keys) appear attached to the creator's ms1 plate they are stored with, with mr's labels, never as a separate kit [A-I7, B-I1]. Each ms1 plate carries its letter label (Q33) [A-M8]. "Kept at" is optional free text with the hint "use a code only you understand" [B-I12]. A running total. |
| 6 | Engrave and verify | A queue. Each plate is engraved, then read back by typing what the steel says (camera read-back is later) [A-M8]. Checks per kind: checksum, letter, and for ms1 the fingerprint and seat xpub (never "same seed" for a signer-made seed). The expected string is never shown during read-back [B-C3]. Advance only when every check passes. Failure table: engraver disconnect, jam or power loss; read-back mismatch; wrong letter. A failed or spoiled ms1 plate is a live secret: the user must confirm it was destroyed ("deform or grind it; it holds seed <L>") before the next attempt [B-I3]. The step ends with the set-level `verify_set` over every seat's plate or record, the extra-plate rehearsal per seed, and a verify run per kit [A-I12]. Kit sheets: the library's closing checklist and kit notes, printable per kit, with no names or "Kept at" [B-I6]. |
| 7 | Register signers | A grid of signer × member (slot 0 by default; Advanced adds slots) [A-M5]. Names from `registration_name`. The compare-on-device prompt and SD-file deletion (§4.3). |
| 8 | First address | The library's `current` with the setup's lead time picks the epoch (slot 0) and `handout` the index [B-M5]. Show both limits in words: "No other path can spend before block H (about Mon YYYY); heir 1 can spend this deposit about 410 days after it confirms" [A-M3, B-C2]. "Show on signer" comes before "Copy"; a copied address is excluded from clipboard history and cleared after 60 seconds [B-M4]. Spending-wallet tab: the four first addresses (BIP 86, 84, 49, 44, account 0), and the user confirms which one their hot wallet shows before any deposit [A-I6]. |

### 8.1 Gating [B-C4]

- Step 5 opens only after step 4 has minted the card.
- Step 7 opens only when every plate is verified, `verify_set` passes, every extra-plate
  rehearsal and kit verify passes, and every closing-checklist item before
  registration is ticked.
- Step 8 offers an address only for a member registered on enough signers for the
  owner path, and only after the first "Show on signer" is confirmed.
- A disabled "Continue" always shows its reason in text. There is no "continue
  without verifying".

### 8.2 Resume, edit and abandon [B-I16]

- Every step can be revisited. Any change to the template, roles, seats or seeds after
  the first plate is engraved invalidates the plates: the app lists the plates to
  destroy, and the user confirms before going on.
- A crash or quit in step 6 resumes at the first plate not yet verified; a plate whose
  engraving was interrupted is treated as spoiled.
- Abandon discards secrets (§10.3), lists any engraved plates to destroy, and keeps
  nothing.

## 9. Heir privacy (ruling 2026-10-04)

Anyone who can recover alone can see every coin, since each address commits to every
key. So the choice is when an heir gets the card, not what is on it. Per heir:

- **Sealed** (default): the card sits in the heir's kit inside a tamper-evident
  envelope. The heir can recover alone; opening it early leaves a trace. A seal does
  not stop an offline passphrase test, so mr's kit note applies and the envelope is
  stored apart from the heir's ms1 plate [A-M9].
- **Executor holds:** the heir's kit holds their ms1 plate and the mk1 plates, but no
  card. The executor is mr1's **helper** role: the card and one mk1 plate per seat, no
  seed. The executor can see every coin [A-M2, B-M6].
- **Open:** the card sits in the heir's kit as is.

Co-signer kits are unchanged. The kit rules belong to the mr1 spec; the spec thread
folds this ruling next, and `build_kits` changes with it. A cryptographic split of the
card (K-of-N shares) is a possible v0.2 item.

## 10. Secrets and safety

### 10.1 Secret handling [B-C3]

- Secrets live in zeroizing, memory-locked buffers. Core dumps and crash reporting are
  disabled while any secret is held.
- Secret screens exclude the window from capture (Windows display affinity, macOS
  sharing type none). Linux cannot, so the screen says so.
- Secret widgets are left out of the accessibility tree unless the user turns that on
  for the screen, with a warning that other programs can read it.
- Secret fields disable spellcheck, autocomplete and IME learning.
- Camera frames (when camera read-back arrives) are never written to disk and are
  dropped after decoding.
- **Network check, not a claim** [A-M10]: before showing any secret, the app pauses
  Core RPC and checks for a non-loopback network interface. If one is up, it says so
  and asks the user to disconnect, or to continue knowingly. It never claims the
  network is off.
- A secret leaves the app only by: the engraver channel (§4.4), the user loading a
  seed onto a signer, and the hot child's one-time display. Never the clipboard, a
  file, a print or a screenshot [A-I14].

### 10.2 Guardrails [A-I8]

- Every mr guardrail is shown with mr's text. A member is **open** when one of its
  paths opens within the short-delay threshold of the tip while slot 0's does not, or
  earlier than slot 0's by more than the threshold. Handing out its address needs an
  explicit confirmation in Advanced, showing which keys can spend and when (often not
  an heir's). A clamped lock needs its own confirmation.
- Refusals with no override in mr have none here: an heir kit that spends today, a hot
  letter on a cold seat, a repeated placeholder, among others.
- Amounts and dates are never invented: without a usable node the app shows §4.2's
  states instead.

### 10.3 Local state [B-C3, B-I12]

- Everything the app stores (draft setups, names, "Kept at", RPC credentials, node and
  registration records) is one file encrypted under a passphrase the user types
  (Argon2id, then an AEAD). Never plain config; never in logs or crash reports.
- **Seeds between sittings** (*pending*, decision card): recommended, seeds made or
  typed in step 3 are kept in the encrypted file so engraving can span sittings, and
  are deleted when step 6's checks pass; the screen says deleting a file is not secure
  erasure on an SSD. The alternative keeps seeds only in memory, so steps 3 to 6 must
  finish in one sitting.

## 11. Recovery manual and reminders [B-I11, B-I8]

- **Recovery manual** (sidebar), per setup: what each kit holds and can or cannot
  restore (mr1 §1a); secrets on no plate (passphrases, PINs); every deadline; the mr1
  §7a spend, sweep and move commands filled in for this setup, with mr epoch numbers.
  Pages meant for printing carry no names and no "Kept at". Print preview warns that
  print spools may keep copies.
- **Reminders**: the app cannot remind anyone while closed. It offers an `.ics`
  calendar export of every deadline minus the lead (epoch deadlines, and each deposit's
  relative-lock opening), and a printed deadline sheet. No screen promises "Refugium
  will remind you" unless the user made one of these.

## 12. Several setups [B-I10]

"New setup" starts from the existing bundle: seeds come from the user's existing ms1
plates by letter, and step 5 shows only the new plates needed (the new card and its mk1
plates). The bundle list on the card names sibling cards. Moving a set to new keys
(successor sets) follows mr1's rotation draft and is later.

## 13. Later (not in this spec)

Recovery journey (heir mode that opens with only plates); a guided move-coins flow;
the travel presign flow; upgrading an existing md1 wallet; camera read-back of plates;
light theme; mobile app.

## 14. Open questions

1. GUI framework (framework thread; Slint spike recommended).
2. Seeds between sittings (§10.3, decision card).
3. Epoch numeral mapping (§5.4, decision card).
4. Jade PIN server (§4.3).
5. SeedHammer channel per plate kind, and the `mr1` port in the fork (§4.4).
6. Whether a keyed card (Pubkeys TLV) could replace most mk1 plates in kits, to cut
   the plate count (about 63 for the 3-of-5 preset). A format question for the spec
   thread.
