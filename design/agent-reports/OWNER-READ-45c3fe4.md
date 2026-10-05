# Owner read: plan draft 8 / UI spec draft 22 at 45c3fe4 (independent adversarial review)

Scope: `git diff f929084 45c3fe4` on `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) and
`design/SPEC_ui_refugium_wallet.md` (S), checked against `rulings.txt` and Brian's decisions
(846aa289 for development and a new offline key before v1; Coldcard only; new SeedHammers,
#1 to #3 stay development boards, #4 unused). I ran the vector script
`design/agent-reports/PLAN-R15-revid-vectors.py` locally: V1 to V19 and V17c reproduce the
ids and statuses P §3b states. I made no network checks.

## Critical

None found. Every path I traced keeps seeds off an unchecked engraver: the fork demands the
image-check code, and every refusal row means "no seed".

## Important

**I1. Check (b), "revision id differs from the check sheet", depends only on the user's
eyes, and the online app does not back it up.** The image-check code hashes only the plan
id, the CHIPID and the session number (S:780-782). The revision id is a typed return that
nothing recomputes (S:1260-1263). So check (b) relies only on the user comparing 16 hex
characters (S:533-545; P:1574-1584). Suppose a host moves a provisioned board to a revision
id the release does not know, and the user wrongly confirms "matches". The board then gets
**Image check: revision unknown**: the registry state is unchanged and no exposure question
is asked (S:799-806; P:1580-1584, A9 P:1273-1275). It should have been condemned as (iii),
with the exposure question. The online app already stores the registry's revision id and
receives the noted one when this pick is recorded. Fix: the online app compares the two. If
they differ, it runs the (iii) condemned flow. This is the "exposure silently cleared" class
of fault.

**I2. The registry can be downgraded, and it is unclear whether the precheck evaluates
revisions for a complete sequence.**
- The precheck's "Refused: revision unknown" and V18's CHIPID-only form are both recorded
  online as *unprovisioned* (P:1272-1274, 1266-1269; S:503, 389-391).
- No rule stops a CHIPID the registry already holds as provisioned or condemned, or as
  having taken seeds, from being re-recorded this way. If that happens, its seed history
  and exposure handling are lost.
- S step 1 says a complete sequence "goes to the image check (step 6)", then "Only then the
  revision id" (S:611-613). P S4 has the same split (P:1509-1511 against 1519-1521). Either
  reading is possible, so a provisioned board could end up with the precheck's refusal
  instead of image-check (a)/(b).

Fix: state that a complete sequence skips the precheck's revision evaluation. The online
app should also refuse a precheck pick, or a CHIPID-only "unprovisioned" record, for any
CHIPID the registry already holds as anything other than unprovisioned.

**I3. "BOOTSEL not seen" at an image check of a seed-taking board leaves exposure
untouched.**
- These bits are revision bits that any BOOTSEL host can write (P:445, 451): §3b's
  `DISABLE_BOOTSEL_USB_PICOBOOT_IFC` and `DISABLE_BOOTSEL_USB_MSD_IFC`, and the white-label
  VID/PID.
- That host could be a bad Sitting image at provisioning. Setting them makes every later
  honest check end in "BOOTSEL not seen": "use another provisioned SeedHammer", with no
  verdict and no exposure handling (S:812-814; P:1456-1459; the 04:00Z ruling decides only
  "no plates").
- Sub-id (i) exposes every seed since provisioning precisely because the check cannot tell
  a third party from the Sitting image (S:840-846). The same reasoning applies here.

Fix: on a CHIPID whose image check has passed before through the same button route,
repeated "BOOTSEL not seen" should be recorded as condemned, with at least the exposure
question, rather than leaving the board's state unchanged.

**I4. The documents say "an honest new unit is never condemned", which is not true, and
plan and spec disagree on what the retail fixed state is.**
- Both documents make the claim (P:1547-1548; S:527-528). But fixed rows have one global
  retail value taken from H0's reads (P:424, 436-453).
- That set includes SeedHammer's slot-0 production key, empty slots 1 to 3, `KEY_VALID`,
  `SECURE_BOOT_ENABLE`, and the page locks of **all 64 pages**, including pages that
  provisioning never writes.
- A real new batch could differ honestly: a rotated SeedHammer production key, slot 2 used
  for upstream rotation, or a lock on a page provisioning does not touch. Such a unit is
  condemned with "Someone has changed this SeedHammer" (S:631-634). That contradicts the
  03:10 ruling (1): an unrecorded revision is refused, not condemned.
- Plan and spec also conflict. S step 1 defines the retail page-lock state by properties
  (`LOCK_S` and `LOCK_BL` zero, and `KEY_R`/`KEY_W` clear; S:578-581). P requires exact
  equality with H0's raw values (P:424, 453).

Fix:
- Classify the page locks of pages that provisioning does not write as revision bits.
- Pick one definition of the retail state.
- Name slot-0 or upstream key rotation as a known limitation in risk 9.
- Correct the claim to "an honest unit whose fixed rows match the recorded retail values".

**I5. S4 has no defined path to Done if none of #1 to #3 has a recorded id.** S4's
real-board run needs "a SeedHammer whose revision id is recorded (#2 if it is)"
(P:1703-1705, 1963-1966, 2035). The rules for buying a second sealed unit, and Brian's
single-read exception, are written only for #4's id (P:733-738, 1974-1982; §9 item 10
P:2073-2079). #4 is reserved for S7b and the v1 key. Suppose #1 to #3 each have an id no
second unit shares. That is plausible if early units are A2 silicon or carry different
white labels. Then S4 cannot finish, and so neither can U4, S7, S7b or R2 to R4. Fix: give
the development boards the same path as #4 (read a second sealed unit at H0, or have Brian
rule), and add it to §7 and §9 item 10.

**I6. S4 (an irreversible, Risk-set phase) cannot be audited as written.**
- The S4 body is about 260 lines, with spec restatement and ruling citations in one
  paragraph. Its Done-when is one sentence of about 70 lines listing about 50 provoked rows
  (P:1633-1706).
- The same rules are restated in erratum 7 (P:176-197), the §3a white-label cell (P:237, a
  single table cell of about 900 words), §3b, A7, A9, risk 9, the §7 board table and §9
  item 10.
- Drift has already appeared (M1 to M3 below), and the I2 ambiguity comes from this split.
- S4's own check, "S4's failure rows and A7's menu ids are the same set" (P:1640), needs an
  enumerated list to compare against.

Fix: put one outcome table (row id, trigger, verdict, sub-id, online effect, test) in the
spec, have A7, A9 and S4 cite its row ids, and turn S4's Done-when into a checklist of those
ids.

## Minor

- **M1.** The spec's fold table contradicts itself. S:2330 says "the image check's
  unknown-id row uses the same pick"; S:2353 and the body (S:802-804) say there are two
  separate picks.
- **M2.** A7's Done-when says "§3b's revision-id vectors V1 to V15 reproduced" but then
  lists V16 to V19 and V17c (P:1220-1227). The heading should say V1 to V19, V17c.
- **M3.** In the §3b table, the retail `KEY_VALID` cell reads "slot 1 clear (on #1 to #3,
  as H0 reads it)" (P:446). On #1 to #3 slot 1 is *set* (846aa289). The note belongs to the
  exception, not the rule.
- **M4.** P2 condemns a rehearsal key on an unlisted CHIPID as (i), which "decides exposure
  by itself" (P:1625-1628). The 03:25 ruling said "condemned with the exposure question".
  The new rule is stricter and fails safe, but the text cites 03:07Z/03:25Z without saying
  that 04:15Z's sub-id rule replaced the question.
- **M5.** Some cited rulings are not in the rulings log. These are the 04:55Z ruling, its
  "addendum", its "second addendum" and its R16 to R32 rulings (the basis for §3b items 4
  and 5, V1 to V19, the boot-read set, the CHIPID-only form and the two texts), and 04:40Z's
  "refinements", which replace 04:15Z's third-unit step (P:18-19, 32-37, 247-252, 737-738;
  S throughout). The log also has 03:10 where the documents have 03:07Z. Brian should
  confirm that these rulings exist and say what they decided. The most intricate mechanism
  in both documents rests on them.
- **M6.** The 03:40 ruling says "a board is never its own reference". P and S now allow a
  unit to be one of the two reads for its own id, and let #4 be its *sole* read on Brian's
  ruling (P:726-727, 733-738; S:469-477). 03:55Z may supersede it, but neither document
  says so.
- **M7.** The source of the silicon revision changed from 03:25's "picotool info -a" to the
  ROM byte at 0x13, "never picotool's printed text" (P:255-261; S:441-443). The change rests
  on the unlogged 04:55Z ruling (see M5).
- **M8.** F9 is one phase that covers both the rehearsal release (846aa289) and the release
  S7 pins (E4b). S3 depends on F9 (P:1023-1029, 1889, 1907), so it is unclear whether S3
  waits for E4b. Split F9 into F9a and F9b, as E4 was split into E4a and E4b.
- **M9.** S7 is signed under the release key (irreversible) before R2 rehearses with it
  (P:1723-1739, 1816). There is no defined loop for an R2 finding that needs a new Sitting
  or fork release: re-signing S7, R4's "publishes S7's release", and re-imaging #4 through
  the accepted-earlier-releases list.
- **M10.** H0 must read #4 first "on the offline computer with E3a's pinned picotool"
  (P:739-743), but H0 does not depend on S1, so no offline computer is defined at H0 time.
  Name the machine and its build. Also order #1's button-route row before #4's read.
- **M11.** Resume semantics are not stated. A prefix past "image install" does not say
  whether step 2 (erase) and step 4 (install) run again (P:1480-1486, 1509-1511;
  S:592-595). The step 6 image check catches the result, so this is not a fail-open, but the
  implementer has to guess.
- **M12.** R2 records mimic verdicts with "a test build of the online app with the same
  test-only `rehearsal` feature" (P:1827-1829). That feature belongs to `refugium-provision`,
  a Sitting crate. The online app's feature is not defined, and A0d's feature-graph check
  (P:1058-1060) does not name it.
- **M13 (over-engineering).** At the precheck, walked-row anomalies are split three ways,
  using the A4 ROM's per-index buffer caps and Unicode skip (P:336-369; S:482-524,
  614-630):
  - condemned if the boot ROM reads the row;
  - refused with an id if it never reads it;
  - refused with no id plus the CHIPID-only form (V18).

  The board at precheck is new and has taken no seeds, and "refused" already means no write
  and no seed. So the split only changes whether the user destroys a seedless board, and it
  depends on a ROM table that is pending H0. Simpler for v1: any white-label anomaly at the
  precheck is "Refused: revision unknown", and any anomaly at the image check condemns as
  (iii). That removes about 150 lines, V13 to V19 as separate outcomes, the CHIPID-only
  form's second use and the second displayed text.
- **M14 (over-engineering).** The "known id whose revision rows differ" branch
  (P:1543-1547; S:507-510, 622-623) has its own permanence rule, its own text variant and
  an S4 injection test. It can only be reached by a 64-bit second-preimage collision under
  OTP's 0-to-1 constraint. Comparing preimages already covers it, so one sentence is enough.
- **M15 (over-engineering, flow).** The precheck "Refused: revision unknown" has two
  *default* texts (with and without "yet"; P:1196-1200; S:496-502). Combined with M13,
  users meet four refusal and condemnation variants before their first plate.
- **M16.** The picotool line citations (main.cpp L1379, L1474, L5474-5486, L9187-9259,
  L9331-9399) are for 2.3.1, but E3a may still pin 2.2.0-a4 (P:711-715, 937-941). They
  must be re-checked if the pin is 2.2.0-a4.

## Nit

- **N1.** The §0 baseline row lists the rulings up to 04:40Z but leaves out 04:55Z, which
  draft 22 folds (P:50).
- **N2.** "the first 64 bits (so at least 64)" is redundant wording, repeated (P:181-182,
  248-249, 698, 1460).
- **N3.** "checked against the RP2350 datasheet's OTP register section on Brian's machine"
  does not say why it must be Brian's machine (P:762).
- **N4.** Fold row S:2292 describes the 04:15Z retired-key outcome, which 04:40Z removed,
  without marking it superseded.
- **N5.** The step 3 and step 5 re-reads condemn on "a change in the OTP state since the
  last read" (S:639-642, 655-657; P:1505-1508). They should say "other than this run's own
  writes".

## External facts stated without a source, or marked pending (listed only, not verified)

RP2350 OTP and boot ROM:
- The ROM version byte at 0x13 gives the silicon revision: *inferred* from picotool,
  pending H0 (P:255-261).
- The white-label `SCSI_INQUIRY_VERSION` string (index 11) is the board version: pending H0
  (P:262-274). "Retail units report `5`" comes from PLAN-R1-A, a secondary source.
- The BRP inversion and ECC write semantics (P:286-291), the single-bit correction, what an
  uncorrectable read returns, and the hardware behaviour when exactly one of bits 23:22 is
  set: all pending H0's datasheet check and bench rows (P:309-312, 331-336, 705-715).
- White-label string rows are ECC rows: *inferred*, pending H0 (P:380-383).
- The majority valid-bit rule and the boot-read set and buffer caps are sourced to
  pico-bootrom-rp2350 c6cdb17 (A4). That retail units run A4 is pending H0 (P:337-351,
  371-378, 716-719).
- That `otp_data.h` is generated from the same description as the datasheet is *inferred*;
  the bit table's datasheet check is pending H0 (P:425-432).
- "`DISABLE_OTP_BOOT` takes precedence over `ENABLE_OTP_BOOT`" (S:429-430) and the meaning
  of `KEY_INVALID` 0xC (S:670-675): no source.
- The retail page locks, `LOCK1` 0x040404 and `LOCK0` 0 on pages 1 and 2 (S:431-432;
  P:453): pending H0.
- A retail unit reads and erases the full 16 MB range in BOOTSEL without refusal:
  *inferred* (S:555-557; P:743-745).
- Button wiring (BOOTSEL against reset): *inferred* (S:765-769).
- The fork will read its CHIPID from OTP: *inferred* (S:394-396).

picotool:
- That a partly programmed ECC row is meaningful only raw is *inferred* (P:1491-1494).
- "`otp set` refuses an ECC write to a partly written row ('Cannot modify OTP ECC
  row(s)')" has no line citation (S:604-607).
- `guess_flash_size` stopping at 8 MiB and refusing on erased flash has no line citation
  (P:226).
- 2.3.1's `load` skipping the RP2350-E10 absolute block at `0x10ffff00` has no source
  (P:235).
- "nixpkgs has 2.3.1 only on unstable" has no source (P:137).

USB and boards:
- `2e8a:000f` for RP2350 BOOTSEL comes from mnemonic-engrave's runbook. That the fork's
  TinyGo runtime enumerates with the same id has no source (P:1240-1245; S:329-330).
- "Pimoroni Pico Plus 2 W is A4, plain Pico Plus 2 stock is A2": no source (P:1619-1620).

Coldcard:
- Models Mk4, Mk5 and Q on the EDGE floor: each confirmed at H0 (P:230, 682-684).
- "Mk5 on EDGE 6.6.1X passed M15's Q4": internal record (P:1145-1146).
- Whether the Coldcard desktop simulator (`unix/`) can be driven through async-hwi: open,
  for A3a to state (P:1133-1137).
- async-hwi's Coldcard driver has no transport trait: no source (P:1127-1129).
- The Coldcard Q cannot read Compact SeedQR but reads Standard SeedQR as words, and is the
  only v1 signer with a camera (S:906-913): Brian's 00:12 ruling, with no vendor source.
- USB data off without a reboot, the Q's SeedQR fingerprint check and the Edge explorer
  route: H0 rows (P:228-231).

C/I/M/N: 0/6/16/5
