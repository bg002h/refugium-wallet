# Walk-2 PR 3 spec, r2 fold record

- Author: Opus, high (autonomy grant, Brian 2026-10-21). Brief: coordinator
  `briefs/walk2-pr3-spec-r2-fold.md`. Report folded: `design/agent-reports/walk2-pr3-spec-r2.md`
  (9ae739a, unedited). Fold commit: 1ae7757. Per Brian 2026-10-22 there is no r3; the plan
  review is this fold's first reader.

## Per finding

- I-1: folded with the report's fix text, after re-running its fact at mr 922027fe (the
  `--heir-card heir1=executor:helper1` mint: `kit heir1 (heir):` / `ms1 plates: seed P` /
  `mk1 plates: none` / `card: none (… executor helper1)`, one plate). §8.3 "What step 5 shows"
  item 2: the title's count "<n> plates", or "1 plate" when <n> is 1; the count line "<n>
  plates: " ("1 plate: " when <n> is 1), with the example "1 plate: seed plate P" (an
  executor-mode heir's kit); the not-selectable list now reads "its title and the plate count
  beside it, role line, tag, no-card line, tiles and count line". Build impact 12 added (spec
  header list and FOLLOWUPS `walk2-pr3-build-impact`, owed-to-build).
- M-1, M-2, M-3, M-4: not folded (RULES); filed in FOLLOWUPS `walk2-pr3-spec-r2-deferred-minors`
  (deferred-minor).
- N-1: not folded (RULES); same entry.
- Design concern (ungraded): r2 raised none; the entry says so.

## New PROVISIONAL items

None. The fix text left no point open.

## Machine checks (run on 1ae7757's tree)

- `python3 scripts/spec-walk2-pr3-check.py --followups design/FOLLOWUPS.md` (mr `0.1.0-dev
  (922027fe)` on PATH, = Cargo.lock's mr-codec rev): exit 0, 139 ok, 0 FAIL. New checks: each
  owner-heir run's kit cards built from mr's kit lines by the spec's count-line rule (example
  creator "3 plates: the card; seed plate B; key plate for Heir", heir1 "3 plates: the card;
  seed plate P; key plate for Owner", executor-mode heir1 "1 plate: seed plate P"), each quoted
  in the spec; the singular, the widened not-selectable list and build impact 12 in the spec;
  the old list gone; with `--followups`, build impact 12 and the r2 deferred-minors entry
  (M-1 to M-4, N-1, the ungraded line). Without the flag: 137 ok and a "not run" line.
- RED: pre-fold spec and FOLLOWUPS (`SPEC=<old> … --followups <old>`): exit 1, 8 FAIL. A
  plural-only `plates()` mutant: exit 1, 2 FAIL ("1 plates: seed plate P" vs "1 plate: …").
- `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0, rpc misses: 0.
- `bash ci/code-docs-check.sh`: ok (206 code files, 344 docs files, 18 listed as code).
- `bash ci/run-decision-test.sh`: 72 passed, 0 failed.
- `cargo nextest run --locked --workspace --all-targets --no-fail-fast`: 641 run, 641 passed,
  9 skipped.

## Note for the plan reviewer

The follow-ups file is read only through `--followups <path>`, never named in the script:
listing it in `ci/run-decision.sh`'s CODE_DOCS (tried, reverted) makes FOLLOWUPS-only commits
run full CI and breaks 6 run-decision tests that use it as the docs-only fixture.

## Not covered

Layout, focus order, rendering and the build (no code changes); the leads' English; the
count line's seat names on the 2of3 runs (the script maps seat names only for owner-heir).
