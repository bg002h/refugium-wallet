# harden-w14s4-partB-survivors

Base ced6561. Tests only; no production code touched. New assertions were added to existing TRACE rows (no new row, so the coverage TSV is unchanged).

## Survivors (6 of the gate's missed.txt)

1. dir.rs:93 `Sitting::cores -> Box::leak(Default)`: KILLED. `w14s4_core_wait_on_exit` (sitting_root.rs) now spawns a blocking core on `dir::start(..).cores()` and requires `remove_when_idle(sitting.cores(), path)` to leave the directory until the core returns. Pins S4-12 **Removal** "waits for any running core to return and removes the whole directory". Mutant run: FAIL (log red-cores.txt); ced6561: PASS (green1.txt).
2. dir.rs:125 `default_places -> vec![]`: KILLED by `w14s4_sitting_dir_start` (None gives `/run/refugium-sitting`; relative XDG dir ignored; absolute XDG dir appended as `<x>/refugium-sitting`). Pins S4-12 **Where** (two places in order; second "when XDG_RUNTIME_DIR is set to an absolute path"). Mutant FAIL (red-places_empty.txt).
3. dir.rs:125 `default_places -> vec![Default::default()]`: KILLED, same test. Mutant FAIL (red-places_default.txt). (Applied as the equivalent `vec![Default::default()]` initialiser of the first element; the mutant of the whole return value is caught by the same asserts.)
4. dir.rs:241 `try_place` guard `NotFound -> true`: EQUIVALENT. Any non-NotFound error of `symlink_metadata(place)` (EACCES, ENOTDIR, ELOOP, ENAMETOOLONG) is a path-resolution failure; with the guard true control falls to `private_dir(place)` (dir.rs line 244), whose `create` of the same path fails the same way and returns `Place::Failed(e)` with the same kind and text, so the error is reported, not swallowed (S4-T31 line identical). No path exists where stat fails and mkdir of the same path succeeds, short of a transient fault that a test cannot cause.
5. screen.rs:281 `||` -> `&&` (draws_text / pass1): KILLED by new kinds `draws-text` in `w14s4_close_asks` (sitting_screen.rs), set on the bridge so no source or box is also held. Pins S4-12 **Closing asks first** "text in any field". Mutant FAIL (red-wire281.txt).
6. screen.rs:282 `||` -> `&&` (pass1 / pass2): KILLED by kinds `pass1-text` (and `pass2-text`). Same sentence. Mutant FAIL (red-wire282.txt).

No STOP.

## Gate 1 (survivors re-run, --features sitting, head 6b8e2bc)
mutation-gate 6b8e2bcb vs 32812feb: caught 8, MISSED 1, timeout 0, unviable 0. The one missed is dir.rs:241 try_place guard (graded EQUIVALENT above). The 5 prior timeouts were NOT covered by this re-run (--missed-from selects the 6 missed only); not chased per coordinator.
Clippy fix after the first gate run: sitting_root.rs `[run.clone()]` -> `std::slice::from_ref(&run)` (cloned_ref_to_slice_refs); full gate re-run on the final head below.

## Gate 2 (fold diff vs 8e1a6d75, --features sitting, head 1497db0)
mutation-gate 1497db02 vs 8e1a6d75: caught 1, MISSED 0, timeout 0, unviable 1. No new survivor.

## Final-head checks (1497db0)
fmt, nextest sitting 838/838, nextest plain 814/814, clippy sitting and plain clean, plan check 27 rows 0 failures.

Counts: 0 Critical, 0 Important, 0 Minor (5 killed, 1 equivalent, 0 STOP).
