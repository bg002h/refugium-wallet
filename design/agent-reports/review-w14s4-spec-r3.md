**⚠ Important found**
r3: 0C/1I/3M/0N

Reviewer: Sonnet. Scope: git diff a7fbb7ed..2c6b288 (spec, gate script, FOLLOWUPS). Gate rerun: 195 passed, 0 failed.
Checked against source: mr 08b6ccb7 (root.rs, app/root.rs, app/io.rs, mr-codec root.rs), Slint 1.18.1 compiler
(`export *` once per file: confirmed, typeloader.rs "re-exporting modules is only allowed once per file"),
std File::try_lock on a directory (probe: Ok, WouldBlock, Ok after drop), launcher kill-then-wait (launcher.rs
supervise_process), arm_first_frame_signal is generic over ComponentHandle, `mr procedure the-first-sitting`,
`create --root`, `mr child --network/--letters` all exist and run.
Fold accounting: 0 of the findings below come from the r2 fold 2c6b288 (Sonnet, reviewer's exact texts); the I is [author] ff2d46d text.

## I-1 [author] A failed re-press of an earlier part's Next can feed a later core a truncated file (S4-12 "Write failure", line ~407; S4-11)
Walk: the holder has all parts accepted and the result shown. Parts stay editable and Next stays present (S4-5, S4-11 only
invalidate on an edit). The holder presses the letters Next again with no edit (or the draws Next); the file layer truncates
the file first ("written whole (truncated first)"), the write fails (S4-T25), and the spec says only "keeps the part's fields,
and accepts nothing". Nothing says the parts below lose acceptance or their files. The passphrase part is still visible, so the
holder can press its Next; the core then reads the damaged file:
- an empty or damaged `in/root-1.letters`: S4-12 reads "`none` gives mask 0; otherwise `mask_of_letters`" so an empty file
  silently gives mask 0, and a file with a character below `A` makes `mask_of_letters` (`c - b'A'`, root.rs L66) underflow
  and panic in a debug build. Mask 0 yields words for a No-letter root (different entropy, bits 4..18) while the screen
  still shows B and D ticked and the words view prints the G14 line from the screen mask: words that do not match what the
  holder ticked, shown as a valid result.
- a half-written `in/root-1.draws` for dice: any prefix of 92 or more rolls is accepted by `draws_entropy`, so words of a
  different entropy than the typed rolls are shown.
This breaks the guarantee "never show words that do not match the holder's entropy".
Fix (two edits to SPEC_w14s4_root.md, each `old` matches once; applied to a scratch copy, gate: 195 passed, 0 failed).
Edit 1 (S4-12 Write failure), old:
```
- **Write failure:** a Next whose file cannot be written shows S4-T25 as that part's
  refusal, keeps the part's fields, and accepts nothing.
```
new:
```
- **Write failure:** a Next whose file cannot be written shows S4-T25 as that part's
  refusal, keeps the part's fields, and accepts nothing; it also counts as an edit of that
  part (§S4-11): every part below it goes back to not accepted, the result disappears, and
  the files those parts wrote are deleted, so that a half-written file never feeds a later
  core.
```
Edit 2 (S4-12 root core reads), old:
```
`in/root-1.letters` (`none` gives mask 0; otherwise the letters' mask
  by `mask_of_letters`)
```
new:
```
`in/root-1.letters` (`none` gives mask 0; otherwise the letters' mask
  by `mask_of_letters`; a file that is neither `none` nor a comma-list of letters B to P, an
  empty or damaged file, gives S4-T27's form with the reason "not a list of letters", never
  mask 0)
```
No product choice: edit 2's reason wording is inside a PROVISIONAL gui block (S4-T27 form). Add to w14s4_root_files_layout or
w14s4_s3_change_drops_results a case: letters Next re-press with an unwritable file deletes the later files and shows no result.

## Minors
- M-1 [author] S4-8 says "an mr-gui `Io`" but `Io` (mr-codec app/io.rs) has 7 required methods; the spec fixes only `ask_secret`
  and `stderr_line`. Say "the other required methods return `Failure::fail` / false / no-op", or use `ScriptedIo` fed
  "first\nsecond\n" and read its `stderr()` (it keeps the T22 line); today the implementer chooses.
- M-2 [author] S4-11/S4-4: a core whose generation went stale still writes `out/root-1.words` after the edit deleted it, and
  "While a core runs, that part's Next is disabled" does not say the flag outlives the drop. Words view reads the file only
  after a fresh result, so no wrong display in practice, but the stated invariant "the files those parts wrote are deleted"
  is false for that window. Say: a core checks its generation before writing `out/root-1.words`, and the part's Next stays
  disabled until the dropped core has returned.
- M-3 [author] S4-8 asserts Slint's single-line input turns a pasted line break into a space; not verified against Slint
  1.18.1 here, and the passphrase then differs from what `mr child` would get on a stdin line. Add a build test (paste "a\nb",
  expect "a b") or drop the claim.

C / I / M / N: 0 / 1 / 3 / 0
