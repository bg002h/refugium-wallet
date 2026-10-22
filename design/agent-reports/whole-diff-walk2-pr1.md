r1: 0C/0I/2M/2N

# Whole-diff adversarial review r1: walk-2 PR 1 (refugium-wallet PR #50)

Reviewer: Opus, medium effort, independent of the builder. Brief:
`coordinator/briefs/walk2-pr1-whole-diff.md`.

| | |
|---|---|
| Diff | `git diff 586d934...a730203` (57 files), code head 686f988 |
| Worktree | `/scratch/code/shibboleth/rw-build-walk2-pr1-r1` (detached at a730203) |
| Spec | D24-E13 to D24-E17, D24-E30, D24-E32 (1) to (20) |
| Plan | `design/PLAN_walk2_pr1.md` |
| Findings | W-1, W-2, W-3, W-33, W-34, W-42 |

## The one question

**Does the build do what the spec and plan say, with no wrong result for the
holder, and can each test fail on the wrong code it names?**

Yes. I found no wrong result for the holder, no unmet guarantee, and no test
that cannot fail on the mutant it names. There are two Minors and two Nits.

## What I checked, and how

### Settled, not re-run

The gate on 686f988 (nextest 597/597, CI 39771566151 with Windows, xvfb 9/9,
regtest), the two STOP rulings and the PROVISIONAL taste items were taken as
given.

### Machine-checked here

The spec's U1 and U1a texts and the build's constants were compared by script.
Each was extracted from the spec's reasons table and from `reply.rs`:
`U1_TEXT`, `U1A_HEAD` (with `<error>` mapped to the spec's placeholder),
`U1A_FOLDER`, `U1A_PERMISSION` and `U1A_OTHER`. All five match byte for byte.
`FIRST_RUN_LINE` matches the spec.

Slint 1.18.1 source was read for the restore claim. In `items/text.rs`:

- L944-968 is the middle-button path.
- L1943-1987 is `insert`, which calls `edited` after every paste.
- L1033-1120 is the key path. With `read-only` set, paste, cut, undo, redo,
  delete and typed text are each refused.
- L1778 refuses IME input.

So `edited` is the only way a read-only input's text can change, and all three
block components restore on it.

### The hunt areas

**Cookie default and the remembered list.** No wrong file is chosen.

- `default_cookie_file_remembered` follows the Cookie file row's order exactly:
  1. the first remembered path that exists;
  2. the first system path that exists (Windows: `%APPDATA%`, then
     `%LOCALAPPDATA%`, the same order as `default_cookie_file`);
  3. `remembered[0]`;
  4. the old rule, unchanged.
- `node_screen::start` snapshots the current list before `begin`, so every
  Connect re-resolves the default against the latest list. The field is
  re-resolved only while not edited.
- `set_cookie_paths` runs in `child.rs` for a real node only, before
  `start_up_connect`, with `config_dir`, the scan record's folder.
- `finish_connect` remembers `ticket.values.cookie_file`. That is the
  Connect's own path, not the field read at the end.
- Every Synced saves. A failed save says nothing but writes one `diag!` line.
- `parse` and `render` follow D24-E32 (3): `str::lines`, `\r` lines skipped,
  blank lines and repeats skipped, non-UTF-8 gives no path, and every line ends
  in `\n`.
- Windows:
  - `Path` equality treats `/` and `\` alike.
  - `fs::rename` replaces the existing file there.
  - Every Unix-only case in the tests is `cfg`-gated.

**C-1, middle-click restore.** Every read-only `TextInput` under `ui/` is in
`SelectableText`, `SelectableNotice` or `PanelLines`. The one exception is
`PanelRow`'s band, which is `enabled: false`, and Slint ignores mouse input on a
disabled input (`text.rs` L905). `selection_paste.rs` asserts this over every
`.slint` file. Each of the three components has both the `edited` restore and
the `changed text` restore. The status bar's `bar-state` and the dialogs' notices
use the same components. Editable `GuardedField`s are fields the holder types
in, which §5.5 leaves alone.

**Tab order, wheel and drag on scrolling pages.** Each block is one stop.
Focusing a block feeds `PanelFocus` from the input itself. The status bar's
block and the two save dialogs' blocks are `in-page: false`. No page sets
`mouse-drag-pan-enabled`. The TextInput does not take the wheel. Nothing here
makes W-38's class worse: Slint updates its modifier state in
`WindowInner::process_key_input` (`window.rs` L1268-1273) before choosing a
focus target, so which element holds the focus cannot affect W-38.

**Continue to <place>.** It lands in the right place in every case I traced:

- `navigate(Route::Node)` records the place only when the route was not already
  `Node`. That is D24-E32 (1), and every entry to the Node screen goes through
  `navigate`.
- `continue_to` maps exactly the spec's six labels, and any other route gives
  the start screen.
- `continue_pressed`:
  - navigates, then calls only Balance's, Receive's or Send's opener;
  - calls nothing for Create, Restore or the start screen (R-6).
- `pending_on_node` is true only for a Connect started while the route is
  `Node`.
- The focus serial changes only when the route is still `Node` at the reply.
  That is D24-E32 (2).
- `ContinueButton` keeps `continue-focused`, so a button made after the serial
  changed takes the focus once. A Node screen opened again later does not take
  it again.

**The builder's own decisions.**

- **The early deletion of `walk1_i1_one_stop_per_panel`.** At head,
  `round_screens_selectable_blocks` is strictly stronger: on every tour screen
  it checks the exact set of read-only inputs, and that Tab reaches each one
  once.
- **`NodeBridge.continue-focused`.** Sound, as above.
- **The joined-text properties.** Each is set next to its list model, from the
  same source, at every place the list is set. I checked all nine by grep.
- **No base element.** It changes no behaviour. The look tokens are read by
  `round_blocks_keep_their_look`, and `ActionNotice`'s look (amber, warning
  icon at x 0 / y 2, text from x 20, the window's default Plex Sans) is what
  `SelectableNotice` defaults to.

**Advice lens.** I followed U1, U1a's three endings, the first-run line, the
Connected line, the Continue labels, "Use this file" and "Forget" in each case
they reach:

- On the Node form and Restore step 1, every action they name is on screen.
- Elsewhere, the status bar's U1 text and U1a's folder and other endings say
  "press Connect" or "on the Node screen". The holder has Retry there, and the
  Node screen's opener on the screens that have one.

That wording is spec text (P-1, ratified), not a build defect, and no wrong
result follows.

**Run what you print.** No new on-screen text is a command.

## Critical

None.

## Important

None.

## Minor

- **M-1** [build, S2 `remembered.rs` `FileStore::save`]: the `.tmp` name is
  fixed. If two Refugium processes both save, one can rename the other's
  half-written `cookie-paths.tmp`. The file then holds a cut or mixed path,
  which is more than §4.2.1's "can only lose a remembered path". It fails
  closed: a cut path does not exist, or is a folder and gives U1a's folder
  ending. Conditions: (1) two Refugium processes open; (2) both reach Synced
  within the same few milliseconds. Fix if wanted: a per-process tmp name
  (pid suffix).
- **M-2** [build, S4c/S5b]: blocks inside `for` loops are re-made whenever their
  `[string]` model is set again. This covers:
  - the remembered rows, on every `NodeBridge` refresh;
  - the leads and amber notices that `create_round`, `restore_round` and
    `balance_round` set through `strings()` on each refresh (the panels are
    cached; these are not).

  A redraw can therefore drop a focused or selected block's focus and
  selection. No value changes. This is plan r1's ungraded design concern, now
  live because these are Tab stops. Conditions: (1) the holder is focused on,
  or selecting in, a looped notice; (2) a refresh fires then (a node change, a
  tick or edit on the same screen, or the redraw while a job runs).

## Nit

- **N-1** [build, `remembered::parse`]: a `cookie-paths` saved with a UTF-8 BOM
  fails the first-line test and holds no path. The next write replaces it, so
  it fails closed.
- **N-2** [build, `remember`]: a relative Cookie file path that gave Synced is
  remembered as typed. At the next launch it is resolved against that process's
  working folder.

## Design concern (ungraded)

D24-E17's order puts the newest remembered path that exists before the system
path that exists. A cookie left behind at a remembered datadir by a Core that
did not shut down cleanly is chosen over a live node at the default path. That
gives U5, and every Retry re-resolves the same stale file. The live system path
is not offered as a row, because it was never remembered. This is spec-level
(the order is decided), and the holder's way out is to edit the field.
