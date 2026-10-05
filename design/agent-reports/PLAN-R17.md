# Plan review R17 (re-check of draft 8, 6985014)

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 6985014 (diff from 3ccea43). Checked
against:
- `PLAN-R16.md` and `UI-R29-fold-check.md`;
- the UI brainstorm ruling 2026-10-05 04:40Z, with its refinement;
- the UI brainstorm ruling 2026-10-05 04:55Z, with its addendum and its R16 rulings
  (R16-I1 option 1, R16-M2 option 1), all cited as 04:55Z;
- `design/SPEC_ui_refugium_wallet.md` at 6985014;
- `design/agent-reports/PLAN-R15-revid-vectors.py`.

Line numbers are the files at 6985014. The working-tree plan is byte-identical to
6985014. The working-tree spec is not (an uncommitted fold, plus an untracked
`UI-R30-fold-check.md`), so spec lines are quoted from `git show 6985014:`.

## Summary

The fold is complete and the bookkeeping is clean:
- Every R16 finding, both parts of the 04:55Z addendum, both R16 rulings and UI R29-M1
  have a row in the new §10 R16 table (L2328-2347). The live text matches every row.
- All nine vectors reproduce byte for byte, and V7 differs from V3 in exactly the one
  byte it claims.
- The cited external facts check out against source, the boot ROM's included.

Two Minors remain, and both sit in the plan worker's judgement calls:
- **R17-M1.** The white-label walk reads raw bits 15:0. The boot ROM reads every
  white-label row through its ECC path, which undoes BRP and corrects single-bit
  errors. So §3b's claim that "the walk follows the structure whenever the boot ROM
  would" holds only for clean ECC rows. H0's "never lands on a fixed row" confirmation
  and the precheck refusal both inherit the walk's view.
- **R17-M2.** "Records ship the preimage, raw reads as provenance" demotes what 04:55Z
  and the spec call the primary record. Nothing checks that a shipped preimage is the
  one the raw reads give.

Four Nits follow.

## 1. Fold check

| Input | Plan text at 6985014 | §10 R16 row | Verdict |
|---|---|---|---|
| 04:55Z addendum: every copy raw | §3b item 4 L269-271; script emits all 8 `CRIT0`, 8 `CRIT1`, 3+3 `BOOT_FLAGS`, 3 `USB_BOOT_FLAGS` copies | L2336 | OK |
| 04:55Z addendum: "any copy" only for interpretation, cited, pending H0 | §3b L304-312: kept; scoped to the walk and the board-version decode; boot ROM majority cited (`varm_otp.c` L429-434); pending H0 | L2337 | OK; the citation and the stated reason are slightly off (R17-N1) |
| R16-I1 (ruling: option 1) | §3b item 4 L271-284: ECC rows as full raw 24 bits, BRP source cited (`varm_otp.c` L287-293, L394-397), pending H0; V7 L436-446; A7 L1019-1021; "as §3b encodes it" in erratum 7 L180, §3a row, H0 L526, S4 L1242, risk 9 L1760 | L2338 | OK |
| R16-M1 | §3b L324-333; S3 L1196-1205 and Done-when L1215-1220; S4 precheck L1303 and (a) L1350-1351 | L2339 | Folded; the "provenance" wording is R17-M2 |
| R16-M2 (ruling: option 1) | §3b item 5 L297-302; §3a row; S4 L1298-1300 and Done-when L1425-1427; H0 L528-531 and Done-when L568-570; A7 L1022-1023; V5, V9 | L2340 | OK; the walk's reading form is R17-M1 |
| R16-M3 | §3b L241-244 (four parts, framing as a rule); item 5 L285-287; V8; A7 test | L2341 | OK |
| R16-M4 | Spec only. Spec L419-422 at 6985014 now uses §3b's token [R29-I1] | L2342 | OK |
| R16-N1 | §3b item 3 L259-263 | L2343 | OK |
| R16-N2 | §3b L328-333; S3 L1199-1201 and Done-when | L2344 | OK |
| R16-N3 | §3b L319-321, L377; H0 L532-534; V5's row 0x1003 gone (script and text) | L2345 | OK |
| UI R29-M1 | H0 L535-550, S7 L1471-1476, §3b L334-336, §3a row, §7 L1722-1724, risk 9 L1772-1775, §9 item 10 L1816-1818 | L2346 | OK; it matches spec L433-451 ("brainstorm-approved wording", spec §15 L2305) |

The R16 table preamble (L2330-2334) marks the R15-I1 row as history, as R29-N3 asked
the spec to do for its own superseded rows.

**Tables.** There were 22 tables at 3ccea43 and there are 23 at 6985014. Tables 0 to
21 have the same row counts, column counts and first cells. Only one cell changed: the
§3a "White-label" row (R16-I1, R16-M2, R29-M1 text), and that change is intended. The
new R16 table has a header, a separator and 11 rows, all with 2 columns.

**§6.** No §6 row changed. A scripted DFS over §6 finds no cycle; 59 phases, all
upstream of R4. The rows for H0, A7, A9, S3, S4, S7 and S7b equal their phases'
Depends lines.

## 2. Vectors

I ran `python3 design/agent-reports/PLAN-R15-revid-vectors.py` and compared its output
with §3b L385-467 by script. For each vector I also hashed the plan's own hex:

| Vector | Script length / id | Plan length / id | Hex equal | sha256(plan hex)[:8] |
|---|---|---|---|---|
| V1 | 166 / 9f41bc8cc72ada92 | 166 / 9f41bc8cc72ada92 | yes | 9f41bc8cc72ada92 |
| V2 | 166 / 9f41bc8cc72ada92 | "same input as V1" / 9f41bc8cc72ada92 | n/a (the script's V2 hex equals V1's) | — |
| V3 | 267 / 88f58bb3f975f2d5 | 267 / 88f58bb3f975f2d5 | yes | 88f58bb3f975f2d5 |
| V4 | 266 / 4a8526610172ebf8 | 266 / 4a8526610172ebf8 | yes | 4a8526610172ebf8 |
| V5 | 166 / a1f96837cb3248ca (flagged refused) | 166 / a1f96837cb3248ca, "refused at the precheck" | yes | a1f96837cb3248ca |
| V6 | 166 / c1683932c500588b | 166 / c1683932c500588b | yes | c1683932c500588b |
| V7 | 267 / 976056ede06f22d3 | 267 / 976056ede06f22d3 | yes | 976056ede06f22d3 |
| V8 | 252 / 316bd09cd7b94b7c | 252 / 316bd09cd7b94b7c | yes | 316bd09cd7b94b7c |
| V9 | 166 / 0c87d075d0d2c34e (flagged refused) | 166 / 0c87d075d0d2c34e, "refused at the precheck" | yes | 0c87d075d0d2c34e |

**V7 against V3.** The two inputs are the same length (267 bytes) and differ in exactly
one byte, at offset 144: `00541e0c00` becomes `0054ff0c00`. Only bits 23:16 of
`FLASH_DEVINFO` change, and bits 15:0 stay 0x0c00, as claimed:
- 0x1e0c00 to 0xff0c00 sets bits only (0 to 1), so it is a legal OTP write;
- the boot ROM's ECC read decodes it as 0xf3ff;
- the value is exactly what `s_inline_otp_calculate_brp(ecc(0xf3ff), 0x1e0c00)`
  produces (`varm_otp.c` L287-293), since 0x0c00 & ~0xf3ff ≠ 0.

**Prose against the hex.** I decoded by hand:
- V3: index 9 to 11 = SCSI vendor, product, version (`otp_data.h`); the strings "SH",
  "SHII" and "5" sit at offsets 0x10, 0x11 and 0x13.
- V8: the definition at 0x01b = 0x10 + 11, and the character at 0x020; the white-label
  rows are emitted before 0x038, as one ascending stream.
- Every row is a 2-byte address followed by 3 bytes.

The prose, the script and the hex agree.

## 3. External facts

The sources were fetched now and are byte-identical to the copies earlier rounds used:
- pico-bootrom-rp2350 master c6cdb17 (cloned);
- picotool 2.3.1 `main.cpp`;
- pico-sdk 079c6f3 `otp_data.h`.

- **BRP inversion (`varm_otp.c`).**
  - L287-293: the ECC write path rewrites as `0xc00000 | (ecc ^ 0x3fffff)` when the new
    value would clear a set bit.
  - L394-397: "BRP allows us to clear at least one set bit *for ECC reads only* by
    setting both bits 23:22 to flip the remainder of the row".
  - L410-411: an ECC read returns `inline_s_otp_read_ecc(row)`, which is
    `otp_data[row]` (`src/main/native/bootrom_otp.h` L83-95), the hardware ECC alias.

  **Verified.** The inversion and correction happen in hardware on that alias; the
  datasheet text stays pending H0, as §3b says.
- **ECC encoding.** The boot ROM's `otp_ecc_parity_table` (`varm_otp.c` L267-274) and
  picotool 2.3.1's `otp_calculate_ecc` (main.cpp L5474-5486) give the same six parity
  masks. The script copies picotool's. **Verified** (two sources agree).
- **picotool BRP read** (main.cpp L9246-9250): a raw value with bits 23:22 = 3 is
  XORed with 0xffffff. **Verified.**
- **Majority read.**
  - `s_varm_step_safe_otp_read_rbit3_guarded` (`varm_otp.c` L429-434) returns
    `(a&b)|(b&c)|(c&a)`. **Verified.**
  - The white-label path itself is in `src/nsboot/native/usb_device.c` L1755-1762. It
    reads the three `USB_BOOT_FLAGS` rows raw and takes the same per-bit majority. Then
    it reads `USB_WHITE_LABEL_ADDR` by ECC read.
  - Every definition and string is also read by ECC read (L1124, L1153). The ECC read
    happens only for definitions whose valid bit is set, and only when the address is
    non-zero (L1116), and definitions 0x0000 and 0xffff are rejected (L1144).

  So "majority" is right, but the precise citation is `usb_device.c` (R17-N1).
- **pico-sdk `otp_data.h` at 079c6f3.** It gives:
  - the rows `FLASH_DEVINFO` 0x054 and `USB_WHITE_LABEL_ADDR` 0x05c;
  - `WHITE_LABEL_ADDR_VALID` 0x400000, `WL_SCSI_INQUIRY_VERSION_STRDEF_VALID` 0x800;
  - `KEY_VALID` 0xf, `KEY_INVALID` 0xf00, `DISABLE_OTP_BOOT` 0x2000, `ENABLE_OTP_BOOT`
    0x4000, `SECURE_BOOT_ENABLE` 0x1;
  - `PAGEn_LOCK1.LOCK_BL` at bits 5:4 (0 = read/write, 1 = read-only, 2 and 3 =
    inaccessible).

  **Verified**, so the masks 0xfffffe, 0xff9fff and 0xfff0f0 are right.
- **picotool 2.3.1 `determine_chip_revision` / `revision_name`.** Unchanged since
  R16's check. **Verified.**
- **These stay pending H0:**
  - that the byte at 0x13 is the silicon revision on retail parts;
  - that `SCSI_INQUIRY_VERSION` is the fork's board version (this rests on
    `PLAN-R2-A.md`);
  - that the retail white-label string rows are ECC rows;
  - the datasheet check of the bit table, of the BRP and ECC read semantics, and of the
    boot ROM's three-copy read.

  §3b marks each of these.

## 4. The plan worker's judgement calls

| Choice | Verdict |
|---|---|
| The walk reads the address, the definitions and the board-version characters from raw bits 15:0, without undoing BRP | **Deterministic, but not the boot ROM's view.** The boot ROM reads all of these by ECC read (`usb_device.c` L1124, L1153, L1761), which undoes BRP and corrects single-bit errors. For a clean ECC row (bits 23:22 clear and 21:16 = `otp_calculate_ecc(15:0)`) the two views agree. For any other row they can differ, and then three things follow. §3b's "the walk follows the structure whenever the boot ROM would" (L309-310) is false. The fixed-row refusal and H0's confirmation judge a structure the boot ROM may not use. And rows the boot ROM uses may lie outside the id. A BOOTSEL host cannot create such a row after recording without changing the id (every walked row is hashed raw), so the gap needs a recorded retail layout with a non-clean walked row (R17-M1). |
| "Fixed row" = any row with a fixed bit (`CRIT1`, `BOOT_FLAGS0`/`1`, boot keys, page locks) | **Covers every row provisioning writes.** The writes are slot-1 key rows (boot keys), `KEY_VALID` and `KEY_INVALID` (`BOOT_FLAGS1`), `DISABLE_OTP_BOOT` (`BOOT_FLAGS0`) and page locks (S4's fixed order, L1260-1264). `CRIT1` is a superset (provisioning leaves it alone). The image install writes no OTP, and F7 removes the fork's OTP writer. The provisioned page locks change only pages 1 and 2 (spec §4.4). The image check must read those pages anyway (`CRIT1`, `BOOT_FLAGS`, `FLASH_DEVINFO`, `USB_BOOT_FLAGS`, the boot keys), so a page-lock write cannot make a walked row unreadable without breaking the image check itself. No finding. |
| S4 Done-when provokes the refusal "on the emulator, or on a mimic by spoofing in a `rehearsal` test build" | **Spoofing works; "the emulator" does not apply.** The S4 precheck is a picotool wrapper over BOOTSEL. `cmd/emu` is the fork firmware's emulator, with no boot ROM, OTP or picotool surface. A real write on a mimic would ruin it for honest runs, so spoofing is the right means. The same wording predates this round (R15-M2) (R17-N4). |
| "Records ship the preimage, raw reads as provenance" | **This demotes the ruling's primary record.** 04:55Z makes the raw inputs the primary record, and spec L430-433 says "the reference record's primary content is the raw inputs". The plan's record makes the preimage primary and the raw reads provenance. S3 checks id = SHA-256(preimage) at load, but never checks preimage = §3b(raw reads) (R17-M2). Comparing preimages (R16-M1) is sound in itself. |
| The "any copy" (OR) rule kept | Fine as a superset of the boot ROM's majority. The stated reason is off, though: with the valid bit set and address 0, the walk still walks the chip's own rows, while the boot ROM treats address 0 as no white label (R17-N1). |
| A walked definition or character past 0xfff | The script reads it as 0. §3b defines a definition there as zero but says nothing about characters there (R17-N2). |

## 5. Consistency

These places agree on everything this round touched: §3a, §3b, erratum 7, H0, S3, S4,
S7, A7, A9, §7, risk 9 and §9 item 10. That covers:
- the raw 24-bit ECC rows;
- the byte comparison;
- the fixed-row refusal;
- the single-read exception, with the typed ruling, never a default;
- the two-read and exception record fields;
- the "as §3b encodes it" wording.

There is one exception. Erratum 7 (L181-185) and risk 9 (L1758-1764) list the precheck's
refusal causes without the new fixed-row case (R17-N3). A9's registry text and A7's
menu are generic ("Refused: revision unknown") and need no change.

## 6. Spec agreement (6985014)

- §4.4 L419-433 agrees with §3b:
  - the silicon revision is §3b's token [R29-I1];
  - the encoding, vectors and display are plan §3b's;
  - every copy is emitted raw;
  - the raw inputs are the primary record.
- The fixed-row refusal agrees, in the same words ("a plan §3b fixed row or any row
  provisioning writes"), at L455-458, step 1 L553-556 and Failures L615-619. So does
  "H0 confirms retail units never point there; it cannot arise at the image check".
- The R29-M1 exception (L433-451) matches the plan word for word in substance.
- The precheck order (fixed bits, then id; an unreadable row leaves no id) at L549-552
  matches S4.
- The check sheet's "16 characters" (L1148) matches §3b.
- Two divergences remain:
  - spec L430 "primary content is the raw inputs" against the plan's "preimage, raw
    reads as provenance" (R17-M2);
  - spec L437-438 refuses recording "with different inputs (silicon revision, board
    version or revision rows)" with no pointer to §3b's byte comparison. That is
    harmless if "inputs" is read as §3b's encoding, but it invites the raw reading that
    R16-M1 closed (R17-M2).

## Findings

### R17-M1. The white-label walk reads raw bits 15:0, while the boot ROM reads the same rows through ECC (BRP undone, single-bit errors corrected); the claim that the walk follows the boot ROM, the fixed-row refusal and H0's confirmation hold only for clean rows

**Location:**
- §3b item 5 L291-292 ("The walk reads the address, each definition and each
  board-version character from bits 15:0 of the raw row");
- L309-311 ("so the walk follows the structure whenever the boot ROM would, and
  possibly more");
- item 5 L297-302 (the fixed-row refusal);
- H0 L528-531 and Done-when L568-570;
- the script `revid()` (`r(...) & 0xffff`).

**Evidence:**
- The boot ROM reads the white-label address with an ECC read
  (`usb_device.c` L1761, `row_read_ecc_cmd`). It reads each definition the same way
  (L1124), and each string (L1153).
- An ECC read is the hardware alias `otp_data[row]` (`bootrom_otp.h` L83-95,
  `varm_otp.c` L410-411). It inverts a row whose bits 23:22 are both set (`varm_otp.c`
  L394-397) and applies SECDED correction.
- For a row that is not a clean ECC encoding, raw 15:0 and the boot ROM's value differ:
  - **BRP set:** the boot ROM uses the inverted value, for example 0xf3ff for raw
    0xff0c00;
  - **one data bit set over a stored ECC:** the boot ROM uses the corrected value.

  If that row is `USB_WHITE_LABEL_ADDR`, a definition or a version character, the boot
  ROM follows a different structure or string than the walk does.
- Then:
  - the rows the boot ROM actually uses need not be in the id, so a BOOTSEL host can
    change them without changing it. That is the override erratum 7 condemns;
  - the precheck's fixed-row refusal, and H0's "no retail unit lands on a fixed row",
    are judged on a structure the boot ROM does not use;
  - the board version differs from the one BOOTSEL reports.
- After recording, a host cannot create such a row without changing the id, since
  every walked row is hashed as its full raw 24 bits. So the gap needs a recorded
  retail layout with a non-clean walked row. Retail units write the white label on the
  device (`writeOTPValues`), and nothing yet shows those writes never use BRP. H0 would
  see it, but nothing asks H0 to look.

**Fix** (either; the second adds an outcome, so it goes to the UI brainstorm thread as
R16-M2's did):
1. **The walk reads each row it follows as the boot ROM's ECC read would.** Invert the
   row if bits 23:22 are both set, then decode. A row that is not a clean encoding after
   the inversion counts as unreadable, so the precheck condemns it as (iii) under the
   04:55Z rule. This avoids implementing SECDED, whose syndrome table is datasheet-only,
   pending H0.
2. **Or the precheck refuses ("Refused: revision unknown") any board where a row the
   walk reads is not a clean ECC row** (bits 23:22 clear and bits 21:16 =
   `otp_calculate_ecc(15:0)`). With that, raw 15:0 is the boot ROM's value for every
   accepted board, and the vectors are unchanged.

In both cases:
- add an H0 check that every walked retail row is clean;
- add a vector with a BRP-set `USB_WHITE_LABEL_ADDR` (or definition 11), with an A7
  test;
- reword L309-311 to "for clean ECC rows".

### R17-M2. The plan's reference record makes the preimage primary and H0's raw reads "provenance", against 04:55Z and spec L430; no check ties the preimage to the raw reads

**Location:**
- §3b L327-329 ("each record carries that preimage, with H0's raw reads as
  provenance");
- S3 L1196-1205 ("computes each id from H0's raw inputs"; "loading a reference set
  recomputes every id from its record's preimage");
- S3 Done-when L1218-1219;
- the R16-M1 row L2339;
- spec (6985014) L430-433 ("The reference record's primary content is the raw inputs")
  and L437-438 ("different inputs").

**Evidence:**
- The 04:55Z ruling makes the raw inputs the PRIMARY record, with ids derived from
  them. H0 (L521-528) and the spec follow it.
- §3b's record wording reverses that for the shipped record. S3's load check proves
  only that id = SHA-256(preimage). A record whose preimage was not derived from its
  raw reads, through a builder bug or a hand edit, passes S3 unnoticed. Yet the raw
  reads are what any recomputation before S7 starts from.
- The spec's "different inputs" carries no pointer to §3b's byte comparison. Read next
  to "primary content is the raw inputs", it invites the raw comparison R16-M1 ruled
  out: under that reading, #1 and a sealed unit would be refused as different.

**Fix:**
- §3b: "each record carries H0's raw reads, the primary record (UI brainstorm ruling
  2026-10-05 04:55Z), and the preimage §3b derives from them; every comparison uses the
  preimage".
- S3: the builder and the load check both re-derive the preimage from the record's raw
  reads with A7's function. For a two-read record, from each qualifying unit's reads,
  which must agree. They refuse a record whose preimage or id differs. Add a Done-when
  test.
- Spec companion at L437-438: "with different inputs (plan §3b's encoding: silicon
  revision, board version or revision rows)".

### R17-N1. The "any copy" rule's citation and stated reason

**Location:** §3b L306-311.

**Evidence:**
- **The citation.** The cited `s_varm_step_safe_otp_read_rbit3_guarded` is the generic
  three-copy reader; the boot ROM uses it for `DP_DM_SWAP` (`varm_nsboot.c` L258). The
  white-label decision is made in `src/nsboot/native/usb_device.c` L1755-1762, which
  takes the same per-bit majority.
- **The stated reason.** The reason given for keeping the rule is that "an unwritten
  address of 0 would put the structure on the chip's own rows". But the rule does not
  prevent that: with the valid bit set and address 0, the walk emits rows 0x000 to
  0x00f (`CHIPID`, `RANDID`), so the id becomes per-chip and can never be recorded.
  The boot ROM treats address 0 as no white label (`usb_device.c` L1116).

**Fix:**
- Cite `usb_device.c` L1755-1762 (pico-bootrom-rp2350 master), pending H0.
- Add "an address of 0 is no white label, as in the boot ROM (`usb_device.c` L1116)".
  No vector changes, since none has the valid bit set with address 0.
- Or keep the superset walk, and reword the reason as "the valid bit is needed;
  OR is a superset of the boot ROM's majority".

### R17-N2. A board-version character past 0xfff is unspecified

**Location:** §3b L294-295 ("Rows past 0xfff do not exist: they are left out, and a
definition there counts as zero"); item 3 L256-259.

**Evidence:**
- A version definition can point past 0xfff (for example, address 0xff0 with offset
  0x20).
- The script reads such a character as 0 and keeps it, so the board version ends in
  U+0000 characters. The text says nothing on this, so an implementer might truncate
  the string or call it empty.

**Fix:** "a character in a row past 0xfff counts as 0x00 (U+0000)". Optionally add an
A7 case.

### R17-N3. Erratum 7 and risk 9 omit the fixed-row refusal

**Location:** erratum 7 L181-185 and risk 9 L1758-1764. Both list the precheck's
"Refused: revision unknown" causes as an id with no record and a known id whose rows
differ. The §3a row, §3b, S4 and the spec (L455-458, L615-619) also list a white-label
structure or string on a fixed row. This is the same class as R15-N2.

**Fix:** add ", or a white-label structure or string landing on a row with a fixed bit
(§3b item 5)" to both.

### R17-N4. S4 Done-when: "on the emulator" for precheck rows

**Location:**
- S4 Done-when L1426-1427 (the R16-M2 provocation);
- the same alternative at L1410 and L1434, and in R15-M2's text (L1315).

**Evidence:** `cmd/emu` (L119, L800) is the fork firmware's emulator. S4's precheck is a
picotool wrapper over BOOTSEL OTP reads, so the emulator cannot present a white-label
structure or OTP rows to it. Only the "spoofing in a `rehearsal` test build" branch can
produce the case.

**Fix:** name the mechanism: "by injecting raw OTP reads into S4's read layer in a
`rehearsal` test build". Drop "on the emulator" for precheck and image-check OTP rows,
or say what emulator would serve.

## Checks with no finding

- Both R16 rulings are folded as ruled, in the plan and in the spec mirror (spec §15
  L2314):
  - R16-I1: every ECC row hashed as its full raw 24 bits, the flipped-row vector, the
    source cited and pending H0;
  - R16-M2: refused at the precheck, an H0 row, and "cannot arise at the image check".
- The image-check claim (L301-302) holds. A board that passed the precheck has no
  walked fixed row. Provisioning writes no walked row. Any later change to a walked row
  changes the raw-hashed id, which (b) catches.
- The precheck order (fixed bits, then id, then the unreadable-row (iii), then the
  refusals) is consistent between S4 L1294-1307 and spec L549-556.
- A7's Done-when names V1 to V9 and a test per case, including V7 against V3, V8 and
  the V5/V9 refusal flag.
- S3 Done-when has the two-reads-differing-in-fixed-bits acceptance and the
  record-without-reads refusal.
- No rule in the diff goes beyond the rulings, apart from the judgement calls assessed
  in §4.

Tally: 0C/0I/2M/4N
