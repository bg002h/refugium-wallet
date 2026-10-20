# fix-http-cap build report (FU `gui-d23-2-whole-diff-deferred-minors` M-1)

- Branch `fix/http-body-cap` off origin/main 6d39a039; worktree
  `/scratch/code/shibboleth/rw-fix-http-cap`. Draft PR #27, "fix: cap Core
  reply body size (FU gui-d23-2 M-1)".
- Commits: RED 9f019a9, GREEN 0f8e3e1 (fix, plus the FOLLOWUPS M-1 line
  marked closed), and this report.
- Files: `crates/refugium-node/src/http.rs`,
  `crates/refugium-node/tests/transport.rs`, `design/FOLLOWUPS.md`.

## Cap

`http::MAX_BODY = 64 * 1024 * 1024` (64 MiB). Where it came from: neither
`design/SPEC_ui_refugium_wallet.md` nor `design/IMPLEMENTATION_PLAN_mr_gui_v1.md`
names a reply-body size (I searched for MiB / size / cap / "not a JSON-RPC
reply"), and the code named none either. So it is the brief's default, which is
also the value whole-diff-gui-d23-2 M-1 suggested.

## Outcome

A refused reply returns `Failure::Http { status }` from `read_reply`.
`HttpCore::call` hands that back unchanged. `classify_body` already gives the
same value for "an HTTP reply whose body is not a JSON-RPC reply": Node error,
or U3 at HTTP 503, at a Connect, and R8 to R10 after one. No new state or text
was added. A body cut short (fewer bytes than declared) is still
`Failure::NoReply`, as before.

## Fix (read_reply)

- **Content-Length:** a length above the cap is refused before any read. A
  length too large for `usize` (`IntErrorKind::PosOverflow`) is treated as
  `usize::MAX`, so it is refused too. A value that is not a number is still
  ignored, as before.
- **Chunked:** `body.len().checked_add(n)` must stay at or below the cap, or
  the reply is refused before the chunk is read. A chunk size too large for
  `usize` is refused the same way. The `n + 2` buffer is gone: the chunk is
  read, then its CRLF into a 2-byte array.
- **No length (read to close):** reads at most `MAX_BODY + 1` bytes through
  `take`, and refuses the reply when more than `MAX_BODY` arrive.
- **Reading:** every body is read through `Take::read_to_end`, so memory grows
  only with the bytes that actually arrive, never from a header value.

## Tests (`tests/transport.rs`; a one-shot raw-wire server in the file)

Over-cap bodies are a valid JSON-RPC reply padded with trailing spaces. That
way an unfixed client accepts them as `Ok("7")`, which is the RED signal.

| Test | Case | RED on 9f019a9 |
|---|---|---|
| `reply_content_length_over_cap_refused` | CL = MAX+1, full body, HTTP 200 and 503 -> `Http{status}` | FAIL, left `Ok("7")` |
| `reply_content_length_huge_refused` | CL = u64::MAX and a length past u64 -> `Http{200}` | FAIL, "capacity overflow" (resize) |
| `reply_chunked_total_over_cap_refused` | chunks totalling MAX+1, HTTP 200 and 503 | FAIL, left `Ok("7")` |
| `reply_chunk_size_near_usize_max_refused` | chunk sizes ffff..ff, ..fe, ..fd, and 18 hex digits | FAIL, "attempt to add with overflow" at http.rs `n + 2` |
| `reply_body_without_length_over_cap_refused` | read to close, MAX+1 | FAIL, left `Ok("7")` |
| `reply_at_cap_accepted` | exactly MAX by CL, chunked and to-close -> `Ok("7")` | PASS (guard) |
| `reply_small_bodies_unchanged` | small CL, chunked and to-close replies; short body -> NoReply; text body at 503 -> Http; empty chunked -> Http | PASS (guard) |
| `reply_body_cap_is_64_mib` | constant pin | PASS |

RED log: `/scratch/code/shibboleth/fix-http-cap-red.log` (8 run, 3 passed,
5 failed).

## Gate (GREEN head 0f8e3e1, `/scratch/code/shibboleth/fix-http-cap-gate2.log`, captured once)

Every step ran inside `nix develop .#`, with CARGO_TARGET_DIR at
`/scratch/code/shibboleth/rw-fix-http-cap-target`, and every step exited 0:

- `cargo fmt --all --check`
- `cargo nextest run --locked --workspace --all-targets --no-fail-fast`:
  "280 tests run: 280 passed, 4 skipped". All 8 `reply_*` rows PASS.
- `cargo test --locked --workspace --doc`
- `cargo clippy --locked --workspace --all-targets -- -D warnings`
- the same clippy with `--target x86_64-pc-windows-gnu`
- the test-regtest clippy
- `bash scripts/deny.sh --self-test`
- `bash scripts/codec-check.sh`
- `bash scripts/codec-check.sh --self-test`
- `bash scripts/check-unwrap-deny.sh`

The first gate run (`fix-http-cap-gate.log`) failed clippy on one
collapsible `if` in the RED test helper. It was folded into a let-chain in the
GREEN commit, and the whole gate was then re-run (above).

Not run locally: xvfb, g13 and regtest. All three are covered by CI below.

## CI on 0f8e3e1

- CI run 39415314230: success. Jobs: linux; windows (x86_64-pc-windows-gnu);
  deny, codec check, unwrap deny; real windows (Xvfb); regtest (Core 31.1
  and 26.0).
- G-13 run 39415314289: success. Job: G-13 reproducibility + G-8
  (linux-portable, windows, linux-nix-native).
