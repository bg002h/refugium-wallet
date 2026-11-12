# Build report: FIX xr send change refuge

Commits (branch fix/xr-send-change-refuge, from 6896f6b6):
- c02c40a fold of review r1 (M-a, M-b, M-c, N-a, N-b, N-c) and the new FOLLOWUPS entry `send-no-member-text-names-no-shape` into the FIX document. The N-b hunk (Outcome::NoMember doc) was added to the `fix-D-send` block. M-c's words were placed after "stops Send with that state" in the Addresses-disagree bullet, and N-a's after "A card with several seatings" (the report named only the bullet).
- RED commit: the three row/test blocks.
- GREEN commit: fix-D-send, spec S1 and S2, FOLLOWUPS edits.

Fold gate: `xr-send-change-fix-gate.sh all` RESULT: 0 failure(s); `self-test` printed `FAIL PSHAPE fast (broken row)` and `RESULT: 1 failure(s)` (expected).

RED (unchanged production code):
- RED-1: `2 tests run: 0 passed, 2 failed`; left `[A00c...ab]` vs right `[B00c...af]`; left `[GetBlockchainInfo, ValidateAddress, GetAddressInfo, DeriveAddresses]`.
- RED-2: `1 test run: 0 passed, 1 failed` (left bcrt1q3mry4gv6...esnfexp6, right bcrt1q6crat9cs...430qfsyctc).
- RED-3: `regtest: FAIL ( 4/17) ... regtest_send_change_stays_in_its_refuge`, `nextest exited 100`.

GREEN: RED-1 rows `2 tests run: 2 passed`; Core 31.1 `17 of 17 rows passed`.

Gate on the final head (logs in /scratch/cache/xr-send-change-build-logs/head/):
- fmt, doc tests, clippy (workspace, sitting, windows target, regtest features), release-graph, no-dep-enables, deny --self-test, codec-check (+self-test), sitting-feature-check (+self-test), unwrap-deny (+plant), run-decision-test, code-docs-check: all rc=0.
- nextest -j 8 workspace: `331 tests run: 331 passed (3 slow), 15 skipped`; mr-gui sitting: `1051 tests run: 1051 passed (6 slow), 16 skipped`.
- xvfb: `9 tests run: 9 passed`.
- regtest: Core 31.1 and Core 26.0 rc=0 (17 of 17, 3 of 3).
- No test timed out.
- Not run: the mutation gate (coordinator), the windows native job and the G-13 workflow (CI on the head), `deny.sh` against the advisory DB (CI runs only its self-test, which passed).

Tests changed outside section 6's list: none.
STOPs: none.

0 Critical / 0 Important / 0 Minor / 0 Nit
