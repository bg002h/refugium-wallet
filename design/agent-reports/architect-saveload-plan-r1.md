architect saveload-plan-r1: 6 answered; 1 prior rulings changed

# Architect: save/load v0 plan r1 Importants I-1..I-6 (head f473b3c, branch plan/saveload-v0)

Inputs read: review-plan-saveload-r1.md L9-L101; PLAN L35-L99, L122-L135, L240-L276, L470-L540, L700-L728; SPEC L30-L46,
L130-L133, L170-L235, L252-L316, L352-L365, L380-L398, L410-L436, L489-L541, L578-L606; FOLLOWUPS L3422-L3597; code cited below.
Changed prior ruling: my own plan-stops Q1 text for P1d step 4 (its load check makes the printed command fail as printed,
even on an idle machine, because the command's own release build raises the load; C-class, replaced in I-4).
One fold (Sonnet) applies everything below, then runs `FOLLOWUPS=design/FOLLOWUPS.md bash scripts/plan-saveload-gate.sh static`
and `bash scripts/spec-saveload-gate.sh` (and `--self-test`); both must pass.

## I-1 KdfParams::TEST in integration tests: ADOPT as written
Why: cfg(test) is not set on the library when `tests/` links it. Re-run here (scratch crate /scratch/cache/arch-sl-r1-feat,
edition 2024, a self dev-dependency with the feature): `cargo test --test save_file` gave `test t ... ok`, and a `main.rs`
naming `fc::K::TEST` failed `cargo build` with E0599, so the feature reaches tests and never the production binary (cargo 1.97
outside the repo pin; the behaviour is cargo's feature resolution). `required-features` would make the gate's
`--test save_file` refuse and a workspace run skip the binary (reviewer's run), a false PASS.
Change: PLAN L53, replace `the mr-gui tests enable the feature).` with:
`the mr-gui tests enable the feature). refugium-view enables it for its own tests with `[dev-dependencies] refugium-view = { path = ".", features = ["test-kdf"] }`, and mr-gui with `refugium-view = { workspace = true, features = ["test-kdf"] }` under `[dev-dependencies]`; never `required-features` on `save_file` (it makes `--test save_file` refuse and a workspace run skip it).`

## I-2 The draft's field table, counters and visibility: REPLACE D-5, amend D-6
Why: CreateModel has 34 fields (counted, mod.rs:507-560); nested structs keep private fields in other modules
(people.rs:12-31, plane.rs:24-28, seeds.rs:81-83, keys.rs:15-20), so `draft.rs` cannot destructure them. Three hazards a guess
would hit: (1) a counter reset on load reuses a live id (people.rs:63, plane.rs:64/210, mod.rs:1890), so `Path.people` names
the wrong person; (2) `key_ids` empty on load makes the first change clear every key field (mod.rs:703); (3) a new model with
generation 0 accepts a path or Mint result stamped 0 by the model it replaced (mod.rs:2800, :3006): a wrong result.
D-6's "roles ... map from role to letters" cannot hold a role-less row's letters (add_participant mod.rs:1889 gives role None,
toggle_kit_letter mod.rs:1994 allows it), so rows are encoded by their fields like everything else.
Change 1: PLAN L122-L127, replace the whole D-5 bullet with:
`- **D-5 Draft fields (spec: the plan fixes the schema).** Every field of \`CreateModel\` and of each nested input struct is saved (a draft key named by its Rust field name), derived on load, or not saved, as this table says; \`draft.rs\` destructures each without \`..\`, so a field added by a merge breaks the build, and the implementer classes it by the not-saved classes below (a field that fits none: STOP). Not-saved classes: Minted state; consent ticks; mr call results and refusals (rebuilt by running the calls again); notices a change raised; open editors and pickers; Show details; the clock and call-staleness counters.`
`  | Field | Draft |`
`  |---|---|`
`  | CreateModel: \`entry\`, \`level\`, \`preset\` (the preset's name; a name \`preset_entry\` does not know is T14), \`slot\`, \`rows\`, \`next_id\`, \`seats\`, \`sibling\`, \`first_words\`, \`people\`, \`plane\`, \`letters\`, \`keys\`, \`key_ids\` | saved |`
`  | CreateModel: \`current\` | saved as the top-level \`step\`; on load the step is set, then \`fall_back\` (mod.rs:732) opens the highest step below it the loaded inputs allow |`
`  | CreateModel: \`minted\`, \`mint_cleared\` | not saved (Minted state) |`
`  | CreateModel: \`consents\` | not saved (consent ticks) |`
`  | CreateModel: \`path\`, \`shown\`, \`refused\`, \`job_text\`, \`refusal_tip\`, \`named\`, \`latest_names_consent\` | not saved (mr call results and refusals) |`
`  | CreateModel: \`plane_notices\`, \`cleared\` | not saved (notices a change raised) |`
`  | CreateModel: \`picker\`, \`editor\` | not saved (open editors and pickers) |`
`  | CreateModel: \`open_details\` | not saved (Show details) |`
`  | CreateModel: \`now\`, \`mints_minted\` | not saved; kept from the model loaded into |`
`  | CreateModel: \`generation\`, \`path_generation\` | not saved; each moves by one on load |`
`  | \`Row\` (mod.rs): \`id\`, \`role\`, \`number\`, \`name\`, \`letters\`, \`heir_card\` | saved |`
`  | \`People\`: \`rows\`, \`next_id\`; \`Person\`: \`id\`, \`name\`, \`ticks\`, \`numbers\`, \`heir_card\` | saved |`
`  | \`Plane\`: \`refuges\`, \`next_id\`, \`next_path\`; \`Refuge\`: \`id\`, \`band\`, \`name\`, \`paths\`, \`classic\`; \`Path\`: every field | saved |`
`  | \`Letters\`: \`held\` | saved |`
`  | \`KeyField\`: \`text\` | saved (the \`keys\` array holds each seat's text, in seat order) |`
`  | \`KeyField\`: \`refusal\`, \`record\` | derived: load calls \`KeyField::edit(seat, text)\` (keys.rs:55) for each seat |`
`  | \`KeyField\`: \`cleared\` | not saved (notices a change raised) |`
`  Ids and counters: every id is saved as it is, and each \`next_*\` counter is saved; on load each counter becomes the larger of its saved value and one more than the highest loaded id of its kind (\`CreateModel.next_id\`: row ids; \`People.next_id\`: person ids; \`Plane.next_id\`: refuge ids; \`Plane.next_path\`: path ids of every refuge). Loading: \`from_draft\` loads into the existing model (\`&mut self\`), never a new one: it parses the whole draft first and, on any T14 outcome (D-6), leaves the model unchanged; otherwise it sets every saved field, sets each not-saved field to \`CreateModel::new()\`'s value except the four the table keeps or moves, and calls no change path (\`changed\`, \`sync_menu_seats\`), so no loaded key field is cleared. P1b widens to \`pub(in crate::create)\` the fields of \`People\` and \`Person\` (create/menu/people.rs), \`Plane\` (create/menu/plane.rs), \`Letters\` (create/menu/seeds.rs) and \`KeyField\` (create/keys.rs), and changes nothing else in those files. \`slp1_draft_fields_accounted\` asserts this table.`
Change 2: PLAN L131-L132, replace `roles are arrays of role names plus a map from role to` + `letters, so one schema fits before and after Preset's rows.` with:
`a struct is a JSON object of its fields by name (\`SeedId\` and \`Row\` included, as they are at P1b's base); \`HeirCard::Executor\` is \`{"executor": <row id or null>}\`; a letter is a one-character string; a tuple is an object of its parts (\`Letters.held\` and \`key_ids\`: \`{"seed": <SeedId>, "letter": ...}\`); \`ticks\` and \`numbers\` are arrays in \`Role::ALL\` order. If S5 (it changes \`SeedId\`, menu/seeds.rs) or Preset's G3 (it changes \`Row\`) lands after P1b, that build bumps \`schema\` and keeps reading schema 1; the coordinator's brief for it names \`create/draft.rs\` and this rule.`
Change 3: PLAN L36-L37, after `gains one \`mod draft;\` line;` insert ` P1b widens the fields of four create files to \`pub(in crate::create)\` (D-5);`. Rebase table, after the L74 row add:
`| \`refugium-view/src/create/{keys.rs,menu/people.rs,menu/plane.rs,menu/seeds.rs}\` | seeds.rs | people.rs | | P1b: field visibility only (D-5) | a conflict is a visibility word: keep the other side's fields and widen each |`
(S5 changes seeds.rs: `git diff --stat origin/main...HEAD` in /scratch/cache/build-w14s2-s5; S6's plan names menu/people.rs;
Preset's plan names none of the four.) P1b `Files:` (L210) gains `the field visibility of create/{keys.rs, menu/people.rs, menu/plane.rs, menu/seeds.rs}`.

## I-3 slp1_residual_writes_named across P2: AMEND
Why: the row is an in-process gui row, so the launcher's Sandbox (launcher.rs:18-41, a child process with HOME/XDG set) does not
apply, and SaveServices has no folder seam: config_dir comes from `ConfigEnv::from_process()` (child.rs:200-201), so P1c-P2 tests
would write `last-save-path` into the developer's real config folder. The fix gives the services the env (ConfigEnv is already
injectable, scan_record.rs:568-616). The CHANGE mechanism cannot carry it (checker L175-L189: CHANGE lines must equal SL-17's
existing tests), so the STOP rule names earlier rows a section lists.
Changes: PLAN L57, replace `(clock, \`FileOps\`, \`KdfParams\`, random source)` with `(clock, \`FileOps\`, \`KdfParams\`, random source, and the folder environment \`restore::scan_record::ConfigEnv\` from which SL-3's app-data folder and home directory come; production: \`ConfigEnv::from_process()\`)`.
PLAN L512 middle cell becomes: `A test root under CARGO_TARGET_TMPDIR holds the home and XDG config folders of the services' ConfigEnv; after a save into its home and an open, the files (not folders) under the root are exactly the save file and its .lock; no .tmp; from P2 also \`last-save-path\` in the app-data folder`.
PLAN L94 becomes: `- A test other than the group's rows, its CHANGE lines and the earlier rows its section lists under "Earlier rows it changes" fails at a GREEN.`
PLAN L254, replace `Rebase: none beyond P1.` with `Earlier rows it changes: \`slp1_residual_writes_named\` (its expected set gains \`last-save-path\`, SL-8).`

## I-4 The KDF benchmark on a shared host: REPLACE P1d step 4
Why: load read now 136.43/101.72 (`/proc/loadavg`, 24 cores). Worse than the review says: the printed command builds release
first, and that build alone lifts the 1-minute load far above 2.0, so a check at test start fails even on an idle machine. The
test therefore waits for the load to fall (from ~24 to 2 the 1-minute average needs about 2.5 min), sweeps the passes in one
run (one quiet window, not one per pass), and prints the KDF_FROZEN line the checker accepts (check.py:396). Only the coordinator
can empty the machine, so it runs the command; the implementer never does.
Change: PLAN L246, replace the whole step 4 with:
`4. \`slp1_kdf_benchmark\` (ignored test in \`tests/save_file.rs\`, Linux only). It waits until the first field of /proc/loadavg is below 2.0, reading it every 15 s for at most 20 minutes; if it never is, it fails printing \`load <x> stayed at or above 2.0 for 20 minutes: stop the other jobs on this machine (uptime shows the load), then run this command again\`. Then for passes 3, 4, ... with V0's 262,144 KiB and 1 lane it runs one warm-up unlock and five timed ones through the production unlock call, prints each in ms and their minimum, and stops at the first passes whose minimum is at least 1,000 ms; if 10 passes do not reach it, it fails printing \`no passes up to 10 reach 1,000 ms\` (STOP). It then fails if the first field of /proc/loadavg is 2.0 or more, printing \`load rose to <x> during the run: run this command again with no other job\`; else it prints \`KDF_FROZEN m_kib=262144 passes=<p> lanes=1 machine=<model name from /proc/cpuinfo>, Linux x86_64, release profile; min of 5 <ms> ms; load <before>/<after>\`. The P1d implementer writes and commits the test, never runs it, and ends its report with \`BENCH due <sha>\`. The controller then stops dispatching agent jobs, waits until none runs on the reference machine (SL-E16), runs in the P1d worktree \`cargo nextest run --locked --cargo-profile release -p refugium-view --test save_file --run-ignored only --no-capture slp1_kdf_benchmark\` (release, the shipped profile; the one run that uses it), appends the output to the P1d report, and resumes dispatch. A failure prints its next step; the controller follows it and runs the command again. The implementer (resumed, or a fresh one given that output) makes the freeze commit: the printed KDF_FROZEN line replaces \`KDF_FROZEN pending\` in this plan and the constants in \`format.rs\` take the same values; it is the last P1d commit. A change of the \`argon2\` version in Cargo.lock before v0 ships re-runs this step.`

## I-5 The eight parked spec folds: RULE THEM NOW (SL-E18) and adopt the STOP bullet
Why: a STOP before P1a delays phase 1, the priority; so I decide the eight here. Four get a cheap fix that needs no new text and
closes a lost-work or overwrite case (r1-m1 two-window create race, r2-m3 a save named `Last-Save-Path` later replaced by
SL-8's rename on a case-insensitive disk, r3-m1 a same-salt synced copy overwritten silently, r1-m8 an unmeetable bound).
Four stay as they are: each fails closed or loses nothing (r1-m2 T19, r1-m3 an empty lock file, r2-m5 T15 still asks) or is a
fix that would cost more than it saves (r2-m4: a `<name>.tmp` beside a name that does not exist is almost always this save's
own crash leftover). The reviewer's bullet stays as a guard for future parks.
Spec edits (all in this spec; one erratum):
- L132 after `Creation never replaces an existing file (§SL-4, T6)` insert `; another window cannot race it, since a first save holds \`<name>.lock\` from before its last check to after its rename (§SL-4)`.
- L211, after `begins \`scan-records.\`` insert ` (names compared without case; the path's folder and the app-data folder compared after resolving \`.\`, \`..\` and symbolic links where they exist; on Windows a name's trailing dots and spaces are dropped first)`.
- L216-L217, replace `takes the lock, runs` / `the key derivation and creates the file (§SL-2).` with `takes the lock (held by another window: T11 in the dialog's message line, nothing written), runs the key derivation, checks again that no file exists at the path (one does: T6, the lock released, nothing written) and creates the file (§SL-2).`
- L235, after `saves at once.` insert ` Where one save takes more than 1 second (a slow USB stick, a network folder), a change is instead in the file when the first save that starts after it ends.`
- L312, replace `or with another salt` with `with another salt, or with a slot 0 body nonce other than the one this window last read or wrote`.
- SL-15 after SL-E17: `- **SL-E18 (architect, plan r1 I-5).** §SL-2 "Creating", §SL-4's check 2, step 4 and autosave bound, and §SL-7 "Changed" (at design/SPEC_gui_save_load_v0.md@origin/main:L213 "begins \`scan-records.\`") gain: the lock held across the first save's re-check and rename, with T11 in the Save dialog; reserved names compared without case and after resolving the folder; the 2 s bound stated for saves under 1 s; and the slot 0 nonce in "Changed". Why: each closes a case where a file is overwritten or work lost, using texts the spec already has (FOLLOWUPS saveload-spec-r1-m1, r1-m8, r2-m3, r3-m1).` (Both @origin/main cites checked: L213 and L360.)
- SL-16 after L583: `| Architect plan r1 I-5, four parked minors | Yes: SL-E18 |` and `| Architect plan r1 I-5, r1-m2, r1-m3, r2-m4, r2-m5 | No spec text affected |`.
- SL-18 item 2 (L606), replace `the errata SL-E1 to SL-E17 ... (SL-E1 to SL-E13 and SL-E15 with phase 1, SL-E14 with phase 4).` with `the errata SL-E1 to SL-E19 are folded into the plan and SPEC_ui in the phase that makes each true (SL-E1 to SL-E13, SL-E15, SL-E16 and SL-E18 with phase 1, SL-E14 with phase 4, SL-E17 with phase 3, SL-E19 with phase 5; SL-E17 to SL-E19 edit only this spec).` (this also closes r1 M-1's spec half).
Plan edits: ERRATA block after L688: `ERRATA SL-E18 P1b`. STOP list after L98: `- A DISP line \`park architect: spec fold before <G>\` remains when G is due (STOP before RED).`
Row legs: L482 middle cell appends `; a file that appears at the path during the key derivation gives T6 and writes nothing; a \`<name>.lock\` held by another window gives T11 in the Save dialog`. L471 catches cell appends `; \`LAST-SAVE-PATH\` or a \`..\` path into the app-data folder accepted (SL-E18)`. L475 catches cell appends `; a same-salt copy with another slot 0 nonce overwritten (SL-E18)`. L505 catches cell appends `(the test's folder is on the local disk, SL-E18)`.
DISP lines (L717-L727) become:
`DISP saveload-spec-r1-m1 apply P1b the first save holds the lock across its re-check and rename; T11 in the Save dialog (SL-E18; row slp1_save_dialog_check_order)`
`DISP saveload-spec-r1-m2 park wording review (a remedy in T19 for a read-only folder; fails closed)`
`DISP saveload-spec-r1-m3 park after v0 (lock files are never deleted, SL-2; Open of scan-records fails closed with T13)`
`DISP saveload-spec-r1-m8 apply P1c the 2 s bound holds where a save takes under 1 s (SL-E18; row sl1_autosave)`
`DISP saveload-spec-r2-m3 apply P1b reserved names compared without case and after resolving the folder (SL-E18; row sl1_reserved_name_refused)`
`DISP saveload-spec-r2-m5 park wording review (the close-time failure text off screen; T15 still asks)`
`DISP saveload-spec-r3-m1 apply P1b "Changed" also compares slot 0's body nonce (SL-E18; row sl1_file_changed)`
and the r2-m4 DISP line is deleted. FOLLOWUPS: r2-m4 `- Status: closed` with `- Closed: architect-saveload-plan-r1 I-5: the plain create stays; a \`<name>.tmp\` beside a name with no file is this save's own crash leftover.`; r1-m2 and r2-m5 `- Owning phase: wording review (saveload-wording-review)`; r1-m3 `- Owning phase: after save/load v0`.

## I-6 The close question from P5: card-only question and T28 end with P5 (SL-E19)
Why: the reviewer's walk holds; I re-walked it against SPEC L292-L298, L359-L363, L388-L392, L423-L436 and D-17/D-18: no file means
Create has input (T16); a file means the Mint-time save puts the kit notes in it, and both closes write any due save before
ending anything, so a Minted card with a file open always counts as saved. So from P5 the window never asks today's text and
Close never asks T28. A branch no route reaches leaves surviving mutants, so the mutation gate goes red; P5 removes Close's T28
branch. T28 stays in P3 and P4 (the card is not yet in the file there). The composition stays tested at model level:
`slp1_close_question_rules` (P1b, L495) calls `close_question` with every case, so today's text keeps a test from P5 on.
Spec edits:
- L359, replace `When Close would end Create while` with `In phases 3 and 4, when Close would end Create while`; after L364's `"Go back" ends nothing.` insert ` From phase 5 the open file holds a Minted card's kit notes (§SL-11), so Close never asks T28.`
- L489 Asserts cell becomes `T15, today's text and T16 in their three cases (today's text: a Mint with a file open, phases 1 to 4; from phase 5 that closes with no question, sl5_card_saved_in_file); none with an open file whose saves succeed`.
- L503 Asserts cell becomes `Phases 3 and 4: with a file open, Mint then Close: T28 with Go back the default; Go back leaves Create on its step with the card. From phase 5: with a file open, Mint then Close asks nothing and returns to the start screen, the file holding the card's kit notes. Always: after Save as text file…, Close asks nothing and returns to the start screen`.
- SL-15: `- **SL-E19 (architect, plan r1 I-6).** §SL-9's T28 (at design/SPEC_gui_save_load_v0.md@origin/main:L360 "When Close would end Create while") and §SL-6's card-only close question apply with a file open in phases 1 to 4 only; from phase 5 the Mint-time save holds the card in the file, so neither can be asked, and phase 5 removes Close's T28 branch. Why: §SL-11 "The card's close question" makes the card saved; a question no route reaches cannot be tested.`
- SL-16: `| Architect plan r1 I-6, close question from phase 5 | Yes: SL-E19 |`.
Plan edits: ERRATA block: `ERRATA SL-E19 P5`. P5 section (L272-L276) appends: `Earlier rows it changes: \`sl1_close_question\` (drops the file-open today's-text case) and \`sl3_close_card_question\` (Mint then Close asks nothing), as SL-E19 says. GREEN removes Close's T28 branch; the \`T28\` constant stays (P3 and P4 builds show it).` Row leg L540 catches cell becomes `Close that drops a Minted card without T28 (P3, P4); T28 asked from P5`.

Not decided here, Brian's alone: none. Open question for the coordinator (not a product point): pausing dispatch for the
benchmark window is a scheduling act the controller owns (I-4).

Essential files
- /scratch/cache/wt-rw-saveload-plan/design/PLAN_gui_save_load_v0.md:35-37, 52-58, 71-99, 122-135, 240-276, 470-540, 680-730
- /scratch/cache/wt-rw-saveload-plan/design/SPEC_gui_save_load_v0.md:130-133, 205-235, 286-316, 352-365, 485-515, 521-545, 578-606
- /scratch/cache/wt-rw-saveload-plan/design/FOLLOWUPS.md:3422-3597
- /scratch/cache/wt-rw-saveload-plan/crates/refugium-view/src/create/mod.rs:473-561, 612-736, 2795-2805, 3000-3010
- /scratch/cache/wt-rw-saveload-plan/crates/refugium-view/src/create/menu/people.rs:10-48; menu/plane.rs:10-30; menu/seeds.rs:78-84; keys.rs:13-92
- /scratch/cache/wt-rw-saveload-plan/scripts/plan-saveload-check.py:166-190, 290-370, 394-397

Counts: 6 answered (I-1 adopt, I-2 replace, I-3 amend, I-4 replace, I-5 rule, I-6 rule); 2 spec errata (SL-E18, SL-E19); 1 prior ruling changed (plan-stops Q1's step 4 text); 0 Brian's-alone items.
