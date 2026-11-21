# PLAN: W2, mr-gui's side of the sitting (slim)

Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Spec: `design/SPEC_w2_mr_gui_sitting.md` (merged as PR 129,
4d3d21af). Branch `plan/w2-mr-gui-sitting`, base rw origin/main 4d3d21af. Slint 1.18.1, Rust 1.92.0.

**What this is.** A slim plan: the spec decides every behaviour, text, refusal and case; this plan decides
phase and step order, the RED rows with the command and the reason each fails, the spec-sentence to row map,
the tests that change and the gate. No code. Where plan and spec disagree the spec wins and the plan is the
defect. Review-loop state of the spec: closed 0C/0I at round 3; every STOP of W2-24 is ruled and not reopened.

**Who builds it.** One implementer (Sonnet) per phase, one worktree each, off `/tmp`, test first: each step is a
RED commit (stubs whose bodies return an empty value: no text, no file, `None`, `false`, an empty request;
where a row's "RED fails because" cell names another stub behaviour the stub does that; never `unimplemented!()`,
whose panic is not a row's stated reason; the tests, the rewrites of the existing tests the step
changes) then a GREEN commit (bodies, the FOLLOWUPS lines it closes, the planted-mutant runs of the step's rows
in the commit message). Rw build rules: `coordinator/briefs/xr-fix-rw-common.md:20-40` (cargo inside
`nix develop .# -c ...`, `--locked`, nextest `-j 8`, never `--release`, the worktree's own `target/`, push
`HEAD:refs/heads/<branch>` only, stage named files). Commit trailers: `Co-Authored-By: Claude <model name>
<noreply@anthropic.com>`, `Model-Id: <model id>`, `Claude-Session:` line.

**What the build changes.** `crates/refugium-view` (`create/menu/{seeds,seedpage,derive,checks,mint}.rs`,
`create/{mod,run,draft,texts,keys}.rs`, new modules the implementer names for the plan, hand-back, spawn and
plates), `crates/mr-gui` (`src/create_round.rs`, `ui/round/create.slint`, `src/save_load.rs`, spawn and clipboard
glue; phase D deletes `src/sitting/`), the workspace `Cargo.toml` and `Cargo.lock` (pin), `design/`
(`TRACE_w2_mr_gui_sitting.md` new, `FOLLOWUPS.md`, `SPEC_w14s4_root.md` note, the spec errata E-W2-1..E-W2-8 as the
spec says), `scripts/` (phase D deletes `sitting-feature-check.sh`), `.github/workflows/ci.yml` in phase D only (said
in that PR's description; RULES "Builds and tests"). **Not touched:** mnemonic-refugium, the toolkit manual (the
spec's W2-20 says no `mr` flag or printed text changes; the gate's `--built` mode checks the diff touches no
file outside this repository and no `docs/manual`), the Preset entry, `ci/` (the spec is already on `CODE_DOCS`,
`ci/run-decision.sh:100`, `.github/workflows/ci.yml:77,117`).

## Phases, order, funds-path

Order: **D, then A (A1 first, pin A2 when W1 allows), then B.** One PR per phase (spec W2-23). Holder-testable
soonest (Brian's priority): step **A1** needs no pin and no W1 work; it is the first slice a holder can run in
mr-gui (the new step 4 page: the four ways of making a seed, the root, the plate count, the warnings, today's
record route). A1 does not merge alone (default seeds are sitting seeds, so Mint would wait for a hand-back no
one can yet make); the implementer pushes the phase A branch after A1's gate so the controller can build mr-gui
from it for Brian (milestone M1). Milestone M2 (the whole cold flow: export, sitting, read, mint) is after A6 and
needs mr's W1 items 4-11, 16 and 17 on the stick or a Linux machine. Phase D comes first because it is small, needs
no pin, and removes the `--features sitting` CI steps before A and B grow the same crate.

Funds-path (class B) code, by the controller's `review-class.sh` in the end, expected: **D no** (deletion and CI
only; the secret screens it removes were never on the funds path of this build); **A yes**: A2 (the mr-codec pin
moves; `CreateRequest` gains `root_record`), A6 (Mint's request: `keys`, `seat_map`, `role`, `root_record`,
`root_first_card`, `accept_grown_cosigner`), A9 (Receive's warnings are display only but sit in
`balance/receive.rs`; the label rerun builds a second Create run, AW 3); **B yes**: B2 (`hot_*`, `first_hot_child`,
the attestation of AW 11) and B3 (I8, the closing check before a deposit). A and B PRs wait for the parallel gate.

## STOP and report (do not choose) when

- A test or text the spec does not decide turns up (a name, a wording, an order, an edge case), or a row cannot be
  made to fail for its stated reason.
- An existing test NOT on the tests-that-change list fails at a GREEN (spec W2-26: never edit it to pass).
- **Rulings of this plan (STOP-P1 to STOP-P6, below): all six are ruled.** No step waits on one; each section names its source.
- W1 has not shipped what a step waits on (table "Waits on"): the step stops at its RED commit, never stubs mr's side.
- A GREEN moves a cited line and `scripts/spec-gate-w2.sh` then fails: not a STOP; re-point nothing in the spec,
  report it (the spec is merged; a spec defect is a STOP).

### STOP-P1: the draft's `hot` object before phase B (RULED (b), architect 2026-11-17)
Spec W2-15 gives schema 2 a `hot` object "phase B". Ruled (b): phase A writes no `hot`; from B1 a draft whose
`sitting` has no `hot` loads with the phase-B defaults (`on` false, `holder` and `parent` null, `words` 24,
`plate` true, `declined` false, `closing`, `use` and `account` null), as every other missing draft key loads
as its default (draft.rs L333-442). Row `w2_draft_schema2` (phase A part) asserts that a phase-A draft has no `hot`.
Source: `design/agent-reports/architect-w2-plan-stops.md@a72f1b8` L22-53; it replaces the plan's earlier (a).

### STOP-P2: the text under step 4's title and S5-2's closing paragraph when no seed is a sitting seed (RULED (a), Brian 2026-11-18)
W2-1: the title text "reads W2-P-01 in place of Q3", the explanation's closing paragraph reads W2-P-02; and
"The root", "Phone wallet", "Plates" and "The sitting" are "not shown when no seed is a sitting seed (the step is
then today's step 4)". Undecided: with every seed W2-S-00, is the title text Q3 (today's) or W2-P-01, and the
closing paragraph Q1 or W2-P-02? Ruled (a), Brian 2026-11-18 (`coordinator/status/w2-plan-rulings.md`): W2-P-01 and
W2-P-02 always, sitting seed or not. Row `w2p_page_texts` asserts both texts with the example's defaults and again
with every seed W2-S-00; no leg is held.

### STOP-P3: Export when no folder is chosen and step 3 shows no paths (RULED, Brian 2026-11-18; architect texts)
Brian: "Warn and proceed, but vet the warnings as words like maybe shouldn't be there". A node that is not Synced no
longer refuses Export. The seat paths then come from the same `mr create` path line call made at mr's signet anchor
(`mr_codec::tip::anchor`, height 0, time 1598918400) in place of the tip; W2-X-05 warns, asks nothing, and Export
proceeds. Refusal 1 is now only "mr gives no seat paths" (W2-X-01, new text), and refusals 1 and 2 come before the
folder picker (option (a), architect). The W2 spec fold (§W2-5, §W2-16, W2-X-01, W2-X-05, K28, row
`w2_export_refusals`) lands in this plan's fold commit with this coverage map; there is no mr change. Step A3 builds it.

### STOP-P4: who applies the errata E-W2-1 .. E-W2-8 to the shipped spec files (RULED (a), architect 2026-11-17)
W2-23 assigns two (E-W2-5 to item 11, E-W2-6 to item 4); W2-25 assigns none of the others. Ruled (a): each erratum
lands with the step that makes it true, in that step's GREEN commit (table "Errata" below). Source:
`design/agent-reports/architect-w2-plan-stops.md@a72f1b8` L55-65 (a docs commit at the end of phase A would assert
E-W2-8 and E-W2-6 before they are true).

### STOP-P5: does a Preset entry draft carry `sitting` at schema 2? (RULED (a), architect 2026-11-17)
W2-15 says the Create draft's schema becomes 2 and `sitting` is "absent only in a draft loaded from schema 1", and
W2-26 says the Preset entry tests are unchanged. A Preset draft has no step 4 seeds. Options: (a) every schema-2
draft carries `sitting` with its empty values (`make` empty, the rest null or false); (b) only a Build my own draft
does. Ruled (a): every schema-2 draft carries `sitting`, a Preset draft included; the loader's schema-1 case is the
sentence's only exception. Four `save_file.rs` tests change (below), `slp1_draft_fields_accounted` gaining `"sitting"`
in its one key set. Source: `design/agent-reports/architect-w2-plan-stops.md@a72f1b8` L67-93.

### STOP-P6: "Current" while no path result exists (RULED (B), Brian 2026-11-18)
Review r1 I-2. Any rename or role tick runs `changed(true)`, which drops step 3's path result, so right after a change
the model holds no path result: with a node not Synced the anchor call is running, with a Synced node step 3's call
and the anchor call both are. Ruled (B): in that window the hand-back counts as not current but W2-HB-06 is not shown
(key fields empty, Mint disabled with S4's path wait line as its reason); the verdict is recomputed when the first
result arrives (current: key fields filled, Mint enabled; stale: W2-HB-06). The spec's §W2-9 "Current while no path
result exists" and the parenthetical of §W2-5 "Seat paths" say it; rows `w2_stale_on_change` (a) and L16 name the
window. Source: `design/agent-reports/review-w2-plan-r1.md` I-2.

## Phases and step order

Each step: RED commit, then GREEN commit, commit subjects `RED <id>: <title>` and `GREEN <id>: <title>`. A RED
commit shows every row of its FILTER line failing for the stated reason and nothing else newly failing
(`cargo nextest run --locked ... --no-fail-fast -j 8` to a file, grep it), plus the rewrites of existing tests the
step changes (they fail on the stub only where the table "Tests that change" says). "Waits on" is a precondition;
if unmet the step stops at the preceding commit.

| Id | Step | Rows (see Rows) | Waits on | FOLLOWUPS closed by the GREEN |
|---|---|---|---|---|
| D1 | RED: `design/TRACE_w2_mr_gui_sitting.md` with all 48 spec rows (a Phase column; the legs are appended by their RED commits) and `w2_sitting.rs` with `w2_sitting_deleted` | w2_sitting_deleted | nothing | w2-build-15-trace-file (created here, completed at A10) |
| D2 | GREEN: the deletions of W2-14 (src, ui, three tests, `pub mod sitting`, the feature, `build.rs`, `child.rs`, the workspace comment, `scripts/sitting-feature-check.sh`: the row asserts it absent) | w2_sitting_deleted | D1 | w2-build-02-phase-d-deletions |
| D3 | `.github/workflows/ci.yml`: the four sitting steps go (the two `--features sitting` steps and the two `sitting-feature-check` steps; the script itself went at D2); the PR description says `.github/` changed | gate checks | D2 | w2-build-03-phase-d-ci |
| D4 | FOLLOWUPS closures (`moot: Sitting build removed by W2 phase D (B5)`), S4R's superseded note (E-W2-6) | gate checks | D2 | w2-build-04-phase-d-followups |
| D5 | full gate of phase D, PR | | D4 | |
| A1 | RED then GREEN: step 4's page model and screen (W2-1..W2-4): `make`, defaults, letters from B, root section, plates line, record-seed route kept; the W2-26 rewrites and `records_everywhere` helper; texts used by A1 | A1 rows | D5 merged | w2-build-05-step4-page |
| A2 | RED then GREEN: the pin to the mr master commit that holds `sitting::{plan, closing}` and `verify_code`, `Cargo.lock`, the existing tests still green | w2p_pin_sitting_api | W1 build item 1 on mr master | w2-build-01-pin |
| A3 | RED then GREEN: I1 export (`plan::write`), fixtures, the page's I1 legs, the sitting section's texts and buttons | A3 rows | A2 | w2-build-06-i1-export |
| A4 | RED then GREEN: spawn and command texts (Linux terminal, fallbacks, Copy) | A4 rows | A3; W1 17 for the holder test only | w2-build-07-spawn |
| A5 | RED then GREEN: reading the hand-back, seat keys, the brought letters, the clash notice | A5 rows | A3 | w2-build-08-i2-read |
| A6 | RED then GREEN: Mint's gate and request, stale rule, `root_record` file | A6 rows | A5; W1 16 only for a holder test with a grown emergency key | w2-build-09-mint |
| A7 | RED then GREEN: `verified no` warnings, verify code, holder's word, "Check this plate" | A7 rows | A6, A4 | w2-build-10-verified-no-label (first half) |
| A8 | RED then GREEN: draft schema 2 (save and load), the texts check | A8 rows | A7 | w2-build-11-draft-texts-tests, w2-plate-title-fill (A texts) |
| A9 | RED then GREEN: Receive's warnings, the root label plate | A9 rows | A8 | w2-build-10-verified-no-label (second half) |
| A9a | RED then GREEN: the brought seed's letter question (W2-2 item 4, Brian 2026-11-18): its 17 radios, the moves, the refusals, W2-S-12 and W2-S-13, the draft's `known`, the question hidden after a read, texts W2-S-08 to W2-S-16 | A9a rows | A9 | w2-build-20-brought-letter |
| A10 | the full gate of phase A, TRACE file completed, the repin of mr-codec to mr master, PR | | A9a | w2-build-15-trace-file, w2-repin-mr-master |
| B1 | RED then GREEN: phone wallet question and I1 `hot` block, plate count, page heading | B1 rows | A10 merged; W1 18.1, 18.7 | w2-build-12-phone-wallet (1 of 3) |
| B2 | RED then GREEN: hot request fields, no-hot-block route, real mint with a phone wallet | B2 rows | B1; W1 18.3-18.6 | w2-build-12-phone-wallet (2 of 3), w2-trace-brought-request-letter |
| B3 | RED then GREEN: I8 and I9 closing check | B3 rows | B2 | w2-build-12-phone-wallet (3 of 3), w2-closing-parentage-span |
| B4 | RED then GREEN: spend or watch, the hot cases of the plate warnings | B4 rows | B3 | w2-build-13-spend-or-watch, w2-plate-title-fill (hot case) |
| B5 | the full gate of phase B, PR | | B4 | |

W1 owners (the mr W1 lane, not this plan's): `w2-build-16-w1-st-pp-05`, `w2-build-17-w1-spawn-env-note`,
`w2-build-18-1-w1-plan-grammar`, `w2-build-18-3-w1-hot-brought-path`, `w2-build-18-4-w1-hot-found`,
`w2-build-18-5-w1-hot-texts`, `w2-build-18-6-w1-hot-rows`, `w2-build-18-7-w1-note-errata`. The rw step that waits on each is in the table above ("Waits on").
`w2-hot-watch-balance`, `w2-hot-wallet-spend` (phase "hot wallet") and `w2-real-terminal-e` (W3) stay open and are
not this plan's.
Phase B's build adds four deferred lines (coordinator RULING 2, 11-19: the temporary pin to mr #199's head and mr's
W1T grammar): `w2-b-temp-pin-a761c728`, `w2-b-record-seed-blocks`, `w2-b-w1t-errata-rest` and `w2-b-slint-wiring`.

**Pin step A2 (W1 build item 1).** mr's master at 5c4f5966 holds `sitting::handback`, `text` and `CreateRequest::
root_record` but not `plan`, `closing` or `verify_code`; the pin moves to the first mr master commit that holds all
three, by 40-hex rev (never a branch), with `Cargo.lock`, the miniscript `[patch.crates-io]` equal to mr's
(CLAUDE.md hazard; `scripts/codec-check.sh` is the policy job's check). `CreateRequest` gains a field with a
`Default`, and rw builds it from `CreateRequest::default()` (`create/run.rs:153`), so no request literal changes.
But `create_request_fields_exhaustive` (`crates/refugium-view/tests/create_round.rs:5081`) destructures
`CreateRequest` with no `..` ("A new field fails to compile"): at the new pin its target fails with `E0027`
(pattern does not mention field `root_record`). A2's GREEN commit, with the pin, adds `root_record` to that
pattern and `assert_eq!(*root_record, d.root_record, "{case}");` to its asserts (line CHANGE A2; the one rewrite
not in a RED commit, since the field does not exist at the old pin). Every later pin move does the same for each
field it adds.

**Pin at B1 and B2.** B1 waits on W1 18.1 (the I1 grammar and parser with `hot`) and B2 on W1 18.3-18.6, all mr
work. When the rev pinned at A2 does not hold them, B1's RED commit moves the pin to the first mr master commit that
holds 18.1, and B2's RED commit to the first that holds 18.3-18.6, by A2's rules (40-hex rev, never a branch;
`Cargo.lock`; the miniscript `[patch.crates-io]` equal to mr's; `create_request_fields_exhaustive` gains each new
`CreateRequest` field); the gate's `built` mode checks the rev with `STEPS` naming `A2` and the step.

## Test seams (decided; nothing reaches a real node, terminal, clipboard or network by accident)

- **Clock**: step 3's clock (K8) is injected; the export time and the first Mint's `time` are the test's values
  (1790985704 in the fixture rows).
- **mr's path line call**: the rows use the `CreateApi` seam (the path line fixture is a stub returning mr's line;
  L15 uses `RealApi`). The anchor call is its own model call, a `PathCall` at `mr_codec::tip::anchor(Network::Signet)`
  (K28) whose result is kept apart from `path`, dropped on the same generation change and never read by `path_line`;
  the screens run it on a `STACK_BYTES` worker at Export and when "Current" needs the paths. "Current" window
  (STOP-P6): after a change that drops the path result, or at a hand-back read with none, until the first call for the inputs as they are comes back (the
  anchor call with a node not Synced; step 3's call or the anchor call, whichever first, with a Synced node), the
  hand-back counts as not current without W2-HB-06: key fields empty, Mint disabled with S4's path wait line; the
  result recomputes the verdict.
- **Platform**: the model takes the platform as a value; `w2_not_linux_text` sets not-Linux. Rows that spawn or that
  make a folder read-only are `#[cfg(target_os = "linux")]` or `#[cfg(unix)]`; the Windows job runs the rest, and
  the read-only-folder rows have a twin whose folder does not exist (also "cannot be written", W2-X-03).
- **Environment and search path**: the spawn takes an explicit snapshot of mr-gui's environment (PATH, HOME, LANG,
  XDG_RUNTIME_DIR, DISPLAY, WAYLAND_DISPLAY, XAUTHORITY and the rest as values); `w2_spawn_argv` also runs once
  through the production constructor of that snapshot with the process environment set (nextest runs each test in
  its own process).
- **Terminal and `mr-sitting`**: stub shell scripts in a temp directory on `PATH`; each records its argv and its
  environment read from `/proc/<pid>/environ`. No row starts a real terminal or a real `mr-sitting`.
- **Folder picker and file picker**: a hook returns a path or cancel (mr-gui's `test_hooks.rs` pattern); the model
  rows pass the path as a value.
- **Clipboard**: the Copy button's text goes through mr-gui's clipboard seam (`clipboard.rs`); `w2p_copy_command`
  reads what it received.
- **`create`**: the model rows use the fake `CreateApi` and `ScriptedIo` of `create/run.rs`; only `w2_mint_real`,
  `w2_label_offer` and `w2_hot_mint_real` call the real `api::create`, on a thread with
  `mr_codec::par::STACK_BYTES` (`tests/support`'s `on_stack_bytes_worker`).
- **Temporary directory**: `w2p_mint_temp_write_failure` points `TMPDIR` at an unwritable path (its own process).
- **Fixtures**: `crates/refugium-view/tests/fixtures/w2/`: `plan-example.txt` (the spec's `w2-plan-example`
  block; the gate checks equality), `handback-example.txt` (answers it: its `plan-sha256` is the SHA-256 of
  `plan-example.txt`, its keys B, C, D with `root 1`, keys from S4's example records; the gate checks the SHA),
  `closing-in-example.txt`, the I9 pass, fail and other-plan files, and the hot hand-back of `w2_hot_mint_real`
  (vectors: `design/fixtures/w2-hot-vectors.txt`). Each is written once by a helper in `tests/support/` with
  `handback::write` or `closing::write` and committed; no secret (signet only).
- **Spec table reads**: `w2_texts_unique` reads §W2-17's table from the spec file (the spec is on `CODE_DOCS`).
  No other test or script names a file under `design/`: the plan gate takes `PLAN SPEC COV FOLLOWUPS TRACE`
  from the environment, as the earlier plan gates do (`ci/code-docs-check.sh`).

## Rows

TRACE rows: **the Rule cell (this spec's Expected cell) and its plan legs are binding.** This spec's TRACE has no
Quote cell; the row's "Covers" section is its scope for plan legs. Row setups, commands and expected outputs are the
spec's (W2-21, :709-817); this plan adds, for each row: the step, why its RED fails, and the plausible wrong
implementation it catches. The printed command for a view row is, with `<id>` the row name:

`nix develop .# -c cargo nextest run --locked -p refugium-view --test w2_sitting -E 'test(=<id>)' -j 8`

and for a gui row (`Covers` names mr-gui) the same with `-p mr-gui --test w2_sitting_behaviour`. A step's
FILTER line (end of this section) is the union of its rows, with its expected match count. A row exists as one test
function with the row's exact name. The reason each RED fails on the stub is the row's first assertion: the stub
returns no heading, no text, no file or an empty request, so the row fails at that assertion (never at a compile
error, except `w2p_pin_sitting_api` whose RED is the unresolved import, `E0432`).

Split rows (one test function written at its first step, extended at the later step; each step's RED shows it
failing on the part added; the later extension changes the test only by adding assertions, plus the one expected
list that the spec's sentence changes, marked "list"):

| Row | First step: asserts | Later step: adds |
|---|---|---|
| w2_page_parts | A1: the headings without `Phone wallet` | B1 (list): `Phone wallet` after `The root` in both lists (W2-1 item 4; deferred-minor `w2-m-phone-wallet-heading-row`) |
| w2_plate_count | A1: the first, second and fourth cases | B1: the third case (phone wallet and plate), leg L12 |
| w2_cosigner_grown_warns | A1: W2-S-04 | A6: `accept_grown_cosigner` in Mint's request |
| w2_brought_no_pills | A1: no pills, W2-S-06 | A3: I1 has `key ?` |
| w2_root_section | A1: W2-R-01 | A3: I1 `root 1` block |
| w2_no_root_when_none_grown | A1: no section | A3: no `root` line in I1 |
| w2_brought_letter_record_clash | A5: the first case (no phone wallet) | B2: the second (phone wallet) |
| w2_spawn_argv | A4: no `hot` block | B1: the plan with a `hot` block |
| w2_not_linux_text | A4: first command | B1: the `hot` form |
| w2_verified_no_warning | A7: root | B4: the hot hand-back case |
| w2_check_plate_spawns | A7: key D | B4: `hot` |
| w2_receive_warns | A9: W2-V-07 | B3: W2-C-01, W2-C-06 |
| w2_hot_emergency_parent | B1: the I1 part and `plan::parse` | B2: the request; B3: I8's `--keys` words |
| w2_draft_schema2 | A8: the phase A keys, no `hot` (STOP-P1 (b)) | A9a: `known` written and restored (Carol answered K: after a reload K is chosen; a brought seed not answered is not in `known`); B1: the `hot` object written and restored; a schema-2 draft with no `hot` loads with `on` false, `words` 24, `plate` true |
| w2_texts_unique | A8: every id of phases D and A | A9a: W2-S-08 to W2-S-16 (W2-S-10 called for A to P equals the sixteen labels of `w2_brought_letter_table`); B4: every id (all of §W2-17) |
| w2_brought_letter_read | A5: W2-S-07, seat map and role values | A9a: Carol answered M, a hand-back whose Carol key is `key K`: after the read the letter question is gone (`brought_letter` is none) while W2-S-07 shows K, and it stays gone while that hand-back is kept, current or stale (§W2-7) |
| w2_mint_request | A6: no hot fields | (B2 asserts `hot_*` in `w2_hot_request`, not here) |

**Texts.** Every W2 text lives in the existing `crates/refugium-view/src/create/texts.rs`, named by its id (`W2_P_01`; a text with `<...>` fills is a function, which the row calls with each fill as the literal `<name>`). A step's RED commit adds, with the value `""`, the texts its rows read; its GREEN fills them from §W2-17's cell. A8's RED adds, with `""`, every phase A text no earlier step added (the label texts W2-L-01 to W2-L-03 and W2-V-07 among them: A9 only uses them); phase A ids are all of §W2-17 except W2-H-*, W2-C-* and W2-W-*, which B1 to B4 add the same way.

### Phase D

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_sitting_deleted | on the base `cargo metadata` lists feature `sitting` and `git ls-files` lists `crates/mr-gui/src/sitting/mod.rs`, `ui/sitting.slint`, the three tests and the script | removes the directory but leaves the feature, `ui/sitting.slint`, a test or the check script; or removes the files and keeps `[features] sitting = []` |

Phase D gate checks beyond the row (the gate's `--built` mode, no test): CI file holds no `--features sitting` and no
`sitting-feature-check`; `git grep` for `crate::sitting`, `CARGO_FEATURE_SITTING`, `feature = "sitting"` finds nothing
outside `design/`; every `w14s4-*` FOLLOWUPS entry whose `Owed:` names only the Sitting build is closed `moot`.
References in older plan gates and the README flake line that this grep also finds are the deferred-minor
`w2-m-phase-d-gate-scripts`; the build reports each and edits only what W2-14 names.

### Phase A

Rows of A1 (view unless marked):

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_page_parts | base lists today's three headings; no `The root`, `Plates`, `The sitting`; second list lacks `Make each seed` in place | root and sitting sections always shown; `Make each seed` before `Your seeds` or at the end |
| w2_page_all_records | base page has the right headings but `make` does not exist; the stub shows the sitting sections | sitting sections not hidden when no seed is a sitting seed |
| w2_make_defaults | stub gives every seed `make` none | every seed drawn (STOP-3 (b)); Dave's Heir seed drawn; Co-signer grown |
| w2_cosigner_grown_warns | stub has no W2-S-04 | warning on a drawn co-signer, or on a grown Heir; wrong `<row title>` |
| w2_grown_letter_a_disabled | stub pill A enabled for a grown seed | A disabled for every seed; description text other than W2-S-05 |
| w2_letter_defaults_from_b | base gives A, B, C | defaults still from A; A skipped but letters assigned in a different order |
| w2_brought_no_pills | stub shows pills on Carol | pills hidden but W2-S-06 missing; provisional letter shown as the seed's letter |
| w2_root_section | stub has no root section | letters not ascending, or the non-grown seed's letter listed; Creator's title not used |
| w2_no_root_when_none_grown | stub shows the section with no grown seed | section shown on `make draws` only |
| w2_plate_count | stub prints no line | counting the Creator's grown seed (or the emergency key) as a seed plate; counting brought seeds as exact |
| w2p_page_texts | stub keeps Q3 and Q1 | only the title text changed; the closing paragraph kept; either text left as Q3 or Q1 when every seed is W2-S-00 (STOP-P2 (a)) |
| w2p_make_radios | stub shows no radios | order or labels differ from W2-S-01, -02, -03, -00; a choice lost when another seed changes |
| w2p_show_words | stub shows the words line for a brought seed | "Show letter <L>'s 128 words" shown for a brought seed or missing for a record seed |
| w2p_signer_line | stub shows the signer line with no record seed | signer line always, or never |
| w2p_brought_provisional | stub leaves the brought seat letter empty | provisional letter equal to another seed's, or not the first free one; replaced late (A5 asserts the replace) |
| w2p_root_texts | stub shows no W2-R-02 | W2-R-02 repeated per grown seed |
| w2p_plate_hint | stub has no W2-PC-02 | the "one more, optional" clause shown with no root |
| w2p_root_mask_shrinks | stub keeps `root` after the last grown seed leaves | mask keeps a letter of a seed that left; section stays with no grown seed |
| w2p_sitting_seat_before_handback | stub shows today's record command for a sitting seed | a sitting seed's seat key field editable; W2-K-02 missing; record seed's seat changed |
| existing rewrites (table "Tests that change") | the changed tests fail on the base for their stated reason | |

A1 includes, in its RED commit, the rewrites of the W2-26 tests and the new `records_everywhere` helper in
`crates/refugium-view/tests/support/` (and the one for the gui tests); `plan::*` is not used yet.

Row of A2 (RED is the compile error `E0432`, `unresolved import `mr_codec::sitting``, at the old pin, never an
assertion; the RED commit changes only `crates/refugium-view/tests/w2_sitting.rs` and adds the fixture `tests/fixtures/w2/plan-example.txt` (a copy of the spec's block, which the row reads with `include_str!`; A3 keeps it), so the whole `w2_sitting`
target, the D1 and A1 rows included, does not build at RED: that is this RED's one exemption from "nothing else
newly failing", and the RED run is the row's printed command, whose log holds `error[E0432]`;
GREEN: `plan::parse` of the spec fixture, `closing`, `verify_code` and `handback::parse` resolve and
`CreateRequest::default().root_record` is `None`; the gate's `built` mode also requires a 40-hex rev and
`Cargo.lock` agreement):

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2p_pin_sitting_api | the old pin has no `mr_codec::sitting::plan` (`E0432`) | pin to a branch, or to a rev holding `handback` but not `plan` |

Rows of A3:

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_plan_bytes | stub writes no bytes | plan hand-written, not `plan::write`; plan-id from a wrong digest input (not with `plan-id 00000000`, or the time omitted); seat path with `'` |
| w2_plan_person_tokens | stub gives step-2 names | `Alice` in the bytes; emergency key `creator` (a duplicate person and role) |
| w2_export_refusals | stub writes a file in every case and shows no W2-X-05 | Export refused with no Synced node; a tip other than mr's signet anchor; the anchor call's result shown at step 3; the picker opened before refusal 1; X-03 without the OS error; the picker skipped |
| w2_brought_no_pills (A3 part) | stub writes `key D` for the brought seed | provisional letter written into I1 |
| w2_root_section (A3 part) | stub has no `root 1` block | `letters` unsorted; `person` the step-2 name |
| w2_no_root_when_none_grown (A3 part) | stub writes a `root` line | root line with empty letters |
| w2p_sitting_section | stub shows no W2-SI-01 or button | button labels other than "Choose the sitting folder…" and "Export the plan and start the sitting"; Export not primary |
| w2p_plan_absent_holders | stub writes a `key` for the record seed and the Executor | a record seed or an Executor in I1 (`mr-sitting` would refuse the plan) |
| w2p_folder_kept | stub does not keep the folder | folder chosen after an export changes `exported_to` of the exported plan |
| w2p_export_refusal_missing | stub exports a seed with no letter | W2-X-02 not naming the seed or not saying `letter` or `role` |
| w2p_unsynced_warning_scope | stub shows no W2-X-05 | W2-X-05 shown with a Synced node, or after a card is minted with the node not Synced; `<state>` not the node's state name; W2-X-01 or W2-X-05 holding `may`, `maybe`, `might` or `could` (whole words) |

Rows of A4:

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_export_twice | stub writes a second file | second Export rewrites the plan; a changed plan keeps the old plan-id |
| w2_spawn_argv (gui) | stub spawns nothing | relative `PATH` entry kept; environment not emptied (`LD_PRELOAD` reaches the stub); values inside the script text; `env` given a path; closing flags always, or never |
| w2_spawn_holds (gui) | stub terminal never receives the script | the shell `exec`s mr-sitting (no prompt after failure); prompt after a successful `sit`; `verify` closes at once |
| w2_spawn_early_exit (gui) | stub shows W2-SI-02 | exit status ignored; W2-SI-03 without `exit status 1` |
| w2_spawn_fallback (gui) | stub shows W2-SI-02 in every case | W2-SI-04 when `mr-sitting` is missing; W2-SI-05 on Linux; a spawn attempted with a missing program |
| w2_not_linux_text | stub shows the Linux path | the hand-back path not `./`; the `hot` flags missing |
| w2p_command_quote | stub does not quote | a `'` in a path unescaped (not `'\''`); relative path in W2-SI-04 |
| w2p_copy_command (gui) | stub copies nothing | button copies a different string than the one shown |

Rows of A5:

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_handback_reads | stub fills no key field | key field editable; `record` value kept with `@<j>=` |
| w2_handback_refusals | stub accepts all four | the order of checks; W2-HB-04 not naming the role; a refused file still kept |
| w2_brought_letter_read | stub keeps the provisional letter | seat map or role values still use the provisional letter |
| w2_brought_letter_record_clash (first case) | stub keeps Bob's letter K | record seed's typed record kept; hand-back made stale with no phone wallet |
| w2_networked_warns | stub shows nothing | warning shown for `networked no` |
| w2p_handback_not_automatic | stub reads on export | reads when the file appears, or at Export |
| w2p_read_other_file | stub reads the default path only | the chosen file's bytes not kept, or checked against the default path |

Rows of A6:

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_stale_on_change | stub keeps the hand-back on (b) and fills the key fields in the window of (a) | any change stales; or a letter change keeps it; W2-HB-06 shown in the window; the window skipped |
| w2_mint_request | stub request has no `keys.keys` | `seat_map` with the provisional letter; `root_first_card` false; the temp file kept after the call |
| w2_mint_real (gui) | stub returns no card | root record path wrong; `accept_grown_cosigner` missing so `create` refuses |
| w2_mint_records_only | stub waits for a hand-back | `root_record` set with no root |
| w2_cosigner_grown_warns (A6 part) | stub request has the flag false | flag set for a grown Heir seed |
| w2p_mint_gate_reason | stub shows today's reason first | W2-M-01 after today's reasons |
| w2p_mint_temp_write_failure | stub calls the fake api | api called anyway with no `root_record`; W2-M-02 missing |

Rows of A7:

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_verified_no_warning | stub has no warning | one warning per key; `<TITLE>` or the key list wrong; Mint blocked |
| w2_verify_code | stub accepts nothing | code compared case-sensitively or with the hyphen; states kept across a new hand-back |
| w2_holder_word | stub accepts nothing | exact-match without the trim, space and case rule; state not distinct from "code" |
| w2_check_plate_other_file (gui) | stub spawns | files not written; a file with other bytes overwritten |
| w2_check_plate_spawns (gui) | stub spawns with `sit` | W2-SI-02 shown; `--closing-in` given to `verify` |
| w2p_verified_yes_silent | stub warns | warning for `verified yes` |

Rows of A8:

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_draft_schema2 | base writes `"schema": 1` | schema stays 1; a schema-1 draft refused, or its letters dropped (A); the `sitting` plan or hand-back not restored; (B1) a draft with no `hot` refused or loaded with `plate` false or `words` 12 |
| w2_texts_unique | a phase A text this RED added with the value `""` differs from its §W2-17 cell | a text that differs from its cell by a space or case; an id twice |
| w2p_draft_schema_above_2 | stub loads | schema 3 accepted |
| `save_file.rs` changes | the base writes `schema` 1, writes no `sitting` and refuses schema 2 | schema left 1; schema 2 still refused; `sitting` left out of a Preset draft (STOP-P5 (a)) |

Rows of A9:

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_receive_warns | stub shows nothing | warning on a card of another set id |
| w2_label_offer (gui) | stub has no offer | second run at the new tip and clock; offer after reload lost; card strings not compared |

Rows of A9a (the stub: `brought_letter` returns none, `set_brought_letter` returns false, `seed_letter_notice`
returns none; each row panics at its first `brought_letter(..).unwrap()`/`expect` or its first answer `assert!`):

| Row | RED fails because | Wrong implementation it catches |
|---|---|---|
| w2_brought_letter_table | stub has no question (`expect("Carol's block asks the letter")` panics) | radios out of order or a block label off by one; an answer written to I1 (`key K`); W2-S-12 naming a record seed or Carol's own letter; the answer kept after W2-S-09 dropping the letter |
| w2_brought_letter_moves | stub refuses the answer | the drawn seed refused instead of moved; the moved seed given the next letter after L rather than the first free from B; the notice kept after a later letter change |
| w2_brought_letter_refused | stub has no question | a record seed's letter taken by the answer (two seeds on K); an answered brought seed's letter given to another brought seed; W2-S-13 missing |
| w2p_brought_answer_lasts | stub refuses the answer | the answer lost on a name change; kept after the seed leaves W2-S-03 and comes back |
| w2p_brought_moves_onto_a | stub refuses the answer | with 16 seeds the grown seed moved onto A and left grown (ST-PLAN-27 at the sitting), or the answer refused for want of a free letter |

### Phase B

| Row | Step | RED fails because | Wrong implementation it catches |
|---|---|---|---|
| w2_hot_plan_block | B1 | stub writes no `hot` block | `hot-seat` written; `hot-floor` other than `none`; `hot-taken` includes the parent's own letter; plate default off |
| w2_hot_brought_plan_block | B1 | stub shows a Words select | `hot-floor` or `hot-floor-by-letter` written for `hot ?`; W2-H-02 shown |
| w2_hot_offer_list | B1 | stub shows no select | an Heir listed; a record seed offered; section shown with no eligible person |
| w2_hot_emergency_parent | B1, B2, B3 | stub writes `creator` for the emergency parent | `hot-holder creator` (ST-PLAN-20 refuses); I8 `--keys` words from both Creator seeds |
| w2_hot_request | B2 | stub request has no `hot_*` | `hot_parent_fp` from the wrong key; `first_hot_child` missing |
| w2_hot_brought_request | B2 | stub sets no `hot_child` | child letter taken from the plan's `hot ?` |
| w2_hot_missing | B2 | stub sends `hot_*` | "Make the card without a phone wallet" absent, or an action to plan another sitting |
| w2_hot_mint_real (gui) | B2 | stub returns no span | first backquoted span used; `--set-id` kept |
| w2_closing_files | B3 | stub writes no I8 | I8 written when the span count is not one; `KEY_` words kept |
| w2_spend_or_watch | B4 | stub shows no W2-W-01 | spend enabled; account not kept |
| w2p_hot_words | B1 | stub offers no 12 | default 12; 12 not in I1 |
| w2p_hot_default_no | B1 | stub writes a `hot` block by default | default Yes |
| w2p_hot_draft_keys | B1 | stub has no `hot` object | keys `use`, `account`, `closing` missing |

## Plan legs (each is appended to its row's Expected cell in the TRACE file by the RED commit that writes the row)

| Leg | Row | Fixture and command | Decisive expected output | State at RED | Mutant it catches |
|---|---|---|---|---|---|
| L1 | w2_export_refusals | the path line call giving code 1 with one `mr: ` failure line and no path line, the node not Synced, no folder chosen; press Export; then a folder that cannot be written; press Export; then step 3's gate off (a Secondary heir date passed by the clock), no folder chosen; press Export | W2-X-01 then that `mr: ` line, the picker not opened, no file; then only W2-X-01 and that line, no file; then step 3's gate off: W2-X-01 then the gate's reason, no file | fails: stub writes | the picker opened or the folder checked before refusal 1 |
| L2 | w2_spawn_fallback | `PATH` whose only entries are relative | W2-SI-08 and its command, nothing spawned | fails: stub spawns | relative entries kept |
| L3 | w2_spawn_argv | an earlier `PATH` directory holds a non-executable `x-terminal-emulator` and a directory named `mr-sitting`; a later one holds the stubs | the later stubs run | fails: stub resolves nothing | `exists()` instead of "executable regular file" |
| L4 | w2_spawn_early_exit | the terminal is an executable whose `#!` interpreter does not exist | W2-SI-03 with the OS error text; W2-SI-02 not shown | fails: stub shows W2-SI-02 | a spawn error treated as started |
| L5 | w2_handback_refusals | five hand-edited copies of `handback-example.txt`: root block removed; root 1's `letters` changed; key C's block removed; a path in key D's `record` line changed; a `hot` block added | each, in that order: W2-HB-04 whose `<what differs>` is `it has no root 1`, `root 1's letters differ`, `its number of keys is 2, and the plan's is 3`, `key D's seats or their paths differ`, `it has a phone wallet, and the plan has none` | fails: stub accepts | any case missing from the check |
| L6 | w2_stale_on_change | (c) change a lock value; (d) after Mint, rename Alice | (c) hand-back kept; (d) the card is cleared, the hand-back kept, Mint enabled | fails: stub keeps neither | any change stales the plan |
| L7 | w2_mint_request | a hand-back with no `root` block, no grown Co-signer | `root_record` none, `root_first_card` false, `accept_grown_cosigner` false | fails: stub sets them | flags always true |
| L8 | w2_verify_code | the code typed `XXXX-XXXX` upper case with spaces; the same hand-back bytes read again | accepted; the states are kept | fails: stub rejects | hyphen rule; clearing on every read |
| L9 | w2_label_offer | Cancel at T24's warning; a fake api returning the same set id and another card string 1; a hand-back with no `root` block | no second run; W2-L-02 with `card string 1 differs`, and the first card stays; no offer | fails: stub runs | cancel runs; difference ignored |
| L10 | w2_receive_warns | a card whose set id is another item's; an item with every plate checked | no warning | fails: stub warns | set id not compared |
| L11 | w2_hot_plan_block | Words set to 12; plate tick off | `hot B 12`; `hot-plate no` | fails: stub writes 24, yes | Words or plate ignored |
| L12 | w2_plate_count | phone wallet Yes with the plate tick off | no `1 phone wallet plate` | fails: stub counts it | plate counted regardless |
| L14 | w2_export_twice | Export, change a name that alters the plan (a person's role), Export again | the first plan file is still in the folder beside the second | fails: stub removes it | the earlier file replaced |
| L13 | w2_hot_request | the plan `hot B 24` and a hand-back whose `hot` line says length 12 | `hot_child "B:12"` (ST-HOT-02 may change it) | fails: stub gives 24 | length taken from the plan |
| L15 | w2_export_refusals | `RealApi`; Example defaults; a node never Synced, then the same model with a node Synced at 324700 | the two exported plans' bytes are equal, plan-id included (clock 1790985704) | fails: stub refuses with no Synced node | a tip mr refuses in place of the anchor; paths taken from anything but mr's line |
| L16 | w2_stale_on_change | `handback-example.txt` read with a node never Synced; then rename Alice | the key fields filled and the hand-back current; Mint's reason S4's wait line naming the node's state; after the rename, until the anchor call's result arrives (the window): key fields empty, Mint disabled with S4's wait line, no W2-HB-06; then the hand-back kept, Mint enabled | fails: stub keeps the key fields filled and Mint enabled in the window | "Current" computed only from step 3's result, so stale with no Synced node |

## Tests that change (spec W2-26)

Rule per file: rewrite in the RED commit of the step that changes it; delete only when a named new test replaces it;
re-bless only changed goldens, in their own commit. A test that changes outside the named classes is a miss of this
list: STOP and report, never edit the test to pass.

- Deleted at D2 (their rows go with the Sitting build): `crates/mr-gui/tests/sitting_build.rs`, `sitting_root.rs`,
  `sitting_screen.rs`.
- Rewritten at A1 (named by the spec), `crates/refugium-view/tests/create_menu.rs`: `s5_page_parts_order`,
  `s5_order_explanation`, `s5_make_commands`, `s5_record_command`, `s5_letter_help`, `s5_role_values`,
  `s5_shared_letter_refused`, `s5p_too_many_seeds`; `crates/mr-gui/tests/create_menu_behaviour.rs`:
  `s5_seeds_page_on_screen`, `s5p_seed_block_on_screen`.
- Rewritten at A2's GREEN (with the pin): `crates/refugium-view/tests/create_round.rs`,
  `create_request_fields_exhaustive` (its exhaustive `CreateRequest` pattern gains `root_record`; see "Pin step A2").
- Rewritten at A8: `crates/refugium-view/tests/save_file.rs`, four tests (the CHANGE line names them; the RED run
  must show exactly these four fail): `slp1_draft_roundtrip` (pins a written draft's `"schema": 1`),
  `slp1_draft_schema_refusals` and `slp1_t14_no_create_draft` (each takes schema 2 as the refused future schema), and
  `slp1_draft_fields_accounted` (its one key set for the Preset and Build my own drafts gains `"sitting"`, STOP-P5 (a)).
- Added at the A8 GREEN (coordinator rulings 2026-11-18, found by the GREEN run, not the RED run; the second CHANGE
  line names them): `save_file.rs` `slp1_draft_every_word_loads` (Q1: it edits a draft's plane and requires the
  byte-identical draft back; the loader now gives the new emergency-key seed its default make, so the test also
  updates `sitting.make` in its `loads_whole` input); `w2_sitting.rs` `w2p_draft_load_makes` (Q2: its A1 comment says
  "the draft is still schema 1", but `to_draft` now writes schema 2; it builds its schema-1 draft from the schema-2
  JSON, schema 1 and no `sitting`, as `w2_draft_schema2` does).
- Class rule at A1 (spec W2-26): every other Build my own test in `crates/refugium-view/tests/` and
  `crates/mr-gui/tests/` that types key records starts from `records_everywhere` (one new helper per suite's
  `support`), and every test whose expected letters, seat map or role values come from S5-4's defaults reads them
  shifted by E-W2-7 (A to B, B to C, the first free from B). **The list by name** is
  `design/PLAN_w2_mr_gui_sitting-changed-tests.tsv`, committed in the A1 RED commit: columns test, file, class
  (`records` or `letters`). No RED stub run can make it: a RED stub keeps today's behaviour (row `w2_make_defaults`:
  `make` none), so it fails no records test. Before the RED commit the implementer writes A1's model as an
  uncommitted spike, runs `nix develop .# -c cargo nextest run --locked -p refugium-view -p mr-gui --no-fail-fast -j 8`
  once to a file (`--no-fail-fast`: a run that stops early gives a short list), takes exactly the existing tests that
  fail in it as the list, and restores the tree; the RED commit (the TSV, the helpers, the rewrites, the stubbed
  rows) quotes that run's Summary line in its message, and the GREEN writes the model again. The letters class was
  also probed on a copy of main with the first free letter moved to B (section "Probe" below). A test that fails in
  the spike run and is in neither class, or fails at the A1 GREEN and is not on the list, is a STOP.
- Unchanged by spec: Preset entry tests, screenshot goldens (no Create round screen is drawn, S4-12). Goldens are
  not re-blessed by this plan.

- Rewritten at A9a-prep (coordinator ruling 2026-11-18): `crates/mr-gui/tests/round_screens.rs` `round_no_call_on_mock_time`
  (its source-scan allow-list gains `sitting_spawn.rs` with 1 timer line: the 20 ms `try_wait` poll of the `mr sit` child, a real
  process deadline the mock clock cannot drive).

### Recorded readings of A9 (built as read; confirmed by the coordinator 2026-11-18)

- A9-1: Receive's "saved minted Create item" is a finished-setup item (kind 3) of the open file with one card-text and one Create-draft record, matched to the Receive read by the card's strings (`balance::receive_warnings(&Body, &[String])`).
- A9-2: the label offer shows only when a card is Minted, the hand-back has a root block, `mint_at` is kept and the label is not added; after the add W2-L-03 shows and the offer goes; `mint_at` is written at the first Build my own Mint.
- A9-3: a mr refusal of the label run (code not 0, no card) returns `Refused(<the panel's failure lines>)`; the spec decides only the changed-card case (W2-L-02).
- A9-4: on reload a seed's key fields are filled from its saved hand-back with no anchor call (`fill_keys_from_read`); an item saved with the label added runs the label run again in its replay, and if that run does not give the same card the label flag drops and the offer returns.
- A9a-1 (reference model, architect run): `brought_letter(s) -> Option<BroughtLetter>` (label, hint, 17 `BroughtChoice` {letter, label, chosen, refusal}, `warning` W2-S-12, `record_warning` W2-S-13); `set_brought_letter(s, Option<char>) -> bool` (false: not brought, same answer, or refused; `None` is W2-S-09 and keeps the letter as provisional); `seed_letter_notice(s) -> Option<String>` (W2-S-14, the last move only). A seed brought again after leaving W2-S-03 is not known yet, its letter kept (`w2p_brought_answer_lasts`).
- A9a-2 (built reading, confirmed by the coordinator 2026-11-18): the question is hidden while the hand-back is kept: `read` holds the seed's letter, or `stale` is set (a stale hand-back is dropped from `read` and W2-HB-06 shows).
- A9a-3 (RULED, coordinator 2026-11-18): `sitting.known` is a JSON array of seed values in exactly the encoding of the `make` entries' `seed` field, in `make`'s seed order, no duplicates; no letters stored (the answer's letter is the seed's entry in `letters`). On load an entry naming a seed that is not a brought seed of the loaded model is ignored; a missing `known` means none known; a non-array is the malformed-draft refusal.

### Probe (letters class, run for this plan)

On a copy of rw main (4d3d21af) the one line of `create/menu/seeds.rs` that gives a seed the first free letter was
changed to skip A (E-W2-7 alone), and `cargo nextest run --locked -p refugium-view -p mr-gui` was run on the
Create suites (create_menu, create_round, save_file, create_menu_behaviour, create_round_behaviour,
create_menu_survivors, round_screens, save_load_behaviour; log
`/scratch/cache/rw-w2-plan-logs/exp-letters.txt`). Result: 615 run, 609 passed, 6 failed. The six: the spec names one
of them (`s5p_seed_block_on_screen`); the other five are in the letters class by the spec's own rule and are added
to the A1 CHANGE lines: `s4p_seat_blocks`, `s4_seat_derivation`, `s4_seed_letters`, `s5_role_seeds` (refugium-view,
create_menu) and `s4p_seeds_on_screen` (mr-gui, create_menu_behaviour). No other test in those suites reads a
default letter. The records class (the tests that type key records and then meet sitting seeds by default) cannot be
probed before the A1 model exists: the spike run of the class rule above lists it, and the spec's rule decides it.


## Errata (spec W2-25): where each is applied (STOP-P4 ruled (a))

An erratum edits a shipped spec file (named in the spec) in the GREEN commit of the step that makes it true; the
gate's `GATE:errata-applied` is a reviewer check, not a script check (the gate does not read the other specs).

| Erratum | Applied at | Note |
|---|---|---|
| E-W2-1 (UI D15, 12-word brought seeds) | A5 | |
| E-W2-2 (UI §4.6.3 item 3, one seed per role) | A1 | |
| E-W2-3 (UI §8.3, who makes a seed) | A1 | |
| E-W2-4 (S5-0 and S5-2's closing paragraph) | A1 | |
| E-W2-5 (save-load D-5 class table) | A8 | named by W2-23 item 11 |
| E-W2-6 (S4R superseded note) | D4 | named by W2-23 item 4 |
| E-W2-7 (S5-4 defaults from B) | A1 | |
| E-W2-8 (UI §4.6.4 "Making it") | B1 | |
| E-W2-9, E-W2-10, E-W2-11 | not this plan's: mr W1 lane | W1 changes; `w2-build-16`, `-18-5`, `-18-7` |

## Coverage map

`design/PLAN_w2_mr_gui_sitting-coverage.tsv`: columns spec line, quote, row or owner. Every normative sentence of
W2-1..W2-15, W2-17 and the W2-21, W2-23, W2-25 and W2-26 items has a line: a TRACE row, a plan row, a leg,
`covered by <row>` or `NOT:<owner>`. The gate checks each quote occurs in the spec (whitespace-normalised, on its
line), each row exists in the spec or in this plan, and every spec TRACE row is used by some line.

## FOLLOWUPS: each owed-to-build line and the commit that closes it

| Entry | Closed by |
|---|---|
| w2-build-01-pin | GREEN A2 |
| w2-build-02-phase-d-deletions | GREEN D2 |
| w2-build-03-phase-d-ci | commit D3 |
| w2-build-04-phase-d-followups | commit D4 |
| w2-build-05-step4-page | GREEN A1 |
| w2-build-06-i1-export | GREEN A3 |
| w2-build-07-spawn | GREEN A4 |
| w2-build-08-i2-read | GREEN A5 |
| w2-build-09-mint | GREEN A6 |
| w2-build-10-verified-no-label | GREEN A9 (A7 and A9 each note their half) |
| w2-build-11-draft-texts-tests | GREEN A8 |
| w2-build-12-phone-wallet | GREEN B3 |
| w2-build-13-spend-or-watch | GREEN B4 |
| w2-build-15-trace-file | commit A10 (created at D1) |
| w2-plate-title-fill | GREEN B4 (A texts at A8) |
| w2-trace-brought-request-letter | GREEN B2 |
| w2-closing-parentage-span | GREEN B3 |
| w2-build-16-w1-st-pp-05, w2-build-17-w1-spawn-env-note, w2-build-18-1-w1-plan-grammar, w2-build-18-3-w1-hot-brought-path, w2-build-18-4-w1-hot-found, w2-build-18-5-w1-hot-texts, w2-build-18-6-w1-hot-rows, w2-build-18-7-w1-note-errata | not this plan's: mr W1 lane (waits in the step table) |
| w2-hot-watch-balance, w2-hot-wallet-spend | not this plan's: phase "hot wallet" (open) |
| w2-real-terminal-e | not this plan's: W3 (open) |

**Deferred minors, owned by the build review (listed, not planned):** `w2-m-c9-duration`, `w2-m-export-next-time`,
`w2-m-stale-handback-kept`, `w2-m-emergency-person-rule-sites`, `w2-m-handback-hot-letter`,
`w2-m-phase-d-gate-scripts`, `w2-m-terminal-reap`, `w2-m-fast-refusal-text`, `w2-m-phone-wallet-heading-row`,
`w2-n-text-roles`, `w2-n-v01-keys-format`, `w2-n-q18-unused`, `w2-m-hot-words-null`,
`w2-m-hot09-other-answer-row`, `w2-m-export-again-handback-written`, `w2-m-x04-other-bytes-remedy`,
`w2-m-closing-in-after-reload`, `w2-m-si05-verify-lead`, `w2-r3-m-1`, `w2-r3-m-2`, `w2-r3-m-3`, `w2-r3-m-4`, `w2-r3-m-5`, `w2-r3-n-1`, `w2-r3-n-2`,
`w2-r1p-m-1`, `w2-r1p-m-2`, `w2-r1p-m-3`, `w2-r1p-m-4`, `w2-r1p-m-5`, `w2-r1p-m-6`, `w2-r1p-n-1`, `w2-r1p-n-2`, `w2-r1p-n-3`, `w2-r1p-n-4`, `w2-r1p-n-5` (review r1 of this plan; owner: the W2 build); `w2-r2p-m-1`, `w2-r2p-m-2`, `w2-r2p-m-3`, `w2-r2p-n-1` (review r2 of this plan; owner: the W2 build); `w2-r3p-m-1`, `w2-r3p-m-2`, `w2-r3p-m-3`, `w2-r3p-m-4`, `w2-r3p-m-5`, `w2-r3p-n-1` (review r3 of this plan; owner: the W2 build); `w2-d-a1-s1-minors`, `w2-d-a1-s2-m3-grown-on-a-silent` (W2 phase D whole-diff, filed on main 1826a95; owner: W2 A10, the A1 PR's review). `w2-a-s1-m1`, `w2-a-s1-n1`, `w2-a-s1-n2`, `w2-a-s1-n3`, `w2-a-s1-n4`, `w2-a-s2-m1`, `w2-a-s2-m2`, `w2-a-s2-n1`, `w2-a-s2-n2`, `w2-a-s2-n3`, `w2-a-s2-n4` (W2 phase A whole-diff s1 and s2, filed by the fold of the A1 PR's review; owner: W2 A10, the A1 PR's review). `w2-a-fs-m1`, `w2-a-fs-m2`, `w2-a-fs-m3`, `w2-a-fs-n1`, `w2-a-fs-n2` (scoped re-review of the s1 fold; owner: W2 A10, the A1 PR's review).
The FOLLOWUPS file names the "W2 plan" as owner of `w2-r3-*` ("spec text pass before the plan goes GREEN"); the brief
gives them to the build review, and none is a row here. If the build reaches a case one of them leaves open (for
example the next export time when a name is taken), it STOPs for the coordinator.

## Gates

`scripts/plan-w2-gate.sh` (env `PLAN SPEC COV FOLLOWUPS TRACE`; the file names are not written in any script, so
`ci/code-docs-check.sh` stays green). Modes: `static` (the spec gate and its self-test, the coverage checks, the
FILTER checks against the spec and the current tests, the `ci/code-docs-check.sh` run), `built` (a built phase:
`cargo nextest list` counts for every FILTER of the phase, fixtures, the phase D greps, the pin), `red-proof`
(the gate fails on broken input). Everything is run once to a file and grepped for `^FAIL` and `^RESULT`.

**What it does NOT cover:** whether a row's expected output is what the spec means beyond the quotes; the
planted-mutant runs (the build pastes them in each GREEN message); layout, colours, the spoken form; real
`mr-sitting`, a real terminal or a real node; the toolkit manual (no change expected, see above); a spec sentence
the coverage author did not list; `.github` content beyond the phase D greps.

**The full gate (every CI job), per phase, from the worktree root:** `fmt` (`cargo fmt --all --check`); `linux`
(`cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`, `cargo test --locked --workspace
--doc`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, and the same clippy with
`--target x86_64-pc-windows-gnu`); `windows` (nextest and doc tests on `x86_64-pc-windows-gnu`; CI on the head);
`policy` (`scripts/deny.sh --self-test`, `scripts/codec-check.sh` and `--self-test`, `scripts/check-unwrap-deny.sh`,
`scripts/check-unwrap-deny-plant-target-test.sh`, `ci/run-decision-test.sh`, `ci/code-docs-check.sh`); `xvfb`
(`develop .#xvfb`: `scripts/xvfb-tests.sh`, `scripts/w38-xvfb-diag.sh`); `regtest` (`scripts/regtest.sh` for
Core 31.1 and 26.0, the throwaway bitcoind of the script only). **Phase D only:** the `--features sitting` nextest
and clippy steps and `scripts/sitting-feature-check.sh` run on the D1 base to show the deleted build was green, and are
absent after D3. After D no `--features sitting` build exists, so phases A and B have none. The jobs that need CI
(windows, xvfb, regtest) are green CI on the head of each phase PR.

## FILTER lines (parsed by the gate; the count is the number of names)

Format: `FILTER <step> <package> <test target> <count> <names...>` runs `cargo nextest list --locked -p <package> --test
<target> -E 'test(=n1) | test(=n2) ...'` and requires exactly that many matches; `EXTEND` lines list the split
rows the step extends (they must already exist). `CHANGE` lines list the existing tests the step rewrites.

FILTER D1 refugium-view w2_sitting 1 w2_sitting_deleted
FILTER A1 refugium-view w2_sitting 19 w2_page_parts w2_page_all_records w2_make_defaults w2_cosigner_grown_warns w2_grown_letter_a_disabled w2_letter_defaults_from_b w2_brought_no_pills w2_root_section w2_no_root_when_none_grown w2_plate_count w2p_page_texts w2p_make_radios w2p_show_words w2p_signer_line w2p_brought_provisional w2p_root_texts w2p_plate_hint w2p_root_mask_shrinks w2p_sitting_seat_before_handback
CHANGE A1 refugium-view create_menu 12 s5_page_parts_order s5_order_explanation s5_make_commands s5_record_command s5_letter_help s5_role_values s5_shared_letter_refused s5p_too_many_seeds s4p_seat_blocks s4_seat_derivation s4_seed_letters s5_role_seeds
CHANGE A1 mr-gui create_menu_behaviour 3 s5_seeds_page_on_screen s5p_seed_block_on_screen s4p_seeds_on_screen
FILTER A2 refugium-view w2_sitting 1 w2p_pin_sitting_api
CHANGE A2 refugium-view create_round 1 create_request_fields_exhaustive
FILTER A3 refugium-view w2_sitting 8 w2_plan_bytes w2_plan_person_tokens w2_export_refusals w2p_sitting_section w2p_plan_absent_holders w2p_folder_kept w2p_export_refusal_missing w2p_unsynced_warning_scope
EXTEND A3 refugium-view w2_sitting 3 w2_brought_no_pills w2_root_section w2_no_root_when_none_grown
FILTER A4 refugium-view w2_sitting 3 w2_export_twice w2_not_linux_text w2p_command_quote
FILTER A4 mr-gui w2_sitting_behaviour 5 w2_spawn_argv w2_spawn_holds w2_spawn_early_exit w2_spawn_fallback w2p_copy_command
FILTER A5 refugium-view w2_sitting 8 w2_handback_reads w2_handback_refusals w2_brought_letter_read w2_brought_letter_record_clash w2_networked_warns w2p_handback_not_automatic w2p_read_other_file w2_handback_hot_parent_differs
FILTER A6 refugium-view w2_sitting 5 w2_stale_on_change w2_mint_request w2_mint_records_only w2p_mint_gate_reason w2p_mint_temp_write_failure
FILTER A6 mr-gui w2_sitting_behaviour 1 w2_mint_real
EXTEND A6 refugium-view w2_sitting 1 w2_cosigner_grown_warns
FILTER A7 refugium-view w2_sitting 4 w2_verified_no_warning w2_verify_code w2_holder_word w2p_verified_yes_silent
FILTER A7 mr-gui w2_sitting_behaviour 2 w2_check_plate_other_file w2_check_plate_spawns
FILTER A8 refugium-view w2_sitting 3 w2_draft_schema2 w2_texts_unique w2p_draft_schema_above_2
CHANGE A8 refugium-view save_file 4 slp1_draft_roundtrip slp1_draft_schema_refusals slp1_t14_no_create_draft slp1_draft_fields_accounted
CHANGE A8 refugium-view save_file 1 slp1_draft_every_word_loads
CHANGE A8 refugium-view w2_sitting 1 w2p_draft_load_makes
FILTER A9 refugium-view w2_sitting 1 w2_receive_warns
FILTER A9 mr-gui w2_sitting_behaviour 1 w2_label_offer
FILTER A9a refugium-view w2_sitting 5 w2_brought_letter_table w2_brought_letter_moves w2_brought_letter_refused w2p_brought_answer_lasts w2p_brought_moves_onto_a
EXTEND A9a refugium-view w2_sitting 3 w2_draft_schema2 w2_texts_unique w2_brought_letter_read
FILTER B1 refugium-view w2_sitting 7 w2_hot_plan_block w2_hot_brought_plan_block w2_hot_offer_list w2_hot_emergency_parent w2p_hot_words w2p_hot_default_no w2p_hot_draft_keys
EXTEND B1 refugium-view w2_sitting 4 w2_page_parts w2_plate_count w2_not_linux_text w2_draft_schema2
EXTEND B1 mr-gui w2_sitting_behaviour 1 w2_spawn_argv
FILTER B2 refugium-view w2_sitting 3 w2_hot_request w2_hot_brought_request w2_hot_missing
FILTER B2 mr-gui w2_sitting_behaviour 1 w2_hot_mint_real
EXTEND B2 refugium-view w2_sitting 2 w2_hot_emergency_parent w2_brought_letter_record_clash
FILTER B3 refugium-view w2_sitting 2 w2_closing_files w2_closing_result_of_another_card
EXTEND B3 refugium-view w2_sitting 2 w2_hot_emergency_parent w2_receive_warns
FILTER B4 refugium-view w2_sitting 1 w2_spend_or_watch
EXTEND B4 refugium-view w2_sitting 2 w2_verified_no_warning w2_texts_unique
EXTEND B4 mr-gui w2_sitting_behaviour 1 w2_check_plate_spawns

