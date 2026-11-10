# Whole-diff review rw#97 (SL-E22/SL-E23), head 0163604, Sonnet 5.5 medium

## Check 1: tests-can-fail (refugium-view; planted one fault per row in a scratch worktree, ran with nextest)
| Fault planted | Caught by |
|---|---|
| write_tmp removes any regular file (drop `if remove_left_over`) | slp1_tmp_left_over_refused, slp1_opened_tmp_file_survives_other_save, xf_card_text_at_save_tmp_survives_autosave |
| Create passes `true` to write_tmp | slp1_tmp_left_over_refused |
| last.rs passes `false` | slp2_last_file_written_atomic (new step) |
| T17b text edited ("Move it") | slp1_texts_match_spec, slp1_tmp_in_the_way_t17_names_it |
| T29 text edited | slp1_texts_match_spec |
| with_suffix trim disabled | slp1_lock_name_drops_trailing_dots |
| T17b names wrong path in Create | slp1_tmp_in_the_way_t17_names_it |
All 7 caught; base 64/64 green.

## Check 2: export call sites
Two Slint-side `save(app,c,replace)` fns (create_round.rs:718 covers whole text + kit notes via save_target; balance_round.rs:363 covers Send PSBT). Both call the guard before the model save for replace=false and replace=true (Replace re-enters the same fn). No other export writer (std::fs::write sites: create/mod.rs:4050,4139; send/mod.rs:760 are reached only through these). Symlink to the open file is resolved (resolve) and refused.

## Check 3: trimming in with_suffix
No new loss path found: tmp is create-new and never removed beside a save file (write_tmp false everywhere in file.rs); distinct Linux names `w.dat`/`w.dat.` share lock+tmp, which serialises (T11 false positive, fails closed). All-dots/non-UTF-8 names fall back to the whole name.

## GUI rows (mr-gui, advisory; fault planted, ran)
- create_round.rs:723 guard replaced by `false` -> slp1_gui_export_refuses_open_file FAILS (covers whole text, Replace re-entry, symlink, `..` spelling, held other.dat, no-lock-file-made, close question).
- balance_round.rs:370 guard replaced by `false` -> send_screen_builds_and_saves FAILS.
Both base-green. Kit-notes target and Send's Replace re-entry have no row of their own, but go through the same two guarded fns (guard precedes the `save_target` match and is not conditioned on `replace`).

## Findings
No Critical, no Important.

- M-1 (Minor): `is_open_save_file` (file.rs:283) probes by taking the real lock for an instant; another window's Open of the same file in that instant sees T11 spuriously. Fails closed (user retries), needs a race plus an export to a closed save file. Note only.
- M-2 (Minor): on Linux `w.dat` and `w.dat.` are distinct files that now share one `.lock`/`.tmp` (file.rs `with_suffix`), so opening both gives a false T11, and exporting to `w.dat.` while `w.dat` is open gives T29. Fails closed, two unusual conditions; the spec ties this to Windows semantics (SL-E23).
- N-1 (Nit): no row for the kit-notes target or Send's Replace press; protected by construction (see above), a one-line extra assertion would pin it.
- N-2 (Nit): T17b "Move or rename it" is correct for every reachable in-the-way entry (leftover, directory, a holder's file, another open save file; moving an open save file leads to T20 on that window, which already says what to do).

Round data: previous round was the FIX commit set; this round's findings are 0C/0I/2M/2N, none from an advice text.

0 C / 0 I / 2 M / 2 N
