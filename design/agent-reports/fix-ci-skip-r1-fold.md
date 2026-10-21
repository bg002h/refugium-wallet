# fix/ci-skip-redundant-runs: review r1 fold (C-1, I-1)

Brief: `fold-ci-skip-r1` (coordinator scratchpad). Review:
`design/agent-reports/whole-diff-fix-ci-skip.md` (5baf278, 1 C / 1 I / 5 M /
2 N). This fold covers C-1 and I-1 only. M-1 to M-5, N-1 and N-2 are not
folded (RULES). PR #33, branch `fix/ci-skip-redundant-runs`. CI was not
waited on.

Commits: 61a5883 RED, d80c976 GREEN (scripts, workflows, policy step),
3899b47 (build report STOP 4 corrected), then this report.

## STOPs (undecided points; the fail-open choice is implemented unless stated)

1. **The list holds every docs file a code file names, including comment
   citations.** I followed the brief's rule as written: the check scans all
   tracked code files and flags every name, comments included. As a result,
   11 files count as code. One is read by a test that CI runs. The plan and
   the cite-check script are read only by `scripts/plan-*.py` and
   `scripts/plan-gate-d23.sh`, which CI does not run. Eight agent reports are
   only cited in comments. Cost: a push that changes only the plan
   (`design/IMPLEMENTATION_PLAN_mr_gui_v1.md`) now runs full CI and G-13. On
   2026-10-19 the plan changed in 8 commits, most of which also changed the
   UI spec, which has to run anyway. Narrowing the scan (to files CI runs,
   or with comments excluded) would drop 10 of the 11. That is the
   coordinator's choice. Not done.
2. **paths-ignore: I chose `paths` with negations (the brief's first
   option), not dropping the filter.** Dropping it would make every
   docs-only PR run fully when it opens, and would also run fully for a
   docs-only direct push to main. Both workflows now use, for push and for
   pull_request:
   `'**'`, `'.*'`, `'.*/**'`, `'**/.*'`, `'**/.*/**'`, `'!design/**'`,
   `'!**/*.md'`, then each CODE_DOCS file again. GitHub documents `!` for
   `paths` (and says to use `paths` with `!` to combine include and
   exclude). It does not document `!` for `paths-ignore`.
   Not yet verified on real Actions:
   - that `'**'` matches dot-segments. The four dot patterns are there in
     case it does not.
   - that a later positive pattern re-includes a path an earlier `!`
     excluded (GitHub's documented order rule says it does).
   If either is wrong, the effect is a missed run for a docs-only change to
   a listed file, the same hole as before this fold. It never skips code.
3. **The check misses some names (not implemented).** The check works on
   text, so it cannot see:
   - a path built at run time from pieces, none of which is the file name;
   - an unquoted directory name in a `.rs`, `.nix`, `.slint`, `.toml` or
     `.yml` file;
   - a name of a docs file that does not exist yet.

   The third case causes a missed run only when a test passes while the
   file it reads is missing, and a later docs-only push then adds that file.
   The fail-open fix would be to flag names that resolve to no tracked file.
   I did not implement it. It needs list entries that are not repo paths: the
   other repository's `design/SPEC_mr_codec_api.md`, the pattern
   `gui-d23-4-stop-<n>.md`, and temporary `$S/plan-*.md`. The coordinator
   decides.
4. **M-4 still applies to the new check.** The check runs in the `policy`
   job, which the decide job gates. A docs-only push cannot change a code
   file, so it cannot add a new name. A push that changes code always runs,
   so it runs the check. M-4 itself is not folded.

## C-1: docs files that code reads count as code

- **Search.** I searched every tracked `.rs/.sh/.py/.nix/.slint/.toml/.yml`
  file outside the three `ci/` decision files for `include_str!`,
  `CARGO_MANIFEST_DIR`, `fs::read*`, `read_dir`, and names under `design/`
  or ending in `.md`. Results:
  - A test reads one docs file. `crates/refugium-view/tests/wizard_texts.rs:11`
    reads `design/SPEC_ui_refugium_wallet.md`.
  - The other `read_dir` and `fs::read` calls read `ui/fonts`,
    `tests/goldens`, temporary directories and `crates/*/src`. None of them
    reads docs.
  - The Nix source fileset (`flake.nix:43-50`) contains no docs.
  - No `.slint` file uses `design/assets`.
  - The scripts CI runs read no docs.
- **`ci/run-decision.sh`.**
  - It gains a `CODE_DOCS` array of 11 exact paths, each with its reason.
  - `docs_path` excludes the listed files, so a synchronize that touches one
    of them runs.
  - When the script is sourced, it returns before its main code. The check
    sources it to read the list.
- **`ci/code-docs-check.sh` (new; the `policy` job runs it after the
  run-decision test).** It fails when:
  1. a scanned file names an unlisted docs file, by its full path or by its
     file name alone;
  2. a scanned file names a docs directory in quotes, or names one bare in a
     `.sh` or `.py` file;
  3. a scanned file outside `.github/` globs `*.md` or `design/…*`;
  4. a workflow's path filters do not re-include each CODE_DOCS file exactly
     once for push and once for pull_request.

  It scans every non-docs code file, plus any listed docs file that has a
  code extension, because a listed file counts as code.
- **Workflows.** `ci.yml` and `g13.yml` have the new path filters (STOP 2).
  The header and decide-job comments are updated. The `policy` job gains the
  step "No code reads a docs file the run decision skips".

## I-1: a push skip needs parent 1 to be an ancestor of parent 2

After the tree check, `push_main` now adds:

```
git merge-base --is-ancestor "$2" "$3" 2>/dev/null ||
  decide_run "first parent $2 is not an ancestor of second parent $3 (main moved during the PR)"
```

The tree check stays first, so the existing "main moved (tree != parent 2)"
row still exercises it. In the build report, I replaced STOP 4's false
sentence with the ancestor rule and marked it as a correction (3899b47).

## Test output

The RED run (61a5883) of `bash ci/run-decision-test.sh` gave 47 passed, 16
failed:
- the 2 C-1 rows and the I-1 row (each decided run=false);
- the 11 check rows (exit 127, script missing);
- 2 setup guards (no path filter list in the workflows yet).

GREEN (d80c976): `run-decision tests: 73 passed, 0 failed`. The new rows,
with SHAs elided:

```
ok   docs-only push touching a file a test reads (C-1): run=true (commit <sha> touches design/SPEC_ui_refugium_wallet.md)
ok   docs-only push, a report and a file a test reads (C-1): run=true (commit <sha> touches design/SPEC_ui_refugium_wallet.md)
ok   docs-only push touching CODE_DOCS <each of the 11 files>: run=true (commit <sha> touches <that file>)   [11 rows]
ok   docs-only push after the list's files, unlisted report: run=false (all 1 commit(s) in <sha>..<sha> touch only docs (design/** or **/*.md, none listed as code), and before's run passed)
ok   push: merge, tree == parent 2, main added and reverted a change (I-1): run=true (first parent <sha> is not an ancestor of second parent <sha> (main moved during the PR))
ok   push: merge, PR brought main in (parent 1 an ancestor of parent 2): run=false (merge <sha> has the tree of its second parent <sha>, which holds its first parent, and whose run passed)
ok   check: a code file names only a listed docs file: exit 0
ok   check: a .py names an unlisted design/ file by path: exit 1
ok   check: a .rs names an unlisted .md by its basename only: exit 1
ok   check: a .sh names a docs directory: exit 1
ok   check: a .rs globs a docs directory: exit 1
ok   check: a .sh globs *.md: exit 1
ok   check: a listed design/ script names an unlisted docs file: exit 1
ok   check: an unlisted design/ script is not scanned: exit 0
ok   check: g13.yml's path filter drops a listed file: exit 1
ok   check: ci.yml's path filter re-includes an unlisted file: exit 1
ok   check: the real workflows again: exit 0
```

Each check row asserts both the exit status and the message that its rule
prints.

On the real tree, `bash ci/code-docs-check.sh` prints: `code-docs check: ok
(153 code files, 236 docs files, 11 listed as code)`.

Before I wrote the list, the check failed on the real tree with exactly the
10 unlisted files plus both workflows, which matches the grep above.

Mutations: each was run on a scratch copy of `ci/` and the workflows, and
every one made the suite fail:

| mutation | FAIL rows |
| --- | --- |
| `docs_path` ignores CODE_DOCS | 22 |
| `is_code_doc` always false | 22 |
| ancestor check removed | 1 |
| ancestor check arguments swapped | 3 |
| check rule 1 (names) removed | 3 |
| check rule 1 by full path only (no file-name match) | 1 |
| check rule 2 (directories) removed | 1 |
| check rule 3 (globs) removed | 2 |
| check rule 4 (workflow lists) removed | 3 |
| check treats listed docs as docs (not scanned) | 9 |
| check exits 0 on failure | 17 |

At first, the full-path-only mutation survived, because the file-name row
used a file at the repo root. I moved that fixture to
`docs/guide/GUIDE.md` before the GREEN commit, and the mutation is now
caught.

## actionlint

`actionlint .github/workflows/ci.yml .github/workflows/g13.yml`
(actionlint 1.7.12) printed nothing and exited 0 on d80c976. `shellcheck`
is not installed, so neither actionlint's shellcheck pass nor a shellcheck
pass on the scripts ran. Both scripts pass `bash -n`.
