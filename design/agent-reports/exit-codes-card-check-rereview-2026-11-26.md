# Scoped re-review: step 7's card-check row (e76999a7, 013f3ebf)

Reviewer: Claude (Opus 5.5), 2026-11-26. Worktree /home/user/fx/refugium-wallet, branch
fx/refugium-wallet. mr side read at /home/user/fx/mnemonic-refugium, HEAD 9131377b0 (the
pinned rev; Cargo.lock pins `rev=9131377b066a…`). No source edited.

Verdict: **0 Critical / 1 Important / 2 Minor / 3 Nit.** The fold does what FOLLOWUP
rw-mrgui-card-check-row says, the extraction is correct against mr's output, the role table
is verbatim, and the step 7 gate is unchanged. The Important item is in the FOLLOWUP itself
(and mr's FIX §10), not in the code: mr says to do the card check *before engraving*, and
step 7 opens only after every plate is ticked engraved.

## Important

**I1. The card check is placed after engraving; mr's line says "before engraving".**
- Where: crates/refugium-view/src/create/late.rs:1745-1750 (table and note only on the step 7
  Part 2 row); crates/refugium-view/src/create/mod.rs:3566 (`n > 5 && … self.step_done(n - 1)`:
  preset step 7 opens only when step 6 Engrave is done; Build my own the same at :3558);
  texts.rs:128 (T-CE-53 "with MR1_CARD typed from the steel card").
- mr's text (guard.rs:3162, 3173-3180): "`mr` cannot tell which seat a holder belongs at: …
  So, before engraving: if this run re-mints a lost card, check it with `mr verify MR1_CARD …
  --digest KIT_DIGEST` … and if that check fails, engrave nothing, record nothing …; otherwise,
  read the role table this run prints against your own plan". The `--root` form is also
  "So, before engraving, read the role table …".
- Scenario: a Mint with a swapped role, or a re-mint whose inputs differ from the lost card.
  Step 5 shows mr's lines from the first `kit ` line on (mod.rs:5044), so the role table is on
  no screen before step 6. The user engraves and ticks every plate at step 6; only then does
  step 7 open and show the role table and T-CE-53. The note's own wording ("MR1_CARD typed from
  the steel card") assumes the card is already engraved. Every plate of a wrong set is on steel
  before the one check that can catch it is presented. This is what the FOLLOWUP asked for, so
  the fold is faithful; the defect is in the FOLLOWUP/FIX's choice of step.
- Fix (needs a ruling, since it changes the FOLLOWUP): show mr's role table and the card-check
  line at step 5 (Minted card, before "Continue to Engrave"), with a tick that gates step 6
  (or at least step 6's first Engraved tick), and keep the step 7 row as the after-engraving
  repeat. Reword T-CE-53 so the re-mint check runs before engraving, on the printed card. File
  it against mr's FIX §10 too (companion), since mr's own text chose "the closing sitting".

## Minor

**M1. "KIT_DIGEST from the kit sheet" can point at this Mint's own digest.**
- Where: texts.rs:128 (T-CE-53); SPEC_create_6_9.md:152 and the T-CE-53 row.
- mr says "KIT_DIGEST the card digest your kit notes give, never <digest>, the one this run
  prints". mr-gui prints new kit sheets for this Mint (`save_kit`, mod.rs:4897), and each kit
  sheet prints the card digest (SPEC_ui_refugium_wallet.md:3329). A user who re-made a lost card
  and takes "the kit sheet" to mean the sheet just printed types this run's digest, and the
  check passes whatever the inputs were. mr's line right above says "never …, the one this run
  prints", which limits this to Minor.
- Fix: "KIT_DIGEST from the kit sheet of the lost card (made before this Mint), never the
  digest this Mint printed".

**M2. Extraction bounds differ from mr's FIX §10.** mr's FIX_seat_swap_verify_step.md:249 says
"up to, not including, the line starting 'from now on, in the stored numbering'"; the FOLLOWUP
says "up to the … line"; rw's spec and code (late.rs:551-561) include it. Including it is
harmless (it is mr's own `--keys` line, verbatim) and arguably more useful, but the two
documents disagree. Fix: one line in SPEC_create_6_9 C9-5 item 3 saying the end line is
included on purpose, or ask mr's FIX author to align §10.

## Nit

- N1. The `--root` leg of c69_card_check_row builds the line from the constants
  (`format!("{CARD_CHECK_HEAD}, {CARD_CHECK_PLAN}")`, create_6_9.rs:~620) rather than from a real
  root-mode Mint. rw does make root-mode runs: `request` sets `root_record` (run.rs:197-203), and
  mr's `root_mode = !a.root.is_empty() || record.is_some()` (app/create.rs:1764), so the W2
  grown-root path gets the `--root` line. A real-run row on that path would pin it. The constants
  equal `card_check_line(_, _, true)` today, so this is coverage only.
- N2. "Step 7" is preset numbering; for Build my own the closing step is 8 (`first_late() + 1`).
  The new slint comment and texts say "step 7", as the existing ones do.
- N3. T-CE-53 says "if this Mint re-made a lost card"; rw already uses "re-Mint" for running
  Mint again on the same draft (texts.rs:333). Two different things with one word; consider
  "if you made this card again because one was lost".

## Answers to the five questions

1. **Matches the FOLLOWUP and mr's output.** Yes. Measured on mr's goldens (all
   `m13a_fold_r5__*_create`, `pe__create_height8_out`, `gs__create_height31_out`, and the root-mode
   runs in `fj1_base/runs.json`, `fj2_base/runs.json`): each create output has exactly one
   `role table (` line, one `from now on, in the stored numbering` line, one `closing checklist:`
   and one card-check line. Read: mr prints the table once per run (app/create.rs:4255, one call
   site, not in a loop), as one contiguous block with the refuge tables put in before the
   `--keys` line (:4266-4277), so the start/end markers cannot catch a different block. Multi-shape
   cards change only the seat lines (`shape k:` prefixes), not the markers. The card check is one
   `  - ` line with no continuation lines, so `closing_rows` gets it whole. `is_card_check` uses
   `mr_codec::guard::CARD_CHECK_HEAD` from the pin, so a rewording upstream turns into a failing
   count in c69_closing_checklist_rows (`== 1`), not a silently missing table. The table goes only
   on the row where `is_card_check` holds (late.rs:1745); every other row gets an empty table and
   note. Wrong-line risk: none found. No other mr line starts with `role table (`, and the search
   for the end line starts at the table.
2. **Verbatim and gate unchanged.** Yes. `role_table` returns a slice copy of stdout. mr-gui
   joins it with "\n" into one SelectableNotice (create.slint:3520) and alters nothing.
   `closing_done` (late.rs:1930-1941) and `set_closing_tick` (:1757) are unchanged by the diff.
   Ticks are still keyed by line text, every row is still required, and no new path reaches done.
   The card-check row is ticked like the others.
3. **Note truth and `--root`.** The note is chosen by content (`contains("`mr verify ")`), which
   matches mr: `card_check_line` prints the re-mint half only when `!root`, and root mode includes
   rw's `--root-record` runs (see N1), so rw's grown-root path correctly gets the table and no
   note. "Runs on the offline computer, with the others" agrees with T-CE-05. Completeness fails
   on timing (I1) and on which digest is meant (M1).
4. **Tests.** Not vacuous. c69_card_check_row runs the real `api::create` (`RealApi` in
   support/c69.rs:82) and works out the expected table on its own. It covers the other-rows-empty
   case, the missing end line and the root-form note. c69_card_check_row_shown checks the bridge
   data and, through `shows_line`, each table line and the note on screen. Gaps: a missing start
   marker is covered only by the `["after"]` case; a real root-mode run has no row (N1). I did not
   run mutants (no source edits allowed), so the claim that `shows_line` could not find the table
   lines elsewhere on the step 7 page is read, not measured.
5. **Wallet-safety invariants.** None weakened. The table and note are recomputed from
   `m.stdout` on every `closing_checklist()`. A new Mint replaces `Minted` (stdout and
   `late::Late::default()`), and the card-check line carries this run's digest, so no stale table
   or tick survives an input change. No fixture data is involved: the table is only ever mr's
   stdout from the real call.

## Measured vs read

- Measured: `cargo test --locked -p refugium-view --test create_6_9 -- c69_card_check_row
  c69_closing_checklist_rows`: 2 passed. `cargo test --locked -p mr-gui --test gui_tests --
  --exact create_6_9_behaviour::c69_card_check_row_shown`: 1 passed (one per process).
  CARGO_PROFILE_*_DEBUG=0, CARGO_INCREMENTAL=0, no --release. Golden-file marker counts with
  grep/python, as listed under question 1.
- Read: guard.rs:3082-3180, :3346; app/create.rs:686-797, 1755-1775, 4235-4277;
  app/create/rootrun.rs step1; FIX_seat_swap_verify_step.md §10 and SSV-W1/W2; rw late.rs,
  mod.rs step_open/closing_done/save_kit, run.rs request, create.slint, texts.rs, both tests,
  SPEC C9-5 item 3 and the T-CE-53 and TRACE rows; FOLLOWUPS close line (format matches the
  other 28 `status=closed@` lines).
