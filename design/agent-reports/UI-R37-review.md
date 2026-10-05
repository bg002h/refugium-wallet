# UI spec review R37 (full adversarial review of DRAFT 22 at 15d51bf)

Scope: the whole of `design/SPEC_ui_refugium_wallet.md` (S) at 15d51bf (branch
claude/project-thread-rcj081). The focus is §4.4, especially its "Engraver outcomes"
table (P1 to P9, C1 to C11).

Checked against:
- the plan `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` (P) at 15d51bf: §3a, §3b (with the
  new "full dump" paragraph), A7, A8, A9, S4 (Order, Resume, Codes and records, the
  outcome table), S5, and the R23 fold table;
- `UI-R36-review.md`, `RULINGS-0440Z-0455Z-verbatim.md`, and the UI brainstorm rulings
  as the spec and P's R23 table cite them (07:00Z, 07:10Z, 07:15Z, 07:20Z);
- `git diff 0abe59d 15d51bf`.

Read-only, except for this report. Nothing is committed.

Rulings are treated as decided. The two known open points are not counted as findings:
(1) page 0's per-chip rows against the full-dump comparison, and (2) the missing
offline-to-online channel for the full dump. Text around them is noted in the "Known
open points" section.

## Counts

**0 Critical / 4 Important / 12 Minor / 7 Nit.**

Findings that would change a rule's meaning, and so need an owner ruling:
- **R37-I3**: when a holder's engraver counts as having taken seeds.
- **R37-I4**: whether the OTP rows the boot ROM writes for rollback are excluded by a
  build constraint or reclassified.
- **R37-M8**: whether a revision-row change after provisioning is (i) or (iii).
- **R37-M9**: an interrupted provisioning met by an image check.
- **R37-M10**: P9's "may still engrave public plates".

Each is marked **RULE** below.

## External facts checked

Each fact was fetched from raw.githubusercontent.com this round.

**pico-sdk `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h`** (master; I
fetched master, not the pinned 079c6f3, so a difference between the two is not ruled
out):
- **Row addresses.**
  - `CHIPID0` is row 0x000, `RANDID0` to `RANDID7` are 0x004 to 0x00b, `ROSC_CALIB` is
    0x010, `LPOSC_CALIB` is 0x011 and `NUM_GPIOS` is 0x018.
  - `INFO_CRC0` is 0x036 and `INFO_CRC1` is 0x037.
  - `CRIT0` is 0x038, `CRIT1` 0x040, `BOOT_FLAGS0` 0x048, `BOOT_FLAGS1` 0x04b,
    `DEFAULT_BOOT_VERSION0` 0x04e, `FLASH_DEVINFO` 0x054, `USB_BOOT_FLAGS` 0x059 and
    `USB_WHITE_LABEL_ADDR` 0x05c.
  - `BOOTKEY0_0` to `BOOTKEY3_15` are 0x080 to 0x0bf. `PAGE0_LOCK0` is 0xf80,
    `PAGE1_LOCK1` 0xf83 and `PAGE63_LOCK1` 0xfff.
- **Bit fields.**
  - `CRIT1`: `SECURE_BOOT_ENABLE` is bit 0 and `DEBUG_DISABLE` bit 2.
  - `BOOT_FLAGS0`: `DISABLE_OTP_BOOT` is bit 13 ("Takes precedence over
    ENABLE_OTP_BOOT"), `ENABLE_OTP_BOOT` bit 14, `FLASH_DEVINFO_ENABLE` bit 5 and
    `ROLLBACK_REQUIRED` bit 11.
  - `BOOT_FLAGS1`: `KEY_VALID` is bits 3:0 and `KEY_INVALID` bits 11:8, so 0xC marks
    slots 2 and 3, as S says.
- **Quoted text.**
  - `BOOTKEY0_0`: "Bits 15:0 of SHA-256 hash of boot key 0 (ECC)" (S:569 quotes it
    correctly).
  - Page 1 is "rows 0x40 through 0x7f".
  - Every page-lock row "is always readable".
  - `ROLLBACK_REQUIRED`: "Require binaries to have a rollback version. Set automatically
    the first time a binary with a rollback version is booted." **This is the basis of
    R37-I4.**
  - `INFO_CRC0`: "CRC32 of OTP addresses 0x00 through 0x6b".
  - `NUM_GPIOS`: "Should read 48 in the QFN80 package, and 30 in the QFN60 package".
  - `RANDID`: "the USB PICOBOOT OTP access point can read the entirety of page 0".

**picotool 2.3.1**:
- `picoboot_connection/picoboot_connection.h`: `VENDOR_ID_RASPBERRY_PI 0x2e8a`,
  `PRODUCT_ID_RP2350_USBBOOT 0x000f`. This confirms S:351's `2e8a:000f`.
- `main.cpp`:
  - `otp dump` ("Dump entire OTP", L1410-1439; marked "// possible temporary" in the
    source) reads pages 0 to 60 a page at a time and the last `OTP_SPECIAL_PAGES` (3)
    a row at a time. It marks refused rows `XXXXXXXX` in the listing, and its `--output`
    BIN buffer is zero-initialised (L9331-9442). This confirms P §3b's account.
  - "Cannot modify OTP ECC row(s)" (L9719) confirms S:572.
  - `guess_flash_size` (L3176) and the `--ser` option (L713) are present.

**pico-bootrom-rp2350 master, `src/main/arm/varm_launch_image.c`**:
- L416-445: on a secure boot of an image whose IMAGE_DEF carries
  `rollback_version_otp_info`, the boot ROM queues a write.
- L111-140 (`s_varm_crit_buy_update_otp_version`): unless the image is TBYB-flagged, it
  writes the thermometer bit to that OTP row and then sets `ROLLBACK_REQUIRED` in
  `BOOT_FLAGS0`. **This is the basis of R37-I4.**

**seedhammer/seedhammer main, `flake.nix` L105**: upstream seals with `picotool seal
--sign --clear`, with no `--rollback`. So the current upstream builds appear to carry no
rollback version (this is inferred from the build script; individual published releases
are not checked).

**BIPs**:
- BIP-39's table (ENT 256 gives 24 words) confirms S's 33-byte payload for 24 words and
  17 bytes for 12.
- BIP-85's path `m/83696968'/39'/{language}'/{words}'/{index}'` matches S's "child
  <len>/<i>".
- S:1278's clash odds were recomputed: 16 letters give 18, 33, 50 and 78 % for 3, 4, 5
  and 7 seeds. The expected number of seeds made for 7 distinct letters is
  16·Σ1/(16−i), i = 0 to 6, ≈ 8.83. Both are correct.

**UNVERIFIED this round**:
- the retail page-lock values (S:480, `LOCK1` 0x040404, already *inferred*);
- the CHIPID's spelling as the BOOTSEL serial string (the boot ROM's string code was not
  located);
- Standard SeedQR's digit format (the SeedSigner spec was not fetched);
- the Coldcard firmware facts;
- P A8's claim that the fork's TinyGo runtime enumerates as `2e8a:000f`;
- whether any published upstream SeedHammer release, or any fork release, carries a
  rollback version.

## Important

**R37-I1. P7's user-facing text calls the outside-row refusal permanent and tells the
user to buy another SeedHammer. 07:20Z item 2 and P7's own Outcome cell say that
refusal lifts.**
- **Location**: S:746, row P7, "What the user sees and does" cell.
- **Quote**: "For an id with no record only, the guide adds that a later release may
  know the revision; for the other causes the refusal is permanent, and the guide says
  to use another SeedHammer, bought new and sealed [R35-M10]."
- **Problem**:
  - The Outcome cell in the same row says the non-erased-row cause lifts: "for a
    non-erased row outside plan §3b's set, only when a later release records those
    exact values for that id under the two-unit rule (UI brainstorm ruling 2026-10-05
    07:20Z)".
  - §15's 07:20Z item 2 row says the same ("the white-label and unreadable-row causes
    stay permanent").
  - P A7 gives the later-release text "for an id with no record, or a row outside §3b's
    set not recorded for the id".
  - The user-facing cell was not updated. It tells the user that a liftable refusal is
    permanent and sends them to buy a new unit. It also contradicts the plan, whose
    menu text implements the opposite.
- **Fix**: "For an id with no record, or a row outside plan §3b's set whose values no
  release records, the guide adds that a later release may know the revision. For a
  white-label anomaly or an unreadable row the refusal is permanent, and the guide says
  to use another SeedHammer, bought new and sealed (UI brainstorm ruling 2026-10-05
  07:20Z) [R35-M10]."

**R37-I2. The exposure question excuses a connection to the online computer. The
question is asked by the online app, so its "this computer" names the one computer a
SeedHammer must never touch.**
- **Location**: S:725-728, the exposure question in the "Engraver outcomes" prose. It is
  used by P6, C2, C3, C7, C8 and C11.
- **Quote**: "During any session since <the last passing check>, did the SeedHammer
  leave your sight, or was it connected to anything but its own supply and this
  computer?"
- **Problem**:
  - The question is asked online. The online app fills in the session ("The online app
    fills in that check by session number and date", S:728-730). The offline row shows
    only "the verdict and the custody instruction" (S:777-779). P A9 asks it there too.
  - On the online app, "this computer" is the online computer. S:336-341 ("Never
    connected to the online computer", [B7-C1]) makes connecting the SeedHammer to it
    the central forbidden act.
  - Read literally, a user who did connect it to the online computer (perhaps after
    the BOOTSEL warning at S:350-354) answers "No", and no seed is exposed.
  - The literal wording also leaves out the offline Sitting computer, which the
    SeedHammer is legitimately connected to, so an honest user may be confused into
    "Yes".
- **Fix**: "...or was it connected to anything other than its own USB-PD supply and the
  offline Sitting computer (for example this online computer, or any other computer)?"
  Mirror the text in P A9.

**R37-I3 (RULE). A holder's engraver is never marked as having taken seeds, so a
condemned outcome on it asks no exposure question.**
- **Location**:
  - S:688-691: "The online app marks the CHIPID as having taken seeds as soon as it
    issues a session number for it (Start or Resume)".
  - S:673-674: "A holder's code carries no session number".
  - S:717-719: "Exposure applies only when the registry shows the CHIPID has taken
    seeds; otherwise the outcome is recorded without asking".
  - S:356-366 (the holder bullet).
  - §8.1 S:1750-1754.
- **Problem**:
  - The only trigger for "has taken seeds" (07:10Z, replacing 06:55Z B) is issuing a
    session number. Holders' sessions have none, and no other rule marks a holder's
    CHIPID.
  - Scenario: a holder engraves on their own SeedHammer, then types their code and
    revision id beside it at the §8.1 holder gate. The online app finds that the id
    differs from the reported one. That is row C3, condemned (iii).
  - Because the registry shows no seeds for that CHIPID, the board is "recorded without
    asking". The holder's seed, which was typed into an engraver now condemned, is
    neither questioned nor remade.
  - This is the R36-I1 class, which reappears for holders. P A9 has the same gap. It
    marks seeds only at "a session number".
- **Fix**: needs a ruling, since it extends 07:10Z's trigger. For example: "the online
  app marks a holder's CHIPID as having taken seeds when it issues that holder's plan".
  This is the holder analogue of a session number. Over-marking only adds an exposure
  question.
  - Say who answers the exposure question for a holder's engraver: the creator cannot
    know its custody.
  - Mirror the change in P A9 with a test.

**R37-I4 (RULE / external fact). The boot ROM writes OTP when it boots an image that
carries a rollback version. Nothing in S or P forbids such a fork image. If one is
installed, every honest board is condemned at provisioning's closing image check.**
- **Location**:
  - S:491 ("Revision bits ... never written by provisioning");
  - S:588-589 (step 4: "Install the fork's signed image ... and confirm it boots on the
    PD supply");
  - S:598 (step 6);
  - rows C3 and C5 (S:751, S:753);
  - C7's benign "official SeedHammer release" case (S:755).
- **Problem**:
  - Per pico-bootrom-rp2350 `varm_launch_image.c` (above), on a secure boot of an image
    with an OTP rollback version, the boot ROM writes the thermometer bit (the default
    rows are `DEFAULT_BOOT_VERSION0/1`, 0x04e to 0x053, outside §3b's set). It then
    sets `ROLLBACK_REQUIRED` (`BOOT_FLAGS0` bit 11, a revision bit in P §3b).
  - `otp_data.h` says the same: "Set automatically the first time a binary with a
    rollback version is booted".
  - If the fork image (built by the fork owner; F lane) is sealed with `--rollback`,
    step 4's PD boot writes OTP. At step 6:
    - the thermometer row differs from the release reference, which is row C5 (i);
    - the revision id no longer equals the precheck's, which is C3 or C8 (iii);
    - every honest provisioning is condemned, and a condemned board is destroyed.
  - Two follow-on effects:
    - A later fork update with a higher rollback version would condemn every
      provisioned engraver.
    - With pages 1 and 2 locked by provisioning, the boot ROM's write may instead fail,
      and then the image does not launch (L438-440, *inferred*, depending on the
      provisioned lock values).
  - The same holds for C7's benign "official SeedHammer release": if an upstream release
    ever carries OTP rollback rows, booting it is not benign; it reaches C5 and C3.
    Current upstream main does not carry such rows (flake.nix L105); published releases
    are UNVERIFIED.
  - S's model, OTP static after provisioning, assumes an image property that S never
    states.
- **Fix**, preferred as a build constraint, which keeps every rule:
  - §4.4 and §14 item 8: "the fork image, and every earlier fork release a Sitting
    release lists, carries no OTP rollback version (no `picotool seal --rollback`
    rows); the Sitting release refuses to pin or list one that does";
  - add an S4 or F test that seals with `--rollback` and is refused;
  - for C7, state that an official release is benign only if it carries no OTP rollback
    rows.
  - The alternative, classifying `ROLLBACK_REQUIRED` and the thermometer rows as fixed
    and written at step 4, changes §3b and needs a ruling.

## Minor

**R37-M1. Row P6 omits an unreadable row outside plan §3b's set under its page's retail
lock. The plan condemns it (iii); the spec gives it no row.**
- **Location**: S:745 (P6); S:450-452; S:746 (P7).
- **Quote**: P6: "a row outside the walk (a fixed-bit row or a plan §3b revision row)
  that cannot be read under its page's retail lock".
- **Problem**:
  - P S4 P6 reads "(a fixed row, a row of the id's row set, or a row outside §3b's
    set)", and P's 07:15Z fold row says "an unreadable one follows the lock split (P6 or
    P7)". S's P6 parenthesis excludes rows outside §3b's set.
  - S's P7 covers such a row only under a lock that differs. Under the retail lock, S
    can be built to condemn it (P6), to refuse it (P7: "not erased and not recorded"),
    or to pass it.
- **Fix**: P6 "(a fixed-bit row, a plan §3b revision row, or a row outside plan §3b's
  set)", citing 07:15Z.

**R37-M2. Row C8's parenthesis leaves unreadable rows outside §3b's set without a row,
and it sends unreadable lock rows to C2 where the plan sends them to C8.**
- **Location**: S:756 (C8), S:750 (C2), S:660 ("Any OTP row it cannot read condemns
  (rows C2 and C8)").
- **Quote**: "any other OTP row it cannot read (a row with only fixed bits; C2 takes
  revision rows)".
- **Problem**:
  - A row outside §3b's set (for example a user page) is neither "a row with only fixed
    bits" nor a revision row, so no C row names it, although S:660 condemns it.
  - The page locks of pages 0 and 3 to 63 are revision rows, so by S an unreadable one
    is C2 (no id, CHIPID-only form). P C8 says "a row outside the id's row set, a lock
    row included".
  - The pick and the form (with or without an id) differ between the documents. P's
    own C2 ("a revision row it cannot read") and C8 ("a lock row included") also
    overlap.
- **Fix**: C8 "any other OTP row it cannot read (a row with only fixed bits, or a row
  outside plan §3b's set; C2 takes every row of the id's row set, lock rows of pages
  other than 1 and 2 included)". Align P's C8.

**R37-M3. S does not say how the offline image check learns the check sheet's
`KEY_INVALID` value and dump hash, or what provisioning's own closing check compares
them with.**
- **Location**:
  - S:486-490 ("the offline image check compares it with the check sheet");
  - S:656-660 ("recomputes the hash of its full dump and compares it with the hash on
    the check sheet");
  - S:634-636 (what the user types into the check: the plan id and session number
    only);
  - S:598-603 (step 6).
- **Problem**:
  - If the user compares by eye, check (b)'s dump-hash half rests on the user's eyes,
    the concern owner I1 removed for the id. P S4 says both values are typed from the
    sheet.
  - At provisioning's closing image check (step 6), neither value is on the sheet yet.
    P exempts that check ("except at provisioning's closing image check, which
    produces both"); S is silent, so step 6 can be built to fail C3 or C8.
- **Fix**:
  - §4.4 "No plan stick is needed": "the user also types the check sheet's `KEY_INVALID`
    value and dump hash into the check".
  - Step 6: "provisioning's closing check compares neither; it shows the dump hash and
    the `KEY_INVALID` value it read, which the user writes on the check sheet (and types
    into the online app, R37-M4)".

**R37-M4. S gives the online app no input for the `KEY_INVALID` value or the dump hash.
C3's "its copy" has no referent, and the typed-returns lists omit these values.**
- **Location**: S:488-490 ("the online app compares it too when the id is typed"),
  S:683-694 ("The revision id goes online too"), §4.6.3 item 9 (S:1316-1320), §8.1
  step 4 (S:1739-1742), S:751 (C3: "the check sheet or its copy may be wrong"),
  §4.6.2 Channels (S:1177-1183), §10.1 (S:1849-1855).
- **Problem**:
  - None of the places that list what is typed after an image check names the
    `KEY_INVALID` value, so "compares it too" has no input. P A9 adds: "with the id the
    user types the `KEY_INVALID` value the check read".
  - S never says the dump hash is typed online. P A9 has it "typed from the check
    sheet". C3's text "or its copy" presumably means that online copy.
  - For a holder's engraver, no `KEY_INVALID` value is recorded (the holder reports only
    the CHIPID and id), so there is nothing to compare.
  - If these values are typed online, the dump hash (64 bits from the image, never
    recomputed online, because the full dump has no channel online, known open point 2)
    is a further unrecomputed typed return. §4.6.2's and §10.1's "Three typed returns"
    do not name it.
- **Fix**:
  - State the online inputs: at provisioning, the dump hash and the `KEY_INVALID`
    value; after each image check, the `KEY_INVALID` value it read beside the id.
  - Name the holder's case.
  - Make C3's text "the check sheet, or the copy in Refugium, may be wrong".
  - Add the dump hash to the typed-returns lists, or say why it is not a channel.

**R37-M5. The Condemned text omits the custody level that C11's text and the custody
bullet require.**
- **Location**: S:761-765 (Condemned) against S:775-777 (C11) and S:371-374.
- **Quote**: Condemned: "...and, until disposal, keep it away from the ms1 plates". C11:
  "until disposal it is kept at least as carefully as an ms1 plate, never where one is
  kept [R36-M9]".
- **Problem**:
  - Both boards are destroyed at disposal for the same reason: seeds may sit in flash
    or OTP.
  - A condemned board that has taken seeds falls under the custody bullet ("kept at
    least as carefully as an ms1 plate"). Its own text tells the user only to keep it
    apart from the plates.
- **Fix**: Condemned: "...until disposal, keep it at least as carefully as an ms1 plate,
  never where one is kept".

**R37-M6. Row P8 differs between the documents for a board that has taken seeds.**
- **Location**: S:747 against P S4 P8 (P:1625).
- **Quote**: S: "If this SeedHammer has already taken seeds, it is reported online as row
  C11". P: "nothing recorded online, since no CHIPID was read".
- **Problem**: S's R36-M11 fold has no plan mirror. P's R23 table lists "R36 others: Spec
  only (no plan change)". An implementer following P records nothing.
- **Fix**: P P8: "nothing recorded online as P8; a board that has taken seeds is reported
  online as C11, identified by the check sheet's CHIPID and revision id (UI R36-M11)".

**R37-M7. The rehearsal-key trigger (p2) is missing from rows P4 and C5. S's own
outcome table then classes a rehearsal key in slot 0 differently from the plan.**
- **Location**: S:743 (P4), S:753 (C5), against §15 owner-read preamble S:2411-2414 ("The
  rehearsal key condemned as (i) (plan trigger p2; rows P4 and C5) ... are intended") and
  P S4 P4/C5.
- **Problem**:
  - S says each outcome is "stated once" in the table. The table's P4 and C5 name only
    slots 1 to 3.
  - Slot 0 is a revision bit, so by S's table a rehearsal key in slot 0 changes the id:
    P7 (refused) at the precheck, C3 or C8 (iii) at the image check. By P it is (i).
- **Fix**: add to P4 and C5 "the rehearsal key hash in any key slot of a CHIPID not on
  the rehearsal-board list (plan trigger p2)".

**R37-M8 (RULE). Sub-id (i) is justified by "a BOOTSEL host changed ... the OTP", yet
a revision-row change after provisioning is (iii).**
- **Location**:
  - S:720-722: "(i) rogue key decides exposure by itself, since a BOOTSEL host changed
    the key state or the OTP".
  - C5 (S:753): a row outside §3b's set that differs is (i), "an OTP change since
    provisioning in which seed data could be".
  - C8 (S:756) and C3 (S:751): revision rows not equal to the reference, a changed id
    or a changed dump hash are all (iii).
- **Problem**:
  - After provisioning, only a BOOTSEL host or bad firmware can write any OTP row, and
    the honest fork writes none.
  - Revision rows offer as much room for seed data as user rows: `CRIT0` bits 23:2 in 8
    copies, unnamed `BOOT_FLAGS` bits, the page locks of 62 pages, and a white-label
    structure a host can create.
  - So the same event, a post-provisioning OTP write that could hold a seed, is (i),
    exposed by itself, in user rows. In revision rows it is (iii), where a "No" exposes
    nothing.
  - The custody bullet (S:383-385) reasons from "seed data written to OTP would show as
    a change and condemn" without the sub-id split.
- **Fix**: owner to rule. Either a post-provisioning change in any revision row (C8, or
  C3 by id or dump hash) is (i), or C5's (i) for rows outside §3b's set is narrowed to
  match (iii). In either case, restate (i)'s reason to match.

**R37-M9 (RULE). "Provisioned" is set at P1, before steps 2 to 6. An interrupted board
met by an image check is condemned instead of being resumed.**
- **Location**: S:435-437 ("A CHIPID becomes provisioned when its entry is typed from a
  precheck that passes (row P1)"), S:598-603 (step 3 may open before step 6), S:553-557
  (the precheck runs on "an interrupted run"), C8 (S:756).
- **Problem**:
  - Step 6 invites the user to type the CHIPID and id at the precheck and open step 3
    early. Step 3's gate opens once the CHIPID and id are in (§8.1), and Start issues a
    session number, which marks seeds taken.
  - If provisioning is then interrupted (for example at step 4's install), the
    registry already says "provisioned".
  - The next tool the user runs may be the seed session's image check, not
    provisioning. The image check has no row for "a valid prefix of provisioning", so
    the incomplete fixed bits are C8, condemned (iii), with an exposure question,
    because seeds were marked at Start.
  - Nothing in S routes a valid prefix met at an image check back to the precheck.
- **Fix**: owner to rule. Either the image check recognises a valid prefix of
  provisioning's writes and shows "Provisioning was interrupted: run provisioning to
  resume" (no verdict), or the registry holds "provisioning" until step 6's check passes
  and the online app keeps step 3 closed until then.

**R37-M10 (RULE / factual). "Retired by P9 ... may still engrave public plates" is
false for most P9 causes, because the fork cannot boot on those boards.**
- **Location**: S:748 (P9), S:768-771 (Retired by P9).
- **Problem**:
  - P9's causes include:
    - a key row that reads back wrong, which "leaves its valid bit unset" (S:748);
    - an install whose verify keeps failing;
    - a PD boot that keeps failing.
  - With `SECURE_BOOT_ENABLE` set (fixed, S:470-471) and slot 1 not valid, the boot ROM
    runs only images signed by slot 0's key, SeedHammer's own. The fork, which carries
    the mr1 port (§4.4 "Blocker") and Refugium's payload records, does not boot or is
    not installed.
  - Only a lock-row read-back fault at step 5, after the fork booted, leaves a board
    that can engrave Refugium's public plates.
  - So the Retired text promises a use the guide cannot deliver for most causes.
- **Fix**: "Retired by P9 at step 5 (a lock row): may still engrave public plates...;
  retired by any other P9 cause: the fork cannot run on it, so it engraves nothing for
  Refugium". This needs a ruling, since it splits 04:40Z's one Retired plate rule.

**R37-M11. The header and the §15 preambles omit the 07:15Z and 07:20Z rulings, which
are folded.**
- **Location**: S:138-142 (header, Draft 22 note), S:2081-2087 (§15 intro list),
  S:2481-2483 (R36 preamble).
- **Quote**: header: "...the UI brainstorm rulings of 2026-10-05 07:00Z and 07:10Z (seeds
  marked ..., the kept page-lock step)". The §15 intro list ends at "07:00Z and 07:10Z".
- **Problem**: the full dump, the dump hash and C3, `KEY_INVALID` on the check sheet, the
  unreadable lock row, rows outside §3b's set in P7 and C5, and P7's lifting rule are
  all folded (§15 rows at S:2517-2521), but none of these places names them.
- **Fix**: add "and 07:15Z and 07:20Z (the full dump and its hash, rows outside plan
  §3b's set, `KEY_INVALID` on the check sheet, the unreadable lock row, P7's lifting
  rule)" to all three.

**R37-M12. Two of §8 step 6's failure rows have no next action, and a payload-write
verify mismatch maps to no engraver outcome.**
- **Location**: S:1724 (§8 step 6 cell).
- **Quote**: "Failure table, each row with a next action: engraver disconnect, jam or
  power loss; ...; `picotool load --verify` mismatch; ..."
- **Problem**:
  - The "engraver disconnect, jam or power loss" and "`picotool load --verify` mismatch"
    rows have no action.
  - A verify mismatch on a write in BOOTSEL can be a benign glitch or the start of a
    flash range the boot ROM refuses. S does not say whether it is retried, sent to an
    image check (C6 or C7), or condemned.
  - Since 06:55Z, step 6's BOOTSEL failure is rows C10 and C11, so the sibling failures
    should be mapped too.
- **Fix**:
  - Give each row an action. A suggestion: for a verify mismatch, write again once; if
    it repeats, run an image check (rows C6 and C7) before any further write.
  - For a disconnect or power loss mid-engraving, treat the plate as spoiled (S:1782)
    and re-run the cycle from its image-check step if custody was broken.

## Nit

**R37-N1.** S:659-660: the new clause makes a 133-character line ("...since a wrong
sheet can't be told from a tampered board. Any OTP row ..."), the only over-width prose
line this round introduced. It is also the only contraction in the surrounding prose.
Rewrap, and write "cannot".

**R37-N2.** S:740, row P1:
- The Outcome cell says "repeats steps 2 and 4" also for a fresh retail board, where
  nothing is repeated.
- The Condition cell does not say that P4, P6 and P7 must not apply, notably that rows
  outside §3b's set are erased or recorded (07:15Z).
- Fix: "Provisioning runs (a resumed run repeats steps 2 and 4 and resumes the OTP
  writes at the first incomplete one)", and "...and none of P4, P6 and P7 applies".

**R37-N3.** S:741 (P2) and S:553-555: "every mandatory write" is never listed in S. P S4
lists the writes: slot 1's key rows and valid bit, `DISABLE_OTP_BOOT` in three copies,
and the page locks of pages 1 and 2. Name them once.

**R37-N4.** S:702-703: "each row that ends a check without a pass is a pick in the
check's fixed menu". But P3 ("nothing recorded"), P8 and C10 ("nothing is recorded
online") are not picks (P's A7 id is "—" for P3 and P8, and C10 is offline only). Fix:
"... is a pick in the check's fixed menu, except P3, P8 and C10, which record nothing".

**R37-N5.** S:414-418: "Rows P4 and P6 at the precheck ..., P7 on a board with no id, and
C2 produce [the CHIPID-only form]". When C2 applies but a more severe row decides (for
example C5's rogue key with an unreadable revision row, P's C2 test), the outcome has no
id either. Write "C2, or any image-check outcome where C2 also applies".

**R37-N6.** S:1145-1150 (check-sheet item): the `KEY_INVALID` value and the dump hash
are not written "at provisioning" with the CHIPID, which the precheck shows. They come
from step 6's closing image check. The sentence's tail "..., from the online app" reads
as if it covered them. Split the item: "at the precheck, the CHIPID and revision id; at
provisioning's closing image check, the `KEY_INVALID` value and the dump hash; from the
online app, all 8 groups of each payload's digest".

**R37-N7.** §15 R36 preamble (S:2484-2486): it lists the superseded R35 rows (R35-I2,
plan R22-M2, R35-M6) but not R35-N5, whose fold text ("every bit of provisioning's
writes is set") R36-M8 replaced with "every mandatory write". Nor does it list R35-M7,
narrowed by R36-M7 to passing and C4 results. Add both as history.

## Known open points (not counted)

1. **Page 0's per-chip rows.** S:451-453, P7 (S:746: "plan H0 confirms retail units
   leave those rows empty") and the custody bullet (S:381-385: "it compares every OTP
   row, the rows outside plan §3b's set against the signed release's reference") are
   inconsistent with `otp_data.h` as the open point says. Three extra details from
   source:
   - (a) `NUM_GPIOS` (0x018) is also factory-written, per package ("48 in the QFN80
     package"), so "leave those rows empty" is false for it. Being per package, not per
     chip, it is recordable per revision id; it is not in P §3b's pending list.
   - (b) `INFO_CRC` covers "OTP addresses 0x00 through 0x6b". `INFO_CRC0` is row 0x036,
     byte address 0x6c, so these are almost certainly byte addresses, that is rows
     0x000 to 0x035 (*inferred*). P §3b's "a CRC32 over rows 0x00 to 0x6b" should read
     "byte addresses 0x00 to 0x6b (rows 0x000 to 0x035)". Read as rows, the range would
     take in `CRIT0` through the white-label address, which provisioning changes.
   - (c) Unnamed rows 0x012 to 0x017 and 0x019 to 0x035 lie inside that CRC's range, so
     the factory may write them too. H0's full dumps settle which.
2. **The full dump's channel online.**
   - S:453-456 says the dump is "kept online only, in the registry; no offline store
     holds it". It is read on the offline computer at step 6, and only typed codes
     cross, so the text cannot be built as written.
   - The holder case is worse: a holder's engraver is provisioned on the holder's
     offline computer, and its dump has no path to the creator's registry at all.
   - R37-M4's typed-returns point depends on how this is resolved.

## Judgements (the brief's checklist)

| Item | Verdict |
|---|---|
| §4.4 table against P S4 | Rows and ids match. The content differs in P6 (R37-M1), C8 (R37-M2), P8 (R37-M6) and P4/C5 p2 (R37-M7). C3, C4, C5's outside-row clause, C9, C10, C11 and P7's Outcome cell match. |
| Severity order | Matches P and 07:00Z, 06:55Z A and 07:10Z: C10, then C1, then C2 to C9 collected, then (i), (ii), (iii), Retired (C11, decided before C2), with C7 and C9 before C4. No contradiction found. |
| Registry rules | No-downgrade, the P1 and holder transition, and the refusal of passing and C4 results are consistent with P A9. Holders are never marked as having taken seeds (R37-I3). "Provisioned" from P1 has an edge case (R37-M9). |
| Exposure windows | (i) counts from provisioning; the rest from the last check with code and id accepted, or provisioning; a codeless check never resets a window. Consistent across S:695-699, the table and P A9. The question's wording is wrong (R37-I2). |
| P7 per-cause permanence | The Outcome cell is correct per 07:20Z; the user-facing cell contradicts it (R37-I1). |
| C3 with the dump-hash mismatch | Present in the table, the prose (S:658-660) and P. Its inputs are undefined in S (R37-M3, R37-M4). |
| User-facing texts against rows | P7 (R37-I1), the exposure question (R37-I2), Condemned against C11 (R37-M5), Retired by P9 (R37-M10). The others match. |
| Cross-references | Every row id cited in the body exists. The § references checked resolve. No dangling row id was found. |
| §15 against the body | Consistent, apart from the preamble omissions (R37-M11, R37-N7). The 07:15Z, 07:20Z and R36 rows describe the body accurately. |
