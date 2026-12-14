# SPEC: the minimal "Owner and heir" journey (create, kits, owner restore, heir restore)

Author: Claude Opus 5.5 (`claude-opus-5-5`), 2026-12-13. Draft for review and for a live journey walk with Brian.
Round-1 fold: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-13, from the architect's rulings (Claude Opus 5.5,
`agent-reports/architect-moh-spec-r1-1213.md`), Brian's rulings on STOP-1 to STOP-4, D1, C1 and E16, and review r1
(lens J and lens S).
Round-2 fold: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-13, from review r2 (lens J and lens S) and Brian's two
rulings after it (D1 per seed kind; seed kinds on this route).
Companion: mnemonic-refugium PR on branch `spec/minimal-owner-heir` (mr errata, `design/SPEC_mr_sitting.md` §20
E-SIT-73 to E-SIT-81 and the erratum notes it adds to three other mr specs).

**Bases.** rw `origin/main` 9397132f; mr `origin/master` 88a355c6b; coordinator branch a2c8994be (cited `co:`; the D12
lines and Brian's rulings of 2026-12-13 are cited at 5b86b3192).
A cite reads `<repo>:<path>:<line>@<sha>`; `@WT` marks a coordinator line not yet committed (none is used now).
`scripts/spec-gate-minimal-owner-heir.sh` resolves every cite, counts every instruction line and checks every screen
line for a Unix time; section 13 says what it does not cover.

## 0. Status: every STOP is ruled

The first draft carried three STOPs, each written to the coordinator's first-choice option, and review r1 added a fourth. Brian ruled
all four on 2026-12-13 (co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:141-169@5b86b3192). No point of this
spec waits for a ruling; the build starts after the journey walk.

- **STOP-1 (D12 against the approval format): ruled (a), final.** The sitting's mint uses the approval's chain tip, and
  the approval carries it before the sitting starts: `"height"`, `"median_time"` (rw:crates/refugium-view/src/create/sitting/offline.rs:406@9397132f),
  read back by `chain_ref_of` (rw:crates/refugium-view/src/create/sitting/offline.rs:249-271@9397132f). With no
  synced node today the creator types the height and the median time, in Unix seconds, on the page D11 removes
  (rw:crates/mr-gui/ui/round/create.slint:3960@9397132f). Ruled: with no synced node the approval page (A6) asks
  "Today's block height" (empty) and shows today's date from this computer's clock in human form, Enter accepts; the
  approval records `"tip_source": "typed"` as today; the sitting then shows both values as in B3 and Enter accepts. No
  format change. A typed tip's `median_time` is noon UTC of the shown date (the sitting's own reading of a typed date,
  mr:crates/mr-sitting/src/tipcheck.rs:87@88a355c6b). Brian then ruled (C1) that a typed height is checked against a
  per-network checkpoint built into each mr-gui release: A6. Rejected: (b) the sitting asks the height again; (c) the
  GUI approves with no tip (a format change to approval and hand-back).
- **STOP-2 (D4 against the approval format): ruled (a), final.** "a seed has a passphrase only if the holder turns it on
  in the GUI" (co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:66-67@a2c8994be) needs a per-seed switch the
  GUI does not have: the approval's configuration carries `make`, `known` and `hot` only
  (rw:crates/refugium-view/src/create/sitting/offline.rs:324-336@9397132f), and the plan grammar has no passphrase line
  (mr:design/SPEC_mr_sitting.md:281-305@88a355c6b). Ruled: a "Passphrase" switch per seed on step 4 (off by default),
  recorded in the draft and in the approval's `sitting.make` entries (the draft schema and the approval format
  change; no users, so no compatibility is owed); the sitting asks a passphrase only for a seed whose switch is on
  (B5p). Every seat has a switch, the heir's included (STOP-4). Root 1 has none and never has a passphrase on this route.
- **STOP-3 (D9 against a kit safety rule): ruled (a), as amended by STOP-4.** A GUI-only heir restore builds the
  watch-only wallet from the kit's public page, so the page must give the heir's own key (key C). mr forbids that
  pairing today: "never store an mk1 plate with its own seed's ms1 plate: they burn together, and together they give an
  offline test of that seed's passphrase" (mr:crates/mr-codec/src/kits.rs:31@88a355c6b); so today's heir kit holds key
  B's plates only. The same holds for the owner: key B is grown from root 1, and root 1's backup is in the owner's kit.
  Ruled: every kit's public page carries every seat's key plate, passphrase seeds included (STOP-4). The other kit
  holds a second copy of each key plate.
- **STOP-4 (STOP-3 (a) with a passphrase): ruled (ii) with a warning.** A passphrase seat's key plate kept with a
  backup that regrows its seed lets anyone holding both test passphrase guesses offline
  (mr:crates/mr-codec/src/kits.rs:35@88a355c6b). Brian: "I think a warning to user that passphrase protected seeds
  stored with keys lets a user check password guesses. I don't think we need to prohibit them. And heir should be
  allowed a passphrase too." Ruled: the per-seed switch stays on every seat's row, the heir's included, and the key
  plate of a passphrase seed goes on every page like every other. On this route NEVER_STORE
  (mr:crates/mr-codec/src/kits.rs:31@88a355c6b) warns and does not refuse. Two warning lines carry it: one beside the
  switch when it is turned on (A4), and one printed on each kit page that carries a passphrase seed's plate (K1). Both
  are based on PASSPHRASE_TEST_NOTE, name its remedy that is left (use a long passphrase; never store it with the kit),
  and add no screen and no Enter. K3, an existing screen, shows one more line for a kit that holds a backup of such a
  seed (review r2 lens J I-4).
- **Further rulings of 2026-12-13 folded here:** D1 applies to every preset, with a default per seed kind (Creator and
  Heir Grown, Cosigner and Emergency Drawn; section 2, build impact 1); on this route A4 offers only Grown and Drawn
  (A4); a typed height is checked against a release checkpoint (A6, E16); Receive stays off until one kit page is
  printed and checked (A9, E18); kit statuses are saved in the `.refugium` file (A10); A8 opens A10 first.

## 1. Scope and the items implemented

This spec replaces today's journey for the preset `owner-heir` (mr-gui card "Owner and heir",
mr:crates/mr-codec/src/app/create.rs:84-88@88a355c6b): CREATE (mr-gui, one mr-sitting, delivery), KITS (mr-gui,
any later day), OWNER RESTORE and HEIR RESTORE. The sitting runs this journey when the approval's policy names
`preset owner-heir`; every other preset and the legacy plan route keep today's behaviour, except for the global
items of section 2. Sources: the brainstorm (binding) and today's recon
(co:coordinator/agent-reports/recon-owner-heir-interactions-1213.md:21-81@a2c8994be).

| Item | What this spec does | Brainstorm |
|---|---|---|
| D1 | On every preset card the Creator and Heir seeds start on "Grown from root 1" and the Cosigner and Emergency seeds start Drawn (Build my own keeps Drawn) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:45-48@a2c8994be ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:152-153@5b86b3192 ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:170-173@4b08423f8 |
| D2 | One backup-form question; Enter = printed paper with an ms1 QR (and the CompactSeedQR beside it) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:49-52@a2c8994be |
| D3 | Enter = dice, hand-checkable; the roll-to-bit lines stay on the root's record screen | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:54-56@a2c8994be |
| A1 | No root label plate question, no md1 card question in this journey | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:58-59@a2c8994be ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:70@a2c8994be |
| A2 | One paper-or-steel question for the whole sitting | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:60@a2c8994be |
| A3 | No "written correctly? y" step: straight to the read-back | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:60@a2c8994be |
| A4 | The dice-complete and passphrase-recorded screens go on by themselves | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:61@a2c8994be |
| A5 | "How Refugium works" is not shown by itself; step 3 is passed through for a preset | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:61-62@a2c8994be |
| A6 | The sitting folder is a folder next to the saved file | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:62@a2c8994be |
| D4 | No passphrase questions in the sitting unless turned on in the GUI (STOP-2) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:66-67@a2c8994be |
| D5 | The sitting makes the owner's backup and mints the card; public pages are made later in the GUI | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:76-79@a2c8994be |
| D6 | One sitting makes every secret backup (root 1 and the heir's seed) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:85-87@a2c8994be |
| D7 | One instruction line of at most 20 words per screen; explanations behind More (GUI) or `?` (sitting) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:94-96@a2c8994be |
| D8 | Pictures: section 8 lists them with one image prompt each | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:97-99@a2c8994be |
| D9 | Heir restore is GUI plus signing device only (STOP-3) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:105-107@a2c8994be |
| D10 | Every signing seed gets an on-screen CompactSeedQR; a grown owner seed gets no backup; an independent seed gets its own, not skippable | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:115-118@a2c8994be |
| D11 | The GUI's "Before your sitting" page goes; the sitting shows height and date prefilled, Enter accepts; never a Unix time | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:123-126@a2c8994be |
| D12 | Creation and the sitting go ahead with no synced node; the holder types the height (STOP-1) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:131-135@5b86b3192 |

Standing rules applied: every seed backup is read back, a printed public page's check may be skipped and is then
marked "not read back" (co:coordinator/memory/walk-qr3-rulings-1212.md:17-18@a2c8994be); stale-approval and doubt
rules of 12-06 (co:coordinator/memory/chain-tip-confirm-stale-approval-1206.md:16-17@a2c8994be); never a Unix time
(co:coordinator/memory/never-show-unix-time-1213.md:8-9@a2c8994be); warn, do not refuse, with definite words
(co:coordinator/memory/warn-not-refuse-definite-words.md:8@a2c8994be); Refugium makes no seed randomness
(co:coordinator/memory/entropy-rule.md:7@a2c8994be).

**How to read a screen.** Each screen gives: where; the instruction line (`> Instruction:`, at most 20 words, D7);
the other lines it shows (`> Shows:`; a line a kit page prints is `> Printed:`); the thing acted on; the More / `?`
text; the default (Enter or the primary button); every other key or button; the next screen. `<...>` is a fill:
`<owner>` and `<heir>` the two names, `<L>` a seed's letter, `<fp>` a fingerprint (8 hex digits), `<height>` a block
height with thousands commas, `<date>` a date in the form "13 December 2026" (day, English month name, year; UTC),
`<set id>` the wallet's 16-hex set id. In the sitting the More text shows on `?` and the footer lists the keys; in the
GUI it is a "More" disclosure under the instruction.

## 2. Global items (all presets)

- **D1 (grown by default, by seed kind).** On every preset card a Creator (owner) seed and an Heir seed start on "Grown
  from root 1", and a Cosigner seed and an Emergency seed start on "Drawn in the sitting" (Brian 2026-12-13: "Yes",
  asked whether every preset should default to grown from one root; then, asked whether co-signer and emergency seeds
  should start Drawn, since one root 1 backup would otherwise yield every key of a 2-of-3 or 3-of-5 card: "Co-signer/
  emergency Drawn (Recommended)"). The seed's kind decides its default (rw:crates/refugium-view/src/create/menu/seeds.rs:12-21@9397132f).
  On 2of3-heir the Creator and Heir rows start Grown and both Cosigner rows start Drawn; on 3of5-2heirs the Creator and
  both Heir rows start Grown and the four Cosigner rows start Drawn. Build my own keeps "Drawn in the sitting" for every
  kind (it is not a preset card). A preset other than owner-heir reaches today's sitting with these defaults; a
  Cosigner or Emergency row is today's Drawn row, so the rest of that journey is today's, and a holder may change any
  row.
- **D7 (word budget).** Binding on every screen of every journey. This spec cuts the screens of section 3 to 5. A later
  wording pass cuts the rest: GUI Start, Node page, steps 1 to 6 of Build my own and of the other presets, the
  restore panel for an offline packet, the wallet pages; sitting host checks (`net.rs`), steel and kit-day screens
  (`SPEC_sitting_kit_day.md` K7), the recovery sheet, `restore-sheet`, `verify`, `root`, `child`.
- **D11 (chain tip, never a Unix time).** B3 replaces today's tip check for every policy with an absolute lock
  (mr:crates/mr-sitting/src/tipcheck.rs:253-305@88a355c6b). A6 replaces the SittingGuide page for every preset
  (rw:crates/mr-gui/ui/round/create.slint:3942-4022@9397132f); its "Median block time (Unix seconds)" field goes
  everywhere, and with it the refusal "Enter a valid chain height and median block time in Unix seconds."
  (rw:crates/refugium-view/src/create/sitting/offline.rs:449@9397132f), which H1 to H3 replace. Printed and GUI texts
  show dates as `<date>`. The sitting's approval review line "median block time <unix> · wallet clock <unix>"
  (mr:crates/mr-sitting/src/offline.rs:200-206@88a355c6b) shows both times as `<date>` for every policy: "Approved
  wallet on <network> · height <height> · median block time <date> · wallet clock <date>." No holder sees a Unix time
  anywhere.
- **D12 (no synced node).** A6's no-node form (STOP-1 (a)) applies to every preset's approval.


## 3. CREATE

### 3.1 GUI before the sitting

**A1. Start.** Where: GUI Start screen (rw:crates/mr-gui/ui/start.slint:148-191@9397132f).

> Instruction: Where are you starting? Create a new Refugium, or open one from its plates.

Acted on: buttons "Create a Refugium", "Open a Refugium from its plates", and the link button "How Refugium works".
More: none (the dialog is the explanation). Default: focus starts on "Create a Refugium"; Enter presses it. Other:
"How Refugium works" opens today's dialog. First launch: the dialog is not shown by itself (A5; today
rw:crates/mr-gui/src/help.rs:212-215@9397132f); `intro_seen` is still read and written. Next: A2, or R3 for "Open".

**A2. Step 1, who can spend and when.**

> Instruction: Pick a ready-made refuge, then press Continue.

Acted on: the preset cards, texts unchanged, and "Build my own". More: today's step 1 intro. Default: "Continue"
(disabled until a card is picked). Other: "Back" to Start. Next: A3.

**A3. Step 2, people.**

> Instruction: Type each person's name, or keep Owner and Heir.

Acted on: two Name fields prefilled "Owner" and "Heir" (new defaults for this preset); roles fixed (Creator, Heir 1).
A "More options" disclosure, closed, holds the heir plate's "Sealed" switch (on, as today). More: today's step 2 intro.
Default: "Continue", which passes step 3 by (A5): the step bar marks step 3 done and shows step 4. Other: "Back";
clicking the step 3 tab shows today's read-only page. Next: A4.

**A4. Step 4, how each seed is made.**

> Instruction: Both seeds grow from root 1, so one backup restores both. Press Export when ready.

That line shows while both rows are Grown and every switch is off. When any row is "Drawn in the sitting" the
instruction reads:

> Instruction: Grown seeds share root 1's backup; a Drawn seed gets its own. Press Export when ready.

When any row's passphrase switch is on, this instruction reads instead of both lines above (it holds whatever the
radios are; a Drawn row's own backup is said by its hint line):

> Instruction: Grown seeds share root 1's backup, but a passphrase seed also needs its passphrase. Press Export when ready.

Acted on: two rows, "<owner>'s seed (seed B)" and "<heir>'s seed (seed C)". On this route each row offers only two
radios: W2-S-02 "Grown from root 1" (selected by default: the owner's seed is a Creator seed and the heir's an Heir
seed, D1) and W2-S-01 "Drawn in the sitting". W2-S-03 "Brought" and W2-S-00 "Made elsewhere" are not offered here:
they belong to Build my own (Brian 2026-12-13). Each row also has a "Passphrase" switch, off (STOP-2 (a)). The heir's
row has the switch too (STOP-4); root 1 has no row and never has a passphrase on this route. Turning a switch on shows
one line beside it, with no extra screen and no extra Enter, and turning it off removes the line:

> Shows: Every kit page holds this seed's key plate. Anyone holding a page and a backup of this seed can test passphrase guesses offline. Use a long passphrase.

The line is PASSPHRASE_TEST_NOTE's warning (mr:crates/mr-codec/src/kits.rs:35@88a355c6b) in three sentences: the
plate is on every page (it is never the holder's choice here, STOP-4), what a holder of both can do, and the remedy of
the note that is left (use a strong passphrase). It warns and does not refuse (STOP-4): the switch stays on. A row set
to "Drawn in the sitting" shows one hint line:

> Shows: Drawn: this seed gets its own backup, made and checked in the sitting.

"More options" (closed) holds today's letters and labels, the phone wallet question (default no), and the sitting
folder line "Sitting folder: <folder>" with "Change". More: W2-P-01 and W2-P-02
(rw:crates/refugium-view/src/create/texts.rs:815-817@9397132f); and for the switch: "With a passphrase, the seed's
words alone give a different key: you type the passphrase on the signing device after loading the seed. Lose the
passphrase and that seed's key can never sign." Default: primary "Export and start the sitting". Other: "Back".
Next: A5 when this Refugium has no file yet, else A6.

**A5. Save first.** Today's dialog (rw:crates/refugium-view/src/saveload/texts.rs:251@9397132f), opened before the
export instead of at approval.

> Instruction: Save this Refugium first. Choose a file name and a password.

Acted on: file path, "Password", "Password again", "Save". More: today's password warning. Default: "Save".
Other: "Cancel" returns to A4 and exports nothing. After the save the sitting folder is `<folder of the file>/<file
stem>-sitting/`, made if absent (A6); the plan is written there. Next: A6.

**A6. Approve.** Replaces today's SittingGuide (its height and Unix-seconds fields, G12) and the separate approval
screen (G13).

> Shows: Today: block <height>, <date>. From your Bitcoin node.
> Instruction: Approve to start the sitting. The heir's lock is checked against this block height.

The first line is the page's largest text. Acted on: today's seed family tree diagram and its "View as text".
More: "The sitting shows this height and date again; press Enter there if they are still right." Default:
"Approve and start the sitting". Other: "Back to seeds". Next: A7.

With no synced node or an unsynced one (STOP-1 (a)) the first line is replaced by two fields, "Today's block height"
(empty) and "Today's date" (prefilled `<date>` from this computer's clock), and the instruction reads:

> Instruction: Type today's block height from a source you trust. The heir's lock is checked against it.

The height field takes digits, with or without thousands commas or spaces. A value that is not digits shows line H1;
0, or a value below the network's anchor (mr_codec::tip::anchor, mr:crates/mr-codec/src/tip.rs:39-51@88a355c6b;
regtest has none), shows line H2. The date field is prefilled with the UTC date of this computer's clock and takes
YYYY-MM-DD or "D Month YYYY" (English month name); anything else shows line H3. A typed date is read as noon UTC
(STOP-1 (a)). Approve stays disabled while either field is empty or refused.

> Instruction: Type the height in digits, as your node or block explorer shows it.
> Instruction: That height is too low for this network. Type today's block height from a source you trust.
> Instruction: Type the date as 2026-12-13, or as 13 December 2026.

(H1, H2 and H3 in this order.) **Checkpoint check (C1).** Each mr-gui release holds one checkpoint per network: a
block height and its median block time, for main, testnet and signet (regtest has none and is not checked). The
release checklist refreshes them from a synced node of each network (build impact 5). A typed height that passes H1
and H2 is checked against its network's checkpoint by tipcheck's height-and-date rule (`doubts`,
mr:crates/mr-sitting/src/tipcheck.rs:78-94@88a355c6b: 600 seconds a block; tolerance the larger of 144 blocks and a
fifth of the expected count), with the checkpoint standing as the approval and the shown date read as noon UTC. It is
a misfit when the height is below the checkpoint's, the date is before the checkpoint's day, or height and date
disagree. On a misfit Approve stays disabled and the page shows:

> Instruction: Block <height> does not fit <date>. Retype the height or the date, or press These values are right.

This one line serves every misfit, because the fault can be the height or the date: a computer's clock that is wrong
(a flat clock battery gives 2000 or 1970; a clock a year off) leaves the height right and the date wrong, and a date
before the checkpoint's day is that case. (Brian ruled the line "Block <height> does not fit <date>. Type the height
again, or press These values are right."; this fold changes two words, "Retype the height or the date", from review r2
lens S I-2 and lens J I-5, and the journey walk may restore his words.) The line's More: "The date comes from this
computer's clock. If the clock is wrong, type the right date." The button "These values are right" records
`typing_confirmed` as W2-28 item 2 does and enables Approve; it is for a height and date the holder has checked.
Editing a field checks again. A typed height that differs from an unsynced node's keeps
W2-28 item 2's doubt question and its "These values are right" button
(rw:design/SPEC_w2_mr_gui_sitting.md:1211-1216@9397132f); when both checks apply, one press answers both. The checkpoint
check applies only to a typed height; a node's height is not checked.

**One line at a time (D7).** The page shows one of these lines at a time, the first that applies, in this order: H1, H2
(the height); H3 (the date); then C1's line, or W2-28 item 2's doubt question when no C1 misfit applies. Each is shown
until its fault is fixed; fixing one shows the next that applies, and Approve stays disabled while any shows. So a
refused height shows H1 or H2 first even when the date is unreadable (H3 shows after the height is fixed); an
unreadable date shows H3 and no C1 line (the date is needed to check the height against); and when C1's misfit and the
doubt question both apply, C1's line shows and its "These values are right" answers both.

**A7. The sitting runs.** Step 5, today's launched page (G15). The instruction depends on today's route (rw:crates/refugium-view/src/create/texts.rs:898-912@9397132f):

W2-SI-02, the sitting opened in a terminal on this computer:

> Instruction: The sitting opened in a terminal. Finish it there; this page moves on by itself.

W2-SI-03 and W2-SI-04, a command to run in a terminal on this computer:

> Instruction: Run this command in a terminal on this computer. This page moves on by itself.

W2-SI-05 and W2-SI-08, no terminal here (not Linux, or mr-sitting not found):

> Instruction: Copy the approval file to the offline computer, run this command there, and bring its result file back.

Acted on: the route's command with a copy button (today's). More: today's step 5 text. Default: none (it waits).
Other: today's read button (label `sitting-read-label`, rw:crates/mr-gui/ui/round/create.slint:2689-2692@9397132f),
which reads a result file the holder picks; today's "Set this approval aside". Next: B1 where the sitting runs; A8
when the result file is read.

### 3.2 The sitting (mr-sitting, approval with `preset owner-heir`)

Order: B1, B2, B3 (only with an absolute lock; this preset always has one), B4 and B5 for root 1 when a seed is grown,
then for each Drawn seed in letter order, B5p for each switched-on seed, B6, B7, then one backup at a time in this
order: root 1 (when a seed is grown), seed B (when Drawn), seed C. Each backup is made and checked before the next:
paper or hand by B8 and B9; with `steel`, today's steel steps (SI-7e) in their place. B10 follows the check that covers
seed B (seed B's own when Drawn, else root 1's); B11 follows seed C's. With `both`, each backup's paper copy (B8, B9)
runs in this order, B10 and B11 follow the paper checks, and every steel copy runs after B11, in the same order,
before B12. Then B12, B13, B14.

Keys on every sitting screen B1 to B13: Esc opens today's step list (§T4,
mr:crates/mr-sitting/src/tui.rs:721-725@88a355c6b); Ctrl-Q and Ctrl-C open today's quit question (ST-Q-01,
mr:crates/mr-sitting/src/tui.rs:29@88a355c6b). B14 shows neither B-STOP nor a stop.

**B1. Host checks.** Unchanged (the network and stick checks of `net.rs`); the later D7 pass cuts it.

**B2. Start.** Replaces "Prepare for the sitting" (mr:crates/mr-sitting/src/sit.rs:175@88a355c6b).

> Shows: This sitting makes <k> seed backups: root 1's, for <owner>; seed C's, for <heir>.
> Instruction: Have paper or plates for <k> backups ready, then press Enter to start.

The list names every secret backup in backup order, one per line: root 1's only when a seed is grown, then seed B's
when it is Drawn, then seed C's. `?`: today's preamble text. Default: Enter. Other: on a test network only, `skip`
(today's SI-SKIP, unchanged). Next: B3.

**B3. Chain tip (D11).** Replaces today's step (mr:crates/mr-sitting/src/tipcheck.rs:258-289@88a355c6b).

> Shows: Block <height> · <date>. From the desktop's node when you approved.
> Instruction: Is this today's block height and date? Press Enter if yes, or e to change them.

With `"tip_source": "typed"` the second sentence of the first line reads "Typed on the desktop when you approved."
`<height>` and `<date>` are the approval's height and the UTC date of its median time.
`?`: "A wrong height or date changes when the heir can spend. The sitting never changes an approved lock."
Default: Enter confirms the approval's height and date; no doubt can arise; B3w's lock warning is still computed.
Other: `e` asks, in turn, today's two prompts, kept:

> Instruction: Type today's block height, from a node or block explorer you trust:
> Instruction: Type today's date, UTC, as YYYY-MM-DD:

then the 12-06 doubts (mr:crates/mr-sitting/src/tipcheck.rs:78-94@88a355c6b, unchanged), whose lines stay and whose
question is cut (B3d). The line "Chain tip: block height ... never changes a lock." (tipcheck.rs:287) is no longer
shown. Next: B3w when a warning applies, else B4.

**B3d. A typed value does not fit the approval.**

> Instruction: Is this a typing mistake? Type y to type them again, or n to keep them.

`y` asks both prompts again; `n` keeps them. Next: B3w or B4.

**B3w. Lock warnings (12-06 rule, unchanged conditions).** One instruction per warning; `?` shows today's full text
(mr:crates/mr-sitting/src/tipcheck.rs:231@88a355c6b, :237, :242), then: "Then approve the wallet again on the
desktop; no backup exists yet."

> Instruction: Approval is <n> blocks old. To count locks from today, type stop and approve again. Else type KEEP APPROVED LOCKS.
> Instruction: Lock at block <lock> is open or opens within 144 blocks. Too soon? Type stop, else KEEP APPROVED LOCKS.
> Instruction: Lock on <date> is open or opens within a day. Too soon? Type stop, else KEEP APPROVED LOCKS.

`KEEP APPROVED LOCKS` goes on; `stop` ends as B-STOP's stop (exit 130, nothing delivered); anything else shows the
line again. Next: B4.

**B4. Randomness source** (root 1 when a seed is grown, then each Drawn seed). Today's choice (mr:crates/mr-sitting/src/session.rs:16@88a355c6b).

> Instruction: How do you want to draw root 1's random bits? Press Enter for dice, hand-checkable.

For a Drawn seed "root 1's" reads "seed <L>'s". Acted on: today's four numbered sources. `?`: today's option texts.
Default: Enter = 1, dice, hand-checkable (D3). Other: 2, 3, 4 as today. Next: B5.

**B5. Dice.** Today's entry (mr:crates/mr-sitting/src/tui.rs:1558@88a355c6b).

> Instruction: Roll one die and type each result, 1 to 6, as it lands.

Acted on: the roll counter and the roll-to-bit table, as today. `?`: today's dice text. Default: none. When the last
roll is in, the next screen follows at once: "Dice entry complete" (tui.rs:1606) is not shown (A4). Next: B4 for
the next Drawn seed, else B5p when a switch is on, else B6. No passphrase is asked unless a seed's switch is on (D4,
STOP-2 (a)); root 1 is never asked.

**B5p. Passphrase** (each switched-on seed, in letter order, after the sitting's last roll and before B6; for grown
and Drawn seeds alike). Today's hidden entry and confirmation
(mr:crates/mr-sitting/src/session.rs:3723-3760@88a355c6b) with its Yes/No question skipped; an empty passphrase is
refused, as today's explicit Yes. The "Seed passphrase choice recorded" screen is not shown (A4).

> Instruction: Type seed <L>'s passphrase (hidden), then press Enter. Then type it again to confirm.

`?`: today's passphrase text. Default: none. Next: the next switched-on seed's B5p, else B6.

**B6. Wallet made and checked.** Merges today's finalize and wallet-check screens
(mr:crates/mr-sitting/src/session.rs:1817@88a355c6b and the check detail after it).

> Shows: Wallet <set id> is made and checked.
> Instruction: Press Enter to make the seed backups.

`?`: today's finalize and check texts (set id, digest, seat checks, "verify: passed"). Default: Enter. A failed
check keeps today's texts and stops as today. Next: B7.

**B7. Backup form (A2, D2).** One question for every secret backup of the sitting.

> Instruction: Make every seed backup on printed paper? Press Enter for yes, or type hand, steel or both.

When this route cannot print (no RAM folder, today's condition for `P`, mr:crates/mr-sitting/src/tui.rs:1225-1230@88a355c6b):

> Instruction: Make every seed backup on paper, by hand? Press Enter for yes, or type steel or both.

`?`: "A printed backup has the 24 words, the ms1 string, an ms1 QR code and a CompactSeedQR. By hand you copy the
words and the ms1 string. Steel needs the SeedHammer. Both makes one paper and one steel copy, each checked."
Default: Enter. Other: `hand`, `steel`, `both`; anything else shows the line again. Steel copies run today's
steel steps (SI-7e, unchanged) in the order of 3.2. Next: B8 for the first backup (with `steel`, today's steel steps
for it).

**B8. Make one backup** (paper). Today's record screen (mr:crates/mr-sitting/src/session.rs:4220-4300@88a355c6b):
title ("KEEP; DO NOT LOAD" for root 1, "SEED C" for seed C), the 24 words, the ms1 string; for root 1 also the
roll-to-bit lines (D3) and, moved here from the passphrase screen, "Root 1 fingerprint: <fp>."

> Instruction: Press Enter to print root 1's backup page.

By hand (for seed C the fill reads "seed C's"):

> Instruction: Write root 1's 24 words and ms1 string on paper, then press Enter.

After Enter on a printed backup, today's viewer step, cut:

> Instruction: Open <path> in an offline viewer and print one page. Close it, then press Enter.

Enter removes the RAM copy, as today. `?`: today's show text and the fingerprint sentence (ST-PP-09, unchanged
words). Other: `q` today's backup viewer. Next: B9.

**B9. Check the backup (A3).** Straight from B8; today's seed form (E-SIT-65) with this instruction (for seed C the
fill reads "seed C's"):

> Instruction: Scan the ms1 QR on root 1's page, or type its 24 words from the page, not memory.

A match goes on at once (no Enter); the next screen's first line is:

> Shows: Root 1's backup matches.

A mismatch shows today's result line ("SEED DID NOT MATCH" or "COULD NOT READ SEED") and B9m. Next: B10 after the check
that covers seed B (seed B's own when Drawn, else root 1's); B11 after seed C's; else B8 for the next backup in order.
With `steel`, the steel read-back takes B9's place in this rule.

**B9m. Mismatch menu** (SI-MM, cut).

> Instruction: No match. Type a: type again, e: make again, f: make on <form>, q: stop.

`<form>` is steel for a paper copy and paper for a steel copy; where SI-MM offers no `f`, the line has no "f: make on
<form>,". `a` repeats B9, `e` repeats B8, `f` as SI-MM, `q` B-STOP. Next: as chosen.

**B10. The owner's seed on the owner's device (D10).** A new TUI screen: seed B's CompactSeedQR, drawn large. Shown
only after a checked backup covers seed B (3.2).

> Shows: Seed B fingerprint: <fp>.
> Instruction: Scan this QR with <owner>'s signing device. Check it shows fingerprint <fp>, then press Enter.

When seed B's switch is on, the instruction reads instead (a CompactSeedQR carries no passphrase; the fingerprint
shown is the one with the passphrase):

> Instruction: With a passphrase, type it on the device after the scan. Check it shows fingerprint <fp>, then press Enter.

`?` (grown): "Seed B grows from root 1, so root 1's backup restores it: seed B gets no backup of its own. Load it on
a new device, or on one whose own seed is backed up." `?` (Drawn): "Seed B's own backup, made above, restores it."
Default: Enter (the sitting cannot see the device; Enter goes on in every case). Footer: "w: show the words. d: the
device shows another fingerprint." `w` shows seed B's 24 words in the QR's place (today's grown-key words screen,
session.rs:4283) and `w` again shows the QR; Enter goes on from either. `d`, "the device shows another
fingerprint", when the switch is off:

> Instruction: The device holds another seed or passphrase. Wipe it, scan this QR again, then press Enter.

and when the switch is on:

> Instruction: The device holds another seed or passphrase. Type seed <L>'s passphrase on it, or wipe it and scan again.

Next: B8 for seed C's backup (with `steel`, today's steel steps for it).

**B11. The heir's seed on the heir's device (D10).** The same screen for seed C, shown only after seed C's check.

> Shows: Seed C fingerprint: <fp>.
> Instruction: If <heir>'s signing device is here, scan this QR with it. Otherwise press Enter.

When seed C's switch is on, the instruction reads instead:

> Instruction: If <heir>'s device is here, scan this QR, then type seed C's passphrase on it. Otherwise press Enter.

`?`: "<heir> can load seed C later from the CompactSeedQR on seed C's backup page." Default: Enter. Other: `w`, `d`
as B10 (its `d` line is the one above, with seed C's letter). Next: with `both`, today's steel steps for every
backup in 3.2's order, then B12; else B12.

**B12. Recovery sheet offer** (SI-PHOTO; shown only when its memory probe passes, as today).

> Instruction: Also print one recovery sheet with every seed? Press Enter for no, or type sheet.

`?`: today's text (mr:crates/mr-sitting/src/session/photo_r2.rs:6@88a355c6b). Default: Enter = no. Other: `sheet`
runs today's sheet screens, unchanged. Next: B13.

**B13. Deliver.** Replaces today's two deliver screens (mr:crates/mr-sitting/src/session/si_end_r2.rs:248@88a355c6b, :291).

> Instruction: Every seed backup is made and checked. Press Enter to deliver the wallet to the desktop.

Default: Enter. Next: B14.

**B14. End.** Today's result check line kept (mr:crates/mr-sitting/src/session/si_end_r2.rs:379@88a355c6b).

> Shows: Result check for the desktop: <xxxx xxxx xxxx xxxx>.
> Instruction: Keep this screen open until the desktop shows the wallet, then press Enter.

Enter wipes and ends as today (exit 0). The wallet is delivered: B-STOP is never shown from B13's Enter on; Ctrl-Q and
Ctrl-C keep today's behaviour after delivery.

**B-STOP. Stop question** (`q` in B9m; `stop` typed at B3w). Replaces STOP_Q (mr:crates/mr-sitting/src/session/backups_r2.rs:7@88a355c6b).

> Instruction: Stop the sitting? Nothing is delivered, and no seed made here is ever used. Type stop, or press Enter.

`stop` ends with today's typed stop (exit 130); Enter returns to the screen it came from. `?` after B10 or B11 has shown
a QR: "A seed already scanned into a device is not part of any wallet: wipe that device." ST-Q-01 gets the same sentence
after B10 or B11 on this route.

**Not shown for this preset** (today's rows from the recon): the inventory and its two optional questions (S16 to
S18; A1), per-item paper-or-steel (S19 to S21; A2), the public items' print question, copies and read-backs (S22,
S32 to S35; D5), "written correctly?" (S24, S28; A3), the passphrase questions and their echo for a seed whose switch
is off (S9 to S12, S30; D4), the seal-the-bag step (S36; moved to K3), "Who can recover what" (S38; its text moves to
A10's More), the "Chain tip" result line (S5), "Dice entry complete" (S8; A4).

### 3.3 GUI after the sitting

**A8. Result.** Today's import. When the result came from another computer, today's compare, cut:

> Instruction: Check the sitting shows this result check, then press "The result check matches".

Acted on: the 16-hex result check, button "The result check matches" (rw:crates/mr-gui/ui/round/create.slint:2679@9397132f).
Next: A10, which opens first (E17, E18); A10's "Continue" goes to A9.

**A9. Step 6, ready.** Replaces OP-2's intro (rw:crates/refugium-view/src/create/walk.rs:651-660@9397132f).

> Instruction: Press Create the wallet to watch this Refugium in Bitcoin Core, then set up the devices.

Acted on: "Create the wallet" (primary), then one row per seed: "Seed B, <owner>: loaded in the sitting" with
"Register" and "Load and register"; "Seed C, <heir>: loads from seed C's backup page" with "Load and register" and
"Later". More: today's OP-2 text. Next: the device walk (W1 to W4) per row; "Open your Refugium"; A10 any time.
For a wallet made from an approval with `preset owner-heir` (the only wallets that meet A10; E17, E18), the wallet
page's "Receive" button is disabled (E18) while no kit's public page is printed and checked; the lines below show on A9
and on the wallet page, beside "Receive" there. While no page is checked:

> Shows: No kit page is printed and checked yet: until one is, this wallet lives only on this computer.

Once one is checked, "Receive" works, and until every kit row is "Packed" (or "Sealed") the same places show instead (E17):

> Shows: Kits not made yet. Print each kit's public page from Kits.

**W1. Load** (rw:crates/refugium-view/src/create/walk.rs:764-790@9397132f). For a seed with its own backup page
(seed C; a Drawn seed B):

> Instruction: Scan the CompactSeedQR on seed C's backup page with <heir>'s signing device, or type its 24 words.

For a grown seed with no page of its own (seed B), with the command `mr-sitting child --network <net> --letters B`
and a copy button under it:

> Instruction: On the offline computer, regrow seed B from root 1's backup with this command.

More: today's Load texts. Buttons as today. Next: W2.

**W2. Fingerprint.** Today's text and buttons, unchanged.

> Instruction: On the device, show its master key fingerprint. Does it show <fp>?

"It does not match" shows, from the walk's `WalkSeed.passphrase` for the seed being loaded (<L> is its letter). Switch off:

> Instruction: The device holds another seed or passphrase. Wipe it and load seed <L> again.

Switch on:

> Instruction: The device holds another seed or passphrase. Type seed <L>'s passphrase on it, or wipe it and load again.

**W3. Register.**

> Instruction: Register <refuge> on the device: open its registration file or QR code, and accept it.

More: today's text (the Coldcard Skip Checks sentence). **W4. Address**, today's text:

> Instruction: On the device, show the first address of <refuge> (index 0). Does it show this one?

While E18 holds, W4's More adds: "Do not send coins here until a kit page is printed and checked."

## 4. KITS (GUI, the day of the sitting or any later day; D5)

**A10. Kits.** A new page, opened first after A8 (its "Continue" goes to A9) and later by a "Kits" button on the wallet
page and on step 6.

> Instruction: Make each kit: print its public page, check it, then pack it with its seed backup.

Acted on: one row per kit. "<owner>'s kit: root 1's backup (only when a seed is grown), made in the sitting, and this
public page." and "<heir>'s kit: seed C's backup, made in the sitting, and this public page. Sealed." (a Drawn seed B
adds "seed B's backup" to the owner's row). Each row: "Print public page", "Check the page", and its status. Each
row keeps two saved facts: the check (not printed; printed, not read back; printed and checked) and a Packed (or Sealed)
box. The box can be ticked only after the page is printed (before that it is disabled); it can be un-ticked, and it
never changes the check. "Receive" works when any row's check is "printed and checked", whatever its box (E18). E17's
line shows until every row's box is ticked. Both facts are saved in the `.refugium` file with the rest of the Refugium
by today's autosave after each change, with no Save press (rw:crates/mr-gui/src/save_load.rs:9@9397132f), so E17 and
E18 hold after the file is closed and opened again and a crash between a change and a Save loses nothing the autosave
had written. More: "A public page holds no
secret: whoever finds it sees this wallet's coins, never spends them." then today's "Who can recover what" text
(mr:crates/mr-sitting/src/session/si_end_r2.rs:10@88a355c6b). The page shows, for each kit, the items of its public
page: the Refugium card (mr1) and the key plates (mk1) of every seat, passphrase seeds included (STOP-3 (a) as amended
by STOP-4), and the kit notes. Each seed's passphrase state comes from the accepted approval's `sitting.make` entries,
never from the draft. On a restored wallet (no accepted approval) A10 has one row, "Public page": the card and exactly
the key plates read at R3, and no other plate. Default: none. Next: K1, K2, K3.

**K1. Print the public page.**

> Instruction: Choose where to save <kit>'s public page, then print it from your browser.

Acted on: a save dialog prefilled `<folder of the .refugium file>/<kit title> public page.html`; after the save the
GUI opens the file with the system's default browser. The page: kit title, wallet name, set id, then per item its
QR code with its string under it, then, for each seat whose switch is on in the accepted approval, one warning line
(STOP-4, based on PASSPHRASE_TEST_NOTE, mr:crates/mr-codec/src/kits.rs:35@88a355c6b; `<L>` the seat's letter), then the
kit notes:

> Printed: Seed <L> has a passphrase. Anyone holding this page and a backup that regrows seed <L> can test passphrase guesses offline. Use a long passphrase and never store it with the kit.

On a restored wallet's "Public page" the state is unknown, so the page prints one general line instead:

> Printed: If a seed here has a passphrase, anyone holding this page and a backup that regrows that seed can test passphrase guesses offline. Use a long passphrase and never store it with the kit.

With every switch off and on a created wallet, no warning line is printed. Every string comes from the accepted
result; each seat's passphrase state comes from the accepted approval's `sitting.make` entries, never from the draft.
The page's item list is written by the GUI from the page as printed; mr's kit lines that list items (`  mk1 plates:`,
`  card:`, plate lines) are not copied; mr's note lines that list no items (passphrase, seat-check and sealed-bag
notes) are copied unchanged. Next: K2.

**K2. Check the page** (offered, may be skipped; walk-qr3 2026-12-12).

> Instruction: Scan each QR code on <kit>'s printed page, or type the string under it.

Acted on: a field and the page's checklist; each item ticks when its string equals the accepted result's. The field
applies R3's seed-backup rule (below). When all tick, the status reads:

> Shows: <kit>: public page printed and checked.

A string that matches no item:

> Instruction: That string is not on <kit>'s page. Scan the next QR, or print the page again.

Other: "Skip the check" sets this status, and the row keeps "Check the page":

> Shows: <kit>: public page printed, not read back.

Only "printed and checked" lets "Receive" work (E18); "not read back" does not. The Packed box (K3) is a separate
fact (A10): skipping the check and then ticking Packed leaves "Receive" off. Next: K3.

**K3. Pack the kit.**

> Instruction: Put root 1's backup and this page in <owner>'s kit, and keep it safe.
> Instruction: Seal this page in the tamper-evident bag, and seed C's backup in its own envelope.

With both seeds Drawn there is no root 1: the first line reads "seed B's backup" where it reads "root 1's backup". The
second line is a Sealed heir kit's (today's SI-BAG, minus the typed word). Acted on: a "Packed" (or "Sealed") check
box; it replaces typing `sealed`. It is disabled until the page is printed (A10). Next: A10.

For each seat whose switch is on in the accepted approval and whose key plate is on this page, when this kit holds a
backup that regrows that seed (root 1's backup when the seed is grown; the seed's own backup when it is Drawn), K3
also shows one line (<L> the seat's letter), so the holder sees that packing them together is the risk the page warns
of:

> Shows: Seed <L> has a passphrase, and this kit holds its key plate and a backup of it. Use a long passphrase; never store it here.

## 5. RESTORE

### 5.1 Owner restore (fresh desktop; the owner holds root 1's backup and the public page)

**R1.** A1 with "Open a Refugium from its plates". **R2.** Today's Node page, unchanged.

**R3. Scan the public page.** Today's restore scan panel (rw:crates/mr-gui/ui/round/restore.slint:225-266@9397132f).

> Instruction: Scan each QR code on your kit's public page, or type the string under it.

Acted on: the "Scan a public record" field and the list of records read. "More options" holds "Import kit file…",
"Paste whole kit" and today's creator-photo text. Default: when the card and every key plate are read, the panel
checks at once: today's "Review and check" and "Check" clicks go. The field applies the seed rule
(rw:crates/refugium-view/src/field_guard.rs:5-15@9397132f) on every edit and again to the whole value at Enter. For
this field the rule also refuses a value holding a piece (between spaces or line ends) of only 48 or 96 decimal digits
(a Standard SeedQR) or of only 32 or 64 hex digits (a CompactSeedQR from a hex-mode reader; 32 hex digits whose two
halves match are one card digest scanned twice, and pass), a value holding a control character other than a tab or a
line end (a binary QR read as text; no public record holds one), and, at Enter, a value whose every word is a list word
(a word-list QR read one word per line). No public record takes any of these forms. A refused value is cleared, never added to the list or the restore
draft, and never echoed; the clipboard is cleared as today. After a refusal the field drops every key until the next
Enter (the rest of a scanner's string), and the line below stays until the holder's next scan. The field then shows:

> Instruction: That is a seed backup. Treat that seed as exposed, and never scan it here. More says what to do.

More: the seed rule's text, verbatim (SEED_RULE_TEXT, field_guard.rs). H3's field and K2's field apply the same rule
and show the same line. So do Restore's Card strings, Card digest, Key plate and Seat check fields, each keeping its own
length limit. Next: R4.

**R4. Checked.**

> Shows: mr checked the Refugium plate, the key plates and every seat.
> Instruction: Press Watch this Refugium to make its watch-only wallet in Bitcoin Core.

Acted on: "Watch this Refugium" (rw:crates/refugium-view/src/restore/texts.rs:47@9397132f); it also creates the
wallet: today's second click, "Create the wallet", goes. More: today's wallet-file notice. Next: the wallet, whose
"Set up a signing device" button opens R5. On a restored wallet "Receive" works at once: the holder holds a public
page already (E18 does not apply).

### 5.2 Heir restore (GUI and signing device only, D9; the heir holds seed C's backup page and the public page)

**H1 to H3.** R1 to R3 with the heir's public page (STOP-3). **H4.** R4. **H5.** R5 with <heir>'s device: W1r from
seed C's page, W2r, W3, W4. No offline computer, no `restore-sheet`, no seat check of seat @0.

### 5.3 Signing devices on a restored wallet

**R5. Set up a signing device.** A restored owner-heir wallet has no hand-back: it knows no names, no seed origins and
no backup pages. It knows each seat's letter (the card's seat map, mr:crates/mr-codec/src/card.rs:974@88a355c6b), each
seat's fingerprint (the card and the key plates read at R3) and what each seat spends (the card's paths: seat @0
"spends any time", seat @1 "spends after block <lock>"). R5 is built from these each time the wallet opens; no mr
format changes. R5 applies only when the card's policy is the owner-heir or owner-heir-tr template (two seats; seat @0
spends any time, seat @1 after one absolute lock). For any other restored card the wallet page keeps today's device
walk and shows no R5 button. The wallet page shows one button, "Set up a signing device", and no per-seed rows: the GUI cannot tell
who restored. A finished setup is saved as today's walk record under the matched seat's letter.

**W1r. Load.**

> Instruction: Scan the CompactSeedQR on page SEED B or SEED C, or type its words. Never load KEEP; DO NOT LOAD.

Buttons: "Loaded" (primary) and "The device already holds my seed", both to W2r; "My only page says KEEP; DO NOT
LOAD", to W1g. More: "A page titled KEEP; DO NOT LOAD is a root: it regrows seeds and never goes on a signing
device. If you loaded it, wipe the device now."

**W1g. Regrow from root 1.**

> Instruction: On the offline computer, regrow your seed from root 1's page with your seat's command below.

Acted on: one row per seat: its spend label and `mr-sitting child --network <net> --letters <L>` (<L> the card's letter
for that seat) with a copy button. More: today's grown Load text. Button "Loaded", to W2r.

**W2r. Which seat.**

> Instruction: On the device, show its master key fingerprint. Which of these does it show?

Acted on: one button per seat, "<fp>: spends any time" and "<fp>: spends after block <lock>", and "None of these". A
seat's button leads to W3 and W4 for that seat (today's texts), then the wallet. "None of these" shows:

> Instruction: No match. Type the seed's passphrase on the device if it has one; else wipe it and load again.

with the seat buttons kept under it (a passphrase typed on the device is then checked again by a seat's button) and
"Back" to W1r.

## 6. Edge cases (decided)

| # | Case | Decision |
|---|---|---|
| E1 | No node, or a node not synced | STOP-1 (a): A6's typed-height form, checked by H1 to H3 and C1's checkpoint (E16); the sitting shows the typed values in B3, Enter accepts |
| E2 | A height typed in B3 disagrees with the approval | 12-06 doubts unchanged; B3d asks; `n` keeps the typed values; no lock changes |
| E3 | Stale approval (confirmed tip 10,000 or more blocks past the approved height) | B3w's first line; typed `KEEP APPROVED LOCKS`, or `stop`; locks kept on KEEP. With Enter at B3 the confirmed tip is the approved one, so this warning arises only after `e` (D11 amends 12-06) |
| E4 | A lock is open, or opens fewer than 144 blocks after the confirmed tip | B3w's second (height) or third (time) line; same acknowledgement or `stop` |
| E5 | An independent seed is chosen (A4 "Drawn in the sitting") | B4 and B5 draw it; it gets its own backup (B8, B9), not skippable; B10 (seed B) or B11 (seed C) follows its check; with `both`, its paper check. Test networks keep today's whole-sitting `skip` |
| E6 | Read-back mismatch | B9m; no Enter skips a seed backup |
| E7 | Quit mid-sitting | Ctrl-Q or Ctrl-C: today's quit question; `q` in B9m or `stop` at B3w: B-STOP's stop, exit 130; nothing delivered, as today. Never after delivery (B14) |
| E8 | Kit page check skipped | K2's "not read back" check; the row keeps offering the check; "Receive" stays off (E18), even when the row's Packed box is ticked |
| E9 | Heir with words only, no QR scanner | R3 and H3 accept typed strings; W1 offers typing the 24 words on the device; on a restored wallet, W1r offers the words too |
| E10 | Device shows another fingerprint | Sitting: B10 or B11's `d` line; GUI: W2's "It does not match" line, or on a restored wallet W2r's "None of these" line |
| E11 | The heir's device is not at the sitting | B11: Enter; the heir loads later (W1) |
| E12 | The sitting cannot print | B7's second form; B8's by-hand line |
| E13 | A seed's passphrase is turned on | STOP-2 (a): B5p after the last roll; B10, B11, their `d` line and W2 tell the holder to type the passphrase on the device; the fingerprint shown is the one with the passphrase |
| E14 | Kits made on a later day | A10 opens from the wallet page any day; the public pages come from the accepted result |
| E15 | A holder loads root 1 (KEEP; DO NOT LOAD) onto a device | W1r forbids it by title; root 1's fingerprint matches no seat, so W2r's "None of these" line says to wipe the device; W1r's More says wipe now |
| E16 | A typed height (no node) does not fit the date, or is below the release checkpoint, or the date is before the checkpoint's day (a wrong computer clock) | A6 shows C1's one line (it names the height and the date); Approve stays disabled until either is retyped to fit or "These values are right" is pressed. A6 shows one line at a time in the order H1, H2, H3, then C1 |
| E17 | Kits not made | Only for a wallet made from an approval with `preset owner-heir`: until every kit row's Packed (or Sealed) box is ticked, A9 and the wallet page show "Kits not made yet. Print each kit's public page from Kits."; the checks and boxes are saved in the `.refugium` file at each change. A restored wallet shows no E17 line |
| E18 | Desktop lost before any public page is printed and checked | Only a wallet made from an approval with `preset owner-heir` has this rule; every other wallet's Receive is unchanged (a wallet from another preset, the legacy plan route or Build my own, and a restored wallet). Until one kit page is printed and checked, "Receive" is off and A9 and the wallet page show "No kit page is printed and checked yet: until one is, this wallet lives only on this computer."; A8 opens A10 first. A skipped check (K2) does not count, and ticking Packed does not make it count; W4's More says not to send coins here. A restored wallet is exempt (R4) |
| E19 | A seed's passphrase switch is on | A4 shows its warning line beside the switch (it names the remedy, a long passphrase); every kit page prints K1's warning line (same remedy, and never store the passphrase with the kit); K3 shows its line for a kit that holds a backup regrowing the seed; the key plate is on every page; nothing is refused (STOP-4) |

## 7. Refusals, warnings and exit codes that change

- Exit codes: none change (mr-sitting's closed scheme, mr:design/SPEC_mr_sitting.md:99-106@88a355c6b).
- Refusals added: A6's fields refuse input (H1 to H3; Approve stays disabled) and a typed height that does not fit
  (E16; overridden by "These values are right"); R3, H3 and K2 refuse and clear a seed backup (the line of R3);
  B5p refuses an empty passphrase, as today's explicit Yes. "Receive" is disabled until a kit page is printed and
  checked (E18). None removed.
- Warnings: B3w's three lines replace the visible text of today's three tip warnings (their full text moves to `?`);
  conditions and the typed acknowledgement are unchanged, and each line names its remedy. B3d's question replaces
  MISTAKE_ASK (mr:crates/mr-sitting/src/tipcheck.rs:170@88a355c6b). New GUI lines: K2's no-match line; W2's two
  mismatch lines; A4's passphrase warning, K1's printed passphrase warnings and K3's passphrase line (warn, never refuse; each
  names the remedy, a long passphrase); E17's and E18's lines (for an owner-heir wallet only) and W4's More line.
- Removed prompts: listed under "Not shown for this preset" (3.2) and A6's removal of G12's fields.

## 8. Pictures (D8)

Style shared by every prompt: flat vector illustration, soft muted colours (slate blue, warm sand, off-white),
thick rounded outlines, no brand names or logos, no readable text, plain light background, 4:3 landscape.

| # | Screen | Replaces | Prompt |
|---|---|---|---|
| P1 | B5 | the dice paragraph under `?` | Flat vector illustration, soft muted colours (slate blue, warm sand, off-white), thick rounded outlines, plain light background, 4:3. A hand rolls one six-sided die on a wooden table; beside it a laptop with no network cable shows a grid of small boxes filling with dots. No text, no logos. |
| P2 | B8 | the "what a backup page holds" sentence | Same style. One printed sheet of paper lying flat: two square QR codes side by side at the top, below them four neat columns of short grey placeholder bars standing for words, and one long grey bar for a code string. A small padlock icon in a corner. No readable text, no logos. |
| P3 | B10, B11, W1 | the load instructions | Same style. A small handheld signing device with a camera window held up to a computer screen that shows one large square QR code; a soft beam joins the device to the code. No readable text, no logos. |
| P4 | B10, W2 | the fingerprint check | Same style. A handheld signing device and a computer screen side by side, each showing the same short row of eight grey blocks, with a green tick between them. No readable text, no logos. |
| P5 | A10, K3 | the pack-the-kit sentence | Same style. Two kits on a table: one a plain folder holding a printed page with QR codes and a backup sheet; the other a sealed tamper-evident plastic bag holding a printed page, next to a small sealed paper envelope. No readable text, no logos. |
| P6 | R3, H3 | the scan instruction | Same style. A person at a desktop computer holds a printed page with several QR codes up to a small webcam-style scanner; on the screen a checklist fills with green ticks. No readable text, no logos. |

## 9. Tests that change (paths at rw 9397132f and mr 88a355c6b; rule per row)

| # | Test or driver | Rule |
|---|---|---|
| T1 | rw:scripts/offline-sitting-journey.py:254-283@9397132f | The owner-heir walk answers B2 to B14: drop the patterns for the typed tip (256-258), "Dice entry complete" (262), the passphrase question (263), the inventory and y/n questions (264-265), per-item form (266), "written correctly" (268), the passphrase echo (270-271), public strings (272), `sealed` (273); add Enter at B3, B7, B8 and the viewer line, B10, B11. Other walks: Enter at B3 for every policy with a lock (D11); the rest unchanged |
| T2 | rw:scripts/offline_sitting_gui.py:387-535@9397132f | Owner-heir: no "Grown from root 1" clicks (421-433; assert both radios start grown), no folder chooser (333, 436), no "Before your sitting" page (444-470), save before approval (487-495); after the result is read (A8) the next screen is A10, and its Continue goes to A9 |
| T3 | rw:scripts/visible_wallet_journey.py:196-352@9397132f | Restore by R1 to R4 (no `restore-sheet`, lines 60-70 not run for owner-heir); Open walk reads A9's rows; heir walk H1 to H5 through R5 (W1r from seed C's page, W2r picks seat @1); owner walk R4 then R5 through W1g. The creation walk (316-352): after A8 the driver is on A10: K1 save, K2 types each string from the saved page, K3 ticks Packed, Continue to A9, then Receive; a second run presses "Skip the check" and asserts Receive stays disabled with E18's line (R-28) |
| T4 | rw:crates/refugium-view/tests/create_menu.rs:3369@9397132f | `s2_picker_sanitising_reason_and_editor`: keeps Drawn as the default for Build my own; every preset card's default moves to a new row (R-1) |
| T5 | rw:crates/mr-gui/tests/intro_3panel.rs:121-127@9397132f | `intro_a_first_launch_shows_step_1_on_start`: reversed: first launch shows no dialog (A5) |
| T6 | rw:crates/mr-gui/tests/w2_sitting_wiring.rs:2273@9397132f | `approve_without_save_file_opens_save_first`: the save opens at Export (A5), before A6 |
| T7 | rw:crates/mr-gui/tests/w2_sitting_wiring.rs:621@9397132f | `w2_wire_export_spawns`, and `approve_in_ui` (:763): no SittingGuide fields; A6's approve |
| T8 | rw:crates/refugium-view/tests/w2_sitting.rs:4091-4122@9397132f | `approval_records_where_the_chain_reference_came_from`: unchanged for a node; the typed case records `"tip_source": "typed"` and a `median_time` of noon UTC of the shown date (STOP-1 (a)) |
| T9 | rw:crates/refugium-view/tests/create_6_9.rs:374@9397132f | `rv_open_load_and_register_texts`: W1 to W4 instruction lines; the old texts are the More texts |
| T10 | rw:crates/mr-gui/tests/w2_sitting_wiring.rs:2378@9397132f | `w2_wire_offline_retained_approval_keeps_its_tip_until_set_aside`: drives `review_offline` through G12; moves to A6 |
| T11 | mr:crates/mr-sitting/src/tipcheck/tests.rs:12@88a355c6b | HEIGHT_ASK and DATE_ASK rows: the asks run only after `e`; new rows for Enter and the cut lines (all presets, D11) |
| T12 | mr:crates/mr-sitting/tests/w1t_pty.rs:1@88a355c6b | Every match on "Type today's block height": press Enter at B3 instead (all presets with a lock) |
| T13 | mr:crates/mr-sitting/src/session/backups_r2_tests.rs:16@88a355c6b | STOP_Q constant: B-STOP's text; label, md1, form and bag rows unchanged (other presets); new owner-heir rows |
| T14 | mr:crates/mr-sitting/tests/common/drive.rs:1@88a355c6b | The shared driver keeps today's prompts for other presets; an owner-heir arm answers B2 to B14 |
| T15 | mr:crates/mr-sitting/src/session/qr3_backups_tests.rs:1@88a355c6b | Public-item print rows unchanged for other presets; an owner-heir approval never shows the print question |
| T16 | rw:crates/refugium-view/tests/w2_sitting.rs:179-192@9397132f | `w2_make_defaults`: asserts every seed kind starts Draws; for a path from a preset card a Creator seed and an Heir seed start Grown and a Cosigner seed and an Emergency seed start Draws (D1, per kind), Build my own keeps Draws for every kind. Other tests that rely on a preset's Drawn default for a Creator or Heir seed move as the build finds them |
| T17 | rw:scripts/offline-sitting-journey.py:759@9397132f | The `--receive` flow (creation and two optical restores into Receive) does the same kit steps as T3's creation walk: A10's K1, K2, K3, then Continue, so Receive is enabled |

## 10. Build impact (each one FOLLOWUPS `owed-to-build` line)

1. rw: `Make::default_for` gives Grown for a Creator seed and an Heir seed on a preset card, Draws for a Cosigner seed and an Emergency seed on a preset card, and Draws for every kind on Build my own (D1); today it takes only the seed's kind and gives Draws (rw:crates/refugium-view/src/create/menu/seeds.rs:244-247@9397132f), so it learns whether the path came from a preset card. Tests: T4, T16, R-1, R-31.
2. rw: A1 no first-launch dialog; A3 default names; A3 passes step 3 by for a preset.
3. rw: A4 layout: two rows with only the Grown and Drawn radios (no Brought, no Made elsewhere on this route), Drawn hint, "More options"; the per-seed "Passphrase" switch (STOP-2 (a)) on every seat's row, the heir's included, with its warning line (STOP-4); the draft and approval carry it in `sitting.make`; A4's three instruction variants.
4. rw: A5 save at Export; the sitting folder `<stem>-sitting` next to the file; no folder chooser by default.
5. rw: A6 replaces SittingGuide and the approval screen for every preset; no Unix-seconds field anywhere; the no-node form (STOP-1 (a)) with H1 to H3; the per-network checkpoint table (main, testnet, signet) and its check by tipcheck's rule (C1, E16); the release checklist step that refreshes the checkpoints from a synced node of each network; A6's one-line-at-a-time order (H1, H2, H3, then C1) and C1's line with its More.
6. rw: A7 per route, A8, A9 cut texts; W1 to W4 instruction lines with the old texts behind More; seed C's load text uses its page; W2's two mismatch lines.
7. rw: A10 Kits page (opened first after A8), K1 HTML public page (QR per item, strings from the accepted result, the passphrase warning lines), K2 check with skip and status, K3 check box and its passphrase line; each kit's two facts (the check; the Packed box) saved in the `.refugium` file by the autosave at each change; E17 and E18 lines and W4's More line, for a wallet made from an approval with `preset owner-heir` only; "Receive" disabled until one kit page is printed and checked.
8. rw: the owner-heir approval's kit inventory for the sitting lists secret backups only (D5); public items are the GUI's.
9. rw: R3 checks at once; R4 one click watches and creates the wallet. R5: the restored owner-heir (or owner-heir-tr) wallet's device walk (W1r, W1g, W2r) from the card's seat letters, fingerprints and paths, with today's device walk for any other restored card; no hand-back read. R3, H3 and K2 refuse and clear seed backups (the seed rule widened to SeedQR forms, to a control character other than a tab or a line end, and at Enter to a value of only list words; drop-until-Enter).
10. mr: owner-heir route order of 3.2 (B2 list, B6 merge, B7 one form, B8 by-hand line, B9 match without Enter); one backup at a time, the `steel` and `both` order.
11. mr: B3 prefilled tip check with `e`, B3d and B3w lines (with `stop`), D11, every policy with a lock; the approval review line shows dates.
12. mr: B5p after the last roll; no passphrase question unless a seed's switch is on; the switch's reading from `sitting.make`.
13. mr: B10 and B11 on-screen CompactSeedQR with fingerprint, `w` and `d` keys, and their passphrase lines.
14. mr: B12 and B13 cut lines; B-STOP's text for every route; Esc keeps §T4 and Ctrl-Q keeps ST-Q-01; no stop question after delivery.
15. rw and mr: pictures P1 to P6 placed once Brian supplies them.
16. rw and mr: the toolkit manual's mr-sitting pages follow the printed-text changes (no flag changes).

## 11. Spec sentence to test

Row names are the TRACE names a plan gives these tests (R-n rw, M-n mr); each runs by exact name.

| Spec | Row | Expected |
|---|---|---|
| A1 first launch | R-2 `moh_a1_first_launch_shows_no_intro` | Start shows; no dialog; "How Refugium works" opens it |
| A3 names, step 3 | R-3 `moh_a3_preset_defaults_names_and_passes_step_3` | Owner, Heir; Continue lands on step 4 |
| A4 defaults (D1) | R-1 `moh_a4_every_preset_seeds_default_by_kind` | every preset card's Creator and Heir rows `Make::Grown` and its Cosigner and Emergency rows `Make::Draws` (owner-heir and at least one other preset); Build my own rows `Make::Draws` |
| A4 Drawn hint | R-4 `moh_a4_drawn_seed_shows_own_backup_hint` | the hint line under a Drawn row |
| A5 save first, folder | R-5 `moh_a5_export_saves_first_and_folder_is_next_to_file` | dialog at Export; plan in `<stem>-sitting/` |
| A6 node tip | R-6 `moh_a6_approval_shows_node_tip_as_date` | first line with `<height>` and `<date>`; no 10-digit number on the page |
| A6 no node | R-7 `moh_a6_no_node_asks_height_only` | empty height field, date prefilled, approve disabled until typed; H1 for "92a", H2 for 0 and (mainnet) 92,700, H3 for "14/12/2026"; "927 000" and "927,000" accepted |
| A9 and W1 | R-8 `moh_w1_grown_seed_with_own_page_loads_from_page` | seed C's W1 line names its backup page, not `mr-sitting child` |
| A10 to K3 | R-9 `moh_k1_public_page_strings_equal_result` | every string on the page equals the accepted result's |
| K2 skip | R-10 `moh_k2_skip_marks_not_read_back` | status "public page printed, not read back" |
| K2 mismatch | R-11 `moh_k2_unknown_string_line` | K2's no-match line; nothing ticks |
| R3, R4 | R-12 `moh_r3_scan_checks_at_once_and_watch_creates` | no "Review and check" click; one click makes the wallet |
| R5 | R-13 `moh_r5_restored_wallet_offers_device_setup` | a restored owner-heir wallet shows "Set up a signing device" and no seed rows; W1r's line; no `mr-sitting child` on W1r; a restored `2of3-heir` card shows today's device walk and no R5 button, never W2r's labels |
| W2r | R-14 `moh_r5_w2r_matches_fingerprint_to_seat` | one button per seat with its fingerprint from the plates; a pick leads to W3 for that seat; "None of these" shows the no-match line; root 1's fingerprint is not offered |
| W1g | R-15 `moh_r5_w1g_letter_equals_sitting_letter` | create then restore: each W1g command's `--letters` equals the letter the sitting gave that seat |
| A7 | R-16 `moh_a7_instruction_per_route` | three routes, three lines; the copy route shows the read button |
| A8 | R-17 `moh_a8_compare_line` | the cut line and the "The result check matches" button |
| A9 | R-18 `moh_a9_rows_per_seed` | the row texts for seed B and seed C; "Register", "Load and register", "Later" |
| W1 create | R-19 `moh_w1_grown_owner_seed_create_walk` | seed B grown: W1's regrow line and `mr-sitting child --letters B` |
| K1 | R-20 `moh_k1_save_path_and_browser_open` | the save dialog prefilled `<folder>/<kit title> public page.html`; the file opens in the browser |
| K3 | R-21 `moh_k3_packed_checkbox` | the check box sets "Packed" ("Sealed" for a Sealed heir kit); no typed word |
| A4 switch | R-22 `moh_a4_passphrase_switch_records_in_approval` | every seat's row, the heir's included, has the switch, off by default; on is recorded in the draft and in the approval's `sitting.make` entry; root 1 has none |
| A6 checkpoint (C1) | R-23 `moh_a6_typed_height_misfit_asks` | typed 92,700 on signet: C1's line shows and Approve is disabled; a height that fits its date passes; "These values are right" enables Approve and records `typing_confirmed`; regtest is not checked; a node's height is not checked; a right height with a date two years before the checkpoint shows C1's line (it names the date), and editing the date to today's clears it |
| R3, H3, K2 seed scan | R-24 `moh_public_scan_refuses_seed_backups` | ms1, 24 words, 96 digits, 64 hex, a value with a control character (a binary QR read as text), a word-list QR read one word per line (refused at Enter) and a wedge-typed ms1 (one key per edit); 32 hex digits with matching halves pass; a Restore field (Card strings, Card digest, Key plate, Seat check) refuses the same: each clears, the line shows and stays, nothing is listed or stored |
| W2 | R-25 `moh_w2_mismatch_line_names_seed_and_passphrase` | the two mismatch lines of W2 with <L> filled |
| K1 notes | R-26 `moh_k1_page_items_and_passphrase_plates` | a page lists the items it prints; with a switch on for any seat, every page carries every seat's key plate and, per such seat, K1's printed warning line, ending "Use a long passphrase and never store it with the kit."; K3 shows its line for a seat whose passphrase and key plate sit with a backup of it; with every switch off, no warning line |
| A8, A10, E17, E18 | R-27 `moh_kits_status_persists_and_reminds` | A8's Next opens A10 first; each kit's check and Packed box are saved in the `.refugium` file at each change, with no Save press, and read back after a reopen; E17's line shows until every row's box is ticked |
| E18 | R-28 `moh_receive_off_until_kit_page_checked` | "Receive" is disabled with E18's line until one kit page is printed and checked; a skipped check keeps it off; ticking Packed after "Skip the check" leaves Receive off; ticking Packed before printing is refused (the box is disabled); one row checked turns Receive on whatever its box; W4's address screen carries its More sentence while E18 holds; a Build my own wallet and a restored wallet show Receive on and no E17 or E18 line |
| A4 warning | R-29 `moh_a4_passphrase_switch_shows_warning` | the switch on shows A4's warning line beside it, ending "Use a long passphrase.", with no extra screen and no extra Enter; off removes it; the switch stays on; with a switch on, A4's instruction is "Grown seeds share root 1's backup, but a passphrase seed also needs its passphrase. Press Export when ready." |
| K1 restored | R-30 `moh_k1_restored_page_general_warning` | a restored wallet's "Public page" holds the card and exactly the key plates read at R3, and K1's general warning line (ending "Use a long passphrase and never store it with the kit.") |
| D1 per kind | R-31 `moh_d1_quorum_presets_default_by_kind` | `2of3-heir`: the Creator and Heir rows start Grown and both Cosigner rows start Draws; `3of5-2heirs`: the Creator and both Heir rows start Grown and the four Cosigner rows start Draws; no Emergency row starts Grown; a holder can change any row |
| A6 one line at a time | R-32 `moh_a6_one_line_order_h1_h2_h3_c1` | each pair shows one line: H1 with H3 shows H1; H2 with H3 shows H2; H3 with a misfit shows H3 and no C1 line; C1's misfit with the doubt question shows C1's line, and "These values are right" clears both; fixing a shown line shows the next that applies; "both checks apply, one press answers both" |
| A4 kinds | R-33 `moh_a4_owner_heir_offers_grown_and_drawn_only` | on the owner-heir route each A4 row offers exactly W2-S-02 and W2-S-01 and the Passphrase switch; no "Brought", no "Made elsewhere" anywhere on A4 or in its More options; Build my own still offers both |
| B2 to B14 order | M-1 `moh_sitting_owner_heir_screen_order` | the screens of 3.2 in order, nothing from "Not shown" |
| B3 Enter | M-2 `moh_b3_enter_confirms_approved_tip` | no HEIGHT_ASK; confirmed tip equals the approval's |
| B3 e, B3d | M-3 `moh_b3_edit_asks_and_doubts` | HEIGHT_ASK, DATE_ASK, B3d's line on a low height |
| B3w | M-4 `moh_b3w_stale_and_soon_lines` | B3w's three lines (stale, height, time); `KEEP APPROVED LOCKS` goes on; `stop` exits 130 with nothing delivered |
| B5 (A4) | M-5 `moh_b5_no_dice_complete_screen` | the next screen follows the last roll |
| D4 | M-6 `moh_no_passphrase_question` | every switch off: no "Use a BIP39 passphrase" and no B5p on the route |
| B7 | M-7 `moh_b7_one_form_question` | one question; Enter prints every backup |
| B9 (A3) | M-8 `moh_b9_readback_without_written_correctly` | no "correctly?" line; a match needs no Enter |
| B9m | M-9 `moh_b9m_menu_line` | the cut line, with and without `f` |
| B10 | M-10 `moh_b10_compactseedqr_and_fingerprint` | QR drawn; fingerprint equals seed B's |
| B10 `d` | M-11 `moh_b10_d_line` | the `d` line, then the QR again |
| B11 | M-12 `moh_b11_heir_qr_enter_skips` | Enter goes to B12 |
| E5 | M-13 `moh_drawn_owner_seed_gets_backup_then_qr` | seed B's B8, B9, then B10; seed B's QR is never shown between root 1's B9 and seed B's B8 |
| B-STOP | M-14 `moh_stop_question_text` | the cut line; `stop` exits 130 |
| B13, B14 | M-15 `moh_deliver_one_screen_and_end_line` | one deliver screen; the result check line |
| D11 all presets | M-16 `moh_tipcheck_prefilled_for_any_lock` | a non-owner-heir lock policy shows B3 too |
| 3.2 order, steel and both | M-17 `moh_steel_and_both_order` | steel: B10 after root 1's steel read-back, B11 after seed C's; both: B10 and B11 after the paper checks, every steel copy after B11 and before B12; Drawn seed B: its QR only after its own check |
| B14 | M-18 `moh_b14_no_stop_after_delivery` | B14 never shows B-STOP; Enter wipes and exits 0 |
| B5p | M-19 `moh_passphrase_switch_on_grown_seed_asked` | switch on for grown seed B: one hidden entry after root 1's last roll, before B6; key B's fingerprint is the one with the passphrase; root 1 is never asked |
| B10, B11, W2 with a passphrase | M-20 `moh_b10_b11_passphrase_lines` | switch on: B10's and B11's passphrase lines and the `d` line; R-25 checks W2's two lines with <L> filled |
| B2 | M-21 `moh_b2_backup_list` | one line per secret backup in backup order; a Drawn seed B adds its line; no root 1 line when both seeds are Drawn |
| B7 cannot print | M-22 `moh_b7_cannot_print_form` | no RAM folder: the by-hand form of the question |
| B8 | M-23 `moh_b8_hand_and_viewer_lines` | the by-hand line; the viewer line after a print |
| B12 | M-24 `moh_b12_line` | the cut line; Enter = no |
| B10 footer | M-25 `moh_b10_footer_w_toggles` | the footer text; `w` shows the words, `w` again the QR, Enter goes on from either |
| Keys | M-26 `moh_esc_keeps_step_list` | Esc on B2 to B13 opens today's step list, never B-STOP; Ctrl-Q opens ST-Q-01 |
| B-STOP `?` | M-27 `moh_stop_questions_warn_exposed_seed` | after B10 or B11 has shown a QR, B-STOP's `?` and ST-Q-01 carry the "wipe that device" sentence; before, they do not |
| D11 review line | M-28 `moh_review_line_shows_dates_not_unix` | the approval review line shows `<date>` for the median block time and the wallet clock; no 10-digit number on any screen of the route |

## 12. Errata

To rw specs (this branch carries them as entries here; each cited text reads as below for an `owner-heir` journey):

- **E-MOH-1** (rw:design/SPEC_w2_mr_gui_sitting.md:92-94@9397132f, and the coordinator's backup-workflow spec
  co:coordinator/design/SPEC_backup_workflow_v0_1.md:198@a2c8994be, which made every seed start Drawn): on every
  preset card a Creator seed and an Heir seed start on "Grown from root 1" and a Cosigner seed and an Emergency seed start
  Drawn; Build my own keeps Drawn for every kind. Brian: "Set all defaults to grown from a single root", then "Yes" to
  every preset, then "Co-signer/emergency Drawn (Recommended)".
- **E-MOH-2** (rw:design/SPEC_w2_mr_gui_sitting.md:1203-1210@9397132f, W2-28 item 1, and
  co:coordinator/design/SPEC_backup_workflow_v0_1.md:210-211@a2c8994be, SH-5): the guide's height and median-time
  fields go; A6 rules STOP-1 (a) and adds the checkpoint check. Brian: "Let us prefill in date in human readable form
  (never show Unix time stamp ever)".
- **E-MOH-3** (rw:design/SPEC_create_6_9.md:302-304@9397132f, C9-9 item 2): the dialog is not shown by itself; Start's
  button stays. Brian: "I agree a2-a6".
- **E-MOH-4** (co:coordinator/design/SPEC_backup_workflow_v0_1.md:186@a2c8994be, SH-3 "shown for every Shape"):
  a preset passes step 3 by. Brian: "I agree a2-a6".
- **E-MOH-5** (rw:design/SPEC_w14s2_s6_kits.md:101@9397132f, "Engrave these plates, then give each person their
  kit"): an owner-heir kit is its seed backup plus the public page printed from A10. Brian: "kits can be prepared
  later in the gui".
- **E-MOH-6** (rw:design/SPEC_w14s2_s5_seeds.md:103-106@9397132f, W2-P-02): shown behind A4's More. Brian: "Yes. Pictures
  can be helpful too." (D7's ruling, with the word budget).
- **E-MOH-7** (co:coordinator/design/SPEC_backup_workflow_v0_1.md:292-356@a2c8994be, SI-7a to SI-BAG): replaced for
  an owner-heir approval by 3.2 and K3. Brian: "All secrets done at the same time".

To mr specs: mr branch `spec/minimal-owner-heir`, `design/SPEC_mr_sitting.md` §20 E-SIT-73 to E-SIT-81, with a
pointer note at the top of `SPEC_offline_sitting_finalization.md`, `SPEC_w1t_mr_sitting_tui.md` and
`SPEC_sitting_kit_day.md`.

## 13. What the gate does not cover

`scripts/spec-gate-minimal-owner-heir.sh` checks: every cite resolves (the file exists at the sha, or on disk for
`@WT`, and has the cited last line); every `> Instruction:` line has at most 20 words after its fills are replaced by
their longest values (its table); no `> Instruction:`, `> Shows:` or `> Printed:` line holds a 10-digit number; every
path of section 9 resolves; every TRACE row id and name of section 11 is unique and the ids run 1 to n; every `> Shows:` or `> Printed:` line that
says "passphrase guesses" also says "Use a long passphrase"; no draft-status mark of the first
draft is left (the script's check 6 names them). It does not check: that a cited line says what the spec says of it; screen texts that are not
`>` lines (button labels, More texts); the TRACE row names against any test; the pictures; the order of 3.2 against
the code; the mr errata (the mr branch's own text).
