**⚠ Critical confirmed: O-1, a save file named `cookie-paths` in the app-data folder is silently replaced by the cookie store (RED run below; fix ruled in part 3).**

# Architect ruling: save/load O-1, reserved name `cookie-paths`

Target: refugium-wallet worktree /scratch/cache/build-saveload-p2, branch build/saveload-p2 (rw#95),
head 028f8b7, base main 57f8425c. Source: design/agent-reports/whole-diff-saveload-p2.md O-1.
Method: detached scratch worktree /scratch/cache/architect-saveload-o1/wt at 028f8b7 (removed at the
end), CARGO_TARGET_DIR=/scratch/cache/architect-saveload-o1/target, cargo 1.92.0 (pin 1.92.0),
PATH $HOME/.cargo/bin first, nextest -j 8, never --release.

## Findings (appended as found)

### 2. Sweep: every file Refugium writes in the app-data folder (from the code at 028f8b7)

The app-data folder is `config_dir` (crates/refugium-view/src/restore/scan_record.rs:616-630). Its
users outside tests: mr-gui child.rs:187 (scan record), child.rs:201-204 (cookie store),
saveload/last.rs:22,39 (last file), saveload/model.rs:64 (Save dialog start), :138 (is_reserved),
:312 (CreateJob creates the folder). Every other writer in the workspace (grep of
fs::write / File::create / fs::rename / OpenOptions / create_dir_all / .rename( outside tests)
writes elsewhere: create/run.rs:86 the OS temp dir; send/mod.rs:760 and create/mod.rs:4050,4139
holder-named paths; mr-gui screenshot.rs:290 the `--screenshot DIR` argument.

| Name | Written at | Reserved by SL-4 check 2 today? |
|---|---|---|
| `scan-records` | scan_record.rs:36 RECORD_FILE, :526-532 rename over it | yes (name) |
| `scan-records.tmp` | scan_record.rs:526 `self.path.with_extension("tmp")` | yes (`.tmp`, and `scan-records.` prefix) |
| `scan-records.lock` | scan_record.rs:45 LOCK_FILE, :418-422 create | yes (`.lock`, and prefix) |
| `last-save-path` | saveload/last.rs:15 FILE, :42-50 rename over it, :52 remove | yes (name) |
| `last-save-path.tmp` | last.rs:43 `tmp_path(&target)` (file.rs:281 whole name + `.tmp`) | yes (`.tmp`) |
| `cookie-paths` | refugium-node remembered.rs:10 FILE_NAME, :109-114 `rename(tmp, dir/cookie-paths)` | **no** |
| `cookie-paths.tmp` | remembered.rs:12 TMP_NAME, :111-112 `fs::write` (truncates whatever is there) | yes (`.tmp`) |
| a holder's save file `<n>` there, `<n>.lock`, `<n>.tmp` | saveload/file.rs:276-283 | `<n>` is the holder's; companions by suffix |

No `.lock` exists for `last-save-path` or `cookie-paths` (no lock: last.rs writes unlocked;
remembered.rs:108 "No lock."). lock_diag writes only into the scan-records lock file it is given
(lock_diag.rs:326-339). So exactly one of Refugium's own names is unreserved: `cookie-paths`.
Companion check: a save named `cookie-paths` also writes and removes `cookie-paths.tmp`
(write_tmp, file.rs:307-318 removes a regular file at the `.tmp` first) and the cookie store's
`fs::write` truncates any `cookie-paths.tmp`; reserving `cookie-paths` closes both directions,
since `cookie-paths.tmp` is already reserved and is only ever the companion of `cookie-paths`.

### 1. The loss, end to end through the public API: RED on unmodified code

Scratch test `o1_cookie_paths_save_survives_remember` appended to crates/refugium-view/tests/save_file.rs
in the scratch worktree only (not part of the fold): the Save dialog (`SaveDialog::press_save`, job run,
`finish`) at `<app-data>/cookie-paths`, `session.close()`, then
`refugium_node::remembered::FileStore::new(app).save(&[cookie])` (the store mr-gui installs at
child.rs:204 and saves at node_screen.rs:118-119 on remembering a cookie file), then `OpenDialog` on the
save file. It passes if the Save dialog refused the name with T6b and wrote nothing, or the save file
still opens. Command (cwd scratch worktree):
`cargo nextest run --locked -j 8 -p refugium-view --test save_file -E 'test(=o1_cookie_paths_save_survives_remember)'`
on 028f8b7 unmodified code, rc 100:

```
        FAIL [   0.321s] (1/1) refugium-view::save_file o1_cookie_paths_save_survives_remember
    thread 'o1_cookie_paths_save_survives_remember' (1526763) panicked at crates/refugium-view/tests/save_file.rs:3903:9:
    the save file /scratch/cache/architect-saveload-o1/target/tmp/save-file/o1-cookie-paths/cfg/refugium/cookie-paths was replaced by the cookie store: open says Some("Wrong password, or this is not a readable mr-gui save file."); it now holds "refugium cookie paths 1\n/home/h/.bitcoin/signet/.cookie\n"
     Summary [   0.325s] 1 test run: 0 passed, 1 failed, 86 skipped
```

The save was accepted (the dialog's `finish` returned true), then the cookie store's rename replaced
it: the file now holds the cookie list and Open gives T13. The holder is told nothing at either step
(the store's failure path is a `diag!` only, and here it did not even fail).

The same RED with the reviewer's extension (part 3's test text) in the same run: `sl1_reserved_name_refused`
FAIL, panicked at save_file.rs:1747:9 naming `.../p1b-reserved/cfg/refugium/cookie-paths`; Summary
`2 tests run: 0 passed, 2 failed, 85 skipped` (log /scratch/cache/architect-saveload-o1/red2.log).

GREEN with the fix applied as a scratch change (part 3's `is_reserved` text, model.rs only):
`cargo nextest run --locked -j 8 --no-fail-fast -p refugium-view --test save_file` rc 0,
`PASS ... o1_cookie_paths_save_survives_remember`, `PASS ... sl1_reserved_name_refused`,
`Summary [   0.851s] 87 tests run: 87 passed, 0 skipped` (/scratch/cache/architect-saveload-o1/green.log).
Here the dialog refuses with T6b, nothing is written, and the store's later write harms nothing.

**Verdict: CONFIRMED** (fails on unmodified code for the reported reason; passes with the fix).

### Grade: Critical

Likelihood test as the brief quotes it: Minor only if it fails closed, no printed command fails as
printed, and 2+ unusual conditions each listed. It does not fail closed: the save is accepted, then
replaced by the cookie list with no message at either step (node_screen.rs:117-122 says nothing even
on a store failure, and here the store succeeds). So Minor is out. Only one condition is unusual: the
holder types the exact name `cookie-paths` (any case on a case-insensitive file system). The folder is
not unusual, because the Save dialog starts in the app-data folder (SL-3, model.rs:64). The later write
is ordinary: every Synced Connect on a real node saves the list (D24-E17).
The effect is loss of the holder's save file (data loss) and an unmet SL-4 check 2 guarantee ("Refugium
uses that name for its own files"). Both are Critical by the severity definition. Whichever grade, it
blocks P2 landing, and the fold below is the fix.

### 3. The ruled fix, folded into P2 (rw#95) before it lands

Every text below was applied to a scratch worktree at 028f8b7 by
/scratch/cache/architect-saveload-o1/bin/fold.py (`red`, then `green`; each anchor's count asserted 1).
The full diff is /scratch/cache/architect-saveload-o1/fold-full.diff (139 lines). The run results follow
the texts. A Haiku folder applies each block as exact old -> new; each old text occurs once in its file
at 028f8b7.

#### RED commit (test, FOLLOWUPS entry owed-to-build, the plan's CLOSE line)

R1. crates/refugium-view/tests/save_file.rs, in `fn sl1_reserved_name_refused`:

old:
```
        app.join("scan-records"),
        app.join("LAST-SAVE-PATH"),
```
new:
```
        app.join("scan-records"),
        // The remembered cookie files' list, renamed over this name
        // (SL-E21): the writer's own constant, and without case.
        app.join(refugium_node::remembered::FILE_NAME),
        app.join("Cookie-Paths"),
        app.join("LAST-SAVE-PATH"),
```

R2. design/FOLLOWUPS.md, after the `## saveload-whole-diff-r2s2-n2` entry. Old: its Owed line
```
- Owed: the fold report prints `gh run rerun 42619821949 --failed` without `-R bg002h/refugium-wallet`.
```
new (that line, a blank line, then the entry):
```
- Owed: the fold report prints `gh run rerun 42619821949 --failed` without `-R bg002h/refugium-wallet`.

## saveload-whole-diff-p2-o1

- Tier: save/load v0 (whole-diff review P2, outside the diff; architect-saveload-o1-cookie-paths: Critical)
- Status: owed-to-build
- Owning phase: save/load v0 build, P2
- Source: design/agent-reports/whole-diff-saveload-p2.md (O-1); design/agent-reports/architect-saveload-o1-cookie-paths.md
- Owed: SL-4 check 2 reserves `last-save-path` and `scan-records*` but not `cookie-paths`, which the remembered cookie files' store (refugium-node remembered.rs `FileStore::save`) renames over in the same app-data folder, so a save file named `cookie-paths` there is accepted and later replaced without a word when a Connect remembers a cookie file. Add `cookie-paths` to check 2's names (SL-E21), to `is_reserved`, and to sl1_reserved_name_refused.
```

R3. design/PLAN_gui_save_load_v0.md. old `CLOSE saveload-plan-r3-i2 P1a` (its own line) -> new, two lines:
```
CLOSE saveload-plan-r3-i2 P1a
CLOSE saveload-whole-diff-p2-o1 P2
```
(The plan checker requires a CLOSE line for every owed-to-build entry, plan-saveload-check.py:309-313.)

RED row, run at the RED stage (cwd the tree):
`cargo nextest run --locked -j 8 -p refugium-view --test save_file -E 'test(=sl1_reserved_name_refused)'`
expected and seen, rc 100:
```
        FAIL [   0.005s] (1/1) refugium-view::save_file sl1_reserved_name_refused
    thread 'sl1_reserved_name_refused' (1538418) panicked at crates/refugium-view/tests/save_file.rs:1747:9:
    /scratch/cache/architect-saveload-o1/target/tmp/save-file/p1b-reserved/cfg/refugium/cookie-paths
     Summary [   0.006s] 1 test run: 0 passed, 1 failed, 85 skipped
```
(The path's prefix is the CARGO_TARGET_DIR. The panic is the `assert!(none, ...)` at :1747, which is
:1743 before R1's four added lines: the Save dialog gave a job, not T6b.) At this stage
`FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-saveload-gate.sh static` rc 0, `RESULT: 0 failure(s)`.

#### GREEN commit (code, spec, plan, coverage, FOLLOWUPS closed)

G1. crates/refugium-view/src/saveload/model.rs, in `fn is_reserved` (L134-135 at 028f8b7):

old:
```
    let own =
        name == "last-save-path" || name == "scan-records" || name.starts_with("scan-records.");
```
new:
```
    let own = name == "last-save-path"
        || name == "cookie-paths"
        || name == "scan-records"
        || name.starts_with("scan-records.");
```
(`cargo fmt --all --check` is clean with this layout.)

G2. design/SPEC_gui_save_load_v0.md L213, SL-4 check 2:
old: ``is `last-save-path` or `scan-records` or begins `scan-records.` (names compared``
new: ``is `last-save-path` or `cookie-paths` or `scan-records` or begins `scan-records.` (names compared``

G3. design/SPEC_gui_save_load_v0.md L494, the TRACE row's expected cell:
old: `| x.tmp, x.lock, and last-save-path and scan-records in the app-data folder each show T6b and write nothing |`
new: `| x.tmp, x.lock, and last-save-path, cookie-paths and scan-records in the app-data folder each show T6b and write nothing |`
(Its quoted sentence "Refugium uses that name for its own files." is unchanged.)

G4. design/SPEC_gui_save_load_v0.md, SL-15. Insert a new line after the SL-E20 bullet (L545), i.e.
directly before the blank line that precedes "No spec text affected by:":
```
- **SL-E21 (architect, whole-diff P2 O-1).** §SL-4's check 2 (at design/SPEC_gui_save_load_v0.md@origin/main:L213 "begins `scan-records.`") gains `cookie-paths`, the remembered cookie files' list (SPEC_ui §4.2.1 "Remembered cookie files"), which Refugium writes in the app-data folder by renaming `cookie-paths.tmp` over that name. Why: a save file named `cookie-paths` there was accepted and later replaced, without a word, when a Connect remembered a cookie file (whole-diff-saveload-p2 O-1, FOLLOWUPS saveload-whole-diff-p2-o1); `cookie-paths.tmp` is already refused by the `.tmp` rule, and T6b's text is unchanged.
```
(The cite's quote is on L213 both at the gate's SL_BASE_REV 9565dc06 and at origin/main 57f8425c; checked
with `git show <rev>:design/SPEC_gui_save_load_v0.md | sed -n 213p | grep -c` giving 1 for each.)

G5. design/SPEC_gui_save_load_v0.md, SL-16 table. old (L592):
`| Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |`
new, two lines:
```
| Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |
| Architect whole-diff P2 O-1, cookie-paths reserved | Yes: SL-E21 |
```

G6. design/SPEC_gui_save_load_v0.md L617, SL-18 item 2:
old:
```
2. `saveload-errata-fold`: the errata SL-E1 to SL-E20 are folded into the plan and SPEC_ui in the phase that makes each true (SL-E1 to SL-E13, SL-E15, SL-E16, SL-E18 and SL-E20 with phase 1, SL-E14 with phase 4, SL-E17 with phase 3, SL-E19 with phase 5; SL-E17 to SL-E20 edit only this spec).
```
new:
```
2. `saveload-errata-fold`: the errata SL-E1 to SL-E21 are folded into the plan and SPEC_ui in the phase that makes each true (SL-E1 to SL-E13, SL-E15, SL-E16, SL-E18 and SL-E20 with phase 1, SL-E21 with phase 2, SL-E14 with phase 4, SL-E17 with phase 3, SL-E19 with phase 5; SL-E17 to SL-E21 edit only this spec).
```

G7. design/PLAN_gui_save_load_v0.md L600, the P1b row table (the only plan table quoting the row's
cases; L437 and the L534 FILTER name the row only and stay):
old: `| an own file (scan-records, last-save-path, x.tmp, x.lock) accepted as a save name; `LAST-SAVE-PATH` or a `..` path into the app-data folder accepted (SL-E18) |`
new: `| an own file (scan-records, last-save-path, cookie-paths, x.tmp, x.lock) accepted as a save name; `LAST-SAVE-PATH`, `Cookie-Paths` or a `..` path into the app-data folder accepted (SL-E18, SL-E21) |`

G8. design/PLAN_gui_save_load_v0.md. old `ERRATA SL-E20 P1a,P1b` (its own line) -> new, two lines:
```
ERRATA SL-E20 P1a,P1b
ERRATA SL-E21 P2
```
(No GONE or EDIT line: SL-E21, like SL-E18, edits only this spec.)

G9. design/PLAN_gui_save_load_v0-coverage.tsv. old (L117, fields separated by TABs):
`SL-16<TAB>Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |<TAB>NOT:tests and the plan gate only, no spec text`
new: that line, then
`SL-16<TAB>Architect whole-diff P2 O-1, cookie-paths reserved | Yes: SL-E21 |<TAB>SL-E21,sl1_reserved_name_refused`
(`<TAB>` is one tab character.)

G10. design/FOLLOWUPS.md, entry `saveload-whole-diff-p2-o1`: old `- Status: owed-to-build` (the line
right after that entry's Tier line; the folder anchors on the `## saveload-whole-diff-p2-o1` heading,
because other entries carry the same status line) -> new `- Status: closed (GREEN P2 O-1)`. The
plan's CLOSE line stays.

GREEN runs, at the GREEN stage in the scratch tree:
- `cargo nextest run --locked -j 8 -p refugium-view --test save_file`: rc 0,
  `PASS ... sl1_reserved_name_refused`, `Summary [   0.572s] 86 tests run: 86 passed, 0 skipped`.
- `FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-saveload-gate.sh static`: rc 0. Its lines include
  `ok   coverage: 117 units, every one mapped`, `ok   FOLLOWUPS: 58 entries dispositioned, 10 closing
  lines`, `ok   ERRATA: 21 errata, 13 GONE, 6 EDIT`, `ok   spec gate: cites 70, trace rows 52, errata 21,
  tests-that-change 8, stops left 0, build-impact slugs 9: 0 failures`, `ok   spec gate self-test`,
  `RESULT: 0 failure(s)`.
- `FOLLOWUPS=design/FOLLOWUPS.md SL_BASE_REV=9565dc06a13cf1f9da5b21ab5122ffc4d93305b1 python3 -I
  scripts/plan-saveload-check.py --after P2`: rc 0, `ok   post-state checks after P2`.
- `cargo fmt --all --check`: clean. `cargo clippy --locked -p refugium-view --all-targets -- -D warnings`
  (native, outside nix): rc 0.

Not run here (owed by the folder's build gate on the head): full CI, meaning the workspace clippy
including windows-gnu, mr-gui xvfb, Windows and regtest, and the plan gate's `green-group P2` with
mr-gui under nix. Also not run: the mutation gate. A mutant of the new `||` arm is caught by the
extended row, as the RED stage shows.

Commit shape (the repo's convention, e.g. 83940bb/8147668):
1. `RED P2 fold: O-1 cookie-paths not reserved (sl1_reserved_name_refused; FOLLOWUPS saveload-whole-diff-p2-o1)`
   with R1-R3. The RED row above fails, and the plan gate static is green.
2. `GREEN P2 fold: O-1 cookie-paths reserved (SL-E21; closes saveload-whole-diff-p2-o1)` with G1-G10.
   Its message carries the gate output above.

### 4. Choices not settled by SL-4, ruled here (no new holder-visible text)

- No holder-visible text beyond T6b. The refusal reuses T6b unchanged, so §SL-19 and the wording list
  are untouched.
- Exact name, no `cookie-paths.` prefix rule. Reason: Refugium writes only `cookie-paths` and
  `cookie-paths.tmp`, and the second is already refused by `.tmp`. This matches `last-save-path`, its
  exact analog (rename-over, a `.tmp` companion, no lock), which has no prefix rule either. A prefix
  would refuse names such as `cookie-paths.old` that Refugium never touches.
  Rejected: prefix like `scan-records.` (it refuses names with no collision).
- `is_reserved` keeps string literals, the existing style. The row uses the writer's constant
  `refugium_node::remembered::FILE_NAME` for one case plus a case-variant literal. If the store's file
  is ever renamed, the row follows the writer and goes red until the check follows too.
  Rejected: importing the constant into model.rs (it mixes styles, and the row already guards drift).
- No new TRACE/plan row. The refusal comes before any write, so the extended
  `sl1_reserved_name_refused` covers the guarantee. The end-to-end test here was only triage evidence.
  Rejected: adding it as a `slp2_` row (it adds index/FILTER churn for no extra failure mode).
- Open is not refused for `cookie-paths`, and existing files need no migration. Reason: no shipped
  build has save/load. The only tag, `mr-gui-v0.1.0-alpha.1`, does not contain base 57f8425c
  (`git tag --contains 57f8425c` prints nothing), and
  `git log mr-gui-v0.1.0-alpha.1 -- crates/refugium-view/src/saveload` is empty. So no holder has a
  save file of that name made by Refugium. SL-4 check 2 guards the Save dialog only, as it does for
  `last-save-path`. Opening Refugium's own `cookie-paths` gives T13 and fails closed.
- The erratum goes in group P2 (ERRATA SL-E21 P2), as the brief directs. The row stays in P1b's FILTER.
  SL-18 item 2 names the phase as "SL-E21 with phase 2".

## Essential files

- /scratch/cache/build-saveload-p2/crates/refugium-view/src/saveload/model.rs:121-140 (is_reserved), :245-250 (its caller)
- /scratch/cache/build-saveload-p2/crates/refugium-node/src/remembered.rs:9-12, :99-115 (FileStore)
- /scratch/cache/build-saveload-p2/crates/mr-gui/src/child.rs:196-205; crates/mr-gui/src/node_screen.rs:115-122
- /scratch/cache/build-saveload-p2/crates/refugium-view/tests/save_file.rs:1705-1760 (sl1_reserved_name_refused)
- /scratch/cache/build-saveload-p2/design/SPEC_gui_save_load_v0.md:212-214, :494, :543-547, :588-592, :617
- /scratch/cache/build-saveload-p2/design/PLAN_gui_save_load_v0.md:600, :827-841
- /scratch/cache/build-saveload-p2/design/PLAN_gui_save_load_v0-coverage.tsv:117
- /scratch/cache/build-saveload-p2/design/FOLLOWUPS.md:4287-4294
- /scratch/cache/architect-saveload-o1/bin/fold.py (the exact texts as an applier); /scratch/cache/architect-saveload-o1/fold-full.diff

Open questions: 0. Scratch worktree removed (`git worktree list` shows no architect-saveload-o1 entry).

Counts: 1 Critical (O-1, CONFIRMED), 0 Important, 0 Minor, 0 Nit; must-decides ruled 6, open 0.
