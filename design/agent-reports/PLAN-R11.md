# Plan review R11 (re-check of draft 8, 529fc08)

Tally: 0C/1I/7M/5N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 529fc08 (draft 8), against the diff
from 20c7716, the R10 table in §10, `PLAN-R10.md`, the UI brainstorm ruling of
2026-10-05 04:00Z (scratchpad copy `ruling-0400.md`), Brian's decisions of 03:51Z (as
summarised in the review brief), and UI spec draft 22 (`design/SPEC_ui_refugium_wallet.md`
at 529fc08, §4.3, §4.4, §4.6.2).

## External facts checked

- **pico-sdk `otp_data.h`.** I fetched it from raw.githubusercontent.com at `master` and
  at `079c6f3`. The two files are byte-identical, so §3b's pin resolves. Every bit
  position and name in §3b that I sampled matches the header:
  - `CRIT0`: `ARM_DISABLE` 0, `RISCV_DISABLE` 1, mask 0x3, rows 0x038 to 0x03f (R1 to
    R7).
  - `CRIT1`: `SECURE_BOOT_ENABLE` 0, `SECURE_DEBUG_DISABLE` 1, `DEBUG_DISABLE` 2,
    `BOOT_ARCH` 3, `GLITCH_DETECTOR_ENABLE` 4, `GLITCH_DETECTOR_SENS` 6:5, mask 0x7f,
    rows 0x040 to 0x047.
  - `BOOT_FLAGS0` (0x048 to 0x04a, mask 0x3ffffe): 1 `ENABLE_BOOTSEL_LED` through 21
    `DISABLE_SRAM_WINDOW_BOOT` exactly as listed, including 5 `FLASH_DEVINFO_ENABLE`,
    13 `DISABLE_OTP_BOOT` and 14 `ENABLE_OTP_BOOT`. Bit 0 and bits 23:22 are unnamed.
  - `BOOT_FLAGS1` (0x04b to 0x04d, mask 0x0f0f0f): `KEY_VALID` 3:0, `KEY_INVALID` 11:8,
    `DOUBLE_TAP_DELAY` 18:16, `DOUBLE_TAP` 19. The unnamed bits are 7:4, 15:12 and
    23:20, as listed.
  - `FLASH_DEVINFO` 0x054 (ECC): `CS1_GPIO`, `D8H_ERASE_SUPPORTED`, `CS0_SIZE`,
    `CS1_SIZE`.
  - `USB_BOOT_FLAGS` 0x059 to 0x05b: white-label valid bits 15:0,
    `WHITE_LABEL_ADDR_VALID` 22, `DP_DM_SWAP` 23. `USB_WHITE_LABEL_ADDR` is 0x05c.
  - `BOOTKEY0_0` is 0x080 and `BOOTKEY3_15` is 0x0bf (16 ECC rows per key).
  - `PAGE0_LOCK0` is 0xf80 (`KEY_W` 2:0, `KEY_R` 5:3, `NO_KEY_STATE` 6, R1 15:8, R2
    23:16). `PAGE0_LOCK1` is 0xf81 (`LOCK_S` 1:0, `LOCK_NS` 3:2, `LOCK_BL` 5:4, R1, R2).
    `PAGE63_LOCK1` is 0xfff.

  The bit facts in §3b are **correct** against the header.
- **RP2350 datasheet.** I could **not** read it. `datasheets.raspberrypi.com`,
  `pip.raspberrypi.com` and `www.raspberrypi.com` were each refused at CONNECT by the
  egress proxy (403, organization policy). §3b's datasheet TODO therefore stays
  unverified here as well.
- The classification is internally consistent with the provisioning writes:
  - Every bit that provisioning writes is a **fixed** bit with a stated provisioned
    value. These are slot-1 `BOOTKEY1` rows, `KEY_VALID` bit 1, `DISABLE_OTP_BOOT`,
    `KEY_INVALID` bits 10 and 11, and the page locks.
  - No write touches a revision bit or an unclassified bit.

  The defects in the prefix rule are in its granularity and its ordering (M2), not in
  the classes.

## Fold faithfulness, in brief

The 04:00Z ruling's items 1, 3 to 6 and 8, and the 03:51Z decisions, are carried
through these sections:
- S3: one pinned key hash in signed data; append-only pair records; superset test.
- S4: accepted-key rule; prefix rule; "BOOTSEL not seen" wording at the image check;
  (a) and (b) folded into the OTP-mismatch row; the new "pair unknown" row; the
  offline custody row and the rogue-key branch; the online exposure question.
- §3a; A7; A9.
- E4a and E4b: the split, consistent in §4, §6, F9, S7, risks 1 and 2, and §9 items 2
  and 13.
- H0: `CRIT0`, all `BOOT_FLAGS1` copies, the boot-key rows, and #4's first read.
- R2 and R3 (#4 under S7's release), §7, and risks 2, 4, 14 and 15.

Item 7 (every Coldcard model) is in §3a and H0. The UI spec agrees on §4.3 (models,
04:00Z), §4.4 (per-bit split, prefix rule, the OTP-mismatch row with custody and
image-suspect follow-up, the "pair unknown" and "BOOTSEL not seen" picks) and §4.6.2
(append-only records). No "E4" reference without a or b remains outside §10's
historical rows.

§6's table matches the Depends lines, with one exception (S4 and §9 item 10, I1), and
the table itself has no cycle. The cycle is in S4's Done-when (I1). Item 2's source
requirement is not met and is misrecorded (M1).

---

## Important

**R11-I1. S4's Done-when requires a run under S7's release, but S7 depends on S4.
Provisioning SeedHammer #4, an irreversible step, has no owning phase.**
- Locations:
  - S4 L959-962: "S7's Sitting release v1 pins E4b's new offline key; S4's real-board
    run under that release, R2 and R3 use new sealed SeedHammers … SeedHammer #4
    first".
  - S4 Depends L1035: "the run under the release, #4's pair recorded, §9 item 10".
  - S4 Done-when L1069: "and, under the release that pins E4b's new key, on SeedHammer
    #4".
  - §6 S4 row L1249 (no E4b, no S7, no §9 item 10).
  - §6 S7 and U4 rows; §6 no-cycle note L1266.
  - R2 Depends L1168: "§9 item 10 (SeedHammer #4 provisioned under E4b's key)".
  - §7 L1310-1311.
- Evidence:
  - Only one release pins E4b's key. F9 (L578) signs rehearsal releases under
    `846aa289…` and only "the release S7 pins" under E4b's key. S3 (L902-903) says
    "rehearsal builds `846aa289…`, S7 E4b's new key". "That release" is therefore S7.
  - S7 Depends U4 (L1090, §6 L1252), and U4 Depends S4 (§6 L1258). S4 cannot be Done
    until S7 exists, and S7 cannot exist until S4 is Done.
  - Neither S4's Depends line nor §6 lists E4b or S7, so the edge table hides the cycle.
    §6's S4 row also omits the "§9 item 10" that S4's Depends line names.
  - Brian's 03:51Z decision provisions #4 with the new key under a typed go-ahead that
    names its CHIPID. That act appears only in a Done-when clause of S4, in §7's prose,
    and as the parenthesis of a settled *decision* in R2's and R3's Depends (§9 item 10
    is settled and gates nothing). No phase has Depends (S7 signed, E4b, #4's pair in
    S7's reference data), Delivers or Done-when for it.
- Why Important: by the plan's own process, a phase that cannot reach Done blocks every
  phase downstream of it (S5, U4, S7, R1, R2). The step left without an owner is the
  irreversible OTP burn on the only v1 board.
- Fix: take the #4 clause out of S4's Done-when and S4's Depends. Add a step, for
  example **S7b. Provision SeedHammer #4 under S7's release**:
  - Depends: S7, E4b, and H0 with #4's pair recorded in S7's reference data.
  - Irreversible: typed go-ahead naming #4's CHIPID.
  - Done when: the image check passes under S7's release.

  Make R2 and R3 depend on S7b instead of "§9 item 10". Update §6, §7 and the no-cycle
  note.

## Minor

**R11-M1. §3b's source does not meet ruling item 2, and the R10-M3 fold row records a
ruling clause that exists nowhere else. The UI spec misstates both where the table is
and what it is sourced from.**
- Locations:
  - §3b L221-230 (TODO: the datasheet was not fetched; "the UI brainstorm thread
    decides whether this source suffices").
  - §10 R10-M3 row L1738: "per UI brainstorm ruling 2026-10-05 04:00Z, sourcing note
    the header is the source and H0 checks the table against the datasheet before S4
    ships".
  - UI spec §4.4 L368-370: "The bit table lives in the plan's §3a, taken from the
    RP2350 datasheet's OTP section".
- Evidence:
  - Ruling item 2 says: "Derive the bit lists from the RP2350 datasheet's OTP register
    section (authoritative text, not the draft) and cite the section". The ruling has
    no "header is the source" note and no "H0 checks against the datasheet" step.
  - Neither H0 nor S4 carries a datasheet check. So the fold row contradicts §3b's TODO,
    which leaves the question open, and attributes to the ruling a rule it does not
    state.
  - The table is in §3b, not §3a, and it is not taken from the datasheet.
  - §3b also states as fact that the header is "generated from the same register
    description as the RP2350 datasheet's OTP data list". The header says only "THIS
    HEADER FILE IS AUTOMATICALLY GENERATED", so this is *inferred*.
  - I confirm the header's bit facts (above). I could not reach the datasheet either.
- Fix:
  - Correct the R10-M3 fold row to match §3b's TODO.
  - Either give the datasheet check an owner (for example H0 or S4, before S4's tests
    are written, citing the section number) or get the thread's ruling that the header
    suffices.
  - Mark the "same register description" sentence *inferred*.
  - Ask the spec thread to change "§3a" to "§3b" and to name the actual source.

**R11-M2. The prefix rule has no stated granularity, and its "fixed order" differs
between the plan and the spec. Honest interruptions can be condemned, and some
accepted prefixes have no provisioning branch.**
- Locations:
  - S4 L948-953: "any prefix of the provisioning writes in their fixed order (slot-1 key
    rows, slot 1's valid bit, `DISABLE_OTP_BOOT`, Advanced `KEY_INVALID` 0xC, page
    locks)".
  - S4 Done-when L1058-1060.
  - E3a L513-514: "an injected unequal copy that the check refuses".
  - UI spec §4.4 steps 3 and 5 (L464-475) and its interrupted-run example (L450-452).
- Evidence:
  - **Granularity.** Each listed write spans several rows or copies: 16 key rows, three
    `BOOT_FLAGS1` copies for the valid bit, three `BOOT_FLAGS0` copies for
    `DISABLE_OTP_BOOT`, and up to 128 lock rows. A run cut between copies leaves unequal
    redundant copies. E3a's check refuses that, and the spec's precheck condemns
    "anything else". A run cut partway through the key rows leaves a partial hash. The
    plan does not say whether these states are prefixes. During a run, the spec repairs
    "an intended flag bit missing in one copy" (L504-505), but on a re-run the precheck
    condemns the same state.
  - **Optional step.** `KEY_INVALID` 0xC is Advanced. A run without it, cut after the
    page locks, is not a prefix of the list as written, because it skips a step. The
    precheck cannot know which profile the earlier run used, so the rule needs both
    sequences.
  - **Page locks.** The spec's provisioning steps 1 to 6 contain no page-lock write.
    The plan puts one last in the order. The inventory records `PAGE1/2_LOCK1 =
    0x040404` (the retail value, `PLAN-R4-B.md` L143; `UI-R12-A-facts.md` L90) on
    boards already keyed by the runbook. If the runbook's values equal retail, the
    step is empty. Ruling item 3 says "Plan and spec state the same rule", but the two
    texts define different orders.
  - **Missing branch.** Spec step 3 handles slot 1 empty, or the pinned hash with its
    valid bit clear. The prefix rule also accepts the pinned hash with the valid bit set,
    and with `DISABLE_OTP_BOOT` and so on. No step says how provisioning continues from
    those states (verify and skip).
- Fix: in S4 and in the spec:
  - define a prefix per row and per copy, with a step's copies written in a fixed order;
  - accept both sequences, with and without `KEY_INVALID`;
  - state whether provisioning writes any lock bit, and if not, drop page locks from the
    order;
  - say that each step whose state the precheck finds already complete is read back and
    skipped.

  Add to S4's Done-when one prefix cut between copies, accepted.

**R11-M3. §3b gets the slot-1 valid bit of #1 to #3 wrong. The prefix rule silently
widens Brian's 03:51Z wording, and the R9 fold row still carries that wording.**
- Locations:
  - §3b `KEY_VALID` row L242: "slot 1 clear (on #1 to #3, as H0 reads it)".
  - §10 L1726: "slot 1 empty or that hash with valid bit clear".
  - S4 L953-954: "SeedHammer #1 to #3 go through Refugium's provisioning like any other
    board under a build that pins `846aa289…`".
- Evidence:
  - The hardware inventory records the three bench boards with `KEY_VALID = 0x3`, slots
    0 and 1 (`UI-R10-A-facts.md` L297; `UI-R11-A-facts.md` L228; `UI-R7-B` quoting
    HWINV L76-89). On #1 to #3, slot 1's valid bit is **set**.
  - Under Brian's wording as recorded ("valid bit clear"), the precheck would condemn
    #1 to #3. They pass only because the 04:00Z prefix rule accepts key plus valid bit,
    plus `DISABLE_OTP_BOOT` for #1 after E3b.
  - The plan relies on that wider rule for S4's development-build run on #2, but says
    nowhere that 04:00Z widens the 03:51Z text.
- Fix:
  - §3b: "slot 1 set on #1 to #3 (inventory `KEY_VALID` 0x3)".
  - Mark the R9 row's "with valid bit clear" as replaced by the 04:00Z prefix rule.
  - If Brian meant to exclude a set valid bit, put the conflict to him, since it decides
    whether #2 can host S4's real-board run.

**R11-M4. S4's Done-when calls a non-pinned slot-1 hash "refused". Under the prefix rule
and the image check it is condemned.**
- Location: S4 Done-when L1050-1051: "a board whose slot 1 holds a hash other than the
  one the release pins refused (at the precheck and at the image check …)".
- Evidence:
  - At the precheck, a non-pinned key is neither the retail state nor a prefix, and
    "anything else condemns" (L951-952; UI §4.4 L450-453).
  - At the image check, it is a fixed-bit difference: (a), the OTP-mismatch row,
    condemned (L987-989; UI L614-616).
  - "Refused" is the outcome kept for a pair unknown to the release. That is the case
    of #1 to #3 if they are ever connected under a v1 release.
- Fix: replace "refused" with "condemned", with the exposure rule of the OTP-mismatch
  row.

**R11-M5. A7 says the image-check menu gains "one new row", but the spec now also lists
"BOOTSEL not seen" as an image-check pick.**
- Locations:
  - A7 L742-744: "the one new row is the pair unknown to this release".
  - S4 L995-996.
  - S4 Done-when: "S4's failure rows and A7's menu ids are the same set".
  - UI §4.4 L581 ("Failures, each a pick in the check's fixed menu") and L590-592
    ("BOOTSEL not seen: no seed and no plates …").
- Evidence:
  - R10-M5 recorded that the spec's image-check Failures had no "BOOTSEL not seen" row.
    Ruling item 4 added its text, and the spec placed it as a pick.
  - Item 5's "the one new row" concerns the mismatch rows, but A7 states it as the
    whole menu delta.
  - A9's "per image-check failure row's outcome" tests need to know whether the
    BOOTSEL row is a pick and what it records (nothing, or unprovisioned).
- Fix: A7 lists "BOOTSEL not seen (image check)" as a menu row with its own id, or says
  it records no outcome and is not a pick. If it is not a pick, the spec thread aligns
  L581.

**R11-M6. Fail-closed fixed bits are evaluated before the pair. A genuine new retail
revision is therefore condemned, not "not provisioned", and the plan has no rule for
H0 reads that disagree on a fixed bit.**
- Locations: §3b (unclassified bits fixed at "H0's value"); S4's precheck order (fixed
  bits, then the pair); risk 9.
- Evidence:
  - Every unclassified bit has one revision-independent retail value, taken from H0's
    reads of #1 to #4.
  - Suppose a later SeedHammer batch or board version differs in a factory flag, such as
    `ENABLE_BOOTSEL_LED`, `DOUBLE_TAP`, a `CRIT0` bit or a `BOOT_FLAGS0` bit 0/22/23.
    The precheck condemns it under "Someone has changed this SeedHammer", before it
    reaches the pair. Yet the 03:07Z and 03:55Z rulings make an unknown revision "not
    provisioned, not condemned".
  - §3b says "Retail values are H0's raw reads", but #1 to #3 are not retail (slot 1 is
    keyed), and the plan does not say which units define the fixed values. Nor does it
    say what H0 does when its reads disagree on a fixed bit.
- Fix (send to the UI brainstorm thread): either
  - a fixed-bit difference only in unclassified bits, on an unrecorded pair, is "not
    provisioned"; or
  - unclassified bits are reference data per pair.

  In both cases, H0 states that fixed retail values come from units whose inventory
  shows no write to those bits, and that a disagreement among them blocks the pair's
  record.

**R11-M7. E4a's Model B includes "rotation", but under "one fork key per release" a
rotated release condemns every engraver already provisioned.**
- Locations: E4a L525-526 ("who holds the fork key, rotation, revocation"); S4 accepted
  key L954-958; UI §4.4 L376-378.
- Evidence:
  - A later Sitting release that pins a new key reads the old key in slot 1 of every
    provisioned engraver.
  - The image check treats that as an OTP mismatch: condemned, with the exposure
    question for engravers that took seeds.
  - Rollback to the older release is refused (S3).
- Fix: E4a's Model B says what rotation means for provisioned engravers. For example:
  rotation needs new SeedHammers, or a release may also accept a named predecessor key
  for engravers already in the registry, which needs a ruling. Or Model B states that
  v1 has no rotation.

## Nits

**R11-N1. Superseded fold rows are still unmarked (R7-M7 convention).**
- L1520 (R1-A m7) quotes §7 text ("only in slot 2 …") that no longer exists.
- L1722 (R22-M6) says the image-check row "keeps 'engrave public plates only'", which
  04:00Z item 4 replaced.
- L1724 says "§9 item 10 stays open", which 03:51Z replaced.
- L1726 says "valid bit clear" (M3).

**R11-N2. S3's Done-when misses two of S3's new rules, and the spec's manifest
description leaves their place open.**
- The superset test is in S3's Delivers (L909-910) but not in its Done-when list.
- No Done-when row shows that the pinned key hash is read only from signed data (for
  example, a tampered key hash refused).
- Erratum 12 and UI §4.6.2 L826-827 list the manifest's fields without the pinned key
  hash or the reference data. Say whether they sit in the signed manifest or inside the
  hashed image.

**R11-N3. A3b's Done-when replays "H0's transcripts for each call" without saying "for
each model v1 lists".** Ruling item 7's note that the Mk5 on EDGE 6.6.1X already passed
M15's Q4 is not recorded either (H0 could cite it).

**R11-N4. R2 provokes "every step-7 failure branch", including the condemned outcomes,
while #4 is the only v1 board for R2 and R3.**
- R2 should say where the provoked condemnations are recorded: in a rehearsal profile,
  so #4's registry state stays provisioned for R3, or on a second unit.
- H0 also does not name the host for #4's first read (#4 later engraves R3's mainnet
  seeds; the spec keeps engravers off every computer but the offline one).

**R11-N5. A9's registry bullet (L779-787) has continuation lines with no indent.** In
Markdown this can end the list item early. Re-indent them.
