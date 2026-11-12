# Fold of review r1 into FIX_xr_create_entry_shapes (rw fix/xr-create-entry-shapes)

Head after the fold commit: 3a29357 (the report is committed on top of it; its sha is in the return message).
Base of the stream 569889ab; main not merged. origin/main a61cf9b2 before and after (unchanged).
Files changed: `design/FIX_xr_create_entry_shapes.md`, `scripts/xr-create-entry-fix-gate.sh`. No production file on the branch.
Logs: /scratch/cache/fold-xr-create-entry-r1/ (gate-all1 = first full run; gate-all2 = the run on the committed files).

## STOP / questions for the coordinator (decided by me; confirm or rename)

1. Names I had to pick (the brief decides none): the M-2 row `xr_s7_bmo_first_word_ticks_survive_a_preset_visit`; the new private field `bmo_first_words`; the FOLLOWUPS heading `xr-create-entry-r1-m5` and its Tier line ("review r1 of FIX_xr_create_entry_shapes (Minor, test gap, unfixed)"); the gate plant names PN1, PN2, PN3, PM2 and the helper `xr_s7_ticked`. Each is one `sed` away from a rename.
2. M-2 row is not RED on the base. The base keeps Build my own's ticks (shared `seats`), so the row passes on the red tree; it is RED on the FIX's previous tree (plant PM2 = the previous D-a). The gate's red stage therefore checks that it PASSES there, and section 7 says so. Your ruling said "RED on the FIX's current fixed tree": that is PM2.
3. M-3 direct-preset-change assertion: I chose `owner-heir` from the 2of3-heir set-up and the value `seat_letter(0) == Some('B')`. I ran the same lines on the base tree (base + row blocks, fresh target): they pass there (`direct: seat 0 Some('B')`), so the assertion pins the base's behaviour and only PN2 breaks it.
4. Pre-existing defect fixed in the gate script header: `ci/code-docs-check.sh` fails on this checkout at the author's head, because line 2 of the gate script named `design/FIX_xr_create_entry_shapes.md` and the script is tracked (the author's run predates tracking). I reworded line 2 to not name the file (comment only). Listing the file in CODE_DOCS would have needed `ci/` and `.github/` edits.
5. Hunk headers of the changed D-a block (`@@ -a,b +c,d @@`) were not recounted by hand; the gate applies with `git apply --recount`, as before.
6. Cargo hazard met: sharing one `CARGO_TARGET_DIR` between my scratch trees gave stale test binaries (the red stage "passed" every row). Not used for any result below; the two gate runs use a target under their own OUT.

## Rulings

1. I-1 applied. `text_check` takes the spec file as third argument and the four python lines; FIX section 10 sentence replaced with the reviewer's new one; section 7's text-check paragraph says the same; the script header's "does NOT cover" gains "the spec file before S2 is applied to it". Text check on the three spec copies (the gate's own python, extracted from the script; `/scratch/cache/fold-xr-create-entry-r1/text-check-three.txt`):
   - spec at head (no S2): rc=0 `(spec file: S2 not yet applied )`
   - spec-good (S2 applied as written): rc=0 `(spec file: S2 present )`
   - spec-bad ("Free space there"): rc=1 `design/SPEC_w14s2_s4_create.md quotes {...Free space there...} != constant {...Free some space there...}`
   The three spec copies are the review's (`tc/`); the gate itself has no stage that feeds it copies (it reads the checkout's spec, which has no S2 yet: "S2 not yet applied" in the gate run).
2. M-1 applied: the S1 delta block and its coverage-map row carry the reviewer's sentence. No other quote of the old sentence stood in the document or gate.
3. M-2 applied. New field `bmo_first_words: Option<BTreeSet<char>>` (not in the draft: `bmo_first_words: _` in `to_draft`'s destructure; a draft file is unchanged). `choose_preset`, leaving Build my own, takes the ticks into it; `choose_build_my_own` gives them back when it holds some (before `step1_changed`, so `changed` still drops a tick whose letter fills no seat). Section 2 has the one sentence, 4.1 the description, 5.1 the row, section 8 the coverage line. Row GREEN on the proof tree; with PM2:
   `thread 'xr_s7_bmo_first_word_ticks_survive_a_preset_visit' panicked at crates/refugium-view/tests/create_menu.rs:612:5: assertion left == right failed: Build my own's first-word ticks were not given back / left: [] / right: ['B', 'P']`
   Observation, not changed: with no stash, Build my own after a preset still starts with the Preset's ticks kept by letter (the clone in `preset_kept`'s line); that is the FIX's existing behaviour.
4. M-3 applied (each RED under its plant in the gate run, GREEN without; gate-all2/pn1.txt, pn2.txt, pn3.txt):
   - PN1 (delete `self.first_words = ticks;`): `xr_s7_entry_round_trip_keeps_seat_choices` panicked at create_menu.rs:585:5: `assertion left == right failed: the first-word tick was not given back` / `left: []` / `right: ['F']`
   - PN2 (`if self.entry == Entry::BuildMyOwn {` in choose_preset made `if true {`): same row at create_menu.rs:594:5: `a direct change to another preset emptied the seat choices` / `left: None` / `right: Some('B')`
   - PN3 (delete `self.path_text = None;`): `xr_s10_red_shapes_unwritable_path_line` at create_menu.rs:7136:5: `the path line call text stayed after a step change: Waiting("Refugium could not write its working file in this computer's temporary folder, ...")`
5. M-4 applied: the `" 1 passed;"` assertion after the status assertion in `in_child_without_temp_dir` (two rows) and in the B2 row (`{NAME}`). Gate stage: with the two name strings misspelt, `ok   B: the mint row, name misspelt: fails (xr_s10_red_shapes_unwritable_minX: the child ran no test)`, `ok   B2: the file row, name misspelt: fails (the child ran no test)`, `ok   misspelt names: 2 failed`.
6. M-5 applied: one `deferred-minor` entry (heading `xr-create-entry-r1-m5`, Owning phase `rw minors batch`, Source the review's M-5) in section 10, and section 10's "adds none" now says it adds that one.
7. N-1 applied (order D-a, D-a2, D-b, D-b2, R-a, R-b). N-3 applied (one sentence in 4.3). N-2 not done (at landing).

## Gate and counts (gate-all2.log; `FIX=design/FIX_xr_create_entry_shapes.md nix develop .# -c bash scripts/xr-create-entry-fix-gate.sh all`)

- red: the seven rows fail for their stated reasons; `ok   RED tree: xr_s7_bmo_first_word_ticks_survive_a_preset_visit (the base keeps Build my own's ticks): 1 passed`
- proof: `ok   GREEN the eight rows: 8 passed`; `ok   B text: one text: ... (spec file: S2 not yet applied )`; plants PA1, PN1, PN2, PM2, PA2, PA2O, PA2R, PBP, PN3, PBM, PB2 each `fails`; `ok   misspelt names: 2 failed`; every `ci:` step ok; `1057 tests run: 1057 passed (5 slow), 16 skipped` (whole workspace, so refugium-view and mr-gui included; `-p mr-gui --features sitting`: `331 tests run: 331 passed (3 slow), 15 skipped`); `ok   code-docs-check on this checkout`
- `RESULT: 0 failure(s)`, 58 `ok`, 0 `FAIL` lines.
- Counts re-taken by command: blocks 6 (`ls blocks | wc -l`); rows added 8 (`grep -c '^+#\[test\]'` over the blocks: 5 + 3); plants in the gate 11 (`grep -c '^P[ABNM][0-9A-Z]*='`); slow counts vary between runs (10 in gate-all1, 5 in gate-all2); the document carries gate-all2's.

## Not run

- The self-test mode (`... self-test`) was not run again: the fold changed no line it uses. It is still stated in section 9 as before.
- xvfb, windows, regtest and G-13 CI jobs (CI on the head), as the gate header says.
- No refugium-view-only or mr-gui-only nextest beyond the gate's workspace and sitting runs.

0 Critical / 0 Important (fold report: 6 coordinator questions above) 

## scoped re-review fold

Fold of the scoped re-review's I-1 (gate text check joins wrapped lines; fails closed on an unquoted S2 sentence; FIX section 7 says to rerun `proof` after S1 and S2) and of its Minors and Nits (FIX section 10: `two entries`, new entry `xr-create-entry-fold-scoped-minors`). Source: refugium-coordinator `coordinator/agent-reports/review-fix-xr-create-entry-fold-scoped.md`. Only `scripts/xr-create-entry-fix-gate.sh` and `design/FIX_xr_create_entry_shapes.md` changed in the fold commit.

- Fold commit: 729d20c76cf9f6e382d13d91d0c4a5b9a56162b5 (on `fix/xr-create-entry-shapes`, pushed; previous head 5d59d65f).
- `FIX=design/FIX_xr_create_entry_shapes.md ... all`: `RESULT: 0 failure(s)`
- `... self-test`: `FAIL B2 (broken row): the half-written file kept` then `RESULT: 1 failure(s)` (the expected result)
- `ci/code-docs-check.sh`: `code-docs check: ok (267 code files, 584 docs files, 26 listed as code)`
- Gate text check line (`all`): `ok   B text: one text: Refugium could not write its working file in this computer's temporary folder, so mr was not asked and nothing was minted. Free some space there, or make it writable, then try again. (spec file: S2 not yet applied )`
