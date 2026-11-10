# Review: rw#96 CI speed-up (head 4ebdb83, base 311fbeda), one round

Scope: `git diff 311fbeda...HEAD` is 2 files (ci.yml, one agent report). The two-dot diff against local 311fbeda shows
unrelated saveload files only because the branch forked at 57f8425; not part of the PR.

## (a) Checks kept
- Dropped step: `cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings` (windows job).
- Linux job ci.yml:253 runs the identical command line (same flags, same -D warnings), toolchain 1.92.0 (rust-toolchain.toml via flake).
- Job `if`: linux = `!cancelled() && run != 'false'` (ci.yml:222); windows = that AND an event filter (ci.yml:263). Windows `if` is a strict subset,
  so every event the dropped step ran on also runs the linux clippy. No lost event.
- Residual difference (Minor, not a lost check): native clippy ran with a Windows host; build scripts/proc macros are linted on the Linux host now.
  No build.rs in the repo uses cfg!(windows)/cfg!(target_os) (grep), so nothing host-specific is skipped. Target code (cfg(windows)) is linted by --target.
- No other step removed; nextest and doctest steps on windows kept.

## (b) Debuginfo
- CARGO_PROFILE_{TEST,DEV}_DEBUG=0 sets only `debug`. Cargo.toml [profile.test]/[profile.dev] set only opt-level=2; debug_assertions and
  overflow-checks default on for dev/test and are separate keys, untouched. Release profile unaffected (debug=false already).
- Workflow-level env reaches `nix develop -c` (inherits env). No CARGO_PROFILE/RUST_BACKTRACE elsewhere in flake, scripts, ci, crates.
- Effect is wider than the windows job: xvfb and regtest jobs also get it (intended per the comment).

## Job-name dependence
- grep of repo and coordinator scripts for "windows (nextest": only historical agent reports under design/agent-reports (prose, not read by tooling).
  scripts/test-build-gate.sh matches only the linux job name text in a comment. Branch protection 404 / no rulesets, so no required-check name breaks.

## Findings
- Minor: ci.yml:315 still installs `--component clippy` on the windows job, now unused (harmless; remove or leave for dispatch convenience).
- Nit: the comment at ci.yml:340 and the header comment (ci.yml:27-30 area) could say the native-host clippy is gone deliberately; already adequately stated.

0 Critical, 0 Important. No check lost or weakened.

0 / 0 / 1 / 1
