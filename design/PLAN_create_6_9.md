# PLAN: Create steps 6 to 9, the ready note, the first-open explainer and the hover definitions (mr-gui)

Status: plan draft 1, 2026-11-21. Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch `plan/create-6-9`, stacked on
`spec/create-6-9` (rw#165, FINAL spec, checked against its head e8042f3, after three review rounds). Spec: `design/SPEC_create_6_9.md` (C9-1 to
C9-22). Gate: `scripts/plan-gate-create-6-9.sh` (what it checks and does not: its header and "Gates" below).
Coverage map: `design/plan-create-6-9-coverage.tsv`. Slim plan: no code blocks; every expected output is the spec's.

Rulings (settled, not reopened): C:agent-reports/architect-create-6-9.md, -r1.md, -r2.md and the final review
C:agent-reports/review-create-6-9-r3.md (its I-1 to I-3 are folded in the spec at adb0b4d and owed to the build, see
"Owed to the build"). No ruling contradicts spec text: no spec erratum in this plan.

TRACE rows: the Rule cell of C9-17 and the plan legs given below ("plan leg:") are binding. The RED commit that writes
or changes a TRACE row's test appends its legs to the row's Rule cell in `design/SPEC_create_6_9.md` (the Quote cell, i.e.
the Section cell, unchanged) so the Rule cell stays the row's whole expected output.

## Phases and order

Five phases, each a run of commits (RED, then GREEN) on one build branch, each GREEN green under the full gate.

| Phase | Spec | What | Pin | Class |
|---|---|---|---|---|
| A | C9-3, C9-20 item 1 | rails, numbering, action bars, the end note and closing line leave, to-do text | none | not funds |
| B | C9-4, C9-5, C9-20 items 2 and 6 | step 6 Engrave, step 7 Closing sitting, the step record kind | none | funds (a plate missed) |
| C | C9-6, C9-20 items 3 and 7 | step 8 Register signers, live lock, e and the tip, the registration file | mr pin moves FIRST (C1) | funds |
| D | C9-7, C9-8, C9-20 items 4 and 8 | step 9 First address, the ready note, the finish run, Receive waits | none | funds (the deposit path) |
| E | C9-9 to C9-11, C9-20 item 5 | the explainer, hover definitions, Settings, `app-settings`, journeys | none | not funds |

**C1 is the first step of phase C and nothing else comes before it.** `api::member_policy` is delivered by the mr work
item `mr-api-member-policy` (its own spec, build and review in mnemonic-refugium; C9-20 item 7). C1 moves the mr-codec
`rev` in the workspace `Cargo.toml` (the line that pins mnemonic-refugium) to the merge of the mnemonic-refugium BUILD PR
of `mr-api-member-policy` (not the spec PR mr#217), copied from `gh pr view` on the day C1 runs, never typed from memory,
confirmed by `git -C <mr checkout> grep -n 'pub fn member_policy' <rev> -- crates/mr-codec/src/api.rs`; it runs
`cargo update -p mr-codec`, re-copies mr's `[patch.crates-io]` miniscript line at that rev, updates the pin comment, and runs the full suite once (`cargo nextest run
--locked`, output to a file, grepped). Every row that needs `api::member_policy` is in C or later (c69_register_file,
c69_register_file_no_node, c69_register_refuge_choice_bmo, c69_register_typed_tip, c69p_c_typed_tip_step8). If the mr
merge has not landed, phase C does not start; A and B do not wait for it.

**Placement deviation, decided here (not a STOP: ordering, no holder-visible text changes).** C9-3 item 5 says the
finish block leaves step 5 (preset) and step 6 (Build my own) in phase A, but the finish block is the only way a built
Create finishes until step 9 exists, and the eight `scp_create_finish_*` tests and the two `w2_sitting_wiring` ones
press it on step 5 or 6 (C9-16 rows 12 and 13 move them to step 9 through the c69 fixture helper, which cannot exist
before D). So: phase A removes the end note (Q-5), the closing line (Q-7) and the Q-6 reason, and changes the bars; the
finish block (Q-13, with T-EN-01 and the Watching block) stays on step 5 or 6 through A, B and C and MOVES in D, in the
same commit pair that rewrites those ten tests. `c69_end_note_gone` (whose Rule cell says both "no Q-5 text" and "no
T-EN-01") is therefore built in D; A's half is plan row `c69p_a_end_note_text_gone`. Reported as a note, not a STOP.

**Row placement rule (the template's: a row sits where everything it asserts on exists).** C9-20 item 4 lists twelve
rows under phase D as "new TRACE rows, each shown failing before it passes". That list is a RED-seen requirement, not a
placement: each of those rows is written in the phase that builds the code it asserts on (so step 8 rows are in C, step
6 and 7 rows in B), and each is shown failing there before it passes. `c69_register_typed_tip` asserts on step 9
(C9-6 item 8: "with step 9 done ..., a change of e clears T-CE-27") so it is in D, and its step 8 half is plan row
`c69p_c_typed_tip_step8` in C. Journeys need the explainer (the dashboard after T-EN-01 shows it), so they are in E.

## Test seams

- **Where new tests live.** Model rows (`model`): new file `crates/refugium-view/tests/create_6_9.rs`. Screen rows (`gui`):
  new file `crates/mr-gui/tests/create_6_9_behaviour.rs`, driven by the scripted core, clock and `test_hooks` of the
  existing behaviour tests (`tests/common`); nothing reaches a real node, cookie or network. Test files under `tests/`
  are discovered by cargo, so no `[[test]]` entry is added.
- **Scripted RPC.** `refugium_node::fake::ScriptedCore` as `scp_create_finish.rs` uses it (`.synced(now())`, `.reply(Method::...)`);
  the recorded method list is what c69_first_address_handout and c69_finish_runs_when_done read.
- **The epoch seam.** `balance::receive::AddressApi::first_receivable_epoch` (typed `FirstEpoch`: epoch, none, refused).
  Fakes record each request (shape, `min_lead`, tip) and answer from a script. Step 8 and step 9 both call it through
  this seam, so the same fake serves both.
- **mr calls.** `api::address` and `api::first_receivable_epoch` go through `balance::receive::AddressApi` (mr-gui:
  `balance_round::set_test_api`) and `api::export` through `restore::check::RestoreApi` (mr-gui:
  `restore_round::set_test_api`); the D tests give recording fakes that forward to the real call and log each request,
  and the call order of c69_first_address_handout is the ScriptedCore log and the two fakes' logs merged by one shared
  counter. `api::member_policy` and `api::record_plates` have no seam and run for real (after C1); their expected
  values are computed in the test by calling the same mr function on the same inputs (the spec's rows say "equal
  `api::member_policy`'s").
- **The plate source of step 6.** Step 6's list is built by one function that takes the plate source (default: the
  call `finish::held_inputs` makes to `api::record_plates`) as an argument, so c69p_b_plates_refused passes a source
  that returns an mr refusal; production passes the default.
- **The spot-check picker.** Step 7's range pick takes a picker (default: OS random through the existing `OsRandom`);
  tests give a fixed picker (the row's "seeded range pick"). A test never depends on real randomness.
- **Settings.** `mr_gui::grid_round::set_settings_dir` (a fresh temp folder or `None`) and
  `mr_gui::app_settings::mark_explained(set_id)` (C9-11), exactly as the spec says; added in E. Before E the dashboard
  opens no modal, so A to D tests need neither.
- **The c69 fixture helper.** One helper in `crates/mr-gui/tests/common/mod.rs`: reach step 9 on a Minted card with steps
  6 to 8 ticked (every engraved tick, every closing tick, every spot-check matched, every seat Registered, with the epoch
  seam answering e). It is built in D1 and is the one door the ten rewritten finish tests use. A model-level twin
  lives in `crates/refugium-view/tests/create_6_9.rs` for the model rows.
- **Time.** `mock_elapsed_time` (as `scp_create_finish.rs`) for the 500 ms rest and the 60 s clipboard clear.
- **Files.** The registration file and the save file go to a fresh temp folder per test; the default folder memory of
  the built save dialog is reset per test.

## Mutant values (checked by the gate)

The spot-check is arithmetic, so the gate holds a reference matcher and five wrong ones against the vectors below
(`VEC` lines). Each wrong one must fail at least one vector; the reference must pass all. The fixture string is the
mk1 plate string `mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l`; its data part starts after the last `1` (index 2), so
position 4 is its first data character. Ranges are 4 characters, positions 1-based from the string's first character.

VEC range mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 5 pzry true
VEC range mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 5 PZ RY true
VEC range mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 5 pzryx false
VEC range mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 5 qpzr false
VEC range mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 5 zry9 false
VEC whole mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l 0
VEC whole mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l mk1qpzry9x8gf2tvdw0s3jn54khce6mua7 1
VEC whole mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l mk1qpzry9x8gf2tvdw0s3jn54khce6mua7lq 1
VEC whole mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l MK1 QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L 0
VEC whole mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l mk1qpzry9x8gf2tvdw0s3jn54khce6mua7q 1
VEC whole mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l mk1qpzry9x8gf2tvdw0s3jn54khce6mub7q 2

The mutants it plants: M1 compares case-sensitively; M2 keeps the typed spaces; M3 counts positions from 0; M4 counts
from the data part's start; M5 accepts a typed prefix of the range; M6 ignores a length difference in the whole-plate
count (it counts only paired characters). Row tests (c69_spotcheck_match, c69_spotcheck_one_char,
c69_spotcheck_many_chars) use these values: they pass the step-6 plate source a plate `@0=mk1qpzry9x8gf2tvdw0s3jn54khce6mua7l` and a fixed picker answering position 5; a builder's test values that these mutants pass are a plan defect.

## Rows

Columns: row | phase | where | expected | RED fails because | the wrong implementation it catches. Expected "TRACE"
means the C9-17 Rule cell of the row, plus any "plan leg:" given in the cell. Rows with `c69p_` are plan rows: they
cover spec sentences no TRACE row quotes.

### Phase A rows

| row | phase | where | expected | RED fails because | catches |
|---|---|---|---|---|---|
| c69_step5_bar | A | model | TRACE | the bar reads "Continue" or the secondary is missing | primary enabled with no Minted card; "Save as text file…" left as primary |
| c69p_a_end_note_text_gone | A | model | preset step 5 and Build my own step 6 show no Q-5 text, no Q-6 text; Build my own step 6 shows T-CE-42 where Q-7 was; the to-do reads T-CE-43 (C9-3 item 5) | the old texts are still there | deleting the const but leaving a shim line; T-CE-43 changed in one entry only |
| c69p_a_numbering | A | model | kickers "CREATE A REFUGIUM · STEP 6 OF 9" to "CREATE A REFUGIUM · STEP 9 OF 9" (preset) and "CREATE A REFUGIUM · STEP 7 OF 10" to "CREATE A REFUGIUM · STEP 10 OF 10" (Build my own), spoken forms as the rail says them (C9-3 item 1) | steps 6 to 9 have no kicker | using the preset numbers on Build my own (the S + 1 rule off by one) |
| c69p_a_rail_open_lock | A | model | with a Minted card and nothing ticked step 6 opens and steps 7 to 9 are locked, the rail's reason line reading T-CE-40 with `<step>` the rail title of the first step before it that is not done; with no Minted card step 6 is locked with T-CE-40 and that title (the test reads the title from the built rail model); statuses are only done or needs attention (C9-3 item 2) | steps 6 to 9 still carry Q-6 | locking by step number instead of "the step before is done"; a wrong `<step>` (this step's own title) |
| c69p_a_bar_steps_6_to_8 | A | model | on steps 6, 7, 8 the left button is "Back to <previous rail title>" and the right "Continue to <next rail title>", disabled with T-CE-40 and `<step>` this step's title while this step is not done (in A no step 6 to 8 can be done; the enabled leg is c69p_d_statuses_only_two's) | no bar for these steps | Continue enabled while the step is undone; reason naming the next step |

FILTER A refugium-view create_6_9 5 c69_step5_bar c69p_a_end_note_text_gone c69p_a_numbering c69p_a_rail_open_lock c69p_a_bar_steps_6_to_8

A leaves the finish block where it is (see "Placement deviation"). `c69_end_note_gone` is built in D.

### Phase B rows

| row | phase | where | expected | RED fails because | catches |
|---|---|---|---|---|---|
| c69_rail_locked_reason | B | model | TRACE | step 7 opens with nothing ticked, or there is no step 6 tick | opening step 7 on "visited" not "done" |
| c69_engrave_label_optional | B | model | TRACE | no label row exists | counting the label tick towards done; listing it first |
| c69_engrave_rows_per_string | B | model | TRACE | one row per tile instead of per string | one row per MK1 tile; a typed `[fingerprint/path]xpub` record row holding `@` or `[` (the `@<s>=` not dropped) |
| c69_closing_checklist_rows | B | model | TRACE; plan leg: a card with two seats gives two signer-screen lines in mr's list and both are left out, T-CE-52 shows once (not per line); step 7 is done with every other row ticked (fixture: the Mint's replay record's `closing checklist:` block, read by the test with the spec's own rule: lines after the marker that start `  - `, minus lines starting `before the first deposit to ` and holding `'s policy on a signer and check its first `) | a row for the signer-screen line | including every `  - ` line (the I-1 defect); dropping any line that merely mentions a signer |
| c69_spotcheck_match | B | model | TRACE; plan leg: the field label reads T-CE-10 with `<A>` and `<B>` the 1-based positions counted from the string's first character (the VEC range vectors); the two ranges lie in the data part and do not overlap | matching is not built | the five mutants M1 to M5 of "Mutant values" |
| c69_spotcheck_mismatch_twice | B | model | TRACE | no second-mismatch state | showing T-CE-13 at the first mismatch; making the range field read-only after the first mismatch |
| c69_spotcheck_one_char | B | model | TRACE; plan leg: the row's block is reset with two NEW ranges (not the old ones) and step 7 no longer lists the row as matched | no whole-plate compare | clearing the tick without the status; keeping the old ranges |
| c69_spotcheck_many_chars | B | model | TRACE; plan leg: the typed whole string is one character longer than the plate with the rest equal counts as 1 differing (T-CE-15), the VEC whole vectors | counts only paired characters | M6 (length ignored); counting the typed spaces |
| c69_closing_done_needs_exchange | B | model | TRACE | step 7 done without the exchange | done ignoring Q-17 |
| c69p_b_engrave_done | B | model | with one non-label tick unticked step 6 is not done; with every non-label tick ticked it is done (C9-4 item 4); a tick's accessible name is "<title>, Engraved" in the model | no tick state | done when any tick is ticked |
| c69p_b_plates_refused | B | model | when the plate source refuses, mr's panel shows in place of the list and step 6 is not done (C9-4 item 2) | no refusal path | showing an empty list and calling step 6 done |
| c69p_b_heads | B | model | step 6 head: title "Engrave", intro T-CE-01, T-CE-04 under the list (hint role); step 7 head: title "Closing sitting", intro T-CE-05, Part 2 heading T-CE-06 with each tick labelled T-CE-07 and its accessible name "<the line>, <T-CE-07>", Part 3 heading T-CE-08 and lead T-CE-09 (C9-4 item 1 and 5, C9-5 items 1 to 4) | texts absent | any text reworded; hint role missing |
| c69p_b_spot_ranges | B | model | the two ranges are chosen when step 7 first opens for the card and kept until the card changes (reopening step 7 gives the same ranges; a new Mint gives a picker call again); for a Build my own card the W2-V-01 warning shows above Part 2 for a plate still `verified no` with its three actions (D-7) | picks on every open | re-picking on each render |
| c69p_b_step_record_replaced | B | model | a Create-made finished setup item written twice holds exactly one 0x000D record (the later), kind 0x000D is in `KNOWN_KINDS` with home tier 2; the record carries every field of C9-20 item 6 (fields C and D fill are at their defaults: "e":null, "tip":null, "seats":[], "first_address":false, "live":false) | the kind is unknown | kind left out of `KNOWN_KINDS` (a save appends a second record); tier other than 2 |
| c69_engrave_list | B | gui | TRACE | no list on screen | tick without its accessible name |
| c69_closing_bmo_block | B | gui | TRACE | step 8 shows no W2 block | a second result store (a result read on step 8 not on step 6) |

FILTER B refugium-view create_6_9 14 c69_rail_locked_reason c69_engrave_label_optional c69_engrave_rows_per_string c69_closing_checklist_rows c69_spotcheck_match c69_spotcheck_mismatch_twice c69_spotcheck_one_char c69_spotcheck_many_chars c69_closing_done_needs_exchange c69p_b_engrave_done c69p_b_plates_refused c69p_b_heads c69p_b_spot_ranges c69p_b_step_record_replaced
FILTER B mr-gui create_6_9_behaviour 2 c69_engrave_list c69_closing_bmo_block

Note: M1 to M5 above are the five matcher mutants; M6 is the whole-plate one. The "Mutant values" gate runs all six.

### Phase C rows (after C1, the pin move)

| row | phase | where | expected | RED fails because | catches |
|---|---|---|---|---|---|
| c69_register_rows | C | model | TRACE; plan leg: each row shows the seat's name as the glance card shows it and "Held by"; a typed key record seat has the same row | no rows | rows by holder not by seat order |
| c69_register_refused | C | model | TRACE | no radios | T-CE-23 shown for every seat; needs attention not set |
| c69_register_every_seat_line | C | model | TRACE | no seats line | a quorum rule (T-CE-24 gone at two of three) |
| c69_register_makes_live | C | model | TRACE; plan leg: after the first "Registered" the radio is set back to none: steps 1 to 5 stay read-only and Mint stays disabled (C9-6 item 6 "Live, once set, stays") | nothing locks | live computed from the current radios |
| c69_register_refuge_choice_bmo | C | model | TRACE | no refuge radios | radios shown for a one-refuge card or a preset; refuge radios enabled once live |
| c69_register_offline_copy_tick | C | model | TRACE; plan leg: open an item from a save at step 8 (T-CE-47 shows unticked, T-CE-19 disabled with T-CE-50), tick T-CE-47 (T-CE-19 enabled), save, reopen that save: T-CE-47 shows unticked and T-CE-19 is disabled with T-CE-50 again, and the step record's bytes are the same with the tick ticked or not (the tick is not saved) | no T-CE-47 | tick shown on an item minted in this session; T-CE-19 enabled before the tick |
| c69_register_epoch_refused_at_mint_tip | C | model | TRACE | no refusal path | disabling T-CE-19 without showing mr's panel |
| c69_step_record_unparsable | C | model | TRACE | live is false on a bad record | treating a bad record as "no record" (not live) |
| c69p_c_typed_tip_step8 | C | model | step 8's half of c69_register_typed_tip: e computed at the Mint's tip; the fields T-CE-45 and T-CE-46 take digits only and T-CE-48 takes the tip; a typed later tip at which the epoch seam answers e + 1 and T-CE-48 pressed: T-CE-18 names e + 1 and `…-r0e<e+1>s0`, every radio cleared, step 8 not done, live stays; a tip below the kept one shows T-CE-49 and keeps e; the tip fields and T-CE-48 show only while T-CE-19 is not held back by item 3b. Plan leg of C9-6 item 8's last sentence (the I-3 fold): when the seam refuses or answers none for a TYPED tip, e, the kept tip, the rows and the record stay as they were, mr's answer and panel show under the fields, and T-CE-19 is not disabled for that reason | step 8 has no tip fields | clearing e on a mistyped tip; accepting an older tip |
| c69p_c_epoch_kept | C | model | e is computed once, when step 8 first opens for the card (one seam request at the Mint's tip), and again only when the refuge changes (at the kept tip) or a tip is typed: reopening step 8 makes no request (C9-6 item 8) | every render calls the seam | recomputing at each open (a moving e) |
| c69p_c_heads | C | model | step 8 head: title "Register signers", intro T-CE-17; T-CE-18 line with `<WALLET>` in SP-9's "<R>, <E>" form and `<NAME>` = set id first 8, `-r<k>e<e>s0`; T-CE-19 button; the default file name `<NAME>.json`; T-CE-20 after a save; T-CE-51 under the rows once every seat is Registered (C9-6 items 1 to 3c) | no step 8 | NAME with the wrong separator or the refuge and epoch swapped |
| c69_register_file | C | gui | TRACE | no file button | calling a node; a consent set true; desc_template or keys_info differing from `api::member_policy` for the same card; `finish_source.keys` passed as `keys.keys` (mr refuses the records: no file); the seat checks left out (mr refuses the untied plates: no file) |
| c69_register_file_no_node | C | gui | TRACE; plan leg: on c69_register_file's records Create, so the plates are minted with no node | no file with no node | step 8 reading a node tip; a node call to make the plates |
| c69_ticks_saved_reopen | C | gui | TRACE | the record is not read back | ticks kept in memory only (STOP-7 (a)) |
| c69p_c_continue_first_undone | C | model | a minted item with no step record, or one with nothing of steps 6 to 9 done, lists "Step 6: Engrave" (preset) or "Step 7: Engrave" (Build my own), T30 and its button read "Continue at Engrave", and Continue opens that step; with steps 6 and 7 done it opens Register signers (C9-8 item 6) | Continue opens Plate plan | opening after_mint_step; numbering Build my own with the preset number |

FILTER C refugium-view create_6_9 12 c69_register_rows c69_register_refused c69_register_every_seat_line c69_register_makes_live c69_register_refuge_choice_bmo c69_register_offline_copy_tick c69_register_epoch_refused_at_mint_tip c69_step_record_unparsable c69p_c_typed_tip_step8 c69p_c_epoch_kept c69p_c_heads c69p_c_continue_first_undone
FILTER C mr-gui create_6_9_behaviour 3 c69_register_file c69_register_file_no_node c69_ticks_saved_reopen

**Erratum STOP-mpol-1 (architect mpol-stop1, 2026-11-21).** C9-6 item 3 calls `api::member_policy` with the plates and
the seat checks `finish::held_inputs` gives for `finish_source`, never `finish_source.keys` itself (a records Create's
key records, which `mr member --as policy` refuses). The spec carries it (fixes E-MP-1, E-MP-3, E-MP-4). The tests of
c69_register_file, c69_register_file_no_node and c69_register_refuge_choice_bmo mint their Create from
`[fingerprint/path]xpub` records and compute the expected value by calling `api::member_policy` on that same
`finish::held_inputs` value.

C0 (before any file is written, C9-20 item 3): the build fact-checks the BIP 388 JSON form, the multipath key form and the
name rule against Coldcard Edge at 825ab7d (`shared/wallet.py`, `shared/descriptor.py`) and mr-codec's
`render::bip388_policy`, and writes the facts to `design/c69-registration-form-facts.md`. The plan gate (built mode, phase
C) fails if that file (the gate's FACTS) is absent.

### Phase D rows

| row | phase | where | expected | RED fails because | catches |
|---|---|---|---|---|---|
| c69_end_note_gone | D | model | TRACE | the finish block is still on step 5 or 6 | removing the text but leaving T-EN-01 on step 5 |
| c69_register_typed_tip | D | model | TRACE | step 9 does not clear on a change of e | keeping T-CE-27 ticked after e changed (a tick against an old address) |
| c69p_d_new_mint_clears_ticks | D | model | a new Mint, or a change that clears the Minted card (before the setup is live), clears every tick and field of steps 6 to 9 (engraved, closing, spot-check, tip, seats, T-CE-27); after step 8 makes the setup live Mint is disabled so the case cannot arise (C9-3 item 6) | stale ticks remain | clearing steps 6 and 7 only |
| c69p_d_statuses_only_two | D | model | steps 6 to 9 show only done or needs attention, the latter only for a spot-check misengraving (steps 6 and 7) or a "Refused" seat (step 8); never otherwise (C9-3 item 2); on each of steps 6, 7 and 8 the right button is enabled exactly when that step is done, and step 9's bar reads "Back to Register signers" and T-EN-01 (C9-3 item 3) | an extra status | "needs attention" for an unticked step |
| c69p_d_head | D | model | step 9 head: title "First address", intro T-CE-31, kicker; step 9's tick label T-CE-27; Copy reason T-CE-28; with a Build my own card with more than one refuge step 9 offers no picker (the refuge is step 8's) (C9-7 item 1, 2) | no step 9 | a refuge picker on step 9 |
| c69_first_address_handout | D | gui | TRACE; plan leg: the recorded call list is exactly `getblockchaininfo`, `first_receivable_epoch` (shape k, `min_lead` 180, that tip), `export` of the Minted card and its keys at that tip, `deriveaddresses` of wallet (k, e)'s receive descriptor for index 0, `api::address`: epoch e, slot 0, index 0, change false, `guards.accept_deadline` false; and when `deriveaddresses` answers a different address, SP-9's T-RH-05 shows, no address, and no T-CE-27 | no job | export at another tip; an address shown on a disagree; a node wallet named |
| c69_first_address_tick_unlocks_copy | D | gui | TRACE | Copy is enabled at once | unlocking the on-screen text (only Copy waits) |
| c69_first_address_epoch_refused | D | gui | TRACE | the job hands out whatever mr answers | recording e + 1 into the item; showing an address when e is too close |
| c69_receive_waits_for_step9 | D | gui | TRACE; plan leg: all three hand-outs (Receive here, the sidebar Receive, Move forward's target) are disabled with the reason; the rule ends when step 9 is done | nothing waits | guarding Receive here only |
| c69_receive_waits_legacy | D | gui | TRACE | no record is treated as done | no-record item enabling Receive |
| c69_finish_runs_on_reopen | D | gui | TRACE | the run needs a press | a failed run restarting itself |
| c69_finish_order | D | gui | TRACE | order differs | ready note below the Watching block |
| c69_finish_runs_when_done | D | gui | TRACE | needs a press | starting before step 9 is done |
| c69_ready_only_at_watching | D | gui | TRACE (the I-2 fold: with the tick unticked T-EN-01 is disabled with "Finish First address first.") | T-EN-01 has no reason | T-EN-01 enabled on a run failure; ready note at a failure |

FILTER D refugium-view create_6_9 5 c69_end_note_gone c69_register_typed_tip c69p_d_new_mint_clears_ticks c69p_d_statuses_only_two c69p_d_head
FILTER D mr-gui create_6_9_behaviour 3 c69_first_address_handout c69_first_address_tick_unlocks_copy c69_first_address_epoch_refused
FILTER D mr-gui scp_create_finish 4 c69_finish_order c69_finish_runs_when_done c69_finish_runs_on_reopen c69_ready_only_at_watching
FILTER D mr-gui w2_receive_warns_screen 2 c69_receive_waits_for_step9 c69_receive_waits_legacy

The first-address job is `create::first_address` in refugium-view (C9-20 item 8): it calls `restore::check::Inputs::export_request`,
`wallet::wallet_descriptor`, `balance::receive::request` and the `AddressApi` seam with its `first_receivable_epoch` and its `address`. No mr change.

### Phase E rows

| row | phase | where | expected | RED fails because | catches |
|---|---|---|---|---|---|
| c69_explainer_first_open | E | gui | TRACE; plan leg: the modal shows by itself whichever of the three entries opened the dashboard (Restore step 6, Create's finish, Open saved work); a Recheck balance read started by the same opening runs behind it | no modal | recorded on close (a quit with it open shows it again) |
| c69_explainer_header | E | gui | TRACE | header button opens a page | Route::Tour left |
| c69_explainer_line_always | E | gui | TRACE | line absent | shown only with definitions On |
| c69_explainer_finding_your_way | E | gui | TRACE; plan leg: "Recovery manual" and "Glossary" return to the modal the same way | Close returns to the bare dashboard | Close leaving the modal closed |
| c69_def_first_occurrence | E | gui | TRACE; plan leg: the accessible name is the word | no underline | every occurrence underlined |
| c69_def_card_more | E | gui | TRACE | no card | "More" toggling nothing |
| c69_def_card_closes | E | gui | TRACE | Esc loses focus | focus not kept on the word |
| c69_def_link_focuses_switch | E | gui | TRACE | focus lands elsewhere | link opens Settings without the focus |
| c69_settings_page | E | gui | TRACE | T-NV-01 shown | the old page kept |
| c69_off_modal | E | gui | TRACE; plan leg: Esc closes it like Enter, "Keep them off" | no modal | modal not focused |
| c69_off_turn_back_on | E | gui | TRACE | the switch stays Off | modal on turning On |
| c69_off_no_underline | E | gui | TRACE | tab stop remains | underline off but still a Tab stop |
| c69_app_settings_file | E | gui | TRACE | no file | the set id in clear |
| c69_fw_settings_item | E | gui | TRACE | still T-FW-05 | wrong text |
| c69_journey_preset | E | gui | TRACE | modal missing at the end | skipping the modal |
| c69_journey_bmo | E | gui | TRACE | finish on step 6 | step 8 without the W2 block |
| c69p_e_explainer_form | E | gui | the modal over the dashboard has the title "How Refugium works", a close button (an × icon, accessible name "Close", T-NV-02), the panel area showing T-NV-01 (STOP-11 (b), ruled mpol-stop1 Q3: one T-NV-01 in place of the three panels; the test pins that T-NV-01 appears exactly once in the modal, in the panel area above the buttons), three buttons "Finding your way", "Recovery manual" and "Glossary" (STOP-12 (a)), a separator, then B-14 (C9-9 item 1) | no modal | text links instead of buttons; B-14 missing; T-NV-01 shown three times |
| c69p_e_explainer_focus | E | gui | focus on the close button on open; Tab cycles close, Finding your way, Recovery manual, Glossary and back; Esc and Close close it; focus returns to the header button after a header opening and the dashboard takes focus silently after an automatic one (C9-9 item 4) | focus stays on the dashboard | a focus trap that skips a button |
| c69p_e_card_pointer_rest | E | gui | the card opens after 500 ms of pointer rest (closed at 499, open at 500, `mock_elapsed_time`), at once on focus; it closes when the pointer leaves both the word and the card, stays while the pointer is on the card; with More open it is a dialog that stays while focus is inside; at most one card shows; below the word, above it when there is no room (C9-10 items 2 and 3) | card opens at once | a pointer-leave that closes while the pointer is on the card |
| c69p_e_def_every_route | E | gui | the walk of every route (C9-20 item 5, STOP-10 (a)): on each route the first occurrence of the word "refuge" or "refuges" (whole word, any case) in a text outside buttons, tags and cards carries the underline, no other occurrence does, and the dashboard's is T-GR-01; the test prints each route's first occurrence | no walk | underlining a second occurrence; underlining inside a button |
| c69p_e_settings_rows_and_keys | E | gui | Settings holds the heading "Help while you learn", the row "Show definitions of Refugium words" with B-26 and the switch whose state reads "On" or "Off", the line B-27 in hint role, the rows "Recovery manual" and "Glossary" (a chevron drawn at the right, G5-N7) each opening its T-NV-01 page; the page's Close leaves Settings; Esc returns to the dashboard; the default is On; the card link T-GR-65 opens it (C9-10 items 4, 5) | no Settings page | defaults Off |
| c69p_e_settings_file_io | E | gui | `app-settings` is written `.tmp`, flush, rename; with `set_settings_dir(None)` nothing is written; an unwritable folder shows no error; a file that does not parse reads as the defaults and is replaced at the next write; the file is read at start (definitions Off survives a restart); the file holds no set id in clear (C9-11) | no store | writing in place; showing an error |

FILTER E mr-gui create_6_9_behaviour 2 c69_app_settings_file c69p_e_settings_file_io
FILTER E mr-gui create_6_9_help 18 c69_explainer_first_open c69_explainer_header c69_explainer_line_always c69_explainer_finding_your_way c69_def_first_occurrence c69_def_card_more c69_def_card_closes c69_def_link_focuses_switch c69_settings_page c69_off_modal c69_off_turn_back_on c69_off_no_underline c69_fw_settings_item c69p_e_explainer_form c69p_e_explainer_focus c69p_e_card_pointer_rest c69p_e_def_every_route c69p_e_settings_rows_and_keys
FILTER E mr-gui scp_create_finish 1 c69_journey_preset
FILTER E mr-gui w2_sitting_wiring 1 c69_journey_bmo

## Tests that change, by phase

Each row of C9-16 (grep-confirmed complete at the spec's base ae4f190 plus the additions below). Rule per file: rewrite in
the RED commit of the phase named; delete only when a named new test replaces it; re-bless only changed goldens, in
their own commit. The gate checks that each named test exists (`fn <name>`).

| phase | file | test | change |
|---|---|---|---|
| A | crates/refugium-view/tests/create_round.rs | create_steps_6_to_9_disabled | C9-16 row 1 |
| A | crates/refugium-view/tests/create_menu.rs | s4_rail_ten_steps | C9-16 row 2 |
| A | crates/mr-gui/tests/create_round_behaviour.rs | create_screens_render_model | C9-16 row 3 |
| A | crates/mr-gui/tests/round_screens.rs | create_rail_on_screen | C9-16 row 4 |
| A | crates/mr-gui/tests/round_screens.rs | create_step5_kits_on_screen | C9-16 row 5 |
| A | crates/mr-gui/tests/create_menu_behaviour.rs | s6_kit_page_on_screen | C9-16 row 6 |
| A | crates/refugium-view/tests/create_menu.rs | s6_closing_line | C9-16 row 7 |
| A | crates/refugium-view/tests/create_round.rs | create_pr3_texts_are_the_specs | C9-16 row 8 |
| A | crates/refugium-view/tests/create_round.rs | minted_todo_list | C9-16 row 8 |
| A | crates/refugium-view/tests/create_round.rs | create_step4_save_text_file | C9-16 row 8 |
| A | crates/refugium-view/tests/create_round.rs | step5_kit_cards_example | C9-16 row 8 |
| A | crates/refugium-view/tests/create_round.rs | create_action_bar | C9-16 row 9 |
| A | crates/refugium-view/tests/create_round.rs | step5_bar_save_gate | C9-16 row 9 |
| A | crates/refugium-view/tests/create_menu.rs | s4_action_bar_texts | C9-16 row 10 |
| A | crates/refugium-view/tests/create_menu.rs | s2_bmo_rail_gates_pages_and_bar | C9-16 row 10 |
| A | crates/mr-gui/tests/round_screens.rs | create_action_bar_on_screen | C9-16 row 11 |
| A | crates/mr-gui/tests/round_screens.rs | create_step5_bar_save_on_screen | C9-16 row 11 |
| C | crates/refugium-view/tests/save_file.rs | sl5_continue_opens_plate_plan | Continue opens Engrave (step 6, 7, 7) |
| C | crates/refugium-view/tests/save_file.rs | sl5_continue_consented | step 6 |
| C | crates/refugium-view/tests/save_file.rs | sl5_reopen_list_row | "Step 6: Engrave" / "Step 7: Engrave", "Continue at Engrave" |
| C | crates/mr-gui/tests/save_load_behaviour.rs | sl5_gui_reopen_question | "Engrave" for "Plate plan" |
| C | crates/mr-gui/tests/save_load_behaviour.rs | g2_modal_keyboard_t30 | "Continue at Engrave" |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_opens_dashboard | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_not_restore_input | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_stays_on_failure | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_refuses_unmatched_seat_check | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_not_tied_stays | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_keys_pinned_at_mint | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_not_tied_offers_no_watch | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/scp_create_finish.rs | scp_create_finish_drops_foreign_seat_check | C9-16 row 12; mark_explained added in E |
| D | crates/mr-gui/tests/w2_sitting_wiring.rs | scp_create_finish_bmo_step6 | C9-16 row 13 |
| D | crates/mr-gui/tests/w2_sitting_wiring.rs | scp_create_finish_bmo_keys_survive_export | C9-16 row 13 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scp_unbuilt_target_page | C9-16 row 14 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_finding_your_way_page | C9-16 row 15 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_dashboard_header_buttons | C9-16 row 16 |
| E | crates/mr-gui/tests/grid_behaviour.rs | dashboard_at | C9-16 row 17; helper, not a test |
| E | crates/mr-gui/tests/balance_behaviour.rs | receive_copy_clipboard_rule | C9-16 row 18 |
| E | crates/mr-gui/tests/send_behaviour.rs | to_balance | C9-16 row 19; helper, not a test |
| E | crates/mr-gui/tests/send_behaviour.rs | send_screen_builds_and_saves | C9-16 row 19 |
| E | crates/mr-gui/tests/send_behaviour.rs | send_replace_writes_only_the_file_asked | C9-16 row 19 |
| E | crates/mr-gui/tests/monkey.rs | prepare | C9-16 row 20; helper, not a test |
| E | crates/mr-gui/tests/round_screens.rs | balance | C9-16 row 21; helper, not a test |
| E | crates/mr-gui/tests/round_screens.rs | round_entry_points | C9-16 row 21 |
| E | crates/mr-gui/tests/round_screens.rs | round_no_call_on_mock_time | C9-16 row 21 |
| E | crates/mr-gui/tests/restore_behaviour.rs | rescan_ruling_offer_on_step6 | C9-16 row 22 |
| E | crates/mr-gui/tests/restore_behaviour.rs | restore_every_step_last_control_reachable | C9-16 row 22 |
| E | crates/mr-gui/tests/restore_behaviour.rs | restore_rail_six_steps | C9-16 row 22 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | dashboard_two | C9-16 row 23; helper, not a test |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | dashboard_with | C9-16 row 23; helper, not a test |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | wait_wallet_at | C9-16 row 23; helper, not a test |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_dashboard_header | C9-16 row 23 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_recheck_dims_and_disabled | C9-16 row 23 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_walk_refresh | C9-16 row 23 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scp_step6_opens_dashboard | C9-16 row 23 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_open_saved_work_lands_on_dashboard | C9-16 row 23 |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_walk_start_to_finish | C9-16 row 23 |
| E | crates/mr-gui/tests/w2_receive_warns_screen.rs | to_receive | C9-16 row 24; helper, not a test |
| D | crates/mr-gui/tests/w2_receive_warns_screen.rs | w2_receive_warns_on_screen | C9-16 row 25 |

**Added by this plan's grep (not in C9-16, phase E):** every mr-gui test that reaches the dashboard through a helper
that C9-16 names (`dashboard_at`, `dashboard_with`, `dashboard_two`, `wait_wallet_at`, `to_balance`, `to_receive`, `balance`,
`prepare`) is covered by that helper's change. Every mr-gui test that reaches the dashboard (the rows above, the rows
below, and any other test the E1 RED author finds with `grep -n 'Route::Dashboard' crates/mr-gui/tests/*.rs`) calls
`set_settings_dir` with a fresh folder (or `None`) and `mark_explained` with its set id first, in E1's GREEN commit,
together with `app_settings::mark_explained` (E1's RED commit has only the `set_settings_dir` calls, which exist today),
whether or not it fails (C9-16 preamble); each is a row of this table with change `C9-16 preamble` (the gate's
`--existing` mode checks it exists). From E2 on, each GREEN runs, once, `export XDG_CONFIG_HOME=$(mktemp -d) && cargo
nextest run --locked -p mr-gui && test ! -e "$XDG_CONFIG_HOME/refugium/app-settings"` (the `&&` makes the `test` run only
after nextest exits 0; a test that wrote the real settings file fails it; it checks nothing before E2, when no
`app-settings` code exists). After E3 GREEN, every mr-gui test the suite run shows failing because of the new Tab stop or
the card it opens (definitions On by default makes "refuges" in T-GR-01 a Tab stop whose card opens on focus, C9-10
items 2, 3 and 5) is added to this table with change `C9-10 Tab stop` and changed in E3's GREEN commit (they show only once the Tab stop
exists). Likely: `grid_tab_order`, `grp_walk_through_the_grid`, `grid_hover_card_opens_on_focus_and_esc_closes`.

| phase | file | test | change |
|---|---|---|---|
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_rail_captions_and_targets | C9-16 preamble |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_stub_grid_opens_wallet | C9-16 preamble |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scp_breadcrumb_and_esc | C9-16 preamble |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_picker_choose | C9-16 preamble |
| E | crates/mr-gui/tests/screens_plan_behaviour.rs | scpp_node_continue_returns | C9-16 preamble |
| E | crates/mr-gui/tests/grid_behaviour.rs | grid_cell_opens_wallet | C9-16 preamble |
| E | crates/mr-gui/tests/grid_behaviour.rs | grid_hover_card_opens_on_focus_and_esc_closes | C9-16 preamble |
| E | crates/mr-gui/tests/grid_behaviour.rs | grp_walk_through_the_grid | C9-16 preamble |
| E | crates/mr-gui/tests/round_screens.rs | continue_after_synced_connect | C9-16 preamble |
| E | crates/mr-gui/tests/grid_behaviour.rs | grp_panel_replaces_stub | C9-10 Tab stop: T-GR-01 is drawn as three texts (the word is its own control) |

Not changed: the older "wizard" tests (`crates/mr-gui/tests/wizard_behaviour.rs` and its siblings, route Overview, a different
model with its own nine steps) and `crates/refugium-view/tests/shell_model.rs`.

## Steps (commit order)

Each step is a RED commit (tests only, run to show the failing line) and a GREEN commit; each GREEN passes the full gate.

- A1 RED: c69_step5_bar, c69p_a_* and the eleven C9-16 rows of phase A rewritten. A1 GREEN: texts (T-CE-40 to T-CE-43),
  rail rules, bars, end note and closing line leave.
- B1 RED, B1 GREEN: step 6 (c69_rail_locked_reason, c69_engrave_list, c69_engrave_label_optional, c69p_b_engrave_done, c69p_b_plates_refused, the step 6 half of
  c69p_b_heads). B2: step 7, c69p_b_heads' step 7 half, and c69_engrave_rows_per_string (checklist, spot-check with the picker seam, closing block, c69p_b_spot_ranges); B3: the step record
  kind (c69p_b_step_record_replaced; E-C8, E-C7 applied here).
- C1: the pin move (alone). C0: the fact report. C2: e at the Mint's tip and its refusal, then the registration file and
  its name (c69p_c_epoch_kept's first clause only: one request at the Mint's tip, none on reopening step 8; its
  refuge-change and typed-tip clauses are asserted by c69_register_refuge_choice_bmo and c69p_c_typed_tip_step8 in C3,
  and the RED commit of C3 adds them to the test; c69_register_epoch_refused_at_mint_tip, c69_register_file, c69_register_file_no_node);
  C3: rows, live, refuge radios, the typed tip, offline tick, saved ticks and the heads (the other C model rows,
  c69p_c_heads and c69_ticks_saved_reopen), and the reopen Continue (`saveload::items::continuation` opens the first of
  steps 6 to 9 not done, C9-8 item 6: c69p_c_continue_first_undone and the five changed save/reopen tests).
- D1: the c69 fixture helper, the first-address job (`create::first_address`, item 8) and step 9 (c69_first_address_*,
  c69p_d_head); D2: the ready note, the run, the finish block moves (c69_finish_*, c69_ready_only_at_watching,
  c69_end_note_gone and the ten rewritten tests); D3: Receive waits (c69_receive_*, w2_receive_warns_on_screen),
  c69_register_typed_tip, c69p_d_new_mint_clears_ticks, c69p_d_statuses_only_two.
- E1: `app_settings` and its seams, with the dashboard-test changes; E2: the explainer; E3: definitions, Settings, off modal (ERRATA E: the text `Built by design/SPEC_create_6_9.md C9-10.` on one line in SPEC_grid.md); E4:
  journeys and the route walk (c69p_e_def_every_route).

## Errata applied (C9-14)

ERRATA lines below are checked by the gate in built mode (`--built PHASE`: every line with phase at or before PHASE must
find its text in its file).

ERRATA A design/SPEC_ui_refugium_wallet.md Steps 6 to 9 are design/SPEC_create_6_9.md's.
ERRATA B design/SPEC_w2_mr_gui_sitting.md on steps 5, 6 and 8
ERRATA B design/SPEC_gui_save_load_v0.md 0x000D
ERRATA D design/SPEC_screens_plan.md design/SPEC_create_6_9.md C9-8
ERRATA D design/SPEC_screens_plan.md Create's finish is on its last step (preset step 9, Build my own step 10).
ERRATA E design/SPEC_grid.md Built by design/SPEC_create_6_9.md C9-10.
ERRATA E design/SPEC_grid.md design/SPEC_create_6_9.md C9-9 and C9-10
ERRATA E design/SPEC_screens_plan.md Settings and "How Refugium works" are built by design/SPEC_create_6_9.md C9-9 and C9-10; they are no longer T-NV-01 pages.

(E-C6's step 8 and 9 meaning is applied in A and D with the text of the spec's errata. E-C1 is applied in D, in
SPEC_screens_plan.md line `- Create steps 6-9; Create's finish moves to step 9 with them (SP-4 item 3).`, with the replacement text of the
spec's E-C1 on one line. E-C4 is applied in E3, in SPEC_screens_plan.md "Unbuilt targets": the first sentence's list reads "the rail's Plates and
Signers", the clauses `Settings, the rows "Recovery manual" and "Glossary"; ` and `"How Refugium works", the entries ... in that order.` are
deleted, and the sentence of the last ERRATA E line is appended after "Each is replaced by its own content when its spec is built.". The lines above are
the ones with a stable string to find.)

## Owed to the build

One FOLLOWUPS line per C9-20 item and per r3 I-1 to I-3 (the lines are in the plan report, in the format of
`coordinator/docs/followups-format.md`, and are direct-pushed after the PR merges: a PR adds no FOLLOWUPS lines).

OWED c69-build-phase-a A
OWED c69-build-phase-b B
OWED c69-build-fact-check C
OWED c69-build-new-rows-red D
OWED c69-build-explainer-defs E
OWED c69-build-step-record B
OWED c69-build-mr-member-policy C
OWED c69-build-first-address-job D
OWED c69-build-r3-i1-signer-line B
OWED c69-build-r3-i2-t-en-01-reason D
OWED c69-build-r3-i3-typed-tip-refusal C

## Gates

- The plan gate: `SPEC=design/SPEC_create_6_9.md COV=design/plan-create-6-9-coverage.tsv scripts/plan-gate-create-6-9.sh design/PLAN_create_6_9.md` (`FACTS` names the C0 report in built mode; static, no build: coverage quotes occur in the spec,
  every spec TRACE row has a plan row once, every row name used exists, every named existing test exists as `fn <name>`, every
  FILTER count equals its names and its rows' phase and where, the mutant vectors, no code fence, the owed lines).
  `--existing` lists each existing test filter with `cargo nextest list --locked` and compares counts (run once to a file).
  `--built PHASE` also checks the errata lines, and from C that the file named by FACTS (`design/c69-registration-form-facts.md`) exists, and from the
  phase on that every `FILTER` of that phase matches its printed count in `cargo nextest list` (new rows then exist).
  `--self-test` plants one fault per check and shows each caught.
- The spec gate: `scripts/spec-gate-create-6-9.sh design/SPEC_create_6_9.md` stays green after each RED commit appends legs.
- Each phase's GREEN: `cargo nextest run --locked` once to a file and grep it (never `--release`); `ci/code-docs-check.sh`;
  the repo's other CI jobs on the head (this change touches no mr or md-cli flag, so no toolkit manual change).
- Does NOT cover: that a row's expected output is what the spec means beyond the quotes; that a builder's test
  actually fails for the reason printed (each RED run shows it); layout, colours, spoken forms; a real node or display
  (the xvfb and regtest jobs on the head); Coldcard behaviour (the C0 fact report); a spec sentence the coverage author
  did not list.
