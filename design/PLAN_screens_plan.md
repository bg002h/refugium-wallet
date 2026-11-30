# PLAN: screens-plan (the mr-gui shell, dashboard, wallet screen, Receive, Send, Refresh the wait and Move forward) (slim)

Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-19. Spec: `design/SPEC_screens_plan.md` (rw#140, branch
`spec/lock-kind-erratum`, 21 spec fixes, fold-checked). Branch `plan/screens-plan`, based on that branch (rw#140 was
OPEN when this was written; when it merges, merge origin/main into this branch before the build starts). Slint 1.18.1,
Rust 1.92.0.

**What this is.** A slim plan: the spec decides every behaviour, text, refusal and case; this plan decides phase and
step order, the RED rows with their command and the reason each fails, the spec-sentence to row map, the tests that
change and the gate. No code. Where plan and spec disagree the spec wins and the plan is the defect. TRACE rows: the
Rule cell and its plan legs are binding.

**Who builds it.** One implementer (Sonnet) per phase, one worktree each, off `/tmp`, test first: each step is a RED
commit (stubs whose bodies return an empty value: no text, no file, `None`, `false`, an empty request, never
`unimplemented!()`; the rows; the rewrites of the existing tests the step changes) then a GREEN commit (bodies, the
FOLLOWUPS lines it closes, the planted-mutant runs of the step's rows in the commit message: each row's "catches" cell
is the mutant to plant). Rw build rules: `coordinator/briefs/xr-fix-rw-common.md:20-40` (cargo inside
`nix develop .# -c ...`, `--locked`, nextest `-j 8`, never `--release`, the worktree's own `target/`, push
`HEAD:refs/heads/<branch>` only, stage named files). Trailers: `Co-Authored-By: Claude <model name>
<noreply@anthropic.com>`, `Model-Id: <model id>`, `Claude-Session:` line.

**What the build changes.** `crates/refugium-view` (route, shell, `dashboard/`, `balance/`, `send/`, a new `wallet`
module and a new `epoch` module, `saveload/`), `crates/refugium-node` (`job.rs` button names, `checks.rs` R14),
`crates/mr-gui` (`ui/shell.slint`, `ui/round/balance.slint` becomes the dashboard, new wallet, action, picker and
unbuilt-page components, `src/balance_round.rs`, `src/shell.rs`), the workspace `Cargo.toml` and `Cargo.lock` (pin,
phase 0), `design/` (the UI spec errata E1 to E12, `FOLLOWUPS.md`, the save-load spec in phase F), `scripts/regtest.sh`
(new regtest rows, phase G). **Not touched:** `.github/`, mnemonic-refugium, the toolkit manual (no `mr` flag or
printed text changes in rw, so the manual files `docs/manual/src/40-cli-reference/` of mnemonic-toolkit stay as they are; a build step that finds one is a STOP; mr's own wait-range change and its manual lockstep belong to mr#201 and toolkit#169; the
gate's `built` mode checks the diff holds no `docs/manual` path), the grid body (SPEC_grid, its own plan).

## Phases, order, funds-path

Order: **A, B, C, D, E need no new mr API and may start before mr#201 lands; phase 0 (the pin) is done as soon as
mr#201's merge is on mr master and is the only thing G waits on.** Phase 0 is listed first because it is the pin; in
time it falls between phases whenever #201 lands. Phases A to E build against a typed seam (see "Test seams") whose live
adapter, before phase 0, maps any `first_receivable_epoch` refusal to "refused" (so a real wallet with no receivable
epoch shows the refused texts until the pin; fails closed). F waits on the notes erratum. G waits on 0.

| phase | steps | holder can then | needs | funds-path (class B) |
|---|---|---|---|---|
| 0 pin | P1 P2 | see waits as "52,560 blocks (328 to 402 days)" | mr#201 merged on mr master | P2 yes (the typed no-epoch answer feeds Send's change) |
| A shell and walk | A1 A2 A3 A4 | **M1: Restore, "Open your Refugium", the dashboard with its read, the rail, every unbuilt page, a wallet frame via a stub cell, Send (built) and Back** | nothing | no |
| B epoch rules, wallet screen | B1 B2 B3a B3b | **M2: a wallet screen showing kinds, notes, cards, deposits and every action on or off with its reason** | nothing | no (display only; the on/off rules gate class B buttons: controller decides) |
| C Receive | C1 C2 | **M3: Receive from the header or the wallet, hand-out of the deposit epoch** | nothing | C2 yes (the handed-out address is paid to) |
| D Send in the new shell | D1 D2 D3 | **M4: Send from a wallet, change in the deposit epoch, the fallback block** | nothing | D2, D3 yes |
| E Refresh the wait, Move forward | E1 E2 E3 | **M5: both action screens end to end, save a PSBT** | nothing | E2, E3 yes |
| F saved-PSBT notes | F1 F2 | notes on the wallet screen and in the save | **the notes erratum** | F1 touches the save format: controller decides |
| G regtest rows and the walk | G1 | the owed lock-kind rows on a real node; the whole walk as one test | phase 0 | tests only |

Milestone M1 comes first and needs no pin and no mr work: it is the first slice a holder can run (build mr-gui from the
phase A branch after A4's gate; the implementer pushes the branch so the controller can). The grid body lands from its
own plan on top of the stub cell of A4 and changes nothing in this plan's rows (see "The grid seam").

## The grid seam (the grid plan owns the body)

Spec SP-6 puts the grid inside the dashboard panel; its body (cell faces, rings, key, hover card, order, banner,
footer; T-DB-04 to T-DB-07 in their final form) is SPEC_grid (rw#139) and its own plan. This plan builds only:
(1) the dashboard model's list of wallets (k, e) in grid row order with each wallet's values (SP-2 readings, kind,
amounts); (2) one open-wallet entry (k, e) used by a click, Enter or Space; (3) one focus-row entry (k) used by the
crumb's refuge part; (4) a **stub grid**: one plain button per wallet, empty or funded, in the panel's place, labelled
`<W>` of SP-2 (SP-2's own placeholder; no text of SP-14; ruling R1 below), replaced wholesale by the grid plan's body.
The grid plan's cells call the same entries; the rows `scpp_stub_grid_opens_wallet` and `scp_breadcrumb_and_esc` go
through the entries, so they survive the replacement.

## Test seams

- **The epoch call.** `api::first_receivable_epoch` stands behind a sibling method of the built `AddressApi` seam
  (`balance/receive.rs`; so every fake that stands in for `api::address` stands in for it), with a typed answer of
  three cases: an epoch, none (`Ok` with no epoch), refused (`Err`, carrying mr's failure for the panel). Fakes record
  each request (shape, `min_lead`, tip) and answer from a script. Before phase 0 the real adapter returns "refused"
  for any `Err` and never reads a message text; phase P2 makes it typed.
- **Where new tests live.** Model rows: `crates/refugium-view/tests/screens_plan.rs`. Screen rows (marked `(gui)`):
  `crates/mr-gui/tests/screens_plan_behaviour.rs`, driven by the scripted core and clock of the existing behaviour
  tests (`test_hooks`, `tests/common`); nothing reaches a real node, cookie or network. Regtest rows (G1):
  `crates/refugium-view/tests/regtest_screens.rs`, `#[ignore]`d, `required-features = ["test-regtest"]` (a new
  `[[test]]` entry like the three that exist), run by `scripts/regtest.sh`.
- **Typed fixtures.** The wallets of the rows are built from labels in `crates/refugium-view/tests/fixtures/screens_plan/`
  (one file per label the SP-20 rows print, verbatim), so a row and its spec text cannot drift.
- **Start-up side effects.** None added: the epoch calls run inside the Recheck balance job (SP-7), never at start-up.

## Rulings owed (STOP-class points the spec and rulings do not decide)

No step below is built behind one without the ruling. Each is also in the report with its options.

| id | point | step that waits | recommendation |
|---|---|---|---|
| R1 | the stub cell's label (SP-14 has no text for a cell; the grid replaces it) | A4 | RULED (architect 2026-11-19): `<W>` of SP-2, a dev-only stand-in the grid plan deletes; no new text id; rows reach a cell through the open-wallet entry, never by its label |
| R2 | `<DAYS TO DATE>` when H equals `blocks` (FOLLOWUPS `screens-plan-r1-m4-days-to-date-zero`: `blocks_wait_text` is defined for 1 or more) | B3a (T-WS-06, T-WS-29, row `scpp_days_to_date`) | RULED (Brian 2026-11-19, the architect's option (a)): mr changes so a height deadline equal to the tip is reached and past (`v <= now` for heights; time locks keep `v < now`); with that mr at the pin, H minus `blocks` is 1 or more inside the lead and no call passes `wait_text` less than 1; until the pin carries it, the equal case of B3a (and of D3's T-SD-12 and E1's T-AC-27 and T-AC-28) is not built or tested; the spec is unchanged |
| R3 | Continue finds the action now off (d moved to none or refused between step 1 and Continue; entry `screens-plan-r2-m7-continue-action-off-screen`): which screen shows | E2 | RULED (Brian 2026-11-19, revised): leave step 1, show wallet (k, e) drawn for the new read with the action's button off and its own off reason (T-SD-10 or T-WS-19); T-AC-33 does not show there; row `scpp_continue_action_off_to_wallet` |
| R4 | the four `lock-kind-*` rows say "on signet coins"; an agent has no signet node | G1 | RULED (architect 2026-11-19): regtest rows on Core 31.1; signet cannot reach the rows' heights (signet tip 331,615 on 2026-11-19, after(1260000), a 65,535-block wait); each GREEN commit's FOLLOWUPS close names regtest and this ruling |
| R5 | every `screens-plan-*` FOLLOWUPS entry is `deferred-minor` while the brief's owed-to-build list names them | the FOLLOWUPS table | RULED (architect 2026-11-19): deferred minors are listed, not planned; `screens-plan-r2-m7-continue-action-off-screen` is closed by GREEN E2 (ruling R3) and `screens-plan-r1-m4-days-to-date-zero` by the B3a commit made once the pin carries the mr fix of ruling R2, Brian 2026-11-19 |

## Steps

Each step below: its rows (name, expected, why the RED fails, the plausible wrong implementation each catches), the
FILTER and CHANGE lines the gate counts, the tests that change, the errata and FOLLOWUPS it closes. Row tables:
`| row | step | expected | RED fails because | catches |`. A spec row's expected cell reads "TRACE" (the Rule cell in
SP-20, binding). Rows marked `(gui)` are in mr-gui's `screens_plan_behaviour`, all others in refugium-view's
`screens_plan`. In a RED the stub returns an empty value, so the first assertion fails with `left` the empty value and
`right` the named text or request; no row fails by panic or compile error.

**Gate commands every step runs** (once to a file, then grep `^FAIL`, `^RESULT` and the nextest `Summary`):
`PLAN=design/PLAN_screens_plan.md SPEC=design/SPEC_screens_plan.md COV=design/PLAN_screens_plan-coverage.tsv FOLLOWUPS=design/FOLLOWUPS.md STEPS="<step>" bash scripts/plan-screens-gate.sh built`
(one line) for the counts; the step's RED command is its FILTER line
as `cargo nextest run --locked -p <pkg> --test <target> -E 'test(=a) | test(=b)'`, expected "N tests run, N failed".
Full gate at each phase's last step: see "The full gate".

### Phase 0: the pin (waits on mr#201 landing on mr master)

**P1 (pin, wait text).** RED commit: bump the `mr-codec` rev in `Cargo.toml` and `Cargo.lock` to the 40-hex rev of mr
master's merge of mr#201, add the minimal compile fix at the epoch seam (the real adapter still answers "refused" for
a no-epoch case), rewrite the SP-19 wait tests (below) and add the two rows. GREEN: `wait_text` returns mr's
`hot::blocks_wait_text`; `balance/title.rs` and `balance/plain.rs` `after_deposit` route block locks through it
(seconds locks keep `days_text`; a time-axis wait keeps "N days", SP-2, P1 (a)); the UI spec errata E10 and E12.
Then a separate commit re-blesses only the changed goldens (the six mr-gui tests of SP-19's last row). FOLLOWUPS:
none owed. Toolkit manual: none in rw.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_wait_text_is_library_form | P1 | `wait_text` gives, for 1, 7, 160, 52,560 and 65,535 blocks, "1 block (9 to 11 minutes)", "7 blocks (1 to 2 hours)", "160 blocks (1 to 2 days)", "52,560 blocks (328 to 402 days)", "65,535 blocks (409 to 501 days)" (SP-23's examples) | stub `wait_text` still returns "328 days" for 52,560 | an own block-to-time conversion (540 or 600 s), a days-only text, a missing comma separator, "1 blocks" |
| scpp_wait_text_seconds_keep_days | P1 | a label whose only relative lock is 172,800 seconds reads the built seconds text; a time-axis `older()` wait keeps "N days"; a block lock reads `wait_text(n)` plus " after each deposit" | stub routes every wait through the block form | routing seconds locks through `blocks_wait_text` |

FILTER P1 refugium-view screens_plan 2 scpp_wait_text_is_library_form scpp_wait_text_seconds_keep_days
CHANGE P1 refugium-view dashboard_format 2 relative_waits_are_the_librarys_after_n_days_family paths_are_listed_in_words_with_their_own_opening
CHANGE P1 refugium-view dashboard_model 2 mainnet_shows_balances_ceiling_and_several_setups signet_banner_is_the_specs_d2_example
CHANGE P1 refugium-view create_menu 3 s4_editor_field_refusals s4_path_summaries s4_what_mint_makes
CHANGE P1 refugium-view create_round 4 step1_details_lines step1_preset_cards step2_seat_names_and_spends minted_who_can_spend_rule
CHANGE P1 refugium-view wizard_texts 1 mrs_preset_notes_and_alternative_are_verbatim
CHANGE P1 refugium-view balance_title 1 shape_words_table
CHANGE P1 refugium-view balance_plain 1 w3e_forms
CHANGE P1 mr-gui dashboard_behaviour 2 selecting_a_column_shows_its_paths receive_renders_every_state
CHANGE P1 mr-gui create_round_behaviour 1 create_step1_details_on_screen
CHANGE P1 mr-gui screenshots 3 screens_match_their_goldens_at_scale_1 screens_match_their_goldens_at_scale_1_5 screens_match_their_goldens_at_scale_2

**P2 (the typed no-epoch answer).** RED: row below fails on the adapter the P1 commit left. GREEN: the real adapter maps
`Ok` with an epoch, `Ok` with no epoch and `Err` to the seam's three cases (the gate's pin check: 40-hex rev,
`Cargo.lock` agrees, no branch pin). Errata: none. The rows B2 added with fakes stay green.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_epoch_api_typed_none | P2 | the real call (on-stack worker, as `mr_api_smoke`) on a signet card whose every deadline is within the lead answers none, on a card with a receivable epoch answers that epoch, on a refused tip (`TipLeadOverflow`) answers refused with mr's failure line | the adapter answers "refused" for the no-epoch card | reading `Err` text to find "none", or mapping none to refused |

FILTER P2 refugium-view screens_plan 1 scpp_epoch_api_typed_none

### Phase A: the shell and the walk (no pin, no mr work; not class B)

**A1: Recheck balance, the dashboard route, Restore step 6.** Routes: `Route::Dashboard` replaces `Route::Balance`;
the dashboard shows the title, the total line, the read line, the Recheck balance button and, when no read has
amounts, the SP-7 item panel; there is no Receive or How Refugium works button yet (C1, A3). The read job is the built
Balance read, renamed (SP-7); the job carries the button that started it (R14). Errata E3, E5 (the line list of
`screens-plan-r1-m9-ui-spec-refresh-errata`: re-find every "Refresh" naming Balance's or Receive's read button at the
build's base), E6 (R14 list text; its Build and Continue names are exercised in D and E).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_recheck_texts | A1 | TRACE | stub texts are empty: the button reads "" not "Recheck balance" | a leftover "Refresh" in the read line or T-RB-05 |
| scp_step6_opens_dashboard (gui) | A1 | TRACE | step 6's last button still reads "Continue" | enabling it before Watching; opening without starting the read |
| scpp_dashboard_header (gui) | A1 | with a read with amounts: title T-DB-01 left; right top to bottom the total line T-DB-02 (the "of which" part only when unconfirmed is above 0), the read line T-RB-02 with the clock time and block, then the T-RB-01 button with the bright border; amounts in the built `sbtc` form; the getbalances check line (Q-07) under the panel | stub header is blank | showing "of which" at zero; summing only confirmed outputs |
| scpp_dashboard_no_sums_panel | A1 | no read with amounts: total line T-DB-03, no read line, the panel shows the first applicable text of UI 12.2 items 1 to 8 (item 8 T-RB-03, item 6 T-RB-04 with the elapsed display), nothing else; with no kept results it adds T-EN-02 and the built check-again text (Q-03); T-EN-02 opens Restore step 5 with the item's inputs; Recheck balance enabled exactly when Refresh was | stub panel shows no text | showing the grid or a sum without a read; a second applicable item |
| scpp_recheck_dims_and_disabled (gui) | A1 | while its own read runs the button is dimmed with no other text; while another job runs it is disabled with that job's line | stub never dims | showing a "reading" line; enabling during another job |
| scpp_open_saved_work_lands_on_dashboard (gui) | A1 | opening a finished setup Restore made (it holds plate records) from Open saved work lands on `Route::Dashboard` with the check-again text (Q-03); T-EN-02 then shows `Route::Restore` on step 5 with the item's card and both plates; a Restore draft saved on step 3 opens `Route::Restore` on step 3 with its typed card; T30's "Open in Restore" still opens Restore on step 3 (`sl5_gui_reopen_question`, unchanged); "Back to Start" is the built close question; the built `switch-profile` path is unchanged | the route is still Restore | landing a draft or an "Open in Restore" answer on the dashboard; a Start item in the rail |
| scpp_dashboard_no_sums_panel_screen (gui) | A1 | the real window shows the same panel text, the T-EN-02 button (with no kept results) and no grid, no sum | the model holds the text but the window shows none | text only in the model |
| scpp_r14_balance_button | A1 | a Syncing reply to a Balance read, and to the Receive read a Recheck balance press started, names "Recheck balance" in the job's button name | job kinds still map to "Refresh" | one fixed button per job kind |

FILTER A1 refugium-view screens_plan 3 scp_recheck_texts scpp_dashboard_no_sums_panel scpp_r14_balance_button
FILTER A1 mr-gui screens_plan_behaviour 5 scp_step6_opens_dashboard scpp_dashboard_header scpp_recheck_dims_and_disabled scpp_open_saved_work_lands_on_dashboard scpp_dashboard_no_sums_panel_screen

SP-19 changes in A1 (rewritten in the RED commit): the `balance_support/mod.rs` constants (lines 29, 33-35 later in C,
46, 51, 64 become T-RB-03, T-RB-04, T-RB-02 forms; T-RH forms in C2), `balance.rs` 319 and 973, `round_screens.rs`
4686, 4702, 4716, 4753 and the `Route::Balance` sites, `restore_behaviour.rs` 666 and `round_screens.rs` 491
(`Route::Dashboard` after step 6), every press or find of step 6's "Continue" (the helpers and tests named below),
`replies.rs` `reply_r14_tip_check` and `restore_run.rs` `run_e34_r14_tip_check` (the Balance and Recheck-started
Receive rows; the "Show the next address" row in C2, "Build PSBT" in D2, "Continue" in E2), `round_screens.rs` 6060, 6110,
6131 (find and press "Recheck balance").

Also changes in A1: `round_screens_selectable_blocks` (mr-gui round_screens), reason "D24-E30: the dashboard total line is a selectable value block" (its inventory gains `dashboard-total`).

Also changes in A1: `w2_receive_warns_on_screen` (mr-gui w2_receive_warns_screen, its helper `to_receive`), reason "SP-4 item 2: its file holds a finished setup with plates, so Open saved work lands on `Route::Dashboard`; the test then presses T-EN-02 to reach Restore step 5".

CHANGE A1 refugium-view balance 2 balance_shown_only_when balance_node_not_reachable
CHANGE A1 refugium-node replies 1 reply_r14_tip_check
CHANGE A1 refugium-view restore_run 1 run_e34_r14_tip_check
CHANGE A1 mr-gui round_screens 4 round_entry_points round_no_call_on_mock_time walk1_n2_not_reachable_text_once_on_the_page round_screens_selectable_blocks
CHANGE A1 mr-gui restore_behaviour 2 restore_rail_six_steps rescan_ruling_offer_on_step6
CHANGE A1 mr-gui balance_behaviour 1 receive_copy_clipboard_rule
CHANGE A1 mr-gui send_behaviour 2 send_screen_builds_and_saves send_replace_writes_only_the_file_asked
CHANGE A1 mr-gui w2_receive_warns_screen 1 w2_receive_warns_on_screen
HELPER A1 mr-gui round_screens 1 balance
HELPER A1 mr-gui send_behaviour 1 to_balance
HELPER A1 mr-gui w2_receive_warns_screen 1 to_receive
HELPER A1 mr-gui monkey 1 prepare

(The two `round_screens.rs` helpers and `monkey.rs` `prepare` are not tests; the gate checks they exist, nextest does
not list them. `shell_model.rs` is a hit for `Route::Balance` too: it changes in A4 with `Route::Wallet`.)

**A2: the icon rail, the top bar, the window minimum.** An opened Refugium shows five items with T-SH-01 captions
(13 px, 88 px rail), the node mark at the foot (the built node state name beside an ice dot, an amber X or a dim
dot), the selected item marked (`accessible-checked`), Node's "Continue" returning to the screen the rail left; below
1200 px the same items move into a top bar with the node mark at its right end; window minimum 960 px; Start, Create and
Restore keep their rails. Erratum E2.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_window_min_and_top_bar (gui) | A2 | TRACE | no minimum is set and the items are not in a bar | a top bar that hides at 960 px; the rail hiding |
| scpp_rail_captions_and_targets (gui) | A2 | the five captions in the order of T-SH-01 at 13 px, rail 88 px wide; Dashboard opens the dashboard, Node the built Node screen, Plates, Signers and Settings their pages (A3); the selected item has the bright border and `accessible-checked` | the rail is absent | wrong order; an item for Start; checked only by colour |
| scpp_node_mark_states (gui) | A2 | Synced shows an ice dot, any state that needs the holder an amber X, Not connected a dim dot, each beside the built state name | stub mark is blank | one colour for every state |
| scpp_node_continue_returns (gui) | A2 | Node reached from the rail: its Continue returns to the screen the rail left | Continue goes to Start | always returning to the dashboard |
| scpp_no_rail_on_start_create_restore (gui) | A2 | Start, Create (steps 1 to 9 rail) and Restore (1 to 6) show no icon rail | the rail shows everywhere | showing it on Restore |

FILTER A2 mr-gui screens_plan_behaviour 5 scp_window_min_and_top_bar scpp_rail_captions_and_targets scpp_node_mark_states scpp_node_continue_returns scpp_no_rail_on_start_create_restore

**A3: the unbuilt pages, "How Refugium works", "Finding your way".** The dashboard header gains "How Refugium works";
Plates, Signers, Settings, the tour, the Recovery manual and the glossary open the T-NV-01 page (no crumb, T-NV-02);
Plates carries a "Recovery manual" button at its top, Settings the rows "Recovery manual" and "Glossary", "How
Refugium works" the entries "Finding your way", "Recovery manual", "Glossary" in that order; "Finding your way" shows
T-FW-01, T-FW-02 and T-FW-03 to T-FW-15 in order, no crumb.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_unbuilt_target_page (gui) | A3 | TRACE | the pages do not exist | an extra control on a rail page; Close going to the wrong page |
| scpp_finding_your_way_page (gui) | A3 | the page reached from the entry shows T-FW-01, T-FW-02, then thirteen items, each a bold name and a line, in the order T-FW-03 to T-FW-15, no crumb; Esc and Close return to "How Refugium works" | the entry opens nothing | a different item order; Close going to the dashboard |

FILTER A3 mr-gui screens_plan_behaviour 2 scp_unbuilt_target_page scpp_finding_your_way_page

**A4: the wallet frame, crumb, Esc, the stub grid, Send re-homed.** A click, Enter or Space on a stub cell opens wallet
(k, e); the wallet frame shows the crumb "All refuges › <R> › <E>" (T-SH-02) with T-SH-03, the title <R>, the
subtitle "<GLOSS e> · Main wallet" with no kind part (the kind is B3a), and marks Dashboard in the rail. The wallet's
"Send" opens the built Send screen with a fourth crumb part T-SD-01 (its body is D); "Back" (the built Back and
Cancel as one) and Esc return to wallet (k, e). Esc rules of SP-5. `Route::Wallet` and `Route::Action` are new
(SP-18 item 11); `Route::RoundReceive` goes in C2. The stub cell's label is `<W>` (ruling R1). Erratum E1.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_breadcrumb_and_esc (gui) | A4 | TRACE | Esc does nothing | Esc that skips a level; the "<R>" crumb opening the dashboard without focusing that row's first cell |
| scpp_stub_grid_opens_wallet (gui) | A4 | a click, Enter and Space each on an empty and on a funded stub cell open wallet (k, e) of that cell | the stub cell does nothing | opening only funded cells |
| scpp_wallet_frame (gui) | A4 | the frame shows "All refuges › <R> › <E>" (every part but the last a button), T-SH-03, the title <R>, "<GLOSS e> · Main wallet" ("Epoch II (epoch 2 in mr)", "Origin (epoch 0 in mr)") and Dashboard marked in the rail | the frame is empty | "Epoch I" for the first epoch; a gloss without mr's number |
| scpp_send_fourth_crumb_back (gui) | A4 | from wallet (k, e), Send shows a fourth crumb part T-SD-01 whose "<E>" part opens wallet (k, e); Back is one button and returns there; a Back with a built PSBT drops it as a field change does | Send still opens from the old route | two buttons (Back and Cancel); keeping the PSBT |
| scpp_modal_esc_closes_modal_only (gui) | A4 | with a save dialog or a close question open, Esc closes that modal and the screen stays | Esc leaves the screen | Esc closing both |

FILTER A4 mr-gui screens_plan_behaviour 5 scp_breadcrumb_and_esc scpp_stub_grid_opens_wallet scpp_wallet_frame scpp_send_fourth_crumb_back scpp_modal_esc_closes_modal_only

SP-19 changes in A4: `shell_model.rs` (`Route::Balance`, `Route::RoundReceive` become `Route::Dashboard`,
`Route::Wallet`, in `continue_place_labels` and the `Route::ALL` list).

CHANGE A4 refugium-view shell_model 1 continue_place_labels

### Phase B: the epoch rules and the wallet screen (no pin; display only)

**B1: reading a label (pure functions).** SP-2's readings of a wallet's receive label: the descriptor lookup (member
(e, 0), last part `shape k (id ...)`), the label parts and what each is (date part, floored wait, heir part), the wait
N and `<WAIT>` (`1 block` and `<n> blocks` both read; smallest block count; seconds; both joined by " or "), the epoch
date, the calendar date, the open height of a coin, floors and the unordered cases, `<DAYS TO DATE>`. Totality row:
every fixture label lands in exactly one case of the wallet screen's tables (SP-8 items 1, 2, 4, 5), and one that
fits none fails the build with a STOP (the `screens-plan-m2` and `-r1-m13` time-axis gaps are probably closed by the
calendar texts; this row proves it).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_wallet_descriptor_lookup | B1 | on a card with two refuges, wallet (1, 2) takes the descriptor whose label begins `member (2, 0) ` and whose last `; ` part is `shape 1 (id ...)`; a hidden variant (2, 1) is never the wallet; none found gives "no member" | stub returns no descriptor | taking the first receive descriptor; matching shape 0 for refuge 1 |
| scpp_label_reading_table | B1 | each fixture label gives its parts, their kinds, N, `<WAIT>`, epoch date H, calendar date, floor or not, ordered or not, exactly as SP-2 reads it: "1 block" and "52,560 blocks (...)" both read, the range after the word ignored, the smallest block count wins, a seconds label has no N, "block waits then seconds waits joined by or" in label order, "from after the year 9999" is no calendar date, the earliest of several calendar dates | stub reads every label as a date wallet with nothing | splitting a part at ` and `; reading a floor as a date; reading the plural only |
| scpp_coin_open_height | B1 | open height h plus N for a block wait, H for `from height`, the later within a part, the earliest across parts, none for a seconds label; the wallet's opening is the oldest counted output's, or with none confirmed h = blocks plus 1 | stub returns none | using the newest coin; adding N to the tip; reading the earliest lock within a part |
| scpp_days_to_date | B1 | `<DAYS TO DATE>` is `wait_text(H - blocks)` for H above blocks (waits on R2 for the equal case) | stub is empty | converting H minus blocks to days itself |
| scpp_label_reading_is_total | B1 | every fixture label (the SP-20 labels, a Build-my-own `older()` time-axis label, a `from <date>` only label, a seconds-only label, both dates) yields exactly one case of each of SP-8 items 1, 2, 4, 5; a label that fits none fails the row | stub yields no case | a silent default case |

FILTER B1 refugium-view screens_plan 5 scpp_wallet_descriptor_lookup scpp_label_reading_table scpp_coin_open_height scpp_days_to_date scpp_label_reading_is_total

**B2: d(k) and o(k), the kinds, the read job.** The seam's typed answers; the two calls per refuge in shape order at
the end of the Recheck balance job with the read's tip; a refusal never stops the read; the kind of each epoch from o
and d only; the values and tip held until the next Recheck balance read. A Receive read whose d(k), asked at its own
tip, is not the held d(k) asks o(k) at that same tip and replaces refuge k's d, o and tip with its own, as a Continue
does, so that the actions card, the Receive panel and T-WS-17 agree at once; a refusal of either is held as refused
beside the other value of that read, never beside the Recheck balance read's; a Receive read whose d did not move
asks no o and replaces nothing (Brian's ruling of 2026-11-28, option (a) of the receive-race whole-diff review M1,
superseding the `screens-plan-r2-n2` wording "a Receive read refreshes neither" for Receive). Errata: E4 text is C2's.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_deposit_epoch_at_lead_180 | B2 | TRACE | stub sends no request | `min_lead` 30 (mr's default); shape 0 for refuge 1 |
| scp_epoch_kinds_from_o_and_d | B2 | TRACE | stub kinds are all "later" | comparing heights in the GUI; off-by-one at e equal d |
| scp_epoch_reads_in_read_job | B2 | TRACE | the job makes no epoch call | calling per press instead of in the job; showing amounts before the calls end; aborting on a refusal |
| scpp_epoch_answers_three_typed | B2 | the fake's epoch, none and refused answers give d some, d none, d refused, and o likewise; no message text is read (a refusal whose text says "no receivable epoch" is still refused) | stub treats all answers as an epoch | reading mr's text to find none |
| scpp_kinds_when_d_none | B2 | d none, o = 1: epoch 0 open, 1 and later inside the lead; with o none or refused, every epoch open | stub gives "takes deposits" | giving an epoch the deposits kind with no d |
| scpp_epoch_values_until_next_recheck | B2 | the d, o and tip of the latest Recheck balance read stay in use by every screen until the next one; a Send Build does not replace them (a Build reads its own tip, SP-10, SP-11), nor a Receive read whose d(k) at its own tip is the held one (it asks no o); a Receive read whose d(k) moved replaces refuge k's d, o and tip with its own, o asked at that tip (Brian 2026-11-28); a Continue whose reads leave the action off or end on T-AC-33 replaces refuge k's d, o and tip with its own (ruling R3; plan review r2) | stub forgets the values | refreshing them on a Receive read whose d did not move; keeping the stale d (or the old o or tip beside the new d) after one whose d moved |
| scpp_no_epoch_axis_card | B2 | a card with no `after()` lock: o = d = 0 at every tip, epoch 0 takes deposits | stub gives epoch 1 | treating an absent deadline as past |

FILTER B2 refugium-view screens_plan 7 scp_deposit_epoch_at_lead_180 scp_epoch_kinds_from_o_and_d scp_epoch_reads_in_read_job scpp_epoch_answers_three_typed scpp_kinds_when_d_none scpp_epoch_values_until_next_recheck scpp_no_epoch_axis_card

**B3a: the wallet screen's content.** Header kind part and plain line (SP-8 item 1; E1 text done in A4), notes by kind
(item 2), the saved-PSBT slot left empty (F), the wait or date card (item 4), the deposits (item 5). Display only.
Its H-equal-to-`blocks` case waits on the mr fix of ruling R2, Brian 2026-11-19 (a height deadline equal to the tip is past) and the pin that carries it, as do D3's T-SD-12 and E1's T-AC-27 and T-AC-28 in that case; every row asserts H above `blocks` only, and no step builds or asserts H equal to `blocks` until that pin.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_wallet_header_subtitle | B3a | the subtitle's kind part is T-WS-01 (wait wallet with an epoch or calendar date), T-WS-02, T-WS-03, T-WS-31 for a floor, nothing (and its " · ") for neither; under it the plain line with "Show details" holding the label, or the label unfolded when the rule reads none | the subtitle has no kind | keeping " · " with no kind; hiding the label |
| scpp_wallet_notes_by_kind | B3a | exactly one note by kind: open T-WS-04 and T-WS-05, inside the lead T-WS-06; calendar T-WS-21, T-WS-22; both dates T-WS-28, T-WS-29; takes deposits or later none, except the due note T-WS-26 (a Move forward target exists) or T-WS-27 when the oldest coin is due; a floor shows no note; with d none the last sentences of T-WS-05, T-WS-06 are absent (leg of `scp_no_deposit_epoch_kinds`: the screen part) | no note | two notes at once; due note when not due; a floor note |
| scpp_wallet_cards | B3a | wait wallet with coins T-WS-07 (`<OLDEST WHEN>` = `when()` of the open height), then T-WS-24 (calendar date not reached) or T-WS-32 (calendar floor); date wallet T-WS-09 or T-WS-23 or T-WS-30; no counted output T-WS-10; T-WS-08 never | no card | showing T-WS-08; the card after a floor |
| scpp_wallet_deposits | B3a | the lead T-WS-11 (T-WS-34 for an ordered `from` heir lock, T-WS-33 for a calendar floor) then T-WS-12 or T-WS-25 only with an epoch or calendar date; one row per counted output newest first, T-WS-13 or T-WS-14, a seconds or floor row reading `<AMOUNT>` alone; amounts are `<CONFIRMED>` (1 or more confirmations) and `<UNCONFIRMED>` | no deposits | oldest-first order; summing unconfirmed into confirmed |
| scpp_wallet_texts_on_screen (gui) | B3a | each T-WS text of the cases above is found once on the real wallet screen, verbatim (the pin the TRACE rows' constants do not give) | the screen shows nothing | a text only in the model |
| scp_wait_is_shortest_part | B3a | TRACE | stub shows no deposit row | the longest part; the sum of parts |
| scp_seconds_wait_has_no_open_height | B3a | TRACE | stub shows T-WS-07 | inventing an open height for seconds |
| scp_coin_opening_no_confirmed | B3a | TRACE | stub shows no card | h = tip instead of blocks plus 1 |

FILTER B3a refugium-view screens_plan 7 scpp_wallet_header_subtitle scpp_wallet_notes_by_kind scpp_wallet_cards scpp_wallet_deposits scp_wait_is_shortest_part scp_seconds_wait_has_no_open_height scp_coin_opening_no_confirmed
FILTER B3a mr-gui screens_plan_behaviour 1 scpp_wallet_texts_on_screen

**B3b: the actions card.** The four buttons with their line or off reason (SP-8 table, every off control at 0.5), the
foot T-WS-15, mr's panel once under the buttons when d is refused. A press of Send opens Send (A4); presses of
Receive, Refresh the wait and Move forward are wired in C2 and E1 (until then they do nothing; the build is not
shipped between steps).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_actions_table | B3b | for each of the four buttons, every precondition met (on, its line T-AC-03, T-AC-04, T-AC-06 or T-AC-07) and each violated alone (off, with its reason: the panel's text, T-WS-16, T-SD-10, T-WS-19, T-WS-20, the built taproot and no-any-time texts, T-AC-05, T-AC-34, T-AC-08) | every button is off with no reason | an on button with one precondition missing; the d none and "not d(k)" reasons swapped |
| scpp_actions_card_layout (gui) | B3b | the buttons in the order Receive, Send, Refresh the wait, Move forward, each with its line or reason beside it, then T-WS-15; off controls at 0.5 | no card | the reason below instead of beside |
| scp_receive_off_outside_deposit_epoch (gui) | B3b | TRACE | Receive has no reason | opening wallet (0, 1) from T-WS-17 |
| scp_move_forward_off_one_epoch | B3b | TRACE | Move forward is on | an epoch-axis card shown off |
| scp_refresh_off_date_wallet | B3b | TRACE | Refresh is on | any other date wallet showing T-AC-05 instead of T-AC-34 |
| scp_deposit_epoch_refused_kinds (gui) | B3b | TRACE | no T-WS-19 | showing a kind note; mr's panel twice |

FILTER B3b refugium-view screens_plan 3 scpp_actions_table scp_move_forward_off_one_epoch scp_refresh_off_date_wallet
FILTER B3b mr-gui screens_plan_behaviour 3 scpp_actions_card_layout scp_receive_off_outside_deposit_epoch scp_deposit_epoch_refused_kinds

### Phase C: Receive (class B at C2)

**C1: the picker and the dashboard's Receive button.** The header's Receive button (second of three stacked buttons,
How Refugium works third) opens the picker (T-RC-01, T-RC-02, one row per refuge in grid row order, Cancel); choosing
a row opens wallet (k, d(k)) with Receive pressed (the press itself is C2); one refuge skips the picker; d none or
refused opens the picker with its one greyed row; without a read with amounts Receive is disabled with the panel's
text.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_picker_rows | C1 | each row's text by wallet kind: T-RC-03 (date, epoch date), T-RC-07 (calendar), T-RC-09 (both dates), T-RC-12 (wait with an epoch date, a height floor or any `from` heir lock), T-RC-08, T-RC-10, T-RC-11, T-RC-05, T-RC-06; d none greys the row with T-SD-10, d refused with T-WS-19; T-RC-04 never | stub rows are empty | using T-RC-04; an enabled greyed row |
| scpp_picker_choose (gui) | C1 | choosing a row opens wallet (k, d(k)) with Receive pressed set; Cancel and Esc close the picker only | choosing does nothing | opening wallet (k, 0) |
| scpp_dashboard_header_buttons (gui) | C1 | three stacked buttons: Recheck balance (the only one with the bright border), Receive, How Refugium works; with no read with amounts Receive is disabled and its reason is the panel's text | Receive is absent | Receive enabled with no read |
| scpp_picker_none_row (gui) | C1 | one refuge with d none: Receive opens the picker with one greyed row reading T-SD-10; with d refused, T-WS-19 | Receive opens a wallet | opening wallet (0, d) with no d |
| scp_label_parts_split_date | C1 | TRACE | stub row empty | splitting a part at ` and `; reading a floor's date |
| scp_coin_opening_oldest | C1 | TRACE | stub shows the newest coin | opening the whole wallet by the newest coin |

FILTER C1 refugium-view screens_plan 3 scpp_picker_rows scp_label_parts_split_date scp_coin_opening_oldest
FILTER C1 mr-gui screens_plan_behaviour 3 scpp_picker_choose scpp_dashboard_header_buttons scpp_picker_none_row

**C2: Receive here and the hand-out.** The actions card's Receive scrolls to the section, focuses its button, and
presses it when no address shows; the section (heading T-RH-01, button T-RH-02, read-only box or T-RH-03, Copy, the
amber lines, T-RB-06, mr's panel); the hand-out request of SP-9 for wallet (k, d(k)); T-RH-04 to T-RH-06 with the wallet
named; Recheck balance on a wallet that shows an address runs the Balance read then the Receive read (one press, two
jobs); the address stays until the next Receive read or the holder leaves. `Route::RoundReceive` is removed. Erratum
E4. Plan leg: `scp_receive_hands_out_deposit_epoch` (SP-9 "shape k (`None` for 0)", SP-2's member lookup; the Rule cell pins only
refuge 0). Fixture: a card with two refuges, d(0) = 2, d(1) = 3, wallet (1, 3). Command: the row's filter. Decisive output: the
AddressRequest has `shape` Some(1) and `epoch` 3. State at the RED: the stub request has `shape` None. Catches: a shape fixed
at 0. The RED commit appends the leg to the row's TRACE Rule cell, the Quote cell unchanged (`screens-plan-r1-m11-refuge-1-rows`).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_header_receive_picker (gui) | C2 | TRACE | the one-refuge Receive opens nothing | starting the read only after the click |
| scp_receive_hands_out_deposit_epoch | C2 | TRACE and its refuge 1 leg | the stub request has epoch 0 | epoch 0 (the built Q-27); `accept_deadline` true |
| scpp_receive_section (gui) | C2 | the section's order is heading, T-RH-02 button, box, Copy, amber lines (the built signer trailer and no-signer text; "Checked, not every seat tied" verify's last line), T-RB-06, mr's panel; when Receive is off the section shows the off reason instead of button and box | no section | T-RB-06 shown with no address; mr's panel above the box |
| scpp_receive_scroll_focus_press (gui) | C2 | the actions card's Receive scrolls to the section, focuses T-RH-02 and presses it only when no address shows | the press does nothing | pressing again when an address shows |
| scpp_receive_state_texts | C2 | no unused address T-RH-04, addresses disagree T-RH-05 and no member T-RH-06 each name the wallet `<W>` ("Owner and heir or emergency key, Origin") | stub texts empty | the built "Origin epoch" text |
| scpp_recheck_reruns_receive | C2 | with an address shown, one Recheck balance press runs the Balance read then, when it ends with amounts, the Receive read for the same wallet; the button stays dimmed until the second ends | the second job never runs | running the Receive read after a read without amounts |
| scpp_recheck_reruns_receive_on_screen (gui) | C2 | the wallet screen has its own Recheck balance button (T-RB-06 tells the holder to press it); with an address shown, one press runs the Balance read then the Receive read for the same wallet (the last Core call is `getreceivedbyaddress`) | no button on the wallet screen; the press never sets the chain (the Receive read never follows) | a press with no address showing |
| scpp_receive_address_stays | C2 | the address stays across a Balance read that does not re-run Receive and goes when the holder leaves the screen | the address vanishes | clearing it on every read |
| scpp_r14_receive_buttons | C2 | a Syncing reply to T-RH-02's Receive read names "Show the next address" | the name is "Refresh" | one fixed name |

FILTER C2 refugium-view screens_plan 5 scp_receive_hands_out_deposit_epoch scpp_receive_state_texts scpp_recheck_reruns_receive scpp_receive_address_stays scpp_r14_receive_buttons
FILTER C2 mr-gui screens_plan_behaviour 4 scp_header_receive_picker scpp_receive_section scpp_receive_scroll_focus_press scpp_recheck_reruns_receive_on_screen

SP-19 changes in C2: `balance_support/mod.rs` 33-35 and 64 (T-RH forms with the fixture's `<W>`),
`round_screens.rs` (9 `Route::RoundReceive` sites: a Receive read is reached through the wallet screen's T-RH-02),
the Receive rows of `reply_r14_tip_check` and `run_e34_r14_tip_check`.

CHANGE C2 mr-gui dashboard_behaviour 1 receive_renders_every_state

### Phase D: Send in the new shell (class B at D2, D3)

**D1: the From card and the texts.** The lead T-SD-02 heads the screen; the From card T-SD-03 with the member's plain
line and "Show details" (or the label unfolded), T-SD-04, one line T-SD-05 per hidden variant member holding counted
coins; the everything label T-SD-06; the same-coins line T-SD-07; the coins-gone text T-SD-08. Erratum E7 (first part).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_texts_q18 | D1 | TRACE (plus, per `screens-plan-r1-m10-text-pin-rows`, the screen finds T-SD-07 after a save in `scpp_send_texts_on_screen`) | the constants are the old text | "may" kept |
| scpp_send_from_card | D1 | the From item is a fixed card, not a list: T-SD-03, the plain line and "Show details" holding the label, T-SD-04; a variant member (2, 1) with counted coins adds one T-SD-05 line, one with none adds none | the card is a list | listing hidden variants as spend sources |
| scpp_send_texts_on_screen (gui) | D1 | T-SD-01, T-SD-02, the T-SD-06 choice and, after a save, T-SD-07 are on the real screen | the old texts show | a text only in the model |

FILTER D1 refugium-view screens_plan 2 scp_texts_q18 scpp_send_from_card
FILTER D1 mr-gui screens_plan_behaviour 1 scpp_send_texts_on_screen

SP-19 changes in D1: `send.rs` 361-362 (`send_from_none`), `send_support/mod.rs` 42 and 45 (helper constants).

CHANGE D1 refugium-view send 1 send_from_none

**D2: the change goes to the deposit epoch.** The change request of SP-10: wallet (k, c), c = max(e, d(k)), `epoch` c,
`change` true, `shape` k, `guards.min_lead` 180, `guards.accept_deadline` false, Build's own tip and an epoch call
after Build's tip call; d refused with change needed stops Build before any hand-out; the everything choice builds
without d. Errata E7 (rest). Plan leg: `scp_send_change_in_deposit_epoch` (SP-10 "`shape` k (`None` for 0)"): fixture a card with two refuges, d(1) = 3,
Build from wallet (1, 1); decisive output: the change AddressRequest has `shape` Some(1), `epoch` 3, `change` true; RED state:
`shape` None; catches a shape fixed at 0; the RED commit appends it to the row's TRACE Rule cell.
Anchor-only cards (`screens-plan-m1`): the build follows the spec (d(k)); recorded in FOLLOWUPS, not decided here.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_send_change_in_deposit_epoch | D2 | TRACE and its refuge 1 leg | the request has epoch 0 (Q-20 at 331d9c50) | `epoch` = e; `epoch` = d with e above it |
| scp_send_change_d_refused | D2 | TRACE | the stub sends an AddressRequest | falling back to epoch e when d is refused |
| scpp_send_change_everything_no_change | D2 | with the everything choice on, Build sends no epoch call and no change request and builds as built (no change) | the stub always asks for change | asking d when nothing needs change |
| scp_send_change_refusal_is_not_fallback | D2 | TRACE, asserting the one AddressRequest sent has epoch 2 | the one AddressRequest has epoch 0 (Q-20 at 331d9c50) and no epoch call is made | a retry at epoch e after the refusal; D3's GREEN commit runs it again against D3's planted mutant, treating any refusal as "no epoch" |
| scpp_send_change_mark_stays | D2 | the change mark reads the built "Change, back to this Refugium"; Back and every state text are the built ones with the wallet named (T-RH-04 to T-RH-06) | the mark is empty | a new change mark text |

FILTER D2 refugium-view screens_plan 5 scp_send_change_in_deposit_epoch scp_send_change_d_refused scpp_send_change_everything_no_change scpp_send_change_mark_stays scp_send_change_refusal_is_not_fallback

SP-19 changes in D2: `send.rs` and `regtest_send.rs` change-address rows (`epoch` becomes max(e, d(k)) of the
fixture; unchanged values where both are 0; a fake `first_receivable_epoch` answers an epoch d), the Build row of
`reply_r14_tip_check` ("Build PSBT").

CHANGE D2 refugium-view send 4 send_change_address send_change_stays_in_its_refuge send_change_no_shape_part send_change_drops_psbt
CHANGE D2 refugium-view regtest_send 1 regtest_send_change_stays_in_its_refuge

**D3: the change fallback.** When d is none the first Build stops before any hand-out and shows the amber block
between Fee rate and Build (T-SD-09, T-SD-10, then T-SD-11 or T-SD-12; calendar T-SD-16, T-SD-17; both dates T-SD-18,
T-SD-19; calendar floor T-SD-20; height floor T-SD-21 with no sentence or tick), the typed sentence (open) or tick box
(inside the lead), T-SD-14 or T-SD-15 beside Build while off; the next Build reads d, o and tip again.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_send_change_fallback | D3 | TRACE | no block is shown | `accept_deadline` true on the first Build; keeping the acknowledgement across Back |
| scpp_fallback_next_build_cases | D3 | the next Build reads d and o again: d still none and e of the same kind asks for the change of (k, e) with `accept_deadline` true; e of the other kind redraws the block unacknowledged and stops; d now present drops the block and applies the Change rule | Build never re-reads | reusing the first Build's d |
| scpp_fallback_texts_calendar | D3 | the body text by case: calendar date T-SD-16 or T-SD-17, both dates T-SD-18 or T-SD-19 (an open e with a `from height` lock reached uses T-SD-18; with none reached the calendar texts), a calendar floor T-SD-20, a height floor T-SD-21; each date text names `<DATE>` and no height | one text for every case | showing a height with a calendar date |

FILTER D3 refugium-view screens_plan 3 scp_send_change_fallback scpp_fallback_next_build_cases scpp_fallback_texts_calendar

### Phase E: Refresh the wait and Move forward (class B at E2, E3)

**E1: step 1 ("What changes").** The two action screens from the wallet's buttons (and T-AC-20 from the block):
crumb T-AC-01 or T-AC-02, stepper T-AC-10, the lead, T-AC-09 with unconfirmed coins, the acknowledgement block (refresh
only: open = typed sentence, inside the lead = tick box, takes deposits or later none; calendar and both-dates texts),
Fee rate, the box T-AC-13 to T-AC-16, Cancel and Continue (Continue's on/off rule; its press is E2). The target:
Refresh = wallet (k, e); Move forward = (k, d(k)) when e is below d, else (k, e + 1).

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_refresh_open_needs_sentence | E1 | TRACE | Continue is on | case-sensitive or whitespace-exact match |
| scp_refresh_inside_lead_needs_tick | E1 | TRACE | a text field shows | a tick box for an open epoch |
| scp_move_forward_target | E1 | TRACE | target is always e | target d for e above d |
| scp_no_deposit_epoch_kinds (gui) | E1 | TRACE | the block is shown for d none without its field | showing T-AC-19 or T-AC-20 with no d |
| scp_label_parts_floor | E1 | TRACE (its change-fallback legs are D3's already green) | no floor card | a floor opening a coin by itself |
| scp_label_parts_both_dates | E1 | TRACE | both-dates texts absent | one date only |
| scpp_action_step1_layout (gui) | E1 | top to bottom: the lead (T-AC-11 or T-AC-12), T-AC-09 when it applies, the acknowledgement block (refresh only), Fee rate, the box T-AC-13 with T-AC-14, T-AC-15, T-AC-16, Cancel and Continue; Cancel and Esc return to wallet (k, e) keeping nothing | no screen | the box above the fee field; Move forward showing a block |
| scpp_ack_texts_calendar | E1 | an open calendar epoch shows T-AC-35 (T-AC-39 with both dates), an inside-the-lead one T-AC-36, T-AC-37, T-AC-38 (T-AC-40, T-AC-41, T-AC-42 with both dates); the typed sentence T-AC-22 is the same | one text for all | height words with a calendar date |
| scpp_typed_match_rules | E1 | the field matches T-AC-22 after trimming and collapsing white space and ignoring Unicode letter case; paste is allowed; the field is empty and the tick unticked on every open; T-AC-23 until it matches, T-AC-24 after; T-AC-25 or T-AC-29 beside Continue while off | no match logic | ASCII-only lower-casing |
| scpp_continue_off_reasons | E1 | Continue is on when the fee rate is accepted, the block is satisfied and no job runs; otherwise off with the first of: the running job's line, T-AC-25 or T-AC-29, the Fee rate refusal | always on | the fee refusal shown before the block's |
| scpp_action_buttons_open_step1 (gui) | E1 | the wallet's Refresh the wait and Move forward open step 1 of their action; T-AC-20 opens Move forward's step 1 for this wallet | the buttons do nothing | the T-AC-20 opening Refresh |

FILTER E1 refugium-view screens_plan 8 scp_refresh_open_needs_sentence scp_refresh_inside_lead_needs_tick scp_move_forward_target scp_label_parts_floor scp_label_parts_both_dates scpp_ack_texts_calendar scpp_typed_match_rules scpp_continue_off_reasons
FILTER E1 mr-gui screens_plan_behaviour 3 scp_no_deposit_epoch_kinds scpp_action_step1_layout scpp_action_buttons_open_step1

**E2: Continue's Build job.** One Build job (the built job, UI 12.3 order) with the target's hand-out (Receive's steps 1
to 4 on the target wallet, `epoch` the target's, slot 0, shape k, `change` false, `guards.min_lead` 180,
`accept_deadline` true exactly for a refresh of an open or inside-the-lead epoch), `walletcreatefundedpsbt` with every
confirmed output of (k, e) as inputs and one output of their sum, `subtractFeeFromOutputs` [0], no change address and
no `getaddressinfo`; first the tip and d, o again; a changed kind or target stops before any hand-out, redraws step 1
with the acknowledgement cleared and shows T-AC-33, and its d, o and tip replace refuge k's held values (SPEC SP-7; plan review r2, Brian 2026-11-19); a refusal leaves step 1 with its text and fields. Erratum E8 in E3.
When Continue's reads leave the action off (d moved to none or refused since step 1), Build stops before any hand-out, leaves step 1 and shows wallet (k, e) drawn for the new read (its d, o and tip now replace refuge k's held values for every screen until the next Recheck balance read), the action's button off with its own off reason (T-SD-10 or T-WS-19) and no T-AC-33 (ruling R3, Brian 2026-11-19, revised). This check comes before the changed-kind-or-target check: when it applies, that check does not and T-AC-33 does not show. Refresh the wait is off only for d refused (SPEC SP-11's table); with d none it stays on and Continue goes on to the kind check.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_refresh_accept_deadline_only_when_acknowledged | E2 | TRACE | `accept_deadline` false | true for epoch 2 (the deposit epoch); handing out before Continue |
| scp_continue_rereads_kind | E2 | TRACE | no re-read | trusting step 1's kind |
| scp_action_psbt_call | E2 | TRACE | the call has a change address | unconfirmed or variant outputs as inputs; `add_inputs` true |
| scp_r14_names_pressed_button | E2 | TRACE | button name "Refresh" | one name per job kind |
| scpp_continue_target_hand_out | E2 | Move forward from (0, 0) with d = 2 sends its hand-out for epoch 2, from (0, 2) for epoch 3; a refresh sends its own epoch; every request has slot 0, shape k (Some(1) for refuge 1), change false, min_lead 180 | stub sends nothing | epoch e + 1 for e below d |
| scpp_continue_refusal_keeps_step1 | E2 | an mr refusal or error leaves step 1 with that state's text under the buttons, its fields and the acknowledgement kept | step 1 is cleared | clearing the acknowledgement on a refusal |
| scpp_continue_action_off_to_wallet | E2 | Move forward from (0, 1) with d = 2 at step 1 and d none at Continue's calls, and a refresh of (0, 1) with d refused at Continue's calls: no AddressRequest is sent, wallet (0, 1) shows for the new read, the action's button is off with its own off reason (T-SD-10 for d none, T-WS-19 for d refused) and T-AC-33 is not shown; then Back to the dashboard and wallet (0, 1) opened again: Move forward is still off with T-SD-10 (Continue's values replaced refuge 0's held values, SP-7); and a refresh of (0, 1) with o = 1, d = 2 at step 1 (inside the lead, the tick box ticked) and o = 1, d none at Continue's calls does not leave step 1: Refresh the wait stays on (SPEC SP-11: off only for d refused), epoch 1 is inside the lead at both reads (SP-2 "Kinds when d(k) is none"), so Build sends the AddressRequest for epoch 1 with `accept_deadline` true and T-AC-33 is not shown | Build hands out to step 1's target | staying on step 1; the button left on; T-AC-33 shown on the wallet; the wallet opened again shows Move forward on; treating d none as off for a refresh |
| scpp_continue_kind_changed_replaces_held | E2 | refresh of wallet (0, 1) with o = 1, d = 2 at step 1 and o = 2 at Continue's calls (T-AC-33 shows, as `scp_continue_rereads_kind`); then step 1 left for wallet (0, 1) and Refresh the wait pressed again: step 1 shows the typed-sentence block (open) for o = 2, and its Continue, with the sentence typed and o = 2 at Continue's calls, sends the AddressRequest and T-AC-33 is not shown (Continue's values replaced refuge 0's held values, SP-7) | Continue keeps the held values | the step 1 opened again drawn for o = 1; T-AC-33 shown on the second Continue |

FILTER E2 refugium-view screens_plan 8 scp_refresh_accept_deadline_only_when_acknowledged scp_continue_rereads_kind scp_action_psbt_call scp_r14_names_pressed_button scpp_continue_target_hand_out scpp_continue_refusal_keeps_step1 scpp_continue_action_off_to_wallet scpp_continue_kind_changed_replaces_held

**E3: step 2 ("Save for signing") and the way back.** The built Review lines with the one output marked T-AC-30, mr's
panel with every line the hand-out printed (M-03, M-04 for an open epoch, M-06 inside the lead, M-08 for the deposit
epoch), "Save unsigned PSBT…" (built dialog); after a save: the built "Saved to <path>.", under it T-SD-07 and the
button T-AC-31 (the T-PN-07 line is F's); before a save T-AC-32 and Esc return to step 1 with fields and
acknowledgement kept and the PSBT dropped; after a save T-AC-31 and Esc open wallet (k, e). Erratum E8.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_action_step2_review | E3 | the Review shows outputs, fee, inputs and "Not signed", the single output marked T-AC-30 not the change mark, and mr's panel lines of the hand-out | no review | the change mark on the output |
| scpp_action_save_lines | E3 | after a save: "Saved to <path>.", T-SD-07, T-AC-31; before a save T-AC-32 returns to step 1 keeping fields and acknowledgement and dropping the PSBT; Esc does the same; after a save T-AC-31 and Esc open wallet (k, e) | no buttons | keeping the PSBT after T-AC-32 |
| scpp_walk_refresh (gui) | E3 | the walk: dashboard, stub cell, wallet, Refresh the wait, typed sentence, Continue, Save, T-AC-31, wallet, with the scripted core | no route | a route that skips the save |

FILTER E3 refugium-view screens_plan 2 scpp_action_step2_review scpp_action_save_lines
FILTER E3 mr-gui screens_plan_behaviour 1 scpp_walk_refresh

### Phase F: the saved-PSBT notes (waits on the notes erratum)

SP-12 says the note is a record (kind 0x000B, home tier 2) in the Refugium's save item with a 131,072-byte budget. The
owed erratum changes where notes live (a separate encrypted fixed-size file). Nothing in F is built until it is
written; **every row, byte list and budget below is the spec's today and is replaced by the erratum's**, and every
step that touches wallet notes sits here: B3a's slot, D and E's after-save lines (T-PN-07), the wallet screen's
T-PN notes. Then the same RED-first steps. Errata E9 and E11. FOLLOWUPS: `screens-save-note-kind` (SP-22) closes at F1.

**F1: the note record and the budget.** Rows scp_saved_note_record and scp_saved_note_budget.

**F2: the lifecycle, the texts and the screen.** Rows scp_saved_note_lifecycle, scp_saved_note_not_on_plates and scpp_note_texts.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scp_saved_note_record | F1 | TRACE | no record | a digest of the inputs; kind other than 0x000B |
| scp_saved_note_budget | F1 | TRACE | every note is kept | counting only this item's notes |
| scp_saved_note_lifecycle | F2 | TRACE | no note | removing a note on a read that lists the inputs |
| scp_saved_note_not_on_plates (gui) | F2 | TRACE | T-PN-06 never shows | showing it with no notes; repeating it per note |
| scpp_note_texts | F2 | the heading T-PN-01, T-PN-02 or T-PN-03 and body T-PN-04 or T-PN-05, newest first, "Dismiss"; the amount is the PSBT's payee output (Send) or its one output (refresh, move), after the fee (`screens-plan-r1-m5-note-amount`, ruled in the erratum); T-PN-07 on the line under "Saved to <path>." and no note shown | no texts | showing the unkept note |

FILTER F1 refugium-view screens_plan 2 scp_saved_note_record scp_saved_note_budget
FILTER F2 refugium-view screens_plan 2 scp_saved_note_lifecycle scpp_note_texts
FILTER F2 mr-gui screens_plan_behaviour 1 scp_saved_note_not_on_plates

### Phase G: the owed regtest rows and the whole walk

**G1.** The four `lock-kind-*` lines are checked on a real node: regtest (R4), Core 31.1, `scripts/regtest.sh`'s
`EXPECT_310100` raised by 4 and its Core 31.1 `FILTER` widened to `(test(/^regtest_/) | test(/^scpp_regtest_/)) - test(=regtest_core26_checks_pass)`, since the rows' names begin `scpp_` (Core 26.0's `EXPECT_260000` and `FILTER` unchanged: the new rows run on 31.1 only). Each
RED plants, in the shipped computation, the mutant its row's "catches" cell names and fails for the reason its "RED
fails because" cell gives: `scpp_regtest_coin_opening` the off-by-one the lock-kind report names (the opening at
h + N minus 1), failing at `testmempoolaccept` of the heir spend at the named height; `scpp_regtest_refresh_recompute`
a card value carried from the read before the refresh; `scpp_regtest_height_floor` the earlier of h + N and the
floor, on a fixture whose floor is later than h + N; `scpp_regtest_unordered` one lock's text only. GREEN is the
shipped computation. Then `scpp_walk_start_to_finish`: Restore,
Open your Refugium, dashboard, stub cell, wallet, Receive here, Send, Back, Refresh, with the scripted core, one test.

| row | step | expected | RED fails because | catches |
|---|---|---|---|---|
| scpp_regtest_coin_opening | G1 | on a funded 3of5-2heirs card (older(65535), after(1260000)) and a Build-my-own card: T-WS-07, the T-WS-13 rows, T-RC-12 and T-WS-34 name heights X such that `testmempoolaccept` (which judges the next block, tip + 1) of an heir spend succeeds with the tip at X - 1 and fails with the tip at X - 2 for a block wait (BIP 68: final in block h + N), and succeeds with the tip at X and fails with the tip at X - 1 for a `from height` lock (`IsFinalTx`: nLockTime below the block's height) | the planted h + N minus 1 is accepted | opening one block early |
| scpp_regtest_refresh_recompute | G1 | after refreshing the oldest coin the next read's T-WS-07 names the next-oldest coin's opening (no carried value) | the old value stays | caching the card |
| scpp_regtest_height_floor | G1 | the S2 label: the open height is the later of h + N and the floor; T-WS-34, T-SD-21 | opens at h + N | the earlier of the two |
| scpp_regtest_unordered | G1 | the B1, B2 and S4 cards: both texts while unreached, the one answer after each lock is reached (a date in the past at creation, a height ahead) | one text only | picking one lock |
| scpp_walk_start_to_finish (gui) | G1 | the walk above, each screen found by its title and each step's route | a step is missing | a route that never leaves a screen |

FILTER G1 refugium-view regtest_screens 4 scpp_regtest_coin_opening scpp_regtest_refresh_recompute scpp_regtest_height_floor scpp_regtest_unordered
G1's RED and GREEN command for these four rows (Core 31.1 from `ci/regtest/get-core.sh 31.1`; without `RW_REQUIRE_BITCOIND=1` a missing node passes): `RW_BITCOIN_BIN=<core 31.1 bin dir> RW_REQUIRE_BITCOIND=1 RW_CORE_VERSION=310100 cargo nextest run --locked -p refugium-view --features test-regtest --run-ignored only --test regtest_screens -E 'test(=scpp_regtest_coin_opening) | test(=scpp_regtest_refresh_recompute) | test(=scpp_regtest_height_floor) | test(=scpp_regtest_unordered)'`, expected "4 tests run, 4 failed" at RED; then `scripts/regtest.sh <core 31.1 bin dir>` at GREEN.
FILTER G1 mr-gui screens_plan_behaviour 1 scpp_walk_start_to_finish

## UI spec errata (SP-17): where each is applied

| erratum | step | note |
|---|---|---|
| E1 | A4 | wallet screen subtitle gloss |
| E2 | A2 | §6 "This round" |
| E3 | A1 | "Balance" becomes "the dashboard"; step 6's button |
| E4 | C2 | Receive hands out wallet (k, d(k)) |
| E5 | A1 | every "Refresh" naming Balance's or Receive's read button (`screens-plan-r1-m9-ui-spec-refresh-errata`: find them at the build's base) |
| E6 | A1 | R14 button list (Build PSBT and Continue are exercised in D2 and E2) |
| E7 | D1 (labels) and D2 (change sentence) | |
| E8 | E3 | |
| E9 | F2 | waits on the notes erratum |
| E10 | P1 | |
| E11 | F1 | waits on the notes erratum; also the kind-0x000B reservation (`screens-plan-r1-m8-kind-0x000b-collision`) |
| E12 | P1 | |

## FOLLOWUPS: each owed-to-build line and the commit that closes it

| entry | closed by |
|---|---|
| lock-kind-coin-opening | GREEN G1 (`scpp_regtest_coin_opening`; B1's `scpp_coin_open_height` is its unit form) |
| lock-kind-refresh-recompute | GREEN G1 (`scpp_regtest_refresh_recompute`) |
| lock-kind-height-floor | GREEN G1 (`scpp_regtest_height_floor`) |
| lock-kind-unordered | GREEN G1 (`scpp_regtest_unordered`) |
| screens-plan-r2-m7-continue-action-off-screen | GREEN E2 (`scpp_continue_action_off_to_wallet`, ruling R3) |
| screens-plan-r1-m4-days-to-date-zero | the B3a commit made once the pin carries the mr fix of ruling R2, Brian 2026-11-19 |
| screens-save-note-kind (SP-22) | GREEN F1 |

**Deferred minors, owned by the screens-plan build (listed, with the step each most naturally meets; not planned,
ruling R5):** `screens-plan-m1-no-deadline-change-epoch` (D2), `screens-plan-m2-time-axis-height-texts` (B1, the
totality row), `screens-plan-r1-m1-current-lead-claim` (spec wording), `screens-plan-r1-m2-picker-refused-row-text` (C1),
`screens-plan-r1-m3-recheck-receive-after-rollover` (C2), `screens-plan-r1-m4-days-to-date-zero` (planned: the table above),
`screens-plan-r1-m5-note-amount` (F2), `screens-plan-r1-m6-target-exists-test` (B3b), `screens-plan-r1-m7-refresh-target-reuses-shown-address` (E2),
`screens-plan-r1-m8-kind-0x000b-collision` (F1), `screens-plan-r1-m9-ui-spec-refresh-errata` (A1),
`screens-plan-r1-m10-text-pin-rows` (D1, B3a: the on-screen rows), `screens-plan-r1-m11-refuge-1-rows` (C2, D2 legs),
`screens-plan-r1-m12-finding-your-way-texts` (A3), `screens-plan-r1-m13-time-axis-texts-more` (B1),
`screens-plan-r1-m14-anchor-only-regrade` (closed), `screens-plan-r1-n1-t-ac-01-source` (spec wording),
`screens-plan-r1-n2-stop-status-line` (spec wording), `screens-plan-r1-n3-lead-in-blocks` (spec wording),
`screens-plan-r1-n4-fake-answer-shape` (closed), `screens-plan-r2-m1-d-some-o-refused-cell` (B2),
`screens-plan-r2-m2-mixed-label-distinct-waits` (B1), `screens-plan-r2-m3-one-block-label-singular` (B1),
`screens-plan-r2-m4-picker-refused-row-no-reason` (C1), `screens-plan-r2-m5-stale-d-vocabulary` (spec wording),
`screens-plan-r2-m6-order-cells-first-that-applies` (B3b), `screens-plan-r2-m7-continue-action-off-screen` (planned: the table above),
`screens-plan-r2-n1-w3e-forms-row-name` (P1), `screens-plan-r2-n2-until-next-recheck-read` (B2). From the plan review r1 (Opus, 2026-11-19; also deferred minors): `screens-plan-plan-r1-m1` (E2), `screens-plan-plan-r1-m2` (D2), `screens-plan-plan-r1-m3` (B2, B3: the stub rule), `screens-plan-plan-r1-m4` (plan wording, R2), `screens-plan-plan-r1-m5` (B3a), `screens-plan-plan-r1-m6` (F1), `screens-plan-plan-r1-m7` (spec wording, D2), `screens-plan-plan-r1-m8` (the CHANGE lines of each step), `screens-plan-plan-r1-n1` (plan wording), `screens-plan-plan-r1-n2` (spec wording, P1). From the plan review r2 (Sonnet, 2026-11-19; also deferred minors): `screens-plan-plan-r2-m1` (B2), `screens-plan-plan-r2-m3` (G1's command), `screens-plan-plan-r2-m4` (B3a, G1), `screens-plan-plan-r2-n1` (G1's expected line). From the plan review r3 (Opus, final, 2026-11-19): owed-to-build `screens-plan-plan-r3-i1` (G1), `screens-plan-plan-r3-i2` (D2), `screens-plan-plan-r3-i3` (E2), `screens-plan-plan-r3-i4` (A1); deferred minors `screens-plan-plan-r3-m1`, `screens-plan-plan-r3-m2`, `screens-plan-plan-r3-m3`, `screens-plan-plan-r3-m4`, `screens-plan-plan-r3-m5`, `screens-plan-plan-r3-m6`, `screens-plan-plan-r3-n1`, `screens-plan-plan-r3-n2`, `screens-plan-plan-r3-n3`, `screens-plan-plan-r3-n4`. From the lock-kind sweep (also deferred minors): `lock-kind-relative-due-off-by-one` and `lock-kind-blocks-due-boundary` (a block wait is due at tip h + N - 1, BIP 68; B1's `scpp_coin_open_height` and G1's `scpp_regtest_coin_opening`, whose RED is the h + N - 1 test, settle it; if the real node says the spend is allowed one block earlier than the text, the text is the build's defect), `lock-kind-date-reached-two-dates` (B3a; Build-my-own only, the texts name both dates). A case one of them
leaves open that the build reaches is a STOP for the coordinator, not a choice.

## Tests that change (SP-19), by step

Each listed test is rewritten in the RED commit of the phase that changes its behaviour; none is deleted; re-bless only
changed goldens, in their own commit (P1's screenshots; the dashboard goldens are the grid plan's). SP-19's line
numbers are at 9eb7c616; the plan names the tests (CHANGE and HELPER lines above). Rules by SP-19 row:
`balance_support/mod.rs` constants: A1 (T-RB), C2 (T-RH); `balance.rs`: A1; `round_screens.rs` constants and routes: A1,
`Route::RoundReceive` sites: C2; `shell_model.rs`: A4; `send.rs`, `send_support/mod.rs` text constants: D1, change rows:
D2; `restore_behaviour.rs`, `balance_behaviour.rs`, `restore_run.rs`, `monkey.rs`, `send_behaviour.rs` step 6
presses: A1; `reply_r14_tip_check` and `run_e34_r14_tip_check`: A1, C2, D2, E2 by row; the 14 wait-form tests and the
six goldens: P1.

## Coverage map

`design/PLAN_screens_plan-coverage.tsv`: columns spec line, section, quote, rows or owner. Every normative sentence of
SP-2 to SP-14, SP-17, SP-19, SP-20 and SP-23 has a line (a spec row, a plan row or `NOT:<owner>`); each SP-14 text id has
a line; each SP-17 erratum and each SP-19 row has a line. The map assigns rows per spec bullet and per text id, not
per clause; the gate checks each quote occurs in the spec on its recorded line, each row exists in the spec or this plan
and every spec row is used.

## Gates

`scripts/plan-screens-gate.sh` (env `PLAN SPEC COV FOLLOWUPS`; no docs file name is written in any script,
`ci/code-docs-check.sh`). Modes: `static` (the spec gate and its self-test; `scripts/plan-screens-check.py`: rows,
FILTER, CHANGE and HELPER lines against the spec and the current tests, coverage, FOLLOWUPS, errata, no code fence;
`ci/code-docs-check.sh`), `built` (static, then `cargo nextest list` counts for each FILTER and CHANGE line of
`STEPS`, default every step; the pin when P1 is in `STEPS`; no `docs/manual` path in the diff against `BASE`, default
origin/main), `red-proof` (plants faults, each must fail `static`). Run once to a file and grep `^FAIL` and `^RESULT`.

**What it does NOT cover:** whether a row's expected output is what the spec means beyond the quotes; the
planted-mutant runs (each GREEN commit message carries them); layout, colours, the spoken form; a real node or a real
display (the xvfb and regtest jobs on the head); the toolkit manual (none expected); a spec sentence the coverage
author did not list, and that the map assigns rows per bullet, not per clause; that a REGTEST row's Core behaviour is
right; `.github`.

**The full gate (every CI job), at each phase's last step, from the worktree root, each once to a file:** `fmt`
(`cargo fmt --all --check`); `linux` (`cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`,
`cargo test --locked --workspace --doc`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and the
same with `--target x86_64-pc-windows-gnu`); `windows` (nextest and doc tests on `x86_64-pc-windows-gnu`; CI on the
head); `policy` (`scripts/deny.sh --self-test`, `scripts/codec-check.sh` and `--self-test`, `scripts/check-unwrap-deny.sh`,
`scripts/check-unwrap-deny-plant-target-test.sh`, `ci/run-decision-test.sh`, `ci/code-docs-check.sh`); `xvfb`
(`scripts/xvfb-tests.sh`, `scripts/w38-xvfb-diag.sh` inside `nix develop .#xvfb`); `regtest` (`scripts/regtest.sh` with
Core 31.1 and 26.0 from `ci/regtest/get-core.sh`; counts only change in G1); the spec gate and this plan's gate. The
mr-gui text tests and goldens run at scales 1, 1.5 and 2.
