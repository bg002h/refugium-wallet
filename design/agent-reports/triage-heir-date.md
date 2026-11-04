**⚠ Proposes 1 Important (test defect, red main CI; see Grade and the open question on the likelihood test).**

# Triage: `mr-gui::create_round_behaviour::create_step4_summary_on_screen` red on main

Analyst: Sonnet. Worktree `/scratch/code/shibboleth/rw-triage-heir-date`, branch
`triage/heir-date` at origin/main b0086d53. No production code changed; the only
file committed is this report. Machine date during the runs: Wed 2026-11-04 03:06 to
03:20 UTC.

## Verdict: CONFIRMED, a test defect (wall-clock dependence). Not a product defect.

- The expected line is built from the constant `TIP_TIME = 1_790_985_704`
  (2026-10-03 00:01:44 UTC; `create_round_behaviour.rs:31`, used at `:2609`).
- The screen's step-4 summary is dated from the node's **session tip**, which at step 4
  (before any Mint) is the **Connect's** tip, and the test's Connect is
  `ScriptedCore::new().synced(now())` (`create_round_behaviour.rs:41`) whose chain info
  has `"mediantime": now.saturating_sub(660)` (`crates/refugium-node/src/fake.rs:72`):
  the wall clock minus 660 s. `TIP_TIME` is only the later **Mint** tip read
  (`create_round_behaviour.rs:46-52`), which has not run at step 4.
- So the screen's heir date is `wall_clock - 660 + 935,300 blocks x 540 s`
  (= +505,062,000 s, `tip::DATE_SECONDS_PER_BLOCK = 540` in the locked mr-codec
  eddde265, `tip.rs:39,297-298`), and the test's expected date is the same sum with
  `TIP_TIME`. They agree only while both fall in one calendar month.
- Why it flipped between f081c7be (green, 2026-10-26) and b0086d53 (red, 2026-11-02):
  `git diff --stat f081c7b..HEAD -- crates` is empty (no source, no Cargo.lock change;
  the five changed files are AGENTS.md, CLAUDE.md, Cargo.toml comment, README.md, one
  docs recon). Only the clock moved.

### Code path (file:line, read at b0086d53)

| Step | Where |
|---|---|
| screen asks for the summary at the session tip | `crates/mr-gui/src/create_round.rs:1072` `m.mint_summary(create::cards::dating(node))` |
| `dating` = the node's session tip | `crates/refugium-view/src/create/cards.rs:82-89` |
| session tip is set from the Connect's tip | `crates/refugium-node/src/node.rs:568` (`finish_connect`: `self.session_tip = out.tip`) |
| a Connect does not use the "tip read" kinds | `crates/refugium-node/src/job.rs:97-102` (`sets_session_tip`: Check, Mint, ReceiveRead, Build only) |
| the Mint's tip replaces it only after Mint | `node.rs:627` (`finish_job`) and `create/mod.rs:1852` (Minted section) |
| the Connect's `mediantime` is the wall clock | `fake.rs:66-77` `synced_chain_info(now)`, called by `synced(now)` at `fake.rs:149-151` |
| the node cannot be given a fixed clock | `create_round.rs:538` passes `&SystemClock`; `checks.rs:133` rejects a tip whose `time` is more than `TIP_AGE_LIMIT_SECS` (2 h, `checks.rs:14`) from it, so the Connect's `time` must follow the wall clock |

### Hypothesis check

"The on-screen card dates from a different tip or the wall clock" is true: it dates from
the Connect's tip, which the harness derives from the wall clock. The two sibling tests
in the same file (`create_step1_cards_on_screen` :904-907 and
`create_step2_glance_on_screen` :1480-1483, written 2026-10-22 in a04bca0 / aceafba)
build their expected `Dating::Live` from `now() - 660`, the same tip the Connect
gives. The step-4 test (19d7341, 2026-10-25) is the only one that used `TIP_TIME`. The
window where the two agreed happened to include its authoring date.

## Executed evidence

All runs: `PATH=$HOME/.cargo/bin:$PATH`, cargo 1.92.0, `--locked`, in this worktree.

### 1. Unmodified main, once, to a file (`cargo nextest run --locked -p mr-gui --test create_round_behaviour -E 'test(/create_step4_summary_on_screen$/)'`)

```
        FAIL [   0.206s] (1/1) mr-gui::create_round_behaviour create_step4_summary_on_screen
    thread 'create_step4_summary_on_screen' (3152736) panicked at crates/mr-gui/tests/create_round_behaviour.rs:2733:5:
    "Your heir: from block 1,260,000, about Oct 2042": None
     Summary [   0.209s] 1 test run: 0 passed, 1 failed, 26 skipped
```

Same panic, line and message as CI run 41762407287.

### 2. The screen's actual heir line (scratch `eprintln!`, not kept; diff below)

```
SCREEN-HEIR-LINE: "Your heir: from block 1,260,000, about Nov 2042"
EXPECTED-HEIR-LINE: "Your heir: from block 1,260,000, about Oct 2042"
```

### 3. Dependence on the wall clock, executed with libfaketime

`faketime` is not installed. I built libfaketime v0.9.10 from
`https://github.com/wolfcw/libfaketime/archive/refs/tags/v0.9.10.tar.gz` into the
scratch directory (`make` with `-Werror` dropped: the stock build failed on a warning) and ran the
test binary directly, one process per test:
`TZ=UTC LD_PRELOAD=libfaketime.so.1 FAKETIME_DONT_FAKE_MONOTONIC=1 FAKETIME="@<UTC time>" <bin> --exact create_step4_summary_on_screen`
(an earlier sweep without `TZ=UTC` was discarded: FAKETIME is read in the machine's
local zone, UTC-7; without `FAKETIME_DONT_FAKE_MONOTONIC=1` the run hangs).
Unmodified code plus the print above:

```
faked wall clock: heir line on screen (expected "about Oct 2042"); test result
2026-09-20 12:00:00 UTC: screen: about Sep 2042; FAILED
2026-09-29 09:00:00 UTC: screen: about Sep 2042; FAILED
2026-09-29 09:30:00 UTC: screen: about Oct 2042; ok
2026-10-03 00:10:00 UTC: screen: about Oct 2042; ok
2026-10-26 12:00:00 UTC: screen: about Oct 2042; ok
2026-10-30 09:00:00 UTC: screen: about Oct 2042; ok
2026-10-30 09:30:00 UTC: screen: about Nov 2042; FAILED
2026-11-02 12:00:00 UTC: screen: about Nov 2042; FAILED
2026-11-04 03:00:00 UTC: screen: about Nov 2042; FAILED
2026-11-29 09:30:00 UTC: screen: about Dec 2042; FAILED
2026-12-15 12:00:00 UTC: screen: about Dec 2042; FAILED
```

Prediction from the arithmetic (heir date crosses a month when
`wall_clock - 660 + 505,062,000` crosses the 1st of the month 00:00 UTC): "Oct 2042"
from 2026-09-29 09:11:00 UTC to 2026-10-30 09:11:00 UTC. Observed: 09-29 09:00 Sep
(fail), 09-29 09:30 Oct (ok), 10-30 09:00 Oct (ok), 10-30 09:30 Nov (fail). It matches
to the resolution sampled. **The test can pass only in that one-month window and fails at
every wall-clock time after 2026-10-30 09:11 UTC, permanently** (Nov, Dec, ... 2042 never
equal Oct 2042 again). CI run f081c7be (2026-10-26) was inside the window; run
2026-11-02 and PR #63's run were outside. The brief reports Windows failing as well as Linux, as the
arithmetic predicts (no platform term).

### 4. Two dates for one heir block in one session (the harness)

Same run, the Minted section after Mint (second scratch print):

```
MINTED-HEIR-LINE: "You: any time (Owner)\nYour heir: from block 1,260,000, about Oct 2042 (Heir)"
```

Step 4 said "about Nov 2042" and the Minted section "about Oct 2042" in one session.
In the harness this is only because the scripted Mint read carries `TIP_TIME`, a tip 32
days older than the Connect's; a real node's tips never run backwards like that.

### 5. The smallest fix, applied as a scratch change (diff below)

- Whole binary on today's clock (nextest): `27 tests run: 27 passed, 0 skipped`
  (unmodified: the step-4 test fails, per 1).
- The fixed test under the same faked clocks, 11 dates from 2026-09-20 to 2030-06-15
  (each of 2026-09-20, 09-29 09:00, 09-29 09:30, 10-03, 10-26, 10-30 09:00, 10-30 09:30,
  11-02, 11-29, 12-15, 2030-06-15): `ok` at all 11.
- All 27 tests, each in its own process, fixed, under faked 2026-09-20 12:00 UTC and
  2026-12-15 12:00 UTC: `27 passed, 0 failed` at both.
- `cargo fmt --check -p mr-gui`: clean.
- A first attempt, pinning the Connect's mediantime to `TIP_TIME` in `script()`, made
  `create_step1_cards_on_screen` and `create_step2_glance_on_screen` fail (they expect
  `now() - 660`, see above), so it is not the smallest fix and is not proposed.

### 6. Wider suite on unmodified main (once, to a file)

`cargo nextest run --locked -p mr-gui -p refugium-view --no-fail-fast`:
`618 tests run: 617 passed (1 slow), 1 failed, 15 skipped`; the one failure is this
test. Nothing else in these two crates is red for a date reason. `round_screens.rs:7421`
("about Oct 2042") passes: its Minted line uses `tip()`'s fixed `TIP_TIME`
(`round_screens.rs:76-81`) as the Mint read. Other date assertions in mr-gui tests
(`dashboard_behaviour.rs:77,107,129`, `wizard_behaviour.rs:298`) are prefix-only
("about "), and the refugium-view tests use fixed `Tip` constants.

## Could a holder see two different "about <month year>" dates for the same heir block?

- **At one moment, no.** Step 1's cards (`create_round.rs:939`), step 2's glance
  (`:976`), the seat lines (`:815`) and step 4's summary (`:1072`) all call
  `create::cards::dating(node)`, one session tip. The fixed test confirms the screen
  equals `preset_card` for the same tip at every clock tried (item 5).
- **Across a Mint, in principle yes, rarely, and by design.** After a Mint the session
  tip becomes the Mint's tip (`node.rs:627`) and the Minted section is dated from it
  (`create/mod.rs:1852`). The date of a fixed height is `tip.time + (h - tip.height) x 540`;
  a real block averages 600 s, so each new block moves every estimated date later by
  about 60 s (about 2.4 h per day). A session that straddles the instant the date passes
  a month boundary could read "Oct 2042" at step 4 and "Nov 2042" Minted. With a
  session of an hour the date moves about 6 minutes, so the chance is of order
  6 min / 30 days, about 0.014 % per session. The library says as much
  (`tip::height_when`: "a date extrapolated backward from the tip moves with the
  tip") and the line is worded "about". I do not propose changing it; whether a
  session should freeze its dating tip is a product decision I am not making (open
  question 2).

## The smallest fix (test only, one line)

`crates/mr-gui/tests/create_round_behaviour.rs`, in `create_step4_summary_on_screen`
(line 2609): build the expected tip the way the two sibling tests do.

```diff
@@ -2606,7 +2606,7 @@ fn create_step4_summary_on_screen() {
         "owner-heir",
         Dating::Live(Tip {
             height: 324_700,
-            time: i64::try_from(TIP_TIME).unwrap(),
+            time: i64::try_from(now()).unwrap() - 660,
         }),
     )
     .unwrap()
```

Residue: the expected and Connect's `now()` are read a few milliseconds apart, so a
month boundary falling inside that gap (about 1 s in 2.6 million) could fail a run. The
two sibling tests already carry the same exposure. Not worth more code.

The scratch instrumentation used in items 2 to 4 (kept out of the commit):

```diff
@@ -2617,6 +2617,10 @@ fn create_step4_summary_on_screen() {
         heir_line.starts_with("Your heir: from block 1,260,000, about "),
         "{heir_line}"
     );
+    for t in items.iter().filter(|t| inside(t) && t.text.starts_with("Your heir")) {
+        eprintln!("SCREEN-HEIR-LINE: {:?}", t.text);
+    }
+    eprintln!("EXPECTED-HEIR-LINE: {heir_line:?}");
     let dots: Vec<common::BoxItem> = common::boxes(app.window())
         .into_iter()
         .filter(|bx| {
@@ -2723,6 +2727,9 @@ fn create_step4_summary_on_screen() {
     press(&app, "Mint");
     settle(&app);
     assert!(b.get_minted(), "not Minted: {}", b.get_job_text());
+    for t in common::text_items(app.window()).iter().filter(|t| t.text.contains("Your heir")) {
+        eprintln!("MINTED-HEIR-LINE: {:?}", t.text);
+    }
     if !of_type(&app, "MintSummaryCard").is_empty()
         || common::text_items(app.window())
             .iter()
```

## Grade (proposed, not decided)

- **Important** (test defect; unsound assumption, expected value pinned to a constant
  while the screen follows the wall clock). It turns main and every PR red permanently
  from 2026-10-30 09:11 UTC, and "a red suite is itself blocking"
  (`/scratch/code/CLAUDE.md`, Severity). No production behaviour is wrong, so not
  Critical.
- **Minor** (file with no owning phase, ownerless residue): three tests derive their
  expected dates from `now()` (`create_step1_cards_on_screen`,
  `create_step2_glance_on_screen`, `create_step4_summary_on_screen`) and share a
  sub-second month-boundary exposure; a deterministic harness would need the Connect's
  `mediantime` pinned in all three, or a clock injected into
  `create_round.rs:538` (production code; not proposed here).

## Open questions (not decided)

1. My brief does not quote the likelihood test the grading rules refer to, so I applied
   the standing severity text only ("a red suite is itself blocking"). Under a
   likelihood test this is a certainty from now on (every run after 2026-10-30), which
   would not lower it. The controller should confirm Important or regrade.
2. Whether a Create session should freeze its dating tip so step 4 and the Minted
   section cannot disagree across a month boundary (above) is a product decision.

Counts: verdict CONFIRMED (test defect, not product); proposed C/I/M/N = 0/1/1/0
