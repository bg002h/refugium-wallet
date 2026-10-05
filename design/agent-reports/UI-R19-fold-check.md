R19: 0 Critical / 0 Important / 7 Minor / 3 Nit

# R19 fold check: SPEC_ui_refugium_wallet.md draft 20 (4dbc7f7)

Lnn means a line of the spec at 4dbc7f7.

**What I read:**
- `git diff 818a4fe 4dbc7f7` for the spec, and the plan's erratum 4, U-item and S4 text at 4dbc7f7.
- R18 (`UI-R18-fold-check.md`) and PLAN-R2-A I1.
- mr1 master (origin/master 6605fdbf):
  - §6 reorder and lock-up re-tests;
  - §7 kit notes (the per-row consent lines and the lock-up suffix);
  - §7a step (2): the reorder "consent now", the window branch with the longest-lead rerun, and "never takes `--open-slot`";
  - r32 M-2 and N-6.
- In the spec I grepped Receive, step 4, step 9, §10.2, §11, §12, the Recovery manual, kit notes, the provisioning failure rows, the image-check rows and "condemned".

**Upstream sources checked:**
- pico-sdk master, `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h`.
- pico-bootrom-rp2350 master, `src/main/arm/varm_checked_flash.c` and `varm_s_from_ns_hardened_buffer_wrappers.S`.

R17 and R18 Minors and Nits are not reported again unless the fold changed them.

## Status of the folded Importants

### R18-I1 (refusals by kind): closed (L1361-1372)

- **Reorder refusal.** The fold offers "mr's text, then Advanced 'consent now' with `--reorder-slot`, or a move to a new set". This matches mr1 §7a step (2): "read its inversions: give `--reorder-slot` to consent now, as `create` would have asked, or, when that order is not acceptable, move the funds by 'Moving to a new set'".
- **Window refusal at a row made without `--lockup-no-window`.** The fold says: run `current` for the longest lead, taking it from the refusal, the cap line or the horizon. It then offers the address when that lead is longer, and otherwise only the move. There is no "consent now". This matches mr1 §7a: "find the longest lead with `mr current --slot S --lead <horizon> --min-lead M`, which prints either the refusal's 'a lead of at most <L'>' or ... the lead achieved on its cap line ... or ... the horizon itself", "rerun (1) at that lead when it is longer than the lead used", and "When that rerun is refused again, or no longer lead exists, this row's funds move by 'Moving to a new set'". It also matches r34 N-6, which removed the dead `--lockup-no-window` branch.
- **Plan.** Erratum 4 (plan L126-135) and the U-item (plan L449-452) are mirrored.

### R18-I2 (consents lost on restore; kit notes go stale): closed (L1366-1367, L1373-1374, L1620-1623)

- §12 now asks for the creator kit notes' per-row consent lines and stores them.
- Receive asks for them in place of showing a refusal.
- "Consent now" prints a replacement kit-note line.
- These match mr1 §7: "in the creator's kit notes, per row, the hand-out consents that row needs (...), which the card does not record".
- The leftovers are M1 to M4 below.

### PLAN-R2-A I1 (the boot ROM can refuse the range; `FLASH_DEVINFO`): closed in substance (L356-361)

The facts are verified upstream:
- **`BOOT_FLAGS0` and its copies.** `OTP_DATA_BOOT_FLAGS0_ROW` is 0x48, with redundant copies `_R1` at 0x49 and `_R2` at 0x4a. `OTP_DATA_BOOT_FLAGS0_FLASH_DEVINFO_ENABLE_BITS` is 0x20 (bit 5): "Mark FLASH_DEVINFO as containing valid, ECC'd data which describes external flash devices".
- **`FLASH_DEVINFO` row.** `OTP_DATA_FLASH_DEVINFO_ROW` is 0x54 (ECC), with `CS0_SIZE` at bits 11:8. Its description reads: "When BOOT_FLAGS0_FLASH_DEVINFO_ENABLE is not set, a default of 12 (16 MiB) is used". A value of 0 means "no device", and 0xb means 8M.
- **Refusal path.** `varm_checked_flash.c`: the permission mask is derived from the security level, and a span without permission returns `BOOTROM_ERROR_NOT_PERMITTED`. The nsboot erase, read and program wrappers pass `CFLASH_SECLEVEL_VALUE_BOOTLOADER` (`varm_s_from_ns_hardened_buffer_wrappers.S:149-191`).

So the fold's claims hold: a smaller CS0 size puts 0x10D00000 and 0x10E00000 out of the boot ROM's reach, and a partition table can deny BOOTSEL access.

Coverage of the fix:
- The plan S4 text (plan L604-622) carries the explicit range, the `FLASH_DEVINFO` check and the partition-table Done-when.
- The explicit-range statement covers PLAN-R2-A's "the per-session image check also reads by explicit range".
- One part of the fix was only partly carried into the spec's failure rows and precheck (M5, M6).

## Critical

None.

## Important

None. Every gap found is fail-safe: mr refuses, or the boot ROM refuses and the unit is condemned. A reasonable implementer could resolve each from nearby text.

## Minor

### M1. The replacement kit-note line names only `--reorder-slot`, so it drops the row's other consents (L1366-1367)

- **Problem.** The example reads "slot s: a hand-out needs `--reorder-slot`, consented <date>" and is called a *replacement* for the row's line. mr's line lists every consent the row needs (`--lockup-slot`, `--lockup-no-window`, `--reorder-slot`, `--open-slot`). It can also carry the "at epochs <ranges> ..." clause and the ", checked to epoch <c>; ..." suffix (mr1 §7 kit notes).
- **Consequence.** On a lock-up row, a heir or a later restore that copies the replacement line would leave out `--lockup-slot`, and then `--lockup-no-window`. mr then refuses. That is fail-safe, but it sends the user to a needless longer-lead or new-set path.
- **Fix.** "a replacement line for that row: mr's line with `--reorder-slot` added (the row's other consents and its checked-to suffix kept), ending 'consented <date>'".

### M2. "No recorded consents yet" cannot tell "not entered" from "entered: none needed", and §7 and §12 disagree on when Receive asks (L1373-1374 vs L1622-1623)

- **Problem.**
  - mr's kit notes can read "slot s: a hand-out needs no consent" for every row. The stored set is then empty, and per §7 the setup still has "no recorded consents yet".
  - If a later epoch's reorder refusal then arrives, the app shows "enter the hand-out consents from the creator's kit notes" again rather than the reorder handling. That is a loop with no way out.
  - §7 asks only "instead of a refusal". §12 says "until they are entered, Receive on that setup asks for them", which reads as asking before every hand-out.
- **Fix.**
  - Store a per-setup flag "consents entered", set when the user confirms the lines, including all-"no consent".
  - Pick one trigger. "Asks before the first hand-out after a restore" is the safer one, since a hand-out that happens to pass without a needed consent is then never mistaken for complete data.

### M3. Refusal kinds other than reorder and window have no handler (L1361-1372)

- **Problem.** "A refusal is handled by its kind" lists two kinds. A lock-up row handed out without `--lockup-slot` is a third: after a restore with wrong or missing lines, `member` and `address` "require `--lockup-slot` again" (mr1 §6). Others are an "ended" row from `current`, and a `current` lead refusal. mr1 §7a's catch-all is "move the funds by 'Moving to a new set' ... as for every other refusal here".
- **Fix.** Add "any other refusal: mr's text and only the move to a new set (or, after a restore, the consent entry above)".

### M4. Kit-note lines read back at §12 can carry `--open-slot`, which the setup's consent list does not hold, and passing it would bypass §10.2 (L1620-1623)

- **Problem.**
  - mr's per-row lines include `--open-slot` for an unmarked row that the open test finds open (mr1 §7 kit notes).
  - Step 4's stored set has only three flags (L1393). This is R18-M2, unfolded.
  - The new §12 read-back now ingests those lines. Storing `--open-slot` as a recorded consent and passing it at each Receive would silently skip §10.2's "explicit confirmation in Advanced, showing which keys can spend and when".
- **Fix.** §12 says an `--open-slot` line is not stored as a standing consent: the open-member confirmation (§10.2) is asked at each hand-out, and no §7a destination ever takes it (mr1 §7a step (2)). This can fold together with R18-M2.

### M5. Provisioning failure rows and image-check rows still lack the "refused range" row that PLAN-R2-A I1 asked for (L415-427, L466-500)

- **Problem.**
  - The rule is stated once, inside the Expected-OTP-state bullet (L358-361).
  - The provisioning failure list still has "the image install, its verify or the PD boot fails: install again; if it keeps failing, retire the engraver" (L424-425). A NOT_PERMITTED verify matches that row literally, and so does a step 2 erase that stops partway, which has no row at all. Neither leads to "condemned".
  - The image-check failure rows say nothing about a refused read.
  - PLAN-R2-A I1's evidence named exactly this gap: "An implementer could map it to 'install again' or to 'retired' instead of condemned".
  - The specific rule plausibly wins, so this is not Important.
- **Fix.**
  - Provisioning failures: "an erase, read or verify the boot ROM refuses (not permitted, or out of bounds): the engraver is condemned (§4.4), before any seed". Narrow the install row to "fails by mismatch".
  - Image-check failures: "a flash range the boot ROM refuses: an unknown image, as below".

### M6. The precheck does not read `FLASH_DEVINFO_ENABLE` and `FLASH_DEVINFO`, and the three copies are not named (L370-376, L356-357)

- **Problem.**
  - PLAN-R2-A I1, Consequence 3, named the precheck list. The fold added the rows only to the expected state, which the closing image check reads after the key burn (step 3) and `DISABLE_OTP_BOOT` (step 5).
  - A size below 16 MB is caught harmlessly at step 2: the erase is refused and the unit is condemned before the burn.
  - Other non-retail `FLASH_DEVINFO` contents pass steps 1 to 5 and burn the fork key into a changed unit. Examples are `D8H_ERASE_SUPPORTED` and a CS1 GPIO or size with CS0 = 16M.
  - "`BOOT_FLAGS0`'s `FLASH_DEVINFO_ENABLE` bit" does not say all three copies. The boot ROM reads `BOOT_FLAGS0`, `_R1` and `_R2` as a redundant set, and the spec says "all three copies" for `DISABLE_OTP_BOOT` (L346). Plan S4 says "three copies" only for the precheck's raw rows.
- **Fix.** Add both rows, across the three `BOOT_FLAGS0` copies, to precheck step 1's "Any other state is refused before anything is burned". Say "in all three `BOOT_FLAGS0` copies".

### M7. The fold's placement repeats R18-M8(a)'s Advanced-only ambiguity, and condemning a refused range has a retail precondition no one checks (L350-361)

- **Problem.**
  - "`FLASH_DEVINFO` row hold their retail values too" chains onto the white-label clause that follows "only with the Advanced hardening below". So the new rows can be read as Advanced-only. The explicit-range rule makes this harmless for the size, but not for M6's other fields.
  - "A range the boot ROM refuses ... is condemned" assumes that a retail SeedHammer image ships no partition table restricting NSBOOT access. If one ships, every genuine unit is condemned at provisioning. H0's raw read records OTP only.
- **Fix.**
  - Move the `FLASH_DEVINFO` sentence before "and, only with the Advanced hardening".
  - Add to H0 (plan) and mark *inferred* in the spec: "a retail unit's flash reads and erases over the explicit range in BOOTSEL without refusal".

## Nit

- **N1.** Header L58-61: the Draft 20 note sits between Draft 18's and Draft 19's, breaking chronological order. Draft 19's note lacks its hash "Draft 19 is 818a4fe", which the other entries carry.
- **N2.** The consent-now prints aren't spelled out (L1363-1367; §10.2 L1545). Under a recorded `--reorder-slot`, every later hand-out prints "deposit before <date> or the order inverts". When the tip is already inside the inverted interval, it also prints "the order of paths is already inverted for a deposit now: ..." (mr1 §6, owner rulings 22:41 and 22:59: "keep warning at every hand out"; "the flag must not hide that the tip has entered the inverted interval"). §10.2's "Every mr guardrail is shown with mr's text" covers this. Receive could say so explicitly now that the fold makes a stored consent the normal path: "every line mr's hand-out prints is shown with the address". The kind label "later-deposit reorder" also omits the at-tip inversion (R18-M1, unfolded).
- **N3.** The fold left more long unwrapped lines, the same kind as R18-N2: L361-362, L1374 and L1623 ("... (§7) [R18-I2]. This is how a user returns ...").

## Totals

0 Critical / 0 Important / 7 Minor / 3 Nit.
