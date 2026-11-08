**⚠ Decisions needed (not in spec or plan; chosen fail-closed, please rule):** see Open points.
# Build report: save/load v0 phase 1, group P1a

Branch build/saveload-p1, PR #86 (draft), base 2862afe.

## Log
- RED commit pushed: 25 rows run, all fail (gate output in the commit message).


## GREEN
- Head 0727422e66d39f16f3fb0169c3716397950b8302, pushed to PR #86 (draft).
- `green-group P1a`: `ok GREEN P1a-save_file: 25 pass`, `ok checker --after P1a`, `RESULT: 0 failure(s)`.
- fmt, clippy -D warnings (host) and `ci/code-docs-check.sh` pass. Local Windows-target clippy could not run (no mingw gcc); CI did it.
- Crates (deny.sh passed first): argon2 0.5.3, chacha20poly1305 0.10.1, getrandom 0.3.4, unicode-normalization 0.1.25, zeroize 1.9.0.
- FOLLOWUPS: saveload-plan-r3-i2 closed; saveload-crates P1a part noted (zxcvbn still owed to phase 7, so status stays open).
- CI run 42455783546 (workflow_dispatch): all jobs success, including "windows (nextest, clippy; x86_64-pc-windows-gnu)" and "real windows (Xvfb)".

## Open points (my choices, no spec text)
1. `save` with an item id not in the body returns `Changed` and closes the file.
2. `create`: an existence-check error other than NotFound returns `CreateError::Write`.
3. KDF failure maps to `CreateError::Write` / `OpenError::Read`.
4. `sync_dir` errors are ignored (precedent: scan record, best effort).
5. Wrong-size file gets T13 with no KDF (m5); 25-byte layout check folded into `slp1_body_parse_outcomes` (m15); 8 GiB sparse on Unix only (m6).

Counts: 0 Critical, 0 Important (4 open points above), 25/25 rows green.
