# ci-speed-debuginfo-clippy

PR #96 (draft), head 5145e247b77016c8d04d1f18d3bcc48ce354778d, branch ci/speed-debuginfo-clippy. Edits .github/ci.yml only.
- Linux clippy step is the identical command, and the linux job has no event filter beyond the windows job's superset; removal is safe.
- Branch protection 404, rulesets []; no coordinator script names the job; only historical design/agent-reports mention it. Job renamed to "windows (nextest; x86_64-pc-windows-gnu)".
- Env set at workflow level (jobs merge it; nix develop keeps env).
- actionlint clean.
Run 42704387094 (workflow_dispatch) success. Also success: push 42704355942, pull_request 42704390797.
Jobs (start->end UTC): run decision 21:53:26-21:53:34; deny/codec/unwrap 21:53:36-21:59:16 (5m40); regtest 21:53:36-21:54:02 (26s); windows 21:53:36-22:02:14 (8m38); real windows Xvfb 21:54:56-21:57:15 (2m19); linux 21:54:04-21:59:19 (5m15).
Windows log: "Finished `test` profile [optimized] target(s) in 7m 02s" (second: 0.64s, doc/--target rerun); pre-job: "C: 116.9GB free, C:\ci\cargo-target-wallet 42.6GB; keeping" (target still the old 43 GB: warm incremental cache from pre-change builds, so the size effect shows on later runs). 919 tests passed, 6 skipped.
Note: dispatch run waited ~13 min pending behind the push run (same concurrency group).
0 Critical, 0 Important
