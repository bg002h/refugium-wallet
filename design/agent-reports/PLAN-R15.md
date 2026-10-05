# Plan review R15 (re-check of draft 8, 1bb7207)

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 1bb7207 (diff from ad31378), checked
against `PLAN-R14.md`, the UI brainstorm ruling 2026-10-05 04:40Z with its refinements
(two different ids are two revisions; the R27-M2 ruling; the R14-M1 ruling), and
`design/SPEC_ui_refugium_wallet.md` at 1bb7207 (§4.4, §4.6.2, the check sheet). Line
numbers are those at 1bb7207.

## Summary

The R14 fold is substantively complete. Every R14 finding (M1 to M4, N1 to N6) and every
refinement item has a row in the new §10 R14 table, and the live text matches.

- The third-unit step is gone everywhere. H0, its Done-when, S7, the §7 board table,
  risk 2 and §9 item 10 all say Brian rules only when no second unit with #4's id can be
  found.
- "Refused: revision unknown" (precheck, recorded unprovisioned) and "Image check:
  revision unknown" (no seed, no plates, registry state unchanged, "use the release this
  SeedHammer was provisioned with, or a later one") are separate A7 ids. A7, A9 (registry
  and test), S4, erratum 7 and §3a agree on this.
- The image-check order is (b), then unknown, then (a) in S4, §3a and the spec. Erratum
  7 states the precedence with "even if also unknown".
- The precheck refuses a known id whose revision rows differ from its reference (§3b,
  S4, Done-when), and the image check treats the same mismatch as (a), sub-id (iii).

Tables are intact: the plan has 21 tables, against 20 at ad31378, and the new one is the
R14 table. No table changed its row count or column count. The only first cell that
changed is the intended "(history)" label on R12-M2 / R25-M5. §6's rows for H0, A7, A9,
S3, S4, S7 and S7b equal the phases' Depends lines. No Depends line changed, and no cycle
was introduced.

The main gap is item 3 of the brief. §3b's "canonical revision encoding" is not yet
canonical: two careful implementers could produce different ids (R15-I1). Three Minors
follow:
- the recording rule's owner (R15-M1);
- the reachability and test method of "known id, different rows" (R15-M2);
- the "makes up the second read" wording, which assumes the new unit's id matches
  (R15-M3).

## Findings

### R15-I1. §3b's revision-id encoding is ambiguous in ways that change the id

Location: §3b L231-243 (the definition), the §3b table L262-279, and spec §4.4 L413-419
(which defers to "the canonical revision-bit encoding plan §3b defines").

The id is irreversible data:
- it is written on check sheets;
- it is typed into A9;
- it keys signed, append-only reference data (S3).

H0 records ids before A7's implementation exists (H0 does not depend on A7). The
encoding must therefore be byte-exact before H0's reads. At 1bb7207 it is not.

1. **Which rows, and how often.** The definition reads "each row of the table below in
   table order … masked to its revision bits". The table has several table rows per OTP
   row: `CRIT0` ×2, `CRIT1` ×2, `BOOT_FLAGS0` ×4 and `BOOT_FLAGS1` ×3. Read literally,
   `BOOT_FLAGS0`'s three copies are emitted four times, each masked to one table row's
   bits. Read the other way, they are emitted once, masked to the union. The two
   readings give different ids.
2. **Multi-row entries that are not redundant copies.** Some entries cover several rows
   without being copies: the boot keys (64 ECC rows) and the page locks (128 rows). The
   ordering rule ("each redundant copy in row-address order") does not cover them.
   Neither is it said whether a row whose mask is zero contributes three zero bytes or
   is left out. Wholly fixed rows (keys, page locks) would contribute 192 zero triples
   under one reading and nothing under the other.
3. **`USB_WHITE_LABEL_ADDR`.** It shares one table row with "the white-label structure
   it points to". It is not said whether the address row is emitted as three bytes in
   the row stream, with the structure appended at the end, or only inside the structure
   part.
4. **ECC rows.** The definition says "raw 24-bit value masked to its revision bits", and
   L260 says "ECC rows by value". For an ECC revision row (`FLASH_DEVINFO`, the
   white-label address and structure), it is not said whether the mask covers all 24
   raw bits (data, ECC and the BRBP flags) or only the 16 data bits.
5. **The white-label structure's extent and form.** This is the largest gap:
   - Which rows make up "the white-label structure's bytes": the 16 string-definition
     rows only, or also the string rows they point to? Only the fields that
     `USB_BOOT_FLAGS` marks valid, or all of them? Gaps between strings?
   - Is each row given as raw 24-bit (three bytes) or ECC-decoded (two bytes)?
   - What is emitted when `WHITE_LABEL_ADDR_VALID` is clear, or when the address or a
     string definition points outside the OTP or into a page that cannot be read?
   - What happens if the structure overlaps rows already in the table?

   The extent is set by values a BOOTSEL host can write, so it needs a deterministic
   bound, for example "only rows inside the user OTP area, at most N rows, otherwise a
   fault". Without one, the rows H0 must read are undefined.
6. **Framing.** The width and byte order of the "length-prefixed" strings are not given
   (u8, u16 BE or u32). It is not said whether the domain tag
   `refugium-revision-id-v1` is itself length-prefixed, NUL-terminated or raw bytes.
7. **Silicon revision value.** "as `picotool info -a` reports it" names a tool's output,
   not a token: is it `A2`, `RP2350 A2` or the whole line? A later picotool pin that
   reformats the line would change every id, against the append-only records.
8. **Board version value.** Which white-label field is "the board version" is not named.
   Nor is its decoding: white-label strings can be ASCII or UTF-16 by the string
   definition's flag, and the definition says UTF-8. The value when the white label is
   absent is not given either.
9. **Display.** The id is "shown in the same word and character form as A7's CHIPID
   check characters". Check characters are a short checksum. The CHIPID itself is
   written as 16 characters, and the check sheet holds "the engraver's CHIPID (all 16
   characters) and its revision id, with their check characters" (spec L1099-1100). It
   is not said whether the 64-bit id is rendered like the CHIPID (16 characters) or as
   check-character words.
10. **Unreadable rows.** The spec counts an unreadable row as a mismatch at the image
    check. At the precheck, an unreadable revision row means the id cannot be computed,
    and no outcome is named for this: it is neither a fixed-bit fault nor "revision
    unknown".

Fix: replace the prose with a byte-level definition in §3b. For example:
- the tag as raw ASCII bytes;
- each string as a u16 BE length plus UTF-8, with the silicon revision as the bare
  token (`A2`/`A3`/`A4`) parsed from picotool's output, and the board version from a
  named white-label field, decoded to UTF-8, empty if absent;
- then every OTP row address §3b names, once, in ascending address order, as its raw
  24-bit value masked to the union of its revision bits (all 24 raw bits for an ECC
  revision row), three bytes BE, with rows whose mask is zero left out;
- then the white-label structure as the raw rows of its string definitions and the
  strings they point to, in address order, bounded to the readable user OTP area,
  with an out-of-bounds or unreadable pointer a named precheck outcome;
- the display as 16 characters in the CHIPID's alphabet, with check characters over
  CHIPID and id.

Have A7's vectors cover each sub-case (duplicate table rows, an ECC row, a white label
absent, a UTF-16 string, a pointer out of bounds). Spec-side companion: spec L416-418
should keep "plan §3b defines", and the display wording (item 9) goes to the UI thread.

### R15-M1. The recording rule's only test is in A9, which holds no revision rows; the recording pipeline has no owner

Location: §3b L241-242 ("recording refuses an id already recorded with different
revision rows"); A9 Done-when L897-899; S3 L982-988 (reference data and the append-only
test); H0 L331-336 and L360; R14 fold table L2035 ("A9 test, A7 vectors").

Evidence:
- A9's registry holds the CHIPID and the revision id the user types. It never sees
  revision rows, so "recording refuses an id already recorded with different revision
  rows" cannot be implemented or tested there. A7's vectors test the function, not
  recording.
- Recording actually happens in this chain: H0's raw inputs go into the hardware
  inventory, then into the reference set that S3 signs. No phase is told to compute each
  id from H0's raw inputs with A7's function and to refuse a clash.
- S3 does not depend on A7, and H0 "records each board's revision id" with no edge to
  the function's implementation. R14-M2's fold took the "raw inputs" option, but H0
  still records ids, and nothing says who turns the inputs into ids.
- The rule compares only "revision rows". An id recorded with a different silicon
  revision or board version is not covered, although the record carries both.

Fix:
- Move the recording test to S3. S3's reference-set builder computes each id from the
  record's inputs with A7's function, refuses a record whose id is already present with
  different inputs (silicon revision, board version or rows), and has a test for it.
  Add A7 to S3's Depends, and to §6.
- State that H0 records raw inputs, that its two-unit match is over those inputs (or
  over ids computed by A7's function once A7 lands), and that ids become final only
  when built by that function.
- Keep A9's two outcome tests and drop its recording test. Update the R14 fold row.

### R15-M2. "A known id whose revision rows differ from its reference" is reachable only through a collision or an inconsistent record, and S4's test of it has no stated method

Location: §3b L242-244; S4 precheck L1073-1074 and image check L1112-1114; S4 Done-when
L1184-1185; S3 L982-984 (records carry their inputs).

Evidence:
- The id is SHA-256 over inputs that include every revision row. A board whose rows
  differ from the reference for its id therefore needs either a 64-bit collision or a
  record whose stored rows do not hash to its key.
- The plan does not say whether S3 or S4, on loading the signed reference set,
  recompute each record's id from its carried inputs. If they do, an inconsistent
  record is refused at load, and S4's Done-when cases ("refused at the precheck and
  (a), sub-id (iii), at the image check") can be provoked only through a test hook. If
  they do not, a signing error passes silently into a release.
- The ruling keeps both checks as defence in depth, and that is right: it is the
  collision guard, and an attacker grinding white-label bytes is held by the row
  comparison. But the plan never says this, so an implementer may judge the branch
  dead and leave it untested.

Fix:
- S3: loading the reference set recomputes every id and refuses an inconsistent record,
  with a test.
- S4: state that the "known id, different rows" branch is the collision guard, and that
  its Done-when cases are provoked in a `rehearsal` test build, or on the emulator, by
  injecting a reference record whose key is the board's id but whose rows differ, past
  the load-time check.

### R15-M3. "Makes up the second read" assumes the new unit produces the same id

Location: H0 L339-341 ("a new, sealed retail unit, read before any other use, makes up
the second read"); §7 board table L1473-1474 ("it then makes up the second read"); risk 9
L1517-1518 ("a new, sealed retail unit makes up the second read").

Evidence: under the refinement, a second unit that gives a different id is a different
revision. It is not the second read for #4's id, and its own id needs its own second
read. H0 says this two sentences later (L343-345). The board table and risk 9 do not,
and each states the outcome as certain. The S7 schedule leans on the board table.

Fix: "a new, sealed retail unit is read; if it produces that exact id it makes up the
second read; otherwise its id is a new revision, needing its own second read" (H0, §7,
risk 9). This matches spec L427-429.

### R15-N1. What Brian may rule is not said, and the two-unit rule is stated without exception

Location: S7 Depends L1227-1230 ("S7 is not signed without that revision id, and if no
second unit with #4's id can be found, Brian rules"); H0 L345-347; §7 L1475-1476; risk 2;
§9 item 10. Against: §3b L242, §3a L223 and risk 9 L1515 ("recorded only when two
units … give it").

Evidence: the only thing Brian's ruling could unblock S7 with is recording #4's id from
one read, or changing the board plan. The plan states the two-unit rule as absolute, so
a single-read record would contradict it. Spec L431-432 has the same gap.

Fix: say what the ruling decides, for example "Brian rules whether #4's id is recorded
from its single read (named as an exception in the reference record) or S7 waits for
another board", and qualify "recorded once two qualifying units…" with "or by Brian's
ruling under H0". Spec-side companion for L431.

### R15-N2. Summary places omit "a known id whose rows differ" from the precheck refusal

Location: erratum 7 L177-179; §3a white-label row L223 ("a revision id with no recorded
values is refused"); risk 9 L1512-1514.

Evidence: §3b, S4 and the spec now refuse at the precheck both an unknown id and a known
id whose revision rows differ from its reference. These three summaries name only the
first.

Fix: add "or a known id whose revision rows differ from its reference" to each.

### R15-N3. The R14 fold table has no row for the refinement's "Reading 1 confirmed" item

Location: §10 R14 table L2032-2046.

Evidence: the refinement ruling's first item ("Reading 1, a single 'Retired' name,
confirmed") needs no change. The brief asks for every ruling item to have a row, and
this one has none.

Fix: add a row: "Refinement: one Retired name (Reading 1) | Confirmed; no change (A7, A9,
S4 already use one Retired state)".

## Checks with no finding

- **R14 fold rows.** Each R14 finding is folded as its row says:
  - M1: separate ids; registry unchanged at the image check; A9 tests.
  - M2: §3b owns the function; A7 implements it with vectors; H0, S3 and the S4 mimic
    carry the raw inputs. R15-M1 covers what remains.
  - M3: the preamble is reworded and R12-M2 is labelled "(history)".
  - M4: the S4 text and its Done-when take the prefix wording. This is equivalent to
    spec L516-519.
  - N1: the A7 sentence is fixed.
  - N2: "per revision id, with each id's raw inputs"; the disagreement sentences are
    replaced.
  - N3: §1 and §0 are updated.
  - N4: §6 says "neither".
  - N5: spec only. The spec now has (b), then unknown, then (a), and "a precheck fault
    (by its sub-id)".
  - N6: the triggers are now (p1) and (p2).
- **Revision-id rules.** No "third sealed unit", "disagree" or "short hash" remains in
  live text. "Pair" and "variant" survive in live text only as the history in "replaces
  04:30Z's pair-plus-variant rule" (L249, L1019), as other senses of the words (FOLLOWUPS
  pair, holder or seed variants), and in fold rows covered by the preamble.
- **Precheck and image-check outcomes.** The names "Refused: revision unknown" and
  "Image check: revision unknown" match spec L438 and L671 in capitalisation and text.
  The image check's no-seed, no-plates and state-unchanged rule is in A7, A9 and S4.
- **The new S4 re-read sentence.** S4 L1053-1055 ("before the key step and again before
  `DISABLE_OTP_BOOT` … any change … sub-id (i)") matches spec steps 3 and 5 (L541-542,
  L562-563). It adds no rule beyond the spec or the rulings.
- **Spec agreement.** Spec "at least 64 bits" is consistent with the plan's fixed 64
  bits. The spec manifest list (L932-938) matches erratum 12 and S3. The two-read rule,
  Brian's scope (with N1's shared gap), the image-check order, the two picks and the
  slot-1 rule all match.
- **Tables.** Tables went from 20 to 21; the new one is R14. No row or column count
  changed, and no table is flattened.
- **§6.** The rows equal the Depends lines, and there is no cycle.

Tally: 0C/1I/3M/3N
