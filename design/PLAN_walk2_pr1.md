# PLAN — signet walk 2, PR 1: Node, selectable text (slim)

**What this is.** The build plan for errata D24-E13 to D24-E17, D24-E30 and D24-E32 of
`design/SPEC_ui_refugium_wallet.md` (with their r1 to r3 folds) and the framework
addendum's row "§5.5 keyboard operation" (`design/SPEC_framework_slint.md` §3):
signet walk 2 findings W-1, W-2, W-3, W-33, W-34 and W-42. W-38 is not in it (the last
walk-2 PR). It is a **slim plan**: the spec holds every decision, text, refusal and
case; this plan holds order, tests, gates, commit shapes and the names the
implementer would otherwise choose (types, functions, files, components). Where the
plan and the spec disagree, the spec wins and the plan is the defect. The points the
spec left open when the plan was written (OP-1 to OP-20) are decided by spec erratum
D24-E32 (PROVISIONAL owed-to-brian); "Open points" maps each to its item and its rows.
Any other open point the implementer finds is a STOP.

**Starts from.** refugium-wallet main 48d9f8b (PR 48, the walk-2 PR 1 spec; reviewed
r1 to r4, 0 C / 0 I at r4). mnemonic-refugium is not touched (no `mr` call, flag or
text changes). Slint 1.18.1 (`Cargo.lock`), whose source lines below were read from
the registry copy of `i-slint-core` 1.18.1 and `i-slint-backend-testing` 1.18.1.

**Who builds it.** One Opus implementer (high effort), in a git worktree off `/tmp`,
test-first: each step's RED commit, then its GREEN commit, in the order below. It
follows `coordinator/RULES.md` and "Implementer protocol" here.

**What the build changes** (and nothing else): `crates/refugium-node` (reasons U1
and U1a; remembered cookie files; the Connected line), `crates/refugium-view` (the
place "Continue to <place>" returns to; the config folder function),
`crates/mr-gui` (the Node form, the status bar, the selectable blocks on the round's
screens, the store's wiring in `child.rs`), their tests, and FOLLOWUPS. No crate is
added to the graph; no `Cargo.toml` changes but none is expected to (temporary
folders come from `CARGO_TARGET_TMPDIR`, as the scan record's tests do).

## Build impact closure

Each item of FOLLOWUPS `walk2-pr1-build-impact` (the spec header's "Build impact
(walk-2 PR 1)") closes in the GREEN commit of the step named here; that commit
flips its FOLLOWUPS line from `owed-to-build` to `closed (<sha>)`.

| Item | Erratum | What | Step |
|---|---|---|---|
| 1 | D24-E13 | the Node form's set column width, wrapping and order; Restore step 1 alike | S4a |
| 2 | D24-E13 | "Network: signet" and the challenge under "Show details" | S4a |
| 3 | D24-E14 | the status bar shows the state's name only on the Node screen and Restore step 1 | S4a |
| 4 | D24-E15 | reasons U1 and U1a, their whole texts, check 1 and row R12; the old U1 pins updated | S1 |
| 5 | D24-E16 | the Connected line, "Continue to <place>", its focus, Connect secondary while Synced | S4b |
| 6 | D24-E17 | `cookie-paths`, the default's order, the list, the first-run line | S4c |
| 7 | D24-E30 | selectable blocks on every round screen, one Tab stop each, the drag rows | S5b |
| 8 | D24-E30 | every block keeps its value through a middle-click | S5a |

## PROVISIONAL items

Built as the spec writes them (FOLLOWUPS `walk2-fix-provisional`, owed-to-brian).
The switch column is where the build keeps each, so a later ruling is one place.

| Item | Built in | Switch in the build |
|---|---|---|
| P-1 | S1 | `refugium_node::reply::Reason::text()`: the U1 text and U1a's head and three endings, as constants in `reply.rs` (`U1_TEXT`, `U1A_FOLDER`, `U1A_PERMISSION`, `U1A_OTHER`) |
| P-2 | S3, S4b | `refugium_node::node::Node::connected_line()`; the labels `CONTINUE_*` in `refugium_view::texts` |
| P-3 | S4c | the component `RememberedCookieFiles` in `ui/round/node.slint` |
| P-4 | S4a | `NodeForm` in `ui/round/node.slint`: its "Network: signet" block and the component `ShowDetails` |
| P-5 | S2, S4c | `refugium_node::node::FIRST_RUN_LINE` and `Node::first_run_line()` |
| P-18 | S5a, S5b | which elements use `SelectableText` and `SelectableNotice` (the inventory below) |
| P-18b | S5a | no page sets `mouse-drag-pan-enabled` (the switch would be that one property on `RoundPage` in `ui/round/parts.slint`) |
| D24-E32 (1) | S3 | `refugium_view::app::AppView::navigate`: a navigate to `Route::Node` while the route is `Node` keeps `node_opened_from` |
| D24-E32 (2) | S4b | `node_screen`'s Synced handling: `NodeBridge.focus-continue` changes only while the route is `Node` |
| D24-E32 (3) | S2 | `refugium_node::remembered::parse`, `render` and `rememberable` |
| D24-E32 (4) | S4b, S5a | `ConnectedLine` in `ui/round/node.slint`: its `SelectableNotice`'s `icon`, `icon-color`, `color` and `font-size` |
| D24-E32 (5) | S5a | `SelectableText.in-page`, false on the `Footer`'s block |
| D24-E32 (6) | S5a | none: no element sets `text-cursor-width` |
| D24-E32 (7) to (18) | S5b | the inventory's verdicts (which elements use `SelectableText` and `SelectableNotice`, and how a list is grouped) |
| D24-E32 (19) | S4a, S4c | `NodeForm`'s `node-network`, `node-first-run` and `node-remembered-heading` elements |
| D24-E32 (20) | S4c | `RememberedCookieFiles`' row: a `VerticalLayout` (the path, then the buttons' `HorizontalLayout`) |

## Names, crates and seams (fixed here, not by the implementer)

*refugium-node.*
- `core::Failure`: the variant `CookieUnreadable` (no field) is renamed
  `CookieMissing` (U1: reading the file fails with `NotFound`), and a new variant
  `CookieUnreadable(cookie::CookieReadError)` (U1a: any other error).
- `cookie::CookieReadError { pub kind: cookie::ReadKind, pub text: String }`, with
  `pub enum ReadKind { Folder, PermissionDenied, Other }`; `text` is the
  `std::io::Error`'s `Display` (reading R-1).
- `cookie::read_failure(path: &Path, err: &std::io::Error, is_dir: bool) -> Failure`:
  `NotFound` gives `CookieMissing`; otherwise `CookieUnreadable` with kind `Folder`
  when `is_dir`, else `PermissionDenied` when the error kind is `PermissionDenied`,
  else `Other`. `cookie::read_or_failure(path: &Path) -> Result<Cookie, Failure>`:
  `read(path)` with its error passed to `read_failure(path, &e, path.is_dir())`.
  `http.rs` uses it in `read_cookie` and in `cookie_for_request` (both places that
  map a read error today).
- `reply::Reason::U1 { path }` keeps its shape; new `Reason::U1a { path: PathBuf,
  error: CookieReadError }`. `Reason::text()` gives U1's and U1a's whole texts (no
  wrapper) and the wrapper for U2 to U7; `Reason::reason_text()` is deleted (its only
  caller is `text()`). `reply::classify` maps `CookieMissing` to U1 and
  `CookieUnreadable(e)` to U1a with `ctx.cookie_file`; `checks::connect` check 1 does
  the same with `values.cookie_file`; `job::Job::check_cookie` matches
  `CookieChanged` (U7), `CookieMissing` (U1) and `CookieUnreadable(e)` (U1a) by name.
  `error_detail` gives "no request was sent" for all three.
- `fake::ScriptedCore::cookie_error(&self, e: CookieReadError) -> &Self`: check 1
  then gives `CookieUnreadable(e)`. A ScriptedCore with neither `cookie` nor
  `cookie_error` gives `CookieMissing`, as it gives `CookieUnreadable` today.
- New module `remembered` (`src/remembered.rs`, declared in `lib.rs`):
  `FILE_NAME = "cookie-paths"`, `TMP_NAME = "cookie-paths.tmp"`, `FIRST_LINE =
  "refugium cookie paths 1"`; `parse(bytes: &[u8]) -> Vec<PathBuf>` (D24-E32 (3): bytes
  that are not UTF-8 give no path; lines as `str::lines` splits them; a first line
  other than `FIRST_LINE` gives no path; after it a line is skipped when it is empty,
  holds `\r`, or equals an earlier line); `render(paths: &[PathBuf]) -> String`
  (`FIRST_LINE` and each path, each followed by `\n`); `rememberable(path: &Path) ->
  bool` (valid UTF-8, holding neither `\n` nor `\r`);
  `remember(list: &mut Vec<PathBuf>, path: &Path) -> bool` (false, list unchanged,
  when not rememberable); `forget(list: &mut Vec<PathBuf>, path: &Path) -> bool`;
  `pub trait PathStore: Send { fn load(&self) -> Vec<PathBuf>; fn save(&self, paths:
  &[PathBuf]) -> std::io::Result<()>; }`; `FileStore::new(dir: PathBuf)` (load reads
  `dir/cookie-paths`, any error giving no path; save creates `dir` when missing,
  writes `dir/cookie-paths.tmp`, renames it over `dir/cookie-paths`);
  `MemoryStore::new(initial: Vec<PathBuf>)`, a clonable store sharing its state, with
  `loads() -> usize`, `saved() -> Vec<Vec<PathBuf>>` and `fail_saves(bool)`, compiled
  always (tests in three crates use it).
- `cookie::default_cookie_file_remembered(remembered: &[PathBuf], os: Os, env:
  &CookieEnv, exists: &dyn Fn(&Path) -> bool) -> PathBuf`: the first of `remembered`
  that exists; else the first existing system path; else `remembered[0]` when
  `remembered` is not empty; else `default_cookie_file(os, env, exists)` (unchanged,
  and still used). `cookie::system_default_cookie_file_remembered(remembered)` for
  this OS and environment.
- `node::Node`: `load_remembered(&mut self, paths: Vec<PathBuf>, resolve: &dyn Fn()
  -> PathBuf)` (once, at start: sets the list and whether one was remembered at
  start, and re-resolves the Cookie file field when it is not edited);
  `remembered() -> &[PathBuf]`; `remembered_rows() -> Vec<PathBuf>` (the list without
  the field's text, compared as `Path`s as `cookie_note` does, reading R-3);
  `use_cookie_path(&mut self, path: &Path)` (an edit: `edit_cookie_file`);
  `forget_cookie_path(&mut self, path: &Path) -> bool`; `first_run_line() ->
  Option<&'static str>`, the constant `FIRST_RUN_LINE`; `connected_line() ->
  Option<String>`. `AfterConnect` gains `save_remembered: bool`: true whenever the
  Connect gave Synced (the list moved or not; the spec writes the file at every
  Synced), false otherwise; the controller saves the list when it is true (review
  r1 I-6). `Latest` gains the Connect's `tip`.
  `finish_connect` remembers the ticket's `values.cookie_file` on Synced (the
  start-up try too) and sets the first-run flag; `begin` clears it.

*refugium-view.*
- `restore::scan_record::config_dir(os: ConfigOs, env: &ConfigEnv) ->
  Option<PathBuf>`: the folder `record_path` uses today; `record_path` becomes
  `config_dir(..)?.join(RECORD_FILE)` (reading R-5).
- `app::AppView`: `node_opened_from: Option<Route>`, set by `navigate(Route::Node)`
  from any other route; a `navigate(Route::Node)` while the route is `Node` (what
  `connect_ended` does when the start-up try ends on an open Node screen) leaves it as
  it is (D24-E32 (1));
  `continue_to(&self) -> (Route, &'static str)`. `texts.rs`: `CONTINUE_START =
  "Continue to the start screen"`, `CONTINUE_CREATE = "Continue to Create a setup"`,
  `CONTINUE_RESTORE = "Continue to Open a setup from its plates"`, `CONTINUE_BALANCE
  = "Continue to Balance"`, `CONTINUE_RECEIVE = "Continue to Receive"`,
  `CONTINUE_SEND = "Continue to Send"`.

*mr-gui.*
- `node_screen::NodeHandle::set_cookie_paths(&self, store: Box<dyn PathStore>)`:
  loads the store once (`Node::load_remembered`) and keeps it; after a Connect whose
  `AfterConnect.save_remembered`, and after "Forget", it saves the list, ignoring
  an error (the spec: "says nothing"). Without a store (every in-process test that
  does not set one) the list starts empty and nothing is written.
- The Cookie file default (review r1 I-1): `node_screen::resolve_default` becomes
  `fn resolve_default(remembered: &[PathBuf]) -> PathBuf {
  cookie::system_default_cookie_file_remembered(remembered) }`. In `start`, before
  `begin_start_up` / `begin_connect`: `let remembered =
  ctl.node.remembered().to_vec(); let resolve = || resolve_default(&remembered);`
  (a closure reading `ctl.node.remembered()` itself does not compile: `ctl.node` is
  borrowed mutably by the call). `install` keeps `Node::new(..,
  resolve_default(&[]))`. `set_cookie_paths` calls `node.load_remembered(
  paths.clone(), &|| resolve_default(&paths))`. No other caller resolves the
  default.
- `child.rs`: for a real node only (as the scan record), `installed.node
  .set_cookie_paths(Box::new(FileStore::new(dir)))` with `dir` =
  `config_dir(ConfigOs::this(), &ConfigEnv::from_process())`, before
  `shell::start_up_connect`; no store when `config_dir` gives `None` (reading R-8).
- "Continue to <place>": `NodeBridge.continue-pressed` runs
  `node_screen::continue_pressed`, which takes `AppView::continue_to()`, navigates
  there, and then calls that screen's own opener: `BalanceBridge.opened` for Balance,
  `receive-opened` for Receive, `send-opened` for Send, nothing for Create, Restore
  (reading R-6) and the start screen. Connect's `primary` is `!NodeBridge.synced`.
- Each S block of the inventory is the element whose Slint id is the inventory's
  block name (`node-address := …`), in its row's file; where the block is inside a
  component (`ShownValue`, `TextLines`, `MrPanel`), the id is on the component's own
  block element and `round_blocks_keep_their_look` reads it there.
- `NodeBridge` gains: `connected-line`, `continue-label`, `show-continue`,
  `focus-continue` (an `int` serial; a change focuses "Continue to <place>";
  `node_screen` changes it when a Connect started on the Node screen gives Synced and
  the route is then `Node`, and at no other time, D24-E32 (2)),
  `details-open` (`in-out bool`, the one "Show details" state, reading R-2),
  `first-run-line`, `remembered` (`[string]`, the rows), and callbacks
  `continue-pressed()`, `use-path(string)`, `forget-path(string)`.
- `widgets.slint` `IceButton` gains `in property <string> spoken` (its
  `accessible-label` when not empty) and `in property <bool> expandable`,
  `in property <bool> expanded` (`accessible-expandable`, `accessible-expanded`).
- `ui/round/node.slint`: `NodeColumn` (the form's column: its width rule; tests find
  it by type name), `ShowDetails`, `RememberedCookieFiles` (its heading
  `node-remembered-heading`, a `Text` with a field label's look; each row a
  `VerticalLayout`: the path's block, then a `HorizontalLayout`, alignment start,
  spacing 12 px, holding "Use this file" then "Forget": D24-E32 (19), (20)),
  `ConnectedLine` (from S5a's GREEN a `SelectableNotice` with `icon` `M5 12l5 5
  9-10`, `icon-color` `Theme.ice`, `color` `Theme.text`, `font-size`
  `Theme.body-size`: D24-E32 (4); at S4b plain elements with that look, S4b says
  which);
  `NodeScreen` becomes a `RoundPage`.
- `ui/round/parts.slint`: `SelectableText` gains look properties (`font-family`,
  `font-size`, `color`, `font-weight`; its defaults stay today's), the value restore,
  and `in property <bool> in-page: true` (false: focusing it sets nothing in
  `PanelFocus`, so no page scrolls; D24-E32 (5)); new `SelectableNotice` (an icon and a
  selectable text, its `TextInput` as `SelectableText`'s, `accessible-role: text` and
  `accessible-label` its text, placed as `ActionNotice` places them: the icon 14 px at x 0, y 2 px,
  the text from x 20 px; `in property <string> icon` (default the warning path `M12 3
  L22 20 H2 Z M12 9.5 V14 M12 16.8 V17.2`), `in property <color> icon-color` (default
  `Theme.amber`), and `SelectableText`'s look properties with `color` `Theme.amber` and
  `font-family` `Theme.body` by default: the amber notice; the Connected line sets the
  look of D24-E32 (4)); `PanelLines` gains the
  value restore. These three are the only components holding a read-only
  `TextInput` (with `PanelRow`'s disabled band). The restore: the component's input
  property is `text`; the `TextInput`'s `edited` callback sets the input's text back
  to `text`; a `changed text` callback on the component sets the input's text again;
  the input's own `text:` is set once from `text`.
- `ui/shell.slint` `Footer`: `in property <bool> name-only`; true on the Node route,
  and on the Restore route while `RestoreBridge.step == 1`; the state text is a
  `SelectableText` with `in-page: false` (D24-E32 (5): focusing it does not scroll the
  page).
- `ui/round/harness.slint` (the file exists, holding `RoundPartsWindow`):
  `SelectableHarness` (a window, exported from `ui/app.slint`) holding one instance
  of each component above with `in property <string> value`, a `RoundPage` whose
  content is taller than the window when `tall` is true, and `out` properties
  `page-y` (the page's `content-y`), `anchor` and `cursor` (the first
  `SelectableText`'s `anchor-position-byte-offset` and
  `cursor-position-byte-offset`, which `SelectableText` exposes as `out properties
  <int> anchor` and `cursor` for this). S5a's RED commit adds it (review r1 I-7),
  with what exists then: today's `SelectableText` (plus the two `out` properties, a
  seam that changes no behaviour), `PanelLines` (made `export`), and a stub
  `export component SelectableNotice inherits ActionNotice { }` in `parts.slint`
  (`ActionNotice`'s body: no `TextInput`), so every S5a row compiles at RED; S5a's
  GREEN replaces the stub.

**Test seams.** Nothing reaches a real node, a real cookie file, a real config
folder or the network by accident.
- *Read errors.* `cookie::read_failure` takes the error and `is_dir`, so every kind
  is tested with a constructed `std::io::Error` (`from_raw_os_error`), never with a
  mode-000 file (a root CI user reads it anyway). Real files only for `NotFound`, a
  folder and invalid UTF-8 (Linux).
- *Windows (review r1 I-4).* CI's Windows job builds and runs every test on
  `x86_64-pc-windows-gnu`. Raw OS error numbers differ there (21 is
  `ERROR_NOT_READY`, 13 `ERROR_INVALID_DATA`, neither `PermissionDenied`; reading a
  folder fails with 5, `ERROR_ACCESS_DENIED`, kind `PermissionDenied`), and
  `std::os::unix::ffi::OsStrExt` does not exist. So: a case built on a Unix errno
  or on `OsStr::from_bytes` is `#[cfg(unix)]`; a case that reads a real folder
  compares with the system's own text (`std::fs::read_to_string(&d).unwrap_err()
  .to_string()`), not a literal; each row says which of its cases is gated.
- *The store.* `PathStore`: `MemoryStore` in-process (mr-gui and refugium-node
  tests); `FileStore` only on folders under `CARGO_TARGET_TMPDIR`. `shell::install`
  sets no store. `child.rs` sets the file store for a real node only, so the debug
  hook `scripted-core-restore-set` writes no file, and `a_real_session_writes_nothing`
  (xvfb, `XDG_CONFIG_HOME` in its sandbox, no Synced) still writes none.
- *Defaults.* `default_cookie_file_remembered` takes the OS, environment and an
  `exists` closure, as `default_cookie_file` does.
- *The selection clipboard.* The testing backend returns no selection clipboard
  (`i-slint-backend-testing` `testing_backend.rs` L238-250), so
  `crates/mr-gui/tests/selection_paste.rs` is its own test binary that sets its own
  `slint::platform::Platform` (a `MinimalSoftwareWindow` adapter; `clipboard_text`
  gives `EVIL` for `Clipboard::SelectionClipboard`, nothing for the default one).
- *Mouse timing.* The drag rows need the 500 ms threshold of `items/flickable.rs`
  L382-386, so `crates/mr-gui/tests/selectable_drag.rs` is its own binary on
  `i_slint_backend_testing::init_no_event_loop()` (mock time), advancing with
  `i_slint_backend_testing::mock_elapsed_time`. `round_screens.rs` keeps system time.
- Each `tests/<file>.rs` is its own nextest binary (this repo has no `tests/all.rs`).

## Readings (each from spec text or a record; not choices)

- **R-1** "<the error's text, as the system gives it>" is the `std::io::Error`'s
  `Display`, for example `Is a directory (os error 21)`: the spec author measured
  exactly these strings as the texts U1a shows (`design/agent-reports/
  walk2-pr1-spec-author.md`, "Read errors as U1/U1a classify them").
- **R-2** "Show details" "keeps its state for the session": one state, so the Node
  screen and Restore step 1 share it (`NodeBridge.details-open`); review r2 N-3:
  "both `NodeForm` instances die with their route, so it lives in a global either way".
- **R-3** "a path other than the field's text": compared as `Path`s, as the build's
  `Node::cookie_note` compares the field with the latest Connect's path.
- **R-4** A text whose lines have two looks (Balance's, Receive's and Send's text in
  place of amounts with its first line amber; Restore step 6's lines) is two blocks:
  the amber line, and the rest. One `TextInput` has one colour, and "an amber notice
  stays amber" (§5.5).
- **R-5** "Refugium's config folder (the scan record's folder)": the folder
  `record_path` builds today, factored out as `config_dir`.
- **R-6** "Continue to Open a setup from its plates" navigates to Restore without
  `RestoreBridge.opened()`, which would reset the step: "Create and Restore keep their
  step and every entry through the round trip" (review r2's case table says so).
- **R-7** The Connected line's `<blocks>` is the latest Connect's tip, not the session
  tip: "the latest Connect's tip height".
- **R-8** No config folder (`config_dir` gives `None`): no store; the list starts
  empty and nothing is written, as "a file that cannot be read" and "when the file
  cannot be written Refugium says nothing".
- **R-9** "with thousands separators (327,410)": "," every three digits, as the
  example and the footer's existing `group_thousands` (refugium-view `node.rs`) write
  them (review r1 N-1 asked only that the spec say so).

## Open points, decided by D24-E32

The plan's author found these points open in the spec; spec erratum D24-E32 decides
each (PROVISIONAL owed-to-brian, FOLLOWUPS `walk2-fix-provisional`; record
`design/agent-reports/walk2-pr1-plan-decide.md`). Each line names the item and the
rows that test it. A point found during the build that is not here is a STOP.

- **OP-1** → D24-E32 (1) (S3, S4b; review r1 M-2): the start-up try ending on an open
  Node screen keeps the place recorded when it opened. Rows
  `continue_place_kept_when_node_reopens`, `continue_after_synced_connect`.
- **OP-2** → D24-E32 (2) (S4b; review r2 M-3): no focus move after the holder left the
  Node screen, then or later. Row `synced_after_leaving_node_moves_no_focus`.
- **OP-3** → D24-E32 (3) (S2; review r1 M-3): `cookie-paths`' lines (`\n` after every
  line written; `str::lines` reading; blank, `\r`-holding and repeated lines skipped;
  not UTF-8 is unreadable; `\n` and `\r` are line breaks). Rows
  `remembered_file_details`, `remember_skips_unrememberable`.
- **OP-4** → D24-E32 (4) (S4b, S5a; review r2 M-4): the check mark `M5 12l5 5 9-10`,
  14 px, `ice`, placed as an amber notice's icon; the text Plex Sans, `body-size`,
  `text`. Row `round_blocks_keep_their_look`.
- **OP-5** → D24-E32 (5) (S5a; review r2 M-1): the status bar's block does not scroll
  the page. Row `status_bar_state_text_block`.
- **OP-6** → D24-E32 (6) (S5a; review r1 N-3): the text cursor shows; nothing hides it.
  Row `selectable_text_shift_arrow_selects`.
- **OP-7** to **OP-18** → D24-E32 (7) to (18) (S5b): one rule (§5.5): a text holding
  this setup's, node's or session's own value or result is a block; a fixed kind, and
  a line redrawn from the clock, is not; a list's lines of one look are one block; each
  amber notice is its own block. The inventory's verdicts are its answers, each citing
  its item. Rows `round_screens_selectable_blocks`, `round_blocks_keep_their_look`.
- **OP-19** → D24-E32 (19) (S4a, S4c): "Network: signet" a note's look; the first-run
  line body text, no icon; the list's heading a field label's look, not a block. Row
  `round_blocks_keep_their_look`.
- **OP-20** → D24-E32 (20) (S4c; review r1 N-4): the path on its own line, the two
  buttons under it. Row `node_screen_remembered_list`.

## Existing tests it contradicts

The plan's greps, re-run by `scripts/plan-walk2-pr1-check.py` on the tree (counts
are hits per file); each listed file follows its rule. A test is deleted only where a
named new row replaces it; goldens are re-blessed only when changed, in their own
commit (none is expected to change: `shell-start` and `shell-start-narrow` show "Not
connected", whose status bar shows the name only, as today).

- grep `Failure::CookieUnreadable`, in `crates`
- grep `removes it when it stops`, in `crates`
- grep `cannot read the cookie file`, in `crates`
- grep `("Node", |_| {}, Route::Node)`, in `crates/mr-gui/tests`
- grep `walk1_i1_one_stop_per_panel`, in `crates`
- grep `"Signet challenge: 512103ad"`, in `crates`
- grep `reason_text`, in `crates`
- grep `presses > 2 * panels`, in `crates/mr-gui/tests`
- grep `== Some("Text")`, in `crates/mr-gui/tests`
- grep `"ActionNotice"`, in `crates/mr-gui/tests`
- grep `accessible_read_only() == Some(true)`, in `crates/mr-gui/tests`

| File | Hits | Grep | Rule |
|---|---|---|---|
| `crates/mr-gui/src/screenshot.rs` | 2 | G1 | S1 RED: `CookieMissing` (the release-only `NoCalls` Core) |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G1 | S1 RED: `CookieMissing` (a removed file is `NotFound`) |
| `crates/refugium-node/src/fake.rs` | 1 | G1 | S1 GREEN: `CookieMissing` |
| `crates/refugium-node/src/http.rs` | 3 | G1 | S1 GREEN: `read_or_failure` |
| `crates/refugium-node/src/reply.rs` | 2 | G1 | S1 GREEN: both variants by name |
| `crates/refugium-node/tests/transport.rs` | 1 | G1 | S1 RED: `CookieMissing` (`cookie_read_before_every_request`'s removed file) |
| `crates/refugium-view/tests/balance.rs` | 1 | G1 | S1 RED: `CookieMissing` |
| `crates/refugium-view/tests/restore_check.rs` | 1 | G1 | S1 RED: `CookieMissing` |
| `crates/refugium-view/tests/restore_run.rs` | 2 | G1 | S1 RED: `CookieMissing` |
| `crates/refugium-view/tests/restore_watch.rs` | 2 | G1 | S1 RED: `CookieMissing` |
| `crates/refugium-view/tests/send.rs` | 1 | G1 | S1 RED: `CookieMissing` |
| `crates/mr-gui/tests/node_screen.rs` | 1 | G2 | S1 RED: `node_screen_state_text_and_retry`'s U1 case gets U1's whole text (row below) |
| `crates/refugium-node/src/reply.rs` | 1 | G2 | S1 GREEN: `U1_TEXT` |
| `crates/refugium-node/tests/checks.rs` | 1 | G2 | S1 RED: `check_1_cookie_unreadable` deleted, replaced by `check_1_cookie_missing_u1` |
| `crates/refugium-node/tests/replies.rs` | 1 | G2 | S1 RED: `reply_r12_cookie_unreadable` deleted, replaced by `reply_r12_cookie_missing` |
| `crates/mr-gui/tests/node_screen.rs` | 1 | G3 | as its G2 line |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G3 | S1 RED: `round_no_call_on_mock_time`'s two U1 cases look for "there is no cookie file at" (U1's text now) |
| `crates/refugium-node/src/reply.rs` | 1 | G3 | S1 GREEN: U1a's head keeps the phrase |
| `crates/refugium-node/tests/checks.rs` | 1 | G3 | as its G2 line |
| `crates/refugium-node/tests/replies.rs` | 1 | G3 | as its G2 line |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G4 | S4a RED: in `fold_i1_status_bar_not_reachable_text_and_retry` and `fold_i1_status_bar_every_retry_state_text_and_retry`, the "Node" case and the "Restore" case (Restore opens at step 1 while not Synced) expect the name only and no Retry on the status bar; a "Restore step 2" case (open step 2) expects the text and Retry; and in `fold_i1_status_bar_every_retry_state_text_and_retry`'s second loop ("Every other state that shows Retry", whose start-up try opens the Node screen), after `start_up(&app)` and `assert_eq!(state_name(&app), name)`, first assert `route(&app) == Route::Node`, the bar's texts (`bar_texts`) hold `name` and not `text`, and `bar_retry(&app).is_none()`; then `to_start(&app)` and run the existing size loop on the start screen unchanged (review r1 I-3) |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G5 | S5b RED: deleted, replaced by `round_screens_selectable_blocks` |
| `crates/mr-gui/tests/node_screen.rs` | 1 | G6 | S4a RED: press "Show details" before looking for the line |
| `crates/refugium-node/tests/checks.rs` | 1 | G6 | unchanged: the model's challenge line (`signet_challenge_shown_not_compared`) |
| `crates/refugium-node/src/reply.rs` | 2 | G7 | S1 GREEN: `reason_text` deleted (no test calls it) |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G8 | S5b RED: `copy_all_reach`'s bound becomes two Tabs per panel plus one per selectable block the inventory puts between the first "Copy all" and the target (`walk1_i1_save_by_tab_from_copy_all`, `walk1_i1_watch_by_tab_from_copy_all`) |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G9 | S5b RED: `mr_panel_widget_lines`'s top-line lookup takes `TextInput` (rule below, review r2 I-4) |
| `crates/mr-gui/tests/round_screens.rs` | 2 | G10 | `round_sources`' list of `widgets.slint` components: unchanged (`ActionNotice` stays there, for the texts that are not blocks); `mr_panel_widget_lines`' notice boxes: S5b RED, `boxes("SelectableNotice")` (rule below) |
| `crates/mr-gui/tests/common/mod.rs` | 1 | G11 | unchanged: `shows_line` reads any read-only block's lines |
| `crates/mr-gui/tests/round_screens.rs` | 1 | G11 | S5b RED: `walk1_i1_panel_text_and_icons` counts only the read-only `TextInput` holding `copy_all()` (rule below) |

Rules for what the greps cannot list (each change is named in its RED commit's
message):
- A test that finds a line with `has_label` and that line joins a multi-line block
  in S5a or S5b (card strings, a step's lines, Create step 5's lists, Send's saved
  lines; a list of amber notices stays one block per notice, D24-E32 (7)) moves to
  `common::shows_line` in that step's RED commit; nothing else in it changes.
- `mr_panel_widget_lines` (`round_screens.rs`, review r2 I-4): in S5b's RED commit its
  `mr: no --keys` lookup takes `type_name() == Some("TextInput")` and its notice boxes
  come from `boxes("SelectableNotice")` in place of `"ActionNotice"`; its icon, band and
  above-the-lines assertions are unchanged. `walk1_i1_panel_text_and_icons` (the same
  file; its panel's `mr: no --keys` is a top line too): in S5b's RED commit its
  read-only `TextInput`s are those whose `accessible_value` is `panel.copy_all()` (the
  top line's `SelectableNotice` holds `mr: no --keys` alone), and "one read-only text
  input for the panel" counts those; the rest is unchanged. The shared parts' amber
  notices (`MrPanel`'s top lines, `GuardedField`'s refusal, parts.slint:127, :306)
  become `SelectableNotice` in S5b's GREEN, not S5a's; S5a converts only the Node
  form's and the status bar's texts.
- `round_screens_keyboard`, `walk1_n2_not_reachable_text_once_on_the_page`,
  `walk1_n3_text_clear_of_buttons`, `walk1_n8_every_screen_fits_minimum_window`,
  `round_screens_contrast`, `round_screens_min_target` and
  `round_screens_accessible_names` are expected to pass unchanged (they read the
  tree, which counts blocks as stops, `Text` role, or interactive). If one fails, the
  implementer reports which assertion and STOPs; it does not loosen it.
- `xvfb_round_restore_window` and `a_real_session_writes_nothing` run unchanged at
  S6 (`scripts/xvfb-tests.sh`).

## Steps

Each step: its RED commit (the rows, failing; the rewritten tests), then its GREEN
commit (code until every row of the step and the whole suite pass). The filter line
runs exactly the step's rows; the phase-close count is the number of rows in the
step's tables, and a short or empty count is a FAIL. A row's **Catches** cell names
the wrong implementation its values are chosen to fail on; for the pure rules,
`scripts/plan-walk2-pr1-check.py` runs a model of each named mutant against the
row's values (part "mutants"). Every other named mutant, in a Catches cell or a
"Build mutants" list, has a line in `design/PLAN_walk2_pr1-witnesses.tsv` naming the
part of the row's Expected (a state, a value or a source read) that shows the element
the mutant changes (review r2's class sweep; part "witnesses"). For the screen rows, the step's "Build mutants" list
is run by the implementer at GREEN in a scratch copy (never committed): each mutant
applied alone, the row run, the failing assertion line quoted in the GREEN commit
message.

### S1. Reasons U1 and U1a (D24-E15)

Spec: §4.2.1 checks row 1, "Node not reachable", the reasons table's U1 and U1a,
"Why U1 and U1a", row R12. Names: "refugium-node" above.

RED, `crates/refugium-node/tests/transport.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `cookie_read_failure_kinds` | U1, U1a: `NotFound`; folder by the path; `PermissionDenied` | `read_failure` on: `io::Error::from(ErrorKind::NotFound)`, not a folder → `CookieMissing`; `from_raw_os_error(21)` (`IsADirectory`), a folder → `CookieUnreadable` kind `Folder`, text `Is a directory (os error 21)`; `from_raw_os_error(13)` (`PermissionDenied`), a folder (Windows opens a folder as access denied) → kind `Folder`, text `Permission denied (os error 13)`; `from_raw_os_error(13)`, not a folder → kind `PermissionDenied`; `io::Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8")` (`InvalidData`), not a folder → kind `Other`, that text. The two `from_raw_os_error(21)` / `(13)` cases with their literal texts are `#[cfg(unix)]`; under `#[cfg(windows)]` instead: `from_raw_os_error(5)` (`ERROR_ACCESS_DENIED`, what reading a folder gives there), a folder → kind `Folder`, not a folder → kind `PermissionDenied`, each with text `err.to_string()` (the system's own wording); the `NotFound` and `InvalidData` cases run everywhere | (kind-first) the ending chosen by the error kind before the folder test, so a Windows folder gets the permission ending; (one-ending) every error but `NotFound` given the permission ending, the brief's draft U1a; (all-u1) every error given U1, draft 24; and a text taken from the `ErrorKind` (`permission denied`) instead of the error's own `Display` |
| `cookie_read_real_files` | U1, U1a on Linux | `#[cfg(target_os = "linux")]` (the literal texts are Linux's). `read_or_failure`: a path under `CARGO_TARGET_TMPDIR` that does not exist → `CookieMissing`; a folder → kind `Folder`, text `Is a directory (os error 21)`; a file holding the bytes `ff fe` → kind `Other`, text `stream did not contain valid UTF-8` | a read through `std::fs::read` (bytes), which takes the `ff fe` file without an error |

RED, `crates/refugium-node/tests/checks.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `check_1_cookie_missing_u1` | CHK-1, U1, N3 | no file at the Cookie file path `<p>`: Node not reachable, reason U1 with path `<p>`; the state text is U1's whole text with `<p>`: "Refugium cannot reach Bitcoin Core: there is no cookie file at <path>. If Bitcoin Core is not running on signet, start it with `-signet` and `-server`, then press Retry. If it is running on signet but was started without `-server` (the Bitcoin Core app needs `-server`, `server=1` in its `bitcoin.conf`, or its option "Enable RPC server"), restart it with that, then press Retry. If it is running on signet with `-server`, it keeps its files in another folder: on the Node screen, put in Cookie file the file `signet/.cookie` inside the folder it was started with (its `-datadir`), or the file its `-rpccookiefile` names, then press Connect. A Bitcoin Core started with `-rpcpassword` writes no cookie file, and Refugium signs in with the cookie file only in this version." and nothing after it; the fake HTTP server receives no request | draft 24's U1 text; U1's text inside the wrapper (it ends ". Press Retry when Bitcoin Core is running."); a Connect that sends `getnetworkinfo` with no cookie |
| `check_1_cookie_unreadable_u1a` | CHK-1, U1a and its three endings | Cookie file a folder `<d>`: reason U1a, text "Refugium cannot reach Bitcoin Core: it cannot read the cookie file <d> (<e>)." where `<e>` is `std::fs::read_to_string(&d).unwrap_err().to_string()` (on Linux `Is a directory (os error 21)`; the row compares with `<e>`, not a literal, so it holds on Windows too), then "This is a folder: Cookie file needs the file `.cookie` in the `signet` folder inside the folder Bitcoin Core was started with (its `-datadir`). Put that file in Cookie file, then press Connect." after one space; Cookie file a file of bytes `ff fe`: the head with `(stream did not contain valid UTF-8)` then "Put in Cookie file the cookie file Bitcoin Core wrote, then press Connect."; through `ScriptedCore::cookie_error` with kind `PermissionDenied` and text `Permission denied (os error 13)` (a Connect on a `Node`): the head with that text, then "Run Refugium as the user that runs Bitcoin Core, then press Retry."; no request in any case | the brief's one ending for every error; the U1a text inside the wrapper |

RED, `crates/refugium-node/tests/replies.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `reply_r12_cookie_missing` | R12, U1, N6 | after a Synced Connect, the cookie file removed before a Balance read's first request: no request; `NotReachable { reason: U1 }` with U1's whole text; the job ends; the node state is Node not reachable (U1) | a client that sends the request without a cookie; draft 24's U1 text |
| `reply_r12_cookie_unreadable_u1a` | R12, U1a | the cookie file replaced by a folder of the same name before the request: no request; `NotReachable { reason: U1a }` with kind `Folder` and the folder ending; the node state Node not reachable (U1a) | `cookie_for_request` mapping every read error to `CookieMissing` (U1's "there is no cookie file at" for a path that exists) |

RED, `crates/refugium-node/tests/jobs.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `job_check_cookie_u1a` | R12 via §12.1 item 7's cookie check | `Job::check_cookie` with the fake's `cookie_check` giving `CookieUnreadable` (kind `Folder`) → `NotReachable { reason: U1a }`; giving `CookieMissing` → U1; giving `CookieChanged` → U7; the job has ended in each | today's `_ => U1` arm (U1a reported as U1) |

RED, `crates/mr-gui/tests/node_screen.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `node_screen_state_text_and_retry` | (rewritten) N3, U1, U1a on the screen | as today, except: the U1 case's text is U1's whole text with the field's path (no wrapper); three U1a cases through `ScriptedCore::cookie_error` (kinds `Folder`, `PermissionDenied`, `Other`, texts `Is a directory (os error 21)`, `Permission denied (os error 13)`, `stream did not contain valid UTF-8`), each the head and its ending, and Retry runs one Connect | the screen showing the reason in the generic wrapper |

The other G1 to G3 files of "Existing tests" change in this RED commit as their rule says.

Filter: `cargo nextest run --locked --workspace -E 'test(=cookie_read_failure_kinds) | test(=cookie_read_real_files) | test(=check_1_cookie_missing_u1) | test(=check_1_cookie_unreadable_u1a) | test(=reply_r12_cookie_missing) | test(=reply_r12_cookie_unreadable_u1a) | test(=job_check_cookie_u1a) | test(=node_screen_state_text_and_retry)'` (8 rows).

GREEN: "Names" above for refugium-node's U1/U1a part. U1a's text is the spec's
"Refugium cannot reach Bitcoin Core: it cannot read the cookie file <path> (<the error's text, as the system gives it>)."
then one ending, after one space. Commits: `RED(S1): reasons U1 and U1a`; `GREEN(S1): reasons U1 and U1a`, closes build impact 4.

### S2. Remembered cookie files: the model (D24-E17)

Spec: §4.2.1 Cookie file row, "Remembered cookie files", "The first-run line";
D24-E32 (3) for the file's lines (row `remembered_file_details`).

RED, `crates/refugium-node/tests/remembered.rs` (new):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `remembered_file_format` | the file's first line; one path per line, as used | `render([/a, /b c, /é])` has lines (`str::lines`) `refugium cookie paths 1`, `/a`, `/b c`, `/é`; `parse(render(x)) == x` for that list | a path written quoted or escaped; the first line missing |
| `remembered_bad_first_line` | a file that cannot be read, or a bad first line, holds no path | `parse` of `refugium cookie paths 2` then `/a` → empty; of an empty file → empty; of `/a` alone → empty; `FileStore::load` with no file → empty, and with `cookie-paths` a folder → empty; then a save of `[/p]` writes lines `refugium cookie paths 1`, `/p` (the bad file replaced) | a parser that skips the first line whatever it holds (gives `[/a]`) |
| `remember_moves_to_top` | most recent first; moved to the top, added if absent; no two equal | `remember` on [/a, /b, /c] with /b → [/b, /a, /c]; on [/b, /a, /c] with /d → [/d, /b, /a, /c] | (append) the path added at the end; (no-dedupe) the path added at the top and kept below as well |
| `remember_skips_unrememberable` | "A path that is not valid UTF-8, or that holds a line break, is not remembered."; D24-E32 (3): `\r` is a line break | `remember` with "/x\ny" → false, list [/a] unchanged; with "/x\ry" → false, unchanged; with the Unix path of bytes `/x` then `0xff` (`OsStr::from_bytes`) → false, unchanged; that non-UTF-8 case is `#[cfg(unix)]` (no Windows case: an `OsString` from ill-formed UTF-16 is not needed), the other two run everywhere | (no-skip) such a path remembered, which would break the file's lines; (lf-only-break) `\n` alone counted as a line break (a path with `\r` remembered, then read back without it) |
| `remembered_file_details` | D24-E32 (3): the lines written and read | `parse(b"refugium cookie paths 1\r\n/a\r\n\r\n/b\r\n/a\r\n/x\ry\r\n/c")` → [/a, /b, /c] (CRLF ends read as line ends, the blank line, the second /a and `/x\ry` skipped, `/c` read with no line end); `parse(b"refugium cookie paths 1\n/a\n/\xff\n")` → no path (not UTF-8: a file that cannot be read); `render([/a, /b])` is exactly `refugium cookie paths 1\n/a\n/b\n`; `FileStore::load` of a `cookie-paths` holding `refugium cookie paths 1\r\n/a\r\n/b\r\n` → [/a, /b] | (lf-only) lines split at `\n` alone (the first line keeps its `\r` and the file holds no path); (keep-blank) a blank line read as a path; (keep-dupes) the second /a kept; (keep-cr-line) `/x\ry` read as a path; (need-final-lf) a last line with no line end dropped (/c lost); (skip-bad-line) the line that is not UTF-8 skipped and /a kept; (no-final-lf) `render` without the last line's `\n` |
| `file_store_writes_tmp_then_renames` | the folder created; `.tmp` beside it, then a rename | `FileStore::new(<tmp>/missing/refugium)`: `save([/p])` creates the folder; `cookie-paths` holds the lines `refugium cookie paths 1`, `/p`; no `cookie-paths.tmp` is left; then with `cookie-paths.tmp` made a folder, `save([/q, /p])` returns an error and `cookie-paths` still holds `/p` alone; after the first save the folder holds `cookie-paths` alone (no lock file, no `.tmp`) | a store that writes `cookie-paths` in place (it would hold /q); one that does not create the folder |
| `default_prefers_remembered_existing` | the Cookie file default's order | `default_cookie_file_remembered` on Linux with `HOME` `/h` (system path `S` = `/h/.bitcoin/signet/.cookie`) and remembered [/r1, /r2]: /r2 and `S` exist → /r2; only `S` exists → `S`; nothing exists → /r1; nothing remembered and nothing exists → `S` | (system-first) draft 24's order, the system path before a remembered one; (ignore-existence) the most recent remembered path whether it exists or not; (no-remembered-fallback) the system rule when every remembered path is missing |
| `node_remembers_on_synced` | "When a Connect gives Synced (row N2; the start-up try too), its path moves to the top" | a `Node` with `load_remembered([/a])`, the field resolving to /b: the start-up try Synced → `remembered()` [/b, /a], `save_remembered` true; a Connect with the field edited to /c giving Node not reachable (U2) → unchanged, false; a Connect with /a Synced → [/a, /b], true; a second Synced Connect with /a while /a is at the top → list unchanged, `save_remembered` true; a Connect started with /b, the field edited to /z while it runs, Synced → /b at the top, not /z | (every-connect) remembering after every Connect; (save-on-change) a save only when the list changed (the second /a Connect saves nothing; review r1 I-6); not remembering the start-up try; the path read from the field at the end and not the Connect's own |
| `first_run_line_rule` | "The first-run line." | `first_run_line()` after the start-up try: nothing remembered at start, reason U1 → the line "Refugium needs your Bitcoin Core node, running on signet on this computer. It did not find the node's cookie file where Bitcoin Core keeps it by default."; reason U1a → none; reason U2 → none; something remembered at start, U1 → none; nothing remembered, Synced → none; and once shown, `begin_connect` → none, also when that Connect gives U1 again | (any-not-reachable) the line for every Node not reachable reason; (ignore-remembered) the line though a path was remembered at start; a line kept after a Retry |
| `remembered_rows_and_use` | the list's rows; "Use this file" is an edit; "Forget" | `load_remembered([/a, /b, /c])`, field /a → `remembered_rows()` [/b, /c]; `use_cookie_path(/c)` → field `/c`, rows [/a, /b], and a later `begin_connect` whose resolve gives /zzz uses /c; `forget_cookie_path(/b)` → true, list [/a, /c]; `forget_cookie_path(/nope)` → false | rows that include the field's path; "Use this file" not counted as an edit (the next Connect re-resolves) |

Filter: `cargo nextest run --locked -p refugium-node -E 'test(=remembered_file_format) | test(=remembered_bad_first_line) | test(=remember_moves_to_top) | test(=remember_skips_unrememberable) | test(=remembered_file_details) | test(=file_store_writes_tmp_then_renames) | test(=default_prefers_remembered_existing) | test(=node_remembers_on_synced) | test(=first_run_line_rule) | test(=remembered_rows_and_use)'` (10 rows).

GREEN: `remembered.rs`, `cookie.rs` and `node.rs` as "Names". Commits:
`RED(S2): remembered cookie files, model`; `GREEN(S2): remembered cookie files,
model` (item 6 closes at S4c).

### S3. The Connected line and the place to continue to: the models (D24-E16)

D24-E32 (1): `AppView::navigate(Route::Node)` from the Node screen itself keeps the
place (row `continue_place_kept_when_node_reopens`). Spec: §4.2.1 "Connected". The line is the spec's "Connected to Bitcoin Core <major>.<minor> on signet, synced to block <blocks>."
with `<major>.<minor>` as `NodeState::TooOld`'s text writes a version.

RED, `crates/refugium-node/tests/jobs.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `connected_line_text` | the Connected line's text; `<major>.<minor>` as check 4 writes it; `<blocks>` with separators | after a Synced Connect with `version` 310100 and `blocks` 327410: "Connected to Bitcoin Core 31.1 on signet, synced to block 327,410."; then a Mint job reading tip 327,411 (the session tip moves) → the line is unchanged; `version` 260000, `blocks` 999 → "Connected to Bitcoin Core 26.0 on signet, synced to block 999."; `version` 290100, `blocks` 1234567 → "… 29.1 … block 1,234,567."; `None` while Not connected and in Node not reachable | (raw-version) the version printed as Core sends it; (minor-from-last-digits) `version % 100` for the minor (31.0); (session-tip) the session tip's height (327,411); (no-separators) the height without separators |

RED, `crates/refugium-view/tests/shell_model.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `continue_place_kept_when_node_reopens` | D24-E32 (1): the start-up try ending on an open Node screen keeps the place | `navigate(Route::CreateSetup)`, `navigate(Route::Node)`, then `navigate(Route::Node)` again (what `connect_ended` does) → `continue_to()` (CreateSetup, "Continue to Create a setup"); the same from Restore → (Restore, "Continue to Open a setup from its plates"); from Start, Node, Node → (Start, "Continue to the start screen") | (reset-on-reopen) the second navigate taking the Node screen as "any other screen" (gives the start screen for CreateSetup) |
| `continue_place_labels` | "Continue to <place>": the place is the screen shown when the Node screen opened | `navigate(Route::Node)` from each route, then `continue_to()`: Start → (Start, "Continue to the start screen"); CreateSetup → (CreateSetup, "Continue to Create a setup"); Restore → (Restore, "Continue to Open a setup from its plates"); Balance → (Balance, "Continue to Balance"); RoundReceive → (RoundReceive, "Continue to Receive"); Send → (Send, "Continue to Send"); OpenFromPlates (any other screen) → (Start, "Continue to the start screen") | (always-start) the place fixed at the start screen, the brief's "(opened from the start screen, or by the start-up try)" |

Filter: `cargo nextest run --locked --workspace -E 'test(=connected_line_text) | test(=continue_place_kept_when_node_reopens) | test(=continue_place_labels)'` (3 rows).

Commits: `RED(S3): Connected line and place, models`; `GREEN(S3): Connected line
and place, models` (item 5 closes at S4b).

### S4a. The Node form's layout and the status bar (D24-E13, D24-E14)

D24-E32 (19) gives the "Network: signet" line a note's look (Plex Sans, `body-min`,
`text-muted`; `round_blocks_keep_their_look` reads it at S5a). At S4a it is a plain
`Text` with that look and the id `node-network`; S5a's GREEN makes it a
`SelectableText` (review r1 I-2; S4b says the same of the other two). Spec: §4.2.1 "Layout",
the challenge's paragraph, "Node not reachable"'s status-bar clause, the status bar's sentences after the node states table, §12.1 row E18.

RED, `crates/mr-gui/tests/node_screen.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `node_form_column_width_set` | the column's width rule; centred; the same before and after a Connect | `NodeColumn`'s width: Node screen at 1890 x 1400 → 720 before any Connect, after a Connect giving U1 with a 300-character path, and after one giving Synced with a 200-character challenge (Show details open); its left and right margins in the page equal within 0.5 px; at 600 x 1400 → 536 (600 less 32 px a side); Restore step 1 at 1440 x 1400 → 720; at 600 x 1400 (narrow: the rail stacks, the step's padding is 20 px) → 560; in each case the Port and Cookie file fields' frames are as wide as the column | today's `max-width: 720px` column, which takes its width from its content (about 190 px before a Connect at 1890, W-2) |
| `node_form_texts_wrap_inside` | every text wraps inside the column; a long word breaks anywhere | with Cookie file `/home/` then 300 `x` then `/.cookie` (no space) and that path's U1 text shown, and a 200-hex challenge under Show details: every `Text` and `TextInput` inside `NodeColumn` ends at or before the column's right edge (0.5 px), and the column is still 720 at 1890 | a text whose minimum width is its longest word (Slint's `word-wrap` minimum, `textlayout/sharedparley/shaping.rs` L346), which widens past the column |
| `node_form_order` | the form's order, top to bottom | the y of each part, increasing. Not connected: "Node"; "Network: signet"; Address; Port; Sign in with; Cookie file; Connect; no state's text and no Retry; while a Connect runs, the running job's line at Connect's height, beside it. Tip old (check 7 fails after check 5 passed, so the challenge line exists): the same, then the state's text; Retry; Show details; then "Show details" pressed: the challenge line "Signet challenge: …" below "Hide details", and below every part above it (review r2 I-3). "Network: signet" shows in every state and on Restore step 1. (S4b adds the Synced case, S4c the first-run line and the list.) | today's order (the challenge above Connect; no network line) |
| `node_form_show_details` | "Show details": its role and states, closed at start, kept for the session, no call | after a Synced Connect on Core 29.0 (challenge `512103ad`): a button labelled "Show details", `accessible-expandable` true, `accessible-expanded` false, no "Signet challenge: 512103ad" shown; pressed → labelled "Hide details", expanded true, the line shown under it; pressed again → hidden, "Show details"; open, then "Back to start" and "Connect to your node" → still open; open on the Node screen → open on Restore step 1; no Core call on any press; a Connect giving U2 (no challenge) → no button; Core 26.0 → the line "Signet challenge: not shown for Core before 29.0" under it | draft 24's challenge shown as a note under the fields; a checkbox role; a state reset when the screen is opened again |
| `node_screen_state_text_and_retry` | (rewritten) the challenge under Show details | its last part presses "Show details" before looking for "Signet challenge: 512103ad" | |

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `status_bar_name_only_on_node_form` | E14: the name only on the Node screen and Restore step 1; text and Retry elsewhere | Node not reachable (U2) and Wrong network, each: on the Node screen and on Restore step 1 the status bar's texts are the name, "Signet" and the tagline, no state text, no Retry; on Restore step 2, the start screen, Create step 4 and Balance: the name, the text once and one Retry; Synced and Not connected: the name only everywhere | (route-only) the name only on all of Restore (step 2 then shows no Retry); (node-only) the name only on the Node screen alone (Restore step 1 repeats the text, review r1 I-2); (draft) the text and Retry everywhere, W-33 |
| `fold_i1_status_bar_not_reachable_text_and_retry` | (rewritten) as "Existing tests" G4 | its "Node" and "Restore" cases expect the name only; a "Restore step 2" case expects the text and Retry | |
| `fold_i1_status_bar_every_retry_state_text_and_retry` | (rewritten) as "Existing tests" G4 | its "Node" case expects the name only; in its second loop each state's window is first checked on the Node screen (route `Node`, the name and not the text, no Retry), then `to_start` and the existing size loop runs on the start screen | |

Build mutants (S4a GREEN): `NodeColumn` with `max-width: 720px` and no set width
(`node_form_column_width_set` fails at 1890 before a Connect); the U1 text block with
its default minimum width (`node_form_texts_wrap_inside`); the challenge back above
Connect (`node_form_order`); `ShowDetails` without `expandable`
(`node_form_show_details`); `name-only` bound to the Node route alone
(`status_bar_name_only_on_node_form`, Restore step 1).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=node_form_column_width_set) | test(=node_form_texts_wrap_inside) | test(=node_form_order) | test(=node_form_show_details) | test(=node_screen_state_text_and_retry) | test(=status_bar_name_only_on_node_form) | test(=fold_i1_status_bar_not_reachable_text_and_retry) | test(=fold_i1_status_bar_every_retry_state_text_and_retry)'` (8 rows).

Commits: `RED(S4a): Node form layout, status bar`; `GREEN(S4a): Node form layout,
status bar`, closes build impact 1, 2 and 3. The first-run line and the Connected
line exist from S4b and S4c; `node_form_order`'s cases that need them are added in
those steps' RED commits (the row's name is unchanged; S4a's version asserts the
parts that exist).

### S4b. Connected, and Continue to <place> (D24-E16)

Cites D24-E32 (1), (2) and (4). Spec: §4.2.1 "Connected". At S4b (review r1 I-2:
`SelectableNotice` and `SelectableText`'s look properties arrive only at S5a's
GREEN), `ConnectedLine` is an `ActionNotice`-shaped element: an `Icon` (`d` `M5
12l5 5 9-10`, `stroke` `Theme.ice`, 14 px, x 0, y 2 px) and a `Text` from x 20 px
(`font-family` `Theme.body`, `font-size` `Theme.body-size`, `color` `Theme.text`,
`wrap: word-wrap`), the id `node-connected` on the element. Likewise S4a's
`node-network` and S4c's `node-first-run` are plain `Text`s with their D24-E32 (19)
look. S5a's GREEN converts all three to `SelectableNotice` / `SelectableText` with
the same look; until then `node_form_selectable_blocks` is RED on them (S5a's RED
message quotes that failure).

RED, `crates/mr-gui/tests/node_screen.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `node_screen_connected_line` | the Connected line under Connect while Synced, after its icon; Continue on the Node screen only | a Synced Connect on the Node screen (`version` 310100, `blocks` 327410): under Connect, an `Icon` then "Connected to Bitcoin Core 31.1 on signet, synced to block 327,410."; then the button "Continue to the start screen" (opened from the start screen); the same Connect from Restore step 1: the line, no "Continue to" button; Node not reachable: no line | Continue shown wherever the form is (Restore step 1 too); a line shown in every state |
| `connect_secondary_while_synced` | "while the node is Synced, Connect is drawn as a secondary button" | Tab to Connect while Not connected: its focus ring has the inner `ground` ring (a primary button's, `FocusRing.inner-ground`); after a Synced Connect, Tab to Connect: no inner ring | Connect left primary |

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `continue_after_synced_connect` | the place, its label, the focus, no call of its own; Create and Restore keep their step and entries | Create step 3 with both keys typed, "Connect to your node" → Node screen → Connect, Synced: the one focus ring is on "Continue to Create a setup"; pressed: Create step 3, keys and names as typed, no Core call by the press; Create step 3 again, with the start-up try held: "Connect to your node" → Node screen; the try ends Node not reachable (the Node screen opened again, D24-E32 (1)) → Retry, Synced → "Continue to Create a setup"; Balance after the node was lost (a read's reply, §12.1 row E18) → Node screen → Retry, Synced → "Continue to Balance", focused; pressed: Balance, no Core call by the press or the opening (the Retry's Connect cleared the kept results, §12.1 row E25), and its node data the check-again text "Refugium needs this setup checked and watched again: press Check (Restore, step 5), then 'Watch this setup'."; Receive alike: "Continue to Receive", focused; pressed: Receive, no Core call, the check-again text; Send alike, no call; the start screen → "Continue to the start screen"; a new window, no start-up try yet: "Open a setup from its plates" (Restore step 1, Not connected), Continue, the card typed at step 2, Continue to step 3; then the start-up try started and held, released giving Node not reachable (U2) → Node screen → Retry, Synced → "Continue to Open a setup from its plates"; pressed: Restore step 3, the card kept (review r2 I-2: Restore's inputs are refused while a job runs, and `RestoreModel::open` gives step 2 while Synced) | the focus left on Connect (W-3); a Continue that calls `RestoreBridge.opened()` (Restore back at step 2: `RestoreModel::open` gives step 2 while Synced); a place that loses Balance (`continue_to` without its Balance arm gives "Continue to the start screen"); a place reset by the try's second navigate (gives "Continue to the start screen") |
| `synced_after_leaving_node_moves_no_focus` | D24-E32 (2): no focus move once the holder left the Node screen | the start screen → "Connect to your node" → Node screen → Connect, its reply held; "Back to start" (the start screen shown, the Connect still running); the reply released, Synced: `NodeBridge.focus-continue` is what it was before the Connect, the focused element is the one focused before the release, and the route is Start; the same Connect with the Node screen shown at the release: `focus-continue` changed and "Continue to the start screen" focused | (always-bump) `focus-continue` changed whatever screen is shown; (navigate-back) a Synced that opens the Node screen again to move the focus |
| `node_form_order` | (rewritten in this RED) the Synced case's Connected line and Continue | as its S4a row, with the Synced case | |

Build mutants (S4b GREEN): `show-continue` without the Node-screen test
(`node_screen_connected_line`, Restore step 1); Connect `primary: true` always
(`connect_secondary_while_synced`); no `focus-continue` change on Synced, Continue to Restore through
`RestoreBridge.opened()`, and `AppView::continue_to` without its
`Route::Balance` arm (`continue_after_synced_connect`, each alone); `focus-continue` changed without the
route test (`synced_after_leaving_node_moves_no_focus`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=node_screen_connected_line) | test(=connect_secondary_while_synced) | test(=continue_after_synced_connect) | test(=synced_after_leaving_node_moves_no_focus) | test(=node_form_order)'` (5 rows).

Commits: `RED(S4b): Connected line, Continue`; `GREEN(S4b): Connected line,
Continue`, closes build impact 5.

### S4c. Remembered cookie files on the screen (D24-E17)

Cites D24-E32 (3) (the file's lines, built at S2), (19) (the first-run line's and the
heading's look) and (20) (a row's layout). Spec: §4.2.1 "Remembered cookie files", "The
first-run line"; §10.3 "This round". The first-run line is a plain `Text` here, id
`node-first-run`, with its D24-E32 (19) look; S5a's GREEN makes it a
`SelectableText` (review r1 I-2).

RED, `crates/mr-gui/tests/node_screen.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `node_screen_remembered_list` | the list, its rows and buttons, their names, disabled while a job runs | `A` and `B` paths under `CARGO_TARGET_TMPDIR`, `A` an existing file, `B` not; a `MemoryStore` [A, B] set before the start-up try (the field resolves to A, the most recent that exists): under Cookie file, "Cookie files that worked before:" then one row, B, with buttons "Use this file" (accessible label "Use " then B) and "Forget" ("Forget " then B); "Use this file" → the field reads B, no Core call, the row now A; while Synced at A, the note "Not used until you press Connect." under Cookie file; "Forget" on A → no row and no heading, the store's last save [B], no Core call; while a Connect runs, both buttons disabled; each row (D24-E32 (20)): the path's block as wide as `NodeColumn` (0.5 px), both buttons' tops below the path's bottom, "Use this file" at the column's left edge (0.5 px) and left of "Forget" | rows that include the field's path; "Use this file" that starts a Connect; buttons named by their visible text only; (beside) the buttons beside the path |
| `node_screen_first_run_line` | the first-run line on the form, until the next Connect starts | no store and a start-up try giving U1: the first-run line above "Network: signet", on the Node screen and on Restore step 1; Retry → gone as soon as the Connect starts (checked while it is held), and still gone after it gives U1 again | a line kept until a Synced Connect |
| `node_screen_reads_store_once` | read once, before the start-up try; "says nothing" on a failed write | a `MemoryStore`: `loads()` is 1 after install, the start-up try and two Connects; `saved().len()` is 3 after the start-up try and two Connects, all Synced at one path (each Synced Connect saves, the list moved or not, review r1 I-6), and a Connect giving Node not reachable then saves nothing (still 3); with `fail_saves(true)`: the screen's texts are the same as with a store that saves (no new text), and the list in memory still has the new path on top | a load per Connect; a failed save shown to the holder; a save only when the list moved (`saved().len()` 1) |
| `node_form_order` | (rewritten in this RED) the first-run line and the list in the order | as its S4b row, with the first-run line's case and the list between Cookie file and Connect | |

RED, `crates/refugium-view/tests/rescan_offer.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `config_dir_is_the_scan_records_folder` | "the scan record's folder" | `config_dir`: Unix with `XDG_CONFIG_HOME` `/x` → `/x/refugium`; Unix with `HOME` `/h` only → `/h/.config/refugium`; macOS → `/h/Library/Application Support/Refugium`; Windows with `APPDATA` `C:\A` → `C:\A\Refugium`; each case `record_path` = `config_dir` joined with `scan-records`; no variable → `None` | a cookie-paths folder of its own (`~/.refugium`) |

Build mutants (S4c GREEN): `remembered_rows` returning the whole list, and the row a
`HorizontalLayout` with the buttons beside the path (`node_screen_remembered_list`,
each alone); the first-run flag cleared at the end of a Connect
instead of its start (`node_screen_first_run_line`); `load` called in each Connect's
start, and the save made only when the list moved (`node_screen_reads_store_once`,
each alone); `config_dir` giving a folder of its own, `~/.refugium`
(`config_dir_is_the_scan_records_folder`).

Filter: `cargo nextest run --locked --workspace -E 'test(=node_screen_remembered_list) | test(=node_screen_first_run_line) | test(=node_screen_reads_store_once) | test(=node_form_order) | test(=config_dir_is_the_scan_records_folder)'` (5 rows).

GREEN also wires `child.rs`, and `node_screen`'s Cookie file default through the remembered list (`resolve_default(remembered)`, review r1 I-1), as "Names" says. Commits: `RED(S4c): remembered cookie
files on screen`; `GREEN(S4c): remembered cookie files on screen`, closes build impact 6.

### S5a. Selectable blocks: the parts, the Node form and the status bar (D24-E30)

Cites D24-E32 (4), (5), (6) and (19). Spec: §5.5 "Selectable text", "Mouse selection on
a page that scrolls"; the framework row "§5.5 keyboard operation". The RED commit
adds `SelectableHarness` with today's parts and the `SelectableNotice` stub ("Names",
`ui/round/harness.slint`), so every row below compiles at RED; the guard rows are
listed after the Build mutants.

RED, `crates/mr-gui/tests/selection_paste.rs` (new, its own binary and platform):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `selectable_text_middle_click_keeps_value` | "A block always shows its value"; the restore in `edited` and `changed` | `SelectableHarness` on the test's platform (selection clipboard `EVIL`): for each listed component (`SelectableText`, `SelectableNotice`, `PanelLines`, by name in the test) showing `bc1qREALADDRESS`, a middle-button press and release on it → its value is `bc1qREALADDRESS`; then the value set to `bc1qNEWVALUE` → `bc1qNEWVALUE`. Second assertion: no `.slint` file under `crates/mr-gui/ui/` (every folder) holds `read-only: true` in a component other than the three listed and `PanelRow` | a block without the `edited` restore (shows `bc1qREALADDRESSEVIL` or similar); without the `changed` restore (stays `bc1qREALADDRESS`, the binding cut); a fourth read-only component left off the list |

RED, `crates/mr-gui/tests/selectable_drag.rs` (new, mock time):

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `selectable_text_quick_drag_pans` | "a press on a block that moves more than 8 px … within half a second … pans the page and selects nothing" | `SelectableHarness`, `tall`: a left press on the block, a move 40 px up after 50 ms, a release: `page-y` changed, `anchor` equals `cursor` | a page with `mouse-drag-pan-enabled: false` (P-18b's alternative: the drag selects; a guard row, see below) |
| `selectable_text_held_drag_selects` | "A press held still for half a second and then dragged selects" | the same press, 600 ms of mock time, then the 40 px move and a release: `page-y` unchanged, `anchor` differs from `cursor` | a block that cannot take a press (an overlay `TouchArea` over it) |
| `selectable_text_drag_selects_on_still_page` | "On a page that cannot scroll, press and drag selects at once" | `tall` false: a press, a 40 px move after 50 ms: `anchor` differs from `cursor` | a page whose content is taller than its view by mistake (the press waits) |
| `selectable_text_click_word_and_paragraph` | double-click a word, triple-click a paragraph | a block holding "alpha beta\ngamma": a double click on "beta" → the selection is `beta`; a triple click → `alpha beta` | a block with `enabled: false` (no selection at all) |
| `selectable_text_keyboard_select_all_copy` | "Tab to the block, then the system's select-all and copy keys" | Tab to the block holding two lines, Ctrl+A, Ctrl+C: the default clipboard holds both lines, joined by "\n" | one block per line (the clipboard holds one line) |
| `selectable_text_wheel_scrolls_page` | "the mouse wheel over a block scrolls the page as it does anywhere else" | `tall`: a wheel event of 40 px over the block and one over the page beside it move `page-y` by the same amount | a block in its own scrollable `Flickable` (the wheel is taken; a `Flickable` that cannot scroll passes the wheel on, `items/flickable.rs` L469-477) |
| `selectable_text_shift_arrow_selects` | D24-E32 (6): the cursor shows, and Shift and the arrow keys select from it | `SelectableHarness`: Tab to the first `SelectableText`, holding "alpha beta" (`anchor` and `cursor` 0: a read-only `TextInput` selects nothing on Tab, `items/text.rs` L1236-1247), then Shift+Right twice → `anchor` 0, `cursor` 2; and a source read: no `.slint` file under `crates/mr-gui/ui/` sets `text-cursor-width` | (hidden-cursor) a block with `text-cursor-width: 0px`; a block whose `key-pressed` takes the arrow keys |
| `selectable_text_tab_leaves_block` | "Tab and Shift+Tab leave a focused block like any control" | with a button before and after the block: Tab from the block focuses the next button; Shift+Tab from it the one before | a block wrapped in a `FocusScope` whose `capture-key-pressed` accepts Tab |
| `no_page_sets_mouse_drag_pan` | "No page sets `mouse-drag-pan-enabled`." | no `.slint` file under `crates/mr-gui/ui/` holds `mouse-drag-pan-enabled` | P-18b's alternative written into a page |

RED, `crates/mr-gui/tests/node_screen.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `node_form_selectable_blocks` | "On the Node form … the selectable blocks are exactly" | the read-only `TextInput`s inside `NodeColumn`, by text, in four states (review r1 I-5): Not connected with a `MemoryStore` [A, B], A an existing file under `CARGO_TARGET_TMPDIR` and B not (the field resolves to A; B's row shows); U1 at the start-up try with no store and the Port field then emptied (the first-run line, Port's refusal and the state's text show); Synced with Show details open, then Cookie file edited to `/other` (the note "Not used until you press Connect." shows under it, and the latest Connect's path shows as a remembered row) and then a Connect started and held (`ScriptedCore::hold` before its first reply; the running job's line shows, the state is still Synced, so the Connected line and the challenge line still show; review r2 I-1); Tip old: exactly Address's value `127.0.0.1`, Sign in with's value `Cookie file`, `Network: signet`, the first-run line, Port's refusal `Port: from 1 to 65535.`, each remembered path, the state's text, the Connected line and the challenge line, each where it shows; "Not used until you press Connect." and the running job's line are plain `Text` | a field note or the job line made a block; (first-run-text) the first-run line a plain `Text` |
| `node_screen_keeps_focused_block_in_view` | "The page scrolls to keep a focused block in view" | the Node screen at 1440 x 560, Synced, Show details open (the row first asserts the page's content is taller than its view; if it is not, the implementer STOPs): Tab to each block in turn; each one's focus ring lies between the header's bottom and the status bar's top | `NodeScreen` left a plain `Flickable` (Slint scrolls a focused item only flush with the edge, cutting its ring: walk 1 I-1) |

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `status_bar_state_text_block` | "The status bar's state text is one selectable block; its state name is not."; D24-E32 (5) | Node not reachable on Create step 2 (UI §8.3's example's steps 1 and 2, `create_steps_1_and_2`): inside `Footer`, one read-only `TextInput` holding the state's text; the state's name a plain `Text`; at 1440 x 560, the page at its top and able to scroll (the row first asserts that a wheel of -200 px over the page moves the step's heading "People and roles" up, then that a wheel back returns it to its top; if not, the implementer STOPs); then, with nothing focused, Shift+Tab focuses the bar's Retry and a second Shift+Tab focuses the block (Tab reaches the block), and after each the heading's y (the page's `content-y`) is unchanged | the name made a block; the text left a plain `Text`; (in-page) the bar's block setting `PanelFocus` (the page scrolls toward it) |
| `round_blocks_keep_their_look` | "A block keeps the font, size, colour and icon the text has today"; D24-E32 (4), (19) | for each block id of the inventory (S5a: the Node form's and the status bar's), the element at that id in its `.slint` file sets the font family, size and colour tokens and the icon the inventory gives (a source read of the file); among them `node-connected`: icon `M5 12l5 5 9-10`, 14 px, `icon-color` `Theme.ice`, the text `Theme.body`, `Theme.body-size`, `Theme.text`; `node-network`: `Theme.body`, `Theme.body-min`, `Theme.text-muted`; `node-first-run`: `Theme.body`, `Theme.body-size`, `Theme.text`, no icon; and the heading `node-remembered-heading` (not a block, a `Text`): `Theme.body`, `Theme.body-min`, `Theme.text-muted` | an amber notice built on `SelectableText` (Plex Mono, `text` colour, no icon); (r2-path) the check mark drawn with `M5 12.5 L10 17.5 L19 7` or the warning path; (amber-first-run) the first-run line an amber notice |

Build mutants (S5a GREEN): `SelectableNotice` without its `edited` restore, then
without its `changed` restore (`selectable_text_middle_click_keeps_value`, each
alone); `RoundPage` with `mouse-drag-pan-enabled: false`
(`selectable_text_quick_drag_pans`, `no_page_sets_mouse_drag_pan`); the cookie note a
`SelectableText` (`node_form_selectable_blocks`); the running job's line a
`SelectableText` (`node_form_selectable_blocks`, review r2 I-1); `NodeScreen` back to a plain
`Flickable` (`node_screen_keeps_focused_block_in_view`; if it passes, the implementer
reports that the row is weaker than planned and STOPs); the state name a
`SelectableText`, and the `Footer`'s block with `in-page: true`
(`status_bar_state_text_block`, each alone); `ConnectedLine` with the warning path
(`round_blocks_keep_their_look`); `text-cursor-width: 0px` on `SelectableText`
(`selectable_text_shift_arrow_selects`); the first-run line a plain `Text`
(`node_form_selectable_blocks`, review r1 I-5). And, each alone (review r1 I-7): an
overlay `TouchArea` over `SelectableText`'s input (`selectable_text_held_drag_selects`,
`selectable_text_drag_selects_on_still_page`); `enabled: false` on its `TextInput`
(`selectable_text_click_word_and_paragraph`); the harness's two-line block as two
`SelectableText`s (`selectable_text_keyboard_select_all_copy`); `SelectableText`
inside its own `Flickable` whose `viewport-height` is twice its height
(`selectable_text_wheel_scrolls_page`); a `FocusScope` around the input whose
`capture-key-pressed` accepts Tab (`selectable_text_tab_leaves_block`).

Guard rows (review r1 I-7): today's `SelectableText` already gives what
`selectable_text_held_drag_selects`, `selectable_text_drag_selects_on_still_page`,
`selectable_text_click_word_and_paragraph`, `selectable_text_keyboard_select_all_copy`,
`selectable_text_wheel_scrolls_page`, `selectable_text_shift_arrow_selects`,
`selectable_text_tab_leaves_block`, `selectable_text_quick_drag_pans` and
`no_page_sets_mouse_drag_pan` assert. They compile at RED (the harness is in the RED
commit, "Names") and may pass there; the RED message lists them as guard rows, and
the Build mutants above are what show each can fail.

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=selectable_text_middle_click_keeps_value) | test(=selectable_text_quick_drag_pans) | test(=selectable_text_held_drag_selects) | test(=selectable_text_drag_selects_on_still_page) | test(=selectable_text_click_word_and_paragraph) | test(=selectable_text_keyboard_select_all_copy) | test(=selectable_text_wheel_scrolls_page) | test(=selectable_text_shift_arrow_selects) | test(=selectable_text_tab_leaves_block) | test(=no_page_sets_mouse_drag_pan) | test(=node_form_selectable_blocks) | test(=node_screen_keeps_focused_block_in_view) | test(=status_bar_state_text_block) | test(=round_blocks_keep_their_look)'` (14 rows).

Commits: `RED(S5a): selectable parts, Node form, status bar`; `GREEN(S5a): selectable
parts, Node form, status bar`, closes build impact 8.

### S5b. Selectable blocks on every other round screen (D24-E30)

Cites D24-E32 (7) to (18): the inventory's verdicts are its answers, each citing its
item.

RED, `crates/mr-gui/tests/round_screens.rs`:

| Test | Pins | Expected | Catches |
|---|---|---|---|
| `round_screens_selectable_blocks` | the table of every round screen's selectable blocks by name; one Tab stop each | a table in the test: for each screen of `tour`, and for `held_run(Held::Rescan)`'s window (Restore step 6 while item 5c's rescan runs: step 6's amber line and its elapsed-time lines show; its held call released at the end; the tour shows no elapsed-time line; class sweep, review r2), the inventory's S rows that show there, each by its block name and its expected text (read from the screen's bridge, so the expectation follows the model); on each screen the read-only `TextInput`s equal that set, and Tab reaches each once (`round_screens_keyboard`'s count includes them). D24-E32's blocks are in it: a list of amber notices gives one block per notice (Receive's amber block with two lines: two blocks); Balance's `balance-core-line` and `balance-read-line`; each member shown, `member-label` and `member-amounts` (its text the confirmed and the unconfirmed text with three spaces between); Send's `send-saved`; Create step 5's `create-plate-plan`, `create-kits` and `create-checklist`, one block each; the tour's Create step 1 shows Manual's reason (a reason under a disabled choice), not a block | an S text left a plain `Text`; an N text made a block; a list split into a block per line; (notices-joined) a list of amber notices joined into one block; (amounts-apart) a member's two amounts as two blocks; (reason-block) a disabled control's reason made a block; (elapsed-block) an elapsed-time line made a block |
| `round_blocks_keep_their_look` | (rewritten in this RED: extended to every S row of the inventory) | as its S5a row, for every block id | |
| `walk1_i1_save_by_tab_from_copy_all` | (rewritten) as "Existing tests" G8 | the bound counts the blocks between | |
| `walk1_i1_watch_by_tab_from_copy_all` | (rewritten) as "Existing tests" G8 | the bound counts the blocks between | |
| `mr_panel_widget_lines` | (rewritten) as "Rules for what the greps cannot list" (review r2 I-4) | the top line found as a `TextInput` inside a `SelectableNotice` | |
| `walk1_i1_panel_text_and_icons` | (rewritten) as "Rules for what the greps cannot list" (review r2 I-4) | the panel's one read-only `TextInput` is the one holding `copy_all()` | |

Build mutants (S5b GREEN): one S row of each screen, one the row's states show there,
left a plain `Text`, and one N row the row's states show made a block, a member's
amounts as two blocks, and Create step 5's kit lines one block per line
(`round_screens_selectable_blocks`, each alone); an amber row built on
`SelectableText` (`round_blocks_keep_their_look`).

Filter: `cargo nextest run --locked -p mr-gui -E 'test(=round_screens_selectable_blocks) | test(=round_blocks_keep_their_look) | test(=walk1_i1_save_by_tab_from_copy_all) | test(=walk1_i1_watch_by_tab_from_copy_all) | test(=mr_panel_widget_lines) | test(=walk1_i1_panel_text_and_icons)'` (6 rows).

Commits: `RED(S5b): selectable blocks on the round's screens`; `GREEN(S5b):
selectable blocks on the round's screens`, closes build impact 7.

### S6. Close

No new rows. The whole gate (below) on the final head, `scripts/xvfb-tests.sh` and
`scripts/regtest.sh` on Core 31.1 and 26.0 (unchanged counts: refugium-node's
`regtest_restart_gives_node_not_reachable` still gives U1, the cookie being removed);
FOLLOWUPS: every `walk2-pr1-build-impact` line closed with its GREEN sha; the
`walk2-pr1-spec-*-deferred-minors` items a ruling answered marked so. Commit:
`FOLLOWUPS: walk-2 PR 1 build closes`. Then the mandatory whole-diff adversarial
review (`design/agent-reports/whole-diff-walk2-pr1.md`), dispatched by the
coordinator.

## Selectable text inventory

Every text element of `crates/mr-gui/ui/round/*.slint` (not the parts' own window,
`harness.slint`) and of `shell.slint`'s `Footer`, at 48d9f8b, by file:line. Verdict:
**S** (a block: its name; its look is the element's today), **N** (not selectable:
the spec's kind), or **OP-n**. The step rails (`RailStep`, `wizard/parts.slint`)
and every button's own text are controls (N) and are not listed; so is the header
above each round screen (`StartFlowHeader`'s `Brand`, a title: N). `scripts/
plan-walk2-pr1-check.py` fails when an element of the tree has no row here.
The lines are 48d9f8b's (the plan's gate checks the plan branch's tree); they move
as S4a to S4c edit the files, and the build's own table (`round_screens_selectable_blocks`)
names blocks, not lines.

| Element | Shows | Kind | Verdict |
|---|---|---|---|
| node.slint:50 | `ShownValue`'s label ("Address", "Sign in with") | field label | N: field label |
| node.slint:56 | `ShownValue`'s value | value | S: inside `ShownValue` (rows :109, :121) |
| node.slint:108 | "Node" | title | N: title |
| node.slint:109 | Address's value `127.0.0.1` | value | S: `node-address` (Plex Mono, `body-size`, `text`) |
| node.slint:118 | Port's refusal | refusal | S: `node-port-refusal` (Plex Sans, `body-min`, `text-muted`) |
| node.slint:119 | Port's "Not used until you press Connect." | hint (named) | N: hint |
| node.slint:121 | Sign in with's value "Cookie file" | value | S: `node-signin` (Plex Mono, `body-size`, `text`) |
| node.slint:130 | Cookie file's note | hint (named) | N: hint |
| node.slint:132 | the signet challenge line | value | S: `node-challenge` (Plex Sans, `body-min`, `text-muted`), under Show details |
| node.slint:142 | the running job's line | hint (named) | N: hint |
| node.slint:151 | the state's text | state text | S: `node-state` (amber notice, `body-size`, warning icon) |
| parts.slint:71 | a field's label | field label | N: field label |
| parts.slint:127 | the seed rule's refusal under a field | refusal | S: `field-refusal` (amber notice, `body-min`) |
| parts.slint:133 | `MrWorking`'s line while mr runs | job line | N: job line (D24-E32 (9)) |
| parts.slint:295 | the panel's title "What mr printed" | title | N: title |
| parts.slint:306 | the panel's top lines (`mr:` failures, amber) | panel text | S: `panel-top` (amber notice; one block per notice, D24-E32 (7)) |
| parts.slint:307 | the panel's lines | panel text | S: `panel-lines` (as today) |
| parts.slint:313 | the panel's legend lines | legend | N: legend (D24-E32 (10)) |
| shell.slint:177 | the state's name | state name (named) | N: state name |
| shell.slint:185 | the network band "Signet" | band | N: band (D24-E32 (17)) |
| shell.slint:187 | the tagline (wide) | tagline | N: tagline (D24-E32 (17)) |
| shell.slint:208 | the state's text | state text (named) | S: `bar-state` (Plex Sans, `body-min`, `text`) |
| shell.slint:222 | the running job's line beside Retry | job line | N: job line (D24-E32 (9)) |
| shell.slint:231 | the tagline (narrow) | tagline | N: tagline (D24-E32 (17)) |
| create.slint:209 | the tick box's "✓" | decoration | N: decoration (no accessible role) |
| create.slint:218 | a tick box's label | control text | N: control text |
| create.slint:263 | "Setup" | title | N: title |
| create.slint:264 | the inputs' reason (step 1) | job line | N: job line (D24-E32 (9)) |
| create.slint:279 | "Manual" (a disabled choice) | control text | N: control text |
| create.slint:283 | Manual's reason | reason | N: reason (D24-E32 (8)) |
| create.slint:290 | a preset's description | note | N: description (D24-E32 (11)) |
| create.slint:294 | "Slot table" | field label | N: field label |
| create.slint:311 | "People and roles" | title | N: title |
| create.slint:312 | the inputs' reason (step 2) | job line | N: job line (D24-E32 (9)) |
| create.slint:324 | a participant's token | identifier | N: a row's label beside its controls (D24-E32 (14)) |
| create.slint:339 | "Seeds this kit holds" | field label | N: field label |
| create.slint:398 | a seat letter's refusal | refusal | S: `create-letter-refusal` (amber notice, `body-min`) |
| create.slint:400 | the letter hint | note | N: hint (D24-E32 (11)) |
| create.slint:402 | the letter table | table | N: a table the same for every setup (D24-E32 (14)) |
| create.slint:416 | "Seeds and keys" | title | N: title |
| create.slint:417 | the inputs' reason (step 3) | job line | N: job line (D24-E32 (9)) |
| create.slint:419 | the waiting path line (`path-state` 0) | waiting text | N: waiting text (D24-E32 (18)) |
| create.slint:422 | the path heading | title | N: title |
| create.slint:423 | the paths | value | S: `create-paths` (Plex Mono, `body-min`, `text`) |
| create.slint:424 | the path legend | legend | N: legend (D24-E32 (10)) |
| create.slint:428 | the path heading (another result) | title | N: title |
| create.slint:429 | the path call's lead | notice | S: `create-path-lead` (amber notice; one block per notice, D24-E32 (7)) |
| create.slint:430 | the path call's panel | panel text | S: panel (parts.slint:306, :307) |
| create.slint:443 | a key's refusal | refusal | S: `create-key-refusal` (amber notice, `body-min`) |
| create.slint:444 | "Cleared: the setup changed. …" | notice | S: `create-key-cleared` (amber notice, `body-min`) |
| create.slint:451 | "Check and mint" | title | N: title |
| create.slint:463 | Mint's reason | reason | N: reason (D24-E32 (8)) |
| create.slint:466 | the Mint job's text in place of its result | job's text in place of its result | S: `create-job-text` (amber notice, `body-size`) |
| create.slint:474 | "Switch to Advanced to consent, or change the setup." | notice | S: `create-guided-consent` (amber notice, `body-min`) |
| create.slint:477 | the shown call's lead | notice | S: `create-shown-lead` (amber notice; one block per notice, D24-E32 (7)) |
| create.slint:478 | Continue's reason after a shown call | reason | N: reason (D24-E32 (8)) |
| create.slint:479 | the shown call's panel | panel text | S: panel (parts.slint:306, :307) |
| create.slint:483 | "Set id" | field label | N: field label |
| create.slint:484 | the set id | value | S: `create-set-id` (Plex Mono, `body-min`, `text`) |
| create.slint:485 | "Card digest" | field label | N: field label |
| create.slint:486 | the card digest | value | S: `create-digest` (Plex Mono, `body-min`, `text`) |
| create.slint:487 | "Card" | field label | N: field label |
| create.slint:488 | the card strings | value | S: `create-card` (one block, every string; Plex Mono, `body-min`, `text`) |
| create.slint:489 | the minted card's amber lines | notice | S: `create-amber` (amber notice; one block per notice, D24-E32 (7)) |
| create.slint:490 | the minted panel | panel text | S: panel (parts.slint:306, :307) |
| create.slint:491 | "This card and its kit notes exist only on this screen. …" | notice | S: `create-minted-text` (amber notice, `body-size`) |
| create.slint:507 | Save's reason | reason | N: reason (D24-E32 (8)) |
| create.slint:508 | Print's reason | reason | N: reason (D24-E32 (8)) |
| create.slint:512 | "This Mint was refused" | title | N: title |
| create.slint:513 | the refused Mint's lead | notice | S: `create-refused-lead` (amber notice; one block per notice, D24-E32 (7)) |
| create.slint:514 | the refused Mint's panel | panel text | S: panel (parts.slint:306, :307) |
| create.slint:521 | "Plate plan" | title | N: title |
| create.slint:522 | the plate plan's tokens | identifier | S: `create-plate-plan` (one block; Plex Mono, `body-min`, `text`; D24-E32 (14)) |
| create.slint:523 | "Kits" | title | N: title |
| create.slint:525 | the kit lines | table | S: `create-kits` (one block; Plex Mono, `body-min`, `text`; D24-E32 (14)) |
| create.slint:527 | the mk1 note | note | N: note (D24-E32 (11)) |
| create.slint:528 | "Closing checklist" | title | N: title |
| create.slint:530 | the checklist lines | table | S: `create-checklist` (one block; Plex Mono, `body-min`, `text`; D24-E32 (14)) |
| create.slint:580 | the rail's steps-6-to-9 reason | reason | N: reason (D24-E32 (8)) |
| create.slint:659 | the save dialog's refusal | refusal | S: `create-save-message` (amber notice, `body-min`) |
| create.slint:660 | the replace question | question | N: question (D24-E32 (16)) |
| create.slint:680 | the close question | question | N: question (D24-E32 (16)) |
| restore.slint:148 | "Card" | title | N: title |
| restore.slint:149 | the inputs' reason (step 2) | job line | N: job line (D24-E32 (9)) |
| restore.slint:158 | the card's refusals | refusal | S: `restore-card-refusals` (amber notice; one block per notice, D24-E32 (7)) |
| restore.slint:165 | the digest's refusal | refusal | S: `restore-digest-refusal` (amber notice, `body-min`) |
| restore.slint:171 | "Plates" | title | N: title |
| restore.slint:172 | the inputs' reason (step 3) | job line | N: job line (D24-E32 (9)) |
| restore.slint:183 | a plate's refusal | refusal | S: `restore-plate-refusal` (amber notice, `body-min`) |
| restore.slint:198 | "Seat checks" | title | N: title |
| restore.slint:199 | the inputs' reason (step 4) | job line | N: job line (D24-E32 (9)) |
| restore.slint:208 | a seat check's refusal | refusal | S: `restore-seat-refusal` (amber notice, `body-min`) |
| restore.slint:223 | "Check" | title | N: title |
| restore.slint:235 | Check's reason | reason | N: reason (D24-E32 (8)) |
| restore.slint:236 | step 5's Working text | job line | N: job line (D24-E32 (9)) |
| restore.slint:242 | step 5's state text | a step's state | S: `restore-s5-state` (Plex Sans, `body-size`, `text`) |
| restore.slint:248 | step 5's state text, amber | a step's state | S: `restore-s5-amber` (amber notice, `body-size`) |
| restore.slint:252 | step 5's lead | notice | S: `restore-s5-lead` (amber notice; one block per notice, D24-E32 (7)) |
| restore.slint:255 | "Set id" | field label | N: field label |
| restore.slint:256 | the set id | value | S: `restore-set-id` (Plex Mono, `body-min`, `text`) |
| restore.slint:260 | "Card digest" | field label | N: field label |
| restore.slint:261 | the card digest | value | S: `restore-digest` (Plex Mono, `body-min`, `text`) |
| restore.slint:263 | each call's panel | panel text | S: panel (parts.slint:306, :307) |
| restore.slint:266 | the interrupted run's panel | panel text | S: panel (parts.slint:306, :307) |
| restore.slint:267 | the interrupted run's text | notice | S: `restore-interrupted` (amber notice, `body-size`) |
| restore.slint:280 | Watch's reason | reason | N: reason (D24-E32 (8)) |
| restore.slint:292 | "Watch wallet" | title | N: title |
| restore.slint:293 | step 6's state name | state name or a step's state | N: state name (D24-E32 (13)) |
| restore.slint:300 | step 6's first line, amber | a step's state | S: `restore-s6-amber` (amber notice, `body-size`; R-4) |
| restore.slint:304 | step 6's other lines | a step's state | S: `restore-s6-lines` (one block; Plex Sans, `body-size`, `text`; R-4) |
| restore.slint:311 | step 6's elapsed-time lines | result line | N: redrawn from the clock (D24-E32 (12)) |
| restore.slint:326 | step 6's buttons' reasons | reason | N: reason (D24-E32 (8)) |
| balance.slint:110 | the first line in place of amounts, amber | job's text in place of its result | S: `lines-amber` (amber notice, `body-size`; R-4) |
| balance.slint:111 | the other lines in place of amounts | job's text in place of its result | S: `lines-body` (one block; Plex Sans, `body-size`, `text`; R-4) |
| balance.slint:113 | the elapsed-time lines | result line | N: redrawn from the clock (D24-E32 (12)) |
| balance.slint:135 | Refresh's reason | reason | N: reason (D24-E32 (8)) |
| balance.slint:141 | a member's label | identifier with amounts | S: `member-label` (Plex Sans, `body-size`, `text`; D24-E32 (15)) |
| balance.slint:145 | "Confirmed: <amount>" of a member | identifier with amounts | S: `member-amounts` (one block with :146, on one line, three spaces between; Plex Sans, `body-min`, `text-muted`; D24-E32 (15)) |
| balance.slint:146 | "Unconfirmed: <amount>" of a member | identifier with amounts | S: `member-amounts` (as balance.slint:145) |
| balance.slint:157 | "Balance" | title | N: title |
| balance.slint:158 | the offer note (Balance) | notice | S: `offer-note` (amber notice, `body-size`) |
| balance.slint:165 | `TextLines` on Balance | job's text in place of its result | S: as balance.slint:110, :111 |
| balance.slint:177 | "Confirmed" | field label | N: field label |
| balance.slint:178 | the confirmed amount | value | S: `balance-confirmed` (Plex Mono, `body-size`, `text`) |
| balance.slint:186 | "Unconfirmed" | field label | N: field label |
| balance.slint:187 | the unconfirmed amount | value | S: `balance-unconfirmed` (Plex Mono, `body-size`, `text`) |
| balance.slint:207 | the Core line | result line | S: `balance-core-line` (Plex Sans, `body-size`, `text`; D24-E32 (12)) |
| balance.slint:208 | the read line | result line | S: `balance-read-line` (Plex Sans, `body-min`, `text-muted`; D24-E32 (12)) |
| balance.slint:240 | "Receive" | title | N: title |
| balance.slint:241 | the offer note (Receive) | notice | S: `offer-note` (amber notice, `body-size`) |
| balance.slint:251 | `TextLines` on Receive | job's text in place of its result | S: as balance.slint:110, :111 |
| balance.slint:259 | the address | value | S: `receive-address` (Plex Mono, `body-size`, `text`) |
| balance.slint:274 | Receive's lead | notice | S: `receive-lead` (amber notice; one block per notice, D24-E32 (7)) |
| balance.slint:275 | Receive's panel | panel text | S: panel (parts.slint:306, :307) |
| balance.slint:276 | Receive's amber block | notice | S: `receive-amber` (amber notice, `body-size`; one block per notice, D24-E32 (7)) |
| balance.slint:277 | "Shown until a payment to it arrives. …" | note | N: note (D24-E32 (11)) |
| send.slint:117 | "From" | field label | N: field label |
| send.slint:118 | "No member has confirmed funds yet." | waiting text | N: waiting text (D24-E32 (18)) |
| send.slint:128 | a From member's reason | reason | N: reason (D24-E32 (8)) |
| send.slint:136 | Pay to's refusal | refusal | S: `send-pay-to-refusal` (amber notice, `body-min`) |
| send.slint:137 | "This address belongs to this setup." | notice | S: `send-ismine` (amber notice, `body-min`) |
| send.slint:144 | Amount's refusal | refusal | S: `send-amount-refusal` (amber notice, `body-min`) |
| send.slint:157 | Fee rate's refusal | refusal | S: `send-fee-refusal` (amber notice, `body-min`) |
| send.slint:168 | Build's reason | reason | N: reason (D24-E32 (8)) |
| send.slint:169 | "Building…" | job line | N: job line (D24-E32 (9)) |
| send.slint:170 | the Build's result lines | job's text in place of its result | S: `send-result` (amber notice, `body-size`; one block per notice, D24-E32 (7)) |
| send.slint:171 | the Build's lead | notice | S: `send-lead` (amber notice; one block per notice, D24-E32 (7)) |
| send.slint:172 | the Build's panel | panel text | S: panel (parts.slint:306, :307) |
| send.slint:176 | the Review | value | S: `send-review` (as today) |
| send.slint:184 | the saved lines | result line | S: `send-saved` (one block; Plex Sans, `body-size`, `text`; D24-E32 (12)) |
| send.slint:195 | "Send" | title | N: title |
| send.slint:196 | the offer note (Send) | notice | S: `offer-note` (amber notice, `body-size`) |
| send.slint:200 | the first line in place of the fields, amber | job's text in place of its result | S: `lines-amber` (amber notice, `body-size`; R-4) |
| send.slint:201 | the other lines in place of the fields | job's text in place of its result | S: `lines-body` (one block; Plex Sans, `body-size`, `text`; R-4) |
| send.slint:203 | the elapsed-time lines | result line | N: redrawn from the clock (D24-E32 (12)) |
| send.slint:225 | the save dialog's refusal | refusal | S: `send-save-message` (amber notice, `body-min`) |
| send.slint:226 | the replace question | question | N: question (D24-E32 (16)) |

New texts this PR adds (not in the tree at 48d9f8b, so not checked by line): the
"Network: signet" line (S: `node-network`, a note's look, D24-E32 (19)), the first-run
line (S: `node-first-run`, body text, no icon, D24-E32 (19)),
each remembered path (S: `node-remembered-path`, Plex Mono, breaking anywhere, as the
spec says), the list's heading "Cookie files that worked before:" (N: not in the
spec's exact list; `node-remembered-heading`, a field label's look, D24-E32 (19)), the
Connected line (S: `node-connected`, look D24-E32 (4)), the
buttons "Show details" / "Hide details", "Use this file", "Forget", "Continue to
<place>" (N: button texts).

## Gates (every step close, and every fold)

From the repo root, inside `nix develop .#`, captured once to a file and grepped:
`cargo nextest run --locked --workspace --all-targets --no-fail-fast`; `cargo test
--locked --workspace --doc`; `cargo fmt --all --check`; `cargo clippy --locked
--workspace --all-targets -- -D warnings`; the same clippy with `--target
x86_64-pc-windows-gnu`; `bash scripts/deny.sh --self-test`; `bash
scripts/codec-check.sh`; `bash scripts/check-unwrap-deny.sh`; `bash
ci/code-docs-check.sh`; `bash ci/run-decision-test.sh`; the step's filter line with
its row count quoted in the GREEN commit; at S5a, S5b and S6 also `nix develop
.#xvfb -c scripts/xvfb-tests.sh`; at S6 `scripts/regtest.sh <core-31.1-bin>` and
`<core-26.0-bin>`. The Windows job (`cargo nextest … --target
x86_64-pc-windows-gnu` on the Windows VM) runs in CI on the draft PR; it must be green
before the PR leaves draft. A red gate is a blocking finding.

## Implementer protocol

- Read `coordinator/RULES.md`, the spec errata D24-E13 to D24-E17, D24-E30 and
  D24-E32, and this plan. Work in one worktree, never under `/tmp`; target dirs off `/tmp`.
- Steps in order: S1, S2, S3, S4a, S4b, S4c, S5a, S5b, S6. RED then GREEN; the RED
  commit's rows fail for the reason their Catches cell gives (quote one failure line
  per row in the RED commit message), except a step's listed guard rows (S5a), which
  may pass at RED; the RED message names them, and their Build mutants at GREEN are
  what show each can fail.
- STOP and report (to `design/agent-reports/walk2-pr1-stop-<n>.md`, then wait) on:
  an open point not ruled when its step starts; any point the spec leaves open that is
  not listed; an existing test outside "Existing tests it contradicts" that fails; a
  build mutant that does not fail its row; a measured layout value, or a Slint
  behaviour a row states (selection, drag, wheel, focus), that differs from the row's
  (the plan's derivation is then wrong).
- Never loosen a test to make it pass; never change spec text; Minors and Nits found
  go to FOLLOWUPS (`deferred-minor`, owning phase).
- Report at the end: `design/agent-reports/walk2-pr1-build.md` (per step: commits,
  filter counts, build mutants' failure lines, gate output), committed on its own.

## The plan's own gate

`scripts/plan-gate-walk2-pr1.sh` (from the repo root) runs `python3
scripts/plan-walk2-pr1-check.py check` (coverage, build impact, PROVISIONAL items,
existing tests, the inventory, row names, mutants, screen mutants (every RED row
of a step with a "Build mutants" list is named in it, review r1 I-7), the mutant
witnesses (`design/PLAN_walk2_pr1-witnesses.tsv`: every named mutant has a line whose
state is quoted from its row's Expected, review r2), quoted texts,
and D24-E32: its items (1) to (20) in the spec, every item the plan cites and the open points' items;
its header lists each), `bash ci/code-docs-check.sh`, `bash
ci/run-decision-test.sh`, every step's filter line through `cargo nextest list` (it
must parse, and match exactly the rows the plan marks "rewritten" that exist in the
tree today), and its red proofs: the checker on seventeen broken copies of the plan, the
coverage map and the witness map (eight of them the r2 fold's: I-1, I-2, I-3 and the
sweep's elapsed-time state each reverted, a Catches item and a Build mutant left
unwitnessed, I-4's rows dropped from S5b's filter, a G11 row dropped from "Existing
tests"), each exiting 1 with the failure it must name, and a broken filter
expression, which nextest must refuse. The coverage map is `design/PLAN_walk2_pr1-coverage.tsv`
(file, section, spec quote, row or owner tag). What it does not cover is printed as
its last line: whether a row's Expected is what the spec means beyond the quoted
texts; whether a witness line's state truly shows its mutant's element; layout values (only the build measures them); whether a screen row can fail
(the build mutants at GREEN show that); the Windows and xvfb jobs.
