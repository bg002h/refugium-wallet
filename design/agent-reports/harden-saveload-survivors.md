# harden-saveload-survivors (48 survivors of f56b64d vs cabc794e)

Tests are in crates/refugium-view/tests/save_file.rs (integration), unit
modules in saveload/{file,model,format}.rs, and
crates/mr-gui/tests/save_load_behaviour.rs. No production code changed.

## create/draft.rs (11) -- killed
- read_path arms secondary_heir, decaying, emergency, days, date; read_refuge
  middle; read_seed cosigner, emergency; read_heir_card open; parse_draft
  classic: `slp1_draft_every_word_loads` (SL-4 "What a Create draft holds",
  D-6: every word the build writes loads whole and byte-identical).
- parse_draft `generation + 1` -> `*`: `slp1_draft_load_drops_old_mint` (a Mint
  begun before a load gives no result after it; control without the load keeps
  the card). The earlier test's `.ok()` made its Mint check vacuous.

## saveload/file.rs (12)
- sync_dir -> Ok: killed, `slp1_real_services` (unix: missing folder errs).
- now_secs -> 0 / 1: killed, `slp1_real_services`.
- OsRandom::fill -> (): killed, `slp1_real_services`.
- folder guard true/false/delete !: killed, unit `slp1_folder_of_a_path`.
- open `==` -> `!=` (NotFound): killed, `slp1_open_missing_or_unreadable`.
- save guard NotFound -> true: killed, `slp1_save_read_failure_is_not_changed`.
- DiskFile::flush -> Ok: EQUIVALENT in-process: sync_all only forces
  durability (file.rs:79); data read back through the page cache is the same.
- OpenFile::drop -> (): EQUIVALENT: drop only calls close() (file.rs:246),
  which sets k1 and lock to None; the fields drop the same way and zeroize
  (SecretBytes drop) on their own.
- is_open `&&` -> `||`: EQUIVALENT: lock and k1 are both Some at both
  constructors and only close() (file.rs:553-554) clears them, together.

## saveload/format.rs (13) -- killed
- slot_offset 0/1/`*`->`+`/`*`->`/`: `slp1_slot_offset_table`.
- open_block `<`->`==`, `<`->`<=`, `+`->`-`: `slp1_open_block_lengths`.
- Body::parse `>`->`>=`, `<`->`<=`: `slp1_body_parse_bounds`.
- seam::skip_kdf -> (): `slp1_skip_kdf_returns_zeros`.
- seam::unzeroed_drops -> 0, note_drop `+=` -> `-=` / `*=`: unit
  `slp1_seam_counts_unzeroed_drops` (no real buffer reads non-zero after
  zeroizing, so the seam is driven directly).

## saveload/model.rs (7)
- is_sep `||` -> `&&`: EQUIVALENT on Linux (MAIN_SEPARATOR is '/', model.rs:51);
  `slp1_trailing_separator_names_no_file` kills it on Windows (backslash case).
- resolve arm (Some(n), Some(parent)): killed,
  `sl1_reserved_name_refused` gains a symlink + missing folder + `..` case.
- resolve guard ParentDir -> true: EQUIVALENT on Unix: file_name() is None with
  a parent only for a path ending in `..` (guard already true) or `.`, which
  canonicalize accepts (model.rs:81-110).
- folder_of guard -> true: killed, unit `slp1_folder_of_a_typed_path`.
- press_save `||` -> `&&`, press_open `||` -> `&&`: killed,
  `slp1_dialog_busy_or_unnamed`.
- press_open NotFound guard -> true: killed, `slp1_open_stat_failure_is_t18`.

## mr-gui (5)
- clear_save_fields, clear_open_fields -> (): killed (hard: a password stayed in
  the bridge), `slp1_gui_password_fields_cleared`.
- shell.rs:143 `!=` -> `==`: killed, `sl1_open_refused_with_work` now asserts
  the bridge's open_refusal is "" off the start screen (the old text checks hid
  it because returning to Start cleared T8 under the mutant too).
- spawn `jobs += 1` -> `*=`; jobs_ended `jobs > 0` -> `<`: EQUIVALENT: at most
  one job exists at a time, so jobs is 0 after every drain either way. Open
  needs no file and no Create input (model.rs:633), the first save needs
  input and no file, a later save needs an open file and `saving` blocks a
  second one (save_load.rs:206); both dialogs disable Go back while busy.

## Gates
Head 6aa8693c (pushed to build/saveload-p1). nextest workspace: 925 passed;
clippy -D warnings clean; fmt clean; plan-saveload-gate green-group P1d: 0
failures (logs /scratch/cache/saveload-harden-logs). No coverage-TSV row was
needed. Re-run mutation gate (out dir /scratch/cache/mutation-gate/saveload-harden,
52 mutants incl. 4 line-shifted twins): caught 45, MISSED 7, timeout 0,
unviable 0. The 7 missed are exactly the declared EQUIVALENTS: file.rs:79,
file.rs:246, file.rs:484, model.rs:51 (Linux only), model.rs:94,
save_load.rs:240, save_load.rs:384. The Windows backslash case of
`slp1_trailing_separator_names_no_file` is untested on this host.

0 STOP; 41 killed (48 minus the 7 equivalents), 7 equivalent.
