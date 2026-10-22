# Walk-2 fix PR: spec-level brief

Base: refugium-wallet `origin/main` = bb763198 (worktree `rw-spec-walk2`,
branch `spec/walk2-fix`). Inputs: `rw-d23-8-logs/signet-walk-live/findings.md`
(W-1..W-42), its screenshots and `rewalk-kit-notes.txt`, `font-history-recon.md`,
the concept canvas (Artifact QxUR3e8JftLsjoyyL2pE74: `project/Create.dc.html`,
`People.dc.html`, `Plates.dc.html` read), `design/SPEC_ui_refugium_wallet.md`
(draft 24 with errata D24-E1..E12), `design/SPEC_framework_slint.md`,
`design/FOLLOWUPS.md`.

This brief writes no code and edits no spec file. Every proposed spec text is a
quoted block naming its target. New errata continue the draft 24 series at
**D24-E13**. Every `path:line` is at bb763198.

**Machine-checked before writing (do not re-derive):**

- Bitcoin Core v31.1 cookie location (`/scratch/code/bitcoin`, tag v31.1):
  `src/rpc/request.cpp` L83 (`COOKIEAUTH_FILE = ".cookie"`), L86-96
  (`GetAuthCookieFile`: `-rpccookiefile`, default `.cookie`, made absolute by
  `AbsPathForConfigVal`); `src/common/config.cpp` L226-232 (a relative path joins
  `GetDataDirNet()`, the network folder); `src/chainparamsbase.cpp` L50 (signet's
  folder is `signet`, port 38332); `src/httprpc.cpp` L245-269 (no cookie is
  written when `-rpcpassword` is set); `src/init/common.cpp` L125 (`Using data
  directory <net dir>` in the log); `-rpccookieperms` exists from v28.0
  (`src/init.cpp` v28.0 L669, v31.1 L711), absent at v26.0 and v27.0. So with
  `-datadir=X -signet` the cookie is `X/signet/.cookie` (the walk's
  `/scratch/bitcoin-signet/signet/.cookie` agrees).
- Slint 1.18.1 (cargo registry): the window's modifier state changes only from
  key press/release events whose text is a modifier key
  (`i-slint-core-1.18.1/input.rs` L415-436, `window.rs` L1268-1294) and is
  cleared only when the window loses activation (`window.rs` L1695-1697); the
  winit backend forwards `KeyboardInput` only and ignores `ModifiersChanged`
  (`i-slint-backend-winit-1.18.1/winitwindowadapter.rs` L1323-1420, no other
  handler). Shift state drives Tab direction (`window.rs` L1350-1368), a click
  extending a selection (`items/text.rs` L921) and Shift+wheel horizontal scroll
  (`items/flickable.rs` L689). A `TextInput` accepts focus from Tab whenever
  enabled, read-only or not (`items/text.rs` L1225-1247); only `FocusScope` has
  `focus-on-tab-navigation` (`items/input_items.rs` L560-564, L784). A focused
  read-only `TextInput` ignores Tab (control character, `items/text.rs`
  L1077-1084), so Tab moves on. Editable `TextInput`s enable the IME on focus
  (`items/text.rs` L1236-1241); fcitx5 runs on Brian's machine
  (`XMODIFIERS=@im=fcitx`). `Text` and `TextInput` have `line-height-factor`
  (`i-slint-compiler-1.18.1/builtin_elements.rs` L1117, L2283);
  `accessible-expandable` / `accessible-expanded` exist
  (`typeregister.rs` L279-280). The `unstable-winit-030` feature is on
  (root `Cargo.toml` L30) and `on_winit_window_event` holds ONE filter per window
  (`crates/mr-gui/src/child.rs` L66-67, L87).
- Library outputs, run in a scratch crate against this worktree's
  `refugium-view` at the walk's tip (327,424 / 1792634352):
  `format::when(1_260_000, Dating::Live(tip))` = `block 1,260,000, about Oct 2042`;
  `format::when(1_260_000, Dating::Unknown)` = `block 1,260,000`;
  `format::wait_text(65_535)` = `409 days`.
- mr-codec 922027fe strings: `TEMPLATE_PRESETS` (`crates/mr-codec/src/app/create.rs`
  L82-113: owner-heir seats @0 owner, @1 heir; 2of3-heir @0-@2 quorum, @3 heir;
  3of5-2heirs @0-@4 quorum, @5 heir 1 `older(65535)`, @6 heir 2); the sibling
  refusal (`app/create.rs` L1803); the role-letter refusal "role {name} lists seed
  {seed}, which no seat of this card uses and no bundle entry names; …"
  (`error.rs` L2775); `MintedCard` has only `strings`, `set_id`, `digest`
  (`app/io.rs` L44-51). mr1 spec: `--seat-lines` reads only lines beginning
  `seat key:` and "also checks the seed's letter" (`SPEC_refugium_mr1.md`
  L14528-14536, L21355-21368); on a card with the Fingerprints TLV a keyed seat is
  seated by its xpub whatever its letter (L7526-7528).

---

## 1. Coverage table (every W-n once)

Groups: **a** concept look, **b** plain summaries plus "Show details", **c** the
rest, **closed** fixed on bb763198, **X** excluded (design question, section 5).

| W | Group | Target spec section | Fix in one line |
|---|---|---|---|
| W-1 | c | §4.2.1 reason U1 (E15) | Split U1 into "no file" and "unreadable" texts; the no-file text names the other-datadir cause and the exact file to enter |
| W-2 | a | §4.2.1 Screen "Node" (E13) | Node column has a fixed width rule, the same before and after Connect; the signet challenge moves under "Show details" and wraps |
| W-3 | c | §4.2.1 (E16) | After Synced the Node screen says "Connected to Bitcoin Core <v> on signet, synced to block <n>." and offers "Continue to <where you came from>", focused |
| W-4 | c | §8.3 step 1 (E22) | Preset cards are radio cards with a visible frame at rest, under the instruction "Pick one shape for this setup." |
| W-5 | c | §8.3 step 1 (E22) | Step 1's intro says one setup has one shape and another shape is a later setup |
| W-6 | b | §8.3 step 1 (E22), §4.1.1 (E20) | Cards show plain blurbs and who-spends-when lines; mr's descriptions and notes go under "Show details" |
| W-7 | c | §8.3 step 2 (E23) | Step 2 opens with one participant row, role Creator, and an instruction line |
| W-8 | c | §8.3 step 2 (E23) | Seats are named by role per preset ("Owner", "Heir", "Key 1 of 3" …), never "Seat @j" |
| W-9 | c | §8.3 step 2 (E23) | Letter help says each holder makes the seed first, entries are kept, and what a wrong letter does |
| W-10 | c | §8.3 steps 2 and 3 (E23, E24) | Letter table behind "Show the letter table"; the other-cards tick moves to step 3, after the keys |
| W-11 | a | §8.3 step 2 (E23), §5.2 (E19) | Role choices are framed pills at rest, Creator preselected on the first row; "Remove" is a quiet right-aligned button |
| W-12 | closed | §8.3 step 2 | Overflow fixed (`create.slint` L340-373, wrapping letter rows); the explanation half is delivered by W-9's text |
| W-13 | c | §8.3 step 2 (E23) | Step 2 opens with "Your setup at a glance": every seat, when it spends, its seed and holder, updated live |
| W-14 | X | design question 1 | Excluded (section 5) |
| W-15 | c | §8.3 step 2 (E23) | Seat letters are no longer typed: each seat picks among the letters ticked in kits, so case cannot arise |
| W-16 | c | §8.3 step 2 (E23) | Seat picker shows "B · Brian"; a kit letter no seat uses, or a seat with no seed, is named on step 2 and blocks Continue |
| W-17 | c | §8.3 step 2 (E23) | Heir card mode is labelled and its choice explained in one line each |
| W-18 | c | §8.3 step 2 (E23) | Row title is the name as typed, else "Creator" / "Heir 1" …, in Plex Sans, never the token in mono |
| W-19 | c | §8.3 "Create's frame" (E21) | A fixed action bar at the page bottom always shows Back and Continue (with its reason when disabled) |
| W-20 | c | §8.3 step 3 (E24) | The other-cards tick explains what "other card" means, the consequence, and that Mint waits without it |
| W-21 | b | §8.3 step 3 (E24), §4.1.1 legend (E29) | Step 3 shows a plain instruction and each seat's path; mr's path line goes under "Show details"; legend names real fields |
| W-22 | c | §8.3 step 3 (E24) | Step 3 explains what a key record is, shows its form and where it comes from; device menus PROVISIONAL owed-to-brian |
| W-23 | c | §8.3 "Create's frame" (E21) | Action bar has "Back to <step>"; the rail says steps can be revisited and entries are kept |
| W-24 | b | §8.3 step 4 (E25) | Step 4 shows a summary before Mint: shape, who holds which seat and seed, keys, what Mint makes |
| W-25 | b | §8.3 step 4 (E26) | A refusal shows a plain lead naming the step to fix, with names for tokens; mr's text under "Show details" |
| W-26 | b | §8.3 step 4 (E27) | Minted shows a summary; the full printout goes under "Show details" |
| W-27 | c | §8.3 step 4 (E25) | One tick per seed: "Seed B (Brian): its first word is between avoid and cable"; Mint waits for all |
| W-28 | c | §8.3 "Create's frame" (E21), step 2 (E23) | Rail shows done / needs attention per step; step 2 says when a change cleared step 3's keys |
| W-29 | b | §8.3 step 4 (E27) | Minted has a "Card minted" headline; per-seat lines become "To do before the first deposit", not amber |
| W-30 | b | §8.3 step 4 (E27) | To-dos in plain words; a placeholder legend explains MR1_CARD, THEIR_SEED … under "Show details" |
| W-31 | b (show part) / X (choice part) | §8.3 steps 1 and 4 (E22, E25, E27) | The heir's opening (block and date) is shown on the preset card and in step 4's summary; choosing it is design question 2 |
| W-32 | closed | §8.3 step 4 | Fixed: one panel text block (`round/parts.slint` L241-283), page height `max(min, preferred)` (`create.slint` L632-637); Brian confirmed drag-scroll |
| W-33 | a | §4.2.1 (E13, E14) | Fixed column width (W-2); the status bar shows only the state name while the Node screen is open |
| W-34 | c | §4.2.1 "Cookie file", §10.3 (E17) | Refugium remembers every cookie file that gave Synced, tries them first at start, and lists them on the Node screen |
| W-35 | a | §8.3 step 1 (E22) | Concept preset cards ("mini-refuge"): Cinzel title, blurb, who/when lines with dots, ice border and glow when selected |
| W-36 | a | §5.2 (E19) | One type scale for every round screen, from the concept; Plex Mono only for values |
| W-37 | a | §2 D12, §8.3, §12.1 (E18) | Rail discs show Roman numerals and every step page has the kicker "STEP II OF IX" (Restore "OF VI") |
| W-38 | c | §5.5, framework §3 (E31) | Refugium re-syncs Slint's modifier state from winit's `ModifiersChanged`, so a lost Shift release cannot stick |
| W-39 | b | §8.3 step 4 (E27), §4.1.1 (E29) | "Keep a copy" section says what the file holds and where to keep it; "Saved to <path>." after a save; legend names real fields |
| W-40 | c | §8.3 step 4 (E27) | Save dialog starts at `kit-notes-<set id>.txt` |
| W-41 | b | §8.3 step 5 (E28) | Plate plan shows one card per kit with plate tiles and counts; notes and checklist behind disclosures; an end bar |
| W-42 | c | §5.5, framework §3 (E30) | Values, summaries, notices and mr's text are selectable, one Tab stop per block, never per line |

Placed: 42 of 42 (W-14 excluded whole, W-31's choice part excluded).

---

## 2. Spec text and errata by section

Each block replaces or adds the text it names. Wording marked
`PROVISIONAL owed-to-brian` is this brief's one recommendation (section 3 lists
them all).

### D24-E13: Node screen layout and details (W-2, W-33; §4.2.1 "Screen 'Node'")

Add after the fields table of "Screen 'Node'":

> **Layout** [D24-E13]. The Node screen's content is one column whose width is
> 720 px, or the page's width less 32 px on each side when that is less; the
> column is centred. The width is set, never taken from the content, so it is
> the same before and after a Connect and whatever text the state shows. Each
> field fills the column. Every text in the column wraps inside it; a long word
> (a path, a hex string) breaks anywhere rather than widen the column.
> The page title is "Node" (§5.2 page title). Under Cookie file comes the
> remembered list (D24-E17), then Connect, the state's text, then "Show details"
> (closed at first), which holds the signet challenge line.
> Above the fields, the line "Network: signet" (PROVISIONAL owed-to-brian).

In the paragraph beginning "The node's signet challenge is shown on the Node
screen", replace "is shown on the Node screen" with:

> is shown under the Node screen's "Show details" [D24-E13]

### D24-E14: The status bar while the Node screen is open (W-33; §4.2.1 "Node not reachable")

Replace "On the Node screen, on the status bar's state, and in place of every
amount and address on every screen that shows node data, its text is" with:

> On the Node screen, on the status bar's state (on every screen but the Node
> screen, which shows the text and Retry itself: there the status bar shows the
> state's name only) [D24-E14], and in place of every amount and address on every
> screen that shows node data, its text is

### D24-E15: Reason U1 split (W-1; §4.2.1 table of reasons)

Replace row U1 with two rows; U1's state text does not end with "Press Retry
when Bitcoin Core is running." (it carries its own actions):

> | U1 | the cookie file does not exist (check 1, or row R12) | the whole state text is: "Refugium cannot reach Bitcoin Core: there is no cookie file at <path>. If Bitcoin Core is not running, start it with `-signet`, then press Retry. If it is running, it keeps its files in another folder: on the Node screen, put in Cookie file the file `signet/.cookie` inside the folder it was started with (its `-datadir`), or the file its `-rpccookiefile` names, then press Connect. A Bitcoin Core started with `-rpcpassword` writes no cookie file, and Refugium signs in with the cookie file only in this version." |
> | U1a | the cookie file exists but cannot be read (check 1, or row R12) | the whole state text is: "Refugium cannot reach Bitcoin Core: it cannot read the cookie file <path> (<the OS error's text>). Run Refugium as the user that runs Bitcoin Core, then press Retry." |
>
> Why [D24-E15]: the old U1 text named one cause (Core not running) and its one
> action, Retry, which can never succeed when Core runs with another `-datadir`
> (signet walk 2 W-1). Core writes `.cookie` in the network folder of its data
> directory, or where `-rpccookiefile` says (`src/rpc/request.cpp` at v31.1
> L83-96, `src/common/config.cpp` L226-232, `src/chainparamsbase.cpp` L50), and
> writes none under `-rpcpassword` (`src/httprpc.cpp` L245-269).

(Wording PROVISIONAL owed-to-brian.)

### D24-E16: Connected (W-3; §4.2.1 "Screen 'Node'")

Add after "Layout":

> **Connected** [D24-E16]. While the node state is Synced, the Node screen shows,
> under Connect, with the done icon in `ice`: "Connected to Bitcoin Core
> <major>.<minor> on signet, synced to block <blocks>." (`<major>.<minor>` from
> the latest Connect's `version` as check 4 words it; `<blocks>` the latest
> Connect's tip height with thousands separators). Under it, a primary button
> "Continue to <place>", which goes back to the screen the Node screen was opened
> from: "Continue to Create a setup", "Continue to Open a setup from its plates",
> "Continue to Balance", "Continue to Receive", "Continue to Send", or "Continue
> to the start screen" (opened from the start screen, or by the start-up try). It
> makes no call. When a Connect gives Synced on the Node screen, the keyboard
> focus moves to this button and Connect is drawn as a secondary button. Restore's
> step 1, which shows the same form, shows the Connected line but not the button
> (Restore has its own Continue).

(Wording PROVISIONAL owed-to-brian.)

### D24-E17: Remembered cookie files (W-34; §4.2.1 "Cookie file", §4.2.1 opening paragraph, §10.3 "This round")

In §4.2.1's first paragraph replace "and stores nothing (no plan A5 profile
file): every value below lives in memory until Refugium closes (MD23-5). The one
exception is §12.1's scan record (the time a wallet's scan ended, no secret)
[D24-E6]." with:

> and stores nothing (no plan A5 profile file): every value below lives in memory
> until Refugium closes (MD23-5). The exceptions are §12.1's scan record (the time
> a wallet's scan ended, no secret) [D24-E6] and the remembered cookie files
> (below) [D24-E17].

In the fields table, row Cookie file, prepend:

> a path, default the most recent remembered cookie file (below) whose file
> exists now; else the first that exists of … (the rest of the row as it stands,
> unchanged) …; else, when no system path exists either, the most recent
> remembered cookie file; else this system's first path as below.

Add after the fields table:

> **Remembered cookie files** [D24-E17] (Brian 2026-10-21: "We should remember
> all previously successful cookie paths"). The file `cookie-paths` in
> Refugium's config folder (§12.1 "The scan record"'s folder) holds every
> cookie-file path a Connect used when it gave Synced, most recent first. Its
> first line is `refugium cookie paths 1`; then one path per line, as the
> Connect used it, no two equal. When a Connect gives Synced (row N2) its path
> moves to the top (added if absent); Refugium writes `cookie-paths.tmp` beside
> it, then renames it over `cookie-paths`; it takes no lock (two Refugium
> processes can only lose a remembered path, never a scan). A path that is not
> UTF-8 or holds a line break is not remembered. When the file cannot be read or
> written Refugium says nothing and goes on as if it held no line. It holds no
> secret. Nothing else writes it, except "Forget" (below).
> The Node screen shows, under Cookie file, when the file holds a path other
> than the field's text: "Cookie files that worked before:", then one row per
> such path, most recent first: the path (Plex Mono, breaking anywhere), a
> button "Use this file" (spoken "Use <path>") that puts the path in Cookie file
> as an edit (it makes no call: press Connect), and a button "Forget" (spoken
> "Forget <path>") that removes it from the file. (List, "Use this file" and
> "Forget" PROVISIONAL owed-to-brian.)
> When the start-up try (row N1) used neither a typed nor a remembered path and
> its state is Node not reachable, the Node screen shows above the fields: "Refugium
> needs your Bitcoin Core node, running on signet on this computer. It did not
> find the node's cookie file where Bitcoin Core keeps it by default."
> (PROVISIONAL owed-to-brian.)

§10.3 "This round": replace "It writes exactly three kinds of file:" with "It
writes exactly four kinds of file:" and add after the scan record's sentence:

> and the remembered cookie files, `cookie-paths` in the same folder, with
> `cookie-paths.tmp` beside it while it is replaced (§4.2.1) [D24-E17], which
> holds cookie-file paths only.

### D24-E18: Step numerals and the kicker (W-37; §2 D12 unchanged, §8.3, §12.1)

Add to §8.3 after "Step by step":

> **Numerals** [D24-E18]. As D12 says, the rail discs and the step kicker are
> Roman: the rail disc of step n shows I to IX (Create) or I to VI (Restore,
> §12.1), and each step page starts with the kicker "STEP <Roman n> OF IX"
> (Create) or "STEP <Roman n> OF VI" (Restore), spoken "Step <n> of 9" / "Step <n>
> of 6"; every spoken text and every other text uses Arabic numbers. (Draft 23's
> round screens drew the Arabic step number in the disc, contrary to D12: signet
> walk 2 W-37.)

### D24-E19: Type roles on every screen (W-36, W-11, W-18; §5.2)

Add to §5.2:

> **Type roles** [D24-E19], from the approved concept (Brian 2026-10-04) and
> binding on every screen:
>
> | Role | Face | Size | Weight | Letter spacing | Colour |
> |---|---|---|---|---|---|
> | Step kicker | IBM Plex Sans | 12 px | 400 | 2.2 px | `#8FA8C8` |
> | Page title | Cinzel | 34 px | 600 | 1.4 px | `text` |
> | Page intro | IBM Plex Sans | 15 px, line height ×1.55, at most 680 px wide | 400 | 0 | `text-muted` |
> | Section and card title (preset, kit, summary) | Cinzel | 19 px | 600 | 0.6 px | `text` |
> | Body, notices, row titles | IBM Plex Sans | 15 px | 400 (row titles 600) | 0 | `text` |
> | Field label, hint | IBM Plex Sans | 14 px | 400 | 0 | `text-muted` |
> | Button, choice pill | IBM Plex Sans | 15 px (pill 14 px) | 600 primary, 500 other | 0 | per button |
> | Value (set id, digest, card, key record, path, height, amount, the details panel, a value field) | IBM Plex Mono | 14 px (card strings 15 px) | 400 | 0 | `text` |
> | Status bar state | IBM Plex Sans | 14 px | 500 | 0 | `text` |
>
> Plex Mono is used for values only: never for a label, a name, a role, a
> choice, a status or prose. A name field (Create step 2) uses Plex Sans.

### D24-E20: Plain summaries and "Show details" (W-6, W-21, W-24..W-26, W-29..W-31, W-39..W-41; §4.1.1 "Showing an Outcome", §8 first paragraph)

§8's first paragraph: replace "Every plate list, count, kit, refusal, warning and
note comes from the library (§4.1); the UI never composes them." with:

> Every plate list, count, kit, refusal, warning and note comes from the library
> (§4.1). The round's screens (§8.3, §12) may add a **plain summary** above it,
> built only from the holder's own inputs, from `MintedCard`'s fields, from the
> library's own wording functions (`refugium_view::dashboard::format`), and from
> mr's lines of the fixed forms §8.3 names; the summary never replaces mr's
> text: that stays, verbatim and complete, one press away under "Show details"
> [D24-E20].

§4.1.1 "Showing an Outcome": after "Below the screen's own result, a panel titled
"What mr printed" holds", insert:

> — on Create's steps 3 to 5 inside a "Show details" disclosure, closed at first
> [D24-E20] —

Add to §4.1.1:

> **"Show details"** [D24-E20]. A disclosure is a button "Show details" (spoken
> as a button, expandable, collapsed) that becomes "Hide details" when open and
> shows its content under it. Each disclosure keeps its state for the session
> while its screen's content stays; it closes when a change clears that content
> (a Mint's card cleared, a new path line). Opening one makes no call.

### D24-E21: Create's frame (W-19, W-23, W-28, W-36, W-37; §8.3, new paragraph after "Step by step")

> **Each step's page** [D24-E21]. Each step page starts with the kicker
> (D24-E18), the page title and the intro (D24-E19), as the table below gives
> (wording PROVISIONAL owed-to-brian):
>
> | Step | Title | Intro |
> |---|---|---|
> | 1 | Who can spend, and when? | Pick one shape for this setup. One setup has one shape: to use another shape as well, create another setup after this one. |
> | 2 | Who holds each seat? | Each seat of this shape is filled by a seed phrase. Each holder makes their seed phrase on their own hardware wallet, outside Refugium, before you go on. Add the people who hold them, then choose which seed fills each seat. Names stay on this computer and never go on a card or plate. |
> | 3 | Bring each seat's public key | Each holder exports a public key record from the hardware wallet that holds their seed, at the path shown for their seat, and gives it to you. A key record is public: Refugium builds the wallet from it, and it cannot spend. |
> | 4 | Check, then mint the card | Check the summary. Mint makes the card (mr1) and every kit's notes on this computer. Nothing is engraved and nothing is sent. |
> | 5 | What each kit gets | Each person gets a kit. These are the plates to engrave for each kit. Refugium does not engrave in this version. |
>
> **The action bar** [D24-E21]. Below the page, outside its scroll and always
> visible, a bar 72 px high (`panel` with a `line` top border) holds, left, "Back
> to <the previous step's title>" (steps 2 to 5; it opens that step) and, right,
> the primary "Continue to <the next step's title>" (steps 1 to 4). When Continue
> is disabled its reason is shown beside it in the bar (the step's existing gate
> text). Step 4's bar holds Mint instead of Continue until Minted, and "Continue
> to What each kit gets" after. Step 5's bar is D24-E28's. The old in-page
> "Continue" buttons go.
>
> **The rail** [D24-E21]. Under the rail's last step: "Go back to any step you
> have reached: what you entered is kept, also through Back to start, until you
> close Refugium." (PROVISIONAL owed-to-brian). Each reached step's row shows its
> status after its title: done (`ice` check), or **needs attention** (amber
> warning icon, spoken "needs attention") by these rules: step 1 done when a
> preset is chosen; step 2 done when its gate passes; step 3 needs attention while
> any key field shows the Cleared text, else done when every seat has an accepted
> key record and the other-cards tick (D24-E24) is ticked; step 4 done when
> Minted, needs attention when a change cleared a minted card and no Mint has run
> since; step 5 has no status. A step's status shows also while it is the current
> step.

### D24-E22: Step 1 (W-4, W-5, W-6, W-31 show part, W-35; §8.3 table row 1 and new text)

> **Step 1's cards** [D24-E22]. The detail switch is a pill group (`panel`
> ground, 1 px `line` border, radius 12, 4 px padding and gap) holding Guided,
> Advanced and Manual (disabled, with its reason). Under the intro, one card per
> offered preset, three in a row (one column below 960 px). A card is a radio
> button: padding 22, radius 16, `panel` ground and a 1 px `control-edge` border
> at rest; selected: `panel-raised` ground, 1 px `ice` border, a 28 px glow of
> `ice` at 22 % and a "Selected" chip. It holds: the title (Cinzel 19 px), the
> blurb, a divider, then one line per spending path: an 8 px dot (`ice` for the
> quorum or owner, `heir` for an heir), who, and when. The titles, blurbs and
> lines are (blurbs PROVISIONAL owed-to-brian):
>
> | mr preset | Title | Blurb | Lines |
> |---|---|---|---|
> | `owner-heir` | Owner and heir | One seed for you, one for your heir. Simple, and a good first setup. | "You: any time"; "Your heir: from <D>" |
> | `2of3-heir` | 2-of-3 and heir | Any two of three keys spend. An heir steps in if the keys are lost. | "Any 2 of 3 keys: any time"; "Your heir: from <D>" |
> | `3of5-2heirs` | 3-of-5 and two heirs | Five key holders, and two heirs with different waits. | "Any 3 of 5 keys: any time"; "Heir 1 alone: <W> after each deposit"; "Heir 2 alone: from <D>" |
>
> with `<D>` = `format::when(1_260_000, dating)` (`dating` = the session tip as
> `Dating::Live`, or `Dating::Unknown` when there is none, which gives "block
> 1,260,000") and `<W>` = `format::wait_text(65_535)`. In Advanced each `-tr`
> preset shows as its own card with the same title followed by " (taproot)". The
> `3of5-2heirs` card adds, under its lines: "Heir 1's wait starts again with each
> deposit: the key holders must move each deposit within <W>, or heir 1 can spend
> it." (PROVISIONAL owed-to-brian.) Under the cards, one "Show details" holding,
> per offered preset, mr's name and description verbatim, mr's privacy note
> verbatim, and for `3of5-2heirs` mr's heir-1 note and the to-deadline
> alternative (the texts §8 step 1 requires). No plate count.

### D24-E23: Step 2 (W-7..W-11, W-13, W-15..W-18, W-28 notice; §8.3 row 2 and "The seed's letter")

Replace §8.3 "The seed's letter" (step 2) in full:

> **Step 2's page** [D24-E23], in this order:
>
> 1. **Your setup at a glance** (a card, Cinzel title). One row per seat:
>    "Seat" (the seat's name, below), "Spends" (step 1's line for it, without
>    who), "Seed" (its letter, or "not chosen"), "Held by" (the row titles of the
>    people whose kits hold that letter, joined by ", ", or "nobody yet"). Under
>    it: "This shape has <n> seats. In Guided each seat needs its own seed phrase."
>    (Advanced: "This shape has <n> seats. One seed may fill several seats with
>    mr's consent at step 4.")
> 2. **People.** The instruction "Add each person who keeps a seed, starting with
>    yourself. Pick their role and type their name." A new Create starts with one
>    row whose role is Creator. Each row is a card: the row title (the name as
>    typed; while empty, the role's label with its number, "Creator", "Co-signer
>    1", "Heir 1", "Executor 1", or "New participant" with no role), then "Role"
>    and the role pills (framed at rest: `panel` ground, 1 px `control-edge`
>    border; selected `frost`), then, right-aligned, a quiet button "Remove"
>    (spoken "Remove <row title>"), then "Name", then "Seeds this person keeps"
>    with the A to P ticks and the help (wording PROVISIONAL owed-to-brian):
>    "Tick the letter of each seed phrase this person keeps in their kit. A
>    seed's letter is the block of the word list its first word falls in: B for a
>    seed whose first word is between avoid and cable. Refugium cannot see your
>    seed, so it cannot check the letter. Not made the seed yet? Make it on the
>    hardware wallet first, then come back: what you entered here is kept. A
>    wrong letter mints a card that names the wrong seed: the check each holder
>    runs with their own seed before the first deposit refuses it, and the card
>    must be minted again." Under the help, a disclosure "Show the letter table"
>    holding mr's seed-letter table verbatim (the fixture this section named
>    before: header line and 16 lines). An heir's row adds "How this heir's card
>    is kept" and the pills Sealed, Open and "Executor: <executor's row title>"
>    (one per executor row), with the selected choice's line under them
>    (PROVISIONAL owed-to-brian): Sealed: "The heir's card and key plates stay in
>    a sealed, tamper-evident bag until they are needed. The heir checks their own
>    seed without opening it, and a broken seal shows that someone looked." Open:
>    "The heir keeps the card unsealed. They can check it at any time, and can see
>    every address and balance of this setup." Executor: "<executor's row title>
>    keeps the heir's card and hands it over when the time comes. The heir cannot
>    see this setup's balances before then." Under the rows, "Add a participant".
> 3. **Seats.** "Choose the seed that fills each seat." One block per seat: the
>    seat's name and its Spends line, then one pill per letter ticked in any kit,
>    labelled "<L> · <row titles of the kits that hold L, joined by ', '>". With
>    no letter ticked anywhere: "Tick a seed letter for a person above first." In
>    Guided a letter another seat has chosen is shown disabled, with the reason
>    "Seed <L> already fills <that seat's name>. In Guided each seat has its own
>    seed." In Advanced it can be chosen (mr's same-seed consent, step 4).
>
> **Seat names** [D24-E23], by preset (the `-tr` forms alike): `owner-heir` @0
> "Owner", @1 "Heir"; `2of3-heir` @0 "Key 1 of 3", @1 "Key 2 of 3", @2 "Key 3 of
> 3", @3 "Heir"; `3of5-2heirs` @0 to @4 "Key 1 of 5" to "Key 5 of 5", @5 "Heir 1",
> @6 "Heir 2". No screen of Create shows "Seat @j" except mr's own text.
>
> **Step 2's gate** [D24-E23]: Continue to step 3 is enabled when every row has a
> role, every seat has a seed and every ticked letter fills a seat. Otherwise
> disabled with the first of: "Pick a role for <row title>."; "Choose the seed
> for <seat name>."; "Seed <L> in <row title>'s kit fills no seat: choose it for a
> seat, or untick it." The same texts show in amber under the item they name.
> (This replaces the free-text seat-letter field, its refusal "A seed's letter is
> one letter, A to P." and the typed-vs-ticked mismatch, which mr only refused at
> Mint: walk 2 W-15, W-16, W-25.)
>
> **Cleared keys notice** [D24-E23]. When a step 2 change clears a key field that
> held text ("Key fields after a change"), step 2 shows at its top, until step 3
> is next opened: "This change cleared the key record of <seat names, joined by
> ', '> at step 3. Paste it again there."

§8.3 row 2 of the step table: replace "per seat, the seed (letter) that fills it;
each heir's card mode; the sibling question" with "per seat, the seed (letter)
that fills it, chosen among the kits' letters; each heir's card mode" and move
`no_other_cards_on_these_paths` to row 3.

§8.3 "Journey decisions": replace the row "| 2 | types a letter that is not
their seed's block (their initial, or "A") | warning | …" with:

> | 2 | ticks a letter that is not their seed's block (their initial, or "A") | warning | mr cannot check it and mints a card whose seat map and kit notes name the wrong letter; step 2's help, step 4's first-word ticks (D24-E25) and the Minted to-dos, whose check with the holder's seed refuses it |

### D24-E24: Step 3 (W-10, W-20, W-21, W-22; §8.3 "The path for each seat")

Replace "Step 3 shows that line, verbatim, under the heading "Export each seat's
key at this path", with the `--keys` legend line (§4.1.1), and shows no refusal
state for it." with:

> Step 3 shows, per seat, a block: "<seat name> · seed <L> · <holder row
> titles>", "Path: <the seat's path>", then the seat's key field labelled "Key
> record". `<the seat's path>` is read from mr's line: the text after
> "typed @<j> at " up to the next ", " or ";" (for seat j); if mr's line does not
> hold it, the block shows "Path: see Show details". mr's line itself, with its
> legend line (D24-E29), is under "Show details" [D24-E24]. Above the blocks
> (PROVISIONAL owed-to-brian): "A key record looks like
> `[9a6a2580/270028'/1'/0']tpubDCCa6we…`: the seed's master fingerprint, the
> path, then the extended public key (xpub; tpub on signet). Export it from the
> hardware wallet that holds the seat's seed, at the seat's path. Refugium cannot
> talk to a hardware wallet in this version." Step 3 still names no `mr` command.

Add to §8.3 step 3:

> **Other cards from these seeds** [D24-E24] (moved from step 2: walk 2 W-10,
> W-20). Below the key blocks, the title "Other Refugium cards" and the text
> (PROVISIONAL owed-to-brian): "Refugium makes every card's keys at the same
> places in each seed (the paths above). If any of these seeds has already made
> another mr1 or md1 card, the two cards would share keys, and mr refuses to mint
> this one. This version cannot take a list of your other cards: if a seed has
> made one, use a new seed for this setup." Then the tick "No other mr1 or md1
> card of mine uses these seeds" (it sets `no_other_cards_on_these_paths`). Mint
> waits for it: §8.3 Gating's Mint text gains, first, "Mint waits for your answer
> about other cards (step 3)." while it is unticked. Ticking or unticking it is
> not a change after Minted (as a consent is not, D24-E3). Step 3's path line
> call ("The path for each seat") always sends `no_other_cards_on_these_paths`
> = true, whatever the tick: without it mr refuses "the sibling question is
> mandatory: …" before it prints the paths (run at mr-codec 922027fe with the
> example's inputs, keys empty: code 1 with that line; with the attestation:
> code 1 with "create needs a key for every seat: …"). The path call mints
> nothing (API spec MD-5), so this attests nothing; only a Mint sends the tick's
> value.

### D24-E25: Step 4 before Mint (W-24, W-27, W-31 show part)

Add to §8.3 step 4:

> **The summary before Mint** [D24-E25]. Above Mint (in the action bar), the
> card "What Mint makes", from the holder's inputs only: the preset's title and
> its spending lines (step 1's, with `<D>` at the session tip); then one row per
> seat: "<seat name>", "seed <L>", "held by <holder row titles>", "key
> <fingerprint>" (the 8 hex digits inside the record's `[…]`, or "mk1 plate" for
> a plate); then each heir's card mode word; then "Mint makes one card (mr1) and
> the notes of <k> kits. Nothing is engraved and nothing is sent."
>
> **First-word checks** [D24-E25] (walk 2 W-27; PROVISIONAL owed-to-brian, a new
> gate). Under the summary, the text "Refugium cannot see your seeds, so it
> cannot check their letters. Check each seed's first word now:" and one tick per
> distinct seat letter, in seat order: "Seed <L> (<holder row titles>): its first
> word is between <first> and <last>", `<first>` and `<last>` from
> `mr_codec::seeds::block_table()`'s line for L. Mint waits until every one is
> ticked: "Mint waits until you tick each seed's first-word check." (after the
> other-cards text, before the existing key-and-node text). The ticks reset when
> the set of seat letters changes; ticking or unticking one is not a change
> after Minted.

### D24-E26: A refused Mint (W-25; §8.3 "What step 4 shows from the Outcome", code 1)

Add:

> **The refusal's lead** [D24-E26] (wording PROVISIONAL owed-to-brian). On code
> 1, above the failure lines, step 4 shows "mr refused to mint this card." and,
> for the first failure line that matches a row below, the row's text; the
> panel's own "mr refused: correct what its text names, then try again." becomes
> the row's "Correct it at step <n>, then press Mint again." (no match: both
> stay as they are). In the lead only, each role token mr names (`creator`,
> `cosignerK`, `heirK`, `helperK`, as a whole word) is replaced by "<row title>
> (<token>)"; mr's own lines stay verbatim under "Show details".
>
> | The failure line | Lead | Step |
> |---|---|---|
> | begins `role ` and contains ` lists seed ` | "<row title>'s kit lists seed <L>, but no seat uses seed <L>. Choose seed <L> for a seat at step 2, or untick it." | 2 |
> | contains `the sibling question is mandatory` | "Tick the answer about other cards at step 3." | 3 |
> | begins `seat @` and contains ` is at ` and `not at this seat's path` | "<seat name>'s key record was exported at another path. Export it again at the path step 3 shows." | 3 |
> | contains `--same-seed` | "One seed fills two seats. Choose another seed for one of them at step 2, or, in Advanced, give mr's consent at step 4." | 2 |

### D24-E27: Minted (W-26, W-29, W-30, W-31 show part, W-39, W-40)

Replace §8.3's Minted bullet (from "Code 0 with a card" up to the close question)
with:

> - Code 0 with a card: the state **Minted** [D24-E27]. In order:
>   1. The headline "Card minted" (page-title style, 28 px) with the done icon in
>      `ice`, and the line "Set <set id>, minted at block <tip height>." 
>   2. "Set id", "Card digest" and "Card" with their values (each value one
>      selectable block, D24-E30), as before.
>   3. "Who can spend, and when": step 1's lines for the preset with `<D>` at the
>      Mint's tip, each with the seat names it covers.
>   4. "To do before the first deposit", each line with the outstanding icon and
>      the text tag "To do" (never amber): first "Save the card and its kit
>      notes (below): until you do, they exist only on this screen."; then, for
>      each stdout line that begins `seat ` and contains `typed, not checked
>      against a seed` (the amber lines of draft 24), in order: "<holder row
>      titles> check <seat name> (seed <L>) with their own seed on their offline
>      computer. The command is in their kit notes (Show details)."; then
>      "Engrave the card and plates: the next step lists each kit's."
>   5. Each `warning: ` line in amber with its icon, except a line matching
>      `^warning: slot \d+ ends at epoch [\d,]+ \(height [\d,]+, ≈ after the year
>      9999\)$`, which shows only in the panel (PROVISIONAL owed-to-brian).
>   6. "Keep a copy" (Cinzel title) and the text (PROVISIONAL owed-to-brian):
>      "The file holds the card, every kit's notes and the public keys: no seed,
>      no passphrase and no names (people appear as creator, heir1 …). Whoever
>      reads it can see every address and balance of this setup, so keep it as
>      carefully as the kits. Each holder needs their own kit's part (the next
>      step shows which)." Then "Save as text file…" and the disabled "Print…"
>      with its reason, as before. After a save: "Saved to <path>." with the
>      done icon, until the next Mint.
>   7. "Show details": the panel "What mr printed" (§4.1.1), its legend lines
>      (D24-E29), then the placeholder legend (below).
>
>   The save dialog starts at `kit-notes-<set id>.txt` in the home directory
>   (W-40) and asks before replacing a file, as before. Closing Refugium with a
>   Minted card not saved asks the close question, as before.
>
> **Placeholder legend** [D24-E27] (under the panel; one line per placeholder
> the panel's text contains, in this order; wording PROVISIONAL owed-to-brian):
> "A word in capitals in a command is a placeholder: put the value in its place
> before running it." then: "MR1_CARD: this card's strings, as Card shows
> them."; "THEIR_SEED, THEIR_OWN_SEED, THEIR_SEEDS, SEEDS, SEEDS_YOU_HOLD: the
> holder's own seed words, typed only on their offline computer, never on this
> one."; "THEIR_KIT_PLATES, THEIR_KIT_MK1_PLATES: the mk1 plates in that
> holder's kit, one quoted value each (their kit notes list them)."; "KEY_1,
> KEY_2, …: the key record or mk1 plate of each seat, one quoted value each.";
> "THEIR_KIT_SEAT_CHECKS: the `--seat-check` lines their kit notes give, each with
> its flag."; "THEIR_KIT_SEAT_LINES: the lines beginning `seat key:` in their kit
> notes, or better the name of their kit notes saved as a file."; "HEIGHT, TIME:
> the chain tip's height and time when the command is run."; "LEAD: how long
> before a deadline you want to receive (for example 1y)."

### D24-E28: Step 5 (W-41; §8.3 "What step 5 shows")

Replace "What step 5 shows" (keep its line ranges as the source) with:

> **What step 5 shows** [D24-E28]. From the same lines (`kit ` up to `closing
> checklist:`), one card per kit, in mr's order. A kit starts at a line
> `kit <token> (<role>):` and runs to the next such line or the end; inside it,
> `  ms1 plates: seed <L>[, <L>…]`, `  mk1 plates: seat @<j>[, @<j>…]` and `
> sealed in a tamper-evident bag: …` are read; every other line of the kit is its
> notes. A card shows: the title "<row title>'s kit" (Cinzel 19 px), the role
> label, a "SEALED" tag when the sealed line is there, then the plate tiles: one
> silver `mr1` tile (each kit holds the card), one brass `ms1` tile per seed
> letter, one blue `mk1` tile per seat (labelled with the seat's name), then
> "<n> plates: 1 card, <a> seed plate(s), <b> key plate(s)", then "Show this
> kit's notes" (the notes, verbatim). Above the cards: "Plates to engrave:
> <total>" (the sum of the kits' counts plus the extra plates of mr's line `<k>
> kit mk1 plates + <e> extra plates`). Below them, the existing mk1 note, then
> "Before the first deposit, every item of the closing checklist must be done."
> and "Show the closing checklist" (the checklist lines, verbatim). A kit block
> that does not read as above shows its lines verbatim in a plain card titled
> "Kit". The line "<token>: <name>" above the kits goes (the cards carry names).
> **Step 5's bar** [D24-E28]: "Back to Check, then mint the card", "Save as text
> file…" (the same save as step 4's) and the text "Create ends here in this
> version: engraving, the closing sitting, signer registration and the first
> address are not part of it." (PROVISIONAL owed-to-brian.)

### D24-E29: Legend lines name real fields (W-21, W-39; §4.1.1 "Where mr names a flag")

Add:

> On Create's steps 3 and 4 before Minted the `--keys` line reads "`--keys` is
> the Key record field of each seat at step 3." On create's Minted state the
> lines read: "`--keys` (in the kit notes): the mk1 plates or key records each
> holder gives `mr` at their own kit."; "`--seat-check` (in the kit notes): the
> seat-check values each holder's kit notes give."; "`--digest` (in the kit
> notes): this card's digest, shown above."; "`--set-id` (in the kit notes): this
> card's set id, shown above."; `--seeds` keeps its Minted line. Restore keeps its
> lines. [D24-E29] (wording PROVISIONAL owed-to-brian)

### D24-E30: Selectable text (W-42; §5.5, framework §3 row "§5.5 keyboard operation")

Add to §5.5:

> **Selectable text** [D24-E30] (Brian 2026-10-21: "text on screen must be
> selectable for copy and paste"). Every value (set id, digest, card strings,
> key records, paths, heights, amounts, addresses), every summary block, every
> notice (amber or done), every refusal and mr's panel text is selectable and
> copyable with the mouse and the keyboard. Titles, intros, labels, hints and
> button texts are not (PROVISIONAL owed-to-brian: the scope). A selectable
> block is one read-only text input holding all its lines: one Tab stop per
> block, never one per line (walk 1 I-1), with the focus ring while focused; the
> page keeps a focused block in view (as the panel does today). Tab and
> Shift+Tab leave a focused block like any control.

Framework addendum §3, row "§5.5 keyboard operation": append:

> Selectable text is a read-only `TextInput` (Slint 1.18.1 gives a `TextInput`
> a Tab stop whenever it is enabled, read-only or not, and offers no
> `focus-on-tab-navigation` on it), one per block (UI §5.5 [D24-E30]).

### D24-E31: Modifier keys cannot stick (W-38; §5.5, framework §3)

Add to §5.5:

> **Modifier keys** [D24-E31]. Refugium keeps Slint's Shift, Control, Alt and
> Meta state equal to the system's: whenever the window reports a change of the
> held modifiers, any modifier Slint holds as pressed that the system reports
> released is released in Slint. Why: walk 2 W-38 (after one Shift+Tab, Tab ran
> backwards, clicks extended selections and the wheel stopped scrolling until
> restart): Slint 1.18.1 learns modifiers only from key events and never from
> the window's modifier report, so a Shift release that does not reach the
> window (an input method takes it) leaves Shift held.

---

## 3. Decisions (code anchors, every edge case)

PROVISIONAL items are marked **P-n** (owed-to-brian; a FOLLOWUPS entry
`walk2-fix-provisional` lists them with their switches, status owed-to-brian).

### Node and cookies (group c, a)

1. **W-2/W-33 layout.** In `crates/mr-gui/ui/round/node.slint` `NodeForm`
   (L101-165): replace `HorizontalLayout { alignment: center; VerticalLayout {
   max-width: 720px …` with a column whose `width` is `min(720px, root.width -
   64px)` and `x` centres it; every `Note`/state text uses `wrap: char-wrap` for
   paths and the challenge (a `Text` with `char-wrap` has no minimum width,
   `items/text.rs` around L690). `ShownValue`'s value (L56-61) uses Plex Sans for
   "Cookie file" (`Sign in with` is a choice label, D24-E19); the Address value
   stays mono. Add `in property <bool> standalone: true;` to `NodeForm`
   (Restore embeds it with `standalone: false`).
2. **W-6/W-2 challenge.** `NodeBridge.challenge` moves into a `Disclosure`
   (new component, section "W-21" below) under the state text. Above the fields:
   `Note { text: "Network: signet"; }` (**P-4**).
3. **W-33 status bar.** `ui/shell.slint` `Footer` (L153-215): the
   `if root.round && NodeBridge.show-retry` block (L200-215) gets `&&
   ShellBridge.route != Route.node`. The footer's state label (L176-181) uses
   Plex Sans 14 px weight 500.
4. **W-1 U1 split.** `refugium-node/src/core.rs` L67: `Failure::CookieUnreadable`
   becomes `CookieUnreadable { missing: bool, error: String }`; set in
   `refugium-node/src/http.rs` L88-90 and L317 from the `io::Error`
   (`missing = e.kind() == ErrorKind::NotFound`, `error = e.to_string()`), and in
   `fake.rs` L218 as `missing: true, error: String::new()`. `reply.rs`: `Reason::U1
   { path }` becomes `U1 { path }` (missing) and new `U1a { path, error }`;
   `Reason::text()` (L72-78) returns the whole texts of D24-E15 for U1 and U1a
   (not wrapped in "Refugium cannot reach … Press Retry …"); `reason_text()`
   (L46) keeps returning U2 to U7's reasons unchanged; for U1 it returns "there
   is no cookie file at <path>" and for U1a "it cannot read the cookie file
   <path> (<error>)" (used only where a caller splices a reason; `text()` is what
   every screen shows). Row R12
   (`reply.rs` L201) maps both. Where a check names the cookie at check 1
   (`checks.rs`), same mapping. Windows: the text is the same (the file name
   `signet/.cookie` is spelled with `/`; P-1 notes it).
   *Advice lens, each case:* (a) Core stopped, default datadir → "start it with
   -signet, then press Retry" → Retry's Connect resolves the default again
   (`node.rs` L454-456) and finds it: Synced. (b) Core running with
   `-datadir=X` → user enters `X/signet/.cookie`, presses Connect: Synced. (c)
   `-rpccookiefile=/abs/f` → enters `/abs/f`: Synced; relative `f` → Core
   writes `X/signet/f`; the text says "the file its `-rpccookiefile` names",
   which for a relative name is under the network folder: P-1 records that the
   text does not spell that out (a holder who set a relative name knows where).
   (d) `-rpcpassword` → no cookie: the text says so and that only cookie sign-in
   exists (FOLLOWUPS `gui-rpc-user-password-signin`). (e) Core running mainnet
   only → no `signet/.cookie`: "start it with -signet". (f) file exists,
   unreadable (another user, mode 0600) → U1a: "Run Refugium as the user that
   runs Bitcoin Core" works on Core 26.0 to 31.1 (`-rpccookieperms` is 28.0+ so
   not named). (g) the text is shown on Balance/Receive/Send in place of amounts
   too: "on the Node screen, put in Cookie file" tells them where; those screens
   already show "Connect to your node" (`NodeActions`, node.slint L87-96).
5. **W-3 Connected.** `refugium-node/src/node.rs`: new `pub fn connected_line(&self)
   -> Option<String>`: `Some` only while `state == Synced` and `version()` and
   the latest Connect's tip exist, formatted with `crate`'s version split as
   `NodeState::TooOld` does (`node.rs` L176-180) and `mr_codec::tip::fmt_int`.
   `NodeBridge` gains `connected-line: string`, `return-label: string`, callback
   `continue-on()`. `refugium-view/src/app.rs`: `AppView` gains `node_return:
   Option<Route>`; `navigate(Route::Node)` from any route other than `Node`
   stores the current route; `node_return()` returns it or `Route::Start`. The
   start-up try's `navigate(Route::Node)` (`node_screen.rs` L228-234) runs from
   Start, so it stores Start. Labels (P-2): Start → "Continue to the start
   screen"; CreateSetup → "Continue to Create a setup"; Restore → "Continue to
   Open a setup from its plates"; Balance → "Continue to Balance"; RoundReceive
   → "Continue to Receive"; Send → "Continue to Send"; any other route → "Continue
   to the start screen" and goes to Start. Focus: in `NodeForm`, `changed
   NodeBridge.synced => { if (NodeBridge.synced && root.standalone) {
   continue-button.focus(); } }`. Create's and Restore's entries survive the
   round trip (their models live in `create_round.rs` L77 /
   `restore_round.rs` controllers, created once; Back to start does not reset
   them: `app.rs` L89-92 only changes the route).
6. **W-34 remembered paths.** New module `refugium-node/src/cookie_paths.rs`
   (or `refugium-view/src/node_paths.rs` if the config-folder helper is there:
   reuse `refugium_view::restore::scan_record::record_path`'s folder rule by
   moving the folder part into `pub fn config_dir(os, env) -> Option<PathBuf>`
   and keeping `record_path` = `config_dir(..)?.join(RECORD_FILE)`). Constants:
   `COOKIE_PATHS_FILE = "cookie-paths"`, `COOKIE_PATHS_HEADER = "refugium cookie
   paths 1"`. API: `read(dir) -> Vec<String>` (missing file, unreadable, wrong
   header → empty); `remember(dir, path: &str) -> Result<(), String>` (skip when
   it contains `\n` or `\r`; move to top; write `.tmp`, rename; create the folder
   if missing); `forget(dir, path)`. A wrong header is treated as empty and the
   next `remember` rewrites the file with the header and that one path.
   Resolution, in `mr-gui/src/node_screen.rs` `resolve_default` (L85-87):
   `remembered.iter().find(|p| exists(p))`, else
   `cookie::default_cookie_file`'s first existing candidate (split that function
   so "which exists" is separate from "fallback"), else `remembered.first()`,
   else the system fallback. `finish_connect` (node.rs L484) → on Synced the
   controller calls `remember` with the ticket's `cookie_file` (as a string via
   `to_str()`; a non-UTF-8 path is skipped). Node screen list (P-3): rows for
   remembered paths ≠ field text; "Use this file" calls `edit-cookie(path)`;
   "Forget" calls `forget` then refreshes. Both buttons disabled while a job
   runs (as the fields, §4.2.1 "One Core job at a time"). First-run line (P-5):
   shown when the start-up try's path came from the system default with no
   remembered path and the state is `NotReachable(U1)`; `NodeBridge.first-run:
   bool`.

### Create frame, look and steps

7. **W-37 numerals.** `refugium-view`: add `pub fn roman(n: u8) -> &'static str`
   (1..=9 → "I".."IX"; reuse the array of `wizard/step.rs` L59-61) and
   `create::RailItem.numeral` / restore's rail item likewise. `CrRail` and
   Restore's rail struct gain `numeral: string`; `create.slint` L571 and
   `restore.slint` L357 use `numeral: r.numeral`. Kicker strings:
   `format!("STEP {} OF IX", roman(n))` and `"STEP {} OF VI"`; spoken
   `format!("Step {n} of 9")` / `of 6` via `accessible-label`.
8. **W-36 type.** `ui/theme.slint` adds tokens `caption: #8FA8C8`,
   `title-size: 34px`, `card-title-size: 19px`, `kicker-spacing: 2.2px`,
   `title-spacing: 1.4px`, `card-title-spacing: 0.6px`. New components in
   `ui/round/parts.slint`: `PageHead { kicker, title, intro }` (Kicker, Heading
   34 px, intro with `line-height-factor: 1.55`, `max-width: 680px`),
   `CardTitle`. Replace `Section` (create.slint L247-249), restore's/balance's/
   send's/node's titles with `PageHead` (Balance, Send, Node: no kicker, no
   intro text change: their current intros stay). `Mono` (create.slint
   L240-245) is used only for values. `GuardedField` gains `in property <bool>
   mono: true;` (font-family switch); step 2's Name field sets `mono: false`.
   `tests/fonts.rs` walks the round screens too (font recon: today it skips
   them).
9. **W-35/W-4 preset cards.** Reuse `PresetCard` (wizard/parts.slint L408-470)
   restyled to D24-E22 (padding 22, border `control-edge` at rest, glow: a
   `drop-shadow-blur: 28px; drop-shadow-color: #7CC4FF38;` on the selected card;
   drop the mono slug line L449-453). Data: new
   `refugium_view::create::round_presets(level, dating) -> Vec<PresetView>` built
   like `fixtures::wizard::presets()` (L126-162) but with the blurbs of D24-E22,
   `dating` from the session tip (`Node::session_tip()` → `format::Tip { height:
   blocks as i64, time: mediantime as i64 }`), and the `-tr` cards in Advanced.
   `CrPreset` gains `title`, `blurb`, `lines: [WizLine]`, `note`. Mode switch:
   wrap the ModeTabs (create.slint L265-282) in the pill group of D24-E22.
10. **W-11 pills.** `ModeTab` (wizard/parts.slint L154-205) gains `in property
    <bool> framed: false;` → at rest `background: Theme.panel; border-width:
    1px; border-color: Theme.control-edge;` Used framed by step 2's role pills,
    card-mode pills, seat pills and step 1's slot-table pills.
11. **W-19/W-23 action bar.** In `CreateScreen` (create.slint L588-673): a
    `VerticalLayout` of `page` (stretch) and `ActionBar` (height 72px). Bar
    contents per D24-E21; `CreateBridge` gains `back-label`, `next-label`,
    `next-enabled`, `next-reason`, and step 4's Mint moves into the bar. The
    stacked narrow layout keeps the bar at the bottom. Remove `Continue`
    (L251-259) uses. Keyboard order: page content first, then the bar.
12. **W-28 rail status.** `WizStepState` (wizard/parts.slint L35) gains
    `attention`; `RailBody` (L229-255) shows `WizIcons.warning` in `amber` after
    the title for it; `RailStep`'s `state-words` gains "needs attention". The
    model: `CreateModel::rail()` (create/mod.rs L918) returns `status:
    Option<Status>` per D24-E21's rules; add field `card_cleared: bool` set in
    `clear_card` (L446) when `minted.is_some()`, cleared in `finish_mint` on
    Minted. The rail passes current + status (current wins the disc; the icon
    follows the status).
13. **W-7/W-11 first row.** `CreateModel::new()` (L407) adds one row with
    `role: Some(Role::Creator), number: 1` (do not call `changed`). Tokens stay
    as D24-E4. Removing that row is allowed (it is a row like any other).
14. **W-8 seat names.** `refugium_view::create::seat_name(preset_wsh: &str, j:
    usize) -> String` per D24-E23's table; unknown → "Seat <j+1>" (unreachable
    with the three presets). `create_round.rs` L687, L690 labels use it.
15. **W-15/W-16 seat pickers.** `CreateModel::set_seat_letter(seat, text)`
    (L739) becomes `choose_seat_seed(seat, letter: char)`; the text field and
    `LETTER_REFUSAL` go. Unticking a kit letter that seats use: those seats'
    choice becomes none, their key fields clear (as a letter change does,
    "Key fields after a change"), and the step 2 notice of D24-E23 shows.
    `step2_complete` (L795) adds "every ticked letter fills a seat" and every
    row has a role. The gate texts of D24-E23 are new constants in
    `create/texts.rs`. Guided disables a letter used by another seat (D24-E23).
16. **W-13 glance card**, **W-17 card modes**, **W-18 row titles**: as D24-E23;
    `CrRow` gains `title` (computed in `create_round.rs` `rows()`, L623-680) and
    `mode-line`; the token is no longer drawn (create.slint L324 goes).
17. **W-10/W-20 sibling move.** `SIBLING_TICK` becomes "No other mr1 or md1
    card of mine uses these seeds"; drawn at step 3; `mint_gate` (L1059) checks it
    first. `set_sibling_tick` (L781-786) today calls `self.changed(true)`, which
    clears a minted card and the path line: it stops calling `changed` and only
    bumps `generation` (so a Mint started before the tick changed shows no
    result, STOP 8's defence). `run::Inputs::request` (create/run.rs L65-89, L72) sets
    `no_other_cards_on_these_paths = true` when its `keys` argument is false (the
    path call) and `self.sibling` when true (the Mint), per D24-E24 (probe: without
    it the path call gives the sibling refusal, not the paths).
18. **W-21 step 3.** `PathLine::Paths` (mod.rs L205-228) gains `per_seat:
    Vec<Option<String>>` parsed per D24-E24 from the line; `create.slint` Step 3
    (L414-447) draws seat blocks; `path-text` goes into a `Disclosure` with its
    legend (Create context, D24-E29).
19. **W-24/W-27 step 4.** `CreateModel` gains `summary(&self, dating) ->
    Summary` and `word_checks: BTreeMap<char, bool>` (reset when the seat
    letter set changes), `tick_word_check(letter)`; `mint_gate` order: other-
    cards text, word-check text, then the existing texts (`mint_waits`, job
    line).
20. **W-25 refusal lead.** `refugium_view::create::refusal_lead(shown_lines,
    names) -> Option<(String, u8)>` per D24-E26's table (first matching
    failure line); tokens → "<row title> (<token>)" by whole-word replace in the
    lead only. `Shown::continue_reason` (mr_panel.rs L262) is overridden by the
    row's "Correct it at step <n>, then press Mint again." when a row matches.
21. **W-26/W-29/W-30 Minted.** `MintedView` (mod.rs L230-244) gains
    `to_dos: Vec<String>`, `spend_lines`, `warnings: Vec<String>` (filtered),
    `tip_height`. The amber block (`create.slint` L489) goes; to-dos use
    `LineRow` with `WizTone.outstanding` and tag "To do". The panel moves into a
    `Disclosure` with `PlaceholderLegend` (new function in `mr_panel.rs`:
    `placeholder_legend(text) -> Vec<&'static str>`, D24-E27's lines whose
    placeholders occur as whole words).
22. **W-39/W-40 save.** `SAVE_DEFAULT_NAME` becomes a function
    `save_default_name(set_id) -> String` = `format!("kit-notes-{set_id}.txt")`;
    `save_dialog_path` (L1314) uses the kept card's set id. `SaveResult::Saved`
    makes `create_round.rs` set `saved_line = format!("Saved to {}.", path)`;
    cleared by the next Mint job's start.
23. **W-41 step 5.** `Step5` (mod.rs L248-257) gains `kits: Vec<KitCard>`
    (title, role, sealed, ms1 letters, mk1 seats, notes, count), `total`,
    `unparsed: Vec<Vec<String>>`; parsing per D24-E28 in `CreateModel::step5`
    (L1349). `tokens` goes.

### Show details, selectable text, keyboard

24. **Disclosure.** New `ui/round/parts.slint` `Disclosure { in property
    <string> label-closed: "Show details"; label-open: "Hide details"; in-out
    property <bool> open; @children }`: a framed IceButton row (accessible role
    button, `accessible-expandable: true`, `accessible-expanded: open`) and the
    children under it when open. Open state lives in the Rust model per
    disclosure id (so a content change can close it, D24-E20).
25. **W-42 selectable blocks.** Extend `SelectableText` (round/parts.slint
    L179-206) with `font-family`, `color`, `font-weight`, `wrap` properties.
    New `SelectableNotice` (amber icon + `SelectableText` in `amber`, layout as
    `ActionNotice`, widgets.slint L65-89) and `DoneNotice` (ice check icon).
    Every `ActionNotice` on a round screen becomes `SelectableNotice`; values use
    `SelectableText` (one per value). The kit card's tiles, titles, glance and
    summary labels stay `Text`; each summary card (step 2's glance, step 4's
    "What Mint makes", Minted's "Who can spend" and "To do", each kit card)
    keeps its rows as layout and gets a "Copy" button (spoken "Copy <card
    title>") that copies the card's plain text, its rows joined by line breaks,
    through `RoundBridge.copy`; that keeps Tab stops low (P-18).
26. **W-38 modifier resync.** New `crates/mr-gui/src/winit_filter.rs`: one
    filter per window registered once, holding a `Vec<Box<dyn FnMut(&Window,
    &WindowEvent) -> EventResult>>`; `child.rs` `arm_first_frame_signal` (L71-108)
    adds its closure to it instead of calling `on_winit_window_event` itself. New
    `crates/mr-gui/src/modifiers.rs`: `pub fn releases(now:
    winit::keyboard::ModifiersState) -> Vec<slint::platform::Key>` (pure: when
    `now` lacks SHIFT, `Key::Shift` and `Key::ShiftR`; CONTROL, `Key::Control`
    and `Key::ControlR`; ALT, `Key::Alt` and `Key::AltGr`; SUPER, `Key::Meta` and
    `Key::MetaR`; in that order) and `install(window)`, whose filter on winit's
    `WindowEvent::ModifiersChanged(m)` dispatches
    `slint::platform::WindowEvent::KeyReleased { text: key.into() }` for each key
    of `releases(m.state())` through `window.dispatch_event`, then returns
    `EventResult::Propagate`. It keeps no state: a release of a key Slint does not
    hold changes nothing (`input.rs` L415-436), so it may send releases freely.
    It never synthesises a press. Installed for the UI window in
    `main`/`shell::install` after the window exists. Diagnostics: none (no key
    logging).

---

## 4. Test cases (names, place, expected)

Every row is a test function of that exact name; RED first. "fixture" = the
example of §8.3 (records REC0/REC1, bacon=B, zebra=P) unless said.

Node (`crates/refugium-node/tests/`, `crates/mr-gui/tests/node_screen.rs`):

1. `w1_u1_missing_text` (refugium-node `replies.rs`): a fake whose cookie read
   fails NotFound at `/x/signet/.cookie` → state text equals D24-E15's U1 text
   with `<path>` = `/x/signet/.cookie`, exactly.
2. `w1_u1a_unreadable_text`: read fails PermissionDenied with error
   `Permission denied (os error 13)` → U1a text, exactly.
3. `w1_u1_after_connect_row_r12`: Synced, then the file vanishes before a Balance
   read → Node not reachable with the U1 text.
4. `w1_http_maps_io_kind` (refugium-node `http.rs` unit): NotFound → `missing:
   true`; a directory path (EISDIR) → `missing: false`.
5. `w2_node_column_same_width` (mr-gui `node_screen.rs`): window 1890×1000;
   before Connect (U1 state) and after a scripted Synced Connect, the Cookie
   file field's x and width are equal (±0.5 px) and width = 720; at 600×800
   width = 536.
6. `w33_footer_no_text_on_node_screen`: U1 state, route Node → footer shows
   "Node not reachable" and no state text, no footer Retry; route CreateSetup →
   footer shows the text and Retry.
7. `w3_connected_line`: scripted Connect version 310100, tip 327410 → line
   "Connected to Bitcoin Core 31.1 on signet, synced to block 327,410."; button
   "Continue to the start screen" focused (the focus ring surrounds it).
8. `w3_continue_returns_to_create`: from CreateSetup step 3 press "Connect to
   your node", Connect Synced, press Continue → route CreateSetup, step 3, key
   field text kept.
9. `w3_restore_form_no_continue`: Restore step 1 Synced → the Connected line
   shows, no "Continue to …" button.
10. `w6_challenge_in_details`: Synced on Core 31.1 fake → "Signet challenge: …"
    not visible until "Show details" is pressed, then visible.
11. `w34_remember_on_synced` (unit on `cookie_paths`): empty dir; remember
    `/a/.cookie`, then `/b/.cookie`, then `/a/.cookie` → file text
    `refugium cookie paths 1\n/a/.cookie\n/b/.cookie\n`.
12. `w34_bad_header_rewritten`: file `hello\n/x\n` → `read` = []; remember `/y`
    → `refugium cookie paths 1\n/y\n`.
13. `w34_line_break_not_written`: remember `"/a\n/b"` → file unchanged/absent.
14. `w34_resolution_order`: remembered [`/r1` (absent), `/r2` (exists)], system
    default exists → `/r2`; remembered [`/r1` absent], default absent → `/r1`;
    none remembered, default absent → system fallback.
15. `w34_list_use_and_forget` (mr-gui): remembered [`/r1`, `/r2`], field `/r1`
    → list shows `/r2` only; "Use this file" → field `/r2`, note "Not used until
    you press Connect." when Synced; "Forget" → file no longer holds `/r2`, no
    Connect ran (fake call count 0).
16. `w34_first_run_line`: no remembered file, default absent → the first-run
    line of D24-E17 shows; with a remembered path → it does not.

Create (`crates/refugium-view/tests/create_round.rs`,
`crates/mr-gui/tests/create_round_behaviour.rs`, `round_screens.rs`):

17. `w37_rail_roman`: rail discs read I..IX (Create) and I..VI (Restore); the
    spoken label of step 2 is "Step 2, People and roles, current step"; kicker
    "STEP II OF IX" with accessible label "Step 2 of 9".
18. `w36_round_fonts`: `fonts.rs`'s face check over node, create steps 1-5,
    restore, balance, send: every text from its own face; no `Text` with family
    Plex Mono whose text is a label in D24-E19's non-value list (assert by the
    element ids of: step 2 row title, role pills, footer state, "Cookie file"
    value).
19. `w35_preset_cards`: step 1 Guided shows 3 radio-button nodes titled "Owner
    and heir", "2-of-3 and heir", "3-of-5 and two heirs"; selecting one sets
    `accessible-checked` on it only; no session tip → line "Your heir: from block
    1,260,000"; session tip 327,424/1792634352 → "Your heir: from block
    1,260,000, about Oct 2042"; 3of5 → "Heir 1 alone: 409 days after each
    deposit".
20. `w6_mr_text_in_details`: mr's description, privacy note and heir-1 note are
    absent until step 1's "Show details", then present verbatim.
21. `w4_unselected_card_has_frame`: render step 1, the unselected card's border
    pixel colour equals `control-edge` #5F80AE.
22. `w7_first_row_creator`: new Create → one row, role Creator, title "Creator".
23. `w18_row_title_live`: set name "L" → title "L"; "Liz" → "Liz"; clear →
    "Heir 1" for an heir row.
24. `w8_seat_names`: owner-heir → "Owner", "Heir"; 2of3-heir → "Key 1 of 3".."Key
    3 of 3", "Heir"; 3of5-2heirs → "Key 1 of 5".."Key 5 of 5", "Heir 1", "Heir 2";
    no "Seat @" text on steps 2-4 outside a details panel.
25. `w16_seat_picker_from_kits`: Brian ticks B, Liz ticks P → Owner's pills "B ·
    Brian", "P · Liz"; choose Owner B, Heir P → `seat_map` "B,P".
26. `w16_unused_kit_letter_blocks`: Liz also ticks O → Continue disabled with
    "Seed O in Liz's kit fills no seat: choose it for a seat, or untick it."
27. `w15_no_letter_typing`: no text input on step 2 except Name fields.
28. `w16_guided_letter_once`: Guided, Owner B → Heir's pill B disabled with
    "Seed B already fills Owner. In Guided each seat has its own seed.";
    Advanced → enabled.
29. `w28_untick_clears_and_notifies`: keys pasted for both seats; Brian unticks B
    → Owner's seed none, Owner's key field cleared, step 2 notice "This change
    cleared the key record of Owner at step 3. Paste it again there."; rail step
    3 shows "needs attention" after B is ticked and chosen again (Cleared text
    present).
30. `w28_rail_done_states`: preset chosen → step 1 done; step 2 complete → done;
    both keys and the other-cards tick → step 3 done; Minted → step 4 done; a
    step 1 change after Minted → step 4 needs attention.
31. `w17_card_mode_lines`: heir row Sealed → Sealed line of D24-E23 exactly;
    Open → Open line.
32. `w10_letter_table_hidden`: the 16 table lines are absent until "Show the
    letter table".
33. `w20_sibling_on_step3_gates_mint`: keys in, node Synced, tick unticked → Mint
    disabled with "Mint waits for your answer about other cards (step 3)."; tick
    it → that text gone.
33b. `w20_path_call_attests` (real `api::create`, fixture, keys empty, tick
    unticked): step 3 shows the two paths (not the sibling refusal); the path
    request has `no_other_cards_on_these_paths == true`; a Mint request with the
    tick unticked has it `false`.
33c. `w20_untick_keeps_card`: Minted, untick → card, step 5 and keys stay.
34. `w21_step3_paths_per_seat`: fixture → Owner block "Path: m/270028'/1'/0'",
    Heir "Path: m/270028'/1'/1'"; mr's `mr: create needs a key for every seat:`
    line absent until "Show details"; legend reads "`--keys` is the Key record
    field of each seat at step 3."
35. `w21_path_unparsed_fallback`: a path line without "typed @1 at " → Heir
    block "Path: see Show details".
36. `w24_summary_before_mint`: fixture → summary rows "Owner", "seed B", "held by
    Brian", "key 9a6a2580"; "Mint makes one card (mr1) and the notes of 2 kits.
    Nothing is engraved and nothing is sent."
37. `w27_word_checks_gate`: fixture → ticks "Seed B (Brian): its first word is
    between avoid and cable" and "Seed P (Liz): its first word is between useless
    and zoo"; Mint disabled with "Mint waits until you tick each seed's
    first-word check." until both ticked.
38. `w27_wrong_letter_fails_holder_check` (refugium-view, test-only seeds
    allowed): mint with seat map `C,P` (bacon is B) → then
    `mr_codec::api::verify` with bacon's words on the card and REC0/REC1 keys →
    `code() != 0`. If it returns 0, STOP: D24-E23's "refuses it" sentence is
    wrong.
39. `w25_refusal_lead_role_letter`: an `Outcome` whose failure line is mr's
    `role heir1 lists seed P, which no seat of this card uses …` with heir1
    named Liz → lead "Liz (heir1)'s kit lists seed P, but no seat uses seed P.
    Choose seed P for a seat at step 2, or untick it." and reason "Correct it at
    step 2, then press Mint again."; mr's line verbatim under details.
40. `w25_refusal_lead_unknown`: any other failure → "mr refused to mint this
    card." and the old REFUSED_REASON.
41. `w29_minted_headline_and_todos`: fixture Mint → "Card minted"; to-do lines:
    "Save the card and its kit notes (below): until you do, they exist only on
    this screen.", "Brian check Owner (seed B) with their own seed on their
    offline computer. The command is in their kit notes (Show details).", the
    same for Liz/Heir/P, then the engrave line; none drawn amber (no amber icon
    in the to-do list).
42. `w39_slot_end_warning_filtered`: the line `warning: slot 0 ends at epoch
    7,610 (height 499,988,960, ≈ after the year 9999)` is not in the summary and
    is in the panel; any other `warning:` line is in the summary.
43. `w30_placeholder_legend`: Minted fixture → the legend holds the lines for
    MR1_CARD, THEIR_SEED…, THEIR_KIT_PLATES…, KEY_1…, THEIR_KIT_SEAT_CHECKS,
    THEIR_KIT_SEAT_LINES, HEIGHT/TIME, LEAD exactly when those words occur in
    the panel (assert presence for the walk's printout, `rewalk-kit-notes.txt`
    as fixture text).
44. `w40_save_default_name`: Minted set `c28a084c0fcb06a1` → dialog path
    `<home>/kit-notes-c28a084c0fcb06a1.txt`.
45. `w39_saved_line`: Save → "Saved to <home>/kit-notes-c28a084c0fcb06a1.txt.";
    next Mint job start → gone.
46. `w41_kit_cards`: fixture → 2 cards: "Brian's kit" (Creator; tiles mr1, ms1
    B, mk1 Heir; "3 plates: 1 card, 1 seed plate(s), 1 key plate(s)") and "Liz's
    kit" (Heir, SEALED; mr1, ms1 P, mk1 Owner); "Plates to engrave: 6"; notes
    hidden until "Show this kit's notes".
47. `w41_unparsed_kit_verbatim`: a kit block lacking `ms1 plates:` → a "Kit"
    card with its lines verbatim.
48. `w19_action_bar_visible`: at 1512×1230, 720×1080 and 360×560 on every step,
    the bar's Continue (or Mint) lies inside the window without scrolling.
49. `w23_back_button`: step 3 → "Back to Who holds each seat?" opens step 2,
    entries kept.

Selectable text and keyboard (`crates/mr-gui/tests/round_screens.rs`,
`keyboard.rs`):

50. `w42_values_selectable`: Minted → set id, digest, each card string and each
    to-do notice is a read-only text input; select-all + copy on the set id puts
    `c28a084c0fcb06a1` on the clipboard (the test clipboard hook).
51. `w42_tab_stops_bounded`: Minted at 1512×1230 → Tab from the first control of
    step 4 reaches "Save as text file…" in at most (number of controls + number
    of selectable blocks on the page) presses, and the panel counts as 1 when
    "Show details" is open (extends `walk1_i1_one_stop_per_panel`).
52. `w38_releases_pure` (unit, `modifiers.rs`): `releases(ModifiersState::empty())`
    = [`Key::Shift`, `Key::ShiftR`, `Key::Control`, `Key::ControlR`, `Key::Alt`,
    `Key::AltGr`, `Key::Meta`, `Key::MetaR`] in that order (Slint's modifier keys,
    `i-slint-core` `input.rs` L418-425); `releases(ModifiersState::SHIFT)` is the
    same list without `Key::Shift` and `Key::ShiftR`; `releases(SHIFT | CONTROL |
    ALT | SUPER)` is empty.
53. `w38_stuck_shift_recovers` (headless): dispatch KeyPressed Shift, Tab
    (pressed/released), and no Shift release → the next Tab moves backwards
    (proves the stuck state); dispatch each key of `releases(ModifiersState::empty())`
    as KeyReleased (what the filter does) → the next Tab moves forward, a click in the panel text
    does not extend the selection (anchor = click position), and a wheel event
    scrolls vertically.
54. `w38_filter_chains_first_frame` (unit on `winit_filter`): two handlers
    registered → both run for one event, in order.

Existing pins to update in the same commits (RED/GREEN): the U1 texts in
`crates/refugium-node/tests/checks.rs` L60, `replies.rs` L52,
`crates/mr-gui/tests/node_screen.rs` L233, `round_screens.rs` L2278, L2325;
"Seat @j's seed letter"/"key record" in `create_round_behaviour.rs` and
`round_screens.rs`; `SIBLING_TICK`, `LETTER_HINT`, `kit-notes.txt`, "Export each
seat's key at this path", "`--keys` is the field Plates and key records." in
`refugium-view/tests/create_round.rs`, `create_round_behaviour.rs`,
`round_fields.rs`, `mr_panel.rs` (Restore's line stays). New goldens: node
(before/after Connect), create steps 1-5 (fixture), at 1x/1.5x/2x
(`tests/screenshots.rs`).

The plan must also run, before the build is offered: the gate of the repo's CI
(every job, `cargo nextest run --locked`, clippy, fmt, deny), and Brian's live
check of W-38 on his Hyprland + fcitx5 session (the headless test proves the
mechanism, not the input method).

---

## 5. Excluded design-question findings

| Finding | Design question | Why excluded | What this PR still does |
|---|---|---|---|
| W-14 | `coordinator/status/design-q-cold-seat-derivation.md` (cold seats from one seed, BIP-85) | the meaning of letters and who holds which seed depends on that ruling | nothing for W-14; W-9's help text speaks only of letters, and W-16's picker shows holders, both neutral to the ruling |
| W-31 (choice part) | `coordinator/status/design-q-heir-deadline-choice.md` (choose the heir's date, older vs after) | a new Guided input and a preset change | the show part only: the heir's opening (block and date) on the preset card, in step 4's summary and in Minted (D24-E22, E25, E27) |

---

## 6. Risks and one-PR verdict

**Verdict: one PR is unsafe at this size; split into three PRs, in order:** (1)
Node and keyboard, W-1, W-2, W-3, W-33, W-34, W-38, W-42 (with W-12/W-32 closed);
(2) Create look and flow, W-4, W-5, W-7..W-11, W-13, W-15..W-20, W-22, W-23,
W-27, W-28, W-35..W-37; (3) plain summaries, W-6, W-21, W-24..W-26, W-29..W-31,
W-39..W-41.

Risks:

- **W-38's cause is inferred, not reproduced.** The resync removes every path by
  which Slint can keep a modifier the system released, whatever ate the release;
  if Brian's live check still shows the symptom, the cause is elsewhere (focus
  trapped in a text input) and the build STOPs with the live notes.
- **Selectable values add Tab stops.** Bounded per block (test 51), but a long
  Minted page gains several; P-18's "Copy" buttons on summaries keep it modest.
- **Parsing mr's lines** (step 3 paths, step 5 kits, Minted's `seat ` lines):
  every parse has a verbatim fallback (tests 35, 47) and mr's full text stays
  under "Show details", so a parse miss hides nothing.
- **The first-word ticks (P-13) add a gate** no spec had; it is the one
  mitigation of W-27 available without a seed online.
- **New persisted file** (`cookie-paths`): plain paths, tmp + rename, no lock;
  failure is silent and falls back to today's default.
- **Spec principle change** (D24-E20): the UI now composes summaries; the
  principle is kept by sources (inputs, `MintedCard`, library wording, fixed mr
  forms) and mr's text one press away.

PROVISIONAL owed-to-brian (21): P-1 U1/U1a wording; P-2 Connected line and
Continue labels; P-3 remembered list, "Use this file", "Forget"; P-4 "Network:
signet" and challenge under details; P-5 first-run line; P-6 step titles and
intros; P-7 preset blurbs and the 3of5 heir-1 line; P-8 step 2 instruction,
glance texts and seat names; P-9 heir card mode lines; P-10 seed letter help and
wrong-letter sentence; P-11 other-cards text, label and Mint gate; P-12 key
record how-to without device menus (FOLLOWUPS `walk2-key-record-how-to`,
owed-to-brian: a verified Coldcard route at the Refugium path, §4.3 says keys
there come over USB only); P-13 first-word ticks gating Mint; P-14 refusal lead
table; P-15 Minted headline, to-do texts and the slot-end warning filter; P-16
"Keep a copy" text, "Saved to" line, file name pattern; P-17 kit cards and step
5's end bar; P-18 W-42 scope and "Copy" buttons on summaries; P-19 rail note and
"needs attention"; P-20 legend lines for Create and Minted; P-21 the fixed
action bar.

FOLLOWUPS this PR adds: `walk2-fix-provisional` (P-1..P-21, owed-to-brian, with
each switch: the constant or function named in section 3), `walk2-key-record-how-to`
(owed-to-brian), and closes nothing pre-existing. Related, untouched:
`gui-rpc-user-password-signin` (open; U1's text names its absence),
`walk1-provisional-stops` STOP 2 (360×560 reruns now include the action bar,
test 48), W-30's seed-in-argv part (secret-handling class, non-gating: file as
`walk2-seed-in-argv`, deferred).
