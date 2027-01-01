# IMPLEMENTATION PLAN — Refugium Wallet desktop app (`mr-gui`) v1

> **Status: DRAFT 10 (2026-10-19), not yet reviewed.** Draft 10 re-bases §5's lane D23 on
> UI spec draft 24 (refugium-wallet PR 22, main b11fae88: Brian's rulings S1 to S3, no
> background watching, an automatic rescan on doubt and one setup per session): the
> rows draft 24 removed are listed in the lane, its new rules have rows, and plan
> review r3's Importants are folded or settled (record
> `design/agent-reports/gui-plan-d24-refold.md`). Draft 10's Mint rulings fold adds
> Brian's rulings MR-1 (a consent tick at step 4 runs a Mint job) and MR-2 (a failed
> re-Mint keeps the earlier card) of 2026-10-19, D23-3's rows
> `create_consent_tick_is_a_mint` and `create_remint_failure_keeps_card`, and the UI
> spec's erratum D24-E1 (record `design/agent-reports/gui-plan-d24-mint-rulings.md`).
> Draft 10's r1 fold folds review r1's four Importants (tests I-1 to I-4:
> `mr-gui`'s monotonic clock seam, the new D23-8 row `round_no_call_on_mock_time`,
> `no_read_timeout`'s configured value, and Brian's ruling MR-3 on a refused re-Mint,
> with the UI spec's erratum D24-E2) and defers its Minors and Nits (record
> `design/agent-reports/gui-plan-d24-r1-fold.md`). Draft 10's r2 fold folds review r2's
> three Importants (tests I-1 to I-3: the run's in-progress states in every "no call"
> row and in `round_no_call_on_mock_time`'s sweep, `send_node_not_reachable_drops_unsaved`
> sending its reply with the PSBT still on screen, and `regtest_restart_during_import`
> accepting rows R4, R12 or R13), fixes the same two defect classes wherever a sweep of
> lane D23 found them, and defers its Minors and Nit (record
> `design/agent-reports/gui-plan-d24-r2-fold.md`). Draft 9 added §5's lane D23, the
> build of UI spec draft 23 (create steps 1 to 5, restore from plates to a watch-only
> wallet, Balance, Receive and an unsigned PSBT, on signet; refugium-wallet PR 20, main
> 54d35b3) as a **slim plan** (Brian, 2026-10-19: the spec holds every decision, the
> plan only order, tests, gates and commit shapes; Opus implements and stops on
> anything undecided), with its rulings PMD-1 to PMD-7 (Brian, 2026-10-19; PMD-5:
> cookie sign-in only this round) and the dispositions of draft 23's deferred Minors.
> Everything else below is draft 8's, unchanged.
> Draft 8 (2026-10-05): Draft 1 (117abda) was reviewed in round R0 (lens A,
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
> (an ungated mimic profile), which **draft 7** folds. Round R6 on draft 7 (f929084):
> 0C/0I/5M. **Draft 8** folds the Minors and Nits of rounds R1 to R6 (`PLAN-R1-A.md` to
> `PLAN-R6.md`), in the separate thread Brian asked for (02:01), with UI spec draft 22,
> its cross-file asks, and two UI brainstorm rulings of 03:10Z (an unrecorded board
> revision; the production profile's scope); no Critical or Important was folded. A
> re-check of draft 8, R7 (`PLAN-R7.md`, 0C/1I/9M/5N), is folded into draft 8 too, its
> Important by the UI brainstorm ruling of 03:25Z, and so is R8 (`PLAN-R8.md`,
> 0C/1I/8M/6N, with the UI fold check R21), its Important and the items sent back by
> the ruling of 03:40Z. R9 (`PLAN-R9.md`, with the UI fold check R22) is folded too,
> by the UI brainstorm ruling of 03:55Z, which replaces 03:40Z where they differ, with
> Brian's decisions of 03:40Z (fork key) and 03:41Z (Coldcard only; Jade deferred past
> v1), and 03:51Z (new SeedHammers for v1). R10 (`PLAN-R10.md`, with the UI fold check
> R23) is folded too, partly by the UI brainstorm ruling of 04:00Z (§3b's per-bit table
> is new), and R11 (`PLAN-R11.md`, with R24), partly by the ruling of 04:15Z (new
> phase S7b), and R12 (`PLAN-R12.md`, with R25), partly by the ruling of 04:30Z, and
> R13 (`PLAN-R13.md`, with R26), by the ruling of 04:40Z (one revision id; no
> retired-key outcome in v1), and R14 (`PLAN-R14.md`), by its refinements, and R15
> (`PLAN-R15.md`, with the UI fold check R28), partly by the ruling of 04:55Z (§3b's
> byte-exact revision id), and R16 (`PLAN-R16.md`), by that ruling's addendum and its R16
> rulings, and R17 (`PLAN-R17.md`, with the plan mirrors of the UI fold check R30), by
> its second addendum and its R17 and R30 rulings, and R18 (`PLAN-R18.md`, with the plan
> side of the UI fold check R31), with its R18 rulings, and R19 (`PLAN-R19.md`, with the
> plan side of the UI fold check R32), with its R32 rulings, and R20 (`PLAN-R20.md`,
> with the plan side of the UI fold check R33), and the owner read of 45c3fe4
> (`OWNER-READ-45c3fe4.md`, 0C/6I/16M/5N), restructured by the UI brainstorm ruling of
> 06:30Z (S4's one outcome table, with the spec's row ids), and R22 (`PLAN-R22.md`,
> with the plan side of `UI-R35-review.md`), by the rulings of 06:45Z and 06:55Z, and
> R23 (`PLAN-R23.md`, with the plan side of `UI-R36-review.md`), by the UI brainstorm
> rulings of 07:00Z, 07:10Z, 07:15Z and 07:20Z (both checks read every OTP row; the
> dump hash on the check sheet), and R24 (`PLAN-R24.md`, 0C/1I/13M/7N, with the plan
> mirrors of `UI-R37-review.md` I2 and M7), by the UI brainstorm rulings of 07:25Z (page
> 0's per-chip rows; the registry keeps the dump hash, never the dump; a lock's retail
> value is its own revision id's), 07:40Z (no OTP rollback version in fork images;
> the holder's typed lines; provisioning in progress until the closing check) and 07:45Z
> (sub-id (i)'s reason; page 0's lock as likely unlocked; the collision guard as
> permanent; C3's text), and R25 (`PLAN-R25.md`, 0C/2I/10M/9N, with the plan side of
> `UI-R38-review.md`), by the UI brainstorm rulings of 07:50Z (a board with no id
> compares its locks with any recorded revision) and 08:05Z (`ROLLBACK_REQUIRED` a fixed
> bit found clear; the provisioning number binding the precheck entry to the closing
> check; a seed session issued while provisioning is in progress; every row outside
> §3b's set compared with the record at the precheck; sub-id (i)'s reason), and by the
> UI brainstorm ruling of 08:10Z (a holder's provisioning number issued by the creator's
> online app, its delivery "with the holder's plan" since replaced by 08:15Z; the 08:05Z readings confirmed; the fork
> image's partition table UNVERIFIED and refused by F9a's and F9b's release check; a
> permanent P7 on a board in progress retired with no exposure only when no session
> number was issued; a re-typed precheck entry), and PLAN-R26 (`PLAN-R26.md`,
> 0C/3I/10M/9N, cited as PLAN-R26-* beside the UI fold check R26's ids, with the plan
> side of `UI-R39-review.md`), by the UI brainstorm rulings of 08:15Z (the holder's flow:
> the precheck entry typed by the creator, the number returned "with the guide or kit",
> since replaced by 08:35Z: the number is printed on the holder's own check sheet and
> sent once the precheck entry is typed, before the holder's provisioning writes, and
> the guide reaches the holder earlier, before their precheck (the spec's R40-M1,
> confirmed by the UI brainstorm ruling 2026-10-05 09:25Z, item 2; RC28-N4)), the closing values and closing code reported
> and checked against the number, the plan issued only then; the exposure window from a
> session number's issue), which replaces 08:10Z item 1's "with the holder's plan", and
> 08:30Z (two codes at the closing check that opens a one-button session, which narrows
> 08:05Z item 2; the holder's closing code; P9's exposure question after a session
> issue; Retired by P9 terminal; P7's permanent cause first; the rollback text) and 08:35Z
> (the lost-sheet closing check and every Retired cause terminal as rules; the custody
> exit scoped to a provisioned board with seeds; the holder's number on their own check
> sheet, asked for after the read-only precheck), with the
> fork thread's report of 08:19Z (no partition table in the unsealed fork images at
> c0f9379; F-707 extended at mnemonic-engrave 3098076, PR 10). PLAN-R27 (`PLAN-R27.md`,
> 0C/0I/10M/7N, cited PLAN-R27-*, since R27-* already names the UI fold check R27) is
> folded too, with the UI brainstorm ruling of 08:55Z (a Retired board may escalate to
> condemned and never goes back; every window that counts "from a session number's
> issue" counts from the first one issued; the lost-sheet C3 widening a wording fix; the
> holder's check sheet aligned to the spec), and so are the framework addendum's
> proposals to this plan (`design/SPEC_framework_slint.md` §10, P-1 to P-22, merged
> with refugium-wallet PR 3 at a8dd5f2), by the UI brainstorm ruling 2026-10-05 06:36Z
> (its rulings on the addendum, relayed): Slint is recorded at gate G, Jade is simply
> absent from v1, and gate G's open items stay open in §9 item 1. The spec's own round
> (3ccc584, R40) is mirrored here where it asks the plan. PLAN-R28 (`PLAN-R28.md`,
> 0C/2I/10M/4N, full review of draft 8 at 132005f) is folded too, with the plan-side
> differences of the spec's fold check `UI-R41-review.md`, by the UI brainstorm ruling
> 2026-10-05 09:20Z (the second builder gating S7's signed image and R1, not S1's
> pre-release builds; R4's archive published with the first public release; the
> one-button reading; the secret widget's label; U1's toolkit-string test pending P-13,
> since replaced by UI §10.1's residual, Brian's decision 2026-10-05 10:35Z).
> Its re-check (`RECHECK-R28-R41.md`, 0C/0I/9M/7N, cited RC28-*) is folded with the UI
> brainstorm rulings 2026-10-05 09:25Z (the holder's guide-first flow confirmed; its
> item 1, A1's block-1 fallback, is replaced by 09:45Z's) and 09:30Z
> (the extra P-16 edits confirmed as owner edits, the PD-supply claim checked in R2; the
> secret display's label "Word 3, hidden"; F9a's pre-release fork builds on G-13 alone,
> only the release-signed fork image, F9b, needing two builders).
> The UI brainstorm ruling 2026-10-05 09:45Z is folded too: A1 tells custom signets
> apart on Core 26.0 to 28.x by `getblocktemplate` (rules `["segwit","signet"]`), which
> returns `signet_challenge` and works on a freshly started private signet; the
> block-1 hash fallback and the pinned default-signet hash are gone; five *default*
> marks are dropped (item 2).
> The fold tables are §10.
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
| UI spec | `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` | draft 22 (draft 18, 6be9497, folded §3's errata, cited [P-E1] to [P-E12]; draft 19, 818a4fe, folded fold check R17's Importants and Brian's 01:55 rulings; draft 20, 4dbc7f7, folded R18's and R2-A I1; draft 21, bafb3eb, folded R4-A's Importants; draft 22 folds the Minors and Nits, the plan's cross-file asks, R20, R21, R22, the UI brainstorm rulings of 03:10Z, 03:25Z, 03:40Z, 03:55Z, 04:00Z, 04:15Z (with its addendum), 04:30Z, 04:40Z (with its refinements) and 04:55Z (with its addenda and its R16 to R32 rulings), and Brian's decisions of 03:40Z, 03:41Z and 03:51Z; the 06:30Z ruling's spec side is folded at 15a4b54 (§4.4 "Engraver outcomes"), 06:45Z and 06:55Z folded at 261d588, 07:00Z to 07:20Z at acfe330, and the registry's full-dump wording at 15d51bf; 07:25Z and 07:40Z, with R37, at bad77ef, and 07:45Z at 836e973; 07:50Z and 08:05Z, with R38, at 60e250a, and 08:10Z at 50d2acc; 08:15Z and 08:30Z, with R39, at e282f10, and 08:35Z at 6ea90f0 (PLAN-R26-N1, PLAN-R27-N1); 08:55Z, R40, PLAN-R27's spec side and the framework addendum's spec-side proposals at 3ccc584; PLAN-R27 M2 and M6 to M9 at 132005f (PLAN-R28-M2); the spec's own fold check at 132005f is `UI-R41-review.md`, folded with the UI brainstorm ruling 2026-10-05 09:20Z at 21a66cb, and with that ruling's confirmations (the testnet binding, R41-M4, R41-N6 and the Core 26/27 text) at 6cc002b, the spec baseline (RC28-N3), with the re-check RC28 and the rulings of 09:25Z and 09:30Z folded spec-side in the same round (spec §15 "Re-check R28/R41"; RC2-N8), whose plan-side differences and cross-file asks this plan mirrors (PLAN-R28 table) |
| UI brainstorm rulings 04:40Z and 04:55Z (verbatim) | `design/agent-reports/RULINGS-0440Z-0455Z-verbatim.md` | the 12 owner messages with their send times; the owner's rulings, cited in this plan as 04:40Z and 04:55Z with their addenda and R16 to R32 rulings (UI brainstorm ruling 2026-10-05 06:45Z, item 7) |
| mr1 format spec | `bg002h/mnemonic-refugium` `design/SPEC_refugium_mr1.md` | master 1f53d2e (PR 35: purpose number 270028 on the card) |
| mr build (`mr-codec`, `mr-cli`) | `bg002h/mnemonic-refugium` branch `claude/project-thread-o0042a` | 5bb4eea |
| mnemonic-engrave (`me`, systemwide container) | `bg002h/mnemonic-engrave` | ba03958 |
| SeedHammer fork | `bg002h/seedhammer` main | be00ef8 |
| Framework spike | `/mnt/project-files/desktop-app/` (RECOMMENDATION.md, spike/) | 2026-10-05 |
| Framework addendum | `bg002h/refugium-wallet` `design/SPEC_framework_slint.md` (cited "addendum G-n", "O-n" and "P-n") | draft 22 (R0 loop closed at 0C/0I, R0-20), the adopted draft: refugium-wallet PR 3, head commit 12d81b1c183006a83c19c19f074600f7adfe088f, merged at a8dd5f2 (addendum P-5; R4-N1) |
| UI spec, lane D23 | `bg002h/refugium-wallet` `design/SPEC_ui_refugium_wallet.md` | draft 24 at main b11fae88 (PR 22), frozen at draft 24 with two errata, D24-E1 (ruling MR-1) and D24-E2 (ruling MR-3) |
| mr-codec, lane D23 | `bg002h/mnemonic-refugium` master | 922027fe (PR 104, the codec API; `design/SPEC_mr_codec_api.md` identical to 94757414's) |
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
theme, mobile. Also out of v1: Jade as a signer (Coldcard only; Brian, decision card
2026-10-05 03:41Z, §9 item 3), fork key rotation, one design item for Brian (UI
spec §13; §9 item 15), and, next to it, anti-rollback for fork images: v1 fork images
carry no OTP rollback version and no TBYB (UI brainstorm ruling 2026-10-05 07:40Z, item
1; §9 item 16).

Versions: v1.0.0 is the first build that passes the signet rehearsal (R2); it is never
published. v1.0.1 is the first published release, after the mainnet rehearsal (R3) and
Brian's typed go-ahead (R4). Until then no user exists (D5).

**Cut line.** If the fork lane runs long, v1 waits for it rather than shipping a weaker
sitting: F1 to F7, F9a and F9b are required for v1 (step 6 cannot engrave the card
without F1; the spot-check needs F6; F7 removes the NFC OTP writer). F8 (loading a seed
from its plate, closing runs on the SeedHammer) is not in v1; those runs use the offline
computer, as the spec's fallback allows. If the build of the mr1 hot-child change
(M0e; spec PRs 45 and 47 merged) slips, see §9 item 6.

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
a build item); `--hot-child` needs the parent seed (needed an mr1 spec change; merged
as mr1 PR 45, af81664; FOLLOWUP `mr-gui-m0e-hot-child-public-record` resolved; the
build mirrors it, M0e); `--seat-lines` and "seat key:" are already built; mr1 PRs 32 to
35 (guard cap and hand-out `--reorder-slot` refusal, journeys round 4, purpose number on
the card, `NetworkNotGiven` retired so a run without `--network` is mainnet) are not
yet built. Toolchain pin 1.85.0; md-codec by git rev; a miniscript `[patch]`. About 23
`create` override flags are not named by the UI spec.

**mnemonic-engrave.** Linkable as a library (`mnemonic_engrave`, MIT OR Unlicense), but
heavy (clap and rpassword are plain dependencies of the crate though only `main.rs` uses
them, aes-gcm in `sysw::pack`/`open`, git deps)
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
was undecided (E4a now settles the key, §9 item 2). An emulator exists (`cmd/emu`).

**App infrastructure.** No maintained production Core RPC client crate
(`bitcoincore-rpc` archived 2025-11-25; corepc's top README says "Please do not use
`corepc-client` in production", though its `client/README.md` now describes an async
client "intended for production"): a thin in-house client on `jsonrpc` + `corepc-types`
stays the choice. Core has no JSON-RPC over a Unix socket: use 127.0.0.1 with the cookie
file. Minimum Core 26.0 (miniscript in taproot leaves); Core before 29.0 refuses the
`<M;N>` multipath spelling, so descriptors are imported split by chain. `async-hwi`
covers Coldcard and Jade registration, signing and address display, with simulators only
for Specter and Ledger; its Jade path relays the PIN exchange to a URL the Jade
supplies, which conflicts with "no other server" until UI spec §14 item 3 is decided
(Jade is deferred past v1, §9 item 3). Slint's `TextInput` does not wipe secrets, so
secret fields need a custom widget; slint 1.18.1 needs Rust 1.92. The Sitting image fits
best as a NixOS image from the same flake, with network drivers compiled out, Xorg kiosk
plus Orca; nixpkgs has picotool 2.3.1 only on unstable (stable branches carry 2.2.0-a4).
Refugium cannot get its own Secure Boot shim signed in practice. USB detection of
`2e8a:000f` works with `nusb` on all three platforms. The Slint spike proves the look
but not reproducible builds yet (since then the framework addendum, §1, records Linux
and Windows rebuilt bit-identically and macOS not attempted; risk 7).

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
   kit notes. A refusal is handled by kind (UI draft 22 §7; UI brainstorm ruling
   2026-10-05 03:25Z). A refusal for `--reorder-slot` or `--lockup-slot` (the latter a
   "missing stored consent", for example a lock-up row handed out without
   `--lockup-slot` after "lines lost") shows mr's text, then offers Advanced "consent
   now", recorded as a kit-note line, or the move. "Consent now" is never offered for
   `--lockup-no-window`: a window refusal follows the short lock-up window row
   (`current` at the longest lead mr allows, or the move) (R18-I1); nor for
   `--open-slot`, which is §10.2's confirmation at each hand-out and is never stored.
   Any other refusal (a row that has ended) offers only the move. In every case,
   entering the kit-note consent lines again is a further way back.
5. mr mints no mk1 strings today; `create` from the library will (§4.1 table gains
   `mint_mk1`, and `export_descriptors` for the watch wallet).
6. The payload digest comes from the packed blob; the online app enforces 255 records
   (§4.4).
7. The fork's NFC `lock-boot` and QA commands are removed in the Refugium build (§14
   item 8). The image check compares `USB_BOOT_FLAGS` and the white-label rows with the
   reference recorded for the board's revision id; a change after provisioning (it can
   change the BOOTSEL USB id) is an OTP mismatch, so the engraver is condemned (§4.4; S4
   rows C3, C8). Retail units write these on the device and one string is the board
   version, so H0 records the expected values per revision id (§3b). At the precheck an
   unrecorded revision id or a white-label anomaly is "Refused: revision unknown", not
   condemned (S4 row P7); at the image check a revision id that differs from the check
   sheet is condemned (C3), and one the running release does not know is "Image check:
   revision unknown" (C4) (UI brainstorm rulings 2026-10-05 03:55Z, 04:40Z and 06:30Z).
8. Secret text fields are a custom widget (§10.1); macOS capture exclusion is "asks the
   OS to exclude" (a known ScreenCaptureKit gap); Linux cannot.
9. Secure Boot: off on the offline computer. A shim route (Debian's shim plus an
   enrolled Refugium MOK key) is not in v1: its signed boot files would sit inside the
   reproducible image and the MOK key would be a new long-lived root. Never Refugium's
   own shim (§4.6.2).
10. T2 Macs are **not supported** as the offline computer in v1 (Brian, 01:55)
    (§4.6.2).
11. Network refusal on the Sitting image: the image carries no network, Wi-Fi,
    Bluetooth or cellular-modem drivers (built in or modules). Network hardware with no
    driver bound counts as off (Brian, 01:55). Any bound network or modem driver,
    `wwan` class device or non-loopback interface refuses (*default*, UI R17-I4)
    (§4.6.2). No override.
12. **Release manifest.** A Sitting release is one file: the image (N bytes) followed by
    a trailer at byte offset N (a fixed magic, a length, the manifest naming N, the
    image hash, the pinned fork image hash, the accepted earlier fork releases, the one
    fork key hash the release pins, a retired-key-hash field, empty in v1 (UI brainstorm
    rulings 2026-10-05 04:15Z and 04:40Z), and S4's reference data (the revision rows of
    each recorded revision id, the values of its rows outside §3b's set, and the
    retail lock values, which are the lock rows of each id's record, derived from it and
    never a separate field (R24-N5); UI brainstorm rulings 2026-10-05 07:00Z, item 1,
    07:20Z and 07:25Z, item (a)), then its minisign signature; Brian, decision card
    2026-10-05 03:51Z; UI brainstorm rulings 2026-10-05 03:55Z and 04:00Z). The hash
    covers the first N bytes, as the spec says; the trailer is written to the stick with
    the image, so the installed image can check a later stick's trailer offline
    (§4.6.2).

### 3a. Items the spec leaves to the plan

| Spec text | Answer or owner | Done when |
|---|---|---|
| Page-lock values from the runbook (§4.4) | S4 fixes them from mnemonic-engrave's runbook, re-read on the pinned picotool (these are the provisioned values; the retail values the mimic writes come from H0's read) | Values in S4's table; checked by E3a's rehearsal |
| Whole-flash erase and the top sector (§4.4) | picotool's "all flash" guesses the size from the flash contents (`guess_flash_size`), so an image can make it stop at 8 MiB, and it refuses on erased flash. S4 always passes an explicit range from the board type in the hardware inventory: `picotool erase -r 0x10000000 0x11000000`, then `picotool save -r` over the same range; the top sector is erased, unless the boot ROM refuses the range | Dump on a 16 MB RP2350B at the chosen recorded revision id's silicon revision (A4 expected, *inferred* until H0 reads it; S4) shows all 0xFF, including after an image that copies its boot pages to 8 MiB; a range the boot ROM refuses condemns the engraver (S4) |
| Button wiring, and whether the case must be opened (§4.4) | H0 on SeedHammer #1 (no OTP write) | H0 row recorded; spec text updated if the case must open |
| Edge miniscript explorer route (§4.3) | H0 | H0 row; guide text in U0 |
| Coldcard USB data off without a reboot (§4.6.3 item 4) | H0 | H0 row |
| Export, registration, address display and signing at `m/270028'` on Coldcard (mr1 Q35 signer test; Jade deferred past v1, §9 item 3) | H0, early, before U3, on every Coldcard model v1 lists (Mk4, Mk5, Q), each on the EDGE firmware floor the spec states; a model H0 cannot confirm is removed from v1's list (UI brainstorm ruling 2026-10-05 04:00Z) | H0 row per model |
| Coldcard Q SeedQR temporary-seed fingerprint check (§8 step 7, Advanced) | H0 | H0 row |
| 96-digit Standard SeedQR within the fork's QR size cap | F5 | F5 vector |
| Write-protect stick models (§4.6.2, Advanced) | H0 tests candidate models with a raw write; S2 lists the ones that passed | H0 row; S2 list |
| KDF, passphrase strength floor, auto-lock (§10.3) | A5a: Argon2id, 256 MiB, 3 passes, 1 lane; a weak password is warned, never refused, below zxcvbn score 3 or below 12 characters (SPEC_gui_save_load_v0 §SL-13); A5b: auto-lock after 10 minutes idle and on system sleep. The parameters are fixed per format version; a new version raises them; A5a raises the passes until one unlock of the release build takes at least 1 s on the reference machine | A5 tests and benchmark |
| The RP2350-E10 absolute block in the expected flash map (§4.4) | picotool 2.3.1's `load` (default build, with RP2350 A2 support) skips a UF2's RP2350-E10 absolute block (default location `0x10ffff00`) and only records its address; S4 confirms on the 16 MB mimic board what an install leaves there (on E3a's 4 MB Pico 2 that address aliases), and the expected map states it | S4's dump after an install on a mimic board; the expected map in S4's table |
| T2 Macs (§4.6.2) | Not supported (Brian, 01:55) | Draft 19 text |
| White-label and other retail OTP rows (§14 item 8, §4.4) | Erratum 7; H0 records, by raw read and by row address, every row §3b names: `CRIT0` (0x038 to 0x03f), `CRIT1` (0x040 to 0x047), `BOOT_FLAGS1` (0x04b to 0x04d), the boot-key rows (0x080 to 0x0bf), `BOOT_FLAGS0` (0x048 to 0x04a), `FLASH_DEVINFO` (0x054), `USB_BOOT_FLAGS` (0x059 to 0x05b), `USB_WHITE_LABEL_ADDR` (0x05c) and the white-label structure it points to, and the page locks of all 64 pages (0xf80 to 0xfff); it adds them to mnemonic-engrave's hardware inventory. §3b classes every bit as fixed or revision, defines the revision id and its recording rule; S4's outcome table states every precheck and image-check outcome (UI brainstorm rulings 2026-10-05 04:00Z, 04:15Z, 04:40Z, 04:55Z and 06:30Z) | H0 row; S4's outcome table, every row provoked |

### 3b. OTP bit classes (UI brainstorm rulings 2026-10-05 04:00Z, 04:15Z, 04:40Z, 04:55Z, 06:30Z, 06:45Z, 06:55Z and 07:25Z)

Both checks read every OTP row (the full dump, below the vectors). Every bit of every
row in **§3b's set** (the id's row set of item 4, the rows item 4 leaves out, and the
walked rows of item 5) is **fixed** (a retail value, and a provisioned value) or
**revision** (reference data per revision id, never written by provisioning, nor by the
boot ROM when it boots a fork image, which carries no OTP rollback version, F9a, F9b; UI
brainstorm ruling 2026-10-05 07:40Z, item 1; R24-I1). Fixed bits
are only what provisioning writes or must find in a given state: key slots 1 to 3,
`KEY_VALID` and `KEY_INVALID`, the OTP-boot flags (`DISABLE_OTP_BOOT`, which it sets;
`SECURE_BOOT_ENABLE`, an OTP-boot flag it must find set, UI brainstorm ruling 2026-10-05
06:45Z, item 1; and `ENABLE_OTP_BOOT`, which it must find clear), and the page locks of
pages 1 and 2, which it writes (they stay fixed: 06:45Z, item 2), and page 0's write
lock, as the factory sets it, which it must find set (UI brainstorm ruling 2026-10-05
07:25Z, item 1, guard; unless H0 confirms page 0 is not write-locked at retail, when
the fallback under "Page 0's per-chip rows" below makes it a revision bit, UI
brainstorm ruling 2026-10-05 07:45Z, item 2), and `BOOT_FLAGS0`'s `ROLLBACK_REQUIRED`
(bit 11), which it must find clear, since a fork image carries no rollback version and
the boot ROM refuses to boot such an image under secure boot while the bit is set
(pico-bootrom-rp2350 master and tag `A4`, identical, `varm_launch_image.c` L416-423;
`otp_data.h`: "Set automatically the first time a binary with a rollback version is
booted"); a precheck that finds it set in any of its three copies refuses the board for
good, S4 row P7, before any write, rather than condemning it, and an image check that
finds it set in any copy condemns the board, S4 row C8, (iii) (UI brainstorm rulings
2026-10-05 08:05Z, item 1, and 08:10Z; R25-I2). Every other bit is a revision bit, slot
0's key hash and the other page-lock bits included, so a
rotated SeedHammer key in slot 0, or a different lock on a page provisioning never
writes, is a revision id with no record: refused, not condemned (S4 row P7) (UI
brainstorm ruling 2026-10-05 06:30Z; a bit not otherwise classified is a revision bit,
04:15Z, which replaces 04:00Z's fail-closed fixed default). Retail values of fixed bits
are H0's raw reads, compared by exact equality, the page locks included (§3a, H0;
06:30Z); provisioned values are §3a's and S4's.

The **revision id** is defined byte for byte here (UI brainstorm ruling 2026-10-05
04:55Z, which replaces 04:40Z's prose encoding, with its addendum and its R16 rulings;
R15-I1). It is the first 64 bits of SHA-256 over the canonical revision-bit encoding:
one byte stream of four parts, in this order, the domain tag, the silicon revision, the
board version and the row stream. Framing rule: every string is a two-byte big-endian
length followed by its bytes.

1. **Domain tag**, a string: the 23 ASCII bytes `refugium-revision-id-v1`.
2. **Silicon revision**, a string: `A` followed by the decimal value of the boot ROM's
   version byte at address 0x13, read from the chip in BOOTSEL; never picotool's printed
   text and never the white-label structure (the token 04:55Z asked for, confirmed by UI
   brainstorm ruling 2026-10-05 06:45Z, item 7, which supersedes 03:25Z's `picotool info
   -a`). picotool 2.3.1 reads this byte and names 2, 3 and 4 `A2`, `A3` and `A4`
   (`determine_chip_revision`, main.cpp,
   https://github.com/raspberrypi/picotool/blob/2.3.1/main.cpp; `revision_name`,
   https://github.com/raspberrypi/picotool/blob/2.3.1/model/model.h); that this byte
   gives the silicon revision is *inferred* from picotool, pending H0.
3. **Board version**, a string: the white-label `SCSI_INQUIRY_VERSION` string (index
   11), when `WHITE_LABEL_ADDR_VALID` and that string's valid bit (`USB_BOOT_FLAGS` bit
   11) are set and its string definition's Unicode bit is clear. Its character count is
   the low 7 bits of the definition's low byte; its characters are packed two per row,
   low byte first, from row `USB_WHITE_LABEL_ADDR` plus the definition's high byte; each
   byte is one character, U+0000 to U+00FF (Latin-1), encoded as UTF-8. Otherwise it is
   the empty string. A Unicode definition is ignored by the boot ROM for this field
   (`otp_data.h`: "Unicode values will be ignored if specified for other fields"), so
   the board version is then empty. The fork's fallback to "4" or "5" by package, when
   no version string is stored, is not used. That this field is the board version is
   pending H0 (the fork's `boardVersion()` returns the stored SCSI version string,
   `platform_sh2.go:755-766`, as `PLAN-R2-A.md` reads it; retail units report `5`,
   `PLAN-R1-A.md`).
4. **Row stream.** One stream, in ascending address order, of every distinct OTP row
   that has a revision bit, the white-label rows of item 5 included: each row once, as
   its two-byte big-endian address followed by three bytes, big-endian. Every redundant
   copy is its own row, never a combined value, so copies that disagree always change
   the id (UI brainstorm ruling 2026-10-05 04:55Z, addendum). A non-ECC row with a fixed
   bit (`CRIT1`, `BOOT_FLAGS0`, `BOOT_FLAGS1`) is its raw 24-bit value ANDed with the
   union of its revision bits in the table below: masks 0xfffffe (`CRIT1`), 0xff97ff
   (`BOOT_FLAGS0`; 0xff9fff until `ROLLBACK_REQUIRED` became a fixed bit, 08:05Z item 1,
   which changes no vector's id, since no vector sets bit 11 outside V27) and 0xfff0f0
   (`BOOT_FLAGS1`). Page 0's `LOCK0` and `LOCK1` (0xf80,
   0xf81) now hold a fixed bit too, page 0's write lock (07:25Z, item 1), and join this
   list with a mask that clears it, once H0 names its exact bits from the datasheet
   (unless §3b's fallback below makes them revision bits, 07:45Z, item 2)
   (the write lock is `LOCK1`'s `LOCK_S`, bits 1:0, at read-only or stricter, "can be
   read by Secure software, but can not be written" at 1, `otp_data.h`, which stops
   Secure software, firmware and the boot ROM alike, with its copies at 9:8 and 17:16;
   `LOCK_BL`, bits 5:4, does not count, since `otp_data.h` gives it "No hardware
   effect", and `LOCK_NS` binds only Non-secure code; the three copies are combined by majority vote, bit by bit
   (`otp_data.h` for every lock row: "Locks are stored with 3-way majority vote
   encoding, so that bits can be set independently", checked), which H0 confirms against
   the datasheet; the spec's R38-M1, R39-N6); until then the vectors and the script
   keep both rows whole, and no vector sets those bits, so naming them changes no
   vector's id. Every
   other row with a revision bit is its full raw 24-bit value: `CRIT0`,
   `USB_BOOT_FLAGS`, the page locks of pages 0 (until H0, above) and 3 to 63, and the
   ECC rows (`FLASH_DEVINFO`, `USB_WHITE_LABEL_ADDR`, slot 0's 16 key rows, every
   white-label row), whose data bits 15:0, ECC bits 21:16 and bit-repair bits 23:22 are
   all included (UI brainstorm rulings 2026-10-05 04:55Z, R16-I1, and 06:30Z). The boot
   ROM's ECC read inverts a row whose bits 23:22 are both set, and its ECC write sets
   them when a new value would clear a set bit, so a BOOTSEL host can change the value
   the boot ROM uses while bits 15:0 stay the same (pico-bootrom-rp2350 master,
   `src/main/arm/varm_otp.c` L287-293 and L394-397, https://github.com/raspberrypi/pico-bootrom-rp2350/blob/master/src/main/arm/varm_otp.c;
   pending H0's datasheet check). A row with no revision bit (key slots 1 to 3 and the
   page locks of pages 1 and 2) is left out.
5. **White-label rows.** This item says which rows are white-label rows; they are
   revision rows, emitted inside item 4's stream, so a structure below 0x038 comes
   before `CRIT0` (V8). When `WHITE_LABEL_ADDR_VALID` is set and the address is not 0
   (an address of 0 is no white label, as in the boot ROM, pico-bootrom-rp2350 master,
   `src/nsboot/native/usb_device.c` L1116; R17-N1), the white-label rows are the address
   row, the 16 rows from `USB_WHITE_LABEL_ADDR`, and, for each of its 11 string
   definitions (indices 4 to 6 and 8 to 15) whatever its valid bit, the rows its string
   occupies (from the address plus the definition's high byte: half the character count
   rounded up, or the character count if Unicode). These are the **walked rows**; with
   the bit clear or the address 0 there are none, and the address row is a plain
   revision row of the table below (V20; R20-M1). The walk reads the address, each
   definition and each board-version character as the boot ROM's ECC read returns them,
   so it follows what the boot ROM follows: a row whose bits 23:22 are both set is
   inverted, then a single-bit error is corrected (the boot ROM reads these rows by ECC
   read, `usb_device.c` L1124, L1153 and L1761; the ECC read is the hardware's decoded
   value, `varm_otp.c` L394-397 and L410-411; the code is picotool 2.3.1's
   `otp_calculate_ecc`, main.cpp L5474-5486; the correction rule, a single-bit error
   corrected and a worse one uncorrectable, is pending H0's datasheet check; the boot
   ROM source has no error path for an ECC read, `varm_otp.c` L410-411, so what an
   uncorrectable read returns is the hardware's behaviour, pending H0, R18-M4) (UI
   brainstorm ruling 2026-10-05 04:55Z; R17-M1). A row with exactly one of bits 23:22
   set is decoded without inversion, and correction covers bits 21:0 only (the boot
   ROM's own BRP comment names both bits, `varm_otp.c` L394-397; picotool 2.3.1's `otp
   get` display flips a redundant copy only when both are set, main.cpp L9247, a display
   path, not a hardware read); the hardware's behaviour for one bit is pending H0
   (R18-N1, R19-M2). The row stream still carries every walked row's full raw 24 bits
   (item 4). The walked rows are bounded to the structure's fixed maximum, the address
   plus 0 to 381 (an offset of at most 255 and at most 127 rows). Rows past 0xfff do not
   exist: they are left out, and a definition or a board-version character there counts
   as zero (a character reads as 0x00, U+0000; R17-N2). A white-label row that is also a
   revision row of the table below keeps that row's form and is emitted once. A
   **white-label anomaly** is a walked row that is not a clean ECC encoding (either of
   bits 23:22 set, or bits 21:0 not `otp_calculate_ecc` of bits 15:0), that the ECC read
   cannot correct (it counts as 0 for the walk; its raw value is still hashed), or that
   the host cannot read (then no id exists, since that row has no raw value), or a
   structure or string row that lands on a row with a fixed bit (the `CRIT1`,
   `BOOT_FLAGS0` and `BOOT_FLAGS1` rows, key slots 1 to 3 and the page locks of pages 1
   and 2, which include every row provisioning writes) (V9, V11, V12, V13, V18). Its
   outcome is S4's row P7 at the precheck; at the image check a walked-row fault leaves
   no id and condemns (row C2), and any other changed walked row changes the id (C3) (UI
   brainstorm ruling 2026-10-05 06:30Z, which replaces 04:55Z's split by the rows the
   boot ROM itself reads, its buffer table and its two texts).

A `USB_BOOT_FLAGS` valid bit counts as set by a per-bit majority over the three copies
(set in at least two), as the boot ROM decides the white label (pico-bootrom-rp2350
master, `src/nsboot/native/usb_device.c` L1755-1762,
https://github.com/raspberrypi/pico-bootrom-rp2350/blob/master/src/nsboot/native/usb_device.c;
the source is the A4 boot ROM, pico-bootrom-rp2350 c6cdb17, tag `A4`), so the rule is
settled by source; only the datasheet's confirmation, and that retail units run that ROM
(H0, R19-M5), are pending H0 (R18-N3); one copy set and two clear counts as clear (V10)
(UI brainstorm ruling 2026-10-05 04:55Z, second addendum, which replaces the earlier
"any copy" rule). This rule only decides which rows the walk follows and whether the
board version is decoded; the three copies are hashed as their own rows. That the
white-label string rows are ECC rows, so that the ECC read applies to them, is
*inferred* (the structure's 16 rows are ECC, `otp_data.h`; picotool 2.3.1 writes white
labels with ECC by default), pending H0. The id is the digest's first 8 bytes, written
like the CHIPID (16 characters, four bits each, most significant first), with A7's check
characters over the CHIPID and the id. A row of the id's row set (item 4) that is not a
walked row and that the host cannot read leaves no id (S4 rows P6 and C2; V19, V20,
V22). At the precheck it condemns, sub-id (iii) (P6), when the lock of its page (the
page of row r is r divided by 64; its locks are rows 0xf80 plus twice the page, and the
next) holds its retail value, and it is "Refused: revision unknown" (P7) when that lock
differs from its retail value (V22) (UI brainstorm rulings 2026-10-05 06:45Z, item 3
with its clarification, and 06:55Z, item C). So does an unreadable walked row (P7, C2),
and, at the image check, any walked-row fault (C2); a fixed-bit fault (a key fault, or
a readable fixed bit off its retail value) condemns before the id is computed (S4 rows
P4, P6), but an unreadable row under a lock whose retail value is per revision (every
lock but the fixed locks of pages 1 and 2) needs that value, so it is judged after the
id is computed and looked up: on a board whose id has no record it is not judged, and
the board is refused (P7) with the unknown-id cause, which a later release that records
the id lifts, that release then judging the row by the id's lock record (P6 or P7); an
unreadable fixed row under the fixed locks of pages 1 and 2 needs no id and can still
be P6 first (07:25Z, item (a); the spec's R38-M3 reading; R25-M2). A lock holds its retail value when it equals the
value recorded for that lock row in the record of the board's own revision id, in the
running release's reference data (S3), which are H0's reads of retail units under the
two-unit rule (UI brainstorm ruling 2026-10-05 07:25Z, item (a), which replaces this
plan's "some recorded revision" reading of 07:00Z, item 1; R23-M1); a board whose id
has no record is already refused (P7). A board with no id (a row of the id's row set
unreadable: V19, V20, V22) has no own revision id to compare with; for it alone, a
lock holds its retail value if it equals that lock row's value in any recorded
revision, so an unreadable row of the id's row set under such a lock stays P6
(condemned, (iii)), and V19 and V20 do not change (UI brainstorm ruling 2026-10-05
07:50Z, the no-id case only; R25-M1). The vectors fix the retail
lock values at 0, one recorded id's lock rows, a placeholder pending H0, as a test
fixture (the script's `RETAIL_LOCK`) that H0's values do not change; its page 0 lock
of 0 has the write lock clear, which S4's precheck finds first as a fixed-bit fault
(P6), so the vectors test the id function alone. A fixed row (item 4 leaves it out of the
id) that the host cannot read is split the same way at the precheck: (iii) (P6) under
its page's retail lock, "Refused: revision unknown" (P7) under a lock that differs (V25,
V24; UI brainstorm ruling 2026-10-05 07:10Z, item 4). A lock row the host cannot read is
not judged by any lock: at the precheck it is (iii) (P6), whatever its own page's lock
(V23), and at the image check (iii), row C2 for the lock rows of pages 0 and 3 to 63
(rows of the id's row set, so no id) and row C8 for those of pages 1 and 2, unless a
more severe row also applies (R24-M6, as the spec's R37-M2 fold places them; UI
brainstorm rulings 2026-10-05 07:15Z and 07:25Z, item (c); R23-N8; `otp_data.h` says
of every lock row "This OTP location is always readable"). A walked row that is also a
lock row (a structure on the lock rows, V5's shape) and that the host cannot read is
an unreadable lock row: P6, evaluated before P7's white-label rule, as the script does
(V26; R24-N4). The fixed rows outside the lock rows lie on pages 1
and 2, whose locks are themselves fixed rows: a lock there off its retail value is a
fixed-bit fault (P6) unless a prefix has partly written it, so 07:10Z's P7 branch is
reached only in that case. Every no-id case uses A7's CHIPID-only form. This section
owns the function; A7 implements it with the vectors below, and until A7 lands the
reference implementation is `design/agent-reports/PLAN-R15-revid-vectors.py` (UI
brainstorm rulings 2026-10-05 04:40Z and 04:55Z; R16-N3). H0's raw inputs (every row
read, every copy) are the primary record, and ids are derived from them; if this
definition changes before S7 is signed, every id is recomputed from the raw inputs, and
nothing freezes until S7 signs (UI brainstorm ruling 2026-10-05 04:55Z). **Every
comparison of revision data is byte equality of this encoding (the id's preimage)**:
recording's "different inputs" (S3), S3's load check, the precheck's recorded-id check
(S4 row P7) and the image check's (a) (S4 row C8) (R16-M1). The reference data is keyed
by the revision id; each record carries H0's raw reads, the primary record (UI
brainstorm ruling 2026-10-05 04:55Z), and the preimage §3b derives from them, and every
comparison uses the preimage (R17-M2); it also carries the reads behind it: the CHIPIDs
of the two qualifying units, or the named exception; S3 computes each id from the
preimage with A7's function, refuses to record an id already present with a different
preimage, refuses a record with neither two reads nor the exception, and, at build and
at load, re-derives the preimage from the record's raw reads with A7's function (for a
two-read record, a preimage from each qualifying unit's raw reads; the preimages must be
equal, and equal to the record's; R18-N2) and recomputes the id, refusing a record whose
preimage or id differs (R15-M1, R15-M2, R16-N2, R17-M2). So a recorded id whose preimage
differs from a board's is reachable only by a 64-bit collision, accidental or crafted,
and is S4's row P7 (the collision guard), a permanent refusal, since no later release
can record an id already present with a different preimage (R24-N3). **Recording.** A
revision id is recorded once two qualifying units, read independently, produce that
exact id (a unit may be one of the two reads for its own id: 03:55Z supersedes 03:40Z's
"a board is never its own reference"; UI brainstorm rulings 2026-10-05 03:55Z, 06:30Z
and 06:45Z, item 7), or by the named exception: Brian's typed ruling naming the board's
CHIPID and the revision id, never by default, for #4's id or for the development board
S4's real-board run uses (UI R29-M1; UI brainstorm ruling 2026-10-05 06:30Z). H0 owns
the reads. The bit lists are taken from pico-sdk's generated register header
`src/rp2350/hardware_regs/include/hardware/regs/otp_data.h` (master 079c6f3,
https://github.com/raspberrypi/pico-sdk/blob/master/src/rp2350/hardware_regs/include/hardware/regs/otp_data.h),
generated, *inferred*, from the same register description as the RP2350 datasheet's OTP
data list (the header says only that it is generated). This header is the authoritative
source for bit positions in this plan (UI brainstorm ruling 2026-10-05 04:00Z, sourcing
note); H0 checks the table against the datasheet's OTP register section
(https://datasheets.raspberrypi.com/rp2350/rp2350-datasheet.pdf) before S4 ships.
Redundant copies (R1 to R7, or R1 and R2) take their row's classes; bits 23:0 of each
row are listed, ECC rows by value.

| Row (address, copies) | Bits | Class | Retail → provisioned |
|---|---|---|---|
| `CRIT0` (0x038, 8 copies to 0x03f) | 0 `ARM_DISABLE`, 1 `RISCV_DISABLE` | revision (unclassified, 04:15Z) | reference |
| `CRIT0` | 23:2 (no named field) | revision (unclassified, 04:15Z) | reference |
| `CRIT1` (0x040, 8 copies to 0x047) | 0 `SECURE_BOOT_ENABLE` | fixed (an OTP-boot flag, must be found set, 06:45Z) | H0's value (set on a retail SeedHammer) → same |
| `CRIT1` | 1 `SECURE_DEBUG_DISABLE`, 2 `DEBUG_DISABLE`, 3 `BOOT_ARCH`, 4 `GLITCH_DETECTOR_ENABLE`, 6:5 `GLITCH_DETECTOR_SENS`, 23:7 (no named field) | revision (bits provisioning leaves alone, 03:55Z) | reference |
| `BOOT_FLAGS0` (0x048, 3 copies to 0x04a) | 13 `DISABLE_OTP_BOOT` | fixed | clear → set |
| `BOOT_FLAGS0` | 14 `ENABLE_OTP_BOOT` | fixed (must be found clear, 06:30Z) | clear → clear |
| `BOOT_FLAGS0` | 5 `FLASH_DEVINFO_ENABLE` | revision | reference |
| `BOOT_FLAGS0` | 11 `ROLLBACK_REQUIRED` | fixed (must be found clear, UI brainstorm ruling 2026-10-05 08:05Z, item 1; found set in any copy at the precheck: S4 row P7, permanent, before any write) | clear → clear (H0's Done-when gates on every retail unit read having it clear; found set in any copy at an image check: S4 row C8, (iii), 08:10Z) |
| `BOOT_FLAGS0` | 1 `ENABLE_BOOTSEL_LED`, 2 `ENABLE_BOOTSEL_NON_DEFAULT_PLL_XOSC_CFG`, 3 `FLASH_IO_VOLTAGE_1V8`, 4 `FAST_SIGCHECK_ROSC_DIV`, 6 `OVERRIDE_FLASH_PARTITION_SLOT_SIZE`, 7 `SINGLE_FLASH_BINARY`, 8 `DISABLE_AUTO_SWITCH_ARCH`, 9 `SECURE_PARTITION_TABLE`, 10 `HASHED_PARTITION_TABLE`, 12 `DISABLE_FLASH_BOOT`, 15 `DISABLE_POWER_SCRATCH`, 16 `DISABLE_WATCHDOG_SCRATCH`, 17 `DISABLE_BOOTSEL_USB_MSD_IFC`, 18 `DISABLE_BOOTSEL_USB_PICOBOOT_IFC`, 19 `DISABLE_BOOTSEL_UART_BOOT`, 20 `DISABLE_XIP_ACCESS_ON_SRAM_ENTRY`, 21 `DISABLE_SRAM_WINDOW_BOOT`; 0, 23:22 (no named field) | revision (unclassified, 04:15Z) | reference |
| `BOOT_FLAGS1` (0x04b, 3 copies to 0x04d) | 3:0 `KEY_VALID` | fixed | slot 0 set, slots 1 to 3 clear (on #1 to #3 slot 1 is set, for `846aa289…`, a prefix of provisioning) → slots 0 and 1 set, 2 and 3 clear |
| `BOOT_FLAGS1` | 11:8 `KEY_INVALID` | fixed | clear → clear, or 0xC under Advanced (§9 item 14); either completes the sequence (S4 row P2), the check sheet and the registry record which one each board got, and the image check expects that value (UI brainstorm rulings 2026-10-05 07:10Z, item 1, and 07:15Z) |
| `BOOT_FLAGS1` | 18:16 `DOUBLE_TAP_DELAY`, 19 `DOUBLE_TAP`; 7:4, 15:12, 23:20 (no named field) | revision (unclassified, 04:15Z) | reference |
| Boot key slot 0 `BOOTKEY0` (0x080 to 0x08f, 16 ECC rows) | whole value | revision (06:30Z) | reference (SeedHammer's production key hash on the units H0 reads) |
| Boot keys `BOOTKEY1` to `BOOTKEY3` (0x090 to 0x0bf, 16 ECC rows each) | whole value | fixed | slots 1 to 3 empty (`846aa289…` in slot 1 on #1 to #3) → slot 1 the one fork key hash the release pins; slots 2 and 3 empty |
| `FLASH_DEVINFO` (0x054, ECC) | whole value (`CS1_GPIO`, `D8H_ERASE_SUPPORTED`, `CS0_SIZE`, `CS1_SIZE`) | revision | reference |
| `USB_BOOT_FLAGS` (0x059, 3 copies to 0x05b) | all bits (the white-label valid bits, `WHITE_LABEL_ADDR_VALID`, `DP_DM_SWAP`) | revision | reference |
| `USB_WHITE_LABEL_ADDR` (0x05c) and the white-label structure it points to | whole value | revision | reference |
| Page locks of pages 1 and 2 (`PAGE1_LOCK0` to `PAGE2_LOCK1`, 0xf82 to 0xf85) | all bits (`KEY_W`, `KEY_R`, `NO_KEY_STATE`; `LOCK_S`, `LOCK_NS`, `LOCK_BL`; their R1 and R2 copies) | fixed | H0's value, by exact equality → the runbook's values (§3a); retail is *likely* `LOCK0` 0 and `LOCK1` 0x040404, pending H0 (UI §4.4; H0 reads it; spec R39-N9); these bits stay fixed; if H0 finds that provisioning has no page-lock step (the retail values equal the provisioned ones), that is not a reclassification: a spec change adding the lock step, with provisioned values that differ from the retail ones, is filed before S4 ships (UI brainstorm ruling 2026-10-05 06:45Z, item 2, which replaces 04:15Z's removal of the step; R23-M7) |
| Page 0's lock rows (`PAGE0_LOCK0`, `PAGE0_LOCK1`, 0xf80, 0xf81) | page 0's write lock, as the factory sets it: `LOCK1`'s `LOCK_S` (bits 1:0, copies 9:8 and 17:16) at read-only or stricter; `LOCK_BL` alone does not count (the copies combined by 3-way majority vote, `otp_data.h`; H0 confirms against the datasheet; §3b item 4; R38-M1, R39-N6) | fixed (must be found set, 07:25Z item 1, guard) | set → set; clear at retail is *likely* (UI brainstorm ruling 2026-10-05 07:45Z, item 2); if H0 confirms it, a spec change before S4: a separate per-chip-rows hash on the check sheet, a mismatch in it (i), and these bits become revision bits (§3b, the fallback) |
| Page locks of every other page, and page 0's other lock bits (0xf80, 0xf81, 0xf86 to 0xfff) | all bits (page 0: all but its write lock) | revision (06:30Z) | reference (H0 reads every page) |

Revision-id vectors (R15-I1; UI brainstorm rulings 2026-10-05 04:55Z, with its R16
rulings, and 06:30Z, which adds slot 0's key rows and the other pages' locks to the row
stream, so every id changed, and folds the white-label outcomes into one refusal),
computed with `design/agent-reports/PLAN-R15-revid-vectors.py`, which prints every
input; V1's and V3's inputs are given in full and were rechecked with `sha256sum`. Rows
not listed read 0. An ECC row listed by its data holds picotool 2.3.1's
`otp_calculate_ecc` value of it (main.cpp L5474-5486; data 0x0c00 is raw 0x1e0c00). The
masks and row forms follow the table above, so every id here is pending H0's datasheet
check of the table, and V3, V4 and V8 also pend H0 on the board-version field and the
string rows' ECC form. The precheck evaluates the fixed bits first (S4 rows P4 and P6;
R23-N1); the statuses are the id function's: "refused" is S4's row P7 (V9, V11, V12,
V13, V18, V22, V24) and "no id, condemned" is row P6 (V19, V20, V23, V25, V26). The vectors
that exercised only 04:55Z's split (V14 to V17 and V17c) are retired; the others keep
their numbers; V21 and V22 are new in draft 8, and V23 to V25 and the dump-hash vectors
D1 to D4 in R23, V26 and D5 in R24, and V27 in R25 (a fixed bit S4 refuses before the
id is used, so the id function gives V1's id). None is a retail read.

```
V1  ROM version byte 4 (A4); every row 0; no white label.
    id 0833bcf14fbd482b; input (866 bytes):
    0017726566756769756d2d7265766973696f6e2d69642d763100024134000000
    380000000039000000003a000000003b000000003c000000003d000000003e00
    0000003f00000000400000000041000000004200000000430000000044000000
    00450000000046000000004700000000480000000049000000004a000000004b
    000000004c000000004d00000000540000000059000000005a000000005b0000
    00005c0000000080000000008100000000820000000083000000008400000000
    850000000086000000008700000000880000000089000000008a000000008b00
    0000008c000000008d000000008e000000008f0000000f800000000f81000000
    0f860000000f870000000f880000000f890000000f8a0000000f8b0000000f8c
    0000000f8d0000000f8e0000000f8f0000000f900000000f910000000f920000
    000f930000000f940000000f950000000f960000000f970000000f980000000f
    990000000f9a0000000f9b0000000f9c0000000f9d0000000f9e0000000f9f00
    00000fa00000000fa10000000fa20000000fa30000000fa40000000fa5000000
    0fa60000000fa70000000fa80000000fa90000000faa0000000fab0000000fac
    0000000fad0000000fae0000000faf0000000fb00000000fb10000000fb20000
    000fb30000000fb40000000fb50000000fb60000000fb70000000fb80000000f
    b90000000fba0000000fbb0000000fbc0000000fbd0000000fbe0000000fbf00
    00000fc00000000fc10000000fc20000000fc30000000fc40000000fc5000000
    0fc60000000fc70000000fc80000000fc90000000fca0000000fcb0000000fcc
    0000000fcd0000000fce0000000fcf0000000fd00000000fd10000000fd20000
    000fd30000000fd40000000fd50000000fd60000000fd70000000fd80000000f
    d90000000fda0000000fdb0000000fdc0000000fdd0000000fde0000000fdf00
    00000fe00000000fe10000000fe20000000fe30000000fe40000000fe5000000
    0fe60000000fe70000000fe80000000fe90000000fea0000000feb0000000fec
    0000000fed0000000fee0000000fef0000000ff00000000ff10000000ff20000
    000ff30000000ff40000000ff50000000ff60000000ff70000000ff80000000f
    f90000000ffa0000000ffb0000000ffc0000000ffd0000000ffe0000000fff00
    0000
V2  V1 plus fixed bits: BOOT_FLAGS0 bit 13 (0x002000) and BOOT_FLAGS1 0x000003,
    in all three copies; slot 1's key rows (0x090 to 0x09f) data 0x1111; pages 1 and 2's
    locks (0xf82 to 0xf85). Same input as V1 (masked or left out); id 0833bcf14fbd482b.
V3  A4; USB_BOOT_FLAGS 0x400e00 (x3); FLASH_DEVINFO 0x0c00; USB_WHITE_LABEL_ADDR
    0x0100; 0x109 0x1002, 0x10a 0x1104, 0x10b 0x1301 (vendor, product, version);
    0x110 0x4853, 0x111 0x4853, 0x112 0x4949, 0x113 0x0035 ("SH", "SHII", "5").
    Board version "5". id 64e8fb37bd09e010; input (967 bytes):
    0017726566756769756d2d7265766973696f6e2d69642d763100024134000135
    00380000000039000000003a000000003b000000003c000000003d000000003e
    000000003f000000004000000000410000000042000000004300000000440000
    0000450000000046000000004700000000480000000049000000004a00000000
    4b000000004c000000004d00000000541e0c000059400e00005a400e00005b40
    0e00005c0d010000800000000081000000008200000000830000000084000000
    00850000000086000000008700000000880000000089000000008a000000008b
    000000008c000000008d000000008e000000008f000000010000000001010000
    0001020000000103000000010400000001050000000106000000010700000001
    080000000109171002010a191104010b121301010c000000010d000000010e00
    0000010f00000001102148530111214853011227494901130600350f80000000
    0f810000000f860000000f870000000f880000000f890000000f8a0000000f8b
    0000000f8c0000000f8d0000000f8e0000000f8f0000000f900000000f910000
    000f920000000f930000000f940000000f950000000f960000000f970000000f
    980000000f990000000f9a0000000f9b0000000f9c0000000f9d0000000f9e00
    00000f9f0000000fa00000000fa10000000fa20000000fa30000000fa4000000
    0fa50000000fa60000000fa70000000fa80000000fa90000000faa0000000fab
    0000000fac0000000fad0000000fae0000000faf0000000fb00000000fb10000
    000fb20000000fb30000000fb40000000fb50000000fb60000000fb70000000f
    b80000000fb90000000fba0000000fbb0000000fbc0000000fbd0000000fbe00
    00000fbf0000000fc00000000fc10000000fc20000000fc30000000fc4000000
    0fc50000000fc60000000fc70000000fc80000000fc90000000fca0000000fcb
    0000000fcc0000000fcd0000000fce0000000fcf0000000fd00000000fd10000
    000fd20000000fd30000000fd40000000fd50000000fd60000000fd70000000f
    d80000000fd90000000fda0000000fdb0000000fdc0000000fdd0000000fde00
    00000fdf0000000fe00000000fe10000000fe20000000fe30000000fe4000000
    0fe50000000fe60000000fe70000000fe80000000fe90000000fea0000000feb
    0000000fec0000000fed0000000fee0000000fef0000000ff00000000ff10000
    000ff20000000ff30000000ff40000000ff50000000ff60000000ff70000000f
    f80000000ff90000000ffa0000000ffb0000000ffc0000000ffd0000000ffe00
    00000fff000000
V4  V3 with 0x10b 0x1381 (Unicode bit set): board version empty. id 9d6de337405f3e88.
V5  A4; USB_BOOT_FLAGS 0x400000 (x3); USB_WHITE_LABEL_ADDR 0x0ffa: rows 0xffa to
    0xfff are page locks of pages 61 to 63 (revision rows, walked, clean), the rest are
    past 0xfff (left out). id 9f13b9da98d8e446.
V6  V1 with ROM version byte 2 (A2). id f2a45ae169f0974e.
V7  V3 with FLASH_DEVINFO BRP-flipped: raw 0xff0c00 in place of 0x1e0c00 (same bits
    15:0). id 0aa2af0722fa921e, not V3's.
V8  A4; USB_BOOT_FLAGS 0x400800 (x3); USB_WHITE_LABEL_ADDR 0x0010 (below 0x038);
    0x01b 0x1001 (version: 1 character at offset 0x10); 0x020 0x0035 ("5").
    Board version "5". id 26edf673bf5aa735.
V9  A4; USB_BOOT_FLAGS 0x400000 (x3); USB_WHITE_LABEL_ADDR 0x0088: the structure
    lies on slot 0's key rows (revision rows) and slot 1's (fixed rows, left out):
    refused. id c468289a5dffe292.
V10 V3 with USB_BOOT_FLAGS 0x400e00 in the first copy only (0x05a, 0x05b read 0):
    the majority is clear, so no white-label row is walked; board version empty.
    id 23459dabfb87eab9.
V11 V3 with USB_WHITE_LABEL_ADDR raw 0xf2feff (BRP set; raw bits 15:0 0xfeff): the ECC
    read inverts it to 0x0100, so the walk follows V3's structure. Refused (not clean).
    id fd2cc672988dae21.
V12 V3 with 0x10b raw 0x121300 (bit 0 of 0x121301 cleared): the ECC read corrects it
    to 0x1301, so the board version is "5". Refused (needs correction).
    id ac2cf5a05f7ae582.
V13 V3 with 0x10b raw 0x121302 (two bits off 0x121301): uncorrectable, so definition
    11 counts as 0 and the board version is empty. Refused, with an id.
    id 5eacffe70c88760e.
V18 V3 with 0x10e (definition 14, valid bit clear) unreadable by the host: refused,
    with no id (the row has no raw value).
V19 V3 with 0x03a (a CRIT0 copy) unreadable by the host: no id (condemned (iii)).
V20 V1 with 0x05c (USB_WHITE_LABEL_ADDR; the address-valid majority clear, so not a
    walked row) unreadable by the host: no id (condemned (iii)).
V21 V1 with slot 0's key rows (0x080 to 0x08f) data 0x5a5a and page 0's LOCK1 (0xf81)
    0x040404: both revision rows. id 16ef455f84786156, not V1's.
V22 V19 with page 0's LOCK1 (0xf81) 0x040404, which differs from the retail value the
    vectors take (0): the unreadable CRIT0 copy is under a lock that differs, so
    refused, with no id (UI brainstorm ruling 2026-10-05 06:55Z, item C).
V23 V1 with page 1's LOCK0 (0xf82) unreadable and page 62's LOCK1 (0xffd) 0x040404:
    an unreadable lock row, whatever its page's lock: no id (condemned (iii); 07:15Z).
V24 V1 with a slot 3 key row (0x0b0, a fixed row) unreadable and page 2's LOCK0
    (0xf84) 0x000001, which differs from the fixture: refused, with an id (the row is
    not in the id's row set) 0833bcf14fbd482b (07:10Z, item 4). At S4 a page-2 lock off
    retail outside a prefix is itself P6, found first.
V25 V1 with the same row unreadable under the retail locks: no id (condemned (iii)).
V26 V5 with page 61's LOCK1 (0xffb, a walked row and a lock row) unreadable: an
    unreadable lock row, evaluated first: no id (condemned (iii); R24-N4).
D1  Dump hash of V1's full dump (every row 0): baefe977b39639d0.
D2  Dump hash of V3: 999ad18a1ce00898.
D3  V1 with row 0x0c0 (page 3, outside §3b's set) data 0x1234: d613a8db26c860c3.
D4  Dump hash of V2 (fixed rows set; the id is V1's): 37470a520caaea7c.
D5  Dump hash of V25: none. A row the host cannot read has no raw value, so no dump
    hash exists; the board is already condemned or refused (P6, P7, C2 or C8) (R24-N2,
    R25-N2).
V27 V1 with BOOT_FLAGS0 bit 11 (ROLLBACK_REQUIRED, 0x000800) set in all three copies:
    a fixed bit, masked out of the id, so id 0833bcf14fbd482b, V1's; on a board whose other fixed bits are retail (page 0's write lock
    set), S4's precheck refuses it (P7, permanent) on the fixed bits, before the id is
    used; as printed, with the vectors' clear write lock, P6 finds that first (UI
    brainstorm ruling 2026-10-05 08:05Z, item 1; R25-I2; PLAN-R26-M8).
```

**The full dump and the rows outside §3b's set** (UI brainstorm rulings 2026-10-05
07:15Z, 07:20Z and 07:25Z). The precheck and the image check each read every OTP row,
0x000 to 0xfff (4096 rows: 64 pages of 64 rows, each 24 raw bits; 07:25Z, item (b),
which H0 checks against the datasheet), with one run of the pinned picotool's `otp
dump` ("Dump entire OTP"; raw 24-bit values by default; pages 0 to 60 read a page at a
time and the last three pages a row at a time, a page or row the boot ROM does not
permit marked `XXXXXXXX` in the listing and any other error failing the run; picotool
2.3.1 main.cpp L1410-1439 and L9331-9442,
https://github.com/raspberrypi/picotool/blob/2.3.1/main.cpp). S4 parses the listing of
that single run, with no `--output`; the BIN form is never used, since it writes a
refused row as 0 and `otp dump` writes either the BIN or the listing, never both
(main.cpp L9410-9437), so pairing them would join two reads (R24-M12). A row marked
`XXXXXXXX` is unreadable, never 0 (erased).

**Page 0's per-chip rows** (UI brainstorm ruling 2026-10-05 07:25Z, item 1) are the rows
of page 0 outside §3b's set that the factory writes per chip. From pico-sdk master's
`otp_data.h` (fetched raw from raw.githubusercontent.com in R24's fold): `CHIPID0` to
`CHIPID3` (0x000 to 0x003, a 64-bit random identifier "for this chip"), `RANDID0` to
`RANDID7` (0x004 to 0x00b, "generated during device test"), `ROSC_CALIB` (0x010) and
`LPOSC_CALIB` (0x011), both "measured during manufacturing", `NUM_GPIOS` (0x018, "Should
read 48 in the QFN80 package, and 30 in the QFN60 package"; per package rather than per
chip, but factory-written, so it is listed here; R24-M8), and `INFO_CRC0` and
`INFO_CRC1` (0x036, 0x037), a CRC32 "of OTP addresses 0x00 through 0x6b". Those
addresses are byte addresses, two data bytes per ECC row, so the CRC covers rows 0x000
to 0x035, the rows below `INFO_CRC0` itself (*inferred* from 0x6c / 2 = 0x36; the header
says only "OTP addresses"; UNVERIFIED against the datasheet, which could not be
fetched). The header names no row at 0x00c to 0x00f, 0x012 to 0x017 or 0x019 to 0x035;
whether the factory writes any of them is UNVERIFIED. H0 lists the exact per-chip rows
from the datasheet, and that list, not this one, is what S3 ships. They are left out of
the row comparison of rows P7 and C5 and of S3's two-read comparison; they stay in the
dump hash (C3) and in the CHIPID comparison (C1). **Guard:** page 0's write lock, as the
factory sets it, is a fixed bit that must be found set (the table above), so firmware
cannot write those rows and seed data cannot hide there; the lock is `LOCK_S` at
read-only or stricter, and `LOCK_BL` alone does not count ("No hardware effect",
`otp_data.h`; R38-M1, as the spec words it). That page 0 is not
write-locked at retail is *likely*, pending H0: if page 0's `LOCK1` reads 0x040404, as
§3b's table infers for pages 1 and 2 (UI §4.4), `LOCK_S` and `LOCK_BL` are clear, and
`LOCK_NS` read-only is, by `otp_data.h`, equivalent to read-write in hardware. **Fallback**
(07:25Z, item 1, kept by UI brainstorm ruling 2026-10-05 07:45Z, item 2, with H0
deciding): if H0 confirms page 0 is not write-locked, a spec change is filed before S4:
the check sheet adds a separate per-chip-rows hash, a mismatch in it is sub-id (i), and
the page-0 write-lock bits become revision bits, not fixed bits, since every honest
board would otherwise fail the check (they then stay whole in the id, as the vectors
already keep them).

**Every other row outside §3b's set** is judged against the reference for the revision
id, which carries each such row's value from H0's full dumps (S3; H0 records every
non-empty row outside §3b's set per revision id, page 0's per-chip rows apart; R24-M8):
at the precheck, a row whose value differs from the value recorded for the id, where
a row the record does not list is recorded as erased (raw value 0), so that an erased row
where the record holds a value is refused too, is S4 row P7, a cause lifted only when a
later release records those exact values for that id under the two-unit rule (07:20Z,
item 2; UI brainstorm ruling 2026-10-05 08:05Z, item 4, which replaces 07:15Z's "not
erased and not recorded" so that the precheck and the image check make the same
comparison; R25-M6); at the image check, a
row that differs from the signed release's reference for the id is S4 row C5, sub-id
(i), an OTP change since provisioning in which seed data could be, exposure from
provisioning (07:15Z; 07:20Z, item 1). Any row outside §3b's set that the host cannot
read, a per-chip row included, follows the lock split above at the precheck (P6 under
its page's retail lock, P7 under one that differs) and is (iii) (C8) at the image check;
it is not in the id's row set, so the id remains.

**The dump hash** (A7; its encoding confirmed by UI brainstorm ruling 2026-10-05 07:25Z,
item (b)) is the first 64 bits of SHA-256 over the framed domain tag
`refugium-otp-dump-v1` followed by every row 0x000 to 0xfff, ascending, each as its
two-byte address and three raw bytes, written like the revision id with A7's check
characters (D1 to D4). A board with a row the host cannot read has no dump hash (D5); it
is already condemned or refused. Provisioning's closing image check (step 6) shows the
hash of its full dump and the `KEY_INVALID` value provisioning set; the check sheet
carries both (07:15Z), and the user types both into the online app. A9's registry keeps
the dump hash, typed from the check sheet beside the id, and never the dump itself; the
dump is kept in no store, offline or online, and only typed codes cross from offline to
online (A10) (UI brainstorm ruling 2026-10-05 07:25Z, item 2, which corrects 07:20Z item
1's "full dump online"). A check's result is accepted online as provisioning's closing
check only while A9's registry shows that CHIPID's provisioning in progress, and only
with the provisioning number A9 issued at the precheck entry, folded into the closing
check's code (UI brainstorm rulings 2026-10-05 07:40Z, item 4, and 08:05Z, item 2; S4;
R25-N6); the offline check makes no registry lookup. Every other image check recomputes the hash of its own full dump and
compares it with the sheet's: a hash that differs is S4 row C3, condemned (iii), even
when every row comparison passes, since a wrong sheet cannot be told from a changed
board (07:20Z). So the image check compares every OTP row: §3b's set by the rules above,
every other row with the reference (page 0's per-chip rows only through the dump hash,
and the CHIPID rows also by C1), and all of them through the dump hash; seed data
written to OTP shows as a change and condemns, which is why a passing image check from a
later, independently obtained release is the custody exit (UI brainstorm rulings
2026-10-05 07:10Z, item 3, and 07:15Z). The exit applies to exactly one registry state:
a CHIPID **provisioned** that has taken seeds, creator- or holder-owned. It is never
offered for a condemned CHIPID (terminal) or a Retired one (every cause terminal, UI
brainstorm ruling 2026-10-05 08:35Z, item 2), neither of which can ever pass an image
check; a CHIPID in progress that has taken seeds (a one-button session) can pass only
its closing check, which makes it provisioned, and the exit then needs a later passing
check in that state; an unprovisioned CHIPID, or one with no entry, never takes seeds,
so needs no exit (UI brainstorm ruling 2026-10-05 08:35Z, consistency check; A9). The
exit is custody text, not an online action: A9 shows it only for that state
(PLAN-R27-M7).

## 4. Repositories and who owns what

| Work | Repository | Owner |
|---|---|---|
| M-1 catch-up, M0 library API, `mr-cli` rebuilt on it | `mnemonic-refugium` (build branch) | thread "Begin the Refugium build"; asked by FOLLOWUPS pair (below) |
| mr1 spec change: minting from the hot child's public record (merged: PR 45, af81664, §9 Q43, and PR 47, 0cf68d8, `--hot-parent-fp`); verify with a passphrase if it needs a ruling (§14 item 11); kit-note "never Import Codex32" (§14 item 13) | `mnemonic-refugium` spec | thread "Reusing seeds across key slots"; FOLLOWUPS pair each |
| E1 to E3 | `mnemonic-engrave` | a new thread "mnemonic-engrave for Refugium", started when this plan is green; FOLLOWUPS pair each |
| F1 to F9b | `bg002h/seedhammer` | a new thread "SeedHammer fork for Refugium", started when this plan is green; FOLLOWUPS pair each |
| No OTP rollback version, no TBYB and no partition table in any v1 fork image, enforced by F9a's and F9b's release check (`picotool info -a`; no partition table in the unsealed images built at fork main c0f9379, by the fork thread's report of 08:19Z; the sealed image UNVERIFIED until F9a's and F9b's release check) (UI brainstorm rulings 2026-10-05 07:40Z, item 1, and 08:10Z, item 4; R24-I1) | `bg002h/seedhammer` | thread "SeedHammer fork for Refugium"; this repo's FOLLOWUPS entry `mr-gui-f9-no-otp-rollback` (05cc6f4; its partition-table and power-on-boot text added at 1ed0eae; the fork thread's unsealed-image result of 08:19Z added at d2a5def, PLAN-R28-N1), companion mnemonic-engrave F-707 (bg002h/mnemonic-engrave commit 35daadb, PR 9, extended with the partition-table point at commit 3098076, PR 10, by the fork thread's report of 08:19Z; this repo's Companion line was added at ccdf915 and updated with 3098076 at da2be7e, PLAN-R27-N5); F-707 is the companion §4's cross-repo rule needs; whether a further entry goes in the fork's own tracker (`bg002h/seedhammer`, the entry's tier) is the UI brainstorm thread's call, which filed F-707 (R25-M9) |
| E4a, E4b, §9 decisions | Brian | asked by this thread as decision cards |
| H0, lanes A, S, U, R | `refugium-wallet` | this thread until the plan is green, then a build thread |

Cross-repo rule: each ask is a FOLLOWUPS entry in the target repo, with a companion
entry here, citing each other, closed in lockstep. The asks this plan files, by id:
`mr-gui-m1-catchup`, `mr-gui-m0-library-api`, `mr-gui-m0e-hot-child-public-record`
(spec), `mr-gui-verify-passphrase-ruling` (spec, if needed), `mr-gui-kit-note-codex32`
(spec), `mr-gui-e1-mr1-class`, `mr-gui-e2-library-surface`, `mr-gui-e3-otp-tooling`,
`mr-gui-f-refugium-features`, `mr-gui-f9-fork-release`, `mr-gui-f9-no-otp-rollback`,
`mr-gui-tip-anchor-refresh` (the
refresh of mr-codec's tip anchors before a release, mnemonic-refugium's
`mr-tip-anchor-refresh`).

Manual rule (CLAUDE.md): any `mr` flag change, M-1's included (`--check-all-epochs`,
hand-out `--reorder-slot`), updates the toolkit manual chapter `45-mr.md` in the same
PR; M0 aims for no flag change.

## 5. Phases

Notation: each phase lists **Depends**, **Delivers**, **Done when** (tests or checks that
must pass), and **Risk set** if it touches funds, seeds, keys, normative codec
behaviour or an irreversible action (R0 plan review plus adversarial execution review
mandatory). **Irreversible steps** (OTP writes on a SeedHammer, signing under a boot
key or a release key, mainnet funds, publication) each need Brian's typed go-ahead
naming the board's CHIPID or the artifact hash (for making a key, which has neither yet:
the sitting's date and the inventory entry it will fill, E4b), and the step. Review rounds (R0, R1,
and so on, reports `PLAN-R<n>`) are not the release phases R1 to R4 of lane R.

### Lane H: hardware confirmations (refugium-wallet, early)

**H0. Hardware confirmations.** One row per item in §3a marked H0, run on test devices
with the M15 test seeds on signet: the button route on SeedHammer #1 (first, since #4's
read below enters BOOTSEL by the button), the Edge explorer route, Coldcard USB data
off, export, registration, address display and signing at `m/270028'` on every Coldcard
model v1 lists (Mk4, Mk5, Q), each on the EDGE firmware floor the spec states, a model
H0 cannot confirm being removed from v1's list (UI brainstorm ruling 2026-10-05 04:00Z),
the Coldcard Q SeedQR check, write-protect stick models, and a raw OTP read (no write),
with E3a's pinned picotool, of SeedHammer #1's, #2's and #3's rows the precheck
compares, every row §3b names and every redundant copy included: `CRIT0` (eight copies),
`CRIT1` (eight copies), `BOOT_FLAGS0` (all three copies, `FLASH_DEVINFO_ENABLE`
included), `BOOT_FLAGS1` (all three copies), the boot-key rows of slots 0 to 3 (UI
brainstorm ruling 2026-10-05 04:00Z), `FLASH_DEVINFO`, `USB_BOOT_FLAGS` (three copies),
`USB_WHITE_LABEL_ADDR` and the white-label structure, and the `LOCK0` and `LOCK1` rows
of all 64 pages (row addresses in §3a), and, with `picotool otp dump`, every other OTP
row (the full dump, §3b; UI brainstorm ruling 2026-10-05 07:15Z), in one `otp dump`
run's listing (§3b; R24-M12), recording every non-empty row outside §3b's set per
revision id (rows expected non-empty are page 0's per-chip rows, `NUM_GPIOS` among them,
which H0 lists exactly from the datasheet, §3b; UI brainstorm ruling 2026-10-05 07:25Z,
item 1; R24-M8), checking the dump's 4096 rows (64 pages of 64 rows, 24 raw bits each)
against the datasheet (07:25Z, item (b)), confirming that page 0's write lock is set at
retail and naming its exact bits (§3b item 4; if it is not set, §3b's fallback applies;
07:25Z, item 1; 07:45Z, item 2), and reading `DEFAULT_BOOT_VERSION0` and `DEFAULT_BOOT_VERSION1` (0x04e to 0x053, all
copies) and `BOOT_FLAGS0`'s `ROLLBACK_REQUIRED` (bit 11, now a fixed bit that must be found
clear, UI brainstorm ruling 2026-10-05 08:05Z, item 1), recording whether upstream
firmware burns them (UI brainstorm ruling 2026-10-05 07:40Z, item 1; R24-I1); it confirms that these retail rows leave BOOTSEL reachable, and that a retail unit
reads every row the precheck compares (a row it cannot read is filed as a spec change
before S4 ships; UI brainstorm ruling 2026-10-05 04:55Z). It records each board's raw
inputs, every row read and every copy, as raw 24-bit values by row address, with the
white-label rows §3b's encoding reaches and the boot ROM's version byte: these are the
primary record, and each board's revision id is derived from them with §3b's function;
if §3b's definition changes before S7 is signed, every id is recomputed from the raw
inputs, and nothing freezes until S7 signs (UI brainstorm rulings 2026-10-05 04:40Z and
04:55Z). H0 also confirms that no retail unit has a white-label anomaly (§3b item 5; a
unit that has one is filed as a spec change before S4 ships, since S4 row P7 refuses it
for good; R16-M2, R17-M1). H0 also settles §3b's items pending H0 (the version byte, the
board-version field, the string rows' ECC form, and the hardware ECC read semantics §3b
item 5's walk uses, from the datasheet's OTP chapter: BRP inversion with both bits 23:22
set, the case of exactly one set, single-bit correction and detection, and what an
uncorrectable read returns), and checks them on the bench: on an E3a 4 MB Pico 2, an
OTP-only rehearsal board, it raw-writes a BRP row, a one-bit-BRP row and a
single-bit-error row, each in its own spare user page, and dumps them by hardware ECC
read with the pinned picotool (`picotool otp dump --ecc`, which issues the boot ROM's
ECC access, main.cpp L9331-9399, `bEcc` set at L9333 and L9378; not `otp get`, which
reads raw and only displays bits 15:0, L9187-9259); it then raw-writes a two-bit-error
row in a further spare page and dumps again, recording the value, the per-page error, or
a failed or faulted command (reconnecting in BOOTSEL), since `otp dump` reads a page at
a time and any error other than `PICOBOOT_NOT_PERMITTED` fails the whole run (main.cpp
L9378-9405); each pattern is also read raw (`otp get -r`) (R18-M4, R19-M2, R20-M4). H0
also confirms that every retail unit read reports silicon revision A4 (§3b's token), so
the A4 boot ROM source (pico-bootrom-rp2350 c6cdb17) governs §3b's majority rule and
address-0 rule; a retail unit of another revision is filed as a spec change before S4
ships (R19-M5). Before A7 lands, H0 derives ids with
`design/agent-reports/PLAN-R15-revid-vectors.py`, which reproduces §3b's vectors
(R16-N3); ids become final only when S3 builds them with A7's function from these inputs
(R15-M1). Revision ids are recorded by §3b's rule (two qualifying units, read
independently, giving that exact id, or Brian's named exception); each unit's OTP writes
since retail are recorded, per bit, in mnemonic-engrave's hardware inventory, and none
touches a revision bit (§3b) (the slot-1 key rows on #1 to #3 are fixed rows); H0 checks
this against the inventory. With fewer than two qualifying units of a revision id, a
new, sealed retail unit is read before any other use; if it produces that exact id it
makes up the second read, and otherwise its id is a new revision, needing its own second
unit (UI brainstorm rulings 2026-10-05 03:55Z and 04:40Z; R15-M3). #1 to #3 qualify,
since their inventory writes touch only fixed bits (slot-1 key rows and valid bit). Two
reads that give different ids are two different revisions, not a disagreement: each id
needs its own second, matching read before it is recorded. Two ids gate later phases.
**The development board's id** (S4): normally two of #1 to #3 give the same id; if no
two match, a new sealed unit is bought as the second read, or Brian rules by a typed
message naming that board's CHIPID and the revision id (UI brainstorm ruling 2026-10-05
06:30Z). **#4's id** (S7, S7b): Brian rules only when no second unit with #4's id can be
found, whether that id is recorded from its single read, on his typed ruling naming #4's
CHIPID and the revision id, never by default, named as an exception in the reference
record, or S7 waits for another board (UI R29-M1; UI brainstorm ruling 2026-10-05
04:40Z, which replaces 04:15Z's third-unit step; R15-N1). SeedHammer #4 (unused, never
connected) has as its first use a raw, read-only OTP read, before any other connection,
on the offline computer (S1's image, booted on a target laptop, with E3a's pinned
picotool), entering BOOTSEL by the button, never connected to an online machine (a host
in BOOTSEL can write OTP; UI brainstorm ruling 2026-10-05 04:15Z); that read is a
reference read for its revision id under the same rule (Brian 2026-10-05 03:51Z). A read
of the explicit 16 MB range in BOOTSEL on SeedHammer #1 completes with no boot-ROM
refusal (UI §4.4 marks this *inferred*; the erase over that range is confirmed at S4's
real-board run). Depends: M-1 (vectors at 270028), A3a (transport and recorder), E3a's
picotool pin, S1 (#4's read only), §9 item 5 (the bench rows' Pico 2 burn; R19-N1),
Brian at the bench. Delivers: a table (item, device and firmware, outcome, the spec text
it confirms or changes); recorded Coldcard transcripts for A3b; the raw inputs of every
read (every row and every copy, by row address), the primary record, with the revision
ids derived from them, added to mnemonic-engrave's hardware inventory. Done when: every
row has an outcome; a retail unit reads every row the precheck compares, or the row it
cannot read is filed as a spec change before S4 ships (UI brainstorm ruling 2026-10-05
04:55Z); no retail unit has a white-label anomaly, or that is filed as a spec change
before S4 ships (R16-M2, R17-M1); H0's recorded Coldcard sessions replay through A3a's
mock, byte for byte in the recorder's serialised form (A3a); the development board's
revision id is recorded by one of the routes above, or the missing read is named as
pending and S4's real-board run waits for it; #4's exact revision id is recorded, or the
missing read is named as pending (#4's read, or the second new sealed unit §9 item 10
provides), and S7 and S7b wait for it (S7 and S7b Depends); the §3b bit table is checked
against the RP2350 datasheet's OTP register section, and the ECC read semantics against
its OTP chapter and the bench rows above (R18-M4), on Brian's machine, since the
datasheet could not be fetched in the plan's reviews (PLAN-R20), every retail unit read
reporting A4, or a spec change filed (R19-M5), before S4 ships (UI brainstorm ruling
2026-10-05 04:00Z, sourcing note); H0 also reads whether the provisioning sequence has a
page-lock step for pages 1 and 2 (their retail locks against the runbook's provisioned
values): if it has none, that is not a reclassification, and a spec change adding the
lock step, choosing provisioned lock values that differ from the retail ones, is filed
before S4 ships (UI brainstorm ruling 2026-10-05 06:45Z, item 2; R23-M7); every retail
unit's full dump is read, and its non-empty rows outside §3b's set, other than the
per-chip rows H0 lists from the datasheet, are recorded per revision id (07:15Z;
07:25Z, item 1; R24-M8); page 0's write lock is found set on every retail unit read,
or, if H0 confirms page 0 is not write-locked (*likely*, 07:45Z, item 2), the fallback
spec change is filed before S4 ships: the per-chip-rows hash on the check sheet, a
mismatch in it (i), and the page-0 write-lock bits reclassed as revision bits (§3b;
07:25Z, item 1; 07:45Z, item 2); the rollback rows
(0x04e to 0x053) are recorded per unit (07:40Z, item 1), and `ROLLBACK_REQUIRED`
(`BOOT_FLAGS0` bit 11, a fixed bit, §3b) is found clear, in all three copies, on every
retail unit read; if any retail unit has it set, 07:40Z item 1 (no rollback version in
fork images) is reconsidered by the owner before S4 and F9a ship, and S4 and F9a wait
(UI brainstorm ruling 2026-10-05 08:05Z, item 1; R25-I2); any negative outcome or table difference is filed
as a spec change before U3 starts.

### Lane M: the format library (mnemonic-refugium)

**M-1. Catch-up.** Build mr1 PRs 32 to 35 on the build branch (guard cap, hand-out
`--reorder-slot`, journeys round 4, Pr on the card, retire `MainnetUntilPr` and
`NetworkNotGiven`). Owned by the build thread; listed because M0 starts from it.
Its re-validation also picks up any mr1 PR merged after §0's baseline (R2-A reported
PRs 36 and 37, master 6605fdbf). Done when: each PR's TRACE rows run by name with the
count quoted, the re-minted vector corpus passes the drift gate, and the toolkit manual
chapter `45-mr.md` covers the new flags. Risk set.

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

**M0b. `create_plan` and `create` as library calls.** Move presets, role table, seat-map
parsing, same-seed quorum, unnamed-seed refusals, signer warnings, sibling checks and
the minting sequence from `mr-cli` into `mr-codec` (or a new crate `mr-create`),
returning the M0a model. Add `mint_mk1` (the set's mk1 strings) and `export_descriptors`
(watch descriptors per member, split by chain and multipath). The network is a required
typed argument on every entry point, never an `Option`. The 24-word default and the
12-word override (D15) are library rules. The guard sweep's "checked to epoch c" and
`--check-all-epochs` are returned in the result, with the hand-out consents the draft
carries (`--reorder-slot`, `--lockup-slot`, `--lockup-no-window`), which A2 records; a
`create` refusal for a lock-up row or its window carries the opening dates and safe gap
mr prints per row. Long runs take a cancel flag and report progress. Input: the
flag-disposition table (A9a). Depends: M0a, A9a. Done when: the full `mr-cli` suite at
the M-1 head passes and the golden corpus is byte-identical with `mr-cli` rebuilt on the
call; the API carries exactly the flags A9a's table offers; new tests for collect mode
(a draft with N problems returns N), cancel, no network-less entry point (a compile-fail
test; the CLI maps a missing `--network` to mainnet, as PR 35 says), the 12-word refusal
without the override, `mint_mk1` against the M15 set's mk1 vectors, and
`export_descriptors` imported into Core regtest (A1). Risk set (minting).

**M0c. Checks and hand-out as structured calls.** `verify_set`, `verify_plate`,
`closing_checklist` (structured items, not shell lines), `plates_to_destroy` (new),
`index_check`, `letter_check`, `current` (already library), `build_kits` (already
library), and **`hand_out`**: the member and index for a setup at a tip, with every
guard `member`/`address` apply (the open-member guardrail and its confirmation, the
clamped-lock confirmation, the later-deposit reorder and lock-up window tests with the
consents passed in) as M0a diagnostics, and on a lock-up window refusal the longest lead
mr allows for that row (mr1 §7a step (2)), or "no longer lead" when none is longer than
the lead used; each refusal carries its kind (reorder, short window, missing stored
consent, open-member confirmation, or other), and a window refusal is always of the
short-window kind, so "consent now" is offered only for `--reorder-slot` and
`--lockup-slot` (UI brainstorm ruling 2026-10-05 03:25Z); `mr member`/`mr address`
rebuilt on it. Every consent flag `member`/`address` take (`--open-slot`,
`--accept-clamped`, `--reorder-slot`, `--lockup-slot`, `--lockup-no-window`,
`--accept-deadline`, `--beyond-horizon`, and `--accept-unconfirmed-seeds` and
`--compromised`) has a row in A9a's table: recorded, confirmed at each hand-out, or
never offered. Depends: M0b. Done when: golden corpus byte-identical (`member` and
`address` included); new tests for `plates_to_destroy` over every UI spec §8.2 change
kind, `verify_plate` per failure kind, `closing_checklist`'s items against the CLI's
lines on the M15 set, and `hand_out`'s open-member, clamped-lock, reorder, lock-up,
deadline and beyond-horizon refusals with and without each consent, each with its kind
(a lock-up row without `--lockup-slot` as a missing stored consent, an ended row as
other, every window refusal as short window and never offering "consent now", an
`--open-slot` refusal as the confirmation), and the longest lead returned on a window
refusal (equal to the lead mr1 §7a reads, by its E49 rule, from `mr current --slot S
--lead <horizon> --min-lead M` on the same row), and "no longer lead" when there is
none. Risk set.

**M0d. Sitting calls.** `seat_records` (one composite call),
`hot_child` (deriving the child and its public record; its parentage check, mr1
`verify`'s parentage form, needs the build's mirror of mr1 PRs 45 and 47 and is M0e's),
`verify_set` with seeds and passphrases
(closes FOLLOWUP `mr-m11-passphrase-prompt`; if the spec needs a ruling first,
`mr-gui-verify-passphrase-ruling` gates this item), plate loading, the child-detection
re-check, seat-key lines for holders. **The D13 boundary**: mr-codec has one `Seed` type
for hot and cold seeds, and its modules mix online items with seed-taking ones (seeds,
hot, history, export, bip85, kits, seatkey, plates), so the boundary is drawn item by
item. The online build keeps exactly one seed call, `hot_public_record(words,
parent_letter, index, parent_had_passphrase, hot_seat_paths, network) -> HotRecord`
(one seed, no passphrase, no seed set, no ms1; `parent_had_passphrase: bool` is the
answer mr1 records as `--hot-parent-passphrase`, and `parent_letter` the record's L,
so the result is the full `--hot-record` value; the hot child's letter, fingerprint, the
BIP 86, 84, 49 and 44 account xpubs, its key at this card's hot seat path and at each
`--hot-on` card's hot seat path where that card has no Fingerprints TLV entry there
(or `00000000`), and first addresses, at the stated index, as the `--hot-record` and
`--hot-key` values mr1 §5c requires; a child's words do not encode its index, so the
index is an input, which A9 checks against `hot_floor` for a new child and takes from
the named cards' child entry on a later setup; spec thread companion notes to mr1
PR 45, af81664). Beside it, a seed-free `hot_floor(cards, retired,
parent_letter)` gives the index the hot-seed field names (UI §4.6.4: from every card in
the bundle, confirmed or not, and every retired child; it cannot disprove a card, so it
can sit above mr's floor), refusing 16 or more with mr's text. Everything else that
reads seeds sits behind a `mr-codec` cargo feature `sitting`, off by default: `Seed`'s
constructors (`from_entropy` included), `read_seeds`, `SeedSet`, `read_ms1`, the BIP-85
derivations that take an `Xpriv`, the passphrase paths, and the seed variants of
`create`, `hand_out` and `verify_set` that M0b and M0c moved (they gain the gate here);
`Seed` and `SeedSet` themselves are not public without the feature; `letter_check`
splits into a seed-free word-1 letter (online, taking the wordlist language) and the
fingerprint form (gated). `mr-cli` enables `sitting`. M0d also delivers a `#[used]`
marker static under the feature, for A0d's controls, referenced from code the Sitting
binary's entry reaches (for example through `std::hint::black_box`), since `#[used]`
alone does not stop the linker dropping it. Depends: M0c. Done when: one test per UI
§4.1 sitting-call row, except `hot_child`'s parentage form and its `--hot-on` rerun
(M0e), including child detection and the seating passphrase-seed
fallback (`verify_set`), on the M15 seeds; a compile-fail test, in a crate outside mr's workspace, that
the gated calls are absent without the feature; `hot_public_record` equals the gated
path's record on the M15 hot child; the online word-1 letter equals the gated form's
letter on every M15 seed; `hot_floor` tests on the M15 bundle with a retired child. Risk
set.

Erratum (W-14 stage 4, design/SPEC_w14s4_root.md S4-E7): MD13 (c)
holds: mr-codec takes no `sitting` feature, so nothing in mr-codec is gated. The
sentences of M0d that put items behind a `mr-codec` feature `sitting`, have `mr-cli`
enable it, add the `#[used]` marker static, or test that gated calls are absent
without the feature are void (at L1086-L1095 and its Done when). The Sitting build is
mr-gui's own `sitting` feature.

**M0e. Minting from the hot child's public record.** The mr1 spec change is merged
(mnemonic-refugium PR 45, af81664: §5c *Minting from the hot child's public record*,
§9 Q43; UI §14 item 7; `mr-gui-m0e-hot-child-public-record` resolved); M0e moves the
build's record route (its "Build impact" list, mirrored by the build thread) into the
library: `create` with `--hot-child`, `--hot-record` (tried values included),
`--hot-key`, `--hot-parent-passphrase` and, where a named card needs it,
`--sibling-keys`, and the sharing form, `--hot-on` without `--hot`, which
every later setup uses (Brian, decision card 2026-10-05 13:43, "Every card"; UI
§4.6.1). Depends: the build's mirror of mr1 PRs 45 and 47, M0b, M0d. Done when: a mint from the
public record is byte-identical to the parent-seed mint on the M15 vectors where the
parent run's search takes the same index; mr1 §5c's `--hot-on` record vector (S, then
V with `--hot-on S`) passes; a sharing-form card, from a record and from seed P,
names the first card's child, and a "no" to its own-card question is refused; over a
bundle with a hot-seat card and a sharing-form card, the hot-seat card is named with
`--hot-on` and the sharing-form card only given, a "no" about it refusing nothing; a
tried child above the index, the parent's own keys given as the record (online and at
the sitting) and the fingerprint cross-check's refusals are refused with mr1's texts;
`--hot-parent-passphrase yes` is accepted, the parentage form passing with P's
passphrase and refusing without it; the no-hot-seat hint and a record mint's "newest
hot child" kit line and a sharing-form card's "set <id> shares child" line are
printed. M0e also takes mr1 PR 47's `--hot-parent-fp` (0cf68d8, §5c *The parent's
fingerprint*): required on a record run whose card has a non-hot seat of P's letter;
a seat of that letter with another known fingerprint refused, an unknown one only
warning. A9 supplies it from the child's parent export, the export made on seed P's own
signer that the profile stores with the child's record (the step-3 export of the
setup whose field took the child; on a profile restored from plates, the export at
"Restore the spending wallet", or after a device loss the new child's own step-3
export), never a later setup's own export of P, a fingerprint looked up by letter, a holder's
record or a card's TLV; it is not part of `hot_public_record`, whose signature is
unchanged. Done when: a record mint refuses a missing field where needed, a
`00000000` field, a seat of P's letter with another fingerprint and a field equal to
another letter's seat, and only warns for a seat of unknown fingerprint; the
parentage form's step (1) refuses seed P with a mistyped passphrase on a first-setup
card, and each field-mismatch text appears; a card whose seat of P's letter carries
`00000000` warns and mints, and its sitting refuses another seed there and passes
seed L; a sitting without that seat's key gives mr's "no fingerprint: give its plate
or record" refusal; each with mr1's text. M0e also
gives `hot_child` the parentage check: mr1 `verify`'s whole parentage form with seed P
and its passphrase, the floor and history rerun included, never the child's own words;
Done when it refuses a wrong child (another index, another passphrase), the child's
own words given as seed P, and seed P with a wrong passphrase, each with mr1's text.
Risk set.

**M0f. Shared texts.** The CLI's rewrites of library error texts move into the library
so `mr` and `mr-gui` show the same words. The seed-shaped-text matcher moves to the
library with parameters, so the online app applies the spec's own rule ("a run of 6 or
more BIP-39 words, or the prefix `ms1`, whatever the checksum") while `mr-cli` keeps
its own. Depends: M0b. Done when: golden corpus byte-identical; matcher tests at the
spec's 6-word and `ms1` thresholds, glued words and other wordlists.

**M0g. Remaining library surface.** The calls the GUI needs that mr has only as CLI text
or not at all: BIP 388 policy text and `member --as policy` (the `sc:` line);
`compromise_plan` (which setups a compromised seed fills, the destinations the library
allows, the `--compromised`/`--sibling`/`--retire-child` inputs for the new set);
`manual_commands` (the mr1 §7a commands filled in for a setup); `rebuild_from_plates`
(card plus mk1 strings to members and watch descriptors); the count of differing
characters between two strings (over mr-codec's existing `repair`); the hand-out consent
lines of the creator's kit notes as data (`handout_consents`): a parser from the printed
lines back to per-row consent flags, refusing any line it cannot read exactly, whose
output holds only the three stored consents (`--reorder-slot`, `--lockup-slot`,
`--lockup-no-window`) and never `--open-slot`, which stays a confirmation asked at every
hand-out (§10.2); and the composer of the app's own replacement line after a later
"consent now", which the parser reads back; the composed line is mr's line for that row
with the consented flag (`--reorder-slot` or `--lockup-slot`) added, keeping the row's
other consents and mr's checked-to suffix, then "consented <date>", so a replacement
never drops one. The later-reorder clause ("... when it needs `--reorder-slot`") is a
named "no consent" case. Depends: M0c. Done when: each call has tests against the M15
vectors, and the CLI paths that already exist are golden-corpus byte-identical; the
consent-line parser round-trips every line mr prints and every line the composer prints
(the "consented <date>" form included), refuses altered lines, never yields a consent
the line does not state, and on a line naming `--open-slot` yields no open-slot consent,
so `hand_out` still asks the open-member confirmation (tested end to end); a line
composed for a row that also holds `--lockup-slot` reads back with both; a composed
`--lockup-slot` line round-trips; a row that receives both consents in turn reads back
with both. These tests use a set whose kit notes state each consent (mr's `m13a` stress
set or `m14_regtest` set, picked before the tests are written), not only the M15 set,
whose rows may need none. Risk set.

### Lane E: mnemonic-engrave (cross-repo)

**E1. mr1 record class.** `Class::Mr` with its packed string form (one record per chunk,
canonical lowercase), partial-set rule, vectors, spec §3.3 amendment, R0 loop. me's
library takes the mr1 string validator as an injected function (a trait object the
caller supplies), so the library has no `mr-codec` dependency; me's own CLI supplies one
from `mr-codec` behind an optional feature `mr1-cli` that the app never enables, and
that me's own CI and release builds enable, so the `me` binary can pack mr1. The trait
carries more than validity: mr1 validity, the chunk identity that groups a set, and the
set-level decode verdict the partial-set rule needs; E1 states where it is threaded into
classification (a parameter or a process-wide registration). me's library has no default
validator: a caller must supply one. The app injects its own `mr-codec`, so one copy
serves both and no me commit is needed when the app moves its mr-codec rev. Depends: M-1
(string layer stable), E2 (one md-codec), A0 (the codec check). Done when: the vectors
pass in me through both the CLI's validator and an injected one; A0's codec check passes
on the app with me linked and shows no `mr-codec` reached through me. Risk set
(normative admission).

**E2. Library surface for the app.** Region padding as a library function; a
`[features]` table with a lean default (clap and rpassword, used only in `main.rs`,
become optional behind a `cli` feature that the `me` binary requires); `sysw::pack` and
`open` keep AES-256-GCM (the sealed path stays, aes-gcm is small); an md-codec pin equal
to mr's. md-codec moves by tagged release; when mr re-pins it, the E-lane thread bumps
me in the same week (FOLLOWUPS `mr-gui-e2-library-surface` carries the rule). Depends:
none. Done when: `refugium-wallet` builds against me with the lean features and one
md-codec; me's own tests pass.

**E3a. OTP tooling, rehearsal and the picotool pin.** Owns the picotool version
decision: one pinned picotool (2.3.1 by overlay with its pico-sdk, or 2.2.0-a4 if
2.3.1's field names, `otp set` copy behaviour or erase semantics differ in a way the
runbook did not cover), used by H0, E3a, S1, S4 and the fork's `nix develop`. The pin is
E3a's first deliverable, recorded before any board work; H0 and S1 wait only on it, not
on the rest of E3a. Then: `DISABLE_OTP_BOOT` write and read-back, `KEY_INVALID` 0xC as
an accepted state in the rehearsal script and its `--sh2-verify-valid` mode, the
precheck UI §4.4 lists (page locks, `ENABLE_OTP_BOOT` clear, `FLASH_DEVINFO_ENABLE` and
`FLASH_DEVINFO`, the white-label rows against H0's values), raw reads of all three
copies of each boot-flag row, explicit-range erase and save (§3a; a 4 MiB range on the 4
MB Pico 2, where a 16 MiB range would read aliases, so the 16 MiB range is proved only
in S4), and a **rehearsal profile**: the expected OTP state with a rehearsal key in slot
0 in place of SeedHammer's, no white-label comparison, and `FLASH_DEVINFO_ENABLE` and
`FLASH_DEVINFO` compared with the board's own values read before the run (the precheck's
comparison against H0's values is wired by S4 when H0's table lands and is tested there,
so E3a's own Done-when does not need H0), stating the rows it cannot prove (slot 0's
identity, white-label and `FLASH_DEVINFO` retail values, flash map above 4 MB). Depends:
none for the pin decision; §9 item 5 (consumable burns) for the board work. Done when:
the whole OTP sequence passes on 4 MB Pico 2 boards under the rehearsal profile,
including an injected unequal copy that the check refuses. Pico 2 boards are consumables
bought for rehearsal; their burns need no per-board go-ahead (§9 item 5 confirms). The
picotool line citations in this plan (main.cpp L1379, L1474, L5474-5486, L9187-9259,
L9247, L9331-9405) are for 2.3.1; if the pin is 2.2.0-a4, E3a re-checks each against it
before H0's bench rows (owner read M16).

**E3b. First real SeedHammer.** E3a's OTP steps on SeedHammer #1, which already trusts
`846aa289…` in slot 1: `DISABLE_OTP_BOOT`, and `KEY_INVALID` only if §9 item 14 allows
it on a test board. Depends: E3a, H0's button row and OTP rows, Brian (no longer E4a: E3b runs on
today's key, Brian 2026-10-07 01:58Z, keys at shipping).
**Irreversible**: Brian's typed go-ahead naming the board's CHIPID and each step. Done
when: the read-back matches the expected OTP state. Risk set.

**E4a. Fork release and key model.** Settled (§9 item 2; Brian 2026-10-05 03:40Z, card
plus message): development and rehearsals use the existing fork key `846aa289…`; a new
fork key, made offline, replaces it before the v1 release. E4a writes Model B (who holds
the fork key, rotation, revocation; in v1 each release pins one key, and its signed
manifest keeps a retired-key-hash field, empty in v1 (S3); rotation, meaning a
retired-key outcome with its precedence and flash rules plus moving engravers to slot 2,
is one item deferred past v1, §9 item 15; UI brainstorm ruling 2026-10-05 04:40Z, which
replaces 04:15Z item 5), a `copy-signature` that proves a signed UF2 is the reproducible
build plus a signature under the fork key, and a release procedure, which states that
no v1 fork image carries an OTP rollback version or a TBYB flag, since under secure
boot a rollback version that lists OTP rows makes the boot ROM write OTP at boot, or at
the image's buy when TBYB is set (pico-bootrom-rp2350 master and tag `A4`, identical,
`src/main/arm/varm_launch_image.c` L434-445, and `s_varm_crit_buy_update_otp_version`,
L111-145, which also sets `ROLLBACK_REQUIRED`; R25-N4), and a TBYB flag alone writes no
OTP but has no use in v1 (UI brainstorm ruling 2026-10-05 07:40Z, item 1; R24-I1;
FOLLOWUPS `mr-gui-f9-no-otp-rollback`). Boards #1 to #3,
which carry `846aa289…` in slot 1, stay development boards and never run a v1 release;
new SeedHammers, #4 first, take the new key (§9 item 10, Brian, decision card 2026-10-05
03:51Z; §7 board table). Depends: none (the decision is already made). Done when:
Brian's decision is recorded in this plan and in mnemonic-engrave's FOLLOWUPS, with the
procedure written. **Deferred to the release (Brian 2026-10-07 01:58Z, keys at shipping):** E4a and E4b run with
Lane R, before F9b and S7; development, rehearsals, E3b and F9a reuse the keys already in use
(`846aa289…` on SeedHammers #1 to #3, the rehearsal keys on Pico boards) until then. E4a
gates F9b only. Not deferred: the no-rollback-version, no-TBYB rule (§4, F-707), which F9a's
and F9b's release checks enforce now, since it guards against OTP writes, not keys.

**E4b. The v1 fork key.** The new key is made offline, its hash is recorded in
mnemonic-engrave's hardware inventory, and the v1 fork release (F9b) is signed under it.
Depends: E4a, Brian. **Irreversible**: making the key needs Brian's typed go-ahead
naming the key sitting's date and the inventory entry it will fill (the key's hash does
not exist before the act). Done when: the new key's hash is in the inventory. Only F9b,
S7 and S7b wait on E4b. Risk set (keys).

### Lane F: the SeedHammer fork (cross-repo, Go, strictly after Rust)

Each feature lands first in Rust with vectors (mr-codec or `refugium-codes`), then is
ported with a provenance pin and tested in `cmd/emu`. Feature work in the emulator needs
no release decision; only F9b waits on E4a and E4b (F9a no longer does, Brian 2026-10-07 01:58Z, keys at shipping). The fork's flake
adopts E3a's picotool pin, pico-sdk with it (an item of `mr-gui-f-refugium-features`).
Risk set throughout (seeds).

- **F1. mr1 string layer, payload reading and the card's QR.** Depends: E1. Done when:
  mr-codec's mr1 vectors and me's mr1 container vectors pass in the emulator, and
  mnemonic-refugium's Go-port FOLLOWUPS (`mr-bip93-length-accounting-go-port`,
  `mr-network-mainnet-alias`) are closed by F1 or marked not applicable after PR 35.
- **F2. Plan entry** (plan id as 4 words, session number, seed count, letters in use),
  CHIPID read from OTP in picotool's spelling, the image-check code it demands, the
  CHIPID shown at plan entry; holder entry (holder id and seat number, no session
  number). Plan entry takes no provisioning number: at the closing check that opens a
  one-button session the fork checks that session's ordinary code, which carries none
  (UI brainstorm ruling 2026-10-05 08:30Z, item 1; no F2 change). Depends: A7. Done when: A7's code vectors, holder variants included, match.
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
  entry off in the seed sitting. The OTP writer behind `lock-boot` (white-label strings,
  boot key, secure boot) is left out of the Refugium build by a build tag, so a
  reference to it fails to compile. Done when: a build test asserts both commands are
  absent from the binary and finds none of the writer's symbols, with a positive
  control on the upstream-profile build, and an emulator test shows NFC off from seed
  entry to power-off.
- **F8 (after v1).** Loading a seed from its plate, `seat_records` checks, closing runs
  on the SeedHammer (each against mr-codec vectors).
- **F9a. Rehearsal fork release.** A signed UF2 under today's development key (Brian 2026-10-07 01:58Z, keys at shipping), signed under
  `846aa289…`, its reproducible unsigned build, a fork `copy-signature` proof, and the
  hash the rehearsal Sitting releases (S3's tests, S4) pin. Depends: F1 to F7,
  E3a (the picotool pin its release check runs; R25-N5), H0 (its `ROLLBACK_REQUIRED`
  reading only, which S4 and F9a wait on; PLAN-R26-M1), Brian. **Irreversible**: signing under the fork key needs Brian's typed go-ahead
  naming the unsigned image hash. Done when: the unsigned image passes addendum G-13's
  one-machine gate (F9a's pre-release fork builds, the rehearsal images, pass on G-13
  alone, as S1's do; only the release-signed fork image, F9b, needs two builders, O-10;
  UI brainstorm ruling 2026-10-05 09:30Z, item 3; RC28-M8) and `copy-signature` verifies the signed one; F7's build test passes on the
  release; the release check runs the pinned picotool's `info -a` on the signed image
  (every block, not only the best one: picotool 2.3.1 main.cpp L4072-4097) and finds no
  "rollback version", "rollback rows" or "tbyb" line in any block (L3789-3797 print the
  first two whenever the version item lists OTP rows, and `seal --rollback` always lists
  them, defaulting to `DEFAULT_BOOT_VERSION0/1`, L6148-6152; L3721-3723 print "tbyb: not
  bought"), and the build's `seal` call passes no `--rollback`; it also finds no
  partition table in the signed image (no "partition table" line in any block of
  `info -a`, which prints one for a partition-table block, main.cpp L3733-3736), so the boot ROM has no
  A/B slots to choose between (the spec's R38-N8; the fork thread's report of 08:19Z found the unsealed default and
  `-tags refugium` images built at fork main c0f9379, with TinyGo 0.41.1 and the flake's
  flags, to carry exactly one picobin block, at 0x100000f8, holding only `IMAGE_DEF` and
  `LAST`, so no partition table; that matches TinyGo v0.41.1
  `targets/rp2350_embedded_block.s`, one `IMAGE_TYPE` item (0x42) and then `LAST`, with
  no `PARTITION_TABLE` item (0x0a, pico-sdk `picobin.h`), both checked at
  raw.githubusercontent.com, while the fork's build itself was not read here; the image
  after `picotool seal --sign --clear` stays UNVERIFIED, since the flake's `seal` call
  passes no partition table but the sealed image was not read, and this release check
  is what proves it; UI brainstorm ruling 2026-10-05 08:10Z, item 4; FOLLOWUPS
  `mr-gui-f9-no-otp-rollback`, updated at 1ed0eae; mnemonic-engrave F-707, extended with
  the partition-table point at mnemonic-engrave commit 3098076, PR 10, as the fork
  thread reports); it fails otherwise (UI
  brainstorm ruling 2026-10-05 07:40Z, item 1; R24-I1; R25-N7). The boot ROM writes OTP
  only for a version item that lists rows (`varm_launch_image.c` L434), so this suffices
  for "no OTP write" (a non-zero rollback version with no rows, which the pinned
  picotool's `seal` cannot make, writes nothing). The image carries no rollback version,
  so it boots only on a board with `ROLLBACK_REQUIRED` clear (L416-423), which S4's
  precheck requires (UI brainstorm ruling 2026-10-05 08:05Z, item 1).
- **F9b. v1 fork release.** The same, signed under E4b's new key: the release S7 pins
  (owner read M8, as E4 was split). Depends: F9a's build procedure, E4b, O-10 (§9 item 1:
  the second builder, under addendum G-13a; UI brainstorm ruling 2026-10-05 09:30Z, item
  3), Brian. **Irreversible**: as F9a. Done when: as F9a, on this release, the rollback
  and TBYB check included (07:40Z, item 1), except that G-13 alone does not pass it: two
  builders meeting addendum G-13a reproduce the unsigned image, G-13's one-machine gate
  never standing in for them (09:30Z, item 3; RC28-M8); the release has its own offline
  source archive in the fork, built and checked the same way as addendum G-10a's
  archive and mirrored by every builder (UI brainstorm ruling 2026-10-05 09:50Z, item 2;
  in F-703, mnemonic-engrave ae7dccc, PR 13; 09:55Z; `mr-gui-f9-fork-release`).

### Lane A: app crates (refugium-wallet, no window)

Lane A fans out from A0; within it only the stated Depends hold. Lane A's crates deny
clippy's `unwrap_used` and `expect_used` outside tests, as `mr-gui`'s hand-written
modules do (addendum G-5a), since a panic in a lane A crate is the same silent crash
(addendum P-20; both lints checked in rust-clippy master `clippy_lints/src/methods/mod.rs`).

**A0. Workspace and builds.** Cargo workspace; Rust 1.92.0 (addendum G-10; slint
1.18.1's `rust-version` is "1.92", its workspace `Cargo.toml` at tag v1.18.1, checked),
with mr-codec's tests also run on it (1.85 is its floor, not a cap); vendored
dependencies; the miniscript `[patch]` repeated; the Nix flake building a headless
binary for Linux and Windows (mingw) on x86_64 (tier 1) and, as tier 2, macOS
universal2 (x86_64 and arm64), cross-built on Linux (O-1 decided, Brian 2026-10-05
11:00Z; tier 2, Brian 13:51Z, addendum draft 30; PLAN-R28-M8), the architectures *default*,
pending Brian (addendum O-8, P-18); `cargo nextest` on the self-hosted runners; a
reproducibility check: addendum G-13's one-machine gate from day one, and two builders
with the same SHA256SUMS (addendum G-13a) once Brian names the second builder (addendum
O-10; P-6's interim; PLAN-R28-I1); clippy's `unwrap_used` and `expect_used` denied
outside tests in each lane A crate (its own `[lints.clippy]` table or crate attribute)
and in each hand-written module of `mr-gui`, never as a `[workspace.lints]` table that
`mr-gui` inherits, since the module `slint::include_modules!` generates emits `.unwrap()`
and is not denied (addendum G-5a; PLAN-R28-M7);
**supply chain**: cargo-deny with advisories and `[bans]`, the advisory database pinned
(`db-path`, fetching disabled, a `maximum-db-staleness`), run outside the hermetic build
(addendum P-9; R0-1-facts I6). Checked: cargo-deny's advisories configuration documents
`db-path` and `maximum-db-staleness` ("only checked when advisory database fetching has
been disabled"); fetching is disabled by the root `--offline` flag, which sets the
check's `disable_fetch` from 0.18.2 onward (0.18.2's `main.rs`, checked: "network access
disabled via --offline flag, disabling advisory database fetching"; 0.19.9's `main.rs`
the same, with `--frozen`; main's root `--offline` "Disables fetching crates, advisory
databases, and std-replacement-data", all checked), while the check-only `--disable-fetch` alias was removed in 0.20.0 (PR #881,
2026-07-09), so A0 uses `--offline` (PLAN-R28-N2). **Codec check**: CI fails if the resolved graph holds more than one copy of
`mr-codec`, `md-codec` or `mk-codec`. `ms-codec` is the exception: mr uses crates.io 0.9
and me git 0.10, and no ms-codec type crosses between them (the app hands me only public
mr1, md1 and mk1 strings, and neither the online nor the Sitting build passes an
ms-codec type between the two copies), so the check lists it with that reason. A
vector-replay test crate in the app workspace runs mr-codec's published corpus and me's
container vectors under the app's own `Cargo.lock`, since the app resolves its own
`bitcoin`, `secp256k1` and patched `miniscript`. The D13 checks are A0d. Depends: none
(PLAN-R28-N4: the toolchain is stated once, above). Done when: two builders (addendum G-13a)
produce the same headless binary on Linux and Windows; the macOS leg is tier 2 (Brian,
2026-10-05 13:51Z, "Let's put Mac as a tier 2 build priority"; addendum draft 30) and
is not part of A0's Done-when: it passes with addendum G-14, which gates only the first
release carrying macOS; the addendum's one-machine G-13 gate
runs in CI alongside, and never replaces, the two-builder check; until Brian names the
second builder (addendum O-10), A0 passes on G-13 alone and adds the independent
rebuild once he has (addendum P-6, which keeps "Depends: none" true while O-10 is open;
R3-M10); an `unwrap()` planted in a lane A crate, and one in a hand-written `mr-gui`
module, fails CI, while the generated Slint module builds (PLAN-R28-M7); the pinned nixpkgs builds a static Nix (addendum G-10a item 4) twice in clean
stores with identical output, checked in A0's first CI run; if it does not, the pin
moves, or an addendum G-10a remedy is applied, before the pin is accepted (addendum
P-22; R12-I1); cargo-deny runs in CI against the pinned advisory database and fails on a
planted banned crate (addendum P-9); the codec check runs in CI and fails on a
deliberately duplicated codec; the vector-replay crate passes on the vectors that exist
when A0 runs, and is re-run, in A6's Done-when, on M-1's re-minted corpus and E1's mr1
container vectors.

**A0d. D13 checks.** The online `mr-gui` is built without mr-gui's own `sitting` feature; only
the Sitting build enables it (MD13 (c): mr-codec has no features). A0d defines the Sitting build's cargo invocation, which
S1 adopts, so both release invocations exist when A0d runs. CI, on the exact release
invocations: `scripts/sitting-feature-check.sh` fails if mr-gui's `sitting` feature is on in
the online build (`cargo tree --locked -e features -i mr-gui -p mr-gui` prints `mr-gui
feature "sitting"`, or cargo fails), and its self-test fails if the line is missing
with `--features sitting`, and over S4's provisioning crate
(`refugium-provision`) fails if its test-only `rehearsal` feature is on in any release
build; the online graph contains no payload-writing code: S5's payload writer and S4's
picotool wrappers are behind `mr-gui`'s `sitting` feature
(PLAN-R28-N3), and the feature-graph check fails if they appear in the online build
(addendum P-9; R0-1-completeness C3); no release graph, online or Sitting, contains
async-hwi's `jade` feature or the `reqwest` crate, which `jade` pulls (async-hwi 0.0.32's
`default` features are ledger, specter, coldcard, bitbox, jade and service, and
`service` enables `jade` too: crates.io 0.0.32 and master `Cargo.toml`, checked), so A3a
takes async-hwi with `default-features = false` and the check fails otherwise (Jade
simply absent, enforced; PLAN-R28-M6); a public-API listing of `mr-codec` without `sitting` (rustdoc JSON on a
pinned nightly used only for this check) fails if any public item names `Seed`,
`SeedSet`, `SeedOptions`, `Ms1Plate`, `Xpriv` or a `Zeroizing` output (BIP-85 entropy
comes out as one) in its inputs or its outputs, walking returned types' public fields
and variants and resolving generic bounds and aliases, and fails if a public item that
takes a string or bytes (generic `AsRef<str>` bounds, `&[String]` and fixed arrays
included) is not on a reviewed allowlist (passphrases and ms1 strings are plain
strings, so the allowlist is how they are caught; `hot_public_record`, which takes
words, is one entry); M0d's marker static is checked present in the Sitting build and
absent in the online build (unstripped; the linker may drop a marker, so its absence
alone proves nothing and the feature-graph check is the primary). Erratum (W-14 stage 4,
design/SPEC_w14s4_root.md S4-E7): the public-API listing and M0d's marker static check
are void: mr-codec has no ungated/gated split, so its public API names `Seed` and
`Xpriv` in both builds; the online build stays word-free by having no word field
(§S4-4) and by `scripts/sitting-feature-check.sh`. Depends: A0, M0d.
Done when: each check runs in CI and fails on a deliberately mis-featured build (the
payload writer or a picotool wrapper pulled into the online build included, once S4's
and S5's crates exist, and async-hwi taken with its default features, which pulls
`jade` and `reqwest`), and the listing fails on each of three planted public items (one taking `Seed`, one
returning `Xpriv`, one taking an unlisted `&str`). The `rehearsal` arm is provoked in
S4, once its crate exists.

**A1. Node.** `core-rpc` crate on `jsonrpc` + `corepc-types`: cookie auth on 127.0.0.1,
the cookie read from the network-specific data directory (or `-rpccookiefile`), and on
Windows both `%LOCALAPPDATA%\Bitcoin` and the older `%APPDATA%\Bitcoin` checked, since
Core 28 moved the default and keeps using the old directory when it exists (Bitcoin
Core v28.0 `doc/release-notes.md`, "Windows Data Directory", checked); an unreadable
cookie gives a clear error and the `rpcauth` path; the chain map keeps `test` and
`testnet4` apart (Core v28.0 `src/util/chaintype.cpp`: "main", "test", "testnet4",
"signet", "regtest", checked; `testnet4` absent at v27.0, checked): a testnet profile is
bound when it is created to `testnet4` if the node is Core 28.0 or newer, otherwise to
`test` (testnet3), and never switches; a node later found on the other chain is "wrong
network for this profile" (UI brainstorm ruling 2026-10-05 09:20Z; the spec's R41-M4); a
testnet profile created with no node reachable is bound at its first successful
connection, before any address is shown (UI brainstorm ruling 2026-10-05 09:45Z, item 2; RC28-M2); A1 owns the chain label
shown with the profile and, for a Core 26 or 27 node, the spec's testnet3 text (UI
§4.2 "Which chain 'Testnet' is"), which U1 renders, with a U1 test, U1 depending on A1 (RC28-M2, RC2-M2), and custom signets are told apart (addendum P-15;
R0-1-facts I11) by this mechanism (PLAN-R28-M3; UI brainstorm ruling 2026-10-05 09:45Z, item 1, which replaces the
block-1 fallback of 09:25Z): every signet shares one genesis block and the `signet` data
directory, and before Core 29.0 `getblockchaininfo` reports no `signet_challenge` (absent
from `src/rpc/blockchain.cpp` at v26.0 to v28.0, present at v29.0, checked); on Core 29.0
and later the profile records the node's `signet_challenge` from `getblockchaininfo` and
compares it on every connection; on Core 26.0 to 28.x A1 calls `getblocktemplate` with
rules `["segwit","signet"]`, which returns `signet_challenge`, and records and compares
that. On any non-main chain `getblocktemplate` skips the not-connected and initial-sync
checks, so it works on a freshly started private signet (`src/rpc/mining.cpp` at v26.0:
L704 guards the not-connected error L706-707 and the initial-download error L710 with
`!IsTestChain()`, L768-769 requires the rules `segwit` and `signet` on signet, L944 pushes
`signet_challenge`; at v28.2: the guard at L726, the errors L728-733, `signet_challenge`
L968; `src/kernel/chainparams.h` L101: `IsTestChain()` is true for every chain but main;
verified by reading the source, not by running a node; the Done-when test below runs one).
There is no block-1 hash and no pinned default-signet hash; a profile moved across the
29.0 line is compared by the same recorded challenge;
a remote node over a SOCKS proxy (Tor) or an SSH tunnel with the user's acknowledgement
and the RPC password stored in the profile file (§4.2); Core version refusal below 26.0;
network matching the profile; descriptor watch wallets with a neutral name, imported
split by chain (`importdescriptors`); `scantxoutset` recovery scans (0..999 auto-extend,
over mr-codec's existing `export` scan plan); the nine node states of §4.2 (pruned below
birth, wallets disabled, rescan progress, old tip anchor and the rest); the tip anchor
and its refresh before a release (`mr-tip-anchor-refresh`). Depends: M0b
(`export_descriptors`). Done when: regtest tests on Core 31.1 and 26.0 pass, Core 25.x
is refused, each node state has a fixture test, and a remote node is reached through a
SOCKS5 proxy and through an SSH-forwarded port, refused without the acknowledgement, its
RPC password stored only inside the encrypted profile file; fixture tests of the cookie
in each network's directory and at `-rpccookiefile`, of both Windows data directories,
of an unreadable cookie's error, of `test` against `testnet4` (a testnet profile created
against a Core 28.0-or-later fixture bound to `testnet4`, one created against 26.0 bound
to `test`, and each, later shown a node on the other chain, in the "wrong network for
this profile" state, never re-bound; R41-M4, 09:20Z; a testnet profile created with no
node reachable, then connected to a 28.0 and to a 26.0 fixture, bound at that first
connection with no address shown before it, and the chain label and, on a 26.0 and a
27.x fixture, the testnet3 text verbatim; RC28-M2), and of two custom
signets told apart (addendum P-15), by `signet_challenge` from `getblockchaininfo` on a
Core 29.0-or-later fixture and by `getblocktemplate`'s `signet_challenge` on a 26.0
fixture (PLAN-R28-M3); fixture tests of moves across the 29.0 line: a profile made on a
28.x fixture moved to a 29.0 fixture of the same signet still matching, and one moved to
a 29.0 fixture of another custom signet shown as the wrong network (RC28-M9); and a test
against a real Core 26, 27 or 28 signet node, freshly started with no peers and no
blocks, where `getblocktemplate` with rules `["segwit","signet"]` returns the node's
`signet_challenge` and two such nodes with different challenges are told apart; the
source citation above is verified by reading the source, not by running a node
(UI brainstorm ruling 2026-10-05 09:45Z, item 1).

**A2. Setup model and dashboard data.** Setups, members, epochs, deadlines, funded state
per epoch, the used-index store, each setup's recorded hand-out consents, the
hot-balance ceiling, D-1 to D-5 items and epoch status tags (Refresh soon, Move soon,
Open), the epoch names (Origin, Roman numerals, "(mr epoch n)", Arabic above XXXIX,
accessible names), estimated dates when no node is reachable (never amounts), the
waypoint watch of the compromise flow; every address hand-out goes through M0c's
`hand_out` with the recorded consents, and a refusal carries mr's ways out by kind (UI
brainstorm ruling 2026-10-05 03:25Z: a refusal for `--reorder-slot` or for
`--lockup-slot`, a missing stored consent such as a lock-up row handed out without
`--lockup-slot` after "lines lost": mr's text, then Advanced "consent now", recorded as
a kit-note line, or a move to a new set; never "consent now" for `--lockup-no-window`,
since a window refusal always follows the short lock-up window row, the longest lead,
then only the move (R18-I1), nor for `--open-slot`, which is §10.2's confirmation at
each hand-out and never stored; any other kind, such as an ended row: only the move; in
every case, entering the kit-note consent lines again is a further way back); consents
read back from the kit notes when a setup is opened from its plates, with a per-setup
"consents entered" mark (UI brainstorm ruling 2026-10-05 03:25Z): set at create for a
setup created in the app; after a restore, Receive asks once, before the first hand-out,
for the consent lines, and confirming them (even when every line reads "needs no
consent") or answering "lines lost" or "none" sets it, the last two with no stored
consents; it is not a gate beyond that question. Depends: M0b, M0c, M0g, A1. Done when:
model tests from mr-codec vectors and regtest scenarios (deposit, epoch roll, deadline
near, compromise waypoint, a reorder refusal cured by "consent now" with its kit-note
line composed, a window refusal answered at the longest lead and, when that is refused,
offering only the move, a window refusal with no longer lead going straight to the move,
a setup opened from its plates asking for its consents before any hand-out and then
handing out with the parsed consents, on M0g's set whose kit notes state each consent,
the "consents entered" mark set at create for a setup made in the app, set by confirming
lines that all need no consent, and set with no stored consents by answering "lines
lost" (then a reorder refusal offering "consent now" or the move), the question asked
only once, a missing-consent refusal (a lock-up row without `--lockup-slot`) offering
Advanced "consent now" with its kit-note line or the move, a window refusal never
offering "consent now", an `--open-slot` refusal asking §10.2's confirmation and storing
nothing, a refusal of another kind, such as an ended row, offering only the move, and
re-entering the kit-note lines offered as a further way back in each case), and unit
tests for the epoch naming.

**A3a. Signer transport and recorder.** `async-hwi` with Coldcard only (Jade is deferred
past v1; Brian, decision card 2026-10-05 03:41Z, §9 item 3), taken with
`default-features = false, features = ["coldcard"]` (its defaults include `jade`, which
pulls `reqwest`, and `service`, which enables every device; A0d's check; PLAN-R28-M6); a transcript recorder at
the `HWI` trait for Coldcard (async-hwi's Coldcard driver has no transport trait; H0
records Coldcard at that layer), and a replaying mock behind async-hwi's `HWI` trait.
The recorder serialises each `HWI` call and its result to a stated, versioned
transcript format; "byte for byte" means the mock, replaying a transcript, produces a
serialised session identical to the file. Depends: A0. Done when: A3a states whether
Coldcard's desktop simulator (Coldcard's firmware repository, `unix/`) can be driven
through this stack; if it can, a simulator session is recorded and replays byte for
byte; if it cannot, the replay test runs on a fixture transcript written in the same
format, and replaying H0's real Coldcard sessions is H0's Done-when, so A3a does not
wait on H0; the mock passes async-hwi's trait tests.

**A3b. Signer logic.** Export at the Refugium path; registration with
`registration_name` by USB and by microSD / Virtual Disk file (with the delete-file
prompt and the QR-import name); the address view at an index (route from H0); signing by
name, one PSBT per member; the load schedule and device rules; the Coldcard firmware
version read over USB (input to A9's advisory rule). Depends: A3a, M0b, H0 (transcripts
and routes). Done when: tests replaying H0's transcripts for each call and for each
Coldcard model v1 lists (Mk4, Mk5, Q; the Mk5 on EDGE 6.6.1X already passed M15's Q4, UI
brainstorm ruling 2026-10-05 04:00Z), the load schedule over the `3of5-2heirs` set with
each of its rules and refusals. Risk set (keys).

**A4. PSBTs.** Spend from the spending wallet (RBF, fee bump, fresh change), cold
spends and moves (per member and path), fee rules, `sendall` lead (mr1 Q42); a
**pending-broadcast record**: before `sendrawtransaction`, A4 writes a "broadcast
pending" record (the txid, no other wallet data beyond what the profile already holds)
into the encrypted profile file (A5), and clears it once the node accepts or rejects
the transaction; on start, a record still present means a send may or may not have gone
out, so U2 shows the UI owner's next-start text and looks the txid up on the node before
offering to send again (addendum P-21, which the crash text of P-16 depends on; R4-M6).
Depends: M0b, A1, A5. Done when: regtest round trips with software signers derived from
test seeds; the record written before the broadcast and cleared on acceptance and on
rejection; a run stopped between the write and the node's answer leaving the record, and
the next start finding it and looking the txid up, both when the node has the
transaction and when it does not. Risk set (funds).

**A5. Local state and secrets.** A5 splits in two. A5a is the save-file container, its KDF, XChaCha20-Poly1305, the weak-password warning, atomic writes, the lock and the parser fuzz target (design/SPEC_gui_save_load_v0.md). A5b is the secret arena, dump controls (`RLIMIT_CORE` 0 is set at the UI child's start since architect-secmn-stops-rw-1206 E7; A5b adds `PR_SET_DUMPABLE` and the per-OS crash-dump controls), auto-lock (§3a), backup-location checks per OS at each start and the hot seed, due when a secret first enters the file; its text follows: secret buffers in a small
arena locked page by page (`mlock`/`VirtualLock`, `madvise(MADV_DONTDUMP)`,
`prctl(PR_SET_DUMPABLE, 0)`, which makes the kernel skip the dump, and
`setrlimit(RLIMIT_CORE, 0)` as defence in depth: the kernel ignores the core limit for a
pipe `core_pattern`, but systemd-coredump honours it, though other pipe handlers may
not; a lock failure is a stated warning, not a crash), zeroized on drop; crash and core
dumps off while a secret is held (the A5 implementer names the Windows and macOS
crash-dump controls, citing the vendor's documentation, before A5's tests are written);
the hot seed passes only through `hot_public_record`, the online build's one seed call
(M0d); clipboard rules per OS (concealed types; Linux says what it cannot do). Depends: A0, M0d (`hot_public_record`), A5a. Done when: unit tests; a test that the arena is locked and that the app starts under the default 8 MiB
`RLIMIT_MEMLOCK` and under 64 KiB; a test that forces a lock failure and finds the
stated warning; a test that both dump calls were made; a test per OS of the named
crash-dump control; a check that the portal folder and file choosers still open with `PR_SET_DUMPABLE` 0 (run on GNOME and KDE); a test that the hot-seed path calls no other seed function (the file parser's fuzz target and the KDF benchmark are A5a's). Risk set (hot seed).

**A5c. Save-file tiers.** The save file's layout has a section reserved for tier 2, private key material under a second password (SPEC_save_file_tiers_v0_2). Depends: A5a, Brian. Done when: its spec's rows pass.

**A5d. No trace.** Refugium Wallet makes no wallet in Bitcoin Core and keeps what it reads in the save file only (SPEC_no_trace_v0_2). Depends: A5a, gate M0. Done when: its spec's rows pass.

**A6. Payload manifest and digest.** From the minted strings: the ordered manifest, the
cut at card boundaries (never splitting a card, chunked cards included), the 255-record
cap, the digest computed through `pack` → `open` → `public_data_hash` and refused if it
differs from the manifest's. Depends: A0, E1, E2, M0b. Done when: tests against me's
container vectors and a `3of5-2heirs` set, including a 256-record queue refused and a
malformed mr1 string refused through the app's injected validator; A0's vector-replay
crate re-run green on M-1's re-minted corpus and E1's mr1 container vectors.

**A7. Codes crate (`refugium-codes`).** The check-sheet word list (disjoint from
BIP-39), plan id as 4 words, plate result codes, closing-run codes, holder run codes
(kit-sheet digest and seat number in place of plan id and card digest), the image-check
code (and its holder form: holder id and seat number, no session number), the
**provisioning number** (a short number with check characters that A9 issues for a
CHIPID's precheck entry, typed into the Sitting at step 1; for a holder's own
provisioning it reaches the holder printed on their own check sheet, sent once the
creator has typed the holder's precheck entry, the holder's guide having reached them
earlier, before their precheck (UI brainstorm ruling 2026-10-05 09:25Z, item 2,
confirming the spec's R40-M1); UI brainstorm rulings
2026-10-05 08:15Z, item 1, and 08:35Z, holder-flow item 1; PLAN-R28) and **the closing code**, the code provisioning's closing
check shows, computed over the provisioning number and the CHIPID it read and nothing
else (UI brainstorm ruling 2026-10-05 08:05Z, item 2, as narrowed by 08:30Z, item 1;
R38-I2); a holder's closing check, which runs before the holder's plan exists, shows
the same closing code, with neither the holder id nor the seat number in it (UI
brainstorm ruling 2026-10-05 08:30Z, item 2; 08:15Z, item 1; PLAN-R26-I2, spec R39-I2);
when step 3 opened a seed session before the closing check (spec step 6's one-button
flow), that check shows two codes, once in the board's life: the closing code, typed
online, and the session's ordinary image-check code, unchanged, which the fork checks
at plan entry as at any session (F2); the provisioning number is folded into the
closing code only, never into a session code (UI brainstorm ruling 2026-10-05 08:30Z,
item 1, which narrows 08:05Z item 2; PLAN-R26-I3, spec R39-I3); the closing code, the
dump hash and the `KEY_INVALID` value are shown only when the closing check passes, in
place of the ordinary code ("the code is shown", S4), and a closing check that ends in
any C row shows that row and its pick and no closing code, since the closing code's
inputs are fixed from step 1 and say nothing of the outcome (PLAN-R27-M1); a closing
check run with no number typed (the lost sheet, UI brainstorm ruling 2026-10-05 08:35Z,
item 1) shows the **no-number closing code**: the mark is its own input to the code,
never a number such as zero (the code's input encodes the number field as a presence
byte, 0x01 followed by the number, or 0x00 alone for "no number", ahead of the CHIPID),
so a no-number input never equals any numbered input; the Sitting shows the mark beside
the code, and it is typed online with the code, so A9 tells a no-number code by its
mark, never by the code's value (spec step 6, PLAN-R27-M2), CHIPID check
characters (computed over the CHIPID and the revision id together, UI brainstorm rulings
2026-10-05 03:55Z and 04:40Z), the image-check failure rows as a fixed menu with shared
row ids (S4 shows the id, A9 maps the pick the user types back to exposure): exactly the
A7 id column of S4's outcome table, where "—" is no pick (R22-M5). The closing
sitting's parentage outcomes are a second fixed menu with their own ids, PA1 to PA14,
one per outcome UI wizard step 7 maps a parentage failure to (its entries after the
first two; "re-engrave plate X" is a pick from the plan's plates, and "type the hot
child again", step (2)'s no-pass verdict, is PA14): PA1 type
seed P again (after a pass), PA2 run the minting setup's check, PA3 re-check the hot
seat's mk1 plate, PA4 mint again with the inputs mr names, PA5 type seed P again until
it shows <fp>, PA6 export seed P again (after two confirmed retypes), PA7 write the
plan stick again, PA8 mint again without the sharing form, PA9 pick another parent
(first setup), PA10 mint and engrave again every setup naming the spending wallet,
PA11 wipe the hot seed, PA12 rebuild the hot child's record, PA13 the card is wrong,
PA14 type the hot child again;
S6 shows the id, A9 maps it back to UI §4.6.4's text. The OTP-mismatch row
has three sub-ids, each with its own id (UI brainstorm ruling 2026-10-05 04:15Z): (i) a
key fault, the rehearsal key on an unlisted CHIPID (S4 rows P4 and C5), an OTP state
change on the same CHIPID between reads (P4), or an OTP row outside §3b's set that
differs from the release's reference for the id (C5; R24-M10), its reason shown as
"an added or changed boot key slot, a rehearsal key, a written row outside §3b's set,
or an OTP change between the provisioning reads", which describes exactly what P4 and
C5 send to (i) and changes no routing (UI brainstorm rulings 2026-10-05 07:40Z, item 6,
worded by 07:45Z, item 1, and extended by 08:05Z, item 5; R38-M9); (ii) an unknown image in flash or a flash
range the boot ROM refuses (P5, C6); (iii) any other OTP difference (P6, C2, C3, C8);
precheck rows use the same sub-ids (UI brainstorm ruling 2026-10-05 04:30Z); the online
menu takes one sub-id input per matching row (each a pick from the same fixed menu, the
most severe first, as the offline row lists them; UI brainstorm ruling 2026-10-05
07:10Z; R23-M5), and an answer of "not sure" maps to (i). The menu's own ids: "Refused:
revision unknown" (P7), with one displayed text, "This SeedHammer's revision can't be
checked by this Sitting release.", and a cause field on that one id that picks the
guide's text per cause, as the spec gives it: for an id with no record, or a row outside
§3b's set whose value differs from the record for the id (08:05Z, item 4), a later
release may know the revision, a line A7 never shows when a permanent cause also
applies (offline and online alike), and that A9 leaves out online when the registry
holds the CHIPID Retired, since every Retired cause is terminal (UI brainstorm ruling
2026-10-05 08:35Z, item 2), the offline Sitting making no registry lookup
(PLAN-R27-M9); for a white-label anomaly, an unreadable row (an unreadable row not
judged, under the unknown-id cause, on an id with no record does not count as
permanent: the spec's R38-M3 and R39-M3; PLAN-R27-M3), a recorded
id whose preimage differs (the collision guard, R24-N3; UI brainstorm ruling 2026-10-05
07:45Z, item 3), or `ROLLBACK_REQUIRED` set, with the text "This SeedHammer's OTP carries a
rollback flag; it can't be used with Refugium", under P7's usual headline (UI
brainstorm ruling 2026-10-05 08:05Z, item 1, its text reworded by 08:30Z, item 6; spec
R39-M5), the
refusal is permanent, and the user takes
another SeedHammer, bought new and sealed (UI brainstorm rulings 2026-10-05 06:30Z,
which replaces 04:55Z's two texts, and 07:20Z; R35-M10, R23-M4); when several causes
apply, a permanent one wins and every cause found is shown, the permanent one first
(UI brainstorm ruling 2026-10-05 08:30Z, item 5; PLAN-R26-M5); "Retired" (P9);
"Another engraver" (C1); "Image check: revision unknown" (C4); "Benign image" (C7),
naming its case (an official release, a listed earlier fork release, or an interrupted
install); "Payload still loaded" (C9); and "BOOTSEL still not seen" (C11), which names the engraver by
the CHIPID and revision id from the check sheet, with their check characters, since no
CHIPID is read without BOOTSEL (R22-M4, R35-M11), as the spec lists them (UI brainstorm
rulings 2026-10-05 03:55Z, 04:00Z, 04:40Z and 06:55Z). "BOOTSEL not seen" (C10) is an
offline text only, not a menu id: it is never a pick and never recorded online (the
spec's list of rows that record nothing; R25-M10). There is no retired-key id in v1
(UI brainstorm ruling 2026-10-05 04:40Z). When no revision id exists (S4 rows P4 at the
precheck, P6 and C2; P7 for an unreadable walked row or an unreadable row of the id's
row set (V18, V22), while an unreadable row outside the id's row set (V24) keeps its
id, R24-M5; C2 takes every unreadable row of the id's row set at the image check, the
lock rows of pages other than 1 and 2 included, and C8 the rest, which leave the id,
R24-M6; R22-M6, R35-M4), A7 gives the CHIPID-only form: check characters over the CHIPID
alone, an explicit "no revision id" mark and, for a condemned outcome, the sub-id; P7's
refusal carries no sub-id (UI brainstorm ruling 2026-10-05 04:55Z, R30-M2 ruling and its
R32-M5 follow-up; R33-M2). A7 also implements §3b's revision-id function and dump hash
with test vectors, and holds the policy check, the address lines, and **the printed
grouping of public plates**: group size, numbering from 1, which characters count as the
data part, grouping across the chunks of a chunked card (over mr-codec's existing
`chunked` module) and on mk1 plates. Pure functions with JSON vectors, so the fork (F2,
F4, F6), the Sitting and the online spot-check (A9) compute the same codes and groups.
Depends: A0, M-1. Done when: vectors published, §3b's revision-id vectors (V1 to V13 and
V18 to V27) and dump-hash vectors (D1 to D5) reproduced, with a test per case (copies
and fixed bits masked, and slot 1's key rows and pages 1 and 2's locks left out (V2;
`ROLLBACK_REQUIRED` masked, V27);
slot 0's key rows and the other pages' locks hashed (V21); an ECC row as 24 raw bits, a
BRP-flipped ECC row giving a different id (V7 against V3); no white label; the majority
valid-bit rule (V10); a Unicode string definition (V4); a structure past 0xfff (V5); a
structure below 0x038 (V8); each white-label anomaly flagged for S4's row P7 (V9, V11,
V12 and V13 with an id, V18 with none); and a row that is not walked and that the host
cannot read giving no id, flagged for row P6 under the retail lock (V19, V20; a fixed
row, V25) and for row P7 under a lock that differs (V22, in the CHIPID-only form; a
fixed row, V24, with V1's id, R24-M5); an unreadable lock row flagged for P6 (V23), a
walked one included (V26, R24-N4); the dump hash over the full dump, a row outside §3b's
set changing it (D3), and none for a board with an unreadable row (D5, R24-N2); UI
brainstorm rulings 2026-10-05 04:55Z and 06:30Z; R16-I1, M2, M3), a test that the
CHIPID-only form's check characters cover the CHIPID alone and carry the "no revision
id" mark, with the sub-id for each condemned no-id case and no sub-id for P7's refusal
(R30-M2, R18-M2, R33-M2), a test that the menu ids equal the A7 id column of S4's table, a test that
the parentage menu's PA1 to PA14 cover exactly UI wizard step 7's parentage
outcomes,
a test that "not sure" maps to sub-id (i), a test that P7's cause field gives each
cause's guide text (the `ROLLBACK_REQUIRED` cause's included), a test that sub-id (i)'s
reason carries 08:05Z item 5's clause, provisioning-number and closing-code vectors (a changed provisioning number or CHIPID
each changes the closing code; the closing code has no session, plan id, holder id or
seat number among its inputs; a holder's closing code equals the creator's closing code
for the same number and CHIPID, 08:30Z, item 2; at a one-button closing check the
session code shown beside the closing code equals the ordinary image-check code for the
same plan id, session number and CHIPID, and does not change with the provisioning
number, 08:30Z, item 1; no-number vectors: the encoded input of a no-number code
differs from that of every numbered code, number zero included, the no-number code of
a CHIPID differs from its numbered codes for the vector set's numbers, and the mark is
shown beside it, PLAN-R27-M2), a test that a P7 cause field with a permanent and a
liftable cause shows no "later release may know the revision" line (PLAN-R27-M9), a
test that an unreadable row not judged on an unrecorded id gives the liftable unknown-id
cause and not a permanent one (PLAN-R27-M3), a test that P7's cause field, when several causes apply, shows
the permanent one first and every cause found (08:30Z, item 5), holder variants and
grouping included; property tests (no collisions
in small spaces, words disjoint from BIP-39, every character of a plate in exactly one
numbered group).

**A8. BOOTSEL watcher.** `nusb` hotplug watch for `2e8a:000f` (the RP2350 BOOTSEL id,
which the fork's TinyGo runtime also uses) and the RP2040 BOOTSEL id `2e8a:0003`,
raising the UI spec §4.4 warning, which says detection comes after the fact. Because
the running fork enumerates with the same id, A8 tells BOOTSEL by its interfaces (the
vendor-class PICOBOOT interface picotool claims), not by VID:PID alone; a running fork
(a CDC serial device) is not BOOTSEL. Depends:
A0. Done when: tests on Linux; manual check on Windows and macOS.

**A9a. Advanced and Manual surface.** A flag-disposition table for every `create`
override flag (offer in Advanced, hide, or refuse, with the reason; those needing a
policy ruling go to Brian, §9 item 12; `--lockup-slot` is offered, since mr1 `create`
refuses a lock-up row without it, and M0b's result carries it, UI brainstorm ruling
2026-10-05 03:25Z), a row per consent flag of `mr member` and `mr address` (M0c), and
Manual mode's template entry and library admission. Depends: M-1. Done when: the table
covers every flag in `mr create --help`, and every consent flag in `mr member --help`
and `mr address --help`, at the M-1 head (a test in refugium-wallet parses the help
output of the pinned `mr` binary and fails on a flag without a row). M0b's Done-when
checks that its API carries exactly the offered flags.

**A9. Wizard and safety model.** GUI-free and independent of G. Owns, as pure state and
predicates:
- every §8.1 gate, and the §8.2 draft/live state machine, edits through
  `plates_to_destroy`, retire, resume and the abandon list;
- the per-plate "engraving completed" mark, which the user sets at the online app's step 6 as each plate is engraved (UI §8 step 6: "Each plate is marked 'engraving completed'"), kept in A2's store so it survives a restart, read by U3's next-start guidance; no other phase records it, and A9 owns it as the owner of the §8 wizard state (09:45Z item 2; RC2-M3, RC2-M4), with a persistence test: a mark set, the app restarted, the mark still set, a plate never marked reading as not completed;
- session numbering per Start/Resume, and the lost or refused code texts; a session
  number is issued only for an engraver whose CHIPID A9 holds in progress or
  provisioned: Start or Resume with an engraver recorded condemned, Retired (whatever
  the cause) or unprovisioned, or with no entry, is refused and points to "ms1 plates
  wait for a newly provisioned SeedHammer", so no later session ever marks such a
  CHIPID as having taken seeds (PLAN-R27-M6; 07:10Z, item 2);
- the engraver registry: CHIPID and revision id (§3b) for every engraver, typed by the
  user from the offline computer's provisioning screen and verified by their check
  characters (A7), with the `KEY_INVALID` value provisioning set (clear or 0xC) and the
  dump hash of provisioning's full OTP dump, both typed from the check sheet; the
  registry keeps the dump hash and never the dump itself, since only typed codes cross
  from offline to online (§3b; UI brainstorm rulings 2026-10-05 07:10Z, item 1, 07:15Z,
  and 07:25Z, item 2, which corrects 07:20Z item 1's "full dump online"); A7's
  CHIPID-only form (no revision id) is accepted only to record a condemned outcome or S4
  row P7's refusal (no sub-id, recorded unprovisioned, or, on a CHIPID in progress,
  beside the entry by its cause, below; PLAN-R26-N6), and is refused for provisioning
  (UI brainstorm ruling 2026-10-05 04:55Z, R30-M2 ruling and its R32-M5 follow-up;
  R33-M2); state: provisioning in progress, provisioned, Retired with its cause (S4 row
  P9, cause "provisioning": does nothing in Refugium, no seeds and no plates, UI
  brainstorm ruling 2026-10-05 07:40Z, item 7, which drops "may still engrave public
  plates"; S4 row P7, cause "P7", for a permanent P7 cause on a CHIPID in progress,
  with P7's text plus P9's sentence, 08:10Z, items 2 and 7; PLAN-R26-M4; Retired is terminal for every cause (UI brainstorm ruling 2026-10-05 08:35Z, item 2;
  P9 also by 08:30Z, item 4): no exit, though a condemned outcome escalates it to
  condemned (UI brainstorm ruling 2026-10-05 08:55Z, item 1; PLAN-R27-M5); S4 row C11, cause "BOOTSEL": no seeds and no plates, final, disposed of by
  destroying its whole control board, the RP2350 and the flash chip together, as a
  condemned board is; UI brainstorm rulings 2026-10-05 07:00Z, item 4, and 07:10Z, item
  3; R35-M6), condemned, or unprovisioned (S4 row P7, with the revision id noted, or by
  the CHIPID-only form; a board P8 never saw has no entry); whether it has taken seeds
  in a Refugium session; custody ticks, misengraving count, and "ms1 plates wait for a
  newly provisioned SeedHammer";
- the registry never downgrades (UI brainstorm ruling 2026-10-05 06:30Z): condemned is
  terminal, and a CHIPID recorded as provisioning in progress, provisioned or Retired, or
  as having taken seeds, is never overwritten by an unprovisioned or refused record, the
  CHIPID-only form included (the spec's list; R25-M3, R38-M2): A9 rejects such a record
  and points the user to the image check, or, for a Retired CHIPID, shows the Retired
  text for its cause instead, and for a condemned CHIPID the Condemned text, since no
  image check lifts either (the spec's R40-M5, R41-M7), except as the next item says for a CHIPID in
  progress; on a CHIPID recorded condemned, A9 rejects any record but a further condemned
  outcome (R22-M9); on a CHIPID recorded Retired, whatever its cause, a condemned
  outcome (row C3 from closing values typed for it, or any condemned pick) records it
  condemned, and nothing ever takes it back to Retired: "terminal" means no exit, not
  no escalation (UI brainstorm ruling 2026-10-05 08:55Z, item 1; PLAN-R27-M5); its
  exposure by sub-id follows the window rules below (with no passing check and never
  provisioned, from its first session number's issue), the exposure question already
  answered at its retirement standing and not asked again, sub-ids (i) and (ii)
  exposing by themselves (the spec now says the same, its R41-M3), and it keeps the condemned custody and disposal; a
  P1 entry typed for a CHIPID held as provisioned or condemned is refused and issues no
  number (no downgrade: for a provisioned CHIPID the board is not the one held under
  that CHIPID, or the CHIPID was mistyped, and the user is pointed to the guide; for a
  condemned CHIPID, which may be the very board held, A9 shows the Condemned text
  instead, condemned being terminal; the spec's R41-M7), and one typed for a CHIPID recorded
  unprovisioned, or with no entry, is recorded in progress like any new entry
  (*default*, as the spec's R40-M4); a P1 entry typed for a CHIPID recorded Retired, whatever its
  cause, is refused with "This SeedHammer was retired" and issues no provisioning number
  (UI brainstorm rulings 2026-10-05 08:30Z, item 4, and 08:35Z, item 2; PLAN-R26-M10);
- a P7 refusal typed for a CHIPID in progress (a resumed run whose precheck now refuses)
  is recorded beside the entry by its cause, never as a downgrade, so the C12 → precheck
  → P7 loop ends there (R25-M3, R38-M2): for a cause that may lift (an id with no record
  in the running release, or a row outside §3b's set that differs from the record), the
  entry stays in progress and the text says to resume with the Sitting release the run
  started with, or a later one that records the revision; for a permanent cause (a
  white-label anomaly, an unreadable row, the collision guard, `ROLLBACK_REQUIRED` set;
  an unreadable row not judged, under the unknown-id cause, on an id with no record
  does not count as permanent, the spec's R38-M3 and R39-M3, PLAN-R27-M3),
  which wins when causes of both kinds apply, every cause found being shown (UI
  brainstorm ruling 2026-10-05 08:30Z, item 5; PLAN-R26-M5), the run can never finish, so the CHIPID is recorded Retired by P7 (the spec's
  "retired by P7" text, P7's text plus P9's sentence) (UI brainstorm ruling 2026-10-05
  08:10Z); with no exposure question only when no session number has been issued for
  that CHIPID, since the fork takes no seed before a passing closing check shows the session's code (F2; 08:30Z, item 1) and no
  closing check passed; if one has been issued, the CHIPID was marked as having taken
  seeds at its issue (07:10Z, item 2), and A9 asks the exposure question as for any
  Retired board that has taken seeds, counted from the first session number's issue
  (UI brainstorm ruling 2026-10-05 08:55Z, item 2; UI brainstorm
  ruling 2026-10-05 08:15Z, item 3; 08:05Z, item 3; PLAN-R26-N7),
  with the next item's custody and disposal (UI brainstorm ruling 2026-10-05 08:10Z,
  item 7);
- the custody exit (a passing image check from a later, independently obtained Sitting
  release, after which a board that has taken seeds may be given away, sold or lent) is
  custody text, not an online action, since nothing typed online tells A9 which Sitting
  release ran a check: A9 shows it, in the kit notes and the engraver's registry view,
  only for a CHIPID provisioned that has taken seeds, and never in the Condemned or
  Retired texts, whatever the cause (§3b; UI brainstorm ruling 2026-10-05 08:35Z;
  PLAN-R27-M7);
- a board Retired by P9 or by P7 while the registry shows it has taken seeds (a session
  issued before the closing check) gets the condemned custody and disposal: never used
  again for any plate, kept at least as carefully as an ms1 plate and never where one is
  kept, its whole control board (the RP2350 and the flash chip) destroyed at disposal,
  since no later release can pass an image check on it (the spec's R38-M12; UI
  brainstorm ruling 2026-10-05 08:10Z); a P9 on such a board asks the exposure question
  too, as P7 does, its window starting at the first session number's issue (UI
  brainstorm ruling 2026-10-05 08:55Z, item 2; UI brainstorm
  ruling 2026-10-05 08:30Z, item 3; PLAN-R26-M3);
- **provisioning entry and closing check** (UI brainstorm rulings 2026-10-05 07:40Z,
  items 4 and 5, and 08:05Z, items 2 and 3; R24-M4, R25-I1, R38-I2, R38-I3): the
  precheck's CHIPID and revision id are typed online before provisioning writes
  anything; a CHIPID whose entry is typed from a precheck that passes (S4 row P1) is
  recorded as provisioning in progress, never provisioned, and A9 returns a short
  **provisioning number** (A7) for it, which the user types into the Sitting at step 1;
  the online app shows the number again for a CHIPID in progress, and the same CHIPID
  and id typed again (a resumed run) return the same number, while a re-typed revision
  id that differs from the entry's is S4 row C3, condemned (iii) (UI brainstorm ruling
  2026-10-05 08:10Z, item 8); the CHIPID becomes provisioned only when the closing check's
  dump hash and `KEY_INVALID` value are typed with its code (A7), which A9 accepts once,
  only while the entry shows provisioning in progress, and only when the code carries the number A9 issued for that entry; A9 tests the
  state first: a closing-check result for a CHIPID in any state but in progress is S4
  row C3, condemned (iii), whatever its code, a code marked "no number" included (a
  CHIPID not in progress: provisioned, Retired, condemned or with no entry, the
  provisioned board whose sheet was lost the usual case; a wording fix by UI brainstorm
  ruling 2026-10-05 08:55Z, item 3; PLAN-R27-M10;
  07:40Z, item 4; 07:45Z, item 4; UI brainstorm ruling 2026-10-05 08:35Z, item 1;
  PLAN-R26-M9, spec R39-N4); only for a CHIPID in progress is the number checked:
  closing values whose code carries another number, or none, are refused, record nothing
  and are typed again, never C3 (the spec's rule; UI brainstorm rulings 2026-10-05
  08:10Z and 08:15Z, item 2); refused again, the online app shows the provisioning
  number it issued for that CHIPID and tells the user to run the closing check again
  with that number typed into the Sitting, since a code computed over a wrong number
  never matches however often it is typed (spec R39-M7); only a passing closing check makes the CHIPID
  provisioned: a closing check that ends in C4 records nothing, the entry stays in
  progress and the number is not consumed (R25-M4); this binding guards against
  mistakes (a late entry, a sheet from another board, a mistyped value), not against a
  user who lies, who can type a precheck entry for any board (08:05Z, item 2); while a
  CHIPID shows provisioning in progress, A9 may issue a session number for it (spec step
  6's one-button flow, when step 3 is opened before the closing check), and marks it as
  having taken seeds at issue (07:10Z, item 2), but accepts that session's code only together with the closing values and
  the matching closing code, the two codes that closing check shows (UI brainstorm
  ruling 2026-10-05 08:30Z, item 1, which narrows 08:05Z item 2: the session code is
  the ordinary one and carries no provisioning number; PLAN-R26-I3): "only together"
  holds while the CHIPID is in progress, when the closing values, the closing code and,
  for a closing check that opened a session, that session's code are one entry,
  accepted or refused together (refused, all are typed again), the checks running in this order (09:45Z item 2; RC28-M7, RC2-M1): (1) a closing code that does not match the provisioning number is refused and typed again, never row C3; (2) only once it matches, a revision id differing from the registered one is row C3, whether or not the session's code is there; (3) an entry with that session's code missing or mistyped is then refused and typed again before any verdict; once the CHIPID is
  provisioned, that session's code is accepted from an ordinary image check of session
  N like any session's (UI brainstorm ruling 2026-10-05 09:20Z, item 3, confirming the
  spec's reading R41-M8); Create step 4
  (mint) opens only once they are accepted (PLAN-R26-N5); a failed closing check
  condemns as usual, its exposure counted from the first session number's issue
  (08:05Z, item 3; 08:55Z, item 2); A9
  refuses any passing or C4 result but the closing check's for a CHIPID in progress, and
  S4 row C12 ("Finish provisioning") records nothing, the entry staying in progress
  (07:40Z, item 5; UI R37-M9); for provisioning, only typed codes cross between the two
  machines, in both directions: the provisioning number offline, the CHIPID, id, closing
  values and code online (08:05Z, item 2);
- a holder's CHIPID takes the same states as a creator's, holder-owned: provisioning in
  progress from the creator's typing of the holder's precheck entry, provisioned only
  when the holder's closing report is accepted under the rules above (holder gates,
  below; UI brainstorm ruling 2026-10-05 08:15Z, items 1 and 2; PLAN-R26-I2), a P5 or
  P9 during provisioning changing the in-progress state as for any CHIPID (PLAN-R26-N6); A9 refuses a passing or C4 image-check result for a
  CHIPID it holds neither as provisioned nor, for the closing check alone, as in
  progress (a CHIPID with no entry, or a board first met with a complete sequence, S4
  row P2, outside provisioning), and points the user to the guide: buy new and sealed
  (R35-M7; the spec's wording, R25-M4); a holder's closing report is a closing check
  under the same rules, never an exemption (08:15Z, item 2); a condemned outcome for any
  CHIPID is recorded condemned (UI brainstorm ruling 2026-10-05 07:10Z;
  R23-M6; the P9 clause is dropped, since a P9 board takes no image check, R24-N6, 07:40Z
  item 7);
- the image-check result: the user types the code and the revision id the check showed,
  with its check characters; the CHIPID is marked as having taken seeds as soon as A9
  issues a session number for it (Start or Resume), before any code or comparison (UI
  brainstorm ruling 2026-10-05 07:10Z, item 2, which replaces 06:55Z item B's trigger,
  the typed code); A9 then compares the typed id with the registered one, and a
  difference is condemned, sub-id (iii), with (iii)'s exposure (S4 row C3); "Image
  check: revision unknown" (C4) is accepted only when the typed id equals the registered
  one, and then leaves the state and seed history unchanged with the id noted; a holder
  types the revision id beside their code, and an image check with no code has its id
  typed alone, compared the same way; with the id the user types the `KEY_INVALID` value
  and the dump hash the check took from the check sheet (at the closing check, the values
  it showed; the spec's wording, R25-M8, R38-M7), which A9 compares with the recorded ones (for a holder-owned entry, the
  values the holder's report carries, 07:40Z, item 3), a difference running the (iii)
  flow as row C3 (UI brainstorm rulings 2026-10-05 04:40Z, 06:30Z, 06:55Z, items B and
  E, and 07:15Z; UI R37-M4, which moves the online `KEY_INVALID` difference from C8 to
  C3);
- exposure by sub-id, for every condemned outcome on a CHIPID that has taken seeds: (i)
  every seed since provisioning is exposed by itself, plus the image-suspect follow-up;
  (ii) every seed typed since the last passing image check of that CHIPID is exposed by
  itself, no question (none if the registry shows none), plus the image-suspect
  follow-up; (iii) the exposure question; provisioning, as a window's start, is the
  CHIPID's P1 entry, so every session number issued for it, the one-button session's
  included, falls inside the window, and the question's "provisioning, <date>" names
  that entry's date (PLAN-R27-M8; 08:15Z, item 3); sub-id (i) counts from provisioning, and every
  other window starts at the last check whose code and typed id A9 both accepted (a
  "passing check"), or at provisioning if there is none; for a CHIPID with no passing check that is not yet
  provisioned (a session issued while provisioning is in progress, the one-button flow),
  every window but (i)'s starts at the issue of its first session number ((i)'s start,
  the P1 entry, precedes that issue and exposes the same seeds, since none is taken
  before it; the spec's R41-N2), and the question names that session (UI brainstorm
  rulings 2026-10-05 08:15Z, item 3, and 08:05Z, item 3; PLAN-R26-M2); a check with no code never resets a window (UI brainstorm rulings 2026-10-05 06:55Z, item B, and 07:00Z, item 2);
  the exposure question names the session its window starts from, by session number and
    date, or "provisioning, <date>" (the spec's fill-in; 07:10Z; R23-M8), or, with no
  passing check and a session issued, "session N, issued <date>" for the first session
  number issued (08:15Z, item 3; 08:55Z, item 2), and asks "During or since <that
  start>, did the SeedHammer …" (so the named session is inside the window; the spec's
  R41-M9; window unchanged; RC28-N2), the question being whether the SeedHammer left the user's sight or was connected to anything other than its own
  USB-PD supply and the offline Sitting computer (for example this online computer, or
  any other computer), never "this computer", since it is asked on the online app (UI
  R37-I2); for a holder-owned CHIPID the creator answers it, and its text tells them to
  ask the holder first (UI brainstorm ruling 2026-10-05 07:40Z, item 2), its window
  starts at the issue of the holder's plan, filled in as "<holder>'s plan, issued
  <date>", and it names "their own offline Sitting computer" in place of "the offline
  Sitting computer (for example this online computer, or any other computer)" (the
  spec's R38-M5, R38-N7); when several
  sub-ids apply,
  the widest window wins and every sub-id is recorded, one input per matching row (S4's
  severity rule; 07:10Z; R23-M5); a user who cannot say which is treated as (i), with a
  test; for a CHIPID with no seeds the board is recorded condemned without asking; the
  image-suspect follow-up, get the Sitting image again by another route and report the
  release, appears online whatever the registry says; "BOOTSEL still not seen" on a
  board that has taken seeds (S4 row C11, at an image check or a step-6 payload write or
  wipe) records it Retired and asks the exposure question, counted from its last passing
  check, or, with none, from its first session number's issue (08:15Z, item 3;
  PLAN-R26-M2); "BOOTSEL not seen" (C10) is never recorded (UI brainstorm rulings 2026-10-05
  03:55Z, 04:00Z, 04:15Z, 04:30Z, 04:40Z, 06:30Z and 06:55Z);
- the exposure ledger, fed by image-check and spot-check outcomes and by the hot-seed
  field's fingerprint pre-check (a cold or holder seed's words typed, UI §4.6.4): seeds exposed →
  remake if unfunded, move if funded; a rogue key decides exposure by itself;
- the step-7 spot-check: random groups named as on the steel (A7's grouping), re-read,
  further groups, the whole typed plate, the differing-character count (M0g), one
  confirmed difference = one misengraving, more or a second = condemned plus every
  seed remade;
- the Coldcard entropy advisory: the firmware floor table, the version read by A3b
  (tested here from fixtures, so A9 does not wait on A3b), the three-answer question
  with "yes" and "I don't know" refused;
- Guided's refusal of one seed across two holders' roles; letters typed against
  exports; a reused seed matched by fingerprint; letter conflicts; "letters free N of
  16"; voiding remade seeds' keys on resume;
- holder gates, in the order of UI brainstorm ruling 2026-10-05 08:15Z, item 1, which
  replaces 08:10Z item 1's "with the holder's plan" (PLAN-R26-I1): (1) the holder runs
  the precheck on their own Sitting and reports its CHIPID and revision id, with check
  characters over both (UI brainstorm rulings 2026-10-05 03:55Z and 04:40Z); the
  creator types them into the online app, which records the CHIPID as provisioning in
  progress, holder-owned, under the P1 entry's rules above (the no-downgrade list, the
  in-progress P7 rule, the re-typed entry, a Retired CHIPID refused), and returns the
  provisioning number; (2) the number goes back to the holder printed on the holder's
  own check sheet (A11; UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item 1),
  which the creator sends once the precheck entry is typed, so it reaches the holder
  after their read-only precheck and before the first provisioning write (the spec's
  wording since its R40-M1, replacing "before provisioning step 1"); the holder's guide
  reaches them earlier, before their precheck, since its first instruction is to run
  it, and carries no number (UI brainstorm ruling 2026-10-05 09:25Z, item 2; PLAN-R28): the holder's
  Sitting asks for it after the
  read-only precheck and before the first provisioning write, as a creator's does (UI
  brainstorm ruling 2026-10-05 08:35Z, holder-flow item 2),
  and a holder who stopped there re-runs the read-only precheck and types it; it is
  never on the plan stick (A10); (3) the holder provisions, then reports the revision id
  their closing check showed, with its check characters (the closing check shows it
  first and the holder compares it with the id written by hand on their sheet; the
  spec's R41-M2), the closing values their closing check showed, the `KEY_INVALID` value
  and the dump hash (07:40Z, item 3; R24-M3), and its closing code, A7's closing code over the number and the
  CHIPID (UI brainstorm ruling 2026-10-05 08:30Z, item 2); the creator types them, and
  A9 accepts them once, only while the entry is in progress and only with a code
  carrying the number it issued, a mismatch refused and typed again, never C3, with the
  recovery above (08:15Z, item 2); A9 compares the reported revision id with the
  registered one, as at the creator's closing check, and one that differs is row C3
  (the spec's R41-M2); a report missing the revision id, the `KEY_INVALID` value or the
  dump hash is refused and typed again, recording nothing (09:45Z item 2; RC28-M6); the
  holder entry records the values as a creator's
  entry records them; (4) only then is the holder's plan issued, and the holder's CHIPID
  is marked as having taken seeds at its issue (07:40Z, item 2, which 08:15Z, item 1,
  keeps); the holder's
  image-check code with the revision id typed
  beside it and compared as above (06:55Z item E), the outstanding-holder item, the
  holder closing sitting gating step 9;
- gates outside §8.1: plate result codes accepted only after the "SeedHammer powered
  off" tick (UI §4.6.2); compromise step (0), where Receive and "Move the excess" refuse
  on every compromised setup (UI §7); D-2's "seed left in Seed Vault";
- the image-check failure pick (A7's fixed menu) mapped to the registry and the
  exposure ledger;
- a new setup from the existing bundle (UI §12): per seed, export from its signer, load
  a plate-only seed from its plate, ask an heir's sitting for a key record, or make a
  new heir seed; the shared-child rules; step 5 showing only the new plates;
- the "What you will need" estimates (typing, engraving hours, cycles) from the
  library's plan;
- the hot-child rules: the first setup mints the child from its record and every later
  setup names it by the sharing form (UI §4.6.1), with `--hot-on` naming every given
  card whose hot seat holds the child (others only given), mr's own-card questions
  shown and answered by the user, another card offered after a "no", and a setup
  whose card cannot take the child's or seed P's letter found at step 2 or 4 and
  minted without it with its kit note (Brian, decision card 2026-10-05 14:20, "Mint
  without"; seed P's letter by the same rule, *default*; UI §14 item 7); the fingerprint
  pre-check refusing a cold seed's words in the hot-seed field before anything is
  stored, with the exposure text and the next index, the P-letter question with its
  "not sure" compare, the step-4 rerun only on the setup whose field took the words,
  K = P re-picking the parent, and a later setup never wiping the hot seed (UI §4.6.4);
  `--hot-parent-fp` from P's own export (a first-setup mint passing it from P's
  step-3 export, a later setup with P seated or unseated passing the stored child's
  parent export, a later setup re-seating P with another passphrase found at step 4,
  offered a re-export, and, kept, minted without as a clash of P's letter, a restored profile passing the export
  at "Restore the spending wallet", a later setup on a restored profile without
  that restore refused until it is done, and a device-loss profile's new child
  storing its own parent export; a passphrase answer contradicting the export
  refused; step (1)'s fingerprint refusal after two confirmed retypes mapped online per
  branch: with a pass given the field, the retype; a pass without the field not
  counted; on the minting setup without one, a re-export showing <fp> as the retype
  and one showing another fingerprint replacing P's exports and re-minting with the
  child kept; a later setup's re-seat compare offering "the earlier export was
  wrong" only before a field-given pass; on a later setup without one, the minting setup's check); a later setup's closing sitting
  planned with seed P and its passphrase, counted in the seed list and estimates; a
  parentage refusal shown with mr's remedy per kind (UI §4.6.4); a second child
  refused, the hot seat rules; for a new child the index from M0d's `hot_floor`, any
  other stated index refused before `hot_public_record` is called; on a later setup
  the index from the named cards' child entry, `hot_public_record` called again
  there; every child typed and not used passed as a tried `--hot-record` value; the
  parent-passphrase answer; the hot seed read only through `hot_public_record`;
- the step-4 consents (`--reorder-slot`, `--lockup-slot`, `--lockup-no-window`) and
  `--check-all-epochs`, recorded into the setup (A2); a `create` refusal for a lock-up
  row or its window shown with mr's text and the opening dates and safe gap mr prints
  per row, offering that consent in Advanced (UI step 4; UI brainstorm ruling 2026-10-05
  03:25Z). Depends: M0c, M0d (`hot_floor`), M0e (the record route, the sharing form and
  the parentage form its tests use; under §9 item 6's fallback, A9's record-route and
  sharing-form tests are replaced by the sitting mint from seed P, and later setups
  are tested minted with no child), M0g, A7, A2. Done when: the per-plate "engraving completed" mark persists across a restart (RC2-M3); one test per §8.1
    bullet and per gate outside it, per step-7 verdict branch, per image-check failure
  row's outcome (each S4 table row's online effect), and per advisory answer; a test
  that "Image check: revision unknown" leaves the registry state unchanged and "Refused:
  revision unknown" records unprovisioned (UI brainstorm ruling 2026-10-05 04:40Z); a
  test that the CHIPID-only form records a condemned outcome, for each no-id case,
  records P7's refusal as unprovisioned with no sub-id, and is refused for provisioning
  (R30-M2, R18-M2, R32-M5, R33-M2); tests that a refused or unprovisioned record, the
  CHIPID-only form included, is rejected for a CHIPID recorded condemned, in progress,
  provisioned, Retired or with seeds (R25-M3); that a P7 refusal typed for a CHIPID in
  progress is recorded beside it by cause, keeping it in progress for a cause that may
  lift and recording it Retired by P7 for a permanent one, with no exposure question
  when no session number was issued for it, and, when one was, with the exposure
  question counted from the first session number's issue and the condemned custody and
  disposal text (08:10Z, item 7; 08:55Z, item 2), and, on an unrecorded id with row
  0x0c0 unreadable under a page-3 lock that differs from its retail value, kept in
  progress with the unknown-id cause shown and not Retired (PLAN-R27-M3);
  that a board Retired by P9 or P7 with seeds gets the condemned custody and disposal
  text (R38-M12); that a holder's exposure question starts at "<holder>'s plan, issued
  <date>" and names "their own offline Sitting computer" (R38-M5, R38-N7); so a resumed run refused by P7 ends there and never loops through C12 (R25-M3,
  R38-M2); that a typed revision id differing from the registered one runs
  the (iii) flow, also when picked as "Image check: revision unknown"; and that "BOOTSEL
  not seen" on a board with seeds records it Retired and asks the exposure question (UI
  brainstorm ruling 2026-10-05 06:30Z); that a C3 condemnation on a board's first
  session counts that session's seeds and asks the exposure question from provisioning,
  and a later one from the last check whose code and id were both accepted (06:55Z item
  B); that an interrupted first session with no code typed, followed by a condemned
  check at its resume, asks the exposure question for it, the CHIPID marked when its
  session number was issued (07:10Z item 2); that a codeless check inside a window
  leaves the window's start, and the session the question names, unchanged (07:00Z item
  2; R23-M8); that two matching sub-ids are both recorded, one input each (R23-M5); that
  a typed `KEY_INVALID` differing from the recorded one, for a default and an Advanced
board, runs the (iii) flow as C3 (07:15Z; UI R37-M4); that a holder's code with a
  differing id, and a codeless check with a differing id, run the (iii) flow (06:55Z
  item E); that any record but a further condemned outcome is rejected on a condemned
  CHIPID (R22-M9); that no C10 pick exists in the menu (R25-M10) and a C11 pick on a board with seeds
  records it Retired, final, at an image check, a payload write and a wipe (R22-M4,
  R23-M3); that a passing or C4 result for a CHIPID not held as provisioned is refused
  (R35-M7); that a holder's precheck entry typed by the creator records the CHIPID in
progress, holder-owned, and returns a number; that the holder's closing report with a
closing code carrying that number is accepted once and makes it provisioned, while one
carrying another number, or none, is refused and typed again, never C3, and that the
holder's plan can be issued only after that report is accepted (08:15Z, items 1 and 2;
08:30Z, item 2; PLAN-R26-I2); and that a condemned outcome for a CHIPID with no entry is recorded condemned
(R23-M6); that a P1 entry is recorded as provisioning in progress, returns a
provisioning number (the same one when typed again for the same entry; a re-typed
entry whose revision id differs records C3 (iii) with the text "the revision id now
differs from the one this board's provisioning started with", 08:10Z, item 8, the
spec's R39-N3, PLAN-R27-N4), and becomes
provisioned only when the closing check's dump hash and `KEY_INVALID` value are typed
with a code carrying that number, accepted once; that closing values with a code
carrying another number, or a code with none, are refused and record nothing, never C3
(08:10Z); that a
closing check ending in C4 records nothing, leaves the entry in progress and leaves the
number unconsumed (R25-M4); that closing values typed for a provisioned CHIPID, or for
one with no entry, record C3 (iii); that a passing result other than the closing
check's on a CHIPID in progress is refused, and that a C12 pick records nothing (07:40Z,
items 4 and 5; 08:05Z, item 2; R24-M4, R38-I2); the one-button flow: a session number
issued for a CHIPID in progress marks it as having taken seeds at issue, its code alone is refused while the CHIPID is in progress, the closing values and a matching closing code typed with that session's code missing or mistyped are refused as one entry and leave the CHIPID in progress (09:20Z item 3), the same entry with a revision id differing from the registered one records C3 whether or not the session's code is there, and one with a mismatched closing code alongside a differing revision id is refused and typed again, recording no C3 (RC28-M7, RC2-M1), once provisioned session N's code from an ordinary image check is accepted (09:20Z item 3), its code with the closing values and the matching
closing code (two codes, the session code the ordinary one; 08:30Z, item 1) is
accepted once and makes the CHIPID provisioned, Create step 4 opening only then, and a
condemned closing check on it counts exposure from the first session number's issue
(08:55Z, item 2; 08:05Z, item 3;
R25-I1, R38-I3); that a typed dump hash differing from
the registered one runs the (iii) flow as C3 (UI R37-M4); that a holder's closing report
carries the revision id with its check characters, one equal to the registered id
accepted and one that differs recorded as row C3 (the spec's R41-M2); that a holder's report missing
the revision id, the `KEY_INVALID` value or the dump hash is refused and typed again,
recording nothing (09:45Z item 2; RC28-M6), and that a holder's typed `KEY_INVALID` differing from their
report's runs the (iii) flow (07:40Z, item 3; R24-M3); that a holder's CHIPID is marked
as having taken seeds when their plan is issued, and a condemned outcome on it asks the
creator the exposure question with the "ask the holder first" text (07:40Z, item 2);
that the exposure question's text reads "During or since <…>" with the fill-in of its
window's start (the spec's R41-M9), and names the offline Sitting computer and not "this
computer" (R37-I2); that a P8 on a CHIPID with seeds, entered as the C11 pick named by
the check sheet's CHIPID and revision id, records it Retired (R24-M1); that a P9 entry
engraves nothing, no seeds and no plates (07:40Z, item 7); that a holder's provisioning number is issued by the creator's online app from the
holder's precheck entry, is delivered on the holder's check sheet, sent after the
precheck entry is typed (the guide having been sent before the holder's precheck),
before the holder's provisioning writes and before the holder's plan exists, and is the
same when the entry is typed again (08:15Z, item 1; 08:10Z, item 1); that a P1 entry
for a CHIPID Retired by P9, P7 or C11 is refused with "This SeedHammer was retired" and
issues no number (08:30Z, item 4; 08:35Z, item 2); that the custody exit's text
appears in the kit notes and the engraver's registry view of a provisioned CHIPID with
seeds, not of a provisioned one without seeds, and never in the Condemned or Retired
texts of any cause (08:35Z; PLAN-R27-M7); that a P9 on a CHIPID in progress asks the
exposure question from the first session number's issue (08:55Z, item 2), with the condemned custody and disposal, when a
session number was issued, and asks nothing when none was (08:30Z, item 3); that a P7
typed for a CHIPID in progress with both a liftable and a permanent cause (V9's shape
on an unrecorded id) records it Retired by P7, both causes shown (08:30Z, item 5); that
C11 and C3 at a one-button closing check count exposure from the first session
number's issue, a Resume's later number not moving it (08:55Z, item 2;
08:15Z, item 3; PLAN-R26-M2); that a closing-check result whose code is marked "no
number" records C3 (iii) for a CHIPID with no entry and for a provisioned one, with
C3's lost-sheet text (the lost sheet, a rule by UI brainstorm ruling 2026-10-05 08:35Z,
item 1; PLAN-R27-M10), recognising the "no number" mark (PLAN-R27-M2), and is refused
and typed again for a CHIPID in progress (PLAN-R26-M9); that a closing check run with a
wrong number is refused on every retype and accepted once run again with the number the
online app shows (spec R39-M7); that a condemned outcome on a CHIPID Retired by P7, by
P9 and by C11 records it condemned, that no later record takes it back to Retired, and
that its exposure follows the window rules (PLAN-R27-M5; 08:55Z, item 1); that Start and
Resume are refused for an engraver condemned, Retired (each cause), unprovisioned or
with no entry, the CHIPID not marked as having taken seeds (PLAN-R27-M6); that a
one-button-provisioned CHIPID later condemned (i) at an image check exposes the
one-button session's seeds, and that the fill-in "provisioning, <date>" carries the P1
entry's date (PLAN-R27-M8); that a P1 entry for a CHIPID held as provisioned or
condemned is refused with no number, and one for a CHIPID unprovisioned or with no
entry is recorded in progress with a number (the spec's R40-M4, *default*), the one for
a condemned CHIPID showing the Condemned text and not the "not the board Refugium
holds" text (the spec's R41-M7); that a refused or unprovisioned record for a Retired
CHIPID shows the Retired text for its cause, and one for a condemned CHIPID the
Condemned text, neither pointing to an image check (R40-M5, R41-M7); the lost-code path at a one-button
closing check: with the CHIPID in progress, the disabled mint reason offers "Lost or
refused the codes for session N? Run the closing check again on the offline computer,
typing the provisioning number and session N; it shows both codes again", and the
re-run closing check's two codes, with its closing values, are accepted once (the
spec's R40-M6); that a liftable P7 pick for a Retired CHIPID is shown
online without the "later release may know the revision" line (PLAN-R27-M9); tests of
  a new setup over a two-setup M15 bundle, its card naming the first setup's child and
  its closing sitting planned with seed P; a test that, for a new child, a stated
  hot-child index other than `hot_floor`'s is refused, and that a later setup's index
  i, at the floor, is not; a test over a bundle with a hot-seat card and a
  sharing-form card naming the hot-seat card with `--hot-on` and giving the other; a test of a later setup whose card
  takes the child's letter, minted without the sharing form with its kit note; a test
  per parentage refusal kind showing mr's remedy, the record-not-the-entry case as
  the app's own fault, the "seed <L>'s own" print as the exposure text, step (1)'s own outcomes (both fingerprint
  refusals, the second field-mismatch text included, as a seed-P retype to the
  exported fingerprint, on a later setup whose only seat of P's letter carries
  `00000000` too; "was mistyped here" and the missing-record refusal as the app's
  fault; the unknown-fingerprint key refusal as mint without on a later setup and as
  a new parent and child on the first, never a retype),
  a mismatch after a pass as "type seed P again", a later setup's mismatch with no
  pass as "run the minting setup's check", and a key or account mismatch with seed P
  confirmed as the plate re-check; a test that seed P's own words
  typed into the hot-seed field are refused and never stored, with and without a
  passphrase, P filling a seat and filling none (the P-letter question), K into the
  exposure ledger and, with K = P on a funded earlier setup, a move planned and
  another parent picked; tests of the pre-check's split: a hot-seat match (mr's (g)
  text, only for a card whose entry is another child), any cold-seat match (the
  exposure text and index i + 1), a holder record; a step-4 rerun where an export
  arriving after the field's entry matches it (the hot seed wiped); a later setup
  whose new cold seat matches the hot seed (mr's guardrail shown without "make a new
  child above the floor" and with "that seat needs a new seed: the spending wallet
  keeps its child", the hot seed kept); mr's unknown-fingerprint warning shown without
  its last clause; a later
  sharing-form setup with a hot seat over an earlier hot-seat card minting; "not sure"
  followed by each of its answers, the third "cannot tell" (taken as "seed <P>'s own"),
  and by leaving the field (seed P into the exposure ledger); a later setup whose sitting runs before the first setup's pass, a later setup
  passing first and the minting setup then mismatching with seed P mistyped, and two
  setups in one session; seed P reused on a seat of a later card keeping the sharing
  form; the "Refugium made set <id>" re-ask; the "the child's" and "seed P's own"
  answers; a test of a later
  setup where a holder's seed has seed P's letter, found at step 2; a test that a step-4 `create` refusal for a lock-up row
  and one for its window show the per-row opening dates and safe gap and offer the
  consent in Advanced; a property test that no sequence of events opens step 4, 8 or 9
  with a code missing; a property test that no event sequence funds a set with a seed in
  the exposure ledger. Risk set.

**A10. Plan-stick format.** A versioned file with a writer (online) and a reader
(sitting): plan id, draft revision, engraver CHIPID, payload manifest, seats' device
records, hot child's public record and, in a versioned optional section tested once
M0e lands (not a Depends edge), the parentage form's inputs (its history values, seed
P's seat fingerprint where it has one, `--hot-parent-fp` where the card needs it, the key record of every seat of P's
letter whose fingerprint is unknown, as `--keys`, and each setup naming the record that has
passed, with the record's parent letter, length, index and child fingerprint and
whether that run was given `--hot-parent-fp`; the sitting adds every pass recorded on the sitting drive, S6), public strings; the holder plan's content. The
result channel back (codes typed) carries nothing else: recomputed pass codes, fixed-menu
picks, and the spec's four typed returns that are not recomputed (a holder's key record,
a passphrase seed's plate code, the engraver's CHIPID and revision id, and the
engraver's `KEY_INVALID` value and dump hash, about 65 bits, entered at provisioning's closing check or in a holder's closing report,
and afterwards only compared, as the spec words it after R38-N1; UI R37-M4; spec
R39-N9); never the full dump (UI brainstorm ruling
2026-10-05 07:25Z, item 2). The provisioning number crosses the other way, online to
offline, by typing only, at step 1, and is never written to the plan stick (a holder's reaches
them printed on their own check sheet, sent once the creator has typed their precheck
entry, A11, and is typed; UI
brainstorm rulings 2026-10-05 08:15Z, item 1, and 08:35Z, holder-flow item 1); the closing
check's code that carries it back is recomputed online, so it adds no return (the spec's §4.6.2 wording), and the session code shown beside it
at a one-button closing check is the ordinary one (08:30Z, item 1): for provisioning, only typed
codes cross between the two machines, in both directions (UI brainstorm ruling
2026-10-05 08:05Z, item 2; R38-I2). Depends: A6, A7, M0b, M0d
(`HotRecord`), M0f. Done
when: round-trip tests; a foreign plan id and a stale draft revision are refused; any
secret-shaped field (M0f matcher) is refused by the writer and the reader; the format
has no provisioning-number field, and the writer refuses one (08:05Z, item 2).

**A11. Calendar and print export.** `.ics` events and the deadline sheet with the §11
field rules (no amounts, no "bitcoin", neutral titles); printable pages without names or
secrets (§10.4), the check sheet (with a line for each engraver's revision id next to
its CHIPID and the check characters over both, written at provisioning, UI brainstorm
rulings 2026-10-05 03:40Z, 03:55Z and 04:40Z, and, beside each engraver's CHIPID, a line
for the dump hash with A7's check characters and one for the `KEY_INVALID` value, clear
or 0xC, written at provisioning's closing image check, UI brainstorm ruling 2026-10-05
07:15Z; R24-M2), kit sheets, the holder's check sheet, a page of its own (the number's place by UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item 1), printed once the creator has
typed the holder's precheck entry and sent then, after the holder's read-only precheck
and before their provisioning writes (the holder's guide goes earlier, before their
precheck, and carries no number; UI brainstorm ruling 2026-10-05 09:25Z, item 2,
confirming the spec's R40-M1; PLAN-R28), never on the holder plan page, which does not exist until
the holder's closing report is accepted: it carries the provisioning number, printed
with its check characters (08:35Z, holder-flow item 1), and blank lines on which the
holder writes by hand the CHIPID and revision id, with their check characters, from
their own precheck screen, and the dump hash and `KEY_INVALID` value their closing
check shows, which their closing report types back with its closing code; neither the
CHIPID nor the revision id is printed on it, so it stays the holder's independent copy,
compared with the online app's (UI brainstorm rulings 2026-10-05 07:40Z, item 3, 08:15Z,
item 1, and 08:55Z, item 4, which aligns this to the spec's holder bullet; PLAN-R26-I1,
spec R39-I1, PLAN-R27-M4), and the holder plan page. The app's own
kit-note lines, kept apart from mr's fixed texts: "checked to epoch c" (UI step 4), the
Sitting image's hash and where a copy is kept, the accepted-risk tick when the stick was
written on the online computer (the step-1 route choice, recorded in the profile), an
engraver kept after a failed overwrite, the waypoint's signer, and M0g's composed
"consent now" line, printed on the kit-note page. PDF rendering from a layout the
screens share later. Depends: A2, A7, M0f, M0g. Done when: unit tests for every field
rule, a test that the check sheet and the holder's check sheet carry, per engraver, the
revision-id, dump-hash and `KEY_INVALID` lines (R24-M2), a test that the holder's check
sheet carries the provisioning number with its check characters and blank CHIPID,
revision-id, dump-hash and `KEY_INVALID` lines, with no CHIPID or revision id printed
(PLAN-R27-M4), and that the holder
plan page carries neither the number nor the closing-value lines (08:15Z, item 1), a test per app-added kit-note
line, and a test that no printed page carries a
secret-shaped string.

### Lane S: the Refugium Sitting image

S1 to S6 hold no screens; the sitting's screens are U4.

**S1. Image.** NixOS image from the same flake on a stable nixpkgs, with E3a's pinned
picotool: x86-64, BIOS and UEFI; network, Wi-Fi, Bluetooth, cellular-modem and WWAN
drivers left out, built-in and modules alike, as UI §4.6.2 lists them by module (the
kernel-config test checks the Kconfig symbol behind each): USB-net `cdc_ether`
(`USB_NET_CDCETHER`), `rndis_host` (`USB_NET_RNDIS_HOST`), `cdc_ncm` (`USB_NET_CDC_NCM`)
and their core `usbnet` (`USB_USBNET`); `thunderbolt_net` (`USB4_NET`); `firewire-net`
(`FIREWIRE_NET`); the WWAN core `wwan` (`WWAN`) with `mtk_t7xx` (`MTK_T7XX`), `iosm`
(`IOSM`), `mhi_wwan_ctrl` (`MHI_WWAN_CTRL`), `mhi_wwan_mbim` (`MHI_WWAN_MBIM`) and
`mhi_net` (`MHI_NET`); the USB modem drivers `option` (`USB_SERIAL_OPTION`), `qcserial`
(`USB_SERIAL_QUALCOMM`), `sierra` (`USB_SERIAL_SIERRAWIRELESS`), the USB serial core
`usbserial` with its generic driver (`USB_SERIAL`, `USB_SERIAL_GENERIC`), `cdc_acm`
(`USB_ACM`), `cdc_wdm` (`USB_WDM`), `qmi_wwan` (`USB_NET_QMI_WWAN`) and `cdc_mbim`
(`USB_NET_CDC_MBIM`); and `ppp` (`PPP`); no tunnel driver, built in or as a module
(`ipip` (`NET_IPIP`), `sit` (`IPV6_SIT`), `ip6_tunnel` (`IPV6_TUNNEL`), `ip_gre`
(`NET_IPGRE`), `ip6_gre` (`IPV6_GRE`), `ip_vti` (`NET_IPVTI`), `ip6_vti` (`IPV6_VTI`));
no swap; internal disks never mounted; Xorg kiosk with Orca and a speech engine; fonts;
a placeholder binary until U4 (built with mr-gui's `sitting` feature from A0d on, by
the invocation A0d records, never a second one of S1's own), then the Nix-native
`mr-gui` (`sitting` feature) wrapped with its runtime library path inside the image
closure (addendum G-15; it arrives with U4 in S7's image, so S1 does not wait on U4);
`at-spi2-core`'s bus launched in the kiosk session with toolkit accessibility on;
prebuilt fontconfig caches in the closure and `XDG_CACHE_HOME` on tmpfs; picotool's udev
rule, which exists only in this image (addendum P-10; R3-I4).
Secure Boot off; no shim route in v1 (erratum 9). Depends: A0, E3a (picotool pin); not
O-10: S1's builds used before release, the H0 offline computer and the rehearsals,
pass on addendum G-13 alone, P-6's interim extended to them, and the S1 image that S7
signs needs two builders (addendum G-13a, O-10), which S7's Done-when holds (UI
brainstorm ruling 2026-10-05 09:20Z, item 1; PLAN-R28-I1). Done when: the image hash
for this configuration passes addendum G-13's one-machine gate, and, once Brian names
the second builder (O-10), two builders under addendum G-13a produce the same hash,
which is S7's gate, not S1's; the kernel config
test finds none of the excluded drivers; a booted image shows only `lo` (none of
`tunl0`, `sit0`, `ip6tnl0`, `gre0`, `gretap0`, `erspan0`, `ip6gre0`, `ip_vti0`,
`ip6_vti0`); it boots on the target laptops (a used x86 laptop, an Intel Mac without
T2); Orca speaks a placeholder screen on each, with any audio fallback noted. The
accessibility stack is re-checked after G, in U4 and S7.

**S2. Sitting mode.** The network refusal (erratum 11; re-checked while running, blanks
secrets and stops); the "where secrets are shown" rules; power-off rules; plan sticks
read-only by name through A10; write-protect stick models from H0; the sitting drive;
result codes from A7; no secret ever written. Depends: S1, A7, A10, H0. Done when:
fixture-driven sysfs/netlink tests for every network-up condition (bound network driver,
bound modem driver, `wwan` device, interface other than loopback, hot-plugged adapter),
each refusing and blanking; a test that no file is written outside the sitting drive's
allowed paths, tmpfs included, the writes the sitting's steps name (provisioning's
writes, payloads and wipe payloads to the SeedHammer, a plan stick's wipe) excepted, as
UI §10.3 words it after the owner's edit of the P-16 copy (UI brainstorm ruling
2026-10-05 09:20Z, item 5). Risk set.

**S3. Releases.** The release file of erratum 12 (image plus signed trailer at the
signed offset N, the manifest carrying a release version so the offline check refuses a
rollback, confirmed by UI brainstorm ruling 2026-10-05 03:25Z); a verifier tries each
place the trailer's fixed magic occurs and accepts only a trailer that starts at exactly
the N its signed manifest names, reading N, the hashes, the accepted list, the pinned
fork key hash and the reference data only from that signed manifest (so a magic inside
the image, such as in the verifier's own code, is never taken for the trailer); the
manifest and its signature are also published as separate files beside the release, so
the per-OS commands run `minisign -V` on them and then hash the first N bytes; the
booted image reads nothing on its own stick past N (no persistence, no scan of other
partitions on it; UI brainstorm ruling 2026-10-05 03:25Z); the pinned fork image hash
from F9a (F9b for S7) and the list of accepted earlier fork releases; the one fork key
hash the release pins (rehearsal builds `846aa289…`, S7 E4b's new key) and a
retired-key-hash field, empty in v1 so that a later release can use it (UI brainstorm
rulings 2026-10-05 04:15Z and 04:40Z), in the signed manifest (Brian, decision card
2026-10-05 03:51Z; UI brainstorm ruling 2026-10-05 04:00Z); the reference data for S4's
checks (the revision rows of each recorded revision id, keyed by it, with the id's raw
inputs, the values of its rows outside §3b's set from H0's full dumps, page 0's
per-chip rows apart, and the retail lock values, which are the lock rows of each id's
record, derived from it and never a separate field, R24-N5, §3b; UI brainstorm rulings
2026-10-05 07:00Z, item 1, 07:15Z, 07:20Z and 07:25Z, items 1 and (a)) ships in the
signed manifest, with H0's list of page 0's per-chip rows; the builder refuses a
two-read record whose reads differ on a row outside §3b's set other than those
per-chip rows (07:20Z, item 2; 07:25Z, item 1); the
reference-set builder computes each id from H0's raw inputs with A7's function and
refuses to record an id already present with a different preimage (§3b's byte
comparison, R16-M1); each record carries the reads behind it (the CHIPIDs of the two
qualifying units) or the named exception (Brian's typed ruling naming the board's CHIPID
and the revision id, §3b), and the builder refuses a record with neither (R16-N2); at
build and at load the preimage is re-derived from the record's raw reads (H0's primary
record, UI brainstorm ruling 2026-10-05 04:55Z) with A7's function, a preimage from each
qualifying unit's raw reads, the preimages equal to each other and to the record's
(R18-N2), and the id recomputed, and a record whose preimage or id differs is refused
(R15-M1, R15-M2, R17-M2), so a newly recorded revision id reaches users only through a
later signed Sitting release (UI brainstorm rulings 2026-10-05 03:40Z, 03:55Z and
04:40Z); revision-id records are append-only, each release carrying every earlier
release's records, and a test checks that a later release's reference set is a superset
of the earlier one's (UI brainstorm ruling 2026-10-05 04:00Z); the offline check of a
later release by the installed image; the small verifier for the first stick (a static
binary per OS, built by the same flake, also published as commands per OS). Depends: S1,
F9a, A7 (the revision-id function). **Irreversible**: signing a Sitting release with the
release key and publishing it need Brian's typed go-ahead naming the release hash. S3's
own tests sign with a test key; the first signing under the release key is S7's. Done
when: a tampered trailer, a wrong signature, a wrong N, an older version and a fork hash
not in the accepted list, a tampered pinned fork key hash, a tampered retired-key field
and tampered reference data are each refused (both are read only from the signed
manifest); a later release's reference set is a superset of the earlier one's (the
append-only test); the builder refuses an id already recorded with a different preimage,
and accepts two reads whose raw rows differ only in fixed bits and page 0's per-chip
rows (as #1 and a sealed retail unit), refuses two reads that differ on any other row
outside §3b's set (07:20Z; 07:25Z, item 1), a
record with neither two reads nor the named exception is refused, and the builder and a
load each refuse a record whose preimage is not the one its raw reads give, or whose
preimage does not give its id (R15-M1, R15-M2, R16-M1, R16-N2, R17-M2); the verifier and
the per-OS commands agree on the vectors; a release written to a stick with each tool
the guide recommends has its trailer read back raw; a magic planted inside the image is
not taken for the trailer; a booted image opens nothing on its stick past N. Risk set.

**S4. Engraver provisioning and image check.** Wrappers around the pinned picotool:
CHIPID read, precheck (the full dump: every OTP row, raw, every redundant copy, §3b),
explicit-range whole-flash erase (§3a), key burn with read-back before the valid bit,
image install and PD boot check, `DISABLE_OTP_BOOT` (and Advanced `KEY_INVALID`), page
locks from §3a, the flash map and OTP state check (no `MNEMSYSW` before a secret
session), the codes, and every row of the outcome table below. Every flash erase, read
and verify uses the explicit 16 MB range, in provisioning as in the image check. The OTP
bits are classed in §3b: **fixed** bits have one retail value, which the precheck
compares by exact equality with H0's reads, and a provisioned value, which the image
check compares; **revision** bits are reference data per revision id (§3b's function),
shipped in the signed Sitting release (S3) (UI brainstorm rulings 2026-10-05 03:55Z,
04:15Z, 04:40Z and 06:30Z). So an honest unit whose fixed rows match the recorded retail
values, and that reads every compared row under its retail locks, is never condemned (UI
brainstorm ruling 2026-10-05 06:55Z, item C), provided the fork image's boot writes no
OTP (F9a, F9b; UI brainstorm ruling 2026-10-05 07:40Z, item 1), and no seed reaches an
unchecked board; a unit with `ROLLBACK_REQUIRED` set, which could not boot the fork
image after its key burn, is refused at the precheck before any write, never burned and
then retired (UI brainstorm ruling 2026-10-05 08:05Z, item 1; R25-I2).

**Order.** The CHIPID read; the precheck; the provisioning number (after a precheck
that passes, P1, the Sitting shows the CHIPID and revision id with their check
characters, the user types them online, and the Sitting waits for the provisioning
number A9 returns, checked by its check characters, before step 2 or any write; it keeps
the number for the closing check's code; a resumed run takes the same number, which the
online app shows again for a CHIPID in progress, typed again when the sitting drive lost
it; UI
brainstorm ruling 2026-10-05 08:05Z, item 2; R38-I2); the explicit-range erase (step 2); then the
provisioning writes in their fixed order (UI brainstorm ruling 2026-10-05 04:15Z): the
slot-1 key rows; slot 1's `KEY_VALID` bit; the image install and PD boot check (step 4:
no OTP write by the host, and the image carries no OTP rollback version, no TBYB and no
partition table, F9a and F9b, so its boot writes none; UI brainstorm ruling 2026-10-05
07:40Z, item 1; R24-I1; the boot is a normal power-on on the PD supply after the
install, never a flash-update boot: S4 never runs `picotool load -x` or a
flash-update reboot, since picotool 2.3.1 `load -x` of a flash image requests one,
`REBOOT2_FLAG_REBOOT_TYPE_FLASH_UPDATE`, main.cpp L5378-5389, and only a flash-update
boot sets the boot ROM's version-downgrade erase address, pico-bootrom-rp2350 tag `A4`
`src/main/arm/varm_flash_boot.c` L236-327; the spec's R38-N8; UI brainstorm ruling 2026-10-05 08:10Z, item 4); `DISABLE_OTP_BOOT` (three copies); Advanced `KEY_INVALID` (only if
chosen); the page locks of pages 1 and 2 (if H0 finds that provisioning has no page-lock
step, a spec change adding one, with provisioned lock values that differ from the retail
ones, is filed before S4 ships, H0; UI brainstorm ruling 2026-10-05 06:45Z, item 2;
R23-M7). Before the key step and again before `DISABLE_OTP_BOOT`, provisioning re-reads
the CHIPID and the full dump, every OTP row, as the precheck reads it (rows P3, P4; the
spec's steps 3 and 5; R24-M11), so a write to any row between reads is P4. A board on which
every mandatory write is set holds the complete sequence: slot 1's key rows and valid
bit, `DISABLE_OTP_BOOT` in its three copies, and the page locks of pages 1 and 2, with
`KEY_INVALID` clear or 0xC (UI brainstorm ruling 2026-10-05 07:10Z, item 1; R23-I1); it
skips the precheck and goes to the image check (row P2) with its flash untouched, and
the precheck never treats a complete sequence as a prefix; any other fixed-bit
difference on it is judged there; the precheck runs only on a retail board or an
interrupted prefix (UI brainstorm ruling 2026-10-05 06:30Z). Before any row, the CHIPID
read applies the production profile's trigger p1 (below). The precheck reads every row
first, then evaluates P4, P6 and P7 in order (P3 and P4 again at each re-read), so the
fixed bits are evaluated before any id is computed and a rogue key on an unknown
revision is still condemned (spec step 1, R29-M2); `ROLLBACK_REQUIRED` found set is
seen with the fixed bits but its outcome is P7, after P4 and P6 (08:05Z, item 1). P6's
unreadable-row branch is the exception when the row's page lock has a per-revision
retail value (every lock but the fixed locks of pages 1 and 2): that value is the record
of the board's own revision id (or, for a board with no id, any recorded revision,
07:50Z), so the row is judged after the id is computed and looked up, and on a board
whose id has no record it is not judged: the board is P7 with the unknown-id cause,
which a later release recording the id lifts (§3b; the spec's R38-M3 reading; R25-M2);
an unreadable fixed row under pages 1 and 2's fixed locks, key faults and readable
fixed-bit values still go first. The image check evaluates C10 first,
since nothing is read without BOOTSEL, then C1, then C12, which decides alone (07:40Z,
item 5); then every row from C2 to C9 that applies, and the most severe outcome wins: condemned (i), then (ii), then (iii), then
Retired (only C11, which is decided before C2; R23-N2), then "Image check: revision
unknown" (C4); C7 and C9 decide only when no condemned row applies, and before C4 (UI
brainstorm ruling 2026-10-05 07:00Z, item 3); when both apply, both are shown: install
the pinned image, write the wipe payload, then check again (the spec's rule; R24-M13);
exposure uses the widest window among the outcomes that apply, and every matching sub-id
is recorded on the registry entry: the offline row names each, most severe first, and
the online menu takes one sub-id input per matching row (UI brainstorm rulings
2026-10-05 06:55Z, item A, which replaces 06:45Z's item 6, and 07:10Z; R23-M5). The
image check takes the check sheet's `KEY_INVALID` value and dump hash, typed from the
sheet, compares that value with the board (C8) and the hash of its full dump with the
sheet's (C3), except at provisioning's closing image check, which produces both (§3b; UI
brainstorm rulings 2026-10-05 07:15Z and 07:20Z). A check is the closing check only
while A9's registry shows that CHIPID's provisioning in progress: at the end of a
provisioning run, or, for a run interrupted after its last OTP write (a complete
sequence, row P2), at the image check that follows, which the user runs as the closing
check when the sheet has no dump hash for that CHIPID yet, typing the provisioning
number again as the online app shows it (a holder: the number printed on their own
check sheet, A11; the spec's R40-N5; PLAN-R28-M1), or none when the online app shows none (a
CHIPID not in progress: provisioned, Retired, condemned or with no entry; the code is
then A7's no-number closing code, marked "no number", and A9 records C3 (iii), a rule by
UI brainstorm ruling 2026-10-05 08:35Z, item 1; PLAN-R26-M9, PLAN-R27-M10); a closing
check that passes shows A7's closing code, over the provisioning number and the CHIPID
it read, in place of the ordinary code, and, when step 3 opened a seed session before
it, the session's ordinary image-check code beside it, two codes once in the board's
life (UI brainstorm ruling 2026-10-05 08:30Z, item 1); a closing check that ends in any
C row shows that row and its pick, and no closing code, dump hash or `KEY_INVALID`
value (PLAN-R27-M1); A9 tests the state first, recording a closing-check result
for a CHIPID in any state but in progress as C3 (iii) whatever its code, and accepts
its values only for a CHIPID in progress and only with the matching number (UI
brainstorm rulings 2026-10-05 07:40Z, item 4, and 08:05Z, items 2 and 3; R24-M4,
R38-I2). Offline, the closing check compares neither the `KEY_INVALID` value nor the
dump hash with the sheet, since the sheet has none yet, so no C3 or C8 is raised from
sheet values there (R25-M7). An image
check with no values on the sheet on a board whose fixed bits are a prefix short of the
complete sequence (the empty prefix included: a run interrupted before its first write,
or a board never provisioned, whose text is "Provision this SeedHammer", as the spec's
C12 gives it; R25-N9) is row C12, "Finish provisioning": decided alone after C10 and C1,
nothing condemned and nothing recorded, the user sent back to the precheck's resume,
where rows P1 to P9 apply (07:40Z, item 5; UI R37-M9). Every outcome with no revision id
uses A7's CHIPID-only form. A board none of whose C rows applies passes the image check:
seeds may be typed and the code is shown.

**Resume.** The precheck accepts exactly the retail state, or any prefix of the writes
in their fixed order (a complete sequence is never a prefix: row P2), the key written
being the one fork key hash the running Sitting release pins (UI brainstorm ruling
2026-10-05 04:00Z). A prefix is counted per OTP row write, partial redundant copies
included. A step is resumable when every fixed bit already set in its rows is also set
in its target value, and writing the remaining bits completes it (OTP bits only go from
0 to 1; revision bits in those rows are compared through the revision id; UI fold check
R25-M1). Key rows equal to the pinned hash with the valid bit already set are that step
done, and the run resumes at the next (this widens 03:51Z's "valid bit clear" on
purpose). A resumed run repeats steps 2 and 4, which write no OTP (none by the host, and
none by the image's boot, F9a, F9b; 07:40Z, item 1; R25-N4), each in its place
(the erase before the first incomplete OTP write, the install and PD boot after slot 1's
valid bit), whatever the prefix, and skips the OTP writes already complete, since the
flash is not trusted across an interruption (the spec's rule; UI brainstorm ruling
2026-10-05 06:45Z, item 4). The boot-key rows are ECC rows (`otp_data.h`: "SHA-256 hash
of boot key 0 (ECC)"), so a partly written key row is read, compared and completed as
the raw 24-bit row (picotool 2.3.1 `otp get -r` / `otp set -r`, "raw 24-bit values",
main.cpp L1379 and L1474); that a partly programmed ECC row is meaningful only raw is
*inferred*, and S4 confirms it on a mimic.

**Accepted key** (Brian, decision card 2026-10-05 03:51Z): each Sitting release pins
exactly one fork release key hash; the precheck accepts slot 1 only as above, and the
image check expects that same hash; no release accepts two fork keys; slots 2 and 3 stay
empty and not valid. The expected state is strict, with no test-only exception.
Development and rehearsal builds pin `846aa289…`, and boards #1 to #3 serve only those
builds and never run a v1 release; S7's Sitting release v1 pins E4b's new offline key,
and S7b provisions SeedHammer #4 under it (§7 board table).

**Codes and records.** At provisioning the offline computer shows the CHIPID and the
revision id together, with check characters over both (A7); the user writes both on the
check sheet (a holder, by hand on the blank lines of their own check sheet once
it arrives, from their Sitting's precheck screen, the precheck run again if the Sitting
was stopped, before the number is typed; the spec's R41-N5; A11; PLAN-R27-M4) and types both into the online app (a holder's, through the creator), before any write, which verifies them,
stores them in A9, as provisioning in progress, and returns the provisioning number the user types into the Sitting (08:05Z, item 2),
which asks for it after the read-only precheck and before the first provisioning write,
for creators and holders alike (UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item
2); a holder's entry is typed by the creator from the holder's report, and its number
goes back printed on the holder's own check sheet, sent once the entry is typed, the
guide having reached the holder before their precheck (UI brainstorm ruling 2026-10-05
09:25Z, item 2, confirming the spec's R40-M1; PLAN-R28) (A9, A11;
08:15Z, item 1; UI brainstorm ruling 2026-10-05 08:35Z, holder-flow item 1).
Provisioning's closing image check (step 6), when it passes, also shows the dump hash of its full dump,
the `KEY_INVALID` value it read and the closing code (with the session's ordinary code
beside it at a one-button closing check; 08:30Z, item 1), which the user writes on the
check sheet and types into the online app, and only then does A9 record the CHIPID
provisioned (§3b; UI brainstorm rulings 2026-10-05 07:15Z, 07:20Z, 07:40Z, item 5, and
08:05Z, item 2). After any other image check the user types the code and the revision
id it showed, with its check characters, and the `KEY_INVALID` value and dump hash the
check took from the check sheet (R25-M8, R38-M7), and A9 compares
each with the registered one, a difference being row C3 (UI brainstorm ruling
2026-10-05 06:30Z; UI R37-M4); a holder types the revision id beside their code,
and an image check with no code (before a payload cycle after a loss of custody, or the
custody rule's check) has its id typed alone (A9; UI brainstorm ruling 2026-10-05
06:55Z, item E). Each row's offline screen shows its verdict, the sub-id of every
matching row by name, most severe first, and the custody instruction (keep the unit, or
destroy its whole control board, the RP2350 and the flash chip together, UI brainstorm
ruling 2026-10-05 07:10Z, item 3; keep it away from ms1 plates); for sub-ids (i) and
(ii) it also shows the image-suspect branch (get the Sitting image again by another
route, and report the release) whatever the registry says (UI brainstorm ruling
2026-10-05 04:30Z; R13-M2). The online effect of each condemned row, exposure by sub-id,
is A9's; each outcome is handed to A9's registry and exposure ledger as its A7 id.

**Outcome table.** Each precheck and image-check rule is stated here once, with the same
row ids as the spec's §4.4 "Engraver outcomes" table; other sections cite these row ids.
"Mismatch (i)" to "(iii)" are the sub-ids of A7's OTP-mismatch row; "exposure by sub-id"
is A9's rule (UI brainstorm rulings 2026-10-05 03:55Z, 04:00Z, 04:15Z, 04:30Z, 04:40Z,
04:55Z, 06:30Z, 06:45Z and 06:55Z). The image-suspect follow-up of sub-ids (i) and (ii)
is stated once, above, and no row repeats it. An A7 id of "—" means the row is not a
pick in the online menu. Each test injects raw OTP reads into S4's read layer in a
`rehearsal` test build on a mimic, its CHIPID spoofed where a listed CHIPID would stop
the run (R17-N4), unless the row says otherwise.

| Row | Check | Condition | Outcome | Sub-id | Exposure | A7 id | Done-when test |
|---|---|---|---|---|---|---|---|
| P1 | precheck | Retail fixed bits, or a prefix of provisioning's writes in their fixed order; a recorded revision id whose preimage equals the reference; none of P4, P6 and P7 applies (UI R37-N2) | Provisioning runs; a resumed run repeats steps 2 and 4, each in its place, and resumes the OTP writes at the first incomplete one; the CHIPID and revision id typed online, before any write, record provisioning in progress, not provisioned, until the closing check's values are typed with the closing code, and return the provisioning number, which the Sitting requires before step 2 (A9; 07:40Z item 5; 08:05Z item 2); a precheck entry for a Retired CHIPID is refused with "This SeedHammer was retired" and no number (A9; 08:30Z item 4; 08:35Z item 2), and so is one for a CHIPID held as provisioned or condemned, with no number issued (for a condemned CHIPID, with the Condemned text; the spec's R41-M7), while one for a CHIPID recorded unprovisioned, or with no entry, is recorded in progress (A9's no-downgrade bullet; *default*, as the spec's R40-M4; PLAN-R28-M1); for a holder, the holder reports the CHIPID and revision id to the creator, who types them in and sends the number back printed on the holder's own check sheet (A9 holder gates, A11; 08:15Z item 1; 08:35Z holder-flow item 1) (PLAN-R27-N3) | — | None | — | No erase and no OTP write before a provisioning number with valid check characters is typed, and a resumed run asking for it again (08:05Z item 2); the closing check at the end of the run showing the dump hash (D1's computation) and the `KEY_INVALID` value it read, a code carrying the provisioning number, and comparing neither with the sheet, with no C3 or C8 from sheet values (R25-M7); a one-button closing check showing two codes, the session code equal to the ordinary one for that plan, session and CHIPID (08:30Z item 1); a closing check provoked into C5, and one into C4, showing no closing code, dump hash or `KEY_INVALID` value (PLAN-R27-M1); One interrupted prefix completed; a prefix cut between copies resumed; the pinned key with its valid bit set resumed at the next step; a partly written key row completed raw; a prefix inside the key step resumed with the erase first and the install and PD boot after the valid bit (06:45Z) |
| P2 | precheck | Every mandatory write is set (slot 1's key rows and valid bit, `DISABLE_OTP_BOOT` in three copies, the page locks of pages 1 and 2), with `KEY_INVALID` clear or 0xC: the complete sequence, never a prefix (07:10Z item 1) | Precheck skipped; the board goes to the image check (C rows) with its flash untouched (06:30Z); with no values on the check sheet it runs as the closing check, asking for the provisioning number again (a holder: the number printed on their own check sheet, A11; the spec's R40-N5; PLAN-R28-M1), which A9 accepts only while the registry shows that CHIPID's provisioning in progress and with the matching number, otherwise C3 (07:40Z item 4; 08:05Z item 2); with no number typed, when the online app has none for the CHIPID (provisioned, Retired, condemned or with no entry; PLAN-R27-M10), its code is A7's no-number closing code, marked "no number" (PLAN-R27-M2), and A9 records C3 (iii), the state being tested first (PLAN-R26-M9; a rule by UI brainstorm ruling 2026-10-05 08:35Z, item 1); a result with the sheet's values (not a closing check) for a CHIPID the registry holds neither as provisioned nor, for the closing check alone, as in progress is refused online (A9; R25-M4) | — | None | — | After P2 with an empty sheet, the closing check asks for the provisioning number, shows the dump hash and `KEY_INVALID` value it read and compares neither (R25-M7); run with no number, its code marked "no number" (PLAN-R26-M9); the same board with sheet values present compares both (C3, C8); A default (`KEY_INVALID` clear) and an Advanced (0xC) complete sequence, each sent to the image check with its flash untouched (no erase, no install); one with an extra slot-2 key condemned there as (i) |
| P3 | re-reads, steps 3 and 5 | A different CHIPID between reads | Provisioning stops, no verdict; nothing recorded | — | None | — | Provoked (R28-M2) |
| P4 | precheck; re-reads, steps 3 and 5 | A key fault: a slot-1 key other than the pinned hash or a prefix of it (with or without its valid bit), a valid bit without a matching hash, any key in slot 2 or 3 (a rogue key; R14-M4, R30-N5; 06:45Z item 5; no retired-key outcome in v1, 04:40Z); the rehearsal key hash in any key slot, slot 0 included, of an unlisted CHIPID (trigger p2; UI R37-M7); or an OTP change on the same CHIPID between reads other than this run's own writes (04:40Z part D, confirmed by 04:55Z) | Condemned; nothing written; at the precheck no id (CHIPID-only form, with the sub-id), at a re-read the precheck's id | (i) | By sub-id | Mismatch (i) | Each case; a set valid bit with other key rows; a rogue key on a board of an unrecorded revision id (evaluated before P7); the rehearsal key on a spoofed CHIPID; a change between reads (R18-N4) |
| P5 | provisioning, steps 2 and 4 | An erase, read or verify the boot ROM refuses over the explicit 16 MB range | Condemned (UI draft 20 §4.4) | (ii) | By sub-id | Mismatch (ii) | Provoked on a mimic |
| P6 | precheck | Any other fixed bit not at its retail value or an accepted prefix (an out-of-order state, a set bit outside a step's target), `ROLLBACK_REQUIRED` apart (P7; 08:05Z item 1); a row outside the walked rows (a fixed row, a row of the id's row set, or a row outside §3b's set) that the host cannot read on a page whose lock holds its retail value, judged, for a per-revision lock, by the record of the board's own revision id after the id is computed and looked up (for a board with no id, any recorded revision, 07:50Z; on a board whose id has no record the row is not judged and the board is P7 with the unknown-id cause, R25-M2), and for the fixed locks of pages 1 and 2 by their fixed retail value, needing no id; or a lock row the host cannot read (§3b; V19, V20, V23, V25; 06:45Z item 3 with its clarification, 06:55Z item C, 07:10Z item 4, 07:15Z) | Condemned; the CHIPID-only form, with the sub-id | (iii) | By sub-id | Mismatch (iii) | One out-of-order state; a set bit outside a step's target; V19, V20, V23, V25 and V26 injected; V25's shape (a slot-3 row under page 2's fixed lock) still P6 on a board whose id has no record, and row 0x0c0 unreadable under a page-3 lock on such a board P7 with the unknown-id cause, not P6 (R25-M2); row 0x0c0 (outside §3b's set) unreadable under its page's retail lock (R24-M7); page 0's write lock found clear; the CHIPID-only form with its sub-id |
| P7 | precheck | Any white-label anomaly (§3b item 5: a walked row that is not a clean ECC encoding, unreadable or uncorrectable, or a structure or string row on a row with a fixed bit; V9, V11, V12, V13, V18), a row outside the walked rows (a fixed row, a row of the id's row set, or a row outside §3b's set) that the host cannot read on a page whose lock differs from its retail value (V22, V24; 06:55Z item C, 07:10Z item 4), a row outside §3b's set, page 0's per-chip rows apart, whose value differs from the value recorded for the revision id, a row the record does not list being recorded as erased (08:05Z item 4, which replaces 07:15Z's "not erased and not recorded"; 07:25Z item 1), `ROLLBACK_REQUIRED` set in any of its three copies (08:05Z item 1; 08:10Z), on a board whose id has no record, a row the host cannot read under a per-revision lock is not judged, and the refusal shows the unknown-id cause, which a release recording the id lifts, that release then judging the row (P6 or P7) (07:25Z item (a); the spec's R38-M3; R25-M2), or a revision id the running release has no record of (a new board version, or revision bits that differ from every recorded set; a recorded id whose preimage differs, §3b's collision guard, is such an id) | "Refused: revision unknown": no OTP write, no key burn, no image, no seed; permanent for a white-label anomaly or an unreadable row (no record lifts it; R23-M4; an unreadable row not judged, under the unknown-id cause, on an id with no record does not count as permanent, the spec's R38-M3 and R39-M3, PLAN-R27-M3); for an id with no record, until a later signed Sitting release records it (§3b, H0), except a recorded id whose preimage differs (the collision guard), which is permanent like the white-label and unreadable-row causes (R24-N3; 07:45Z item 3); permanent for `ROLLBACK_REQUIRED` set, text "This SeedHammer's OTP carries a rollback flag; it can't be used with Refugium" under P7's usual headline (08:05Z item 1; 08:30Z item 6); when several causes apply, a permanent one wins and every cause found is shown, the permanent one first (08:30Z item 5); for a row outside §3b's set other than page 0's per-chip rows (07:25Z item 1), only when a later release records those exact values for that id under the two-unit rule (07:20Z) (06:30Z, which replaces 04:55Z's split and its two texts) | — | None (no seeds); recorded unprovisioned with the id noted, or by the CHIPID-only form with no sub-id; on a CHIPID in progress (a resumed run), recorded beside the entry by cause, never a downgrade: in progress kept for a cause that may lift, Retired by P7 for a permanent one (08:10Z), with no exposure only when no session number was issued for it, and otherwise with the exposure question, counted from the first session number's issue (08:55Z item 2), and the condemned custody and disposal, as for any Retired board that has taken seeds (A9; 08:10Z, item 7; R25-M3, R38-M2, R38-M12) | "Refused: revision unknown", its cause shown | Each listed vector injected; a new board version; revision bits that differ; one injected record keyed by the board's id with a different preimage, past the load check (R15-M2); a non-erased row outside §3b's set refused, and accepted once the record holds its value; an erased row outside §3b's set where the record holds a value refused (08:05Z item 4); `ROLLBACK_REQUIRED` set in one copy and in all three on an otherwise retail mimic (V27's `BOOT_FLAGS0` rows with page 0's write lock set; V27 as printed is P6 first, PLAN-R26-M8) refused before any write, with its permanent text, also on a board with a recorded id (08:05Z item 1); a resumed run refused by P7 on a CHIPID in progress, recorded by cause (A9); a white-label anomaly on an unrecorded id, both causes shown, the permanent one first, and on a CHIPID in progress Retired (08:30Z item 5); page 0's per-chip rows differing from the record not refused (07:25Z item 1); row 0x0c0 unreadable under a page-3 lock that differs (R24-M7), and the same on an unrecorded id on a CHIPID in progress kept in progress with the unknown-id cause shown, not Retired (A9; PLAN-R27-M3); V24 shown with V1's id, V22 in the CHIPID-only form (R24-M5); the guide text per cause (A7) |
| P8 | provisioning | BOOTSEL not seen, after the button route and cable steps | Stays unprovisioned, engraves nothing ("use another SeedHammer, or a helper who can reach the button"); nothing recorded online as P8, since no CHIPID was read; a board that has taken seeds is reported online as row C11, named by the check sheet's CHIPID and revision id, and the guide says so (UI R36-M11; R24-M1) | — | None (no seeds); a board that has taken seeds goes to C10 and C11 | — | Provoked on a mimic; a P8 on a board with seeds entered online as the C11 pick (A9) |
| P9 | provisioning | A key row, `KEY_VALID` bit or lock row that reads back wrong, an unintended bit set in a flag row, or an install whose verify keeps failing by a mismatch or whose PD boot keeps failing (install again, then retire; UI draft 22 §4.4); an intended flag bit missing in one copy is written again and re-read, not an outcome (R23-N6) | Retired, cause "provisioning": does nothing in Refugium, no seeds and no plates (07:40Z item 7, which drops 04:40Z's "may still engrave public plates"); terminal: a later P1 entry is refused with "This SeedHammer was retired" (08:30Z item 4; 08:35Z item 2); no exit, the custody exit included (§3b) | — | None, unless a session number was issued for the CHIPID (the one-button flow): then the exposure question, counted from the first session number's issue (08:55Z item 2), with the condemned custody and disposal (A9; 08:30Z item 3) | "Retired" | A failing key row; an install failing twice; a P9 after a session number's issue asking the exposure question, and a P1 entry afterwards refused (A9) |
| C1 | image check | The CHIPID differs from the check sheet | No seed; "connect the provisioned one, or provision this one"; no verdict | — | None | "Another engraver" | Provoked, also with a row it cannot read |
| C2 | image check | No revision id: a row of the id's row set it cannot read, the lock rows of pages other than 1 and 2 included (R24-M6; UI R37-M2), or a walked-row fault (not a clean ECC encoding, unreadable or uncorrectable) | Condemned, CHIPID-only form | (iii) | By sub-id | Mismatch (iii) | An unreadable table row; an unreadable page-0 lock row (R24-M6); each walked-row fault; a slot-2 key with an unreadable revision row condemned as (i) (severity) |
| C3 | image check, then online; or the online precheck entry | (b): the revision id differs from the check sheet on the same CHIPID, even if the release also does not know it (a board moved between revision sets); the recomputed dump hash differs from the check sheet's, even when every row comparison passes (07:20Z); or the id, `KEY_INVALID` value or dump hash typed online (with a code, beside a holder's code, or alone) differs from A9's registered one (R23-N3; UI R37-M4); or a closing-check result for a CHIPID whose registry entry does not show provisioning in progress, whatever its code (07:40Z item 4; R24-M4; PLAN-R26-M9); or a precheck entry typed again online for a CHIPID in progress with a revision id that differs from the entry's (08:10Z item 8); a closing code that does not match the provisioning number is not C3: it is refused and typed again, for a holder's closing report as for a creator's (08:10Z; 08:15Z item 2; PLAN-R26-M6) | Condemned (04:40Z; 06:30Z for the online comparison); for a dump-hash difference the text adds that the check sheet or its copy may be wrong (07:20Z); for a complete board with no sheet values and no provisioning in progress, the text points to the closing check's rules, so a user who lost the sheet understands why (07:45Z item 4; a provisioned board's lost sheet the usual case, PLAN-R27-M10); for a re-typed precheck entry, the text says the revision id now differs from the one this board's provisioning started with (the spec's R39-N3; PLAN-R27-N4); on a Retired CHIPID the outcome records it condemned, never back (08:55Z item 1; PLAN-R27-M5); the board was marked as having taken seeds when its session number was issued (07:10Z item 2) | (iii) | By sub-id | Mismatch (iii) | A differing id; a board moved between recorded sets; a differing and unknown id; a slot-2 key with a flipped revision bit condemned as (i) (severity); a differing typed id (A9); a dump hash that differs while every row comparison passes; closing values typed for a provisioned CHIPID (A9); a re-typed precheck entry with a differing id, with its text (A9; PLAN-R27-N4); a mismatched closing code refused, not C3 (A9); closing values typed for a Retired CHIPID recording it condemned (A9; PLAN-R27-M5) |
| C4 | image check, then online | The id matches the check sheet, but the running release has no record of it | "Image check: revision unknown": no seed and no plates; registry state unchanged, the id noted; text: "this Sitting release does not know this board's revision; use the release this SeedHammer was provisioned with, or a later one"; accepted online only when the typed id equals the registered one, otherwise C3 (06:30Z) | — | None | "Image check: revision unknown" | Provoked; with a differing typed id, C3 |
| C5 | image check | (a): a key in slot 2 or 3, a slot-1 key other than the pinned one, a valid bit outside the expected state; the rehearsal key hash in any key slot, slot 0 included, of an unlisted CHIPID (p2; UI R37-M7); any row outside §3b's set, page 0's per-chip rows apart (07:25Z item 1), that differs from the signed release's reference for the revision id, an OTP change since provisioning in which seed data could be (07:15Z, 07:20Z) | Condemned | (i) | By sub-id | Mismatch (i) | Each case; a written row outside §3b's set (D3's row 0x0c0) condemned as (i); page 0's per-chip rows of another unit, and its own, not condemned by C5 |
| C6 | image check | An unknown image in flash (none of C7's benign cases), or a flash range the boot ROM refuses | Condemned | (ii) | By sub-id | Mismatch (ii) | C6 with C8 condemned as (ii) (severity); a payload planted at `0x10E00000`; an image that copies its boot pages to 8 MiB; a partition table denying BOOTSEL write and read on unpartitioned space and on the payload region |
| C7 | image check | A flash mismatch outside the payload region with a benign image: an official SeedHammer release (by its signature; benign only while it carries no OTP rollback version and no TBYB flag, since booting one that does writes OTP, which C3 and C5 then find, and C8 through `ROLLBACK_REQUIRED` (PLAN-R26-N4); 07:40Z item 1, UI R37-I4), an earlier fork release the running release lists, or an interrupted install | No verdict on the board; the check names what it found, then the pinned image is installed and checked again | — | The exposure question, for the sessions since the last passing check | "Benign image", naming its case | Each provoked |
| C8 | image check | (a): any other fixed bit not at its provisioned value (`KEY_INVALID` against the value the check sheet records, 07:15Z; `ROLLBACK_REQUIRED` set in any copy, 08:05Z item 1, 08:10Z), revision rows not equal to the reference for the id (§3b's byte comparison), or any other OTP row it cannot read (a row with only fixed bits, the lock rows of pages 1 and 2 among them, or a row outside §3b's set; C2 takes every row of the id's row set, the lock rows of the other pages included; 07:15Z; R24-M6, UI R37-M2) | Condemned | (iii) | By sub-id | Mismatch (iii) | A fixed and a revision row changed after provisioning; a `KEY_INVALID` other than the sheet's, for a default and an Advanced board; an unreadable lock row of page 1 here and one of page 0 at C2, in the CHIPID-only form, and the same with a slot-2 key condemned as (i); row 0x0c0 unreadable (R24-M7); `ROLLBACK_REQUIRED` set in one copy, and in all three, on a provisioned mimic: C8, (iii) (PLAN-R26-M7); last, a `FLASH_DEVINFO` value other than the reference (the burn leaves the board non-retail, so it runs after every other row) |
| C9 | image check | A payload still loaded (a `MNEMSYSW` container in the region before a secret session) | Not passed: write the wipe payload, then check again | — | None | "Payload still loaded" | Provoked; with C7 also applying, both shown, the pinned image installed and the wipe payload written before the check again (R24-M13) |
| C10 | image check, or a payload write or wipe (S5) | BOOTSEL not seen | Not passed: "check the button route and cable, then try again"; no seed, no plates (04:00Z); shown offline only, nothing recorded online | — | None | — (offline text "BOOTSEL not seen", not a pick; R25-M10) | Provoked |
| C11 | image check, or a step-6 payload write or wipe (S5), then online | BOOTSEL still not seen after the button route and cable steps | If the registry shows the CHIPID has taken seeds: Retired, cause "BOOTSEL", terminal (08:35Z item 2): never engraves, no seeds and no plates, no later check lifts it, with its own Retired text (the spec's); disposed of by destroying its whole control board, the RP2350 and the flash chip together (07:00Z item 4; 07:10Z item 3, which replaces 07:00Z's "flash chip"); otherwise not passed, state unchanged ("use another provisioned SeedHammer") (06:30Z; 06:55Z item D for the payload write, extended to the wipe, R23-M3) | — | When Retired: the exposure question, counted from its last passing check, or, with none, from its first session number's issue (A9; 08:15Z item 3) | "BOOTSEL still not seen", naming the engraver by the CHIPID and revision id from the check sheet with their check characters | Provoked on a board with and one without seeds, at a payload write and at a wipe, with A9's tests |
| C12 | image check | No `KEY_INVALID` value or dump hash on the check sheet yet, and the fixed bits a prefix of provisioning's writes short of the complete sequence, the empty prefix of a board never provisioned included (provisioning still in progress, or not yet started; R25-N9) | "Finish provisioning" (on the empty prefix, "Provision this SeedHammer"): not passed, nothing condemned, decided alone after C10 and C1; run provisioning, whose precheck resumes it, or starts it on a board never provisioned (P1); no seed, no plates, no code; nothing recorded online, the registry entry, if any, unchanged (07:40Z item 5; UI R37-M9; R25-N9, as the spec's R38 fold words it) | — | None | — (records nothing) | A prefix board checked with an empty sheet: refused, its flash and OTP untouched, then resumed by the precheck; a retail board with an empty sheet shown "Provision this SeedHammer" (R25-N9); a prefix board with a rogue key condemned at that precheck (P4), not here |

**Retail-mimic preparation** for rehearsal boards: a script, behind the same test-only
`rehearsal` build and run only on a CHIPID in the recorded rehearsal-board list, that
picks one recorded revision id, first refuses any board whose silicon revision (§3b's
token) is not that id's (A4 expected, *inferred* until H0 reads it), then writes that
id's revision rows from its record (the raw inputs H0 records with each id, §3b: slot
0's key hash, the board version and white-label rows, the other pages' locks), turns
secure boot on, and writes the retail fixed rows (slot 0's valid bit among them, and
page 0's write lock unless §3b's fallback applies), every redundant copy included, the
page locks written last so that no lock refuses a later row, with read-back; it reads
the board's full dump first and refuses a board whose rows outside §3b's set, page 0's
per-chip rows apart, differ from the chosen id's record where they cannot be written
(a set bit the record lacks), and writes them where they can, so the mimic's every
compared row matches the id's reference (R24-M9); slot 1 stays empty, as on a retail
unit, so S4's precheck accepts the board and S4's own key-burn row runs on it. S4 has a
**mimic profile**: it burns a rehearsal key into slot 1 in place of the fork key and
expects that key in the post-provisioning OTP check (on a mimic the rehearsal key stands
in for the fork key in the image check's fixed rows), so a mimic board can never pass
for a provisioned SeedHammer. Images it installs on a mimic are signed with the
rehearsal key; S4 states which rows need an image that boots under secure boot (the PD
boot row runs only on a SeedHammer whose revision id is recorded). The mimic profile
exists only behind a test-only cargo feature `rehearsal` of S4's provisioning crate
(`refugium-provision`) that no release build enables (A0d's feature-graph check covers
it for the online, Sitting and S7 release invocations), and even there it runs only on a
CHIPID in the recorded rehearsal-board list and refuses the fork key. The mimic profile
and the preparation script run only on 16 MB RP2350B boards at the chosen revision id's
silicon revision, A4 expected (the Pimoroni Pico Plus 2 W today; plain Pico Plus 2 stock
is A2) bought for rehearsal, their CHIPIDs recorded. The production profile has two
triggers (UI brainstorm rulings 2026-10-05 03:10Z and 03:25Z): (p1) The CHIPID read is
S4's first row; a CHIPID on the rehearsal-board list refuses the whole run there, before
any other row, the read-only precheck and image-check rows included: it is a rehearsal
board, not an engraver, so it gets no registry entry and no exposure question. (p2) The
rehearsal key hash in any key slot, slot 0 included, of a board whose CHIPID is not
listed is a key fault: rows P4 and C5, sub-id (i), whatever its revision id; nothing is
written. Sub-id (i) decides exposure by itself: this replaces 03:25Z's "condemned with
the exposure question", by 04:15Z's sub-id rule (UI brainstorm ruling 2026-10-05
06:30Z). The rehearsal-board list and the rehearsal key hash (a public key hash) are one
committed, reviewed file built into every Sitting build whatever its features, so the
production profile's gates never depend on `rehearsal`; every rehearsal board is
recorded before S7, and a board bought later is not used with a release image until a
Sitting release lists it.

Depends: E3a, E3b, S3, A7, A9, H0 (a revision id recorded for the development board the
real-board run uses, which is #2 if its id is recorded, otherwise #3, which then stops
being the reserve, otherwise the bought sealed unit below, never #1, which E3b has
written (R22-M8); its id comes normally by the two-unit rule among #1 to #3; if no two
of them match, a new sealed unit is bought as the second read, or Brian rules by a typed
message naming that board's CHIPID and the revision id, as for #4; UI brainstorm ruling
2026-10-05 06:30Z), A0d, §9 item 5, Brian. Done when: every row of the outcome table is
provoked by its test, rehearsed end to end on a retail-mimic board, and S4's rows equal
A7's menu ids (the A7 id column); the gates: the preparation script refused on a
recorded silicon revision (§3b's token) other than the chosen revision id's, on an
unlisted CHIPID, and on a row outside §3b's set (not a per-chip row) holding a bit the
id's record lacks (R24-M9), each before any write; the mimic profile refused on a CHIPID
not on the rehearsal list and with the fork key; A0d's check failing on a release
invocation with `rehearsal` turned on; a listed CHIPID refused at the CHIPID row with no
other row run (p1); an honestly provisioned mimic passing the image check; the full dump
read before and after step 4's PD boot byte-identical on the development board, and
before and after a secure boot of the rehearsal-signed image on a mimic (no PD supply
there; R25-M5), and the flash outside the installed image and the payload region read
before and after the same boot byte-identical too (the spec's R38-N8); a test that S4's
command log holds no `load -x` and no flash-update reboot (UI brainstorm ruling 2026-10-05 07:40Z, item 1; R24-I1); the Sitting
refusing step 2 and every OTP write until a provisioning number is typed, and the
closing code changing with the number typed (UI brainstorm ruling 2026-10-05 08:05Z,
item 2); the listing parser, on a
captured `otp dump` listing with an `XXXXXXXX` page and an `XXXXXXXX` row, reads both as
unreadable, never 0, and S4 never runs `otp dump --output` (R24-M7, R24-M12); the
release build's rehearsal-board list is non-empty, carries the rehearsal key hash, and
equals the committed file; the RP2350-E10 block location read in the dump after an
install on a mimic (§3a); the PD boot row proved on the development board above (a bare
board has no PD supply or display); then that board provisioned per §7's board table,
under Brian's typed go-ahead naming the CHIPID and each step (#4 under the release is
S7b's). Risk set (irreversible).

**S5. Payload writer and wipe.** Packs exactly the manifest (from A10), with the custody
check that needs no code first; writes in BOOTSEL, `picotool load --verify`, PD boot,
digest compare, then the wipe payload over the region, and the overwrite-failed custody
tick. "BOOTSEL not seen" at a payload write or wipe follows S4 rows C10 and C11: on a
board that has taken seeds, still not seen after the button route and cable steps, it is
Retired with the exposure question (UI brainstorm ruling 2026-10-05 06:55Z, item D; the
wipe, R23-M3). Depends: A6, A10, S4, F1. Each step-6 failure has the spec's next action
(UI §8 step 6; UI R37-M12): an engraver disconnect, jam or power loss spoils the plate,
which is destroyed and engraved again, with an image check (rows C6 and C7) before the
cycle is run again if custody was broken; a `picotool load --verify` mismatch is written
again once, and if it repeats, an image check (C6, C7) runs before any further write
(*default*). S5 writes a "payload write in progress" record to the sitting drive before
each payload or wipe write and clears it once that write ends (its digest compared, or
the wipe done), which U4's next-start text reads (RC28-M4). Done when: tested on the
emulator's reader and on a provisioned SeedHammer, including a refused 256-record
payload, an induced overwrite failure, and each step-6 failure's next action; the
record is set during a write, cleared after it, and left set by a write killed midway
(RC28-M4).

**S6. Sitting flows.** Seed sitting (with the fork), closing sitting runs and their
codes, holder sittings (`--seat-lines` for sealed or executor-mode heirs; a kit run and
`sc:` for open heirs and co-signers), other sittings (§4.6.6: load from plate, plate
re-check, policy, spending line, address check, restore spending wallet, whose
seed-P export reaches the online app as a step-3 export does, not through the result
channel), the hot child
on the fallback. S6 writes a "run in progress" record to the sitting drive when a flow starts, naming the flow and its open step, updates it as steps complete and clears it when the flow ends or is abandoned (the state "a sitting's work in progress" means for U4's next-start text; no earlier phase defined it; 09:45Z item 2; RC2-M4). Depends: S2, M0d, M0e (every closing sitting's parentage run; or §9 item 6's fallback), M0g, F2 to F5, A10. S6 also records each passing parentage run on the sitting drive, keyed by the record (parent letter, length, index, child fingerprint) with whether
the run was given `--hot-parent-fp`, and picks UI §4.6.4's mismatch text (step (1)'s own outcomes; step (2)'s pass-keyed texts) from the plan stick's passes and the drive's, in any session (UI §4.6.4; review UI-Q43-fold-review-r5 M-3). Done when: a flow stopped at an open step leaves the record naming it, and a finished or abandoned flow leaves none; on the M15 set, a later setup passing first and the minting setup then mismatching with seed P mistyped, two setups in one session, and two setups in two sessions each pick the "a pass exists" text, and step (1)'s
fingerprint refusal and its unknown-fingerprint key refusal each pick their own text
whatever the passes; S6 counts step (1)'s fingerprint retypes in the run's record on
the sitting drive and, after two with the user's confirmation, shows the pass-keyed
exit (UI §4.6.4), counting only passes given `--hot-parent-fp`, and returns its
verdict as a pick from UI §4.6.2's failure menu: tested with a pass given the field,
a pass without it, on the minting setup without one, and on a later setup without
one (the re-export's outcomes are online, A9); each closing and
holder run returns the A7 code that the online app's A9 recomputes, on the M15 set; each
other sitting has a test on the M15 set. Risk set.

**S7. Sitting release v1.** The Sitting image v1 ships: S1's configuration with U4's
real `mr-gui` built with `sitting`, reproduced by two builders, A0d's checks run on its
invocation, packed as S3's release file with the pinned F9b image. Depends: S3, U4, A0d,
F9b, E4b, H0 (#4's exact revision id recorded by §3b's rule, H0's route for #4; S7 is
not signed without it; UI brainstorm rulings 2026-10-05 04:30Z and 04:40Z), §9 item 4
(the release key's holder), O-10 (§9 item 1: the second builder, under addendum G-13a;
UI brainstorm ruling 2026-10-05 09:20Z, item 1; PLAN-R28-I1), Brian. **Irreversible**: signing it with the release key
needs Brian's typed go-ahead naming the release hash (S3's rule). Done when: two
builders meeting addendum G-13a (no shared Nix store, OS install or admin account; the
CI runner is not a builder) produce the same image hash, G-13's one-machine gate never
standing in for them here (09:20Z item 1); A0d's checks pass on S7's invocation; S1's
kernel-config test passes on this image; S3's refusal tests pass on this release; the
release boots on the target laptops and Orca speaks U4's screens on each; U0's per-OS
stick-writing commands equal the commands S3 publishes; #4's exact revision id is in
S7's signed reference data (UI brainstorm rulings 2026-10-05 04:30Z and 04:40Z); this
S7 release has its own offline source archive, built and checked the same way as
addendum G-10a's archive (made by the named release builder with its own
`ARCHIVE-SHA256SUMS`, every other builder passing G-10a's checks 1 to 5 on it before
signing), signed through its own `ATTESTATION-1` as G-10a's is, and mirrored by every
builder. It holds the Sitting image's full source closure: the nixpkgs pin and the
derivation sources, `mr-gui` and the Sitting crates at the signed commit, their vendored
Rust dependencies, and the static Nix G-10a uses; not the F9b firmware, which this
release pins and which has its own archive in the fork (F9b). Each re-sign (R2's
re-sign loop) is a new S7 release with its own archive. R1 does not have to come before
S7 (UI brainstorm rulings 2026-10-05 09:50Z, item 2, P-23 option (b), and 09:55Z). R2
rehearses with this release, and R4 publishes the last S7 release R2 passed (R2's
re-sign loop). Risk set (irreversible).

**S7b. Provision SeedHammer #4 under S7's release.** S4's provisioning and image check,
run from S7's release on SeedHammer #4 with E4b's key in slot 1 (UI brainstorm ruling
2026-10-05 04:15Z; Brian, decision card 2026-10-05 03:51Z). Depends: S7, E4b, H0 (#4's
revision id recorded in S7's reference data, which S7's Done-when checks), Brian.
**Irreversible**: Brian's typed go-ahead naming #4's CHIPID and each step. Done when:
the read-back matches the expected OTP state, the PD boot row passes, and the image
check passes under S7's release. Risk set (irreversible).

### Lane U0: guide content (before G)

**U0. Guide content and facts.** Every user-facing guide text the spec puts on the app:
the shopping list, Coldcard menu paths (BIP-85, explorer, USB off, Seed Vault), the
button route, stick-writing commands per OS, "never Import Codex32", the custody and
condemned texts, the accessibility statement. Each external fact carries its source in a
fact table and is checked against authoritative text (vendor docs, firmware changelogs)
by a separate review lens. Depends: H0 for the hardware rows. Done when: a test finds
every guide string the spec quotes, verbatim; the fact review is at 0 Critical / 0
Important. Screens U3 to U6 and the release (R1, R2) depend on it; a firmware bump (risk
10) re-runs its fact check.

### Gate G: the GUI framework

Brian decides the framework from the framework thread's report: the Slint spike's look
(done) and its reproducible build on Linux and Windows (done), against the
fallbacks (iced, Tauri). Also the Slint licence choice (decided, below). Only U1 to U6 waits on G (and
S1's accessibility re-check; A0's toolchain is fixed at Rust 1.92.0, addendum G-10).
Lanes H, M, E, F, A, S and U0 do not. Done when: Brian's choice and licence are recorded
here and the framework's reproducible build passes on Linux and Windows (tier 1).
Recorded: Slint (Brian,
2026-10-05 03:41 UTC; addendum `design/SPEC_framework_slint.md`). Linux and Windows
pass. Decided by Brian, 2026-10-05 11:00Z, in the framework thread: macOS is cross-built
on Linux (addendum O-1); the Slint royalty-free licence 2.0, with the "Made with Slint"
attribution badge (addendum O-5); an Apple Silicon Mac is available occasionally for
testing, so the arm64 start stays in R1 (addendum O-2, G-17). **macOS is tier 2**
(Brian, 2026-10-05 13:51Z, "Let's put Mac as a tier 2 build priority"; addendum draft
30, refugium-wallet PR 10): Linux and Windows are tier 1 and gate every milestone;
macOS never blocks a tier 1 milestone. So gate G is met (Linux and Windows pass, the
licence is decided), and addendum G-14 (two matching macOS builds, plus a start on the
2017 Mac) gates only the first release that carries macOS (addendum P-3; §9 item 1).

### Lane U: screens (framework-neutral here; made concrete after G)

Each screen renders lane A's models and holds no rule of its own; a rule found missing
goes back to lane A or M first.
- **U1.** Shell: theme tokens (UI §5), navigation (§6), profiles and networks (§4.2),
  the secret-field widget (zeroizing buffer from A5, capture exclusion, masking,
  spellcheck and IME off; in the accessibility tree by its role and a label such as
  "Passphrase, hidden", its length and its value exposed only after the opt-in, addendum
  P-14 as amended by the UI brainstorm ruling 2026-10-05 09:20Z, item 4), also used for the profile passphrase and the RPC password, though they are not
  secrets in the spec's sense (addendum P-12), the crash and start-failure texts of the
  UI spec (owner's copy, addendum P-16: no log file, diagnostics to the terminal only on
  request, a crash text that never says what did or did not happen), the guard on ordinary
  fields (refuse and clear 6+ BIP-39 words or `ms1`, clear the clipboard after a paste;
  M0f), the BOOTSEL warning (A8), accessibility rules (§5.5, §10.1), the testnet profile's chain label and, for a Core 26 or 27 node, the spec's testnet3 text, both from A1 (RC2-M2). Depends: G, A5,
    A8, M0f, A1. Done when, beyond the per-screen checks below: a testnet profile bound to `testnet4` shows that chain label, and one bound to `test` on a Core 26 or 27 fixture shows the testnet3 text verbatim (UI §4.2 "Which chain 'Testnet' is"; RC2-M2); typed secret text lives in
  A5's locked arena and is zeroed on drop (the arena inspected after drop); the test
  "typed secret text never enters a toolkit string" is replaced by the stated residual
  of UI §10.1 (Brian's decision, 2026-10-05 10:35Z, accepting addendum P-13; O-11
  closed), since each keystroke passes through winit's and Slint's unwiped
  `KeyEvent.text` (addendum §3): U1 runs addendum §3's memory scan, failing on the full
  secret or a run of two or more words and reporting single-keystroke residues (UI
  brainstorm ruling 2026-10-05 09:20Z, item 6; PLAN-R28-M5); a per-OS assertion that the capture-exclusion call was made,
  and a screenshot check of the "what holds on this system" text; secret fields set the
  IME and spellcheck hints off; the profile passphrase and RPC password fields are the
  secret widget (P-12); a provoked crash and a provoked start failure show the spec's
  texts verbatim, with no log file written (P-16), on the online build and on the
  Sitting configuration, through the message-only child (addendum G-4; PLAN-R28-M4); a side-by-side comparison of the
  shell with the approved mockup, signed off by Brian (addendum P-11).
- **U2.** Dashboard (§7), epoch horizon, D-items, Receive with hand-out refusals and
  their ways out, spending wallet send, and the next-start text when A4's
  pending-broadcast record is present, the txid looked up on the node before any offer
  to send again (addendum P-21). Depends: G, U1, A2, A4. Done when, beyond the
  per-screen checks: with a pending-broadcast record present, the next start shows the
  spec's next-start text verbatim (UI §10.3) and offers no send before the txid's
  lookup on the node has answered (PLAN-R28-M4).
- **U3.** Create wizard steps 1 to 9, rendering A9's gates, verdicts and texts, and at
  the online app's next start, while a setup has a plate not marked "engraving completed" (A9's per-plate record, kept in A2's store; the mark is the online app's step-6 record, UI §8 step 6; RC2-M3), the spec's §10.3
  plate guidance (RC28-M4). Depends: G, U1, A9, A10, A11 (kit sheets at steps 5 and 6),
  A3b, H0, U0, M0e (or §9 item 6's fallback). Done when, beyond the per-screen checks:
  the online app restarted with a plate not marked "engraving completed" shows that
  guidance verbatim, and with none, shows none (RC28-M4).
- **U4.** Sitting-mode screens (in S1's image), with S1's accessibility re-check: Orca
  speaks each screen on the target laptops with the chosen framework; and the sitting's
  next-start text (UI §10.3, addendum P-16): when the sitting drive shows work in
  progress at start, it says to follow the resume rules (UI §4.6.3, §4.6.5) and the wipe
  rule (UI §4.4), and to treat a plate not shown as "engraving completed" as UI §8 step
  6, §8.2 and §4.6.3 "Resume" direct (the spec's §10.3 wording after the owner's edit of
  the P-16 copy, UI brainstorm ruling 2026-10-05 09:20Z, item 5), read from the sitting
    drive's state as S6 keeps it (its run-in-progress record, below) and S2's sitting drive holds it (RC2-M4) and from S5's payload-write record; the sitting
  drive holds no "engraving completed" mark (that is the online app's, U3), so U4 shows
  the guidance whenever the drive shows a sitting's work in progress (PLAN-R28-M4;
  RC28-M4). Depends: G, U1, S2, S4, S5, S6, U0. Done
  when, beyond the per-screen checks: a sitting drive left with S5's payload-write
  record set, and one with S6's run-in-progress record holding an open step and no payload-write record, each show
  the spec's next-start text verbatim at the next start, and a clean drive shows none
  (PLAN-R28-M4; RC28-M4).
- **U5.** Recovery manual pages (M0g `manual_commands`), reminders and calendar export
  (A11), printed pages (A11), the composed kit-note line offered for printing after
  "consent now". Depends: G, U1, A11, M0g, U0.
- **U6.** Open a setup from its plates (M0g), a new setup from the existing bundle
  (§12; A9's model), several setups, the compromise flow (§7; M0g, A2). Depends: G,
  U1, A2, A4, A9, M0g, U0.
Done when, per screen: behaviour tests headless (the framework's testing backend);
screenshot checks against the mockup tokens; an automated contrast check (text
4.5:1, controls 3:1); a minimum-target assertion (44 px); a keyboard-only traversal
test with the focus ring visible; an accessibility-tree dump where every icon-only
control has a name and a secret widget shows its role and label but no value by
default, the label "Passphrase, hidden" (or its field's equivalent) with no length,
its length and value only after the opt-in (addendum P-14 as amended by the UI
brainstorm ruling 2026-10-05 09:20Z, item 4), and a secret display (words or an ms1
string shown, not typed: the hot child's words, a seed loaded from its plate) shows its
role and a label such as "Word 3, hidden", with no word count, the count and the words
only after the opt-in (the spec's §10.1 after its R41-M1; UI brainstorm ruling
2026-10-05 09:30Z, item 2; RC28-M5).

### Lane R: release

- **R1. Release builds.** Reproducible builds for Linux (tarball, AppImage, .deb with
  udev rules; D3 per §9 item 11) and Windows. v1.0 ships without macOS (Brian,
  decision card 2026-10-05 13:52Z, "Ship without"; addendum O-13); macOS (tier 2)
  joins the first release after G-14 and G-17 pass. On A0's architectures (*default*,
  pending Brian, addendum O-8), multi-builder SHA256SUMS (RECOMMENDATION.md), G-10a's
  offline source archive with its `ARCHIVE-SHA256SUMS`, made by the named release
  builder (O-10), and the manifest `ATTESTATION-1` (the release tag and the sha256 of
  `SHA256SUMS` and of `ARCHIVE-SHA256SUMS`), each signer making one detached signature
  over `ATTESTATION-1` and over nothing else, since a signature over either file alone
  is not a valid attestation (addendum G-10a; PLAN-R28-M10), the tip anchor refreshed
  (`mr-gui-tip-anchor-refresh`). Depends: U1 to U6, U0, A0, §9 item 4, A0d, O-10 (§9
  item 1: the second builder and the named release builder, under addendum G-13a; UI
  brainstorm ruling 2026-10-05 09:20Z, item 1; PLAN-R28-I1), Brian.
  **Irreversible**: signing `ATTESTATION-1` (the detached signatures) and the artifacts'
  platform signatures (Apple Developer ID and notarization, Windows certificate;
  RC28-N6) needs Brian's typed go-ahead
  naming the artifact hashes. Done when: two builders match on every unsigned artifact;
  signatures verify; A0's codec check, A0d's D13 checks and U0's verbatim-string test
  pass on the release invocation; the shipped tip anchor's height is within a stated
  number of blocks of the tip at release; the builders meet addendum
  G-13a (no shared Nix store, OS install or admin account; the CI runner is not a
  builder; for the wallet's packages three machines, the runner among them: addendum
  G-13a's ruling of 2026-12-27; before signing, each checks the named release builder's archive as G-10a
  sets out); every signer other than the release builder passes G-10a's checks 1 to 5
  ("What every other builder checks before signing") before signing, and every
  signature is over `ATTESTATION-1`; CI's pre-signing rebuild of the unsigned release
  candidate (G-10a's pre-signing mode) passes (PLAN-R28-M10); addendum
  G-17's real-window tests pass on every listed platform; one builder has rebuilt the
  toolchain from source (addendum O-4) before v1.0.1; the .deb's udev rules match no
  `2e8a` id (addendum G-16) (addendum P-7; its Jade clause is not folded, since Jade is
  not in v1 at all, §9 item 3).
- **R2. Signet rehearsal (v1.0.0).** Depends: R1, S7, S4, S5, S6, F9b, E3b, U0, U3 to
  U6, M0e (or the fallback), S7b (SeedHammer #4 provisioned under E4b's key), Brian
  (bench time; R13-N1). A written checklist, split into agent steps (journeys over the
  app) and Brian's hands-on steps (signers, engraver), each with the M15 seeds on
  Coldcard, the engraver being SeedHammer #4 provisioned with E4b's new key under S7's
  release (S7b; §7 board table; Brian, decision card 2026-10-05 03:51Z). #4 runs only
  the passing path and non-destructive refusals; condemned step-7 outcomes and every
  other destructive failure row run on a mimic under a `rehearsal` test build, or on the
  emulator, as the image-check rows do, never under S7's release and never on #4, so no
  condemned verdict is recorded against #4's CHIPID (UI brainstorm rulings 2026-10-05
  04:15Z and 04:30Z); those verdicts are recorded against the mimic's CHIPID in a
  separate signet profile of the online app, with no test feature (the online app has
  none: owner read M12), and never touch #4's registry entry, which lives in R2's own
  profile (R13-N6). **Re-sign loop** (owner read M9): if an R2 finding needs a new fork
  or Sitting release, the fix goes through F9b (a fork fix) and S7 again, a new S7
  release with a higher release version, signed under Brian's typed go-ahead naming its
  hash (S3's rule), so the older one is a rollback the offline check refuses; #4 is
  re-imaged under it through the accepted-earlier-releases list (no OTP write: no host
  write, and the fork release carries no OTP rollback version, F9b; UI brainstorm ruling
  2026-10-05 07:40Z, item 1), and R2
  re-runs the checklist rows the fix touches. The checklist:
  - Create on `3of5-2heirs` and on `owner-heir`, end to end;
  - every step-7 failure branch provoked once (destructive ones on a mimic under a
    `rehearsal` test build, or on the emulator); the image-check failure rows on a
    retail-mimic board (a 16 MB RP2350B at the chosen recorded revision id's silicon revision, A4
    expected, *inferred* until H0 reads it, after the retail-mimic preparation)
    under a `rehearsal` test build, since S7's release has no mimic profile and
    refuses listed CHIPIDs, or on the emulator;
  - a holder sitting for a sealed heir (`--seat-lines`) and for an open holder (`sc:`);
  - a second setup from the existing bundle (shared hot child, plate-only load);
  - the compromise flow (0) to (4), with real sweeps by signers;
  - an edit after engraving through `plates_to_destroy`, and an Abandon;
  - a closing sitting resumed across two sessions;
  - an engraving queue cut into two payloads, with an induced wipe failure;
  - a hand-out refusal of each kind (reorder, short window, missing stored consent),
    provoked on a regtest copy of the set where signet's horizon is too long; a setup
    opened from its plates with its consents typed from the kit notes; and a restore
    answered "lines lost", then a missing-`--lockup-slot` refusal handled by "consent
    now" with its kit-note line printed;
  - an address-check sitting for a moved member and a restore-spending-wallet sitting
    (§4.6.6); the Recovery manual pages and calendar export printed for one setup;
  - Open from plates on a clean computer; a spending-wallet send;
  - the SeedHammer engraving on its own USB-PD supply once its payload is written: the
    Sitting app and the online app each killed while #4 engraves a plate, the engraving
    completing undisturbed, so an app crash cannot interrupt an engraving (the spec's
    §10.3 device claim, to be verified here; UI brainstorm ruling 2026-10-05 09:30Z,
    item 1; RC28-M3).
  SeedHammer per §7's board table: R2 writes no OTP on #4 (S7b did), and mimic burns fall
  under §9 item 5 (R12-M3). Done when:
  every checklist row passes, with result codes recorded; if the PD-supply row finds
  that a crash can interrupt an engraving, "or an engraving" goes back into the spec's
  §10.3 crash copy ("both are false after a broadcast, or during a payload write or an
  engraving"), its PD-supply sentence is withdrawn, and U1's and U4's verbatim texts
  follow (09:30Z, item 1).
- **R3. Mainnet rehearsal.** Brian's typed go-ahead, with seed provenance, the maximum
  amount and the sweep at the end decided by him (§9 item 7); seeds made fresh on his
  signers for this rehearsal, never the M15 seeds; the engraver is a new SeedHammer
  under S7's release (#4, §7 board table), never #1 to #3. Depends: R2, S7b. Done when: the
  checklist's mainnet rows pass and the funds are swept.
- **R4. Publish v1.0.1.** Brian's typed go-ahead naming the release. Publishes R1's
  app artifacts and S7's Sitting release together. The offline source archive of
  addendum G-10a that R1 made, S7's own archive and F9b's archive in the fork (09:50Z,
  item 2) are each mirrored by every builder; published with the first
  public release (O-12) (addendum P-8 as narrowed by the UI brainstorm ruling 2026-10-05
  09:20Z, item 2; PLAN-R28-I2), so that UI D2's "anyone can rebuild" still holds once
  third-party hosts drift; whether v1.0.1 is that release, and so when the archive, the
  signatures and the attestations become public, is addendum O-12, open (§9 item 1),
  and R4 does not decide it. Depends: R3, S7. Done when: the published hashes equal
  R1's and S7's two-builder hashes, and R1's archive, the archive of the S7 release
  published and F9b's archive in the fork are each mirrored by every builder; published
  with the first public release (O-12) (UI brainstorm ruling 2026-10-05 09:50Z, item 2).

### Lane D23: UI draft 23's round, create, restore and send on signet (draft 10, slim; on UI spec draft 24)

**What this lane is.** The build of UI spec draft 24 (refugium-wallet PR 22, main
b11fae88), which re-wrote draft 23's round under Brian's rulings S1 (no background
watching), S2 (an automatic rescan on any doubt) and S3 (one setup per session) of
2026-10-19: Create steps 1 to 5 on `api::create` (UI §8.3, §8.4), the node connection
(§4.2.1), Restore from plates to a watch-only wallet (§12.1), Balance and Receive
(§12.2) and an unsigned PSBT (§12.3), on one in-memory Signet profile. It is a
**slim plan** (Brian, 2026-10-19, the slim-plan trial): the spec holds every
decision, text, refusal and test case; this lane holds only order, tests, gates and
commit shapes. Where this lane and the spec disagree, the spec wins and this lane is
the defect. Draft 24 folded every erratum of draft 23 (D23-E0 to D23-E13, the plan's
rulings that changed spec text) into its body text and keeps no errata, so no ruling
of this lane binds over the spec any more; the rulings that decide points draft 24
leaves open are in "D23 rulings", each marked whether it stands or draft 24
superseded it. The spec is frozen at draft 24: a plan need against its text is a STOP,
not an erratum. The two exceptions are errata D24-E1 (Brian's ruling MR-1) and D24-E2
(his ruling MR-3), "D23 rulings", each marked in the spec's text by its id; the spec,
with them, binds. Draft 10 of this plan is the re-fold onto draft 24 (record
`design/agent-reports/gui-plan-d24-refold.md`); the rows draft 24 removed are listed
in "D23 rows removed by draft 24". Drafts 1 to 8's phases above are unchanged; this
lane does not build any of them, and where it overlaps one (plan A1, plan A4, plan U1,
plan U3, plan U6) the spec's "Where this differs from plan A1/A4" paragraphs (§4.2.1)
bind this round.

**Starts from.** refugium-wallet main b11fae88 (UI spec draft 24 merged, PR 22; the
plan branch's spec equals it but for errata D24-E1 and D24-E2: `git diff b11fae88 --
design/SPEC_ui_refugium_wallet.md` shows only their lines after this plan's merge of
main); UI spec draft 24 at b11fae88 (reviewed r1
and r2, 0 C / 0 I at r2; open Minors in `design/FOLLOWUPS.md`, dispositions below);
mnemonic-refugium master 922027fe (PR 104, the codec API);
`design/SPEC_mr_codec_api.md` at 922027fe, identical to 94757414's (`git diff 94757414
922027fe -- design/SPEC_mr_codec_api.md` is empty, run by this plan's author).

**Who builds it.** One Opus implementer, in a git worktree off `/tmp`, test-first,
under "Implementer protocol" below. Brian ruled PMD-1 to PMD-7 on 2026-10-19 (rulings,
below); the build follows those that stand.

#### D23 crates and seams (fixed here, not by the implementer)

| Crate | New? | Holds | Depends on |
|---|---|---|---|
| `refugium-node` | new, GUI-free, lane A lint rules (`unwrap_used`, `expect_used` denied outside tests) | the HTTP/1.1 JSON-RPC 1.0 client on `std::net::TcpStream` (no `jsonrpc` or `corepc` crate: the spec needs a 1.0 envelope, body-first classification at any HTTP status, a 10-second connect timeout and no read timeout, §4.2.1), the cookie (read once by a Connect at check 1; read again and compared before every request of every other job, rows R12 and R13) and its default paths, the Connect (checks 1 to 9, Node not reachable with reasons U1 to U7, Node error), the "Replies after Connect" classifier (rows R1 to R4, R6, R8 to R14), the node states (rows N1 to N7 and Not connected), the job lock (one Core job at a time, the seven jobs of the jobs table and their lines), "Which values a job uses", the session tip and the signet challenge line, and a `Core` trait (one method per RPC the round calls) with the HTTP client and a scripted fake (`refugium_node::fake::ScriptedCore`, compiled only with `debug_assertions`) as its two implementations. It has no timer of any kind (ruling S1) | `serde_json` (already in the graph) |
| `refugium-view` | existing | the pure models: the "What mr printed" panel and its legends, field acceptance (seed rule, whitespace), Create steps 1 to 5, Restore steps 1 to 6 with the table "Step 6's run state" as a pure state machine fed events, with the session facts ("the session's setup", "scanned"), the elapsed-time display's lines from two clock values it is given, Balance, Receive and Send, each sequence over `&dyn refugium_node::Core`. It has no timer and reads no clock itself | `mr-codec` (pinned), `refugium-node` |
| `mr-gui` | existing | the Slint screens, the worker threads (`mr_codec::par::STACK_BYTES` of stack for every `api` call), the clipboard (`arboard` at the version already in `Cargo.lock`), the close question, and the two local timers the spec gives: the elapsed-time display's once-a-minute redraw (§12.1, ruling MD24-2) and the clipboard's 60-second clear (§12.2 Copy), both `slint::Timer`s in `crates/mr-gui/src/round_timers.rs` (D23-5 and D23-6 write them there; D23-8's `round_no_call_on_mock_time` scans for timers anywhere else); neither makes a Core call; and the monotonic clock seam ("Test seams", *Clocks*) | `refugium-view`, `refugium-node` |

Amounts from Core are read from the JSON number's text (serde_json's `raw_value`
feature, which is additive and changes nothing mr-codec parses), never through
`f64` (UI §12.2 "Amounts are whole satoshis"). The PSBT's base64 is decoded with the
`base64` crate at the version already in `Cargo.lock`. No crate new to the graph is
added; `scripts/codec-check.sh`, `scripts/deny.sh` and `scripts/check-unwrap-deny.sh`
must pass unchanged in behaviour (the unwrap script learns `refugium-node`).

**Test seams** (fixed here; plan review r3 build I-1). Nothing in a test reaches a real
node, a real cookie file or the network by accident:

- *The node.* `mr-gui` takes its node as a factory, a `Box<dyn Fn(&NodeValues) ->
  Box<dyn refugium_node::Core + Send>>` (`NodeValues`: the port and cookie path a job
  uses, "Which values a job uses"), passed to `shell::install` as a new parameter,
  with the monotonic clock (*Clocks*, below) as a second new parameter beside it.
  The real child (`child.rs`) passes the HTTP client's factory and makes the start-up
  try (§4.2.1 row N1, "At start, Refugium runs one Connect with the defaults") right
  after install, in a function `start_up_connect` the tests call. `shell::install`
  itself makes no call. Every in-process test and the screenshot harness pass a
  factory of `refugium_node::fake::ScriptedCore`. The existing tests and the
  `shell-start` goldens get a ScriptedCore that answers no call and run no start-up
  try, so the start screen shows and the status bar's node state is "Not connected"
  (§4.2.1: before the first Connect has ended). `xvfb_round_restore_window` (D23-8)
  launches the binary with the debug-only hook `REFUGIUM_TEST_HOOK=scripted-core-restore-set`
  (compiled only with debug assertions, like every hook in `src/test_hooks.rs`): the
  hook installs a ScriptedCore that serves checks 1 to 9, a Check, step 6 and a Balance
  read for the restore set, so the window walks Restore to Watching, then opens Balance
  and Send.
- *The node's HTTP.* `refugium-node`'s own tests use a fake HTTP server
  (`crates/refugium-node/tests/support/fake_http.rs`, scripted status and body per
  request, recording each request it receives) and a temporary cookie file.
- *Clocks.* Check 7 and row R14 compare the tip's `time` with this computer's clock:
  `refugium-node` takes a wall-clock value (seconds since 1970) from a `Clock` it is
  given; tests pass a fake. The elapsed-time display's model takes two monotonic
  clock values, the run's first long call's and now's (plan review r1 tests I-1: the
  Slint testing backend's mock time does not move `std::time::Instant`, so a redraw
  that reads `Instant` cannot be tested). `mr-gui` reads both from a `MonotonicClock`
  it is given (a trait in `mr-gui`, one method giving the time since a fixed start
  as a `std::time::Duration`), passed to `shell::install` from D23-2 with the node
  factory (D23-2's RED commit passes the production clock, which reads
  `std::time::Instant`, in every existing call); its tests pass a test clock they
  advance by hand. `elapsed_display_redraw_no_call` (D23-5) advances that test clock
  by 61 seconds first and then the Slint testing backend's mock time
  (`i_slint_backend_testing::mock_elapsed_time`) by the same 61 seconds, the mock time
  firing the once-a-minute redraw timer. The clipboard's 60-second clear uses the same
  mock time.
- *Default paths.* The cookie default's resolver takes the OS, the environment's
  directories and a file-or-directory-exists check as arguments, so all three OSes'
  cases run on Linux.

Test conventions: one test function per row below, named exactly as the row's name
(a bare function name; this repo has no `tests/all.rs`, so each `tests/<file>.rs` is
its own nextest binary named `<file>`, and the test's nextest name is the function
name); GUI-free tests in the named crate's `tests/<file>.rs`; screen tests in
`crates/mr-gui/tests/` on the existing Slint testing backend. Each table's heading
names its file; a row naming another file in parentheses is in that file. A row's
**Catches** cell names the wrong implementation its values are chosen to fail on
(author-brief rule); every row new or changed in plan draft 10 has one, and
`scripts/plan-d23-mutants.py` runs that wrong implementation against the row's values
and shows the row failing (`scripts/plan-gate-d23.sh` part 4). Rows unchanged since
draft 9 keep an empty Catches cell. Fixtures
are the signet test wallets only (bacon, flag, gas, slice, summer, they, zebra), with
the values of the API spec §8.2 and §8.3 (`REC0`, `REC1`, `CARD`, `PLATE0`, `PLATE1`,
`SC0`, `SC1`, the tip 324,700 / 1,790,985,704). A record of a test wallet at another
path is derived as `m15_offline.rs`'s `record` does (mnemonic-refugium 922027fe,
`crates/mr-cli/tests/m15_offline.rs`: the word's 24-word seed, no passphrase,
`xpub_at(m/270028'/1'/<p>')` on Signet, `@<j>=[<fp>/270028h/1h/<p>h]<tpub>`) and
committed as a constant beside the derivation's description; `scripts/plan-gate-d23.sh`
derives the ones this lane names and runs mr on them.

Regtest rows are `#[ignore]`d and live in their own test targets, each declared in its
crate's `Cargo.toml` as `[[test]] name = "<file>"` with `required-features =
["test-regtest"]` (`refugium-node`: `regtest_node`; `refugium-view`: `regtest_restore`,
`regtest_balance`, `regtest_send`). `refugium-node`'s feature `test-regtest` holds
PMD-1's Regtest constructor; `refugium-view`'s feature `test-regtest =
["refugium-node/test-regtest"]` forwards it. No `Cargo.toml` enables either feature,
dev-dependencies included: only `scripts/regtest.sh` does, on its command line.
`scripts/regtest.sh <core-bin-dir>` is written in D23-2 exactly as below (run from
the repo root inside `nix develop .#`; `scripts/plan-gate-d23.sh` extracts this block
and runs it on stub `refugium-node` and `refugium-view` crates, with a passing row, a
failing row, a wrong count and a wrong Core). It (1) reads the first line of
`<core-bin-dir>/bitcoind -version`: `v31.1.0` gives `RW_CORE_VERSION=310100`,
`v26.0.0` gives `260000`, anything else (or no `bitcoind`) fails with "regtest:
<path>: not Core 31.1.0 or 26.0.0"; (2) exports `RW_BITCOIN_BIN`,
`RW_REQUIRE_BITCOIND=1` (a missing Core fails the row rather than skips it) and
`RW_CORE_VERSION`; (3) runs nextest on the regtest targets (only they have
`#[ignore]`d tests in these two packages; the xvfb rows are in `mr-gui`, not
selected), its output in `target/regtest-<version>.log`; (4) fails when nextest exits
non-zero (printing each `FAIL` line), and otherwise reads nextest's final `Summary [
… ] <n> tests run: <p> passed` line and fails unless `<n>` and `<p>` both equal the
expected count; only then it prints "regtest: Core <version>: <p> of <expected> rows
passed". `EXPECT_310100` and `EXPECT_260000` are the counts of the regtest rows
written so far, set by the GREEN commit of each phase that adds regtest rows: D23-2 2
and 1; D23-5 8 and 2; D23-6 10 and 2; D23-7 13 and 2 (on 26.0:
`regtest_core26_checks_pass` and `regtest_restore_fresh_watching`; on 31.1, every
other regtest row). Only those two lines change after D23-2.

```bash
#!/usr/bin/env bash
# scripts/regtest.sh <core-bin-dir>: the regtest rows on one Bitcoin Core (plan lane D23).
set -uo pipefail
EXPECT_310100=2
EXPECT_260000=1
dir=${1:?usage: scripts/regtest.sh <core-bin-dir>}
first=$("$dir/bitcoind" -version 2> /dev/null | head -n 1)
case $first in
  *v31.1.0*) v=310100; expect=$EXPECT_310100
             FILTER='test(/^regtest_/) - test(=regtest_core26_checks_pass)' ;;
  *v26.0.0*) v=260000; expect=$EXPECT_260000
             FILTER='test(=regtest_core26_checks_pass) | test(=regtest_restore_fresh_watching)' ;;
  *) echo "regtest: $dir: not Core 31.1.0 or 26.0.0"; exit 1 ;;
esac
export RW_BITCOIN_BIN=$dir RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=$v
mkdir -p target
log=target/regtest-$v.log
cargo nextest run --locked -p refugium-node -p refugium-view \
  --features refugium-node/test-regtest,refugium-view/test-regtest \
  --run-ignored only --no-fail-fast --no-tests=fail -E "$FILTER" > "$log" 2>&1
status=$?
if [ "$status" != 0 ]; then
  grep -E '^ +FAIL ' "$log" | sed 's/^ */regtest: /' | sort -u
  echo "regtest: Core $v: nextest exited $status (log: $log)"
  exit 1
fi
summary=$(grep -E '^ +Summary \[' "$log" | tail -n 1)
n=; p=
if [[ $summary =~ \]\ +([0-9]+)\ tests?\ run:\ ([0-9]+)\ passed ]]; then
  n=${BASH_REMATCH[1]}; p=${BASH_REMATCH[2]}
fi
if [ "$n" != "$expect" ] || [ "$p" != "$expect" ]; then
  echo "regtest: Core $v: ${n:-no} rows run, ${p:-no} passed, expected $expect (log: $log)"
  exit 1
fi
echo "regtest: Core $v: $p of $expect rows passed"
```

`regtest_core31_checks_pass` and `regtest_core26_checks_pass` each assert that
`getnetworkinfo`'s `version` equals `RW_CORE_VERSION` and the version their name
gives, so each fails on the other Core.

**Existing tests and goldens** (ruling R4, Brian 2026-10-19, "D23 rulings"). The
stand-ins stay: the stand-in dashboard, its sidebar, the stand-in wizard (plan U3) and
the stand-in "Open a setup from its plates" flow stay buildable and reachable through
the existing test hooks, which are `shell::install(&app, fixtures::profiles())`, the
window's `invoke_open_profile(<i>)` (`AppView::select_profile`; `fixtures::profiles()`
order: 0 Family vault, 1 Signet rehearsal, 2 Testnet practice, 3 Old testnet, 4
Regtest lab), `ShellBridge`'s `invoke_navigate(<route>)`, `wizard::load` and
`wizard::with_model`, and the screenshot harness's shots (`screenshot.rs`,
`dashboard.rs`'s `states()`, `wizard::SHOTS`). The round's screens are new routes
beside them. From **D23-2**, `shell::install` takes the node factory and the
monotonic clock ("Test seams"); every existing call of it (the tests' and the
screenshot harness's) passes a ScriptedCore that answers no call and the production
clock, in D23-2's RED commit, with no other change to the test. The start screen changes in **D23-2**: from then on it shows PMD-6's
form whatever profiles `shell::install` is given (§6 "This round": no profile picker
and no lost-computer report), with "Connect to your node" (opens the Node screen) and
"Open a setup from its plates" (the stand-in flow until D23-4, where it opens
Restore); D23-3 adds "Create a setup" (the round's Create). A test that reaches a
stand-in by a start-screen button is re-pointed to the hook in the RED commit of
D23-2, its assertions unchanged. A test whose assertion contradicts this round's spec
or a D23 ruling is rewritten, in the RED commit of the phase that changes the
behaviour, to the spec's assertion, and the phase's close commit lists it with its old
and new assertion. A test is deleted only when a named D23 row replaces it, and the
close commit names the row (none is planned). Goldens: only goldens that changed are
re-blessed (`REFUGIUM_UPDATE_GOLDENS=1`), in their own commit `test(D23-<n>): re-bless
goldens` whose message lists each changed or removed golden and the change that moved
it; the phase's whole-diff review opens each changed PNG.

The inventory below lists every existing test file and golden that pins behaviour D23
changes, found by `grep -rlE 'shell::install|AppView::new|fixtures::(profiles|wizard)|Route::(Start|CreateWizard|OpenFromPlates|ReportCompromise)|Open profile |Open a setup from its plates|Report a lost|New setup|mr_file\('
crates/*/tests --include='*.rs'`, the same pattern over the text after the
`#[cfg(test)]` line of each `crates/*/src/**/*.rs`, and `git ls-files
'crates/mr-gui/tests/goldens/*.png'` (each golden at `@1x`, `@1.5x` and `@2x`).
`scripts/plan-gate-d23.sh` re-runs the three and fails when a hit is missing here.

| File or golden | Tests | Disposition | Phase |
|---|---|---|---|
| `crates/mr-gui/tests/behaviour.rs` | 11 | rewrite `start_screen_lists_every_profile` to PMD-6's start screen ("Connect to your node" and "Open a setup from its plates"; no "Open profile …" button and no "Report a lost or compromised Refugium computer"), and add "Create a setup" to it in D23-3; re-point every "Open profile …" press to `invoke_open_profile(<i>)` and `start_flows_show_no_profile_chrome`'s "Report a lost…" press to `invoke_navigate(Route::ReportCompromise)`; in D23-4 rewrite `start_actions_need_no_profile` to "Open a setup from its plates" opening Restore (§12.1), and re-point `start_flows_show_no_profile_chrome`'s stand-in checks to `invoke_navigate(Route::OpenFromPlates)`; `navigation_without_a_profile_is_refused_by_the_model` kept | D23-2, D23-3, D23-4 |
| `crates/mr-gui/tests/keyboard.rs` | 1 | rewrite `keyboard_only_from_start_to_a_screen`'s start part: the traversal reaches the start screen's buttons (two in D23-2, three from D23-3), and Return on "Connect to your node" opens the Node screen; then `invoke_open_profile(0)` and its stand-in shell part unchanged | D23-2, D23-3 |
| `crates/mr-gui/tests/dashboard_behaviour.rs` | 13 | re-point `open()`: the five `Open profile …` constants become the profiles' indices, opened with `invoke_open_profile(<i>)` | D23-2 |
| `crates/mr-gui/tests/scroll.rs` | 5 | re-point `app_on`'s profile press to `invoke_open_profile(0)` | D23-2 |
| `crates/mr-gui/tests/wizard_keyboard.rs` | 3 | re-point `open()`: its `tab_to` the profile and Return become `invoke_open_profile(0)`; the tab to "New setup" stays | D23-2 |
| `crates/mr-gui/tests/wizard_behaviour.rs` | 18 | re-point `app()` (index 0) and `next_start_guidance_on_the_profile_that_stores_it` (index 2); the stand-in wizard's assertions, steps 6 to 9 and its Mint included, kept | D23-2 |
| `crates/mr-gui/tests/accessibility.rs` | 1 | kept: it runs over the shell's shots, so from D23-2 its `shell-start` shots check PMD-6's start screen by the same rules | none |
| `crates/mr-gui/tests/dashboard_accessibility.rs` | 2 | kept (the harness's `states()`) | none |
| `crates/mr-gui/tests/wizard_accessibility.rs` | 1 | kept (`wizard::SHOTS`) | none |
| `crates/refugium-view/tests/shell_model.rs` | 17 | kept: the model's routes, the stand-ins' included, stay | none |
| `crates/refugium-view/tests/wizard_model.rs` | 41 | kept: the stand-in wizard's model stays | none |
| `crates/refugium-view/tests/wizard_texts.rs` | 8 | the two `mr_file` paths (D23-0 step 3); otherwise kept | D23-0 |
| `crates/mr-gui/src/shell.rs` (`#[cfg(test)]`) | 1 | `routes_round_trip` kept; a phase that adds a `Route` variant adds it to the list in its RED commit | any |
| goldens `shell-start`, `shell-start-narrow` (`crates/mr-gui/tests/screenshots.rs`, 3 tests) | 3 | re-blessed: PMD-6's start screen, its status bar "Not connected" ("Test seams") (D23-2), "Create a setup" added (D23-3) | D23-2, D23-3 |
| goldens `dashboard-overview-mainnet`, `dashboard-overview-mainnet-full`, `dashboard-overview-mainnet-narrow`, `dashboard-overview-regtest-no-node`, `dashboard-overview-signet`, `dashboard-overview-signet-full-narrow`, `dashboard-overview-testnet3-empty`, `dashboard-overview-testnet4-full`, `message-crash`, `shell-epochs-testnet4-narrow`, `shell-open-from-plates`, `shell-receive-signet`, `shell-recovery-testnet3`, `wizard-abandon-confirm`, `wizard-create-mainnet`, `wizard-step1-3of5`, `wizard-step1-manual`, `wizard-step1-narrow`, `wizard-step2`, `wizard-step2-consent-advanced`, `wizard-step2-consented`, `wizard-step2-edit-confirm`, `wizard-step2-refusals`, `wizard-step3`, `wizard-step4`, `wizard-step4-mint-waits`, `wizard-step4-narrow`, `wizard-step5`, `wizard-step6`, `wizard-step6-resumed`, `wizard-step7`, `wizard-step8`, `wizard-step8-registered`, `wizard-step9-live` | 0 | kept: the harness renders the stand-ins through its hooks; one that changes anyway is re-blessed under the rule above, its commit naming the change that moved it | none |

#### D23-0. The mr-codec pin and the API smoke tests

Goal: the GUI links the built API (UI §4.1.1, §14 item 14).

Steps:
1. Re-check the pin: `git -C <mnemonic-refugium> merge-base --is-ancestor 922027fe
   origin/master` exits 0 (this plan's author ran it on 2026-10-19: 922027fe is
   "Merge pull request #104 from bg002h/build/mr-codec-api", on master).
2. RED: write `crates/refugium-view/tests/mr_api_smoke.rs` (below). It does not
   compile at f8f8b786 (`mr_codec::api` does not exist there): that is the RED.
3. GREEN: in `Cargo.toml` set mr-codec's `rev` to
   `922027feb6136eea04e33c5600e3b2502d63de66` and its comment's revision; run
   `cargo update -p mr-codec`; the `Cargo.lock` diff must be exactly mr-codec's
   `source` line. Checked by this plan's author: mnemonic-refugium's `Cargo.toml` and
   `crates/mr-codec/Cargo.toml` are unchanged from f8f8b786 to 922027fe; md-codec stays
   at 6cf6599 and the miniscript `[patch]` at ff4732e, so the `[patch.crates-io]`
   block and its comment need only the new revision named. This repo has no `vendor/`
   directory: crane vendors from `Cargo.lock` in the Nix builds, so there is nothing
   to re-vendor; the G-13 job proves the vendored build on the PR. A lock diff wider
   than the one line is a STOP. In the same commit, in
   `crates/refugium-view/tests/wizard_texts.rs`, both
   `mr_file("crates/mr-cli/src/create.rs")` calls read
   `crates/mr-codec/src/app/create.rs` instead (mr-cli's create moved into mr-codec's
   `app` with the API build; its `TEMPLATE_PRESETS`, `PRESET_PRIVACY` and
   `3of5-2heirs` texts are there unchanged). Without it the pin bump alone fails
   `preset_descriptions_are_the_pinned_mr_sources` and
   `preset_notes_are_the_pinned_mr_sources` ("no `TEMPLATE_PRESETS: [(&str, &str,
   &str); 6] = [` in mr"). Nothing else in that file changes (`mr_checkout`'s
   `crates/mr-cli/src/create.rs` existence check still holds at 922027fe). Check:
   `cargo nextest run --locked -p refugium-view -E 'binary(wizard_texts) &
   (test(=preset_descriptions_are_the_pinned_mr_sources) |
   test(=preset_notes_are_the_pinned_mr_sources))'` runs 2 tests, both pass
   (`scripts/plan-gate-d23.sh` runs it).
4. Gate (below), commit, push.

What the author checked at 922027fe (so the reviewer need not): `mr_codec::api`
exports `create`, `verify`, `export`, `address`, `Outcome` (`code()`, `stdout()`,
`stderr()`, the last a `Zeroizing<String>` as the API spec §3.2 says), `ScriptedIo`
(`new`, `stderr()`, `terminal_out` false by default), `MintedCard { strings, set_id,
digest }`, `WatchDescriptor { label, descriptor, change, discovery }`, and the
requests; `CreateRequest` has 71 fields with every name UI §8.3 uses;
`VerifyRequest`, `ExportRequest` and `AddressRequest` carry every field §12.1 and
§12.2 name; `mr_codec::par::STACK_BYTES`, `mr_codec::seeds::block_table()` and
`mr_codec::seatcheck::parse` (returning `Result<SeatCheckArg, &'static str>`) are
public. The files the spec cites inside `crates/mr-codec/src/` other than `app/`
(`export.rs`, `handout.rs`, `kits.rs`, `plates.rs`, `error.rs`, `seating.rs`,
`seeds.rs`, `seatcheck.rs`) are unchanged from 94757414. The spec's
`crates/mr-cli/src/…` citations (create, verify, export, address, common) moved into
`crates/mr-codec/src/app/…` with the API build; each cited text was found there
(for example `create needs a key for every seat` at `app/create.rs:954`, `"verify:
passed"` at `app/verify.rs:848`, `closing checklist:` at `app/create.rs:4654`, `kit mk1
plate for seat` at `app/create/kitrun.rs:441`, `needs the tip` at `app/create.rs:1794`).
Line numbers are not part of any test. No API the spec relies on changed, so no STOP
was raised.

RED tests, `crates/refugium-view/tests/mr_api_smoke.rs`:

| Test | Pins | Expected |
|---|---|---|
| `api_create_spec_example_card` | §8.3 example; FOLLOWUPS r1 create N-1 | `template_preset` `owner-heir`, `preset` `none`, roles `creator=creator:B`, `heir1=heir:P`, `seat_map` `B,P`, keys `REC0` `REC1`, `no_other_cards_on_these_paths`, tip 324,700 / 1,790,985,704, `Network::Signet`: code 0, set id `c28a084c0fcb06a1`, digest `7cd98b1f15bf0b1b`, the one card string §8.3 prints. A different value is a STOP (the spec's example is wrong or the build moved) |
| `api_create_restore_set_card` | API spec §8.2 PAR-1, §8.3 | code 0; `strings` is `[CARD]` |
| `api_verify_restore_set_passes` | §12.1 step 5 | `CARD`, `PLATE0`, `PLATE1`, `SC0`, `SC1`: code 0, stdout's last line `verify: passed` |
| `api_export_restore_set_first_descriptor` | §12.1 step 5, API spec §3.4 | code 0; the first `WatchDescriptor`'s `descriptor` is §8.3's string; its `change` false |
| `api_address_restore_set_index0` | §12.2 Receive item 3 | epoch 0, slot 0, index 0, `change` false: code 0, value `tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n` |
| `api_scripted_io_empty_never_prompts` | §4.1.1 "The `Io`" | after each call above, `io.stderr()` is empty |
| `api_runs_on_stack_bytes_worker` | §4.1.1 "Calling convention" | the four calls above, each on a thread built with `STACK_BYTES`, return; the helper the GUI will use is the one under test |

GREEN: the seven pass; nothing else in the tree changes but `Cargo.toml`,
`Cargo.lock`, the test file and its helper, and
`crates/refugium-view/tests/wizard_texts.rs` (the two `mr_file` paths of step 3
only). Commits: `test(D23-0): RED api smoke`;
`deps(D23-0): mr-codec to 922027fe (mnemonic-refugium master, PR 104)` with the gate
output in its message.

#### D23-1. Calling mr and showing what it printed

Goal: §4.1.1 "Calling convention", "The `Io`", "Showing an `Outcome`", "Where mr
names a flag"; §4.6.1 "No other field takes a seed" for every field this round.

Steps: RED tests; the panel model and legend list in `refugium-view` (`mr_panel`
module); the seed rule and the whitespace rule as one input guard used by every field
of D23-2 to D23-7, and in `mr-gui` the guarded text field, one shared Slint
component that every field of D23-2 to D23-7 uses; the `mr-gui` worker for `api` calls
("mr is working. This can take a minute.", no Cancel); the panel widget (selectable,
"Copy all").

RED tests, `crates/refugium-view/tests/mr_panel.rs` unless named:

| Test | Pins | Expected |
|---|---|---|
| `panel_lines_in_order` | §4.1.1 Showing | one line per line: `outcome.stdout()`, then `io.stderr()`, then `outcome.stderr()`, verbatim, nothing merged or dropped |
| `panel_warning_lines_amber` | §4.1.1 Showing | a line beginning `warning: ` carries the amber icon; others do not |
| `panel_failure_line_also_at_top` | §4.1.1 Showing | a line beginning `mr: ` is shown in amber at the top and in its place |
| `panel_copy_all_text` | §4.1.1 Showing | "Copy all" copies the panel's lines joined by line breaks |
| `outcome_code0_success` | §4.1.1 code 0 | the screen's success state |
| `outcome_code1_refusal` | §4.1.1 code 1 | failure lines first, then the panel; Continue disabled with "mr refused: correct what its text names, then try again." |
| `outcome_code2_usage` | §4.1.1 code 2 | "Refugium built a request that mr refuses as a usage error. This is a bug in Refugium; nothing was saved." then the panel; inputs kept |
| `outcome_other_code_as_2` | §4.1.1 other codes | code 3 (a constructed `Outcome`) gives code 2's state |
| `legend_lines_only_for_flags_present` | §4.1.1 Where mr names a flag | for each of the six flags, its line appears exactly when the panel's text contains the flag, in the fixed list's order |
| `legend_minted_seeds_variant` | §4.1.1 Minted | the legend list for the Minted context (`mr_panel`'s value that D23-3's Minted state passes; the screen is `create_step4_minted_seeds_legend`) gives the `--seeds` line's Minted text |
| `legend_restore_variants` | §12.1 What each field accepts | the legend list for the Restore context (the screens are D23-4's, `check_missing_plate_refused_at_verify`) gives the `--keys` and `--seeds` lines' Restore texts |
| `seed_rule_six_words_refused` | §4.6.1 | a run of 6 BIP-39 words (PMD-7r) is refused and cleared with the rule's text verbatim |
| `seed_rule_ms1_refused` | §4.6.1 | text with the prefix `ms1`, any checksum, refused and cleared |
| `seed_rule_five_words_allowed` | §4.6.1 | 5 words pass the guard |
| `whitespace_rule_per_value` | §12.1 What each field accepts; FOLLOWUPS r4 restore M2 | each value (a card line, a plate entry, a seat-check entry) has runs of spaces, tabs and line breaks replaced by one space and is trimmed; card lines are separate values |
| `mr_call_uses_stack_bytes` (`crates/mr-gui/tests/worker.rs`) | §4.1.1 Calling convention | the worker thread's stack is `STACK_BYTES`; the UI shows "mr is working. This can take a minute." and no Cancel while it runs |
| `seed_rule_clears_clipboard_after_paste` (`crates/mr-gui/tests/round_fields.rs`) | §4.6.1 | on the shared guarded text field alone (no round screen exists yet), a paste refused by the rule leaves the clipboard empty |

GREEN: the 17 pass. Commits: RED, GREEN, then the review fold if any.

#### D23-2. The node: Connect, checks, Node not reachable, replies, jobs

Goal: §4.2.1 whole: "No background watching", the Node screen and its fields, "Which
values a job uses", Connect and the checks table, Node error, Node not reachable with
reasons U1 to U7, "Replies after Connect" (rows R1 to R4, R6, R8 to R14), "One Core job
at a time" (the jobs table), "The node at each job's start", "Node states" (rows N1 to
N7), the timeouts, the session tip and the signet challenge line. Plan ids: `NODE-1`
"No background watching" (ruling S1), `NODE-2` the Cookie file default (spec review r1
I-5), `NODE-3` "Which values a job uses" (spec review r1 I-3), `NODE-4` the session tip
and the signet challenge line (MD24-8; spec review r1 I-4), `JOB-1` "One Core job at a
time" (the jobs table, ruling (A)), `JOB-2` "The node at each job's start" (a restart
seen by the cookie, rows R12 and R13; sync and tip age, row R14).

Steps: RED tests; `refugium-node` (transport, cookie compare, checks, classifier, node
states, job lock, `Core` trait, fake); the fake HTTP server for tests
(`crates/refugium-node/tests/support/fake_http.rs`, scripted status and body per
request); the node factory parameter of `shell::install` and `start_up_connect`
("Test seams"); the Node screen in `mr-gui`; the start screen in PMD-6's form with
"Connect to your node" and "Open a setup from its plates" ("Existing tests and
goldens" above: the re-pointed and rewritten tests in this phase's RED commit, the
start goldens re-blessed); the regtest harness (`scripts/regtest.sh` exactly as "Test
conventions" above gives it, with `EXPECT_310100=2` and `EXPECT_260000=1`; the
`test-regtest` features and the `[[test]]` declarations of `refugium-node`;
`ci/regtest/get-core.sh` copied from mnemonic-refugium 922027fe with its pinned Core
31.1 SHA-256, plus Core 26.0 with its SHA-256 from bitcoincore.org's `SHA256SUMS`,
checked against the signed file) and a `regtest` job in `.github/workflows/ci.yml` (a
CI change, allowed inside this PR and named in its description).

**What D23-2's rows assert.** `refugium-node`'s own outputs only: a Connect's state and
reason; the classifier's row and action for a reply, as a value (the variants below are
the names the tests use: for rows R1 to R4, R12 and R13 `NotReachable { reason }`, `reason`
one of `U1` to `U7`; R6 `GoOnAtItem4`; R8 `CoreRefused { method, message }`; R9 `NotBuilt
{ message }`; R10 `JobError { method, text }`; R14 `TipCheckFailed { check, text }`; R11
`Used`), each with the text the spec gives it; the node state; the `JobLock`'s
refusals and its job line, tested with fake jobs; the values a job uses; the cookie
compare. A row's effect on a screen or a machine that a later phase builds is a row of
that phase: rows R1 to R4, R12 and R13 on Create in D23-3
(`create_waits_when_not_synced`, `create_minted_kept_on_node_change`), on a Check and a
run in D23-5 (`run_e18_node_not_reachable`), on Balance and Receive in D23-6
(`balance_node_not_reachable`), on Send in D23-7
(`send_node_not_reachable_drops_unsaved`); rows R6 and R8 on step 6 in D23-5
(`run_e20_r6_loaded`, `run_e22_r8_core_refused`); R9 on Send in D23-7
(`send_not_built`); R10 and R14 on a Mint in D23-3 (`create_mint_tip_read_fails`), on a
Check in D23-5 (`run_e24_r10_job_error`, `run_e34_r14_tip_check`), on Balance in D23-6
(`balance_node_not_reachable`), on Build in D23-7 (`send_fields_after_error`); the
disabled inputs of a running job in D23-3 (`create_step4_mint_disabled`), D23-5
(`run_inputs_disabled_per_job`), D23-6 (`balance_reads`) and D23-7
(`send_build_enabled`); `node_states_6_7_9_reach_other_screens` in D23-4, once Create
step 4 and Restore's Check exist.

RED tests, `crates/refugium-node/tests/transport.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `rpc_request_is_jsonrpc_1_0` | §4.2.1 | the request body has `method`, `params`, `id` and no `jsonrpc` member | |
| `rpc_body_read_at_http_500` | §4.2.1 | an HTTP 500 whose body is a JSON-RPC error is classified by that error's code and message | |
| `rpc_body_read_at_http_404` | §4.2.1 | an HTTP 404 with -32601 in the body is classified by the body | |
| `cookie_read_before_every_request` | JOB-2 (a restart); R12, R13 | a Connect reads the cookie file once, at check 1, and signs each of its requests with it (the file rewritten between two of the Connect's calls: the second still carries the first cookie); before every request of every other job (a fake Balance read of two calls) the file at the latest Connect's path is read again and the request is sent, signed with it, only when it holds exactly the cookie that Connect read; cases, each named: the file unchanged (both calls sent); the file rewritten with another cookie before the second call (the fake HTTP server receives one request; row R13); the file removed before the second call (one request; row R12) | a client that reads the file again and sends whatever it holds (the server receives the second request with the new cookie, and no R13), and one that signs every request with the Connect's cookie without reading the file (the server receives the second request) |
| `no_read_timeout` | §4.2.1 timeouts | the client's configured read timeout is none (the configured value is asserted, as `connect_timeout_is_10s` asserts its own: on the `std::net::TcpStream` it sends on, `read_timeout()` is `Ok(None)`), and a reply after 12 seconds is used | a read timeout of any length (30 seconds and 1 hour both pass a 12-second reply alone) |
| `connect_timeout_is_10s` | §4.2.1 timeouts | the client's connect timeout is 10 seconds (the configured value is asserted; no wall-clock wait) | |
| `default_cookie_paths` | NODE-2 (§4.2.1 Cookie file) | per OS, the default is the first existing path: Linux `~/.bitcoin/signet/.cookie`; macOS `~/Library/Application Support/Bitcoin/signet/.cookie`; Windows `%APPDATA%\Bitcoin\signet\.cookie`, then `%LOCALAPPDATA%\Bitcoin\signet\.cookie`; with none existing: Linux and macOS their path; Windows the `%APPDATA%` path when the directory `%APPDATA%\Bitcoin` exists, otherwise the `%LOCALAPPDATA%` path (cases: Windows with neither file nor `%APPDATA%\Bitcoin` gives `%LOCALAPPDATA%\Bitcoin\signet\.cookie`; Windows with `%APPDATA%\Bitcoin` and no file gives `%APPDATA%\Bitcoin\signet\.cookie`); until the field is edited, every Connect resolves the default again when it starts and the field shows the path it resolved (case: no file and no `%APPDATA%\Bitcoin` at the first Connect, which resolves the `%LOCALAPPDATA%` path; then Core 26.0, which always uses `%APPDATA%`, writes `%APPDATA%\Bitcoin\signet\.cookie`: the second Connect reads that file); once the holder edits the field, no Connect re-resolves it | draft 9's PMD-7f rule (with no file, always the OS's first path: `%APPDATA%\Bitcoin\signet\.cookie` on a fresh Windows node of Core 28 or later), and a default resolved once at start-up (the second Connect still reads the first path) |
| `default_port_38332` | §4.2.1 Node fields | the Port default is 38332 | |

RED tests, `crates/refugium-node/tests/checks.rs` (the checks table; `CHK-n` ids are
the table's # column; each text is the spec's, verbatim, with "Retry"):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `check_1_cookie_unreadable` | CHK-1, U1, N3 | no cookie file at the path: Node not reachable, its text "Refugium cannot reach Bitcoin Core: it cannot read the cookie file <path>. Bitcoin Core writes it when it starts with `-signet` and removes it when it stops; Refugium signs in with the cookie file only in this version. Press Retry when Bitcoin Core is running."; no request is sent | a Connect that sends `getnetworkinfo` with no cookie and reports the 401 (reason U5), and draft 23's Cookie unreadable state |
| `check_2_not_reachable` | CHK-2, U2, N3 | the connection refused, and separately a connection closed before a reply: Node not reachable with reason U2, "no node answers at 127.0.0.1:<port>. Start Bitcoin Core with `-signet` and `-server`, or correct the port", `<port>` the Connect's | a closed connection classified as Node error (an HTTP failure that is not a reply), and draft 23's Not reachable state |
| `check_2_http_503_shutting_down` | CHK-2, U3, N3 | an HTTP 503 whose body is not a JSON-RPC reply, to `getnetworkinfo`: Node not reachable with reason U3, "Bitcoin Core is shutting down" | a 503 classified as Node error ("any other failure") |
| `check_2a_starting` | CHK-2a, U4, N3, NODE-1 | -28 "Loading block index…" to `getnetworkinfo`: Node not reachable with reason U4, "Bitcoin Core is starting: Loading block index…"; nothing re-runs by itself: the fake HTTP server receives no request in the 6 seconds after the state | draft 23's Starting state with its 5-second re-run (the server receives a request within 6 seconds) |
| `check_3_wrong_credentials` | CHK-3, U5, N3 | HTTP 401 to `getnetworkinfo`: Node not reachable with reason U5, "Bitcoin Core at 127.0.0.1:<port> refused the sign-in from the cookie file <path>: check that the port belongs to the node that wrote this cookie file, then press Connect." | draft 23's Wrong credentials state ("The node refused these credentials.") |
| `check_4_node_too_old` | CHK-4 | `version` 250200: "Your node is Core 25.2. Refugium needs Core 26.0 or newer."; 260000 passes | |
| `check_5_wrong_network` | CHK-5, N4 | `chain` `main`: Wrong network, "This node is on main, not signet. Start it with `-signet`, then press Retry." | draft 23's text without ", then press Retry" |
| `check_6_syncing` | CHK-6, N4 | `initialblockdownload` true, and separately `headers` 20 > `blocks` 10: Syncing, "Your node is still syncing (block 10 of 20). Press Retry when it has caught up." | a check that tests only `initialblockdownload` (the `headers` > `blocks` case passes it) |
| `check_7_tip_old` | CHK-7, N4 | tip `time` 2 hours and 1 second before the (fake) clock: Tip old, "Your node's newest block is more than 2 hours old. Check its connection to peers, then press Retry."; exactly 2 hours passes | a strict "less than 2 hours" (the exactly-2-hours case fails it) |
| `check_8_wallets_disabled` | CHK-8, N4 | -32601 to `listwallets`: Wallets disabled, "Your node runs with wallets disabled. Restart it without `-disablewallet`, then press Retry." | draft 23's text without ", then press Retry" |
| `check_9_pruned` | CHK-9 | `pruned` true: mr's line verbatim (`mr_codec::export`'s text, compared with the spec's quote), then "Refugium needs an unpruned node." | |
| `checks_stop_at_first_failure` | checks table order | with checks 5 and 7 both failing, only check 5's state is shown and check 7's calls are not made | |
| `check_node_error_at_connect` | CHK-NE, N5 | at Connect, a non-JSON-RPC body (HTTP 500, text) and an RPC error not named in the table each give Node error, its text beginning "The node at 127.0.0.1:<port> answered with an error: " and holding the HTTP status, or the error's code and message, with "Retry" | a Connect that gives Node not reachable for any failure after check 2 |
| `synced_means_checks_1_to_9` | §4.2.1, N2 | Synced only when checks 1 to 9 passed | |
| `signet_challenge_shown_not_compared` | NODE-4 (the signet challenge); spec review r1 I-4 | from the latest Connect's `getblockchaininfo` once that Connect has passed check 5: `version` 290000 with `signet_challenge` `512103ad` gives "Signet challenge: 512103ad"; `version` 280400 gives "Signet challenge: not shown for Core before 29.0"; no `getblocktemplate` (nor any other) call is made for it, in either case (the fake HTTP server's requests are exactly checks 1 to 9's); never compared | draft 23's `getblocktemplate` read on Core 26.0 to 28.x (the server receives `getblocktemplate`), and a version test `> 290000` (the 290000 case fails it) |
| `checks_no_rerun_by_themselves` | NODE-1, N3, N4, N5, N7 | in each state a Connect can give but Synced (Node not reachable with U1 to U5, each of checks 4 to 9's states, Node error; each case named), no request reaches the fake HTTP server in the 6 seconds after the state, and the fake clock advanced by 11 minutes changes nothing; "Retry" runs one Connect with the Node screen's values | draft 23's 5-second re-runs of states 2a, 6 and 7 (PMD-7m) and its 10-minute give-up text |

RED tests, `crates/refugium-node/tests/replies.rs` (`R1` to `R14` are the table's rows;
each case is a reply to a call of a fake job other than a Connect, after a Connect
gave Synced):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `reply_r12_cookie_unreadable` | R12, U1, N6 | the cookie file removed before a Balance read's first request: no request is sent; `NotReachable { reason: U1 }` with U1's text; the job ends; the node state is Node not reachable | a client that sends the request without a cookie and waits for the 401 (the server receives it) |
| `reply_r13_cookie_changed` | R13, U7, N6 | the file holds another cookie before a request: no request is sent; `NotReachable { reason: U7 }`, "Refugium cannot reach Bitcoin Core: Bitcoin Core has restarted since Refugium connected. Press Retry when Bitcoin Core is running."; the job ends | a client that signs with the new cookie and goes on (the server receives the request; the job runs on with "scanned" kept) |
| `reply_r1_http_401` | R1, U5, N6 | HTTP 401 to any call: `NotReachable { reason: U5 }` with U5's text and the path; the job ends; the node state is Node not reachable | draft 23's `Reconnecting` value, and a 401 after a Connect given Node error |
| `reply_r2_warmup` | R2, U4 | -28 "Loading wallet…" after Connect: `NotReachable { reason: U4 }`, "Bitcoin Core is starting: Loading wallet…" | a -28 after Connect classified as R10 (`JobError`) |
| `reply_r3_wallet_not_found` | R3, U6 | -18 to a wallet call: `NotReachable { reason: U6 }`, "Bitcoin Core has not loaded this setup's wallet: it has restarted" | a -18 classified as R8 or R10 |
| `reply_r4_no_reply` | R4, U2; FOLLOWUPS r2 send M-3 | connection refused, and a connection closed before a reply: `NotReachable { reason: U2 }`, for a Build call too | a closed connection on a Build call given `NotBuilt` |
| `reply_r4_http_503` | R4, U3 | HTTP 503 whose body is not a JSON-RPC reply: `NotReachable { reason: U3 }` | a 503 after Connect classified as R8 or R10 (a body that is not a JSON-RPC reply) |
| `reply_r6_already_loaded` | R6 | -35 to `loadwallet`: `GoOnAtItem4` | |
| `reply_r8_core_refused` | R8; MD24-7 | to a run's calls (items 2 to 7): -4 "Wallet already loading." to `loadwallet`, -4 "Wallet is currently rescanning. Abort existing rescan or wait." to `importdescriptors` and to `rescanblockchain`, -1 "Rescan aborted by user." to `importdescriptors`, -1 "Rescan aborted." to `rescanblockchain` (each a case): `CoreRefused { method, message }` with "Bitcoin Core refused <method>: <message>"; a body that is not a JSON-RPC reply gives the HTTP status as the message | draft 23's rows R5 (`RunAgainFromItem2 { after: 2 s }` for "Wallet already loading.") and R7 (`ScanningThenItem2` for "currently rescanning") |
| `reply_r9_not_built` | R9 | an RPC error to `walletcreatefundedpsbt`: `NotBuilt { message }` with "Bitcoin Core refused: " and the message | |
| `reply_r10_job_error` | R10, MD24-9 | an RPC error to every other call of a job that is not a run (a Check's and a Mint's `getblockchaininfo`, a Balance read's and a Receive read's calls, Build's calls other than `walletcreatefundedpsbt`; each a case, -5 "Invalid Bitcoin address" to `getreceivedbyaddress` among them): `JobError { method, text }`, the text beginning "Bitcoin Core answered <method> with an error: " and holding the code and message, a body that is not a JSON-RPC reply giving the HTTP status; the job ends; the node state stays Synced | draft 23's Node error state with its Retry (the node state changes) |
| `reply_r14_tip_check` | R14, JOB-2 (sync and tip age); JR-24 | the first call of a Check, a Mint, a Balance read, a Receive read and a Build (each a case) is `getblockchaininfo`; when its result fails check 5, 6 or 7 (each a case), the job ends with no further call (the fake HTTP server receives only that request), the node state stays Synced, and `TipCheckFailed { check, text }` holds that check's text with "press <button>" for "press Retry", `<button>` the job's own (Check, Mint, Refresh, Build PSBT): for example "Your node is still syncing (block 10 of 20). Press Refresh when it has caught up." for a Balance read and "Your node's newest block is more than 2 hours old. Check its connection to peers, then press Build PSBT." for a Build; a tip exactly 2 hours old passes; a run's first call is `listwallets` and gets no tip check | a job that does not check its tip read (draft 24 before its r1 fold: a stale tip used as current), a text that keeps "press Retry", and a failure that sets the node state to Syncing or Tip old |
| `reply_r11_result_used` | R11 | a null `error`: the result is used | |
| `reply_first_matching_row` | Replies table rule | the first matching row decides: -35 (R6's error) to a run's `importdescriptors` is R8, and to a Balance read's `getwalletinfo` R10; HTTP 401 to `walletcreatefundedpsbt` is R1, not R9; -18 to `walletcreatefundedpsbt` is R3, not R9 | a classifier that matches R6 on the error code alone (-35 to `importdescriptors` gives `GoOnAtItem4`), and one that tries R9 before R1 to R4 |

RED tests, `crates/refugium-node/tests/jobs.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `one_core_job_at_a_time` | JOB-1 | while a fake job of each kind (Connect, Check, Run, Mint, Balance read, Receive read, Build) holds the `JobLock`, the lock refuses a job of every kind (49 cases, each named), its value is the running job's line from the jobs table verbatim (for a Run, "Bitcoin Core is setting up this setup's wallet. The card, plates and seat checks can change when it ends."), and it takes one again once released | a lock per job kind (a Connect allowed during a Run, as draft 23's Reconnecting was), and a lock that a Connect may take over |
| `job_ends_at_its_last_call_or_its_row` | JOB-1 | a job ends when its last call has returned, or when a reply of row R1 to R4, R8 to R10, R12, R13 or R14 ends it (each a case); after it has ended no request of it reaches the fake HTTP server, and the lock is free | a job that sends its next call after R10 (Balance's `listunspent` after an error to `getwalletinfo`) |
| `job_values_latest_connect` | NODE-3 (Which values a job uses); spec review r1 I-3; JR-22 | a Connect uses Port and Cookie file as they are when it starts; after it gives Synced, Port edited to 38333 and Cookie file to another path: a Balance read still calls port 38332 with the first path's cookie; the Node model shows "Not used until you press Connect." under each field that differs from the latest Connect's value, while Synced only (not in Node not reachable); a field edited back to that value shows nothing; editing leaves the node state as it is; the next Connect uses 38333 and the new path | a job that reads the Node screen's live fields (the Balance read calls 38333), and an edit that changes the node state |
| `node_states_table` | N1 to N7; §4.2.1 Node states | before the first Connect has ended the state is Not connected; N1: at start one Connect with the defaults runs; N2: checks 1 to 9 pass, Synced, the session tip that Connect's; N3, N4, N5: the state of the failing check, or Node error, and after the start-up try the Node screen opens (a value); N6: Synced, a fake Balance read, a reply of row R1, R2, R3, R4, R12 or R13: Node not reachable with that row's reason; N7: Connect or Retry with no job running runs a Connect; and no other event changes the state: replies of rows R6, R8, R9, R10, R11 and R14 and a field edit each leave Synced (each case named) | a reply of row R10 or R14 that changes the state (to Node error, Syncing or Tip old), and a state other than Not connected before the first Connect ends |
| `session_tip_latest_job` | NODE-4 (the session tip); MD24-8 | the session tip is the latest tip a job read: a Connect's (blocks 100), then a Mint's (blocks 101), then a Check's (blocks 102), each `blocks` and `mediantime` of that job's `getblockchaininfo`, which passed checks 5 to 7 | a session tip fixed at the Connect (101 and 102 are not taken) |
| `no_call_without_a_job` | NODE-1 (No background watching); S1; JR-25; N6 | with no job running, each a case: after a Connect gives Synced; after a fake Balance read ends; after a fake Balance read is ended by a reply of row R1, R2, R3, R4, R12 or R13 (Node not reachable, row N6); and after one is ended by a reply of row R10 or R14 (the node state Synced): the fake HTTP server receives no request in the next 6 seconds, and advancing the fake clock by 11 minutes makes none | draft 23's 2-second check 10 poll and 5-second re-runs (a request within 6 seconds); draft 23's Reconnecting (a Connect started by itself after row N6, at once or later: a request in the N6 cases); and a job re-tried by itself after row R10 or R14 (a request in those cases) |
| `no_timer_in_node_or_models` | NODE-1; S1 | no file under `crates/refugium-node/src/` or `crates/refugium-view/src/` holds `thread::sleep`, `recv_timeout`, `slint::Timer` or `Timer::` (a source scan, the test reading the files) | a 60-second Balance refresh or a 10-minute give-up timer written into a model (its `Timer::` or `thread::sleep` line) |

RED tests, `crates/mr-gui/tests/node_screen.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `node_screen_fields` | §4.2.1 Node fields; PMD-5 | Address `127.0.0.1` shown, not editable; Port; Sign in with "Cookie file" shown, not editable; Cookie file (a path) | |
| `node_screen_cookie_signin_only` | §4.2.1 Node fields; PMD-5 | the Node screen offers cookie sign-in only: no other sign-in choice, and no User name or Password field exists in the screen's element tree | |
| `node_screen_only_when_defaults_fail` | N1, N3; §4.2.1 Connect; plan review r3 build I-1 | `start_up_connect` called with a ScriptedCore factory twice: one passing checks 1 to 9 (the start screen stays, the status bar "Synced"), one failing check 2 (the Node screen opens, Node not reachable with reason U2); `shell::install` with a ScriptedCore that answers no call makes no call (it records none) and the status bar shows "Not connected"; the Node screen also opens from the start screen's "Connect to your node" (from the screens that need the node: `round_entry_points`, D23-8) | a start-up try made inside `shell::install` (the ScriptedCore records a call), and one made from the screen's first draw |
| `node_screen_state_text_and_retry` | N3, N4, N5, N7, JOB-1, NODE-3, NODE-4 | each state's text (Node not reachable with each of U1 to U5, each of checks 4 to 9's states, Node error) and "Retry"; the status bar shows the state's name; Retry runs a Connect; while a Connect runs, Connect, Retry and the fields are disabled with "Refugium is connecting to Bitcoin Core."; the model's "Not used until you press Connect." line under its field; the model's signet challenge line under the fields | a Retry left enabled while a Connect runs (two Connects) |

Regtest rows, `crates/refugium-node/tests/regtest_node.rs` (`#[ignore]`; PMD-1):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `regtest_core31_checks_pass` | checks 1 to 9 | on Core 31.1 regtest with one block mined at the current time: Synced; `getnetworkinfo`'s `version` is 310100 and equals `RW_CORE_VERSION` | |
| `regtest_core26_checks_pass` | CHK-4, NODE-4 | the same on Core 26.0: Synced; `version` is 260000 and equals `RW_CORE_VERSION`; the Node model's challenge line is "Signet challenge: not shown for Core before 29.0" | a challenge read through `getblocktemplate` on Core 26.0 (the line shows a value) |
| `regtest_restart_gives_node_not_reachable` | R12, R13, U1, U7 | after a Connect gives Synced, `stop`: a fake Balance read's first request finds no cookie file (R12, U1) and sends nothing; Core restarted: the next job finds another cookie (R13, U7) and sends nothing; Retry (a Connect) gives Synced with the new cookie | a client that signs with whatever the file holds (the job after the restart runs, row R13 never fires) |

GREEN: every row passes, the regtest rows through `scripts/regtest.sh` on both Core
versions (2 rows on 31.1, 1 on 26.0); and `scripts/regtest.sh` is shown to fail on a
row made to fail: in a scratch worktree (not committed), `regtest_core31_checks_pass`'s
expected version changed to 260000, one run on Core 31.1 exits 1 with its `regtest:
FAIL …` and "nextest exited" lines, quoted in the GREEN commit. Commits: RED (the
rows, and the existing tests re-pointed or rewritten as "Existing tests and goldens"
says, `shell::install`'s new argument included); GREEN in two (the crate, with
`scripts/regtest.sh`, the fake HTTP server and the `test-regtest` wiring; the screens
and the node factory); `test(D23-2): re-bless goldens` (`shell-start`,
`shell-start-narrow`); the CI job and `ci/regtest/get-core.sh` in their own commit
(`ci(D23-2): regtest job, Core 31.1 and 26.0, pinned SHA-256`).

#### D23-3. Create steps 1 to 5 on `api::create`

Goal: §8.3 whole and §8.4 (the texts the wizard cites, re-baselined): the round's
Create, a new route opened by the start screen's "Create a setup" (added in this
phase), with steps 1 to 5 on the real call and steps 6 to 9 shown disabled. The
stand-in wizard (plan U3, stand-in fixtures) stays as it is behind the test hooks
("Existing tests and goldens").

Steps: RED tests; the model (request building, tokens, letters, key fields, path
line, consents, Minted, step 5's slices, gating); the screens; "Save as text file…",
"Print…" (PMD-3), the save dialog (PMD-4), the close question.

RED tests, `crates/refugium-view/tests/create_round.rs` (real `api::create`, the test
records) unless named:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step1_guided_presets` | §8.3 step 1 | Guided offers `owner-heir`, `2of3-heir`, `3of5-2heirs`; `preset` `"none"` | |
| `create_step1_advanced_choices` | §8.3 step 1 | Advanced adds the three `-tr` forms and the slot table `none` or `classic` | |
| `create_step1_manual_disabled` | §8.3 step 1, MD23-18 | Manual shown disabled with "Manual (your own template) is not part of this version." | |
| `create_step1_advanced_to_guided` | PMD-7i | Advanced to Guided: a `-tr` preset becomes its `wsh` form (a step 1 change: every key field cleared) and ticked consents drop | |
| `create_step2_role_values` | §8.3 step 2, Tokens; JC-11 | `role` values in mr's grammar with tokens `creator`, `cosigner1…`, `heir1…`, `helper1…` in row order; the typed name never reaches the request | |
| `create_step2_seat_map` | §8.3 step 2 | `seat_map` is the seats' letters in seat order, comma-separated | |
| `create_step2_heir_card` | §8.3 step 2 | `heir_card` values `<token>=sealed`, `=executor:<helper token>`, `=open` | |
| `create_step2_sibling_tick` | §8.3 step 2 | the tick sets `no_other_cards_on_these_paths` | |
| `create_step2_sibling_list` | §8.3 step 2; PMD-2 | no sibling list is offered (no `sibling` or `sibling_keys` field on the screen; the request leaves them empty): only the tick; without it, mr's refusal stands | |
| `create_step2_complete` | PMD-7d | Continue is enabled only when every row has a role, every seat a letter, and the sibling question is answered; mr judges the rest at step 3's path call | |
| `create_step2_letter_field` | §8.3 The seed's letter | A to P either case, stored upper; anything else "A seed's letter is one letter, A to P." | |
| `create_step2_letter_table` | §8.3 The seed's letter; JC-12; FOLLOWUPS r3 create N-1 | the header line and 16 lines from `mr_codec::seeds::block_table()`, each indented two spaces, under the hint; equal to the spec's quoted first and last lines | |
| `create_step3_path_line` | §8.3 The path for each seat; NODE-4 (the session tip); MD24-8 | at step 3's opening and after a step 1 or 2 change, a call with `keys.keys` empty at the session tip (`height` and `time` the latest tip a job read: in the case a Connect's, blocks 100), making no Core call (the ScriptedCore records none): code 1, the line beginning `mr: create needs a key for every seat:` shown verbatim under "Export each seat's key at this path" with the `--keys` legend; no refusal state | a path line that reads the tip with `getblockchaininfo` (MD24-8's option (b): the ScriptedCore records a call) |
| `create_step3_path_line_other_result` | §8.3 | another result is shown as step 4 shows code 1 or 2, under "Correct what mr names before the paths can be shown." | |
| `create_step3_path_line_waits_for_synced` | §8.3 | not Synced (cases, each named: Not connected, Node not reachable, Syncing): "The path for each seat's key shows once your node is synced (Node: <state>)." with the state's name, and no call | a path line drawn at the session tip whatever the node state (shown while Node not reachable) |
| `create_step3_slip132_refused` | §8.3 A key in another wallet's form; JC-5 | each of the eight prefixes, after an optional `[…]` origin: the refusal text with the four letters; no call; the seat has no record | |
| `create_step3_key_normalisation` | PMD-7h | a key field's text: the §12.1 whitespace rule, then a leading `@<j>=` equal to the field's own seat dropped and any other `@<k>=` refused with "This key is labelled for seat @<k>: paste it into that seat's field.", then the SLIP-132 check | |
| `create_step3_seed_refused` | JC-1 | seed words or `ms1` in a key field: refused and cleared, the seed rule's text | |
| `create_step3_mk1_plate_accepted` | JC-2 | an mk1 plate in a key field reaches `keys.keys` as `@<j>=<plate>` | |
| `create_step3_keys_values` | §8.3 step 3 | `keys.keys` is one `@<j>=<record>` per seat, typed numbering | |
| `create_keys_cleared_on_step1_change` | Key fields after a change; JC-4 | every key field cleared, with "Cleared: the setup changed. Paste this seat's key record again, exported at the path shown." | |
| `create_key_cleared_on_letter_change` | Key fields after a change; JC-4 | only that seat's field cleared | |
| `create_keys_cleared_on_participant_change` | Key fields after a change | adding or removing a participant clears every key field | |
| `create_keys_kept_on_other_step2_change` | Key fields after a change | name, heir card mode and sibling answer changes keep them | |
| `create_cleared_text_lifetime` | PMD-7j | the "Cleared…" text goes when the field is next edited | |
| `create_step4_mint_disabled` | §8.3 Gating; JC-7, JC-8; JOB-1 | without a record for every seat or a Synced node: Mint disabled with "Mint waits for a key record for every seat and a synced node (Node: <state>)."; with both, while a job runs (a fake job of each other kind holding the lock, each case named, a Run among them): disabled with that job's line, for a Run "Bitcoin Core is setting up this setup's wallet. The card, plates and seat checks can change when it ends."; enabled when none runs | a Mint gated on the records and Synced only (enabled during a Restore run: two jobs at once) |
| `create_step4_request_tip` | §8.3 step 4; JOB-2; jobs table (Mint) | Mint is a job: its first call is `getblockchaininfo`, then `api::create` with `height` and `time` that reply's `blocks` and `mediantime` (324,700 and 1,790,985,704, while the session tip is a Connect's, blocks 100); while it runs, Mint's line "Refugium is minting the card."; no other Core call | a Mint that uses the session tip without its own read (`height` 100) |
| `create_mint_tip_read_fails` | R14, R10, E34, E24 | with no card on screen: a Mint whose `getblockchaininfo` fails check 6 (block 10 of 20): no `api::create` call, "Your node is still syncing (block 10 of 20). Press Mint when it has caught up." in place of the result, Mint enabled again, the node state Synced; an RPC error to it (row R10): the text beginning "Bitcoin Core answered getblockchaininfo with an error: ", Mint enabled again (on a Minted card: `create_remint_failure_keeps_card` (D23-3), ruling MR-2) | a Mint that calls `api::create` at the session tip when its own read fails, and a failure that leaves Mint disabled |
| `create_step4_minted` | §8.3 What step 4 shows | code 0 with a card: Minted, "Set id", "Card digest", each card string on its own line, then the panel, the "exist only on this screen" text and the two buttons | |
| `create_step4_typed_letter_amber` | §8.3 The seed's letter; JC-12 | on Minted, each stdout line beginning `seat ` and containing `typed, not checked against a seed` repeated in amber above the panel | |
| `create_step4_save_text_file` | §8.3 Minted; PMD-4; ruling R3 | "Save as text file…" opens PMD-4's dialog with the path field holding `kit-notes.txt` in the home directory; "Save" writes the panel's lines in order as UTF-8; an existing file at the path asks before replacing it, and "Go back" writes nothing; after a save the close question counts the card as saved (closing asks nothing); after a save, a change (`create_change_after_minted`) and a new Mint, closing asks the close question again, and saving that card ends it; a Mint again with no change (`create_step4_mint_twice`, the same card) keeps it saved | |
| `create_step4_code0_no_card_as_2` | §8.3 | a constructed code-0 `Outcome` with `None` gives code 2's state | |
| `create_step4_wrong_path_refusal` | §8.3 code 1; JC-3 | `REC1` given for seat @0: code 1, mr's "seat @0: … is at …, not at this seat's path …" line, the `--keys` legend | |
| `create_step4_mint_twice` | §8.3; JC-9 | the same inputs give the same card | |
| `create_step4_consents` | §8.3 Consents; FOLLOWUPS r1 create M-2 | the `--same-seed` fixture below: the `mr: ` line names `--same-seed`; Advanced shows the tick for `same_seed`, which re-runs with the field set and mints (set id `a7ff7335fd5c15ce`, card digest `10f0160bf51b65c7`); only the four consents are ever offered; ticks kept for the session | |
| `create_consent_tick_is_a_mint` | §8.3 Consents at step 4 (erratum D24-E1); ruling MR-1; jobs table (Mint); JOB-1, JOB-2; R14, E34 | the `--same-seed` fixture below, in Advanced: a Mint whose `getblockchaininfo` reply gives blocks 324,699 and mediantime 1,790,985,104 ends in mr's `--same-seed` refusal, with the tick for `same_seed`. (a) The tick runs a Mint job: its first Core call is a second `getblockchaininfo`, whose reply gives blocks 324,700 and mediantime 1,790,985,704; then `api::create` with `same_seed` set, `height` 324,700 and `time` 1,790,985,704, which mints (set id `a7ff7335fd5c15ce`); while it runs, Mint and the tick are disabled with "Refugium is minting the card.". (b) The tick's `getblockchaininfo` reply fails check 5, 6 or 7 (chain `main`; block 10 of 20; a tip 7,201 seconds old), each case named: no `api::create` call after the refusal's, row R14's text with "press Mint" in place of the result (for check 6 "Your node is still syncing (block 10 of 20). Press Mint when it has caught up."), Mint enabled again, the node state Synced, the tick still ticked; Mint pressed then, with a passing reply, calls `api::create` with `same_seed` set. (c) While a fake Run holds the job lock, the tick is disabled with the Run's line "Bitcoin Core is setting up this setup's wallet. The card, plates and seat checks can change when it ends." and ticking it makes no call | a tick that makes a bare `api::create` call at the last Mint's tip (`height` 324,699, no `getblockchaininfo` of its own, and a card minted in case (b)); a tick left enabled while another job runs (two jobs at once) |
| `create_step4_guided_consent_text` | §8.3 Consents | in Guided, the same fixture's refusal shows mr's text and "Switch to Advanced to consent, or change the setup." | |
| `create_step4_minted_seeds_legend` | §4.1.1 Minted; JC-6 | the Minted `--seeds` legend line | |
| `create_change_after_minted` | §8.3 Gating | any change after Minted returns to step 4 and clears the card | |
| `create_remint_failure_keeps_card` | §8.3 Gating (only a change to steps 1 to 3 clears a Minted card); ruling MR-2; ruling MR-3 (erratum D24-E2, §8.3 What step 4 shows); R10, R14, E24, E34 | Minted with the API spec's example (`api_create_spec_example_card`: set id `c28a084c0fcb06a1`, card digest `7cd98b1f15bf0b1b`), not saved; Mint pressed again, and its `getblockchaininfo` gets (a) the RPC error -1 "x" (row R10) or (b) a reply failing check 6, block 10 of 20 (row R14), each case named: no `api::create` call for that Mint; the text beginning "Bitcoin Core answered getblockchaininfo with an error: ", or "Your node is still syncing (block 10 of 20). Press Mint when it has caught up."; Mint enabled again; and the earlier card stays: "Set id" `c28a084c0fcb06a1`, "Card digest" `7cd98b1f15bf0b1b`, the card string and the panel shown, step 5 still open, "Save as text file…" enabled and writing the earlier card's panel lines, and closing asks the close question. (c) Case (b) after that card was saved: closing asks nothing. (d) Then a step 1 change (the preset to `2of3-heir`): the wizard is at step 4 with no card, and step 5 is closed (`create_change_after_minted`). The same Minted card, Mint pressed again, its `getblockchaininfo` reply passing checks 5 to 7, and its `api::create` returning a constructed `Outcome` (as `create_step4_code0_no_card_as_2`'s): (e) code 1, its failure line `mr: create refused (constructed)`, the card not saved; (f) code 2, its failure line `mr: usage (constructed)`, after the card was saved; each case named: the earlier card stays as in (a) ("Set id" `c28a084c0fcb06a1`, "Card digest" `7cd98b1f15bf0b1b`, the card string, its panel, step 5 still open, "Save as text file…" enabled) and Mint is enabled again; below the kept card's panel a second panel headed "This Mint was refused" shows (e) the line `mr: create refused (constructed)`, or (f) "Refugium built a request that mr refuses as a usage error. This is a bug in Refugium; nothing was saved." and the line `mr: usage (constructed)`; "Save as text file…" then writes exactly the kept card's panel lines (the same bytes as a save before the re-Mint), with no line of the refusal's panel; closing asks the close question in (e) and asks nothing in (f) | a failed re-Mint that clears the earlier card or puts its error in the card's place (no card, "Save as text file…" gone, step 5 closed); a kept card that a later change to steps 1 to 3 does not clear; a refusal whose lines "Save as text file…" writes (the latest panel's: the file holds `mr: create refused (constructed)`); and a refusal that drops the kept card's saved mark (closing asks after the save in (f)) |
| `create_waits_when_not_synced` | N6, E18 (Create's side); §8.3 Gating | with a key record for every seat (the API spec's example of `api_create_spec_example_card`: `owner-heir`, `REC0` and `REC1`), so that only the node can disable Mint: after a reply of row R1 to a fake Balance read (Node not reachable): Mint disabled with "Mint waits for a key record for every seat and a synced node (Node: Node not reachable)." and step 3's path line replaced by "The path for each seat's key shows once your node is synced (Node: Node not reachable).", no call made; after a Connect gives Synced, Mint is enabled and step 3's path line is shown again | a Create gated on draft 23's Reconnecting flag, which Node not reachable never sets (Mint stays enabled; with a seat's record missing Mint is disabled by the records alone, which is why every seat has one) |
| `create_minted_kept_on_node_change` | E18, E25; §8.3 Gating (a Minted card stays) | Minted, then a reply of row R13 to a fake Balance read (Node not reachable), then a Connect (row E25) giving Synced: through both, the card, "Set id", "Card digest", the panel and "Save as text file…" stay; Mint waits while the node is not Synced; after the Connect the same card is shown | a card cleared with steps 5 and 6's results by row E18 or E25 |
| `create_step5_kits` | §8.3 What step 5 shows | from the first line beginning `kit ` up to, not including, `closing checklist:`, as printed, under "Kits" | |
| `create_step5_closing_checklist` | §8.3 What step 5 shows | `closing checklist:` and its indented lines under "Closing checklist" | |
| `create_step5_mk_encode_note` | §8.3, MD23-4 | "Make each mk1 plate's strings with the `mk encode` command shown, on the offline computer." | |
| `create_step5_token_names` | §8.3 Tokens | "<token>: <name>" above the kits | |
| `create_gating_order` | §8.3 Gating | step 2 opens after 1, 3 after 2, 5 only when Minted; no CHIPID or revision id asked | |
| `create_steps_6_to_9_disabled` | §8.3 | shown disabled, "Engraving, the closing sitting, signer registration and the first address are not part of this version." | |
| `create_request_fields_exhaustive` | §8.3 Fields left at their default | an exhaustive destructuring of `CreateRequest` (a new field fails to compile): every field the steps do not set equals `CreateRequest::default()`'s | |
| `create_network_signet` | §4.1.1 | every call passes `Network::Signet` | |

RED tests, `crates/mr-gui/tests/create_round_behaviour.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_close_question_unsaved` | §8.3 Minted; JC-10 | closing with a Minted card neither saved nor printed asks "Close Refugium? The card is not saved anywhere." with "Close" and "Go back" | |
| `create_print_button` | §8.3 Minted; PMD-3 | "Print…" is shown disabled with "Printing is not part of this version: save the text file and print it."; the close question counts only Save | |
| `create_screens_render_model` | lane U rule | each step renders the model's texts verbatim (spot checks per step) | |

The `--same-seed` fixture (checked against mr 922027fe by `scripts/plan-gate-d23.sh`):
preset `2of3-heir` (`wsh(or_d(thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pkh(@3),after(1260000))))`),
`preset` `none`, roles `creator=creator:B`, `cosigner1=cosigner:F`, `heir1=heir:P`,
`seat_map` `B,B,F,P`, `no_other_cards_on_these_paths`, the tip of the API spec, keys:
bacon at seats @0 and @1 (paths `m/270028'/1'/0'` and `/1'`), flag at @2, zebra at @3:

- `@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ` (`REC0`)
- `@1=[9a6a2580/270028h/1h/1h]tpubDCCa6we38HRkbQDvVVhC9dmXUnkV1W2NUrLw6otfULi1m1QmtPrrTDQbqUhLXc1DPBWZB8tzUJ6CeSCchtkvMNSnc2RrYBKrXCRmxVSTmkn`
- `@2=[8c7e2500/270028h/1h/2h]tpubDCMDpeEUw9snGqp9eGbtRkCX88y2TYPJRJsRusqSMPMpA2HBWqZSXL1QUJVi8C5ifeNPTid625WdoHXcUnsfY7P31t8SA7eUkRQydUaNdAG`
- `@3=[5d388376/270028h/1h/3h]tpubDCNt3mHoq5qgbtSseWrgu9NZQugzxD6ptgjnvxQBhuMuE9RwxYurwnNPVeSKgR7ua28eH1cm2XmcmFff9QCtsKKHwBGJBdzk5zenfY52vaK`

mr exits 1 with the last line "mr: seats @0 and @1 hold one seed (equal master
fingerprints) inside one `thresh`: one seed then supplies several of the signatures
the path requires, so the quorum is weaker than it looks; pass `--same-seed` to
accept", and with `same_seed` set exits 0 with the set id and digest above. At the
tip 324,699 / 1,790,985,104 (`create_consent_tick_is_a_mint`'s first Mint) it exits 1
with the same last line. A different value at RED is a STOP.

GREEN: every row passes; `crates/refugium-view/src/fixtures/wizard.rs`'s stand-in
create texts that §8.4 lists are now asserted equal to mr's at 922027fe (the stand-in
texts stay, "Existing tests and goldens"). Commits: RED (with `behaviour.rs`' and
`keyboard.rs`' start-screen rows extended by "Create a setup"); GREEN (model); GREEN
(screens); `test(D23-3): re-bless goldens` (`shell-start`, `shell-start-narrow`);
fold.

#### D23-4. Restore steps 1 to 5: inputs and Check

Goal: §12.1's step rail, "What each field accepts", "Step 5, Check" and its state
table (`S5-1` to `S5-5`, its rows in order). From this phase the start screen's "Open
a setup from its plates" opens Restore; the stand-in flow stays behind the test hooks
(`behaviour.rs`' rows rewritten and re-pointed in this phase's RED commit, "Existing
tests and goldens").

RED tests, `crates/refugium-view/tests/restore_check.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `restore_card_line_mr1` | What each field accepts; JR-2 | a line not beginning `mr1` (either case): "Line <n> is not a card string: a card string begins with mr1."; not echoed or kept | |
| `restore_card_capitals_and_spaces` | JR-1 | capitals and group spaces pass to mr; verify passes on `CARD` in capitals | |
| `restore_blank_lines` | PMD-7e | a blank Card-strings line or an empty entry is dropped, not refused | |
| `restore_digest_field` | What each field accepts | 16 hex digits once spaces are removed, either case; otherwise the digest text | |
| `restore_digest_sent_without_spaces` | FOLLOWUPS r1 restore M5 | `digest` holds the 16 digits with no spaces | |
| `restore_digest_empty_allowed` | JR-3 | empty: `digest` unset | |
| `restore_set_id_in_digest` | JR-4 | mr's set-id refusal and the `--set-id` legend | |
| `restore_plate_entries` | What each field accepts | `mk1…` and `@<i>=mk1…` accepted as typed; `[…]` and `@<i>=[…]` refused with the key-record text; anything else "Entry <n> is not an mk1 plate (it begins mk1)." | |
| `restore_seat_check_entries` | What each field accepts; JR-9 | backticks and a leading `--seat-check ` stripped, then `seatcheck::parse`; `Err` shown verbatim, Continue disabled | |
| `restore_request_fields_exhaustive` | §12.1 defaults | exhaustive destructuring of `VerifyRequest` and `ExportRequest`: only `card`, `digest`, `keys`, `seat_checks` (and export's `height`, `time`) differ from default | |
| `check_s5_1_checked` | S5-1 | the restore set: Checked, its text, "Watch this setup" enabled | |
| `check_s5_2_not_every_seat_tied` | S5-2; JR-8 | no seat checks: verify's last line begins `verify: passed, but `; the amber state and text; enabled | |
| `check_s5_3_nothing_to_watch` | S5-3 | export code 0 with no descriptor (a constructed `Outcome`, and the fixture the implementer finds that gives it, if any): the text; disabled | |
| `check_s5_4_export_refused` | S5-4; ruling R2 | verify code 0 on the restore set, then for export a hand-built `Outcome` (its public `report` and `result`: code 1 with a `mr: ` line in `report`, then code 2): §4.1.1's refusal state, then its usage state, for export; verify's panel first, then export's; Continue disabled (no fixture makes export refuse after verify passes at 922027fe: the reviewer tried the restore set at tips 1, a far-future time and height 99,999,999) | |
| `check_missing_plate_refused_at_verify` | JR-5, S5-5; ruling R2 | `CARD`, `@0=PLATE0` only, `SC0` and `SC1`: verify exits 1 with the last line "mr: seat @1, letter P: no seed and no plate given: give seat @1's seed with `--seeds` or its mk1 plate with `--keys`; …" (run against mr 922027fe by `scripts/plan-gate-d23.sh`); §4.1.1's refusal state for verify with Restore's `--keys` and `--seeds` legend lines; export not run; Continue disabled | |
| `check_s5_5_verify_refused` | S5-5 | a mistyped card: the checksum text and the `mr repair` legend; export not run | |
| `check_set_id_and_digest_lines` | Step 5 | "Set id" and "Card digest" from the first `set id: ` and `card digest: ` lines; a typed digest gives `card digest: matches` in the panel | |
| `check_wrong_digest` | Step 5 examples | `0000000000000000`: mr's "this is not that engraving" text | |
| `check_plates_unbound_any_order` | JR-6 | plates in reverse order, unbound: Checked | |
| `check_plate_of_another_wallet` | JR-7 | with a seat check: refused; without: S5-2 | |
| `check_export_after_verify_only` | Step 5; JOB-1, JOB-2; jobs table (Check) | Check is a job: `api::verify`; only when its code is 0, `getblockchaininfo` (checks 5 to 7) and then `api::export` with that reply's `blocks` and `mediantime` (324,700 and 1,790,985,704, while the session tip is a Connect's, blocks 100); verify's code 1: no Core call and no export; while it runs, the Check line "mr is checking this setup. The card, plates and seat checks can change when it ends." | an export at the session tip without the Check's own read (`height` 100), and a tip read before verify (a Core call when verify refuses) |
| `check_waits_for_synced` | JR-10; JOB-1 | not Synced: Check disabled with "Check waits for a synced node (Node: <state>)."; Synced while another job runs (each kind a case): disabled with that job's line | a Check gated on Synced only (enabled during a Mint: two jobs at once) |
| `check_waits_when_not_reachable` | N6, E18, E25 (step 5's side) | with the restore set's inputs and step 5 Checked (`check_s5_1_checked`): after a reply of row R12 to a fake Balance read (Node not reachable): Check disabled with "Check waits for a synced node (Node: Node not reachable).", step 5 shows no results (row E18), and no mr call starts; after a Connect gives Synced, Check is enabled and step 5 shows "waits for Check" as its state | a Check gated on draft 23's Reconnecting flag (enabled while Node not reachable), and a row E18 or E25 that keeps step 5's results (step 5 still Checked after the Connect; with no Check before the reply, "waits for Check" holds whatever the build does) |

RED tests, `crates/mr-gui/tests/restore_behaviour.rs`: `restore_screens_render_model`
(each of steps 1 to 5 renders the model; the rail's six steps are D23-5's
`restore_rail_six_steps`, since step 6 is built there).

RED tests, `crates/mr-gui/tests/node_screen.rs` (moved here from D23-2: it needs
Create's step 4 and Restore's Check):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `node_states_6_7_9_reach_other_screens` | §4.2.1 States 6, 7 and 9 | in each of states 6, 7 and 9: every screen needing no node data is reachable; Create's step 4 (Mint) and Restore's Check wait with their not-Synced texts | |

GREEN: every row passes. Commits: RED; GREEN; fold.

#### D23-5. Restore step 6: the watch wallet and its run state

Goal: §12.1 "One setup per session", "Step 6, Watch wallet" items 1 to 8, the
"Elapsed-time display", "Core errors in step 6" and the table "Step 6's run state"
(rows E1 to E9, E11 to E14, E18, E20, E22 to E26, E29, E30, E33 and E34) as one pure
state machine in `refugium-view` (`restore::run`), fed the events the table names,
with the replies already classified by `refugium-node`, and holding the session facts
("the session's setup", "scanned"). No other code decides a run, a Check or the
session facts. Plan ids: `FACTS` the session facts (ruling S3), `ONE-1` "One setup per
session" (S3, MD24-3, MD24-6), `ELAP-1` the "Elapsed-time display" (MD24-2).

RED tests, `crates/refugium-view/tests/restore_watch.rs` (items; scripted Core):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `watch_item1_name` | item 1, MD23-6 | N is `watch-` and the set id's first 8 characters | |
| `watch_item2_listed` | item 2 | N in `listwallets`: next call is item 4's | |
| `watch_item3_load_or_create` | item 3 | N in `listwalletdir`: `loadwallet`; otherwise `createwallet` with exactly the five named arguments | |
| `watch_item3_wallet_file_screen_once` | item 3 | the wallet-file text before the session's first creation only | |
| `watch_item4_wallet_unusable` | item 4; JR-13 | `private_keys_enabled` true or `descriptors` false: Wallet unusable, its text; no further call | |
| `watch_item4_sets_session_setup` | item 4, ONE-1, FACTS; MD24-6 | the session's first run that passes item 4 makes its set id the session's setup; a run that ends before item 4 (Back at item 3's screen, E8; Wallet unusable at item 4, E9) sets none, so a later Check of another set id may still be watched | a session's setup fixed at the first Check (MD24-6's option (b)), or at "Watch this setup" (after Back at item 3's screen the next setup is then refused) |
| `watch_item5_scanning` | item 5, E30; JR-12, JR-19 | `scanning` not false (`progress` 0.4567): the run ends in Scanning, "Bitcoin Core is already scanning the chain for this setup's wallet (not started by this run): 45 %. Press Check again when it has finished.", with "Check again"; no call follows in the next 6 seconds | draft 23's 2-second re-read of `scanning` (a call within 6 seconds), and a percentage rounded to nearest (46 %) |
| `watch_item5_missing_by_descriptor` | item 5 | a `WatchDescriptor` whose `descriptor` (with checksum) is not a `desc` of `listdescriptors` is missing; extra wallet descriptors left alone | |
| `watch_item5a_rescan_by_itself` | item 5a, E11; S2; JR-11 | nothing missing and "scanned" not held: `rescanblockchain` with no arguments, then item 7's rule; step 6 shows the doubt text verbatim ("Refugium cannot be sure Bitcoin Core has found every payment to this setup: …") in amber; Continue disabled until the run ends | draft 23's 5a ("Watching, earlier scan": Watching with no `rescanblockchain`), and a `rescanblockchain` given a `start_height` |
| `watch_item6_import_objects` | item 6 | one object per missing descriptor in export order, exactly `{"desc", "range": [0, 999], "active": false, "timestamp": 0}` except for Create’s all-new-seed finish (F10, SPEC_ui_refugium_wallet item 6, approval median time less 86,400 subject to the session tip checks). At most 1,000 per call (1,001 missing: two calls, of 1,000 and 1); "scanned" cleared before the first call (from "scanned" held: an earlier run in the session reached Watching by row E13, and this run's scripted `listdescriptors` lacks a descriptor); mr's blockfilterindex line shown first | draft 23's "N import unfinished" set in place of "scanned" cleared (a run whose import fails then reads "scanned" held; with "scanned" not held before the run, no build can show this) |
| `watch_item6_no_percentage` | item 6, item 5a, item 7; NODE-1; MD24-2 | three cases, each named, in each of which the scripted Core holds the call's reply open for 6 seconds and receives no other call meanwhile: (1) while an `importdescriptors` call runs, the screen shows "Bitcoin Core is importing this setup's descriptors and scanning the chain for them." and the elapsed-time display; (2) separately, while item 5a's first `rescanblockchain` runs, the screen shows the doubt text and the elapsed-time display; (3) while an item 7 pass's `rescanblockchain` runs after an import (`txcount` rose), the screen shows item 7's line "Bitcoin Core is scanning again: it found transactions." and the elapsed-time display | draft 23's 2-second `getwalletinfo` progress poll on a second connection (a call during the import), and draft 23's progress poll during 5b's rescan (PMD-7n: a call during item 5a); and either poll made only during item 7's passes (a call during the pass) |
| `watch_item6_import_failed` | item 6 | an entry with `success` false: Import failed, the text and each failed `error.message` verbatim | |
| `watch_item7_rescan_rule` | item 7; FOLLOWUPS r1 restore M4 | `txcount` read before the first `importdescriptors` call and after the last; while the last read exceeds the one before, `rescanblockchain` and "Bitcoin Core is scanning again: it found transactions." | |
| `watch_5a_txcount` | items 5a and 7; FOLLOWUPS r2 restore M2 | for 5a, the "before" read is taken before its first `rescanblockchain` (`txcount` 5 before it, 9 after: a second pass; 9 then 9: no third) | a "before" read taken after the first `rescanblockchain` (no second pass) |
| `watch_item7_cookie_after_last_reply` | item 7, R12, R13, E13, E18; JOB-2 | after item 7's last reply and before row E13, the cookie file is read once more and nothing is sent (the fake records no request): unchanged: E13 ("scanned" set, Watching); removed: row R12 (E18: Node not reachable, "scanned" not set, steps 5 and 6's results cleared); another cookie: row R13 (the same) | a run that sets "scanned" on item 7's last reply (a Core shutdown during the scan then gives Watching) |
| `watch_item8_watching` | item 8 | Watching; Continue enabled (that it opens §12.2's Balance is `round_entry_points`, D23-8, once Balance exists) | |
| `watch_each_session_current_tip` | §12.1 after the table | a new session reruns steps 5 and 6 at the current tip | |
| `run_inputs_disabled_per_job` | JOB-1; E2 | for each job holding the lock (Connect, Check, Run, Mint, and fake Balance read, Receive read and Build jobs), the models report disabled with that job's line: the Node screen's Connect, every Retry, Restore's Check, "Watch this setup", Try again and Check again, Create's Mint; the Node screen's fields and Restore steps 2 to 4's fields; each case named in its assertion message; with no job, each is enabled again as its own state gives (Balance's and Receive's Refresh: `balance_reads`, D23-6; "Build PSBT": `send_build_enabled`, D23-7) | draft 23's lock that left the Node screen's Connect enabled during a run, and one that disables only Restore's inputs during a Mint |
| `elapsed_display_text` | ELAP-1; MD24-2 | from the run's first `importdescriptors` call (item 6), and separately from item 5a's first `rescanblockchain`: "Core is scanning; this can take hours; keep Refugium open." and "Elapsed: <h> h <mm> min" from the clock values given: 0 s "Elapsed: 0 h 00 min", 59 s "Elapsed: 0 h 00 min", 61 s "Elapsed: 0 h 01 min", 3,599 s "Elapsed: 0 h 59 min", 3,600 s "Elapsed: 1 h 00 min", 37,380 s "Elapsed: 10 h 23 min"; item 7's passes inside it (the start stays the first call's); both lines go when the run ends by row E13, E14, E18 or E22 (each a case); none before the first long call | minutes rounded to nearest (59 s gives "0 h 01 min"), minutes without two digits ("0 h 1 min"), and a start reset at each item 7 pass |

RED tests, `crates/refugium-view/tests/restore_run.rs` (one per row of "Step 6's run
state"; each sets the row's Before, applies its Event, and asserts its After, Screen
and text, Session facts, and Step 5 and 6 results, every column). Each test runs one
case per alternative of its row's Before and Event (the "or"s and the lists in those
cells), named in each assertion message, as its Cases cell lists them; and one case
where its Before does not hold, asserting that the event is refused (its input
disabled) or that the reply is classified by another row, so the row's outcome does
not happen (its Cases cell names it as "violated"). A cell's effect on §12.2's or
§12.3's screens (amounts, Receive, Send), which D23-6 and D23-7 build, is asserted
here as the machine's output value only, and on those screens by their rows
(`balance_shown_only_when`, `receive_shown_only_when`, `send_disabled_states`). A
Balance read, a Receive read and a Build are fake jobs here (their models are D23-6's
and D23-7's):

| Test | Pins | Cases | Catches |
|---|---|---|---|
| `run_e01_input_change_clears_results` | E1 | a card line, a plate entry, a seat check changed (3), each from kept results (a run that reached Watching); violated: a job runs, the field is disabled (E2) | an input change that keeps the kept results (Balance then reads with the old card's descriptors) |
| `run_e02_open_step_during_job_disabled` | E2, JOB-1; JR-15 | each job kind running (7), each opening step 1 and step 3; a run waiting at item 3's screen; violated: no job runs (E3) | step 1's Connect left enabled during a run (a Connect would end it) |
| `run_e03_open_step_no_job` | E3, JOB-1 | steps 1 to 6 opened (6); step 6 with no run since step 5's results ("Watch this setup") and after a run (its state); violated: a job runs (E2) | step 6 showing an earlier run's state after a new Check (E3's "no run has started since step 5's results") |
| `run_e04_check` | E4; FOLLOWUPS r8 restore M3 | with and without earlier results (kept results unchanged until E5); violated: not Synced (Check disabled), a job runs (disabled) | a Check that replaces the kept results at once (Balance reads the new card's descriptors before "Watch this setup") |
| `run_e05_watch_this_setup` | E5, ONE-1 | Checked and "Checked, not every seat tied"; no session's setup yet, and the step 5 set id equal to it (4); violated: the set id is another (disabled, E29), not Synced, a job runs, Nothing to watch | a "Watch this setup" enabled for any set id (a second wallet in one session) |
| `run_e29_other_setup` | E29, ONE-1; JR-17, JR-26 | the Check ends Checked, and "Checked, not every seat tied", with a set id other than the session's setup (2): "Watch this setup" disabled with "Refugium watches one setup per session, and this session watches setup <its first 8 characters>. To open another setup, close Refugium and open it again."; violated: the same set id (enabled) | a Check of another setup whose results become kept results (Balance shows the first setup's text with the second setup's descriptors) |
| `run_e06_try_again_retry_kept_results` | E6 | "Try again" (Import failed), "Retry" (Core refused), "Check again" (Scanning) (3); violated: no kept results (after E1), a job runs | a Retry that runs step 6 with step 5's latest results instead of the kept results |
| `run_e07_create_the_wallet` | E7 | "Create the wallet": `createwallet`, then item 4; the screen not shown again this session || a run that shows the wallet-file screen again before a later creation in the same session |
| `run_e08_back_at_wallet_file_screen` | E8; JR-16 | "Back": no call, no wallet; "Watch this setup" enabled; step 5's results stay, no longer kept results; no session's setup set | a Back that keeps the kept results (Balance then reads a wallet that does not exist) |
| `run_e09_wallet_unusable` | E9 | `private_keys_enabled` true, and `descriptors` false (2) || a run that tests only `private_keys_enabled` (the `descriptors` false case passes it) |
| `run_e30_scanning` | E30; JR-12, JR-14 | item 5 reads `scanning` `{"progress": 0.2}`: the run ends in Scanning with "Check again"; violated: `scanning` false (item 5 goes on) | a run that waits at item 5 for `scanning` to read false (draft 23: a poll) |
| `run_e11_rescan_by_itself` | E11; JR-11, JR-14 | "scanned" not held at session start (a wallet from an earlier session), and after rows E18 and E14 cleared it (3); violated: "scanned" held (E12) | a run that gives Watching when nothing is missing whatever "scanned" says (draft 23's "Watching, earlier scan") |
| `run_e12_watching_scanned` | E12; JR-18 | "scanned" held and nothing missing: Watching, no `rescanblockchain`; violated: not held (E11) | a run that rescans when "scanned" holds (hours of rescan after adding a seat check) |
| `run_e13_end_without_error` | E13 | a run's import (items 6 and 7) and item 5a's pass (items 5a and 7) (2): Watching, "scanned" set | a run that sets "scanned" on 5a's pass only |
| `run_e14_import_failed` | E14 | from "scanned" held before the run (an earlier run's E13, and this run's scripted `listdescriptors` lacking a descriptor), one entry `success` false: Import failed, "scanned" stays cleared | an Import failed that leaves "scanned" as before the import (with "scanned" not held before the run, it reads cleared whatever the build does) |
| `run_e18_node_not_reachable` | E18; JR-20, JR-21, JR-25 | each job other than a Connect (6) with a reply of row R1, R2, R3, R4, R12 and R13 (6) to one of its calls: 36 cases, each from Watching (kept results, and "scanned" held by an earlier run's E13) with a Minted card on Create, a run's reply being to its item 2 call `listwallets` (before item 6 would clear "scanned"); and for a run the cookie read after item 7 (R12, R13), where item 6 has already cleared "scanned", so it asserts "scanned" not set and no Watching; each: the job ends with no result, the node state Node not reachable, "scanned" cleared, the session's setup unchanged, steps 5 and 6's results cleared, a Minted card kept (a value); violated: a Connect's check 2 gets no reply, classified by the checks table (N3) and cleared by row E25 instead | a Node not reachable that keeps "scanned" (the next run gives Watching with no rescan after a restart) or clears the session's setup (another setup then watched in the same session) |
| `run_e20_r6_loaded` | E20 | -35 to item 3's `loadwallet`: item 4 next; violated: -35 to `importdescriptors` (R8, E22) || a -35 to `loadwallet` given Core refused (the run ends at item 3) |
| `run_e22_r8_core_refused` | E22; JR-19 | row R8 to `listwallets`, to `loadwallet` (-4 "Wallet already loading."), to `importdescriptors` (-4 "…currently rescanning…") and to `rescanblockchain` (-1 "Rescan aborted.") (4): Core refused with "Retry"; the elapsed-time display stops; violated: an R8-class error to a Check's tip read (R10, E24) | draft 23's R5 retry after 2 seconds and R7 wait (the run goes on, no Core refused) |
| `run_e23_r11_result_used` | E23 | each item's reply used, the next item runs; violated: R11 to a non-run job (E26) || a run that sends an item's call again after its reply was used (the scripted Core records it twice) |
| `run_e24_r10_job_error` | E24; FOLLOWUPS r11 restore M1; PMD-7q | row R10 to a Check's tip read, a Mint's tip read, a Balance read's, a Receive read's and a Build's call (5): that job ends, the node state stays Synced, its button enabled again; for a Check, step 5 shows verify's panel, then R10's text, and step 5's state and results from before this Check was pressed, with and without earlier results (2), this Check's "Set id" and "Card digest" lines not shown; violated: R10-class error to a run's call (R8, E22) | draft 23's Node error state (the node state changes), and a Check that keeps its own verify results on R10 |
| `run_e34_r14_tip_check` | E34, R14; JR-24 | a Check, a Mint, a Balance read, a Receive read and a Build (5), each with check 5, 6 and 7 failing (3): 15 cases, as E24 with R14's text; violated: a tip exactly 2 hours old passes | a job that uses a stale tip as current |
| `run_e33_r9_not_built` | E33 | R9 to Build's `walletcreatefundedpsbt`: the Build ends, Not built, "Build PSBT" enabled again; violated: R9-class error to `decodepsbt` (R10, E24) || a Not built that leaves "Build PSBT" disabled |
| `run_e25_connect` | E25; JR-23 | the Node screen's Connect, and a node state's Retry (2), each giving Synced and Node not reachable (4), each from Watching (kept results, "scanned" held): "scanned" cleared, steps 5 and 6's results cleared, the session's setup unchanged; once Synced, the open step's own state, step 5 "waits for Check"; violated: a job runs (Connect and Retry disabled) | a Connect that keeps the kept results (a node of another datadir then reads as watched) |
| `run_e26_r11_no_run` | E26 | R11 to each non-run job's call (5), each from Watching ("scanned" held, kept results): the result used, "scanned" and the kept results unchanged; violated: R11 to a run's call (E23) || a used reply to a non-run job that clears "scanned" (the next run rescans for hours) |
| `run_facts_session` | FACTS; S3 | one set of session facts: "the session's setup" set by the first run past item 4, never cleared (rows E1, E8, E18, E25 each a case); "scanned" set by E13, cleared at item 6's first call, by E18 and by E25, not held at session start (each clearing case from "scanned" held: an earlier run's E13) | draft 23's per-wallet facts (a second set's import clearing the first's "scanned"), and a session's setup cleared by a Connect |
| `run_one_setup_mint_free` | ONE-1; MD24-3 | a Mint (set id A) before any run, then a Check and "Watch this setup" of set id B: allowed, B becomes the session's setup; then a Mint of set id C: allowed, the session's setup stays B | a Mint that sets the session's setup (B then refused) |
| `run_journey_seat_checks_then_restart` | JR-21 | after "Checked, not every seat tied", "Watch this setup" and Watching (E13: "scanned" set; JR-21 is "after 6"), seat checks added (E1, which leaves "scanned"); Core restarts before Check: Check's tip read meets row R13 (E18); after Retry, Check and "Watch this setup", item 5a rescans by itself (E11), then Watching (E13) | a restart that keeps "scanned" (Watching with no rescan) |
| `run_journey_seat_checks_same_setup` | JR-18 | after Watching, seat checks added, Check and "Watch this setup": the same set id, nothing missing and "scanned" held: Watching with no `rescanblockchain` (rows E5, E12) | a Check that clears "scanned" (an hours-long rescan after adding a seat check) |

Regtest rows, `crates/refugium-view/tests/regtest_restore.rs` (`#[ignore]`; PMD-1;
the restore set on Core 31.1, and the first row also on 26.0):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `regtest_restore_fresh_watching` | items 1 to 8, E5, E13 | a fresh node: createwallet, import, Watching; `listdescriptors` holds every exported descriptor | |
| `regtest_restore_second_session_rescans` | E11, E13; JR-11 | a new session (a new model and Connect) on the same node: nothing missing, "scanned" not held: `rescanblockchain` with no arguments, then Watching | a second session that gives Watching with no rescan |
| `regtest_restore_loading_and_loaded` | E20, E22 | an unloaded N: `loadwallet`; a second `loadwallet` while the first runs gives -4 "Wallet already loading." (row R8: Core refused), and after the first ends, -35 (row R6: item 4) | draft 23's R5 retry (the run goes on after 2 seconds) |
| `regtest_scanning_ends_run` | E30; JR-12 | a `rescanblockchain` started by the test before the run's item 5 (the fixture holds the scan open, as FOLLOWUPS gui-plan-d23-r1 tests M-8 asks): the run ends in Scanning; after the scan ends, "Check again" gives item 5a's rescan, then Watching | a run that waits for the scan to end |
| `regtest_restart_during_import` | E18, E25, E11, R4, R12; item 7 (the cookie read after its last reply); plan review r2 tests I-3 | Core stopped during the import: the import call returns or gets no reply, whichever the stop gives (§12.1 item 7, Why); the run ends by row R4 (reason U2, or U3: from its `Interrupt` until `StopRPC` deletes the cookie, Core 31.1 answers every new request HTTP 503, `src/bitcoind.cpp` L286-287, `src/httpserver.cpp` L446-451 and L292-295, `src/init.cpp` L305), R12 (U1) or R13 (U7), the row and reason seen named in the assertion message, never Watching: Node not reachable, "scanned" not set, steps 5 and 6's results cleared; restarted, Retry, Check and "Watch this setup": item 5a rescans by itself, then Watching | a run that sets "scanned" and gives Watching on the import's `success` true after a shutdown, without item 7's read and the cookie read after it (Watching with no rescan) |
| `regtest_wallet_unusable` | E9; JR-13 | a wallet N with private keys: Wallet unusable | |

RED tests, `crates/mr-gui/tests/restore_behaviour.rs` (moved here from D23-4: the
rail's step 6 is this phase's):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `restore_rail_six_steps` | §12.1 table | six steps, each revisitable, step 1 skipped when Synced; step 6 renders the model's texts verbatim, spot checks || a rail that shows step 1 while the node is Synced |
| `elapsed_display_redraw_no_call` | ELAP-1; NODE-1; MD24-2; item 5a, item 7 | three cases, each named in its assertion message: during a run's import, during item 5a's rescan, and during an item 7 pass after an import (a ScriptedCore holding `importdescriptors`, item 5a's first `rescanblockchain`, or the pass's `rescanblockchain` open; the test clock not advanced before that call), with the test clock `shell::install` was given ("Test seams", *Clocks*): the test clock advanced by 61 seconds and then the Slint testing backend's mock time (`i_slint_backend_testing::mock_elapsed_time`) by 61 seconds: step 6's line changes from "Elapsed: 0 h 00 min" to "Elapsed: 0 h 01 min", and the ScriptedCore received no call meanwhile | a redraw that reads progress from Core (a `getwalletinfo` call), and one that reads it only while item 5a's rescan runs (draft 23's `watch_5b_progress`, PMD-7n: the 5a case catches it); a display never redrawn (still "0 h 00 min"); and a redraw that reads the time from somewhere other than the clock it is given (`std::time::Instant`, which the mock time does not move: the test clock's 61 seconds not shown) |

GREEN: every row passes. Commits: RED; GREEN (machine); GREEN (wiring and screen);
fold.

#### D23-6. Balance and Receive

Goal: §12.2 whole. Plan ids: `BAL-1` "What Balance shows" (its conditions and its
list of texts, items 1 to 8, in that order), `BAL-2` whole satoshis, `BAL-3` the
`listunspent` filter and the Confirmed/Unconfirmed split, `BAL-4` member rows, `BAL-5`
the `getbalances` check line, `BAL-6` "Reads" (a Balance read is a job; it runs on open
and on Refresh only; the read line; "No amount read before the latest run reached
Watching is ever shown"); `RCV-0` Receive's first paragraph (an address only while
Balance shows amounts; a Receive read is a job, on open and on Refresh only); `RCV-1` to
`RCV-4` Receive's items 1 to 4, `RCV-5` Address ready, `RCV-6` Copy, `RCV-7` "Shown until a
payment", `RCV-8` open rows.

RED tests, `crates/refugium-view/tests/balance.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `balance_shown_only_when` | BAL-1; E1, E8, E11, E18, E24, E25, E34 | amounts only while all hold: Synced, kept results, the latest run ended at Watching, and Balance's latest read was made after that run reached Watching, passed checks 5 to 7, found `scanning` `false` and ended with no error; otherwise, in place of every amount, the first that applies, each case named: (1) Node not reachable's text, and a check's text; (2) the check-again text "Refugium needs this setup checked and watched again: press Check (Restore, step 5), then 'Watch this setup'." after rows E1, E8, E18 and E25 (each a case); (3) while item 5a's rescan runs, the doubt text in amber with the elapsed-time display under it; (4) while another part of a run is in progress, the run's line and "Amounts show when it ends.", with the elapsed-time display under them during an import; (5) after a run ended in Wallet unusable, Import failed, Core refused or Scanning (each a case), that state's text and "Open step 6 to go on."; (6) a read that found `scanning` `{"progress": 0.4567}`: "Bitcoin Core is scanning this setup's wallet: 45 %. Press Refresh when it has finished."; (7) a read ended by row R10, and by row R14: that row's text; (8) no read since the run reached Watching: "Press Refresh to read this setup's amounts."; and where two apply, the first: Node not reachable with no kept results (1), no kept results after a run that ended Import failed (2), a run in progress after a read that found `scanning` (4) | a list checked in another order (the check-again text shown in place of Node not reachable's), and draft 23's rule that showed amounts while N was "Watching, earlier scan" (no doubt text while 5a rescans) |
| `balance_uses_kept_results_export` | BAL-1; FOLLOWUPS r8 restore M2 | after a Check while Watching (E4), §12.2 still uses the kept results' descriptors until E5 | |
| `amounts_from_decimal_text` | BAL-2; FOLLOWUPS r2 send M-1 | `amount`, `fee`, `value` and the `getbalances` fields read from their JSON text, never an `f64`: `0.00150000` is 150,000 sat, `20999999.97690000` is 2,099,999,997,690,000 sat, `0.29000000` is 29,000,000 sat, `1.15000000` is 115,000,000 sat and `0.00000029` is 29 sat, each exactly (an `f64` read truncated gives 28,999,999, 114,999,999 and 28 for the last three); shown with 8 decimals and "sBTC" | |
| `balance_filter_and_split` | BAL-3 | only outputs whose `parent_descs` include an exported descriptor count; `confirmations` ≥ 1 Confirmed, 0 Unconfirmed | |
| `balance_member_rows` | BAL-4 | one row per member in export order, its receive label verbatim, change counted with its member; zero members folded under "Show members with no funds (<n>)" | |
| `balance_getbalances_line` | BAL-5 | a difference shows "Bitcoin Core counts <difference> sBTC in this wallet outside these members."; none when 0 | |
| `balance_reads` | BAL-6, JOB-1, JOB-2, NODE-1; MD24-5 | a Balance read is a job: `getblockchaininfo` (checks 5 to 7), `getwalletinfo` on N, and only when its `scanning` is `false`, `listunspent` and `getbalances` (case: `scanning` `{"progress": 0.4567}`: no `listunspent` call, item 6's text); it runs when the screen opens and on Refresh, and only while Synced, kept results exist and the latest run ended at Watching; otherwise opening makes no call and Refresh is disabled with the text of `balance_shown_only_when` (each of its items 1, 2 and 5 a case); while another job runs (each of the six other kinds a case) opening makes no call and Refresh is disabled with that job's line; after a read, no call in the next 6 seconds, and none when the fake clock is advanced by 61 minutes; under the amounts "Read from Bitcoin Core at 14:05, block 324700. Press Refresh to read again." (the fake clock at 14:05 local time when the read ends, and the read's `blocks`) | draft 23's 60-second refresh and its check 10 poll (a call after a read with no press), a read that skips `getwalletinfo`'s `scanning` test, and a Refresh enabled while a Mint runs |
| `balance_no_amount_read_before_watching` | BAL-6, BAL-1; E5, E12, E13 | a read while Watching shows amounts A; then a Check and "Watch this setup" start a run: during it, item 4 (or item 3 when it rescans); when it reaches Watching (by E13 after item 5a's rescan, and by E12, each a case) Balance shows "Press Refresh to read this setup's amounts." and not A; opening Balance reads again and shows the new read's amounts B | a Balance that keeps showing the latest read's amounts once a new run reaches Watching (amounts read before a rescan shown as current) |
| `balance_node_not_reachable` | BAL-1; R1, R2, R3, R4, R12, R13, R10, R14; E18, E24, E34; JR-20 | Balance showing amounts from an earlier read and Receive at Address ready, then Balance's Refresh: after a reply of row R1, R2, R3, R4, R12 or R13 to that Balance read's call (each a case): Balance and Receive show Node not reachable's text with that row's reason in place of every amount and address, with "Retry"; after Retry gives Synced: the check-again text (rows E18 and E25 cleared the kept results); after a reply of row R10 to a Balance read's `listunspent`: R10's text in its place, Refresh enabled again, the node state Synced; after row R14 (check 6): "Your node is still syncing (block 10 of 20). Press Refresh when it has caught up." | draft 23's Reconnecting text in place of the amounts (it named a state that no longer exists), and amounts kept on screen after row E18 (and Receive's address kept; a read with nothing on screen before it, as when Balance is first opened, could not show either) |

RED tests, `crates/refugium-view/tests/receive.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `receive_descriptor_r` | RCV-1; FOLLOWUPS r9 restore M1; PMD-7a, PMD-7b | R is the kept results' `WatchDescriptor` whose label begins `member (0, 0) ` and `change` false; several: the first in export order (shape 0, PMD-7a); none: the state **No member (0, 0)**, "mr listed no receive descriptor for member (0, 0). This version cannot hand out an address for this setup.", Receive stopped with it (PMD-7b; Send's change step stops too: `send_change_address`, D23-7) | |
| `receive_smallest_unused_index` | RCV-2, MD23-8 | `deriveaddresses` on R at `[i, i]` and `getreceivedbyaddress` minconf 0: the smallest i with 0 | |
| `receive_no_unused_address` | RCV-2 | 0 to 999 all used: the No unused address text | |
| `receive_api_address_request` | RCV-3; JOB-2 | card, keys and seat checks of §12.1, epoch 0, slot 0, index i, `change` false, and the tip this Receive read read with its first call, `getblockchaininfo` (blocks 324,700, while the session tip is a Connect's, blocks 100); other fields default | an address request at the session tip (`height` 100) |
| `receive_address_ready` | RCV-4, RCV-5 | equal addresses: Address ready, the address in IBM Plex Mono, the panel, mr's trailer line verbatim in amber, then "This version cannot show it on a signer. On signet you may use it without that check." | |
| `receive_addresses_disagree` | RCV-4 | a fake Core address that differs: the disagree text, no address | |
| `receive_mr_refusal` | RCV-4 | code 1 or 2: §4.1.1's states, no address | |
| `receive_not_tied_repeats_line` | RCV-5, MD23-10 | after S5-2 the amber block repeats verify's last line | |
| `receive_same_until_payment` | RCV-7, NODE-1 | the address stays until the next Receive read, which only opening Receive or its Refresh starts (no call in the 6 seconds after a read, none when the fake clock is advanced by 61 minutes); the screen says "Shown until a payment to it arrives. Before you give it to a second payer, press Refresh: once Bitcoin Core sees the first payment, Refresh gives a new address." | a Receive that re-reads by itself (draft 23: the address replaced by the 60-second refresh) |
| `receive_open_rows_never` | RCV-8 | a `classic` card's open rows are watched and counted, never handed out | |
| `receive_shown_only_when` | RCV-0, BAL-1, JOB-1; MD24-5 | in each case of `balance_shown_only_when` where Balance shows no amounts (items 1 to 8, each named), Receive shows that same text in place of the address, and the scripted Core receives no `deriveaddresses` or `getreceivedbyaddress` and no `api::address` call is made; a Receive read runs on open and on Refresh only, its first call `getblockchaininfo`; while another job runs, opening makes no call and Refresh is disabled with that job's line | a Receive gated on draft 23's check 10 alone (an address handed out while item 5a rescans, before the wallet has found every payment) |
| `receive_copy_clipboard_rule` (`crates/mr-gui/tests/balance_behaviour.rs`) | RCV-6 | Copy puts the address on the clipboard excluded from history where `arboard` offers it, and clears it after 60 seconds (fake clock); an OS where `arboard` offers no exclusion is a STOP | |

Regtest rows, `crates/refugium-view/tests/regtest_balance.rs` (`#[ignore]`; PMD-1):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `regtest_receive_pay_next_index` | RCV-2, RCV-4, RCV-7 | pay Receive's address; a Refresh before Core sees the payment gives the same address, a Refresh after it the next index; mr's and Core's addresses equal | a Receive that hands out the next index before the payment is seen |
| `regtest_balance_split` | BAL-3, BAL-4 | one unconfirmed and one confirmed payment counted under their member, after a Refresh || Confirmed taken from `getbalances`' `mine.trusted` (it counts the wallet's own unconfirmed change) |

GREEN: every row passes. Commits: RED; GREEN; fold.

#### D23-7. Send: one unsigned PSBT

Goal: §12.3 whole. Plan ids: `SND-1` disabled states (Send enabled only while Balance
shows amounts), `SND-3` From (from Balance's latest read, MD24-10), `SND-4` Pay to
(checked by Build only), `SND-5` Amount, `SND-6` Fee rate, `SND-7` "Amounts" (the
strings sent), `SND-8` the own-address warning, `SND-9` Build (a job), `SND-10` change
address, `SND-11` the call, `SND-12` Not built, `SND-13` Review, `SND-14` Save. (`SND-2`,
draft 9's amber texts of "Watching, earlier scan", is removed: "D23 rows removed by
draft 24".)

RED tests, `crates/refugium-view/tests/send.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `send_disabled_states` | SND-1, BAL-1; JS-9 | Send is enabled only while Balance shows amounts; in each case of `balance_shown_only_when` where it shows none (items 1 to 8, each named), Send is disabled with Balance's text (the doubt text while item 5a rescans, among them) | draft 23's Send gated on check 10 and Reconnecting only (enabled while item 5a rescans, with the sums of a wallet that has not found every payment) |
| `send_from_list` | SND-3; MD24-10; plan review r3 tests I-4 | members with a 1-confirmation output, `wsh(` receive descriptor and an ` any time` label part, with label and confirmed sum, from Balance's latest read (opening Send makes no Core call: the scripted Core records none); a 1-confirmation output whose `parent_descs` hold only the member's change descriptor (the `WatchDescriptor` after its receive one) is counted in that member's confirmed sum | a From matched against the receive descriptor alone (the change-chain output left out of the sum), and a Send that reads `listunspent` when it opens |
| `send_from_none` | SND-3 | "No member has confirmed funds yet." | |
| `ts_from_taproot_on` | SND-3, MD23-17; JS-3 | selectable, no reason | |
| `send_from_no_anytime_greyed` | SND-3; JS-4 | the "No path of this member spends at any time…" text | |
| `send_from_taproot_locked` | SND-3; PMD-7g | a `tr(` member with no any-time part gives the no-any-time text | |
| `send_payto_invalid` | SND-4, SND-9; JS-1 | at Build, `validateaddress` `isvalid` false: Build ends there, Pay to shows its refusal text until it changes, no `getaddressinfo` and no later call (the scripted Core's calls are `getblockchaininfo` and `validateaddress` only); "Build PSBT" enabled again | a Build that goes on to `getaddressinfo` after `isvalid` false (row R10's -5 shown in place of Pay to's text) |
| `send_payto_checked_by_build_only` | SND-4, NODE-1; MD24-10 | Pay to losing focus makes no call (the scripted Core records none); `validateaddress` is called only by Build, right after its `getblockchaininfo` | draft 23's `validateaddress` on focus loss (a call with no job) |
| `send_payto_trim` | SND-4; PMD-7s | spaces and line breaks are removed at both ends of Pay to before `validateaddress` | |
| `send_payto_getaddressinfo_on_n` | SND-8; FOLLOWUPS r1 send M-3, r6 send M-3 | `getaddressinfo` is called on wallet N's endpoint, only after `isvalid` true for the same text | |
| `send_payto_ismine_warning` | SND-8; JS-5 | `ismine` true: "This address belongs to this setup."; Build allowed | |
| `send_payto_testnet_address` | JS-2 | a `tb1q…` address is valid on signet and used as typed | |
| `send_amount_field` | SND-5; JS-6, JS-13; FOLLOWUPS r4 send M-2 | the regex, more than 0, at most the sum; `0,001`, `1,000`, `-1`, `1e3`, `+1`, a 9-decimal value, and a value past `u64` all refused with the Amount text; typed `0.29` holds 29,000,000 sat and `1.15` holds 115,000,000 sat (an `f64` read truncated gives 28,999,999 and 114,999,999) | |
| `send_fee_field` | SND-6; JS-7, JS-13; plan review r3 tests I-1 | the regex and 1 to 1000; `0.5`, `5000`, `1.2345`, `1,5` refused with the Fee rate text; typed `1.001` holds 1,001 thousandths and is sent as `"1.001"`, and typed `2.01` holds 2,010 and is sent as `"2.010"` (an `f64` read truncated gives 1,000 and 2,009) | a fee rate read through `f64` and truncated to thousandths (`"1.000"` and `"2.009"`; draft 9's `1.15` case passed it) |
| `send_amount_strings` | SND-7; FOLLOWUPS r4 send N-1 | 150,000 sat sent as `"0.00150000"`; 1 BTC as `"1.00000000"`; fee `007` and `7` as `"7.000"`, `1.5` as `"1.500"` | |
| `send_everything` | SND-5, SND-11; plan review r3 tests I-4 | Amount is the inputs' sum, the change-chain output of `send_from_list` included; `subtractFeeFromOutputs` `[0]` | inputs matched against the receive descriptor alone (Amount short by the change-chain output) |
| `send_build_enabled` | SND-9, JOB-1 | Build enabled only when From is chosen, Pay to is not empty, Amount (or "Send everything") and Fee rate are accepted, and no job runs; while another job runs (each of the six other kinds a case) disabled with that job's line | a Build enabled during a Restore run (two jobs at once), and one that needs Pay to checked before Build (it never is: Build checks it) |
| `send_build_order` | SND-9, SND-10, JOB-2 | Build is a job, its calls in this order: `getblockchaininfo` (checks 5 to 7), `validateaddress`, `getaddressinfo` (only after `isvalid` true), the change address's calls (as a Receive read's after its tip read, at Build's tip: no second `getblockchaininfo`), `listunspent`, `walletcreatefundedpsbt`, `decodepsbt`, stopping at the first refusal or error; "Building…" and Build's line "Refugium is building the PSBT."; fields read-only meanwhile | a change address that reads its own tip (a second `getblockchaininfo`), and draft 23's order without the tip read |
| `send_fields_after_error` | SND-9, R9, R10, R14, E24, E33, E34; FOLLOWUPS r5 send M-2 | after a refusal or error (rows R9, R10 and R14, each a case) the fields are editable and Build enabled; for R14 (check 7) "Your node's newest block is more than 2 hours old. Check its connection to peers, then press Build PSBT." | a Build left disabled after row R14 (the holder cannot press it again) |
| `send_build_sum_changed` | SND-9; MD24-10 | From's 1-confirmation outputs in Build's `listunspent` sum to 100,000 sat, below Amount 150,000 sat (Balance's latest read showed 200,000): Build ends before `walletcreatefundedpsbt` and Amount shows its refusal text with that sum, "Amount: digits with "." as the decimal point, more than 0, at most 0.00100000 sBTC, with at most 8 decimals." | an Amount checked only against Balance's latest read (the call goes to Core, which refuses: Not built) |
| `send_change_address` | SND-10, MD23-15; PMD-7b | Receive's items 1 to 4 on member (0, 0)'s change descriptor with `change` true and Build's tip (no second tip read); a disagree or refusal stops Send with that state; with no member (0, 0) receive descriptor (PMD-7b, moved here from D23-6's `receive_descriptor_r`), Send stops at the change step with the state **No member (0, 0)** and its text, and no `walletcreatefundedpsbt` is called | an `api::address` for the change at the session tip (`height` 100, not Build's 324,700) |
| `send_call_arguments` | SND-11, MD23-11, MD23-14; plan review r3 tests I-4 | named arguments exactly: every 1-confirmation output of From as `{"txid", "vout"}` with no `weight`, the change-chain output of `send_from_list` among them; one output; `locktime` 0; `add_inputs` false, `changeAddress`, `fee_rate`, `replaceable` true; `bip32derivs` true; on wallet N | inputs matched against the receive descriptor alone (the change-chain output missing from `inputs`) |
| `send_not_built` | SND-12, R9, E33 | Core's refusal: "Bitcoin Core refused: " and the message verbatim; "Build PSBT" enabled again || a Not built that leaves "Build PSBT" disabled |
| `send_review` | SND-13 | outputs, the change marked "Change, back to this setup" (none at `changepos` -1), the fee, the inputs' count and sum; the "Not signed…" text with the any-time parts joined by " or " | |
| `send_review_fee_warning` | SND-13 | fee more than a tenth of the amount: the warning | |
| `send_change_drops_psbt` | SND-9; JS-11 | any field change removes the Review and the PSBT and enables Build; Save never without its Review | |
| `send_save_binary` | SND-14, MD23-13; PMD-4 | the file holds the base64-decoded BIP 174 bytes; default name `unsigned.psbt`; asks before replacing; "Saved to <path>." and the "same coins" line | |
| `send_node_not_reachable_drops_unsaved` | SND-1, SND-9, E18; JS-12; plan review r2 tests I-2 | a PSBT built and not saved, its Review and "Save unsigned PSBT…" on screen; then, with no field change, (a) "Build PSBT" pressed again (§12.3 Build's conditions name no Review, so it is enabled; pressing it is not a field change, so the Review stays while that Build runs: JS-12 drops the PSBT at its reply) and (b) Balance's Refresh pressed (a Balance read), each a case: a reply of row R1, R4, R12 or R13 (each a case) to that job's first call gives Node not reachable: Send disabled with its text, the fields kept as typed, the Review and "Save unsigned PSBT…" gone and no PSBT held; after Retry gives Synced, the check-again text until Check and "Watch this setup" reach Watching again | a Node not reachable that keeps the unsaved PSBT and its Save (row E18's drop missing: the Review and "Save unsigned PSBT…" still on screen after the reply, in both cases; r2's setup, the fields changed and back, removed them before the reply, so it could not see this) |
| `send_one_member_per_psbt` | JS-8 | inputs are never taken from two members | |
| `send_not_signed_documentation` | JS-10, JS-14 | the "same coins" and "Not signed" texts present | |

Regtest rows, `crates/refugium-view/tests/regtest_send.rs` (`#[ignore]`; PMD-1):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `regtest_send_psbt_member_inputs_only` | SND-11, SND-13, SND-14; plan review r3 tests I-4 | fund member (0, 0) at its receive address and at its change address of index 0, build, save; `decodepsbt` of the saved file shows only that member's inputs, the change-chain output among them, the change at member (0, 0)'s change chain, `bip32_derivs` present | inputs matched against the receive descriptor alone (the change-chain output missing) |
| `regtest_send_everything_no_change` | SND-11 | one output, no change || "Send everything" without `subtractFeeFromOutputs` (Core refuses: the inputs do not cover the fee) |
| `regtest_amount_strings_accepted` (gone with A5d) | SND-7 | the spec's accepted and refused strings, run against Core 31.1 exactly as §12.3 "Amounts" lists them || amounts sent as JSON numbers built through `f64` (`0.30000000000000004`, which Core answers "Invalid amount") |

GREEN: every row passes. Commits: RED; GREEN; fold.

#### D23-8. Round close: per-screen checks and the signet walk

Goal: lane U's "Done when, per screen" for every screen this round adds (Node, Create
1 to 5, Restore 1 to 6, Balance, Receive, Send), and the journey walk with Brian.

RED tests, `crates/mr-gui/tests/round_screens.rs` unless named:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `round_screens_contrast` | lane U | text 4.5:1, controls 3:1 on every new screen | |
| `round_screens_min_target` | lane U | every control at least 44 px | |
| `round_screens_keyboard` | lane U | keyboard-only traversal with the focus ring visible | |
| `round_screens_accessible_names` | lane U | every icon-only control named | |
| `round_entry_points` | PMD-6; §4.2.1 Node screen | the start screen shows one "Signet" profile with "Create a setup", "Open a setup from its plates" and "Connect to your node"; the stand-in dashboard, its sidebar and the stand-in wizard steps are reachable only through the existing test hooks; Balance is reached from Restore step 6 (Continue at Watching, moved here from D23-5's `watch_item8_watching`); the Node screen opens from each screen that needs the node while it is not Synced (Create steps 3 and 4, Restore's Check, Balance, Receive, Send; each case named, the node in Not connected and in Node not reachable; moved here from D23-2's `node_screen_only_when_defaults_fail`) | a Node screen opened only before the first Connect (not after Node not reachable, which draft 24 makes the state of a lost node) |
| `round_no_call_on_mock_time` | NODE-1; S1; RCV-7; plan review r1 tests I-2; plan review r2 tests I-1 | with a ScriptedCore that records every call, each round screen in each state below, each case named in its assertion message. At rest (no job runs): the Node screen Synced, Not connected, Node not reachable after a Connect (row N3) with each of reasons U1 to U5 and after a job's reply (row N6) with each of reasons U1 to U7, Node error (N5), and in the state of each of checks 4 to 9 failing (N4); Create step 3 with its path line, and with its not-Synced text ("The path for each seat's key shows once your node is synced (Node: Node not reachable)."); step 4 Minted, and after a Mint ended by row R14 (check 6); Restore step 5 Checked, and after a Check ended by row R14 (check 6); step 6 at Watching, Scanning, Core refused, Import failed and Wallet unusable; Balance with amounts, and with the text of §12.2 item 1 (Node not reachable, row N6), item 2 (the check-again text), item 5 (after a run ended Import failed), item 6 (a read that found `scanning`), item 7 (a read ended by row R14, check 6) and item 8 (no read since the run reached Watching), each a case; Receive at Address ready, and after a Receive read ended by row R14 (check 6); Send with a Review (§12.3 Review), and after a Build ended by row R14 (check 6). In progress (the ScriptedCore holding the job's call open, its reply not given): a Connect from the Node screen (its `getnetworkinfo`); a Check's, a Mint's, a Balance read's, a Receive read's and a Build's `getblockchaininfo`; a run waiting at item 3's wallet-file screen (no call open); Restore step 6 while item 5a's rescan runs, while an import runs, and during an item 7 pass after an import; and Balance, Receive and Send each showing item 3's doubt text (while item 5a's rescan runs) and item 4's run line (while an import runs). In each case the test clock ("Test seams", *Clocks*) and then the Slint testing backend's mock time each advanced by 61 minutes make no call (in progress: the ScriptedCore receives none beside the one it holds open), and change no amount, address or state on screen (where the elapsed-time display shows, its "Elapsed:" line alone changes, from "Elapsed: 0 h 00 min" to "Elapsed: 1 h 01 min": the run's first long call is sent with the test clock at its start). And a source scan, the test reading the files, with `no_timer_in_node_or_models`' four patterns (`thread::sleep`, `recv_timeout`, `slint::Timer`, `Timer::`): under `crates/mr-gui/src/` they occur only in `round_timers.rs` (the elapsed-time redraw and the clipboard clear) and in the base's two files at the base's counts of matching lines, `child.rs` 5 and `launcher.rs` 4 (plan lane A's launch, first-frame and crash-hook timers, which make no Core call; counted at b11fae88 by `scripts/plan-d23-timers.py`); and no file under `crates/mr-gui/ui/` holds a Slint `Timer` element (`Timer {`) | a `slint::Timer` in `mr-gui` that refreshes Balance or Receive, or re-runs a Connect (draft 23's 60-second refresh and 5-second re-runs, or a Connect re-run only while Syncing: a call on mock time), written in `round_timers.rs` (the mock time catches it), in another file under `crates/mr-gui/src/` or added to `child.rs` (the scan catches it), or as a Slint `Timer` element in a `.slint` file (both catch it); and a timer in `round_timers.rs` that calls Core in one state only, each caught by the mock time in its own case: a `getwalletinfo` progress poll while item 5a's rescan runs (draft 23's `watch_5b_progress`, PMD-7n) or while an import runs (draft 23's import poll), state 2a's 5-second re-run (Node not reachable with reason U4), a Balance re-read while its read found `scanning`, and a job re-tried after row R14 ("Press <button> when it has caught up") |
| `xvfb_round_restore_window` (`crates/mr-gui/tests/xvfb.rs`; `#[ignore]`d, run by `scripts/xvfb-tests.sh`) | lane U; plan review r3 build I-1 | a real window, launched with `REFUGIUM_TEST_HOOK=scripted-core-restore-set` ("Test seams"), walks Restore to Watching, opens Balance, which shows the restore set's amounts, and opens Send, enabled | a hook whose ScriptedCore serves no Balance read (Balance shows no amounts and Send stays disabled) |

There is no mockup for these screens (the mockups predate R1), so no screenshot
comparison runs; the screens render the model's texts, which the model tests pin.

Then the **signet walk** (Brian's machine, a synced signet Core 31.1): the
coordinator walks with Brian (user CLAUDE.md, "Walk the journey WITH the user")
through Create with the bacon and zebra records, Restore of the minted card, Receive,
a deposit from a signet faucet, Balance, and Send to a saved PSBT, asking at each step
what Brian holds, what Refugium does, and what else he might do. Findings go to
`design/agent-reports/gui-d23-signet-walk.md`; each divergence is classified as the
directive says, and only one worse than telling the user nothing earns a change.

GREEN: the seven rows pass and the walk's report is committed. Commits: RED; GREEN;
the walk report on its own.

#### D23 gates (every phase close, and every fold)

Every CI job of refugium-wallet, from `.github/workflows/ci.yml` and `g13.yml`, run
locally through the flake devShells where they can be, and otherwise as green CI on
the phase's head:

| Job | Commands | Where |
|---|---|---|
| `linux` | `cargo fmt --all --check`; `cargo nextest run --locked --workspace --all-targets --no-fail-fast`; `cargo test --locked --workspace --doc`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; the same clippy with `--target x86_64-pc-windows-gnu` (each inside `nix develop .#`) | local |
| `windows` | nextest, doc tests and clippy with `--target x86_64-pc-windows-gnu` on a Windows host | CI on the head |
| `policy` | `bash scripts/deny.sh --self-test`; `bash scripts/codec-check.sh`; `bash scripts/codec-check.sh --self-test`; `bash scripts/check-unwrap-deny.sh` | local |
| `xvfb` | `scripts/xvfb-tests.sh` inside `nix develop .#xvfb` | local |
| `g13` | `bash scripts/g13-repro.sh linux-portable windows linux-nix-native` and its G-8 self-test, inside `nix develop .#g13` | CI on the head (self-hosted) |
| `regtest` (new in D23-2) | `scripts/regtest.sh <core-31.1-bin>` and `scripts/regtest.sh <core-26.0-bin>` (each fails when nextest exits non-zero, or when its `Summary` line's run or passed count differs from its `EXPECT_` constant, "Test conventions"); then `test "$(cargo tree --locked -p mr-gui -e normal,build,features --target all \| grep -c test-regtest)" = 0` (the binary's release graph, dev-dependencies excluded, never enables the feature), inside `nix develop .#` | local and CI |

Never `--release` (the profiles are `opt-level = 2` with debug assertions). Capture
each run once to a file and grep it. A phase close also runs its own RED rows by exact
name and quotes each matched count against this lane's table for that phase.
`python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md
--filters D23-<n>` prints, from the phase's tables, the three commands and their
expected counts: rows not `#[ignore]`d, `cargo nextest run --locked --workspace
--no-fail-fast -E '<expr>'`, where `<expr>` joins one `(binary(<file>) & (test(=<name>)
| …))` per test file with `|`; xvfb rows, `nix develop .#xvfb -c scripts/xvfb-tests.sh
-E 'test(=<name>) | …'`; regtest rows, `scripts/regtest.sh` on each Core (its own
count check, "Test conventions"). The phase close runs each printed command and
quotes nextest's `Starting <n> tests` line; a count short of the printed one, or
empty, in any of the three is a FAIL. nextest refuses a `binary(<file>)` that names
no test binary ("operator didn't match any binary names"), so a test file missing or
misnamed fails the command too (`scripts/plan-gate-d23.sh` checks each phase's
expression parses, and that it fails so before its files exist). The signet walk (D23-8) runs on Brian's
machine only.

#### Implementer protocol (D23)

- **Opus implements**, one implementer per phase, in a git worktree under
  `/scratch/code/shibboleth/` (never `/tmp`), on a branch `build/d23-<phase>` off the
  previous phase's merged head.
- **Test-first.** The RED commit holds the phase's RED rows and nothing else that
  makes them pass; each fails (or fails to compile) for the reason its row names. Then
  GREEN. A row that passes at RED is reported, not deleted.
- **Judgement, within the spec.** The implementer chooses names of private items,
  module layout inside the crates fixed above, and Slint layout. It never chooses
  behaviour, text, an order of calls, a state, or a default the spec does not give.
- **STOP and ask** on any point the spec leaves undecided that the phase needs, and
  on any row whose expected value the build contradicts (for example the §8.3 example
  card). A STOP is written to `design/agent-reports/gui-d23-<phase>-stop-<n>.md`
  with: the question, where the spec is silent or contradicts itself (section and
  quote), the options, the implementer's recommendation, and what the phase can
  continue meanwhile. The implementer continues every row the STOP does not touch and
  never picks an option itself.
- **Known open points.** Draft 24's open Minors are assigned to the phase whose
  screen or machine meets them ("D23 follow-up reconciliation"): on entering a phase
  the implementer reads that phase's items; an item the phase cannot build without a
  decision is a STOP, as above. One such point is known (D23-3, a STOP before its
  GREEN; plan review r1 tests M-1, build M-2): the consent tick at step 4 while the
  node is not Synced (disabled with Mint's "Mint waits for …" text, or the consent
  recorded with no job run); neither the spec nor a ruling decides it, and no row
  asserts it. (A re-Mint on a Minted card that ends by row R10 or R14, or that mr
  refuses with code 1 or 2, is decided: rulings MR-2 and MR-3,
  `create_remint_failure_keeps_card`.)
- **No secret** in any test or fixture other than the public signet test wallets.
- After each phase: a mandatory whole-diff adversarial review on the phase's head
  (`design/agent-reports/whole-diff-gui-d23-<phase>.md`), Opus, to 0 Critical / 0
  Important; Minors and Nits to `design/FOLLOWUPS.md` as `deferred-minor`.

#### D23 measurement points (the slim-plan trial)

The coordinator records, per phase, in `design/agent-reports/gui-d23-trial-metrics.md`
(one row per phase, appended at each close), so this trial can be set beside the
mr-codec API build (mnemonic-refugium PR 104, a detailed spec and a zero-judgement
plan):

| Measure | How |
|---|---|
| Commits | RED, GREEN and fold commits, counted from `git log` on the phase branch |
| RED rows | planned (this lane) against written, and rows added by the implementer |
| STOPs | count; per STOP its id, whether the spec was silent or contradictory, and Brian's ruling |
| Undecided points found later | review findings that are spec gaps the implementer filled instead of stopping |
| Review | rounds to 0 C / 0 I; C/I/M/N per round; for each re-review, how many findings came from the previous fold |
| Gate failures | gate runs that failed before the phase's first green gate, by job |
| Size | lines added and removed (`git diff --stat`), tests added |
| Time | wall-clock from branch creation to the phase's merge |

#### D23 journey ids (draft 24)

The plan's journey ids name the rows of the spec's "Journey decisions" tables, in
their order: JC for §8.3, JR for §12.1, JS for §12.3. Plan draft 10 numbers them anew
from draft 24's tables (draft 24 added JC-8 and re-wrote §12.1's table, so draft 9's
JC-8 to JC-11 are JC-9 to JC-12 and draft 9's JR-11 to JR-22 do not carry over).
`python3 scripts/plan-d23-refs.py` regenerates this table from the spec (`--journeys`)
and fails when it differs or a cited id is not in it.

| Id | At | The holder… (spec, verbatim) |
|---|---|---|
| JC-1 | 3 | pastes seed words or an ms1 string into a key field |
| JC-2 | 3 | pastes an mk1 plate instead of a record |
| JC-3 | 3 | gives a record exported at another seat's path or network |
| JC-4 | 3 | changes the preset or a seat's letter after pasting records |
| JC-5 | 3 | pastes a `Vpub`/`zpub`-form key (a wallet's default multisig export) |
| JC-6 | 4 | reads the `--seeds` lines of the Minted kit notes |
| JC-7 | 4 | presses Mint while the node is not Synced |
| JC-8 | 4 | presses Mint while a Restore run (hours, §12.1 step 6) is in progress |
| JC-9 | 4 | presses Mint twice |
| JC-10 | 4 | closes Refugium after Minted, nothing saved |
| JC-11 | 2 | types a name with a comma, colon, `#`, `=` or space |
| JC-12 | 2 | types a letter that is not their seed's block (their initial, or "A") |
| JR-1 | 2 | types the card in capitals, or with the plate's group spaces |
| JR-2 | 2 | pastes an mk1 plate or a seat check into Card strings |
| JR-3 | 2 | leaves Card digest empty |
| JR-4 | 2 | types the set id into Card digest |
| JR-5 | 3 | has only their own kit, which holds no mk1 plate for their own seat |
| JR-6 | 3 | types the plates in another order, unbound |
| JR-7 | 3 | types a plate of another wallet |
| JR-8 | 4 | gives no seat check |
| JR-9 | 4 | copies the seat check with "`--seat-check`" and backticks |
| JR-10 | 5 | runs Check with the node not Synced |
| JR-11 | 6 | already restored this setup in an earlier session |
| JR-12 | 6 | reopens Refugium while Core still scans from an earlier session |
| JR-13 | 6 | has a wallet N on the node made by something else |
| JR-14 | 6 | closes Refugium during the import or the rescan |
| JR-15 | 6 | goes back to steps 1 to 4 while step 6 runs (for example, to add seat checks after "Checked, not every seat tied") |
| JR-16 | 6 | reads the wallet-file screen (item 3) and presses "Back" |
| JR-17 | 5 | after watching one setup, types another card and presses Check |
| JR-18 | after 6 | adds seat checks to the watched setup, presses Check and "Watch this setup" |
| JR-19 | 6 | presses Retry or Check again while Core scans |
| JR-20 | after 6 | restarts Bitcoin Core while Balance, Receive or Send is open |
| JR-21 | after 6 | after "Checked, not every seat tied", goes back to step 4 and adds seat checks; Bitcoin Core restarts before they press Check |
| JR-22 | 1 | edits Port or Cookie file mid-session and does not press Connect |
| JR-23 | 1 | opens step 1 mid-session and connects to another node (another port, or a second datadir) |
| JR-24 | after 6 | leaves Refugium open while the computer sleeps, or while the node loses its peers, then presses Refresh (or Check, Mint, Build PSBT) before Core has caught up |
| JR-25 | after 6 | stops Bitcoin Core and does not start it again |
| JR-26 | after 6 | wants to watch a second setup in the same session |
| JS-1 | Pay to | pastes a mainnet address, or mistypes one |
| JS-2 | Pay to | pastes a testnet address |
| JS-3 | From | has funds only on a taproot (`-tr` preset) member |
| JS-4 | From | has funds only on a member whose every path is locked (a `classic` lockup slot) |
| JS-5 | Pay to | pays to this setup's own address |
| JS-6 | Amount | asks for more than the member holds |
| JS-7 | Fee rate | types 0.5 or 5000 |
| JS-8 | From | wants coins of two members in one PSBT |
| JS-9 | Send | opens Send while Core scans, or while Refugium rescans by itself (§12.1 item 5a) |
| JS-10 | Save | saves twice, or builds again before signing |
| JS-11 | Review | sees a typo in Pay to (or a wrong Amount) on Review, corrects the field |
| JS-12 | Send | restarts Bitcoin Core while Send is open |
| JS-13 | Amount, Fee rate | types a decimal comma ("0,001"), a thousands separator ("1,000"), a sign or an exponent |
| JS-14 | after | expects Refugium to sign or broadcast |

#### D23 coverage of the spec's behaviour tables

Generated from the phase tables above by `python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (row id, test, phase), with the spec's row ids read from UI spec draft 24; `--check` fails when this table is stale or a row has no test. Every row of each table
has at least one test; the totals are under the table.

| Spec table | Row | Tests (phase) |
|---|---|---|
| Checks table (§4.2.1) | CHK-1 | `check_1_cookie_unreadable` (D23-2) |
| Checks table (§4.2.1) | CHK-2 | `check_2_not_reachable` (D23-2); `check_2_http_503_shutting_down` (D23-2) |
| Checks table (§4.2.1) | CHK-2a | `check_2a_starting` (D23-2) |
| Checks table (§4.2.1) | CHK-3 | `check_3_wrong_credentials` (D23-2) |
| Checks table (§4.2.1) | CHK-4 | `check_4_node_too_old` (D23-2); `regtest_core26_checks_pass` (D23-2) |
| Checks table (§4.2.1) | CHK-5 | `check_5_wrong_network` (D23-2) |
| Checks table (§4.2.1) | CHK-6 | `check_6_syncing` (D23-2) |
| Checks table (§4.2.1) | CHK-7 | `check_7_tip_old` (D23-2) |
| Checks table (§4.2.1) | CHK-8 | `check_8_wallets_disabled` (D23-2) |
| Checks table (§4.2.1) | CHK-9 | `check_9_pruned` (D23-2) |
| Checks table (§4.2.1) | CHK-NE | `check_node_error_at_connect` (D23-2) |
| Node not reachable reasons (§4.2.1) | U1 | `check_1_cookie_unreadable` (D23-2); `reply_r12_cookie_unreadable` (D23-2); `regtest_restart_gives_node_not_reachable` (D23-2) |
| Node not reachable reasons (§4.2.1) | U2 | `check_2_not_reachable` (D23-2); `reply_r4_no_reply` (D23-2) |
| Node not reachable reasons (§4.2.1) | U3 | `check_2_http_503_shutting_down` (D23-2); `reply_r4_http_503` (D23-2) |
| Node not reachable reasons (§4.2.1) | U4 | `check_2a_starting` (D23-2); `reply_r2_warmup` (D23-2) |
| Node not reachable reasons (§4.2.1) | U5 | `check_3_wrong_credentials` (D23-2); `reply_r1_http_401` (D23-2) |
| Node not reachable reasons (§4.2.1) | U6 | `reply_r3_wallet_not_found` (D23-2) |
| Node not reachable reasons (§4.2.1) | U7 | `reply_r13_cookie_changed` (D23-2); `regtest_restart_gives_node_not_reachable` (D23-2) |
| Replies after Connect (§4.2.1) | R1 | `reply_r1_http_401` (D23-2); `balance_node_not_reachable` (D23-6) |
| Replies after Connect (§4.2.1) | R2 | `reply_r2_warmup` (D23-2); `balance_node_not_reachable` (D23-6) |
| Replies after Connect (§4.2.1) | R3 | `reply_r3_wallet_not_found` (D23-2); `balance_node_not_reachable` (D23-6) |
| Replies after Connect (§4.2.1) | R4 | `reply_r4_no_reply` (D23-2); `reply_r4_http_503` (D23-2); `regtest_restart_during_import` (D23-5); `balance_node_not_reachable` (D23-6) |
| Replies after Connect (§4.2.1) | R6 | `reply_r6_already_loaded` (D23-2) |
| Replies after Connect (§4.2.1) | R8 | `reply_r8_core_refused` (D23-2) |
| Replies after Connect (§4.2.1) | R9 | `reply_r9_not_built` (D23-2); `send_fields_after_error` (D23-7); `send_not_built` (D23-7) |
| Replies after Connect (§4.2.1) | R10 | `reply_r10_job_error` (D23-2); `create_mint_tip_read_fails` (D23-3); `create_remint_failure_keeps_card` (D23-3); `balance_node_not_reachable` (D23-6); `send_fields_after_error` (D23-7) |
| Replies after Connect (§4.2.1) | R11 | `reply_r11_result_used` (D23-2) |
| Replies after Connect (§4.2.1) | R12 | `cookie_read_before_every_request` (D23-2); `reply_r12_cookie_unreadable` (D23-2); `regtest_restart_gives_node_not_reachable` (D23-2); `watch_item7_cookie_after_last_reply` (D23-5); `regtest_restart_during_import` (D23-5); `balance_node_not_reachable` (D23-6) |
| Replies after Connect (§4.2.1) | R13 | `cookie_read_before_every_request` (D23-2); `reply_r13_cookie_changed` (D23-2); `regtest_restart_gives_node_not_reachable` (D23-2); `watch_item7_cookie_after_last_reply` (D23-5); `balance_node_not_reachable` (D23-6) |
| Replies after Connect (§4.2.1) | R14 | `reply_r14_tip_check` (D23-2); `create_mint_tip_read_fails` (D23-3); `create_consent_tick_is_a_mint` (D23-3); `create_remint_failure_keeps_card` (D23-3); `run_e34_r14_tip_check` (D23-5); `balance_node_not_reachable` (D23-6); `send_fields_after_error` (D23-7) |
| Node states (§4.2.1) | N1 | `node_states_table` (D23-2); `node_screen_only_when_defaults_fail` (D23-2) |
| Node states (§4.2.1) | N2 | `synced_means_checks_1_to_9` (D23-2); `node_states_table` (D23-2) |
| Node states (§4.2.1) | N3 | `check_1_cookie_unreadable` (D23-2); `check_2_not_reachable` (D23-2); `check_2_http_503_shutting_down` (D23-2); `check_2a_starting` (D23-2); `check_3_wrong_credentials` (D23-2); `checks_no_rerun_by_themselves` (D23-2); `node_states_table` (D23-2); `node_screen_only_when_defaults_fail` (D23-2); `node_screen_state_text_and_retry` (D23-2) |
| Node states (§4.2.1) | N4 | `check_5_wrong_network` (D23-2); `check_6_syncing` (D23-2); `check_7_tip_old` (D23-2); `check_8_wallets_disabled` (D23-2); `checks_no_rerun_by_themselves` (D23-2); `node_states_table` (D23-2); `node_screen_state_text_and_retry` (D23-2) |
| Node states (§4.2.1) | N5 | `check_node_error_at_connect` (D23-2); `checks_no_rerun_by_themselves` (D23-2); `node_states_table` (D23-2); `node_screen_state_text_and_retry` (D23-2) |
| Node states (§4.2.1) | N6 | `reply_r12_cookie_unreadable` (D23-2); `reply_r13_cookie_changed` (D23-2); `reply_r1_http_401` (D23-2); `node_states_table` (D23-2); `no_call_without_a_job` (D23-2); `create_waits_when_not_synced` (D23-3); `check_waits_when_not_reachable` (D23-4) |
| Node states (§4.2.1) | N7 | `checks_no_rerun_by_themselves` (D23-2); `node_states_table` (D23-2); `node_screen_state_text_and_retry` (D23-2) |
| Node rules and jobs (§4.2.1) | NODE-1 | `check_2a_starting` (D23-2); `checks_no_rerun_by_themselves` (D23-2); `no_call_without_a_job` (D23-2); `no_timer_in_node_or_models` (D23-2); `watch_item6_no_percentage` (D23-5); `elapsed_display_redraw_no_call` (D23-5); `balance_reads` (D23-6); `receive_same_until_payment` (D23-6); `send_payto_checked_by_build_only` (D23-7); `round_no_call_on_mock_time` (D23-8) |
| Node rules and jobs (§4.2.1) | NODE-2 | `default_cookie_paths` (D23-2) |
| Node rules and jobs (§4.2.1) | NODE-3 | `job_values_latest_connect` (D23-2); `node_screen_state_text_and_retry` (D23-2) |
| Node rules and jobs (§4.2.1) | NODE-4 | `signet_challenge_shown_not_compared` (D23-2); `session_tip_latest_job` (D23-2); `node_screen_state_text_and_retry` (D23-2); `regtest_core26_checks_pass` (D23-2); `create_step3_path_line` (D23-3) |
| Node rules and jobs (§4.2.1) | JOB-1 | `one_core_job_at_a_time` (D23-2); `job_ends_at_its_last_call_or_its_row` (D23-2); `node_screen_state_text_and_retry` (D23-2); `create_step4_mint_disabled` (D23-3); `create_consent_tick_is_a_mint` (D23-3); `check_export_after_verify_only` (D23-4); `check_waits_for_synced` (D23-4); `run_inputs_disabled_per_job` (D23-5); `run_e02_open_step_during_job_disabled` (D23-5); `run_e03_open_step_no_job` (D23-5); `balance_reads` (D23-6); `receive_shown_only_when` (D23-6); `send_build_enabled` (D23-7) |
| Node rules and jobs (§4.2.1) | JOB-2 | `cookie_read_before_every_request` (D23-2); `reply_r14_tip_check` (D23-2); `create_step4_request_tip` (D23-3); `create_consent_tick_is_a_mint` (D23-3); `check_export_after_verify_only` (D23-4); `watch_item7_cookie_after_last_reply` (D23-5); `balance_reads` (D23-6); `receive_api_address_request` (D23-6); `send_build_order` (D23-7) |
| Step 6's run state (§12.1) | E1 | `run_e01_input_change_clears_results` (D23-5); `balance_shown_only_when` (D23-6) |
| Step 6's run state (§12.1) | E2 | `run_inputs_disabled_per_job` (D23-5); `run_e02_open_step_during_job_disabled` (D23-5) |
| Step 6's run state (§12.1) | E3 | `run_e03_open_step_no_job` (D23-5) |
| Step 6's run state (§12.1) | E4 | `run_e04_check` (D23-5) |
| Step 6's run state (§12.1) | E5 | `run_e05_watch_this_setup` (D23-5); `regtest_restore_fresh_watching` (D23-5); `balance_no_amount_read_before_watching` (D23-6) |
| Step 6's run state (§12.1) | E6 | `run_e06_try_again_retry_kept_results` (D23-5) |
| Step 6's run state (§12.1) | E7 | `run_e07_create_the_wallet` (D23-5) |
| Step 6's run state (§12.1) | E8 | `run_e08_back_at_wallet_file_screen` (D23-5); `balance_shown_only_when` (D23-6) |
| Step 6's run state (§12.1) | E9 | `run_e09_wallet_unusable` (D23-5); `regtest_wallet_unusable` (D23-5) |
| Step 6's run state (§12.1) | E11 | `watch_item5a_rescan_by_itself` (D23-5); `run_e11_rescan_by_itself` (D23-5); `regtest_restore_second_session_rescans` (D23-5); `regtest_restart_during_import` (D23-5); `balance_shown_only_when` (D23-6) |
| Step 6's run state (§12.1) | E12 | `run_e12_watching_scanned` (D23-5); `balance_no_amount_read_before_watching` (D23-6) |
| Step 6's run state (§12.1) | E13 | `watch_item7_cookie_after_last_reply` (D23-5); `run_e13_end_without_error` (D23-5); `regtest_restore_fresh_watching` (D23-5); `regtest_restore_second_session_rescans` (D23-5); `balance_no_amount_read_before_watching` (D23-6) |
| Step 6's run state (§12.1) | E14 | `run_e14_import_failed` (D23-5) |
| Step 6's run state (§12.1) | E18 | `create_waits_when_not_synced` (D23-3); `create_minted_kept_on_node_change` (D23-3); `check_waits_when_not_reachable` (D23-4); `watch_item7_cookie_after_last_reply` (D23-5); `run_e18_node_not_reachable` (D23-5); `regtest_restart_during_import` (D23-5); `balance_shown_only_when` (D23-6); `balance_node_not_reachable` (D23-6); `send_node_not_reachable_drops_unsaved` (D23-7) |
| Step 6's run state (§12.1) | E20 | `run_e20_r6_loaded` (D23-5); `regtest_restore_loading_and_loaded` (D23-5) |
| Step 6's run state (§12.1) | E22 | `run_e22_r8_core_refused` (D23-5); `regtest_restore_loading_and_loaded` (D23-5) |
| Step 6's run state (§12.1) | E23 | `run_e23_r11_result_used` (D23-5) |
| Step 6's run state (§12.1) | E24 | `create_mint_tip_read_fails` (D23-3); `create_remint_failure_keeps_card` (D23-3); `run_e24_r10_job_error` (D23-5); `balance_shown_only_when` (D23-6); `balance_node_not_reachable` (D23-6); `send_fields_after_error` (D23-7) |
| Step 6's run state (§12.1) | E25 | `create_minted_kept_on_node_change` (D23-3); `check_waits_when_not_reachable` (D23-4); `run_e25_connect` (D23-5); `regtest_restart_during_import` (D23-5); `balance_shown_only_when` (D23-6) |
| Step 6's run state (§12.1) | E26 | `run_e26_r11_no_run` (D23-5) |
| Step 6's run state (§12.1) | E29 | `run_e29_other_setup` (D23-5) |
| Step 6's run state (§12.1) | E30 | `watch_item5_scanning` (D23-5); `run_e30_scanning` (D23-5); `regtest_scanning_ends_run` (D23-5) |
| Step 6's run state (§12.1) | E33 | `run_e33_r9_not_built` (D23-5); `send_fields_after_error` (D23-7); `send_not_built` (D23-7) |
| Step 6's run state (§12.1) | E34 | `create_mint_tip_read_fails` (D23-3); `create_consent_tick_is_a_mint` (D23-3); `create_remint_failure_keeps_card` (D23-3); `run_e34_r14_tip_check` (D23-5); `balance_shown_only_when` (D23-6); `balance_node_not_reachable` (D23-6); `send_fields_after_error` (D23-7) |
| Session (§12.1) | FACTS | `watch_item4_sets_session_setup` (D23-5); `run_facts_session` (D23-5) |
| Session (§12.1) | ONE-1 | `watch_item4_sets_session_setup` (D23-5); `run_e05_watch_this_setup` (D23-5); `run_e29_other_setup` (D23-5); `run_one_setup_mint_free` (D23-5) |
| Session (§12.1) | ELAP-1 | `elapsed_display_text` (D23-5); `elapsed_display_redraw_no_call` (D23-5) |
| Step 5 states (§12.1) | S5-1 | `check_s5_1_checked` (D23-4) |
| Step 5 states (§12.1) | S5-2 | `check_s5_2_not_every_seat_tied` (D23-4) |
| Step 5 states (§12.1) | S5-3 | `check_s5_3_nothing_to_watch` (D23-4) |
| Step 5 states (§12.1) | S5-4 | `check_s5_4_export_refused` (D23-4) |
| Step 5 states (§12.1) | S5-5 | `check_missing_plate_refused_at_verify` (D23-4); `check_s5_5_verify_refused` (D23-4) |
| Balance and Receive (§12.2) | BAL-1 | `balance_shown_only_when` (D23-6); `balance_uses_kept_results_export` (D23-6); `balance_no_amount_read_before_watching` (D23-6); `balance_node_not_reachable` (D23-6); `receive_shown_only_when` (D23-6); `send_disabled_states` (D23-7) |
| Balance and Receive (§12.2) | BAL-2 | `amounts_from_decimal_text` (D23-6) |
| Balance and Receive (§12.2) | BAL-3 | `balance_filter_and_split` (D23-6); `regtest_balance_split` (D23-6) |
| Balance and Receive (§12.2) | BAL-4 | `balance_member_rows` (D23-6); `regtest_balance_split` (D23-6) |
| Balance and Receive (§12.2) | BAL-5 | `balance_getbalances_line` (D23-6) |
| Balance and Receive (§12.2) | BAL-6 | `balance_reads` (D23-6); `balance_no_amount_read_before_watching` (D23-6) |
| Balance and Receive (§12.2) | RCV-0 | `receive_shown_only_when` (D23-6) |
| Balance and Receive (§12.2) | RCV-1 | `receive_descriptor_r` (D23-6) |
| Balance and Receive (§12.2) | RCV-2 | `receive_smallest_unused_index` (D23-6); `receive_no_unused_address` (D23-6); `regtest_receive_pay_next_index` (D23-6) |
| Balance and Receive (§12.2) | RCV-3 | `receive_api_address_request` (D23-6) |
| Balance and Receive (§12.2) | RCV-4 | `receive_address_ready` (D23-6); `receive_addresses_disagree` (D23-6); `receive_mr_refusal` (D23-6); `regtest_receive_pay_next_index` (D23-6) |
| Balance and Receive (§12.2) | RCV-5 | `receive_address_ready` (D23-6); `receive_not_tied_repeats_line` (D23-6) |
| Balance and Receive (§12.2) | RCV-6 | `receive_copy_clipboard_rule` (D23-6) |
| Balance and Receive (§12.2) | RCV-7 | `receive_same_until_payment` (D23-6); `regtest_receive_pay_next_index` (D23-6); `round_no_call_on_mock_time` (D23-8) |
| Balance and Receive (§12.2) | RCV-8 | `receive_open_rows_never` (D23-6) |
| Send (§12.3) | SND-1 | `send_disabled_states` (D23-7); `send_node_not_reachable_drops_unsaved` (D23-7) |
| Send (§12.3) | SND-3 | `send_from_list` (D23-7); `send_from_none` (D23-7); `ts_from_taproot_on` (D23-7); `send_from_no_anytime_greyed` (D23-7); `send_from_taproot_locked` (D23-7) |
| Send (§12.3) | SND-4 | `send_payto_invalid` (D23-7); `send_payto_checked_by_build_only` (D23-7); `send_payto_trim` (D23-7) |
| Send (§12.3) | SND-5 | `send_amount_field` (D23-7); `send_everything` (D23-7) |
| Send (§12.3) | SND-6 | `send_fee_field` (D23-7) |
| Send (§12.3) | SND-7 | `send_amount_strings` (D23-7); `regtest_amount_strings_accepted` (D23-7) (gone with A5d) |
| Send (§12.3) | SND-8 | `send_payto_getaddressinfo_on_n` (D23-7); `send_payto_ismine_warning` (D23-7) |
| Send (§12.3) | SND-9 | `send_payto_invalid` (D23-7); `send_build_enabled` (D23-7); `send_build_order` (D23-7); `send_fields_after_error` (D23-7); `send_build_sum_changed` (D23-7); `send_change_drops_psbt` (D23-7); `send_node_not_reachable_drops_unsaved` (D23-7) |
| Send (§12.3) | SND-10 | `send_build_order` (D23-7); `send_change_address` (D23-7) |
| Send (§12.3) | SND-11 | `send_everything` (D23-7); `send_call_arguments` (D23-7); `regtest_send_psbt_member_inputs_only` (D23-7); `regtest_send_everything_no_change` (D23-7) |
| Send (§12.3) | SND-12 | `send_not_built` (D23-7) |
| Send (§12.3) | SND-13 | `send_review` (D23-7); `send_review_fee_warning` (D23-7); `regtest_send_psbt_member_inputs_only` (D23-7) |
| Send (§12.3) | SND-14 | `send_save_binary` (D23-7); `regtest_send_psbt_member_inputs_only` (D23-7) |
| Create journeys (§8.3) | JC-1 | `create_step3_seed_refused` (D23-3) |
| Create journeys (§8.3) | JC-2 | `create_step3_mk1_plate_accepted` (D23-3) |
| Create journeys (§8.3) | JC-3 | `create_step4_wrong_path_refusal` (D23-3) |
| Create journeys (§8.3) | JC-4 | `create_keys_cleared_on_step1_change` (D23-3); `create_key_cleared_on_letter_change` (D23-3) |
| Create journeys (§8.3) | JC-5 | `create_step3_slip132_refused` (D23-3) |
| Create journeys (§8.3) | JC-6 | `create_step4_minted_seeds_legend` (D23-3) |
| Create journeys (§8.3) | JC-7 | `create_step4_mint_disabled` (D23-3) |
| Create journeys (§8.3) | JC-8 | `create_step4_mint_disabled` (D23-3) |
| Create journeys (§8.3) | JC-9 | `create_step4_mint_twice` (D23-3) |
| Create journeys (§8.3) | JC-10 | `create_close_question_unsaved` (D23-3) |
| Create journeys (§8.3) | JC-11 | `create_step2_role_values` (D23-3) |
| Create journeys (§8.3) | JC-12 | `create_step2_letter_table` (D23-3); `create_step4_typed_letter_amber` (D23-3) |
| Restore journeys (§12.1) | JR-1 | `restore_card_capitals_and_spaces` (D23-4) |
| Restore journeys (§12.1) | JR-2 | `restore_card_line_mr1` (D23-4) |
| Restore journeys (§12.1) | JR-3 | `restore_digest_empty_allowed` (D23-4) |
| Restore journeys (§12.1) | JR-4 | `restore_set_id_in_digest` (D23-4) |
| Restore journeys (§12.1) | JR-5 | `check_missing_plate_refused_at_verify` (D23-4) |
| Restore journeys (§12.1) | JR-6 | `check_plates_unbound_any_order` (D23-4) |
| Restore journeys (§12.1) | JR-7 | `check_plate_of_another_wallet` (D23-4) |
| Restore journeys (§12.1) | JR-8 | `check_s5_2_not_every_seat_tied` (D23-4) |
| Restore journeys (§12.1) | JR-9 | `restore_seat_check_entries` (D23-4) |
| Restore journeys (§12.1) | JR-10 | `check_waits_for_synced` (D23-4) |
| Restore journeys (§12.1) | JR-11 | `watch_item5a_rescan_by_itself` (D23-5); `run_e11_rescan_by_itself` (D23-5); `regtest_restore_second_session_rescans` (D23-5) |
| Restore journeys (§12.1) | JR-12 | `watch_item5_scanning` (D23-5); `run_e30_scanning` (D23-5); `regtest_scanning_ends_run` (D23-5) |
| Restore journeys (§12.1) | JR-13 | `watch_item4_wallet_unusable` (D23-5); `regtest_wallet_unusable` (D23-5) |
| Restore journeys (§12.1) | JR-14 | `run_e30_scanning` (D23-5); `run_e11_rescan_by_itself` (D23-5) |
| Restore journeys (§12.1) | JR-15 | `run_e02_open_step_during_job_disabled` (D23-5) |
| Restore journeys (§12.1) | JR-16 | `run_e08_back_at_wallet_file_screen` (D23-5) |
| Restore journeys (§12.1) | JR-17 | `run_e29_other_setup` (D23-5) |
| Restore journeys (§12.1) | JR-18 | `run_e12_watching_scanned` (D23-5); `run_journey_seat_checks_same_setup` (D23-5) |
| Restore journeys (§12.1) | JR-19 | `watch_item5_scanning` (D23-5); `run_e22_r8_core_refused` (D23-5) |
| Restore journeys (§12.1) | JR-20 | `run_e18_node_not_reachable` (D23-5); `balance_node_not_reachable` (D23-6) |
| Restore journeys (§12.1) | JR-21 | `run_e18_node_not_reachable` (D23-5); `run_journey_seat_checks_then_restart` (D23-5) |
| Restore journeys (§12.1) | JR-22 | `job_values_latest_connect` (D23-2) |
| Restore journeys (§12.1) | JR-23 | `run_e25_connect` (D23-5) |
| Restore journeys (§12.1) | JR-24 | `reply_r14_tip_check` (D23-2); `run_e34_r14_tip_check` (D23-5) |
| Restore journeys (§12.1) | JR-25 | `no_call_without_a_job` (D23-2); `run_e18_node_not_reachable` (D23-5) |
| Restore journeys (§12.1) | JR-26 | `run_e29_other_setup` (D23-5) |
| Send journeys (§12.3) | JS-1 | `send_payto_invalid` (D23-7) |
| Send journeys (§12.3) | JS-2 | `send_payto_testnet_address` (D23-7) |
| Send journeys (§12.3) | JS-3 | `ts_from_taproot_on` (D23-7) |
| Send journeys (§12.3) | JS-4 | `send_from_no_anytime_greyed` (D23-7) |
| Send journeys (§12.3) | JS-5 | `send_payto_ismine_warning` (D23-7) |
| Send journeys (§12.3) | JS-6 | `send_amount_field` (D23-7) |
| Send journeys (§12.3) | JS-7 | `send_fee_field` (D23-7) |
| Send journeys (§12.3) | JS-8 | `send_one_member_per_psbt` (D23-7) |
| Send journeys (§12.3) | JS-9 | `send_disabled_states` (D23-7) |
| Send journeys (§12.3) | JS-10 | `send_not_signed_documentation` (D23-7) |
| Send journeys (§12.3) | JS-11 | `send_change_drops_psbt` (D23-7) |
| Send journeys (§12.3) | JS-12 | `send_node_not_reachable_drops_unsaved` (D23-7) |
| Send journeys (§12.3) | JS-13 | `send_amount_field` (D23-7); `send_fee_field` (D23-7) |
| Send journeys (§12.3) | JS-14 | `send_not_signed_documentation` (D23-7) |

Totals: Checks table (§4.2.1): 11 rows, 13 row-test links; Node not reachable reasons (§4.2.1): 7 rows, 14 row-test links; Replies after Connect (§4.2.1): 12 rows, 39 row-test links; Node states (§4.2.1): 7 rows, 34 row-test links; Node rules and jobs (§4.2.1): 6 rows, 40 row-test links; Step 6's run state (§12.1): 24 rows, 68 row-test links; Session (§12.1): 3 rows, 8 row-test links; Step 5 states (§12.1): 5 rows, 6 row-test links; Balance and Receive (§12.2): 15 rows, 31 row-test links; Send (§12.3): 13 rows, 36 row-test links; Create journeys (§8.3): 12 rows, 14 row-test links; Restore journeys (§12.1): 26 rows, 38 row-test links; Send journeys (§12.3): 14 rows, 15 row-test links.

#### D23 rows removed by draft 24

Every draft 9 row whose spec text draft 24 deleted, with the rule that deleted it and
the row that now pins what is left, if any. Spec ids draft 24 removed, and so dropped
from the coverage table: CHK-10 (check 10), R0, R5 and R7 (replies), E10, E15, E16, E17,
E19, E21, E27 and E28 (run state), and the plan id SND-2; draft 9's journey ids JR-11
to JR-22 are renumbered ("D23 journey ids").

| Draft 9 row (phase) | Removed by | Replaced by |
|---|---|---|
| `check_10_scanning` (D23-2) | S1: check 10 is gone; a Balance read's `getwalletinfo` tests `scanning` (§12.2 Reads) | `balance_reads` (D23-6) |
| `check_10_not_during_reconnecting_or_run` (D23-2) | S1: no check 10, no Reconnecting | `one_core_job_at_a_time`, `no_call_without_a_job` (D23-2) |
| `checks_6_7_rerun` (D23-2) | S1: no state re-runs by itself; PMD-7m superseded | `checks_no_rerun_by_themselves` (D23-2) |
| `reply_r0_in_flight_at_reconnecting`, `reply_r0_in_flight_at_connect` (D23-2) | row R0 removed: no call is in flight outside its job (§4.2.1 "One Core job at a time") | `job_ends_at_its_last_call_or_its_row` (D23-2) |
| `reply_r5_wallet_already_loading` (D23-2) | row R5 removed: "Wallet already loading." is row R8 (MD24-7) | `reply_r8_core_refused` (D23-2) |
| `reply_r7_currently_rescanning` (D23-2) | row R7 removed: "currently rescanning" is row R8 (MD24-7) | `reply_r8_core_refused` (D23-2) |
| `reply_r10_node_error` (D23-2) | row R10 rewritten: the job ends, the node state stays Synced, no Node error after a Connect (MD24-9) | `reply_r10_job_error` (D23-2) |
| `reply_r10_retry_states_by_checks_table` (D23-2) | MD24-9: R10 has no Retry (the job's own button) | none |
| `reconnecting_pauses_everything`, `reconnecting_reruns_checks_every_5s`, `reconnecting_end_runs_no_step6`, `giveup_after_10_minutes` (D23-2, `reconnect.rs`) | S1: no Reconnecting, no give-up clock | `node_states_table`, `no_call_without_a_job`, `no_timer_in_node_or_models` (D23-2, `jobs.rs`) |
| `regtest_restart_gives_reconnecting` (D23-2) | S1 and review r1 I-2 of draft 24 (rows R12, R13) | `regtest_restart_gives_node_not_reachable` (D23-2) |
| `regtest_no_signet_challenge_on_regtest` (D23-2) | I-4 of draft 24: the challenge needs no call; regtest has no `signet_challenge` | `regtest_core26_checks_pass`, `signet_challenge_shown_not_compared` (D23-2) |
| `create_waits_while_reconnecting` (D23-3) | S1 | `create_waits_when_not_synced` (D23-3) |
| `create_minted_kept_while_reconnecting` (D23-3) | S1 | `create_minted_kept_on_node_change` (D23-3) |
| `check_waits_while_reconnecting` (D23-4) | S1 | `check_waits_when_not_reachable` (D23-4) |
| `watch_item6_progress` (D23-5) | S1 and MD24-2: no progress poll; a local elapsed-time display | `watch_item6_no_percentage`, `elapsed_display_text` (D23-5) |
| `watch_5b_and_rescan_txcount` (D23-5) | S2: no Rescan button; draft 24's item 5a is draft 23's 5b | `watch_5a_txcount` (D23-5) |
| `watch_5b_progress` (D23-5) | S1: no poll; PMD-7n superseded | `watch_item6_no_percentage` (D23-5) |
| `watch_poll_replies` (D23-5) | S1: no poll; PMD-7l superseded | none |
| `run_e10_earlier_scan` (D23-5) | S2: row E10 removed, no "Watching, earlier scan" | `run_e11_rescan_by_itself` (D23-5) |
| `run_e11_import_unfinished_5b` (D23-5) | S3: no "N import unfinished"; row E11 is now item 5a's rescan | `run_e11_rescan_by_itself` (D23-5) |
| `run_e12_scanned_5c` (D23-5) | row E12 is now item 5b | `run_e12_watching_scanned` (D23-5) |
| `run_e15_rescan` (D23-5) | S2: row E15 removed, no Rescan | none |
| `run_e16_reconnecting_ends`, `run_e17_giveup`, `run_e28_giveup_retry` (D23-5) | S1: rows E16, E17 and E28 removed | `run_e25_connect` (D23-5) |
| `run_e18_reconnecting_starts` (D23-5) | S1: row E18 is now Node not reachable | `run_e18_node_not_reachable` (D23-5) |
| `run_e19_r5_loading`, `run_e21_r7_rescanning` (D23-5) | S1 and MD24-7: rows E19 and E21 removed | `run_e22_r8_core_refused` (D23-5) |
| `run_e24_r9_r10_no_run` (D23-5) | row E24 split: R10 (E24) and R9 (E33) | `run_e24_r10_job_error`, `run_e33_r9_not_built` (D23-5) |
| `run_e27_r0_dropped` (D23-5) | row E27 removed with R0 | none |
| `run_facts_per_wallet` (D23-5) | S3: one set of session facts | `run_facts_session` (D23-5) |
| `regtest_restore_second_session_earlier_scan` (D23-5) | S2 | `regtest_restore_second_session_rescans` (D23-5) |
| `regtest_rescan_during_import` (D23-5) | S1 and MD24-7: row E21 removed | `regtest_scanning_ends_run` (D23-5) |
| `balance_amounts_while_watching` (D23-6) | PMD-7o folded into §12.2 "What Balance shows" | `balance_shown_only_when` (D23-6) |
| `balance_no_amounts_during_rescan` (D23-6) | S2: no Rescan; PMD-7p generalised as §12.2 items 3 and 4 | `balance_shown_only_when` (D23-6) |
| `balance_refresh` (D23-6) | S1: no 60-second refresh; MD24-5 | `balance_reads` (D23-6) |
| `balance_rescan` (D23-6) | S2: no Rescan button | `balance_no_amount_read_before_watching` (D23-6) |
| `balance_amber_earlier_scan` (D23-6) | S2: no "Watching, earlier scan" | `balance_shown_only_when` item 3 (D23-6) |
| `balance_r1_text` (D23-6) | S1 | `balance_node_not_reachable` (D23-6) |
| `receive_hidden_while_check10_fails` (D23-6) | S1: no check 10 | `receive_shown_only_when` (D23-6) |
| `receive_amber_earlier_scan` (D23-6) | S2 | `receive_shown_only_when` (D23-6) |
| `send_amber_earlier_scan` (D23-7) | S2 (and SND-2 with it) | `send_disabled_states` (D23-7) |
| `send_payto_checked_blur_and_build` (D23-7) | S1: Pay to is checked by Build only (MD24-10) | `send_payto_checked_by_build_only` (D23-7) |
| `send_reconnecting_drops_unsaved` (D23-7) | S1 | `send_node_not_reachable_drops_unsaved` (D23-7) |

#### D23 follow-up reconciliation

Every open item of `ui-spec-d23-r1-deferred-minors` to `ui-spec-d23-r11-deferred-minors`,
`ui-spec-d23-r9-must-decide` and the three draft 24 entries
(`ui-spec-d24-r1-node-restore-deferred-minors`,
`ui-spec-d24-r1-create-balance-send-deferred-minors`,
`ui-spec-d24-r2-node-restore-deferred-minors`). **Assigned**: built in that phase, with
the named test, as the reading draft 24 already gives. **PMD-7x**: ruled by Brian
2026-10-19 (below) and still standing; built in that phase to the ruling. **Folded**:
draft 24's body text now says it; the named test pins it. **Deferred-minor**: spec text
with no build effect, or a change to decided behaviour that fails closed; draft 24 is
frozen, so it stays deferred, owned by the D23 phase whose screen or machine meets it
(the phase's implementer reads it on entering the phase and raises a STOP only if the
phase cannot be built without a decision; the phase's whole-diff review re-grades
it). The owning phase "UI spec draft 24" of draft 9's table has passed; the GUI plan
re-fold onto draft 24 (2026-10-19) re-owned each such item, and each item of the draft 24
entries, here. **Settled by draft 24**: the spec text the item was about is gone, by
the rule named. **Closed**: an earlier fold closed it; the named test confirms.

| Item | Disposition | Phase | Test |
|---|---|---|---|
| r1 create M-1 (§8.4 "unchanged" vs "cited") | Deferred-minor (spec text) | D23-3 | none |
| r1 create M-2 (Guided consent detection) | Assigned: a refusal "names" a consent when its `mr: ` line contains that flag | D23-3 | `create_step4_consents`, `create_step4_guided_consent_text` |
| r1 create M-3 (sibling form) | Folded (PMD-2: §8.3 step 2, no sibling list) | D23-3 | `create_step2_sibling_list` |
| r1 create M-4 (Mint waits for Synced) | Deferred-minor (decided; fails closed) | D23-3 | none |
| r1 create M-5 (file-entropy ruling only in the header) | Deferred-minor (spec text; Refugium takes no entropy) | D23-3 | none |
| r1 create N-1 (example omits `--template-preset`) | Assigned: the example test names `owner-heir` | D23-0 | `api_create_spec_example_card` |
| r1 restore M1 (several member (0, 0) descriptors) | PMD-7a | D23-6 | `receive_descriptor_r` |
| r1 restore M2 (legend lacks four flags) | Deferred-minor (spec text; the panel shows mr's text) | D23-4 | none |
| r1 restore M3 (`-keypool` prerequisite) | Deferred-minor (spec text; export prints it in the panel) | D23-5 | none |
| r1 restore M4 (`txcount` over several import calls) | Assigned: before the first call, after the last | D23-5 | `watch_item7_rescan_rule` |
| r1 restore M5 (digest spaces) | Assigned: sent as its 16 digits | D23-4 | `restore_digest_sent_without_spaces` |
| r1 restore M6 (no member (0, 0) descriptor) | PMD-7b | D23-6, D23-7 | `receive_descriptor_r`, `send_change_address` |
| r1 send M-1 (Windows cookie order) | Folded (PMD-7c: §4.2.1 Cookie file) | D23-2 | `default_cookie_paths` |
| r1 send M-2 (check 1's `rpcauth` wording) | Closed: reason U1's text names the cookie file only (§4.2.1) | D23-2 | `check_1_cookie_unreadable` |
| r1 send M-3 (`getaddressinfo` endpoint) | Assigned: on wallet N, as every wallet call of the round | D23-7 | `send_payto_getaddressinfo_on_n` |
| r2 create M-1 (`-tr` offered, Send refuses it) | Deferred-minor (spec text) | D23-3 | none |
| r2 create M-2 (sibling tick wording) | Deferred-minor (spec text) | D23-3 | none |
| r2 create M-3 (legend lines; step 2 complete) | Legend part Deferred-minor; completeness PMD-7d | D23-3 | `create_step2_complete` |
| r2 create N-1 (create's `--keys` legend names Restore's field) | Deferred-minor (spec text) | D23-3 | none |
| r2 restore M1 (locked outputs) | Deferred-minor (Refugium locks nothing) | D23-6 | none |
| r2 restore M2 (`txcount` "before" for 5b and Rescan) | Assigned for item 5a: before its first `rescanblockchain`; the Rescan part settled by draft 24 (S2) | D23-5 | `watch_5a_txcount` |
| r2 restore M3 ("N import unfinished" after a lost connection) | Settled by draft 24 (S3: no "N import unfinished"; "scanned" is cleared when an import starts) | none | none |
| r2 restore M4 (blank lines refused) | Folded (PMD-7e: §12.1 "What each field accepts") | D23-4 | `restore_blank_lines` |
| r2 restore M5 (`loadwallet` catch-up has no text) | Deferred-minor (UX text) | D23-5 | none |
| r2 restore M6 (no `mk repair` legend) | Deferred-minor (spec text) | D23-4 | none |
| r2 send M-1 (`fee`, `value` as decimal text) | Assigned: "every amount Core returns" (§12.2) | D23-6 | `amounts_from_decimal_text` |
| r2 send M-2 ("quorum path only" wording) | Deferred-minor (spec text) | D23-7 | none |
| r2 send M-3 (Send call with no reply) | Closed by row R4 (every call) | D23-2 | `reply_r4_no_reply` |
| r2 send M-4 (no default cookie) | Settled by draft 24 (§4.2.1 Cookie file, review r1 I-5); PMD-7f superseded | D23-2 | `default_cookie_paths` |
| r2 send N-1 (`tr(` and no any-time part) | PMD-7g | D23-7 | `send_from_taproot_locked` |
| r3 create M-1 (fingerprint `00000000` record) | Deferred-minor (mr refuses; fails closed) | D23-3 | none |
| r3 create M-2 (`@j=@j=`) | PMD-7h | D23-3 | `create_step3_key_normalisation` |
| r3 create M-3 (`--network main` legend) | Deferred-minor (spec text) | D23-3 | none |
| r3 create N-1 (letter table from `block_table()`) | Assigned: rendered from the call, pinned by a test | D23-3 | `create_step2_letter_table` |
| r3 restore M1 (unbound plates, no hint) | Deferred-minor (spec text) | D23-4 | none |
| r3 send M-1 (checks 1 to 9 only at Connect) | Settled by draft 24 (S1: no background watching; R14 checks 5 to 7 at each job's start) | none | none |
| r3 send M-2 (check 10 triggers for Send) | Settled by draft 24 (S1: no check 10; Send follows Balance's read) | none | none |
| r3 send M-3 (change derived with "Send everything") | Deferred-minor (decided order; fails closed) | D23-7 | none |
| r3 send N-1 (change step reuses Receive's text) | Deferred-minor (spec text) | D23-7 | none |
| r4 create M-1 (create's `--keys` legend) | Deferred-minor (spec text) | D23-3 | none |
| r4 create M-2 (Minted `--seeds` legend names argv seeds) | Deferred-minor (secret handling, never gates; waits on `mr-create-seeds-from-file`) | D23-3 | none |
| r4 create M-3 (SLIP-132 check after trimming) | PMD-7h | D23-3 | `create_step3_key_normalisation` |
| r4 restore M1 (record refusal names kit notes) | Deferred-minor (spec text) | D23-4 | none |
| r4 restore M2 (whitespace rule per line) | Assigned: per value, each card line a value | D23-1 | `whitespace_rule_per_value` |
| r4 restore M3 (an interrupted import's 5a text) | Settled by draft 24 (S1 and S3: no "N import unfinished"; Node not reachable clears "scanned") | none | none |
| r4 send M-1 (Not built wording not adopted) | Closed by row R10 (rewritten by MD24-9: the job's error, the node state Synced) | D23-2 | `reply_r10_job_error` |
| r4 send M-2 (`u64` overflow) | Assigned: a value past `u64` is more than the maximum: the field's text | D23-7 | `send_amount_field`, `send_fee_field` |
| r4 send M-3 ("Change connection…" after the give-up) | Settled by draft 24 (S1: no give-up) | none | none |
| r4 send M-4 (Pay to spaces) | PMD-7s | D23-7 | `send_payto_trim` |
| r4 send N-1 (whole part 0) | Assigned: §12.3's own example `"0.00150000"` | D23-7 | `send_amount_strings` |
| r5 create M-1 (Advanced to Guided) | PMD-7i | D23-3 | `create_step1_advanced_to_guided` |
| r5 create N-1 ("Cleared" text lifetime) | PMD-7j | D23-3 | `create_cleared_text_lifetime` |
| r5 restore M1 (the give-up text during start-up) | Settled by draft 24 (S1, MD24-1: reason U4 says Core is starting) | none | none |
| r5 restore M2 (R8's shutdown parenthetical) | Deferred-minor (spec text; item 7 always runs after an import, and the cookie read after it, row R13) | D23-5 | none |
| r5 restore M3 (HTTP 503) | Folded (PMD-7k: row R4 and reason U3) | D23-2 | `reply_r4_http_503`, `check_2_http_503_shutting_down` |
| r5 send M-1 (the give-up text) | Settled by draft 24 (S1, MD24-1) | none | none |
| r5 send M-2 (R10 during Build) | Assigned: "after a refusal or error the fields are editable again" (§12.3 Build) | D23-7 | `send_fields_after_error` |
| r5 send M-3 (input change during a run) | Closed by the r5 fold (inputs disabled while a job runs) | D23-5 | `run_e02_open_step_during_job_disabled` |
| r6 restore M1 (poll replies during an import) | Settled by draft 24 (S1: no poll); PMD-7l superseded | none | none |
| r6 send M-1 (states 6 and 7 re-run) | Settled by draft 24 (S1: Retry only); PMD-7m superseded | none | none |
| r6 send M-2 (Amount equal to the sum) | Deferred-minor (advice text) | D23-7 | none |
| r6 send M-3 (`getaddressinfo` on N) | Assigned (as r1 send M-3) | D23-7 | `send_payto_getaddressinfo_on_n` |
| r7 restore M1 (the end screen of a Rescan) | Settled by draft 24 (S2: no Rescan button) | none | none |
| r7 restore M2 (5b's first rescan has no progress) | Settled by draft 24 (S1, MD24-2: no poll; the elapsed-time display); PMD-7n superseded | none | none |
| r7 restore M3 (step 1 during a run) | Closed by the r8 fold (row E2 covers step 1) | D23-5 | `run_e02_open_step_during_job_disabled` |
| r8 restore M1 (second Rescan) | Settled by draft 24 (S2: no Rescan button) | none | none |
| r8 restore M2 (§12.2 after E4) | Assigned: the kept results' export (§4.2.1 "Step 6's kept results") | D23-6 | `balance_uses_kept_results_export` |
| r8 restore M3 (Check during a Rescan) | Closed by the r8 fold (Check is a job under (A)); its Rescan part settled by draft 24 (S2) | D23-5 | `run_e04_check` |
| r9 must-decide (Check as a job) | Closed by the r9 fold (Check is a job under (A), §4.2.1 jobs table) | D23-5 | `run_e04_check`, `run_e02_open_step_during_job_disabled` |
| r9 restore M1 (Receive without kept results) | Assigned: R from the kept results' export | D23-6 | `receive_descriptor_r` |
| r9 restore M2 (Balance after a failed run) | Folded (PMD-7o: §12.2 "What Balance shows", the latest run ended at Watching) | D23-6 | `balance_shown_only_when` |
| r9 restore M3 (amounts between the passes of a rescan) | Folded (PMD-7p, generalised: §12.2 items 3 and 4) | D23-6 | `balance_shown_only_when` |
| r9 restore M4 (R10's Retry content failures) | Settled by draft 24 (MD24-9: R10 has no Retry) | none | none |
| r10 restore M1 (row E18 and a running mr worker) | Settled by draft 24 (ruling (A) and S1: E18 comes only from a call's reply, never during an mr call) | none | none |
| r10 restore N1 (fold record text) | Deferred-minor (no build effect) | D23-5 | none |
| r11 restore M1 (E4 and E24's "state before Check") | Assigned: step 5's state and results from before that Check was pressed (row E24) | D23-5 | `run_e24_r10_job_error` |
| r11 restore M2 (when Check is enabled after E24) | Settled by draft 24 (MD24-9: enabled again at once) | none | none |
| r11 restore N1 (Set id lines after E24) | PMD-7q | D23-5 | `run_e24_r10_job_error` |
| d24 r1 node-restore M-1 (U5's "Press Retry" for another datadir's cookie) | Deferred-minor (advice text; fails closed) | D23-2 | none |
| d24 r1 node-restore M-2 (U1 for a cookie Core's user alone can read) | Deferred-minor (advice text) | D23-2 | none |
| d24 r1 node-restore M-3 (Wallet unusable's "rename or unload") | Deferred-minor (advice text) | D23-5 | none |
| d24 r1 node-restore M-4 (§4.2's v1 progress bullets) | Deferred-minor (v1 text; §4.2.1 binds this round) | D23-5 | none |
| d24 r1 node-restore M-5 (step 6 after rows E18 and E25) | Deferred-minor (text; Continue cannot reach amounts: §12.2 shows the check-again text) | D23-5 | none |
| d24 r1 node-restore M-6 (U6's "it has restarted" after another client's unload) | Deferred-minor (text only) | D23-2 | none |
| d24 r1 node-restore M-7 (no warning when closing during an import) | Deferred-minor (the next run rescans by itself) | D23-5 | none |
| d24 r1 node-restore M-8 (monotonic clock and suspend) | Deferred-minor (the display under-reports; no Core effect) | D23-5 | none |
| d24 r1 node-restore N-1 (§4.2.1 cites §4.2 for a §10.2 sentence) | Deferred-minor (citation text) | D23-2 | none |
| d24 r1 node-restore N-2 (check 6 during a new block) | Deferred-minor (Retry fixes it) | D23-2 | none |
| d24 r1 create-balance-send M-1 (From's sums have no read time) | Deferred-minor (text) | D23-7 | none |
| d24 r1 create-balance-send M-2 (the read line has no date) | Deferred-minor (text) | D23-6 | none |
| d24 r1 create-balance-send M-3 (step 3's path line after a Retry gives Synced) | Deferred-minor (text; the next step 3 opening redraws it) | D23-3 | none |
| d24 r1 create-balance-send M-4 (Mint's tip not age-checked) | Settled by draft 24 (review r1 I-1: rows R14 and E34) | D23-3 | `create_step4_request_tip`, `create_mint_tip_read_fails` |
| d24 r1 create-balance-send M-5 (the consent tick: a Mint job or a bare call) | Settled by ruling MR-1 (a Mint job; erratum D24-E1) | D23-3 | `create_consent_tick_is_a_mint` |
| d24 r1 create-balance-send M-6 ("Send everything" with no confirmed output) | Deferred-minor (fails closed: Not built) | D23-7 | none |
| d24 r1 create-balance-send M-7 (Pay to has no trim rule) | PMD-7s already decides it | D23-7 | `send_payto_trim` |
| d24 r1 create-balance-send M-8 (Review and Save after rows E1 and E25) | Deferred-minor (undecided text; fails closed: Send is disabled) | D23-7 | none |
| d24 r1 create-balance-send M-9 (an open-row member's greyed text) | Deferred-minor (fails closed) | D23-7 | none |
| d24 r1 create-balance-send N-1 (Receive's "same conditions") | Deferred-minor (text) | D23-6 | none |
| d24 r1 create-balance-send N-2 (item 1 names no Node error or Not connected text) | Deferred-minor (text) | D23-6 | none |
| d24 r1 create-balance-send N-3 (a negative `getbalances` difference) | Deferred-minor (text) | D23-6 | none |
| d24 r1 create-balance-send N-4 (row E24 for a Mint with a Minted card) | Settled by ruling MR-2 (the earlier card stays; no spec text affected) | D23-3 | `create_remint_failure_keeps_card` |
| d24 r2 node-restore M-1 (no reply between two calls of one Connect) | Deferred-minor (fails closed: Node error, Retry) | D23-2 | none |
| d24 r2 node-restore M-2 (HTTP 503 "Work queue depth exceeded") | Deferred-minor (fails closed: a rescan) | D23-2 | none |
| d24 r2 node-restore M-3 (status bar "Synced" beside row R14's text) | Deferred-minor (text only) | D23-2 | none |
| d24 r2 node-restore M-4 (does a failed R14 read set the session tip) | Deferred-minor (fails closed; `session_tip_latest_job` asserts only reads that passed) | D23-2 | none |
| d24 r2 node-restore M-5 ("any amount shown" against Balance's kept amounts) | Deferred-minor (text) | D23-6 | none |
| d24 r2 node-restore M-6 (the read line has no date) | Deferred-minor (text; as create-balance-send M-2) | D23-6 | none |
| d24 r2 node-restore M-7 (a re-pressed Mint ended by row R10 or R14) | Settled by ruling MR-2 (the earlier card stays; no spec text affected) | D23-3 | `create_remint_failure_keeps_card` |
| d24 r2 node-restore N-1 (the challenge line when check 5 failed) | Deferred-minor (text; no row asserts it) | D23-2 | none |

#### D23 rulings (Brian 2026-10-19)

These were the plan's must-decides. Brian ruled them on 2026-10-19, and the rows that
depend on one name it. Draft 24 (the same day) folded every ruling that changed spec
text into its body and superseded some; each entry says which (**Stands**: it decides a
point draft 24 leaves open, and binds; **Folded**: draft 24's text says it, and the spec
binds; **Superseded**: draft 24 removed or replaced what it ruled).

- **PMD-1 The network seam for regtest rows. Ruled (Brian 2026-10-19); stands:**
  `refugium-node` and the mr calls take one network value fixed to Signet in the
  binary; the regtest rows alone construct it as Regtest (chain `regtest`, port 18443,
  `Network::Regtest` for mr), through a constructor behind a `test-regtest` cargo
  feature that no release build enables (the regtest job checks it with `cargo tree -e
  features`). If mr refuses a signet-minted card on `Network::Regtest`, the regtest
  rows use a card minted on regtest from the same records, and the implementer reports
  it.
- **PMD-2 The sibling list's form** (FOLLOWUPS r1 create M-3). **Ruled (Brian
  2026-10-19); folded** (§8.3 step 2): not offered this round: only the tick
  (`no_other_cards_on_these_paths`), and without it mr's refusal stands.
- **PMD-3 "Print…" this round** (§8.3 Minted; §10.4). **Ruled (Brian 2026-10-19);
  folded** (§8.3 Minted): "Print…" is shown disabled with "Printing is not part of this
  version: save the text file and print it.", and the close question counts only Save.
- **PMD-4 The save dialogs** ("Save as text file…", "Save unsigned PSBT…"). **Ruled
  (Brian 2026-10-19); stands** (the default names are folded, §8.3 and §12.3): an
  in-app dialog: a path field with the default name in the home directory, "Save", and
  the replace question. No file-dialog crate is added. The default names:
  `unsigned.psbt` (§12.3) and, for "Save as text file…", `kit-notes.txt` (ruling R3
  below).
- **PMD-5 Sign-in on the Node screen** (§4.2.1). **Ruled (Brian 2026-10-19), replacing
  the plan's recommendation; folded** (§4.2.1 Node fields, reason U1): this round the
  Node screen signs in with Core's cookie file only. The "User name and password"
  choice, its User name and Password fields and any secret widget are not in this
  round. Tests: `node_screen_fields`, `node_screen_cookie_signin_only`; no test of user
  name and password sign-in. RPC user name and password sign-in comes in a later GUI
  round, with plan U1's secret handling (FOLLOWUPS `gui-rpc-user-password-signin`).
- **PMD-6 Where the round's screens start, and the stand-in dashboard. Ruled (Brian
  2026-10-19); stands:** the start screen shows one "Signet" profile with "Create a
  setup", "Open a setup from its plates" and "Connect to your node"; the stand-in
  dashboard, its sidebar and the stand-in wizard steps are reachable only through the
  existing test hooks; Balance is reached from Restore step 6 (§4.2 "Amounts and dates
  are never invented"; §12.1 item 8).
- **PMD-7 Minors whose fix needed a ruling. Ruled (Brian 2026-10-19):** each as below.
  - **7a** (r1 restore M1); stands: several member (0, 0) receive descriptors (a
    multi-shape card): the first in export order (shape 0).
  - **7b** (r1 restore M6); stands: no member (0, 0) receive descriptor: the state **No
    member (0, 0)**, "mr listed no receive descriptor for member (0, 0). This version
    cannot hand out an address for this setup.", Receive and Send's change step
    stopped with it.
  - **7c** (r1 send M-1); folded (§4.2.1 Cookie file): the Windows cookie order:
    `%APPDATA%` first, then `%LOCALAPPDATA%`.
  - **7d** (r2 create M-3); stands: step 2 is complete when every row has a role, every
    seat a letter, and the sibling question is answered (Continue enabled); mr judges
    the rest at step 3's path call.
  - **7e** (r2 restore M4); folded (§12.1 "What each field accepts"): a blank
    Card-strings line or an empty entry: dropped, not refused.
  - **7f** (r2 send M-4): superseded by draft 24's Cookie file row (review r1 I-5: with no file, Windows takes `%APPDATA%` only when `%APPDATA%\Bitcoin` exists; the default is resolved again at every Connect until edited).
  - **7g** (r2 send N-1); stands: a `tr(` member with no any-time part: the taproot
    text (From's first test).
  - **7h** (r3 create M-2, r4 create M-3); stands: a key field's text: the §12.1
    whitespace rule, then a leading `@<j>=` equal to the field's own seat dropped and
    any other `@<k>=` refused with "This key is labelled for seat @<k>: paste it into
    that seat's field.", then the SLIP-132 check.
  - **7i** (r5 create M-1); stands: Advanced to Guided: a `-tr` preset becomes its `wsh`
    form (a step 1 change: every key field cleared) and ticked consents drop.
  - **7j** (r5 create N-1); stands: the "Cleared…" text goes when the field is next
    edited.
  - **7k** (r5 restore M3); folded (§4.2.1 row R4 and reason U3): HTTP 503 whose body
    is not a JSON-RPC reply (Core shutting down).
  - **7l** (r6 restore M1): superseded by draft 24 (S1: no poll exists, so no poll reply to ignore).
  - **7m** (r6 send M-1): superseded by draft 24 (S1: no state re-runs by itself; every state shows Retry).
  - **7n** (r7 restore M2): superseded by draft 24 (S1 and MD24-2: no progress poll; item 5a shows the doubt text and the elapsed-time display).
  - **7o** (r9 restore M2); folded (§12.2 "What Balance shows": the latest run ended at
    Watching).
  - **7p** (r9 restore M3); folded and generalised (§12.2 items 3 and 4: no amounts
    while any part of a run is in progress).
  - **7q** (r11 restore N1); stands: row E24 for a Check: this Check's "Set id" and
    "Card digest" lines are not shown (step 5 shows its state and results from before
    this Check was pressed, as draft 24's E24 says).
  - **7r** (architect-secmn-stops-rw-1206 E6); stands: use the case-insensitive
    BIP-39 English word list. See §4.6.1 for word boundaries and list numbers.
  - **7s** (r4 send M-4); stands: Pay to: spaces and line breaks removed at both ends
    before `validateaddress`.
- **Rulings on plan review r1 (Brian 2026-10-19).**
  - **Ruling R1**, the D23 rulings over spec draft 23's text: superseded by draft 24, which folded every erratum (D23-E0 to D23-E13) into its body and keeps none; the spec now binds with no exception.
  - **Ruling R2** (tests I-5); folded (§12.1 step 5's examples): a missing plate is
    verify's refusal at 922027fe (code 1, S5-5). S5-4 (export refused after verify
    passed) is tested with a hand-built `Outcome` (`check_s5_4_export_refused`); the
    missing plate is its own row, `check_missing_plate_refused_at_verify` (JR-5).
  - **Ruling R3** (tests I-9); folded (§8.3 Minted): "Save as text file…" defaults to
    `kit-notes.txt` in the home directory, with the replace question tested
    (`create_step4_save_text_file`).
- **Ruling on plan review r2 (Brian 2026-10-19, the build reviewer's rule).**
  - **Ruling R4** (build I-1); stands: the stand-ins stay behind the test hooks; a test
    that contradicts this round's spec or a D23 ruling is rewritten in the RED commit
    of the phase that changes the behaviour; a test is deleted only when a named D23
    row replaces it; only changed goldens are re-blessed, in their own commit. The
    inventory and the start screen's phase (D23-2) are in "Existing tests and
    goldens". No spec text affected.
  - The r2 fold's errata: D23-E12 (Balance refreshed when a Rescan ends) superseded by draft 24 (S1 and S2: no Rescan, no timer; generalised as §12.2 "No amount read before the latest run reached Watching is ever shown", `balance_no_amount_read_before_watching`); D23-E13 (Receive follows Balance) folded (§12.2 Receive).

- **Rulings on the Mint (Brian 2026-10-19; record
  `design/agent-reports/gui-plan-d24-mint-rulings.md`).**
  - **Ruling MR-1** (FOLLOWUPS d24 r1 create-balance-send M-5); folded (erratum
    D24-E1: §8.3 "Consents at step 4", §4.2.1 "No background watching" and the jobs
    table): the step 4 consent tick that leads to `api::create` runs as a Mint job,
    with its own `getblockchaininfo` tip read and checks 5 to 7 (row R14), under "One
    Core job at a time"; never a bare `api::create` call
    (`create_consent_tick_is_a_mint` (D23-3)).
  - **Ruling MR-2** (FOLLOWUPS d24 r1 create-balance-send N-4, d24 r2 node-restore
    M-7); stands, no spec text affected (§8.3 Gating: "only a change to steps 1 to 3
    clears" a Minted card; the ruling decides that rows E24 and E34's "in place of
    that job's result" do not replace it): Mint pressed again on a Minted card that
    then ends by row R10 or R14, or by any other failure, keeps the earlier card; a
    failed job changes nothing. A change to steps 1 to 3 still clears the card, so the
    kept card always matches the current inputs (`create_remint_failure_keeps_card`
    (D23-3)).
  - **Ruling MR-3** (Brian 2026-10-19; plan review r1 tests I-4, build M-3); folded
    (erratum D24-E2: §8.3 "What step 4 shows from the `Outcome`"): a re-Mint on a
    Minted card that mr refuses (code 1 or 2) keeps the earlier card (MR-2); the
    refusal shows as its own panel below the kept card, headed "This Mint was
    refused", with mr's failure lines; "Save as text file…" always writes the kept
    card's panel lines, never the refusal's; closing asks the close question unless
    the kept card was saved (`create_remint_failure_keeps_card` (D23-3), cases (e)
    and (f)).

#### D23 cross-repo asks filed with this draft

`mr-gui-api-anytime-input-weight` (MD23-17: an API value for the any-time path's input
weight, which lifts Send's taproot refusal) and `mr-gui-api-current` (MD23-7 (b): an
`api::current` call, so Receive can hand out the epoch `mr current` picks), both in
`design/FOLLOWUPS.md` with companions pending in mnemonic-refugium.

## 6. Order and critical path

Lane D23 (draft 10) runs on its own, in phase order D23-0 to D23-8, each phase after
the previous one has merged; it waits for no other lane, and no other lane waits for
it. The rest of this section is draft 8's.

Edges (A → B means B depends on A), taken from each phase's Depends line. "Brian" marks
every phase with a typed go-ahead or bench time (R12-N5):

| Phase | Depends on |
|---|---|
| M-1 | — |
| H0 | M-1, A3a, E3a (picotool pin), S1 (#4's read only), §9 item 5 (bench Pico 2 burn), Brian |
| M0-pre | M-1 |
| M0a | M0-pre |
| M0b | M0a, A9a |
| M0c | M0b |
| M0d | M0c |
| M0e | the build's mirror of mr1 PRs 45 and 47, M0b, M0d |
| M0f | M0b |
| M0g | M0c |
| E1 | M-1, E2, A0 |
| E2 | — |
| E3a | §9 item 5 (board work only; the picotool pin has no dependency) |
| E3b | E3a, H0, Brian |
| E4a | — (runs with the release, before F9b) |
| E4b | E4a, Brian |
| F1 | E1 |
| F2, F3, F4, F6 | A7 |
| F5, F7 | — |
| F9a | F1 to F7, E3a, H0 (`ROLLBACK_REQUIRED` reading only; PLAN-R26-M1), Brian |
| F9b | F9a, E4a, E4b, O-10 (§9 item 1), Brian |
| A0 | — |
| A0d | A0, M0d |
| A1 | M0b |
| A2 | M0b, M0c, M0g, A1 |
| A3a | A0 |
| A3b | A3a, M0b, H0 |
| A4 | M0b, A1, A5 |
| A5a | A0 |
| A5b | A0, M0d, A5a |
| A5c | A5a, Brian |
| A5d | A5a, gate M0 of SPEC_no_trace_v0_2 (passed 2026-12-30) |
| A8 | A0 |
| A6 | A0, E1, E2, M0b |
| A7 | A0, M-1 |
| A9a | M-1 |
| A9 | M0c, M0d, M0e (or §9 item 6's fallback), M0g, A7, A2 |
| A10 | A6, A7, M0b, M0d, M0f |
| A11 | A2, A7, M0f, M0g |
| S1 | A0, E3a (picotool pin) |
| S2 | S1, A7, A10, H0 |
| S3 | S1, F9a, A7 |
| S4 | E3a, E3b, S3, A7, A9, H0, A0d, §9 item 5, Brian |
| S5 | A6, A10, S4, F1 |
| S6 | S2, M0d, M0e (or §9 item 6's fallback), M0g, F2 to F5, A10 |
| S7 | S3, U4, A0d, F9b, E4b, H0, §9 item 4, O-10 (§9 item 1), Brian |
| S7b | S7, E4b, H0, Brian |
| U0 | H0 |
| G | Brian |
| U1 | G, A5, A8, M0f, A1 |
| U2 | G, U1, A2, A4 |
| U3 | G, U1, A9, A10, A11, A3b, H0, U0, M0e or fallback |
| U4 | G, U1, S2, S4, S5, S6, U0 |
| U5 | G, U1, A11, M0g, U0 |
| U6 | G, U1, A2, A4, A9, M0g, U0 |
| R1 | U1 to U6, U0, A0, A0d, §9 item 4, O-10 (§9 item 1), A5c, A5d, Brian |
| R2 | R1, S7, S4, S5, S6, F9b, E3b, U0, U3 to U6, M0e or fallback, S7b, Brian |
| R3 | R2, S7b, Brian |
| R4 | R3, S7, Brian |

Every phase is upstream of R4 except F8 (after v1). No cycle: E3a's first deliverable is
the picotool pin, which is all that S1 and H0 consume (E3a's comparison against H0's
values is tested in S4, not in E3a), A3a's recorder is what H0 uses, and the check that M0b
carries exactly A9a's offered flags is M0b's own Done-when, so neither waits on the
other. A0d defines the Sitting build's invocation that S1 adopts, so A0d does not wait
on S1. #4's provisioning under S7's release is its own phase, S7b, after S7, so S4 (which
S7 needs through U4) does not wait on S7 (UI brainstorm ruling 2026-10-05 04:15Z).
O-10 (§9 item 1, the second builder and the named release builder) is an external gate,
like Brian and the §9 items, with no incoming edge, so it adds no cycle; it gates F9b,
S7 and R1, the signed releases, and not A0, S1 or F9a, whose builds before release pass
on addendum G-13 alone (P-6's interim, extended to S1's pre-release builds by the UI
brainstorm ruling 2026-10-05 09:20Z, item 1, and to F9a's rehearsal fork images by
09:30Z, item 3; RC28-M8), so H0 and S4 on the critical path do not wait for it
(PLAN-R28-I1).

Long poles to R2: (1) the fork: E2 → E1 (E1 also behind M-1) → F1 → F9a (also behind
F2 to F7; F9b, for S7, also behind E4a and E4b) → S3 → S4 → S5 → U4 → S7 → S7b, and R1 in
parallel → R2; (2) the library: M-1 → M0-pre → M0a → M0b → M0c → M0g → A2 → A9 → S4 and
U3; (3) the build's mirror of the mr1 spec changes behind M0e (spec merged, PRs 45 and 47), which
gates A9 → S4, U3 and U6, and S6 → U4 → S7, as well as R2; (4) Brian's bench time (H0, E3b, S4's real
board, S7b, R2), which gates (1) and (2) through H0 and E3b. Start at once and in
parallel: M-1, E2, E3a, A0, then A3a, A7 and F5, F7; the open §9 items go to
Brian now (E4a and E4b wait for the release, Brian 2026-10-07 01:58Z, keys at shipping), except O-8, which is *pending* Brian and not asked now (UI brainstorm ruling
2026-10-05 06:36Z, on P-18; PLAN-R28-M9).

## 7. Testing

- **Vectors are the contract**: mr-codec's corpus (re-minted at M-1 for 270028'), me's
  container vectors and `refugium-codes` vectors bind the Rust app, the Sitting and the
  Go fork.
- **Golden corpus** (M0-pre) for every move out of `mr-cli`.
- **Regtest** (Core 31.1 and 26.0 on the self-hosted runner) for the node, watch
  wallet, PSBTs and the dashboard model.
- **Emulator** (`cmd/emu`) for every fork flow before hardware.
- **Signers**: transcripts recorded in H0 replayed through A3a's mock; hardware in H0
  and R2.
- **Signet rehearsal** (R2) with the public M15 seeds; never real seeds in tests.
- `cargo nextest run --locked`; `[profile.test] opt-level = 2` keeps debug assertions.

**Board table.** Rehearsal consumables: 4 MB Pico 2 boards for OTP-only rehearsals (E3a,
rehearsal profile); 16 MB RP2350B boards at the chosen recorded revision id's silicon
revision (A4 expected, *inferred* until H0 reads it; S4) (Pico Plus 2 W today) for S4's
rehearsal after the retail-mimic preparation, since `0x10E00000` aliases on a 4 MB part.
SeedHammer #1 to #3 already trust `846aa289…` in slot 1, so their key burn is done; what
remains per board is `DISABLE_OTP_BOOT` and, if §9 item 14 allows, `KEY_INVALID`. E4a
keeps `846aa289…` for development and rehearsals (Brian 2026-10-05 03:40Z, card plus
message): #1 for H0 (no OTP write) and E3b; S4's real-board run under a development
build uses a development board whose revision id is recorded (S4's Depends: normally two
of #1 to #3 give the same id; if no two match, a new sealed unit is bought as the second
read, or Brian rules by a typed message naming that board's CHIPID and the id; UI
brainstorm ruling 2026-10-05 06:30Z): #2 if its id is recorded, otherwise #3, otherwise
the bought sealed unit, never #1 (R22-M8); #3 stays untouched (no OTP write) as the
reserve for development builds unless it is that board. Boards #1 to #3 serve only
builds that pin `846aa289…` and never run a v1 release (Brian, decision card 2026-10-05
03:51Z): each Sitting release pins one fork key, and the v1 release (S7) pins E4b's new
offline key. SeedHammer #4 (Brian 2026-10-05 03:51Z) is unused, never connected, and
kept that way until H0, whose raw read-only OTP read is its first use and a reference
read for its revision id; after H0, S7b provisions it with the new v1 key under Brian's
typed go-ahead naming its CHIPID and each step, and it then serves R2 and R3 (the
passing path and non-destructive refusals only). A second new sealed SeedHammer is
bought if #4's revision id matches no other qualifying unit (H0's route for #4: it makes
up the second read only if it produces #4's exact id; R15-M3) or if the v1 rehearsals
need more than one board; S7 waits for #4's revision id (UI brainstorm rulings
2026-10-05 04:30Z and 04:40Z).

## 8. Risks

1. **The fork lane is the long pole**: nine features, Rust-first, two languages, then a
   release. Mitigation: A7 early (it now owns the printed grouping, so F6 no longer
   waits on M0g), F5 and F7 at once, and E4b planned now.
2. **Fork key change** (E4b): development and rehearsals use `846aa289…`, but the v1
   fork release needs a new key, made offline, before F9b signs the release S7 pins;
   boards #1 to #3 never run a v1 release, so S7b, R2 and R3 wait on SeedHammer #4's H0
   read and provisioning, and a second new unit if §7's conditions call for one, with
   Brian ruling only if no second unit with #4's id can be found (UI brainstorm ruling
   2026-10-05 04:40Z); S7 is not signed without #4's revision id (Brian, decision card
   2026-10-05 03:51Z; UI brainstorm ruling 2026-10-05 04:30Z).
3. **Codec copies**: md-codec (mr 0.48.4, me 0.47) aligned by E2; mr-codec and
   mk-codec held to one copy by A0's check; mr1 admission in me now depends on the
   validator the caller injects (E1 gives it no default; A6 tests a refusal through
   the app's); ms-codec stays at two copies (0.9 and git
   0.10) with no type crossing, which A0's check documents. If a later change makes an
   ms-codec type cross, aligning mr-codec on ms-codec 0.10 is a normative change with
   re-minted vectors and needs its own FOLLOWUPS pair.
4. **OTP steps are irreversible and untested on SeedHammer** (E3b, S4, S7b); three
   development boards, all keyed to `846aa289…`, and SeedHammer #4, unused, for the v1
   key.
5. **M0 size**: a large move; the golden corpus (M0-pre) is the net, phases are small,
   each reviewed.
6. **Jade** is deferred past v1 (Coldcard only; Brian, decision card 2026-10-05 03:41Z,
   §9 item 3); its PIN-server question (UI §14 item 3) returns with it.
7. **Reproducible builds** proven for Linux and Windows in the spike; macOS not yet
   (addendum G-14; tier 2, so it delays only a release carrying macOS), nor the
   Sitting image as configured (S1) (addendum P-19).
8. **The build of the mr1 hot-child change slips** (M0e; the spec is merged, PRs 45 and 47),
   and with it the default journey's spending wallet, A9 and S6, and, under §9 item
   6's fallback, the sharing form: later setups' cards name no hot child until it
   lands. §9 item 6 sets the fallback.
9. **Hardware unknowns** (H0): a negative answer forces spec changes; H0 runs early so
   they land before U3. A SeedHammer with a revision id that has no record, a row outside §3b's set whose value differs from the record for its id (08:05Z, item 4),
   a white-label anomaly, or a row it
   cannot read under a page lock that differs from retail (V22), is refused, not
   condemned (S4 row P7); only the first two are lifted, when a later signed Sitting
   release records that id or those exact values (UI brainstorm ruling 2026-10-05
   07:20Z; R23-M4), except an id recorded with a different preimage (the collision
   guard), which no release can lift (07:45Z, item 3; R25-N3), and users with such
   boards wait for it; a unit with `ROLLBACK_REQUIRED` set is refused for good (08:05Z,
   item 1), and if retail units have it set, 07:40Z item 1 is reconsidered (H0); a new production run that
   changes a revision bit without a new board version is such an id (UI brainstorm
   ruling 2026-10-05 04:40Z). **Known limitation** (UI brainstorm ruling 2026-10-05
   06:30Z): a rotated SeedHammer key in slot 0, or a different lock on a page
   provisioning never writes, is a new revision id (refused until recorded), but an
   upstream key rotation that uses slot 2 or 3, or any other honest change to a fixed
   bit at retail, is condemned at the precheck (a key in slot 2 or 3 as a rogue key,
   sub-id (i), S4 row P4, UI brainstorm ruling 2026-10-05 06:45Z, item 5; any other
   change, P6), since fixed bits have one retail value; such a batch needs a spec
   change. Recording rules: §3b and H0 (UI brainstorm rulings 2026-10-05 03:10Z, 03:25Z,
   03:55Z and 04:40Z; R13-N8).
10. **async-hwi is pre-1.0** and Coldcard Edge firmware drifts: pin versions; H0's
    transcripts are re-recorded and U0's fact check re-run at each firmware bump.
11. **Fork upstream drift**: the fork rebases on upstream SeedHammer; each rebase
    re-runs the emulator vectors and F7's build test.
12. **Spec churn**: the UI spec is at draft 22; its Minors and Nits went to a separate
    thread.
13. **No effort estimate**: the cut line (§1) decides what waits.
14. **Brian's bench time** is on the critical path (H0, E3b, S4's real board, S7b, R2,
    R3): each bench session is planned in advance with its checklist, so one visit
    covers every row it can.
15. **The retail mimic** proves less than a retail SeedHammer: the factory rows come
    from H0's raw read, not from a factory record (SeedHammer #4's first read included),
    the PD boot row is proved only on a SeedHammer whose revision id is recorded (S4's
    development board, and #4 under the release in S7b; UI brainstorm rulings 2026-10-05
    03:55Z and 04:15Z), and 16 MB RP2350B boards at the chosen recorded revision id's
    silicon revision (A4 expected, *inferred* until H0 reads it) have one source today
    (the Pico Plus 2 W). Mitigation: buy the rehearsal boards early and record their
    CHIPIDs before S7.

## 9. Decisions for Brian

Asked now (each blocks something):
1. (settled 2026-10-05 03:41) The GUI framework: Slint. The gate G questions are
   settled too (Brian, 2026-10-05 11:00Z, framework thread: "Let's cross build on Linux,
   Apple silicon Mac available occasionally for testing, royalty free license, approve
   tarball and Appimage"; 13:51Z: "Let's put Mac as a tier 2 build priority")
   (addendum P-4):
   - O-13 (decided, decision card 13:52Z, "Ship without"): v1.0 ships on Linux and
     Windows; macOS joins the first release after G-14 and G-17 pass (R1);
   - O-1 (decided): macOS is cross-built on Linux (G-14); the permanent macOS half of
     G-13 runs on the 13764k self-hosted runner (Brian, 11:07Z); the SDK and deployment
     target are the framework thread's to pick in the addendum;
   - O-2 (decided): an Apple Silicon Mac is available occasionally for testing; the
     arm64 start stays in R1 (G-17), not gate G;
   - O-5 (decided): the Slint royalty-free licence 2.0 with the "Made with Slint"
     badge; the Sitting image is not an "embedded system" under it (Brian, 11:07Z);
   - O-6 (decided): D3 packaging, which is item 11.
   Still open, from the addendum's §8, each cited there and none answered here:
   - O-7: OS minimums for a decade-long promise (glibc 2.28, the Windows build, the
     macOS deployment target);
   - O-8: architectures; A0 and R1 build the proposed default, x86_64 on Linux and
     Windows and universal2 on macOS (addendum P-18), *pending* Brian, not asked now
     (UI brainstorm ruling 2026-10-05 06:36Z: "don't ask now"; PLAN-R28-M9): listed
     with the addendum's open items so it is not lost, but the one item of this list
     that is not asked now;
   - O-10: who the second builder is, under G-13a, and who the named release builder
     is, who makes G-10a's archive (R1) and each S7 release's archive (09:50Z item 2); until then A0, S1's builds used before release
     (the H0 offline computer and the rehearsals) and F9a's rehearsal fork images pass on
     G-13 alone (addendum P-6's interim, extended to S1 by the UI brainstorm ruling
     2026-10-05 09:20Z, item 1, and to F9a by 09:30Z, item 3); F9b's release-signed fork
     image, S7's signed image and R1 depend on it (§6; PLAN-R28-I1; RC28-M8);
   - O-12: whether v1.0.1 is the FOSS release, which decides when G-10a's archive, the
     signatures and the attestations become public; R4 mirrors the archives (R1's, S7's
     and F9b's in the fork) by every builder and publishes them with the first public
     release (09:20Z item 2; 09:50Z item 2).
2. (settled 03:40) Development and rehearsals use the existing fork key `846aa289…`. A
   new fork key, made offline, replaces it before the v1 release (E4b).
3. (settled 03:41) Coldcard only in v1; Jade deferred. Jade is simply absent from v1,
   not kept behind an off-by-default feature (UI brainstorm ruling 2026-10-05 06:36Z, on
   addendum P-13a and O-9).
4. Signing identities for releases (Apple Developer ID, Windows certificate), and the
   Sitting release's minisign key holder.
5. Pico 2 and 16 MB RP2350B (Pico Plus 2 W) boards as consumables: their OTP burns, the retail-mimic
   preparation included, need no per-board go-ahead (*default*).
6. If the build of the mr1 hot-child change slips (the spec is merged, PRs 45 and 47; the sharing form is part of that build, so under this fallback later setups' cards name no hot child until it lands, against "Every card"): v1 ships with the hot child minted in a
   sitting from the parent seed (as mr does today), or v1 waits (*default*: wait).
7. Mainnet rehearsal (R3): seed provenance, maximum amount, sweep; publishing v1.0.1
   (R4).
8. (settled 01:55) T2 Macs not supported.
9. (settled 01:55) Driverless network hardware counts as off.
10. (settled 03:51) New SeedHammers; #1 to #3 stay development boards. SeedHammer #4
    comes first; a second new sealed unit is bought if #4's revision id matches no other
    qualifying unit or the v1 rehearsals need more than one board, and Brian rules only
    if no second unit with #4's id can be found (H0's route for #4; UI brainstorm ruling
    2026-10-05 04:40Z; R15-N1). The development board S4's real-board run uses also
    needs a recorded id: normally two of #1 to #3 give the same id; if no two match, a
    new sealed unit is bought as the second read, or Brian rules by a typed message
    naming that board's CHIPID and the id (UI brainstorm ruling 2026-10-05 06:30Z) (§7
    board table).
11. (settled 2026-10-05 11:00Z and 11:07Z) D3 Linux packaging (O-6): tarball and
    AppImage approved (11:00Z); the .deb, which installs the udev rules, ships (11:07Z).
    Flathub later and no Snap stay the recommendation.
12. The security contact named in release notes (UI §4.4), and any override flag the
    A9a table marks for a ruling.
13. Typed go-aheads for each irreversible step: OTP writes (E3b, S4, S7b), making E4b's
    new fork key, signing under the fork key (F9a, F9b), signing a Sitting release (S3,
    S7), signing the app's release artifacts (R1), mainnet funds (R3, which writes no
    OTP; R13-N5), publishing v1.0.1 (R4); board by board and step by step.
14. Whether `KEY_INVALID` (the Advanced hardening, which rules out any later key in
    slots 2 and 3) may be burned on test boards #1 to #3 (*default*: not on #1 to #3).

Deferred past v1:

15. Rotation: a retired-key outcome with its precedence and flash rules, plus moving
    existing engravers to a new fork key in slot 2 (one post-v1 design item for Brian; S3
    keeps the signed retired-key-hash field, empty in v1; UI brainstorm rulings
    2026-10-05 04:15Z and 04:40Z).
16. Anti-rollback for fork images: an OTP rollback version (and TBYB) in a fork image,
    which would make the boot ROM's writes to `DEFAULT_BOOT_VERSION0/1` and
    `ROLLBACK_REQUIRED` a legitimate change between reads and at the image check (a rule change to P4, C3, C5, the dump hash, and the `ROLLBACK_REQUIRED` causes of P7 and C8; PLAN-R26-N3); v1 images carry neither (UI brainstorm ruling
    2026-10-05 07:40Z, item 1; R24-I1), and a board with `ROLLBACK_REQUIRED` set is
    refused at the precheck (S4 row P7; UI brainstorm ruling 2026-10-05 08:05Z, item 1).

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

### R1–R6 Minors and Nits (draft 8)

Folded in the separate thread Brian asked for (02:01). "Already fixed" names the draft
text that had overtaken the finding; "UI spec" means the edit belongs to the UI spec
thread, not this plan.

| Finding | Fold |
|---|---|
| R1-A m1 trailer location N | S3: a trailer is accepted only where it starts at the N its signed manifest names, so a magic inside the image is never taken for it (UI R17-M4, spec cross-file 7); Done-when reads the trailer back raw after each recommended writing tool and plants a magic inside the image |
| R1-A m2 retail white-label baseline | Already fixed (draft 4: H0 records retail values per board revision; §3a; erratum 7); draft 8 names each row by address (§3a, H0) |
| R1-A m3 runtime shares the BOOTSEL id | A8 tells BOOTSEL by its PICOBOOT vendor interface, not VID:PID alone |
| R1-A m4 dump controls, vacuous memlock test | A5: `setrlimit(RLIMIT_CORE, 0)` with its reason, Windows and macOS controls named per OS, 64 KiB start test, forced lock-failure test |
| R1-A m5 E2 no-op | E2: clap and rpassword optional behind a `cli` feature; §2 corrected |
| R1-A m6 pico-sdk with the pin, fork adopts it | Already fixed in E3a (overlay with its pico-sdk); lane F note: the fork's flake adopts the pin |
| R1-A m7 board table slot rule; E3b key burn | Already fixed (§7 board table "only in slot 2, which the spec's expected OTP state does not allow"; §9 item 10; E3b has no key burn) (the slot-2 text is replaced by Brian's decision card 2026-10-05 03:51Z, see R9) |
| R1-A m8 F7 tests strings only | F7: OTP writer left out by a build tag; symbol check with an upstream-profile positive control |
| R1-A m9 A9a test across repos | Already fixed (A9a parses the pinned `mr` binary's help output) |
| R1-A m10 app lockfile differs | A0: vector-replay test crate under the app's `Cargo.lock` |
| R1-A m11 group numbering owner | Already fixed (draft 3: A7 owns the printed grouping; F6 and A9 consume it) |
| R1-A n1 "majority vote" | No longer applies (the sentence is gone; E3a and S4 read every copy raw) |
| R1-A n2 kernel SBAT | No longer applies (shim route out of v1, erratum 9; no SBAT text remains) |
| R1-A n3 Jade QEMU transport | Already fixed (A3a in-house TCP transport) |
| R1-A n4 `repair`, `chunked`, scan plan exist | Already fixed for `repair` (M0g) and `chunked` (A7); A1 now reuses mr-codec's `export` scan plan |
| R1-A n5 KDF never raised | §3a KDF row: parameters in the file header; A5 names the slowest machine and an upper bound |
| R1-B M-1 edge gaps | Most already present (M0f→A10, A11; H0→S2; S2–S6→U4; per-screen U rows; R1's §9 item 4); added A0→E1, M0d→A10 (the record type is M0d's `HotRecord`), A11→U3 |
| R1-B M-2 loose cycles | Already fixed (E3a owns the pin; A9a parses help output); A9a's leftover clause moved to M0b (with R2-A m4) |
| R1-B M-3 Done-when gaps | E4, G, R4 and the M0b, M0c call tests already present; added `closing_checklist` test (M0c), remote node test (A1), load-schedule rules and refusals (A3b) |
| R1-B M-4 board table | Already fixed (§7: #3 reserve with S4 first; key burn done; `KEY_INVALID` is §9 item 14; E3b depends on H0) |
| R1-B M-5 gates outside §8.1; failure channel | A9 gates bullet (powered-off tick, step (0), Seed Vault); A7 fixed menu of failure rows; S4 hands outcomes as its ids and tests the two sets equal |
| R1-B M-6 hot-seed field index | M0d `hot_floor` (seed-free, online), tested on the M15 bundle; A9 uses it (A9 Depends M0d) |
| R1-B M-7 new setup from the bundle | A9 bullet and test over a two-setup bundle; U6 depends on A9 |
| R1-B M-8 app kit-note lines, route record | A11 names each line with a test; step-1 route choice recorded in the profile |
| R1-B M-9 secret widget untested | U1 Done-when |
| R1-B M-10 tip anchor id | §4 `mr-gui-tip-anchor-refresh`; R1 Done-when checks the anchor's height |
| R1-B M-11 spec and §3a leftovers | §3a RP2350-E10 row (picotool 2.3.1 source checked); "(Mainnet is blocked until Q35 anyway.)" and §4.4's §3a citation are UI spec |
| R1-B M-12 Go-port FOLLOWUPS | F1 Done-when |
| R1-B M-13 bench time risk | Already fixed (risk 14) |
| R1-B N-1 refusal without a network | M0b: no network-less entry point, compile-fail test; CLI maps a missing `--network` to mainnet |
| R1-B N-2 R0-B row count | No change (concerns the R0-B report, not the plan) |
| R1-B N-3 rounds vs phases R1 | §5 notation: review rounds are not lane R's phases |
| R2-A m1 `#[used]` may be dropped | M0d: marker referenced from code the Sitting entry reaches (Rust Reference `abi.used.intro` checked) |
| R2-A m2 compile-fail test under the workspace | Already fixed (M0d: the test sits in a crate outside mr's workspace) |
| R2-A m3 hand-out consents | M0c: every `member`/`address` consent flag has an A9a row; deadline and beyond-horizon tests; A9a covers those flags |
| R2-A m4 A9a/M0b cycle | Clause moved to M0b's Done-when; §6 no-cycle note |
| R2-A m5 16 MiB range on a 4 MB Pico 2 | E3a: 4 MiB range there; 16 MiB proved only in S4 |
| R2-A m6 Coldcard recorder layer | A3a: Coldcard recorded at the `HWI` trait (async-hwi's `coldcard.rs` checked) |
| R2-A n1 exact kernel symbols | S1 names them (Linux Kconfig checked; Thunderbolt networking is `USB4_NET` today) |
| R2-A n2 ms1 in the Sitting build | A0: "neither build passes an ms-codec type between the copies" |
| R2-A n3 mr1 master moved | M-1 picks up PRs after the §0 baseline (reported, not re-verified here) |
| R2-A n4 "M-1 → E2/E1" | §6 long pole (1) |
| R2-A n5 advisory and A3b | A9: advisory tested from fixtures |
| R2-B M-1 A0's D13 Done-when | Already fixed (draft 4: A0d, Depends M0d) |
| R2-B M-2 marker reachability | As R2-A m1 |
| R2-B M-3 guard-cap row on signet | Already fixed (R2 provokes it on a regtest copy) |
| R2-B M-4 unrecorded board revision | UI brainstorm ruling 2026-10-05 03:07Z: S4 and §3a refuse an unrecorded revision at the precheck, not condemned, kept unprovisioned until its values are recorded; provoked in S4's Done-when; risk 9; H0 records #3's revision |
| R2-B M-5 H0 without the pinned picotool | H0 Depends E3a's picotool pin; §6 row |
| R2-B M-6 E3a and §9 item 5 | E3a Depends §9 item 5; §6 row |
| R2-B M-7 step-4 records | (a) A11 "checked to epoch c" line; (b) already fixed (M0g consent-line parser, UI §12) |
| R2-B M-8 `cdc_acm` | S1 leaves out `cdc_acm` (`USB_ACM`) and `cdc_wdm`, as UI draft 22 §4.6.2 now lists them (spec cross-file 2) |
| R2-B M-9 me's mr-codec pin | Already fixed (draft 4: E1 injected validator, me has no mr-codec) |
| R2-B M-10 Coldcard path before H0 | A3a: Coldcard's desktop simulator, if drivable, recorded and replayed |
| R2-B M-11 R2 skips journeys | R2: address-check and restore-spending-wallet sittings; manual pages and calendar printed |
| R2-B M-12 owner gaps | (a) U4 and S7 own the accessibility re-check; (b) S7 Done-when: U0's commands equal S3's |
| R2-B N-1 H0 row lacks Brian | §6 H0 row |
| R2-B N-2 no-cycle note | §6 note names A9a/M0b |
| R3-A m1 `hot_public_record` inputs; floor | M0d: `hot_public_record(words, index, hot_seat_path, network)`; seed-free `hot_floor` |
| R3-A m2 `letter_check` label | Already fixed (draft 5: M0d splits it) |
| R3-A m3 validator trait | E1: validity, chunk identity, set decode verdict; threading stated in E1; me CI enables `mr1-cli` |
| R3-A m4 mimic rows | Already folded in draft 5 |
| R3-A m5 §3a erase row stale | §3a: "unless the boot ROM refuses the range"; Done-when already names the A4 board and refusal |
| R3-A m6 mimic slot-1 key and custody | Already fixed for the key (drafts 6 and 7, mimic profile); S4: rehearsal-board list a committed file, boards recorded before S7; risk 15 |
| R3-A n1 S7 placement | S7 moved after S6 (§5 and §6) |
| R3-B M-1 S7 Done-when, Risk set | S7: A0d checks, kernel-config test, Orca on U4's screens; Risk set |
| R3-B M-2 S3 signs under the real key | S3's tests sign with a test key; the first release-key signing is S7's (S3's go-ahead sentence kept) |
| R3-B M-3 missing decision edges | S7 Depends §9 item 4; S4 Depends §9 item 5; §6 rows (S3 now signs nothing real) |
| R3-B M-4 A0d and the Sitting invocation | A0d defines the Sitting build's invocation; S1 adopts it |
| R3-B M-5 passphrase and ms1 strings | Already fixed (draft 5: A0d string and byte allowlist) |
| R3-B M-6 `hot_public_record` caller | A5 and A9 name it as the one seed call; A5 test |
| R3-B M-7 injected validator | E1: no default validator; A6 malformed-mr1 refusal; risk 3 |
| R3-B M-8 risks lag | Risk 12 (draft 22); risk 15 (retail mimic, board supply) |
| R3-B N-1 long pole and S7 | §6 long pole (1) |
| R3-B N-2 S7 placement | As R3-A n1 |
| R4-A m1 type ban transitive | A0d: banned types named, fields and variants walked, generic bounds resolved; M0d: `Seed`, `SeedSet` not public without the feature |
| R4-A m2 longest-lead reference | M0c: `--slot S`, compared by mr1 §7a's E49 rule |
| R4-A m3 redundant copies, all locks, order | H0 and §3a by row address (pico-sdk `otp_data.h` checked); S4 mimic writes every copy, locks last; H0 confirms BOOTSEL stays reachable |
| R4-A m4 provoked `FLASH_DEVINFO` is irreversible | S4: provoked last, after every other row has passed |
| R4-A m5 word-1 letter English only | M0d: the online form takes the wordlist language |
| R4-A n1 vacuous exception | A0d: `hot_public_record` is an allowlist entry |
| R4-A n2 §3a erase row | As R3-A m5 |
| R4-B m-1 OTP record and rehearsal treatment | H0 Delivers and §3a by row address; E3a rehearsal profile compares `FLASH_DEVINFO` rows with the board's own values; E3b Depends H0's OTP rows; H0 uses E3a's pin |
| R4-B m-2 mismatch consumes the board | As R4-A m4 |
| R4-B m-3 consent fixtures | M0g names a set stating each consent; later-reorder clause a named "no consent" case; A2 restore test uses it (composer output already in the round trip) |
| R4-B m-4 composed line has no printer | A11 prints it; U5 offers it |
| R4-B m-5 "no longer lead" | M0c returns it; A2 tests it |
| R4-B m-6 mimic script guards untested | S4 Done-when: script refused on a recorded non-A4 `info -a` and on an unlisted CHIPID; fork-key refusal already provoked (draft 7) |
| R4-B m-7 no failing control | A0d three planted items; M0d letter-equality test |
| R4-B m-8 R2 "Pico Plus 2" | R2: retail-mimic board under a `rehearsal` test build, or the emulator |
| R4-B n-1 page-lock source | §3a: runbook values are the provisioned ones; the mimic's retail values come from H0 |
| R5 m1 UI §12 "stores nothing" | UI spec ("stores nothing for `--open-slot`"); the plan's M0g already keeps the other consents |
| R5 m2 composer drops consents | M0g: composed line is mr's row line with `--reorder-slot` added, other consents and checked-to suffix kept (UI R19-M1); round-trip test with `--lockup-slot` |
| R5 m3 mimic image signing key | S4: mimic images signed with the rehearsal key; S4 states which rows need a booting image |
| R6 m1 production profile "only on rehearsal boards" | S4: the A4 clause now attaches to the mimic profile and the preparation script |
| R6 m2 rehearsal-CHIPID list | S4: committed file in every Sitting build, independent of `rehearsal`; boards recorded before S7; test that the release's list is non-empty and equals the file |
| R6 m3 `rehearsal` arm unprovoked, scope | A0d checks S4's crate `refugium-provision`; S4 Done-when provokes the check |
| R6 m4 R2 image-check rows vs the gates | UI brainstorm ruling 2026-10-05 03:07Z: S4's production profile refuses the whole run on a listed CHIPID or the rehearsal key, precheck and image-check rows included; R2 as R4-B m-8 |
| R6 m5 preparation script ungated | S4: the script needs a listed CHIPID and sits behind `rehearsal`; refusal provoked |

Spec cross-file (UI spec draft 22, asked by the spec thread):

| UI finding | Fold |
|---|---|
| 1. R18-M7 erratum 11 attribution | Erratum 11: Brian's 01:55 ruling covers driverless hardware counting as off; the modem, `wwan` and interface rule is *default* (UI R17-I4) |
| 2. R18-M6 driver list | S1 lists the spec's modules with the Kconfig symbol behind each (Linux master Kconfig and Makefiles checked); `cdc_acm` and `cdc_wdm` left out, so S2's conditional `cdc_acm` fixtures are dropped |
| 3. R17-M6a only `lo` | S1 Done-when: a booted image shows only `lo` (no `sit0`, `tunl0`, `ip6tnl0`) |
| 4. R19-M7 retail range read | H0: a read of the explicit 16 MB range on #1 completes with no refusal; the erase is confirmed at S4 on #2 |
| 5. R19-M5 refused-range rows | S4: refused erase, read or verify condemns in provisioning as in the check (no new case: S4 already counted every refused range as an unknown image); install row narrowed to a verify mismatch or failed PD boot. The unrecorded-revision outcome is the 03:07Z ruling (R2-B M-4 above) |
| 6. R19-M1, M2, M3 consents | Erratum 4, M0c (refusal kind, "other" included), M0g (composer keeps mr's line, other consents and suffix), A2 ("consents entered" mark), with tests; refined by the 03:25Z ruling and its addendum (missing stored consent offers "consent now" or the move; other kinds the move only; the window guard, confirmed) |
| 7. R17-M4 trailer mechanics | S3: trailer accepted only at the signed N; manifest and signature published separately for the per-OS commands; the booted image reads nothing past N; Done-when rows |
| 8. Risk 12 draft number | Already draft 22 (R3-B M-8 fold) |

### R7 (Minor re-check of draft 8)

`PLAN-R7.md`, a re-check of draft 8: 0C/1I/9M/5N. Draft 8 folds its Minors and Nits;
R7-I1, M1 and M7 went to the UI brainstorm thread and are folded from its ruling of
2026-10-05 03:25Z.

| Finding | Fold |
|---|---|
| R7-I1 outcome of a production-profile refusal on the rehearsal key hash | UI brainstorm ruling 2026-10-05 03:25Z: S4 splits the triggers; a listed CHIPID is refused at the CHIPID row (rehearsal board: no registry entry, no exposure question); the rehearsal key hash on an unlisted CHIPID is an unexpected key, condemned with the exposure question; a Done-when row for each |
| R7-M1 source of the rehearsal key hash; "before its first row" | UI brainstorm ruling 2026-10-05 03:25Z: the hash is in the same committed file as the CHIPID list, built into every Sitting build; the key trigger fires at the key-slot read; "before its first row" dropped for it; the release-list test checks the hash |
| R7-M2 §3a E10 row owner | §3a: S4 confirms on the 16 MB mimic board (the address aliases on E3a's 4 MB Pico 2) |
| R7-M3 H0 waits on all of E3a | E3a: the pin is its first deliverable, and H0 and S1 wait only on it; the comparison against H0's values is tested in S4; §6 S1 row and no-cycle note |
| R7-M4 A5 needs M0d | A5 Depends M0d; §6 rows A5 and A8 split |
| R7-M5 S1 and A0d's invocation | S1 builds with the invocation A0d records, never a second one of its own (no new edge, so S1 does not wait on the M chain) |
| R7-M6 A0 replay crate before the vectors exist | A0: passes on the vectors that exist when A0 runs, and is re-run at M-1 and E1 |
| R7-M7 board #2's revision; the image-check path for an unrecorded revision | UI brainstorm ruling 2026-10-05 03:25Z: a revision is the pair (silicon revision from the chip, board version from the white label); H0 reads #1 and #2 and #3's revision; S4 Depends on #2's revision recorded; a claimed unrecorded version is refused, then decided by a later genuine retail read; the image check compares the revision the registry recorded (a different one condemned; this sentence is replaced by the 03:40Z ruling, see R8); risk 9, §3a |
| R7-M8 `RLIMIT_CORE` rationale | A5 restated: `PR_SET_DUMPABLE` 0 makes the kernel skip the dump; the core limit is defence in depth, ignored by the kernel for a pipe `core_pattern` but honoured by systemd-coredump; a test that both calls were made |
| R7-M9 `hot_public_record` and the floor | M0d: the record is at the stated index, and A9 checks that index against `hot_floor` before the call; A9 test |
| R7-N1 erratum 11 attribution | Erratum 11 split into two sentences |
| R7-N2 Windows and macOS controls not named | A5: the implementer names them, citing vendor documentation, before the tests; a test per OS |
| R7-N3 §9 item 14 boards | §9 item 14: "#1 to #3" in both places |
| R7-N4 erratum 7 and the unrecorded revision | Erratum 7 points to §3a and S4 |
| R7-N5 reviewer cited in M0g | M0g names the two sets, picked before the tests are written |

UI brainstorm ruling 2026-10-05 03:25Z, other points: the "consents entered" mark is
confirmed and is not a hard gate ("lines lost" or "none" sets it with no stored
consents; a setup made in the app has it at create) (A2); mr1 `create` refuses a lock-up
row without `--lockup-slot`, so A9a offers it and M0b's result carries it; S3's rollback
refusal and "nothing past N" are confirmed (S3).

Addendum to that ruling (coordinator, mirroring UI draft 22): the "consents entered"
mark is set at create in the app and asked once after a restore, and is not a gate
beyond that question (A2); refusal kinds gain "missing stored consent" (a lock-up row
without `--lockup-slot`: mr's text, then Advanced "consent now" with its kit-note line,
or the move), and any other refusal, such as an ended row, offers only the move
(erratum 4, M0c, A2); a window refusal is always handled as the short lock-up window,
never with "consent now", which keeps UI R18-I1 closed (confirmed by the UI brainstorm
thread under the same 03:25Z ruling, which also names `--reorder-slot` and
`--lockup-slot` as the only consents offered "consent now", `--open-slot` as never
stored, and re-entering the kit-note lines as a further way back in every case). Tests
in A2 and M0c.

| Finding | Fold |
|---|---|
| R7 follow-up: consent-now scope and the window guard | UI brainstorm ruling 2026-10-05 03:25Z (confirmed): erratum 4, M0c and A2 offer "consent now" only for `--reorder-slot` and `--lockup-slot` (missing stored consent); never for `--lockup-no-window` (window refusal follows the short-window row, R18-I1) or `--open-slot` (§10.2, never stored); other kinds the move only; re-entering the kit-note lines a further way back in every case; mark set at create, asked once after a restore; tests in A2 and M0c |

### R8

`PLAN-R8.md`, a re-check of draft 8: 0C/1I/8M/6N; with it the UI spec fold check
`UI-R21-fold-check.md` (the ids that touch the plan). Draft 8 folds what does not need a
ruling, and the rest from the UI brainstorm ruling of 2026-10-05 03:40Z, which replaces
the 03:25Z sentence on comparing a provisioned board's revision with the registry.

| Finding | Fold |
|---|---|
| R8-I1 provisioned-board revision check has no data path | UI brainstorm ruling 2026-10-05 03:40Z (replaces the 03:25Z registry sentence): S4 (a) compares the row set for the pair read, reference data inside the signed release, an unrecorded pair on a fork-keyed board condemned; (b) the pair on the check sheet (A11) compared for the same CHIPID (a different CHIPID follows the existing CHIPID row, not condemned); A9 stores the pair for every engraver; S4 Done-when: a provisioned board whose pair changed, condemned (the unrecorded-pair condemnation is replaced by the 03:55Z ruling, see R9-N4) |
| R8-M1 revision pair against the mimic's literals | UI brainstorm ruling 2026-10-05 03:40Z: the preparation script takes #1's recorded silicon revision (A4 expected, *inferred*) and writes #1's board version, so the mimic's pair is recorded; S4 Done-when wording (replaced by the 03:55Z ruling, see R9-M4) |
| R8-M2 #2 self-reference, #3's route, values after v1 | UI brainstorm ruling 2026-10-05 03:40Z: H0's reference-unit rule (only inventory-recorded slot-1 writes, else a sealed retail unit); no board is its own reference; H0 reads #3's full rows; §7 board table and risk 9; new pairs only through a later signed Sitting release (S3) (the reference-unit rule is replaced by the 03:55Z ruling, see R9-M4) |
| R8-M3 precheck order: key slots before the revision | UI brainstorm ruling 2026-10-05 03:40Z: S4 reads every row, then evaluates revision-independent rows, the pair, then per-pair rows; Done-when: a rogue key on an unrecorded pair condemned |
| R8-M4 precheck refusal: retired or condemned | UI brainstorm ruling 2026-10-05 03:40Z: S4 names each outcome (precheck fault or changed state: condemned; unrecorded pair: not provisioned; failed key row or flag, or repeated install failure: retired, may engrave public plates); Done-when rows; the spec's step-1 sentence is the spec thread's |
| R8-M5 composer lacks the `--lockup-slot` line | M0g: the composer adds the consented flag (`--reorder-slot` or `--lockup-slot`); round-trip tests for a composed `--lockup-slot` line and a row given both in turn |
| R8-M6 / R21-M3 tunnel drivers as modules | S1: no tunnel driver built in or as a module (`ipip`, `sit`, `ip6_tunnel`, `ip_gre`, `ip6_gre`, `ip_vti`, `ip6_vti`, with Kconfig symbols, `net/ipv4` and `net/ipv6` Makefiles checked); Done-when names the nine fallback interfaces |
| R8-M7 / R21-M4 step-4 refusal and R2 | M0b's result carries the per-row opening dates and safe gap; A9 shows the step-4 `create` refusal with them and offers the consent in Advanced, with a test; R2 gains the missing-stored-consent kind and a "lines lost" restore |
| R8-M8 unknown engraver and revision refusal in A7 and A9 | UI brainstorm ruling 2026-10-05 03:40Z: "unknown engraver" dropped; S4 uses the image check's existing CHIPID row; no new A7 row; A9 holds the unprovisioned state with its pair |
| R8-N1 §0 UI baseline | §0 row names everything draft 22 folds |
| R8-N2 / R21-N2 erratum 7 term | Erratum 7: "board version"; a revision is the pair |
| R8-N3 E10 dump not in S4's Done-when | S4 Done-when reads the E10 block location after an install on a mimic |
| R8-N4 owners of re-runs and wiring | A6's Done-when re-runs A0's replay crate; S4 wires and tests E3a's comparison against H0's table |
| R8-N5 exposure question at a provisioning precheck | UI brainstorm ruling 2026-10-05 03:40Z: asked only when A9's registry shows the CHIPID has taken seeds in a Refugium session (S4 trigger (ii), A9 registry) |
| R8-N6 the pin waits on §9 item 5 | E3a: the pin decision has no dependency; §9 item 5 gates only the board work (§6 row); no gate changed |
| R21-I1 revision check data path | UI brainstorm ruling 2026-10-05 03:40Z, as R8-I1 |
| R21-M1 "unknown engraver" row reference | UI brainstorm ruling 2026-10-05 03:40Z, as R8-M8 |

### R9

`PLAN-R9.md` (re-check of draft 8) with the UI fold check `UI-R22-fold-check.md`. Draft
8 folds the two Nits that need no ruling; the rest went to the UI brainstorm thread and
are folded per its ruling of 03:55Z, as are R22's plan-touching findings. Two decisions of
Brian's and the scope cut they bring are recorded here too.

| Finding | Fold |
|---|---|
| R9-M1 image check against the retail row set | UI brainstorm ruling 2026-10-05 03:55Z: fixed rows (retail value at the precheck, provisioned value at the image check) and revision rows (never written; the only reference data, per pair); image check (a) = fixed rows at their provisioned values and revision rows equal to the reference; S4, §3a, S3, erratum 7; Done-when: an honestly provisioned mimic passes |
| R9-M2 registry pair input path; holders' engravers | UI brainstorm ruling 2026-10-05 03:55Z: the offline computer shows CHIPID and pair with check characters over both; the user writes both on the check sheet and types both into the online app, which verifies them and stores the pair (S4, A7, A9, A11); the holder's CHIPID report carries the pair (A9 holder gates) |
| R9-M3 which real board S4 runs on | UI brainstorm ruling 2026-10-05 03:55Z: slot-1 key rows are fixed rows, so #1 to #3 qualify as reads; S4's real-board run, the PD boot row and risk 15 use a SeedHammer whose pair is recorded (#2 if it is); §7 board table |
| R9-M4 mimic preparation keyed to #1 | UI brainstorm ruling 2026-10-05 03:55Z: H0's two-agreeing-reads rule replaces "never its own reference"; the preparation script picks one recorded pair, refuses another silicon revision, and writes that pair's board version and revision rows (S4); §3a erase row, R2, §7 board table and risk 15 now say "the chosen recorded pair's silicon revision" (replacing R9-N2's "#1's") |
| R9-N1 / R22-N2 §0 UI baseline stale | §0 row adds R21 and the 03:40Z ruling |
| R9-N2 literal A4 outside S4 | §3a erase row, R2, §7 board table and risk 15 say "#1's recorded silicon revision (A4 expected, *inferred* until H0 reads it)", as S4 does (the "#1's" wording is replaced by R9-M4, see below) |
| R9-N3 "fork key" clause and the mimic profile | UI brainstorm ruling 2026-10-05 03:55Z: on a mimic the rehearsal key stands in for the fork key in the image check's fixed rows (S4) |
| R9-N4 unrecorded pair under an older release | UI brainstorm ruling 2026-10-05 03:55Z: at the image check a pair the running release does not know is refused, not condemned ("use the release you provisioned with or a later one"), no seed typed; replaces 03:40Z's condemnation; S4 Done-when, erratum 7, §3a, risk 9 |
| R9-N5 spec registry "records only" | Spec only (no plan change) |
| R9-N6 changed-pair Done-when claims too much | UI brainstorm ruling 2026-10-05 03:55Z: S4's Done-when says a move onto another recorded pair whose rows it matches is caught only by (b) |
| R22-M1 exposure question needs registry data offline | UI brainstorm ruling 2026-10-05 03:55Z: asked in the online app when a condemned outcome is recorded, if the registry shows the CHIPID took seeds; otherwise recorded condemned without asking (A9, S4) |
| R22-M3 no step puts the pair into the online app | UI brainstorm ruling 2026-10-05 03:55Z, as R9-M2 |
| R22-M4 no Failures rows for the pair outcomes | UI brainstorm ruling 2026-10-05 03:55Z: new image-check rows with A7 menu ids: a row differs, condemned; the pair differs on the same CHIPID, condemned; pair unknown, refused (S4, A7) |
| R22-M5 CHIPID comparison before the OTP verdict | UI brainstorm ruling 2026-10-05 03:55Z: the image check shows CHIPID and pair first, the user compares both with the check sheet, then the verdict; a different CHIPID goes to the CHIPID row with no verdict; #1 to #3 go through Refugium provisioning (precheck accepts slot 1 holding the fork key) (S4, §3a) |
| R22-M6 "BOOTSEL not seen" allows public plates | UI brainstorm ruling 2026-10-05 03:55Z: in provisioning the unit stays unprovisioned and engraves nothing ("use another SeedHammer, or a helper who can reach the button"); the image-check row keeps "engrave public plates only" (S4 and its Done-when) (the image-check "engrave public plates only" is replaced by the 04:00Z ruling, see R10-M5) |
| R22-N3 reference-unit rule looser in the spec | UI brainstorm ruling 2026-10-05 03:55Z: one rule, two agreeing independent reads of each pair (H0, §7 board table, risk 9) |
| E4 fork key (Brian 2026-10-05 03:40Z, card plus message) | §9 item 2 settled: development and rehearsals use `846aa289…`; a new fork key, made offline, replaces it before v1. E4: key-change step (new key made offline, hash in mnemonic-engrave's inventory, v1 fork release F9 for S7 signed under it, Brian's typed go-ahead); F9 names which key signs which release; §2 recon note, §6 note, risks 1 and 2, §7 board table, §9 item 13 (making the new key); §9 item 10 stays open, reworded for #1 to #3 carrying `846aa289…` ("§9 item 10 stays open" is replaced by Brian's decision card 2026-10-05 03:51Z, next row; E4 is now E4a and E4b, see R10-M7) |
| Jade deferred (Brian, decision card 2026-10-05 03:41Z) | Scope cut, "Coldcard only" in v1. Touched: §1 (out of v1); §2 recon (note on the Jade PIN conflict); §3a signer row; H0 (Jade dropped from the run and from the transcripts); A3a (Coldcard only, Jade transport, QEMU emulator and Jade feature removed, Done-when recorded at the `HWI` layer); A3b (Jade limits and their test removed); U0 (menu paths); R2 checklist (Jade clause); §7 signers line (QEMU emulator); risk 6 (rewritten, numbering kept); §9 item 3 settled. §6: no edge existed only for Jade |
| §9 item 10, new SeedHammers (Brian, decision card 2026-10-05 03:51Z; Brian 2026-10-05 03:51Z on SeedHammer #4) | §9 item 10 settled. S4 precheck: the TODO replaced by the accepted-key rule (one pinned fork key hash per Sitting release, slot 1 empty or that hash with valid bit clear, image check expects the same hash, slots 2 and 3 empty and not valid, no test-only exception; development builds pin `846aa289…`, #1 to #3 never run a v1 release; S7 pins the new key); S4 Done-when (a slot-1 hash other than the pinned one refused; the release run on #4); §3a white-label row (fixed rows name the pinned hash); H0 (#4's first use a raw read-only OTP read, a reference read for its pair); E4 (#1 to #3 stay development boards); R2 and R3 (engraver #4 under S7's release); §7 board table (#4 kept unconnected until H0, provisioned with the new key under Brian's go-ahead naming its CHIPID; a second new unit only if #4's pair matches no other qualifying unit or the rehearsals need more than one board); risks 2, 4, 14 and 15. Mimic and rehearsal-key text unchanged (the rehearsal key still stands in on mimics); risk 1 needed no change. §6: no new edge ("with valid bit clear" is widened by the 04:00Z prefix rule, see R10-M4 and R11-M3; the slot-1 hash outcome "refused" is corrected to condemned, see R11-M4) |

### R10

`PLAN-R10.md` (re-check of draft 8) with the UI fold check `UI-R23-fold-check.md`. The
items first sent to the UI brainstorm thread are folded per its ruling of 04:00Z.

| Finding | Fold |
|---|---|
| R10-I1 R2 and R3 rehearse S7's release on boards keyed to `846aa289…` | Folded per Brian, decision card 2026-10-05 03:51Z and confirmed by UI brainstorm ruling 2026-10-05 04:00Z: R2 and R3 Depends name §9 item 10 (SeedHammer #4 provisioned under E4b's key), §6 rows; S3 carries the one pinned fork key hash in each release's signed data (rehearsal builds `846aa289…`, S7 the new key); S4's accepted-key rule |
| R10-M1 A3a recording source; A3a and H0 circularity | A3a: recorder's serialised, versioned transcript format defines "byte for byte"; simulator session if drivable, else a fixture transcript, and replaying H0's real sessions is H0's Done-when |
| R10-M2 H0 confirms only Mk4 | UI brainstorm ruling 2026-10-05 04:00Z: H0 and the §3a signer row cover every Coldcard model v1 lists (Mk4, Mk5, Q), each on the spec's EDGE firmware floor; a model H0 cannot confirm is removed from v1's list |
| R10-M3 fixed/revision split is per bit | UI brainstorm ruling 2026-10-05 04:00Z: new §3b per-bit table from pico-sdk `otp_data.h` (datasheet section not fetched here; per the UI brainstorm ruling 2026-10-05 04:00Z, sourcing note, the header is the source for bit positions and H0 checks the table against the datasheet's OTP register section before S4 ships, as §3b and H0's Done-when now say; corrected by R11-M1), unclassified bits fail-closed; H0 reads `CRIT0`, all copies of `BOOT_FLAGS1` and the boot-key rows; H0's inventory check per bit; §3a row; S4 ("unclassified bits fail-closed" is replaced by the 04:15Z ruling, see R11-M6) |
| R10-M4 precheck accepted set and interrupted runs | UI brainstorm ruling 2026-10-05 04:00Z: the precheck accepts exactly the retail state or a prefix of the provisioning writes in their fixed order, anything else condemned (S4, §3a); Done-when: one interrupted prefix accepted and completed, one out-of-order state condemned |
| R10-M5 image-check "BOOTSEL not seen ... public plates only" | UI brainstorm ruling 2026-10-05 04:00Z: clause dropped; at the image check, no seed and no plates ("check the button route and cable; if it keeps failing, use another provisioned SeedHammer"); S4 and its Done-when |
| R10-M6 (a) as a new failure row | UI brainstorm ruling 2026-10-05 04:00Z: (a) and (b) fold into the existing OTP-mismatch row with its exposure rule and A7 id; the one new row is "pair unknown to this release" (A7, S4) |
| R10-M7 E4 combines decision and key change | E4 split: E4a (settled decision, Model B, procedure; no dependency; gates E3b and rehearsal F9) and E4b (new key made offline, typed go-ahead; gates only F9's release for S7, and S7); §6 rows, long pole, §4 owner row, risks 1 and 2, §7, §9 items 2 and 13; cycle check re-run |
| R10-M8 spec attributes the key decision to §9 item 10 | Spec only (fixed in the spec) |
| R10-M9 no recorded pair, no owner for the sealed unit | H0 Done-when: a pair recorded, or the missing read named as pending (#4's read or the second new sealed unit); S4 Depends: the run under the release needs #4's pair recorded; §9 item 10's settled text names the second-unit purchase (the S4 Depends clause is replaced by S7b and S7's Depends, see R11-I1 and R12-I2) |
| R10-N1 / R23-N4 §0 UI baseline stale | §0 row adds R22, 03:55Z, and Brian's 03:40Z and 03:41Z decisions |
| R10-N2 superseded fold rows unmarked | R9-N2, R8-I1, R8-M1 and R8-M2 marked as replaced, as R7-M7 does |
| R10-N3 E4 Depends vs §6 | E4a: no dependency (§6 "—"); E4b: E4a, Brian |
| R10-N4 key-making go-ahead names nothing | §5 notation and E4b: the go-ahead names the key sitting's date and the inventory entry it will fill |
| R10-N5 precedence of (b) and "pair unknown"; A9 unprovisioned | S4: (b) comes first and takes precedence (Done-when row); A9: unprovisioned also when provisioning did not see BOOTSEL |
| R23-M1, M2, N1, N2, N5 | Spec only (no plan change) |
| R23-M3 bits in neither class | UI brainstorm ruling 2026-10-05 04:00Z, as R10-M3 |
| R23-M4 no-seeds shortcut drops the rogue-key branch | UI brainstorm ruling 2026-10-05 04:00Z: S4 offline row shows verdict and custody instruction, the rogue-key image-suspect branch stays whatever the registry says; online exposure question only if the CHIPID took seeds; the image-suspect follow-up always appears online (S4, A9) |
| R23-M5 image-check "BOOTSEL not seen" row | UI brainstorm ruling 2026-10-05 04:00Z, as R10-M5 |
| R23-N3 "or a later one" assumes cumulative records | UI brainstorm ruling 2026-10-05 04:00Z: S3 pair records append-only, each release carries every earlier release's records; S3 test: a later reference set is a superset of the earlier one |

### R11

`PLAN-R11.md` (re-check of draft 8) with the UI fold check `UI-R24-fold-check.md`. Draft 8
folds the findings that need no ruling; the rest went to the UI brainstorm thread and
are folded per its ruling of 04:15Z.

| Finding | Fold |
|---|---|
| R11-I1 S4's release run and S7 form a cycle; #4's provisioning has no phase | UI brainstorm ruling 2026-10-05 04:15Z: new phase S7b (provision #4 under S7's release; irreversible, go-ahead naming #4's CHIPID and each step); S4's Done-when and Depends drop the #4 run; R2 and R3 depend on S7b; §6 row, no-cycle note, long pole; §7 board table; risks 2, 14 and 15; H0 Done-when; cycle check re-run |
| R11-M1 §3b source and the R10-M3 fold row | R10-M3 row now cites the 04:00Z sourcing note as §3b and H0's Done-when carry it; §3b's "same register description" marked *inferred* |
| R11-M2 prefix rule granularity and order | UI brainstorm ruling 2026-10-05 04:15Z: S4: prefix per OTP row write, partial copies included; a step resumable when its set bits are within its target; the fixed order (key rows, valid bit, image install, `DISABLE_OTP_BOOT`, Advanced `KEY_INVALID`, page locks only where provisioned differs from retail, §3b); a complete sequence goes to the image check; Done-when rows |
| R11-M3 slot-1 valid bit on #1 to #3 | UI brainstorm ruling 2026-10-05 04:15Z: the pinned key with its valid bit set is that step done, resume at the next, widening 03:51Z on purpose; a set valid bit with other key rows is sub-id (i) (S4) |
| R11-M4 / R24-M4 foreign slot-1 hash "refused" | S4 Done-when: condemned, at the precheck and by the image check's OTP-mismatch row with its exposure rule |
| R11-M5 A7 menu and "BOOTSEL not seen" | A7 and S4: the menu has its own rows, each with its own id, for "pair unknown to this release" (refused) and "BOOTSEL not seen" (no seed and no plates), as the spec's image-check Failures list them ("pair unknown" is now "refused: revision unknown", 04:40Z) |
| R11-M6 fail-closed fixed bits before the pair | UI brainstorm ruling 2026-10-05 04:15Z (changes 04:00Z): unclassified bits are revision bits, recorded per pair, a new revision differing in one an unrecorded pair (refused); §3b, §3a; H0: #1 to #3 qualify, two reads that disagree send a third sealed unit, then Brian |
| R11-M7 rotation under one key per release | UI brainstorm ruling 2026-10-05 04:15Z: each release's signed manifest carries a list of retired fork key hashes (erratum 12, S3 with a tamper test); an engraver with a retired key is retired at its image check, no public plates; any other key sub-id (i) (S4 and Done-when); E4a's Model B "rotation" means this; §9 item 15 (moving engravers to slot 2) deferred past v1 (the retired-key outcome is removed in v1 by the 04:40Z ruling, see R13; the retired-key-hash field stays, empty) |
| R11-N1 superseded fold rows unmarked | R1-A m7, R22-M6, the E4 fork-key row and the §9 item 10 row marked as replaced |
| R11-N2 S3 Done-when; where the key hash and reference data sit | Erratum 12: the pinned fork key hash and the reference data are in the signed manifest; S3 reads them only from it; S3 Done-when: a tampered key hash and tampered reference data refused, and the superset test |
| R11-N3 A3b per model; M15 Q4 | A3b Done-when replays for each model v1 lists, citing the Mk5 on EDGE 6.6.1X passing M15's Q4 (UI brainstorm ruling 2026-10-05 04:00Z) |
| R11-N4 R2's condemned outcomes on #4; host for #4's first read | UI brainstorm ruling 2026-10-05 04:15Z: R2's destructive rows on a mimic or the emulator, #4 only the passing path and non-destructive refusals (R2, §7); H0: #4's first read on the offline computer with E3a's pinned picotool, BOOTSEL by the button, never on an online machine |
| R11-N5 A9 registry bullet indent | A9: continuation lines re-indented |
| R24-I1 one OTP-mismatch pick and the rogue key | UI brainstorm ruling 2026-10-05 04:15Z, option (a): the OTP-mismatch row has sub-ids (i) rogue key, (ii) unknown image or refused range, (iii) any other difference, each with its own A7 id; shown offline by name, asked online; "not sure" maps to (i), with a test (A7, A9, S4) |
| R24-M2 bit-table source (plan side) | As R11-M1 |
| R24-M3 prefix states with no continuation | UI brainstorm ruling 2026-10-05 04:15Z, as R11-M2 and R11-M3 |
| R24-M1, N1 to N6 | Spec only (no plan change) |

### R12

`PLAN-R12.md` (re-check of draft 8) with the UI fold check `UI-R25-fold-check.md`, the
UI brainstorm ruling 2026-10-05 04:15Z addendum, and the UI brainstorm ruling 2026-10-05
04:30Z, which confirms the 04:15Z consistency folds and rules on the items sent to the
UI brainstorm thread.

| Finding | Fold |
|---|---|
| R12-I1 / R25-M3 S4 keeps the fail-closed rule | S4: unclassified bits are revision bits (UI brainstorm ruling 2026-10-05 04:15Z); S4's revision-row list adds every bit not otherwise classified (§3b) |
| R12-I2 S7 has no gate for #4's pair | UI brainstorm ruling 2026-10-05 04:30Z: S7 Depends H0 with #4's pair recorded under the two-unit rule, waiting for the third sealed unit if needed, never signed without it; S7 Done-when: #4's pair in the signed reference data; S7b names S7's check; §6 S7 row; H0 Done-when; §7, risk 2 ("pair" is now "revision id", 04:40Z, see R13-I2) |
| R12-M1 / R25-M4 exposure by sub-id | S4 and A9 handle exposure by sub-id: (i) every seed since provisioning plus the image-suspect follow-up; (ii) its own rule (R25-M2 below); (iii) the exposure question from the last passing check; no seeds: condemned without asking |
| R12-M2 / R25-M5 foreign slot-1 hash vs the retired list (history) | S4 Done-when: a hash other than the pinned one and not on the retired list is sub-id (i); the retired case is its own row |
| R12-M3 / R25-N7 §9 item 13 and R2's OTP go-ahead | §9 item 13 lists S7b in place of R2; R2: no OTP write on #4 (S7b did), mimic burns under §9 item 5 |
| R12-M4 third sealed unit missing | §7 board table ("only if" dropped), §9 item 10, risk 2, H0's pending list: a third sealed unit if two reads disagree, then Brian's ruling |
| R12-M5 R2's step-7 condemned outcomes on a mimic | UI brainstorm ruling 2026-10-05 04:30Z: on a mimic under a `rehearsal` test build, or the emulator, as the image-check rows do; never under S7's release, never on #4, no condemned verdict against #4's CHIPID (R2) |
| R12-N1 lower-case sentence, thin citation | S4: sentence rewritten, citing 04:00Z, 04:15Z addendum and R11-M5 |
| R12-N2 superseded fold rows | R10-M3 and R10-M9 marked as replaced |
| R12-N3 0x040404 is pages 1 and 2's `LOCK1` | §3b row and S4: retail `LOCK0` 0, and `LOCK1` 0x040404 for pages 1 and 2 (UI §4.4; `otp_data.h` gives the `PAGEn_LOCK0`/`LOCK1` fields, not retail values, so the value rests on the inventory and H0's read) |
| R12-N4 two meanings of "retired"; order against pair unknown | UI brainstorm ruling 2026-10-05 04:30Z: registry states Retired (public plates) and Retired (earlier key), each with its own A7 id (A7, A9, S4); the retired-key test is a fixed-bit evaluation, before the pair; "pair unknown" after it (S4) (Retired (earlier key) is removed by the 04:40Z ruling; one state, "Retired", see R13) |
| R12-N5 §6 "Brian" convention | §6: "Brian" on every phase with a typed go-ahead or bench time (E3b, E4b, F9, S4, S7, S7b, R1, R3, R4; H0 already), with a note |
| R12-N6 risk 4 omits S7b | Risk 4 names S7b |
| R12-N7 revision-bit change without a white-label change | UI brainstorm ruling 2026-10-05 04:30Z: at the precheck, clean fixed bits with differing revision bits are refused ("this board's revision rows differ from the record; cannot check it yet"), the registry notes the variant, a variant recorded only under the two-unit rule keyed by its full revision-bit set; at the image check any change is (iii) (S4, H0, §3b, §3a, A9) (the variant rule is replaced by the revision id of the 04:40Z ruling, see R13) |
| R25-I1 retired key without precedence | UI brainstorm ruling 2026-10-05 04:30Z: Retired (earlier key) only when every other row is at the earlier release's provisioned value; a rogue key is (i), any other mismatch (iii); S4 test: retired key plus a slot-2 key is (i) (removed in v1 by the 04:40Z ruling, see R13) |
| R25-M1 resume rule over rows with revision bits | S4: "every fixed bit already set"; revision bits in those rows are compared as revision bits after the pair check |
| R25-M2 sub-id (ii) circular | UI brainstorm ruling 2026-10-05 04:30Z: (ii) is an unknown image in flash or a refused flash range, exposure by itself for every seed since the last passing image check of that CHIPID (none if the registry shows none), with the image-suspect follow-up; the flash rows name it (ii) (A7, A9, S4) |
| R25-N1 ECC key rows compared raw | S4: partly written key rows read, compared and completed raw (picotool 2.3.1 `otp get -r`/`otp set -r`, "raw 24-bit values", checked in `main.cpp`; `otp_data.h` marks the boot-key rows ECC); that a partial ECC row is meaningful only raw is *inferred*, S4 confirms on a mimic; Done-when row |
| R25-N2 retired key with its valid bit clear | UI brainstorm ruling 2026-10-05 04:15Z, addendum: the precheck refuses a listed retired key (exact match, valid bit set or clear) as "provisioned for an earlier fork key", records Retired (earlier key), writes nothing; any other non-empty slot 1 is (i); A7 id "retired: earlier fork key" (online: retired, no exposure question); S4 provoked row on the emulator or a mimic with a rehearsal-listed retired hash (removed in v1 by the 04:40Z ruling: any slot-1 key other than the pinned hash is (i), see R13) |
| R25-N5 precheck faults without sub-ids | UI brainstorm ruling 2026-10-05 04:30Z: precheck faults use the sub-ids, shown by name offline: a key fault (i), a refused flash range (ii), any other fixed-bit fault (iii) (S4, A7, A9) |
| R25-N3, N4, N6 | Spec only (no plan change) |

### R13

`PLAN-R13.md` (re-check of draft 8) with the UI fold check `UI-R26-fold-check.md`, and
the UI brainstorm ruling 2026-10-05 04:40Z, which removes the retired-key outcome from
v1 and replaces the pair and its variants with one revision id. Live text no longer uses
"pair" or "variant" for a board revision, or the retired-key outcome. Fold rows in this
section and earlier ones that use pair, variant, retired-key or third-unit wording are
history: they record the terms of their time, and the rules they state are superseded by
the 04:40Z ruling where it differs (R14-M3).

| Finding | Fold |
|---|---|
| R13-I1 precheck retired-key refusal without precedence | Settled by UI brainstorm ruling 2026-10-05 04:40Z, part A: no retired-key outcome in v1; any slot-1 key other than the pinned hash, with or without its valid bit, is sub-id (i) (S4 and Done-when); S3 keeps the retired-key-hash field, empty in v1 (erratum 12, S3); rotation and slot 2 are one deferred §9 item 15; E4a |
| R13-I2 S7's gate checks the pair, not the variant | UI brainstorm ruling 2026-10-05 04:40Z, part B: S7 Depends and Done-when need #4's exact revision id in the signed reference data; S7b; H0's two-unit rule per revision id; §7; risk 2 |
| R13-I3 / R26-I2 several variants under one pair | UI brainstorm ruling 2026-10-05 04:40Z, part B: the revision id (short hash over silicon revision, board version and full revision-bit set) keys the reference data; the image check computes it, shows it beside the CHIPID, and a different id on the same CHIPID is (iii); a move between revision sets changes the id and is caught (§3b, §3a, erratum 7, S4, A7, A9, A11, H0) |
| R13-M1 §3b table reflowed | §3b restored as a table from 7912ec7, with the later page-lock edit (R12-N3) re-applied |
| R13-M2 offline image-suspect follow-up for (ii) | S4: the offline row shows the image-suspect branch for sub-ids (i) and (ii), as 04:30Z item 3 says |
| R13-M3 retired-key precedence omits the flash state | Settled by UI brainstorm ruling 2026-10-05 04:40Z, part A (no retired-key outcome in v1) |
| R13-M4 / R26-M3 variant refusal without an A7 id or registry path | UI brainstorm ruling 2026-10-05 04:40Z, part C: one outcome "refused: revision unknown", one A7 id, recorded online as unprovisioned with the revision id noted (S4, A7, A9) |
| R13-N1 R2 omits Brian | R2 Depends and §6 R2 row add Brian (bench time) |
| R13-N2 §3a row ignores the retired-key refusal | Moot under UI brainstorm ruling 2026-10-05 04:40Z; the §3a row now says fixed-bit faults condemn with their sub-id and "refused: revision unknown" |
| R13-N3 / R26-N4 two names for the retired-key id | Moot under UI brainstorm ruling 2026-10-05 04:40Z: the retired-key id is removed; the one remaining state is named "Retired", as the spec names it, with its own pick (A7, A9, S4) |
| R13-N4 tests for precheck sub-id display and retired-before-pair-unknown | S4 Done-when: each precheck fault shown with its sub-id by name, a state changed between reads shown as (i); the retired-key order test is moot under UI brainstorm ruling 2026-10-05 04:40Z |
| R13-N5 §9 item 13 lists R3 under OTP writes | §9 item 13: R3 kept under mainnet funds, labelled "writes no OTP"; OTP writes are E3b, S4 and S7b |
| R13-N6 R2's `rehearsal` route names a provisioning-crate feature | R2: step-7 verdicts on a mimic are recorded against the mimic's CHIPID by a test build of the online app with the test-only `rehearsal` feature, which A0d keeps out of every release build, never touching #4's entry |
| R13-N7 | Spec only (no plan change) |
| R13-N8 risk 9 omits variant refusals | Risk 9: a revision id with no record is refused, including a new production run that changes a revision bit without a new board version |
| R26-I1 retired row and the flash mismatch | Settled by UI brainstorm ruling 2026-10-05 04:40Z, part A |
| R26-M1 precheck retired precedence undefined | Settled by UI brainstorm ruling 2026-10-05 04:40Z, part A |
| R26-M2 Retired (earlier key) drops the custody rule | Settled by UI brainstorm ruling 2026-10-05 04:40Z, part A; the one "Retired" state keeps the custody rule (A9, S4) |
| R26-N2 image-check order of the retired test | Moot under UI brainstorm ruling 2026-10-05 04:40Z; S4 states the image check's order: CHIPID and revision id first, (b), then "refused: revision unknown", then (a) |
| R26-N3 generic "retired" wording | Under UI brainstorm ruling 2026-10-05 04:40Z there is one state, named "Retired" in A7, A9 and S4, as the spec names it |
| R26-N5 "a key fault is (i)"; state change between reads | UI brainstorm ruling 2026-10-05 04:40Z, part D: any key fault, including a valid bit without a matching hash, and a state change between reads are (i) (A7, S4) |
| R26-N1, N6 | Spec only, or informational (no plan change) |

### R14

`PLAN-R14.md` (re-check of draft 8, ad31378) with the refinements of the UI brainstorm
ruling 2026-10-05 04:40Z (two different ids are two revisions; the id's length and the
precheck rule for a known id whose rows differ, R27-M2; the image check's "revision
unknown", R14-M1).

| Finding | Fold |
|---|---|
| Refinement: different ids are different revisions | UI brainstorm ruling 2026-10-05 04:40Z: an id is recorded once two qualifying units produce that exact id; the third-unit step is dropped; Brian rules only when no second unit with an id can be found and that blocks a phase (S7, for #4): H0 and its Done-when, S7, §7 board table, risk 2, §9 item 10 |
| R27-M2 known id with different rows; id length; recording | UI brainstorm ruling 2026-10-05 04:40Z: the precheck refuses a known id whose revision rows differ from its reference as "refused: revision unknown"; at the image check the same mismatch is (a), sub-id (iii) (S4 and Done-when, §3b); §3b fixes the id at the first 64 bits of SHA-256 over a defined canonical encoding (domain tag, silicon revision, board version, revision-bit set in table and address order, white-label bytes), shown in the CHIPID check-character form; recording refuses an id already recorded with different rows (A9 test, A7 vectors; the recording test moved to S3 by R15-M1) |
| R14-M1 image-check "revision unknown" | UI brainstorm ruling 2026-10-05 04:40Z: the image-check pick "Image check: revision unknown", separate from the precheck's "Refused: revision unknown" (names as in the spec); at the image check, no seed and no plates, registry state unchanged with the revision id noted, text "use the release the board was provisioned with or a later one"; its own A7 id, separate from the precheck's (A7, A9, S4); A9 test that the image-check id leaves the state unchanged and the precheck id records unprovisioned |
| R14-M2 no owner for the revision-id function | §3b owns the function; A7 implements it with vectors; H0 records the raw inputs (silicon revision, board version, revision rows) alongside each id so it can be recomputed; reference records carry them (S3); the mimic preparation reads them (S4). No Depends line changed, so §6 is unchanged; cycle check re-run, no cycle |
| R14-M3 superseded rows unmarked | R13 preamble reworded: rows using pair, variant, retired-key or third-unit wording are history superseded by 04:40Z; R12-M2 / R25-M5 row labelled "(history)" (R25-M5 is mapped in that same row) |
| R14-M4 partly written pinned key | S4 and its Done-when: "other than the pinned hash or a prefix of it (valid bit clear)", and key rows other than the pinned hash with the valid bit set, as the spec says |
| R14-N1 A7's list sentence | A7: the menu rows split into separate sentences; the deliverable list resumes with "A7 also implements … and holds the policy check" |
| R14-N2 "per board revision"; "disagree" | H0 Delivers "per revision id, with each id's raw inputs"; "disagree" sentences replaced by the refinement (H0, §7, risk 2, §9 item 10) |
| R14-N3 §1 and §0 lag | §1 adds fork key rotation (UI spec §13; §9 item 15) to the out-of-v1 list; §0 names the rulings through 04:40Z |
| R14-N4 "pair" in another sense | §6: "so neither waits on the other"; the FOLLOWUPS term kept |
| R14-N5 | Spec only (sent to the UI thread) |
| R14-N6 trigger labels | S4: production-profile triggers relabelled (p1) and (p2) |
| Spec alignment (steps 3 and 5; image-check order) | S4: before the key step and before `DISABLE_OTP_BOOT`, provisioning re-reads the CHIPID and OTP state, and any change condemns as sub-id (i); at the image check, (b) condemns as (iii) even when the id is also unknown, then "Image check: revision unknown", then (a); erratum 7 and the §3a row use the same names |

### R15

`PLAN-R15.md` (re-check of draft 8, 1bb7207) and the plan side of the UI fold check R28
(`UI-R28-fold-check.md`: M1, M2, N1), with the UI brainstorm ruling 2026-10-05 04:55Z
(on R15-I1; it also confirms the R28-M2 split).

| Finding | Fold |
|---|---|
| R15-I1 revision-id encoding ambiguous | UI brainstorm ruling 2026-10-05 04:55Z: §3b now defines the id byte for byte: u16 big-endian length-prefixed strings, the domain tag as one; the silicon revision as the token `A` plus the boot ROM version byte at 0x13 in decimal, not picotool's text; the board version as the white-label `SCSI_INQUIRY_VERSION` string, decoded per `otp_data.h`, empty if absent or Unicode; each distinct revision row once, in ascending address order, with its address; non-ECC rows masked to the union of their revision bits, three bytes; ECC rows as their 16 data bits; rows with no revision bit left out; the white-label rows bounded to the address plus 0 to 381, rows past 0xfff left out; display like the CHIPID. Vectors V1 to V6 computed with `hashlib.sha256`, input hex shown, every id pending H0's datasheet check (V3, V4 also the board-version field and string rows' ECC form). A7's Done-when reproduces them with a test per case |
| 04:55Z: raw inputs are the primary record | §3b and H0 (text, Delivers): H0 records every row read and every copy, raw; ids are derived, recomputed from the raw inputs if §3b changes before S7 is signed; nothing freezes until S7 signs; before A7 lands H0 derives ids with a script reproducing §3b's vectors |
| 04:55Z: unreadable revision row at the precheck | Condemns as sub-id (iii): §3b, §3a row, S4 (text and Done-when), A7 test. H0 confirms a retail unit reads every compared row; otherwise a spec change is filed before S4 ships (H0 text and Done-when) |
| 04:55Z: items pending H0 | §3b marks pending H0: the boot ROM version byte as the silicon revision (from picotool 2.3.1's source), `SCSI_INQUIRY_VERSION` as the board version (from `PLAN-R2-A.md`'s reading of the fork), the string rows' ECC form, and every vector's id (datasheet check of the table); H0 settles them |
| R15-M1 recording rule has no owner | S3: the reference-set builder computes each id from H0's raw inputs with A7's function and refuses an id already recorded with different inputs (silicon revision, board version or rows), with a test; S3 Depends and §6 gain A7 (cycle check re-run: no cycle, 59 phases, all upstream of R4); A9's recording test dropped, its two outcome tests kept; H0: ids final only when S3 builds them; R14's R27-M2 row updated |
| R15-M2 "known id, rows differ" reachability | S3: loading a reference set recomputes every id and refuses an inconsistent record, with a test; S4: the branch is the collision guard, provoked by injecting a record in a `rehearsal` test build or on the emulator (text and Done-when); §3b names it |
| R15-M3 "makes up the second read" | H0, §7 board table, risk 9: a new sealed unit makes up the second read only if it gives the same id; a different id is a new revision needing its own second unit |
| R15-N1 what Brian rules | S7, H0, §7, §9 item 10: whether #4's id is recorded from its single read, named as an exception in the reference record, or S7 waits; the two-unit rule names this exception (H0, §3b, §3a row, risk 9) |
| R15-N2 summaries omit the known-id case | Erratum 7, §3a row, risk 9: "or a known id whose revision rows differ from its reference" |
| R15-N3 Reading 1 has no row | Refinement: one Retired name (Reading 1) confirmed; no change (A7, A9, S4 already use one Retired state) |
| R28-M1 "yet / once recorded" for a known id | Erratum 7, §3a row, S4, risk 9, §3b: the "provisioned later" wording is limited to an id with no record; a known id whose rows differ is never recorded for those rows (recording refuses it), so the board stays unprovisioned under every release |
| R28-M2 CHIPID change between reads | Confirmed by UI brainstorm ruling 2026-10-05 04:55Z: S4: a different CHIPID at a re-read stops provisioning with no verdict; an OTP state change on the same CHIPID is sub-id (i) (04:40Z, part D) (text and Done-when); the R14 "Spec alignment" row's "any change" is history |
| R28-N1 id wording | "the first 64 bits (so at least 64)" and "canonical revision-bit encoding" in §3b, erratum 7, the §3a row, H0 and S4 |
| R28-M3, N2 to N5 | Spec only (no plan change) |

### R16

`PLAN-R16.md` (re-check of draft 8, 3ccea43), with the addendum to the UI brainstorm
ruling 2026-10-05 04:55Z and its R16 rulings (both cited as 04:55Z), and the UI fold
check R29-M1's plan wording. The R15 table's R15-I1 row ("ECC rows as their 16 data
bits", vectors V1 to V6) is history, superseded by the R16-I1 row.

| Finding | Fold |
|---|---|
| 04:55Z addendum: redundant copies | §3b item 4: every redundant copy is its own row, never a combined value, so disagreeing copies always change the id |
| 04:55Z addendum: "any copy" valid-bit rule | Kept, because the address-valid bit is needed (an unwritten address of 0 would walk the chip's own rows); §3b says it only decides the walk and the board-version decode, and cites the boot ROM's per-bit majority read of three-copy rows (pico-bootrom-rp2350 `varm_otp.c` L429-434); that the boot ROM reads `USB_BOOT_FLAGS` this way is pending H0's datasheet check |
| R16-I1 ECC rows as raw 15:0 | UI brainstorm ruling 2026-10-05 04:55Z, option 1: §3b hashes every ECC row as its full raw 24 bits (data, ECC, bit-repair), citing the boot ROM's BRP inversion (`varm_otp.c` L287-293, L394-397), pending H0's datasheet check; every row is now three bytes; "the full revision-bit set" reads "as §3b encodes it" in erratum 7, the §3a row, H0, S4 and risk 9; vector V7 (`FLASH_DEVINFO` raw 0xff0c00 against V3's 0x1e0c00, same bits 15:0) gives a different id; A7 test |
| R16-M1 comparison form | §3b: every comparison of revision data is byte equality of the id's preimage (recording, S3's load check, the precheck's "rows differ", (a)); records ship the preimage with the raw reads as provenance; S3 (text and Done-when, including two reads that differ only in fixed bits accepted) and S4 (precheck, (a)) point at it |
| R16-M2 white-label walk into fixed rows | UI brainstorm ruling 2026-10-05 04:55Z, option 1: at the precheck a structure or string landing on a row with a fixed bit (every row provisioning writes included) is "Refused: revision unknown"; it cannot arise at the image check (§3b item 5, §3a row, S4 text and Done-when); H0 confirms no retail unit points there, else a spec change before S4 ships (text and Done-when); vectors V5 and V9 flagged; A7 test |
| R16-M3 part order | §3b: four parts in a stated order with framing as a rule; item 5 only names the white-label rows, which are merged into item 4's single ascending stream (the reading V3 used); a structure below 0x038 comes before `CRIT0` (vector V8, A7 test) |
| R16-M4 | Spec only (the R29 fold) |
| R16-N1 `otp_data.h` quote | §3b item 3: Latin-1, no widening claim; "Unicode values will be ignored if specified for other fields", so the board version is then empty; the fork's package fallback is not used |
| R16-N2 two-unit rule not enforced | §3b and S3: each record carries the CHIPIDs of its two qualifying units or the named exception (Brian's typed ruling naming #4's CHIPID and the revision id); the builder refuses a record with neither, with a test |
| R16-N3 script uncited; V5's row 0x1003 | §3b and H0 cite `design/agent-reports/PLAN-R15-revid-vectors.py` (name kept) as the reference implementation until A7 lands; V5's impossible row dropped; the script is updated (ECC rows raw, the fixed-row flag, V7 to V9) and every vector recomputed; all nine re-verified with `sha256sum` over the hex, in the script's output and in the plan's text |
| UI R29-M1 single-read exception | H0, S7, §3b, §3a row, §7 board table, risk 9 and §9 item 10: a single-read record for #4's id only on Brian's typed ruling naming #4's CHIPID and the revision id, never by default |

### R17

`PLAN-R17.md` (re-check of draft 8, 6985014) and the plan mirrors of the UI fold check
R30 (`UI-R30-fold-check.md`), with the second addendum to the UI brainstorm ruling
2026-10-05 04:55Z and its R30-M2 and R17-M1 rulings (all cited as 04:55Z). The R16 table's
"any copy" row is history, superseded by the second-addendum row.

| Finding | Fold |
|---|---|
| 04:55Z second addendum: valid-bit majority | §3b: a `USB_BOOT_FLAGS` valid bit counts as set by a per-bit majority over the three copies, as the boot ROM decides the white label (pico-bootrom-rp2350 `usb_device.c` L1755-1762), pending H0's datasheet check; replaces the "any copy" rule; vector V10 (one copy set, two clear: no white label walked); A7 reproduces V1 to V10; the script uses the majority |
| R17-M1 walk vs the boot ROM's ECC read | UI brainstorm ruling 2026-10-05 04:55Z (both options): §3b item 5: the walk reads each walked row (every white-label row) as the boot ROM's ECC read does, BRP undone and a single-bit error corrected (`usb_device.c` L1124, L1153, L1761; `varm_otp.c` L394-397, L410-411; the correction rule pending H0's datasheet check); a walked row that is not a clean ECC encoding is "Refused: revision unknown" at the precheck; an uncorrectable walked row is unreadable, (iii) with A7's CHIPID-only form; the hash still covers all 24 raw bits. Erratum 7, the §3a row and risk 9 add the refusal; H0 confirms retail walked rows are clean, else a spec change before S4 ships (text and Done-when); vectors V11 (BRP-inverted address row) and V12 (a corrected definition), both refused, and V13 (uncorrectable, no id); A7 tests; S4 text and Done-when (injected raw OTP reads in a `rehearsal` test build); the script decodes as the ECC read. V1 to V10 unchanged (every walked row in them is clean) |
| R17-M2 raw reads demoted to provenance | §3b: each record carries H0's raw reads, the primary record (04:55Z), and the preimage derived from them; comparisons use the preimage; S3 (text and Done-when): the builder and the load check re-derive the preimage from the raw reads (each qualifying unit's, which must agree) and refuse a mismatch |
| R17-N1 the rule's citation and reason | §3b item 5: an address of 0 is no white label, as in the boot ROM (`usb_device.c` L1116), so the walk never reaches the chip's own rows; the majority citation is `usb_device.c`; the old "unwritten address of 0" reason is dropped; the script matches (no vector changes) |
| R17-N2 a board-version character past 0xfff | §3b item 5: it reads as 0x00 (U+0000), as the script does |
| R17-N3 erratum 7 and risk 9 | Both add the white-label structure or string landing on a row with a fixed bit to the precheck's "Refused: revision unknown" causes |
| R17-N4 "on the emulator" in S4 | S4 text (the R15-M2 injection) and Done-when (the rehearsal-key row, the R16-M2 refusal, the (a) rows): by injecting raw OTP reads into S4's read layer in a `rehearsal` test build; "on the emulator" dropped there |
| R30-M2 (ruling: option 1) | A7: when no revision id exists, the CHIPID-only form (check characters over the CHIPID, an explicit "no revision id" mark, the sub-id), used only to record a condemned outcome, with a test; A9: accepted only to record a condemned outcome, refused for provisioning, with a test; S4 Done-when: an unreadable revision row gives that form |
| R30-N5 "state that changes between reads" | A7, S4 (the precheck sub-ids and the outcome list): "an OTP state change on the same CHIPID between reads" |
| R30-M3 exception scope | Checked: the plan already limits the single-read record to #4's id, on Brian's typed ruling naming #4's CHIPID and the revision id (§3a row, §3b, H0, S3, S7, §7, risk 9, §9 item 10); no change |
| R30-M1, M4, N1 to N4 | Spec only (no plan change) |

### R18

`PLAN-R18.md` (re-check of draft 8, 8ab1c67) and the plan side of the UI fold check R31
(`UI-R31-fold-check.md`: M2, M3, N7), with the UI brainstorm ruling 2026-10-05 04:55Z's
R18 rulings (cited as 04:55Z) and the R30-M2 ruling's option 1 (no id after a fixed-bit
fault). The R17 table's "(every white-label row)" condemnation is history, narrowed by
the R18-M5 row.

| Finding | Fold |
|---|---|
| R18-M1 fixed-row refusal vs uncorrectable condemnation | UI brainstorm ruling 2026-10-05 04:55Z: condemnation wins, (iii) with A7's CHIPID-only form; §3b item 5 states the precedence; vector V14 (a structure over `BOOT_FLAGS1` whose valid entries read uncorrectable: no id); the script tests the condemnation first; A7 test; S4 text and Done-when |
| R18-M2 / R31-M3 no-id cases | R30-M2 ruling, option 1: a fixed-bit fault condemns before the id is computed; the CHIPID-only form covers every no-id case (a fixed-bit fault, an unreadable revision row at the precheck or the image check, an uncorrectable walked row the boot ROM reads): §3b, A7 (trigger list and test per case), A9 (test per case), S4 (precheck text; image check: such a row condemns as (iii) before (b); Done-when rows for each), §3a row; §3b's "(b) catches a moved pointer" adds the no-id (iii) case |
| R18-M3 / R31-M2 item-5 refusals are permanent | §3b item 5, erratum 7, the §3a row, S4 and risk 9: only an id with no record is provisioned once a record ships; a board refused under §3b item 5 (pointer on a fixed-bit row, a walked row not clean, an uncorrectable row the boot ROM never reads) stays unprovisioned under every release, whatever is recorded for its id |
| R18-M4 ECC-read semantics unscheduled | H0's settle list and Done-when: the datasheet OTP chapter's ECC read (BRP with both bits, the one-bit case, correction and detection, what an uncorrectable read returns), and a bench check on an E3a 4 MB Pico 2 (BRP, one-bit-BRP, single-bit-error and two-bit-error rows raw-written to spare user rows, ECC-read with the pinned picotool); §3b: the boot ROM source has no ECC-read error path, so the uncorrectable result is hardware behaviour, pending H0 |
| R18-M5 uncorrectable rows the boot ROM never reads | UI brainstorm ruling 2026-10-05 04:55Z: only rows the boot ROM reads can condemn: the address row under the majority address-valid bit, structure rows whose majority valid bit is set, and the string rows of such definitions other than 0x0000 and 0xffff (`usb_device.c` L1118-1124, L1144-1153, L1758-1761); any other uncorrectable walked row counts as 0 for the walk and is "Refused: revision unknown", permanent, with the id computed (every row is hashed raw) and noted; vector V15; the script tracks the boot ROM's rows; A7 test; S4 Done-when |
| R18-M6 | Spec only |
| R18-N1 "bits 23:22 set" | §3b item 5: "either of bits 23:22 set"; a row with exactly one set is decoded without inversion, correction over bits 21:0 (picotool main.cpp L9247); hardware case pending H0 |
| R18-N2 "reads, which must agree" | §3b and S3: a preimage from each qualifying unit's raw reads; the preimages are equal to each other and to the record's |
| R18-N3 majority rule over-pended | §3b: settled by the boot ROM source (the A4 ROM, as `PLAN-R18.md` reads its tag); only the datasheet's confirmation and the retail units' ROM are pending H0 |
| R18-N4 / R31-N7 unqualified state change | S4 Done-when: "an OTP state change on the same CHIPID between reads condemned as (i)" |
| R18-N5; R31-M1, N1 to N6, N8 | Spec only (no plan change) |

### R19

`PLAN-R19.md` (re-check of draft 8, a468240) and the plan side of the UI fold check R32
(`UI-R32-fold-check.md`: N4, M4, M5), with the UI brainstorm ruling 2026-10-05 04:55Z's
R32 rulings (cited as 04:55Z). The R18 table's "string rows of such definitions" set is
history, narrowed by the R19-M1 row; its "R30-M2 ruling's option 1" attribution is
history, corrected by the R19-N2 row.

| Finding | Fold |
|---|---|
| R19-M1 boot-read string set too wide | §3b item 5: the boot ROM's exact string reads, by consumer buffer (30 or 60 bytes for 4 to 6, 11 for 8, 8, 16 and 4 for 9 to 11, 127 for 12 to 15), with no string row for a Unicode definition at index 8 or more (pico-bootrom-rp2350 c6cdb17: `usb_device.c` L1144-1157, `nsboot_usb_client.c` L275, `usb_virtual_disk.c` L385, L396, L487, L526, `usb_msc.c` L242-244, `scsi_ir.h` L21-23, `index_html.h` L14, all read for this fold), pending H0; vectors V16, V17 (refused, with ids) and V17's control (no id); V13 to V15 keep their statuses and ids; the script's `CAP` table; A7 test; S4 text and Done-when |
| R19-M2 the bench's picotool path | H0: hardware ECC reads with `picotool otp dump --ecc` (main.cpp L9331-9399, `bEcc` at L9333 and L9378), raw with `otp get -r`; §3b: the both-bits rule rests on `varm_otp.c` L394-397, L9247 named as a display path; still pending H0 |
| R19-M3 V14 fails the fixed bits | V14 restated over an accepted prefix state (retail `CRIT1` and slot 0, slot 1 the pinned hash, `KEY_VALID` 0x3 in three copies); its status and preimage are unchanged (`CRIT1` bit 0 is masked, the boot-key rows are left out); the vector preamble says the statuses are the id function's, with the fixed bits evaluated first at the precheck; S4 Done-when spells the state out and adds the retail `KEY_VALID` 0x1 case, refused |
| R19-M4 image-check order | S4 and §3b: the image check compares the CHIPID first (a different CHIPID: no verdict), then a no-id condemnation, then (b), "Image check: revision unknown" and (a); S4 Done-when: a different CHIPID with an uncorrectable boot row gets no verdict |
| R19-M5 A4 boot ROM unscheduled | H0's settle list and Done-when: every retail unit read reports A4, so the A4 source (pico-bootrom-rp2350 c6cdb17) governs the majority rule, the address-0 rule and the boot-read rows; another revision is filed as a spec change before S4 ships; §3b cites c6cdb17, tag `A4` |
| R19-N1 H0 Depends | H0 Depends and §6: §9 item 5 (the bench Pico 2 burn); cycle check re-run: no cycle, 59 phases |
| R19-N2 attribution | §3b: no id after a fixed-bit fault follows the fixed-bits-first precheck order (spec step 1, R29-M2), within the R30-M2 ruling, which allows either |
| R19-N3 / R32-N4 §3a row | The item-5 refusals stated once, "condemnation wins over every §3b item 5 refusal", and the image check's CHIPID-first and no-id cases |
| R32-M5 (ruling: option 1) | UI brainstorm ruling 2026-10-05 04:55Z: "only rows the boot ROM reads can condemn" is scoped to walked rows; an uncorrectable or unreadable walked row the boot ROM never reads is "Refused: revision unknown", permanently (with no id when the row cannot be read: it has no raw value); unreadable fixed-bit rows and §3b revision rows still condemn (iii); §3b, the §3a row, S4 text and Done-when; vectors V18 (refused, no id) and V19 (condemned); the script models a row the host cannot read; A7 test. Follow-up ruling (UI brainstorm ruling 2026-10-05 04:55Z): V18's refusal is recorded with A7's CHIPID-only form ("no revision id" mark), as unprovisioned, and A9 still refuses that form for provisioning (A7, A9 text and test, §3b, S4 Done-when); the carve-out is the precheck's only, and at the image check any unreadable row condemns as (iii) (§3b, S4) |
| R32-M4 (ruling: option 1) | UI brainstorm ruling 2026-10-05 04:55Z: the precheck pick has two *default* texts, "This Sitting release cannot check this board's revision yet" only for an id with no record, and the same without "yet" for the permanent causes; A7 (one id, two texts, a test) and S4 (text and Done-when) |
| R19-N4; R32 others | Spec only (no plan change) |

### R20

`PLAN-R20.md` (final check of draft 8, 45c3fe4) and the plan side of the UI fold check
R33 (`UI-R33-fold-check.md`: the A7 and A9 part of M2, and M4). The R32-M5 row of the
R19 table did not list erratum 7 and risk 9; the R20-M3 row adds them.

| Finding | Fold |
|---|---|
| R20-M1 unreadable address row, valid bit clear | Script: `table = (set(MASK) \| RAW) - ext` (0x05c is never in `ext`, and when walked it is in the boot-read set, so V1 to V19 and V17c are unchanged); §3b: the address row is a walked row only when the majority address-valid bit is set and the address is not 0, and otherwise a plain revision row of the table; vector V20 (V1 with 0x05c unreadable by the host: no id, condemned (iii)) in the vector block, its preamble, the script, A7's Done-when and S4's Done-when; all vectors re-verified (script run, and `sha256sum` over the plan's hex) |
| R20-M2 unscoped "revision row the precheck cannot read" | §3b, the §3a row and S4: "a revision row the precheck cannot read (other than a walked row the boot ROM never reads)" condemns, as the spec scopes it; item 5 refuses that row (V18) |
| R20-M3 erratum 7 and risk 9 | Both lists of permanent item-5 refusals now read "an uncorrectable or unreadable walked row the boot ROM never reads" (R32-M5) |
| R20-M4 the bench's two-bit-error row | H0: the BRP, one-bit-BRP and single-bit-error rows each in its own spare page, dumped with `otp dump --ecc`; then the two-bit-error row in a further page, dumped again, recording the value, the per-page error, or a failed or faulted command (reconnecting in BOOTSEL); `otp dump` reads a page at a time and rethrows any error other than `PICOBOOT_NOT_PERMITTED` (picotool 2.3.1 main.cpp L9378-9405, verified) |
| R20-N1 A7's vector count | A7 Done-when: "V1 to V20 and V17c reproduced" |
| R20-N2 script docstring | `'unreadable'`: a row of the id's row set (§3b table rows other than the boot keys and page locks, which the fixed-bit check evaluates first) that is not a walked row, or a row the boot ROM reads, cannot be read |
| R33-M2 (plan side) V18's CHIPID-only entry | A7: the form carries the sub-id for a condemned outcome; V18's refusal carries no sub-id; A7's test and A9's registry text and Done-when say so |
| R33-M4 "yet" with a permanent cause | A7 and S4: the *default* text has "yet" only for an id with no record and no §3b item 5 refusal; otherwise, also when the id has no record, the text without "yet"; A7 and S4 Done-when add a combined-cause test (an id with no record and a walked row that is not a clean ECC encoding) |
| R21-N1 V18 in the registry wording | A9 registry bullet and S4: "with the revision id noted (for V18's board, which has no id, by the CHIPID-only form)" |

### Owner read 45c3fe4

`OWNER-READ-45c3fe4.md` (owner read of plan draft 8 and UI spec draft 22 at 45c3fe4,
0C/6I/16M/5N), folded by the UI brainstorm ruling 2026-10-05 06:30Z (cited as 06:30Z): a
restructure, not a Minor fold. S4's outcome table uses the spec's §4.4 "Engraver
outcomes" row ids (P1 to P9, C1 to C11). Two changes are intended and supersede earlier
rulings: the rehearsal key on an unlisted CHIPID is sub-id (i), which decides exposure
by itself, superseding 03:25Z's "condemned with the exposure question"; and the two-unit
rule, under which a unit may be one of the two reads for its own id, supersedes 03:40Z's
"a board is never its own reference". Vectors: V1 to V13 and V18 to V20 keep their
numbers with new ids (06:30Z adds slot 0's key rows and the other pages' locks to the
row stream); V14 to V17 and V17c, which exercised only 04:55Z's split, are retired; V21
is new.

| Finding | Fold |
|---|---|
| I1 check (b) only by eye | A9: the user types the revision id the image check showed with the code; a difference from the registered id is condemned (iii) with (iii)'s exposure; "Image check: revision unknown" accepted only when the typed id equals the registered one (S4 rows C3, C4); S4's codes paragraph; A9 tests (06:30Z item 1) |
| I2 registry downgrade; precheck on a complete sequence | A9: the registry never downgrades (condemned terminal; a provisioned, Retired or seeded CHIPID never overwritten by an unprovisioned or refused record, the CHIPID-only form included; A9 rejects it and points to the image check), with tests; S4: a fully provisioned board skips the precheck (row P2); the precheck runs only on retail boards and interrupted prefixes (06:30Z item 2) |
| I3 BOOTSEL not seen on a seeded board | S4 row C11: persisting after the button-route and cable steps on a board with seeds, Retired, no seeds and no plates, with the exposure question counted from its last passing check; A9 records it and tests it; C10 and P8 unchanged otherwise (06:30Z item 3) |
| I4 honest unit condemned; retail state | §3b: fixed bits are only what provisioning writes or must find in a given state (key slots 1 to 3, `KEY_VALID`, `KEY_INVALID`, the OTP-boot flags, the page locks of pages 1 and 2; `SECURE_BOOT_ENABLE`, which it must find set, kept fixed, as the spec keeps it, pending a ruling); slot 0's key hash and the other pages' locks are revision rows (table, row stream, script, V2, V21); exact equality with H0's reads stands for the page locks; S4's claim narrowed to "an honest unit whose fixed rows match the recorded retail values"; risk 9 names slot-0 and upstream key rotation as a known limitation (06:30Z item 4) |
| I5 S4 with no recorded development-board id | S4 Depends, H0 (both gating ids, Done-when), §3b's recording exception, §7 board table, §9 item 10: the development board's id from the two-unit rule among #1 to #3, a bought sealed unit as the second read, or Brian's typed ruling naming that board's CHIPID and the id, as for #4 (06:30Z item 5) |
| I6 S4 cannot be audited | S4 rewritten: short prose (order, resume, accepted key, codes and records), then one outcome table (row, check, condition, outcome, sub-id, exposure, A7 id, Done-when test) with the spec's row ids; each rule stated once there or in §3b; erratum 7, the §3a white-label cell, §3b, A7, A9, H0, risk 9, §7 and §9 item 10 cite row ids or §3b instead of restating; S4's Done-when: every table row provoked, plus the listed gates (06:30Z item 6) |
| 06:30Z simplification: one precheck refusal | S4 row P7: every white-label anomaly (not clean, unreadable or uncorrectable walked rows, a structure or string on a fixed-bit row), an unrecorded id, or a recorded id with a differing preimage: "Refused: revision unknown"; permanent for an anomaly; CHIPID-only form when no id; §3b item 5 keeps only the walk the id needs (the boot-read set and its buffer table dropped); image-check walked-row faults stay (iii) (row C2); script and vectors simplified (preamble) |
| 06:30Z simplification: "known id, rows differ" | Folded into row P7 (a recorded id with a differing preimage is an id with no record for that preimage); one injected-record test kept; its own text, permanence rule and test dropped (§3b collision guard sentence) |
| 06:30Z simplification: one text | A7: "This SeedHammer's revision can't be checked by this Sitting release."; the guide explains that a later release may know it; the two *default* texts and the "yet" rule (R32-M4, R33-M4) dropped |
| M1 spec fold rows 2330/2353 | Spec only (no plan change) |
| M2 A7 vector count | A7's Done-when lists the current vectors (V1 to V13, V18 to V21) |
| M3 §3b `KEY_VALID` retail cell | "slot 0 set, slots 1 to 3 clear (on #1 to #3 slot 1 is set, for `846aa289…`, a prefix of provisioning)" |
| M4 rehearsal key as (i) | Intended; S4's production-profile text and row P4 state that (i) supersedes 03:25Z's exposure question by 04:15Z's sub-id rule; preamble above |
| M5, M7 rulings missing from the log | No plan edit: the rulings log is outside this plan; the 04:55Z ruling and its addenda, and the change of the silicon-revision source, are reported to the coordinator for Brian's confirmation |
| M6 own-reference rule | Intended; §3b's recording rule states that it supersedes 03:40Z; preamble above |
| M8 F9 one phase | F9 split into F9a (rehearsal release, `846aa289…`) and F9b (the release S7 pins, E4b's key); S3 depends on F9a, S7 and R2 on F9b; §1, §4, E4a, E4b, lane F note, §6 edges and long poles, risk 2, §9 item 13 |
| M9 no re-sign loop | R2: a fix needing a new fork or Sitting release goes through F9b and S7 again (a new, higher release version, signed under Brian's go-ahead), #4 re-imaged through the accepted list, the touched rows re-run; S7: R4 publishes the last S7 release R2 passed |
| M10 #4's read machine; order | H0: #4's read on the offline computer (S1's image on a target laptop, E3a's picotool); H0 depends on S1 for #4's read only (§6 row); the button route on #1 runs first |
| M11 resume semantics | S4's resume paragraph: a resumed run erases the explicit range and installs the image again before its next OTP write, whatever the prefix; the image check checks the result |
| M12 online app's `rehearsal` feature | Dropped: R2 records mimic verdicts in a separate signet profile of the online app, with no test feature; #4's entry lives in R2's own profile |
| M13, M14, M15 over-engineering | The 06:30Z simplification rows above |
| M16 picotool citations for 2.3.1 | E3a: if the pin is 2.2.0-a4, every picotool line citation is re-checked against it before H0's bench rows |
| N1 §0 baseline | The UI spec row names 04:55Z with its addenda and rulings, and the 06:30Z spec fold |
| N2 "so at least 64" | Removed throughout (§3b, erratum 7, H0, S4 and the §3a cell now cite §3b) |
| N3 why Brian's machine | H0's Done-when: the datasheet could not be fetched in the plan's reviews (PLAN-R20) |
| N4 spec fold row 2292 | Spec only (no plan change) |
| N5 re-read wording | S4 row P4: an OTP change between reads "other than this run's own writes" |
| External facts listed | No plan change: each is already marked *inferred* or pending H0 in the plan, or is a spec item; none was verified in this fold |

### R22

`PLAN-R22.md` (full review of draft 8 at 15a4b54, 0C/2I/9M/6N), the plan side of
`UI-R35-review.md`, and the UI brainstorm rulings 2026-10-05 06:45Z (with its point-3
clarification) and 06:55Z (cited as 06:45Z and 06:55Z). The owner-read table's M11 row
("erases and installs again before its next OTP write") is history, replaced by the
06:45Z item 4 row. Fold-table rows above keep "03:07Z", which is the log's 03:10 (06:45Z
item 7); the body now cites 03:10Z.

| Finding | Fold |
|---|---|
| R22-I1 / R35-I1 image-check precedence | 06:55Z item A: S4's Order paragraph states once, above the table, that the image check evaluates C10, then C1, then every row from C2 to C9 that applies, the most severe winning (condemned (i), (ii), (iii), then Retired, then C4), C7 and C9 only when no condemned row applies, the widest exposure window used and every matching sub-id recorded; P2 is "every bit of provisioning's writes set", other fixed-bit differences judged at the image check; tests: a slot-2 key with a flipped revision bit and with an unreadable revision row each (i), C6 with C8 (ii), a complete sequence with a slot-2 key (i); C3 no longer "before any other verdict"; A9's windows |
| R22-I2 / R35-M9 resume | 06:45Z item 4: S4's Resume paragraph and row P1 take the spec's rule: a resumed run repeats steps 2 and 4, each in its place (the erase before the first incomplete OTP write, the install and PD boot after slot 1's valid bit), and skips OTP writes already complete; P1 test: a prefix inside the key step |
| R22-M1 / R35-M1 `SECURE_BOOT_ENABLE` | 06:45Z item 1: named in §3b's fixed list as an OTP-boot flag provisioning must find set; table cell cites 06:45Z |
| R22-M2 pages 1 and 2 locks | 06:45Z item 2: they stay fixed; §3b's table cell and H0: if H0 finds no page-lock step, a spec change adding it is filed before S4 ships (not a reclassification); S4's Order paragraph |
| R22-M3 / R35-M2 "buffer-cap overrun" | 06:55Z item F: dropped everywhere (the plan's §3b and P7 already omit it) |
| R22-M4 / R35-M11 C10 and C11 share an id | A7 and S4: C10 "BOOTSEL not seen", offline only, nothing recorded online; C11 "BOOTSEL still not seen", naming the engraver by the CHIPID and revision id from the check sheet with their check characters; C11's Retired is final; A9 tests |
| R22-M5 A7 ids and S4's column | The column holds exact ids ("—" for no pick; "Another engraver" for C1; "Benign image" with its case for C7; "Payload still loaded" for C9); A7's list names every id in it; the between-reads case cites P4 alone |
| R22-M6 / R35-M4 CHIPID-only producers | A7's no-id list: P4 at the precheck, P6, C2, and P7 for an unreadable row; row P4: no id at the precheck, the precheck's id at a re-read; P6: "the CHIPID-only form" |
| R22-M7 / R35-N1 Order paragraph | The erase (step 2) placed before the key rows; "evaluates P4, P6 and P7 (P3 and P4 again at each re-read)"; C10 first |
| R22-M8 the real-board run's board | S4 Depends and §7: #2 if its id is recorded, otherwise #3 (then no longer the reserve), otherwise the bought sealed unit; never #1, which E3b has written |
| R22-M9 condemned is terminal | A9: any record but a further condemned outcome is rejected on a condemned CHIPID, with a test |
| R22-N1 E4b | "Only F9b, S7 and S7b wait on E4b" |
| R22-N2 §0 spec row | Names 15a4b54 for the 06:30Z spec fold |
| R22-N3 §3b row set | "A row of the id's row set (item 4)" |
| R22-N4 | Spec only (no plan change) |
| R22-N5 slot 0's valid bit | Retail-mimic preparation: slot 0's valid bit is written with the retail fixed rows, not with the revision rows |
| R22-N6 / R35-M3 C8 against C2; P9's verify | C8: "any other OTP row it cannot read (a row outside the id's row set; C2 takes the rest)"; P9: "a verify that keeps failing by a mismatch" |
| R35-I2 seeds taken before the comparison | 06:55Z item B: A9 marks the CHIPID as having taken seeds when a session's code is typed, before the C3 comparison; every exposure window starts at the last check whose code and typed id were both accepted, or at provisioning; C3's cell; A9 tests |
| R35-I3 honest unit with an unreadable row | 06:55Z item C: at the precheck, an unreadable row outside the walk is P6 (iii) under its page's retail lock and P7 refused under a lock that differs; at the image check any unreadable row is (iii); §3b, P6, P7, the script (`RETAIL_LOCK`), vector V22; S4's honest-unit claim narrowed to a unit that reads every compared row under its retail locks |
| R35-I4 BOOTSEL at a payload write | 06:55Z item D: S5 and row C11: on a seeded board, still not seen after the button route and cable steps, Retired with the exposure question; C10 also at a payload write |
| R35-I5 / R35-M8 holder and codeless checks | 06:55Z item E: the holder types the revision id beside the code; an image check with no code has its id typed alone; A9 compares both as C3 and C4 (S4's codes paragraph, A9 holder gates and tests) |
| R35-M5 image-suspect follow-up | Stated once in S4's codes paragraph for every (i) and (ii); no table row repeats it |
| R35-M6 two Retired plate rules | A9 records the cause: P9 "provisioning" (may engrave public plates) or C11 "BOOTSEL" (no seeds, no plates, final, disposed of by destroying its flash chip); S4 rows P9 and C11 |
| R35-M7 board first met complete | A9 and row P2: an image-check result for a CHIPID the registry does not hold as provisioned is refused, and the user is pointed to the guide (buy new and sealed) |
| R35-M10 P7 guide text | A7: the guide adds that if a later release still refuses the board, the user takes another SeedHammer, bought new and sealed |
| R35-N3 lock rows in P9 | P9: "a key row or a lock row that reads back wrong" |
| R35-N5 P2 wording | "Every bit of provisioning's writes is set" |
| R35-N6 known limitation | Risk 9 (plan side): a key in slot 2 or 3 is condemned as (i), row P4 (06:45Z item 5) |
| R35 others | Spec only (no plan change) |
| 06:45Z item 3 (with its clarification) | At the precheck any walked-row fault is P7 (06:30Z wins); the (iii) of item 3 covers only rows outside the walk; P6 unchanged in kind, refined by 06:55Z item C |
| 06:45Z item 5 slot 2 or 3 | Any key in slot 2 or 3 is a rogue key, (i): rows P4 and C5; risk 9 |
| 06:45Z item 6 | Replaced by 06:55Z item A (above) |
| 06:45Z item 7 rulings log, M6, M7, 03:07Z | §0 gains a row for `RULINGS-0440Z-0455Z-verbatim.md`; §3b item 2: the ROM byte 0x13 token is confirmed and supersedes 03:25Z's `picotool info -a`; §3b's recording rule: 03:55Z supersedes 03:40Z's "a board is never its own reference"; the body's 03:07Z now reads 03:10Z (the log's time) |

### R23

`PLAN-R23.md` (full review of draft 8 at 261d588, 0C/1I/8M/8N), the plan side of
`UI-R36-review.md` (I2, M4, M6, M7, N4), and the UI brainstorm rulings 2026-10-05
07:00Z, 07:10Z (with its alignment list), 07:15Z and 07:20Z (with its two
confirmations), cited as 07:00Z, 07:10Z, 07:15Z and 07:20Z. The R22 table's R35-I2 row
(seeds marked when a code is typed) and the "flash chip" of its R35-M6 row are history,
replaced below.

| Finding | Fold |
|---|---|
| R23-I1 / R36-M8 complete sequence and `KEY_INVALID` | 07:10Z item 1: S4's Order paragraph and row P2: the complete sequence is every mandatory write (slot 1's key rows and valid bit, `DISABLE_OTP_BOOT` ×3, the page locks of pages 1 and 2) with `KEY_INVALID` clear or 0xC, never a prefix (also the Resume paragraph); P2 tests a default and an Advanced board, each sent to the image check with its flash untouched; §3b's `KEY_INVALID` cell: the check sheet and the registry record which value each board got, and the image check expects it (07:15Z: C8 compares the sheet's value offline, A9 compares the typed value online, with tests) |
| R23-M1 retail lock value | 07:00Z item 1: §3b: a lock holds its retail value when it equals that row's value in some revision recorded in the running release's reference data (H0's reads under the two-unit rule; the plan's reading, the alternative "every recorded revision" named); S3 and erratum 12 list the retail lock values in the reference data; the script's `RETAIL_LOCK` is a fixture of 0s, a placeholder pending H0, which H0's values do not change |
| R23-M2 / R36-M4 unreadable fixed row | 07:10Z item 4: P6 and P7 take the spec's split for a fixed row (P6 under the retail lock, P7 under one that differs); §3b; the script checks the fixed-only rows too; V24 (refused, with V1's id) and V25 (condemned); 07:15Z then makes an unreadable lock row (iii) at the precheck whatever its page's lock (V23), so the split reaches a fixed row only on page 1 or 2 under a partly written lock (§3b) |
| R23-M3 wipe in C10 and C11 | Alignment list: "or wipe" in C10, C11, S5 and A9's C11 bullet; C11 and A9 tests at a wipe; noted in C11 as extending 06:55Z item D |
| R23-M4 / R36-M5 P7 permanence | P7's Outcome: permanent for a white-label anomaly or an unreadable row; A7: one "Refused: revision unknown" id with a cause field giving the spec's per-cause guide text (a later release may know it only for an id with no record or an unrecorded row outside §3b's set, 07:20Z); risk 9 adds V22's case and 07:20Z's lifting rule |
| R23-M5 / R36-M6 one sub-id input per row | Alignment list: S4's Order paragraph and codes paragraph (the offline row names each matching sub-id, most severe first), A7 (one input per matching row from the same menu), A9 (recorded one input each, with a test) |
| R23-M6 / R36-M7 the provisioned transition | Alignment list: A9: a CHIPID becomes provisioned when typed from a passing precheck (P1) or by a verified holder's report (held as provisioned, holder-owned); a later P5 or P9 changes it; the refusal covers a passing or C4 result for a CHIPID not held as provisioned, a CHIPID with no entry included; holders exempt; a condemned outcome for any CHIPID recorded condemned; a P9-retired CHIPID's checks recorded by the same rules; row P2; A9 tests. Superseded: provisioned only at the closing check (R24-M4, 07:40Z), and a holder's closing report checked like any closing check, no exemption (08:15Z; PLAN-R26-I2, PLAN-R26-N8) |
| R23-M7 page-lock step | Alignment list (06:45Z item 2): S4's Order paragraph, H0's Done-when and §3b's cell: the spec change chooses provisioned lock values that differ from the retail ones (the spec strikes 04:15Z's removal, spec side) |
| R23-M8 / R36-M10 the question's start | Alignment list: A9: the exposure question names the session its window starts from, by number and date, or "since provisioning, <date>"; a test with a codeless check inside the window |
| R23-N1 | §3b's vector preamble: "rows P4 and P6" |
| R23-N2 | S4's Order paragraph: "then Retired (only C11, which is decided before C2)" |
| R23-N3 | C3: "the id typed online (with a code, beside a holder's code, or alone)" |
| R23-N4 | Spec side (C7 and C9 before C4, 07:00Z item 3); the plan's Order paragraph cites 07:00Z item 3 |
| R23-N5 C11 disposal source | C11 and A9 cite 07:00Z item 4 and 07:10Z item 3 (destroy the whole control board) |
| R23-N6 | P9: "a key row, `KEY_VALID` bit or lock row that reads back wrong"; an intended flag bit missing in one copy is written again and re-read, not an outcome |
| R23-N7 | §0's spec row: 06:45Z and 06:55Z folded at 261d588, 07:00Z to 07:20Z at acfe330 |
| R23-N8 unreadable lock row | 07:15Z: §3b: a lock row the host cannot read is (iii) (P6) at the precheck whatever its page's lock, and (iii) (C8) at the image check unless a more severe row applies; the script returns `unreadable` for it (V23) instead of reading it as 0 |
| R36-I2 disposal and custody exit | 07:10Z item 3: the codes paragraph, C11 and A9: destroy the whole control board, the RP2350 and the flash chip together; the custody exit is a passing image check from a later release, not an erase. Its reason was not true at 261d588 (the image check compared only §3b's set; user pages 3 to 61 and the other rows of pages 0 and 1 were never read) and was flagged back; 07:15Z and 07:20Z made it true, and §3b now states it |
| R36-N4 | C10 and C11 "or wipe" (R23-M3); P9's `KEY_VALID` (R23-N6); C11's engraver naming was already in A7 |
| R36 others | Spec only (no plan change) |
| 07:00Z item 2 | A9: a check with no code never resets a window |
| 07:00Z item 3 | S4's Order paragraph (already there; now cited) |
| 07:00Z item 4 | C11: terminal, never engraves, its own Retired text; its "flash chip" replaced by 07:10Z item 3 |
| 07:00Z item 5 | Already folded (S4 Depends: #2, then #3, then the bought sealed unit, never #1) |
| 07:00Z item 6 | Already folded (§0's rulings-log row) |
| 07:10Z item 2 / R36-I1 seeds taken | A9: the CHIPID is marked as having taken seeds when A9 issues a session number for it (Start or Resume), replacing 06:55Z item B's trigger; C3's cell; a test of an interrupted first session followed by a condemned resume check |
| 07:10Z alignment list | C4 after C7 and C9; (i) from provisioning, the other windows from the last check with code and id accepted (A9); the question names its session; the page-lock step; one sub-id input per row; the provisioned transition; the wipe; the Nits (rows above) |
| 07:15Z full dump | §3b's new paragraph, S4's precheck and H0: both checks read every OTP row with `picotool otp dump` (2.3.1 main.cpp L1410-1439, L9331-9442; S4 never takes a row from the `--output` BIN file without the listing's marks, since that file writes a refused row as 0); H0 reads every retail unit's full dump and confirms the rows outside §3b's set are empty |
| 07:15Z precheck, row outside §3b's set | Row P7: a row outside §3b's set that is not erased and not recorded for the id; an unreadable one follows the lock split (P6 or P7), as 06:55Z item C's rule for a row the host cannot read |
| 07:15Z provisioning record and check sheet | §3b, S4's codes paragraph and A9: provisioning's full dump, taken at its closing image check, is the board's record; the check sheet carries its dump hash (A7, encoding the plan's *default*, vectors D1 to D4) and the `KEY_INVALID` value |
| 07:15Z / 07:20Z item 1 image check | Row C5: a row outside §3b's set that differs from the signed release's reference for the id, (i), exposure from provisioning (folded into C5; no new row id); S3's records carry those rows' values (two reads that differ on one refused) |
| 07:20Z item 1 where the dump lives | §3b and A9: the full dump is kept online only, in A9's registry; no offline store |
| 07:20Z item 2 and confirmation (1) P7 lifting | Row P7, §3b, A7 and risk 9: an unrecorded id, or a non-erased row outside §3b's set, lifts once a later release records that id or those exact values (two-unit rule); the white-label and unreadable-row causes stay permanent |
| 07:20Z confirmation (2) dump-hash difference | Row C3: a recomputed dump hash that differs from the check sheet's is condemned (iii), even when every row comparison passes; its text adds that the check sheet or its copy may be wrong; §3b; C3 test |
| 07:15Z unreadable lock row | R23-N8 row |
| Pending (flagged back) | Page 0's per-chip rows (`CHIPID`, `RANDID`, `ROSC_CALIB`, `LPOSC_CALIB`, `INFO_CRC`) are outside §3b's set and differ per chip, so 07:15Z's precheck rule and 07:20Z's per-id reference cannot hold them (§3b); and how the full dump reaches the online registry, since A10's result channel carries only typed codes (A9) |

### R24

`PLAN-R24.md` (full review of draft 8 at 15d51bf, 0C/1I/13M/7N), the plan mirrors of
`UI-R37-review.md` (I2, M7, and the spec's R37 fold at bad77ef: C12, the C2 and C8 split,
the four typed returns, §8 step 6's failure actions), and the UI brainstorm rulings
2026-10-05 07:25Z (items 1, 2, (a), (b) and (c)), 07:40Z (items 1 to 7) and 07:45Z
(items 1 to 4), cited as 07:25Z, 07:40Z and 07:45Z. They settle R23's two pending points
(page 0's per-chip rows; the full dump never online) and R24's three ruling items, so no
Pending row remains. The R23 table's "Pending (flagged back)" row, the 07:20Z item 1
row's "kept online only", the R23-M1 row's "some revision" reading, and the R22 table's
R35-M6 "may engrave public plates" are history, replaced below.

| Finding | Fold |
|---|---|
| R24-I1 boot-ROM rollback writes | 07:40Z item 1: F9a and F9b Done-when: the release check shows with the pinned picotool's `info` that the signed image carries no OTP rollback version and no TBYB; E4a's release procedure states the rule; S4 Done-when: the full dump byte-identical before and after step 4's PD boot, on the development board and a mimic; H0 reads 0x04e to 0x053 and `ROLLBACK_REQUIRED` on retail units; "no OTP write" reworded in S4's Order and Resume paragraphs and R2's re-sign loop (and §3b's revision-bit definition, S4's honest-unit sentence); anti-rollback on the post-v1 list beside key rotation (§1, §9 item 16); §4 row and asks list: FOLLOWUPS `mr-gui-f9-no-otp-rollback` (05cc6f4), companion mnemonic-engrave F-707 (35daadb, PR 9; Companion line here at ccdf915, R25-M9); C7: an official release is benign only while it carries neither |
| R24-M1 / R37-M6 P8 with seeds | Row P8: nothing recorded online as P8; a board that has taken seeds is reported as C11, named by the check sheet's CHIPID and revision id; A9 test |
| R24-M2 check-sheet lines | A11: per engraver, lines for the dump hash with A7's check characters and the `KEY_INVALID` value, on the check sheet and the holder's; a Done-when test |
| R24-M3 holder values | 07:40Z item 3: the holder's report adds the `KEY_INVALID` value and dump hash; A9 records and compares them; A11's holder sheet; A9 tests. 07:40Z item 2: a holder's CHIPID is marked as having taken seeds when their plan is issued; the creator answers the exposure question, told to ask the holder first |
| R24-M4 complete board without sheet values | 07:40Z items 4 and 5: A9's new state "provisioning in progress", set at P1; provisioned only when the closing check's values are typed (accepted once) or a holder's report is verified; a closing check is accepted only while in progress, otherwise C3 (iii) (C3's text points to the closing check's rules, 07:45Z item 4); row P1 (and "none of P4, P6 and P7 applies", UI R37-N2), P2, C3, S4's codes and Order paragraphs; new row C12 "Finish provisioning" (a prefix board with no sheet values: decided alone after C10 and C1, nothing condemned or recorded, back to the precheck's resume); A9 tests |
| R24-M5 V24's id | A7's no-id list: P7 for an unreadable walked row or row of the id's row set (V18, V22); an unreadable row outside the id's row set (V24) keeps its id; A7 and P7 tests name the form |
| R24-M6 / R37-M2 unreadable lock rows | As the spec places them: C2 takes every unreadable row of the id's row set, the lock rows of pages 0 and 3 to 63 included (no id, CHIPID-only form); C8 takes rows with only fixed bits (pages 1 and 2's locks among them) and rows outside §3b's set; §3b and A7 say so; C2 and C8 tests |
| R24-M7 untested rules | P6, P7 and C8 tests inject row 0x0c0 unreadable; S4 Done-when: a listing parser test with an `XXXXXXXX` page and row |
| R24-M8 `NUM_GPIOS` | Resolved by 07:25Z item 1's per-chip carve-out: §3b lists `NUM_GPIOS` (0x018) among page 0's per-chip rows; H0 records every non-empty row outside §3b's set per id and lists the exact per-chip rows from the datasheet; H0's Done-when reworded |
| R24-M9 mimic rows outside §3b's set | Retail-mimic preparation reads the full dump, refuses a board whose rows outside §3b's set (per-chip rows apart) hold a bit the id's record lacks, and writes the rest; a gate test |
| R24-M10 / 07:40Z item 6 / 07:45Z item 1 sub-id (i) | A7: (i) adds C5's row outside §3b's set; its reason reads "an added or changed boot key slot, a rehearsal key, or a written row outside §3b's set" (07:45Z's wording; no routing change) |
| R24-M11 re-read scope | S4's Order paragraph: the re-reads at steps 3 and 5 read the full dump, so any row written between reads is P4 |
| R24-M12 one `otp dump` run | §3b: S4 parses the listing of one `otp dump` run, no `--output`; the BIN form is never used; H0 likewise |
| R24-M13 C7 with C9 | S4's Order paragraph and row C9: both shown (install the pinned image, write the wipe payload, check again); a test |
| R24-N1 | §0's spec row names 15d51bf, and the spec's R37 fold |
| R24-N2 | D5 listed: no dump hash when a row cannot be read; the script's label says so |
| R24-N3 / 07:45Z item 3 | The collision guard is a permanent P7 cause, beside the white-label and unreadable-row causes (§3b, P7, A7) |
| R24-N4 | §3b: an unreadable walked lock row is P6, evaluated first; new vector V26 (V5 with 0xffb unreadable: no id, condemned); script, A7 |
| R24-N5 | Erratum 12 and S3: the retail lock values are the lock rows of each id's record, derived, never a separate field |
| R24-N6 / 07:40Z item 7 | A9's "P9-retired CHIPID's custody checks" clause dropped; P9 Retired does nothing in Refugium (no seeds, no plates), row P9 and A9 |
| R24-N7 | Spec side (folded in the spec's R37 round at bad77ef) |
| R37-I2 exposure question | A9: the question names "the offline Sitting computer" (for example this online computer, or any other computer), never "this computer"; a test |
| R37-M7 trigger p2 | Rows P4 and C5: the rehearsal key hash in any key slot, slot 0 included, of an unlisted CHIPID (both already carried p2; now worded alike) |
| R37 spec asks (C3, typed returns, step 6) | C3: an id, `KEY_INVALID` value or dump hash typed online that differs from the registry is (iii) (the online `KEY_INVALID` difference moves from C8 to C3); S4's codes paragraph; A10: four typed returns not recomputed, the fourth the `KEY_INVALID` value and dump hash (about 65 bits); S5: §8 step 6's failure actions (disconnect, jam or power loss; a verify mismatch, *default*) |
| 07:25Z item 1 per-chip rows | §3b: page 0's per-chip rows (per `otp_data.h`; H0 lists the exact rows from the datasheet; `CRIT0` is not one) leave P7's and C5's comparison and S3's two-read check, and stay in the dump hash and the CHIPID; guard: page 0's write lock a fixed bit found set (§3b's opening, table row, item 4's mask once H0 names the bits); `INFO_CRC`'s "0x00 to 0x6b" are byte addresses, rows 0x000 to 0x035 (*inferred*; datasheet UNVERIFIED); P7, C5, S3, H0 |
| 07:25Z item 1 fallback / 07:45Z item 2 | Page 0 not write-locked at retail is *likely* (0x040404 inferred, pending H0); if H0 confirms it, a spec change before S4: a per-chip-rows hash on the check sheet, a mismatch (i), and the page-0 write-lock bits become revision bits; §3b and H0's Done-when |
| 07:25Z item 2 the dump never online | §3b, A9 and A10: the registry keeps the typed dump hash, never the dump; only typed codes cross (corrects 07:20Z item 1) |
| 07:25Z item (a) retail lock value | §3b: the value recorded for the board's own revision id; the script's `RETAIL_LOCK` is now one id's lock rows (all 0; no vector changes). For a board with no id, see "Flagged back", settled by UI brainstorm ruling 2026-10-05 07:50Z (§10 R25) |
| 07:25Z items (b) and (c) | §3b: the dump hash's encoding confirmed (4096 rows, 64 pages of 64 rows, 24 raw bits; H0 checks against the datasheet); an unreadable lock row is P6 whatever its page's lock (already folded; now cited) |
| Flagged back (settled by 07:50Z, §10 R25) | 07:25Z item (a) defines a lock's retail value by the board's own revision id, but a board with an unreadable row of the id's row set (V19, V20, V22) has no id; read literally ("if the id is unknown, the board is already refused") those become P7 refusals rather than P6 condemnations. §3b compared such a board's locks with any recorded revision (draft 8's reading) until UI brainstorm ruling 2026-10-05 07:50Z ruled exactly that reading, for the no-id case only (§10 R25, R25-M1); no vector changes |

### R25

`PLAN-R25.md` (full review of draft 8 at db4a686, 0C/2I/10M/9N), the plan side of
`UI-R38-review.md` (R38-I1, I2, I3, M2, M7, M8 and M9), and the UI brainstorm rulings
2026-10-05 07:50Z (the no-id retail-lock reading) and 08:05Z (items 1 to 5, adopting the
five recommendations), cited as 07:50Z and 08:05Z. Those two rulings settle every item
R25 and R38 flagged for the owner, so no Pending row remains. R25-N8 is spec-side and
is not folded here.

| Finding | Fold |
|---|---|
| R25-I1 / R38-I3 seed session while provisioning is in progress | 08:05Z item 3 (align the plan to the spec): A9 may issue a session number for a CHIPID in progress (spec step 6's one-button flow), marking it as having taken seeds at issue (07:10Z item 2); that session's code is accepted only with the closing values, the closing code carrying the session; step 4 opens only then; a failed closing check condemns as usual, exposure counted from issue. A9's "opens no seed session" removed; A7's closing code; A9 tests. Superseded in part by 08:30Z item 1: the closing code carries no session, and the session's ordinary code is shown beside it (PLAN-R26-I3; PLAN-R27-N2) |
| R25-I2 `ROLLBACK_REQUIRED` at retail | 08:05Z item 1: §3b makes `BOOT_FLAGS0` bit 11 a fixed bit that must be found clear (table row, fixed-bit list); found set in any copy at the precheck it is a permanent P7 cause, before any write, text "this SeedHammer has run firmware with a rollback version" (P6 excludes it; P7, A7's cause field, Risk 9, §9 item 16); H0's Done-when gates on every retail unit read having it clear, else 07:40Z item 1 is reconsidered before S4 and F9a ship; the `BOOT_FLAGS0` mask becomes 0xff97ff (script updated; no vector's id changes; new V27 with V1's id); S4 tests; S4's honest-unit sentence. Checked: pico-bootrom-rp2350 `varm_launch_image.c` L416-423 (master and `A4`, identical) and `otp_data.h` bit 11 |
| R25-M1 / R38-I1 (plan part) 07:50Z | §3b cites 07:50Z (no-id case only; V19 and V20 stay P6) in place of "until the owner rules"; the R24 "Flagged back" and "07:25Z item (a)" rows closed; the script's `RETAIL_LOCK` comment and docstring cite 07:50Z |
| R25-M2 unrecorded id with an unreadable row | §3b and S4's Order paragraph, P6 and P7 cells, as the spec's R38-M3 reading: an unreadable row under a per-revision lock is judged after the id is looked up; on an unrecorded id it is not judged, and the board is P7 with the unknown-id (liftable) cause; an unreadable fixed row under pages 1 and 2's fixed locks, key faults and readable fixed-bit values still go first (P6); P6 and P7 tests |
| R25-M3 / R38-M2 no-downgrade list; the P7 resume loop | A9: "provisioning in progress" joins the no-downgrade list (the spec's list); a P7 typed for a CHIPID in progress is recorded beside it by cause: in progress kept for a cause that may lift (resume with the run's release or a later one), Retired, cause "provisioning", no exposure, for a permanent one; P7's exposure cell; A9 tests. The Retired branch is flagged to the owner (see the cover report). Superseded by 08:10Z item 7 and 08:30Z items 3 to 5: Retired, cause "P7", terminal, with the exposure question when a session number was issued (PLAN-R26-M4, PLAN-R26-N8) |
| R25-M4 closing-check acceptance wording | A9 and P2 use the spec's "neither as provisioned nor, for the closing check alone, as in progress"; only a passing closing check makes the CHIPID provisioned; a C4 closing check records nothing, the entry stays in progress, the number unconsumed; A9 test |
| R25-M5 PD-boot dump test on a mimic | S4 Done-when: the dump before and after step 4's PD boot on the development board, and before and after a secure boot of the rehearsal-signed image on a mimic (no PD) |
| R25-M6 / R38-M8 erased outside row with a recorded value | 08:05Z item 4: P7 refuses any row outside §3b's set whose value differs from the record for the id, a row the record does not list counting as erased; the precheck and C5 make the same comparison (§3b, P7, A7's cause text, Risk 9); P7 test |
| R25-M7 offline side of the closing check | S4's Order paragraph; P1 and P2 Done-when: the closing check shows the dump hash and `KEY_INVALID` value it read, compares neither, raises no C3 or C8 from sheet values; with sheet values present, both compared |
| R25-M8 / R38-M7 values typed online | A9 and S4's Codes paragraph: after an ordinary image check, the `KEY_INVALID` value and dump hash the check took from the check sheet; at the closing check, the values it showed (the spec's wording) |
| R25-M9 FOLLOWUPS companion commit | §4 row: F-707 at bg002h/mnemonic-engrave commit 35daadb, PR 9; ccdf915 is this repo's commit that added the Companion line; a separate fork-tracker entry is left to the UI brainstorm thread |
| R25-M10 C10 not a pick | A7: "BOOTSEL not seen" is an offline text, not a menu id; row C10's A7 cell "—"; A9 test "no C10 pick exists" |
| R25-N1 | Header and §0 cite 07:45Z, 07:50Z, 08:05Z and R25; §0's spec row no longer says 07:25Z and 07:40Z are being folded |
| R25-N2 | D5: "P6, P7, C2 or C8" |
| R25-N3 | Risk 9: the collision guard is never lifted (07:45Z item 3) |
| R25-N4 | E4a: a rollback version listing OTP rows makes the boot ROM write OTP at boot, or at the buy when TBYB is set (`varm_launch_image.c` L434-445, L111-145); S4's Resume cites F9a and F9b |
| R25-N5 | F9a Depends and §6: E3a (the picotool pin its release check runs) |
| R25-N6 | §3b: "is accepted online as the closing check only while ...; the offline check makes no registry lookup" |
| R25-N7 | F9a Done-when: `picotool info -a` (every block), no "rollback version", "rollback rows" or "tbyb" line in any block (main.cpp L3721-3723, L3789-3797, L4072-4097; `seal --rollback` always lists rows, L6148-6152), and no `--rollback` in the build's `seal` call |
| R25-N8 | Spec side; not folded here |
| R25-N9 | C12 and S4's Order paragraph: the empty prefix included, a board never provisioned among them, with the text "Provision this SeedHammer" (the spec's R38 fold) |
| R38-I2 precheck entry before the closing check | 08:05Z item 2: the online precheck entry is required before provisioning writes anything; A9 returns a provisioning number (shown again for a CHIPID in progress), typed into the Sitting at step 1 and folded into A7's closing code (over the number and the CHIPID, and the session when one is open, as the spec's step 6); closing values accepted only with the matching number; for provisioning only typed codes cross, in both directions (A10: never on the plan stick); "guards against mistakes, not against a user who lies" (A9); S4 Order, Codes, P1, P2 and Done-when; A7, A9 and A10 tests. A11 is unchanged: the spec puts no number on the check sheet. Superseded in part: the session is not in the closing code (08:30Z item 1), and a holder's number is printed on their own check sheet (08:35Z holder-flow item 1) (PLAN-R27-N2) |
| R38-M9 sub-id (i)'s reason | 08:05Z item 5: A7's reason adds "or an OTP change between the provisioning reads"; no routing changes; A7 test |
| 07:50Z | §3b, the script, the R24 rows above |
| 08:05Z items 1 to 5 | Rows R25-I2, R38-I2, R25-I1 / R38-I3, R25-M6 / R38-M8 and R38-M9 above |
| Spec R38 fold, cross-file asks (60e250a) | Mirrored: A9's provisioning number (issued on the P1 entry, shown again on resume, folded into the closing code; a mismatched code refused and typed again, not C3), the session's code only with the closing values, seeds from issue; "in progress" in the no-downgrade list; an in-progress P7 recorded by cause, a permanent one Retired by P7; a board Retired by P9 or P7 with seeds given the condemned custody and whole-board disposal (R38-M12); typed values from the check sheet (R25-M8); a holder's exposure window from "<holder>'s plan, issued <date>", and "their own offline Sitting computer" (R38-M5, R38-N7); the holder's provisioning number *pending* an owner ruling (A9 builds no path for it yet); A10's typed-returns wording (the closing code is recomputed online, so it adds no return) (the holder's number *pending* is superseded by 08:10Z item 1, 08:15Z item 1 and 08:35Z holder-flow item 1; PLAN-R27-N2). §3b: `ROLLBACK_REQUIRED` (fixed, clear, any copy set refuses, permanent P7, P6 excepts it, H0 gate, V27); page 0's guard is `LOCK_S` at read-only or stricter, `LOCK_BL` not counting ("No hardware effect", `otp_data.h`, checked) (R38-M1); outside rows against the record, erased meaning no record; 07:50Z. S4: the P6 cell and Order paragraph follow the spec's unknown-id reading (an unreadable row under a per-revision lock is not judged on an unknown id, the board refused with the unknown-id cause; pages 1 and 2's fixed locks can still give P6 first); C12's empty prefix ("Provision this SeedHammer"; entry unchanged); step 4 a normal power-on, never a flash-update boot (picotool 2.3.1 main.cpp L5378-5389 and `varm_flash_boot.c` L236-327 at tag `A4`, checked), the before-and-after test widened to the flash outside the image and payload region; F9a and F9b find no partition table (UNVERIFIED whether the fork image has one); no C10 menu id. A7: sub-id (i)'s reason clause |
| 08:10Z item 1 holder's provisioning number | A9 holder gates: the creator's online app, holding the holder's precheck entry, issues the number, which goes to the holder with the holder's plan; the *pending* mark and "no holder path until ruled" are dropped; A9 test. Superseded by 08:15Z item 1: the number goes with the guide or kit, before the holder's provisioning writes, and the plan follows the closing report (PLAN-R26-I1) |
| 08:10Z items 2, 3, 5 and 6 (already folded) | Citations only: A9's in-progress P7 by cause and S4 row P7; §3b's `ROLLBACK_REQUIRED` (now saying C8 (iii) at an image check) and S4 rows P7 and C8; A9's "refused and typed again, never C3"; A9's seeded Retired disposal |
| 08:10Z item 4 power-on boot, no partition table | F9a's partition-table point stays UNVERIFIED, H0 or F9 confirms; §4 row and S4 Order cite 08:10Z item 4, FOLLOWUPS `mr-gui-f9-no-otp-rollback` (updated at 1ed0eae) and mnemonic-engrave F-707 (being extended by the fork thread). Since updated by the fork thread's 08:19Z report (PLAN-R26 table, last row) |
| 08:10Z item 7 permanent P7 on a board in progress | A9 and S4 row P7: Retired with no exposure only when no session number was issued; otherwise the 07:10Z marking stands, the exposure question is asked from the session's issue, with the condemned custody and disposal; A9 test |
| 08:10Z item 8 re-typed precheck entry | A9: the same number on a re-typed entry; a re-typed revision id that differs is C3 (iii); A9 test |

### PLAN-R26

`PLAN-R26.md` (full review of draft 8 at 50d2acc, 0C/3I/10M/9N; its ids are cited
PLAN-R26-* here, since R26-* already names the UI fold check R26 above, PLAN-R26-N9), the
plan side of `UI-R39-review.md` (R39-I1, I2, I3, M7, N4, N6 and N9), the UI brainstorm
rulings 2026-10-05 08:15Z (items 1 to 3) and 08:30Z (items 1 to 6), cited as 08:15Z, 08:30Z and 08:35Z, and the fork thread's report of 08:19Z (relayed data, not a ruling). R26-I3,
R26-M3, R26-M5 and R26-M10, and the holder's closing code (spec R39-I2), awaited an owner
ruling when this round began; 08:30Z decided all of them, so no Pending row remains.

| Finding | Fold |
|---|---|
| PLAN-R26-I1 / R39-I1 holder number delivery and order | 08:15Z item 1, replacing 08:10Z item 1's "with the holder's plan": A9's holder gates restated in order (precheck CHIPID and id reported, typed by the creator, the number returned; the number with the guide or kit, printed on the holder's check sheet, before the holder's provisioning writes; the closing values and closing code reported and checked; the plan issued only then, seeds-taken marked at plan issue, 07:40Z item 2 kept); A10 (a holder's number printed, typed, never on the plan stick); A11 (the holder's check sheet a page of its own, sent with the guide or kit, carrying the number and the closing-value lines, never on the plan page; test); A9 test "delivered before the holder's provisioning writes, before the plan exists"; header; the 08:10Z item 1 row marked superseded |
| PLAN-R26-I2 / R39-I2 holder closing code; holder states | 08:15Z item 2 and 08:30Z item 2: a holder's CHIPID in progress, holder-owned, from the creator's typing of the precheck entry; the closing report accepted once, only in progress, only with a code carrying the number, a mismatch refused and typed again, never C3; the "holder's report is exempt" sentence replaced; A7: the holder's closing code is the closing code over the number and the CHIPID, no holder id or seat number, with vectors (equal to a creator's for the same inputs); A9 tests |
| PLAN-R26-I3 / R39-I3 one-button code the fork cannot check | 08:30Z item 1 (option (b)), narrowing 08:05Z item 2: the closing check that opens a one-button session shows two codes, the closing code (carrying the number, typed online) and the session's ordinary code, unchanged, checked by the fork; the number never folded into a session code; A9 accepts the session code only with the matching closing code. A7 definition and vectors, A9 bullet and test, S4 Order, Codes paragraph and P1 Done-when, A10; F2 states it takes no number (no F2 change, no new plan field) |
| PLAN-R26-M1 | F9a Depends and §6: H0 (its `ROLLBACK_REQUIRED` reading only). §6 re-checked: no cycle (H0's upstream is M-1, A3a, E3a, S1 and §9 item 5, none downstream of F9a) |
| PLAN-R26-M2 | 08:15Z item 3: A9's exposure bullet, for a CHIPID with no passing check not yet provisioned, starts every window, (i)'s included, at its first session number's issue; C11's cell and A9's C11 clause likewise; 08:15Z cited for the P7 case; A9 test (C11 and C3 at a one-button closing check) |
| PLAN-R26-M3 | 08:30Z item 3: P9 after a session number's issue asks the exposure question from the issue, with the condemned custody and disposal (A9's seeded-Retired bullet, S4 row P9's exposure cell; A9 and P9 tests) |
| PLAN-R26-M4 | A9's state list gains Retired cause "P7" (a permanent P7 cause on a CHIPID in progress, P7's text plus P9's sentence); the R25-M3 fold row marked superseded |
| PLAN-R26-M5 | 08:30Z item 5: the permanent cause wins (Retired on a CHIPID in progress) and every cause found is shown, the permanent first: A7's cause field, A9's in-progress P7 bullet, S4 row P7; A7, A9 and P7 tests |
| PLAN-R26-M6 / R39-N9 C3 | S4 row C3: the re-typed precheck entry with a differing id (08:10Z item 8) and "a mismatched closing code is not C3", holders included; Check column "or the online precheck entry" (spec R39-N3's wording); Done-when entries citing A9's tests |
| PLAN-R26-M7 | S4 row C8 Done-when: `ROLLBACK_REQUIRED` set in one copy and in all three on a provisioned mimic, C8 (iii) |
| PLAN-R26-M8 | V27's note (§3b) and P7's Done-when: the refusal is P7 on an otherwise retail board (page 0's write lock set); V27 as printed is P6 first. No vector changes |
| PLAN-R26-M9 / R39-N4 lost sheet, test order | A9 tests the state first: a closing-check result for a CHIPID not in progress is C3 whatever its code; the number is checked only in progress. S4: a P2 board's closing check runs with no number when the online app shows none, its code marked "no number" (Order paragraph, P2 cell and Done-when); A9 tests |
| PLAN-R26-M10 | 08:30Z item 4: Retired is terminal for every cause (P9 by the ruling; P7 by its permanent cause; C11 already final); a P1 entry for a Retired CHIPID refused with "This SeedHammer was retired", no number (A9 state list and no-downgrade bullet, S4 row P9; A9 test) |
| PLAN-R26-N1 | §0's spec row: 07:50Z and 08:05Z at 60e250a, 08:10Z at 50d2acc, 08:15Z and 08:30Z with R39 in the spec's own round |
| PLAN-R26-N2 | Risk 9: "non-erased" dropped (08:05Z item 4) |
| PLAN-R26-N3 | §9 item 16: the rule change also touches P7's and C8's `ROLLBACK_REQUIRED` causes |
| PLAN-R26-N4 / R39-N9 | S4 row C7: "and C8 through `ROLLBACK_REQUIRED`" |
| PLAN-R26-N5 | A9: "Create step 4 (mint)" in the provisioning bullet and its test |
| PLAN-R26-N6 | A9: a holder's CHIPID's states restated, "a P5 or P9 during provisioning changes the in-progress state"; the CHIPID-only P7 record carries the in-progress exception |
| PLAN-R26-N7 | A9's in-progress P7 bullet cites 08:15Z item 3 for the window |
| PLAN-R26-N8 | Fold rows R23-M6 / R36-M7 and R25-M3 / R38-M2 marked superseded |
| PLAN-R26-N9 | This table's ids |
| 08:30Z item 6 (spec R39-M5) | The `ROLLBACK_REQUIRED` cause text is "This SeedHammer's OTP carries a rollback flag; it can't be used with Refugium", under P7's usual headline (A7, S4 row P7); routing unchanged |
| R39-M7 wrong number held in the Sitting | A9 made explicit: refused again, the online app shows this CHIPID's number and says to run the closing check again with it typed in; A9 test |
| R39-N6 | §3b (lock-row text and table): the copies are combined by 3-way majority vote (`otp_data.h`, every lock row: "Locks are stored with 3-way majority vote encoding, so that bits can be set independently", checked at raw.githubusercontent.com, pico-sdk master `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h`); H0 confirms against the datasheet |
| R39-N9 other plan-side points | §3b's table: retail page 1 and 2 locks *likely*, pending H0; A10: the typed values "entered at provisioning's closing check or in a holder's closing report, and afterwards only compared" |
| Fork report 08:19Z, partition table | F9a and the §4 row: no partition table in the unsealed default and `-tags refugium` images at fork main c0f9379 (TinyGo 0.41.1, one picobin block at 0x100000f8, `IMAGE_DEF` and `LAST` only), per the fork thread; checked here: TinyGo v0.41.1 `targets/rp2350_embedded_block.s` holds one `IMAGE_TYPE` item (0x42) and `LAST`, no `PARTITION_TABLE` item (0x0a, pico-sdk `picobin.h`); the fork build and commit c0f9379 were not readable from this session. The sealed image stays UNVERIFIED and F9a's and F9b's release check proves it. F-707 extended at mnemonic-engrave commit 3098076, PR 10 (as the fork thread reports; not readable here) |

**Addendum, UI brainstorm ruling 2026-10-05 08:35Z.** Both readings confirmed as rules,
the custody exit checked for consistency, and the two holder-flow choices ruled. The
spec folds the same points in its §15 R39 addendum.

| Point | Fold |
|---|---|
| 08:35Z items 1 and 2 | Rules, not defaults: the lost-sheet "no number" closing check records C3 (iii) (A9 bullet and test; S4's Order paragraph and row P2 cite it); every Retired cause, P7, P9 and C11, is terminal (A9 state list, no-downgrade bullet and test; S4 rows P9 and C11); A7's "a later release may know the revision" is never shown when a permanent cause also applies or the CHIPID is Retired |
| 08:35Z consistency check, custody exit: states reached | A board under the custody rule has taken seeds, so A9 holds it provisioned, in progress (a session number issued before the closing check; a P7 cause that may lift, or a closing check ending in C4, keeps it there), Retired (P7 or P9 after a session number's issue, or C11) or condemned. A provisioned board stays provisioned through C1, C4 (state unchanged), C7, C9 and C10. Unprovisioned, or no entry, never takes seeds |
| 08:35Z consistency check, custody exit: ruling | §3b and A9 name the exit's one state: provisioned with seeds (creator- or holder-owned). Condemned and Retired (every cause) are terminal and never offered it (S4 row P9 says so); in progress with seeds reaches it only through a passing closing check, which makes it provisioned, then a later passing check. The exit still applies to something, so it is kept, not deleted; A9 test |
| 08:35Z holder-flow items 1 and 2 | Rules, not defaults: the holder's number is printed on the holder's own check sheet, sent with the guide or kit (the delivery's timing since aligned to the spec's R40-M1: the sheet sent once the precheck entry is typed, the guide earlier; PLAN-R28 table) (A9 holder gate (2), the codes paragraph, A10, A11); the Sitting asks for the number after the read-only precheck and before the first provisioning write, for holders and creators alike (A9 holder gate (2), the codes paragraph). The spec's holder bullet, registry and provisioning step 1 now say the same |

### PLAN-R27

`PLAN-R27.md` (full review of draft 8 at 6ea90f0, 0C/0I/10M/7N; its ids are cited
PLAN-R27-* here, since R27-* already names the UI fold check R27 above), with the UI
brainstorm ruling 2026-10-05 08:55Z (items 1 to 4), cited as 08:55Z, which confirms the
two points first folded as *defaults* (M5; the window from the first session number
issued) and settles M4 and M10's wording, so no *default* mark and no Pending row
remain. N6 and N7 are spec-side and were folded by the spec's own round (3ccc584, its
R40-N1 and R40-M3). The spec's round also asked this plan for mirrors (its "Plan-side
differences" row), folded in the last rows.

| Finding | Fold |
|---|---|
| PLAN-R27-M1 closing code only on a pass | A7: the closing code, the dump hash and the `KEY_INVALID` value are shown only when the closing check passes, in place of the ordinary code; a closing check ending in any C row shows that row and its pick and none of them. S4's Order paragraph ("a closing check that passes shows") and Codes paragraph ("when it passes"); row P1's Done-when: a closing check provoked into C5, and one into C4, shows no closing code, dump hash or `KEY_INVALID` value. The spec's step 6 says the same (3ccc584) |
| PLAN-R27-M2 the "no number" closing code | A7: the mark is its own input to the closing code, the number field encoded as a presence byte (0x01 and the number, or 0x00 alone), never a number such as zero, so a no-number input never equals a numbered one; the Sitting shows the mark beside the code and it is typed online with it, so A9 tells the form by its mark, not by the code's value; A7 vectors (encoded inputs distinct, number zero included; codes distinct for the vector set; mark shown); A9 test that it recognises the mark; S4 Order paragraph and row P2 name the form. Flagged to the spec: "can never equal the code of any issued number" holds for the code's inputs; two short codes of different inputs may still coincide, which is why A9 reads the mark |
| PLAN-R27-M3 unreadable row not judged | The spec's parenthesis (an unreadable row not judged, under the unknown-id cause, on an id with no record is not a permanent cause; R38-M3, R39-M3) copied into A7's cause field, A9's in-progress P7 bullet and row P7's Outcome; tests: A7 (the liftable cause), A9 and row P7 (row 0x0c0 unreadable under a page-3 lock that differs, on an unrecorded id, on a CHIPID in progress: kept in progress, unknown-id cause shown, not Retired) |
| PLAN-R27-M4 holder's check sheet | 08:55Z item 4, the review's option (a), the spec's wording: A11 prints the provisioning number with its check characters (08:35Z holder-flow item 1) and blank lines on which the holder writes the CHIPID and revision id, with their check characters, from their own precheck screen, and the dump hash and `KEY_INVALID` value at the closing check; neither the CHIPID nor the id is printed; A11's test; S4's Codes paragraph (a holder writes them on the blank lines once the sheet arrives, from the precheck run again) |
| PLAN-R27-M5 condemning result on a Retired CHIPID | 08:55Z item 1: "terminal" means no exit, not no escalation: a condemned outcome on a Retired CHIPID, of any cause, records it condemned, never back to Retired (A9's state list and no-downgrade bullet; row C3's Outcome and Done-when); its exposure by sub-id follows the window rules, the question asked at retirement standing; condemned custody and disposal; A9 test (Retired by P7, P9 and C11) |
| PLAN-R27-M6 session number for a condemned or Retired CHIPID | A9: a session number is issued only for a CHIPID in progress or provisioned; Start or Resume with an engraver condemned, Retired, unprovisioned or with no entry is refused, pointing to "ms1 plates wait for a newly provisioned SeedHammer"; A9 test. Spec §8.1 step 3's gate not yet folded spec-side (flagged back); since folded by the spec at 132005f (PLAN-R28-M2) |
| PLAN-R27-M7 how the custody exit is offered | §3b and A9: the exit is custody text, not an online action, since nothing typed online names the release that ran a check; A9 shows it in the kit notes and the engraver's registry view only for a CHIPID provisioned with seeds, never in the Condemned or Retired texts; the A9 test rewritten to what A9 can observe. The review's optional user tick is not added |
| PLAN-R27-M8 provisioning as a window's start | A9's exposure bullet: provisioning, as a window's start, is the CHIPID's P1 entry, so every session number issued for it, the one-button session's included, falls inside (i)'s window, and the fill-in "provisioning, <date>" names the entry's date; A9 test (a one-button-provisioned CHIPID later condemned (i) exposes that session's seeds) |
| PLAN-R27-M9 where "a later release may know the revision" is suppressed | A7: never shown when a permanent cause also applies (offline and online); A9: left out online when the registry holds the CHIPID Retired, the offline Sitting making no registry lookup; tests in A7 and A9 |
| PLAN-R27-M10 lost sheet on a provisioned board | 08:55Z item 3 (a wording fix only, routing unchanged): A9's provisioning bullet, S4's Order paragraph and row P2 widen "a CHIPID with no entry" to a CHIPID not in progress (provisioned, Retired, condemned or with no entry), the provisioned board the usual case; row C3's Outcome notes it; A9 test with a provisioned CHIPID and C3's lost-sheet text |
| PLAN-R27-N1 | §0's spec row: 08:15Z and 08:30Z, with R39, at e282f10; 08:35Z at 6ea90f0; 08:55Z, R40, PLAN-R27's spec side and the addendum's spec side at 3ccc584 |
| PLAN-R27-N2 | Fold rows R25-I1 / R38-I3 and R38-I2, and the "Spec R38 fold" row's holder number *pending*, marked superseded (08:30Z item 1; 08:35Z holder-flow item 1) |
| PLAN-R27-N3 | Row P1's Outcome: a precheck entry for a Retired CHIPID refused with "This SeedHammer was retired" and no number; the holder variant (the holder reports, the creator types, the number goes back on the holder's check sheet) |
| PLAN-R27-N4 | Row C3's Outcome: for a re-typed precheck entry, "the revision id now differs from the one this board's provisioning started with" (spec R39-N3); A9's test of the re-typed entry checks the text |
| PLAN-R27-N5 | §4 row: this repo's Companion line updated with 3098076 at da2be7e. The FOLLOWUPS entry's body still says the fork image's partition table is UNVERIFIED without 08:19Z's unsealed-image result; FOLLOWUPS is outside this fold (flagged back); since updated: `mr-gui-f9-no-otp-rollback` carries the unsealed-image result, added at d2a5def, which §4 now cites (PLAN-R28-N1) |
| PLAN-R27-N6, N7 | Spec-side; folded by the spec at 3ccc584 (R40-N1, R40-M3 with 08:55Z item 2) |
| 08:55Z item 2 window from the first number | Every window counted "from a session number's issue" counts from the first session number issued for the CHIPID: A9's in-progress P7 bullet, seeded-Retired bullet (P9), one-button closing-check bullet and tests; row P9's Exposure cell; C11 already said so; a Resume's later number never moves it (A9 test) |
| Spec cross-file asks (3ccc584, "Plan-side differences") | A9 holder gate (2): "after the read-only precheck and before the first provisioning write", replacing the quotation of "before provisioning step 1" (spec R40-M1); A11's holder sheet (R40-M2, row PLAN-R27-M4); the fill-in "provisioning, <date>", and "session N, issued <date>" for the first session number with no passing check (R36-M10, R40-M3); a P1 entry refused for a CHIPID held as provisioned or condemned and recorded in progress for one unprovisioned or with no entry, *default* as in the spec (R40-M4), with A9 tests; the no-downgrade pointer showing the Retired text for a Retired CHIPID (R40-M5), with a test; the lost-code path at a one-button closing check, the closing check run again while the entry is in progress, with the spec's mint-reason text (R40-M6), with a test |

### Slint addendum

The framework addendum `design/SPEC_framework_slint.md` (draft 22; refugium-wallet PR 3,
head commit 12d81b1c183006a83c19c19f074600f7adfe088f, merged at a8dd5f2), its §10
proposals P-1 to P-22, by the UI brainstorm ruling 2026-10-05 06:36Z (the UI brainstorm
thread's rulings on the addendum, relayed). Proposals that target the UI spec are the
spec's (folded at 3ccc584); the rows below say what this plan mirrors. The addendum's
open items O-1, O-2, O-5 to O-8, O-10 and O-12 stay open in §9 item 1, cited to the
addendum; none is answered here. External facts added in this round were checked at the
source named in each phase (slint v1.18.1 `Cargo.toml`; Rust's RELEASES.md for 1.92.0;
Bitcoin Core v28.0 release notes and `chaintype.cpp`; cargo-deny's docs, 0.18.2 and main
sources and CHANGELOG; rust-clippy master).

| Proposal | Fold |
|---|---|
| P-1, P-2 (UI spec §4.5, §14 item 1) | Spec-side; nothing here beyond gate G (P-3) |
| P-3 gate G | Gate G: Slint recorded (Brian, 2026-10-05 03:41 UTC); Linux and Windows pass; O-1, O-2 and O-5 decided (Brian, 11:00Z; table below); G now waits only on G-14. A0's toolchain no longer waits on G |
| P-4 §9 item 1 | Settled: Slint; O-1, O-2, O-5 and O-6 decided (Brian, 11:00Z and 11:07Z; tables below); still open beneath it: O-7, O-8, O-10, O-12 |
| P-5 §0 baselines | Row "Framework addendum", citing PR 3's head commit 12d81b1c183006a83c19c19f074600f7adfe088f and the merge a8dd5f2 |
| P-6 A0 | Adopted with its interim: Rust 1.92.0 (G-10), "Depends: none"; two builders (G-13a) on Linux and Windows; the macOS leg after O-1's licence half; G-13 alongside, never replacing, the two-builder check; until Brian names the second builder (O-10), A0 passes on G-13 alone; the interim extended to S1's pre-release builds, and O-10 named in S7's and R1's Depends (UI brainstorm ruling 2026-10-05 09:20Z, item 1; PLAN-R28-I1), and by 09:30Z item 3 to F9a's unsigned image, F9b's release-signed one needing O-10 (RC28-M8, RC2-N4) |
| P-7 R1 | Done-when appended: G-13a builders, G-17's real-window tests, a from-source toolchain rebuild before v1.0.1 (O-4), the .deb's udev rules matching no `2e8a` id (G-16). Its Jade clause ("no release invocation enables Jade until §9 item 3 is decided") is not folded: §9 item 3 is decided and Jade is simply absent from v1 (P-13a's row) |
| P-8 R4 | R4 publishes G-10a's offline source archive with each release, every builder mirroring it; its public timing stays O-12 (§9 item 1). Narrowed by the UI brainstorm ruling 2026-10-05 09:20Z, item 2: "mirrored by every builder; published with the first public release (O-12)" (PLAN-R28-I2) |
| P-9 A0, A0d | A0: cargo-deny with advisories and `[bans]`, the advisory database pinned (`db-path`, fetching disabled, `maximum-db-staleness`), outside the hermetic build; the addendum's `--disable-fetch` was removed in 0.20.0 (PR #881), and the root `--offline` already disabled fetching from 0.18.2, so A0 uses `--offline` on every version (checked; PLAN-R28-N2; flagged to the framework thread). A0d: no payload-writing code in the online graph (S5's writer, S4's picotool wrappers behind `sitting`), with a planted-failure test |
| P-10 S1 | S1: the Nix-native `mr-gui` (`sitting`) wrapped with its runtime library path in the image closure once U4 delivers it (no S1 → U4 edge: it lands in S7's image), the AT-SPI bus with toolkit accessibility on, prebuilt fontconfig caches and `XDG_CACHE_HOME` on tmpfs, picotool's udev rule only in this image |
| P-11 U1 | U1 Done-when: a side-by-side comparison with the approved mockup, signed off by Brian |
| P-12 secret widget scope | U1: the profile passphrase and the RPC password use the secret widget; U1 test. The spec's §10.1 sentence is spec-side |
| P-13 residuals | Accepted (Brian's decision, 2026-10-05 10:35Z): U1's test "typed secret text never enters a toolkit string" is replaced by UI §10.1's stated residual; U1 keeps addendum §3's memory scan; O-11 closed |
| P-13a Jade | Already settled (Brian, decision card 2026-10-05 03:41Z): v1 is Coldcard only and Jade is simply absent from v1; no off-by-default-feature text is folded (§9 item 3, A3a unchanged). The addendum's G-6a and O-9 still describe a `jade` feature; that is the framework thread's to update (flagged back) |
| P-14 secret fields in the accessibility tree | U1 and lane U's Done-when: a secret field is exposed by its role and label, its value only after the opt-in (the optional text, adopted); the label reads "Passphrase, hidden", its length shown only after the opt-in (P-14 amended by the UI brainstorm ruling 2026-10-05 09:20Z, item 4); the spec's §10.1 text is spec-side |
| P-15 Core discovery | A1: the cookie in the network-specific directory or at `-rpccookiefile`; both Windows data directories (Core 28 moved the default to `%LOCALAPPDATA%\Bitcoin`, keeping the old one when present); an unreadable cookie's error and the `rpcauth` path; `test` and `testnet4` kept apart; custom signets told apart; fixture tests. UI §4.2's part is spec-side |
| P-16 crashes, logging and caches | Spec-side copy (both bullets and the helper note, verbatim as the owner's copy, with the rule that the crash text never says what did or did not happen). Plan mirror: U1 shows the spec's texts, writes no log file, and tests a provoked crash and start failure against the verbatim strings; the next-start guidance rests on P-21 |
| P-17 software rendering control | None: no visible control; the addendum's command-line flag and environment variable stand (recorded "none") |
| P-18 architectures | A0 and R1 build x86_64 Linux and Windows and universal2 macOS, the proposed default, *pending Brian* (O-8, §9 item 1); UI D1's text is spec-side |
| P-19 §8 risk 7 | Risk 7 updated: proven for Linux and Windows in the spike; macOS not yet (G-14), nor the Sitting image as configured (S1). §2's recon line notes the same |
| P-20 lane A, no `unwrap` or `expect` | Lane A's intro and A0's workspace lints deny clippy's `unwrap_used` and `expect_used` outside tests (both lints exist, rust-clippy master, checked) |
| P-21 pending-broadcast record | A4 writes and clears it in the encrypted profile around `sendrawtransaction`; U2's next-start text and txid lookup; A4 Depends gains A5 (§6 updated; no cycle: A5 depends only on A0 and M0d); A4 tests |
| P-22 static-Nix precondition | A0's Done-when: the pinned nixpkgs builds a static Nix (G-10a item 4) twice in clean stores with identical output in A0's first CI run, else the pin moves or a G-10a remedy is applied before it is accepted. The addendum's reason (musl lacking `SYS_close_range` at the spike's pin) is the addendum's finding, not re-checked here (UNVERIFIED in this round) |
| O-1, O-2, O-5 to O-8, O-10, O-12 | O-1, O-2, O-5 and O-6 decided (Brian, 11:00Z and 11:07Z; tables below); O-7, O-8, O-10, O-12 open in §9 item 1, cited to the addendum; O-6 is §9 item 11; O-4 is answered by P-7 (R1); O-3 is the framework thread's; O-9 is settled (P-13a); O-11 closed (P-13 accepted, Brian's decision 2026-10-05 10:35Z) |

### PLAN-R28

`PLAN-R28.md` (full review of draft 8 at 132005f, 0C/2I/10M/4N; cited PLAN-R28-*),
with the plan-side differences and cross-file asks of the spec's fold check
`UI-R41-review.md` (folded spec-side at 21a66cb, with the 09:20Z confirmations at 6cc002b; RC2-N2), by the UI brainstorm ruling 2026-10-05
09:20Z (items 1 to 6, cited 09:20Z), which decides I1, I2, M5, the one-button reading,
the secret widget's label and the testnet profile's chain, so those carry no *default*
mark. The remaining *defaults* are named in their rows. External facts added in this
round were checked at the source named in each row; the default signet's block-1 hash
is UNVERIFIED (not fetched).

| Finding | Fold |
|---|---|
| PLAN-R28-I1 second builder | 09:20Z item 1 (which replaces the review's options): O-10 named in S7's and R1's Depends and in §6 (rows S7 and R1; an external gate with no incoming edge, so §6 stays acyclic, re-checked); S1 does not depend on O-10: P-6's interim is extended to S1's builds used before release (the H0 offline computer and the rehearsals), which pass on addendum G-13 alone, and the S1 image that S7 signs needs two builders, S7's Done-when, citing G-13a's independence rules; A0's "two builders … from day one" now reads G-13 from day one and two builders once O-10 names the second; §9 O-10 and the Slint table's P-6 row note the extension |
| PLAN-R28-I2 R4's archive | 09:20Z item 2: R4 reads "mirrored by every builder; published with the first public release (O-12)", in its body and Done-when; R4 does not decide O-12; §9 O-12 and the Slint table's P-8 row updated |
| PLAN-R28-M1 S4 rows P1 and P2 | Row P1's Outcome: a precheck entry for a CHIPID held as provisioned or condemned refused with no number (a condemned one with the Condemned text, R41-M7), one for an unprovisioned CHIPID or one with no entry recorded in progress (*default*, as the spec's R40-M4; A9). Row P2 and S4's Order paragraph: "(a holder: the number printed on their own check sheet, A11)" (the spec's R40-N5) |
| PLAN-R28-M2 §0 and PLAN-R27-M6 stale | §0's spec row names 132005f for PLAN-R27 M2 and M6 to M9, and 21a66cb for R41 and 09:20Z; the PLAN-R27-M6 row notes the spec fold at 132005f |
| PLAN-R28-M3 custom signets on Core 26 to 28 | A1 (*default*, sent to the UI brainstorm thread): `getblockchaininfo` gives no `signet_challenge` before v29.0 (absent at v26.0, v27.0, v28.0, present at v29.0, `src/rpc/blockchain.cpp`, checked) and every signet shares one genesis and the `signet` directory, so the plan cannot tell signets apart from `getblockchaininfo` there; on 29.0 and later the profile records and compares `signet_challenge`, on 26.0 to 28.x the hash of block 1 (a node with no block 1 shown as still syncing), the default signet's block-1 hash pinned from a source A1 names (UNVERIFIED here); `getblocktemplate` not used (needs a synced, connected node); fixture tests on both Core lines. Flagged to the framework thread (AD7) |
| PLAN-R28-M4 P-16's next-start guidance | U2 Done-when: with a pending-broadcast record, the spec's next-start text verbatim and no send offered before the lookup; U4 owns the sitting's next-start text from the sitting drive's state, in the spec's §10.3 wording after the owner's edit (09:20Z item 5), with a test; U1's crash and start-failure test runs on the Sitting configuration too, through the message-only child (addendum G-4) |
| PLAN-R28-M5 U1's toolkit-string test | 09:20Z item 6: "typed secret text never enters a toolkit string" marked *pending* P-13 (held, O-11); until Brian answers, U1 runs addendum §3's memory scan (fails on the full secret or two or more words, reports single-keystroke residues); P-13 is not answered here |
| PLAN-R28-M6 Jade's absence enforced | A3a: async-hwi with `default-features = false, features = ["coldcard"]`; A0d: no release graph contains async-hwi's `jade` or `reqwest`, with a planted default-features failure. Checked: async-hwi 0.0.32 on crates.io (the latest) and master `Cargo.toml`: `default = ["ledger", "specter", "coldcard", "bitbox", "jade", "service"]`, `jade` pulls `reqwest`, `service` enables every device including `jade`; the `coldcard` feature is `dep:coldcard` and `regex`, and coldcard 0.13.0 has no `reqwest` dependency. The version the plan will pin is not named; the check is on the resolved graph, so it holds for any version |
| PLAN-R28-M7 lane A's lints | A0: the deny set per lane A crate and per hand-written `mr-gui` module, never a `[workspace.lints]` table `mr-gui` inherits (addendum G-5a); Done-when: a planted `unwrap()` in a lane A crate and in a hand-written `mr-gui` module fails CI, the generated Slint module still building |
| PLAN-R28-M8 A0's macOS leg | A0's Delivers: macOS universal2 "once Brian decides O-1's licence half", matching its Done-when and P-6's reason |
| PLAN-R28-M9 O-8 not asked now | §9 item 1's O-8: *pending* Brian, not asked now (06:36Z "don't ask now"), listed only so it is not lost; §6's "the open §9 items go to Brian now" excludes it |
| PLAN-R28-M10 G-10a's archive in R1 | R1 delivers the archive by the named release builder (O-10), `ARCHIVE-SHA256SUMS` and `ATTESTATION-1`, each signer signing `ATTESTATION-1` only; R1's Done-when: G-13a's third bullet, every other signer's G-10a checks 1 to 5 before signing, CI's pre-signing rebuild; R4 mirrors and later publishes what R1 made (I2). Whether G-10a's archive also covers S7's Sitting image is not stated in the addendum (flagged to the framework thread) |
| PLAN-R28-N1 FOLLOWUPS | The PLAN-R27-N5 row and §4's row cite d2a5def, where `mr-gui-f9-no-otp-rollback` gained the unsealed-image result (checked in git) |
| PLAN-R28-N2 cargo-deny `--offline` | A0 and the P-9 row: the root `--offline` disables advisory fetching from 0.18.2 (`main.rs`, checked at 0.18.2, 0.19.9 and main); the check-only `--disable-fetch` was removed in 0.20.0 (PR #881); A0 uses `--offline` |
| PLAN-R28-N3 which `sitting` | A0d: "behind `mr-gui`'s `sitting` feature, which enables `mr-codec`'s" |
| PLAN-R28-N4 toolchain twice | A0's second statement of Rust 1.92.0 removed |
| UI-R41 plan-side: the holder's number | Spec order (R40-M1, *default* in the spec when this row was written, since confirmed by 09:25Z item 2; RC2-N5): the holder's guide reaches them first, before their precheck, and carries no number; the number comes printed on the holder's own check sheet, sent once the creator has typed the precheck entry, after the read-only precheck and before the first provisioning write. A9 holder gate (2) and its test, S4's Codes and records, A10, A11, A7's provisioning-number paragraph and the header no longer say "with the guide or kit"; the earlier fold rows that say so stay as history (the 08:35Z row notes the change) |
| UI-R41 plan-side and cross-file asks: A9 | Holder gate (3) and its test: the closing report carries the revision id the closing check showed, with its check characters, compared with the registered one as at the creator's closing check, a difference being row C3 (R41-M2). The condemned CHIPID's Condemned text at a P1 entry and at the no-downgrade pointer, with tests (R41-M7). One-button (09:20Z item 3, confirming R41-M8): while the CHIPID is in progress the closing values, the closing code and that session's code are one entry, accepted or refused together; once provisioned, session N's code is accepted from an ordinary image check; tests. The exposure question reads "During or since <…>", with a text test (R41-M9). "Every window but (i)'s starts at the first session number's issue" ((i)'s P1 start precedes it and exposes the same seeds; R41-N2). Escalation from Retired: the plan's reading kept (the answer given at retirement stands; (i) and (ii) expose by themselves); the spec now says the same (R41-M3) |
| UI-R41 plan-side: S4 | Codes and records: the holder writes the CHIPID and id from their Sitting's precheck screen, the precheck "run again if the Sitting was stopped" (R41-N5). Row P7's Exposure cell adds "counted from the first session number's issue" (08:55Z item 2) |
| UI-R41 plan-side: A1 | Custom signets as PLAN-R28-M3. The testnet profile's chain (R41-M4; confirmed by the UI brainstorm ruling 2026-10-05 09:20Z, no *default*): bound at creation to `testnet4` on Core 28.0 or newer, else `test`, never switching; a node on the other chain is "wrong network for this profile"; fixture tests. `testnet4` absent from `chaintype.cpp` at v27.0 and present at v28.0 (checked) |
| UI-R41 plan-side: lane U | Lane U's Done-when: the label "Passphrase, hidden" with no length, the length and value only after the opt-in (09:20Z item 4, amending P-14; U1 and the Slint table's P-14 row too); a secret display exposes its role and a label such as "Word 3 of 24, hidden", the words only after the opt-in (R41-M1) |
| 09:20Z item 5 (owner edit of P-16's copy) | Spec-side; plan mirrors: U4's sitting next-start text uses the edited pointers and "a plate not shown as 'engraving completed'"; S2's no-write test excepts the writes the sitting's steps name (provisioning's writes, payloads and wipe payloads, a plan stick's wipe), tmpfs included |
| Addendum defects AD1 to AD8 | The framework thread's; not edited here (flagged back), with one addition: whether G-10a's archive covers S7's Sitting image (PLAN-R28-M10) |

### Re-check R28/R41

`RECHECK-R28-R41.md` (targeted re-check of the PLAN-R28 and UI-R41 folds at 23d2c43,
0C/0I/9M/7N; cited RC28-*), with the UI brainstorm rulings 2026-10-05 09:25Z (items 1
and 2, cited 09:25Z) and 09:30Z (items 1 to 3, cited 09:30Z), which decide RC28-M3, M5
and M8 and the two post-fold items, so those carry no *default* mark. The remaining
*defaults* are named in their rows. No external fact is added in this round; the
default signet's block-1 hash stays UNVERIFIED until A1 checks it against a node.

| Finding | Fold |
|---|---|
| 09:25Z item 1: A1's block-1 fallback | A1's custom-signet mechanism kept and no longer *default*: `signet_challenge` on Core 29.0 and later, block 1's hash on 26.0 to 28.x (Brian's private-signet rehearsals may run on an older node); A1's Done-when verifies the pinned default-signet block-1 hash against a default-signet node's `getblockhash 1` (the explorers returned 403), the hash UNVERIFIED until then |
| 09:25Z item 2: the holder's guide first | Confirmed: the guide reaches the holder first, before their precheck, and carries no number; the number is printed on the holder's own check sheet, sent once the creator types the precheck entry. *default* dropped in the header, A7's provisioning-number paragraph, A9 holder gate (2), A11 and S4 (the spec drops it too) |
| RC28-M1 the spec's header | Spec-side: the header's "(*default*)" on the testnet chain dropped (the UI brainstorm thread relayed at 09:20Z its confirmation of both the mapping and the Core 26/27 deprecation line; not quoted verbatim, RC2-N1); no plan change |
| RC28-M2 testnet profile with no node | A1: a testnet profile created with no node reachable is bound at its first successful connection, before any address is shown (*default*, as the spec); A1 owns the chain label shown with the profile and the spec's testnet3 text for a Core 26 or 27 node, U1 rendering them; A1 fixture tests of both |
| RC28-M3 P-16's extra edits (09:30Z item 1) | Confirmed as owner edits. The PD-supply sentence is a device claim: R2's checklist gains a row (the Sitting app and the online app each killed while #4 engraves, the engraving completing), and R2's Done-when says that if it fails, "or an engraving" goes back into the spec's §10.3 copy, the PD-supply sentence is withdrawn, and U1's and U4's verbatim texts follow |
| RC28-M4 U4's next-start fixtures | S5 writes and clears a "payload write in progress" record on the sitting drive around each payload or wipe write, with a test; U4 reads it and shows the guidance whenever the drive shows a sitting's work in progress; the "engraving completed" mark is the online app's, so U3 shows the plate guidance at the online app's next start (A2's state), with a test |
| RC28-M5 the secret display's label (09:30Z item 2) | Lane U's Done-when: "Word 3, hidden", with no word count; the count and the words only after the opt-in |
| RC28-M6 the holder's missing line | A9 holder gate (3) and its test: a report missing the revision id, the `KEY_INVALID` value or the dump hash is refused and typed again, recording nothing (*default*, as the spec) |
| RC28-M7 one entry against C3 | A9: an entry with that session's code missing or mistyped is refused and typed again before any verdict, but a revision id differing from the registered one is row C3 whether or not the session's code is there (*default*, as the spec); A9 test |
| RC28-M8 F9a's builders (09:30Z item 3) | F9a's Done-when: the unsigned image passes addendum G-13 alone (its pre-release fork builds, the rehearsal images, as S1's); F9b, the release-signed fork image, needs two builders under G-13a, G-13 never standing in: O-10 added to F9b's Depends and to §6 row F9b (an external gate with no incoming edge; §6 re-checked: 60 phases, acyclic, S4 not downstream of O-10); the §6 note and §9 O-10 name F9a and F9b. The fork thread's F-703 entry was updated at mnemonic-engrave 5f5ce5d, PR 12 (FOLLOWUPS' record; not checkable from this repo; 09:30Z item 3; RC2-N3) |
| RC28-M9 signet moves across 29.0 | A1: the profile records block 1's hash on every Core line, beside the challenge on 29.0 and later; a profile moved to 29.0 gains the challenge only after the block-1 hashes match, and one moved back to an older node is compared by its block-1 hash; fixture tests both ways and against another custom signet |
| RC28-N1 §9 indentation | O-8, O-10 and O-12 indented 3 spaces, as O-1 to O-7 |
| RC28-N2 A9's exposure sentence | Reworded: asks "During or since <that start>, did the SeedHammer …", the question being whether it left the user's sight or was connected to anything else |
| RC28-N3 §0's spec baseline | §0 names 6cc002b, where the 09:20Z confirmations landed, as the spec baseline |
| RC28-N4 header's 08:15Z paraphrase | The header gives 08:15Z's "with the guide or kit" as replaced, citing 08:35Z for the check sheet and the spec's R40-M1 with 09:25Z item 2 for the timing |
| RC28-N5 the spec's "which" | Spec-side: "the creator sends that sheet to the holder once the precheck entry is typed" |
| RC28-N6 R1's Irreversible line | "signing `ATTESTATION-1` (the detached signatures) and the artifacts' platform signatures" |
| RC28-N7 row P1's citation | Spec-side: "printed" cited to the R40-M2 fold in row P1's user text |
| RC2 source | `RECHECK2-minors.md` (re-check of this fold at d376ce1, 0C/0I/4M/8N, cited RC2-*); rows below are folded into this table |
| RC2-M1 order of the one-entry checks | A9 and the A9 test: (1) a closing code not matching the provisioning number is refused and typed again, never C3; (2) once it matches, a differing revision id is C3 whether or not the session's code is there; (3) then a missing or mistyped session code is refused and typed again (*default*, as the spec); the test adds a mismatched closing code alongside a differing id: refused, no C3 |
| RC2-M2 U1 and A1's label and text | U1 depends on A1 (§6 row U1 too) and renders the testnet chain label and the Core 26/27 testnet3 text; U1 test on a `testnet4` and a `test` fixture |
| RC2-M3 "engraving completed" owner | The online app's step-6 record (UI §8 step 6); no phase held it, so A9, which owns the §8 wizard state, records it per plate in A2's store (*default*, smallest owner; no new edge, A9 already depends on A2 and U3 on A9); A9 Done-when: persists across a restart; U3 reads it |
| RC2-M4 U4's second fixture | S6 writes a "run in progress" record on the sitting drive (flow and open step), cleared when the flow ends or is abandoned (*default*), with a test; U4's second state is that record set with no payload-write record from S5 |
| RC2-N1 basis of RC28-M1 | The RC28-M1 row cites the 09:20Z confirmation as relayed by the UI brainstorm thread at 09:20Z, not verbatim |
| RC2-N2, N4, N5, N6, N8 | PLAN-R28 intro cites 6cc002b; P-6 row records F9a's extension; the R40-M1 row notes the 09:25Z confirmation; the header's holder-flow sentence tidied; §0 cites spec §15 |
| RC2-N3 F-703 | RC28-M8's row: F-703 updated at mnemonic-engrave 5f5ce5d, PR 12 (FOLLOWUPS' record; not checkable here) |
| RC2-N7 A1's node | A1's Depends: an external need, not a §6 edge, a default-signet node (Brian's, or any public-signet Core node) for the pinned-hash check |
| 09:45Z source | UI brainstorm ruling 2026-10-05 09:45Z (items 1 and 2), folded; the coordinator's source check of v26.0 and v28.2 is in A1 |
| 09:45Z item 1: A1's custom signets | A1: on Core 26.0 to 28.x `getblocktemplate` with rules `["segwit","signet"]` returns `signet_challenge` and, on any non-main chain, skips the not-connected and initial-sync checks, so it works on a freshly started private signet; Core 29.0 and later keep `getblockchaininfo`. The block-1 hash fallback, the pinned default-signet hash, its UNVERIFIED mark, the Done-when hash check, A1's default-signet node in Depends and the "`getblocktemplate` is not used" text are removed; A1's Done-when gains a test against a real Core 26, 27 or 28 signet node; citation (`mining.cpp` L704, L706-710, L768-769, L944 at v26.0; L726-733, L968 at v28.2; `kernel/chainparams.h` L101) marked verified by reading the source, not by running a node. The RC28-M9 move tests keep only the challenge comparisons |
| 09:45Z item 2: five defaults confirmed | The *default* marks dropped in A1 (a testnet profile with no node binds at first connection), A9 (the holder's missing line; the check order with the mismatched closing code first; the per-plate "engraving completed" record) and S6 (the "run in progress" record); also the one in A9's refusal of a missing or mistyped session code, which sits in the same check-order sentence. Rows above stay as history |

### 09:50Z ruling

| Item | Fold |
|---|---|
| 09:50Z source | UI brainstorm ruling 2026-10-05 09:50Z, items 1 and 2; the addendum's own follow-up is refugium-wallet PR 4 (framework thread) |
| 09:50Z item 2: P-23 option (b) | S7's Done-when: each S7 release (each re-sign included, an inference) has its own offline source archive, built and checked as G-10a's (named release builder, `ARCHIVE-SHA256SUMS`, other builders' checks 1 to 5) and mirrored by every builder; F9b's archive in the fork; R1 need not precede S7 (no §6 edge added). F9b's Done-when: its own archive in the fork (fork thread asked by the UI brainstorm thread; FOLLOWUPS `mr-gui-f9-fork-release`). R4's text and Done-when: R1's, S7's and F9b's archives each mirrored by every builder, published with the first public release (O-12). Answers the PLAN-R28-M10 and addendum-defect question whether G-10a's archive covers S7's image: S7 has its own; whether it carries its own `ATTESTATION-1` and what it holds stay with the framework thread (PR 4). §9 item 1's O-10 and O-12 bullets name the three archives. RECHECK-0950 (Sonnet): 0C/0I/2M/2N, all folded |
| 09:50Z item 1 | UI spec §4.5 only (macOS not yet attempted); the plan already says so (gate G, A0, P-3) |
| 09:55Z source | UI brainstorm ruling 2026-10-05 09:55Z, answering RECHECK-0950's Minors and the F9b ask |
| 09:55Z: S7 archive | S7: the archive carries its own `ATTESTATION-1` as G-10a's does, and holds the Sitting image's full source closure (nixpkgs pin and derivation sources, `mr-gui` and the Sitting crates at the signed commit, vendored Rust dependencies, G-10a's static Nix), not the F9b firmware; each re-sign is a new S7 release with its own archive (a rule, no longer an inference; the "open for the framework thread" text removed) |
| 09:55Z: F9b ask | F9b and FOLLOWUPS `mr-gui-f9-fork-release`: the fork thread put the archive rule in F-703 (mnemonic-engrave ae7dccc, PR 13); "to be asked" replaced |

### Brian's decision 2026-10-05 10:35Z (P-13)

| Item | Fold |
|---|---|
| P-13 accepted | U1's Done-when: the toolkit-string test is replaced by UI §10.1's stated residual (single keystrokes and single displayed words may stay in freed memory; no full secret outside the locked buffer; core dumps off while a secret is held); the memory scan stays. The P-13 placeholder row replaced. O-11 closed, and the open-items row and the draft note say so; the PLAN-R28-M5 row stays as history. RECHECK-1035 (Sonnet): 0C/0I/3M/2N, folded |

### Brian's decisions 2026-10-05 11:00Z (gate G, framework thread)

Brian's words, in the framework thread: "Let's cross build on Linux, Apple silicon Mac
available occasionally for testing, royalty free license, approve tarball and Appimage".

| Item | Fold |
|---|---|
| O-1 macOS builds | Decided: cross-built on Linux. Gate G's text, A0's Delivers and Done-when (the macOS leg no longer waits on a licence decision, only on G-14), §9 item 1. PLAN-R28-M8's row above stays as history |
| O-2 Apple Silicon | Decided: a Mac is available occasionally for testing; the arm64 start stays in R1 (G-17). Gate G, §9 item 1 |
| O-5 Slint licence | Decided: royalty-free 2.0 with the "Made with Slint" badge. Gate G, §9 item 1; the embedded-system reading is the framework thread's to record |
| O-6 D3 packaging | Partly decided: tarball and AppImage approved; the .deb not yet confirmed, still asked in §9 item 11 |
| Gate G | Waits only on G-14: two matching macOS builds, plus a start on the 2017 Mac |

### Brian's decisions 2026-10-05 11:07Z (framework thread)

Brian answered the framework thread's three questions: "1) yes 2) yes 3) I accept your
recommendation" (addendum draft 29, refugium-wallet PR 8).

| Item | Fold |
|---|---|
| O-6 the .deb | Decided: the .deb ships (it installs the udev rules). §9 item 11 settled; the 11:00Z table's O-6 row stays as history |
| O-5 embedded system | Decided: the Sitting image is not an embedded system under the royalty-free licence. §9 item 1 |
| O-1 macOS half of G-13 | Decided: runs on the 13764k self-hosted runner. §9 item 1 |

### Brian's decision 2026-10-05 13:51Z (macOS tier 2, framework thread)

Brian's words: "Let's put Mac as a tier 2 build priority" (addendum draft 30,
refugium-wallet PR 10).

| Item | Fold |
|---|---|
| Gate G | Done when: Linux and Windows reproducible builds (met by the spike) and the licence; G-14 out of gate G, gating only the first release carrying macOS. The 11:00Z "Waits only on G-14" row above stays as history |
| A0 | Delivers macOS as tier 2; Done-when Linux and Windows only |
| R1 | macOS only in a release that carries it (after G-14, G-17) |
| §9 item 1 | O-13 added: does v1.0 ship without macOS (proposed yes; asked on the framework thread's card) |
| Risk 7 | macOS not yet reproducible delays only a release carrying macOS |

### Brian's decision 2026-10-05 13:52Z (O-13, framework thread card)

| Item | Fold |
|---|---|
| O-13 | Decided, "Ship without": v1.0 is Linux and Windows; macOS joins the first release after G-14 and G-17 pass. R1 and §9 item 1; the 13:51Z table's "asked" row stays as history |

### mr1 spec PR 45 (§9 Q43) and Brian's decision 2026-10-05 13:43 ("Every card")

| Item | Fold |
|---|---|
| Spec change merged | M0e: depends on the build's mirror of PR 45 (af81664), not on a spec PR; its Done-when gains the `--hot-on` record vector, the sharing form and the wrong-child cases; risk 8, the cut line and §9 item 6 now name the build, not the spec |
| Companion note 1 (signature superseded by r1 M-7, below) | M0d: `hot_public_record(words, index, parent_passphrase, hot_seat_paths, network)`, returning the BIP 84, 49 and 44 account xpubs beside BIP 86 and the key at a `--hot-on` card's hot seat path when that card has no fingerprint there |
| Companion note 2 (moved to M0e by r1 I-8, below) | M0d: `hot_child`'s parentage check runs mr1 `verify`'s whole parentage form with seed P and its passphrase, the history rerun included, never the child's words |
| "Every card" | A9: every later setup names the child by the sharing form, the user answering mr's own-card question; tried children and the passphrase answer passed to `create` |

### Review UI-Q43-fold-review-r1 (0 C / 8 I / 9 M / 3 N)

Report: `/mnt/project-files/ui-brainstorm/reviews/UI-Q43-fold-review-r1.md`.

| Finding | Fold |
|---|---|
| I-3 seed P at later sittings | A9: a later setup's closing sitting planned with seed P; new-setup test |
| I-4 parentage refusal kinds | A9: mr's remedy per kind; a test per kind |
| I-5 index on later setups | M0d and A9: `hot_floor` only for a new child; a later setup takes i from the named cards' entry and calls `hot_public_record` again; tests |
| I-6 several hot-seat cards | A9 and M0e: every hot-seat card holding the child named with `--hot-on`; tests |
| I-7 letter not free | A9: the *default* (mint without, kit note), pending Brian's card; test |
| I-8 M0d and the mirror; fallback | M0d keeps deriving the child and its record; the parentage form moves to M0e, which depends on the build's mirror; §9 item 6 says later cards name no child under the fallback |
| M-5 | M0d's Done-when: the seating fallback named; the parentage refusals moved to M0e |
| M-6 | M0e's Done-when gains the build-impact tests the app relies on |
| M-7 | `hot_public_record(words, parent_letter, index, parent_had_passphrase, hot_seat_paths, network)` |
| N-1 | §2's line rewritten |
| N-2 | FOLLOWUPS "Folded into" list completed |
| I-1, I-2, M-1 to M-4, M-8, M-9, N-3 | Spec-side |

### Review UI-Q43-fold-review-r2 (0 C / 4 I / 7 M / 5 N)

| Finding | Fold |
|---|---|
| I-A A9 and S6 need M0e | A9 and S6 Depends gain M0e (or §9 item 6's fallback), their table rows too; long pole (3) names A9 → S4 and U3, S6 → U4 → S7 |
| I-B, I-C, I-D, M-G | A9: the fingerprint pre-check, the exposure text, a later setup's "type seed P again", P's letter found at step 2 or 4; tests (UI §4.6.1, §4.6.3, §4.6.4) |
| M-A | M0e and A9: only hot-seat cards named; the sharing-form card given |
| M-D | M0d's Done-when excepts `hot_child`'s parentage form (M0e) |
| M-E | Risk 8: A9, S6 and, under the fallback, the sharing form |
| M-F | M0e: `--hot-parent-passphrase yes` accepted and the parentage form tested with and without P's passphrase |
| N-1 | A10 carries the parentage form's inputs |
| N-3 | M0e's argument list and the no-hot-seat hint and "newest hot child" tests |
| N-5 | The PR 45 fold table's companion rows marked superseded |
| M-B, M-C, N-2, N-4 | Spec-side |

### Review UI-Q43-fold-review-r3 (0 C / 4 I / 6 M / 5 N)

| Finding | Fold |
|---|---|
| I-1 to I-4 | A9 tests: the pre-check's split, the P-letter question, K into the exposure ledger with a move planned and another parent, a later setup's sitting before the first pass (UI §4.6.4) |
| M-3 | A9's fallback clause covers the record-route tests; A10's parentage section is versioned and optional, tested after M0e, not a Depends edge |
| N-2 | M0e tests the "set <id> shares child" line |
| N-3 | Long pole (3) names A9 → U6 |
| M-1, M-2, M-4 to M-6, N-1, N-4, N-5 | Spec-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r4 (0 C / 1 I / 6 M / 6 N)

| Finding | Fold |
|---|---|
| I-1 | A10's parentage section carries each passing setup with the record's identity; A9 tests for both orders and one session |
| M-4 | The exposure ledger is fed by the hot-seed pre-check |
| M-6 | M0e: the parent-fingerprint field once the spec lands it |
| N-3 | A9 tests: P reused on a seat, the re-ask, the three answers |
| N-6 | A10: seed P's seat fingerprint |
| Others | Spec-side |

### Review UI-Q43-fold-review-r5 (0 C / 2 I / 6 M / 6 N) and mr1 PR 47

| Finding | Fold |
|---|---|
| I-1, I-2, M-1, M-6 | A9 tests: the step-4 rerun scope, a later setup's guardrail case and hot-seat case, the "not sure" compare, index i + 1, the plate re-check (UI §4.6.4) |
| M-2, M-3 | S6 records parentage passes on the sitting drive and picks the text, any session; S6 tests; A10 counts drive passes |
| M-4 | A9's stale tests rewritten |
| N-3 | A9: the step-4 rerun test; the hot-child bullet names the P-letter question, the rerun and the re-pick |
| N-5 and PR 47 | M0e takes `--hot-parent-fp` (0cf68d8); A9 supplies it from seed P's own signer or plate; `hot_public_record` unchanged; A10 carries it; FOLLOWUPS resolved |
| Others | Spec-side |

### Review UI-Q43-fold-review-r6 (0 C / 2 I / 5 M / 5 N)

| Finding | Fold |
|---|---|
| I-1 | M0e and A9: `--hot-parent-fp` from P's own export (step 3, or the profile's record); tests |
| I-2 | A9 and S6: step (1)'s seed-P refusals keyed like step (2)'s; field mismatches as the app's fault; tests |
| M-1 | M0e's Depends, the dependency table, long pole (3), risk 8: the build's mirror of PRs 45 and 47 |
| M-5 | A9's stale label fixed; M0e's PR 47 Done-when lists the missing-field, `00000000`, warning and other-letter cases |
| N-3 | FOLLOWUPS m0e entry notes PR 47 and the unchanged `hot_public_record` |
| Others | Spec-side |

### Review UI-Q43-fold-review-r7 (0 C / 2 I / 5 M / 2 N)

| Finding | Fold |
|---|---|
| I-1, I-2 | A9 and S6: step (1)'s own outcomes (fingerprint refusals as a seed-P retype, the second field-mismatch text included; "was mistyped here" and the missing record as the app's fault; the unknown-fingerprint key refusal as mint without or a new parent); tests |
| M-1 | §1's cut line, §4's owner table and §9 item 6 name PRs 45 and 47 |
| M-2 | A9: "not sure" tested with its two answers and leaving the field |
| M-3 | M0e and A9: the field's source per case (this setup's step 3, the profile's record, a restored profile); the contradicting passphrase answer refused; tests |
| M-4 | A10: the plan stick carries the key records of P-letter seats of unknown fingerprint |
| M-5 | M0e: the `00000000` seat's sitting cases and the missing-record refusal; A9: the warning without its last clause and the guardrail wording |
| N-1 | FOLLOWUPS q43 entry: the source wording |
| Others | Spec-side |

### Review UI-Q43-fold-review-r8 (0 C / 1 I / 3 M / 2 N)

| Finding | Fold |
|---|---|
| I-1 | M0e and A9: `--hot-parent-fp` from the child's parent export only; a re-seated P compared with it; tests |
| M-1, M-3 | A9: "cannot tell" test; the retype exit test |
| M-2 | M0e, A9 and S6: the restore's export reaches the online app as a step-3 export; a restored profile needs the restore before a later setup |
| Others | Spec-side |

### Review UI-Q43-fold-review-r9 (0 C / 1 I / 4 M / 2 N)

| Finding | Fold |
|---|---|
| I-1, M-4 | S6: owns the retype count and the pass-keyed exit, returned as a fixed-menu pick; tests per branch |
| M-1, M-2, N-1 | A9 tests: the device-loss profile's own parent export; the step-4 re-seat compare with re-export; "cannot tell" as a third answer |
| Others | Spec-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r10 (0 C / 0 I / 4 M / 2 N)

| Finding | Fold |
|---|---|
| M-1, M-4 | S6: only passes given the field count; the verdict is a pick from UI §4.6.2's failure menu |
| M-3 | A9 tests the exit's branches online; S6 tests only what the sitting shows and returns |
| N-2 | M0e's device-loss source; "each of its answers"; the retype count on the sitting drive |
| Others | Spec-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r11 (0 C / 0 I / 3 M / 2 N)

| Finding | Fold |
|---|---|
| P2-1 | A10 and S6: each pass records whether its run was given `--hot-parent-fp` |
| P2-2 | A7: the parentage outcomes as a fixed menu with ids |
| P2-3, P2-4 | A9 tests |
| Others | Spec-side and FOLLOWUPS |

### Review UI-Q43-fold-review-r12 (0 C / 0 I / 2 M / 0 N)

| Finding | Fold |
|---|---|
| P3-1 | A7: the parentage outcomes are their own menu, PA1 to PA13, with a coverage test |
| P3-2 | Spec-side |

### Review UI-Q43-fold-review-r13 (0 C / 0 I / 1 M / 1 N)

| Finding | Fold |
|---|---|
| M-1 | A7: PA14 "type the hot child again"; "re-engrave plate X" stays a plate pick |
| N-1 | Line wrapping left as is |

### Brian's decision 2026-10-07 01:58Z (keys at shipping)

Verbatim: "Let's develop the software and only worry about keys when it comes to shipping…let's
reuse keys we already use until we get ready to ship V1". Folded: E4a (Model B, the release
procedure) and E4b (the v1 key) move to the release, before F9b and S7; E3b and F9a no longer
depend on E4a and use today's keys (`846aa289…` on SeedHammers #1 to #3, the rehearsal keys on Pico
boards); F9b now names E4a; §6 rows and the long-pole note follow. The no-rollback-version,
no-TBYB rule (§4, F-707) stays in force now: it prevents OTP writes by the boot ROM, not a key
choice. §9 item 14 still governs `KEY_INVALID` at E3b. Companion: mnemonic-engrave F-701.
