# UI spec fold check R24 (re-check of draft 22, 529fc08)

Tally: 0C/1I/4M/6N

Reviewer: independent adversarial fold check. Scope: `git diff 20c7716 529fc08 --
design/SPEC_ui_refugium_wallet.md`. That diff folds R23 (`UI-R23-fold-check.md`), Brian's
decision card of 2026-10-05 03:51Z (new SeedHammers for v1; slot 1 holds the one fork
release key hash the Sitting release pins; #1 to #3 stay development boards) and the UI
brainstorm ruling of 2026-10-05 04:00Z (read from the scratchpad copy `ruling-0400.md`,
items 1 to 8). I read the diff against the whole spec and against plan draft 8
(`IMPLEMENTATION_PLAN_mr_gui_v1.md` §3a, §3b, H0, E3b, E4a, A7, A9, S3, S4, §10 R10).
Line numbers are the spec at 529fc08 unless marked "plan".

## Answer

Most folds are faithful and land where §15 says they do:
- §4.3 Coldcard models and H0. The bullet (L250-256) lists Mk4, Mk5 and Q. Each must
  be confirmed by H0 on the EDGE floor that §4.6.3 states, and a model H0 cannot
  confirm is removed. This matches ruling item 7, plan §3a's signer row and H0.
- §4.4 "BOOTSEL not seen" at the image check (L590-592) has the ruling's text: no seed
  and no plates.
- §4.4 "pair unknown to this release" is refused and has its own pick (L587-589).
- (a) and (b) are one row with one pick (L614-629). This matches ruling item 5 and plan
  A7/S4.
- The custody instruction is shown offline. The online exposure question is asked only
  when seeds were taken. The rogue-key image-suspect follow-up appears in both places
  (L516-526, L616-627). This matches ruling item 6, plan A9 and S4.
- §4.6.2 pair records are append-only (L838-841). This matches ruling item 8 and plan S3.
- §4.6.4's BIP-85 paths are verified (see External facts).
- "CHIPID and pair" now appears in the holder guide (L310), provisioning step 6
  (L476-477), Channels (L1022-1024), §8 step 3, §8.1 (L1575), §8.2 (L1630) and §10.1
  (L1690-1692).
- §8 step 8 now says "another Coldcard model".
- The header tally for R23 (5 M / 5 N) matches the R23 report.
- The 03:51Z decision is folded in: no `846aa289…` and no conditional remain in the
  spec, and #1 to #3 are development boards at L423 and L469.
- Earlier rules are intact: two agreeing reference reads, an unrecorded pair not
  provisioned at the precheck, the 16 MB range rule, `DEBUG_DISABLE`, the custody rule,
  and the provisioning-side "BOOTSEL not seen".

Five points need attention:
- **One Important:** the single OTP-mismatch pick cannot tell the online app whether
  the mismatch was a rogue key. The online app's handling of a rogue key depends on
  exactly that.
- **One broken reference:** the bit table is cited as plan §3a; it is §3b.
- **A sourcing disagreement with the plan:** the spec takes the bit table from the
  RP2350 datasheet; the plan takes it from the pico-sdk header.
- **A resume gap in the new prefix rule:** most accepted prefix states have no stated
  way to continue provisioning.
- **A plan-side wording conflict:** plan S4 says a foreign slot-1 hash is "refused";
  the spec and the ruling say it is condemned.

## Findings

### Important

- **R24-I1. The one OTP-mismatch pick does not carry "rogue key", but the online app
  must act on it** (§4.4 L516-526 and L614-629; plan A7 L736-746, A9 L774-791, S4
  L1000-1004).
  - Ruling 5 (no new mismatch row) gives the OTP-mismatch row one pick. The spec says
    "One row and one pick" (L616). A7 says "S4 shows the id, A9 maps the pick the user
    types back to exposure".
  - The same row gives two different online outcomes:
    - **Rogue key** (a key hash in slot 2 or 3, or a valid bit outside the expected
      state). It "decides exposure by itself": every seed since provisioning is
      exposed. The online app must also show the image-suspect follow-up "when it
      records the outcome" (L619-627, ruling 6).
    - **Any other OTP difference.** "The online app's exposure question decides", with
      exposure counted from the last passing check on (L627-629).
  - The online app learns of the outcome only from the pick, so it cannot tell which
    case it has:
    - It cannot know whether to show the image-suspect follow-up, unless that follow-up
      is shown for every OTP-mismatch pick. Ruling 6 can be read that way ("always
      appears online too"), but the spec's L626-627 ties it to the rogue key.
    - It cannot know whether to skip the exposure question.
    - It cannot know which exposure window to apply.
  - The "Retired" paragraph (L521-526) makes this worse: it asks the exposure question
    for **every** condemned CHIPID that has taken seeds. So for a real rogue key, the
    user may be asked the custody question. Answering "No" would mark the seeds of
    sessions since the last passing check as safe, although the rogue-key rule says
    every seed since provisioning is exposed. This is a fund-safety gap, not wording.
  - The same question applies to the flash-mismatch row's "unknown image ... treated as
    a rogue key" (L606-608). The custody question is asked there offline, and the online
    app may ask it again.
  - Fixing this needs a ruling, since ruling 5 forbids a new mismatch row. Options:
    1. A sub-pick (a second id) under the one row for "key outside the expected state".
    2. The online app treats every OTP-mismatch pick as a rogue key: no exposure
       question, every seed since provisioning exposed, and the image-suspect
       follow-up shown.
    3. The offline row's code encodes the case.
  - Plan A7/A9 should state the same choice.

### Minor

- **R24-M1. The spec cites the bit table as plan §3a; it is plan §3b** (§4.4 L368: "The
  bit table lives in the plan's §3a"; plan L215 "### 3b. OTP bit classes").
  - Plan §3a holds only the page-lock values, the erase range and the white-label row.
    That row itself points to "§3b" for the classes.
  - §15's R23-M3 row (L2021) says "the bit table is plan §3a" too. Change both to §3b.
  - The spec's other §3a citations do resolve to §3a rows: step 2's erase and top
    sector (L465), and the top sector in the image check's flash map.

- **R24-M2. The spec and the plan disagree on where the bit table comes from**
  (§4.4 L368-369 "taken from the RP2350 datasheet's OTP section"; plan §3b L220-228 and
  §10 R10-M3 L1738).
  - Ruling item 2 (scratchpad copy) says: "Derive the bit lists from the RP2350
    datasheet's OTP register section (authoritative text, not the draft) and cite the
    section".
  - Plan §3b instead takes the bit lists from pico-sdk `otp_data.h` (master 079c6f3).
    It calls that header "the authoritative source for bit positions in this plan" and
    defers the datasheet comparison to H0 "before S4 ships". It cites a "UI brainstorm
    ruling 2026-10-05 04:00Z, sourcing note".
  - No sourcing note is in the ruling text I was given, and no other scratchpad file
    mentions one. As written:
    - The spec claims a datasheet derivation the plan has not done, with no datasheet
      section cited.
    - The plan claims a ruling note this review cannot verify.
  - Fix: either record the sourcing note (its time and text) in both documents and
    reword the spec to "from pico-sdk `otp_data.h`, checked by H0 against the
    datasheet's OTP register section before S4 ships", or fetch the datasheet section
    and cite it in §3b as the ruling asks.
  - The header is generated from the same register description, and R23 verified bit
    names against it, so the facts are probably right. This is a provenance and
    consistency finding.

- **R24-M3. The interrupted-run prefix rule accepts states that provisioning cannot
  continue from, and the spec does not fully define the "fixed order"** (§4.4 step 1
  L450-454, step 3 L463-468, step 5 L478-480; plan S4 L950-956, Done-when L1060-1062).
  - Ruling item 3 accepts "any prefix of the provisioning writes in their fixed order".
    The spec's steps give a continuation for only two states:
    - slot 1 empty;
    - slot 1 holding the pinned hash with its valid bit clear (step 3's second branch).
  - The rule also accepts these prefixes, and no step says what provisioning does with
    them:
    - slot 1's hash rows partly written (OTP rows are written one at a time; step 3's
      "if slot 1 is empty" does not apply);
    - slot 1's valid bit set but `DISABLE_OTP_BOOT` unwritten or in only some of its
      three copies;
    - Advanced `KEY_INVALID` partly written;
    - page locks partly written;
    - the complete sequence, which is a fully provisioned board, possibly one that has
      taken seeds. The spec does not say whether that board may be re-provisioned.
  - Plan S4's write order is: slot-1 key rows, the valid bit, `DISABLE_OTP_BOOT`,
    Advanced `KEY_INVALID` 0xC, then page locks. The spec's provisioning steps 1 to 6
    never write the page locks, although the provisioned value names them (L381-383).
    So the "fixed order" the spec relies on is defined only in the plan.
  - Plan S4 says only "an interrupted run re-runs".
  - Fix: list the write sequence once in the spec, matching the plan's order and with
    the page-lock write as a step. State that each step skips writes already present
    after reading them back. Say whether the full sequence (an already provisioned
    board) counts as an accepted prefix.

- **R24-M4 (plan-side). Plan S4's Done-when says a foreign slot-1 hash is "refused"; the
  spec and the ruling condemn it** (plan L1050-1052).
  - Plan text: "a board whose slot 1 holds a hash other than the one the release pins
    refused (at the precheck and at the image check; Brian, decision card 2026-10-05
    03:51Z)".
  - At the precheck, the spec (L446-454) and ruling item 3 accept only the retail state
    (slot 1 empty) or a prefix of writes of the pinned hash. "Anything else condemns the
    engraver."
  - At the image check, a fixed row that differs is mismatch (a): condemned (L614-617).
  - "Refused" is the spec's term for the not-condemned outcome of an unknown pair, so the
    plan's word changes the verdict. This matters most for #1 to #3 (`846aa289…`) if
    they meet a v1 release.
  - Fix: change the plan's word to "condemned", or have Brian rule that a different
    pinned key is a distinct, not-condemned refusal. In that case the spec needs the row
    and the precheck needs an exception.

### Nits

- **R24-N1.** The image-check Failures list has a whitespace-only line where the
  separate (b) row was removed (L585, "    "). In Markdown this splits the list or makes
  it loose. Delete the line.
- **R24-N2.** In §4.6.2 "Later releases" (L836-841), the append-only sentence was placed
  inside the parenthesised list of what a later release carries, after a semicolon. The
  list's last item, ", an heir's recovery decades on)", now dangles after that clause.
  Move the append-only sentence out of the parentheses.
- **R24-N3.**
  - §15's 03:51Z row (L2011) describes step 1 as "slot 1 empty, or the pinned hash with
    its valid bit clear". Step 1's retail list (L446-447) says "slot 1 is empty or holds
    the pinned fork release key hash", with nothing about its valid bit.
  - Now that the prefix rule exists, "or holds the pinned hash" in the *retail* list
    blurs retail with prefix: a retail unit never holds the fork hash.
  - Fix: retail is "slot 1 empty", and the pinned hash is covered by the prefix
    sentence.
- **R24-N4.** R23-N1's rewrap left fragments and over-width lines:
  - Channels: "over" alone on L1025.
  - §10.1: "**A" broken from "bad image" at L1691-1692.
  - §8.1 at L1575 and §8.2 at L1630 are over width after the "and pair" insertions.
- **R24-N5.** §8 step 8 (L1566) "offers another Coldcard model (Mk4, Mk5, Q)". The list
  includes the model that just refused. Say "another of the v1 Coldcard models", or
  name only the others.
- **R24-N6.** A leftover from R23-M5:
  - §8 step 6's failure table still lists "SeedHammer not seen in BOOTSEL" with no next
    action (L1564), although the table promises one for each row.
  - It should point to the image check's new row ("check the button route and cable;
    if it keeps failing, use another provisioned SeedHammer"), or to its own wording
    for a payload cycle.

## Agreement with plan draft 8

- **S3:** carries the one pinned fork key hash in each release's signed data, and
  append-only pair records with a superset test (L894-913). This matches ruling items
  1 and 8 and spec L377-379 and L838-841.
- **S4:**
  - The prefix rule and its Done-when (one interrupted prefix accepted, one
    out-of-order state condemned) match ruling 3. See R24-M3 for what the spec omits.
  - The image-check "BOOTSEL not seen" row matches ruling 4.
  - (a) and (b) in one row, with "pair unknown" having its own id, matches ruling 5.
  - The offline and online halves match ruling 6.
  - Conflict: the "refused" wording (R24-M4).
- **H0:** reads `CRIT0`, `CRIT1`, all three copies of `BOOT_FLAGS0` and `BOOT_FLAGS1`,
  and boot keys 0 to 3, which matches ruling 2. It covers every Coldcard model v1 lists
  on the EDGE floor, which matches ruling 7. #4's first use is a read-only reference
  read, which matches the 03:51Z decision.
- **A7 / A9:** these match ruling 5 and 6 as written, and carry R24-I1's gap.
- **E4a / E3b:** #1 to #3 carry `846aa289…`, stay development boards and never run a v1
  release; new units, #4 first, take the new key. This matches spec L423 and L469.

## External facts spot-checked

- **Coldcard BIP-85 menu:** confirmed. `raw.githubusercontent.com/Coldcard/firmware/master/shared/flow.py`:
  - L420 `AdvancedNormalMenu = [`
  - L428 `MenuItem('Derive Seed B85' if not version.has_qwerty else 'Derive Seeds (BIP-85)', ...`
  - L503 `MenuItem('Advanced/Tools', menu=AdvancedNormalMenu, shortcut='t')`

  So the paths are "Advanced/Tools > Derive Seed B85" on Mk4 and Mk5 (no qwerty) and
  "Advanced/Tools > Derive Seeds (BIP-85)" on the Q. §4.6.4 L1194-1195 is correct.
- **Coldcard firmware floors:** confirmed. The master `releases/ChangeLog.md` "July 2026
  Security Advisory" says master seeds can be trusted only from releases after:
  - 5.6.0 (Mk4, MK5)
  - 1.5.0Q (Q1)
  - 4.2.0 (Mk3)
  - 6.6.0 (Edge Mk/Q)

  This matches §4.6.3 item 1 (L1046-1052). The latest non-Edge releases listed are
  5.6.3 and 1.5.3Q (2026-09-30), so the floors 5.6.1 and 1.5.1Q exist as released
  lines.
- **The Edge 6.6.1X and 6.6.1QX releases themselves:** not verifiable from the repo.
  The `edge` branch's changelogs stop at 6.2.2X and 5.2.x, and master's ChangeLog does
  not list Edge releases. The spec marks those levels *default*, and ruling item 7
  records that a Mk5 on EDGE 6.6.1X already passed M15's Q4. No finding.

## Confirmed correct (no finding)

- Header L83-95: R23 tally, 03:51Z replacing 03:40Z, and the 04:00Z topics.
- §4.4 fixed rows:
  - slot 1 holds the pinned hash, recorded in the inventory;
  - each release pins exactly one key, and no release accepts two (03:51Z);
  - an unclassified bit is fail-closed at its retail value (ruling 2).
- §4.4 "Retired" now names (b) and a refused flash range among the condemned causes
  (R23-N2).
- Step 1 cites "UI brainstorm rulings 2026-10-05 03:40Z and 03:55Z" once (R23-N1).
- The "BOOTSEL not seen" row in provisioning is unchanged (03:55Z).
- §15 table: one row each for every R23 finding, the 03:51Z decision and the 04:00Z
  items 3 and 7. The superseded E4 row is marked superseded.

## Findings list

- R24-I1 one OTP-mismatch pick cannot carry "rogue key"; the online app cannot pick
  exposure-by-itself vs the exposure question, the exposure window, or the image-suspect
  follow-up; "No" can clear rogue-key-exposed seeds
- R24-M1 spec cites the bit table as plan §3a; it is §3b (L368 and §15 L2021)
- R24-M2 bit-table source: spec says datasheet (per ruling 2); plan §3b uses the pico-sdk
  header under a "sourcing note" not in the ruling text supplied
- R24-M3 prefix rule accepts states with no stated continuation (partial hash rows,
  valid bit set, partial `DISABLE_OTP_BOOT`, page locks, full sequence); page-lock writes
  missing from the spec's step order
- R24-M4 (plan-side) S4 Done-when "refused" for a foreign slot-1 hash vs spec and ruling
  "condemned"
- R24-N1 whitespace-only line in the image-check Failures list (L585)
- R24-N2 append-only sentence inside the "Later releases" parenthesis leaves "an heir's
  recovery" dangling
- R24-N3 step 1 retail list says "empty or holds the pinned hash"; §15 row says "valid bit
  clear"; retail vs prefix blurred
- R24-N4 rewrap fragments and over-width lines (L1025, L1691-1692, L1575, L1630)
- R24-N5 §8 step 8 offers the refusing model among "another Coldcard model"
- R24-N6 §8 step 6 "SeedHammer not seen in BOOTSEL" still has no next action
