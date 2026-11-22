# Plan: the wallet screen's variant notice and "Move them into this wallet" (canvas S-8; funds path)

Status: SLIM plan for `design/SPEC_variants_move_in.md` (branch `spec/variants-move-in`, head 28ac8d06, GREEN after r3).
Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-22. Gate: `scripts/plan-gate-variants-move-in.sh` (patterns
`scripts/plan-saveload-gate.sh` + `scripts/spec-gate-create-6-9.sh`). No code blocks: every command is printed inline and run
by the gate or the step that names it. One repo (refugium-wallet), one implementer, one PR. The spec's own words bind
(Rule cell of each TRACE row, texts of VM-11); this plan holds order, RED proofs and coverage only.

Build rules (from `C/briefs/xr-fix-rw-common.md` L20-40, binding): work in a git worktree made with
`git worktree add --no-track -b <branch> <path> origin/main` and push only `HEAD:refs/heads/<branch>`; cargo runs inside
`nix develop 'git+file://<your-worktree>' -c ...` (never `.#`; do not put `~/.cargo/bin` first inside nix); `--locked`;
nextest `-j 8`; never `--release`; the worktree's own `target/`; each suite captured once to a file under your own log
folder and grepped; regtest rows only through `scripts/regtest.sh` (its own bitcoind; never `bitcoin.service` or
`~/.bitcoin`); test seeds signet or regtest; mr-gui tests with `env -u DISPLAY -u WAYLAND_DISPLAY` and
`/scratch/cache/fakebin` first in PATH; no `.github/` edit (none is needed); model name and id in every commit trailer and
report; no email, nothing secret in a repo file; never `git commit -a`; do not merge, tag or take a PR out of draft.

## Base and sources

- Build branch from `origin/main` (at plan time `df590a4a`, the spec's base; the gate prints the sha it ran at). If
  `origin/main` moved and a cite of the spec no longer holds, STOP (the cites are `@df590a4a`).
- Crates touched: **refugium-view** (new module `variants`, `ActionKind::MoveIn { slot }`, texts, picture, Build job,
  grid banner texts; tests `variants_move_in.rs`, `regtest_variants.rs`, `grid.rs`); **mr-gui** (Slint wallet-screen
  notice, button, step 1 and step 2 screens, window test `variants_move_in_behaviour.rs`); **refugium-node: none**
  (STOP if a new item is needed there); mr-codec and mnemonic-refugium: none (no `mr`/`md-cli` flag or printed text
  changes, so no toolkit manual edit).
- Spec status: no STOP remains (VM-0). Owed to this build by the spec: the PROPOSED texts to
  `mnemonic-refugium/design/WORDING_REVIEW.md` (listed in the report, direct-pushed by the coordinator; the file is not in
  this repository); the r3 I-1 After caption T-VM-56 (RED row `vm_cannot_tell_block` cases (1) to (4)).

## Test-first protocol

Every group runs: RED commit (rows added or rewritten, the group's rows seen to fail with the printed gate command), then
GREEN commit (the same command passes). The RED commit message pastes the gate's failure summary. A row that passes at
its RED proof stops the step (STOP). The skeleton of S2 gives every new function the body `todo!()`, so every row of a
group fails by panic before its group and nothing passes vacuously (the absence rows `vm_no_notice_without_coins`,
`vm_later_no_block`, `vm_deposits_no_block` included). A row of group X that reaches a `todo!()` of a later group is a
phase-placement defect: STOP. The last group removes every `todo!()` (gate `green` greps for it). Each row's "catches"
cell names the wrong implementation; step Z runs the mutation gate, whose survivors are fixed or reported.

## Groups

GROUPS A B C D E F G H

| grp | content (spec) | crate | files the group changes | RED rows |
|---|---|---|---|---|
| A | notice model and header line (VM-2 terms, VM-3, VM-4 body cases) | refugium-view | `src/variants.rs`, `src/wallet/` (screen model), texts | 10 |
| B | the button and its off reasons (VM-5) | refugium-view | `src/variants.rs`, wallet screen model | 7 |
| C | step 1 model: lead, picture, details, box, fold, fee (VM-6 items 1-7, Continue) | refugium-view | `src/action/` (`ActionKind::MoveIn`, `picture.rs`, texts), `src/variants.rs` | 11 |
| D | Build job (VM-7) incl. the acknowledgement kind used for `accept_deadline` (kind only, no block text) | refugium-view | `src/action/job.rs`, `src/variants.rs` | 7 |
| E | acknowledgement blocks and Continue's reasons (VM-6 item 8) | refugium-view | `src/action/`, texts | 18 |
| F | step 2, saved-PSBT note's absence, after (VM-8, VM-9) | refugium-view | `src/action/`, `src/variants.rs` | 5 |
| G | the window: notice, button, step 1, step 2 (Slint) | mr-gui | `ui/*.slint`, window glue | 2 |
| H | regtest row | refugium-view | `tests/regtest_variants.rs`, `scripts/regtest.sh` | 1 |

Group order is dependency order: E needs D's kind code; D needs C's step 1; C needs A and B; G needs A to F; H needs D to F.
`vm_build_kind_changed` sits in E (it asserts the block's text); `vm_notice_unconfirmed_only` and `_line` sit in B (they
assert the button).

## Steps

| step | crate(s) | does | done when |
|---|---|---|---|
| S0 | none | worktree, read `CLAUDE.md` and `AGENTS.md`, `cargo --version` equals the pin, `scripts/plan-gate-variants-move-in.sh static` exits 0 | gate prints `PLAN GATE OK` |
| S1 | refugium-view, mr-gui | RED commit: the 51 spec rows and 10 plan rows as tests (the two legs below included), the three grid rows rewritten to the new words (CHANGE lines); `vm_note_texts` is not written | gate `red0` passes: model and regtest binaries fail to build with E0432 naming `refugium_view::variants`; the 2 window rows fail with "no Move them into this wallet button"; the 2 grid CHANGE tests fail on the words |
| S2 | refugium-view (mr-gui only if an exhaustive `match` on `ActionKind` needs an arm) | skeleton commit: module `variants`, `VariantNotice`, `ActionKind::MoveIn { slot }`, every T-VM text constant of VM-11, every function body `todo!()`; no behaviour | gate `build` lists the 61 rows by name in their binaries (59 model and regtest rows plus 2 window rows) and every row of A to F and H fails by panic |
| S3 | refugium-view | E-VM-5 in code and doc: `src/dashboard/grid/texts.rs` L125, L129, L133; `design/SPEC_grid.md` L322-324 | gate `green-grid` passes (the 2 CHANGE tests pass) and `docs` shows the T-GR rows new |
| S4-S11 | per group A to H | one RED proof then one GREEN per group, in group order | gate `red <G>` all fail, then `green-group <G>` passes (the group's rows, every earlier group's rows, the CHANGE tests) |
| S12 | none (docs) | E-VM-1 to E-VM-3 in `design/SPEC_screens_plan.md`; the PROPOSED-text list for WORDING_REVIEW and the FOLLOWUPS lines go into the build report (no FOLLOWUPS append in the PR) | gate `docs` passes |
| S13 | all | `scripts/regtest.sh` filter (see Decisions), `todo!()` removal check, full CI of every job (below), mutation gate, PR | gate `green` passes; CI green on the head |
| Z | all | mutation gate on the final head: `C/scripts/mutation-gate.sh <worktree> <base>` (C = the coordinator checkout), survivors fixed or reported | its output pasted |

Each group's RED commit also carries the group's plan legs. The full CI of S13 is every job of `.github/workflows/ci.yml`
that applies (linux: nextest, clippy, clippy windows-gnu, fmt; windows: nextest; policy: deny, codec check, unwrap deny;
xvfb; regtest on Core 31.1 and 26.0) plus `scripts/spec-gates.sh` and `ci/` checks it names; run locally or green CI on
the head. The unit-level commands each step prints are the gate's.

## Decisions made by the plan (not spec points; STOP if the code disagrees)

1. **Regtest lane.** `scripts/regtest.sh` runs only names matching `^regtest_`, `^scpp_regtest_` or `^grp_regtest_`; the row
   `vm_regtest_move_in` (name fixed by the spec) matches none. Step S13 adds `test(/^vm_regtest_/)` to the Core 31.1
   FILTER and raises `EXPECT_310100` by 1 (24 to 25). The gate `green` mode checks both.
2. **Window row RED message.** Both window rows begin by asserting the button inside the notice, so the spec's RED
   message holds for each.
3. **No test for `vm_note_texts`** (spec: owed to SP-12). Its FOLLOWUPS line is proposed in the report.
4. **`vm_no_seed_prompt`'s "epoch calls"** are SP-7's `d(k)` and `o(k)` calls (VM-7 step 2).
5. If `scripts/spec-gates.sh` fails after S3 or S12 (the edited specs), STOP: the spec does not say how to fix it.

## STOP and report (do not choose) when

- A spec text, cite, count or this plan disagrees with the code (a pub name, a line, a count); a row passes at its RED
  proof; a mutant survives that no row can kill; an expected cell of the spec cannot be met.
- Any `mr` or `md-cli` flag or printed text would change; `refugium-node` needs a new item; a change in another repo.
- A holder-visible text, refusal or edge case the spec does not decide (a PROPOSED text is decided: its words are in VM-11).

# Plan: the wallet screen's variant notice and "Move them into this wallet" (canvas S-8; funds path)

Status: SLIM plan for `design/SPEC_variants_move_in.md` (branch `spec/variants-move-in`, head 28ac8d06, GREEN after r3).
Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-22. Gate: `scripts/plan-gate-variants-move-in.sh` (patterns
`scripts/plan-saveload-gate.sh` + `scripts/spec-gate-create-6-9.sh`). No code blocks: every command is printed inline and run
by the gate or the step that names it. One repo (refugium-wallet), one implementer, one PR. The spec's own words bind
(Rule cell of each TRACE row, texts of VM-11); this plan holds order, RED proofs and coverage only.

Build rules (from `C/briefs/xr-fix-rw-common.md` L20-40, binding): work in a git worktree made with
`git worktree add --no-track -b <branch> <path> origin/main` and push only `HEAD:refs/heads/<branch>`; cargo runs inside
`nix develop 'git+file://<your-worktree>' -c ...` (never `.#`; do not put `~/.cargo/bin` first inside nix); `--locked`;
nextest `-j 8`; never `--release`; the worktree's own `target/`; each suite captured once to a file under your own log
folder and grepped; regtest rows only through `scripts/regtest.sh` (its own bitcoind; never `bitcoin.service` or
`~/.bitcoin`); test seeds signet or regtest; mr-gui tests with `env -u DISPLAY -u WAYLAND_DISPLAY` and
`/scratch/cache/fakebin` first in PATH; no `.github/` edit (none is needed); model name and id in every commit trailer and
report; no email, nothing secret in a repo file; never `git commit -a`; do not merge, tag or take a PR out of draft.

## Base and sources

- Build branch from `origin/main` (at plan time `df590a4a`, the spec's base; the gate prints the sha it ran at). If
  `origin/main` moved and a cite of the spec no longer holds, STOP (the cites are `@df590a4a`).
- Crates touched: **refugium-view** (new module `variants`, `ActionKind::MoveIn { slot }`, texts, picture, Build job,
  grid banner texts; tests `variants_move_in.rs`, `regtest_variants.rs`, `grid.rs`); **mr-gui** (Slint wallet-screen
  notice, button, step 1 and step 2 screens, window test `variants_move_in_behaviour.rs`); **refugium-node: none**
  (STOP if a new item is needed there); mr-codec and mnemonic-refugium: none (no `mr`/`md-cli` flag or printed text
  changes, so no toolkit manual edit).
- Spec status: no STOP remains (VM-0). Owed to this build by the spec: the PROPOSED texts to
  `mnemonic-refugium/design/WORDING_REVIEW.md` (listed in the report, direct-pushed by the coordinator; the file is not in
  this repository); the r3 I-1 After caption T-VM-56 (RED row `vm_cannot_tell_block` cases (1) to (4)).

## Test-first protocol

Every group runs: RED commit (rows added or rewritten, the group's rows seen to fail with the printed gate command), then
GREEN commit (the same command passes). The RED commit message pastes the gate's failure summary. A row that passes at
its RED proof stops the step (STOP). The skeleton of S2 gives every new function the body `todo!()`, so every row of a
group fails by panic before its group and nothing passes vacuously (the absence rows `vm_no_notice_without_coins`,
`vm_later_no_block`, `vm_deposits_no_block` included). A row of group X that reaches a `todo!()` of a later group is a
phase-placement defect: STOP. The last group removes every `todo!()` (gate `green` greps for it). Each row's "catches"
cell names the wrong implementation; step Z runs the mutation gate, whose survivors are fixed or reported.

## Groups

GROUPS A B C D E F G H

| grp | content (spec) | crate | files the group changes | RED rows |
|---|---|---|---|---|
| A | notice model and header line (VM-2 terms, VM-3, VM-4 body cases) | refugium-view | `src/variants.rs`, `src/wallet/` (screen model), texts | 10 |
| B | the button and its off reasons (VM-5) | refugium-view | `src/variants.rs`, wallet screen model | 7 |
| C | step 1 model: lead, picture, details, box, fold, fee (VM-6 items 1-7, Continue) | refugium-view | `src/action/` (`ActionKind::MoveIn`, `picture.rs`, texts), `src/variants.rs` | 11 |
| D | Build job (VM-7) incl. the acknowledgement kind used for `accept_deadline` (kind only, no block text) | refugium-view | `src/action/job.rs`, `src/variants.rs` | 7 |
| E | acknowledgement blocks and Continue's reasons (VM-6 item 8) | refugium-view | `src/action/`, texts | 18 |
| F | step 2, saved-PSBT note's absence, after (VM-8, VM-9) | refugium-view | `src/action/`, `src/variants.rs` | 5 |
| G | the window: notice, button, step 1, step 2 (Slint) | mr-gui | `ui/*.slint`, window glue | 2 |
| H | regtest row | refugium-view | `tests/regtest_variants.rs`, `scripts/regtest.sh` | 1 |

Group order is dependency order: E needs D's kind code; D needs C's step 1; C needs A and B; G needs A to F; H needs D to F.
`vm_build_kind_changed` sits in E (it asserts the block's text); `vm_notice_unconfirmed_only` and `_line` sit in B (they
assert the button).

## Steps

| step | crate(s) | does | done when |
|---|---|---|---|
| S0 | none | worktree, read `CLAUDE.md` and `AGENTS.md`, `cargo --version` equals the pin, `scripts/plan-gate-variants-move-in.sh static` exits 0 | gate prints `PLAN GATE OK` |
| S1 | refugium-view, mr-gui | RED commit: the 51 spec rows and 10 plan rows as tests (the two legs below included), the three grid rows rewritten to the new words (CHANGE lines); `vm_note_texts` is not written | gate `red0` passes: model and regtest binaries fail to build with E0432 naming `refugium_view::variants`; the 2 window rows fail with "no Move them into this wallet button"; the 2 grid CHANGE tests fail on the words |
| S2 | refugium-view (mr-gui only if an exhaustive `match` on `ActionKind` needs an arm) | skeleton commit: module `variants`, `VariantNotice`, `ActionKind::MoveIn { slot }`, every T-VM text constant of VM-11, every function body `todo!()`; no behaviour | gate `build` lists the 61 rows by name in their binaries (59 model and regtest rows plus 2 window rows) and every row of A to F and H fails by panic |
| S3 | refugium-view | E-VM-5 in code and doc: `src/dashboard/grid/texts.rs` L125, L129, L133; `design/SPEC_grid.md` L322-324 | gate `green-grid` passes (the 2 CHANGE tests pass) and `docs` shows the T-GR rows new |
| S4-S11 | per group A to H | one RED proof then one GREEN per group, in group order | gate `red <G>` all fail, then `green-group <G>` passes (the group's rows, every earlier group's rows, the CHANGE tests) |
| S12 | none (docs) | E-VM-1 to E-VM-3 in `design/SPEC_screens_plan.md`; the PROPOSED-text list for WORDING_REVIEW and the FOLLOWUPS lines go into the build report (no FOLLOWUPS append in the PR) | gate `docs` passes |
| S13 | all | `scripts/regtest.sh` filter (see Decisions), `todo!()` removal check, full CI of every job (below), mutation gate, PR | gate `green` passes; CI green on the head |
| Z | all | mutation gate on the final head: `C/scripts/mutation-gate.sh <worktree> <base>` (C = the coordinator checkout), survivors fixed or reported | its output pasted |

Each group's RED commit also carries the group's plan legs. The full CI of S13 is every job of `.github/workflows/ci.yml`
that applies (linux: nextest, clippy, clippy windows-gnu, fmt; windows: nextest; policy: deny, codec check, unwrap deny;
xvfb; regtest on Core 31.1 and 26.0) plus `scripts/spec-gates.sh` and `ci/` checks it names; run locally or green CI on
the head. The unit-level commands each step prints are the gate's.

## Decisions made by the plan (not spec points; STOP if the code disagrees)

1. **Regtest lane.** `scripts/regtest.sh` runs only names matching `^regtest_`, `^scpp_regtest_` or `^grp_regtest_`; the row
   `vm_regtest_move_in` (name fixed by the spec) matches none. Step S13 adds `test(/^vm_regtest_/)` to the Core 31.1
   FILTER and raises `EXPECT_310100` by 1 (24 to 25). The gate `green` mode checks both.
2. **Window row RED message.** Both window rows begin by asserting the button inside the notice, so the spec's RED
   message holds for each.
3. **No test for `vm_note_texts`** (spec: owed to SP-12). Its FOLLOWUPS line is proposed in the report.
4. **`vm_no_seed_prompt`'s "epoch calls"** are SP-7's `d(k)` and `o(k)` calls (VM-7 step 2).
5. If `scripts/spec-gates.sh` fails after S3 or S12 (the edited specs), STOP: the spec does not say how to fix it.

## STOP and report (do not choose) when

- A spec text, cite, count or this plan disagrees with the code (a pub name, a line, a count); a row passes at its RED
  proof; a mutant survives that no row can kill; an expected cell of the spec cannot be met.
- Any `mr` or `md-cli` flag or printed text would change; `refugium-node` needs a new item; a change in another repo.
- A holder-visible text, refusal or edge case the spec does not decide (a PROPOSED text is decided: its words are in VM-11).


## RED rows from the spec (VM-15)

One row per spec TRACE row; the test function carries the row name. The spec row's expected cell is the binding expected output; "hash" is the first 8 hex of the sha256 of that cell (whitespace-normalised, `\|` read as `|`), checked by the gate, so a spec change breaks the plan until it is folded. "Catches" names the wrong implementation the row must fail for (mutation gate, step Z).

| row | grp | crate / test binary | hash | RED fails because | catches |
|---|---|---|---|---|---|
| `vm_notice_board_text` | A | refugium-view / variants_move_in | f23686ea | skeleton `todo!()` panics | heading uses the epoch total instead of the variant's amount; <VWAIT> and <MWAIT> swapped; 'before any coins here' printed without the check |
| `vm_notice_main_opens_first` | A | refugium-view / variants_move_in | 695b88bd | skeleton `todo!()` panics | T-VM-11's 'before any coins here' kept when a Main coin opens first (clause unconditional) |
| `vm_notice_main_empty` | A | refugium-view / variants_move_in | 2be80041 | skeleton `todo!()` panics | 'before any coins here' kept, or the notice dropped, when wallet (k, e) has no outputs |
| `vm_notice_no_wait` | A | refugium-view / variants_move_in | 57eea689 | skeleton `todo!()` panics | a no-wait variant named with a block wait or given T-VM-09 |
| `vm_notice_wait_ended` | A | refugium-view / variants_move_in | c99bfa53 | skeleton `todo!()` panics | hv at or below the tip printed as T-VM-11 with a zero wait left instead of T-VM-09 |
| `vm_notice_unconfirmed_only` | B | refugium-view / variants_move_in | 7817f91f | skeleton `todo!()` panics | unconfirmed-only variant gets T-VM-11/T-VM-15 or an enabled button; T-VM-18 missing |
| `vm_notice_unconfirmed_line` | B | refugium-view / variants_move_in | 20064465 | skeleton `todo!()` panics | T-VM-15 missing, shows the confirmed amount, or turns the button off |
| `vm_notice_other_variant` | A | refugium-view / variants_move_in | 7a4e5bb8 | skeleton `todo!()` panics | a same-wait or from-height-lock variant given T-VM-11; a lock-only variant named with a wait; Show details missing |
| `vm_notice_order` | A | refugium-view / variants_move_in | f388eb2e | skeleton `todo!()` panics | notices in read order, not by s; T-VM-04 used for two or more variants |
| `vm_header_line` | A | refugium-view / variants_move_in | 7209d3af | skeleton `todo!()` panics | header line shows a variant-only sum or shows with no variant coins |
| `vm_no_notice_without_coins` | A | refugium-view / variants_move_in | 9245cc59 | skeleton `todo!()` panics | an empty member (no outputs) draws a notice or the header line |
| `vm_open_epoch_typed_confirm` | E | refugium-view / variants_move_in | a2014b6d | skeleton `todo!()` panics | Continue on without the typed sentence; match without trim/lower-casing; accept_deadline false |
| `vm_inside_lead_tick_names_after_height` | E | refugium-view / variants_move_in | a5b1388f | skeleton `todo!()` panics | tick names epoch e's date instead of the moved coins' opening h; accept_deadline false |
| `vm_dk_none_kinds` | E | refugium-view / variants_move_in | caccfc6b | skeleton `todo!()` panics | d(k) none treated as 'takes deposits' (no block) or the button turned off |
| `vm_deposits_no_block` | E | refugium-view / variants_move_in | b204c868 | skeleton `todo!()` panics | a block asked for a move that opens later; accept_deadline true |
| `vm_sooner_all_tick_names_after_height` | E | refugium-view / variants_move_in | 8211fb75 | skeleton `todo!()` panics | only the tick or only the sentence required; T-AC-25/T-AC-29 order wrong; accept_deadline true |
| `vm_sooner_some_tick_names_after_height` | E | refugium-view / variants_move_in | 7c36ea4c | skeleton `todo!()` panics | T-VM-19h treated as T-VM-19d (hv/hy mixed up); oldest/newest form missing |
| `vm_unknown_label_confirm` | E | refugium-view / variants_move_in | 12aa7ce5 | skeleton `todo!()` panics | unknown hv/hy treated as 'not sooner' (no block); tick names epoch e's date when the wait ends first |
| `vm_unknown_label_no_epoch_date_confirm` | E | refugium-view / variants_move_in | b4b4ef9d | skeleton `todo!()` panics | no date to name leaves no block or a blank tick |
| `vm_unknown_date_confirm` | E | refugium-view / variants_move_in | 10cd0c7f | skeleton `todo!()` panics | a date wallet's date compared with a height; K3 tick form wrong |
| `vm_later_no_block` | E | refugium-view / variants_move_in | 9d5b50b0 | skeleton `todo!()` panics | a block asked when h is at or above hy |
| `vm_inside_lead_calendar_forms` | E | refugium-view / variants_move_in | 190bf86e | skeleton `todo!()` panics | K2/K3 forms collapse to the height form; calendar floor ignored |
| `vm_calendar_wallet_unknown_block` | E | refugium-view / variants_move_in | e761dcf0 | skeleton `todo!()` panics | height compared with a calendar date, giving T-VM-19d and no block |
| `vm_variant_calendar_hv_none` | E | refugium-view / variants_move_in | f8bc3bd6 | skeleton `todo!()` panics | a variant with a from-date lock given an hv; T-VM-11 instead of T-VM-14 |
| `vm_open_no_date_text` | E | refugium-view / variants_move_in | 1814aa07 | skeleton `todo!()` panics | T-VM-39 printed with an empty date; T-VM-39n missing |
| `vm_inside_lead_no_date_text` | E | refugium-view / variants_move_in | 34c7b6e9 | skeleton `todo!()` panics | T-VM-42 printed with an empty sentence; bracket clause shown when hv is below h |
| `vm_cannot_tell_block` | E | refugium-view / variants_move_in | 8b442e41 | skeleton `todo!()` panics | button turned off or a block naming a date/height for K4; After caption 'Full wait again'; T-VM-29 row shown; accept_deadline wrong in the inside-lead case |
| `vm_build_d_refused` | D | refugium-view / variants_move_in | 9c52eb30 | skeleton `todo!()` panics | d(k) refusal ignored: api::address still called; button left on |
| `vm_button_off_o_refused` | B | refugium-view / variants_move_in | 352c3e90 | skeleton `todo!()` panics | o(k) refusal ignored when e < d(k); a block drawn |
| `vm_button_off_taproot` | B | refugium-view / variants_move_in | 81ea6487 | skeleton `todo!()` panics | tr( descriptor allowed; no-any-time text shown for tr( |
| `vm_button_order` | B | refugium-view / variants_move_in | e7cab258 | skeleton `todo!()` panics | a later reason wins over the running job's line |
| `vm_step1_picture` | C | refugium-view / variants_move_in | f88555c3 | skeleton `todo!()` panics | Before caption 'Open to your heirs now' taken from epoch e's kind (src_kind Some(Open)); Into amount_pair uses the unconfirmed sum |
| `vm_step1_details` | C | refugium-view / variants_move_in | 067aae5c | skeleton `todo!()` panics | rows in the wrong order; the fee not subtracted in 'Arrives'; '·' replaced by ',' |
| `vm_step1_details_no_cell_row` | C | refugium-view / variants_move_in | d54200a7 | skeleton `todo!()` panics | 'After this' row shown with a second variant holding coins |
| `vm_step1_lead_cases` | C | refugium-view / variants_move_in | 11f18da3 | skeleton `todo!()` panics | T-VM-19 case chosen by amount instead of kind; T-VM-19d printed for a move that opens sooner |
| `vm_box_lines` | C | refugium-view / variants_move_in | d306e616 | skeleton `todo!()` panics | lines out of order; fold open on first draw; V's paths replaced by the Main wallet's |
| `vm_policy_fold_shown` | C | refugium-view / variants_move_in | 1995dbf1 | skeleton `todo!()` panics | fold above T-VM-21, open on first draw, or missing the checksum |
| `vm_policy_fold_equals_export` | C | refugium-view / variants_move_in | 23ea5d8e | skeleton `todo!()` panics | the change descriptor, or the Main wallet's descriptor, shown instead of the variant's receive descriptor |
| `vm_fee_estimate_blocks_continue` | C | refugium-view / variants_move_in | 508799e5 | skeleton `todo!()` panics | Continue left on with a fee at or above the amount; T-VM-33 missing |
| `vm_build_call_exact` | D | refugium-view / variants_move_in | 0a1ab5e3 | skeleton `todo!()` panics | add_inputs true; a change output; the Main wallet's or another variant's coin swept; subtract-fee missing; getaddressinfo called |
| `vm_build_set_changed` | D | refugium-view / variants_move_in | 4ac2a18b | skeleton `todo!()` panics | address handed out against a changed move set; T-AC-33 missing |
| `vm_build_empty_set` | D | refugium-view / variants_move_in | c8f5f176 | skeleton `todo!()` panics | an empty set builds a PSBT; T-VM-34 missing |
| `vm_build_kind_changed` | E | refugium-view / variants_move_in | afde05a8 | skeleton `todo!()` panics | a changed block not detected; acknowledgement kept; T-AC-33 missing |
| `vm_build_decoded_mismatch_stops` | D | refugium-view / variants_move_in | c83e4432 | skeleton `todo!()` panics | a PSBT with a second output kept |
| `vm_core_refusal_shown` | D | refugium-view / variants_move_in | 989e0dcf | skeleton `todo!()` panics | Core's message replaced by a generic text; fee rate cleared |
| `vm_after_partial_move` | F | refugium-view / variants_move_in | 83e53ad0 | skeleton `todo!()` panics | unconfirmed leftovers dropped from the notice |
| `vm_after_move_read` | F | refugium-view / variants_move_in | a19413f7 | skeleton `todo!()` panics | notice or stack marks kept after the variant is spent |
| `vm_no_seed_prompt` | F | refugium-view / variants_move_in | 835cf15e | skeleton `todo!()` panics | a seed, plate or key field on any step; an api call other than address and the epoch calls |
| `vm_gui_button_opens_step1` | G | mr-gui / variants_move_in_behaviour | 47e769a4 | assertion "no Move them into this wallet button" | button absent; crumb missing the action's part; Esc/Cancel keeps state |
| `vm_gui_notice_shown` | G | mr-gui / variants_move_in_behaviour | 14192d0b | assertion "no Move them into this wallet button" | notice drawn below SP-8 item 2's note or not at all |
| `vm_regtest_move_in` | H | refugium-view / regtest_variants | 407a65cb | skeleton `todo!()` panics (builds from S2) | PSBT spends other inputs; output address not wallet (0, 1)'s receive chain; amount not inputs minus fee |

Owed, not a RED row: `vm_note_texts` (spec: owed to SP-12; no test function is written in this build; FOLLOWUPS line proposed in the report). hash 162b2217.

## Plan rows (spec sentences no TRACE row quotes)

These are the plan's own rows (VM-15 leaves the sentence without a row; template "Spec-sentence coverage"). The spec decides every expected output: it is the sentence cited, plus built texts the cell names. The test function carries the name. Each sits in the binary `refugium-view / variants_move_in`.

| row | grp | spec sentence | setup | expected | catches |
|---|---|---|---|---|---|
| `vmp_no_read_no_notice` | A | VM-4 When | (1) wallet screen with no read with amounts; (2) the same wallet once a read with amounts holds a variant coin | (1) no notice, no header line, no button, the panel's text stands; (2) one notice | a notice built from an empty read as zero coins, or no notice with a read |
| `vmp_button_off_d_refused_no_target` | B | VM-5 orders 2 and 7 | (1) d(k) refused; (2) wallet (k, e)'s receive descriptor absent from the kept export; (3) both | (1) off with T-WS-19 and mr's panel; (2) off with T-RH-06; (3) the order-2 reason | order 2 or 7 missing; reasons in the wrong order |
| `vmp_button_main_conditions_ignored` | B | VM-5, the paragraph under its table | wallet (k, e) with no coins and no any-time part; the variant otherwise on | button on | Main wallet's coins or any-time part gating the button |
| `vmp_step1_unconfirmed_line` | C | VM-6 item 2 | (1) variant with confirmed and unconfirmed outputs; (2) confirmed only | (1) T-VM-15 on step 1; (2) none | T-VM-15 missing or always shown |
| `vmp_step1_picture_cases` | C | VM-6 item 3 | (1) no-wait variant; (2) variant with date locks only and no wait; (3) date wallet (k, e) | (1) Before tile is the amber calendar page of e with 'Open to your heirs now'; (2) the built Move's date Before on V's reading; (3) After is the built Move's date After; no time line in any | Before taken from the block-wait form for every variant; a time line shown |
| `vmp_step1_details_conditions` | C | VM-6 item 5 | (1) date wallet with an epoch date; (2) the variant has an unconfirmed output; (3) f at or below the tip; (4) wallet (k, e) with a calendar date (K2); (5) fee not yet estimated | (1) row 'Opens to your heirs' in the built Move form and no T-VM-29; (2), (3), (4) no T-VM-30 row; (5) the fee row reads 'Shown at the next step' | T-VM-30 row shown outside its four conditions; fee row blank |
| `vmp_build_not_synced` | D | VM-7 step 1 | getblockchaininfo reports a node that is not synced | Build stops with the built R14 text; no listunspent and no api::address call | later calls made on an unsynced node |
| `vmp_continue_off_reasons` | E | VM-6, the Continue paragraph | (1) a job runs and a block is unsatisfied; (2) open block with the sentence unmatched, then inside-lead block with the box unticked; (3) block satisfied, fee estimate at or above the amount; (4) no block, a refused fee rate | (1) the running job's line; (2) T-AC-25, then T-AC-29; (3) T-VM-33; (4) the Fee rate refusal text; only the first applicable reason | reasons out of order or several at once |
| `vmp_step2_lines` | F | VM-8 first paragraph | step 2 of a move-in, before and after a save | Review lines (outputs, fee, inputs, 'Not signed' with V's any-time paths); the one output marked T-AC-30 with <W> the name of wallet (k, e); mr's panel with every hand-out line; 'Save unsigned PSBT…'; after a save 'Saved to <path>.', no T-PN-07, button T-AC-31 'Back to <E>'; before a save T-AC-32 and Esc return to step 1 with the fee rate kept and the PSBT dropped; after a save T-AC-31 and Esc open wallet (k, e) | a Move-forward step 2 reused with its own texts; PSBT kept after Back |
| `vmp_after_save_keeps_notice` | F | VM-9 first bullet | a save done, the move not sent | the notice, the header line and the button stay; no saved-PSBT note | notice cleared or button turned off by the save |

Plan leg of `vm_gui_button_opens_step1` (spec VM-6 item 9, "Cancel and Esc return to wallet (k, e) and keep nothing"; the row's Rule cell is "VM-6 crumb, Cancel, Esc"): after the button opens step 1, typing a rate and pressing Cancel returns to wallet (k, e); opening step 1 again shows the fee rate empty. State at the RED: the same assertion as the row. Catches: Cancel that keeps the fee rate. TRACE rows: the Rule cell and its plan legs are binding; the RED commit that writes the row appends this leg to its Rule cell in the test file's doc comment.

Leg of `vm_core_refusal_shown` (spec VM-7 closing paragraph, "Any other call's error is row R10's text. A refusal or error leaves step 1 with its fee rate kept"): a scripted transport error on `decodepsbt` shows the built R10 text under the buttons and step 1 keeps the fee rate typed. At the RED: skeleton panic. Catches: Core's refusal text used for every error; fee rate cleared.

## Tests that change (VM-14)

CHANGE rows (rewritten in S1's RED commit to the new words of E-VM-5, one commit with S1; no other test is deleted):

CHANGE refugium-view grid grid_banner_variant_only_several
CHANGE refugium-view grid grp_banner_texts_and_set

`grid.rs` L2198 is T-GR-119, L2577 T-GR-117 and L2585 T-GR-118 (all three print "a future version of Refugium Wallet can
move ..."; the gate checks that `git grep` prints exactly those three lines in tests and three in `texts.rs`). Rule: no
other test changes (VM-14). The build runs the full suite; a test that breaks is listed in the build report with its new
expected value. Goldens: none re-blessed.

GONE quote (at the base, in `design/SPEC_grid.md` table rows T-GR-117 to T-GR-119 and in `texts.rs`, absent after S3):
`a future version of Refugium Wallet can move`. Q-55 and Q-59 of SPEC_grid.md quote Brian's older words and stay.

## Spec-sentence coverage map (VM-16 extended to every normative unit)

A `COV <unit> :: <rows> [; step <S>] [; NOT <owner>]` line per unit. Units: VM-3, VM-4 (when, where, items 1 to 4 with cases
(a) to (d)), VM-5 (7 orders, not-gated paragraph, pressing paragraph), VM-6 (9 items, Continue), VM-7 (6 steps, refusals),
VM-8 (4 paragraphs), VM-9 (4 bullets), VM-10 (F1 to F13, rows equal VM-10's rows column), VM-11 (61 live T-VM ids),
VM-13 (E-VM-1 to 5), VM-14. Not units: VM-0, VM-1 and VM-12 (rulings and the author's reasons), VM-2 (terms: used by the
rows above), VM-15 to VM-17 (this plan's input), VM-18. The gate prints and checks the counts.

COVERAGE units=124 rows=62

COV VM-3 :: vm_header_line, vm_notice_order, vm_no_notice_without_coins
COV VM-4/when :: vm_notice_order, vm_no_notice_without_coins, vmp_no_read_no_notice
COV VM-4/where :: vm_gui_notice_shown ; NOT stacking gap 8 px, info-blue solid fill, column width (layout: the wallet-visual review)
COV VM-4/item1 :: vm_notice_board_text
COV VM-4/item2a :: vm_notice_no_wait, vm_notice_wait_ended
COV VM-4/item2b :: vm_notice_unconfirmed_only
COV VM-4/item2c :: vm_notice_board_text, vm_notice_main_opens_first, vm_notice_main_empty
COV VM-4/item2d :: vm_notice_other_variant, vm_variant_calendar_hv_none
COV VM-4/item3 :: vm_notice_unconfirmed_line
COV VM-4/item4 :: vm_notice_unconfirmed_only, vm_button_order, vm_gui_button_opens_step1
COV VM-5/order1 :: vm_button_order
COV VM-5/order2 :: vmp_button_off_d_refused_no_target, vm_build_d_refused
COV VM-5/order3 :: vm_button_off_o_refused, vm_build_d_refused
COV VM-5/order4 :: vm_notice_unconfirmed_only
COV VM-5/order5 :: vm_button_off_taproot
COV VM-5/order6 :: vm_button_off_taproot
COV VM-5/order7 :: vmp_button_off_d_refused_no_target
COV VM-5/not-gated :: vm_open_epoch_typed_confirm, vm_dk_none_kinds, vm_cannot_tell_block
COV VM-5/pressing :: vm_gui_button_opens_step1, vmp_button_main_conditions_ignored
COV VM-6/item1 :: vm_step1_lead_cases, vm_open_epoch_typed_confirm, vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height, vm_deposits_no_block, vm_later_no_block, vm_unknown_label_confirm, vm_cannot_tell_block
COV VM-6/item2 :: vmp_step1_unconfirmed_line
COV VM-6/item3 :: vm_step1_picture, vmp_step1_picture_cases, vm_cannot_tell_block
COV VM-6/item4 :: vm_fee_estimate_blocks_continue ; NOT the Fee rate field, its refusal and rules: built rows of SP-11 (the same field)
COV VM-6/item5 :: vm_step1_details, vm_step1_details_no_cell_row, vmp_step1_details_conditions
COV VM-6/item6 :: vm_fee_estimate_blocks_continue
COV VM-6/item7 :: vm_box_lines, vm_policy_fold_shown, vm_policy_fold_equals_export
COV VM-6/item8 :: vm_open_epoch_typed_confirm, vm_inside_lead_tick_names_after_height, vm_dk_none_kinds, vm_deposits_no_block, vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height, vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_unknown_date_confirm, vm_later_no_block, vm_inside_lead_calendar_forms, vm_calendar_wallet_unknown_block, vm_variant_calendar_hv_none, vm_open_no_date_text, vm_inside_lead_no_date_text, vm_cannot_tell_block, vm_build_kind_changed
COV VM-6/item9 :: vm_gui_button_opens_step1
COV VM-6/continue :: vmp_continue_off_reasons, vm_fee_estimate_blocks_continue, vm_open_epoch_typed_confirm, vm_sooner_all_tick_names_after_height
COV VM-7/step1 :: vmp_build_not_synced
COV VM-7/step2 :: vm_build_d_refused, vm_build_kind_changed
COV VM-7/step3 :: vm_build_set_changed, vm_build_empty_set
COV VM-7/step4 :: vm_build_call_exact, vm_open_epoch_typed_confirm, vm_deposits_no_block, vm_inside_lead_tick_names_after_height
COV VM-7/step5 :: vm_build_call_exact
COV VM-7/step6 :: vm_build_decoded_mismatch_stops
COV VM-7/refusals :: vm_core_refusal_shown
COV VM-8/step2 :: vmp_step2_lines, vm_regtest_move_in
COV VM-8/note :: vm_note_texts
COV VM-8/panel :: vmp_step2_lines, vm_open_epoch_typed_confirm
COV VM-8/nothing-signed :: vm_no_seed_prompt
COV VM-9/b1 :: vmp_after_save_keeps_notice
COV VM-9/b2 :: vm_after_move_read, vm_after_partial_move
COV VM-9/b3 :: ; NOT built SP-2 opening rule: no new behaviour (the spec says so)
COV VM-9/b4 :: vm_after_partial_move
COV VM-14 :: ; step S3
COV E-VM-1 :: ; step S12
COV E-VM-2 :: ; step S12
COV E-VM-3 :: ; step S12
COV E-VM-4 :: ; NOT no change (the spec says none)
COV E-VM-5 :: ; step S3
COV T-VM-01 :: vm_notice_other_variant
COV T-VM-02 :: vm_notice_no_wait
COV T-VM-03 :: vm_notice_other_variant
COV T-VM-04 :: vm_header_line
COV T-VM-05 :: vm_notice_order
COV T-VM-06 :: vm_gui_button_opens_step1
COV T-VM-07 :: vm_notice_board_text
COV T-VM-08 :: vm_notice_no_wait
COV T-VM-09 :: vm_notice_wait_ended
COV T-VM-10 :: vm_notice_unconfirmed_only, vm_after_partial_move
COV T-VM-11 :: vm_notice_board_text, vm_notice_unconfirmed_line, vm_variant_calendar_hv_none
COV T-VM-12 :: vm_notice_main_empty
COV T-VM-13 :: vm_notice_main_opens_first
COV T-VM-14 :: vm_notice_other_variant, vm_variant_calendar_hv_none
COV T-VM-15 :: vm_notice_unconfirmed_only, vm_notice_unconfirmed_line, vmp_step1_unconfirmed_line
COV T-VM-18 :: vm_notice_unconfirmed_only
COV T-VM-19a :: vm_unknown_label_confirm, vm_calendar_wallet_unknown_block, vm_step1_lead_cases
COV T-VM-19b :: vm_unknown_label_no_epoch_date_confirm, vm_variant_calendar_hv_none, vm_cannot_tell_block, vm_step1_lead_cases
COV T-VM-19c :: vm_unknown_date_confirm, vm_cannot_tell_block, vm_step1_lead_cases
COV T-VM-19d :: vm_deposits_no_block, vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_later_no_block, vm_calendar_wallet_unknown_block, vm_cannot_tell_block, vm_step1_lead_cases
COV T-VM-19e :: vm_sooner_all_tick_names_after_height, vm_step1_lead_cases
COV T-VM-19f :: vm_open_epoch_typed_confirm, vm_step1_lead_cases
COV T-VM-19g :: vm_inside_lead_calendar_forms, vm_step1_lead_cases
COV T-VM-19h :: vm_sooner_some_tick_names_after_height, vm_step1_lead_cases
COV T-VM-20 :: vm_box_lines
COV T-VM-21 :: vm_box_lines, vm_policy_fold_shown
COV T-VM-22 :: vm_box_lines
COV T-VM-23 :: vm_step1_picture
COV T-VM-24 :: vm_step1_picture
COV T-VM-25 :: vm_step1_picture
COV T-VM-26 :: vm_step1_picture
COV T-VM-27 :: vm_step1_details
COV T-VM-28 :: vm_step1_details
COV T-VM-29 :: vm_cannot_tell_block, vmp_step1_details_conditions
COV T-VM-30 :: vm_step1_details, vm_step1_details_no_cell_row, vmp_step1_details_conditions
COV T-VM-31 :: vm_step1_details
COV T-VM-32 :: vm_fee_estimate_blocks_continue
COV T-VM-33 :: vm_fee_estimate_blocks_continue, vmp_continue_off_reasons
COV T-VM-34 :: vm_build_empty_set
COV T-VM-35 :: vm_build_decoded_mismatch_stops
COV T-VM-36 :: vm_note_texts
COV T-VM-37 :: vm_note_texts
COV T-VM-38 :: vm_open_epoch_typed_confirm, vm_open_no_date_text
COV T-VM-39 :: vm_open_epoch_typed_confirm, vm_open_no_date_text
COV T-VM-39n :: vm_open_no_date_text
COV T-VM-40 :: vm_open_epoch_typed_confirm, vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height, vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_unknown_date_confirm, vm_calendar_wallet_unknown_block, vm_open_no_date_text, vm_cannot_tell_block
COV T-VM-41 :: vm_inside_lead_calendar_forms, vm_inside_lead_no_date_text
COV T-VM-42 :: vm_inside_lead_calendar_forms
COV T-VM-42n :: vm_inside_lead_no_date_text
COV T-VM-43 :: vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_unknown_date_confirm, vm_inside_lead_calendar_forms, vm_calendar_wallet_unknown_block, vm_variant_calendar_hv_none, vm_inside_lead_no_date_text
COV T-VM-44 :: vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height
COV T-VM-45 :: vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height
COV T-VM-48 :: vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_unknown_date_confirm, vm_calendar_wallet_unknown_block, vm_variant_calendar_hv_none
COV T-VM-49a :: vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_variant_calendar_hv_none
COV T-VM-49b :: vm_unknown_date_confirm, vm_calendar_wallet_unknown_block
COV T-VM-53 :: vm_cannot_tell_block
COV T-VM-54 :: vm_cannot_tell_block
COV T-VM-55 :: vm_cannot_tell_block
COV T-VM-56 :: vm_cannot_tell_block
COV T-VM-46 :: vm_policy_fold_shown
COV T-VM-47 :: vm_policy_fold_shown
COV F1 :: vm_build_call_exact, vm_regtest_move_in
COV F2 :: vm_build_call_exact
COV F3 :: vm_build_call_exact, vm_build_decoded_mismatch_stops
COV F4 :: vm_build_call_exact, vm_build_decoded_mismatch_stops
COV F5 :: vm_open_epoch_typed_confirm, vm_inside_lead_tick_names_after_height, vm_sooner_all_tick_names_after_height, vm_sooner_some_tick_names_after_height, vm_unknown_label_confirm, vm_unknown_label_no_epoch_date_confirm, vm_unknown_date_confirm, vm_later_no_block, vm_build_kind_changed, vm_inside_lead_calendar_forms, vm_calendar_wallet_unknown_block, vm_variant_calendar_hv_none, vm_open_no_date_text, vm_inside_lead_no_date_text, vm_cannot_tell_block
COV F6 :: vm_build_kind_changed, vm_build_d_refused, vm_build_set_changed
COV F7 :: vm_fee_estimate_blocks_continue, vm_core_refusal_shown
COV F8 :: vm_notice_unconfirmed_line, vm_after_partial_move
COV F9 :: vm_note_texts
COV F10 :: vm_box_lines, vm_policy_fold_shown, vm_policy_fold_equals_export
COV F11 :: vm_no_seed_prompt
COV F12 :: vm_button_off_taproot
COV F13 :: vm_step1_picture, vm_notice_board_text, vm_notice_main_opens_first

## Gate

`scripts/plan-gate-variants-move-in.sh` modes: `static` (default; no build), `self-test` (plants one fault per static check,
each must fail), `red0` (S1), `build` (S2), `green-grid` (S3), `red <G>` and `green-group <G>` (S4-S11), `docs` (S12),
`green` (S13). Env: `PLAN`, `SPEC` (defaults: the files of this repository), `OUT` (log directory). Static checks:
1. the plan's RED rows equal the spec's TRACE rows (51) with `vm_note_texts` the one owed row; each hash equals the
   spec cell's; crate and binary match VM-15's file statement; no row twice; every group is in GROUPS and in the Groups table
   with the row count it has;
2. plan rows (`vmp_`) are defined once, in a group, with non-empty cells;
3. every COV unit the spec yields (count above) has exactly one line; no line names an unknown unit; every row named exists
   (spec or plan); every RED row and plan row is named by some COV line; F lines equal VM-10's rows column; step names exist;
4. COVERAGE counts equal the computed counts; the Groups table counts equal the rows per group;
5. CHANGE tests exist as `fn` in `crates/refugium-view/tests/grid.rs`; the GONE quote is in the three grid table rows and
   in `texts.rs` at the base;
6. every `T-VM` id of VM-11 outside "withdrawn" appears in a COV line.
It does NOT cover: that a row's expected output means what the spec means beyond the hash pin; wording; layout, colours,
focus order; that a RED row also fails for the wrong implementation named in "catches" (step Z's mutation gate and the
phase review do); that the `todo!()` skeleton compiles (S2); the CI jobs, xvfb, regtest and Windows lanes (CI on the head);
the toolkit manual (no change owed); the mnemonic-refugium WORDING_REVIEW rows.
