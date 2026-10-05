# Plan review R16 (re-check of draft 8, 3ccea43)

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 3ccea43 (diff from 1bb7207). Checked
against:
- `PLAN-R15.md`, and the plan parts of `UI-R28-fold-check.md`;
- the UI brainstorm ruling 2026-10-05 04:40Z, with its refinement;
- the UI brainstorm ruling 2026-10-05 04:55Z;
- `design/SPEC_ui_refugium_wallet.md` at 3ccea43;
- `design/agent-reports/PLAN-R15-revid-vectors.py`.

Line numbers are the files at 3ccea43. The working-tree plan is byte-identical to
3ccea43. The working-tree spec is not: it holds an uncommitted R29 fold, which this
review does not cover.

## Summary

The fold is complete and the bookkeeping is clean:
- Every R15 finding has a row in the new §10 R15 table (L2209-2231), and so does each
  plan-side R28 item (M1, M2, N1) and each 04:55Z item. The live text matches every row.
- The vectors reproduce byte for byte. All six ids and all five input hex dumps in §3b
  (L345-394) equal the script's output, and hashing the plan's own hex gives the plan's
  ids.
- The external facts that are cited and reachable check out against source (§3 below).

One Important finding remains, and it is inside the ruling's own text: the plan
worker's choice to hash ECC rows as raw bits 15:0, "not corrected" (R16-I1). The boot
ROM's ECC read inverts the row when bits 23:22 are set (bit-repair by polarity, BRP).
The boot ROM's own OTP write path uses that to rewrite an ECC row. So a BOOTSEL host can
change the value the boot ROM uses for `FLASH_DEVINFO` or a white-label row while raw
bits 15:0, and so the revision id, stay the same.

Four Minors and three Nits follow.

## 1. Fold check

| Input | Plan text at 3ccea43 | §10 R15 row | Verdict |
|---|---|---|---|
| R15-I1 | §3b L238-394: byte-level definition, five parts, vectors V1-V6 | L2219 | Folded; see R16-I1, R16-M2, R16-M3 |
| R15-M1 | S3 L1114-1118 and Done-when L1132-1134; S3 Depends L1121 and §6 gain A7; A9's recording test gone (A9 L1028-1029 keeps only the two outcome tests); H0 L457-458 "ids become final only when S3 builds them" | L2221 | OK; comparison form open (R16-M1) |
| R15-M2 | S3 load check (L1117-1118, L1134); S4 collision-guard sentence L1222-1226; Done-when L1332-1334; §3b L303 | L2222 | OK, but the "collision only" claim depends on R16-I1 and R16-M1 |
| R15-M3 | H0 L463-466, §7 L1625-1628, risk 9 L1676-1678 | L2223 | OK |
| R15-N1 | S7 L1379-1381, H0 L470-473, §7 L1628-1630, §9 item 10 L1719-1721, §3b L298-299, §3a row, risk 9 L1674-1675 | L2224 | OK (enforcement, R16-N2) |
| R15-N2 | Erratum 7 L180-181, §3a row, risk 9 L1667-1668 | L2225 | OK |
| R15-N3 | Row added to the R15 table, not the R14 table | L2226 | OK |
| R28-M1 | Erratum 7 L182-184, §3a row, S4 L1219-1222, risk 9 L1669-1672, §3b L301-303 | L2227 | OK |
| R28-M2 | S4 L1210-1215; Done-when L1335 | L2228 | OK |
| R28-N1 | "first 64 bits (so at least 64)" and "canonical revision-bit encoding" in erratum 7, the §3a row, §3b, H0, S4 | L2229 | OK |
| 04:55Z byte-exact definition and vectors | §3b L238-394; A7 Done-when L937-941 | L2219 | Folded (R16-I1 to M3) |
| 04:55Z raw inputs as the primary record | §3b L291-294; H0 L448-458, Delivers L483-486 | L2216 | OK |
| 04:55Z unreadable revision row condemns (iii) | §3b L288-289; §3a row; S4 L1204-1206, Done-when L1334-1335; A7 L940-941; H0 L446-448, Done-when L488-490 | L2217 | OK |
| 04:55Z R28-M2 revert confirmed | S4 L1210-1215 | L2228 | OK |

**Tables.** There were 21 tables at 1bb7207 and there are 22 at 3ccea43. All 21 old
tables are present, with the same row counts, the same column counts and the same first
cells. Only one cell's content changed: the R14 table's R27-M2 row, which now notes the
move to S3, and that change is intended. The new R15 table has a header, a separator
and 14 rows, all with 2 columns.

**§6.** The only changed row is S3 (`S1, F9, A7`), and it equals S3's Depends line
(L1121). A7's ancestors are A0 and M-1, so the new edge closes no cycle. A scripted DFS
over §6 finds only the known textual false positive: F9's row mentions S7 inside the
parenthetical "(the release S7 pins: E4b)". 59 phase rows.

## 2. Vectors

Running `python3 design/agent-reports/PLAN-R15-revid-vectors.py` and comparing its
output with §3b L345-394 by script:

| Vector | Script length / id | Plan length / id | Input hex equal | sha256(plan hex)[:8] |
|---|---|---|---|---|
| V1 | 164 / c015a408031db25f | 164 / c015a408031db25f | yes | c015a408031db25f |
| V2 | 164 / c015a408031db25f | (same as V1, stated) / c015a408031db25f | n/a (plan says "same input as V1"; the script's V2 hex equals V1's) | — |
| V3 | 245 / 575279a5e6dfb137 | 245 / 575279a5e6dfb137 | yes | 575279a5e6dfb137 |
| V4 | 244 / 77a8df1bd46b417d | 244 / 77a8df1bd46b417d | yes | 77a8df1bd46b417d |
| V5 | 164 / 7e26fc4ada715a26 | 164 / 7e26fc4ada715a26 | yes | 7e26fc4ada715a26 |
| V6 | 164 / c7ceaa8cafd191ff | 164 / c7ceaa8cafd191ff | yes | c7ceaa8cafd191ff |

I also decoded the hex by hand against the prose:
- the tag is `0017` followed by 23 bytes;
- the silicon revision is `0002 4134`;
- the board version is `0000`, or `0001 35` in V3;
- each non-ECC row is a 2-byte address and 3 bytes, and each ECC row (0x054, 0x05c and
  the white-label rows) a 2-byte address and 2 bytes;
- V3's white-label rows are 0x100 to 0x10f plus 0x110 to 0x113, ascending.

The prose, the script and the hex agree. The script differs from the prose in one place
only: V5 sets row 0x1003, which cannot exist. It reads as zero, the output is the same,
and the plan text does not list it.

## 3. External facts

Fetched from raw.githubusercontent.com:

- **picotool 2.3.1 `main.cpp`.** `determine_chip_revision` (L2344-2383) does
  `raw_access.read_raw(0x13, rom_version)`. For RP2350 it maps 2, 3 and 4 to
  `rp2350_a2`, `rp2350_a3` and `rp2350_a4`, and anything else to `unknown_revision`.
  **Verified.**
- **picotool 2.3.1 `model/model.h`.** `revision_name` (L329-338) returns "A2", "A3" and
  "A4", and otherwise the base class's "Unknown" (L112-114). **Verified.**
- **pico-sdk `otp_data.h` at 079c6f3.**
  - Rows: `CRIT0` 0x038-0x03f, `CRIT1` 0x040-0x047, `BOOT_FLAGS0` 0x048-0x04a,
    `BOOT_FLAGS1` 0x04b-0x04d, `FLASH_DEVINFO` 0x054, `USB_BOOT_FLAGS` 0x059-0x05b,
    `USB_WHITE_LABEL_ADDR` 0x05c (16 bits), `BOOTKEY0_0` 0x080 to `BOOTKEY3_15` 0x0bf,
    `PAGE0_LOCK0` 0xf80 to `PAGE63_LOCK1` 0xfff.
  - Masks: `KEY_VALID` 0xf, `KEY_INVALID` 0xf00, `DISABLE_OTP_BOOT` 0x2000,
    `ENABLE_OTP_BOOT` 0x4000, `SECURE_BOOT_ENABLE` 0x1. So the plan's masks 0xfffffe,
    0xff9fff and 0xfff0f0 are right.
  - `USB_BOOT_FLAGS`: bit 22 is `WHITE_LABEL_ADDR_VALID` and bit 11 is
    `WL_SCSI_INQUIRY_VERSION_STRDEF_VALID`.
  - White-label layout (L1306-1358): 16 ECC rows, index 11 =
    `INDEX_SCSI_INQUIRY_VERSION_STRDEF`, and the string definitions are at indices
    4-6 and 8-15, 11 in all. A definition's low byte is the count in bits 6:0 plus the
    Unicode flag in bit 7; its high byte is the row offset from the structure.
  - Note (L1329-1334): "Unicode _STRDEFs are only supported for" the three USB
    descriptor strings, "Unicode values will be ignored if specified for other fields,
    and non-unicode values for these three items will be converted to Unicode".

  **Verified.** For the wording nuance, see R16-N1.
- **ECC row form and BRP.** I could not reach the RP2350 datasheet: the proxy refused
  datasheets.raspberrypi.com (CONNECT 403). In its place:
  - pico-bootrom-rp2350 (master), `src/main/arm/varm_otp.c`: L287-293
    (`s_inline_otp_calculate_brp`: if the new value would clear a set bit, write
    `0xc00000 | (ecc ^ 0x3fffff)`), L394-397 ("BRP allows us to clear at least one set
    bit *for ECC reads only* by setting both bits 23:22 to flip the remainder of the
    row") and L410-411 (an ECC read returns the hardware-decoded 16 bits);
  - picotool 2.3.1 `main.cpp` L9246-9250 (a raw value with bits 23:22 = 3 is flipped
    before decoding) and L5474-5486 (the parity bits are placed at 21:16).

  So an ECC row is data 15:0, ECC 21:16 and BRP 23:22, and the decoded value is not
  raw 15:0 when BRP is set. **Verified from these two sources; the datasheet text stays
  pending H0** (as §3b already says for the table).
- **The white-label string rows are ECC rows.** picotool's own `otp white-label`
  writes the structure and its strings in one `bEcc = true` write (main.cpp
  L9958-9984, strings appended by `get_json_strdef`). Retail SeedHammers write it
  on-device (`writeOTPValues`), so this stays *inferred*, pending H0, as §3b says.
- **Stays pending H0, not checkable here:**
  - that the boot ROM byte at 0x13 equals the silicon revision on retail parts (picotool
    only assumes it);
  - that `SCSI_INQUIRY_VERSION` is the fork's board version: this rests on
    `PLAN-R2-A.md` L69's reading of `platform_sh2.go:755-766`, which is not in this
    repo;
  - the datasheet check of the bit table.

## 4. The plan worker's choices inside the 04:55Z ruling

| Choice | Verdict |
|---|---|
| Rows carry a 2-byte address | Sound. The OTP has 4096 rows (0x000-0xfff), so every address fits, and the address makes the stream self-delimiting where row sets differ. |
| A valid bit counts as set if any of the three `USB_BOOT_FLAGS` copies has it | Sound. It only decides which rows join the stream and whether the board version is decoded. All three copies are hashed raw anyway, so any copy difference already changes the id. OR-ing gives a superset of what a majority vote would include. It does not change a rule's meaning. |
| All 11 string definitions are followed, whatever their valid bits | Sound. It is a superset, so a host cannot hide bytes behind a clear valid bit, and the bound stays the fixed maximum. |
| A definition past 0xfff counts as zero | Sound and deterministic. The boot ROM cannot read such rows either. |
| A white-label row that is also a table row keeps that row's class and form | Sound for emission (each row once, one form). It leaves open how the walk *reads* a definition or a board-version character from such a row, raw or masked, and lets a fixed row written by provisioning steer the walk (R16-M2). |
| ECC rows use raw bits 15:0, not the corrected value | **Unsound; changes the meaning.** "16 data bits" (04:55Z) are what the boot ROM's ECC read returns. Raw 15:0 is not that value when BRP is set, and it leaves bits 23:16 outside both the id and, as written, the comparison. A BOOTSEL host can therefore change the boot ROM's view of a revision row without changing the id, which defeats 04:40Z's "moving a board between variants changes its id and is caught" (R16-I1). |
| Any boot ROM byte maps to `A<n>` | Sound. It is deterministic and needs no table. An unknown byte simply yields an unrecorded id, which is refused. picotool would print "Unknown", but the plan never uses picotool's text. |
| A non-Unicode board version is read as Latin-1, then UTF-8 | Sound and deterministic. The cited justification is slightly off (R16-N1). |
| Boot keys and page locks are excluded from the id | Consistent with 04:40Z's "the full revision-bit set": they are fixed rows, which have a retail and a provisioned value and are checked as fixed bits. Hashing them would change the id at provisioning. The exclusion that is *not* consistent with "full revision-bit set" is ECC bits 23:16 of revision rows (R16-I1). |

## Findings

### R16-I1. ECC revision rows are hashed as raw bits 15:0, which the boot ROM does not use when BRP is set; a BOOTSEL host can change `FLASH_DEVINFO` or the white label without changing the revision id

**Location:**
- the definition: §3b L268-271 ("An ECC row ... is its 16 data bits, bits 15:0 of the
  raw read (not corrected), two bytes");
- the board-version decode: §3b L255-258 (reads the same raw bits);
- the "full revision-bit set" claims: erratum 7 L179, §3a row L228, H0 L453, S4 L1156,
  risk 9 L1666;
- the comparisons: S4 (a) L1259-1263 and the precheck L1216.

**Evidence:**
- An RP2350 ECC row is data 15:0, ECC 21:16 and BRP 23:22. When bits 23:22 are both
  set, the ECC read inverts the row before decoding (pico-bootrom-rp2350 `varm_otp.c`
  L394-397; picotool 2.3.1 `main.cpp` L9246-9250).
- The boot ROM's own OTP write path, which PICOBOOT's `OTP_WRITE` with ECC uses (and so
  picotool's `otp set`), applies BRP automatically when the new value would clear a set
  bit (`varm_otp.c` L287-293, L397).
- Take a row holding data d. Writing ~d through that path produces raw
  `0xc00000 | ~ECC(~d)`, whose bits 15:0 equal d. Computed with picotool's parity
  function:
  - `FLASH_DEVINFO` 0x0c00 (V3's value): raw 0x1e0c00 becomes 0xff0c00, a legal
    0→1-only write, and decodes as 0xf3ff;
  - the version string definition 0x1301: raw 0x121301 becomes 0xf31301, legal;
  - an all-zero row: 0x000000 becomes 0xe10000, legal, and decodes as 0xffff.

  In each case raw bits 15:0 are unchanged, so §3b's id is unchanged. Yet the boot ROM
  now sees a different flash-device description, or a different (or invalid)
  white-label string. Erratum 7 calls such an override condemnable ("it can change the
  BOOTSEL USB id").
- The ECC bits 23:16 of revision rows are, by §3b L234-236 and the table ("whole value",
  "ECC rows by value"), revision bits. No sentence says the precheck or (a) compares
  them. If (a) compares in the id's form, which is the natural reading of "reference
  data holds the revision rows" and of R15-M2's "reached only by a collision", the
  change passes every check.
- "The full revision-bit set" in five places is therefore no longer what the id
  covers.

**Fix** (either fix keeps 04:55Z's "16 data bits"):
- **Preferred.** Define an ECC row's two bytes as the value the boot ROM's ECC read
  returns: BRP inversion when bits 23:22 are both set, then SECDED correction. A row
  the decoder reports uncorrectable counts as unreadable, so it is (iii) at the
  precheck (04:55Z) and a mismatch at the image check. Either name the decoder (A7
  implements it from the parity map in picotool `main.cpp` L5474-5486, with the
  correction table from the datasheet, pending H0), or read the row with picotool's
  ECC read beside the raw read. Use the same decoded value for the white-label walk and
  the board version.
- **Or** keep raw 15:0 in the id, but state that the precheck and (a) also compare
  bits 23:16 of every ECC revision row against the record's raw values. This makes the
  "known id, rows differ" branch reachable without a collision, and the R15-M2 wording
  then has to change.

In both cases:
- add a vector with a BRP-flipped row (for example `FLASH_DEVINFO` raw 0xff0c00 under
  V3), plus an A7 test that it gives a different id from V3 (preferred fix) or is caught
  by the comparison (alternative);
- reword "the full revision-bit set" to "the revision bits as §3b encodes them", or
  keep the phrase only if the preferred fix makes it true again.

If Brian's thread meant "16 data bits" as raw 15:0 on purpose, send it back to the UI
brainstorm thread with this counter-example.

### R16-M1. The comparison form for "different inputs" (recording) and "rows differ from its reference" (precheck, (a)) is not defined, and the raw reading breaks #1 to #3's recording

**Location:**
- §3b L294-298 ("each record carries its inputs ... refuses to record an id already
  present with different inputs");
- S3 L1114-1118 and Done-when L1132-1134 ("different inputs (silicon revision, board
  version or rows)");
- S4 L1216, L1259-1263;
- H0 L448-452 (raw 24-bit values of every row, every copy);
- spec (3ccea43) §4.4 L424 ("primary content is the raw inputs").

**Evidence:**
- The primary record is now raw: every row and every copy, as 24-bit values. That
  includes fixed rows and the fixed bits inside shared rows (`KEY_VALID` in
  `BOOT_FLAGS1`, `SECURE_BOOT_ENABLE` in `CRIT1`, the slot-1 key rows).
- #1 to #3 have slot-1 key rows and `KEY_VALID` written, while a sealed retail unit
  does not. Both give the same id (the fixed bits are masked or left out), but their raw
  inputs differ. Read literally, S3's builder refuses the second read, and H0 plans
  exactly those pairs (#1 to #3 qualify; S4's real-board run uses #2).
- The same open question decides whether (a) compares ECC bits 23:16 (R16-I1), and
  whether R15-M2's "reached only by a 64-bit collision" is true.

**Fix:**
- State once, in §3b, that every revision-row comparison is byte equality of §3b's
  encoded bytes (the id's preimage): recording's "different inputs", the load check,
  the precheck's "rows differ" and (a)'s "revision rows must equal the reference".
  Under R16-I1's alternative fix, add the ECC bits.
- Say that the record ships that preimage, with the raw reads carried as provenance.
- Point S3, S4 and H0 at that sentence.

### R16-M2. The white-label walk reads definitions and board-version characters from fixed rows, so an honest provisioning can change the id; the reading form of a table row in the walk is unstated

**Location:**
- §3b L252-258 (the board version's characters, from row address plus offset);
- L272-281 (follow each definition; "a white-label row that is also a row of the table
  below keeps that row's classes and form");
- the script `revid()`, which reads `r(addr+i)&0xffff`, raw and unmasked.

**Evidence:**
- The walk reads each definition and each version character as bits 15:0 of whatever
  row holds them. Some of those rows are fixed rows that provisioning writes: the
  slot-1 key rows 0x090-0x09f, `BOOT_FLAGS1` (`KEY_VALID`) and the page locks. If the
  structure or a string lies there, the set of rows walked, or the board version,
  differs between the precheck (retail) and the image check (provisioned). The id then
  changes, and (b) condemns an honestly provisioned board as (iii).
- §3b says such rows keep their class and form *for emission*, but not whether the walk
  reads them raw or masked, so two implementers can disagree. For a `CRIT1` row, for
  example, bit 0 is fixed.
- No vector covers an overlap. V5 has two definitions on page-lock rows, but they read
  zero there.
- For retail layouts this is unlikely, and H0 will see it. But the id is irreversible
  data, and this is the byte-level ambiguity R15-I1 asked to close.

**Fix:** "When the walk reads a definition or a board-version character from a row of
the table below, it uses that row's encoded value (masked for a non-ECC row; zero for a
row with no revision bit)." This keeps the id a function of revision bits alone. Add a
vector with the structure overlapping a table row (for example at 0x04f, so that index
5 lands on `FLASH_DEVINFO` 0x054) and one with a definition on a slot-1 key row. Add
both to A7's per-case tests.

### R16-M3. "These parts, in this order" lists the white-label rows as a fifth part, while part 4 sorts every revision row together

**Location:** §3b L239-241 ("these parts, in this order"), item 4 L263-264 ("Each
distinct OTP row that has a revision bit, once, in ascending address order"), item 5
L272-281.

**Evidence:**
- The script, and V3's hex, merge the white-label rows into part 4's single ascending
  stream.
- The lead-in, read with the numbered list, says part 5 follows part 4, so it can be
  read as "append the white-label rows after 0x05c".
- In V3 the two readings agree only because 0x100 > 0x05c. A structure below 0x038, or
  one interleaved with the table rows, gives different bytes under the two readings.

**Fix:** state in item 5 that it only defines which white-label rows are revision rows,
and that they are emitted inside part 4's single ascending stream. Make item 1 a rule
("Framing: ...; the stream starts with the domain tag"), not a part. Add a vector with
the structure below 0x038, or interleaved, and an A7 test.

### R16-M4. The spec at 3ccea43 still takes the silicon revision "as `picotool info -a` reports it"

**Location:** spec (3ccea43) §4.4 L416-417 ("its silicon revision, read from the chip
as `picotool info -a` reports it"). Against plan §3b L245-247 ("never picotool's
printed text") and S4 L1154-1155.

**Evidence:** the 04:55Z ruling asks for "silicon revision as a defined token (not
picotool text)". The R28 fold row in the spec (L2266) says the spec defers to §3b but
did not change this clause, so the committed spec contradicts the plan. The
uncommitted working-tree spec appears to fix it (its row cites R29-I1), but that is not
at 3ccea43.

**Fix (spec-side companion):** "its silicon revision, §3b's token (`A` and the boot
ROM's version byte at 0x13), never picotool's printed text and never the white-label
structure". Confirm that the R29 fold lands it.

### R16-N1. The board-version justification misquotes `otp_data.h`

**Location:** §3b L257-259 ("U+0000 to U+00FF (as the boot ROM widens it)"; "the boot
ROM ignores Unicode for this field").

**Evidence:**
- `otp_data.h` L1329-1334 widens non-Unicode values only for the three USB descriptor
  strings. For other fields it says "Unicode values will be ignored", which means the
  value is ignored (the boot ROM's default is used), not the flag.
- The fork's `boardVersion()` falls back to "4" or "5" by package when no version
  string is stored (`PLAN-R2-A.md` L69), while §3b gives the empty string.

None of this changes a byte; the encoding is still deterministic.

**Fix:** "each byte is one character, U+0000 to U+00FF (Latin-1)"; "a Unicode
definition is ignored by the boot ROM for this field (`otp_data.h`), so the board
version is then empty". Note that the fork's package fallback is not used.

### R16-N2. The two-unit rule and its exception are not enforced where ids are recorded

**Location:** §3b L298-299 and S3 L1114-1118 / L1132-1134 ("or Brian's ruling under H0
(a single read, named as an exception in the reference record)").

**Evidence:** S3's builder recomputes ids and refuses clashes, but no record field
carries the reads behind an id or the exception flag. Nothing refuses a record backed
by one read with no exception. The rule lives only in H0's procedure.

**Fix:** each record names its qualifying reads (CHIPIDs), or the exception with a
reference to Brian's ruling. S3's builder refuses a record with fewer than two matching
reads and no exception, with a test.

### R16-N3. The vector script is uncited, and its name suggests it is a reviewer artefact

**Location:** `design/agent-reports/PLAN-R15-revid-vectors.py` (new in 3ccea43); §3b
L339-343; H0 L457-458 ("H0 derives ids with a script that reproduces §3b's vectors").

**Evidence:** the plan worker wrote the script, but its name ties it to R15, and
neither §3b nor H0 names it. H0's pre-A7 ids depend on some script. This one also
carries the impossible row 0x1003 in V5.

**Fix:** cite the path in §3b and H0 as the reference implementation until A7 lands, or
move it under a neutral name. Drop V5's row 0x1003, or list it in the text.

## Checks with no finding

- **Erratum 7, the §3a row, risk 9 and S4** all carry the known-id case, the "under
  every release" consequence and the unreadable-row (iii) rule. They agree with §3b
  and with spec L444-458 and L590-598.
- **S4's re-read split** (L1210-1215) matches spec steps 3 and 5 (L549-551, L563-565)
  and the 04:55Z confirmation.
- **A7** (L937-941) names V1-V6 and a test per case, matching §3b's list. R16-I1, M2
  and M3 each add a case.
- **A9** keeps only its two outcome tests.
- **S7 and S7b**, **§7**, **risk 2** and **§9 item 10** agree on Brian's ruling and
  #4's id. Spec L436-442 states the same exception, worded as "whether that phase may
  proceed with the single-unit id". That is equivalent.
- **Spec agreement otherwise:**
  - the id is the first 64 bits, over §3b's encoding (L418-422);
  - raw inputs are the primary record and nothing freezes until S7 (L423-427);
  - an unreadable row is (iii) (L513-516, L590-592);
  - the CHIPID change gets no verdict (L549-551, L563-565);
  - the check sheet holds "revision id, with their check characters" (L1122-1123),
    consistent with §3b L286-287's 16-character form.
- **No new rule beyond the rulings** in the diff, apart from the worker choices
  assessed in §4.

Tally: 0C/1I/4M/3N
