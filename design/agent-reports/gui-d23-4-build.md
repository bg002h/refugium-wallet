# GUI D23-4 build report: Restore steps 1 to 5: inputs and Check

Implementer: Opus, high effort, one implementer (plan lane D23, "Implementer
protocol"). Branch `build/d23-4` off `origin/main` 618eb22 (PR #30 merge),
worktree `/scratch/code/shibboleth/rw-build-d23-4`, target dir
`/scratch/code/shibboleth/rw-build-d23-4-target`. Draft PR #31 (no `.github/`
change; no golden changed).

## Outcome

All 25 planned rows written by their exact names, failing at RED (none
compiles), passing at GREEN; one row added. Every gate job green locally on
f515dd7 (the code head). Three STOPs, each committed on its own with a
provisional build its ruling replaces; no row asserts a provisional product
choice (STOP 1 is a fixture choice and names its third case).

Pin check: mnemonic-refugium `origin/master` is 922027fe, the pin the plan
names (`Cargo.toml` and `Cargo.lock` at 922027fe). Every fixture text the rows
assert was run on `mr` 922027fe (`mr --version`: `0.1.0-dev (922027fe)`)
before RED: the restore set passes with `verify: passed`; without seat checks
`verify: passed, but seats @0, @1 are only filled: …`; the missing plate's
`mr: seat @1, letter P: no seed and no plate given: …` (exit 1); the typed
digest's `card digest: matches`; `0000000000000000`'s "this is not that
engraving"; the set id as digest's `--set-id` text; the mistyped card's
checksum text; reversed unbound plates pass (`plate 1 → seat @1`); capitals
and group spaces pass.

## Rows: planned vs written vs added

| File | Planned | Written | RED | GREEN |
|---|---|---|---|---|
| `crates/refugium-view/tests/restore_check.rs` | 23 | 23 + 1 added | does not compile | pass |
| `crates/mr-gui/tests/restore_behaviour.rs` | 1 | 1 | does not compile | pass |
| `crates/mr-gui/tests/node_screen.rs` | 1 | 1 | does not compile | pass |

Planned 25, written 25, added 1: `restore_fields_take_seed_rule` (FOLLOWUPS
`gui-plan-d24-r1-deferred-minors` tests M-9, its D23-4 part; added after GREEN,
passing on GREEN f442e1a). No row passed at RED. RED's errors (`cargo build
--tests --keep-going`): unresolved `refugium_view::restore`,
`mr_gui::ui::RestoreBridge`, no `Route::Restore` (both enums).

RED test code fixed in GREEN, no assertion changed: `restore_behaviour.rs`
finds the rail's steps by their spoken labels ("Step <n>, <title>, …",
`RailStep`'s accessible label), not the bare title; `restore_check.rs` three
clippy `cloned_ref_to_slice_refs`, one assertion added on the recorder's
`seat_checks` (its field was unread), a comment's FOLLOWUPS section name.

Mutation checks on GREEN (each applied, `restore_check` run, reverted; log
`rw-d23-4-logs/mut.log`): results kept across rows E18/E25 (epoch ignored):
`check_waits_when_not_reachable` fails; Check gated on Synced only (no job
line): `check_waits_for_synced`, `check_export_after_verify_only` fail; export
at the session tip (height 100): `check_export_after_verify_only` fails; a tip
read before verify: 13 rows fail, `check_export_after_verify_only` and
`check_missing_plate_refused_at_verify` among them. Each row's Catches cell
is thereby shown failing.

## Existing tests and goldens

In RED, as "Existing tests and goldens" lists for D23-4: `behaviour.rs`
`start_actions_need_no_profile` rewritten (old: the start button opens
`Route::OpenFromPlates`; new: it opens `Route::Restore`, UI §12.1);
`start_flows_show_no_profile_chrome`'s two stand-in presses re-pointed to
`invoke_navigate(Route::OpenFromPlates)`, assertions unchanged; `shell.rs`
`routes_round_trip` lists `Route::Restore`. No test deleted. No golden changed
(the start screen's text is unchanged; `shell-open-from-plates` is rendered
through its route), so no re-bless commit.

## What GREEN built

- `refugium-view::restore` (model): the rail's six steps (1 to 5 open, 6 not
  yet: D23-5), Restore opening at step 2 when Synced and at step 1 otherwise;
  "What each field accepts" (seed rule on every field, whitespace rule per
  value, card lines beginning `mr1` in either case, blank lines and empty
  entries dropped, the digest of 16 hex digits sent without spaces as typed,
  plate entries and key-record entries, seat checks stripped of backticks and
  `--seat-check ` and parsed, step 4's Continue); the two requests (only
  `card`, `digest`, `keys`, `seat_checks`, and export's `height`/`time`);
  Check as a job (`api::verify`; only on code 0 `getblockchaininfo` held to
  row R14, then `api::export` at that read); step 5's states S5-1 to S5-5,
  "Set id" / "Card digest", verify's panel first, Restore's legend lines;
  rows E1, E2, E4, E18, E24/E34 (verify's panel, the row's text, the earlier
  state kept: PMD-7q), E25; "Watch this setup"'s gate. A `RestoreApi` seam
  (the real calls, or a test's recorder). `create::Gate`'s constructors are
  `pub(crate)` so Restore shares the type.
- `refugium-node`: `Node::results_epoch` (moves when a Connect starts, row
  E25, and when a job ends by R1 to R4, R12 or R13, row E18); D23-5 can use it
  for "scanned" and the kept results.
- `mr-gui`: `restore_round` (RestoreBridge; each Check on `worker::mr_call`),
  `ui/round/restore.slint` (step 1 is the Node screen itself), `Route::Restore`
  with the status bar; the start screen's button calls `RestoreBridge.opened`
  then navigates.

## Readings taken (for the reviewer; not STOPs)

1. Labels the spec gives are used verbatim ("Card strings", "Card digest (from
   your kit notes)", "Plate", "Seat check", "Add another", "Check", "Watch this
   setup", "Set id", "Card digest"); step headings are §12.1's screen names;
   steps 1 to 4 have a "Continue", always enabled except step 4's (spec).
2. Every step 1 to 5 opens from the rail at any time ("every step can be
   revisited"); a Connect that gives Synced while step 1 shows does not move
   the step.
3. "An input of steps 2 to 4 changes" (row E1) = the request values, or whether
   a refusal shows, change; retyping the same value is none (D23-3 reading 4).
4. Check's gate: the running job's line first (FOLLOWUPS
   `gui-plan-d24-r1-deferred-minors` tests M-4, as D23-3 reading 10), then
   "Check waits for a synced node (Node: <state>).", then STOP 3.
5. While a Check runs, step 5 shows "mr is working. This can take a minute."
   only (row E4), not the earlier results.
6. verify code 0 whose last line is neither `verify: passed` nor `verify:
   passed, but …` (unreachable at 922027fe: those are its only code-0 lines
   for these requests) fails closed, as verify's usage state.
7. "Watch this setup" shows its gate (enabled on S5-1, S5-2) but its press
   only logs until D23-5 builds the run.
8. The key-record refusal keeps the spec's literal `@<i>` (it describes the
   kit-note line for each seat).
9. A Check ended by R10/R14 (rows E24/E34) shows its verify panel and the row's
   text until the next input change, Check or Connect.

## STOPs

Autonomous run (Brian 2026-10-20 "Maintain autonomous workflow"): each STOP is
written and committed on its own, every row it does not touch continues, and
no option is picked (each runs a named provisional build).

| Id | Question | Spec | Provisional build |
|---|---|---|---|
| `gui-d23-4-stop-1.md` | The fixture for another wallet's plate; JR-7's "without one, amber" against a card that declares fingerprints | contradicts the build (mr 922027fe refuses another wallet's own plate with or without a seat check) | A: `OTHER1` (foreign key under the declared fingerprint) gives both spec outcomes; `FOREIGN1` (its own fingerprint) pinned as refused; no product code |
| `gui-d23-4-stop-2.md` | `<n>` in "Line <n>" / "Entry <n>" after a dropped blank | silent | count every line and entry shown |
| `gui-d23-4-stop-3.md` | What "not kept" keeps; Check while a value is refused or no card line is given | silent | text kept in the field, not sent; Check disabled with the first refusal's text (no text for a missing card) |

## FOLLOWUPS reconciliation (owning phase D23-4)

Recorded on each line in `design/FOLLOWUPS.md` (commit cb5e84d):

- Done: r1 restore M5 (`restore_digest_sent_without_spaces`), r2 restore M4
  (PMD-7e, `restore_blank_lines`), `gui-plan-d24-r1-deferred-minors` tests M-9
  D23-4 part (row added), `gui-plan-d23-r1-deferred-minors` tests M-5 (fixture
  named; its spec half is STOP 1).
- STOP: `gui-plan-d23-r3-deferred-minors` tests M-2 (STOP 2).
- Reading: `gui-plan-d24-r1-deferred-minors` tests M-4 (Check's side, reading 4).
- Still deferred (spec text frozen at draft 24; no build effect; the whole-diff
  review re-grades): r1 restore M2, r2 restore M6, r3 restore M1, r4 restore M1.

## Gate (phase close)

Local, on f515dd7 (each run once, captured under
`rw-build-d23-4-target/gate/`):

```
fmt exit=0
nextest exit=0          Summary [ 14.637s] 377 tests run: 377 passed, 4 skipped
doc exit=0
clippy exit=0
clippy-win exit=0       (x86_64-pc-windows-gnu)
deny exit=0             advisories ok, bans ok, sources ok; self-test passed
codec exit=0
codec-self exit=0
unwrap exit=0           planted unwrap fails; unplanted tree passes
xvfb exit=0             Summary [ 6.957s] 4 tests run: 4 passed, 0 skipped
regtest31 exit=0        regtest: Core 310100: 2 of 2 rows passed
regtest26 exit=0        regtest: Core 260000: 1 of 1 rows passed
regtest-clippy exit=0
tree exit=0             (release graph enables no test-regtest)
toml exit=0             (no Cargo.toml enables test-regtest)
rows exit=0             Starting 25 tests across 3 binaries (7 tests and 37 binaries skipped)
                        Summary [ 1.112s] 25 tests run: 25 passed, 7 skipped
```

The phase's rows, by `python3 scripts/plan-d23-coverage.py
design/IMPLEMENTATION_PLAN_mr_gui_v1.md --filters D23-4`: "default 25" (no xvfb
or regtest rows); nextest started 25, the planned count. The windows and g13
jobs are CI-only; PR CI is not waited on (Brian 2026-10-20). Cores fetched by
`ci/regtest/get-core.sh` (pinned SHA-256); their extracts are left in
`~/.cache/bitcoin-core/run.bFdzDJ` and `run.RfzShJ` (a hook blocks `rm -rf`).

## Measurement points

- Commits (`git log 618eb22..`): RED 1 (6135751); STOP files 3; GREEN 1
  (f442e1a); added row 1 (f515dd7); FOLLOWUPS 1 (cb5e84d); this report 1.
- RED rows: planned 25, written 25, added 1.
- STOPs: 3 (above); rulings pending.
- Gate failures before the first green gate, by job: fmt 1 (a pre-commit
  `cargo fmt --check` after clippy edits; amended into GREEN before any push),
  clippy 1 (pre-commit: three `cloned_ref_to_slice_refs` in RED rows), rows 1
  (`restore_screens_render_model` looked for bare rail titles). No gate run
  failed after GREEN was committed.
- Size (`git diff --stat 618eb22..cb5e84d`): 22 files changed, 3414
  insertions(+), 22 deletions(-) (3 STOP files; no PNG).
- Tests added: 26 (25 rows, 1 added row).
- Wall-clock: branch 2026-10-20 09:51 -0700; RED 10:09; GREEN 10:20; local
  gate green and PR #31 opened 10:25 (gate end); merge pending.
