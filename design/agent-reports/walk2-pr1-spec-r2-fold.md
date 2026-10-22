# Walk-2 PR 1 spec, r2 fold record

Fold commit: fe3c7ca (spec: walk-2 PR 1 r2 fold (0 C / 2 I)). Transcriber: Sonnet, high.

- I-1: applied. U1 state text (§4.2.1 row U1) replaced with the reviewer's text; "Why U1 and U1a" gained the "Enable RPC server" cite after "(... L1558)"; FOLLOWUPS P-1 gained the without-`-server` clause. Build impact item 4 unchanged.
- I-2: applied. Header build impact item 8 and FOLLOWUPS `walk2-pr1-build-impact` line 8: test-row sentence replaced with the reviewer's text (the FOLLOWUPS line keeps its "(UI spec header, build impact item 8)" cite).
- Minors M-1 to M-4, Nits N-1 to N-3 and the ungraded design concern: filed in FOLLOWUPS under `walk2-pr1-spec-r2-deferred-minors`, status deferred-minor.
- STOP: none.

Gates (run on the fold):
- ui-spec-create-restore-cite-check.py: mr citations 53, misses 0; rpc misses 0
- wizard_texts: 9 tests run, 9 passed
- ci/code-docs-check.sh: ok (195 code files, 304 docs files, 11 listed as code)
- ci/run-decision-test.sh: 65 passed, 0 failed
- full workspace nextest: 552 tests run: 552 passed (1 slow), 9 skipped
