# Spec author report: signet walk 2, PR 1 (Node, selectable text)

- Branch `spec/walk2-fix`, off origin/main bb763198 (worktree head af6e036, the
  spec-level brief). Brief: coordinator `briefs/walk2-pr1-spec.md`; spec-level brief
  `design/agent-reports/walk2-fix-spec-brief.md` ("the brief" below).
- Scope: W-1, W-2, W-3, W-33, W-34, W-42; errata D24-E13 to D24-E17 and D24-E30. W-38
  is not in this PR (Brian 2026-10-21). No code.
- Files: `design/SPEC_ui_refugium_wallet.md`, `design/SPEC_framework_slint.md` (§3
  row "§5.5 keyboard operation"), `design/FOLLOWUPS.md`.
- Spec commit: a648ac7 (message `spec: walk-2 PR 1 errata D24-E13..E17, E30`).

## What each erratum writes

| Erratum | W | Where | What |
|---|---|---|---|
| D24-E13 | W-2, W-33 | §4.2.1 new "Layout"; the signet challenge's paragraph | One centred column, 720 px or the given width when less, set (never from content); every text wraps, long words break anywhere; the full top-to-bottom order; "Network: signet"; the challenge under a "Show details" button defined for this form (expandable, closed at start, kept for the session, no call). |
| D24-E14 | W-33 | §4.2.1 "Node not reachable", the status bar's sentences in "States 6, 7 and 9 …"; §12.1 row E18 | While the Node screen is open the status bar shows the state's name only; elsewhere every Retry state shows its text and Retry there (Brian's ruling B on the D23-8 fold STOP 1, now written as spec text). |
| D24-E15 | W-1 | §4.2.1 checks row 1, "Node not reachable", reasons table, a "Why U1 and U1a" paragraph, row R12 | U1 = `NotFound`, U1a = any other read error; each gives its whole state text with its own actions. |
| D24-E16 | W-3 | §4.2.1 new "Connected" | The Connected line with a check-mark icon in `ice`; "Continue to <place>" (Node screen only, not Restore step 1), the place being the screen shown when the Node screen opened; focus to it after a Synced Connect started on the Node screen; Connect drawn secondary while Synced. |
| D24-E17 | W-34 | §4.2.1 first paragraph, Cookie file row, new "Remembered cookie files" and "The first-run line", "Where this differs from plan A1"; §10.3 "This round"; §12.1 first paragraph | `cookie-paths` in the config folder, most recent first, written on every Synced Connect (tmp + rename, no lock), read once at start; the default's new order; the list with "Use this file" and "Forget"; the first-run line. |
| D24-E30 | W-42 | §5.5 new "Selectable text"; framework §3 row "§5.5 keyboard operation" | Values, state texts and notices, refusals and mr's panel text are selectable, one read-only text input (one Tab stop) per block; titles, labels, hints and buttons are not; secret fields and displays never; a focused block stays in view; Tab and the wheel unchanged over a block. |

Also: the header's "D24-E1 to D24-E12 are its only changes" now names D24-E1 to D24-E17
and D24-E30, with D24-E18 to D24-E29 and D24-E31 reserved for the later walk-2 PRs; a
header entry per erratum with its Why; the numbered "Build impact (walk-2 PR 1)" list (7
items). W-12 (its overflow part) and W-32 are recorded in the header as closed on
bb763198, with no erratum (findings.md: "letters don't run off the side anymore",
"Scrolling to bottom now works!").

## Fixes to the brief's E13 to E17 and E30 text (job step 4)

1. **U1 said "start it with `-signet`"**: the `bitcoin-qt` app writes no cookie
   without `-server` (`src/bitcoind.cpp` L184 soft-sets `-server` for bitcoind only;
   `src/init.cpp` L1558 starts the RPC server, which writes the cookie, only under
   `-server`; `src/qt` sets nothing: `git grep '"-server"' v31.1 -- src/qt` and v26.0
   are empty). Now "`-signet` and `-server`", as U2 already says.
2. **U1 for a Core running mainnet only** (the brief's advice-lens case (e)): "If
   Bitcoin Core is not running, start it" sends such a holder to the other branch ("it
   keeps its files in another folder"), where no `signet/.cookie` exists. Now "not
   running on signet" / "running on signet".
3. **U1a always said "Run Refugium as the user that runs Bitcoin Core"**: wrong advice
   when Cookie file names a folder (a holder who puts the `-datadir` folder itself in
   the field gets `Is a directory (os error 21)`, run below) and for any other error.
   Now three endings: folder (told by the path, since Windows can fail a folder open as
   access denied), `PermissionDenied`, anything else.
4. **E14 covered Node not reachable only**, but the build shows the text and Retry on
   the status bar in every Retry state (`ui/shell.slint` `Footer`,
   `if root.round && NodeBridge.show-retry`; ruling B, FOLLOWUPS
   `gui-d23-8-fold-stop-1-spec-text`, open). Hiding only Node not reachable's text on
   the Node screen would leave W-33's repeat for every other Retry state. E14 now
   covers every Retry state and writes that FOLLOWUP's owed spec text (closed). §12.1
   row E18 also said "on the Node screen and on the status bar"; aligned.
5. **E15 left two "reason U1" references**: checks row 1 and row R12 now say "U1 or
   U1a". (Journey row "after 6", Core stopped, stays U1: the cookie is removed, so
   `NotFound`.)
6. **E17 missed two "stores nothing" sentences**: §12.1's first paragraph ("stores
   nothing but the scan record") and §4.2.1 "Where this differs from plan A1" ("this
   round stores nothing"); both amended.
7. **E17's first-run line**: the brief's spec text said "its state is Node not
   reachable", its §3 decision 5 said U1 only; the line says the cookie file was not
   found, which only U1 means. Now U1. "Used neither a typed nor a remembered path" is
   now "no cookie file was remembered when Refugium started" (nothing is typed before
   the start-up try), and it goes when the next Connect starts (the brief did not say).
8. **E17 left open** when the file is read, what the list is after a failed write, and
   whether the folder is created: now read once at start before the start-up try; the
   in-memory list stands for the session; the config folder is created when missing
   (the brief's §3 decision 6). The start-up try's Synced Connect remembers too.
9. **E16's "(opened from the start screen, or by the start-up try)" → start screen**:
   the start-up try opens the Node screen from whatever route is current when it ends
   (`crates/mr-gui/src/node_screen.rs` `connect_ended`, `navigate(Route::Node)` on the
   current view), e.g. Create or Restore if the holder opened them first. Now the place
   is the screen shown when the Node screen opened, whatever opened it. "It makes no
   call" is now "makes no call itself; the screen it opens does what opening it does"
   (§12.2: opening Balance or Receive reads).
10. **E13's width rule** ("the page's width less 32 px on each side") does not fit
    Restore step 1, which embeds the same `NodeForm` (`ui/round/restore.slint` L431).
    Now "centred in the width it is given": the window less 32 px a side on the Node
    screen (as `NodeScreen`'s padding is today), the step's width on Restore. The
    brief's test 5 (720 at 1890, 536 at 600) holds.
11. **E13 cited "§5.2 page title"**, which is D24-E19 (PR 2): dropped; the title stays
    "Node". "Show details" is D24-E20 (PR 3): E13 defines the Node form's own button,
    in E20's terms (button, expandable, "Hide details" when open, no call), so PR 3 can
    generalise it without a change.
12. **E30 said "every summary block … is selectable" as one read-only text input**,
    while the brief's §3 decision 25 lays summaries out as rows with a "Copy" button.
    Summaries are PRs 2 and 3's: E30 now says a row-laid summary says itself how it is
    copied, and P-18's "Copy" half is left to them.
13. **E30 did not exclude secrets**: §5.5's existing exception (secret fields and
    displays, §10.1) now holds for selection too. W-42's condition "no harm to the wheel"
    is written as a rule ("the mouse wheel over a block scrolls the page").
14. **The framework row** gains its Slint 1.18.1 line citations (re-read:
    `items/text.rs` L1225-1247 FocusIn on an enabled `TextInput`, L1077-1084 control
    characters ignored, L1089-1096 select-all and copy with no read-only guard;
    `items/input_items.rs` L564, L784 `focus_on_tab_navigation` on `FocusScope` only).

## Where an erratum leans on later errata (job step 2)

- D24-E13: the page-title type role (D24-E19) is not written; the title keeps today's
  style. "Show details" is defined for the Node form only (D24-E20 generalises it).
  `ShownValue`'s Plex Sans for "Sign in with" (the brief's §3 decision 1, a D24-E19
  type role) is not written.
- D24-E16: the brief's "done icon" (D24-E27's vocabulary) is written as "a check-mark
  icon in `ice`".
- D24-E30: "summary block" and P-18's "Copy" buttons (D24-E20 to D24-E28) are left out.
- D24-E14, E15, E17: lean on nothing outside PR 1.

## PROVISIONAL owed-to-brian: 6

P-1 (U1/U1a texts), P-2 (Connected line, Continue labels), P-3 (list, "Use this file",
"Forget"), P-4 ("Network: signet", challenge under "Show details"), P-5 (first-run
line), P-18 (selectable scope; its "Copy" half is PRs 2 and 3's). Each is marked in the
spec text and listed with its recommendation, alternative and switch in FOLLOWUPS
`walk2-fix-provisional` (status owed-to-brian per item). Build impact: FOLLOWUPS
`walk2-pr1-build-impact`, items 1 to 7, status owed-to-build.

## Rulings and the spec

- Brian 2026-10-21, three PRs in series, W-38 last and separate: no spec text affected
  (D24-E31 is reserved, unwritten).
- Brian 2026-10-21, "We should remember all previously successful cookie paths":
  D24-E17 (no contradiction; it adds the second stored file, so MD23-5's "stores
  nothing" is amended in §4.2.1, §10.3 and §12.1).
- Brian 2026-10-21, "text on screen must be selectable for copy and paste": D24-E30.
- Brian 2026-10-21, ruling B (D23-8 fold STOP 1): contradicted §4.2.1's silence and
  "The status bar shows the node state's name"; written by D24-E14.
- All 42 findings Important: not regraded.

## Machine checks run

- Cite check (`python3 design/agent-reports/ui-spec-create-restore-cite-check.py`,
  exit 0): `mr citations: 53, misses: 0`; `rpc misses: 0`.
- The test that reads the spec (`cargo nextest run --locked -p refugium-view -E
  'binary(wizard_texts)'`, exit 0): `9 tests run: 9 passed, 0 skipped`.
- CI's policy-job doc checks: `bash ci/code-docs-check.sh` exit 0 (`code-docs check:
  ok (195 code files, 300 docs files, 11 listed as code)`); `bash
  ci/run-decision-test.sh` exit 0 (`run-decision tests: 65 passed, 0 failed`).
- Full workspace suite (CI linux job's `cargo nextest run --locked --workspace
  --all-targets --no-fail-fast`, exit 0): `552 tests run: 552 passed (1 slow), 9 skipped`.
- `GATE_PARTS=static bash scripts/plan-gate-d23.sh` (not run by CI; the frozen D23
  plan's gate): exit 1 both on the base (stash) and with the edits, `16 passed, 7
  failed`, the same verdict lines. The one new detail line is the mutant check's
  `FAIL TEXT not in the spec: '. Bitcoin Core writes it when it starts with
  `-signet` …'`: the frozen plan quotes draft 24's U1 text, which D24-E15 replaces (as
  D24-E9 already stranded its Check line, also listed there).
- Core v31.1 citations in the new text, each line printed from `git show v31.1:<file>`
  in `/scratch/code/bitcoin`: `src/rpc/request.cpp` L83 `COOKIEAUTH_FILE = ".cookie"`
  to L96; `src/common/config.cpp` L226 `AbsPathForConfigVal` to L232 (`net_specific`
  defaults to true, `src/common/args.h` L42); `src/chainparamsbase.cpp` L50
  `("signet", 38332)`; `src/httprpc.cpp` L245 `-rpcpassword` empty → cookie, to L269
  `Using rpcuser/rpcpassword authentication.`; `src/bitcoind.cpp` L184
  `SoftSetBoolArg("-server", true)`; `src/init.cpp` L1558 `if
  (args.GetBoolArg("-server", false))`.
- Cookie path resolved on this machine: `/scratch/bitcoin-signet/signet/.cookie`
  exists (`-rw------- bcg`), its `debug.log` says `Using data directory
  /scratch/bitcoin-signet/signet` and `Using random cookie authentication.`;
  `~/.bitcoin/signet/.cookie` does not exist (the walk's W-1/W-34 state). So
  `-datadir=X -signet` → `X/signet/.cookie`, as U1 says.
- Read errors as U1/U1a classify them (a scratch `rustc` program, Linux,
  `std::fs::read_to_string`): missing file `NotFound`, `No such file or directory (os
  error 2)`; a folder `IsADirectory`, `Is a directory (os error 21)`; a mode-000 file
  `PermissionDenied`, `Permission denied (os error 13)`; an empty path `NotFound`.
- No gate script is committed: the new text has no printed command or code block to
  extract; every check above is one command, listed here to re-run.

## Not covered

- Windows: a folder in Cookie file failing as access denied is from std's Windows
  behaviour, not run (no Windows host); the spec tells a folder apart by the path, so
  either error kind gives the folder ending.
- Layout, focus and selection behaviour are not run (no build in this PR); the Slint
  facts are the brief's machine-checked ones, with the lines above re-read.
- A remembered cookie file is stored without its port (Brian's words name paths only):
  a cookie from a node on a non-default port tried at the default port fails closed (U2
  or U5, whose texts say to correct the port or name the cookie file).
- A cleared Cookie file field reads as `NotFound` and shows U1 with an empty path
  (FOLLOWUPS `gui-d23-2-whole-diff-deferred-minors` N-2, unchanged).

## STOPs

None.
