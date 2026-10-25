# Combined #57 spec r1 fold (1 I / 2 M / 2 N, plus P-28 ratified)

Folder: Opus, medium, 2026-10-25. Brief `coordinator/briefs/combined-spec-r1-fold.md`.
Report folded: `design/agent-reports/combined-spec-r1.md` (40da0c8). Fold commit 4ac5476 on
`spec/warnings-above-fold`. No STOP.

| Finding | Fold |
| --- | --- |
| I-1 | Build impact (D24-E35) item 8: the report's replacement text; the pin is "the merge commit of mnemonic-refugium PR #108 on master" (no sha), resolved with `gh pr view 108 -R bg002h/mnemonic-refugium --json mergeCommit`, checked with `git merge-base --is-ancestor`; the build STOPs if #108 is unmerged. FOLLOWUPS `d24-e35-build-impact` item 8: "re-vendors" replaced as the report says. |
| M-1 | §4.1.1 "The note under a tip warning": "(not mr's test-chain line, which names no flag)" after "the `warning: ` lines of mr's tip check". |
| M-2 | D24-E31 item 6: the wired rows press `Tab`, `Tab`, `shift+Tab`, `Tab`, read the focused stop after each with 3f9f9a6's `focused(&app)` (`s1`..`s4`), keep the `resync_record()` read after shift+Tab, and assert `assert_ne!(s1, s2, ...)`, `assert_eq!(s3, s1, "a real Shift+Tab moves the focused stop backward one stop")`, `assert_eq!(s4, s2, "the Tab after Shift+Tab moves the focused stop forward one stop")`; they also fail a report giving Shift up before Tab. FOLLOWUPS item 6 says so. `spec-d24-e31-check.py` requires that text and the helper in 3f9f9a6. |
| N-1 | Item 6: "when neither is given it exits 1". |
| N-2 | Item 6: `--test-threads 1` dropped; the parenthesis now says `--no-capture` already runs one test at a time (e31 check requires no `--test-threads` in item 6). |
| P-28 | Ratified (Brian 2026-10-25, "One note under last tip warning in each block"): spec header (P-25 to P-27 provisional; P-28 ratified), part (c) and §4.1.1; FOLLOWUPS P-28 line and the entry's status line in P-1/P-3's form. `spec-d24-e35-check.py` expects P-28 ratified and P-25 to P-27 owed-to-brian. |

Checks (one capture): e35 127 ok rc=0; e31 119 ok "PASS: 0 failed"; walk2-pr3 139 ok rc=0
(all with `--followups design/FOLLOWUPS.md`); `ci/code-docs-check.sh` ok; `ci/run-decision-test.sh`
75 passed, 0 failed; refugium-view `create_round` + `wizard_texts` 109 passed.

Note for the builder: the wired rows assume the first screen has at least two focus stops
(the start screen's three buttons); the assertions do not name the screen.
