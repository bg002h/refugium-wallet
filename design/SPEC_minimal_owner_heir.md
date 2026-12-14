# SPEC: the minimal "Owner and heir" journey (create, kits, owner restore, heir restore)

Author: Claude Opus 5.5 (`claude-opus-5-5`), 2026-12-13. Draft for review and for a live journey walk with Brian.
Companion: mnemonic-refugium PR on branch `spec/minimal-owner-heir` (mr errata, `design/SPEC_mr_sitting.md` §20
E-SIT-73 to E-SIT-80 and the erratum notes it adds to three other mr specs).

**Bases.** rw `origin/main` 9397132f; mr `origin/master` 88a355c6b; coordinator branch a2c8994be (cited `co:`).
A cite reads `<repo>:<path>:<line>@<sha>`; `@WT` marks a coordinator line not yet committed (the D12 lines).
`scripts/spec-gate-minimal-owner-heir.sh` resolves every cite, counts every instruction line and checks every screen
line for a Unix time; section 13 says what it does not cover.

## 0. Status: three STOPs block the build (Brian rules each)

The spec is complete except for the three points below. Each is written in brackets to the option marked
"provisional" so the walk can read a whole journey; the build waits for the rulings.

- **STOP-1 (D12 against the approval format).** The sitting's mint uses the approval's chain tip, and the
  approval carries it before the sitting starts: `"height"`, `"median_time"` (rw:crates/refugium-view/src/create/sitting/offline.rs:406@9397132f),
  read back by `chain_ref_of` (rw:crates/refugium-view/src/create/sitting/offline.rs:249-271@9397132f). With no
  synced node today the creator types the height and the median time, in Unix seconds, on the page D11 removes
  (rw:crates/mr-gui/ui/round/create.slint:3960@9397132f). Typing the height only in the sitting, as the brainstorm's
  summary of D12 reads (co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:132-133@WT), needs an approval
  with no tip and a hand-back that carries the typed tip: a format change to both. Options:
  (a) **provisional**: with no synced node the approval page (A6) asks "Today's block height" (empty) and shows
  today's date from this computer's clock, Enter accepts; the approval records `"tip_source": "typed"` as today;
  the sitting then shows both values as in B3 and Enter accepts. No format change. Sub-question: the approval's
  `median_time` for a typed tip. Provisional: noon UTC of the shown date (the sitting's own reading of a typed
  date, mr:crates/mr-sitting/src/tipcheck.rs:87@88a355c6b); it moves a time lock's epoch for a time-locked policy,
  so Brian rules it.
  (b) as (a), and the sitting asks the height again with nothing prefilled (D12's summary literally); the holder
  types it twice. No format change.
  (c) the GUI approves with no tip and the sitting's typed height sets the mint; approval and hand-back formats change.
- **STOP-2 (D4 against the approval format).** "a seed has a passphrase only if the holder turns it on in the GUI"
  (co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:66-67@a2c8994be) needs a per-seed switch the GUI does
  not have: the approval's configuration carries `make`, `known` and `hot` only
  (rw:crates/refugium-view/src/create/sitting/offline.rs:324-336@9397132f), and the plan grammar has no passphrase line
  (mr:design/SPEC_mr_sitting.md:281-305@88a355c6b). Options: (a) **provisional**: a "Passphrase" switch per seed on
  step 4 (off), recorded in the draft and in the approval's `sitting.make` entries (draft schema and approval format
  change); the sitting asks a passphrase only for a seed whose switch is on; (b) no switch: the basic flow never has a
  passphrase, and a passphrase needs the Build my own path.
- **STOP-3 (D9 against a kit safety rule).** A GUI-only heir restore builds the watch-only wallet from the kit's
  public page, so the page must give the heir's own key (key C). mr forbids that pairing today: "never store an mk1
  plate with its own seed's ms1 plate: they burn together, and together they give an offline test of that seed's
  passphrase" (mr:crates/mr-codec/src/kits.rs:31@88a355c6b); so today's heir kit holds key B's plates only. The same
  holds for the owner: key B is grown from root 1, and root 1's backup is in the owner's kit. Options:
  (a) **provisional**: every kit's public page carries every seat's key plate; for a seed with no passphrase the
  passphrase test teaches nothing, and the other kit holds a second copy of each key plate; a seed with a passphrase
  (STOP-2) keeps the rule; (b) the heir's own key comes from her signing device: after loading seed C she exports
  its public key as a QR and the GUI scans it (one more screen; device support varies);
  (c) the heir restores on the offline computer as today (`mr-sitting restore-sheet`), contrary to D9.

## 1. Scope and the items implemented

This spec replaces today's journey for the preset `owner-heir` (mr-gui card "Owner and heir",
mr:crates/mr-codec/src/app/create.rs:84-88@88a355c6b): CREATE (mr-gui, one mr-sitting, delivery), KITS (mr-gui,
any later day), OWNER RESTORE and HEIR RESTORE. The sitting runs this journey when the approval's policy names
`preset owner-heir`; every other preset and the legacy plan route keep today's behaviour, except for the three
global items of section 2. Sources: the brainstorm (binding) and today's recon
(co:coordinator/agent-reports/recon-owner-heir-interactions-1213.md:21-81@a2c8994be).

| Item | What this spec does | Brainstorm |
|---|---|---|
| D1 | Both seeds of the preset start on "Grown from root 1" | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:45-48@a2c8994be |
| D2 | One backup-form question; Enter = printed paper with an ms1 QR (and the CompactSeedQR beside it) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:49-52@a2c8994be |
| D3 | Enter = dice, hand-checkable; the roll-to-bit lines stay on the root's record screen | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:54-56@a2c8994be |
| A1 | No root label plate question, no md1 card question in this journey | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:58-59@a2c8994be ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:70@a2c8994be |
| A2 | One paper-or-steel question for the whole sitting | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:60@a2c8994be |
| A3 | No "written correctly? y" step: straight to the read-back | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:60@a2c8994be |
| A4 | The dice-complete and passphrase-recorded screens go on by themselves | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:61@a2c8994be |
| A5 | "How Refugium works" is not shown by itself; step 3 is passed through for a preset | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:61-62@a2c8994be |
| A6 | The sitting folder is a folder next to the saved file | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:62@a2c8994be |
| D4 | No passphrase questions in the sitting unless turned on in the GUI [STOP-2] | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:66-67@a2c8994be |
| D5 | The sitting makes the owner's backup and mints the card; public pages are made later in the GUI | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:76-79@a2c8994be |
| D6 | One sitting makes every secret backup (root 1 and the heir's seed) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:85-87@a2c8994be |
| D7 | One instruction line of at most 20 words per screen; explanations behind More (GUI) or `?` (sitting) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:94-96@a2c8994be |
| D8 | Pictures: section 8 lists them with one image prompt each | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:97-99@a2c8994be |
| D9 | Heir restore is GUI plus signing device only [STOP-3] | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:105-107@a2c8994be |
| D10 | Every signing seed gets an on-screen CompactSeedQR; a grown owner seed gets no backup; an independent seed gets its own, not skippable | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:115-118@a2c8994be |
| D11 | The GUI's "Before your sitting" page goes; the sitting shows height and date prefilled, Enter accepts; never a Unix time | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:123-126@a2c8994be |
| D12 | Creation and the sitting go ahead with no synced node; the holder types the height [STOP-1] | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:131-135@WT |

Standing rules applied: every seed backup is read back, a printed public page's check may be skipped and is then
marked "not read back" (co:coordinator/memory/walk-qr3-rulings-1212.md:17-18@a2c8994be); stale-approval and doubt
rules of 12-06 (co:coordinator/memory/chain-tip-confirm-stale-approval-1206.md:16-17@a2c8994be); never a Unix time
(co:coordinator/memory/never-show-unix-time-1213.md:8-9@a2c8994be); warn, do not refuse, with definite words
(co:coordinator/memory/warn-not-refuse-definite-words.md:8@a2c8994be); Refugium makes no seed randomness
(co:coordinator/memory/entropy-rule.md:7@a2c8994be).

**How to read a screen.** Each screen gives: where; the instruction line (`> Instruction:`, at most 20 words, D7);
the other lines it shows (`> Shows:`); the thing acted on; the More / `?` text; the default (Enter or the primary
button); every other key or button; the next screen. `<...>` is a fill: `<owner>` and `<heir>` the two names,
`<fp>` a fingerprint (8 hex digits), `<height>` a block height with thousands commas, `<date>` a date in the form
"13 December 2026" (day, English month name, year; UTC), `<set id>` the wallet's 16-hex set id. In the sitting the
More text shows on `?` and the footer lists the keys; in the GUI it is a "More" disclosure under the instruction.

## 2. Global items (all presets)

- **D7 (word budget).** Binding on every screen of every journey. This spec cuts the screens of section 3 to 5. A later
  wording pass cuts the rest: GUI Start, Node page, steps 1 to 6 of Build my own and of the other presets, the
  restore panel for an offline packet, the wallet pages; sitting host checks (`net.rs`), steel and kit-day screens
  (`SPEC_sitting_kit_day.md` K7), the recovery sheet, `restore-sheet`, `verify`, `root`, `child`.
- **D11 (chain tip, never a Unix time).** B3 replaces today's tip check for every policy with an absolute lock
  (mr:crates/mr-sitting/src/tipcheck.rs:253-305@88a355c6b). A6 replaces the SittingGuide page for every preset
  (rw:crates/mr-gui/ui/round/create.slint:3942-4022@9397132f); its "Median block time (Unix seconds)" field goes
  everywhere. Printed and GUI texts show dates as `<date>`.
- **D12 (no synced node).** A6's no-node form [STOP-1] applies to every preset's approval.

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

> Instruction: Type each person's name, or keep Owner and Heir. You can rename them later.

Acted on: two Name fields prefilled "Owner" and "Heir" (new defaults for this preset); roles fixed (Creator, Heir 1).
A "More options" disclosure, closed, holds the heir plate's "Sealed" switch (on, as today). More: today's step 2 intro.
Default: "Continue", which passes step 3 by (A5): the step bar marks step 3 done and shows step 4. Other: "Back";
clicking the step 3 tab shows today's read-only page. Next: A4.

**A4. Step 4, how each seed is made.**

> Instruction: Both seeds grow from root 1, so one backup restores both. Press Export when ready.

Acted on: two rows, "<owner>'s seed (seed B)" and "<heir>'s seed (seed C)", each with today's radios W2-S-02
"Grown from root 1" (selected by default for this preset, D1), W2-S-01 "Drawn in the sitting", W2-S-03 "Brought".
[STOP-2 provisional: a "Passphrase" switch per row, off.] A row set to "Drawn in the sitting" shows one hint line:

> Shows: Drawn: this seed gets its own backup, made and checked in the sitting.

"More options" (closed) holds today's letters and labels, the phone wallet question (default no), W2-S-00 "Made
elsewhere", and the sitting folder line "Sitting folder: <folder>" with "Change". More: W2-P-01 and W2-P-02
(rw:crates/refugium-view/src/create/texts.rs:815-817@9397132f). Default: primary "Export and start the sitting".
Other: "Back". Next: A5 when this Refugium has no file yet, else A6.

**A5. Save first.** Today's dialog (rw:crates/refugium-view/src/saveload/texts.rs:251@9397132f), opened before the
export instead of at approval.

> Instruction: Save this Refugium first. Choose a file name and a password.

Acted on: file path, "Password", "Password again", "Save". More: today's password warning. Default: "Save".
Other: "Cancel" returns to A4 and exports nothing. After the save the sitting folder is `<folder of the file>/<file
stem>-sitting/`, made if absent (A6); the plan is written there. Next: A6.

**A6. Approve.** Replaces today's SittingGuide (its height and Unix-seconds fields, G12) and the separate approval
screen (G13).

> Shows: Today: block <height>, <date>. From your Bitcoin node.
> Instruction: Approve to start the sitting. The heir's lock is chosen from this block height.

The first line is the page's largest text. Acted on: today's seed family tree diagram and its "View as text".
More: "The sitting shows this height and date again; press Enter there if they are still right." Default:
"Approve and start the sitting". Other: "Back to seeds". Next: A7.
[STOP-1 provisional (a), no synced node or an unsynced one: the first line is replaced by two fields, "Today's block
height" (empty) and "Today's date" (prefilled `<date>` from this computer's clock), and the instruction reads:]

> Instruction: Type today's block height from a source you trust. The heir's lock is chosen from it.

[Approve stays disabled until a height is typed. A typed height that differs from an unsynced node's keeps W2-28
item 2's doubt question and its "These values are right" button (rw:design/SPEC_w2_mr_gui_sitting.md:1211-1216@9397132f).]

**A7. The sitting runs.** Step 5, today's launched page (G15).

> Instruction: Run the sitting on the offline computer. This page moves on by itself when it is done.

Acted on: the route's command with a copy button (today's). More: today's step 5 text. Default: none (it waits).
Other: today's "Set this approval aside". Next: B1 on the offline computer; A8 here when the result arrives.

### 3.2 The sitting (mr-sitting, approval with `preset owner-heir`)

Order: B1, B2, B3 (only with an absolute lock; this preset always has one), B4 and B5 for root 1 (and for each
Drawn seed, in letter order), B6, B7, then the backups in this order: root 1 (when a seed is grown), each Drawn
owner seed, the heir's seed; B11 after the owner's seed is covered, B12 after the heir's; then B13, B14, B15.

**B1. Host checks.** Unchanged (the network and stick checks of `net.rs`); the later D7 pass cuts it.

**B2. Start.** Replaces "Prepare for the sitting" (mr:crates/mr-sitting/src/sit.rs:175@88a355c6b).

> Shows: This sitting makes <k> seed backups: root 1's, for <owner>; seed C's, for <heir>.
> Instruction: Have paper or plates for <k> backups ready, then press Enter to start.

The list names every secret backup in backup order, one per line (a Drawn owner seed adds "seed B's, for <owner>").
`?`: today's preamble text. Default: Enter. Other: on a test network only, `skip` (today's SI-SKIP, unchanged);
Esc: B-STOP. Next: B3.

**B3. Chain tip (D11).** Replaces today's step (mr:crates/mr-sitting/src/tipcheck.rs:258-289@88a355c6b).

> Shows: Block <height> · <date>. From the desktop's node when you approved.
> Instruction: Is this today's block height and date? Press Enter if yes, or e to change them.

[STOP-1 provisional: with `"tip_source": "typed"` the second sentence of the first line reads "Typed on the desktop
when you approved."] `<height>` and `<date>` are the approval's height and the UTC date of its median time.
`?`: "A wrong height or date changes when the heir can spend. The sitting never changes an approved lock."
Default: Enter confirms the approval's height and date; no doubt can arise; B3w's lock warning is still computed.
Other: `e` asks, in turn, today's two prompts, kept:

> Instruction: Type today's block height, from a node or block explorer you trust:
> Instruction: Type today's date, UTC, as YYYY-MM-DD:

then the 12-06 doubts (mr:crates/mr-sitting/src/tipcheck.rs:78-94@88a355c6b, unchanged), whose lines stay and whose
question is cut (B3d). Esc: B-STOP. The line "Chain tip: block height ... never changes a lock." (tipcheck.rs:287)
is no longer shown. Next: B3w when a warning applies, else B4.

**B3d. A typed value does not fit the approval.**

> Instruction: Is this a typing mistake? Type y to type them again, or n to keep them.

`y` asks both prompts again; `n` keeps them. Next: B3w or B4.

**B3w. Lock warnings (12-06 rule, unchanged conditions).** One instruction per warning; `?` shows today's full text
(mr:crates/mr-sitting/src/tipcheck.rs:231@88a355c6b, :237, :242).

> Instruction: This approval is <n> blocks old. The locks stay as approved. Type KEEP APPROVED LOCKS to go on.
> Instruction: A lock opens at block <lock>, fewer than 144 blocks from today. Type KEEP APPROVED LOCKS to go on.
> Instruction: A lock opens on <date>, under 144 blocks of time away. Type KEEP APPROVED LOCKS to go on.

Only `KEEP APPROVED LOCKS` goes on; anything else shows the line again. Esc: B-STOP. Next: B4.

**B4. Randomness source** (root 1, then each Drawn seed). Today's choice (mr:crates/mr-sitting/src/session.rs:16@88a355c6b).

> Instruction: How do you want to draw root 1's random bits? Press Enter for dice, hand-checkable.

For a Drawn seed "root 1's" reads "seed <L>'s". Acted on: today's four numbered sources. `?`: today's option texts.
Default: Enter = 1, dice, hand-checkable (D3). Other: 2, 3, 4 as today; Esc: B-STOP. Next: B5.

**B5. Dice.** Today's entry (mr:crates/mr-sitting/src/tui.rs:1558@88a355c6b).

> Instruction: Roll one die and type each result, 1 to 6, as it lands.

Acted on: the roll counter and the roll-to-bit table, as today. `?`: today's dice text. Default: none. When the last
roll is in, the next screen follows at once: "Dice entry complete" (tui.rs:1606) is not shown (A4). Next: B4 for
the next Drawn seed, else B6. No passphrase is asked for any seed (D4) [STOP-2 provisional: for a seed whose switch
is on, today's hidden entry and confirmation (mr:crates/mr-sitting/src/session.rs:3723-3760@88a355c6b) run right after
its last roll; the "Seed passphrase choice recorded" screen is not shown (A4)].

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
steel steps after all paper copies (SI-7e, unchanged). Next: B8 for the first backup.

**B8. Make one backup** (paper). Today's record screen (mr:crates/mr-sitting/src/session.rs:4220-4300@88a355c6b):
title ("KEEP; DO NOT LOAD" for root 1, "SEED C" for seed C), the 24 words, the ms1 string; for root 1 also the
roll-to-bit lines (D3) and, moved here from the passphrase screen, "Root 1 fingerprint: <fp>."

> Instruction: Press Enter to print root 1's backup page.

By hand (for seed C the fill reads "seed C's"):

> Instruction: Write root 1's 24 words and ms1 string on paper, then press Enter.

After Enter on a printed backup, today's viewer step, cut:

> Instruction: Open <path> in an offline viewer and print one page. Close it, then press Enter.

Enter removes the RAM copy, as today. `?`: today's show text and the fingerprint sentence (ST-PP-09, unchanged
words). Other: `q` today's backup viewer; Esc: B-STOP. Next: B9.

**B9. Check the backup (A3).** Straight from B8; today's seed form (E-SIT-65) with this instruction:

> Instruction: Scan root 1's backup QR, or type its 24 words from the page, not memory.

A match goes on at once (no Enter); the next screen's first line is:

> Shows: Root 1's backup matches.

A mismatch
shows today's result line ("SEED DID NOT MATCH" or "COULD NOT READ SEED") and B9m. Next: B10 after root 1 or a Drawn
owner seed, B11 after the heir's seed.

**B9m. Mismatch menu** (SI-MM, cut).

> Instruction: No match. Type a: type again, e: make again, f: make on <form>, q: stop.

`<form>` is steel for a paper copy and paper for a steel copy; where SI-MM offers no `f`, the line has no "f: make on
<form>,". `a` repeats B9, `e` repeats B8, `f` as SI-MM, `q` B-STOP. Next: as chosen.

**B10. The owner's seed on the owner's device (D10).** A new TUI screen: seed B's CompactSeedQR, drawn large.

> Shows: Seed B fingerprint: <fp>.
> Instruction: Scan this QR with <owner>'s signing device. Check it shows fingerprint <fp>, then press Enter.

`?` (grown): "Seed B grows from root 1, so root 1's backup restores it: seed B gets no backup of its own. Load it on
a new device, or on one whose own seed is backed up." `?` (Drawn): "Seed B's own backup, made above, restores it."
Default: Enter (the sitting cannot see the device; Enter goes on in every case). Other: `w` shows seed B's 24 words
instead of the QR (today's grown-key words screen, session.rs:4283); `d`, "the device shows another fingerprint":

> Instruction: The device holds another seed or passphrase. Wipe it, scan this QR again, then press Enter.

Esc: B-STOP. Next: B8 for the heir's seed.

**B11. The heir's seed on the heir's device (D10).** The same screen for seed C.

> Shows: Seed C fingerprint: <fp>.
> Instruction: If <heir>'s signing device is here, scan this QR with it. Otherwise press Enter.

`?`: "<heir> can load seed C later from the CompactSeedQR on seed C's backup page." Default: Enter. Other: `w`, `d`
as B10; Esc: B-STOP. Next: B12.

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

Enter wipes and ends as today (exit 0).

**B-STOP. Stop question** (Esc on any screen, `q` in B9m). Replaces STOP_Q (mr:crates/mr-sitting/src/session/backups_r2.rs:7@88a355c6b).

> Instruction: Stop the sitting? Nothing is delivered, and no seed made here is ever used. Type stop, or press Enter.

`stop` ends with today's typed stop (exit 130); Enter returns to the screen it came from.

**Not shown for this preset** (today's rows from the recon): the inventory and its two optional questions (S16 to
S18; A1), per-item paper-or-steel (S19 to S21; A2), the public items' print question, copies and read-backs (S22,
S32 to S35; D5), "written correctly?" (S24, S28; A3), the passphrase questions and their echo (S9 to S12, S30; D4),
the seal-the-bag step (S36; moved to K3), "Who can recover what" (S38; its text moves to A10's More), the "Chain tip"
result line (S5), "Dice entry complete" (S8; A4).

### 3.3 GUI after the sitting

**A8. Result.** Today's import. When the result came from another computer, today's compare, cut:

> Instruction: Check the sitting shows this result check, then press The result check matches.

Acted on: the 16-hex result check, button "The result check matches" (rw:crates/mr-gui/ui/round/create.slint:2679@9397132f).
Next: A9.

**A9. Step 6, ready.** Replaces OP-2's intro (rw:crates/refugium-view/src/create/walk.rs:651-660@9397132f).

> Instruction: Press Create the wallet to watch this Refugium in Bitcoin Core, then set up the devices.

Acted on: "Create the wallet" (primary), then one row per seed: "Seed B, <owner>: loaded in the sitting" with
"Register" and "Load and register"; "Seed C, <heir>: loads from seed C's backup page" with "Load and register" and
"Later". More: today's OP-2 text. Next: the device walk (W1 to W4) per row; "Open your Refugium"; A10 any time.

**W1. Load** (rw:crates/refugium-view/src/create/walk.rs:764-790@9397132f). For a seed with its own backup page
(seed C; a Drawn seed B):

> Instruction: Scan the CompactSeedQR on seed C's backup page with <heir>'s signing device, or type its 24 words.

For a grown seed with no page of its own (seed B), with the command `mr-sitting child --network <net> --letters B`
and a copy button under it:

> Instruction: On the offline computer, regrow seed B from root 1's backup with this command.

More: today's Load texts. Buttons as today. Next: W2.

**W2. Fingerprint.** Today's text and buttons, unchanged.

> Instruction: On the device, show its master key fingerprint. Does it show <fp>?

"It does not match" shows:

> Instruction: The device holds another seed or passphrase. Wipe it and load seed C again.

**W3. Register.**

> Instruction: Register <refuge> on the device: open its registration file or QR code, and accept it.

More: today's text (the Coldcard Skip Checks sentence). **W4. Address**, today's text:

> Instruction: On the device, show the first address of <refuge> (index 0). Does it show this one?

## 4. KITS (GUI, the day of the sitting or any later day; D5)

**A10. Kits.** A new page, opened by a "Kits" button on the wallet page and on step 6.

> Instruction: Make each kit: print its public page, check it, then pack it with its seed backup.

Acted on: one row per kit. "<owner>'s kit: root 1's backup, made in the sitting, and this public page." and
"<heir>'s kit: seed C's backup, made in the sitting, and this public page. Sealed." (a Drawn seed B adds "seed B's
backup" to the owner's row). Each row: "Print public page", "Check the page", and its status. More: "A public page
holds no secret: whoever finds it sees this wallet's coins, never spends them." then today's "Who can recover what"
text (mr:crates/mr-sitting/src/session/si_end_r2.rs:10@88a355c6b). The page shows, for each kit, the items of its
public page: the Refugium card (mr1) and the key plates (mk1) [STOP-3 provisional: of every seat], and the kit notes.
Default: none. Next: K1, K2, K3.

**K1. Print the public page.**

> Instruction: Choose where to save <kit>'s public page, then print it from your browser.

Acted on: a save dialog prefilled `<folder of the .refugium file>/<kit title> public page.html`; after the save the
GUI opens the file with the system's default browser. The page: kit title, wallet name, set id, then per item its
QR code with its string under it, then the kit notes. Every string comes from the accepted result. Next: K2.

**K2. Check the page** (offered, may be skipped; walk-qr3 2026-12-12).

> Instruction: Scan each QR code on <kit>'s printed page, or type the string under it.

Acted on: a field and the page's checklist; each item ticks when its string equals the accepted result's. When all
tick, the status reads:

> Shows: <kit>: public page printed and checked.

A string that matches no item:

> Instruction: That string is not on <kit>'s page. Scan the next QR, or print the page again.

Other: "Skip the check" sets this status, and the row keeps "Check the page":

> Shows: <kit>: public page printed, not read back.

Next: K3.

**K3. Pack the kit.**

> Instruction: Put root 1's backup and this page in <owner>'s kit, and keep it safe.
> Instruction: Seal this page in the tamper-evident bag, and seed C's backup in its own envelope.

The second line is a Sealed heir kit's (today's SI-BAG, minus the typed word). Acted on: a "Packed" (or "Sealed")
check box; it replaces typing `sealed`. Next: A10.

## 5. RESTORE

### 5.1 Owner restore (fresh desktop; the owner holds root 1's backup and the public page)

**R1.** A1 with "Open a Refugium from its plates". **R2.** Today's Node page, unchanged.

**R3. Scan the public page.** Today's restore scan panel (rw:crates/mr-gui/ui/round/restore.slint:225-266@9397132f).

> Instruction: Scan each QR code on your kit's public page, or type the string under it.

Acted on: the "Scan a public record" field and the list of records read. "More options" holds "Import kit file…",
"Paste whole kit" and today's creator-photo text. Default: when the card and every key plate are read, the panel
checks at once: today's "Review and check" and "Check" clicks go. Next: R4.

**R4. Checked.**

> Shows: mr checked the Refugium plate, the key plates and every seat.
> Instruction: Press Watch this Refugium to make its watch-only wallet in Bitcoin Core.

Acted on: "Watch this Refugium" (rw:crates/refugium-view/src/restore/texts.rs:47@9397132f); it also creates the
wallet: today's second click, "Create the wallet", goes. More: today's wallet-file notice. Next: the wallet; seed B's
row offers "Register" (the device still holds seed B) and "Load and register" (W1's grown text: `mr-sitting child`
with root 1's backup, unchanged command and texts behind More).

### 5.2 Heir restore (GUI and signing device only, D9; the heir holds seed C's backup page and the public page)

**H1 to H3.** R1 to R3 with the heir's public page [STOP-3]. **H4.** R4. **H5.** Seed C's row: "Load and register",
then W1 (seed C's page text), W2, W3, W4. No offline computer, no `restore-sheet`, no seat check of seat @0.

## 6. Edge cases (decided)

| # | Case | Decision |
|---|---|---|
| E1 | No node, or a node not synced | [STOP-1] provisional (a): A6's typed-height form; the sitting shows the typed values in B3, Enter accepts |
| E2 | A height typed in B3 disagrees with the approval | 12-06 doubts unchanged; B3d asks; `n` keeps the typed values; no lock changes |
| E3 | Stale approval (confirmed tip 10,000 or more blocks past the approved height) | B3w's first line; typed `KEEP APPROVED LOCKS`; locks kept. With Enter at B3 the confirmed tip is the approved one, so this warning arises only after `e` (D11 amends 12-06) |
| E4 | A lock opens fewer than 144 blocks after the confirmed tip | B3w's second (height) or third (time) line; same acknowledgement |
| E5 | An independent seed is chosen (A4 "Drawn in the sitting") | B4 and B5 draw it; it gets its own backup (B8, B9), not skippable; B10 follows its check. Test networks keep today's whole-sitting `skip` |
| E6 | Read-back mismatch | B9m; no Enter skips a seed backup |
| E7 | Esc or quit mid-sitting | B-STOP; `stop` exits 130, nothing delivered, as today |
| E8 | Kit page check skipped | K2's "not read back" status; the row keeps offering the check |
| E9 | Heir with words only, no QR scanner | R3 and H3 accept typed strings; W1 offers typing the 24 words on the device |
| E10 | Device shows another fingerprint | Sitting: B10 or B11's `d` line; GUI: W2's "It does not match" line |
| E11 | The heir's device is not at the sitting | B11: Enter; the heir loads later (W1) |
| E12 | The sitting cannot print | B7's second form; B8's by-hand line |
| E13 | A seed's passphrase is turned on | [STOP-2] provisional (a): B5's note; B10's fingerprint is the one with the passphrase |
| E14 | Kits made on a later day | A10 opens from the wallet page any day; the public pages come from the accepted result |

## 7. Refusals, warnings and exit codes that change

- Exit codes: none change (mr-sitting's closed scheme, mr:design/SPEC_mr_sitting.md:99-106@88a355c6b).
- Refusals: none added, none removed.
- Warnings: B3w's three lines replace the visible text of today's three tip warnings (their full text moves to `?`);
  conditions and the typed acknowledgement are unchanged. B3d's question replaces MISTAKE_ASK
  (mr:crates/mr-sitting/src/tipcheck.rs:170@88a355c6b). New GUI lines: K2's no-match line; W2's mismatch line.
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
| T1 | rw:scripts/offline-sitting-journey.py:254-283@9397132f | The owner-heir walk answers B2 to B14: drop the patterns for the typed tip (256-258), "Dice entry complete" (262), the passphrase question (263), the inventory and y/n questions (264-265), per-item form (266), "written correctly" (268), the passphrase echo (270-271), public strings (272), `sealed` (273); add Enter at B3, B7, B8 and the viewer line, B10, B11. Other walks unchanged |
| T2 | rw:scripts/offline_sitting_gui.py:387-535@9397132f | Owner-heir: no "Grown from root 1" clicks (421-433; assert both radios start grown), no folder chooser (333, 436), no "Before your sitting" page (444-470), save before approval (487-495) |
| T3 | rw:scripts/visible_wallet_journey.py:196-342@9397132f | Restore by R1 to R4 (no `restore-sheet`, lines 60-70 not run for owner-heir); Open walk reads A9's rows; heir walk H1 to H5 [STOP-3] |
| T4 | rw:crates/refugium-view/tests/create_menu.rs:3369@9397132f | `s2_picker_sanitising_reason_and_editor`: keeps Drawn as the default for Build my own; owner-heir's default moves to a new row (R-1) |
| T5 | rw:crates/mr-gui/tests/intro_3panel.rs:121-127@9397132f | `intro_a_first_launch_shows_step_1_on_start`: reversed: first launch shows no dialog (A5) |
| T6 | rw:crates/mr-gui/tests/w2_sitting_wiring.rs:2273@9397132f | `approve_without_save_file_opens_save_first`: the save opens at Export (A5), before A6 |
| T7 | rw:crates/mr-gui/tests/w2_sitting_wiring.rs:621@9397132f | `w2_wire_export_spawns`, and `approve_in_ui` (:763): no SittingGuide fields; A6's approve |
| T8 | rw:crates/refugium-view/tests/w2_sitting.rs:4091-4122@9397132f | `approval_records_where_the_chain_reference_came_from`: unchanged for a node; the typed case follows the STOP-1 ruling |
| T9 | rw:crates/refugium-view/tests/create_6_9.rs:374@9397132f | `rv_open_load_and_register_texts`: W1 to W4 instruction lines; the old texts are the More texts |
| T10 | rw:crates/mr-gui/tests/w2_sitting_wiring.rs:2378@9397132f | `w2_wire_offline_retained_approval_keeps_its_tip_until_set_aside`: drives `review_offline` through G12; moves to A6 |
| T11 | mr:crates/mr-sitting/src/tipcheck/tests.rs:12@88a355c6b | HEIGHT_ASK and DATE_ASK rows: the asks run only after `e`; new rows for Enter and the cut lines (all presets, D11) |
| T12 | mr:crates/mr-sitting/tests/w1t_pty.rs:1@88a355c6b | Every match on "Type today's block height": press Enter at B3 instead (all presets with a lock) |
| T13 | mr:crates/mr-sitting/src/session/backups_r2_tests.rs:16@88a355c6b | STOP_Q constant: B-STOP's text; label, md1, form and bag rows unchanged (other presets); new owner-heir rows |
| T14 | mr:crates/mr-sitting/tests/common/drive.rs:1@88a355c6b | The shared driver keeps today's prompts for other presets; an owner-heir arm answers B2 to B14 |
| T15 | mr:crates/mr-sitting/src/session/qr3_backups_tests.rs:1@88a355c6b | Public-item print rows unchanged for other presets; an owner-heir approval never shows the print question |

## 10. Build impact (each one FOLLOWUPS `owed-to-build` line)

1. rw: `Make::default_for` gives Grown for both seeds of `owner-heir` (rw:crates/refugium-view/src/create/menu/seeds.rs:244-247@9397132f).
2. rw: A1 no first-launch dialog; A3 default names; A3 passes step 3 by for a preset.
3. rw: A4 layout: two rows, Drawn hint, "More options"; [STOP-2] the switch.
4. rw: A5 save at Export; the sitting folder `<stem>-sitting` next to the file; no folder chooser by default.
5. rw: A6 replaces SittingGuide and the approval screen for every preset; no Unix-seconds field anywhere; [STOP-1] no-node form.
6. rw: A7, A8, A9 cut texts; W1 to W4 instruction lines with the old texts behind More; seed C's load text uses its page.
7. rw: A10 Kits page, K1 HTML public page (QR per item, strings from the accepted result), K2 check with skip and status, K3 check box.
8. rw: the owner-heir approval's kit inventory for the sitting lists secret backups only (D5); public items are the GUI's.
9. rw: R3 checks at once; R4 one click watches and creates the wallet.
10. mr: owner-heir route order of 3.2 (B2 list, B6 merge, B7 one form, B8 by-hand line, B9 match without Enter).
11. mr: B3 prefilled tip check with `e`, B3d and B3w lines, D11, every policy with a lock.
12. mr: no passphrase questions on the owner-heir route; [STOP-2] the switch's reading.
13. mr: B10 and B11 on-screen CompactSeedQR with fingerprint, `w` and `d` keys.
14. mr: B12 and B13 cut lines; B-STOP's text for every route.
15. rw and mr: pictures P1 to P6 placed once Brian supplies them.
16. rw and mr: the toolkit manual's mr-sitting pages follow the printed-text changes (no flag changes).

## 11. Spec sentence to test

Row names are the TRACE names a plan gives these tests (R-n rw, M-n mr); each runs by exact name.

| Spec | Row | Expected |
|---|---|---|
| A1 first launch | R-2 `moh_a1_first_launch_shows_no_intro` | Start shows; no dialog; "How Refugium works" opens it |
| A3 names, step 3 | R-3 `moh_a3_preset_defaults_names_and_passes_step_3` | Owner, Heir; Continue lands on step 4 |
| A4 defaults (D1) | R-1 `moh_a4_owner_heir_seeds_default_grown` | both rows `Make::Grown`; Build my own rows `Make::Draws` |
| A4 Drawn hint | R-4 `moh_a4_drawn_seed_shows_own_backup_hint` | the hint line under a Drawn row |
| A5 save first, folder | R-5 `moh_a5_export_saves_first_and_folder_is_next_to_file` | dialog at Export; plan in `<stem>-sitting/` |
| A6 node tip | R-6 `moh_a6_approval_shows_node_tip_as_date` | first line with `<height>` and `<date>`; no 10-digit number on the page |
| A6 no node | R-7 `moh_a6_no_node_asks_height_only` | [STOP-1] empty height field, date prefilled, approve disabled until typed |
| A9 and W1 | R-8 `moh_w1_grown_seed_with_own_page_loads_from_page` | seed C's W1 line names its backup page, not `mr-sitting child` |
| A10 to K3 | R-9 `moh_k1_public_page_strings_equal_result` | every string on the page equals the accepted result's |
| K2 skip | R-10 `moh_k2_skip_marks_not_read_back` | status "public page printed, not read back" |
| K2 mismatch | R-11 `moh_k2_unknown_string_line` | K2's no-match line; nothing ticks |
| R3, R4 | R-12 `moh_r3_scan_checks_at_once_and_watch_creates` | no "Review and check" click; one click makes the wallet |
| B2 to B14 order | M-1 `moh_sitting_owner_heir_screen_order` | the screens of 3.2 in order, nothing from "Not shown" |
| B3 Enter | M-2 `moh_b3_enter_confirms_approved_tip` | no HEIGHT_ASK; confirmed tip equals the approval's |
| B3 e, B3d | M-3 `moh_b3_edit_asks_and_doubts` | HEIGHT_ASK, DATE_ASK, B3d's line on a low height |
| B3w | M-4 `moh_b3w_stale_and_soon_lines` | the cut lines; only `KEEP APPROVED LOCKS` goes on |
| B5 (A4) | M-5 `moh_b5_no_dice_complete_screen` | the next screen follows the last roll |
| D4 | M-6 `moh_no_passphrase_question` | no "Use a BIP39 passphrase" on the route |
| B7 | M-7 `moh_b7_one_form_question` | one question; Enter prints every backup |
| B9 (A3) | M-8 `moh_b9_readback_without_written_correctly` | no "correctly?" line; a match needs no Enter |
| B9m | M-9 `moh_b9m_menu_line` | the cut line, with and without `f` |
| B10 | M-10 `moh_b10_compactseedqr_and_fingerprint` | QR drawn; fingerprint equals seed B's |
| B10 `d` | M-11 `moh_b10_d_line` | the `d` line, then the QR again |
| B11 | M-12 `moh_b11_heir_qr_enter_skips` | Enter goes to B12 |
| E5 | M-13 `moh_drawn_owner_seed_gets_backup_then_qr` | seed B's B8, B9, then B10 |
| B-STOP | M-14 `moh_stop_question_text` | the cut line; `stop` exits 130 |
| B13, B14 | M-15 `moh_deliver_one_screen_and_end_line` | one deliver screen; the result check line |
| D11 all presets | M-16 `moh_tipcheck_prefilled_for_any_lock` | a non-owner-heir lock policy shows B3 too |

## 12. Errata

To rw specs (this branch carries them as entries here; each cited text reads as below for an `owner-heir` journey):

- **E-MOH-1** (rw:design/SPEC_w2_mr_gui_sitting.md:92-94@9397132f, and the coordinator's backup-workflow spec
  co:coordinator/design/SPEC_backup_workflow_v0_1.md:198@a2c8994be, which made every seed start Drawn): both seeds
  of `owner-heir` start on "Grown from root 1". Brian: "Set all defaults to grown from a single root".
- **E-MOH-2** (rw:design/SPEC_w2_mr_gui_sitting.md:1203-1210@9397132f, W2-28 item 1, and
  co:coordinator/design/SPEC_backup_workflow_v0_1.md:210-211@a2c8994be, SH-5): the guide's height and median-time
  fields go; A6 rules [STOP-1]. Brian: "Let us prefill in date in human readable form (never show Unix time stamp ever)".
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

To mr specs: mr branch `spec/minimal-owner-heir`, `design/SPEC_mr_sitting.md` §20 E-SIT-73 to E-SIT-80, with a
pointer note at the top of `SPEC_offline_sitting_finalization.md`, `SPEC_w1t_mr_sitting_tui.md` and
`SPEC_sitting_kit_day.md`.

## 13. What the gate does not cover

`scripts/spec-gate-minimal-owner-heir.sh` checks: every cite resolves (the file exists at the sha, or on disk for
`@WT`, and has the cited last line); every `> Instruction:` line has at most 20 words after its fills are replaced by
their longest values (its table); no `> Instruction:` or `> Shows:` line holds a 10-digit number; every path of
section 9 resolves. It does not check: that a cited line says what the spec says of it; screen texts that are not
`>` lines (button labels, More texts); the TRACE row names against any test; the pictures; the order of 3.2 against
the code; the mr errata (the mr branch's own text).
