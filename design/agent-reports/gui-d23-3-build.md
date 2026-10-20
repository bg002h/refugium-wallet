# GUI D23-3 build report: Create steps 1 to 5 on `api::create`

Implementer: Opus, high effort, one implementer (plan lane D23, "Implementer
protocol"). Branch `build/d23-3` off `origin/main` 6d39a03 (PR #25 merge),
worktree `/scratch/code/shibboleth/rw-build-d23-3`, target dir
`/scratch/code/shibboleth/rw-build-d23-3-target`. Draft PR #26 (no `.github/`
change; it changes `flake.nix`, below).

## Outcome

All 53 planned rows written by their exact names, failing at RED (none
compiles), passing at GREEN; one row added. Every gate job green: local on the
code head ea49ccb, CI on d9dd2b3 (CI run 39408745072, G-13 run 39408744943).
Eight STOPs, each committed on its own with a provisional build its ruling
replaces; no row asserts a provisional choice (two rows leave out the part a
STOP holds). One build fix outside the plan: the G-13 job's linux-portable
build did not link (zig 0.16, below). FOLLOWUPS
`gui-d23-2-whole-diff-deferred-minors` M-3 closed.

Pin check: mnemonic-refugium `origin/master` is 922027fe itself
(`merge-base --is-ancestor 922027fe origin/master` exits 0), the pin the plan
names. Every fixture value the plan gives was run on mr 922027fe before RED
(the example card c28a084c0fcb06a1 / 7cd98b1f15bf0b1b; the `--same-seed`
fixture's refusal at 324,700 and 324,699, and a7ff7335fd5c15ce /
10f0160bf51b65c7 with the field set; the path line at height 100): each as
the plan says.

## Rows: planned vs written vs added

| File | Planned | Written | RED | GREEN |
|---|---|---|---|---|
| `crates/refugium-view/tests/create_round.rs` | 50 | 50 | does not compile | pass |
| `crates/mr-gui/tests/create_round_behaviour.rs` | 3 | 3 + 1 added | does not compile | pass |

Planned 53, written 53, added 1: `node_screen_gated_during_mint` (FOLLOWUPS
`gui-d23-2-whole-diff-deferred-minors` M-3; it fails with the old gating, no
job line on the Node screen during a Mint). Also added, not a row:
`wizard_texts.rs` `twelve_word_refusal_is_the_pinned_mr_template_filled`
(the plan's D23-3 GREEN item: the one §8.4 row the stand-in fixtures held
unpinned). No row passed at RED. RED's errors (`cargo build --tests
--keep-going`): unresolved `refugium_view::create`, `mr_gui::ui::CreateBridge`,
no `Route::CreateSetup` (both enums), no `NodeBridge::get_job_running`.

Cases added inside rows for FOLLOWUPS items D23-3 owns:
`gui-plan-d23-r3-deferred-minors` tests M-4 (the wrong-path record without
its label), M-5 (Advanced `classic` to Guided), M-6 (role and kit-letter
changes keep keys), M-10 (`classic`'s mapping), M-11 (`@7=`, past the last
seat); `gui-plan-d24-r2-deferred-minors` tests M-3 (case (g), a constructed
code-0 `None`).

RED test code fixed in GREEN, no assertion changed (each named in its
commit): `create_request_fields_exhaustive` destructures `&r`
(`CreateRequest` has a `Drop`) and derefs its bindings;
`create_steps_6_to_9_disabled` drops a needless `as_deref` (clippy);
`create_round_behaviour.rs`'s window is 1440 x 40000 (the testing backend
finds only elements inside the window; the Minted panel is taller than
2400 px).

Mutation checks on GREEN (each applied, the 50 model rows run, reverted):
Mint at the session tip: `create_step4_request_tip`,
`create_consent_tick_is_a_mint` fail; Mint's gate ignoring a running job:
`create_step4_mint_disabled` and 2 more; a failed re-Mint clearing the card:
`create_remint_failure_keeps_card`; a re-Mint refusal in the card's place:
the same; the path line drawn while not Synced: `create_waits_when_not_synced`;
a consent tick as a bare call at the last Mint's tip:
`create_consent_tick_is_a_mint`; no key clear on a letter change:
`create_key_cleared_on_letter_change`, `create_cleared_text_lifetime`. One
mutant survived, as expected: the saved mark kept across a different card
(a change always clears the card first, so no reachable path shows a second
card over a saved one). The added row: the Node screen gated on a Connect
only fails it.

## Existing tests and goldens

As "Existing tests and goldens" lists for D23-3, in RED: behaviour.rs
`start_screen_lists_every_profile` (buttons "Open a setup from its plates",
"Connect to your node" → "Create a setup", then those two) and keyboard.rs
`keyboard_only_from_start_to_a_screen` (two stops → three); shell.rs
`routes_round_trip` lists `Route::CreateSetup`. No test deleted. Goldens
re-blessed in their own commit (ea49ccb): `shell-start` and
`shell-start-narrow` at 1x, 1.5x, 2x (6 files); none other changed or was
removed.

## What GREEN built

- `refugium-view::create` (model): step 1 (Guided and Advanced presets from
  mr's `TEMPLATE_PRESETS`, the slot table, Manual disabled; PMD-7i), step 2
  (rows, roles, tokens, kit letters, heir card modes, seat letters, the
  sibling tick, the letter table from `block_table()`; PMD-7d), step 3 (key
  fields: seed rule, whitespace rule, PMD-7h, SLIP-132; "Cleared …", PMD-7j;
  the path line at the session tip, no Core call), step 4 (Mint as a job:
  its own `getblockchaininfo`, row R14, then `api::create`; consent ticks as
  Mint jobs, D24-E1; Minted, code 1/2; MR-2 and MR-3; save; the close
  question), step 5, the rail. A `CreateApi` seam (the real call, or a
  test's recorder). `refugium-node`: `JobRun::tip`.
- `mr-gui`: `create_round` (CreateBridge; path calls and Mints on
  `worker::mr_call`; the save dialog; the close question on the window's
  close request), `ui/round/create.slint`, "Create a setup" on the start
  screen, `Route::CreateSetup` with the status bar. `node_screen::NodeHandle`
  shares the session's node with Create and tells it when the node changes;
  the Node screen gates its fields and job line on any job.
- `flake.nix` (d9dd2b3): linux-portable compiles target C with `-g0`. The
  G-13 run on 3caf542 failed: ld.lld "undefined symbol:" with no name, from
  secp256k1-sys's C object. zig 0.16's `zig cc` with debug info and
  `-ffunction-sections` writes some section symbols as undefined
  (`readelf -s`: 5 `SECTION LOCAL DEFAULT UND`); the binary first links that
  object here (Create calls `api::create`). Locally: `-g0` 0 such symbols,
  `-fno-function-sections` 0, `-O2` 5; `nix build .#linux-portable` then
  links. The binary is stripped, so nothing shipped changes. Logged in
  `/scratch/code/papercuts.md`.

## Readings taken (for the reviewer; not STOPs)

1. **Labels the spec does not word**, taken from its own nouns: "Name",
   "Seeds this kit holds", "Seat @<j>'s seed letter", "Seat @<j>'s key
   record", "Slot table", "Add a participant", "Remove", heir modes
   "Sealed", "Open", "Executor: <token>", "Continue", step headings and rail
   titles from §8's table; a consent tick's label is mr's flag
   (`--same-seed`: "the box that names it").
2. **Starting states**: no preset, no row, each new row without a role (so
   PMD-7d's "every row has a role" can fail), heir card Sealed (§9).
3. **"Returns the wizard to step 4"**: read as progress (step 5 closes; a
   shown step that closes falls back to the highest open one), not a jump
   away from the step being edited.
4. **A change** is an actual value change of a step 1 to 3 input, a name
   included (§8.3 "Any change"); typing the same value again is none.
5. **Continue** shows only when the next step is open, so there is no
   disabled Continue needing a reason (§8.1).
6. **Kit letters** are 16 tick boxes, A to P; **seat letters** a text field
   under the spec's rule, exactly one character (" k " is refused).
7. **`heir_card`** is sent for every heir (`<token>=sealed` by default): run
   on 922027fe, the example's card, set id and digest are unchanged; only the
   kit notes' re-mint line then names `--heir-card`.
8. An executor heir whose helper row is gone sends `executor:` with no token;
   mr refuses (fails closed).
9. **Path line**, Synced but no result yet: "… (Node: Synced)." (FOLLOWUPS
   `ui-spec-d24-r1-create-balance-send` M-3, deferred, literal).
10. **Mint's gate**: a running job's line first, whenever a job runs
    (§4.2.1 "While a job runs, every input that starts a job is disabled,
    with the running job's line beside it"; FOLLOWUPS
    `gui-plan-d24-r1-deferred-minors` tests M-4), otherwise the waits text
    with the node state's name.
11. A Mint's reply text (R10, R14, Node not reachable) replaces a refusal
    state shown with no card; with a card, the card stays (MR-2).
12. Save writes each kept panel line followed by a line break.
13. The presets come from `mr_codec::app::create::TEMPLATE_PRESETS` (public,
    `#[doc(hidden)]` module) at the pin.

## STOPs

Brian is asleep: each STOP is written and committed on its own, every row it
does not touch continues, and no option was picked (each runs a named
provisional build).

| Id | Question | Spec | Provisional build |
|---|---|---|---|
| `gui-d23-3-stop-1.md` | The consent tick while the node is not Synced (the plan's known open point) | silent | the tick takes Mint's gate (disabled, Mint's waits text) |
| `gui-d23-3-stop-2.md` | Unticking a consent, or Advanced to Guided, on a Minted card | contradictory (§8.3 Gating's two sentences) | the consent changes only; the card stays |
| `gui-d23-3-stop-3.md` | When the "This Mint was refused" panel goes | silent | at the next Mint job's start, and when the card clears |
| `gui-d23-3-stop-4.md` | PMD-7d's "the sibling question is answered" with only a tick (PMD-2) | contradictory (rulings) | always answered; mr's refusal stands without the tick |
| `gui-d23-3-stop-5.md` | §8.3's wrong-path example "with the `--keys` legend line": the panel names no `--keys` at 922027fe | contradicts the build (and §4.1.1) | §4.1.1's rule: no line; the row leaves that part out |
| `gui-d23-3-stop-6.md` | Tokens after a row is removed | silent | renumber |
| `gui-d23-3-stop-7.md` | The save dialog's texts (field label, way back, replace question, failure) | silent | "Save to", "Go back", "A file already exists at <path>. Replace it?" / "Replace", "Refugium could not write <path>: <error>." |
| `gui-d23-3-stop-8.md` | A change to steps 1 to 3 while a Mint job runs | silent | the job's result is not shown |

## FOLLOWUPS reconciliation (owning phase D23-3)

Recorded on each line in `design/FOLLOWUPS.md` (commit cc631eb):

- Done: `gui-d23-2-whole-diff-deferred-minors` M-3 (closed, row added);
  `gui-plan-d23-r3-deferred-minors` tests M-4, M-5, M-6 (cases in rows),
  M-10 (`classic` asserted; no plan fixture makes mr name the other
  three consents), M-11 (built, asserted); `gui-plan-d24-r2-deferred-minors` tests
  M-3 (case (g)).
- STOPs: `gui-plan-d24-r1-deferred-minors` tests M-1 and build M-2 (STOP 1);
  `gui-plan-d24-r3-deferred-minors` M-2 (STOP 2); `gui-plan-d24-r2-
  deferred-minors` tests M-1 (STOP 3); `gui-plan-d23-r3-deferred-minors`
  tests M-3 (STOP 6).
- Reading: `gui-plan-d24-r1-deferred-minors` tests M-4 (reading 10; D23-4
  owns Check's side).
- Still deferred (no build effect, or spec text frozen at draft 24; the
  whole-diff review re-grades): `gui-plan-d23-r3` tests N-1 (built, no row);
  `gui-plan-d24-r2` tests M-2; the spec Minors the plan's table owns to
  D23-3 (r1 create M-1, M-4, M-5; r2 create M-1, M-2, M-3 legend part, N-1;
  r3 create M-1, M-3; r4 create M-1, M-2; d24 r1 create-balance-send M-3).
- Already closed before this phase: `gui-d23-1-whole-diff-deferred-minors`
  M-1 (`round_fields::install` is called by `shell::install` since D23-2).
- Provisional decisions owed to Brian (`gui-d23-2-provisional-stops`): built
  on as applied; this phase changed none of them.

## Gate (phase close)

Local, on ea49ccb (each run once, captured to a file under
`rw-build-d23-3-target/gate/`):

```
fmt exit=0
nextest exit=0        Summary [ 14.484s] 327 tests run: 327 passed, 4 skipped
doc exit=0
clippy exit=0
clippy-win exit=0     (x86_64-pc-windows-gnu)
deny-self-test exit=0 advisories ok, bans ok, sources ok; self-test passed
codec-check exit=0
codec-check-self-test exit=0
unwrap-deny exit=0    planted unwrap fails in refugium-view and refugium-node; unplanted tree passes
xvfb exit=0           Summary [ 6.956s] 4 tests run: 4 passed, 0 skipped
regtest-31.1 exit=0   regtest: Core 310100: 2 of 2 rows passed
regtest-26.0 exit=0   regtest: Core 260000: 1 of 1 rows passed
regtest-clippy exit=0
release-graph-no-test-regtest exit=0
cargo-toml-no-test-regtest exit=0
rows exit=0           Starting 53 tests across 2 binaries (1 test and 36 binaries skipped)
                      Summary [ 1.168s] 53 tests run: 53 passed, 1 skipped
```

The phase's rows, by `python3 scripts/plan-d23-coverage.py
design/IMPLEMENTATION_PLAN_mr_gui_v1.md --filters D23-3`: "default 53" (no
xvfb or regtest rows); nextest started 53, the planned count. Cores fetched
by `ci/regtest/get-core.sh` (pinned SHA-256).

CI on d9dd2b3: run 39408745072 success (linux, windows, xvfb, policy,
regtest), 2026-10-20 10:33 to 10:39 UTC; G-13 run 39408744943 success
(linux-portable, windows, linux-nix-native, G-8), 10:33 to 10:59 UTC. On
3caf542: CI run 39406277052 success; G-13 run 39406276951 failure
(linux-portable link, fixed by d9dd2b3).

## Measurement points

- Commits (`git log 6d39a03..`): RED 1 (2d03fcf); STOP files 8; GREEN 2
  (fce8b84 model, 3caf542 screens); re-bless 1 (ea49ccb); FOLLOWUPS 1
  (cc631eb); build fix 1 (d9dd2b3); this report 1.
- RED rows: planned 53, written 53, added 1.
- STOPs: 8 (above); rulings pending.
- Gate failures before the first green gate, by job: nextest 1 (a pre-gate
  run: the two start goldens before their re-bless), clippy 1 (pre-commit:
  `needless_option_as_deref` in a RED row), g13 1 (CI: the zig link,
  fixed in d9dd2b3). No gate run failed after GREEN was committed but G-13's.
- Size (`git diff --stat 6d39a03..d9dd2b3`): 40 files changed, 6016
  insertions(+), 33 deletions(-) (6 golden PNGs; 8 STOP files).
- Tests added: 55 (53 rows, 1 added row, 1 `wizard_texts` pin).
- Wall-clock: branch 2026-10-20 02:25 -0700; RED 02:45; GREEN screens 03:06;
  CI green 03:39; G-13 green 03:59; merge pending.
