# Plan: W-14 stage 4 (mr root step-1 move, mr-gui Sitting build)

Status: SLIM plan for `design/SPEC_w14s4_root.md` (rw#89, architect STOP rulings in S4-21). Models:
`design/PLAN_w14s2_s6.md` and `scripts/plan-w14s2-s6-gate.sh`. No code blocks: every command is printed
inline and is run by the gate or by the step that names it. Two repos, one implementer each: Part A is
the mr (mnemonic-refugium) PR, Part B is the refugium-wallet (rw) PR. Part B starts only after Part A is
merged (its merge commit is the new `mr-codec` rev). Test functions carry their row names exactly. Every
Rust command: `PATH=$HOME/.cargo/bin:$PATH`, `--locked`, `cargo nextest run`, never `--release`
(`cargo --version` must say 1.92.0 or the repo's pin). Mutation gate: `mutation-gate.sh <wt> <base>`, for
mr-gui with `--features sitting` and `MUTATION_GATE_JOBS=2`; nextest `-j 8`.

## Base assumptions

- The spec is the one at rw#89 (its text is the plan's source; the checker reads it from this worktree).
- mr base `08b6ccb7` (the spec's `mr-rev`); Part A branches from mr master at or after it. Slint 1.18.1,
  Rust 1.92.0. The rw base is `a7fbb7e` plus rw#89.
- `scripts/w14s4-spec-gate.sh` exists on the rw branch and passes (`MR` = an mr built at `08b6ccb7`).
- mr-codec has no feature, ever (S4-4, MD13 (c)); the `mr-gui` crate gets `sitting = []` and nothing else.
- mr's integration tests are ONE binary, `codec_tests` (`crates/mr-codec/tests/all.rs`, `autotests =
  false`): a new test file needs a `#[path]` module line in `all.rs`, and the test's name gains the module
  prefix (`w14s4_root_texts::w14s4_app_root_texts_public`). Erratum PE-1 (below) corrects the spec's
  RED command for this.

## Architect rulings (design/agent-reports/architect-w14s4-plan-stops.md)

These bind as the spec does.

- **P1 (r2-m2): deleted.** When the root core cannot read a file, the Next that ran it deletes its own
  file and every later one, as on any refusal: the draws Next deletes `in/root-1.draws`,
  `in/root-1.passphrase` and `out/root-1.words`; the passphrase Next deletes `in/root-1.passphrase` and
  `out/root-1.words`. Files above it stay. The part shows S4-T27's form for the file and keeps its fields.
- **P2 (r2-m3): fall through (the spec as written).** A failure in step 2, a lock another app took first
  included, fails the place and the start goes on to the next place; only a lock found held in step 1
  shows S4-T32.
- **P3 (r3-m3): the paste row is expected to pass; its fallback is ruled.** Slint 1.18.1's text input
  replaces each LF with a space when it inserts text into a single-line field (i-slint-core 1.18.1
  `items/text.rs` L1962-L1963, reached from `paste` at L2100-L2116). If `w14s4_slint_paste_space` fails
  anyway, the build does not stop: the screen replaces each LF in a passphrase field's text with a space
  as the field is edited and sets the field's text to the result, so the field holds what the core gets;
  the row must then pass, and the B4 GREEN commit message says which of the two held. A CR is not
  replaced (Slint keeps it; FOLLOWUPS `w14s4-p3-pasted-cr`).

## STOP and report (do not choose) when
- The implementer finds a spec text, a gate output or this plan disagreeing with the code (a pub name,
  a line number, a count), a row that passes before its step (other than the GREEN-only row), or a mutant
  that survives.
- Any `mr` flag or printed text would change (it must not: the toolkit manual then has no lockstep edit).
- Part A's byte-identity check (A3) differs in any byte.

## Phases and step order

| Step | Repo | Does | Done when |
|---|---|---|---|
| A1 | mr | RED: add `crates/mr-codec/tests/w14s4_root_texts.rs` and its `#[path]` line in `tests/all.rs`; stub nothing | row `w14s4_app_root_texts_public` fails to compile (E0432), commit "RED" |
| A2 | mr | GREEN: move the items of S4-1 to `mr_codec::app::root`, add the two functions, mr-cli calls them, and lists input P as root fixture FGP (PE-2) | the row passes; whole mr suite passes unchanged |
| A3 | mr | byte-identity, docs, FOLLOWUPS: rerun the spec gate with `MR_BUILD_REV`; TRACE row; API inventory line; S4-E5 and `w14s4-note-errata` entries in mr FOLLOWUPS; the four older plan gates' doc step gets `-D warnings` (closes mr `plan-gate-cargo-doc-warnings`) | gate rows A-1 to A-7, A-H pass; `grep` of `app/root.rs` shows no file function; each older gate's doc line fails on a planted `<n>` |
| A4 | mr | full CI locally, mutation gate, PR; coordinator merges | merge commit named |
| B0 | rw | pin bump: `mr-codec` rev, `Cargo.lock`, `[patch]` miniscript equal to mr's, comment S4-E6; errata PE-1, PE-2 and PE-3 on the spec; mr's new `CreateRequest` field in `create_request_fields_exhaustive` and SPEC_ui §8.3 (PE-4) | build still passes without `sitting` |
| B1 | rw | `sitting` feature, `build.rs` switch, `ui/sitting.slint`, `texts.rs`, `sitting_build.rs` rows, `scripts/sitting-feature-check.sh` and its `--self-test`, CI edits (the `.github` change is inside this reviewed PR) | rows of group B1 RED then GREEN (`w14s4_sitting_binary_has_sitting_texts`: GREEN at B4, see B1); the check fails once on a scratch `default = ["sitting"]` |
| B2 | rw | file layer and the root cores (`sitting_root.rs` rows) | group B2 rows RED then GREEN |
| B3 | rw | the Sitting start: places, flock, dev/inode, removal on return, core wait, launcher wait | group B3 rows RED then GREEN |
| B4 | rw | S3 on screen (`sitting_screen.rs` rows), paste test | group B4 rows RED then GREEN; `w14s4_sitting_binary_has_sitting_texts` passes |
| B5 | rw | words view and close-asks | group B5 rows RED then GREEN |
| B6 | rw | errata S4-E7, S4-E8 in the plan and UI docs, WORDING pointer, catalog | check lines show the new text |
| B7 | rw | full CI, mutation gate with `--features sitting`, PR | gate `green` mode passes |

Within a group the order is: add the RED rows (each seen to fail with the printed command), then the
code, then GREEN, one commit each (RED commit message carries the failing output). A row that passes at
its RED commit stops the step (STOP).

## Implementer protocol

1. Worktree outside `/tmp` (Part A in mr: `/scratch/cache/w14s4-mr`, Part B in rw: `/scratch/cache/w14s4-build`).
2. For each group: write the group's rows, run the printed RED command, paste the failure into the commit
   message, then implement, then the group's GREEN command. Run each command once to a file and grep it.
3. mr-gui tests under `--features sitting` run with `cargo nextest run --locked -p mr-gui --features
   sitting --test <file> -E 'test(=<name>)' -j 8`. Tests that drive Slint use the testing backend and
   their own `settle` helper (helpers are per test file; `sitting_screen.rs` has its own).
4. Secrets: signet test seeds and the spec's inputs only; nothing in logs or messages; no model ids.
5. A new hand-written module carries `#![deny(clippy::unwrap_used, clippy::expect_used)]` and is under
   `feature = "sitting"`: `crates/mr-gui/src/sitting/mod.rs` starts with the inner attribute
   `#![cfg(feature = "sitting")]` and `lib.rs` gains the plain line `pub mod sitting;`
   (`scripts/check-unwrap-deny.sh` refuses any other `lib.rs` line); each use of it outside the
   module (the Sitting branch of `child::run_ui_child`) carries `#[cfg(feature = "sitting")]`.
6. Every test that touches a sitting directory uses a `tempfile`-style directory under `target/` (never
   `/run`); cores take the directory as `&Path`.

## Names the plan decides

The spec leaves these to the build; the plan fixes them so every implementer and reviewer agrees. They are
not product text.

- Module tree `crates/mr-gui/src/sitting/`: `mod.rs` (state, `run`), `texts.rs`, `files.rs`, `root.rs`
  (the cores), `dir.rs` (places, lock, removal), `screen.rs` (glue). Texts: `texts.rs` holds a `pub const` named
  like the spec's block id (`S4-T1` is `T1`) for every `gui` and `arch` block and for T11, T12 and X3
  (mr-cli's prompts, which mr-codec does not export), each equal to its block (a block of several lines
  is one `&str` joined by `\n`), under the `gui` blocks' provisional wording. No other text is copied:
  T5, T10 and T23 are `mr_codec::app::root::{NONE_WARNING, TOSS_RULE, ENGRAVE}`, T13 is
  `mr_codec::error::T22_ROOT_FORM`, T14 is `screen_fingerprint_line`'s line, T21 and T22 are
  `plate_letters_line`'s, T24 is `mr_codec::error::destroy_line()`, and R1 to R9 are the
  `mr_codec::Error` the core returns, shown as S4-7 and S4-8 say. The Sitting window gets every S4 text from
  Rust (these consts and mr-codec's), through `SittingBridge` or `SittingWindow` properties; no Sitting
  `.slint` file (`ui/sitting.slint`, `ui/sitting/*.slint`) holds an S4 text as a literal.
- The mr-gui `Io` (r1-m2, r3-m1): no new `Io` impl. The root core builds
  `mr_codec::app::io::ScriptedIo::new(<first>\n<second>\n)` from a `Zeroizing<String>` and reads its
  `stderr()` for the T13 line. `ask_root_passphrase(io, 1, X3 line 1, X3 line 2)` takes S4-X3's two lines
  (r1-n2).
- The core wait (r1-m3): the Sitting state holds a running-core count
  (`Arc<(Mutex<usize>, Condvar)>`) raised on the UI thread before `worker::spawn_blocking` and lowered
  by a guard value moved into the `work` closure whose `Drop` lowers it and calls `notify_all` (so a
  core that panics, or a thread that never starts, still lowers it), after the core's last file call,
  never in `done` (which is dropped once the event loop has ended); every lock uses
  `unwrap_or_else(PoisonError::into_inner)`, never `unwrap`. The count is `sitting::dir::CoreCount`
  (`Clone`): `CoreCount::spawn(&self, work, done)` raises it, wraps `work` with the guard and calls
  `worker::spawn_blocking`; `CoreCount::wait_idle(&self)` waits on the condvar until it is 0 (no timeout:
  a core ends with the file call it is in); `dir::remove_when_idle(&CoreCount, &Path)` calls `wait_idle`
  and then removes the directory. `w14s4_core_wait_on_exit` uses exactly these three. `worker::spawn_blocking` is unchanged. No carrier is added to a widely called function, so no
  call-site list is owed.
- Generation (r3-m2): a `u64` counter bumped by every edit; a core carries the value it started with,
  checks it equal immediately before writing `out/root-1.words`, and returns "dropped" otherwise; the part's
  Next stays disabled (`enabled: false`) until a dropped core has returned.
- The picked source is kept by a letters edit (r1-m5) and the next spec fold adds the words.
- Places (r2-m1 seam): `dir::start(places: &[PathBuf]) -> Result<Sitting, StartError>` takes the place
  list, so the tests pass two temp-dir places; the binary passes `[/run/refugium-sitting,
  $XDG_RUNTIME_DIR/refugium-sitting]` as S4-12 says. Launcher seam for the killed child: the existing
  `Supervised` trait (`crates/mr-gui/src/launcher.rs`).
- Test file names: `crates/mr-gui/tests/sitting_root.rs`, `sitting_screen.rs`, `sitting_build.rs`.
- Gate env names: `MR_REPO` (mr worktree), `MR_BUILD_REV`, `MR` (as the spec gate), `RW_BUILD` (the rw build
  worktree, for `build`/`green` modes).
- The rustdoc ratchet: rw's `cargo doc --no-deps` with `-D warnings` already fails at base (measured at
  `a7fbb7e`: refugium-view 66 errors, mr-gui 2, refugium-node 2; filed as `w14s4-rw-doc-baseline`). The
  gate holds the counts as `DOC_BASE_*` and fails when any crate's count is higher, or when rustdoc did
  not document the crate (a cargo error such as an unknown feature). mr-gui, the crate this stage edits,
  is documented with `--features sitting` and its base is 0: B1 fixes its two base errors. The doc gate
  for mr's Part A is plain `-D warnings` and must be clean.
- Every name below is fixed; any name NOT listed here and not used by a row (a private item, a field, a Slint
  sub-component or a bridge property no test reads, an extra `ui/sitting/*.slint` file imported by `ui/sitting.slint`)
  is the builder's choice and is not a STOP.
- `sitting/mod.rs`: `pub mod texts; pub mod files; pub mod root; pub mod dir; pub mod screen;`,
  `pub fn run() -> std::process::ExitCode` (called by `child::run_ui_child` after `select_backend`, under
  `#[cfg(feature = "sitting")]`; it is `run_with(&dir::default_places(std::env::var_os("XDG_RUNTIME_DIR").as_deref()), ..)`
  whose body makes the `SittingWindow`, calls `screen::open`, `arm_first_frame_signal(&window, true)` and runs it), and
  `pub fn run_with(places: &[PathBuf], body: impl FnOnce(&Result<dir::Sitting, dir::StartError>) -> ExitCode) -> ExitCode`
  (after `body` returns, an `Ok` sitting's directory goes through `dir::remove_when_idle`; then the lock drops). The
  removal row passes `ExitCode::SUCCESS` and `ExitCode::from(3)` (child.rs's private `START_FAILED`, unchanged).
- `texts.rs` also holds `pub const NOT_LETTERS: &str = "not a list of letters";` (S4-12's reason; the gate's
  texts check ignores extra consts).
- `texts.rs` also holds `pub const NOT_WORDS: &str = "not a list of 24 words";` (S4-10's reason); `root::words_view` returns `FileError::Read { path: <out/root-1.words>, reason: NOT_WORDS }`'s text when `split_whitespace()` gives other than 24 words.
- `files.rs`: `pub enum Part { Letters, Draws, Passphrase, Words }` (`Copy`, `Ord` in that order);
  `impl Part { pub fn path(self, dir: &Path) -> PathBuf }` (`in/root-1.letters`, `in/root-1.draws`,
  `in/root-1.passphrase`, `out/root-1.words`); `pub fn write_part(dir: &Path, part: Part, text: &str) -> Result<(), FileError>`
  (0600, truncated, whole); `pub fn read_part(dir: &Path, part: Part) -> Result<Zeroizing<String>, FileError>`;
  `pub fn delete_from(dir: &Path, part: Part)` (that part's file and every later one; a missing file is no error);
  `pub fn letters_text(mask: u16) -> String` (`none\n` for 0, else the set letters B … P joined by `,`, then `\n`);
  `pub fn letters_mask(text: &str) -> Result<u16, NotLetters>` (exactly one final LF and no other LF; before it,
  `none` gives 0, or a `,`-list whose every item is one byte `B`..=`P` gives `mask_of_letters` of the items; else
  `Err`); `pub struct NotLetters;` (`Display` = `texts::NOT_LETTERS`); `pub enum FileError { Write { path: PathBuf,
  reason: String }, Read { path: PathBuf, reason: String } }` whose `Display` is S4-T25's / S4-T27's form with
  `path.display()` (the reason is the `io::Error`'s text, or `NOT_LETTERS`).
- `root.rs` (the cores; each takes the sitting directory as `dir: &Path`):
  `pub struct LetterTicks { pub letters: [bool; 15], pub none: bool }` (`letters[0]` is B … `letters[14]` P);
  `pub struct Refusal { pub line: String, pub clear: bool }` (`clear`: the screen clears the part's field(s));
  `pub fn letters_next(dir, ticks: &LetterTicks) -> Result<u16, Refusal>` (S4-T6/T7 unwritten; else writes
  `letters_text(mask)` and returns the mask; a write failure is S4-T25 and `delete_from(dir, Part::Draws)`);
  `pub fn draws_next(dir, draws: &str) -> Result<(), Refusal>` (writes the draws file, adding LF when missing;
  failure as above with `Part::Passphrase`); `pub fn draws_core(dir, source: mr_codec::root::Source) -> Result<(), Refusal>`
  (worker; reads letters through `letters_mask` and draws, calls `root_from_draws`; any refusal, read failure included,
  does `delete_from(dir, Part::Draws)`; `clear` only for `RootDrawsNotMixed` and `RootPublished`);
  `pub struct Asked { pub passphrase: Zeroizing<String>, pub t13: Option<String> }`;
  `pub fn passphrase_next(dir, first: &str, again: &str) -> Result<Asked, Refusal>` (UI thread: `ScriptedIo`,
  `ask_root_passphrase(io, 1, X3 line 1, X3 line 2)`; S4-R9 is `clear: true` and `delete_from(dir, Part::Passphrase)`; on a
  match writes the passphrase file, failure as above with `Part::Words`);
  `pub enum RootOutcome { Made(RootMade), Refused(Refusal), Dropped }`, `pub struct RootMade { pub fingerprint: String }`;
  `pub fn root_core(dir, source: Source, still_current: &dyn Fn() -> bool) -> RootOutcome` (worker; reads the three
  files; a read failure is S4-T27 and `delete_from(dir, Part::Passphrase)`; `still_current()` false → `Dropped`, no
  write; a words write failure is S4-T25 and `delete_from(dir, Part::Words)`);
  `pub struct WordsView { pub words: Zeroizing<Vec<String>>, pub plate_line: String }`;
  `pub fn words_view(dir) -> Result<WordsView, String>` (the `Err` is the S4-T27 line).
- `dir.rs`: `CoreCount` is `#[derive(Clone, Default)]` with `pub fn new() -> CoreCount` and the plan's
  `pub fn spawn<T, W, D>(&self, work: W, done: D) -> Result<(), worker::WorkerError>` (bounds as `worker::spawn_blocking`)
  and `pub fn wait_idle(&self)`; `pub fn remove_when_idle(cores: &CoreCount, path: &Path) -> std::io::Result<()>`;
  `pub struct Sitting` (private fields: path, the locked `File`, a `CoreCount`) with `pub fn path(&self) -> &Path` and
  `pub fn cores(&self) -> &CoreCount`; `pub enum StartError { InUse(PathBuf), AllFailed(Vec<(PathBuf, std::io::Error)>) }`
  with `pub fn lines(&self) -> Vec<String>` (S4-T32 once, or S4-T31 once per place, `<path>` = `path.display()`);
  a place that fails with no OS error (a symlink or file there, the dev/inode check) carries
  `std::io::Error::from(std::io::ErrorKind::AlreadyExists)`; `pub fn default_places(xdg_runtime_dir: Option<&std::ffi::OsStr>)
  -> Vec<PathBuf>` (`/run/refugium-sitting`, then `<xdg>/refugium-sitting` when absolute);
  `pub fn start_with(places: &[PathBuf], hook: &mut dyn FnMut(&Path)) -> Result<Sitting, StartError>` (`hook(place)`
  after each lock, before the dev/inode check); `start(places)` is `start_with(places, &mut |_| {})`.
- `screen.rs`: `pub type CoreGate = std::sync::Arc<dyn Fn() + Send + Sync>;` (called on the worker at the start of
  `draws_core`'s and `root_core`'s work: a test blocks it to hold a core);
  `pub fn open(window: &SittingWindow, start: &Result<dir::Sitting, dir::StartError>)` and
  `pub fn open_with(window: &SittingWindow, start: &Result<dir::Sitting, dir::StartError>, gate: CoreGate)` (`Err`: the
  window shows `lines()` only; `open` uses a no-op gate).
- `ui/sitting.slint` (via `mr_gui::ui`): `export component SittingWindow inherits Window`; `export global SittingBridge`
  with `in-out property <int> cores-pending` (raised on the UI thread before each `CoreCount::spawn`, lowered in that
  core's `done`, a dropped result included; the tests' `settle` waits for 0; a part's Next is disabled while its core
  is pending). Element ids declared directly in `SittingWindow`: `letters-next`, `draws-next`, `passphrase-next`
  (tests: `ElementHandle::find_by_element_id(&w, "SittingWindow::draws-next")`). Every other control is found by its
  accessible label (S4-5 L224-L226); `_draws_field_unguarded` asserts no element of type `GuardedField` in the window.

## Deferred minors: disposition (every `w14s4-` follow-up)

Machine-read: one `DISP` line per `## w14s4-` entry of `design/FOLLOWUPS.md`, none extra.

DISP w14s4-bi-1 closed GREEN A2 (the move, A3 the byte-identity rerun)
DISP w14s4-bi-2 closed GREEN A3 (the API inventory line)
DISP w14s4-bi-3 closed GREEN A3 (S4-E5 in mr FOLLOWUPS)
DISP w14s4-bi-4 closed GREEN A3 (the `w14s4-note-errata` entry in mr FOLLOWUPS)
DISP w14s4-bi-5 closed GREEN B0 (rev, lock, comment, `[patch]` equality)
DISP w14s4-bi-6 closed GREEN B6 (S4-E7)
DISP w14s4-bi-7 closed GREEN B6 (S4-E8)
DISP w14s4-bi-8 closed GREEN B7 (groups B1 to B5 all green, mutation gate, full CI)
DISP w14s4-bi-9 closed GREEN B1 (the check, its self-test, the CI edits)
DISP w14s4-bi-10 closed this plan's gate commit (the four older mr gates are fixed in A3)
DISP w14s4-bi-11 closed this plan's gate going green (a TRACE row per S4-17 test is the row index)
DISP w14s4-bi-12 parked WORDING_REVIEW, coordinator at landing
DISP w14s4-bi-13 parked measured notes only; S4-16 closes the pipeline (B1), nothing else to build
DISP w14s4-m-cli-in-gui parked WORDING_REVIEW (verbatim reuse is ruled by architect Q2 (d))
DISP w14s4-m-slint-secrets parked the file-layer hardening item (Slint string copies are not zeroizable)
DISP w14s4-m-catalog-row applied the coordinator commit that accompanies this plan (catalog rows)
DISP w14s4-r1-m2-gui-io-methods applied "Names the plan decides" (`ScriptedIo`, no new `Io` impl)
DISP w14s4-r1-m3-core-wait applied B3 row `w14s4_core_wait_on_exit`
DISP w14s4-r1-m5-source-kept applied B4 leg of `w14s4_s3_change_drops_results`; the spec fold adds the words
DISP w14s4-r1-m6-sitting-core-dumps parked the file-layer hardening item (child.rs `TODO(plan A5)`)
DISP w14s4-r1-n1-red-row-use applied A1 (the test imports with `use`)
DISP w14s4-r1-n2-prompt-args applied "Names the plan decides" (S4-X3's two lines)
DISP w14s4-r2-m1-sitting-start-rows closed GREEN B3 rows `w14s4_sitting_dir_dev_inode`, `w14s4_removal_on_return`, `w14s4_launcher_waits_killed_child`
DISP w14s4-r2-m2-unreadable-file-delete applied B2 row `w14s4_unreadable_file_deletes` (ruling P1: deleted)
DISP w14s4-r2-m3-race-loser-text applied ruling P2 (spec kept; fall through)
DISP w14s4-r2-n1-removal-wording parked next spec fold (wording only; B3 row `w14s4_removal_on_return` builds the any-return behaviour)
DISP w14s4-r3-i1-write-failure-drop closed GREEN B2 rows `w14s4_write_failure_drops_later` and `w14s4_damaged_letters_file`
DISP w14s4-r3-m1-io-impl applied "Names the plan decides" (`ScriptedIo`)
DISP w14s4-r3-m2-stale-core-write applied B2 row `w14s4_stale_core_no_write` and the Next-disabled leg of `w14s4_s3_change_drops_results`
DISP w14s4-r3-m3-slint-paste applied B4 row `w14s4_slint_paste_space` (ruling P3: its fallback if it fails)
DISP w14s4-rw-doc-baseline parked a docs-cleanup stage: the gate ratchets refugium-view 66 and refugium-node 2; mr-gui is fixed in B1 (base 0, documented with `--features sitting`)
DISP w14s4-p3-pasted-cr parked next spec fold (a product point: a pasted CR stays in a passphrase field)
DISP w14s4-plan-r1-m1 parked W-14 s4 build (ITEM 10 should point at A3; text only)
DISP w14s4-plan-r1-m2 parked W-14 s4 build (stale deferred-minor status of `w14s4-m-catalog-row`)
DISP w14s4-plan-r1-m3 parked W-14 s4 build (build pin check accepts descendants of 08b6ccb7; compile fails closed)
DISP w14s4-plan-r1-m4 parked W-14 s4 build (green's `1 passed` grep alternation; part4 per-name counts mitigate)
DISP w14s4-plan-r1-m5 parked W-14 s4 build (G-15 generation counter's cross-thread sharing)
DISP w14s4-plan-r1-m6 parked W-14 s4 build (B1 doc-fix commit order against its RED commit)
DISP w14s4-plan-r1-n2 parked W-14 s4 build (cargo error quote style in plan L225-226)
DISP w14s4-plan-r2-m1 parked W-14 s4 build (B6 closing-status sentence contradicts folded B-step rule)
DISP w14s4-plan-r2-m2 parked W-14 s4 build (red() pipeline can SIGPIPE into a false FAIL)
DISP w14s4-plan-r2-n1 parked W-14 s4 build (texts.rs bullet continuation line not indented)
DISP w14s4-plan-r3-m1 parked W-14 s4 build (sitting-feature files lack cfg gate; featureless workspace build fails)
DISP w14s4-plan-r3-m2 parked W-14 s4 build (Cargo.lock refresh command not printed under --locked)
DISP w14s4-plan-r3-m3 parked W-14 s4 build (only static command printed; MR and MR_BUILD_REV exports unstated)
DISP w14s4-plan-r3-m4 parked W-14 s4 build (each_filter hides checker errors; build mode can pass with zero filters)
DISP w14s4-plan-r3-n1 parked W-14 s4 build (tempfile-style directory could read as adding tempfile crate)
DISP w14s4-plan-r3-i1-code-docs closed GREEN B7 (gate `green` step `rw-code-docs` PASS; policy job green)

## Rows

TRACE rows: the Asserts cell of S4-17 (and S4-3's for A1) is binding; the plan legs below add to it. Part
A's row is in `crates/mr-codec/tests/w14s4_root_texts.rs` (binary `codec_tests`); Part B's rows are in
`crates/mr-gui/tests/sitting_root.rs`, `sitting_screen.rs` and `sitting_build.rs`. There are 27 rows: 18 from
the spec (S4-3 and S4-17) and 9 the plan adds, each tied to a follow-up (`ADDED` lines).

**Row index** (machine-read by the gate; one line per row: row, crate, group):

| Row | Crate | Group |
|---|---|---|
| `w14s4_app_root_texts_public` | mr-codec | A1 |
| `w14s4_online_binary_lacks_sitting_texts` | mr-gui | B1 |
| `w14s4_sitting_binary_has_sitting_texts` | mr-gui | B1 |
| `w14s4_root_core_rows` | mr-gui | B2 |
| `w14s4_root_core_refusals` | mr-gui | B2 |
| `w14s4_root_files_layout` | mr-gui | B2 |
| `w14s4_letters_rules` | mr-gui | B2 |
| `w14s4_unreadable_file_deletes` | mr-gui | B2 |
| `w14s4_stale_core_no_write` | mr-gui | B2 |
| `w14s4_write_failure_drops_later` | mr-gui | B2 |
| `w14s4_damaged_letters_file` | mr-gui | B2 |
| `w14s4_sitting_dir_start` | mr-gui | B3 |
| `w14s4_sitting_dir_dev_inode` | mr-gui | B3 |
| `w14s4_removal_on_return` | mr-gui | B3 |
| `w14s4_launcher_waits_killed_child` | mr-gui | B3 |
| `w14s4_core_wait_on_exit` | mr-gui | B3 |
| `w14s4_s3_checklist_boxes` | mr-gui | B4 |
| `w14s4_s3_order_on_screen` | mr-gui | B4 |
| `w14s4_s3_none_warning_on_tick` | mr-gui | B4 |
| `w14s4_s3_toss_rule_pills_only` | mr-gui | B4 |
| `w14s4_s3_draws_field_unguarded` | mr-gui | B4 |
| `w14s4_s3_refusal_keeps_or_clears` | mr-gui | B4 |
| `w14s4_s3_passphrase_mismatch` | mr-gui | B4 |
| `w14s4_s3_change_drops_results` | mr-gui | B4 |
| `w14s4_slint_paste_space` | mr-gui | B4 |
| `w14s4_words_view_rows` | mr-gui | B5 |
| `w14s4_close_asks` | mr-gui | B5 |

ADDED w14s4_unreadable_file_deletes w14s4-r2-m2-unreadable-file-delete
ADDED w14s4_stale_core_no_write w14s4-r3-m2-stale-core-write
ADDED w14s4_write_failure_drops_later w14s4-r3-i1-write-failure-drop
ADDED w14s4_damaged_letters_file w14s4-r3-i1-write-failure-drop
ADDED w14s4_sitting_dir_dev_inode w14s4-r2-m1-sitting-start-rows
ADDED w14s4_removal_on_return w14s4-r2-m1-sitting-start-rows
ADDED w14s4_launcher_waits_killed_child w14s4-r2-m1-sitting-start-rows
ADDED w14s4_core_wait_on_exit w14s4-r1-m3-core-wait
ADDED w14s4_slint_paste_space w14s4-r3-m3-slint-paste

GREENONLY w14s4_online_binary_lacks_sitting_texts
GREENONLY w14s4_launcher_waits_killed_child

**Filters** (machine-read: group, crate, test binary, feature set, names). The gate lists each with
`cargo nextest list` and compares the count; the `-E` expression for a group is the names joined by `|`
as `test(=name)` (mr's row as `test(~name)`, its name carrying the module prefix).

FILTER A1 mr-codec codec_tests none w14s4_app_root_texts_public
FILTER B1 mr-gui sitting_build none w14s4_online_binary_lacks_sitting_texts
FILTER B1 mr-gui sitting_build sitting w14s4_sitting_binary_has_sitting_texts
FILTER B2 mr-gui sitting_root sitting w14s4_root_core_rows w14s4_root_core_refusals w14s4_root_files_layout w14s4_letters_rules w14s4_unreadable_file_deletes w14s4_stale_core_no_write w14s4_write_failure_drops_later w14s4_damaged_letters_file
FILTER B3 mr-gui sitting_root sitting w14s4_sitting_dir_start w14s4_sitting_dir_dev_inode w14s4_removal_on_return w14s4_launcher_waits_killed_child w14s4_core_wait_on_exit
FILTER B4 mr-gui sitting_screen sitting w14s4_s3_checklist_boxes w14s4_s3_order_on_screen w14s4_s3_none_warning_on_tick w14s4_s3_toss_rule_pills_only w14s4_s3_draws_field_unguarded w14s4_s3_refusal_keeps_or_clears w14s4_s3_passphrase_mismatch w14s4_s3_change_drops_results w14s4_slint_paste_space
FILTER B5 mr-gui sitting_screen sitting w14s4_words_view_rows w14s4_close_asks

Existing tests that change: none from the Sitting (S4-17); the rev bump changes one, `create_request_fields_exhaustive` (B0, PE-4). `CHANGE` lines: none (they list Sitting changes); the checker fails if one appears.

**Common to every Part B RED:** the RED commit adds the test file(s) and stubs whose bodies are
`unimplemented!()` (the `sitting` module tree, the screen's `open`), so a row panics "not implemented" at its
first call; B1's first row fails at cargo itself (the feature does not exist: "the package `mr-gui` does
not contain this feature: sitting"). The printed command for a row is
`cargo nextest run --locked -p mr-gui --features sitting --test <file> -E 'test(=<row>)' -j 8` and must
print `1 test run: 0 passed, 1 failed` (B1's feature-less row excepted). Wrong implementations are the
mutants the mutation gate and the implementer's planted checks must kill; the listed one is the mutant a
row exists to catch.

### A1: the mr RED row (S4-1, S4-3)

- `w14s4_app_root_texts_public`, in `crates/mr-codec/tests/w14s4_root_texts.rs`, listed in `tests/all.rs`
  as `#[path = "w14s4_root_texts.rs"] mod w14s4_root_texts;`. As S4-3's table, with the `use` import of the
  items (r1-n1: inline paths give E0425, not E0432). Leg added: a second assertion that `NONE_WARNING`,
  `TOSS_RULE` and `ENGRAVE` are `pub const`s (the `use` does it) and that `mask_of_letters(&["B","D"].map(String::from))`
  takes `&[String]`. Printed RED command (in the mr worktree):
  `cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'`
  fails to compile with `error[E0432]: unresolved imports`. (PE-1: the spec's `--test w14s4_root_texts`
  cannot work, there is no such binary.) Catches: items left private in mr-cli; a copied constant that
  differs by one byte (the test holds literals).
- A2 GREEN command: the same, then `cargo nextest run --locked --workspace --no-fail-fast -j 8` (whole mr
  suite unchanged). Mutants for the gate: `plate_letters_line` mask 0 giving the "B and D" line;
  `mask_letters` joining with ", " only; `screen_fingerprint_line` dropping `; network signet`.

### A3: byte-identity, inventory, errata pointers (S4-2, S4-20 items 1 to 4)

- Not a test row: the gate's `partA` mode runs `scripts/w14s4-spec-gate.sh design/SPEC_w14s4_root.md` with
  `MR` = the Part A build of `mr` and `MR_BUILD_REV` = its short commit, and the rows A-1 to A-7 and A-H
  pass (the spec gate prints each). It also checks `grep -c 'fs::' crates/mr-codec/src/app/root.rs` is the
  number at `08b6ccb7` (no file function was added; S4-12's rule) and that no `mr` source under
  `crates/mr-cli/src` still defines `NONE_WARNING`, `TOSS_RULE`, `ENGRAVE`, `mask_of_letters` or `mask_letters`.
- The edits: the TRACE row (mr `design/TRACE_mr_v0_1.md`, kind O, plan `PLAN_w14s4`, so
  `trace-quote-check.py` and `trace-runs-check.py` pass: run both), the API inventory line (S4-20 item 2),
  S4-E5 in `design/FOLLOWUPS.md`, and `w14s4-note-errata`. No `mr` flag or printed text changes, so the
  toolkit manual has no edit; the `manual-mr` job is run to show it.
- The older plan gates (mr FOLLOWUPS `plan-gate-cargo-doc-warnings`, closed here, in its own commit):
  in `scripts/plan-w14s3-gate.sh`, `plan-gift-excision-gate.sh`, `plan-fixed-excision-gate.sh` and
  `plan-w14s2-s2-gate.sh` the line `run doc cargo doc --locked ...` becomes `run doc env
  RUSTDOCFLAGS="-D warnings" cargo doc --locked ...` (the rest unchanged). Proof, in the commit message:
  for each script, `eval "$(grep -m1 '^ *run doc ' <script> | sed 's/^ *run doc //')"` in the Part A
  worktree fails with a planted `<n>` in a doc comment of `crates/mr-codec/src/app/root.rs` and passes
  after the plant is reverted.

### B0: the pin (S4-4, S4-E6)

- `Cargo.toml`: `mr-codec` rev 93643997 becomes Part A's merge commit; `Cargo.lock` follows; the
  `[patch]` miniscript rev equals the one in mr's `Cargo.toml` at that commit; the comment is S4-E6 plus the
  "Pinned by git rev to mnemonic-refugium master <short sha> (<PR>)." line. The gate (`build` mode) checks
  the rev is a commit that contains `08b6ccb7` and that no `mr-codec` `features` key appears in any manifest.
- PE-1 is applied here to the spec (S4-3 and S4-22): the RED command becomes the `codec_tests` form, and
  S4-3's RED state names the `tests/all.rs` line (without it the file is not compiled and nothing fails). PE-2 names the root fixture A2 adds (S4-3). PE-3 records Part A's doc-comment amendment to `mask_of_letters` (S4-1; mr FOLLOWUPS `w14s4-partA-mask-domain-erratum`, source mr `design/agent-reports/whole-diff-w14s4-partA-s1.md` I1).
- PE-4: mr's `CreateRequest` gained `accept_grown_cosigner` between 93643997 and 32dab049 (mr-codec `app/request.rs`
  L57-L58; 73 fields become 74). The wallet leaves it at its default, `false`: mr reads it only in
  `rootrun::grown_guards`, which runs only when `root` is non-empty (mr-codec `app/create.rs` L1689, L2141, L2234),
  and the wallet never sets `root` (SPEC_ui §8.3). `crates/refugium-view/tests/create_round.rs`
  `create_request_fields_exhaustive` destructures `accept_grown_cosigner` after `root_first_card` and, after the
  `root_first_card` assert, asserts `assert_eq!(*accept_grown_cosigner, d.accept_grown_cosigner, "{case}");` and
  `assert!(!*accept_grown_cosigner, "{case}");`. SPEC_ui §8.3 "Fields left at their default this round":
  `` `root_first_card`, `root_letters`, `` becomes `` `root_first_card`, `accept_grown_cosigner`, `root_letters`, ``
  and `names all 73 of` becomes `names all 74 of`.

### B1: the feature and the build rows (S4-4, S4-16)

- `w14s4_sitting_binary_has_sitting_texts`. As S4-17. Leg: no Sitting `.slint` file (`ui/sitting.slint`,
  `ui/sitting/*.slint`) holds S4-T2 or S4-T10. RED: `cargo nextest run --locked -p mr-gui --features
  sitting --test sitting_build -E 'test(=w14s4_sitting_binary_has_sitting_texts)' -j 8` fails at cargo (no
  such feature). It is the one B1 row that is not GREEN at B1: no B1 code reaches `texts::T2` or `TOSS_RULE`,
  so the linker drops both and the same command fails with `the sitting binary lacks S4-T2` (B1's GREEN
  commit message pastes that run). It turns GREEN at B4's GREEN commit, the first whose `main` reaches both
  (B3's `run_ui_child` Sitting branch calls `sitting::run`; B4's `screen::open` sets the heading from
  `texts::T2` and the pills' rule from `TOSS_RULE`); B4's GREEN commit message pastes it passing. Until then
  the Linux job's `--features sitting` nextest fails on this row only. Catches: a Sitting window whose texts
  the binary never reaches (the scan finds no S4-T2), and either text copied as a `.slint` literal (the leg).
- `w14s4_online_binary_lacks_sitting_texts`. GREEN-only (it passes before the feature exists: the online
  binary never held the texts). Its named mutant: `std::hint::black_box(mr_codec::app::root::TOSS_RULE);` planted as the
  first statement of `child::run_ui_child` makes the online binary hold S4-T10 and the row fails
  (removing a module's `cfg` alone does not: the linker drops a text no online code reaches); the B1 GREEN commit
  message shows the planted run failing, then the revert. Runs without `--features sitting`:
  `cargo nextest run --locked -p mr-gui --test sitting_build -E 'test(=w14s4_online_binary_lacks_sitting_texts)' -j 8`.
- `scripts/sitting-feature-check.sh` and `--self-test` (S4-16), the policy job running both, the Linux job's
  `--features sitting` nextest and clippy: the `.github/workflows/ci.yml` edit is inside the Part B PR
  and the PR body says so. The Part B build shows the check failing once on a scratch `default =
  ["sitting"]` and passing on the real graph (the commit message pastes both); the catalog row is the
  coordinator's.
- B1's first commit fixes mr-gui's two base rustdoc errors (doc comments only: the unresolved link to
  `round_timers::ElapsedRedraw` at `crates/mr-gui/src/restore_round.rs:10` and the ambiguous link to
  `line` at `crates/mr-gui/src/diagnostics.rs:53`); from then on the gate's mr-gui ratchet is 0 with
  `--features sitting`.

### B2: the cores and the file layer (S4-6 to S4-9, S4-12)

- `w14s4_root_core_rows`, `w14s4_root_core_refusals`, `w14s4_root_files_layout`, `w14s4_letters_rules`: as
  S4-17, through the cores alone in a temp dir under `env!("CARGO_TARGET_TMPDIR")`. Catches (one each):
  the words file written with CRLF; the fingerprint line computed with the wrong passphrase; a letters file
  `B,D,` with a trailing comma; mask 0 for a file `none` vs empty (see damaged row); `in/` made 0755;
  a draws file left after a refusal (S4-R rows).
- `w14s4_unreadable_file_deletes` (ruling P1). Leg 1: all four files present from an accepted run, then
  `in/root-1.letters` replaced by a directory (the read fails for any uid) and the draws Next's core run:
  its result is S4-T27's form for that path, and `in/root-1.draws`, `in/root-1.passphrase` and
  `out/root-1.words` do not exist afterwards. Leg 2: all four files present again, then `in/root-1.draws`
  replaced by a directory and the passphrase Next's core run: S4-T27's form for that path,
  `in/root-1.passphrase` and `out/root-1.words` do not exist, and `in/root-1.letters` is unchanged. RED:
  not implemented. Catches: a core that leaves the later files; a core that deletes `in/root-1.letters`.
- `w14s4_stale_core_no_write` (r3-m2). The core takes a `still_current: &dyn Fn() -> bool`; asked after the
  words are made and immediately before the write, it says false: `out/root-1.words` does not exist and
  the result is the dropped marker; with true the file is written. Catches: a check after the write, no
  check.
- `w14s4_write_failure_drops_later` (r3-i1). Draws and passphrase accepted (files and result present); then
  the letters Next with `in/root-1.letters` a directory (unwritable): S4-T25 is the refusal, nothing
  accepted, and `in/root-1.draws`, `in/root-1.passphrase`, `out/root-1.words` are deleted, no result.
  Catches: a write failure that keeps the old later files.
- `w14s4_damaged_letters_file` (r3-i1; mr `w14s4-partA-mask-domain-erratum`). Leg 1, through `root::draws_core(dir, Source::Pills)`
  with a valid `in/root-1.draws` (input P): `in/root-1.letters` holding each of empty, `x\n`, `B;D\n`, `A\n`, `B,,D\n`,
  `b,d\n`, `None\n`, `BX\n`, `1\n`, `none,B\n`, `B,none\n`, `B,D\r\n`, `B,D` (no final LF) and `B,D\n\n` gives
  `Err(Refusal { line: "could not read <dir>/in/root-1.letters: not a list of letters", clear: false })` (S4-T27's form,
  `<dir>` the temp directory), never `Ok`, and `in/root-1.draws` does not exist afterwards. Leg 2, `files::letters_mask`
  alone: each text of leg 1 is `Err(NotLetters)`; `none\n` is `Ok(0)`; `B,D\n`, `D,B\n` and `B,B,D\n` are `Ok(0x5000)`;
  `P\n` is `Ok(0x0001)`; and `letters_mask(&letters_text(m)) == Ok(m)` for every `m` in `0..=0x7fff`. RED: not
  implemented. Catches: an empty file read as `none`; items passed to `mr_codec::app::root::mask_of_letters` unchecked
  (`x` and `b,d` give mask 0, `None` N's bit, `BX` B's, `1` a panic); a first-byte-only or case-blind check; a reader that
  accepts a file without its final LF.

### B3: the start (S4-4 The start, S4-12 Where and Removal)

- `w14s4_sitting_dir_start`: as S4-17 with two temp-dir places through `dir::start(places)`.
- `w14s4_sitting_dir_dev_inode` (r2-m1). Through `dir::start_with(places, &mut hook)`, the hook runs after
  each lock and replaces the path (rename the locked directory away, make a new directory): the place
  fails, and the next place is used; the replacing directory is left as it is. Catches: no dev/inode
  check.
- `w14s4_removal_on_return` (r2-m1). `sitting::run_with(places, body)` removes the chosen directory when
  `body` returns, for a normal code and for the START_FAILED code, and leaves a directory it did not
  choose. Catches: removal only on a normal exit.
- `w14s4_launcher_waits_killed_child` (r2-m1). GREEN-only: the launcher already kills and waits
  (`launcher.rs` L332-L333). A `Supervised` fake records `kill_now` then `wait_exit` before
  `supervise_process` returns on a timeout. Named mutant: deleting `child.wait_exit()?;`.
- `w14s4_core_wait_on_exit` (r1-m3). With one running core (a closure that blocks on a channel), the
  removal does not run until the count is 0: the directory still exists when the exit is requested, and
  does not when the core has returned. Catches: removal that ignores the count.

### B4: S3 on screen (S4-5 to S4-9, S4-11)

All on the testing backend with the file's own `settle` helper. Printed RED:
`cargo nextest run --locked -p mr-gui --features sitting --test sitting_screen -E 'test(=<row>)' -j 8`.

- `w14s4_s3_checklist_boxes`, `_order_on_screen`, `_none_warning_on_tick`, `_toss_rule_pills_only`,
  `_draws_field_unguarded`, `_refusal_keeps_or_clears`, `_passphrase_mismatch`, `_change_drops_results`: as
  S4-17. Plan legs: `_change_drops_results` also asserts the picked source is kept after a letters edit
  (r1-m5) and that the part's Next is disabled until a dropped core has returned (r3-m2).
  `_draws_field_unguarded` asserts the draws field is not a `GuardedField` by element type.
- `w14s4_slint_paste_space` (r3-m3). Puts `a` LF `b` on the testing backend's clipboard, focuses the first
  passphrase field and sends the paste shortcut (setting the `text` property directly skips Slint's
  insert and proves nothing); expects the field's text `a b`. If it fails, ruling P3's fallback applies.

### B5: words view and close (S4-10, S4-12)

- `w14s4_words_view_rows`, `w14s4_close_asks`: as S4-17. Leg: the words are not selectable (no
  selectable-text element carries them); T26 is the only button. Leg: words files of 23, 25 and 0 words (G-1's words cut or extended) give `could not read <dir>/out/root-1.words: not a list of 24 words`, no `1. ` word, no S4-T19, and S4-T26 the only button. Leg (first, before any window hides): raised over G-1's words view, S4-T28 shows with no S4-T19 and no `1. ` word; S4-T30 shows S4-T19 and `24. elegant` again.

### B6 and B7: errata, closure

- B6 applies S4-E7 and S4-E8 (PE-1 is applied in B0), and sets each FOLLOWUPS closing status below. B7: the
  online build's tests, the mutation gate for the Part B diff
  (`MUTATION_GATE_JOBS=2 mutation-gate.sh <wt> <base> --features sitting`), full CI, the PR.

## S4-20 map, S4-18 errata and the S4-17 tests

Machine-read: one line per S4-20 item and per erratum, with the step that builds it.

ITEM 1 A2 the move and the two functions; A3 the byte-identity rerun and the TRACE row
ITEM 2 A3 the API inventory line
ITEM 3 A3 S4-E5 in mr FOLLOWUPS
ITEM 4 A3 the `w14s4-note-errata` entry
ITEM 5 B0 the rev bump, lock, S4-E6
ITEM 6 B6 S4-E7
ITEM 7 B6 S4-E8
ITEM 8 B1 the feature, `build.rs`, then B2 to B5 the screens, files and tests
ITEM 9 B1 the check script, its self-test, the policy job, the Linux job (the `.github` edit is in the Part B PR)
ITEM 10 closed this plan's gate commit (`w14s4-bi-10`); the four mr scripts are owed a fix, see the report
ITEM 11 this plan (the row index; `w14s4-bi-11` closes when the gate is green)
ITEM 12 parked WORDING_REVIEW, coordinator at landing
ITEM 13 parked deferred-minor (`w14s4-bi-13`)

ERRATUM S4-E1 A3 the pointer entry `w14s4-note-errata` (the note is frozen)
ERRATUM S4-E2 A3 the pointer entry
ERRATUM S4-E3 A3 the pointer entry
ERRATUM S4-E4 A3 the pointer entry
ERRATUM S4-E5 A3 mr FOLLOWUPS `mr-gui-m0-library-api` M0d
ERRATUM S4-E6 B0 wallet `Cargo.toml` comment
ERRATUM S4-E7 B6 the IMPLEMENTATION_PLAN edits
ERRATUM S4-E8 B6 SPEC_ui section 10.3
ERRATUM S4-E9 A3 the pointer entry

PE-1 to PE-4 are this plan's errata against the spec (applied in B0):

EDIT PE-1 :: cargo nextest run --locked -p mr-codec --test w14s4_root_texts :: cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'
EDIT PE-1 :: at 08b6ccb7 with the new test file only, :: at 08b6ccb7 with the new test file and its `#[path]` line in `tests/all.rs` only,
EDIT PE-2 :: **New test** (TRACE row name, `crates/mr-codec/tests/w14s4_root_texts.rs`): :: **New test** (TRACE row name, `crates/mr-codec/tests/w14s4_root_texts.rs`; it holds input P, so Part A lists input P in mr's `crates/mr-cli/tests/root_fixtures/mod.rs` as fixture input `FGP`, in `FIXTURE_INPUTS` and `TEST_FIXTURE_TAILS`, or mr's published-root scan `fi_root_scan_every_letter_a_phrase_is_listed` fails; no test function changes):
EDIT PE-3 :: u16") | body unchanged | :: u16") | body unchanged; Part A's fold extended its doc comment with its input domain (erratum PE-3: each item must be exactly one of "B" … "P" or "none", which it does not check: any other item adds no bit, adds the bit of its first byte, or panics), so mr-gui reaches it only through `sitting::files::letters_mask` (§S4-12) |
EDIT PE-4 :: **Existing tests that change:** none. Without `sitting` the app is unchanged (§S4-4), and :: **Existing tests that change:** one, from the rev bump (§S4-4), not from the Sitting: mr's `CreateRequest` gained `accept_grown_cosigner`, so refugium-view's `create_request_fields_exhaustive` destructures it and checks it is left at its default, `false` (erratum PE-4). Without `sitting` the app is unchanged (§S4-4), and

Tests that change: one, PE-4's `create_request_fields_exhaustive` (B0).

## Coverage map

`design/PLAN_w14s4-coverage.tsv`: one line per normative unit of S4-1 to S4-12 and S4-16 (98 units; the
checker recounts them): a quote (one spec line, occurring exactly once), the section, the rows. A row is an
index row, `existing:<test fn>` (an mr test the spec cites), `GATE:<id>` (an mr-cmd row id, `cargo-gate`,
or `texts`: what the spec gate runs), `STEP:<group>` (a build step with a gate check, no TRACE row) or
`NOT:<owner>`. The checker verifies each unit has a line, each quote occurs once, each row resolves, and
every S4-17 and S4-3 test is used. S4-20 items and S4-18 errata are the `ITEM` and `ERRATUM` lines above.
Not this plan's: layout, colours, spacing and the spoken form (S4-22 says the gate does not check them;
the build reviewer reads them); the `gui` wording (PROVISIONAL, WORDING_REVIEW).

## FOLLOWUPS: each owed-to-build line and the commit that closes it

| Follow-up | Closed by |
|---|---|
| `w14s4-bi-1` | GREEN A2 and A3 |
| `w14s4-bi-2`, `-3`, `-4` | GREEN A3 |
| `w14s4-bi-5` | GREEN B0 |
| `w14s4-bi-6`, `-7` | GREEN B6 |
| `w14s4-bi-8` | GREEN B7 |
| `w14s4-bi-9` | GREEN B1 |
| `w14s4-bi-10` | this plan's gate commit |
| `w14s4-bi-11` | this plan's gate going green |
| `w14s4-r3-i1-write-failure-drop` | GREEN B2 |
| `w14s4-r2-m1-sitting-start-rows` | GREEN B3 |

Every `w14s4-` entry is in rw's `design/FOLLOWUPS.md`. Each B-step's GREEN sets `Status: closed
(GREEN <id>)` on its entries; Part A's entries (`w14s4-bi-1` to `-4`) are set by B0's commit to
`Status: closed (GREEN A2/A3, mr <Part A merge sha>)`. Part A edits mr's own FOLLOWUPS only (S4-E5,
`w14s4-note-errata`, `plan-gate-cargo-doc-warnings`). The others are `deferred-minor` and stay parked (table above).

## Gates

`scripts/plan-w14s4-gate.sh` (the header lists its environment and what it does not cover). Run it from
the worktree root once to a file and grep it:
`MR=<mr built at 08b6ccb7> scripts/plan-w14s4-gate.sh static > /scratch/cache/w14s4-gate.out 2>&1`, then
`grep -E '^(FAIL|RESULT)' /scratch/cache/w14s4-gate.out`. (PLAN, SPEC and COV default to this plan, the
spec and the coverage map; they are on `CODE_DOCS` in `ci/run-decision.sh` and in both `ci.yml` filters.)
Modes: `static` (parts 1 to 3), `build` (part 4, in `RW_BUILD`), `red <group>`
(each FILTER row runs and fails, except A1 (E0432) and B1's sitting row (no such feature), which fail at
cargo; the GREEN-only rows must pass), `partA` (A3's mr
rerun), `green` (everything). Parts:

1. Plan checks (`scripts/plan-w14s4-check.py`): the row index equals S4-3's and S4-17's tests plus the
   `ADDED` rows, none twice; no `CHANGE` line; FILTER names are index rows, each row in exactly one group
   FILTER; the coverage map is complete and every row resolves; ITEM 1 to 13, ERRATUM S4-E1 to S4-E9; a
   DISP line for every `w14s4-` entry of FOLLOWUPS; PE-1's old text is in the spec (before B0) or its new
   text is (after, `--want-post-edits`).
2. The spec gate: `scripts/w14s4-spec-gate.sh design/SPEC_w14s4_root.md` and its `--self-test`.
3. Red proofs: the checker on broken copies (a deleted coverage line, a bad quote, a bad row, a removed
   DISP line, an added CHANGE line, a removed ITEM line, a removed ERRATUM line, a renamed row) each exits
   1 with its failure line; the doc ratchet with a planted count one above the base fails, and so does
   one for a crate rustdoc never documented.
4. Build state: each FILTER's `cargo nextest list` count equals its name count (and a name removed gives a
   mismatch, shown); each `texts.rs` const
named above equals its spec block; `cargo doc --no-deps` with
   `RUSTDOCFLAGS="-D warnings"` per crate (mr-gui with `--features sitting`): rustdoc documented the crate
   and its error count does not exceed `DOC_BASE_*` (mr-gui 0), and mr's is zero.
5. Run (`green`): each group's filter passes with its count (1, 2, 8, 5, 9, 2 tests), the GREEN-only rows
   pass; the checker with `--want-post-edits`; full CI as `RULES.md` "Builds and tests" says: rw
   `cargo fmt --all --check`; `cargo nextest run --locked --workspace --all-targets --no-fail-fast -j 8`
   and with `-p mr-gui --features sitting --all-targets`; `cargo clippy --locked --workspace --all-targets
   -- -D warnings` and with `--features sitting`; the policy job's scripts (`scripts/sitting-feature-check.sh`
   and `--self-test`, `scripts/deny.sh --self-test`, `scripts/codec-check.sh` and `--self-test`,
   `ci/run-decision-test.sh`, `ci/code-docs-check.sh`); rw doctests and `scripts/check-unwrap-deny.sh`; mr: fmt, clippy and nextest with
   `--all-targets --all-features`, doctests, doc `-D warnings` (partA), `trace-quote-check.py`,
   `trace-runs-check.py`, `ci/code-docs-check.sh`. The build's
   gate is full CI plus the controller's mutation gate.

**Does not cover:** whether a row's expected text is what the spec means beyond the spec gate's cross-checks;
screen layout, colours, spacing and the spoken form; the `gui` wording (PROVISIONAL); a spec sentence the
coverage author did not list (the checker recounts units, not sentences within a unit); the regtest job, the Windows and macOS
   jobs, the xvfb job and mr's vendor-freshness and `manual-mr` jobs (CI on the head); the planted-mutant runs at each GREEN (the
build's commit messages carry them); that the four older mr plan gates carry `-D warnings` (A3 fixes
them; its commit message shows the proof); rw's pre-existing rustdoc errors beyond the ratchet; the
toolkit manual (no change).
