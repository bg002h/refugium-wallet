# architect-saveload-p2-stops: rulings on the P2 STOP and the builder's choices

Brief: coordinator/briefs/architect-saveload-p2-stops.md. Repo bg002h/refugium-wallet, worktree
/scratch/cache/build-saveload-p2, head afdc2623 (base main 57f8425c). Scratch plants in a separate detached
worktree /scratch/cache/architect-saveload-p2/wt at afdc2623, CARGO_TARGET_DIR
/scratch/cache/architect-saveload-p2/target. Cites are FILE@afdc2623:Lnnnn unless marked.


## Machine checks run (scratch worktree, all fixes below applied together = patch
/scratch/cache/architect-saveload-p2/p2-stops-fold.patch, sha256 398c4cd2...7fcc0da; `git apply --check` is clean on afdc2623)

- `cargo fmt --all -- --check`: rc 0.
- `cargo nextest run --locked -j 8 -p refugium-view`: `591 tests run: 591 passed, 1 skipped`.
- `cargo clippy --locked -p refugium-view --all-targets -- -D warnings`: rc 0 (rerun after the last edit).
- Inside `nix develop .# -c`: `cargo clippy --locked -p refugium-view --all-targets --target x86_64-pc-windows-gnu
  -- -D warnings` rc 0; `cargo nextest run --locked -j 8 -p mr-gui --test save_load_behaviour -E
  'test(/slp2_|slp1_residual_writes_named/)'`: `2 tests run: 2 passed, 11 skipped` (slp2_gui_open_field,
  slp1_residual_writes_named).
- Not run: the full workspace nextest, full mr-gui suite, CI and the mutation gate (the builder's fold owes
  them; the brief excludes cargo-mutants).
- Every RED row below was run on afdc2623 with only the test change applied, or with a named plant; the output
  is pasted.

## 1. r2s2-m4: T10 names the typed path (RULED: fix in P2; no race harness needed)

The race needs no harness. `OpenDialog::press_open` returns the `OpenJob` as a value
(crates/refugium-view/src/saveload/model.rs@afdc2623:L403-L448), so a test removes the link's target
between `press_open` and `job.run()`, deterministically. The defect: `finish` builds T10 from
`self.resolved` (model.rs@afdc2623:L457, L479); ruling Q2 says "T10 keeps the typed path"
(design/agent-reports/architect-saveload-whole-diff-r1.md@afdc2623:L30).

**Home: extend `slp1_symlinked_file_texts`** (crates/refugium-view/tests/save_file.rs@afdc2623:L3321).
It is the Q2 row that SL-16 already lists for SL-E20, and it already builds the link. No new row, so no
Row index, FILTER or coverage line changes; the P2 section lists it under "Earlier rows it changes".

Fix text (Haiku transcription; each anchor is unique):

A. crates/refugium-view/src/saveload/model.rs
   old:
   ```
       busy: bool,
       resolved: PathBuf,
   }

   impl OpenDialog {
   ```
   new:
   ```
       busy: bool,
       resolved: PathBuf,
       typed: PathBuf,
   }

   impl OpenDialog {
   ```
B. same file, old:
   ```
               resolved: PathBuf::new(),
           }
       }

       /// "Open from".
   ```
   new:
   ```
               resolved: PathBuf::new(),
               typed: PathBuf::new(),
           }
       }

       /// "Open from".
   ```
C. same file, old:
   ```
           self.message = Some(T12.to_owned());
           self.busy = true;
           self.resolved = path.clone();
   ```
   new:
   ```
           self.message = Some(T12.to_owned());
           self.busy = true;
           self.typed = typed_path(svc, &self.path);
           self.resolved = path.clone();
   ```
D. same file, old:
   ```
               Err(OpenError::Missing) => fill(T10, &[("path", &path.display().to_string())]),
   ```
   new:
   ```
               // T10 keeps the typed path (ruling Q2), even when a link's target went.
               Err(OpenError::Missing) => fill(T10, &[("path", &self.typed.display().to_string())]),
   ```
E. crates/refugium-view/tests/save_file.rs, in `slp1_symlinked_file_texts`, old:
   ```
       assert!(!lock_path(&link).exists(), "a lock file beside the link");
   }
   ```
   new:
   ```
       assert!(!lock_path(&link).exists(), "a lock file beside the link");
       // r2s2-m4: the link's target removed between "Open" and the job: T10
       // names the typed path (the link), not the target (ruling Q2).
       drop(session);
       let (mut session, mut create) = (SaveSession::new(), CreateModel::new());
       let mut d = OpenDialog::new(&svc);
       d.set_path(&text_of(&link));
       d.set_password("pw");
       let job = d.press_open(&svc).expect("the checks pass");
       fs::remove_file(&real).unwrap();
       assert!(!d.finish(job.run(), &mut create, &mut session));
       assert_eq!(
           d.message(),
           Some(texts::fill(texts::T10, &[("path", &shown(&link))]).as_str()),
           "T10 names the typed path"
       );
   }
   ```

RED row (unmodified afdc2623 code, test change E only; `cargo nextest run --locked -j 8 -p refugium-view
--test save_file -E 'test(=slp1_symlinked_file_texts)'`), pasted:
```
        FAIL [   0.023s] (1/2) refugium-view::save_file slp1_symlinked_file_texts
    thread 'slp1_symlinked_file_texts' (129064) panicked at crates/refugium-view/tests/save_file.rs:3357:5:
      left: Some("There is no file at /scratch/cache/architect-saveload-p2/target/tmp/save-file/p1b-symlinked-texts/usb/real.dat.")
     right: Some("There is no file at /scratch/cache/architect-saveload-p2/target/tmp/save-file/p1b-symlinked-texts/work.dat.")
```
GREEN with A to D: `PASS [   0.056s] (2/5) refugium-view::save_file slp1_symlinked_file_texts`.
`#[cfg(unix)]` is already on the test (symlink), so Windows CI does not run it; same as today.

## 2. r2s2-n1: `mints_minted` carried on load (RULED: row extension; code unchanged)

The code carries it: `parse_draft` sets `m.mints_minted = self.mints_minted`
(crates/refugium-view/src/create/draft.rs@afdc2623:L325). FOLLOWUPS' "not carried (draft.rs:324-327)" names
the reviewer's surviving mutant D4, not the code's behaviour. Carrying is right: mr-gui scrolls on
`changed minted-count` (crates/mr-gui/ui/round/create.slint@afdc2623:L2453, set from `mints_minted()` at
crates/mr-gui/src/create_round.rs@afdc2623:L2025), and it is D-5's "counters" class, like `now`.

**Home: extend `slp1_draft_load_drops_old_mint`** (save_file.rs@afdc2623:L3044): it already mints across a
load with `mint_across`, so the row about what a load does to Mint state gains the count.

F. crates/refugium-view/tests/save_file.rs, old:
   ```
   fn slp1_draft_load_drops_old_mint() {
       assert!(mint_across(&mut example(), |_| {}), "control: the card");
   ```
   new:
   ```
   fn slp1_draft_load_drops_old_mint() {
       let mut m = example();
       assert!(mint_across(&mut m, |_| {}), "control: the card");
       // r2s2-n1: a load keeps the session's Mint count (not a draft key; D-5's
       // counters), so mr-gui's `minted-count` does not change on a load.
       assert_eq!(m.mints_minted(), 1);
       let draft = m.to_draft();
       assert!(m.from_draft(&draft));
       assert_eq!(m.mints_minted(), 1, "a load keeps the Mint count");
   ```
   (The rest of the test, the `!mint_across(&mut example(), ...)` assertion, is unchanged.)

RED row (plant: delete `m.mints_minted = self.mints_minted;`, draft.rs@afdc2623:L325; mutant D4), pasted:
```
        FAIL [   0.045s] (1/1) refugium-view::save_file slp1_draft_load_drops_old_mint
    thread 'slp1_draft_load_drops_old_mint' (130828) panicked at crates/refugium-view/tests/save_file.rs:3052:5:
      left: 0
     right: 1
```
Unplanted: `PASS [   0.049s] (2/2) refugium-view::save_file slp1_draft_load_drops_old_mint`.

## 3. r2s2-m1 text drift (RULED: `CreateError::TmpInTheWay` is right; FOLLOWUPS text fixed)

The spec names no Rust type: SL-2 says any other entry at the `.tmp` "fails the save with T17 whose
`<path>` is the `.tmp`" (design/SPEC_gui_save_load_v0.md@afdc2623:L129), for the first save and later ones
alike. The row calls `OpenFile::create` (save_file.rs@afdc2623:L1235), which returns `CreateError`
(`TmpError::InTheWay(e) => CreateError::TmpInTheWay(e)`, crates/refugium-view/src/saveload/file.rs@afdc2623:L414);
`matches!(r, Err(SaveError::TmpInTheWay(_)))` would not compile there. Both variants show the same T17 naming
the `.tmp` (model.rs@afdc2623:L293 and L637), and the later-save arm is pinned by
`slp1_tmp_in_the_way_t17_names_it` (`session.begin_save` at save_file.rs@afdc2623:L3309). The builder's pin
is right; the review's text was a slip.

G. design/FOLLOWUPS.md, entry `## saveload-whole-diff-r2s2-m1`, old:
   ```
   - Owed: slp1_tmp_symlink_refused (save_file.rs near L1236) asserts only `r.is_err()`, so a symlink `.tmp` giving `SaveError::Write` instead of `TmpInTheWay` passes; pin it with `matches!(r, Err(SaveError::TmpInTheWay(_)))`.
   ```
   new:
   ```
   - Owed: slp1_tmp_symlink_refused (save_file.rs near L1236) asserts only `r.is_err()`, so a symlink `.tmp` giving `CreateError::Write` instead of `TmpInTheWay` passes; pin it with `matches!(r, Err(CreateError::TmpInTheWay(_)))` (the row calls `OpenFile::create`; the review wrote `SaveError`, corrected by architect-saveload-p2-stops).
   ```
Plan: no change. Its DISP line says only "pins TmpInTheWay" (design/PLAN_gui_save_load_v0.md@afdc2623:L902).
The source review report (design/agent-reports/whole-diff-saveload-r2-s2.md@afdc2623:L311) is a record and stays as written.

## 4. The builder's own choices (report item 3; build-saveload-p2.md@afdc2623:L32)

### 4a. SPEC_ui §10.3 wording: RATIFIED as written
design/SPEC_ui_refugium_wallet.md@afdc2623:L5437-L5450. Counted against the text: (1) save files with
`<name>.lock`/`<name>.tmp`, (2-4) the three holder-picked text files, (5) the scan record, (6) `cookie-paths`,
(7) `last-save-path` with `last-save-path.tmp`: seven, so "exactly seven kinds of file" is right (P1d's "six"
already counted save files as their own kind). SL-E9 gives the content, "from phase 2 `last-save-path` (and its
`.tmp`) in the config folder" (design/SPEC_gui_save_load_v0.md@afdc2623:L534); the builder's clause carries
both names, "the same folder" (Refugium's config folder, named earlier in the sentence) and a cite of §SL-8.
SL-E9 lists it inside the fifth kind's sentence; listing it as its own kind beside `cookie-paths` is the
clearer reading and changes no fact. "Stores nothing between sessions but ... and the last save file's path" is
true from P2 and needed (it is stored between sessions). "None holds a secret" stays true: SL-8 accepts the
existence disclosure as a secret-rule conflict (design/SPEC_gui_save_load_v0.md@afdc2623:L330-L331, §SL-18 item 8), and secret handling never gates.
No replacement text.

### 4b. Format `<path>\n`; reader takes a missing line end and `\r\n`: RATIFIED
SL-8 says "one UTF-8 line" (design/SPEC_gui_save_load_v0.md@afdc2623:L327); `format!("{text}\n")` (crates/refugium-view/src/saveload/last.rs@afdc2623:L47)
is that, and `str::lines` (last.rs@afdc2623:L24) strips `\n` and `\r\n`. Accepting more than is written costs nothing.

### 4c. Empty, unreadable, non-UTF-8, or a path no longer a regular file: SL-3's start: RATIFIED
SL-8: "when that file still exists, else as §SL-3 says" (design/SPEC_gui_save_load_v0.md@afdc2623:L323-L324). A folder now at the path is not "that
file"; `is_regular_file` after `resolve` (last.rs@afdc2623:L26-L30) is the right test.

### 4d. A path that cannot be one line, and a failed write: REPLACED (must-decide, ruled)
The builder keeps the old line (last.rs@afdc2623:L39-L41 return early; L48-L50 drop the error), and the row
pins it: "keeps the old line" (save_file.rs@afdc2623:L3805-L3812). Then the next Open dialog starts at an OLDER
file than the last one this computer opened. SL-8 gives exactly two starts: the last file, else SL-3's start.
An older file is neither, so this is holder-visible behaviour outside SL-8. **Ruling:** a last file that cannot
be kept removes `last-save-path` (best effort, through `FileOps::remove`), silently, never failing the save or
open. Silence stays (no text exists; a new one would be a STOP). **Grade proposed: Minor** (the field is a
prefill the holder sees in full before pressing Open; nothing is written to or lost from any save file).
The two-windows race on `last-save-path.tmp` (`write_tmp` removes another window's `.tmp`; its doc comment
assumes the window holds a lock, file.rs@afdc2623:L304-L308) can, with this ruling, end in no record
(SL-3's start), never a wrong one: Nit, no action.

H. crates/refugium-view/src/saveload/last.rs, old (L33-L51, the whole `write` fn and its doc comment):
   ```
   /// Make `path` the last file. A path that is not UTF-8 or holds a line end
   /// cannot be one line, so it is not kept.
   pub(super) fn write(svc: &SaveServices, path: &Path) {
       let Some(app) = config_dir(ConfigOs::this(), &svc.env) else {
           return;
       };
       let Some(text) = path.to_str().filter(|t| !t.contains(['\n', '\r'])) else {
           return;
       };
       if std::fs::create_dir_all(&app).is_err() {
           return;
       }
       let target = app.join(FILE);
       let tmp = tmp_path(&target);
       let line = format!("{text}\n");
       if write_tmp(svc, &tmp, line.as_bytes()).is_ok() {
           let _ = finish_rename(svc, &tmp, &target);
       }
   }
   ```
   new:
   ```
   /// Make `path` the last file. A path that is not UTF-8 or holds a line end
   /// cannot be one line, so it is not kept. A last file not kept removes the
   /// old line: SL-8 starts at the last file or at SL-3's start, never at an
   /// older file.
   pub(super) fn write(svc: &SaveServices, path: &Path) {
       let Some(app) = config_dir(ConfigOs::this(), &svc.env) else {
           return;
       };
       let target = app.join(FILE);
       let tmp = tmp_path(&target);
       let kept = path
           .to_str()
           .filter(|t| !t.contains(['\n', '\r']))
           .is_some_and(|text| {
               std::fs::create_dir_all(&app).is_ok()
                   && write_tmp(svc, &tmp, format!("{text}\n").as_bytes()).is_ok()
                   && finish_rename(svc, &tmp, &target).is_ok()
           });
       if !kept {
           let _ = svc.ops.remove(&target);
       }
   }
   ```
   Also the module doc comment, last.rs L5-L6, old: `//! dialog never uses it. A failure to read or write it is silent: it is a` / `//! convenience, and the work it follows has already succeeded.`
   new: `//! dialog never uses it. A failure to read or write it is silent (a failed` / `//! write removes the old line): it is a convenience, and the work it follows` / `//! has already succeeded.`
   (The doc-comment edit is in the patch; fmt and clippy were rerun after it, rc 0.)
I. crates/refugium-view/tests/save_file.rs, in `slp2_last_file_written_atomic`, old:
   ```
       // A settings file that cannot be written does not fail the open, keeps
       // the old line and leaves no .tmp.
       journal.refuse_last.store(true, Ordering::SeqCst);
       open_closed(&svc, &b);
       assert_eq!(
           fs::read_to_string(&last).unwrap(),
           format!("{}\n", text_of(&a))
       );
       assert!(!tmp.exists());
   }
   ```
   new:
   ```
       // A settings file that cannot be written does not fail the open, leaves
       // no .tmp and removes the old line: the Open dialog starts at the last
       // file or at SL-3's start, never at an older file (SL-8).
       journal.refuse_last.store(true, Ordering::SeqCst);
       open_closed(&svc, &b);
       assert!(!last.exists(), "the old line is removed");
       assert!(!tmp.exists());
       // A path that cannot be one line is not kept, and removes the old line.
       journal.refuse_last.store(false, Ordering::SeqCst);
       open_closed(&svc, &a);
       assert!(last.exists());
       if cfg!(unix) {
           save_closed(&svc, &dir.join("two\nlines.dat"));
           assert!(!last.exists(), "the old line is removed");
       }
   }
   ```
RED rows (`-E 'test(=slp2_last_file_written_atomic)'`), pasted:
- unmodified afdc2623 code, test change I only:
  ```
        FAIL [   0.080s] (1/1) refugium-view::save_file slp2_last_file_written_atomic
    thread 'slp2_last_file_written_atomic' (496632) panicked at crates/refugium-view/tests/save_file.rs:3832:5:
    the old line is removed
  ```
  (save_file.rs:L3832 of the scratch tree is the write-failure assert.)
- with H, plant: `if path.to_str().is_none_or(|t| t.contains(['\n', '\r'])) { return; }` inserted before
  `let target = app.join(FILE);` (the one-line case keeps the old line again):
  ```
        FAIL [   0.091s] (1/1) refugium-view::save_file slp2_last_file_written_atomic
    thread 'slp2_last_file_written_atomic' (498706) panicked at crates/refugium-view/tests/save_file.rs:3840:9:
    the old line is removed
  ```
- with H, no plant: `PASS [   0.086s] (5/5) refugium-view::save_file slp2_last_file_written_atomic`, and
  `sl2_last_file`, `slp2_save_dialog_ignores_last` pass (run5.log).

### 4e. The app-data folder created when the first save went elsewhere: RATIFIED
SL-8 puts the file "in the app-data folder" (design/SPEC_gui_save_load_v0.md@afdc2623:L326-L327), which needs the folder. SL-3's "it creates no other folder"
(design/SPEC_gui_save_load_v0.md@afdc2623:L165-L166) is about the save path's own folder. The scan record creates the same folder. The
`std::fs::create_dir_all` call skips the `FileOps` seam; no failure test reaches it. Nit, no action.

### 4f. Which path is stored: RATIFIED
First save: `typed_path` (home-joined when relative, otherwise as typed; model.rs@afdc2623:L246, L259-L263).
Open: the path `press_open` resolved (model.rs@afdc2623:L419-L447), which differs from the typed path only when
the typed path is itself a symbolic link. SL-2 says "every text that names the open file names that file"
(design/SPEC_gui_save_load_v0.md@afdc2623:L142), and Q2 rejected keeping both paths (architect-saveload-whole-diff-r1.md@afdc2623:L34). The next
session's field names the file opened: consistent. T10 alone keeps the typed path (item 1).

### 4g. Written on the worker after Ok, so also for an open that ends in T14: RATIFIED (must-decide, ruled)
After an open that ends in T14 (the file is decrypted, then holds no Create draft this version reads), the next
Open dialog starts at that file. SL-8 says "the last save file this computer opened" (design/SPEC_gui_save_load_v0.md@afdc2623:L323), and SL-2's
"Opening" has one failure, T13; a T14 file was opened. Writing only after the install would put the write on
the event loop (or need a second job) for a case reachable today only by a file from a later build. That file is
also the one a holder who updates Refugium wants next. Recorded in the plan (J) so P3 to P5 do not re-open it.

### 4h. Plan and FOLLOWUPS text (with items 1 to 3)
J. design/PLAN_gui_save_load_v0.md, "### P2 Last file", old:
   `missing file falls back to SL-3's start. Earlier rows it changes: \`slp1_residual_writes_named\` (its expected set gains \`last-save-path\`, SL-8).`
   new:
   `missing file falls back to SL-3's start. Settled by architect-saveload-p2-stops: the line is \`<path>\` and a line end (a missing line end or \`\r\n\` is read too); an empty, unreadable or non-UTF-8 file, or a path that no longer names a regular file, gives SL-3's start; the first save stores the typed path made absolute, the open the path it opened (a path that is itself a link resolved, SL-E20); it is written on the worker after \`OpenFile::create\` or \`OpenFile::open\` returns Ok (an open that then ends in T14 counts: the file was opened); a path that cannot be one line, or a write that fails, removes \`last-save-path\` (never an older file), silently and without failing the save or open; the app-data folder is created for it. Earlier rows it changes: \`slp1_residual_writes_named\` (its expected set gains \`last-save-path\`, SL-8), \`slp1_symlinked_file_texts\` (r2s2-m4: the target removed during the Open gives T10 naming the link) and \`slp1_draft_load_drops_old_mint\` (r2s2-n1: a load keeps \`mints_minted\`).`
   Same file, Rows table (design/PLAN_gui_save_load_v0.md@afdc2623:L661), old:
   `| \`slp2_last_file_written_atomic\` | After a first save and after an open, last-save-path holds the path as one UTF-8 line, written by tmp, flush, rename; no .tmp remains | a plain write |`
   new:
   `| \`slp2_last_file_written_atomic\` | After a first save and after an open, last-save-path holds the path as one UTF-8 line, written by tmp, flush, rename; no .tmp remains; a write that fails, or a path that cannot be one line, removes it | a plain write, or an older file kept as the last |`
   Same file, DISP (design/PLAN_gui_save_load_v0.md@afdc2623:L905), old: `(T10 names the typed path when the link target is removed during the Open; FOLLOWUPS saveload-whole-diff-r2s2-m4)`
   new: `(T10 names the typed path when the link target is removed during the Open; row slp1_symlinked_file_texts gains the case; FOLLOWUPS saveload-whole-diff-r2s2-m4)`
   Same file, DISP (design/PLAN_gui_save_load_v0.md@afdc2623:L907), old: `(a row for mints_minted carried on load; FOLLOWUPS saveload-whole-diff-r2s2-n1)`
   new: `(a row for mints_minted carried on load: slp1_draft_load_drops_old_mint gains it; FOLLOWUPS saveload-whole-diff-r2s2-n1)`
K. design/FOLLOWUPS.md (each anchor includes its heading, so it is unique):
   - `## saveload-whole-diff-r2s2-m4` block: `- Status: deferred-minor` -> `- Status: closed (GREEN P2)`.
   - `## saveload-whole-diff-r2s2-n1` block: `- Status: deferred-minor` -> `- Status: closed (GREEN P2)`, and
     old `- Owed: D4: \`mints_minted\` is not carried on load (draft.rs:324-327) and nothing tests it; the effect is scroll-only.`
     new `- Owed: D4: the mutant that drops \`mints_minted\` on load (draft.rs:325, \`m.mints_minted = self.mints_minted\`) survives because nothing tests it; the code carries it; the effect is scroll-only.`
   (In the rendered markdown above, `\`` is a literal backtick; the patch file has the exact bytes.)
Gate on the scratch tree with A to K (except the doc-comment line): `FOLLOWUPS=design/FOLLOWUPS.md bash
scripts/plan-saveload-gate.sh static` rc 0, `ok FOLLOWUPS: 58 entries dispositioned, 9 closing lines`,
`RESULT: 0 failure(s)`; `plan-saveload-check.py --after P2` (SL_BASE_REV as the gate sets it): `ok post-state
checks after P2`, `RESULT: 0 failure(s)`.

Commit shape for the builder: one RED commit (E, F, I; the RED output above is the proof; F is a row
extension whose RED is the D4 plant, since the code already carries it), then one GREEN commit (A to D, H, J,
K, G). The P2 rows' FILTERs are unchanged, so `red P2` / `green-group P2` still run the same four rows.

### No finding
`OpenDialog::new` now reads `last-save-path` and stats its path on the event loop (via
`SaveSession::press_open`); `press_open` already stats, resolves and lock-probes there since P1
(model.rs@afdc2623:L407-L436). Same class, not new.

## 5. CI note (one line)
Not a ci.yml quirk: `linux` and `policy` have the same `if:` as the `xvfb` and `regtest` jobs that ran
(.github/workflows/ci.yml@afdc2623:L216, L341, L380, L417), `windows`'s `if:` is true for `workflow_dispatch`
(ci.yml@afdc2623:L257), and the 11 earlier dispatch runs each created all six jobs (gh API, `jobs?filter=all`), so 42671202303
is a one-off job-creation failure on GitHub's side and needs no FOLLOWUP; but the native `windows` job has now
run on NO P2 head (the draft PR run skips it), so the fold head needs a fresh `gh workflow run ci.yml --ref
build/saveload-p2` showing `windows` green before the build gate counts as met.

## Rulings, in one place
1. r2s2-m4: fix in P2. `OpenDialog` keeps the typed path, and T10 in `finish` names it (A to D). The row is an
   extension of `slp1_symlinked_file_texts` (E). RED seen on afdc2623, GREEN with the fix.
2. r2s2-n1: no code change. The row is an extension of `slp1_draft_load_drops_old_mint` (F). RED by the D4
   plant, passes unplanted.
3. r2s2-m1: `CreateError::TmpInTheWay` is right. Only the FOLLOWUPS text changes (G). The plan needs no change.
4. Builder's choices: 4a, 4b, 4c, 4e, 4f ratified; 4g ratified as a must-decide (an open ending in T14 still
   records the file); 4d replaced: a last file that cannot be kept removes `last-save-path` (H, I), new Minor.
   Plan and FOLLOWUPS edits (J, K) record all of it.
5. CI: not a ci.yml quirk; no FOLLOWUP needed. The native `windows` job is still owed on the fold head (a fresh
   dispatch run).

Open questions: none (every point the brief raised is ruled above).

## Essential files
- /scratch/cache/architect-saveload-p2/p2-stops-fold.patch (the whole fold A to K, applies clean to afdc2623)
- crates/refugium-view/src/saveload/last.rs@afdc2623:L1-L51
- crates/refugium-view/src/saveload/model.rs@afdc2623:L340-L360, L403-L490
- crates/refugium-view/tests/save_file.rs@afdc2623:L3044-L3053, L3321-L3341, L3769-L3815
- design/PLAN_gui_save_load_v0.md@afdc2623:L356-L360, L661, L902-L907
- design/FOLLOWUPS.md@afdc2623:L4239-L4285
- design/SPEC_gui_save_load_v0.md@afdc2623:L321-L331

Counts: Critical 0, Important 0, Minor 1 (4d, last file not kept leaves an older file), Nit 2 (two-window
`.tmp` race, `create_dir_all` outside the FileOps seam); rulings 5 (m4 fix+row, n1 row, m1 text, 7 builder
choices: 6 ratified 1 replaced, CI no FOLLOWUP); RED rows run 4 (m4 head, n1 plant, 4d head, 4d plant); open
questions 0.
