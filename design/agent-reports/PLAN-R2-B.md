# PLAN-R2-B: coverage, sequencing, testability (round R2)

Review of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 3 (refugium-wallet main
818a4fe) against `design/SPEC_ui_refugium_wallet.md` draft 19 (same commit), the diff
6be9497..818a4fe, and the prior lens-B report `PLAN-R1-B.md`. Lens B: coverage,
sequencing, testability, irreversible-step gating, risks and decisions. Read-only: no
repo file was changed, nothing was committed. Side reference:
`bg002h/mnemonic-engrave` ba03958 `design/HARDWARE_INVENTORY.md` (board revisions).

R1-B's Minors and Nits are not re-reported (they go to the separate thread) unless
draft 3 made one worse. "P§" is a plan section, "UI §" a spec section.

---

## 1. R1-B Important findings: is each fold correct and closed?

| R1-B | Fold in draft 3 | Verdict |
|---|---|---|
| I-1 R2 cannot run; journeys missing | R2 Depends now `R1, S3, S4, S5, S6, F9, E3b, U0, U3 to U6, M0e or fallback`; checklist adds holder sittings (sealed `--seat-lines`, open `sc:`), second setup from the bundle, compromise (0)–(4) with real sweeps, edit after engraving plus Abandon, closing-sitting resume, two-payload queue with induced wipe failure, Receive past the guard cap | **Closed** as asked. Two new leftovers: the guard-cap row cannot be produced on signet (M-3), and the Sitting image R2 boots has no phase that builds it with U4's screens (new I-1). |
| I-2 signing and publication ungated | Notation names "signing under a boot key or a release key"; F9 and S3 carry typed go-aheads naming hashes; §9 item 13 lists F9 and S3 | **Closed for F9 and S3.** R1's "detached signatures" (Apple Developer ID, Windows certificate, detached release signatures) fall under the notation's own rule and are not gated (new I-2). |
| I-3 D13 test vacuous, wrong crate | M0d puts `sitting` in `mr-codec` (off by default) with a compile-fail test; E1 uses `default-features = false`; A0 runs `cargo tree -e features` on the release invocation plus a `#[used]` marker as positive and negative controls; R1 re-runs it | **Closed in substance**: the boundary is in the right crate, the compile-fail test is in M0d's exit, and R1 runs the feature check on the published invocation. The fold introduced a sequencing defect: A0's Done-when needs M0d's feature and S1's Sitting build, neither of which exists when A0 runs (M-1). The `#[used]` positive control may fail for a reason that has nothing to do with features (M-2). |
| I-4 hand-out has no library call | M0c `hand_out` (open-member, clamped lock, reorder and lock-up tests with consents passed in) with golden corpus for `member`/`address` and refusal tests; A2 routes every hand-out through it with recorded consents; A9 records step-4 consents; UI draft 19 §7 Receive and step 9 | **Closed.** M0c → A2 → A9/U2 edges exist; the tests named are exactly the ones asked. |
| I-5 printed grouping has no Rust owner; F6 on the M pole | A7 owns the grouping (size, numbering from 1, data part, chunked cards via `chunked`, mk1 plates) with vectors and a partition property test; F6 and A9 depend on A7; F6 no longer depends on M0g; §6 restates poles | **Closed.** |
| I-6 U0 dead end | U0 → U3, U4, U5, U6, R1, R2; R1 re-runs U0's verbatim test; risk 10 re-runs U0's fact check | **Closed.** |
| I-7 transcripts have no source | A3 split: A3a (transport, recorder, mock; Depends A0), H0 records with A3a, A3b replays (Depends A3a, M0b, H0) | **Closed.** A3a's exit exercises only the Jade emulator, so the Coldcard recording path is first tried at Brian's bench (M-10). |

**Tally:** 7 of 7 R1-B Importants are folded correctly; 6 are fully closed and I-3 is
closed in substance with a Minor sequencing leftover. Two new Importants come from
following the I-1 and I-2 folds one step further.

---

## 2. Coverage re-walk

### 2.1 R1-B's 21 P rows

| # | Req | Draft 3 | Status now | Note |
|---|---|---|---|---|
| 5 | D6 Guided/Advanced/Manual | A9a unchanged | P | Manual template entry and admission still untested. Minor (R1 thread). |
| 12 | D13 | M0d feature + compile-fail; A0 feature graph; R1 re-run | **C** | Sequencing leftover M-1, M-2. |
| 20 | `closing_checklist` structured items | M0c exit unchanged for it | P | Minor (R1 M-3). |
| 21 | `verify_plate` | M0c "per failure kind" | **C** | |
| 28 | `mint_mk1`, `export_descriptors` | M0b tests both (M15 mk1 vectors; Core regtest import) | **C** | |
| 32 | Tip anchor refresh | A1 names `mr-tip-anchor-refresh`; R1 Delivers "tip anchor refreshed" | P | No refugium-side FOLLOWUPS id; R1's Done-when does not check anchor age. Minor (R1 M-10). |
| 38 | Remote node over Tor/SSH | A1 exit unchanged | P | Minor (R1 M-3). |
| 67 | Stick route, accepted-risk tick, kit-note line | — | P | Minor (R1 M-8). |
| 72 | Plate codes only after "powered off" tick | A9 gate list unchanged | P | Minor (R1 M-5). |
| 81 | Load schedule | A3b exit "the load schedule over the `3of5-2heirs` set" | **C** | Plate-only and below-quorum refusal are not named, but the schedule now has a test owner. |
| 85 | Hot-seed field floor and letter check | — | P | Minor (R1 M-6). |
| 91 | §7 lead time, open-member guardrail | `hand_out` covers the guardrail | P (narrowed) | Only the lead-time editor (`--min-lead` floor) is left. Minor. |
| 93 | Compromise step (0) stop-receiving | — | P | A2 routes hand-outs through `hand_out`, which knows nothing of compromise state; the refusal still has no model owner. R2 now rehearses (0) by hand. Minor (R1 M-5); the strongest P row for the Minor thread to take first, since it is a funds rule. |
| 94 | Spot-check grouping | A7 | **C** | |
| 100 | Capture exclusion, spellcheck, IME | U exit unchanged | P | Minor (R1 M-9). |
| 101 | §10.2 hand-out guardrails | M0c `hand_out` | **C** | |
| 106 | §12 new setup from the bundle | R2 rehearses it; no A-lane model; U6 still does not depend on A9 | P | Minor (R1 M-7). |
| 111 | [P-E4] reorder refusal, `--check-all-epochs` | M0b returns checked-to epoch; M0c `hand_out`; A9 records consents | **C** | |
| 115 | [P-E8] secret widget | — | P | Minor (R1 M-9). |
| 116 | [P-E8] capture wording | — | P | Minor (R1 M-9). |
| 121 | App-added kit-note lines | — | P | Draft 19 adds one more such line (row 124). Minor (R1 M-8, plus M-7 below). |

Seven rows move to C (12, 21, 28, 81, 94, 101, 111). Fourteen stay P (5, 20, 32, 38, 67,
72, 85, 91, 93, 100, 106, 115, 116, 121). None of the fourteen is newly Important: each
is unchanged from a Minor R1-B already filed and draft 3 did not make it worse.

### 2.2 Requirements draft 19 changed

| # | Req (draft 19) | Phase(s) | Status | Note |
|---|---|---|---|---|
| 122 | §4.4 expected OTP state: `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR` and the structure it points to, retail values per board revision, recorded by a raw read before the check ships | H0 (raw read of #1), E3a precheck, S4 test, E3b read-back | C | Only rev A4 will be recorded; a unit of another revision has no expected row and no defined outcome (M-4). |
| 123 | §7 Receive (and "Move the excess", every destination) through the library hand-out with recorded consents; mr's text and two ways out | M0c `hand_out`, A2, U2 | C | |
| 124 | Step 4: "checked to epoch c" shown and carried in the kit notes; `--check-all-epochs` in Advanced; consents stored in the setup | M0b (returns it), A9 (records consents), A2 (stores) | **P** | No phase puts "checked to epoch c" into the kit notes (`build_kits` is mr's; the line is app-carried). Consents are stored only in the encrypted file, so Open from plates comes back without them (M-7). |
| 125 | Step 9 passes the recorded consents | A2, A9 | C | |
| 126 | §4.6.2 network refusal incl. modem drivers (`option`, `qcserial`, `qmi_wwan`, `cdc_mbim`, `cdc_acm` on a modem interface, `ppp`) and `wwan` devices; no override | S1 (excluded classes, kernel-config test), S2 (sysfs/netlink fixtures) | C | `cdc_acm` is not named in S1's exclusion list or S2's fixtures (M-8). |
| 127 | §4.6.2 T2 Macs not supported; no Secure Boot shim route in v1 | S1, U0, erratum 9/10 | C | |

**Summary:** 127 rows (R1-B's 121 plus 6 for draft 19): **112 C, 15 P, 0 U**. No P or U
row is Important on its own. The two Importants below are gaps in the release lane
rather than trace rows.

---

## 3. Findings

### Critical

None.

### Important

**I-1. The Sitting image that v1 ships, with U4's screens, has no phase that builds, reproduces, signs or publishes it.**
- *Location:* P§5 S1 ("`mr-gui` built with `mr-codec`'s `sitting` feature (a placeholder binary until U4)"), S3 (Depends S1, F9), U4, R1, R2, R4; P§6 rows S3, R1, R2, R4.
- *Problem:*
  - S1's image carries a placeholder `mr-gui`. S3 makes the signed Sitting release from S1's image and depends only on S1 and F9, so it sits before U4 (U4 depends on S2, S4, S5, S6 and G).
  - After U4 exists, nothing rebuilds the image with the real sitting screens. R1 builds only the online app (Linux tarball/AppImage/.deb, Windows, macOS). R4's Done-when compares "the published artifacts' hashes" with "R1's two-builder hashes", so the Sitting release, the root of trust for every sitting (UI §4.6.2), and S3's first-stick verifier are outside both the release build and the publication step.
  - Consequences: R2's sittings either run a placeholder (they cannot) or run an image that was rebuilt and re-signed under the release key outside any phase, i.e. an irreversible signing with no Done-when and no named go-ahead. S1's two-builder hash check was made on the placeholder configuration, not the shipped one. A0's D13 positive control ("present in the Sitting build") and R1's re-run of it never touch the shipped Sitting binary. R4 can publish v1.0.1 without the Sitting release users need to run any sitting.
- *Evidence:* P§5 S1 "a placeholder binary until U4"; S3 "Depends: S1, F9"; R1 artifact list; R4 "the published artifacts' hashes equal R1's two-builder hashes"; P§1 "the sittings … on the Refugium Sitting image" are in v1; UI §4.6.2 "The Sitting image is the root of trust".
- *Fix:* Add the Sitting release to the release lane, either by widening R1 and R4 or with a phase **R1s. Sitting release build**: Depends U4, S3, F9, R1's toolchain; Delivers the image with U4's `mr-gui` (built with `sitting`), its release file per erratum 12, the per-OS verifier; Done when two builders produce the same image hash, the kernel-config and D13 positive/negative checks pass on this image, and S3's refusal vectors pass against it. Signing it is irreversible: Brian's typed go-ahead naming the release hash. R2 depends on R1s and boots that image; R4 publishes R1's and R1s's artifacts and its Done-when compares both sets of hashes. State that S3's own exit uses a test key, so S3 itself signs nothing under the real key.

**I-2. R1 signs the release artifacts under release keys without the typed go-ahead the plan's own rule requires.**
- *Location:* P§5 notation ("signing under a boot key or a release key … each need Brian's typed go-ahead"); R1 ("detached signatures", RECOMMENDATION.md signing); §9 items 4 and 13.
- *Problem:* R1 produces detached signatures and, per §9 item 4, signs with the Apple Developer ID and the Windows certificate (macOS notarization also uploads the binary to Apple and creates a permanent ticket). R4's Done-when proves the published artifacts are R1's, so the signatures that ship are made in R1. The R4 go-ahead covers publication only. R1 has no "Irreversible" line and §9 item 13 does not list it. A signed v1.0.0 build that leaks is valid under the Developer ID and certificate for good; it is the same class R1-B I-2 raised for F9 and S3.
- *Evidence:* P§5 R1 text; §9 item 13 lists "E3b, S4, R2, R3 … F9 … S3 … R3 … R4", not R1.
- *Fix:* R1: "**Irreversible**: signing under the release identities (and notarization) needs Brian's typed go-ahead naming the SHA256SUMS hash; R1's reproducibility runs sign nothing until then." Add R1 (and R1s from I-1) to §9 item 13.

### Minor

**M-1. A0's D13 Done-when cannot pass when A0 runs.** A0 is "start at once" with Depends none, but its exit needs the `sitting` feature in `mr-codec` (M0d) and a Sitting build (S1, which depends on A0). As written, A0 either waits for M0d and S1 (a cycle through S1, and lane A held behind the whole M chain) or passes vacuously, the class R1-B I-3 flagged. *Fix:* A0 delivers the CI job wired to the release invocation; the negative control (`sitting` off in the online graph) is armed in A0, and the positive control becomes part of M0d's exit (feature exists) and S1's exit (marker present in the Sitting build); R1 and R1s (I-1) re-run both.

**M-2. The `#[used]` positive control may fail for reasons unrelated to features.** `#[used]` keeps a static in its object file, but a linker can still drop an unreferenced object file from a dependency's rlib, so a `#[used]` static in `mr-codec` is not guaranteed to appear in the final binary (rust-lang/rust issue 47384; lens A should verify the current behaviour). If it is absent from the Sitting build too, the positive control fails or gets weakened until it proves nothing. *Fix:* make the marker reachable: a `sitting`-only `pub fn` that the Sitting binary calls (and the online binary cannot name, per M0d's compile-fail test), checked by symbol name in unstripped builds.

**M-3. R2's "Receive past the guard cap" row cannot be produced on signet.** The guard sweep covers two horizons (mr1: horizon about 10 years). A signet chain cannot be advanced that far, and Create reads its tip from the synced node. A2 already tests this on regtest. *Fix:* move the row to a regtest leg of R2 (state it), or drop it from R2 and cite A2's test.

**M-4. A SeedHammer of an unrecorded board revision has no defined outcome.** Draft 19 records white-label values "per board revision"; H0 reads only #1. The inventory gives #1 and #2 as rev A4 and leaves #3's revision blank. A user's unit of another revision has no expected row, so the check either condemns a good engraver ("any other value is a mismatch") or cannot run. *Fix:* H0 also records #3's revision (raw read, no write); S4 and A9 get a row "board revision not in the inventory: refuse to provision, not condemned, no exposure" with its text in U0; risk 9 names it.

**M-5. H0 does not use the pinned picotool.** H0's raw reads of `USB_BOOT_FLAGS` and the white-label rows run before or without E3a's pin, though E3a exists because field names differ between 2.2.0-a4 and 2.3.1. *Fix:* add E3a (pin only) → H0 to H0's Depends and §6.

**M-6. E3a's Pico 2 burns rest on a *default* decision but do not depend on it.** §9 item 5 is the author's default that consumable burns need no per-board go-ahead; E3a says "§9 item 5 confirms" but has Depends none. *Fix:* E3a Depends "§9 item 5", as R1 lists §9 item 4.

**M-7. Draft 19's step-4 records have no owner beyond the encrypted file.** (a) "checked to epoch c" is carried in the kit notes (UI step 4), an app-carried line that no phase composes or tests (extends R1-B row 121). (b) The hand-out consents live only in the encrypted file; `rebuild_from_plates` (M0g) and Open from plates (U6) bring a setup back without them, so a classic-slot setup refuses every reorder hand-out until "consent now". *Fix:* A11 composes the "checked to epoch c" line with a test; M0g's `rebuild_from_plates` returns "consents unknown", and A2 offers "consent now" with that reason; or the kit notes record the consents too (spec question for the Minor thread).

**M-8. `cdc_acm` is named by draft 19 but not by S1 or S2.** UI §4.6.2 counts `cdc_acm` on a modem interface as a modem driver. S1's exclusion list names USB-serial modem drivers, `qmi_wwan`, `cdc_mbim` and `ppp` but not `cdc_acm`; S2's fixtures say "bound modem driver" generically. If `cdc_acm` stays in the image (other USB serial devices use it), S2 must tell a modem interface from other ACM devices. *Fix:* S1 states whether `cdc_acm` is excluded; if kept, S2 gets a fixture for `cdc_acm` bound to an interface with a modem (AT command) protocol, refused, and one for a non-modem ACM device.

**M-9. `me`'s `mr-codec` pin has no owner after M0b.** E1 pins `mr-codec` "by git rev … the rev matches the app's", and A0 fails CI on two copies. Every M phase that moves `mr-codec` (M0a to M0g) changes the app's rev, so the codec check breaks until `me` is re-pinned; no phase owns that. *Fix:* the app overrides me's `mr-codec` source with a `[patch]` to its own rev (checked by A0), or each M phase's exit includes the me re-pin.

**M-10. A3a's exit never exercises the Coldcard path.** A3a records and replays a Jade emulator session only. H0 then records Coldcard Mk4/Edge transcripts over HID for the first time at Brian's bench (risk 14). *Fix:* A3a's exit adds a Coldcard simulator session (or a HID loopback) recorded and replayed.

**M-11. R2 still skips some v1 journeys.** P§1 puts "other sittings" in v1 (UI §4.6.6: load from plate, plate re-check, policy, spending line, address check, restore spending wallet); step 9 routes a moved member to an address-check sitting. R2 has neither, nor U5's manual pages and calendar export. *Fix:* add an address-check sitting and a restore-spending-wallet sitting, and the Recovery manual pages printed for one setup.

**M-12. Two owner gaps in draft 3's text.** (a) S1's "accessibility stack is re-checked after G" has no phase or Done-when (U4 is the natural owner: Orca on the Sitting image with the real framework). (b) U0's per-OS stick-writing commands and S3's "verifier … also published as commands per OS" must agree; no edge S3 → U0 or test ties them.

### Nit

- **N-1.** H0's Depends text includes "Brian at the bench", but §6's H0 row omits "Brian" while E4, G, R3 and R4 list him.
- **N-2.** §6 "No cycle" explains E3a/S1 and A3a/H0 but not A9a's Done-when, which still names M0b (R1-B M-2, unchanged; noted only because §6 now claims no cycle).

---

## 4. Sequencing

- **Edge table against Depends lines:** checked row by row for all 50 rows. Every phase's Depends line equals its §6 row (H0's "Brian" aside, N-1). F5 and F7 have no Depends, matching "—".
- **Cycles:** none in the graph. Loose ones in Done-whens: A0's D13 controls (M-1, new) and A9a → M0b (unchanged).
- **Upstream of R4:** every phase reaches R4 except F8. Checked: A5, A8, M0f → U1; A11 → U5; A6 → A10 → U3; A9a → M0b; E2 → E1; E3a → E3b → R2; E4 → F9; F5, F7 → F9 → S3 → R2; M0d → S6 → U4; A1 → A2; A4 → U2; A3a → H0 → U0; G → U1. With I-1 fixed, the Sitting release joins this set.
- **Wrongly behind G:** nothing. Only U1–U6 wait on G; A0's toolchain number and S1's accessibility re-check are noted as post-G (M-12a gives the latter an owner).
- **Long poles:** P§6's four poles are right for the graph as drawn: the fork pole (M-1 → E1 → F1 → F9 → S3 → S4 → S5 → U4 → R1 → R2) and the library pole (M-1 → M0-pre → M0a → M0b → M0c → M0g → A2 → A9 → S4/U3) meet at S4; G gates all U phases; Brian's bench gates H0, E3b and S4. I-1 adds R1s between U4 and R2 on the fork pole. Start-at-once list is correct; A9a can also start right after M-1.

## 5. Testability and irreversible steps

- **Done-when:** every phase has one, E4, G and R4 included (R1-B M-3's first item is fixed). Weak spots: A0's D13 controls (M-1, M-2), A3a's Coldcard path (M-10), R2's guard-cap row (M-3).
- **OTP writes:** E3b (CHIPID and each step), S4 (#2, CHIPID and each step), R2, R3 (#3 only after S4 on it under go-ahead) are gated; Pico 2 burns rest on §9 item 5 (M-6). The board table is now consistent: R1-B M-4 (a) to (d) are all resolved (#3 reserve, key burn already done, `KEY_INVALID` as §9 item 14 defaulting to none on #1–#3, E3b after H0).
- **Boot-key signing:** F9 gated. **Release-key signing:** S3 gated; R1 not (I-2); the shipped Sitting release has no signing phase (I-1).
- **Mainnet funds:** R3 gated (provenance, maximum, sweep). Regtest/signet elsewhere.
- **Publication:** R4 gated, S3 gated; the v1.0.1 Sitting release is not published by any phase (I-1).

## 6. Risks and decisions

Draft 3 adds risk 14 (Brian's bench time) and §9 items 13 (F9, S3) and 14
(`KEY_INVALID`). Still missing:
- §9 item 13 lacks R1's signing (I-2) and the shipped Sitting release's signing and publication (I-1).
- Risk 9 or a new risk: a SeedHammer board revision without recorded white-label values (M-4).
- Decision for the Minor thread: whether hand-out consents are also recorded on paper (M-7b).

---

## 7. Totals

| Severity | Count |
|---|---|
| Critical | 0 |
| Important | 2 |
| Minor | 12 |
| Nit | 2 |

R1-B fold check: 7 Importants; 6 closed, 1 (I-3) closed in substance with Minor
leftovers M-1 and M-2. Coverage trace: 127 rows (121 plus 6 for draft 19); 112 C, 15 P,
0 U; seven of R1-B's 21 P rows are now C, and no remaining P row is Important.
