**⚠ STOP at step 3: plan gate `green` RED on merged head 111581a: `doc ratchet refugium-view: 68 errors, base 66` (2 new errors from main's save/load P1). Nothing pushed, no FOLLOWUPS commit, no CI run.**

Step 1 (fold) DONE: commit 121c5d0, exact Q1 + Q2 texts (gate PATH guard, MR_REPO cargo shim; create/mod.rs doc comment `<path>` in backticks; DOC_BASE_refugium_view stays 66). bash -n OK.

Step 2 DONE: merge-master.sh origin/main merged 57f8425c, no conflict, head 111581a (local). Its build-gate mutation step was KILLED on coordinator instruction (uninformative: every mutant is in cfg(feature="sitting") code that gate compiles out; coordinator FOLLOWUP build-gate-sitting-feature-blind). Its other build-gate steps were not read to completion; the plan gate is the verdict.

Step 3: `nix develop .# -c env MR=/scratch/cache/b7-mr-target/debug/mr (mr 0.1.0-alpha.1 5d283357) MR_BUILD_REV=5d283357 MR_REPO=/scratch/cache/w14s4-mr RW_BUILD=/scratch/cache/w14s4-build-fold OUT=/scratch/cache/b7b-out CARGO_TARGET_DIR=/scratch/cache/b7b-rw-target (new) scripts/plan-w14s4-gate.sh green` (wrapper /scratch/cache/b7b-run.sh; output /scratch/cache/b7b-green.txt). 59 PASS, 1 FAIL. fontconfig/B4/B5/rw-nextest rows now PASS; rw-code-docs PASS; mr-code-docs PASS.
Only FAIL: `doc ratchet refugium-view: 68 errors, base 66`. Cause (checked in /scratch/cache/b7b-doc.txt): the two extra errors are in crates/refugium-view/src/saveload/mod.rs:5 and :7, "`format` is both a module and a macro" / "`file` ..." (ambiguous intra-doc links; rustdoc suggests `mod@format`, `mod@file`). saveload/ is new in main's save/load P1 (absent at 3ee60e6), so not Part B's. Same shape as Q2 but a different file.

Question (undecided, so STOP): same as Q2 ruling, (a) change those two doc links to `mod@format` / `mod@file` in main's saveload/mod.rs and keep base 66, or (b) raise DOC_BASE_refugium_view to 68 (needs plan edits)? Q2's ruling favours (a) by analogy, but it was not given for this file and (a) edits main's code.

Not run: separate clippy/nextest +/- sitting, sitting-feature-check.sh and --self-test (green mode includes some; see b7b-green.txt), FOLLOWUPS closing commit, push, CI.

Counts: 1 Critical (STOP: ratchet 68>66), 0 Important, 0 Minor

---- UPDATE after coordinator ruling (supersedes the STOP above) ----
Doc fix committed (saveload/mod.rs lines 5,7 -> `(mod@format)`, `(mod@file)`), head e2d89ee; doc ratchet rerun: 66 errors = base 66.
Step 3 rest (nix devShell, /scratch/cache/b7b-rw-target, /scratch/cache/b7b-rest.txt): fmt ok; clippy -D warnings ok without and with sitting; nextest 937 passed/16 skipped, with sitting 961 passed/16 skipped; sitting-feature-check.sh ok, --self-test ok.
FOLLOWUPS closing commit: w14s4-bi-8 and w14s4-plan-r3-i1-code-docs -> "closed (GREEN B7 e2d89ee)". Head 333fcdf, pushed to build/w14s4-sitting (3ee60e6..333fcdf).
CI: workflow_dispatch run 42662058762: all success (run decision; windows nextest/clippy; deny/codec/unwrap deny; regtest; real windows Xvfb; linux). Policy job: not in the dispatch run's job list. PR-event run 42662071572 still in progress at report time: linux job pending, all others pass or skipped (windows skipped).
Mutation step of merge-master killed on coordinator instruction (sitting code compiled out; build-gate-sitting-feature-blind).
Counts: 0 Critical, 0 Important, 0 Minor
