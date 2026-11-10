architect saveload-p6p7-names: 11 answered; 0 prior rulings changed

# Architect ruling: save/load P6 and P7 names and edge cases

Brief: coordinator/briefs/architect-saveload-p6p7-names.md. Input: design/agent-reports/build-saveload-p6p7.md
(the STOP, items 1 to 11). Base 9b56651 (rw#97 head 34b9b5e plus the STOP report). This worktree is unchanged
apart from this report.

**Fold deliverable:** `/scratch/cache/architect-saveload-p6p7/tools/apply.py ROOT [--dry-run]`. It is an
anchored script: every anchor must match exactly once or it writes nothing. It adds a "Names for P6 and P7"
block before "## Rebase over S5", rewrites the P6 and P7 sections and four row cells, adds a D-11 note,
`ERRATA SL-E25 P6` and `ERRATA SL-E26 P7`, the spec's errata SL-E25 and SL-E26 after SL-E23, an SL-16 row,
SL-18 item 2's fold sentence and three coverage-tsv lines. The exact text is in the script; a Haiku folder
runs it. A dry run on this worktree gives `dry-run ok` for all three files. The anchors avoid P3's diff. P3's
SL-E24, if it lands, goes between SL-E23 and SL-E25.

## Answers (builder's item numbers)

1. **The pure check.** `pub fn synced_component(path: &str) -> Option<&str>` in `saveload::model`. Row
   `slp6_sync_component_list` calls it directly. Two companions: `pub fn weak_password(password: &str) -> bool`
   (`chars().count() < 12 || u8::from(zxcvbn::zxcvbn(password, &[]).score()) < 3`), which `slp7_weak_rule` calls,
   and a `SYNC_NAMES` constant, which stays private.
2. **Dialog accessors.** One per warning, following `save_reason` and `message`:
   `SaveDialog::synced_warning(&self) -> Option<String>` returns T25 filled (owned, because it is filled), and
   `SaveDialog::weak_warning(&self, network: mr_codec::api::Network) -> Option<&'static str>` returns T26 or
   T27. Neither reads `busy` or `message`, and neither changes `save_enabled`, `save_reason` or `press_save`.
   SL-12 and SL-13 say "blocks nothing", so nothing gates.
3. **The network is an argument.** mr-gui does not hold a network value today: `grep NETWORK crates/mr-gui/src`
   finds nothing. Create's network is `refugium_view::create::run::NETWORK` (`create/run.rs:17`, `Network::Signet`,
   used at `run.rs:202`), and Restore's is `restore::check::NETWORK` (`check.rs:20`). Both are of type
   `mr_codec::api::Network`. The mr-gui handler passes `create::run::NETWORK`, so there is no new field and no
   conversion, and the rows pass `Network::Main` directly. Rejected options:
   - a `SaveDialog::new` parameter or a `SaveServices` field: plumbing through every constructor and every test `services()`;
   - the view's `network::Network`: it needs a conversion that does not exist;
   - reading `create::run::NETWORK` inside the dialog: the row could then never reach T27.
4. **Slint.**
   - The bridge gains `pure callback save-to-warning(string) -> string` and `pure callback password-warning(string) -> string`. Each returns `""` for none.
   - `save_load::wire` sets them beside `names-a-file`, using the same probe-`SaveDialog` pattern (`save_load.rs:92-96`). This is needed because the fields are bound in Slint and the model only sees them at press time (`save_load.rs:282-284`).
   - Element ids: `SlSaveDialog::synced-line`, an `if … : synced-line := Text` right under the "Save to" `GuardedField`, and `SlSaveDialog::weak-line`, right under "Password again" and above T3's line. Both use `Theme.amber` (the dialog's ground is `Theme.panel`, which `dashboard_contrast.rs:60` already checks amber text on at 4.5).
   - Rows read the line through `common::text_items` (text and `color`, `tests/common/mod.rs:245`).
   - `save-warning` is already T3 (`save_dialog.slint:18`), so the names avoid it.
5. **Texts.** Only `T25`, `T26` and `T27`, appended after `T29`. `slp1_texts_match_spec`'s list gains the three
   pairs after `("T29", T29)`. T22, T23, T24 and T28 belong to P3 and P5. Running `slp1_texts_match_spec` with the
   three added passes, which confirms the spec's words.
6. **What a folder component is (SL-E25).**
   - The field's text as typed: no home folder joined, no `~`, `.` or `..` resolved, nothing trimmed.
   - It is split at both `/` and `\` on every platform, and the last piece (the file name) is never checked.
   - `/a/Dropbox` therefore gives none and `/a/Dropbox/` gives `Dropbox`, and an empty path gives none.
   - Matching is ASCII-caseless, because every listed name is ASCII. Note that `"\u{212A}"` (Kelvin) stays unmatched.
   - Why: one rule that runs on Linux CI for Windows paths. A false T25 on a Unix folder name containing `\` costs one line. A missed Windows path is the case the warning exists for.
7. **Which `<component>` (SL-E25).** The path's own spelling: the `OneDrive - ` prefix rule has no listed full
   name to show, so only the path's spelling can fill it. When several pieces match, the first from the left wins:
   the outer folder is the service's own (`Google Drive/My Drive`, `Dropbox/…/Sync`).
8. **When T25 shows.** Whenever the text matches, whatever else the dialog shows (busy, a message). SL-12 says
   "While". There is no exception for the start path. An app-data path under a synced home folder is a true
   warning.
9. **zxcvbn (SL-E26).**
   - Score and length are both taken on the text as typed, never on its NFKD form. SL-13 states the rule on the "Password" field, and NFKD is only §SL-2's key step.
   - No user inputs, so that D-11's pair is reproducible.
   - `zxcvbn("")` returns `Score::Zero` without panicking in 3.1.1 (`lib.rs:149-160`), so empty is weak.
   - Correction to the STOP report: the Save dialog does **not** disable Save for an empty password. `save_enabled` checks only the path (`model.rs:223-225`), so an empty password saves, and T26 must show for it.
   - "Password again" is not checked.
   - Networks other than Signet show T27: T26 names Signet, while T27 is true everywhere. This case is unreachable in v0.
10. **Shown at opening.** Yes. SL-13's "While … shorter than 12" covers the empty field, and the GUI probe shows
    T26 at the opening.
11. **Crate.** `zxcvbn = { version = "3.1.1", default-features = false }` (MIT, rust-version 1.66) in
    `crates/refugium-view/Cargo.toml`, which is where P1a put its crates (`Cargo.toml:38-46`), not the root.
    The plan's P7 Files line said "root `Cargo.toml`"; the fold corrects it (Minor). It adds 10 crates to
    `Cargo.lock`. `bash scripts/deny.sh` with it passes: `advisories ok, bans ok, sources ok`, and the only
    warnings are the two existing yanked ones (async-executor, clipboard-win). D-11: a pair exists in 3.1.1
    (`correcthorse` scores 2 and `horsestaple9` scores 3, both 12 scalars), so there is no STOP. The builder
    still writes the scores in the test.

## Run what you ruled

The scratch copy is a `git archive` at /scratch/cache/architect-saveload-p6p7/src. It uses
CARGO_TARGET_DIR /scratch/cache/architect-saveload-p6p7/target and toolchain 1.92.0.

- **refugium-view stub and probe** (`arch_p6p7_probe`, scratch only, appended to `tests/save_file.rs`). Command:
  `cargo nextest run --locked -p refugium-view --test save_file -E 'test(=arch_p6p7_probe) | test(=slp1_texts_match_spec)'`.
  Result: `PASS arch_p6p7_probe` and `PASS slp1_texts_match_spec` (log probe.log). Measured:
  `SCORE éQ7#vK9!pZ2 chars=11 bytes=12 score=4 weak=true`, `QQ7#vK9!pZ2x chars=12 score=4 weak=false`,
  `correcthorse chars=12 score=2 weak=true`, `horsestaple9 chars=12 score=3 weak=false`.
- **Plants** (plant.sh, each a one-line edit to `model.rs`). The probe passes on the base, fails under every
  plant, and passes again once restored:
  `base exit=0`; `bytes`, `nfkd`, `le12`, `score2`, `lastmatch`, `filename`, `slashonly`, `substring`,
  `listedspelling` and `nonsignet` each `exit=100 panicked at …save_file.rs:<line>`; `restored exit=0`.
  The first `nfkd` plant did not compile (exit 101). It was rewritten and then failed at line 3977, the
  `é` assert.
- **mr-gui**:
  - `nix develop .# -c cargo check --locked -p mr-gui --tests` exits 0.
  - The GUI probe `arch_p6p7_gui_probe` passes, and so does `slp1_gui_save_flow` (gui-probe.log):
    - T26 is amber at the opening.
    - T25 is amber at y=19887, below "Save to" at 19829.
    - T26 is at 20053.
    - A strong password hides T26.
    - A weak password with a Dropbox path still writes the file.
  - No GUI plant was run (for example amber replaced by `Theme.text`). The phase review owns that.
- **Gate.** A scratch `git worktree` at 9b56651 with apply.py applied ran
  `FOLLOWUPS=design/FOLLOWUPS.md nix develop .# -c scripts/plan-saveload-gate.sh static` and gave
  `RESULT: 0 failure(s)`. Key lines:
  - `ok   coverage: 122 units, every one mapped`
  - `ok   ERRATA: 25 errata, 13 GONE, 6 EDIT`
  - `ok   spec gate: cites 75, trace rows 52, errata 25, … 0 failures`
  - `ok   spec gate self-test`
  - all 13 red proofs ok

  Logs are at /scratch/cache/architect-saveload-p6p7/tools/gate-static.log and deny.log. The worktree has been
  removed (`git worktree list` no longer shows it).

## Fold needed

Yes. One Haiku fold runs `python3 -I /scratch/cache/architect-saveload-p6p7/tools/apply.py <worktree>` and then
the gate's `static` mode. The fold is not covered for: code, which the build writes (the stub bodies in
src/crates/refugium-view/src/saveload/model.rs are a valid reference, not a mandate), and FOLLOWUPS (no new
entry). Open question for the coordinator, not a product point: if P3 lands first and also edits SL-18 item 2's
sentence, the anchor `SL-E17 to SL-E23 edit only this spec).` may move. A re-run that fails names the anchor.

## Essential files

- /scratch/cache/architect-saveload-p6p7/tools/apply.py:1-116 (the whole fold)
- design/PLAN_gui_save_load_v0.md:384-392 (P6, P7), 724-738 (rows), 253-255 (D-11)
- design/SPEC_gui_save_load_v0.md:444-462 (SL-12, SL-13)
- crates/refugium-view/src/saveload/model.rs:168-245 (SaveDialog)
- crates/mr-gui/src/save_load.rs:85-100 (wire, names-a-file probe)
- crates/mr-gui/ui/round/save_dialog.slint:10-50, 98-147
- crates/refugium-view/tests/save_file.rs:3374-3410 (slp1_texts_match_spec)
- /scratch/cache/architect-saveload-p6p7/src/crates/refugium-view/src/saveload/model.rs:300-360 (stub bodies)

Counts: 0 Critical, 0 Important, 1 Minor (the P7 Files line names the root Cargo.toml; folded), 0 Nit; 11 answered, 0 prior rulings changed, 2 errata (SL-E25, SL-E26), 10 plants all caught; 0 commits, 0 pushes.
