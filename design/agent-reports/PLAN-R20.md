# Plan review R20 (final check of draft 8, 45c3fe4)

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 45c3fe4 (branch
claude/project-thread-rcj081), diffed against a468240. Checked against:
- `PLAN-R19.md` and the plan-side items of `UI-R32-fold-check.md` (R32-N4, R32-M4, R32-M5);
- the UI brainstorm ruling 2026-10-05 04:40Z with its refinement, and the UI brainstorm
  ruling 2026-10-05 04:55Z with all its addenda and rulings through the R32 rulings
  (R32-M4, R32-M5) and the R32-M5 follow-up (the CHIPID-only form also records the
  precheck's permanent refusal for an unreadable walked row the boot ROM never reads, as
  unprovisioned; the walked-row carve-out is the precheck's only);
- `design/SPEC_ui_refugium_wallet.md` at 45c3fe4;
- `design/agent-reports/PLAN-R15-revid-vectors.py` at 45c3fe4.

The working tree matches 45c3fe4 for the plan, the spec and the script. Line numbers are
the files at 45c3fe4. Python was run with `-B`; no `__pycache__` was left.

## Summary

The fold is clean:
- every R19 finding, the three plan-side R32 items, both R32 rulings and the R32-M5
  follow-up have a row in the new §10 R19 table (L2653-2673, rows L2663-2673), and the live text matches
  each row;
- all vectors V1 to V19 and V17c reproduce byte for byte and behave as stated; V1 to V15
  are unchanged from a468240;
- every cited boot ROM line for the new buffer-cap table says what the plan says;
- §6 has no cycle; the only Depends change is H0's added §9 item 5, which is not a phase;
- the tables are intact.

There is no Critical and no Important finding. Four Minors:
- **R20-M1.** The script refuses (no id) a board whose `USB_WHITE_LABEL_ADDR` row the
  host cannot read when the majority address-valid bit is clear. By the plan, the ruling
  and the spec, that row is then a §3b table row and not a walked row, so it condemns
  (iii).
- **R20-M2.** "A revision row the precheck cannot read condemns" is still unscoped in
  §3b L385-387, the §3a row and S4 L1521-1523. It contradicts item 5's V18 carve-out, and
  the spec scopes it.
- **R20-M3.** Erratum 7 and risk 9 list the permanent item-5 refusals without the
  unreadable walked row (R32-M5).
- **R20-M4.** H0's bench reads the two-bit-error row in the same `otp dump --ecc` run as
  the other patterns. An error on that row aborts the whole dump.

Two Nits follow.

## 1. Fold check

| Input | Plan text at 45c3fe4 | §10 R19 row | Verdict |
|---|---|---|---|
| R19-M1 (boot-read string set) | §3b item 5 L336-351 (the exact rule, caps, Unicode skip, c6cdb17); V16, V17, V17c L610-636; preamble L467-469; script `CAP`; A7 L1225-1226; S4 L1527, Done-when L1671-1673 | L2663 | OK. Matches PLAN-R19's proposed text in substance |
| R19-M2 (picotool path) | H0 L711-715 (`otp dump --ecc`, L9331-9399, `bEcc` L9333/L9378; not `otp get`); §3b L332-336 | L2664 | OK (citations verified). Bench order: R20-M4 |
| R19-M3 (V14 at the precheck) | V14 L592-597 (accepted prefix state); preamble L471-473; S4 Done-when L1668-1671 (retail `KEY_VALID` 0x1 refused) | L2665 | OK. The script's V14 matches; status unchanged |
| R19-M4 (image-check order) | S4 L1567-1576; §3b L389-391; §3a row; S4 Done-when L1681-1682 | L2666 | OK |
| R19-M5 (A4 ROM) | H0 L715-719 and Done-when L763-764; §3b L338, L375 | L2667 | OK |
| R19-N1 | H0 Depends L746-747; §6 L1871 | L2668 | OK. No cycle |
| R19-N2 | §3b L387-389; R19 preamble marks the R18 attribution as history | L2669 | OK |
| R19-N3 / R32-N4 | §3a row L237 (refusals once; "wins over every §3b item 5 refusal"; image-check CHIPID-first and no-id) | L2670 | OK. The precheck clause is unscoped (R20-M2) |
| R32-M5 ruling | §3b L336-367; §3a row; S4 L1525-1530, Done-when L1673-1676; V18, V19; script `None` rows; A7 L1226-1227 | L2671 | Folded. Unscoped sentences remain (R20-M2), erratum 7 and risk 9 not updated (R20-M3), and the script mis-classes the address row (R20-M1) |
| R32-M5 follow-up (CHIPID-only form for V18; carve-out precheck only) | §3b L362-366; A7 L1210-1213; A9 L1266-1269, Done-when L1326-1328; S4 L1567-1569, Done-when L1674-1675 | L2671 | OK |
| R32-M4 ruling (two *default* texts) | A7 L1195-1200 and test L1235-1236; S4 L1534-1536 and Done-when L1676-1677 | L2672 | OK. Matches spec L496-499 |
| R19-N4; other R32 items | Spec only | L2673 | OK |

## 2. §3b and the vectors

### 2.1 Reproduction

I ran `python3 -B design/agent-reports/PLAN-R15-revid-vectors.py` (exit 0). A script
parsed the plan's vector block (L475-640) and the output and compared them. For each
vector it also hashed the plan's own hex.

| Vector | Script | Plan | Hex equal | sha256(plan hex)[:8] |
|---|---|---|---|---|
| V1 to V12, V15 | as at a468240 | as at a468240 | yes | each equals its stated id |
| V13, V14 | UNREADABLE (no id) | no id, condemned (iii) | n/a | — |
| V16 | 266 / 8e030fb12434aec2 / REFUSED | 266 / 8e030fb12434aec2 / refused | yes | 8e030fb12434aec2 |
| V17 | 295 / 788645c3a5537c8f / REFUSED | 295 / 788645c3a5537c8f / refused | yes | 788645c3a5537c8f |
| V17c | UNREADABLE (no id) | no id (condemned (iii)) | n/a | — |
| V18 | REFUSED (no id) | refused, permanently, no id | n/a | — |
| V19 | UNREADABLE (no id) | no id (condemned (iii)) | n/a | — |

The a468240 script's output equals the new script's output for V1 to V15, line for line.
The new script only appends V16 to V19 and V17c. All plan hex lines and ids for V1 to
V15 are byte-identical to a468240.

### 2.2 Behaviour as stated

- **V16.** Definition 11 is 0x1381 (Unicode). Index 11's consumer passes an ASCII
  buffer, so `CAP[11]` has no Unicode cap and no string row is boot-read. 0x113 (raw
  0x000003) is walked, uncorrectable and never read, so the board is refused with the id.
  The preimage carries `0113000003`.
- **V17.** Definition 11 is 0x1309: ASCII, n = 9, offset 0x13, rows 0x113 to 0x117.
  - B = 4, so the boot ROM reads ceil(4/2) = 2 rows (0x113, 0x114). 0x116 is never read,
    so the board is refused with the id.
  - The board version is the 9 decoded bytes `35 00 41 41 41 41 00 00 41`, 0x116 counting
    as 0. That is the `0009…` field of the preimage. It is §3b item 3's definition, which
    does not use the boot ROM's cap. That is by design, and it is consistent.
- **V17c.** 0x114 is within the cap, so the board is condemned with no id.
- **V18.** Definition 14's valid bit is clear in 0x400e00, and the host cannot read
  0x10e. It is not boot-read, so the board is refused. The row is in the id's row set
  with no raw value, so there is no id.
- **V19.** 0x03a is a `CRIT0` copy, not walked, and the host cannot read it. That
  condemns, with no id.
- **V14.** It is unchanged in status. Its rows now carry `CRIT1` 0x000001 (x8), as the
  R19-M3 fold says.

### 2.3 Boot-read caps against pico-bootrom-rp2350 c6cdb17

Upstream HEAD is still c6cdb17 (`git ls-remote`), and the local copy is that commit.

| Plan citation | Source | Verdict |
|---|---|---|
| `usb_device.c` L1144 (reject 0x0000 and 0xffff) | `(uint)(str_def.shword + 1) >= 2` | Verified |
| L1146 (Unicode into an ASCII buffer skipped) | `if (wl_is_unicode(buf) \|\| !wl_is_unicode(str_def))` | Verified |
| L1147-1148 (ASCII into the Unicode buffer: 30 characters) | `buf &= 0x7f` | Verified |
| 60 bytes for Unicode at 4 to 6 | `wl_byte_len(0x80\|30)` = (uint8_t)(0x9e << 1) = 60 (L1135, L1150) | Verified |
| L1149-1157 (min of buffer and source; `(src_bytes+1)&~1` bytes from row + offset) | L1150-1157 | Verified |
| `nsboot_usb_client.c` L275 (`0x80 \| 30`, indices 4 to 6) | L275 | Verified |
| `usb_virtual_disk.c` L487, L526 (index 8, 11 bytes) | both `white_label_copy_ascii(..., 11, ...VOLUME_LABEL...)` | Verified |
| `usb_msc.c` L242-244, `scsi_ir.h` L21-23 (8, 16, 4) | `vendor[8]`, `product[16]`, `version[4]` | Verified |
| `usb_virtual_disk.c` L385, L396, `index_html.h` L14 (12 to 15, 127) | `MAIL_MERGE_MAX_ITEM_LENGTH 127`; the str_defs are 12, 13 (L96-98) and 14, 15 (L120-121) | Verified |
| L1118-1124 (valid structure rows), L1758-1761 (majority, address read) | as cited; indices 0 to 3 and 7 are read at L1223, L1235, L1252 | Verified |

**Stays pending H0:**
- the version byte as the silicon revision;
- the board-version field;
- the string rows' ECC form;
- the hardware ECC read: BRP with both bits, the one-bit case, single-bit correction, and
  what an uncorrectable read returns (an error, a fault or a value; see R20-M4);
- the §3b bit table against the datasheet;
- that every retail unit is A4, so that the majority rule, the address-0 rule and this
  buffer-cap table (A4 source only) apply;
- that retail walked rows are clean and no retail structure lands on a fixed-bit row;
- that a retail unit reads every compared row.

The datasheet stays unreachable from here.

## 3. Consistency

These places agree on precedence, permanence, the image-check order, the CHIPID-only
form (including V18's refusal form) and the two precheck texts:
- §3a row; §3b; H0 (L692-694, L702-705, L716-719, Done-when L751-766);
- S3 (unchanged, preimage re-derivation; agrees);
- S4 (L1519-1590, Done-when);
- S7 (unchanged; #4's exact id); A7; A9;
- §7 (board table unchanged; no white-label rule); §9 (item 5 now cited by H0; item 10
  unchanged).

The exceptions:
- three unscoped "revision row it cannot read" sentences (R20-M2);
- erratum 7 and risk 9 (R20-M3).

**§6.** The only change is H0's row (adds "§9 item 5 (bench Pico 2 burn)"). Every other
Depends clause is byte-identical to a468240 after unwrapping; A7's differs only by
reflow. §9 items are not phases, so there is no new edge and no cycle.

**Tables.** There were 25 tables at a468240 and there are 26 at 45c3fe4.
- Only two changed: table 1's §3a white-label row (the intended R19-N3/R32-N4/R32-M5
  edit) and §6's H0 row (R19-N1).
- The new R19 table has a header, a separator and 11 rows, all with 2 columns.
- No ragged row anywhere.

## 4. Spec agreement (45c3fe4)

- **Agrees:**
  - the walked-row definition (spec L482-485: address row, 16 structure rows and all
    strings, when the majority valid bit is set and the address is not 0);
  - the boot-read subset (L486-489);
  - the R32-M5 scope (L518-521);
  - the precheck carve-out and the image check's "any OTP row it cannot read condemns"
    (L557-560);
  - the image-check order (L534-551);
  - the CHIPID-only form for V18 (L387-393);
  - the two *default* texts (L496-499);
  - permanence (L508-514, L697-699).
- **Diverges:**
  - the spec scopes "a revision row the precheck cannot read" with "(other than a walked
    row the boot ROM never reads)" (L384-385, L614, L683-684), but plan §3b L385, the
    §3a row and S4 L1521 do not (R20-M2);
  - the script's handling of the address row when the valid bit is clear disagrees with
    the spec's walked-row definition (R20-M1).

## 5. Rule meaning

Nothing in the diff changes a rule beyond the rulings. Three readings were checked:
- **"The walked rows apart"** (§3b L366-367). A host-unreadable row that is both walked
  and a §3b table row (a structure over `CRIT0`) is refused, not condemned. This is a
  reading of R32-M5, whose two sentences overlap on such a row. Every such board is
  refused for good and engraves nothing, so no seed is at stake. Not RULE.
- **A7's "with no sub-id" for V18's CHIPID-only form.** This is implied by the follow-up
  (a refusal has no sub-id). Not RULE.
- **R20-M1.** This is a script defect against the ruling, not a new rule. The plan text
  is right.

## Findings

### R20-M1. The script refuses a board whose `USB_WHITE_LABEL_ADDR` row the host cannot read while the address-valid majority is clear; it should condemn (iii)

**Location:**
- `design/agent-reports/PLAN-R15-revid-vectors.py` L106: `table = (set(MASK) | RAW) - ext
  - {0x05c}`;
- plan §3b L326-327 ("Every white-label row (the address row, ...) is a walked row").

**Against:**
- plan §3b L366-367 ("Rows of the table below that the host cannot read (fixed-bit rows
  and §3b revision rows, the walked rows apart) still condemn, sub-id (iii)");
- §3b table L452 (`USB_WHITE_LABEL_ADDR` is a revision row);
- §3b L295-298 and L318-319 (no white label when the bit is clear);
- UI brainstorm ruling 2026-10-05 04:55Z (R32-M5: "Unreadable fixed-bit rows and §3b
  revision rows still condemn (iii)");
- spec L482-485 (a walked row exists only when the majority address-valid bit is set and
  the address is not 0).

**Evidence:**
- With the valid bit clear, the boot ROM never reads 0x05c (`usb_device.c` L1759), and
  the row is not a walked row (spec definition). So it is a plain §3b table revision row,
  and unreadable it condemns.
- The script always removes 0x05c from `table`, so it never reaches `'unreadable'`. Since
  0x05c is in `addrs` and unread, the script returns `(None, None, 'refused')`:
  `revid(4, {0x05c: None})` and V10 with 0x05c `None` both give `'refused'`, no id.
- With the valid bit set, 0x05c is in `boot`, so it condemns either way. The subtraction
  therefore matters only in the wrong case.
- The plan's L326 sentence ("the address row ... is a walked row") does not repeat the
  condition, which invites the script's reading.
- The script is the reference implementation H0 uses until A7 lands (§3b L393-396).

**Fix:**
- Script L106: `table = (set(MASK) | RAW) - ext`. 0x05c is never in `ext`, and when the
  bit is set it is in `boot`, so no current vector changes.
- §3b L326-327: "Every white-label row (the address row, when the majority
  address-valid bit is set and the address is not 0, the 16 structure rows and every
  string row) is a walked row".
- Optionally add V20 (V1 with 0x05c unreadable by the host: no id, condemned (iii)) to
  the vector block, A7's Done-when and the script. Add a §10 row.

### R20-M2. "A revision row the precheck cannot read condemns" is unscoped in three places, contradicting item 5's V18 carve-out

**Location:**
- §3b L385-387 ("A revision row the precheck cannot read, or an uncorrectable walked row
  the boot ROM reads (item 5), leaves no id: the engraver is condemned, sub-id (iii)");
- §3a row L237 ("a revision row the precheck cannot read or an uncorrectable or
  unreadable walked row the boot ROM reads condemns as sub-id (iii)");
- S4 L1521-1523 ("a revision row it cannot read leaves no id and condemns the engraver,
  sub-id (iii)").

**Against:**
- §3b item 5 L360-364 (an unreadable walked row the boot ROM never reads is refused,
  V18);
- §3b item 5 L293-295 (white-label rows "are revision rows");
- UI brainstorm ruling 2026-10-05 04:55Z (R32-M5, scoped to walked rows);
- spec L384-385, L614, L683-684 ("other than a walked row the boot ROM never reads").

**Evidence:**
- Walked rows are revision rows (L293-295). Read as written, each of the three sentences
  condemns V18, while item 5, S4 L1526-1527 and the S4 Done-when refuse it. This is the
  collision UI-R32-M5 raised for the spec, and the spec now scopes it. The plan's general
  sentences were not.
- In S4 the general sentence precedes the exception (L1526), so an implementer reading
  S4 alone meets both.

**Fix:** in all three places, write "a revision row the precheck cannot read (other than
a walked row the boot ROM never reads, which item 5 refuses)". In the §3a row, use the
same qualifier. Add a §10 row.

### R20-M3. Erratum 7 and risk 9 list the permanent item-5 refusals without the unreadable walked row

**Location:**
- erratum 7 L190-193 ("a board refused under §3b item 5 (a white-label structure or string
  on a row with a fixed bit, a walked row that is not a clean ECC encoding, or an
  uncorrectable walked row the boot ROM never reads)");
- risk 9 L2022-2025 (same list).

**Against:**
- UI brainstorm ruling 2026-10-05 04:55Z (R32-M5: "an unreadable or uncorrectable walked
  row the boot ROM never reads is 'Refused: revision unknown', permanently");
- §3a row L237;
- §3b L360-369;
- S4 L1526-1530;
- the §10 R32-M5 row L2671, which lists §3b, §3a, S4, A7 and A9 but not these two.

**Evidence:** both lists predate R32-M5 and were not touched by the diff. They are the
places that state which boards "stay unprovisioned under every release".

**Fix:** in both, write "or an uncorrectable or unreadable walked row the boot ROM never
reads". Add both to the §10 R32-M5 row.

### R20-M4. H0's bench dumps the two-bit-error row together with the other patterns, and any error on it aborts the whole `otp dump`

**Location:** H0 L709-715 ("it raw-writes a BRP row, a one-bit-BRP row, a single-bit-error
row and a two-bit-error row in spare user rows, reads each back by hardware ECC read with
the pinned picotool (`picotool otp dump --ecc` ...), recording the value or the error
returned"); H0 Done-when L762-763.

**Evidence:** picotool 2.3.1 main.cpp L9378-9405.
- `otp dump` reads every page in one run, a page at a time (`wRowCount = OTP_PAGE_ROWS`).
- It catches only `PICOBOOT_NOT_PERMITTED`, recording that per page. Any other error is
  rethrown, and the command fails with no output.
- The boot ROM's ECC read has no error path (`varm_otp.c` L410-411). So an uncorrectable
  row either returns a value, or fails the PICOBOOT command, or faults the boot ROM. What
  happens is exactly what H0 is measuring.
- In the last two cases, every row of that run is lost, the BRP and single-bit patterns
  included. A per-page error would also not say which row of the page caused it.

**Fix:** H0: "writes the BRP, one-bit-BRP and single-bit-error rows, each in its own
spare page, and dumps with `otp dump --ecc`; then writes the two-bit-error row in a
further page and dumps again, recording the value, the per-page error, or a failed or
faulted command (reconnecting in BOOTSEL)".

### R20-N1. A7's Done-when still says "V1 to V15 reproduced" while listing V16 to V19

**Location:** A7 L1219-1227 ("§3b's revision-id vectors V1 to V15 reproduced (...; V16,
V17 and V17's control ...; V18 ...; V19 ...)").

**Fix:** "§3b's revision-id vectors V1 to V19 and V17c reproduced".

### R20-N2. The script's `'unreadable'` docstring claims every §3b table row, but boot-key and page-lock rows are not checked

**Location:** script L59-60 ("'unreadable' - a §3b table row cannot be read").

**Evidence:** `revid(4, V3 + {0x080: None})` and `{0xf80: None}` both return `'ok'` with
V3's id. Those rows are fixed-bit rows, which the precheck evaluates first (preamble
L472-473), so the result is right for the id function. The docstring overstates it.

**Fix:** "'unreadable' - a row of the id's row set (§3b table rows other than the boot
keys and page locks, which the fixed-bit check evaluates first) cannot be read, or ...".

Tally: 0C/0I/4M/2N
