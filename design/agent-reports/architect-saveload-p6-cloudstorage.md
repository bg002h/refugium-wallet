architect saveload-p6-cloudstorage: 1 answered; 0 prior rulings changed

Question: how Brian's 2026-11-10 ruling "Add CloudStorage" (whole-diff P6+P7 s1 M2) enters §SL-12 /
SL-E25, with exact fold texts. Head c20392a. Nothing is Critical or Important. One Minor about the gate is
recorded below; it is outside this ruling.

## Answer: `CloudStorage` becomes one more listed name, checked under SL-E25's rule unchanged

The edge decisions:
- **What matches.** Any path piece equal to `CloudStorage` matches. The rule does not need the
  `Library/CloudStorage` sequence and does not test for the home folder. SL-E25 (spec L552) checks each piece
  on its own and forbids joining a home folder, so a "under the home dir" test cannot be written without
  reversing SL-E25. `Mobile Documents` (iCloud's folder under `~/Library`) is already listed as a single
  piece, so this has the same shape. A stray `CloudStorage` folder elsewhere costs one wrong amber line
  (SL-E25's own Why). It was a tie between the two rules, and the single name keeps the spec smaller.
- **Symlinks and relative paths.** These follow SL-E25 with no change: pieces are taken as typed and nothing
  is resolved. `~/Library/CloudStorage/...` and `CloudStorage/w.dat` match. A link with another name that
  points into CloudStorage does not match, because the check reads only the path.
- **Case.** ASCII case is ignored, like every listed name. APFS is case-insensitive by default, so
  `cloudstorage` is the same folder. On a case-sensitive volume a wrong match costs one line. Unicode case
  folding is not applied (`Cloudſtorage` gives none), the same as the existing `Mobile Documentſ` row.
- **Non-macOS hosts.** The rule applies on every platform (SL-E25: "one rule a test runs on every
  platform").
- **`<component>`.** The leftmost-match rule is unchanged, so a path under CloudStorage shows
  `CloudStorage`, not `OneDrive-Personal` and not a later `My Drive`. Product question 1 below asks whether
  to change this.
- **T25's text.** No change. texts.rs:59-60 reads "This folder looks synced (<component>): a copy of the file
  may leave this computer." It names no kind of service. §SL-19's wording item ("§SL-12's sync-service
  folder names", spec L652) already covers the new name.
- **`OneDrive-` prefix.** Not added. Brian chose CloudStorage over M2's other option. The existing
  `OneDrive-Work` → none assertion in slp6_sync_component_list stays.

**Why.** Brian's priority order puts correct results first and the smallest spec second. M2 found that
macOS OneDrive (`~/Library/CloudStorage/OneDrive-<Org>`) gave no T25. One listed name closes that gap
without adding a second matching mechanism. SL-E27 is unused: I grepped every local and remote branch's
spec and found only SL-E24 (build/saveload-p3), SL-E25 and SL-E26. The cite anchor
`@origin/main:L447-L449` resolves at SL_BASE_REV 9565dc06, where SL-12's list sits at L447-L449.

**Fold needed: yes.** One commit applies `/scratch/cache/architect-saveload-p6-cloudstorage/ruling.diff`
(197 lines, sha256 297feb95200385a6e549b812559f70479c140d8d14105d50bdab430a3ebd6712). On the head,
`git apply --check` prints APPLIES. The diff holds exactly the texts below plus the new test, and it is
already rustfmt-clean.

## Exact texts (all in ruling.diff)

(1) Spec, a new line after the `- **SL-E26 ` line:
```
- **SL-E27 (Brian 2026-11-10, whole-diff P6+P7 s1 M2).** §SL-12's list (at design/SPEC_gui_save_load_v0.md@origin/main:L447-L449 "`pCloud Drive`, `MEGA` or `Sync`") gains `CloudStorage`, macOS's File Provider folder `~/Library/CloudStorage` (OneDrive-*, Google Drive, Dropbox, Box): a piece that is `CloudStorage`, without ASCII case, names a sync service as SL-E25 rules for every listed name: on its own, with no `Library` piece before it and no home folder joined, on every platform, as the path is typed; the leftmost-match rule is unchanged, so a path under it shows `CloudStorage` (before `OneDrive-Personal` or `My Drive`); T25's text is unchanged. Why: Brian, 2026-11-10: "Add CloudStorage"; macOS OneDrive's folder `OneDrive-<Org>` (no spaces around the dash) matched no listed name, so a holder saving there saw no T25; one listed name, like `Mobile Documents` (iCloud's folder under `~/Library`), keeps SL-E25's one piece-by-piece rule, and a wrong T25 costs one line.
```
Spec §SL-16 table, a new row after the "Architect P6 and P7 names" row:
`| Brian's CloudStorage ruling, whole-diff P6+P7 s1 M2 | Yes: SL-E27 |`.
Spec §SL-18 item 2: replace "SL-E25 is folded with phase 6 and SL-E26 with phase 7; both edit only this
spec." with "SL-E25 and SL-E27 are folded with phase 6 and SL-E26 with phase 7; all three edit only this
spec."

(2) Code, crates/refugium-view/src/saveload/model.rs:
- `const SYNC_SERVICES: [&str; 11]` becomes `[&str; 12]`.
- `"CloudStorage",` is inserted after `"Mobile Documents",`.
- The doc and section comments gain `SL-E27`: "The folder names SL-12 and SL-E27 list, …",
  "(SL-12, SL-E25, SL-E27)", and "// ---- the synced-folder warning (SL-12, SL-E25, SL-E27) ----…".

(3) RED row: a new `#[test] fn slp6_cloudstorage_folder()` in crates/refugium-view/tests/save_file.rs,
placed after `slp6_sync_component_list`.
- Matches: the three ASCII casings. `/Users/a/Library/CloudStorage/OneDrive-Personal/w.dat` and
  `…/GoogleDrive-a@example.com/My Drive/w.dat` give `CloudStorage`. `~/Library/CloudStorage/Box-Box/w.dat`,
  `CloudStorage/w.dat` and `C:\Users\a\CloudStorage\w.dat` give `CloudStorage`.
- Gives none: `CloudStorages`, `Cloud Storage`, `MyCloudStorage`, `Cloud\u{17f}torage`, and
  `/Users/a/Library/CloudStorage` (where CloudStorage is the file name).
- The full text is in ruling.diff.

(4) Plan and coverage:
- PLAN index row `| `slp6_cloudstorage_folder` | view | save_file | P6 |` after the
  `slp6_sync_component_list` index row.
- `FILTER P6 view save_file sl6_synced_warning slp6_sync_component_list slp6_cloudstorage_folder`.
- A P6 rows-table row for `slp6_cloudstorage_folder` (Expected / Catches as in the diff).
- `ERRATA SL-E27 P6` after `ERRATA SL-E26 P7`.
- The P6 section's "Owes SL-E25." becomes "Owes SL-E25 and SL-E27 (`CloudStorage` listed;
  `slp6_cloudstorage_folder`)."
- The `synced_component` bullet becomes "(SL-12, SL-E25, SL-E27; reads the text only)".
- Coverage TSV: the SL-12 line gains `,SL-E27,slp6_cloudstorage_folder`. A new SL-16 line reads
  `SL-16<TAB>Brian's CloudStorage ruling, whole-diff P6+P7 s1 M2 | Yes: SL-E27 |<TAB>SL-E27,slp6_cloudstorage_folder`.
- No FOLLOWUPS entry: the ruling is folded, not deferred.

## Run results (scratch worktree at c20392a, own CARGO_TARGET_DIR, cargo 1.92.0, inside `nix develop .# -c`)

RED: the final test with the head's model.rs,
`cargo nextest run --locked -p refugium-view --test save_file -E "test(/^slp6_|^sl6_/)"`, exit 100:
```
FAIL [0.004s] (1/3) refugium-view::save_file slp6_cloudstorage_folder
panicked at crates/refugium-view/tests/save_file.rs:4073:9:   left: None
PASS slp6_sync_component_list   PASS sl6_synced_warning
Summary 3 tests run: 2 passed, 1 failed, 90 skipped
```
GREEN with the fix, exit 0: `Summary 3 tests run: 3 passed, 90 skipped`.

Other checks with the fix:
- Full refugium-view: `599 tests run: 599 passed, 1 skipped`.
- `cargo clippy --locked -p refugium-view --all-targets -- -D warnings`: clean.
- `cargo fmt --all --check`: FMT_OK, after rustfmt reflowed the non-match array.

`FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-saveload-gate.sh static`: exit 0, `RESULT: 0 failure(s)`,
including:
- `index: 134 rows (52 TRACE)`
- `coverage: 123 units, every one mapped`
- `ERRATA: 26 errata, 13 GONE, 6 EDIT`
- `spec gate: cites 76, trace rows 52, errata 26, tests-that-change 9, stops left 0, build-impact slugs 9: 0 failures`

Plant: SL-E27's quote edited to "… or `Box`". `scripts/spec-saveload-gate.sh <planted>` exits 1 with
`FAIL cite: design/SPEC_gui_save_load_v0.md@origin/main:L447-L449 lacks "`pCloud Drive`, `MEGA` or `Box`"`.
The clean spec gives 0 failures.

The scratch worktree is removed. The hook blocks a recursive forced delete, so
`/scratch/cache/architect-saveload-p6-cloudstorage/target` is left for the coordinator to delete. The logs
are beside it.

## Minor (gate, outside this ruling)
- m1: plan-saveload-gate.sh:57-58 calls `scripts/spec-saveload-gate.sh` with no argument, so `SPEC=<file>
  … static` still runs the spec gate on the default spec. Its header (L12) lists SPEC among the honoured
  environment variables. Measured: with SPEC set to the planted spec, static passed (exit 0), while the spec
  gate run directly on that same file failed. The gate cannot fail on a planted SPEC. Proposed fix: pass
  `"$SPEC"` on both lines. File it as a follow-up for the plan gate's owner.

## Product questions for Brian (holder-visible; recommendations only, not ruled)
1. What should T25's `<component>` show under CloudStorage? Today it shows `CloudStorage` (the leftmost
   match). The alternative is the provider's folder that follows it (`OneDrive-Personal`,
   `GoogleDrive-<email>`). Recommendation: keep `CloudStorage`. No new rule is needed, it is still true, and
   the provider folder can carry an email address the holder may not want shown.
2. Should a stand-alone `OneDrive-<Org>` piece outside CloudStorage also match (M2's other candidate)?
   Recommendation: no, until someone finds a real macOS path where OneDrive lives outside CloudStorage.

## Essential files
- /scratch/cache/architect-saveload-p6-cloudstorage/ruling.diff:1-197
- crates/refugium-view/src/saveload/model.rs:165-201
- crates/refugium-view/tests/save_file.rs:3986-4064
- design/SPEC_gui_save_load_v0.md:444-453, 552-553, 604, 630
- design/PLAN_gui_save_load_v0.md:162-165, 419-423, 566-568, 587, 765-769, 878-880
- design/PLAN_gui_save_load_v0-coverage.tsv:79, 123
- scripts/plan-saveload-gate.sh:12, 57-58

Counts: 0 Critical, 0 Important, 1 Minor, 0 Nit; 2 product questions for Brian.
