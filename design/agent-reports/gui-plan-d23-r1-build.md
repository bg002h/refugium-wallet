r1-build: 0C/5I/5M/2N

# GUI plan draft 9 (lane D23), review r1, slice `build`

Reviewer: Opus, medium effort, brief `coordinator/briefs/gui-plan-d23-r1.md`.
Read-only on `plan/ui-create-restore` head e6cff97 (base 54d35b3). Scope: phase
order, the D23-0 pin bump, gates against `.github/workflows/`, regtest and signet rows,
the implementer protocol, commit shapes, FOLLOWUPS dispositions and the PMD rulings as
folded (373c36a).

## What I ran (machine checks)

All in a scratch copy of e6cff97 (`git archive`), with
`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-gui-plan-r1-build-target`, inside
`nix develop .#` (both removed afterwards).

| Check | Result |
|---|---|
| `git merge-base --is-ancestor 922027fe origin/master` (mnemonic-refugium, fetched) | exit 0; 922027fe is origin/master's tip; full id `922027feb6136eea04e33c5600e3b2502d63de66` matches the plan |
| `api.rs` at 922027fe: `create`, `verify`, `export`, `address`, `Outcome` (`code`, `stdout`, `stderr` -> `Zeroizing<String>`), `ScriptedIo` (`new`, `stderr`, `terminal_out`), `MintedCard {strings,set_id,digest}`, `WatchDescriptor {label,descriptor,change,discovery}`, `Network::Regtest`; `par::STACK_BYTES`, `seeds::block_table()`, `seatcheck::parse -> Result<SeatCheckArg, &'static str>` | all present as the plan says; `CreateRequest` has 71 `pub` fields |
| `mr_codec::api` absent at f8f8b786 (the RED) | confirmed (no `mod api`) |
| Cited texts at 922027fe (`create needs a key for every seat`, `verify: passed`, `closing checklist:`, `kit mk1 plate for seat`, `needs the tip`) | each found in the file the plan names |
| `export.rs`, `handout.rs`, `kits.rs`, `plates.rs`, `error.rs`, `seating.rs`, `seeds.rs`, `seatcheck.rs` 94757414..922027fe | unchanged |
| mnemonic-refugium `Cargo.toml`, `crates/mr-codec/Cargo.toml`, `Cargo.lock` f8f8b786..922027fe | unchanged (empty `--stat`) |
| D23-0 step 3: rev bump + `cargo update -p mr-codec` | `Cargo.lock` diff is exactly mr-codec's `source` line. Confirmed |
| `cargo build --locked --workspace --all-targets` at the bump | ok |
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` at the bump | **187 passed, 2 FAILED** (I1) |
| clippy `-D warnings`, doc tests, `codec-check.sh`, `check-unwrap-deny.sh`, `deny.sh --self-test` at the bump | all pass; deny: "advisory database ef6173cb…, 16 days old" (M2) |
| Phase-close filter `cargo nextest run --locked -E 'test(/^<name>$/)'` on the existing tree | a bare fn name: 1 run; the same with a `mr_gui::worker::` prefix: 0 run; an `#[ignore]`d xvfb test: 0 run (I2) |
| `cargo add arboard@3.6.1 -p mr-gui` (default features) | `Cargo.lock` gains two new packages, `fax` and `tiff` (M1); with `--no-default-features -F wayland-data-control` only the edge |
| `scripts/plan-d23-coverage.py <plan> --check` | `ok: 266 tests`; my own scan: no duplicate test name, no duplicate leaf name; every test the reconciliation table names exists in a phase table |
| FOLLOWUPS: every item of `ui-spec-d23-r1..r11-deferred-minors` and `r9-must-decide` against "D23 follow-up reconciliation" | r1 15/15, r2 15/15, r3 9/9, r4 11/11, r5 8/8, r6 4/4, r7 3/3, r8 3/3, r9 MD 1/1, r9 4/4, r10 2/2, r11 3/3: every item has a disposition and an owner |
| Gate table vs `ci.yml` (`linux`, `windows`, `policy`, `xvfb`) and `g13.yml` (`g13` + G-8 self-test) | every job and every step command is listed; nothing missing |

## Important

### I1 [author] D23-0's GREEN cannot pass: the pin bump alone breaks two existing tests

Location: D23-0 steps 3-4 and its GREEN line ("nothing else in the tree changes but
`Cargo.toml`, `Cargo.lock`, the test file and its helper").

Failure: at 922027fe, `refugium-view::wizard_texts preset_descriptions_are_the_pinned_mr_sources`
and `preset_notes_are_the_pinned_mr_sources` fail ("no `TEMPLATE_PRESETS: [(&str, &str,
&str); 6] = [` in mr"). They read `crates/mr-cli/src/create.rs` from the pinned
checkout, and the API build moved that code into `crates/mr-codec/src/app/create.rs`
(the plan notes the move for the spec's citations but not for these tests). The linux
gate is red at D23-0 and the GREEN's file list forbids the fix; the implementer can only
STOP. Repointing both `mr_file(...)` calls to `crates/mr-codec/src/app/create.rs` makes
`wizard_texts` 8/8 pass (run).

Fix text (D23-0 step 3, append): "In `crates/refugium-view/tests/wizard_texts.rs` both
`mr_file("crates/mr-cli/src/create.rs")` calls read `crates/mr-codec/src/app/create.rs`
(mr-cli's create moved into mr-codec's `app` with the API build; its
`TEMPLATE_PRESETS`, `PRESET_PRIVACY` and `3of5-2heirs` texts are there unchanged)." The
GREEN line adds "and `crates/refugium-view/tests/wizard_texts.rs` (those two paths
only)".

### I2 [author] The phase-close row count, as printed, matches 0 for 18 rows

Location: "D23 gates", the sentence "A phase close also runs its own RED rows by exact
name (`cargo nextest run --locked -E 'test(/^<name>$/)'` …)"; "Test conventions" ("named
exactly as listed").

Failure (run on this tree): nextest's test name is the bare function name, so
`test(/^mr_gui::worker::mr_call_uses_stack_bytes$/)`, `^mr_gui::receive_copy_clipboard_rule$`
and `^mr_gui::xvfb::xvfb_round_restore_window$` match nothing (and "named exactly as
listed" asks for a function name containing `::`, which cannot exist). Without
`--run-ignored`, every `#[ignore]`d row is skipped: the xvfb row and all 15 regtest rows
(D23-2 4, D23-5 6, D23-6 2, D23-7 3) give "0 tests run". So the counts of D23-1, D23-2,
D23-5, D23-6, D23-7 and D23-8 come up short as printed and those phase closes FAIL
however correct the build is. Fails closed, but it is a printed gate command that fails
as printed.

Fix text (D23 gates, replacing the sentence): "A phase close runs its own RED rows by
exact name and quotes each matched count against this lane's table: rows not
`#[ignore]`d with `cargo nextest run --locked --workspace -E 'test(/^(<n1>|<n2>|…)$/)'`;
xvfb rows with `nix develop .#xvfb -c scripts/xvfb-tests.sh -E 'test(/^(…)$/)'`; regtest
rows through `scripts/regtest.sh` (below), which prints its matched count. A row's name
in the filter is its function name, the last `::` segment of the row (the `mr_gui::`
prefix only says which crate). A short or empty count in any of the three is a FAIL."
Test conventions: "the function is named by the row's last `::` segment".

### I3 [author] The regtest gate is undecided and can pass without testing what it names

Location: lane intro ("`scripts/regtest.sh <core-bin-dir>` … passes `--run-ignored
all`"), D23-2 regtest rows, D23-5 regtest lead-in ("the restore set on Core 31.1, and
the first row also on 26.0"), D23-7 `regtest_amount_strings_accepted` ("against Core
31.1"), D23 gates row `regtest`, PMD-1 ("the regtest job checks it with `cargo tree -e
features`").

Failures:
1. The gate runs `scripts/regtest.sh` once per Core, and each run runs every regtest row
   against that one `RW_BITCOIN_BIN`. So `regtest_core31_checks_pass` runs on 26.0 and
   `regtest_core26_checks_pass` on 31.1, and the "31.1 only" rows run on 26.0. If the
   version-named rows assert the version, the gate is red on one of the two runs; if not,
   `regtest_core26_checks_pass` passes on 31.1 and pins nothing about 26.0 (CHK-4's
   regtest row cannot fail for the reason it names). Which rows run on which Core is
   not decided.
2. PMD-1 puts the Regtest constructor behind a `test-regtest` feature, but neither the
   regtest.sh description nor the gate row passes the feature. Regtest test files
   gated on it vanish without it, and the run still passes (the non-ignored suite runs
   under `--run-ignored all`, so `--no-tests=fail` does not catch an empty regtest set).
   The gate cannot fail for missing regtest rows.
3. `--run-ignored all` with no package or test filter also runs the `#[ignore]`d xvfb
   tests (`crates/mr-gui/tests/xvfb.rs`, 4 skipped in the default run), which need
   Xvfb and fail outside `.#xvfb`. mnemonic-refugium's run.sh restricts to `-p mr-cli
   --test m14_regtest`; this plan's does not say it restricts.
4. PMD-1's `cargo tree -e features` check has no printed command. With default edges
   it includes dev-dependencies, where the feature is legitimately enabled, so a naive
   form either fails always or checks the wrong graph.

Fix text (replace the regtest.sh sentence in the lane intro): "`scripts/regtest.sh
<core-bin-dir>` sets `RW_BITCOIN_BIN` and `RW_REQUIRE_BITCOIND=1`, reads the version
from `<core-bin-dir>/bitcoind -version` and exports it as `RW_CORE_VERSION` (310100 or
260000; any other value fails the script), and runs `cargo nextest run --locked
--features refugium-node/test-regtest -p refugium-node -p refugium-view
--run-ignored only --no-tests=fail -E 'test(/^regtest_/)'` filtered to that version's
set: on 31.1 every regtest row except `regtest_core26_checks_pass` (14), on 26.0
`regtest_core26_checks_pass` and `regtest_restore_fresh_watching` (2). It prints the
matched count; a count other than 14 or 2 fails it. `regtest_core31_checks_pass` and
`regtest_core26_checks_pass` each assert `getnetworkinfo`'s `version` equals
`RW_CORE_VERSION`'s and the one they name." The gate row adds: "and `cargo tree --locked
-p mr-gui -e normal,build,features --target all | grep -c test-regtest` prints 0 (the
release graph of the binary never enables the feature)."

### I4 [author] D23-2's rows need surfaces built three to five phases later

Location: D23-2 RED tables `replies.rs`, `reconnect.rs`, `checks.rs`, `node_screen.rs`;
D23-2 GREEN ("every row passes").

Failure: several D23-2 rows pin effects on screens and machines that do not exist until
later phases: `reply_r1_http_401` ("R1's text in place of amounts and addresses", D23-6),
`reply_r5_wallet_already_loading` ("step 6 again from item 2 after 2 seconds"),
`reply_r6_already_loaded` ("step 6 goes on at item 4"), `reply_r7_currently_rescanning`
("item 5's Scanning state, then item 2"), `reply_r8_core_refused` ("to a step 6 call"),
all D23-5; `reply_r9_not_built` (Send's Not built, D23-7);
`reconnecting_pauses_everything` (Send fields, unsaved PSBT, Mint, step 3's path line,
Check: D23-3, D23-4, D23-7); `check_10_not_during_reconnecting_or_run` and
`one_core_job_at_a_time` (run, Rescan, Check: D23-4/5/6); `node_states_6_7_9_reach_other_screens`
("Create's step 4 and Restore's Check wait"). D23-2 GREEN cannot be honest: the
implementer either builds ahead of order, or makes these rows pass against stand-ins,
and those stand-in rows are never re-run against the real step 6, Send or Mint. The
later phases already pin most of the real effects (`run_e19_r5_loading`,
`run_e20_r6_loaded`, `run_e21_r7_rescanning`, `send_not_built`,
`send_reconnecting_drops_unsaved`, `create_step3_path_line_waits_for_synced`).

Fix text (D23-2, before its RED tables): "D23-2's rows pin `refugium-node`'s outputs
only: the row of the Replies table a reply is classified as (with its method), the
Reconnecting state and its pause signal, and the job lock's refusals, tested with a fake
job. A row's effect on a later phase's screen or machine is pinned in that phase: R1 and
Give-up on amounts and addresses in D23-6 (`balance_r1_text`, new), R5 to R8 in D23-5
(`run_e19_r5_loading`, `run_e20_r6_loaded`, `run_e21_r7_rescanning`, `run_e22_r8_core_refused`), R9
in D23-7 (`send_not_built`), Reconnecting's pause on Mint and the path line in D23-3
(`create_reconnecting_waits`, new), on Check in D23-4/5, on Send in D23-7
(`send_reconnecting_drops_unsaved`); `node_states_6_7_9_reach_other_screens`' Create
step 4 and Check clauses move to D23-3 and D23-4." Each new row gets its Expected from
the D23-2 row it is split from.

### I5 [author] The precedence rule makes three binding rulings the defect

Location: lane intro, "Where this lane and the spec disagree, the spec wins and this lane
is the defect"; rulings PMD-2, PMD-3, PMD-7c; tests `create_step2_sibling_list`,
`create_print_button`, `default_cookie_paths` (Expected inlined by the fold 373c36a).

Failure: three rulings contradict the frozen spec's text, which the fold left unchanged
(the rulings record says so for 7c): spec §8.3 step 2 offers "one `sibling` value per
card listed and its plates in `sibling_keys`" (PMD-2: no list); §8.3 Minted gives a
working "Print…" (§10.4) and a close question counting "neither saved nor printed"
(PMD-3: disabled, Save only); §4.2.1 Cookie file lists `%LOCALAPPDATA%` before
`%APPDATA%` (PMD-7c: the reverse). The implementer protocol tells the Opus implementer
to STOP on a contradiction, and the lane's own precedence sentence resolves each in
favour of the spec, so the build either STOPs three times or builds the spec and fails
the ruled test.

Fix text (lane intro, replace the sentence): "Where this lane and the spec disagree, the
spec wins and this lane is the defect, except where a D23 ruling (Brian 2026-10-19)
changes the spec's behaviour for this round: PMD-2 (§8.3 step 2 sibling list not
offered), PMD-3 (§8.3 Minted "Print…" disabled; the close question counts only Save),
PMD-5 (§4.2.1, folded into the spec) and PMD-7c (§4.2.1 Windows cookie order
`%APPDATA%` first). Those rulings bind; UI spec draft 24 takes them into its text
(FOLLOWUPS `gui-plan-d23-rulings-to-spec`, new, owning phase UI spec draft 24)."

## Minor

- M1 [author] Crates and seams: "`arboard` at the version already in `Cargo.lock`" with
  default features adds `fax` and `tiff` to the lock (run), against "No crate new to the
  graph is added", and no gate checks that sentence. Say `arboard = { version =
  "=3.6.1", default-features = false }` and add "the `Cargo.lock` diff of each phase adds
  no `[[package]]`" to the phase close. Likelihood: fails nothing; a policy breach.
- M2 [author] `scripts/deny.sh` refuses an advisory pin older than 30 days; the pin
  (ef6173cb, 2026-10-03) is 16 days old today and turns red on 2026-11-02, likely mid-lane
  (nine phases, each reviewed). Fails closed with a named remedy ("bump
  ADVISORY_DB_REV"); the plan should name who bumps it and in which commit shape.
- M3 [author] Core 26.0's pin: `ci/regtest/get-core.sh` hardcodes `VERSION=31.1`; the
  interface for a second version, the 26.0 SHA-256 and who verifies `SHA256SUMS.asc`
  (the 31.1 pin recorded 11 good guix.sigs signatures) are unprinted. mnemonic-refugium's
  regtest job uses unpinned `actions/checkout@v4` and `dtolnay/rust-toolchain`, and no
  `MR_READ_TOKEN` fetch step; refugium-wallet's `ci.yml` pins actions by SHA and needs
  `scripts/ci-fetch.sh`. Say the new job copies `ci.yml`'s `linux` job's preamble
  (checkout SHA, Nix, fetch step, `CARGO_NET_OFFLINE`), not mnemonic-refugium's job.
- M4 [author] Commit shapes: only D23-0 says which commit carries the gate output;
  D23-2 does not say which commit adds `scripts/regtest.sh`, `ci/regtest/get-core.sh`
  and the fake HTTP server. `ci.yml` and `g13.yml` trigger on push only for
  main/master/`ci/**`, so "green CI on the phase's head" for `windows` and `g13` needs a
  (draft) PR per `build/d23-<phase>` branch; the protocol does not say to open one.
- M5 [author] The clipboard rows (`seed_rule_clears_clipboard_after_paste`,
  `mr_gui::receive_copy_clipboard_rule`) run in the `linux` gate, which has no display
  (Xvfb is only in `.#xvfb`), so `arboard` cannot open a clipboard there; the plan does
  not say whether these rows use a clipboard seam (fake) or move to the xvfb job.

## Nit

- N1 FOLLOWUPS `ui-spec-d23-r3-deferred-minors` has no `Status:` line (pre-existing; every
  other D23 entry has one).
- N2 The reconciliation's Closed items (r1 send M-2, r2 restore M3, r4 restore M3, …)
  stay listed under `deferred-minor` entries with no per-item closed mark, so a grep
  for open items still finds them.

## Re-grade of deferred minors whose text the rulings fold changed

- r1 send M-2 (check 1's `rpcauth` wording): the clause is gone from §4.2.1 check 1;
  Closed is right.
- r5 restore M1 / r5 send M-1 (Give-up text during start-up): the fold deleted only the
  user-name-and-password sentence; the Give-up text is unchanged. Still Minor.
- r4 send M-3 ("Change connection…" after Give-up): with cookie-only sign-in, Retry after
  Give-up re-runs with the same port and cookie path; the Node screen stays reachable
  "from any screen needing the node". Still Minor.
- r2 send M-4 / PMD-7f (no default cookie): unaffected by PMD-5. Still as ruled.

## Design concern (ungraded)

The slim form leaves the regtest harness (versions, feature wiring, filters) entirely to
the implementer, and that is exactly where I2 and I3 sit: gate plumbing is
machine-checkable and would be cheaper fixed in the plan as printed commands than found
at the first phase close.
