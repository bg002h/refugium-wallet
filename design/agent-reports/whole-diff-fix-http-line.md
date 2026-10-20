wd-fix-http-line: 0C/0I/0M/2N

# Whole-diff adversarial review: refugium-wallet PR #29 (fix/http-line-cap)

Head 090dbc3 (code head 56aa5f50), base origin/main 993ad270. Read-only; builds in a
scratch copy (git archive) under /scratch/code/shibboleth/review-http-line-target, since removed.

Question: does the diff close FOLLOWUPS `fix-http-cap-whole-diff-deferred-minors` M-1
completely and correctly, and could any of its tests pass when they should fail?

Verdict: yes, closed. No Critical, no Important.

## Mandatory checks

1. Every reply-path read is bounded. `read_reply` has three `read_line` sites (status,
   header, chunk-size); all three now go through `read_line` (`take(MAX_LINE)`). The other
   reads are `read_exactly` (take(n), n <= MAX_BODY checked first), the 2-byte chunk CRLF
   `read_exact`, and the no-length body `take(MAX_BODY + 1)`. Trailers after the last
   chunk are never read (2 bytes, then break; Connection: close). No other socket reader
   exists in `crates/refugium-node/src` (grep: only http.rs uses TcpStream; cookie.rs
   `lines()` is on a file string). The header count is unbounded, but each line's String is
   dropped per iteration, so memory stays bounded; an endless header stream is the same
   wait as a Core that never answers (no read timeout by design), not an OOM.
2. Boundary is exact. `take(MAX_LINE)` reads at most 65536 bytes; a line is accepted iff it
   ends with `\n` within those bytes, so the cap is 65536 bytes including the newline (CR
   counts toward it). A 65536-byte line with no newline is refused without reading more; a
   65537-byte line ending in CRLF has `\r` as byte 65536 and is refused. The `n >= MAX_LINE`
   test can only be equality (take bounds n); `line` is a fresh String at every call, so
   `ends_with` sees only this line. A short unterminated line at EOF is accepted as before.
3. Classes match the claim. Status over cap -> `NoReply` (as an unparsable status line).
   Header and chunk-size over cap -> `Failure::Http { status }`, the same `over_cap()` value
   an over-cap body gets. EOF and I/O error classes are unchanged (`read_line` maps errors
   to NoReply; chunk-size EOF still yields "" -> parse error -> NoReply).
4. RED 0915fb7 (constant only) fails 3/4 for the stated reason: each over-cap row panics
   at 10.00 s with "no result within 10s: the read did not stop at MAX_LINE";
   `reply_line_at_cap_minus_one_ok` passes. GREEN a6b0a1b9 passes 4/4, and the whole
   refugium-node suite passes 64/64. (Reviewer note: a first RED run in a shared
   CARGO_TARGET_DIR silently reused the GREEN binary because git-archive mtimes are old; the
   result above is from a separate target dir with sources touched, and shows
   `Compiling refugium-node ... /red/`.)
5. False PASS: five mutations on a scratch copy, all killed.
   | mutation | row that fails |
   | `n >= MAX_LINE` -> `n > MAX_LINE` (cap never fires) | status, header, chunk-size over-cap (10 s timeout) |
   | drop `!line.ends_with('\n') &&` (refuse exact-cap lines) | reply_line_at_cap_minus_one_ok |
   | chunk-size class -> NoReply | reply_chunk_size_line_over_cap |
   | `take(MAX_LINE + 1)` (off by one) | reply_header_line_over_cap (CRLF variant) |
   | header class -> `Http { status: 200 }` | reply_header_line_over_cap (503 leg) |
   The held-open server is what makes the rows able to fail: without the cap the client
   blocks on a newline that never comes and `recv_timeout` panics.
6. Valid replies unchanged: lines <= 65536 bytes take the same path with the same result;
   the at-cap row covers 65535 and 65536 bytes, and the existing transport rows pass.

## Minor / Nit

- N-1: `reply_line_at_cap_minus_one_ok` also covers a line of exactly MAX_LINE; the name
  says only "minus one".
- N-2: a 64 KiB cut inside a multi-byte UTF-8 character gives NoReply instead of
  `Http { status }` (the build report already notes this; fails closed, same class as any
  non-UTF-8 header line before the fix; covered by the out-of-scope class item).
