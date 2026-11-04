# Review: refugium-wallet PR 64 (`fix/heir-date-test`, head 7895587, base main b0086d53)

Reviewer: Sonnet slice, 2026-11-03. Brief: `review-rw-heir-date-fix.md` (coordinator briefs). One question: can
`create_step4_summary_on_screen` still give a false PASS or a false FAIL? The worktree was read only; my
runs used a second detached worktree `/scratch/cache/rw-review-heir-date` (7895587) with its own target
`/scratch/cache/rw-review-heir-target`.

## Scope facts I checked first

- `git diff origin/main...HEAD --stat`: `create_round_behaviour.rs` (1 line), `design/FOLLOWUPS.md` (+17),
  the build report and the triage report. The crates/ diff is the one line at L2609:
  `time: i64::try_from(TIP_TIME).unwrap(),` -> `time: i64::try_from(now()).unwrap() - 660,`. Matches the grade's fix text.

## (1) Same tip as the screen; full heir text still asserted

- Connect: `script()` builds `ScriptedCore::new().synced(now())` (`create_round_behaviour.rs:41`); `synced` ->
  `synced_but(now, GetBlockchainInfo, synced_chain_info(now))` (`fake.rs:149-151`), and `synced_chain_info` gives
  `"blocks": 324_700` and `"mediantime": now.saturating_sub(660)` (`fake.rs:66-77`). The Mint read is queued after,
  in `steps` order (`fake.rs:103-108`, `push_back`), so the Connect gets the first `GetBlockchainInfo`
  reply and the Mint the second (`mediantime: TIP_TIME`).
- `finish_connect` sets `session_tip = out.tip` on a Synced Connect (`node.rs:566-568`); `out.tip` is
  `checks::tip_checks` -> `Tip { blocks, mediantime }` (`checks.rs:136-139`). Connect is not in
  `JobKind::sets_session_tip` (`job.rs:97-102`), so only a Check, Mint, Receive read or Build moves the tip later.
- Between the Connect and the assertion the test only opens Create, fills steps 1 and 2, opens steps 3 and 4
  (`example_at_step4`, L2554-2565). Step 3's path call "makes no Core call" (spec L4656; `finish_job` is the only
  other writer, `node.rs:626-628`), so the screen's tip is still the Connect's.
- The screen: `create::cards::dating(node)` (`cards.rs:82-89`) -> `Dating::Live(Tip { height: blocks, time: mediantime })`;
  step 4 calls it at `create_round.rs:1072`. The test's `Tip { height: 324_700, time: now() - 660 }` is that same tuple:
  same height, `time` = mediantime = `now - 660`. The only gap is that `now()` is read twice (script() and L2609): F1-M, filed.
- Strength: the expected line is `preset_card("owner-heir", Dating::Live(..)).lines[1].text`, checked to start with
  `"Your heir: from block 1,260,000, about "` (L2616-2619), and then used as `l` in the `for (l, dot)` loop
  (L2628-2640) where `find(l)` needs `t.text == l`, an exact whole-text match against the rendered text items inside the card,
  plus the dot beside it. A miss pushes to `failures`, and `assert!(failures.is_empty())` closes the test. So the whole
  heir text is still asserted exactly, not a prefix or a month-less match. The fix changed only the tip the expectation is built from.

## (3) FOLLOWUPS entries (format and cites), checked before the runs

- Format: both entries sit at the end of `design/FOLLOWUPS.md` after one blank line, headed `## <name>`, then `Tier`,
  `Status: deferred-minor`, `Owning phase: ownerless`, `Source`, as the neighbouring deferred-minor entries
  (`walk2-pr3-plan-r1-deferred-minors`, `walk2-pr1-spec-r3-deferred-minors`) do. The file ends in a newline.
- Cites resolved at 7895587: `checks.rs:133` is the `clock.now().saturating_sub(info.time) > TIP_AGE_LIMIT_SECS`
  test (time only, never `mediantime`); `cards.rs:82-89` is `fn dating`; `create_round.rs:937` is the step-1 cards
  comment and `:1072` is `m.mint_summary(create::cards::dating(node))`; spec L1919-1920 holds the "only Create step 3's
  path line" sentence; spec L4423 and L4745 date from the session tip. `node.rs:84-88` (grade cite) is `SystemClock`.

## (2) Runs (executed; binary built from 7895587 in my own worktree and target)

Binary: `create_round_behaviour-99234e2198e2f93c` (`cargo test --locked -p mr-gui --test create_round_behaviour --no-run`,
Rust 1.92.0). Command as the triage printed it, one process per test (the binary is built for nextest's
process-per-test: run as one process, 26 of 27 fail at the PR head too, so I did not use that mode):
`TZ=UTC LD_PRELOAD=<libfaketime.so.1 built in the triage scratch> FAKETIME_DONT_FAKE_MONOTONIC=1 FAKETIME="@<UTC>" <bin> --exact create_step4_summary_on_screen`.

- Real clock (2026-11-04 03:56 UTC, outside the old window): `1 passed`.
- Fixed code, step-4 row, faked UTC, all `ok` (15 of 15). Heir-date crossings computed as `wall - 660 + 505,062,000 s` =
  00:00 UTC on the 1st; one run 60 s either side of each of six crossings (12 runs): 2026-09-29 09:10 / 09:12,
  2026-10-30 09:10 / 09:12, 2026-11-29 09:10 / 09:12, 2026-12-30 09:10 / 09:12, 2027-01-30 09:10 / 09:12 and
  2027-02-27 09:10 / 09:12. Plus the wall-clock month boundary (2026-10-31 23:59 and 2026-11-01 00:01) and 2030-06-15 12:00.
  (One extra line `x UTC rc=1` in my scratch log is my script reading a label argument as a date; not a test run.)
- Whole binary, 27 tests, each in its own process, fixed code, faked 2026-09-20 12:00, 2026-10-30 09:10,
  2026-10-30 09:12 and 2028-02-29 23:59:30: 0 failures at each of the four dates (27 enumerated by `--list`, also 27 `#[test]` in the file).
- Plant (the brief's): L2609 `- 660` -> `- 660 - 40 * 86400`, rebuilt. Real clock: FAILED at `create_round_behaviour.rs:2733:5`,
  `"Your heir: from block 1,260,000, about Sep 2042": None`. Faked: 2026-10-30 09:10 FAILED (`Sep 2042`),
  09:12 FAILED (`Sep 2042`), 2026-11-29 09:12 FAILED (`Oct 2042`), 2030-06-15 FAILED (`May 2046`). The planted expected month moves with the
  faked clock (so the fake reaches the test's `now()`), and the row fails at every date: it cannot false-PASS this way.
  Plant reverted (`git checkout`, tree clean at 7895587).
- Not a hole in "false PASS": the session tip holds only `blocks` and `mediantime` (`node.rs:104-110`), so the screen cannot be dated
  from Core's `time`, and the 660 s offset is below the month resolution of "about Mon YYYY".

CI on the PR head at review time (`gh pr checks 64`): deny/codec/unwrap-deny pass, regtest pass, run decision pass;
linux, windows and real windows were still pending. The brief's settled local gate is not re-run here.

## Findings

### Critical / Important: none.

The crates/ diff is the grade's fix text, the expected line comes from the same tip the screen uses (the Connect's `mediantime`),
the whole heir text is still matched exactly, and the row passes at every faked date tried and fails under the plant.

### Minor

**M-1 `design/FOLLOWUPS.md:1581` (entry `ui-spec-session-tip-sentence`, L1575-1581): the proposed rewording is itself stale.**
It says to reword spec L1919-1920 to "Create step 1's dates, step 3's path line and step 4's summary use it". Step 2's glance card
dates from the session tip too: `create_round.rs:976` `m.glance(create::cards::dating(node))`, `cards.rs:81` "The dating step 1 and
step 2 use (R-9)", and the entry's own sibling entry names `create_step2_glance_on_screen` among the three tests that read the session tip.
Applied literally, the spec would say step 2 does not use it: the same "only"-style error the entry is filed to remove.
Likelihood: Minor (a spec sentence, fails closed at a spec review; needs the next UI-spec author to apply the text verbatim and the
reviewer not to compare it with `create_round.rs:976`).
Fix wording for the entry: "Create step 1's and step 2's dates (the cards and the glance), step 3's path line and step 4's summary use it", and add
`create_round.rs:976` and `cards.rs:81` to the cites.

### Nit

- **N-1 `design/FOLLOWUPS.md:1573` (`create-tests-read-clock-twice`, "Fix:"):** "pin the harness tip `time`" names the wrong field
  on a literal read: Core's `time` is what check 7 ages against the clock (`checks.rs:133`); pinning it to `TIP_TIME` makes the Connect refuse
  the tip (older than 2 h) and turns every `script()` test red. The lever is `mediantime`, as the next sentence says. The `synced_but(..., ...)`
  JSON is also left to the implementer. I ran this wording: in `script()`, `let mut connect = refugium_node::fake::synced_chain_info(now());
  connect["mediantime"] = json!(TIP_TIME); let sc = ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, connect);` and the three
  tests' `time: i64::try_from(TIP_TIME).unwrap()`: it compiles and 27 of 27 pass per process at the real clock and at faked 2026-09-20,
  2026-10-30 09:12 and 2030-06-15 (reverted). Suggested text: "Fix: pin the Connect's `mediantime`. In `script()` start from
  `refugium_node::fake::synced_chain_info(now())` (`fake.rs:66`, `pub`), set `mediantime` to `TIP_TIME`, pass it to `synced_but(now(),
  Method::GetBlockchainInfo, ..)`, and have the three tests expect `TIP_TIME`."
- **N-2 `design/FOLLOWUPS.md:1572` ("about 1 in 2.6 million runs"):** that figure is the grade's condition (ii) alone (one second in 2.6 million is the
  crossing second). Condition (i), a whole-second tick inside the gap between `script()` and L2609, makes a run rarer still: the whole test takes
  0.12 to 0.19 s here, so about 1 in 15 million. Only on a stalled runner (gap of a second or more) does it approach 1 in 2.6 million. Harmless (fails closed); say "at most about 1 in 2.6 million".
- **N-3 `design/FOLLOWUPS.md:1571,1580` (Source lines):** the grade is cited only as a path in "the Refugium coordinator folder"
  (tracked in the coordinator repo, `agent-reports/grade-2026-11-03-rw-heir-date.md`, dae2be32). No other entry in this file cites a file outside the
  repo. Both entries restate their facts, so they stand alone; adding the coordinator commit (dae2be32) would make the cite resolvable.

### Checked, no finding

- Fix commit message (9e22be8): its account (test passed only 2026-09-29..2026-10-30, sibling tests at L900 and L1476) matches the code and my runs.
- Build report: `TIP_TIME` has 6 other uses (L46, 371, 420, 601, 694, 784), RED panic site `:2733:5` and text reproduce with the plant; "about 24" `script()` tests is 26 call sites, within "about".
- The committed triage report (verbatim persist) names a production clock injection only as "not proposed"; the F1-M entry carries the grade's correction.

Previous-round attribution: first review of this PR, no earlier review round. All four findings (M-1, N-1, N-2, N-3) are in FOLLOWUPS text that
fix commit 9e22be8 (build report: Implementer Sonnet; effort not recorded in the report) wrote; the one-line test change has none.

Counts: C/I/M/N 0/0/1/3
