**⚠ 4 Important: 3 in the author's STOP recommendations (STOP-6, STOP-7, STOP-11) and 1 red check on head 3dcad56 (ci/code-docs-check.sh rc=1, the author reported rc=0); each fixed by the appendix below; nothing needs Brian.**
architect saveload-spec-stops: 13 answered; 0 prior rulings changed

Architect pass on save/load v0 spec STOP-1..13. Spec: refugium-wallet `design/SPEC_gui_save_load_v0.md` @3dcad56
(worktree /scratch/cache/wt-rw-saveload-spec, branch spec/gui-save-load-v0, PR #80). "Walk" = coordinator
`journeys/walk-save-load-2026-11-07.md`; "arch" = coordinator `agent-reports/architect-gui-save-load-v0.md`.
Checked against code @3dcad56 and SPEC_ui/plan @origin/main 9edc220 (cites below). Rest of the spec not reviewed (r1 follows).

## Rulings

**STOP-1 (closing first): ACCEPT (a).** Phase 1 = close the Refugium window; phase 3 adds the in-app Close.
Why: walk L14-15 only requires closing; Create's state already lives "until you close Refugium"
(refugium-view create/texts.rs:290-291 RAIL_NOTE), so closing the window is today's only reset and costs the
same one action as an in-app Close; phase 1 stays basic (walk L75). T8's words go to the wording list.
Change: marker removed (spec L241, L342; appendix Edits 12, 25). Fold: appendix.

**STOP-2 (Save placement): ACCEPT (a).** Header, left of "Back to start". Why: StartFlowHeader is the one
element on both the create-setup and restore routes (mr-gui ui/shell.slint:339-340 create-setup, :351-352 restore), so
"same place" (walk L9) holds by construction. For r1/plan: the header is compact under 480 px (shell.slint:261)
and must still fit Save, the save line and (phase 3) Close at the 360 px minimum (shell.slint:284). Change: marker removed.

**STOP-3 (dialog form): ACCEPT (a).** PMD-4's in-app path-field modal, passwords in the same modal. Why:
PMD-4 is Brian's ruling (plan @origin/main L4384-4387 "Ruled (Brian 2026-10-19) ... No file-dialog crate is
added"), and walk L30-31 "never registers the file in OS recent documents" rules out native choosers that
record recent files. It meets walk L28-29 ("file dialog starting in the app-data folder; holder names the
file"). Not a Brian point: two of his rulings settle it. Change: markers removed (L153, L158, L192, L244).

**STOP-4 (empty password): REPLACED, (b) allowed.** Author recommended Save disabled on an empty field.
Why: walk L22-23 makes a weak or short password a WARNING "everywhere", never a refusal, "so testing goes
faster"; the empty password is the shortest one, and disabling Save refuses it. Correct either way (an empty-
password file opens with an empty password); (b) takes fewer steps in testing. Open must then accept an empty
password too, else that file could never be opened. Graded Minor (edge case of a walk ruling).
Text (spec §SL-4 item 3): "Save" is disabled only while "Save to" names no file, reason T4 "Name the file.";
added "An empty password is allowed: it is the shortest weak password, warned in phase 7 and never refused".
§SL-5: "Open" disabled only while "Open from" names no file, T9 "Name the file."; "An empty password is tried
like any other". New TRACE row sl1_empty_password. Fold: appendix Edits 9, 14, 36.

**STOP-5 (texts the walk does not give): RULED: stand as written, onto a wording-review list.** Why: Brian
2026-10-14 (memory wording-review-deferred): "auto approve all wordings and save all wording issues ... in a
master list". So no wording is chosen here; §SL-19 becomes "Wording review", listing every text and word the
walk does not give (now also T4/T9's new forms and the header "Close"), with FOLLOWUPS `saveload-wording-review`
(deferred-minor; SL-18 item 9) so the coordinator carries them to mnemonic-refugium `design/WORDING_REVIEW.md`
(an rw spec cannot write it). Check orders stand (Save: mismatch then exists is a tie on holder steps).
Change: all [STOP-5] marks removed; §SL-19 replaced. Fold: appendix.

**STOP-6 (autosave timing): REPLACED (Important).** The recommendation "within 2 seconds of the last
change" is a debounce: while changes keep coming less than 2 s apart (typing a key field), nothing is saved,
so a crash can lose minutes, not walk L56's "seconds". New text: every change "is in the file no later than 2
seconds after it is made, however often changes follow it (a change made while a save runs is written by the
next save)". Saves need no KDF (K1 held), so a 4 MiB write every 2 s is cheap. TRACE sl1_autosave updated
(continuous changes every 0.5 s for 10 s: no change out of the file for more than 2 s). Fold: Edits 11, 36.

**STOP-7 (second item into a file): REPLACED (Important).** Keep "Close keeps the file open", but the new
work joins the file by autosave from its first input, not at a first Save press. Why: with a file open the
close question asks only when "no file is open, or the open file's last save failed" (spec §SL-6, L277), so
under the recommendation a new Create typed after Close and never saved is lost at close with no question:
against walk L12-13 "please help me to not lose my work". Walk L10 and L34 ("later saves in the session do not
ask"; autosave after the first save "no further prompt") already cover saving into the open file. Also covers
Restore from phase 4. TRACE sl3_close_new_item updated. Fold: Edits 25, 37.

**STOP-8 (item names): ACCEPT (a).** Made from the work, never asked: no extra step (memory
minimize-user-work). Two drafts of one preset on one day share a name; rows still differ by step and "Last
saved", and Delete acts on its own row. Name forms go on the wording list. Change: marker removed.

**STOP-9 ("looks synced"): ACCEPT.** §SL-12's path-component list, path only. A false positive only warns
(walk L31 "warns"). The folder names go on the wording list. Change: markers removed.

**STOP-10 (backup exclusion): ACCEPT (a), filed.** v0 marks nothing. Why: an old copy of an encrypted file in
a backup is a secret-handling item, which never gates (operator ruling 2026-08-27) and is warned and filed
(memory offline-secret-conflicts-warn-proceed). Text: SL-E6 gains "v0 marks no save file for backup exclusion
(A5b, §SL-18 item 8)"; SL-18 item 8 and FOLLOWUPS `saveload-secret-hardening` gain the backup-exclusion item.
Fold: Edits 39, 42, 55.

**STOP-11 (Mint with a file open): REPLACED (Important).** Keep "the draft becomes a finished setup, saved at
once", but it also holds the kit notes (new kind 0x0009, home tier 2): exactly the text "Save as text file…"
writes, the panel's lines (refugium-view create/mod.rs:3536-3548 `save_text`). Only then does the card count
as saved for SPEC_ui §8.3's close question. Why: that question "counts only a save" (SPEC_ui @origin/main
L4915) of that text, and the recommendation stored only card strings and digest, so the holder could close
with the kit notes saved nowhere and no question. Walk L11 also says the finished setup holds "(card, plates,
seat checks)". Walk L62-63 (Save after Mint, "close warning stays armed" only on Not now) supports counting
the file as saved once it holds the same text. Phase 5's T24 Save stores the same contents. TRACE
sl5_draft_replaced updated; new row sl5_card_saved_in_file. SL-E11 updated. Fold: Edits 29, 30, 38, 41.
For r1: opening a Create-made finished setup fills Restore with card and digest only (§SL-10); whether it should
also fill plates from the kit notes is a phase-4/5 detail the plan can settle, not a STOP.

**STOP-12 (weak-password form): ACCEPT, a warning line, not a meter.** Why: Brian's word is "warn" (walk
L22-23); "weak-password meter" (L78) is the coordinator's scope paraphrase, not a quote (Brian's words at L75
are only "implement basic functionality first"). The line is the smaller build. Text: "(... blocks nothing), not
a meter, on Signet T26". Fold: Edit 33.

**STOP-13 (when Restore finishes): ACCEPT.** When step 6 reaches "Watching" (refugium-view restore/watch.rs:66,
:113 states `Watching`). It is Restore's last state (walk L67 "on finishing"). Change: marker removed.

## Gate changes
**I-4 (pre-existing, not a STOP): `bash ci/code-docs-check.sh` fails on head 3dcad56** (run in the worktree,
rc=1, "code-docs check: 2 failure(s)"): scripts/spec-saveload-gate.sh:132 reads `design`/`FOLLOWUPS.md`, a
docs file not on ci/run-decision.sh's CODE_DOCS (L93ff), and names the directory in quotes. The author's
report says rc=0; that claim is false. Fix (the repo's precedent, scripts/plan-gate-d24-e35-e31.sh:6-9, 43,
55): the gate takes the file from `FOLLOWUPS_FILE` and never names it; listing FOLLOWUPS in CODE_DOCS was
rejected (every FOLLOWUPS edit would then run full CI). The self-test now first requires the unplanted spec
to pass, else a failing base would make every plant look "caught". §SL-20 gives the command. Edits 49-54.
Invocation is now `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh [--self-test]`.

Check 5 now fails on any `STOP-<n>` left in the spec (the old check paired marks with §SL-19 entries, which no
longer exist); its self-test plant `stop-left` re-inserts a `[STOP-7]` mark. §SL-20's bullet says so. Owed by
the controller (coordinator repo, not this report): catalog row `scripts/catalog/refugium-wallet.tsv:43` says
"STOPs": make it "no STOP left", and its usage `FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/spec-saveload-gate.sh [SPEC] | --self-test`. Also: walk L21 still says autosave "proposed, Brian not yet answered" (L34
records his "Yes"; the author's Minor stands).

## Verification
Applied copy: design/agent-reports/arch-saveload-stops-final/ (full `git archive 3dcad56`, then this appendix).
- `apply-architect-appendix.py --dry-run <this report> <copy>`: "56 edits would apply, 0 prose", rc 0; real apply:
  "56 edits applied", rc 0. The three touched files `cmp`-equal my independently edited scratch copies.
- In the copy, `FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh` (rc 0):
```
cites 60, trace rows 39, errata 15, tests-that-change 6, stops left 0, build-impact slugs 9: 0 failures
```
- Same with `--self-test` (rc 0):
```
SELF-TEST cite-quote: caught (FAIL cite: coordinator/journeys/walk-save-load-2026-11-07.md:L30-L30 lacks "That file exists: open it now")
SELF-TEST cite-range: caught (FAIL cite: design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L4534-L4534 lacks "| A5 | A0, M0d |")
SELF-TEST cite-malformed: caught (FAIL cite: malformed cite near 'ata folder, the scan record's `config_dir()` (scan_record.rs:L616), followed by the p')
SELF-TEST trace-quote: caught (FAIL trace: sl1_wrap_k1 sentence not in spec: 'The password is never used as the body key.')
SELF-TEST trace-dup: caught (FAIL trace: duplicate rule id sl1_file_size_fixed)
SELF-TEST trace-phase: caught (FAIL trace: sl7_weak_password phase 6 does not match its id)
SELF-TEST erratum-rev: caught (FAIL erratum SL-E4: no cite at @origin/main)
SELF-TEST test-name: caught (FAIL test: no fn start_screen_lists_no_profile( in crates/mr-gui/tests/behaviour.rs)
SELF-TEST stop-left: caught (FAIL stop: STOP-7 is still in the spec (every STOP is ruled))
SELF-TEST followups: caught (FAIL followups: no '## saveload-crates-missing' in design/FOLLOWUPS.md)
SELF-TEST: every planted fault caught
```
- Without FOLLOWUPS_FILE the gate fails (rc 1, "followups: set FOLLOWUPS_FILE ...") and the self-test refuses
  (rc 1, "SELF-TEST: the unplanted spec fails, so no plant can show a catch").
- `bash ci/code-docs-check.sh`: it scans `git ls-files` of the enclosing repo, so inside the copy it scans the
  worktree (head 3dcad56: rc 1, the I-4 failure). Run in a `git init`-ed copy of the applied tree (rc 0):
```
code-docs check: ok (243 code files, 411 docs files, 26 listed as code)
```
- `grep -c 'STOP-[0-9]'` on the applied spec: 0.
Not covered: wording, layout and wisdom of any text (r1); the new TRACE rows' tests (not written); everything
the gate's own "does not check" list names; ci/run-decision-test.sh (no CI list changed).

## Appendix A: ordered edits

### Edit 1: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
`agent-reports/recon-gui-save-load.md`). Points neither source decides are STOPs (§SL-19):
each is written here as its recommendation, marked `[STOP-n]`, so the spec is complete and
a ruling replaces only the marked text. The gate is `scripts/spec-saveload-gate.sh` (§SL-20).
~~~~

New:
~~~~text
`agent-reports/recon-gui-save-load.md`). Points neither source decides were ruled by the
architect (`design/agent-reports/architect-saveload-spec-stops.md`); texts neither source
gives stand as written and are on the wording-review list (§SL-19). The gate is
`scripts/spec-saveload-gate.sh` (§SL-20).
~~~~

### Edit 2: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
[STOP-3]

**The starting folder.** Both dialogs' path fields start with the app-data folder, the
~~~~

New:
~~~~text

**The starting folder.** Both dialogs' path fields start with the app-data folder, the
~~~~

### Edit 3: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
start with the home directory and the separator. [STOP-3]
~~~~

New:
~~~~text
start with the home directory and the separator.
~~~~

### Edit 4: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
start", with a line under it (the save line) [STOP-2]. Its accessible name is "Save".
~~~~

New:
~~~~text
start", with a line under it (the save line). Its accessible name is "Save".
~~~~

### Edit 5: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
  only, not its folder) [STOP-5].
~~~~

New:
~~~~text
  only, not its folder).
~~~~

### Edit 6: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
**The first Save** (no open file). Pressing Save opens the Save dialog, a modal over the
screen [STOP-3]:
~~~~

New:
~~~~text
**The first Save** (no open file). Pressing Save opens the Save dialog, a modal over the
screen:
~~~~

### Edit 7: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
   value (SPEC_ui §10.1) [STOP-5].
~~~~

New:
~~~~text
   value (SPEC_ui §10.1).
~~~~

### Edit 8: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
   file, never funds: your plates restore every setup." [STOP-5] (SPEC_ui §10.3's
~~~~

New:
~~~~text
   file, never funds: your plates restore every setup." (SPEC_ui §10.3's
~~~~

### Edit 9: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
   (it is empty or ends with a separator) or either password field is empty [STOP-4]; its
   reason line then reads T4 "Name the file and type the password twice." [STOP-5].
~~~~

New:
~~~~text
   (it is empty or ends with a separator); its reason line then reads T4 "Name the file."
   An empty password is allowed: it is the shortest weak password, warned in phase 7 and
   never refused (walk step 2 (a), at coordinator/journeys/walk-save-load-2026-11-07.md:L22 "Weak or short password: WARNING everywhere").
~~~~

### Edit 10: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
Pressing the dialog's "Save" checks, in this order, and stops at the first that fails
[STOP-5]:
~~~~

New:
~~~~text
Pressing the dialog's "Save" checks, in this order, and stops at the first that fails:
~~~~

### Edit 11: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
draft holds", the step shown included) is saved within 2 seconds of the last change
[STOP-6], and pressing Save saves at once. A save runs off the UI event loop and never
~~~~

New:
~~~~text
draft holds", the step shown included) is in the file no later than 2 seconds after it is
made, however often changes follow it (a change made while a save runs is written by the
next save), and pressing Save saves at once. A save runs off the UI event loop and never
~~~~

### Edit 12: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
already has work open. Close Refugium first, then open the file in a new window."
[STOP-1] (walk step 1 (ii), at coordinator/journeys/walk-save-load-2026-11-07.md:L14-L15 "require me to close first!").
~~~~

New:
~~~~text
already has work open. Close Refugium first, then open the file in a new window."
(walk step 1 (ii), at coordinator/journeys/walk-save-load-2026-11-07.md:L14-L15 "require me to close first!").
~~~~

### Edit 13: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
**The Open dialog** [STOP-3], a modal: the field "Open from" (the path, starting as §SL-3
~~~~

New:
~~~~text
**The Open dialog**, a modal: the field "Open from" (the path, starting as §SL-3
~~~~

### Edit 14: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
and "Go back". "Open" is disabled while "Open from" names no file or "Password" is empty,
with the reason T9 "Name the file and type its password." [STOP-5]. There is one password
entry (at coordinator/journeys/walk-save-load-2026-11-07.md:L38 "one password entry").
~~~~

New:
~~~~text
and "Go back". "Open" is disabled while "Open from" names no file, with the reason T9
"Name the file." An empty password is tried like any other (§SL-4). There is one password
entry (at coordinator/journeys/walk-save-load-2026-11-07.md:L38 "one password entry").
~~~~

### Edit 15: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
Pressing "Open" checks, in this order [STOP-5]:
~~~~

New:
~~~~text
Pressing "Open" checks, in this order:
~~~~

### Edit 16: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
version of Refugium can open." [STOP-5], and the lock is released. The save line reads T2.
~~~~

New:
~~~~text
version of Refugium can open.", and the lock is released. The save line reads T2.
~~~~

### Edit 17: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
  Refugium? Your work in Create is not saved." [STOP-5] (walk step 1 (i), at
~~~~

New:
~~~~text
  Refugium? Your work in Create is not saved." (walk step 1 (i), at
~~~~

### Edit 18: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
  anywhere." [STOP-5]
~~~~

New:
~~~~text
  anywhere."
~~~~

### Edit 19: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
dialog is open, else as the save line (hint role, amber). [STOP-5]
~~~~

New:
~~~~text
dialog is open, else as the save line (hint role, amber).
~~~~

### Edit 20: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
  released, K1 zeroized); the next Save is a first save (§SL-4) [STOP-5].
~~~~

New:
~~~~text
  released, K1 zeroized); the next Save is a first save (§SL-4).
~~~~

### Edit 21: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
  T21 "Not saved: this work is too large for a save file." [STOP-5]
~~~~

New:
~~~~text
  T21 "Not saved: this work is too large for a save file."
~~~~

### Edit 22: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
folder [STOP-5], holding the path as one UTF-8 line, written as §SL-2 writes (`.tmp`,
~~~~

New:
~~~~text
folder, holding the path as one UTF-8 line, written as §SL-2 writes (`.tmp`,
~~~~

### Edit 23: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
<time>" in the computer's local time, `YYYY-MM-DD HH:MM` [STOP-5]. Each row has "Open"; a
~~~~

New:
~~~~text
<time>" in the computer's local time, `YYYY-MM-DD HH:MM`. Each row has "Open"; a
~~~~

### Edit 24: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
**Names** [STOP-8]. An item's name is made, never asked: a Create draft is named by its
~~~~

New:
~~~~text
**Names.** An item's name is made, never asked: a Create draft is named by its
~~~~

### Edit 25: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
**Close and new items** [STOP-1, STOP-7]. While a file is open the header shows "Close"
right of Save. "Close" writes any due save, ends the open item (Create, or in phase 4
Restore, returns to a fresh start) and returns to the start screen; the file stays open
and its key held. "Create a setup" then starts a new Create, whose first Save adds a new
item to the open file with no dialog and no password. "Open saved work" with a file open
and no open item shows that file's list without asking the password. From phase 3, T8
reads T8b "Close the work open in this window first (Close, beside Save)." [STOP-5]
~~~~

New:
~~~~text
**Close and new items.** While a file is open the header shows "Close" right of Save.
"Close" writes any due save, ends the open item (Create, or in phase 4 Restore, returns to
a fresh start) and returns to the start screen; the file stays open and its key held.
"Create a setup" (or, from phase 4, "Open a setup from its plates") then starts fresh
work, which from its first input is a new item of the open file, saved as §SL-4's
autosave saves, with no dialog, no password and no Save press (at coordinator/journeys/walk-save-load-2026-11-07.md:L34 "Autosave after the first save in a session, no further prompt").
"Open saved work" with a file open and no open item shows that file's list without asking
the password. From phase 3, T8 reads T8b "Close the work open in this window first
(Close, beside Save)."
~~~~

### Edit 26: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
counts Restore: T15 and T16 name "Restore" in place of "Create" when the unsaved work is
Restore's [STOP-5].
~~~~

New:
~~~~text
counts Restore: T15 and T16 name "Restore" in place of "Create" when the unsaved work is
Restore's.
~~~~

### Edit 27: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
coordinator/journeys/walk-save-load-2026-11-07.md:L67 "on finishing, replaced by the restored setup") [STOP-13]. Opening a finished setup fills
~~~~

New:
~~~~text
coordinator/journeys/walk-save-load-2026-11-07.md:L67 "on finishing, replaced by the restored setup"). Opening a finished setup fills
~~~~

### Edit 28: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
not a refusal) above Mint: T23 "Not saved yet: after Mint, Refugium offers to save this
setup." [STOP-5] (walk step 5, at coordinator/journeys/walk-save-load-2026-11-07.md:L61 "Mint with no file (never saved): WARNING, not refusal").
~~~~

New:
~~~~text
not a refusal) above Mint: T23 "Not saved yet: after Mint, Refugium offers to save this
setup." (walk step 5, at coordinator/journeys/walk-save-load-2026-11-07.md:L61 "Mint with no file (never saved): WARNING, not refusal").
~~~~

### Edit 29: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
"Save" is the first-save flow (§SL-4), saving a finished setup. "Not now" closes the
~~~~

New:
~~~~text
"Save" is the first-save flow (§SL-4), saving a finished setup that holds what the next
paragraph lists. "Not now" closes the
~~~~

### Edit 30: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
strings (kind 0x0004) and digest (0x0005), saved at once, with no question [STOP-11]. Later
Create changes in this window are not saved to it; the next Mint replaces its card. The
save line reads T2.

**The card's close question** [STOP-11]: a Minted card held in the open file counts as saved
for SPEC_ui §8.3's close question, as a text-file save does.
~~~~

New:
~~~~text
strings (kind 0x0004), its digest (0x0005) and its kit notes (kind 0x0009, home tier 2:
exactly the text "Save as text file…" writes, the panel's lines, at coordinator/journeys/walk-save-load-2026-11-07.md:L11 "(card, plates, seat checks)"),
saved at once, with no question. Later Create changes in this window are not saved to it;
the next Mint replaces its card, digest and kit notes. The save line reads T2.

**The card's close question.** A Minted card whose kit notes are held in the open file
counts as saved for SPEC_ui §8.3's close question, as a text-file save does: the file
holds the same text.
~~~~

### Edit 31: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
While the Save dialog's "Save to" path has a folder component that names a sync service
[STOP-9], the dialog shows under the field (amber, a warning that blocks nothing) T25 "This
~~~~

New:
~~~~text
While the Save dialog's "Save to" path has a folder component that names a sync service,
the dialog shows under the field (amber, a warning that blocks nothing) T25 "This
~~~~

### Edit 32: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
folder looks synced (<component>): a copy of the file may leave this computer." [STOP-5]
~~~~

New:
~~~~text
folder looks synced (<component>): a copy of the file may leave this computer."
~~~~

### Edit 33: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
that blocks nothing) [STOP-12] on Signet T26 "This password is weak. That is fine for
~~~~

New:
~~~~text
that blocks nothing), not a meter, on Signet T26 "This password is weak. That is fine for
~~~~

### Edit 34: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
testing on Signet; on mainnet, choose a stronger one." [STOP-5] and on mainnet T27 "This
~~~~

New:
~~~~text
testing on Signet; on mainnet, choose a stronger one." and on mainnet T27 "This
~~~~

### Edit 35: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
offline and without limit." [STOP-5] (walk step 2 (a), at coordinator/journeys/walk-save-load-2026-11-07.md:L22-L23 "Weak or short password: WARNING everywhere").
~~~~

New:
~~~~text
offline and without limit." (walk step 2 (a), at coordinator/journeys/walk-save-load-2026-11-07.md:L22-L23 "Weak or short password: WARNING everywhere").
~~~~

### Edit 36: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl1_autosave | is saved within 2 seconds of the last change | A change after the first save is in the file 2 s later with no prompt | 1 |
~~~~

New:
~~~~text
| sl1_autosave | is in the file no later than 2 seconds after it is made, however often changes follow it | A change after the first save is in the file 2 s later with no prompt; with a change every 0.5 s for 10 s, no change is out of the file for more than 2 s | 1 |
| sl1_empty_password | An empty password is allowed: it is the shortest weak password | Save with both password fields empty writes a file; Open with an empty password opens it | 1 |
~~~~

### Edit 37: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl3_close_new_item | whose first Save adds a new item to the open file with no dialog and no password | Close, Create a setup, Save: the file holds two items | 3 |
~~~~

New:
~~~~text
| sl3_close_new_item | which from its first input is a new item of the open file, saved as §SL-4's autosave saves, with no dialog, no password and no Save press | Close, Create a setup, choose a card: 2 s later the file holds two items, no prompt shown; closing asks no T15 | 3 |
~~~~

### Edit 38: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
| sl5_draft_replaced | The draft item becomes a finished setup | After Mint the item holds the card and digest, kind finished setup | 5 |
~~~~

New:
~~~~text
| sl5_draft_replaced | The draft item becomes a finished setup | After Mint the item holds the card, the digest and kit notes equal to the text-file save's text, kind finished setup | 5 |
| sl5_card_saved_in_file | counts as saved for SPEC_ui §8.3's close question, as a text-file save does | After a Mint with an open file, closing asks no card question | 5 |
~~~~

### Edit 39: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
- **SL-E6 (walk step 2, filenames).** SPEC_ui §10.3 (at design/SPEC_ui_refugium_wallet.md@origin/main:L5322-L5324 "It lives in a non-synced application-data folder, marked for exclusion from Time Machine and File History, with the exclusion checked at each start.") becomes "The save dialog starts in the application-data folder and the holder may choose another; a folder that looks synced is warned (§SL-12)" [STOP-10]. Why: the holder picks the folder (walk step 2), so the app cannot keep the file in one excluded folder.
~~~~

New:
~~~~text
- **SL-E6 (walk step 2, filenames).** SPEC_ui §10.3 (at design/SPEC_ui_refugium_wallet.md@origin/main:L5322-L5324 "It lives in a non-synced application-data folder, marked for exclusion from Time Machine and File History, with the exclusion checked at each start.") becomes "The save dialog starts in the application-data folder and the holder may choose another; a folder that looks synced is warned (§SL-12)"; v0 marks no save file for backup exclusion (A5b, §SL-18 item 8). Why: the holder picks the folder (walk step 2), so the app cannot keep the file in one excluded folder.
~~~~

### Edit 40: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
- **SL-E8 (walk step 2).** SPEC_ui §10.3's screen text (at design/SPEC_ui_refugium_wallet.md@origin/main:L5326 "The passphrase screen says") says "password", and v0's dialog shows T3 (§SL-4) [STOP-5]. Why: the walk's word is "password" throughout ("asks a new password twice").
~~~~

New:
~~~~text
- **SL-E8 (walk step 2).** SPEC_ui §10.3's screen text (at design/SPEC_ui_refugium_wallet.md@origin/main:L5326 "The passphrase screen says") says "password", and v0's dialog shows T3 (§SL-4). Why: the walk's word is "password" throughout ("asks a new password twice").
~~~~

### Edit 41: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
- **SL-E11 (walk step 1 (i)).** SPEC_ui §8.3's close question (at design/SPEC_ui_refugium_wallet.md@origin/main:L4915 "The close question counts only a save") also asks for unsaved Create work (T15, T16), and from phase 5 counts a card held in the open file as saved [STOP-11]. Why: Brian, "please help me to not lose my work".
~~~~

New:
~~~~text
- **SL-E11 (walk step 1 (i)).** SPEC_ui §8.3's close question (at design/SPEC_ui_refugium_wallet.md@origin/main:L4915 "The close question counts only a save") also asks for unsaved Create work (T15, T16), and from phase 5 counts a card whose kit notes are held in the open file as saved (§SL-11). Why: Brian, "please help me to not lose my work".
~~~~

### Edit 42: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
8. `saveload-secret-hardening` (deferred, A5b): the password fields move to the secret widget, K1 into the locked arena, and `last-save-path`'s disclosure that a save file exists is reconsidered; until then, warned and accepted (Brian's standing rule).
~~~~

New:
~~~~text
8. `saveload-secret-hardening` (deferred, A5b): the password fields move to the secret widget, K1 into the locked arena, save files are marked for backup exclusion (until then old copies of an encrypted save file may sit in backups), and `last-save-path`'s disclosure that a save file exists is reconsidered; until then, warned and accepted (Brian's standing rule).
9. `saveload-wording-review` (deferred-minor, wording review): §SL-19's texts and words go on mnemonic-refugium `design/WORDING_REVIEW.md` (auto-approved, Brian 2026-10-14).
~~~~

### Edit 43: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
## SL-19 STOPs

Each is written into the spec as its recommendation and marked; a ruling replaces only the
marked text.

- **STOP-1 (how the holder "closes first").** The walk requires closing before a second
  piece of work is opened but does not say what closing is. Options: (a) phase 1, close the
  Refugium window (as §12.1's "close Refugium and open it again"); phase 3 adds an in-app
  "Close" beside Save; (b) an in-app "Close" from phase 1. Recommend (a): phase 1 stays
  basic, and phase 3 needs "Close" anyway to add a second item to a file.
- **STOP-2 (where Save sits).** "Same place" on every screen. Options: (a) the header, left
  of "Back to start", with the save line under it; (b) the action bar. Recommend (a): the
  header is on every Create and Restore screen and the bar's buttons change per step.
- **STOP-3 (the dialog's form).** Options: (a) PMD-4's in-app path-field dialog, starting
  at the app-data folder with no name, the password fields in the same modal (one modal for
  Save, one for Open); (b) a native file dialog (a new crate, and some register recent
  documents). Recommend (a): PMD-4 stands, and it can never touch OS recent documents.
- **STOP-4 (empty password).** Options: (a) "Save" disabled while a password field is
  empty; (b) allowed, warned in phase 7. Recommend (a).
- **STOP-5 (texts the walk does not give).** T2, T3, T4, T5, T7, T8, T8b, T9, T10, T12,
  T14, T15, T16, T18, T19, T20, T21, T23, T25, T26, T27, the field labels ("Save to",
  "Password", "Password again", "Open from"), ", hidden", "Saving…", "Opening…", the
  list's kind words and date form, the settings file's name `last-save-path`, and the order
  of the Save and Open checks. Recommend each as written.
- **STOP-6 (autosave timing).** "Lose seconds": Recommend within 2 seconds of the last
  change, and at close.
- **STOP-7 (how a second item enters a file).** Recommend §SL-9's Close: the file stays
  open, a new Create's first Save adds an item with no password.
- **STOP-8 (item names).** The list and Delete's text show a name nobody gives. Options:
  (a) made from the work (§SL-9); (b) asked at an item's first save. Recommend (a): no
  extra step.
- **STOP-9 (what "looks synced" means).** Recommend §SL-12's list of folder names, read
  from the path only.
- **STOP-10 (backup exclusion).** SPEC_ui §10.3 marks the app-data folder for exclusion
  from Time Machine and File History; holder-named files may be anywhere. Options: (a) v0
  marks nothing (old copies of an encrypted file may be in backups); (b) v0 marks each
  save file it creates. Recommend (a), with the checks in A5b.
- **STOP-11 (Mint with a file open).** Recommend §SL-11: the draft becomes a finished setup
  holding the card and digest, later changes are not saved until the next Mint, and a card
  in the open file counts as saved for the card's close question (so "not saved anywhere"
  stays true).
- **STOP-12 (weak-password form).** The walk says WARNING; its SCOPE says "weak-password
  meter". Recommend a warning line, not a meter.
- **STOP-13 (when Restore finishes).** Recommend: when step 6 reaches "Watching".

~~~~

New:
~~~~text
## SL-19 Wording review

Every point neither source decided is ruled (`design/agent-reports/architect-saveload-spec-stops.md`).
The texts and words below are in neither source: they stand as written, auto-approved by
Brian's ruling of 2026-10-14 (wordings deferred), and go on the wording-review master list
(§SL-18 item 9):
- the texts T2, T3, T4, T5, T7, T8, T8b, T9, T10, T12, T14, T15, T16, T18, T19, T20, T21,
  T23, T25, T26 and T27, and T15's and T16's "Restore" forms (§SL-10);
- the field labels "Save to", "Password", "Password again" and "Open from", the spoken
  ", hidden", "Saving…" and "Opening…", the header button "Close" (§SL-9), and the order
  of the Save and Open checks;
- the list's kind words, its "Step <n>: <title>" and "Last saved <date> <time>" forms, and
  §SL-9's made names;
- the settings file's name `last-save-path` and §SL-12's sync-service folder names.

~~~~

### Edit 44: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
- every `[STOP-n]` mark has its §SL-19 entry and every entry is marked in the text;
~~~~

New:
~~~~text
- no `STOP-<n>` mark remains (every STOP is ruled; §SL-19);
~~~~

### Edit 45: scripts/spec-saveload-gate.sh

Old:
~~~~text
#   5. every `STOP-<n>` named outside SL-19 has its SL-19 entry, and every entry
#      is named outside SL-19.
~~~~

New:
~~~~text
#   5. no `STOP-<n>` (n a number) remains anywhere in the spec: every STOP was
#      ruled (design/agent-reports/architect-saveload-spec-stops.md).
~~~~

### Edit 46: scripts/spec-saveload-gate.sh

Old:
~~~~text
# 5. STOPs
stops = section("SL-19 STOPs")
entries = set(re.findall(r"^- \*\*STOP-(\d+)\b", stops, re.M))
named = set(re.findall(r"STOP-(\d+)", text.replace(stops, "")))
for n in sorted(named - entries, key=int): errs.append(f"stop: STOP-{n} named but has no SL-19 entry")
for n in sorted(entries - named, key=int): errs.append(f"stop: STOP-{n} entry is never named in the text")
~~~~

New:
~~~~text
# 5. STOPs: every one is ruled, so none may remain
left = sorted(set(re.findall(r"STOP-(\d+)", text)), key=int)
for n in left: errs.append(f"stop: STOP-{n} is still in the spec (every STOP is ruled)")
~~~~

### Edit 47: scripts/spec-saveload-gate.sh

Old:
~~~~text
      f"stops {len(entries)}, build-impact slugs {len(slugs)}: {len(errs)} failures")
~~~~

New:
~~~~text
      f"stops left {len(left)}, build-impact slugs {len(slugs)}: {len(errs)} failures")
~~~~

### Edit 48: scripts/spec-saveload-gate.sh

Old:
~~~~text
  plant stop-entry 's.replace("- **STOP-6 (", "- **STOP-6x (", 1)'
~~~~

New:
~~~~text
  plant stop-left 's.replace("**Close and new items.**", "**Close and new items** [STOP-7].", 1)'
~~~~

### Edit 49: scripts/spec-saveload-gate.sh

Old:
~~~~text
#   6. every SL-18 slug has a `## <slug>` entry in design/FOLLOWUPS.md.
~~~~

New:
~~~~text
#   6. every SL-18 slug has a `## <slug>` entry in the follow-ups file
#      ($FOLLOWUPS_FILE; this script does not name it, so CI's code-docs list need not).
~~~~

### Edit 50: scripts/spec-saveload-gate.sh

Old:
~~~~text
# Env:   COORD_ROOT (default /scratch/code/shibboleth/refugium-coordinator/coordinator)
~~~~

New:
~~~~text
# Env:   FOLLOWUPS_FILE (required): the follow-ups file the spec's SL-20 names
#        COORD_ROOT (default /scratch/code/shibboleth/refugium-coordinator/coordinator)
~~~~

### Edit 51: scripts/spec-saveload-gate.sh

Old:
~~~~text
fu = open(os.path.join(root, "design", "FOLLOWUPS.md"), encoding="utf-8").read()
~~~~

New:
~~~~text
fu_path = os.environ.get("FOLLOWUPS_FILE", "")
if os.path.isfile(fu_path):
    fu = open(fu_path, encoding="utf-8").read()
else:
    fu = ""; errs.append(f"followups: set FOLLOWUPS_FILE to the follow-ups file (got {fu_path!r})")
~~~~

### Edit 52: scripts/spec-saveload-gate.sh

Old:
~~~~text
        errs.append(f"followups: no '## {s}' in design/FOLLOWUPS.md")
~~~~

New:
~~~~text
        errs.append(f"followups: no '## {s}' in {fu_path}")
~~~~

### Edit 53: scripts/spec-saveload-gate.sh

Old:
~~~~text
  tmp=$(mktemp -d); trap 'rm -r -- "$tmp"' EXIT
~~~~

New:
~~~~text
  tmp=$(mktemp -d); trap 'rm -r -- "$tmp"' EXIT
  # A plant counts as caught only if the unplanted spec passes.
  if ! check "$spec" >"$tmp/base.out" 2>&1; then
    cat "$tmp/base.out"; echo "SELF-TEST: the unplanted spec fails, so no plant can show a catch"; exit 1
  fi
~~~~

### Edit 54: design/SPEC_gui_save_load_v0.md

Old:
~~~~text
`scripts/spec-saveload-gate.sh` checks:
~~~~

New:
~~~~text
`FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh` (and with
`--self-test`, which first requires the unplanted spec to pass) checks:
~~~~

### Edit 55: design/FOLLOWUPS.md

Old:
~~~~text
- Owed: A5b: password fields move to the secret widget, K1 into the locked arena, and last-save-path's disclosure that a save file exists is reconsidered; until then warned and accepted (Brian's standing rule 2026-11-07).
~~~~

New:
~~~~text
- Owed: A5b: password fields move to the secret widget, K1 into the locked arena, save files are marked for backup exclusion (until then old copies of an encrypted save file may sit in backups), and last-save-path's disclosure that a save file exists is reconsidered; until then warned and accepted (Brian's standing rule 2026-11-07).
~~~~

### Edit 56: design/FOLLOWUPS.md (append at end of file)

~~~~text

## saveload-wording-review

- Tier: save/load v0 (mr-gui, plan A5a)
- Status: deferred-minor
- Owning phase: wording review (mnemonic-refugium `design/WORDING_REVIEW.md` master list)
- Source: design/SPEC_gui_save_load_v0.md §SL-18 item 9 and §SL-19
- Owed: the texts and words §SL-19 lists are auto-approved (Brian 2026-10-14, wordings deferred) and go on the master list for the dedicated wording review; the coordinator carries them across (an rw spec cannot write that file).
~~~~

## Essential files
- refugium-wallet design/SPEC_gui_save_load_v0.md (after this appendix): §SL-4 to §SL-6, §SL-9, §SL-11, §SL-14, §SL-19
- refugium-wallet scripts/spec-saveload-gate.sh:17-18, 123-128, 140, 164 (lines @3dcad56)
- coordinator journeys/walk-save-load-2026-11-07.md:9-23, 34, 56-63, 75-78
- refugium-wallet crates/refugium-view/src/create/mod.rs:3536-3548; crates/mr-gui/ui/shell.slint:256-284, 339-352
- refugium-wallet design/SPEC_ui_refugium_wallet.md@origin/main:4913-4917

Counts: 13 STOPs answered (8 accepted, 5 replaced: STOP-4, -5, -6, -7, -11); 0 Critical, 4 Important (STOP-6, STOP-7, STOP-11 recommendations; code-docs-check red on head), 1 Minor (STOP-4); 0 need Brian; 0 prior rulings changed; appendix 56 edits.
