# Plan review R10 (re-check of draft 8, 20c7716)

Tally: 0C/1I/9M/5N

Scope: `design/IMPLEMENTATION_PLAN_mr_gui_v1.md` at 20c7716 (draft 8), against the
diff from 383948b, the R9 table in §10, UI spec draft 22
(`design/SPEC_ui_refugium_wallet.md` at 20c7716), `PLAN-R9.md` and
`UI-R22-fold-check.md`. The text of the 03:55Z ruling is not in the repo. Where this
report refers to it, it uses the summary in the review brief and the spec's own fold
rows (§15 R22-*).

External facts spot-checked (fetched from raw.githubusercontent.com):
- picotool 2.2.0-a4 `main.cpp`: `info -a` (`settings.info.all`) prints `revision` from
  `model->revision_name()`. That value comes from `determine_chip_revision`, which reads
  boot-ROM byte 0x13 (2/3/4 → A2/A3/A4). So "silicon revision read from the chip as
  `picotool info -a` reports it" is **correct**.
- pico-sdk 2.2.0 `otp_data.h`: `CRIT1` row 0x040; `BOOT_FLAGS0` row 0x048;
  `FLASH_DEVINFO` 0x054; `USB_BOOT_FLAGS` 0x059; `USB_WHITE_LABEL_ADDR` 0x05c; page
  locks 0xf80 to 0xfff; `DISABLE_OTP_BOOT` = `BOOT_FLAGS0` bit 0x2000;
  `FLASH_DEVINFO_ENABLE` = `BOOT_FLAGS0` bit 0x20; `SECURE_BOOT_ENABLE` = `CRIT1` bit 0;
  `KEY_VALID`/`KEY_INVALID` sit in `BOOT_FLAGS1` (row 0x04b). The addresses in §3a are
  **correct**. The bit layout is the basis of R10-M3.

Fold faithfulness, in brief: the 03:55Z ruling (fixed and revision rows, two agreeing
reads, the image check's order, CHIPID row, condemned and refused outcomes,
check characters over CHIPID plus pair, the exposure question online, A7 rows, "BOOTSEL
not seen", the S4 board, the mimic's chosen pair) is carried consistently through §3a,
erratum 7, H0, S3, S4, A7, A9, A11, §7, risk 9 and risk 15. Outside §10's historical
rows and the §2 recon sentence (which is explicitly marked deferred), no Jade dependency
remains in any phase, edge, Done-when, R2 row or risk. §6's edges match every Depends
line, and I found no cycle. The defects are where Brian's 03:40Z key decision meets the
board plan (I1), A3a's new Done-when (M1), and a few places where the plan's wording of
the ruling diverges from the spec or from the chip (M3 to M6).

---

## Important

**R10-I1. R2 (and R3) rehearse S7's release, which is signed under E4's new key, on
SeedHammer #2/#3, which trust only `846aa289…`. Nothing gates this on §9 item 10.**
- Locations: E4 (L474-485); F9 (L523-525: "the release S7 pins under E4's new key"); S7
  (L1001-1002: "R2 rehearses with this release"); R2 Depends (L1071) and its board line
  (L1095); §7 board table (L1199-1207: "S4's real-board run and R2 use a SeedHammer
  whose pair is recorded (#2 if it is)", "#3 … if R3 needs it, S4 runs on it first");
  S4 precheck (L879-880: "slot 1 holding the fork key is accepted, so SeedHammer #1 to
  #3 go through Refugium's provisioning"); §9 items 2 and 10.
- Evidence: Brian's 03:40Z decision puts `846aa289…` on "development and rehearsals"
  and a new key on v1. The plan has R2 rehearse with S7 itself, and S7 pins the
  new-key fork image. On #2 (slot 0 SeedHammer, slot 1 `846aa289…`, slots 2 and 3 empty):
  - the new-key image does not boot under secure boot (the PD boot row fails);
  - for S7, "the fork key" in the precheck and image check is the new key, so
    `846aa289…` in slot 1 is an unexpected key, condemned with the exposure path (UI
    §4.4: precheck "slot 1 is empty or holds the fork's"; image check fixed rows).
  
  Running R2 as written would condemn #2, and R3 would do the same to #3. §9 item 10
  (buy new SeedHammers or allow slot 2) is the decision that resolves this. It is
  listed as open, but R2, R3 and S4's later real-board steps do not depend on it.
- The plan also never says where a Sitting build gets "the fork key" hash for its fixed
  rows (expected slot 1, the precheck's accepted slot-1 value, the mimic's "refuses the
  fork key"). That value differs between rehearsal builds (`846aa289…`) and S7 (new key).
  S3 ships only the revision-row reference data.
- Fix: make R2 (and R3) Depend on §9 item 10, with the §6 rows. State the board R2 uses
  under each answer: a new unit keyed with the new key, or #2 with the new key in slot 2
  if slot 2 is allowed. Or decide explicitly that R2 runs a rehearsal Sitting build
  pinned to an `846aa289…` fork release, and say what then rehearses S7's release on
  real hardware. Name the fork-key hash as part of each Sitting release's signed data
  (S3), so rehearsal and v1 builds carry different values by construction.

## Minor

**R10-M1. A3a's replacement Done-when has no stated source for the session it
records. If the Coldcard simulator turns out not to be drivable, it waits on H0, and H0
waits on A3a.**
- Location: A3a (L626-633); §6 "A3a's recorder is what H0 uses" (L1167-1168).
- Evidence: the old Done-when recorded a Jade-emulator session. The new one requires "a
  session recorded at the `HWI` layer replays byte for byte through the mock" but names
  no device to record from. The Coldcard simulator is conditional ("A3a states whether
  … can be driven"). The only other Coldcard session in the plan is H0's bench run, and
  H0 depends on A3a. "Byte for byte" is also undefined at a typed async trait unless the
  recorder states its serialisation.
- Fix: name the recording source when the simulator is unavailable: a developer's
  Coldcard on testnet outside H0, async-hwi's Specter simulator, or an in-house fake
  `HWI` implementation. Say the comparison is over the recorder's serialised form.

**R10-M2. With Coldcard now the only v1 signer, H0 confirms only Mk4 (Edge). The spec
supports Mk4, Mk5 and Q (QX).**
- Location: H0 (L252: "on Coldcard Mk4/Edge"); §3a signer row ("H0 row per device");
  A3b replays only H0's transcripts. UI §4.3 L245: "Coldcard (Mk4, Mk5, Q) needs an EDGE
  build (X, or QX on the Q)".
- Evidence: the Q differs in firmware line (QX), channels (QR) and menu paths (U0 lists
  them). It is already at the bench for H0's SeedQR row. Before this fold, Jade gave a
  second device family. Now every A3b test comes from a single model.
- Fix: H0 records export, registration, address display and signing on a Q (QX), and on
  a Mk5 if one is available. Otherwise the spec states which models v1 has confirmed.

**R10-M3. The fixed/revision split is per bit inside shared OTP rows, but the plan
states it per row, and most `BOOT_FLAGS0` and `BOOT_FLAGS1` bits are in neither
class.**
- Locations: §3a OTP row (L211); H0 (L254-264: "none touches a revision row"); S4
  (L870-876).
- Evidence (pico-sdk `otp_data.h`):
  - `FLASH_DEVINFO_ENABLE` (a revision row) and `DISABLE_OTP_BOOT`/`ENABLE_OTP_BOOT`
    (fixed rows) are bits of the same `BOOT_FLAGS0` row. Provisioning writes that row,
    so "provisioning never writes [revision rows]" and H0's "none touches a revision
    row" check against the inventory are true only bit-wise.
  - `BOOT_FLAGS0` has about 20 other bits in neither class: `DISABLE_FLASH_BOOT`,
    `SECURE_PARTITION_TABLE`, `HASHED_PARTITION_TABLE`, `ROLLBACK_REQUIRED`,
    `DISABLE_BOOTSEL_USB_PICOBOOT_IFC`/`_MSD_IFC`, and others.
  - `BOOT_FLAGS1` (which holds `KEY_VALID`/`KEY_INVALID`, plus `DOUBLE_TAP`) is not in
    H0's read list at all, and neither are the boot-key rows (0x080 onward).
  
  Under 03:40Z, (a) compared the whole row set. Under 03:55Z as written, a host-set
  unclassified bit is neither a retail/provisioned fixed value nor reference data, so
  S4 has no rule for it.
- Fix: S4 or H0 owns a per-bit mask table for every row read. Every bit is either fixed
  (retail and provisioned values) or revision (reference), with the default "revision"
  for bits provisioning leaves alone, as the spec already says for `CRIT1`. Add
  `BOOT_FLAGS1` and the four boot-key slots to H0's raw read. Phrase H0's inventory check
  per bit.

**R10-M4. The plan's precheck checks "the retail value" of every fixed row. The spec's
precheck checks named predicates, and the two diverge on a re-run after an interrupted
provisioning.**
- Location: S4 (L878-880); §3a (L211: fixed rows "have a retail value, checked by the
  precheck"). UI §4.4 step 1 (L432-437): "slot 1 is empty or holds the fork's", "slots 2
  and 3 are empty and not valid, `KEY_INVALID` is clear for slots 0 and 1",
  "`ENABLE_OTP_BOOT` is clear", "no page lock bars the bootloader or secure access".
  Step 3 handles "an interrupted earlier run".
- Evidence: the spec's precheck does not test `DISABLE_OTP_BOOT`, `KEY_INVALID` for
  slots 2 and 3, or exact page-lock values. A board whose provisioning stopped after step
  5 (`DISABLE_OTP_BOOT` and possibly `KEY_INVALID` 0xC set) passes the spec's precheck
  on re-run, but under the plan's "retail value" rule it is a precheck fault and is
  condemned. S4's Done-when provokes no interrupted-provisioning re-run.
- Fix: define the precheck's accepted set per fixed row as the spec does (retail, or
  provisioned where a Refugium run may have written it: slot 1 fork key, its valid bit,
  `DISABLE_OTP_BOOT`, `KEY_INVALID` 0xC, provisioned locks). Add a Done-when row: a
  provisioning interrupted after step 5 re-runs and completes, not condemned.

**R10-M5. S4 says the image check's "BOOTSEL not seen" row for a provisioned board
"keeps 'engrave public plates only'". The spec has no such row, and the outcome cannot
be carried out.**
- Location: S4 (L863-866).
- Evidence: UI §4.4's image-check Failures (L563-605) have no BOOTSEL-not-seen row. The
  only "Engrave public plates only" text was the provisioning row, removed by R22-M6
  (draft at 383948b, L477-479). Public plates reach the SeedHammer only by a payload
  written in BOOTSEL (S5; UI §8 step 6), so a unit that never reaches BOOTSEL cannot
  engrave them either.
- Fix: drop the clause. Or state the image-check outcome the spec gives (step 6's
  "SeedHammer not seen in BOOTSEL" row: try again, button route), and ask the spec
  thread if a terminal outcome is wanted.

**R10-M6. A7 and S4 treat "(a) a fixed or revision row differs" as a new failure row.
The spec folds (a) into the existing OTP-mismatch row.**
- Location: A7 (L681-685: "including the rows S4 adds: a fixed or revision row differs,
  condemned; …"); S4 (L907-909); §10 R22-M4 row (L1609: "new image-check rows … a row
  differs"). UI §4.4 L595-605 and §15 R22-M4: "(a) a fixed or revision row differs,
  folded into the OTP-mismatch row".
- Evidence: S4's Done-when requires "S4's failure rows and A7's menu ids are the same
  set". A separate (a) id would also have to carry the OTP-mismatch row's "a key hash
  in slot 2 or 3 … decides exposure by itself" rule, which the plan attaches only to
  the existing row.
- Fix: A7 and S4 say (a) uses the existing OTP-mismatch row id, with its key-slot
  exposure rule. The new ids are only "pair differs, same CHIPID" and "pair unknown to
  this release".

**R10-M7. E4 combines the settled decision with the key change. Through §6 this makes
E3b and every rehearsal F9 release, and so the whole S lane, wait for the new key to be
made.**
- Location: E4 Done-when (L483-485); E3b Depends "E4 decided" (L470) vs §6 "E3b | E3a,
  E4, H0"; F9 Depends E4 (L526) and §6 "F9 | F1 to F7, E4", while F9 also issues
  rehearsal releases under `846aa289…`.
- Evidence: E4 is Done only when "the key change is done … before F9 signs the release
  S7 pins". E3b (a `DISABLE_OTP_BOOT` write on #1) and F9's rehearsal releases do not
  need the new key, but §6 makes them wait for all of E4. S3 and S4 then wait through F9.
- Fix: split E4 into E4a (Model B written, procedure, decision recorded; gates E3b and
  rehearsal F9) and E4b (new key made offline, hash in the inventory; gates only the F9
  release S7 pins). Update §6.

**R10-M8. The UI spec misattributes the key decision to the plan's §9 item 10, which
is about boards.**
- Location: UI §4.4 L364-367: "fingerprint `846aa289…` for development, if the Refugium
  fork keeps that key: the plan's §9 item 10 settles it, and a new fork key comes before
  v1". Plan §9 item 2 (settled 03:40) and item 10 (open: buy new boards or allow slot 2).
- Evidence: whether the fork keeps the key was settled by item 2 (it does not, for v1).
  Item 10 decides only what happens to #1 to #3. The spec sentence is internally
  contradictory ("if the fork keeps that key" next to "a new fork key comes before v1").
- Fix (spec thread): "`846aa289…` for development and rehearsals; a new fork key before
  v1 (Brian 03:40Z); whether boards keyed to `846aa289…` serve v1 is plan §9 item 10."

**R10-M9. The two-agreeing-reads rule can leave S4 with no recorded pair, and no
phase or decision owns buying the sealed unit that makes up the second read.**
- Location: H0 (L264-268) and its Done-when (L273-275: "every row has an outcome"); S4
  Depends "H0 (a real SeedHammer's pair recorded)" (L946); §9.
- Evidence: if #1 to #3 do not give two agreeing units of one pair, a new sealed retail
  unit is required. H0 can still be Done (every row has an outcome) while S4 cannot
  start. The purchase is a Brian item that is in neither §9 nor H0's Delivers. A new
  unit also falls under §9 item 10's question (it would be keyed under the new key or
  under `846aa289…`).
- Fix: H0's Done-when: at least one pair recorded under the two-read rule, or a §9 item
  asking Brian to buy the sealed unit, folded with item 10.

## Nits

**R10-N1. §0's UI-spec row is stale again.** L39 lists draft 22's rulings as "03:07Z,
03:25Z and 03:40Z". Draft 22 also folds R22, the 03:55Z ruling and Brian's 03:40Z/03:41Z
decisions (UI L82-88).

**R10-N2. Superseded fold rows are not marked as superseded.**
- R9-N2 (L1602) still states the text says "#1's recorded silicon revision", which
  R9-M4 replaced.
- R8-I1 ("an unrecorded pair on a fork-keyed board condemned"), R8-M1 ("#1's … writes
  #1's board version") and R8-M2 ("no board is its own reference") are all replaced by
  03:55Z, with no note.

R7-M7 sets the convention ("this sentence is replaced by …, see R8"). Apply it to these
rows.

**R10-N3. E4 Depends disagrees with §6.** E4 says "Depends: none" (L482). §6 says "E4 |
Brian" (L1125). Now that E4 includes a go-ahead-gated key creation, "Brian" is the
accurate one.

**R10-N4. The typed go-ahead for making the key has nothing to name.** §5's notation
says a typed go-ahead names "the board's CHIPID or the artifact hash" (L243-244). E4's
key creation has neither. Say what it names (for example, the key-generation procedure's
revision and the inventory entry), or add "or the step" to the notation.

**R10-N5. The image check's precedence between (b) and "pair unknown" is implicit, and
A9's unprovisioned state names only one cause.**
- S4 (L898-904): a pair that differs from the check sheet and is also unknown to the
  running release should be condemned by (b), since the user compares before any
  verdict. The plan only implies this, and the Done-when tests the two cases
  separately.
- A9 (L721) gives "unprovisioned" only for an unrecorded pair, but S4 also leaves a
  "BOOTSEL not seen" unit unprovisioned.

State the precedence, and add the second cause to A9.
