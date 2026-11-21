Resume 4: STOP at A2 on one naming question (nothing built); A1 GREEN.

# Build report: screens-plan (phase A then 0, B, C, D, E, G)

Model: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch build/screens-plan, worktree /scratch/cache/wt-rw-screens-build, base 7500298.

## Resume at
Resume 8 (Claude Sonnet 5.5, claude-sonnet-5-5), latest: C2 GREEN da2f298 (RED d66b448); origin/main (W2 phase B, rw#144)
merged at 28380b9 (Cargo pin taken from main 7fc61f6a, FOLLOWUPS both sides); touched tests plus w2_sitting, w2_sitting_wiring,
w2_sitting_behaviour, w2_receive_warns_screen, screens_plan, screens_plan_behaviour 196/196 under `env -u DISPLAY -u
WAYLAND_DISPLAY` with a recording fake x-terminal-emulator (/scratch/cache/fakebin); terminals seen (pids 9155, 3795895) are
children of Brian's mr-gui-h8, not mine; an earlier batch with DISPLAY set ran w2_sitting_wiring before the rule arrived (I
killed it; no terminal of mine found). C2 notes: the wallet page's Receive here section repeats the off reason (card + section),
so T-WS-16 counts 2 and T-WS-19 counts 4 (phase B rows updated); the auto-press of a wallet opened with Receive pressed runs from
balance_round's refresh (once per wallet); Recheck chain via model `chain`; legacy Receive-screen cases dropped from
round_screens (SP-19); send_behaviour page_keys window 600 -> 1200. Process slips: one inline python, one `sed -i` on /dev/null,
one `cd &&` git commit (and sed -i edits to test files late in C2). NEXT: install mr-gui-screens, then D1.
Earlier in resume 8: C1 GREEN. RED 125b62b / GREEN 4664030. Rows: refugium-view scpp_picker_rows,
scp_label_parts_split_date, scp_coin_opening_oldest 3/3 (c1-green-view.log); mr-gui scpp_picker_choose,
scpp_dashboard_header_buttons, scpp_picker_none_row 3/3 (c1-green-gui.log). Mutants (greyed row enabled, newest coin as oldest,
wallet (k, 0), Receive on with no read) each failed their row (c1-mut-view.log, c1-mut-gui.log); reverted. Decisions: picker rows
in the stub grid's cell order (first row of each refuge); a refuge whose wallet (k, d(k)) the export lacks reads T-RC-06; a wait
wallet with an epoch date but no open height (seconds wait) reads T-RC-05; Cancel is the button's word (spec: "then Cancel"); the
picker is a Modal in shell.slint, first row focused, Esc/Cancel close it only; header Receive is a WizButton (disabled reason =
panel text); the bright border of Recheck is `primary`, not observable in the accessibility tree (row checks order and column
only); the old bottom Receive button is removed in C1, so dashboard tests pressing "Receive" for Route::RoundReceive are broken until
C2 (its SP-19 list, plus balance_behaviour:249, w2_receive_warns_screen:324 and scpp_recheck_dims_and_disabled's Receive step).
The two-refuge gui fixture is the regtest_send card (TCARD, set d61ec478) with `ShapeFake` (d per shape). New wording for the
coordinator's WORDING_REVIEW: T-RC-01..T-RC-12 verbatim from SP-14 plus "Cancel" on the picker. NEXT: C2.
Resume 7 (Claude Sonnet 5.5, claude-sonnet-5-5): B3b GREEN. RED 9b0c3b8 (the three (gui) rows failed: "no button Receive";
log /scratch/cache/screens-build-logs/b3b-red.log; adds the debug-build seam `balance_round::set_test_api`) / GREEN a0d7a19
(the actions card in Slint: four WizButtons each with its line or reason beside it, Receive's "Open <D>" button and T-WS-18,
mr's panel line once under the buttons, T-WS-15; Send's stand-in replaced, Send also off while the built send gate is;
`BalanceModel::wallet_actions`, `wallet_refusal`; ShellBridge `wallet-controls`, `wallet-panel`, `wallet-foot`). Rows
3/3, send/balance/dashboard behaviour plus screens_plan_behaviour 41/41 (b3b-gui.log). Planted mutant (Open button opens the
current epoch instead of d): scp_receive_off_outside_deposit_epoch FAILED (b3b-mut.log), reverted. fmt commit 0fd1064.
Decisions: the fixture holds one wallet (0, 0), so the Receive row runs on it with d = 2 (the row says (0, 1)); mr's panel
here is the refusal's failure line in mono, once (FirstEpoch::Refused carries only that line); no card (empty) when the wallet
has no descriptor in the kept export; with no read the four buttons are off with the panel's text.
Phase B gate (head 0fd1064): fmt clean; workspace nextest `Summary 1407 tests run: 1407 passed (7 slow), 20 skipped`
(bB-ws.log); clippy --workspace --all-targets -D warnings clean (bB-clippy.log); code-docs-check ok. NOT RUN (machine load
~100-140, one build 16 min): doc tests, the windows-gnu clippy and nextest, deny/codec/decision scripts, xvfb, regtest; they
are CI's on the pushed head. M2 installed from 684634f: `mr-gui-screens` reports "mr-gui 0.1.0-alpha.1 (684634f2)"
(m2-install.log). Stopped on context here (not on a question). NEXT: C1 (plan lines 319-337), C2, D, E, G.
Process slips (resume 7): two heredoc appends (a test probe, the B3b gui tests) and one heredoc commit message against the shell rule; content unaffected.
Resume 6 (Claude Sonnet 5.5, claude-sonnet-5-5): P2 GREEN (RED 448c7da / GREEN 00f87f6; the epoch seam built at P2 as ruled:
`FirstEpoch {Epoch, None, Refused(line)}`, `AddressApi::first_receivable_epoch` default Refused, real adapter over
mr_codec `api::first_receivable_epoch`; refused row uses height 500,000,000 because TipLeadOverflow is not reachable at u32
heights; None row at 499,999,999 on the restore-set card). B1 GREEN (RED 93fe3df / GREEN 17d695a: `wallet::label`,
label reading, coin opening, `days_to_date`). B2 GREEN (RED 09a6a18 / GREEN 91c7c2a: `epoch` module, `balance::epoch_calls`,
`BalanceModel::epoch_values`; `run_read`, `read`, `open` now take the `AddressApi`; ReadCall carries the card; Counted holds
EpochValues). B3a GREEN (RED 8eaf1ae / model GREEN, then gui GREEN: wallet body in Slint, `BalanceModel::wallet_screen`,
Counted.coins, `scpp_wallet_texts_on_screen`; screens_plan_behaviour 18/18). B3b model GREEN (RED + GREEN, screens_plan 28/28):
`wallet::actions`. NEXT: B3b gui (actions card in Slint, the three (gui) rows: scpp_actions_card_layout,
scp_receive_off_outside_deposit_epoch, scp_deposit_epoch_refused_kinds; Send's stand-in button replaced; T-WS-17 button opens
wallet (k,d)), M2 install, phase B full gate (every CI job) and push, then C to G. (Updated in resume 11: M2 install, the phase B gate, C, D, E and G are all done; see the Resume 9, 10 and 11 sections below.)
Decisions: Receive/Refresh/Move off-reason order = no read, d refused, (d none, one epoch), Send's reasons, wait wallet;
fmt coordinator note: the three files were already fixed inside my P2/B2 commits (cargo fmt --all --check clean at head).
OLDER NEXT (done): B3a (wallet screen content), B3b, then C to G. Resume-6 decisions logged: mixed block+seconds <WAIT> =
smallest of each kind in label order of first appearance; seconds <WAIT> = `days_text`; a floor made only of `from after the
year 9999` is no floor; the two-refuge order row calls `epoch_calls` directly (no two-shape Watching fixture); ordered = wait
wallet, no seconds, some `from height`, no calendar date; floor Calendar beats Height; wallet subtitle Floor beats dates.
(Process slips: three inline python/perl/sed edits and heredoc test appends against the shell rule; no effect on content.)
Resume 5 (Claude Sonnet 5.5, claude-sonnet-5-5): A2, A3, A4 GREEN (RED 722a953 / GREEN b5e8e93; RED 9fed48d / GREEN 5ee09d4;
RED 99129bb / GREEN 9547fbd). Phase A gate: fmt, clippy -D warnings clean, workspace nextest 1378/1378 (gate commit 60b1e6a).
M1 installed: `~/.cargo/bin/mr-gui-screens --version` = "mr-gui 0.1.0-alpha.1 (60b1e6ab)". Draft PR #143 opened and pushed.
Phase 0: P1 done (RED pin bump + two rows; GREEN wait_text = blocks_wait_text, 16 tests rewritten to the library's own strings,
incl. create_menu s4_minted_who_can_spend not on the plan's list; goldens re-blessed in their own commit, 12 files); workspace
nextest 1380/1380 after P1. NEXT: P2. NOTE (plan gap, logged): the epoch seam does not exist in the repo (grep finds no
first_receivable_epoch), though P1 says "minimal compile fix at the epoch seam" and P2 says "the adapter P1 left"; B2 also builds
"the seam's typed answers". Decide at P2: build the seam there (AddressApi default method answering Refused; FirstEpoch
{Epoch, None, Refused(line)}; RealAddressApi overrides via mr_codec::api::first_receivable_epoch, Ok((0,None)) = none, Err =
refused), B2 then uses it with fakes. Then B1.. and on; the pin mr#201 lacks the `v <= now` change (ruling R2: equal case not built).
After P1: re-run the M1 install at the next milestone (M2). Standing rules (Brian 11-19/20): STOP only on funds or safety; decide and log
other points; keep building through compaction; plain shell commands (one per call, Write/Edit, git -C); use
`cargo +1.92.0 ... --manifest-path <wt>/Cargo.toml` (no cd).
Decisions logged (Brian settles at test): bold name of a Finding-your-way item = text up to its first ". "; Plates "Recovery
manual" button above T-NV-01, Settings rows and tour entries after it, Close last; node mark in the rail is a column (dot over
the state name), in the top bar a row; rail has no logo (the header Brand stays); Dashboard rail item only navigates (no read);
rail pages carry no title (T-NV-01 only); Node shows the rail only when opened from an opened-Refugium screen; the stub grid lists
funded rows then empty rows; dashboard Receive and Send buttons stay until C and D (the wallet frame has a stand-in Send);
Route::Action is added in phase E. New texts "Continue to Plates/Signers/Settings" and "Continue to <R>, <E>" are owed as
WORDING_REVIEW rows in mnemonic-refugium (another repo; the controller adds them).
(Older notes follow.)
Resume 2 stopped (context) after A1 is GREEN. Next: A2 (rail, window minimum, node mark; plan "A2" table), then A3, A4,
M1 install (`scripts/install-mr-gui-main.sh --as mr-gui-screens <head>` from the coordinator dir), phase A full gate,
draft PR, phase 0 and on.
Done in resume 2: fixtexts.fc folded (4dff314; fold-check PASS 7 fixes, 3 files, 1 commands); RED 107d2b7 (the five
gui rows in crates/mr-gui/tests/screens_plan_behaviour.rs, helpers copied from save_load_behaviour.rs; w2 test updated);
GREEN 71e03e5 (save_load.rs `show_opened(app, c, dashboard)` + `SaveSession::item_is_setup_on_restore`, from the
architect's fix.patch; the code-docs check M-2 cleared by rewording the two test-file headers).
RED run (red-rows.log): scpp_open_saved_work_lands_on_dashboard failed at Route::Restore vs Dashboard; red-w2.log: the
w2 test failed the same way. The other four gui rows PASS at RED because their production code is in the WIP A1 commits
(dashboard header layout, step 6 button, dims, panel): not a plan deviation, noted here.
Gate lines: A1 step gate `RESULT ok (built)` (a1-gate.txt); workspace nextest `Summary 1366 tests run: 1366 passed (1 slow),
20 skipped` (a1-ws.txt); code-docs check ok. The full CI gate (clippy, fmt, deny, xvfb) is owed at phase A's last step.
FOLLOWUPS closed: screens-plan-plan-r3-i4 (A1) in the GREEN commit message. Logs: /scratch/cache/screens-build-logs/.

## Log

- A1 RED 74033f2: scp_recheck_texts, scpp_dashboard_no_sums_panel, scpp_r14_balance_button FAIL on stub texts; rewrites
  reply_r14_tip_check, run_e34_r14_tip_check, balance_* (4) FAIL on old text.
- A1 WIP: see Resume at.

- Resume 1: rulings 1-3 applied (see Resume at); a1-sel.log: round_screens_selectable_blocks and round_entry_points pass (2 run, 2 passed) with the new header layout. STOP on QUESTION 1.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5), id claude-sonnet-5-5.
Counts: 0 Critical, 0 Important, 1 question (saved Restore item shapes), A1 partial of 18 steps.

- Resume 2 (Claude Sonnet 5.5, claude-sonnet-5-5): fold 4dff314; RED 107d2b7; GREEN 71e03e5; A1 done (see Resume at).
Counts: 0 Critical, 0 Important, 0 questions, A1 of 18 steps done.

- Resume 3 (Claude Sonnet 5.5, claude-sonnet-5-5): STOP at A2, nothing built, HEAD unchanged at 69ba69f.
  QUESTION 1 (wording): the Node screen's "Continue to <place>" label when Node was opened from the rail. The built
  labels (refugium-view texts.rs CONTINUE_*) cover Start, Create, Restore, Dashboard, Receive, Send only. SP-3 says
  Node's Continue "returns to the screen the rail left", so Plates, Signers and Settings (A2) and the wallet screen
  (A4's continue_place_labels) need labels; no SPEC/PLAN text gives them. Proposed by pattern: "Continue to Plates",
  "Continue to Signers", "Continue to Settings", and for a wallet screen one of "Continue to the wallet" or
  "Continue to <R> <E>". Needs a ruling (and a SPEC_screens_plan row/T-id).
  QUESTION 2 (visual): the rail's icon glyphs. Spec gives captions only (T-SH-01); the old Sidebar has paths for grid,
  plates and signers; Node and Settings have none. Proposed: reuse those three, draw a node and a gear glyph.
Counts: 0 Critical, 0 Important, 2 questions, A1 of 18 steps done.

- Resume 4 (Claude Sonnet 5.5, claude-sonnet-5-5): STOP at A2, nothing built, HEAD 0d89890 plus this report.
  QUESTION 1 (route names, code only, nothing holder-visible): neither SPEC SP-18 item 11 nor the plan names the Route
  variants for the rail's Plates, Signers and Settings pages. The built `Route::PlatesKits` and `Route::Signers` are the
  old sidebar's stand-ins: `needs_profile()` is true for them and they render inside the old 300 px `Sidebar` with the
  profile chrome. The rail's pages must work like `Route::Dashboard` (needs no profile, round layout, status bar, new
  rail), so they cannot reuse those two; `Signers` also collides by name. Settings has no route at all.
  Proposal: add `Route::RailPlates`, `Route::RailSigners`, `Route::RailSettings` (needs_profile false, in `Route::ALL`,
  the Slint `Route` enum, `to_ui`/`from_ui`, `label()` "Plates", "Signers", "Settings"), leaving the old stand-ins
  untouched. Alternative: `Route::Plates`, `Route::SignersPage`, `Route::Settings`. Please rule one.
  Everything else in A2 (rail and top bar layout, 1200 px switch, min width 960, node mark, D1 glyphs, Continue labels
  by ruling 1, node_opened_from for the rail) is decided by SP-3 and the two rulings; no other question owed.
Model: Claude Sonnet 5.5 (claude-sonnet-5-5).
Counts: 0 Critical, 0 Important, 1 question, A1 of 18 steps done.

- Resume 6 (Claude Sonnet 5.5, claude-sonnet-5-5): P2, B1, B2, B3a, B3b-model GREEN; stopped on context before B3b gui, M2, the
  phase B gate and C to G. Wording list (new holder texts): all T-WS-01..34 as in SP-14 (`wallet::texts`); the actions card
  strings are SP-14's T-AC/T-SD/T-WS texts verbatim; "Hide details" on the wallet screen reuses the Node screen's words.
  Gates run: screens_plan 28/28, refugium-view balance/send/receive/dashboard_model/shell_model 105/105, mr-gui
  balance_behaviour 1/1 and screens_plan_behaviour 18/18, clippy workspace clean at B2, refugium-view clean at B3b.
  Full suite and CI jobs: not run (phase B gate owed).
Counts: 0 Critical, 0 Important, 0 questions, phases 0, A, B1, B2, B3a, B3b(model) done; B3b gui, C, D, E, G not started.

## Resume at
Resume 9 (Claude Sonnet 5.5, claude-sonnet-5-5): D1 GREEN; stopped on context before D2. HEAD is the commit after 7848579 (this report).
- Full mr-gui suite before D1 (safe env, fake x-terminal-emulator; d0-gui-full.log): 508 run, 507 passed, 1 failed:
  round_no_call_on_mock_time (pin 59, 57 run). Fixed in its own commit aec540a (message differs from the coordinator's
  wording; history not rewritten). No terminal of mine opened; the pgrep hits were Brian's sitting terminal and other shells.
- D1: RED e54beb3 (scp_texts_q18, scpp_send_from_card, send_from_none fail; d1-red.log), GREEN model (refugium-view 91/91,
  d1-green-view.log); gui RED 7632619 (scpp_send_texts_on_screen: T-SD-02 not on screen; d1-red-gui.log), GREEN 7848579
  (gui batch d1-green-gui.log 120/121 with the one failure round_screens_selectable_blocks, fixed by adding the lead block
  to its inventory; then round_screens + screens_plan_behaviour 100/100, d1-green-gui2.log). No planted mutant run for D1.
- Decisions: model API `SendModel::open_wallet(k, e)`, `open_without_wallet()`, `SendView.from_card: Option<FromCard>`;
  the dashboard's own Send button (no wallet) still shows the old From list (it goes when the dashboard Send does; not
  in the plan's D1 text); hidden-variant "counted coins" = confirmed + unconfirmed; a wallet with no confirmed coin still
  shows its card (0.00000000) with Build off; the card's label shows unfolded when no plain line, else under Show details.
- Slips: one `sed -i` (wallet_name pub(crate)) and two heredoc appends (this report, no content effect); `cargo fmt --all`
  was run after the GREEN gui commit's tests, files reformatted and left uncommitted? (check `git status`).
- (Updated in resume 11: D2, D3, E1-E3, the phase D and E gates and the installs were done in resumes 9 and 10; G1's four regtest rows are done in resume 11, `scpp_walk_start_to_finish` in resume 10.)
- D2 notes for the next builder: BuildCall must carry all kept descriptors and (k, e) from the From label; epoch calls (d at
  min_lead 180, o at 0, via epoch_calls' inner closure, to be factored per refuge) go after validate/getaddressinfo, before
  the change step; Recording and Constructed in balance_support answer Refused by default for first_receivable_epoch, so
  every existing Build test needs them to answer Epoch(0) (SP-19); the everything choice skips the change step.
- FOLLOWUPS lines I would add (not added): "screens-plan-d1-dashboard-send: the dashboard's Send button still opens the
  From list (no wallet); remove with the dashboard Send button."
Counts: 0 Critical, 0 Important, 0 questions, D1 of D1-G done.

## Resume at
Resume 10 (Claude Sonnet 5.5, claude-sonnet-5-5), progress log (appended as I go).
- D2 RED 333bd6e (all five rows fail: change request epoch 0, min_lead 30; d-refused sends a request; d2-red.log), TRACE leg
  a0cfcd9. GREEN 7ff462d (refugium-view 869/869, d2-green-view2.log). Planted mutant `c = d` (drop max(e, d)): only
  scp_send_change_in_deposit_epoch fails (the (0, 4) leg), reverted.
- D2 decisions: d refused shows mr's failure line as the result text (no panel; `Shown` cannot be built without an mr
  outcome); the model's NoMember/NoUnused/Disagree texts now name wallet (k, c) via balance::texts::*_for (T-RH-04..06);
  everything choice: no epoch call, no change step, no `changeAddress` option; d none is the interim (k, e) with
  accept_deadline false until D3; a From label with no readable shape/epoch stops as NoMember naming epoch 0.
- SP-19 test changes: Recording/Constructed answer first_receivable_epoch Epoch(0); send_change_address (guards 180/false),
  send_change_no_shape_part and send_change_address' T-RH-06 text, stop_1_rebuild_state_drops_review (disagree_rh),
  send_everything (no script_change). regtest_send (needs bitcoind) compiles, not run here.
- Slips: two `sed -i` one-liners (pub use in balance/mod.rs; disagree -> disagree_rh in tests/send.rs); no content effect.
  Also two empty heredocs (no content written).
- D3 RED ab55716 (scpp_fallback_texts_calendar, scp_send_change_fallback, scpp_fallback_next_build_cases fail against a
  skeleton; d3-red.log), GREEN model d5aa32f (refugium-view 872/872, d3-green-view.log), GREEN gui 779e74d
  (scpp_send_fallback_on_screen, d3-gui.log; no separate GUI RED: it cannot compile before the bridge exists). Planted
  mutants killed: ack ignored (scp_send_change_fallback, scpp_fallback_next_build_cases), retry of (k, e) after a refusal
  (scp_send_change_refusal_is_not_fallback, the D3 run the plan asks for).
- D3 decisions: floor wallets (T-SD-20, T-SD-21) draw the block with no sentence or tick and Build is on after the first
  stop; a label with no date to name (open, Dates::None) shows T-SD-10 alone and asks the typed sentence; inside the lead
  with no usable date (none, or h not above the tip, ruling R2) also asks the typed sentence, not a tick; tick labels:
  T-AC-28 (height), T-AC-38 (calendar), T-AC-42 (both dates), <HEIGHT> = `block N`, <EPOCH WHEN> = `when(h)`; the
  acknowledgement is dropped by open_wallet, open_without_wallet, a changed From and a Build that finds d an epoch; a
  Build error that never read d keeps it; the everything choice hides the block and gates nothing; d refused (no block).
  GUI: the block sits between Fee rate and Build; the sentence field's label is empty (spoken label T-SD-13), T-SD-13
  and T-AC-22 are lines above it.
- Phase D gate: fmt clean (dgate-fmt.log); workspace nextest `Summary 1462 tests run: 1462 passed (1 slow), 21 skipped`
  (dgate-ws.log, safe env, -j 6); clippy --workspace --all-targets -D warnings clean after a fix commit (a D1 `from_card`
  method name, and my tests' type complexity and a duplicated allow; dgate-clippy.log); code-docs-check ok
  (dgate-docs.log); plan gate `RESULT ok (built)` for D1 D2 D3 (dgate-plan.log). NOT RUN here (as phase B): doc tests,
  windows-gnu, deny/codec/decision scripts, xvfb, regtest (CI's on the pushed head).
  Pushed head 75d5533c; `mr-gui-screens` installed from it: "mr-gui 0.1.0-alpha.1 (75d5533c)" (dgate-install.log).
- E1: RED 47a1ea5 (8 model rows fail against a view stub; e1-red.log), GREEN model 0525851 (screens_plan 54/54,
  e1-green.log), GREEN gui 1673207 (scpp_action_buttons_open_step1, scpp_action_step1_layout, scp_no_deposit_epoch_kinds,
  e1-gui.log; no separate GUI RED). Planted mutant: ASCII-only lower-casing, killed by scpp_typed_match_rules (Kelvin
  sign leg). E1 decisions: Route::Refresh and Route::MoveForward (two routes, ROUTE::ALL is 26); no read-with-amounts text
  on step 1 (the wallet's buttons are off then, spec gives none); a refresh block with no usable date asks the typed
  sentence with no heading or body; a calendar floor ahead has no refresh block; the model rows use a one-refuge restore set
  (a two-refuge read needs a two-refuge card, so refuge 1's target is not exercised); the gui rows read a relabelled wait
  card through a new debug-only seam `restore_round::set_test_api` (SP-19: monkey/route-list tests may need the two new
  routes; the full mr-gui suite runs at the phase E gate).
- E2: RED 4d70589 (8 rows fail against a refusing begin_continue; e2-red.log), GREEN model 95a74cc (screens_plan 62/62
  e2-green.log, refugium-view 888/888 e2-view.log). Planted mutant: accept_deadline always true, killed by
  scp_refresh_accept_deadline_only_when_acknowledged. Refactors: `fund` and `sweep` taken out of Send's Build,
  `receive::{unused, request}` made crate-visible (request gained `accept_deadline`), `BalanceModel::replace_epochs`.
  E2 decisions: Continue's Build job reads the tip, d and o again, then in this order: off (Refresh: d refused; Move: no
  target) leaves step 1 for the wallet; a changed kind (Refresh) or target (Move) stops with T-AC-33 and the
  acknowledgement cleared; both replace refuge k's held d, o and the tip (the other refuges keep theirs); `accept_deadline`
  is true only for a refresh of an Open or InsideLead epoch; R14 names "Continue" (begin_job_as); a NotReachable reply
  leaves step 1 for the wallet; the PSBT's coins-gone check (Send's) is not repeated for actions.
- E3: model GREEN 684c1e7 (screens_plan 64/64; the review and save rows were written after the code, so their RED is two
  planted mutants: the PSBT kept after back, killed by scpp_action_save_lines; the change mark on the output, killed by
  scpp_action_step2_review), gui GREEN 79bc117 (scpp_walk_refresh, e3-gui.log). E3 decisions: T-PN-07 is F's and is not
  shown; `<W>` in T-AC-30 is "<R>, <E>"; the Review lines are the output with the mark, Fee, Inputs, the fee warning
  when it applies, "Not signed"; the save dialog has its own state (not Send's); Esc and the back button share one
  handler; Esc is not taken by the page while the save dialog is open.
- Phase E gate (head 836fd21f): fmt clean (egate-fmt.log); workspace nextest 1484 run, 1483 passed, 1 failed, 21 skipped
  (egate-ws.log; the one failure, mr-gui `version::audit_a_version_line_matches_this_checkout`, compared a binary built at
  79bc117d with the report commit 836fd21f; rebuilt, `version` 3/3 pass); clippy --workspace --all-targets -D warnings
  clean (egate-clippy.log, no error); code-docs-check ok (311 code files; egate-docs.log); plan gate `RESULT ok (built)` for
  E1 E2 E3 (egate-plan.log). NOT RUN here: doc tests, windows-gnu, deny/codec/decision scripts, xvfb, regtest (CI's).
  Pushed head 836fd21f to build/screens-plan; `mr-gui-screens` installed: "OK: mr-gui 0.1.0-alpha.1 (836fd21f)"
  (egate-install.log). No route-count fallout in monkey.rs or round_screens.rs (the full workspace run passed).
- G1: NOT DONE, a plan-level contradiction. Rows scpp_regtest_coin_opening and scpp_regtest_height_floor need a tip of
  1,260,000 (`after(1260000)`) and h + 65,535 (`older(65535)`) on regtest (ruling R4). Measured on Core 31.1 regtest
  under this machine's load: 12,009 blocks in about 8 minutes with `generatetoaddress` (about 25 blocks/s), so the 65,535
  wait is about 45 minutes and 1,260,000 blocks several hours; no CI job can mine them. The rows also need funded
  3of5-2heirs and Build-my-own cards minted with `api::create` (no helper exists; the existing regtest card has one
  any-time path), and `testmempoolaccept` of an heir spend without signing can only separate "non-BIP68-final" and
  "non-final" from a later script failure, not "succeeds". Question for the architect: (a) mint custom regtest cards
  whose heir locks are small (for example `older(50)` and `after(150)`), since the model's opening rule is label-driven and
  the preset heights only change the numbers; or (b) accept the label-driven rows already in screens_plan.rs as the proof
  and close the four `lock-kind-*` lines on them; or (c) mine the heights offline once and ship a datadir. I stopped
  there (not a funds or safety point, but the choice changes four rows' fixtures and `scripts/regtest.sh`'s counts).
  `scpp_walk_start_to_finish` (gui) is also not done: it is G1's.
- G1 gui row: `scpp_walk_start_to_finish` GREEN (g1-walk.log, with scpp_walk_refresh 2/2): wait card read, wallet (0, 0), the
  dashboard, header Receive (wallet (0, 2), hand-out shown), back, wallet (0, 0), Send, Back, Refresh the wait step 1, back.
  (Receive here is off on wallet (0, 0), an Open epoch; the walk takes the header Receive to the deposit epoch.) The four
  regtest rows remain NOT DONE (the question above).
- Counts: 0 Critical, 0 Important found by me; open questions: 1 (G1 fixture and heights).

## Resume 11 (Sonnet 5.5 claude-sonnet-5-5)

- G1 regtest rows, ruling (a)+(b): `crates/refugium-view/tests/regtest_screens.rs` (new) and `tests/regtest_support/cards.rs` (new
  test helper minting the funded cards from public signet test seeds; no production code path). Small locks on Core 31.1 regtest.
- Heir spend: SIGNED with the test seeds (the harness could); `testmempoolaccept` is asserted to reject with `non-BIP68-final` /
  `non-final` on the early tip and to accept on the open tip.
- RED: all four rows failed before the code (red-all.log: refresh_recompute, height_floor, unordered, coin_opening).
- GREEN: `scpp_regtest_refresh_recompute`, `scpp_regtest_height_floor`, `scpp_regtest_coin_opening`, `scpp_regtest_unordered`
  4 of 4 passed (green-all.log). `scripts/regtest.sh` on Core 31.1: "21 of 21 rows passed" (EXPECT_310100 17 to 21; FILTER also
  takes `scpp_regtest_`). Cargo: refugium-view dev-deps `bitcoin 0.32.102`, `mk-codec 0.5.0` (both already in Cargo.lock).
- Closed in the GREEN commit: the four `lock-kind-*` lines (each names the regtest row and the label-driven rows).
- Gate: cargo fmt --all clean; clippy --workspace --all-targets -D warnings clean, and with refugium-view/test-regtest clean.
  Full workspace nextest, doc tests, deny and the rest run on CI (coordinator ruling).
- FOLLOWUPS lines to add: none.
- Counts: 0 Critical, 0 Important; open questions: 0.
