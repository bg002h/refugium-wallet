# Adversarial review: refugium-wallet exit-code implementation (2026-11-26)

Diff `ca70dd56..HEAD` on `fx/refugium-wallet`. The commits are 7c0fe9a4 (pin bump to 8cc88e4d), 3e368726 (exit-code changes) and c22a8c69 (pin to mr-codec 9131377b).
Normative spec: mnemonic-engrave `design/SPEC_constellation_exit_codes.md` rev 6 (§2a, §3, R1-R14, §7g, §7j, §7k).
I read mr-codec at 9131377b in `/home/user/fx/mnemonic-refugium`; HEAD there is 9131377b.

**Verdict: 0 Critical, 1 Important, 5 Minor, 5 Nit.**

## What I measured and what I read

### Measured
- I ran these with `CARGO_PROFILE_*_DEBUG=0 CARGO_INCREMENTAL=0 --offline`. No source was edited, and the builds were already cached, so nothing recompiled:
  - `cargo test -p refugium-view --lib exit_status`: 5/5 pass.
  - `--test mr_panel`: 19/19 pass.
  - `--test create_round`: 130/130 pass.
  - `--test receive`: 12/12 pass.
  - `--test restore_check`: 29/29 pass.
- I compared the mr source regions that `wizard_texts.rs` pins, at 2c67cebf against 9131377b, using `git show` in the mr checkout:
  - the `TEMPLATE_PRESETS` table;
  - `PRESET_PRIVACY` and the `3of5-2heirs` duty;
  - the `error.rs` "has 12 words" template;
  - the `current.rs` to-deadline template.
  
  All four are byte-identical. So the 4 `wizard_texts` failures (`cargo metadata --offline` cannot fetch `accesskit_ios`) hide no drift from the pin bump.
- I checked the environment claims:
  - uid is 0;
  - `/usr/bin/x-terminal-emulator` exists;
  - `/nonexistent/w2-unwritable-tmp` exists and is root-owned.
  
  The panic messages in `rw-pin2-view.log` match the classification:
  - `save_file.rs:10229` "planted" (root ignores the read-only folder);
  - `w2_sitting.rs:1214` "a read-only folder is refused";
  - `:3545` the closing file was written;
  - `:2089` "mr was not asked";
  - `wizard_texts.rs:121` the cargo metadata download error;
  - `slzero…` the heap copy count.
  
  `rw-pin2-gui.log` records only PASS/FAIL lines, with no panic text. Its two FAILs are `w2_spawn_fallback`, which is consistent with `/usr/bin/x-terminal-emulator` being on the search path, and `w2_wire_phone_closing_write_again`, which is the root and read-only-folder class. The log lists 259 PASS. The exit_codes, launcher and `exit_codes_status_decoded_by_the_help_legend` tests are all PASS.
- **Note:** `/nonexistent/w2-unwritable-tmp` was most likely created by the test suite itself running as root, since `w2_sitting.rs:2082` sets TMPDIR there. The implementer's report says it pre-existed. This is environment either way.

### Read only
Everything else:
- `launcher_windows.rs`, `xvfb.rs` and the regtest rows were not run;
- I did not run a mutation test, because editing source was not allowed.

## Critical

None.

## Important

### I1. The sitting status decoded is the terminal's, while the probe asks `mr-sitting`

**Where:** `crates/mr-gui/src/sitting_spawn.rs:227-233` (decode) and `:194-197`/`:346` (probe target).

**Spec conflict:** §7j: "The probe must run the same file the run spawns". The process whose status is read is `x-terminal-emulator`, not `mr-sitting`, but `scheme_of` probes `mr-sitting --help`.

**Why the status is usually the terminal's:** in production, an early end within the 2 s watch is rarely `mr-sitting`'s status. `SCRIPT` (`:19`) blocks on `read -r _` after any non-zero `mr-sitting` status, and after a zero status for verbs other than `sit`. So the terminal outlives the watch unless the operator presses Enter within 2 s or the shell's stdin is at EOF. The typical early non-zero status is the terminal emulator's own.

**Failure scenario:**
1. The operator is on a Wayland session with no XWayland.
2. `x-terminal-emulator` resolves to xterm, which prints "Can't open display" and exits 1.
3. `mr-sitting` on the stick is current, so its help ends with the legend.
4. W2-SI-03 shows `exit status 1 (a check said no)`.
5. The operator is pointed at a non-existent comparison failure in their plan or plate, instead of at the terminal.

The same happens for a terminal that rejects `-e`, which shows e.g. 2 → "an input is invalid".

The new test `exit_codes_status_decoded_by_the_help_legend` passes only because its `TERMINAL` stub runs the script with stdin closed, so `read` returns at once and the stub's status is `mr-sitting`'s. Nothing tests a terminal that fails on its own.

This is the implementer's spec question 3, and it is real. §7k asks for decoding, while §7j's same-file rule forbids it here.

**Fix (pick one):**
- (a) Keep `EndedEarly` bare, as before, and raise a §7k erratum: the status is the terminal's, so it cannot be decoded.
- (b) Make the decoded value provably `mr-sitting`'s. Have `SCRIPT` write `$s` to a file mr-gui names, in a private directory passed as a positional argument. Decode only that value, with the probe, and show the terminal's own status bare.

Option (a) is one line and fails safe.

## Minor

### M1. Ruling 8's "16 alone is amber" is implemented but never applied

**Where:** `crates/refugium-view/src/exit_status.rs:649-651` (`Reading::amber`).

**Problem:** nothing outside the module's unit test calls `amber()`; I grepped `crates/*/src`. A 16-alone sitting status becomes `Launch::EndedEarly`, which is shown through `spawn_failed_text` as a start failure (W2-SI-03). That is neither amber nor "a correction was applied, verify".

On the panel side, `CallState::of_code(16)` is `Refused`: Continue is disabled with "mr refused: correct what its text names". That fails closed. It is unreachable today, because only `mr_codec::repair` sets REPAIRED (grep of mr-codec src at 9131377b) and the wallet never calls repair.

The implementer's report says "a 16 alone is never Started… EndedEarly, named" and "Bit-16 amber… applies only to the sitting status". The second half is not true: no amber is drawn anywhere.

**Fix:** pick one:
- remove `amber()` and the report claim, and record that no reachable path yields 16; or
- carry the reading into the W2-SI-03 text or colour.

Either way, add a test that `CallState::of_code(16)` stays fail-closed, or name the decision in UI §4.1.1 [EXIT-1].

### M2. The INVALID half of `is_path_refusal` is untested in the negative

**Where:** `crates/refugium-view/src/create/run.rs:272-275`.

**Problem:** every test that reaches `PathLine::Paths` has the path line under code 2: the real mr through `Recorder` `None`, or `Fake::Refused`, which is now `MrFailure::invalid`. Every `PathLine::Other` test has a line without the `mr: create needs a key for every seat:` prefix. I grepped the tests for that prefix next to `Usage`, `Warned`, `with_code`, `no(` and `refused(`, and found none.

So mutating `is_path_refusal` to `true` would, as far as I can read, survive the whole suite. The old `code == 1` gate had the same gap, but the gate's predicate is exactly what this change moved.

**Concrete risk:** a later mr reclass of the refusal, e.g. to 1 or to 8 under a different reading of test 6, would leave the wallet showing "Correct what mr names" and no paths. The wallet's own logic then has no failing test until the real-api `step3_path_line_panel` run.

That real-api test does pin today's class: I measured create_round at 130/130 against 9131377b.

**Fix:** in `create_round.rs` add a leg that fakes the prefixed line under `Fake::Warned { code: 1 }`, `{ code: 8 }` and `Fake::Usage`, and asserts `PathLine::Other`. Add the same leg for `path_line_for_plan`, through `w2_sitting.rs` `PathApi` with a non-INVALID code.

### M3. The pin is on an unmerged branch rev

**Where:** `Cargo.toml:43-47` and `Cargo.lock:2984`.

**Problem:** 9131377b is on `claude/project-thread-o57s2k`, not on mnemonic-refugium master; the comment says so.

**Failure scenario:**
1. The mr branch is squash-merged or rebased, then deleted.
2. 9131377b becomes unreachable on GitHub.
3. A fresh clone or a CI cache miss of refugium-wallet master then fails `cargo fetch`.

**Fix:** make it an explicit merge gate. Do not merge this wallet branch until 9131377b, or its merge-commit successor, is on mr master. Re-pin to master and re-run the pin checks in the same PR (the CLAUDE.md "Pins and patches" hazard).

### M4. mr-gui's own stdout writes cannot raise 32

**Where:** `crates/mr-gui/src/diagnostics.rs:45-51`, used by `args.rs:184` (`--help`), `:173-180` (`--version`) and `:151` (`--check-libs`).

**Problem:** `to_stdout` discards write errors, so `mr-gui --help >&-` (or to a full disk) exits 0 with the legend lost. R8 says that every binary's output failure adds 32. R12 permits 32 for the GUI.

**Fix:** have `to_stdout` return the write and flush result, and map an error other than EPIPE to `exit_codes::IO` in these three arms.

### M5. Old-number comments survive in refusal-state code

**Where:** `crates/refugium-view/src/create/refusal.rs:34` reads "`None` unless it is a refusal (code 1)".

**Problem:** the function now accepts the whole 1..63 refusal state. The `[EXIT-1]` amendment covers spec prose, not code comments, so the next reader may re-introduce `== 1`.

**Fix:** reword to "a refusal (codes 1 to 63)". Grep `crates/*/src` for other `code 1`/`code 2` doc mentions; the ones in the diff were updated.

## Nit

- **N1.** `crates/refugium-view/src/create/mod.rs:4405-4410` re-implements `Called::shown_code()` (`run.rs:279-282`) inline. Use `r.shown_code()` so the "0 with no card is usage" rule has one home.
- **N2.** `CallState::of_code(130)` is `Internal`, which shows "mr stopped on an internal error". R12 keys 130 as "stopped". This is unreachable from `api` (`u8`, no prompts), so it is only a wording or consistency point. A one-line comment at `mr_panel.rs:255` would close it.
- **N3.** `sitting_spawn.rs:114` still says `signal <n>` for a killed child. R12 suggests "killed by signal N". §W2-6's W2-SI-03 text governs, so align it only if the W2 spec is amended.
- **N4.** `Scheme::of_help` (`exit_status.rs:581-593`) matches the legend by `ends_with` on the space-joined text. A help ending in `…xExit status: 0 = …`, with no separator, would read as Bits, and "paragraph beginning" is approximated by "line beginning". This is harmless in practice; a token-boundary check would make it exact.
- **N5.** Commit 7c0fe9a4 does not build alone. The report says so, but it breaks `git bisect` across the range. Consider squashing it into 3e368726 before merge.

## Checked and sound

**(a) Decoding of mr-codec results.** Every site that reads `Outcome::code()` or `Called::code` was checked:
- `create/mod.rs:4324`;
- `create/run.rs:303`;
- `create/sitting.rs:1180,1321,1651`;
- `create/replay.rs:182`;
- `create/first_address.rs:205-208,233-238`;
- `balance/receive.rs:350-358`;
- `send/build.rs:279-284`;
- `action/job.rs:183-190,280-287`;
- `restore/check.rs:127,187`;
- `restore/mod.rs:201,797-812,866,906`.

They key only on 0 against not 0, or route through `CallState::of_code`. None of them keys on 1, 2, 3 or 5 as a whole number. `restore/lock_diag.rs:564` (`code == 1 || code == 50`) is Win32 `ERROR_INVALID_FUNCTION`/`ERROR_NOT_SUPPORTED`, not an mr code.

`CallState::of_code` gives:
- 0 → Success;
- 1..=63 → Refused;
- 64 → Usage;
- 101 and every other u8 → Internal.

`api` returns `u8`, so signals cannot reach it. Every consumer of the new `Internal` variant behaves correctly:
- `restore/mod.rs` `step5`: the lead is `INTERNAL_TEXT`, and the gate is off with no reason, as [EXIT-1] says.
- `create/refusal.rs::lead_of`: `None`, so no "Mint refused" row lead.
- `mr-gui/create_round.rs:2625,2671` `continue_reason()`: `None`.
- Balance's `ReceiveState::Refused(CallState)`.

The codes the wallet's api calls can return at 9131377b, read from mr-codec:
- `Failure::{no, invalid, refused, io, usage}`;
- `with_code(e.exit_class())`;
- `Ok(NO)` from `verify.rs:852`.

REPAIRED and UNVERIFIED are set only in `repair.rs`, and the wallet never calls repair; I grepped every crate.

**(b) mr-gui's own exits.**
- `--help` and `-h`: usage, then `LEGEND` last on stdout, exit 0. The legend text is pinned to §3/R11 in `exit_status.rs:670-685`, and the test passes.
- A bad argument exits 64.
- `--check-libs` with no window system exits 32.
- A failed screenshot exits 32.
- The launcher's missing window system exits 32.
- `Verdict::StartFailure` exits 32 and `Verdict::Crash` 101.
- The UI child's and message child's start failures exit 32. The launcher reads only `.success()` from either (`launcher.rs:348,351`).
- A panic in the launcher itself is Rust's 101.
- `process::exit`, `abort` and `ExitCode::FAILURE` are absent from `crates/*/src`.
- `main.rs` only forwards `main_with`.
- There is no other binary in the workspace.

**(c) The path call.**
- The two mr-codec sites that produce "create needs a key for every seat:" are `app/create.rs:949`, the chain text, and `:987`/`:2342`. All of them are `Failure::invalid`.
- No other create refusal text carries that prefix. I grepped mr-codec and mr-cli src.
- `hotrun.rs` and `uprun.rs` reclass other errors, and none of them yields this text.
- create is atomic and fails on the first failure, so only 2, or 18 under R1, can carry the line.
- `Bits::from_code(...).contains(INVALID)` accepts both, and rejects 0, 64, 101 and every code without bit 2.
- A different INVALID refusal, without the prefix, still goes to `Other`, because all three sites also require the line.

**(d) Wallet-safety invariants.**
- No generation, epoch or result-invalidation logic changed. `results()` and `path_generation` are untouched.
- No fixture module changed; `fixtures/` is not in the diff.
- `exit_status.rs` holds no fixture data.
- Exact-sat amounts, address cross-checks, descriptor membership and PSBT save are untouched.
- Every address cross-check still requires code 0 and an equal address before `Ready`/`Built`.

**(e) Tests.**
- The new and changed assertions use the new numbers, and the old numbers are gone from the asserted values.
- `outcome_class_codes_refusal` and `outcome_internal_and_other_codes` are non-vacuous. They assert state, lead and reason over 1, 2, 3, 8, 32, 34 and 63, and over 65, 100, 102, 125, 130 and 255.
- `exit_codes_pinned_to_the_spec` pins every constant and the legend.
- The `launcher.rs` assertions changed from `!success()` to exact 101 or 32.
- `hc_check`'s 1 → 8 matches mr's reclass of the hot-cold guardrail under test 5.
- The test gap is M2.

**Other.**
- The miniscript patch rev is unchanged, and Cargo.lock's mr-codec rev equals Cargo.toml's.
- The `wait_within` refactor keeps the old start-watch semantics: Started after 2 s, and SpawnError when `try_wait` errors.
- The `--help` probe runs on the `worker::mr_call` thread (`create_round/sitting.rs:471,598`), not on the UI thread. It is bounded at 2 s, and it kills and reaps the child on timeout.
