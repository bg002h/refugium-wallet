wd-http-cap: 0C/0I/1M/1N

# Whole-diff review: refugium-wallet PR #27 "fix: cap Core reply body size (FU gui-d23-2 M-1)"

- Branch `fix/http-body-cap`, head 388c4122, base origin/main 6d39a039.
- Reviewer: independent whole-diff reviewer (Opus), read-only on the worktree.
- Settled facts not re-derived: CI green on 0f8e3e1, local gate 280/280. The cap
  value (64 MiB) is not a finding.

## Answer to the one question

Yes. Every allocation and every arithmetic step in `read_reply` driven by a header
value is now bounded or checked. Replies under the cap behave as before. Each
refusal reaches `Failure::Http { status }`, which `classify_body` already gives
for "an HTTP reply whose body is not a JSON-RPC reply". So the outcome is Node
error at a Connect (U3 at HTTP 503) and R8 to R10 after one, as the spec says.
All nine mutations below were killed, so none of the new tests can pass when it
should fail.

## Check 1: header-driven allocation and arithmetic

- **Content-Length:** `parse::<usize>` maps `PosOverflow` to `usize::MAX`, then
  `n > MAX_BODY` refuses before any read. `read_exactly` reads through
  `Take::read_to_end`, which grows with the bytes that arrive, never with `n`.
  Its `u64::try_from(n)` cannot fail on 64-bit, and fails closed (NoReply)
  anywhere else.
- **Chunked:** an overflowing size is refused. `body.len().checked_add(n)`,
  bounded by `MAX_BODY`, runs before each chunk is read. The `n + 2` buffer is
  gone, and the CRLF goes into `[0; 2]`. No unchecked addition is left.
- **Read to close:** `take(MAX_BODY + 1)`, then `len > MAX_BODY` refuses. The
  `checked_add` on `u64` cannot fail. Peak capacity is at most about 2 x
  `MAX_BODY`, from `Vec` doubling, which is bounded.
- **Under the cap, behaviour is unchanged:**
  - A short body is still NoReply, because `got != n`.
  - `Take` stops at its limit without waiting for EOF.
  - A 0-size chunk still consumes its 2-byte CRLF, and the CRLF is still not
    validated, as before.
  - A Content-Length that is not a number is still ignored. The only change
    there is a value past usize, which before fell through to read-to-close.

## Check 2: chunk size that overflows, NoReply before, Failure::Http now

Before this PR, a size past usize was NoReply, and a 16-digit `ffff…` panicked
on `n + 2`. The status line has already arrived at that point, so this is "an
HTTP reply whose body is not a JSON-RPC reply" (spec §Node checks: Node error at
a Connect; U3 at 503 under check 2 and R4; R8 to R10 after a Connect). It is not
"closes before a reply" (U2). The new state is the spec's state, so this is not a
finding. A chunk size that is not hex, and a body cut short, stay NoReply, which
is unchanged (see N-1).

## Check 3: false PASS (mutations run on a scratch copy, `git archive 388c4122`)

Each mutation was applied alone, then
`cargo nextest run --locked -p refugium-node -E 'test(/reply_/)'` was run
(24 tests). The unmutated baseline was 24/24 PASS.

| Mutation | Killed by |
|---|---|
| M1 read-to-close limit `MAX_BODY` (not +1; silent truncation) | `reply_body_without_length_over_cap_refused` |
| M2 chunk total `<= MAX_BODY + 1` | `reply_chunked_total_over_cap_refused` |
| M3 Content-Length `PosOverflow` -> `None` | `reply_content_length_huge_refused` |
| M4 chunk `PosOverflow` -> `NoReply` | `reply_chunk_size_near_usize_max_refused` |
| M5 chunk CRLF not read | `reply_at_cap_accepted`, `reply_chunked_total_over_cap_refused`, `reply_small_bodies_unchanged` |
| M6 Content-Length cap `n > MAX_BODY + 1` | `reply_content_length_over_cap_refused` |
| M7 refusal status fixed at 200 | `reply_content_length_over_cap_refused`, `reply_chunked_total_over_cap_refused` (503 rows) |
| M8 read-to-close post-check `>=` | `reply_at_cap_accepted` |
| M9 `read_exactly` accepts a short read | `reply_small_bodies_unchanged` |

The over-cap bodies are a valid JSON-RPC reply padded with spaces. An unfixed
client, or one that truncates silently, therefore returns `Ok("7")`, not an
error, so the oracle cannot pass by accident. `reply_chunk_size_near_usize_max_refused`
with the cap check removed goes to NoReply, not Http, so it is discriminating
too (M2 and M4 cover both arms).

## Check 4: files

`git diff --stat 6d39a039 388c4122` lists only `crates/refugium-node/src/http.rs`,
`crates/refugium-node/tests/transport.rs`, `design/FOLLOWUPS.md` and
`design/agent-reports/fix-http-cap-build.md`. The FOLLOWUPS edit touches only
M-1's text, which is now closed, and its owning-phase line. No other open
deferred-minor text changed, so there is nothing to re-grade.

## Critical

None.

## Important

None.

## Minor

- M-1 `http.rs` `read_reply`: the status-line, header-line and chunk-size-line
  `read_line` calls are still unbounded. A peer that sends a line with no newline
  grows the `String` until OOM. This is bytes-driven, not header-value-driven,
  so it is outside FU M-1's text. Under the likelihood test it is Minor for the
  reasons M-1 gave: it fails closed by abort, and it needs a non-Core process on
  the 127.0.0.1 port. A fix would be `(&mut r).take(LIMIT).read_line` per line.

## Nit

- N-1 A chunk size that is not hex, or a body cut short, after a status line stays
  NoReply (U2), while an overflowing size is now Http. This was the behaviour
  before the PR, but the classes are now inconsistent.
