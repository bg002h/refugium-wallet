# SPEC — Refugium Wallet desktop UI (`mr-gui`)

> **Status: DRAFT from the 2026-10-04 UI brainstorm with Brian. Not reviewed.**
> Every decision below was made by Brian in that brainstorm unless marked *open*.
> Mockups: https://claude.ai/artifact/QxUR3e8JftLsjoyyL2pE74 (sample data only).
> Logo concept: `design/assets/refugium-logo-concept.png`.
> Process: this spec, then a review loop to 0 Critical / 0 Important, then a plan, then code.

## 1. Goal

A desktop wallet that turns the `mr1` wallet-set format into something a person can
set up once and trust for decades. Users transact maybe once a decade, so the app has
two faces:

- a **dashboard** that shows where every coin rests (cold wallet sets and a cheap
  spending wallet) and which epochs inside the horizon are funded; and
- a **recovery manual that happens to be software**: every screen says what you hold,
  what it unlocks and when, and what to do next.

One bundle (1 `mr1` card, the `ms1` seed plates, `mk1` key plates as needed) serves all
of a user's setups across time. The app must be beautiful.

## 2. Product decisions

| # | Decision |
|---|---|
| D1 | Desktop first. One codebase for Linux, macOS and Windows. |
| D2 | Deterministic (reproducible) builds on all three platforms. |
| D3 | Linux ships distro-independent binaries (Flatpak, AppImage and Snap were to be explored; see §4). |
| D4 | Mobile later, as a separate app. |
| D5 | The creator is the first user, and Create is the first journey. No users exist until v1.0.1 is published. |
| D6 | Every flow has a guided wizard, with Advanced and Manual options. |
| D7 | A dashboard is required (D-1 in §7). |
| D8 | Binary name **`mr-gui`**, matching the `m*-cli` pattern. Display name **Refugium**. |
| D9 | Epochs are shown as Roman numerals everywhere, echoing the clock face in the logo. |
| D10 | Dark theme first; a light theme later. |
| D11 | Heir kits carry the `mr1` card **sealed** by default (§9). |

## 3. Naming and repository

- Binary and crate: `mr-gui`. Window and menu title: "Refugium".
- Repository: `bg002h/refugium-wallet`, private (Brian, 2026-10-04);
  this spec is its first commit at `design/SPEC_ui_refugium_wallet.md`.
- Tagline from the logo: "Timelocked cold storage".

## 4. Architecture boundary

- `mr-gui` links the library crates (`md-codec`, the `mr` library behind `mr-cli`). It
  never shells out to a CLI and never re-implements template walking, member
  derivation, guardrails or plate encoding. If the GUI needs something the library
  lacks, the library grows it first, so `mr` and `mr-gui` cannot disagree.
- Network: only the user's own Bitcoin Core node over RPC. No third-party servers, no
  telemetry and no auto-update.
- Signers: Coldcard and Jade over USB, SD card or QR. Signing is always by wallet name
  (the M15 finding: Coldcard over USB otherwise picks the first registered wallet with
  matching key origins).
- SeedHammer: engraves the plates; the app then reads each plate back (§8, step V).
- Framework and build pipeline belong to the thread "App framework and reproducible
  builds" (`desktop-app/RECOMMENDATION.md`). Its recommendation, pending Brian's
  decision, is Slint (pure Rust) confirmed by a spike, with one Nix flake cross-building
  all three platforms. This spec is written to be framework-neutral: the mockups are
  HTML, and nothing below depends on a web engine.

## 5. Visual language

Approved by Brian on the first mockup ("perfect", 2026-10-04).

**Colour** (dark theme tokens):

| Token | Value | Use |
|---|---|---|
| `ground` | `#050B17` | Window background, with a soft radial glow `#0F2A4D` at the top |
| `panel` | `#0B1628` | Cards and sections |
| `panel-raised` | `#12284A` | Selected card, current step |
| `line` | `#16294A` / `#1C3354` | Borders and dividers |
| `text` | `#E8F3FF` | Body text |
| `text-muted` | `#8FA8C8` / `#B7CBE4` | Secondary text (meets 4.5:1 on `panel`) |
| `frost` | `#CFE9FF` | Primary buttons (dark text `#05213F`) |
| `ice` | `#7CC4FF` / `#9DD3FF` | Accents, links, focus ring, "funded" |
| `amber` | `#F2B35B` | **Only** for things needing action (move soon, unverified, not registered) |

Amber and ice differ in lightness as well as hue, so states never rely on colour alone;
each also carries a text tag.

**Type:** Cinzel (display headings and every epoch numeral), IBM Plex Sans (body),
IBM Plex Mono (amounts, heights, addresses, plate strings). All three are OFL fonts,
bundled in the binary so builds stay reproducible and offline.

**Motifs:**
- **Epoch columns:** a Roman numeral, a bar for funds held, the date it opens to heirs,
  and a status tag (Open to heirs, Move soon, Funded, Empty).
- **Seed letters:** a square tile with the letter in Cinzel; ice border for owner and
  co-signers, amber for heirs, dashed for the spending wallet.
- **Plates:** small steel tiles in three tints: `mr1` silver, `ms1` warm brass (a
  secret), `mk1` cool blue (public). A sealed card gets a dashed amber outline and a
  SEALED tag.
- **Steps:** the wizard numbers its steps I to VII in the same numeral style.

**Accessibility:** text at 4.5:1 or better; touch and click targets at least 44 px;
full keyboard operation with a visible focus ring; real buttons, inputs and labels;
screen-reader names for every icon-only control.

## 6. Navigation

A left sidebar: Overview, Epochs, Setups, Plates & kits, Signers, Recovery manual. The
footer shows the node status ("Synced · block H") and "Offline signing only". On a
narrow window the sidebar stacks above the content.

## 7. Dashboard

- **D-1 Balances:** total; each cold setup with its shape and funded-epoch count; the
  spending wallet.
- **D-2 Next action banner** (amber), driven by chain height and each setup's lead
  time. Example: "Epoch II opens to your heirs in about 3 months. 0.42 BTC still sits
  there. Move it forward to Epoch V before block H." Uses `mr current` semantics.
- **D-3 Epoch horizon** per setup: one column per epoch in the horizon. Selecting a
  column shows who can spend it and when, per spending path, in plain words.
- **D-4 Plates:** counts per kind and last verified date; unverified plates in amber;
  "Check a plate now" reads one back.
- **D-5 Signers:** which epochs each signer has registered; gaps in amber.
- Actions: Receive, New setup.

## 8. Create wizard

A header switch picks the detail level: **Guided** (default), **Advanced** (adds the
numbers: epoch spacing, first deadline, heir waits, spending wallet) and **Manual**
(write your own template; the app checks admission before going on).

| Step | Screen | Must |
|---|---|---|
| I | Setup | Offer the three presets (owner + heir; 2-of-3 + heir; 3-of-5 + heir 1 `older(65535)` + heir 2 `after(1,260,000)`), each with its spending paths in words and the plates it needs. |
| II | People and seats | One row per seat: letter tile, role, who can spend and when, holder's name. Names stay on this computer and never go on a plate. Optional spending wallet. Show the seat map when letters differ from seat order. |
| III | Seeds | Per seat: generate here (optional dice), generate on the signer, or (spending wallet only) a BIP 85 child of the creator's seed. Highlight word 1 as the letter word. Refuse an ordinary 12-word seed for a lettered seat, saying why. Network off while seed words are on screen. |
| IV | Plate plan | One card per kit (creator, each co-signer, each heir, executor if used, extra key plates). Running plate total. Extra mk1 plates on by default when the creator's kit holds every seed. A "Kept at" field per kit (stored locally only). Per-heir card mode (§9). |
| V | Engrave and verify | A queue. Each plate is engraved, then read back (camera or typed) and checked: checksum, letter matches the seat, same seed as step III. A plate counts only once verified. |
| VI | Register signers | A signer-by-epoch grid. Register the epochs needed soon; later ones can be added years from now from the plates. Wallet names like "Family vault · III". |
| VII | First address | The nearest epoch that stays the owner's alone for at least the lead time. Show the full address, a QR code, the date it stays private until, and "Show on signer". A tab for the spending wallet. |

Nothing is written to a plate before step V. Leaving the wizard keeps its state on this
computer, encrypted (*open*: the wallet-file encryption design).

## 9. Heir privacy (ruling 2026-10-04)

Anyone who can recover alone can see every coin, since each address commits to every
key. So the choice is when an heir gets the card, not what is on it. Create offers per
heir:

- **Sealed** (default): the card is in the heir's kit inside a tamper-evident envelope.
  The heir can recover alone; opening it early leaves a trace.
- **Executor holds:** the heir's kit has their seed and a note naming the executor; an
  executor kit holds the card and no seeds.
- **Open:** the card is in the heir's kit as is.

Co-signer kits are unchanged. The kit rules themselves belong to the `mr1` spec; the
spec thread folds this ruling next. A cryptographic split of the card (K-of-N shares)
is a possible v0.2 item.

## 10. Safety rules the UI enforces

- Every `mr` guardrail is surfaced, never bypassed. Addresses in all-open or
  one-branch-open slots are Advanced-only and need an explicit confirmation that states
  the reason (a single heir key can spend there).
- Short `older()` delays get the `mr` warning in words.
- Every receive address is offered for checking on a signer's screen.
- Seeds are never exported, copied to the clipboard or screenshotted by the app.
- Amounts and dates are never invented: before the node is synced the dashboard says so
  instead of showing stale numbers.

## 11. Later (not in this spec)

Recovery journey (heir mode that opens with only plates), moving coins between epochs
(the "Plan the move" flow), the travel presign flow, upgrading an existing md1 wallet,
light theme, mobile app.

## 12. Open questions

1. (closed) Repository: `bg002h/refugium-wallet`, private (Brian, 2026-10-04 21:51).
2. GUI framework (Slint spike recommended in the framework thread).
3. Where wizard state and "Kept at" notes are stored, and how they are encrypted.
4. Executor kit contents beyond the card (a letter of instructions?).
5. The default lead time used by step VII and the dashboard banner.
6. How the dashboard shows several setups at once (one horizon per setup, or merged).
