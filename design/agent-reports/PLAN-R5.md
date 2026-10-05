# PLAN-R5: focused re-check of the R4-A Important folds (plan draft 6, UI spec draft 21)

Reviewer: independent adversarial reviewer, round R5, 2026-10-05.
Diff: `git diff 3188e7a bafb3eb -- design/` in refugium-wallet.

**Sources checked**
- `PLAN-R4-A.md`
- mr build `mr-head` 5bb4eea:
  - `crates/mr-codec/src/kits.rs:2112-2194` (`handout_consents`)
  - `crates/mr-codec/src/handout.rs:20-37` (`Consents`)
  - `crates/mr-cli/src/create/policy.rs:122-160`
  - `crates/mr-cli/src/member.rs:57,524-534`
- Plan draft 6: M0g, E3a, E3b, S4, the board table, §9 item 5, §5's irreversible-step rule, §10.
- UI spec draft 21: §4.4, §7 Receive, §10.2, §12.

R4-A's Minors and Nits are deliberately left unfolded, so they are not re-reported here.

## Verdict

**NOT GREEN: 0 Critical, 1 Important, 3 Minor, 0 Nit.**

- **I1 (parser could switch off the open-member check): closed in its core.**
  - M0g now limits the parser's output to `--reorder-slot`, `--lockup-slot` and `--lockup-no-window`, and never `--open-slot`.
  - An end-to-end test proves that `hand_out` still asks the open-member confirmation.
  - The composer's own "consented <date>" line must round-trip.
  - Two residual gaps remain (m1, m2).
- **I2 (slot-1 rehearsal key broke S4): closed for the flow.**
  - The mimic leaves slot 1 empty, so S4's precheck accepts the board.
  - S4's own key-burn row runs, burning the rehearsal key under the mimic profile.
  - The post-provisioning check expects that key.
  - No other plan or spec text still assumes a key in slot 1 on a mimic board: I checked the board table at L856-860, §9 item 5, E3a's rehearsal profile (slot 0, 4 MB Pico 2 boards, a separate thing), and the UI spec, which has no mimic text.
  - **However,** the fold moved the rehearsal-key burn from a separate prep script into S4 itself without a gate on which boards may take it. That introduces I-new below.

## Fold check

| R4-A | Draft-6 fold | Status |
|---|---|---|
| I1 | M0g: output holds only the three stored consents, never `--open-slot`; the composer's line round-trips; e2e test that the confirmation is still asked; UI §12 clause | **Closed** (residuals m1, m2) |
| I2 | Mimic leaves slot 1 empty; S4 mimic profile burns and expects a rehearsal key | **Closed for the flow**; the fold opens I-new |

Facts confirmed for I1:
- A single mr line can name lockup flags *and* `--open-slot` together. `handout_consents` pushes the lockup and lockup-window flags, then the reorder flag, then `--open-slot` into one `flags` list, joined by ", " (`kits.rs:2121-2186`).
- The trailing "... when it needs `--reorder-slot`" clause is printed only when `reorder_verdict` refuses for the row. `create` refuses that verdict without `c.reorder_slot` (`policy.rs:141-145`), so the clause implies the reorder consent was given at create. Two parser readings are possible: read it as a consent (which matches create), or yield nothing (which errs safe and leads to a later "consent now"). Both are safe, so R4-A's "yield nothing" suggestion is not needed for safety. No finding.

## Important

### I-new. The S4 mimic profile burns a non-fork key into slot 1 of a board that S4's precheck cannot tell from a retail SeedHammer, and nothing restricts the profile to the recorded rehearsal boards (P: S4 mimic paragraph, L643-654)

**Evidence.**
- Draft 6 deliberately makes a prepared mimic pass S4's retail precheck: slot 0 holds SeedHammer's key, slot 1 is empty, and H0's retail rows are written. Its own premise is "as on a retail unit". The converse also holds: a genuine unprovisioned retail SeedHammer passes everything a mimic passes. Only the CHIPID differs, as R4-A I2 noted.
- S4 is the product's engraver provisioning. It runs on the Sitting image for the creator and also for holders on their own SeedHammers (UI §4.4 L289-290).
- Draft 6 puts the mimic profile inside S4 ("S4 has a **mimic profile**: it burns a rehearsal key into slot 1 in place of the fork key"). It does not say:
  - that the profile exists only in a test build;
  - that S4 checks the board's CHIPID against the recorded rehearsal list before the profile burns;
  - that the production profile refuses a listed rehearsal CHIPID, or the rehearsal key hash.
- "Their CHIPIDs recorded" is a record. It is not a check S4 performs.

**Why the old design was safer here.** In draft 5 the rehearsal key was burned by the mimic prep script right after slot 0. On a real SeedHammer, the slot-0 write already fails because the ECC rows are written. The script therefore guarded itself. Draft 6 removes that accidental guard and adds no explicit one.

**Consequences.**
- **The mimic profile is selected on a real retail SeedHammer.** A rehearsal key is burned irreversibly into slot 1. Under Model B, the fork key `846aa289…` must sit in slot 1. The board table at L863-865 already says that a key in slot 2 "the spec's expected OTP state does not allow". The engraver is therefore lost for Refugium.
  - §5's typed-go-ahead rule covers the plan's own boards, not a holder's provisioning.
- **The production profile is run on a mimic.** The fork key goes into slot 1 of a Pico Plus 2 W, which then passes as a provisioned SeedHammer. Draft 6's sentence "so a mimic board can never pass for a provisioned SeedHammer" is true only if the right profile is always chosen.

**Fix.** Make the mimic profile:
- either a rehearsal-only build feature absent from the Sitting release,
- or gated in S4 on the board's CHIPID being on the recorded rehearsal list.

In addition:
- the production profile refuses a listed CHIPID and the rehearsal key hash;
- the mimic profile refuses the fork key hash.

Add each refusal to S4's Done-when as a provoked failure row. This is R4-A I2's last fix bullet, which draft 6 did not carry.

## Minor

**m1. The UI §12 clause and the plan's M0g disagree on a combined line (UI L1624-1626 vs plan M0g).**
- UI draft 21 says: "a line naming `--open-slot` **stores nothing**".
- Read literally, the line "slot s: a hand-out needs `--lockup-slot`, `--open-slot`, which the card does not record" would drop the `--lockup-slot` consent. mr prints exactly that combined form.
- The plan says the parser's output "holds only the three stored consents … and never `--open-slot`", so it keeps `--lockup-slot`.
- The outcome errs safe: a later hand-out on that row refuses. But a restored setup can then be left with only "move to a new set". The window case has no "consent now", and §7 lists no refusal kind for `--lockup-slot` at all.
- **Fix:** UI: "stores nothing for `--open-slot`".

**m2. The composer is not required to keep the row's other consents (plan M0g; UI §7 L1366-1369).**
- R4-A I1's fix asked that the replacement line round-trip "the union of the row's consents preserved". Draft 6 requires only that the composer's line round-trips.
- The UI's example replacement line names only `--reorder-slot`. Suppose the original line for the row was "needs `--lockup-slot`" and the user replaces it, as the UI's wording "replacement line" invites. A later restore from plates then loses `--lockup-slot`.
- This errs safe (a refusal, not a silent pass), but it can strand the row after a restore.
- **Fix:** the composer prints the union of the row's stored consents plus the new one. Done-when: a line composed for a row that also holds `--lockup-slot` reads back with both.

**m3. The mimic profile does not say which key signs the images S4 installs on a mimic.**
- R4-A I2's fix listed "images signed with the rehearsal key for the image-install row". Draft 6 omits it.
- With secure boot on and slot 1 holding only the rehearsal key, a fork-signed release will not boot. S4's Done-when relies on some secure-boot-dependent behaviour on the mimic: the failure-row images (boot pages copied to 8 MiB, and a partition table denying BOOTSEL access) and the benign "listed earlier fork release" classification.
- Whether those rows need a bootable, rehearsal-signed image depends on bootrom behaviour under secure boot. One example is whether an unsigned partition table's BOOTSEL permissions are honoured. I did not verify this against the RP2350 datasheet.
- **Fix:** state the signing key for mimic-profile images, and which rows need the image to boot. Note that the PD boot row is already SeedHammer #2 only.

## Checked, no finding
- The draft-6 status line and the §10 R4 fold table are accurate. The UI draft-21 status note is accurate.
- E3a's rehearsal profile (rehearsal key in slot 0, 4 MB Pico 2) is unaffected and stays distinct from the S4 mimic profile.
- §9 item 5 ("their OTP burns, the retail-mimic preparation included, need no per-board go-ahead") covers the S4 mimic-profile key burn on consumables. That makes the gate in I-new the only thing that keeps the no-go-ahead exemption off real SeedHammers.
- `handout::Consents` still has `open_slot`, `accept_clamped`, `accept_deadline` and `beyond_horizon`. M0g's "only the three stored consents" rules out all four.

## Totals

Critical 0 · Important 1 · Minor 3 · Nit 0.
