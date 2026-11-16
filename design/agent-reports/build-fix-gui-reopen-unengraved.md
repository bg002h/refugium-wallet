**⚠ STOP: gate row 16 codedocs rc=1 (pre-existing from b39542a); nothing pushed, no PR.**

# Build report: FIX gui reopen-unengraved (Claude Sonnet 5.5, claude-sonnet-5-5)

Worktree /scratch/cache/wt-rw-fix-reopen, branch fix/reopen-unengraved, base origin/main 02fa78a (main has not moved).

## Commits
- 442e9af test: RED rows for reopening a minted, unengraved Refugium (earlier build).
- b39542a fix: ask on open for a minted, unengraved Refugium (earlier build; it also added the design/FIX_... reference in create/replay.rs:1 that row 16 now flags).
- d0da4e7 text: the question's button reads "Continue at Plate plan" (earlier build, Brian 11-16).
- a73fd97 Report: Opus wording review (0C/2I/4M/1N).
- f1a5060 test: RED rows for the wording review (this fold).
- b2c702a text: reopen wording review (this fold): step-named Continue, T31, app name Refugium Wallet.

## RED / GREEN
- RED: logs/wording-red.txt. First a compile error (no `reopen_continue_label`); then with a throwaway stub (not committed) 3 failed: slp1_t14_no_create_draft, sl5_reopen_list_row (both legs, incl. BMO "Backup kits"), sl5_continue_other_card_refused.
- GREEN: logs/wording-green.txt: `112 tests run: 112 passed, 951 skipped` (filter sl5_/slp1_/mut_p5/texts_match). One GUI row (sl5_gui_reopen_question) needed its T30 fill to pass `step` ("Plate plan"); fixed in b2c702a.
- Spec gate (`FOLLOWUPS_FILE=design/FOLLOWUPS.md SL_BASE_REV=9565dc06 bash scripts/spec-saveload-gate.sh ...`): 0 failures. `cargo fmt --all --check` rc=0.

## What changed
- T30 now has `<step>`; the button label comes from `SaveSession::reopen_continue_label()` (rail title Continue opens: Plate plan preset, Backup kits BMO; only those two exist, `after_mint_step` is 5 or 6) via a new slint property `reopen-continue-label`.
- T31, T14, list kind as Brian settled. Spec, FIX and apply_spec_delta.py folded; FOLLOWUPS reopen-wording-m2 (rename FIX), m3, m4 (reopen build). M1 was folded (list kind).
- Other holder texts using "Refugium" as the app (NOT changed, reported): refugium-node reply.rs:67 "Refugium cannot reach Bitcoin Core", node.rs:177 "Refugium needs Core 26.0 or newer", job.rs:64-78 ("Refugium is connecting/minting/reading/finding/building"), create/menu/seeds.rs:83 "Refugium cannot see your seed". No .slint text uses it. Also the earlier review reports quote the old T14/T31 (history, untouched).

## Gate (logs/gate-summary.txt, final head b2c702a)
gate.sh already had the `cd` right and every ci.yml row (linux, policy, xvfb, regtest) plus the spec-gates line; nothing added. .github/workflows/g13.yml is workflow_dispatch only and is not in the gate. Windows left to CI.
rc=0: 1 fmt, 2 nextest-ws (1123 passed), 3 nextest-sitting (362 passed), 4 doc, 5 clippy-ws, 6 clippy-sitting, 7 clippy-win, 8 deny, 9 codec, 10 codec-st, 11 sitting, 12 sitting-st, 13 unwrap, 14 unwrap-plant, 15 decision, 17 xvfb, 18 w38, 19 regtest31, 20 regtest26, 21 clippy-regtest, 22 no-regtest-graph, 23 no-regtest-dep, 24 spec-gates.
**rc=1: 16 codedocs** (logs/g16-codedocs.txt):
```
FAIL design/FIX_gui_reopen_unengraved.md is named here, but ci/run-decision.sh's CODE_DOCS does not list it:
crates/refugium-view/src/create/replay.rs:1://! The Mint replay (design/FIX_gui_reopen_unengraved.md D2 and D3): what a finished
code-docs check: 1 failure(s)
```

## STOPs
1. codedocs fails: replay.rs:1 (from b39542a, not this fold) names the FIX file, which `ci/run-decision.sh` CODE_DOCS lacks. Two fixes: add the FIX to CODE_DOCS (a `ci/` edit, forbidden by the brief) or drop the path from the doc comment (a code-comment change the brief does not authorise). Undecided; need the coordinator's choice. Not pushed, no PR opened.

Counts: 0 Critical / 1 Important (codedocs STOP) / 0 Minor / 0 Nit
