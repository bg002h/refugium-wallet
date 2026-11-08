**⚠** r3: 0C/1I/9M/3N

# Review r3 (FINAL): W14S2 S6 spec, rw spec/w14s2-s6 @ 550f02457e456963aeda56b29f91bf7ae22bf9c2 (base 8b0d8d16)

Scope: whole artifact (`git diff 8b0d8d16..HEAD` minus design/agent-reports/): the spec, scripts/s6-spec-gate.sh, ci filter lines, scripts/README.md row, FOLLOWUPS entries. Reviewer: Opus, adversarial, read-only.

## Work log (machine checks run by this reviewer)
- Gate copy (rm of tmp disabled, TMPDIR in scratch) run on the spec: rows S6-M01..M09, S6-V01, S6-P01 ok against installed `mr 0.1.0-alpha.1 (93643997)`; outputs kept for inspection.
- `git merge-base --is-ancestor 93643997 e329ab29` true; `git diff --stat 93643997 e329ab29 -- crates/` empty; origin/master == e329ab29.
- Heir-card mode changes (S6-M01 executor, M02 sealed, M03 open) give the SAME card (same chunks, set id 3ba462207e49ea3a) with different kit lines; `set_person_heir_card` -> `changed(true)` -> `clear_card()` (create/mod.rs:1814-1817, 685, 723-729), so §S6-6's "clears the card first" holds and the per-kit saved state cannot survive a mode change.
- S6-M01 re-run at --height 380000 --time 1824000000: same card; kit lines differ only in the re-mint lines (81, 152, 274), as §S6-6 says.
- S6-M01 with all five consent flags added: same card; kit lines differ only in the re-mint line, which gains "the consent flags (...)" (see M-3).
- Extra rows (scratch only): cyclic executors (heir1/heir2 each Heir+Executor keeping the other's card), Co-signer+Executor executor, Co-signer+Heir+Executor keeping another heir's card: all exit 0; titles/no-card lines follow §S6-3 in each; no new reachable kit refusal found.
- Existing tests that change: every "Plate plan"/"What each kit gets"/"Continue to Plate plan" assert in crates/ grepped; the three named are the only Build my own ones (round_screens.rs and create_round.rs hits are the preset entry's minted_example / texts).
- `card (` chunk appears only before the plate lines (S6-M01.out L66-68), so no later plate line a per-kit save writes holds the card.

## Important

### I-1 [author] The per-kit Save adds a fifth kind of file Refugium writes, but SPEC_ui §10.3's "It writes exactly four kinds of file" list gets no erratum and no build-impact line
- Location: §S6-6 (SPEC_w14s2_s6_kits.md L211-229, the per-kit Save); §S6-10 errata (L484-491) and §S6-12 (L533-549) are silent. Contradicted text: design/SPEC_ui_refugium_wallet.md L5375-L5389 (§10.3 "This round (draft 23)"): "It writes exactly four kinds of file: two only to a path the holder picks in a save dialog, a minted card's "Save as text file…" (§8.3) and "Save unsigned PSBT…" (§12.3); and the scan record, …; and the remembered cookie files, … and the text file holds role tokens, never names."
- Failure: a Sonnet builder follows §S6-12 (items 2 and 7 are the only SPEC_ui edits it owes) and ships a third save-dialog file kind while the binding UI spec still states, as a privacy guarantee, that Refugium writes exactly four kinds of file with only two via a save dialog. The gate (§S6-14) cannot catch it and no test pins §10.3. Every other S6 departure from SPEC_ui text has an erratum (E1..E7) and r2 I-1 was the same class (a SPEC_ui text left contradicted).
- Fix (exact; run: patched spec copy, `scripts/s6-spec-gate.sh <copy>` rc 0, "cites 14, texts 8, W 10, mr rows 9, mr subcommands 4, failures 0"; both "in place of" texts found exactly once in whitespace-folded SPEC_ui):
  1. In §S6-10, directly after the line beginning "- **S6-E8 (W65, W66).**" (the second S6-E7 renamed by M-1; if M-1 is not folded, after the line beginning "- **S6-E7 (W65, W66).**"), add the line:
     `- **S6-E9 (walk K5).** SPEC_ui §10.3's list of the files Refugium writes, "It writes exactly four kinds of file: two only to a path the holder picks in a save dialog" (at rw:design/SPEC_ui_refugium_wallet.md@8b0d8d16:L5377-L5378 "It writes exactly four kinds of file: two only to a path the holder"): on Build my own, a kit card's "Save this kit's notes" (§S6-6) is a fifth kind, written only to a path the holder picks in the save dialog; it holds one kit's notes, with role tokens and no names. Why: Brian "A) and after successful save, the button should say something to indicate save already completed." (K5 adds the button).`
  2. In §S6-12, directly after item 7's last line "   constants pinned against SPEC_ui §8.3 (texts.rs:702).", add the line:
     `8. (`owed-to-build`) SPEC_ui §10.3's "This round" paragraph (S6-E9) reads "It writes exactly five kinds of file: three only to a path the holder picks in a save dialog, a minted card's "Save as text file…" (§8.3), a Build my own kit card's "Save this kit's notes" (design/SPEC_w14s2_s6_kits.md §S6-6) and "Save unsigned PSBT…" (§12.3); and the scan record," in place of "It writes exactly four kinds of file: two only to a path the holder picks in a save dialog, a minted card's "Save as text file…" (§8.3) and "Save unsigned PSBT…" (§12.3); and the scan record,", and "and the text file holds role tokens, never names" reads "and the text files hold role tokens, never names".`
  3. FOLLOWUPS entry (append to design/FOLLOWUPS.md, rw "## slug" form):
     ```
     ## s6-spec-ui-files-written

     - Tier: S6 (mr-gui Create step 6)
     - Status: owed-to-build
     - Owning phase: S6 build
     - Source: design/agent-reports/review-w14s2-s6-spec-r3.md I-1; design/SPEC_w14s2_s6_kits.md §S6-12 item 8, S6-E9
     - Owed: SPEC_ui §10.3 "This round" says Refugium writes exactly five kinds of file, three to a path the holder picks in a save dialog: a minted card's "Save as text file…", Build my own's per-kit "Save this kit's notes" and "Save unsigned PSBT…"; "the text files hold role tokens, never names".
     ```

## Minor

- M-1 [fold 550f024] §S6-10 has two errata labelled S6-E7 (L490 "S6-E7 (walk K2)", L491 "S6-E7 (W65, W66)"); §S6-12 item 7 and FOLLOWUPS `s6-wording-review` cite "S6-E7" ambiguously. Fix: rename L491's label "- **S6-E7 (W65, W66).**" to "- **S6-E8 (W65, W66).**" (no reference to that erratum exists; grep run).
- M-2 [fold 550f024] §S6-12 item 7 is `owed-to-build` but has no FOLLOWUPS entry (items 1-6 each have one), and it gives no exact SPEC_ui sentence (only the constant's text is fixed). Fix: append to design/FOLLOWUPS.md "## s6-no-card-line-executor-kit" with "- Tier: S6 (mr-gui Create step 6)", "- Status: owed-to-build", "- Owning phase: S6 build", "- Source: design/SPEC_w14s2_s6_kits.md §S6-12 item 7, §S6-3, S6-E7 (walk K2)", "- Owed: SPEC_ui §8.3 gets, directly under the no-card line, the bullet: on Build my own, when the row whose token mr's `card: none` line names has more than one kit, the line (hint role) \"The card and this heir's key plates are in <the Executor row's title>'s kit (Executor).\"; texts.rs gets `NO_CARD_LINE_EXECUTOR_KIT` holding it, listed in WALK2_PR3_SPEC."
- M-3 [author] §S6-6 L248-249 says the same card minted again "differs only in the re-mint line's `--height` and `--time`"; run: S6-M01 with all five consent flags gives the same card and a re-mint line that also gains "the consent flags (`--same-seed`, `--lockup-slot`, `--lockup-no-window`, `--reorder-slot`, `--hot-cold-seed`)". `tick_consent` re-Mints without clearing (create/mod.rs:3221-3234), so a per-kit saved state can survive a consent tick. The saved line still re-makes the card at its pinned height (it minted then without the flag), so no false state; only the stated reason is incomplete. Fix: replace "differs only in the re-mint line's `--height` and `--time`" with "differs only in the re-mint line's `--height`, `--time` and consent flags".
- M-4 [author] Uncited cite wrong line: §S6-0 L11 "at rw:design/SPEC_w14s2_s4_create.md@8b0d8d16:L728 "**Step 6's kit cards** are today's step 5 kit cards"": the anchor is at L725 (`git show 8b0d8d16:design/SPEC_w14s2_s4_create.md | grep -n` gives 725). The gate skips it (no "(at"). Fix: "L728" -> "L725" in that cite (run: with "(at" added the gate reports "ok cite …L725", rc 0). The other four uncited cites (L69, L114, L196, L286) check OK by script.
- M-5 [author] SPEC_ui D24-E34 (4) (L906-L912) says a kit card's "Tab stops are its "Show this kit's notes" and, open, its notes block"; S6 adds "Save this kit's notes" and the per-kit "Saved to <path>." block (and a plain card's button) with no erratum, and states no Tab order. Derivable from layout (left to right, top to bottom), so Minor. Fix: add to §S6-6 after "Each kit's state is its own.": "On Build my own a kit card's Tab stops are, in order, "Show this kit's notes", "Save this kit's notes", its "Saved to <path>." line while shown, and, open, its notes block; a plain "Kit" card's are its block, its button and its "Saved to <path>." line."
- M-6 [author] A per-kit save of kit B to the file kit A was saved to (holder edits the path and confirms Replace) leaves A's card showing "Saved. Save again" and "Saved to <path>." while the file holds B's notes. Conditions: path edited away from the default AND Replace confirmed (the replace question warns). Same class as filed s6-spec-r1-m2 (per-kit vs whole-file); extend that entry to kit vs kit.
- M-7 [pre-existing, S4] On Build my own, step 5's "Keep a copy" text is SPEC_ui's KEEP_COPY_TEXT ending "Each holder needs their own kit's part (step 5 shows which)." (texts.rs:519-522, set for every entry at mr-gui create_round.rs:746), but Build my own's kits are on step 6, beside the per-kit Save S6 adds. S6 re-labels that section's button (S6-E4) but leaves its pointer wrong. Fix (needs a wording choice, so for the coordinator): a Build my own form reading "(step 6 shows which, and saves each kit's notes)", PROVISIONAL as S6-W6.
- M-8 [author] §S6-12 item 2 places the pointer "under S5's" (FOLLOWUPS s6-spec-ui-pointer); S5's pointer is still owed-to-build (FOLLOWUPS L2591 `s5-spec-ui-pointer`), not in SPEC_ui (only S4's at L4293). Lands fine if S5's build lands first; else the builder must choose. Fix: "under S5's (or, while S5's is absent, under S4's line "The Build my own entry (step 1's fourth card) is specified in design/SPEC_w14s2_s4_create.md.")".
- M-9 [author] Row S6-M07's title says the Executor's kit is "unsealed", but its `out sealed in a tamper-evident bag: …` is heir1's kit and nothing pins helper1's kit (the gate's `out!` is whole-stdout); the row is cited nowhere. Fix: retitle "```mr-row S6-M07 an Executor who keeps no heir's card still gets a kit (helper1, no card: none line); the Sealed heir's kit (heir1) holds the bag" (run: gate rc 0, "ok row S6-M07").

## Nit

- N-1 [author] §S6-0 L64 "mr names them `creator`, `cosigner1` (two kits) and `helper1` (rows S6-M01, S6-M02)": S6-M02 has no helper1.
- N-2 [fold 550f024] §S6-12 item 7 cites "texts.rs:702" with no commit; S5's build will move it (cite `@8b0d8d16`).
- N-3 [author] §S6-6 L271-272 "(`Verify`, `Procedure` in at mr:…" reads "in at"; write "in mr:crates/mr-cli/src/main.rs (at mr:…)" so the gate checks the cite.

## Lesson question
Which mr refusals (create, procedure, verify) can the GUI's printed requests reach that no S6 rule pre-empts? None found. S6 adds no request; `--role`/`--heir-card` refusals are pre-empted per §S6-9 (rows S6-M05, S6-M06 re-run); scratch rows for cyclic executors, Co-signer+Executor and Co-signer+Heir+Executor all mint. `mr procedure` (S6-P01) and each kit's `mr verify` (S6-V01, creator digest check) run as printed; the K6 line's bare `mr verify` is pointer text (Brian's verbatim, settled), not a command to run.

## Re-review attribution
Fold 550f024 (controller, Opus): 0 C, 0 I, 2 M (M-1, M-2), 1 N (N-2). Author text (Opus implementer, medium): I-1, M-3, M-4, M-5, M-6, M-8, M-9, N-1, N-3. Pre-existing S4: M-7. Folds 3bd8e8d / 1b12cf04: none new.

## Design concern (ungraded)
The per-kit "Saved to" state cannot know a later write replaced its file (M-6, s6-spec-r1-m2); a single "saved files" map keyed by path would make all three cases one rule.

C / I / M / N: 0 / 1 / 9 / 3
