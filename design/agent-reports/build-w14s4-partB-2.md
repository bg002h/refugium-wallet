# Build report: W-14 s4 Part B, dispatch 2 (fold, B1 finish, B2 to B6)

## Fold (d2d38d9)
- apply.py run as is (no dry-run offered; it asserts each old text occurs once), tests.patch via `git apply`; the PE-3 line, PE-1..4 header, B0 row/bullet suffix, replaced B2 row and Names addendum applied by a second script copying the report's lines (the architect's apply.py has no PE-3, so PE-3 went in after it; the PE-3 line sits between PE-2 and PE-4).
- Checker `--want-post-edits`: 27 rows, 7 FILTER, 98 spec units, 98 coverage lines, 48 follow-ups, 0 failure(s).
- `plan-w14s4-gate.sh static` has no post-edits flag (only `green` sets it), so on the current spec its only FAILs are the five "spec edit PE-n before B0" lines (edits applied). With SPEC = the spec before B0: RESULT PASS (static). Spec gate and self-test PASS on the real spec.

## B1 finish (1cb75d4)
- sitting_build.rs leg added; sitting row RED `the sitting binary lacks S4-T2` as ruled; leg and online-mutant planted proofs in the commit message.

## B2 and B3

- B2 (fce1299 RED, 20875fe GREEN, pushed): 8 rows GREEN; 8 named mutants killed.
- B3 (RED 005929d, GREEN next commit): five rows; `w14s4_launcher_waits_killed_child` is GREEN-only
  and passed at RED (launcher already waits). Mutants killed: launcher no wait, no dev/inode check, no
  core wait, held lock falls through, no removal. Full sitting nextest: 259 passed, 1 failed
  (`w14s4_sitting_binary_has_sitting_texts`, ruled RED until B4 GREEN).
- `child.rs` Sitting branch is `#[cfg(feature = "sitting")] if true { return sitting::run(); }` so
  the online-only imports stay used in both builds (clippy clean both ways).

## B4

- RED b27835d (9 rows fail on `screen::open_with` unimplemented), GREEN next commit.
- Ruling P3 held: `w14s4_slint_paste_space` passes with no fallback (Slint turns the pasted LF into a space).
- `w14s4_sitting_binary_has_sitting_texts` now passes (sitting nextest: 273 passed).
- Mutants killed (11): draws clear ignored, late draws result kept (needs the source-edit leg, since a
  letters edit deletes the draws file and the core then refuses anyway), letters edit keeps draws file,
  pick keeps acceptance, draws Next not disabled, mismatch keeps fields, toss rule always, none warning
  always, pass edit keeps result, source not kept on letters edit. One survivor, not killable by a
  row: the `done`-side generation check of the root core (the core's own `still_current` already returns
  `Dropped`; the done check only covers an edit between the core's check and its `done`, a race).
- Design choices inside the Names (no STOP): the screen's own `SittingTexts` struct and `SField` widget
  live in `ui/sitting.slint`; a spawn failure of a core is logged with `diag!` and unlocks the Next
  (the spec shows no text for it).
- Edit callbacks use Slint's `edited` plus an explicit call in `accessible-action-set-value`, so a
  programmatic clear is never taken for an edit.
