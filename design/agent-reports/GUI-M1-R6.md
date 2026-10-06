# GUI-M1-R6: re-check of the R5 fold (60bbe83..a19ec96, plus 57da532)

Counts: Critical 0, Important 0, Minor 2, Nit 2. Every R5 item is fixed; every new test fails without its fix.

Gates (run once each, logged in /home/claude/rl/): fmt rc 0; clippy workspace all-targets -D warnings rc 0; nextest 177 run, 177 passed, 4 skipped; check-unwrap-deny.sh rc 0 (self-test, planted, unplanted); Windows-gnu clippy via nix develop rc 0, 0 warnings. Targets deleted.

## Item verification
- M1 unwrap-deny second pass: fixed. flag-mid-line and flag-expr-attr are flagged; the nine earlier cases keep their verdict. Probed with the two awk programs on scratch files: pass 2 does not miss anything pass 1 reported (a line starting with the attribute is skipped only because pass 1 judged it; a one-line `#[inline] fn f(){ #[allow(..)] ..}` is still caught by pass 1).
- M2 select_preset/set_taproot: fixed. Mutation (old machine.rs, new tests): both repicking_* tests fail on the old source.
- M3 ask(): fixed for the tested case. the_stand_in_keys_its_furthest_rule_off_the_models_furthest fails on the old source.
- N1 g13.yml: still runs on every pull_request (no branch filter) and on push to main/master; ci/** pushes no longer start it (workflow_dispatch remains). No other file depends on G-13 running for ci/** pushes (grep of .github and design/*.md).
- N2 ci.yml comment: fine.
- 57da532 xvfb.rs: test-only, compiles under clippy on both targets. The mutex is not held across the context() call. The two failure texts distinguish nothing drawn from a window drawn before the message.

## Findings

### Minor 1: the M3 fix bakes a reach that goes stale (crates/refugium-view/src/wizard/machine.rs:429-440)
Scenario (probe, run against a19ec96 source; it fails): A9 leaves `reached` None, a plate is started. At step 1 the user makes a free pick (select_preset on the furthest step). `ask` hands A9 `reached: Some(Setup)`; the stand-in clones it into the changed draft, so `draft.reached` is now Some(Setup). `proceed()` advances `furthest` to step 3 but only `entered()` (step 9) rewrites `draft.reached`. Back to step 2, `request_edit`: `ask` sees Some(Setup), the stand-in's `step >= r` is true, and the edit is free with a started plate. M3's stated guarantee ("an earlier-step edit is never free") does not hold. The old source failed the same probe, so this is a partial fix, not a regression; it only bites an A9 that does not maintain `reached` (the stand-in/fixtures; the review's own premise).
Fix: build the basis whenever `draft.reached` is None or below `self.furthest`: `reached: Some(draft.reached.map_or(self.furthest, |r| r.max(self.furthest)))`; add the probe as a test (clean_draft, started plate, free pick, proceed twice, go_to PeopleRoles, request_edit expects Pending::Edit).

### Minor 2: unwrap-deny misses a multi-line allow that starts mid-line (scripts/check-unwrap-deny.sh:84-101)
`fn f() { g(); #[allow(` followed by `clippy::unwrap_used)] let x = 1; }` is reported by neither pass (pass 1 reads only attributes that begin a line; pass 2 is per line). rustfmt does not reflow macro bodies, so it is reachable there. Low likelihood; fix by letting pass 2 join the next line when a `#[` mid-line has unbalanced brackets, or document the gap in the header comment.

### Nit 1: pass 2 false positives (scripts/check-unwrap-deny.sh:94-99)
A string literal, a trailing `// ... #[allow(clippy::unwrap_used)]` comment, or a `/* */` block comment containing the attribute text is flagged (probed). Not present in the tree (gate passes); the failure is loud and the fix is a reword, so acceptable. Could skip lines whose match falls after `//`.

### Nit 2: pending-pick edge worth a doc line (machine.rs:554-575)
A pending taproot pick refuses select_preset with Pending (and vice versa); the user must cancel first. Tested and deliberate; no stale pending or dropped plate-cost confirmation found: re-picking the pending value keeps it, a third value replaces it with a fresh A9 answer, the committed value clears it, set_level/go_to/abandon stay refused while pending. Only a UI note that the preset control is disabled while a taproot confirmation waits.
