# Plan review R8 (re-check of draft 8, e96d8b2)

Tally: 0C/1I/8M/6N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` DRAFT 8 at e96d8b2 (diff `aea969c..e96d8b2`),
against `PLAN-R7.md`, the §10 "R7" fold table and the 03:25Z ruling as recorded there, and
UI spec draft 22 (`design/SPEC_ui_refugium_wallet.md` at e96d8b2, including its R20 fold).
Line numbers are the plan's at e96d8b2 unless prefixed "UI". Read-only review; the only
file written is this report. The ruling's own text is not on disk (no 03:25Z file under
`/mnt/project-files/ui-brainstorm/`), so "the ruling" below means the ruling as §10 and the
UI spec's R20 rows record it.

## 1. Fold of R7 (check 1)

Every R7 id (I1, M1-M9, N1-N5) has a row in §10 "R7" (1411-1433), and each claimed edit is
in the text:

- R7-I1: S4 858-866 splits the triggers. (i) A listed CHIPID is refused at S4's first
  row, before any other row runs, with no registry entry and no exposure question.
  (ii) The rehearsal key hash on an unlisted CHIPID is found at the key-slot read and
  condemned, with the exposure question. Done-when 880-884 has a row for each, and
  (ii) runs on the emulator or on a spoofed CHIPID. This matches §10 and R7's suggested
  fix. Residual points: R8-M3 (order) and R8-N5 (exposure question at a precheck).
- R7-M1: the list and the hash are one committed file (866-868); "before its first row"
  now applies only to trigger (i); the release-list test checks the hash (887-888). Folded.
- R7-M2: §3a 200 moves the confirmation to S4 on the 16 MB mimic. Folded. S4's Done-when
  does not list it (R8-N3).
- R7-M3: E3a 433-435 makes the pin E3a's first deliverable; the H0-values comparison is
  "wired when H0's table lands and is tested in S4" (443-445); §6 rows H0 and S1 read
  "E3a (picotool pin)"; no-cycle note 1077-1082 updated. Folded (see R8-N4, R8-N6).
- R7-M4: A5 Depends A0, M0d (642); §6 splits A5 and A8 (1049-1050). Folded.
- R7-M5: S1 774-775 adopts A0d's invocation and adds no new edge. Folded as §10 says.
- R7-M6: A0 527-529. Folded (see R8-N4: nobody owns the re-runs).
- R7-M7: H0 245-254 reads #1 and #2 and records #3's pair; S4 Depends "H0 (#2's revision
  recorded)"; S4 824-836 covers the image-check path; risk 9 and §3a 202 updated. Folded,
  but the new rule has no data path (R8-I1), and the pair definition breaks the mimic
  (R8-M1).
- R7-M8: A5 634-637 restated; test of both calls (645). Folded. The kernel facts are
  confirmed (section 4).
- R7-M9: M0d 341-343, A9 724-725, A9 test 731-732. Folded.
- R7-N1 (174-178), N2 (638-639, 646), N3 (1186-1187), N4 (163-165), N5 (400-401): folded.

The consent fold is consistent across erratum 4 (144-153), M0b (293-294), M0c (312-327),
A2 (572-601), A9a (681-683), §10 cross-file row 6 (1409) and the addendum (1443-1456). The
consent-now scope is `--reorder-slot` and `--lockup-slot` only. It is never offered for
`--lockup-no-window`, whose refusal follows the short-window row, nor for `--open-slot`,
which gets §10.2's confirmation and is never stored. Re-entering the kit-note lines is a
further way back in every case. The "consents entered" mark is set at create, asked once
after a restore, and set by confirming the lines or by answering "lines lost" or "none"
with no stored consent. It is not a gate beyond that question. Two dependents of this
consent rule were not updated: R8-M5 and R8-M7.

## 2. Findings

### Important

**R8-I1. The new image-check rule "a revision other than the one the registry recorded at
provisioning for that CHIPID is a mismatch (condemned)" has no data path and no record.**
S4 833-835; A9 695-697; A10 736-742; UI §4.4 (UI 389-393; image check UI 485-499).
- The registry is the online app's (A9; UI "The online app's engraver registry"). The
  image check runs in the offline Sitting image, and needs no plan stick (UI "No plan
  stick is needed": the user types the plan id and session number). The only things that
  return to the online app are the image-check code (plan id, CHIPID, session number) and
  the A7 failure-menu pick. Nothing carries the registry's recorded revision to the
  sitting, and nothing carries the revision the sitting reads back to the online app. As
  written, the comparison cannot be made by either side.
- A9's registry stores a board revision only for "unprovisioned ... when no retail values
  are recorded for it" (695-697), so the online app does not even hold a provisioned
  board's revision to compare.
- S4's Done-when (871-891) has no provoked case for a provisioned board whose pair
  changed. The rule is therefore untested as well as unimplementable.
- Why it matters: the silicon revision cannot change, but the board version is an OTP
  string, and bits only go from 0 to 1. For example '5' (0x35) can become '7' (0x37).
  The pair is the key that selects which recorded row set the check compares against. So
  a host that can move a provisioned board onto another recorded pair changes what the
  board is checked against. The ruling added this check to close that gap. It stays
  open, while the plan and the spec both state it as done.
- Fix: choose a channel and give it an owner and a test. Options:
  (a) A9 records the pair at provisioning. The user types it, or it is folded into the
      provisioning/image-check output that the online app verifies. A10's plan stick or
      the typed plan entry carries it to the sitting, and S4 compares.
  (b) The image-check code also hashes the pair it read. The online app recomputes the
      code with the registry's pair, so a changed pair fails the code. The fork, which
      recomputes the code, then needs the same pair (F2).
  Then add an S4 Done-when row (a provisioned mimic with a spoofed changed pair:
  condemned) and an A9 registry field. The spec side (UI §4.4 "fixed so that any sitting
  can check it and no record ... needs keeping" against the new registry comparison)
  goes to the spec thread.

### Minor

**R8-M1. Making the revision a (silicon, board version) pair breaks the retail-mimic
preparation unless H0 finds the retail unit at A4.** S4 839-847, 856-858; H0 251-254;
§3a 202; §7 1105-1108.
- The mimic preparation hard-codes silicon A4 (it refuses any other `picotool info -a`
  revision) and board version "5". Under the 03:25Z definition, S4's production
  precheck (and the mimic profile's, which shares it) accepts only a recorded pair.
- If H0's read of SeedHammer #1 records anything other than (A4, "5"), every mimic is
  "cannot check this board revision yet". That blocks S4's rehearsal, which runs on
  mimics, and with it R2's image-check rows. Before the ruling the mimic matched on
  board version alone, so this is new.
- Nothing in H0's Done-when checks that the recorded pair is (A4, "5"), and nothing says
  what happens if it is not.
- Fix: derive the mimic's required silicon revision and its board version from a pair H0
  recorded, instead of the literals. Add to H0's Done-when that the pair the mimic will
  claim is recorded. If #1 is not A4, the fallback goes to Brian (§9 item 5: buy a board
  matching the recorded silicon, or record an A4 retail unit first).

**R8-M2. When #2's pair differs from #1's, #2 becomes the reference for its own precheck,
and #3 has no path for R3.** H0 251-254; S4 870; risk 9 1139-1144; §7 1111-1113.
- "If #2's differs from #1's, #2's own read records it" makes S4's real-board precheck
  on #2 compare #2 with itself. That rule exists to catch a board whose rows differ from
  a genuine retail read, and here it is vacuous.
- "Genuine retail unit" is also loose for #1 to #3, which all carry `846aa289…` in slot 1
  from an earlier, non-Refugium provisioning (§7 1108-1109).
- #3 is to be used in R3 ("S4 runs on it first"), but H0 records only #3's pair, not its
  rows. If that pair differs from #1's and #2's, S4 refuses #3, and nothing records
  values for it without a self-reference.
- Fix: say that a self-recorded pair proves only that the reads are the same, so the
  precheck's comparison is proved on the mimic. Say whether #1 to #3 count as genuine
  retail references despite slot 1. State #3's route: H0 reads #3's rows too (read only),
  or R3 waits for a reference unit of #3's pair. Also state how values recorded after v1
  reach users (they are reference data built into the Sitting image, so a new signed
  Sitting release, not a local read).

**R8-M3. The precheck's order between the key-slot read and the unrecorded-revision
refusal is not stated, and the two outcomes conflict.** S4 827-836, 862-866; UI §4.4
(UI 380-385, 527-531).
- Trigger (ii) says a rehearsal key on an unlisted CHIPID is condemned at "the precheck's
  key-slot read" and "nothing past that read runs". The revision rule says a board with an
  unrecorded pair is "refused at the precheck ... not condemned ... unprovisioned".
- For a board with both, the outcome depends on which read comes first, and the plan
  orders only the CHIPID row. If the revision lookup comes first, a rogue key on an
  unrecorded revision ends "not condemned, provisionable later". That contradicts "an
  unexpected key decides exposure by itself", which R7-I1's fold relies on.
- The key-slot expectations (slot 0 SeedHammer's hash, slot 1 empty or the fork's, slots
  2 and 3 empty) do not depend on the revision, so the key-slot read can come first.
- Fix: state the order (CHIPID, then key slots and valid bits, then the revision pair,
  then the per-revision rows), and add a Done-when row for an unrecorded pair carrying an
  unexpected key (condemned).

**R8-M4. A precheck refusal is "condemned" in the plan, but the spec's precheck step says
the unit "may still engrave public plates".** S4 832-833, 862-865; UI §4.4 provisioning
step 1 (UI 414-421) against the expected-state paragraph (UI 385-387) and "Retired"/
"condemned" (UI 455-462).
- UI step 1: "Any other state is refused before anything is burned: 'Someone has changed
  this SeedHammer. Never type a seed into it.' (It may still engrave public plates ...)".
  That is the retired outcome.
- The 03:07Z text ("any other value is a mismatch (condemned)") and the 03:25Z trigger
  (ii) make a precheck mismatch or an unexpected key condemned ("Never use this
  SeedHammer again for any plate").
- The plan follows the stricter text. The spec carries both, and A7's menu ids and A9's
  registry state need one answer.
- Fix: send the spec thread a one-line question: is a precheck refusal retired or
  condemned? Then align S4 and A9. This is pre-existing since the 03:07Z fold, and R7 and
  R20 did not raise it; the new trigger (ii) makes it sharper.

**R8-M5. M0g's composer composes only a `--reorder-slot` line, but "consent now" now also
records `--lockup-slot`.** M0g 388-399 against erratum 4 (145-148), A2 573-576 and 596-597,
UI §7 (UI 1450-1453).
- The ruling adds "consent now" for a missing `--lockup-slot`, "recorded as a kit-note
  line". M0g still defines the composed line as "mr's line for that row with
  `--reorder-slot` added". Its round-trip test covers only a reorder line on a row that
  already holds `--lockup-slot`.
- A2's Done-when needs the `--lockup-slot` line ("offering Advanced 'consent now' with its
  kit-note line"), and M0g, which A2 depends on, does not deliver it.
- Fix: the composer adds the consented flag (`--reorder-slot` or `--lockup-slot`), keeping
  the row's other consents and the checked-to suffix. Add parser round-trip tests for a
  composed `--lockup-slot` line and for a row that receives both consents in turn.

**R8-M6. S1 still excludes only built-in tunnel drivers; UI draft 22 (R20-M4) excludes
them built in or as modules.** S1 772 and 778-779; §10 cross-file row 3 (1406); UI §4.6.2
(UI 835-840).
- UI: "The image carries no tunnel driver, built in or as a module (`ipip`, `sit`,
  `ip6_tunnel`, `ip_gre`, `ip6_gre`, `ip_vti`, `ip6_vti`)", with their fallback
  interfaces. The plan's S1 says "no built-in tunnel driver". Its kernel-config test lists
  no tunnel symbol, and the `lo`-only test names three interfaces, not nine.
- A tunnel module present in the image and loaded creates its fallback interface, and
  S2's re-check then refuses the sitting mid-run.
- Fix: add the seven drivers with their Kconfig symbols (`NET_IPIP`, `IPV6_SIT`,
  `IPV6_TUNNEL`, `NET_IPGRE`, `IPV6_GRE`, `NET_IPVTI`, `IPV6_VTI`) to S1's excluded list
  and its kernel-config test, and extend the Done-when interface list. The fold of the
  spec's R20 into the plan is missing here.

**R8-M7. Two dependents of the consent ruling were not updated: step 4's `create` refusal
and R2's checklist.** A9 726-727, U3 956-958, R2 1001-1003; UI step 4 (UI §8 table row 4,
R20-M5).
- (a) UI R20-M5, confirmed by the 03:25Z ruling: a `create` refusal for a lock-up row or
  its window "shows mr's text, with the opening dates and safe gap mr prints per row, and
  offers that consent in Advanced". R20-M5 asked for the plan's step-4 item to carry it.
  The plan has A9a offering `--lockup-slot` and M0b carrying it, but no phase owns the
  step-4 refusal display, and no test covers it.
- (b) R2 rehearses "a hand-out refusal of each kind (reorder, short window)". The ruling
  adds a kind: a missing stored consent after "lines lost". "Each kind" is now incomplete,
  and the restore path the ruling exists for is never rehearsed end to end.
- Fix: (a) add to A9 (or M0b's result and A9's step-4 gate) the refusal with its per-row
  opening dates and safe gap and the Advanced offer, with a test. (b) Add to R2 a restore
  answered "lines lost", then a missing-`--lockup-slot` refusal handled by "consent now"
  and its printed line.

**R8-M8. The unrecorded-revision refusal and the "unknown engraver" outcome are not given
A9 registry and A7 menu entries consistent with S4.** S4 833-838; A9 695-700, 716-717.
- S4 says "a board missing from the registry is an unknown engraver", and UI says this is
  handled "as the image check's CHIPID row says". That row (UI 513-515) offers "connect the
  provisioned one, or provision this one"; it does not condemn.
- A9's registry states are provisioned, retired, condemned and unprovisioned. The
  failure-pick mapping (716-717) is required to equal S4's rows (877), but S4 does not
  name the outcome of an unknown engraver or of a revision refusal as menu rows.
- Fix: name both as A7 menu rows with their outcomes ("cannot check this board revision
  yet": unprovisioned, no exposure; unknown engraver: the CHIPID row's handling) so the
  "same set" Done-when covers them.

### Nit

**R8-N1. §0 baseline row for the UI spec is stale.** Line 34 says "draft 22 folds the
Minors and Nits". Draft 22 now also carries the 03:07Z and 03:25Z rulings, the plan's
cross-file edits and R20 (UI header 69-78). One clause.

**R8-N2. Erratum 7 calls the white-label string "the board revision"** (162-163), while the
ruling defines the revision as the pair and the string as the board version (UI 375-381;
S4 824-826). Say "board version".

**R8-N3. §3a's E10 row names S4's dump as its Done-when (200), but S4's Done-when does not
list it** (871-891). Add "the E10 block location in the dump after an install on a mimic".

**R8-N4. Nobody owns A0's re-runs, or E3a's later comparison wiring.** A0 527-529 says the
replay crate "is re-run when M-1 re-mints ... and when E1 adds". Neither M-1's nor E1's
Done-when names it. E3a 443-444 says the H0 comparison "is wired when H0's table lands",
with no owner. S4's precheck (815-816) is the natural owner. Name the owners.

**R8-N5. Trigger (ii) asks the exposure question at a precheck** (862-865). At provisioning,
the board has taken no Refugium seed, so the question covers no session. UI's
unexpected-key rule (UI 527-531) is an image-check rule about seeds typed "since its
provisioning". Say it applies when (ii) is met in an image check of a provisioned board;
at the provisioning precheck the outcome is condemnation alone (subject to R8-M4).

**R8-N6. H0's wait on the pin also waits on §9 item 5.** §6 lists "E3a (picotool pin)" for
H0 and S1 (1024, 1057), but E3a's only Depends is §9 item 5 (consumable burns, 447). The pin
is a version decision that needs no burn, so as written H0 and S1 wait on Brian's §9 item 5
answer. Say the pin has no dependency.

## 3. Graph and consistency checks passed

- §6 against Depends lines: every row changed in this diff matches its phase. H0 (M-1,
  A3a, E3a pin, Brian); A5 (A0, M0d); A8 (A0); S1 (A0, E3a pin); S4 (E3a, E3b, S3, A7, A9,
  H0, A0d, §9 item 5). The unchanged rows were checked by R7 and are untouched.
- No cycle. New edge M0d -> A5: M0d <- M0c <- M0b <- {M0a, A9a} <- M-1 and M0-pre, none
  of which depend on A5 or U1. U1 (via A5) now sits behind the M chain, which §6's long
  poles already put ahead of U3. The H0/E3a split holds on the stated basis. M-1, A0,
  E2 and E4 remain roots; F8 is the only phase not upstream of R4.
- No rule changed beyond the rulings: S3's rollback refusal and "nothing past N" were
  already in draft 8 and are now attributed. A9a's `--lockup-slot` offer and M0b
  carrying the hand-out consents follow the ruling. The irreversible go-aheads are intact.
- Plan and UI draft 22 agree on:
  - the consent-now scope (UI 1450-1460 against erratum 4, M0c and A2);
  - the "consents entered" mark (UI 1463-1470 and §12 1730-1738 against A2 582-586);
  - the unrecorded revision as a pair: refused, not condemned, then decided by a genuine
    retail read (UI 375-393 against S4 824-836 and §3a 202);
  - a white label claiming an unrecorded board version handled the same way;
  - the provisioned board compared against its registry revision (subject to R8-I1).
  UI does not discuss the rehearsal triggers, which is correct for a plan-only gate (UI
  R20-M2 row says so). Apart from R8-M4 and R8-N5, the plan's triggers do not conflict
  with UI §4.4.

## 4. External facts spot-checked

- Linux `fs/coredump.c` (torvalds/linux master, fetched raw):
  - `coredump_skip()` returns true when `cprm->dumpable == TASK_DUMPABLE_OFF` (about line
    1082), so a non-dumpable task is skipped whatever the pattern. The dumpable state is
    snapshotted from `task_exec_state_get_dumpable(current)` (about line 1169).
  - For a pipe, `cprm->limit = RLIM_INFINITY` is set after the special `limit == 1`
    recursion check (976-995): "Normally core limits are irrelevant to pipes".
  - The `RLIMIT_CORE` comparison against `min_coredump` is only in `coredump_file()`
    (886).
  - `fs.suid_dumpable=2` (`TASK_DUMPABLE_ROOT`) only forces an absolute path and warns
    about pipe patterns (875, 1411-1416).
  A5's restated text ("makes the kernel skip the dump"; "the kernel ignores the core limit
  for a pipe `core_pattern`") is correct. That systemd-coredump honours the limit was
  verified by R7 (`coredump-submit.c`) and is not re-checked here.
- picotool 2.3.1 `main.cpp` (raspberrypi/picotool tag 2.3.1):
  - `determine_chip_revision()` (2344-2382) reads the boot ROM version byte at 0x13 and
    maps 2/3/4 to RP2350 A2/A3/A4; anything else is unknown.
  - `info` prints `info_pair("revision", model->revision_name())` under the "Device
    Information" group when `show_debug` or `all` is set (4110-4117), so `picotool info -a`
    reports it.
  The plan and spec claim that the silicon revision is read "from the chip as `picotool
  info -a` reports it, never from the white-label structure" is correct: it comes from
  mask ROM, not OTP. An unknown ROM version should be treated as an unrecorded pair; S4
  could say so in one clause.

## 5. Findings list

- R8-I1 registry-revision comparison has no data path, no A9 field, no test
- R8-M1 pair definition vs mimic literals (A4, "5")
- R8-M2 #2 self-reference; #1-#3 "genuine retail"; #3 route; post-v1 values
- R8-M3 precheck order: key slots vs unrecorded revision
- R8-M4 precheck refusal: retired (UI step 1) vs condemned (plan, UI expected state)
- R8-M5 M0g composer lacks the `--lockup-slot` consent-now line
- R8-M6 S1 tunnel drivers: modules not excluded (UI R20-M4)
- R8-M7 step-4 create refusal (dates, safe gap) unowned; R2 lacks the missing-consent kind
- R8-M8 unknown engraver and revision refusal not in A7 menu / A9 states
- R8-N1 §0 UI baseline row stale
- R8-N2 erratum 7 "board revision" should be "board version"
- R8-N3 S4 Done-when lacks the E10 dump
- R8-N4 owners of A0 re-runs and E3a comparison wiring
- R8-N5 exposure question at a provisioning precheck covers no session
- R8-N6 E3a pin inherits §9 item 5
