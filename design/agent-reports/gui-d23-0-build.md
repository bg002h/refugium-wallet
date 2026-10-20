# GUI D23-0 build report: the mr-codec pin and the API smoke tests

Implementer: Opus, high effort, one implementer (plan lane D23, "Implementer
protocol"). Branch `build/d23-0` off `origin/main` 3082e836 (plan PR #21
merge), worktree `/scratch/code/shibboleth/rw-build-d23-0`, target dir
`/scratch/code/shibboleth/rw-build-d23-0-target`. Draft PR #23.

## Outcome

All 7 planned RED rows written, failing at RED for the row's reason, and
passing at GREEN. Every gate job green: local, and all five CI checks on the head (windows and g13 included).
No STOP: §8.3's example card came out as the spec prints it.

## Pin check (step 1)

`git -C mnemonic-refugium merge-base --is-ancestor 922027fe origin/master`
exits 0; mnemonic-refugium `origin/master` is 922027fe itself ("Merge pull
request #104 from bg002h/build/mr-codec-api").

## Rows: planned vs written vs added

| Row | Planned | Written | RED (f8f8b786) | GREEN (922027fe) |
|---|---|---|---|---|
| `api_create_spec_example_card` | yes | yes | does not compile | pass |
| `api_create_restore_set_card` | yes | yes | does not compile | pass |
| `api_verify_restore_set_passes` | yes | yes | does not compile | pass |
| `api_export_restore_set_first_descriptor` | yes | yes | does not compile | pass |
| `api_address_restore_set_index0` | yes | yes | does not compile | pass |
| `api_scripted_io_empty_never_prompts` | yes | yes | does not compile | pass |
| `api_runs_on_stack_bytes_worker` | yes | yes | does not compile | pass |

Planned 7, written 7, added 0. No row passed at RED. The RED error, as the
plan's step 2 names it: `error[E0432]: unresolved import mr_codec::api`
(2 errors; `could not compile refugium-view (test "mr_api_smoke")`).

Files: `crates/refugium-view/tests/mr_api_smoke.rs` (the rows) and its
helper `crates/refugium-view/tests/support/mod.rs` (the API spec §8.2/§8.3
restore-set constants `REC0`, `REC1`, `CARD`, `PLATE0`, `PLATE1`, `SC0`,
`SC1`, `DESC0`, the tip, the five requests, and `on_stack_bytes_worker`).
Requests mirror mnemonic-refugium 922027fe `crates/mr-codec/tests/api.rs`
(PAR-1 to PAR-4); the §8.3 example request is PAR-1's with preset `none`
and roles `creator=creator:B`, `heir1=heir:P`, as UI spec §8.3 gives.

Reading taken, for the reviewer (not a STOP; no behaviour, text, order,
state or default involved): `api_runs_on_stack_bytes_worker`'s "the helper
the GUI will use is the one under test" against GREEN's file list (the
test file and its helper only). The GUI's worker is D23-1's
(`mr-gui`, row `mr_call_uses_stack_bytes`), so here the helper under test
is the test's own `on_stack_bytes_worker`, the same
`std::thread::Builder::stack_size(mr_codec::par::STACK_BYTES)` form API
spec §2.5 gives and D23-1's worker uses. The row checks the helper runs its
closure on a thread of its own with room for 32 MiB of frames (a probe
built alone with the same code overflows and aborts on a default thread,
exit 134, and passes with 64 MiB), then that the four calls return code 0
on it.

## STOPs

None.

## Follow-up items for D23-0

`r1 create N-1` (example omits `--template-preset`): Assigned; built:
`api_create_spec_example_card` names `owner-heir`.

## GREEN changes

- `Cargo.toml`: mr-codec `rev` 922027feb6136eea04e33c5600e3b2502d63de66;
  the mr-codec comment and the `[patch.crates-io]` comment name 922027fe
  (both still said a63892c at base, one bump stale). mnemonic-refugium
  922027fe's own `[patch.crates-io]` is still miniscript ff4732e.
- `Cargo.lock`: `cargo update -p mr-codec`; the diff is exactly mr-codec's
  `source` line (one line out, one in). No STOP.
- `crates/refugium-view/tests/wizard_texts.rs`: both
  `mr_file("crates/mr-cli/src/create.rs")` read
  `crates/mr-codec/src/app/create.rs`. Nothing else in that file changed.
- No `.github/` change. No golden changed, so no re-bless commit.

## Gate (phase close; each run captured once to a file)

Local, inside `nix develop .#` (xvfb inside `nix develop .#xvfb`), never
`--release`:

| Job | Step | Result |
|---|---|---|
| D23-0 rows | `python3 scripts/plan-d23-coverage.py … --filters D23-0` printed `Default 7: cargo nextest run --locked --workspace --no-fail-fast -E '(binary(mr_api_smoke) & (test(=api_create_spec_example_card) \| … \| test(=api_runs_on_stack_bytes_worker)))'` | `Starting 7 tests across 1 binary (27 binaries skipped)`; `7 tests run: 7 passed, 0 skipped` (7 of 7 planned) |
| step 3 check | `cargo nextest run --locked -p refugium-view -E 'binary(wizard_texts) & (test(=preset_descriptions_are_the_pinned_mr_sources) \| test(=preset_notes_are_the_pinned_mr_sources))'` | `Starting 2 tests across 1 binary`; `2 tests run: 2 passed, 6 skipped` (2 of 2) |
| linux | `cargo fmt --all --check` | ok |
| linux | `cargo nextest run --locked --workspace --all-targets --no-fail-fast` | `Starting 196 tests across 28 binaries (4 tests skipped)`; `196 tests run: 196 passed, 4 skipped` |
| linux | `cargo test --locked --workspace --doc` | ok (0 doc tests in `mr_gui`, `refugium_view`) |
| linux | `cargo clippy --locked --workspace --all-targets -- -D warnings` | ok |
| linux | the same with `--target x86_64-pc-windows-gnu` | ok |
| policy | `bash scripts/deny.sh --self-test` | `advisories ok, bans ok, sources ok`; `self-test passed` |
| policy | `bash scripts/codec-check.sh`; `--self-test` | ok; ok |
| policy | `bash scripts/check-unwrap-deny.sh` | ok (planted unwraps fail; unplanted tree passes) |
| xvfb | `scripts/xvfb-tests.sh` | `Starting 4 tests across 1 binary`; `4 tests run: 4 passed, 0 skipped` |
| regtest | (new in D23-2) | not in this phase |

CI on the head (0e18e8d): all five checks pass. CI run 39366135344 (linux, windows x86_64-pc-windows-gnu, policy `deny, codec check, unwrap deny`, real windows Xvfb) success; G-13 run 39366135340 (G-13 reproducibility + G-8: linux-portable, windows, linux-nix-native) success.

## Measurement points

| Measure | D23-0 |
|---|---|
| Commits | 2 on the branch before this report: RED `d41f2d6`, GREEN `0e18e8d`; no fold, no re-bless |
| RED rows | planned 7, written 7, added 0; 0 passed at RED |
| STOPs | 0 |
| Gate failures before first green | none by job; one `cargo fmt --check` miss on the RED files before the RED commit (two long lines), fixed by `cargo fmt` before committing |
| Size | `git diff --stat 3082e836..0e18e8d`: 5 files, 319 insertions, 6 deletions (`Cargo.lock` 2, `Cargo.toml` 6, `mr_api_smoke.rs` +170, `support/mod.rs` +143, `wizard_texts.rs` 4) |
| Tests added | 7 |
| Time | branch created 2026-10-19 20:37:41 -0700; RED 20:42:21; GREEN 20:47:19; local gate green by about 20:53; merge pending (whole-diff review not yet run) |
