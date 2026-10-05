# IMPLEMENTATION PLAN — Refugium Wallet desktop app (`mr-gui`) v1

> **Status: DRAFT 2 (2026-10-05).** Draft 1 (117abda) was reviewed in round R0 (lens A,
> facts: 0C/6I/14M/5N; lens B, coverage and sequencing: 2C/15I/11M/4N; reports
> `design/agent-reports/PLAN-R0-A.md`, `PLAN-R0-B.md`). Draft 2 folds every finding;
> the fold table is §10. Brian asked for the plan on 2026-10-05 01:08 ("Start plan
> then!"), after agreeing that it is written without a GUI framework: everything below
> the screens is planned in full, and a framework gate (G) stands before the screens.
> Process: this plan is reviewed to 0 Critical / 0 Important before any code. Each
> phase is re-validated against the tree immediately before its implementer starts
> ("what did the last phase falsify here?"). One implementer per phase, tests first,
> then an independent adversarial review of the whole phase diff, then the fold.
> Verbatim reports go to `design/agent-reports/`.

## 0. Baselines

| What | Where | Revision |
|---|---|---|
| UI spec | `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` | draft 17, d2cd925; draft 18 folds §3's errata and is fold-checked before this plan's next round, which re-bases here on it |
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

These go into UI spec draft 18, which is fold-checked by its own review (as R15 and R16
were) before this plan's next round; the plan then re-bases on draft 18. Errata 10 and
11 change what the user is told, so Brian acknowledges them (§9 items 8 and 9); until
then draft 18 marks them *pending*.

1. **Purpose number.** mr1 master puts Pr = 270028 on the card and retires
   `MainnetUntilPr`, the mainnet hand-out warning and `NetworkNotGiven` (a run with no
   `--network` is a mainnet run; `TlvHandoutNetworkNotGiven` added) (UI §4.2, §4.4
   "Blocker", §14 item 5). Path becomes `m/270028'/coin'/(32r+i)'/…`. The app always
   passes a network; the library API takes it as a required argument (M0b).
2. `--seat-lines` and "seat key:" are built (UI §14 item 5).
3. Core RPC over 127.0.0.1 with the cookie file, not a Unix socket; minimum Core 26.0;
   descriptors imported split by chain (§4.2).
4. Hand-outs (`member`/`address`, at step 9 and any step-4 draft that hands out) refuse
   a later-deposit reorder without `--reorder-slot` (mr1 PR 32, kept at every hand-out
   by PR 33); guard cap at two horizons, `--check-all-epochs` for the full sweep (PR 32).
5. mr mints no mk1 strings today; `create` from the library will (§4.1 table gains
   `mint_mk1`, and `export_descriptors` for the watch wallet).
6. The payload digest comes from the packed blob; the online app enforces 255 records
   (§4.4).
7. The fork's NFC `lock-boot` and QA commands are removed in the Refugium build (§14
   item 8). The image check and provisioning compare `USB_BOOT_FLAGS` and the
   white-label rows with the retail state recorded in the hardware inventory; any
   override (it can change the BOOTSEL USB id) counts as an OTP mismatch, so the
   engraver is condemned (§4.4).
8. Secret text fields are a custom widget (§10.1); macOS capture exclusion is "asks the
   OS to exclude" (a known ScreenCaptureKit gap); Linux cannot.
9. Secure Boot: off by default on the offline computer; Debian's shim plus an enrolled
   Refugium key (MOK) as an Advanced route, whose GRUB and kernel carry SBAT metadata;
   the guide notes that the Microsoft CA a laptop trusts decides whether it boots;
   never Refugium's own shim (§4.6.2).
10. *Pending Brian* (§9 item 8): T2 Macs are **not supported** as the offline computer
    in v1 (default), instead of "external boot with No Security" (§4.6.2).
11. *Pending Brian* (§9 item 9): network refusal on the Sitting image. Radios have no
    driver, so "network hardware present with no driver bound counts as inert; any
    bound network driver, or any network interface other than loopback, refuses"
    (§4.6.2). The refusal keeps no override.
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
| Whole-flash erase and the top sector (§4.4) | `picotool erase` with no range erases all flash, top sector included (picotool 2.3.1 `main.cpp`: "Erase all of flash memory. This is the default"); S4 uses it and checks with a full `picotool save -a` dump | Dump on a Pico 2 shows all 0xFF |
| Button wiring, and whether the case must be opened (§4.4) | H0 on SeedHammer #1 (no OTP write) | H0 row recorded; spec text updated if the case must open |
| Edge miniscript explorer route (§4.3) | H0 | H0 row; guide text in U0 |
| Coldcard USB data off without a reboot (§4.6.3 item 4) | H0 | H0 row |
| Export, registration, address display and signing at `m/270028'` on Coldcard and Jade (mr1 Q35 signer test) | H0, early, before U3 | H0 row per device |
| Coldcard Q SeedQR temporary-seed fingerprint check (§8 step 7, Advanced) | H0 | H0 row |
| 96-digit Standard SeedQR within the fork's QR size cap | F5 | F5 vector |
| Write-protect stick models (§4.6.2, Advanced) | H0 tests candidate models with a raw write; S2 lists the ones that passed | H0 row; S2 list |
| KDF, passphrase strength floor, auto-lock (§10.3) | A5: Argon2id, 256 MiB, 3 passes, 1 lane, raised until one unlock takes at least 1 s on the slowest supported machine; floor: zxcvbn score 3 or more and 12 characters or more; auto-lock after 10 minutes idle and on system sleep | A5 tests and benchmark |
| T2 Macs (§4.6.2) | §9 item 8 (default: not supported) | Draft 18 text |
| White-label rows (§14 item 8) | Erratum 7 | S4 test |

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
mandatory). **Irreversible steps** (OTP writes on a SeedHammer, mainnet funds,
publication) each need Brian's typed go-ahead naming the board's CHIPID or the release,
and the step.

### Lane H: hardware confirmations (refugium-wallet, early)

**H0. Hardware confirmations.** One row per item in §3a marked H0, run on test devices
with the M15 test seeds on signet, no OTP write: the button route on SeedHammer #1, the
Edge explorer route, Coldcard USB data off, export, registration, address display and
signing at `m/270028'` on Coldcard Mk4/Edge and Jade (Jade with its PIN server only if
§9 item 3 allows it on a test device), the Coldcard Q SeedQR check, write-protect stick
models. Depends: M-1 (vectors at 270028), Brian at the bench. Delivers: a table (item,
device and firmware, outcome, the spec text it confirms or changes). Done when: every
row has an outcome; any negative outcome is filed as a spec change before U3 starts.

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
24-word default and the 12-word override (D15) are library rules. Long runs take a
cancel flag and report progress. Input: the flag-disposition table (A9a). Depends:
M0a, A9a. Done when: the full `mr-cli` suite at the M-1 head passes and the golden
corpus is byte-identical with `mr-cli` rebuilt on the call; new tests for collect mode
(a draft with N problems returns N), cancel, a refusal without a network, and the
12-word refusal without the override. Risk set (minting).

**M0c. Checks as structured calls.** `verify_set`, `verify_plate`,
`closing_checklist` (structured items, not shell lines), `plates_to_destroy` (new),
`index_check`, `letter_check`, `current` (already library), `build_kits` (already
library). Depends: M0b. Done when: golden corpus byte-identical; new tests for
`plates_to_destroy` over every UI spec §8.2 change kind. Risk set.

**M0d. Sitting calls.** `seat_records` (one composite call), `hot_child` (parentage
check and public record), `verify_set` with seeds and passphrases (closes FOLLOWUP
`mr-m11-passphrase-prompt`; if the spec needs a ruling first, `mr-gui-verify-passphrase-ruling`
gates this item), the child-detection re-check, seat-key lines for holders. Depends:
M0c. Done when: one test per UI §4.1 sitting-call row, including child detection, a
wrong child, and the passphrase-seed fallback, on the M15 seeds. Risk set.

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
text or not at all: BIP 388 policy text and `member --as policy` (the `sc:` line); the
chunked-card layout (N strings per card, for A6, F6 and step 7); `repair` and the count
of differing characters between two strings (step 7); the `@j` seat-number mapping;
`compromise_plan` (which setups a compromised seed fills, the destinations the library
allows, the `--compromised`/`--sibling`/`--retire-child` inputs for the new set);
`manual_commands` (the mr1 §7a commands filled in for a setup); `rebuild_from_plates`
(card plus mk1 strings to members and watch descriptors). Depends: M0c. Done when: each
call has tests against the M15 vectors, and the CLI paths that already exist are
golden-corpus byte-identical. Risk set.

### Lane E: mnemonic-engrave (cross-repo)

**E1. mr1 record class.** `Class::Mr` with its packed string form (one record per
chunk, canonical lowercase), partial-set rule, vectors, spec §3.3 amendment, R0 loop.
me validates mr1 strings through `mr-codec` by git rev; the rev matches the app's.
Depends: M-1 (string layer stable), E2 (one md-codec). Done when: the vectors pass in
me, and the app's CI check (A0) finds exactly one `mr-codec`, one `md-codec` and one
`ms-codec` in the resolved graph. Risk set (normative admission).

**E2. Library surface for the app.** Region padding as a library function; clap and
rpassword moved out of library modules; a `[features]` table with a lean default;
`sysw::pack` and `open` keep AES-256-GCM (the sealed path stays, aes-gcm is small); an
md-codec pin equal to mr's. Depends: none. Done when: `refugium-wallet` builds against
me with the lean features and one md-codec; me's own tests pass.

**E3a. OTP tooling and rehearsal.** `DISABLE_OTP_BOOT` write and read-back, `KEY_INVALID`
0xC as an accepted state in the rehearsal script and its `--sh2-verify-valid` mode, the
precheck UI §4.4 lists (page locks, `ENABLE_OTP_BOOT` clear), raw reads of all three
copies of each boot-flag row (picotool's majority vote hides unequal copies), and
`USB_BOOT_FLAGS` plus the white-label rows (erratum 7). Uses the pinned picotool
(S1). Depends: none. Done when: the whole sequence passes on Pico 2 boards, including
an injected unequal copy that the check refuses. Pico 2 boards are consumables bought
for rehearsal; their burns need no per-board go-ahead (§9 item 5 confirms).

**E3b. First real SeedHammer.** E3a on SeedHammer #1. Depends: E3a, E4 decided, H0's
button row. **Irreversible**: Brian's typed go-ahead naming the board's CHIPID and each
step (key burn, `DISABLE_OTP_BOOT`, `KEY_INVALID`). Done when: the read-back matches
the expected OTP state. Risk set.

**E4. Fork release and key model.** Decide Model B (who holds `846aa289…`, rotation,
revocation), a `copy-signature` that proves a signed UF2 is the reproducible build plus
a signature under the fork key, and a release procedure. **Brian decides** (§9 item 2),
and the outcome decides whether boards #1 to #3, which already trust `846aa289…` in
slot 1, stay usable (§7 board table). Depends: none.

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
- **F6. Public plates in numbered, countable groups**, in the chunked-card layout
  (M0g). Depends: M0g. Done when: group-numbering vectors that the step-7 spot-check
  (A9) uses.
- **F7. Refugium build profile.** NFC off while a secret is held (single-sig verify's
  NFC gatherer included); `lock-boot` and the QA command removed; BIP-39 passphrase
  entry off in the seed sitting. Done when: a build test asserts both commands are
  absent from the binary, and an emulator test shows NFC off from seed entry to
  power-off.
- **F8 (after v1).** Loading a seed from its plate, `seat_records` checks, closing runs
  on the SeedHammer (each against mr-codec vectors).
- **F9. Fork release.** A signed UF2 under E4's model, its reproducible unsigned build,
  a fork `copy-signature` proof, and the hash the Sitting release pins. Depends: F1 to
  F7, E4. Done when: a second builder reproduces the unsigned image and
  `copy-signature` verifies the signed one; F7's build test passes on the release.

### Lane A: app crates (refugium-wallet, no window)

Lane A fans out from A0; within it only the stated Depends hold.

**A0. Workspace and builds.** Cargo workspace; a toolchain at or above the GUI's need
(slint 1.18.1: 1.92), with mr-codec's tests also run on it (1.85 is its floor, not a
cap); vendored dependencies; the miniscript `[patch]` repeated; the Nix flake building a
headless binary for Linux, Windows (mingw) and macOS (universal); `cargo nextest` on
the self-hosted runners; a reproducibility check (two builders, same SHA256SUMS) from
day one; a CI check that the resolved graph has one copy each of `mr-codec`,
`md-codec` and `ms-codec`. **D13 mechanism**: the seed-taking calls (`seat_records`,
`verify_set` with seeds, `hot_child`, plate loading) live behind a cargo feature
`sitting` that only the Sitting image's build enables; the online release binary is
built without it, so it has no entry point that takes a cold seed, BIP-39 passphrase or
ms1 string. Depends: none (the toolchain number is fixed after G; until then 1.92).
Done when: two builds of the headless binary match on each platform; a test over the
online build's symbol table finds no `sitting` entry point.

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
state per epoch, the used-index store, the hot-balance ceiling, D-1 to D-5 items and
epoch status tags (Refresh soon, Move soon, Open), the epoch names (Origin, Roman
numerals, "(mr epoch n)", Arabic above XXXIX, accessible names), estimated dates when no
node is reachable (never amounts), the waypoint watch of the compromise flow. Depends:
M0b, M0c, M0g, A1. Done when: model tests from mr-codec vectors and regtest scenarios
(deposit, epoch roll, deadline near, compromise waypoint), and unit tests for the
epoch naming.

**A3. Signers.** `async-hwi` with Coldcard and Jade only; Jade behind a feature until
§14 item 3 is decided and Jade's own entropy advisories (§14 item 12) are checked.
Export at the Refugium path; registration with `registration_name` by USB and by
microSD / Virtual Disk file (with the delete-file prompt and the QR-import name);
the address view at an index (route from H0); signing by name, one PSBT per member;
Jade limits (wsh only, 16 registrations, 15 keys, 511 characters, depth 12); the load
schedule and device rules; the Coldcard firmware version read over USB (input to A9's
advisory rule). Depends: M0b, H0 (routes). Done when: tests against async-hwi's `HWI`
trait with a mock device replaying recorded Coldcard and Jade transcripts (recorded in
H0), plus Jade's QEMU emulator if its transport reaches it. Risk set (keys).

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
differs from the manifest's. Depends: A0, E1, E2, M0g. Done when: tests against me's
container vectors and a `3of5-2heirs` set, including a 256-record queue refused.

**A7. Codes crate (`refugium-codes`).** The check-sheet word list (disjoint from
BIP-39), plan id as 4 words, plate result codes, closing-run codes, holder run codes
(kit-sheet digest and seat number in place of plan id and card digest), the image-check
code (and its holder form: holder id and seat number, no session number), CHIPID check
characters, the policy check, the address lines. Pure functions with JSON vectors, so
the fork (F2, F4) and the Sitting compute the same codes. Depends: A0. Done when:
vectors published, holder variants included; property tests (no collisions in small
spaces, words disjoint from BIP-39).

**A8. BOOTSEL watcher.** `nusb` hotplug watch for `2e8a:000f`, the RP2040 BOOTSEL id
`2e8a:0003` and the fork's runtime id, raising the UI spec §4.4 warning, which says
detection comes after the fact. Depends: A0. Done when: tests on Linux; manual check on
Windows and macOS.

**A9a. Advanced and Manual surface.** A flag-disposition table for every `create`
override flag (offer in Advanced, hide, or refuse, with the reason; those needing a
policy ruling go to Brian, §9 item 12), and Manual mode's template entry and library
admission. Depends: M-1. Done when: the table covers every `CreateArgs` field (a test
fails on a new field without a row) and is an input to M0b.

**A9. Wizard and safety model.** GUI-free and independent of G. Owns, as pure state and
predicates:
- every §8.1 gate, and the §8.2 draft/live state machine, edits through
  `plates_to_destroy`, retire, resume and the abandon list;
- session numbering per Start/Resume, and the lost or refused code texts;
- the engraver registry: CHIPID, state (provisioned, retired, condemned), custody
  ticks, misengraving count, and "ms1 plates wait for a newly provisioned SeedHammer";
- the exposure ledger, fed by image-check and spot-check outcomes: seeds exposed →
  remake if unfunded, move if funded; a rogue key decides exposure by itself;
- the step-7 spot-check: random groups named as on the steel (F6), re-read, further
  groups, the whole typed plate, the differing-character count (M0g), one confirmed
  difference = one misengraving, more or a second = condemned plus every seed remade;
- the Coldcard entropy advisory: the firmware floor table, the version read by A3, the
  three-answer question with "yes" and "I don't know" refused;
- Guided's refusal of one seed across two holders' roles; letters typed against
  exports; a reused seed matched by fingerprint; letter conflicts; "letters free N of
  16"; voiding remade seeds' keys on resume;
- holder gates: the holder's CHIPID report checked before their plan is issued, the
  outstanding-holder item, the holder closing sitting gating step 9;
- the "What you will need" estimates (typing, engraving hours, cycles) from the
  library's plan;
- the hot-child rules: first setup only, a second child refused, the hot seat rules.
Depends: M0c, M0g, A7, A2. Done when: one test per §8.1 bullet, per step-7 verdict
branch, per image-check failure row's outcome, and per advisory answer; a property test
that no sequence of events opens step 4, 8 or 9 with a code missing; a property test
that no event sequence funds a set with a seed in the exposure ledger. Risk set.

**A10. Plan-stick format.** A versioned file with a writer (online) and a reader
(sitting): plan id, draft revision, engraver CHIPID, payload manifest, seats' device
records, hot child's public record, public strings; the holder plan's content. The
result channel back (codes typed) carries nothing else. Depends: A6, A7, M0b. Done
when: round-trip tests; a foreign plan id and a stale draft revision are refused; any
secret-shaped field (M0f matcher) is refused by the writer and the reader.

**A11. Calendar and print export.** `.ics` events and the deadline sheet with the §11
field rules (no amounts, no "bitcoin", neutral titles); printable pages without names
or secrets (§10.4), the check sheet, kit sheets, the holder plan page. PDF rendering
from a layout the screens share later. Depends: A2, A7. Done when: unit tests for every
field rule and a test that no printed page carries a secret-shaped string.

### Lane S: the Refugium Sitting image

S1 to S6 hold no screens; the sitting's screens are U4.

**S1. Image.** NixOS image from the same flake on a stable nixpkgs with one pinned
picotool (2.3.1 by overlay, or 2.2.0-a4 if E3a finds 2.3.1's field names or `otp set`
copy behaviour differ in a way the runbook did not cover) shared by E3a, S4, the fork's
`nix develop` and the image: x86-64, BIOS and UEFI, network, Wi-Fi and Bluetooth
drivers compiled out, no swap, internal disks never mounted, Xorg kiosk with Orca and a
speech engine, fonts, `mr-gui` built with the `sitting` feature (a placeholder binary
until U4), picotool's udev rule. Secure Boot off by default; the Advanced Debian-shim
route with SBAT metadata (erratum 9). Depends: A0. Done when: two builders produce the
same image hash for this configuration; it boots on the target laptops (a used x86
laptop, an Intel Mac without T2), and the shim route boots on one; Orca speaks a
placeholder screen on each, with any audio fallback noted. The accessibility stack is
re-checked after G.

**S2. Sitting mode.** The network refusal (erratum 11; re-checked while running, blanks
secrets and stops); the "where secrets are shown" rules; power-off rules; plan sticks
read-only by name through A10; write-protect stick models from H0; the sitting drive;
result codes from A7; no secret ever written. Depends: S1, A7, A10. Done when:
fixture-driven sysfs/netlink tests for every network-up condition (bound driver,
interface other than loopback, hot-plugged adapter), each refusing and blanking; a
test that no file is written outside the sitting drive's allowed paths. Risk set.

**S3. Releases.** The release file of erratum 12 (image plus signed trailer); the
pinned fork image hash from F9 and the list of accepted earlier fork releases; the
offline check of a later release by the installed image; the small verifier for the
first stick (a static binary per OS, built by the same flake, also published as
commands per OS). Depends: S1, F9. Done when: a tampered trailer, a wrong signature, a
wrong N and a fork hash not in the accepted list are each refused; the verifier and
the per-OS commands agree on the vectors. Risk set.

**S4. Engraver provisioning and image check.** Wrappers around the pinned picotool:
CHIPID read, precheck (raw rows, three copies, `USB_BOOT_FLAGS` and white-label rows),
whole-flash erase (§3a), key burn with read-back before the valid bit, image install
and PD boot check, `DISABLE_OTP_BOOT` (and Advanced `KEY_INVALID`), page locks from
§3a, the flash map and OTP state check (no `MNEMSYSW` before a secret session), the
codes, every failure row; benign images (official by signature, listed earlier fork
releases, an interrupted install); the outcome of each row handed to A9's registry and
exposure ledger. Depends: E3a, S3, A7, A9. Done when: rehearsed end to end on Pico 2
boards with every failure row provoked; then on SeedHammer #2 per §7's board table,
under Brian's typed go-ahead naming the CHIPID and each step. Risk set (irreversible).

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
is at 0 Critical / 0 Important.

### Gate G: the GUI framework

Brian decides the framework from the framework thread's report: the Slint spike's look
(done) and its reproducible build on all three platforms (in progress), against the
fallbacks (iced, Tauri). Also the Slint licence choice. Only lane U1 to U6 waits on G
(and A0's final toolchain number, and S1's accessibility re-check). Lanes H, M, E, F,
A, S and U0 do not.

### Lane U: screens (framework-neutral here; made concrete after G)

Each screen renders lane A's models and holds no rule of its own; a rule found missing
goes back to lane A or M first.
- **U1.** Shell: theme tokens (UI §5), navigation (§6), profiles and networks (§4.2),
  the secret-field widget (capture and accessibility exclusion, spellcheck and IME
  off), the guard on ordinary fields (refuse and clear 6+ BIP-39 words or `ms1`, clear
  the clipboard after a paste; M0f), accessibility rules (§5.5, §10.1).
- **U2.** Dashboard (§7), epoch horizon, D-items, spending wallet send.
- **U3.** Create wizard steps 1 to 9, rendering A9's gates, verdicts and texts.
  Depends: A9, A10, A3, H0, M0e (or §9 item 6's fallback).
- **U4.** Sitting-mode screens (in S1's image).
- **U5.** Recovery manual pages (M0g `manual_commands`), reminders and calendar export
  (A11), printed pages (A11).
- **U6.** Open a setup from its plates (M0g), a new setup from the existing bundle
  (§12), several setups, the compromise flow (§7; M0g, A2).
Done when, per screen: behaviour tests headless (the framework's testing backend);
screenshot checks against the mockup tokens; an automated contrast check (text
4.5:1, controls 3:1); a minimum-target assertion (44 px); a keyboard-only traversal
test with the focus ring visible; an accessibility-tree dump where every icon-only
control has a name and secret widgets are absent by default.

### Lane R: release

- **R1. Release builds.** Reproducible builds for Linux (tarball, AppImage, .deb with
  udev rules; D3 per §9 item 11), Windows and macOS, detached signatures, multi-builder
  SHA256SUMS (RECOMMENDATION.md), the tip anchor refreshed. Depends: U1 to U6, A0, §9
  item 4. Done when: two builders match on every artifact; signatures verify.
- **R2. Signet rehearsal (v1.0.0).** Depends: R1, S3, S6, F9, U3 to U6, M0e (or the
  fallback). A written checklist, split into agent steps (journeys over the app) and
  Brian's hands-on steps (signers, engraver): Create on `3of5-2heirs` and
  `owner-heir` with the M15 seeds on Coldcard (Jade only if §9 item 3 allows); every
  step-7 failure branch provoked once; the image-check failure rows on a Pico 2 or the
  emulator; Open from plates on a clean computer; a spending-wallet send. SeedHammer
  per §7's board table, OTP steps under Brian's typed go-ahead. Done when: every
  checklist row passes, with result codes recorded.
- **R3. Mainnet rehearsal.** Brian's typed go-ahead, with seed provenance, the maximum
  amount and the sweep at the end decided by him (§9 item 7); seeds made fresh on his
  signers for this rehearsal, never the M15 seeds. Done when: the checklist's mainnet
  rows pass and the funds are swept.
- **R4. Publish v1.0.1.** Brian's typed go-ahead naming the release. Depends: R3.

## 6. Order and critical path

Edges (A → B means B depends on A), taken from each phase's Depends line:

| Phase | Depends on |
|---|---|
| H0 | M-1 |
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
| F2, F3, F4 | A7 |
| F5 | — |
| F6 | M0g |
| F7 | — |
| F9 | F1 to F7, E4 |
| A0 | — |
| A1 | M0b |
| A2 | M0b, M0c, M0g, A1 |
| A3 | M0b, H0 |
| A4 | M0b, A1 |
| A5, A7, A8 | A0 |
| A6 | A0, E1, E2, M0g |
| A9a | M-1 |
| A9 | M0c, M0g, A7, A2 |
| A10 | A6, A7, M0b |
| A11 | A2, A7 |
| S1 | A0 |
| S2 | S1, A7, A10 |
| S3 | S1, F9 |
| S4 | E3a, S3, A7, A9 |
| S5 | A6, A10, S4, F1 |
| S6 | S2, M0d, M0g, F2 to F5, A10 |
| U0 | H0 |
| U1, U2, U4, U5, U6 | G, and the lane-A models each renders |
| U3 | G, A9, A10, A3, H0, M0e or fallback |
| R1 | U1 to U6, A0 |
| R2 | R1, S3, S6, F9, U3 to U6, M0e or fallback |
| R3 | R2, Brian |
| R4 | R3, Brian |

Long poles: (1) M-1 → E2/E1 → F1 → F9 (also behind E4, F2 to F7) → S3 → S4 → S5; (2)
M-1 → M0-pre → M0a → M0b → M0c → M0g → A9 → U3; (3) the mr1 spec change behind M0e.
Start at once and in parallel: M-1, E2, E3a, A0, A7, F5, F7; E4 and the §9 items go to
Brian now.

## 7. Testing

- **Vectors are the contract**: mr-codec's corpus (re-minted at M-1 for 270028'), me's
  container vectors and `refugium-codes` vectors bind the Rust app, the Sitting and the
  Go fork.
- **Golden corpus** (M0-pre) for every move out of `mr-cli`.
- **Regtest** (Core 31.1 and 26.0 on the self-hosted runner) for the node, watch
  wallet, PSBTs and the dashboard model.
- **Emulator** (`cmd/emu`) for every fork flow before hardware.
- **Signers**: recorded transcripts replayed against the `HWI` trait; hardware in H0
  and R2.
- **Signet rehearsal** (R2) with the public M15 seeds; never real seeds in tests.
- `cargo nextest run --locked`; `[profile.test] opt-level = 2` keeps debug assertions.

**Board table.** Pico 2 boards: OTP rehearsals (E3a, S4), consumables. SeedHammer #1
to #3 already trust `846aa289…` in slot 1. No real-board OTP write happens before E4 is
decided. Then, if E4 keeps `846aa289…`: #1 for H0 (no OTP write) and E3b; #2 for S4's
real-board run and R2; #3 stays with no further OTP write as the reserve, used for R3
only on Brian's go-ahead. If E4 picks a new key, boards #1 to #3 cannot take it (slot
1 is taken), and §9 item 10 asks Brian whether to buy new boards.

## 8. Risks

1. **The fork lane is the long pole**: nine features, Rust-first, two languages, then
   a release. Mitigation: A7 early, F5 and F7 at once, and the release decision (E4)
   asked now.
2. **Fork release model undecided** (E4) blocks F9, S3, S4, E3b and the boards.
3. **Codec copies**: two md-codec (mr 0.48.4, me 0.47), and possibly two mr-codec or
   ms-codec (0.9 against git 0.10) revs in one binary. E2 aligns md-codec; A0's CI
   check refuses more than one copy of each.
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
10. **async-hwi is pre-1.0** and Coldcard Edge firmware drifts: pin versions; A3's
    transcripts are re-recorded at each firmware bump.
11. **Fork upstream drift**: the fork rebases on upstream SeedHammer; each rebase
    re-runs the emulator vectors and F7's build test.
12. **Spec churn**: draft 18 is not yet fold-checked; the plan re-bases on it.
13. **No effort estimate**: the cut line (§1) decides what waits.

## 9. Decisions for Brian

Asked now (each blocks something):
1. The GUI framework (gate G), when the framework thread reports.
2. The fork's release and key model (E4): who holds the fork key, how it rotates, how
   releases are proved.
3. Jade's PIN server (UI §14 item 3), and whether H0 may use it on a test device.
4. Signing identities for releases (Apple Developer ID, Windows certificate), and the
   Sitting release's minisign key holder.
5. Pico 2 boards as consumables: their OTP burns need no per-board go-ahead (*default*).
6. If the mr1 hot-child spec change slips: v1 ships with the hot child minted in a
   sitting from the parent seed (as mr does today), or v1 waits (*default*: wait).
7. Mainnet rehearsal (R3): seed provenance, maximum amount, sweep; publishing v1.0.1
   (R4).
8. Erratum 10: T2 Macs not supported as the offline computer (*default*).
9. Erratum 11: the network refusal rule.
10. If E4 picks a new fork key: buy new SeedHammers for testing, since #1 to #3 cannot
    take it.
11. D3 Linux packaging, still *pending* in the spec (default: the recommendation).
12. The security contact named in release notes (UI §4.4), and any override flag the
    A9a table marks for a ruling.
13. Typed go-aheads for each irreversible step (E3b, S4, R2, R3, R4), board by board
    and step by step.

## 10. Fold table (R0)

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
