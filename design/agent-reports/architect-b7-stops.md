**⚠ 2 Important (I-1 gate PATH under nix: fold; I-2 coordinator build-gate has no sitting feature: follow-up, does not block rw#94)**
architect b7-stops: 3 answered; 0 prior rulings changed

Head b7b4988 (worktree /scratch/cache/w14s4-build-fold). All runs below were in `git archive` copies under
/scratch/cache/arch-b7stops/ (orig = b7b4988 unmodified; head = b7b4988 + the two fixes below), each with a
NEW CARGO_TARGET_DIR. Driver: /scratch/cache/arch-b7stops/run.sh.

## Q1. fontconfig: guard the PATH line on IN_NIX_SHELL, and keep rustup for MR_REPO cargo (I-1, fold)

Answer: yes, one cause. Fix scripts/plan-w14s4-gate.sh as below, then rerun `green` inside
`nix develop .# -c env ...` with a fresh CARGO_TARGET_DIR. Do not reuse /scratch/cache/b7-rw-target: its
test binaries were linked by rustup's rust-lld, and cargo reuses them inside nix (papercuts.md:110).

Why: line 30 puts `$HOME/.cargo/bin` first even inside the devShell, so rw's tests get linked without the
Nix ld-wrapper RUNPATH (Settled). CI runs plain `nix develop .# -c cargo nextest ...` (ci.yml:244,246).
Sibling gates already guard the line: plan-saveload-gate.sh:28, plan-preset-gate.sh:26,
s4-close-fix-gate.sh:36, plan-w14s2-s6-gate.sh:27, all `[ -n "${IN_NIX_SHELL:-}" ] || export PATH=...`.
A bare guard is not enough here. This gate also runs cargo in MR_REPO (lines 115, 184, 207, 209, 231,
249-252), and mr pins 1.85.0 (/scratch/cache/w14s4-mr rust-toolchain.toml; its CI is
dtolnay/rust-toolchain@1.85.0). With only the guard, mr would build with the flake's 1.92.0, and code
needing a newer Rust than mr's MSRV 1.85 would pass falsely. So cargo in MR_REPO goes through a shim that
puts rustup first. Outside nix, behaviour does not change (rustup first everywhere, as RULES.md says).

B4/B5 share the cause (checked, not assumed). /scratch/cache/b7-gate-out/green-B4-sitting_screen-sitting.out
says `sitting_screen-b04a66fbb56df454: error while loading shared libraries: libfontconfig.so.1`. The
"lists 0 of 9" row comes from `listed`, whose `2>/dev/null` (gate line 115) hides that same
creating-test-list failure. With the fix, B4/B5 list 9 of 9 and 2 of 2 (below).

Fix (file scripts/plan-w14s4-gate.sh):
- old (line 30): `export PATH="$HOME/.cargo/bin:$PATH"`
  new (3 lines):
  ```
  # Run build, red and green inside `nix develop .# -c` as CI does: there the flake's toolchain stays first
  # (its linker wrapper puts fontconfig on the test binaries' RUNPATH); outside the devShell rustup is first.
  [ -n "${IN_NIX_SHELL:-}" ] || export PATH="$HOME/.cargo/bin:$PATH"
  ```
- After the line `MR_REPO=${MR_REPO:-/scratch/code/shibboleth/mnemonic-refugium}` insert:
  ```
  # cargo in MR_REPO is always rustup's (mr's rust-toolchain.toml, 1.85.0, as mr's CI), in the devShell too
  cargo() { if [ "$(pwd -P)" = "$(cd "$MR_REPO" 2>/dev/null && pwd -P)" ]; then PATH="$HOME/.cargo/bin:$PATH" command cargo "$@"; else command cargo "$@"; fi; }
  ```
  Every cargo call in the script runs as `(cd "$dir" && cargo ...)` or through `step` (`"$@"` in a
  subshell), so the function covers all of them. The nested scripts that call cargo (w14s4-spec-gate.sh,
  sitting-feature-check.sh, codec-check.sh, check-unwrap-deny.sh) are rw's and run in rw. mr's
  trace-*.py and code-docs-check.sh call no cargo (checked with grep).

Run (inside nix develop, fresh targets; files in /scratch/cache/arch-b7stops/):
- RED, orig, `build` mode (build-orig.txt): `FAIL build: FILTER B4 sitting_screen (sitting) lists 0 of 9`,
  `FAIL ... B5 ... lists 0 of 2`, `FAIL doc ratchet refugium-view: 67 errors, base 66`, `RESULT FAIL (build)`.
- GREEN, head, `build` mode (build-head.txt): `lists 9 of 9`, `lists 2 of 2`, B1-B3 as before,
  `PASS doc ratchet refugium-view: 66 errors, base 66`, mr-gui 0/0, refugium-node 2/2, `RESULT PASS (build)`.
- Head, `nix develop .# -c cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`:
  `839 tests run: 839 passed (1 slow), 15 skipped`; `-p mr-gui --features sitting`: `281 tests run: 281
  passed (1 slow), 15 skipped`; no fontconfig line in either. sitting_screen's RUNPATH now has Nix store paths.
- Shim probe (probe.sh) inside nix: rw `cargo` = /nix/store/...rust-minimal-1.92.0/bin/cargo; MR_REPO
  `cargo --version` = `cargo 1.85.0`, rustc 1.85.0. On the host: rw = ~/.cargo/bin (1.92.0), mr = 1.85.0.
- Not run by me: the full `green` mode (the mr steps under the shim beyond the probe). The fold's own `green`
  run is that proof.
Fold needed: yes (I-1). The fold also adds the catalog/INDEX row only if the gate script has one
(the script header is unchanged).

## Q2. Doc ratchet: fix the doc comment and keep base 66 (M-1, fold)

Answer: fix the comment. Do not raise the base.

Why: the 67th error is crates/refugium-view/src/create/mod.rs:4060
`/// "Saved to <path>." on card \`card\`, after its own save.` (rustdoc: unclosed HTML tag `path`). `git blame`
puts it in f4e34ff "GREEN G6: the per-kit Save (S6-6)", which is main code. f4e34ff is an ancestor of 3ee60e6,
so the error predates Part B's branch, and B7's "3ee60e6..cabc794e" attribution is wrong. Measured with the
gate's own count (`RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p refugium-view`, error lines
minus could-not-document/aborting): a7fbb7e 66 (the plan's baseline, PLAN_w14s4.md:131), merge-base 32812fe
67, 3ee60e6 67, b7b4988 67, b7b4988 + fix 66. The error-location diff from a7fbb7e to 32812fe is exactly one
extra `path` error in create/mod.rs. Fixing the comment keeps the plan's printed numbers true (PLAN_w14s4.md:131,
:236, gate line 46) and fixes a real rendering defect: rustdoc drops `<path>` from the rendered text. Raising
the base would bless a new error and need plan edits. No checker or test pins this comment (grepped crates,
scripts, ci, design: the other "Saved to <path>." hits are a const string, a test comment and docs).
Fix: crates/refugium-view/src/create/mod.rs line 4060 (anchor `pub fn kit_saved_to`, the line above it):
- old: `    /// "Saved to <path>." on card `card`, after its own save.`
- new: `    /// "Saved to `<path>`." on card `card`, after its own save.`
Line 4114's matching error is in the a7fbb7e baseline (w14s4-rw-doc-baseline). Leave it.
Run: see Q1 (RED 67 on orig, GREEN 66 on head). Grade: Minor, fixed inline. B7 called it Critical, but it
is a doc-render defect that the ratchet caught correctly, not a wrong result.

## Q3. merge-master mutation "PASS, caught 2, MISSED 140": by contract, not a false PASS; uninformative here (I-2, follow-up)

Answer: on its own contract, build-gate's mutation step is a "run completed" verdict. It can fail: rc != 0,
ABORTED, NOT A CLEAN VERDICT, or an empty summary all FAIL (build-gate.sh:20-22, 181-185;
mutation-gate.sh:78-79 "survivors are reported, not fatal"). So it is not a gate that cannot fail, and it
does not block rw#94. B7's explanation is wrong, though. mutation-gate covers "functions in crates/*/src
changed between merge-base(<base-rev>, HEAD) and HEAD" (mutation-gate.sh:57). After the merge that is
cabc794e..62f3fd6, which is Part B's own diff, not main's code. All 140 survivors are in
crates/mr-gui/src/sitting/ (screen 46, dir 42, files 29, root 21, mod 2; mutants.out/missed.txt under
/scratch/cache/build-gate/w14s4-build-fold-62f3fd63/mutation). sitting/mod.rs:3 is
`#![cfg(feature = "sitting")]`, and build-gate.sh:180 passes no features to mutation-gate (`margs=("$wt" "$base")`).
So every sitting mutant is compiled out and cannot be killed by construction: 199 min spent with no
information. Part B's real mutation verdict is the harden runs with `--features sitting`
(harden-w14s4-partB-survivors report, Gates 1 and 2). That verdict stands, because no merge conflict touched
sitting code.

The same gap reaches the rest of the merge gate. build-gate.conf [refugium-wallet] (lines 39-42) has no
sitting nextest or clippy. merge-master.sh:24-25 says a clean textual merge that breaks the build "is what
the gate is for", yet for a sitting-only break that gate cannot fail. For rw#94, B7's step 2 (plan gate
green + sitting clippy/nextest) is the sitting verdict, so nothing false reaches this PR. Grade: Important
against coordinator tooling (a gate that cannot fail for the branch's own code). It is filed, not folded
into rw#94.
Follow-up to file (coordinator FOLLOWUPS, owner: tooling; build-gate needs a RED proof, so I give no
untested script text): (a) add to build-gate.conf [refugium-wallet]
`extra = nextest-sitting | cargo nextest run --locked -p mr-gui --features sitting --all-targets --no-fail-fast`
and `extra = clippy-sitting | cargo clippy --locked -p mr-gui --features sitting --all-targets -- -D warnings`;
(b) a conf key forwarding feature args to mutation-gate.sh (it already forwards --features to its
baseline, mutation-gate.sh:264-265), set to `--features sitting` for refugium-wallet. Also, a summary where
every survivor is in a cfg-gated module should say so, not show a bare MISSED count.

## Nits (recorded)
- N-1 b7-w14s4-partB.md line 8: "main's refugium-view changes ... 3ee60e6..cabc794e" is wrong (see Q2).
- N-2 b7-w14s4-partB.md line 6: "diff is mostly main's code vs origin/main" is wrong (see Q3).

## Fold order
1. Apply the Q2 doc fix and the Q1 gate fix (two commits or one; rw-code-docs still passes, since the gate
   names no new docs file).
2. Rerun B7 step 2 inside `nix develop .# -c env PLAN=... SPEC=... COV=... FOLLOWUPS=... MR=... MR_BUILD_REV=...
   MR_REPO=... CARGO_TARGET_DIR=<new dir>` once to a file, then continue B7 steps 3 and 4.

Essential files
- /scratch/cache/w14s4-build-fold/scripts/plan-w14s4-gate.sh:27-46, 98-117
- /scratch/cache/w14s4-build-fold/crates/refugium-view/src/create/mod.rs:4058-4062
- /scratch/cache/w14s4-build-fold/.github/workflows/ci.yml:236-250
- /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/build-gate.sh:20-22, 176-186
- /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/build-gate.conf:38-42
- /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/mutation-gate.sh:57, 78-79, 260-266
- /scratch/cache/arch-b7stops/build-orig.txt, build-head.txt

Counts: 0 Critical, 2 Important, 1 Minor, 2 Nit
