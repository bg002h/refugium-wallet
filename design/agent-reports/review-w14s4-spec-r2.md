**⚠ r2: 0C/1I/3M/1N**

# r2 review, W-14 s4 spec, fold 3a0b3c6 (Opus architect, medium)

Verified, not findings: r1 I-1..I-5, M-1, M-4 closed as written. `export * from "app.slint";`
(one star re-export per file: i-slint-compiler 1.18.1 typeloader.rs "only allowed once per file");
a scratch copy of the worktree with build.rs pointed at a `sitting.slint` holding that line plus a
`SittingWindow` passes `cargo check --locked --offline -p mr-gui --lib` and generates both
`SittingWindow` and the app's types. `File::try_lock` on a directory handle, a second handle's
`try_lock` failing, and fstat dev/ino == `symlink_metadata` all run as the spec says (Rust 1.92 pin
has `try_lock`). Launcher already kills, then `wait_exit`s, before the next child
(launcher.rs L330-L333), so the fallback child never meets the first child's lock. Double launch,
kill, renderer fallback and normal exit all hold, except as I-1.
Gate on 3a0b3c6 (my fix applied) : "195 passed, 0 failed".

## Important

**I-1 [fold 3a0b3c6] An unspecified cleanup after a failed place lets the loser delete the winner's live directory.**
SPEC_w14s4_root.md L186-L189 (start para) says the UI child "removes the directory (§S4-12
**Removal**) whenever `run_ui_child` returns after making it". S4-12 **Where** (L374-L385) says
only that a failed step "fails this place"; it never says what happens to a directory the start
made in a place that then failed, nor to its lock. Failing case the fold itself creates: A makes
P, B takes it for a leftover, removes it and makes its own P' (the exact race the new dev/inode
check guards); A's check fails P; A "made" P, so a literal builder removes P on return, which now
names B's live sitting directory with B's draws. The same holds for a chmod/lock/`in/` failure
after mkdir. The builder must choose (what is removed, by path or handle, whether the lock is
dropped): an "implementer must choose" gap.
Fix (two edits, each old matching once; applied to a scratch copy, gate 195/0):
1. old: `runs. The UI child holds the directory's lock, and removes the directory (§S4-12\n  **Removal**) whenever `run_ui_child` returns after making it; a child that ends any other`
   new: `runs. The UI child holds the sitting directory's lock, and removes the sitting directory\n  (§S4-12 **Where**, the first place that did not fail; §S4-12 **Removal**) whenever\n  `run_ui_child` returns after the directory step chose one; a child that ends any other`
2. old: `start's making and its locking, a second start could take the new directory for a\n  leftover and replace it.\n`
   new: same two lines, then: `A place that fails leaves its path as it is (the start removes\n  nothing it did not choose as the sitting directory, since after such a failure the path\n  may name another app's live directory) and closes its handle, which drops its lock.\n`

## Minor

- M-1 [fold 3a0b3c6] S4-17 has no test for the new rules: no row covers the dev/inode mismatch (a
  path replaced between lock and check fails the place), removal when `run_ui_child` returns, or
  the launcher waiting for a killed child. `w14s4_sitting_dir_start` (L1091) and
  `w14s4_root_files_layout` (L1080) stop short; the builder must invent seams. Add rows or file a
  FOLLOWUPS line.
- M-2 [fold 3a0b3c6] S4-7 new "A file the core cannot read" (L274-L276) does not say whether
  `in/root-1.draws` is deleted, though "On any refusal the screen deletes `in/root-1.draws`"
  (L267) is stated for refusals; and S4-8 L304-L307 keeps `in/root-1.passphrase` unsaid.
- M-3 [fold 3a0b3c6] In the A/B race above (and B stat-ing a dir A removed) the loser gets a
  place failure (S4-T31 text or a fallthrough to the second place, so two apps can run in
  different places) rather than S4-T32; rare, no data risk once I-1 is fixed. File it.

## Nit

- N-1 [fold 3a0b3c6] S4-12 **Removal** (L399) says "exits normally (window closed, or quit)"; the
  start para says removal on any `run_ui_child` return (including START_FAILED). Same intent;
  align the wording.

C / I / M / N: 0 / 1 / 3 / 1
