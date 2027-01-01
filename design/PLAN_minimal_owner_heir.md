# Plan: the minimal owner-heir journey (MOH)

Status: build plan, slim (no code blocks). Author: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-14.
Spec: `design/SPEC_minimal_owner_heir.md` at rw `spec/minimal-owner-heir` 0868b0d5 and the mr errata
`design/SPEC_mr_sitting.md` E-SIT-73..E-SIT-85 at mr `spec/minimal-owner-heir` 84960c40. Brief: `briefs/plan-moh-1214.md`.
Gate: `scripts/plan-gate-minimal-owner-heir.sh` (stages: rows, coverage, impact, tchange, phases, filters, spec; `all`).
Coverage map: `design/PLAN_minimal_owner_heir-coverage.tsv` (quote, section, row or owner).

Rulings that bind this plan (Brian 2026-12-14): plan and build MOH now; spec review round 3 and the paper heir walk
are waived; the spec at the heads above is the build spec; Brian walks the BUILT binaries (create, kits, owner
restore, heir restore) and the findings are fixed after. The mr-gui path speed ruling applies: no plan review round;
a builder STOPs only on a funds or safety question; wording, layout and naming are decided and logged in the report;
per-step gates run the touched tests, the full suite once per PR; whole-diff review of every class B phase before merge.

Bases. The spec cites rw 9397132f and mr 88a355c6b; both repos moved since (rw origin/main 06ca2b64, 80 commits;
mr origin/master d07a8a379, 50 commits). The spec branches hold docs only, so every cite `repo:path:line@old-sha`
is resolved BY SYMBOL at the new base (a builder greps the name; the line number is a hint). Every file the section 9 rows
name exists at the new bases (checked by the `tchange` stage). Landed work that overlaps MOH and is already in the bases:
rw#318 (later result formats; `check_sitting_receipt` carries RF-G4u) and rw#320 (seed guard: `check_public_record`,
`public_record_refusal_text` in `field_guard.rs`, so most of R-24 exists; the K2 field leg is new).

How a builder uses this plan. One phase = one builder = one repo. Branch from the phase's start (base, or the
dependency's GREEN head). RED commit first: write the rows of the phase table under their exact names, in the file named, plus the
smallest compiling stubs (bodies `todo!()`); run the printed commands and see each fail with the RED observable;
rewrite the phase's tests-that-change (section 4) in the same commit. Then the GREEN commit implements the phase's
spec sections until the printed commands pass and the touched tests pass. The spec is read from the spec branches
(docs-only PRs rw#304 and mr#315; read with `git show origin/spec/minimal-owner-heir:design/SPEC_minimal_owner_heir.md` if not yet merged).
Test function names are the TRACE names of the tables, exactly. Rows named `moh_p_...` (prefix P-) are this plan's own rows
for spec sentences section 11 leaves without a row (the coverage TSV names them).

## 1. Phases

Phase ids: M1..M9 and TK are the mr lane (mr and the toolkit manual); W1..W15 the rw lane; P and J the join phases.
Class B = funds-path or safety code (descriptor, address, signing, PSBT, birth and rescan, payment, node choice, the
sitting's approval, secret display and backup): whole-diff review before merge. Class G = GUI-only or text-only.
Nothing here is waiting on Astra: the pictures (build impact item 15) are the one deferred item (section 5).

| Phase | Repo | Title | Depends on | Lane | Class | Rows | Tests that change | Build impact |
|---|---|---|---|---|---|---|---|---|
| M1 | mr | Titles and short forms (E-SIT-83) | base | mr | G | P-M1, M-35 | T24, T25 | 25 |
| M8 | mr | Root prompt at a terminal (E-SIT-84) | base | mr | G | M-36, M-37 | T26 | 28 |
| M9 | mr | mr-sitting child load page (E-SIT-85) | base | mr | G | M-39 | - | 29 |
| M2 | mr | B3 tip check, B3d, B3w, D11, review-line dates | base | mr | B | M-2, M-3, M-4, M-16, M-28 | T11, T12 | 11 |
| M3 | mr | Owner-heir route skeleton: B2 list, B4 to B6, B5p, B-STOP, B13, B14 | M2 | mr | B | M-5, M-6, M-14, M-15, M-18, M-19, M-21, P-M3 | T13, T14, T15 | 12, 14 |
| M4 | mr | B7, B7h and the B8 page (RAM-only, whole on one screen) | M3 and M1 | mr | B | M-7, M-22, M-23, M-29, M-38, P-M4 | T19 | 10 |
| M5 | mr | B9, B9c, B9m and the status list | M4 | mr | B | M-8, M-9, M-32, M-34, M-40 | - | - |
| M6 | mr | Print path (B8 p), B12 sheet line, B13 purge line | M4 | mr | B | M-24, M-30, P-M6 | - | 14, 17 |
| M7 | mr | B10, B11, l, w, d keys, receipt device and seed item | M5 and M6 | mr | B | M-1, M-10, M-11, M-12, M-13, M-17, M-20, M-25, M-26, M-27, M-31, M-33 | - | 10, 13, 18 |
| TK | tk | Toolkit manual lockstep | M7, M8, M9 | tk | G | - | - | 16 |
| W1 | rw | A1 to A3 and D1 defaults | base | rw-create | G | R-1, R-31, R-2, R-3, R-40 | T4, T5, T16 | 1, 2 |
| W2 | rw | A4 layout, passphrase switch, words_qr | W1 | rw-create | B | R-4, R-22, R-29, R-33, R-34, P-W2 | - | 3 |
| W3 | rw | A5 save at Export, T51, default path | W2 | rw-create | G | R-5, R-39, R-41 | T6, T18 | 4 |
| W4 | rw | A6 approve page, checkpoint C1 | W3 | rw-create | B | R-6, R-7, R-23, R-32 | T7, T8, T10 | 5 |
| W5 | rw | Receipt device/seed acceptance, 0x0011 and 0x0012 records, A8 writers | W4 | rw-create | B | R-36, P-W3, P-W5 | - | 8, 18 |
| W6 | rw | A10 kits page, marks, add-a-kit | W5 | rw-create | G | R-27, R-37, P-W6 | - | 7 |
| W7 | rw | A7 to A9 texts, W1 to W4 texts, W-31 Receive line | W6 | rw-create | G | R-8, R-16, R-17, R-18, R-19, R-25, R-35, R-42 | T9 | 6 |
| W9 | rw | K1 page builder, Show and Print | W7 | rw-create | B | R-9, R-20, R-26, R-47, P-W9 | - | 21 |
| W10 | rw | K2, K3, E18, Receive gating, seed rule | W9 | rw-create | B | R-10, R-11, R-21, R-24, R-28, R-38, P-W10 | - | 7 |
| W11 | rw | R2 node discovery | base | rw-restore | B | R-43, R-44 | T21 | 19 |
| W12 | rw | R3 scan codes, never-scan line, auto-check trigger, rename | W11 | rw-restore | B | R-45, R-46, R-48, R-49, P-W12 | T20 | 20 |
| W8 | rw | Birth core: getblockhash, getblockheader, H(t), code 1 writer and parser | base | rw-restore | B | P-W8a, P-W8b | - | 23 |
| W13 | rw | R4 Watch with A5, month field, scan start, no More | W12, W8 and W5 | rw-restore | B | R-12, R-30, R-50, R-51, R-52, R-62, P-W13, P-W13b | T22 | 22 |
| W14 | rw | Birth state machine, roll-forward, missing-payments line, listsinceblock | W13 | rw-restore | B | R-53, R-63, R-64, R-65, R-66 | - | 32 |
| W15 | rw | R5 device walk: W1r, W1s, W1g, W2r, labels, setup button | W14 and W7 | rw-restore | B | R-13, R-14, R-15, R-54, R-55, R-56, R-57, R-58, R-59, R-60, R-61, P-W15 | T23 | 9, 24, 26, 27, 30, 31 |
| P | rw | Re-pin the mr stack; sitting drivers T1, T17 | M1..M9 landed and W10 | join | B | - | T1, T17 | - |
| J | rw | GUI journey drivers T2, T3 | P and W15 | join | G | - | T2, T3 | - |

Class assignments are conservative (PLAN DECISION 3): every sitting-screen phase that shows or checks a secret
backup (M2..M7) and every phase that writes the approval, a record or a birth is B.

### Phase M1: Titles and short forms (E-SIT-83)

- Repo: mnemonic-refugium (base d07a8a379). Starts from: base. Lane: mr. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 3.2 B8 titles; 12 E-SIT-83; 8 P-pages untouched.
- Tests that change (rewritten in this phase's RED commit): T24, T25.
- Build impact items closed by this phase's GREEN commit: 25.
- Builder notes: mr-codec: `payload::write` accepts `ROOT <n>: OFFLINE PC` (n 1 to 9), `ROOT: OFFLINE PC` above, `SEED <L>: DEVICE`; `blob.rs` accepted titles; the title-letter reader. mr-sitting: B8/B10/B11 page titles and every test and fixture naming a plate title (T25: `sit_core.rs`, `sit_brought.rs`, `steel_tests.rs`, `sit_roots.rs` and the ST-PLAN-W1, ST-BR-10, ST-PL texts). The 19-character case (`ROOT 1: OFFLINE COMPUTER ONLY` on steel) must keep returning ST-FILE-09 (that is the screen title; steel takes the short form).

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| P-M1 | `moh_p_titles_payload_and_blob_short_forms` | mr-codec::codec_tests | crates/mr-codec/tests/sitting.rs | - | payload::write `ROOT 1: OFFLINE PC` Ok today and `ROOT 1: OFFLINE COMPUTER ONLY` Err(ST-FILE-09); `ROOT: OFFLINE PC` accepted by blob | title_fits limit raised for every title (the 19-character case must still fail); blob accepts only the old titles |
| M-35 | `b8_titles_by_destination_and_steel_short_forms` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 2de21b59 | payload::write with `ROOT 1: OFFLINE COMPUTER ONLY` returns ST-FILE-09 (today's 18-character rule); B8 title absent | page title shortened on screen only; steel short form built by cutting at 18 characters (loses the letter); root 10 given a letter |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(moh_p_titles_payload_and_blob_short_forms)$/)'
    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(b8_titles_by_destination_and_steel_short_forms)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M8: Root prompt at a terminal (E-SIT-84)

- Repo: mnemonic-refugium (base d07a8a379). Starts from: base. Lane: mr. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 12 E-SIT-84; 6 E-rows for the mr child prompt.
- Tests that change (rewritten in this phase's RED commit): T26.
- Build impact items closed by this phase's GREEN commit: 28.
- Builder notes: mr-cli only. The piped path is byte-identical (fi3/fi6/fj goldens); M-37 is a GUARD row: it is the existing fi3 pair re-run under the new name, so it passes on the RED commit by design and exists to fail a wrong M8 (see PLAN DECISION 5).

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-36 | `child_root_prompt_ends_at_complete_root` | mr-cli::cli_tests | crates/mr-cli/tests/fi3_root_child.rs | 0150f5f9 | terminal prompt reads to an empty line (today's text) | piped input also ends at a complete root (goldens break) |
| M-37 | `child_root_prompt_pipe_keeps_empty_line_end` | mr-cli::cli_tests | crates/mr-cli/tests/fi3_root_child.rs | 47c4e8d8 | GUARD row: passes when written (piped path unchanged on base); it exists to fail a wrong M8 | prompt change leaks into piped runs |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-cli -E 'test(/(^|::)(child_root_prompt_ends_at_complete_root|child_root_prompt_pipe_keeps_empty_line_end)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M9: mr-sitting child load page (E-SIT-85)

- Repo: mnemonic-refugium (base d07a8a379). Starts from: base. Lane: mr. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 12 E-SIT-85; 5.3 W1 page.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 29.
- Builder notes: mr-sitting `child` subcommand; reuses B8's drawing code (written in M4) only if M4 has landed; otherwise the builder writes the drawing helper in `crates/mr-sitting/src/page.rs` and M4 (later) reuses it. Pty rows use the `mr314-pty-sitting-test-time` pattern.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-39 | `sitting_child_shows_load_page_per_letter` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 57bdad30 | `mr-sitting child` prints today's lines on a terminal | pages drawn on a pipe; Enter does not wipe; second letter shown first |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(sitting_child_shows_load_page_per_letter)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M2: B3 tip check, B3d, B3w, D11, review-line dates

- Repo: mnemonic-refugium (base d07a8a379). Starts from: base. Lane: mr. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.2 B3, B3d, B3w; 2 D11.
- Tests that change (rewritten in this phase's RED commit): T11, T12.
- Build impact items closed by this phase's GREEN commit: 11.
- Builder notes: Class B because the tip anchors the approval. All presets with a lock get B3 (D11).

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-2 | `moh_b3_enter_confirms_approved_tip` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/tipcheck/tests.rs | 87066e08 | HEIGHT_ASK is printed before Enter is read (stub: the B3 screen) | Enter reads as an empty height and the sitting uses 0 |
| M-3 | `moh_b3_edit_asks_and_doubts` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/tipcheck/tests.rs | 136aefb2 | `e` not known at B3; B3d line absent | B3d asks y/n for a typed value that fits; the doubts run on Enter |
| M-4 | `moh_b3w_stale_and_soon_lines` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/tipcheck/tests.rs | 7b8b0bc5 | warning screens show today's full text (not the one-line forms) | KEEP APPROVED LOCKS accepted in lower case; `stop` returns 0 and delivers |
| M-16 | `moh_tipcheck_prefilled_for_any_lock` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/tipcheck/tests.rs | d8d35a3a | a non-owner-heir lock policy asks HEIGHT_ASK, not B3 | B3 only on preset owner-heir |
| M-28 | `moh_review_line_shows_dates_not_unix` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | fb979c10 | review line still holds two Unix numbers | date in the local zone; one of the two numbers left |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(moh_b3_enter_confirms_approved_tip|moh_b3_edit_asks_and_doubts|moh_b3w_stale_and_soon_lines|moh_tipcheck_prefilled_for_any_lock|moh_review_line_shows_dates_not_unix)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M3: Owner-heir route skeleton: B2 list, B4 to B6, B5p, B-STOP, B13, B14

- Repo: mnemonic-refugium (base d07a8a379). Starts from: M2. Lane: mr. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.2 B1, B2, B4, B5, B5p, B6, B-STOP, B13, B14; 7 sitting rows.
- Tests that change (rewritten in this phase's RED commit): T13, T14, T15.
- Build impact items closed by this phase's GREEN commit: 12, 14.
- Builder notes: T14: `tests/common/drive.rs` keeps today's prompts for other presets; the owner-heir arm answers B1 to B14 with B3 before B2.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-5 | `moh_b5_no_dice_complete_screen` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 1705de43 | `Dice entry complete` is shown; B5 line lacks `Hand-checkable dice:` | screen dropped but the line text unchanged |
| M-6 | `moh_no_passphrase_question` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 8e8ab3aa | the passphrase question `Use a BIP39 passphrase` is asked | question skipped for every route (breaks M-19) |
| M-14 | `moh_stop_question_text` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 51bceb5e | STOP_Q is today's longer text (T13 STOP_Q constant) | text changed but `stop` returns 0 not 130 |
| M-15 | `moh_deliver_one_screen_and_end_line` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 085a4a1c | two deliver screens appear | B14 gets B-STOP; result check line dropped |
| M-18 | `moh_b14_no_stop_after_delivery` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 7aeb7293 | B14 shows B-STOP after Enter on B13 (today's behaviour) | Ctrl-Q after delivery changed too |
| M-19 | `moh_passphrase_switch_on_grown_seed_asked` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | a88e6570 | no hidden passphrase entry after the last roll for a switched-on grown seed | root 1 asked; entry asked before the last roll; empty accepted |
| M-21 | `moh_b2_backup_list` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | df830dd4 | no start list; today's `Prepare for the sitting` text | root 1 line shown when both seeds are Drawn |
| P-M3 | `moh_p_b4_b5p_b6_lines` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | - | B4, B5p and B6 lines carry today's texts; empty passphrase accepted without refusal | B6 shown before the wallet check passes; B5p text shows the passphrase |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(moh_b5_no_dice_complete_screen|moh_no_passphrase_question|moh_stop_question_text|moh_deliver_one_screen_and_end_line|moh_b14_no_stop_after_delivery|moh_passphrase_switch_on_grown_seed_asked|moh_b2_backup_list|moh_p_b4_b5p_b6_lines)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M4: B7, B7h and the B8 page (RAM-only, whole on one screen)

- Repo: mnemonic-refugium (base d07a8a379). Starts from: M3 and M1. Lane: mr. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.2 B7, B7h, B8.
- Tests that change (rewritten in this phase's RED commit): T19.
- Build impact items closed by this phase's GREEN commit: 10.
- Builder notes: T19: `SEED_P_NOTE` and `VIEWER_ONE` stay for every other route; an owner-heir approval never shows the print question. Page is RAM-only: no file in any listing at B8 (P-M4).

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-7 | `moh_b7_one_form_question` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 4b337ff2 | B7 asks today's per-item paper/steel questions | hand typed at B7 skips B7h |
| M-22 | `moh_b7_cannot_print_form` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | e18953dd | line mode still offers the page form | page form offered with no RAM folder |
| M-23 | `moh_b8_page_and_hand_lines` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 79c5bd81 | B8 prints today's viewer line and RAM file; no photo line | `p` offered with no default printer |
| M-29 | `moh_b8_page_whole_on_one_screen` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | e620b928 | page not drawn whole (today's record screen); a smaller terminal shows a part page | minimum size too large for a phone-size terminal, or part page shown |
| M-38 | `b8_root_page_has_no_compact_seedqr` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 55513bad | root 1's page holds two QRs with `words_qr` true | words QR removed from seed C's page too |
| P-M4 | `moh_p_b8_page_ram_only` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | - | no B8 page: title, ms1 string groups and root fingerprint missing; `r` lists roll-to-bit lines; no RAM file written | file written then deleted at B9 (the folder listing then shows it during B8) |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(moh_b7_one_form_question|moh_b7_cannot_print_form|moh_b8_page_and_hand_lines|moh_b8_page_whole_on_one_screen|b8_root_page_has_no_compact_seedqr|moh_p_b8_page_ram_only)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M5: B9, B9c, B9m and the status list

- Repo: mnemonic-refugium (base d07a8a379). Starts from: M4. Lane: mr. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.2 B9, B9c, B9m.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: none.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-8 | `moh_b9_readback_without_written_correctly` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 47e6505a | `written correctly?` is asked and a match needs Enter | match accepted for the words QR |
| M-9 | `moh_b9m_menu_line` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 41223992 | B9m shows today's SI-MM text | `f` offered where SI-MM offers none |
| M-32 | `moh_b7h_hand_form_and_b9_checks_it` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | abbbe8d7 | B7h absent; B9 accepts either form | other-form entry counted as a mismatch |
| M-34 | `moh_b9c_names_check_and_lists_status` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 37af6912 | after a match no B9c screen; status list absent | list shows `checked` for a copy only backed up |
| M-40 | `moh_steel_to_paper_makes_b8_b9_b9c` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | 79dd2b64 | the record screen's "written correctly?" after SI-SF `f` | B7h asked per backup; B7's form left as paper after the fallback |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(moh_b9_readback_without_written_correctly|moh_b9m_menu_line|moh_b7h_hand_form_and_b9_checks_it|moh_b9c_names_check_and_lists_status|moh_steel_to_paper_makes_b8_b9_b9c)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M6: Print path (B8 p), B12 sheet line, B13 purge line

- Repo: mnemonic-refugium (base d07a8a379). Starts from: M4. Lane: mr. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.2 B8 p, B12, B13; 7 print refusals.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 14, 17.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-24 | `moh_b12_line` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | e8878fe6 | B12 shows today's SI-PHOTO question | `sheet` writes a RAM file |
| M-30 | `moh_b8_print_pipes_pdf_and_purges` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 9e4f3787 | no `p` key; no lp seam | ms1 string in lp's argv; purge skipped after a failed print; `p` offered on the stick |
| P-M6 | `moh_p_b13_purge_failure_line` | mr-sitting::bin/mr-sitting | crates/mr-sitting/src/session/moh_tests.rs | - | B13 shows no purge-failure line for a failed `cancel` | line shown when the purge succeeded |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(moh_b12_line|moh_b8_print_pipes_pdf_and_purges|moh_p_b13_purge_failure_line)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase M7: B10, B11, l, w, d keys, receipt device and seed item

- Repo: mnemonic-refugium (base d07a8a379). Starts from: M5 and M6. Lane: mr. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.2 B10, B11, B-footer; 3.3 receipt.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 10, 13, 18.
- Builder notes: Receipt `seeds[].device` and a grown seed B's own `seed` item: rw's `check_sitting_receipt` accepts exactly that (W5); the two sides meet in P.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| M-1 | `moh_sitting_owner_heir_screen_order` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 03b9d14f | route order is today's B2-then-B3 with the per-item questions | B3 after B2; B10 before seed B's own check |
| M-10 | `moh_b10_compactseedqr_and_fingerprint` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 966528cd | no B10 screen (today's grown-key words screen) | QR drawn from the words QR bytes of another seed; fingerprint of root 1 shown |
| M-11 | `moh_b10_d_line` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | b7d55ece | `d` unknown at B10 | `d` ends the sitting |
| M-12 | `moh_b11_heir_qr_enter_skips` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 3be0e67e | no B11 screen | Enter records `load later` |
| M-13 | `moh_drawn_owner_seed_gets_backup_then_qr` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 3aa0aab4 | seed B's QR shown before its own backup | Drawn owner seed gets no backup |
| M-17 | `moh_steel_and_both_order` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 16863a16 | steel and both order is today's | B11 before the steel read-back of root 1 |
| M-20 | `moh_b10_b11_passphrase_lines` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | a70e74d9 | B10 line has no passphrase variant | fingerprint without passphrase shown |
| M-25 | `moh_b10_footer_w_toggles` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | a9909c6b | footer text absent; `w` unknown | `w` leaves the screen |
| M-26 | `moh_esc_keeps_step_list` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | c10704ef | Esc opens B-STOP (T-rule) on a new screen | Ctrl-Q opens B-STOP |
| M-27 | `moh_stop_questions_warn_exposed_seed` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | bdd7ac7c | `?` has no wipe sentence after a QR is shown | sentence also before any QR is shown |
| M-31 | `moh_b8_words_qr_only_when_on` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | c7f04b6d | B9 on-line and B11 on-`?` texts absent; no second QR | CompactSeedQR of another seed; B9 accepts the words QR |
| M-33 | `moh_b10_load_later_makes_seed_b_backup` | mr-sitting::sitting_tests | crates/mr-sitting/tests/moh_pty.rs (module of tests/all.rs) | 070535e2 | `l` unknown; the receipt has no `device` or `seed` item | `l` on a Drawn seed makes a second backup |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    cargo nextest run --locked -p mr-sitting -E 'test(/(^|::)(moh_sitting_owner_heir_screen_order|moh_b10_compactseedqr_and_fingerprint|moh_b10_d_line|moh_b11_heir_qr_enter_skips|moh_drawn_owner_seed_gets_backup_then_qr|moh_steel_and_both_order|moh_b10_b11_passphrase_lines|moh_b10_footer_w_toggles|moh_esc_keeps_step_list|moh_stop_questions_warn_exposed_seed|moh_b8_words_qr_only_when_on|moh_b10_load_later_makes_seed_b_backup)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase TK: Toolkit manual lockstep

- Repo: mnemonic-toolkit (base: its master head at start). Starts from: M7, M8, M9. Lane: tk. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 10 items 16, 28, 29 (manual parts), E-MOH-11.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 16.
- Builder notes: Repo `/scratch/code/shibboleth/mnemonic-toolkit` (own worktree). Files `docs/manual/src/40-cli-reference/46-mr-sitting.md`, `45-mr.md`, `docs/manual/src/30-workflows/37-wallet-export.md`. Gate = the `manual` CI job incl. the doc-flag-lint mutation test, run as green CI on the head (no local replacement). No flag changes: printed text only; the Coldcard sentence of E-MOH-11.

No row of its own; its checks are the drivers and gates named in the notes.

### Phase W1: A1 to A3 and D1 defaults

- Repo: refugium-wallet (base 06ca2b64). Starts from: base. Lane: rw-create. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 3.1 A1, A2, A3; 2 D1.
- Tests that change (rewritten in this phase's RED commit): T4, T5, T16.
- Build impact items closed by this phase's GREEN commit: 1, 2.
- Builder notes: T16 `w2_make_defaults` and T4 are rewritten here; T5 reverses (first launch shows no dialog).

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-1 | `moh_a4_every_preset_seeds_default_by_kind` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | 000d55c7 | assert_eq on the Creator row: left `Draws`, right `Grown` (default_for ignores the card) | default_for returns Grown for every kind, or only on owner-heir; the Cosigner and Build-my-own legs fail it |
| R-31 | `moh_d1_quorum_presets_default_by_kind` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | a88fd1b1 | assert_eq on 2of3-heir Creator row: left `Draws`, right `Grown` | Emergency or Cosigner rows made Grown; the 3of5-2heirs four Cosigner rows catch it; a row locked against change catches 'a holder can change any row' |
| R-2 | `moh_a1_first_launch_shows_no_intro` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 981ec11d | window shows the intro dialog on first launch (assert !intro_open fails) | dialog hidden by deleting it: the How Refugium works leg opens nothing; or intro_seen no longer written |
| R-3 | `moh_a3_preset_defaults_names_and_passes_step_3` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | c9d56938 | Continue from step 2 lands on step 3 (assert current step == 4 fails); names are not Owner and Heir | step 3 removed from the tab bar, or Back from step 4 resets the names |
| R-40 | `moh_a2_owner_heir_preselected` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | b6aa0daf | Continue is disabled at first view and the pick-first line shows | preselect made by pressing the card (state changes, focus ring does not); another card then shows the wrong line |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_a4_every_preset_seeds_default_by_kind|moh_d1_quorum_presets_default_by_kind)$/)'
    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_a1_first_launch_shows_no_intro|moh_a3_preset_defaults_names_and_passes_step_3|moh_a2_owner_heir_preselected)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W2: A4 layout, passphrase switch, words_qr

- Repo: refugium-wallet (base 06ca2b64). Starts from: W1. Lane: rw-create. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.1 A4; 4 switch.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 3.
- Builder notes: Passphrase switch is stored in the draft and written into the approval's `sitting.make` entries (the reading side is M3's B5p). `words_qr` key is in the approval's `sitting` object.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-4 | `moh_a4_drawn_seed_shows_own_backup_hint` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | de03fbd0 | no hint line under a Drawn row (text absent) | hint shown under Grown rows or on Build my own |
| R-22 | `moh_a4_passphrase_switch_records_in_approval` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | 6d612310 | stub: the switch field on the seed row; approval `sitting.make` entry has no passphrase flag | switch only on the Creator row, or recorded in the draft only (the approval's entry stays absent), or root 1 given a switch |
| R-29 | `moh_a4_passphrase_switch_shows_warning` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 8c7fd527 | no warning line beside the switch; instruction stays the first variant | warning shown on a second screen or needs an extra Enter; line stays after the switch is turned off |
| R-33 | `moh_a4_owner_heir_offers_grown_and_drawn_only` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 93a408df | A4 rows offer Brought and Made elsewhere (radio count 4, not 2) | Brought and Made elsewhere hidden by CSS only (still in the accessibility tree) or hidden on Build my own too |
| R-34 | `moh_a4_words_qr_switch_records_in_approval` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | 6af4b6e7 | stub: `words_qr` key absent from the draft's and the approval's `sitting` object | key written under `make`, or written into the kit page, or default true |
| P-W2 | `moh_p_a4_instruction_variants` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | - | A4's first two instruction variants are absent (only today's step 4 text) | variants swapped; second shown with every switch off |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_a4_drawn_seed_shows_own_backup_hint|moh_a4_passphrase_switch_shows_warning|moh_a4_owner_heir_offers_grown_and_drawn_only)$/)'
    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_a4_passphrase_switch_records_in_approval|moh_a4_words_qr_switch_records_in_approval|moh_p_a4_instruction_variants)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W3: A5 save at Export, T51, default path

- Repo: refugium-wallet (base 06ca2b64). Starts from: W2. Lane: rw-create. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 3.1 A5.
- Tests that change (rewritten in this phase's RED commit): T6, T18.
- Build impact items closed by this phase's GREEN commit: 4.
- Builder notes: T6 and T18 are rewritten here. `SaveDialog::weak_warning` and `texts.rs` gain T51; the T26 pin on an empty password moves (E-MOH-9).

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-5 | `moh_a5_export_saves_first_and_folder_is_next_to_file` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | ece78dcb | Export opens the approval screen with no save dialog and no `<stem>-sitting` folder; plan leg (A5 Cancel): Cancel returns to A4 and writes no plan file and no folder | folder made beside the working directory; save asked after approval; Cancel still exports. Since NT-E6 (design/SPEC_ui_refugium_wallet.md) the app makes no folder and asks for it: the row is now `moh_a5_export_saves_first`, with `nt_sitting_folder_asked` |
| R-39 | `moh_a5_default_path_and_free_name` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | 63104371 | stub: the default-path function; no `Owner and Heir.refugium` name | `/` only replaced, not the other nine characters; ' 2' appended before the dot; collision test compares case-insensitively |
| R-41 | `sl13_empty_password_shows_no_password_line` | refugium-view::save_file | crates/refugium-view/tests/save_file.rs | 283336f9 | assert_eq on empty Password: left `None`, right `Some(T51)` | T51 shown for any weak password (abcd1234 must keep T26 on Signet and T27 on Main); Save disabled while empty |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_a5_export_saves_first_and_folder_is_next_to_file)$/)'
    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_a5_default_path_and_free_name|sl13_empty_password_shows_no_password_line)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W4: A6 approve page, checkpoint C1

- Repo: refugium-wallet (base 06ca2b64). Starts from: W3. Lane: rw-create. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.1 A6.
- Tests that change (rewritten in this phase's RED commit): T7, T8, T10.
- Build impact items closed by this phase's GREEN commit: 5.
- Builder notes: T7 (`w2_wire_export_spawns`; `approve_in_ui` is a helper, not a test: its rule applies where it is called), T8 (typed case records `tip_source: typed` and noon-UTC median time) and T10 are rewritten here.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-6 | `moh_a6_approval_shows_node_tip_as_date` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | dc7f25c0 | page shows today's SittingGuide fields and no first line with height and date | 10-digit median time printed raw; date from local timezone; the line shown while the node is unsynced |
| R-7 | `moh_a6_no_node_asks_height_only` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | f03ab08a | page shows the Unix-seconds field; focus not on height; Approve enabled with an empty height | digit filter strips letters so `92a` passes; H2 only for 0; the mainnet anchor not used; `14/12/2026` accepted; thousands space refused |
| R-23 | `moh_a6_typed_height_misfit_asks` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | eed15225 | stub: the checkpoint check; 92,700 on signet is accepted | checkpoint compared on height only (date two years before passes); regtest or a node's height checked; `typing_confirmed` not recorded |
| R-32 | `moh_a6_one_line_order_h1_h2_h3_c1` | refugium-view::moh_create | crates/refugium-view/tests/moh_create.rs | edb6ce19 | stub: the one-line chooser; two lines show at once | order H3 before H2, or C1 shown with H3, or one press clears only one of the two doubts |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_a6_approval_shows_node_tip_as_date|moh_a6_no_node_asks_height_only)$/)'
    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_a6_typed_height_misfit_asks|moh_a6_one_line_order_h1_h2_h3_c1)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W5: Receipt device/seed acceptance, 0x0011 and 0x0012 records, A8 writers

- Repo: refugium-wallet (base 06ca2b64). Starts from: W4. Lane: rw-create. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 3.3 A8; 4 record; 12 E-MOH-10.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 8, 18.
- Builder notes: The 0x0011 backup-status and 0x0012 wallet-state records go into `format.rs` (KIND list ends at `KIND_WALK_INPUT=0x0010`), SL-2's list and E-MOH-10; unknown-kind refusal by an older reader is unchanged.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-36 | `moh_a8_writes_backup_status_from_receipt` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | dfbff13f | stub: the 0x0011 record is absent from the file after A8 | record built from the draft instead of the receipt; a `printed-not-read-back` item counted as backed up; the `device` fact dropped |
| P-W3 | `moh_p_records_roundtrip_0011_0012` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | - | stub: 0x0011 and 0x0012 kinds absent from format.rs; unknown kind refused by an older reader | format version bumped |
| P-W5 | `moh_p_a8_writes_wallet_state_record` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | - | stub: A8 writes no 0x0012 record (birth from the approval's chain reference, typed tip: computer's UTC date) | birth from the sitting's clock; fixed true at creation |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_a8_writes_backup_status_from_receipt|moh_p_records_roundtrip_0011_0012|moh_p_a8_writes_wallet_state_record)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W6: A10 kits page, marks, add-a-kit

- Repo: refugium-wallet (base 06ca2b64). Starts from: W5. Lane: rw-create. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 4 A10; 6 E17, E18.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 7.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-27 | `moh_kits_status_persists_and_reminds` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 74199cc4 | A8's Next opens A9, not A10; no kit statuses are saved | state kept in memory only (lost after reopen) or saved only on a Save press; E17 line removed when one box is ticked |
| R-37 | `moh_a10_marks_and_added_kits_saved` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | 3361e133 | stub: marks and added kits are absent from the 0x0011 record | a mark changes Receive; a copy appears in two kits; Clear mark leaves `marked` |
| P-W6 | `moh_p_a10_rows_and_add_a_kit` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | - | A10 rows and the Kits button absent; Add a kit missing | added kit counted by E17 not at all |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_kits_status_persists_and_reminds|moh_p_a10_rows_and_add_a_kit)$/)'
    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_a10_marks_and_added_kits_saved)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W7: A7 to A9 texts, W1 to W4 texts, W-31 Receive line

- Repo: refugium-wallet (base 06ca2b64). Starts from: W6. Lane: rw-create. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 3.3 A7, A8, A9; 5.3 W1 to W4.
- Tests that change (rewritten in this phase's RED commit): T9.
- Build impact items closed by this phase's GREEN commit: 6.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-8 | `moh_w1_grown_seed_with_own_page_loads_from_page` | refugium-view::moh_walk | crates/refugium-view/tests/moh_walk.rs | c982c1c8 | W1 line for seed C names `mr-sitting child` (today's grown text) | `words_qr` read from the draft, not the accepted approval; Words-QR line shown for a seed with no page |
| R-16 | `moh_a7_instruction_per_route` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 0b01fc60 | A7 shows today's one long line on all three routes | one line for all routes; read button on the terminal route |
| R-17 | `moh_a8_compare_line` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 3379f1ab | A8 shows today's compare sentence and button text | button label kept as today's |
| R-18 | `moh_a9_rows_per_seed` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 5cc90d1a | A9 rows show today's texts for seed B and seed C | rows follow the draft's origin instead of the receipt `device` |
| R-19 | `moh_w1_grown_owner_seed_create_walk` | refugium-view::moh_walk | crates/refugium-view/tests/moh_walk.rs | 5020a523 | seed B regrow line missing or without `--letters B` | letter taken from the row index (0), not the seed's letter |
| R-25 | `moh_w2_mismatch_line_names_seed_and_passphrase` | refugium-view::moh_walk | crates/refugium-view/tests/moh_walk.rs | c667c83d | W2 mismatch gives one line for both switch states | passphrase line shown when the switch is off; <L> not filled |
| R-35 | `moh_a9_seed_b_row_follows_device` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 3d20979e | A9 rows ignore `device`; A10's owner row does not name seed B; a `seed` extra is accepted for a `device` `sitting` seed | RF_G4 returned for every `seed` extra (R-36's receipt then fails); A9 row text keyed on origin |
| R-42 | `moh_receive_warns_until_a_device_checks_address` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 311bbcec | no line beside Receive on an unchecked owner-heir wallet | line also shown on 2of3-heir; line stays after one seat is counted; the line replaces OP-RCV-NONE's note |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_w1_grown_seed_with_own_page_loads_from_page|moh_w1_grown_owner_seed_create_walk|moh_w2_mismatch_line_names_seed_and_passphrase)$/)'
    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_a7_instruction_per_route|moh_a8_compare_line|moh_a9_rows_per_seed|moh_a9_seed_b_row_follows_device|moh_receive_warns_until_a_device_checks_address)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W9: K1 page builder, Show and Print

- Repo: refugium-wallet (base 06ca2b64). Starts from: W7. Lane: rw-create. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 4 K1.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 21.
- Builder notes: Strings come from the accepted result (`mr_codec::render::seat_checks_used` or the sitting's `--seat-check` lines), never from the draft.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-9 | `moh_k1_public_page_strings_equal_result` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | 393b67f2 | stub: the page model; no strings to compare | strings rebuilt from the draft; a string re-encoded with another case or grouping |
| R-20 | `moh_k1_save_path_and_browser_open` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | c3e2e89c | no Print button; save path not `<folder>/<kit title> wallet restore page.html` | path prefilled in the current directory; browser opened before the save; file opened with a hard-coded program. Since NT-E6 the app opens no browser: the row is now `moh_k1_save_path`, with `nt_page_not_opened` |
| R-26 | `moh_k1_page_items_and_passphrase_plates` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | 94864dd0 | stub: the printed-notes writer; no per-seat warning line | warning printed for every seat when any switch is on; mr's `  mk1 plates:` item lines copied; a seat-check note line copied |
| R-47 | `moh_page_numbers_every_code` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | 78d31932 | stub: numbered labels; page lists mr's items, not codes | plates before seat checks; one code per two plate parts; N counted without code 1; seat checks not equal to `mr verify --seat-check` |
| P-W9 | `moh_p_show_view_paging` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | - | stub: Show view paging (one code per screen, Next when it does not fit; Esc closes) | Esc leaves the page marked made |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_k1_public_page_strings_equal_result|moh_k1_page_items_and_passphrase_plates|moh_page_numbers_every_code|moh_p_show_view_paging)$/)'
    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_k1_save_path_and_browser_open)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W10: K2, K3, E18, Receive gating, seed rule

- Repo: refugium-wallet (base 06ca2b64). Starts from: W9. Lane: rw-create. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 4 K2, K3; 6 E-rows.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 7.
- Builder notes: R-24 ms1 refusal: only the K2 field leg is red on base (R3/Restore legs are green after rw#320).

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-10 | `moh_k2_skip_marks_not_read_back` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 168fd294 | no Skip the check button; status text absent | skip counted as checked (Receive turns on) |
| R-11 | `moh_k2_unknown_string_line` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | dbad4509 | no K2 field to type into; no no-match line | an unknown string ticks the nearest item; a string of another kit's page ticks |
| R-21 | `moh_k3_packed_checkbox` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 4536021a | no Packed box on A10 or K3 | box sets the check; box types a word; Sealed label shown for the owner's kit |
| R-24 | `moh_public_scan_refuses_seed_backups` (extends) | mr-gui::gui_tests | crates/mr-gui/tests/wedge_seed.rs (existing module of tests/all.rs) | b06e0075 | EXTENDS the existing test (rw#320 landed it for the R3 field): the K2 field leg, the control-character leg, the word-per-line leg and the Restore-field legs; on base the K2 field is absent (the added leg fails to find it) | refusal clears the field but echoes the value; the field keeps taking keys until a new Enter; 32 hex digits with equal halves refused |
| R-28 | `moh_receive_off_until_kit_page_checked` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 0625b527 | Receive is enabled with no page checked | skipped check or ticked Packed turns Receive on; the Packed box enabled before the page is made; Build my own wallet gated too |
| R-38 | `moh_k1_show_page_no_file_and_k2_from_photo` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 242af1aa | no Show wallet restore page button | Show writes a temp file; K2 field enabled while the page is on screen |
| P-W10 | `moh_p_k3_passphrase_and_instruction_lines` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | - | K3's passphrase line and the instruction lines are absent | line shown when the kit holds no regrowing backup |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_k2_skip_marks_not_read_back|moh_k2_unknown_string_line|moh_k3_packed_checkbox|moh_public_scan_refuses_seed_backups|moh_receive_off_until_kit_page_checked|moh_k1_show_page_no_file_and_k2_from_photo|moh_p_k3_passphrase_and_instruction_lines)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W11: R2 node discovery

- Repo: refugium-wallet (base 06ca2b64). Starts from: base. Lane: rw-restore. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 5.1 R2.
- Tests that change (rewritten in this phase's RED commit): T21.
- Build impact items closed by this phase's GREEN commit: 19.
- Builder notes: T21: `remembered.rs` and `cookie_per_chain.rs` keep the two existing candidate sources; R-43/R-44 add the process source (Linux `/proc/<pid>/cmdline` of own-uid processes; macOS `KERN_PROCARGS2`; Windows command line through `windows-sys`) and the genesis check.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-43 | `moh_r2_candidates_from_processes_and_conf` | refugium-node::moh_node | crates/refugium-node/tests/moh_node.rs | 1e7e70ad | stub: the candidate reader; candidates empty | top-level `rpcport` applied to signet; other user's process read; unreadable command line aborts the search |
| R-44 | `moh_r2_connects_alone_lists_several_drops_other_chain` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | 2bea722b | stub: the discovery list; R2 shows today's form with a node present | genesis not checked (a custom signet kept); first radio not preselected; one node still shows the list |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-node -E 'test(/(^|::)(moh_r2_candidates_from_processes_and_conf)$/)'
    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_r2_connects_alone_lists_several_drops_other_chain)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W12: R3 scan codes, never-scan line, auto-check trigger, rename

- Repo: refugium-wallet (base 06ca2b64). Starts from: W11. Lane: rw-restore. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 5.1 R3; 4 rename.
- Tests that change (rewritten in this phase's RED commit): T20.
- Build impact items closed by this phase's GREEN commit: 20.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-45 | `moh_restore_page_named_and_headlined` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | e456b2a7 | constants in texts.rs still hold `public page` (any case) | rename done for buttons only; headline and save path keep the old name |
| R-46 | `moh_r3_never_scan_root_or_seed_line` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 1d56bc62 | never-scan line absent from R3 and H3 | line shown only after the first scan |
| R-48 | `moh_r3_panel_names_missing_codes` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | 4945a9ce | panel line names mr items (`Still needed: ...` with items), not codes | numbers counted from 0; repeat counted as read |
| R-49 | `moh_r3_waits_for_seat_checks_and_refuses_substituted_plate` | refugium-view::restore_check | crates/refugium-view/tests/restore_check.rs | 5923d5ff | auto-check runs with the card and plates only (state Checked without seat checks) | trigger waits for code 1 or the card digest; CHECKED_TEXT shown in NotEveryTied |
| P-W12 | `moh_p_r3_other_chain_line` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | - | R3 shows no `That code is for a <chain> wallet` line (Shows line) | line for the session's own chain |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_restore_page_named_and_headlined|moh_r3_panel_names_missing_codes|moh_r3_waits_for_seat_checks_and_refuses_substituted_plate|moh_p_r3_other_chain_line)$/)'
    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_r3_never_scan_root_or_seed_line)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W8: Birth core: getblockhash, getblockheader, H(t), code 1 writer and parser

- Repo: refugium-wallet (base 06ca2b64). Starts from: base. Lane: rw-restore. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 5.1 R4 birth; 4 K1 code 1.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 23.
- Builder notes: Pure and node-level; no GUI. Core methods `getblockhash`, `getblockheader` are added to the `Method` enum and `ScriptedCore`; `listsinceblock` is W14's.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| P-W8a | `moh_p_core_methods_and_h_of_t` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | - | stub: Method::GetBlockHeader (ListSinceBlock belongs to W14 under D8-1); no H(t) function | H(t) off by one block at an exact median-time tie |
| P-W8b | `moh_p_code1_writer_and_parser` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | - | stub: code 1 writer and parser; `wallet birth: signet 301234 2026-12-14 Owner and Heir` unparsed | parser accepts a name with control characters; chain not compared |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_p_core_methods_and_h_of_t|moh_p_code1_writer_and_parser)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W13: R4 Watch with A5, month field, scan start, no More

- Repo: refugium-wallet (base 06ca2b64). Starts from: W12, W8 and W5. Lane: rw-restore. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 5.1 R4.
- Tests that change (rewritten in this phase's RED commit): T22.
- Build impact items closed by this phase's GREEN commit: 22.
- Builder notes: T22: the pinned Reg text and `REGISTER_INTRO` lose the Skip Checks sentence; `design/SPEC_create_6_9.md` T-CE-17's row follows.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-12 | `moh_r3_scan_checks_at_once_and_watch_creates` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 11738bbf | Review and check and Check are still clicked; Watch makes the wallet without A5 | second click `Create the wallet` kept; save asked after the wallet exists |
| R-30 | `moh_k1_restored_page_general_warning` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | db34b71d | stub: restored page builder; general warning missing | plates beyond those read at R3 added; created-wallet warning text used |
| R-50 | `moh_r4_w3_no_more_and_no_skip_checks` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 5245bada | R4 and W3 expose a More; REGISTER_INTRO and the Reg text still end with Skip Checks sentence | More hidden but accessible; sentence cut from one text only |
| R-51 | `moh_birth_code_written_and_scan_start` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | 658a1ee1 | stub: code 1 writer and parser; the import starts at 0 | S taken as h − 144 only (a wrong-high h skips payments); timestamp = code date not block S's median time; testnet4 code accepted |
| R-52 | `moh_r4_month_year_and_floors` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | a00253a5 | no month field; empty month imports from 0 | month taken as the month typed, not the month before; floor above tip not 0 |
| R-62 | `moh_restored_page_code1_unknown_yet` | refugium-view::moh_kits | crates/refugium-view/tests/moh_kits.rs | ca84ebc7 | stub: unknown-yet form; printed numbering differs from a created page | `unknown` without `yet` (a main wallet named with three list words is then refused at R3); N changes between created and restored |
| P-W13 | `moh_p_watch_saves_birth_and_scan_from` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | - | stub: Watch writes no 0x0012 with birth and `scan_from` | scan_from stored as the birth height |
| P-W13b | `moh_p_r4_lines_and_chain_refusal` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | - | R4 lines `Press Watch this Refugium ...` and the code-1-chain refusal line absent | refusal line shown for the session's own chain |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_r3_scan_checks_at_once_and_watch_creates|moh_r4_w3_no_more_and_no_skip_checks|moh_p_r4_lines_and_chain_refusal)$/)'
    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_k1_restored_page_general_warning|moh_birth_code_written_and_scan_start|moh_r4_month_year_and_floors|moh_restored_page_code1_unknown_yet|moh_p_watch_saves_birth_and_scan_from)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W14: Birth state machine, roll-forward, missing-payments line, listsinceblock

- Repo: refugium-wallet (base 06ca2b64). Starts from: W13. Lane: rw-restore. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 5.3 birth rules; 6 E36.
- Tests that change (rewritten in this phase's RED commit): none.
- Build impact items closed by this phase's GREEN commit: 32.
- Builder notes: Adds Core method `listsinceblock` to `Method` and `ScriptedCore`.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-53 | `moh_missing_payments_line` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | 3b09cb53 | no missing-payments line state | line shown after a scan from the floor; Nothing is missing forgotten after reopen |
| R-63 | `moh_birth_set_at_check_day_before_first_tx` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | 6c9feb8d | stub: birth after the check; `0x0012` birth stays null | birth set at the button press (c) not the rescan's end; a cut-off scan sets it |
| R-64 | `moh_birth_rolls_forward_while_no_transaction` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | 4416c900 | stub: roll-forward; birth stays at the first value | rolls on a scan whose start is above the birth; rolls while `scanning` is an object or IBD true |
| R-65 | `moh_birth_fixes_at_first_transaction_and_never_changes` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | 2338fc72 | stub: fixing at the first transaction; birth keeps rolling | reorg moves the birth; later scan moves a fixed birth; floor-rescan payment ignored (E36) |
| R-66 | `moh_created_and_code1_births_roll_forward` | refugium-view::moh_restore | crates/refugium-view/tests/moh_restore.rs | c83960a3 | stub: a created wallet's birth does not roll | created wallet exempt from rolling; restore start from the printed string later than the new birth's |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_missing_payments_line|moh_birth_set_at_check_day_before_first_tx|moh_birth_rolls_forward_while_no_transaction|moh_birth_fixes_at_first_transaction_and_never_changes|moh_created_and_code1_births_roll_forward)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase W15: R5 device walk: W1r, W1s, W1g, W2r, labels, setup button

- Repo: refugium-wallet (base 06ca2b64). Starts from: W14 and W7. Lane: rw-restore. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 5.2 H1 to H5; 5.3 R5.
- Tests that change (rewritten in this phase's RED commit): T23.
- Build impact items closed by this phase's GREEN commit: 9, 24, 26, 27, 30, 31.
- Builder notes: T23: Load buttons read `My device now holds my seed`, `Back`, `Skip`.

| Row | Test | Binary | File | Spec cell | RED observable | Wrong implementation caught |
|---|---|---|---|---|---|---|
| R-13 | `moh_r5_restored_wallet_offers_device_setup` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | bf2da945 | no Set up a signing device button; seed rows shown | 2of3-heir restored wallet gets the R5 button; W1r or W1s shows `mr-sitting child` |
| R-14 | `moh_r5_w2r_matches_fingerprint_to_seat` | refugium-view::moh_walk | crates/refugium-view/tests/moh_walk.rs | 13da5833 | stub: W2r matcher | root 1's fingerprint matched to a seat; a None of these button kept |
| R-15 | `moh_r5_w1g_letter_equals_sitting_letter` | refugium-view::moh_walk | crates/refugium-view/tests/moh_walk.rs | 98dd888b | stub: W1g row builder; letters taken by index | letter from row order, not the card's seat map |
| R-54 | `moh_r5_setup_button_primary_until_a_seat_counted` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 94cb0593 | the setup button is secondary and no line shows | state lost after reopen; counted by W2r instead of W4 |
| R-55 | `moh_texts_name_root_1_and_seed_pages` | refugium-view::moh_walk | crates/refugium-view/tests/moh_walk.rs | 602eff25 | texts still hold `KEEP; DO NOT LOAD`; no `ROOT 1` | only W1g renamed |
| R-56 | `moh_w1r_asks_what_the_holder_has` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | 6caec327 | W1r missing | answer order or letters hard-coded B and C; Back from W1s lands on W1g |
| R-57 | `moh_no_offline_computer_guide` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | af55f4ca | no guide line or How on W1g and A7 | steps out of order; Close leaves the page |
| R-58 | `moh_device_holds_seed_label` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | ea3d0bf1 | buttons read `Done` | label changed on W1g only |
| R-59 | `moh_w2r_typed_fingerprint` | refugium-view::moh_walk | crates/refugium-view/tests/moh_walk.rs | ea64d032 | stub: typed fingerprint matcher | case-sensitive match; `7c1e2a9g` accepted; a space-split value refused |
| R-60 | `moh_restore_watch_saves_file_first` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | a01d2a7c | Watch creates the wallet with no save dialog; no `0x0012` record | seat dates written at the wrong step; Cancel creates the Core wallet |
| R-61 | `moh_heir_restore_inherits_restore_rules` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | a04f1347 | heir page cannot pass R2 through R5 (any assertion of the seven fails first) | heir page given owner-only steps; a seat check typed |
| P-W15 | `moh_p_w1s_line_and_w1g_more` | mr-gui::gui_tests | crates/mr-gui/tests/moh_gui.rs (module of tests/all.rs) | - | W1s line and button absent; W1g More absent | W1s offers the ROOT page |

RED commands (run each after writing the RED commit; the base column is the output with no test file yet):

    nix develop .# -c cargo nextest run --locked -p mr-gui -E 'test(/(^|::)(moh_r5_restored_wallet_offers_device_setup|moh_r5_setup_button_primary_until_a_seat_counted|moh_w1r_asks_what_the_holder_has|moh_no_offline_computer_guide|moh_device_holds_seed_label|moh_restore_watch_saves_file_first|moh_heir_restore_inherits_restore_rules|moh_p_w1s_line_and_w1g_more)$/)'
    nix develop .# -c cargo nextest run --locked -p refugium-view -E 'test(/(^|::)(moh_r5_w2r_matches_fingerprint_to_seat|moh_r5_w1g_letter_equals_sitting_letter|moh_texts_name_root_1_and_seed_pages|moh_w2r_typed_fingerprint)$/)'

On base (before the RED commit) each command ends `error: no tests to run` (RED by absence; shown in the report), except a command with an `(extends)` row: it matches that one existing test, which passes on base until the RED commit adds its legs. After the RED commit the same command runs every row of its group and each fails with its RED observable, except guard rows named in the notes.

### Phase P: Re-pin the mr stack; sitting drivers T1, T17

- Repo: refugium-wallet (base 06ca2b64). Starts from: M1..M9 landed and W10. Lane: join. Class: B (funds-path or safety: whole-diff review before merge).
- Spec: 9 T1, T17; lesson 470.
- Tests that change (rewritten in this phase's RED commit): T1, T17.
- Build impact items closed by this phase's GREEN commit: none.
- Builder notes: Steps: (1) in rw set `ci/regtest/recovery-helper.rev` to the mr master sha that holds M1..M9; (2) set the `mr-codec` git rev in `Cargo.toml` to the same sha and refresh `Cargo.lock` AND `fuzz/Cargo.lock` (lesson 518: a stale fuzz lock passes the fuzz-build step); (3) rewrite `scripts/offline-sitting-journey.py` (T1: answers B1 to B14, B3 before B2) and its `--receive` flow (T17: A10's K1, K2, K3 then Continue); (4) the cross-repo test: the real `mr-sitting` built from the pinned rev runs an owner-heir approval to a receipt rw's `check_sitting_receipt` accepts. Run through the regtest/recovery CI jobs of the head (`MR_SITTING_BIN`).

No row of its own; its checks are the drivers and gates named in the notes.

### Phase J: GUI journey drivers T2, T3

- Repo: refugium-wallet (base 06ca2b64). Starts from: P and W15. Lane: join. Class: G (GUI-only or text-only: per-step gate runs the touched tests, full suite once per PR).
- Spec: 9 T2, T3.
- Tests that change (rewritten in this phase's RED commit): T2, T3.
- Build impact items closed by this phase's GREEN commit: none.
- Builder notes: T2 `scripts/offline_sitting_gui.py` and T3 `scripts/visible_wallet_journey.py` are rewritten; no new Rust.

No row of its own; its checks are the drivers and gates named in the notes.


## 2. Parallel lanes

Two builders run at once, one per lane; a third works the toolkit manual when the mr lane ends. A phase starts from its
dependency's GREEN head (overlap ruling).

| Step | mr lane (repo mnemonic-refugium, base d07a8a379) | rw create lane (base 06ca2b64) | rw restore lane (base 06ca2b64) |
|---|---|---|---|
| 1 | M1 titles, M8 root prompt, M9 child page (three disjoint builders if slots allow; each from base) | W1 | W11 |
| 2 | M2 | W2 | W12 |
| 3 | M3 | W3 | W8 |
| 4 | M4 (also needs M1) | W4 | wait (join J1: W5 GREEN) |
| 5 | M5 and M6 in parallel (both from M4) | W5 (J1 reached) | W13 (needs W12, W8, W5) |
| 6 | M7 (needs M5 and M6) | W6 | W14 |
| 7 | TK (needs M7, M8, M9) | W7 | wait (join J2: W7 GREEN) |
| 8 | wait | W9 | W15 (needs W14 and W7) |
| 9 | wait | W10 | wait |
| 10 | join J3: P (needs all mr phases landed in mr master, and W10) | | |
| 11 | join J4: J (needs P and W15) | | |

Join points: J1 = W5 GREEN (the 0x0011 and 0x0012 formats; W13 and W14 write 0x0012). J2 = W7 GREEN (W15 reuses W1 to W4's
texts). J3 = P. J4 = J. Overlap in files between lanes is limited to `texts.rs` and `format.rs`; a builder merges the other lane's
landed work with `merge-master.sh` before its own PR. Pictures (item 15) stay out of the lanes.


## 3. Cross-repo order and the re-pin

1. mr lane first lands in mr master (M1..M9, one PR per phase or one stacked PR per lane; the coordinator lands them).
   Nothing in the rw lane needs an unlanded mr change until P: rw's CI builds the helper from `ci/regtest/recovery-helper.rev`
   and exposes its `mr-sitting` as `MR_SITTING_BIN`; today's pin keeps the rw lane green while mr moves.
2. The rw lane lands W1..W15 on rw main against today's pin. Until P, the sitting-driving scripts T1 and T17 still run the OLD
   mr-sitting and are not rewritten (P rewrites them).
3. P is the re-pin step (lesson 470: an mr `crates/` landing carries the rw helper re-pin). It sits after M1..M9 are in mr
   master and after W10; it moves together: `ci/regtest/recovery-helper.rev`, the `mr-codec` rev in `Cargo.toml`, `Cargo.lock`
   and `fuzz/Cargo.lock`. M1 is the only mr change in `crates/mr-codec`; M2..M9 are mr-sitting/mr-cli; one pin covers all.
4. J (T2, T3) follows P and W15: the GUI journey drivers need the new sitting and the restore walk.
5. The toolkit manual TK follows M7, M8, M9 (its text is the printed text); its CI `manual` job is its gate and lands in the toolkit repo.
6. The spec docs: rw#304 (spec + this plan) and mr#315 merge first (docs-only), so builders branch from a main that holds the spec.

## 4. Tests that change (spec section 9)

Each T is rewritten in the RED commit of the phase named. Count on base is the number of tests the gate finds by that exact name in the
nextest list at the bases (`1` = exists; `file` = a file or script that the gate checks exists).
| T | Phase | Test or file | Count on base | Rule (summary of spec section 9) |
|---|---|---|---|---|
| T1 | P | `scripts/offline-sitting-journey.py` (owner-heir walk, B3 before B2) | file | drop the patterns for the typed tip, dice-complete, passphrase question, inventory and y/n, per-item form, written-correctly; add B3 Enter, B7, B8, B9c, B10, B11, B13 |
| T2 | J | `scripts/offline_sitting_gui.py` | file | no Grown clicks, no folder chooser, no Owner-and-heir click, no Before-your-sitting page; save before approval with both password fields empty |
| T3 | J | `scripts/visible_wallet_journey.py` | file | restore by R1 to R4 (no restore-sheet); heir walk H1 to H5 through R5; owner walk R4 with A5's save |
| T4 | W1 | `s2_picker_sanitising_reason_and_editor` (refugium-view::create_menu) | 1 | Build my own keeps Drawn; every preset card's default moves to the per-kind rows (R-1) |
| T5 | W1 | `intro_a_first_launch_shows_step_1_on_start` (mr-gui::gui_tests intro_3panel) | 1 | reversed: first launch shows no dialog |
| T6 | W3 | `approve_without_save_file_opens_save_first` (mr-gui::gui_tests w2_sitting_wiring) | 1 | the save opens at Export (A5), before A6 |
| T7 | W4 | `w2_wire_export_spawns` (mr-gui::gui_tests w2_sitting_wiring); helper `approve_in_ui` (not a test) | 1 | no SittingGuide fields; A6's approve |
| T8 | W4 | `approval_records_where_the_chain_reference_came_from` (refugium-view::w2_sitting) | 1 | unchanged for a node; the typed case records tip_source typed and a noon-UTC median_time |
| T9 | W7 | `rv_open_load_and_register_texts` (refugium-view::create_6_9) | 1 | W1 to W4 instruction lines; the old texts are the More texts |
| T10 | W4 | `w2_wire_offline_retained_approval_keeps_its_tip_until_set_aside` (mr-gui::gui_tests w2_sitting_wiring) | 1 | drives review_offline through G12; moves to A6 |
| T11 | M2 | `crates/mr-sitting/src/tipcheck/tests.rs` HEIGHT_ASK and DATE_ASK rows | file | asks run only after e; new rows for Enter and the cut lines (all presets, D11) |
| T12 | M2 | `crates/mr-sitting/tests/w1t_pty.rs` matches on Type today's block height | file | press Enter at B3 instead |
| T13 | M3 | `STOP_Q` in `crates/mr-sitting/src/session/backups_r2_tests.rs` | file | B-STOP's text; other rows unchanged; new owner-heir rows |
| T14 | M3 | `crates/mr-sitting/tests/common/drive.rs` | file | keeps today's prompts for other presets; an owner-heir arm answers B1 to B14 |
| T15 | M3 | `crates/mr-sitting/src/session/qr3_backups_tests.rs` | file | public-item print rows unchanged for other presets; owner-heir never shows the print question |
| T16 | W1 | `w2_make_defaults` (refugium-view::w2_sitting) | 1 | per-kind defaults on a preset path; Build my own keeps Draws |
| T17 | P | `scripts/offline-sitting-journey.py` `--receive` flow | file | A10's K1, K2, K3, then Continue |
| T18 | W3 | `sl7_weak_password` (refugium-view::save_file) | 1 | lines 3571-3572 become assert_eq weak_warning Signet Some(T51) |
| T19 | M4 | `SEED_P_NOTE`, `VIEWER_ONE` in `qr3_backups_tests.rs`; `qr3_pty.rs`, `w1t_pty.rs` viewer line | file | kept for every other route; an owner-heir approval has the B8 forms |
| T20 | W12 | `crates/refugium-view/tests/restore_check.rs` | file | tests expecting Checked with card and plates only add every untied seat's check first |
| T21 | W11 | `crates/refugium-node/tests/remembered.rs`, `cookie_per_chain.rs` | file | stay as R2's candidate sources 1 and 2 |
| T22 | W13 | pinned Reg text in `create_6_9.rs` and `walk.rs`, `texts.rs` REGISTER_INTRO | file | loses the Skip Checks sentence; ends and accept it on the device. |
| T23 | W15 | Load screen buttons in `crates/refugium-view/src/create/walk.rs` | file | My device now holds my seed, Back, Skip |
| T24 | M1 | `crates/mr-codec/tests/sitting.rs` title rows | file | payload::write takes the new titles; blob::split and titles_block_len move with the short forms |
| T25 | M1 | `crates/mr-sitting/src/session/steel_tests.rs`, `crates/mr-sitting/tests/sit_roots.rs` | file | every test and fixture naming a plate title takes the short form of E-SIT-83 |
| T26 | M8 | `crates/mr-cli/tests/fi3_root_child.rs` | file | piped prompt stays; the terminal prompt is E-SIT-84's new text |


## 5. Build impact (spec section 10)

Each item gets a FOLLOWUPS `owed-to-build` line (the coordinator adds the lines after the PR merges; none inside a PR). Closed by = the phase
whose GREEN commit closes it (the last of several that build it).
| Item | Closed by | Note |
|---|---|---|
| I1 | W1 | D1 per-kind defaults |
| I2 | W1 | A1 to A3 |
| I3 | W2 | A4 layout, switch |
| I4 | W3 | A5 save |
| I5 | W4 | A6 approve, C1 |
| I6 | W7 | A7 to A9 and W1 to W4 texts; the restore parts ride item 26 |
| I7 | W10 | A10 rows (W6), K1 (W9) and K2/K3/gating (W10): closed by the last |
| I8 | W5 | kit inventory lists secret backups only |
| I9 | W15 | R3 to R5 restore walk; touched by W12, W13; closed by W15 |
| I10 | M7 | route order; M3..M7 build it, M7 closes |
| I11 | M2 | B3, B3d, B3w, D11, review-line dates |
| I12 | M3 | B5p and passphrase reading |
| I13 | M7 | B10, B11, keys, receipt device, l's seed B backup |
| I14 | M6 | B12, B13, B-STOP (B-STOP text in M3) |
| I15 | PIC-deferred | pictures P1 to P6, P8, P9 wait for Astra's renderings: no phase; P7 exists |
| I16 | TK | toolkit manual lockstep |
| I17 | M6 | print path |
| I18 | M7 | receipt device and seed item (mr, M7); rw side W5 first; closed by M7 and P |
| I19 | W11 | R2 discovery |
| I20 | W12 | rename, never-scan line (rw); mr E-SIT-81 is wording only (no code change) |
| I21 | W9 | K1 numbering and labels; W12 holds R3's trigger |
| I22 | W13 | drop R4's and W3's More; Skip Checks clause; TK holds the Coldcard sentence |
| I23 | W8 | code 1 writer and parser; Core methods getblockhash, getblockheader; R4's month field is W13 |
| I24 | W15 | R5 button weight |
| I25 | M1 | titles; rw texts naming the pages ride W15 (R-55) |
| I26 | W15 | W1r and W1s |
| I27 | W15 | guide line and page |
| I28 | M8 | root prompt; TK holds the manual part |
| I29 | M9 | child load page; TK holds the manual part |
| I30 | W15 | labels and W2r |
| I31 | W15 | A5 at Watch, 0x0012 writer at Watch (W13); format and A8 writer W5 |
| I32 | W14 | unknown-yet form (K1 writer W9, R3 parser W12), the check, listsinceblock |


## 6. Test seams

How the tests drive each thing, with the harness that exists at the bases (a builder reuses it; no new framework):

- The sitting (mr-sitting). Unit rows: `session/moh_tests.rs` with the in-process scripted `Ui` (`Say` in `session/backups_r2_tests.rs`) and
  `Offline::for_test(value, companion)` plus the `approval(policy)` helper in `offline.rs` tests; the sitting has no clock. Screen rows (M-1,
  M-7.. etc.): the pty harness `tests/common/{mod,drive,finalize}.rs` (`Pty`, `Opts`, `RuntimeDir` under `/dev/shm`, `approval_fixture`,
  `km_to_backups`), added as module `moh_pty` of `tests/all.rs` (binary `sitting_tests`); the owner-heir arm of `common/drive.rs` (T14) answers B1 to B14.
  A screen row asserts the flat body text (`flat(&p)` pattern of `qr3_pty.rs`) and the exit code.
- The tip and the node. rw: `ScriptedCore` (`crates/refugium-node/src/fake.rs`) answers Core RPC (`getblockchaininfo`, plus the new
  `getblockhash`, `getblockheader`, `listsinceblock` of W8 and W14); a "no node" case is a `ScriptedCore` that refuses the connection;
  "typed tip" is the A6 field, no node. mr: the tip is typed at B3 (B3d/B3w rows write the approval's tip and the typed value); `tipcheck::tests`
  holds the pure rows.
- The clock. rw: `FixedClock` (impl of `refugium_node::node::Clock`) in mr-gui's `w2_sitting_wiring`; `MonotonicClock` in `clock.rs` for the real
  one; dates shown on A6, A8, W4 come from the approval, so `FixedClock` fixes "today". mr: no clock (D11 forbids a Unix time; a test that needs a date
  puts it in the approval fixture).
- Dice and randomness. mr: dice are typed lines at B5 over the pty (a fixed list of rolls gives a fixed root 1); a Drawn seed uses the same typed dice
  path so a test is deterministic; the host RNG path is out of the rows (its own existing tests). rw: no RNG in the rows.
- Printing and photograph pages. mr: `lpstat`, `lp`, `cancel` are stubs on `PATH` in a temp directory (pattern of `fake_picotool_dir()` in
  `tests/common/mod.rs`): they log argv and stdin and exit as scripted; the PDF bytes are read from the `lp` stdin log (the page text and QR modules are
  checked in the bytes); B8's page file is checked absent from `$XDG_RUNTIME_DIR` (the RAM folder of the harness) at B8 and B13. rw: `Print` goes through
  `PagePrinter` of the Rig (`stub picker/terminal` scripts in `w2_sitting_wiring.rs`), recorded not run.
- GUI screens. rw: Slint testing backend plus `ScriptedCore` plus the real `CreateModel`; `Rig` of `w2_sitting_wiring.rs` (stub picker, stub terminal,
  stub `mr-sitting` scripts) drives clicks and reads properties; new rows live in `crates/mr-gui/tests/moh_gui.rs`, a module of `tests/all.rs`
  (binary `gui_tests`). View-model rows (no window) live in `crates/refugium-view/tests/moh_*.rs`; `restore_check.rs` keeps R-49.
- Files. `.refugium` records: write with the real `saveload` writer into a `tempfile` dir and read back with the reader (`moh_kits.rs`, P-W3).


## 7. Plan decisions (each: point, choice, spec line it rests on)

1. Bases: new heads (rw 06ca2b64, mr d07a8a379), cites resolved by symbol (spec header, section 9 "paths at ...").
2. Phase sizes and order: the 27 phases of section 1, one repo each; two rw lanes and one mr lane (section 2); spec section 10 ("each one FOLLOWUPS line").
3. Class B/G per phase: conservative (spec 0: funds or safety STOPs; builder STOPs only on those). Sitting screens that show or check secret backups are B.
4. Test homes: new files `moh_create.rs`, `moh_kits.rs`, `moh_restore.rs`, `moh_walk.rs` (rw refugium-view), `moh_gui.rs` (mr-gui), `moh_node.rs` (refugium-node), `moh_tests.rs` and `moh_pty.rs` (mr-sitting); existing homes for R-41 (`save_file.rs`), R-49 (`restore_check.rs`), M-36/M-37 (`fi3_root_child.rs`) (spec section 11 names the rows, not the files).
5. M-37 is a GUARD row: it passes the moment it is written; it fails only against a wrong M8 that changes the piped path (spec section 11 M-37 "stay green unchanged").
6. Core methods: `getblockhash` and `getblockheader` in W8 (item 23); `listsinceblock` in W14 (item 32).
7. P re-pins to the mr master sha that holds M1..M9 and moves rev, `Cargo.lock` and `fuzz/Cargo.lock` together (lessons 470, 518).
8. T7's `approve_in_ui` is a helper, not a test; its rule applies at its call sites (no nextest name).
9. Item 15 (pictures) is deferred to Astra's renderings: no phase, no row (spec 8, item 15).
10. Plan rows `moh_p_*` (P- prefix) cover spec sentences section 11 has no row for; each is named in the coverage TSV.
11. Formats 0x0011 and 0x0012 are built in W5 (before any writer); W13 and W14 wait on it (join J1).
12. TK's gate is the toolkit `manual` CI job on its head (no local run replaces it).
13. R-24: the spec names `moh_public_scan_refuses_seed_backups`, which rw#320 already landed (`wedge_seed.rs`, R3 field only); W10 EXTENDS that one test (row marked `(extends)`), it does not add a second (spec section 11 R-24; no funds or safety question).


## 8. Install for the walk

Built from branch heads once each gate is green (speed ruling 3); signet and test seeds only. The walk needs these binaries, in this order:

| Binary | Source and head | How (coordinator or worker runs it) |
|---|---|---|
| `mr` and `mr-sitting` | mnemonic-refugium: the head of M7 once M1..M9 are merged (the master head after the mr lane lands; M8's `mr child` prompt and M9's `mr-sitting child` are in the same install) | `bash coordinator/scripts/install-constellation.sh --select "8" --mr-rev <sha>` (one `cargo install --locked --git ... --rev <sha> mr-cli mr-sitting`) |
| `mr-gui` and `mr-finalize-sitting` | refugium-wallet: the head of J (so the head holds W1..W15 and P's pin, and P's pin names the same mr sha as the row above) | `bash coordinator/scripts/install-mr-gui-main.sh --as mr-gui-moh <ref>`; add `--force` if the installed copy reports the same sha; `mr-finalize-sitting` is installed beside `mr-sitting` by the same script |
| Bitcoin Core (signet) | the installed signet node Brian already runs | nothing built; R2 finds it by itself |

Checks before the walk: `mr-sitting --version` and `mr --version` print the mr sha of P's pin (the `ci/regtest/recovery-helper.rev` of the J head);
`mr-gui-moh --version` prints the J head sha; `~/.cargo/bin/.mr-finalize-sitting.sha` names the same rw sha. The toolkit manual (TK) is a document, not a binary.
If the mr lane has not merged, the mr row installs from the M7 branch head with `--mr-rev origin/<branch>` after a fetch, and P's pin names that sha.


## 9. What this plan and its gate do not cover

The gate does not check: that a RED row fails for the reason in its "RED observable" cell (a builder sees that when it runs the RED commit);
that a cited spec line says what a row summary says; test-body behaviour; wording of screens; the Rewalk steps (a human walks them);
the toolkit CI `manual` job; whether a phase fits one builder's context; pictures; that two lanes' files merge cleanly.
It does check: row ids and names against spec section 11 (hash of each Expected cell), every printed filter's match count on base,
coverage quotes against the spec text, every section 10 line mapped, every T mapped, phases acyclic and single-repo, and the spec gate.


## 10. Rewalk script (Brian walks the built binaries; signet only, test seeds only)

Binaries: see section 8. Before the walk: `mr-gui --version` and `mr-sitting --version` print the shas of section 8; use a signet node and the spec's test seeds only. Each step lists what to see: the Expected cell of its spec section 11 row (line cited) and the spec's section line. Anything different is a finding for Brian to log; the builders fix after.


### CREATE

- **C1. Start** (spec section A1, `design/SPEC_minimal_owner_heir.md:171`). See:
  - R-2 (`moh_a1_first_launch_shows_no_intro`, spec line 1390): Start shows; no dialog; "How Refugium works" opens it
- **C2. Step 1, who can spend and when** (spec section A2, `design/SPEC_minimal_owner_heir.md:180`). See:
  - R-40 (`moh_a2_owner_heir_preselected`, spec line 1429): A2 shows "Owner and heir" picked and Continue enabled with its line; no pick-first line on first view; picking another card shows today's line
- **C3. Step 2, people** (spec section A3, `design/SPEC_minimal_owner_heir.md:191`). See:
  - R-3 (`moh_a3_preset_defaults_names_and_passes_step_3`, spec line 1391): Owner, Heir; Continue lands on step 4; "Back" from step 4 lands on step 2 with the names kept, and step 3 is reached only by its tab
- **C4. Step 4, how each seed is made** (spec section A4, `design/SPEC_minimal_owner_heir.md:201`). See:
  - R-1 (`moh_a4_every_preset_seeds_default_by_kind`, spec line 1392): every preset card's Creator and Heir rows `Make::Grown` and its Cosigner and Emergency rows `Make::Draws` (owner-heir and at least one other preset); Build my own rows `Make::Draws`
  - R-4 (`moh_a4_drawn_seed_shows_own_backup_hint`, spec line 1393): the hint line under a Drawn row
  - R-22 (`moh_a4_passphrase_switch_records_in_approval`, spec line 1411): every seat's row, the heir's included, has the switch, off by default; on is recorded in the draft and in the approval's `sitting.make` entry; root 1 has none
  - R-29 (`moh_a4_passphrase_switch_shows_warning`, spec line 1418): the switch on shows A4's warning line beside it, ending "Use a long passphrase.", with no extra screen and no extra Enter; off removes it; the switch stays on; with a switch on, A4's instruction is "Grown seeds share root 1's backup, but a passphrase seed also needs its passphrase. Press Export when ready."
  - R-33 (`moh_a4_owner_heir_offers_grown_and_drawn_only`, spec line 1422): on the owner-heir route each A4 row offers exactly W2-S-02 and W2-S-01 and the Passphrase switch; no "Brought", no "Made elsewhere" anywhere on A4 or in its More options; Build my own still offers both
  - R-34 (`moh_a4_words_qr_switch_records_in_approval`, spec line 1423): the switch is off by default; on is recorded as `sitting.words_qr` in the draft and in the approval's `configuration.sitting`; the switch never reaches a kit page
- **C5. Export: save first** (spec section A5, `design/SPEC_minimal_owner_heir.md:246`). See:
  - R-5 (`moh_a5_export_saves_first_and_folder_is_next_to_file`, spec line 1394): dialog at Export; plan in `<stem>-sitting/`
  - R-39 (`moh_a5_default_path_and_free_name`, spec line 1428): the path is `<config_dir()>/<owner> and <heir>.refugium`; `/ \ : * ? " < >`, the vertical bar and control characters in a name become `-`; an existing file gives " 2", then " 3"
  - R-41 (`sl13_empty_password_shows_no_password_line`, spec line 1430): an empty Password shows T51 on Signet, Main, Testnet and Regtest; Save is enabled; "abcd1234" keeps T26 on Signet and T27 on Main; `sl1_empty_password` still passes; T18's line moves to T51
- **C6. Approve (no node first, then with one if available)** (spec section A6, `design/SPEC_minimal_owner_heir.md:269`). See:
  - R-6 (`moh_a6_approval_shows_node_tip_as_date`, spec line 1395): first line with `<height>` and `<date>`; no 10-digit number on the page
  - R-7 (`moh_a6_no_node_asks_height_only`, spec line 1396): empty height field with focus on it, date prefilled, approve disabled until typed; H1 for "92a", H2 for 0 and (mainnet) 92,700, H3 for "14/12/2026"; "927 000" and "927,000" accepted
  - R-23 (`moh_a6_typed_height_misfit_asks`, spec line 1412): typed 92,700 on signet: C1's line shows and Approve is disabled; a height that fits its date passes; "These values are right" enables Approve and records `typing_confirmed`; regtest is not checked; a node's height is not checked; a right height with a date two years before the checkpoint shows C1's line (it names the date), and editing the date to today's clears it
  - R-32 (`moh_a6_one_line_order_h1_h2_h3_c1`, spec line 1421): each pair shows one line: H1 with H3 shows H1; H2 with H3 shows H2; H3 with a misfit shows H3 and no C1 line; C1's misfit with the doubt question shows C1's line, and "These values are right" clears both; fixing a shown line shows the next that applies; "both checks apply, one press answers both"
- **C7. The sitting starts** (spec section A7, `design/SPEC_minimal_owner_heir.md:326`). See:
  - R-16 (`moh_a7_instruction_per_route`, spec line 1405): three routes, three lines; the copy route shows the read button
- **C8. The sitting at the offline computer: tip check and start** (spec section B3, B3d, B3w, B2, `design/SPEC_minimal_owner_heir.md:381`). See:
  - M-2 (`moh_b3_enter_confirms_approved_tip`, spec line 1457): no HEIGHT_ASK; confirmed tip equals the approval's
  - M-3 (`moh_b3_edit_asks_and_doubts`, spec line 1458): HEIGHT_ASK, DATE_ASK, B3d's line on a low height
  - M-4 (`moh_b3w_stale_and_soon_lines`, spec line 1459): B3w's three lines (stale, height, time); `KEEP APPROVED LOCKS` goes on; `stop` exits 130 with nothing delivered
  - M-16 (`moh_tipcheck_prefilled_for_any_lock`, spec line 1471): a non-owner-heir lock policy shows B3 too
  - M-21 (`moh_b2_backup_list`, spec line 1476): one line per secret backup in backup order; a Drawn seed B adds its line; no root 1 line when both seeds are Drawn
- **C9. Randomness, dice, passphrase, wallet check** (spec section B4, B5, B5p, B6, `design/SPEC_minimal_owner_heir.md:416`). See:
  - M-5 (`moh_b5_no_dice_complete_screen`, spec line 1460): the next screen follows the last roll; B5's line begins "Hand-checkable dice:"
  - M-6 (`moh_no_passphrase_question`, spec line 1461): every switch off: no "Use a BIP39 passphrase" and no B5p on the route
  - M-19 (`moh_passphrase_switch_on_grown_seed_asked`, spec line 1474): switch on for grown seed B: one hidden entry after root 1's last roll, before B6; key B's fingerprint is the one with the passphrase; root 1 is never asked
- **C10. Backup form and the backup page** (spec section B7, B7h, B8, `design/SPEC_minimal_owner_heir.md:453`). See:
  - M-7 (`moh_b7_one_form_question`, spec line 1462): one question whose Enter shows every backup as a page; `hand` asks B7h once, and so do the second form's Enter and `both`
  - M-22 (`moh_b7_cannot_print_form`, spec line 1477): line mode or no RAM folder: the by-hand form of the question
  - M-32 (`moh_b7h_hand_form_and_b9_checks_it`, spec line 1487): Enter = words: B8 shows the words only, B9 refuses an ms1 entry with its line and accepts the words; `ms1`: the reverse; the other form is neither a match nor a mismatch
  - M-23 (`moh_b8_page_and_hand_lines`, spec line 1478): the page form's two instruction lines (printer found or not), the photo Shows line, the hand lines for the words and for the ms1 string; no "Open ... offline viewer" line; no file in the RAM folder after B8 (the folder's listing is empty)
  - M-29 (`moh_b8_page_whole_on_one_screen`, spec line 1484): at the pinned minimum size the frame holds the title, the ms1 QR (decoded back to the ms1 string), the 24 words and the ms1 string; one column or row fewer shows only the resize line
  - M-30 (`moh_b8_print_pipes_pdf_and_purges`, spec line 1485): with a fake `lpstat`, `lp` and `cancel` on a seam, `p` writes a PDF to `lp`'s stdin, `lp`'s argv holds no word and no ms1 string, B9's match runs `cancel -x <id>`, and a failed purge shows B13's line; with no default destination, no `p` in the footer
  - M-31 (`moh_b8_words_qr_only_when_on`, spec line 1486): off: one QR on the page and B9's line without "not the words QR"; on: two QRs, the CompactSeedQR decodes to the seed's entropy, B9's on-line and B11's on-`?` text
  - M-35 (`b8_titles_by_destination_and_steel_short_forms`, spec line 1490): B8's page title for root 1 is "ROOT 1: OFFLINE COMPUTER ONLY" and for seed C "SEED C: SIGNING DEVICE ONLY"; a steel backup of each writes its payload with "ROOT 1: OFFLINE PC" and "SEED C: DEVICE"; `payload::write` returns Ok; `blob` accepts both; a root numbered 10 writes "ROOT: OFFLINE PC" and returns Ok; RED today: `payload::write` with "ROOT 1: OFFLINE COMPUTER ONLY" returns ST-FILE-09
  - M-38 (`b8_root_page_has_no_compact_seedqr`, spec line 1493): with `words_qr` true, root 1's B8 page has only the ms1 QR and seed C's has both
- **C11. Check the backup** (spec section B9, B9c, B9m, `design/SPEC_minimal_owner_heir.md:519`). See:
  - M-8 (`moh_b9_readback_without_written_correctly`, spec line 1463): no "correctly?" line; a match needs no Enter and goes to B9c
  - M-34 (`moh_b9c_names_check_and_lists_status`, spec line 1489): after root 1's match: the root line and the list with Root 1 `made · backed up · checked`; after seed C's: the seed line; B13 shows the list; B11's `l` gives `load later`
  - M-9 (`moh_b9m_menu_line`, spec line 1464): the cut line, with and without `f`
  - M-40 (`moh_steel_to_paper_makes_b8_b9_b9c`, spec line 1495): B7 `steel`, SI-SF `f` where a page can be drawn: root 1's page, its check and "Checked: root 1's backup page matches."; no page: B7h once, then "Write root 1's ms1 string on paper, then press Enter." and both B9c lines read "paper copy"; B9m `f` on a steel read-back: the page and its B9c; never "written correctly"; B7's form stays steel
- **C12. Load the seeds onto the devices** (spec section B10, B11, `design/SPEC_minimal_owner_heir.md:580`). See:
  - M-10 (`moh_b10_compactseedqr_and_fingerprint`, spec line 1465): QR drawn; fingerprint equals seed B's
  - M-11 (`moh_b10_d_line`, spec line 1466): the `d` line, then the QR again
  - M-12 (`moh_b11_heir_qr_enter_skips`, spec line 1467): Enter records `on device` and goes on; `l` records `load later`; B11's two instruction variants
  - M-13 (`moh_drawn_owner_seed_gets_backup_then_qr`, spec line 1468): seed B's B8, B9, then B10; seed B's QR is never shown between root 1's B9 and seed B's B8
  - M-17 (`moh_steel_and_both_order`, spec line 1472): steel: B10 after root 1's steel read-back and its B9c, B11 after seed C's; both: B10 and B11 after the paper checks, every steel copy after B11 and before B12; Drawn seed B: its QR only after its own check; load later (`l`) with steel: seed B's steel steps at once, no page and no paper copy, then B11 (line mode too); with both: seed B's paper copy now and its steel copy in the steel series after B11, order root 1, seed B, seed C
  - M-20 (`moh_b10_b11_passphrase_lines`, spec line 1475): switch on: B10's passphrase line, B11's new passphrase line (ending "Otherwise press l.") and the `d` line; R-25 checks W2's two lines with <L> filled
  - M-25 (`moh_b10_footer_w_toggles`, spec line 1480): the footer text ("w: show the words. d: the device shows another fingerprint. l: load later."); `w` shows the words, `w` again the QR, Enter goes on from either
  - M-26 (`moh_esc_keeps_step_list`, spec line 1481): Esc on B2 to B13 opens today's step list, never B-STOP; Ctrl-Q opens ST-Q-01
  - M-27 (`moh_stop_questions_warn_exposed_seed`, spec line 1482): after B10 or B11 has shown a QR, B-STOP's `?` and ST-Q-01 carry the "wipe that device" sentence; before, they do not
  - M-33 (`moh_b10_load_later_makes_seed_b_backup`, spec line 1488): grown: `l` gives seed B's B8 with its Shows line, B9, B9c, then seed C's B8; the receipt holds the `seed` item and `device` `later`; Drawn: `l` makes no second backup and records `device` `later`
- **C13. Sheet, deliver, end, stop** (spec section B12 to B14, B-STOP, `design/SPEC_minimal_owner_heir.md:638`). See:
  - M-24 (`moh_b12_line`, spec line 1479): the new B12 line and its Shows line; Enter = no; `sheet` shows the on-screen sheet, no viewer line, no RAM file
  - M-15 (`moh_deliver_one_screen_and_end_line`, spec line 1470): one deliver screen; the result check line
  - M-18 (`moh_b14_no_stop_after_delivery`, spec line 1473): B14 never shows B-STOP; Enter wipes and exits 0
  - M-14 (`moh_stop_question_text`, spec line 1469): the cut line; `stop` exits 130
- **C14. Result and ready** (spec section A8, A9, `design/SPEC_minimal_owner_heir.md:686`). See:
  - R-17 (`moh_a8_compare_line`, spec line 1406): the cut line and the "The result check matches" button
  - R-18 (`moh_a9_rows_per_seed`, spec line 1407): the row texts for seed B and seed C; "Register", "Load and register", "Later"
  - R-35 (`moh_a9_seed_b_row_follows_device`, spec line 1424): the two A9 rows of seed B and the two of seed C by `device`; A10's owner row names seed B's backup when it has one; W1's page line for a seed with its own page; a `seed` item for a seed whose `device` is not `later` is RF_G4
  - R-8 (`moh_w1_grown_seed_with_own_page_loads_from_page`, spec line 1397): seed C's W1 line names its backup page, not `mr-sitting child`; with `words_qr` false it reads "Type the 24 words from seed C's backup page into the signing device." and with it true "Scan the CompactSeedQR on seed C's backup page with the signing device, or type its 24 words."
  - R-19 (`moh_w1_grown_owner_seed_create_walk`, spec line 1408): seed B grown: W1's regrow line and `mr-sitting child --letters B`
  - R-25 (`moh_w2_mismatch_line_names_seed_and_passphrase`, spec line 1414): the two mismatch lines of W2 with <L> filled

### KITS

- **K0. Kits page** (spec section A10, `design/SPEC_minimal_owner_heir.md:766`). See:
  - R-27 (`moh_kits_status_persists_and_reminds`, spec line 1416): A8's Next opens A10 first; each kit's check and Packed box are saved in the `.refugium` file at each change, with no Save press, and read back after a reopen; E17's line shows until every row's box is ticked
  - R-37 (`moh_a10_marks_and_added_kits_saved`, spec line 1426): mark, clear a mark, add a public-only kit, move a copy; close and reopen: all kept; Receive's state is unchanged by a mark
  - R-36 (`moh_a8_writes_backup_status_from_receipt`, spec line 1425): an owner-heir receipt with a `seed` item and `device` values gives the 0x0011 record's backups, copies, statuses and kits; reopen the file, the same record
- **K1. Show or print the wallet restore page** (spec section K1, `design/SPEC_minimal_owner_heir.md:844`). See:
  - R-9 (`moh_k1_public_page_strings_equal_result`, spec line 1398): every string on the page equals the accepted result's
  - R-20 (`moh_k1_save_path_and_browser_open`, spec line 1409): the save dialog prefilled `<folder>/<kit title> wallet restore page.html`; the file opens in the browser
  - R-26 (`moh_k1_page_items_and_passphrase_plates`, spec line 1415): a page lists the items it prints; with a switch on for any seat, every page carries every seat's key plate and, per such seat, K1's printed warning line, ending "Use a long passphrase and never store it with the kit."; K3 shows its line for a seat whose passphrase and key plate sit with a backup of it; with every switch off, no warning line
  - R-47 (`moh_page_numbers_every_code`, spec line 1436): for the fixture wallet the K1 view and the HTML list exactly: code 1 `Wallet birth`; `Wallet card, part 1 of 1`; `Seat check B`; `Seat check C`; `Key plate B, part 1 of 2`; `Key plate B, part 2 of 2`; `Key plate C, part 1 of 2`; `Key plate C, part 2 of 2`; each check's string equals the probe's mr `--seat-check` value
- **K2. Check the page** (spec section K2, `design/SPEC_minimal_owner_heir.md:907`). See:
  - R-10 (`moh_k2_skip_marks_not_read_back`, spec line 1399): status "wallet restore page made, not read back"; while E18 holds, K2 and "Skip the check" show "Receive stays off until one kit's wallet restore page is made and checked."
  - R-11 (`moh_k2_unknown_string_line`, spec line 1400): K2's no-match line; nothing ticks
  - R-24 (`moh_public_scan_refuses_seed_backups`, spec line 1413): ms1, 24 words, 96 digits, 64 hex, a value with a control character (a binary QR read as text), a word-list QR read one word per line (refused at Enter) and a wedge-typed ms1 (one key per edit); 32 hex digits with matching halves pass; a Restore field (Card strings, Card digest, Key plate, Seat check) refuses the same: each clears, the line shows and stays, nothing is listed or stored
- **K3. Pack the kit; Receive** (spec section K3, `design/SPEC_minimal_owner_heir.md:934`). See:
  - R-21 (`moh_k3_packed_checkbox`, spec line 1410): the check box sets "Packed" ("Sealed" for a Sealed heir kit); no typed word
  - R-28 (`moh_receive_off_until_kit_page_checked`, spec line 1417): "Receive" is disabled with E18's line until one kit page is made and checked; a skipped check keeps it off; ticking Packed after "Skip the check" leaves Receive off; ticking Packed before the page is made is refused (the box is disabled); one row checked turns Receive on whatever its box; W4's address screen carries its More sentence while E18 holds; a Build my own wallet and a restored wallet show Receive on and no ...
  - R-38 (`moh_k1_show_page_no_file_and_k2_from_photo`, spec line 1427): Show writes no file in the folder; K2's field is disabled while the page is shown; after the view closes, the strings from the shown page tick it; K3's box is enabled after a page is shown or printed; the statuses read "made and checked" and "made, not read back"
  - R-42 (`moh_receive_warns_until_a_device_checks_address`, spec line 1431): with no seed counted, Receive shows the W-31 line beside the address on an owner-heir or owner-heir-tr wallet, created or restored, and OP-RCV-NONE's note stays; one counted seed removes the line; no other template shows it

### OWNER RESTORE (5.1; the owner holds root 1's backup and the wallet restore page; fresh desktop)

- **O1. Node found by itself** (spec section R1, R2, `design/SPEC_minimal_owner_heir.md:959`). See:
  - R-43 (`moh_r2_candidates_from_processes_and_conf`, spec line 1432): through a fake process list, file system and conf the candidates are exact: `bitcoind -signet -datadir=/d` gives `/d/signet/.cookie` on port 38332; a conf with top-level `rpcport=1` and `[signet] rpcport=38339` gives 38339; `signet.rpcport=38340` gives 38340; another user's process is skipped; an unreadable command line is skipped
  - R-44 (`moh_r2_connects_alone_lists_several_drops_other_chain`, spec line 1433): with fake nodes: one synced node, R2 is passed by and the rail shows Node done; two, R2 lists both with the first preselected; a testnet4 node in a signet session is dropped; a node with chain "signet" and another genesis is dropped; none, the form and both lines
- **O2. Scan the wallet restore page** (spec section R3, `design/SPEC_minimal_owner_heir.md:989`). See:
  - R-45 (`moh_restore_page_named_and_headlined`, spec line 1434): the K1 view and the printed HTML start with the headline; A10's row reads "Wallet restore page: not made"; the buttons read "Show wallet restore page" and "Print wallet restore page"; the save path ends ` wallet restore page.html`; no rw holder-visible constant in `create/texts.rs`, `restore/texts.rs` or `texts.rs` contains "public page" (case-insensitive)
  - R-46 (`moh_r3_never_scan_root_or_seed_line`, spec line 1435): R3 and H3 show the line with an empty field, before any scan
  - R-48 (`moh_r3_panel_names_missing_codes`, spec line 1437): scans out of order with a repeat and two misses give "Read 6 of 8 codes. Still needed: code 4 (Seat check C), code 8 (Key plate C, part 2 of 2)." (8 codes by the order above); before the card, "Read 2 codes so far. Still needed: Wallet card, ..."
  - R-49 (`moh_r3_waits_for_seat_checks_and_refuses_substituted_plate`, spec line 1438): in the `restore_check.rs` harness (extends the architect's probe E1): the card and both plates without the checks give no auto-check, and the panel lists both seat-check codes; plus both checks give Checked, CHECKED_TEXT and Watch on; the substituted plate @1 plus both checks gives VerifyRefused and Watch off; CHECKED_TEXT never shows in any state but Checked
- **O3. Checked, Watch, scan start** (spec section R4, `design/SPEC_minimal_owner_heir.md:1032`). See:
  - R-12 (`moh_r3_scan_checks_at_once_and_watch_creates`, spec line 1401): no "Review and check" click once every code but code 1 is read; one Watch click, then A5's Save (R-60), makes the wallet
  - R-50 (`moh_r4_w3_no_more_and_no_skip_checks`, spec line 1439): R4 and W3 expose no More; no rw holder-visible text contains "Skip Checks"; `create_6_9.rs:378`'s pinned Reg text ends "and accept it on the device."; T-CE-17's test pins the new REGISTER_INTRO
  - R-30 (`moh_k1_restored_page_general_warning`, spec line 1419): a restored wallet's "Wallet restore page" holds code 1, the card, the seat checks and exactly the key plates read at R3, and K1's general warning line (ending "Use a long passphrase and never store it with the kit.")
  - R-51 (`moh_birth_code_written_and_scan_start`, spec line 1440): a created fixture wallet's page has code 1 `wallet birth: signet <tip> <date> <name>`; restore reads it; the import's timestamp is block S's median time and the rescan start is S = min(h, H(d)) − 144; a typed h above H(d) gives H(d) − 144; a testnet4 code in a signet session shows the refusal line
  - R-52 (`moh_r4_month_year_and_floors`, spec line 1441): no code 1: R4 shows the line; March 2026 gives S = H(2026-02-01) − 144; empty on signet gives 300,000; a fake tip of 50,000 on testnet4 gives 0; a month before the floor is accepted
  - R-62 (`moh_restored_page_code1_unknown_yet`, spec line 1451): a restored fixture wallet whose R3 read no code 1: K1's view and HTML print `Code 1 of <N>: Wallet birth` with `wallet birth: signet unknown yet watch-<id8>`, and the codes' numbers equal a created wallet's page with the same seats and plates; R3 reading that page lists no code 1 under "Still needed", holds no birth, and R4 shows "Code 1 has no birth date yet. ..."; `wallet birth: main unknown yet Family trust ...
- **O4. Birth, missing payments** (spec section 5.1 after the check, `design/SPEC_minimal_owner_heir.md:1098`). See:
  - R-53 (`moh_missing_payments_line`, spec line 1442): it shows only after a first scan with S above the floor; "Scan again from block 300,000" rescans from 300,000 and removes the line; "Nothing is missing" removes it, and it stays removed after save and reopen; it shows again after reopen when neither was pressed
  - R-63 (`moh_birth_set_at_check_day_before_first_tx`, spec line 1452): fake node, signet, no code 1: (a) empty month (S = 300,000), one transaction at block 300,500: after the scan's end `0x0012`'s birth is 300,356 with block 300,356's UTC date and `fixed` true, K1 prints it, and a restore from that page starts at or before 300,212; (b) a month typed (S above the floor): after the first scan's end the birth is null and code 1 reads `unknown yet`, then "Nothing is missing" sets it; (c) ...
  - R-64 (`moh_birth_rolls_forward_while_no_transaction`, spec line 1453): fake node, signet, a restored wallet with no code 1, an empty month, no confirmed transaction, fake tip 310,000: the check sets `0x0012`'s birth to 309,856 with its UTC date, `fixed` false. Reopened with the catch-up complete (`loadwallet` returned, `getwalletinfo` `scanning` false, `initialblockdownload` false) at tip 310,288: the birth is 310,144 with its date, and K1's view and HTML print it as code 1. Left ...
  - R-65 (`moh_birth_fixes_at_first_transaction_and_never_changes`, spec line 1454): the R-64 wallet, a confirmed transaction at block 310,400 and tip 310,500: the next completed scan sets the birth to 310,256 with `fixed` true; a later completed scan at tip 320,000 leaves it; with that transaction reorged out of the fake chain the birth is unchanged (E35); a wallet whose code 1 read 301,234 and whose first scan finds a transaction at 301,500: birth 301,356, fixed; a floor rescan that finds a ...
  - R-66 (`moh_created_and_code1_births_roll_forward`, spec line 1455): a created fixture wallet (A8 birth 301,234, `fixed` false): its record, K1's string before any scan read `wallet birth: signet 301234 <date> <name>`; after a completed catch-up at tip 311,000 with no transaction the birth is 310,856 and K1 prints it, and a restore from the string printed at the sitting still reads (R-51's start S = min(h, H(d)) − 144, earlier than the new birth's); a created wallet that receives a ...
- **O5. Set up a signing device on the restored wallet** (spec section R5, W1r, W1s, W1g, W2r, `design/SPEC_minimal_owner_heir.md:1083`). See:
  - R-13 (`moh_r5_restored_wallet_offers_device_setup`, spec line 1402): a restored owner-heir wallet shows "Set up a signing device" and no seed rows; W1r's question and its three answers; no `mr-sitting child` on W1r or W1s; a restored `2of3-heir` card shows today's device walk and no R5 button, never W2r's field
  - R-54 (`moh_r5_setup_button_primary_until_a_seat_counted`, spec line 1443): a restored wallet shows the line, and the button is primary; after W4 matches for one seat, the line is gone and the button is secondary; the same after save and reopen
  - R-56 (`moh_w1r_asks_what_the_holder_has`, spec line 1445): W1r shows the question and the three answers with the card's letters (B, C); each answer leads to W1s, W2r or W1g; W1s's line and button; Back from W1s returns to W1r
  - R-15 (`moh_r5_w1g_letter_equals_sitting_letter`, spec line 1404): create then restore: each W1g command's `--letters` equals the letter the sitting gave that seat
  - R-57 (`moh_no_offline_computer_guide`, spec line 1446): W1g and A7's no-terminal variant show the line; "How" shows the six steps in order; "Close" returns
  - R-55 (`moh_texts_name_root_1_and_seed_pages`, spec line 1444): no rw holder-visible text contains "KEEP; DO NOT LOAD"; W1r, W1g and E15's texts name "ROOT 1" and "SEED <L>"
  - R-58 (`moh_device_holds_seed_label`, spec line 1447): W1g, W1s and create's W1 show "My device now holds my seed"; no "Loaded" or "Done" on them
  - R-14 (`moh_r5_w2r_matches_fingerprint_to_seat`, spec line 1403): the 8 characters typed (R-59's cases) match a seat's fingerprint from the plates and lead to W3 for that seat; no seat buttons and no "None of these"; a typed no-match shows both no-match lines; root 1's fingerprint matches no seat
  - R-59 (`moh_w2r_typed_fingerprint`, spec line 1448): seat @0's fingerprint typed in upper case with a space after 4 characters (e.g. "7C1E 2A90" for 7c1e2a90) goes to W3 with "This device spends any time."; the heir seat shows "spends after block <lock>"; "deadbeef" (no seat) shows both no-match lines and keeps the field; "7c1e2a9" and "7c1e2a9g" show the format line; create's W2 is unchanged
  - R-60 (`moh_restore_watch_saves_file_first`, spec line 1449): Watch shows A5 prefilled `<config_dir>/Owner and Heir.refugium` from code 1; without code 1 the name is `watch-<id8>.refugium`; Cancel returns to R4 with no Core wallet created; after Save the file has `0x0012` with birth and `scan_from`; after W2r, W3 and W4 the seat's three dates are set; close and reopen restores the wallet page, the missing line state and the counted seat

### HEIR RESTORE (5.2; GUI and signing device only; the heir holds seed C's backup page and the wallet restore page)

- **H1 to H3. R1 to R3 with the heir's wallet restore page** (spec section H1 to H3, `design/SPEC_minimal_owner_heir.md:1075`). See:
  - R-43 (`moh_r2_candidates_from_processes_and_conf`, spec line 1432): through a fake process list, file system and conf the candidates are exact: `bitcoind -signet -datadir=/d` gives `/d/signet/.cookie` on port 38332; a conf with top-level `rpcport=1` and `[signet] rpcport=38339` gives 38339; `signet.rpcport=38340` gives 38340; another user's process is skipped; an unreadable command line is skipped
  - R-45 (`moh_restore_page_named_and_headlined`, spec line 1434): the K1 view and the printed HTML start with the headline; A10's row reads "Wallet restore page: not made"; the buttons read "Show wallet restore page" and "Print wallet restore page"; the save path ends ` wallet restore page.html`; no rw holder-visible constant in `create/texts.rs`, `restore/texts.rs` or `texts.rs` contains "public page" (case-insensitive)
  - R-46 (`moh_r3_never_scan_root_or_seed_line`, spec line 1435): R3 and H3 show the line with an empty field, before any scan
  - R-48 (`moh_r3_panel_names_missing_codes`, spec line 1437): scans out of order with a repeat and two misses give "Read 6 of 8 codes. Still needed: code 4 (Seat check C), code 8 (Key plate C, part 2 of 2)." (8 codes by the order above); before the card, "Read 2 codes so far. Still needed: Wallet card, ..."
  - R-49 (`moh_r3_waits_for_seat_checks_and_refuses_substituted_plate`, spec line 1438): in the `restore_check.rs` harness (extends the architect's probe E1): the card and both plates without the checks give no auto-check, and the panel lists both seat-check codes; plus both checks give Checked, CHECKED_TEXT and Watch on; the substituted plate @1 plus both checks gives VerifyRefused and Watch off; CHECKED_TEXT never shows in any state but Checked
- **H4. R4 (code 1 or the month field; A5's save at Watch)** (spec section H4, `design/SPEC_minimal_owner_heir.md:1075`). See:
  - R-12 (`moh_r3_scan_checks_at_once_and_watch_creates`, spec line 1401): no "Review and check" click once every code but code 1 is read; one Watch click, then A5's Save (R-60), makes the wallet
  - R-51 (`moh_birth_code_written_and_scan_start`, spec line 1440): a created fixture wallet's page has code 1 `wallet birth: signet <tip> <date> <name>`; restore reads it; the import's timestamp is block S's median time and the rescan start is S = min(h, H(d)) − 144; a typed h above H(d) gives H(d) − 144; a testnet4 code in a signet session shows the refusal line
  - R-52 (`moh_r4_month_year_and_floors`, spec line 1441): no code 1: R4 shows the line; March 2026 gives S = H(2026-02-01) − 144; empty on signet gives 300,000; a fake tip of 50,000 on testnet4 gives 0; a month before the floor is accepted
  - R-60 (`moh_restore_watch_saves_file_first`, spec line 1449): Watch shows A5 prefilled `<config_dir>/Owner and Heir.refugium` from code 1; without code 1 the name is `watch-<id8>.refugium`; Cancel returns to R4 with no Core wallet created; after Save the file has `0x0012` with birth and `scan_from`; after W2r, W3 and W4 the seat's three dates are set; close and reopen restores the wallet page, the missing line state and the counted seat
- **H5. R5: W1r's answer "A page titled SEED ...", W1s from seed C's page, W2r typed with the heir seat's fingerprint, W3, W4** (spec section H5, `design/SPEC_minimal_owner_heir.md:1075`). See:
  - R-61 (`moh_heir_restore_inherits_restore_rules`, spec line 1450): the heir fixture page restores through H1 to H5: R2 passed by (fake single node); the never-scan line; the auto-check after both seat-check codes; the A5 name from code 1; W1r to W1s; W2r typed with the heir seat's "spends after block <lock>"; W4 counts the seat and the primary button turns secondary
  - R-56 (`moh_w1r_asks_what_the_holder_has`, spec line 1445): W1r shows the question and the three answers with the card's letters (B, C); each answer leads to W1s, W2r or W1g; W1s's line and button; Back from W1s returns to W1r
  - R-59 (`moh_w2r_typed_fingerprint`, spec line 1448): seat @0's fingerprint typed in upper case with a space after 4 characters (e.g. "7C1E 2A90" for 7c1e2a90) goes to W3 with "This device spends any time."; the heir seat shows "spends after block <lock>"; "deadbeef" (no seat) shows both no-match lines and keeps the field; "7c1e2a9" and "7c1e2a9g" show the format line; create's W2 is unchanged
  - R-13 (`moh_r5_restored_wallet_offers_device_setup`, spec line 1402): a restored owner-heir wallet shows "Set up a signing device" and no seed rows; W1r's question and its three answers; no `mr-sitting child` on W1r or W1s; a restored `2of3-heir` card shows today's device walk and no R5 button, never W2r's field
- **RW-13b check (row M-38): at the sitting's B8, root 1's page holds only the ms1 QR (no CompactSeedQR) and seed C's page holds both; the heir's root page shows no CompactSeedQR** (spec section B8 page, E-SIT-84, `design/SPEC_minimal_owner_heir.md:481`). See:
  - M-38 (`b8_root_page_has_no_compact_seedqr`, spec line 1493): with `words_qr` true, root 1's B8 page has only the ms1 QR and seed C's has both
