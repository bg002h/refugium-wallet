**⚠ STOP at step 2: plan gate `green` is RED on the merged head (doc ratchet). Nothing committed beyond the merge, nothing pushed, no CI run.**

Deviation (coordinator message): `git switch -c b7/w14s4-sitting 3ee60e6` in /scratch/cache/w14s4-build-fold (branch name was held by /scratch/cache/w14s4-build, untouched). Push would be `HEAD:build/w14s4-sitting`.

Step 1: merge-master.sh origin/main: merged cabc794e into b7/w14s4-sitting, no conflicts, head 62f3fd6 (local only, not pushed). Its build-gate: toolchain, fmt, clippy, nextest (839 passed, 15 skipped), doc PASS; mutation line "caught 2, MISSED 140" printed PASS by the script (diff is mostly main's code vs origin/main; not examined further).

Step 2: `plan-w14s4-gate.sh green` (env: MR=/scratch/cache/b7-mr-target/debug/mr built from /scratch/cache/w14s4-mr 5d283357, MR_BUILD_REV=5d283357, MR_REPO=/scratch/cache/w14s4-mr, RW_BUILD=fold, inside `nix develop .# -c`; output /scratch/cache/b7-green.txt, step files /scratch/cache/b7-gate-out). RESULT FAIL. `rw-code-docs` PASS, mr-code-docs PASS. FAILs:
1. REAL RED: `doc ratchet refugium-view: 67 errors, base 66`. DOC_BASE_refugium_view=66 in scripts/plan-w14s4-gate.sh line 46. The extra unclosed-HTML-tag rustdoc error comes in with main's refugium-view changes (src/create/mod.rs etc.), not Part B. Fix is a choice: raise the base to 67, or edit the offending doc comment in main's code. Undecided, so I stopped. Question: which?
2. ENVIRONMENT (not merge fallout): rw-nextest, rw-nextest-sitting, and "FILTER B4/B5 sitting_screen lists 0 of 9 / 0 of 2" (and green B4/B5 "not N passed") fail because test binaries under `nix develop .#` cannot load libfontconfig.so.1 (RUNPATH lacks the nix fontconfig). Reproduced directly with `nix develop .# -c cargo nextest run ...`. Same command passes outside nix: host `cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8` = 839 passed, 15 skipped (/scratch/cache/b7-nextest-host.txt). The B4/B5 sitting rows were not shown passing under the gate; they likely share cause 2 but I did not confirm.

Not run (stopped): separate clippy +/- sitting, nextest +/- sitting reruns, sitting-feature-check.sh and --self-test (green mode includes policy steps; see b7-green.txt for their PASS/FAIL), FOLLOWUPS closing commit, push, CI.

Counts: 1 Critical (STOP: doc ratchet 67>66), 1 Important (nix devShell fontconfig runtime), 0 Minor
