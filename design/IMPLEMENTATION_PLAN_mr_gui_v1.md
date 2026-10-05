# IMPLEMENTATION PLAN — Refugium Wallet desktop app (`mr-gui`) v1

> **Status: DRAFT 7 (2026-10-05).** Draft 1 (117abda) was reviewed in round R0 (lens A,
> facts: 0C/6I/14M/5N; lens B, coverage and sequencing: 2C/15I/11M/4N; reports
> `design/agent-reports/PLAN-R0-A.md`, `PLAN-R0-B.md`). Draft 2 (b0ebc6a) folded every
> R0 finding. Round R1 on draft 2: lens A 0C/6I/11M/5N, lens B 0C/7I/13M/3N
> (`PLAN-R1-A.md`, `PLAN-R1-B.md`). Draft 3 folds R1's Important findings; per Brian
> (02:01) its Minors and Nits go to a separate thread, which sends back anything
> Critical or Important. Round R2 on draft 3: lens A 0C/5I/6M/5N, lens B 0C/2I/12M/2N,
> UI fold check R18 0C/2I/8M/2N. **Draft 4** folds R2's Important findings (with UI
> spec draft 20). Round R3 on draft 4: lens A 0C/2I/6M/1N, lens B 0C/2I/8M/2N, UI fold
> check R19 0C/0I/7M/3N (the UI spec is green). **Draft 5** folds R3's Important
> findings, and R3-A m4 with them. Round R4 on draft 5: lens A 0C/2I/5M/2N, lens B
> 0C/0I/8M/1N. **Draft 6** folds R4-A's two Importants; its re-check R5 found 0C/1I/3M
> (an ungated mimic profile), which **draft 7** folds. The fold table is §10.
> Brian asked for the plan on 2026-10-05 01:08 ("Start plan then!"), after agreeing that it is written without a GUI framework: everything below
> the screens is planned in full, and a framework gate (G) stands before the screens.
> Process: this plan is reviewed to 0 Critical / 0 Important before any code. Each
> phase is re-validated against the tree immediately before its implementer starts
> ("what did the last phase falsify here?"). One implementer per phase, tests first,
> then an independent adversarial review of the whole phase diff, then the fold.
> Verbatim reports go to `design/agent-reports/`.

## 0. Baselines

| What | Where | Revision |
|---|---|---|
| UI spec | `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` | draft 20 (draft 18, 6be9497, folded §3's errata, cited [P-E1] to [P-E12]; draft 19, 818a4fe, folded fold check R17's Importants and Brian's 01:55 rulings; draft 20 folds R18's and R2-A I1) |
| mr1 format spec | `bg002h/mnemonic-refugium` `design/SPEC_refugium_mr1.md` | master 1f53d2e (PR 35: purpose number 270028 on the card) |
| mr build (`mr-codec`, `mr-cli`) | `bg002h/mnemonic-refugium` branch `claude/project-thread-o0042a` | 5bb4eea |
| mnemonic-engrave (`me`, systemwide container) | `bg002h/mnemonic-engrave` | ba03958 |
| SeedHammer fork | `bg002h/seedhammer` main | be00ef8 |
| Framework spike | `/mnt/project-files/desktop-app/` (RECOMMENDATION.md, spike/) | 2026-10-05 |
| Recon behind this plan | `/mnt/project-files/ui-brainstorm/plan-recon/R-mr-code.md`, `R-engrave-fork.md`, `R-app-infra.md` | 2026-10-05 |

Every phase records the revisions it starts from, so a later staleness check has
something to compare against.

## 1. What v1 is

v1 is the UI spec's Create journey end to end (steps 1 to 9), the dashboard, the
spending wallet, the sittings (seed, closing, holder, other) on the Refugium Sitting
image, SeedHammer provisioning and the image check, "Open a setup from its plates", a
new setup from the existing bundle, the compromise flow, and the recovery manual pages.
Out of v1 (UI spec §13): heirs' recovery journey, QR transfer back from the sitting,
non-English Create, move-coins wizard, presign, md1 upgrade, camera read-back, light
theme, mobile.

Versions: v1.0.0 is the first build that passes the signet rehearsal (R2); it is never
published. v1.0.1 is the first published release, after the mainnet rehearsal (R3) and
Brian's typed go-ahead (R4). Until then no user exists (D5).

**Cut line.** If the fork lane runs long, v1 waits for it rather than shipping a weaker
sitting: F1 to F7 and F9 are required for v1 (step 6 cannot engrave the card without
F1; the spot-check needs F6; F7 removes the NFC OTP writer). F8 (loading a seed from
its plate, closing runs on the SeedHammer) is not in v1; those runs use the offline
computer, as the spec's fallback allows. If the mr1 hot-child spec change (M0e) slips,
see §9 item 6.

## 2. What the recon found (summary)

**mr build.** `mr-codec` already holds most rules, but `create` has no library entry
point: minting is assembled inside `mr-cli`'s `create::run_numbered` (about 1,350
lines), results come back as text lines, and every run stops at the first refusal. The
GUI needs every refusal of a draft at once, with stable ids, so **M0 is an API
redesign as much as a move**: roughly 5,000 to 6,000 lines moved and 3,000 to 5,000 new.
The CLI tests mostly assert substrings (843 `contains(` against 24 golden snapshots),
so they do not pin the texts byte for byte; M0-pre records a golden corpus first. Also:
mr never mints mk1 strings (it prints `mk encode` commands); watch descriptors come
from `mr export`; `verify` takes no passphrase (open FOLLOWUP `mr-m11-passphrase-prompt`,
a build item); `--hot-child` needs the parent seed (an mr1 spec change is needed first,
with no FOLLOWUP yet); `--seat-lines` and "seat key:" are already built; mr1 PRs 32 to
35 (guard cap and hand-out `--reorder-slot` refusal, journeys round 4, purpose number on
the card, `NetworkNotGiven` retired so a run without `--network` is mainnet) are not
yet built. Toolchain pin 1.85.0; md-codec by git rev; a miniscript `[patch]`. About 23
`create` override flags are not named by the UI spec.

**mnemonic-engrave.** Linkable as a library (`mnemonic_engrave`, MIT OR Unlicense), but
heavy (clap, rpassword in library modules, aes-gcm in `sysw::pack`/`open`, git deps)
and with no `[features]` or API promise; it pins md-codec 0.47 where mr pins 0.48.4, so
two copies would coexist. **No mr1 record class exists**: an mr1 string is
`Class::Unknown` and is refused at pack time. The digest must be computed from the
packed blob, not the input list, and the 255-record cap is not enforced
(`public_data_hash` hashes `records.len() as u8`). me has no USB code; OTP and
boot-key tooling is bash around picotool 2.2.0-a4; neither `DISABLE_OTP_BOOT` nor
`KEY_INVALID` 0xC is supported yet.

**SeedHammer fork.** Has md, mk, codex32 (`entr` ms1), mt, systemwide-container reader,
SeedQR, typed seed words. **No mr1 port.** Missing for Refugium: plan entry, session and
image-check codes, check-sheet word list, CHIPID read, letter and set check, per-plate
read-back against a held set, plate codes, numbered groups on public plates, the
ms1-plus-Standard-SeedQR layout, NFC off while a secret is held. It still carries an NFC
`lock-boot` OTP writer (white-label strings, a boot key, secure boot) and a QA command
(`FOREVERLAURA!`), which a Refugium build must remove. Signed images are not
reproducible (fresh ECDSA nonce), `copy-signature` hard-codes upstream's key, and the
fork's release and key-custody model ("Model B": users trust key `846aa289…` in slot 1)
is undecided. An emulator exists (`cmd/emu`).

**App infrastructure.** No maintained production Core RPC client crate
(`bitcoincore-rpc` archived 2025-11-25; corepc's top README says "Please do not use
`corepc-client` in production", though its `client/README.md` now describes an async
client "intended for production"): a thin in-house client on `jsonrpc` +
`corepc-types` stays the choice. Core has no JSON-RPC over a Unix socket: use
127.0.0.1 with the cookie file. Minimum Core 26.0 (miniscript in taproot leaves); Core
before 29.0 refuses the `<M;N>` multipath spelling, so descriptors are imported split
by chain. `async-hwi` covers Coldcard and Jade registration, signing and address
display, with simulators only for Specter and Ledger; its Jade path relays the PIN
exchange to a URL the Jade supplies, which conflicts with "no other server" until UI
spec §14 item 3 is decided. Slint's `TextInput` does not wipe secrets, so secret fields
need a custom widget; slint 1.18.1 needs Rust 1.92. The Sitting image fits best as a
NixOS image from the same flake, with network drivers compiled out, Xorg kiosk plus
Orca; nixpkgs has picotool 2.3.1 only on unstable (stable branches carry 2.2.0-a4).
Refugium cannot get its own Secure Boot shim signed in practice. USB detection of
`2e8a:000f` works with `nusb` on all three platforms. The Slint spike proves the look
but not reproducible builds yet.

## 3. Spec errata (UI spec draft 18)

These are folded into UI spec draft 18, fold-checked in R17 (0 C / 4 I, folded in
draft 19). Brian settled errata 10 and 11 on 2026-10-05 at 01:55.

1. **Purpose number.** mr1 master puts Pr = 270028 on the card and retires
   `MainnetUntilPr`, the mainnet hand-out warning and `NetworkNotGiven` (a run with no
   `--network` is a mainnet run; `TlvHandoutNetworkNotGiven` added) (UI §4.2, §4.4
   "Blocker", §14 item 5). Path becomes `m/270028'/coin'/(32r+i)'/…`. The app always
   passes a network; the library API takes it as a required argument (M0b).
2. `--seat-lines` and "seat key:" are built (UI §14 item 5).
3. Core RPC over 127.0.0.1 with the cookie file, not a Unix socket; minimum Core 26.0;
   descriptors imported split by chain (§4.2).
4. `create`'s guard sweep stops at two horizons and prints the epoch it checked to;
   `--check-all-epochs` (on `create` and upgrade) sweeps all (PR 32). An epoch past the
   cap is tested at its hand-out (`member`/`address`), possibly years later, which may
   refuse a later-deposit reorder or a lock-up window unless the setup's recorded
   consents (`--reorder-slot`, `--lockup-slot`, `--lockup-no-window`) are passed (PR
   32, kept at every hand-out by PR 33). The card records no consent, so the app
   stores them, and "Open a setup from its plates" reads them back from the creator's
   kit notes. A refusal is handled by kind (UI draft 20 §7): a reorder offers "consent
   now" (Advanced) or a move to a new set; a short window offers the longest lead mr
   allows, then only the move.
5. mr mints no mk1 strings today; `create` from the library will (§4.1 table gains
   `mint_mk1`, and `export_descriptors` for the watch wallet).
6. The payload digest comes from the packed blob; the online app enforces 255 records
   (§4.4).
7. The fork's NFC `lock-boot` and QA commands are removed in the Refugium build (§14
   item 8). The image check and provisioning compare `USB_BOOT_FLAGS` and the
   white-label rows with the retail state recorded in the hardware inventory; any
   override (it can change the BOOTSEL USB id) counts as an OTP mismatch, so the
   engraver is condemned (§4.4). Retail units write these on the device and one string
   is the board revision, so H0 records the expected values per board revision.
8. Secret text fields are a custom widget (§10.1); macOS capture exclusion is "asks the
   OS to exclude" (a known ScreenCaptureKit gap); Linux cannot.
9. Secure Boot: off on the offline computer. A shim route (Debian's shim plus an
   enrolled Refugium MOK key) is not in v1: its signed boot files would sit inside the
   reproducible image and the MOK key would be a new long-lived root. Never Refugium's
   own shim (§4.6.2).
10. T2 Macs are **not supported** as the offline computer in v1 (Brian, 01:55)
    (§4.6.2).
11. Network refusal on the Sitting image (Brian, 01:55): the image carries no network,
    Wi-Fi, Bluetooth or cellular-modem drivers (built in or modules), so hardware with
    no driver bound counts as off; any bound network or modem driver, `wwan` device or
    non-loopback interface refuses (§4.6.2). No override.
12. **Release manifest.** A Sitting release is one file: the image (N bytes) followed by
    a trailer at byte offset N (a fixed magic, a length, the manifest naming N, the
    image hash, the pinned fork image hash and the accepted earlier fork releases, then
    its minisign signature). The hash covers the first N bytes, as the spec says; the
    trailer is written to the stick with the image, so the installed image can check a
    later stick's trailer offline (§4.6.2).

### 3a. Items the spec leaves to the plan

| Spec text | Answer or owner | Done when |
|---|---|---|
| Page-lock values from the runbook (§4.4) | S4 fixes them from mnemonic-engrave's runbook, re-read on the pinned picotool | Values in S4's table; checked by E3a's rehearsal |
| Whole-flash erase and the top sector (§4.4) | picotool's "all flash" guesses the size from the flash contents (`guess_flash_size`), so an image can make it stop at 8 MiB, and it refuses on erased flash. S4 always passes an explicit range from the board type in the hardware inventory: `picotool erase -r 0x10000000 0x11000000`, then `picotool save -r` over the same range; the top sector is erased | Dump on a 16 MB RP2350B at A4 shows all 0xFF, including after an image that copies its boot pages to 8 MiB; a range the boot ROM refuses condemns the engraver (S4) |
| Button wiring, and whether the case must be opened (§4.4) | H0 on SeedHammer #1 (no OTP write) | H0 row recorded; spec text updated if the case must open |
| Edge miniscript explorer route (§4.3) | H0 | H0 row; guide text in U0 |
| Coldcard USB data off without a reboot (§4.6.3 item 4) | H0 | H0 row |
| Export, registration, address display and signing at `m/270028'` on Coldcard and Jade (mr1 Q35 signer test) | H0, early, before U3 | H0 row per device |
| Coldcard Q SeedQR temporary-seed fingerprint check (§8 step 7, Advanced) | H0 | H0 row |
| 96-digit Standard SeedQR within the fork's QR size cap | F5 | F5 vector |
| Write-protect stick models (§4.6.2, Advanced) | H0 tests candidate models with a raw write; S2 lists the ones that passed | H0 row; S2 list |
| KDF, passphrase strength floor, auto-lock (§10.3) | A5: Argon2id, 256 MiB, 3 passes, 1 lane, raised until one unlock takes at least 1 s on the slowest supported machine; floor: zxcvbn score 3 or more and 12 characters or more; auto-lock after 10 minutes idle and on system sleep | A5 tests and benchmark |
| T2 Macs (§4.6.2) | Not supported (Brian, 01:55) | Draft 19 text |
| White-label rows (§14 item 8) | Erratum 7; H0 records retail values per board revision by a raw read of SeedHammer #1 and adds them to mnemonic-engrave's hardware inventory | H0 row; S4 test against those values |

## 4. Repositories and who owns what

| Work | Repository | Owner |
|---|---|---|
| M-1 catch-up, M0 library API, `mr-cli` rebuilt on it | `mnemonic-refugium` (build branch) | thread "Begin the Refugium build"; asked by FOLLOWUPS pair (below) |
| mr1 spec change: minting from the hot child's public record; verify with a passphrase if it needs a ruling (§14 item 11); kit-note "never Import Codex32" (§14 item 13) | `mnemonic-refugium` spec | thread "Reusing seeds across key slots"; FOLLOWUPS pair each |
| E1 to E3 | `mnemonic-engrave` | a new thread "mnemonic-engrave for Refugium", started when this plan is green; FOLLOWUPS pair each |
| F1 to F9 | `bg002h/seedhammer` | a new thread "SeedHammer fork for Refugium", started when this plan is green; FOLLOWUPS pair each |
| E4, §9 decisions | Brian | asked by this thread as decision cards |
| H0, lanes A, S, U, R | `refugium-wallet` | this thread until the plan is green, then a build thread |

Cross-repo rule: each ask is a FOLLOWUPS entry in the target repo, with a companion
entry here, citing each other, closed in lockstep. The asks this plan files, by id:
`mr-gui-m1-catchup`, `mr-gui-m0-library-api`, `mr-gui-m0e-hot-child-public-record`
(spec), `mr-gui-verify-passphrase-ruling` (spec, if needed), `mr-gui-kit-note-codex32`
(spec), `mr-gui-e1-mr1-class`, `mr-gui-e2-library-surface`, `mr-gui-e3-otp-tooling`,
`mr-gui-f-refugium-features`, `mr-gui-f9-fork-release`.

Manual rule (CLAUDE.md): any `mr` flag change, M-1's included (`--check-all-epochs`,
hand-out `--reorder-slot`), updates the toolkit manual chapter `45-mr.md` in the same
PR; M0 aims for no flag change.

## 5. Phases

Notation: each phase lists **Depends**, **Delivers**, **Done when** (tests or checks that
must pass), and **Risk set** if it touches funds, seeds, keys, normative codec
behaviour or an irreversible action (R0 plan review plus adversarial execution review
mandatory). **Irreversible steps** (OTP writes on a SeedHammer, signing under a boot
key or a release key, mainnet funds, publication) each need Brian's typed go-ahead
naming the board's CHIPID or the artifact hash, and the step.

### Lane H: hardware confirmations (refugium-wallet, early)

**H0. Hardware confirmations.** One row per item in §3a marked H0, run on test devices
with the M15 test seeds on signet: the button route on SeedHammer #1, the Edge explorer
route, Coldcard USB data off, export, registration, address display and signing at
`m/270028'` on Coldcard Mk4/Edge and Jade (Jade with its PIN server only if §9 item 3
allows it on a test device), the Coldcard Q SeedQR check, write-protect stick models,
and a raw OTP read (no write) of SeedHammer #1's rows the precheck compares:
`BOOT_FLAGS0` (all three copies, `FLASH_DEVINFO_ENABLE` included), `FLASH_DEVINFO`,
`CRIT1`, the page locks, `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR` and the white-label
structure. Depends: M-1 (vectors at 270028), A3a (transport and
recorder), Brian at the bench. Delivers: a table (item, device and firmware, outcome,
the spec text it confirms or changes); recorded Coldcard and Jade transcripts for A3b;
the retail white-label values per board revision, added to mnemonic-engrave's hardware
inventory. Done when: every row has an outcome; the transcripts replay through A3a;
any negative outcome is filed as a spec change before U3 starts.

### Lane M: the format library (mnemonic-refugium)

**M-1. Catch-up.** Build mr1 PRs 32 to 35 on the build branch (guard cap, hand-out
`--reorder-slot`, journeys round 4, Pr on the card, retire `MainnetUntilPr` and
`NetworkNotGiven`). Owned by the build thread; listed because M0 starts from it.
Done when: each PR's TRACE rows run by name with the count quoted, the re-minted vector
corpus passes the drift gate, and the toolkit manual chapter `45-mr.md` covers the new
flags. Risk set.

**M0-pre. Golden corpus.** Before any code moves: every `mr-cli` test invocation and
the agent journey corpus run through the M-1 binary, recording exact stdout, stderr and
exit code into a golden corpus (a harness wrapping `CARGO_BIN_EXE_mr`). Depends: M-1.
Done when: the corpus replays green against the M-1 binary twice. From here,
"byte-identical" means zero diff against this corpus.

**M0a. Diagnostics model.** A library-wide result type: every check returns all
refusals, warnings and notes of a draft at once, each with a stable id (seat, seed,
plate, row), mr's fixed text, and the flag that overrides it if any. `serde`
serialisation behind a feature. No behaviour change. Depends: M0-pre.
Done when: unit tests per diagnostic kind; golden corpus byte-identical.

**M0b. `create_plan` and `create` as library calls.** Move presets, role table,
seat-map parsing, same-seed quorum, unnamed-seed refusals, signer warnings, sibling
checks and the minting sequence from `mr-cli` into `mr-codec` (or a new crate
`mr-create`), returning the M0a model. Add `mint_mk1` (the set's mk1 strings) and
`export_descriptors` (watch descriptors per member, split by chain and multipath). The
network is a required typed argument on every entry point, never an `Option`. The
24-word default and the 12-word override (D15) are library rules. The guard sweep's
"checked to epoch c" and `--check-all-epochs` are returned in the result. Long runs
take a cancel flag and report progress. Input: the flag-disposition table (A9a).
Depends: M0a, A9a. Done when: the full `mr-cli` suite at the M-1 head passes and the
golden corpus is byte-identical with `mr-cli` rebuilt on the call; new tests for
collect mode (a draft with N problems returns N), cancel, a refusal without a network,
the 12-word refusal without the override, `mint_mk1` against the M15 set's mk1 vectors,
and `export_descriptors` imported into Core regtest (A1). Risk set (minting).

**M0c. Checks and hand-out as structured calls.** `verify_set`, `verify_plate`,
`closing_checklist` (structured items, not shell lines), `plates_to_destroy` (new),
`index_check`, `letter_check`, `current` (already library), `build_kits` (already
library), and **`hand_out`**: the member and index for a setup at a tip, with every
guard `member`/`address` apply (the open-member guardrail and its confirmation, the
clamped-lock confirmation, the later-deposit reorder and lock-up window tests with the
consents passed in) as M0a diagnostics, and on a lock-up window refusal the longest
lead mr allows for that row (mr1 §7a step (2)); `mr member`/`mr address` rebuilt on
it.
Depends: M0b. Done when: golden corpus byte-identical (`member` and `address`
included); new tests for `plates_to_destroy` over every UI spec §8.2 change kind,
`verify_plate` per failure kind, and `hand_out`'s open-member, clamped-lock, reorder
and lock-up refusals with and without each consent, and the longest lead returned on
a window refusal (equal to `mr current --lead <horizon> --min-lead M` on the same
row). Risk set.

**M0d. Sitting calls and the `sitting` feature.** `seat_records` (one composite call),
`hot_child` (parentage check and public record), `verify_set` with seeds and
passphrases (closes FOLLOWUP `mr-m11-passphrase-prompt`; if the spec needs a ruling
first, `mr-gui-verify-passphrase-ruling` gates this item), plate loading, the
child-detection re-check, seat-key lines for holders. **The D13 boundary**: mr-codec
has one `Seed` type for hot and cold seeds, and its modules mix online items with
seed-taking ones (seeds, hot, history, export, bip85, kits, seatkey, plates), so the
boundary is drawn item by item. The online build keeps exactly one seed call, `hot_public_record(words) ->
HotRecord` (one seed, no passphrase, no seed set, no ms1: the hot child's letter,
index check, fingerprint, BIP 86 account xpub, hot seat key and first addresses).
Everything else that reads seeds sits behind a `mr-codec` cargo feature `sitting`, off
by default: `Seed`'s constructors (`from_entropy` included), `read_seeds`, `SeedSet`,
`read_ms1`, the BIP-85 derivations that take an `Xpriv`, the passphrase paths, and the
seed variants of `create`, `hand_out` and `verify_set` that M0b and M0c moved (they
gain the gate here); `letter_check` splits into a seed-free word-1 letter (online) and
the fingerprint form (gated). `mr-cli` enables `sitting`. M0d also delivers a `#[used]` marker static
under the feature, for A0d's controls. Depends: M0c. Done when: one test per UI §4.1
sitting-call row, including child detection, a wrong child and the passphrase-seed
fallback, on the M15 seeds; a compile-fail test, in a crate outside mr's workspace,
that the gated calls are absent without the feature; `hot_public_record` equals the
gated path's record on the M15 hot child. Risk set.

**M0e. Minting from the hot child's public record.** Waits on the mr1 spec change
(UI §14 item 7; `mr-gui-m0e-hot-child-public-record`). Depends: spec PR, M0b, M0d.
Done when: a mint from the public record is byte-identical to the parent-seed mint on
the M15 vectors, and M0d's closing-sitting parentage check refuses a wrong child.
Risk set.

**M0f. Shared texts.** The CLI's rewrites of library error texts move into the library
so `mr` and `mr-gui` show the same words. The seed-shaped-text matcher moves to the
library with parameters, so the online app applies the spec's own rule ("a run of 6 or
more BIP-39 words, or the prefix `ms1`, whatever the checksum") while `mr-cli` keeps
its own. Depends: M0b. Done when: golden corpus byte-identical; matcher tests at the
spec's 6-word and `ms1` thresholds, glued words and other wordlists.

**M0g. Remaining library surface.** The calls the GUI needs that mr has only as CLI
text or not at all: BIP 388 policy text and `member --as policy` (the `sc:` line);
`compromise_plan` (which setups a compromised seed fills, the destinations the library
allows, the `--compromised`/`--sibling`/`--retire-child` inputs for the new set);
`manual_commands` (the mr1 §7a commands filled in for a setup); `rebuild_from_plates`
(card plus mk1 strings to members and watch descriptors); the count of differing
characters between two strings (over mr-codec's existing `repair`); the hand-out
consent lines of the creator's kit notes as data (`handout_consents`): a parser from
the printed lines back to per-row consent flags, refusing any line it cannot read
exactly, whose output holds only the three stored consents (`--reorder-slot`,
`--lockup-slot`, `--lockup-no-window`) and never `--open-slot`, which stays a
confirmation asked at every hand-out (§10.2); and the composer of the app's own
replacement line after a later "consent now", which the parser reads back. Depends:
M0c. Done
when: each call has tests against the M15 vectors, and the CLI paths that already exist
are golden-corpus byte-identical; the consent-line parser round-trips every line mr
prints and every line the composer prints (the "consented <date>" form included),
refuses altered lines, never yields a consent the line does not state, and on a line
naming `--open-slot` yields no open-slot consent, so `hand_out` still asks the
open-member confirmation (tested end to end).
Risk set.

### Lane E: mnemonic-engrave (cross-repo)

**E1. mr1 record class.** `Class::Mr` with its packed string form (one record per
chunk, canonical lowercase), partial-set rule, vectors, spec §3.3 amendment, R0 loop.
me's library takes the mr1 string validator as an injected function (a trait object
the caller supplies), so the library has no `mr-codec` dependency; me's own CLI
supplies one from `mr-codec` behind an optional feature `mr1-cli` that the app never
enables. The app injects its own `mr-codec`, so one copy serves both and no me commit
is needed when the app moves its mr-codec rev. Depends: M-1 (string layer stable), E2
(one md-codec). Done when: the vectors pass in me through both the CLI's validator and
an injected one; A0's codec check passes on the app with me linked and shows no
`mr-codec` reached through me. Risk set (normative admission).

**E2. Library surface for the app.** Region padding as a library function; a
`[features]` table with a lean default (clap and rpassword stay in `main.rs`, where they
already are); `sysw::pack` and `open` keep AES-256-GCM (the sealed path stays, aes-gcm
is small); an md-codec pin equal to mr's. md-codec moves by tagged release; when mr
re-pins it, the E-lane thread bumps me in the same week (FOLLOWUPS
`mr-gui-e2-library-surface` carries the rule). Depends: none. Done when:
`refugium-wallet` builds against me with the lean features and one md-codec; me's own
tests pass.

**E3a. OTP tooling, rehearsal and the picotool pin.** Owns the picotool version
decision: one pinned picotool (2.3.1 by overlay with its pico-sdk, or 2.2.0-a4 if 2.3.1's
field names, `otp set` copy behaviour or erase semantics differ in a way the runbook did
not cover), used by E3a, S1, S4 and the fork's `nix develop`. Then: `DISABLE_OTP_BOOT`
write and read-back, `KEY_INVALID` 0xC as an accepted state in the rehearsal script and
its `--sh2-verify-valid` mode, the precheck UI §4.4 lists (page locks,
`ENABLE_OTP_BOOT` clear, `FLASH_DEVINFO_ENABLE` and `FLASH_DEVINFO`, the white-label
rows against H0's values), raw reads of all
three copies of each boot-flag row, explicit-range erase and save (§3a), and a
**rehearsal profile**: the expected OTP state with a rehearsal key in slot 0 in place
of SeedHammer's, and no white-label comparison, stating the rows it cannot prove (slot
0's identity, white-label values, flash map above 4 MB). Depends: none. Done when: the
whole OTP sequence passes on 4 MB Pico 2 boards under the rehearsal profile, including
an injected unequal copy that the check refuses. Pico 2 boards are consumables bought for rehearsal; their burns need no
per-board go-ahead (§9 item 5 confirms).

**E3b. First real SeedHammer.** E3a's OTP steps on SeedHammer #1, which already trusts
`846aa289…` in slot 1: `DISABLE_OTP_BOOT`, and `KEY_INVALID` only if §9 item 14 allows
it on a test board. Depends: E3a, E4 decided, H0's button and white-label rows.
**Irreversible**: Brian's typed go-ahead naming the board's CHIPID and each step. Done
when: the read-back matches the expected OTP state. Risk set.

**E4. Fork release and key model.** Decide Model B (who holds `846aa289…`, rotation,
revocation), a `copy-signature` that proves a signed UF2 is the reproducible build plus
a signature under the fork key, and a release procedure. **Brian decides** (§9 item 2),
and the outcome decides whether boards #1 to #3 stay usable (§7 board table). Depends:
none. Done when: Brian's decision is recorded in this plan and in mnemonic-engrave's
FOLLOWUPS, with the procedure written.

### Lane F: the SeedHammer fork (cross-repo, Go, strictly after Rust)

Each feature lands first in Rust with vectors (mr-codec or `refugium-codes`), then is
ported with a provenance pin and tested in `cmd/emu`. Feature work in the emulator
needs no release decision; only F9 waits on E4. Risk set throughout (seeds).

- **F1. mr1 string layer, payload reading and the card's QR.** Depends: E1. Done when:
  mr-codec's mr1 vectors and me's mr1 container vectors pass in the emulator.
- **F2. Plan entry** (plan id as 4 words, session number, seed count, letters in use),
  CHIPID read from OTP in picotool's spelling, the image-check code it demands, the
  CHIPID shown at plan entry; holder entry (holder id and seat number, no session
  number). Depends: A7. Done when: A7's code vectors, holder variants included, match.
- **F3. Letter per seed, set check** (count, distinct letters, letters in use; 24
  words unless the plan allows 12; non-English refused), words held until every plate
  is checked. Depends: A7. Done when: vectors for each refusal.
- **F4. Per-plate typed read-back** against the held seed; plate result codes; the
  summary screen before power-off. Depends: A7. Done when: A7's plate-code vectors.
- **F5. ms1 plus Standard SeedQR layout** from the held words. Done when: layout
  vectors, and a 96-digit SeedQR fits the QR size cap.
- **F6. Public plates in numbered, countable groups**, as A7's printed-grouping
  function defines them. Depends: A7. Done when: A7's grouping vectors pass in the
  emulator, chunked cards and mk1 plates included.
- **F7. Refugium build profile.** NFC off while a secret is held (single-sig verify's
  NFC gatherer included); `lock-boot` and the QA command removed; BIP-39 passphrase
  entry off in the seed sitting. Done when: a build test asserts both commands are
  absent from the binary, and an emulator test shows NFC off from seed entry to
  power-off.
- **F8 (after v1).** Loading a seed from its plate, `seat_records` checks, closing runs
  on the SeedHammer (each against mr-codec vectors).
- **F9. Fork release.** A signed UF2 under E4's model, its reproducible unsigned build,
  a fork `copy-signature` proof, and the hash the Sitting release pins. Depends: F1 to
  F7, E4. **Irreversible**: signing under the fork key needs Brian's typed go-ahead
  naming the unsigned image hash. Done when: a second builder reproduces the unsigned
  image and `copy-signature` verifies the signed one; F7's build test passes on the
  release.

### Lane A: app crates (refugium-wallet, no window)

Lane A fans out from A0; within it only the stated Depends hold.

**A0. Workspace and builds.** Cargo workspace; a toolchain at or above the GUI's need
(slint 1.18.1: 1.92), with mr-codec's tests also run on it (1.85 is its floor, not a
cap); vendored dependencies; the miniscript `[patch]` repeated; the Nix flake building a
headless binary for Linux, Windows (mingw) and macOS (universal); `cargo nextest` on
the self-hosted runners; a reproducibility check (two builders, same SHA256SUMS) from
day one. **Codec check**: CI fails if the resolved graph holds more than one copy of
`mr-codec`, `md-codec` or `mk-codec`. `ms-codec` is the exception: mr uses crates.io
0.9 and me git 0.10, and no ms-codec type crosses between them (the app hands me only
public mr1, md1 and mk1 strings; the online app never handles an ms1 string), so the
check lists it with that reason (for the online and the Sitting build alike). The
D13 checks are A0d. Depends: none (the toolchain number is fixed after G; until then
1.92). Done when: two builds of the headless binary match on each platform; the codec
check runs in CI and fails on a deliberately duplicated codec.

**A0d. D13 checks.** The online `mr-gui` depends on `mr-codec` without `sitting`; only
the Sitting build enables it. CI, on the exact release invocations: `cargo tree -e
features` over `mr-codec` fails if `sitting` is on in the online build and off in the
Sitting build, and fails if S4's test-only `rehearsal` feature is on in any release
build; a public-API listing of `mr-codec` without `sitting` (rustdoc JSON on a
pinned nightly used only for this check) fails if any public item but
`hot_public_record` names `Seed`, `SeedSet`, `Xpriv` or BIP-85 entropy in its inputs
or its outputs, and fails if a public item that takes a string or bytes is not on a
reviewed allowlist (passphrases and ms1 strings are plain strings, so the allowlist is
how they are caught); M0d's marker static is checked present in the Sitting build and
absent in the online build (unstripped; the linker may drop a marker, so its absence
alone proves nothing and the feature-graph check is the primary). Depends: A0, M0d.
Done when: each check runs in CI and fails on a deliberately mis-featured build.

**A1. Node.** `core-rpc` crate on `jsonrpc` + `corepc-types`: cookie auth on 127.0.0.1;
a remote node over a SOCKS proxy (Tor) or an SSH tunnel with the user's acknowledgement
and the RPC password stored in the profile file (§4.2); Core version refusal below
26.0; network matching the profile; descriptor watch wallets with a neutral name,
imported split by chain (`importdescriptors`); `scantxoutset` recovery scans (0..999
auto-extend); the nine node states of §4.2 (pruned below birth, wallets disabled,
rescan progress, old tip anchor and the rest); the tip anchor and its refresh before a
release (`mr-tip-anchor-refresh`). Depends: M0b (`export_descriptors`). Done when:
regtest tests on Core 31.1 and 26.0 pass, Core 25.x is refused, and each node state has
a fixture test.

**A2. Setup model and dashboard data.** Setups, members, epochs, deadlines, funded
state per epoch, the used-index store, each setup's recorded hand-out consents, the
hot-balance ceiling, D-1 to D-5 items and epoch status tags (Refresh soon, Move soon,
Open), the epoch names (Origin, Roman numerals, "(mr epoch n)", Arabic above XXXIX,
accessible names), estimated dates when no node is reachable (never amounts), the
waypoint watch of the compromise flow; every address hand-out goes through M0c's
`hand_out` with the recorded consents, and a refusal carries mr's ways out by kind
(reorder: "consent now" in Advanced, recorded with a kit-note line, or a move to a new
set; short window: the longest lead, then only the move); consents read back from the
kit notes when a setup is opened from its plates. Depends: M0b, M0c, M0g, A1. Done when: model
tests from mr-codec vectors and regtest scenarios (deposit, epoch roll, deadline near,
compromise waypoint, a reorder refusal cured by "consent now" with its kit-note line
composed, a window refusal answered at the longest lead and, when that is refused,
offering only the move, a setup opened from its plates asking for its consents before
any hand-out and then handing out with the parsed consents), and unit tests for the
epoch naming.

**A3a. Signer transport and recorder.** `async-hwi` with Coldcard and Jade only (Jade
behind a feature until §14 item 3 is decided and Jade's own entropy advisories, §14
item 12, are checked); a transcript recorder around the transport, and a replaying mock
behind async-hwi's `HWI` trait; an in-house TCP transport for Jade's QEMU emulator.
Depends: A0. Done when: a session with the Jade emulator is recorded and replays
byte for byte; the mock passes async-hwi's trait tests.

**A3b. Signer logic.** Export at the Refugium path; registration with
`registration_name` by USB and by microSD / Virtual Disk file (with the delete-file
prompt and the QR-import name); the address view at an index (route from H0); signing
by name, one PSBT per member; Jade limits (wsh only, 16 registrations, 15 keys, 511
characters, depth 12); the load schedule and device rules; the Coldcard firmware
version read over USB (input to A9's advisory rule). Depends: A3a, M0b, H0
(transcripts and routes). Done when: tests replaying H0's transcripts for each call,
the load schedule over the `3of5-2heirs` set, and each Jade limit refused. Risk set
(keys).

**A4. PSBTs.** Spend from the spending wallet (RBF, fee bump, fresh change), cold
spends and moves (per member and path), fee rules, `sendall` lead (mr1 Q42). Depends:
M0b, A1. Done when: regtest round trips with software signers derived from test seeds.
Risk set (funds).

**A5. Local state and secrets.** Encrypted profile file (Argon2id + ChaCha20-Poly1305,
parameters in §3a), passphrase strength floor and auto-lock (§3a), format version,
atomic writes, backup-location checks per OS at each start; secret buffers in a small
arena locked page by page (`mlock`/`VirtualLock`, `madvise(MADV_DONTDUMP)`,
`prctl(PR_SET_DUMPABLE, 0)`; a lock failure is a stated warning, not a crash), zeroized
on drop; crash and core dumps off while a secret is held; clipboard rules per OS
(concealed types; Linux says what it cannot do). Depends: A0. Done when: unit tests; a
fuzz target for the file parser; a test that the arena is locked and that the app
starts under the default 8 MiB `RLIMIT_MEMLOCK`; the KDF benchmark. Risk set (hot
seed).

**A6. Payload manifest and digest.** From the minted strings: the ordered manifest, the
cut at card boundaries (never splitting a card, chunked cards included), the 255-record
cap, the digest computed through `pack` → `open` → `public_data_hash` and refused if it
differs from the manifest's. Depends: A0, E1, E2, M0b. Done when: tests against me's
container vectors and a `3of5-2heirs` set, including a 256-record queue refused.

**A7. Codes crate (`refugium-codes`).** The check-sheet word list (disjoint from
BIP-39), plan id as 4 words, plate result codes, closing-run codes, holder run codes
(kit-sheet digest and seat number in place of plan id and card digest), the image-check
code (and its holder form: holder id and seat number, no session number), CHIPID check
characters, the policy check, the address lines, and **the printed grouping of public
plates**: group size, numbering from 1, which characters count as the data part,
grouping across the chunks of a chunked card (over mr-codec's existing `chunked`
module) and on mk1 plates. Pure functions with JSON vectors, so the fork (F2, F4, F6),
the Sitting and the online spot-check (A9) compute the same codes and groups. Depends:
A0, M-1. Done when: vectors published, holder variants and grouping included; property
tests (no collisions in small spaces, words disjoint from BIP-39, every character of a
plate in exactly one numbered group).

**A8. BOOTSEL watcher.** `nusb` hotplug watch for `2e8a:000f` (the RP2350 BOOTSEL id,
which the fork's TinyGo runtime also uses) and the RP2040 BOOTSEL id `2e8a:0003`,
raising the UI spec §4.4 warning, which says detection comes after the fact. Depends:
A0. Done when: tests on Linux; manual check on Windows and macOS.

**A9a. Advanced and Manual surface.** A flag-disposition table for every `create`
override flag (offer in Advanced, hide, or refuse, with the reason; those needing a
policy ruling go to Brian, §9 item 12), and Manual mode's template entry and library
admission. Depends: M-1. Done when: the table covers every flag in `mr create --help`
at the M-1 head (a test in refugium-wallet parses the help output of the pinned `mr`
binary and fails on a flag without a row), and M0b's API carries exactly the offered
flags.

**A9. Wizard and safety model.** GUI-free and independent of G. Owns, as pure state and
predicates:
- every §8.1 gate, and the §8.2 draft/live state machine, edits through
  `plates_to_destroy`, retire, resume and the abandon list;
- session numbering per Start/Resume, and the lost or refused code texts;
- the engraver registry: CHIPID, state (provisioned, retired, condemned), custody
  ticks, misengraving count, and "ms1 plates wait for a newly provisioned SeedHammer";
- the exposure ledger, fed by image-check and spot-check outcomes: seeds exposed →
  remake if unfunded, move if funded; a rogue key decides exposure by itself;
- the step-7 spot-check: random groups named as on the steel (A7's grouping), re-read,
  further groups, the whole typed plate, the differing-character count (M0g), one
  confirmed difference = one misengraving, more or a second = condemned plus every
  seed remade;
- the Coldcard entropy advisory: the firmware floor table, the version read by A3b,
  the three-answer question with "yes" and "I don't know" refused;
- Guided's refusal of one seed across two holders' roles; letters typed against
  exports; a reused seed matched by fingerprint; letter conflicts; "letters free N of
  16"; voiding remade seeds' keys on resume;
- holder gates: the holder's CHIPID report checked before their plan is issued, the
  outstanding-holder item, the holder closing sitting gating step 9;
- the "What you will need" estimates (typing, engraving hours, cycles) from the
  library's plan;
- the hot-child rules: first setup only, a second child refused, the hot seat rules;
- the step-4 consents (`--reorder-slot`, `--lockup-slot`, `--lockup-no-window`) and
  `--check-all-epochs`, recorded into the setup (A2).
Depends: M0c, M0g, A7, A2. Done when: one test per §8.1 bullet, per step-7 verdict
branch, per image-check failure row's outcome, and per advisory answer; a property test
that no sequence of events opens step 4, 8 or 9 with a code missing; a property test
that no event sequence funds a set with a seed in the exposure ledger. Risk set.

**A10. Plan-stick format.** A versioned file with a writer (online) and a reader
(sitting): plan id, draft revision, engraver CHIPID, payload manifest, seats' device
records, hot child's public record, public strings; the holder plan's content. The
result channel back (codes typed) carries nothing else. Depends: A6, A7, M0b, M0f. Done
when: round-trip tests; a foreign plan id and a stale draft revision are refused; any
secret-shaped field (M0f matcher) is refused by the writer and the reader.

**A11. Calendar and print export.** `.ics` events and the deadline sheet with the §11
field rules (no amounts, no "bitcoin", neutral titles); printable pages without names
or secrets (§10.4), the check sheet, kit sheets, the holder plan page. PDF rendering
from a layout the screens share later. Depends: A2, A7, M0f. Done when: unit tests for
every field rule and a test that no printed page carries a secret-shaped string.

### Lane S: the Refugium Sitting image

S1 to S6 hold no screens; the sitting's screens are U4.

**S1. Image.** NixOS image from the same flake on a stable nixpkgs, with E3a's pinned
picotool: x86-64, BIOS and UEFI; network, Wi-Fi, Bluetooth, cellular-modem and WWAN
drivers (USB-serial modem drivers, `qmi_wwan`, `cdc_mbim`, `ppp`, USB-net,
Thunderbolt-net and FireWire-net classes) left out, built-in and modules alike; no
swap; internal disks never mounted; Xorg kiosk with Orca and a speech engine; fonts;
a placeholder binary until U4 (built with `mr-codec`'s `sitting` feature from A0d on);
picotool's udev rule. Secure Boot off; no shim route in v1 (erratum 9). Depends: A0,
E3a (picotool pin). Done when: two builders produce the same image hash for this
configuration; the kernel config test finds none of the excluded drivers; it boots on
the target laptops (a used x86 laptop, an Intel Mac without T2); Orca speaks a
placeholder screen on each, with any audio fallback noted. The accessibility stack is
re-checked after G.

**S2. Sitting mode.** The network refusal (erratum 11; re-checked while running, blanks
secrets and stops); the "where secrets are shown" rules; power-off rules; plan sticks
read-only by name through A10; write-protect stick models from H0; the sitting drive;
result codes from A7; no secret ever written. Depends: S1, A7, A10, H0. Done when:
fixture-driven sysfs/netlink tests for every network-up condition (bound network
driver, bound modem driver, `wwan` device, interface other than loopback, hot-plugged
adapter), each refusing and blanking; a test that no file is written outside the
sitting drive's allowed paths. Risk set.

**S3. Releases.** The release file of erratum 12 (image plus signed trailer at the
signed offset N, the manifest carrying a release version so the offline check refuses
a rollback); the pinned fork image hash from F9 and the list of accepted earlier fork
releases; the offline check of a later release by the installed image; the small
verifier for the first stick (a static binary per OS, built by the same flake, also
published as commands per OS). Depends: S1, F9. **Irreversible**: signing a Sitting
release with the release key and publishing it need Brian's typed go-ahead naming the
release hash. Done when: a tampered trailer, a wrong signature, a wrong N, an older
version and a fork hash not in the accepted list are each refused; the verifier and
the per-OS commands agree on the vectors. Risk set.

**S4. Engraver provisioning and image check.** Wrappers around the pinned picotool:
CHIPID read, precheck (raw rows, three copies, `USB_BOOT_FLAGS` and white-label rows
against H0's values), explicit-range whole-flash erase (§3a), key burn with read-back
before the valid bit, image install and PD boot check, `DISABLE_OTP_BOOT` (and Advanced
`KEY_INVALID`), page locks from §3a, `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE` and
`FLASH_DEVINFO` against H0's retail values, the flash map and OTP state check (no
`MNEMSYSW` before a secret session), the codes, every failure row; every flash erase,
read and verify by the explicit 16 MB range, a range the boot ROM refuses counting as
an unknown image (condemned, UI draft 20 §4.4); benign images (official by signature,
listed earlier fork releases, an interrupted install); the outcome of each row handed
to A9's registry and exposure ledger. **Retail-mimic preparation** for rehearsal
boards: a script that first refuses any board whose `picotool info -a` revision is
not A4, then burns SeedHammer's public production key hash into slot 0 with its valid
bit, turns secure boot on, and writes every other row H0 read from the retail unit
(`BOOT_FLAGS0`, `FLASH_DEVINFO`, `CRIT1`, page locks, `USB_BOOT_FLAGS`, the white-label
structure, board version "5") with read-back; slot 1 stays empty, as on a retail unit,
so S4's precheck accepts the board and S4's own key-burn row runs on it. S4 has a
**mimic profile**: it burns a rehearsal key into slot 1 in place of the fork key and
expects that key in the post-provisioning OTP check, so a mimic board can never pass
for a provisioned SeedHammer. The mimic profile exists only behind a test-only cargo
feature `rehearsal` that no release build enables (A0d's feature-graph check covers
it for the online, Sitting and S7 release invocations), and even there it runs only on
a CHIPID in the recorded rehearsal-board list and refuses the fork key. The production
profile refuses any CHIPID on that list and the rehearsal key hash; it runs only
on 16 MB RP2350B boards at A4 (the Pimoroni Pico Plus 2 W today; plain Pico Plus 2
stock is A2) bought for rehearsal, their CHIPIDs recorded.
Depends: E3a, E3b, S3, A7, A9, H0, A0d. Done when: rehearsed end to end on a retail-mimic
board with every failure row provoked, including a `FLASH_DEVINFO` value other than
retail (condemned), a payload planted at
`0x10E00000` that the check finds, an image that copies its boot pages to 8 MiB, and
an image whose partition table denies BOOTSEL write and read on unpartitioned space and
on the payload region (each condemned); the gates provoked: the mimic profile refused
on a CHIPID not on the rehearsal list and with the fork key, the production profile
refused on a listed CHIPID and with the rehearsal key, and the `rehearsal` feature
absent from the release builds; the PD boot row is proved on SeedHammer #2
only (a bare board has no PD supply or display); then on SeedHammer #2 per §7's board
table, under Brian's typed go-ahead naming the CHIPID and each step. Risk set
(irreversible).

**S7. Sitting release v1.** The Sitting image v1 ships: S1's configuration with U4's
real `mr-gui` built with `sitting`, reproduced by two builders, A0d's checks run on its
invocation, packed as S3's release file with the pinned F9 image. Depends: S3, U4, A0d,
F9. **Irreversible**: signing it with the release key needs Brian's typed go-ahead
naming the release hash (S3's rule). Done when: two builders produce the same image
hash; S3's refusal tests pass on this release; the release boots on the target
laptops. R2 rehearses with this release, and R4 publishes it.

**S5. Payload writer and wipe.** Packs exactly the manifest (from A10), with the
custody check that needs no code first; writes in BOOTSEL, `picotool load --verify`,
PD boot, digest compare, then the wipe payload over the region, and the
overwrite-failed custody tick. Depends: A6, A10, S4, F1. Done when: tested on the
emulator's reader and on a provisioned SeedHammer, including a refused 256-record
payload and an induced overwrite failure.

**S6. Sitting flows.** Seed sitting (with the fork), closing sitting runs and their
codes, holder sittings (`--seat-lines` for sealed or executor-mode heirs; a kit run and
`sc:` for open heirs and co-signers), other sittings (§4.6.6: load from plate, plate
re-check, policy, spending line, address check, restore spending wallet), the hot child
on the fallback. Depends: S2, M0d, M0g, F2 to F5, A10. Done when: each closing and
holder run returns the A7 code that the online app's A9 recomputes, on the M15 set; each
other sitting has a test on the M15 set. Risk set.

### Lane U0: guide content (before G)

**U0. Guide content and facts.** Every user-facing guide text the spec puts on the app:
the shopping list, Coldcard and Jade menu paths (BIP-85, explorer, USB off, Seed
Vault), the button route, stick-writing commands per OS, "never Import Codex32", the
custody and condemned texts, the accessibility statement. Each external fact carries
its source in a fact table and is checked against authoritative text (vendor docs,
firmware changelogs) by a separate review lens. Depends: H0 for the hardware rows.
Done when: a test finds every guide string the spec quotes, verbatim; the fact review
is at 0 Critical / 0 Important. Screens U3 to U6 and the release (R1, R2) depend on it;
a firmware bump (risk 10) re-runs its fact check.

### Gate G: the GUI framework

Brian decides the framework from the framework thread's report: the Slint spike's look
(done) and its reproducible build on all three platforms (in progress), against the
fallbacks (iced, Tauri). Also the Slint licence choice. Only U1 to U6 waits on G (and
A0's final toolchain number, and S1's accessibility re-check). Lanes H, M, E, F, A, S
and U0 do not. Done when: Brian's choice is recorded here and the framework's
reproducible build passes on all three platforms.

### Lane U: screens (framework-neutral here; made concrete after G)

Each screen renders lane A's models and holds no rule of its own; a rule found missing
goes back to lane A or M first.
- **U1.** Shell: theme tokens (UI §5), navigation (§6), profiles and networks (§4.2),
  the secret-field widget (zeroizing buffer from A5, capture and accessibility
  exclusion with the opt-in, masking, spellcheck and IME off), the guard on ordinary
  fields (refuse and clear 6+ BIP-39 words or `ms1`, clear the clipboard after a paste;
  M0f), the BOOTSEL warning (A8), accessibility rules (§5.5, §10.1). Depends: G, A5,
  A8, M0f.
- **U2.** Dashboard (§7), epoch horizon, D-items, Receive with hand-out refusals and
  their ways out, spending wallet send. Depends: G, U1, A2, A4.
- **U3.** Create wizard steps 1 to 9, rendering A9's gates, verdicts and texts.
  Depends: G, U1, A9, A10, A3b, H0, U0, M0e (or §9 item 6's fallback).
- **U4.** Sitting-mode screens (in S1's image). Depends: G, U1, S2, S4, S5, S6, U0.
- **U5.** Recovery manual pages (M0g `manual_commands`), reminders and calendar export
  (A11), printed pages (A11). Depends: G, U1, A11, M0g, U0.
- **U6.** Open a setup from its plates (M0g), a new setup from the existing bundle
  (§12), several setups, the compromise flow (§7; M0g, A2). Depends: G, U1, A2, A4,
  M0g, U0.
Done when, per screen: behaviour tests headless (the framework's testing backend);
screenshot checks against the mockup tokens; an automated contrast check (text
4.5:1, controls 3:1); a minimum-target assertion (44 px); a keyboard-only traversal
test with the focus ring visible; an accessibility-tree dump where every icon-only
control has a name and secret widgets are absent by default.

### Lane R: release

- **R1. Release builds.** Reproducible builds for Linux (tarball, AppImage, .deb with
  udev rules; D3 per §9 item 11), Windows and macOS, detached signatures, multi-builder
  SHA256SUMS (RECOMMENDATION.md), the tip anchor refreshed. Depends: U1 to U6, U0, A0,
  §9 item 4, A0d. **Irreversible**: signing the artifacts (detached signatures, Apple
  Developer ID and notarization, Windows certificate) needs Brian's typed go-ahead
  naming the artifact hashes. Done when: two builders match on every unsigned artifact;
  signatures verify; A0's codec check, A0d's D13 checks and U0's verbatim-string test
  pass on the release invocation.
- **R2. Signet rehearsal (v1.0.0).** Depends: R1, S7, S4, S5, S6, F9, E3b, U0, U3 to
  U6, M0e (or the fallback). A written checklist, split into agent steps (journeys over
  the app) and Brian's hands-on steps (signers, engraver), each with the M15 seeds on
  Coldcard (Jade only if §9 item 3 allows):
  - Create on `3of5-2heirs` and on `owner-heir`, end to end;
  - every step-7 failure branch provoked once; the image-check failure rows on a Pico
    Plus 2 or the emulator;
  - a holder sitting for a sealed heir (`--seat-lines`) and for an open holder (`sc:`);
  - a second setup from the existing bundle (shared hot child, plate-only load);
  - the compromise flow (0) to (4), with real sweeps by signers;
  - an edit after engraving through `plates_to_destroy`, and an Abandon;
  - a closing sitting resumed across two sessions;
  - an engraving queue cut into two payloads, with an induced wipe failure;
  - a hand-out refusal of each kind (reorder, short window), provoked on a regtest
    copy of the set where signet's horizon is too long, and a setup opened from its
    plates with its consents typed from the kit notes;
  - Open from plates on a clean computer; a spending-wallet send.
  SeedHammer per §7's board table, OTP steps under Brian's typed go-ahead. Done when:
  every checklist row passes, with result codes recorded.
- **R3. Mainnet rehearsal.** Brian's typed go-ahead, with seed provenance, the maximum
  amount and the sweep at the end decided by him (§9 item 7); seeds made fresh on his
  signers for this rehearsal, never the M15 seeds. Depends: R2. Done when: the
  checklist's mainnet rows pass and the funds are swept.
- **R4. Publish v1.0.1.** Brian's typed go-ahead naming the release. Publishes R1's
  app artifacts and S7's Sitting release together. Depends: R3, S7. Done when: the
  published hashes equal R1's and S7's two-builder hashes.

## 6. Order and critical path

Edges (A → B means B depends on A), taken from each phase's Depends line:

| Phase | Depends on |
|---|---|
| M-1 | — |
| H0 | M-1, A3a |
| M0-pre | M-1 |
| M0a | M0-pre |
| M0b | M0a, A9a |
| M0c | M0b |
| M0d | M0c |
| M0e | mr1 spec change, M0b, M0d |
| M0f | M0b |
| M0g | M0c |
| E1 | M-1, E2 |
| E2 | — |
| E3a | — |
| E3b | E3a, E4, H0 |
| E4 | Brian |
| F1 | E1 |
| F2, F3, F4, F6 | A7 |
| F5, F7 | — |
| F9 | F1 to F7, E4 |
| A0 | — |
| A0d | A0, M0d |
| A1 | M0b |
| A2 | M0b, M0c, M0g, A1 |
| A3a | A0 |
| A3b | A3a, M0b, H0 |
| A4 | M0b, A1 |
| A5, A8 | A0 |
| A6 | A0, E1, E2, M0b |
| A7 | A0, M-1 |
| A9a | M-1 |
| A9 | M0c, M0g, A7, A2 |
| A10 | A6, A7, M0b, M0f |
| A11 | A2, A7, M0f |
| S1 | A0, E3a |
| S7 | S3, U4, A0d, F9 |
| S2 | S1, A7, A10, H0 |
| S3 | S1, F9 |
| S4 | E3a, E3b, S3, A7, A9, H0, A0d |
| S5 | A6, A10, S4, F1 |
| S6 | S2, M0d, M0g, F2 to F5, A10 |
| U0 | H0 |
| G | Brian |
| U1 | G, A5, A8, M0f |
| U2 | G, U1, A2, A4 |
| U3 | G, U1, A9, A10, A3b, H0, U0, M0e or fallback |
| U4 | G, U1, S2, S4, S5, S6, U0 |
| U5 | G, U1, A11, M0g, U0 |
| U6 | G, U1, A2, A4, M0g, U0 |
| R1 | U1 to U6, U0, A0, A0d, §9 item 4 |
| R2 | R1, S7, S4, S5, S6, F9, E3b, U0, U3 to U6, M0e or fallback |
| R3 | R2, Brian |
| R4 | R3, S7, Brian |

Every phase is upstream of R4 except F8 (after v1). No cycle: E3a owns the picotool
pin that S1 consumes, and A3a's recorder is what H0 uses, so neither pair waits on the
other.

Long poles to R2: (1) the fork: M-1 → E2/E1 → F1 → F9 (also behind E4 and F2 to F7) →
S3 → S4 → S5 → U4 → R1 → R2; (2) the library: M-1 → M0-pre → M0a → M0b → M0c → M0g →
A2 → A9 → S4 and U3; (3) the mr1 spec change behind M0e; (4) Brian's bench time (H0,
E3b, S4's real board, R2), which gates (1) and (2) through H0 and E3b. Start at once and
in parallel: M-1, E2, E3a, A0, then A3a, A7 and F5, F7; E4 and the §9 items go to Brian
now.

## 7. Testing

- **Vectors are the contract**: mr-codec's corpus (re-minted at M-1 for 270028'), me's
  container vectors and `refugium-codes` vectors bind the Rust app, the Sitting and the
  Go fork.
- **Golden corpus** (M0-pre) for every move out of `mr-cli`.
- **Regtest** (Core 31.1 and 26.0 on the self-hosted runner) for the node, watch
  wallet, PSBTs and the dashboard model.
- **Emulator** (`cmd/emu`) for every fork flow before hardware.
- **Signers**: transcripts recorded in H0 replayed through A3a's mock; Jade's QEMU
  emulator; hardware in H0 and R2.
- **Signet rehearsal** (R2) with the public M15 seeds; never real seeds in tests.
- `cargo nextest run --locked`; `[profile.test] opt-level = 2` keeps debug assertions.

**Board table.** Rehearsal consumables: 4 MB Pico 2 boards for OTP-only rehearsals
(E3a, rehearsal profile); 16 MB RP2350B boards at A4 (Pico Plus 2 W today) for S4's
rehearsal after the retail-mimic preparation, since `0x10E00000` aliases on a 4 MB
part. SeedHammer #1 to #3 already trust `846aa289…` in
slot 1, so their key burn is done; what remains per board is `DISABLE_OTP_BOOT` and,
if §9 item 14 allows, `KEY_INVALID`. No real-board OTP write happens before E4 is
decided. Then, if E4 keeps `846aa289…`: #1 for H0 (no OTP write) and E3b; #2 for S4's
real-board run and R2; #3 stays untouched as the reserve, and if R3 needs it, S4 runs
on it first under Brian's go-ahead. If E4 picks a new key, boards #1 to #3 could take it
only in slot 2, which the spec's expected OTP state does not allow, so §9 item 10 asks
Brian whether to buy new boards or change that state.

## 8. Risks

1. **The fork lane is the long pole**: nine features, Rust-first, two languages, then
   a release. Mitigation: A7 early (it now owns the printed grouping, so F6 no longer
   waits on M0g), F5 and F7 at once, and the release decision (E4) asked now.
2. **Fork release model undecided** (E4) blocks F9, S3, S4, E3b and the boards.
3. **Codec copies**: md-codec (mr 0.48.4, me 0.47) aligned by E2; mr-codec and
   mk-codec held to one copy by A0's check; ms-codec stays at two copies (0.9 and git
   0.10) with no type crossing, which A0's check documents. If a later change makes an
   ms-codec type cross, aligning mr-codec on ms-codec 0.10 is a normative change with
   re-minted vectors and needs its own FOLLOWUPS pair.
4. **OTP steps are irreversible and untested on SeedHammer** (E3b, S4); only three
   boards, all keyed to `846aa289…`.
5. **M0 size**: a large move; the golden corpus (M0-pre) is the net, phases are small,
   each reviewed.
6. **Jade PIN server** (UI §14 item 3) undecided: Jade stays off by default.
7. **Reproducible builds** not yet proven for the GUI framework (gate G) or the
   Sitting image as configured (S1).
8. **The mr1 hot-child spec change slips** (M0e), and with it the default journey's
   spending wallet. §9 item 6 sets the fallback.
9. **Hardware unknowns** (H0): a negative answer forces spec changes; H0 runs early so
   they land before U3.
10. **async-hwi is pre-1.0** and Coldcard Edge firmware drifts: pin versions; H0's
    transcripts are re-recorded and U0's fact check re-run at each firmware bump.
11. **Fork upstream drift**: the fork rebases on upstream SeedHammer; each rebase
    re-runs the emulator vectors and F7's build test.
12. **Spec churn**: the UI spec is at draft 19; its Minors go to a separate thread.
13. **No effort estimate**: the cut line (§1) decides what waits.
14. **Brian's bench time** is on the critical path (H0, E3b, S4's real board, R2, R3):
    each bench session is planned in advance with its checklist, so one visit covers
    every row it can.

## 9. Decisions for Brian

Asked now (each blocks something):
1. The GUI framework (gate G), when the framework thread reports.
2. The fork's release and key model (E4): who holds the fork key, how it rotates, how
   releases are proved.
3. Jade's PIN server (UI §14 item 3), and whether H0 may use it on a test device.
4. Signing identities for releases (Apple Developer ID, Windows certificate), and the
   Sitting release's minisign key holder.
5. Pico 2 and 16 MB RP2350B (Pico Plus 2 W) boards as consumables: their OTP burns, the retail-mimic
   preparation included, need no per-board go-ahead (*default*).
6. If the mr1 hot-child spec change slips: v1 ships with the hot child minted in a
   sitting from the parent seed (as mr does today), or v1 waits (*default*: wait).
7. Mainnet rehearsal (R3): seed provenance, maximum amount, sweep; publishing v1.0.1
   (R4).
8. (settled 01:55) T2 Macs not supported.
9. (settled 01:55) Driverless network hardware counts as off.
10. If E4 picks a new fork key: buy new SeedHammers for testing, or allow slot 2 in the
    expected OTP state.
11. D3 Linux packaging, still *pending* in the spec (default: the recommendation).
12. The security contact named in release notes (UI §4.4), and any override flag the
    A9a table marks for a ruling.
13. Typed go-aheads for each irreversible step: OTP writes (E3b, S4, R2, R3), signing
    under the fork key (F9), signing a Sitting release (S3, S7), signing the app's
    release artifacts (R1), mainnet funds (R3), publishing v1.0.1 (R4); board by board
    and step by step.
14. Whether `KEY_INVALID` (the Advanced hardening, which rules out any later key in
    slots 2 and 3) may be burned on test boards #1 and #2 (*default*: not on #1 to #3).

## 10. Fold tables

### R0


| Finding | Fold |
|---|---|
| A-I1 byte-identical net | M0-pre golden corpus; M0a to M0g exits on it |
| A-I2 / B-C2 F1, F6, F7 and the fork release off the graph | F9 fork release; edges F1→S5, F6 from M0g, F1 to F7→F9→S3; cut line §1 |
| A-I3 / B-I3 M0e dead end | Exit; edges to U3, R2; FOLLOWUPS id; §9 item 6; risk 8 |
| A-I4 / B-I7 spec items left to the plan | §3a; H0 |
| A-I5 `mlockall` | A5 page-locked arena, 8 MiB test |
| A-I6 picotool version | One pinned picotool (S1), E3a re-verifies |
| B-C1 safety logic only in screens | A9 wizard and safety model; U3 renders |
| B-I1 graph edges | §6 edge table; lane A fans from A0; E3 split into E3a/E3b |
| B-I2 OTP gating and boards | Irreversible rule in §5 notation; E3b, S4, R2, R3; §7 board table; §9 items 5, 10, 13 |
| B-I4 compromise, Open from plates, manual pages | M0g calls; A2 waypoint |
| B-I5 missing exits | Every phase has Done when |
| B-I6 plan-stick format | A10 |
| B-I8 holders | A7 holder codes, F2 holder entry, A9 holder gates, S6 holder sittings, A11 holder plan |
| B-I9 Advanced and Manual surface | A9a flag table into M0b; §9 item 12 |
| B-I10 D13 mechanism | A0 `sitting` feature and symbol test |
| B-I11 guide content | U0 with a fact review |
| B-I12 rehearsals and release | R2 checklist and Depends; R3 go-ahead; R4 publish |
| B-I13 accessibility | U exit checks; S1 Orca |
| B-I14 errata through the spec's review | §3 preamble; §9 items 8, 9 |
| B-I15 cross-repo owners | §4 owners and FOLLOWUPS ids |
| A-M1 / B-I15 codec copies | E1, A0 CI check, risk 3 |
| A-M2 E2 aes-gcm | E2 keeps the sealed path |
| A-M3 no simulators | A3 transcripts, Jade QEMU |
| A-M4 / B-M3 Core floor | A1 tests 26.0 and 31.1, refuses 25.x, split chains |
| A-M5 corepc note | §2 |
| A-M6 erratum 12 | Trailer at offset N |
| A-M7 erratum 7 | Decided; S4, E3a |
| A-M8 `NetworkNotGiven` | Erratum 1; M0b required network |
| A-M9 / B-M2 manual rule for M-1 | §4 |
| A-M10 graph errors | §6 |
| A-M11 SBAT | Erratum 9; S1 |
| A-M12 Q35 signer test | H0 |
| A-M13 R2 Jade | R2 conditional |
| A-M14 matcher thresholds | M0f parameters and tests |
| B-M1 G scope | Gate G text; S lane note |
| B-M4 calendar and print | A11 |
| B-M5 raw OTP rows | E3a, S4 |
| B-M6 / A-N4 BOOTSEL ids | A8 |
| B-M7 verifier and estimates | S3 verifier; A9 estimates |
| B-M8 F behind E4 | Lane F note; only F9 waits |
| B-M9 Jade advisory | A3 gate |
| B-M10 / A-N3 toolchain | A0 |
| B-M11 ordinary-field guard | U1, M0f |
| A-N1 PR 32/33 | Erratum 4 |
| A-N2 / B-N1 test counts | "full suite at the M-1 head" |
| A-N5 Liana | §2 drops it |
| B-N2 v1.0.0 | §1 versions |
| B-N3 graph | Edge table |
| B-N4 "see F7" | Erratum 7 decided |

### R1 (Important findings; Minors and Nits go to a separate thread)

| Finding | Fold |
|---|---|
| A-I1 heuristic erase | §3a explicit range; S4 tests an 8 MiB boot-page copy |
| A-I2 4 MB rehearsal board | Pico Plus 2 for S4; planted-payload test; §7 board table |
| A-I3 / B-I3 D13 feature and test | M0d `sitting` feature in mr-codec; E1 `default-features = false`; A0 feature-graph check with positive control; R1 re-runs it |
| A-I4 ms-codec copies | A0 codec check names the exception with its reason; risk 3 |
| A-I5 / B-I1 / B-I6 graph dead ends | §6 table rewritten; S4→S5→U4→R1→R2, U0→U3 to U6, R1, R2; H0→S2, S4; E3a owns the picotool pin |
| A-I6 shim route | Not in v1 (erratum 9, UI draft 19) |
| B-I2 signing and publication | Notation; F9 and S3 gated; §9 item 13 |
| B-I4 hand-out | M0c `hand_out`; A2 consents; UI draft 19 §7 Receive and step 4 |
| B-I5 printed grouping | A7 owns it (over `chunked`); F6 and A9 consume; critical path restated |
| B-I7 transcripts | A3a recorder and mock; H0 records; A3b replays |
| UI-R17 I1 to I4 | UI draft 19: Receive consents and ways out; `--check-all-epochs` at step 4; white-label values recorded per board revision by H0; modem drivers left out and counted |

### R2 (Important findings; Minors and Nits go to a separate thread)

| Finding | Fold |
|---|---|
| A-I1 boot ROM can refuse the erase or read | S4: refused range = unknown image, condemned; `FLASH_DEVINFO` checked; partition-table test; UI draft 20 §4.4 |
| A-I2 A0 and S1 use M0d's feature early | A0d (Depends A0, M0d); S1 placeholder without the feature until A0d; H0 no longer waits on M0d |
| A-I3 one `Seed` type | M0d draws the boundary by module; `hot_public_record` the one online seed call; A0d public-API listing |
| A-I4 one mr-codec forces me commits | E1 injected validator, me library has no mr-codec; E2 md-codec bump rule |
| A-I5 Pico Plus 2 fails the precheck | S4 retail-mimic preparation, A4 stepping, PD row on SeedHammer #2 only; E3a rehearsal profile; §9 item 5 |
| B-I1 no shipped Sitting release | S7 Sitting release v1; R2 and R4 depend on it |
| B-I2 R1 signing ungated | R1 go-ahead; §9 item 13 |
| UI-R18 I1 window refusal | Erratum 4; UI draft 20 §7 by kind |
| UI-R18 I2 consents lost on restore | Erratum 4; UI draft 20 §12 reads the kit-note lines; "consent now" prints a kit-note line |

### R3 (Important findings; Minors and Nits go to a separate thread)

| Finding | Fold |
|---|---|
| A-I1 A4 Pico Plus 2 not buyable | 16 MB RP2350B at A4 (Pico Plus 2 W today); mimic refuses a non-A4 board first; §3a, §7, §9 item 5 |
| A-I2 D13 boundary by module | M0d gates item by item (constructors, `Xpriv` BIP-85, `letter_check` split); A0d bans the types in inputs and outputs, allowlists string and byte inputs, pinned nightly for rustdoc JSON |
| B-I1 refusal-by-kind untested | M0c returns the longest lead; M0g consent-line parser and composer; A2 tests each branch and the restore state; R2 rows |
| B-I2 `FLASH_DEVINFO` has no source | H0 reads it (and `BOOT_FLAGS0`, `CRIT1`, page locks); E3a lists it; mimic writes H0's raw values (R3-A m4); S4 provokes a mismatch |

### R4 (Important findings; Minors and Nits go to a separate thread)

| Finding | Fold |
|---|---|
| A-I1 parser can switch off the open-member check | M0g parser outputs only the three stored consents, never `--open-slot`; composer's own line round-trips; end-to-end test that the confirmation is still asked; UI draft 21 §12 |
| A-I2 slot-1 rehearsal key breaks S4's rehearsal | Mimic leaves slot 1 empty; S4 mimic profile burns a rehearsal key and expects it |
| R5-I1 mimic profile ungated | S4: `rehearsal` test-only feature absent from release builds (A0d); mimic profile only on listed rehearsal CHIPIDs, refuses the fork key; production profile refuses listed CHIPIDs and the rehearsal key; each gate provoked in S4's Done-when |
