# Walk-2 PR 1 build report (Node, selectable text)

The plan `design/PLAN_walk2_pr1.md` is built: steps S1 to S6, each a RED commit
then a GREEN commit, with every gate green on the final code head `686f988`.

| | |
|---|---|
| Implementer | Opus, high effort, one implementer |
| Branch | `build/walk2-pr1`, off `main` 586d934 |
| Worktree | `/scratch/code/shibboleth/rw-build-walk2-pr1` |
| Target | `/scratch/code/shibboleth/rw-build-walk2-pr1-target` |
| Logs | `/scratch/code/shibboleth/rw-walk2-pr1-logs/`, one folder per step, plus `<step>-mutants/` |
| Pull request | Draft PR #50 |

Two STOPs were raised and ruled during the build (see "STOPs"). Their plan-row
corrections each landed in a commit of their own.

## Per step

**How the build mutants were run.** Each mutant was applied alone in the
worktree by `rw-walk2-pr1-logs/mutant.py`. The script ran the mutant's row,
then restored the file byte for byte, so no mutant was ever committed. Each
GREEN commit message quotes every failure line.

| Step | RED | GREEN | Filter at GREEN | Build mutants |
|---|---|---|---|---|
| S1 | 4f5d49d (8 failed) | fd1a489 | 8/8 | none (pure rules) |
| S2 | 4ba2b90 (10 failed) | 2d0f8ce | 10/10 | none (pure rules) |
| S3 | 7f801a2 (3 failed) | 718b278 | 3/3 | none (pure rules) |
| S4a | 321348d (8 failed) | be55d26 | 8/8 | 5 of 5 fail their rows |
| S4b | b1fadad (5 failed) | b403474 | 5/5 | 6 of 6 fail their rows (the ruled `continue_to` Balance-arm mutant included) |
| S4c | 6c9bbbf (5 failed) | 9e0c0cb | 5/5 | 6 of 6 fail their rows |
| S5a | 05d44c3 (5 failed, 9 guard rows passed) | 7706c3e | 14/14 | 16 of 16 fail their rows; the `NodeScreen`-plain-`Flickable` mutant fails its row, so that row is not weak |
| S5b | 69285e9 (3 failed, 3 rewritten rows passed) | 193d864 | 6/6 | 15 of 15 fail their rows |
| S6 | — | 686f988 (FOLLOWUPS) | — | — |

**Build impact.** All eight `walk2-pr1-build-impact` items are closed in
FOLLOWUPS with their GREEN shas:

| Item | Closed by |
|---|---|
| 1, 2, 3 | be55d26 |
| 4 | fd1a489 |
| 5 | b403474 |
| 6 | 9e0c0cb |
| 7 | 193d864 |
| 8 | 7706c3e |

## Gates on the final code head, 686f988 (S6)

Each gate was run once and captured to a file under
`rw-walk2-pr1-logs/s6/`.

| Gate | Result |
|---|---|
| `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | 597 run, 597 passed, 9 skipped |
| `cargo test --locked --workspace --doc` | exit 0 |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | exit 0 |
| The same clippy with `--target x86_64-pc-windows-gnu` | exit 0 |
| `scripts/deny.sh --self-test` | exit 0 |
| `codec-check.sh` | exit 0 |
| `check-unwrap-deny.sh` | exit 0 |
| `ci/code-docs-check.sh` | exit 0 |
| `ci/run-decision-test.sh` | exit 0 |
| `nix develop .#xvfb -c scripts/xvfb-tests.sh` | 9 run, 9 passed; `xvfb_round_restore_window` and `a_real_session_writes_nothing` included |
| `scripts/regtest.sh`, Core 31.1 | 16 of 16 rows passed |
| `scripts/regtest.sh`, Core 26.0 | 3 of 3 rows passed |

`regtest_restart_gives_node_not_reachable` still gives U1. The baseline on main
was 552 passed.

**CI on the draft PR, run 39771566151 on 686f988, is green on every job:**
- run decision
- linux (nextest, clippy, clippy windows-gnu, fmt)
- windows (nextest, clippy; x86_64-pc-windows-gnu)
- real windows (Xvfb)
- regtest (Core 31.1 and 26.0)
- deny, codec check, unwrap deny

The earlier failing CI runs were on RED commits only: 69285e9 RED(S5b), and
6b4340a, which sits on RED(S5a).

## STOPs

### STOP 1 (S4b)

- **Report:** `walk2-pr1-stop-1.md`.
- **Ruling:** `walk2-pr1-stop-1-ruling.md`, option A.
- **The point:** `continue_after_synced_connect` expected Balance's and
  Receive's reads to run after Continue. Spec row E25 clears the kept results
  at the Retry's Connect, so the opener's read is gated to the check-again
  text.
- **Plan row corrected in:** 6abd5bc.
- **FOLLOWUPS line filed in:** fd6de6f (`walk2-pr1-build-stop-1-deferred-minors`).

### STOP 2 (S5a)

- **Report:** `walk2-pr1-stop-2.md`.
- **Ruling:** `walk2-pr1-stop-2-ruling.md`, option B.
- **The point:** `status_bar_state_text_block`'s Create step 4 cannot scroll
  at 1440 x 560.
- **The ruled row:** Create step 2, with Shift+Tab twice.
- **Plan row corrected in:** 6b4340a. The same commit folds plan r1 M-4,
  re-graded Important by the ruling.

No other STOP. Plan review r1 M-5 asked whether a compile failure counts as an
accepted RED. Every RED here was a compiling commit: the new names went in as
seams, stubbed as the rows' mutants or as today's behaviour, and each RED row
failed for its Catches reason.

## Readings and deviations

Each is also named in its step's commit.

### Test rows

- **The band's spoken label (S4a).** The status bar's band "Signet" is spoken
  "Network: Signet" (NetworkBand's label). `status_bar_name_only_on_node_form`
  therefore matches the bar's texts as `[name, "Network: Signet", tagline]`.
- **Paste-test platform (S5a).** `selection_paste.rs` uses its own platform,
  as planned (a `MinimalSoftwareWindow`), which has no event loop. After
  setting the new value, the test calls
  `slint::platform::update_timers_and_animations()` so that `changed`
  handlers run. This is test mechanics, not a loosening.
- **Clipped elements in the tree search (S5a).** The tree search skips what a
  page clips:
  - `node_screen_keeps_focused_block_in_view` reads the set of blocks at
    1440 x 1400 before it shrinks to 560 px.
  - `status_bar_state_text_block` checks "able to scroll" with a wheel and
    back, as the STOP 2 ruling wrote.
- **A deletion one step early (S5a).** `walk1_i1_one_stop_per_panel` is listed
  in "Existing tests" (G5): deleted, replaced by
  `round_screens_selectable_blocks` at S5b RED. S5a's Node form blocks already
  make it fail, so it was deleted in S5a's GREEN. Because it is in the plan's
  list, this was not a STOP.
- **Rewritten rows passing at RED (S5b).** `walk1_i1_panel_text_and_icons`,
  `walk1_i1_save_by_tab_from_copy_all` and `walk1_i1_watch_by_tab_from_copy_all`
  pass at RED. Each change is a bound or a lookup that today's tree already
  meets.

### Names and structure the plan did not fix

- **The `CookieMissing` rename (S1).** Under the rename, `http.rs`'s
  `Signing::Connect(None)` gives `CookieMissing`. This answers plan r1 M-1.
- **An extra bridge property (S4b).** I added `NodeBridge.continue-focused`
  (an in-out int). The "Continue to <place>" button is created only when Synced
  arrives, which is after `focus-continue` has already changed. Its `init`
  therefore needs a record of which serial it last took the focus for.
- **No base element (S5a).** `SelectableText` and `SelectableNotice` are
  declared with no base element. Rectangle already has a `color` property (a
  deprecated alias of `background`), so the plan's `color` look property
  cannot be declared on a Rectangle-based component, and `Empty` is not
  exported in Slint 1.18.
- **Joined-text bridge properties (S5b).** The lists that became one block
  each got a joined-text property, set in Rust. Slint cannot join an array,
  and the plan names none:
  - CreateBridge: `card-text`, `tokens-text`, `kits-text`, `checklist-text`
  - RestoreBridge: `s6-rest`
  - BalanceBridge: `lines-rest`, `recv-lines-rest`
  - SendBridge: `lines-rest`, `saved-text`
- **Block ids on component instances (S5a).** ShownValue's block is
  `value-block`, carried by its instances `node-address` and `node-signin`.
  `round_blocks_keep_their_look` reads `value-block` (plan r1 M-2).

## Deferred minors filed

One: `walk2-pr1-build-stop-1-deferred-minors`, the STOP 1 ruling's §4.2.1
wording ("opening Balance or Receive reads").

The spec's deferred-minor sections r1, r2 and r3 are noted: no item in them was
answered by a build ruling. Two items are built as plan readings: r1 N-1 as
R-9, and r2 N-3 as R-2.

## Next

The coordinator dispatches the mandatory whole-diff adversarial review,
`design/agent-reports/whole-diff-walk2-pr1.md`.
