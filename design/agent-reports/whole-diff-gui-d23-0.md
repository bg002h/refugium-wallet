wd-d23-0: 0C/0I/1M/1N

# Whole-diff adversarial review: GUI lane D23, phase D23-0

Reviewer: Opus, medium. PR #23 (draft), branch `build/d23-0`, head 638e7e6d,
base origin/main 3082e836. Read-only in the worktree; builds and mutations ran
in a scratch clone (`/scratch/code/shibboleth/review-d23-0-copy`) with
`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-d23-0-target`, both removed
afterwards. Every cargo command ran inside `nix develop .#`.

## The one question

Does the diff build exactly what D23-0 requires, and can any test or gate in it
pass when it should fail? Yes, it builds what D23-0 requires. No test is
vacuous: each of the seven rows failed under at least one mutation I ran.

## 1. Spec vs code

- Code diff (excluding `design/`) is exactly the plan's GREEN file set:
  `Cargo.toml`, `Cargo.lock`, `tests/mr_api_smoke.rs`, `tests/support/mod.rs`,
  `tests/wizard_texts.rs` (the two `mr_file` paths only). 5 files, +319/-6.
- `api_create_spec_example_card`: request = UI spec §8.3 example (preset
  `none`, roles `creator=creator:B`, `heir1=heir:P`, seat map `B,P`, `REC0`
  `REC1`, the tick, tip 324,700 / 1,790,985,704, `Network::Signet`) plus
  `template_preset = owner-heir` (FOLLOWUPS r1 create N-1, as the plan assigns).
  Expected set id, digest and card string equal spec lines 3036-3037 byte for byte.
- `REC0`, `REC1`, `CARD`, `PLATE0`, `PLATE1`, `SC0`, `SC1`, `DESC0` and the tip
  equal mnemonic-refugium 922027fe `design/SPEC_mr_codec_api.md` §8.2/§8.3
  (compared against `git show 922027fe:…`). The PAR-1..PAR-4 requests match the
  §8.2 argv (preset `classic`, roles `owner=creator:B`/`heir=heir:P`; `--keys
  @0=PLATE0 @1=PLATE1`; seat checks via `seatcheck::parse`; epoch/slot/index 0,
  `change` false, and the tip).
- The address constant equals API spec PAR-4/T10's address. `verify` checks
  stdout's last line `verify: passed`. `export` checks the first descriptor and
  `change == false`.
- §4.1.1 Calling convention and the `Io`: every call uses
  `ScriptedIo::new("")` on a `STACK_BYTES` (64 MiB at 922027fe) thread with
  `Network::Signet`.

## 2. RED/GREEN honesty

- All 7 rows exist under their exact plan names.
- At RED d41f2d6, `nextest -p refugium-view --test mr_api_smoke` fails to
  compile with `error[E0432]: unresolved import mr_codec::api` (2 errors), which
  is the reason the plan's row names. Nothing else is wrong.
- At head 638e7e6, `binary(mr_api_smoke) | binary(wizard_texts)` gives
  `Starting 15 tests across 2 binaries`, and all 15 pass. That covers the 7
  rows, plus the two step-3 tests and the 6 other wizard_texts tests.

## 3. False PASS (mutations run on the scratch clone)

| Mutation | Result |
|---|---|
| M1: drop `.stack_size(STACK_BYTES)` from `on_stack_bytes_worker` | `api_runs_on_stack_bytes_worker` SIGABRT (stack overflow); 6 others pass |
| M2: the §8.3 example request rewritten as PAR-5 (hot child, `--seeds`, which prompts for a device name) | `api_scripted_io_empty_never_prompts` FAILs, `io.stderr()` = the device-name prompt; `api_create_spec_example_card` FAILs |
| M3: plates swapped in the restore keys | `api_verify_restore_set_passes`, `api_export_restore_set_first_descriptor`, `api_address_restore_set_index0` and `api_runs_on_stack_bytes_worker` FAIL (code 1) |
| M4: `hot`/`hot_child` added to PAR-1 without seeds | `api_create_restore_set_card` and `api_runs_on_stack_bytes_worker` FAIL (code 1). The io row passes here, because mr refuses before it prompts; M2 is the case where it bites |

Each test therefore failed under at least one mutation. The remaining
mutations, by reasoning: changing the expected card or set id fails the example
row through `assert_eq`. A `DESC0` with a different `/0/*` or `change == true`
fails the export row. A wrong index fails the address row. The step-3 tests
already failed at the old path before the bump (plan step 3; the build report
confirms it).

## 4. Pins

- `922027feb6136eea04e33c5600e3b2502d63de66` is the full SHA of 922027fe
  ("Merge pull request #104 from bg002h/build/mr-codec-api"), and it is an
  ancestor of mnemonic-refugium origin/master (exit 0).
- The `Cargo.lock` diff is exactly mr-codec's `source` line. Both Cargo.toml
  comments name 922027fe.
- 922027fe's workspace still pins md-codec 6cf6599 and miniscript ff4732e5. The
  refugium-wallet `[patch.crates-io]` rev ff4732e5 matches, and there is no
  `vendor/`.

## 5. Advice lens

The phase adds no user-visible text, so there is nothing to follow.

## Findings

- M-1 [plan] The row `api_runs_on_stack_bytes_worker` says "the helper the GUI
  will use is the one under test", but D23-0's GREEN may touch only the test
  file and its helper, and the GUI's worker is D23-1's (`mr-gui`,
  `mr_call_uses_stack_bytes`). That clause cannot be met in this phase. The
  implementer's reading (test the test's own `STACK_BYTES` helper, and let D23-1
  own the GUI worker) is sound and was disclosed in the build report.
  `deferred-minor`, owned by D23-1.
- N-1 [build] `wizard_texts.rs`'s `mr_checkout` still asserts
  `crates/mr-cli/src/create.rs` exists, although no test reads that file any
  more. This is plan-sanctioned ("Nothing else in that file changes"). Its
  message would mislead if a later pin removes the file.
