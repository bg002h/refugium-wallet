# IMPLEMENTATION PLAN — Refugium Wallet desktop app (`mr-gui`) v1

> **Status: DRAFT 1 (2026-10-05), not yet reviewed.** Brian asked for it on 2026-10-05
> 01:08 ("Start plan then!"), after agreeing that the plan is written without a GUI
> framework: everything below the screens is planned in full, and a framework gate
> (G) stands before the first screen phase.
> Process: this plan is reviewed to 0 Critical / 0 Important (R0) before any code. Each
> phase is re-validated against the tree immediately before its implementer starts
> ("what did the last phase falsify here?"). One implementer per phase, tests first,
> then an independent adversarial review of the whole phase diff, then the fold.
> Verbatim reports go to `design/agent-reports/`.

## 0. Baselines

| What | Where | Revision |
|---|---|---|
| UI spec | `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` | draft 17, d2cd925 |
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
spending wallet, the sittings (seed, closing, other) on the Refugium Sitting image, the
SeedHammer provisioning and image check, "Open a setup from its plates", the compromise
flow, and the recovery manual pages. Out of v1 (UI spec §13): heirs' recovery journey,
QR transfer back from the sitting, non-English Create, move-coins wizard, presign,
md1 upgrade, camera read-back, light theme, mobile.

The UI spec says (D5) that no users exist until v1.0.1 ships. The plan's last phase is
a signet rehearsal of the whole journey with the M15 test seeds, then a mainnet
rehearsal with small amounts, before anything is published.

## 2. What the recon found (summary)

**mr build.** `mr-codec` already holds most rules, but `create` has no library entry
point: minting is assembled inside `mr-cli`'s `create::run_numbered` (about 1,350
lines), results come back as text lines, and every run stops at the first refusal. The
GUI needs every refusal of a draft at once, with stable ids, so **M0 is an API
redesign as much as a move**: roughly 5,000 to 6,000 lines moved and 3,000 to 5,000 new.
The 1,341 CLI tests pin the texts, so `mr-cli` rebuilt on the library can be checked
byte for byte. Also: mr never mints mk1 strings (it prints `mk encode` commands); watch
descriptors come from `mr export`; `verify` takes no passphrase (open FOLLOWUP, a v0.1
blocker); `--hot-child` needs the parent seed (an mr1 spec change is needed first);
`--seat-lines` and "seat key:" are already built; mr1 PRs 32 to 35 (guard cap,
`--reorder-slot` at hand-out, journeys round 4, purpose number on the card) are not yet
built. Toolchain pin 1.85.0; md-codec by git rev; a miniscript `[patch]`.

**mnemonic-engrave.** Linkable as a library (`mnemonic_engrave`, MIT OR Unlicense), but
heavy (clap, aes-gcm, git deps) and with no API promise; it pins md-codec 0.47 where mr
pins 0.48.4, so two copies would coexist. **No mr1 record class exists**: an mr1 string
is `Class::Unknown` and is refused at pack time. The digest must be computed from the
packed blob, not the input list, and the 255-record cap is not enforced in code. me has
no USB code; OTP and boot-key tooling is bash around picotool, and neither
`DISABLE_OTP_BOOT` nor `KEY_INVALID` 0xC is supported yet.

**SeedHammer fork.** Has md, mk, codex32 (`entr` ms1), mt, systemwide-container reader,
SeedQR, typed seed words. **No mr1 port.** Missing for Refugium: plan entry, session and
image-check codes, check-sheet word list, CHIPID read, letter and set check, per-plate
read-back against a held set, plate codes, numbered groups on public plates, the
ms1-plus-Standard-SeedQR layout, NFC off while a secret is held. It still carries an NFC
`lock-boot` OTP writer and a QA command, which a Refugium build must remove. Signed
images are not reproducible (fresh ECDSA nonce), and the fork's release and key-custody
model ("Model B": users trust key `846aa289…` in slot 1) is undecided. An emulator
exists (`cmd/emu`).

**App infrastructure.** No maintained production Core RPC client crate
(`bitcoincore-rpc` archived; `corepc-client` says not for production): use a thin
in-house client on `jsonrpc` + `corepc-types`, as Liana does. Core has no JSON-RPC over
a Unix socket: use 127.0.0.1 with the cookie file. Minimum Core 26.0 (miniscript in
taproot leaves). `async-hwi` covers Coldcard and Jade registration, signing and
address display; its Jade path relays the PIN exchange to a URL the Jade supplies,
which conflicts with "no other server" until UI spec §14 item 3 is decided. Slint's
`TextInput` does not wipe secrets, so secret fields need a custom widget. The Sitting
image fits best as a NixOS image from the same flake (the 25.11 minimal ISO has been
rebuilt bit for bit), with network drivers compiled out, Xorg kiosk plus Orca, and
picotool 2.3.1 from nixpkgs. Refugium cannot get its own Secure Boot shim signed in
practice. USB detection of `2e8a:000f` works with `nusb` on all three platforms. The
Slint spike proves the look (dashboard, Create step 1) but not reproducible builds yet.

## 3. Spec errata found by the recon (UI spec draft 18)

Folded into the UI spec as draft 18 alongside this plan's R0 review (they are
corrections, not new design), each cited to the recon file:

1. Purpose number: mr1 master puts Pr = 270028 on the card and retires
   `MainnetUntilPr` and the mainnet hand-out warning (UI §4.2 L168-169, §4.4 "Blocker"
   L566, §14 item 5). Path becomes `m/270028'/coin'/(32r+i)'/…`.
2. `--seat-lines` and "seat key:" are built (UI §14 item 5).
3. Core RPC over 127.0.0.1 with the cookie file, not a Unix socket; minimum Core 26.0
   (§4.2).
4. Hand-outs may refuse without `--reorder-slot` (steps 4 and 9, mr1 PR 33); guard cap
   at two horizons (PR 32).
5. mr mints no mk1 strings today; `create` from the library will (§4.1 table gains
   `mint_mk1`, and `export_descriptors` for the watch wallet).
6. The payload digest comes from the packed blob; the online app enforces 255 records
   (§4.4).
7. The fork's NFC `lock-boot` and QA commands are removed in the Refugium build (§14
   item 8), and the image check compares the white-label OTP rows too (or the plan
   decides it need not; see F7).
8. Secret text fields are a custom widget (§10.1); macOS capture exclusion is "asks the
   OS to exclude" (a known ScreenCaptureKit gap); Linux cannot.
9. Secure Boot: off by default on the offline computer; Debian's shim plus an enrolled
   Refugium key (MOK) as an Advanced route; never Refugium's own shim (§4.6.2).
10. T2 Macs: external keyboard only, internal disk unused, or "not supported" (§4.6.2).
11. Network refusal on the Sitting image: radios have no driver, so "network hardware
    present with no driver bound counts as inert; any bound network driver refuses"
    (§4.6.2).
12. A Sitting release's signed manifest travels outside the hashed bytes (a separate
    file on the stick, minisign) (§4.6.2).

## 4. Repositories and who owns what

| Work | Repository | Owner thread |
|---|---|---|
| M0 library API, `mr-cli` rebuilt on it, mr1 PRs 32-35 catch-up | `mnemonic-refugium` (build branch) | "Begin the Refugium build" (this plan asks; that thread schedules) |
| mr1 spec change for minting from the hot child's public record | `mnemonic-refugium` spec | "Reusing seeds across key slots" |
| mr1 record class, region padding in the lib, OTP tooling | `mnemonic-engrave` | cross-repo ask, mirrored in its FOLLOWUPS |
| Fork features, mr1 port, Refugium build profile | `bg002h/seedhammer` | cross-repo ask (Rust-first rule) |
| App crates, Sitting image, screens, releases | `refugium-wallet` | this thread, then a build thread |

Cross-repo rule: each ask is a FOLLOWUPS entry in the target repo, with a companion
entry here, citing each other, closed in lockstep.

## 5. Phases

Notation: each phase lists **Depends**, **Delivers**, **Done when** (tests or checks that
must pass), and **Risk set** if it touches funds, seeds, keys, normative codec
behaviour or an irreversible action (R0 plan review plus adversarial execution review
mandatory; irreversible steps need Brian's typed go-ahead naming the step).

### Lane M: the format library (mnemonic-refugium)

**M-1. Catch-up.** Build mr1 PRs 32 to 35 on the build branch (guard cap, hand-out
`--reorder-slot`, journeys round 4, Pr on the card, retire `MainnetUntilPr`).
Depends: nothing. Owned by the build thread; listed because M0 starts from it.
Done when: the build matches mr1 master, vectors re-minted. Risk set.

**M0a. Diagnostics model.** A library-wide result type: every check returns all
refusals, warnings and notes of a draft at once, each with a stable id (seat, seed,
plate, row), mr's fixed text, and the flag that overrides it if any. `serde`
serialisation behind a feature. No behaviour change.
Done when: unit tests per diagnostic kind; `mr-cli` still prints byte-identical text.

**M0b. `create_plan` and `create` as library calls.** Move presets, role table,
seat-map parsing, same-seed quorum, unnamed-seed refusals, signer warnings, sibling
checks and the minting sequence from `mr-cli` into `mr-codec` (or a new crate
`mr-create`), returning the M0a model. Add `mint_mk1` (the set's mk1 strings) and
`export_descriptors` (watch descriptors per member). Long runs (`create` can take
seconds) take a cancel flag and report progress.
Depends: M-1, M0a. Done when: all 1,341 CLI tests pass with `mr-cli` rebuilt on the
call; new library tests for collect-mode (a draft with N problems returns N) and
cancel. Risk set (minting).

**M0c. Checks as structured calls.** `verify_set`, `verify_plate`,
`closing_checklist` (structured items, not shell lines), `plates_to_destroy` (new),
`index_check`, `letter_check`, `current` (already library), `build_kits` (already
library). Depends: M0b. Done when: CLI tests byte-identical; new tests for
`plates_to_destroy` over every UI spec §8.2 change kind. Risk set.

**M0d. Sitting calls.** `seat_records` (one composite call), `hot_child` (parentage
check and public record), `verify_set` with seeds and passphrases (closes FOLLOWUP
`mr-m11-passphrase-prompt`), the child-detection re-check. Depends: M0c. Risk set.

**M0e. Minting from the hot child's public record.** Waits on the mr1 spec change
(UI §14 item 7). Depends: spec PR, M0b. Risk set.

**M0f. Shared texts.** The CLI's rewrites of library error texts move into the library
so `mr` and `mr-gui` show the same words; the seed-shaped-text matcher moves to the
library (the online app's "no other field takes a seed" rule). Depends: M0b.

Manual rule (CLAUDE.md): any `mr` flag change updates the toolkit manual chapter in the
same PR; M0 aims for no flag change.

### Lane E: mnemonic-engrave (cross-repo)

**E1. mr1 record class.** `Class::Mr` with its packed string form (one record per
chunk, canonical lowercase), partial-set rule, vectors, spec §3.3 amendment, R0 loop.
Depends: M-1 (string layer stable). Risk set (normative admission).

**E2. Library surface for the app.** Region padding as a library function; a lean
feature set so a library user does not pull clap, rpassword or aes-gcm; and an md-codec
pin compatible with mr's, or a documented reason two copies are safe. Depends: none.

**E3. OTP tooling.** `DISABLE_OTP_BOOT` write and read-back, `KEY_INVALID` 0xC as an
accepted state in the rehearsal script and its `--sh2-verify-valid` mode, the
precheck the UI spec §4.4 lists (page locks, `ENABLE_OTP_BOOT` clear). Rehearsed on a
Pico 2 first. Running it on one real SeedHammer is irreversible: **Brian's typed
go-ahead naming that board's CHIPID**. Risk set.

**E4. Fork release and key model.** Decide Model B (who holds `846aa289…`, rotation,
revocation), a `copy-signature` that proves a signed UF2 is the reproducible build plus
a signature, and a release procedure. **Brian decides** (§9). Depends: none; blocks S3.

### Lane F: the SeedHammer fork (cross-repo, Go, strictly after Rust)

Each feature lands first in Rust with vectors (mr-codec or a new `refugium-codes`
crate), then is ported with a provenance pin, tested in `cmd/emu`, then on hardware.

- **F1.** mr1 string layer and payload reading (after E1).
- **F2.** Plan entry (plan id as 4 words, session number, seed count, letters in use),
  CHIPID read from OTP in picotool's spelling, the image-check code it demands, the
  CHIPID shown at plan entry (codes from lane A7).
- **F3.** Letter per seed, set check (count, distinct letters, letters in use), words
  held until every plate is checked.
- **F4.** Per-plate typed read-back against the held seed; plate result codes; the
  summary screen before power-off.
- **F5.** ms1 plus Standard SeedQR layout from the held words, with vectors.
- **F6.** Public plates in numbered, countable groups.
- **F7.** Refugium build profile: NFC off while a secret is held; `lock-boot` and the
  QA command removed; BIP-39 passphrase entry off in the seed sitting.
- **F8.** Later, feature by feature: loading a seed from its plate, `seat_records`
  checks, closing runs (each against mr-codec vectors).
Risk set throughout (seeds). Depends: A7 (codes), E1 (F1), E4 (a release to pin).

### Lane A: app crates (refugium-wallet, no window)

**A0. Workspace and builds.** Cargo workspace, toolchain pin compatible with mr-codec's
1.85 floor and the GUI's needs (resolve the spike's 1.92 pin), vendored dependencies,
the miniscript `[patch]` repeated, the Nix flake building a headless binary for Linux,
Windows (mingw) and macOS (universal), `cargo nextest` on the self-hosted runners, a
reproducibility check (two builders, same SHA256SUMS) from day one.
Done when: two builds of the headless binary match on each platform.

**A1. Node.** `core-rpc` crate on `jsonrpc` + `corepc-types`: cookie auth on 127.0.0.1,
Core ≥ 26.0 refusal, network matching the profile, descriptor watch wallets
(`importdescriptors`), `scantxoutset` recovery scans (0..999 auto-extend), tip and
sync state. Done when: tests against Core 31.1 regtest on the runner.

**A2. Setup model and dashboard data.** Setups, members, epochs, deadlines, funded
state per epoch, the used-index store, the hot-balance ceiling, D-items, from the
library and the node; no UI. Done when: model tests from mr-codec vectors and regtest
scenarios (deposit, epoch roll, deadline near).

**A3. Signers.** `async-hwi` with Coldcard and Jade only; Jade behind a feature until
§14 item 3 is decided (no relay to any server by default). Export at the Refugium
path, registration with `registration_name`, the address view at an index, signing by
name. The load schedule and device rules. Done when: tests with async-hwi's simulators
where they exist; hardware checks are part of R2 (signet rehearsal). Risk set (keys).

**A4. PSBTs.** Spend from the spending wallet, cold spends and moves (per member and
path), fee rules, `sendall` lead (mr1 Q42). Done when: regtest round trips with
software signers derived from test seeds. Risk set (funds).

**A5. Local state and secrets.** Encrypted profile file (argon2 + chacha20poly1305),
format version, atomic writes, backup-location checks per OS; secret buffers
(zeroize, memory locking, `mlockall` on Linux), crash-dump and core-dump off while a
secret is held; clipboard rules per OS (concealed types; Linux says what it cannot do).
Done when: unit tests; a fuzz target for the file parser. Risk set (hot seed).

**A6. Payload manifest and digest.** From the minted strings: the ordered manifest,
the cut at card boundaries, the 255-record cap, the digest computed through `pack` →
`open` → `public_data_hash` and refused if it differs from the manifest's. Depends:
E1, E2. Done when: tests against me's container vectors and a `3of5-2heirs` set.

**A7. Codes crate (`refugium-codes`).** The check-sheet word list (disjoint from
BIP-39), plan id as 4 words, plate result codes, closing-run codes, the image-check
code, CHIPID check characters, the policy check, the address lines. Pure functions
with JSON vectors, so the fork (F2, F4) and the Sitting compute the same codes.
Done when: vectors published; property tests (no collisions in small spaces, words
disjoint from BIP-39).

**A8. BOOTSEL watcher.** `nusb` hotplug watch for `2e8a:000f`, raising the UI spec
§4.4 warning. Done when: tests on Linux; manual check on Windows and macOS.

### Lane S: the Refugium Sitting image

**S1. Image.** NixOS image from the same flake: x86-64, BIOS and UEFI, network,
Wi-Fi and Bluetooth drivers compiled out, no swap, internal disks never mounted,
Xorg kiosk with Orca and a speech engine, fonts, `mr-gui` in sitting mode, picotool
2.3.1 with its udev rule. Done when: two builders produce the same ISO hash; it boots
on the target laptops (a used x86 laptop, an Intel Mac without T2).

**S2. Sitting mode.** The network refusal rule (§3 item 11), the "where secrets are
shown" screens, power-off rules, plan sticks read-only by name, the sitting drive,
result codes from A7, no secret ever written. Risk set.

**S3. Releases.** Signed release manifest (minisign) outside the hashed bytes; the
pinned fork image hash and the list of accepted earlier fork releases; offline check
of a later release by the installed image (corrupted-download guard only, per UI §4.6.2).
Depends: E4. Risk set.

**S4. Engraver provisioning and image check.** Wrappers around picotool: CHIPID read,
precheck, whole-flash erase, key burn with read-back before the valid bit, image
install and PD boot check, `DISABLE_OTP_BOOT` (and Advanced `KEY_INVALID`), the flash
map and OTP state check, the codes, every failure row. Depends: E3, S3. Done when:
rehearsed end to end on Pico 2 boards; then one SeedHammer on Brian's go-ahead.
Risk set (irreversible).

**S5. Payload writer and wipe.** Packs exactly the manifest, writes in BOOTSEL,
verifies, writes the wipe payload. Depends: A6, S4. Done when: tested on a provisioned
SeedHammer with the emulator's reader as a cross-check.

**S6. Sitting flows.** Seed sitting (with the fork), closing sitting runs, other
sittings (§4.6.6), hot child on the fallback, plate re-check. Depends: M0d, F2-F5.
Risk set.

### Gate G: the GUI framework

Brian decides the framework from the framework thread's report: the Slint spike's
look (done) and its reproducible build on all three platforms (in progress), against
the fallbacks (iced, Tauri). Also the Slint licence choice. Nothing in lane U starts
before G. Lanes M, E, F, A and S1 do not depend on G.

### Lane U: screens (framework-neutral here; made concrete after G)

Each screen phase builds on lane A's models, so a screen holds no logic of its own.
- **U1.** Shell: theme tokens (UI §5), navigation (§6), profiles and networks (§4.2),
  the secret-field widget, accessibility tree rules (§5.5, §10.1).
- **U2.** Dashboard (§7), epoch horizon, D-items, spending wallet.
- **U3.** Create wizard steps 1 to 9 with every gate of §8.1 and the resume, edit and
  abandon rules of §8.2.
- **U4.** Sitting-mode screens (run inside S1's image).
- **U5.** Recovery manual pages, reminders and calendar export (§11), printed pages
  (§10.4).
- **U6.** Open a setup from its plates, several setups (§12), the compromise flow (§7).
Done when: each screen's behaviour tests run headless (Slint's testing backend or the
chosen framework's equivalent), plus screenshot checks against the mockup tokens.

### Lane R: release

- **R1.** Reproducible release builds for Linux (tarball, AppImage, .deb with udev
  rules), Windows and macOS, detached signatures, multi-builder SHA256SUMS
  (RECOMMENDATION.md). Brian's signing decisions (§9).
- **R2.** Signet rehearsal of the whole Create journey with the M15 test seeds on real
  Coldcard and Jade devices and a provisioned SeedHammer, then a recovery from plates
  on a clean computer. Agent-run journeys over the app, as for mr.
- **R3.** Mainnet rehearsal with small amounts. Then v1.0.1 (D5).

## 6. Order and critical path

```
M-1 ─ M0a ─ M0b ─ M0c ─ M0d ───────────────┐
            └─ M0e (after mr1 spec change)  │
E2 ─┐                                       │
E1 ─┴─ A6 ─────────── S5 ─┐                 │
A7 ─ F2..F5 ──────────────┼─ S6 ────────────┼─ U3/U4 ─ R2 ─ R3
E4 ─ S3 ─ E3 ─ S4 ────────┘                 │
A0 ─ A1 ─ A2 ─ A3 ─ A4 ─ A5 ─ A8 ───────────┘
S1 ─ S2 ───────────────────────────────────── (U4 runs in it)
G ─ U1 ─ U2 ─ U3 ─ U4 ─ U5 ─ U6 ─ R1
```

The longest chain runs through the fork (F2 to F5, behind A7 and E4) and the
provisioning rehearsal (E3, S4). Lanes A and M can start at once and in parallel; A0 and
A7 first, since everything else builds on them.

## 7. Testing

- **Vectors are the contract**: mr-codec's 432-file corpus, me's container vectors and
  `refugium-codes` vectors bind the Rust app, the Sitting and the Go fork.
- **Regtest** (Core 31.1 on the self-hosted runner) for the node, watch wallet, PSBTs
  and the dashboard model.
- **Emulator** (`cmd/emu`) for every fork flow before hardware.
- **Hardware**: Pico 2 boards for OTP rehearsals; SeedHammer #1-#3 only after a
  rehearsal passes and Brian names the board.
- **Signet rehearsal** (R2) with the public M15 seeds; never real seeds in tests.
- `cargo nextest run --locked`; `[profile.test] opt-level = 2` keeps debug assertions.

## 8. Risks

1. **The fork lane is the long pole**: eight features, Rust-first, two languages, then
   hardware. Mitigation: A7 early, and the fork's features ordered by what step 3 needs
   first (F2, F3, F4).
2. **Fork release model undecided** (E4) blocks the pinned image and so S3, S4 and the
   image check. Needs Brian.
3. **Two md-codec copies** (mr 0.48.4, me 0.47) in one binary: type confusion or a
   refused md1. E2 resolves or documents it.
4. **OTP steps are irreversible and untested on SeedHammer** (E3, S4).
5. **M0 size**: a large move under byte-identical CLI tests; split into the phases above,
   each reviewed.
6. **Jade PIN server** (UI §14 item 3) undecided: Jade stays off by default until then.
7. **Reproducible builds** not yet proven for the GUI framework (gate G) or the Sitting
   image (S1).

## 9. Decisions for Brian

1. The GUI framework (gate G), when the framework thread reports.
2. The fork's release and key model (E4): who holds the fork key, how it rotates, how
   releases are proved.
3. Jade's PIN server (UI §14 item 3).
4. Signing identities for releases (Apple Developer ID, Windows certificate), already
   open in RECOMMENDATION.md.
5. Typed go-aheads for each irreversible OTP step (E3, S4), board by board.
