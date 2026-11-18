# SPEC W-14 Stage 4: Make a root (the first Sitting build)

Superseded by B5: the Sitting build's secret screens are replaced by `mr-sitting` (W1); Part B was removed by W2 phase D.

Status: draft 1 for review (spec round 1). Branch `spec/w14s4-root`, base refugium-wallet
origin/main a7fbb7e. The walk (items 1 to 10) is closed and binds; the architect's rulings
(Q1 to Q6, M1 to M12) bind and override anything older. Six points neither decides were
STOPs; the architect ruled them (§S4-21, design/agent-reports/architect-w14s4-spec-stops.md),
and those rulings bind as the ones above do.

## S4-0 Form, scope and sources

**Two PRs, in this order** (M12, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L20 "**M12** mr PR first (step 1), alone, then the GUI build pins it"):

- **Part A, the mr step-1 PR** (mnemonic-refugium, alone): `mr root`'s private texts move
  from `crates/mr-cli/src/root.rs` into `mr_codec::app::root` as pub items, and two pub
  functions are added there; `mr root`'s output stays byte-identical, so the toolkit
  manual does not change (§S4-1 to §S4-3).
- **Part B, the mr-gui PR** (refugium-wallet, pinning Part A's merge): the `sitting`
  feature, screen S3 "Make a root" with the letters checklist, the words view, the file
  layer for the root rows only, the mr-codec rev bump, the online CI gate and its
  self-test, and the wallet text corrections (§S4-4 to §S4-17).

**The first testable build, end to end** (architect Q1, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L16 "**First testable build, end to end:**"):
on the offline computer the Sitting build (`--features sitting`) opens "Make a root"; the
holder ticks letters B to P or No letter, picks coins, dice or pills, types the draws,
types the root passphrase twice, sees the fingerprint line and the passphrase note, then
the words view shows the 24 words to copy onto paper with the G14, engrave and destroy
lines. The holder then follows `mr procedure the-first-sitting` on the command line (`mr
child --network signet --letters …` for the children, `create --root`). Nothing generates
seed entropy: every bit comes from the holder's draws (memory `entropy-rule`; walk 1
"KEEP", at coord:coordinator/agent-reports/walk-w14-stage4.md@71e4b52c:L6 "Guided seed-making: KEEP, but DEFER to a later phase").

**What stage 4 does not do.** No S1 (plan in), S2 (make a seed), S4 (grow), S5m, S5
(engrave) or S6 (close) screen; no seed backup in a payload; no `making-a-lettered-seed`
page; no §3.7 text; no network choice (a root is network-free: `mr root` ignores its
network, at mr:crates/mr-cli/src/root.rs@08b6ccb7:L82 "pub fn run(a: &RootArgs, _network: Network, r: &mut Report)");
English only (walk 6, at coord:coordinator/agent-reports/walk-w14-stage4.md@71e4b52c:L13 "English only."). One root per sitting: every file is `root-1`. Where each deferred
item goes: §S4-19.

**Sources (binding).**
- Architect rulings: coordinator `agent-reports/architect-w14-stage4-mustdecides.md` at
  808eba11, cited "architect Qn" or "Mn".
- The walk with Brian: coordinator `agent-reports/walk-w14-stage4.md` at 71e4b52c, cited
  "walk n".
- mr facts: mnemonic-refugium origin/master 08b6ccb7 (`mr 0.1.0-alpha.1 (08b6ccb7)`); the
  W-14 design note `design/DESIGN_w14_refugium_roles_seeds.md` there, frozen (its text is
  corrected only by errata in this spec, §S4-18).
- Wallet facts: refugium-wallet origin/main a7fbb7e.

**Citations.** A cite `(at <repo>:<path>@<commit>:L<n> "<anchor>")` names a line true at
that commit; `<repo>` is rw (refugium-wallet), mr (mnemonic-refugium) or coord
(refugium-coordinator). The commits, all dated 2026-11-08: mr 08b6ccb7, rw a7fbb7e,
coord 808eba11 (architect) and 71e4b52c (walk). The gate (§S4-22) resolves every cite.

**Text IDs.** Every text the holder sees is a block in §S4-13 (S4-T*, S4-R*), and every mr
text the GUI does not show but the rows print is an S4-X* block. A block marked `gui` is
new wording, PROVISIONAL: its words may change in the wording review (§S4-20 item 12),
its place and behaviour may not.

# Part A: the mr step-1 PR (mnemonic-refugium)

## S4-1 What moves into `mr_codec::app::root`

Every item below becomes a pub item of `crates/mr-codec/src/app/root.rs` (beside
`ask_root_passphrase`, at mr:crates/mr-codec/src/app/root.rs@08b6ccb7:L10 "pub fn ask_root_passphrase("),
with its doc comment, and is deleted from `crates/mr-cli/src/root.rs`. mr-cli keeps
reaching them through its existing glob re-export (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L8 "pub use mr_codec::app::root::*;"),
so `child.rs`'s import (at mr:crates/mr-cli/src/child.rs@08b6ccb7:L22 "use crate::root::{ask_root_passphrase, mask_letters};")
does not change.

| Item (new pub item) | Today | Text or body |
|---|---|---|
| `pub const NONE_WARNING: &str` | (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L29 "const NONE_WARNING: &str") | unchanged: S4-T5 |
| `pub const TOSS_RULE: &str` | (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L32 "const TOSS_RULE: &str") | unchanged: S4-T10 |
| `pub const ENGRAVE: &str` | (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L35 "const ENGRAVE: &str") | unchanged: S4-T23 |
| `pub fn mask_of_letters(letters: &[String]) -> u16` | (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L63 "pub fn mask_of_letters(letters: &[String]) -> u16") | body unchanged; Part A's fold extended its doc comment with its input domain (erratum PE-3: each item must be exactly one of "B" … "P" or "none", which it does not check: any other item adds no bit, adds the bit of its first byte, or panics), so mr-gui reaches it only through `sitting::files::letters_mask` (§S4-12) |
| `pub fn mask_letters(mask: u16) -> String` | (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L73 "pub fn mask_letters(mask: u16) -> String") | body unchanged (it calls `mr_codec::header::letter_char` and `mr_codec::seeds::and_list`, both pub) |
| `pub fn plate_letters_line(mask: u16) -> String` (new) | the two G14 lines, (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L138-L142 "if none {") | `mask == 0`: the none form, S4-T22, exactly; otherwise `format!` of the letters form with `mask_letters(mask)` in place of the list, exactly as L141 (S4-T21 for `0x5000`) |
| `pub fn screen_fingerprint_line(entropy: &[u8; 32], passphrase: &str) -> Result<String, mr_codec::Error>` (new) | (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L131-L135 "let fp = root_master(&entropy, &pass)?.fingerprint(&Secp256k1::new());") | `root_master(entropy, passphrase)?`'s fingerprint, formatted exactly as L134 (S4-T14 for row A-1); the error is `root_master`'s |

`mr root`'s body then calls `plate_letters_line(mask)` where it had the `if none { … } else
{ … }` pair (the two are equal: a `--letters` list other than `none` names at least one of B
to P, so its mask is not 0), and `screen_fingerprint_line(&entropy, &pass)?` where it had
L131 and L133-L135. Nothing else in `mr root` changes: the prompts, the history-off line,
the order of every line, the streams (the fingerprint line and the words on stderr, the
G14, engrave and destroy lines on stdout) and every exit code.

## S4-2 What mr-cli keeps, and byte-identity

mr-cli keeps `MASK_LETTERS` (clap's possible values), `From`, `RootArgs`, `run`, the three
draw prompts, the two passphrase prompts and the usage refusal "`--letters none` names no
letter: give it alone" (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L86 "names no letter: give it alone"):
each is CLI-only (the GUI shows none of them, §S4-13).

**Byte-identity is proven by** mr's existing tests, each of which carries its own literal
copy of the texts it checks and so fails if a moved text changes (none of them changes in
Part A):

```tests mr crates/mr-cli/tests/fi3_root_child.rs
fi_mr_root_history_off_line_first
fi_mr_root_prompts_on_stderr
fi_mr_root_coins_236_237_238
fi_mr_root_dice_91_92
fi_mr_root_pills_21_22_23
fi_mr_root_pills_non_list_word_by_position_not_echoed
fi_mr_root_empty_stdin_refused
fi_mr_root_all_equal_inputs_refused
fi_mr_root_pills_toss_rule_first
fi_mr_root_published_input_refused_mainnet_signet
fi_mr_root_draws_over_three_lines_then_empty_line
fi_mr_root_refused_count_asks_no_passphrase
fi_mr_root_passphrase_never_from_a_draws_line
fi_mr_root_words_and_fingerprint_on_stderr_only
fi_mr_root_prints_no_ms1_string
fi_mr_root_t22_root_form_after_nonempty_passphrase_only
fi_mr_root_destroy_line
fi_mr_root_exit_codes
fi_root_fixture_accepted_like_any_fresh_root
```

```tests mr crates/mr-cli/tests/w14s3_cli.rs
w14s3_root_none_warns_first
w14s3_root_none_with_letter_usage
w14s3_root_g14_line
```

```tests mr crates/mr-cli/tests/fi2_scan.rs
fi_root_no_fixture_list_or_feature_in_src
```

and by this spec's mr rows A-1 to A-7 and A-H (§S4-14), which check `mr root`'s whole
stdout and stderr: the Part A build reruns the gate with `MR` set to its own `mr` and
`MR_BUILD_REV` to its head (§S4-22), and every row must pass unchanged. mr's
`fj1_base`/`fj2_base` `runs.json` corpora hold no `mr root` run, so they prove nothing here
(§S4-20 item 13).

## S4-3 Part A tests and RED row

**Existing tests that change:** none.

**New test** (TRACE row name, `crates/mr-codec/tests/w14s4_root_texts.rs`; it holds input P, so Part A lists input P in mr's `crates/mr-cli/tests/root_fixtures/mod.rs` as fixture input `FGP`, in `FIXTURE_INPUTS` and `TEST_FIXTURE_TAILS`, or mr's published-root scan `fi_root_scan_every_letter_a_phrase_is_listed` fails; no test function changes):

| Test | Asserts |
|---|---|
| w14s4_app_root_texts_public | `mr_codec::app::root::NONE_WARNING`, `TOSS_RULE` and `ENGRAVE` equal S4-T5, S4-T10 and S4-T23 (literal copies in the test); `mask_of_letters` of `["B","D"]` is `0x5000`, of `["C"]` `0x2000`, of `["none"]` `0`; `mask_letters(0x5000)` is "B and D", `mask_letters(0x7000)` "B, C and D"; `plate_letters_line(0x5000)`, `(0x2000)`, `(0x7000)` and `(0)` equal rows A-1's, A-5's, A-6's and A-2's first stdout lines; `screen_fingerprint_line` of `root_from_draws(Source::Pills, <input P>, 0x5000)` with passphrase "" equals S4-T14, and with `0` and "ab" row A-2's fingerprint line |

RED row (NOT RUN by the gate; the build runs it): at 08b6ccb7 with the new test file and its `#[path]` line in `tests/all.rs` only,
`cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'` fails to compile with
error E0432 (unresolved imports of the new `mr_codec::app::root` items). GREEN: it passes
after the move, and the whole mr suite passes unchanged.

No `mr` flag or printed text changes, so the toolkit manual has no lockstep change. The
API spec's inventory line and a TRACE row are owed (§S4-20 items 1, 2).

# Part B: mr-gui, the Sitting build (refugium-wallet)

## S4-4 The `sitting` feature, the build and the start

- **mr-codec:** no feature, ever (architect Q3, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L43 "mnemonic-refugium: no feature, ever"),
  as mr's own test enforces (at mr:crates/mr-cli/tests/fi2_scan.rs@08b6ccb7:L498 "fn fi_root_no_fixture_list_or_feature_in_src()").
- **The rev bump:** the workspace `Cargo.toml`'s mr-codec `rev` moves from 93643997 to
  Part A's merge commit on mnemonic-refugium master, with `Cargo.lock`; the `[patch]`
  miniscript rev must still equal mr's at that commit (wallet `CLAUDE.md` pins rule). The
  comment above it becomes S4-E6's text.
- **mr-gui's feature:** `crates/mr-gui/Cargo.toml` gains `[features]` with `sitting = []`
  only (no optional dependency in stage 4), not in `default` (architect Q3, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L44 "`sitting = []`").
- **Code:** every Sitting module, type and function is under `#[cfg(feature =
  "sitting")]`; each new hand-written module carries `#![deny(clippy::unwrap_used,
  clippy::expect_used)]` (`scripts/check-unwrap-deny.sh`). The Sitting `.slint` files are
  compiled only when `build.rs` sees `CARGO_FEATURE_SITTING`: with it set, `build.rs`
  compiles `ui/sitting.slint` in place of `ui/app.slint` (at rw:crates/mr-gui/build.rs@a7fbb7e:L28 "slint_build::compile_with_config(\"ui/app.slint\", config)"):
  its first line is `export * from "app.slint";`, so every type the library and its
  existing tests name is still generated (Slint 1.18.1 allows one such line per file), and
  it then exports the Sitting window;
  without it, `build.rs` compiles exactly `ui/app.slint` as today, and no Sitting `.slint`
  file is read.
- **The Sitting's inputs are its own widgets** (M9, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L24 "`field_guard` and `GuardedField` stay unchanged"):
  the checklist, the draws field and the two passphrase fields are not `GuardedField`s and
  do not pass `field_guard::check`; every other field, in both builds, is unchanged.
- **The online build is unchanged:** without `sitting`, `mr-gui` builds, starts and
  behaves exactly as at a7fbb7e (the release builds without features, at rw:flake.nix@a7fbb7e:L182 "cargo zigbuild --release --locked --offline -p mr-gui").
- **The start:** with `sitting`, the launcher is unchanged (`--version`, the library check,
  the renderer fallback, the first-frame timeout, the crash and start-failure texts), and
  so are `--check-libs`, `--screenshot` and the message child. Only the UI child
  (`child::run_ui_child`) changes: after its test hooks and backend selection it runs the
  directory step of §S4-12, then creates the Sitting window in place of `AppWindow` (the
  window shows S3, or the step's S4-T31 or S4-T32 lines) and arms the first-frame signal on
  it as today (`arm_first_frame_signal`); none of the online set-up after `AppWindow::new`
  runs. The UI child holds the sitting directory's lock, and removes the sitting directory
  (§S4-12 **Where**, the first place that did not fail; §S4-12 **Removal**) whenever
  `run_ui_child` returns after the directory step chose one; a child that ends any other
  way (a panic, or the launcher's kill after a hang before the first frame) may leave a
  leftover, which the next child's directory step removes. The launcher waits for a killed
  child to end before it starts the next, so the fallback child never meets the first
  child's lock. The
  Sitting window holds S3 (§S4-5) and the words view (§S4-10) only; nothing in it opens an
  online screen.
- **Where the files live** (M8, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L23 "only the Sitting binary's start names `/run/refugium-sitting/` (created 0700)"):
  every Sitting core takes the sitting directory as a `&Path` argument; only the Sitting
  binary's start names `/run/refugium-sitting/` and its fallback (§S4-12); tests pass a
  temporary directory under `env!("CARGO_TARGET_TMPDIR")`.
- **Blocking work:** each core runs through `worker::spawn_blocking` (at rw:crates/mr-gui/src/worker.rs@a7fbb7e:L25 "pub fn spawn_blocking<T, W, D>(work: W, done: D)"),
  never on the UI thread. While a core runs, that part's Next is disabled. Each request
  carries a generation number; a result whose generation is older than the screen's
  current one is dropped (wallet `CLAUDE.md` result-invalidation rule; §S4-11).
- **CI:** the `sitting` build and its tests run on the Linux job only; Windows (and any
  other platform) builds the online app (M8). §S4-16 gives the online gate.

## S4-5 Make a root (S3): the screen in order

The Sitting window opens on S3. Top to bottom (architect Q2 (d)'s order, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L38 "The GUI shows them in `mr root`'s order: NONE_WARNING, TOSS_RULE (pills), draws, refusals, passphrase twice, T22, fingerprint line, passphrase note (a), words, G14 line, ENGRAVE, `destroy_line()`"):

1. The title S4-T1.
2. **Letters** (§S4-6): heading S4-T2, sub-line S4-T3, the 15 boxes B to P and the box
   S4-T4; S4-T5 while No letter is ticked; Next (S4-T17); the part's refusal line.
3. **Source and draws** (§S4-7), shown once the letters are accepted: heading S4-T8, the
   three options of S4-T9 (none picked at first); once one is picked: S4-T10 if it is
   Pills, the draws field with that source's label from S4-T11, Next, the part's refusal
   line.
4. **Passphrase** (§S4-8), shown once the draws are accepted: the two masked fields with
   the labels of S4-T12, Next, the part's refusal line.
5. **Result** (§S4-9), shown once the passphrase is accepted and the root is made: S4-T13
   if the passphrase is not empty, the fingerprint line (S4-T14's form), the passphrase
   note (S4-T15 or S4-T16), and the button S4-T18.

The screen scrolls when it does not fit. Every text is readable by the screen reader in
this order; each control's accessible label is its visible text (a box's is its letter,
or S4-T4); a passphrase field's accessible label is its label, never its value.

Not shown anywhere (architect Q2 (d), at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L38 "Not shown: `HISTORY_OFF_LINE` and the stdin prompts' \"then an empty line to end\" (shell-only)"):
S4-X1, and the prompts' ", then an empty line to end:" (S4-X2). mr's usage refusal for
`--letters none` with a letter is not shown either; the GUI's is S4-T7.

## S4-6 The letters checklist

- Fifteen boxes, `B` to `P` in that order, then one box S4-T4; no box `A` (a root's mask
  has no A: architect (c), at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L32 "15 boxes `B` … `P` (no A"). Each letter is one box, so a letter cannot be named twice; no text is needed for duplicates.
- All boxes start unticked. Ticking and unticking are free; nothing is refused until Next.
- **NONE_WARNING:** while S4-T4 is ticked, S4-T5 shows directly under the boxes, above the
  part's Next, whatever else is ticked (architect (c), at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L35 "Ticking No letter then shows mr's `NONE_WARNING` verbatim before the draws.").
  Unticking S4-T4 hides it.
- **On Next:** nothing ticked: refusal S4-T6. S4-T4 and at least one letter ticked:
  refusal S4-T7. Either refusal keeps every tick and shows nothing below the part.
  Otherwise the letters are accepted: the screen writes `in/root-1.letters` (§S4-12) and
  shows the source part. The mask is `mask_of_letters` of the ticked letters ("B" … "P"),
  or `0` for S4-T4 alone.
- A refusal line clears when a box is ticked or unticked, and is replaced by the next Next's
  result.

## S4-7 Source and draws

- **Options:** S4-T9's three lines, in mr's order (coins, dice, pills: at mr:crates/mr-cli/src/root.rs@08b6ccb7:L40 "/// 237 coin flips, H or T."),
  one pick at a time; none is picked at first and there is no default, since `mr root`
  takes no default source (at mr:crates/mr-cli/src/root.rs@08b6ccb7:L58 "#[arg(long, required = true, value_enum)]").
  The draws field and its Next show once a source is picked.
- **The toss rule:** S4-T10 shows while Pills is picked, above the draws field (mr prints it
  before the pills prompt, at mr:crates/mr-cli/src/root.rs@08b6ccb7:L108-L110 "if a.from == From::Pills {").
- **The draws field:** one multi-line field; the typed draws are shown as typed (mr echoes
  them too). Its label is the picked source's line of S4-T11. Typing, pasting and line
  breaks are free; nothing is refused until Next.
- **On Next:** the screen writes `in/root-1.draws` (§S4-12), then the root core reads the
  letters and draws files and calls `mr_codec::root::root_from_draws(source, <the draws
  file's text>, mask)` (at mr:crates/mr-codec/src/root.rs@08b6ccb7:L50 "pub fn root_from_draws(")
  on a worker thread. The text goes to mr-codec unchanged: whitespace and line breaks are
  ignored there (`root_from_draws` calls `draws_entropy`, at mr:crates/mr-codec/src/root.rs@08b6ccb7:L55 "let e = draws_entropy(source, input, mask)?;", whose doc says so, at mr:crates/mr-codec/src/root.rs@08b6ccb7:L70 "input is ignored; nothing is padded."),
  and lowercase flips are refused there as in `mr root` (only H, T, 1 and 0 are flips, at mr:crates/mr-codec/src/root.rs@08b6ccb7:L84 "\"HT10\""): the GUI never rewrites what the holder typed.
- **A refusal** shows mr-codec's text without mr's `mr: ` prefix: the message of
  `mr_codec::app::common::Failure::from(err)` (at mr:crates/mr-codec/src/app/common.rs@08b6ccb7:L43 "impl From<mr_codec::Error> for Failure {"),
  which is S4-R1 to S4-R8 (rows R-1 to R-11). For a coins count (S4-R1, which `mr root`
  maps to a usage refusal, exit 2) the text is the same. On any refusal the screen deletes
  `in/root-1.draws`. `RootDrawsNotMixed` (S4-R7) and `RootPublished` (S4-R8) also clear the
  draws field (new draws are needed); every other refusal keeps the field as typed for
  correction (architect Q2 (d), at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L37 "A count/character refusal keeps the field for correction; `RootDrawsNotMixed` and `RootPublished` clear it (new draws needed).").
  A refusal never shows the passphrase part (mr asks no passphrase after a refusal: test
  fi_mr_root_refused_count_asks_no_passphrase).
- **A file the core cannot read** (`in/root-1.letters` or `in/root-1.draws`): S4-T27's form
  for that file is the part's refusal line; the field is kept as typed and nothing is
  accepted.
- **Accepted:** the draws are accepted and the passphrase part shows. The entropy is not
  kept: the root core makes it again from the files after the passphrase (§S4-8).
- A refusal line clears when the holder edits the field (the screen's own clearing after
  S4-R7 or S4-R8 is not an edit) or picks another source, and is
  replaced by the next Next's result.

## S4-8 The passphrase, twice

- Two single-line masked fields, labelled by S4-T12's two lines, both empty at first. An
  empty passphrase means none. A line break pasted into a field becomes a space (Slint's
  single-line input does this; the passphrase is then exactly what the field holds).
- **On Next:** the screen calls `mr_codec::app::root::ask_root_passphrase(io, 1, …, …)`
  (M5, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L22 "a root takes `mr root`'s passphrase twice, through `mr_codec::app::root::ask_root_passphrase`")
  with an mr-gui `Io` whose `ask_secret` returns the first field's text, then the second's,
  and whose `stderr_line` keeps the line it is given for the screen. It returns
  `RootPassphraseRepeat(1)` when the two differ (at mr:crates/mr-codec/src/app/root.rs@08b6ccb7:L19-L21 "return Err(mr_codec::Error::RootPassphraseRepeat(root).into());"),
  and passes T22's root form to `stderr_line` when they match and are not empty (at mr:crates/mr-codec/src/app/root.rs@08b6ccb7:L22-L24 "io.stderr_line(T22_ROOT_FORM);").
- **Mismatch:** refusal S4-R9 under the part; both passphrase fields are cleared, the
  letters and draws stay accepted, and no file is written (STOP 2: which field was
  mistyped is unknown, so both are typed again; the draws are not).
- **Match:** the screen writes `in/root-1.passphrase` (§S4-12); then the root core, on a
  worker thread, reads the three input files, calls `root_from_draws` again (the same
  entropy), `screen_fingerprint_line(&entropy, &passphrase)` (Part A) and
  `Seed::from_entropy(SeedLanguage::English, &entropy[..], "")?.words_text()` (as `mr
  root`, at mr:crates/mr-cli/src/root.rs@08b6ccb7:L136 "Seed::from_entropy(SeedLanguage::English, &entropy[..], \"\")?.words_text()"),
  and writes `out/root-1.words`. The words carry no passphrase (the passphrase changes the
  fingerprint only, as in `mr root`).
- Any error from the root core (a file it cannot read or write, or an mr-codec error, which
  the draws already accepted make unreachable in practice) shows under the passphrase part
  as its refusal line (S4-T25's form for a file it cannot write, S4-T27's for one it cannot read, else the `Failure` message), keeps both
  fields, and shows no result.
- The passphrase part's refusal line (S4-R9, or a root core error) stays until the holder
  edits either passphrase field (the screen's own clearing after S4-R9 is not an edit),
  and is replaced by the next Next's result.

## S4-9 Fingerprint, passphrase note, Show the words

Once the root core returns, under the passphrase part, in this order:

1. S4-T13, only when the passphrase is not empty (the line `ask_root_passphrase` gave).
2. The fingerprint line, `screen_fingerprint_line`'s text (S4-T14 is row A-1's), shown on
   screen only and written to no file (walk 5, at coord:coordinator/agent-reports/walk-w14-stage4.md@71e4b52c:L12 "fingerprint on screen only.").
3. The passphrase note, on the line after the fingerprint line (architect (a), at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L25 "shown on the line after the fingerprint line"):
   S4-T15 for an empty passphrase, S4-T16 otherwise (walk 3, at coord:coordinator/agent-reports/walk-w14-stage4.md@71e4b52c:L8-L9 "the screen must state whether a passphrase was applied.").
4. The button S4-T18, which opens the words view.

## S4-10 The words view

Opened by S4-T18. It reads `out/root-1.words` (walk 10, at coord:coordinator/agent-reports/walk-w14-stage4.md@71e4b52c:L19 "Words view only this phase"), and shows, top to bottom:

1. The title S4-T19 and the line S4-T20.
2. The 24 words, each with its number, "1. <word>" to "24. <word>", in three columns of
   eight read down (1 to 8, 9 to 16, 17 to 24); the screen reader reads them 1 to 24.
   Words are plain text the holder cannot select or copy (STOP 6): they leave the
   computer on paper only.
3. The G14 line: `plate_letters_line(mask)` (S4-T21 for B and D, S4-T22 for No letter),
   after the words, as `mr root` prints it (STOP 1); S3 does not show it.
4. S4-T23 (ENGRAVE).
5. S4-T24 (`destroy_line()`).
6. The words view's one control (STOP 5): a button S4-T26 that returns to S3 with every
   field and result as it was. There is no "make another root" (one root per sitting).

If the file cannot be read, the words view shows only S4-T27's form and the button S4-T26; a file that does not hold exactly 24 words (split at white space) is one it cannot read, with the reason "not a list of 24 words".

## S4-11 Changing an input (STOP 3)

Every part stays editable after it is accepted. Ticking or unticking a box, picking another
source, editing the draws field or editing either passphrase field makes the screen's
generation newer, and at once:

- every part below the edited one goes back to not accepted, and the result (§S4-9)
  disappears;
- the files those parts wrote are deleted (an edit to the letters deletes
  `in/root-1.draws`, `in/root-1.passphrase` and `out/root-1.words`; an edit to the source
  or draws, the last two; an edit to a passphrase field, the last one);
- what the holder typed in every field is kept, and each part below shows again only after
  the parts above it are accepted again by their Next;
- a core result that comes back for an older generation is dropped.

The edited part's own file stays until its Next writes it again. A correct result is never
shown for inputs that are no longer on screen.

## S4-12 The sitting directory (file layer)

- **Where** (STOP 4): the Sitting binary's start makes `/run/refugium-sitting/` (mode 0700) with
  `in/` and `out/` (0700) inside it (note §3.6, at mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L818-L819 "`/run/refugium-sitting/` on the live image's RAM disk, mode 0700, created when the Sitting build starts"; erratum S4-E9). The start's directory step takes its places as a list (`&[PathBuf]`);
  the UI child passes two, in order: `/run/refugium-sitting/`, then
  `$XDG_RUNTIME_DIR/refugium-sitting/` when `XDG_RUNTIME_DIR` is set to an absolute path.
  On an ordinary Linux desktop `/run` is root's, so a Sitting build run by a user gets the
  second, a per-user RAM disk on systemd systems. For each place, in order:
  1. If something is at the path already: a directory (not a symlink) on which the start
     takes the lock of step 2 is a leftover of a killed run, and the start removes it whole
     and goes on to step 2; a directory whose lock is held belongs to another running
     Sitting app, and the window shows S4-T32 for that path and nothing else (no next
     place); anything else there (a symlink, a file, a directory it cannot open or remove)
     fails this place.
  2. It makes the directory, sets its mode to 0700, opens it and takes an exclusive lock on
     it (`std::fs::File::try_lock`, a `flock`; the kernel drops it when the process ends,
     even on a kill), holds the lock until the app exits, and makes `in/` and `out/`
     (0700). Any failure here fails this place.
  After each lock it takes (step 1's and step 2's), the start checks that the path still
  names the directory it locked (the locked handle's device and inode equal those of
  `std::fs::symlink_metadata` of the path) and otherwise fails this place: between one
  start's making and its locking, a second start could take the new directory for a
  leftover and replace it.
  A place that fails leaves its path as it is (the start removes
  nothing it did not choose as the sitting directory, since after such a failure the path
  may name another app's live directory) and closes its handle, which drops its lock.

  The first place that does not fail is the sitting directory. When every place fails,
  the window shows S4-T31 once per place, with its path and reason, and nothing else;
  closing it exits. The lock keeps a second Sitting app (a double launch) from removing
  or writing the first one's files, whose root core would otherwise read the other's draws.
- **The four files** (architect Q1, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L9 "`in/root-1.letters`, `in/root-1.draws`, `in/root-1.passphrase`, `out/root-1.words`"), each mode 0600, UTF-8, LF line ends, each written whole (truncated first) by one Next:

| File | Holds, exactly | Written by | Read by |
|---|---|---|---|
| `in/root-1.letters` | `none` or the ticked letters in order B … P joined by `,` (`B,D`), then LF | letters Next | root core |
| `in/root-1.draws` | the draws field's text as typed, then LF if it does not end in one | draws Next | root core |
| `in/root-1.passphrase` | the passphrase, then LF (an empty passphrase: LF alone) | passphrase Next (on a match) | root core |
| `out/root-1.words` | the 24 words joined by single spaces, then LF | root core | words view |

- The root core reads `in/root-1.letters` (`none` gives mask 0; otherwise the letters' mask
  by `mask_of_letters`; a file that is neither `none` nor a comma-list of letters B to P, an
  empty or damaged file, gives S4-T27's form with the reason "not a list of letters", never
  mask 0), `in/root-1.draws` (the whole text) and `in/root-1.passphrase`
  (its text less the one final LF). The source is not in a file: the screen passes the
  picked source to the core with the directory.
- No mr-codec function reads or writes a sitting file (note §3.6, at mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L848-L849 "No mr-codec function reads or writes a Sitting file");
  the cores are mr-gui's and pass contents to mr-codec in memory, in `Zeroizing` buffers
  where mr-codec takes them.
- **Write failure:** a Next whose file cannot be written shows S4-T25 as that part's
  refusal, keeps the part's fields, and accepts nothing; it also counts as an edit of that
  part (§S4-11): every part below it goes back to not accepted, the result disappears, and
  the files those parts wrote are deleted, so that a half-written file never feeds a later
  core.
- **Removal:** when the Sitting app exits normally (its window closed, or quit), it waits
  for any running core to return and removes the whole directory (architect Q1, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L9 "directory removed on the app's exit (S6 is deferred)").
  A killed process cannot remove it; it lives on the RAM disk until power-off, and the next
  start removes it (**Where**, step 1).
- **Closing asks first** (STOP 5): closing the window while S3 holds any input (a ticked
  box, a picked source, or text in any field) keeps the window open and shows S4-T28 with
  two buttons, S4-T30 then S4-T29; S4-T30 has the focus and is the default (Enter and
  Escape choose it). S4-T29 exits the app (the removal above); S4-T30 closes only the
  question. The question is shown in place of the page it was raised over (S3 or the words view), and S4-T30 shows that page again as it was. With no input, closing exits at once. A stray close then costs one click, not
  the draws.
- Nothing written here is public except `in/root-1.letters`; nothing goes to a plan stick
  (stage 4 has none).

## S4-13 Texts (every text the holder sees, with its source)

Block kinds: `gui` new wording (PROVISIONAL); `arch` the architect's text, verbatim; `mr-const
<path>#<NAME>` an mr string constant at 08b6ccb7, verbatim; `mr-sub <path>` each line occurs
in that mr file at 08b6ccb7; `mr-line <row>` a line row `<row>` (§S4-14) prints, less its
`mr: ` prefix.

```text S4-T1 gui
Make a root
```
(S3's name in note §7.3, at mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L2361 "| S3 | Make a root: names letters (checklist B … P, or \"no letter\")".)

```text S4-T2 arch
Letters this root's plate names
```

```text S4-T3 arch
the letters you plan to grow from this root
```

```text S4-T4 arch
No letter
```

```text S4-T5 mr-const crates/mr-cli/src/root.rs#NONE_WARNING
warning: `--letters none`: this plate will name no letter, so the plate alone tells no one which letters it grows: without a card of this Refugium or its kit notes, `mr child` grows only the letters typed in `--letters`, and the plate's words 1–2 name nothing. Its first card must still grow at least one seat from it
```

```text S4-T6 arch
tick the letters you plan to grow from this root, or No letter
```

```text S4-T7 arch
No letter names no letter: tick it alone
```

```text S4-T8 gui
Where the draws come from
```

```text S4-T9 gui
Coins: 237 coin flips, H or T
Dice: at least 92 dice rolls, 1 to 6 (99 recommended)
Pills: 22 Entropia pill draws, one pill tossed per draw
```
(Each is mr's `--from` help for that value, at mr:crates/mr-cli/src/root.rs@08b6ccb7:L42 "/// At least 92 dice rolls, 1 to 6 (99 recommended).", with its name in front.)

```text S4-T10 mr-const crates/mr-cli/src/root.rs#TOSS_RULE
ONE DRAW = ONE PILL TOSSED: shake the bag, take one pill, toss it in your hand, type only the word facing up (never the other side), put the pill back; 22 draws
```

```text S4-T11 mr-sub crates/mr-cli/src/root.rs
type your 237 coin flips (H or T), on as many lines as you like
type your dice rolls (1 to 6; at least 92, 99 recommended), on as many lines as you like
type the 22 words that landed face up, one draw at a time, on as many lines as you like
```
(The draws labels for coins, dice and pills: mr's prompts less ", then an empty line to
end:".)

```text S4-T12 mr-sub crates/mr-cli/src/root.rs
this root's passphrase (empty for none; not shown)
this root's passphrase again
```
(The two passphrase labels: mr's prompts less the colon.)

```text S4-T13 mr-const crates/mr-codec/src/error.rs#T22_ROOT_FORM
warning: passphrases are hard to remember over years. Forget this one and the root plate restores nothing: the seeds it made then live only on your signers (and heirs' plates), and are lost when those signers are; nothing can recover it, not `mr`, not a plate, not a kit. `mr` writes it nowhere: keep it apart from every plate and every kit, and rehearse typing it every year (your kit's yearly `mr child --check` line tests it)
```

```text S4-T14 mr-line A-1
root fingerprint with this passphrase: 3c69d3d5 (screen only: compare it with what `mr child` and `create` print; never write it down)
```
(The form: `3c69d3d5` is the root's master fingerprint, eight lowercase hex digits.)

```text S4-T15 arch
no passphrase applied: this is the fingerprint of the 24 words alone
```

```text S4-T16 arch
a passphrase was applied: this is the fingerprint of the 24 words with it; the same words with no passphrase or another one give another fingerprint
```

```text S4-T17 gui
Next
```

```text S4-T18 gui
Show the words
```

```text S4-T19 gui
This root's 24 words
```

```text S4-T20 gui
Write these 24 words on paper, in this order.
```

```text S4-T21 mr-line A-1
this plate names letters B and D: the letters you PLAN to grow from it; its first card may grow any letter B … P from it, and that card and its kit notes list every letter it grows
```
(The form for other letters: rows A-5 (`C`) and A-6 (`B, C and D`).)

```text S4-T22 mr-line A-2
this plate names no letter: its first card may grow any letter B … P from it, and that card and its kit notes list every letter it grows
```

```text S4-T23 mr-const crates/mr-cli/src/root.rs#ENGRAVE
engrave this root only after `create` accepts it, as the ms1 string `create` then prints for it; until then the words live on paper at this sitting
```

```text S4-T24 mr-line A-1
destroy nothing until T8 has passed on each root's kept plate and the closing checklist's `verify` lines pass; then destroy this paper root, every paper copy of its children's words, the record of your flips, rolls or draws, for each root every plate of it but the one that passed T8, every heir plate that failed its check (grind or cut through every character), and any copy of an ms1 string `create` printed that is written on paper, photographed or saved in a file (never a plate this line keeps: each root's plate that passed T8, each heir's plate that passed its check, and the hot child's plate where a role lists `hot`): each is this root or a seed it made; see "The first sitting" in `mr --help`
```

```text S4-T25 gui
could not write <path>: <the system's reason>
```
(`<path>` is the file's full path; `<the system's reason>` is the operating system's
error text.)

```text S4-T26 gui
Back to Make a root
```

```text S4-T27 gui
could not read <path>: <the system's reason>
```

```text S4-T28 gui
Close Make a root? What you entered here, and the root's words if they were made, are removed from this computer: write the words down first.
```

```text S4-T29 gui
Close
```

```text S4-T30 gui
Cancel
```

```text S4-T31 gui
could not make <path>: <the system's reason>
```

```text S4-T32 gui
another Sitting app is using <path>: close it first
```
(`<path>` is the place's full path; `<the system's reason>` is the operating system's
error text.)

**Refusals** (draws part S4-R1 to S4-R8, passphrase part S4-R9):

```text S4-R1 mr-line R-1
coins: give exactly 237 flips (H/T), you gave 2
```

```text S4-R2 mr-line R-3
coins: flip 1 is not H or T (or 1 or 0)
```

```text S4-R3 mr-line R-5
dice: at least 92 rolls, you gave 3
```

```text S4-R4 mr-line R-6
dice: roll 1 is not a digit 1 to 6
```

```text S4-R5 mr-line R-8
pills: give exactly 22 draws, you gave 1
```

```text S4-R6 mr-line R-9
pills: draw 22 is not a word of the BIP-39 English list
```

```text S4-R7 mr-line R-10
every source gives mixed bits: this input is a test pattern or a mistake
```

```text S4-R8 mr-line R-11
root 1 is made from a published test vector's draws: its words are guessable from the spec; make a new root from new draws
```

```text S4-R9 mr-line R-12
root 1's passphrase and its repeat differ
```

The numbers in S4-R1 to S4-R6 are the count or position mr-codec reports (rows R-2, R-4,
R-7 give other values). An empty draws field gives S4-R1 with 0 for coins and S4-R5 with 0
for pills (rows R-1b, R-8b), and S4-R3 with 0 for dice.

**mr texts the GUI does not show** (the rows print them):

```text S4-X1 mr-const crates/mr-codec/src/error.rs#HISTORY_OFF_LINE
on the offline computer, before typing a root or any words: start a shell that keeps no history (bash or zsh: `unset HISTFILE` as its first command; fish: start it as `fish --private`; dash keeps none), or use a live system with no persistent storage
```

```text S4-X2 mr-sub crates/mr-cli/src/root.rs
type your 237 coin flips (H or T), on as many lines as you like, then an empty line to end:
type your dice rolls (1 to 6; at least 92, 99 recommended), on as many lines as you like, then an empty line to end:
type the 22 words that landed face up, one draw at a time, on as many lines as you like, then an empty line to end:
```

```text S4-X3 mr-sub crates/mr-cli/src/root.rs
this root's passphrase (empty for none; not shown):
this root's passphrase again:
```

## S4-14 mr rows (run by the gate)

The gate runs each row's `run` with `MR` (it checks `$MR --version` names the commit
first), feeds `stdin` (`$NAME` is an input below; `\n` a line break), and checks the exit
code, every `out`/`err` whole line (`@ID` stands for that block's text, one line per block
line used), `out~`/`err~` substrings, `out!`/`err!` absent substrings, and, with `exact`,
that stdout and stderr hold exactly the listed lines in that order (each line compared
without trailing spaces). Test seeds and draws only; signet.

```gate-env
mr-rev 08b6ccb7
arch coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11
input P literal orbit sudden lamp vessel cradle ozone fiber humble tunnel walnut eager spice ritual blanket canyon mirror pledge zebra harbor velvet quarter anchor
input PZ literal orbit sudden lamp vessel cradle ozone fiber humble tunnel walnut eager spice ritual blanket canyon mirror pledge zebra harbor velvet quarter bitcoinz
input PV literal abandon ability able about above absent absorb abstract absurd abuse access accident account accuse achieve acid acoustic acquire across act action actor
input PO words 22 orbit
input C repeat 237 HTTHTHHHTT
input CL repeat 237 hTTHTHHHTT
input C238 repeat 238 HTTHTHHHTT
input CH repeat 237 H
input D repeat 99 3615242563
input D7 repeat 99 7615242563
input D4 repeat 99 4
input WA literal anxiety above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen elegant
```

Roots made (rows A):

```mr-cmd A-1
run mr --network signet root --letters B,D --from pills
stdin $P\n\n\n\n
exit 0
exact
out @S4-T21
out @S4-T23
out @S4-T24
err @S4-X1
err @S4-T10
err type the 22 words that landed face up, one draw at a time, on as many lines as you like, then an empty line to end:
err this root's passphrase (empty for none; not shown):
err this root's passphrase again:
err @S4-T14
err anxiety above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen elegant
```

```mr-cmd A-2
run mr --network signet root --letters none --from pills
stdin $P\n\nab\nab\n
exit 0
exact
out @S4-T22
out @S4-T23
out @S4-T24
err @S4-T5
err @S4-X1
err @S4-T10
err type the 22 words that landed face up, one draw at a time, on as many lines as you like, then an empty line to end:
err this root's passphrase (empty for none; not shown):
err this root's passphrase again:
err @S4-T13
err root fingerprint with this passphrase: a7b59809 (screen only: compare it with what `mr child` and `create` print; never write it down)
err abandon above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen enlist
```

```mr-cmd A-3
run mr --network signet root --letters B,D --from coins
stdin $C\n\n\n\n
exit 0
out @S4-T21
err type your 237 coin flips (H or T), on as many lines as you like, then an empty line to end:
err root fingerprint with this passphrase: 9a63e0b1 (screen only: compare it with what `mr child` and `create` print; never write it down)
err anxiety above rice inch tool siren napkin chair entire now comic frame rice inch tool siren napkin chair entire now comic frame rice isolate
err! ONE DRAW = ONE PILL TOSSED
```

```mr-cmd A-4
run mr --network signet root --letters B,D --from dice
stdin $D\n\n\n\n
exit 0
out @S4-T21
err type your dice rolls (1 to 6; at least 92, 99 recommended), on as many lines as you like, then an empty line to end:
err root fingerprint with this passphrase: 7a653ef1 (screen only: compare it with what `mr child` and `create` print; never write it down)
err anxiety able inner sight refuse grape pupil athlete pet genuine grace rival clap aisle aerobic guitar organ legend orphan measure behave fancy parade since
```

```mr-cmd A-5
run mr --network signet root --letters C --from pills
stdin $P\n\n\n\n
exit 0
out this plate names letters C: the letters you PLAN to grow from it; its first card may grow any letter B … P from it, and that card and its kit notes list every letter it grows
err root fingerprint with this passphrase: 564ba2c9 (screen only: compare it with what `mr child` and `create` print; never write it down)
err advice above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen drastic
```

```mr-cmd A-6
run mr --network signet root --letters B,C,D --from pills
stdin $P\n\n\n\n
exit 0
out this plate names letters B, C and D: the letters you PLAN to grow from it; its first card may grow any letter B … P from it, and that card and its kit notes list every letter it grows
err root fingerprint with this passphrase: 4c9203db (screen only: compare it with what `mr child` and `create` print; never write it down)
err asthma above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen duty
```

```mr-cmd A-7
run mr --network signet root --letters none --from pills
stdin $P\n\n\n\n
exit 0
out @S4-T22
err root fingerprint with this passphrase: affcf9f1 (screen only: compare it with what `mr child` and `create` print; never write it down)
err abandon above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen enlist
err! @S4-T13
```

```mr-cmd A-H
run mr --network signet root --help
exit 0
lines 25
out~ The letters this root's plate names: the letters you plan to grow from it, B to P, comma-separated, or `none`
out~ 22 Entropia pill draws, one pill tossed per draw
```

Refusals (rows R; the GUI shows the `err` line less `mr: `):

```mr-cmd R-1
run mr --network signet root --letters B,D --from coins
stdin HT\n\n
exit 2
err mr: coins: give exactly 237 flips (H/T), you gave 2
err! passphrase
```

```mr-cmd R-1b
run mr --network signet root --letters B,D --from coins
stdin \n
exit 2
err mr: coins: give exactly 237 flips (H/T), you gave 0
```

```mr-cmd R-2
run mr --network signet root --letters B,D --from coins
stdin $C238\n\n
exit 2
err mr: coins: give exactly 237 flips (H/T), you gave 238
```

```mr-cmd R-3
run mr --network signet root --letters B,D --from coins
stdin $CL\n\n
exit 1
err mr: coins: flip 1 is not H or T (or 1 or 0)
err! passphrase
```

```mr-cmd R-4
run mr --network signet root --letters B,D --from coins
stdin $CH\n\n
exit 1
err mr: every source gives mixed bits: this input is a test pattern or a mistake
```

```mr-cmd R-5
run mr --network signet root --letters B,D --from dice
stdin 123\n\n
exit 1
err mr: dice: at least 92 rolls, you gave 3
```

```mr-cmd R-6
run mr --network signet root --letters B,D --from dice
stdin $D7\n\n
exit 1
err mr: dice: roll 1 is not a digit 1 to 6
```

```mr-cmd R-7
run mr --network signet root --letters B,D --from dice
stdin $D4\n\n
exit 1
err mr: every source gives mixed bits: this input is a test pattern or a mistake
```

```mr-cmd R-8
run mr --network signet root --letters B,D --from pills
stdin orbit\n\n
exit 1
err mr: pills: give exactly 22 draws, you gave 1
err! passphrase
```

```mr-cmd R-8b
run mr --network signet root --letters B,D --from pills
stdin \n
exit 1
err mr: pills: give exactly 22 draws, you gave 0
```

```mr-cmd R-9
run mr --network signet root --letters B,D --from pills
stdin $PZ\n\n
exit 1
err mr: pills: draw 22 is not a word of the BIP-39 English list
err! bitcoinz
```

```mr-cmd R-10
run mr --network signet root --letters B,D --from pills
stdin $PO\n\n
exit 1
err mr: every source gives mixed bits: this input is a test pattern or a mistake
```

```mr-cmd R-11
run mr --network signet root --letters B,D --from pills
stdin $PV\n\n
exit 1
err mr: root 1 is made from a published test vector's draws: its words are guessable from the spec; make a new root from new draws
```

```mr-cmd R-12
run mr --network signet root --letters B,D --from pills
stdin $P\n\nab\nac\n
exit 1
err mr: root 1's passphrase and its repeat differ
err! root fingerprint
```

```mr-cmd R-13
run mr --network signet root --letters none,B --from pills
stdin $P\n\n\n\n
exit 2
err mr: `--letters none` names no letter: give it alone
```

Cross-checks (rows X): the fingerprint a GUI root shows is the one `mr child` prints from
the same words, and the page the destroy line names exists.

```mr-cmd X-1
run mr --network signet child --letters B
stdin $WA\n\n\n\n
exit 0
err~ root fingerprint with this passphrase: 3c69d3d5; network signet
```

```mr-cmd X-2
run mr --network signet procedure the-first-sitting
exit 0
out~ The first sitting
```

## S4-15 GUI rows (expected results)

Each row is one holder's path through S3 and the words view. `same-as` names the mr row
whose output the GUI must equal; the gate checks each row's `fp` and `words` against that
row's real output, and each `refusal` against its `err` line. The build's tests
(§S4-17) assert these rows.

```gui-row G-1
same-as A-1
letters B,D
source pills
draws $P
passphrase (empty) (empty)
files in/root-1.letters "B,D\n"; in/root-1.passphrase "\n"; out/root-1.words the words then "\n"
shows S4-T2, S4-T3, boxes, Next; S4-T8, S4-T9, S4-T10, the pills label of S4-T11, Next; S4-T12, Next; fingerprint line; S4-T15; S4-T18
fp 3c69d3d5
words anxiety above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen elegant
view S4-T19, S4-T20, the 24 numbered words, S4-T21, S4-T23, S4-T24, S4-T26
```

```gui-row G-2
same-as A-2
letters No letter
source pills
draws $P
passphrase ab ab
files in/root-1.letters "none\n"; in/root-1.passphrase "ab\n"
shows S4-T5 under the boxes from the tick on; S4-T13 before the fingerprint line; S4-T16
fp a7b59809
words abandon above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen enlist
view S4-T22 in place of S4-T21
```

```gui-row G-3
same-as A-3
letters B,D
source coins
draws $C
passphrase (empty) (empty)
shows no S4-T10; the coins label of S4-T11; S4-T15
fp 9a63e0b1
words anxiety above rice inch tool siren napkin chair entire now comic frame rice inch tool siren napkin chair entire now comic frame rice isolate
```

```gui-row G-4
same-as A-4
letters B,D
source dice
draws $D
passphrase (empty) (empty)
fp 7a653ef1
words anxiety able inner sight refuse grape pupil athlete pet genuine grace rival clap aisle aerobic guitar organ legend orphan measure behave fancy parade since
```

```gui-row G-5
same-as A-7
letters No letter
source pills
draws $P
passphrase (empty) (empty)
shows no S4-T13; S4-T15
fp affcf9f1
words abandon above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen enlist
```

```gui-row G-6
letters none ticked
refusal-text @S4-T6
keeps every tick; no source part
```

```gui-row G-7
letters No letter and B
refusal-text @S4-T7
keeps every tick; S4-T5 still shown; no source part
```

```gui-row G-8
same-as R-1
letters B,D
source coins
draws HT
refusal @S4-R1
keeps the draws field "HT"; no passphrase part; no in/root-1.draws
```

```gui-row G-9
same-as R-3
letters B,D
source coins
draws $CL
refusal @S4-R2
keeps the draws field
```

```gui-row G-10
same-as R-6
letters B,D
source dice
draws $D7
refusal @S4-R4
keeps the draws field
```

```gui-row G-11
same-as R-9
letters B,D
source pills
draws $PZ
refusal @S4-R6
keeps the draws field; the refusal does not hold the word bitcoinz
```

```gui-row G-12
same-as R-10
letters B,D
source pills
draws $PO
refusal @S4-R7
clears the draws field; no in/root-1.draws
```

```gui-row G-13
same-as R-11
letters B,D
source pills
draws $PV
refusal @S4-R8
clears the draws field; no in/root-1.draws
```

```gui-row G-14
same-as R-12
letters B,D
source pills
draws $P
passphrase ab ac
refusal @S4-R9
clears both passphrase fields; keeps letters and draws accepted; no in/root-1.passphrase; no result
```

```gui-row G-15
same-as A-1
letters B,D
source pills
draws $P
passphrase (empty) (empty)
then untick B and D, tick C
expects the result and the source, draws and passphrase parts' acceptance gone; out/root-1.words, in/root-1.draws and in/root-1.passphrase deleted; every field's text kept; after Next three times, the result of row A-5
fp 3c69d3d5
words anxiety above thank settle tragic oblige moon violin pulp jewel female rent chief million staff riot attend hole crunch wise employ mouse kitchen elegant
```

(G-15's `fp` and `words` are the result before the change, the one that must disappear.)

## S4-16 The online CI gate (architect Q3)

- **The check** replaces note §7.1's, which cannot fail (F1; erratum S4-E1). Committed as
  `scripts/sitting-feature-check.sh`, run in the policy job beside `scripts/codec-check.sh`
  (at rw:.github/workflows/ci.yml@a7fbb7e:L381 "bash scripts/codec-check.sh"):

```cargo-gate
check cargo tree --locked -e features -i mr-gui -p mr-gui
needle mr-gui feature "sitting"
old cargo tree -e features -p mr-gui
```

  The script runs `check` (the online release passes no `--features`, so neither does the
  check) and captures its stdout and exit status. It **fails** when cargo exits non-zero
  (a bare `cargo tree … | grep` pipeline passes when cargo itself fails, since grep then
  sees nothing: §S4-20 item 13), and when any stdout line contains `needle`. It prints
  `sitting-feature-check: ok (the online graph has no mr-gui sitting feature)` and exits 0
  otherwise.
- **The self-test** (`scripts/sitting-feature-check.sh --self-test`, same job): runs
  `check` with `--features sitting` added and fails unless cargo exits 0 and a line
  contains `needle`; then runs it with `-i mr-gui-no-such-package` in place of `-i mr-gui`
  (cargo exits 101 with empty stdout) and fails unless the check's own logic reports a
  failure for it. (`-p` with an unknown package is no such control: `cargo tree` then
  exits 0 and prints the `-i` crate's tree.) It prints
  `sitting-feature-check self-test: ok`.
- The gate (§S4-22) runs `check` and `old` on a scratch crate named `mr-gui`, showing both
  directions: off, `check` prints no `needle` line; with `--features sitting` and with
  `default = ["sitting"]`, it prints one; and `old` prints none even with `default =
  ["sitting"]` (F1); and with `-i mr-gui-no-such-package` cargo exits non-zero with
  empty stdout, which a bare `grep` pipeline would pass.
- **The Linux job** adds `cargo nextest run --locked -p mr-gui --features sitting
  --all-targets --no-fail-fast` and `cargo clippy --locked -p mr-gui --features sitting
  --all-targets -- -D warnings` beside its workspace runs (at rw:.github/workflows/ci.yml@a7fbb7e:L260 "cargo nextest run --locked --workspace --all-targets --no-fail-fast").
  These `.github/` edits belong to the Part B build PR, which says so in its description.

## S4-17 Tests

**Existing tests that change:** one, from the rev bump (§S4-4), not from the Sitting: mr's `CreateRequest` gained `accept_grown_cosigner`, so refugium-view's `create_request_fields_exhaustive` destructures it and checks it is left at its default, `false` (erratum PE-4). Without `sitting` the app is unchanged (§S4-4), and
no wallet test names the feature, the comment or the files.

**New tests** (TRACE row names). `crates/mr-gui/tests/sitting_root.rs` and
`sitting_screen.rs` are `#![cfg(feature = "sitting")]`; `sitting_build.rs` holds one test
per build. Each is RED before its build step.

| Test | File | Asserts |
|---|---|---|
| w14s4_root_core_rows | sitting_root.rs | rows G-1 to G-5 through the cores alone (a temp dir): `out/root-1.words` holds the row's `words` then LF, the fingerprint line holds its `fp`, T22's line is given only for G-2 |
| w14s4_root_core_refusals | sitting_root.rs | rows G-8 to G-14: the refusal text exactly (S4-R1, R2, R4, R6, R7, R8, R9), whether the field is kept or cleared, and that no later file exists; plus empty draws for each source (S4-R1, S4-R3, S4-R5 with 0) |
| w14s4_root_files_layout | sitting_root.rs | §S4-12: the directory and `in/`, `out/` 0700, each file 0600, the exact contents of rows G-1 and G-2; the exit cleanup removes the directory; every core takes the directory as `&Path` |
| w14s4_letters_rules | sitting_root.rs | §S4-6: rows G-6, G-7; the letters file and mask for B,D (`0x5000`), C, B,C,D and No letter |
| w14s4_s3_checklist_boxes | sitting_screen.rs | the boxes are B to P once each in order, then S4-T4; no box A (architect (c)) |
| w14s4_s3_order_on_screen | sitting_screen.rs | row G-2 on screen: the texts appear in §S4-5's order; S4-X1 and "then an empty line to end" appear nowhere |
| w14s4_s3_none_warning_on_tick | sitting_screen.rs | S4-T5 shows from the tick of S4-T4 and goes on untick |
| w14s4_s3_toss_rule_pills_only | sitting_screen.rs | S4-T10 only while Pills is picked; each source's label |
| w14s4_s3_draws_field_unguarded | sitting_screen.rs | the draws field keeps input P (22 BIP-39 words) as typed: it is no `GuardedField` (M9) |
| w14s4_s3_refusal_keeps_or_clears | sitting_screen.rs | rows G-8, G-12 on screen |
| w14s4_s3_passphrase_mismatch | sitting_screen.rs | row G-14 on screen |
| w14s4_s3_change_drops_results | sitting_screen.rs | row G-15, and a late core result for an older generation is dropped |
| w14s4_words_view_rows | sitting_screen.rs | rows G-1 and G-2's words views: the 24 numbered words in order, then the lines of §S4-10 (the G14 line after the words; the words not selectable; S4-T26 the only button); a words file of 23, 25 or 0 words gives S4-T27's form with the reason "not a list of 24 words", no word, and S4-T26 the only button |
| w14s4_sitting_dir_start | sitting_root.rs | §S4-12 **Where**, with two temp-dir places: a leftover directory holding files is removed and made again empty, 0700, locked; a directory locked through another open handle gives S4-T32 and is left as it was; a symlink at the first place falls to the second; both places failing give S4-T31 twice |
| w14s4_close_asks | sitting_screen.rs | §S4-12 **Closing asks first**: a close with no input exits; with a box ticked it shows S4-T28, S4-T30, S4-T29; S4-T30 keeps every field and the window; S4-T29 exits; raised over the words view, the question replaces the words and S4-T30 shows the words view again |
| w14s4_online_binary_lacks_sitting_texts | sitting_build.rs | without `sitting`: the bytes of `CARGO_BIN_EXE_mr-gui` hold neither S4-T2 nor S4-T10 |
| w14s4_sitting_binary_has_sitting_texts | sitting_build.rs | with `sitting`: they hold both (the control that the scan can see them) |

The CI check and its self-test (§S4-16) are run, not unit tests: the Part B build shows
the check fail once on a scratch `default = ["sitting"]` and pass on the real graph.

## S4-18 Errata (rulings against existing text)

Each erratum is owed to the repo that owns the text (§S4-20). The W-14 note is frozen, so
its errata are decided here and mr's FOLLOWUPS gets one pointer entry; the note itself is
not edited (memory `w14-staged`).

- **S4-E1** (note §7.1, mr). At mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L2338-L2339 "(`cargo tree -e features -p mr-gui` shows no `sitting`)"
  read: "(`scripts/sitting-feature-check.sh` in refugium-wallet: `cargo tree --locked -e
  features -i mr-gui -p mr-gui` prints no `mr-gui feature "sitting"` line, a cargo error
  fails it, and its self-test prints the line with `--features sitting`)". Justification:
  the old command never prints the root crate's own features, so it cannot fail (architect
  F1, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L60 "So note §7.1's D13 gate (\"`cargo tree -e features -p mr-gui` shows no `sitting`\") cannot fail.").
- **S4-E2** (note §7.1, mr). At mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L2330 "It enables the `mnemonic-final-word` dependency."
  read: "In stage 4 it enables nothing (`sitting = []`); the seed-making phase makes it
  enable the `mnemonic-final-word` dependency." Justification: S2 is deferred with the
  crate split (architect Q1, Q3 "the seed-making phase makes it `sitting = [\"dep:mnemonic-final-word\"]`").
- **S4-E3** (note §3.6, mr). At mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L819 "removed by the sitting's wipe"
  read: "removed when the Sitting app exits (and by the sitting's wipe)". Justification:
  S6 (the close) is deferred, so the app's exit removes it (architect Q1, L9).
- **S4-E4** (note §10 stage map, mr). Row 4 (at mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L2878 "| 4 | Seed making and the Sitting build |")
  reads: "| 4 | The first Sitting build: Make a root | §3.6 root rows (L818-L835); §7.1
  (L2322-L2340, with S4-E1, S4-E2); §7.3 S3 (L2361) | Q2, MD13 (c), MD16; G14's Sitting
  reuse | mr-gui; mr: step 1 (`mr root`'s texts into mr-codec) |"; the rest of the old row
  goes to the two new phases of §S4-19. Justification: walk 1, 7, 8 and 10 defer seed
  making, engraving, the plan stick and the close (architect Q1).
- **S4-E5** (mr `design/FOLLOWUPS.md`, `mr-gui-m0-library-api`). At mr:design/FOLLOWUPS.md@08b6ccb7:L1201 "**M0d (sitting calls, feature `sitting`):**"
  read "**M0d (sitting calls):**", and the bullet gains at its end: "MD13 (c): mr-codec
  takes no `sitting` feature; the Sitting build is mr-gui's feature." (architect Q3's text,
  at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L47 "MD13 (c): mr-codec takes no `sitting` feature; the Sitting build is mr-gui's feature.").
  Its clauses that gate items "behind `sitting` (off by default; `mr-cli` enables it)", the
  `#[used]` marker and the compile-fail test are void under that sentence. Justification:
  MD13 (c) holds (architect Q3).
- **S4-E6** (wallet `Cargo.toml`). The comment at rw:Cargo.toml@a7fbb7e:L42-L44 "# Plan A0: the online build takes mr-codec WITHOUT the `sitting` feature"
  becomes (architect Q3's text, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L45 "the offline Sitting screens sit behind mr-gui's own"):

```text S4-E6 arch
# mr-codec has no features (MD13 (c)); the offline Sitting screens sit behind mr-gui's own `sitting` feature.
```

  followed by one line naming the pinned commit: `# Pinned by git rev to mnemonic-refugium
  master <short sha> (<PR>).` with Part A's merge.
- **S4-E7** (wallet `design/IMPLEMENTATION_PLAN_mr_gui_v1.md`). Justification for each:
  MD13 (c) and the replaced gate (architect Q3).
  - The M0d heading (at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L1062 "**M0d. Sitting calls and the `sitting` feature.**")
    reads "**M0d. Sitting calls.**", and a paragraph is inserted directly after M0d's
    first paragraph: "Erratum (W-14 stage 4, design/SPEC_w14s4_root.md S4-E7): MD13 (c)
    holds: mr-codec takes no `sitting` feature, so nothing in mr-codec is gated. The
    sentences of M0d that put items behind a `mr-codec` feature `sitting`, have `mr-cli`
    enable it, add the `#[used]` marker static, or test that gated calls are absent
    without the feature are void (at L1086-L1095 and its Done when). The Sitting build is
    mr-gui's own `sitting` feature." (The voided text starts at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L1086 "reads seeds sits behind a `mr-codec` cargo feature `sitting`, off by default".)
  - A0d (at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L1416-L1417 "The online `mr-gui` depends on `mr-codec` without `sitting`; only the Sitting build enables it.")
    reads "The online `mr-gui` is built without mr-gui's own `sitting` feature; only the
    Sitting build enables it (MD13 (c): mr-codec has no features)."; and (at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L1419-L1420 "`cargo tree -e features` over `mr-codec` fails if `sitting` is on in the online build and off in the Sitting build")
    reads "`scripts/sitting-feature-check.sh` fails if mr-gui's `sitting` feature is on in
    the online build (`cargo tree --locked -e features -i mr-gui -p mr-gui` prints `mr-gui
    feature \"sitting\"`, or cargo fails), and its self-test fails if the line is missing
    with `--features sitting`".
  - (at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L1423 "which enables `mr-codec`'s")
    the clause ", which enables `mr-codec`'s" is deleted.
  - The public-API listing (at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L1430 "a public-API listing of `mr-codec` without `sitting`")
    and M0d's marker static check (at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L1438 "M0d's marker static is checked present in the Sitting build")
    are void: mr-codec has no ungated/gated split, so its public API names `Seed` and
    `Xpriv` in both builds; the online build stays word-free by having no word field
    (§S4-4) and by `scripts/sitting-feature-check.sh`.
  - (at rw:design/IMPLEMENTATION_PLAN_mr_gui_v1.md@a7fbb7e:L2331 "built with `mr-codec`'s `sitting` feature")
    reads "built with mr-gui's `sitting` feature".
- **S4-E8** (wallet `design/SPEC_ui_refugium_wallet.md` §10.3). After "It writes exactly
  four kinds of file" paragraph's last sentence (at rw:design/SPEC_ui_refugium_wallet.md@a7fbb7e:L5379 "It writes exactly four kinds of")
  add: "The Sitting build (mr-gui's `sitting` feature, run only on the offline computer,
  design/SPEC_w14s4_root.md) writes none of these: it writes only the four files of its
  sitting directory (§S4-12 there), which hold the root's draws, passphrase and words, and
  removes that directory when it exits." Justification: the Sitting build is a second
  writer the paragraph does not know (architect Q1's file layer). SPEC_ui §4.6.1 needs no
  erratum: it is the online app's (at rw:design/SPEC_ui_refugium_wallet.md@a7fbb7e:L2949 "#### 4.6.1 The online app").
- **S4-E9** (note §3.6, mr). At mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L818-L819 "`/run/refugium-sitting/` on the live image's RAM disk, mode 0700, created when the Sitting build starts"
  read: "`/run/refugium-sitting/` on the live image's RAM disk, or, when that cannot be
  made (a Sitting build run by a user, not root), `$XDG_RUNTIME_DIR/refugium-sitting/`,
  mode 0700 and locked while the app runs, created when the Sitting build starts (a
  leftover of a killed run is removed first; one another running Sitting app holds is
  refused)" (S4-E3 still applies to the rest of L819). Justification: on an ordinary Linux
  desktop `/run` is root's, so the first testable build could not start as a user; the
  fallback is a per-user RAM disk, and only the start names either path (STOP 4).

## S4-19 Deferred

| Item | Goes to |
|---|---|
| S2 (make a seed, Guided and Advanced), §3.1-3.2, §3.5 crate split, §8.5, M10, the `making-a-lettered-seed` page, the entropy-penalty texts (architect (b)) | new phase **W-14 Sitting seed making** |
| S5 (engrave), the SeedHammer payload and seed backup (walk 7), S6 (close) | new phase **W-14 Sitting engrave and close** |
| S1 (plan in) and the plan stick (walk 8), the plan structure with its grown-plan field (Q6) | the online→Sitting hand-off spec, before 5a's GUI half |
| §3.7 sentences: the root no-card route, T20c/T20r, TX10, the addendum pointer | the own-root form (unscheduled: Brian's) |
| §3.7 `--parent -` half and MD34's sentence | stage 5a |
| S4, S5m, grown seeds and their files | stages 5a and 5b |
| the hardening of the file layer (secret handling), with a check that the fallback place of §S4-12 is a RAM disk (`XDG_RUNTIME_DIR` is trusted to be one) | the note's existing deferred FOLLOWUPS item |

(Architect Q1, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L12-L15 "new phase **W-14 Sitting seed making**", and Q4.)

## S4-20 Build impact (FOLLOWUPS `owed-to-build` lines)

1. (mr, Part A) The move and the two functions of §S4-1; test
   `w14s4_app_root_texts_public` RED then GREEN; its TRACE row in mr
   `design/TRACE_mr_v0_1.md`; the whole mr suite and this spec's gate rows A-1 to A-7, A-H
   pass on the PR's `mr` (§S4-2).
2. (mr, Part A) `design/SPEC_mr_codec_api.md`'s inventory line (at mr:design/SPEC_mr_codec_api.md@08b6ccb7:L134 "app/root.rs       from root.rs (`ask_root_passphrase`)")
   reads "app/root.rs from root.rs (`ask_root_passphrase`); W-14 stage 4 adds, from
   mr-cli's root.rs, `NONE_WARNING`, `TOSS_RULE`, `ENGRAVE`, `mask_of_letters`,
   `mask_letters`, and the new `plate_letters_line` and `screen_fingerprint_line`".
3. (mr) S4-E5 in `design/FOLLOWUPS.md`.
4. (mr) A FOLLOWUPS entry `w14s4-note-errata` pointing at S4-E1 to S4-E4 and S4-E9 (the note is
   frozen; this spec holds their text).
5. (wallet, Part B) The rev bump, `Cargo.lock` and S4-E6 (§S4-4).
6. (wallet, Part B) S4-E7 in `design/IMPLEMENTATION_PLAN_mr_gui_v1.md`.
7. (wallet, Part B) S4-E8 in `design/SPEC_ui_refugium_wallet.md`.
8. (wallet, Part B) mr-gui's `sitting` feature, `build.rs`, the start, S3, the words view,
   the file layer and the tests of §S4-4 to §S4-17.
9. (wallet, Part B) `scripts/sitting-feature-check.sh` with `--self-test`, its catalog row,
   the policy job running both, and the Linux job's `--features sitting` nextest and
   clippy runs (§S4-16); the script names no docs file, so `ci/code-docs-check.sh` passes
   without a new `CODE_DOCS` entry.
10. (mr, owed before the stage-4 plan gate) `plan-gate-cargo-doc-warnings`: the four plan
    gate scripts run `cargo doc` with `RUSTDOCFLAGS="-D warnings"`, and the stage-4 plan's
    gate (copied from `plan-w14s3-gate.sh`) carries it too (architect Q1 item 3, at coord:coordinator/agent-reports/architect-w14-stage4-mustdecides.md@808eba11:L10 "`plan-gate-cargo-doc-warnings` fix before the stage-4 plan gate").
11. (wallet, plan) The stage-4 plan names a TRACE row per new test of §S4-17.
12. (`deferred-minor`, w14-stage4) WORDING_REVIEW: the `gui` blocks S4-T1, T8, T9, T17 to
    T20, T25 to T32 go to mr `design/WORDING_REVIEW.md` (the coordinator, at landing).
13. (`deferred-minor`, w14-stage4) Architect report inaccuracies, measured: T7 runs without
    a tty (row R-12); `fj1_base`/`fj2_base` hold no `mr root` run; the Q3 pipeline passes
    when cargo fails (§S4-16 closes it).

## S4-21 STOPs (ruled)

Ruled by the architect on 2026-11-08 (design/agent-reports/architect-w14s4-spec-stops.md):
STOP 1 (a); STOP 2 (a); STOP 3 (a); STOP 4 (c) and (d), with a lock that refuses a
directory another running Sitting app holds (§S4-12); STOP 5 (b), asking on any input,
not only when words exist (§S4-12); STOP 6 (a). The options below are the record.

- **STOP 1. Where the G14 line shows.** Architect Q1 lists it on S3 before the words view
  ("sees the fingerprint line, the passphrase note and the G14 line, then the words view
  shows the 24 words … with the engrave and destroy lines"); architect Q2 (d) orders it
  after the words ("words, G14 line, ENGRAVE, `destroy_line()`"). Options: (a) the words
  view, after the words (Q2 (d), and `mr root`'s order); (b) S3, after the passphrase
  note. Recommendation (a): Q2 (d) is the explicit order, and `mr root` prints G14 after
  the words.
- **STOP 2. What a passphrase mismatch (T7) keeps.** `mr root` exits (exit 1), so the
  holder retypes everything; the architect gives the text, not what the GUI keeps.
  Options: (a) clear both passphrase fields, keep letters and draws accepted; (b) clear
  only the repeat; (c) keep both fields. Recommendation (a): which field was mistyped is
  unknown, and retyping both is two fields, not the draws (`minimize-user-work`).
- **STOP 3. Editing a part after a later part was accepted.** Correctness requires the
  later results go (wallet result-invalidation rule); what the holder keeps is undecided.
  Options: (a) every part stays editable; an edit drops the later parts' acceptance, files
  and the result, keeps all typed text (§S4-11); (b) as (a), but also clears the passphrase
  fields; (c) accepted parts lock, with a "Change" button that clears everything below.
  Recommendation (a): the fewest steps after a stray click, and no stale result.
- **STOP 4. The sitting directory: failures and leftovers.** On an ordinary Linux desktop
  `/run` is root's, so a Sitting build run by a user cannot make `/run/refugium-sitting/`
  (the first testable build runs exactly there); a crash or kill leaves the directory for
  the next start. Options for the location: (a) `/run/refugium-sitting/` only; if it
  cannot be made, the window shows one line "could not make /run/refugium-sitting/:
  <reason>" and nothing else; (b) `$XDG_RUNTIME_DIR/refugium-sitting/` (a per-user RAM disk
  on systemd systems), refusing as (a) when unset; (c) `/run/refugium-sitting/`, falling
  back to (b). For a leftover: (d) remove it and start fresh; (e) refuse until the holder
  removes it. Recommendation (c) and (d): (c) keeps the note's path where it can be made
  and lets a holder test on a desktop (needs an erratum to note §3.6); (d) because the
  leftover is this app's own secret data, which the sitting's wipe deletes anyway.
- **STOP 5. Leaving the words view and closing the app.** Options: (a) the words view has
  only S4-T26 (back to S3, everything kept), and closing the window removes the directory
  at once; (b) as (a), and closing the window while words exist asks first ("Close? The
  root's words are removed from this computer; write them down first." / Close / Cancel);
  (c) also "Make another root" (against "one root per sitting"). Recommendation (b): a
  stray close would cost the holder all their draws again (`minimize-user-work`, "survives
  a stray click").
- **STOP 6. Selectable words.** May the holder select and copy the words in the words view
  (clipboard on the offline computer)? Options: (a) plain, unselectable text (copying to
  paper only, walk 7); (b) selectable. Recommendation (a): the words leave the computer on
  paper only, and the clipboard is one more place to wipe. §S4-10 is written as (a).

## S4-22 What the gate checks and does not

`scripts/w14s4-spec-gate.sh <this spec>` (`--self-test <this spec>` plants one fault per
check; each must fail). Env: `MR` (default `mr`), `MR_REPO`, `COORD_REPO`, `MR_BUILD_REV`
(Part A's rerun). It checks:

1. every `(at <repo>:<path>@<commit>:L<n>[-L<m>] "<anchor>")` cite: the file at that
   commit, and the anchor in that line range (lines joined by spaces);
2. every text block: `mr-const` equals the mr constant at `mr-rev` (escapes resolved);
   `arch` occurs backquoted in the architect report; `mr-sub` lines occur in the mr file;
   `mr-line` equals a line its row prints (less `mr: `); block IDs are unique and every
   `@ID` and `S4-T`/`S4-R`/`S4-X` ID the spec uses is defined;
3. every `tests` list: each name is a `fn <name>(` in that mr file at `mr-rev`;
4. every `mr-cmd` row against the real binary (`$MR --version` must name `mr-rev`, or
   `MR_BUILD_REV`);
5. every `gui-row`: its `fp` is in its `same-as` row's fingerprint line, its `words` is a
   whole line that row prints, its `refusal` equals that row's `err` line less `mr: `;
6. the `cargo-gate` on a scratch crate `mr-gui` under `target/`: off, `--features
   sitting`, `default = ["sitting"]`, the old command, and a cargo error;
7. every `mr <subcommand>` in backquotes is a subcommand of mr's `Command` enum at
   `mr-rev`;
8. it lists the `not-run` commands as NOT RUN (build-owed);
9. no marker `pending STOP` followed by a number is left (every STOP is ruled).

```not-run
cargo nextest run --locked -p mr-codec --test codec_tests -E 'test(~w14s4_app_root_texts_public)'
cargo nextest run --locked -p mr-gui --features sitting --all-targets --no-fail-fast
cargo clippy --locked -p mr-gui --features sitting --all-targets -- -D warnings
bash scripts/sitting-feature-check.sh
bash scripts/sitting-feature-check.sh --self-test
```

It does **not** check: layout, colours, spacing or the spoken form; the `gui` wording
(PROVISIONAL); that a build follows this spec; the new tests (not written); the STOPs'
answers; the GUI rows' screen behaviour (only their mr cross-checks); the errata's
replacement texts against a later file (only that the cited old text is there); the
FOLLOWUPS entries (checked by hand in the author's report); `mr` flags beyond the rows.
