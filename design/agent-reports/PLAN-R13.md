# Plan review R13 (re-check of draft 8, 7692576)

Tally: 0C/3I/4M/8N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 7692576, diff from 7912ec7. Checked
against:
- `PLAN-R12.md` and `UI-R25-fold-check.md`;
- the UI brainstorm ruling 2026-10-05 04:15Z, its addendum, and the ruling of 04:30Z
  (scratchpad copies `ruling-0415.md`, `ruling-0415-addendum.md`, `ruling-0430.md`);
- UI spec draft 22 at 7692576 (§4.4 and §4.6.2).

Line numbers refer to the plan at 7692576 unless marked "spec".

## What holds

- **R12-I1 / R25-M3.** S4 (L1009-1018) now says that unclassified bits are revision bits
  (04:15Z), and its revision-row list ends with "every bit not otherwise classified, §3b".
  No "fixed at its retail value" sentence remains anywhere in the plan.
- **R12-I2.** S7 Depends (L1218-1221) carries "#4's pair recorded under the two-unit rule
  … not signed without that pair", and S7's Done-when (L1228) checks that the pair is in
  the signed reference data. S7b names S7's check. The §6 S7 row, H0's Done-when, the §7
  board table and risk 2 all agree. This matches 04:30Z item 1, but see R13-I2.
- **Exposure by sub-id (R12-M1 / R25-M4).** S4 (L1083-1090) and A9 (L839-852) give the
  rule per sub-id:
  - (i): every seed since provisioning, plus the image-suspect follow-up;
  - (ii): every seed since the last passing image check of that CHIPID, decided by
    itself, plus the follow-up;
  - (iii): the exposure question;
  - a CHIPID with no seeds: condemned without asking.

  The old "asks the exposure question" sentence is gone. The rule matches spec L1229-1236
  and L352-360 (spec §4.4 Retired paragraph and sub-id list).
- **Sub-id (ii) (R25-M2).** A7 (L789), A9 and S4 (L1101-1103) define (ii) as "an unknown
  image in flash or a flash range the boot ROM refuses", and the flash rows name it (ii).
  The circular "treated as a rogue key" wording is gone.
- **Retired key.**
  - The S4 Done-when (L1169-1176) scopes a foreign slot-1 hash to "not on the release's
    retired list". It has a provoked row for a retired key at the precheck and a test for
    a retired key plus a slot-2 key.
  - The precedence sentence (L1108-1111) and the evaluation order "retired before the
    pair, pair unknown after it" (L1112-1114) are present.
  - The two registry states each have their own A7 id (A7 L797-799, A9 L834-837, S4
    L1074-1077).
- **Revision-bit variants (04:30Z item 7).**
  - The precheck refuses a variant, not condemned, and the registry notes it (S4
    L1061-1067).
  - At the image check, any change is (iii) (S4 L1097-1099).
  - §3b (L227-231), the §3a row (L218) and H0 (L345-347) are consistent with this.
- **Resume by fixed bits (R25-M1).** L1050-1056 say "every fixed bit already set …;
  revision bits … after the pair check".
- **Raw ECC rows (R25-N1).** L1056-1061 state the raw reading, mark it *inferred*, and
  say S4 confirms it. The Done-when has "a partly written key row read and completed raw".
- **Precheck sub-ids (R25-N5).** S4 (L1045-1048), A7 (L797) and A9 (L848) all carry them.
- **R2.** #4 runs only the passing path and non-destructive refusals. Destructive and
  step-7 condemned outcomes run on a mimic under `rehearsal` or on the emulator, "never
  under S7's release, never on #4". R2 writes no OTP on #4.
- **§9 items 10, 13 and 15, risks 2 and 4, and §7.**
  - The third sealed unit and Brian's ruling are added, and the "only if" is gone.
  - Item 13 names S7b.
  - Risk 4 names S7b.
- **Superseded fold rows.** R10-M3 (L1901) and R10-M9 are marked as replaced.
- **§6.**
  - Every phase row equals that phase's Depends line: S4, S7, S7b, R2 and R3 checked.
  - There is no cycle. H0 depends only on M-1, A3a and E3a, so the S7 → H0 edge adds no
    loop. S7b → R2 → R3 → R4 is downstream of S7.
  - "Brian" is added under the stated convention, except for R13-N1.
- **Spec agreement.** Spec draft 22 §4.4 carries:
  - the same precheck order, sub-ids, resume rule, raw ECC note and retired-key texts;
  - the two retired states;
  - the variant rule and (ii)'s definition.

  §4.6.2 now names the retired-key list as read only from the signed manifest.
- **External facts (spot-checked).**
  - picotool 2.3.1 `main.cpp`, fetched from
    `raw.githubusercontent.com/raspberrypi/picotool/2.3.1/main.cpp` (WebFetch and curl;
    byte-identical to the scratchpad `pt231.cpp`):
    - L1379, in `otp_get_command`: `option('r', "--raw") … "Get raw 24-bit values"`;
    - L1474, in `otp_set_command`: `… "Set raw 24-bit values"`.

    Both line numbers the plan cites are exact.
  - pico-sdk `otp_data.h` at 079c6f3, fetched from raw.githubusercontent.com
    (byte-identical to the scratchpad copy):
    - `OTP_DATA_BOOTKEY0_0` reads "Bits 15:0 of SHA-256 hash of boot key 0 (ECC)" at row
      0x080;
    - `BOOTKEY3_15` is at 0x0bf;
    - all 64 boot-key rows carry "(ECC)".

    The plan's quoted substring is accurate.
  - That a partial ECC row is meaningful only raw is correctly marked *inferred*.

## Important

**R13-I1. The plan's precheck applies the retired-key refusal with no precedence
condition, unlike the spec. Literally applied, the 04:30Z condition also contradicts the
addendum's "valid bit clear" case.**

Locations: S4 L1041-1044 (precheck) against L1108-1111 (image check), and the Done-when
at L1175-1176. Spec step 1, L1136-1138 of the excerpt (spec §4.4 "This holds only when
every other row is at its expected value …").

- The plan's precheck says: "Key rows that exactly match a hash on the release's retired
  list, valid bit set or clear, are refused … recorded as Retired (earlier key), not
  condemned, and nothing is written; any other non-empty slot 1 is sub-id (i)".
- The precedence rule ("applies only when every other row is at that earlier release's
  provisioned value … a rogue key as (i) and any other mismatch as (iii)") appears only in
  the image-check paragraph.
- The spec puts a precedence rule in the precheck too.
- This matters for funds. A unit provisioned under an earlier release has taken seeds. If
  it is brought to a provisioning precheck with a rogue key in slot 2, an implementer
  following S4 records it as Retired (earlier key), with no exposure question. This is
  the R25-I1 gap, moved to the precheck.
- Applying the image-check wording at the precheck does not work either. A retired key
  with its valid bit **clear** (an interrupted earlier run, which the addendum says is
  refused as retired) is not "at that earlier release's provisioned value", so it would
  become (iii).
- The spec's wording ("every other fixed bit as expected") is also vague here.
- The Done-when test "a retired key in slot 1 plus a burned key in slot 2 sub-id (i)"
  does not say whether it runs at the precheck or at the image check.

Fix: state the precheck condition in S4. Retired (earlier key) at the precheck applies
only when slots 2 and 3 are empty and every other fixed bit is at retail, or at a prefix
of the earlier release's own provisioning writes. A rogue key is (i), and any other fault
is (iii). Run the slot-2 test at both checks. Mirror the precise wording in spec step 1.
This is a clarification of 04:30Z item 2 with the addendum, so a confirming note from
the UI brainstorm thread may be needed.

**R13-I2. S7's gate checks only #4's pair, but under 04:30Z item 7, #4 can be a variant
of a recorded pair. S7b's precheck would then refuse it after S7 is irreversibly
signed.**

Locations: S7 Depends L1218-1221 and Done-when L1228, S7b L1233-1235, H0 L340-347.

- #1 to #3 qualify as reference reads (H0). Suppose they record a pair P, and #4 reads as
  P but differs in a revision bit (for example an unclassified `CRIT1` or `BOOT_FLAGS0`
  bit from a newer production run, the R12-N7 case).
- Two rules could apply, and H0 does not say which:
  - H0's "two reads disagree → third sealed unit" covers a pair being recorded;
  - 04:30Z item 7 makes #4 a variant of an already recorded pair, recordable only under
    the two-unit rule and keyed by its full revision-bit set.
- In the variant case, S7's gate ("#4's pair is in S7's signed reference data") passes,
  because P is there. S7 is signed. Then S7b's precheck refuses #4: "this board's
  revision rows differ from the record".
- R2 and R3 are then blocked until a second irreversible S7 signing. This is the outcome
  R12-I2 was meant to prevent.

Fix:
- S7's Depends and Done-when: "#4's full revision-bit set (its pair, and its variant if
  it differs) is recorded under the two-unit rule and is in the signed reference data".
- H0: say how a unit that disagrees with an already recorded pair is handled, as a
  variant needing its own second read. Also say how the reads are counted among #1 to #3
  and #4 when more than two exist.
- Add the case to §7's purchase conditions and to risk 2.

**R13-I3. Once a pair has more than one recorded variant, the image check cannot know
which variant a board was provisioned with, so "any change is (iii)" cannot be checked.**

Locations: S4 L1092-1099 ("the revision rows must equal the reference for the pair
read"), §3b L229-231, A7 (check characters over the CHIPID and the pair only), spec
L71-72 (spec §4.4 "At the image check the revision bits were recorded at provisioning,
so any change is sub-id (iii)") and L78 (the image check "makes no registry lookup on
the offline computer").

- Ruling 04:30Z item 7 says variants are recorded "keyed by its full revision-bit set
  under the same pair". It also says that at the image check "revision bits were recorded
  at provisioning, so any change is (iii)".
- Neither document says where the provisioned variant is recorded for the offline check:
  - the check sheet carries the CHIPID and the pair;
  - the registry is online only;
  - the reference data is per pair.
- With two variants under one pair, the image check either cannot choose one (it
  condemns honest boards of the other variant) or accepts any recorded variant.
- If it accepts any recorded variant, a BOOTSEL host that moves the board's
  host-writable revision bits (for example `USB_WHITE_LABEL_ADDR`, or `FLASH_DEVINFO`,
  which the spec says can move the payload region out of the boot ROM's reach) onto
  another recorded variant passes (a). (b) does not catch this, because the pair is
  unchanged. It is the same class as the "move onto another recorded pair" case, which
  the design closes only through (b).
- The hole is latent while no variant is recorded, but the plan builds the mechanism.

Fix (needs a ruling):
- Either make the variant part of the identity shown at provisioning and on the check
  sheet, covered by the check characters, so that (b) compares it;
- or state that the image check accepts any recorded variant of the pair, and record that
  residual in §8.

## Minor

**R13-M1. The §3b bit table no longer renders as a table.** Location: L244-280. At
7912ec7 the table had one row per line (L239-257). At 7692576 it was reflowed into a
paragraph, so a row now begins mid-line:
"`| Row (address, copies) | … | |---|---|---|---| | `CRIT0` …`". GitHub Markdown renders
it as one long run of text with pipes. This is the table that S4, H0 and the spec cite as
the bit classes. The content appears intact; only the R12-N3 retail-value edit was
intended. Fix: restore one row per line.

**R13-M2. The S4 offline row shows the image-suspect follow-up only for a rogue key, not
for sub-id (ii).** Location: S4 L1079-1082 ("for a rogue key the image-suspect branch …
stays in that row whatever the registry says"). Ruling 04:30Z item 3 says that for (ii)
"the image-suspect follow-up always appears". Spec L356-358 says "offline and online".
S4 says only "the image-suspect follow-up always appears online too" (L1089). Fix: "for
sub-ids (i) and (ii)", in the offline row and in A9.

**R13-M3. The retired-key precedence leaves out the flash state, and a retired key with an
unknown image has no clear sub-id.** Locations: S4 L1108-1111 against spec L328-331
(retired-key row: "… every fixed and revision bit as expected, and no flash mismatch;
anything else takes precedence, a rogue key as (i), any other mismatch as (iii)").

- The plan says "every other row", meaning the OTP rows. A retired key in slot 1 with an
  unknown image in flash could therefore be reported as Retired (earlier key), with no
  exposure.
- The spec does include the flash state. Read literally, it then sends an unknown image
  to "(iii)" (the ruling's "any other mismatch is (iii)"), although (ii) is defined as
  exactly that case and decides exposure by itself.

Fix:
- add "and no flash mismatch" to S4;
- in both documents, say that an unknown image or a refused range takes (ii);
- confirm with the thread if that reading goes beyond the ruling.

**R13-M4. The variant refusal has no route to A9's registry.** Locations: S4 L1065 ("A9's
registry notes the variant"), A9 L838-839, A7 L781-805.

- The online app learns precheck outcomes from what the user types: the CHIPID and the
  pair with their check characters, and A7 picks.
- A7 defines no id or code for "revision rows differ from the record". The registry
  therefore cannot note the variant, still less "its full revision-bit set", which
  ruling 04:30Z keys the record on.
- A9's state list has no state for a variant-refused board. It is presumably
  "unprovisioned", but this is not stated.

Fix:
- give the precheck's two refusals (unrecorded pair, variant) A7 ids;
- say what A9 records and in which state;
- say whether anything beyond the pair must be typed for the variant to be recorded,
  which ties in with R13-I3.

## Nits

**R13-N1.** The §6 note says "Brian" marks every phase with a typed go-ahead or bench
time. R2 has "Brian's hands-on steps (signers, engraver)", and risk 14 lists R2 as
bench time, but neither the §6 R2 row nor R2's Depends names Brian.

**R13-N2.** The §3a white-label row (L218) still says "At the precheck, the fixed rows
are evaluated first (a fault condemns)". It does not mention that a listed retired key is
refused as Retired (earlier key), not condemned (04:15Z addendum).

**R13-N3.** The A7 names do not match the spec:
- A7 names the menu row "retired: earlier fork key" (the addendum's wording), and also
  lists registry ids for "Retired (public plates)" and "Retired (earlier key)";
- the spec calls the menu pick "Retired (earlier key)" (spec L332).

It is unclear whether the menu row and the registry state share one id or are two. S4's
Done-when check "S4's failure rows and A7's menu ids are the same set" depends on the
answer. Say that they are one id.

**R13-N4.** The S4 Done-when has no test for:
- precheck faults shown by sub-id name in the offline row (04:30Z item 6);
- the evaluation order "retired-key test before pair unknown", for example a retired key
  on a pair unknown to the release, which should give Retired (earlier key) and not
  "pair unknown" (04:30Z item 4).

**R13-N5.** §9 item 13 still lists R3 under "OTP writes (E3b, S4, S7b, R3)". R3 uses #4,
which S7b has already provisioned, and burns no OTP. R25-N7 asked for a check of whether
R2 and R3 belong there; only R2 was removed. R3 stays correctly under "mainnet funds".

**R13-N6.** R2 routes step-7 condemned outcomes to "a mimic under a `rehearsal` test
build":
- `rehearsal` is defined only as a cargo feature of `refugium-provision` (S4);
- the step-7 spot-check and the condemned verdict are recorded by the online app's A9;
- R12-M5's suggested route ("A9 registry and spot-check against a mimic CHIPID in a
  rehearsal test build") is not stated.

Say which build of the online app records a verdict against a mimic CHIPID, and that it
never touches #4's registry entry.

**R13-N7.** Spec §4.6.2's manifest list (spec L921-926 at 7692576) names the retired-key
list. It still leaves out the pinned fork key hash and the reference data, which plan
erratum 12 and S3 read only from the signed manifest (the residue of R25-N3). This is a
spec-side fix.

**R13-N8.** Risk 9 describes only "a pair with no recorded values … not provisioned". It
does not mention that a revision-bit variant of a recorded pair is also refused at the
precheck and waits for a later signed release. Users with such units wait as well.

## Findings list

- R13-I1 S4's precheck retired-key refusal has no precedence condition (the spec has one); the 04:30Z wording applied at the precheck contradicts the addendum's valid-bit-clear case; the slot-2 test does not say which check it runs at (S4 L1041-1044 against L1108-1111; spec step 1)
- R13-I2 S7's gate checks #4's pair, not its revision-bit variant; a variant #4 passes S7's gate and is then refused at S7b's precheck after the irreversible signing; H0 does not say whether the "disagree → third unit" rule or the variant rule applies (S7 L1218-1228, S7b, H0 L340-347)
- R13-I3 with several variants under one pair, the offline image check cannot know the provisioned variant; "any change is (iii)" cannot be checked, and a move between recorded variants passes (a) and (b) (S4 L1092-1099, §3b, A7; spec §4.4) — needs a ruling
- R13-M1 §3b table reflowed into a paragraph; it no longer renders (L244-280)
- R13-M2 S4 offline row shows the image-suspect follow-up only for a rogue key, not (ii) (L1079-1082; 04:30Z item 3)
- R13-M3 retired-key precedence omits the flash state in the plan; a retired key plus an unknown image maps to (iii) literally, not (ii) (S4 L1108-1111; spec retired-key row)
- R13-M4 precheck variant refusal (and unrecorded-pair refusal) has no A7 id or route into A9's registry, so the registry cannot "note the variant" (S4 L1065, A9, A7)
- R13-N1 §6 and R2 Depends omit Brian although R2 has bench time
- R13-N2 §3a row: "fixed rows evaluated first (a fault condemns)" ignores the retired-key refusal
- R13-N3 A7 "retired: earlier fork key" against spec "Retired (earlier key)": one id or two
- R13-N4 S4 Done-when lacks tests for precheck sub-id display and retired-before-pair-unknown
- R13-N5 §9 item 13 still lists R3 under OTP writes
- R13-N6 R2's `rehearsal` route for step-7 verdicts names a provisioning-crate feature, not the online app's build
- R13-N7 spec §4.6.2 manifest list still omits the pinned key hash and the reference data
- R13-N8 risk 9 omits variant refusals
