wd-d23-2: 0C/0I/5M/3N

# Whole-diff adversarial review: GUI lane D23, phase D23-2

Reviewer: Opus, medium effort, independent of the implementer and the STOP
decider. Read-only on `/scratch/code/shibboleth/rw-build-d23-2`, PR #25,
branch `build/d23-2`, head ce80e10, base f5ff4be7. The question: does this
diff build exactly what phase D23-2 requires, by UI spec draft 24 §4.2.1 (with
D24-E1, D24-E2), and could any test or gate in it pass when it should fail?

**Verdict: 0 Critical, 0 Important.** The phase meets every §4.2.1
requirement it owns. Each test I mutated failed for its reason, except one
wiring mutation that the plan's own row wording lets through (M-2).

## What was checked

1. **Spec vs code.** I read `refugium-node` (http, cookie, core, checks, reply,
   job, node, fake), `mr-gui` (node_screen, clock, shell, child, screenshot,
   node.slint, parts.slint, widgets.slint) against §4.2.1, and checked each
   point below against the spec text:
   - the checks table's order, its texts verbatim, check 7's "at most 2 hours"
     (`>` 7200) and check 6's two conditions;
   - U1 to U7's texts;
   - Replies after Connect, first match wins (R12, R13, R1, R2, R3, R4, R6 for
     a Run's `loadwallet` only, R8 for a Run, R9 for `walletcreatefundedpsbt`,
     R10, then R14 and R11 on a null error);
   - the body is read first at any HTTP status;
   - JSON-RPC 1.0 with no `jsonrpc` member;
   - a 10-second connect timeout and no read timeout;
   - the cookie is read once by a Connect and compared before every request
     of every other job;
   - "Which values a job uses" and the "Not used until you press Connect."
     note (shown only while Synced);
   - the node states N1 to N7 and Not connected; R6 and R8 to R14 leave the
     state unchanged;
   - the job lock (one job of any kind) and the jobs table's lines verbatim;
   - the session tip, and the challenge line (shown only after check 5, from
     the reply, with no call made for it);
   - the start screen in PMD-6's form, with the status bar showing the state's
     name;
   - `shell::install`'s two new parameters, which make no call, and
     `start_up_connect` called from `child.rs`.
2. **RED and GREEN.** RED 561fc24 holds all 52 planned rows by their exact
   names (the commit message lists them, and so do the files). Every RED is a
   compile failure, which the plan allows. Between RED and GREEN, the test
   files changed only by adding `fake_http.rs`, plus three edits that changed
   no assertion. GREEN passes: my own run of `-p refugium-node` gave 52 of 52
   (the in-process rows, `binary(node_screen)` 6 of 6 and the two `http.rs`
   unit tests).
3. **False PASS.** I ran mutations on a scratch copy, never in the worktree.
   The scratch copy and its target dir have been removed.

   Caught:
   - R9 tried before R1 to R4: `reply_first_matching_row`.
   - A row that does not end the job: `job_ends_at_its_last_call_or_its_row`,
     `reply_r10_job_error` and `reply_r14_tip_check`.
   - `start_up` ignored, so every failed Connect opens the Node screen:
     `node_states_table`.
   - A Balance read setting the session tip: `session_tip_latest_job`.
   - Check 4 written `<=`: `check_4_node_too_old`.
   - The R4 503 arm removed: `reply_r4_http_503`.
   - Job values taken from the live Port: `job_values_latest_connect`.
   - The note shown in any state: `job_values_latest_connect`.
   - Check 9 run before check 8: `checks_no_rerun_by_themselves`.
   - GUI: Port left enabled while a Connect runs:
     `node_screen_state_text_and_retry`.
   - GUI: the start-up failure not opening the Node screen:
     `node_screen_only_when_defaults_fail`.
   - GUI: the port note never set: `node_screen_state_text_and_retry`.

   Survived: `post` hard-coding 30 s instead of `self.connect_timeout` still
   passes `connect_timeout_is_10s` (M-2).

   The implementer's ten mutations, listed in the build report, cover the
   other rows' "Catches" cells.
4. **Pins.**
   - `serde_json` 1.0.151 with `raw_value`, already in the graph. The lock
     adds only the `refugium-node` package.
   - mr-codec stays at 922027fe.
   - `scripts/regtest.sh` is byte-identical to the plan's block (diffed).
   - `ci/regtest/get-core.sh` pins 31.1 (copied) and 26.0 `23e5ab22…bb8ab`;
     CI's `sha256sum -c` passed on the downloaded tarball.
   - The `test-regtest` wiring matches the plan.
5. **Advice lens.** Every new text is the spec's verbatim, apart from the
   PROVISIONAL forms (STOP 1 and STOP 3) and the Node too old version form
   (M-4). Retry is disabled whenever Port is refused, so "Press Retry" never
   points at a dead button without the refusal text beside it.
6. **Readings 1 to 8** of the build report, checked against the spec:
   - 1 to 5, 7 and 8 are sound. On 4, "the tip a Check, a Mint, a Receive
     read or a Build uses" excludes the Balance read's `getblockchaininfo`,
     which the jobs table does not call "the tip".
   - 6 is a gap filled without a STOP, but harmless (N-1).
7. **STOPs.**
   - STOP 2 (BOUND) holds for "no reply": Node error's text has no slot for
     it. The 503 half is weaker (M-5).
   - STOP 1 and STOP 3a to 3c (PROVISIONAL) are each fail-closed: no call, or
     a non-Synced state with Retry, or R10 with the job's button.
   - The added rows can fail. `stop_1_*` fails on the stand-in, and the 3a/3b
     strings are pinned exactly.
8. **Security plugin flag:** M-1 below.

Goldens: all six `shell-start*` PNGs were opened. Each shows PMD-6's two
buttons and the status bar's "Not connected" with the Signet band, at the
right dimensions.

## Minor

- **M-1 [build] `crates/refugium-node/src/http.rs` `read_reply`: the reply
  body is sized by the header, with no cap.** `body.resize(n, 0)` takes
  Content-Length as given, and `vec![0; n + 2]` takes the chunk size
  unchecked; in a test or dev build, `n + 2` with `n = usize::MAX` overflows
  and panics. Graded Minor under the likelihood test:
  - (1) It fails closed. In release (`panic = "abort"`) the GUI aborts. In a
    dev build the worker panics and the Connect lock stays held. Neither
    gives a wrong state, card or binding.
  - (2) No printed command fails.
  - (3) Two unusual conditions are needed: something other than Bitcoin Core
    on the holder-configured 127.0.0.1 port, and that process sending a
    false or huge length. Core's libevent server sends exact lengths.

  Fix:
  - Never pre-allocate from the header. Read with
    `(&mut r).take(n as u64).read_to_end(&mut body)` and fail when fewer than
    `n` bytes arrive, so memory follows the bytes actually received.
  - Cap the body at a `MAX_BODY` constant (64 MiB is far above any reply this
    round reads).
  - Use `n.checked_add(2)` for chunks, and cap the running chunked total at
    `MAX_BODY` too.
  - Map an over-cap or overflowing length to `Failure::Http { status }`, which
    is "a body that is not a JSON-RPC reply": Node error at a Connect, R8 to
    R10 after it. That keeps the outcome fail-closed with existing texts.
- **M-2 [plan] `connect_timeout_is_10s` does not pin that the configured
  value is the one used.** Hard-coding `Duration::from_secs(30)` at
  `TcpStream::connect_timeout` in `HttpCore::post` survives (run). The row
  asserts only `HttpCore::connect_timeout()` and the constant, as the plan's
  row text says ("the configured value is asserted"). Fix: record the
  duration actually passed at the call site (as `last_read_timeout` records
  the stream's read timeout) and assert that value.
- **M-3 [build, owed to D23-3] The Node screen gates on a Connect only.** In
  `node_screen.rs` `refresh`, `connecting = running == Some(Connect)`, and
  `node.slint` disables the fields and shows the job line only on
  `connecting`. While any other job runs, §4.2.1 requires the Node screen's
  fields to be disabled and the running job's line shown beside Connect.
  Connect is already disabled through `can_connect`. Unreachable in D23-2
  (no other job exists in the GUI yet). Fix in the first phase that starts a
  GUI job: gate on `running().is_some()` and refresh `NodeBridge` when any
  job starts or ends.
- **M-4 [build] Check 4's text misnames Core before 22.0.** In
  `node.rs` `NodeState::text`, `version / 10_000` and `(version / 100) % 100`
  give "Core 21.1" for 0.21.1 (210100) and "Core 20.1" for 0.20.1. Those
  releases are named 0.x.y. The state is still right and fail-closed (Node
  too old with Retry). Fix: for `version < 220000` print `0.<v/10000>.<(v/100)%100>`.
  Or accept it as the spec's "<major>.<minor>" template and file it under the
  spec.
- **M-5 [build: STOP classification] STOP 2's BOUND reading is weaker for
  the 503 half.** Node error's parenthetical literally names "an HTTP reply
  whose body is not a JSON-RPC reply", which a non-JSON 503 on
  `getblockchaininfo` or `listwallets` is. Check 2 also names it, and the
  decision rests on reading check 2 as per-connection. Both outcomes are
  fail-closed non-Synced states with Retry; only the text differs ("shutting
  down" vs "answered with an error: HTTP 503."). Fix: file the 503 half
  under `gui-d23-2-provisional-stops` for Brian. The behaviour needs no
  change.

## Nit

- **N-1 [build, metrics]** Reading 6 ("Not connected shows no Retry") fills a
  gap: "Every state but Synced shows 'Retry'" can be read to include Not
  connected. The implementer filled it without a STOP. It is harmless: the
  Node screen always offers Connect, and during the start-up try Retry would
  be disabled anyway. It counts under "Undecided points found later".
- **N-2 [build]** A Cookie file field that the seed rule clears holds "". A
  Connect then gives U1 reading "…cannot read the cookie file . Bitcoin Core
  writes it…". This fails closed, but the path slot is empty.
- **N-3 [plan]** `reply_r14_tip_check`'s "the first call of a Check, a Mint,
  … is `getblockchaininfo`" holds only for the fake jobs the test builds.
  `JobRun` applies R14 only when the first call is `getblockchaininfo`, and
  does not require it. Each real job's call order is pinned by later phases'
  rows (`create_mint_tip_read_fails`, `run_e34_r14_tip_check`,
  `balance_node_not_reachable`, `send_fields_after_error`).
