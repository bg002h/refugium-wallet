# GUI plan draft 9 (lane D23, slim): author's report

Author: Opus, medium effort (Brian approved, 2026-10-19), from the brief
`coordinator/briefs/gui-plan-create-restore-author.md`. Plan commit 1ae6e65 on
`plan/ui-create-restore` (draft PR bg002h/refugium-wallet#21), from main 54d35b3.

## Size

- Plan file: 5454 lines; lane D23 (from "### Lane D23" to "## 6."): 967 lines.
- Drafts 1 to 8's phases unchanged; the status block, §0 (two baseline rows) and §6
  (one paragraph) gain draft 9's lines.

## Phases

| Phase | Goal | RED tests |
|---|---|---|
| D23-0 | mr-codec pin to 922027fe; API smoke (incl. the §8.3 example card) | 7 |
| D23-1 | calling mr, the "What mr printed" panel, legends, seed and whitespace rules | 17 |
| D23-2 | refugium-node: transport, checks 1-10, Replies R0-R11, Reconnecting, Give-up, job lock, Node screen; regtest harness and CI job | 55 |
| D23-3 | Create steps 1-5 on `api::create` | 48 |
| D23-4 | Restore steps 1-5 (inputs, Check, step 5 states) | 23 |
| D23-5 | Restore step 6 items 1-8 and the run-state table E1-E28 | 52 |
| D23-6 | Balance and Receive | 25 |
| D23-7 | Send: one unsigned PSBT | 33 |
| D23-8 | per-screen checks; signet walk with Brian | 6 |

Total: 266 named tests, of them 15 regtest rows (`#[ignore]`, `scripts/regtest.sh`;
Core 31.1 and 26.0, local and a new CI `regtest` job). Counts are the output of
`python3 scripts/plan-d23-coverage.py design/IMPLEMENTATION_PLAN_mr_gui_v1.md --check`.

## Coverage-table totals by spec table

Totals: Checks table (§4.2.1): 12 rows, 16 row-test links; Replies after Connect (§4.2.1): 12 rows, 22 row-test links; One Core job at a time and N's facts (§4.2.1, §12.1): 2 rows, 4 row-test links; Step 6's run state, per wallet N (§12.1): 28 rows, 41 row-test links; Step 5 states (§12.1): 5 rows, 5 row-test links; Balance and Receive (§12.2): 14 rows, 28 row-test links; Send (§12.3): 14 rows, 33 row-test links; Create journeys (§8.3): 11 rows, 13 row-test links; Restore journeys (§12.1): 22 rows, 26 row-test links; Send journeys (§12.3): 14 rows, 16 row-test links.

Every row of every listed table has at least one test (the script fails otherwise).

## Pin check (brief item 2)

922027fe (`Merge pull request #104 from bg002h/build/mr-codec-api`) is on
mnemonic-refugium master (`merge-base --is-ancestor` exit 0). It exports
`mr_codec::api::{create, verify, export, address}`, `Outcome`, `ScriptedIo`,
`MintedCard`, `WatchDescriptor` and the requests as the API spec says
(`CreateRequest` has 71 fields, with every name UI §8.3 uses), plus `par::STACK_BYTES`,
`seeds::block_table()` and `seatcheck::parse`. The API spec is byte-identical to
94757414's. The codec files the UI spec cites outside `app/` are unchanged, and the
cited `mr-cli` texts are now in `crates/mr-codec/src/app/` (texts found; line
numbers moved). The workspace and mr-codec `Cargo.toml` are unchanged from f8f8b786, so
the bump is `Cargo.toml` rev plus one `Cargo.lock` line. There is no `vendor/`
(crane vendors from the lock; G-13 proves it). No API the spec relies on changed, so no
STOP.

## Must-decides (Brian rules before D23-0)

- PMD-1 regtest network seam: recommend Regtest only behind a test feature.
- PMD-2 sibling list form: recommend not offered this round (tick only).
- PMD-3 "Print…": recommend shown disabled with a save-and-print text.
- PMD-4 save dialogs: recommend an in-app path dialog (no new crate).
- PMD-5 Password field: recommend masked/zeroized minimum; the rest of U1's widget later.
- PMD-6 entry points: recommend the start screen's Signet actions only; hide the
  stand-in dashboard.
- PMD-7a-7s: 19 Minors whose fix needs a ruling, each with a recommendation.

## FOLLOWUPS dispositions

78 items in ui-spec-d23-r1 to r11 and r9-must-decide: 20 Assigned (built with a named
test, as the reading the frozen spec gives), 19 PMD-7, 30 Deferred (UI spec draft 24),
9 Closed (confirmed by a named test). The entries' owning-phase lines now point at the
plan's table. New entries: `mr-gui-api-anytime-input-weight`, `mr-gui-api-current`
(cross-repo, companions pending) and `gui-plan-d23-must-decide`.

## Not covered

- No test is compiled. Test names and Expected cells are text, and a reviewer must
  check that each test can fail.
- The coverage script checks that every row has a link. It does not check that a test
  pins all of its row's columns.
- The Windows-host and G-13 CI jobs run only on the build's PRs.
- Text-only Minors deferred to UI spec draft 24 get no build change.
- Not verified: whether mr accepts a signet-minted card on `Network::Regtest` (PMD-1
  says what happens if it does not), and whether `arboard` offers exclusion from
  clipboard history on every OS (a STOP if not).
- Not reviewed yet.
