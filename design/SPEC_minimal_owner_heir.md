# SPEC: the minimal "Owner and heir" journey (create, kits, owner restore, heir restore)

Author: Claude Opus 5.5 (`claude-opus-5-5`), 2026-12-13. Draft for review and for a live journey walk with Brian.
Round-1 fold: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-13, from the architect's rulings (Claude Opus 5.5,
`agent-reports/architect-moh-spec-r1-1213.md`), Brian's rulings on STOP-1 to STOP-4, D1, C1 and E16, and review r1
(lens J and lens S).
Round-2 fold: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-13, from review r2 (lens J and lens S) and Brian's two
rulings after it (D1 per seed kind; seed kinds on this route).
Walk fold: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-13, from Brian's create-journey walk W-1 to W-32
(co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:178-275@b1a5721b6), the architect's rulings on it
(Claude Opus 5.5, `claude-opus-5-5`, co:coordinator/agent-reports/architect-moh-walk-1213.md:1-380@b1a5721b6) and the
rw#305 architect's amendment to R3's scan rule (its own commit).
Restore fold: Claude Sonnet 5.5 (`claude-sonnet-5-5`), 2026-12-14, from Brian's owner restore walk RW-1 to RW-21
(co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:279-435@cc3d55fb1), the architect's 16 rulings on it (Claude
Opus 5.5, `claude-opus-5-5`, co:coordinator/agent-reports/architect-moh-restore-walk-1214.md:1-830@cc3d55fb1) and Brian's
STOP-A answer on the steel titles (the same brainstorm, its last lines).
Companion: mnemonic-refugium PR on branch `spec/minimal-owner-heir` (mr errata, `design/SPEC_mr_sitting.md` §20
E-SIT-73 to E-SIT-85 and the erratum notes it adds to three other mr specs).

**Bases.** rw `origin/main` 9397132f; mr `origin/master` 88a355c6b; coordinator branch a2c8994be (cited `co:`; the D12
lines and Brian's rulings of 2026-12-13 are cited at 5b86b3192; the walk and its rulings at b1a5721b6; the restore walk, its rulings and Brian's STOP-A answer at cc3d55fb1).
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
  watch-only wallet from the kit's wallet restore page, so the page must give the heir's own key (key C). mr forbids that
  pairing today: "never store an mk1 plate with its own seed's ms1 plate: they burn together, and together they give an
  offline test of that seed's passphrase" (mr:crates/mr-codec/src/kits.rs:31@88a355c6b); so today's heir kit holds key
  B's plates only. The same holds for the owner: key B is grown from root 1, and root 1's backup is in the owner's kit.
  Ruled: every kit's wallet restore page carries every seat's key plate, passphrase seeds included (STOP-4). The other kit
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
  made and checked (A9, E18); kit statuses are saved in the `.refugium` file (A10); A8 opens A10 first.
- **The journey walk of 2026-12-13 (W-1 to W-32).** Brian walked the create journey on this spec and the architect ruled
  its ten technical points. This fold applies both: Owner and heir preselected (A2); Back from step 4 to step 2 (A3, A4);
  an optional password with a warning (A5); a focused height field (A6); the tip check before the start screen (3.2, B3,
  B2); the dice mode named (B5); hand copies of the words or the ms1 string (B7h, B9); the Words QR switch (A4, B8); the
  backup page on the screen, to photograph or print, with no file (B8, B12); a confirmation screen after each check
  (B9c); "load later" for seed B and seed C (B10, B11); status of every backup and kit in the `.refugium` file, with marks
  and added kits (A10); "Show wallet restore page" (K1, K2); the Receive reminders (K2, W4 and the line before any device
  check). The map of each W item to its anchor is in the fold's report; Brian's own words are quoted where a
  text turns on them.
- **The restore walk of 2026-12-14 (RW-1 to RW-21).** Brian walked the owner restore on this spec, and the architect
  ruled its sixteen technical points (STOP-A, the steel titles, is Brian's own answer). This fold applies both: the node
  found by itself (R2); the kit's page named the "wallet restore page", with a headline, every code numbered and a
  never-scan line (K1, R3); the auto-check waits for every seat's check, so R4 never claims "every seat" over an untied
  one (R3, R4); no More on R4 or W3; a wallet birth code and a month question for the scan start, with floors and a
  missing-payments line, and a wallet's birth set at its first check and rolled forward while it has no transaction (K1, R4, R5); the setup button primary until a seat is counted (R5); pages titled by destination,
  with 18-character short forms on steel (B8, E15); W1r asking what the holder has, and W1s (W1r); an offline-computer
  guide (W1g, A7); the root prompt ending at a complete root, root 1's page with no CompactSeedQR, and the load page on
  the offline computer (mr errata); "My device now holds my seed" (W1, W1s, W1g); W2r typed (W2r); the restored wallet's
  file saved at Watch, with a wallet-state record (R4, `0x0012`). The map of each RW item to its anchor is in the fold's
  report.

## 1. Scope and the items implemented

This spec replaces today's journey for the preset `owner-heir` (mr-gui card "Owner and heir",
mr:crates/mr-codec/src/app/create.rs:84-88@88a355c6b): CREATE (mr-gui, one mr-sitting, delivery), KITS (mr-gui,
any later day), OWNER RESTORE and HEIR RESTORE. The sitting runs this journey when the approval's policy names
`preset owner-heir`, or the same wallet with another heir date (`template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(<N>))))`;
the exact rule is mr's SPEC_mr_sitting.md, E-SIT-73; "an approval with `preset owner-heir`" means both in every row of
this spec, E17 and E18 included); every other preset and the legacy plan route keep today's behaviour, except for the global
items of section 2. Sources: the brainstorm (binding) and today's recon
(co:coordinator/agent-reports/recon-owner-heir-interactions-1213.md:21-81@a2c8994be).

| Item | What this spec does | Brainstorm |
|---|---|---|
| D1 | On every preset card the Creator and Heir seeds start on "Grown from root 1" and the Cosigner and Emergency seeds start Drawn (Build my own keeps Drawn) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:45-48@a2c8994be ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:152-153@5b86b3192 ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:170-173@4b08423f8 |
| D2 | One backup-form question; Enter = a backup page on the sitting's screen, to photograph or print (24 words, ms1 string and ms1 QR; on a seed's page the CompactSeedQR beside it only when the Words QR switch is on, W-15; root 1's page never has one, RW-13b) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:49-52@a2c8994be ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:211-223@b1a5721b6 |
| D3 | Enter = dice, hand-checkable; the roll-to-bit lines stay on the root's record screen | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:54-56@a2c8994be |
| A1 | No root label plate question, no md1 card question in this journey | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:58-59@a2c8994be ; co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:70@a2c8994be |
| A2 | One paper-or-steel question for the whole sitting | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:60@a2c8994be |
| A3 | No "written correctly? y" step: straight to the read-back | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:60@a2c8994be |
| A4 | The dice-complete and passphrase-recorded screens go on by themselves | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:61@a2c8994be |
| A5 | "How Refugium works" is not shown by itself; step 3 is passed through for a preset | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:61-62@a2c8994be |
| A6 | The sitting folder is a folder next to the saved file | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:62@a2c8994be |
| D4 | No passphrase questions in the sitting unless turned on in the GUI (STOP-2) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:66-67@a2c8994be |
| D5 | The sitting makes the owner's backup and mints the card; wallet restore pages are made later in the GUI | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:76-79@a2c8994be |
| D6 | One sitting makes every secret backup (root 1 and the heir's seed) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:85-87@a2c8994be |
| D7 | One instruction line of at most 20 words per screen; explanations behind More (GUI) or `?` (sitting) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:94-96@a2c8994be |
| D8 | Pictures: section 8 lists them with one image prompt each | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:97-99@a2c8994be |
| D9 | Heir restore is GUI plus signing device only (STOP-3) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:105-107@a2c8994be |
| D10 | Every signing seed gets an on-screen CompactSeedQR; a grown owner seed gets no backup; an independent seed gets its own, not skippable | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:115-118@a2c8994be |
| D11 | The GUI's "Before your sitting" page goes; the sitting shows height and date prefilled, Enter accepts; never a Unix time | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:123-126@a2c8994be |
| D12 | Creation and the sitting go ahead with no synced node; the holder types the height (STOP-1) | co:coordinator/brainstorms/minimal-owner-heir-2026-12-13.md:131-135@5b86b3192 |

Standing rules applied: every seed backup is read back, a wallet restore page's check (a page shown or printed) may be skipped and is then
marked "made, not read back" (co:coordinator/memory/walk-qr3-rulings-1212.md:17-18@a2c8994be); stale-approval and doubt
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

> Instruction: Owner and heir is picked. Press Continue, or pick another refuge first.

While the heir's date is far, the note of SPEC_ui_refugium_wallet.md §8.3 "A far heir date" stands under the list;
Continue answers it with "Keep".

Acted on: the preset cards, texts unchanged, and "Build my own". "Owner and heir" is already picked when the page opens
(W-2, Brian: "Click owner and heir but this should be selected by default continue therefore enabled"), so "Continue"
is enabled at first view and today's pick-first line (PICK_SHAPE_FIRST) is not shown. While another card or "Build my
own" is picked, the line reads today's "Pick a ready-made refuge, then press Continue." (logged choice: the new line
names a card the holder may have left). More: today's step 1 intro. Default: "Continue"; Enter presses it. Other:
pick another card; "Back" to Start. Next: A3.

**A3. Step 2, people.**

> Instruction: Type each person's name, or keep Owner and Heir.

Acted on: two Name fields prefilled "Owner" and "Heir" (new defaults for this preset); roles fixed (Creator, Heir 1).
A "More options" disclosure, closed, holds the heir plate's "Sealed" switch (on, as today). More: today's step 2 intro.
Default: "Continue", which passes step 3 by (A5): the step bar marks step 3 done and shows step 4. Other: "Back";
clicking the step 3 tab shows today's read-only page. "Back" from step 4 returns here with the names kept (W-3: step 4's
"Back" named no target while step 3 is passed by); step 3 is reached only by its tab. Next: A4.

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

"More options" (closed) holds today's letters and labels, the phone wallet question (default no), the sitting
folder line "Sitting folder: <folder>" with "Change", and one switch for every seed backup page (W-15, Brian: "two QR
codes; one for ms1 string and one for words in seedqr format but only as an option for all formats"), labelled "Add a
words QR (CompactSeedQR) to each seed backup page". The switch is off by default. Its More reads: "Adds a second QR code holding the seed's 24 words, which many signing
devices scan. It is as secret as the words." It is recorded as `"words_qr": false|true` in the draft's `sitting` object
and copied into the approval's `configuration.sitting` beside `make`, `known` and `hot`
(rw:crates/refugium-view/src/create/sitting/offline.rs:323-335@9397132f builds that object; it gains one key); the
sitting reads it as it reads the passphrase switches. No mr format changes; the approval's configuration changes (no
users, so no compatibility is owed). The encoded code stays today's CompactSeedQR, so one encoder serves B8 and B10. The
switch never reaches a kit page: a wallet restore page holds no seed. More: W2-P-01 and W2-P-02
(rw:crates/refugium-view/src/create/texts.rs:815-817@9397132f); and for the passphrase switch: "With a passphrase, the seed's
words alone give a different key: you type the passphrase on the signing device after loading the seed. Lose the
passphrase and that seed's key can never sign." Default: primary "Export and start the sitting". Other: "Back", which
returns to A3 (step 2) with the names kept (W-3). Next: A5 when this Refugium has no file yet, else A6.

**A5. Save first.** Today's dialog (rw:crates/refugium-view/src/saveload/texts.rs:251@9397132f), opened before the
export instead of at approval.

> Instruction: Press Save to keep this Refugium in a file. A password is optional.

Acted on: file path, "Password", "Password again", "Save". The password fields are shown, and Save works with both
empty (W-5, Brian: "Saving should work without user typing in a password but field should be present"); two fields
that differ still give T5. The path is prefilled `<config_dir()>/<owner> and <heir>.refugium`
(SL-3's folder, rw:crates/refugium-view/src/restore/scan_record.rs:616-636@9397132f): in the names, `/ \ : * ? " < > |`
and control characters become `-`; if the file exists, the first free ` 2`, ` 3`, ... goes before `.refugium`. This is an
exception to SL-3's "no default name" for this route (E-MOH-8). The file is the v0 file with the empty password as its
password: the KDF runs on the empty password and no format changes (E-MOH-9). While "Password" is empty the dialog shows
T51 (it replaces T26 or T27, on every network):

> Shows: No password: anyone with a copy of this file can read it and see this wallet's coins. It holds no seed.

"It holds no seed" is true by the UI-wide seed rule (rw:crates/refugium-view/src/field_guard.rs:1-15@9397132f). More:
today's password warning, and "To protect the file, type the same password in both fields." (logged choice: the
warning names the next step, Brian's rule). Reopening needs no new prompt: "Open saved work" starts at the last file
(SL-8), its Password field starts empty, Enter presses Open, and an empty field opens a no-password file (SL-5). Default:
"Save". Other: "Cancel" returns to A4 and exports nothing. After the save the sitting folder is `<folder of the file>/<file
stem>-sitting/`, made if absent (A6); the plan is written there. Next: A6.

**A6, rewalk 1 (Brian 2026-12-15, W-UNIX-1, W-LAYOUT-1).** The non-preset approve route uses A6's form too (height and a
human date, prefilled; Enter accepts); no field, line, error or prompt on any approve route shows a Unix time (Brian,
standing rule 2026-12-13: "never show Unix time stamp ever"). The rw sweep of every holder-visible Unix time (GUI, printed
pages, saved HTML) is in the build report. The "Before your sitting" modal is smaller (title, buttons, diagram and spacing)
except the body text and the diagram legend, and every button lies inside the box; at 1280x720 it fits (W-FIT-1).

**A6. Approve.** Replaces today's SittingGuide (its height and Unix-seconds fields, G12) and the separate approval
screen (G13).

> Shows: Today: block <height>, <date>. From your Bitcoin node.
> Instruction: Approve to start the sitting. The heir's lock is checked against this block height.

The first line is the page's largest text. Acted on: today's seed family tree diagram and its "View as text".
More: "The sitting shows this height and date again; press Enter there if they are still right." Default:
"Approve and start the sitting". Other: "Back to seeds". Next: A7.

With no synced node or an unsynced one (STOP-1 (a)) the first line is replaced by two fields, "Today's block height"
(empty) and "Today's date" (prefilled `<date>` from this computer's clock); focus starts in the empty height field
(W-6, Brian: "I expect a prompt if I must enter or confirm Date and blockheight"; with a synced node nothing is asked
here, and the sitting's B3, its first screen after the host checks, asks him to confirm both). The instruction reads:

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
> Shows: No offline computer? You can make one from a spare computer and two USB sticks.

A button "How" under that line opens the offline-computer guide (RW-12; its text is below W1g); "Close" returns.

Acted on: the route's command with a copy button (today's). More: today's step 5 text. Default: none (it waits).
Other: today's read button (label `sitting-read-label`, rw:crates/mr-gui/ui/round/create.slint:2689-2692@9397132f),
which reads a result file the holder picks; today's "Set this approval aside". Next: B1 where the sitting runs; A8
when the result file is read.

### 3.2 The sitting (mr-sitting, approval with `preset owner-heir`)

Order: B1, B3 (only with an absolute lock; this preset always has one; B3d and B3w when shown), B2, B4 and B5 for root
1 when a seed is grown, then for each Drawn seed in letter order, B5p for each switched-on seed, B6, B7 (and B7h when
paper copies are by hand), then one backup at a time in this order: root 1 (when a seed is grown), seed B (when
Drawn; when grown, only after `l` at B10), seed C. Each backup is made and checked before the next: paper or hand by
B8 and B9, and every match goes to B9c; with `steel`, today's steel steps (SI-7e) in their place, and their read-back
match also goes to B9c. B10 follows the B9c of the check that covers seed B (seed B's own when Drawn, else root 1's);
B11 follows seed C's B9c. With `both`, each backup's paper copy (B8, B9, B9c) runs in this order, B10 and B11 follow
the paper checks, and every steel copy runs after B11, in the order root 1, seed B, seed C, before B12. Then B12, B13,
B14. The ids keep their numbers; B3 runs before B2 on this route only (W-7, Brian: "I expect the user to be told to
confirm date and blockheight before we get to this step"): a stop at B3w comes before the holder prepares materials.

Keys on every sitting screen B1 to B13: Esc opens today's step list (§T4,
mr:crates/mr-sitting/src/tui.rs:721-725@88a355c6b); Ctrl-Q and Ctrl-C open today's quit question (ST-Q-01,
mr:crates/mr-sitting/src/tui.rs:29@88a355c6b). B14 shows neither B-STOP nor a stop.

**B1. Host checks.** Unchanged (the network and stick checks of `net.rs`); the later D7 pass cuts it.

**B2. Start** (after B3, W-7). Replaces "Prepare for the sitting" (mr:crates/mr-sitting/src/sit.rs:175@88a355c6b).

> Shows: This sitting makes <k> seed backups: root 1's, for <owner>; seed C's, for <heir>.
> Instruction: Have paper or plates for <k> backups ready, then press Enter to start.

When seed B is grown (it may need its own backup at B10's `l`), the instruction reads instead:

> Instruction: Have paper or plates for <k> backups ready, one more to load seed B later, then press Enter.

The list names every secret backup in backup order, one per line: root 1's only when a seed is grown, then seed B's
when it is Drawn, then seed C's. `?`: today's preamble text. Default: Enter. Other: on a test network only, `skip`
(today's SI-SKIP, unchanged). Nothing in B2 is needed by B3: B2 asks for blanks and, on a test network, SI-SKIP, and the
tip check reads only the approval and the clock (mr:crates/mr-sitting/src/tipcheck.rs:253-305@88a355c6b). Next: B4.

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
shown. The host warnings and ST-T-12 stay on the first screen, above B3. Next: B3w when a warning applies, else B2.

**B3d. A typed value does not fit the approval.**

> Instruction: Is this a typing mistake? Type y to type them again, or n to keep them.

`y` asks both prompts again; `n` keeps them. Next: B3w or B2.

**B3w. Lock warnings (12-06 rule, unchanged conditions).** One instruction per warning; `?` shows today's full text
(mr:crates/mr-sitting/src/tipcheck.rs:231@88a355c6b, :237, :242), then: "Then approve the wallet again on the
desktop; no backup exists yet."

> Instruction: Approval is <n> blocks old. To count locks from today, type stop and approve again. Else type KEEP APPROVED LOCKS.
> Instruction: Lock at block <lock> is open or opens within 144 blocks. Too soon? Type stop, else KEEP APPROVED LOCKS.
> Instruction: Lock on <date> is open or opens within a day. Too soon? Type stop, else KEEP APPROVED LOCKS.

`KEEP APPROVED LOCKS` goes on; `stop` ends as B-STOP's stop (exit 130, nothing delivered); anything else shows the
line again. Next: B2.

**B4. Randomness source** (root 1 when a seed is grown, then each Drawn seed). Today's choice (mr:crates/mr-sitting/src/session.rs:16@88a355c6b).

> Instruction: How do you want to draw root 1's random bits? Press Enter for dice, hand-checkable.

For a Drawn seed "root 1's" reads "seed <L>'s". Acted on: today's four numbered sources. `?`: today's option texts.
Default: Enter = 1, dice, hand-checkable (D3). Other: 2, 3, 4 as today. Next: B5.

**B4, rewalk 1 (Brian 2026-12-15, W-RAND-1).** The screen shows the instruction above AND today's numbered list of the
four sources (ST_M_01's 1-4 list), not the instruction alone (Brian: "The menu from the prior version was better.").
Enter is still 1; `?` still shows the option texts.

**B5. Dice.** Today's entry (mr:crates/mr-sitting/src/tui.rs:1558@88a355c6b), which is B4's mode 1, dice hand-checkable;
modes 2 to 4 keep today's entries. B4's Enter is that mode, and B5 now says so (W-11, Brian: "I expect checkable dice
rolls be the default for prior step"):

> Instruction: Hand-checkable dice: roll one die and type each result, 1 to 6, as it lands.

Acted on: the roll counter and the roll-to-bit table (1: 00, 2: 01, 3: 10, 4: 11, 5: 0, 6: 1, as today's table
reads, mr:crates/mr-sitting/src/tui.rs:1565@88a355c6b). `?`: today's dice text. Default: none. When the last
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

**B6, rewalk 1 (Brian 2026-12-15, W-AFTERDICE-1, W-B6-1).** B6 shows, in this order: a first line that says what
happened (for a grown route, "Root 1 is drawn. Seeds B and C grew from it."; Drawn seeds are named likewise; the sitting's
builder words it and logs it), then "Wallet <set id> is made and checked.", then ONE "Press Enter to make the seed
backups." Its heading matches this page (not "Check the finalized wallet"). The seat-check and finalize detail and the
closing text move to `?`. There is no second "Press Enter to go on." on this route (Brian: "Having to press enter
commands seems confusing"). Every grown seed row of the status list, seed B included, is marked done when the seed is
made. A failed check keeps today's texts.

**B7. Backup form (A2, D2).** One question for every secret backup of the sitting. The sitting checks once, here,
whether `/usr/bin/lpstat -d` names a default printer (run with a cleared environment, as the companion is run,
mr:crates/mr-sitting/src/offline.rs:237@88a355c6b); B8's `p` depends on it.

> Instruction: Make every seed backup as a page on screen? Press Enter for yes, or type hand, steel or both.

(The page is Brian's W-16 and W-17 on-screen backup; the old line said "printed paper", which named a route that no
longer begins with a print. Logged choice.) When this route cannot draw a page (line mode, which has no full-screen frame,
or no RAM folder, today's condition for `P`, mr:crates/mr-sitting/src/tui.rs:1225-1230@88a355c6b):

> Instruction: Make every seed backup on paper, by hand? Press Enter for yes, or type steel or both.

`?`: "A backup page has the 24 words, the ms1 string and an ms1 QR code" and, when the Words QR switch is on (A4), ", and
a CompactSeedQR"; then ". By hand you copy the 24 words or the ms1 string. Steel needs the SeedHammer. Both makes one
paper and one steel copy, each checked." Default: Enter. Other: `hand`, `steel`, `both`; anything else shows the line
again. Steel copies run today's steel steps (SI-7e, unchanged) in the order of 3.2. Next: B7h when the paper copies are
by hand (`hand`, the second form's Enter, or its `both`), else B8 for the first backup (with `steel`, today's steel
steps for it).

**B7h. Hand copy: words or ms1 string** (W-14, Brian: "Hand should allow words OR ms1 string"). Shown once, whenever
paper copies are by hand.

> Instruction: Copy each backup's 24 words or its ms1 string? Press Enter for words, or type ms1.

`?`: "Either one alone restores the seed. A signing device takes the words; the ms1 string's checksum catches copying
mistakes." Default: Enter = words. Other: `ms1`; anything else shows the line again. The choice holds for every hand
copy of the sitting. Next: B8.

**B8. Make one backup** (W-14 to W-17, W-24; architect point 2). A new full-screen page (mr:crates/mr-sitting/src/tui/backup.rs:41-57@88a355c6b for the QR, :146-169 for its drawing), drawn whole on one screen so one photo holds all of it: the title ("ROOT 1: OFFLINE COMPUTER ONLY" for root 1, "SEED <L>: SIGNING DEVICE ONLY" for a seed; on steel and in the payload title, where mr allows 18 characters, "ROOT 1: OFFLINE PC" and "SEED <L>: DEVICE"; RW-10, Brian's STOP-A answer), the ms1 QR, and on a seed's page the CompactSeedQR beside it only when Words QR is on (A4) (root 1's page never has a CompactSeedQR: its ms1 QR is what mr-sitting reads, RW-13b), the 24 words numbered in four columns, the ms1 string in groups of four, and for root 1 "Root 1 fingerprint: <fp>." No file is written: the page lives only in the sitting's memory. It replaces today's record screen, its viewer and its print file on this route (mr:crates/mr-sitting/src/session/print_r2.rs:225-241@88a355c6b). It overrides ST-PL-19's "photograph neither" and the print note's "do not photograph it" on this route only (E-SIT-82). Brian's reading: "I expect the QR code or codes to show up on this screen and I will use a Polaroid or dumb digital camera to photograph the screen" (W-16); "No external file to open is desirable i.e. No open <path>" (W-17).

> Shows: Every photo of this page is a seed backup, and so is the camera's memory card. Keep them as safely as this backup, or destroy them.
> Instruction: Photograph this page, or press p to print it. Then press Enter to check it.

That instruction shows when a printer is found. With no printer, and always on the stick (which never offers `p`):

> Instruction: Photograph this page, then press Enter to check the photo.

After `p`, in the instruction's place:

> Shows: Printing. The printer can keep a copy in its memory: use one that is not shared or networked.
> Instruction: When the page is printed, press Enter to check it.

If `lp` fails the screen shows "Printing failed: <lp's message>. Photograph the page instead." and the first instruction
again. A window too small for the whole page shows only (never a part page; the build pins the minimum size in M-29):

> Instruction: Make this window larger: the whole backup page must fit on one screen.

By hand (B7's `hand`, with the form chosen at B7h; for seed C the fill reads "seed C's"), the screen shows the title,
only the form chosen, and for root 1 its fingerprint:

> Instruction: Write root 1's 24 words on paper, then press Enter.
> Instruction: Write root 1's ms1 string on paper, then press Enter.

Printing (the only print path; the sitting prints, no file is opened): `p` is offered only when B7's probe found a
default printer. It renders the page as a one-page PDF in memory (base-14 Courier text, QR modules as filled squares; no
new dependency) and writes it to the stdin of `/usr/bin/lp -t "Refugium page"` (the title names no seed). When that
page's B9 check matches, the sitting runs `/usr/bin/cancel -x <job id>` to purge the job (CUPS keeps a printed job's file
for a day by default, cupsd.conf(5) PreserveJobFiles); at B-STOP, quit and B13 it purges any job not yet purged. The
stick never offers `p`. Roll-to-bit lines (D3) are not on the photographed page: `r` on root 1's B8 shows them in the
page's place, `r` again the page (B10's `w` pattern); they stay on root 1's record screen as D3 rules.

`?`: "This page is the backup. Photograph it with a camera that is not a phone (a phone copies photos to its cloud), or
print it. Anyone who sees the page, a photo or a print can restore this seed." then the fingerprint sentence (ST-PP-09,
unchanged words). Footer: "p: print" (only when a printer is found) and, on root 1's page, "r: roll-to-bit lines".
Default: Enter. Next: B9.

**B8, rewalk 1 (Brian 2026-12-15).** (1) W-B8-1: one line on the page says that the QR, the 24 words and the ms1 string each
hold the whole seed, so keeping any one of them is the backup ("The user should be told that only one of these needs to
be backed up."); it stays inside the one-photo page. (2) W-B8-2 (Brian: "There should be a way to change what is in the QR
code between seed QR and MS1 string"): a key toggles the page's QR between the ms1 QR and the CompactSeedQR, on root 1's
page and on a seed's page; the default stays the ms1 QR. This overrides RW-13b's "root 1's page never has a CompactSeedQR"
for the explicit toggle only. B9's check accepts whichever form was shown (the camera or scan check decodes a CompactSeedQR
as well, and refuses a CompactSeedQR of another seed); a typed check is unchanged. The mr builder names the key and logs it.
(3) W-B8-3 (Brian: "I don't see any menu telling me any commands I can type"): the footer lists every key the page takes:
Enter (check it), `?`, the W-B8-2 key, `p` when a printer is found, and `r`. (4) W-B8-4: the `r` entry reads in plain
words (for example "r: show how your dice became bits"). (5) W-SEEDC-1: seed C's page, after B10, carries one line saying
that seed C gets its own backup because <heir> does not hold root 1. (6) W-SEEDC-2 (Brian: "Maybe it should ask if I have
the signing device with me at the moment. rather than assume"): before seed C's B8 the sitting asks "Is <heir>'s signing
device here?" (Enter yes, `n` no). Backup-first order stays: a device is loaded only after its backup's B9c. Yes: the page
says to make seed C's backup, then load it on <heir>'s device; B11 follows. No: the page says <heir> loads it later from
this page, and B11's `l` is recorded without asking again.

**B9. Check the backup (A3).** Straight from B8; today's seed form (E-SIT-65) with this instruction (for seed C the
fill reads "seed C's"), when the Words QR switch is off:

> Instruction: Scan the ms1 QR on root 1's page, or type its 24 words from the page, not memory.

With the switch on:

> Instruction: Scan the ms1 QR, not the words QR, on root 1's page, or type its 24 words.

The words QR is never a B9 input (same seed; a wedge scanner sends it as binary). B9 reads a photo or a print as it
reads the page (Brian: "I scan it with my barcode scanning device"). A hand copy's form accepts only the form copied
(today's form takes either, mr:crates/mr-sitting/src/tui/seed_form.rs:41@88a355c6b):

> Instruction: Type root 1's 24 words from your paper, not memory.
> Instruction: Type root 1's ms1 string from your paper, not memory.

The other form is neither a match nor a mismatch (no B9m, nothing counted); the field clears and shows:

> Instruction: Your paper has the 24 words. Type them, not the ms1 string.
> Instruction: Your paper has the ms1 string. Type it, not the 24 words.

A match goes to B9c (no Enter for the match itself). A mismatch shows today's result line ("SEED DID NOT MATCH" or
"COULD NOT READ SEED") and B9m. Next: B9c.

**B9c. Checked** (W-19, Brian: "I expect confirmation that something was confirmed and to be told what that something
was before moving on"). Every B9 match, and every steel read-back match, goes to B9c, not straight on. B9's old "Root
1's backup matches." line is B9c's first line. `<form>` is "backup page", "paper copy" or "steel plate". By what was
checked:

> Shows: Checked: root 1's <form> matches. It restores seed B and seed C.
> Shows: Checked: seed <L>'s <form> matches. It restores seed <L>, <holder>'s key.

The first line is for root 1 (a grown wallet; Drawn seeds have no root 1). Then the status list, then:

> Instruction: Press Enter to go on.

The list has one row per item, each row's statuses in this fixed order, joined by " · ", only those reached:

    Root 1              made · backed up · checked
    Seed B (<owner>)    made · on device
    Seed C (<heir>)     made · backed up
    Wallet card (mr1)   not made yet

Statuses: `made` (rolled or read), `backed up` (B8 passed), `checked` (B9 matched), `on device` (B10 or B11 Enter),
`load later` (B10 or B11 `l`). A grown seed's `backed up` and `checked` are its root's until it has its own page. The
card row reads `made` once B13's result is written. A seat's key is its seed's row (a key is derived from the seed).
B13 shows the same list above its instruction. The list is one region of B9c and B13: Brian asked for a picture of all
seeds, keys and the wallet descriptor with the status of each item, in the style of the diagram shown before the
sitting (W-19); it is requested from Astra (section 8, P7) and replaces this region by a later spec change with its own
TRACE row, fed by the same rows and statuses. The text list stays for a terminal smaller than the diagram, for line mode
and as the screen-reader text. Default: Enter. Next: B10 after the B9c of the check that covers seed B (seed B's own
when Drawn, else root 1's); B11 after seed C's; else B8 for the next backup in order. With `steel`, the steel read-back
takes B9's place in this rule.

**B9m. Mismatch menu** (SI-MM, cut).

> Instruction: No match. Type a: type again, e: make again, f: make on <form>, q: stop.

`<form>` is steel for a paper copy and paper for a steel copy; where SI-MM offers no `f`, the line has no "f: make on
<form>,". `a` repeats B9, `e` repeats B8, `f` as SI-MM, `q` B-STOP. A steel copy made on paper instead (this `f`, or SI-SF's `f` after a failed SeedHammer write) runs B8, B9 and B9c for that backup in B7's paper form; after B7 `steel`, in the form B7's Enter gives: the page where this route can draw one, else by hand, with B7h first when it has not been asked. Its B9m has no `f`, and B7's form stays `steel` for the later backups. Next: as chosen.

**B10. The owner's seed on the owner's device (D10).** A new TUI screen: seed B's CompactSeedQR, drawn large. Shown
only after the B9c of a checked backup that covers seed B (3.2).

> Shows: Seed B fingerprint: <fp>.
> Instruction: Scan this QR with <owner>'s signing device. Check it shows fingerprint <fp>, then press Enter.

When seed B's switch is on, the instruction reads instead (a CompactSeedQR carries no passphrase; the fingerprint
shown is the one with the passphrase):

> Instruction: With a passphrase, type it on the device after the scan. Check it shows fingerprint <fp>, then press Enter.

`?` (grown): "Seed B grows from root 1, so root 1's backup restores it: seed B gets no backup of its own. Load it on
a new device, or on one whose own seed is backed up." and "l: load seed B later. Seed B then gets its own backup now,
made and checked like the others." `?` (Drawn): "Seed B's own backup, made above, restores it." and "l: load seed B
later, from its own backup page." Default: Enter (the sitting cannot see the device; Enter records `on device` and goes
on). Footer: "w: show the words. d: the device shows another fingerprint. l: load later." `w` shows seed B's 24 words
in the QR's place (today's grown-key words screen, session.rs:4283) and `w` again shows the QR; Enter goes on from
either. `d`, "the device shows another fingerprint", when the switch is off:

> Instruction: The device holds another seed or passphrase. Wipe it, scan this QR again, then press Enter.

and when the switch is on:

> Instruction: The device holds another seed or passphrase. Type seed <L>'s passphrase on it, or wipe it and scan again.

**`l`, load later** (W-20, Brian: "I choose option for adding to signing device later which forces me to backup seed B
now"; W-25). For a grown seed B, `l` goes to B8 for seed B (title "SEED B: SIGNING DEVICE ONLY", in B7's form; with `steel` its steel steps;
with `both` its paper copy now and its steel copy in the steel series after B11, order root 1, seed B, seed C), then B9,
then B9c, then seed C's B8. B8's first line for it:

> Shows: Load later: seed B gets its own backup page now. Load seed B from it later.

For a Drawn seed B, `l` records "load later" and goes on (its backup exists). Seed B's status row reads `load later`.
**The receipt** (mr:crates/mr-sitting/src/receipt.rs:61-115@88a355c6b) gains two facts; its format name stays (no users;
mr and rw ship together): the `seeds[]` entry of the seed shown at B10 (and B11) gains `"device": "sitting"` (Enter) or
`"later"` (`l`), absent for every other seed; and a grown seed B's own backup is one more `items[]` entry after the SI-7b
items, `{"kit": <the owner's kit title, as root 1's inventory item>, "label": "SEED B", "kind": "seed", "state":
"verified", "copies": [...]}`. rw's `check_sitting_receipt` (rw:crates/refugium-view/src/create/sitting/offline.rs:111-130@9397132f)
accepts kind `seed` extras: at most one per seed whose `seeds[]` origin is `grown root <n>` and whose `device` is `later`,
label `SEED <its letter>`; any other `seed` extra is RF_G4. Next: B8 for seed C's backup (with `steel`, today's steel
steps for it).

**B11. The heir's seed on the heir's device (D10).** The same screen for seed C, shown only after seed C's B9c.

> Shows: Seed C fingerprint: <fp>.
> Instruction: If <heir>'s signing device is here, scan this QR with it, then press Enter. Otherwise press l.

When seed C's switch is on, the instruction reads instead:

> Instruction: If <heir>'s device is here, scan this QR, type seed C's passphrase on it, then press Enter. Otherwise press l.

`?` with the Words QR switch off: "<heir> can load seed C later by typing the 24 words from seed C's backup page." With it on: "<heir> can load seed
C later by scanning the CompactSeedQR on seed C's backup page, or typing its 24 words." (W-23, Brian: "I expect to
load Liz signing device by reading printed words on the backup photo and typing into her signing device.") Default:
Enter = `on device`; `l` = `load later` (the heir loads from seed C's page; the receipt's `device` records which). Other:
`w`, `d` as B10 (its `d` line is the one above, with seed C's letter). Next: with `both`, today's steel steps for every
backup in 3.2's order, then B12; else B12.

**B11, rewalk 1 (Brian 2026-12-15, W-B11-1; "It tells me to press enter without asking me to confirm fingerprint").** B11
mirrors B10: "Scan this QR with <heir>'s signing device. Check it shows fingerprint <fp>, then press Enter. Otherwise press
l." and, with seed C's switch on, the passphrase variant likewise. W-SEEDC-2's answer (device here or not) is folded in:
"no" shows the page as `l` does and records `load later`.

**B12. Recovery sheet offer** (SI-PHOTO; shown only when its memory probe passes, as today; W-24, Brian: "I might type
sheet and phot or someday print that").

> Instruction: Also show one recovery sheet with every seed, to photograph or print? Press Enter for no, or type sheet.
> Shows: This sheet holds every seed, so one photo or print of it is every backup at once. Keep it safe, or destroy it.

`?`: today's text (mr:crates/mr-sitting/src/session/photo_r2.rs:6@88a355c6b). Default: Enter = no. Other: `sheet`
shows today's on-screen sheet (mr:crates/mr-sitting/src/tui/recovery_sheet.rs:1@88a355c6b, one frame or numbered
camera-ready pages) with the Shows line above as its first line; its `P` prints by B8's `lp` path (every page, then the same purge);
no file is written (no viewer line). Its check is today's (photo, camera or scanned codes). On the stick `P` is not
offered. Next: B13.

**B13. Deliver.** Replaces today's two deliver screens (mr:crates/mr-sitting/src/session/si_end_r2.rs:248@88a355c6b, :291).
The status list of B9c shows above the instruction.

> Instruction: Every seed backup is made and checked. Press Enter to deliver the wallet to the desktop.

Default: Enter. **B13, rewalk 1 (Brian 2026-12-15, W-B13-1):** Brian ruled "Desktop only + say so": the sitting shows no
MR1 screen, and B13 adds "Next, the desktop shows the wallet card (MR1) and key plates for each kit." When a printed seed
page is still in the print queue after the purge was tried, B13 also shows:

> Shows: A printed seed page is still in this computer's print queue. Run cancel -x <job> before you leave this computer.

Next: B14.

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
A10's More), the "Chain tip" result line (S5), "Dice entry complete" (S8; A4), today's record screen with its `Q` viewer, its `P` print file
and its viewer step ("Open ... in an offline viewer", today's SEED_VIEWER), and the RAM-folder files `seed-backup.html` and `seed-backups.html` (B8).

### 3.3 GUI after the sitting

**A8. Result.** Today's import. When the result came from another computer, today's compare, cut:

> Instruction: Check the sitting shows this result check, then press "The result check matches".

Acted on: the 16-hex result check, button "The result check matches" (rw:crates/mr-gui/ui/round/create.slint:2679@9397132f).
Next: A10, which opens first (E17, E18); A10's "Continue" goes to A9.

**A8, rewalk 1 (Brian 2026-12-15, W-A8-1).** Whenever a sitting result is imported, the desktop shows its result check (16
hex digits, the form the sitting prints) with "The result check matches", the same machine included (Brian: "MR-GUI
doesn't show this number anywhere").

**A8, amended 2026-12-24 (ruled; `rw-result-check-note-unwired`).** The cut above left no instruction for a result check
that does not match. The approve page shows one more line, under the compare line:

> Instruction: If it does not match, do not press it: copy the result again.

Test: `moh_a8_mismatch_line`.

**A9. Step 6, ready.** Replaces OP-2's intro (rw:crates/refugium-view/src/create/walk.rs:651-660@9397132f).

> Instruction: Press Create the wallet to watch this Refugium in Bitcoin Core. The devices are set up after that.

Acted on: "Create the wallet" (primary), then one row per seed. Each row follows the receipt's `device` for that seed
(B10, B11; W-25). Seed B: "Seed B, <owner>: loaded in the sitting" with "Register" and "Load and register" when
`device` is `sitting`; "Seed B, <owner>: loads from seed B's backup page" with "Load and register" and "Later" when
`device` is `later` (grown or Drawn). Seed C follows the same rule: "Seed C, <heir>: loaded in the sitting" with
"Register" and "Load and register" when `device` is `sitting`; "Seed C, <heir>: loads from seed C's backup page" with
"Load and register" and "Later" when it is `later` (logged choice: B11's `l` makes seed C's state known, B11). More:
today's OP-2 text. Next: the device walk (W1 to W4) per row; "Open your Refugium"; A10 any time.
For a wallet made from an approval with `preset owner-heir` (the only wallets that meet A10; E17, E18), the wallet
page's "Receive" button is disabled (E18) while no kit's wallet restore page is made and checked; the lines below show on A9
and on the wallet page, beside "Receive" there. While no page is checked:

> Shows: No kit page is made and checked yet: until one is, this wallet lives only on this computer.

Once one is checked, "Receive" works, and until every kit row is "Packed" (or "Sealed") the same places show instead (E17):

> Shows: Kits not made yet. Make each kit's wallet restore page from Kits.

**W1. Load** (rw:crates/refugium-view/src/create/walk.rs:764-790@9397132f). For a seed with its own backup page
(seed C; seed B when Drawn or when it was loaded later at B10's `l`), the line follows the Words QR switch, read from
the accepted approval, never the draft (as the passphrase state is):

> Instruction: Use a new or empty device, and no other unless its own seed is backed up.
> Instruction: Type the 24 words from seed <L>'s backup page into the signing device.

With `words_qr` true (A4):

> Instruction: Use a new or empty device, and no other unless its own seed is backed up.
> Instruction: Scan the CompactSeedQR on seed <L>'s backup page with the signing device, or type its 24 words.

For a grown seed with no page of its own (seed B, `device` `sitting`), with the command `mr-sitting child --network
<net> --letters B` and a copy button under it:

> Instruction: On the offline computer, regrow seed B from root 1's backup with this command.
> Instruction: Load it on a new or empty device, and on no other unless its own seed is backed up.

More: today's Load texts. Buttons as today; the "Done" button reads "My device now holds my seed" (RW-16). Next: W2.

**W2. Fingerprint.** Today's text and buttons, unchanged.

> Instruction: On the device, show its master key fingerprint. Does it show <fp>?

"It does not match" shows, from the walk's `WalkSeed.passphrase` for the seed being loaded (<L> is its letter). Switch off:

> Shows: The device holds another seed or passphrase. Load seed <L> on a new or empty device. Do not wipe this one unless its own seed is backed up.

Switch on:

> Shows: The device holds another seed or passphrase. If seed <L> has a passphrase, type it on the device and look again. If not, load seed <L> on a new or empty device. Do not wipe this one unless its own seed is backed up.

**W3. Register.**

> Instruction: Register <refuge> on the device: open its registration file or QR code, and accept it.

W3 has no More (RW-18, E-MOH-11). **W4. Address**, today's text:

> Instruction: On the device, show the first address of <refuge> (index 0). Does it show this one?

While E18 holds, W4's More adds: "Do not send coins here until a kit page is made and checked."

**Receive before a device has checked the address** (W-31; Brian chose "Warn: not device-checked"). While no seed is
counted for the wallet (no signing device has matched its fingerprint and then the address W4 shows: today's counting
rule, rw:crates/refugium-view/src/create/walk.rs:883-912@9397132f), "Receive" shows beside the address one line, on the
wallet page of a wallet whose policy is the owner-heir or owner-heir-tr template (R5's test; a created or a restored
one; logged choice, since a restored wallet's address is as unchecked). It warns and never refuses, and it is added to
today's OP-RCV-NONE note, which stays:

> Shows: No signing device has confirmed this address yet. Check it on one before sending much.

The line goes when one seed is counted, which is when W4 matches for one seat.

## 4. KITS (GUI, the day of the sitting or any later day; D5)

**A10. Kits.** A new page, opened first after A8 (its "Continue" goes to A9) and later by a "Kits" button on the wallet
page and on step 6. "Continue" (to A9) is always shown. Brian: "I need to be reminded that public kits can happen later"
(W-26), so the instruction says it:

> Instruction: Show or print the first kit's wallet restore page, then check it. The other kits can wait for a later day.

**A10, rewalk 1 (Brian 2026-12-15, W-A9-1, W-FIT-1).** A10 is the first screen after A8 (checked in the GUI harness on the real AppWindow; the
real-binary drive at 1280x720 is owed); its first instruction line names the one next action; Step 6 (A9) likewise. Every page and modal fits a 1280x720
window with every button reachable without resizing (W-FIT-1; Brian: "It needs to be able to fit on a standard size
monitor"). **Owner-heir dashboard (W-DASH-1, Brian):** the owner-heir dashboard has no "Map cards", "Register" or "Guided"
buttons (Register's job is A9's rows; heir registration in Spend is a separate follow-up); other presets are unchanged.
**Receive (W-RCV-1):** while "Receive" is disabled (E18), the line beside it and a tooltip on the button read "Receive turns
on when one kit's wallet restore page is made and checked. Open Kits.", and a "Kits" button sits beside it. The line and the button
are for a wallet this window's Create holds; on a wallet opened from its saved file the line reads "Receive turns on when one kit's
wallet restore page is made and checked. To make one: Open saved work, press Continue, then Kits." and there is no button (Kits would
start a new Create there; review walkfix1 s1 I2). The tooltip shows when the pointer is on the disabled button (s1 I3).

**Rows.** Acted on: one row per kit: `<kit>: <copy>, <copy>, and its wallet restore page.` where `<copy>` is `<what>'s <form>
(<status>)`, e.g. "Owner's kit: root 1's backup page (checked), and its wallet restore page."; a public-only kit reads `<kit>:
its wallet restore page only.` `<what>` is root 1, seed B or seed C; `<form>` reads "backup page" (a page of B8, photographed or
printed), "hand copy of the words", "hand copy of the ms1 string", "steel plate" or "recovery sheet"; `<status>` is
"backed up" or "checked" (logged choice: the architect left the form names open). The owner's kit holds root 1's
backup (only when a seed is grown) and seed B's own backup when it has one (Drawn, or made at B10's `l`); the heir's
kit holds seed C's backup and is Sealed. Each row has "Show wallet restore page", "Print wallet restore page", "Check the page", "Mark",
the Packed (or Sealed) box, and its line `Wallet restore page: <public>.`, where `<public>` is "not made", "made, not read back"
or "made and checked". Each seed copy also has "Mark". The Packed box can be ticked only after the page is made (shown
or printed; before that it is disabled); it can be un-ticked, and it never changes the check. "Receive" works when any
row's check is "made and checked", whatever its box (E18). E17's line shows until every row's box is ticked, added kits
included. More: "A wallet restore page holds no secret: whoever finds it sees this wallet's coins, never spends them." then
today's "Who can recover what" text (mr:crates/mr-sitting/src/session/si_end_r2.rs:10@88a355c6b). The page shows, for
each kit, the items of its wallet restore page: the Refugium card (mr1) and the key plates (mk1) of every seat, passphrase
seeds included (STOP-3 (a) as amended by STOP-4), and the kit notes. Each seed's passphrase state comes from the
accepted approval's `sitting.make` entries, never from the draft. On a restored wallet (no accepted approval) A10 has
one row, "Wallet restore page": code 1 (the wallet birth, or its `unknown yet` form until the check, K1), the card, the seat checks and exactly the key plates read at R3, and no other plate, no backup status, no Mark
and no "Add a kit". Default: none. Next: K1, K2, K3.

**The record (W-32, Brian: "our wallet file needs to know the status of backups/kits and allow user to report secure
destruction vs. Theft of each").** The `.refugium` file gains one record kind, `KIND_BACKUP_STATUS = 0x0011` (home
tier 2, UTF-8 JSON; the next free kind after `KIND_WALK_INPUT = 0x0010`,
rw:crates/refugium-view/src/saveload/format.rs:82@9397132f; no format version change; the record list of SL-2 grows,
E-MOH-10), one per Create-made owner-heir wallet:

    {"schema":1,
     "backups":[{"id":"root-1","what":"Root 1","seed":null,"device":null,
                 "copies":[{"id":"root-1/1","form":"page","status":"checked","mark":null,"marked":null}]}],
     "kits":[{"id":"kit-1","title":"Owner's kit","holds":["root-1/1"],
              "public":"not made","packed":false,"mark":null,"marked":null}]}

`form`: page, hand-words, hand-ms1, steel or sheet. `status`: backed up or checked. `device` (seeds): sitting, later or
null. `public`: not made, made, not read back, or made and checked. `mark`: null, destroyed or stolen; `marked`: an ISO
date, shown to the holder as `<date>`, never as a number. A copy is in at most one kit. A10's two saved facts, the check
and the Packed box, are `public` and `packed` here, saved by today's autosave after each change with no Save press
(rw:crates/mr-gui/src/save_load.rs:9@9397132f), so E17 and E18 hold after the file is closed and opened again.
**Source.** At A8, from the accepted receipt only, never from the draft: each `items[]` entry with kind seed or root and
B10's `seed` item gives one copy (`verified` gives checked, `skipped-test-network` gives backed up; a secret item in
`printed-not-read-back` never reaches A8, rw:crates/refugium-view/src/create/sitting/offline.rs:104-109@9397132f
refuses it); `creator_sheet` gives a `sheet` copy of every backup; `seeds[].device` gives `device`; each inventory kit
gives a kit holding its items' copies.
**Marks** (stored and shown; they change no other rule: E17, E18 and Receive are unchanged): each copy and each kit has a
"Mark" menu: "Securely destroyed", "Stolen or lost", "Clear mark". Shown, in the copy's or kit's row:

> Shows: Marked securely destroyed on <date>.
> Shows: Marked stolen or lost on <date>.

What the wallet then does is not decided here (the FOLLOWUPS line `moh-marks-consequence`).
**The wallet-state record** (RW-7, RW-9b, RW-21). The `.refugium` file gains `KIND_WALLET_STATE = 0x0012` (home tier 2,
UTF-8 JSON; the next free kind after `0x0011`; no format version change; SL-2's list grows, E-MOH-10 extended), one per
owner-heir wallet, created or restored:

    {"schema":1,
     "birth":{"chain":"signet","height":301234,"date":"2026-12-14","name":"Owner and Heir","fixed":false},
     "scan_from":299090,
     "missing":"open",
     "seats":[{"letter":"B","fp":"7c1e2a90","fp_at":"2026-12-14","registered_at":"2026-12-14","address_at":"2026-12-14","epoch":0}]}

`birth`: code 1's fields, and `fixed`; null while the birth is unknown (R3 read no code 1, or code 1's `unknown yet` form), until the check sets it (**Birth after the check**, 5.3). While `fixed` is false the wallet has had no confirmed transaction, and each completed scan to the tip sets the birth again, later; `fixed` becomes true when the first confirmed transaction sets the birth, and the birth then never changes (5.3). `scan_from`: S of the first scan. `missing`: `open`,
`dismissed`, `rescanned` or null (no line: S at or below the floor, or a created wallet). `seats`: one per seat with any
step done on this computer, each date (UTC, ISO, shown as a date, never a number) set when W2r matched, when W3's "Done"
was pressed and when W4 matched; a step not done is null. "epoch" is R5's epoch when W4 matched (a seat entry without it was written at epoch 0). A created wallet's record is written at A8 (birth from the
approval, `fixed` false, so it rolls forward like a restored wallet's: Birth after the check, 5.3; `seats` from its own walk); a restored wallet's at Watch's save. Today's walk record (`DeviceRecord`: letter,
`fp_matched`, counts; rw:crates/refugium-view/src/create/walk.rs:116-138@9397132f) has no dates and R5 still saves a
finished setup as that record; the Restore records `0x0004-0x0008` (card, digest, plates, seat checks, step) keep the
inputs. No existing record format changes.

**More kits.** "Add a kit": a title field, then the copies to move into it (none means a public-only kit, for the holder
or a third party). A new kit gets its own K1 to K3 and its own `public`; a copy may move between kits. No new secret copy
is made in the GUI, which holds no seed (D6): a new copy needs a sitting (the FOLLOWUPS line `moh-kit-new-secret-copy`).
Packing a kit for E17 counts added kits.

**K1. Show or print the wallet restore page.** Two buttons, "Show wallet restore page" first and "Print wallet restore page". Either one sets
`public` to "made, not read back" (the box of K3 is enabled once a page is shown or printed).

*Show wallet restore page* (W-26, Brian: "I might do any 1 of those three"): a full-window view of the same page K1 prints (headline,
kit title, wallet name, set id, each code's QR with its label and string, the passphrase lines, the kit notes), drawn by the GUI,
with no file, one code per screen with "Next" when it does not fit; Esc closes.

> Instruction: Photograph this page; it holds no secret. Then close it and check your photo.

*Print wallet restore page:*

> Instruction: Choose where to save <kit>'s wallet restore page, then print it from your browser.

The page's headline (RW-4a, Brian: "Wallet restore page" everywhere, and this headline), at the top of the shown and the printed page:

> Printed: WALLET RESTORE PAGE. Scan this page to restore the wallet. It holds no secret and cannot spend.

Acted on: a save dialog prefilled `<folder of the .refugium file>/<kit title> wallet restore page.html`; after the save the
GUI opens the file with the system's default browser. The page: the headline, kit title, wallet name, set id, then every
code, numbered in this order: code 1 the wallet birth code, then the card's parts, then one seat check per seat the card leaves
untied (the value `mr verify` takes as `--seat-check`, from the accepted result; on the owner-heir template every seat), in seat
order, then each seat's key-plate parts in seat order; beside each QR code its label `Code <n> of <N>: <label>` and under it its
string, then, for each seat whose switch is on in the accepted approval, one warning line
(STOP-4, based on PASSPHRASE_TEST_NOTE, mr:crates/mr-codec/src/kits.rs:35@88a355c6b; `<L>` the seat's letter), then the
kit notes:

> Printed: Seed <L> has a passphrase. Anyone holding this page and a backup that regrows seed <L> can test passphrase guesses offline. Use a long passphrase and never store it with the kit.

On a restored wallet's "Wallet restore page" the state is unknown, so the page prints one general line instead:

> Printed: If a seed here has a passphrase, anyone holding this page and a backup that regrows that seed can test passphrase guesses offline. Use a long passphrase and never store it with the kit.

With every switch off and on a created wallet, no warning line is printed. Every string comes from the accepted
result; each seat's passphrase state comes from the accepted approval's `sitting.make` entries, never from the draft.
The page's item list is written by the GUI from the page as printed; mr's kit lines that list items (`  mk1 plates:`,
`  card:`, plate lines) are not copied; mr's passphrase and sealed-bag note lines are copied unchanged; its
seat-check note lines are not copied (each seat check is a code). The Words QR switch never reaches this page. Next: K2.

**Labels, numbers and code 1** (RW-5a, RW-7). Labels: `Wallet birth`, `Wallet card, part <i> of <k>`, `Seat check <L>`,
`Key plate <L>, part <i> of <k>` (<L> the seat's letter from the card's seat map). One code per string; a code is never split or
merged; <N> counts every code printed. Seat checks come before the plates so that their numbers are known once the card is read.
Seat checks are public (they are computed from the set id and the seat keys, mr:crates/mr-codec/src/kits.rs:1460-1465@88a355c6b), so
printing them costs nothing secret; the card digest is not a code (a code binding the card to itself adds nothing, and the
check never needs it). Code 1 is GUI text, so mr needs no format change; its string is

    wallet birth: <chain> <height> <YYYY-MM-DD> <wallet name>

`<chain>` is Core's chain name (`signet`, `testnet4`, `regtest` or `main`), `<height>` digits, the date the UTC date, and the
wallet name the rest of the line. It passes R3's seed rule ("signet" and digits are not list words; it has no control
character and no 48- or 96-digit or 32- or 64-hex piece). On a created wallet the GUI writes code 1 at A8 from the accepted
approval's chain reference: the tip height, the UTC date of its median time, and, with a typed tip (no node), the computer's UTC date
at A8; it is kept in A10's wallet-state record (`0x0012`) so a later K1 prints the birth the record then holds. Code 1 is on every wallet restore page
(fold STOP 1, Brian: "Unknown is only but always a temporary status"). Every wallet, created or restored, prints the birth it holds
when K1 runs. That birth rolls forward while the wallet has no confirmed transaction (**Birth after the check**, 5.3), so a reprint
prints the current birth; a page printed earlier keeps its older code 1 and stays valid, since an earlier birth only makes a restore
scan more, never less. While a restored wallet's birth is unknown (**Birth after the check**, 5.3), code 1 is

    wallet birth: <chain> unknown yet <wallet name>

"yet" is there for R3's seed rule: "birth", "main" and "unknown" are list words and "yet" is not, so this form never
lengthens a run of list words (with plain "unknown", a main wallet whose name starts with three list words would make a
run of six, refused at R3).

**K2. Check the page** (offered, may be skipped; walk-qr3 2026-12-12). Checking is from a photo or a print, never from
the screen:

> Instruction: Scan each QR code from your photo or print of <kit>'s page, not from this screen.

Acted on: a field and the page's checklist; each item ticks when its string equals the accepted result's. The field is
disabled while the page is shown on screen (a scan of the screen proves nothing); after the view closes, the strings from
the shown page tick it. The field applies R3's seed-backup rule (below). When all tick, the status reads:

> Shows: <kit>: wallet restore page made and checked.

While E18 holds (a wallet made from an owner-heir approval, no page made and checked), K2 also shows (W-27, Brian: "I
need to be reminded that [receive] is disable[d] until ..."):

> Shows: Receive stays off until one kit's wallet restore page is made and checked.

A string that matches no item:

> Instruction: That string is not on <kit>'s page. Scan the next QR, or print the page again.

Other: "Skip the check" sets this status, repeats the line above when E18 holds, and the row keeps "Check the page":

> Shows: <kit>: wallet restore page made, not read back.

Only "made and checked" lets "Receive" work (E18); "not read back" does not. The Packed box (K3) is a separate
fact (A10): skipping the check and then ticking Packed leaves "Receive" off. Next: K3.

**K3. Pack the kit.**

> Instruction: Put root 1's backup, seed B's backup and this page in <owner>'s kit, and keep it safe.
> Instruction: Seal this page in the tamper-evident bag, and seed C's backup in its own envelope.

The first line is the owner's kit when seed B has its own backup (Drawn, or made at B10's `l`); when seed B has none it
reads "Put root 1's backup and this page in <owner>'s kit, and keep it safe." With both seeds Drawn there is no root
1: the line reads "seed B's backup" where it reads "root 1's backup". The second line is a Sealed heir kit's (today's
SI-BAG, minus the typed word). An added kit's line reads "Put the backups listed on its row and this page in <kit>, and
keep it safe."; a public-only kit's reads "Keep this page where its holder can find it." (logged choices). Acted on: a
"Packed" (or "Sealed") check box; it replaces typing `sealed`. It is disabled until the page is made (A10). Next: A10.

For each seat whose switch is on in the accepted approval and whose key plate is on this page, when this kit holds a
backup that regrows that seed (root 1's backup when the seed is grown; the seed's own backup when it is Drawn), K3
also shows one line (<L> the seat's letter), so the holder sees that packing them together is the risk the page warns
of:

> Shows: Seed <L> has a passphrase, and this kit holds its key plate and a backup of it. Use a long passphrase; never store it here.

## 5. RESTORE

### 5.1 Owner restore (fresh desktop; the owner holds root 1's backup and the wallet restore page)

**R1.** A1 with "Open a Refugium from its plates".

**R2. Node, found by itself** (RW-2, Brian: "I expect it to connect automatically by discovering any and every node available
on the system"). At start-up and when R2 opens, the app gathers candidate nodes on this computer: (1) the remembered cookie
files (today); (2) the default cookie of the session's network under each OS default data folder (today; Windows:
`%APPDATA%\Bitcoin` and `%LOCALAPPDATA%\Bitcoin`; rw:crates/refugium-node/src/cookie.rs:180-237@9397132f); (3) each
running `bitcoind`, `bitcoin-node`, `bitcoin` or `bitcoin-qt` process of the user running the app, read from its command
line: `-datadir`, `-conf` (from that file: `datadir`, `rpccookiefile`, and `rpcport` only in the session network's
`[<section>]` or with its `<section>.` prefix; a top-level `rpcport` applies to mainnet only, Core's rule), `-rpcport`,
`-rpccookiefile`, and its chain flag. A process whose command line cannot be read is skipped silently. The cookie of a
candidate is `<datadir>/<chain folder>/.cookie` (signet `signet`, testnet4 `testnet4`, regtest `regtest`) unless
`rpccookiefile` names another; the port is Core's default for the chain unless one is given. Each candidate is tried with
today's checks; it counts only when getblockchaininfo's `chain` is the session's and the node has the session
network's known block: on signet the public signet's block 1, elsewhere the genesis block (a custom signet has the same
genesis block and another block 1, and is dropped). Same cookie and port
twice count once. The app reads only processes of its own user, so no elevation is asked on any OS; the network of a
candidate is settled by connecting, never by its flags.

- Exactly one candidate counts and is synced: connected, R2 is passed by (Brian chose "Skip R2" over "show R2
  connected"), the rail shows Node done, and Back reaches R2 showing it connected.
- Two or more: R2 lists them, one radio each labelled `<data folder> (port <port>)`, the remembered one first, else the one
  in the OS default folder; the first is preselected; "Connect" (default) connects it.

> Instruction: Several Bitcoin Core nodes run on this computer. Choose the one this Refugium uses.

- One counts but is not synced: today's syncing line.
- None: today's form, with above it:

> Shows: No Bitcoin Core node was found on this computer for <network>.
> Instruction: Start Bitcoin Core, then press Try again, or fill in its details below.

"Try again" repeats the search. A node typed in the form is checked as today (no genesis check is added to the typed path).

**R3. Scan the wallet restore page.** Today's restore scan panel (rw:crates/mr-gui/ui/round/restore.slint:225-266@9397132f).

> Instruction: Scan each QR code on your kit's wallet restore page, or type the string under it.
> Instruction: Never scan a page titled ROOT or SEED here: this computer is online.

The second line (RW-4b, Brian: "I might scan the seed by accident") is shown from R3's first frame, before any scan; H3 shows it
too. It names the two title prefixes that survive the steel short forms ("ROOT", "SEED"), so it holds on every medium. The seed
refusal below and its line stay as specified.

Acted on: the "Scan a public record" field and the list of records read. "More options" holds "Import kit file…",
"Paste whole kit" and today's creator-photo text. Default: when the card, every key plate and the check of every
seat the card leaves untied are read, the panel checks at once (it never waits for code 1 or a card digest): today's "Review
and check" and "Check" clicks go. A holder whose page lacks a seat's check (a page printed before codes were numbered) presses
today's "Review and check" and "Check" once the card and every key plate are read (logged choice); R4 then shows the
amber NOT_TIED_TEXT. The field applies the seed rule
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

**R3's panel line** (RW-5a, Brian: "I agree with your recommendations"). The panel's "Still needed" line on this route names
codes, never mr's items:

> Shows: Read <k> of <N> codes. Still needed: code <n> (<label>), code <n> (<label>).

<N> is known once the card and one part of every key plate are read. Before that:

> Shows: Read <k> codes so far. Still needed: <label>, <label>.
> For one code the first sentence reads “Read 1 code so far.”

In the second form an item whose number is known is written `code <n> (<label>)`. A key plate with no part read is written
`Key plate <L>`. The "minted card digest" item is not listed on this route. Code 1 is listed while unread but never holds the
check back. Repeats and order are as today ("<n> added · <m> already entered").

**R4. Checked.**

R4 shows today's check result for the state mr's verify gives: CHECKED_TEXT ("mr checked the Refugium plate, the key plates and
every seat.", rw:crates/refugium-view/src/restore/texts.rs:83@9397132f) only for Checked; NOT_TIED_TEXT (amber, Watch kept,
today's) for a page that lacks a seat's check, such as one printed before codes were numbered; a refusal shows today's refusal
and Watch stays off. With every check read, the state is Checked, so the "every seat" line is true; that is the fix of the
architect's finding on R3's trigger.

> Instruction: Press Watch this Refugium to make its watch-only wallet in Bitcoin Core.

Acted on: "Watch this Refugium" (rw:crates/refugium-view/src/restore/texts.rs:47@9397132f); it first shows A5's save dialog
(its texts, T51 and password rule) with the path prefilled `<config_dir()>/<wallet name>.refugium` (A5's character and " 2" rules),
then creates and watches the wallet: today's second click, "Create the wallet", goes. "Cancel" returns to R4 and watches
nothing. After the save the file is autosaved after each change (today's autosave), as a created wallet's is. The wallet name is
code 1's; without code 1 it is today's Core wallet name `watch-<set id first 8>`
(rw:crates/refugium-view/src/restore/run.rs:28-32@9397132f). R4 has no More (RW-6; Brian: "I find nothing useful behind more
button"). Next: the wallet, whose
"Set up a signing device" button opens R5. On a restored wallet "Receive" works at once: the holder holds a wallet restore
page already (E18 does not apply).

**Scan start** (RW-7). With code 1's birth read at R3, Watch imports from block S = min(<height>, H(<date> 00:00 UTC)) − 144 (never below
0), where H(t) is the highest block whose median time is before t, found by binary search with Core `getblockhash` and
`getblockheader`; the import's timestamp is block S's median time and the rescan starts at S (today's ScanFrom fields,
rw:crates/refugium-view/src/restore/run.rs:93-120@9397132f; today a restore from plates imports from 0). The minimum means a
mistyped or wrong-high height can only move the start earlier, never past a payment. A code 1 whose chain is not the session's
is refused at R3 with:

> Shows: That code is for a <chain> wallet, and this Refugium runs on <network>.

Without a birth, R4 shows a month list and a year field above Watch, with the first line when R3 read no code 1 and the
second when it read code 1's `unknown yet` form:

> Instruction: Code 1 was not read. In which month did you make this wallet? Leave empty if unsure.
> Instruction: Code 1 has no birth date yet. In which month did you make this wallet? Leave empty if unsure.

With a month and year, S = H(the first day of the month before, 00:00 UTC) − 144; empty, S is the network's floor: main 980,000,
signet 300,000, testnet4 120,000, regtest 0; a floor above the tip counts as 0. The field takes any month, before the floor
included (a signet wallet born before block 300,000 types an earlier month), and refuses a month after the current
one: Watch stays off, and under it stands

> Shows: That month has not come yet. Type the month in which the wallet was made, or leave it empty.

"Current" is the month of the node's median time while a node is synced, else of this computer's clock, and the next month from a
day before it begins (the holder's own calendar can be ahead of UTC, and the median time runs behind). A scan never starts
from such a month: a run that is started again with one typed since starts at the floor. Brian's floors
(RW-7: 300,000 for signet; mainnet 980,000 by Brian's answer of 2026-12-27, below the tip at the first mainnet release) and the architect's
testnet4 floor (about the same chain age as signet's, with margin for its uneven block rate).

### 5.2 Heir restore (GUI and signing device only, D9; the heir holds seed C's backup page and the wallet restore page)

**H1 to H3.** R1 to R3 with the heir's wallet restore page (STOP-3): the node found by itself, the never-scan line, the numbered
codes and the auto-check that waits for both seats' checks (the heir's page holds both as codes). **H4.** R4 (code 1 or the month field;
A5's save at Watch). **H5.** R5 with <heir>'s device: W1r's answer "A page titled SEED ...", W1s from seed C's page, W2r
(typed), W3, W4. No offline computer, no `restore-sheet`, and no seat check typed: both seat checks are codes on the heir's wallet
restore page. W1g stays reachable, since the GUI cannot tell who restored, but the heir holds no ROOT page.

### 5.3 Signing devices on a restored wallet

**R5. Set up a signing device.** A restored owner-heir wallet has no hand-back: it knows no names, no seed origins and
no backup pages. It knows each seat's letter (the card's seat map, mr:crates/mr-codec/src/card.rs:974@88a355c6b), each
seat's fingerprint (the card and the key plates read at R3) and what each seat spends (the card's paths: seat @0
"spends any time", seat @1 "spends after block <lock>"). R5 is built from these each time the wallet opens; no mr
format changes. R5 uses one epoch, the deposit epoch d(0): mr's first receivable epoch of refuge 0 at the 180-day lead at the
session tip, the epoch Receive hands out. W3's line names that epoch's lock, W3's registration file is that epoch's member's
policy and W4's address is that member's first address. R5 reads d(0) again whenever the session tip or the card changes. With
no deposit epoch (no session tip yet, or mr answers none or refuses) the wallet page shows no R5 button. R5 applies only when the card's policy is the owner-heir or owner-heir-tr template (two seats; seat @0
spends any time, seat @1 after one absolute lock). For any other restored card the wallet page keeps today's device
walk and shows no R5 button. The wallet page shows one button, "Set up a signing device", and no per-seed rows: the GUI cannot tell
who restored. While no seat of this wallet is counted (W-31's rule: a seat is counted when W4 matched at the current epoch d(0), as Create's walk counts per epoch, rw:crates/refugium-view/src/create/walk.rs:883-912@9397132f;
the app cannot see a device, so "no signers" means no walk record), it is the page's primary button (RW-9a) and the page shows:

> Shows: No signing device is set up for this wallet on this computer.

The line goes and the button turns secondary once one seat is counted. A finished setup is saved as today's walk record under the
matched seat's letter, and its dates in the wallet-state record (`0x0012`).

**Missing payments** (RW-7, RW-9b). After a restored wallet's first scan, when S was above the floor, the wallet page shows one
line with two buttons, "Scan again from block <floor>" and "Nothing is missing":

> Shows: Does a payment seem to be missing? Scan again from block <floor> to look further back.

The scan button rescans from the floor and the line goes; "Nothing is missing" hides it. Either choice is saved in the
`.refugium` file (`0x0012`); until one is pressed the line stays, after reopening too. Heights show with thousands separators; no
holder screen shows a Unix time. The minimal wallet page shows totals only, with no coin list (RW-8, ruled: later, the FOLLOWUPS
line `moh-rw8-coin-list`); this line reads against those totals.

**Birth after the check** (fold STOP 1; Brian: "Unknown is only but always a temporary status. Once checked, birthday is
equivalent to day before first transaction"; the roll-forward, Brian: "If a wallet has been checked and has never had a transaction,
yesterday is it's birthday. And if we open that wallet tomorrow and there are still no transactions, the birthday updates by 1 day";
the scope, Brian: "Yes, every wallet"). A restored wallet whose birth is unknown is checked at the first of: the end of
a scan that started at or below the floor (the first scan or the "Scan again" rescan; a floor above the tip counts as 0;
the end is today's scan end, rw:crates/refugium-view/src/restore/scan_record.rs:5@9397132f, so a cut-off scan counts for
nothing), or a press of "Nothing is missing". A scan that started above the floor checks nothing by itself. At the check the
GUI reads the tip's height T with Core `getblockchaininfo`, and then the wallet's transactions with Core `listsinceblock` (no
arguments: every transaction; the tip first, so that a transaction confirmed after the tip was read is never above it in
the list). F is the lowest `blockheight` of a confirmed transaction (an unconfirmed one has none and does not count). With a
confirmed transaction the birth is block b = F − 144 and is fixed for good; with none it is block b = T − 144 and is not
fixed (never below 0; 144 blocks is the day of `BORN_MARGIN_BLOCKS`, rw:crates/refugium-view/src/restore/run.rs:97@9397132f),
with the UTC date of b's median time. It is saved in `0x0012` (`fixed` true or false); the next K1 prints it. A page printed
before the check keeps its `unknown yet` code 1 and still restores (E33).

**The birth rolls forward** (Brian's rule, every wallet: a restored wallet, a created wallet from A8's birth on, and a birth
read from code 1 at R3, which is the starting birth). While `fixed` is false (the wallet has never had a confirmed transaction
at any completed scan), each completed scan to the tip reads T and the transactions as above and sets the birth again. A
completed scan to the tip is exactly one of two things, and nothing else counts:

- the end of a scan of this wallet that the GUI ran, today's scan end (rw:crates/refugium-view/src/restore/scan_record.rs:5@9397132f;
  a scan cut off before its end counts for nothing), when the scan's start block was at or below the held birth b (the first
  scan after Watch, "Scan again", a rescan);
- the catch-up of a saved wallet the GUI opens again (Watch's own `.refugium` file, or "Open saved work"), read from Core once
  per opening: the GUI has loaded the wallet's Core wallet, Core has rescanned the blocks that wallet missed before the load
  returned (Bitcoin Core v26.0, `CWallet::AttachChain` in `src/wallet/wallet.cpp`), `getwalletinfo` reports `scanning` false, and
  `getblockchaininfo` reports `initialblockdownload` false, and the scan record holds no pending line for this wallet (at whatever
  port and cookie file the node had when that scan started), and Core's import time of the wallet's descriptors is not later than
  the held birth's date. If any of these does not hold at the opening (a scan runs, the
  node is still syncing), nothing changes; the next opening tries again. Without a node (a typed tip) nothing rolls.

When Core's import time of the wallet's descriptors is later than this restore's own start (code 1's date, the first day of the
month before the typed one, the floor), no earlier scan covers this restore: the rescan offer stands, and says "Bitcoin Core may
have looked only from <month> on. If money seems to be missing, scan again from <birth>." before what a rescan costs. `<month>` is
that import time's year and month, `<birth>` this restore's own start: code 1's date, the year and month, or the floor's block. One
offer too many (after a rescan Core still gives the first import's time) is accepted. A wallet state that says where its first scan
started has the missing-payments line instead. That state may come from another computer: when Core's import time here is later than
the block that scan started at (a created wallet's: its birth), or this node has not reached that block, the rescan offer stands with
its usual words and nothing rolls.

What the holder gives in this sitting stands above that state: a month typed, or a code 1 read whose line is not the one the state
brought. When it asks for blocks from before the earliest block the state says was scanned (where the first scan started, or the floor
after "Scan again from block <floor>"; Core's import time alone where the state names no scan), the same offer and its note stand, with
that month or date as the start, also beside the missing-payments line and after "Nothing is missing". A code 1 born earlier
than the state's own, read while the card was out of step 2, counts too: the state keeps its own code 1, and a scan starts from, or is
offered from, the earlier birth. Of a code 1, the earlier of its
date and its block counts. A start before the floor is offered too: the floor is only where a scan with no month and no birth begins,
and the offered rescan reads the chain from block 0. After a scan from block 0 there is nothing older and no offer. Nor is there one
for a month or a birth that the scan covers, nor for a wallet opened again once no such offer is left: its birth catch-up runs as
above. An offer not taken outlives the sitting: Watch marks the scan record as cut off when it shows the offer, so a wallet opened
again has the rescan offer with its usual words, and no birth rolls, until a rescan ends. "Scan again from block <floor>" leaves the
offer standing for a month or a birth from before the floor. A state whose fixed birth is earlier than Core's import time here, while
Core lists no payment that old, comes from another node: the rescan offer stands there too, also after a scan that ended in this
session. Rows:
`late_start_every_cell_on_signet`, `_on_testnet4` and `_where_the_floor_is_0`.

**Another card over an opened wallet.** When the card in step 2 is changed and a wallet state is held, the state (birth, name, scan
start, registered devices) and code 1 are the first card's: they go, and so does the open signing-device panel. While the wallet's
file is open, the line under the card field says "Another card: open the file again to go back to <name>." A registered device
counts only for the seat and the fingerprint it was registered for.

Then, with F and T read as at the check:

- a confirmed transaction exists: b = F − 144 with its UTC date, `fixed` true, saved. From now on the birth never changes, in
  any case: not at a later scan, not when the transaction is later reorged out of the chain. This is also the one case where the
  birth can move earlier than the held one, when a rescan finds a payment below it (E36): the first transaction wins;
- none exists: b' = T − 144 (never below 0); if b' is later than the held b, the birth becomes b' with its UTC date (still not fixed), otherwise
  it stays (the roll-forward never moves the birth earlier, so a node on a lower tip changes nothing).

The saved birth is the one K1 prints (K1). A created wallet's pages printed at the sitting keep the sitting's height and date;
a page printed earlier keeps its older code 1 and stays valid, because an earlier birth only makes a restore scan more, never less.

A restore from a page starts at or before b − 144 (Scan start), so never after the first transaction, and this holds under the
roll-forward: while `fixed` is false, the scan that set b found no confirmed transaction up to T, so any transaction of the wallet
confirms above T (the tip was read before the list), that is, more than 144 blocks above b, and the restore start is more than 288
blocks below it; once fixed, b = F − 144 and the start is at or before F − 288. A page printed at an earlier birth starts earlier still.

**W1r. What you have** (RW-11, Brian: "Those three buttons make no sense. Explain each": W1r now asks the question the three
answers belong to).

> Instruction: What do you have for this signing device?

Answers, one button each: "A page titled SEED <L1> or SEED <L2>" (the card's letters, from its seat map) to W1s; "A device that
already holds my seed" to W2r; "Only a page titled ROOT 1" to W1g. No default.

**W1s. Load from a seed page.**

> Shows: Use a new or empty device. Loading a seed replaces the one the device holds now, and money of that seed is lost if its words are written down nowhere else.
> Instruction: Type the 24 words from your SEED page into the device, or scan its words QR.

Button "My device now holds my seed" (primary) to W2r; "Back" to W1r. More: "A page titled ROOT 1 never goes on a signing
device. If you loaded it, do not wipe the device yet: first make sure that every seed on it, and the words of ROOT 1, are written down elsewhere. Only then wipe it." (W1s keeps one More: by RW-6's test it holds an act, wipe.) A restored wallet
holds no approval, so it cannot know the Words QR switch (A4): W1s offers the words QR for a page that has one (logged choice).

**W1g. Regrow from root 1.**

> Instruction: On the offline computer, regrow your seed from the page titled ROOT 1, with your seat's command below.
> Instruction: Load it on a new or empty device, and on no other unless its own seed is backed up.

Acted on: one row per seat: its spend label and `mr-sitting child --network <net> --letters <L>` (<L> the card's letter
for that seat) with a copy button. More: today's grown Load text. Button "My device now holds my seed" (RW-16), to W2r. Below the
instruction, one line with a button "How" (RW-12):

> Shows: No offline computer? You can make one from a spare computer and two USB sticks.

**The offline-computer guide** (RW-12, Brian: "Guide now, image later"; the boot image is the FOLLOWUPS line
`moh-rw12-boot-image`). "How" on W1g and on A7's no-terminal variant opens this page; "Close" returns. mr-sitting already locks its
memory against swap and warns when it cannot (mr:crates/mr-sitting/src/hardening.rs:15-34@88a355c6b), so a live system needs no swap
step.

> Instruction: 1. On another computer, write a live Linux image, such as Ubuntu, to a USB stick.
> Instruction: 2. Copy the Linux .tar.gz of Refugium Wallet to a second USB stick: mr-sitting is in it. If you download it, check it first as your printed page or the release page says. If there are no checks, do not use it.
> Instruction: 3. Unplug the spare computer's network cable, then start it from the first stick.
> Instruction: 4. In the live system, turn Wi-Fi off before anything else.
> Instruction: 5. Plug in the second stick and unpack the file into the home folder. Open a terminal in the new folder and type your command there, with ./ before mr-sitting.
> Instruction: 6. When done, shut the computer down: the live system keeps nothing.

**The load page** (RW-14, Brian: "I look at a screen full of gibberish and wonder what do I do to load the required seed onto my
device"; RW-15, Brian: "I scan the onscreen QR code with my signing device or type in the numbered 24 words"; mr). The invocation is
unchanged: `mr-sitting child --network <net> --letters <L>`, one row per seat on W1g, so the manual's flag tables do not change. On a
terminal, `mr-sitting child` (not `mr child`) shows, for each letter of `--letters` in order, one full-screen page drawn like B8 (one
screen, never a part page; B8's too-small line): the title "SEED <L>: SIGNING DEVICE ONLY", the seed's CompactSeedQR, its 24 words in
four numbered columns, and:

> Instruction: Scan the QR with your signing device, or type the 24 words. Then press Enter.

Enter wipes the screen and shows the next letter's page; after the last it ends (exit 0). The root fingerprint, letters and card-note
lines are not shown on a terminal (W2r checks the device's fingerprint against the card, which is the check the note asked for);
from a pipe the output is today's. The root passphrase prompts stay as today ("empty for none"): root 1 never has a passphrase on
this route, but `mr-sitting child` cannot tell the route, and two Enter presses cost less than a flag. The root prompt on this
screen sequence ends by itself when the root is complete (E-SIT-84), so a keyboard-wedge scanner reading root 1's ms1 QR needs no
empty line (RW-13).

**W2r. Which seat** (RW-17, Brian: "I only see a hex number, not words like spends anytime so I click none of these").

> Instruction: On the device, show its master key fingerprint, and type its 8 characters here.

A field and "Check" (default). Spaces are ignored and case does not matter; anything but 8 characters 0-9 or A-F shows, under the
field:

> Instruction: Type the 8 characters, 0 to 9 and A to F, that the device shows.

A match with a seat (compared case-insensitively with each seat's fingerprint from the card) leads to W3 for that seat (today's
texts), whose screen starts with one line naming what it spends:

> Shows: This device spends any time.
> Shows: This device spends after block <lock>.

No match:

> Shows: No seat of this wallet has fingerprint <typed, upper case>.
> Shows: Look at the 8 characters on the device again and compare them with what you typed. If the seed has a passphrase, type it on the device and look again. Do not wipe this device: it may hold the only copy of a seed. If it still does not match, use another device, one that is new or empty, and load your seed there.

The field stays for a new try (a passphrase typed on the device changes the fingerprint); "Back" goes to W1r. There are no seat
buttons and no catch-all button. Create's W2 stays a yes/no on one value: a careless "It matches" there is caught one screen later (W3's
"The device refused it", and W4's address), so typing would add steps for no correctness gain; W2r needs typing because it has no single
value to compare. W4 stays Yes/No on the restore route too (RW-20): the address on screen is the wallet's own and the device holds a
seed whose fingerprint W2r already matched, so a careless "Yes" cannot send funds wrong.

## 6. Edge cases (decided)

| # | Case | Decision |
|---|---|---|
| E1 | No node, or a node not synced | STOP-1 (a): A6's typed-height form, checked by H1 to H3 and C1's checkpoint (E16); the sitting shows the typed values in B3, Enter accepts |
| E2 | A height typed in B3 disagrees with the approval | 12-06 doubts unchanged; B3d asks; `n` keeps the typed values; no lock changes |
| E3 | Stale approval (confirmed tip 10,000 or more blocks past the approved height) | B3w's first line; typed `KEEP APPROVED LOCKS`, or `stop`; locks kept on KEEP. With Enter at B3 the confirmed tip is the approved one, so this warning arises only after `e` (D11 amends 12-06) |
| E4 | A lock is open, or opens fewer than 144 blocks after the confirmed tip | B3w's second (height) or third (time) line; same acknowledgement or `stop` |
| E5 | An independent seed is chosen (A4 "Drawn in the sitting") | B4 and B5 draw it; it gets its own backup (B8, B9, B9c), not skippable; B10 (seed B) or B11 (seed C) follows its B9c; with `both`, its paper check. Test networks keep today's whole-sitting `skip` |
| E6 | Read-back mismatch | B9m; no Enter skips a seed backup |
| E7 | Quit mid-sitting | Ctrl-Q or Ctrl-C: today's quit question; `q` in B9m or `stop` at B3w: B-STOP's stop, exit 130; nothing delivered, as today. Never after delivery (B14) |
| E8 | Kit page check skipped | K2's "not read back" check; the row keeps offering the check; "Receive" stays off (E18), even when the row's Packed box is ticked |
| E9 | Heir with words only, no QR scanner | R3 and H3 accept typed strings; W1 offers typing the 24 words on the device; on a restored wallet, W1s offers the words too |
| E10 | Device shows another fingerprint | Sitting: B10 or B11's `d` line; GUI: W2's "It does not match" line, or on a restored wallet W2r's no-match lines |
| E11 | The heir's device is not at the sitting | B11: `l`; the heir loads later from seed C's backup page (W1); the receipt records `device` `later`, and A9's row for seed C follows it |
| E12 | The sitting cannot draw a page (line mode, or no RAM folder) | B7's second form; B8's by-hand line |
| E13 | A seed's passphrase is turned on | STOP-2 (a): B5p after the last roll; B10, B11, their `d` line and W2 tell the holder to type the passphrase on the device; the fingerprint shown is the one with the passphrase |
| E14 | Kits made on a later day | A10 opens from the wallet page any day; the wallet restore pages come from the accepted result |
| E15 | A holder loads root 1 (ROOT 1: OFFLINE COMPUTER ONLY) onto a device | W1r's answers send a ROOT 1 page to W1g; root 1's fingerprint matches no seat, so W2r's no-match lines send the holder to another device, new or empty; W1s's More says not to wipe the device before every seed on it, and the words of ROOT 1, are written down elsewhere |
| E16 | A typed height (no node) does not fit the date, or is below the release checkpoint, or the date is before the checkpoint's day (a wrong computer clock) | A6 shows C1's one line (it names the height and the date); Approve stays disabled until either is retyped to fit or "These values are right" is pressed. A6 shows one line at a time in the order H1, H2, H3, then C1 |
| E17 | Kits not made | Only for a wallet made from an approval with `preset owner-heir`: until every kit row's Packed (or Sealed) box is ticked, added kits included, A9 and the wallet page show "Kits not made yet. Make each kit's wallet restore page from Kits."; the checks and boxes are saved in the `.refugium` file at each change. A restored wallet shows no E17 line |
| E18 | Desktop lost before any wallet restore page is made and checked | Only a wallet made from an approval with `preset owner-heir` has this rule; every other wallet's Receive is unchanged (a wallet from another preset, the legacy plan route or Build my own, and a restored wallet). Until one kit page is made and checked, "Receive" is off and A9 and the wallet page show "No kit page is made and checked yet: until one is, this wallet lives only on this computer."; K2 shows its own reminder (W-27); A8 opens A10 first. A skipped check (K2) does not count, and ticking Packed does not make it count; W4's More says not to send coins here. A restored wallet is exempt (R4) |
| E19 | A seed's passphrase switch is on | A4 shows its warning line beside the switch (it names the remedy, a long passphrase); every kit page prints K1's warning line (same remedy, and never store the passphrase with the kit); K3 shows its line for a kit that holds a backup regrowing the seed; the key plate is on every page; nothing is refused (STOP-4) |
| E20 | B8's page cannot be shown or printed as asked | No default printer: no `p`, the photograph line only; `lp` fails: "Printing failed: <lp's message>. Photograph the page instead." and the first instruction again; a window too small: only the resize line, never a part page; the stick never offers `p`; no file is ever written (W-16, W-17) |
| E21 | A photo or print of a seed page exists | It is a seed backup: B8's Shows line says so on the screen, B12's line says it of the sheet, and B13 names a print job still queued after the purge; the holder keeps it as safely as the backup or destroys it (W-17) |
| E22 | A hand copy is typed in the other form | B9 shows "Your paper has the 24 words. Type them, not the ms1 string." (or the reverse); it is neither a match nor a mismatch, nothing is counted, and the field clears (W-14) |
| E23 | Seed B is loaded later (B10's `l`) | A grown seed B gets its own backup now (B8, B9, B9c); the receipt records `device` `later` and one `seed` item; A9's row, W1's page line, A10's owner row and K3's first line follow it (W-20, W-25) |
| E24 | The first save has no password | A5's T51 line shows; Save works; the file reopens with "Open saved work" then Enter and no password prompt (W-5) |
| E25 | Receive before any signing device has checked the address | The wallet page shows the W-31 line beside Receive; it warns and never refuses (W-31) |
| E26 | A backup or a kit is marked "securely destroyed" or "stolen or lost" | Stored in the `.refugium` file and shown with its date; no other rule changes; what the wallet does is decided later (W-32) |
| E27 | R2 finds no node, an unsynced one, or several | None: today's form with the no-node line and "Try again"; one unsynced: today's syncing line; two or more: the list, the remembered one first, the first preselected; a node of another network or a custom signet (another block 1) is dropped; a node typed in the form is checked as today (RW-2) |
| E28 | The wallet restore page lacks a seat's check (printed before codes were numbered) | R3 does not check by itself and its panel lists the missing "Seat check <L>" codes; today's "Review and check" and "Check" then give R4's amber NOT_TIED_TEXT with Watch kept; a refused plate shows today's refusal and Watch stays off (RW-5) |
| E29 | Code 1 is not read, reads `unknown yet`, or is for another chain | Not read or `unknown yet`: R4 asks the month and year, empty means the network's floor; another chain: R3 refuses it with its line; a wrong-high height can only move the start earlier (RW-7) |
| E30 | No signing device is set up on a restored wallet | R5's line shows and "Set up a signing device" is the primary button until W4 matches for one seat (RW-9a) |
| E31 | The 8 characters typed at W2r match no seat | W2r's two no-match lines; the field stays for a new try, "Back" goes to W1r (RW-17) |
| E32 | The holder has no offline computer | W1g and A7's no-terminal variant show the guide line; "How" opens the six steps (RW-12) |
| E33 | A restored wallet's page was printed before the check | Its code 1 reads `unknown yet`: a restore from it asks the month (R4); K2 of that print shows its no-match line for code 1 only; printing again gives the birth (Birth after the check) |
| E34 | A signet or testnet4 wallet paid before the floor | A floor scan does not reach those payments and still counts as the check, so the birth is set after them; the holder types an earlier month at R4 (it takes any month) or reads a code 1 born earlier, and Watch then offers the rescan. Mainnet's floor is below every wallet of this software (Brian, 2026-12-27) |
| E35 | The only transaction of a wallet is reorged out of the chain after it fixed the birth | The birth stays fixed at F − 144 and never rolls again (Brian: once seen, the first transaction's day is the birthday); an earlier birth only makes a restore scan more. Logged choice: the safe side, no funds effect |
| E36 | A rescan finds a payment below a rolled-forward birth (a wrong code 1, or E34's kin) | The first transaction wins: the birth is set to F − 144 and fixed, earlier than the held one. This is the only move to an earlier birth. A printed page with the later birth still restores from its start and may miss that payment; the holder types an earlier month at R4 or uses "Scan again from block <n>" |
| E37 | A wallet is opened while Core scans or syncs, or on a node with a lower tip | While Core scans or syncs there is no completed scan to the tip, so nothing changes and the next opening tries again. On a lower tip the scan completes, T − 144 is not later than the held birth, and the birth stays (Birth after the check) |

## 7. Refusals, warnings and exit codes that change

- Exit codes: none change (mr-sitting's closed scheme, mr:design/SPEC_mr_sitting.md:99-106@88a355c6b).
- Refusals added: A6's fields refuse input (H1 to H3; Approve stays disabled) and a typed height that does not fit
  (E16; overridden by "These values are right"); R3, H3 and K2 refuse and clear a seed backup (the line of R3);
  B5p refuses an empty passphrase, as today's explicit Yes. "Receive" is disabled until a kit page is made and
  checked (E18). B9's hand-copy form accepts only the form copied and answers the other with a line (E22); B8 shows
  only the resize line in a window too small for the page (E20); K2's field is disabled while the page is shown. None
  removed.
- Warnings: B3w's three lines replace the visible text of today's three tip warnings (their full text moves to `?`);
  conditions and the typed acknowledgement are unchanged, and each line names its remedy. B3d's question replaces
  MISTAKE_ASK (mr:crates/mr-sitting/src/tipcheck.rs:170@88a355c6b). New GUI lines: K2's no-match line and Receive reminder; W2's two
  mismatch lines; A4's passphrase warning, K1's printed passphrase warnings and K3's passphrase line (warn, never refuse; each
  names the remedy, a long passphrase); E17's and E18's lines (for an owner-heir wallet only) and W4's More line; A5's T51 (no password) and its More
  sentence; B8's photo line and its printing line; B12's sheet line; B13's purge line; the marks' lines (A10); the W-31
  line beside Receive. Each names its next step (keep or destroy the photo, use a printer that is not shared, run the
  command, type a password, check the address on a device).
- Restore walk (RW-1 to RW-21): refusals added: R3 refuses a code 1 for another chain (its line); W2r refuses anything but 8
  characters 0-9 or A-F (its format line); no other refusal. Warnings added: R3's and H3's never-scan line (before the fact: it
  names the pages not to scan, "ROOT" and "SEED"); R2's no-node line (it names "Try again"); R4's amber NOT_TIED_TEXT for a page
  that lacks a seat's check (today's text); the missing-payments line (it names the scan from the floor); R5's no-device line (the
  primary button is the next step); W1s's More (write down every seed on the device, only then wipe it); W2r's no-match lines (type the passphrase, or another device and load
  again). Removed: R4's More, W3's More, R2's own form when a node is found. Heights show with thousands separators; no holder
  screen shows a Unix time.
- Removed prompts: listed under "Not shown for this preset" (3.2) and A6's removal of G12's fields.

## 8. Pictures (D8)

Style shared by every prompt: flat vector illustration, soft muted colours (slate blue, warm sand, off-white),
thick rounded outlines, no brand names or logos, no readable text, plain light background, 4:3 landscape.

| # | Screen | Replaces | Prompt |
|---|---|---|---|
| P1 | B5 | the dice paragraph under `?` | Flat vector illustration, soft muted colours (slate blue, warm sand, off-white), thick rounded outlines, plain light background, 4:3. A hand rolls one six-sided die on a wooden table; beside it a laptop with no network cable shows a grid of small boxes filling with dots. No text, no logos. |
| P2 | B8 | the "what a backup page holds" sentence | Same style. One printed sheet of paper lying flat: one square QR code at the top, below it four neat columns of short grey placeholder bars standing for words, and one long grey bar for a code string. A small padlock icon in a corner. No readable text, no logos. |
| P3 | B10, B11, W1 | the load instructions | Same style. A small handheld signing device with a camera window held up to a computer screen that shows one large square QR code; a soft beam joins the device to the code. No readable text, no logos. |
| P4 | B10, W2 | the fingerprint check | Same style. A handheld signing device and a computer screen side by side, each showing the same short row of eight grey blocks, with a green tick between them. No readable text, no logos. |
| P5 | A10, K3 | the pack-the-kit sentence | Same style. Two kits on a table: one a plain folder holding a printed page with QR codes and a backup sheet; the other a sealed tamper-evident plastic bag holding a printed page, next to a small sealed paper envelope. No readable text, no logos. |
| P6 | R3, H3 | the scan instruction | Same style. A person at a desktop computer holds a printed page with several QR codes up to a small webcam-style scanner; on the screen a checklist fills with green ticks. No readable text, no logos. |
| P7 | B9c, B13 | the status list | Requested from Astra, not written here (W-19, Brian: "Show Astra the diagram that users sees before sitting and mimic that style"): /scratch/code/codex-tmp/CLAUDE-QUESTIONS-FOR-ASTRA.md, its 2026-12-13 section "Graphics request from Brian: a status diagram for the sitting"; deliverables in /scratch/code/codex-tmp/moh-status-diagram/, delivered 2026-12-13. The text list stays until a later spec change places it |
| P8 | R3, H3 | the "never scan a ROOT or SEED page here" line (answer 2) | Same style. One printed page held up to a small webcam-style scanner, marked by a distinct header band colour; two other pages with different band colours set aside on the desk, each with a clear "not this one" cross. No readable text, no logos. |
| P9 | W1g, A7 | the "No offline computer?" guide (answer 9) | Same style. An ordinary laptop with its network cable unplugged and lying beside it, a USB stick plugged into its side, its screen showing a plain start-up screen. No readable text, no logos. |

## 9. Tests that change (paths at rw 9397132f and mr 88a355c6b; rule per row)

| # | Test or driver | Rule |
|---|---|---|
| T1 | rw:scripts/offline-sitting-journey.py:254-283@9397132f | The owner-heir walk answers B1 to B14 (B3 before B2): drop the patterns for the typed tip (256-258), "Dice entry complete" (262), the passphrase question (263), the inventory and y/n questions (264-265), per-item form (266), "written correctly" (268), the passphrase echo (270-271), public strings (272), `sealed` (273); add Enter at B3 (before B2), B2, B7, B8's page (no viewer line), B9c, B10, B11; the driver answers B7h only for `hand`, and types the scanned ms1 string at B9. Other walks: Enter at B3 for every policy with a lock (D11); the rest unchanged |
| T2 | rw:scripts/offline_sitting_gui.py:387-535@9397132f | Owner-heir: no "Grown from root 1" clicks (421-433; assert both radios start grown), no folder chooser (333, 436), no click on "Owner and heir" (A2 preselects it), no "Before your sitting" page (444-470), save before approval (487-495) with both password fields left empty (A5); after the result is read (A8) the next screen is A10, and its Continue goes to A9 |
| T3 | rw:scripts/visible_wallet_journey.py:196-352@9397132f | Restore by R1 to R4 (no `restore-sheet`, lines 60-70 not run for owner-heir); Open walk reads A9's rows; heir walk H1 to H5 through R5 (W1r's answer "A page titled SEED ...", W1s from seed C's page, W2r typed with seat @1's fingerprint); owner walk R4 (with A5's save at Watch) then R5 through W1r's answer "Only a page titled ROOT 1" and W1g; R2 passes by itself against the driver's node (R-44). The creation walk (316-352): after A8 the driver is on A10: K1 save, K2 types each string from the saved page, K3 ticks Packed, Continue to A9, then Receive; a second run presses "Skip the check" and asserts Receive stays disabled with E18's line (R-28) |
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
| T14 | mr:crates/mr-sitting/tests/common/drive.rs:1@88a355c6b | The shared driver keeps today's prompts for other presets; an owner-heir arm answers B1 to B14 (B3 before B2) |
| T15 | mr:crates/mr-sitting/src/session/qr3_backups_tests.rs:1@88a355c6b | Public-item print rows unchanged for other presets; an owner-heir approval never shows the print question |
| T16 | rw:crates/refugium-view/tests/w2_sitting.rs:179-192@9397132f | `w2_make_defaults`: asserts every seed kind starts Draws; for a path from a preset card a Creator seed and an Heir seed start Grown and a Cosigner seed and an Emergency seed start Draws (D1, per kind), Build my own keeps Draws for every kind. Other tests that rely on a preset's Drawn default for a Creator or Heir seed move as the build finds them |
| T17 | rw:scripts/offline-sitting-journey.py:759@9397132f | The `--receive` flow (creation and two optical restores into Receive) does the same kit steps as T3's creation walk: A10's K1, K2, K3, then Continue, so Receive is enabled |
| T18 | rw:crates/refugium-view/tests/save_file.rs:3560-3580@9397132f | `sl7_weak_password`: lines 3571-3572 pin today's empty password to T26; they become `assert_eq!(d.weak_warning(Network::Signet), Some(texts::T51));` (E-MOH-9; R-41) |
| T19 | mr:crates/mr-sitting/src/session/qr3_backups_tests.rs:786-787@88a355c6b | `SEED_P_NOTE` and `VIEWER_ONE` pin today's print note and viewer line (and mr:crates/mr-sitting/tests/qr3_pty.rs:90@88a355c6b, mr:crates/mr-sitting/tests/w1t_pty.rs:676@88a355c6b match the viewer line): kept for every other route; an owner-heir approval asserts the opposite, no viewer line, no print file and B8's photo line (M-23, M-29) |
| T20 | rw:crates/refugium-view/tests/restore_check.rs:1@9397132f | Tests that expect the panel to reach Checked (or to watch) with the card and the key plates only add every untied seat's check first, or assert that no check runs and the panel lists the checks (E1's probe: without them the state is NotEveryTied, with a substituted plate watched); R-49 is the new row |
| T21 | rw:crates/refugium-node/tests/remembered.rs:1@9397132f and rw:crates/refugium-node/tests/cookie_per_chain.rs:1@9397132f | The start-up try at the remembered files and the session chain's default cookie stays as R2's candidate sources (1) and (2); R-43 and R-44 add the process source, the genesis check and the one-or-several rule |
| T22 | rw:crates/refugium-view/tests/create_6_9.rs:378@9397132f | The pinned Reg text (with walk.rs:790 and REGISTER_INTRO, texts.rs:1046) loses the Skip Checks sentence (E-MOH-11); it ends "and accept it on the device."; T-CE-17's row in rw:design/SPEC_create_6_9.md:378@9397132f follows (R-50) |
| T23 | rw:crates/refugium-view/src/create/walk.rs:810@9397132f | A Load screen's buttons read "My device now holds my seed", "Back", "Skip" (today "Done", "Back", "Skip"); any test that pins them moves (R-58) |
| T24 | mr:crates/mr-codec/tests/sitting.rs:1907-1961@88a355c6b | The title rows (`payload::write` of "KEEP; DO NOT LOAD", the 18-character rule at :1954-1961) take the new titles; lines :2591, :2609-2631 and :2787-2793 (`blob::split` and `titles_block_len`, which pin today's title lengths) move with the new short forms (M-35) |
| T25 | mr:crates/mr-sitting/src/session/steel_tests.rs:103@88a355c6b and mr:crates/mr-sitting/tests/sit_roots.rs:19@88a355c6b | Every mr-sitting test and fixture that names a plate title (`KEEP`, `SEED <L>`, ST-PLAN-W1, ST-BR-10, ST-PL texts quoting `<PLATE>`) takes the short form of E-SIT-83 (`sit_core.rs`, `sit_brought.rs`, `sit_hot.rs`, `verify.rs`, `glossary-entries.txt` too) |
| T26 | mr:crates/mr-cli/tests/fi3_root_child.rs:52@88a355c6b | The pinned root prompt stays for piped runs (the fi3, fi6 and fj goldens are piped); the terminal prompt is E-SIT-84's new text (M-36, M-37) |
| T27 | rw:crates/mr-gui/tests/moh_gui.rs, w2_sitting_wiring.rs (rewalk 1) | Tests that read the dead non-preset approve fields (`offline-time`, "Median block time (Unix seconds)") or the old Receive line move to A6's form and the W-RCV-1 text (`rw2_gap2a_job_refuses_a_too_close_epoch` expects a date; `moh_receive_off_*` expect the W-RCV-1 Receive line; `moh_p_a10_rows_and_add_a_kit` and `moh_a9_rows_per_seed` expect the one-action A10 and A9 instructions); every other preset's test stays as is (rewalk 1, Brian 2026-12-15) |
| T28 | mr:crates/mr-sitting/src/session/moh_tests.rs (rewalk 1) | Tests pinning B4's one-line screen, B6's heading and second Enter, B8's footer and B11's old instruction move to the rewalk 1 texts (named in the mr build report) |

## 10. Build impact (each one FOLLOWUPS `owed-to-build` line)

1. rw: `Make::default_for` gives Grown for a Creator seed and an Heir seed on a preset card, Draws for a Cosigner seed and an Emergency seed on a preset card, and Draws for every kind on Build my own (D1); today it takes only the seed's kind and gives Draws (rw:crates/refugium-view/src/create/menu/seeds.rs:244-247@9397132f), so it learns whether the path came from a preset card. Tests: T4, T16, R-1, R-31.
2. rw: A1 no first-launch dialog; A2 preselects "Owner and heir" with Continue enabled and the new line; A3 default names; A3 passes step 3 by for a preset; Back from step 4 returns to step 2 with the names kept.
3. rw: A4 layout: two rows with only the Grown and Drawn radios (no Brought, no Made elsewhere on this route), Drawn hint, "More options"; the per-seed "Passphrase" switch (STOP-2 (a)) on every seat's row, the heir's included, with its warning line (STOP-4); the draft and approval carry it in `sitting.make`; A4's three instruction variants; the Words QR switch in "More options" (off by default) and its `words_qr` key in the draft's and the approval's `sitting` object.
4. rw: A5 save at Export; an optional password (both fields shown, Save enabled with both empty, T51 in `texts.rs` and in `SaveDialog::weak_warning`); the path prefilled `<owner> and <heir>.refugium` in `config_dir()` with sanitised names and the first free " 2", " 3"; the sitting folder `<stem>-sitting` next to the file; no folder chooser by default; no format change and no KDF change (E-MOH-8, E-MOH-9).
5. rw: A6 replaces SittingGuide and the approval screen for every preset; no Unix-seconds field anywhere; the no-node form (STOP-1 (a)) with H1 to H3 and focus in the empty height field; the per-network checkpoint table (main, testnet, signet) and its check by tipcheck's rule (C1, E16); the release checklist step that refreshes the checkpoints from a synced node of each network; A6's one-line-at-a-time order (H1, H2, H3, then C1) and C1's line with its More.
6. rw: A7 per route, A8, A9 cut texts; A9's rows follow the receipt's `device` for seed B and seed C; W1 to W4 instruction lines with the old texts behind More; W1's two page lines (Words QR off and on, read from the accepted approval) and, on a restored wallet, W1r's question and W1s (item 26); seed C's load text uses its page; W2's two mismatch lines; the W-31 line beside Receive.
7. rw: A10 Kits page (opened first after A8; rows of copies and a wallet restore page, "Mark", "Add a kit"), the `0x0011` backup-status record (SL-2's list; written at A8 from the accepted receipt; E-MOH-10), K1 "Show wallet restore page" (full-window view, no file) and "Print wallet restore page" (HTML, QR per item, strings from the accepted result, the passphrase warning lines), K2 check from a photo or print (field disabled while the page is shown) with skip, status and the Receive reminder, K3 check box and its passphrase line; each kit's two facts (the check; the Packed box) saved in the `.refugium` file by the autosave at each change; E17 and E18 lines (made, not printed) and W4's More line, for a wallet made from an approval with `preset owner-heir` only; "Receive" disabled until one kit page is made and checked.
8. rw: the owner-heir approval's kit inventory for the sitting lists secret backups only (D5); public items are the GUI's.
9. rw: R3 checks at once (its trigger is item 21's); R4 one click watches and creates the wallet (after A5's save at Watch, item 31). R5: the restored owner-heir (or owner-heir-tr) wallet's device walk (W1r, W1s, W1g, W2r) from the card's seat letters, fingerprints and paths, with today's device walk for any other restored card; no hand-back read. R3, H3 and K2 refuse and clear seed backups (the seed rule widened to SeedQR forms, to a control character other than a tab or a line end, and at Enter to a value of only list words; drop-until-Enter).
10. mr: owner-heir route order of 3.2 (B3 before B2; B2 list, B5's hand-checkable line, B6 merge, B7 one form, B7h, B8 as a full-screen page with no file, B9 match to B9c and the hand form filter, B9c with the status list, B13 shows the list); one backup at a time, the `steel` and `both` order; B12's on-screen sheet without a RAM file on this route; one E-SIT erratum (E-SIT-82).
11. mr: B3 prefilled tip check with `e`, B3d and B3w lines (with `stop`), D11, every policy with a lock; the approval review line shows dates.
12. mr: B5p after the last roll; no passphrase question unless a seed's switch is on; the switch's reading from `sitting.make`.
13. mr: B10 and B11 on-screen CompactSeedQR with fingerprint, `w`, `d` and `l` keys, their passphrase lines, B11's two instruction variants, the receipt's `device`, and `l`'s seed B backup (B8, B9, B9c for seed B).
14. mr: B12 and B13 cut lines; B-STOP's text for every route; Esc keeps §T4 and Ctrl-Q keeps ST-Q-01; no stop question after delivery.
15. rw and mr: pictures P1 to P6, P8 and P9 placed once Astra's renderings arrive (Brian, 2026-12-14: "Ask Astra for all needed renderings"); P7 (the status diagram, delivered 2026-12-13 by Astra) replaces the status list by a later spec change.
16. rw and mr: the toolkit manual's mr-sitting pages follow the printed-text changes (no flag changes).
17. mr: the print path (B8's `p`): the `lpstat -d` probe at B7, the in-memory one-page PDF writer (base-14 Courier, QR modules as filled squares, no new dependency), the `lp` and `cancel -x` seam with a cleared environment, the purge at B9's match, at B-STOP, at quit and at B13, and B13's purge-failure line. The stick offers no `p`.
18. rw and mr: the receipt gains `seeds[].device` and a grown seed B's own `seed` item; rw's `check_sitting_receipt` accepts that item (RF_G4 for any other `seed` extra); A8 writes the `0x0011` record from it (R-36).
19. rw: R2 discovery (`refugium-node`): a process reader per OS (Linux `/proc/<pid>/cmdline` of own-uid processes; macOS `KERN_PROCARGS2`; Windows the process command line through the `windows-sys` APIs already in Cargo.lock, own-user processes only); a minimal bitcoin.conf reader (`datadir`, `rpccookiefile`, network-section `rpcport`); candidate dedup; the genesis check, which needs Core method `getblockhash` (shared with item 23); R2's list, its passed-by rule and its two lines. Tests: R-43, R-44.
20. rw: the rename "wallet restore page" in every A10, K1, K2, K3, R3 and H3 text, the button labels, the save-path stem and the headline; the R3/H3 never-scan line. mr: E-SIT-81's wording (rides mr#315). Tests: R-45, R-46.
21. rw: K1 code numbering and labels from the accepted result (the seat checks by `mr_codec::render::seat_checks_used` or the sitting's `--seat-check` lines, rw:crates/refugium-view/src/create/finish.rs:44@9397132f; both must equal `mr verify`'s); the seat-check note lines dropped from the copied notes; R3's auto-check trigger (the card, every key plate and every untied seat's check); the code-numbered panel line; R4's state-by-state line. Tests: R-47, R-48, R-49, R-12.
22. rw: drop R4's and W3's More; cut the Skip Checks clause at walk.rs:790 and texts.rs:1046, with their pinned tests. Toolkit manual: the Coldcard sentence (docs only; no flag change). Test: R-50.
23. rw: code 1 writer (A8, kept in `0x0012`) and R3 parser; `refugium-node` Core methods `getblockhash` and `getblockheader` (the Method enum has neither today); the H(t) search; the S rule; R4's month and year; the floor table; the missing-payments line and its state. Tests: R-51, R-52, R-53.
24. rw: R5 button weight and line from the counting rule. Test: R-54.
25. mr: B8, B10 and B11 page titles; steel and payload short forms (`ROOT <n>: OFFLINE PC` for n 1 to 9, `ROOT: OFFLINE PC` above, `SEED <L>: DEVICE`); `blob.rs` accepted titles; the title-letter reader; tests (E-SIT-83). rw: every text naming the pages. Tests: R-55, M-35.
26. rw: W1r question and answers, W1s. Test: R-56.
27. rw: the offline-computer guide line and page (W1g, A7). Test: R-57.
28. mr: `collect_lines` with the complete-root end on a terminal; the terminal prompt text; root 1's page without CompactSeedQR (E-SIT-84). Toolkit manual: the `mr child` prompt text (lockstep rule). Tests: M-36, M-37, M-38.
29. mr: `mr-sitting child` terminal load page (B8's drawing code, the CompactSeedQR encoder of B10); errata entry E-SIT-85. Toolkit manual: the `mr-sitting child` page's output description. Test: M-39.
30. rw: the "My device now holds my seed" label on W1, W1s and W1g; W2r's field, matching and lines; W3's spends line on this route. Tests: R-58, R-59, R-14.
31. rw: A5 at Watch on restore; `KIND_WALLET_STATE = 0x0012` (format.rs, SL-2's list, E-MOH-10); its writer at A8 and at Watch; per-seat dates from W2r, W3 and W4. Tests: R-60, R-61.
32. rw: code 1's `unknown yet` form (K1's writer, R3's parser, R4's second line); the check (a scan's end with S at or below the floor, or "Nothing is missing"); `refugium-node` Core method `listsinceblock` (the Method enum has none today, rw:crates/refugium-node/src/core.rs:14-34@9397132f); the birth b = F − 144 (T − 144 with no confirmed transaction), saved in `0x0012` with `fixed`; the birth rolls forward while no transaction: at each completed scan to the tip (a scan's end that started at or below b, or an opened wallet's Core catch-up: `loadwallet` returned, `getwalletinfo` `scanning` false, `getblockchaininfo` `initialblockdownload` false) b = T − 144 when later, until the first confirmed transaction fixes b = F − 144 for good; the existing `GetBlockchainInfo` and `GetWalletInfo` methods are read for this. Tests: R-62, R-63, R-64, R-65, R-66.
33. rw and mr (rewalk 1, Brian 2026-12-15): the non-preset approve route uses A6's form and no holder-visible text shows a Unix time (W-UNIX-1, sweep in the build report); the SittingGuide modal shrinks (W-LAYOUT-1); every page fits 1280x720 (W-FIT-1); the sitting's result check shows on the desktop on every import (W-A8-1); A10 opens first with one next action (W-A9-1); the owner-heir dashboard drops Map cards, Register and Guided (W-DASH-1); Receive's disabled line, tooltip and Kits button (W-RCV-1). mr: B4 menu, B6 merge text, B8 lines, toggle and footer, seed C's device question, B11 mirror, B13 desktop line (W-RAND-1, W-AFTERDICE-1, W-B6-1, W-B8-1 to W-B8-4, W-SEEDC-1, W-SEEDC-2, W-B11-1, W-B13-1). Toolkit manual: every printed-text change of mr-sitting follows in lockstep. Tests: R-67 to R-74, M-41 to M-52.

## 11. Spec sentence to test

Row names are the TRACE names a plan gives these tests (R-n rw, M-n mr); each runs by exact name.

| Spec | Row | Expected |
|---|---|---|
| A1 first launch | R-2 `moh_a1_first_launch_shows_no_intro` | Start shows; no dialog; "How Refugium works" opens it |
| A3 names, step 3 | R-3 `moh_a3_preset_defaults_names_and_passes_step_3` | Owner, Heir; Continue lands on step 4; "Back" from step 4 lands on step 2 with the names kept, and step 3 is reached only by its tab |
| A4 defaults (D1) | R-1 `moh_a4_every_preset_seeds_default_by_kind` | every preset card's Creator and Heir rows `Make::Grown` and its Cosigner and Emergency rows `Make::Draws` (owner-heir and at least one other preset); Build my own rows `Make::Draws` |
| A4 Drawn hint | R-4 `moh_a4_drawn_seed_shows_own_backup_hint` | the hint line under a Drawn row |
| A5 save first, folder | R-5 `moh_a5_export_saves_first_and_folder_is_next_to_file` | dialog at Export; plan in `<stem>-sitting/` |
| A6 node tip | R-6 `moh_a6_approval_shows_node_tip_as_date` | first line with `<height>` and `<date>`; no 10-digit number on the page |
| A6 no node | R-7 `moh_a6_no_node_asks_height_only` | empty height field with focus on it, date prefilled, approve disabled until typed; H1 for "92a", H2 for 0 and (mainnet) 92,700, H3 for "14/12/2026"; "927 000" and "927,000" accepted |
| A9 and W1 | R-8 `moh_w1_grown_seed_with_own_page_loads_from_page` | seed C's W1 line names its backup page, not `mr-sitting child`; with `words_qr` false it reads "Use a new or empty device, and no other unless its own seed is backed up. Type the 24 words from seed C's backup page into the signing device." and with it true "Use a new or empty device, and no other unless its own seed is backed up. Scan the CompactSeedQR on seed C's backup page with the signing device, or type its 24 words." |
| A10 to K3 | R-9 `moh_k1_public_page_strings_equal_result` | every string on the page equals the accepted result's |
| K2 skip | R-10 `moh_k2_skip_marks_not_read_back` | status "wallet restore page made, not read back"; while E18 holds, K2 and "Skip the check" show "Receive stays off until one kit's wallet restore page is made and checked." |
| K2 mismatch | R-11 `moh_k2_unknown_string_line` | K2's no-match line; nothing ticks |
| R3, R4 | R-12 `moh_r3_scan_checks_at_once_and_watch_creates` | no "Review and check" click once every code but code 1 is read; one Watch click, then A5's Save (R-60), makes the wallet |
| R5 | R-13 `moh_r5_restored_wallet_offers_device_setup` | a restored owner-heir wallet shows "Set up a signing device" and no seed rows; W1r's question and its three answers; no `mr-sitting child` on W1r or W1s; a restored `2of3-heir` card shows today's device walk and no R5 button, never W2r's field |
| W2r | R-14 `moh_r5_w2r_matches_fingerprint_to_seat` | the 8 characters typed (R-59's cases) match a seat's fingerprint from the plates and lead to W3 for that seat; no seat buttons and no "None of these"; a typed no-match shows both no-match lines; root 1's fingerprint matches no seat |
| W1g | R-15 `moh_r5_w1g_letter_equals_sitting_letter` | create then restore: each W1g command's `--letters` equals the letter the sitting gave that seat |
| A7 | R-16 `moh_a7_instruction_per_route` | three routes, three lines; the copy route shows the read button |
| A8 | R-17 `moh_a8_compare_line` | the cut line and the "The result check matches" button |
| A9 | R-18 `moh_a9_rows_per_seed` | the row texts for seed B and seed C; "Register", "Load and register", "Later" |
| W1 create | R-19 `moh_w1_grown_owner_seed_create_walk` | seed B grown: W1's regrow line and `mr-sitting child --letters B` |
| K1 | R-20 `moh_k1_save_path_and_browser_open` | the save dialog prefilled `<folder>/<kit title> wallet restore page.html`; the file opens in the browser |
| K3 | R-21 `moh_k3_packed_checkbox` | the check box sets "Packed" ("Sealed" for a Sealed heir kit); no typed word |
| A4 switch | R-22 `moh_a4_passphrase_switch_records_in_approval` | every seat's row, the heir's included, has the switch, off by default; on is recorded in the draft and in the approval's `sitting.make` entry; root 1 has none |
| A6 checkpoint (C1) | R-23 `moh_a6_typed_height_misfit_asks` | typed 92,700 on signet: C1's line shows and Approve is disabled; a height that fits its date passes; "These values are right" enables Approve and records `typing_confirmed`; regtest is not checked; a node's height is not checked; a right height with a date two years before the checkpoint shows C1's line (it names the date), and editing the date to today's clears it |
| R3, H3, K2 seed scan | R-24 `moh_public_scan_refuses_seed_backups` | ms1, 24 words, 96 digits, 64 hex, a value with a control character (a binary QR read as text), a word-list QR read one word per line (refused at Enter) and a wedge-typed ms1 (one key per edit); 32 hex digits with matching halves pass; a Restore field (Card strings, Card digest, Key plate, Seat check) refuses the same: each clears, the line shows and stays, nothing is listed or stored |
| W2 | R-25 `moh_w2_mismatch_line_names_seed_and_passphrase` | the two mismatch lines of W2 with <L> filled |
| K1 notes | R-26 `moh_k1_page_items_and_passphrase_plates` | a page lists the items it prints; with a switch on for any seat, every page carries every seat's key plate and, per such seat, K1's printed warning line, ending "Use a long passphrase and never store it with the kit."; K3 shows its line for a seat whose passphrase and key plate sit with a backup of it; with every switch off, no warning line |
| A8, A10, E17, E18 | R-27 `moh_kits_status_persists_and_reminds` | A8's Next opens A10 first; each kit's check and Packed box are saved in the `.refugium` file at each change, with no Save press, and read back after a reopen; E17's line shows until every row's box is ticked |
| E18 | R-28 `moh_receive_off_until_kit_page_checked` | "Receive" is disabled with E18's line until one kit page is made and checked; a skipped check keeps it off; ticking Packed after "Skip the check" leaves Receive off; ticking Packed before the page is made is refused (the box is disabled); one row checked turns Receive on whatever its box; W4's address screen carries its More sentence while E18 holds; a Build my own wallet and a restored wallet show Receive on and no E17 or E18 line |
| A4 warning | R-29 `moh_a4_passphrase_switch_shows_warning` | the switch on shows A4's warning line beside it, ending "Use a long passphrase.", with no extra screen and no extra Enter; off removes it; the switch stays on; with a switch on, A4's instruction is "Grown seeds share root 1's backup, but a passphrase seed also needs its passphrase. Press Export when ready." |
| K1 restored | R-30 `moh_k1_restored_page_general_warning` | a restored wallet's "Wallet restore page" holds code 1, the card, the seat checks and exactly the key plates read at R3, and K1's general warning line (ending "Use a long passphrase and never store it with the kit.") |
| D1 per kind | R-31 `moh_d1_quorum_presets_default_by_kind` | `2of3-heir`: the Creator and Heir rows start Grown and both Cosigner rows start Draws; `3of5-2heirs`: the Creator and both Heir rows start Grown and the four Cosigner rows start Draws; no Emergency row starts Grown; a holder can change any row |
| A6 one line at a time | R-32 `moh_a6_one_line_order_h1_h2_h3_c1` | each pair shows one line: H1 with H3 shows H1; H2 with H3 shows H2; H3 with a misfit shows H3 and no C1 line; C1's misfit with the doubt question shows C1's line, and "These values are right" clears both; fixing a shown line shows the next that applies; "both checks apply, one press answers both" |
| A4 kinds | R-33 `moh_a4_owner_heir_offers_grown_and_drawn_only` | on the owner-heir route each A4 row offers exactly W2-S-02 and W2-S-01 and the Passphrase switch; no "Brought", no "Made elsewhere" anywhere on A4 or in its More options; Build my own still offers both |
| A4 Words QR switch (W-15) | R-34 `moh_a4_words_qr_switch_records_in_approval` | the switch is off by default; on is recorded as `sitting.words_qr` in the draft and in the approval's `configuration.sitting`; the switch never reaches a kit page |
| A9 rows follow `device` (W-25) | R-35 `moh_a9_seed_b_row_follows_device` | the two A9 rows of seed B and the two of seed C by `device`; A10's owner row names seed B's backup when it has one; W1's page line for a seed with its own page; a `seed` item for a seed whose `device` is not `later` is RF_G4 |
| A8 status record (W-32) | R-36 `moh_a8_writes_backup_status_from_receipt` | an owner-heir receipt with a `seed` item and `device` values gives the 0x0011 record's backups, copies, statuses and kits; reopen the file, the same record |
| A10 marks, added kits (W-32) | R-37 `moh_a10_marks_and_added_kits_saved` | mark, clear a mark, add a public-only kit, move a copy; close and reopen: all kept; Receive's state is unchanged by a mark |
| K1 Show wallet restore page (W-26) | R-38 `moh_k1_show_page_no_file_and_k2_from_photo` | Show writes no file in the folder; K2's field is disabled while the page is shown; after the view closes, the strings from the shown page tick it; K3's box is enabled after a page is shown or printed; the statuses read "made and checked" and "made, not read back" |
| A5 path (W-5) | R-39 `moh_a5_default_path_and_free_name` | the path is `<config_dir()>/<owner> and <heir>.refugium`; `/ \ : * ? " < >`, the vertical bar and control characters in a name become `-`; an existing file gives " 2", then " 3" |
| A2 default (W-2) | R-40 `moh_a2_owner_heir_preselected` | A2 shows "Owner and heir" picked and Continue enabled with its line; no pick-first line on first view; picking another card shows today's line |
| A5 no password (W-5) | R-41 `sl13_empty_password_shows_no_password_line` | an empty Password shows T51 on Signet, Main, Testnet and Regtest; Save is enabled; "abcd1234" keeps T26 on Signet and T27 on Main; `sl1_empty_password` still passes; T18's line moves to T51 |
| Receive before a device check (W-31) | R-42 `moh_receive_warns_until_a_device_checks_address` | with no seed counted, Receive shows the W-31 line beside the address on an owner-heir or owner-heir-tr wallet, created or restored, and OP-RCV-NONE's note stays; one counted seed removes the line; no other template shows it |
| R2 candidates (RW-2) | R-43 `moh_r2_candidates_from_processes_and_conf` | through a fake process list, file system and conf the candidates are exact: `bitcoind -signet -datadir=/d` gives `/d/signet/.cookie` on port 38332; a conf with top-level `rpcport=1` and `[signet] rpcport=38339` gives 38339; `signet.rpcport=38340` gives 38340; another user's process is skipped; an unreadable command line is skipped |
| R2 connects (RW-2) | R-44 `moh_r2_connects_alone_lists_several_drops_other_chain` | with fake nodes: one synced node, R2 is passed by and the rail shows Node done; two, R2 lists both with the first preselected; a testnet4 node in a signet session is dropped; a node with chain "signet" and another block 1 is dropped; none, the form and both lines |
| Wallet restore page (RW-4a) | R-45 `moh_restore_page_named_and_headlined` | the K1 view and the printed HTML start with the headline; A10's row reads "Wallet restore page: not made"; the buttons read "Show wallet restore page" and "Print wallet restore page"; the save path ends ` wallet restore page.html`; no rw holder-visible constant in `create/texts.rs`, `restore/texts.rs` or `texts.rs` contains "public page" (case-insensitive) |
| Never-scan line (RW-4b) | R-46 `moh_r3_never_scan_root_or_seed_line` | R3 and H3 show the line with an empty field, before any scan |
| Numbered codes (RW-5a) | R-47 `moh_page_numbers_every_code` | for the fixture wallet the K1 view and the HTML list exactly: code 1 `Wallet birth`; `Wallet card, part 1 of 1`; `Seat check B`; `Seat check C`; `Key plate B, part 1 of 2`; `Key plate B, part 2 of 2`; `Key plate C, part 1 of 2`; `Key plate C, part 2 of 2`; each check's string equals the probe's mr `--seat-check` value |
| Panel line (RW-5a) | R-48 `moh_r3_panel_names_missing_codes` | scans out of order with a repeat and two misses give "Read 6 of 8 codes. Still needed: code 4 (Seat check C), code 8 (Key plate C, part 2 of 2)." (8 codes by the order above); before the card, "Read 2 codes so far. Still needed: Wallet card, ..." |
| R3 trigger (RW-5b) | R-49 `moh_r3_waits_for_seat_checks_and_refuses_substituted_plate` | in the `restore_check.rs` harness (extends the architect's probe E1): the card and both plates without the checks give no auto-check, and the panel lists both seat-check codes; plus both checks give Checked, CHECKED_TEXT and Watch on; the substituted plate @1 plus both checks gives VerifyRefused and Watch off; CHECKED_TEXT never shows in any state but Checked |
| No More, no Skip Checks (RW-6, RW-18) | R-50 `moh_r4_w3_no_more_and_no_skip_checks` | R4 and W3 expose no More; no rw holder-visible text contains "Skip Checks"; `create_6_9.rs:378`'s pinned Reg text ends "and accept it on the device."; T-CE-17's test pins the new REGISTER_INTRO |
| Birth code, scan start (RW-7) | R-51 `moh_birth_code_written_and_scan_start` | a created fixture wallet's page has code 1 `wallet birth: signet <tip> <date> <name>`; restore reads it; the import's timestamp is block S's median time and the rescan start is S = min(h, H(d)) − 144; a typed h above H(d) gives H(d) − 144; a testnet4 code in a signet session shows the refusal line |
| Month and floors (RW-7) | R-52 `moh_r4_month_year_and_floors` | no code 1: R4 shows the line; March 2026 gives S = H(2026-02-01) − 144; empty on signet gives 300,000; a fake tip of 50,000 on testnet4 gives 0; a month before the floor is accepted; `a_birth_month_that_has_not_come_is_refused`: 2072 typed for 2027 is refused in one line and nothing is asked of Core |
| Missing payments (RW-7, RW-9b) | R-53 `moh_missing_payments_line` | it shows only after a first scan with S above the floor; "Scan again from block 300,000" rescans from 300,000 and removes the line; "Nothing is missing" removes it, and it stays removed after save and reopen; it shows again after reopen when neither was pressed |
| Setup button (RW-9a) | R-54 `moh_r5_setup_button_primary_until_a_seat_counted` | a restored wallet shows the line, and the button is primary; after W4 matches for one seat, the line is gone and the button is secondary; the same after save and reopen |
| Titles (RW-10) | R-55 `moh_texts_name_root_1_and_seed_pages` | no rw holder-visible text contains "KEEP; DO NOT LOAD"; W1r, W1g and E15's texts name "ROOT 1" and "SEED <L>" |
| W1r, W1s (RW-11) | R-56 `moh_w1r_asks_what_the_holder_has` | W1r shows the question and the three answers with the card's letters (B, C); each answer leads to W1s, W2r or W1g; W1s's line and button; Back from W1s returns to W1r |
| Guide (RW-12) | R-57 `moh_no_offline_computer_guide` | W1g and A7's no-terminal variant show the line; "How" shows the six steps in order; "Close" returns |
| Label (RW-16) | R-58 `moh_device_holds_seed_label` | W1g, W1s and create's W1 show "My device now holds my seed"; no "Loaded" or "Done" on them |
| W2r typed (RW-17) | R-59 `moh_w2r_typed_fingerprint` | seat @0's fingerprint typed in upper case with a space after 4 characters (e.g. "7C1E 2A90" for 7c1e2a90) goes to W3 with "This device spends any time."; the heir seat shows "spends after block <lock>"; "deadbeef" (no seat) shows both no-match lines and keeps the field; "7c1e2a9" and "7c1e2a9g" show the format line; create's W2 is unchanged |
| Watch saves first (RW-21) | R-60 `moh_restore_watch_saves_file_first` | Watch shows A5 prefilled `<config_dir>/Owner and Heir.refugium` from code 1; without code 1 the name is `watch-<id8>.refugium`; Cancel returns to R4 with no Core wallet created; after Save the file has `0x0012` with birth and `scan_from`; after W2r, W3 and W4 the seat's three dates are set; close and reopen restores the wallet page, the missing line state and the counted seat |
| Heir inherits (H1 to H5) | R-61 `moh_heir_restore_inherits_restore_rules` | the heir fixture page restores through H1 to H5: R2 passed by (fake single node); the never-scan line; the auto-check after both seat-check codes; the A5 name from code 1; W1r to W1s; W2r typed with the heir seat's "spends after block <lock>"; W4 counts the seat and the primary button turns secondary |
| Unknown yet code 1 (fold STOP 1) | R-62 `moh_restored_page_code1_unknown_yet` | a restored fixture wallet whose R3 read no code 1: K1's view and HTML print `Code 1 of <N>: Wallet birth` with `wallet birth: signet unknown yet watch-<id8>`, and the codes' numbers equal a created wallet's page with the same seats and plates; R3 reading that page lists no code 1 under "Still needed", holds no birth, and R4 shows "Code 1 has no birth date yet. ..."; `wallet birth: main unknown yet Family trust account` passes the seed rule |
| Birth set at the check (fold STOP 1) | R-63 `moh_birth_set_at_check_day_before_first_tx` | fake node, signet, no code 1: (a) empty month (S = 300,000), one transaction at block 300,500: after the scan's end `0x0012`'s birth is 300,356 with block 300,356's UTC date and `fixed` true, K1 prints it, and a restore from that page starts at or before 300,212; (b) a month typed (S above the floor): after the first scan's end the birth is null and code 1 reads `unknown yet`, then "Nothing is missing" sets it; (c) as (b), but "Scan again from block 300,000" sets it at the rescan's end, not at the press; (d) a scan cut off before its end sets nothing, and a later check changes nothing |
| No transaction yet; the birth rolls forward (Brian) | R-64 `moh_birth_rolls_forward_while_no_transaction` | fake node, signet, a restored wallet with no code 1, an empty month, no confirmed transaction, fake tip 310,000: the check sets `0x0012`'s birth to 309,856 with its UTC date, `fixed` false. Reopened with the catch-up complete (`loadwallet` returned, `getwalletinfo` `scanning` false, `initialblockdownload` false) at tip 310,288: the birth is 310,144 with its date, and K1's view and HTML print it as code 1. Left unchanged: a reopening with `scanning` an object; a reopening with `initialblockdownload` true; a scan cut off before its end; a reopening on a lower tip (310,100); a run with no node. An unconfirmed transaction (no `blockheight`) does not stop the roll |
| First transaction fixes the birth (Brian) | R-65 `moh_birth_fixes_at_first_transaction_and_never_changes` | the R-64 wallet, a confirmed transaction at block 310,400 and tip 310,500: the next completed scan sets the birth to 310,256 with `fixed` true; a later completed scan at tip 320,000 leaves it; with that transaction reorged out of the fake chain the birth is unchanged (E35); a wallet whose code 1 read 301,234 and whose first scan finds a transaction at 301,500: birth 301,356, fixed; a floor rescan that finds a payment at 305,000 below a rolled birth of 309,856: birth 304,856, fixed (E36) |
| A created wallet and a code 1 birth roll too (Brian: every wallet) | R-66 `moh_created_and_code1_births_roll_forward` | a created fixture wallet (A8 birth 301,234, `fixed` false): its record, K1's string before any scan read `wallet birth: signet 301234 <date> <name>`; after a completed catch-up at tip 311,000 with no transaction the birth is 310,856 and K1 prints it, and a restore from the string printed at the sitting still reads (R-51's start S = min(h, H(d)) − 144, earlier than the new birth's); a created wallet that receives a transaction at block 311,100 fixes at 310,956; a birth read from code 1 at R3 rolls the same way after Watch's first scan with no transaction, and fixes at F − 144 with one |
| B1 to B14 order | M-1 `moh_sitting_owner_heir_screen_order` | the screens of 3.2 in order (B1, B3, B2, B4, ...), nothing from "Not shown"; the T1 walk answers B3 before B2 |
| B3 Enter | M-2 `moh_b3_enter_confirms_approved_tip` | no HEIGHT_ASK; confirmed tip equals the approval's |
| B3 e, B3d | M-3 `moh_b3_edit_asks_and_doubts` | HEIGHT_ASK, DATE_ASK, B3d's line on a low height |
| B3w | M-4 `moh_b3w_stale_and_soon_lines` | B3w's three lines (stale, height, time); `KEEP APPROVED LOCKS` goes on; `stop` exits 130 with nothing delivered |
| B5 (A4, W-11) | M-5 `moh_b5_no_dice_complete_screen` | the next screen follows the last roll; B5's line begins "Hand-checkable dice:" |
| D4 | M-6 `moh_no_passphrase_question` | every switch off: no "Use a BIP39 passphrase" and no B5p on the route |
| B7, B7h | M-7 `moh_b7_one_form_question` | one question whose Enter shows every backup as a page; `hand` asks B7h once, and so do the second form's Enter and `both` |
| B9 (A3) | M-8 `moh_b9_readback_without_written_correctly` | no "correctly?" line; a match needs no Enter and goes to B9c |
| B9m | M-9 `moh_b9m_menu_line` | the cut line, with and without `f` |
| B10 | M-10 `moh_b10_compactseedqr_and_fingerprint` | QR drawn; fingerprint equals seed B's |
| B10 `d` | M-11 `moh_b10_d_line` | the `d` line, then the QR again |
| B11 | M-12 `moh_b11_heir_qr_enter_skips` | Enter records `on device` and goes on; `l` records `load later`; B11's two instruction variants |
| E5 | M-13 `moh_drawn_owner_seed_gets_backup_then_qr` | seed B's B8, B9, then B10; seed B's QR is never shown between root 1's B9 and seed B's B8 |
| B-STOP | M-14 `moh_stop_question_text` | the cut line; `stop` exits 130 |
| B13, B14 | M-15 `moh_deliver_one_screen_and_end_line` | one deliver screen; the result check line |
| D11 all presets | M-16 `moh_tipcheck_prefilled_for_any_lock` | a non-owner-heir lock policy shows B3 too |
| 3.2 order, steel and both | M-17 `moh_steel_and_both_order` | steel: B10 after root 1's steel read-back and its B9c, B11 after seed C's; both: B10 and B11 after the paper checks, every steel copy after B11 and before B12; Drawn seed B: its QR only after its own check; load later (`l`) with steel: seed B's steel steps at once, no page and no paper copy, then B11 (line mode too); with both: seed B's paper copy now and its steel copy in the steel series after B11, order root 1, seed B, seed C |
| B14 | M-18 `moh_b14_no_stop_after_delivery` | B14 never shows B-STOP; Enter wipes and exits 0 |
| B5p | M-19 `moh_passphrase_switch_on_grown_seed_asked` | switch on for grown seed B: one hidden entry after root 1's last roll, before B6; key B's fingerprint is the one with the passphrase; root 1 is never asked |
| B10, B11, W2 with a passphrase | M-20 `moh_b10_b11_passphrase_lines` | switch on: B10's passphrase line, B11's new passphrase line (ending "Otherwise press l.") and the `d` line; R-25 checks W2's two lines with <L> filled |
| B2 | M-21 `moh_b2_backup_list` | one line per secret backup in backup order; a Drawn seed B adds its line; no root 1 line when both seeds are Drawn |
| B7 cannot print | M-22 `moh_b7_cannot_print_form` | line mode or no RAM folder: the by-hand form of the question |
| B8 | M-23 `moh_b8_page_and_hand_lines` | the page form's two instruction lines (printer found or not), the photo Shows line, the hand lines for the words and for the ms1 string; no "Open ... offline viewer" line; no file in the RAM folder after B8 (the folder's listing is empty) |
| B12 | M-24 `moh_b12_line` | the new B12 line and its Shows line; Enter = no; `sheet` shows the on-screen sheet, no viewer line, no RAM file |
| B10 footer | M-25 `moh_b10_footer_w_toggles` | the footer text ("w: show the words. d: the device shows another fingerprint. l: load later."); `w` shows the words, `w` again the QR, Enter goes on from either |
| Keys | M-26 `moh_esc_keeps_step_list` | Esc on B2 to B13 opens today's step list, never B-STOP; Ctrl-Q opens ST-Q-01 |
| B-STOP `?` | M-27 `moh_stop_questions_warn_exposed_seed` | after B10 or B11 has shown a QR, B-STOP's `?` and ST-Q-01 carry the "wipe that device" sentence; before, they do not |
| D11 review line | M-28 `moh_review_line_shows_dates_not_unix` | the approval review line shows `<date>` for the median block time and the wallet clock; no 10-digit number on any screen of the route |
| B8 page whole (W-16) | M-29 `moh_b8_page_whole_on_one_screen` | at the pinned minimum size the frame holds the title, the ms1 QR (decoded back to the ms1 string), the 24 words and the ms1 string; one column or row fewer shows only the resize line |
| B8 print (W-17) | M-30 `moh_b8_print_pipes_pdf_and_purges` | with a fake `lpstat`, `lp` and `cancel` on a seam, `p` writes a PDF to `lp`'s stdin, `lp`'s argv holds no word and no ms1 string, B9's match runs `cancel -x <id>`, and a failed purge shows B13's line; with no default destination, no `p` in the footer |
| B8 Words QR (W-15) | M-31 `moh_b8_words_qr_only_when_on` | off: one QR on the page and B9's line without "not the words QR"; on: two QRs, the CompactSeedQR decodes to the seed's entropy, B9's on-line and B11's on-`?` text |
| B7h, B9 hand (W-14) | M-32 `moh_b7h_hand_form_and_b9_checks_it` | Enter = words: B8 shows the words only, B9 refuses an ms1 entry with its line and accepts the words; `ms1`: the reverse; the other form is neither a match nor a mismatch |
| B10 `l` (W-20) | M-33 `moh_b10_load_later_makes_seed_b_backup` | grown: `l` gives seed B's B8 with its Shows line, B9, B9c, then seed C's B8; the receipt holds the `seed` item and `device` `later`; Drawn: `l` makes no second backup and records `device` `later` |
| B9c (W-19) | M-34 `moh_b9c_names_check_and_lists_status` | after root 1's match: the root line and the list with Root 1 `made · backed up · checked`; after seed C's: the seed line; B13 shows the list; B11's `l` gives `load later` |
| B8 titles (RW-10) | M-35 `b8_titles_by_destination_and_steel_short_forms` | B8's page title for root 1 is "ROOT 1: OFFLINE COMPUTER ONLY" and for seed C "SEED C: SIGNING DEVICE ONLY"; a steel backup of each writes its payload with "ROOT 1: OFFLINE PC" and "SEED C: DEVICE"; `payload::write` returns Ok; `blob` accepts both; a root numbered 10 writes "ROOT: OFFLINE PC" and returns Ok; RED today: `payload::write` with "ROOT 1: OFFLINE COMPUTER ONLY" returns ST-FILE-09 |
| Root prompt (RW-13a) | M-36 `child_root_prompt_ends_at_complete_root` | on a terminal the read stops at a complete root, so the next line is the passphrase: one ms1 line; an ms1 split over two lines (the architect's unit test, kept) |
| Root prompt, pipe (RW-13a) | M-37 `child_root_prompt_pipe_keeps_empty_line_end` | fi3's `fi_mr_child_root_over_two_lines_then_empty_line` and `fi_mr_child_root_form_words_and_ms1_accepted` stay green unchanged |
| Root page (RW-13b) | M-38 `b8_root_page_has_no_compact_seedqr` | with `words_qr` true, root 1's B8 page has only the ms1 QR and seed C's has both |
| Load page (RW-14) | M-39 `sitting_child_shows_load_page_per_letter` | under the pty harness (`mr314-pty-sitting-test-time` pattern): `--letters B` shows one page with the title, a QR, and words 1-24 numbered; Enter clears the screen and the exit code is 0; `--letters B,C` shows two pages in order; piped stdout keeps today's lines |
| B9m `f` on steel (steel copy made on paper) | M-40 `moh_steel_to_paper_makes_b8_b9_b9c` | B7 `steel`, SI-SF `f` where a page can be drawn: root 1's page, its check and "Checked: root 1's backup page matches."; no page: B7h once, then "Write root 1's ms1 string on paper, then press Enter." and both B9c lines read "paper copy"; B9m `f` on a steel read-back: the page and its B9c; never "written correctly"; B7's form stays steel |
| W-UNIX-1 (rewalk 1) | R-67 `moh_w_unix_1_approve_route_shows_no_unix_time` | on every approve route (node, typed, retained) no holder-visible text has a run of 9 or more digits; the non-preset route shows A6's height and date fields |
| W-UNIX-1 sweep (rewalk 1) | R-68 `moh_w_unix_1_sweep_texts_show_dates` | the refusal for a bad chain reference, the unsynced-node warning and the first-address-too-close line name a date, never a Unix number |
| W-LAYOUT-1 (rewalk 1) | R-69 `moh_w_layout_1_modal_buttons_inside_the_box` and `..._typed_misfit` | at 1280x720 the "Before your sitting" modal's buttons all lie inside its box |
| W-FIT-1 (rewalk 1) | R-70 `moh_w_fit_1_window_prefers_a_1280x720_monitor` and `moh_w_fit_1_pages_fit_1280x720_<page>` (start, step1, step4, a8, a10_and_a9, wallet, receive) | the window opens at 1240x640, and at 1280x720 every visible button of those pages lies inside the window |
| W-A8-1 (rewalk 1) | R-71 `moh_w_a8_1_result_check_shown_on_every_import` | an imported result shows its 16-hex result check and "The result check matches", also when it came from this machine |
| W-A9-1 (rewalk 1) | R-72 `moh_w_a9_1_kits_open_first_with_one_instruction` | after A8 the Kits page is showing; its first line names one next action; step 6's likewise |
| W-DASH-1 (rewalk 1) | R-73 `moh_w_dash_1_owner_heir_dashboard_has_no_map_register_guided` | the owner-heir dashboard has none of the three buttons; another preset's dashboard still has them |
| W-RCV-1 (rewalk 1) | R-74 `moh_w_rcv_1_receive_off_says_what_to_do` | the line beside the disabled Receive and its tooltip read the W-RCV-1 text, and a Kits button opens the Kits page (kits_open), on a wallet this window's Create just made |
| W-RCV-1 fold (rewalk 1) | R-75 `moh_w_dash_1_held_owner_heir_wallet_is_owner_heir`, R-76 `moh_w_dash_1_finished_owner_heir_create_opens_a_one_view_dashboard` | a held owner-heir wallet is an owner-heir wallet, and the dashboard an owner-heir Create finished to Watching opens has one view (review walkfix1 s1 I1, s2 I1) |
| W-RCV-1 fold (rewalk 1) | R-77 `moh_w_rcv_1_saved_wallet_names_the_path_and_has_no_kits_button`, R-78 `moh_w_rcv_1_saved_work_path_reaches_kits`, R-79 `moh_w_rcv_1_busy_gate_is_neutral_and_offers_no_kits` | a wallet opened from its saved file shows the saved-work line and no Kits button; the way that line names reaches the Kits page; the busy gate fails closed with the neutral line (s1 I2, M2) |
| W-RCV-1 fold (rewalk 1) | R-82 `moh_w_rcv_1_create_session_gate_names_kits` | the Create session's gate for the card it holds answers the line that names Kits while no kit page is made and checked (review walkfix1 s2 M2) |
| W-RCV-1 fold (rewalk 1) | R-80 `moh_w_rcv_1_tooltip_shows_when_the_pointer_is_on_the_disabled_receive`, R-81 `moh_w_rcv_1_enabled_receive_still_takes_a_pointer_click` | the pointer on the disabled Receive shows the tip (dashboard header and wallet page); an enabled Receive still takes a click (s1 I3) |
| W-RAND-1 (rewalk 1) | M-41 `moh_w_rand_1_b4_shows_numbered_menu` | B4 shows the instruction and the 1-4 list; Enter is 1; `?` shows the option texts |
| W-AFTERDICE-1 (rewalk 1) | M-42 `moh_w_afterdice_1_seed_rows_done_and_b6_says_what_happened` | every grown seed row is marked done (B too); B6's first line says what happened |
| W-B6-1 (rewalk 1) | M-43 `moh_w_b6_1_one_enter_and_detail_behind_question_mark` | B6 shows the made-and-checked line and one Enter; the detail is behind `?`; a failed check keeps today's texts |
| W-B8-1 (rewalk 1) | M-44 `moh_w_b8_1_page_says_one_backup_is_enough` | B8's page has the one-backup-is-enough line and still fits one page |
| W-B8-2 (rewalk 1) | M-45 `moh_w_b8_2_key_toggles_qr_between_ms1_and_compactseedqr` | the key switches the QR on root 1's page and a seed's page; the default is ms1 |
| W-B8-2 check (rewalk 1) | M-46 `moh_w_b8_2_check_accepts_the_shown_form` | B9's scan check accepts the CompactSeedQR when that form was shown and refuses another seed's |
| W-B8-3 (rewalk 1) | M-47 `moh_w_b8_3_footer_lists_every_key` | the footer lists Enter, `?`, the toggle key, `p` only with a printer, and `r` |
| W-B8-4 (rewalk 1) | M-48 `moh_w_b8_4_r_key_plain_words` | the `r` entry reads in plain words |
| W-SEEDC-1 (rewalk 1) | M-49 `moh_w_seedc_1_page_says_why_own_backup` | seed C's page says it has its own backup because <heir> does not hold root 1 |
| W-SEEDC-2 (rewalk 1) | M-50 `moh_w_seedc_2_asks_if_device_is_here` | before seed C's B8 the question is asked; yes and no give their page lines; no records `load later` without asking again at B11 |
| W-B11-1 (rewalk 1) | M-51 `moh_w_b11_1_mirrors_b10` | B11 asks to check the fingerprint before Enter, with the passphrase variant |
| W-B13-1 (rewalk 1) | M-52 `moh_w_b13_1_says_desktop_shows_mr1` | B13 shows the line that the desktop shows the wallet card (MR1) and key plates |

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
  kit"): an owner-heir kit is its seed backup plus the wallet restore page printed from A10. Brian: "kits can be prepared
  later in the gui".
- **E-MOH-6** (rw:design/SPEC_w14s2_s5_seeds.md:103-106@9397132f, W2-P-02): shown behind A4's More. Brian: "Yes. Pictures
  can be helpful too." (D7's ruling, with the word budget).
- **E-MOH-7** (co:coordinator/design/SPEC_backup_workflow_v0_1.md:292-356@a2c8994be, SI-7a to SI-BAG): replaced for
  an owner-heir approval by 3.2 and K3. Brian: "All secrets done at the same time".

- **E-MOH-8** (rw:design/SPEC_gui_save_load_v0.md:162@9397132f, SL-3 "The name": "there is no default name"): the first
  save of an owner-heir Create (A5) starts with a name, `<owner> and <heir>.refugium`. Brian: "Saving should work without
  user typing in a password but field should be present" (W-5); the name default is the architect's (point 10).
- **E-MOH-9** (rw:design/SPEC_gui_save_load_v0.md:456-465@9397132f, SL-13, and its SL-E26 "an empty Password is weak, so
  the warning shows from the dialog's opening"): while "Password" is empty the dialog shows T51 "No password: anyone with
  a copy of this file can read it and see this wallet's coins. It holds no seed." in place of T26 or T27, on every
  network; Save stays enabled with both fields empty; two fields that differ still give T5. SL-5 is unchanged: an empty
  Password opens a no-password file (rw:design/SPEC_gui_save_load_v0.md:260@9397132f). The file is the v0 file with the
  empty password (SL-4, :205): no plaintext variant, because SL-2 makes every byte ciphertext or random.
- **E-MOH-10** (rw:design/SPEC_gui_save_load_v0.md:70-71@9397132f, SL-2's record list): the list gains
  `KIND_BACKUP_STATUS = 0x0011` (A10) and `KIND_WALLET_STATE = 0x0012` (A10, RW-21); no format version change.

- **E-MOH-11** (rw:crates/refugium-view/src/create/walk.rs:788-791@9397132f, the Reg text; rw:crates/refugium-view/src/create/texts.rs:1046@9397132f,
  REGISTER_INTRO; rw:design/SPEC_create_6_9.md:378@9397132f, T-CE-17), for every route: the Reg text loses its last sentence, " Register it
  with the Coldcard's Skip Checks setting off."; REGISTER_INTRO becomes "Register this Refugium's first deposit wallet on each signer, so
  that each signer checks its own key before any deposit."; T-CE-17 follows. Brian: "Is the more button useful? I fail to see how"
  (RW-18), then "Agreed" (documentation only). Facts (the architect, checked against Coldcard's own pages): the setting is off at every
  power-on (docs: "not preserved between power cycles"; firmware: `disable_checks = False`, "one power-cycle only"); its place is Settings >
  Multisig Wallets > Skip Checks?; the miniscript firmware (edge 158c8a77) never reads it, so it cannot matter for an owner-heir
  registration. The sentence moves to the toolkit manual (`docs/manual/src/30-workflows/37-wallet-export.md`, under "Coldcard multisig
  text (worked example)"): "On a Coldcard, leave Skip Checks off (Settings > Multisig Wallets > Skip Checks?). It is off at every power-on.
  When it is on, the Coldcard skips some of its checks of a multisig wallet."

To mr specs: mr branch `spec/minimal-owner-heir`, `design/SPEC_mr_sitting.md` §20 E-SIT-73 to E-SIT-85, with a
pointer note at the top of `SPEC_offline_sitting_finalization.md`, `SPEC_w1t_mr_sitting_tui.md` and
`SPEC_sitting_kit_day.md`.

## 13. What the gate does not cover

`scripts/spec-gate-minimal-owner-heir.sh` checks: every cite resolves (the file exists at the sha, or on disk for
`@WT`, and has the cited last line); every `> Instruction:` line has at most 20 words after its fills are replaced by
their longest values (its table); no `> Instruction:`, `> Shows:` or `> Printed:` line holds a 10-digit number; every
path of section 9 resolves; every TRACE row id and name of section 11 is unique and the ids run 1 to n; every `> Shows:` or `> Printed:` line that
says "passphrase guesses" also says "Use a long passphrase"; no draft-status mark of the first
draft is left (the script's check 6 names them); none of the phrases the journey walk retired (the old "printed" kit statuses and the
old viewer line; the script's check 9 lists them) is left; none of the names, titles and clauses the restore walk retired (the old
page name, the old root title, "None of these", the Skip Checks clause outside section 12; check 10 lists them) is left; the restore
walk's rows R-43 to R-61 and M-35 to M-39 are present under the architect's exact names (check 11). It does not check: that a cited line says what the spec says of it; screen texts that are not
`>` lines (button labels, More texts); the TRACE row names against any test; the pictures; the order of 3.2 against
the code; the mr errata (the mr branch's own text).
