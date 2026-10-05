# Plan review R18 (re-check of draft 8, 8ab1c67)

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 8ab1c67 (branch
claude/project-thread-rcj081), diffed against 6985014. Checked against:
- `PLAN-R17.md` and the plan mirrors of `UI-R30-fold-check.md` (R30-N5, and R30-M2's
  CHIPID-only form in A7 and A9);
- the UI brainstorm ruling 2026-10-05 04:40Z with its refinement, and the UI brainstorm
  ruling 2026-10-05 04:55Z with its addendum, its second addendum, and its R16, R30-M2
  and R17-M1 rulings (all cited as 04:55Z);
- `design/SPEC_ui_refugium_wallet.md` at 8ab1c67;
- `design/agent-reports/PLAN-R15-revid-vectors.py` at 8ab1c67.

The working tree matches 8ab1c67 for both documents and the script. Line numbers are the
files at 8ab1c67.

## Summary

The bookkeeping is clean:
- Every R17 finding, the two R30 plan mirrors, the second addendum and both new rulings
  (R30-M2, R17-M1) have a row in the new §10 R17 table (L2441-2461). The live text
  matches every row.
- All thirteen vectors reproduce byte for byte. V10 to V13 behave as the plan states.
- §6 has no cycle, and no Depends line changed.
- The tables are intact. The only changed cell is the intended §3a row.
- The cited boot ROM and picotool lines say what the plan says they say.

No Critical and no Important finding. Six Minors, all at the edges of the new ECC-read
rule:
- **R18-M1.** The R16-M2 refusal and the R17-M1 condemnation collide. A white-label
  structure that lands on a row with a fixed bit is "Refused: revision unknown" with its
  id noted, but the walk now ECC-decodes that row too. Fixed rows are mostly raw
  (non-ECC) rows, so they often decode as uncorrectable, and the reference script then
  condemns the board with no id. Example: `BOOT_FLAGS1` with `KEY_VALID` 0x3. No text
  says which outcome wins.
- **R18-M2.** The plan's triggers for the CHIPID-only form are narrower than R30-M2 and
  the spec. A fixed-bit condemnation and the image check are not covered. §3b's "(b)
  catches a moved pointer" fails when the moved pointer reaches an uncorrectable row.
- **R18-M3.** Neither the pointer refusal nor the not-clean refusal is ever lifted by a
  record. The plan never says so (R30-M4 was not mirrored). The spec says it for the
  pointer refusal only.
- **R18-M4.** H0 does not schedule the datasheet and bench checks that the new ECC-read
  outcomes rest on. The boot ROM's ECC read has no software error path, so what
  "uncorrectable" does is a hardware fact.
- **R18-M5.** Counting every white-label row as a walked row is sound for the refusal.
  For condemnation it reaches rows the boot ROM never reads, which goes beyond the
  ruling's "a row the boot ROM would treat as uncorrectable".
- **R18-M6.** The spec still calls the raw reads "provenance", which the plan's R17-M2
  fold reversed.

Five Nits follow.

## 1. Fold check

| Input | Plan text at 8ab1c67 | §10 R17 row | Verdict |
|---|---|---|---|
| 04:55Z second addendum: valid-bit majority, with a vector | §3b L326-333 (majority, `usb_device.c` L1755-1762, pending H0, "replaces the earlier 'any copy' rule"); V10 L497-505; A7 Done-when L1088-1089; script `ubf` majority | L2450 | OK |
| R17-M1 ruling (do both) | §3b item 5 L296-306 (decode as the ECC read, hash still raw 24 bits), L318-324 (not-clean refusal, uncorrectable condemned (iii)); L338-340; erratum 7 L184-185; §3a row; H0 L594-597 and Done-when L632-634; A7 Done-when L1088-1091; S4 L1383-1386 and Done-when L1513-1516; risk 9 L1852-1853; V11, V12, V13 | L2451 | Folded. Precedence against R16-M2 unstated (R18-M1). H0's settle list incomplete (R18-M4). Walked-row scope (R18-M5) |
| R30-M2 ruling (CHIPID-only form) | A7 L1079-1083 and Done-when L1097-1098; A9 L1128-1131 and Done-when L1187-1188; S4 L1385 and Done-when L1513, L1515; §3b L338-340 | L2457 | Folded for the unreadable-row case. The fixed-bit-fault and image-check cases are missing (R18-M2) |
| R30-N5 (plan mirror) | A7 L1069-1070; S4 L1365-1366 and L1406 | L2458 | OK. One unqualified copy is left in S4 Done-when L1532 (R18-N4) |
| R30-M3 | Checked, no change; plan scope "#4's id only" matches spec L458-462 | L2459 | OK |
| R17-M2 | §3b L349-359; S3 L1276-1283 and Done-when L1293-1297 | L2452 | Folded. Wording "which must agree" (R18-N2). Spec not mirrored (R18-M6) |
| R17-N1 | §3b item 5 L290-292 (address 0 is no white label, `usb_device.c` L1116); majority cited to `usb_device.c`; the old reason dropped | L2453 | OK, verified against source |
| R17-N2 | §3b L308-310 (a character past 0xfff reads 0x00) | L2454 | OK, and the script matches |
| R17-N3 | Erratum 7 L182-185 and risk 9 L1849-1853 add both refusal causes | L2455 | OK |
| R17-N4 | S4 Done-when L1500-1502, L1511-1512, L1515-1516, L1525-1527 ("by injecting raw OTP reads into S4's read layer in a `rehearsal` test build"); no "on the emulator" remains in S4 | L2456 | OK |
| R30-M1, M4, N1 to N4 | Marked spec only | L2460 | M4's permanence has no plan counterpart (R18-M3) |

The R17 preamble (L2443-2447) marks the R16 "any copy" row as history.

## 2. §3b and the vectors

### 2.1 Reproduction

I ran `python3 design/agent-reports/PLAN-R15-revid-vectors.py` (exit 0). A script then
parsed both outputs and compared them. For each vector it also hashed the plan's own
hex.

| Vector | Script length / id / flag | Plan length / id / flag | Hex equal | sha256(plan hex)[:8] |
|---|---|---|---|---|
| V1 | 166 / 9f41bc8cc72ada92 | 166 / 9f41bc8cc72ada92 | yes | 9f41bc8cc72ada92 |
| V2 | 166 / 9f41bc8cc72ada92 | "same input as V1" / 9f41bc8cc72ada92 | script hex = V1's | — |
| V3 | 267 / 88f58bb3f975f2d5 | 267 / 88f58bb3f975f2d5 | yes | 88f58bb3f975f2d5 |
| V4 | 266 / 4a8526610172ebf8 | 266 / 4a8526610172ebf8 | yes | 4a8526610172ebf8 |
| V5 | 166 / a1f96837cb3248ca / REFUSED | 166 / a1f96837cb3248ca / refused | yes | a1f96837cb3248ca |
| V6 | 166 / c1683932c500588b | 166 / c1683932c500588b | yes | c1683932c500588b |
| V7 | 267 / 976056ede06f22d3 | 267 / 976056ede06f22d3 | yes | 976056ede06f22d3 |
| V8 | 252 / 316bd09cd7b94b7c | 252 / 316bd09cd7b94b7c | yes | 316bd09cd7b94b7c |
| V9 | 166 / 0c87d075d0d2c34e / REFUSED | 166 / 0c87d075d0d2c34e / refused | yes | 0c87d075d0d2c34e |
| V10 | 166 / cc4e669870566c42 | 166 / cc4e669870566c42 | yes | cc4e669870566c42 |
| V11 | 267 / a97b16f8516ce752 / REFUSED | 267 / a97b16f8516ce752 / refused | yes | a97b16f8516ce752 |
| V12 | 267 / a65004f89ddeff51 / REFUSED | 267 / a65004f89ddeff51 / refused | yes | a65004f89ddeff51 |
| V13 | UNREADABLE (no id) | "no id (condemned (iii) ...)" | n/a | — |

V1 to V9 are unchanged from 6985014: same hex and same ids. Every walked row in them is
clean, so the new decode changes nothing there.

### 2.2 V10 to V13 behave as stated

- **V10.** `USB_BOOT_FLAGS` is 0x400e00 in copy 0x059 only. The majority is 0, so no
  white-label row is emitted and the board version is empty. Rows 0x109 to 0x113 are
  present in the input but not emitted. Copy 0x059 still hashes raw (`59400e00`), and
  0x05c is emitted as its raw 0x0d0100.
- **V11.** 0x05c raw is 0xf2feff = ecc(0x0100) ^ 0xffffff, so bits 23:22 = 3 and bits
  15:0 = 0xfeff, as stated. The decode inverts it to 0x0d0100 (clean), so the walk
  follows V3's structure: the board version "5" and the same 16 + 4 string rows. The
  hash carries `05cf2feff`. The state is "repaired", so the board is refused.
- **V12.** 0x10b raw is 0x121300, one data bit off codeword 0x121301. Exactly one
  single-bit flip gives a codeword. The decode returns 0x1301, so the board version is
  "5" (`000135` in the preimage). The hash carries `10b121300`. Refused.
- **V13.** 0x10b raw is 0x121302, which differs from 0x121301 in data bits 0 and 1. The
  syndrome has even weight and no single flip gives a codeword, so the row is
  uncorrectable: no id, and the board is condemned (iii).

### 2.3 Implementability

§3b is implementable as written, with these exceptions:
- the precedence gap (R18-M1);
- the image check's no-id case (R18-M2);
- the single-BRP-bit wording (R18-N1).

The decode order is invert-if-both, then a check over bits 21:0, then single-bit
correction. That is stated at L297-299 and L319-321, and it matches the script's
`ecc_read`.

### 2.4 External facts

I cloned pico-bootrom-rp2350 master afresh (c6cdb17, "A4 bootrom"). `usb_device.c` and
`varm_otp.c` are byte-identical to the copies earlier rounds used. picotool 2.3.1
`main.cpp`, fetched now, is byte-identical to the earlier copy.

- **`usb_device.c` L1116.** `if (white_label.otp_row)`: address 0 means no white label.
  **Verified.**
- **L1124.** Each definition and value field is read by `row_read_ecc_cmd`, only for
  indices whose valid bit is set. **Verified.**
- **L1144.** A definition of 0x0000 or 0xffff is rejected (`(uint)(shword + 1) >= 2`).
  **Verified.**
- **L1153.** The string is read by one ECC access of `(src_bytes+1)&~1` bytes from
  `otp_row + row_offset`, which is ceil(bytes / 2) rows. That matches the walk's row
  count. **Verified.**
- **L1755-1762.** The three `USB_BOOT_FLAGS` rows are read raw and combined
  `(v0&v1)|(v1&v2)|(v2&v0)` (L1758). If `WHITE_LABEL_ADDR_VALID` is set, the address is
  read by ECC read (L1761). **Verified.**
  - The majority is boot-ROM software, so it is settled by source. What stays pending
    is only that this source is the mask ROM on retail parts (R18-N3).
- **L1761.** **Verified** (the ECC read of `USB_WHITE_LABEL_ADDR`).
- **`varm_otp.c` ECC table (L266-274).** It equals picotool 2.3.1's `otp_calculate_ecc`
  (main.cpp L5474-5486) on all 65536 inputs, which I checked exhaustively. The code has
  minimum distance 4, and its 22 syndrome columns are distinct, nonzero and of odd
  weight (a Hsiao SECDED code). picotool cites the OTP macro's datasheet ("TABLE 9:
  PARITY BIT GENERATION MAP FOR 16 BIT USER DATA (X24 SHF MACROCELL)").
- **`varm_otp.c` BRP write (L287-293).** **Verified.**
- **`varm_otp.c` BRP comment (L394-397).** "setting both bits 23:22 to flip the
  remainder of the row". **Verified.**
- **picotool 2.3.1 main.cpp L9247.** Its software BRP undo also requires both bits:
  `if (3 == (raw_value >> 22)) raw_value ^= 0xffffff`. That is a second source for the
  plan's both-bits rule (R18-N1).
- **`varm_otp.c` ECC read (L410-411).** `*(uint16_t *)buf = (uint16_t)
  inline_s_otp_read_ecc(row)`, which is `otp_data[row]` (`bootrom_otp.h` L83-96).
  **Verified.** There is no error check: the boot ROM takes whatever the hardware ECC
  alias returns.
  - So both correction and the response to an uncorrectable row happen in hardware: a
    bus fault, or a returned value. The source cannot settle either (R18-M4).
- **The RP2350 datasheet** (datasheets.raspberrypi.com) is unreachable from here: the
  proxy returns 403.
- **Stays pending H0:**
  - that the boot ROM version byte (0x13) is the silicon revision;
  - that `SCSI_INQUIRY_VERSION` is the board version;
  - that the white-label string rows are ECC rows;
  - the §3b bit table against the datasheet;
  - the hardware ECC alias's behaviour: BRP inversion when both bits are set, what it
    does when exactly one is set, single-bit correction, and the response to an
    uncorrectable row;
  - that retail walked rows are clean, and that no retail structure lands on a row
    with a fixed bit.

## 3. The plan worker's judgement calls

| Choice | Verdict |
|---|---|
| Every white-label row (the address, all 16 structure rows including the value fields at indices 0-3 and 7, and the string rows of all 11 definitions whatever their valid bits) counts as a walked row | **For the not-clean refusal: sound.** It is a superset of the rows the boot ROM ECC-reads (L1124 and L1153 read the value fields and strings when their valid bits are set). A refusal is the mild outcome, it keeps the decode independent of valid bits (the 04:55Z addendum already has the walk follow all 11 definitions), and H0 checks the same set. **For condemnation: it widens the ruling.** The R17-M1 ruling condemns "a row the boot ROM would treat as uncorrectable". A board whose rows the boot ROM reads are all clean, but where an unused value field or the string of an invalid definition is uncorrectable, is condemned (iii) with no id, although the boot ROM never reads that row. That is a new condemned outcome, and the spec's mirror ("a walked row the boot ROM would treat as uncorrectable", spec L547-548, L572-573) reads narrower than the plan (R18-M5). |
| A row with exactly one of bits 23:22 set is not clean, and is decoded without inversion | **Sound, and it keeps the ruling's meaning.** The board is refused whichever way the hardware decodes the row, unless the inverted reading would be uncorrectable or would steer the walk elsewhere. The no-inversion decode matches the boot ROM's own comment ("both bits") and picotool's software (L9247). But the text at L320 says only "bits 23:22 set", the one-bit decode is stated only in the script, and the hardware behaviour is not marked pending H0 (R18-N1). |
| Correction modelled as "exactly one single-bit flip yields a valid codeword" | **Sound.** The code has minimum distance 4, so at most one flip can ever give a codeword. "Exactly one flip" is therefore the set of words at distance 1 from a codeword, which is the set a standard syndrome decoder corrects. The columns are odd-weight and distinct. Errors of two bits give an even syndrome (detected). Errors of three or more give either a column (miscorrected, by both) or an odd non-column syndrome (uncorrectable, by both). So the model equals a Hsiao SECDED decoder bit for bit, assuming the hardware uses picotool's matrix (two sources agree, and picotool cites the macro's datasheet). It does not settle what the hardware alias does on an uncorrectable read. The boot ROM has no error path (L410-411): if the alias returns a value instead of faulting, the boot ROM follows that value. The plan's "unreadable, condemned" stays fail-safe in that case, but it is a hardware fact pending H0, not a boot ROM rule (R18-M4). |

## 4. Consistency

These places agree on the majority rule, the decode, the not-clean refusal, the
uncorrectable condemnation and the vectors:
- §3a row (L232);
- §3b;
- erratum 7 (L182-188);
- H0 (L594-599, L632-634);
- S3;
- S4 (L1381-1386, Done-when L1511-1516);
- A7 (L1079-1098);
- A9 (L1128-1131, L1187-1188);
- risk 9 (L1849-1853).

§7 and §9 are untouched and still agree. They carry no white-label rule, and §9 item
10's #4 single-read exception matches §3b, H0, S3 and S7.

The gaps:
- **Fixed-row refusal against uncorrectable condemnation**, in §3b L312-324 and S4
  L1381-1386 (R18-M1).
- **The no-id triggers.** A7 L1079 says "(a revision row the precheck cannot read)".
  The spec (L376-377) says "a condemned check that ended before the id was computed, or
  a revision row that could not be read". The image check (L1420-1437) has no no-id
  case, and §3b L316-318 says a moved pointer is caught by (b) (R18-M2).
- **Permanence.** Erratum 7 L186-188, the §3a row, S4 L1392-1396 and risk 9 L1854-1856
  say an id with no record is provisioned once a record ships, without excepting the
  two §3b item 5 refusals (R18-M3).

**§6.** A scripted DFS over §6 finds no cycle and 59 phases, all upstream of R4. Every
Depends clause in the file is unchanged from 6985014 (the extracted Depends text is
byte-identical; the diff only reflows the lines around it).

**Tables.** There were 23 tables at 6985014 and there are 24 at 8ab1c67.
- Tables 0 to 22 are byte-identical except one cell, the §3a "White-label and other
  retail OTP rows" row. Its change (the not-clean refusal, R17-M1) is intended.
- The new R17 table has a header, a separator and 11 rows, all with 2 columns.
- No ragged rows anywhere.

## 5. Spec agreement (8ab1c67)

- **Agrees with the plan:**
  - the token, framing and display;
  - copies raw, and comparisons by preimage;
  - the #4-only exception (spec L458-462);
  - the pointer refusal and its permanence (L484-487);
  - the not-clean refusal (L471-473, L580-582);
  - the uncorrectable condemnation (L547-548, L572-573);
  - the CHIPID-only form (L376-381);
  - "the walk decodes each walked row as the boot ROM's ECC read does" (L487-489).
- **Diverges:**
  - spec L440-442 "the shipped reference record carries each id's preimage ..., with
    those reads as provenance" against plan §3b L349-352 (R17-M2 fold: "each record
    carries H0's raw reads, the primary record ..., and the preimage") (R18-M6);
  - the spec's not-clean and uncorrectable wording ("a white-label row the walk reads",
    "a walked row the boot ROM would treat as uncorrectable") against the plan's
    "every white-label row is a walked row" (R18-M5);
  - the spec gives the CHIPID-only form more triggers than the plan does (R18-M2);
  - the spec makes the pointer refusal permanent, but not the not-clean refusal
    (R18-M3);
  - §15's R30 preamble (L2349-2350) is unwrapped and names only the R30-M2 ruling,
    though the table carries an R17 mirror row (R18-N5).

## Findings

### R18-M1. The fixed-row refusal (R16-M2) and the uncorrectable-row condemnation (R17-M1) collide; the reference script silently makes condemnation win

**Location:**
- §3b item 5 L312-324;
- §3b L338-340;
- S4 L1381-1386;
- the script `revid()` (it returns 'unreadable' before testing `ext & FIXEDROWS`).

**Evidence:**
- R16-M2 (04:55Z) makes a structure or string landing on a row with a fixed bit
  "Refused: revision unknown", "the id is still computed and noted".
- R17-M1 (04:55Z) makes an uncorrectable walked row unreadable, so the board is
  condemned (iii) with no id.
- Rows with a fixed bit are mostly non-ECC rows (`CRIT1`, `BOOT_FLAGS0`, `BOOT_FLAGS1`,
  the page locks), so ECC-decoding them often gives "uncorrectable". With the script:
  - `ecc_read(0x000003)` and `ecc_read(0x000005)` are uncorrectable;
  - a structure at 0x048 over `BOOT_FLAGS1` with `KEY_VALID` 0x3 (slots 0 and 1, the
    provisioned state, or a prefix state) gives `(None, 'unreadable')`;
  - a structure at 0x040 over `CRIT1` 0x000005 gives the same;
  - a structure at 0xf80 over retail page locks 0x040404 decodes as correctable, so it
    gives 'refused'.
- So the outcome for the R16-M2 case depends on incidental bit patterns in the fixed
  rows. The plan never says which rule wins, and S4's order ("after the fixed bits the
  precheck computes the revision id") does not settle it. Both rulings speak to this
  case, and they give different outcomes, different A7 picks and different registry
  states (condemned, or unprovisioned with the id noted).

**Fix** (either; a choice between two rulings, so send it to the UI brainstorm thread if
the first is not taken as already implied by R16-M2's wording):
1. **The fixed-row refusal wins.** "A walked row with a fixed bit is not ECC-checked: a
   structure or string landing there is Refused: revision unknown with the id noted,
   whatever that row decodes to; for the walk, such a row reads as its ECC-decoded value,
   or 0 when uncorrectable." Then make the script test `ext & FIXEDROWS` before
   'unreadable', and add a vector (a structure at 0x048 with `BOOT_FLAGS1` 0x000003,
   refused, with an id) and an A7 test.
2. **Or condemnation wins.** State it in §3b item 5, S4 and spec step 1, and add the same
   vector, flagged unreadable.

### R18-M2. The plan's no-id (CHIPID-only) triggers are narrower than R30-M2 and the spec; the image check has no no-id case, and §3b says (b) catches a moved pointer even when no id can be computed

**Location:**
- A7 L1079-1083 ("When no revision id exists (a revision row the precheck cannot
  read)");
- S4 L1361-1366 and L1381-1386;
- the image check L1420-1437;
- §3b L316-318 ("a moved pointer changes the id, which (b) catches");
- S4 Done-when L1513-1516.

Against: spec L376-381 ("a condemned check that ended before the id was computed, or a
revision row that could not be read") and L519-521 (the image check: "a revision row it
cannot read leaves no id, and the board is entered online by CHIPID alone").

**Evidence:**
- **Fixed-bit faults.** R30-M2 named a fixed-bit fault as a second no-id path ("Only
  then the revision id"). The spec keeps that reading. The plan's S4 says only that the
  precheck "evaluates the fixed bits ... anything else condemns" and "after the fixed
  bits ... computes the revision id". Whether a fixed-bit condemnation computes an id is
  open, and if it does not, A7's form does not cover it.
- **The image check.** A BOOTSEL host can set bits in `USB_WHITE_LABEL_ADDR` on a
  provisioned board (BRP lets it change the decoded value), and so steer the walk onto
  an uncorrectable row. The image check then has no id, so (b) cannot compare it with
  the sheet. The plan's image check states no outcome for this. The board should be
  (iii), with the CHIPID-only form, and the spec's "any OTP row the check cannot read
  counts as a mismatch" says so. The plan does not.

**Fix:**
- S4 precheck: "on a fixed-bit fault the revision id is still computed when every
  revision row reads (shown with the CHIPID and check characters over both); otherwise
  A7's CHIPID-only form". Or state the reverse, and widen A7's trigger list to "any
  condemned outcome without an id".
- Image check: "a revision row it cannot read, an uncorrectable walked row included,
  leaves no id: (iii), condemned, with A7's CHIPID-only form".
- §3b L316-318: "... which (b) catches, or, if the new pointer reaches an uncorrectable
  row, the no-id (iii)".
- A7: list the triggers to match spec L376-377.
- Add an S4 Done-when row for each new path, by injected raw reads.

### R18-M3. Neither §3b item 5 refusal is ever lifted by a record, but the plan says an unrecorded id is provisioned once a record ships; the spec says it only for the pointer case

**Location:**
- erratum 7 L186-188 ("an id with no record can be provisioned once a signed Sitting
  release carries its values");
- the §3a row ("an id with no record is provisioned later once its values ship");
- S4 L1392-1396;
- risk 9 L1854-1856;
- §3b L312-324 (both refusals unconditional);
- spec L484-487 (pointer only).

**Evidence:**
- The pointer and not-clean refusals do not depend on a record. A refused board whose
  id is unrecorded therefore falls under "can be provisioned once its values ship",
  which is false for it.
- UI R30-M4 fixed this in the spec for the pointer case only and was marked "spec only"
  (L2460). The not-clean refusal, new this round, has the same shape in both documents.

**Fix:**
- Plan §3b item 5, erratum 7, the §3a row, S4 and risk 9: "a board refused because its
  white-label structure or a string lands on a row with a fixed bit, or because a walked
  row is not a clean ECC encoding, stays unprovisioned under every release, whatever is
  recorded for its id (H0 confirms retail units are neither; else a spec change before
  S4 ships)".
- Spec L484-487: add the not-clean case.
- Optionally have S3 refuse to record an id whose raw reads show either case.

### R18-M4. H0 does not schedule the datasheet and bench checks that the new ECC-read outcomes rest on; the boot ROM itself has no "uncorrectable" path

**Location:**
- H0 L597-599 ("H0 also settles §3b's items pending H0 (the version byte, the
  board-version field, the string rows' ECC form)");
- H0 Done-when L638-640 ("the §3b bit table is checked against the RP2350 datasheet's
  OTP register section");
- §3b L281-286, L299-305 and L326-331 ("pending H0's datasheet check").

**Evidence:**
- §3b now decides refused against condemned on four behaviours of the hardware ECC
  alias:
  - BRP inversion when both bits are set;
  - what happens when exactly one is set;
  - single-bit correction;
  - "a worse one uncorrectable".
- These sit in the datasheet's OTP chapter, not its register section, and H0's settle
  list and Done-when name neither.
- The boot ROM's ECC read is `*(uint16_t *)buf = (uint16_t) inline_s_otp_read_ecc(row)`
  (`varm_otp.c` L410-411; `bootrom_otp.h` L83-96), with no status check. Whether an
  uncorrectable row faults the bus or returns a value is purely hardware. If it returns
  a value, the boot ROM follows that value, and "the boot ROM would treat it as
  uncorrectable" has no software meaning. The plan's condemnation stays fail-safe, but
  that is a choice, not a boot ROM fact.
- The datasheet was unreachable here (403), so none of this can be settled now.

**Fix:**
- Add to H0's settle list and Done-when: "the hardware ECC read semantics §3b item 5
  uses (BRP inversion with both bits, the one-bit case, SECDED correction and detection,
  and what an uncorrectable read returns), from the datasheet's OTP chapter".
- Add a bench check on an E3a 4 MB Pico 2 (an OTP-only rehearsal board): raw-write a
  BRP row, a one-bit-BRP row, a single-bit-error row and a two-bit-error row in a spare
  user row, ECC-read each with the pinned picotool, and record what comes back.
- In §3b, say that the boot ROM source has no error path, so "uncorrectable" is the
  hardware alias's behaviour, pending H0.

### R18-M5. Every white-label row counts as walked, so an uncorrectable row the boot ROM never reads condemns; that widens the R17-M1 ruling, and the spec's mirror reads narrower

**Location:**
- §3b L318-324 ("Every white-label row (the address row, the 16 structure rows and
  every string row) is a walked row ... a walked row the ECC read cannot correct is
  unreadable, so the engraver is condemned");
- the script (`for a in ext: d16(a)`);
- spec L471, L547-548, L572-573, L580 ("a white-label row the walk reads", "a walked
  row the boot ROM would treat as uncorrectable").

**Evidence:**
- The ruling: "A row the boot ROM would treat as uncorrectable counts as unreadable:
  condemned (iii)".
- The boot ROM reads a value field or a string only when its valid bit is set
  (`usb_device.c` L1118, L1144).
- Under the plan, a board whose boot-ROM-read rows are all clean, but whose unused
  string row (an invalid definition's) is uncorrectable, is condemned with no id. Under
  the ruling's words it would not be. For the not-clean refusal the superset is
  harmless and sound (§3 above), but condemnation is the strongest outcome, and this is
  a case the ruling did not decide.
- The R17 table row (L2451) does disclose "(every white-label row)".

**Fix** (either; the first may need the UI brainstorm's confirmation, since it adds a
condemned case):
1. **Keep the superset and confirm it.** Ask the UI brainstorm to confirm, and mirror
   the exact set in the spec ("any white-label row, plan §3b item 5, whether or not the
   boot ROM reads it").
2. **Or split the outcome.** An uncorrectable row the boot ROM would read under the
   majority valid bits (the address, the value fields and definitions whose valid bit
   is set, the strings of valid definitions) is (iii). Any other uncorrectable
   white-label row is "not clean", refused with the id noted. Add a vector for each.

### R18-M6. The spec still calls H0's raw reads "provenance" of a shipped preimage, against the plan's R17-M2 fold

**Location:** spec L439-442 ("the shipped reference record carries each id's preimage
(plan §3b's encoding), with those reads as provenance") and its §15 R30-M1 row (L2355).
Against: plan §3b L349-352 ("each record carries H0's raw reads, the primary record (UI
brainstorm ruling 2026-10-05 04:55Z), and the preimage §3b derives from them") and S3
L1279-1283 (re-derivation at build and load).

**Evidence:** R17-M2's fix asked for exactly this wording change. The spec's R30-M1
fold, written in the same commit, copied the plan's superseded R16-M1 wording. The two
documents now disagree on what the reference record's primary content is, which is the
point 04:55Z ruled on.

**Fix:** spec L440-442: "the shipped reference record carries those raw reads, the
primary record, and the preimage plan §3b derives from them; plan S3 re-derives the
preimage from the reads at build and at load". Add a §15 row citing plan R17-M2.

### R18-N1. "bits 23:22 set" at L320 is ambiguous, and the one-bit decode is only in the script

**Location:** §3b L297-299 and L319-321; the script `ecc_read` (`elif raw >> 22`).

**Evidence:** L298 inverts a row only when both bits are set. L320 calls a row not
clean when "bits 23:22 set", which can be read as "both". The script treats either bit
as not clean, decodes a one-bit row without inversion, and runs correction over bits
21:0 only. picotool 2.3.1 main.cpp L9247 (`3 == (raw_value >> 22)`) supports the
both-bits rule.

**Fix:** L320: "either of bits 23:22 set (a row with exactly one set is decoded without
inversion, and correction covers bits 21:0 only; the hardware's behaviour for one bit is
pending H0)". Cite picotool L9247 beside `varm_otp.c` L394-397. Optionally add a vector.

### R18-N2. "from each qualifying unit's reads, which must agree": it is the preimages that agree, not the reads

**Location:** §3b L357-358; S3 L1281-1282.

**Evidence:** two qualifying units' raw reads differ in their fixed bits (#1's slot-1
`KEY_VALID` against a sealed unit), which is why S3 accepts "two reads whose raw rows
differ only in fixed bits" (L1294-1295). Read literally, "the reads must agree" refuses
that pair.

**Fix:** "re-derives a preimage from each qualifying unit's raw reads; the preimages
must be equal, and equal to the record's".

### R18-N3. The majority rule is settled by boot ROM source; "pending H0's datasheet check" over-pends it

**Location:** §3b L326-331.

**Evidence:** `usb_device.c` L1755-1758 reads the three rows raw and takes
`(v0&v1)|(v1&v2)|(v2&v0)` in software. No datasheet text can change that. What remains
open is only that this source matches the retail mask ROM (c6cdb17 is tagged "A4
bootrom"; an A2 part's ROM may differ).

**Fix:** "verified in pico-bootrom-rp2350 source (A4); H0 confirms the silicon revision
of retail units". Optional.

### R18-N4. One unqualified "a state changed between reads" remains

**Location:** S4 Done-when L1532 ("a state changed between reads condemned"). L1503 in
the same Done-when is qualified (R30-N5 class).

**Fix:** "an OTP state changed between reads on the same CHIPID condemned", or drop it
as a duplicate of L1503.

### R18-N5. Spec §15 R30 preamble

**Location:** spec L2349-2351.

**Evidence:** the second line is unwrapped. The preamble names only "the UI brainstorm
ruling 2026-10-05 04:55Z on R30-M2", but the table also carries the R17 mirror row
(the R17-M1 ruling, L2364). The header (L116-118) likewise omits the R17 mirror.

**Fix:** wrap the preamble. Name "its second addendum and its R30-M2 and R17-M1
rulings". Add the not-clean refusal to the header's draft-22 note.

## Checks with no finding

- **The second addendum** is folded with its vector. The "any copy" rule is gone from
  the live text (only the R16 history row keeps it, marked as history).
- **The R17-M1 ruling** is folded as ruled: the decode, the refusal, the condemnation,
  H0's clean-row confirmation, the BRP-pointer and corrected-row vectors, and the hash
  over all 24 raw bits.
- **R30-M2's form** has a test in both A7 and A9.
- **A9 refuses the form for provisioning.** That matches the ruling's "allowed only for
  recording a condemned outcome".
- **The rehearsal provocations** for V11 to V13's classes go through injected raw reads,
  so no mimic is burned.
- **The address-0 rule.** No vector had the valid bit with address 0, so ids are
  unchanged, as the R17 row says.
- **R17-N2.** The script's character past 0xfff reads 0, as the text says.

Tally: 0C/0I/6M/5N
