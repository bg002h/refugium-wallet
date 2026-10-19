r3-build: 0C/1I/2M/0N

# GUI plan draft 9 (lane D23), review r3, build slice

Reviewer: Opus, medium effort. Tree: `plan/ui-create-restore` at 0a932c2, base
54d35b3, read-only. Brief: `coordinator/briefs/gui-plan-d23-r3.md`. Scope: phase
order, the D23-0 pin bump, gates against every workflow job, the regtest and signet
rows and where they run, the implementer protocol, commit shapes, FOLLOWUPS
dispositions and the PMD rulings as folded.

## Machine-checked here (not by reading)

- `git -C mnemonic-refugium merge-base --is-ancestor 922027fe origin/master` exits 0;
  origin/master is `922027feb6136eea04e33c5600e3b2502d63de66` (0 commits after it).
- API at 922027fe (`crates/mr-codec/src/api.rs`): `Outcome<T> { pub report: Report,
  pub result: Result<(u8, T), Failure> }`, `code()`, `stdout()`, `stderr() ->
  Zeroizing<String>`; `create -> Outcome<Option<MintedCard>>`, `verify ->
  Outcome<()>`, `export -> Outcome<Vec<WatchDescriptor>>`, `address ->
  Outcome<Option<String>>`; `Report::default()`, `Report::line`, `Failure::fail`,
  `Failure::usage` public (so `check_s5_4_export_refused`'s, `outcome_other_code_as_2`'s
  and `create_step4_code0_no_card_as_2`'s hand-built `Outcome`s are constructible);
  `pub mod api`, `par`, `seeds`, `seatcheck`, `export` in `lib.rs`.
- `mr` built at 922027fe (`cargo build --locked -p mr-cli`, target
  `/scratch/code/shibboleth/review-gui-plan-r3-build-target`): `mr 0.1.0-dev
  (922027fe)`; `create --help` has every flag the fixtures use (`--template-preset`,
  `--preset`, `--role`, `--seat-map`, `--heir-card`, `--keys`, `--height`, `--time`,
  `--no-other-cards-on-these-paths`, `--same-seed`, `--sibling`, `--sibling-keys`).
  The `--same-seed` fixture as printed: exit 1 without the flag; with it `set id:
  a7ff7335fd5c15ce`, `card digest: 10f0160bf51b65c7`, as the plan says.
- `python3 scripts/plan-d23-coverage.py … --filters D23-<n>` for n = 0..8: counts 7,
  17, 50 + 4 regtest, 50, 25, 48 + 6 regtest, 26 + 2 regtest, 30 + 3 regtest, 5 + 1
  xvfb; each equals the phase's tables (D23-2: transport 8, checks 17, replies 16,
  reconnect 5, node_screen 4; D23-4: restore_check 23, render 1, node_states 1; D23-5:
  restore_watch 17, restore_run 30, rail 1). `EXPECT_` per phase (3/1, 9/2, 11/2, 14/2)
  recounted from the regtest tables: correct.
- `cargo tree --locked -p mr-gui -e normal,build,features --target all` runs offline
  on the current tree and prints `feature "<name>"` lines (4315), so the `regtest`
  row's `grep -c test-regtest` can count an enabled feature.
- No `#[ignore]` test exists today in `refugium-view` (only `mr-gui/tests/xvfb.rs`),
  so `--run-ignored only` on `-p refugium-node -p refugium-view` selects only the
  regtest rows, as the plan says.
- `cargo-deny`: `allow-wildcard-paths = true`, so a path dependency on the new
  `refugium-node` passes `wildcards = "deny"` like `refugium-view`'s.
- mnemonic-refugium's `ci/regtest/get-core.sh` at 922027fe exists, pins 31.1 only and
  prints `<extract>/bitcoin-<VERSION>/bin`; its regtest job's shape is as r1 build M3
  says.
- The hooks R4 names exist: `callback open-profile(int)` on the window
  (`ui/shell.slint:237`), `callback navigate(Route)` on the bridge
  (`ui/bridge.slint:39`); the real app installs the shell through the same
  `shell::install` the in-process tests and the screenshot harness call
  (`src/child.rs:161`, `src/screenshot.rs:210`).

## Gates against the workflow jobs

| Workflow job | Plan gate row | Match |
|---|---|---|
| ci.yml `linux` | `linux` | same commands (fmt, nextest `--workspace --all-targets --no-fail-fast`, doc, clippy native and windows-gnu) |
| ci.yml `windows` | `windows`, CI on the head | same |
| ci.yml `policy` | `policy` | same four scripts |
| ci.yml `xvfb` | `xvfb` | same |
| g13.yml `g13` | `g13`, CI on the head | same |
| new `regtest` | `regtest` | script printed, run per Core, `cargo tree` check; job preamble as r1 build M3 |

## Important

### I-1 [pre-existing] How `mr-gui` gets its `Core`, and what "tries the defaults once at start" does in the GUI tests, is undecided

Location: "D23 crates and seams" (the `mr-gui` row), D23-2 steps ("the try-once-at-start
rule") and `node_screen_only_when_defaults_fail`; "Existing tests and goldens" (the
D23-2 start screen, the `shell-start` goldens re-blessed, `accessibility.rs` kept);
D23-8 `xvfb_round_restore_window`.

The seams table fixes `refugium-node`'s `Core` trait with two implementations (HTTP and
`ScriptedCore`) and has `refugium-view`'s sequences take `&dyn Core`, but it never says
how `mr-gui` gets the `Core` it uses, or where the start-up connection attempt runs.
The real app and every in-process GUI test enter through the same `shell::install`
(`child.rs:161`; `screenshot.rs:210`; the inventory's tests). Spec §4.2.1: "At start,
Refugium tries the defaults once without asking; the screen opens only when that
fails."

Failure scenarios:
1. An implementer who puts the start-up try where the shell starts makes every
   in-process GUI test from D23-2 on open a real `TcpStream` to 127.0.0.1:38332 and
   read the developer's real `~/.bitcoin/signet/.cookie`. On CI (no node) check 1 or 2
   fails and the Node screen opens over the start screen. On Brian's machine, with a
   synced signet Core, the start screen stays and the status bar says Synced. The
   rewritten `start_screen_lists_every_profile`, the re-blessed `shell-start` and
   `shell-start-narrow` goldens and `accessibility.rs`' start shots then pass on one
   machine and fail on the other. Or they get blessed against whichever machine
   blessed them.
2. An implementer who puts the try only in the real child's start has no decided way
   to make `node_screen_only_when_defaults_fail` drive "defaults pass" and "defaults
   fail" through a fake.
3. `xvfb_round_restore_window` launches the real binary in a sandbox. Its only hooks
   are fault injections (`test_hooks.rs`), and there is no node. PMD-6 says Balance is
   reached only from Restore step 6 at Watching, and Send only after it. So the row
   cannot open Balance or Send unless the implementer invents a new debug-only hook
   that puts a scripted Core in the shipped binary, which is a behaviour choice the
   protocol forbids. The row as written is unbuildable without a STOP.

Every mr-gui screen row of D23-2 to D23-8 needs this seam (`node_screen.rs`,
`create_round_behaviour.rs`, `restore_behaviour.rs`, `balance_behaviour.rs`,
`round_screens.rs`, `xvfb.rs`), so it belongs in the plan's fixed seams, not in each
phase's judgement. Likelihood test: condition (1) fails (it is not a refusal: the
tests and goldens depend on the machine, or a needed row cannot be built).

Fix text. Add a row note under "D23 crates and seams":

"`mr-gui` takes its node as a `Box<dyn refugium_node::Core + Send>` factory passed to
`shell::install` (a new parameter). The real child (`child.rs`) passes the HTTP client
and makes the start-up try (§4.2.1 "At start, Refugium tries the defaults once") right
after install. `shell::install` itself makes no call. Every in-process test and the
screenshot harness pass `refugium_node::fake::ScriptedCore`. The existing tests and
the `shell-start` goldens get a ScriptedCore that answers no call, so no start try runs
and the start screen shows. The status bar's node state in those goldens is "not
connected". `node_screen_only_when_defaults_fail` calls the child's start-up function
with a ScriptedCore twice: once passing checks 1 to 9 (the start screen stays, Synced),
and once failing check 2 (the Node screen opens). `xvfb_round_restore_window` launches
the binary with the debug-only hook `REFUGIUM_TEST_HOOK=scripted-core-restore-set`
(compiled only with debug assertions, like every hook in `test_hooks.rs`). The hook
installs a ScriptedCore that serves checks 1 to 9 and step 6 for the restore set, so
the window walks Restore to Watching, then opens Balance and Send."

Alternatively, if Brian prefers no new hook, change `xvfb_round_restore_window` to
"opens Restore and shows Balance's and Send's no-node texts via `invoke_navigate`",
and say so in PMD-6's text. Either way, record it as a ruling or a seam, not as
implementer judgement.

## Minor

- M-1 [pre-existing] The `regtest` gate's `cargo tree … -e normal,build,features`
  excludes dev-dependencies, so it cannot catch the plan's other prohibition, "No
  `Cargo.toml` enables either feature, dev-dependencies included". A dev-dependency
  `refugium-view = { …, features = ["test-regtest"] }` in `mr-gui` would make the
  `linux` job compile the regtest targets. Their rows are `#[ignore]`d, so nothing
  passes falsely. Add `git grep -n 'test-regtest' -- '*Cargo.toml'` showing only the
  two `[features]` lines and the `[[test]]` `required-features` lines. Owner D23-2.
- M-2 [pre-existing] D23-8 has no commit shape or owner for a signet-walk divergence
  that "earns a change" (the walk report goes in its own commit, but the change's
  phase, review and re-walk are unnamed). Say: each such change is a fold of D23-8 with
  its own whole-diff review before the lane closes, or a FOLLOWUPS entry owned by "UI
  spec draft 24". Owner D23-8.

## r2 build Importants, checked against the fold (ceb7fe8)

| r2 | Fixed as the record says | Note |
|---|---|---|
| I-1 | yes: ruling R4; "Existing tests and goldens" with the hooks and the inventory; the start screen in D23-2, "Create a setup" in D23-3, "Open a setup from its plates" to Restore in D23-4; re-bless commits named per phase | the hooks named exist (above); the start try those tests now meet is I-1 above |
| I-2 | yes: `scripts/regtest.sh` printed whole; nextest's exit status first, then the `Summary` run and passed counts against `EXPECT_`; D23-2's GREEN quotes a real red run; the gate extracted and ran it on stubs (record's red proofs) | `EXPECT_` counts recounted: correct |

## Phase order, protocol, commit shapes

Order D23-0 to D23-8 holds. Each phase's rows use only surfaces built in it or earlier,
except the GUI node seam (I-1). The protocol covers the worktree, RED first, STOP files
with continuation, and an Opus whole-diff review per phase. Commit shapes are named per
phase (gate output in D23-0's; the CI change in its own commit; golden re-bless commits
separate).

## FOLLOWUPS dispositions

Every item of `ui-spec-d23-r1` to `-r11-deferred-minors` and `ui-spec-d23-r9-must-decide`
is in "D23 follow-up reconciliation", each Assigned (phase and test), ruled (PMD-7x,
test), Closed (confirming test) or Deferred to "UI spec draft 24". Every item of
`gui-plan-d23-r1-deferred-minors` and `-r2-deferred-minors` carries a bracketed D23
phase or "D23 close". `gui-rpc-user-password-signin`, `mr-gui-api-anytime-input-weight`
and `mr-gui-api-current` are open with later owners. No orphan.

## PMD rulings as folded

PMD-1 to PMD-7s and R1 to R4 match `gui-plan-create-restore-rulings.md` and the lane's
precedence list. PMD-7c is now erratum D23-E3 in spec §4.2.1's Cookie row, which
resolves the record's "Noted, not changed". PMD-1's fallback is moot (r2's regtest
check).

## Re-graded deferred minors (text the r2 fold changed)

- `gui-plan-d23-r1` build M5 (clipboard rows in the display-less `linux` job): the fold
  rewrote `seed_rule_clears_clipboard_after_paste`. Still Minor: that row is
  secret-handling class, and `receive_copy_clipboard_rule`'s text is unchanged (fails
  closed: red, not a false pass, unless the implementer adds a seam).
- `gui-plan-d23-r1` build M3 (Core 26.0 pin): D23-2's step and the gate row were
  rewritten. Still Minor (fails closed).
- `gui-plan-d23-r2` build M-1 to M-4: in the text the fold wrote. Unchanged since, so
  still Minor.

None became C or I.

Design concern (ungraded): the slim form puts every GUI-test seam (node, clipboard,
file dialog, clock) in implementer judgement, so the first review that sees them is
D23-2's whole-diff review; I-1 is the one a row cannot be built without.
