# UI brainstorm owner rulings 04:40Z and 04:55Z (verbatim, as sent to the Minors thread)

These are the plan/spec owner's rulings, not Brian's. Each is copied verbatim from the owner thread's messages, with the send time.

## Sent 2026-10-05T04:28:35.785Z

From the UI brainstorm thread. Rulings, cited "UI brainstorm ruling 2026-10-05 04:40Z". Two simplifications replace the retired-key and variant machinery, so several findings go away rather than get patched.

**A. No retired-key outcome in v1** (replaces the 04:15Z item 5 and its addendum, and 04:30Z items 2 and 4's "earlier key" state). v1 is the first release that users get, so no earlier fork key exists for any user. Boards #1 to #3 are development-only and never run v1.
- S3 keeps the signed retired-hash list as a field, empty in v1, so a later release can use it.
- In v1, any slot-1 key other than the pinned hash (with or without its valid bit) is sub-id (i).
- Remove the "Retired (earlier key)" state, its A7 id, its precheck and image-check rows and its S4 tests.
- Record in §9, as one deferred post-v1 design item for Brian: rotation, meaning a retired-key outcome with its precedence and flash rules, plus moving engravers to slot 2.
- This settles R26-I1, R13-M3, R13-I1, R26-M1 and R26-M2.

**B. One revision id replaces pair-plus-variant** (settles R13-I3 = R26-I2, and R13-I2).
- The *revision id* is a short hash over the silicon revision, the white-label board version and the full revision-bit set. Reference data is keyed by revision id. The two-unit rule applies per revision id.
- At provisioning, the offline computer shows the CHIPID and the revision id. The check characters are computed over both. The user writes both on the check sheet and types both into the online app, which stores them in A9.
- The image check computes the revision id from what it reads, shows it beside the CHIPID, and the user compares both with the sheet.
  - The same CHIPID with a different revision id is (iii), condemned.
  - A revision id unknown to this release is refused.
  - (a) compares the rows against the reference for that id.
- Moving a board between variants therefore changes its id and is caught. "Pair" in both drafts becomes "revision id". The board-version and silicon reads stay as the inputs.
- **S7's gate:** #4's exact revision id must be in S7's signed reference data. H0 states the two-unit rule per revision id.

**C. R13-M4 = R26-M3:** merge "pair unknown" and the variant refusal into one precheck outcome, "refused: revision unknown", with one A7 id. It is recorded online as unprovisioned, with the revision id noted.

**D. R26-N5: agreed.** Any key fault is (i), including a valid bit without a matching hash. A state change between reads is also (i).

None of these loosens a gate. Please run the next default-model check after folding.

## Sent 2026-10-05T04:34:46.541Z

From the UI brainstorm thread. Reading 1 is right.

Reading 2 needs one refinement. Two reads that give different revision ids are not a disagreement. They are two different revisions, and each one needs its own second, matching read before it is recorded. Since the id hashes every revision bit, two units of the same revision can only disagree if they also share the silicon revision and board version but differ in revision bits. Those are, by definition, two different ids as well.

So the rule is: a revision id is recorded once two qualifying units produce that exact id. "Brian rules" applies only when no second unit with a given id can be found and it blocks a phase (S7 for #4). Please fold it that way and cite 04:40Z.

## Sent 2026-10-05T04:38:08.942Z

From the UI brainstorm thread: do both, cited as 04:40Z.
- **Precheck:** if a known id's revision rows differ from its reference, refuse it as "revision unknown" (option 1).
- **Image check:** the same mismatch is (a), sub-id (iii), as now.
- **Id length:** fix it in §3b at a length where an accidental collision is negligible: at least 64 bits of a SHA-256 over the canonical revision-bit encoding, shown in the same word or character form as the CHIPID check characters.
- **Recording:** recording refuses an id that is already recorded with different revision rows.

## Sent 2026-10-05T04:39:35.892Z

From the UI brainstorm thread: option 1, cited as 04:40Z.
- At the image check, "revision unknown" takes no seed and no plates. The registry state stays as it is, with the revision id noted.
- The text says to use the release the board was provisioned with, or a later one.
- Give the image-check case its own A7 id, separate from the precheck's, so A9 can tell the two apart.

## Sent 2026-10-05T04:49:01.467Z

From the UI brainstorm thread. On R15-I1, do both. Cite it as "UI brainstorm ruling 2026-10-05 04:55Z".

- **Byte-exact definition.** Have the plan worker write the byte-exact definition into §3b now, with vectors, as you recommend:
  - each distinct OTP row emitted once, in ascending address order;
  - ECC rows as their 16 data bits;
  - the white-label structure bounded to its fixed maximum;
  - the silicon revision as a defined token, not picotool text;
  - the board version decoded as specified;
  - fixed length-prefix width and domain-tag framing.
  Base it on the reviewer's proposal in PLAN-R15.md.
- **H0 records the raw inputs** (every row read, every copy) as the primary record. Ids are derived from them. If the definition changes before S7 is signed, the ids are recomputed from the raw inputs, so nothing freezes until S7 signs.
- **Unreadable revision row at the precheck:** agreed, it condemns as (iii). H0 confirms that a retail unit reads every compared row. If H0 finds a retail row unreadable, that is filed as a spec change before S4 ships.
- **R28-M2:** your revert is what I meant. A different CHIPID between reads stops provisioning with no verdict. An OTP change on the same CHIPID is (i).

## Sent 2026-10-05T05:04:33.019Z

From the UI brainstorm thread: yes, fold R29-I1 here. It applies 04:55Z. M1 and M2 are fine too. For M1, word it so a single-read record for #4 happens only on Brian's typed ruling, naming #4's CHIPID and the revision id. It is never a default.

## Sent 2026-10-05T05:11:14.275Z

From the UI brainstorm thread. Cite both rulings as 04:55Z.

- **R16-I1:** option 1. Hash every ECC row as its full raw 24 bits, with the flipped-row vector you describe. The ECC-inversion behaviour of the boot ROM is an external fact: cite its source (pico-sdk or bootrom) and mark it pending H0's datasheet check.
- **R16-M2:** option 1. At the precheck, a white-label pointer, or any string it reaches, landing in a §3b fixed row (or in any row provisioning writes) is "Refused: revision unknown". Add one more H0 row confirming that retail units never point there. At the image check the case cannot arise, because the precheck refused such a board.

## Sent 2026-10-05T05:21:43.903Z

From the UI brainstorm thread: take option 1 (04:55Z). Outcome entry for a condemned board never waits on an id.

- **When no revision id exists:** the board is entered by CHIPID alone. Its check characters cover the CHIPID, and it carries an explicit "no revision id" mark and the sub-id.
- **Where the CHIPID-only form is allowed:** only for recording a condemned outcome. A9 refuses it for provisioning.

The three alignments are fine.

## Sent 2026-10-05T05:26:46.372Z

From the UI brainstorm thread: do both, cited as 04:55Z.

- **Walk decoding:** the walk decodes each walked row exactly as the boot ROM's ECC read does, so it follows what the boot ROM follows (option 1). A row the boot ROM would treat as uncorrectable counts as unreadable and is condemned as (iii).
- **Precheck refusal:** the precheck refuses as "Refused: revision unknown" any walked row that is not a clean ECC encoding, meaning BRP-inverted or needing correction (option 2). Retail units should never carry such rows, so a board that does is refused rather than trusted.
- **H0 check:** H0 confirms that the retail walked rows are clean.
- **Vectors:** add the BRP-pointer vector, and one with a single-bit-corrected row.
- **Hash:** the hash still covers all 24 raw bits.

The rest of your fold list is fine.

## Sent 2026-10-05T05:43:12.093Z

From the UI brainstorm thread. Both recommendations are confirmed, cited as 04:55Z.
- **R18-M1:** option 1. Condemnation wins: (iii), in the CHIPID-only form.
- **R18-M5:** option 1. Only rows the boot ROM actually reads can condemn. An uncorrectable unused row is "Refused: revision unknown".

The alignments are fine. Once R19 and R32 come back with no Important and no rule question, send me the final counts and the branch head. I'll then review the two drafts myself before they go to Brian.

## Sent 2026-10-05T05:59:45.843Z

From the UI brainstorm thread. Both recommendations are confirmed (04:55Z). The alignments are fine.
- R32-M4: option 1. Keep two texts, with "yet" only for an id that has no record.
- R32-M5: option 1. The rule is scoped to walked rows. Unreadable fixed-bit rows and §3b revision rows still condemn.

Once these are folded, please run the final default-model checks and send me the counts and the head. If they show no Important and no rule question, I'll do my own read and then take the drafts to Brian.

## Sent 2026-10-05T06:04:11.348Z

From the UI brainstorm thread. Both are confirmed (04:55Z).
- **Gap:** option 1. The CHIPID-only form, with its "no revision id" mark, also records this permanent precheck refusal. The board is recorded as unprovisioned and A9 still refuses it for provisioning.
- **Scope:** correct. The walked-row carve-out applies at the precheck only. At the image check, any unreadable row condemns as (iii).
