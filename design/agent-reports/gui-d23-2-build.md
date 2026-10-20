# GUI D23-2 build report: the node (Connect, checks, Node not reachable, replies, jobs)

Implementer: Opus, high effort, one implementer (plan lane D23, "Implementer
protocol"). Branch `build/d23-2` off `origin/main` f5ff4be (PR #24 merge),
worktree `/scratch/code/shibboleth/rw-build-d23-2`, target dir
`/scratch/code/shibboleth/rw-build-d23-2-target`. Draft PR #25 (changes
`.github/`: the `regtest` job).

## Outcome

All 49 printed rows and the 3 regtest rows written, failing at RED (none
compiles), passing at GREEN; one row added. Every gate job green, local and
CI on the code head 745791e, G-13 included. Three STOPs, each
committed on its own with a provisional build that a ruling replaces; no row
depends on any of them. FOLLOWUPS `gui-d23-1-whole-diff-deferred-minors` M-1
closed.

Pin check: mnemonic-refugium `origin/master` is 922027fe itself
(`merge-base --is-ancestor 922027fe origin/master` exits 0), the pin the plan
names.

## Rows: planned vs written vs added

| File | Planned | Written | RED | GREEN |
|---|---|---|---|---|
| `crates/refugium-node/tests/transport.rs` | 8 | 8 | does not compile | pass |
| `crates/refugium-node/tests/checks.rs` | 16 | 16 | does not compile | pass |
| `crates/refugium-node/tests/replies.rs` | 14 | 14 | does not compile | pass |
| `crates/refugium-node/tests/jobs.rs` | 7 | 7 | does not compile | pass |
| `crates/mr-gui/tests/node_screen.rs` | 4 | 4 + 1 added | does not compile | pass |
| `crates/refugium-node/tests/regtest_node.rs` (`#[ignore]`) | 3 | 3 | does not compile | pass on Core 31.1 (2) and 26.0 (1) |

Planned 52, written 52, added 1: `node_fields_take_seed_rule` (FOLLOWUPS
`gui-d23-1-whole-diff-deferred-minors` M-1: the seed rule on a real round
field; also FOLLOWUPS `gui-plan-d24-r1-deferred-minors` tests M-9's Node
screen part). No row passed at RED. RED's errors (`cargo build --tests
--keep-going`): unresolved imports `refugium_node::{node, reply, job, core,
http, fake, cookie}`, `could not find checks in refugium_node`, no variant
`Route::Node`, no `clock` in mr_gui, `shell::install` "takes 2 arguments but 4
arguments were supplied", file not found for module `fake_http` (the server is
GREEN's, as the plan orders). refugium-view's tests compiled at RED.

Fixes to RED's test code in GREEN, no assertion changed (each named in its
commit): `jobs.rs` a needless `mut`; `regtest_node.rs` dropped `-bind`, which
Core refuses with `-listen=0`; `node_screen.rs`'s `app_with` initialises the
testing platform once per process.

Mutation checks on GREEN (each applied, its rows run, reverted; all caught):
check 7 strict (`>=`): `check_7_tip_old` fails; check 6 on
`initialblockdownload` only: `check_6_syncing`; no cookie compare before a
request: `cookie_read_before_every_request`, `reply_r13_cookie_changed`; R10
changing the state: `node_states_table`, `reply_r10_job_error`; challenge at
`> 290000`: `signet_challenge_shown_not_compared`; the default resolved once:
`default_cookie_paths`; R6 on the code alone: `reply_first_matching_row`;
Retry enabled while a Connect runs: `node_screen_state_text_and_retry`; a
start-up try inside `shell::install`: `node_screen_only_when_defaults_fail`;
no guard installed: `node_fields_take_seed_rule`.

`scripts/regtest.sh` made to fail (scratch worktree, not committed:
`regtest_core31_checks_pass` expecting 260000), one run on Core 31.1:

```
regtest: FAIL [   1.009s] (1/2) refugium-node::regtest_node regtest_core31_checks_pass
regtest: Core 310100: nextest exited 100 (log: target/regtest-310100.log)
exit 1
```

## Existing tests and goldens

As "Existing tests and goldens" lists, in RED: every `shell::install` call
passes a ScriptedCore that answers no call and `InstantClock`; every "Open
profile …" press is `invoke_open_profile(<i>)` (behaviour.rs,
dashboard_behaviour.rs, scroll.rs, wizard_keyboard.rs, wizard_behaviour.rs);
`start_flows_show_no_profile_chrome`'s "Report a lost…" press is
`invoke_navigate(Route::ReportCompromise)`. Rewritten (old assertion → new):

- `start_screen_lists_every_profile`: five "Open profile …" buttons, "Open a
  setup from its plates", "Report a lost…" → the buttons are exactly "Open a
  setup from its plates" and "Connect to your node"; no "Open profile …", no
  "Report a lost…".
- keyboard.rs `keyboard_only_from_start_to_a_screen`, start part: seven stops,
  Return on the first profile → two stops, Return on "Connect to your node"
  opens the Node screen, then `invoke_open_profile(0)`; the shell part
  unchanged.
- **Not in the plan's inventory:**
  `testnet3_profile_on_core_27_shows_the_spec_text_verbatim`'s first assertion
  (the testnet3 text on the start screen, with its profile card) contradicted
  PMD-6 (no profile picker): rewritten to "not shown on the start screen"; the
  rest unchanged. The inventory's grep did not list it because its pattern
  hits the file, not the assertion.

Goldens re-blessed in their own commit (16958b4): `shell-start` and
`shell-start-narrow` at 1x, 1.5x, 2x (6 files); none other changed or was
removed.

## What GREEN built

- `refugium-node` (new; lane A lints; no timer): `core` (the `Core` trait, one
  provided method per RPC; `Failure`), `http` (`HttpCore`; JSON-RPC 1.0 with no
  `jsonrpc`; body read first at any status; `CONNECT_TIMEOUT` 10 s; read timeout
  set to none and recorded from the stream; base64 written in place, no crate),
  `cookie` (first line of the file; `default_cookie_file(os, env, exists)`),
  `checks` (the Connect), `reply` (U1 to U7, the replies table, first match
  wins), `job` (`JobKind` with the table's lines, `JobLock`, `JobRun`, which
  sends nothing after a row ends the job), `node` (`Node`: fields, notes,
  states, session tip, challenge line, `Network` with PMD-1's Regtest behind
  `test-regtest`), `fake` (`ScriptedCore`, debug assertions only).
  `serde_json` with `raw_value` (in the graph; the lock gains no package).
- `mr-gui`: `shell::install(app, profiles, NodeFactory, Rc<dyn
  MonotonicClock>)`, `shell::start_up_connect`, `clock.rs`, `node_screen.rs`,
  `ui/round/node.slint`, PMD-6's `start.slint`, the status bar on the start and
  Node screens, `Route::Node`, `IceButton.enabled`, `FieldEdit.accepted`
  (fails closed), the guard installed by `shell::install`; `child.rs` passes
  the HTTP factory and makes the start-up try; the screenshot harness passes a
  ScriptedCore (a release build, which has none, a Core that answers no call).
- `scripts/regtest.sh` exactly as the plan's block; `ci/regtest/get-core.sh`
  (31.1 pin copied; 26.0 pin from SHA256SUMS, 9 good builder signatures, none
  bad or unknown); the `regtest` CI job; `check-unwrap-deny.sh` plants in
  refugium-node too.

## Readings taken (for the reviewer; not STOPs)

1. **Backticks.** Spec texts keep their backticks verbatim (`` `-signet` ``),
   as D23-1's texts do.
2. **Start screen text.** "Choose a profile" and its description named the
   profile picker PMD-6 removes; they are gone and no text replaces them (the
   Brand and the existing "START" kicker stay).
3. **Status bar.** The start and Node screens show the round's status bar: the
   node state's name, the "Signet" band (§6 "This round") and the tagline. The
   stand-in flows reached by hooks keep none (their test is unchanged).
4. **Session tip** (FOLLOWUPS `ui-spec-d24-r2-node-restore` M-4): only a tip
   read that passed checks 5 to 7, by a Connect, Check, Mint, Receive read or
   Build ("The tip a Check, a Mint, a Receive read or a Build uses"); a Balance
   read's and a failed read's do not. `session_tip_latest_job` asserts both.
5. **Challenge line before check 5** (FOLLOWUPS `ui-spec-d24-r2-node-restore`
   N-1): none shown; on Core 29.0+ with no `signet_challenge` (regtest), none.
6. **Not connected** shows no Retry (it is not a Connect's state); the Node
   screen's Connect is always there.
7. **A job other than a Connect** starts only while Synced
   (`Refusal::NotSynced`; a busy lock is reported first). No screen shows these
   refusals yet (FOLLOWUPS `gui-plan-d24-r1` tests M-4 decides their texts'
   order in D23-3/D23-4).
8. **A field edit** that the seed rule refuses leaves the field empty, and the
   Node model takes the empty text, so the model always matches the field.

## STOPs

| Id | Question | Spec | Provisional build |
|---|---|---|---|
| `gui-d23-2-stop-1.md` | Port text that is not 1 to 65535 | silent | Connect and Retry disabled, no text |
| `gui-d23-2-stop-2.md` | no reply on a Connect call after check 2 | two readings | U2 / U3 (check 2) |
| `gui-d23-2-stop-3.md` | the form of "the HTTP status" / "code and message"; check 9's join; a result missing a field | silent | `HTTP 500`, `-5 Invalid Bitcoin address`; a line break; as HTTP 200 |

## Follow-up reconciliation (owning phase D23-2)

Done in this phase:
- `gui-d23-1-whole-diff-deferred-minors` M-1: closed (FOLLOWUPS commit 774da04).
- `gui-plan-d23-r1` build M3: Core 26.0 pinned and checked against the signed
  file; the job copies the linux preamble.
- `gui-plan-d23-r1` tests M-2: `no_read_timeout` asserts `read_timeout()` as
  the stream reports it (`Some(None)`); the connect timeout is the client's
  configured value passed to `TcpStream::connect_timeout`.
- `gui-plan-d23-r2` tests M-4: non-JSON-RPC body cases in `reply_r9_not_built`
  and `reply_r10_job_error` (and R8).
- `gui-plan-d23-r2` build M-1 (own datadir and free port per node), M-2
  (feature clippy in the gate and CI), M-3 (both crates' `test-regtest`).
- `gui-plan-d23-r3` build M-1: the CI `git grep` on dependency `features`
  lists (not `required-features`); tests M-8: `reply_r4_http_503` has the
  503-with-JSON-RPC-error case (R10).
- `gui-plan-d24-r1` tests N-1 and `gui-plan-d24-r2` tests M-4 (D23-2 half):
  `no_timer_in_node_or_models` scans the widened list (`TimerMode`, `sleep(`,
  `park_timeout`, `wait_timeout`, `recv_deadline`, whole-word `Timer`).
- `gui-plan-d24-r1` build M-4: in-process tests script the tip at this
  computer's clock (`ScriptedCore::synced(now)`), so check 7 passes under the
  real clock; the xvfb hook is D23-8's.
- `gui-plan-d24-r1` tests M-9 (Node screen part): `node_fields_take_seed_rule`.

Not built, with reason:
- `gui-plan-d23-r2` tests M-4 (connect-timeout case of R4) and
  `gui-plan-d24-r1` tests M-3 (check 2): a connect timeout to 127.0.0.1 cannot
  be produced in a test; the client maps every connect error, `TimedOut`
  included, to no reply.
- `gui-plan-d23-r3` tests M-1: STOP 1. `ui-spec-d24-r2-node-restore` M-1:
  STOP 2.
- `gui-plan-d24-r1` build N-1: as said there; the binary-launch tests now make
  the start-up try (U1 and no request on a host with no signet cookie; on a
  host running signet Core, three read-only calls).
- Spec text, frozen at draft 24, built as written: `ui-spec-d24-r1-node-restore`
  M-1, M-2, M-6, N-1, N-2; `ui-spec-d24-r2-node-restore` M-2, M-3 (R14's text
  appears from D23-3 on). Settled earlier (marked so in FOLLOWUPS):
  `gui-plan-d23-r1` tests M-11, M-13; `gui-plan-d23-r2` tests M-2, M-6, build
  M-4 (its row was removed by draft 24).

## Gate (phase close; each run once to a file)

Local, inside `nix develop .#` (xvfb inside `.#xvfb`), never `--release`, on
68ac185 (the code is 745791e's but for the CI job's env):

| Job | Step | Result |
|---|---|---|
| D23-2 rows | the command `plan-d23-coverage.py … --filters D23-2` prints (`default 49`) | `Starting 49 tests across 5 binaries (1 test and 31 binaries skipped)`; `49 tests run: 49 passed, 1 skipped` (49 of 49) |
| added row | `-E 'binary(node_screen) & test(=node_fields_take_seed_rule)'` | `1 test run: 1 passed` |
| linux | `cargo fmt --all --check` | ok |
| linux | `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | `Starting 266 tests across 36 binaries (4 tests skipped)`; `266 tests run: 266 passed, 4 skipped` |
| linux | `cargo test --locked --workspace --doc` | ok |
| linux | clippy, native and `--target x86_64-pc-windows-gnu`, `-D warnings` | ok, ok |
| policy | `deny.sh --self-test`; `codec-check.sh`; `--self-test`; `check-unwrap-deny.sh` | advisories, bans, sources ok, self-test passed; one mr-codec 922027fe, md-codec 0.48.4, mk-codec 0.5.0; ok; planted unwraps in mr-gui, refugium-view and refugium-node fail, unplanted tree passes |
| xvfb | `scripts/xvfb-tests.sh` | `4 tests run: 4 passed, 0 skipped` |
| regtest | `scripts/regtest.sh` on Core 31.1 / 26.0 | `regtest: Core 310100: 2 of 2 rows passed` (`Starting 2 tests across 14 binaries`); `regtest: Core 260000: 1 of 1 rows passed` (`Starting 1 test across 14 binaries`) |
| regtest | feature clippy; `cargo tree … grep -c test-regtest` = 0; dependency `git grep` | ok; ok; ok |

The gate's first Core 31.1 run reused a test binary from the made-to-fail
scratch worktree, which shared the target dir; re-run after touching the
source: as above.

CI on 745791e: run 39386647252 all five jobs pass (linux, windows, policy,
real windows Xvfb, regtest: "regtest: Core 310100: 2 of 2 rows passed",
"regtest: Core 260000: 1 of 1 rows passed"). G-13 run 39386647249 (reproducibility + G-8, linux-portable, windows, linux-nix-native): success, 01:03 (G-13 on 68ac185, run 39385801040: success too).

## Measurement points

| Measure | Value |
|---|---|
| Commits | RED 1 (561fc24); GREEN 2 (4630a5a, 8c98f08); re-bless 1 (16958b4); CI 2 (4d90a95, 745791e); STOP 3; FOLLOWUPS 1; report 1; fold 0 |
| RED rows | planned 52 (49 + 3 regtest), written 52, added 1 |
| STOPs | 3: stop-1 silent (Port text), stop-2 contradictory (two readings), stop-3 silent (text forms); rulings pending |
| Gate failures before first green, by job | nextest 1 (pre-gate run: node_screen harness platform init; the two start goldens before their re-bless); regtest 1 local (`-bind` with `-listen=0`), 1 CI (colour codes in the Summary line, run 39385801074) |
| Size | `git diff --stat f5ff4be 745791e`: 59 files changed, 6481 insertions(+), 180 deletions(-) (6 of them golden PNGs) |
| Tests added | 53 rows (49 + 1 added + 3 regtest), plus 2 unit tests in `http.rs` |
| Time | branch 2026-10-19 23:30 -0700; RED 23:55; GREEN 00:13; CI green 00:33 (2026-10-20); merge pending |
