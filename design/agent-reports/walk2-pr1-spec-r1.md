r1: 1C/3I/5M/4N

# Review r1: signet walk 2, PR 1 spec (refugium-wallet PR #48, head f96ff4f)

- Reviewer: independent, Opus, medium effort. Read-only on the artifact.
- Artifact: `git diff bb76319..a648ac7 -- design/SPEC_ui_refugium_wallet.md
  design/SPEC_framework_slint.md design/FOLLOWUPS.md` (errata D24-E13..E17, E30),
  reviewed whole, against the code at bb763198 (this worktree's code is bb763198's;
  only `design/` differs), Slint 1.18.1 sources in the cargo registry and Bitcoin Core
  v31.1 (`/scratch/code/bitcoin`).
- Every finding is **[fold]**: spec commit a648ac7 (author: Opus per RULES; the author
  report does not record its effort).
- Not re-run (settled): cite check, wizard_texts, code-docs, run-decision, full suite,
  Core cookie citations, the RED D23 plan gate.

## The one question

No, not yet. One rule gives a wrong result (C-1). Two rules leave the implementer a
decision (I-1, I-3). One rule brings back W-33's repeated text on Restore step 1
(I-2). The rest builds without a decision: U1/U1a, the default's order, the
cookie-paths file, Connected/Continue, Layout and Show details.

## Critical

### C-1 [fold] A selectable block can show a wrong value: a middle-click pastes into a read-only TextInput, and the value stops updating

**Where.** §5.5 "Selectable text" ("A selectable block is one read-only text input
holding all its lines"). Framework §3 row "§5.5 keyboard operation" ("Selectable text
… is a read-only `TextInput`"). Build impact item 7.

**Fact (Slint 1.18.1, `i-slint-core` `items/text.rs`).** `MouseEvent::Released {
button: Middle }` (L954-968) calls `paste_clipboard(…, SelectionClipboard)`. That
calls `insert` (L1943-1986), and nothing on that path checks `read_only()`: the
read-only guards are L1061, L1070, L1097-1112 and L1120, all on keys. The winit
backend gives Linux a real selection clipboard (`i-slint-backend-winit`
`clipboard.rs` L18-24, L64-79). A left-button release in any TextInput fills that
clipboard (`text.rs` L948-950).

**Run.** I built a probe in the scratchpad (`slint =1.18.1`, software renderer,
`--offline`, the repo's Cargo.lock). Its platform's selection clipboard holds `EVIL`.
It shows a `TextInput { text: root.value; read-only: true; single-line: false; wrap:
word-wrap; }` with value `bc1qREALADDRESS`, middle-clicks at (50,10) and then sets the
value to `bc1qNEWVALUE`:

```
before: bc1qREALADDRESS
after middle-click: bc1qREAEVILLADDRESS
after value change: bc1qREAEVILLADDRESS
```

So the paste changes the shown text, and it also breaks the `text:` binding. Every
later value (Refresh, the next Connect, a new address) then never shows.

**Failure scenario.** On Linux (Brian's platform) the holder selects a set id, which
fills the primary selection, or middle-clicks while scrolling. Then they middle-click
Receive's address, a Balance amount, the card digest or the Connected line's height.
The screen now shows a value Refugium never computed. The holder may copy it, or
read it as fact. It stays wrong through every refresh. E30 makes every value a block
of this kind, so this is a wrong result. (Today's `SelectableText` and `PanelLines`
in `ui/round/parts.slint` L179-206 and L227-283 already have the defect, so it is
also pre-existing in the build. E30 spreads it to every value.)

**Fix text.** In §5.5, after "with the focus ring while it is focused.", insert:

> A block always shows its value: nothing the holder does changes its text. Slint
> 1.18.1's read-only `TextInput` still pastes on a middle-button click (Linux's
> primary selection: `i-slint-core` `items/text.rs` L954-968, `paste_clipboard` then
> `insert`, with no read-only check), and that paste also cuts the text's binding, so
> a later value would never show. So every selectable block, the panel's text
> included, sets its text back to its value in its `edited` callback, and sets it
> again in a `changed` callback on its value; a plain `text:` binding alone is not
> enough.

In the framework row, after "its select-all and copy shortcuts work read-only
(L1089-1096)", add: "; a middle-click pastes the selection clipboard even when
read-only (L954-968), so each block restores its text in `edited` and on every
change of its value (UI §5.5)". The probe confirms the restore works: with
`edited => { self.text = root.value; }` and `changed value => { input.text =
root.value; }` the output is `bc1qREALADDRESS` / `bc1qREALADDRESS` / `bc1qNEWVALUE`.

Add Build impact item 8 and its FOLLOWUPS `walk2-pr1-build-impact` line, status
owed-to-build: "D24-E30: every selectable block, `SelectableText` and `PanelLines`
included, keeps its value through a middle-click and shows each new value". Add the
test row `selectable_text_middle_click_keeps_value`. The testing backend ignores the
selection clipboard (`i-slint-backend-testing` `testing_backend.rs` L238-247), so this
test installs its own platform, whose selection clipboard holds `EVIL`, in its own
binary. It middle-clicks a block showing `bc1qREALADDRESS` and expects
`bc1qREALADDRESS`. It then sets the value to `bc1qNEWVALUE` and expects
`bc1qNEWVALUE`.

## Important

### I-1 [fold] "Press and drag" selection fights the page's drag-to-scroll, and the spec does not say which wins

**Where.** §5.5 "can be selected and copied, with the mouse (press and drag)"; "the
mouse wheel over a block scrolls the page"; framework row.

**Fact.** Every round page is a `Flickable` (`RoundPage`, `NodeScreen`), and none
sets `mouse-drag-pan-enabled`, whose default is true (`i-slint-compiler`
`builtin_elements.rs` L1505). The Flickable holds back a press for 100 ms. If the
mouse then moves more than 8 px within 500 ms, along an axis the page can scroll, the
Flickable takes the gesture (`items/flickable.rs` L382-386, L709-748). The probe
(`probe2`, a 400x200 Flickable, content 1000 px, a 400 px read-only TextInput) drags
from (10,150) up to (50,70) in 8 moves:

```
quick drag:            content-y=-80 focused=false anchor=0  cursor=0
held 600 ms, then drag: content-y=0  focused=true  anchor=60 cursor=36
```

So a normal press-and-drag over a block on a page that scrolls pans the page and
selects nothing. Only a press held still for half a second selects. Brian scrolls by
dragging, because pages have no scroll bars (findings W-12 detail; W-32 "Scrolling to
bottom now works!"). Turning panning off would take that away from him. The
implementer must pick one of the two, or leave selection timing-dependent, and the
spec says neither.

**Fix text.** In §5.5, replace "with the mouse (press and drag)" with "with the mouse
(see 'Mouse selection on a page that scrolls', below)", and add after the
wheel sentence:

> **Mouse selection on a page that scrolls.** Pages keep panning on a mouse drag (they
> have no scroll bars; walk 2 W-12): a press on a block that moves more than 8 px
> within half a second pans the page and selects nothing, as on any other part of the
> page (Slint 1.18.1 `Flickable`, `i-slint-core` `items/flickable.rs` L382-386,
> L739-748). A press held still for half a second and then dragged selects; a
> double-click selects a word and a triple-click a paragraph (`items/text.rs`
> L928-938). On a page that cannot scroll, press and drag selects at once. No page
> sets `mouse-drag-pan-enabled`. (PROVISIONAL owed-to-brian, P-18. The alternative:
> every round page sets `mouse-drag-pan-enabled: false`, so a drag always selects and
> only the wheel and the keyboard scroll.)

Add test rows `selectable_text_quick_drag_pans` (as the probe: `content-y` moves and
there is no selection) and `selectable_text_held_drag_selects` (anchor differs from
cursor). Extend P-18's FOLLOWUPS line with this choice.

### I-2 [fold] D24-E14 still repeats the state's text and Retry on the status bar under Restore step 1, which shows the same Node form

**Where.** §4.2.1 "Node not reachable" ("on every screen but the Node screen, which
shows the text and Retry itself"); the status-bar sentences after the node states
table ("On every screen but the Node screen … while the Node screen is open, the
status bar shows the name only"); §12.1 row E18; header D24-E14; Build impact item 3.

**Fact.** Restore step 1 shows the whole `NodeForm` (`ui/round/restore.slint`
L427-431), so it shows the state's text and Retry (`ui/round/node.slint` L151-162),
and the Restore route's `Footer` has `round: true` (`ui/shell.slint` L337-346). E13
and E16 already treat Restore step 1 as the same form. E14's own Why ("the Node
screen shows the text and Retry itself, and the status bar repeated it at full
width (W-33)") applies there word for word. As written, W-33's repeat stays on
Restore step 1: the U1 text, about 90 words, appears twice with two Retry buttons.

**Fix text.** In all four places, replace "every screen but the Node screen" with
"every screen but the Node screen and Restore step 1", and "while the Node screen is
open" with "while the Node screen or Restore step 1 is shown". Add after the status-bar
sentence: "(both show the Node form, §4.2.1 'Layout', with the state's text and
'Retry')". Build impact item 3 becomes: "the status bar shows only the state's name
while the Node screen or Restore step 1 is shown (`ui/shell.slint` `Footer`)", and so
does its FOLLOWUPS line.

### I-3 [fold] Which texts are selectable is left to the implementer for the borderline texts, and the blocks' look is not stated

**Where.** §5.5 "Selectable text"; Build impact item 7.

**Fact.** The rule gives categories with examples. "Every value (…)", "every state
text and notice", "every refusal" and "mr's panel text" are selectable. "Titles,
intros, field labels, hints and button texts" are not. Build item 7 applies this to
"every round screen", and the round's `.slint` files hold about 70 `Text`, `Note`,
`ActionNotice`, `ShownValue` and `Heading` uses. On the one form this PR defines in
full, at least six texts fit either side:

- "Network: signet": a value or a label?
- Sign in with's "Cookie file": a value?
- the field notes "Not used until you press Connect.": a hint or a notice?
- the running job's line "Refugium is connecting to Bitcoin Core.": a hint, or a
  job's text?
- the first-run line: an intro or a notice?
- the status bar's state text, which is a node state's text but sits in the bar.

The spec also does not say that a block keeps its look. Today's `SelectableText` is
Plex Mono in `text` colour, while `ActionNotice` is body font, amber, with an icon. An
implementer reusing `SelectableText` changes how every notice looks.

**Fix text.** In §5.5, after "Titles, intros, field labels, hints and button texts are
not selectable.", insert:

> On the Node form (§4.2.1) the selectable blocks are exactly: Address's value, Sign
> in with's value, the line "Network: signet", the first-run line, Port's refusal,
> each remembered cookie-file path, the state's text, the Connected line and the
> signet challenge line; the notes "Not used until you press Connect." and the
> running job's line are hints, not selectable. The status bar's state text is one
> selectable block; its state name is not. On every other round screen, a text that
> is not plainly one of the kinds above is a stop to Brian, not the implementer's
> choice. A block keeps the font, size, colour and icon the text has today (an amber
> notice stays amber, with its icon; a body-font text stays body font); only the
> element under it changes.

Add to Build impact item 7: "a table in the build's test of every round screen's
selectable blocks by name, with the keyboard-traversal test counting them as Tab
stops".

## Minor (one line each; Minors go to FOLLOWUPS, deferred-minor)

- M-1 [fold] U1a's folder and "else" endings say "Put … in Cookie file, then press Connect" without U1's "on the Node screen". Shown via row R12 on Balance, Receive, Send or Create, the screen has no Cookie file field and no Connect button. It fails closed: the screen shows Retry and "Connect to your node". Conditions: a Synced Connect's cookie later becomes unreadable for a reason other than a permission refusal, and the holder is on one of those screens.
- M-2 [fold] When the start-up try ends while the Node screen is already open (the holder opened it from Create step 3 or 4, or from Balance, during the try), the spec does not decide whether the second `navigate(Route::Node)` (`node_screen.rs` L228-234) counts as "the Node screen opened" and resets <place>. If it does, the button falls back to "Continue to the start screen". It fails closed. Conditions: reaching such a screen during the try, and a slow failing try.
- M-3 [fold] Reading `cookie-paths`: blank lines, duplicate lines and CRLF line ends in a file that has the right first line are not decided. Only a hand-edited or foreign-written file has them. A blank path fails closed as U1.
- M-4 [fold] "Forget" is offered only for paths other than the field's text, so a stale remembered path that is the field's current default cannot be forgotten until the field is edited. Conditions: a stale cookie file, left by a crashed Core, at the most recent remembered path.
- M-5 [fold] A relative path typed in Cookie file is remembered as typed and resolved against the next session's working directory. Conditions: typing a relative path, and starting Refugium from another folder. It fails closed as U1.

## Nit

- N-1 [fold] The Connected line's "with thousands separators (327,410)" names the separator only by example, while check 6's "block <blocks> of <headers>" has none. Say "`,` every three digits, whatever the locale" (as §5's amounts rule fixes ".").
- N-2 [fold] FOLLOWUPS is not updated for items this PR answers. `ui-spec-d24-r1-node-restore-deferred-minors` M-2 (U1 told a permission-refused holder that Core "writes it when it starts") is answered by D24-E15's U1a. `ui-spec-d24-r2-node-restore-deferred-minors` N-1 (what shows when check 5 was not passed) is answered by E13's "while the latest Connect has given a signet challenge line". Neither entry is marked.
- N-3 [fold] A focused read-only `TextInput` also shows a blinking text cursor (`items/text.rs` L1230, `show_cursor` runs before the read-only check). §5.5 names only the focus ring. Say whether the cursor shows.
- N-4 [fold] A remembered path's row (the path, "Use this file", "Forget") does not say whether the buttons sit beside the path or under it. Beside it, a wrapping path is measured at the row's width (the `Footer` comment, `shell.slint` L201-203).

## Mandatory checks

**1. Create-input table.** The new text prints no `mr` or `md-cli` command and no
shell command. The Core flags it names, all checked at v31.1:

| Flag | Where the new text names it | Exists at v31.1 |
|---|---|---|
| `-signet` | U1, U2 | yes, `src/chainparamsbase.cpp`, `src/common/args.cpp` |
| `-server` | U1 | yes, `src/init.cpp` L1558; bitcoind soft-sets it, `src/bitcoind.cpp` L184 |
| `-datadir` | U1, U1a folder ending | yes, `src/init.cpp` |
| `-rpccookiefile` | U1 | yes, `src/init.cpp` |
| `-rpcpassword` | U1 | yes, `src/init.cpp` |

The network folder is always `signet`, a custom `-signetchallenge` included: v31.1
has no `signet_` data-folder suffix (`git grep 'signet_'` over `chainparamsbase.cpp`
and `util/chaintype.cpp` finds none).

**2. Case tables** (decided cells quote the spec; undecided cells are findings).

| Rule | Case | Decided output |
|---|---|---|
| U1/U1a | file missing (`NotFound`), empty path included | U1 whole text |
| U1/U1a | path is a folder, any error (Windows access-denied included) | U1a + folder ending |
| U1/U1a | not a folder, `PermissionDenied` | U1a + "Run Refugium as the user…" |
| U1/U1a | not a folder, other (`InvalidData` for non-UTF-8, `NotADirectory`) | U1a + "Put in Cookie file the cookie file Bitcoin Core wrote…" |
| U1/U1a | R12 on another screen | U1 or U1a text, with M-1 |
| Default | a remembered path exists now | the most recent one that exists |
| Default | none remembered exists, a system path exists | that system path |
| Default | none exists anywhere, list non-empty | the most recent remembered |
| Default | none exists, list empty | the system's first path (the Windows rule) |
| Default | field edited ("Use this file" included) | no re-resolve |
| cookie-paths | Synced (Connect, Retry, start-up try, Restore step 1) | move to top; tmp + rename; folder created |
| cookie-paths | unreadable, or bad first line | no paths; the next write replaces it |
| cookie-paths | write fails | silent; list kept in memory |
| cookie-paths | blank, duplicate or CRLF lines | undecided (M-3) |
| Status bar | Node screen, Retry state | name only |
| Status bar | Restore step 1, Retry state | text + Retry, a repeat (I-2) |
| Status bar | other round screen, Retry state | text + Retry |
| Continue | opened from start, Create 3/4, Balance, Receive, Send, start-up try | label table decided |
| Continue | start-up try ends on an open Node screen | undecided (M-2) |
| Continue | Restore step 1 | no button (decided) |
| Selectable | values, states, refusals, panel / titles, labels, hints, buttons | decided by category; borderline cases undecided (I-3) |
| Selectable | mouse drag on a page that scrolls | undecided, timing-dependent (I-1) |
| Selectable | middle-click (Linux) | wrong value (C-1) |

**3. Advice lens.** I followed U1 for: Core not running; Core on mainnet only; Core on
signet with `-datadir=X` (the walk: `X/signet/.cookie`, correct); Core with
`-rpccookiefile`; Core with `-rpcpassword`; the holder pasting X itself (U1a folder
ending, correct); pasting `X/signet` (folder ending, correct); a cookie owned by
another user (permission ending, correct); a non-UTF-8 file ("else" ending,
correct). The only weak spot: U1a's endings shown off the Node screen (M-1). The
first-run line and the Connected line give no command. No advice gives a wrong card,
a wrong seat binding or an unrunnable command.

**4. Run what you print.** Spec-only PR: no TRACE rows are added or changed, and the
new text prints no command. The test rows C-1 and I-1 add each pin an executed
behaviour with expected values (the probes above), not text.

**5. Deferred minors in touched text.**

| Entry | Verdict |
|---|---|
| `ui-spec-d24-r1-node-restore` M-1 (U5 with "Press Retry") | text untouched; stays Minor |
| `ui-spec-d24-r1-node-restore` M-2 (U1 on a permission refusal) | answered by U1a (N-2) |
| `ui-spec-d24-r2-node-restore` M-3 (status bar "Synced" beside a syncing text) | status-bar text touched; still text only; Minor |
| `ui-spec-d24-r2-node-restore` N-1 (challenge line before check 5) | answered (N-2) |
| `gui-d23-2-whole-diff` N-2 (a cleared field reads "") | U1's text changed: "there is no cookie file at ." still fails closed; Minor |

None is now C or I.

**6. External facts.** Core v31.1: as table 1, plus `src/bitcoind.cpp` L182-184 and
`src/init.cpp` L1556-1560, read directly. Slint 1.18.1: the framework row's
citations hold. `text.rs` L1225-1247 is FocusIn on an enabled input, with the IME
and select-all only when not read-only. L1077-1084 ignores control characters, Tab
included. L1089-1096 runs select-all and copy with no read-only guard.
`input_items.rs` L564 and L784 are `focus_on_tab_navigation`. Two facts the row does
not have: the middle-click paste (C-1) and the Flickable drag rule (I-1).
`accessible-expandable` and `accessible-expanded` exist (`i-slint-compiler`
`typeregister.rs` L279-280), so "Show details" can be spoken as the spec says.

## Design concern (ungraded)

- Giving every value its own Tab stop puts one stop per amount and per address on
  Balance and Send's From list. Walk 1 I-1 was about stops per line, but the count
  can again grow large with many members (P-18 is Brian's taste; noted only).
