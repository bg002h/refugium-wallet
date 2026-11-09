# Build report: W-14 s4 Part B, dispatch 2 (fold, B1 finish, B2 to B6)

## Fold (d2d38d9)
- apply.py run as is (no dry-run offered; it asserts each old text occurs once), tests.patch via `git apply`; the PE-3 line, PE-1..4 header, B0 row/bullet suffix, replaced B2 row and Names addendum applied by a second script copying the report's lines (the architect's apply.py has no PE-3, so PE-3 went in after it; the PE-3 line sits between PE-2 and PE-4).
- Checker `--want-post-edits`: 27 rows, 7 FILTER, 98 spec units, 98 coverage lines, 48 follow-ups, 0 failure(s).
- `plan-w14s4-gate.sh static` has no post-edits flag (only `green` sets it), so on the current spec its only FAILs are the five "spec edit PE-n before B0" lines (edits applied). With SPEC = the spec before B0: RESULT PASS (static). Spec gate and self-test PASS on the real spec.

## B1 finish (1cb75d4)
- sitting_build.rs leg added; sitting row RED `the sitting binary lacks S4-T2` as ruled; leg and online-mutant planted proofs in the commit message.
