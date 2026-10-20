# GUI lane D23: slim-plan trial metrics

One row per phase, appended at each phase close (plan
`design/IMPLEMENTATION_PLAN_mr_gui_v1.md`, "D23 measurement points"), to set
this trial beside the mr-codec API build (mnemonic-refugium PR 104). Review
columns are filled when the phase's whole-diff review closes.

| Phase | Commits (RED / GREEN / fold) | RED rows (planned / written / added) | STOPs (id, silent or contradictory, ruling) | Undecided points found later | Review (rounds to 0 C / 0 I; C/I/M/N per round; from previous fold) | Gate failures before first green, by job | Size (`git diff --stat`) | Tests added | Time (branch to merge) |
|---|---|---|---|---|---|---|---|---|---|
| D23-0 | 1 / 1 / 0 | 7 / 7 / 0 | 0 | pending review | pending | none (one fmt miss fixed before the RED commit) | 5 files, +319 / -6 | 7 | branch 2026-10-19 20:37 -0700; GREEN 20:47; merge pending |
| D23-1 | 1 / 1 / 0 | 17 / 17 / 1 | 0 | pending review | pending | rows 1 (my extraction of the printed command mis-quoted it; as printed it passed), policy unwrap-deny 1 (run before GREEN was committed: planted copy takes tracked files only); no test or lint failure | 16 files, +1469 / -3 | 18 | branch 2026-10-19 22:04 -0700; GREEN 22:19; CI green 22:42; merge pending |
| D23-2 | 1 / 2 / 0 (plus 1 re-bless, 2 CI) | 52 / 52 / 1 | 3: stop-1 silent (Port text not a port), stop-2 contradictory (no reply after check 2: U2 or Node error), stop-3 silent (text forms of the HTTP status, code and message; check 9's join; a result missing a field); rulings pending | pending review | pending | nextest 1 (pre-gate run: a test-harness platform init, and the two start goldens before their re-bless), regtest 2 (local: `-bind` with `-listen=0`; CI run 39385801074: colour codes in nextest's Summary line) | 59 files, +6481 / -180 (6 golden PNGs) | 53 (+2 unit) | branch 2026-10-19 23:30 -0700; GREEN 00:13; CI green 00:33, G-13 01:03 (2026-10-20); merge pending |
