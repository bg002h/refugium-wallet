r1-build: 0C/0I/5M/1N

# GUI plan draft 10 (lane D23 on UI spec draft 24), review r1, build slice

Reviewer: Opus, medium effort. Tree: `plan/ui-create-restore` at 001865f, base
`origin/main` b11fae88, read-only (the scratch worktrees and target dir are removed).
Brief: `coordinator/briefs/gui-plan-d24-r1.md`, slice `build`: phase order, the
mr-codec pin, gates against every workflow job, regtest/signet rows, "Test seams",
implementer protocol, commit shapes, the inventory, FOLLOWUPS dispositions, erratum
D24-E1 as plan text, and the two known Mint-fold gaps.

## Machine-checked here

- Pin: mnemonic-refugium `origin/master` is `922027feb6136eea04e33c5600e3b2502d63de66`;
  `git merge-base --is-ancestor 922027fe origin/master` exits 0. `pub mod api` is
  absent at f8f8b786 (so D23-0's RED fails to compile) and present at 922027fe;
  `api::{create,verify,export,address}` and `par::STACK_BYTES` (64 MiB) exist.
  mnemonic-refugium's `Cargo.toml` and `crates/mr-codec/Cargo.toml` show no diff from
  f8f8b786 to 922027fe. `crates/mr-cli/src/create.rs` and
  `crates/mr-codec/src/app/create.rs` both exist at 922027fe.
- D23-0 step 3 run on a scratch worktree: rev bumped and `cargo update -p mr-codec`
  run (offline): the `Cargo.lock` diff is exactly mr-codec's `source` line, and
  Cargo.lock has only one package from that repo. With the two `wizard_texts.rs`
  paths changed, `cargo nextest run --locked --workspace --all-targets
  --no-fail-fast` gave 189 passed, 4 skipped, 0 failed. The plan's printed
  `wizard_texts` filter gave `Starting 2 tests`, and both passed.
- mr at 922027fe (`cargo build --locked -p mr-cli`): prints `mr 0.1.0-dev
  (922027fe)`. `create --help` has every flag the fixtures use; `verify --help` has
  `--card`, `--digest`, `--keys` and `--seat-check`. The gate runs the new
  `create_consent_tick_is_a_mint` fixture at 324,699 / 1,790,985,104
  (`plan-gate-d23.sh:230`).
- `cargo tree --locked -p mr-gui -e normal,build,features --target all | grep -c
  test-regtest` prints 0 on the tree. The same tree has 4315 `feature "` lines, so the
  check can count an enabled feature. nextest is 0.9.146, the same as CI.
- `regtest.sh`'s version match against real binaries: the Nix Core 31.1 prints
  "Bitcoin Core daemon version v31.1.0" and matches `*v31.1.0*`. A v24.0.1 binary
  and a non-Core `bitcoind` ("Bitcoin Satellite v0.2.4") fall through to the refusal
  arm.
- `EXPECT_` counts recounted from the regtest tables: node 3 rows, restore 6, balance
  2, send 3. That gives 31.1 = 2 / 8 / 10 / 13 and 26.0 = 1 / 2 / 2 / 2 at D23-2 /
  5 / 6 / 7, as printed. `plan-d23-coverage.py --filters D23-0..8` prints 7, 17, 49
  + 3 regtest, 53, 25, 49 + 6, 21 + 2, 30 + 3, and 5 + 1 xvfb. D23-2's 49 equals its
  tables (8 + 16 + 14 + 7 + 4).
- Inventory grep re-run: 12 test files hit, each in the table. `tests/common/mod.rs`
  is not a hit. `shell::install`'s only src callers are `child.rs:161` and
  `screenshot.rs:210`.
- FOLLOWUPS against "D23 follow-up reconciliation" (my own script): all 108 items of
  `ui-spec-d23-r1..r11-deferred-minors` and the three d24 entries are in the table
  (the 109th row is r9 must-decide). Each `[→ D23-n]`/`[d24 → D23-n]` tag equals the
  table's phase, and each `[settled by …]` tag is a Settled row. No re-owned item is
  left without a phase.
- Erratum D24-E1: `git diff b11fae88 HEAD -- design/SPEC_ui_refugium_wallet.md`
  shows only D24-E1's lines: the header note, "Create's Mint and its consent ticks"
  in "No background watching", the Mint row of the jobs table, the disabled-inputs
  list, and §8.3 "Consents at step 4". This is consistent with MR-1 and with
  `create_consent_tick_is_a_mint`.
- `scripts/check-unwrap-deny.sh` iterates `crates/*/Cargo.toml`, so it picks up
  `refugium-node` with no edit. `codec-check.sh` pins no revision.

## Gates against the workflow jobs

| Workflow job | Plan gate row | Match |
|---|---|---|
| ci.yml `linux` | `linux` | fmt, nextest `--workspace --all-targets --no-fail-fast`, doc tests, clippy native and windows-gnu: same |
| ci.yml `windows` | `windows`, CI on the head | same |
| ci.yml `policy` | `policy` | same four commands |
| ci.yml `xvfb` | `xvfb` | same; `xvfb-tests.sh` passes `"$@"`, so the coverage script's `-E` form works |
| g13.yml | `g13`, CI on the head | same, with its G-8 self-test |
| new `regtest` | `regtest` | script printed, run per Core, plus the `cargo tree` check |

## Re-fold record, r3 build

r3 build I-1 (the node seam and the start-up try) is folded as "Test seams",
`node_screen_only_when_defaults_fail`, the `scripted-core-restore-set` hook and
"Existing tests and goldens", in the reviewer's first option. r3 build M-1 and M-2 are
deferred to D23-2 and D23-8, as `gui-plan-d23-r3-deferred-minors` lists.

## Critical / Important

None.

## Minor

- M-1 [refold] Implementer protocol, "Known open points", ends: "(for example, a Mint
  pressed again on a Minted card and then ended by row R10 or R14, D23-3)". It cites
  this as a point that needs a STOP. Ruling MR-2 and `create_remint_failure_keeps_card`
  now decide it, so the example is stale and invites an unneeded STOP. It fails
  closed: a STOP is extra work, not a wrong build. Fix: drop the parenthesis, or use
  an item still open (for example d24 r1 create-balance-send M-8, Review and Save
  after rows E1 and E25).
- M-2 [refold] Known gap 1: a consent tick while the node is not Synced. D24-E1 makes
  the tick "a Mint", and Mint "waits for … a synced node" (§8.3 Gating), so the
  reading that the tick is disabled with Mint's waits text is the natural one. But
  `create_consent_tick_is_a_mint` covers only (c), a Run holding the lock. No case pins
  "not Synced: tick disabled with 'Mint waits for a key record for every seat and a
  synced node (Node: <state>).', no call, the consent not recorded". It fails closed:
  either reading makes no card. Conditions: (1) the holder is in Advanced and meets
  a consent refusal; (2) between that Mint and the tick, another job's reply (row R1
  to R4, R12 or R13) or a failed Connect moves the node off Synced. Fix: add case (d)
  to the row with the text above, Node not reachable and Not connected each a case.
- M-3 [refold] Known gap 2: a re-Mint that ends in mr code 1 or 2. MR-2 says "or by any
  other failure, keeps the earlier card; a failed job changes nothing". The plan does
  not say where the refusal panel shows beside the kept card. `create_remint_failure_keeps_card`
  pins only (a) R10 and (b) R14, so nothing pins that "Save as text file…" then writes
  the earlier card's lines and not the refusal's. Conditions: (1) Mint re-pressed with
  inputs unchanged (mr is deterministic, JC-9); (2) only the tip has moved, and mr
  refuses at the new tip inputs it accepted before. No fixture at 922027fe is known to
  do this, and code 2 needs an mr bug. The case is close to unreachable, so it is
  Minor. Fix: in the row, add "(e) an mr refusal (a constructed code-1 `Outcome`
  through the call the model uses): the earlier card, its panel and its Save stay; the
  refusal panel is shown under the card under the heading 'This Mint was refused; the
  card above is the earlier one'". Rule on the heading text, or STOP.
- M-4 [refold] "Test seams", Clocks: only `refugium-node`'s Clock is fixed. Neither
  `shell::install`'s factory nor the `scripted-core-restore-set` hook says how
  `mr-gui`'s in-process tests and the real binary under xvfb get a clock that agrees
  with the scripted tip. The fixture tip (`time` 1,790,985,704, 2026-10-03 00:01 UTC)
  is already 17 days behind the real clock. A ScriptedCore that serves it under the
  real clock fails check 7 in every `mr-gui` screen test and in
  `xvfb_round_restore_window`. It fails closed and loudly at RED/GREEN. Fix: "the node
  factory also yields the `Clock`; in-process tests and the hook pass a fake clock set
  to the scripted tip's `time` plus 60 seconds".
- M-5 [refold; re-grade of `gui-plan-d23-r1-deferred-minors` build M5, text touched by
  the re-fold] The re-fold added the clipboard's 60-second clear to `mr-gui`'s timers
  ("uses the same mock time"), but `receive_copy_clipboard_rule` says "(fake clock)".
  No clipboard seam is fixed, and these rows run in the `linux` job, which has no
  display, so a real `arboard` there fails. Still Minor: it fails closed in the gate,
  and the seam is an implementation choice. Fix: "the clipboard is a seam
  (`arboard` in the binary, a recording fake in tests); its clear uses the Slint
  testing backend's mock time".

Re-grades of other deferred minors whose text the re-fold or the Mint fold changed:

- `gui-plan-d23-r2-deferred-minors` build M-3: D23-2's steps were rewritten and still
  read "the `test-regtest` features and the `[[test]]` declarations of
  `refugium-node`". Still Minor: cargo refuses a missing `refugium-view/test-regtest`.
- r2 build M-1 (parallel regtest nodes on PMD-1's 18443) and r3 build M-1: text
  unchanged, still Minor.
- The re-owned `ui-spec-d23-*` and `ui-spec-d24-*` items: none is now C or I.
  d24 r1 create-balance-send M-5 and N-4 and d24 r2 node-restore M-7 are settled by
  MR-1 and MR-2, each with its row.

## Nit

- N-1 [refold] "Test seams" says the existing tests "run no start-up try". The
  binary-launch tests (`launcher.rs`, the existing `xvfb.rs` rows) run the real
  child, so they do make the real try. Each sets HOME to its sandbox, so the try
  resolves a cookie path that does not exist there and gives U1 with no request. It
  is harmless, but say so.

Design concern (ungraded): on Core 26.0 the regtest rows cover only the checks and a
fresh restore. Balance's, Receive's and Send's RPCs (`listunspent` `parent_descs`,
named `walletcreatefundedpsbt`) are untested on the oldest Core the round accepts.
