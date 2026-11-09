architect saveload-p1a-coverage: 3 answered; 0 prior rulings changed

# Architect: coverage lines for the 4 P1a-fold rows, the Q5(c) cell, m5/m6/m15 (rw#86)

Worktree /scratch/cache/build-saveload-p1, head 5e9dfd2 (RED 36b6990 + STOP report), file.rs uncommitted
(not touched). Inputs read: architect-saveload-p1a.md (binding), fold-saveload-p1a-architect.md (STOP),
coverage.tsv lines 10, 15-16, 39, 49, 58-62; plan-saveload-check.py:100-104, 201-322; SPEC :102-106,
:118-132, :205-219, :263-268, :300-318; PLAN :476-477, :470, :737-774; FOLLOWUPS :3672-3690, :3752-3758,
:4125-4132; save_file.rs:745-769, 1085-1170. The checker accepts a row on any line whose quote is one
unit of its section (check :248-273); a unit may hold several rows, so every answer below appends to an
existing line (no new line, no new quote: smaller).

## Q1. Coverage lines (all appends to existing lines)
- `slp1_save_unknown_item_changed` -> line 62, SL-7 "**Changed.** A save finds the open file mi".
  Why: the ruling maps an unknown id to `Changed` and pins exactly that unit's consequences: "Nothing is
  written; the file stops being the open file (lock released, K1 zeroized); the next Save is a first save"
  (SPEC :311-315); the row asserts unchanged bytes, no `.tmp`, `!is_open`, `!k1_is_held`, lock free.
  SL-4 line 30 (save line after T20) is a GUI state the row does not drive; not joined.
- `slp1_create_stat_error_fails_closed` -> line 16, SL-2 "**Creating.** A new save file's 4,194,336",
  and line 39, SL-4 "Otherwise the dialog shows T7 "Saving…" wi".
  Why: line 16's unit holds "Creation never replaces an existing file" (SPEC :130-132), the guarantee
  leg (b) pins (the fail-open last check was the Critical); line 39's unit is step 4 (SPEC :215-219):
  "checks again that no file exists ... On a write or lock failure ... a partly written `.tmp` is
  removed", which the row asserts (`CreateError::Write`, no `.tmp`, lock free). Line 59 (T17 text)
  is not joined: the row asserts the variant, not the text; `sl1_write_failed` covers the text.
- `slp1_kdf_error_fails_closed` -> line 39 (SL-4 step 4, create leg) and line 49, SL-5
  "Otherwise the dialog shows T12 "Opening…"" (open leg).
  Why: step 4 orders "runs the key derivation" before the create and routes a failure to §SL-7's text
  with nothing open (SPEC :215-219), the create leg's `Write` + no `create` entry + lock free; SL-5's
  step 3 unit includes "A read error that is not that failure ... shows §SL-7's read text" (SPEC :268),
  exactly the open leg's `OpenError::Read` not `Unreadable` (save_file.rs:1164). The implementer's
  suggestion (line 10, SL-2 Opening) is rejected: that unit lists what IS the one failure; a KDF error
  is not in it, so mapping there would claim the row tests equal work, which it does not.
- `slp1_folder_flush_error_ignored` -> line 15, SL-2 "**Writing.** A save reads the whole open f".
  Why: the unit says "flushes the folder (Unix), in the order the scan record does" (SPEC :125-126),
  and the ruling's reason is that order (scan_record.rs ignores the error). SL-7 Changed is not joined:
  the row's no-false-T20 leg is a consequence, not that unit's rule.

Checker on a scratch copy (git archive HEAD into /scratch/cache/arch-p1a-cov/{base,edit}; GIT_DIR set
to the worktree's git dir so `git show SL_BASE_REV:` resolves; edits by the script below). Command, run
in each copy: `SL_BASE_REV=9565dc06a13cf1f9da5b21ab5122ffc4d93305b1 FOLLOWUPS=design/FOLLOWUPS.md
python3 scripts/plan-saveload-check.py --after P1a`.
Before (base, rc=1):
```
ok   coverage: 114 units, every one mapped
FAIL index row slp1_create_stat_error_fails_closed is used by no coverage line
FAIL index row slp1_folder_flush_error_ignored is used by no coverage line
FAIL index row slp1_kdf_error_fails_closed is used by no coverage line
FAIL index row slp1_save_unknown_item_changed is used by no coverage line
RESULT: 4 failure(s)
```
After (edit, rc=0, all three answers applied):
```
ok   index: 119 rows (52 TRACE), phases and binaries agree
ok   FILTER lines cover the 119 rows
ok   CHANGE lines equal SL-17's table (6)
ok   coverage: 114 units, every one mapped
ok   FOLLOWUPS: 60 entries dispositioned, 9 closing lines
ok   ERRATA: 19 errata, 13 GONE, 6 EDIT
ok   7 QUOTE lines, SLOTS recomputed, 2 VECTOR lines well formed
ok   post-state checks after P1a
RESULT: 0 failure(s)
```
Fold needed: yes, coverage.tsv in the GREEN commit (or a plan-fold commit before it).

## Q2. `slp1_open_size_check_first` Expected cell (PLAN :476)
New cell: `A file of any size but 4,194,336 bytes gives the one failure before any read of its content
(on Unix a sparse 8 GiB file, on Windows a 5 MiB file; every size in under 1 s, with no read through
`FileOps`)`. Why: the ruling said "the 1 s bound stays" (architect-saveload-p1a.md Q5(c)) while its
replacement text dropped it; the test asserts `started.elapsed() < Duration::from_secs(1)` for every
size in the loop (save_file.rs:758-761), so the cell states what runs. A fold slip, not a ruling change.
Catches cell unchanged. Fold: yes (one line, PLAN :476).

## Q3. FOLLOWUPS closing in the GREEN commit
The entries are `saveload-plan-r1-m5`, `-m6`, `-m15` (the ruling's names; their DISP lines are PLAN
:764, :765, :774, all `apply P1a`; they are the Q5 a/c/b items). All three close in the GREEN commit,
following `saveload-plan-r3-i2` (FOLLOWUPS :4128-4132: Status closed, Owed kept, a `- Closed:` line
after Owed). Not these: `saveload-spec-r1-m5`/`-m6` (other P1a items, rows `slp1_saved_at_rewritten`,
`slp1_body_parse_outcomes`) and `saveload-spec-r1-m15` (DISP P1b); not asked, left as they are.
For each: `- Status: deferred-minor` -> `- Status: closed`, and after its `- Owed:` line insert:
- m5: `- Closed: P1a GREEN commit: architect-saveload-p1a Q5(a): a wrong-size file gives T13 with no key derivation (its size is public); `sl1_wrong_password`'s Catches cell asks the same timing only for a wrong and a right password on a whole file.`
- m6: `- Closed: P1a GREEN commit: architect-saveload-p1a Q5(c): `slp1_open_size_check_first` uses a sparse 8 GiB file on Unix only and a 5 MiB file on Windows, asserts no read through `FileOps` on every size, and keeps the 1 s bound (no key derivation and no read run).`
- m15: `- Closed: P1a GREEN commit: architect-saveload-p1a Q5(b): `slp1_body_parse_outcomes` asserts the item record's layout field by field in parse and in encode (no row `slp1_format_layout` exists).`
Checked: PLAN :470 and :477 carry the Q5(a)/(b) folds; save_file.rs:822 holds the layout asserts.
Fold: yes (FOLLOWUPS, in the GREEN commit).

## Apply (exact old/new text)
Anchored script: /scratch/cache/arch-p1a-cov/tools/apply.py `<repo root> [--check]`. Each edit replaces one
whole line that must occur exactly once (FOLLOWUPS: the entry's single `- Status: deferred-minor` line
and single `- Owed:` line, no existing `- Closed:`); on any anchor miss it writes nothing and exits 1.
`--check` on the real worktree: all 9 anchors found, nothing written. Old/new, tab shown as <TAB>:
- tsv:15 old `SL-2<TAB>**Writing.** A save reads the whole open f<TAB>sl1_atomic_write,sl1_save_keeps_other_bytes,slp1_tmp_removed_on_failure,sl1_file_changed,slp1_t20_missing_or_size`; new: same + `,slp1_folder_flush_error_ignored`
- tsv:16 old `SL-2<TAB>**Creating.** A new save file's 4,194,336<TAB>sl1_file_size_fixed,sl1_existing_name_refused,sl1_atomic_write`; new: same + `,slp1_create_stat_error_fails_closed`
- tsv:39 old `SL-4<TAB>Otherwise the dialog shows T7 "Saving…" wi<TAB>slp1_gui_save_flow,slp1_t19_lock_failed,slp1_tmp_removed_on_failure,sl1_write_failed`; new: same + `,slp1_create_stat_error_fails_closed,slp1_kdf_error_fails_closed`
- tsv:49 old `SL-5<TAB>Otherwise the dialog shows T12 "Opening…"<TAB>sl1_wrong_password,slp1_t18_read_failed,slp1_gui_open_flow`; new: same + `,slp1_kdf_error_fails_closed`
- tsv:62 old `SL-7<TAB>**Changed.** A save finds the open file mi<TAB>slp1_t20_missing_or_size,sl1_file_changed`; new: same + `,slp1_save_unknown_item_changed`
- PLAN:476 old `...(on Unix a sparse 8 GiB file, on Windows a 5 MiB file; no read through `FileOps`)...`; new `...(on Unix a sparse 8 GiB file, on Windows a 5 MiB file; every size in under 1 s, with no read through `FileOps`)...` (rest of the line identical)
- FOLLOWUPS :3675, :3683, :3755 Status lines and three inserted Closed lines, as in Q3.
Coverage of this check: the plan checker only (coverage, index, FOLLOWUPS dispositions, errata). It does
not cover clippy, nextest, mr-gui, ci/code-docs-check.sh or CI, still owed by the GREEN commit (STOP
report "Not yet run").

Brian's alone: nothing here.

Counts: 3 answered (Q1: 4 rows on 5 existing lines, 0 new lines; Q2: 1 cell; Q3: 3 closes); 0 Critical;
0 Important; 0 prior rulings changed; 1 fold slip corrected (Q2).

## Essential files
- design/PLAN_gui_save_load_v0-coverage.tsv:15-16, 39, 49, 62
- design/PLAN_gui_save_load_v0.md:476
- design/FOLLOWUPS.md:3672-3690, 3752-3758, 4125-4132
- scripts/plan-saveload-check.py:201-290
- design/SPEC_gui_save_load_v0.md:122-132, 215-219, 263-268, 311-315
- crates/refugium-view/tests/save_file.rs:745-769, 1085-1170
