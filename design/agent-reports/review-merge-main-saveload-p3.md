# Review of merge ddb76275 (origin/main c2f63210 into P3 ef91cf2)

Reviewer: Sonnet. Not a re-review (no prior round). Read-only except this file.

## Method (all machine-run)
- `git show --remerge-diff ddb76275`, every hunk checked against merge-main-saveload-p3.md items 1-13.
- Test names: every `#[test]` fn in mr-gui/tests/save_load_behaviour.rs (32) and refugium-view/tests/save_file.rs (114): merged set == union of ef91cf2 and c2f6321 sets, no duplicate name. `cargo nextest list --locked --workspace` on ddb76275 (own target dir) lists 989 tests, matching the gate.
- Lines each parent added relative to the merge-base f9019619, multiset-compared with the merge, for all 8 conflicted files plus Cargo.lock: nothing missing from the merge, except (a) the model.rs `texts` import line (replaced by the union, expected) and (b) main's `self.last_error = Some(in_the_way(..))` line in `SaveError::TmpInTheWay`, which sits in the function P3 rewrote (merge has P3's `in_the_way(&path)` arm at model.rs:768; the CreateError arm at :362 is present). Not a loss.
- Lines in the merge present in neither parent: only the merged `texts` import (`T8C ... T22, T25, T26, T27, T28, fill`, complete and sorted) and the SL-18 item 2 sentence (coordinator-given).
- Cargo.toml: chrono (with its two comments) and zxcvbn (with its comment) both present once; Cargo.lock has no conflict and no line in it differs from both parents.
- FOLLOWUPS: 24 `saveload-whole-diff-p3/p6p7` headings, no duplicate heading, no missing entry from either side; separator blank line present.
- SPEC: errata SL-E23, E24, E24a, E25, E26, E27 in order, once each; SL-16 table rows E24, E24a, E25/E26, E27 once each; SL-18 item 2 reads SL-E1 to SL-E27.
- Plan: "Names for P3" block (ends with Fixture bullet) then blank line then "Names for P6 and P7"; 24 DISP lines (p3 and p6p7) once each. Coverage TSV SL-16 rows E24, E24a, E25/E26, E27 present once.
- The identical-addition lines (e.g. `root("export_open_file")` in both parents) appear once in the merge, correct (same test added on both sides).

## Findings
No Critical, no Important. Test bodies, attributes and braces are whole (compiles; gate clippy and nextest green per the merger, test list rebuilt here).

Minor: none.
Nit: none new (the redundant SL-18 trailing sentence is Settled).

0 / 0 / 0 / 0 (C / I / M / N)
