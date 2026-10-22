r2: 0C/2I/4M/3N

# Review r2: signet walk 2, PR 1 spec (refugium-wallet PR #48, head 9272f1f)

- Reviewer: independent, Opus, medium effort. Read-only on the artifact.
- Artifact: `git diff bb76319..9272f1f -- design/SPEC_ui_refugium_wallet.md
  design/SPEC_framework_slint.md design/FOLLOWUPS.md` (errata D24-E13..E17, E30),
  reviewed whole, with extra care on the r1 fold `git diff eed654b..dd78eae`. Checked
  against the code at bb763198 (this worktree's code is bb763198's; only `design/`
  differs), Slint 1.18.1 in the cargo registry, and Bitcoin Core v31.1
  (`/scratch/code/bitcoin`, `git show v31.1:<file>`).
- Fold accounting: the r1 fold is dd78eae, authored by Opus at high effort. Each
  finding is tagged **[fold]** (from dd78eae) or **[pre-existing]** (from the author
  commit a648ac7, which the r1 review did not raise). Of this round's 2 I / 4 M / 3 N:
  from dd78eae, 1 I (I-2), 1 M (M-1) and 1 N (N-2); the rest, 1 I, 3 M and 2 N, are
  pre-existing in a648ac7.
- Not re-run (settled): cite check, wizard_texts, code-docs, run-decision, full
  suite, Core cookie citations, the RED D23 plan gate. I re-read every Slint 1.18.1
  line the fold cites; all hold (`items/text.rs` L954-968, L1077-1084, L1089-1096,
  L1225-1247, `insert` L1943-1987 ending in `edited`; `items/flickable.rs` L382-386,
  L710-714, L739-750, L797-816; `builtin_elements.rs` L1505; `testing_backend.rs`
  L238-250). `TextInput` has no wheel handling (no `Wheel` in `items/text.rs`), so
  the wheel over a block reaches the page, as §5.5 says. `TextWrap::WordWrap` breaks
  a very long word anywhere (`i-slint-common` `enums.rs` L60-61), as Layout needs.

## The one question

Nearly. r1's C-1 and I-1 to I-3 are closed in the text. Two points still need work.
U1's advice is wrong for the Bitcoin Core app (`bitcoin-qt`) started without
`-server` (I-1). The middle-click test row checks one block component, but the
I-3 fold's look rule makes the build write several (I-2). The rest builds without a
decision: U1/U1a, the default's order, `cookie-paths`, Connected/Continue, Layout,
Show details, the status bar on the Node screen and Restore step 1, and P-18b.

## r1 C/I closure

| r1 | Closed? | Where |
|---|---|---|
| C-1 middle-click paste | yes (text); its test covers one component, I-2 | §5.5 "A block always shows its value …"; framework §3 row; build impact item 8 and its FOLLOWUPS line |
| I-1 drag vs select | yes | §5.5 "Mouse selection on a page that scrolls"; framework row; item 7 rows; P-18b |
| I-2 Restore step 1 status bar | yes, at every place: §4.2.1 "Node not reachable", the status-bar paragraph, §12.1 row E18, header D24-E14, item 3, its FOLLOWUPS line, `gui-d23-8-fold-stop-1-spec-text` | checked against `restore.slint` L427-431 (NodeForm at step 1) and `shell.slint` (Restore's Footer `round: true`) |
| I-3 borderline texts, look | yes | §5.5 Node form list, status-bar block, stop-to-Brian rule, look rule; item 7 table |

## Important

### I-1 [pre-existing, a648ac7] U1's text gives a false cause to a holder who runs the Bitcoin Core app on signet without `-server`

**Where.** §4.2.1 reasons table, row U1 (the whole state text); FOLLOWUPS
`walk2-fix-provisional` P-1.

**Fact.** At v31.1, `-server` defaults to true only in `bitcoind`
(`src/bitcoind.cpp` L183-184, "-server defaults to true for bitcoind but not for the
GUI"). Without it, `AppInitServers` is not run (`src/init.cpp` L1558-1560), so there
is no RPC server and no cookie file. The app has an "Enable RPC server" option
(`src/qt/forms/optionsdialog.ui` L190-195, setting `server`, `src/qt/optionsmodel.cpp`
L45). The spec's own "Why U1 and U1a" says this ("only with `-server`, which
`bitcoind` sets by itself and the `bitcoin-qt` app does not").

**Failure scenario (advice lens).** The holder runs the Bitcoin Core app with
`-signet` (or `signet=1`) and the default data directory, as a GUI user typically
does. Check 1 finds no `~/.bitcoin/signet/.cookie`, so the state is U1. The text's
first branch, "If Bitcoin Core is not running on signet, …", does not apply: Core is
running on signet. The second branch says "If it is running on signet, it keeps its
files in another folder", which is false. The holder looks for `signet/.cookie` in
the default folder and finds no such file, and no step of the text helps. This is
W-1's class of defect: the text names one cause when another holds, and its action
cannot succeed. It fails closed, but the likelihood test does not make it Minor:
the path needs only one condition (the app without `-server`), and that is the
app's default.

**Fix text.** Replace U1's whole state text with:

> "Refugium cannot reach Bitcoin Core: there is no cookie file at <path>. If Bitcoin
> Core is not running on signet, start it with `-signet` and `-server`, then press
> Retry. If it is running on signet but was started without `-server` (the Bitcoin
> Core app needs `-server`, `server=1` in its `bitcoin.conf`, or its option "Enable
> RPC server"), restart it with that, then press Retry. If it is running on signet
> with `-server`, it keeps its files in another folder: on the Node screen, put in
> Cookie file the file `signet/.cookie` inside the folder it was started with (its
> `-datadir`), or the file its `-rpccookiefile` names, then press Connect. A Bitcoin
> Core started with `-rpcpassword` writes no cookie file, and Refugium signs in with
> the cookie file only in this version."

In "Why U1 and U1a", after "(`src/bitcoind.cpp` L184, `src/init.cpp` L1558)", add:
"; the app's option "Enable RPC server" sets `server` (`src/qt/forms/optionsdialog.ui`
at v31.1 L190-195, `src/qt/optionsmodel.cpp` L45)". In FOLLOWUPS P-1, replace "(no
cookie file: start Core with `-signet` and `-server`, or put …" with "(no cookie
file: start Core with `-signet` and `-server`; or, when it runs on signet without
`-server`, restart it with `-server`; or put …". Build impact item 4 is unchanged
(it already takes U1's whole text).

### I-2 [fold, dd78eae] The middle-click test row checks one block, but the build will have several block components, and an untested one shows a wrong value

**Where.** Header build impact item 8 and its FOLLOWUPS `walk2-pr1-build-impact`
line 8 (test row `selectable_text_middle_click_keeps_value`); §5.5 look rule ("A
block keeps the font, size, colour and icon the text has today").

**Fact.** Item 8 binds every block ("every selectable block, `SelectableText` and
`PanelLines` included"). Its one test row middle-clicks "a block showing
`bc1qREALADDRESS`". The look rule, added by the same fold (I-3), means today's
`SelectableText` (Plex Mono, `text` colour, `parts.slint` L179-206) cannot carry every
block. An amber notice keeps its icon and body font (`ActionNotice`), and a
body-font value stays body font. So the build gains at least one more component
holding a read-only `TextInput`. A Sonnet implementer who adds the restore to
`SelectableText` and tests it there passes the row. A notice component that lacks the
restore still shows a pasted value after a middle-click on Linux, and then stops
following its value (the r1 probe: `bc1qREAEVILLADDRESS` through a value change).
That is C-1's wrong result, with a test reporting PASS.

**Fix text.** Replace the test-row sentence in item 8 (header and FOLLOWUPS line 8)
with:

> Test row `selectable_text_middle_click_keeps_value`: the testing backend ignores
> the selection clipboard (`i-slint-backend-testing` `testing_backend.rs` L238-250),
> so the test installs its own platform, whose selection clipboard holds `EVIL`, in
> its own binary. It runs once for each component in `ui/` that holds a selectable
> block's read-only `TextInput` (`SelectableText`, `PanelLines`, and each component
> the look rule adds, such as the amber notice). For each one, it middle-clicks an
> instance showing `bc1qREALADDRESS` and expects `bc1qREALADDRESS`. It then sets the
> value to `bc1qNEWVALUE` and expects `bc1qNEWVALUE`. The test lists those
> components by name. A second assertion fails when a `.slint` file under `ui/round/`
> or `ui/shell.slint` holds a `read-only: true` `TextInput` outside the listed
> components, other than `PanelRow`'s disabled band.

## Minor (one line each; to FOLLOWUPS, deferred-minor)

- M-1 [fold, dd78eae] The status bar's state text is now a block (I-3 fold). If it reuses `SelectableText`, focusing it sets `PanelFocus`, and `RoundPage`'s handler (`parts.slint` L156-171) reads the footer, which lies below the page, as "below the view" and scrolls the page down. §5.5's "the page scrolls to keep a focused block in view" does not say that a block outside the page moves nothing. It fails closed (the view moves, and no text is wrong). Conditions: Tab reaches the status bar on a round page that scrolls, and the implementer reuses the panel's focus hook. Fix: "The status bar's block is outside the page: focusing it does not scroll the page."
- M-2 [pre-existing, a648ac7] E17's default (the most recent remembered cookie file that exists) can pick a stale cookie. Core leaves one behind when it is killed or crashes, and Core may now run with another data directory. Every Connect then gets HTTP 401, U5, "Press Retry when Bitcoin Core is running". Retry re-resolves the same stale file, so it can never succeed. This re-grades `ui-spec-d24-r1-node-restore-deferred-minors` M-1 (U5 and Retry), whose paragraph the fold touched: it stays Minor. It fails closed, and U5 names the path. Conditions: a crash leaves the stale cookie at a remembered path, and Core is restarted with a different data directory.
- M-3 [pre-existing, a648ac7] D24-E16 moves the focus to "Continue to <place>" when a Connect started on the Node screen gives Synced. It does not say what happens when the holder has left the Node screen ("Back to start") before the Connect ends. It fails closed. Conditions: a slow Connect (a 10 s connect timeout), and leaving the screen while it runs.
- M-4 [pre-existing, a648ac7] The Connected line's "check-mark icon in `ice`" names no path and no size. The build has no check icon (`widgets.slint` and `parts.slint` have only the amber warning path), so the implementer must draw one. Fix: "the path `M5 12.5 L10 17.5 L19 7`, 14 px, stroke `ice`, as the amber warning icon is drawn (`parts.slint` L219-225)."

## Nit

- N-1 [pre-existing, a648ac7] "P-18" has two meanings: the walk-2 item in §5.5 ("PROVISIONAL owed-to-brian, P-18"), and the framework addendum's §10 P-18 on architectures, which the UI spec's own §15 also lists ("P-18 D1 architectures", L5596). Write "walk-2 P-18" (and "walk-2 P-18b") in the UI spec.
- N-2 [fold, dd78eae] P-18b's switch names "Restore's in `restore.slint`". Restore's page is a `RoundPage`. `restore.slint` L401's own `Flickable`, like `create.slint` L616's, is the step rail. "No page sets `mouse-drag-pan-enabled`" should say whether the rails count as pages.
- N-3 [pre-existing, a648ac7] "Show details" "keeps its state for the session". It does not say whether the Node screen and Restore step 1, which show one `NodeForm` each, share that state. Both instances are destroyed with their route, so the state lives in a global either way.

## Mandatory checks

**1. Create-input table.** The new text prints no `mr`, `md-cli` or shell command.
Core flags named, at v31.1: `-signet`, `-server` (`src/init.cpp` L1558; bitcoind
soft-sets it, `src/bitcoind.cpp` L184), `-datadir`, `-rpccookiefile`
(`src/rpc/request.cpp` L86-96: relative to the network folder; empty means
`-norpccookiefile`), `-rpcpassword` (`src/httprpc.cpp` L245). They all exist. I-1's
fix adds `server=1` (a config-file spelling of `-server`) and the app's "Enable RPC
server" (`optionsdialog.ui` L190-195).

**2. Case table** (the new and folded rules; r1's table stands for the rest).

| Rule | Case | Decided output |
|---|---|---|
| U1 | file missing; Core not on signet | start with `-signet -server`, Retry |
| U1 | file missing; Core on signet in another datadir | `signet/.cookie` of `-datadir`, Connect |
| U1 | file missing; the app on signet without `-server` | false cause (I-1) |
| U1a | folder / permission / other | its three endings (r1) |
| Status bar | Node screen, or Restore step 1, Retry state | name only (§4.2.1, status-bar paragraph, E18) |
| Status bar | other round screen, Retry state | name, then text and Retry under it (matches `shell.slint` Footer) |
| Status bar block | focused by Tab | selectable; page scroll undecided (M-1) |
| Continue | started on Node, Synced, Node shown | focus to Continue |
| Continue | started on Node, holder left before the end | undecided (M-3) |
| Continue | opens Balance / Receive / Send | the opener's own read (`BalanceBridge.opened`, `receive-opened`, `send-opened`); Create and Restore keep step (`RestoreBridge.opened` would reset the step and is not called: "keep their step") |
| Default | remembered path exists but is stale | that path, U5 loop (M-2) |
| Middle-click | `SelectableText` / `PanelLines` | restored, tested |
| Middle-click | any other block component (look rule) | restored by rule, untested (I-2) |
| Mouse drag | page scrolls, quick drag | pans (P-18b; `flickable.rs` L739-750, L797-816) |
| Mouse drag | page scrolls, held 500 ms | selects |
| Mouse drag | page cannot scroll | selects at once (L710-714) |
| Wheel over block | any | page scrolls (no `Wheel` in `text.rs`) |

**3. Advice lens.** I followed U1 for the app without `-server` (I-1: false
cause), for bitcoind in a non-default datadir (correct), and for `-rpcpassword`
(correct). I followed U1a's endings (r1, unchanged) and U5 under a stale remembered
cookie (M-2: Retry loops, fails closed). The first-run line and the Connected line
give no command. No advice gives a wrong card or seat binding or an unrunnable
command.

**4. Run what you print.** This is a spec-only PR, and no TRACE rows change. The
three new test rows pin executed behaviour with concrete values (`content-y`,
anchor and cursor, `bc1qREALADDRESS` and `bc1qNEWVALUE`). None pins only text.
I-2 widens the middle-click row.

**5. Deferred minors in touched text** (the fold touched §4.2.1 "Node not
reachable", the status-bar paragraph, §5.5 and row E18).

| Entry | Verdict |
|---|---|
| `ui-spec-d24-r1-node-restore` M-1 (U5 + Retry) | still Minor; E17 adds a new path to it (M-2) |
| `ui-spec-d24-r2-node-restore` M-3 (status bar "Synced" beside a syncing text) | still Minor (text only) |
| `ui-spec-d24-r1-node-restore` M-5 (step 6 after E18) | the E18 text the fold changed is the status-bar part only; still Minor |
| `walk2-pr1-spec-r1` N-3 (blinking cursor in a focused block) | §5.5 touched; still Nit (cosmetic) |
| `walk2-pr1-spec-r1` M-1 to M-5, N-1, N-2, N-4 | their text is untouched by the fold; left deferred |

None of them is now C or I.

**6. External facts.** Core v31.1 facts are as above, read with `git show v31.1:`.
The Slint 1.18.1 facts are as in the header.

## Design concern (ungraded)

- The status bar's state text as a Tab stop adds one stop at the end of every round
  screen's order while the node is not Synced. That is harmless, but the
  keyboard-traversal counts in the build's test will change on every screen.
