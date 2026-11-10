**⚠ Important: two STOPs (B0 build break; B1 GREEN row needs an undecided reachability point). B1 is not GREEN; no push, no PR.**

# Build report: W-14 s4 Part B, dispatch 1 (B0, B1)

## B0 (committed)
- Cargo.toml mr-codec rev -> 32dab049e8848c3a4491d651f3758d540012553e, S4-E6 comment plus "Pinned ... 32dab049 (PR 163)."; Cargo.lock via `cargo update -p mr-codec --precise`; [patch] miniscript rev ff4732e5 equals mr's Cargo.toml at 32dab049 (checked by eye on both lines; unchanged).
- PE-1 (two edits, 3 occurrences) and PE-2 applied to the spec; plan checker `--want-post-edits`: 98 units, 0 failures.
- FOLLOWUPS w14s4-bi-1..4 closed (GREEN A2/A3, mr 32dab049), bi-5 closed (GREEN B0).
- Mask-domain erratum left for the controller's fold, as told.

## STOP 1 (Important): B0 "build still passes" does not hold
`cargo build --locked --workspace --all-targets` fails after the bump:
`error[E0027]: pattern does not mention field accept_grown_cosigner` at
crates/refugium-view/tests/create_round.rs:4931 (test `create_request_fields_exhaustive`, whose
comment says "A new field fails to compile"). mr added `CreateRequest.accept_grown_cosigner`
(mr-codec app/request.rs:58) in the 89 commits between 93643997 and 32dab049. The plan says
"Tests that change: none". The fix (destructure the field and assert it equals the default, as
`accept_late_unlock` is) is a test edit the plan does not name, so I did not make it. Needs a ruling.
Lib and mr-gui build; only that one refugium-view test target fails. I ran B1 with `-p mr-gui`.

## B1 (committed: ae4c076 docs, 162da04 RED, f40af37 scaffold)
- ae4c076: mr-gui's two base rustdoc errors fixed; `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p mr-gui` (no feature): 0 errors.
- 162da04 RED: `sitting_build.rs` (sitting row `cfg(feature="sitting")`, online row `cfg(not(...))`, so each FILTER lists 1). RED command run as printed: `error: the package 'mr-gui' does not contain this feature: sitting`, exit 101. GREEN-only online row passes before the feature (1 passed).
- f40af37: `[features] sitting = []`; `build.rs` picks `ui/sitting.slint` on `CARGO_FEATURE_SITTING`; `ui/sitting.slint` (`export * from "app.slint";`, `SittingBridge.cores-pending`, an empty `SittingWindow`; names from the architect's Q2 addendum, not yet folded into the plan); `sitting/mod.rs` (cfg + deny) with `pub mod texts;` only, `pub mod sitting;` in `lib.rs`; `texts.rs` (25 consts for the gui/arch blocks plus T11, T12, X3, and `NOT_LETTERS` from the addendum; machine-checked against the spec with the gate's texts_check logic: 0 bad); `scripts/sitting-feature-check.sh` and `--self-test`; CI edits in `.github/workflows/ci.yml` (Linux job: nextest and clippy `-p mr-gui --features sitting`; policy job: both script runs). The `.github` edit must be named in the PR body.
- Check run: scratch `default = ["sitting"]`: `the graph has mr-gui feature "sitting"`, exit 1; real graph: `ok`, exit 0; self-test `ok`. Scratch edit reverted (diff shows only `sitting = []`).
- Also run: `cargo fmt --all --check` ok; `check-unwrap-deny.sh --static-only` ok; `clippy --locked -p mr-gui --features sitting --all-targets -D warnings` rc 0; `ci/code-docs-check.sh` ok; `ci/run-decision-test.sh` 80 passed.
- Not run: the full-workspace nextest (blocked by STOP 1), the planted `black_box` mutant for the online row, the gate's `build` mode, the Windows/macOS jobs.

## STOP 2 (Important): what makes the sitting binary hold S4-T2 and S4-T10 in B1
Row `w14s4_sitting_binary_has_sitting_texts` fails GREEN: `the sitting binary lacks S4-T2`. The build compiles; nothing reaches `texts::T2` or `mr_codec::app::root::TOSS_RULE`, and the linker drops them (the plan itself says an unreached text is dropped). The plan names no B1 code that reaches them: the Sitting branch of `run_ui_child` is B3, `screen::open` is B4, the plan's text for the row ("a `sitting = []` with no `build.rs` switch: the binary then holds no S4-T2") suggests T2 sits in `sitting.slint`, but then `texts.rs` and the slint literal would be two copies. Options for the ruling: (a) the minimal `SittingWindow` holds T2 as a Text and a B1 `sitting::run()` references `TOSS_RULE`; (b) B1 adds a `run()`/`open` that sets the heading from `texts::T2`, T10 from `TOSS_RULE`; (c) move the row to B4. I chose none.

## Notes
- PE-3 (architect report Q1) and the Names addendum (Q2) were left for the controller's fold, as told.
- Names I took from the Q2 addendum while unfolded: `SittingWindow`, `SittingBridge`, `cores-pending`, `NOT_LETTERS`.

Counts: 0 Critical, 2 Important, 0 Minor, 0 Nit.
