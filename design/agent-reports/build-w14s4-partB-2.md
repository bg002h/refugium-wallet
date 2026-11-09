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

## B5

- RED ff02431 (both rows fail: no words view; a close hides at once), GREEN 70ef306, pushed.
- `root::words_view` and `WordsView` as in Names. The words view and the close question are Slint blocks
  in `ui/sitting.slint` shown in place of S3 (S3's fields live in bridge properties, so they come back
  as they were). Close is `Window::on_close_requested` (Rust): with any input it keeps the window and
  raises `close-ask`; T29 calls `hide()`; T30 and Escape lower the question; Enter works through the
  IceButton, and T30 takes the focus in `init`. "Back" empties the words model.
- Rows added legs: the unreadable words file and the unreadable letters file (both give only the T27
  form and T26). Sitting nextest: 275 passed, 0 failed. Clippy `-D warnings` clean both ways; `cargo doc`
  with `-D warnings` clean with and without `sitting`.
- Mutants (19 plus the letters-file one): all killed except two equivalent ones. "draws text ignored"
  and "pass1 ignored" in the has-input test cannot be killed: typing needs a picked source, and a picked
  source is itself input, so no state has those fields as the only input.
- Test-harness fact: `settle` runs Slint's event loop, which ends at once once any window in the
  process has been hidden; the close row runs its core-running leg first for that reason.
- Undecided points not blocking (a Minor each, nothing chosen beyond the spec's words):
  (1) a words file that does not hold 24 words: the view shows what it holds (spec silent);
  (2) the close question replaces the page it was raised over instead of overlaying it (spec says
  only "shows S4-T28"); (3) T19/T20 sit above the words; the spec's order is followed.

## B6

- 7b769ea: S4-E7 in `IMPLEMENTATION_PLAN_mr_gui_v1.md` (M0d heading and erratum paragraph, A0d's two
  sentences, the void public-API listing and marker static check, the placeholder-binary line; the
  quoted old text in the PLAN-R28-N3 table is left, as history). S4-E8 in `SPEC_ui_refugium_wallet.md`
  section 10.3. The spec anchor "exactly four kinds of file" now reads "five kinds" there; the sentence
  went after the paragraph's last sentence, as the erratum says.
- FOLLOWUPS closed: `w14s4-bi-6`, `-7` (B6), `-bi-9` (B1), `w14s4-r3-i1-write-failure-drop` (B2).
  `w14s4-bi-8` and `w14s4-r3-i1-code-docs` stay owed (B7). `w14s4-r2-m1-sitting-start-rows` keeps
  `deferred-minor` although its DISP line says closed GREEN B3 (the plan table says the others stay parked).
- The plan's B6 row also names a "WORDING pointer" and a "catalog" edit; the spec and plan list no
  text for either (WORDING_REVIEW is ITEM 12, the coordinator's at landing; the sitting-feature-check
  catalog row came with B1). Nothing was written for them: report as a question to the coordinator.
- `plan-w14s4-check.py --want-post-edits` (with SPEC set to the repo spec, not the pre-edit copy the
  red runs use): 0 failures.

## Final notes

- Gate limitation: `scripts/plan-w14s4-gate.sh static` fails on the post-edit spec; the checker was run
  with `--want-post-edits`. Not changed (B7 and the coordinator own the gate run).
- The `zeroize` dependency: `root.rs` uses it; the words reach Slint as plain `SharedString`s (not
  zeroizable), cleared only by dropping the model on Back.
- The files-layout cleanup leg and the `root_core` delete-on-error analogy: kept as the B2 section says
  (flagged there); not revisited.
- `press_id` is in `sitting_screen.rs`, not in `tests/common`: another sitting test file would need a copy.
- Equivalent survivor (B4): the root-core `done`-side generation check, a race only.
- Not done, by brief: B7 (online build tests, the Part B mutation gate, full CI, PR out of draft).
- An accidental `cargo clean -p mr-gui` removed the shared target dir (55 GiB); rebuilt, no repo effect.

0C/0I/4M/0N
