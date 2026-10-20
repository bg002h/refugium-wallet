wd-ci-skip-r2: 0C/2I/1M/2N

# Whole-diff adversarial review r2: refugium-wallet PR #33 (fix/ci-skip-redundant-runs, head 4391ba5)

Reviewer: Opus, medium. Read-only; scratch copies under
`/scratch/code/shibboleth/review-ci-skip/` (removed). Settled points (STOP 1
kept, STOPs 2-5 and fold STOPs 1-4 accepted, merge-script change out of
scope, no branch protection) were not re-derived. r1's M-1..M-5, N-1, N-2
are not re-raised.

## Answers

- **Q1 (green on an untested tree):** not on today's code under normal
  operation. One path remains: main rewound by a force-push while a PR is
  open (I-2). Separately, the test suite cannot catch a regression in the
  path classifier, which would produce false greens undetected (I-1).
- **Q2 (skips in the two targeted cases):** yes. Rows "docs-only
  synchronize", "docs-only push after the list's files, unlisted report",
  "push: merge, tree == parent 2" and "push: merge, PR brought main in"
  decide run=false, and each needs a passing run on the relied-on commit.

## r1 closure

- **C-1 closed.** `CODE_DOCS` holds `design/SPEC_ui_refugium_wallet.md`
  (read by `crates/refugium-view/tests/wizard_texts.rs`) and 10 more;
  `docs_path` excludes them; both workflows re-include them for push and
  pull_request; `bash ci/code-docs-check.sh` on 4391ba5:
  `code-docs check: ok (153 code files, 237 docs files, 11 listed as code)`.
  My own sweep (`read_dir`, `extension()`, `git ls-files`, `find .`,
  `flake.nix` fileset) found no other CI step reading docs; the only `*.md`
  outside `design/` is the root `README.md`, which no code names.
- **I-1 closed.** `push_main` requires `git merge-base --is-ancestor "$2"
  "$3"`; the revert row decides run=true.

## Machine checks run

- `bash ci/run-decision-test.sh` on 4391ba5: `run-decision tests: 73
  passed, 0 failed`, exit 0.
- Mutations of my own on scratch copies of `ci/` and the workflows:

| mutation | result |
| --- | --- |
| `push_main` without `require_passed_run` | caught (2 FAIL) |
| octopus allowed (`$# -ge 3`) | caught (1 FAIL) |
| `.md` re-checked before CODE_DOCS (`*.md` always docs) | caught (15 FAIL) |
| `docs_path` also treats `src/*`, `*.toml`, `build.rs` as docs | caught only by 3 incidental rows (output-injection, two check rows), none of the classification rows |
| `--no-renames` replaced by `-M` | **survived** (I-1) |
| `docs_path` also treats `*/design/*` and `*.MD` as docs | **survived** (I-1) |
| `docs_path` also treats `.github/*` as docs | **survived** (I-1) |
| `code-docs-check.sh` stops scanning `*.yml` | **survived** (M-1) |
| conclusion from last match | survived (r1 M-2, not re-raised) |

- Fail-open (check 1): every error path still decides run, as r1 found;
  the fold added none that do not (sourced-return guard runs nothing).
- Wiring (check 3): all five ci.yml jobs and g13's `g13` keep `needs:
  decide` and `if: ${{ !cancelled() && needs.decide.outputs.run != 'false'
  }}`; `decide` alone has `actions: read`. The new policy steps sit in the
  gated `policy` job (fold STOP 4, accepted).
- Injection (check 5): unchanged from r1; the fold adds no PR-controlled
  string to an output, shell or URL (CODE_DOCS is a constant; the check
  script prints file names to the log only).

## Important

### I-1. The path-classification rows cannot fail: a classifier regression that skips code passes the suite

- Location: `ci/run-decision-test.sh:118-135` (rows "one code file",
  "mixed (one commit, docs and code)", "mixed (docs commit then code
  commit)", "workflow file", "upper-case .MD is not *.md", "design/ not at
  the root", "rename out of code into design/"). Pre-existing (8e727b3,
  9291f56), not from the fold.
- Scenario: none of these rows' `before` commits (`$nr`, `$code`, `$mixed`,
  `$c3`, `$c4`, `$up`, `$nested`) has a `ran ... success` line, so when the
  classifier wrongly calls every path docs, `require_passed_run` still
  decides run=true ("has no successful ... run") and the row passes. In
  production `before` normally has a passing run, so the same regression
  gives a false green. Proven: replacing `--no-renames` with `-M` (a
  rename `src/main.rs` -> `design/main.rs` then lists only
  `design/main.rs`, checked with `git diff-tree`), or treating
  `.github/*`, `*/design/*` or `*.MD` as docs, leaves all 73 rows green.
  This is a test that cannot fail for the property it names.
- Fix: before each of these rows add `ran <before> success`, and assert
  the reason names the path (e.g. the row's `reason` must contain
  `touches <path>`), so the row fails if the decision came from the lookup.
  Re-run the four surviving mutations above; each must fail.

### I-2. (B) skips main's push after main was rewound by a force-push during the PR; that tree never ran

- Location: `ci/run-decision.sh` `push_main` (tree == parent 2, parent 1
  ancestor of parent 2, parent 2's newest pull_request run passed);
  build report STOP 4's corrected sentence "Main is still covered after
  the merge". The ancestor rule (r1 fold) narrowed I-1 but rests on main
  only moving forward. Pre-existing design, not introduced by the fold.
- Scenario: PR head P based on main A. Main gains X; P's run tests
  `refs/pull/N/merge` = A+X merged with P, passes. Main is force-pushed
  back to A (no branch protection, settled). The base change triggers no
  pull_request run. The PR is merged with a merge commit M: parent 1 = A is
  an ancestor of P, tree(M) == tree(P), P's run passed, so both CI and
  G-13 skip. Main is green on tree(P), which never ran (only P+X did). Not
  fail-closed, so the likelihood test cannot make it Minor; graded I, not
  C, by r1's precedent for I-1 (one unusual operator action required).
- Fix (coordinator's choice): (a) turn on "block force pushes" for main
  (repo setting; needs Brian's go) and state it as a precondition in
  `run-decision.sh`'s header and STOP 4; or (b) also require the covering
  run's base: read `pull_requests[0].base.sha` from the run object and
  require it to be an ancestor of parent 1 (then tested tree == parent 2's
  tree); verify on real Actions that this field records the base at run
  time before relying on it, and fail open if it is missing. Correct STOP
  4's sentence either way.

## Minor

- M-1: `ci/code-docs-check.sh` scanning of `*.yml`/`*.yaml` is untested:
  dropping `*.yml` from the scanned list leaves 73/73 green (from the fold,
  61a5883..d80c976); add a row where a non-workflow `.yml` names an
  unlisted docs file.

## Nit

- N-1: G-13's `SOURCE_DATE_EPOCH` is `self.lastModified` (commit time,
  `flake.nix:55`), so a skipped docs-only head or merge builds with a
  different epoch than the run that covered it; same sources, so no
  outcome change expected; note it in STOP 4 or the header.
- N-2: The fold reflowed the `decide` job comments in both workflows into
  one over-long line ("... whose run passed. Every other case, a manual
  run, and any doubt, run. A job"); rewrap (from the fold, d80c976).

## Fold accounting

Of r2's 0 C / 2 I / 1 M / 2 N, the r1 fold commits (61a5883..4391ba5,
authored on Opus, high) introduced M-1 and N-2. I-1 and I-2 and N-1
predate the fold (I-2 is the residue of r1 I-1's fix and of STOP 4's
corrected sentence, but the false green it describes was already present
at 4059eda).
