**⚠** r2: 0C/2I/3M/2N

# Review r2: S5 slim plan (rw PR 76, head d8ec6d6), Opus-class reviewer

Run: `red G1` as printed (own scratch worktree, own target dir): builds, runs, prints `FAIL RED G1: expected '3 tests run: 0 passed, 3 failed'` (rows absent, expected). Gate script, checker, nextest flags (`-j` = `--test-threads` in 0.9.140), `grep -E '^\s+FAIL \['` read against the code. S0 applied by hand to a spec copy (E1..E6, E4 over three lines): checker `--want-post-edits` RESULT 0 failures, spec gate 0 failures (so gate `green` works after S0). `mnemonic` record, final-word, `--network` mainnet/signet/testnet/regtest run on a test phrase: ok; `main` is refused by mnemonic (the plan prints `mainnet`, correct). SIGNER constant equals the spec text.

## Closure of r1 I-1..I-6
All six closed as folded: I-1 RED reasons text present; I-2 `red-<id>-all.txt` command runs as printed; I-3 Copy legs name every button; I-4 wait/Not-before legs plus the separate mutant sentence (judgement join accepted: CASE has one lock flag, the leg kills it); I-5 preset leg present, coverage line 354 re-pointed, removed clause was correct to drop; I-6 `origin/main`.

## Critical
None.

## Important

### I-1 `s5_record_command` legs "mainnet / testnet / regtest card" have no source in the model (PLAN L302-303; spec S5-7, S5-12)
The Create flow knows only Signet: `create/run.rs:17` `NETWORK = Network::Signet`; `refugium_node::node::Network` has only `signet()` and a `test-regtest`-feature-gated `regtest()` (node.rs:37, 47), no mainnet or testnet; `seat_blocks(&self, node)` (mod.rs:2897) reads no network. The plan says only "a mainnet card (coin 0, `mainnet`)", "a testnet card and a regtest card". A Sonnet implementer cannot build those rows from the plan: no fixture exists for a non-signet card, the new item's signature is unnamed, and using the `Node` network makes the mainnet leg impossible (STOP, or an invented signature). Undecided point an implementer must choose.
Fix (design question, architect or controller to confirm; proposed text, add to `s5_record_command`): "The record command is built by a new pure item `record_command(seat: usize, letter: char, net: mr_codec::api::Network) -> String` (spelling `mainnet` for `Main`, else `signet`, `testnet`, `regtest`; coin 0 for `Main`, else 1); `seat_blocks` passes `run::NETWORK` (always Signet today). The row calls the item directly for Main, Signet, Testnet and Regtest; no `Node` or profile is involved." Also state in the plan that on a real card `<net>` is always `signet` today.

### I-2 `s5p_sorted_mint` expects "the addresses equal the S5-M01 values" and S5-M01 has none (PLAN L266-267)
Spec row S5-M01 (spec L362-374) asserts only `out template, in the stored numbering: wsh(sortedmulti(2,@0,@1,@2))` and `out~ refuge 0 "Joint" (shape 0, id`. No address is printed anywhere in S5. The implementer must invent expected addresses (undecided expected output). Also the existing helper `mr_run` (create_menu.rs:1926) returns only `(code, stderr)`; the template line is on stdout (the gate matches `out` against stdout).
Fix: replace "the addresses equal the S5-M01 values" with "exit 0 and the outcome's `stdout()` holds the line `template, in the stored numbering: wsh(sortedmulti(2,@0,@1,@2))` (row S5-M01's `out` line; read `o.stdout()`, since `mr_run` returns stderr only); the unsorted card's stdout holds `wsh(multi(2,@0,@1,@2))` (row S5-M02)". Verified: the spec gate prints `ok row S5-M01` and `ok row S5-M02b` for these rows.

## Minor
- M-1 (PLAN Phases) `red-<id>-all.txt` is written to the worktree root; nothing says to keep it out of the commit (`git add -A` would commit it). Fix: "write it outside the repo, e.g. under the build-out dir".
- M-2 (PLAN S1) "Letters and key fields still key on person and emergency-or-not" while `SeedId` (derived Eq/Hash) now carries a kind: the mechanism (hand-written equality, or keying Letters on a pair) is left to the implementer; a derived Eq silently drops a letter when the S1 path-based kind changes, which the "same pass count" proof may not exercise. Fails closed in the suite only if a test covers it.
- M-3 (PLAN Gates part 5 / red) the gate's `red` mode checks "0 passed, n failed" but not the failure reason (panic text), so "seen to fail only for the reason its entry gives" rests on the pasted output; the plan says so for planted mutants but not for RED reasons. Fix: add the panic line to the pasted RED proof.

## Nit

- N-1 Coldcard EDGE: web search confirms Edge 6.6.0X (Mk4) / 6.6.0QX (Q) and a 6.6.1X/6.6.1QX release (blog, Aug 2026); "Mk5" sharing the X build is not confirmed in the sources found; settled as Brian's exact text, not graded.



- N-2 Plan "Who builds it" still says "off `/tmp`" (r1 n1, already filed; not re-counted).

## Mandatory checks
2. Case table: spec cases for S5-2 (3 shapes, no-path, plane change), S5-3 (table rows, order, titles, identity incl. split/merge, request, 16/17 cap), S5-4 (refusal, help, defaults), S5-5, S5-6, S5-7 (4 networks), S5-8 (8 CASE lines, wait vs Not before), S5-9 (preset leg) are pinned by a named row; the only undecided expected output is I-2.
4. Rows that run a fixture with expected output: `s5p_sorted_mint` (api::create in-process), `s4_what_mint_makes`, `s4_two_role_kit_lines`, plus the gate's cmd/mr rows (`mnemonic`/`mr`, exit codes). Rows that pin text or model values only: all other s5_/s5p_ view rows; the two gui rows draw and press Copy but run no command.
5. External facts: BIP-39 24-word final word has 3 free bits and 8 candidates (mnemonic prints 8, run); dice rule of step M (1-4 two bits, 5 and 6 one bit) is uniform (induction checked); 128 words x 16 letters = 2048.

## Fold accounting
From fold 41047e1 (Sonnet implementer, medium): 0C/0I/0M/0N. From fold 7fd6497 (Haiku folder): 0C/0I/0M/0N new. From the plan author (Sonnet implementer, medium): 0C/2I/3M/2N.

0 / 2 / 3 / 2
