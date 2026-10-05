# UI spec fold check R26 (re-check of draft 22, 7692576)

Tally: 0C/2I/3M/6N

Reviewer: independent adversarial fold check. Scope: `git diff 7912ec7 7692576 --
design/SPEC_ui_refugium_wallet.md`. That diff folds three sources, recorded in the §15
R25 table:
- R25 (`UI-R25-fold-check.md`);
- the 04:15Z addendum;
- the UI brainstorm ruling of 2026-10-05 04:30Z.

I read the rulings from the scratchpad copies `ruling-0415.md`,
`ruling-0415-addendum.md` and `ruling-0430.md`. I read these parts of the spec:
- the whole of §4.4, including the custody rule at L321-329;
- §4.6.2;
- §8 step 8;
- the header;
- §15.

I read these parts of plan draft 8 (`IMPLEMENTATION_PLAN_mr_gui_v1.md`): §3a (L218),
§3b, H0, A7, A9, S3, S4, S7, S7b and the R12 fold table.

Line numbers are the spec at 7692576 unless marked "plan".

## Answer

Most folds are faithful and land where §15 says they do.

- **Header (L91-98) and §15 R25 table (L2147-2169).** Every R25 row is present. The
  rows marked plan-side (M3, M4, M5, N7) are folded in the plan's R12 table, and the
  plan text now matches:
  - S4 says "every bit not otherwise classified is a revision bit";
  - S4 and A9 handle exposure by sub-id;
  - S4's Done-when scopes the condemned item to "not on the release's retired list".
- **R25-M1 (L482-487).** "Every fixed bit already set" and "a fixed bit set outside the
  target condemns" are in. Revision bits are compared after the pair check. Step 1 reads
  "fixed bits".
- **R25-N1 (L487-490, L518-519).** Raw-row comparison and completion are in, marked
  *inferred*. Confirmed below.
- **R25-N2 and the addendum (L490-494).** A key that exactly matches the retired list,
  with its valid bit set or clear, is refused. The precheck writes nothing, the engraver
  is recorded "Retired (earlier key)", and it has its own pick. Any other non-empty
  slot 1 that is not a prefix of the pinned hash is (i) (L499-501).
- **R25-N5 and 04:30Z item 6 (L475-478).** Precheck faults are shown by sub-id: a key
  fault is (i), a refused flash range is (ii), any other fixed-bit fault is (iii). The
  provisioning failure row for a refused range names (ii) (L566-568).
- **R25-M2 and 04:30Z item 3 (L711-719).** Sub-id (ii) is now defined in full:
  - an unknown image or a refused flash range;
  - exposure decided by itself, from the last passing image check of the CHIPID (none
    if the registry shows none);
  - the image-suspect follow-up always appears.
  Both flash rows now say "sub-id (ii)" (L677, L681), so the circular wording is gone.
- **04:30Z item 4 (L573-580).** There are two registry states, each with its own pick.
- **04:30Z item 7 (L425-435, L505-508).** A variant is refused at the precheck. At the
  image check, any change is (iii). The precheck half of 03:07Z is explicitly replaced.
- **R25-N3 (§4.6.2, L919-924).** The manifest list names the retired fork key hashes,
  and the "read only from the signed manifest" sentence names the retired-key list.
- **R25-N4 (§8 step 8, L1660).** It now reads "another of the v1 Coldcard models H0
  confirmed (§4.3)". §4.3 L255-260 says that H0 removes any model it cannot confirm.
- **R25-N6 (L578-580).** Retired (earlier key) has its own text.
- **Earlier rules intact:**
  - the fixed order;
  - the "valid bit already set" branch;
  - (b) before (a);
  - unrecorded pair refused;
  - the BOOTSEL-not-seen texts;
  - append-only records;
  - "Not sure" maps to (i);
  - (i)'s window ("since provisioning") and its follow-up "whatever the registry says".
  The one exception is M2 below.
- **References.** §4.6.2, §4.3, plan §3b, H0, A7, S4, S7 and S7b all exist. None is
  broken.

The reading I was asked to check is confirmed, and it is the first Important finding.
The image check's retired-key row requires "no flash mismatch". The ruling does not say
this, the plan does not say it, and it makes an honest retired engraver unreachable as
"Retired".

## Findings

### Important

- **R26-I1. "No flash mismatch" is a rule beyond the ruling, and it condemns the
  engravers the retired state exists for** (spec L687-690; §15 L2156; plan S4 L1108-1111).
  - **What the spec says.** The image-check row reads: "This row applies only when every
    other row is at that earlier release's provisioned value: slots 2 and 3 empty, every
    fixed and revision bit as expected, **and no flash mismatch**; anything else takes
    precedence, a rogue key as (i), any other mismatch as (iii)."
  - **What the ruling says.** 04:30Z item 2 says "every other **row** is at that earlier
    release's provisioned value: slots 2 and 3 empty, every fixed and revision bit as
    expected". OTP rows only; flash is not mentioned.
  - **Where the clause came from.** R25-I1's suggested fix, not the ruling.
  - **It is not recorded.** The plan's S4 text (L1108-1111) does not have it. §15's
    R25-I1 row does not record it either.
  - **A normal retired engraver always has a flash mismatch.**
    - It holds the earlier fork image, signed by the retired key.
    - The image check verifies flash against the fork image the *running* release pins
      (L623-625), so the hash differs.
    - The flash row (L665-679) treats this at best as benign, and only if the running
      release lists that earlier hash among its accepted releases. Even then it asks the
      custody question and tells the user to reinstall the pinned image. A pinned image
      signed by the new key cannot boot under the retired key.
    - If the earlier hash is not listed, the image is "unknown", which is sub-id (ii).
  - **Result under the clause as written:**
    - The retired outcome is never reached directly.
    - The precedence clause sends "any other mismatch" to (iii), which asks the exposure
      question. But the mismatch here is in flash, and (ii) and the flash rows already
      own flash mismatches. So the same state now maps to (ii), (iii) or the benign flash
      row, depending on how the clause is read.
    - In the (ii) case, every seed since the last passing check is declared exposed by
      itself. An honest unit is condemned, and its funds are moved or remade.
  - **Why this matters.** It contradicts 04:15Z item 5 ("an engraver whose slot 1 holds a
    retired key is RETIRED at its image check, not condemned") and the addendum's "no
    exposure question". It also causes a false exposure verdict.
  - **Fix.** Drop "and no flash mismatch", so that the spec follows the ruling and the
    plan. Alternatively, ask Brian whether flash state should count, and if so state that:
    - a retired-key engraver's flash is expected to hold an earlier fork image;
    - the retired test is evaluated before the flash rows, or the flash rows defer to it.
  - **Also needed either way.** Say explicitly how the precedence clause's "any other
    mismatch as (iii)" relates to flash mismatches, which are (ii) or the flash row and
    never (iii).

- **R26-I2. The claim "at the image check, any change in a revision bit is (iii)" has no
  data path once a pair has more than one recorded variant** (spec L430-433, L365-369,
  L441-443, L632-634; plan §3b L228-231, S4 L1094-1100).
  - **The ruling and the spec.** 04:30Z item 7 says: "At the image check (provisioned
    board): revision bits were recorded at provisioning, so any change is (iii)". The
    spec copies this.
  - **But the spec records no per-unit revision values:**
    - L365-369 say the expected state needs "no record of a unit's OTP row values";
    - only the pair goes on the check sheet;
    - the image check compares "the revision rows against the record for the pair"
      (L441-443, L632-634).
  - **What variants change.** The same fold creates variants: "a recorded entry … keyed
    by its full revision-bit set under the same pair" (L428-430). Once two variants of
    one pair are recorded, the image check cannot know which one this unit was
    provisioned with.
  - **The attack this opens.** A BOOTSEL host that sets revision bits (0 to 1) to move a
    unit from variant A to a recorded variant B of the same pair:
    - passes (a), because B is a valid record for the pair;
    - passes (b), because the pair is unchanged.
    The plan itself notes that "a move onto another recorded pair … is caught only by
    (b)". A move between variants of one pair is caught by nothing.
  - **Which bits are exposed.** Revision bits include `USB_BOOT_FLAGS` and the white
    label (the USB id BOOTSEL shows), `FLASH_DEVINFO` and leftover `CRIT1` bits.
  - **The guarantee the ruling states does not hold.**
  - **Fix (needs a ruling).** Record the unit's variant at provisioning, either on the
    check sheet or bound into the CHIPID and pair check characters, and have the image
    check compare against that one variant. Or rule that the image check accepts any
    recorded variant of the pair, and drop the "any change is (iii)" claim.

### Minor

- **R26-M1. The precheck's precedence condition for a retired key is undefined, omits
  revision bits, and is missing from the plan's precheck** (spec L495-499; plan S4
  L1041-1044).
  - **The spec's wording.** "This holds only when every other row is at its expected
    value (slots 2 and 3 empty, every other fixed bit as expected)."
  - **The problem.** At the precheck, "expected" means the retail state or a prefix of
    *this* release's writes. A unit fully provisioned under an earlier release has
    `KEY_VALID`, `DISABLE_OTP_BOOT` and possibly page locks set. That is exactly the
    "valid bit set" case the addendum names, and read against retail, those bits are
    faults, which makes it (iii) and condemned.
  - **The two rulings pull against each other:**
    - 04:30Z item 2 says "that earlier release's provisioned value", which would make
      the valid-bit-*clear* case (an interrupted earlier run) a mismatch, so (iii);
    - the addendum says that case is retired.
    The spec's wording resolves neither.
  - **Revision bits.** The precheck omits them, while the ruling says "every fixed and
    revision bit". This is consistent with item 4's order (retired before the pair) and
    item 7 (a variant is refused at the precheck), but the departure is not stated.
  - **The plan.** S4's precheck states no precedence at all, only at the image check.
    S4's Done-when test (a retired key plus a slot-2 key gives (i)) does not say which
    check it runs at.
  - **Fix (owner clarification).** At the precheck, the other fixed bits must equal
    either the retail state or the earlier release's provisioned state, or any prefix of
    it. Revision bits are judged after the pair as a variant. Mirror this in plan S4's
    precheck and make the Done-when test cover both checks.

- **R26-M2. Retired (earlier key)'s "own text instead" drops the custody rule** (spec
  L576-580; earlier rule at L321-329).
  - **The earlier rule.** The custody rule says that an engraver that has taken seeds is
    kept like an ms1 plate and never given away until a later, independently obtained
    release's image check passes or erases its flash. L329 says "The kit notes and the
    'Retired' text say so".
  - **What changed.** Retired (public plates) keeps "the custody rule above".
    Retired (earlier key) "shows its own text **instead**", which carries no custody
    rule.
  - **Why it matters.** A retired-key engraver did take seeds under the earlier release.
    Its image check can never "pass" under the new release, so it needs the custody
    instruction more, not less. The rulings give the text but do not remove custody.
    This is an earlier rule weakened by the fold.
  - **Fix.** Add "and the custody rule above" to Retired (earlier key), noting that its
    release from custody can only be the erase route.

- **R26-M3. The precheck's variant refusal has no pick and no data path to the
  registry** (spec L427-430, L505-508; plan A7 L785-799, A9 L838-839, S4 L1063-1066).
  - Both documents say "the registry notes the variant", and the variant is "keyed by
    its full revision-bit set".
  - The registry is online, and the precheck is offline. The user transfers only typed
    data: the CHIPID and pair with check characters, and A7 menu ids.
  - A7's menu rows are "pair unknown", "BOOTSEL not seen" and "retired: earlier fork
    key", plus the sub-ids. There is no id for "revision rows differ; cannot check it
    yet", and no way to carry the revision-bit set.
  - **Fix:**
    - add an A7 id for the variant refusal;
    - say whether the registry stores only that a variant was seen (the two-unit record
      being made by maintainers, as at H0) or the bit set itself, and if the bit set, how
      it is typed.

### Nits

- **R26-N1. §15's R25-I1 row does not record the "no flash mismatch" addition**
  (L2156).
  - It also describes the precheck condition as the "earlier release's provisioned"
    value, while the precheck text (L495) says only "its expected value".
  - Align the row with whatever fix R26-I1 and R26-M1 take.

- **R26-N2. The image check does not state the evaluation order between the retired
  test and "pair unknown".**
  - 04:30Z item 4 says the retired-key test comes before the pair and "pair unknown"
    comes after it. The spec says this only in the precheck (L498-499). Plan S4
    (L1112-1114) says it for the image check.
  - Add the sentence to the image-check retired row.
  - Note also that "every … revision bit as expected" cannot be evaluated when the pair
    is unknown, so state which outcome wins. In practice the case is rare, since pair
    records are append-only.

- **R26-N3. Some text still speaks of a single "retired" state** (L596-597, L560-570).
  - L596-597 read: "a retired unit may still engrave public plates".
  - The failure rows say "retire the engraver" without naming the state. They should
    read "Retired (public plates)".

- **R26-N4. The pick names differ between the documents** (spec L691; plan A7 L794, S4
  L1115-1116, A9 L851).
  - The spec says the image-check pick is "Retired (earlier key)", and §15 (L2169)
    says it was "renamed".
  - The plan keeps "retired: earlier fork key" as the menu row and lists Retired
    (earlier key) as a registry state.
  - Either the plan adopts the name, or the spec says the menu row and the registry
    state are distinct ids.

- **R26-N5. "A key fault is (i)" (L476) is broader than (i)'s definition** (L701-703).
  - (i)'s definition covers a key hash in slot 2 or 3, a slot-1 key neither pinned nor
    retired, and a valid bit outside the expected state.
  - It does not cover slot 0 not holding SeedHammer's hash, or a `KEY_INVALID` bit set
    on slot 0 or 1.
  - "A state changed between reads" (L554, L581) has no sub-id.
  - Fail-safe, since "Not sure" gives (i), but name them.

- **R26-N6 (informational, supports R25-N1's *inferred*).** picotool 2.3.1 `main.cpp`
  shows that a partly written ECC row cannot be completed with an ECC write:
  - `otp set` fails with "Cannot modify OTP ECC row(s)" when `old_raw_value &&
    otp_cmd.bEcc`;
  - it fails with "Cannot clear bits in OTP row(s)" if the new raw value would clear any
    set bit.
  So completion must use `otp set -r` with the full target raw value, ECC bits included.
  `-s`/`--set-bits` ORs in the current value. The spec's "compared and completed as the
  raw row" is consistent with this. S4 may cite it, and still confirms on a mimic.

## Agreement with plan draft 8

- **S3:**
  - the retired-key list is in the signed manifest, with a tamper test;
  - the pinned key hash is tamper-tested.
  These match spec §4.6.2.
- **S4 precheck:**
  - the fixed order, "every fixed bit", the raw ECC row (with picotool references) and
    the retired exact match with the valid bit set or clear all match the spec;
  - precheck faults by sub-id match;
  - the variant refusal matches.
  Missing: the retired precedence at the precheck (R26-M1).
- **S4 image check:**
  - the retired precedence wording matches 04:30Z item 2, with no flash clause;
  - the order "retired before the pair, pair unknown after" is stated.
  The spec differs on flash (R26-I1) and does not state the order (R26-N2).
- **S4 Done-when:**
  - a slot-1 hash neither pinned nor retired gives (i);
  - a retired key at the precheck is provoked on the emulator or a mimic;
  - a retired key plus a slot-2 key gives (i);
  - a variant is refused with the variant noted.
  These are consistent with the spec.
- **S7:** depends on H0 with #4's pair, waits for a third unit if needed, and is never
  signed without that pair. Its Done-when checks that the pair is in the signed
  reference data. This matches 04:30Z item 1. The spec has no S7 text to conflict.
- **S7b:** names S7's check. This is consistent.
- **A7:**
  - the three sub-ids, with "not sure" mapping to (i);
  - precheck faults use the sub-ids;
  - two retired registry ids.
  Gaps: no variant-refusal id (R26-M3) and the naming drift (R26-N4).
- **A9:** (ii) is defined as in the spec, and (i), (ii) and (iii) are handled by sub-id.
  This matches.
- **H0 and §3b:** the variant becomes a recorded entry under the two-unit rule. This
  matches. §3b's "any change is (iii)" shares R26-I2.

## External facts spot-checked

- **pico-sdk `otp_data.h` at 079c6f3** (raw.githubusercontent.com). L1489 reads
  "Description : Bits 15:0 of SHA-256 hash of boot key 0 (ECC)". This matches the spec's
  quote at L487-488.
- **picotool 2.3.1 `main.cpp`** (raw.githubusercontent.com, tag 2.3.1).
  - L1379 is in `otp_get_command`: `-r/--raw` "Get raw 24-bit values".
  - L1474 is in `otp_set_command`: `-r/--raw` "Set raw 24-bit values".
  - These match plan S4's citation.
  - The set path refuses ECC writes to a non-zero row and any write that would clear a
    bit (R26-N6).

## Findings list

- R26-I1 the image check's retired row adds "and no flash mismatch", which is beyond 04:30Z item 2 and absent from plan S4; an honest retired engraver always holds the earlier fork image, so it is sent to (ii), (iii) or the flash row and condemned, possibly with automatic exposure (L687-690)
- R26-I2 "at the image check any revision-bit change is (iii)" has no per-unit record once a pair has several recorded variants; a host can move a unit between variants of one pair undetected (L430-433 vs L365-369, L632-634; plan §3b, S4)
- R26-M1 the precheck's retired precedence ("every other row at its expected value") is undefined for a unit provisioned under an earlier release, omits revision bits against the ruling, and is absent from plan S4's precheck; 04:30Z item 2 and the addendum disagree on the valid-bit-clear case (L495-499; plan L1041-1044)
- R26-M2 Retired (earlier key)'s "own text instead" drops the custody rule that L329 requires in the "Retired" text (L576-580)
- R26-M3 the precheck's variant refusal has no A7 pick and no path for the variant to reach the online registry (L427-430, L505-508; plan A7, A9)
- R26-N1 §15's R25-I1 row omits the flash clause and describes the precheck condition differently from the text (L2156)
- R26-N2 the image check does not state the order of the retired test against "pair unknown" (only the precheck does; plan S4 states it)
- R26-N3 "a retired unit may still engrave public plates" and the "retire the engraver" rows should name Retired (public plates) (L560-570, L596)
- R26-N4 the pick is named "Retired (earlier key)" in the spec but "retired: earlier fork key" in plan A7, S4 and A9
- R26-N5 "a key fault is (i)" is broader than (i)'s definition; "state changed between reads" has no sub-id (L476, L701-703)
- R26-N6 (informational) picotool 2.3.1 confirms that an ECC row cannot be completed by an ECC write; raw completion is required, which supports the spec's *inferred* raw-row rule
