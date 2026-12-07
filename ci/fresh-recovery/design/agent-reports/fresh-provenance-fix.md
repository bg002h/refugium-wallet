# Verification of engraving build provenance

**Pass.** The revised `prepare.sh`, SHA-256 `91565ad13025ca789ba0156b07813e95a6050ab7827d60426a9b88b9a56988db`, resolves the host revision and its firmware gitlink, checks the checked-out firmware revision, then compiles archived copies of both exact commits. The Rust CLI, Go preview sidecar, and firmware GUI package all build from those copies. The explicitly named test overlay remains the intended extra firmware test input.

I ran the actual script against disposable local clones and checked the following outcomes.

| Input | Observed |
| --- | --- |
| Modified tracked host Cargo manifest | Exit 2 with the uncommitted-input diagnosis before compilation. |
| New untracked firmware GUI Go file | Exit 2 with the same diagnosis before compilation. |
| Git-ignored host build.rs, ignored preview Go source, and ignored firmware GUI Go source | Both worktrees reported clean. A test compiler placed at the first build handoff found none of the three files in the actual snapshots and found the expected host and firmware manifests/source. It wrote a receipt and deliberately returned 74. |

This verifies the working-tree and ignored-source issue reported in the engraving review. The integrating agent owns the full clean build and end-to-end drill. The disposable negative tests made no changes to either product repository.
