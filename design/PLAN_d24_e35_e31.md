# PLAN — D24-E35 + D24-E31: warnings above the fold, stuck Shift (slim)

**What this is.** The build plan for UI spec errata D24-E35 (mr's `warning: ` lines above
Create's "Show details" fold, (a), and the note under a tip warning, (c), P-28) and D24-E31
(W-38, the stuck Shift: the winit `ModifiersChanged` resync in `child.rs`) of
`design/SPEC_ui_refugium_wallet.md`, with the framework addendum's D24-E31 parts
(`design/SPEC_framework_slint.md` G-1, G-4 and §3's row "§5.5 keyboard operation"), and Brian's
REQUIRED LINES of 2026-10-25 for the Tab rows (below). D24-E35 (b) was built by walk-2 PR 3 and
has no step. It is a **slim plan**: the spec holds every decision, text and case; this plan
holds order, tests, gates, commit shapes and the names the implementer would otherwise choose.
Where the plan and the spec disagree, the spec wins and the plan is the defect. The plan's
author found two points open; Brian ruled both on 2026-10-25 (OP-1 (B), OP-2 (A), under "Open
points, ruled"); no point is open. Any other open point the implementer finds is a STOP.

**Starts from.** refugium-wallet main a9ee567 (PR 57, the D24-E35 and D24-E31 spec, merged after
review r2 at 0 C / 0 I), with this branch's spec erratum to D24-E31 item 6 (86f4918: the
Start rows take Brian's Tab form, OP-1 (B)). Slint 1.18.1, winit 0.30.13 (`Cargo.lock`). mr-codec moves from
922027fe to mnemonic-refugium PR #108's master merge commit (S0). Every mr text quoted below was
printed by `mr` built at 922027fe (`mr 0.1.0-dev (922027fe)`, run 2026-10-25) with " days"
appended where #108 adds it (eddde265 `crates/mr-codec/src/tip.rs` L238); the plan gate re-runs
both. The stop counts in "Measured" were measured at a9ee567 by `scripts/plan-d24-e35-e31-measure.rs`
(the plan gate's part "measure" re-runs it).

**Who builds it.** One Opus implementer (high effort), in one git worktree off `/tmp`,
test-first: each step's RED commit, then its GREEN commit, in the order below. It follows
`coordinator/RULES.md` and "Implementer protocol" here.

**What the build changes** (and nothing else): `Cargo.toml` and `Cargo.lock` (the mr-codec rev);
`crates/refugium-view` (`create`: the warning lines and the note; `route`: `Route::ALL`);
`crates/mr-gui` (`src/modifiers.rs` new, `src/lib.rs`, `src/child.rs`, `src/create_round.rs`,
`src/shell.rs`, `ui/round/create.slint`), their tests (`crates/mr-gui/tests/modifiers.rs` and
`crates/mr-gui/tests/w38_xvfb.rs` new); `scripts/w38-xvfb-diag.sh` (new, from 3f9f9a6);
`flake.nix` (the `xvfb` shell); `.github/workflows/ci.yml` (the `xvfb` job); the two spec checks
(`scripts/spec-d24-e35-check.py`, `scripts/spec-d24-e31-check.py`, as "Spec checks the build
flips" says); FOLLOWUPS. **The build PR touches CI files** (`.github/workflows/ci.yml`,
`flake.nix`) and says so in its description (RULES: "CI files in a PR"). No golden changes (no
golden shows Create at a tip of height 100 or a w38 row; `tests/screenshots.rs` passes
unchanged). Restore, Balance, Receive, Send and the Node screen do not change.

## REQUIRED LINES (Brian 2026-10-25), and where each is built

- **REQUIRED (a)** M-2: every wired real-window row names its screen and first asserts >= 3
  focus stops. Built in S4: `w38_real_x11_filter_wired_femtovg` and
  `w38_real_x11_filter_wired_software` (Start), `w38_real_x11_filter_wired_minted_femtovg` and
  `w38_real_x11_filter_wired_minted_software` (the Mint page); reading R-4.
- **REQUIRED (b)** A headless row ENUMERATES every screen from the app's own screen list (not
  hand-listed), asserts >= 2 focus stops each, then runs the Tab sequence below, through the
  product release-synthesis path; plus real-window Xvfb rows on Start and the Mint page, per
  renderer (the femtovg real-window rows may need xdotool in CI; plan the CI change and say it
  touches CI files). Built in S4: `w38_every_screen_shift_tab_back_one_forward_one` (headless,
  `Route::ALL`, R-3; OP-2 (A) for the two one-stop screens) and `route_all_is_the_ui_route_enum`;
  the four wired rows above; the CI and flake change (S4 GREEN).
- **REQUIRED (c)** Tab test form: assert the focused stop after EVERY key, written as a
  numbered list, one key per line:
  1. Tab -> stop 2
  2. Tab -> stop 3
  3. Shift+Tab -> stop 2
  4. Tab -> stop 3
  5. Tab -> stop 4

  Screens with >= 4 stops run all five; 2-3 stops run the shorter prefix and the row says
  which. One Shift+Tab only. Built in S4 by the headless row and the two Mint page rows; the
  Start rows too, by OP-1 (B) (D24-E31 item 6 as amended). Readings R-1 (stop 1) and R-2 (the prefixes).

## Build impact closure

Each item closes in the GREEN commit of the step named here (its message says "closes
<entry> <n>"); S5's commit flips each FOLLOWUPS line from `owed-to-build` to `closed (<that
GREEN sha>)`.

| Entry | Item | What | Step |
|---|---|---|---|
| d24-e35-build-impact | 1 | step 3's warning lines above its "Show details" (places 1 and 2); `create_step3_warnings_above_details`, `create_step3_warnings_on_screen` | S2 |
| d24-e35-build-impact | 2 | step 4's warning lines before Minted (places 3 and 4), `Fake::Usage`'s warning line; `create_refused_warnings_above_details`, `create_refused_warnings_on_screen` | S2 |
| d24-e35-build-impact | 3 | "This Mint was refused"'s warning lines (place 5), Minted's item 5 unchanged; `create_remint_refused_warnings_on_screen` | S2 |
| d24-e35-build-impact | 4 | `expected_blocks`, `LOOKS_S5B`, `step3_path_line_panel`'s pattern | S2 |
| d24-e35-build-impact | 5 | place 2 on screen with the scripted path call result; `create_step3_other_warnings_on_screen` | S3 |
| d24-e35-build-impact | 6 | place 4 on screen; `create_usage_warnings_on_screen` | S3 |
| d24-e35-build-impact | 7 | one note under the last tip warning at each place; `create_tip_note_under_last_tip_warning` and the mr-gui rows' note checks | S3 |
| d24-e35-build-impact | 8 | mr-codec to #108's master merge commit, `cargo update -p mr-codec`, no vendoring | S0 |
| walk2-pr4-build-impact | 1 | `modifiers.rs`: `releases_for`, `resync`, `resync_record`; `modifiers_releases_for_each_state` | S4 |
| walk2-pr4-build-impact | 2 | the one filter in `arm_first_frame_signal`, every renderer, `Propagate`; `tests/xvfb.rs` unchanged | S4 |
| walk2-pr4-build-impact | 3 | the three `w38_*` rows of 3f9f9a6 with `w38_mods`, `w38_backtab`, the RED row un-ignored | S4 |
| walk2-pr4-build-impact | 4 | the ShiftR, Ctrl, Alt and Super rows | S4 |
| walk2-pr4-build-impact | 5 | `w38_event_stream_held_modifier_kept` | S4 |
| walk2-pr4-build-impact | 6 | the wired real-window rows, `scripts/w38-xvfb-diag.sh`, the flake's `xdotool`, CI's `xvfb` step | S4 |

## PROVISIONAL items

Built as the spec writes them (FOLLOWUPS `walk2-fix-provisional`). The switch column is where
the build keeps each, so a later ruling is one place.

| Item | Built in | Switch in the build |
|---|---|---|
| P-25 | S2, S3 | the order of `Step3`'s and `Step4`'s parts in `ui/round/create.slint` (each place's warning repeater directly before its `DetailsButton`) |
| P-26 | S1, S2 | `refugium_view::create::warnings::warning_lines` (shared with `MintedView::warnings`); the `create-path-warning`, `create-shown-warning`, `create-refused-warning` `SelectableNotice`s |
| P-27 | S1 | `minted::is_set_end` inside `warnings::warning_lines` |
| P-28 (ratified 2026-10-25) | S1, S2, S3 | `warnings::WarningLine.tip_note` and `create::texts::TIP_NOTE`; the `create-path-tip-note`, `create-shown-tip-note`, `create-refused-tip-note`, `create-minted-tip-note` elements |

## Readings adopted (cited; not choices)

- **R-1** (REQUIRED (c)) "stop 1": every screen opens with no stop focused (measured on every
  route and on the Mint page, "Measured"), so each Tab row first presses one Tab and asserts the
  focused stop is stop 1 (its line "0. Tab -> stop 1"), then runs the form's keys. Stop `k` is
  the stop focused after `k` Tabs from the screen as it opened. A stop is compared by
  `key_of(&node)` (role, label, position) in the headless rows, on the 1440 x 40000 window
  `app_with` gives (no page scrolls), and by 3f9f9a6's `focused(&app)` label in the real-window
  rows (their stops 1 to 4 have distinct labels, "Measured").
- **R-2** (REQUIRED (c)) "the shorter prefix": the longest prefix of the five keys whose stops
  exist: 3 stops run keys 1 to 4 (key 5 needs a stop 4); 2 stops run key 1 only (key 2 needs a
  stop 3). The row's message names the keys run ("keys 1 to 4: 3 stops"). No screen has 2 stops
  at a9ee567 ("Measured").
- **R-3** (REQUIRED (b)) "the app's own screen list": refugium-view's `Route` has no list
  today, so the build adds `Route::ALL` (every variant, in declaration order) and the row
  `route_all_is_the_ui_route_enum`, which reads `crates/mr-gui/ui/bridge.slint`'s `export enum
  Route` and fails unless `Route::ALL`, mapped by `shell::to_ui` and printed with `{:?}`, is
  exactly its values (kebab names to CamelCase), each once. The headless row loops over
  `Route::ALL`; nothing in the row lists a screen. Each route opens on a fresh window from
  Start (`app_with`, `start_up`, `to_start`), with `app.invoke_open_profile(0)` first when
  `needs_profile()`, then `ShellBridge::invoke_navigate(shell::to_ui(r))`.
- **R-4** (REQUIRED (a)) "names its screen": each wired row asserts its screen before its keys
  (`ShellBridge.get_route() == Route::Start`; on the Mint page `Route::CreateSetup` and
  `CreateBridge.get_minted()`), counts the focus stops with `stop_count(&app)` (the elements
  `focused`'s stop rule accepts) and asserts `>= 3`, and every assertion message begins with
  the screen ("Start: …", "Mint page: …").
- **R-5** Item 4's `expected_blocks` lines are exercised only where warning lines show: each
  on-screen row of S2 and S3 runs `check_blocks(<row name>, &app, &mut failures)` with its
  "Show details" closed and again open (at 324,700, the tour's tip, no place shows a warning).
- **R-6** The warning lines of a place and their note share one per-line `VerticalLayout`
  (`spacing: 8px`) inside that place's existing layout, directly before its `DetailsButton`;
  on step 3 that is the `path-state == 1 || path-state == 2` layout, so `MrWorking` (shown
  while a newer call runs) stands above the lines, never between them and the button.
- **R-7** The test fakes: `Fake::Usage(m)` prints `warning: a constructed usage warning`, then
  `mr: <m>` (spec item 2: it "gains a `warning: ` line"); a new `Fake::Warned { code, failure,
  warnings }` prints each `warnings` entry as `warning: <entry>` (through `Report::warn`), then
  `mr: <failure>`, with code 1 (`MrFailure::fail`) or 2 (`MrFailure::usage`).

## Open points, ruled (Brian 2026-10-25: "I agree with your recommendations")

- **OP-1** REQUIRED (c) against D24-E31 item 6, which gave the two Start rows "four keys …
  `Tab`, `Tab`, `shift+Tab`, `Tab`" with `assert_eq!(s3, s1, …)` and `assert_eq!(s4, s2, …)`.
  Options were (A) item 6 as written, the form elsewhere only; (B) the Start rows take the
  form, by a spec erratum. Ruled: (B) (Brian 2026-10-25). Item 6 is amended on this branch
  (86f4918) with FOLLOWUPS `walk2-pr4-build-impact` item 6: Start has 3 stops, so the rows run
  the form's 4-key prefix after the first Tab to stop 1 (1. Tab -> stop 2, 2. Tab -> stop 3,
  3. Shift+Tab -> stop 2, 4. Tab -> stop 3), the focused stop asserted after every key; S4's
  Start rows are written so.
- **OP-2** REQUIRED (b) "asserts >= 2 focus stops each" against the two one-stop routes,
  `OpenFromPlates` and `ReportCompromise` (the stand-in screens; their one stop is "Back to
  start", "Measured"). Options were (A) assert and report the one-stop routes, Tab-test the
  rest; (B) as written, both fail; (C) skip the stand-in routes. Ruled: (A) (Brian
  2026-10-25): `w38_every_screen_shift_tab_back_one_forward_one` asserts `>= 2` on every route
  with more than one stop and Tab-tests it; for each one-stop route it asserts that its one stop
  is "Back to start" and reports it ("OpenFromPlates: 1 stop, no Tab order to test"); no
  screen is hand-listed.

## Measured (a9ee567; `scripts/plan-d24-e35-e31-measure.rs`)

Focus stops of each route on a fresh 1440 x 40000 window over a Synced scripted Core, and of
Create step 4 Minted at 1440 x 700; on every one no stop is focused when it opens.

| Screen | Stops | The first four Tabs from the screen as it opens (labels to 40 characters, as the log prints them; "(no label)" for an empty one) |
|---|---|---|
| Start | 3 | Create a setup \| Open a setup from its plates \| Connect to your node \| Create a setup |
| Overview | 27 | Switch profile \| Overview \| Receive \| Epochs |
| Receive | 8 | Switch profile \| Overview \| Receive \| Epochs |
| Epochs | 8 | Switch profile \| Overview \| Receive \| Epochs |
| Setups | 8 | Switch profile \| Overview \| Receive \| Epochs |
| PlatesKits | 8 | Switch profile \| Overview \| Receive \| Epochs |
| Signers | 8 | Switch profile \| Overview \| Receive \| Epochs |
| RecoveryManual | 8 | Switch profile \| Overview \| Receive \| Epochs |
| CreateWizard | 18 | Switch profile \| Overview \| Receive \| Epochs |
| OpenFromPlates | 1 | Back to start \| Back to start \| Back to start \| Back to start |
| ReportCompromise | 1 | Back to start \| Back to start \| Back to start \| Back to start |
| Node | 10 | Back to start \| Network: signet \| 127.0.0.1 \| (no label) |
| CreateSetup | 10 | Back to start \| Step 1, Setup, current step \| Guided \| Advanced |
| Restore | 16 | Back to start \| Step 1, Node, current step \| Step 2, Card, reached \| Step 3, Plates, reached |
| Balance | 5 | Back to start \| Refresh \| Refugium needs this setup checked and wa \| Receive |
| RoundReceive | 4 | Back to start \| Refresh \| Refugium needs this setup checked and wa \| Back |
| Send | 3 | Back to start \| Refugium needs this setup checked and wa \| Back \| Back to start |
| Minted | 14 | Back to start \| Step 1, Setup, reached, done \| Step 2, People and roles, reached, done \| Step 3, Seeds and keys, reached, done |

## mr's texts the rows quote

At a tip of height 100 and time 1,790,985,704, the path call (place 1) and the swapped-records
refusal (place 3) of the example, and the `--same-seed` refusal (place 5), print exactly these
two tip warning lines (eddde265 adds " days" to the first):

- `W1`: "warning: tip height 100 and time 1,790,985,704 disagree by 2,222 days with this release's anchor (height 0, 2020-09-01) extrapolated at 10 minutes per block, more than 180 days"
- `W2`: "warning: this release's anchor is 2,223 days old at this tip, which does not explain a gap of 2,222 days: check `--height` and `--time` (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`) or `--accept-tip`"

The example's Mint at that tip prints `W1`, `W2` and its set-end line; the `--same-seed`
fixture minted under its consent prints `W1`, `W2`, its set-end line, then
- `SS1`: "warning: seats @0 and @1 hold one seed (equal master fingerprints) inside one `thresh`: one seed then supplies several of the signatures the path requires, so the quorum is weaker than it looks"
- `SS2`: "warning: seats @0 and @1 hold one seed (equal master fingerprints), which alone meets the quorum 2 of @0, @1, @2: whoever holds that seed spends there with no other signer"

The note (§4.1.1 "The note under a tip warning", P-28): `TIP_NOTE` = "In Refugium the tip comes from your Bitcoin Core node, not from `--height` or `--time`. If this warning is unexpected, let the node finish syncing and check that it is on the right network, then press Connect again."

## Names, crates and seams (fixed here, not by the implementer)

*Cargo.* `Cargo.toml` L45's `rev` becomes #108's master merge commit (resolve it with `gh pr
view 108 -R bg002h/mnemonic-refugium --json mergeCommit`; at plan time
`eddde265af1b68d3d1e3b463c0ce004537af01d1`); L44's comment becomes "# to mnemonic-refugium
master eddde265 (PR 108, the tip warning's unit; PR 104 the codec API)." and L47's "(922027fe)"
becomes "(eddde265)". Then `cargo update -p mr-codec` (in `Cargo.lock` only mr-codec's `source`
line changes) and, in mnemonic-refugium, `git merge-base --is-ancestor <rev> origin/master`
(exit 0). refugium-wallet has no `vendor/`; nothing is vendored. If #108 is not merged, STOP.

*refugium-view, `create`.*
- New `create/warnings.rs` (`pub mod warnings;` in `create/mod.rs`): `pub struct WarningLine {
  pub text: String, pub tip_note: bool }` (`Clone, Debug, PartialEq, Eq`); `pub const
  TIP_PREFIXES: [&str; 3]` = ["warning: tip height ", "warning: the tip's time is ", "warning:
  this release's anchor is "]; `pub fn is_tip_warning(line: &str) -> bool` (it begins with one
  of them); `pub fn warning_lines(panel: &Panel) -> Vec<WarningLine>` (the panel's lines that
  begin `mr_panel::WARNING_PREFIX`, in the panel's order, but those `minted::is_set_end`
  matches; `tip_note` true on exactly the last line `is_tip_warning` holds for).
- `texts.rs` gains `pub const TIP_NOTE: &str` (above).
- `MintedView.warnings` becomes `Vec<warnings::WarningLine>`, from `warning_lines(&r.panel)`.
- `PathLine::Paths` gains `warnings: Vec<WarningLine>` (after `legend`) and `PathLine::Other`
  gains `warnings: Vec<WarningLine>` (after `legend`), each `warning_lines` of its panel.
- `CreateModel::shown_warnings(&self) -> Vec<WarningLine>` (`mint_shown()`'s panel's; empty
  when none) and `refused_warnings(&self) -> Vec<WarningLine>` (`refused()`'s; empty when none).

*refugium-view, `route`.* `Route::ALL: [Route; 17]`, every variant in declaration order (R-3).

*mr-gui.*
- New `src/modifiers.rs` (`pub mod modifiers;` in `src/lib.rs`): exactly D24-E31 item 1's
  `releases_for`, `resync` and the `#[cfg(debug_assertions)]` `resync_record`.
- `src/child.rs` `arm_first_frame_signal`: item 2's one filter, installed after
  `set_rendering_notifier` whatever it returns (`let unsupported = notifier.is_err();`); on
  `WindowEvent::ModifiersChanged(m)` it calls `modifiers::resync(window, m.state())` (the
  filter's own `&slint::Window` argument); when `unsupported`, today's `RedrawRequested`
  first-frame branch, unchanged; `EventResult::Propagate` always; the doc comment says this one
  filter does both jobs and that any later filter must be chained into it.
- `src/create_round.rs`: `install` returns `pub struct CreateHandle { ctl: Shared }` (`Clone`)
  with `pub fn set_api(&self, api: Arc<dyn CreateApi>)` (doc: "tests give a scripted
  `CreateApi`; the app keeps `RealApi`"); `fn warning_rows(lines: &[WarningLine]) ->
  ModelRc<CrWarning>`; `refresh` sets `path-warnings` (path states 1 and 2; empty otherwise),
  `shown-warnings`, `refused-warnings` and `warnings`; `set_texts` sets `tip-note` to
  `TIP_NOTE`.
- `src/shell.rs`: `Installed` gains `pub create: CreateHandle`.
- `ui/round/create.slint`: `export struct CrWarning { text: string, note: bool }`;
  `CreateBridge.warnings` becomes `[CrWarning]`; new `in property <[CrWarning]>
  path-warnings`, `shown-warnings`, `refused-warnings`, `in property <string> tip-note`. Each
  place (R-6): `for w in <list>: VerticalLayout { spacing: 8px; <id> := SelectableNotice { text:
  w.text; } if w.note: <note-id> := Muted { text: CreateBridge.tip-note; } }`, with (`<list>`,
  `<id>`, `<note-id>`): (`path-warnings`, `create-path-warning`, `create-path-tip-note`) in
  `Step3`'s state 1 or 2 layout before its `DetailsButton`; (`shown-warnings`,
  `create-shown-warning`, `create-shown-tip-note`) in `Step4`'s `has-shown` layout after the
  reason `Muted`, before its `DetailsButton`; (`refused-warnings`, `create-refused-warning`,
  `create-refused-tip-note`) in the `has-refused` layout after its reason `Muted`, before its
  `DetailsButton`; (`warnings`, `create-warning`, `create-minted-tip-note`) in
  `MintedSection` where `create-warning` stands today. No part this build adds holds a
  `max-width` or a `FlexboxLayout` (`SelectableNotice` and `Muted` have none; the plan gate
  checks), so no plain-`Rectangle` wrap is needed; any element the build adds that has one is
  wrapped in a plain `Rectangle` sized to its preferred height, or the build STOPs.

*Scripts, flake, CI (S4).* `scripts/w38-xvfb-diag.sh` from 3f9f9a6 with item 6's changes:
`xdotool=${1:-${W38_XDOTOOL:-}}`; when empty, `echo "w38: no xdotool (pass its path, or set
W38_XDOTOOL)" >&2; exit 1`; its `cargo nextest run` gains `--no-fail-fast --no-tests=fail`.
`flake.nix`'s `xvfb` shell: `pkgs.xdotool` in `nativeBuildInputs` and `W38_XDOTOOL =
"${pkgs.xdotool}/bin/xdotool";`. `.github/workflows/ci.yml`'s `xvfb` job: after the
`scripts/xvfb-tests.sh` step, `- run: nix --extra-experimental-features 'nix-command flakes'
develop .#xvfb -c scripts/w38-xvfb-diag.sh`.

## Test seams

Nothing reaches a real node, clipboard or config folder.
- *mr's lines in the tests*: both test files define `const TIP_W1: &str` and `const TIP_W2:
  &str`, the text of `W1` and `W2` after their `warning: ` (what `Fake::Warned` and `Fixed`
  take), and compare with `format!("warning: {TIP_W1}")`; `round_screens.rs` and
  `create_round.rs` also define `const SS1_LINE` and `const SS2_LINE` (`SS1`, `SS2`, whole).
- *The model* (refugium-view `tests/create_round.rs`): its `Recorder`, `connected(..)`,
  `open_step3`, `mint`, `mint_at`, `tick_at`, `example()`, `same_seed_fixture(..)`, and the
  fakes of R-7. A tip of height 100 is `connected(100)` (the path call) and `mint_at(..,
  Tip { blocks: 100, mediantime: TIP_TIME as u64 })` (a Mint).
- *mr-gui at a tip of height 100* (`tests/round_screens.rs`): new `fn tip_at(blocks: u64) ->
  Value` (`tip()` with `blocks` and `headers` set to `blocks`); the window starts on
  `ScriptedCore::new().synced_but(now(), Method::GetBlockchainInfo, tip_at(100))` and each
  Mint's read is `sc.reply(Method::GetBlockchainInfo, tip_at(100))`. `refused_remint()` becomes
  `refused_remint_on(ScriptedCore::new().synced(now()), tip)` and the new `fn
  refused_remint_on(sc: ScriptedCore, mint_tip: fn() -> Value) -> AppWindow` holds today's body
  with each `tip()` reply replaced by `mint_tip()`; the item 3 row calls `refused_remint_on(<the
  height 100 Core>, || tip_at(100))`.
- *A scripted path call or Mint on screen* (items 5, 6): mr-gui calls mr through `RealApi`
  only; the seam is `shell::install_round(..).create.set_api(..)`. `round_screens.rs` gains
  `struct Fixed { code: u8, failure: &'static str, warnings: &'static [&'static str] }`, `struct
  ScriptedCreate { path: Option<Fixed>, mint: Option<Fixed> }` (`impl CreateApi`: a request
  whose `req.keys.keys.is_empty()` is the path call (`run.rs` L74-76: the path call sends no
  keys), any other a Mint; `None` calls the real `api::create`; a
  `Fixed` returns an `Outcome` as R-7's `Fake::Warned` builds it) and `fn app_with_api(sc:
  &ScriptedCore, clock: &TestClock, api: ScriptedCreate) -> AppWindow` (`app_with` through
  `install_round`, then `set_api(Arc::new(api))`).
- *Modifier reports headless* (`round_screens.rs`, items 3 to 5): `w38_mods(app, state)` and
  `w38_backtab(app)` as item 3 writes them; `w38_shift_tab(app, false)` is "the product
  release-synthesis path" of REQUIRED (b) (Shift pressed, `w38_mods(S)`, Tab, the release
  dropped, `w38_mods(empty)`).
- *Real windows* (`tests/w38_xvfb.rs`, `#[ignore]`d, run by `scripts/w38-xvfb-diag.sh` under a
  private Xvfb): 3f9f9a6's file and helpers; new `fn stop_count(app: &AppWindow) -> usize`
  (R-4); each row selects its renderer with `slint::BackendSelector` (nextest runs one process
  per test).
- *Stubs at RED.* A RED commit adds each new function, type, field, bridge property and module
  its rows name, with a body that returns the type's default (empty, `false`, `None`) or keeps
  today's behaviour, so the RED rows compile and fail on their assertions. `resync` at RED
  dispatches nothing; `releases_for` returns an empty `Vec`; `Route::ALL` lists the 17 routes
  (it is data, and `route_all_is_the_ui_route_enum` passes at RED; its RED commit says so).

## Existing tests it contradicts

The plan's greps, re-run by `scripts/plan-d24-e35-e31-check.py` on the tree (counts are hits per
file, `git grep -c -F`). A test is deleted only where a named new row replaces it; none is.

- grep `PathLine::Paths {`, in `crates`
- grep `PathLine::Other {`, in `crates`
- grep `.warnings`, in `crates/refugium-view/tests/create_round.rs`
- grep `get_warnings()`, in `crates/mr-gui/tests`
- grep `set_warnings`, in `crates/mr-gui/src`
- grep `CreateBridge.warnings`, in `crates/mr-gui/ui`
- grep `Fake::Usage`, in `crates/refugium-view/tests/create_round.rs`
- grep `"create-warning"`, in `crates/mr-gui/tests`
- grep `create_round::install(`, in `crates/mr-gui`
- grep `on_winit_window_event`, in `crates`
- grep `refused_remint()`, in `crates/mr-gui/tests`
- grep `922027fe`, in `Cargo.toml`
- grep `more than 180`, in `crates`
- grep `w38_`, in `crates`

| File | Hits | Grep | Rule |
|---|---|---|---|
| `crates/mr-gui/src/create_round.rs` | 1 | G1 | unchanged (`..` pattern) |
| `crates/refugium-view/src/create/mod.rs` | 2 | G1 | S1 GREEN: the construction gains `warnings`; the `..` match unchanged |
| `crates/refugium-view/tests/create_round.rs` | 8 | G1 | S1 RED: `step3_path_line_panel` (its exact pattern gains `warnings`, which it asserts empty at 324,700); the seven `..` patterns unchanged |
| `crates/mr-gui/src/create_round.rs` | 1 | G2 | unchanged (`..` pattern) |
| `crates/refugium-view/src/create/mod.rs` | 1 | G2 | S1 GREEN: the construction gains `warnings` |
| `crates/refugium-view/tests/create_round.rs` | 4 | G2 | unchanged (`..` patterns) |
| `crates/refugium-view/tests/create_round.rs` | 3 | G3 | S1 RED: `minted_warnings_set_end` reads `.text` (`w[0].text.starts_with(..)`) and asserts `tip_note` false on its one line |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G4 | S2 RED: `expected_blocks` (`create-warning` from `w.text`), `create_minted_warnings_on_screen` (`.map(\|w\| w.text.to_string())`); `create_minted_section_on_screen`'s `row_count` unchanged |
| `crates/mr-gui/src/create_round.rs` | 1 | G5 | S1 RED: maps `w.text` (the type changes); S2 GREEN: `warning_rows` |
| `crates/mr-gui/ui/round/create.slint` | 1 | G6 | S2 GREEN: the `MintedSection` repeater of R-6 |
| `crates/refugium-view/tests/create_round.rs` | 4 | G7 | S1 RED: the variant's doc comment and output (R-7); its three uses unchanged (they assert the lead, the state, `contains` and the saved bytes) |
| `crates/mr-gui/tests/round_screens.rs` | 3 | G8 | S2 RED: `expected_blocks`' line (G4); `LOOKS_S5B`'s row unchanged |
| `crates/mr-gui/src/shell.rs` | 1 | G9 | S3 GREEN: `install` returns `CreateHandle`, kept in `Installed.create` |
| `crates/mr-gui/src/child.rs` | 2 | G10 | S4 GREEN: one filter for every renderer (item 2); `tests/xvfb.rs` has no hit and is unchanged |
| `crates/mr-gui/tests/round_screens.rs` | 4 | G11 | S2 RED: the definition becomes `refused_remint_on`'s caller; its three uses unchanged |
| `Cargo.toml` | 3 | G12 | S0 GREEN: the rev and the two comments |

G13 (`more than 180`) and G14 (`w38_`) have no hit: no test quotes mr's first tip warning, and
the w38 rows come from 3f9f9a6. Texts and controls this build adds, moves or hides: the warning
lines (new blocks at five places; also still in each panel), the note (new), the bridge
`warnings` (its type). Nothing is hidden or removed. `tests/screenshots.rs`, `tests/xvfb.rs`,
`tests/keyboard.rs`, `round_screens_keyboard`, `round_type_roles`, `round_screens_contrast` and
every Restore, Balance, Receive and Send test are expected to pass unchanged (no place shows a
warning at 324,700, the fixtures' tip). If one fails, the implementer reports which assertion
and STOPs; it does not loosen it. **A test the builder must change that this section does not
list is a STOP.**

## Spec checks the build flips

The two spec checks stay green at every step close (`--followups design/FOLLOWUPS.md`). Each line
below prints today and turns FAIL by design at the commit named; that commit edits the check to
the new form (same section of the script, its printed text as given) and no other.

| Script | Printed today | Flips at | New form |
|---|---|---|---|
| e35 | "tree: `step3_path_line_panel` names every field of `PathLine::Paths`" | S1 RED | the regex also requires `warnings,` after `legend,`; text unchanged |
| e35 | "tree: the test's `Fake::Usage` prints only its failure line" | S1 RED | the doc comment "/// Code 2: the warning line `warning: a constructed usage warning`, then the failure line `mr: <message>`." over `Usage(&'static str),`; printed "tree: the test's `Fake::Usage` prints a `warning: ` line, then its failure line" |
| e35 | "tree: new row `<row>` not yet written" (8 rows) | the RED commit that writes `<row>` | `re.search(rf"\bfn {row}\(\)", screens + view)`; printed "tree: new row `<row>` written" |
| e35 | "FOLLOWUPS d24-e35-build-impact exists, owed-to-build" | S5 | the entry's Status "closed (each item below by its GREEN commit, build PR #<n>)"; printed "FOLLOWUPS d24-e35-build-impact exists, closed by the build" |
| e35 | "FOLLOWUPS d24-e35-build-impact item <n> owed-to-build" (8 items) | S5 | `(closed \(([0-9a-f]{7,40})\))` whose sha is an ancestor of HEAD with a subject beginning "GREEN("; printed "FOLLOWUPS d24-e35-build-impact item <n> closed by a GREEN commit" |
| e31 | "crates/mr-gui/src/modifiers.rs does not exist yet" | S4 RED | the file exists and holds `pub fn releases_for(`, `pub fn resync(` and `pub fn resync_record(`; printed "crates/mr-gui/src/modifiers.rs exists" |
| e31 | "no row the build impact adds or takes is in crates/ yet" | S4 RED | each of `NEW_ROWS + TAKEN_ROWS` is a `fn <row>(` under `crates/`; printed "every row the build impact adds or takes is in crates/" |
| e31 | "today's filter is installed only when the rendering notifier is unsupported" | S4 GREEN | the old regex does not match and `modifiers::resync(` is in `child.rs`; printed "child.rs's one filter is installed for every renderer and calls modifiers::resync" |
| e31 | "its items 1 to 6 owed-to-build" | S5 | each item `closed (<sha>)` as the e35 items; printed "its items 1 to 6 closed by GREEN commits" |

## Steps

Each step: its RED commit (the rows, failing; the rewritten tests), then its GREEN commit (code
until every row of the step and the whole suite pass). The filter line runs exactly the step's
rows; the count the GREEN commit quotes is the number of rows in the step's tables, and a short
or empty count is a FAIL. A row's **Catches** cell names the wrong implementation its values are
chosen to fail on; for the pure rules (tags in parentheses), `scripts/plan-d24-e35-e31-check.py`
runs a model of each named mutant against the row's values (part "mutants"). For the screen
rows, the step's "Build mutants" list is run by the implementer at GREEN in a scratch copy
(never committed): each mutant applied alone, the row run, the failing assertion line quoted in
the GREEN commit message.

### S0. mr-codec to #108's merge commit (D24-E35 item 8)

Spec: header "Build impact (D24-E35)" item 8.

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `mr_codec_tip_warning_days` | mr's first tip warning with its unit | `example()` on `connected(100)` after `open_step3` (real mr): the path call's panel has 6 lines; lines 3 and 4 (from 0) are exactly `W1` and `W2` | (rev-not-moved) mr-codec at 922027fe: line 3 ends "more than 180" |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=mr_codec_tip_warning_days)'` (1 rows).

GREEN: `Cargo.toml`, `cargo update -p mr-codec`, the merge-base check (its exit status in the
message), `cargo nextest run --locked --workspace` green. Commits: `RED(S0): mr's tip warning
with its unit`; `GREEN(S0): mr-codec to eddde265 (#108)` (closes d24-e35-build-impact 8).

### S1. The warning lines and the note: the model (D24-E35 (a), (c))

Cites R-7. Spec: §4.1.1 "\"Show details\"" (its last sentence), "Warnings above the fold", "The
note under a tip warning"; §8.3 "The path for each seat", "What step 4 shows from the
`Outcome`" (codes 1 and 2, "This Mint was refused"), Minted item 5.

RED, `crates/refugium-view/tests/create_round.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `warning_lines_rules` | the filter: prefix, order, set-end, the note's line | `warnings::warning_lines(&Panel::new(out, "", err))`: (a) out "x\nwarning: in stdout\n", err "warning: tip height 1 and time 2 disagree by 3 days\nmr: refused (constructed)\n" → [("warning: in stdout", false), ("warning: tip height 1 and time 2 disagree by 3 days", true)]; (b) err `W1`, `W2`, "warning: slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 9999)", "warning: seats @0 and @1 hold one seed (constructed)" → [(`W1`, false), (`W2`, true), ("warning: seats @0 and @1 hold one seed (constructed)", false)]; (c) err "warning: the tip's time is 3 days before this release's anchor (2020-09-01): check `--time`" → [(it, true)]; (d) err "mr: warning: tip height 1\n note: warning: tip height 1\n warning: tip height 1" → []; (e) err "warning: a constructed warning about the tip height 100" → [(it, false)]; (f) "" → []; `is_tip_warning`: true for "warning: tip height 1", "warning: the tip's time is 3 days", "warning: this release's anchor is 9 days old"; false for "warning: tip heights 1", "warning: a tip height 1", "warning: this release's anchors" | (note-on-last-line) the note on the last warning line; (note-on-each-tip) a note on every tip warning; (note-on-first-tip) the note on the first tip warning; (set-end-kept) the set-end line kept; (prefix-contains) a line holding `warning: ` anywhere taken; (tip-anywhere) "tip height" anywhere makes a tip warning; (stdout-dropped) only stderr's lines read |
| `create_step3_warnings_above_details` | places 1 and 2: "the warning lines" of step 3's result | (i) `example()` on `connected(100)`, `open_step3` (real mr): `path_line` is `PathLine::Paths { warnings, panel, .. }` with `warnings`' texts exactly [`W1`, `W2`] and `panel.lines()` still 6 lines, `W1` and `W2` among them ("the panel keeps every line"); (ii) on `connected(TIP.blocks)`: `warnings` empty; (iii) `example()` on `connected(TIP.blocks)` with `api.fake(Fake::Warned { code: 1, failure: "create refused (constructed)", warnings: &["slot 0 ends at epoch 7,610 (height 499,988,960, ≈ after the year 9999)", "a constructed warning"] })`, `open_step3`: `PathLine::Other { warnings, .. }` with texts exactly ["warning: a constructed warning"] | (place1-none) `Paths` without warnings; (place2-none) `Other` without warnings; (set-end-kept) the set-end line given; (panel-dropped) the lines taken out of the panel |
| `create_refused_warnings_above_details` | places 3 and 4 | (i) `example()` with seat 0's field `REC1` without its `@1=` and seat 1's `REC0` without its `@0=`, `mint_at(.., Tip { blocks: 100, mediantime: TIP_TIME as u64 })`: `mint_shown()` is `CallState::Refused`, `refusal::lead_of` text begins "mr refused to mint this card. Owner, Heir: the key record is not at the seat's path.", `shown_warnings()` texts exactly [`W1`, `W2`]; (ii) the same with `mint` (324,700): `shown_warnings()` empty; (iii) `example()` with `api.fake(Fake::Usage("usage (constructed)"))`, `mint`: `CallState::Usage`, `shown_warnings()` texts exactly ["warning: a constructed usage warning"]; (iv) `refused_warnings()` empty in (i) to (iii); after (i), `choose_preset("2of3-heir")` → `shown_warnings()` empty | (shown-none) no warnings for a refusal; (usage-none) none for code 2; (kept-after-step1) the lines kept after the result is cleared |
| `create_tip_note_under_last_tip_warning` | (c): one note, under the last tip warning, at each place | `TIP_NOTE` is exactly the text of "mr's texts the rows quote"; the `tip_note` flags are: place 1 (row 2 (i)) [false, true]; place 2 (`Fake::Warned { code: 1, failure: "create refused (constructed)", warnings: &[<W1 without "warning: ">, <W2 without "warning: ">] }`, `open_step3`, `PathLine::Other`) [false, true]; place 3 (row 3 (i)) [false, true]; place 4 (`Fake::Warned { code: 2, failure: "usage (constructed)", warnings: <the same two> }`, `mint`) [false, true]; place 5 (`example()` minted with `mint`, then `Fake::Warned { code: 1, failure: "create refused (constructed)", warnings: <the same two> }` and `mint` again: `refused()` is `Some`, `minted()` kept) `refused_warnings()` [false, true]; Minted item 5 (`example()` with `mint_at(.., 100)`) `minted().warnings` texts [`W1`, `W2`], flags [false, true]; `same_seed_fixture("2of3-heir")`, `mint_at(.., 100)`, then `tick_at(.., Consent::SameSeed, .., Tip { blocks: 100, .. })`: `minted().warnings` texts [`W1`, `W2`, `SS1`, `SS2`], flags [false, true, false, false]; `Fake::Warned { code: 1, failure: "x", warnings: &["a constructed warning"] }` at step 3 → flags [false]; `minted_warnings_set_end`'s classic Mint → its one line false; at 324,700 places 1 and 3 have no line, so no note; place 1's `panel.lines()` and `panel.copy_all()` hold no `TIP_NOTE` | (note-on-each-tip) [true, true]; (note-on-first-tip) [true, false]; (note-on-last-line) [false, false, false, true] on the same-seed Minted; (note-in-panel) the note added to the panel |
| `step3_path_line_panel` | (rewritten) every field of `PathLine::Paths` | its pattern becomes `PathLine::Paths { line, panel, legend, warnings }`; `assert!(warnings.is_empty())` (324,700); the rest unchanged | |
| `minted_warnings_set_end` | (rewritten) `MintedView.warnings` is `Vec<WarningLine>` | `w[0].text.starts_with("warning: `--preset classic` repeats rows on this template:")` and `!w[0].tip_note`; the rest unchanged | |

Filter: `cargo nextest run --locked -p refugium-view -E 'test(=warning_lines_rules) | test(=create_step3_warnings_above_details) | test(=create_refused_warnings_above_details) | test(=create_tip_note_under_last_tip_warning) | test(=step3_path_line_panel) | test(=minted_warnings_set_end)'` (6 rows).

GREEN: `warnings.rs`, `TIP_NOTE`, the `PathLine` fields, `shown_warnings`, `refused_warnings`,
`MintedView.warnings` from `warning_lines`. The RED commit also maps `w.text` at
`crates/mr-gui/src/create_round.rs` L1096 (`strings(&v.warnings)`, whose type changes at RED),
so the controller keeps today's screen until S2 GREEN. Commits: `RED(S1): warning lines and the
tip note, the model`; `GREEN(S1): warning lines and the tip note, the model`.

### S2. Places 1, 3 and 5 and Minted's note on screen (D24-E35 (a), (c))

Cites R-5, R-6. Spec: §4.1.1 "Warnings above the fold", "The note under a tip warning"; §8.3
"The path for each seat", code 1, "This Mint was refused", Minted item 5; §5.5's block rule.

RED, `crates/mr-gui/tests/round_screens.rs` (each row at 1440 x 2400, and through
`check_blocks` closed and open, R-5):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step3_warnings_on_screen` | place 1 on screen | Synced at `tip_at(100)`, `create_step3`: `path-state` 1; `W1` and `W2` are `SelectableNotice` blocks (`input`, within `SelectableNotice`, `C_AMBER`, 14 px, IBM Plex Sans 400), each with a path beginning "M12 3 L22 20 H2 Z" whose top is within 8 px of its text's top; their tops below the bottom of every text item `within("KeySeatBlock")` and above the closed "Show details" button's top; one text `TIP_NOTE` (IBM Plex Sans 400 14 px `C_MUTED`, not `input`, no warning path within 8 px of its top) whose top is below `W2`'s and above the button's, and none between `W1` and `W2`; `check_blocks` passes closed and open (the two lines in `expected_blocks` as `create-path-warning`; the note in neither) | (after-button) the lines under the button; (inside-only) no line outside the panel; (note-each) a note under `W1` too; (note-block) the note a `SelectableText`; (mono) the lines in Plex Mono |
| `create_refused_warnings_on_screen` | place 3 on screen | Synced at `tip_at(100)`, `create_step3`, then `invoke_edit_key(0, REC1.trim_start_matches("@1="))`, `invoke_edit_key(1, REC0.trim_start_matches("@0="))` (the records swapped), `invoke_open_step(4)`, Mint at `tip_at(100)`: tops in order: the lead ("mr refused to mint this card. Owner, Heir: the key record is not at the seat's path. …"), the failure line, "Correct it at step 3, then press Mint again.", `W1`, `W2`, `TIP_NOTE`, the closed "Show details"; `W1` and `W2` with place 1's look and icon, `TIP_NOTE` with its look; `check_blocks` closed and open (`create-shown-warning`) | (before-reason) the lines above the reason; (note-first) the note under `W1` |
| `create_remint_refused_warnings_on_screen` | place 5 and Minted's item 5 on screen | `refused_remint_on(<Synced at tip_at(100)>, \|\| tip_at(100))`: in the Minted section, tops in order: the last to-do, `W1`, `W2`, `TIP_NOTE`, `SS1`, `SS2`, "Keep a copy", with no set-end line shown outside a panel; under "This Mint was refused", in order: its lead ("mr refused to mint this card. One seed fills Key 1 of 3 and Key 2 of 3, …"), its failure line, its reason line, `W1`, `W2`, `TIP_NOTE`, its closed "Show details"; exactly two `TIP_NOTE` texts on the page; `check_blocks` with both "Show details" closed and both open (`create-warning` ×4, `create-refused-warning` ×2) | (minted-note-last-line) the Minted note under `SS2`; (refused-none) no lines under "This Mint was refused"; (note-once-per-page) one note on the page |
| `round_screens_selectable_blocks` | (rewritten) `expected_blocks` | step 3 (states 1 and 2): `path-warnings` as `create-path-warning`; step 4 `has-shown`: `shown-warnings` as `create-shown-warning`; `has-refused`: `refused-warnings` as `create-refused-warning`; Minted: `warnings`' `text` as `create-warning`; open or closed; the rest unchanged | |
| `round_blocks_keep_their_look` | (rewritten) `LOOKS_S5B` | three rows, `create-path-warning`, `create-shown-warning`, `create-refused-warning`, each `("<id>", "round/create.slint", "<id>", "SelectableNotice", "Theme.body", "Theme.body-min", "Theme.amber", WARNING, "Theme.amber")` | |
| `create_minted_warnings_on_screen` | (rewritten) the bridge's `warnings` is `[CrWarning]` | `.map(\|w\| w.text.to_string())`; the rest unchanged | |

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_step3_warnings_on_screen) | test(=create_refused_warnings_on_screen) | test(=create_remint_refused_warnings_on_screen) | test(=round_screens_selectable_blocks) | test(=round_blocks_keep_their_look) | test(=create_minted_warnings_on_screen)'` (6 rows).

Build mutants (S2 GREEN): each place's repeater after its `DetailsButton`; the `if w.note:` line
dropped at `create-path-tip-note`; `create-shown-tip-note` a `SelectableText`; `path-warnings`
set only in path state 2; `create-minted-tip-note` under every line (`if true:`).

GREEN: `CrWarning`, the bridge properties, the four repeaters, `warning_rows`, `tip-note`.
Commits: `RED(S2): warning lines above the fold on screen`; `GREEN(S2): warning lines above the
fold on screen` (closes d24-e35-build-impact 1, 2, 3, 4).

### S3. A scripted result on screen: places 2 and 4 (D24-E35 (a), (c))

Spec: header "Build impact (D24-E35)" items 5 to 7; §8.3 "The path for each seat" (any other
result), code 2.

RED, `crates/mr-gui/tests/round_screens.rs` (1440 x 2400; `check_blocks` closed and open):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `create_step3_other_warnings_on_screen` | place 2 on screen | `app_with_api(<Synced at tip_at(100)>, .., ScriptedCreate { path: Some(Fixed { code: 1, failure: "create refused (constructed)", warnings: &[<W1 without "warning: ">, <W2 without "warning: ">] }), mint: None })`, `create_step3`: `path-state` 2; tops in order: "Correct what mr names before the paths can be shown.", "mr: create refused (constructed)", `W1`, `W2`, `TIP_NOTE`, the closed "Show details"; the lines with place 1's look, the note with its own; `check_blocks` (`create-path-lead`, `create-path-warning` ×2) | (state1-only) no lines in path state 2; (api-ignored) `set_api` not kept (the real path line shows) |
| `create_usage_warnings_on_screen` | place 4 on screen | `app_with_api(<the same Core>, .., ScriptedCreate { path: None, mint: Some(Fixed { code: 2, failure: "usage (constructed)", warnings: <the same two> }) })`, `create_step4`, Mint at `tip_at(100)`: `has-shown`, tops in order: the usage text (`mr_panel::USAGE_TEXT`), `W1`, `W2`, `TIP_NOTE`, the closed "Show details"; looks as above; `check_blocks` (`create-shown-lead`, `create-shown-warning` ×2) | (usage-none) no lines for code 2 |

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=create_step3_other_warnings_on_screen) | test(=create_usage_warnings_on_screen)'` (2 rows).

Build mutants (S3 GREEN): `set_api` a no-op; `shown-warnings` set only for `CallState::Refused`;
`path-warnings` set only in path state 1 (state1-only).

GREEN: `CreateHandle`, `set_api`, `Installed.create`. Commits: `RED(S3): a scripted result's
warning lines on screen`; `GREEN(S3): the Create API seam; places 2 and 4` (closes
d24-e35-build-impact 5, 6, 7).

### S4. The stuck Shift: the resync, the filter and the Tab rows (D24-E31; REQUIRED (a) to (c))

Cites R-1 to R-4, OP-1, OP-2. Spec: §5.5 "Modifier keys"; header "Build impact (walk-2 PR 4)"
items 1 to 6; framework G-1, G-4, §3 "§5.5 keyboard operation".

RED, `crates/mr-gui/tests/modifiers.rs` (new), `crates/mr-gui/tests/round_screens.rs` (the rows
and helpers of 3f9f9a6 and item 3, `refugium_view::route::Route as ViewRoute`) and
`crates/mr-gui/tests/w38_xvfb.rs` (3f9f9a6's file):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `modifiers_releases_for_each_state` | item 1's table | the ten cases of item 1, each `assert_eq!` on the whole `Vec` | (all-released) whatever the state; (left-only) `Shift`, `Control`, `Meta` only; (no-swap) no macOS swap; (altgr) `AltGr` added |
| `w38_minted_tab_order_forward_and_mirrors_backtab` | (taken, 3f9f9a6) | unchanged | |
| `w38_event_stream_release_delivered_tab_forward` | (taken, 3f9f9a6, `w38_shift_tab` as item 3) | unchanged assertions | |
| `w38_event_stream_shift_release_dropped_tab_forward` | (taken, un-ignored) item 3 | `w38_mods(S)` then `w38_mods(empty)` after the second Shift press; assertions unchanged | (no-resync) the first Tab goes back; (shift-r-only) a resync releasing only `ShiftR` |
| `w38_event_stream_shift_r_release_dropped_tab_forward` | item 4 | as item 4 | (no-resync) |
| `w38_event_stream_ctrl_release_dropped_tab_forward` | item 4 | as item 4, `Control` then `ControlR` | (no-resync) |
| `w38_event_stream_alt_release_dropped_tab_forward` | item 4 | as item 4 | (no-resync) |
| `w38_event_stream_super_release_dropped_tab_forward` | item 4 | as item 4, `Meta` then `MetaR` | (no-resync) |
| `w38_event_stream_held_modifier_kept` | item 5 | steps (a) to (f) as item 5 | (presses-held) a report presses held keys; (releases-all) every report releases all; (shift-with-other) Shift released when reported with Ctrl |
| `route_all_is_the_ui_route_enum` | REQUIRED (b) "the app's own screen list", R-3 | the names in `ui/bridge.slint`'s `export enum Route { … }` (comments dropped, kebab to CamelCase) equal, as a set and in count, `format!("{:?}", shell::to_ui(r))` for `r` in `ViewRoute::ALL`, each once | (route-missing) a route left out of `ALL` |
| `w38_every_screen_shift_tab_back_one_forward_one` | REQUIRED (b), (c) | for each `r` in `ViewRoute::ALL` (R-3) on its own window: the route shown is `shell::to_ui(r)`; `stops(&app).len()` is `n`; when `n == 1` (OP-2 (A)) the one stop is "Back to start", the route is reported and the loop goes on to the next route; no key is pressed on it; else `n >= 2`; nothing focused (`focused` is `Err`); then, each read with `w38_focus` and each a message "<r:?>: <line>": "0. Tab -> stop 1" (a stop); "1. Tab -> stop 2" (not stop 1); when `n >= 3`: "2. Tab -> stop 3" (neither 1 nor 2); "3. Shift+Tab -> stop 2" (`w38_shift_tab(&app, false)`); "4. Tab -> stop 3"; when `n >= 4`: "5. Tab -> stop 4" (none of 1 to 3); the keys run are named ("keys 1 to 5", "keys 1 to 4: 3 stops", "key 1: 2 stops", R-2) | (no-resync) key 4 reaches stop 1; (backtab-only) Backtab in place of Shift+Tab (covered by the (no-resync) build mutant: a row that sent Backtab would pass it) |
| `w38_real_x11_filter_wired_femtovg` | item 6, REQUIRED (a), (c) on Start (OP-1 (B)) | renderer `femtovg`; R-4 on Start (`stop_count >= 3`); keys, each read after 250 ms: "Start: 0. Tab -> stop 1" "Create a setup"; "Start: 1. Tab -> stop 2" "Open a setup from its plates"; "Start: 2. Tab -> stop 3" "Connect to your node"; "Start: 3. Shift+Tab -> stop 2" "Open a setup from its plates", then `resync_record()` holds `ModifiersState::SHIFT` and after it `ModifiersState::empty()`; "Start: 4. Tab -> stop 3" "Connect to your node"; "keys 1 to 4: Start has 3 stops" | (notifier-only) the filter only when the notifier is unsupported; (no-resync) the filter not calling `resync`; (late-report) Shift reported up before Tab |
| `w38_real_x11_filter_wired_software` | as the femtovg row | renderer `software`; the same keys and stops | (no-resync); (late-report) |
| `w38_real_x11_filter_wired_minted_femtovg` | REQUIRED (a), (b), (c) on the Mint page | renderer `femtovg`; `arm_first_frame_signal(&app, false)` before `show`, no filter of its own; the walk to Minted of `w38_real_x11_shift_tab_on_minted`; R-4 on the Mint page (`stop_count >= 3`); "Mint page: 0. Tab -> stop 1" "Back to start"; "1. Tab -> stop 2" "Step 1, Setup, reached, done"; "2. Tab -> stop 3" "Step 2, People and roles, reached, done"; "3. Shift+Tab -> stop 2" "Step 1, Setup, reached, done" (and `resync_record()` as above); "4. Tab -> stop 3" "Step 2, People and roles, reached, done"; "5. Tab -> stop 4" "Step 3, Seeds and keys, reached, done" | (notifier-only); (no-resync); (late-report) |
| `w38_real_x11_filter_wired_minted_software` | as the minted femtovg row | renderer `software`; the same | (no-resync); (late-report) |
| `w38_real_x11_shift_tab_on_minted` | (taken, 3f9f9a6) the diagnosis row | unchanged | |

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=modifiers_releases_for_each_state) | test(=w38_minted_tab_order_forward_and_mirrors_backtab) | test(=w38_event_stream_release_delivered_tab_forward) | test(=w38_event_stream_shift_release_dropped_tab_forward) | test(=w38_event_stream_shift_r_release_dropped_tab_forward) | test(=w38_event_stream_ctrl_release_dropped_tab_forward) | test(=w38_event_stream_alt_release_dropped_tab_forward) | test(=w38_event_stream_super_release_dropped_tab_forward) | test(=w38_event_stream_held_modifier_kept) | test(=route_all_is_the_ui_route_enum) | test(=w38_every_screen_shift_tab_back_one_forward_one)'` (11 rows).

Filter (Xvfb): `nix develop .#xvfb -c scripts/w38-xvfb-diag.sh` (5 rows: the five `w38_real_x11_*` rows, `--run-ignored only`).

Build mutants (S4 GREEN): the filter back inside `if notifier.is_err()` (the femtovg rows
fail); the filter's `resync` call removed (every wired row fails); `resync` releasing `ShiftR`
only; `releases_for` without the swap (`modifiers_releases_for_each_state` fails at its `true`
cases); `Route::ALL` without `Send`; with `resync`'s releases removed, the every-screen row
must fail (no-resync; a row that sent Backtab would pass it: backtab-only); in a scratch copy of
`w38_xvfb.rs`, each wired row's `shift+Tab` key sent as `xdotool key --delay 80 shift Tab`
(Shift released before Tab: late-report), and the row must fail at key 3.

The RED commit also takes `scripts/w38-xvfb-diag.sh` (with item 6's changes) and runs the Xvfb
rows with xdotool from the flake's locked nixpkgs, since the flake's `xvfb` shell gains it only
at GREEN: `nix develop .#xvfb -c scripts/w38-xvfb-diag.sh "$(nix build --no-link
--print-out-paths --inputs-from . nixpkgs#xdotool)/bin/xdotool"`; each of
the four wired rows fails at RED (`resync_record()` is empty), and the RED message quotes each.

GREEN: `modifiers.rs`, the filter, `Route::ALL`'s use, the flake and CI lines.
Commits: `RED(S4): stuck Shift rows (D24-E31)`; `GREEN(S4): modifier resync in the one winit
filter (D24-E31)` (closes walk2-pr4-build-impact 1, 2, 3, 4, 5, 6; its message says it changes
`.github/workflows/ci.yml` and `flake.nix`).

### S5. Close

No new rows. The whole gate (below) on the final head, `nix develop .#xvfb -c
scripts/xvfb-tests.sh`, `nix develop .#xvfb -c scripts/w38-xvfb-diag.sh` (5 passed), and
`scripts/regtest.sh` on Core 31.1 and 26.0 (unchanged counts: no node behaviour changes).
FOLLOWUPS: every `d24-e35-build-impact` and `walk2-pr4-build-impact` line `closed (<its GREEN
sha>)`, each entry's Status line closed, and the spec checks' S5 flips. Commit: `FOLLOWUPS:
D24-E35 + E31 build closes`. Then the mandatory whole-diff adversarial review
(`design/agent-reports/whole-diff-d24-e35-e31.md`), dispatched by the coordinator.

## Selectable blocks this PR adds

Added (each a block by §5.5's rule): `create-path-warning`, `create-shown-warning`,
`create-refused-warning` (each line, amber, with its icon). `create-warning` keeps its look.
Not blocks: the four `*-tip-note` texts (a legend, §5.5 [D24-E30]).

## Gates (every step close, and every fold)

From the repo root, inside `nix develop .#`, captured once to a file and grepped: `cargo
nextest run --locked --workspace --all-targets --no-fail-fast`; `cargo test --locked
--workspace --doc`; `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets
-- -D warnings`; the same clippy with `--target x86_64-pc-windows-gnu`; `bash
scripts/deny.sh --self-test`; `bash scripts/codec-check.sh`; `bash
scripts/check-unwrap-deny.sh`; `bash ci/code-docs-check.sh`; `bash ci/run-decision-test.sh`;
`python3 scripts/spec-d24-e35-check.py --followups design/FOLLOWUPS.md`; `python3
scripts/spec-d24-e31-check.py --followups design/FOLLOWUPS.md`; the step's filter line with its
row count quoted in the GREEN commit; at S2 to S5 also `nix develop .#xvfb -c
scripts/xvfb-tests.sh`; at S4 and S5 `nix develop .#xvfb -c scripts/w38-xvfb-diag.sh`; at S5
`scripts/regtest.sh <core-31.1-bin>` and `<core-26.0-bin>`. The Windows and `xvfb` jobs run in
CI on the draft PR; both must be green before the PR leaves draft. A red gate is a blocking
finding. Known CI flakes, noted and not planned around: refugium-view's
`regtest_scanning_ends_run` (re-run the failed job), and Windows' "bash startup failure" while
installing nextest.

## Implementer protocol

- Read `coordinator/RULES.md`, the spec errata D24-E35 and D24-E31 with the sections they cite,
  the framework addendum's D24-E31 parts, 3f9f9a6's diagnosis files, the rulings of OP-1 and
  OP-2 (above), and this plan. Work in one worktree, never under `/tmp`; target dirs off `/tmp`.
- Steps in order: S0, S1, S2, S3, S4, S5. RED then GREEN; the RED commit's rows fail for the
  reason their Catches cell gives (quote one failure line per row in the RED commit message); a
  rewritten row may pass at RED where its rewrite only follows a type change, and so may a
  "(taken)" row with an empty Catches cell (`w38_minted_tab_order_forward_and_mirrors_backtab`,
  `w38_event_stream_release_delivered_tab_forward`, `w38_real_x11_shift_tab_on_minted`); the
  RED message says so.
- STOP and report (to `design/agent-reports/d24-e35-e31-stop-<n>.md`, then wait) on: any point
  the spec leaves open that this plan does not decide; **an existing test
  outside "Existing tests it contradicts" that fails or that the builder must change (a test
  this plan does not list is a STOP, never a silent edit)**; a build mutant that does not fail
  its row; a measured layout value, stop count or Slint behaviour a row states that differs
  from the row's; a character of a new text missing from the font its role uses; #108 not
  merged.
- Printed strings: before saying a text is absent or present in the tree, grep a fragment of
  it (a Rust literal split with `\` hides a whole-line grep).
- Never loosen a test to make it pass; never change spec text; Minors and Nits found go to
  FOLLOWUPS (`deferred-minor`, owning phase).
- Report at the end: `design/agent-reports/d24-e35-e31-build.md` (per step: commits, filter
  counts, build mutants' failure lines, gate output), committed on its own.

## The plan's own gate

`FOLLOWUPS_FILE=design/FOLLOWUPS.md scripts/plan-gate-d24-e35-e31.sh` (from the repo root; the
scripts do not name the follow-ups file, so `ci/code-docs-check.sh` keeps it a docs file) runs
`python3 scripts/plan-d24-e35-e31-check.py check --followups …` (its header lists each part:
coverage, build impact, REQUIRED LINES, PROVISIONAL items, readings and open points, existing
tests, the spec-check flips, row names and filters, mutants, mr's texts and #108, font coverage
of every new text, the max-width rule), both spec checks, `ci/code-docs-check.sh`,
`ci/run-decision-test.sh`, the printed commands of S0 (`gh pr view 108 …`, `git merge-base
--is-ancestor …`), each step's filter through `cargo nextest list` (it parses, and matches
exactly the step's rows that exist in the tree today), the measurement (part "measure":
`scripts/plan-d24-e35-e31-measure.rs`, copied into `crates/mr-gui/tests/` for one run, against
"Measured"), and its red proofs (the checker on broken copies of the plan, the coverage map and
the follow-ups file, each exiting 1 with the failure it must name; a broken filter expression,
which nextest must refuse). The coverage map is `design/PLAN_d24_e35_e31-coverage.tsv` (file,
section, spec quote, row or owner tag). What it does not cover is printed as its last line. The
plan's two files are in `ci/run-decision.sh`'s `CODE_DOCS` and `.github/workflows/ci.yml`'s
path filters (the checker reads them), as PR 3's plan did: the plan PR touches a CI file.
