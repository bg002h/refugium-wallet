# UI spec fold check R23 (re-check of draft 22, 20c7716)

Tally: 0C/0I/5M/5N

Reviewer: independent adversarial fold check. Scope: `git diff e40455b 20c7716 --
design/SPEC_ui_refugium_wallet.md` (R22 findings, plan R9-N5, the UI brainstorm ruling
of 2026-10-05 03:55Z, Brian's decisions of 03:40Z (fork key) and 03:41Z (Coldcard only)),
read against the whole spec and against plan draft 8 (`IMPLEMENTATION_PLAN_mr_gui_v1.md`:
S4, H0, A3, A7, A9, A11, §3a, erratum 7, §9). Line numbers are the spec at 20c7716 unless
marked "plan".

## Answer

The folds are faithful to the briefed rulings and decisions. The R22 Minors and Nits all
land where §15 says they do. Jade is gone from v1: `grep -i jade` hits only §4.3 L248
(pointing to §13), §13 L1792, §14 items 3 and 12, and §15. The signer sections still read
coherently with Coldcard only: the QR readers, registration, address view, hot-seed
derivation, temporary seeds, resume and the step 3 and step 4 rows. The consent-now
scope (§12 L1773-1780) and the "consents entered" mark were not touched by the diff and
are intact. No Critical or Important issue was found.

Five Minors remain:
- the fork-key clause points to the wrong open question;
- several "CHIPID" mentions should now say "CHIPID and pair";
- some OTP bits are in neither row class;
- the no-seeds shortcut loses the rogue key's "report the release" branch;
- the plan cites an image-check "BOOTSEL not seen" row that the spec does not have.

## Findings

### Minor

- **R23-M1. The fork-key conditional names the wrong open question and does not mention
  the possible slot-2 outcome** (§4.4 L364-367; plan §9 item 10 L1285-1286, S4 TODO
  L879-881, E4 L474-485).
  - Spec: "fingerprint `846aa289…` for development, if the Refugium fork keeps that key:
    the plan's §9 item 10 settles it, and a new fork key comes before v1".
  - Brian's 03:40Z decision already settles whether the fork keeps that key: it does for
    development, and a new key replaces it before v1 (plan §9 item 2, E4).
  - Plan §9 item 10 asks a different question: boards #1 to #3 carry `846aa289…` in
    slot 1, so either buy new SeedHammers or "allow slot 2 in the expected OTP state".
  - The second option would change the fixed rows the spec states as settled in the same
    bullet: "slots 2 and 3 are empty and not valid" and `KEY_VALID` 0x3.
  - The precheck's "slot 1 is empty or holds the fork's" (L433) does not say which fork
    key or keys it accepts. Plan S4 leaves this as an explicit TODO pending §9 item 10.
  - Fix: replace the conditional with "slot 1 holds the fork's release key hash (the
    development key `846aa289…` until E4's new key; which keys the precheck and image check
    accept, and whether boards keyed to the development key use slot 2, is *pending* plan
    §9 item 10)". Mark the slot-2/3 and `KEY_VALID` values as subject to that item.

- **R23-M2. Several typed-entry and gate mentions still say "CHIPID" alone, although the
  ruling makes the typed entry "CHIPID and pair" with check characters over both** (spec
  L462-464, L303, L995-998, L1548, §8 step 3 row L1534, §8.2 L1603; plan A10 L769-771).
  - Provisioning step 6 reads: "If the user types the CHIPID into Refugium when the
    precheck shows it ...". Under §4.4 L340-343 the user types both, and the check
    characters cannot be verified from the CHIPID alone.
  - The holder guide's order is "provision, report the CHIPID, receive the printed plan".
    L297-299 now says the report carries the pair.
  - §4.6.2 Channels lists "the engraver's CHIPID, whose check characters come from the same
    image" among the typed returns that are not recomputed. The pair is now part of that
    typed return and that channel.
  - §8.1 "Step 3 opens only when ... the engraver's CHIPID is in", and step 3's row
    "opened once ... the engraver's CHIPID are in". The registry needs the pair too (A9).
  - Fix: write "CHIPID and pair" in each place. The plan-stick field (plan A10) can stay
    CHIPID-only if the pair is not needed offline; say so.

- **R23-M3. "The rows are of two kinds" leaves bits of rows the checks read in neither
  kind** (§4.4 L358-379; plan §3a white-label row and H0 L253-258, S4 L869-877).
  - Fixed rows: the key slots, `KEY_VALID`/`KEY_INVALID`, the OTP-boot flags, the page
    locks and secure boot.
  - Revision rows: `USB_BOOT_FLAGS`, the white-label rows, `FLASH_DEVINFO_ENABLE`,
    `FLASH_DEVINFO`, and untouched `CRIT1` bits.
  - Verified against pico-sdk `otp_data.h` (raspberrypi/pico-sdk master):
    - `BOOT_FLAGS0` also holds `DISABLE_BOOTSEL_USB_MSD_IFC`, `DISABLE_BOOTSEL_USB_PICOBOOT_IFC`,
      `DISABLE_FLASH_BOOT`, `SECURE_PARTITION_TABLE`, `HASHED_PARTITION_TABLE`,
      `ROLLBACK_REQUIRED`, `SINGLE_FLASH_BINARY`, `OVERRIDE_FLASH_PARTITION_SLOT_SIZE`,
      `FLASH_IO_VOLTAGE_1V8`, `DISABLE_SRAM_WINDOW_BOOT`, `ENABLE_BOOTSEL_LED` and others.
    - `BOOT_FLAGS1` holds `DOUBLE_TAP` and `DOUBLE_TAP_DELAY` beside the key bits.
    - `CRIT0` (`ARM_DISABLE`, `RISCV_DISABLE`) is not read at all.
  - H0 reads `BOOT_FLAGS0` in all three copies. But the reference data "holds only the
    revision rows", and the fixed rows' expected values do not cover these bits. So no
    rule compares them, although a BOOTSEL host can set several of them, for example the
    partition-table or flash-boot flags.
  - Before this draft the expected state was a list, not a claimed partition, so the gap
    is older. The ruling's "two kinds" wording now makes it look complete when it is not.
  - Fix:
    - assign every remaining bit of `BOOT_FLAGS0`, `BOOT_FLAGS1` and `CRIT0` to a kind
      (most likely revision rows, compared whole-row against the pair's record with only
      the provisioning-written bits masked);
    - or state "every other bit of a row the check reads is a revision bit".
    - Plan H0 and §3a would then add `BOOT_FLAGS1` and `CRIT0` to the raw read.

- **R23-M4. "Records it condemned without asking" also skips the rogue-key row's
  image-suspect branch for an engraver that has taken no seeds; and where the custody
  question is asked is now split between two places** (§4.4 L504-508 vs L595-605; plan
  A9 L719-723, S4 L890-893).
  - The image check's OTP row uses the custody question for two things:
    - exposure ("Other OTP differences keep the question");
    - for a key in slot 2 or 3, whether the Sitting image is also suspect: on "No", "Get
      the Sitting image again by another route ... and report the release to the
      security contact" [B13-N3].
  - Under the 03:55Z rule, the online app asks the question only if the registry shows
    the CHIPID has taken seeds. So a rogue key found on a provisioned engraver before its
    first seed session (for example by provisioning step 6's closing image check, or a
    pre-session check) is recorded as condemned with no question. The "report the release"
    advice is then never reached. This is the case where a bad earlier release, found by
    an honest later one, most needs reporting.
  - The OTP and flash-mismatch rows still read as if the offline check asks the question
    ("It asks: ...", "The custody question then decides ..."). The Retired paragraph
    places it in the online app. The spec does not say whether the offline check still
    asks it.
  - This follows from the ruling as briefed, so it is a question for the UI brainstorm
    thread, not a fold error.
  - Fix: the rogue-key row always shows (or the online app always asks, whatever the
    seeds-taken flag) the image-suspect question and its "report the release" advice.
    State once that the custody question is asked in the online app when the outcome is
    recorded, and that the offline check only shows the row and its id.

- **R23-M5. The plan cites an image-check "BOOTSEL not seen" row that the spec does not
  have** (plan S4 L863-866, §10 R22-M6 fold row L1613; spec §4.4 image-check Failures
  L563-605).
  - Plan S4: "'BOOTSEL not seen' in provisioning leaves the unit unprovisioned ..., while
    the image-check row for a provisioned board keeps 'engrave public plates only'". The
    plan's R22-M6 fold row attributes the same thing to the 03:55Z ruling.
  - The spec's image-check Failures list has no BOOTSEL row. After the R22-M6 fold, the
    phrase "public plates only" appears nowhere in the spec. The only other
    "not seen in BOOTSEL" is §8 step 6's payload-cycle failure row (L1537), with no stated
    outcome.
  - S4's Done-when requires "S4's failure rows and A7's menu ids are the same set", and the
    spec says each image-check failure is "a pick in the check's fixed menu". So the plan
    has a menu row with no spec text, and the spec leaves the outcome of a provisioned
    board whose button route stops working undefined.
  - Fix: either add the image-check row to §4.4 (for example "BOOTSEL not seen: check the
    button route and cable; after repeated failure, this SeedHammer takes no seed and may
    still engrave public plates (retired)", if that is what the ruling says), or drop the
    clause from plan S4 and its fold row.

### Nit

- **R23-N1. Cosmetic leftovers from the fold.**
  - Step 1 cites two rulings in back-to-back parentheses: "(UI brainstorm ruling
    2026-10-05 03:40Z) (UI brainstorm ruling 2026-10-05 03:55Z)" (L431-432).
  - The check-sheet item at L963-965 has one over-long line ("version), with their check
    characters, written at provisioning and compared with the online app's copy").
  - L344-345 has a short rewrap fragment ("every code below hashes all 16" /
    "characters ...").
- **R23-N2. The Retired paragraph's list of condemned causes is incomplete** (L500-501:
  "a precheck fault, a state change between reads, a rogue key, an OTP mismatch or a
  substituted plate"). It omits (b), a pair that differs from the check sheet for the same
  CHIPID (L567), and a flash range the boot ROM refuses (L592). Both are condemned
  elsewhere. Add them, or say "any condemned row above".
- **R23-N3. "Use the release you provisioned with or a later one" assumes that pair
  records are cumulative across releases** (L570-572; §4.6.2 L814-820). Nothing says a
  later Sitting release carries every earlier release's pair records. If a release ever
  dropped one, "a later one" would also refuse. Add one clause to §4.6.2 "Later
  releases": a release carries every pair any earlier release recorded.
- **R23-N4. Plan §0 baseline row is stale again** (plan L39). It still says draft 22
  folds "R20, R21, and the UI brainstorm rulings of 03:07Z, 03:25Z and 03:40Z". It omits
  R22, the 03:55Z ruling and Brian's 03:40Z/03:41Z decisions, which the spec header
  (L82-87) and the plan header (L21-25) name.
- **R23-N5. Two small Coldcard-only wording points.**
  - §8 step 8 still "offers another signer model" on a refusal (L1539). With Coldcard
    only, say "another Coldcard model (Mk4, Mk5, Q)", or drop it.
  - §4.6.4's Q menu path omits its parent menu. Coldcard firmware `shared/flow.py`
    (master, L420-428) puts both labels under `AdvancedNormalMenu` ("Advanced/Tools"):
    `'Derive Seed B85' if not version.has_qwerty else 'Derive Seeds (BIP-85)'`. So the Q
    path is "Advanced/Tools > Derive Seeds (BIP-85)", not the bare item (L1168).

## External facts spot-checked

- **Coldcard BIP-85 menu**: confirmed. `shared/flow.py` (Coldcard/firmware master): "Derive
  Seed B85" on Mk and "Derive Seeds (BIP-85)" on the Q, both under Advanced/Tools (see
  R23-N5).
- **Coldcard Q reads a Standard SeedQR as words**: confirmed. `shared/decoders.py`
  `decode_secret`: an all-digit payload goes to `decode_seed_qr`, which reads 4-digit
  groups as BIP-39 indexes. No binary (Compact) SeedQR path exists in `decode_secret`,
  which supports L676 "the Coldcard Q cannot read Compact SeedQR".
- **Coldcard Q reads a public plate's QR as text**: `flow.py` has "Scan Any QR Code"
  gated on `version.has_qr` (Q only), and `decode_qr_result` has an `expect_text` path.
  This is consistent with L681-682.
- **Removing "Jade cannot sign tap leaves" leaves no Coldcard gap**: the Edge branch's
  `shared/descriptor.py` has a `Tapscript` class (leaf iteration and derivation), so
  Edge handles `tr()` miniscript leaves, consistent with offering `-tr` presets in
  Advanced.
- **Coldcard entropy advisory levels** (§4.6.3 item 1): match `releases/ChangeLog.md`
  master (5.6.0 Mk4/Mk5, 1.5.0Q, 4.2.0 Mk3, 6.6.0 Edge). The same changelog's current
  section (5.6.3 and 1.5.3Q, 2026-09-30) adds Codex32 import "raw master seeds as `ms1`".
  This is consistent with §4.6.3's "Never Import Codex32" premise. The spec's claim that
  these versions refuse a Refugium ms1 plate predates this review and was not re-verified
  here.
- **RP2350 OTP bit layout** (for R23-M3): pico-sdk `src/rp2350/hardware_regs/include/hardware/regs/otp_data.h`.

## Confirmed correct (no finding)

- R22-M1: L444-446 points step 1 to "Retired". L504-508 states the online-app exposure
  rule. This matches plan A9 L719-723 and S4 L890-893.
- R22-M2 / plan R9-N5: L353-358 now reads "OTP row values"; the pair is on the check sheet;
  the registry holds the seeds-taken flag. This matches plan A9.
- R22-M3: L338-343, with check characters over both and the pair stored in the registry;
  the holder report at L297-299; the check-sheet item at L963-965. This matches plan A7,
  A9 and A11.
- R22-M4: three Failures rows, each a fixed-menu pick (L563-573, L595-596). This matches
  plan A7 and S4.
- R22-M5:
  - CHIPID and pair are shown first, before any verdict (L403-407, L531-534, L543-545);
  - a different CHIPID gives no verdict (L566);
  - every engraver goes through Refugium provisioning, and the precheck accepts slot 1
    holding the fork key (L410-413);
  - this matches plan S4 and §3a.
- R22-M6, R22-M7, R22-N1 (except R23-N1's leftovers), R22-N3 (two agreeing reads,
  slot-1 key rows fixed, a new sealed unit, matching plan H0 and risk 9), R22-N4 (L814-815).
- Fixed and revision rows and their check points (retail value at the precheck,
  provisioned value at the image check) match plan §3a, S4 and erratum 7.
- Precheck order: fixed rows, then pair, then revision rows. A rogue key on an
  unrecorded pair is condemned.
- Coldcard-only cut: every location listed in the §15 row was checked and is gone or
  reworded. §4.6.3's device slots, resume and words-phase text read correctly with
  Coldcard temporary seeds. §14 item 5 no longer depends on Jade. Plan §1, §3a, A3a,
  risk 6 and §9 item 3 agree.
- Brian's 03:40Z decision appears in the spec (L364-367) and the plan (E4, §9 item 2).
  The wording is covered under R23-M1.
- The consent-now scope and the "consents entered" mark (§12 L1767-1780, §7) are
  unchanged by the diff.

## Findings list

- R23-M1 fork-key conditional cites §9 item 10 for the wrong question; slot-2 outcome and accepted keys unstated
- R23-M2 residual "CHIPID" where the typed entry/gate is now "CHIPID and pair" (step 6, holder order, §4.6.2 channels, §8.1, §8 step 3)
- R23-M3 "two kinds" leaves other BOOT_FLAGS0/BOOT_FLAGS1 bits and CRIT0 in neither class
- R23-M4 no-seeds shortcut drops the rogue key's "report the release" branch; where the custody question is asked is split
- R23-M5 plan S4 / R22-M6 fold cites an image-check "BOOTSEL not seen ... public plates only" row absent from the spec
- R23-N1 cosmetic leftovers (double ruling parentheses, long line, rewrap fragment)
- R23-N2 Retired paragraph's condemned list omits (b) and a refused flash range
- R23-N3 "or a later one" assumes cumulative pair records; unstated
- R23-N4 plan §0 baseline row stale (R22, 03:55Z, Brian 03:40Z/03:41Z)
- R23-N5 step 8 "another signer model"; Q BIP-85 path lacks "Advanced/Tools >"
