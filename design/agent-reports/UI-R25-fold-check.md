# UI spec fold check R25 (re-check of draft 22, 7912ec7)

Tally: 0C/1I/5M/7N

Reviewer: independent adversarial fold check. Scope: `git diff 529fc08 7912ec7 --
design/SPEC_ui_refugium_wallet.md`. The diff folds:
- R24 (`UI-R24-fold-check.md`: 1 I / 4 M / 6 N);
- the 04:00Z sourcing note (bit positions from pico-sdk `otp_data.h`; plan H0 checks the
  table against the datasheet);
- the UI brainstorm ruling of 2026-10-05 04:15Z, items 1 to 6, read from the scratchpad
  copy `ruling-0415.md`, with `ruling-0400.md` for context.

I read the diff against the whole of §4.4, §4.6.2, §8, §13, §15 and the header. I also
read plan draft 8 (`IMPLEMENTATION_PLAN_mr_gui_v1.md`): erratum 12, §3a, §3b, H0, A7, A9,
S3, S4, S7, S7b, R2, R3, §6, §7 board table and §9.

Line numbers are the spec at 7912ec7 unless marked "plan".

Two open questions are already with the owner, and I do not count them again:
- the menu id for the retired-key outcome;
- how the precheck treats a retired key whose valid bit is set.

## Answer

Most folds are faithful and land where §15 says they do.

- **Header (L91-94) and §15 R24 table (L2076-2094).** They cite R24's tally and the
  04:15Z topics. Every R24 row is present. R24-M4 is correctly marked plan-side: plan S4's
  Done-when now says "condemned … R11-M4".
- **Expected OTP state (L370-376).**
  - Unclassified bits are revision bits: recorded per pair, never written, and not fixed
    at retail. A new revision that differs in such a bit is refused, not condemned. This
    replaces the 04:00Z fail-closed rule (04:15Z item 4).
  - The bit table is cited as plan §3b [R24-M1].
  - The source is pico-sdk `otp_data.h` at master 079c6f3, with H0 checking it against
    the datasheet before S4 ships [R24-M2, sourcing note].
- **Fixed rows (L385-386).** A later release may retire fork keys by listing them in its
  signed data (04:15Z item 5).
- **Two-read rule (L410-414).**
  - The two reads define every revision bit.
  - #1 to #3 qualify.
  - If the reads disagree, a third sealed unit is read, then Brian rules (item 4).
- **Precheck, step 1 (L454-482).**
  - The retail state has slot 1 empty, and the pinned hash counts as a prefix [R24-N3].
  - The fixed order matches item 3 exactly: key rows; `KEY_VALID`; image install (no OTP
    write); `DISABLE_OTP_BOOT` ×3; Advanced `KEY_INVALID`; page locks.
  - Prefixes are counted per row write, including partly written copies.
  - The resume rule and "a set bit outside the target condemns" are stated.
  - A valid bit set with other key rows is sub-id (i).
  - A complete sequence goes to the image check.
- **Step 3 (L486-492).** Partly written key rows are completed. The "pinned hash, valid
  bit already set" branch is present, and its widening of 03:51Z is stated.
- **Step 5 (L496-502).** The page-lock write exists only where the provisioned value
  differs from retail, and is removed if H0 confirms they are equal. It is placed last,
  which matches item 3. Locks written after the `BOOT_FLAGS` writes are also correct for
  the hardware, since the `BOOT_FLAGS` rows sit in OTP page 1.
- **"Retired" paragraph (L540-561).**
  - Exposure is handled by sub-id.
  - The image-suspect follow-up for a rogue key is kept "whatever the registry says"
    (04:00Z item 6 intact).
  - The retired-key exception (no public plates) is present.
- **Image-check Failures (L612-671).**
  - The whitespace line is gone [R24-N1].
  - The new retired-key row has the ruling's text.
  - One OTP-mismatch row has three sub-ids. The offline row shows the sub-id by name; the
    online menu asks for it, and "Not sure" means (i).
  - (iii) carries (a), (b) and the unreadable row, with the exposure question counted
    from the last passing check.
  - Both flash rows point to (ii).
- **§4.6.2 "Later releases" (L874-884).**
  - The append-only sentence is now outside the parentheses [R24-N2].
  - The retired-keys list is carried in signed data.
- **§8.**
  - Step 6 "BOOTSEL not seen" has the image check's next action [R24-N6].
  - Step 8 offers "another of the v1 Coldcard models … never the model that refused"
    [R24-N5].
- **§13.** "Moving existing engravers to a new fork key in slot 2" is a later design
  item. This matches plan §9 item 15, which the ruling asks for.
- **Rules from earlier drafts.** These are intact:
  - unrecorded pair refused at the precheck and the image check;
  - (b) before (a);
  - custody rule;
  - the BOOTSEL-not-seen texts in provisioning and at the image check;
  - append-only pair records.
- **References.** Plan §3b, H0, A7, S7b and §9 item 15 all exist. Plan §6 lists S7b
  (S7, E4b, H0) and R2/R3 → S7b. The graph has no cycle: S4 → U4 → S7 → S7b → R2 → R3,
  and S4 no longer depends on any S7 output.

The findings below are one Important and five Minors. Three of the Minors are plan-side.

## Findings

### Important

- **R25-I1. The retired-key row has no precedence over a rogue key or another
  mismatch on the same engraver** (L643-647, L656-657, L557-559; plan S4 L1033-1037,
  Done-when L1112).
  - The new row says: "Slot 1 holds a fork key the running release retires: retired,
    not condemned … Any other key there is sub-id (i)".
  - "Any other key there" covers only slot 1. Neither document says what happens when an
    engraver with a retired slot-1 key also has another fault:
    - a key hash in slot 2 or 3;
    - a valid bit outside the expected state;
    - a fixed or revision bit that differs;
    - an unknown image.
  - The menu lists the retired row before the OTP-mismatch row and states no evaluation
    order. An implementer can therefore return "retired" and stop.
  - "Retired" records no exposure, so a rogue key on that unit would never reach (i).
  - Why this matters: (i) exists because a burned key means every seed typed into the
    unit since provisioning is exposed. A retired-key engraver did take seeds under the
    earlier release, which is exactly when a rogue key could have been burned. Reporting
    "retired" would leave those seeds treated as safe. This is the same class of
    fund-safety gap as R24-I1.
  - The ruling's wording ("An engraver whose slot 1 holds a retired key is RETIRED …
    Any other key is sub-id (i)") does not settle this case.
  - The plan's Done-when tests only "an engraver with a retired key retired at the image
    check", with nothing else wrong.
  - Fix, which needs a ruling or a confirming note:
    - "retired" applies only when every other fixed and revision bit and the flash map
      match the provisioned state, with slot 1's pinned-hash comparison replaced by
      membership in the retired list;
    - any other difference takes its own sub-id;
    - S4 adds a test: a retired key plus a slot-2 key gives sub-id (i).

### Minor

- **R25-M1. The resume rule is phrased per row, but the rows provisioning writes
  carry revision bits** (L468-471, L454; plan S4 L990-992; plan §3b table).
  - The rule: "A step is resumable when every bit already set in the rows it writes is
    also set in its target value … a set bit outside the target condemns."
  - Under 04:15Z item 4, unclassified bits are revision bits. Plan §3b (verified against
    `otp_data.h`) classes these as revision bits:
    - `BOOT_FLAGS0` bits 1-12 and 15-21, including `FLASH_DEVINFO_ENABLE` (bit 5);
    - `BOOT_FLAGS1` `DOUBLE_TAP`/`DOUBLE_TAP_DELAY` (bits 19:16).
  - Those rows are exactly the ones the `DISABLE_OTP_BOOT`, `KEY_VALID` and Advanced
    `KEY_INVALID` steps write.
  - Example: take a retail unit whose recorded pair has `FLASH_DEVINFO_ENABLE` or
    `DOUBLE_TAP` set, interrupted after one `BOOT_FLAGS0` copy. Read literally, the rule
    finds a set bit outside the step's target and condemns. That contradicts the
    accepted-prefix rule.
  - It also undercuts item 4's "refused, not condemned" for a new revision that differs
    in such a bit, because the fixed check runs before the pair check.
  - Under 04:00Z's fail-closed rule the per-row wording worked: unclassified bits were
    fixed at retail and so part of the target. The 04:15Z change broke it.
  - Plan S4 says "evaluates the fixed bits", which suggests the intent; the spec says
    "the fixed rows".
  - Fix, in both documents:
    - "every **fixed** bit already set in the rows it writes";
    - revision bits in those rows are judged only against the pair's record, after the
      pair check;
    - spec step 1 should read "fixed bits" for "fixed rows".

- **R25-M2. Sub-id (ii)'s exposure rule is circular** (L635-642, L665-666, L551-552; plan
  A9 L808-809).
  - The flash-mismatch row says an unknown image "is treated as a rogue key: sub-id (ii)
    of the OTP-mismatch row below". (ii) says "(the flash rows above): their exposure
    rule, unchanged". The "Retired" paragraph says "(i) and (ii) by their own rule".
    Plan A9 defers to "the spec's existing exposure rule for that case".
  - Before this fold, the rule *was* "treated as a rogue key below", meaning the rogue-key
    paragraph: every seed since provisioning is exposed, plus the image-suspect follow-up.
  - Now "rogue key" is (i)'s name. The phrase "treated as a rogue key: sub-id (ii)"
    therefore reads as a contradiction, and no sentence states (ii)'s exposure window.
  - It is also unclear whether (ii) shows the image-suspect follow-up.
  - Fix:
    - give (ii) its own sentence: "exposure as (i): every seed since provisioning,
      decided by itself", and say whether the follow-up appears;
    - change "treated as a rogue key" in the flash row to "decides exposure as (i)
      does";
    - mirror the change in A9.

- **R25-M3 (plan-side). Plan S4 keeps the retired 04:00Z fail-closed sentence** (plan
  L971-972).
  - The plan says: "classed per bit in §3b, where any bit not yet classified is fixed at
    its retail value (UI brainstorm ruling 2026-10-05 04:00Z)".
  - This contradicts plan §3b (L222-226), plan §3a's white-label row ("every bit not
    otherwise classified" is revision) and spec L370-376. The plan's own R11-M6 fold row
    lists only §3b and §3a, so S4 was missed.
  - Fix: replace the clause with 04:15Z item 4.

- **R25-M4 (plan-side). Plan S4 and A9 still ask the exposure question for every
  condemned CHIPID that has taken seeds** (plan S4 L1020-1023; A9 L810-811).
  - S4 says: "Whenever a condemned outcome is recorded for a CHIPID, the online app asks
    the exposure question if A9's registry shows that CHIPID has taken seeds."
  - A9 lists the three sub-ids, then still ends with "the app asks the exposure question
    if so".
  - Both contradict spec L549-553 and the 04:15Z ruling. Under the spec, (i) and (ii)
    decide exposure by themselves, and only (iii) asks the question.
  - This is the R24-I1 fund-safety gap, closed in the spec but still written into the
    plan text the implementer follows.
  - Fix: "handles exposure by the sub-id: (i) and (ii) by their own rule, (iii) by the
    exposure question".

- **R25-M5 (plan-side). Two plan S4 Done-when items contradict each other on a
  retired key** (plan L1095-1098 and L1112).
  - The first says "a board whose slot 1 holds a hash other than the one the release
    pins condemned (at the precheck, and at the image check by the OTP-mismatch row …)".
    A retired key is "a hash other than the one the release pins".
  - The second says "an engraver with a retired key retired at the image check".
  - Fix: scope the first item to "a hash neither pinned nor retired" at the image check.
    The precheck half waits on the owner's open question.

### Nits

- **R25-N1. Comparisons on partly written key rows must use the raw row.** The
  boot-key rows are ECC rows: `otp_data.h` says "Bits 15:0 of SHA-256 hash of boot key 0
  (ECC)", and BOOTKEY0_0 to BOOTKEY3_15 occupy 0x080 to 0x0bf, 16 rows per slot.
  - "Every bit already set … also set in its target value" (L469-470) and step 3's
    "partly written (every set bit also set in the pinned hash)" (L487-488) only make
    sense on the raw 24-bit row, including its ECC/BRBP bits. A partly programmed ECC
    row does not read back as a meaningful 16-bit value.
  - Completing such a row needs a raw write.
  - Name the raw comparison here, or leave it to S4 with a pointer (*inferred* tool
    behaviour; S4 confirms).

- **R25-N2. The retired-key open question is narrower than the case.** The owner
  question covers a retired key with its valid bit **set**.
  - A unit interrupted under an earlier release, with the retired key fully written and
    its valid bit **clear**, falls under "a set bit outside the target condemns" (L471).
    So it is condemned at the precheck although it never took a seed.
  - Fold this into the same question.

- **R25-N3. §4.6.2's manifest description omits the retired-key list** (L866-873).
  - The parenthesised manifest contents (version, N, image hash, pinned fork image hash,
    accepted earlier fork releases) and "N, the hashes and the accepted list are read
    only from the signed manifest" do not name these items:
    - the retired-key list;
    - the pinned fork key hash;
    - the reference data.
  - Plan erratum 12 and S3 list all of them, and S3 tests the retired list for tampering.
  - L884 says "in its signed data", so this is consistent, but the "read only from the
    signed manifest" sentence should name the retired list.

- **R25-N4. §8 step 8 hard-codes "(Mk4, Mk5, Q)"** (L1608). Under 04:00Z item 7, H0
  removes any model it cannot confirm. Write "another of the v1 Coldcard models (§4.3)"
  so the list lives in one place.

- **R25-N5. Precheck faults have no sub-id display rule** (L472, L478-482).
  - Step 1 labels one precheck fault "sub-id (i)", but only the image-check row "shows
    the sub-id by name".
  - Normally a precheck-condemned CHIPID has no seeds, so this is harmless. But a
    provisioned unit with extra writes (complete sequence plus a slot-2 key) is not a
    prefix and is condemned at the precheck while the registry shows seeds. The online
    menu then asks for a sub-id the offline screen never showed.
  - "Not sure" gives (i), which is fail-safe. Still, say that the precheck screen names
    (i) for that fault, or that precheck faults record as (i).

- **R25-N6. The "Retired" quote conflicts with the retired-key row's text.** L540's
  "Retired means: 'This SeedHammer may still engrave public plates …'" is the generic
  text. The retired-key outcome engraves no public plates (L557-559, L645-646).
  - State that the retired-key row shows its own text in place of the generic quote.

- **R25-N7 (plan-side). Plan §9 item 13 lists the go-ahead OTP writes as "(E3b, S4, R2,
  R3)"** (plan L1458).
  - Since 04:15Z, #4's provisioning is S7b, which carries its own go-ahead. R2 and R3 no
    longer burn OTP on #4, because the destructive rows run on a mimic.
  - Add S7b to the list, and check whether R2/R3 belong there.

## Agreement with plan draft 8

- **S3:**
  - retired-key list in the signed manifest, with a tamper test;
  - the append-only superset test;
  - the pinned key hash.
  These match 04:00Z item 8, 04:15Z item 5 and spec §4.6.2.
- **S4 precheck:** the fixed order, per-row-write prefixes, resume rule, valid-bit-set
  branch, sub-id (i) and complete sequence match spec step 1 word for word. R25-M1
  applies to both documents.
  - Stale: the unclassified-bit clause (R25-M3) and the exposure sentence (R25-M4).
  - Contradictory Done-when items: R25-M5.
- **S7b:** depends on S7, E4b and H0, and needs a typed go-ahead naming #4's CHIPID and
  each step. S4's Done-when drops the #4 run ("#4 under the release is S7b's"). R2 and R3
  depend on S7b. §6 has no cycle. This matches 04:15Z item 1.
- **§3b and H0:**
  - unclassified bits are revision bits;
  - #1 to #3 qualify;
  - third unit, then Brian;
  - H0 checks against the datasheet before S4;
  - #4's first read on the offline computer by the button.
  These match items 4 and 6 and the sourcing note.
- **A7:** three sub-ids, each with its own id; "not sure" maps to (i) with a test; its
  own rows for "pair unknown" and "BOOTSEL not seen". This matches item 2.
  - A7 has no retired-key row: this is the owner's open question.
- **A9:** the sub-id list matches, but see R25-M2 and R25-M4.
- **R2:** #4 runs only the passing path and non-destructive refusals, and destructive
  rows run on a mimic or the emulator. This matches item 6.
- **§9 item 15:** slot-2 migration is deferred, which matches item 5.

## External facts spot-checked

I fetched pico-sdk `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h` at ref
079c6f3 from raw.githubusercontent.com. The ref resolves, and the file is byte-identical
to the scratchpad copy.

- **Row addresses.** All match plan §3a and §3b:
  - `CRIT0` 0x038-0x03f and `CRIT1` 0x040-0x047 (8 copies each);
  - `BOOT_FLAGS0` 0x048-0x04a and `BOOT_FLAGS1` 0x04b-0x04d;
  - `FLASH_DEVINFO` 0x054;
  - `USB_BOOT_FLAGS` 0x059-0x05b and `USB_WHITE_LABEL_ADDR` 0x05c;
  - `BOOTKEY0_0` 0x080 to `BOOTKEY3_15` 0x0bf;
  - `PAGE0_LOCK0` 0xf80 to `PAGE63_LOCK1` 0xfff.
- **Bit positions.** All match §3b:
  - `DISABLE_OTP_BOOT` bit 13, `ENABLE_OTP_BOOT` bit 14, `FLASH_DEVINFO_ENABLE` bit 5;
  - the other `BOOT_FLAGS0` fields at 1-4 and 6-21, with bit 0 unnamed;
  - `KEY_VALID` 3:0, `KEY_INVALID` 11:8, `DOUBLE_TAP_DELAY` 18:16, `DOUBLE_TAP` 19;
  - `CRIT1` fields 0-6;
  - `CRIT0` `ARM_DISABLE` 0 and `RISCV_DISABLE` 1;
  - `USB_BOOT_FLAGS` `DP_DM_SWAP` 23 and `WHITE_LABEL_ADDR_VALID` 22;
  - page `LOCK1` `LOCK_S` 1:0, `LOCK_NS` 3:2, `LOCK_BL` 5:4, with R1/R2 copies in 15:8
    and 23:16;
  - page `LOCK0` `KEY_W` 2:0, `KEY_R` 5:3, `NO_KEY_STATE` 6.
- **Consequences.**
  - Retail `LOCK1` 0x040404 decodes to `LOCK_NS` = 1 in each copy, which is consistent
    with "LOCK_S, LOCK_BL zero".
  - "16 key rows" per slot is correct.
  - "Three `BOOT_FLAGS1` copies" is correct.
  - "`DISABLE_OTP_BOOT` takes precedence over `ENABLE_OTP_BOOT`" is the header's own
    description.
  - The boot-key rows are ECC rows (R25-N1).
  - "A KEY_VALID bit is ignored if the corresponding KEY_INVALID bit is set" is
    consistent with the Advanced hardening.
- **Not checked.** I did not fetch the RP2350 datasheet. The spec and the plan correctly
  defer that check to H0.
- The GitHub API was not available in this session, so I could not confirm that 079c6f3
  is still on master. The raw fetch at that ref succeeded.

## Findings list

- R25-I1 the retired-key row has no precedence over a rogue key or other mismatch on the same engraver; "retired" could hide sub-id (i) (L643-647; plan S4, Done-when L1112)
- R25-M1 the resume rule is per row, but the rows provisioning writes carry revision bits (§3b); a recorded revision bit set at retail makes an accepted prefix condemn (L468-471; plan L990)
- R25-M2 sub-id (ii)'s exposure rule is circular ("treated as a rogue key: sub-id (ii)" ↔ "their exposure rule, unchanged"); window and follow-up unstated (L635-642, L665-666; plan A9)
- R25-M3 (plan) S4 still says unclassified bits are "fixed at its retail value" (04:00Z), against §3b, §3a and the spec (plan L971-972)
- R25-M4 (plan) S4 and A9 still ask the exposure question for every condemned CHIPID with seeds, against the sub-id rule (plan L1020-1023, L810-811)
- R25-M5 (plan) S4 Done-when: "slot 1 hash other than pinned condemned at the image check" contradicts "retired key retired" (plan L1095-1098 vs L1112)
- R25-N1 partly written boot-key rows are ECC rows; the comparison and completion must be raw (L469-470, L487-488)
- R25-N2 the owner's retired-key question should also cover a retired key with its valid bit clear (condemned at the precheck by L471)
- R25-N3 §4.6.2's manifest list and "read only from the signed manifest" omit the retired-key list (L866-873)
- R25-N4 §8 step 8 hard-codes (Mk4, Mk5, Q), which H0 may shrink (L1608)
- R25-N5 precheck faults have no sub-id display rule for a CHIPID that has taken seeds (L472, L478-482)
- R25-N6 the generic "Retired" quote ("may still engrave public plates") conflicts with the retired-key outcome (L540 vs L557-559)
- R25-N7 (plan) §9 item 13's list of go-ahead OTP writes lacks S7b (plan L1458)
