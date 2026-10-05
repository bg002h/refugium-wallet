# PLAN-R3-B: coverage, sequencing, testability (round R3)

Review of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 4 (refugium-wallet main
4dbc7f7) against `design/SPEC_ui_refugium_wallet.md` draft 20 (same commit), the diff
818a4fe..4dbc7f7, and the prior lens-B report `PLAN-R2-B.md` (0C/2I/12M/2N). Lens B:
coverage, sequencing, testability, irreversible-step gating, risks and decisions.
Read-only: no repo file was changed, nothing was committed. Side reference: the mr
build tree (`mr-build`, `crates/mr-codec/src/kits.rs` `handout_consents`) for what the
creator's kit notes already print.

R1 and R2 Minors and Nits are not re-reported (separate thread) unless draft 4 made one
Critical or Important. "P§" is a plan section, "UI §" a spec section.

---

## 1. R2-B Important findings: is each fold correct and closed?

| R2-B | Fold in draft 4 | Verdict |
|---|---|---|
| I-1 no shipped Sitting release | New **S7. Sitting release v1**: S1's configuration with U4's real `mr-gui` (built with `sitting`), two builders, A0d's checks "run on its invocation", packed as S3's release file with the pinned F9 image; Depends S3, U4, A0d, F9; Irreversible (release-key signing, Brian's typed go-ahead naming the release hash); Done when two builders match, S3's refusal tests pass on it, it boots on the target laptops. R2 Depends S7 (replacing S3); R4 publishes R1's and S7's artifacts and compares both hash sets; §9 item 13 names S7 | **Closed.** The release now has a builder, a gate and a publisher, and both R2 and R4 consume it. Leftovers are Minor: S7's Done-when does not itself require A0d's checks or the kernel-config test on the shipped image, S7 is not marked Risk set, and S3 still reads as signing and publishing a (placeholder) release under the real key (M-1, M-2). |
| I-2 R1 signing ungated | R1: "**Irreversible**: signing the artifacts (detached signatures, Apple Developer ID and notarization, Windows certificate) needs Brian's typed go-ahead naming the artifact hashes"; Done-when "two builders match on every unsigned artifact"; §9 item 13 names R1 | **Closed.** Notarization (the upload to Apple) is inside the gate; reproducibility runs are on unsigned artifacts, so nothing is signed before the go-ahead. |

**Tally:** 2 of 2 R2-B Importants folded and closed.

---

## 2. Coverage

### 2.1 Draft-20 spec changes and draft-4 plan changes (new rows 128 to 140)

| # | Requirement | Phase(s) | Testing Done-when | Status |
|---|---|---|---|---|
| 128 | UI §7 Receive: refusal by kind; **short window**: run `current` at the longest lead mr allows, offer it if longer, else only the move; no "consent now" for a window | A2 Delivers (text), U2 renders | A2's Done-when tests only "a hand-out past the guard cap refused then allowed with consent" (the reorder kind). No test of the window branch; no phase computes "the longest lead mr allows" (M0c's `hand_out` returns diagnostics, not a bound) | **P** (I-1) |
| 129 | UI §7 "consent now" recorded in the setup **and** a replacement kit-note line printed ("slot s: a hand-out needs `--reorder-slot`, consented <date>") | A2 Delivers ("recorded with a kit-note line") | No phase composes or prints the line (A11 prints kit sheets but its Delivers does not name it); no test | **P** (I-1) |
| 130 | UI §12 Open from plates asks for the creator kit notes' per-row consent lines, stores them; until entered, Receive asks for them instead of refusing | A2 Delivers ("consents read back from the kit notes"), U6 renders | No parser owner for mr's `handout_consents` lines (or the app's "consented <date>" variant); no test; R2's "Open from plates on a clean computer" row does not enter consents or then Receive | **P** (I-1) |
| 131 | UI §4.4 `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE` and `FLASH_DEVINFO` hold retail values | S4 checks them "against H0's retail values" | H0 does not read them; retail-mimic prep does not write them; E3a's precheck and rehearsal profile do not list them; no provoked-mismatch row in S4's Done-when | **P** (I-2) |
| 132 | UI §4.4 every erase/read/verify by the explicit 16 MB range; a range the boot ROM refuses = unknown image, condemned | S4 Delivers | S4 Done-when: an image whose partition table denies BOOTSEL write and read on unpartitioned space and on the payload region, each condemned. The "flash bound below 16 MB" cause depends on row 131 | C |
| 133 | A0d D13 checks (feature graph both ways, rustdoc API listing, marker as secondary) | A0d | "each check runs in CI and fails on a deliberately mis-featured build" | C (M-4, M-5) |
| 134 | S7 Sitting release v1 | S7 | two builders, S3 refusals, boots on laptops | C (M-1) |
| 135 | S4 retail-mimic preparation (slot-0 production key hash, secure boot on, white-label structure, page locks, read-back) on A4-stepping Pico Plus 2 | S4 | "rehearsed end to end on a retail-mimic Pico Plus 2"; PD row on SeedHammer #2 only | C (missing FLASH_DEVINFO: I-2) |
| 136 | M0d D13 boundary by module; `hot_public_record` the one online seed call | M0d, A0d | M0d: compile-fail test outside mr's workspace; `hot_public_record` equals gated record on M15 hot child | C for the library; the online caller is unnamed (M-6) |
| 137 | E1 injected mr1 validator; me library has no `mr-codec` | E1 | vectors through both the CLI validator and an injected one; codec check shows no `mr-codec` via me | C (M-7) |
| 138 | E2 md-codec bump rule | E2, A0 | A0's codec check fails on a second md-codec copy (enforces the rule) | C |
| 139 | E3a rehearsal profile (rehearsal key in slot 0, no white-label, residuals stated) | E3a | "whole OTP sequence passes on 4 MB Pico 2 boards under the rehearsal profile" | C |
| 140 | R1 signing gate | R1, §9 item 13 | unsigned two-builder match; signatures verify | C |

### 2.2 Prior P rows

R2-B's 15 P rows are unchanged by draft 4 except row 124 (step-4 records): part (b),
consents lost on restore, now has spec text (draft 20 §12) and a plan owner (A2), but
no test, which is folded into row 130 / I-1; part (a), "checked to epoch c" carried in
the kit notes, still has no composer. Row 124 stays P. No prior P row became
Important.

**Summary:** 140 rows (R2-B's 127 plus 13): **121 C, 19 P, 0 U.** Four of the new P
rows (128 to 131) make the two Importants below.

---

## 3. Findings

### Critical

None.

### Important

**I-1. The UI-R18 fold (refusals by kind at Receive; consents restored from the kit notes) is in A2's Delivers but has no test, and two of its rules have no computing owner.**
- *Location:* P§5 A2 (Delivers vs Done-when); M0c; M0g; A11; U2; U6; R2 checklist; erratum 4; UI draft 20 §7 Receive and §12 Open from plates.
- *Problem:*
  - A2's Done-when tests one branch: "a hand-out past the guard cap refused then allowed with consent", i.e. a reorder refusal cured by consent. The **window** branch (run `current` at the longest lead mr allows; offer it only if longer than the lead used; if refused or none exists, only the move; never "consent now") has no test. "The longest lead mr allows (from the refusal, the cap line or the horizon)" is a rule the spec takes from mr, but M0c's `hand_out` returns M0a diagnostics, not a lead bound, so A2 would have to scrape it out of mr's text or re-derive it.
  - **Restore of consents**: mr already prints the per-row lines in the creator's kit notes (`kits.rs` `handout_consents`: "slot s: a hand-out needs `--lockup-slot`, …, which the card does not record" / "needs no consent"). Turning those lines (and the app's own "consented <date>" variant from "consent now") back into `--reorder-slot` / `--lockup-slot` / `--lockup-no-window` is a parser. No phase owns it (M0g's `rebuild_from_plates` returns members and watch descriptors only), and nothing tests it. A misread line either refuses every hand-out on a restored setup (safe, annoying) or passes a consent the creator never gave, handing out an address whose deposit order or lock-up window the creator did not accept: a funds rule in a Risk-set phase, untested.
  - The **"needs consents" state** (a setup opened from its plates with none entered: Receive asks for them instead of refusing) has no test, and the "consent now" **kit-note line** has no composer (A11's print scope does not name it).
  - R2 rehearses neither: its "Open from plates on a clean computer" row does not enter consents and then Receive, and no row provokes a window refusal.
- *Evidence:* A2 Done-when text (P§5); UI draft 20 §7 L1358-1374, §12 L1617-1623; M0g Delivers; mr-build `crates/mr-codec/src/kits.rs` `handout_consents`; `m13a_create_kits.rs:151`.
- *Fix:* (a) M0c's `hand_out` returns, on a window refusal, the longest lead it would accept (or "none"), with a test per outcome; (b) M0g gains `parse_consent_lines(kit_note_text) -> Consents` covering mr's line forms, with tests on the M15 kit notes and on the app's "consented <date>" line (or the app's line reuses mr's form exactly); (c) A2's Done-when adds: window refusal → longer lead offered; window refusal with no longer lead → move only, no "consent now"; restored setup without consents → "enter the consents", not a refusal; consents parsed from the M15 creator kit notes equal those recorded at create; (d) A11 composes the "consent now" kit-note line with a test; (e) R2 adds "Open from plates, enter the consent lines, Receive" and a provoked window refusal (on regtest if signet cannot reach it, as R2-B M-3 says for the guard cap).

**I-2. The new `FLASH_DEVINFO` check compares against "H0's retail values", but H0 never reads them and the retail-mimic board never writes them.**
- *Location:* P§5 H0 Delivers, E3a precheck and rehearsal profile, S4 (check and retail-mimic preparation), §3a white-label row; UI draft 20 §4.4.
- *Problem:* UI draft 20 adds `BOOT_FLAGS0.FLASH_DEVINFO_ENABLE` and the `FLASH_DEVINFO` row to the expected OTP state; S4 checks them "against H0's retail values". H0's raw read lists only `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR` and the white-label structure, and its Done-when ("every row has an outcome") would pass without these rows. The retail-mimic script writes slot 0, secure boot, the white-label structure and page locks, not `FLASH_DEVINFO`, so the rehearsal board either fails the precheck on that row or the row is skipped in rehearsal, and the check first meets a real value on SeedHammer #2 under an irreversible go-ahead. E3a's precheck list (and so E3b on #1) omits the rows. S4's Done-when names no provoked `FLASH_DEVINFO` mismatch (the spec's "flash bound below 16 MB" cause). This is a condemning check, and the spec says its values are recorded before it ships; without a recorder it either condemns good engravers or is vacuous, and recovering the value costs another bench visit on the critical path (risk 14).
- *Evidence:* H0 text ("a raw OTP read (no write) of SeedHammer #1's `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR` and white-label structure"); S4 retail-mimic list; E3a precheck list; UI draft 20 §4.4 [P-R2-A-I1].
- *Fix:* H0's raw read adds `BOOT_FLAGS0` and `FLASH_DEVINFO` (all copies) and records them per board revision in the hardware inventory; §3a's white-label row (or a new row) names them; E3a's precheck lists them (the rehearsal profile states whether it can prove them on a 4 MB board); the retail-mimic script writes H0's values; S4's Done-when adds a provoked `FLASH_DEVINFO` mismatch (smaller flash size, enable bit flipped), condemned.

### Minor

**M-1. S7's Done-when does not cover what its Delivers promises, and S7 is not Risk set.** Delivers says "A0d's checks run on its invocation", but the Done-when lists only the two-builder hash, S3's refusal tests and booting. The kernel-config test (S1) is not re-run on the shipped configuration, and Orca speaking the real U4 screens on the target laptops is not checked (R2-B M-12a's "accessibility stack re-checked after G" now has a natural owner here). S7 signs under the release key, which P§5's notation makes Risk set. *Fix:* S7 Done-when: A0d's checks pass on S7's invocation; the kernel-config test passes on the image; Orca speaks U4's screens on each target laptop; add "Risk set (irreversible)".

**M-2. S3 still reads as signing and publishing a Sitting release under the real key.** S3's Irreversible line ("signing a Sitting release with the release key and publishing it") predates S7. With S1 still a placeholder, a release signed in S3 is a validly signed placeholder image that the first-stick verifier and the offline check accept. *Fix:* S3's exit uses a test key; S3 signs and publishes nothing under the real key; S7 is the first real signing, R4 the publication.

**M-3. Two signing and burning phases do not depend on the decision that enables them.** S3 and S7 sign under "the Sitting release's minisign key", whose holder is §9 item 4, but only R1 depends on §9 item 4. S4's retail-mimic burns rest on §9 item 5's *default*, but S4 does not depend on it (extends R2-B M-6, now that draft 4 widened item 5). *Fix:* S7 (and S3 if it keeps any real signing) Depends §9 item 4; S4 Depends §9 item 5.

**M-4. A0d's Sitting-build checks need a Sitting build invocation that A0d does not depend on.** The feature graph "off in the Sitting build", and the marker "present in the Sitting build", run "on the exact release invocations"; the Sitting invocation is S1's Nix image, and A0d depends only on A0 and M0d, while S1 says it is built with `sitting` "from A0d on" (a soft edge not in §6). No cycle either way. *Fix:* A0d Depends S1 (S1 does not depend on A0d), or A0d defines the Sitting invocation itself and S1 adopts it.

**M-5. A0d's rustdoc listing can find `Seed` and `SeedSet` by type but not "a passphrase or an ms1 string".** Both are plain strings in today's API, so a type-based listing cannot tell them from any other `&str` argument; the check passes whatever the API does. *Fix:* M0d gives them newtypes (`Passphrase`, `Ms1Str`) defined under `sitting`, so A0d's listing can name them; or narrow A0d's claim to the types it can see.

**M-6. `hot_public_record` has no named online caller.** M0d makes it the one online seed call, but no A or U phase names where it is used (the hot child typed at step 3 or again at step 7, "type the hot child again", the spending wallet's records), and nothing tests that the online app's hot-seed path goes through it rather than another route. *Fix:* A9 (hot-child rules) and A5 (hot-seed buffer) name it as their only seed call, with a test.

**M-7. The injected mr1 validator has no refusal test on the app side, and no risk entry.** E1 tests vectors through an injected validator in me. Nothing tests that the app's injection refuses a malformed mr1 string (A6 tests against me's container vectors, which are valid), and me's API could admit a string if a caller injects a permissive validator. *Fix:* me's library requires the validator (no default); A6 adds a malformed-mr1 refusal through the app's injection; §8 risk 3 notes that admission now depends on the caller's validator.

**M-8. Risks lag the new items.** §8 does not name the retail-mimic's residuals (factory rows not recorded, the PD row proved only on #2) or the supply of A4-stepping Pico Plus 2 boards; risk 12 still says "the UI spec is at draft 19". *Fix:* add one risk line for the retail mimic (residuals and supply) and update risk 12.

### Nit

- **N-1.** §6 long pole (1) still ends "S5 → U4 → R1 → R2"; S7 now sits on it (U4 → S7 → R2 and R4), in parallel with R1.
- **N-2.** S7 is placed between S4 and S5 in §5; it reads more easily after S6 as the lane's last phase.

---

## 4. Sequencing

- **Edge table against Depends lines:** checked row by row, 52 rows. A0d (A0, M0d), S7 (S3, U4, A0d, F9), R1 (adds A0d), R2 (S7 in place of S3), R4 (R3, S7, Brian), E3a (—), H0 (M-1, A3a) and E1 (M-1, E2) all match their text. S1's "from A0d on" is a soft edge outside the table (M-4). H0's "Brian" is still absent from its row (R2-B N-1, unchanged).
- **Cycles:** none. S7 → R2/R4 only; U4 does not depend on S7; A0d does not depend on S1, and S1 does not depend on A0d.
- **Upstream of R4:** every phase except F8. New: A0d → R1, S7 → R4; S7 → R2 → R3 → R4 and S7 → R4 directly.
- **Wrongly behind G:** nothing. S7 waits on G through U4, which is inherent (the shipped Sitting carries the real screens). A0d, E1, E2, E3a and the retail mimic (in S4) are not behind G.
- **Long poles:** unchanged in substance. The fork pole gains S7 after U4, in parallel with R1 (N-1). I-2's fix adds rows to H0's existing bench visit, not a new visit, if made before H0 runs.

## 5. Irreversible steps

- **OTP writes:** E3b (#1) and S4 (#2) under typed go-aheads naming CHIPID and each step; R2 and R3 by the board table. The retail mimic's burns are on consumables under §9 item 5's default (S4 does not depend on it: M-3).
- **Signing:** F9 (fork key), S3 and S7 (release key), R1 (release identities, notarization) are each gated and listed in §9 item 13. S3's gate covers a signing that should no longer happen (M-2).
- **Publication:** R4, gated, publishing R1's and S7's artifacts; Done-when compares both hash sets.
- **Mainnet funds:** R3, gated.

## 6. Risks and decisions for the new items

- §9 item 5 widened for the retail mimic; item 13 lists S7 and R1. Good.
- Missing: the minisign key holder (§9 item 4) as an S7 dependency (M-3); risk lines for the retail mimic, the injected validator and the draft number (M-7, M-8); `FLASH_DEVINFO` in §3a (I-2).

---

**Totals: Critical 0 · Important 2 · Minor 8 · Nit 2.** Trace: 140 rows, 121 C / 19 P / 0 U.
R2-B Importants: 2 of 2 folded and closed.
