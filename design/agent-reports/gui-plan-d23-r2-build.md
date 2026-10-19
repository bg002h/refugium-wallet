r2-build: 0C/2I/5M/2N

# GUI plan draft 9 (lane D23), review r2, build slice

Reviewer: Opus, medium effort. Tree: `plan/ui-create-restore` at 3b05fbf, base
54d35b3, read-only. Brief: `coordinator/briefs/gui-plan-d23-r2.md`. Scope: phase
order, the D23-0 pin bump, gates against every workflow job, the regtest and signet
rows and where they run, the implementer protocol, commit shapes, FOLLOWUPS
dispositions and the PMD rulings as folded.

## Machine-checked here (not by reading)

- `git -C mnemonic-refugium merge-base --is-ancestor 922027fe origin/master` exits 0;
  922027fe is origin/master's head (0 commits after it) and is
  `922027feb6136eea04e33c5600e3b2502d63de66`, "Merge pull request #104"; f8f8b786 is
  its ancestor; `git diff --stat f8f8b786 922027fe -- Cargo.toml
  crates/mr-codec/Cargo.toml Cargo.lock` is empty; md-codec 6cf6599 and miniscript
  ff4732e in both locks.
- API at 922027fe: `mr_codec::api::{create, verify, export, address, Outcome,
  ScriptedIo, MintedCard, WatchDescriptor, CreateRequest, VerifyRequest,
  ExportRequest, AddressRequest, Network}` exist; `Outcome { pub report, pub result }`
  with `code()`, `stdout()`, `stderr() -> Zeroizing<String>`; `Report` and
  `Failure::fail/usage` are public (hand-built `Outcome`s are constructible);
  `CreateRequest` has 71 `pub` fields; `par::STACK_BYTES` (64 MiB),
  `seeds::block_table()`, `seatcheck::parse -> Result<SeatCheckArg, &'static str>`;
  `api` is not feature-gated (rw takes mr-codec with `default-features = false`);
  `TEMPLATE_PRESETS: [(&str, &str, &str); 6] = [` is at
  `crates/mr-codec/src/app/create.rs:82`; `crates/mr-cli/src/create.rs` still exists.
- `git grep f8f8b78` outside `design/`: only `Cargo.toml`, `Cargo.lock` and the gate
  script, so the pin bump has no other site.
- `mr` built at 922027fe (`mr 0.1.0-dev (922027fe)`, `cargo build --locked` in
  `/scratch/code/shibboleth/review-gui-plan-r2-build-target`). PMD-1's fallback
  ("if mr refuses a signet-minted card on `Network::Regtest`") does not arise: on
  `--network regtest` the restore set (`CARD`, `PLATE0`, `PLATE1`, `SC0`, `SC1`)
  gives `verify: passed` (exit 0), `export` exit 0 at tip height 1 (members (0, 0) to
  (0, 7), `@0 any time`), and `address` index 0 `bcrt1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlsxs6glf`
  (exit 0), the same witness program as the signet `tb1qpa9tg…`.
- nextest (0.9.140) on a probe crate: `--run-ignored only --no-fail-fast
  --no-tests=fail -E 'test(/^regtest_/) - test(=regtest_core26_checks_pass)'` and
  `-E 'test(=regtest_core26_checks_pass) | test(=regtest_restore_fresh_watching)'`
  parse and select 2 of 3 ignored rows each; the line is `Starting 2 tests across 2
  binaries (3 tests skipped)`.
- `bitcoind -version` first line on Core 31.1 (nix store):
  `Bitcoin Core daemon version v31.1.0 bitcoind` (contains `v31.1.0`).
- `arboard` 3.6.1 (already in `Cargo.lock`, via `i-slint-backend-winit`) has
  `exclude_from_history` on Linux, macOS and Windows (`src/platform/{linux/mod.rs:385,
  osx.rs:427, windows.rs:877}`).
- mnemonic-refugium's `ci/regtest/get-core.sh` at 922027fe hard-codes `VERSION=31.1`
  and one SHA-256.

## Gates against the workflow jobs

| Workflow job | Plan gate row | Match |
|---|---|---|
| ci.yml `linux` (fmt, nextest `--workspace --all-targets --no-fail-fast`, doc tests, clippy native and windows-gnu, in `nix develop .#`) | `linux` | same commands |
| ci.yml `windows` (nextest, doc, clippy, `--target x86_64-pc-windows-gnu`) | `windows`, CI on the head | same |
| ci.yml `policy` (deny `--self-test`, codec-check, codec-check `--self-test`, check-unwrap-deny) | `policy` | same; the unwrap script loops `crates/*/Cargo.toml`, so `refugium-node` is covered without a script change |
| ci.yml `xvfb` (`scripts/xvfb-tests.sh` in `.#xvfb`) | `xvfb` | same; the script passes `"$@"` to `--test xvfb --run-ignored only`, so D23-8's `-E` form and the new xvfb row both run |
| g13.yml `g13` (g13-repro.sh three targets, G-8 self-test) | `g13`, CI on the head | same |
| new `regtest` | `regtest` | see I-2, M-1, M-2 |

## Important

### I-1 [pre-existing] The ~150 existing tests and the goldens that pin the stand-in start screen and wizard: what happens to them is undecided

Location: lane intro ("Drafts 1 to 8's phases above are unchanged"), D23-2
(`node_screen_only_when_defaults_fail`: "from the start screen's 'Connect to your
node'"), D23-3 goal ("the existing wizard (plan U3, stand-in fixtures) becomes steps 1
to 5 on the real call, steps 6 to 9 shown disabled"), D23-8 `round_entry_points`,
PMD-6, D23 gates (`linux`: full `cargo nextest run --workspace`). Introduced by
1ae6e65 (PMD-6 as recommended, 373c36a).

Failure: the tree's existing tests pin exactly the screens this lane changes, and the
lane says nothing about them. Run here:
`crates/mr-gui/tests/behaviour.rs::start_screen_lists_every_profile` asserts five
profiles ("Family vault, Mainnet", "Signet rehearsal", "Testnet practice", "Old
testnet", "Regtest lab") and "Report a lost or compromised Refugium computer", against
PMD-6's one "Signet" profile with three actions; `opening_a_profile_lands_on_overview_and_back`
and `sidebar_navigates_in_the_specs_order` reach the stand-in dashboard from the start
screen, which PMD-6 allows only "through the existing test hooks";
`refugium-view/tests/wizard_model.rs` (41 tests, e.g.
`clean_draft_walks_steps_1_to_9_and_finishes`) and `mr-gui/tests/wizard_behaviour.rs`
(18) walk the stand-in wizard through steps 6 to 9, which D23-3 disables; and
`screenshots.rs`'s `screens_match_their_goldens_at_scale_{1,1_5,2}` compare
`shell-start`, `shell-start-narrow`, `shell-open-from-plates`, `shell-receive-signet`,
`wizard-step1-*` to `wizard-step5`, `wizard-step4-mint-waits` and more, and fail on any
changed pixel or a golden "no longer rendered". So the `linux` gate goes red at
whichever phase first changes the start screen (D23-2 needs its "Connect to your
node"; D23-3 its "Create a setup"; D23-4 its "Open a setup…") or the wizard (D23-3),
and the implementer must choose, with no rule: rewrite these tests, delete them,
keep the stand-in wizard alive beside the real one, or re-bless the goldens with
`REFUGIUM_UPDATE_GOLDENS=1` (which then pins whatever the build renders, unreviewed).
Which phase changes the start screen is also undecided (PMD-6's only test is in D23-8,
yet D23-2 to D23-4 need its buttons). Deleting a test that pins a lane U rule still in
force (contrast, keyboard, accessible names on screens that survive) loses coverage
silently, and the protocol forbids deleting only RED rows.

Fix text (new paragraph after "Test conventions"): "**Existing tests and goldens.**
The start screen takes PMD-6's form in D23-2 (its 'Connect to your node' opens the
Node screen; 'Create a setup' and 'Open a setup from its plates' open the stand-in
flows until D23-3 and D23-4 replace them). The stand-in dashboard, its sidebar and
the stand-in wizard stay buildable and reachable through the existing test hooks
(PMD-6), and the tests that pin them stay, re-pointed to open them through those
hooks. A test whose assertion contradicts this round's spec or a D23 ruling
(`start_screen_lists_every_profile`; a wizard test walking steps 6 to 9 or the
stand-in Mint) is changed in the RED commit of the phase that changes the behaviour,
to the spec's assertion, and listed in that phase's close commit with its old and new
assertion; none is deleted unless a named D23 row replaces it, and the close commit
names the row. Goldens: only the goldens of screens a phase changes are re-blessed
(`REFUGIUM_UPDATE_GOLDENS=1`), in their own commit `test(D23-<n>): re-bless goldens`
whose message lists each changed or removed golden; the phase's whole-diff review
opens each changed PNG."

### I-2 [fold] `scripts/regtest.sh` as decided passes with failing rows and prints them as passed

Location: lane intro "Test conventions", `scripts/regtest.sh` steps 3 and 4 (written by
074e187, build I3's fold): "runs, capturing the output to
`target/regtest-<version>.log`: `cargo nextest run …`" and "reads nextest's `Starting
<n> tests` line and fails unless `<n>` equals the script's `EXPECT_…` … It prints
'regtest: Core <version>: <n> of <expected> rows passed'".

Failure: the script's failure conditions are decided in full (step 1: wrong or absent
Core; step 4: a count other than `EXPECT_`), and nextest's exit status is not one of
them. `Starting <n> tests` is printed before any test runs, so with 14 rows started
and 3 failing, a script built to these steps finds `n = 14 = EXPECT_310100`, prints
"regtest: Core 310100: 14 of 14 rows passed" and exits 0; the CI `regtest` job and the
phase-close gate are then green on failing Core rows. The plan's own `Starting`-count
check reads as the whole verdict (the phase-close paragraph says the same of its three
commands, but there the full `linux` nextest run fails on its own; the regtest rows run
nowhere else). Whether a hand-written `set -e` happens to save it is the implementer's
accident, not the plan's decision; mnemonic-refugium's `run.sh`, the model, runs nextest
uncaptured so its exit status is the script's.

Fix text (replace step 4's first sentence and its last sentence): "4. fails when
nextest exits non-zero (its exit status is the script's), and otherwise reads
nextest's final `Summary [ … ] <n> tests run: <p> passed` line and fails unless `<n>`
and `<p>` both equal the script's `EXPECT_310100` or `EXPECT_260000`. … It prints
'regtest: Core <version>: <p> of <expected> rows passed' only after both checks
pass." Add to `scripts/plan-gate-d23.sh`'s NOT COVERED line nothing (the script is
D23-2's), but add to D23-2's GREEN: "and `scripts/regtest.sh` is shown to fail on a
row made to fail (one run with `RW_CORE_VERSION` forced wrong, which fails
`regtest_core31_checks_pass`), quoted in the GREEN commit."

## Minor

- M-1 [fold] Regtest rows start bitcoind nodes in parallel (nextest's default
  threads) while PMD-1 fixes the Regtest constructor's port at 18443; a harness that
  starts each node on that port collides (red, flaky; fails closed). Say: each node
  gets its own datadir and a free port, retried as mnemonic-refugium's
  `crates/mr-cli/tests/m14_common/mod.rs` `free_port` does, and the client is pointed
  at it (18443 is only the default). Owner D23-2.
- M-2 [fold] Feature-gated code is never linted: the `linux` clippy builds no
  `test-regtest` code, so PMD-1's Regtest constructor in `refugium-node/src` (where
  `unwrap_used`/`expect_used` are denied) and the four regtest targets reach no
  clippy. Add to the `regtest` gate row: `cargo clippy --locked -p refugium-node -p
  refugium-view --features refugium-node/test-regtest,refugium-view/test-regtest
  --all-targets -- -D warnings`. Owner D23-2.
- M-3 [fold] D23-2's steps name "the `[[test]]` declarations of `refugium-node`" and
  "the `test-regtest` features", but `scripts/regtest.sh` at D23-2 already passes
  `refugium-view/test-regtest`, which cargo refuses unless `refugium-view` declares
  the forwarding feature in D23-2 (fails closed). Say D23-2 adds both crates' features;
  `refugium-view`'s `[[test]]` lines come with each regtest file (D23-5 to D23-7).
- M-4 [pre-existing] `regtest_no_signet_challenge_on_regtest` is in `refugium-node`
  (GUI-free) yet asserts "the Node screen shows none"; say it asserts the Node
  model's challenge value is absent (the screen half is `node_screen_fields`'
  territory). Owner D23-2.
- M-5 [pre-existing] `seed_rule_clears_clipboard_after_paste` (D23-1,
  `crates/mr-gui/tests/round_fields.rs`) needs a round field to paste into, and D23-1
  builds none (the Node fields come in D23-2, Create's in D23-3); say D23-1 builds the
  guarded text field as a shared Slint component and tests it alone, or move the row
  to D23-2.

## Nit

- N-1 [fold] "Starts from" and the revisions table pin the UI spec at 54d35b3, but the
  build follows the spec with errata D23-E0 to D23-E11, which exist only on this
  branch; name the spec at this PR's merge commit.
- N-2 [pre-existing] `receive_copy_clipboard_rule`'s "an OS where `arboard` offers no
  exclusion is a STOP" cannot fire: arboard 3.6.1 offers `exclude_from_history` on
  Linux, macOS and Windows (checked above); the clause can go.

## r1 build Importants, checked against the fold

| r1 | Fixed as the record says | Note |
|---|---|---|
| I1 | yes: D23-0 step 3 repoints both `mr_file` calls; GREEN's file list allows it; the 2-test check is printed | `crates/mr-cli/src/create.rs` still exists at 922027fe, so `mr_checkout` holds |
| I2 | yes: bare function names; `binary(<file>) & test(=<name>)` generated by `plan-d23-coverage.py --filters`; xvfb and regtest rows go through `--run-ignored only` | |
| I3 | mostly: Core per run decided, features passed, `required-features` targets, per-phase `EXPECT_` counts (3/1, 9/2, 11/2, 14/2: recounted from the tables, correct), `cargo tree` check printed and able to fail | the fold's script steps omit nextest's exit status: I-2 |
| I4 | yes: "What D23-2's rows assert"; effects moved to D23-3 to D23-7; `node_states_6_7_9_reach_other_screens` in D23-4 after Create step 4 and Check exist | |
| I5 | yes: precedence exception lists the rulings; D23-E0 to D23-E11 in the spec's status block, each marked in the text (one or two marks each, grep) with a "Why:" | PMD-7c's "Core 28 keeps the old directory" matches Core 28.0's release note on the Windows datadir |

## Phase order, protocol, commit shapes

Order D23-0 to D23-8 holds: each phase's rows use only surfaces built in it or
earlier (Give-up D23-2 before `balance_r1_text` D23-6; Receive D23-6 before Send's
change step D23-7; Create step 4 D23-3 and Check D23-4 before
`node_states_6_7_9_reach_other_screens`), except the start screen (I-1) and the D23-1
clipboard row (M-5). The protocol covers worktree location, RED-first, STOP files with
continuation, and a whole-diff Opus review per phase; commit shapes are named per
phase (D23-0 with gate output; the CI change in its own commit, named in the PR
description).

## FOLLOWUPS dispositions

Every item of `ui-spec-d23-r1-deferred-minors` to `-r11-deferred-minors` and
`ui-spec-d23-r9-must-decide` appears once in "D23 follow-up reconciliation" (counted
per entry: r1 15, r2 15, r3 9, r4 11, r5 8, r6 4, r7 3, r8 3, r9 must-decide 1, r9 4,
r10 2, r11 3), each Assigned with a phase and test, ruled (PMD-7x) with a test,
Closed with a confirming test, or Deferred to "UI spec draft 24"; each entry's
"Owning phase" points at that table. `gui-plan-d23-must-decide` is closed with the
rulings; `gui-rpc-user-password-signin`, `mr-gui-api-anytime-input-weight` and
`mr-gui-api-current` are open with later owners. No orphan.

## PMD rulings as folded

PMD-1 to PMD-7s read as the record `gui-plan-create-restore-rulings.md` says; the
spec text each erratum changes carries its id; PMD-5 leaves no user name or password
field in the Node table and drops check 1's `rpcauth` clause. PMD-1's fallback is
moot (regtest verify/export/address pass, above).

## Re-graded deferred minors (text the r1 fold changed)

- `gui-plan-d23-r1` build M3 (Core 26.0 pin; get-core takes one version): the fold
  rewrote the sentence; still Minor (fails closed; the 26.0 SHA-256 could be pinned in
  the plan now from bitcoincore.org's signed `SHA256SUMS`).
- build M4 (`windows`/`g13` run only on PRs: confirmed, ci.yml pushes only `main`,
  `master`, `ci/**`): the fold rewrote the gates paragraph; still Minor (no CI result
  means the gate cannot be claimed, fails closed).
- tests M-9 (the `STACK_BYTES` helper's crate): the fold rewrote D23-0's GREEN file
  list ("the test file and its helper"); still Minor (the implementer STOPs or places
  the helper in `refugium-view`; nothing passes falsely).
- `ui-spec-d23-r5` restore M1 / send M-1 (Give-up text in states 2a/6/7): the Give-up
  paragraph was marked D23-E0; still Minor (advice to start a running Core is
  harmless; fails closed).
None became C or I.

Design concern (ungraded): the slim form leaves the regtest harness, `get-core.sh`'s
two-version form and the CI job as the implementer's text with only flags machine-checked,
so the first review that can execute them is D23-2's whole-diff review.

Housekeeping: the target dir `/scratch/code/shibboleth/review-gui-plan-r2-build-target`
(1.7 GB) is left for the coordinator to delete (this session's hook blocks recursive
deletes); the mr worktree is removed.
