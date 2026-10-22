# Walk-2 PR 1 spec review r3 (fold-scoped: `git diff 6f05ebe..fe3c7ca`)

Reviewer: Opus, medium. Head reviewed: 91674ef (fold fe3c7ca, authored by Sonnet,
high). Scope: r2 I-1 and I-2 closure, new C/I in the touched text and in the rules
that cite it. Counts: **0 C / 1 I / 1 M / 0 N.**

## The one question

r2 I-1 is closed exactly: U1's text, the "Why U1 and U1a" cite and FOLLOWUPS P-1
match r2's fix text word for word. r2 I-2 is closed in its first half (one run per
block component, listed by name). Its guard, the second assertion, has a hole (I-1
below). The hole is in `ui/widgets.slint`, where the amber notice the fix names as
its example is defined today.

Checked against the sources:
- Core v31.1: `optionsdialog.ui` L190-195 (`enableServer`, "Enable R&PC server"),
  `optionsmodel.cpp` L45 (`Server` -> `"server"`), `bitcoind.cpp` L183-184,
  `init.cpp` L1558 all hold. `-server` is `ALLOW_ANY` (`init.cpp` L720), not
  network-only, so a top-level `server=1` in `bitcoin.conf` applies on signet.
- Today's tree: `read-only: true` appears only in `crates/mr-gui/ui/round/parts.slint`
  (L185 `SelectableText`, L230 `PanelRow`'s band with `enabled: false`, L263
  `PanelLines`). So the second assertion passes on today's tree, as it should.

## Important

### I-1 [fold, fe3c7ca] The guard does not scan `ui/widgets.slint`, where the amber notice lives, so an unlisted notice block passes the test

**Where.** Header build impact item 8 and FOLLOWUPS `walk2-pr1-build-impact` line 8,
the sentence "A second assertion fails when a `.slint` file under `ui/round/` or
`ui/shell.slint` holds a `read-only: true` `TextInput` outside the listed components,
other than `PanelRow`'s disabled band."

**Fact.** `ActionNotice`, the amber notice, is defined in `ui/widgets.slint` L65-89.
It is imported by `shell.slint` and by `round/node.slint`, `parts.slint`,
`create.slint`, `balance.slint`, `restore.slint` and `send.slint`. The look rule
(§5.5, "an amber notice stays ...") keeps its icon and body font, so the build will
put a read-only `TextInput` in `ActionNotice` or in a sibling component next to it
in `widgets.slint`. Neither is under `ui/round/` or `ui/shell.slint`.

**Failure scenario.** The implementer makes `ActionNotice` selectable in
`widgets.slint` but leaves it off the test's list. The first assertion never runs on
it, and the second assertion never reads `widgets.slint`. Both pass. If the notice
lacks the restore, a middle-click on Linux shows the pasted value, and the notice
stops following its value. That is C-1's wrong result behind a green test: the same
defect r2 I-2 was raised for, now through the guard written to close it.

**Fix text.** In item 8 (header and FOLLOWUPS line 8), replace "A second assertion
fails when a `.slint` file under `ui/round/` or `ui/shell.slint` holds" with:

> A second assertion fails when any `.slint` file under `ui/` (`widgets.slint`,
> `shell.slint`, `round/`, `wizard/`, `dashboard/` and the rest) holds

and leave the rest of the sentence ("a `read-only: true` `TextInput` outside the
listed components, other than `PanelRow`'s disabled band.") unchanged. Today's tree
passes it: the only read-only `TextInput`s are the three in `round/parts.slint`.

## Minor

- M-1 [fold, fe3c7ca] U1's "`server=1` in its `bitcoin.conf`" route does not work for an app user whose `settings.json` holds `server` false: settings.json takes precedence over the config file, and the app writes `server` there only when the "Enable RPC server" checkbox changes (`optionsmodel.cpp` L216-217, L679-683). The holder restarts, still gets U1, and the same text loops. It fails closed (no cookie, no wrong result), and the other two routes (`-server`, the checkbox) work. Conditions: (1) the holder once unchecked the app's "Enable RPC server" option (it is off by default, so they must have turned it on and then off), and (2) the holder chooses the `bitcoin.conf` route over the checkbox. Fix: none needed in this version; if it is reworded, put the checkbox first.

## Nit

None.

## Advice lens (the changed U1 text, every case)

| Case | U1 says | Outcome |
|---|---|---|
| bitcoind not on signet | start with `-signet -server`, Retry | works |
| the app on signet, default datadir, no `-server` | new branch 2: `-server`, `server=1` or the checkbox, restart, Retry | works (`-server` and the checkbox take precedence; `server=1` does too unless M-1) |
| the app on signet, other datadir, no `-server` | branch 2, then U1 again with the same path, then branch 3 | converges in two steps, Connect |
| bitcoind (or app with `-server`) on signet, other datadir | branch 3: `signet/.cookie` of `-datadir`, or `-rpccookiefile`, Connect | works (r2) |
| `-rpcpassword` | last sentence | correct (r2) |

No advice gives a wrong card, a wrong seat binding or an unrunnable command. The
text prints no shell command. Its flag and option names exist at v31.1.

## Deferred minors re-graded

None in scope. The fold changed U1, the "Why" cite, P-1 and item 8. No open
`deferred-minor` item quotes that text. r1 M-1 is about U1a's endings, which did not
change. P-1 is PROVISIONAL and is out of scope by the brief.

## Fold accounting

r2 had 0 C / 2 I / 4 M / 3 N. The fold fe3c7ca (Sonnet, high) transcribed r2's fix
text for both Importants. All r3 findings, 1 I (I-1) and 1 M (M-1), are in text the
fold added. That text is r2's own fix text, so the defects came from the r2
reviewer's wording, not from the transcription.
