# PLAN-R4-A: facts and feasibility review of IMPLEMENTATION_PLAN_mr_gui_v1.md (draft 5)

Reviewer: independent adversarial reviewer, lens A (facts and feasibility), round R4, 2026-10-05.

**Inputs**
- Plan: draft 5, refugium-wallet main 3188e7a. Diff read against draft 4 (4dbc7f7).
- UI spec: draft 20 (`design/SPEC_ui_refugium_wallet.md`).
- Prior report: PLAN-R3-A (0C/2I/6M/1N).

**Sources checked**
- mr build `mr-head` 5bb4eea (`MR/`).
- mr1 master (`SPEC_refugium_mr1.md`; §7a at L14009).
- mnemonic-engrave ba03958 (`ME/`).
- picotool sources for tags 2.2.0, 2.2.0-a4, 2.3.0, 2.3.1 and develop (`main.cpp`, `model/model.h`).
- The Pimoroni Pico Plus 2 W product page.

## Verdict

**NOT GREEN: 0 Critical, 2 Important, 5 Minor, 2 Nit.**

- R3-A I1 is closed.
- R3-A I2 is closed in substance. Residual gaps in A0d's check are listed as Minors.
- R3-A m4 is folded in shape. Its execution detail is under m3.
- Two draft-5 additions are not yet feasible or safe as worded:
  - the consent-line parser's output domain (I1);
  - the mimic's pre-burned slot-1 rehearsal key, which conflicts with S4's own precheck and key-burn row (I2).

## 1. Fold check

| R3-A | Draft-5 fold | Status |
|---|---|---|
| I1 Pico Plus 2 not buyable at A4 | "16 MB RP2350B at A4 (Pimoroni Pico Plus 2 W today)" in S4, §3a, §7 and §9 item 5; the mimic first refuses a board whose `picotool info -a` revision is not A4 | **Closed.** See the details below this table. |
| I2 D13 boundary by module | M0d gates item by item (constructors, `Xpriv` BIP-85, `letter_check` split); A0d bans the types in inputs and outputs, allowlists string and byte inputs, and runs on a pinned nightly | **Closed in substance.** Residual precision gaps: m1. |
| m4 mimic row list | The mimic writes every row H0 read (`BOOT_FLAGS0`, `FLASH_DEVINFO`, `CRIT1`, page locks, `USB_BOOT_FLAGS`, white label, board version); H0 reads them; S4 provokes a `FLASH_DEVINFO` mismatch | **Folded.** Execution gaps: m3, m4. |

**Details for R3-A I1.**
- The product page today: "The current batch uses the latest A4 stepping of RP2350", on an RP2350B with 16 MB QSPI and 8 MB PSRAM.
- picotool 2.2.0-a4, 2.3.0, 2.3.1 and develop map ROM version byte 0x13 to `rp2350_a2`, `rp2350_a3` and `rp2350_a4`. They print `revision: A4` through `model->revision_name()` (`model.h:336`).
- That print happens only under `-a`/`--all` or the debug flag, in the device-info group, and only when the board is in BOOTSEL (`raw_access.is_device()`). The mimic runs in BOOTSEL, so this works.
- **Caveat:** plain picotool **2.2.0** knows only A2 by ROM git revision and prints `revision: Unknown` for anything else (`main.cpp` 2.2.0 L1992-1997, L3693-3699). E3a's pin, either 2.3.1 or 2.2.0-a4, is safe. The refusal must test for the literal `A4`, never for "not A2".

## Important

### I1. M0g's consent-line parser yields "per-row consent flags" from lines that also name `--open-slot`, which is not a stored consent. The Done-when does not forbid it, and mr-codec's `Consents` has an `open_slot` field that would carry it into the hand-out (P: M0g; M0c; A2)

**Evidence: the lines name `--open-slot`.**
- `MR/crates/mr-codec/src/kits.rs:2114-2197` (`handout_consents`) prints, per slot:
  - "slot S: a hand-out needs `--lockup-slot`, `--lockup-no-window`, `--reorder-slot`, `--open-slot`, which the card does not record";
  - "... needs no consent";
  - or "... needs no consent at present; the order of paths changes later, ... when it needs `--reorder-slot`".
- `--open-slot` is pushed for an unmarked row that the open test finds open (`:2167-2175`).

**Evidence: `--open-slot` is a per-hand-out confirmation, not a stored consent.**
- mr1 §7a (spec L14040-14042): the migration destination "never takes `--open-slot`"; an open row's funds go to slot 0.
- `MR/crates/mr-cli/src/member.rs:57`: "an open slot still needs --open-slot".
- The UI spec's step 4 stores only `--reorder-slot`, `--lockup-slot` and `--lockup-no-window` (UI:1393).
- At Receive, the UI routes the open-member guardrail through its own confirmation (§10.2, UI:1358-1359).

**Evidence: the parser's output can reach the hand-out.**
- `mr_codec::handout::Consents` (`handout.rs:22-37`) has `open_slot: bool`.
- A parser that maps every named flag into `Consents` therefore makes `handout::checks` pass the open verdict silently. That skips the open-member confirmation on every hand-out at that row.
- The Done-when ("never yields a consent the line does not state") is satisfied by such a parser, because the line does state `--open-slot`.

**Evidence: the app's own replacement line is a different grammar.**
- The UI's "consent now" replacement line is "slot s: a hand-out needs `--reorder-slot`, consented <date>" (UI:1366). That is not a line mr prints.
- The Done-when requires round-tripping only "every line mr prints". So the app's own replacement line, read back on a later restore, is untested.
- The composer must also keep the row's other consents (a row needing `--lockup-slot` that gets "consent now" for reorder).

**Fix.**
- Bound the parser's output to exactly the three stored consents.
- Report `--open-slot` in a line as "row is open" information, never as a consent.
- Make the trailing "... then needs `--reorder-slot`" clause yield nothing.
- Add to the Done-when:
  - "never sets `open_slot`, `accept_clamped`, `accept_deadline` or `beyond_horizon`";
  - "round-trips the app's own replacement line, the union of the row's consents preserved";
  - a test that a parsed open line still raises the open-member confirmation in A2.

### I2. Pre-burning a rehearsal key into slot 1 makes the mimic fail S4's own precheck and leaves S4's key-burn row unrehearsable, and no S4 profile covers "SeedHammer key in slot 0, rehearsal key in slot 1" (P: S4 mimic paragraph; R3-A m6)

**Evidence.**
- S4's flow on a new board is: precheck, then key burn with read-back before the valid bit (into slot 1), then image install and the OTP state check.
- A pristine retail SeedHammer has `KEY_VALID = 0x1` and slots 1-3 empty across all 16 rows (`ME/design/HARDWARE_INVENTORY.md:86-89`). That is what the precheck asserts.
- Draft 5's mimic script writes "slot 1 gets a rehearsal key" during preparation, before S4 runs. On the mimic:
  1. The precheck sees slot 1 occupied and refuses: it is not a retail state.
  2. S4's key burn cannot run, because slot 1's 16 ECC rows are already written and picotool refuses ECC modification. "Key burn with read-back before the valid bit" is the most failure-sensitive OTP row, and it is never rehearsed.
  3. The post-provisioning OTP state check expects `846aa289…` in slot 1, so it fails.
- E3a's rehearsal profile (rehearsal key in slot 0, no white label) does not describe this state either.
- R3-A m6 had said: "If a rehearsal key goes in slot 1 instead, S4 needs a profile row for it". Draft 5 chose the rehearsal key but added no profile.
- So S4's Done-when, "rehearsed end to end on a retail-mimic board with every failure row provoked", cannot be met as written.

**Fix.**
- The mimic leaves slot 1 empty, so it mimics an unprovisioned retail unit.
- S4's key burn takes the key as a parameter, with a **mimic profile**: SeedHammer's key in slot 0, the rehearsal key burned by S4 itself into slot 1, the full white-label comparison, images signed with the rehearsal key for the image-install row.
- The production profile refuses the rehearsal-key hash, and the mimic profile refuses the fork key. That keeps "a mimic can never pass for a provisioned SeedHammer".
- Before S4 runs, a mimic is indistinguishable from a retail unit except by CHIPID. State that the recorded CHIPID list is checked by S4 and refused in the production profile.

## Minor

**m1. A0d's type ban checks signatures only; it needs to be transitive and generic-aware (A0d).**
- `HotChildChoice { pub child: Seed }` (`hot.rs:263-271`) and `HotChildPlan { pub seed: Seed }` (`history.rs:645-652`) show the pattern. A public function whose output is such a struct names `HotChildPlan`, not `Seed`.
- If `Seed` stays public, with only its constructors gated as M0d says, the check passes a function that hands out seed material inside a returned struct. `private_interfaces` is only a warning lint.
- The string and byte allowlist must also catch:
  - generic inputs (`S: AsRef<str>`; `chunked.rs:311,439,518`);
  - `&[String]`;
  - fixed arrays.
- `codex32::unwrap(s: &str) -> Vec<u8>` (`codex32.rs:128`) decodes ms1 to entropy. The allowlist catches it, but only if generic and alias forms are resolved.
- "BIP-85 entropy" is not a type; the outputs are `Zeroizing<[u8; 64]>` and `Zeroizing<Vec<u8>>` (`bip85.rs:64,82`). Name the secret-bearing types instead: `Seed`, `SeedSet`, `SeedOptions`, `Ms1Plate`, `Xpriv`, and `Zeroizing<_>` outputs.
- Match type paths exactly: `EntrySeed`, `PassphraseSeed` and `GroupSeed` exist.
- **Fix:**
  - make `Seed` and `SeedSet` themselves non-public without `sitting`;
  - have the check walk output types' public fields and variants;
  - resolve generic bounds.

**m2. The reference for the "longest lead" test is mis-stated (M0c Done-when).**
- mr1 §7a gives the command as `mr current --slot S --lead <horizon> --min-lead M` (spec L14054-14055, also L926-927).
- Without `--slot`, `current` answers slot 0 and every marked row (`mr-cli/src/current.rs:153-163`), not "the same row".
- `current` prints text, so the lead to compare is E49's interpretation (spec L14057-14066), one of:
  - the refusal's "a lead of at most L'";
  - the cap line's years, at 365.25 days and rounded down to whole days;
  - the horizon itself when no cap line prints.
- **Fix:** name `--slot S` and compare against E49's rule.

**m3. The mimic's raw-row list needs the redundant copies, all page locks, and write order (S4; H0).**
- H0 lists `CRIT1` and `USB_BOOT_FLAGS` once. `CRIT1` is RBIT-8 (0x040-0x047) and `USB_BOOT_FLAGS` is RBIT-3 (0x059-0x05b). me's precheck already reads `CRIT1` ×8 (`ME/design/FOLLOWUPS.md:128`).
- "Page locks" should be all 64 pages' `LOCK0` and `LOCK1`, not only pages 1 and 2.
- The script must write the lock rows last. A retail lock with `LOCK_BL` restricting a page (the white-label user area, say) written early would refuse the later rows.
- Writing retail `CRIT1` (`0x000001` ×8, secure boot only, `DEBUG_DISABLE` clear: `ME/design/agent-reports/bootkey-round6-fable-post-hardware-gate.md:74`) is safe on a fresh A4 board. BOOTSEL stays reachable, so it does not brick. This holds only if H0 confirms that `BOOT_FLAGS0` has no BOOTSEL-disable bits.

**m4. Provoking "a `FLASH_DEVINFO` value other than retail" is an irreversible burn of an ECC row (S4 Done-when).**
- After the burn, the mimic is permanently non-retail and every later row condemns it.
- **Fix:** do it last, on its own sacrificial board, or provoke it by injected picotool output in the script's test mode. Say which.

**m5. The `letter_check` split's online word-1 letter is only English in mr today.**
- `seeds::word1_letter` (`seeds.rs:1567-1585`) looks up only the English list.
- A non-English hot or cold seed needs `match_word(language, …) / 128`.
- **Fix:** M0d should state that the online form takes the language.

## Nit

- **n1.** A0d's exception "but `hot_public_record`" is vacuous: it takes words (`&str`) and returns `HotRecord`, so it names no banned type. What it needs is an allowlist entry, which the string rule already forces.
- **n2.** §3a's row still says "the top sector is erased" unconditionally before the refusal clause. This is R3-A m5, now harmless because the Done-when carries the refusal.

## 2. Claims verified correct

- **The `hand_out` longest-lead source exists.**
  - `mr current` has `--lead`, `--slot` and `--min-lead` (`mr-cli/src/current.rs:89-98`).
  - The codec's `current::answer` produces the refusal "a lead of at most {text}" (`mr-codec/src/current.rs:306-317`).
  - Returning it structurally from `hand_out` is a refactor, not new logic.
- **The consent lines are machine-readable.**
  - They come in exactly three templates, each prefixed `slot {s}: a hand-out needs`.
  - There is one per answerable slot, and they appear only in the creator's kit notes (`kits.rs:1851-1861`).
  - No other kit-note line uses that prefix.
  - The flags are backtick-quoted from `guard::Guard::flag()` (`guard.rs:193-214`).
- **The "needs" lines equal the create-time consents, conservatively.**
  - `create` refuses each listed verdict without its flag (`mr-cli/src/create/policy.rs:131-150`).
  - A reorder that is later only, though consented at `create`, reads "no consent at present". This under-states the consent and so errs safe.
- **The `Xpriv` surface is small.** Public `Xpriv` items are only `bip85::derive_entropy` and `bip39_entropy`. `template::synthetic_key` uses `Xpriv` internally from public constant seeds and is harmless.
- **The nightly-only check is feasible.** rustdoc JSON on a pinned nightly is the standard route (`cargo public-api` does the same). mr's own toolchain is 1.85.0 (`rust-toolchain.toml`), unaffected.
- **H0 precedes E3b.** E3b depends on "H0's button and white-label rows", so H0's `BOOT_FLAGS0` read predates the `DISABLE_OTP_BOOT` write on #1.
- **Excluded rows.** #1's provisioned rows (slot 1, `BOOT_FLAGS1` = 0x3) are not in the mimic's copy list, correctly.
- **Retail page locks.** `PAGE1/2_LOCK1 = 0x040404` leaves `LOCK_BL` clear, so the bootloader can write every mimic row (with m3's ordering).
- **The Pico Plus 2 W's extra parts.** Its PSRAM sits on CS1, which matters only if `FLASH_DEVINFO_ENABLE` is set, and retail is expected clear (H0 confirms). Its RM2 radio is inert in BOOTSEL.

## Totals

Critical 0 · Important 2 · Minor 5 · Nit 2.
