# PLAN: Create step 6 "Engrave" becomes the engraving workflow (S4, mr-gui and refugium-view)

Status: plan draft 1, 2026-11-22. Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch `plan/create-6-engrave`, stacked on
`spec/create-6-engrave` (head 238e575e, closed after three review rounds). Spec: `design/SPEC_create_6_engrave.md`
(E6-0 to E6-20). Gate: `scripts/plan-gate-create-6-engrave.sh` (what it checks and does not: "Gates" below and its header).
Slim plan: no code blocks; every expected output is the spec's E6-16 Rule cell (the "expected" column says `E6-16`),
except the 14 `c6ep_` rows, whose expected output is the E6-11 text verbatim.

Settled, not reopened: rw#170 (Create 6-9) has landed on main (merge 41438e08); this build comes after it, in the
spec's phases A to C with `c6e_` rows (E6-19 item 1). The spec's rulings and errata (E6-1, E6-13) stand; no ruling
contradicts spec text, so this plan adds no erratum.

## Build base and where each step works

The build branch is `build/create-6-engrave`, created with `git switch --no-track -c build/create-6-engrave origin/main`
in its own worktree outside `/tmp`, then `git merge --no-ff origin/plan/create-6-engrave` (it carries the spec branch; it
brings exactly `design/PLAN_create_6_engrave.md`, `design/SPEC_create_6_engrave.md`, `scripts/plan-gate-create-6-engrave.sh`
and `scripts/spec-gate-create-6-engrave.sh`; a conflict or any other file is a STOP).

| Crate | What changes |
|---|---|
| refugium-view | step 6 list, seed rows, cards, numbering, cut, Part 4 choice, the plan text, digest, step record, step 7 titles and clears (all model rows) |
| mr-gui | step 6 screen (Parts 1 to 4, switch, save button and dialog), the c69 fixture helpers in `tests/common/mod.rs` |
| mr-codec (mnemonic-refugium) | none: `public_data_hash` and `format_hash` exist at the pinned 2c67cebf (E6-19 item 3) |
| docs | errata E-K1 to E-K13 in step E1 |

Test files (new, builder's names fixed here): `crates/refugium-view/tests/create_6_engrave.rs` (where = model) and
`crates/mr-gui/tests/create_6_engrave_behaviour.rs` (where = gui, built on the scripted core and `tests/common` as
`create_6_9_behaviour.rs` does). Test files under `tests/` are discovered by cargo: no `[[test]]` entry.

## Cross-repo dependencies (named, not planned here)

| Id | Repo and spec | What this plan needs | Step that waits |
|---|---|---|---|
| D-S1 | mnemonic-engrave S1 (kit door, S1 section 14d and 14e) | the card list the SeedHammer shows (N, kind, begins, ends) and the Payload Digest it shows | J1 only (no rw step waits: T-KE-20 is built from the spec's own definition, "first 8 of index-0 string, last 4 of highest-index string") |
| D-S1b | mnemonic-engrave S1b (Sealed Payload of seed plates) | Build my own seed plates cut at the sitting before it ends (E6-10 item 5) | J1 only |
| D-S2 | seedhammer/me S2 (plate-pack vectors) | none: rw has no packer and no plate-pack vector file (E6-19 item 2) | none |
| D-S3 | mnemonic-refugium S3 (`mr-sitting`) | reads E6-5's grammar, recomputes the digest, writes and wipes (E6-10 item 6) | J1 only |

Until D-S1, D-S1b and D-S3 are built, J1 (the joint check on a real SeedHammer and `mr-sitting`: a plan file from
step B1 loads, the digests match, the card numbers match T-KE-20) is not run and the build PR says so. Steps A1 to E1
do not wait for any of them.

## Phases and order (E6-19 item 1)

Each step is a RED commit (tests only; the failing line is pasted into the commit message) and a GREEN commit; each
GREEN passes the full gate (see "Gates"). Rows are shown failing before they pass. A GREEN that breaks an existing test
this plan schedules for a later step is a STOP (report the test and the step); no GREEN commits a red suite or an `#[ignore]`.

| Step | Phase | Spec | What | Rows |
|---|---|---|---|---|
| A1 | A | E6-3 items 2 and 5, E6-4 item 4 | Part 3 rows are cards, one per kit tile and copy, and their numbering card k of N (y = 1) | c6e_rows_per_card, c6e_card_copies |
| A2 | A | E6-3 items 1 and 3, E6-4 items 2, 5, 6, 7, E6-7 items 3 and 4, E6-9 | Part 1 seed rows, extra mk1 cards, Part 4 choice, counted rows, the step record keys | c6e_seed_rows_bmo, c6e_seed_rows_count, c6e_extra_plates_listed, c6e_untick_clears_end, c6e_step_record_keys, c6ep_hint_no_holder |
| A3 | A | E6-3 items 1, 2 and 6 (y = 1), E6-4 item 4, E6-7 items 1 and 2 | handshake and resume lines, kit complete line, the `hot child` entry | c6e_handshake_line, c6e_resume_line, c6e_kit_complete, c6e_hot_kit_tiles, c6ep_payload_counts |
| A4 | A | E6-4 items 1 and 2, item 3's heading T-KE-08 and counts T-KE-09 only (the digest, T-KE-10 to T-KE-12 and T-KE-25 are B1), item 4 without the md1 switch, its hint and its group (B2), item 5 | mr-gui screen for Parts 1 to 4 (those parts of them) and the fixture helpers | c6e_seed_rows_preset, c6ep_part1_heading, c6ep_part2_heading, c6ep_part3_heading, c6ep_part4_heading, c6ep_part4_lead, c6ep_part3_lines_screen; the changed tests of "Tests that change" |
| B1 | B | E6-4 item 3 (the digest, the save button, T-KE-10 to T-KE-12 and T-KE-25), E6-5, E6-6 | the plan text and its digest, the save button, the refusal | c6e_payload_digest, c6e_plan_file, c6e_plan_refuses_non_public, c6ep_compare_hint |
| B2 | B | E6-3 items 4 and 6, E6-4 items 3 and 4 (the md1 switch, its hint and its group) | the payload cut at its limits, the md1 card and its switch on screen | c6e_payload_split, c6e_md1_switch, c6ep_md1_switch_hint, c6ep_resume_line_y_gt1, c6ep_payload_blocks_screen, c6ep_md1_switch_screen |
| C1 | C | E6-8 | step 7 titles, one-character mismatch clears the card | c6e_spot_blocks_per_string, c6ep_md1_string_title |
| E1 | docs | E6-13 | errata E-K1 to E-K13 applied to the two spec files named there | none (docs) |
| J1 | joint | E6-10 | the joint check, owed to D-S1, D-S1b, D-S3 | none (not run in this build) |

**Placement notes, decided here as ordering only (no holder-visible text changes); the coordinator confirmed them on 2026-11-22.**
(1) E6-19 puts "the record" in phase C. The step record keys (E6-9) are built in A2 instead, because the changed
helper `tick_all` (E6-15) ticks Part 1 and chooses T-KE-27, and the save-and-reopen tests that call it would fail
after reopening in A without them. (2) E6-19 puts "the payload cut" in phase A. The cut for y = 1 (numbering 1 to N)
is built in A3; the limits (255 records, 32,734 bytes, a kit at a time) are first RED in B2 with c6e_payload_split,
which also asserts on the plan files of B1. (3) c6e_seed_rows_preset sits in A4, where the screen's Part 1 rows are built (RED there: the screen shows no Part 1
rows); its clause "no plan file holds anything of them" is added to the same function in B1's RED commit and fails there,
because no plan file exists yet (B1's RED run also runs this row). Placed in B2 it would be born green (review r1 I-6). (4) Between A2 and C1 step 7 keeps its per-ticked-string blocks (a card tick stores each of its
strings, E6-14 item 7), so an extra or md1 string's block has an interim title until C1.

## Test seams

- **The plate source.** Step 6's list is built from a plate source with `api::record_plates` as the default, as the
  existing step 6 does (rw#170 plan, "The plate source of step 6"); c6e_plan_refuses_non_public and c6e_payload_split pass a
  source that returns chosen strings. Two pure functions are added beside `engrave_groups` (late.rs) and tested
  directly: the Part 1 rows from (mr's Minted stdout lines, the kit cards, each seed's make, the draft's `hot` block), and
  the payload cut over a list of (kit, kind, strings). c6e_seed_rows_bmo, c6e_hot_kit_tiles (both kit-line variants) and
  c6ep_hint_no_holder (a plain "Kit" card) call the first on the literal lines their cells quote (c6e_seed_rows_bmo's are
  mr's own Minted lines for a drawn seed B, a record seed D and root 1, copied from mr's output at the pinned mr-codec,
  not typed from memory), with the kit cards of `bmo_minted()` (a plain card made with `plain: true`); c6e_payload_split's
  six-kit, seventeen-kit and two-kit cases call the cut directly; its owner-heir cases go through `preset_minted()` with a
  plate source (150 strings per seat; and 255 strings for seat @1, the seat of Ann's key P (`support/c69.rs:106`
  `choose_seat_seed(1, 'P')`), which makes Ann's kit the 256-record kit). The model wires both functions; no other seam.
- **The save dialog.** c6e_plan_file uses the same test hook the built "Save as text file…" tests use (the replace
  question Q-31 and the failure text Q-32 are the built ones); the file goes to a fresh temp folder per test.
- **Fixtures.** The owner-heir fixture of c69_engrave_list (Ann with seed B, Ben with seed P); the Creator-only set of
  `s6_creator_only_kit_save_holds_extra_plates` (file `crates/refugium-view/tests/create_menu.rs`); the Build my own
  fixture `bmo_ready` of `create_6_9_behaviour.rs`. A test's expected strings are the spec's literals, never computed
  from the code under test, except the digest, which is computed by calling `mr_codec::sitting::sealed::format_hash`
  on `public_data_hash(&records, false)` as c6e_payload_digest says.
- **The digest vectors.** c6e_payload_digest's vector test uses the `S-A` and `S-J` values printed in E6-16. E6-6 also
  names `S-I` (`mnemonic-engrave` `crates/me-cli/testdata/sysw_vectors.json`, record and hash fields); the builder copies
  `S-I`'s record and expected hash from that file at aa1bc2db and does not compute it (the spec gives no `S-I` literal).
- **Safety.** Every mr-gui test runs with `env -u DISPLAY -u WAYLAND_DISPLAY` and `/scratch/cache/fakebin` first in PATH.
  Toolchain: `nix develop .# -c cargo ...`; always `--locked`; `cargo nextest run --locked --build-jobs 6 -j 6`; never
  `--release`; its own target directory.

## Rows (RED rows, each shown failing before it passes)

Columns: row | phase | where | step | expected | RED fails because. `E6-16` means the row's Rule cell in the spec, verbatim, and
nothing else. A `c6ep_` row (Q1 ruling, below) has `T-KE-<id>: "<the text>"` as its expected cell: the E6-11 text
verbatim, then its place in parentheses; a `_screen` row (review r3 I-2) also says there what its test asserts on screen,
the screen half of a model row. The gate compares the text with the spec.

| row | phase | where | step | expected | RED fails because |
|---|---|---|---|---|---|
| c6e_rows_per_card | A | model | A1 | E6-16 | rw#170 lists one row per string (six rows) |
| c6e_card_copies | A | model | A1 | E6-16 | no card numbering exists |
| c6e_seed_rows_bmo | A | model | A2 | E6-16 | no Part 1 rows exist |
| c6e_seed_rows_count | A | model | A2 | E6-16 | Done counts only Part 3 and has no Part 4 choice |
| c6e_extra_plates_listed | A | model | A2 | E6-16 | rw#170 step 6 lists kit tiles only and omits the extra mk1 plates |
| c6e_untick_clears_end | A | model | A2 | E6-16 | no Part 4 choice exists to clear |
| c6e_step_record_keys | A | model | A2 | E6-16 | the record has no "seeds", "md1" or "end" keys (A2 builds the switch's state and setter in the model, no card and no screen; B2 builds the md1 card and the switch on screen) |
| c6e_old_record_resave | C | model | C2 | E6-16 | folded in review rw#176 (s1 I-1, option b): the old record's resave clears the flags; Continue opens step 6; the wait names Engrave (the row lives in refugium-view create_6_9) |
| c6e_wait_file_engrave | C | model | C2 | E6-16 | folded in review rw#176 r2 (I-2): the saved-file wait names the first undone step, not "First address" (the row lives in refugium-view create_6_9) |
| c6e_wait_file_register | C | model | C2 | E6-16 | folded in review rw#176 r2 (I-2): the saved-file wait names the first undone step, not "First address" (the row lives in refugium-view create_6_9) |
| c6e_wait_file_bmo | C | model | C2 | E6-16 | folded in review rw#176 r2 (I-2): the saved-file wait names the first undone step, not "First address" (the row lives in refugium-view create_6_9) |
| c6e_handshake_line | A | model | A3 | E6-16 | no T-KE-20 line exists |
| c6e_resume_line | A | model | A3 | E6-16 | no T-KE-23 line exists |
| c6e_kit_complete | A | model | A3 | E6-16 | no T-KE-24 line exists |
| c6e_hot_kit_tiles | A | model | A3 | E6-16 | the kit line with a `hot child` entry reads plain: zero tiles (its clause "and they are in the plan" is added to the same function in B1's RED commit, failing there because no plan exists) |
| c6e_payload_digest | B | model | B1 | E6-16 | no digest is computed |
| c6e_plan_file | B | gui | B1 | E6-16 | there is no "Save the kit payload plan…" button |
| c6e_plan_refuses_non_public | B | model | B1 | E6-16 | a non-public string would be written to the plan |
| c6e_payload_split | B | model | B2 | E6-16 | there is one payload whatever the size (a model test: its step 6 clauses read the model's Part 2 and Part 3; the screen half is c6ep_payload_blocks_screen) |
| c6e_md1_switch | B | model | B2 | E6-16 | no md1 card exists in the list or the plan (a model test; the switch on screen is c6ep_md1_switch_screen) |
| c6e_seed_rows_preset | A | gui | A4 | E6-16 | the preset step 6 screen shows no Part 1 rows (its plan clause is added in B1's RED commit and fails there: no plan file exists) |
| c6e_spot_blocks_per_string | C | model | C1 | E6-16 | an extra card's block has no T-KE-32 title |
| c6ep_part1_heading | A | gui | A4 | T-KE-02: "Seed plates (MS1)" (Part 1 heading) | the step 6 screen has no such Part 1 heading (the text is in no source file at main) |
| c6ep_hint_no_holder | A | model | A2 | T-KE-07: "its holder" (Part 1 `<holder>`, a kit with no person) | a kit with no row title gets no Part 1 hint line with this holder |
| c6ep_part2_heading | A | gui | A4 | T-KE-08: "The kit payload" (Part 2 heading) | the step 6 screen has no Part 2 heading (the text is in no source file at main) |
| c6ep_payload_counts | A | model | A3 | T-KE-09: "<N> cards, <R> records." (Part 2 counts) | no payload counts line exists (y = 1) |
| c6ep_part3_heading | A | gui | A4 | T-KE-13: "Public cards" (Part 3 heading) | the step 6 screen has no such Part 3 heading (the text is in no source file at main) |
| c6ep_md1_switch_hint | B | gui | B2 | T-KE-22: "Optional. Off: the kit payload leaves it out. On: it is the last card, and Engrave can be done without it." (Part 3 switch hint) | no md1 switch hint exists |
| c6ep_compare_hint | B | gui | B1 | T-KE-25: "The SeedHammer's kit list shows each card as this list does: the same card number, kind, begins and ends. If any of them differs, stop and tick nothing more: this SeedHammer and Refugium Wallet disagree." (Part 2, under the payloads) | no compare hint is shown under the payload blocks |
| c6ep_part4_heading | A | gui | A4 | T-KE-28: "After the last plate" (Part 4 heading) | the step 6 screen has no Part 4 heading (the text is in no source file at main) |
| c6ep_part4_lead | A | gui | A4 | T-KE-29: "After the last plate, have mr-sitting write the wipe payload over the kit payload. Until then keep the SeedHammer unplugged and in your custody, and wipe it first if it will leave your custody." (Part 4 lead) | the step 6 screen has no Part 4 lead (the text is in no source file at main) |
| c6ep_md1_string_title | C | model | C1 | T-KE-33: "The (0, 0) md1 card, string <i> of <n>" (step 7 block title, an md1 string) | the md1 card's string block has the interim title of A2, not this title |
| c6ep_resume_line_y_gt1 | B | model | B2 | T-KE-36: "Next: kit payload <x>, card <k> of <N>, <the row's title>. On the SeedHammer, with kit payload <x> loaded, start at card <k>." (Part 3, the resume line, y > 1) | no payload-numbered resume line exists (y > 1 is first reachable with the cut limits of B2) |
| c6ep_part3_lines_screen | A | gui | A4 | T-KE-20: "Card <k> of <N>: <kind>, begins <first 8>, ends <last 4>" (Part 3 handshake line; on screen, owner-heir fixture: each of the four Part 3 rows shows its c6e_handshake_line line under its title; after pressing the ticks of cards 1 and 2, c6e_resume_line's T-KE-23 line shows above the groups; with Ann's Part 1 row and her two Part 3 rows ticked on screen, T-KE-24 for Ann's kit shows under Ann's group and under no other) | the step 6 screen draws no handshake, resume or kit complete line (A3 builds them in the model only) |
| c6ep_payload_blocks_screen | B | gui | B2 | T-KE-34: "Kit payload <x> of <y>: <N> cards, <R> records." (Part 2 counts, y > 1; on screen, owner-heir fixture with c6e_payload_split's plate source of 150 mk1 strings per seat: two Part 2 blocks, `Kit payload 1 of 2: 2 cards, 151 records.` and `Kit payload 2 of 2: 2 cards, 151 records.`, each with its own Payload Digest and T-KE-11 button; through c6e_plan_file's save hook the first block's button writes `…-1.txt` and the second's `…-2.txt`; Ben's card row shows a T-KE-35 line starting `Kit payload 2, card 1 of 2: mr1`) | the step 6 screen shows one Part 2 block whatever the size |
| c6ep_md1_switch_screen | B | gui | B2 | T-KE-26: "Untick every public card first: the card numbers on the steel would change." (Part 3 switch, disabled reason; on screen, owner-heir fixture: the T-KE-19 switch shows off and enabled, with no T-KE-21 group; pressing it shows the T-KE-21 group last, with one MD1 row; pressing it again removes the group; after pressing card 1's tick the switch is disabled, T-KE-26 shows, and pressing the switch leaves it off) | no md1 switch is on the step 6 screen (A2 built its state in the model only) |
| OWED rw170-step6-omits-extra-mk1-plates | A | model | A2 | the Creator-only fixture's step 6 lists "Extra mk1 plate for seat @0" and "Extra mk1 plate for seat @1", each a counted row (the same run as c6e_extra_plates_listed), and step 7 has their blocks (the same run as c6e_spot_blocks_per_string); owed grade I, `C:agent-reports/spec-kit-S4.md#i-1` | rw#170 step 6 lists kit tiles but omits the extra mk1 plates |

The OWED row is closed by the GREEN commits of A2 (step 6) and C1 (step 7); it has no test function of its own, so no
function carries its id.

FILTER A refugium-view create_6_engrave 13 c6e_rows_per_card c6e_card_copies c6e_seed_rows_bmo c6e_seed_rows_count c6e_extra_plates_listed c6e_untick_clears_end c6e_step_record_keys c6e_handshake_line c6e_resume_line c6e_kit_complete c6e_hot_kit_tiles c6ep_hint_no_holder c6ep_payload_counts
FILTER A mr-gui create_6_engrave_behaviour 7 c6e_seed_rows_preset c6ep_part1_heading c6ep_part2_heading c6ep_part3_heading c6ep_part4_heading c6ep_part4_lead c6ep_part3_lines_screen
FILTER B refugium-view create_6_engrave 5 c6e_payload_digest c6e_plan_refuses_non_public c6e_payload_split c6e_md1_switch c6ep_resume_line_y_gt1
FILTER B mr-gui create_6_engrave_behaviour 5 c6e_plan_file c6ep_compare_hint c6ep_md1_switch_hint c6ep_payload_blocks_screen c6ep_md1_switch_screen
FILTER C refugium-view create_6_engrave 2 c6e_spot_blocks_per_string c6ep_md1_string_title
FILTER C refugium-view create_6_9 4 c6e_old_record_resave c6e_wait_file_engrave c6e_wait_file_register c6e_wait_file_bmo

The run of a FILTER is `nix develop .# -c cargo nextest run --locked --build-jobs 6 -j 6 -p <crate> --test <file> <names>`;
at a step's RED run only that step's rows exist: name just those, the count printed equals their number and each is seen failing; the FILTER's full number is checked at the phase's last GREEN.

## Tests that change (files at main; each with its phase; new expected values are E6-15's)

| file | test | phase | new expected |
|---|---|---|---|
| crates/mr-gui/tests/create_6_9_behaviour.rs | c69_engrave_list | A | E6-15 row 1 (A1: its row titles and tick names only, "Ann's kit, the card", "Ann's kit, key P", ...; A4: the rest) |
| crates/refugium-view/tests/create_6_9.rs | c69_engrave_label_optional | A | E6-15 row 2 (A1: the label row last in the Creator's group as a card row; A2: done with it unticked once T-KE-27 is chosen) |
| crates/refugium-view/tests/create_6_9.rs | c69_engrave_rows_per_string | A | deleted; replaced by c6e_rows_per_card |
| crates/refugium-view/tests/create_6_9.rs | c69p_b_engrave_done, c69_rail_locked_reason | A | done needs every counted row and a Part 4 choice (c69_rail_locked_reason: A1 four card rows, A2 Part 1 rows and the Part 4 choice) |
| crates/refugium-view/tests/create_6_9.rs | c69p_b_heads | A | the intro is T-KE-01 |
| crates/refugium-view/tests/create_6_9.rs | c69_spotcheck_one_char | C | the card tick is cleared, and the Part 4 choice with it |
| crates/refugium-view/tests/create_6_9.rs | c69_untick_engraved_resets_spot | C | unticking a card gives every block of its strings new ranges and empty fields |
| crates/refugium-view/tests/create_6_9.rs | c69_done_chain_untick_engrave, c69p_b_step_record_replaced | A | the same, ticking cards, Part 1 rows and the Part 4 choice; the record holds "seeds", "md1" and "end" |
| crates/refugium-view/tests/create_6_9.rs | c69_misengraved_saved_reopen | C | the same, and the mismatch of one character clears the card tick (needs step 7 of C1) |
| crates/mr-gui/tests/create_6_9_behaviour.rs | c69_ticks_saved_reopen | A | as tick_all before the save; Part 1 ticks and the Part 4 choice as saved after reopen |
| crates/refugium-view/tests/create_6_9.rs | tick_all | A | ticks every counted row of Parts 1 and 3 and chooses T-KE-27 (helper) |
| crates/mr-gui/tests/common/mod.rs | c69_reach_step9 | A | as tick_all, then as today |
| crates/mr-gui/tests/create_6_9_behaviour.rs | open_step8, c69_closing_bmo_block | A | as tick_all before opening the next step (open_step8 is a helper; c69_closing_bmo_block ticks every counted row of Parts 1 and 3 and chooses T-KE-27 through the model, no bridge callback for Part 1 or Part 4 existing before A4) |
| crates/refugium-view/tests/save_file.rs | sl5_step_record_saved_on_tick | A | as tick_all; the record holds "seeds", "md1" false and "end" "wiped" |

Fixtures that exist and are used unchanged: `s6_creator_only_kit_save_holds_extra_plates` (`crates/refugium-view/tests/create_menu.rs`).
Each existing test's `fn` is checked by the gate against main.

## Coverage map, by spec section and item

Tags: a spec TRACE row, `CHG:<a test of the table above>`, `OWED:<id>`, `DEP:<D-id>` (the contract of another spec, checked at J1),
`ERR` (errata step E1), `NOTE` (no behaviour: a statement of scope or reason).

| item | rows |
|---|---|
| E6-3.1 | c6e_seed_rows_bmo, c6e_seed_rows_preset, c6e_hot_kit_tiles |
| E6-3.2 | c6e_rows_per_card, c6e_card_copies, c6e_hot_kit_tiles |
| E6-3.3 | c6e_extra_plates_listed, OWED:rw170-step6-omits-extra-mk1-plates |
| E6-3.4 | c6e_md1_switch, c6ep_md1_switch_screen |
| E6-3.5 | c6e_rows_per_card |
| E6-3.6 | c6e_payload_split, c6ep_payload_blocks_screen |
| E6-3.7 | CHG:c69_engrave_label_optional |
| E6-4.1 | CHG:c69p_b_heads |
| E6-4.2 | c6e_seed_rows_preset, c6e_seed_rows_bmo, c6ep_part1_heading, c6ep_hint_no_holder |
| E6-4.3 | c6e_plan_file, c6e_payload_digest, c6e_payload_split, c6ep_part2_heading, c6ep_payload_counts, c6ep_compare_hint, c6ep_payload_blocks_screen |
| E6-4.4 | c6e_handshake_line, c6e_resume_line, c6e_kit_complete, c6e_md1_switch, c6e_extra_plates_listed, c6ep_part3_heading, c6ep_md1_switch_hint, c6ep_resume_line_y_gt1, c6ep_part3_lines_screen, c6ep_md1_switch_screen |
| E6-4.5 | c6e_untick_clears_end, CHG:c69_engrave_list, c6ep_part4_heading, c6ep_part4_lead |
| E6-4.6 | c6e_seed_rows_count |
| E6-4.7 | c6e_seed_rows_count, CHG:c69p_b_engrave_done |
| E6-5.1 | c6e_plan_file |
| E6-5.2 | c6e_plan_file |
| E6-5.3 | c6e_plan_refuses_non_public |
| E6-5.4 | c6e_plan_file |
| E6-6 | c6e_payload_digest |
| E6-7.1 | c6e_resume_line, CHG:c69_ticks_saved_reopen |
| E6-7.2 | CHG:c69_done_chain_untick_engrave |
| E6-7.3 | c6e_untick_clears_end |
| E6-7.4 | c6e_untick_clears_end |
| E6-8.1 | c6e_spot_blocks_per_string, c6ep_md1_string_title |
| E6-8.2 | c6e_spot_blocks_per_string |
| E6-8.3 | CHG:c69_spotcheck_one_char, CHG:c69_untick_engraved_resets_spot, CHG:c69_misengraved_saved_reopen |
| E6-9 | c6e_step_record_keys, CHG:c69p_b_step_record_replaced, CHG:sl5_step_record_saved_on_tick |
| E6-10.1 | DEP:D-S1 |
| E6-10.2 | DEP:D-S1 |
| E6-10.3 | DEP:D-S1 |
| E6-10.4 | DEP:D-S1 |
| E6-10.5 | DEP:D-S1b |
| E6-10.6 | DEP:D-S3 |
| E-K1 | ERR |
| E-K2 | ERR |
| E-K3 | ERR |
| E-K4 | ERR |
| E-K5 | ERR |
| E-K6 | ERR |
| E-K7 | ERR |
| E-K8 | ERR |
| E-K9 | ERR |
| E-K10 | ERR |
| E-K11 | ERR |
| E-K12 | ERR |
| E-K13 | ERR |

## Text coverage (each of T-KE-01 to T-KE-37, by the row whose Rule cell or changed test asserts it)

A text id is covered by the TRACE row that quotes its text or its place, by a changed test of E6-15, or (the 11 texts no spec row
and no changed test asserts) by a `c6ep_` row of this plan, added by the coordinator's Q1 ruling of 2026-11-22 (no spec change).
Three `_screen` rows (review r3 I-2) add the screen half of texts a model row asserts; they are keyed T-KE-20, T-KE-26, T-KE-34.
Every text has at least one row; the gate fails otherwise.

| text | rows |
|---|---|
| T-KE-01 | CHG:c69p_b_heads |
| T-KE-02 | c6ep_part1_heading |
| T-KE-03 | CHG:c69_engrave_list |
| T-KE-04 | c6e_seed_rows_preset |
| T-KE-05 | c6e_seed_rows_bmo |
| T-KE-06 | c6e_hot_kit_tiles |
| T-KE-07 | c6ep_hint_no_holder |
| T-KE-08 | c6ep_part2_heading |
| T-KE-09 | c6ep_payload_counts |
| T-KE-10 | c6e_payload_digest |
| T-KE-11 | c6e_plan_file |
| T-KE-12 | c6e_plan_file |
| T-KE-13 | c6ep_part3_heading |
| T-KE-14 | c6e_rows_per_card |
| T-KE-15 | c6e_rows_per_card |
| T-KE-16 | c6e_extra_plates_listed |
| T-KE-17 | c6e_md1_switch |
| T-KE-18 | c6e_extra_plates_listed |
| T-KE-19 | c6e_md1_switch, c6ep_md1_switch_screen |
| T-KE-20 | c6e_handshake_line, c6ep_part3_lines_screen |
| T-KE-21 | c6e_md1_switch, c6ep_md1_switch_screen |
| T-KE-22 | c6ep_md1_switch_hint |
| T-KE-23 | c6e_resume_line, c6ep_part3_lines_screen |
| T-KE-24 | c6e_kit_complete, c6ep_part3_lines_screen |
| T-KE-25 | c6ep_compare_hint |
| T-KE-26 | c6e_md1_switch, c6ep_md1_switch_screen |
| T-KE-27 | c6e_seed_rows_count |
| T-KE-28 | c6ep_part4_heading |
| T-KE-29 | c6ep_part4_lead |
| T-KE-30 | c6e_step_record_keys |
| T-KE-31 | c6e_plan_refuses_non_public |
| T-KE-32 | c6e_spot_blocks_per_string |
| T-KE-33 | c6ep_md1_string_title |
| T-KE-34 | c6e_payload_split, c6ep_payload_blocks_screen |
| T-KE-35 | c6e_payload_split, c6ep_payload_blocks_screen |
| T-KE-36 | c6ep_resume_line_y_gt1 |
| T-KE-37 | c6e_payload_split |

COUNTS rows=22 prows=14 owed=1 texts=37 changes=17 items=46

## Open points

None. Q1 (11 texts with no asserting row) was ruled by the coordinator on 2026-11-22: no spec change; the plan adds the 11
`c6ep_` rows. The author's ordering decisions (1) to (4) were confirmed as written. Review r3 I-2 (architect ruling,
2026-11-22) added the three `_screen` rows, so a step's screen work cannot be absent with every row green.

## Steps (commit order)

Worktree and branch: see "Build base". Each RED commit message pastes the failing line; each GREEN commit message pastes
the one gate run's grep counts.

- S0: branch, merge of the plan branch, the gate script run once to a file as the baseline (`cargo nextest run --locked`
  count recorded; the plan's gate green).
- A1 RED, GREEN: refugium-view and mr-gui's row binding (`crates/mr-gui/src/create_round/late.rs` and the
  `toggle-engraved` callback: a row is one card, its tick sets or clears every string of the card through the unchanged
  per-string `set_engraved(kit, string, on)`, E6-14 item 7; the callback keeps its (kit, string) arguments, the row's
  `string` being its card's first string). Step 6 list as cards, the tile of kind MS1 makes no row, each kit's MR1 card is
  its own row, numbering card k of N (y = 1). `engrave_rows()` keeps one entry per string (step 7 and the record read it);
  the card list is `engrave_list()` and `engrave_groups` themselves (one row per card, `string` its first string, a new field
  `strings` all of them), and `engrave_rows()` is rebuilt from a private per-string builder; a card row is ticked, and counts
  for Done, only when every one of its `strings` is in `engraved` (c69p_b_engrave_done unticks one string of a key card
  through the unchanged `set_engraved` and must still see step 6 not done at A1). Changes: c69_engrave_label_optional, deletion of c69_engrave_rows_per_string,
  c69_rail_locked_reason (four card rows), c69_engrave_list (its row titles and tick names only: "Ann's kit, the card",
  "Ann's kit, key P", ...; the rest of E6-15 row 1 in A4).
- A2 RED, GREEN: refugium-view (Part 1 rows, read through a new accessor: `engrave_list()` and the bridge's `engrave-groups` hold Part 3 cards only until A4, so c69_engrave_list stays green at A2 and A3; the rows come from `  ms1 plates: ` and `  root plates: ` lines and the phone wallet seed
  plate; the extra mk1 cards from mr's `extra plate for seat @<j>: ` lines; Part 4 choice; the md1 switch's state and
  setter, no card and no screen; counted rows; record keys). Changes: tick_all, c69_engrave_label_optional,
  c69p_b_engrave_done, c69_rail_locked_reason, c69_done_chain_untick_engrave, c69p_b_step_record_replaced,
  sl5_step_record_saved_on_tick, c69_reach_step9, open_step8, c69_closing_bmo_block.
- A3 RED, GREEN: refugium-view (numbering, T-KE-20, T-KE-23, T-KE-24, kits.rs accepting the `hot child` entry and dropping it).
  Change: c69p_b_heads.
- A4 GREEN only after its changed tests, c6e_seed_rows_preset, its five c6ep heading and lead rows and c6ep_part3_lines_screen
  are RED: the mr-gui
  screen for E6-4 items 1 and 2, item 3's heading T-KE-08 and counts T-KE-09 only (the digest, T-KE-10 to T-KE-12 and
  T-KE-25 are B1), item 4 without the md1 switch, its hint and its group (B2), item 5, and `tests/common/mod.rs`. The T-KE-18 group has
  no screen row: the screen draws `engrave_list()`'s groups as the model gives them (`late.rs` `draw`), and the model row
  c6e_extra_plates_listed asserts that group.
  Changes: c69_engrave_list (the rest of E6-15 row 1), c69_ticks_saved_reopen.
- B1 RED, GREEN: refugium-view (plan text, digest vector test) and mr-gui (the digest, T-KE-10 to T-KE-12, T-KE-25, button,
  dialog, T-KE-31). B1's RED commit also adds the plan clauses to c6e_seed_rows_preset and c6e_hot_kit_tiles; both fail there.
- B2 RED, GREEN: refugium-view (cut at its limits, md1 card) and mr-gui (the two blocks, the md1 switch, its hint and its group;
  its gui rows c6ep_md1_switch_hint, c6ep_payload_blocks_screen, c6ep_md1_switch_screen).
- C1 RED, GREEN: refugium-view (T-KE-32, T-KE-33 titles, the one-character clear of a card). Changes: c69_spotcheck_one_char,
  c69_untick_engraved_resets_spot, c69_misengraved_saved_reopen.
- E1: errata E-K1 to E-K13 in `design/SPEC_create_6_9.md` and `design/SPEC_ui_refugium_wallet.md` (the ids are in the commit message).
- Last: the build lists T-KE-01 to T-KE-37 for WORDING_REVIEW as PROPOSED and any change made, and each new FOLLOWUPS line, in
  its report; they go to the default branch after the merge (no FOLLOWUPS lines inside a PR). The toolkit manual does not
  change (no `mr` or `md-cli` text changes, E6-19 item 5).

## Owed to the build

OWED rw170-step6-omits-extra-mk1-plates A
OWED c6e-build-all-rows-red A
OWED c6e-build-joint-check J

c6e-build-all-rows-red is closed by the last GREEN of phase A when each phase A row has been seen failing in its own step's RED commit message; c6e-build-joint-check by J1.

## Gates

- The plan gate: `SPEC=design/SPEC_create_6_engrave.md scripts/plan-gate-create-6-engrave.sh design/PLAN_create_6_engrave.md`
  (env `SPEC` is required; env `REF` defaults to `origin/main`, the ref where existing tests are looked up). Static, no
  build. `SPEC=design/SPEC_create_6_engrave.md scripts/plan-gate-create-6-engrave.sh --self-test design/PLAN_create_6_engrave.md`
  plants one fault per check; each must fail.
- The spec gate: `scripts/spec-gate-create-6-engrave.sh design/SPEC_create_6_engrave.md` stays green.
- Each build step's GREEN: `cargo nextest run --locked` once to a file and grep it (never `--release`); `ci/code-docs-check.sh`;
  the repo's other CI jobs on the head; the FILTER counts of that phase in `cargo nextest list`.
- Does NOT cover: that a row's expected output is what the spec means (the cell is cited, not compared); that a
  builder's test fails for the reason printed (each RED run shows it); that a plan row's phase placement is right
  beyond the FILTER bookkeeping; layout, colours, spoken forms; a real SeedHammer or `mr-sitting` (J1); that E6-15 lists every
  test that changes; any spec sentence not an item of the coverage map's keys (E6-3 to E6-10 numbered items, E6-6, E6-9, E-K ids).
