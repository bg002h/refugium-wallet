# PLAN-R1-B: coverage, sequencing, testability (round R1)

Review of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 2 (refugium-wallet main
6be9497) against `design/SPEC_ui_refugium_wallet.md` draft 18 (same commit), the R0-B
report (`PLAN-R0-B.md`) and the recon in `/mnt/project-files/ui-brainstorm/plan-recon/`
(R-mr-code, R-engrave-fork, R-app-infra). Lens B: coverage, sequencing, testability,
risks and decisions. Read-only: no repo file was changed, nothing was committed.

References: "P§" is a plan section, "UI §" a spec section, "UI:n" a spec line at 6be9497.

---

## 1. R0-B findings: is each fold correct and complete?

| R0-B | Fold in draft 2 | Verdict |
|---|---|---|
| C-1 safety logic only in screens | A9 "Wizard and safety model" (gates, §8.2 state machine, session numbers, engraver registry, exposure ledger, spot-check, Coldcard advisory, holder gates, estimates, hot-child rules); U3 only renders | **Closed.** A9's Done-when has a test per gate, per verdict branch, per image-check failure outcome and per advisory answer, plus two property tests. Two leftovers: the spot-check's group naming has no Rust-first owner (new I-5), and A9 omits gates that sit outside §8.1 (new M-5). |
| C-2 F1/F6/F7 and fork release off the graph | F9 fork release; edges E1→F1, F1→S5, F1–F7→F9→S3; §1 cut line | **Closed.** F9 has a Done-when (second builder, `copy-signature`, F7's build test on the release). Leftover: R0-B asked for F6 → spot-check. Draft 2 states the reverse (F6 makes vectors "that A9 uses") but adds no edge, so A9 depends on Go output or invents the grouping (I-5). |
| I-1 graph edges | §6 edge table, A lane fans from A0, E3 split | **Partly closed.** Items (a) to (f) are fixed. Item (g) is not: the U row reads "G, and the lane-A models each renders", which nobody can check. New missing edges are listed under M-1, and R2's are under I-1. |
| I-2 OTP gating and boards | §5 irreversible rule; E3b, S4, R2, R3 go-aheads; §7 board table; §9 items 5, 10, 13 | **Closed.** Leftovers: the board table contradicts itself for R3, and E3b's step list does not fit board #1 (M-4). Signing and publication are not gated (I-2 below). |
| I-3 M0e dead end | Exit; edges to U3, R2; FOLLOWUPS id; §9 item 6; risk 8 | **Closed.** |
| I-4 compromise, Open from plates, manual pages | M0g `compromise_plan`, `manual_commands`, `rebuild_from_plates`; A2 waypoint | **Closed.** Leftover: step (0)'s stop-receiving state has no gate owner (M-5). |
| I-5 missing exits | "Every phase has Done when" | **Not true.** E4, G and R4 have no Done-when. Several exits omit the new calls their phase delivers (M-3). |
| I-6 plan-stick format | A10 | **Closed.** One edge is missing: A10 → M0f (M-1). |
| I-7 spec items left to the plan | §3a table; H0 | **Closed.** Every item in R0-B's list has an owner and a Done-when. Leftover: the RP2350-E10 block at `0x10ffff00` in the expected flash map is not covered (M-11). |
| I-8 holders | A7 holder codes, F2 holder entry, A9 holder gates, S6 holder sittings, A11 holder plan | **Closed.** R2 does not rehearse a holder journey (I-1). |
| I-9 Advanced/Manual surface | A9a flag table into M0b; §9 item 12 | **Closed in substance.** A9a's own test cannot run as sequenced (M-2). |
| I-10 D13 mechanism | A0 `sitting` feature plus a symbol-table test | **Not closed.** The test is vacuous where it is placed, and the feature boundary sits in the wrong crate (new I-3). |
| I-11 guide content | U0 with a fact review | **Partly closed.** U0 exists, but no phase depends on it, so the release can skip it (new I-6). |
| I-12 rehearsals and release | R2 checklist and Depends; R3 go-ahead; R4 publish | **Partly closed.** R2 lacks S4 and S5 (it cannot engrave without them), and its checklist skips several v1 journeys (new I-1). |
| I-13 accessibility | U exit checks; S1 Orca | **Closed.** Leftover: the secret widget [P-E8] is untested (M-9). |
| I-14 errata through the spec's loop | §3 preamble; §9 items 8, 9; draft 18 fold-checked in R1 | **Closed.** Leftover: draft 18 still says "(Mainnet is blocked until Q35 anyway.)" (UI:584) (M-11). |
| I-15 cross-repo owners | §4 owners, FOLLOWUPS ids, E2 → E1 | **Closed.** Leftovers: there is no id for the tip-anchor refresh (M-10), and the Go-port FOLLOWUPS are not tied to F1 (M-12). |
| M-1 G scope | Gate G text; S lane note | Closed. |
| M-2 manual rule / post-M-1 corpus | §4; §7 | Closed. |
| M-3 Core floor, remote node | A1 | Partly closed. The floors are tested; the remote node over SOCKS/SSH with the acknowledgement is not (M-3). |
| M-4 calendar and print | A11 | Closed. |
| M-5 raw OTP rows, picotool | E3a, S4, S1 | Closed. E3a and S1 now depend on each other loosely (M-2). |
| M-6 BOOTSEL ids | A8 | Closed. |
| M-7 verifier, estimates | S3, A9 | Closed. |
| M-8 F behind E4 | Lane F note | Closed. |
| M-9 Jade advisory | A3 gate | Closed. |
| M-10 toolchain | A0 | Closed. |
| M-11 ordinary-field guard | U1, M0f | Closed. |
| N-1 test counts | M0b | Closed. |
| N-2 v1.0.0 | §1 versions | Closed. |
| N-3 graph | Edge table | Partly closed (the U row, as under I-1). |
| N-4 "see F7" | Erratum 7 | Closed. |

**Tally:** of 32 R0-B findings, 24 are closed and 8 are only partly closed or not
closed: I-1, I-5, I-10, I-11, I-12, M-3, N-3, plus C-2's F6 edge. None is reopened as
Critical. Four of the eight carry forward as new Important findings below: I-1, I-3,
I-5 and I-6. I-2, I-4 and I-7 are new.

Note on R0-B's own count: its trace has **108** rows (37 C, 58 P, 13 U), not 105, so
its 55 P undercounts. This round re-walks all 108 rows.

---

## 2. Coverage trace against draft 18

Status: **C** = a named phase builds it and its Done-when tests it; **P** = a phase
covers it, but the exit does not test it, or it has no Rust/model owner; **U** = no
phase covers it. Each row cites the R0-B row it continues.

### 2.1 Product decisions (UI §2)

| # | Req | Phase(s) | Status | Note |
|---|---|---|---|---|
| 1 | D1 desktop, 3 OS | A0, R1 | C | |
| 2 | D2 reproducible | A0, S1, R1, G | C | |
| 3 | D3 Linux packaging (*pending*) | R1, §9 item 11 | C | |
| 4 | D5 no users until v1.0.1 | §1, R4 | C | |
| 5 | D6 Guided/Advanced/Manual | A9a, U3 | P | A9a delivers Manual template entry and admission, but its exit tests only the flag table. |
| 6 | D7 dashboard | A2, U2 | C | |
| 7 | D8 naming | A0 | C | |
| 8 | D9 epochs | A2 (unit tests for naming) | C | |
| 9 | D10 dark theme | U1 | C | |
| 10 | D11 sealed default | M0c, U3 | C | |
| 11 | D12 Arabic step numbers | U3 | C | Rendering only; screenshot check. |
| 12 | D13 no cold seed online | A0 `sitting` feature | **P** | The test is vacuous (I-3). |
| 13 | D14 SeedHammer is the sitting | F1–F7, S6 | C | |
| 14 | D15 24 words | M0b (12-word refusal test), F3 | C | |
| 15 | D16 USB from offline, container | E1, A6, S5 | C | |
| 16 | D17 separate offline computer | U0, S1 | C | |

### 2.2 Architecture (UI §4.1–4.3)

| # | Req | Phase(s) | Status | Note |
|---|---|---|---|---|
| 17 | Library boundary | M0a–M0g | C | |
| 18 | `create_plan` collect mode | M0a, M0b | C | |
| 19 | `build_kits` | M0c | C | |
| 20 | `closing_checklist` structured | M0c | P | The exit is golden-corpus only. The new structured items (kind, seeds, kit, run) have no test (M-3). |
| 21 | `verify_set`, `verify_plate` | M0c | P | `verify_plate` is new (R-mr-code §1: "No single per-plate verdict exists"), and no exit test names it (M-3). |
| 22 | `plates_to_destroy` and the seeds it returns | M0c | C | |
| 23 | `current`, `index_check`, `letter_check` | M0c | C | |
| 24 | `seat_records` | M0d | C | |
| 25 | `hot_child` | M0d | C | |
| 26 | `verify_set` with seeds and passphrases | M0d | C | |
| 27 | `create` from public records | M0e | C | |
| 28 | `mint_mk1`, `export_descriptors` (now in UI §4.1 table, [P-E5]) | M0b | P | Delivered, but M0b's "new tests" list names neither (M-3). |
| 29 | BIP 388 policy, `sc:` | M0g | C | |
| 30 | Chunked cards | M0g, A6, F6 | C | |
| 31 | `repair`, differing-character count | M0g, A9 | C | |
| 32 | Tip anchor and its refresh | A1, R1 | P | The anchors live in mr-codec (`tip.rs`). There is no FOLLOWUPS id, and R1's exit does not check anchor age (M-10). |
| 33 | `@j` seat numbering | M0g | C | |
| 34 | App crates | A1–A6, S5 | C | |
| 35 | Calendar and print export | A11 | C | |
| 36 | §4.2 one network per profile, band, units | A5, U1 | C | |
| 37 | Core RPC cookie, 127.0.0.1, ≥26.0 | A1 | C | |
| 38 | Remote node over Tor/SSH, acknowledgement, stored password | A1 | P | In Delivers, not in the Done-when (M-3). |
| 39 | Watch wallet (neutral name, 0..999, notice, progress) | A1 | C | |
| 40 | Nine node states | A1 | C | |
| 41 | No node: estimated dates, never amounts | A2 | C | |
| 42 | Coldcard EDGE, Testnet Mode, Jade limits | A3 | C | Depends on the H0 transcripts (I-7). |
| 43 | Signing by name, one PSBT per member | A3, A4 | C | |
| 44 | Registration by file, delete prompt, QR name | A3 | C | |
| 45 | Address view at an index (Edge route) | H0, A3 | C | |
| 46 | Jade PIN server gate | A3, §9 item 3 | C | |

### 2.3 SeedHammer and sittings (UI §4.4, §4.6)

| # | Req | Phase(s) | Status | Note |
|---|---|---|---|---|
| 47 | Never connected; BOOTSEL watcher | A8 | C | |
| 48 | Holder on own SeedHammer | A9, A7, F2, A11, U0 | C | |
| 49 | Custody, retired vs condemned, ms1 wait | A9 registry, U0 texts | C | |
| 50 | Expected OTP state, incl. white-label rows [P-E7] | E3a, S4 | C | |
| 51 | Provisioning 1–6, refusals, failure rows | S4 | C | |
| 52 | Whole-flash erase, top sector | §3a, S4 | C | |
| 53 | Button wiring, case | H0 | C | |
| 54 | Image check (session, custody, button, codes, verify, flash map, no `MNEMSYSW`) | S4, F2, A7 | C | The `0x10ffff00` E10 block is not in the expected map (M-11). |
| 55 | Image-check failure rows → exposure online | S4, A9 | C | The channel from the sitting to the online app is undefined (M-5). |
| 56 | Session numbers; lost or refused code texts | A9 | C | |
| 57 | Payload manifest | A6 | C | |
| 58 | Each cycle | S5 | C | |
| 59 | Wipe; overwrite-failed tick | S5, A9 | C | |
| 60 | Writer: bundled picotool | S1, E3a | C | |
| 61 | Typed read-back; QR; ms1 + SeedQR | F1, F4, F5 | C | |
| 62 | Blocker: mr1 port | F1, F9 | C | |
| 63 | Hot child on first setup only; hot seat rules | A9, M0b | C | |
| 64 | No other field takes a seed | M0f, U1 | C | |
| 65 | Letters against exports; reused seed by fingerprint | A9 | C | |
| 66 | Sitting image, BIOS/UEFI, T2, Secure Boot | S1, §9 item 8 | C | |
| 67 | Getting the stick: three routes, accepted-risk tick recorded and named in kit notes, signing-key fingerprint on step 1's card | S3 (verifier), U3 | P | Nothing models the route choice or the recorded tick, and no phase owns the app-added kit-note line (M-8). |
| 68 | Later releases offline; manifest outside hashed bytes | S3 | C | |
| 69 | Security contact | §9 item 12 | C | |
| 70 | "What you will need" estimates | A9 | C | |
| 71 | Network refusal | S2 | C | |
| 72 | Where secrets are shown; power-off rule; plate codes accepted only after the "SeedHammer powered off" tick | S2, U0 | P | The powered-off tick gates the code entry (UI §4.6.2, §4.6.3 item 9), but A9's gate list does not include it (M-5). |
| 73 | Plan-stick channels | A10, S2 | C | |
| 74 | Write-protect sticks | H0, S2 | C | No H0 → S2 edge (M-1). |
| 75 | Result codes incl. holder | A7 | C | |
| 76 | Check sheet content | A7, A11 | C | |
| 77 | Coldcard advisory | A3, A9 | C | |
| 78 | Holders first, letter conflicts, engrave at creator's | A9 | C | |
| 79 | Seeds not seats; Guided cross-role refusal | M0b, A9 | C | |
| 80 | Words phase, USB off, 24 words, non-English, clash, "N of 16" | H0, F3, A9 | C | |
| 81 | Export phase, device slots, **load schedule**, Seed Vault | A3, A9 | P | The load schedule is pure logic (which device makes which seed; plate-only rule; refusal below a quorum). A3 delivers it, but A3's exit is mock-device transcripts only (M-3). |
| 82 | Set check, engraving, read-back, codes | F3–F5 | C | |
| 83 | Resume, voiding remade keys | A9 | C | |
| 84 | Never Import Codex32 | `mr-gui-kit-note-codex32`, U0 | C | |
| 85 | Hot seed: parent rules, menus, **hot-seed field index floor and letter check**, parentage | M0b, U0, M0d, A9 | P | The field's floor and letter checks are mr logic that runs online. M0d is sitting-only and M0e waits on a spec change, so no online library call is named (M-6). |
| 86 | Closing sitting | M0c, M0d, S6 | C | |
| 87 | Other sittings | S6 | C | |

### 2.4 Screens, flows, safety (UI §5–§14)

| # | Req | Phase(s) | Status | Note |
|---|---|---|---|---|
| 88 | Tokens, type, motifs | U1 | C | |
| 89 | Accessibility | U exit, S1 | C | |
| 90 | Navigation | U1 | C | |
| 91 | §7 D-items, ceiling, **lead time**, Receive gates, **open-member guardrail** | A2, A9 | **P** | The lead-time editor (mr's `--min-lead` floor and below the shortest relative wait) is not named in A2. The open-member guardrail at hand-out has no library call (I-4). |
| 92 | Spending-wallet send | A4, U2 | C | |
| 93 | Compromise flow | M0g, A2, U6 | P | Scope, destinations and waypoint are covered. Step (0)'s "stop receiving" state, which refuses Receive and "Move the excess", has no owner (M-5). |
| 94 | Step 7 spot-check | A9 | **P** | The verdict logic is covered. The group naming "as on the steel" has no Rust-first contract (I-5). |
| 95 | Advanced Coldcard Q SeedQR check | H0 | C | |
| 96 | §8.1 gating | A9 | C | |
| 97 | §8.2 draft, live, abandon | A9, M0c | C | |
| 98 | §9 heir modes | M0c, M0d | C | |
| 99 | §10.1 zeroizing buffers, dumps | A5 | C | |
| 100 | §10.1 capture exclusion, a11y exclusion, spellcheck and IME off | U1, U exit | P | The a11y exclusion is tested. Capture exclusion, spellcheck and IME are not (M-9). |
| 101 | §10.2 guardrails, mr texts, no override | M0b, M0f | **P** | Covered for `create`. Hand-out guardrails (open member, clamped lock, PR 33 reorder) are not (I-4). |
| 102 | §10.3 encrypted file, backup exclusion | A5 | C | |
| 103 | §10.3 KDF, floor, auto-lock | §3a, A5 | C | |
| 104 | §10.4 printed pages | A11 | C | |
| 105 | §11 manual, `.ics`, deposit prompt, deadline sheet | A11, M0g, A2 | C | |
| 106 | §12 new setup from the existing bundle | U6 | P | The route logic has no lane-A model: which seeds export from a signer, plate-only loads, the heir's sitting returning a key record, and step 5 showing only new plates. U6 would hold rules (M-7). |
| 107 | §12 Open from plates, ask why, route | M0g, A2, U6 | C | |
| 108 | §14 prerequisites (items 3, 5, 7, 8, 11, 12, 13) | §9, E3a/b, S1, M0d, M0e, F, A3, FOLLOWUPS | C | |

### 2.5 Requirements draft 18 added or changed

| # | Req (draft 18) | Phase(s) | Status | Note |
|---|---|---|---|---|
| 109 | [P-E1] network passed on every library call | M0b | C | Nit N-1 on the test wording. |
| 110 | [P-E3] Core ≥ 26.0 refused by name; descriptors split by chain | A1, M0b | C | |
| 111 | [P-E4] step 9 / hand-out reorder refusal without `--reorder-slot`; `--check-all-epochs` (Advanced) | M-1 (CLI), A9a | **P** | Built in `mr-cli` by M-1, but no M0 phase exposes the hand-out as a library call (I-4). |
| 112 | [P-E6] digest from packed blob, mismatch refused, 255 cap enforced online | A6 | C | |
| 113 | [P-E7] white-label rows and `USB_BOOT_FLAGS` | E3a, S4 | C | |
| 114 | [P-E7] `lock-boot` and QA command removed | F7, F9 | C | |
| 115 | [P-E8] secret text fields are a custom widget with a zeroizing, locked buffer | U1, A5 | P | No test (M-9). |
| 116 | [P-E8] capture exclusion wording; "the screen says what holds on this system" | U1 | P | No test (M-9). |
| 117 | [P-E9] Secure Boot off by default; Debian shim and MOK in Advanced; guide on the Microsoft CA | S1, U0 | C | |
| 118 | [P-E10] T2 Macs not supported (*pending*) | S1, §9 item 8 | C | |
| 119 | [P-E11] driver-bound network rule (*pending*) | S2 | C | |
| 120 | [P-E12] release trailer at offset N | S3 | C | |
| 121 | App-added kit-note lines not fixed by mr1: Sitting image hash and where a copy is kept (UI §4.6.2), stick written on this computer (accepted risk), overwrite-failed engraver in custody (step 6), waypoint signer (§7) | A11 (prints kit sheets) | P | No phase composes these lines or tests them (M-8). |

**Summary:** 121 rows (R0-B's 108 plus 13 for draft 18): **100 C, 21 P, 0 U**. Every
U row of R0 now has an owner. The P rows are 5, 12, 20, 21, 28, 32, 38, 67, 72, 81, 85,
91, 93, 94, 100, 101, 106, 111, 115, 116 and 121. The ones that bear on funds or seed
safety are 12 (D13), 91/101/111 (hand-out guardrails) and 94 (spot-check contract);
each is an Important finding below.

---

## 3. Findings

### Critical

None.

### Important

**I-1. R2 cannot run as sequenced. It lacks the provisioning and payload phases, and its checklist leaves v1 journeys unrehearsed.**
- *Location:* P§5 R2; P§6 row R2 (`R1, S3, S6, F9, U3 to U6, M0e or fallback`).
- *Problem:*
  - (a) Missing edges. R2's checklist runs Create end to end, and step 6 engraves with S5 (payload writer and wipe) on a SeedHammer that S4 provisioned (board #2 per P§7). Neither S4 nor S5 is reachable from R2: R2 → S6 → {S2, M0d, M0g, F2–F5, A10} and R2 → S3 → {S1, F9}. Also missing: U0 (I-6), and E3b/H0 for the board and the signer routes, except as reached through U3.
  - (b) Missing journeys. P§1 puts these in v1: holder sittings (incl. a holder on their own SeedHammer), "a new setup from the existing bundle" (second setup, shared hot child, plate-only load), the compromise flow ((0) to (4), with real sweeps by signers), an edit after engraving through `plates_to_destroy`, Abandon, a closing sitting resumed across sessions, and a payload cut across engraving days with an induced wipe failure. R2's checklist covers none of them. U's headless behaviour tests do not exercise signers, the engraver or Core together. The compromise flow moves funds by signer and is the journey most worth rehearsing before mainnet.
- *Evidence:* P§5 R2 text; P§5 S5 "Depends: A6, A10, S4, F1"; P§7 board table "#2 for S4's real-board run and R2"; P§1 "v1 is … a new setup from the existing bundle, the compromise flow".
- *Fix:* R2 Depends add S4, S5, U0, E3b. Add checklist rows: holder sitting (sealed heir `--seat-lines` and open holder `sc:`), a second setup from the bundle, compromise flow (0)–(4) on signet, edit-after-engrave plus Abandon, closing-sitting resume, two-payload engraving with an induced overwrite failure.

**I-2. Signing under the fork boot key and publishing fork or Sitting releases are irreversible but not gated.**
- *Location:* P§5 notation ("OTP writes …, mainnet funds, publication"); F9; S3; P§9 item 13 (lists E3b, S4, R2, R3, R4 only).
- *Problem:*
  - F9 signs a UF2 under the fork key that boards #1–#3 trust in slot 1 (`846aa289…`). That signature is permanent. Every engraver that trusts the key boots the image for good, and revocation needs a free slot or `KEY_INVALID` planning.
  - S3 produces minisign-signed Sitting releases, the root of trust for every sitting (UI §4.6.2), whose trailers list the accepted fork hashes.
  - Neither phase carries the typed go-ahead. The notation's list does not name boot-key or release-key signing, and §9 item 13 omits both phases.
- *Evidence:* R-engrave-fork §4 item 4: "The holder of `~/.sh2/sh2-boot-key.pem` can sign images every provisioned engraver will boot." UI §4.6.2: "The Sitting image is the root of trust."
- *Fix:* Add to the notation: "signing under a boot key or a release key". F9 and S3 each state "Irreversible: Brian's typed go-ahead naming the artifact hash and the step (sign under `846aa289…` / minisign / publish)". Add F9 and S3 to §9 item 13.

**I-3. The D13 test is vacuous where the plan places it, and the feature boundary is in the wrong crate.**
- *Location:* P§5 A0 ("**D13 mechanism** … cargo feature `sitting` … a test over the online build's symbol table finds no `sitting` entry point"); M0d; R1.
- *Problem:*
  - A0 runs first, before M0d has written `seat_records`, `hot_child` or `verify_set` with seeds. Its symbol test therefore passes with nothing to find.
  - The calls live in `mr-codec` (another repo). A feature in refugium-wallet cannot remove them, and dead-code elimination would drop them from the symbol table whether or not the feature is set. So the test cannot fail.
  - The online binary legitimately parses BIP-39 words (the hot seed) and links `ms-codec` (UI §4.1), so a seed-shaped symbol is expected there.
  - R1's exit, on the binary actually published, does not repeat the test.
- *Evidence:* UI D13: "The online app never accepts a cold seed, BIP-39 passphrase or ms1 string." UI §4.1 "`seat_records` | Sitting only". M0d has no feature in its Delivers.
- *Fix:*
  - Put the boundary where the calls are: M0d delivers a `sitting` feature in `mr-codec` (off by default) gating the sitting-only calls, or a refugium-wallet crate `sitting` that is the sole caller.
  - The test is a compile-fail test (the online crate cannot name those calls) plus `cargo tree -e features` showing the feature off in the online build.
  - Run it in M0d's and R1's exits. Keep the UI-level test (M0f/U1: no field but the hot-seed field takes words).

**I-4. Address hand-out has no library call, though it carries mr's guardrails.**
- *Location:* P§5 M0c (`current`, `index_check` only), M0g (`member --as policy` only), A2, U2/U3; erratum 4.
- *Problem:* Step 9, Receive, "Move the excess" and every §7 destination hand out an address. mr does this in `member`/`address`, with:
  - the open-member guardrail and its Advanced confirmation (UI §10.2);
  - the clamped-lock confirmation;
  - PR 33's refusal of a later-deposit reorder unless `--reorder-slot` (erratum 4, [P-E4]);
  - the guard sweep cap and `--check-all-epochs`.

  M-1 builds these in `mr-cli`. No M0 phase moves the hand-out into the library, so U2/U3 would compose `current` + `index_check` and re-implement the guards, which UI §4.1 forbids. Those guards are funds-safety rules.
- *Evidence:* UI §7 Receive: "runs `current` at the lead, the index store and `index_check`, and the open-member guardrail (§10.2)". UI:1365 (step 9, [P-E4]). R-mr-code §4 table: PR 33 "`member`/`address` refuse a later-deposit reorder unless `--reorder-slot`".
- *Fix:* Add `hand_out` (member and index for a setup at a tip, with every guard as M0a diagnostics) to M0c or M0g, CLI `member`/`address` rebuilt on it. Done-when: golden-corpus byte-identical for `member`/`address`, plus tests for the open-member, clamped-lock and PR 33 refusals. Edges M0c/M0g → A2, A9.

**I-5. The printed grouping on public plates has no Rust-first owner, and F6 puts the whole M lane on the fork's long pole.**
- *Location:* P§5 F6 ("Depends: M0g. Done when: group-numbering vectors that the step-7 spot-check (A9) uses"); A9 ("random groups named as on the steel (F6)"; Depends M0c, M0g, A7, A2); Lane F rule ("Each feature lands first in Rust with vectors"); P§6 long poles.
- *Problem:*
  - (a) The spot-check names "group 7, characters 1 to 4" in the plate's printed grouping (UI §8 step 7). That grouping is a contract between the steel (Go fork) and the online prompt (Rust). The plan makes F6 produce the vectors and A9 consume them, with no F6 → A9 edge. This inverts the Rust-first rule and leaves undefined: group size, numbering origin, which characters count as "the data part", grouping across chunks of a chunked card, and mk1 versus mr1. A mismatch makes the check outside the image ask for the wrong characters. That check is the one control against a bad Sitting image (UI §10.1).
  - (b) Sequencing. F6 depends on M0g, so F9 (F1 to F7) waits on M-1 → M0-pre → M0a → M0b (with A9a) → M0c → M0g. The real critical path is therefore M-1 → M0-pre → M0a → M0b → M0c → M0g → F6 → F9 (+E4) → S3 → S4 → S5 → R2 → R3 → R4. That is longer than either pole P§6 lists, and P§6 implies the fork lane can start at once apart from E1.
- *Evidence:* UI §14 item 8 "public plates printed in numbered, countable groups, so the step-7 spot-check can name 'group 7' on the steel"; R-engrave-fork §3 "the codex32 string plate groups in 10s, unnumbered"; R-mr-code §5 item 7 (`chunked::encode_card_strings` already exists in codec).
- *Fix:* Define the printed grouping in Rust: a function in A7 (`refugium-codes`) or an early M0 piece over the existing `chunked` module, depending only on M-1, with JSON vectors. Make it the input to both A9 and F6 (edges → A9, → F6). Drop F6's dependency on the full M0g. Restate P§6's critical path.

**I-6. U0 (guide content and fact review) is a dead end, so a release can ship without reviewed safety texts.**
- *Location:* P§5 U0 ("Depends: H0"); P§6 (no row lists U0 as a dependency); R1 (`U1 to U6, A0`); R2.
- *Problem:* U0 owns the condemned and retired texts, "never Import Codex32", the Coldcard and Jade menu paths, USB-off steps, stick-writing commands and the accessibility statement, each checked against authoritative sources (CLAUDE.md's external-facts rule). U1–U6, R1 and R2 do not depend on it, so screens render without these texts and the release gate does not check the fact review.
- *Evidence:* P§6 edge table; P§5 U0 Done-when "the fact review is at 0 Critical / 0 Important".
- *Fix:* Add U0 → U3, U4, U5, U6 and U0 → R2. R1's exit re-runs U0's verbatim-string test. Risk 10 (firmware drift) triggers a U0 fact re-check together with A3's transcripts.

**I-7. A3's exit rests on transcripts that H0 is not planned to record, and recording them needs A3's own transport.**
- *Location:* P§5 A3 ("mock device replaying recorded Coldcard and Jade transcripts (recorded in H0)"; Depends M0b, H0); H0 (Delivers: "a table"; Depends: M-1).
- *Problem:* H0's Delivers omits the transcripts, and nothing in H0 can capture them. A recorder is a USB/HID/serial proxy around `async-hwi`, i.e. A3's transport. So H0 needs A3's code, while A3 needs H0's output: a hidden cycle. As written, A3 (Risk set: keys) has no testable exit.
- *Fix:* Split A3:
  - **A3a**: `async-hwi` transport and a transcript recorder. Depends A0. Exit: records and replays a simulator or loopback session.
  - **H0**: records the transcripts with A3a; they appear in H0's Delivers.
  - **A3b**: the logic (registration, naming, signing by name, Jade limits, load schedule, firmware read). Depends M0b, H0. Exit as A3's today.

  Re-record at each firmware bump (risk 10).

### Minor

**M-1. Edge-table gaps (P§6).** Missing edges:
- M0f → A10 (the writer and reader refuse secret-shaped fields);
- M0f → A11 (the "no printed page carries a secret-shaped string" test);
- H0 → S2 (write-protect stick list);
- A0 → E1 (E1's exit uses A0's one-copy CI check);
- M0e (or fallback) → A10 (it carries the hot child's public record);
- U0, A5, A8 and A11 → U3 (hot-seed field, BOOTSEL warning, kit sheets at steps 5 and 6);
- S2–S6 → U4;
- A1, A2 and A4 → U2.

The U row "G, and the lane-A models each renders" should become one row per screen phase, so it can be checked (R0-B I-1(g) and N-3). The R1 row omits "§9 item 4", which R1's Depends line states.

**M-2. Two loose cycles.**
- **E3a ↔ S1.** E3a "Uses the pinned picotool (S1)" with Depends: none, while S1 picks 2.3.1 "or 2.2.0-a4 if E3a finds 2.3.1's field names … differ". Pin picotool in A0's flake (or in E3a itself), let E3a validate it, and let S1 consume it. Add the edge.
- **A9a ↔ M0b.** A9a's exit, "a test fails on a new field without a row", needs a typed draft to enumerate, but before M0b `CreateArgs` exists only inside the `mr-cli` binary crate, which cannot be linked. Either run the test in mnemonic-refugium against `CreateArgs` (clap derive), or move the guard into M0b's exit as "the library's draft type has one A9a row per field".

**M-3. Done-when gaps.**
- E4, G and R4 have none, although the §10 fold claims "Every phase has Done when". E4 also delivers tooling (`copy-signature`, release procedure) duplicated in F9: move the tooling to F9 and give E4 "decision recorded, cards answered".
- M0b names no test for `mint_mk1` (strings equal `mk encode` of the printed commands on the M15 vectors) or `export_descriptors` (split by chain; imports on Core 26.0).
- M0c names no test for `verify_plate` or the structured checklist items.
- A1 does not test the remote node: SOCKS5 or SSH-forwarded port, the acknowledgement, and the stored password inside the encrypted file.
- A3 does not test the load schedule: plate-only rule, refusal below a quorum, master-before-temporary ordering.

**M-4. The board table (P§7) is inconsistent.**
- (a) R3 is to use #3, which "stays with no further OTP write". A board that takes a seed must pass the image check, which demands `DISABLE_OTP_BOOT`, so R3 on #3 requires provisioning writes. #2 is already provisioned and has held only public M15 seeds. Use #2 for R3, or say #3 will be provisioned under go-ahead.
- (b) E3b's go-ahead lists "key burn", but #1–#3 already carry `846aa289…` in slot 1 (UI §4.4 step 3).
- (c) E3b would burn `KEY_INVALID` on #1. That permanently rules out key rotation on that board, which conflicts with keeping #1 useful if E4 later rotates. Make `KEY_INVALID` on real boards a separate §9 decision; the default is a Pico 2 only.
- (d) #1 carries both H0 and E3b. State that H0 finishes first, because E3b changes #1's boot behaviour.

**M-5. A9's gate list misses three gates outside §8.1, and the image-check failure channel is undefined.**
- Missing gates:
  - plate result codes accepted only after the "SeedHammer powered off" tick (UI §4.6.2, §4.6.3 item 9);
  - compromise step (0): Receive and "Move the excess" refused on every compromised setup (UI §7);
  - D-2's "seed left in Seed Vault".
- S4 hands "the outcome of each row … to A9's registry and exposure ledger", but sittings return only typed codes and fixed-menu picks (UI §4.6.2), and A7 defines only pass codes.
- *Fix:* Add the three gates to A9. Define the image-check failure picks as a fixed menu whose row ids are shared vectors in A7, used by both S4 (it displays the id) and A9 (it maps the pick to exposure). Add a test that the two row sets are equal.

**M-6. The hot-seed field's online mr logic has no library call.** The field names "use index <i>" above mr's floor, computed from every card in the bundle and every retired child. It checks the typed child's letter and refuses indexes ≥ 16 with mr's text (UI §4.6.4). That is `history::floors` and the letter rules, run online. M0d is "Sittings only", M0e waits on the spec, and U3 must not compute it. Name it, e.g. `hot_index_for(bundle, retired)` in M0b, or in M0e with the fallback, with tests on the M15 bundle.

**M-7. "A new setup from the existing bundle" (UI §12) has no model.** Per seed: export from its signer, load a plate-only seed from its plate, ask an heir's sitting for a key record, or make a new heir seed. Also the shared-child rules for a later setup, and step 5 showing only new plates. U6 would hold these rules. Put them in A9 (or an A9 sibling) with tests over a two-setup M15 bundle.

**M-8. App-added kit-note lines and the stick-route record have no owner.**
- The kit notes must name the Sitting image's hash and where a copy is kept (UI §4.6.2), the accepted-risk tick when the stick was written on the online computer, an engraver kept after a failed overwrite (step 6), and the waypoint signer (§7). These are not mr1 texts, so `build_kits` will not produce them.
- The step-1 route choice and its recorded tick also need a model (A5 field plus A9 state).
- Name the lines in A11 with a test per line, and keep them apart from mr's fixed texts.

**M-9. The secret widget [P-E8] and the rest of §10.1 are untested.**
- Add a U1 test that typed secret text never enters a toolkit string, that it lives in A5's locked arena, and that it is zeroed on drop (inspect the arena after drop).
- Add a per-OS assertion that the capture-exclusion call was made, plus a screenshot check of the "what holds on this system" text.
- Add a test that secret fields set the IME and spellcheck hints.

**M-10. The tip-anchor refresh is a cross-repo item without an id.** The anchors live in mr-codec (`tip::check_tip`, FOLLOWUP `mr-tip-anchor-refresh` in mnemonic-refugium; R-mr-code §5 item 6). P§4's ask list has no id for it, and R1's exit does not check that the shipped anchor is recent. Add `mr-gui-tip-anchor-refresh` and a check in R1's Done-when (anchor height within N blocks of the release tip).

**M-11. Spec and §3a leftovers.**
- Draft 18 still says "(Mainnet is blocked until Q35 anyway.)" at UI:584. [P-E1] retired that gate, so the fold of [P-E1] is incomplete (R-mr-code §4 stale item 2 named this line).
- UI §4.4 provisioning step 2 and the image check's map ("the top sector as the plan confirms") could now cite §3a.
- §3a does not cover R-engrave-fork §5 item 4: picotool ignores the RP2350-E10 absolute block at `0x10ffff00` (*inferred*; "confirm on hardware with `save -a`"). The expected flash map needs this. Add a §3a row owned by E3a.

**M-12. The Go-port FOLLOWUPS are not tied to F1.** R-mr-code §5 item 14 names `mr-bip93-length-accounting-go-port` and `mr-network-mainnet-alias` (the Go port) as open v0.1 items. F1's exit (mr1 vectors in the emulator) should name them, or say why they do not apply after PR 35.

**M-13. Risks: Brian's bench time is a single point of failure.** H0, E3b, S4's real-board run, R2's hands-on steps, R3, E4 and twelve §9 decisions all need Brian, and several sit on the critical path (I-5). P§8 has no risk for this and no order for asking. Add a risk and batch the decision cards by the date each blocks.

### Nit

- **N-1.** M0b's exit tests "a refusal without a network", but M0b makes the network "a required typed argument … never an `Option`". At the library level that call cannot be written. Say "the CLI adapter maps a missing `--network` to mainnet, as mr1 PR 35 says, and the library has no network-less entry point (compile-fail test)".
- **N-2.** R0-B's trace summary said 105 rows (37/55/13). It has 108 (37/58/13).
- **N-3.** The phase is called "R1. Release builds" and the review round is also "R1", which makes P§3 ("fold check … in round R1") ambiguous. Call the rounds "plan round 1".

---

## 4. Sequencing summary

- **Cycles:** none hard. Three loose cycles: E3a ↔ S1 (picotool pin), A9a ↔ M0b (flag-table test) and H0 ↔ A3 (transcript recorder) (M-2, I-7).
- **Edge table against Depends lines:** every phase's Depends line appears in P§6, except the R1 row, which omits §9 item 4. The table is still incomplete against what the phases use: the edges in M-1, R2's in I-1, U0's in I-6, and I-5's grouping edge.
- **Wrongly behind G:** nothing. U0, A9, A10 and A11 are now before G, which R0-B asked for. The secret widget correctly stays in U1.
- **Long poles:** P§6 lists (1) the fork chain and (2) the M chain → A9 → U3. They join through F6 (I-5), so the critical path is M-1 → M0-pre → M0a → M0b → M0c → M0g → F6 → F9 (E4 gate) → S3 → S4 → S5 → R2 → R3 → R4. R2 also needs R1 ← U1–U6 ← G. Moving the plate-grouping contract out of M0g shortens this by four M phases.
- **Start at once (P§6):** correct for M-1, E2, E3a, A0, A7, F5, F7. A9a can also start at once after M-1. A3a (I-7) and A5 and A8 can start as soon as A0 exists.

## 5. Testability and irreversible steps

- Every phase except E4, G and R4 has a Done-when. The weak ones are A0's D13 test (I-3) and A3, whose transcripts have no source (I-7).
- OTP writes: E3b and S4 name the CHIPID and each step. R2 and R3 have a go-ahead. The board table has the contradictions in M-4. Pico 2 burns are consumables by §9 item 5.
- Mainnet funds: R3 is gated (seed provenance, maximum, sweep). A4 and A2 use regtest. H0 uses signet. Correct.
- Publication: R4 is gated. F9 and S3 are not, and neither is signing under the fork key (I-2).

## 6. Risks and decisions

P§8 and P§9 now carry every risk and decision R0-B listed. Still missing:

- Risk: Brian's bench time on the critical path (M-13).
- Decision: `KEY_INVALID` on real test boards (M-4c).
- Decision: go-aheads for F9 signing and S3 publication (I-2).

D13's mechanism is an author decision in A0. That is acceptable, once I-3 moves it to the crate that owns the calls.

---

## 7. Totals

| Severity | Count |
|---|---|
| Critical | 0 |
| Important | 7 |
| Minor | 13 |
| Nit | 3 |

R0-B fold check: 32 findings; 24 closed; 8 partly closed or not closed (I-1, I-5, I-10,
I-11, I-12, M-3, N-3, and C-2's F6 edge). Four of these carry forward as Important
findings I-1, I-3, I-5 and I-6; I-2, I-4 and I-7 are new.

Coverage trace: 121 rows (R0-B's 108 plus 13 for draft 18); 100 C, 21 P, 0 U.
