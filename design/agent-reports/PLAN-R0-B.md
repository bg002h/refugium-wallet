# PLAN-R0-B: coverage, sequencing, testability

Review of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (draft 1, commit 117abda) against
`design/SPEC_ui_refugium_wallet.md` (draft 17, d2cd925) and the recon in
`/mnt/project-files/ui-brainstorm/plan-recon/` (R-mr-code, R-engrave-fork, R-app-infra).
Lens B: coverage, sequencing, testability, risks and decisions. Read-only; no repo file
was changed.

Line references: "P§" is the plan section, "UI §" the spec section.

---

## 1. Coverage trace

Status: **C** = a named phase builds it and its exit tests it; **P** = partly covered (it
falls inside a phase's scope, but nothing names it or tests it); **U** = no phase
covers it.

### 1.1 Product decisions (UI §2)

| Req | Phase(s) | Status | Note |
|---|---|---|---|
| D1 desktop, 3 OS | A0, R1 | C | |
| D2 reproducible builds | A0 (headless), S1 (ISO), R1, G | C | The GUI's reproducibility is still unproven (G, P§8 risk 7). |
| D3 Linux packaging (*pending*) | R1 | P | R1 assumes the recommendation. D3 is still *pending* with Brian and is missing from P§9. |
| D5 no users until v1.0.1 | R3 | P | No phase or gate for "publish v1.0.1" (see I-12). |
| D6 Guided/Advanced/Manual in every flow | U3 | P | Manual mode (own template, library admission) is not named. There is no policy for the ~23 mr override flags the spec does not name (R-mr-code §5 item 10). See I-9. |
| D7 dashboard | A2, U2 | C | |
| D8 naming `mr-gui` | A0 | C | |
| D9 / §5.4 epochs: Origin, Roman numerals, "(mr epoch n)", Arabic above XXXIX, accessible names | U2 | P | No model or test names it. Numeral mapping is pure logic and belongs in A2 with unit tests. |
| D10 dark theme | U1 | C | |
| D11 sealed heirs by default | M0c (`build_kits`), U3 step 5 | C | |
| D12 Arabic step numbers | U3 | P | |
| D13 no cold seed, passphrase or ms1 on the online computer | M0f (matcher), U1 | P | No phase decides how the online binary is kept from running the sitting-only calls (`seat_records`, `verify_set` with seeds, `hot_child`). One `mr-gui` with a "sitting mode" (S1) is planned, but nothing says whether the release binary carries that mode or how D13 is tested end to end. See I-10. |
| D14 SeedHammer is the sitting; offline fallback | F2–F5, S6 | C | |
| D15 24 words; 12 only by Advanced override | M0b, M0d | P | Neither the plan nor any exit names it. Does the fork refuse a 12-word seed the plan did not allow (F3)? |
| D16 USB data from the offline computer, systemwide container, cleartext then wipe | E1, A6, S5 | C | |
| D17 separate offline computer | S1/S2 guide text | P | Guide text has no owner (I-11). |

### 1.2 Architecture (UI §4.1–4.3)

| Req | Phase(s) | Status | Note |
|---|---|---|---|
| Library boundary: no shell-out, no re-implementation | M0a–f | C | |
| `create_plan` (collect mode, signer warnings) | M0a, M0b | C | |
| `build_kits` | M0c (existing) | C | |
| `closing_checklist` structured | M0c | C | |
| `verify_set`, `verify_plate` | M0c | C | |
| `plates_to_destroy` + seeds needing new export | M0c | C | Exit: "every UI §8.2 change kind". Good. |
| `current`, `index_check`, `letter_check` | M0c | C | |
| `seat_records` | M0d | P | M0d has **no Done-when** (I-5). |
| `hot_child` (parentage, `--hot-on` preconditions) | M0d | P | Same as above. |
| `verify_set` with seeds and passphrases | M0d | P | Same as above. It may need an mr1 spec ruling first (R-mr-code §3 item 11), which the plan does not list as a dependency. |
| `create` from public records | M0e | P | No exit. M0e feeds nothing in the P§6 graph (I-3). |
| mk1 minting, watch descriptors | M0b (`mint_mk1`, `export_descriptors`) | C | |
| BIP 388 policy text and `member --as policy` (`sc:`) | — | U | R-mr-code §5 item 5. Step 8 and the open holders' `sc:` need it (UI §4.6.5). |
| Chunked cards (N strings per card) | — | U | R-mr-code §5 item 7. It affects A6 (manifest), F6 (grouping), U3 steps 6–7 and the spot-check. |
| `repair` for typed strings / counting differing characters | — | U | R-mr-code §5 item 8. Step 7 counts differing characters. |
| Tip anchor ("this app's tip anchor is old") and the anchor refresh before release | A1 (partly) | P | `mr-tip-anchor-refresh` is a release blocker. It is not in R1. |
| Seat numbering mapping (`@j`) | — | U | R-mr-code §5 item 11. |
| App crates: RPC, PSBT, signer transport, `registration_name`, load schedule, manifest, writer, index store, local state | A1, A4, A3, A3, A3, A6, S5, A2, A5 | C | |
| App crate: calendar and print export | U5 | P | The spec lists these as GUI-free app crates (UI §4.1). The plan puts them behind G with no unit exit. §11 event-field rules (no amounts, no "bitcoin") are pure and testable now. |
| §4.2 one network per profile, network band, units | A5, U1 | P | |
| §4.2 Core RPC: cookie, 127.0.0.1, ≥ 26.0 refusal | A1 | C | The exit tests only Core 31.1. The refusal needs a test against Core 25.x, and the minimum against 26.0. |
| §4.2 remote node over Tor/SSH with acknowledgement; stored RPC password | — | U | A1 covers cookie on 127.0.0.1 only. The compromise flow relies on a temporary remote node (UI §7). |
| §4.2 watch wallet: neutral name, 0..999, unencrypted-wallet notice, progress | A1 | P | |
| §4.2 nine node states | A1 ("tip and sync state") | P | Pruned below birth, wallets disabled, rescan progress and old tip anchor are not named in the exit. |
| §4.2 no node: estimated dates, never amounts | A2, U2 | P | |
| §4.3 Coldcard EDGE, Testnet Mode, Jade limits (wsh only, 16 registrations, 15 keys, 511 chars, depth 12) | A3 | P | Only the simulator exit; Jade limits are not named. |
| §4.3 signing by name, one PSBT per member | A3, A4 | C | |
| §4.3 registration by microSD / Virtual Disk file, delete-file prompt, QR-import name | A3 | P | A3 names USB registration only. |
| §4.3 address view at an index ("the plan confirms the Edge miniscript explorer's route") | A3, R2 | P | Pushed to R2, the last phase (I-7). |
| §4.3 Jade PIN server gate | A3 (feature-gated), P§9.3 | C | |

### 1.3 SeedHammer and sittings (UI §4.4, §4.6)

| Req | Phase(s) | Status | Note |
|---|---|---|---|
| Never connected to the online computer; BOOTSEL watcher `2e8a:000f` | A8 | C | Also watch RP2040 `0003` and the fork's runtime id (R-app-infra §4). |
| Holder on own SeedHammer: CHIPID report verified, printed holder plan, holder id + seat in codes, no session number, holder guide order | — | U | See I-8. |
| Engraver custody rule; **retired** vs **condemned** states and texts; "ms1 plates wait for a newly provisioned SeedHammer"; condemned on rogue key, OTP mismatch or substituted plate | — | **U** | See C-1. The word "condemned" does not appear in the plan. |
| Expected OTP state (slots, `KEY_VALID`, `DISABLE_OTP_BOOT` ×3, page locks, `KEY_INVALID` Advanced, unreadable row = mismatch) | E3, S4 | C | Raw-row reads of all three copies (R-engrave-fork §2: picotool's majority vote masks unequal copies) are not named. |
| Provisioning order 1–6, refusal texts, failure rows | S4 | C | |
| Whole-flash erase, top sector ("the plan confirms") | S4 | P | The recon answers it (the default erases the top sector). The plan does not record a decision (I-7). |
| Button wiring test; whether the case must be opened ("the plan states before Create ships") | — | U | I-7. |
| Image check: one session, custody, button entry, plan id + session, CHIPID with check characters, `picotool verify`, expected flash map, no `MNEMSYSW` before a secret session | S4, F2, A7 | C | |
| Image-check failure rows: benign images (official by signature, listed earlier fork releases, interrupted install), custody question, **rogue key decides exposure**, exposure → remake if unfunded / move if funded | S4 ("every failure row") | P | The outcome has to reach the online app (seeds marked exposed, remake or move). No model or phase owns it (C-1). |
| Session number per Start/Resume; lost or refused code texts | A2/U3 | P | |
| Payload manifest: order, cut at card boundaries, never split a card, 255 cap, digest from packed blob | A6 | C | |
| Each cycle: custody check without a code, BOOTSEL write, PD, digest compare, wipe | S5 | P | S5's exit omits the "check without a code" precondition. |
| Wipe payload; region overwrite failure → custody tick | S5, U3 | P | |
| Writer: bundled picotool | S1 (2.3.1) | P | The me runbook was verified on picotool 2.2.0. 2.3.1's OTP field names are unverified. |
| Read-back typed; QR on plates; ms1 + Standard SeedQR | F4, F5 | C | The mr1 card's own QR is not named under F1. |
| Blocker: mr1 port before step 6 | F1 | P | F1 is absent from the P§6 graph (C-2). |
| §4.6.1 hot child on the first setup only; refuse a second child; hot seat rules | M0b, M0e, U3 | P | |
| §4.6.1 "no other field takes a seed" (6+ words, `ms1`, clears clipboard) | M0f, U1 | P | U1 names only the secret-field widget, not the guard on ordinary fields. |
| §4.6.1 letters typed against exports; reused seed matched by fingerprint | U3 | P | Logic with no model phase. |
| §4.6.2 Sitting image, separate computer, BIOS/UEFI, T2 / Secure Boot (errata 9, 10) | S1 | C | |
| §4.6.2 getting the stick: three routes, accepted-risk tick recorded, hash of the first N bytes, per-OS command or **small verifier** | U3, S3 | P | The "small verifier" has no phase. |
| §4.6.2 later releases checked offline; signed manifest outside the hashed bytes | S3 | C | S3 has no Done-when (I-5). |
| §4.6.2 security contact named in release notes | — | U | UI §4.4 rogue-key row. Needs Brian (§4 below). |
| §4.6.2 "What you will need" card, incl. time estimates from the library's plan (typing, engraving hours, cycles) | U3 | P | Nothing computes the estimates. |
| §4.6.2 network refusal (no override, blanks secrets, re-check while running) | S2 (+ errata 11) | P | S2 has no Done-when. The rule is a no-override safety check that fixture tests can cover. |
| §4.6.2 where secrets are shown; power-off rule; secrets in memory only | S2, F, U3 | P | |
| §4.6.2 channels: plan stick format (plan id, draft revision, CHIPID, manifest, device records, hot child record); refuse another plan; read-only mount by name; sitting drive | S2 | P | **No phase defines the plan-stick file format or writes it from the online app** (I-6). |
| §4.6.2 write-protect sticks "from the models the plan has tested" | — | U | Advanced only. I-7. |
| §4.6.2 result codes: plate, closing run, holder run, image check | A7 | C | Holder variants are not named (I-8). |
| §4.6.2 check sheet content | A7, U3 | P | |
| §4.6.3 item 1: **Coldcard entropy advisory**, firmware floor read over USB before any seed, "yes" and "I don't know" refused | — | **U** | Neither A3 nor U3 mentions it. C-1. |
| §4.6.3 item 2: holders first, letter conflicts, engrave-at-creator's-sitting | U3 | P | Logic with no model phase. |
| §4.6.3 item 3: seeds not seats, same-seed guardrail, Guided refuses one seed across two holders' roles | M0b, U3 | P | The Guided-only refusal is app logic, not mr's. It needs a home in lane A. |
| §4.6.3 item 4: words phase, Coldcard USB data off ("the plan confirms it on hardware"), 24 words, non-English refused, letter check, clash remake, "letters free N of 16" | F3, U3 | P | The USB-off hardware confirmation has no owner (I-7). The non-English refusal is not named. |
| §4.6.3 items 5–6: export phase, device slots, load schedule, Seed Vault off / Advanced tick | A3, U3 | P | |
| §4.6.3 items 7–9: set check, engrave, typed read-back, codes after power-off | F3, F4, F5, U3 | C | |
| §4.6.3 resume, voiding remade seeds' keys | U3 | P | |
| "Never Import Codex32" kit-note line | mr1 thread (§14.13) | P | No cross-repo tracking entry in the plan. |
| §4.6.4 hot seed: parent rules, BIP-85 menus, hot-seed field (paste refused, index floor), parentage in the closing sitting | M0b, M0d, M0e, S6, U3 | P | |
| §4.6.5 closing sitting: inputs, resumable sessions, runs, seat-key lines typed from the printed sheet, holders' runs, check sheet | M0c, M0d, S6 | P | S6 has no Done-when. |
| §4.6.6 other sittings: load from plate, plate re-check, policy, spending-line, address-check, restore spending wallet | S6, A7 | P | |

### 1.4 Screens, flows, safety (UI §5–§12)

| Req | Phase(s) | Status | Note |
|---|---|---|---|
| §5.1–5.3 tokens, type, motifs | U1 | C | Screenshot checks against the tokens. |
| §5.5 accessibility: 4.5:1 / 3:1, 44 px targets, keyboard, focus ring, screen-reader names; Orca in the Sitting image | U1, S1 | P | **No exit tests accessibility.** U's exit is behaviour tests plus screenshots. Contrast, target size, keyboard-only traversal and the AT-SPI tree are mechanically testable (I-13). |
| §6 navigation, start screen | U1 | C | |
| §7 D-1 … D-5, ceiling, lead time, Receive gates, open-member guardrail | A2, U2 | P | Epoch status tags (Refresh soon / Move soon / Open) are not named in the A2 exit. |
| §7 send from the spending wallet (RBF, fee bump, fresh change) | A4, U2 | C | |
| §7 compromise flow (0)–(4): scope, race, library-filtered destinations, waypoint watch | U6 | **P (no model)** | No lane-A or M0 phase supplies the logic. "The library filters these" is not in M0's list. I-4. |
| §8 step 7 **spot-check**: random groups, re-read, more groups, full typed plate, count differences, one difference = misengraving once, more or a second = condemned plus remake every seed | U3 (implicit) | **P (no model)** | C-1. |
| §8 step 7 Advanced SeedQR on a Coldcard Q ("the plan confirms") | — | U | I-7. |
| §8.1 gating rules (all) | U3 | **P (no model)** | C-1: gates are logic, but they are planned only inside a screen phase after G. |
| §8.2 draft/live, edit with `plates_to_destroy`, retire, resume, abandon list | M0c, U3 | P | The state machine has no model phase. |
| §9 heir modes | M0c, M0d | C | |
| §10.1 zeroizing locked buffers, core dumps off | A5 | C | |
| §10.1 capture exclusion, a11y exclusion for secret widgets, spellcheck/IME off | U1 | P | |
| §10.2 guardrails with mr texts, no override where mr has none | M0b, U3 | C | |
| §10.3 encrypted file, backup exclusion checked at start | A5 | C | |
| §10.3 "the plan sets the KDF parameters, the passphrase strength floor and the auto-lock timeout" | — | U | The plan does not set them. I-7. |
| §10.4 printed pages carry no names or secrets; print-spool warning | U5 | P | No exit. |
| §11 recovery manual, .ics, deposit-deadline prompt, deadline sheet | U5, A2 | P | |
| §12 new setup from the existing bundle (reuse, plate-only export, heir sitting returning a key record) | U3 | P | Not named. |
| §12 open a setup from its plates; ask why; route to the compromise flow | U6, A2 | P | |
| §14 items 3, 5, 7, 8, 11 prerequisites | P§9, E3, S1, M0d, M0e, F | P | Item 12 (other vendors' entropy advisories, before Jade is enabled) and item 13 are not tracked. |

**Summary of the trace:** 105 rows; 37 C, 55 P, 13 U. The U rows that carry funds or
seed safety are the Coldcard advisory, condemned or retired engravers, and holder
engraving. The P rows marked "no model" are the logic the plan places only in screen
phases.

---

## 2. Findings

### Critical

**C-1. Safety logic that decides exposure, condemnation and gating has no phase except the post-G screen phase U3, and no specific exit.**
- *Location:* P§5 Lane U (U3: "Create wizard steps 1 to 9 with every gate of §8.1 …"); Lane A; P§5 "Each screen phase builds on lane A's models, so a screen holds no logic of its own."
- *Problem:* The plan says screens hold no logic. Yet no lane-A or M0 phase models these rules, so under the plan's own principle nobody builds them:
  1. the step-7 spot-check algorithm and its verdicts;
  2. engraver state (provisioned / retired / condemned), its per-engraver misengraving count, and the "ms1 plates wait for a newly provisioned SeedHammer" gate;
  3. how image-check exposure outcomes reach the online app (seeds exposed → remake if unfunded, move if funded);
  4. the Coldcard entropy advisory (firmware floor read over USB; "yes" and "I don't know" refused), which appears nowhere in the plan;
  5. the whole §8.1 gate set and the §8.2 draft/live/abandon state machine.

  Each of these decides whether a set whose seeds may be exposed gets funded. U3's exit ("behaviour tests run headless … screenshot checks") does not name any of them, and U3 cannot start until G.
- *Evidence:* UI §8 step 7: "More than one, or a second misengraving on the same engraver, means the engraver or the Sitting image is bad … the engraver is condemned (§4.4) … and every seed of the set is remade." UI §4.4: "An engraver retired for a rogue key, an OTP mismatch or a substituted plate (step 7) is **condemned** instead … ms1 plates wait for a newly provisioned SeedHammer." UI §4.6.3 item 1: "'yes' and 'I don't know' are both refused … Step 3 reads each Coldcard's firmware version over USB before it makes a seed." UI §8.1: "There is no 'continue without verifying'."
- *Fix:* Add a lane-A phase (call it **A9, Wizard and safety model**), GUI-free and G-independent. Depends on M0c and A7. It owns the §8.1 gates as pure predicates, the §8.2 state machine and abandon list, session numbering, the engraver registry (CHIPID, state, misengraving count, custody ticks), the exposure ledger fed by image-check and spot-check outcomes, the spot-check sampler and verdict, and the Coldcard advisory rule (firmware floor table plus the three-answer question). Exit: one test per §8.1 bullet and per step-7 verdict branch, a property test that no sequence of events opens step 4/8/9 with a missing code, and the advisory refusals. Then A3 reads the firmware version and U3 only renders. Risk set.

**C-2. The fork's mr1 port (F1), its Refugium profile (F7) and a signed fork release are missing from the dependency graph, so a Sitting release can pin a fork image without them.**
- *Location:* P§6 graph (`A7 ─ F2..F5 ──┼─ S6`; `E4 ─ S3 ─ E3 ─ S4`); P§5 S3 ("the pinned fork image hash", Depends: E4); Lane F.
- *Problem:*
  - F1 (the mr1 port) is not in the graph, and nothing downstream depends on it. Without it, step 6 cannot engrave the card, so R2 cannot run.
  - F6 (numbered groups) is not in the graph either. The step-7 spot-check depends on it.
  - F7 is not in the graph. It removes the NFC `lock-boot` OTP writer and the QA command, and keeps NFC off while a secret is held.
  - No phase produces the signed fork release: building it, signing it under the E4 model, and the fork `copy-signature` tool that R-engrave-fork §4 says must be written.
  - S3 depends only on E4. So a Sitting release, and every S4 provisioning and R2 rehearsal after it, could pin and install a fork image that still has an NFC-triggered OTP writer, or none of the Refugium features.
- *Evidence:* UI §4.4 "Blocker: engraving the `mr1` card needs the `mr1` port … Until the port ships, step 6 cannot finish for the card, so Create cannot reach registration." R-engrave-fork §3: "`lock-boot` calls `Platform.LockBoot()` … writes … `AddBootKey(signKeyHash)` … A Refugium fork should remove both." R-engrave-fork §5 item 15: "me class + vectors → fork port → fork release (signed) → Sitting release pins it."
- *Fix:*
  - Add phase **F9, Fork release**. Depends on F1–F7 and E4. It delivers a signed UF2, the reproducible unsigned build, a fork `copy-signature` proof, and the hash S3 pins.
  - Add the edges E1 → F1, F1/F6/F7 → F9 → S3, F1 → S5, and F6 → spot-check (C-1's A9 and U3).
  - Give F9 a Done-when: the image hash is reproduced by a second builder plus `copy-signature`, and a test asserts that `lock-boot` and the QA command are absent from the binary.

### Important

**I-1. Missing and spurious edges in P§6.**
- *Location:* P§6.
- *Problem:*
  - (a) E1 "Depends: M-1" in P§5, but the graph shows E1 with no predecessor.
  - (b) S6 "Depends: M0d" in the text, but the M0 lane feeds only the U3/U4 bracket in the graph. S6 also needs S1/S2 (it runs in sitting mode) and has no edge from them.
  - (c) S2 uses "result codes from A7"; there is no A7 → S2 edge.
  - (d) A1 needs M0b's `export_descriptors` for `importdescriptors`. A2 and A4 need the library (members, paths, `current`, the spend paths). No M → A edges exist.
  - (e) The A lane is drawn as one chain (A0─A1─…─A8). The text gives no reason A5 waits on A4 or A8 on A5. This inflates the path.
  - (f) E3 is drawn after S3 and E4. E3's tooling and its Pico 2 rehearsal do not depend on the release model; only its real-SeedHammer step does (see I-2).
  - (g) U2 needs A1, A2 and A4, but the A lane joins only at "U3/U4".
- *Evidence:* P§5 E1 "Depends: M-1"; S6 "Depends: M0d, F2-F5"; S2 "result codes from A7".
- *Fix:* Redraw the graph from the per-phase Depends lines, and add a check (even a hand table) that every Depends line appears as an edge. Split E3 into E3a (tooling and Pico 2 rehearsal, no dependencies) and E3b (one SeedHammer, after E4 and Brian's go-ahead). Make the A lane a fan from A0.

**I-2. Irreversible OTP steps on SeedHammers are not all gated per board and per step, and the board budget is not planned against E4.**
- *Location:* P§5 S4 ("then one SeedHammer on Brian's go-ahead"); R2 ("a provisioned SeedHammer"); P§7 Hardware; P§9 item 5.
- *Problem:*
  - E3 correctly asks for "Brian's typed go-ahead naming that board's CHIPID". S4 does not name the CHIPID or the step. Its run includes the key burn, `DISABLE_OTP_BOOT` and the Advanced `KEY_INVALID`, each a separate permanent write.
  - R2 needs a provisioned SeedHammer and has no gate at all.
  - Boards #1–#3 already carry key `846aa289…` in slot 1. If E4 chooses a new fork key, the precheck ("slot 1 is empty or holds the fork's") refuses all three, and any `DISABLE_OTP_BOOT` or `KEY_INVALID` burned on them before E4 is wasted. `KEY_INVALID` on slots 2 and 3 also rules out a future key rotation on that board.
  - Only three boards exist, and nothing assigns them across E3, S4, R2 and R3, or keeps one unhardened.
- *Evidence:* Brief: "OTP burns need Brian's typed go-ahead per board". UI §4.4: "Its cost: the unit can never take a replacement fork key." UI §4.4 precheck: "slot 1 is empty or holds the fork's". R-engrave-fork §4 item 2: "Every Refugium engraver's slot 1 must trust one fork key. That is Model B."
- *Fix:*
  - Every phase that touches real OTP (E3b, S4, R2, R3) states: "Brian's typed go-ahead naming the board's CHIPID and the step: key burn, `DISABLE_OTP_BOOT` or `KEY_INVALID`".
  - No real-board OTP write before E4 is decided.
  - Add a board-allocation table to P§7.
  - Add P§9 item: "E4 outcome decides whether boards #1–#3 remain usable."
  - Say whether Pico 2 burns need a go-ahead (they are consumables; say so explicitly).

**I-3. M0e (minting from the hot child's public record) has no owner date, no exit and no downstream edge, yet the default Create journey needs it.**
- *Location:* P§5 M0e; P§6 (M0e dangles); P§4 owner "Reusing seeds across key slots".
- *Problem:* The spending wallet is on by default (UI §8 step 2 toggle; §4.6.1 "for cheap-wallet-only setups (the default) only the first setup carries `--hot-child`"). So step 4's mint, step 9's spending tick, U2's spending wallet and R2 all need M0e. M0e waits on an mr1 spec change that does not exist yet (R-mr-code §3: "No FOLLOWUP exists in the mr repo for it"). The plan does not track the cross-repo ask as a FOLLOWUPS pair, and it gives no fallback.
- *Evidence:* UI §14 item 5: "item 7 for any setup with a spending wallet". R-mr-code §3 item 7.
- *Fix:*
  - Add the edges M0e → U3 and M0e → R2.
  - Give M0e a Done-when: mint from a public record is byte-identical to the parent-seed mint on the M15 vectors, and the closing-sitting parentage check catches a wrong child.
  - Open the FOLLOWUPS pair in mnemonic-refugium now.
  - Add a P§9 decision on whether v1 can ship without the spending wallet if the spec change slips.

**I-4. The compromise flow, "Open a setup from its plates" and the Recovery-manual command pages have no model phase.**
- *Location:* P§5 U5, U6.
- *Problem:* UI §7's (0)–(4) need several pieces of logic: which setups are COMPROMISED (X fills any seat), library-filtered destinations ("the library filters these"), the waypoint watch, and the `--compromised`/`--sibling`/`--retire-child` inputs for the new set. §11 needs mr1 §7a commands "filled in for this setup". None of these is in the M0 list or lane A, so U6 and U5 would invent them, which UI §4.1 forbids.
- *Evidence:* UI §7: "never a member whose remaining paths are only an heir's or a co-signer quorum the user cannot assemble now (the library filters these)". UI §4.1: "If the GUI needs something no library has, a library grows it first."
- *Fix:* Add an M0 sub-phase (or extend M0c) for `compromise_plan` (scope, filtered destinations, labels) and `manual_commands` (the §7a commands per setup). Add A2 coverage for the waypoint watch and for rebuilding from plates (card plus mk1 → watch wallet). Give each a Done-when against the M15 vectors.

**I-5. Several Risk-set phases have no Done-when.**
- *Location:* P§5 M0d, M0e, M0f, E1, E2, E4, F1–F8 (one shared sentence), S2, S3, S6, R1, R2, R3.
- *Problem:* The brief requires a TDD-able exit for each phase. The phases above have none, and most are Risk set. M-1's "matches mr1 master" is vague: it should say "each PR's TRACE rows run by name, count quoted, vectors drift-gate green, toolkit manual chapter 45-mr updated for the new flags".
- *Fix:* Suggested exits:
  - M0d: `seat_records` and `verify_set`-with-passphrase tests per §4.1 row, including child detection and the passphrase-seed fallback.
  - S2: fixture-driven sysfs/netlink tests for every "network up" condition, including the bound-driver rule, and the blank-and-stop behaviour.
  - S3: a tampered manifest is refused, and a release not in the accepted list is refused.
  - S6: each closing run returns the A7 code the online app recomputes, on the M15 set.
  - F*: the named vector files each feature passes, in the emulator.
  - R2/R3: a written checklist of journeys and pass conditions (below).

**I-6. Nobody owns the online-to-offline interface (the plan-stick file).**
- *Location:* P§5 S2 ("plan sticks read-only by name"); Lane A.
- *Problem:* The plan stick must carry the plan id, the draft revision, the engraver's CHIPID, the payload manifest, the seats' device records, the hot child's public record and the public strings. The sitting must refuse "results for another plan". S2 only reads the stick. No phase defines the format, versions it, writes it from the online app, or tests the round trip.
- *Evidence:* UI §4.6.2 "Channels": "The plan carries a random plan id and the draft revision; the online app refuses results for another plan. The plan also carries the engraver's CHIPID, the payload manifest (§4.4) and the seats' device records."
- *Fix:* Add phase **A10, Plan-stick format**: a versioned, schema-tested file with a writer (online) and a reader (sitting). Exit: round-trip tests, refusal of a foreign or stale plan, and refusal of anything secret-shaped by the M0f matcher. A10 → S2, S5, S6, U3.

**I-7. The spec's "the plan confirms / states / sets" obligations are neither listed nor owned, and several are pushed to R2.**
- *Location:* P§5 A3 ("hardware checks are part of R2"); P§3 errata.
- *Problem:* The spec hands these to the plan:
  - the Edge miniscript address-explorer route (UI §4.3);
  - Coldcard USB data off without a reboot (UI §4.6.3 item 4);
  - the button-wiring test, and whether the case must be opened, "before Create ships" (UI §4.4);
  - whole-flash erase and the top sector (UI §4.4; the recon answers it, but the plan records no decision);
  - write-protect stick models tested with a raw write (UI §4.6.2);
  - the T2 Mac boot (errata 10);
  - the Advanced SeedQR fingerprint check on a Coldcard Q (UI §8 step 7);
  - KDF parameters, the passphrase strength floor and the auto-lock timeout (UI §10.3);
  - USB export at `m/270028'` on Coldcard and Jade (R-mr-code §4 item 6);
  - the 96-digit SeedQR fitting the fork's QR size cap (R-engrave-fork §5 item 10);
  - the white-label OTP rows ("or the plan decides it need not; see F7"; F7 does not decide it).

  Finding a negative answer at R2, the final rehearsal, would force redesign at the end.
- *Fix:*
  - Add phase **H0, Hardware confirmations**. Depends on nothing, uses test devices, and runs early. Its table has one row per item above, each with an owner, an outcome and the spec text it changes.
  - Settle the KDF, strength floor and auto-lock in A5's Delivers.
  - Decide the white-label rows in S4.

**I-8. Holder engraving on their own SeedHammer and holder sittings are uncovered.**
- *Location:* P§5 A7, S4, S6, U3.
- *Problem:* The spec requires:
  - the holder's CHIPID report, verified before their plan is issued;
  - a printed holder plan (public);
  - a holder image-check code over the holder id and seat number, with no session number;
  - holder run codes over the kit-sheet digest and seat number;
  - the holder's own sitting (`--seat-lines` for sealed or executor-mode heirs; a kit run plus `sc:` for open heirs and co-signers);
  - D-2's outstanding-holder item and the step-9 gate.

  A7 lists codes without the holder variants. S6 names no holder sitting. No phase prints the holder plan.
- *Evidence:* UI §4.4: "the holder reports their engraver's CHIPID … The holder's plan is a printed page (public) …"; UI §4.6.2: "A holder's run uses the kit-sheet digest and the seat number in place of the plan id and card digest"; UI §8.1: "their holder closing sitting gates step 9".
- *Fix:* Name the holder variants in A7's vectors, add the holder sitting to S6, put the holder plan page in U5/A10, and add the holder gates to A9 (C-1).

**I-9. The Advanced and Manual surface is undefined: about 23 mr override flags and Manual template entry.**
- *Location:* P§5 M0b, U3.
- *Problem:* `CreateArgs` carries flags the spec never names, among them `--accept-deadline`, `--small-delta`, `--lockup-slot`, `--far-slot`, `--open-slot`, `--accept-tip`, `--no-fingerprints`, `--round`, `--hot-cold-seed` and `--heir-holds-hot-path`. Advanced must offer, hide or refuse each, and the M0b library types must carry the ones that are offered. Manual mode needs a template-admission entry. The plan covers neither.
- *Evidence:* R-mr-code §5 item 10. UI D6: "Every flow has a guided wizard, with Advanced and Manual options." UI §10.2: "Refusals with no override in mr have none here."
- *Fix:* Before M0b's API freezes, add a flag-disposition table (offer / hide / refuse per flag, with a reason). Some entries may need Brian; list those in P§9. Make it an input to M0b.

**I-10. D13 enforcement is not designed or tested: the sitting-only calls in the online binary.**
- *Location:* P§5 S1 ("`mr-gui` in sitting mode"), A0, U4.
- *Problem:* `seat_records`, `verify_set` with seeds and `hot_child` take cold seeds and are "Sitting only". The plan does not say whether the published online binary contains sitting mode, how the mode is entered, or what test proves the online app cannot take a cold seed or ms1 string outside the hot-seed field.
- *Evidence:* UI D13: "The online app never accepts a cold seed, BIP-39 passphrase or ms1 string." UI §4.1 table: "`seat_records` | Sitting only".
- *Fix:* Decide in A0: either a cargo feature `sitting` that only the S1 build enables, or a runtime mode that requires S2's checks. Add a test that the release build has no seed-taking entry point, or refuses one. If it is a policy choice, add it to P§9.

**I-11. Guide, card and kit-text content has no owner, and its facts have no verification step.**
- *Location:* Lane U.
- *Problem:* The spec puts a large amount of user-facing guidance on the app, not the library: the shopping list with its time estimates, the Coldcard menu paths, the USB-off steps, the Seed Vault warning, the button route, the stick-writing commands per OS, "never Import Codex32", the custody and condemned texts, the BIP-85 menu paths per device, and the accessibility statement. The plan has no phase that writes this content. It also has no step that checks the external facts (device menus, firmware versions) against authoritative sources, which CLAUDE.md requires of agents handling external protocol facts.
- *Fix:* Add phase **U0, Guide content**. It can start before G (text plus a fact table with sources), with a review lens for external facts and a test that every guide string the spec quotes appears verbatim.

**I-12. The rehearsals and the release have no exits and no gates on publication or real funds.**
- *Location:* P§5 R2, R3; P§6.
- *Problem:*
  - R2 has no pass criteria. It depends only on U3/U4, but it needs U6 ("recovery from plates"), S3 (a Sitting release), F9 (C-2), M0e (I-3) and R1 (the release builds to be rehearsed).
  - R2 includes Jade, which is feature-gated until P§9 item 3.
  - R3 "small amounts" on mainnet cannot use the public M15 seeds (P§7: "never real seeds in tests"), and the plan does not say which seeds, who makes them, or how they are destroyed afterwards.
  - "Then v1.0.1" has no Brian go-ahead, though it ends D5's "no users" state.
  - "Agent-run journeys" cannot operate signers or the engraver, and the plan does not split agent steps from Brian's hands-on steps.
- *Fix:*
  - R2: Depends on R1, S3, F9, U5, U6 and M0e. Exit: a journey checklist (Create on `3of5-2heirs` and `owner-heir`, every step-7 failure branch provoked once, the image-check failure rows on a Pico 2 or emulator, Open from plates, a spending-wallet send) with recorded result codes. Jade only if P§9.3 is decided.
  - R3: Brian's typed go-ahead, the seed provenance stated, a maximum amount, and a sweep at the end.
  - Publishing v1.0.1: Brian's typed go-ahead.

**I-13. Accessibility (§5.5) has no exit test, on either computer.**
- *Location:* U1 ("accessibility tree rules"), S1, U exit.
- *Problem:* UI §5.5 requires text at 4.5:1, controls at 3:1, targets of at least 44 px, full keyboard operation with a visible focus ring, and a screen-reader name for every icon-only control. The Sitting image must carry a working screen reader, since a blind user runs every sitting except ms1 engraving there. U's exit is behaviour tests plus screenshots; S1's exit is boot and hash. R-app-infra §3.2: Orca needs Xorg or a KeyboardMonitor compositor, and some Intel Mac audio is weak.
- *Fix:*
  - U1 exit: an automated token-contrast check, a minimum-target assertion and a keyboard-traversal test per screen.
  - An AT-SPI tree dump test showing that secret widgets are absent by default.
  - S1 exit: Orca speaks a sitting screen on each target laptop, with the audio fallback noted.

**I-14. Spec errata that change safety rules ride on this plan's R0 instead of the spec's own review loop.**
- *Location:* P§3 ("Folded into the UI spec as draft 18 alongside this plan's R0 review … corrections, not new design").
- *Problem:* Several errata are design changes to a spec that closed at 0C/0I:
  - item 11 rewrites the no-override network refusal ("present with no driver bound counts as inert");
  - item 9 sets the Secure Boot route;
  - item 10 may declare T2 Macs unsupported;
  - item 12 adds a file outside the hashed bytes;
  - item 7 leaves a decision open.

  Meanwhile the plan's baseline is draft 17 while its phases implement draft 18.
- *Fix:* Fold draft 18 first, run a spec fold check (as R15/R16 did) on the safety-rule errata, then rebase P§0 on draft 18. Ask Brian to acknowledge item 11 (network rule) and item 10 (T2), because they change what the user is told.

**I-15. Cross-repo work has no owner session, and some asks are not tracked.**
- *Location:* P§4 table (E and F lanes: "cross-repo ask").
- *Problem:* The longest chain (P§6) runs through E1 → F1 → F9 and E3. Yet the E and F lanes are owned by "a cross-repo ask", not by any thread or session. Untracked asks:
  - §14 item 11 (verify with a passphrase may need an mr1 ruling);
  - §14 item 13 (kit-note wording);
  - the companion FOLLOWUPS entries in mnemonic-refugium for M0;
  - E1's new mr-codec dependency inside mnemonic-engrave, which E2 must also resolve: a third md-codec copy.
- *Fix:* Name an owning thread for E and F, or a dated handoff to the me and fork maintainers. List every cross-repo ask with its FOLLOWUPS id pair. Make E2 a dependency of E1, or state why the two copies are safe.

### Minor

- **M-1.** G's scope is unclear for S2–S6. G says "Lanes M, E, F, A and S1 do not depend on G", which leaves S2–S6 unclear. S2 contains "screens", and S1's Xorg + Orca + AccessKit choice comes from the Slint finding (a Tauri fallback changes the a11y stack). *Fix:* S1/S2/S6 logic is independent of G; screens live only in U4; S1 builds first with a placeholder binary, and its a11y stack is re-checked after G.
- **M-2.** M-1 adds flags (`--check-all-epochs`, `--reorder-slot` at hand-out) that change the CLI surface, so the toolkit manual chapter `45-mr.md` must change in lockstep. The plan states the manual rule for M0 only. Also, A-lane tests "from mr-codec vectors" should pin the post-M-1 corpus, because every vector is re-minted (270028').
- **M-3.** A1's exit tests only Core 31.1. Add Core 25.x (refused) and 26.0 (accepted). Add remote-node support over a SOCKS proxy with the acknowledgement, and the stored RPC password in the profile file.
- **M-4.** Calendar `.ics` and print/PDF export are app crates in UI §4.1, but the plan puts them behind G in U5. Move them to lane A with unit tests for the §11 field rules (no amounts, no "bitcoin", neutral title).
- **M-5.** S4 does not say that it reads raw OTP rows of all three copies instead of picotool's majority vote (R-engrave-fork §2). The plan picks picotool 2.3.1 while me's tooling was verified on 2.2.0; re-verify the field names.
- **M-6.** A8 should also watch the RP2040 BOOTSEL id `2e8a:0003` and the fork's runtime id, and say that detection is after the fact (R-app-infra §4).
- **M-7.** The "small verifier" for the stick hash (UI §4.6.2) and the time estimates on the shopping list (typing, engraving hours, cycles) have no phase.
- **M-8.** F lane "Depends: … E4 (a release to pin)": feature work in `cmd/emu` does not need E4; only F9 does. Say so, so the long pole is not blocked by a decision it does not need.
- **M-9.** §14 item 12 (Jade's own entropy advisory) must be checked before the Jade feature is enabled. Add it to A3's Jade gate.
- **M-10.** A0's toolchain line ("compatible with mr-codec's 1.85 floor … resolve the spike's 1.92 pin") depends on G. State that the GUI workspace may use a newer toolchain than mr-codec's pin, and test mr-codec under it.
- **M-11.** U1's Delivers names the secret widget but not the guard on ordinary fields (refuse and clear 6+ BIP-39 words or `ms1`, clear the clipboard after a paste), which M0f's matcher feeds.

### Nit

- **N-1.** M0b's "all 1,341 CLI tests" will change after M-1. Say "all mr-cli tests at the M-1 head".
- **N-2.** P§1 and R3 say "Then v1.0.1". Nothing says what v1.0.0 is, or whether it exists.
- **N-3.** The P§6 ASCII graph uses a bracket that joins at "U3/U4" for several lanes. A table of edges would be unambiguous.
- **N-4.** P§3 item 7's "see F7" points to a phase that does not decide the question.

---

## 3. Sequencing summary

- **No cycles** found.
- **Missing edges:** M-1 → E1; E1 → F1; F1, F6, F7 → (new) F9 → S3; F1 → S5; M0d → S6; S1/S2 → S6; A7 → S2; M0b → A1/A2/A4; M0e → U3/R2; U5/U6/R1/S3/F9 → R2; R1 → R3.
- **Spurious or over-serialised:** the A lane is one chain (should fan from A0); E3 is drawn after S3 (only its real-board step needs E4).
- **Wrongly behind G:** gate logic, the §8.2 state machine, the spot-check, the engraver registry (C-1), calendar and print export (M-4), and guide content (I-11). None is screen work.
- **No owner:** the E and F lanes and the fork release (I-15, C-2).
- **Critical path as drawn:** it understates the risk. The real long poles are E1 → F1 → F9 → S3 → S4 (cross-repo, unowned, gated on E4) and the mr1 spec change behind M0e (undated).

## 4. Risks and decisions missing from P§8 and P§9

Missing from P§8 (risks):
- the M0e spec change slipping, with no fallback;
- the hardware unknowns listed in I-7;
- the board budget, only three SeedHammers (I-2);
- async-hwi being pre-1.0 and Coldcard Edge firmware drift;
- the fork's upstream rebase drift;
- spec churn (draft 18 not yet reviewed);
- no effort estimate, and no cut-line if the fork lane runs long.

Missing from P§9 (Brian's decisions):
1. v1 without the spending wallet if the mr1 hot-child spec change slips (I-3).
2. The fate of boards #1–#3 under the E4 outcome, and which boards may be burned for E3, S4, R2 and R3 (I-2).
3. Mainnet rehearsal: seed provenance, maximum amount, and the go-ahead to publish v1.0.1 (I-12).
4. Acknowledging errata 10 (T2 unsupported) and 11 (network refusal rule) (I-14).
5. The security contact and the Sitting-release signing-key custody (minisign key holder), separate from P§9 item 4.
6. D3 packaging, still *pending*.
7. The Advanced override flags that need a policy ruling rather than an author default (I-9).
8. The D13 mechanism, if it is a policy choice: whether the online binary carries sitting mode (I-10).

---

## 5. Totals

| Severity | Count |
|---|---|
| Critical | 2 |
| Important | 15 |
| Minor | 11 |
| Nit | 4 |

Coverage trace: 105 requirement rows; 37 covered, 55 partly covered, 13 uncovered.
