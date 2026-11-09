# Re-review: save/load P1a architect fold (f479825..d202093), Sonnet reviewer, medium

Fold authors: Sonnet implementer (RED + GREEN), Opus architect (texts). Findings from this fold: 0 C, 0 I, 0 M, 0 N.

## Q1 create last check (Critical-graded Q2)
file.rs:375-390 matches the ruling's text. Every non-NotFound stat error returns Write and removes the .tmp; Ok returns Exists and removes the .tmp.
The earlier check (:322-326) also refuses on Ok and on any non-NotFound error, before any .tmp exists. The only rename in create is finish_rename, reached
only after NotFound. save renames only over a file just read and compared (size, salt, nonce), as designed. No path renames over an existing file in create.

## Q2 RED claims, each run as plant / run / revert (tree clean afterwards)
- Q2 row: old `if len(path).is_ok()` last check -> FAIL "b: expected Write, got Ok(())".
- slp1_save_unknown_item_changed: `return Err(SaveError::Changed)` without changed() -> FAIL `!f.is_open()`.
- slp1_kdf_error_fails_closed: open derive mapped to Unreadable -> FAIL on the OpenError::Read assert.
- slp1_folder_flush_error_ignored: `sync_dir(...)?` in finish_rename -> FAIL (create unwrap).
- Q5(b): saved-at/kind swapped in both parse and encode (symmetric) -> slp1_body_parse_outcomes FAIL (left 17, right 2).
Unplanted tree: 29/29 save_file pass.

## Q3 text exactness
Plan rows/FILTER/Expected/Catches cells, protocol step 2, five coverage.tsv lines (15,16,39,49,62), the Q5(c) cell with "every size in under 1 s",
and the three FOLLOWUPS closes match the ruling texts. slp1_open_size_check_first asserts reads==0 and the 1 s bound on every size.

## Minor / Nit
None.

0 C / 0 I / 0 M / 0 N
