architect saveload-p1d-bench: 2 answered; 0 prior rulings changed

Worktree /scratch/cache/build-saveload-p1, branch build/saveload-p1, head da2cd20. Inputs read: the builder's STOP
(design/agent-reports/build-saveload-p1d.md:11-18), plan P1d (design/PLAN_gui_save_load_v0.md:147-151, 343-352, 747),
SL-E16 (design/SPEC_gui_save_load_v0.md:539), scripts/plan-saveload-check.py:79-89 and 409-413, Cargo.toml release profile.
Not run: the benchmark itself.

## Q1. How the release-profile benchmark compiles: ANSWER (b), move the benchmark to its own test file

Ruling: `slp1_kdf_benchmark` and its helper `loadavg_first` move out of `tests/save_file.rs` into a new
`crates/refugium-view/tests/kdf_benchmark.rs` that holds nothing else; the BENCH line and the run command name
`kdf_benchmark`. STOP-1's ruling (the release profile, SL-E16) stands unchanged.

Why. Reproduced at da2cd20: `cargo nextest list --locked --cargo-profile release -p refugium-view --test save_file
--run-ignored only` exits 101 with `error[E0432]: unresolved import refugium_node::fake` (save_file.rs:1210;
refugium-node/src/lib.rs:20-21 is `#[cfg(debug_assertions)] pub mod fake;`). (a), gating the fake-using rows, is
fragile. Plan line 59 puts every later `view` row in save_file.rs, and step 4 re-runs the bench whenever `argon2`
changes before v0 ships (plan:352). So the next row that uses `ScriptedCore` would break the printed command again.
That is a C-class "printed command that fails as printed". It also needs a cfg on `connected`, `mint` and three rows
(save_file.rs:1447, 1480, 1869, 1972, 2566). (c) measures a build nobody ships, which breaks SL-E16's "unlock of the
release build". A separate binary depends only on the production API, and no future test-code change can break it.
The plan's checker is already generic over the file (`BENCH view <file> <fn>`, plan-saveload-check.py:411-412).
Measurement validity (checked with `cargo build --locked --release -p refugium-view --test dashboard_format -v`): the
library is built with `opt-level=3` and LTO, the test binary with `lto=fat`, and there is no `-C debug-assertions` and
no `-C panic=abort`. Cargo builds test units with unwinding even though `[profile.release]` sets `panic = "abort"`.
The only differences from the shipped binary are unwind tables, `strip` and `debug`, and none of them is in the Argon2
loop. So the bench measures the shipped KDF code. I could not fetch the Cargo reference text (curl got a 404/22), so
this rests on the observed rustc flags, not on the documentation.

### Code change (a folder transcribes it with no judgement)
1. `crates/refugium-view/tests/save_file.rs`: delete lines 2691-2770 at da2cd20. These are the blank line after
   `slp1_kdf_frozen_values`'s closing `}` through the end of the file: `loadavg_first` and `slp1_kdf_benchmark`.
   The file then ends with `}` on line 2690. Expected sha256 after the change:
   `f01f1417637b651cc1ae29f222eadd9e0be3784498fe7861fb9a971ac74dccc8`. No import becomes unused (`Duration` and
   `Instant` are still used at 516 and 760, and `fs` throughout).
2. New file `crates/refugium-view/tests/kdf_benchmark.rs`, in this order: (i) the 24 lines between the fences below;
   (ii) save_file.rs@da2cd20 lines 2692-2770 verbatim; then (iii) these four exact replacements in (ii), each
   occurring at least once:
   - `--test save_file --run-ignored` -> `--test kdf_benchmark --run-ignored`
   - `let mut svc = std_services();` -> `let mut svc = SaveServices::production();`
   - `drop(create_file(&svc, &path, "benchmark", vec![draft(1, 4)]));` ->
     `let draft = Record { kind: KIND_CREATE_DRAFT, tier: 2, data: vec![1; 4] };` followed by a new line
     `drop(OpenFile::create(&svc, &path, Password::new("benchmark"), 1, vec![draft]).unwrap());`
   - every `pw("benchmark")` -> `Password::new("benchmark")`
   (iv) Delete the line `#[cfg(target_os = "linux")]` that directly follows `/// The first field of /proc/loadavg.`
   (the file-level cfg covers it). Keep the one on `slp1_kdf_benchmark`, because plan:150 names it.
   (v) Run `cargo fmt --all`. Expected: 108 lines, sha256
   `f138d4800ea5cceb7732d2593586741c8a50fb252ed1d83c56e06d04b30da70c`. A different hash means a transcription
   error, so diff against (i)-(iv) before committing.
```
//! Save/load v0, P1d step 4 (SL-E16): the reference-machine KDF benchmark,
//! alone in its own test binary so the release profile builds it (the
//! `save_file` rows use `refugium_node::fake`, which only debug-assertion
//! builds have).

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use refugium_view::saveload::file::{OpenFile, SaveServices};
use refugium_view::saveload::format::{KIND_CREATE_DRAFT, KdfParams, Password, Record};

/// A fresh scratch folder under Cargo's test tmpdir (never `/tmp`).
fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("save-file")
        .join(name);
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

```
   `SaveServices::production()` (src/saveload/file.rs:172-184) replaces the test helper. It is the shipped handle,
   and the bench overrides only `kdf`, so "through the production unlock call" now holds literally.

### Plan text (design/PLAN_gui_save_load_v0.md), old -> new, each old string occurs once
- L59: `test file names: refugium-view \`tests/save_file.rs\` (all \`view\` rows),` ->
  `test file names: refugium-view \`tests/save_file.rs\` (all \`view\` rows; the \`BENCH\` test alone is in \`tests/kdf_benchmark.rs\`),`
- L150-151: `` `slp1_kdf_benchmark` is `#[test] #[ignore] #[cfg(target_os = "linux")]`; its unlock is`` + newline +
  `` `OpenFile::open` of a file `OpenFile::create` made, both with `svc.kdf` at the passes under test.`` ->
  `` `slp1_kdf_benchmark` is `#[test] #[ignore] #[cfg(target_os = "linux")]` in `tests/kdf_benchmark.rs`; its unlock is`` + newline +
  `` `OpenFile::open` of a file `OpenFile::create` made, both with `SaveServices::production()` whose `kdf` is set to the passes under test.``
  (both lines keep their two-space indent)
- L352: ``4. `slp1_kdf_benchmark` (ignored test in `tests/save_file.rs`, Linux only).`` ->
  ``4. `slp1_kdf_benchmark` (ignored test in `tests/kdf_benchmark.rs`, alone in that file so the release profile builds it: `tests/save_file.rs` uses `refugium_node::fake`, which only debug-assertion builds have; Linux only).``
- L352: `--test save_file --run-ignored only --no-capture slp1_kdf_benchmark` ->
  `--test kdf_benchmark --run-ignored only --no-capture slp1_kdf_benchmark`
- L747: `BENCH view save_file slp1_kdf_benchmark` -> `BENCH view kdf_benchmark slp1_kdf_benchmark`
Fold needed: yes. One commit holds the code move and the plan edits, and that commit's sha becomes `BENCH due <sha>`.

### The controller's command (in the P1d worktree, PATH starting with $HOME/.cargo/bin, no other job running)
`cargo nextest run --locked --cargo-profile release -p refugium-view --test kdf_benchmark --run-ignored only --no-capture slp1_kdf_benchmark`

### Verified (scratch change in the worktree, then `git checkout -- .` and the new file removed; `git status` clean)
- `cargo nextest list --locked --cargo-profile release -p refugium-view --test kdf_benchmark --run-ignored only`:
  exit 0, listing `refugium-view::kdf_benchmark slp1_kdf_benchmark`.
- `cargo clippy --locked -p refugium-view --all-targets -- -D warnings`: exit 0. `cargo fmt --all --check`: exit 0.
- `cargo nextest list --locked -p refugium-view --test save_file --test kdf_benchmark --run-ignored all`: exit 0.
  `slp1_kdf_frozen_values` stays in save_file, and the bench is listed once, in kdf_benchmark.
- `SL_BASE_REV=9565dc06… FOLLOWUPS=design/FOLLOWUPS.md python3 scripts/plan-saveload-check.py --after P1d`:
  the new file with the old BENCH line gives `FAIL BENCH slp1_kdf_benchmark is not an ignored test` (the checker
  catches a stale line), and with the plan edits it gives `RESULT: 0 failure(s)`.
- With the plan edits, the s4/s5/s6/preset spec gates each report `failures 0`. `ci/code-docs-check.sh` (with the new
  file intent-added) reports `ok`.
- `scripts/spec-saveload-gate.sh` reports 26 failures both on clean da2cd20 and with the edits, with no env set
  (16 cite, 10 followups: `FOLLOWUPS_FILE` unset). These are pre-existing and environment-dependent, not caused
  by this change. The controller runs that gate with its usual env.

### Rejected
- (a) `#[cfg(debug_assertions)]` on the fake-using rows: the next `ScriptedCore` row in save_file.rs breaks the
  printed command again.
- (c) release with `debug-assertions = true`: this measures a non-shipped build and contradicts SL-E16.
- Ungating `refugium_node::fake` in release (feature or cfg): it ships test scaffolding in the production crate.

## Q2. The builder's own wordings: DEFERRED, none wrong in substance

The D-14 sentence, E8-E13, E15, the plan A5/A5a split and the §3a KDF-row rewording go to the wording review,
deferred (FOLLOWUPS `saveload-wording-review`, whose owning phase is mnemonic-refugium `design/WORDING_REVIEW.md`).
None of them blocks. I checked the one point the builder flagged against d48abc6's diff of
design/IMPLEMENTATION_PLAN_mr_gui_v1.md. The KDF row lost "raised until one unlock takes at least 1 s on the slowest
supported machine", but the same row now ends with SL-E16's EDIT text "A5a raises the passes until one unlock of the
release build ..." (plan:802). The floor is kept, and in SL-E16's form, so it is correct in substance. I graded none.

## Open questions
None.

Essential files
- /scratch/cache/build-saveload-p1/crates/refugium-view/tests/save_file.rs:1210, 1447-1490, 2686-2770
- /scratch/cache/build-saveload-p1/crates/refugium-node/src/lib.rs:15-21
- /scratch/cache/build-saveload-p1/crates/refugium-view/src/saveload/file.rs:172-184
- /scratch/cache/build-saveload-p1/design/PLAN_gui_save_load_v0.md:57-61, 147-151, 352, 747
- /scratch/cache/build-saveload-p1/scripts/plan-saveload-check.py:79-89, 409-413
- /scratch/cache/build-saveload-p1/design/SPEC_gui_save_load_v0.md:539

counts: Critical 0, Important 0, Minor 0 (the STOP is answered; no new finding)
