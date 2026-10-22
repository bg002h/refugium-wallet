# Spec author report: signet walk 2, PR 2 (Create look and flow)

- Branch `spec/walk2-pr2`, off origin/main 2986433 (PR 1's spec, plan and build merged).
  Brief: coordinator `briefs/walk2-pr2-spec.md`; spec-level brief
  `design/agent-reports/walk2-fix-spec-brief.md` ("the brief" below).
- Scope: W-4, W-5, W-7 to W-11, W-13, W-15 to W-20, W-22, W-23, W-27, W-28, W-35 to W-37;
  errata D24-E18, D24-E19, D24-E21 to D24-E24 and D24-E25's first-word checks (W-27).
  W-14 and the choice of the heir's deadline (W-31) are not written. No code.
- Files: `design/SPEC_ui_refugium_wallet.md`, `design/FOLLOWUPS.md`.
  `design/SPEC_framework_slint.md` is not touched: the brief targets it only for D24-E30
  (PR 1) and D24-E31 (the last PR); the Slint properties PR 2's look needs exist at 1.18.1
  (checked below) and need no addendum row.
- Spec commit: 6ccbfad (message `spec: walk-2 PR 2 errata D24-E18..E25 (Create)`).

## What each erratum writes

| Erratum | W | Where | What |
|---|---|---|---|
| D24-E18 | W-37 | §8.3 "Numerals"; §12.1 | Roman discs (I-IX, I-VI) and a kicker "STEP <Roman> OF IX / VI" on every step page, spoken in Arabic; rail rows still spoken "Step 2, People and roles, …". |
| D24-E19 | W-36, W-11, W-18 | §5.1 `text-muted` row; §5.2 "Type roles" | The concept's type scale for every round screen and the status bar; Plex Mono for values and mr's verbatim text only; the Name field, Sign in with's value and the status bar's state name in Plex Sans; Balance, Receive, Send and Node get the page-title role, no kicker. |
| D24-E21 | W-19, W-23, W-28 | §8.3 "Each step's page", "The action bar", "The rail" | Page titles and intros per step; a bar outside the scroll with Back, Continue or Mint and the disabled reason; the rail's note and done / needs-attention statuses with exact rules. |
| D24-E22 | W-4, W-5, W-35 | §8.3 "Step 1's cards" | The concept's preset cards as radio buttons, framed at rest, selected ground/border/glow/chip; the pill group; titles, blurbs, who-and-when lines from `format::when` / `wait_text`. |
| D24-E23 | W-7..W-11, W-13, W-15..W-18, W-28 | §8.3 "Step 2's page", "Seat names", "Step 2's gate", "Cleared keys notice", step table row 2, "Key fields after a change", journey rows | Glance card with Copy; one Creator row; row titles; framed pills; quiet Remove; letter help once and "Show the letter table"; Executor rows without ticks; heir mode lines; seat pickers among the kits' letters (no typed letter); seat names and Spends texts; the gate and its four texts; the cleared-keys notice. |
| D24-E24 | W-10, W-20, W-22 | §8.3 "The path for each seat", "Other Refugium cards", step table row 3, "Gating this round" | Seat blocks with their parsed paths and "Key record" fields; the key-record text; "Other Refugium cards" and its tick at step 3; the path call always attests; Mint waits for the tick; the tick changes no card or Save. |
| D24-E25 (part) | W-27 | §8.3 "First-word checks", "Gating this round" | One tick per seat letter, kept per letter; Mint waits for them; no effect on a card or Save. |

Also: the header's frozen-draft sentence now lists E18, E19, E21 to E24 and E25's
first-word checks, reserving E20, the rest of E25, E26 to E29 and E31; a header entry per
erratum with its Why; "Build impact (walk-2 PR 2)" items 1 to 7. Seven new journey rows.

## Fixes to the brief's PR 2 errata text (job step 4)

1. **E21's labels used the page titles** ("Back to Who holds each seat?"): a question
   inside a button reads as a broken sentence. Back and Continue now name the rail's
   step titles ("Back to People and roles", "Continue to Seeds and keys"), which the
   rail shows beside the bar. PR 3's E28 "Back to Check, then mint the card" should
   follow this ("Back to Check and mint").
2. **E21 removed Mint from step 4 once Minted**, but a Minted card's Mint can be pressed
   again ([D24-E2], §8.3 "`create` has no side effect … can be pressed again"). Once
   Minted, Mint stays as a secondary button left of "Continue to Plate plan".
3. **E21's step 4 "needs attention … and no Mint has run since"** contradicted the brief's
   own decision 12 (cleared on Minted only): a refused Mint after a clear left the step
   without its flag. Now "until the next Mint gives Minted".
4. **E21 gave step 1's disabled Continue no reason** (§8.1: "A disabled 'Continue' always
   shows its reason in text"): "Pick a shape for this setup first." added; step 3's needs
   none (step 4 opens with step 3, `step_open` in `create/mod.rs`); step 5 has no right
   button in this PR (E28 is PR 3's).
5. **E21's bar height was fixed at 72 px** while the reason beside the button can wrap
   (Mint's reason with a node state name). The bar is at least 72 px; the reason wraps
   between the buttons, or takes its own line when that room is under 160 px.
6. **E21's intros:** step 1 "One setup has one shape" holds only for this version (mr1
   §3 *Shapes*: one card carries every shape of a seed set; `shapes` stays at its
   default this round, §8.3) → "In this version a setup has one shape". Step 3 "A key
   record is public" → "holds no secret and cannot spend" (an xpub shows balances; E27's
   own "Keep a copy" text says so). Step 4 began "Check the summary" (W-24, PR 3) and said
   "nothing is sent" though Mint reads the node's tip → rewritten. Step 2's "before you go
   on" dropped (the help says what to do when a seed is not made yet).
7. **E22's "three in a row (one column below 960 px)"**: 960 px is the window's narrow
   breakpoint (`Theme.narrow-below`), not the cards' width (the page is the window less
   the 280 px rail). Now the concept's rule (`minmax(260px, 1fr)`, 16 px gap): cards per
   row = floor((width + 16) / 276), 1 to 3.
8. **E22's sizes below §5.2's floors**: the concept's 11 px chip and 13 px path lines →
   12 px and 14 px. The chip is specified (the choice must not show by colour alone,
   §5.1). The glow is given as a shadow (no offset, 28 px blur, `ice` at 22 %).
9. **E22 put mr's descriptions under "Show details"**: that is W-6 (PR 3, with E20). In
   PR 2 each card keeps mr's description verbatim, as step 1 shows it today; the privacy
   note, heir-1 note and to-deadline alternative are not on round step 1 today and stay
   so.
10. **E22's `<D>` "at the session tip"**: `Node::session_tip()` is
    `refugium_node::node::Tip { blocks, mediantime }`, `format::Dating::Live` takes
    `mr_codec::eval::Tip { height, time }`; the conversion is now stated. `<D>` is named
    as Origin's deadline, which this round's addresses use (§12.2).
11. **E23's glance "Spends (step 1's line for it, without who)"** gives "any time" for a
    2-of-3 key, which reads as if one key spends alone. A Spends table per seat now
    ("With any 1 other key, any time"; "Alone, from <D>"; "Alone, <W> after each
    deposit"), checked against `TEMPLATE_PRESETS` at mr-codec 922027fe.
12. **E23 showed A to P ticks on every row**; on an Executor row they are dropped from
    mr's `role` (`<token>=helper`, `create/mod.rs` `inputs`), so a tick there meant
    nothing. Executor rows show no ticks; taking the role unticks them.
13. **E23 repeated the letter help in every row** (seven times on `3of5-2heirs`): now once,
    above the rows, with the table's disclosure.
14. **E23's gate had no text for zero rows** (the first row can be removed): "Add a
    participant first." The order of the texts is fixed (row, then seat, then letter).
15. **E23's untick rule** cleared seats when one kit unticked a letter another kit still
    holds (`letters` is per row): a seat loses its seed only when no kit holds the letter.
16. **E23's Guided rule** said "a letter another seat has chosen is shown disabled" also for
    the seat that chose it, and left Advanced-to-Guided with a shared letter open: now
    disabled only for seats that have not chosen it, and shared choices stay (Mint's refusal
    and Guided's consent text apply as today).
17. **E23's cleared-keys notice** named one change; several changes, step 1 changes (which
    clear every key) and a plural were open. It now accumulates seats until step 3 opens,
    covers steps 1 and 2, and reads for one or many ("paste each again there").
18. **E23's heir mode lines** checked against mr1 §5c *Heir card modes* (L3451-3460) and
    `mr create --help` ("default `sealed`: the card and the kit's mk1 plates in a
    tamper-evident bag in the kit"): Sealed names the card and key plates in the bag;
    Executor says the heir's kit holds their seed's plates and a note naming the
    executor; Open says the heir can see every address and balance.
19. **E24's other-cards text was wrong against the mr1 spec**: §7 `create` (L22354-22357):
    the sibling question covers "every existing `mr1` or md1 card of the owner's **on these
    origin paths, whatever its keys**", and §4 (L12305-12308) gives the harm (a set nobody
    recovers). The brief's "If any of these seeds has already made another … card", its
    advice "use a new seed for this setup" (a new seed is still on these paths) and its
    label "… uses these seeds" are replaced: the label mirrors mr's flag ("No other mr1 or
    md1 card of mine is on these paths"), and the text says this version can mint only
    when the holder has none (no sibling list, PMD-2). For Brian: since every Refugium
    card of this version is on the same paths, an owner with an earlier Refugium card
    cannot truthfully mint a second one in this version; that limit is PMD-2's, now said.
20. **E24's "not a change after Minted (as a consent is not, D24-E3)"** left Save open
    (D24-E3 makes Save wait). The kit notes do not record the answer (run below), so the
    tick leaves the card and Save as they are.
21. **E24's "only a Mint sends the tick's value"**: a Mint cannot run unticked, so every
    call sends true; the step table's rows say so.
22. **E24's key-record example** used `'`; the example's record (`REC0`) uses `h`. Both read
    to the same card (run below); the text shows `REC0`'s form and says either marks a
    hardened step, and "xpub; tpub on signet" became "tpub on signet".
23. **E24's seat blocks lean on W-21 (PR 3)** for moving mr's line under "Show details".
    PR 2 needs the blocks anyway: the old key labels were "Seat @j's key record" (W-8
    forbids "Seat @j" outside mr's text) and W-22's text speaks of "the path shown for their
    seat". So the blocks and their parsed Path lines are written, and mr's line stays
    shown under them, verbatim, as today. The fallback "Path: see Show details" (no Show
    details in PR 2) became "no Path line".
24. **E25's ticks:** "Under the summary" (W-24, PR 3) → after step 4's intro. "Reset when
    the set of seat letters changes" would wipe every tick when one letter is added → each
    tick belongs to its letter. The text now asks for the holder's check (the creator
    cannot know the heir's first word). "In seat order" → the order the seats first use
    the letters. Save is unaffected (mr never sees the ticks).
25. **E19's kicker colour**: §5.1 allowed `#8FA8C8` "only for captions of 12 px or more on
    `panel`"; the kicker sits on the page's ground. §5.1's row now allows it there (8.1:1
    on `ground`, 5.9:1 on the glow's `#0F2A4D`, computed). The letter spacings are the
    concept's em values in px (0.18, 0.04, 0.03 em). The concept's 13 px field label →
    14 px (§5.2). mr's verbatim text (panel, letter table, path line, kit lines) is put in
    the value role (Plex Mono), so "Mono only for values" does not reword mr. The brief's
    §3 decision 8 "adds token `caption: #8FA8C8`": `ui/theme.slint` already has it.
26. **E23's journey row** cited "the Minted to-dos" (E27, PR 3); it now cites today's amber
    repeat ("Minted's seat lines", the unchanged half of the old "The seed's letter") and
    the holder's check, run.

## Where an erratum leans on errata outside PR 2 (job step 2)

- E20 ("Show details" in general, the plain-summary principle) is not written. E23's "Show
  the letter table" is defined in place, in the Node form's disclosure terms (§4.2.1
  "Layout"), so E20 can generalise it. E22's cards compose titles, blurbs and lines only
  (no plate list, count, kit, refusal, warning or note, §8's list), with dates from the
  library.
- E22: mr's descriptions stay on the cards until W-6 (PR 3).
- E24: mr's path line, its heading and its legend stay shown at step 3; the legend still
  reads "`--keys` is the field Plates and key records." (W-21/E29, PR 3).
- E21: step 5's bar holds Back only (E28 adds Save and the end text).
- E25: the summary "What Mint makes" (W-24) and the heir's opening in it (W-31) are not
  written; the ticks stand after step 4's intro.
- "The seed's letter"'s Minted half (the amber repeat of mr's `seat …` lines, W-29/E27) is
  kept verbatim as "Minted's seat lines".
- D24-E18, E19 lean on nothing outside PR 2.

## Selectable blocks for each new text (E30/E32's rule, §5.5)

| Text | Block? |
|---|---|
| Kicker, page titles, intros, section/card titles | no (titles, intros) |
| Bar's disabled reason; Guided's disabled-letter reason | no (reason of a disabled control, E32 (8)) |
| Rail note, rail status icons | no (note; a state shown as an icon, spoken with the row) |
| Preset cards' titles, blurbs, lines, heir-1 line, mr's description | no (a control's label and description; E32 (11)) |
| Glance card's texts | no; copied by its "Copy" button (a row-laid summary, PROVISIONAL P-18c) |
| Step 2 instruction, letter help, letter table | no (hint; E32 (11), (14)) |
| Row title, field labels, "Role", "How this heir's card is kept" | no (labels) |
| Heir mode lines | no (descriptions) |
| Seat pill labels; "Tick a seed letter …" | no (control labels; a hint) |
| Step 2 gate texts under items (amber) | yes, one block per notice (E32 (7)) |
| Cleared-keys notice (amber) | yes (E32 (7)) |
| Step 3 seat block's first line, "Key record" | no (label above its field) |
| Step 3 "Path: <path>" | yes (a value) |
| Key-record text, "Other Refugium cards" text and tick | no (hint, title, control label) |
| First-word text and ticks | no (hint, control labels) |

## PROVISIONAL owed-to-brian: 11

P-6 (page titles, intros), P-7 (cards' titles, blurbs, lines), P-8 (step 2 instruction,
glance, seat names and Spends, gate texts, cleared notice), P-9 (heir mode lines), P-10
(letter help and table), P-11 (other-cards text, tick, Mint wait), P-12 (key-record text;
FOLLOWUPS `walk2-key-record-how-to`, owed-to-brian), P-13 (first-word ticks, a new gate),
P-18c (glance "Copy"), P-19 (rail note and statuses), P-21 (the action bar and its labels).
Each is marked in the spec text and listed in FOLLOWUPS `walk2-fix-provisional` with its
recommendation, alternative and switch. P-14 to P-17 and P-20 stay PR 3's. Build impact:
FOLLOWUPS `walk2-pr2-build-impact`, items 1 to 7, status owed-to-build.

## Rulings and the spec

- Brian 2026-10-21, PRs in series, W-38 last and separate: no spec text affected.
- Brian 2026-10-04, the approved concept (the look's source): written by D24-E19 and
  D24-E22; departures only at §5.1/§5.2/§5.5 floors (control-edge card border, 12 px
  chip, 14 px labels and lines, 44 px pills).
- Brian 2026-10-06 16:19Z, D12 (Roman kicker and disc): no contradiction; D24-E18 writes
  the round screens' part of it.
- PR 1's P-1, P-3 ratified (2026-10-22): untouched.
- All 42 findings Important: not regraded.

## Machine checks run

- mr at the pin (`mr --version`: `mr 0.1.0-dev (922027fe)`, the GUI's `mr-codec` rev
  922027feb6136eea04e33c5600e3b2502d63de66), signet, the example's roles and records, tip
  324,700 / 1,790,985,704:
  - keys empty, no attestation: exit 1, "mr: the sibling question is mandatory: pass every
    existing mr1 or md1 card of yours on these origin paths with --sibling CARD, or attest
    there is none with --no-other-cards-on-these-paths";
  - keys empty, attested: exit 1, "mr: create needs a key for every seat: … typed @0 at
    m/270028'/1'/0', typed @1 at m/270028'/1'/1'; `mr` never generates a seed"; the same
    form for `owner-heir-tr`, `2of3-heir` (@0 to @3) and `3of5-2heirs` (@0 to @6), each seat
    "typed @<j> at <path>" ended by ", " or ";";
  - full mint, attested: exit 0, set id `c28a084c0fcb06a1`, digest `7cd98b1f15bf0b1b`; the
    kit notes name the attestation only in the re-mint recipe, "`--sibling` with the cards
    on these paths …, or `--no-other-cards-on-these-paths`";
  - seat @0's record with `'` for `h`: exit 0, the same set id;
  - seat map `B,B`, keys empty: the path line; with the two records: exit 1, "mr: seat @0
    and seat @1 are two different seeds with letter B: …";
  - wrong letter: seat map `C,P` mints (exit 0, digest `5a2cfb48107bda91`); `mr verify
    <card> --seeds "<bacon ×24>" --keys "@1=<REC1>" --seat-check <kit's>` exits 1 with "mr:
    card letter C for seat 0 is wrong: seed 1, letter B, has its fingerprint; re-engrave the
    card before any deposit"; the `B,P` card with the same command: "verify: passed";
  - wrong heir letter: seat map `B,O` mints; `mr verify --seeds "<zebra ×24>"
    --seat-lines "<the kit's seat key line>"` exits 1 with "mr: seat @1, letter O: no given
    seed has this letter; seed 1 (letter P) has the line's fingerprint …".
- Library outputs (a temporary example in refugium-view at 2986433, deleted after; tree
  clean): `format::when(1_260_000, Dating::Live(Tip { height: 327_424, time:
  1_792_634_352 }))` = `block 1,260,000, about Oct 2042`; `Dating::Unknown` = `block
  1,260,000`; `format::wait_text(65_535)` = `409 days`; `block_table()` B = `avoid …
  cable`, P = `useless … zoo` (all 16 printed); `TEMPLATE_PRESETS`' six templates as quoted
  in "Seat names".
- Concept values read from the canvas (Artifact read of `project/Create.dc.html`,
  `People.dc.html`): kicker 12 px, 0.18 em, `#8FA8C8`; title Cinzel 600 34 px, 0.04 em;
  intro max 640/680 px, line height 1.55; card padding 22, radius 16, gap 14, rest
  `#0B1628`/`#1C3354`, selected `#12284A`/`#7CC4FF`, `0 0 28px rgba(124,196,255,0.22)`,
  chip 11 px/600/0.06 em on `#9DD3FF`; grid `minmax(260px,1fr)` gap 16; pill group `#0B1628`,
  1 px `#16294A`, radius 12, padding 4, gap 4; seat table header 12 px 0.12 em `#8FA8C8`.
- Contrast (WCAG formula, python): `#8FA8C8` on `#050B17` 8.07, on `#0F2A4D` 5.90, on
  `#0B1628` 7.42; chip `#05213F` on `#9DD3FF` 10.18; `control-edge` on `panel` 4.47, on
  `ground` 4.86; `text-muted` on `panel-raised` 8.88.
- Slint 1.18.1 (`i-slint-compiler-1.18.1`): `drop-shadow-blur`/`-color` on every element
  (`typeregister.rs` L229-235), `line-height-factor` on `Text` (`builtin_elements.rs`
  L1117) and `TextInput` (L2283), `accessible-expandable`/`-expanded` (`typeregister.rs`
  L279-280), the radio-button role (`i-slint-common-1.18.1` `enums.rs` L506-507).
- Code facts cited (at 2986433): Create's model is made once (`mr-gui/src/create_round.rs`
  L77 in `install`), and `AppView::back_to_start` only clears the profile and the route
  (`refugium-view/src/app.rs` L112-115), so entries survive Back to start; helper rows'
  ticks are dropped from `role` (`create/mod.rs` `inputs`); Restore's rail titles
  (`restore/texts.rs` L8-15).
- Cite check `python3 design/agent-reports/ui-spec-create-restore-cite-check.py`: exit 0,
  `mr citations: 53, misses: 0`, `rpc misses: 0` (base: the same).
- CI's policy-job doc checks: `bash ci/code-docs-check.sh` → `code-docs check: ok (201 code
  files, 319 docs files, 15 listed as code)`; `bash ci/run-decision-test.sh` → `run-decision
  tests: 69 passed, 0 failed`; `scripts/check-unwrap-deny.sh` passes; `scripts/codec-check.sh`
  and `--self-test` pass; `scripts/deny.sh --self-test` inside `nix develop .#` exits 0.
- CI's linux job inside `nix develop .#` (`cargo 1.92.0`, the pinned toolchain), each step once, logs grepped: `cargo fmt --all --check` exit 0; `cargo nextest run --locked --workspace --all-targets --no-fail-fast` exit 0, `597 tests run: 597 passed (1 slow), 9 skipped` (the spec-reading `wizard_texts` among them); `cargo test --locked --workspace --doc` exit 0; `cargo clippy --locked --workspace --all-targets -- -D warnings` exit 0; the same with `--target x86_64-pc-windows-gnu` exit 0. (A first run outside the devShell used the machine's cargo 1.98: the same 597 passed, and its newer clippy flags `needless_late_init` at `crates/mr-gui/tests/restore_behaviour.rs:396`, code on main this PR does not touch; 1.92's clippy, CI's, passes it.)
- Frozen plan gates (not run by CI), static parts, base vs after:
  - `GATE_PARTS=static bash scripts/plan-gate-d23.sh`: exit 1 both; verdict `16 passed, 7
    failed` both; new detail lines only: the coverage check lists the new journey rows
    JC-13 to JC-18 as rows with no test, and the refs check names JC-12's changed text
    ("types" → "ticks"), replacing base's JR-11 problem line. Both are the frozen D23 plan
    reading draft 24's text, as PR 1's D24-E15 did.
  - `GATE_PARTS=static bash scripts/plan-gate-walk2-pr1.sh`: exit 1 both (`51 passed, 302
    failed` → `50 passed, 310 failed`); the 8 new lines are its impact check reading every
    numbered item under any "Build impact" heading: PR 2's list makes the items "1 to 8,
    1 to 7" and items 1 to 7 (D24-E18 to D24-E25) have no PR 1 closure row. PR 1's own
    list is unchanged.
- No gate script is committed: the new text prints no command or code block to extract;
  every check above is one command, listed here to re-run.

## Not covered

- Layout, focus order and rendering are not run (no build in this PR); the 160 px
  threshold for the bar's reason and the cards-per-row rule are untested numbers.
- Two rows can both take Creator (both titled "Creator", one token `creator`); an heir's
  Executor choice whose row is removed: unchanged from today (mr's refusal at Mint).
- The seed-letter help names block B's bounds only; the example's letter is fixed text.
- CI's windows, Xvfb and regtest jobs were not run here (no Windows host; the Xvfb and
  Core jobs need their devShells); the draft PR's CI runs them on the head.

## STOPs

None.
