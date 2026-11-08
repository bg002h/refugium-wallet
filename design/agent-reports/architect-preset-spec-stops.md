architect preset-spec-stops: 2 answered; 1 prior rulings changed

# Architect: Preset multi-role spec, author STOP-1 and STOP-2

Brief: coordinator briefs/architect-preset-spec-stops.md. Tree: refugium-wallet
spec/preset-multi-role at fc2b86b (read-only); applied copy at
design/agent-reports/arch-preset-stops-final/. Probe files (scratch, untracked):
design/agent-reports/arch-preset-stops-scratch/. Rest of the spec not reviewed (r1 follows).

## STOP-1: an heir's card mode after Heir is unticked and ticked again

**Answer: (a), the row keeps the mode it had.** No fold beyond Appendix A (§PM-2 line,
§PM-13, one test row).

**Why.** Correctness is the same either way. Today the mode survives any role change in
both entries: the only writers of `heir_card` are `set_heir_card`
(crates/refugium-view/src/create/mod.rs:2012-2015, menu/people.rs:168-171), and
`set_role` (mod.rs:1928-1942) and `People::tick` (people.rs:101-121) never touch it.
The request sends a mode only for a row that holds Heir (mod.rs:2466-2478), and the
Preset summary before Mint names each heir's mode (mod.rs:3361-3375), so a kept mode
cannot reach a card unseen. Fewest steps then decides: memory minimize-user-work says
`prefer "block and let them undo" over "discard their work"`, and Brian made the same
call for an unticked card (D23-3 STOP 2, A′, "card kept"). (b) would cost a re-click
after every stray untick for no safety gain. Not a tie.

**Changes.** §PM-2's open line becomes the rule; §PM-13 records the why; test
`pm_untick_role_clears_its_set` also asserts the kept mode (Edits 2, 5, 9).

## STOP-2: the 18 group A S4 spec Minors

**Answer: (a), fold them here, now: ruled in full in Appendix A. 1 prior ruling
changed: s4-spec-r1-m6 moves to the S3 spec with s4-spec-r3-3.**

**Why fold, not move.** Architect s4-close Q1 gave the 18 lines to this spec
(coordinator agent-reports/architect-s4-close.md:13) and rejected both ways of moving
them: a separate S4 erratum round "one more review cycle, for Minors only", and a
phase-less owner (:17-18). Option (b), "the next S4 spec fold", names no phase: no
other open branch edits design/SPEC_w14s2_s4_create.md (`git diff --stat
9edc220...origin/spec/w14s2-s6 -- design/SPEC_w14s2_s4_create.md` prints nothing), and
this branch already edits it (L20-21, L1365). The author's reason, "none concerns
multi-role", is true but is no cost argument: r1 (Opus) reads this spec anyway, and six
of the fixes are small Create-menu code changes this phase's build takes with its own create_menu run. The prep pack
listed all 18 in scope (coordinator agent-reports/preset-multi-role-prep.md:41-59).
Writing the texts now, not "in a later round", lets r1 review them in the round it
already has.

**Rulings** (full text in §PM-13 of the applied copy; drafted texts go to the wording
review):
- A1 m1, r3-2, r4-6: Mint's refusal reads "at least 456 days" (S4 L687). The check is
  39,321,000 s = 455.104 days (run.rs:93; `python3`: 455.1041…), so "455" let a refused
  date satisfy the text. 456 is the smallest whole day count every refused date falls
  short of and every date meeting it passes. m1's first half was already folded
  (0a843e9, L368).
- A2 m2, r4-2: classic is disabled, with a drafted reason, on a refuge with no wait, Not
  before or decay wait; a chosen classic falls back to none when the last lock goes, as
  a disabled type pill does (S4 L284). mr refuses classic when `lock_units` is empty
  (mr rows.rs@93643997:467; has_lock = any lock id, walk.rs:98).
- A3 m4: stale. Both halves are decided (S4 L284, L352) and built (path.rs:397-403).
- A4 m5: the Blocks after Mint hint adds a drafted "may" sentence under 4,800 blocks.
  Run 2026-11-07, mr 93643997, S4 gate row runner, two-refuge request of row S4-M03e
  with after(324700+o): o = 4,319 gives "earliest epoch … (≥ 30 days): 1"; o = 4,320,
  4,321, 4,799, 4,800 give 0. So Mint counts 600 s blocks (30 d = 4,320), while `mr
  current` counts 540 s (current.rs@93643997:8-10, 4,800). The hint uses 4,800 and
  "may", which is true under both rules. The Date pill's case has no block bound: new
  FOLLOWUP `preset-s4-date-not-before-lead`.
- A5 m6 (ruling changed, s4-close Q1): the fix is W84's sentence, which choices-14 Q3
  gave the S3 spec (FOLLOWUPS s4-spec-r3-3). It moves there with r3-3. Status stays
  deferred-minor.
- A6 m7: SPEC_ui §8.3 L4827 and L4834 name Build my own's `shapes` and fifth consent
  `hot_cold_seed` (S4 L652-653). Spec text only: no test reads those lines (grep).
- A7 n1: "1 block (about …)", "1 day", "1 block after Mint" (S4 L405; path.rs:605-622).
- A8 n3: S4 L701's example reads refuge 0 / shape 0, as row S4-M01 (L771).
- A9 n4: emergency seats join "in seat order", which is what mod.rs:3089-3096 does.
- A10 n5: ratified, no change. From 2036-10-20 the Secondary heir Date range is empty
  (`python3`: 2036-10-20 + 457 d = 2038-01-20); Blocks after Mint still works.
- A11 n6: step 2 intro "…who will hold a key or be an executor…" (drafted).
- A12 r2-m3, r4-3: item 10 "remove people who hold a key at step 2 until it needs 16 or
  fewer", with the emergency clause only at n = 17 (one emergency seed, gate item 6).
  Item 13's "remove a person" gets the same "who holds a key" fix: the same defect.
- A13 r2-n2: superseded. S5 erratum S5-E6 replaces the whole help (S5 L186).
- A14 r3-5: ratified. A Creator whose only path is an Emergency key mints (probe P2),
  and S4 L646 already states the letters.

**Changes.** S4 spec 9 lines, SPEC_ui 2 lines, all edited within the line, so no line
moves. The Preset spec: §PM-0 scope, §PM-10 rows, §PM-11, §PM-12 item 7, §PM-13.
FOLLOWUPS: 17 closed, 1 re-owned, 2 new. Fold: Appendix A.

## Findings

- Minor (mr, cross-repo, for the controller to file in mr's FOLLOWUPS): `create`'s
  earliest receivable epoch counts a 30-day lead as 4,320 blocks, while `mr current`
  counts it as 4,800 (540 s). With o from 4,320 to 4,799, Mint hands out epoch 0 and
  `current` at the same tip would not (probe above). It fails toward a later epoch.
- Minor: `preset-s4-date-not-before-lead` (filed in Appendix A).
- Gate quirk, Nit: `scripts/s4-spec-gate.sh <file>` runs the rows of any file, which
  is handy for probes, but it reports a cite-less file as "failures 3" with no cites.

## Gate results on the applied copy
Copy: `git -C <worktree> archive fc2b86b | tar -x -C design/agent-reports/arch-preset-stops-final`
(the four edited files compared pristine with `cmp` before the apply). Run 2026-11-07, in the copy:
- `apply-architect-appendix.py --dry-run`: rc 0, "40 edits would apply, 0 prose"; real apply: rc 0, "40 edits applied".
- `bash scripts/preset-spec-gate.sh`: rc 0, "cites 67, walk texts 4, tests 17, mr rows 12, texts 6, failures 0"
  (the new cites ok, among them run.rs:93, mr rows.rs:467, mr current.rs:10, S4 :519/:623/:687,
  SPEC_ui :4827, coord architect-s4-close.md:13; the 7 new create_menu test rows ok).
- `bash scripts/preset-spec-gate.sh --self-test`: rc 0, all ten plants caught (cite, coordcite,
  walktext, walkblock, test, mrexit, mrkit, mrerr, wording, holder).
- `bash ci/code-docs-check.sh`: rc 0, "code-docs check: ok (243 code files, 412 docs files, 26 listed as code)".
- Also, since S4 lines changed: `scripts/s4-spec-gate.sh` rc 0 ("cites 26, W 16, U 12, mr rows 34,
  failures 0"); `scripts/s5-spec-gate.sh` rc 0 ("cites 25, W 10, U 5, mr rows 6, gui-cmds 6, cmd rows 11, failures 0").
- `grep -c STOP design/SPEC_preset_multi_role.md`: 0. S4 spec 1424 lines and SPEC_ui 7441 lines, before and after.
- Not run: cargo tests (no code changes; the 7 create_menu rows and pm_s4_classic_needs_lock are owed-to-build).

## Appendix A: ordered edits

### Edit 1: design/SPEC_preset_multi_role.md

Old:
~~~~text
and the Build my own entry are unchanged (presets frozen, W71). A row that holds one
~~~~

New:
~~~~text
and the Build my own entry are unchanged (presets frozen, W71), except the S4 spec Minors §PM-13 folds (architect s4-close Q1). A row that holds one
~~~~

### Edit 2: design/SPEC_preset_multi_role.md

Old:
~~~~text
- **An heir's card mode when Heir is unticked and ticked again:** STOP-1 (§PM-13).
~~~~

New:
~~~~text
- **An heir's card mode when Heir is unticked and ticked again:** the row keeps the mode it
  had; ticking Heir again does not reset it to Sealed (§PM-13). Only the mode's own control
  sets it (at crates/refugium-view/src/create/mod.rs:2012 "pub fn set_heir_card") (at crates/refugium-view/src/create/menu/people.rs:168 "pub fn set_heir_card"),
  and the summary before Mint names it (at crates/refugium-view/src/create/mod.rs:3365 "match r.heir_card {").
~~~~

### Edit 3: design/SPEC_preset_multi_role.md

Old:
~~~~text
  (at design/SPEC_w14s2_s5_seeds.md:354 "The preset entry, Guided's and Advanced's steps 1 to 3") and STOP-3's "the preset entry keeps today's letters"
~~~~

New:
~~~~text
  (at design/SPEC_w14s2_s5_seeds.md:354 "The preset entry, Guided's and Advanced's steps 1 to 3") and its letters ruling, "the preset entry keeps today's letters"
~~~~

### Edit 4: design/SPEC_preset_multi_role.md

Old:
~~~~text
| mr-gui create_round_behaviour::create_step4_summary_on_screen | §PM-6: item 4's text |
~~~~

New:
~~~~text
| mr-gui create_round_behaviour::create_step4_summary_on_screen | §PM-6: item 4's text |
| refugium-view create_menu::s4_secondary_date_mint_refusal | §PM-13 A1: Mint's refusal reads "at least 456 days" |
| refugium-view create_menu::s4_editor_field_refusals | §PM-13 A4: the Blocks after Mint hint gains its sentence under 4,800 blocks |
| refugium-view create_menu::s4_path_summaries | §PM-13 A7: gains a 1-block Not before ("1 block after Mint") |
| refugium-view create_menu::s4_shapes_file | §PM-13 A2: classic is set on a refuge that has a lock; a lock-less refuge's classic is disabled |
| refugium-view create_menu::slot_table_notice_legs | §PM-13 A2: each leg's refuge keeps a lock while classic is chosen |
| refugium-view create_menu::s4p_page_intros_and_statuses | §PM-13 A11: step 2's Build my own intro names executors |
| refugium-view create_menu::gate_limit_legs | §PM-13 A12: items 10 and 13 read "remove people who hold a key" / "a person who holds a key" |
~~~~

### Edit 5: design/SPEC_preset_multi_role.md

Old:
~~~~text
| pm_untick_role_clears_its_set | §PM-2: unticking Heir unticks G alone; the Heir seat then has no seed and its key field clears; Co-signer's M and its key stay; re-ticking Heir gives an empty set |
~~~~

New:
~~~~text
| pm_untick_role_clears_its_set | §PM-2: unticking Heir unticks G alone; the Heir seat then has no seed and its key field clears; Co-signer's M and its key stay; re-ticking Heir gives an empty set; an heir's card mode set to Open before the untick is Open after the re-tick (§PM-2) |
~~~~

### Edit 6: design/SPEC_preset_multi_role.md

Old:
~~~~text
| pm_kit_titles_and_notes | §PM-6: step 5 titles "Bob's kit (Co-signer)", "Bob's kit (Heir)", "Alice's kit"; opening one of Bob's notes opens no other |
~~~~

New:
~~~~text
| pm_kit_titles_and_notes | §PM-6: step 5 titles "Bob's kit (Co-signer)", "Bob's kit (Heir)", "Alice's kit"; opening one of Bob's notes opens no other |
| create_menu pm_s4_classic_needs_lock | §PM-13 A2: Build my own, Advanced: a refuge with no wait, Not before or decay wait shows classic disabled with A2's reason; adding a wait enables it; with classic chosen, removing the last lock makes the pill none and counts as a step 3 change |
~~~~

### Edit 7: design/SPEC_preset_multi_role.md

Old:
~~~~text
- `PT-6` step 2's instruction ("Tick their roles", as S4-3's).
~~~~

New:
~~~~text
- `PT-6` step 2's instruction ("Tick their roles", as S4-3's).
- The S4 texts §PM-13 drafts (A2's classic reason, A4's hint sentence, A11's step 2 intro,
  A12's items 10 and 13), and A1's "456 days". They have no PT id; the wording review
  reads them in design/SPEC_w14s2_s4_create.md.
~~~~

### Edit 8: design/SPEC_preset_multi_role.md

Old:
~~~~text
   `s4-mut-gui-focus-survivors`.
~~~~

New:
~~~~text
   `s4-mut-gui-focus-survivors`.
7. (`owed-to-build`, `preset-s4-minors-build`) the code for §PM-13 A1, A2, A4, A7, A11
   and A12 (run.rs's refusal text, the classic pill, the hint, the singular phrases, the
   step 2 intro, gate items 10 and 13), with §PM-10's create_menu rows. Closed by the
   build's GREEN commit.
~~~~

### Edit 9: design/SPEC_preset_multi_role.md

Old:
~~~~text
## PM-13 STOPs

- **STOP-1 (open): an heir's card mode after Heir is unticked and ticked again.** No
  binding source or spec text says. Options: (a) the row keeps the mode it had (today's
  code in both entries: `Row.heir_card` and `People`'s `heir_card` survive a role
  change); (b) the mode returns to Sealed, the default. Recommendation: (a), fewer
  re-clicks after a stray untick (memory minimize-user-work), and the mode line shows
  the kept mode before Mint. The build waits for the ruling on this point.
- **STOP-2 (open): the 18 group A S4 spec Minors.** Architect s4-close Q1 gave them to
  "the Preset multi-role phase's spec", but this spec's brief does not list them and
  several need product rulings (e.g. `s4-spec-r1-m4-pill-and-field-undecided`).
  Options: (a) fold them into this spec in a later round; (b) re-home them to the next
  S4 spec fold. Recommendation: (b), since none concerns multi-role. This file leaves
  their lines unchanged.
~~~~

New:
~~~~text
## PM-13 Rulings: the heir card mode, and the S4 spec Minors

Architect report design/agent-reports/architect-preset-spec-stops.md.

- **An heir's card mode after Heir is unticked and ticked again: kept** (§PM-2). The
  row keeps the mode it had; it does not return to Sealed. Why: today's code in both
  entries already keeps it, since only the mode's own control writes it (at crates/refugium-view/src/create/mod.rs:2012 "pub fn set_heir_card"),
  and the summary before Mint names each heir's mode (at crates/refugium-view/src/create/mod.rs:3365 "match r.heir_card {"),
  so a kept mode cannot reach a card unseen; a reset would cost a re-click after every
  stray untick (memory minimize-user-work).
- **The 18 group A S4 spec Minors are ruled here** (architect s4-close Q1, (at coord:coordinator/agent-reports/architect-s4-close.md@1c4df22b:13 "The 18 spec lines go to")).
  Their code is §PM-12 item 7; the drafted texts go to the wording review (§PM-11).
  - A1 (`s4-spec-r1-m1-same-utc-day`, `s4-spec-r3-2`, `s4-spec-r4-6`): Mint's refusal
    reads "456 days" (at design/SPEC_w14s2_s4_create.md:687 "its date must be at least 456 days after the current block's time").
    The check is 39,321,000 s, 455.104 days (at crates/refugium-view/src/create/run.rs:93 "SECONDARY_DATE_GAP: u64 = 39_321_000"):
    every refused date is under 456 days out, and every date 456 days out passes. m1's
    other half is already in the spec (at design/SPEC_w14s2_s4_create.md:368 "past any Mint on the same UTC day").
    The Date field's "at least 455 days after Mint" stays: Mint enforces it.
  - A2 (`s4-spec-r1-m2-classic-needs-lock`, `s4-spec-r4-2`): classic is disabled, with
    a reason, on a refuge with no lock (at design/SPEC_w14s2_s4_create.md:623 "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.").
    mr refuses classic without one (at mr:crates/mr-codec/src/rows.rs@93643997:467 "if lock_units(&walk.units).is_empty()").
    A chosen classic then becomes none, as a disabled type pill stops being chosen (at design/SPEC_w14s2_s4_create.md:284 "it is no longer chosen").
  - A3 (`s4-spec-r1-m4-pill-and-field-undecided`): stale; both halves are in the spec
    (S4-5's pill rule above and (at design/SPEC_w14s2_s4_create.md:352 "Choosing the other pill empties the field"))
    and in the code (at crates/refugium-view/src/create/menu/path.rs:402 "self.nb.clear();").
  - A4 (`s4-spec-r1-m5-not-before-low-blocks-hint`): under 4,800 blocks the Blocks after
    Mint hint adds a sentence (at design/SPEC_w14s2_s4_create.md:361 "the card may start this refuge at its next epoch").
    Mint's lead is 30 days (at design/SPEC_ui_refugium_wallet.md:4813 "`min_lead` 30"),
    which mr's `current` counts at 540 s a block, 4,800 blocks (at mr:crates/mr-codec/src/current.rs@93643997:10 "seconds exactly when v");
    Mint's create starts epoch 0 from 4,320 blocks (run 2026-11-07, mr 93643997; row
    (at design/SPEC_w14s2_s4_create.md:865 "mr's first receivable epoch is 1") at 4,319 and 4,320).
    "May" is true under both counts. The Date pill's case is filed
    (`preset-s4-date-not-before-lead`).
  - A5 (`s4-spec-r1-m6-epoch-move-no-warning`): moved to the S3 spec with
    `s4-spec-r3-3`, which owns W84's epoch move text; still deferred-minor.
  - A6 (`s4-spec-r1-m7-ui-spec-lists`): SPEC_ui §8.3 names Build my own's `shapes` and
    its fifth consent, `hot_cold_seed` (at design/SPEC_ui_refugium_wallet.md:4827 "Build my own sets `shapes`").
  - A7 (`s4-spec-r1-n1-singular-days-blocks`): at 1 the phrases are singular (at design/SPEC_w14s2_s4_create.md:405 "1 block after Mint").
  - A8 (`s4-spec-r1-n3-vault-refuge-number`): the example is refuge 0, shape 0, as row
    S4-M01 (at design/SPEC_w14s2_s4_create.md:701 "e.g. `refuge 0").
  - A9 (`s4-spec-r1-n4-who-is-who-join`): emergency seats join in seat order, as the code
    builds them (at design/SPEC_w14s2_s4_create.md:715 "for each emergency seat, in seat order,").
  - A10 (`s4-spec-r1-n5-secondary-heir-range-2038`): ratified, no change. From
    2036-10-20 a Secondary heir's Date range is empty; Blocks after Mint still works.
  - A11 (`s4-spec-r1-n6-step2-intro-executors`): step 2's intro names executors (at design/SPEC_w14s2_s4_create.md:106 "hold a key or be an executor").
  - A12 (`s4-spec-r2-m3-gate10-remedy`, `s4-spec-r4-3`): gate item 10 asks to remove
    people who hold a key until 16 or fewer seeds remain, and offers the emergency key
    remedy only at 17 (at design/SPEC_w14s2_s4_create.md:519 "until it needs 16 or fewer"); item 13 says
    a person who holds a key (at design/SPEC_w14s2_s4_create.md:523 "or remove a person who holds a key at step 2.").
  - A13 (`s4-spec-r2-n2-letter-help-wording`): superseded; S5 replaces the help (at design/SPEC_w14s2_s5_seeds.md:186 "replaces S4-7's (erratum S5-E6)").
  - A14 (`s4-spec-r3-5`): ratified, no change; the spec states the letters (at design/SPEC_w14s2_s4_create.md:646 "A person with no main seed seat lists only their emergency seed's letter").
~~~~

### Edit 10: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
- Step 2: "Add everyone who will hold a key, starting with yourself, and tick each one's
~~~~

New:
~~~~text
- Step 2: "Add everyone who will hold a key or be an executor, starting with yourself, and tick each one's
~~~~

### Edit 11: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
| Not before, Blocks after Mint | 1 to 525,600; 65,535 to 525,600 on a Secondary heir path (U9) | "Enter a whole number of blocks from 1 to 525,600."; Secondary heir: "Enter a whole number of blocks from 65,535 to 525,600: a secondary heir's date is at least 65,535 blocks after Mint." | "About <wait_text(o)> after Mint." |
~~~~

New:
~~~~text
| Not before, Blocks after Mint | 1 to 525,600; 65,535 to 525,600 on a Secondary heir path (U9) | "Enter a whole number of blocks from 1 to 525,600."; Secondary heir: "Enter a whole number of blocks from 65,535 to 525,600: a secondary heir's date is at least 65,535 blocks after Mint." | "About <wait_text(o)> after Mint."; under 4,800 blocks it adds "Under 4,800 blocks, the card may start this refuge at its next epoch, so this path may open 52,560 blocks later." (§PM-13 A4) |
~~~~

### Edit 12: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
after Mint" or "<YYYY-MM-DD> (UTC)".
~~~~

New:
~~~~text
after Mint" or "<YYYY-MM-DD> (UTC)". At 1 they read "1 block (about <wait_text(1)>)", "1 day" and "1 block after Mint" (§PM-13 A7).
~~~~

### Edit 13: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
    remove a person at step 2." with, when the Creator has an emergency key, ", or remove
~~~~

New:
~~~~text
    remove people who hold a key at step 2 until it needs 16 or fewer." with, when the Creator has an emergency key and n is 17, ", or remove
~~~~

### Edit 14: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
13. "This card needs <n> seats, and one card holds at most 32: put fewer people on one refuge's spending paths, or remove a person at step 2." (n is S4-8's seat count, over 32; mr refuses a 33rd seat with "@32 is out of range: a card holds at most 32 keys", rows S4-M22 and S4-M22b; erratum S4-E1, the architect's plan-r1 ruling on plan review r1 I-5. Why: without it a request that passes every other item asks for every key at step 4 and is then refused at Mint with a text whose remedy is at step 3)
~~~~

New:
~~~~text
13. "This card needs <n> seats, and one card holds at most 32: put fewer people on one refuge's spending paths, or remove a person who holds a key at step 2." (n is S4-8's seat count, over 32; mr refuses a 33rd seat with "@32 is out of range: a card holds at most 32 keys", rows S4-M22 and S4-M22b; erratum S4-E1, the architect's plan-r1 ruling on plan review r1 I-5. Why: without it a request that passes every other item asks for every key at step 4 and is then refused at Mint with a text whose remedy is at step 3)
~~~~

### Edit 15: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
  classic, and that block writes `slots classic`. Advanced to Guided sets every refuge's Slot table to none, a step 3 change when one was classic, as step 1's slot table becomes none (architect s4-build-choices-4 Q3). The switch is not made at step 3, so step 2's notices on the plane stay; the Slot table pill is made at step 3 and clears them (architect s4-build-choices-5 Q3).
~~~~

New:
~~~~text
  classic, and that block writes `slots classic`. On a refuge none of whose spending paths has a wait, a Not before or a decay wait, classic is disabled with the reason "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before.", as a disabled type pill is (S4-5); when classic is chosen and the refuge's last lock goes, the pill becomes none, a step 3 change. Why: mr refuses classic on a refuge with no lock (§PM-13 A2). Advanced to Guided sets every refuge's Slot table to none, a step 3 change when one was classic, as step 1's slot table becomes none (architect s4-build-choices-4 Q3). The switch is not made at step 3, so step 2's notices on the plane stay; the Slot table pill is made at step 3 and clears them (architect s4-build-choices-5 Q3).
~~~~

### Edit 16: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
its date must be at least 455 days after the current block's time. Pick a later date at
~~~~

New:
~~~~text
its date must be at least 456 days after the current block's time. Pick a later date at
~~~~

### Edit 17: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
1. The refuge's kit-notes line, verbatim, e.g. `refuge 1 "Vault" (shape 1, id …): 4
~~~~

New:
~~~~text
1. The refuge's kit-notes line, verbatim, e.g. `refuge 0 "Vault" (shape 0, id …): 4
~~~~

### Edit 18: design/SPEC_w14s2_s4_create.md

Old:
~~~~text
"In mr's lines: <token> is <row title>, …", one pair per person on a spending path of the card, in step 2's row order, joined by ", ", then for each emergency seat "; @<i> is <row title>'s emergency key". For the example's Vault: "In mr's lines: creator is Alice, heir1 is Bob, heir2 is Carol; @1 is Alice's emergency key." A seat of an emergency seed shows its holder's token, as mr prints it
~~~~

New:
~~~~text
"In mr's lines: <token> is <row title>, …", one pair per person on a spending path of the card, in step 2's row order, joined by ", ", then for each emergency seat, in seat order, "; @<i> is <row title>'s emergency key". For the example's Vault: "In mr's lines: creator is Alice, heir1 is Bob, heir2 is Carol; @1 is Alice's emergency key." A seat of an emergency seed shows its holder's token, as mr prints it
~~~~

### Edit 19: design/SPEC_ui_refugium_wallet.md

Old:
~~~~text
names all 73 of `CreateRequest`'s fields.
~~~~

New:
~~~~text
names all 73 of `CreateRequest`'s fields. Build my own sets `shapes` and offers `hot_cold_seed` as a fifth consent (design/SPEC_w14s2_s4_create.md S4-8).
~~~~

### Edit 20: design/SPEC_ui_refugium_wallet.md

Old:
~~~~text
below) [D24-E3]. This round offers exactly four: `same_seed` (one
~~~~

New:
~~~~text
below) [D24-E3]. This round offers exactly four (Build my own five, with `hot_cold_seed`): `same_seed` (one
~~~~

### Edit 21: design/FOLLOWUPS.md

Old:
~~~~text
- Owed: the drafted texts PT-1 to PT-6 (the disabled Co-signer reason, the disabled letter reason, the per-role set label, the per-role seeds item, the letter item in K2's form, step 2's instruction) go to the one wording review after all specs (memory wording-review-deferred), with the master list once it exists.
~~~~

New:
~~~~text
- Owed: the drafted texts PT-1 to PT-6 (the disabled Co-signer reason, the disabled letter reason, the per-role set label, the per-role seeds item, the letter item in K2's form, step 2's instruction), and the S4 texts §PM-13 drafts (A2, A4, A11, A12), go to the one wording review after all specs (memory wording-review-deferred), with the master list once it exists.
~~~~

### Edit 22: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-m1-same-utc-day

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-m1-same-utc-day

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A1: Mint's refusal reads at least 456 days; L368's same UTC day was folded in 0a843e9; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 23: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-m2-classic-needs-lock

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-m2-classic-needs-lock

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A2: classic is disabled, with its reason, on a refuge with no lock; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 24: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-m4-pill-and-field-undecided

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-m4-pill-and-field-undecided

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A3: both halves were already decided, S4 L284 and L352, and built)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 25: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-m5-not-before-low-blocks-hint

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-m5-not-before-low-blocks-hint

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A4: the hint's sentence under 4,800 blocks; code owed-to-build `preset-s4-minors-build`; the Date case is `preset-s4-date-not-before-lead`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 26: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-m6-epoch-move-no-warning

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-m6-epoch-move-no-warning

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: S3 spec (with s4-spec-r3-3, W84's epoch move text; design/agent-reports/architect-preset-spec-stops.md STOP-2)
~~~~

### Edit 27: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-m7-ui-spec-lists

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-m7-ui-spec-lists

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A6: SPEC_ui §8.3's field list and consent sentence name Build my own's)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 28: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-n1-singular-days-blocks

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-n1-singular-days-blocks

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A7: 1 block, 1 day, 1 block after Mint; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 29: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-n3-vault-refuge-number

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-n3-vault-refuge-number

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A8: S4 L701's example is refuge 0, as row S4-M01)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 30: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-n4-who-is-who-join

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-n4-who-is-who-join

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A9: in seat order, as the code builds it)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 31: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-n5-secondary-heir-range-2038

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-n5-secondary-heir-range-2038

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A10: ratified; Blocks after Mint stays open)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 32: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r1-n6-step2-intro-executors

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r1-n6-step2-intro-executors

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A11: the intro names executors; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 33: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r2-m3-gate10-remedy

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r2-m3-gate10-remedy

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A12: items 10 and 13 name people who hold a key; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 34: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r2-n2-letter-help-wording

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r2-n2-letter-help-wording

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A13: superseded by S5 erratum S5-E6, which replaces the help)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 35: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r3-2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r3-2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A1: Mint's refusal reads at least 456 days; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 36: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r3-5

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r3-5

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A14: ratified; S4 L646 states the request's letters)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 37: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r4-2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r4-2

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A2: classic is disabled, with its reason, on a refuge with no lock; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 38: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r4-3

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r4-3

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A12: items 10 and 13 name people who hold a key; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 39: design/FOLLOWUPS.md

Old:
~~~~text
## s4-spec-r4-6

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

New:
~~~~text
## s4-spec-r4-6

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: closed (design/SPEC_preset_multi_role.md §PM-13 A1: Mint's refusal reads at least 456 days; code owed-to-build `preset-s4-minors-build`)
- Owning phase: the Preset multi-role phase's spec (the next S4 spec fold; coordinator/agent-reports/architect-s4-close.md Q1)
~~~~

### Edit 40: design/FOLLOWUPS.md (append at end of file)

~~~~text

## preset-s4-minors-build

- Tier: Preset multi-role (refugium-view Create menu)
- Status: owed-to-build
- Owning phase: Preset multi-role build
- Source: design/SPEC_preset_multi_role.md §PM-12 item 7 (architect design/agent-reports/architect-preset-spec-stops.md STOP-2)
- Owed: the code for §PM-13 A1 (Mint's refusal "456 days", run.rs), A2 (the classic pill disabled with its reason on a lock-less refuge; a chosen classic becomes none when the last lock goes), A4 (the Blocks after Mint hint's sentence under 4,800 blocks), A7 (the singular phrases at 1), A11 (step 2's Build my own intro) and A12 (gate items 10 and 13), with §PM-10's create_menu rows and test `pm_s4_classic_needs_lock`. Closed by the build's GREEN commit.

## preset-s4-date-not-before-lead

- Tier: S4 spec (`design/SPEC_w14s2_s4_create.md`)
- Status: deferred-minor
- Owning phase: Preset multi-role build
- Source: architect design/agent-reports/architect-preset-spec-stops.md (STOP-2, A4)
- Owed: a Date Not before within 30 days of Mint can make Mint start the refuge at its next epoch (as a Blocks after Mint under 4,800 blocks can, §PM-13 A4), but the Date pill's hint says nothing. The bound is a time, not a block count, and depends on the tip's time at Mint; decide whether the Date hint gains a sentence like A4's ("Under 30 days after Mint, …") and draft it for the wording review. No wrong card: Mint still mints a card whose kit notes print the epoch; the holder is only not told before Mint.
~~~~

## Essential files
- design/SPEC_preset_multi_role.md §PM-2 (line 158), §PM-10, §PM-11, §PM-12, §PM-13
  (applied copy).
- design/SPEC_w14s2_s4_create.md:106, 361, 405, 518-523, 623, 687, 701, 715.
- design/SPEC_ui_refugium_wallet.md:4826-4827, 4833-4834.
- design/FOLLOWUPS.md: the 18 s4-spec entries (1626-2010), preset-wording-review, the two new entries.
- crates/refugium-view/src/create/mod.rs:1928-1942, 2012-2015, 2454-2478, 3361-3375.
- coordinator agent-reports/architect-s4-close.md:12-19.

Counts: Critical 0, Important 0, Minor 2, Nit 1; 2 answered; 1 prior ruling changed (s4-close Q1, m6 only).
