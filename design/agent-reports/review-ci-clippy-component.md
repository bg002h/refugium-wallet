# Review: PR #99 drop `--component clippy` from windows job (head 95a80a2)

Question: does the windows job, or anything reachable from it, still need the clippy component?

Answer: no. Removal does not break or weaken any check.

Evidence (all run against the worktree):
- `grep -rni clippy .github scripts`: ci.yml hits are only the linux job (comment 218-220, name 220, runs at 252 native and 253 windows-gnu, both under `nix develop`, which gets clippy from rust-toolchain.toml components). Script hits: check-unwrap-deny*.sh (invoked only in the `policy` job at ci ~351-352, through nix), plan-w14s4-gate.sh and plan-w14s2-s6-gate.sh (manual local gates, not referenced by any workflow), and scripts/README.md. None are in the windows job.
- Windows job (ci.yml:255-341) steps: rustup install, MinGW script (scripts/ci-windows-mingw.sh, no cargo/clippy), rust-cache, nextest install, scripts/ci-fetch.sh (`cargo fetch --locked` only), `cargo nextest run`, `cargo test --doc`. None invoke clippy or `cargo clippy`.
- workflow_dispatch input is `runners` only (ci.yml:139-140); no input selects clippy in windows. g13.yml has no clippy reference.
- RUSTUP_TOOLCHAIN (ci.yml:266) overrides rust-toolchain.toml in that job, so its `components = ["rustfmt","clippy"]` is not what the windows install provides; the job installs on its own, and nothing needs clippy.
- Coverage not weakened: linux job `if` (`run != 'false'`, ci.yml:221) is a superset of windows' conditions (windows additionally gates on event/draft/branch), so the windows-gnu clippy at 253 runs on every event windows runs on. The comment at 340-341 says this accurately.

FOLLOWUPS cites: ci.yml:253 = windows-gnu clippy in linux job (verified). ci.yml:340 = "No clippy here" comment (verified). ci.yml:315 = the changed rustup line (verified). Diff is 2 files: ci.yml (1 line), design/FOLLOWUPS.md (+14).

Minor: nothing blocking. (The FOLLOWUPS `Status: closed` entries are self-referential to this PR; fine for a direct-fix track.)

0 findings from the previous round's fix commit (this commit is the fix for rw#96's Minor; I did not see its author model/effort).

0 C / 0 I / 0 M / 0 N
