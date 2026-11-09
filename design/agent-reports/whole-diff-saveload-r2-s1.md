# Whole-diff review rw#86 save/load v0 P1, slice 1, round 2 (design/threat + executed advice)

Reviewer: Opus, effort high. Target head 4cd8ccf (diff cabc794e..4cd8ccf). Scratch: /scratch/cache/whole-diff-saveload/r2-s1/.

## Findings (appended as found)

### Checked clean (machine-checked)
- texts.rs T1..T21 and T6b (22 constants) against the spec, whitespace-normalised: 22/22 EQ (my extractor
  /scratch/cache/whole-diff-saveload/r2-s1/scripts/texts_cmp.py, independent of the fold's `slp1_texts_match_spec`).
- RFC 9106 §5.3 Argon2id tag (raw text curl'd to /scratch/cache/whole-diff-saveload/r2-s1/ext/rfc9106.txt, L802-803)
  equals save_file.rs:645. draft-irtf-cfrg-xchacha-03 A.1 (raw text ext/xchacha03.txt): ciphertext, tag
  c0875924..., nonce 4041..57 and AAD 5051525 3c0..c7 each found once; equal to save_file.rs:653-665.
- format.rs constants vs SL-2 (sizes, offsets, AAD = name ‖ 0x00 ‖ slot u16 LE ‖ part ‖ salt, KDF AD = name ‖ 0x00,
  out 40, slot = 1 + u64 LE mod 48, Argon2id v0x13, V0 = 262144/11/1, NFKD): match.


### Round-1 C/I: fixed? (read on 4cd8ccf; GUI rows per the nextest run below)
- s1 I-1 (left-over `.tmp`): file.rs:308-327 `write_tmp` creates with create_new; on failure a regular file is
  removed and the create retried once; any other entry, or a failed remove/retry, is `TmpInTheWay`, and
  model.rs finish (TmpInTheWay arm) and finish_save show T17 naming `tmp_path(&path)`. The `.tmp` is never followed
  through a symlink (create_new does not follow). Fixed, no new defect found. (Deleting a holder's own regular
  `<name>.tmp` is the architect's r1 ruling; not re-reported.)
- s1 I-2 (path line after reopen): save_load.rs jobs_ended navigates to CreateSetup then calls
  create_round.rs:601-608 `start_due_path_call`; path_call_due (create/mod.rs:3220-3225) needs current == seat
  step and no result, then path_call (3204-3213) needs Synced, gate and tip. from_draft bumps path_generation
  (draft.rs:327), so nothing in flight can land on the loaded model. The only mr calls in create_round.rs are the
  path call and mint; mint needs a press. Fixed.
- s1 I-3 (symlinked file): file.rs open resolves the typed path once (`FileOps::resolve`, file.rs:66-77,
  canonicalize only for a link) before the lock, so two windows on link and target take the same `<real>.lock`;
  model.rs press_open resolves too (T18 on a resolve error), so T2/T11/T19 name the real file. Fixed.
- s2 I-1..I-4: s2's slice re-checks those; from mine, `slp1_texts_match_spec` now reads the spec file (not a
  copy) and my independent extractor agrees 22/22.

### Fold mutation survivor graded: create_round.rs:604:32 `&&` -> `||` — EQUIVALENT (no holder-visible difference)
- With `||`, `paths_running == 0` alone starts `start_path_call` (create_round.rs:613-634), which still returns at
  once unless `path_call` is Some (Synced, step-3 gate ok, session tip; create/mod.rs:3204-3213). So the only extra
  call is when the loaded draft's current step is not the seat step, or `path` is already Some (never right after
  from_draft: the fresh model has `path` None).
- That extra call's result either is dropped by the generation check (create/mod.rs:3229-3233) or sets `path` to
  the path line for the loaded inputs; the line is only shown on the seat step (create/mod.rs:3283), and opening
  that step calls again unconditionally (create_round.rs:385-392, no paths_running check). The state "path Some
  from an earlier call while on step 4/5" is already reachable on the unmutated code (visit step 3, go on).
- The other half (`paths_running > 0` and due): unreachable after an Open. T8 (model.rs:643-647) refuses Open
  while `create.has_input()`, and has_input (draft.rs:299-301) is true once a card is chosen, with no path back to
  false (no reset in create/mod.rs; `entry` is only ever set to a card at :1042/:2067); path_call needs the step-3
  gate, which needs a card. So no path call can be in flight at Open time.
- Only a call-counting test can kill it. Grade: equivalent.

### Executed: the suite, once (log /scratch/cache/whole-diff-saveload/r2-s1/nextest.log)
`cd /scratch/cache/build-saveload-p1 && PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=/scratch/cache/whole-diff-saveload/r2-s1/target cargo nextest run --locked --workspace --no-fail-fast`
-> `Summary [ 122.596s] 934 tests run: 934 passed (4 slow), 16 skipped`, exit 0 (equal to the Settled 934/16).
The mr-gui save/load paths ran: all 7 `save_load_behaviour slp1_gui_*`/`slp1_residual_*` rows PASS, among them
the fold's `slp1_gui_reopen_runs_calls` (0.380 s) and `slp1_gui_save_off_ui_thread`, which passed with the host load
average at about 85. The fold's view rows PASS too: `slp1_tmp_left_over_replaced`,
`slp1_tmp_symlink_refused`, `slp1_tmp_in_the_way_t17_names_it` (a real folder at `<name>.tmp` on disk,
save_file.rs:3157), `slp1_symlinked_file_one_lock`, `slp1_symlinked_file_texts` and `slp1_texts_match_spec`.

### Advice lens (texts the fold newly reaches, followed literally)
- T17 naming the `.tmp` ("Refugium could not write <dir>/work.dat.tmp: <error>.", model.rs:291 create, :625-627
  save). It is reached only when a non-regular entry is at the `.tmp` name (the create_new error, EEXIST), or when
  the removal or second create fails (that error). Removing the named entry and saving again succeeds, as
  `slp1_tmp_in_the_way_t17_names_it` shows on a real folder. If `is_regular_file` itself errors, the result is
  `Write(e)` with the create error, and T17 names the save file, not the `.tmp`. That is correct, because
  nothing was found at the `.tmp`. So it cannot send the holder to the wrong entry, and it never says saved.
- T2, T11, T19 and T20 after a symlinked open name the real file. SL-E20 says they do ("texts beside and naming
  the file it names"; ruled). After T20, `finish_save` closes the file and latches it (model.rs:614-620), so "Save
  again to save your work in a new file" leads to the save dialog as printed.
- T18 on a resolve failure (a dangling link or a loop) names the typed path with the OS error (model.rs:411-416).
  The open fails closed.

### Minors and Nits (one line each)
- N-1 (outside SL-E20, not caused by the fold): two hard links to one save file still give two names and two
  locks. Two windows can each autosave their own name, and the first rename splits the inode, so the files
  diverge. Nothing is lost, since each window writes only its own name, but a holder could think the two names
  are one file. Conditions: a hard-linked save file, and two windows open on the two names. file.rs open/lock.

### Fold accounting
The fold commits 631e74f (RED) and 4c7deb0 (GREEN) were written by Sonnet at effort high. My 0 C / 0 I / 0 M / 1 N
include none caused by them: N-1 predates the fold and lies just outside SL-E20's symlink scope. The fold's one
mutation survivor is graded equivalent above.

0 C / 0 I / 0 M / 1 N
