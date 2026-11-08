**⚠** r1: 0C/5I/4M/3N

# Review r1: W14S2 S6 spec (backup kits), rw spec/w14s2-s6 @ 3bd8e8d3

Reviewer: independent adversarial, round 1 of 3. Scope: `git diff 8b0d8d16..3bd8e8d` excluding
design/agent-reports/. Tags: [author] = 9d78155 (Opus implementer, medium); [fold 3bd8e8d] =
architect appendix (Opus), script-applied by the controller. Round 1, so no finding comes from a
previous round's fix commit.

Machine runs made for this review (all from scratch copies, never the worktree):
- `scripts/s6-spec-gate.sh` on the head: rc 0, "cites 13, texts 8, W 10, mr rows 8, mr subcommands 4, failures 0" (matches the controller).
- `bash ci/code-docs-check.sh` on the head: **rc 1** (I-1). On base 8b0d8d16: ok.
- `bash ci/run-decision-test.sh` on the head: 80 passed, 0 failed.
- M01 re-run at a later tip (324,850 / 1791075704): same set id and digest; stdout differs in 7 lines, the kit lines only in the re-mint line's `--height`/`--time` (S6-6's claim holds).
- Probe rows (mr 0.1.0-alpha.1 93643997): P1 Carol Heir+Executor keeping Bob's heir card (exit 0; kits `heir2 (heir)` sealed with mk1 seats @0,@1 and `heir2 (helper)` with seats @0,@1,@2; Bob's `card: none (… with executor heir2)`); P2 two heirs each the other's executor (exit 0); P3 Co-signer+Heir with one seed on a 2-of-2 (exit 0, two kits).

## Findings

### I-1 [author] The PR's own CI fails: `ci/code-docs-check.sh` rejects scripts/s6-spec-gate.sh:255

- Location: scripts/s6-spec-gate.sh:255, the message `": no such subcommand on mr master (design-only command: a STOP)"`.
- Failure: the policy job (`.github/workflows/ci.yml:371`, `run: bash ci/code-docs-check.sh`) runs on this PR (it adds a script, so the run decision is `run`; a PR "opened" always runs). Run on the head it prints
  `FAIL scripts/s6-spec-gate.sh:255 names the docs directory design: name each file it reads instead, and list it` / `code-docs check: 1 failure(s)` (rc 1). In a .sh file the check strips quotes and takes any bare `design` token (its grep `[./]*design(/…)*`) as the docs directory; "design-only" matches. Base 8b0d8d16 passes. The gate's own run (rc 0) and its self-test cannot see this; the lesson "run ci/code-docs-check.sh before landing any spec/plan PR that adds a gate" was not applied.
- Fix (exact): in scripts/s6-spec-gate.sh:255 replace `(design-only command: a STOP)` with `(a command not yet built: a STOP)`. Run on a git-archive copy of the head with that one edit: `bash ci/code-docs-check.sh` -> `code-docs check: ok (241 code files, 403 docs files, 26 listed as code)`; `scripts/s6-spec-gate.sh` -> rc 0, "cites 13, texts 8, W 10, mr rows 8, mr subcommands 4, failures 0"; `--self-test` -> rc 0, 15 caught.

### I-2 [author] K2's two-kit titles leave the no-card line pointing at a kit title that no card has

- Location: §S6-3 (design/SPEC_w14s2_s6_kits.md L106-130); the line it leaves unchanged is SPEC_ui §8.3 "in a kit that holds no card, the line … \"The card and this heir's key plates are in <the Executor row's title>'s kit.\"" (rw 8b0d8d16 SPEC_ui L5070-5072; code `NO_CARD_LINE`, crates/refugium-view/src/create/texts.rs:618-619).
- Failure: S4-3 lets a person tick Heir and Executor, and offers "Executor: <row title>" on another Heir row. Carol (Heir and Executor) keeping Bob's heir card is accepted by mr (probe row below, exit 0). mr gives Carol two kits: `kit heir2 (heir):` (sealed, mk1 seats @0, @1) and `kit heir2 (helper):` (mk1 seats @0, @1, @2), and Bob's kit `card: none (the card and the mk1 plates are with executor heir2)`. After S6 the page shows "Carol's kit (Heir)" and "Carol's kit (Executor)", yet Bob's card still reads "The card and this heir's key plates are in Carol's kit." No card has that title. Read literally, Bob's line can send him to the sealed Heir kit, which lacks the @2 key plate (only the Executor kit holds every seat's plate). S6 does not decide this case, so a builder must choose. This is a wrong pointer on a kit card, not a refusal.
- Fix (exact), append to §S6-3 after "…and S4-3 offers none.":
  "The no-card line (SPEC_ui §8.3, \"The card and this heir's key plates are in <the Executor row's title>'s kit.\") names the Executor's kit by its card title: when the person of the token in mr's `card: none (… with executor <token>)` line has more than one kit, it reads \"The card and this heir's key plates are in <the Executor row's title>'s kit (Executor).\"; otherwise it is today's line. With row S6-M09: \"The card and this heir's key plates are in Carol's kit (Executor).\""
  Add this row to §S6-9 (it passes the gate's mr-row reader as written: `ok   row S6-M09`):
  ```
  ```mr-row S6-M09 Carol, Heir and Executor, keeps Bob's heir card: two kits, the card with her Executor kit
  seats bacon slice gas
  role creator=creator:B
  role heir1=heir:M
  role heir2=heir:G
  role heir2=helper
  heir-card heir1=executor:heir2
  heir-card heir2=sealed
  shape
  template wsh(or_i(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),and_v(v:pkh(@2),older(26280)))))
  slots none
  name Vault
  exit 0
  out kit heir1 (heir):
  out card: none (the card and the mk1 plates are with executor heir2)
  out kit heir2 (heir):
  out kit heir2 (helper):
  out mk1 plates: seats @0, @1, @2
  ```
  ```
  and append to the s6_two_kit_titles test row: "; with row S6-M09's setup, Carol's cards are \"Carol's kit (Heir)\" and \"Carol's kit (Executor)\" and Bob's no-card line reads \"The card and this heir's key plates are in Carol's kit (Executor).\"". The words are K2's own form; if the coordinator treats them as new wording, add them to S6-W list as PROVISIONAL.

### I-3 [author] A per-kit save's effect on the whole-file "Saved to <path>." lines is undecided (a false saved state is one natural build)

- Location: §S6-6 "**A per-kit save does not save the card.**" (L240-242) and the s6_kit_save_writes_notes row (§S6-11).
- Failure: the paragraph keeps the to-do line, the close question and the whole-file label unchanged, but it does not mention the whole-file "Saved to <path>." lines (step 5 under "Keep a copy", and step 6 item 7, "after a save"). Today one field holds that path: `save()` sets `m.saved = true` and `m.saved_path` together (crates/refugium-view/src/create/mod.rs:3609-3612 at 8b0d8d16), and `saved_to()` draws the page line from `saved_path`. A builder who reuses that path for the per-kit write, keeping `saved` false as the spec asks, still updates `saved_path`. Step 6 would then read "Save as text file…" with "Saved to /home/u/kit-notes-<id>-creator.txt." under it, which says the whole file was saved to a file that holds one kit. The test row checks the label, the to-do and the close question, so it cannot catch this.
- Fix (exact): in §S6-6, replace "so a per-kit save leaves the to-do \"Save the card and its kit notes…\", the close question and the whole-file Save's label as they were." with "so a per-kit save leaves the to-do \"Save the card and its kit notes…\", the close question, the whole-file Save's label and the whole-file \"Saved to <path>.\" lines (step 5's under \"Keep a copy\" and step 6's last line) as they were; a kit's \"Saved to <path>.\" shows only on its own card." In the s6_kit_save_writes_notes row, replace "the to-do save line, the close question and the whole-file label are unchanged" with "the to-do save line, the close question, the whole-file label and `saved_to()` (step 5's and step 6's whole-file \"Saved to\" line) are unchanged".

### I-4 [author; kept by fold 3bd8e8d STOP-4 (b), (e)] The per-kit Save's row leaves two layout points undecided: where "Saved to <path>." stands when the notes are open, and where the disabled reason shows

- Location: §S6-6, "the card shows \"Saved to <path>.\" under its buttons" (L223-224) and "while a consent the card was minted under is unticked, it is disabled with the same reason" (L226-228).
- Failure (a): SPEC_ui §4.1.1 puts a disclosure's content "under it" (rw 8b0d8d16 SPEC_ui L1428). With "Hide this kit's notes" open, two things stand under the button row: the notes block (often over 60 lines; M01's creator kit runs from stdout L73 to L143) and the new "Saved to" line. The spec does not order them. One build shows the line right under the buttons. Another puts it after the notes, where the holder must scroll to see that the save worked.
- Failure (b): today's "Keep a copy" shows a disabled Save's reason as a visible line under its buttons (`if CreateBridge.save-reason != "": Muted {…}`, crates/mr-gui/ui/round/create.slint:1820 at 8b0d8d16), while the bar shows its reason beside the primary. For the per-kit button, "disabled with the same reason" leaves open whether each card shows a visible reason line (four identical lines on the example), or the reason is only the button's accessible description. The gate does not check layout and no PROVISIONAL marker covers either point, so a builder must choose.
- Fix (exact; (b) is a product point, so the coordinator confirms the recommended choice): replace "and the card shows \"Saved to <path>.\" under its buttons" with "and the card shows \"Saved to <path>.\" directly under its buttons row, above the kit's notes when they are open (for a plain \"Kit\" card, directly under its button)". Replace "it is disabled with the same reason and keeps its label" with "it is disabled and keeps its label; its reason is the button's accessible description, and the card shows no reason line (step 6's bar shows the same reason beside the disabled whole-file Save)". Add to s6_kit_save_writes_notes: "with the notes open, the card's \"Saved to\" line stands between the buttons row and the notes block; while a consent waits, the card holds no reason line and the button's description is the whole-file reason".

### I-5 [author] s6_sealing_follows_heir cannot be RED, yet §S6-11 says every new test is RED before its build step

- Location: §S6-11 "Each is RED before its build step:" and the row s6_sealing_follows_heir.
- Failure: K4 changes no behaviour. An untouched Heir row is already `HeirCard::Sealed` and sends `sealed` (crates/refugium-view/src/create/menu/people.rs:70, derive.rs:258 at 8b0d8d16), and `KitCard.sealed` follows mr's sealed line (kits.rs:47). Every assertion in the row passes on base. A builder who follows "seen to fail, then GREEN" cannot make it fail without planting a fault, so they must choose: STOP, plant a mutant, or skip the RED step.
- Fix (exact): replace "Each is RED before its build step:" with "Each is RED before its build step, except s6_sealing_follows_heir: it pins K4's no-change ruling, passes on base, and is written GREEN as a regression row (its TRACE row says so):".

## Minor

- M-1 [author] §S6-9's refusal table claims to list the kit request's refusals, but it omits ones that are pre-empted elsewhere: mr's heir spends-today (row S4-M11, pre-empted by S4-6 item 7), and the role-letter refusals (a helper with letters, a role with no letters, a listed letter no seat uses, an unlisted seat; pre-empted by S4-8/S5-3's derivation). The answer "None" still holds. Fix: add a row "an heir's seeds spend today | S4-M11 | S4-6 item 7", and a sentence "Role-letter refusals (`--role` grammar, letters) cannot arise: S4-8 and S5-3 derive every value."
- M-2 [author] If the holder edits a per-kit dialog's path to the whole file's saved path and confirms Replace, the whole-file label and "Saved to <path>." still say the whole file is saved there, but the file now holds one kit. This needs two unusual steps (edit the path, confirm Replace), and the replace question warns. Fix: under §S6-6, "a per-kit save that replaces the file at the whole-file \"Saved to\" path clears the whole-file saved state (label, to-do and close question return)", or accept it and record that.
- M-3 [author] §S6-14 counts S6-T6 ("Save this kit's notes") among "the PROVISIONAL words (S6-T5 to S6-T7: WORDING_REVIEW)". Those are Brian's words (walk K5), and §S6-6 marks only S6-W1/S6-W2 as provisional. Fix: "(S6-T5 and S6-T7: WORDING_REVIEW)".
- M-4 [author] §S6-12 item 5 says "add S6-W1 to S6-W4", but the spec defines only S6-W1 and S6-W2 (§S6-6). S6-W3 and S6-W4 exist only in FOLLOWUPS `s6-wording-review`, and its owning phase ("wording review") differs from item 5's "S6". Fix: name S6-W3 (the per-kit file names) and S6-W4 (no "…" on "Save this kit's notes") in §S6-6 beside S6-W1/W2, and make the owning phase the same in both places.

## Nit

- N-1 [fold 3bd8e8d] §S6-13 STOP-2 reads "…on every visit. The\n  Ruled (b)." (L528-529): Edit 17 replaced "draft keeps (a) until answered." but left "The" on the line before. Fix: "…on every visit. Ruled (b)."
- N-2 [author] s6_emergency_plate_line "with letters C and K picked at step 4" does not say which seed takes which letter (the output implies Alice's seed C, her emergency key K). Name them.
- N-3 [author] Every card's per-kit button has the same accessible name, as "Show this kit's notes" does today. It is told apart only by its groupbox's title. Note only.

## Checks run with no finding

- Case table, K2: one kit gives "<row title>'s kit"; two kits (co-signer+heir, heir+helper; S6-M01, probe P1) give "(<role>)" titles; a plain card gives "Kit"; the Creator never has two (S4-M14). K3: both seeds present -> line; no emergency key -> none; emergency key only (S6-M08, reachable: create_menu.rs:1822) -> none; plain card -> none. K4: Sealed (default) / Open / Executor; non-Heir -> never sealed (M04). K5: before save, after save, failed save, consent unticked, same-card Mint, other-card Mint, a change at steps 1-4 (S4-7 clears the card). Each cell is decided except I-3 and I-4.
- S6-6's same-card claim: re-run at a later tip, same set id 3ba462207e49ea3a and digest 76094108be493aa0; the kit lines differ only in `--height`/`--time` of the re-mint line.
- S4-9's two-role ownership rule covers the later lines `kit cosigner1 (co-signer), ms1 plate of seed M: …` (M01 stdout L335-338), so a two-kit person's per-kit file holds its engrave lines.
- Pins: 93643997 is an ancestor of e329ab29, and `git diff --stat 93643997 e329ab29 -- crates/` is empty. `mr child --help` has no `--parent` (S6-8 is right).
- Advice lens on K6: `mr procedure` runs as printed (P01). Every kit in M01 names a full `mr verify MR1_CARD --network signet --digest <d>` (creator, co-signer, and helper by re-mint or recovery line; the executor-mode heir by its `card digest` line). V01 passes.
- FOLLOWUPS: 6 entries, matching §S6-12 items 1-6. They use the file's "## slug" heading form, and K3's entry is verbatim from the walk notes. ci.yml has both filter lines and run-decision.sh CODE_DOCS has the spec; run-decision-test 80/80.
- Existing tests that change: the three named are the only Build my own asserts of "Plate plan"/"What each kit gets"/page_intro(6). The round_screens, create_round and wizard hits are on the preset entry or the wizard.

Not graded (design, outside S6): S4-6 gate item 7 ("a path with no lock that lets an Heir spend alone") refuses Bob (Co-signer seed M, Heir seed G) on a 1-of-2 Multisig, where mr accepts the request (probe P4, exit 0: the heir role holds only G). This is an S4/S5 over-refusal under S5-3's one seed per role.

## Lesson question

Which mr refusals can the GUI's printed requests reach that no S6 rule pre-empts? None that S6 adds. S6 changes no create request (`mr create` M01 to M08 and probes P1 to P3 were all accepted). The shared-letter refusal stays with S5 (settled). The `mr procedure` line runs as printed (P01), and the `mr verify` lines in each kit's notes pass (V01). Pre-empted refusals the §S6-9 table does not list are under M-1. 0 of these findings came from a previous fix commit (r1). One, N-1, came from the fold 3bd8e8d (the architect is Opus; it was applied by script).

C / I / M / N: 0 / 5 / 4 / 3
