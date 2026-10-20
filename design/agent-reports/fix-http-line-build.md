fix-http-line-build: PR #29, 0 STOP

# Build: cap Core reply line length (FU fix-http-cap M-1)

- Branch `fix/http-line-cap`, base origin/main 993ad270, draft PR #29.
- Implementer: Opus, at Brian's 2026-10-20 YES on M-1 of
  `fix-http-cap-whole-diff-deferred-minors`.

## Commits

| sha | what |
|---|---|
| 0915fb7 | RED: `http::MAX_LINE` (64 KiB, the constant only, so the rows compile and fail on behaviour) and four rows |
| a6b0a1b9 | GREEN: `read_line` helper, `(&mut r).take(MAX_LINE).read_line(..)`, used for the status line, each header line and each chunk-size line |
| 56aa5f5 | FOLLOWUPS: M-1 closed with GREEN a6b0a1b9; N-1 left open |

## Classes (read from the code; no STOP)

- Status line over the cap: `Failure::NoReply`. Before the fix, the only class
  a malformed status line got (no second field, a non-u16 status) was
  `NoReply`, so this is unambiguous.
- Header line or chunk-size line over the cap: `Failure::Http { status }`,
  the class `over_cap()` gives an over-cap body.
- A line counts as over the cap when `take(MAX_LINE)` returns MAX_LINE bytes
  and the last one is not `\n`. A line of exactly MAX_LINE bytes ending in
  `\n` is accepted. N-1's classes (non-hex size, short body: NoReply) are
  unchanged.

## Rows (`crates/refugium-node/tests/transport.rs`)

The peer (`held_wire_server`) writes its bytes and then keeps the connection
open until the client closes it. The call runs on a thread, and the row fails
if no result arrives within `LINE_DEADLINE` (10 s). So "the read stops" is
asserted directly: an unbounded `read_line` waits for a newline that never
comes.

| row | case | RED reason (0915fb7) | GREEN |
|---|---|---|---|
| `reply_status_line_over_cap` | `HTTP/1.1 200 OK ` + `a` to MAX_LINE+1 bytes, no newline | "no result within 10s: the read did not stop at MAX_LINE" | `NoReply` |
| `reply_header_line_over_cap` | at 200 and 503: header `X-Pad: a…` of MAX_LINE+1 bytes, no newline; and MAX_LINE+1 bytes whose last byte is the CRLF's `\n` | same timeout | `Http { status }` |
| `reply_chunk_size_line_over_cap` | at 200 and 503: chunked, size line `0;a…` of MAX_LINE+1 bytes, no newline | same timeout | `Http { status }` |
| `reply_line_at_cap_minus_one_ok` | header line of MAX_LINE-1, and of MAX_LINE, bytes with CRLF, then a 40-byte reply | passes (a guard: unbounded code accepts it) | `Ok("7")` |

Two cases go past the brief's wording, and both were needed to kill mutants:
- The MAX_LINE-with-CRLF case in the at-cap row kills "no newline check".
- The MAX_LINE+1-ending-in-CRLF case in the header row kills
  `take(MAX_LINE + 1)`, which survived the no-newline rows. It was folded into
  the RED commit before GREEN was committed, and RED was run again.

## Mutations (each alone; `-E 'test(/reply_/)'`, 12 rows; baseline 12/12)

| mutation | killed by |
|---|---|
| `take(MAX_LINE + 1)` | `reply_header_line_over_cap` |
| `take(MAX_LINE - 1)` | `reply_status_line_over_cap`, `reply_header_line_over_cap` |
| no `ends_with('\n')` check | `reply_line_at_cap_minus_one_ok` |
| status-line class `Http { 200 }` | `reply_status_line_over_cap` |
| header class `NoReply` | `reply_header_line_over_cap` |
| chunk-size class `NoReply` | `reply_chunk_size_line_over_cap` |
| chunk-size line left unbounded | `reply_chunk_size_line_over_cap` |

## Gate (head 56aa5f50; captured once to a file, all RCs 0)

Every ci.yml job that runs on this machine, through `nix develop .#` (and
`.#xvfb`):
- ci-fetch
- `cargo fmt --all --check`
- nextest `--locked --workspace --all-targets`: **350 passed / 350 run, 4
  skipped**
- doctests: 0 tests, ok
- clippy `-D warnings`: native, `x86_64-pc-windows-gnu`, and test-regtest
  features
- `deny.sh --self-test`: advisories, bans and sources ok; self-test passed
- codec-check and its self-test
- check-unwrap-deny: static check, plus the planted unwrap failing
- xvfb-tests: 4/4
- regtest: Core 31.1 2/2 rows, Core 26.0 1/1 row
- both test-regtest graph checks

Not run locally:
- The windows job (native Windows host).
- g13.yml (G-13/G-8): it needs `/var/lib/refugium-g13-build`, which only an
  admin can create, and creating it is a sudo change that needs Brian's go.

## Observation (not a STOP, not fixed)

`read_line` checks UTF-8. Suppose a header line is over the cap and the
64 KiB cut falls inside a multi-byte UTF-8 character. The read then fails as
InvalidData, which gives `NoReply` rather than `Http { status }`. This is the
same class any non-UTF-8 header line already got before the fix, and it fails
closed. Reading with `read_until` into bytes would make the class
consistent. Logged here only; it is N-1's kind of class inconsistency.
