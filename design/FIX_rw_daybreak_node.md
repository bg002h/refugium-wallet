# FIX_rw_daybreak_node: the node reads a cookie file safely, keeps the tip it checked, and names a refused wallet load

- Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-14.
- Base: refugium-wallet `origin/main` at `3553f47d` ("Merge pull request #319 ... ci/repin-helper-1214d"). Line numbers below
  are at that commit.
- Source that binds: coordinator `agent-reports/grade-daybreak-rw-1214.md`: "Final grades" (RW-18, RW-19, RW-20, RW-21),
  "Ruling on wrong data" (the RW-20 clause), "Rulings on the triage open questions" (triage B Q2: RW-20 option (a)),
  "PR plan" row 7 (`rw-3`), "Proposed FOLLOWUPS lines" (status changes for 5770, 5777, 5763, 9239). Triage: coordinator
  `agent-reports/triage-daybreak-rw-b-1214.md` (rows RW-18..RW-21).
- Code source: the external audit's current layer `rw-current.patch` (sha256 `4045bb3d...2bb9`,
  `/scratch/code/codex-tmp/daybreak-2026-12-13/integration-2026-12-14/delivery/patches/`), patch lines 723-1054 (the eight
  `crates/refugium-node/` files) and the `refugium-node` line of its `Cargo.lock` hunk (patch line 72), plus its SPEC hunks for
  checks-table row 1 and rows R3 and R8 (patch lines 2116-2147). Everything else in that patch belongs to other rows (rw-1,
  rw-2, rw-4, rw-5, rw-7; the SPEC hunk at 3098 is rw-5's RW-15) and is NOT part of this fix. The grade's change R18a (the
  U1a cell) and one doc comment (section 4) are this doc's additions to the layer.

## 0. Track

Small-fix (grade PR plan row 7). No flag, no command, no exit code. Two new detail texts inside the existing U1a text, and one
existing text (R8, "Core refused") shown in one more case in place of U6. Four SPEC rows change (section 3).

Review class **B** (funds path), computed: `coordinator/scripts/review-class.sh` on a temporary commit of exactly the section
3 and 4 hunks (`4d4786a4`, never pushed, reset afterwards) printed, rc=0:

    B funds path (4 files):
      Cargo.lock
      crates/refugium-node/src/cookie.rs
      crates/refugium-node/src/job.rs
      crates/refugium-node/src/reply.rs
    D tests/docs/evidence (6 files):
      crates/refugium-node/Cargo.toml
      crates/refugium-node/tests/checks.rs
      crates/refugium-node/tests/jobs.rs
      crates/refugium-node/tests/replies.rs
      crates/refugium-node/tests/transport.rs
      design/SPEC_ui_refugium_wallet.md
    ---
    REVIEW: s1 Opus design/threat slice with executed probes; s2 Sonnet tests-can-fail against mutation-gate survivors.

The grade's class is "B computed; B+A". The A lens covers the two new detail texts and the U6-to-R8 move.

## 1. The items (open on `3553f47d`; the RED rows of section 6 fail there, except RW-21 which is a missing test and the guard row `reply_r3_run_wallet_call_stays_u6`)

| id | grade | what | FOLLOWUPS |
|---|---|---|---|
| RW-18 | N | `cookie.rs:33-36` `read` is `std::fs::read_to_string(path)`: no size cap and no file-type check. A holder-typed Cookie file at a FIFO blocks the job thread (no writer), and at a device such as `/dev/zero` grows memory without end. | `xr-2026-11-11-s8-n1` |
| RW-19 | N | `job.rs:280-287` runs `checks::tip_checks` a second time, with a second `clock.now()`, after `reply::classify` (`reply.rs:291-298`) passed it. A tip that crosses the 2-hour age limit between the two readings gives `Reply::Used` with `tip()` None, and the job then fails as an unreadable `getblockchaininfo` instead of keeping the tip it accepted. Fails closed. | `xr-2026-11-11-s8-n2` |
| RW-20 | M | `reply.rs:275` maps every JSON-RPC -18 after Connect to U6 ("Bitcoin Core has not loaded this setup's wallet: it has restarted"). A run's own `loadwallet` gets -18 when Core cannot load N (not found, bad format, a legacy wallet on Core 30 or later), so the cause shown is wrong and Retry only loops. Fails closed; ruled option (a): adopt the R3/R8 edit and the classifier. | `xr-2026-11-11-s8-m2` |
| RW-21 | N | Test only. `checks.rs:247` already keeps testnet4 from a challenge line; no row pins it for Core 29 or later with a non-null `signet_challenge`. Adopt the row. | `nightly1205-testnet4-post29-row` |

## 2. What the holder sees

- **RW-18.** Cookie file at a path that is neither a regular file nor a folder (a FIFO, a device, a socket): the Node screen
  shows Node not reachable, reason U1a, at once (no hang), as
  "Refugium Wallet cannot reach Bitcoin Core: it cannot read the cookie file <path> (expected a regular cookie file). Put in
  Cookie file the cookie file Bitcoin Core wrote, then press Connect."
  A cookie file of more than 4096 bytes:
  "Refugium Wallet cannot reach Bitcoin Core: it cannot read the cookie file <path> (cookie file exceeds 4096 bytes). Put in
  Cookie file the cookie file Bitcoin Core wrote, then press Connect."
  The head and the ending are the existing `U1A_HEAD` and `U1A_OTHER` (`reply.rs:60-71`); only the text in the parentheses
  is new. Both happen at check 1 (Connect) and at row R12 (the read before every later request; no request is sent). A folder
  keeps the system's own error text and the folder ending (on Unix `read` returns `EISDIR` itself, as `read_to_string` did;
  on Windows opening a folder fails as before). A real Core cookie (one line, under 100 bytes) reads as before.
- **RW-19.** No text changes. A job whose `getblockchaininfo` passed check 7 at its one clock reading keeps that tip.
- **RW-20.** A run's `loadwallet` answered with -18 ends in the existing state **Core refused**, row R8:
  "Bitcoin Core refused loadwallet: <error.message>" verbatim (e.g. on Core 31.1 with a legacy wallet at N's name: "Bitcoin Core refused loadwallet: Failed to open database path
  '<path>'. The wallet appears to be a Legacy wallet, please use the wallet migration tool (migratewallet RPC or the GUI
  option)."), with "Retry", inputs kept. Every other -18 (any call of any other job, and a run's other calls) stays U6.
- **RW-21.** Nothing (test only).

## 3. Spec delta (`design/SPEC_ui_refugium_wallet.md` §4.2.1; exact)

1. Checks table, row 1 (line 1774), the Check cell: "The cookie file reads" becomes
   "The cookie file is a readable regular file of at most 4096 bytes" (the layer's text).
2. Reasons table, row U1a (line 1803), change R18a:
   - the When cell: "reading it fails with any other error [D24-E15]" becomes "reading it fails with any other error, or the
     path is not a regular file, or the file holds more than 4096 bytes [D24-E15]";
   - the text cell: "(<the error's text, as the system gives it>)" becomes "(<the error's text, as the system gives it;
     Refugium's own texts are `expected a regular cookie file` for a path that opens successfully but is neither a regular file nor a folder (an open failure keeps the OS error), and
     `cookie file exceeds 4096 bytes` for a file of more than 4096 bytes>)". The rest of the cell (the three endings) is
     unchanged.
3. Replies table, row R3 (line 1844), the Calls cell: "every call" becomes "every call except a run's `loadwallet` (row R8)"
   (the layer's text; the layer has a curly apostrophe, this doc the straight one the SPEC uses everywhere: 0 curly, 26
   lines with "run's" in the file).
4. Replies table, row R8 (line 1847), the Reply cell: "any other JSON-RPC error, among them -4 "Wallet already loading."" becomes
   "any other JSON-RPC error, among them -18 from `loadwallet` (a failure to load N), -4 "Wallet already loading."" (the
   layer's text). The R8 holder text is unchanged.

The SPEC writes the product name as "Refugium" in these texts; the code writes "Refugium Wallet" (`reply.rs:57-71`, existing
on main, outside this fix).

## 4. Code delta (the builder writes it; the scratch diff that ran is `/scratch/cache/fix-rw-daybreak-node/logs/intended.diff`)

- `crates/refugium-node/Cargo.toml`: `[target.'cfg(unix)'.dependencies] libc = "0.2"` (already in the lock at 0.2.190; the
  lock gains one line, `"libc",` in `refugium-node`'s dependencies, nothing else; the layer's rustix bump is not taken).
- `crates/refugium-node/src/cookie.rs` `read` (RW-18), the layer's hunk: open with `O_NONBLOCK | O_NOCTTY` on Unix; take the
  metadata of the open file; a folder returns `EISDIR` (Unix); anything that is not a regular file returns `InvalidInput`
  "expected a regular cookie file"; `len() > 4096` returns `InvalidData` "cookie file exceeds 4096 bytes"; the read itself is
  `take(4097)` and refuses the same way if more than 4096 bytes arrive. The public signature stays `io::Result<Cookie>`.
  This doc adds: the `CookieReadError::text` doc comment (`cookie.rs:55-56`) becomes "The error's text (the
  `std::io::Error`'s `Display`): the system's, or one of [`read`]'s own two texts."
- `crates/refugium-node/src/reply.rs` (RW-19, RW-20), the layer's hunks: `classify` becomes a wrapper of a new
  `pub(crate) classify_with_tip` that returns the R14 tip it accepted; the -18 arm gets the guard
  `ctx.kind != JobKind::Run || ctx.method != Method::LoadWallet`, so a run's `loadwallet` -18 falls through to R8.
- `crates/refugium-node/src/job.rs` (RW-19), the layer's hunk: uses `classify_with_tip` and stores its tip; the second
  `checks::tip_checks` call and the `use crate::checks` line go.

## 5. Rows (the test function carries the row name)

| row | file | id |
|---|---|---|
| `cookie_size_limit_and_redaction` | `tests/transport.rs` (new) | RW-18 |
| `cookie_fifo_refused_without_a_writer` | `tests/transport.rs` (new, `cfg(unix)`) | RW-18 |
| `reply_r12_cookie_oversize_sends_nothing` | `tests/replies.rs` (new) | RW-18 |
| `first_tip_at_age_limit_is_the_one_the_job_keeps` | `tests/jobs.rs` (new) | RW-19 |
| `reply_r8_core_refused` | `tests/replies.rs` (extended: case "loadwallet cannot load the wallet", -18) | RW-20 |
| `reply_r3_run_wallet_call_stays_u6` | `tests/replies.rs` (new) | RW-20 |
| `cookie_read_bounded_when_length_lies` | `tests/transport.rs` (new, `cfg(target_os = "linux")`) | RW-18 |
| `testnet4_accepts_its_exact_core_chain_only` | `tests/checks.rs` (extended: Core 290000, chain testnet4, challenge "512103ad") | RW-21 |

The first six are the layer's test hunks, taken as they are. The last two are the review's rows (`agent-reports/review-fixdoc-rw3-node-1214.md` M1, M2), each built with the review's exact text: `reply_r3_run_wallet_call_stays_u6` after `reply_r3_wallet_not_found`, and `cookie_read_bounded_when_length_lies` after `cookie_fifo_refused_without_a_writer` (it reads `/proc/self/smaps`, which reports length 0 and holds more than 4096 bytes, and expects `unreadable(ReadKind::Other, "cookie file exceeds 4096 bytes")`).

## 6. RED rows and plants (run on `3553f47d` with only the section 5 test hunks added)

### 6.1 RED

Command (from the worktree, cargo environment per coordinator `briefs/cargo-env-standard-1124.md`):

    . ~/bin/jobserver-env && build-at-const-path nix develop .# -c cargo nextest run --locked -p refugium-node --build-jobs 6 -j 6 --no-fail-fast -E 'test(=cookie_size_limit_and_redaction) | test(=reply_r12_cookie_oversize_sends_nothing) | test(=cookie_fifo_refused_without_a_writer) | test(=first_tip_at_age_limit_is_the_one_the_job_keeps) | test(=reply_r8_core_refused) | test(=testnet4_accepts_its_exact_core_chain_only) | test(=reply_r3_run_wallet_call_stays_u6) | test(=cookie_read_bounded_when_length_lies)'

Result, rc=100:

    FAIL refugium-node::transport cookie_size_limit_and_redaction
      panicked at tests/transport.rs:773:40: called `Result::unwrap_err()` on an `Ok` value: Cookie(…)
    FAIL refugium-node::jobs first_tip_at_age_limit_is_the_one_the_job_keeps
      panicked at tests/jobs.rs:465:5
      left: None
     right: Some(Tip { blocks: 324700, mediantime: 1790985104 })
    FAIL refugium-node::replies reply_r12_cookie_oversize_sends_nothing
      panicked at tests/replies.rs:120:5: assertion failed: matches!(ran.ended(), Some(Reply::NotReachable { reason: Reason::U1a { .. } }))
    FAIL refugium-node::replies reply_r8_core_refused
      panicked at tests/replies.rs:410:9
      left: NotReachable { reason: U6 }
     right: CoreRefused { method: LoadWallet, message: "Wallet file could not be loaded." }
    PASS refugium-node::checks testnet4_accepts_its_exact_core_chain_only
    PASS refugium-node::replies reply_r3_run_wallet_call_stays_u6
    FAIL refugium-node::transport cookie_read_bounded_when_length_lies
      panicked at tests/transport.rs:806:64: called `Result::unwrap_err()` on an `Ok` value: Cookie(…)
    FAIL [5.024s] refugium-node::transport cookie_fifo_refused_without_a_writer
      panicked at tests/transport.rs:795:14: called `Result::unwrap()` on an `Err` value: Timeout
    Summary 8 tests run: 2 passed, 6 failed, 87 skipped

`reply_r3_run_wallet_call_stays_u6` is a guard row like RW-21's: it passes on main by design (a run's non-`loadwallet` -18 is U6 there
too) and fails only under plant P4 (section 6.2b).

`reply_r12_cookie_oversize_sends_nothing` passes its `sent == 0` line on main and fails at the reason: the 4097-byte cookie
reads, differs from Connect's cookie, and so ends as R13 (U7), not U1a.

### 6.2 RW-21's plants (the row passes on main by design; the plants show it can fail)

- P21a, `src/checks.rs:247`: drop `info.chain != "testnet4" && `. `--test checks`: rc=100, 24 run, 2 FAIL:
  `testnet4_accepts_its_exact_core_chain_only` (at `tests/checks.rs:292`, the existing Core 28 part) and
  `pre_29_testnet4_shows_no_challenge_line` (`:907`). Existing rows already catch this plant.
- P21b, `src/checks.rs:247`: the guard becomes `(info.chain != "testnet4" || version >= CHALLENGE_VERSION) && info.chain ==
  network.chain()` (a challenge line for testnet4 on Core 29 or later only). Whole `-p refugium-node`:
  - with the new row: rc=100, `testnet4_accepts_its_exact_core_chain_only` FAILS at `tests/checks.rs:300` (the new
    `challenge_line().is_none()`), beside the five section 6.1 rows;
  - without the new row (the `tests/checks.rs` hunk reverted): rc=100 with only the five section 6.1 rows failing; nothing
    else catches P21b.
  So the new row is the one row that kills P21b.

The builder repeats P21b on the section 4 tree (with and without the row), then reverts.

### 6.2b Plants of the review's two rows (the review ran each on the section 4 tree; the builder repeats them)

- P4, `src/reply.rs` -18 guard reduced to `ctx.kind != JobKind::Run` (every run call's -18 goes to R8): before the review's rows
  the whole package passed 93/93; now `reply_r3_run_wallet_call_stays_u6` FAILS (the run's `getwalletinfo` -18 shows Core refused,
  not U6). The row passes on main by design.
- P5, `src/cookie.rs`: the read unbounded (`take(u64::MAX)`, no refusal): before the row the package passed 93/93; now
  `cookie_read_bounded_when_length_lies` FAILS. The row fails on main (the unbounded `read_to_string` reads the file).

### 6.3 GREEN

- `-p refugium-node` on the section 3 and 4 tree: rc=0, "95 tests run: 95 passed, 0 skipped" (93 with the layer's rows; 95 with the review's two).
- The full gate, section 10.

## 7. Tests that change

None beyond section 5's two extended rows (`reply_r8_core_refused`, `testnet4_accepts_its_exact_core_chain_only`). Measured:
the section 10 nextest run on the section 3 and 4 tree has no failure, so no existing row asserted U6 for a run's
`loadwallet` -18, a 4097-byte cookie read, or the second tip check.

## 8. Holder-visible screens and the drivers (journey CI rule)

Changed: the Node not reachable text, reason U1a, for a non-regular cookie path or a cookie over 4096 bytes (on the Node screen
and in place of node data on every screen that shows it); the run state of Restore step 6 shows Core refused (R8) instead of
Node not reachable U6 for a `loadwallet` -18. Nothing else.

Grep on `origin/main` `af1b34a9`, run:

    git grep -n -i 'cookie file\|4096\|regular cookie\|has not loaded this setup\|refused loadwallet\|Bitcoin Core refused\|not reachable\|cannot reach Bitcoin' origin/main -- scripts ci

Hits: `scripts/visible_wallet_journey.py:232` (`core.dir / core.chain / ".cookie"`, types a real
Core cookie path: a regular file under 100 bytes, which reads as before); the rest are unrelated 4096s
(`ci/fresh-recovery/engraving_surface/drill.py:251`, `scripts/sec-rw-mrgui-zero-free-fix-gate.sh:133-161`,
`ci/fresh-recovery/wallet_surface/wallet-tests.rev:1`) and a binary match in `ci/fresh-recovery/wallet_surface/wallet-tests.bundle`.
No driver reads U1a, U6 or R8 text. `scripts/offline-sitting-journey.py`, `scripts/offline_sitting_gui.py`, the regtest drill
scripts and `ci/regtest/`: no hit.

Expected driver result: unchanged, every driver passes as on `3553f47d`. No mr `crates/` change and no launcher change, so no
helper re-pin and no drill or fresh-recovery run is owed by this PR (grade row 7: "Drivers read no refugium-node text. No
re-pin.").

## 9. Coverage map (ruling or spec sentence -> row)

| ruling / sentence | row |
|---|---|
| Checks row 1 "a readable regular file" + U1a "not a regular file" -> `expected a regular cookie file` | `cookie_fifo_refused_without_a_writer` |
| Checks row 1 "at most 4096 bytes" + U1a "more than 4096 bytes" -> `cookie file exceeds 4096 bytes`; a 4096-byte file still reads its first line | `cookie_size_limit_and_redaction` |
| U1a at row R12: no request is sent | `reply_r12_cookie_oversize_sends_nothing` |
| §4 bounded read: more than 4096 bytes arriving from a file whose length shows less -> `cookie file exceeds 4096 bytes` | `cookie_read_bounded_when_length_lies` |
| U1a folder ending and system texts unchanged | `cookie_read_failure_kinds`, `check_1_cookie_unreadable_u1a` and the Linux real-file row (existing) |
| R14 tip accepted once (RW-19) | `first_tip_at_age_limit_is_the_one_the_job_keeps` |
| R3 "every call except a run's `loadwallet`" + R8 "-18 from `loadwallet`" | `reply_r8_core_refused` (new case) |
| R3 still U6 for other -18 (other jobs; a run's other calls) | `reply_r3_wallet_not_found` (existing), `reply_r3_run_wallet_call_stays_u6` (new; passes on main by design, P4 kills it) |
| testnet4 on Core 29+ shows no challenge line (RW-21) | `testnet4_accepts_its_exact_core_chain_only` + plant P21b |

Real Core path for RW-20 (a legacy wallet at N's name on Core 31.1): not run here; the grade names it as the evidence that
would settle the real path, and grades RW-20 M on the unit row. Listed as a proposed FOLLOWUPS line (section 12).

## 10. Gate

Full CI for rw (`receipt = full`), on the PR head:

    BUILD_GATE_REPO=refugium-wallet bash <coordinator>/scripts/build-gate.sh <worktree> origin/main

Then `gate-receipt.sh check` exits 0 on the head. The regtest job is nightly in CI; this fix changes no regtest row.

Measured by this author on temporary commit `4d4786a4` (the section 3 and 4 hunks on `3553f47d`; tree as in
`/scratch/cache/fix-rw-daybreak-node/logs/intended.diff`): `build-gate.sh` exit 0. Its summary: `PASS` toolchain 1.92.0, fmt,
clippy, nextest ("2425 tests run, 2425 passed (1 slow), 26 skipped"), doc-tests, xvfb-tests, w38-diag, clippy-gui-ui,
deny-self-test, codec-check, codec-check-self-test, unwrap-deny, unwrap-deny-plant, run-decision-test, code-docs,
clippy-regtest, no-regtest-in-release and no-regtest-dep; `SKIP mutation (paused until 2099-12-31, Brian 2026-12-04: not
incomplete)`. Not run here: the Windows and macOS jobs, and `scripts/regtest.sh`. The builder's head needs its own run; this
one only shows that the intended hunks pass.

## 11. WORDING_REVIEW rows (mnemonic-refugium design/WORDING_REVIEW.md; direct-pushed after the PR merges, not in this PR)

- **RW3-W1** (rw U1a detail, `cookie::read` in crates/refugium-node/src/cookie.rs; source: refugium-wallet
  design/FIX_rw_daybreak_node.md section 2, coordinator agent-reports/grade-daybreak-rw-1214.md RW-18 R18a; status:
  PROPOSED): > "expected a regular cookie file"
- **RW3-W2** (rw U1a detail, `cookie::read` in crates/refugium-node/src/cookie.rs; source: refugium-wallet
  design/FIX_rw_daybreak_node.md section 2, coordinator agent-reports/grade-daybreak-rw-1214.md RW-18 R18a; status:
  PROPOSED): > "cookie file exceeds 4096 bytes"

RW-20 shows the existing R8 text in one more case: no new wording.

## 12. FOLLOWUPS lines (listed only; direct-pushed to rw `design/FOLLOWUPS.md` after this PR merges, `<merge>` = the merge sha)

Status changes (the grade's: closed by rw-3; the three old-format entries are converted as they are closed):

    - [xr-2026-11-11-s8-n1] status=closed@<merge> grade=N kind=input owner=none filed=2026-11-11 src=coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md repo=rw :: cookie::read had no size cap and no file-type check (a FIFO hung the job, /dev/zero grew memory); now a regular file of at most 4096 bytes, else U1a (2026-12-14: Daybreak RW-18, rw-3).
    - [xr-2026-11-11-s8-n2] status=closed@<merge> grade=N kind=ux owner=none filed=2026-11-11 src=coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md repo=rw :: job.rs ran tip_checks a second time with its own clock reading, so a tip at the age limit could leave tip() None; the job now keeps the tip classify accepted (2026-12-14: Daybreak RW-19, rw-3).
    - [xr-2026-11-11-s8-m2] status=closed@<merge> grade=M kind=ux owner=none filed=2026-11-11 src=coordinator/agent-reports/xr-2026-11-11-s8-rw-view-restore-send-node.md repo=rw :: A run's loadwallet -18 showed U6 "it has restarted"; SPEC R3/R8 and the classifier now end it as Core refused (R8) (2026-12-14: Daybreak RW-20 option (a), rw-3).
    - [nightly1205-testnet4-post29-row] status=closed@<merge> grade=N kind=test owner=none filed=2026-12-05 src=coordinator/agent-reports/review-rw249-1205.md repo=rw :: crates/refugium-node/src/checks.rs:247 guard has no row for testnet4 on Core >= 29 with a signet_challenge field in the reply; add version 290_000, chain testnet4, expect no challenge line (2026-12-14: M->N, row added in rw-3).

New line:

    - [rw-loadwallet-18-real-core-row] status=open grade=N kind=test owner=none filed=2026-12-14 src=coordinator/agent-reports/grade-daybreak-rw-1214.md#final-grades refs=xr-2026-11-11-s8-m2 repo=rw :: RW-20's R8 classification of a run's loadwallet -18 is pinned by a unit row only; no regtest row loads a legacy wallet at N's watch-<8> name on Core 31.1.

## 13. Not in this FIX

- Any other hunk of `rw-current.patch`, including its `Cargo.lock` rustix bump and the SPEC §4.6.1 hunk (RW-15, rw-5).
- The "Refugium" / "Refugium Wallet" difference between SPEC and code texts (existing).
- Windows special paths: `read` sets no open flags there (the `O_NONBLOCK` block is `cfg(unix)`, as the layer has it); the
  size cap and the `is_file` check apply on every OS. `cookie_fifo_refused_without_a_writer` is `cfg(unix)`; no Windows row
  was run by this author (the Windows CI job runs the other rows).
