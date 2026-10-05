# PLAN-R4-B: coverage, sequencing, testability (round R4)

Review of `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` draft 5 (refugium-wallet main
3188e7a) against the diff 4dbc7f7..3188e7a, the prior lens-B report `PLAN-R3-B.md`
(0C/2I/8M/2N; trace 140 rows, 121 C / 19 P) and UI spec draft 20 (green). Side
references: mr-build `crates/mr-codec/src/kits.rs` `handout_consents` (the kit-note line
forms), `crates/mr-cli/src/current.rs` (`--min-lead` exists), mnemonic-engrave
`design/HARDWARE_INVENTORY.md` and `RUNBOOK_custom_boot_key.md` (what SeedHammer #1's
earlier burn touched). Read-only: no repo file changed, nothing committed.

Earlier Minors and Nits are not re-reported (separate thread) unless draft 5 made one
Critical or Important; none was.

---

## 1. R3-B Important findings: is each fold correct and closed?

| R3-B | Fold in draft 5 | Verdict |
|---|---|---|
| I-1 refusal-by-kind and restore untested; no owner for the longest lead or the consent parser | M0c `hand_out` returns, on a window refusal, the longest lead mr allows (mr1 §7a step 2), tested equal to `mr current --lead <horizon> --min-lead M` (the flag exists in mr-cli `current.rs`). M0g gains `handout_consents`: parser of the printed lines to per-row flags, refusing unreadable lines, plus the composer of the "consent now" replacement line; Done-when: round-trips every line mr prints, refuses altered lines, never yields an unstated consent. A2 (already Depends M0b, M0c, M0g, A1) tests: reorder cured by "consent now" with its line composed; window refusal answered at the longest lead, then move only; a plates-opened setup asking for consents before any hand-out, then handing out with the parsed ones. R2 adds a hand-out refusal of each kind on a regtest copy, and a setup opened from plates with consents typed from the kit notes. | **Closed.** Each computing rule has an owner and a test, the dependency edges already exist (A2 → M0c, M0g; R2 downstream of everything via R1), and R2 rehearses both. Residuals are Minor: the parser's fixture set and the composer's line in the round trip (m-3), the "no longer lead" branch (m-5), and who prints the composed line (m-4). |
| I-2 `FLASH_DEVINFO` has no source | H0's raw read now lists `BOOT_FLAGS0` (three copies, `FLASH_DEVINFO_ENABLE`), `FLASH_DEVINFO`, `CRIT1`, page locks, `USB_BOOT_FLAGS`, `USB_WHITE_LABEL_ADDR`, white-label structure. E3a's precheck lists `FLASH_DEVINFO_ENABLE` and `FLASH_DEVINFO`. The mimic writes every row H0 read (R3-A m4), slot 1 a rehearsal key. S4's Done-when provokes a non-retail `FLASH_DEVINFO`, condemned. | **Closed** for the Important: the value now has a recorder (H0, before E3b and S4 by the existing edges), a writer on the rehearsal board, a checker and a provoked mismatch. H0 reads #1 before any further write (E3b Depends H0), and the runbook confirms #1's earlier burn touched only slot 1 and its key-valid bits, so #1's rows are usable as retail values. Residuals are Minor: the rehearsal profile is silent on the new rows, H0's Delivers and §3a still record only "white-label values" (m-1), and provoking the mismatch consumes the mimic board (m-2). |

**Tally:** 2 of 2 R3-B Importants folded and closed.

---

## 2. Coverage

### 2.1 Rows 128 to 131 re-traced, and new rows for draft 5

| # | Requirement | Phase(s) | Testing Done-when | Status |
|---|---|---|---|---|
| 128 | UI §7 window refusal: longest lead, else only the move, no "consent now" | M0c computes; A2 decides; U2 renders | M0c: lead equals `mr current --min-lead` on the same row; A2: answered at longest lead, then move only | **C** (m-5) |
| 129 | UI §7 "consent now" recorded and a replacement kit-note line printed | M0g composes; A2 records | A2: "with its kit-note line composed". Printing the line is not in A11's or U5's Delivers | **P** (m-4) |
| 130 | UI §12 consents read back from the kit notes; Receive asks before refusing | M0g parser; A2; U6; R2 | M0g parser tests; A2 restore test; R2 row | **C** (m-3) |
| 131 | UI §4.4 `FLASH_DEVINFO_ENABLE` and `FLASH_DEVINFO` hold retail values | H0 reads; E3a lists; S4 checks; mimic writes | S4 provoked mismatch, condemned | **C** (m-1, m-2) |
| 141 | Mimic refuses a non-A4 board; slot 1 never the fork key | S4 | No Done-when item exercises either guard | **P** (m-6) |
| 142 | M0d item-by-item gate (constructors, `Xpriv` BIP-85, `letter_check` split) | M0d, A0d | Compile-fail test covers gated items; nothing tests the seed-free word-1 letter against the gated form | **P** (m-7) |
| 143 | A0d type ban in inputs and outputs, string/byte allowlist, pinned nightly | A0d | "fails on a deliberately mis-featured build" exercises the feature graph and the marker, not the ban or the allowlist | **P** (m-7) |
| 144 | M0c longest lead | M0c | as row 128 | C |
| 145 | M0g consent-line parser and composer | M0g | round trip, altered-line refusal, no unstated consent | C (m-3) |
| 146 | A2 branch and restore tests | A2 | listed in A2's Done-when | C |
| 147 | R2 refusal-by-kind and restore rows | R2 | checklist row passes | C |
| 148 | H0 reads the precheck's rows | H0 | "every row has an outcome" | C (m-1) |
| 149 | E3a precheck lists the `FLASH_DEVINFO` rows | E3a | Done-when is the 4 MB rehearsal profile, which does not say how these rows are treated | **P** (m-1) |
| 150 | S4 provoked `FLASH_DEVINFO` mismatch | S4 | listed | C (m-2) |

### 2.2 Prior P rows

R3-B's other P rows are unchanged by draft 5 (row 124 part (a), "checked to epoch c"
in the kit notes, still has no composer; it stays P). None became Important.

**Summary:** 150 rows (R3-B's 140 plus 10): **130 C, 20 P, 0 U.** (128, 130, 131 moved
P → C; 129 stays P; new rows 141, 142, 143, 149 are P.) No P row is Critical or
Important.

---

## 3. Findings

### Critical

None.

### Important

None.

### Minor

**m-1. The new OTP rows have a reader but an incomplete record and an undefined
rehearsal treatment.** H0's Delivers still says "the retail white-label values per
board revision, added to mnemonic-engrave's hardware inventory", and §3a's row is still
"White-label rows"; neither names `BOOT_FLAGS0`, `FLASH_DEVINFO` or `CRIT1`, though S4
compares and the mimic writes "H0's values" for all of them. E3a's precheck now lists
`FLASH_DEVINFO_ENABLE`/`FLASH_DEVINFO`, but its rehearsal profile (4 MB Pico 2, no H0
dependency) does not say whether these rows are compared, expected at the board's own
values, or listed among the rows it cannot prove; R3-B's fix asked for that sentence.
E3b's Depends still names only "H0's button and white-label rows". H0's raw read also
runs before, and independent of, E3a's picotool pin, so the recorded values come from
an unpinned picotool whose field names may differ (the reason the pin exists). *Fix:*
H0 Delivers and §3a name every row read, by raw row address; the rehearsal profile
states its treatment of the `FLASH_DEVINFO` rows; E3b Depends "H0's OTP rows"; H0
uses E3a's pinned picotool (E3a has no dependencies, so it can come first) or records
raw addresses and values only.

**m-2. Provoking a non-retail `FLASH_DEVINFO` consumes the mimic board.** OTP bits
only set; once the mimic has written the retail value, the mismatch can only be made
by setting further bits (on an ECC row, not at all), and that board then fails every
later precheck, while the same Done-when needs every other failure row on "a
retail-mimic board". *Fix:* say the provocation runs last, or on a second mimic board
prepared without (or with a different) `FLASH_DEVINFO`, or on a recorded precheck
fixture; §9 item 5's consumable default covers the extra board.

**m-3. The consent-line tests need a named fixture and the composer's own line.** The
M15 set's kit notes may state no consent at all ("needs no consent" on every row), so
A2's "opened from its plates asking for its consents ... then handing out with the
parsed consents" and M0g's round trip could pass vacuously. mr prints four forms
(needs no consent; needs no consent at present plus the later-reorder clause, which
names `--reorder-slot` without granting it; needs flags "which the card does not
record", including `--open-slot`; and the app's "consented <date>" line from the
composer, which mr itself never prints, so "every line mr prints" may not include it).
*Fix:* M0g's tests name a set whose kit notes state each consent (for example the
`m13a` stress set or the `m14_regtest` set) and include composer output in the round
trip; the later-reorder clause is a named "no consent" case; A2's restore test uses
that set.

**m-4. The composed "consent now" line has no printer.** UI §7 says the replacement
kit-note line is printed; M0g composes it and A2 records it, but A11 (kit sheets) and
U5 (printed pages) do not name it, so the line the next restore depends on may never
reach paper. *Fix:* A11 prints it on the kit-note page with a test; U5 offers it after
"consent now".

**m-5. A2 does not test the "no longer lead" branch.** UI §7 offers the longest lead
only if it is longer than the lead used; A2 tests "answered at the longest lead and,
when that is refused, offering only the move", not the case where M0c's longest lead
is not longer (or is none), which must go straight to the move. *Fix:* add that case
to A2's Done-when (and to M0c's "none" outcome).

**m-6. The mimic script's two guards are untested.** It must refuse a non-A4 board
before any write, and must never put the fork key in slot 1; the first protects a
consumable, the second keeps a mimic from passing as a provisioned SeedHammer. S4's
Done-when tests neither. *Fix:* a dry-run test of the script against a recorded
`picotool info -a` from an A2 board (refused, no write issued) and a check that the
slot-1 hash it writes differs from `846aa289…`.

**m-7. A0d's and M0d's new rules have no failing control.** A0d's Done-when
("fails on a deliberately mis-featured build") exercises the feature graph and the
marker, not the type ban in inputs and outputs nor the string/byte allowlist; a
planted public item taking `Seed`, one returning `Xpriv`, and one taking an
unlisted `&str` should each fail it. M0d's split of `letter_check` has no test that
the online word-1 letter equals the gated fingerprint form's letter on the M15 seeds.
*Fix:* add the three planted-item controls to A0d and the equality test to M0d.

**m-8. R2 still names a "Pico Plus 2" for the image-check failure rows.** Draft 5 says
plain Pico Plus 2 stock is A2 stepping and the mimic script refuses it. *Fix:* "a
16 MB RP2350B at A4 after the retail-mimic preparation, or the emulator".

### Nit

- **n-1.** §3a's page-lock row says S4 fixes the values "from mnemonic-engrave's
  runbook", while the mimic writes H0's raw page locks; one source would read better
  (the inventory already records `PAGE1/2_LOCK1 = 0x040404` for #1 and #2).

---

## 4. Sequencing

- **§6 table against each phase's Depends line:** checked row by row (52 rows); all
  match. Draft 5 changed no Depends line. H0's "Brian at the bench" is still absent
  from its row (earlier Nit, unchanged).
- **New items' dependencies:** A2 uses M0c's lead and M0g's parser and composer, and
  already Depends M0c and M0g. R2's regtest copy uses the app's Advanced regtest
  profile (UI §4.2) and A1/A2's regtest harness, all upstream of R2 through R1. The
  mimic needs H0's values; S4 Depends H0. E3b Depends H0, so H0's read of #1 precedes
  any further write to #1.
- **Cycles:** none.
- **Upstream of R4:** every phase except F8.
- **Long poles:** unchanged; the additions extend existing visits (H0's bench read,
  S4's rehearsal) rather than adding one.

## 5. Irreversible steps

- No new irreversible step on a SeedHammer. The mimic's burns, including the provoked
  `FLASH_DEVINFO` mismatch, are on consumables under §9 item 5's default (S4's missing
  edge to item 5 is an earlier Minor, unchanged). Slot 1 of a mimic never takes the
  fork key (untested: m-6).
- E3b (#1), S4 (#2), F9, S3, S7, R1, R3 and R4 keep their typed go-aheads; nothing in
  draft 5 weakened them.

---

**Totals: Critical 0 · Important 0 · Minor 8 · Nit 1.** Trace: 150 rows, 130 C / 20 P
/ 0 U. R3-B Importants: 2 of 2 folded and closed.
