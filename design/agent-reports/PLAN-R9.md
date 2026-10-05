# Plan review R9 (re-check of draft 8, 383948b)

Tally: 0C/0I/4M/6N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` DRAFT 8. The review was asked for at
e40455b. The coordinator then moved it to 383948b, which rewraps S4, makes the
check-sheet pair comparison "for the same CHIPID", sends a different CHIPID to the CHIPID
row instead of condemning it, puts the outcome terms in one S4 sentence, and adds a
Done-when row for a different CHIPID. This review reads the working file at 383948b
(clean tree). The fold diff is `e96d8b2..383948b`.

Reference documents:
- `PLAN-R8.md` and `UI-R21-fold-check.md`;
- the §10 R8 table (plan 1518-1544), which records the UI brainstorm ruling of
  2026-10-05 03:40Z;
- UI spec draft 22 (`design/SPEC_ui_refugium_wallet.md` at 383948b, the same as
  e40455b).

Line numbers are the plan's at 383948b unless prefixed "UI". This was a read-only
review: this report is the only file written. The ruling's own text was not available,
so "the ruling" means the ruling as plan §10 and spec §15 record it, together with the
confirmed reading given in the task:
- for the same CHIPID, a pair that differs from the check sheet is condemned;
- a different CHIPID follows the image check's CHIPID row.

## 1. Fold of R8 and R21 (check 1)

Every R8 id (I1, M1-M8, N1-N6) and the plan-side R21 ids (I1, M1, M3, M4, N2) have a row
in §10 R8. Each row's claimed text is present:

- **R8-I1 / R21-I1** (data path):
  - S4 868-878: (a) the row set for the pair read, using reference data shipped in the
    signed release; an unrecorded pair on a fork-keyed board is condemned. (b) The pair
    is on the check sheet; for the same CHIPID, a different pair is condemned; a
    different CHIPID goes to the CHIPID row.
  - A9 708-713 has the registry pair and the seeds-taken fact. A11 766-767 has the
    check-sheet line. S3 826-829 ships the reference data.
  - Done-when 933-935 has rows for a changed pair, a check-sheet difference and a
    different CHIPID.
  - Matches the ruling as recorded. Residual issues: R9-M1 and R9-M2.
- **R8-M1** (mimic): 883-890 takes #1's recorded silicon revision and board version
  (A4 and "5" expected, *inferred*). Folded. Residual: R9-M4 and R9-N2.
- **R8-M2** (#2 self-reference, #3, values after v1):
  - H0 255-263 has the reference-unit rule, "a board never becomes its own reference",
    and full reads of #1 to #3.
  - §7 1165-1170, risk 9 1197-1204, S3 826-829.
  - Folded. Residual: R9-M3.
- **R8-M3** (order): S4 853-862 reads every row first, then evaluates the
  revision-independent rows, then the pair, then the per-pair rows. Done-when 931-932
  covers "a rogue key on a board of an unrecorded pair condemned". Folded; it matches
  UI step 1 (UI 425-441).
- **R8-M4** (outcomes): S4 862-868 gives condemned, not provisioned and retired in one
  sentence, matching UI step 1, the failure rows and "Retired" (UI 437-441, 475-502).
  Done-when rows for "not provisioned and not condemned", "state changed between reads
  condemned" and "key row fails, retired". Folded.
- **R8-M5**: M0g 398-412 has the composer adding `--reorder-slot` or `--lockup-slot`,
  and both round-trip tests. Folded.
- **R8-M6 / R21-M3**: S1 793-795 and 800-803 list the seven drivers with their Kconfig
  symbols and the nine fallback interfaces. Folded; the symbols are verified in §4.
- **R8-M7 / R21-M4**:
  - M0b 303-305 carries the per-row opening dates and safe gap.
  - A9 741-745 shows the step-4 refusal, with its test at 750-752.
  - R2 1053-1057 adds the missing-stored-consent kind and a "lines lost" restore.
  - Folded, and it matches UI step 4 (UI 1521).
- **R8-M8 / R21-M1**: "unknown engraver" no longer occurs in either file (outside the
  fold tables). S4 uses the CHIPID row; A9 holds the unprovisioned state with its pair.
  Folded.
- **R8-N1**: folded, but stale again (R9-N1).
- **R8-N2 / R21-N2**: erratum 7, lines 164-166. Folded.
- **R8-N3**: line 939. Folded.
- **R8-N4**: A0 540-541 and A6 666-667 own the replay re-runs; E3a 455-456 and S4 own
  the comparison wiring. Folded.
- **R8-N5**: S4 863-865 and 911-912, A9 710-712. Folded.
- **R8-N6**: E3a 458-459 and §6 1089. Folded.

The 03:40Z sentence replaces the 03:25Z registry sentence everywhere:
- no "registry recorded" or "recorded for its CHIPID" remains in either file outside the
  fold tables;
- the R7-M7 row (1487) and spec §15's R20-M2 row note the replacement.

The ruling is reflected consistently across all of these places:
- S4 order and outcomes;
- the image check's (a) and (b);
- A9's pair and seeds-taken fact;
- A11's check-sheet line;
- H0's reference-unit rule and the reads of #1 to #3;
- the mimic preparation;
- the §7 board table;
- risk 9;
- S3's later releases;
- erratum 7;
- §3a.

The exceptions are listed below.

## 2. Findings

### Minor

**R9-M1. Read literally, the image check's "whole row set against the recorded retail
row set" condemns every provisioned board.**
Locations: S4 868-872; Done-when 933 ("condemned by the row-set comparison"); UI 400-404.
- The recorded retail row set is H0's read (H0 249-253; §3a 206). It includes:
  - all three `BOOT_FLAGS0` copies;
  - the `LOCK0`/`LOCK1` rows of all 64 pages.
- Provisioning changes some of these rows on purpose:
  - it sets `DISABLE_OTP_BOOT` in all three `BOOT_FLAGS0` copies (UI 369, 453-454);
  - it writes the page locks "from §3a", which §3a 194 calls "the provisioned values",
    as opposed to the retail values;
  - with the Advanced hardening, it sets `KEY_INVALID`.
- So a provisioned board never equals its retail row set. Taken as written, comparison
  (a) condemns every honest engraver. The precheck has no such problem, because it runs
  on a retail-state board.
- Fix: state that the image check compares against the expected state, built as follows:
  - start from the pair's recorded retail row set;
  - overlay the expected-state writes provisioning makes: slot-1 key rows,
    `BOOT_FLAGS1`, `DISABLE_OTP_BOOT`, page locks from §3a, and `KEY_INVALID` if
    Advanced;
  - require every other recorded row to equal its retail value.
- Add a Done-when row: an honestly provisioned mimic passes the image check.
- Mirror the wording in UI §4.4 (spec thread).

**R9-M2. The registry's pair has no input path, and holders' engravers have no pair on
any check sheet.**
Locations: A9 708-713; A11 766-767; UI 349-351, 307-315, 395.
- A9 stores "CHIPID and pair ... for every engraver". The plan and the spec only say the
  user types the CHIPID with its check characters into the online app (UI 349-351). No
  screen, field or check characters are defined for the pair, and no A9 test covers
  entering it.
- A holder who provisions their own engraver reports only the CHIPID (UI 309-310). The
  check sheet (A11) is the creator's. Comparison (b) therefore has nothing to compare
  against in a holder's image check, and the ruling does not say whether holders keep a
  pair line. The holder plan page (A11) carries none.
- The pair in the registry no longer guards anything; (b) is done by hand against the
  sheet. So this is not R8-I1 again. It is an unowned input and an undefined holder
  case.
- Fix:
  - state where the user types the pair (beside the CHIPID at provisioning, or from the
    precheck's "cannot check this board revision yet" screen) and test it in A9;
  - state that the holder's printed plan or their own sheet carries a pair line written
    at their provisioning, or that (b) does not apply to holders.
  - The spec half goes to the spec thread.

**R9-M3. Which real board S4 runs on, and "never its own reference", are not carried
into S4.**
Locations: §7 1165-1170 and risk 9 1201-1202, against S4 895-896 and 941-943, and
risk 15 1216-1217; H0 260-263.
- §7 and risk 9 now say: if #2's pair differs from #1's, "S4's real-board run uses a
  board whose pair is recorded". S4 still hard-codes #2 in two places:
  - "the PD boot row is proved on SeedHammer #2 only";
  - "then on SeedHammer #2 per §7's board table".
  Risk 15 does the same. None of them names the other board (#3? a new retail unit?).
  None says where the PD boot row is proved if #2 is unrecorded.
- "A board never becomes its own reference" is a rule about boards. The reference data
  S4 uses is per pair (S3 826-829), so S4 cannot enforce the rule. Examples:
  - if H0's read of #3 is the reference for a pair that #2 shares, a later S4 run on #3
    (the R3 route, 1169-1170) compares #3 with itself;
  - the same holds for a sealed retail reference unit that is later provisioned.
  No Done-when row covers either case.
- Fix:
  - S4 names the real board as "#2, or the board §7 picks when #2's pair is
    unrecorded", and moves the PD boot row with it;
  - the reference data records the source CHIPID of each pair's read, and S4 states the
    outcome for a board that is its own pair's source (for example, not provisioned
    until a second reference exists), with a Done-when row.

**R9-M4. The retail-mimic preparation is keyed to #1, but #1 may not be the reference.**
Locations: S4 883-890 and 900-902; H0 256-261.
- H0 says that if the inventory "shows any other write, or cannot show it", the
  reference is a new sealed retail unit. In that case #1's read is not reference data,
  and #1's pair may have no recorded row set.
- The preparation script, however:
  - refuses any silicon revision other than "the one H0 recorded for #1";
  - writes "#1's recorded board version ... so the mimic's pair is #1's recorded pair";
  - writes "every other row H0 read from the retail unit" (which unit is not named).
- If #1 is disqualified, the mimic either claims an unrecorded pair, so S4 refuses it
  and R2's image-check rows block, or mixes #1's version with another unit's rows.
- The §10 R8-M1 row repeats "#1's recorded".
- Fix: key the preparation, the silicon-revision gate and the Done-when (925-926) to
  "the recorded reference pair and its row set (#1's if #1 qualifies)".

### Nit

**R9-N1. The §0 UI baseline row is stale again** (36). It lists "the UI brainstorm rulings
of 03:07Z and 03:25Z", but draft 22 also folds R21 and the 03:40Z ruling (UI header
76-81). Add both.

**R9-N2. Literal A4 remains outside S4.**
- R2 1044 ("a 16 MB RP2350B at A4");
- §7 1160;
- risk 15 1217;
- §3a 195.
S4 now says "#1's recorded silicon revision, A4 expected (*inferred*)". Use the same
hedge, or point to S4.

**R9-N3. The "carries the fork key" clause has no mimic-profile counterpart.**
(a) at 870-872 condemns an unrecorded pair "on a board that carries the fork key".
A mimic carries the rehearsal key in slot 1 instead (892-894), so the provoked
"provisioned board whose pair changed" row (933), if run on a mimic, needs the
mimic-profile reading (the rehearsal key in place of the fork key). Say so, as the
post-provisioning check already does.

**R9-N4. "Unrecorded now means its rows changed" assumes the checking release is at least
as new as the provisioning release.**
Locations: (a) at 870-872; UI 402-404.
- A board provisioned under a later release, which added its pair, and then checked by
  an installed older release finds its pair unrecorded. It would be condemned, which is
  irreversible in effect.
- S3's rollback refusal stops installing an older release, but not checking on another
  computer that runs an older installed image (for example a holder's or an heir's).
- Fix: state that the image check requires a release at least as new as the
  provisioning one, or that an unrecorded pair under an older release means "update the
  Sitting release", not condemnation.

**R9-N5. Spec only: the registry "records only" CHIPID, pair and state** (UI 363-364).
UI 439-440 and plan A9 710-712 consult a further registry fact: whether the CHIPID has
taken seeds. The registry also holds custody ticks and the misengraving count. Drop
"only", or name the seeds-taken fact. For the spec thread.

**R9-N6. The Done-when "a provisioned board whose pair changed condemned by the row-set
comparison" (933) holds only for an unrecorded new pair, or one whose rows differ.**
A board version moved by 0→1 bits onto another recorded pair whose row set the board
then matches passes (a), and is caught only by (b). Name the provoked case (an
unrecorded pair), so the test does not claim more than (a) proves.

## 3. Graph, references and rule changes (check 2)

- §6 against the Depends lines, for the rows touched since e96d8b2:
  - E3a: pin with no dependency; §9 item 5 for the board work (459 = 1089).
  - S4: E3a, E3b, S3, A7, A9, H0, A0d, §9 item 5 (916-917 = 1114). A9 is needed for the
    registry's seeds-taken fact; it was already an edge.
  - A6: A0, E1, E2, M0b (664 = 1105). It now carries A0's replay re-run, whose inputs
    (M-1's corpus, E1's vectors) are upstream of A6 through E1 and M0b, so no new edge.
  - A9: M0c, M0d, M0g, A7, A2 (746 = 1108). M0b's dates reach it through M0c.
  - S1 (799 = 1111) and S3 (831 = 1113) are unchanged.
- No cycle: no edge was added. The no-cycle note (1131-1136) still holds; F8 is the only
  phase not upstream of R4.
- References checked and resolving: S4 "§3a", "S3", "A9", "A7's fixed-menu row ids";
  erratum 7 → §3a, S4; A11 → check sheet; §7 → "UI brainstorm ruling 03:40Z"; A0 → A6.
- No rule changed beyond the rulings. The R8-M7 items (M0b dates, A9 step-4 display,
  R2 rows) follow UI step 4 and the 03:25Z ruling. The tunnel-driver list follows UI
  §4.6.2. All irreversible go-aheads are unchanged.

## 4. Plan against UI spec draft 22 (check 3)

The plan and the spec agree on these points:
- Precheck order and the revision-independent row list: UI 426-432 against S4 853-857.
  The plan's "the page locks that bar access" is the spec's `LOCK_S`/`LOCK_BL`/`KEY_R`/
  `KEY_W` list.
- The three outcomes: UI 475-476 and 492-502 against S4 862-868.
- Exposure question at a precheck only for a CHIPID that has taken seeds: UI 438-441
  against S4 863-865 and 910-912.
- The image check's (a) and (b) and the different-CHIPID route: UI 400-409 and 522-523
  against S4 868-878. Both carry R9-M1's wording issue.
- Registry contents: UI 363-364 and 395 against A9 708-713 (see R9-N5).
- Reference-unit rule: UI 381-383 against H0 256-261.
- Later releases carrying new pairs: UI 387-389 against S3 826-829.
- Step 4 refusal with dates and safe gap: UI 1521 against A9 741-745.

Consents agree on every point:
- "consent now" is offered only for `--reorder-slot` and `--lockup-slot`: UI 1469-1487
  against erratum 4 (146-155), M0c 322-325, A2 584-592 and M0g's composer;
- never for `--lockup-no-window`, whose refusal follows the short-window row;
- never for `--open-slot`, which is §10.2's confirmation and never stored;
- re-entering the kit-note lines is a further way back in every case;
- the "consents entered" mark (UI 1492-1500 against A2 593-598).

## 5. External facts (check 4)

The Kconfig symbols were fetched raw from torvalds/linux master:

| Makefile | Line | Symbol | Object |
|---|---|---|---|
| `net/ipv4/Makefile` | `obj-$(CONFIG_NET_IPIP) += ipip.o` | `NET_IPIP` | `ipip.o` |
| `net/ipv4/Makefile` | `obj-$(CONFIG_NET_IPGRE) += ip_gre.o` | `NET_IPGRE` | `ip_gre.o` |
| `net/ipv4/Makefile` | `obj-$(CONFIG_NET_IPVTI) += ip_vti.o` | `NET_IPVTI` | `ip_vti.o` |
| `net/ipv6/Makefile` | `obj-$(CONFIG_IPV6_SIT) += sit.o` | `IPV6_SIT` | `sit.o` |
| `net/ipv6/Makefile` | `obj-$(CONFIG_IPV6_TUNNEL) += ip6_tunnel.o` | `IPV6_TUNNEL` | `ip6_tunnel.o` |
| `net/ipv6/Makefile` | `obj-$(CONFIG_IPV6_GRE) += ip6_gre.o` | `IPV6_GRE` | `ip6_gre.o` |
| `net/ipv6/Makefile` | `obj-$(CONFIG_IPV6_VTI) += ip6_vti.o` | `IPV6_VTI` | `ip6_vti.o` |

All seven module-to-symbol pairs in S1 793-795 are correct. The nine fallback interface
names were verified against kernel source by R21 and match S1 801-803.

## 6. Findings list

- R9-M1 image check compares against the retail row set, which provisioning changes on
  purpose (`DISABLE_OTP_BOOT`, page locks, `KEY_INVALID`)
- R9-M2 registry pair has no input path; holders' engravers have no check-sheet pair
- R9-M3 S4 hard-codes #2 for the real-board and PD boot rows; "never its own reference"
  is not enforceable on per-pair data
- R9-M4 mimic preparation keyed to #1 even when #1 is not the reference unit
- R9-N1 §0 UI baseline row omits R21 and the 03:40Z ruling
- R9-N2 literal A4 in R2, §7, risk 15, §3a
- R9-N3 "fork key" clause in (a) needs its mimic-profile reading
- R9-N4 unrecorded pair under an older checking release would be falsely condemned
- R9-N5 spec registry "records only" omits the seeds-taken fact
- R9-N6 the changed-pair Done-when claims more than (a) proves
