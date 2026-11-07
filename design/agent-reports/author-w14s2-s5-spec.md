# Author report: W-14 stage 2 S5 spec (design/SPEC_w14s2_s5_seeds.md)

Branch spec/w14s2-s5, base origin/main b2f44ff. Spec commit 90a67ce. Architect report
(coordinator agent-reports/s5-architect.md) folded; no `[ARCHITECT Q-x]` placeholder left.

## What each section decides
- S5-0: delta file over S4-7/S4-8; scope is the Build my own step 4 only; pins mr 0.1.0-alpha.1 (93643997) and mnemonic 0.106.0; signet test seeds.
- S5-1: step 4's four parts in Q1 order, with headings and intro text.
- S5-2: the always-shown explanation: three paragraphs, a line per refuge by shape (one key / sorted / key order matters with the @i list), and the architect's grown-seeds-later line.
- S5-3: one seed per role (Q14, Q-C): seat-to-seed table by path type, seed order, titles, role values listing each role's own letter (row S5-M04), MAX_SEEDS 16.
- S5-4: defaults unchanged (from A; row S5-M05 shows mr mints an independent letter-A seed); a shared letter stays REFUSED (Q-D overrides Q11) with the clearer reason text; new help text; Q6 deferred to the grown-seed stage.
- S5-5: seed block: title, letter pills and help, the 128-word disclosure with 7-bit numbers and the 7-flip text; no source choice, no parent warning (Q-A).
- S5-6: the printed commands per seed (cat > file, mnemonic final-word, cat >> file, wc -w), secrets in files, never argv.
- S5-7: the record command per seat (mnemonic convert | awk, prints the key-field form; exit 1 on a bad checksum), the Coldcard EDGE line, no BitBox02 text (Q-B).
- S5-8: sorted = one path, Multisig, 2 <= n <= 15, no lock; 16 keys stay multi (Q-B).
- S5-9 to S5-15: Mint, mr/cmd rows, errata, tests, build impact, STOPs, gate coverage.

## Gate output
- First run (before the fold): rc=1, "FAIL 21 [ARCHITECT Q-x] placeholders left".
- Final: rc=0, "cites 23, W 10, U 5, mr rows 6, gui-cmds 5, cmd rows 8, failures 0".
- --self-test: 10 plants (cite, W, U, test name, mr output, mr exit, cmd output, cmd text, unused command, placeholder) all caught.
- ci/code-docs-check.sh ok; ci/run-decision-test.sh 79 passed.

## Rulings against spec text (errata, §S5-11)
- E1 Q12: SPEC_ui L4301, L4929 (GUI machine is the offline computer).
- E2 Q11 changed by architect Q-D: refusal stays (S4 L555); its text is clearer.
- E3 sort: S4-8 fragment row L610.
- E4 Q14: S4 L533, L150, L646; W-14 note L2347 "per person their seeds".
- E5 Q8a: U3 dropped.
- E6 Q2: S4 L546 letter help.
- E7 Q5 changed by architect Q-A: independent seeds only; U5/W47/W48/W57 deferred.

## Architect fold notes
- Q-C point 4 (one person's two seeds on one path can spend alone) cannot arise in this entry: a person is ticked at most once per path and each path type takes one of their seeds, so the spec adds no explanation line for it (stated in §S5-3).
- The architect left the seed order and titles open; the spec follows S4-8's role order (Creator/Co-signer, then Heir) and drafts the titles "<row title>'s Co-signer seed" / "<row title>'s Heir seed".
- A Co-signer-and-Heir person with only one seed lists it in each role value, as today (S4-M15's form); derived from the architect's "a person with one seat-holding role keeps one seed".

## STOPs (PROVISIONAL text carried)
- STOP-1: "the GUI shows the final word" is met by printing the `mnemonic final-word` command and the 3-flip pick (rec. a).
- STOP-3: scope is the Build my own step 4 only; presets unchanged (confirm).
- STOP-4: the Coldcard EDGE line shows on every seat, since the GUI does not know a seat's signer (rec. a).
- STOP-5: the explanation is always shown, not behind a disclosure (rec.).
- STOP-2 is closed by architect Q-D.

## Placeholders left
None.

## Not covered
- Screen wording, layout and roles; whether rules are wise; sorted address equality (not re-run); the 16-key multi rule (no row); any hardware signer; seat derivation code; the new tests; the manual pages.
- The coordinator scripts catalog row for scripts/s5-spec-gate.sh is not added (other repo); rw scripts/README.md has its row. The S4 gate has no catalog row either.
- The staging file, the walk ledger and the fact-check are on other branches; their folds are FOLLOWUPS s5-spec-architect-folds.

Counts: Critical 0, Important 0, Minor 3 (FOLLOWUPS s5-spec-secret-hardening, s5-spec-letter-a, s5-spec-architect-folds), Nit 0; STOPs 4.
