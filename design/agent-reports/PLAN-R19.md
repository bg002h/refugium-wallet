# Plan review R19 (re-check of draft 8, a468240)

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at a468240 (branch
claude/project-thread-rcj081), diffed against 8ab1c67. Checked against:
- `PLAN-R18.md` and the plan-side items of `UI-R31-fold-check.md` (R31-M2, M3, N7);
- the UI brainstorm ruling 2026-10-05 04:40Z with its refinement, and the UI brainstorm
  ruling 2026-10-05 04:55Z with its addenda and its R16, R30-M2, R17-M1 and R18 rulings
  (R18-M1: condemnation wins, (iii), CHIPID-only form; R18-M5: only rows the boot ROM
  actually reads can condemn, any other uncorrectable row is "Refused: revision unknown",
  permanent);
- `design/SPEC_ui_refugium_wallet.md` at a468240;
- `design/agent-reports/PLAN-R15-revid-vectors.py` at a468240.

The working tree matches a468240 for `design/`. Line numbers are the files at a468240.
Python was run with `-B`; no `__pycache__` was left.

## Summary

The bookkeeping is clean:
- Every R18 finding, the three plan-side R31 items and both R18 rulings have a row in
  the new §10 R18 table (L2534-2554), and the live text matches every row.
- All fifteen vectors reproduce byte for byte. V14 and V15 behave as the plan states.
- §6 has no cycle (59 phases, all upstream of R4), and every Depends clause is
  byte-identical to 8ab1c67.
- The tables are intact. The only changed cell is the intended §3a row, and the new R18
  table has 13 rows of 2 columns.
- Every cited boot ROM and picotool line says what the plan says it says. Two
  exceptions concern what those lines imply (R19-M2, R19-M5).

No Critical and no Important finding. Five Minors:
- **R19-M1 (question 3).** The boot-ROM-read string set is wider than the ruling. It
  counts rows past the consumer's buffer, and it counts the strings of Unicode
  definitions at indices 8 to 15, which the boot ROM never reads (`usb_device.c` L1146).
  The second case also contradicts §3b item 3. Recommend narrowing, with the exact rule
  below. Keeping the wider set would be RULE.
- **R19-M2.** H0's bench check says "ECC-reads each with the pinned picotool". picotool
  2.3.1's `otp get` never does a hardware ECC read: it reads raw and prints bits 15:0.
  Only `otp dump --ecc` does. §3b's L9247 citation is that same display path.
- **R19-M3.** V14's rows fail the precheck's fixed bits first: they are (i), not (iii).
  The precedence case is reachable only with `KEY_VALID` 0x3 over the pinned slot-1
  hash. S4's "V14's case" test needs that state spelled out.
- **R19-M4.** The image check's new no-id condemnation is placed before the CHIPID
  comparison, so a different CHIPID can be condemned instead of getting "no verdict".
- **R19-M5.** §3b pends "that retail units run that ROM" on H0. The R18-M5 row set rests
  on the same A4 source. But H0's settle list and Done-when never schedule that check.

Four Nits follow.

## 1. Fold check

| Input | Plan text at a468240 | §10 R18 row | Verdict |
|---|---|---|---|
| R18-M1 ruling (condemnation wins) | §3b item 5 L338-342; V14 L562-565; §3b vector preamble L440-441; S4 L1444-1447 and Done-when L1580-1581; A7 Done-when L1147; script (`boot` test before `refused`) | L2544 | Folded. V14's precheck reachability (R19-M3) |
| R18-M2 / R31-M3 (no-id cases) | §3b L322-325, L362-367; A7 L1132-1137 and Done-when L1154-1156; A9 Done-when L1245-1247; S4 L1437-1438, image check L1483-1486, Done-when L1583-1585; §3a row | L2545 | Folded. Image-check order against the CHIPID row (R19-M4). The attribution to "R30-M2 option 1" (R19-N2) |
| R18-M3 / R31-M2 (item-5 refusals permanent) | erratum 7 L187-193; §3a row; §3b L344-346; S4 L1447-1448 and L1454-1456; risk 9 L1921-1929 | L2546 | OK |
| R18-M4 (ECC-read semantics) | §3b L308-311; H0 L643-651 and Done-when L690-694 | L2547 | Folded. The bench names a picotool path that cannot measure the hardware (R19-M2). H0 Depends (R19-N1) |
| R18-M5 ruling (only rows the boot ROM reads) | §3b L333-344; V15 L566-577; S4 L1443-1446, Done-when L1581-1583; A7 L1147-1148; script `boot` set | L2548 | Folded with a wider set than "actually reads" (R19-M1) |
| R18-M6 | Spec only. Spec L444-450 now has the raw reads as the primary record, shipped, with the preimage derived from them | L2549 | OK |
| R18-N1 | §3b L328-333 | L2550 | OK in text. The L9247 support is weaker than stated (R19-M2) |
| R18-N2 | §3b L384-386; S3 L1383-1385 | L2551 | OK |
| R18-N3 | §3b L349-355 | L2552 | Folded. It cites a review report for the ROM tag, and H0 does not schedule the pended check (R19-M5) |
| R18-N4 / R31-N7 | S4 Done-when L1588-1589 | L2553 | OK. No unqualified "state changed between reads" remains |
| R18-N5; R31-M1, N1 to N6, N8 | Spec only | L2554 | OK (spec R31 rows L2396-2407) |

The R18 preamble (L2536-2540) marks the R17 table's "(every white-label row)"
condemnation as history.

## 2. §3b and the vectors

### 2.1 Reproduction

I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py` (exit 0). A script
then parsed the plan's vector block (L445-578) and the script output and compared them.
For each vector it also hashed the plan's own hex.

| Vector | Script length / id / status | Plan length / id / status | Hex equal | sha256(plan hex)[:8] |
|---|---|---|---|---|
| V1 | 166 / 9f41bc8cc72ada92 | 166 / 9f41bc8cc72ada92 | yes | 9f41bc8cc72ada92 |
| V2 | 166 / 9f41bc8cc72ada92 (hex = V1's) | "same input as V1" / 9f41bc8cc72ada92 | n/a | — |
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
| V14 | UNREADABLE (no id) | "no id (condemned (iii), which wins ...)" | n/a | — |
| V15 | 267 / e9adc6bf44fd35fa / REFUSED | 267 / e9adc6bf44fd35fa / refused | yes | e9adc6bf44fd35fa |

V1 to V13 are unchanged from 8ab1c67: same hex and same ids. The new `boot` set changes
no earlier status.

### 2.2 V14 and V15 behave as stated

- **V14.** The majority of `USB_BOOT_FLAGS` is 0x400018: the address is valid, and so
  are entries 3 (`LANG_ID`, a value field) and 4 (the manufacturer definition).
  - 0x05c decodes cleanly to 0x0048, so the structure is 0x048 to 0x057. It overlaps
    `BOOT_FLAGS0` and `BOOT_FLAGS1`, so the fixed-row refusal would apply.
  - The boot ROM's rows are {0x05c, 0x04b, 0x04c}. 0x04b and 0x04c hold raw 0x000003,
    which `ecc_read` finds uncorrectable.
  - So the status is 'unreadable', with no id. The script tests `boot` before
    `ext & FIXEDROWS`, so condemnation wins.
  - The precheck, though, reaches none of this with these rows (R19-M3).
- **V15.** Definition 13 (0x10d) holds raw 0x000003, which is uncorrectable, and its
  valid bit (bit 13) is clear in the majority (0x400e00).
  - So 0x10d is a walked row but not a boot row. It counts as 0 for the walk, so no
    string rows are added.
  - The state is not clean, so the board is refused with the id. The preimage carries
    `010d000003`, the raw row, and the id is e9adc6bf44fd35fa, as stated.

### 2.3 External facts

pico-bootrom-rp2350's upstream HEAD is still c6cdb17 ("A4 bootrom", the repository's
only commit and tag; checked with `git ls-remote`). The local copy is that commit.

- **`usb_device.c` L1118-1124.** A structure row is ECC-read only when its valid bit is
  set. **Verified.**
- **L1144-1153.** A definition is rejected when it is 0x0000 or 0xffff (L1144). A
  Unicode definition is rejected when the caller's buffer is ASCII (L1146). The read
  length is `MIN(buf_max_bytes, src_bytes)` (L1149-1152), and the read is issued at
  L1157 with `(src_bytes+1)&~1` bytes. **Verified.** L1146 matters for R19-M1.
- **L1758-1761.** The copies are combined by majority, and the address is ECC-read only
  under `WHITE_LABEL_ADDR_VALID`. **Verified.**
- **`varm_otp.c` L410-411.** The ECC read is `*(uint16_t *)buf = (uint16_t)
  inline_s_otp_read_ecc(row)`. The only error path in that loop is the lock and key
  check at L381-385, which runs before the read. **Verified:** no ECC error path.
- **picotool 2.3.1 main.cpp L9247.** `if (3 == (raw_value >> 22)) raw_value ^= 0xffffff`
  is present. **Verified**, but it sits in `otp get`'s display loop, which runs only for
  redundant copies i ≥ 1 (L9244). That path reads rows raw (`bEcc = 0`, L9187 and
  L9194) and prints raw bits 15:0 as "VALUE" without correction (L9253-9256). So it is
  not an ECC read (R19-M2).
- **The RP2350 datasheet** is unreachable from here: the proxy returns 403 on CONNECT
  to datasheets.raspberrypi.com.
- **Stays pending H0:**
  - the version byte as the silicon revision, and the board-version field;
  - the string rows' ECC form;
  - the hardware ECC alias: BRP with both bits, the one-bit case, SECDED correction,
    and what an uncorrectable read returns;
  - the §3b bit table against the datasheet;
  - that retail units' silicon runs the A4 ROM, so that the majority rule, the
    address-0 rule and the R18-M5 boot-row set (all A4 source) apply (R19-M5);
  - that retail walked rows are clean, and that no retail structure lands on a row with
    a fixed bit.

## 3. Question 3: "all string rows of a valid definition count as read"

The plan says (L336-338): "the string rows of each such definition other than 0x0000 and
0xffff (L1144-1153), all its rows counted although the boot ROM may read fewer into a
shorter buffer". The script does the same (`boot |= rows_i` whenever the valid bit is
set and `d` is not 0x0000 or 0xffff).

**It widens the ruling in two ways.** The ruling says "only rows the boot ROM actually
reads can condemn".

- **Rows past the buffer.** The boot ROM reads `ceil(min(B, L) / 2)` rows, where B is
  the consumer's buffer in bytes. B is fixed per index:
  - 4 to 6: 30 bytes for an ASCII definition, 60 for Unicode (`nsboot_usb_client.c`
    L275, `0x80 | 30`; `usb_device.c` L1147-1148);
  - 8 (volume label): 11 (`usb_virtual_disk.c` L487, L526);
  - 9, 10 and 11 (SCSI vendor, product and version): 8, 16 and 4 (`scsi_ir.h` L21-23
    through `usb_msc.c` L242-244);
  - 12 to 15: 127 (`MAIL_MERGE_MAX_ITEM_LENGTH`, `index_html.h` L14;
    `usb_virtual_disk.c` L385).

  Example, run against the script: V3 with definition 11 = 0x1309 (9 ASCII characters,
  rows 0x113 to 0x117) and row 0x116 uncorrectable. The script returns 'unreadable', so
  the board is condemned with no id. The boot ROM reads only 0x113 and 0x114.
- **Unicode definitions at indices 8 to 15.** Every consumer of these indices passes an
  ASCII buffer (`white_label_copy_ascii`), and L1146 then skips the definition: no
  string row is read at all. §3b item 3 says this itself (L267-269: "A Unicode
  definition is ignored by the boot ROM for this field"). The disclosure at L337-338
  covers only the shorter-buffer case, not this one.

  Example: V4 (definition 11 = 0x1381, Unicode) with row 0x113 raw 0x000003. The script
  returns 'unreadable', condemned with no id, although the boot ROM reads none of the
  string.

**Does it matter?**
- **Safety:** no. Every affected board is already non-clean, so it is refused for good
  either way, and no seed reaches it.
- **At the image check:** no. The id changes, so (b) condemns it as (iii) either way;
  only the form differs (CHIPID-only, or with an id).
- **At the precheck, it changes the outcome class.** The board is condemned (iii) with
  the CHIPID-only form, the condemned custody text ("Never use this SeedHammer again
  ..."), A7's condemned pick and the registry state "condemned". It should be "Refused:
  revision unknown", permanent, with the id noted and the registry state unprovisioned.
  This is exactly the distinction the R18-M5 ruling drew.
- **The text contradicts itself.** The plan's own sentence opens "Only a row the boot ROM
  itself reads can condemn", and item 3 states the Unicode skip.
- **The spec mirrors the ruling, not the plan.** Spec L502-503 says "only rows the boot
  ROM actually reads can condemn".

**Recommendation: narrow (R19-M1).** The caps are compile-time constants in the cited
source, so the narrowing costs a small table and no new external fact. It sits under the
same A4-ROM caveat as the rest of item 5 (R19-M5). Narrowing implements the ruling as
written, so it needs no owner ruling. Keeping the wider set would be a change of the
ruling's meaning (RULE).

## 4. Consistency

These places agree on the R18 rules: the boot-row condemnation, its precedence,
permanence, the no-id cases and the CHIPID-only form:
- §3a row (L236);
- §3b;
- erratum 7 (L183-196);
- H0 (L638-651, L686-694);
- S3 (L1383-1385);
- S4 (L1437-1490, Done-when L1576-1589);
- A7 (L1132-1156);
- A9 (L1186-1188, L1245-1247);
- risk 9 (L1913-1935).

S7, §7 and §9 are untouched and carry no white-label rule. §9 item 10's #4
single-read exception still matches §3b, H0, S3 and S7.

The gaps:
- the image check's no-id step against the CHIPID row (R19-M4);
- V14 at the precheck (R19-M3);
- H0's schedule (R19-M2, R19-M5, R19-N1);
- the §3a row's precedence wording (R19-N3).

**§6.** A scripted DFS over §6 finds no cycle and 59 phases, all upstream of R4. All 51
Depends clauses are byte-identical to 8ab1c67. H0's bench rows now burn OTP on a Pico 2,
but H0's Depends and §6 row do not name §9 item 5 (R19-N1). That adds no edge, since §9
items are not phases.

**Tables.** There were 24 tables at 8ab1c67 and there are 25 at a468240.
- Tables 0 to 23 are byte-identical except table 1's §3a "White-label and other retail
  OTP rows" row, which is the intended R18-M2/M3 change.
- The new table (L2542) has a header, a separator and 11 rows, all with 2 columns.
- No ragged rows anywhere.

## 5. Spec agreement (a468240)

- **Agrees with the plan:**
  - raw reads as the primary record, shipped with the derived preimage (spec L444-450,
    R18-M6 folded);
  - the CHIPID-only triggers (spec L379-386: fixed-bit condemnation, an unreadable
    revision row at either check, a boot-read uncorrectable walked row);
  - condemnation winning over the refusals (L503-507, L594-597, L658-661);
  - permanence of the item-5 refusals (L495-500, L670-673);
  - "walked row" defined (L474-476);
  - the 24-raw-bit hash beside the ECC decode (L500-502).
- **Diverges:**
  - the spec says "only rows the boot ROM actually reads can condemn" (L502-503), but
    the plan counts rows the boot ROM does not read (R19-M1);
  - the spec's image check (L516-537) does not place the no-id case against its CHIPID
    row either (R19-M4, spec mirror);
  - spec-side text defects (R19-N4).

## Findings

### R19-M1. The boot-ROM-read string set includes rows the boot ROM never reads: rows past the consumer's buffer, and every row of a Unicode definition at indices 8 to 15

**Location:**
- plan §3b item 5 L333-338 ("the string rows of each such definition other than 0x0000
  and 0xffff (L1144-1153), all its rows counted although the boot ROM may read fewer
  into a shorter buffer");
- the script `revid()` (`if ubf & (1 << i) and d not in (0x0000, 0xffff): boot |= rows_i`);
- §10 R18-M5 row L2548.

Against:
- the R18-M5 ruling (04:55Z: "only rows the boot ROM actually reads can condemn");
- §3b item 3 L267-269 (a Unicode definition is ignored by the boot ROM);
- spec L502-503.

**Evidence:** see §3 above.
- `usb_device.c` L1146 skips a Unicode definition into an ASCII buffer, and indices 8 to
  15 are read only into ASCII buffers.
- L1149-1152 cap the read at the consumer's buffer.
- Both examples run against the current script and return 'unreadable' (condemned, no
  id), although the boot ROM reads none of the row in question:
  - V4 with 0x113 raw 0x000003;
  - V3 with definition 11 = 0x1309 and 0x116 raw 0x000003.

**Fix (narrow; not RULE; keeping the wider set instead is RULE).** Replace L336-338's
string clause with this exact rule:

> For each string definition i (4 to 6, 8 to 15) whose majority valid bit is set and
> whose ECC-read value d is neither 0x0000 nor 0xffff, let n = d & 0x7f and U = d & 0x80.
> - If U is set and i ≥ 8, no string row of i is read by the boot ROM (`usb_device.c`
>   L1146; every consumer of indices 8 to 15 passes an ASCII buffer).
> - Otherwise let L = 2n bytes if U is set, else n, and let B be the consumer's buffer
>   in bytes: 30 for i = 4 to 6 with U clear and 60 with U set (`nsboot_usb_client.c`
>   L275; `usb_device.c` L1147-1148); 11 for i = 8; 8 for 9; 16 for 10; 4 for 11
>   (`usb_msc.c` L242-244, `scsi_ir.h` L21-23); 127 for 12 to 15
>   (`MAIL_MERGE_MAX_ITEM_LENGTH`, `index_html.h` L14). The boot ROM reads rows
>   address + (d >> 8) + k for k < ceil(min(B, L) / 2) (`usb_device.c` L1149-1157).
>
> Only these rows, the address row and the valid structure rows can condemn. Every other
> walked row the ECC read cannot correct is "Refused: revision unknown", permanent, with
> the id noted. The table is the A4 boot ROM's, pending H0 with the rest of item 5
> (R19-M5).

Also:
- Make the same change in the script (a `CAP` table). Under it V13, V14 and V15 keep
  their statuses; I checked this.
- Add two vectors:
  - V16, V4 with 0x113 raw 0x000003: refused, with an id;
  - V17, V3 with definition 11 = 0x1309 (rows 0x113 to 0x117 ASCII-clean) and 0x116 raw
    0x000003: refused, with an id. Optionally add its control, the same with 0x114
    uncorrectable: no id.
- Add an A7 test, an S4 Done-when row and a §10 row. The spec needs no change.

### R19-M2. H0's bench "ECC-reads each with the pinned picotool", but picotool 2.3.1's `otp get` does no hardware ECC read; §3b's L9247 citation is the same display path

**Location:**
- H0 L647-651 ("ECC-reads each with the pinned picotool and records what comes back");
- H0 Done-when L692-693;
- §3b L331-333 ("picotool 2.3.1 inverts only when both are set, main.cpp L9247");
- §10 R18-N1 row L2550.

**Evidence:** picotool 2.3.1 main.cpp, from the local copy of the pinned 2.3.1 source:
- **`otp get`** reads every row with `bEcc = 0` (L9187, L9194), which is raw. With `-e`
  it prints `VALUE` as `otp_calculate_ecc(raw & 0xffff) & 0xffff`, which is raw bits
  15:0, and warns when the ECC bits do not match (L9253-9259). It never corrects a bit.
  - Its BRP flip (L9247) sits inside `for (int i=1; i < max(redundancy, 1); i++)`
    (L9244), so it never applies to copy 0, or to an ECC row with no redundancy.
  - So H0's bench, run through `otp get`, would record picotool's software display, not
    the hardware ECC alias that R18-M4 asked to measure.
- **`otp dump --ecc`** sets `bEcc = do_ecc` (L9333, L9378) and reads through PICOBOOT
  (L9384, L9399). That is the boot ROM's `otp_access` with ECC, the same
  `inline_s_otp_read_ecc` path as the white-label read. It records per-page and per-row
  errors (L9387, L9402).
- L9247 is therefore a display heuristic. It is weak support for the "both bits" rule,
  which rests on `varm_otp.c` L394-397 and, finally, on H0.

**Fix:**
- H0 L649-651: "reads each back by hardware ECC read (`picotool otp dump --ecc`, which
  issues the boot ROM's ECC access, main.cpp L9331-9399; not `otp get`, which reads raw
  and only displays bits 15:0, L9187-9259), recording the value or the error returned,
  and raw (`otp get -r`) for the written pattern".
- §3b L331-333: "(the boot ROM's own BRP comment, `varm_otp.c` L394-397, names both bits;
  picotool 2.3.1's `otp get` display flips a redundant copy only when both are set,
  main.cpp L9247)".

### R19-M3. V14's rows fail the precheck's fixed bits before the walk, so V14 at the precheck is (i), not (iii); the precedence case exists only with `KEY_VALID` 0x3 over the pinned slot-1 hash

**Location:**
- V14 L562-565 ("so no id (condemned (iii), which wins over the fixed-row refusal)");
- §3b L340-342;
- S4 Done-when L1580-1581 ("that condemnation winning over the fixed-row refusal (V14's
  case)");
- A7 Done-when L1147.

**Evidence:**
- **V14 fails the fixed bits.** Its slot rows (0x080 to 0x0bf) and `CRIT1` are all 0,
  with `BOOT_FLAGS1` 0x000003 in all three copies. At the precheck the fixed bits come
  first (S4 L1395-1397). A slot-1 valid bit without the pinned hash is a key fault, (i)
  (S4 L1419-1421; 04:40Z part D). `CRIT1` bit 0, set at retail per §3b's table L415, is
  also clear. So these rows give (i) with the CHIPID-only form, and the walk is never
  reached.
- **The retail state gives a refusal.** With retail `KEY_VALID` 0x000001 (slot 0 only,
  §3b L421), `ecc_read` returns (0, 'repaired'), so the same structure is refused, not
  condemned.
- **Only one accepted state reaches the precedence.** The resumed prefix holds slot 1's
  pinned hash and `KEY_VALID` 0x000003 in all three copies. That state passes the fixed
  bits and decodes uncorrectable at 0x04b and 0x04c, giving (iii) over the fixed-row
  refusal.
- **The other vectors share the label.** V13 likewise says "condemned (iii) at the
  precheck" though its fixed rows are not retail. The disclaimer "None is a retail
  read" (L443) half covers this.

**Fix:**
- In the vector preamble (L437-443): "the statuses are the id function's; at the
  precheck the fixed bits are evaluated first".
- S4 Done-when L1580-1581: "... winning over the fixed-row refusal (V14's white-label
  rows injected over an accepted prefix state: retail `CRIT1` and slot 0, slot 1 holding
  the pinned hash, `KEY_VALID` 0x3 in all three copies), and the same white-label rows
  over the retail `KEY_VALID` 0x1 refused".

### R19-M4. The image check's no-id condemnation is placed ahead of the CHIPID comparison, so a board with a different CHIPID can be condemned instead of going to the CHIPID row with no verdict

**Location:**
- S4 image check L1483-1490 ("a revision row it cannot read, or an uncorrectable walked
  row the boot ROM reads, leaves no id, so the board is condemned, sub-id (iii), with
  A7's CHIPID-only form, before (b) (R18-M2); otherwise it computes the revision id ...
  A different CHIPID follows the image check's existing CHIPID row ... with no
  verdict");
- §3b L364-366;
- spec L516-537 (same order question).

**Evidence:**
- **The ordering.** The condemnation is stated first and unconditionally. The CHIPID
  comparison is stated only in the "otherwise" branch.
- **The case.** A different board (unprovisioned, or another engraver) whose white label
  has an uncorrectable boot row would be condemned (iii) at the image check, and A9
  would record a condemned outcome for that CHIPID.
- **The existing rule.** The image check's CHIPID row and the R28-M2 split (04:55Z: a
  different CHIPID gets no verdict) say it should get "connect the provisioned one, or
  provision this one", with no verdict. The board should be judged by its own precheck.

**Fix:**
- S4 L1483: "**Image check** of a provisioned board: it reads the CHIPID first, and a
  CHIPID that is not the check sheet's follows the CHIPID row with no verdict. For the
  same CHIPID, a revision row it cannot read, or an uncorrectable walked row the boot ROM
  reads, leaves no id: (iii), condemned, with A7's CHIPID-only form, before (b);
  otherwise ...".
- Make the same order in §3b L364-366, and add an S4 Done-when row: a different CHIPID
  with an uncorrectable boot row gives no verdict.
- Spec mirror at L516-520.

### R19-M5. §3b pends "that retail units run that ROM" on H0, and the R18-M5 row set rests on the same A4 source, but H0 never schedules that check

**Location:**
- §3b L349-355 ("the source is the A4 boot ROM, as `PLAN-R18.md` reads its tag ...;
  only the datasheet's confirmation, and that retail units run that ROM, are pending
  H0");
- §3b item 5 L333-338 (the boot-ROM row set from `usb_device.c`);
- L319-320 (address 0);
- H0 settle list L643-651;
- H0 Done-when L690-694.

**Evidence:**
- **What rests on A4 source alone.** The majority rule, the address-0 rule, the R18-M5
  boot-row set, and R19-M1's caps if adopted are all read from pico-bootrom-rp2350,
  whose only published commit is c6cdb17 (tag `A4`).
- **Other revisions are possible.** picotool 2.3.1 supports A2 parts, and the board
  table (L1860-1861) has the silicon revision "A4 expected, *inferred* until H0 reads
  it". A retail A2 or A3 unit would have no published source behind these rules.
- **H0 does not schedule it.** H0's settle list names the version byte, the
  board-version field, the string rows' ECC form and the hardware ECC semantics. It does
  not name the ROM-applicability check §3b pends on it. R18-M4 was the same class.

**Fix:**
- Add to H0's settle list and Done-when: "every retail unit read reports silicon
  revision A4 (§3b's token), so the A4 boot ROM source (pico-bootrom-rp2350 c6cdb17)
  governs §3b's majority rule, address-0 rule and boot-read rows; a retail unit of
  another revision is filed as a spec change before S4 ships".
- In §3b L351-352, cite the commit and tag ("c6cdb17, tag `A4`") instead of "as
  `PLAN-R18.md` reads its tag".

### R19-N1. H0 now burns OTP on a Pico 2, but its Depends and §6 row do not name §9 item 5

**Location:** H0 Depends L676-678; §6 L1774. Against: E3a (§6 L1785, "§9 item 5 (board
work only ...)"); §9 item 5 L1968-1969.

**Fix:** H0 Depends: "..., §9 item 5 (the bench rows' Pico 2 burn), Brian". Make the
same change in §6. This adds no cycle (§9 items are not phases).

### R19-N2. "No id after a fixed-bit fault" is attributed to the R30-M2 ruling's option 1, which left it open

**Location:** §3b L366-367 ("R30-M2 ruling, option 1; R18-M2"); §10 R18 preamble
L2538-2539 ("the R30-M2 ruling's option 1 (no id after a fixed-bit fault)"); R18-M2 row
L2545.

**Evidence:** The R30-M2 ruling says only that a condemned outcome never waits on an id,
and gives the CHIPID-only form when none exists. R31-M3 noted "the ruling allows
either". Not computing the id is the worker's choice, following the spec's step 1 order
("Only then the revision id", R29-M2).

**Fix:** "a fixed-bit fault condemns before the id is computed (the fixed-bits-first
order, spec step 1 [R29-M2]; within the R30-M2 ruling, which allows either)".

### R19-N3. The §3a row lacks the R18-M1 precedence and the image check's no-id case

**Location:** §3a row L236.
- It lists the boot-row condemnation, then "and a white-label structure or string
  landing on a row with a fixed bit ... is Refused", with no "condemnation wins".
- Its image-check clause has no unreadable or uncorrectable no-id case.

**Fix:** After "(A7's CHIPID-only form; R18-M1, R18-M2)", add "which wins over every
§3b item 5 refusal". In the image-check clause, add "a revision row it cannot read or an
uncorrectable walked row the boot ROM reads leaves no id: (iii), CHIPID-only form".

### R19-N4. Spec-side text defects (for the UI fold check)

**Location:**
- spec L563-564: "and so is an unreadable revision row a walked row the boot ROM reads"
  is missing "or";
- spec L380 is 104 characters and unwrapped;
- the spec's §15 R31 preamble (L2392, 121 characters) is unwrapped.

**Fix:** "an unreadable revision row, or a walked row ...". Wrap both lines.

## Checks with no finding

- **R18-M3 permanence** is in erratum 7, the §3a row, §3b, S4 and risk 9, with "only an
  id with no record" throughout.
- **R18-M4's settle-list and Done-when wording** is folded. Only the tool path is wrong
  (R19-M2).
- **R18-N2's preimage wording** is in both §3b and S3.
- **R18-N4.** S4 Done-when has no unqualified state change left.
- **The script.** `boot` follows `usb_device.c` for the address row (L1758-1761) and
  the structure rows (L1118). It tests condemnation before `refused`, and the id still
  hashes all 24 raw bits of every walked row.
- **V1 to V13** are unchanged.
- **Depends** clauses are unchanged, and §6 has no cycle.
- **Tables** are intact.

Tally: 0C/0I/5M/4N
