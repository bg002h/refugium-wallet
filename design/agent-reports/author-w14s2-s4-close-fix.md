**⚠ 1 Important found (I-A: Build my own step 5 "Mint" called Save); now fixed inside this FIX as item 8 on coordinator routing. 0 Critical, 0 Important open.**

# Author report: FIX_w14s2_s4_close (S4 close build FIX document)

Brief: coordinator/briefs/s4-close-fix-author.md. Worktree /scratch/cache/fix-w14s2-s4-close, branch fix/w14s2-s4-close from origin/main ebe9f81f.
Rulings read: coordinator/agent-reports/architect-s4-close.md lines 1-110 (binding).

## Findings (appended as found)

### I-A (Important, rw main ebe9f81f, outside this FIX's scope): Build my own's step 5 "Mint" button does nothing
- crates/mr-gui/src/create_round.rs:1616-1620 sets `bar-primary-to` to -1 (Save) whenever `current_step() == 5`. That is Guided's numbering (step 5 = Save). In Build my own, step 5 is Check and mint (S4-9) and its bar primary is labelled "Mint" (refugium-view `action_bar`), so the button calls `open-save`, which returns at once (no save text yet).
- Seen, not inferred: a probe row in the scratch prototype (/scratch/cache/s4-close-proto, test `zz_probe_bmo_mint_button`, output /scratch/cache/s4-close-p5.txt) reached Build my own step 5 with Mint enabled. It printed `label="Mint" to=-1 enabled=true`. Pressing the only element labelled "Mint" made no Mint job (`jobs 1 -> 1 minted=false`). Calling the bridge's `mint` callback directly then minted (`jobs 2 minted=true`).
- Effect: a holder cannot mint a Build my own card from the screen. It fails closed (nothing is minted, and no wrong result is shown), but the entry's last step does not work. No mr-gui row presses Build my own's on-screen Mint: `s4p_mint_on_screen` only reads texts.
- Effect on this FIX: row (a) for choices15 calls `CreateBridge.mint` (the button's callback) and does not press the screen button, because the button cannot reach `start_mint`. That is still exactly the I-1 guard.
- The spec already decides the behaviour: SPEC_w14s2_s4_create.md:122-123 says "Step 5's Mint and step 6's Save act as today's steps 4 and 5." So Build my own's Save step is 6, not 5. The code breaks that sentence.
- Must-decide (routing, not mine): does the S4 close build take this fix as an eighth item, or does it get its own FIX? The brief says "Nothing else is in scope", so I left it out of the FIX document.

### M-A (must-decide, Minor): the c11 words are not yet on the WORDING_REVIEW master list
- Architect Q4 says the words "are auto-approved and are listed in WORDING_REVIEW (Brian 2026-10-14)". In fact they are not listed: `git show origin/master:design/WORDING_REVIEW.md | grep -n "Fewer keys\|spending path <j> of"` in mnemonic-refugium finds only W14S2-W36 (a different text).
- The list lives in mnemonic-refugium, outside this one rw PR. Adding the entries means choosing their IDs (the S4 plan used S4P-W1) and their section. Those are names, so I did not choose them.
- The FIX document (section 11) leaves the listing out and points here. Route: the coordinator adds the six spoken names (two path-row templates and four stepper names) to WORDING_REVIEW, or gives the job to someone.

### I-1 row on main: the RED is a compile error, so the deleted-:584 plant runs on the proof tree
- Both choices15 rows need `CreateHandle::set_clock`. On main they fail to compile with "no method named `set_clock` found", and that is their RED.
- The ruled RED for I-1 is "fails with :584 deleted". That can only run where the row compiles, which is main plus the FIX delta. There, :584 is the same `set_now` line in `start_mint` (it reads `ctl.clock.now()`, at :592).
- The gate's P584 plant deletes the `model.set_now(` line inside `fn start_mint`. The row then fails with "Mint made a job", and it passes with the line present.
- With :584 deleted, `refresh` (:1543) still sets the reason after the press. So only the made-jobs assertion catches the plant. The gate's self-test removes that assertion and shows the plant surviving (gate RED).

### Nits (code choices made on my own judgement; not product points)
- N-1: the spoken names are carried as new fields on the existing Slint structs `CrEdPart` (`fewer-spoken`, `more-spoken`) and `CrPathRow` (`edit-spoken`, `remove-spoken`), filled in Rust. These are not new types, flags or commands.
- N-2: the test names `s4c_mint_reads_the_clock`, `s4c_redraw_reads_the_clock`, `s4c_path_buttons_spoken` and `s4c_stepper_buttons_spoken`, the helpers `bmo_at_step5`, `MovedClock`, `init` and `stepper_names`, and the doc comment on `set_clock` are mine. No TRACE table names these rows: the S4 plan's row table is closed.
- N-3: the planted mutants are mine:
  - P584 and P1543 delete the line.
  - PM2 changes `today + 457` to `today - 457` in nb_refusal's `let lo` line.
  - PS26 deletes the `!` in `default_name`, the mutant the slug names.
- N-4: an empty refuge name gives "Edit spending path 1 of " (with a trailing space). This follows the spec's existing "Remove <refuge name>" (L249), which has the same form, and step 3's gate refuses an empty name before Mint.
- N-5: create_round.rs's third clock read, run_mint's argument at :619, goes through the seam, but no row reaches it. The gate header lists it under "does NOT cover".
- N-6: the coordinator script catalog (coordinator `scripts/catalog/refugium-wallet.tsv`) is in another repo. The S4 plan's gate scripts have no rows there either. A row for `scripts/s4-close-fix-gate.sh` is owed by the coordinator:
  - purpose: "Gate of the S4 close FIX document: extracts its diff blocks, runs every RED row against main and the proof tree with planted mutants, then full CI on the proof tree"
  - usage: `FIX=<doc> nix develop .# -c bash scripts/s4-close-fix-gate.sh red|proof|self-test|all`

## What was delivered
- `design/FIX_w14s2_s4_close.md` and `scripts/s4-close-fix-gate.sh`, in commit a7d72c91693d208209a20fd04dee21d879b8f491.
- The document's ten `diff fix-*` blocks were taken from a scratch prototype at /scratch/cache/s4-close-proto (main plus the FIX, built and tested there). No production code is on this branch.
- The blocks the gate extracted were compared byte for byte with the blocks in the committed document, and all 10 are identical.

## Gate results (run once each, to a file)
- `all`, log /scratch/cache/s4c-gate-all.log: `RESULT: 0 failure(s)`.
  - red: i1 and c15 fail with E0599 "no method named `set_clock`". The two c11 rows fail with 0 buttons named "Edit spending path 1 of Everyday" or "Fewer keys at first". m2 under PM2 fails with "the step 3 reason", and the m2 row passes on main without the plant. s26 under PS26 gives a TIMEOUT at 60 s. The m1 greps read 4/0 and the n1 greps 3/1.
  - proof: the rows and the changed tests pass. P584 fails with "Mint made a job", P1543 with "assertion failed: !b.get_mint_enabled()" and PM2 with "the step 3 reason". PS26 gives 2 failed fast, with no TIMEOUT. The m1 greps read 0/4 and the n1 greps 0/3.
  - full CI on the proof tree: every step ok. nextest ran 782 tests: 782 passed, 15 skipped. code-docs-check also passes on this checkout.
- `self-test`, log /scratch/cache/s4c-gate-self.log: `FAIL I-1 (broken row): start_mint's set_now deleted ...`, `RESULT: 1 failure(s)`, rc=1 (the expected RED).
- Not covered (also in the script header):
  - the xvfb, regtest, Windows and G-13 jobs;
  - run_mint's clock read (:619);
  - how the spoken names read to a screen-reader user (wording review);
  - layout;
  - I-A;
  - the FOLLOWUPS closure prose and the spec delta prose.

## Must-decides for the coordinator
1. I-A (above): route Build my own's step 5 Mint button fix, either into the close build as an eighth item or into its own FIX.
2. M-A (above): add the six c11 spoken names to mnemonic-refugium's WORDING_REVIEW master list. The IDs and section are to be chosen.
3. N-6 (above): the coordinator catalog row for `scripts/s4-close-fix-gate.sh`.

## Item 8 / routing (coordinator routing on the three must-decides)

- **I-A: now item 8, resolved in the FIX.** The spec decides it (SPEC_w14s2_s4_create.md:122-123). `refresh` (create_round.rs :1582 on main) now sets the bar primary to -1 (Save) on the mode's Save step: 6 when `m.entry()` is `Entry::BuildMyOwn`, 5 otherwise. The create.slint comment on `bar-primary-to` follows. FIX section 4.6 (D-i8) and 5.4 (R-i8).
- **New rows.** `s4c_bmo_step5_mint_button_mints` presses Build my own's on-screen bar "Mint" at step 5 and asserts a Mint job (main: `no job`, left 1, right 2, create_menu_behaviour.rs:983:5). `s4c_bmo_step6_save_opens_save` presses step 6's bar "Save as text file…" and asserts no job and the save dialog open (main: `Save made a job`, left 3, right 2, :1005:5). `s4c_guided_step5_primary_opens_save` (create_round_behaviour) asserts Guided step 5's primary still opens Save; its RED is the PG5 plant (`Save made a job`, :2992:5), since that file does not compile on main.
- **Row (a) switched.** With the fix the on-screen Mint reaches `start_mint`, so `s4c_mint_reads_the_clock` now presses the screen's "Mint"; the bridge call is gone from it. P584 still fails it at :2943:5 with `Mint made a job`.
- **Plants added.** PI8 (Save back on the literal step 5: both Build my own rows fail) and PG5 (literal step 6: the Guided row fails).
- **M-A: routed.** FOLLOWUPS entry `s4-close-c11-wording-review` (owning phase "S4 close build (landing)") added to FIX section 10, to be appended by the GREEN commit; mnemonic-refugium not edited. Section 11 points to it.
- **Catalog row (N-6):** the coordinator adds it.

### Nits from this round (own judgement, not product points)

- N-7: the step 6 row mints through `CreateBridge.mint`, not the step 5 button, so its RED on main is Save's own fault (with the step 5 button, it failed on main for the wrong reason, "not Minted").
- N-8: the self-test now deletes row (a)'s made-jobs assertion in the built tree and commits it, not in the R-c15 block: R-i8 has those lines as context and would not apply after the old block edit.
- N-9: the M-A entry lists the six names without assigning S4C-W1..W6 to each one; the coordinator numbers them at landing. Its Tier and Source fields are my wording.

### Gate results (this round, FIX head with item 8)

- `all` (OUT=/scratch/cache/s4c-gate-i8-all): `RESULT: 0 failure(s)`, exit 0. The three i8 REDs fail for their stated reasons. GREEN: 3 + 2 i8 rows pass. PI8, PG5, P584, P1543, PM2 and PS26 all fail as stated. Full CI on the proof tree: fmt, nextest (`785 tests run: 785 passed (1 slow), 15 skipped`), doc, clippy, clippy-windows, deny-self-test, codec-check (+ self-test), unwrap-deny, run-decision-test, code-docs-check (proof tree and checkout) all ok.
- `self-test` (OUT=/scratch/cache/s4c-gate-i8-self): `FAIL I-1 (broken row): start_mint's set_now deleted: …`, `RESULT: 1 failure(s)`, exit 1 (the expected RED).
- The proof tree's changed files are byte-identical to the verified prototype.

Counts: 0 Critical, 1 Important (I-A, fixed in this FIX as item 8), 1 Minor (M-A, routed to FOLLOWUPS), 9 Nits.
