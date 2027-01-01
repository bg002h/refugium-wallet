# SPEC W2: mr-gui's side of the sitting (plan, spawn, hand-back, mint)

**Erratum, 2027-01-01.** W2-5 permits one key block per seed, including several for one person and role. W2-7 pairs each brought seed with its full ordered list of seats. The number appears only in the displayed title. See the coordinator’s `design/SPEC_several_keys_per_person_v0_1.md`.

Status: spec draft 1, 2026-11-17. Author: Claude Opus 5.5 (claude-opus-5-5). Branch
`spec/w2-mr-gui-sitting`, base rw origin/main b4cd8744; mr read at origin/master 5c4f5966.
Normative for the W2 build. Machine gate: `scripts/spec-gate-w2.sh` (what it checks and does
not check: its header and §W2-22).

**Sources and how they are cited.** Durable cites are `FILE@COMMIT:Lnnnn[-mmmm]`; a cite
prefixed `mr:` is in the mnemonic-refugium repository at 5c4f5966, every other cite is in
this repository at b4cd8744. "Note" = mr:`design/DESIGN_refugium_os.md` (frozen; its §2
decisions bind). "W1" = mr:`design/SPEC_mr_sitting.md` (merged; I1, I2, I8, I9 and the
ST-… texts are W1's, consumed here, never restated differently). "UI" =
`design/SPEC_ui_refugium_wallet.md`; "S4", "S5", "S6" = `design/SPEC_w14s2_s4_create.md`,
`design/SPEC_w14s2_s5_seeds.md`, `design/SPEC_w14s2_s6_kits.md`; "S4R" =
`design/SPEC_w14s4_root.md` (the Sitting build). "AW n" = item n of
mr:`design/agent-reports/architect-refugium-os-freeze-walk.md`. Rulings "B<n>", "M<n>" and
walk rows "W-walk-<n>" are the coordinator's `status/brainstorm-seed-utility.md` (B1-B52,
M1-M17, W-walk-1..22). Quoted shipped texts are rows Q1… of §W2-18; code symbols rows K1…
of §W2-19; the I1/I2/I8/I9 keys and `mr create` flags this spec uses are rows F1… of
§W2-20; printed texts are ids `W2-…` of §W2-17 (W1's own texts keep their `ST-…` ids);
TRACE rows are `w2_…` names of §W2-21.

Where this spec and the note differ, this spec carries a later ruling or walk row, named at
the place. Points this spec could not decide were STOP-1 … STOP-12 (§W2-24); Brian ruled every one
on 2026-11-17 and none is open; the spec is written to those rulings.

---

## W2-0 Scope

W2 builds, in this order (§W2-23 build order):

- **Phase D (deletion).** The Sitting build of W-14 stage 4 goes: `crates/mr-gui/src/sitting/`,
  the `sitting` cargo feature, its window, tests, CI steps and check script (B5; §W2-14).
- **Phase A (cold keys).** Create's Build my own entry, step 4 "Seeds and keys", becomes the
  sitting's planning page: each seed's way of being made, the root, the plate count; it
  writes I1, starts `mr-sitting sit` (I6), reads I2 back, fills every seat's key from it,
  and step 5's Mint composes `api::create` with the keys, the seat map, the roles and
  `root_record` (§W2-1 … §W2-9). The `verified no` warnings, the verify code, the holder's
  word and the "Check this plate" action (M6, B43 P9, W-walk-16, W-walk-20; §W2-10), and the
  root label plate offer (B39, W-walk-18; §W2-11).
- **Phase B (phone wallet).** The planning page's phone wallet question (W-walk-3, W-walk-4),
  I1's `hot` block, the hot record route to `create`, the closing check files I8/I9 (B44,
  AW 16), the card without a phone wallet when the sitting makes none (B44, ST-HOT-03,
  STOP-9) and the after-mint choice of W-walk-22 (§W2-12, §W2-13).

Not in W2: the `mr-sitting` binary and the `mr_codec::sitting` plan, closing and verify-code
code (W1 build items 1, 4-11; W2 needs them, §W2-23 item 1); the stick image (W3); the
SeedHammer job (W6); mr-gui's hot wallet itself (UI §4.6.4's hot-seed field and spending,
STOP-4); the dashboard plane grid and its fixture texts.

**Dependency.** rw pins mr-codec at 3815bb4e (K1). W2's build moves the pin to the first mr
master that holds `mr_codec::sitting::plan`, `::closing` and `::verify_code` (W1 build item
1, mr:design/SPEC_mr_sitting.md@5c4f5966:L1651-1652), never to a branch; phase D needs no
pin move. `CreateRequest::root_record` exists at mr 5c4f5966 (K20).

## W2-1 Step 4's page, in order (replaces S5-1's parts 3 and 4)

Step 4 keeps its title "Seeds and keys" and its rail place. Its page shows, in order, each a
section with a heading (field label role):

1. **"Letters and key order"**: S5-2's explanation, unchanged but for its closing paragraph,
   which reads W2-P-02 (grown seeds are offered now; Q1 is the shipped text it replaces).
2. **"Your seeds"**: one block per seed (§W2-2).
3. **"The root"**: shown when at least one seed is grown (§W2-3).
4. **"Phone wallet"** (phase B; §W2-12).
5. **"Plates"**: the plate count (§W2-4).
6. **"The sitting"**: export and start, the command, reading the hand-back, its result
   (§W2-5 … §W2-7).
7. **"Each seat's key"**: the signer line only when a record seed exists (S5-7); the seat
   blocks stay (S4-7 item 2), a sitting seed's key taken from the hand-back (§W2-8).

S5-6's "Make each seed" section (Q2's heading; its lead, the program line K4 and its
subsections K5) and S5-7's per-seat record command, lead and remedy are shown only for record
seeds and their seats; when shown, the section comes right after "Your seeds" (as row
`w2_page_all_records` shows it); with no record seed the section is not shown. The text under step 4's
title reads W2-P-01 in place of Q3. "The root", "Phone wallet", "Plates" and "The sitting" are
not shown when no seed is a sitting seed (today's step 4's sections; W2-P-01 and W2-P-02 stay).

## W2-2 Each seed's block

Seeds, their order and their titles are S5-3's (one per role, K6; the emergency key as
today). Each block holds, in order:

1. The title, as today.
2. **"How it is made"**, four radio choices (the order is fixed):
   - W2-S-01 "Drawn in the sitting" (`make draws`);
   - W2-S-02 "Grown from root 1" (`make grown root 1`);
   - W2-S-03 "Brought: its holder types an existing seed in the sitting" (`make existing`);
   - W2-S-00 "Made elsewhere: its holder brings its key record" (no sitting: the shipped
     S5-6 commands and S5-7 key field, for this seed only; STOP-1).
   **Defaults** (STOP-3): the Creator's seed, the emergency key and an Heir seed start on
   "Grown from root 1"; a Co-signer seed starts on "Drawn in the sitting" (W-walk-7: "drawn
   is the default for a cosigner's seed"). A seed keeps its choice while it lasts (S5-3's
   Identity). A seed made in the sitting (the first three choices) is a **sitting seed**; the
   fourth is a **record seed**.
3. **The Co-signer warning** (W-walk-7): when a Co-signer seed is on "Grown from root 1", the
   line W2-S-04 (warning role) under the radios. Mint is not blocked; the request then sets
   `accept_grown_cosigner` (§W2-9).
4. **"Letter"**, the pills and the help (S5-4), except:
   - a grown seed's pill A is disabled, its reason W2-S-05 (W1 ST-PLAN-27: a grown key's
     letter is B-P);
   - a brought seed shows no pills; in their place the line W2-S-06 and the letter question (below). The model
     keeps a letter for it: the holder's answer or, while the answer is W2-S-09, a provisional letter (the first
     free one, S5-4's default rule). That letter is used only by step 3's path line call, the seat map before the
     hand-back is read and S5-4's refusal (another seed's pill for it is disabled); it is never written to
     I1 (§W2-5) and is replaced by the read letter (§W2-7).
   - **The letter question** (Brian 2026-11-18: mr-gui asks a brought seed's letter, never a word): the field
     label W2-S-08, then 17 radios in this order: W2-S-09, then W2-S-10 for A to P (the 128-word blocks of the
     BIP-39 English list, in order: a seed's letter is the top 4 bits of its entropy, the block of its first
     word, as W1's ST-BR-06 reads it), then the hint W2-S-11. W2-S-09 is the answer of every seed that becomes
     brought. Answering a letter <L>:
     - a drawn or grown seed, or a brought seed whose answer is W2-S-09, that holds <L> takes a new letter by
       the Defaults rule below, after the brought seed has left its own letter (a grown seed that takes A this way
       becomes "Drawn in the sitting"); a drawn or grown seed so moved shows W2-S-14 (hint) under its pills until
       the next change of a letter, an answer or a way of making a seed;
     - a seed made elsewhere (W2-S-00) that holds <L> disables radio <L> with the description W2-S-16, and a
       brought seed whose answer is <L> disables it with W2-S-15: neither can be moved by mr-gui.
     So when every brought seed's answer is true, no two sitting seeds share a letter and W1's ST-BR-07 cannot
     occur. A false answer is caught in the sitting: ST-BR-07 when the read letter is a plan key's or an earlier
     brought seed's (the session ends before any draw; the holder answers that letter here and exports again),
     otherwise the read letter replaces the answer (§W2-7; W2-HB-07 when it is a record seed's). While the
     answer is W2-S-09, W2-S-12 (warning) names the letters a clash would hit and W2-S-13 (warning) the record
     seeds', each only when its list is not empty. The answer lasts while the seed stays brought (a seed that
     leaves W2-S-03 and comes back has W2-S-09 again, its letter kept). It is not in I1: an answer that moves no
     seed keeps the plan's bytes and the hand-back (§W2-9). While W2-S-07 shows (§W2-7) the question is hidden.
   - **Defaults** start at B: a seed with no letter starts on the first letter from B that no
     other seed has (S5-4's rule, with "from A" read "from B": S5-4 put "ordinary seeds skip
     A" in the stage with roots, Q4, and roots come now). A drawn seed may still pick A; the
     sitting then prints ST-PLAN-W1 (W1's warning). When B to P are all taken (a 16th seed), the seed takes A; a grown seed that takes A this way starts on "Drawn in the sitting" (Brian 2026-11-18, whole-diff s1 A-3).
5. S5-5 item 3, "Show letter <L>'s 128 words", unchanged, for a drawn, grown or record seed;
   none for a brought seed.

## W2-3 The root

Shown iff at least one seed is "Grown from root 1". There is at most one root, root 1, and it
is the Creator's (STOP-2). The section shows:

- W2-R-01: the root's line, with the letters its grown seeds take;
- W2-R-02: what the root plate is, once.

In I1 the root block is `root 1`, `letters` = the grown seeds' letters ascending, comma
separated (so every mask letter is some grown key's and every grown key's letter is in the
mask: W1 §4.3 item 2, T11m's rule), `person` = the Creator's I1 name (§W2-5), `role creator`.
A seed that leaves "Grown from root 1" leaves the mask; when none is left the section and the
`root` block go.

## W2-4 Plates (W-walk-19)

One line, W2-PC-01, recomputed on every change: the seed plates the sitting engraves, exactly
(W1 §11.1): one per root; one per drawn seed; one per grown seed whose I1 `role` is not
`creator` (the Creator's seed and the emergency key, when grown, are covered by the root plate:
W1 §11.1, ST-PL-13); one per brought seed
"if its holder wants one" (W1 ST-PL-12 asks in the session; counted as "up to"); the phone
wallet seed's plate when phase B's plate tick is on. Then W2-PC-02 for the public plates and
the optional label plate (STOP-6: the public count is known only after Mint; step 6 shows it
as today's "Plates to engrave: <total>", S6-1 item 2).

## W2-5 The plan file (I1)

mr-gui writes I1 exactly in W1's grammar (mr:design/SPEC_mr_sitting.md@5c4f5966:L224-249)
with `mr_codec::sitting::plan::write` (W1 build item 1), never by hand, so it parses what
`mr-sitting` parses. Its values:

| I1 line | Value |
|---|---|
| `network` | `signet` (Create is signet only, K7) |
| `plan-id` | the first 8 lowercase hex digits of SHA-256 of the plan's bytes written with `plan-id 00000000`, followed by the export time in unix seconds as decimal ASCII (the clock of K8; tests fix it) |
| `root 1` block | §W2-3 |
| `key` blocks | one per sitting seed (record seeds are not in I1) in S5-3's order: `key <L>` (drawn, grown) or `key ?` (brought); `person` and `role` per the table below; `make` per §W2-2; one `seat @<j> <path>` per seat the seed fills, ascending `j` |
| `hot` block | phase B only (§W2-12) |

**Person and role** (STOP-5): `person` is the person's create role token, the token of S4-8's
`role` values (K9: `creator`, `cosigner1`, `heir2`, …), never the step-2 name, which stays
in the encrypted file (Q5). The emergency key's `person` is `<token>-emergency` (so that
"one key per (person, role)", W1 ST-PLAN-19, Q6, holds for the Creator's two seeds). A
grown emergency key is asked its own passphrase in the sitting, like the Creator's own grown key (W1 change,
§W2-23 item 16; §W2-25 E-W2-9). `role`
is `creator` for the Creator's seed and the emergency key, `cosigner` for a Co-signer seed,
`heir` for an Heir seed. An Executor holds no seed and is not in I1.

**Seat paths** come from mr's path line (K10): the result of step 3's path line call for steps 1
and 2 as they are or, when there is none (the node is not Synced, or step 3's call since they last changed has not come back),
the same call with mr's signet anchor in place of the tip (K28: height 0, time 1598918400),
made by mr-gui for Export and for §W2-9 "Current", kept apart from step 3's result and shown
nowhere (step 3's path line still waits for a Synced node). A seat's path does not depend on the
tip (mr:crates/mr-codec/src/card.rs@5c4f5966:L253-282); before the path line, `mr create` uses
the tip only in its tip check (mr:crates/mr-codec/src/app/create.rs@5c4f5966:L2080-2082), which
the anchor passes, and makes the line at `seat_keys` (mr:crates/mr-codec/src/app/create.rs@5c4f5966:L2176),
before every other use of the tip. Seat `@j`'s path is `seats::seat_path(line, j)` (K11) with every `'`
replaced by `h` (W1's `<path>` form, mr:design/SPEC_mr_sitting.md@5c4f5966:L256-257). mr-gui
never computes a seat path itself (note §2.11: one source of seat logic).

**Export refusals** (the Export button stays enabled; pressing it shows the first that
applies, in this order, and writes nothing):

1. mr gives no seat paths (a code 1 or 2 result, `PathLine::Other`, K10): W2-X-01, followed by
   that result's lead lines (`Shown::lead`: mr's failure lines, or S4's usage-error text); with step 3's gate off (S4-9: no call is made), the gate's reason in their place;
2. a seed with no letter, impossible by S5-4's defaults, or a person with no role, impossible
   by S4-3's gate (W-walk-6: "a key with no role is refused at export, naming the key"):
   W2-X-02 naming the seed;
3. the sitting folder cannot be written: W2-X-03.

With no folder chosen yet, Export checks refusals 1 and 2 first, then opens the folder picker;
cancelling it exports nothing. A plan with no seed cannot occur (step 3's gate needs a path, S4-6).

**Node not Synced** (plan STOP-P3, Brian 2026-11-18: warn and proceed). Export does not wait for
a Synced node. While the node is not Synced and no card is minted, "The sitting" shows W2-X-05
(warning role) under W2-SI-01, `<state>` the node's state name as step 3's wait line names it;
it asks nothing, and Export proceeds as with a Synced node.

## W2-6 Export and start the sitting (I6)

The section "The sitting" shows, before any export, W2-SI-01 and two buttons:

- **"Choose the sitting folder…"** (the OS folder picker; default: the last folder chosen,
  kept in the draft). The holder picks the USB drive the plan and hand-back move on (note
  I5) or any folder on a Linux machine that runs `mr-sitting` itself.
- **"Export the plan and start the sitting"** (primary).

Export writes `<folder>/refugium-plan-<plan-id>.txt` (create-new; an existing file of that
name: the next export time is taken, so the name differs) and keeps the plan's bytes, its
SHA-256 and the folder it was written to (`exported_to`) in the draft (§W2-15). Every path of
the exported plan is in that folder and named by its plan-id: the **plan path**
`<exported_to>/refugium-plan-<plan-id>.txt`, the **hand-back path**
`<exported_to>/refugium-handback-<plan-id>.txt` and, for a plan with a `hot` block, the
**closing-in path** `<exported_to>/refugium-closing-in-<plan-id>.txt` and the **closing-out path**
`<exported_to>/refugium-closing-out-<plan-id>.txt` (§W2-12). A folder chosen after an export is
used by the next export only. When the plan mr-gui would export now, written with the exported
plan's plan-id, equals the exported plan's bytes (§W2-9 "Current") and the folder chosen is
`exported_to`, Export writes nothing, keeps the plan-id, and only starts the sitting again: W1
refuses a second session while one runs (ST-START-02) and a sitting whose hand-back is already
written (ST-START-03), which "Read the hand-back" then reads. Then, by platform (M13:
mr-sitting is Linux only):

- **Linux, `x-terminal-emulator` and `mr-sitting` both found on the search path:** the search path is mr-gui's own
  `PATH` with every empty or relative entry removed (none left: neither program is found). mr-gui resolves each name
  on it once (the first executable regular file, as `execvp` finds it) and spawns, with no shell of its own, argv
  `<terminal path> -e /bin/sh -c 'p=$1 l=$2 x=$3 f=$4; shift 4; helper() { /usr/bin/env -i PATH="$p" TERM="$TERM" ${l:+"LANG=$l"} ${x:+"XDG_RUNTIME_DIR=$x"} mr-sitting "$@"; }; if [ "$1" = sit ] && [ "$f" != refugium-offline-sitting-3 ]; then printf "%s" "The selected mr-sitting did not confirm the required approval format. Check the copy beside Refugium Wallet and the first copy on PATH. Use the mr-sitting from this Refugium Wallet release and try again. "; s=64; else helper "$@"; s=$?; fi; [ "$s" -eq 0 ] && [ "$1" = sit ] || { printf "%s" "Press Enter to close this window."; read -r _; }; exit "$s"' sh <search path> <LANG> <XDG_RUNTIME_DIR> <format> sit --plan <plan path> --hand-back <hand-back path>`,
  followed, for every plan, by `--closing-in <closing-in path> --closing-out <closing-out path>`
  (W1T §T19.3 item 2: the pair is given for every plan, not only one with a `hot` block; the same holds for every
  `sit` command form below and in W2-SI-02, W2-SI-03, W2-SI-04 and W2-SI-05; `verify` takes neither, §W2-10), where `<LANG>` and `<XDG_RUNTIME_DIR>` are mr-gui's own values (an unset one is passed as the empty argument, and
  `mr-sitting` then gets no such key). The terminal's environment is emptied but for `PATH` (the search path),
  `HOME`, `LANG`, `XDG_RUNTIME_DIR`, `DISPLAY`, `WAYLAND_DISPLAY` and `XAUTHORITY` (each only when set in mr-gui's
  environment), and the terminal sets `TERM`. `mr-sitting` runs with exactly `PATH` (the search path), `TERM`, and
  `LANG` and `XDG_RUNTIME_DIR` when mr-gui has them (note §2.2, Q7, STOP-8). `HOME` and the window-system variables
  reach the terminal only, which needs them to open its window (libXau reads `$HOME/.Xauthority` when `XAUTHORITY`
  is unset). No `DBUS_SESSION_BUS_ADDRESS`, input-method or loader variable is passed. The values and paths reach
  the shell as positional arguments, never inside the script text and never from the terminal's own environment.
  A terminal that hands its window to an already running server gives the shell that server's environment, which
  mr-gui cannot empty. `env` finds `mr-sitting` on the search path mr-gui searched, so the program that runs is the
  one mr-gui found. `env` gets the name, not a path, because it reads any argument holding `=` before the command
  as an assignment. The shell does not `exec`. For `sit` only, mr-gui itself first runs the `mr-sitting` it found with the one argument `--sitting-format` (the
  environment `mr-sitting` gets, without `TERM`; stdin and stderr `/dev/null`), before it opens the terminal. It waits at most ten seconds
  for the end of that run and then kills it with everything it started; no outside program keeps the time. `<format>` is what a run
  that exits 0 printed (trailing LF characters ignored, a CR is not stripped), else the empty argument, as for `verify`. Unless it is
  exactly `refugium-offline-sitting-3`, the script does not run `sit`, prints W2-SI-09
  and then W2-SI-06, waits for Enter and exits 64 (FIX_daybreak_rw01_sitting_format). After `mr-sitting` exits, the window prints W2-SI-06,
  `Press Enter to close this window.`, and waits for Enter, unless the subcommand was `sit` and it exited 0. So a
  refusal, and `verify`'s result and code, stay readable. The shell exits with `mr-sitting`'s status.
  `x-terminal-emulator -e <command> <args>` is the Debian alternative's interface (Debian Policy §11.8.3: the
  arguments go "directly to `execvp`, bypassing the shell"; the stick is Debian live-build, note §1.5 W3). The rows
  stub the terminal; that the stick's terminal passes `-e`'s words to `execvp` is checked by W3's image (FOLLOWUPS
  `w2-real-terminal-e`, §W2-23 item 19). mr-gui then watches the terminal
  process for 2 seconds:
  - if it has ended by then with a non-zero status: W2-SI-03, with `<os error>` = `exit status <n>` (`killed by signal <n>`
    when killed), and the command of W2-SI-04;
  - otherwise: W2-SI-02, with the same command and the "Copy the command" button (STOP-8 Q-A), and mr-gui waits no
    longer (the session can take an hour).

  A spawn error shows W2-SI-03.
- **Linux, `mr-sitting` found and `x-terminal-emulator` not found:** W2-SI-04 with the command to run,
  `mr-sitting sit --plan '<plan path>' --hand-back '<hand-back path>'` (absolute paths, each in
  single quotes, a `'` inside written `'\''`; every plan adds
  `--closing-in '<closing-in path>' --closing-out '<closing-out path>'`), and a "Copy the command"
  button (public text only).
- **Linux, `mr-sitting` not found** (whether or not `x-terminal-emulator` is): W2-SI-08 and W2-SI-05's command (next
  item) alone, with its "Copy the command" button: the stick route. No W2-SI-04: a `mr-sitting` command run on
  this computer would fail as printed (command not found).
- **Not Linux:** W2-SI-05 (take the plan to the `mr-sitting-stick` or a Linux computer; bring
  the hand-back back) with the command `mr-sitting sit --plan ./refugium-plan-<plan-id>.txt
  --hand-back ./refugium-handback-<plan-id>.txt --closing-in ./refugium-closing-in-<plan-id>.txt
  --closing-out ./refugium-closing-out-<plan-id>.txt` (run in the folder; the `./` gives the hand-back a
  folder that exists, W1 ST-START-04, where a bare file name's folder is the empty path; every plan
  has the closing pair, W1T §T19.3 item 2) and the same copy button.

A later export after a change (§W2-9) writes a new plan with a new plan-id; the earlier
plan and hand-back files are left where they are (they are public, note I2).

## W2-7 Reading the hand-back (I2)
**Offline result comparison.** After checking the receipt, require a one-press
comparison of the result check unless that exact result has already been
matched in this session. Owner and Heir always requires this comparison on
first import, even after local delivery. For other routes only, waive it when
the file came from the return path and mr-sitting's local delivery mark for
this approval contains the digest of this exact result. On Unix the mark is
`$XDG_RUNTIME_DIR/refugium-result-<approval>.sha256`. The runtime directory
must be absolute, owned by this user and unwritable by group and others.
The mark must be a regular file owned by this user, at most 80 bytes.
On other platforms there is no local-delivery exception.


After an export, "The sitting" shows **"Read the hand-back"** (primary) and **"Read a
hand-back from another file…"** (file picker, for a hand-back the holder brought from
another machine). After the sitting starts, the GUI also watches the plan folder while Seeds and keys is open. Reopening an exported draft resumes the watch. A matching hand-back advances the wizard to Check and mint after the path check, provided all seats have public records and the phone wallet needs no decision. The holder chooses when to mint. For either import route mr-gui uses
`mr_codec::sitting::handback::parse` (K21), and checks, in this order, the first failure
showing its text and keeping nothing:

1. the file cannot be read: W2-HB-01 (a missing file at the default path names the sitting
   as not finished). Before any parse: a path that is not a regular file (a folder, a FIFO, a
   device) is W2-HB-01 with `<os error>` = `not a regular file`, checked before the file is
   opened; the read then takes at most 1,048,576 bytes, and a file longer than that is W2-HB-01
   with `<os error>` = `file is larger than 1,048,576 bytes`;
2. it does not parse: W2-HB-02 with W1's `FileError` line and reason (K22);
3. its `plan-id`, `plan-sha256` or `network` is not the exported plan's (note §2.12 last
   bullet, Q8; W1 §5): W2-HB-03 naming the first that differs, in that order;
4. it does not answer the plan (impossible from a `mr-sitting` that read this plan; a
   hand-edited file): W2-HB-04 naming the first of: a plan root with no `root` block or the
   reverse, different `letters`; a key count, order, `person`, `role` or letter that differs
   from the plan's key blocks (a brought key: any letter that no other key has); a key whose
   `record` seats or paths differ from the plan's `seat` lines; a `hot` block when the plan
   has none (phase B: §W2-12 for the reverse); a `hot` block whose parent is not the plan's (`hot <L>`: its
   letter is not L; `hot ?`: its letter is no hand-back key's whose plan block is `key ?` with the `hot-parent`
   line's person and role; its length may differ, W1 ST-HOT-02).

On success mr-gui keeps the hand-back's bytes in the draft (§W2-15), shows W2-HB-05, then:

- each brought seed's letter (the seed whose `person` and `role` the key block carries, while it is still brought) becomes the key's read letter
  and its answer (the pills and the letter question stay hidden; W2-S-06 then reads W2-S-07 with the letter). The read letter stays the key's, and every other seed's pill for it stays
  disabled with S5-4's reason, while the seed stays brought and its hand-back is kept, current or stale (§W2-9),
  until a hand-back with other bytes is read: a brought seed's letter is its entropy's, so a new sitting reads it
  again;
- a record seed whose letter equals a read letter loses its letter and its seats' typed
  records (the cleared-keys notice, S4-7 "Inherited texts"), and W2-HB-07 shows under W2-HB-05:
  `create` refuses two different seeds with one letter on a card, with or without `#<fingerprint>`
  (mr:crates/mr-codec/src/seating.rs@5c4f5966:L5752-5766), a brought seed's letter is its
  entropy's, and only the record seed can be made again. Its holder picks a free letter (S5-4),
  makes that seed again to fit it and types its new record. With no `hot` block the plan is
  unchanged and the hand-back stays current (record seeds are not in I1); with one, `hot-taken`
  changes, so the plan goes stale (§W2-9) and a new sitting is needed;
- a drawn or grown seed that holds a read letter (possible only after a change since the export, so the plan is
  stale) takes a new letter by §W2-2's Defaults rule and shows W2-S-14, as an answer moves it;
- each sitting seed's seat key field is filled from its key block's `record` line for that seat, the text
  after `@<j>=` (a `[fp/path]xpub` record, K12's field), and becomes read-only;
- `networked yes`: W2-HB-W1 (warning role) under W2-HB-05;
- every key or root block with `verified no`: its warning (§W2-10).

## W2-8 Each seat's key (S5-7, for sitting seeds)

The seat blocks of S4-7 item 2 stay (first line, Spends line, path). A sitting seed's seat:
its key field is read-only and shows the hand-back's record under W2-K-01, or before a
hand-back is read the hint W2-K-02 and no record command. A record seed's seat: today's key
field and record command (S5-7). The "other cards" tick and its rules stay (S4-7 item 3).

## W2-9 Mint and what invalidates the hand-back

**Mint's gate** (step 5): today's gate (every key field holds a record), where a sitting
seed's key fields hold a record iff a hand-back is read and is current (below). Its reason when
a sitting seed has no current hand-back: W2-M-01, before today's reasons.

**The request** (S4-8's, with these fields; every other field as S4-8 and S5-3 say):

| `CreateRequest` field | Value |
|---|---|
| `keys.keys` | one `@<j>=<record>` per seat, ascending `j`: a sitting seed's seat the hand-back's `record` line verbatim (the string `--keys-file` would carry, note §2.10), a record seed's seat today's typed record |
| `seat_map` | the letters per seat, the brought seeds' read letters included |
| `role` | S5-3's values with the read letters |
| `root_record` | when the hand-back has a `root` block: a file under the OS temporary directory holding the hand-back's bytes, written and removed as the shapes file is (K13); otherwise `None` |
| `root_first_card` | true iff `root_record` is set (the root was made in this sitting, so no card was made from it: AT23's attestation) |
| `accept_grown_cosigner` | true iff a Co-signer seed is grown (§W2-2 item 3, W-walk-7) |
| `hot_*`, `first_hot_child` | phase B, §W2-12 |

The temporary hand-back file holds public material only; a write failure ends Mint as S4-9's
shapes-file refusal does, with W2-M-02.

**Current.** The hand-back is current iff the plan mr-gui would export now, written with the
exported plan's `plan-id`, equals the exported plan's bytes. Any change that alters it (a
person, a role, a path that changes seats, a seed's way of being made, a drawn or grown seed's
letter, including one a brought seed's answer moves (§W2-2 item 4), phase B's choices) makes the plan and hand-back stale: the key fields empty, W2-HB-06
shows in "The sitting" and in the cleared-keys notice's place (S4-7 "Inherited texts"), and
Mint waits for a new export and hand-back. A change that keeps the plan's bytes (a name, a
lock value, an heir card mode) keeps the hand-back. A minted card is cleared by any change at
steps 1 to 4, as today. An export that writes a new plan file also clears a card whose Mint sent `hot_*` fields (§W2-12),
because its exchange reads the hand-back that export makes obsolete; a card with no phone wallet stays.

**Current while no path result exists** (plan STOP-P6, Brian 2026-11-18). "Current" reads the seat
paths from step 3's result for steps 1 and 2 as they are or, when there is none, from the anchor
call's (§W2-5 "Seat paths"). Any change at steps 1 to 3 that drops the path result drops both results, starts the anchor call,
and starts step 3's call too when the node is Synced. From the change, or from reading a hand-back with no path result and no call running (which starts the anchor call), until the first call for the
inputs as they are comes back (the window; it covers a node not Synced with the anchor call running,
and a Synced node with step 3's call and the anchor call both running), the hand-back counts as not
current but W2-HB-06 is not shown: the key fields are empty and Mint is disabled with S4's path wait
line as its reason. When that result arrives the verdict is recomputed at once: current gives the
key fields filled again and Mint enabled, stale gives W2-HB-06 and the key fields empty. A change
that keeps the plan's bytes therefore shows the window, then the kept hand-back.

First-word checks (erratum 2026-11-20, walk H-7): a seed the sitting makes (drawn, grown or brought) has no
first-word tick and Mint does not wait on one; only seeds made elsewhere keep theirs (SPEC_ui_refugium_wallet.md §8.3
"First-word checks", last paragraph).

## W2-10 Plates not checked in the sitting (M6, B43 P9, W-walk-16, W-walk-20, AW 2)

A block marked `verified no` (W1 §5: a skipped plate, ST-PL-10) gives one **warning** per
plate, not per key: a root's covers the root and its grown keys (W1 §5), a key's its key, the
phone wallet's `hot`. Shown at step 4 (under W2-HB-05), at step 5 (above Mint, not blocking:
M6, "mr-gui may mint with a `verified no` key"), at step 6, and in Receive (below). Text W2-V-01, with three actions. `<TITLE>` in W2-V-01 … W2-V-07 is the plate's engraved title (W1 §6, I3 `title`): root 1
`ROOT 1: OFFLINE COMPUTER ONLY`; key `<L>` `SEED <L>` (a brought key: its read letter); the phone wallet seed `HOT SEED <C>`,
where `<C>` is the child's own letter, I2's `hot` line's fourth field (W1T §T19.1), a
letter A-P, never the `hot` line's `<L>` (the parent's). `<the keys it covers>`: a root `root 1, key <L>, …` (its
grown keys, ascending); a key `key <L>`; the phone wallet seed `the phone wallet seed`. The actions:

1. **"Check this plate"**: spawns `mr-sitting verify --plan <plan path> --hand-back <hand-back
   path> --root 1 | --key <L> | --hot` (§W2-6's paths; before it spawns or shows a command, each
   of those two files that is absent is written with the draft's plan or hand-back bytes,
   create-new, so a hand-back read from another file is checked as read; a file there with other
   bytes, or a failed write: W2-X-04, nothing spawned) exactly as §W2-6 spawns `sit` (same argv form, same
   environment, same 2-second watch, same fallbacks with the command shown, each form with `verify` and the
   selector in place of `sit`), except that after
   the watch it shows W2-SI-07, with the same command and button, in place of W2-SI-02; W1
   §12, AW 2. `verify` never gets `--closing-in` or `--closing-out`, also for a plan with a `hot` block (W1
   §3.1: only `sit` takes them; clap refuses them, exit 64, the usage code since mr-codec 9131377b, UI [EXIT-1]).
2. **"Type the verify code"**: a field; the typed text, spaces removed and ASCII upper-cased,
   is accepted iff it equals `XXXX-XXXX` or `XXXXXXXX` for the code
   `mr_codec::sitting::verify_code(plan-sha256, block-id, fp-field)` (W1 §12.4,
   mr:design/SPEC_mr_sitting.md@5c4f5966:L665-668) of this block. Accepted: the plate's state
   becomes "checked (code)", the warning goes, W2-V-02. Otherwise W2-V-03; the state stays.
3. **"Its holder checked it"** (W-walk-20): a field; the holder types W2-V-04's sentence
   exactly (match rule: trim; runs of spaces as one; ASCII case folded, as W1 §3.4).
   Accepted: the plate's state becomes "checked by its holder's word" (distinct from "checked
   (code)", W-walk-20), the warning goes, W2-V-05. Otherwise W2-V-06. A failed check is not
   this (W-walk-21: the acknowledgement is for a passed kit check only); W2-V-04 says so.

The states are kept in the draft and the saved minted item (§W2-15) and belong to the
hand-back they were given for: reading a hand-back whose bytes differ from the kept one clears
every state. I2 is never edited (B38:
`verify` writes nothing).

**Receive** (W-walk-16): a Receive read whose card's set id equals that of a saved minted
Create item of the same file, or of a card Create Minted in this window and has not replaced since
(it stays this window's card when an edit clears it from the screen, until a Mint gives another card;
its plates and closing result are the window's as it holds
them), with a plate still `verified no` shows W2-V-07 (warning role)
above the address, per such plate. It also shows there (warning role) W2-C-01 while that item's
card was minted with a phone wallet and no closing result is kept, and W2-C-06 when the kept
result is `fail` (B44: the check comes before any deposit; W-walk-16's rule applied to it).
Funding is not blocked.

## W2-11 The root label plate (B39, AW 3, W-walk-18)

After Mint gives a card and the hand-back has a `root` block, step 5 shows W2-L-01 with the
action **"Add root 1's label plate"**, and keeps it there and on step 6 while the item is open
and after it is reopened (W-walk-18: "any time later"). The action:

1. shows T24's warning (mr's text, K14) with "Add the label plate" and "Cancel";
2. on "Add the label plate", runs the request again, built from the draft as Mint built it
   but at the tip and clock of the Mint that made the card shown (its `height`, `time` and the shapes file's `now`, kept in the draft and the saved
   item as `sitting.mint_at`, §W2-15, set at each Mint that gives a card), with `root_label_set_id` true; a Mint that gives a card drops an added label plate (W2-L-03 goes, the offer returns);
3. requires the same set id and byte-equal card strings (AW 3); a difference: W2-L-02, the
   first card stays, nothing else changes;
4. otherwise the second run's kits replace the first's at step 6, and W2-L-03 shows.

The label plate is engraved last and can wait (W-walk-19); W2-PC-02 counts it as "one more,
optional".

## W2-12 Phone wallet (phase B; B42, B44, W-walk-3, W-walk-4, AW 8, AW 11, AW 14, AW 15)

**The question** (W-walk-3: "0 or 1 now"): W2-H-01, radios "No" (default) and "Yes".
With "Yes":

- **Whose**: a select of the persons who hold a sitting seed (drawn, grown or brought) that no
  Heir role lists (the Creator; each Co-signer); W-walk-4: only that person's own seeds are
  offered as parent, and UI §4.6.4 (Q9): a parent an heir lists is refused by mr. With no such
  person the "Phone wallet" section is not shown and the plan has no `hot` block.
- **From which seed**: a select of that person's sitting seeds (the Creator's seed, their
  emergency key; a Co-signer's seed). Default: the first. A record seed is not offered: it is
  not in I1 (§W2-5), so `mr-sitting` would refuse the plan (W1 ST-PLAN-21, ST-PLAN-22).
- **Words** (a parent drawn or grown in the sitting): 24 (default, UI
  §4.6.4 Q10) or 12. A brought parent has none: its holder brings the phone wallet seed (W2-H-08).
- **A plate for it**: a tick, on by default (STOP-7), I1 `hot-plate`, with W2-H-06 beside it (for a brought
  parent its fill is `<parent title>'s plate` without ` (seed <L>)`: the letter is unknown until the hand-back).
- W2-H-02 (W-walk-3's path line and "more later, in another sitting, on a new card", naming
  the parent). For a brought parent, W2-H-08 in its place.

**I1's `hot` block** (W1 grammar §4.2): `hot <L> <len>` for a parent drawn or grown in the sitting (its letter;
the Words answer), or `hot ?` for a brought parent, with `hot-parent <person> <creator|cosigner|executor>` of that key (mr SPEC_mr_sitting §4.2: a parent role `heir` is ST-PLAN-28, mr's refusal; an Heir is never offered as parent, above); `hot-holder` =
the parent key's I1 `person` (`creator-emergency` when the parent is the emergency key: W1
ST-PLAN-20 requires the parent's person); no `hot-seat` (Build my own makes no hot seat: AW 14, cheap-wallet-only); `hot-floor none`
for `hot <L>` (a first card: no `--sibling`, `--bundle-card` or `--retire-child` names this parent, so no input
names a floor; note L504-512, AW 4), and no floor line for `hot ?` (the sitting does not search: it finds the
brought child's index); `hot-taken` = the letter of every seed of the card (sitting seeds' plan letters, record
seeds' letters; brought seeds' letters are unknown and added by `mr-sitting`, note L516-517), ascending, or `none`,
the parent's own excluded (W1 L246; note L513-519); `hot-plate yes|no`; the four `hot-path` lines `m/86h/1h/0h`,
`m/84h/1h/0h`, `m/49h/1h/0h`, `m/44h/1h/0h`. mr-gui writes the block only because it gives `create` the history
input `first_hot_child` (AW 11), which attests that the parent never issued a hot child: for `hot <L>` that is
true by construction (the parent is made in this sitting); for `hot ?` it is the holder's own word, given in the
sitting (W1 ST-HOT-09; W-walk-1: the floor is the holder's declaration), and a `y` there makes no `hot` block.
mr-gui never makes that declaration itself. Floor 15 cannot occur (no input names one; B44's export refusal is then
unreachable and has no text here).

**A brought parent's phone wallet seed is brought** (Q2 ruling; supersedes B42): in the sitting the brought parent
is in RAM with its passphrase. `mr-sitting` first asks the holder whether that seed made a phone wallet for
another card before (ST-HOT-09; `y`: no phone wallet, ST-HOT-03); on `n` it reads the holder's phone wallet
words and searches that parent's
BIP-85 children at the typed length, indexes 0 to 15, for the same entropy; a match gives `<len>/<i>`, and I2's
`hot` block is then (`hot <L> <len> <i> <C>`, `<C>` the child's own letter A-P, W1T §T19.1; `hot-key`, `hot-parent-passphrase`,
`verified`). Every `create` input below is unchanged and there is no `mr` change. The child gets no passphrase
(B51). A child whose letter is the parent's or is in `hot-taken`, the plan's key letters or the read letters is
refused in the sitting (W1 ST-HOT-08), because `create` would refuse it. A non-child is refused (W1 ST-HOT-07):
the card is then made without a phone wallet (W2-H-07).

**The hand-back's `hot` block** (W1 §5): when the plan has `hot`, and I2 has it, the request
adds (K15 for the flags; mr spec §7 record route, Q11):

| `CreateRequest` field | Value |
|---|---|
| `hot_child` | `<L>:<len>` from I2's `hot <L> <len> …` (the length used; ST-HOT-02 may have changed it) |
| `hot_record` | one value `<L>/<len>/<i>=<C>` from I2's `hot` line (`<C>` is its fourth field, W1T §T19.1) |
| `hot_key` | I2's `hot-key` values, in order |
| `hot_parent_passphrase` | I2's `hot-parent-passphrase` |
| `hot_parent_fp` | key `<L>`'s `fingerprint` in I2 (note §2.12) |
| `first_hot_child` | one value `<L>` (for `hot ?`, I2 has a `hot` block only after the holder's `n` at ST-HOT-09) |
| `role` | the holder's role value whose letters include `<L>` gains `,hot` (a kit lists `hot`, mr spec L27966-27967, Q12) |

**No `hot` block in I2** (ST-HOT-03; the plan had one): the hand-back is kept (its cold keys are complete) and
W2-H-03 shows (W2-H-07 for `hot ?`), with one action, **"Make the card without a phone wallet"** (STOP-9): Mint
then sets no `hot_*` field and no `first_hot_child`; the phone wallet answers stay as they are and the plan stays
current (the choice is kept in the draft, `hot.declined`); W2-H-05 shows in place of W2-H-03 or W2-H-07. Mint is not
held for this action (s1 M-1, architect rw144): a Mint before it sends the same request, with no `hot_*` field, and the
exchange completes once it is taken (§W2-12 "The exchange is complete").

**Closing check (I8, I9; B44, AW 16, W1 §7, §8.7; grammar: W1T §T10.1, §T19.3 items 2 to 4 and 8, mr
`design/SPEC_w1t_mr_sitting_tui.md` at 7fc61f6a).** When Mint gives a card (every plan, with or without a
`hot` block), step 5 shows W2-C-01 and mr-gui writes I8 at the closing-in path, atomically (`<path>.tmp`,
write, `fsync`, rename; the sitting polls), (§W2-6) with `mr_codec::sitting::closing`: `network`, that plan's
`plan-id` and `plan-sha256`, `handback-sha256` (the SHA-256 of the hand-back's bytes as mr-gui read them for
this Mint), one `card` line per string of the card, in order, one `record @<j>=<record>` line per seat of the
card that no key of the hand-back fills (a seat filled from a key record typed in mr-gui), ascending `j`, and,
only with a `hot` block, the `arg` lines: the words,
one per line, of the parentage-form command in Mint's closing checklist (the one backquoted span of `create`'s stdout, from a backquote through the next backquote, that begins
`` `mr verify MR1_CARD `` and holds ` --hot-record `: K16's `parentage_step`; the checklist's other
`mr verify MR1_CARD` spans have no `--hot-record` and are never used; none or more than one such span, for a plan with a `hot` block: Mint's card
stands, no I8 is written, W2-C-01 stays and W2-C-08 shows in place of W2-C-02, with no action), after `mr verify`, with the card's
string(s) in place of `MR1_CARD` (one `arg` per string), the two words `"KEY_1"` `"KEY_2"`
together by the records of the parent key's seats, one `arg` per seat in ascending `j`, each
`@<j>=<record>` (the hand-back's `record` values; K16 prints those two placeholders whatever the
seat count, and the parentage form passes with the parent's seats alone), quotes
removed, and the word after `--seeds` kept as printed (`-` since mr a904ac9b; mr-sitting reads `-` and the older `SEEDS_YOU_HOLD` alike, E-SIT-61). Then
W2-C-02 (go back to mr-sitting). A failed write shows W2-C-07 in place of W2-C-02 (W2-C-01
stays) with the action **"Write the closing file again"**, which writes it again at the same
path (the sitting reads it from there). **"Read the closing result"** reads
the closing-out path (§W2-6; W1 §7.2 as W1T §T10.6 changes it) with the same text rules: unreadable
W2-C-03; not this plan's W2-C-04; a `closing-in-sha256` that is not the SHA-256 of the closing file mr-gui wrote
last for this card (an earlier card's check; none written, W2-C-08: no result is this card's) W2-C-09, W2-C-01 staying; `result pass` W2-C-05; `result fail` W2-C-06 (make no
deposit). The result is kept in the draft; while none is read, W2-C-01 stays on steps 5, 6 and 8 (Build my own's step 8 shows it again: design/SPEC_create_6_9.md C9-5 part 1, E-C7).
If the holder skipped the check in the session (ST-CL-02), W2-C-01 stays: mr-gui has nothing more
to run (W1's fallback is the checklist command, printed by `create` in the kit notes).

## W2-13 After the card: spend or watch (W-walk-22; phase B)

After W2-C-05, step 5 shows W2-W-01 with two radios: **"Spend from this computer"** and
**"Watch only; my phone spends"**. STOP-4: mr-gui has no hot wallet yet, so "Spend from this
computer" is shown disabled with reason W2-W-02 (the spec is written to recommendation (a)).
"Watch only": mr-gui keeps I2's `hot-key` records (public) in the item, shows the four first
addresses Mint printed for the phone wallet (create's cheap-wallet step, mr spec L19323-19325,
Q11) and W2-W-03 with five radios: one per account, in the order BIP 86, 84, 49, 44, each
`BIP <n>: <its first address>`, and W2-W-06. An account: W2-W-04 with `<account>` = `BIP <n>`,
and the choice and that account are kept (§W2-15 `hot.use`, `hot.account`). W2-W-06: W2-W-05;
the question stays. Watching the phone wallet's balance from the node is not in W2 (FOLLOWUPS
`w2-hot-watch-balance`, §W2-23 item 14).

**The exchange is complete** for a card minted with a phone wallet once W2-C-05 shows and W2-W-04 shows, so an
account is kept. "Make the card without a phone wallet" (W2-12) completes it at Minted. W2-C-03, W2-C-04,
W2-C-06, W2-C-07, W2-C-08, no result read, and W2-W-05 leave it incomplete. Create's finish (SPEC_screens_plan
SP-4 item 3) waits for it.

## W2-14 Phase D: what goes with the Sitting build (B5)

Deleted (git rm), with no replacement:

- `crates/mr-gui/src/sitting/` (`mod.rs`, `dir.rs`, `files.rs`, `root.rs`, `screen.rs`,
  `texts.rs`; K2) and `crates/mr-gui/ui/sitting.slint`;
- `pub mod sitting;` in `crates/mr-gui/src/lib.rs` (K17);
- the `[features] sitting = []` table entry in `crates/mr-gui/Cargo.toml` (K3; the `[features]`
  table goes when it is then empty) and the workspace comment naming it (Cargo.toml L42, K18);
- the `#[cfg(feature = "sitting")]` branch in `crates/mr-gui/src/child.rs` (K19) and the
  `CARGO_FEATURE_SITTING` entry choice in `crates/mr-gui/build.rs` (K23), which compiles
  `ui/app.slint` always;
- tests `crates/mr-gui/tests/sitting_build.rs`, `sitting_root.rs`, `sitting_screen.rs`;
- `scripts/sitting-feature-check.sh` and its README row; the CI steps that run it and the
  `--features sitting` nextest and clippy steps (`.github/workflows/ci.yml` L252, L255, L377,
  L378 at b4cd8744): a `.github/` change inside the phase D PR, which says so (RULES "Builds
  and tests").
- `mr_codec::app::root` stays in mr (B15: "the library code stays").

FOLLOWUPS entries closed by phase D's GREEN commit (moot: their code is gone):
`w14s4-m-slint-secrets`, `w14s4-m-cli-in-gui`, and every `w14s4-*` entry whose `Owed:` names only
mr-gui's Sitting build (the build lists them by grep of `design/FOLLOWUPS.md` for `w14s4-` and
closes each with "moot: Sitting build removed by W2 phase D (B5)"; an entry owed by mr stays).
S4R stays as a historical spec with a one-line superseded note (E-W2-6).

## W2-15 What the draft keeps (save/load)

The Create draft's schema (K24, `SCHEMA` 1) becomes 2. Schema 2 adds one object `sitting`
(absent only in a draft loaded from schema 1; `exported_to`, `plan`, `handback` and `mint_at`
are null until they exist):

| Key | Value |
|---|---|
| `make` | per seed, `"draws"`, `"grown"`, `"existing"` or `"elsewhere"` (W2-S-00) (keyed as `letters` keys seeds) |
| `known` | the brought seeds whose letter is the holder's answer (§W2-2 item 4), keyed as `letters` keys seeds; a brought seed not in it has the answer W2-S-09 |
| `folder` | the folder last chosen in the picker (string), or null |
| `exported_to` | the folder the current plan was exported to (string; §W2-6), or null |
| `plan` | the exported plan's bytes, as a UTF-8 string, or null |
| `handback` | the hand-back's bytes, or null |
| `plates` | per plate block id of the current hand-back (`root 1`, `key <L>`, `hot`): `"code"` or `"word"` (§W2-10); emptied when a hand-back with other bytes is read |
| `hot` | phase B: an object with `on` (bool), `holder` (the person's row id, or null), `parent` (the seed, keyed as `letters` keys seeds, or null), `words` (12 or 24), `plate` (bool), `declined` (bool), `closing` (`"pass"`, `"fail"` or null), `use` (`"watch"` or null) and `account` (86, 84, 49, 44 or null) |
| `mint_at` | the `height`, `time` and shapes `now` of the Mint that made the card shown (set at each Mint that gives a card), an object of three integers (§W2-11), or null |
| `label` | whether root 1's label plate was added |

A schema-1 draft is today's Build my own, where every seed is made elsewhere: it loads with no
`sitting` and every seed's `make` = `"elsewhere"` (W2-S-00), its letters and typed key records
as saved; it is written back as schema 2. A schema above 2 is refused as today's unknown schema is. The
`plan`, `handback` and closing texts are public (note I1, I2); the save file is encrypted as
today. The D-5 class table of SPEC_gui_save_load_v0 gains the rows (E-W2-5).

## W2-16 Decisions the brief left open (technical, decided here)

- **RS C3 (taproot in Build my own)**: unchanged by W2; the sitting's seat paths are the same
  for `wsh` and `tr`. The product point stays S4's Q7 (STOP-10 records it).
- **RS C4 (decision order)**: S4's order stands (people, paths, seeds, mint); the plan lives at
  step 4 because seat paths come from mr's path line call on steps 1 to 3 (§W2-5).
- **RS C6 (depth)**: W2 offers depth 1 only (note §2.15: "Now (stages 1-3, built): roots and
  their walk 2b children"); no text mentions grandchildren.
- **RS C9 (older(65535) wording)**: no W2 text; FOLLOWUPS `w2-m-c9-duration` (deferred-minor).
- **[O3] (a hot child's own passphrase into mr-gui's hot wallet)**: none exists. B51: "the phone
  wallet seed (hot child) get[s] none"; W1 §8.5 asks none. So mr-gui never asks one.
- **Linux terminal**: §W2-6 (x-terminal-emulator, else the command); other systems: the
  command and W2-SI-05 (M13).
- **The plan-id**: §W2-5 (no random value: the entropy rule binds seed randomness and mr-gui
  makes no random value at all, memory `entropy-rule`).

## W2-17 Printed texts (each id once; `<…>` filled as named)

Roles are S4's (body, hint, warning, field label). Wording: STOP-12 is RULED (Brian
2026-11-17); W2-H-06, W2-H-07, W2-H-08, W2-SI-06 and W2-SI-07 are his approved new texts.

| Id | Role | Text |
|---|---|---|
| W2-P-01 | body | `Here you plan every seed this Refugium needs. Seeds made in the sitting are made with mr-sitting, a program that runs in a terminal on the offline computer; it hands each seat's public key back to this page. Refugium Wallet never sees a seed's words.` |
| W2-P-02 | body | `A seed can be drawn in the sitting from dice, coins or pills, brought by its holder, or grown from root 1, the Creator's root: root 1's plate and passphrase can make every seed grown from it again, as a second backup of an heir's seed.` |
| W2-S-00 | radio | `Made elsewhere: its holder brings its key record` |
| W2-S-01 | radio | `Drawn in the sitting` |
| W2-S-02 | radio | `Grown from root 1` |
| W2-S-03 | radio | `Brought: its holder types an existing seed in the sitting` |
| W2-S-04 | warning | `Grown from root 1, the Creator's root: whoever holds root 1's plate can make this seed again and sign as <row title>. A co-signer's seed is usually drawn.` |
| W2-S-05 | description | `A is a root's letter: a grown seed takes a letter from B to P.` |
| W2-S-06 | hint | `Letter: read from the seed in the sitting.` |
| W2-S-07 | hint | `Letter: <L>, read from the seed in the sitting.` |
| W2-S-08 | field label | `Which block holds this seed's first word?` |
| W2-S-09 | radio | `Not known yet` |
| W2-S-10 | radio | `<L>: <first word> to <last word>` (one per letter, A to P: A abandon, avocado; B avoid, cable; C cactus, copper; D copy, divide; E divorce, exit; F exotic, garment; G gas, husband; H hybrid, lend; I length, morning; J mosquito, paper; K parade, quiz; L quote, say; M scale, soup; N source, that; O theme, useful; P useless, zoo) |
| W2-S-11 | hint | `The BIP-39 word list is in alphabetical order, and each block of 128 words gives one letter: a seed's letter is the block of its first word. Refugium Wallet never asks for the words; the sitting reads the letter from them.` |
| W2-S-12 | warning | `Not known yet: if this seed's first word is in <list>, the sitting stops before any draw and this plan is made again with that letter.` (`<list>`: each other drawn, grown or answered brought seed as `<L> (<seed title>)`, ascending by letter, the first prefixed `block `, then each other brought seed with the answer W2-S-09 as `the block of <seed title>'s first word`; joined by `, `, the last by ` or `) |
| W2-S-13 | warning | `If it is in <list>, that seed, already made, must be made again after the sitting to fit another letter.` (`<list>`: each seed made elsewhere as `<L> (<seed title>)`, ascending, the first prefixed `block `, joined as W2-S-12's) |
| W2-S-14 | hint | `Letter moved from <L> to <M>: <L> is <brought seed title>'s letter, from its first word.` |
| W2-S-15 | description | `<L> is already <other seed title>'s letter, from its first word, and two seeds of one Refugium cannot share a letter: the sitting would stop before any draw. If this seed's first word is in block <L> too, make one of the two seeds another way.` |
| W2-S-16 | description | `<L> is <record seed title>'s letter, and that seed is already made. Two seeds of one Refugium cannot share a letter: if this seed's first word is in block <L>, choose another letter for <record seed title> first, and make that seed again to fit it.` |
| W2-R-01 | body | `Root 1 (<Creator's row title>, Creator) grows the seeds with letters <letters>.` (`<letters>` ascending, joined by `, `) |
| W2-R-02 | hint | `Root 1 is a seed of its own, made in the sitting and engraved on a plate titled ROOT 1: OFFLINE COMPUTER ONLY. Keep it with the Creator's kit; never load it on a signer.` |
| W2-PC-01 | body | `Blank plates for the sitting: <n> (<parts>).` (`<n>` the sum; `<parts>`: `1 root plate`, `<k> seed plate` when k = 1 else `<k> seed plates`, `up to <b> for brought seeds`, `1 phone wallet plate`, each only when non-zero, in that order, joined by `, `) |
| W2-PC-02 | hint | `After Mint, step 6 lists the public plates of each kit; one more, optional, for root 1's label plate, engraved last.` (the clause from `; one more` only when the plan has a root) |
| W2-X-01 | warning | `mr gave no seat paths for this plan, so nothing was exported:` |
| W2-X-02 | warning | `<seed title> has no <letter or role> yet: give it one, then export.` |
| W2-X-03 | warning | `Refugium Wallet could not write the plan to <folder> (<os error>). Choose another folder.` |
| W2-X-04 | warning | `Refugium Wallet could not put the plan and hand-back in <folder> for the check (<os error>), so it did not start. Put back the drive the plan was exported to, then check again.` (`<os error>`, or `<file name> holds another file` when a file of that name has other bytes) |
| W2-X-05 | warning | `Your node is not synced (Node: <state>). Export does not need it: a seat's path does not depend on the chain tip. mr has not checked the locks against the chain tip yet; it checks them at Mint (step 5), which waits for a synced node. If mr refuses a lock there, change that lock at step 3 and press Mint again: the plan holds no lock, so the hand-back still fits.` |
| W2-SI-01 | body | `Export the plan to a folder (a USB drive for the offline computer), then run the sitting. Every holder whose seed is drawn or brought types it there, with no one else looking.` |
| W2-SI-02 | body | `The sitting opened in a terminal. When it finishes, return here. Follow any comparison prompt before accepting the wallet.` |
| W2-SI-03 | warning | `The terminal could not be started (<os error>). Run this command in a terminal:` |
| W2-SI-04 | body | `Run this command in a terminal on this computer (x-terminal-emulator was not found):` |
| W2-SI-05 | body | `mr-sitting runs on Linux only: on the mr-sitting-stick or a Linux computer. Copy the plan file there, run this command in its folder, and bring the hand-back file back here:` |
| W2-SI-06 | body | `Press Enter to close this window.` |
| W2-SI-07 | body | `The check started in a terminal window. Type its verify code here when it shows one.` |
| W2-SI-08 | body | `mr-sitting was not found on this computer. Copy the plan file to the mr-sitting-stick, or to a Linux computer that has mr-sitting, run this command in its folder, and bring the hand-back file back here:` |
| W2-SI-09 | body | `The selected mr-sitting did not confirm the required approval format. Check the copy beside Refugium Wallet and the first copy on PATH. Use the mr-sitting from this Refugium Wallet release and try again.` |
| W2-HB-01 | warning | `The hand-back <path> could not be read (<os error>). If the sitting has not finished, finish it first.` |
| W2-HB-02 | warning | `The hand-back <path> is not a hand-back mr-sitting wrote: line <n>: <reason>.` |
| W2-HB-03 | warning | `The hand-back <path> is not for the plan exported last: its <plan-id, plan-sha256 or network> differs.` |
| W2-HB-04 | warning | `The hand-back <path> does not answer the plan exported last: <what differs>. Export the plan again and run a new sitting.` (`<what differs>`: the first of §W2-7 item 4, in this order: root 1, the number of keys, then each key in the plan's order by person, role and letter, then each key's seats, then the phone wallet: `it has no root 1`, `it has a root 1, and the plan has none`, `root 1's letters differ`, `its number of keys is <n>, and the plan's is <m>`, `key <L>'s person differs`, `key <L>'s role differs`, `key <L>'s letter differs`, `two keys have letter <L>`, `key <L>'s seats or their paths differ` , `it has a phone wallet, and the plan has none` or `the phone wallet's parent differs`; `<L>`: the plan key's letter, or for a brought key (`key ?`) the hand-back's) |
| W2-HB-05 | body | `Public keys received from the sitting.` |
| W2-HB-06 | warning | `The plan changed after it was exported, so the hand-back no longer fits it. Export the plan again and run a new sitting.` |
| W2-HB-W1 | warning | `The sitting ran on a computer with a network (the hand-back says so). On signet this is allowed; for real funds, make seeds only on the mr-sitting-stick or an offline computer.` |
| W2-HB-07 | warning | `<record seed title>'s letter <L> is also <brought seed title>'s, read in the sitting, and two seeds of one Refugium cannot share a letter. Choose another letter for <record seed title>, make that seed again to fit it, and type its new key record.` |
| W2-K-01 | hint | `Filled in from the sitting's hand-back.` |
| W2-K-02 | hint | `Filled in when the sitting's hand-back is read.` |
| W2-M-01 | hint | `Mint waits for the sitting: start it at step 4, then read its hand-back at step 5.` |
| W2-M-02 | warning | `Refugium Wallet could not write the hand-back to this computer's temporary folder, so mr was not asked and nothing was minted.` |
| W2-V-01 | warning | `Plate <TITLE> was not checked in the sitting (<the keys it covers>). Check it before you rely on it: check it here, type the verify code mr-sitting verify printed, or type that its holder checked it at their kit.` |
| W2-V-02 | body | `Plate <TITLE>: checked (verify code).` |
| W2-V-03 | warning | `That is not plate <TITLE>'s verify code. The code is printed by mr-sitting verify when the plate matches.` |
| W2-V-04 | body | `Type exactly: <holder> checked plate <TITLE> at their kit and it matched` (then the hint `Only for a check that passed: a plate that failed its check stays unchecked.`) |
| W2-V-05 | body | `Plate <TITLE>: checked by its holder's word.` |
| W2-V-06 | warning | `That is not the sentence above. Type it exactly.` |
| W2-V-07 | warning | `Plate <TITLE> is not yet checked; <holder> can check it with mr-sitting verify.` (`<holder>`, here and in W2-V-04: the row title of the person whose kit holds the plate; root 1's: the Creator's) |
| W2-L-01 | body | `Root 1's plate can have a second, optional plate beside it: a label with this card's set id. It is public; add it now or later.` |
| W2-L-02 | warning | `Adding the label changed the card, so it was not added: <what differs>. The card stays as it was.` (`<what differs>`: `the set id differs`, else `card string <n> differs`, `<n>` the first place, from 1, in step 4's list where the two runs' strings differ, a string one run lacks counting as different) |
| W2-L-03 | body | `Root 1's label plate is added to the Creator's kit (step 6); engrave it last.` |
| W2-H-01 | body | `Make a phone wallet in this sitting?` |
| W2-H-02 | hint | `The phone wallet's seed is a BIP-85 child of <parent title> (seed <L>), at m/83696968'/39'/0'/<len>'/<index>', the index found in the sitting. More phone wallets can be added later, each on a new card, in another sitting with <parent title>.` |
| W2-H-03 | warning | `The sitting made no phone wallet: every BIP-85 child of seed <L> that this card could use is taken. Make the card without one; a phone wallet can be added later, on a new card.` |
| W2-H-05 | body | `This card is made without a phone wallet. A phone wallet can be added later, on a new card.` |
| W2-H-06 | hint | `The phone wallet's plate is optional: its seed can be made again from <parent title>'s plate (seed <L>) and the index the sitting records on the card.` (for a brought parent: `<parent title>'s plate` without ` (seed <L>)`) |
| W2-H-07 | warning | `The sitting made no phone wallet: seed <L> had made one for another card before, or the words typed there were not a BIP-85 child of seed <L> at index 0 to 15 with a letter free on this card, or none were typed. Make the card without one; a phone wallet can be added later, on a new card.` |
| W2-H-08 | hint | `<holder> brings this phone wallet's seed to the sitting: the 12 or 24 words of a BIP-85 child of <parent title>, index 0 to 15. The sitting finds its index and records it on the card, with no passphrase of its own.` |
| W2-C-01 | warning | `Wallet check before any deposit: not yet done.` |
| W2-C-02 | body | `Refugium wallet file written: <path>. Go back to mr-sitting to verify it.` |
| W2-C-03 | warning | `The closing result <path> could not be read (<os error>).` |
| W2-C-04 | warning | `The closing result <path> is not for this sitting: its <plan-id, plan-sha256 or network> differs.` |
| W2-C-05 | body | `Wallet check passed: each seat the sitting's seeds fill on the wallet card holds that seed's key.` |
| W2-C-06 | warning | `Wallet check failed: make no deposit to this wallet. The sitting's screen says why.` |
| W2-C-07 | warning | `Refugium Wallet could not write the closing file <path> (<os error>). The sitting reads it from there: put that drive back or make the folder writable, then write it again.` |
| W2-C-08 | warning | `Refugium Wallet wrote no closing file: mr's output for this card does not hold exactly one phone wallet check command. In the sitting, press s to skip the check. Make no deposit to this card until a phone wallet check passes.` |
| W2-C-09 | warning | `The closing result <path> is not for this wallet card: the sitting checked a closing file other than the one Refugium Wallet wrote for this card.` |
| W2-W-01 | body | `The phone wallet's words were shown in the sitting. Where do they go?` |
| W2-W-02 | description | `Spending from this computer comes with Refugium Wallet's hot wallet, in a later version.` |
| W2-W-03 | body | `Open the phone wallet app with those words. Which of these does it show as its first receive address?` |
| W2-W-04 | body | `Watching the phone wallet: its first address matches <account>.` |
| W2-W-05 | warning | `Then the app uses another account or address type: set it to one of the four above, or type the words again.` |
| W2-W-06 | radio | `None of these` |

## W2-18 Quoted shipped texts (each occurs, whitespace-normalised, at its cite)

| Q | Cite | Text |
|---|---|---|
| Q1 | crates/refugium-view/src/create/menu/seedpage.rs@b4cd8744:L27 | In this version every seed is made on its own. Growing an heir's seed from yours, as a second backup, comes in a later version. |
| Q2 | crates/refugium-view/src/create/menu/seedpage.rs@b4cd8744:L12-17 | "Make each seed", |
| Q3 | crates/refugium-view/src/create/menu/seedpage.rs@b4cd8744:L9 | Here you make every seed this Refugium needs, on this computer, and bring each seat's public key back to this page. |
| Q4 | design/SPEC_w14s2_s5_seeds.md@b4cd8744:L172-174 | A is a root's letter only when roots come (the W-14 note's "ordinary seeds skip A" belongs to the stage with roots |
| Q5 | design/SPEC_ui_refugium_wallet.md@b4cd8744:L4223 | a name kept only in the encrypted file |
| Q6 | mr:design/SPEC_mr_sitting.md@5c4f5966:L271 | one key per (person, role) (ST-PLAN-19, B13) |
| Q7 | mr:design/DESIGN_refugium_os.md@5c4f5966:L213-215 | mr-gui spawns the terminal with an emptied environment plus `PATH`, `TERM`, `LANG`, `XDG_RUNTIME_DIR`, so no `LD_PRELOAD` or similar is inherited; argv carries only public paths. |
| Q8 | mr:design/DESIGN_refugium_os.md@5c4f5966:L564-565 | mr-gui refuses a hand-back whose `plan-id` or `plan-sha256` is not its exported plan's, or whose network differs. |
| Q9 | design/SPEC_ui_refugium_wallet.md@b4cd8744:L3528-3529 | refused if an heir lists it or no role lists it |
| Q10 | design/SPEC_ui_refugium_wallet.md@b4cd8744:L3536-3537 | 24 words (*default*, to match the cold seeds; 12 in Advanced |
| Q11 | mr:design/SPEC_refugium_mr1.md@5c4f5966:L19323-19325 | (all four, so that the required cheap-wallet step still prints four first addresses, §7) |
| Q12 | mr:design/SPEC_refugium_mr1.md@5c4f5966:L27965-27966 | the hot child's included where a role lists `hot` |
| Q13 | design/SPEC_ui_refugium_wallet.md@b4cd8744:L1313 | **Cold seeds are 24 words** |
| Q14 | design/SPEC_ui_refugium_wallet.md@b4cd8744:L3412 | and one seed may fill several seats |
| Q15 | design/SPEC_ui_refugium_wallet.md@b4cd8744:L4323-4324 | Every seed is **made by its holder**, the creator's own included, |
| Q16 | design/SPEC_w14s2_s5_seeds.md@b4cd8744:L21-22 | Every seed is independent: grown seeds come in a later stage (architect Q-A). |
| Q17 | mr:design/SPEC_mr_sitting.md@5c4f5966:L1135 | no phone wallet in this sitting: the cold keys finish; mr-gui will ask for another of <person>'s seeds as parent and a phone-wallet-only sitting |
| Q18 | mr:design/SPEC_mr_sitting.md@5c4f5966:L1137 | mr-gui asks which, after the card is made |
| Q19 | mr:design/SPEC_mr_sitting.md@5c4f5966:L1148 | and mr-gui warns until it is checked |
| Q20 | design/SPEC_w14s2_s4_create.md@b4cd8744:L150-151 | A person keeps one seed whatever their roles |
| Q21 | mr:design/SPEC_mr_sitting.md@5c4f5966:L1766-1767 | its planning screen offers no passphrase choice for those keys |
| Q22 | design/SPEC_ui_refugium_wallet.md@b4cd8744:L3534 | On the parent's signer, by its own BIP-85 menu |

## W2-19 Code symbols cited (each occurs at its cite)

| K | Cite | Symbol |
|---|---|---|
| K1 | Cargo.toml@b4cd8744:L44 | 3815bb4e16cdbb6e662752ce10f711004bf3d417 |
| K2 | crates/mr-gui/src/sitting/mod.rs@b4cd8744:L3 | #![cfg(feature = "sitting")] |
| K3 | crates/mr-gui/Cargo.toml@b4cd8744:L19 | sitting = [] |
| K4 | crates/refugium-view/src/create/menu/seedpage.rs@b4cd8744:L196 | pub fn program |
| K5 | crates/refugium-view/src/create/menu/seedpage.rs@b4cd8744:L208 | pub fn seed_pieces |
| K6 | crates/refugium-view/src/create/menu/seeds.rs@b4cd8744:L87 | pub fn seeds |
| K7 | crates/refugium-view/src/create/run.rs@b4cd8744:L17 | pub const NETWORK: Network = Network::Signet; |
| K8 | crates/mr-gui/src/clock.rs@b4cd8744:L24 | pub fn new() -> Self |
| K9 | crates/refugium-view/src/create/menu/derive.rs@b4cd8744:L232 | pub fn token(people: &People, id: RowId) -> Option<String> |
| K10 | crates/refugium-view/src/create/mod.rs@b4cd8744:L229-237 | pub enum PathLine |
| K11 | crates/refugium-view/src/create/seats.rs@b4cd8744:L91 | pub fn seat_path |
| K12 | crates/refugium-view/src/create/keys.rs@b4cd8744:L15 | pub struct KeyField |
| K13 | crates/refugium-view/src/create/run.rs@b4cd8744:L80 | fn write_shapes |
| K14 | mr:crates/mr-codec/src/error.rs@5c4f5966:L645 | **T24** (spec §5c *Root mode*): the label warning |
| K15 | mr:crates/mr-cli/src/create.rs@5c4f5966:L275-311 | pub first_hot_child |
| K16 | mr:crates/mr-codec/src/app/create/hotrun.rs@5c4f5966:L1339 | `mr verify MR1_CARD --network {network} |
| K17 | crates/mr-gui/src/lib.rs@b4cd8744:L28 | pub mod sitting; |
| K18 | Cargo.toml@b4cd8744:L42 | the offline Sitting screens sit behind mr-gui's own `sitting` feature |
| K19 | crates/mr-gui/src/child.rs@b4cd8744:L162-164 | crate::sitting::run() |
| K20 | mr:crates/mr-codec/src/app/request.rs@5c4f5966:L54 | pub root_record: Option<std::path::PathBuf>, |
| K21 | mr:crates/mr-codec/src/sitting/handback.rs@5c4f5966:L492 | pub fn parse(bytes: &[u8]) -> Result<HandBack, FileError> |
| K22 | mr:crates/mr-codec/src/sitting/mod.rs@5c4f5966:L12-16 | pub struct FileError |
| K23 | crates/mr-gui/build.rs@b4cd8744:L32-36 | CARGO_FEATURE_SITTING |
| K24 | crates/refugium-view/src/create/draft.rs@b4cd8744:L20 | const SCHEMA: u64 = 1; |
| K25 | mr:crates/mr-codec/src/sitting/handback.rs@5c4f5966:L85-103 | pub struct HandBack |
| K26 | crates/refugium-view/src/create/menu/seeds.rs@b4cd8744:L186 | pub fn set(&mut self, s: SeedId, l: char) -> bool |
| K27 | crates/refugium-view/src/balance/receive.rs@b4cd8744:L1-7 | A Receive read |
| K28 | mr:crates/mr-codec/src/tip.rs@5c4f5966:L43-54 | pub fn anchor(network: Network) -> Option<Anchor> |

## W2-20 File keys, `mr create` fields and `mr-sitting` words this spec uses

Each I1/I2/I8/I9 key occurs as a grammar line of W1 (I1 L224-249, I2 L338-363, I8 L411-417,
I9 L433-439 of mr:design/SPEC_mr_sitting.md@5c4f5966); each `create` flag is a field of
mr:`crates/mr-cli/src/create.rs`@5c4f5966 or of the key arguments in mr-cli; each `mr-sitting`
word occurs in W1 §3.1 (L81-90).

| F | File or program | Keys, flags or words |
|---|---|---|
| F1 | I1 | `network` `plan-id` `root` `letters` `person` `role` `key` `make` `seat` `hot` `hot-holder` `hot-parent` `hot-floor` `hot-taken` `hot-plate` `hot-path` |
| F2 | I2 | `network` `plan-id` `plan-sha256` `networked` `root` `letters` `child` `verified` `key` `person` `role` `fingerprint` `record` `hot` `hot-parent-passphrase` `hot-key` |
| F3 | I8 | `network` `plan-id` `plan-sha256` `arg` |
| F4 | I9 | `network` `plan-id` `plan-sha256` `result` |
| F5 | mr create | `--keys` `--keys-file` `--seat-map` `--role` `--root-record` `--root-first-card` `--accept-grown-cosigner` `--root-label-set-id` `--hot-child` `--hot-record` `--hot-key` `--hot-parent-passphrase` `--hot-parent-fp` `--first-hot-child` |
| F6 | mr-sitting | `sit` `verify` `--plan` `--hand-back` `--closing-in` `--closing-out` `--key` `--root` `--hot` |

No new or changed `mr` flag or printed text: W2 needs none (the toolkit manual is unchanged by
W2; `mr-sitting`'s manual page is W1 build item 15).

## W2-21 TRACE rows

Rows run in the refugium-view model suite (`crates/refugium-view/tests/w2_sitting.rs`, new)
unless the row names `mr-gui` (`crates/mr-gui/tests/w2_sitting_behaviour.rs`, new). Fixtures are
fixed files in `crates/refugium-view/tests/fixtures/w2/` (signet; their keys are the W1 fixture
hand-backs' or written with `handback::write` from S4's example records; no secret). "Example"
= S4's people (Alice Creator, Bob Co-signer, Carol Heir), one refuge, two paths.

| Row | Covers | Setup | Expected |
|---|---|---|---|
| w2_sitting_deleted | §W2-14 | `cargo metadata --locked` on the workspace; `git ls-files crates/mr-gui` | mr-gui has no feature `sitting`; no path under `crates/mr-gui/src/sitting/`, no `ui/sitting.slint`, no `tests/sitting_*.rs`; `scripts/sitting-feature-check.sh` absent |
| w2_page_parts | §W2-1 | Example, defaults; then Bob's seed set to W2-S-00 | step 4's section headings, in order: `Letters and key order`, `Your seeds`, `The root`, `Plates`, `The sitting`, `Each seat's key`; then `Letters and key order`, `Your seeds`, `Make each seed`, `The root`, `Plates`, `The sitting`, `Each seat's key` |
| w2_page_all_records | §W2-1 | Example, every seed set to W2-S-00 | headings `Letters and key order`, `Your seeds`, `Make each seed`, `Each seat's key` (today's step 4's sections) |
| w2_make_defaults | §W2-2 item 2 | Example plus Dave Co-signer and Heir | Alice's seed and Carol's seed `Grown from root 1`; Bob's seed and Dave's Co-signer seed `Drawn in the sitting`; Dave's Heir seed `Grown from root 1` |
| w2_cosigner_grown_warns | §W2-2 item 3 | Bob's seed set to W2-S-02 | W2-S-04 with `Bob`; Mint's request has `accept_grown_cosigner` true |
| w2_grown_letter_a_disabled | §W2-2 item 4 | a grown seed | pill A disabled, description W2-S-05; a drawn seed's pill A enabled |
| w2_letter_defaults_from_b | §W2-2 item 4 | Example, defaults | letters B (Alice), C (Bob), D (Carol) |
| w2_brought_no_pills | §W2-2 item 4 | Carol's seed set to W2-S-03 | no pills on Carol's block; W2-S-06; I1 has `key ?` for Carol |
| w2_brought_letter_table | §W2-2 item 4 | Example, Carol's seed set to W2-S-03; then the answer K; then W2-S-09 | W2-S-08, the 17 radios `Not known yet`, `A: abandon to avocado` … `P: useless to zoo`, W2-S-11; W2-S-09 chosen; W2-S-12 `Not known yet: if this seed's first word is in block B (Alice's seed) or C (Bob's seed), the sitting stops before any draw and this plan is made again with that letter.`, no W2-S-13; after K: Carol's letter K, no warning, no pills, Bob's pill K disabled with S5-4's reason naming Carol's seed, I1 bytes equal to those before the answer (`key ?` for Carol); after W2-S-09: letter K kept |
| w2_brought_letter_moves | §W2-2 item 4 | Example, Carol brought; answer C; then answer B; then Bob's letter E | Bob's letter D and W2-S-14 `Letter moved from C to D: C is Carol's seed's letter, from its first word.` under Bob's; then Alice's letter C, still grown, root mask C, the notice under Alice's only; after Bob's E no notice |
| w2_brought_letter_refused | §W2-2 item 4 | Bob's seed W2-S-00 with letter K, Carol brought; then Eve (Heir, second heir path) brought; Carol answers M | Carol's radio K disabled with W2-S-16 naming Bob's seed, the only disabled radio; W2-S-12 with `block B (Alice's seed)`; W2-S-13 `If it is in block K (Bob's seed), that seed, already made, must be made again after the sitting to fit another letter.`; answering K refused; Eve's W2-S-12 holds `block B (Alice's seed) or the block of Carol's seed's first word,`; after M: Eve's radio M disabled with W2-S-15 naming Carol's seed, her W2-S-12 holds `block B (Alice's seed) or M (Carol's seed),`, answering M refused |
| w2_root_section | §W2-3 | Example, defaults | W2-R-01 `Root 1 (Alice, Creator) grows the seeds with letters B, D.`; I1 `root 1` / `letters B,D` / `person creator` / `role creator` |
| w2_no_root_when_none_grown | §W2-3 | every seed drawn | no "The root" section; I1 has no `root` line |
| w2_plate_count | §W2-4 | Example defaults; then Carol's seed brought; then a phone wallet with its plate | `Blank plates for the sitting: 3 (1 root plate, 2 seed plates).`; then `Blank plates for the sitting: 3 (1 root plate, 1 seed plate, up to 1 for brought seeds).`; then `Blank plates for the sitting: 4 (1 root plate, 1 seed plate, up to 1 for brought seeds, 1 phone wallet plate).`; Example with an emergency key path for Alice, defaults: `Blank plates for the sitting: 3 (1 root plate, 2 seed plates).` |
| w2_plan_bytes | §W2-5 | Example defaults, path line fixture, clock 1790985704 | I1 bytes equal fixture `plan-example.txt` (plan-id = its derivation; keys B creator, C cosigner, D heir; seat paths `m/270028h/1h/<i>h`) and `plan::parse` of them succeeds |
| w2_plan_person_tokens | §W2-5 | Example with an emergency key path for Alice | I1 persons `creator`, `cosigner1`, `heir1`, `creator-emergency`; no step-2 name in the bytes |
| w2_export_refusals | §W2-5 | Example defaults, path line fixture, clock 1790985704: (1) a node never Synced (no session tip), a folder chosen; then the node Synced; (2) the path line call giving code 2, no folder chosen; (3) folder read-only; (4) no folder chosen | (1) W2-X-05 with `(Node: <state>)` under W2-SI-01, nothing asked; the plan file's bytes equal fixture `plan-example.txt`; the one `api::create` call has height 0 and time 1598918400; step 3's path line still waits (S4's wait line); once Synced, no W2-X-05; (2) W2-X-01 then S4's usage-error text, the picker not opened, no file; (3) W2-X-03 with the folder and the OS error, no file; (4) the folder picker opens; cancelled: no file |
| w2_export_twice | §W2-6 | Export, then Export again with no change; then a change and Export | the second Export writes no file and keeps the plan-id; the second spawn's argv names the same plan and hand-back paths; after the change a new plan file with a new plan-id |
| w2_spawn_argv | §W2-6, mr-gui | Linux; mr-gui's `PATH` = `<dir with a space and a = >:/usr/bin:/bin` plus one relative entry `bin`, with stub `x-terminal-emulator` and `mr-sitting` in the first dir; mr-gui run with `LD_PRELOAD`, `DBUS_SESSION_BUS_ADDRESS`, `HOME`, `DISPLAY` and `XMODIFIERS` set; the stub terminal sets `TERM=stub`, replaces `PATH`, `LANG` and `XDG_RUNTIME_DIR` in its own environment with other values, adds `LD_PRELOAD`, and runs its `-e` arguments with stdin one newline; each stub records its argv and its exec-time environment (read from `/proc/<pid>/environ`, not from a shell's `env`) | stub terminal argv = `-e /bin/sh -c '<script of §W2-6>' sh <search path> <LANG> <XDG_RUNTIME_DIR> <format> sit --plan <plan> --hand-back <hand-back>`, the search path without `bin`; its environment keys ⊆ {PATH, HOME, LANG, XDG_RUNTIME_DIR, DISPLAY, WAYLAND_DISPLAY, XAUTHORITY}; the stub `mr-sitting`'s argv `sit --plan <plan> --hand-back <hand-back>` and environment exactly `PATH` = the search path, `LANG`, `XDG_RUNTIME_DIR` with mr-gui's values and `TERM=stub`; with `LANG` unset in mr-gui, no `LANG` key; W2-SI-02 with the command shown; a plan with a `hot` block: the stub `mr-sitting`'s argv `sit --plan <plan> --hand-back <hand-back> --closing-in <exported_to>/refugium-closing-in-<id>.txt --closing-out <exported_to>/refugium-closing-out-<id>.txt`, and with no `hot` block neither flag |
| w2_spawn_holds | §W2-6, mr-gui | stubs as w2_spawn_argv; the stub `mr-sitting` exits 2 for `sit`, then 0 for `sit`, then 0 for `verify ... --hot` | the terminal's output ends `Press Enter to close this window.` and the stub terminal exits 2; then no prompt and exit 0; then the prompt and exit 0, with argv ending `--hot` |
| w2_spawn_early_exit | §W2-6, mr-gui | stub `x-terminal-emulator` that exits 1 at once | W2-SI-03 `(exit status 1)` and the command of W2-SI-04; W2-SI-02 not shown |
| w2_spawn_fallback | §W2-6, mr-gui | `PATH` without `x-terminal-emulator`; then `PATH` without `mr-sitting`; then `PATH` with neither | W2-SI-04 `(x-terminal-emulator was not found)` and the command `mr-sitting sit --plan '<plan>' --hand-back '<hand-back>'`, no W2-SI-05; nothing spawned; then, in each of the other two cases, W2-SI-08 with `mr-sitting sit --plan ./refugium-plan-<id>.txt --hand-back ./refugium-handback-<id>.txt` and its copy button, no W2-SI-04 or W2-SI-05, nothing spawned |
| w2_spawn_requires_matching_format_before_passing_plan | §W2-6, mr-gui | stubs as w2_spawn_argv; the stub `mr-sitting` answers `--sitting-format` with (1) exit 64, (2) `legacy`, (3) `refugium-offline-sitting-2`, (4) `refugium-offline-sitting-3` and exit 2 | each launch ends early with `exit status 64`; `sit` never runs; the terminal's output ends W2-SI-09 then W2-SI-06 |
| w2_not_linux_text | §W2-6 | the model's platform set to not-Linux; then a plan with a `hot` block | W2-SI-05 and the command `mr-sitting sit --plan ./refugium-plan-<id>.txt --hand-back ./refugium-handback-<id>.txt`; then the same command followed by `--closing-in ./refugium-closing-in-<id>.txt --closing-out ./refugium-closing-out-<id>.txt` |
| w2_handback_reads | §W2-7 | fixture `handback-example.txt` (answers `plan-example.txt`) | W2-HB-05; every seat's key field read-only with its `record` value after `@<j>=` |
| w2_handback_refusals | §W2-7 | (1) missing file; (2) a line `bogus x`; (3) plan-sha256 changed; (4) key C's `role heir` | (1) W2-HB-01; (2) W2-HB-02 `line <n>: <W1 reason>`; (3) W2-HB-03 `plan-sha256`; (4) W2-HB-04 with `key C's role differs`; nothing kept in each |
| cx1205_rwa3_handback_cap_edge | §W2-7 | (1) a hand-back of 1,048,577 bytes (the example's hand-back, then newlines); (2) the same at 1,048,576 bytes (two empty lines in a row, which the parser refuses); (3) a folder chosen with "Read a hand-back from another file…"; (4) on Unix, a FIFO made with `mkfifo`, chosen the same way | (1) W2-HB-01 with `file is larger than 1,048,576 bytes`, nothing kept; (2) W2-HB-02 with the parser's line and reason (the read passed every byte on), nothing kept; (3) and (4) W2-HB-01 with `not a regular file`, nothing kept (the FIFO is never opened) |
| w2_handback_hot_parent_differs | §W2-7 | plan `hot B 12`, hand-backs `hot C 12` and `hot D 12`; a `hot ?` plan whose `hot-parent` is Bob (brought as K), hand-back `hot B 24`; the same with Bob and Carol both brought, hand-back `hot L`; plan `hot B 12`, hand-back `hot B 24` | W2-HB-04 with `the phone wallet's parent differs`, nothing kept, in each of the first four; the last is read (ST-HOT-02) |
| w2_brought_letter_read | §W2-7 | Carol brought; hand-back whose Carol key is `key K` | Carol's block shows W2-S-07 `Letter: K, read from the seed in the sitting.`; seat map and role values use K |
| w2_brought_letter_record_clash | §W2-7 | Bob's seed W2-S-00 with letter K and his typed record; Carol brought; a hand-back whose Carol key is `key K`; then the same with a phone wallet (Alice, her seed) | W2-HB-05 then W2-HB-07 naming Bob's seed and Carol's; Bob's seed has no letter, his seat's key field is empty with the cleared-keys notice; the hand-back stays current and Mint waits on Bob's key field only; with the phone wallet: the plan is stale (W2-HB-06), Carol's block still shows W2-S-07 with K, and Bob's K pill is disabled with S5-4's reason naming Carol's seed |
| w2_networked_warns | §W2-7 | hand-back with `networked yes` | W2-HB-W1 under W2-HB-05 |
| w2_stale_on_change | §W2-9 | after w2_handback_reads: (a) rename Alice; (b) set Bob's letter to E | (a) in the window after the rename: key fields empty, Mint disabled with S4's path wait line, no W2-HB-06; once the path result arrives: hand-back kept, Mint enabled; (b) W2-HB-06, sitting seats' key fields empty, Mint reason W2-M-01 |
| w2_mint_request | §W2-9 | after w2_handback_reads, Mint (fake api) | request `keys.keys` = the three `@<j>=…` record lines; `seat_map` `B,C,D` (seat order); `root_record` a path whose bytes equal the hand-back's; `root_first_card` true; the file is gone after the call |
| w2_mint_real | §W2-9, mr-gui | after w2_handback_reads, Mint with the real `api::create` | code 0, a card; stdout holds ST-RR-12's first line (W1 §14.6) |
| w2_mint_records_only | §W2-9 | every seed W2-S-00, typed records | today's request (no `root_record`); no hand-back needed |
| w2_verified_no_warning | §W2-10 | hand-back with root 1 `verified no` | W2-V-01 `Plate KEEP; DO NOT LOAD … (root 1, key B, key D)` on steps 4, 5, 6; Mint enabled; the hand-back fixture of w2_hot_mint_real (`hot B 24 5 crash`) with its `hot` block `verified no`: W2-V-01 `Plate HOT SEED D was not checked in the sitting (the phone wallet seed). …`, not `HOT SEED B` |
| w2_verify_code | §W2-10 | type the code `verify_code(plan-sha256,"root 1","<fp B>,<fp D>")` in lower case without the hyphen; then a wrong code; then a change, a new export and a new hand-back with root 1 `verified no` | first: W2-V-02, warning gone, draft `plates.root 1 = "code"`; second (fresh): W2-V-03, warning stays; third: W2-V-01 shows again and `plates` is empty |
| w2_check_plate_other_file | §W2-10, mr-gui | stub programs as w2_spawn_argv; the hand-back read with "Read a hand-back from another file…" from another folder, none at the hand-back path; then a file of that name with other bytes | a file at `<exported_to>/refugium-handback-<id>.txt` whose bytes equal the draft's, and the stub `mr-sitting` argv `verify --plan <exported_to>/refugium-plan-<id>.txt --hand-back <exported_to>/refugium-handback-<id>.txt --key D`; then W2-X-04 with `refugium-handback-<id>.txt holds another file`, nothing spawned |
| w2_holder_word | §W2-10 | key D `verified no`; type W2-V-04's sentence with extra spaces and other case | W2-V-05; draft `plates.key D = "word"`; a different sentence: W2-V-06 |
| w2_check_plate_spawns | §W2-10, mr-gui | stub programs as w2_spawn_argv; "Check this plate" on key D; then a plan with a `hot` block, "Check this plate" on `hot` | stub `mr-sitting` argv `verify --plan <plan> --hand-back <hand-back> --key D`; after the 2-second watch W2-SI-07 with the command shown, not W2-SI-02; then argv `verify --plan <plan> --hand-back <hand-back> --hot`, with no `--closing-in` or `--closing-out` |
| w2_receive_warns | §W2-10 | a saved minted Create item with key D `verified no`; a Receive read of its card; then an item minted with a phone wallet and no closing result; then its result `fail` | W2-V-07 `Plate SEED D is not yet checked; Carol can check it with mr-sitting verify.` above the address; then W2-C-01 above the address; then W2-C-06; Receive is never blocked |
| w2_label_offer | §W2-11, mr-gui | after w2_mint_real: "Add root 1's label plate", then "Add the label plate"; then the same after a save, a reload and a new tip | T24's text shown first; second run with `root_label_set_id`; same set id and card; W2-L-03; step 6's kits are the second run's; after the reload the run uses `sitting.mint_at`'s `height`, `time` and `now`, and the card is the same |
| w2_hot_plan_block | §W2-12 | Example, phone wallet Yes, Alice, her seed, 24 words, plate on | I1 ends `hot B 24` / `hot-holder creator` / `hot-floor none` / `hot-taken C,D` / `hot-plate yes` / four `hot-path` lines; no `hot-seat`; W2-H-06 beside the plate tick, with `(seed B)` in it |
| w2_hot_brought_plan_block | §W2-12 | Example with Bob's seed Brought, phone wallet Yes, Bob, his seed | no Words select; W2-H-08 shown, W2-H-02 not; W2-H-06 without ` (seed <L>)`; I1 ends `hot ?` / `hot-holder cosigner1` / `hot-parent cosigner1 cosigner` / `hot-taken B,D` / `hot-plate yes` / four `hot-path` lines; no `hot-floor`, no `hot-floor-by-letter` |
| w2_hot_offer_list | §W2-12 | Example plus Dave Co-signer and Heir; then Bob's seed set to W2-S-00; then every seed of Alice, Bob and Dave set to W2-S-00 | "Whose" lists Alice, Bob, Dave; Dave's parent list holds his Co-signer seed only; then "Whose" lists Alice and Dave; then no "Phone wallet" section and no `hot` block in I1 |
| w2_hot_emergency_parent | §W2-12 | Example with an emergency key path for Alice; phone wallet Yes, Alice, her emergency key (letter E) | I1 ends `hot E 24` / `hot-holder creator-emergency` / `hot-floor none` / `hot-taken B,C,D`; `plan::parse` of the bytes succeeds (ST-PLAN-20); with a hand-back answering it, the request's `creator` role value lists `E` and ends `,hot`, and I8's `--keys` words are the emergency key's seats only |
| w2_hot_brought_request | §W2-12 | the plan of w2_hot_brought_plan_block; a hand-back answering it whose Bob key is `key K` and whose `hot K 24 0 educate` block follows (child letter E, free on this card; a fake api: `create` is not run) | request `hot_child "K:24"`, `hot_record ["K/24/0=educate"]`, `first_hot_child ["K"]`, Bob's role value lists `K` and ends `,hot`; the same plan with a hand-back with no `hot` block: W2-H-07, and Mint sends no `first_hot_child` |
| w2_hot_mint_real | §W2-12, mr-gui | Example with every seed drawn and Carol's seed on letter E (child 24/5's letter is D, and `create` refuses a hot child whose letter is a seat's: mr 5c4f5966 exits 1, `hot child 24/5's letter D is seat @<j>'s on this card`), phone wallet Yes (Alice, her seed, 24 words), so the plan has `hot-taken C,E`; a hand-back fixture answering that plan (keys B, C, E), written with `handback::write`, whose key B is seed B of `design/fixtures/w2-hot-vectors.txt` (fp 863fd901, its seat record REC0) with the `hot B 24 5 crash` block, the four `HOTKEY C5` records and `hot-parent-passphrase no`, other keys S4's example records (index 5, not the 0 a sitting would find: the vectors' hot keys are child 24/5's, and mr-gui does not re-check the index) | Mint with the real `api::create`: code 0, a card; its stdout holds exactly one backquoted span beginning `` `mr verify MR1_CARD `` that holds ` --hot-record `; the I8 built from that stdout has one `arg` per seat of key B after `--keys`, no `KEY_` word, the words `--hot-record` `B/24/5` and four `--hot-key` values, and no `--set-id` |
| w2_hot_request | §W2-12 | hand-back with `hot B 24 3 <word>` | request `hot_child "B:24"`, `hot_record ["B/24/3=<word>"]`, `hot_key` = I2's four, `hot_parent_fp` = key B's `fingerprint`, `first_hot_child ["B"]`, Alice's role value ends `,hot` |
| w2_hot_missing | §W2-12 | plan with `hot`, hand-back without; and a plan with `hot ?`, hand-back without | W2-H-03 with its one action "Make the card without a phone wallet" (no action to plan another sitting); with `hot ?`: W2-H-07; "without": W2-H-05, request has no `hot_*`; plan still current |
| w2_closing_files | §W2-12 | after a hot Mint (fake api whose stdout holds K16's line); then the closing-in folder made read-only before a hot Mint | I8 bytes equal fixture `closing-in-example.txt` (arg words in order, one `@0=` arg after `--keys` and no `KEY_` word, `-` after `--seeds`); W2-C-02; then I9 fixtures: `result pass` W2-C-05, `result fail` W2-C-06, another plan-id W2-C-04; read-only: W2-C-07 with the path and the OS error, W2-C-01 stays, "Write the closing file again" after the folder is writable writes the same bytes and shows W2-C-02; a fake api whose stdout holds no span beginning `` `mr verify MR1_CARD `` with ` --hot-record `, then one holding two: W2-C-08, no I8 at the closing-in path, W2-C-01 stays, no "Write the closing file again" |
| w2_closing_result_of_another_card | §W2-12 | a hot Mint; an I9 `result pass` whose `closing-in-sha256` is that I8's; then a Mint of another card (another I8); then the first card minted again | W2-C-05; then W2-C-09 with the path, W2-C-01 first, no spend or watch, the exchange not complete; then (the same I8 bytes) W2-C-05 |
| w2_spend_or_watch | §W2-13 | after W2-C-05 | W2-W-01; "Spend from this computer" disabled with W2-W-02; "Watch only" shows W2-W-03 with five radios, `BIP 86: <address>` … `BIP 44: <address>` and W2-W-06; choosing `BIP 84`: W2-W-04 `Watching the phone wallet: its first address matches BIP 84.`, draft `hot.use = "watch"`, `hot.account = 84`; W2-W-06: W2-W-05 |
| w2_draft_schema2 | §W2-15 | save after w2_handback_reads; load; load a schema-1 draft with typed records and a seed on letter A | the file's draft has `"schema": 2` and `sitting` with `plan` and `handback` equal to the bytes read and `exported_to` the folder; reload restores the hand-back and key fields; the schema-1 draft loads with every seed W2-S-00, its letters (A included) and key fields as saved, and saves as 2 |
| w2_texts_unique | §W2-17 | the texts module | every W2 text id once; each text equals §W2-17's cell |

**Fixture `plan-example.txt`** (row `w2_plan_bytes`): Example defaults (Alice Creator, Bob
Co-signer, Carol Heir; one refuge with a Multisig path of Alice and Bob and a Primary heir path
of Carol; seats @0 Alice, @1 Bob, @2 Carol), the path line fixture giving `typed @0 at
m/270028'/1'/0'`, `typed @1 at m/270028'/1'/1'`, `typed @2 at m/270028'/1'/2'`, export time
1790985704. Its plan-id is SHA-256 of the bytes below with `plan-id 00000000`, then
`1790985704`, first 8 hex digits (the gate recomputes it):

```text w2-plan-example
refugium-plan 1
network signet
plan-id 2290d2c2

root 1
letters B,D
person creator
role creator

key B
person creator
role creator
make grown root 1
seat @0 m/270028h/1h/0h

key C
person cosigner1
role cosigner
make draws
seat @1 m/270028h/1h/1h

key D
person heir1
role heir
make grown root 1
seat @2 m/270028h/1h/2h
```

**Coverage (spec sentence -> row).** §W2-1: w2_page_parts, w2_page_all_records. §W2-2:
w2_make_defaults, w2_cosigner_grown_warns, w2_grown_letter_a_disabled,
w2_letter_defaults_from_b, w2_brought_no_pills, w2_brought_letter_table, w2_brought_letter_moves,
w2_brought_letter_refused. §W2-3: w2_root_section,
w2_no_root_when_none_grown. §W2-4: w2_plate_count. §W2-5: w2_plan_bytes,
w2_plan_person_tokens, w2_export_refusals. §W2-6: w2_spawn_argv, w2_spawn_holds, w2_spawn_early_exit, w2_spawn_fallback,
w2_spawn_requires_matching_format_before_passing_plan, w2_not_linux_text, w2_export_twice. §W2-7: w2_handback_reads, w2_handback_refusals, w2_brought_letter_read,
w2_brought_letter_record_clash, w2_networked_warns, w2_handback_hot_parent_differs,
cx1205_rwa3_handback_cap_edge. §W2-8: w2_handback_reads, w2_mint_records_only. §W2-9: w2_stale_on_change,
w2_mint_request, w2_mint_real, w2_mint_records_only. §W2-10: w2_verified_no_warning,
w2_verify_code, w2_holder_word, w2_check_plate_spawns, w2_check_plate_other_file, w2_receive_warns. §W2-11:
w2_label_offer. §W2-12: w2_hot_plan_block, w2_hot_offer_list, w2_hot_request,
w2_hot_missing, w2_hot_brought_plan_block, w2_hot_emergency_parent, w2_hot_brought_request,
w2_hot_mint_real, w2_closing_files, w2_closing_result_of_another_card. §W2-13: w2_spend_or_watch. §W2-14:
w2_sitting_deleted. §W2-15: w2_draft_schema2. §W2-17: w2_texts_unique.

## W2-22 What the gate does not cover

`scripts/spec-gate-w2.sh` checks: (1) every durable cite resolves (file at the commit, lines
inside it); (2) every §W2-18 quote occurs, whitespace-normalised, in its cited lines; (3) every
§W2-19 symbol occurs in its cited lines; (4) every §W2-20 key occurs as a grammar line of its W1
file, every `create` flag as a field of mr-cli at 5c4f5966, every `mr-sitting` word in W1 §3.1;
(5) every W2 text id is defined once in §W2-17 and every id the text names is defined, and
every defined id is named outside the table; (6) every §W2-21 row has a non-empty Expected
cell, names are unique, every `w2_` name the text names is a row, and every row is in the
coverage paragraph; (7) STOP-1 … STOP-12 are each defined once in §W2-24 and every STOP the
text names is defined; (8) §W2-23's items are numbered 1, 2, … without a gap.
It does NOT check: that a text reads well or is the right decision; that a row's expected
output is achievable (the build's RED/GREEN does; `mr-sitting` and `plan::write` do not exist at
mr 5c4f5966); that the request fields of §W2-9 and §W2-12 mint (rows `w2_mint_real`,
`w2_hot_mint_real` at build); that `design/fixtures/w2-hot-vectors.txt` holds what its header says (the W2 r2
architect derived its values twice: mr-codec's probe and an independent BIP-85); that `x-terminal-emulator -e` takes a command and its arguments on
the stick's terminal (W3, FOLLOWUPS `w2-real-terminal-e`); that a terminal which exits 0 without running its command is
noticed; a terminal server's own environment; the K16 parentage line's exact words beyond its cited line;
cites to the coordinator status file (rulings are cited by number); that §W2-26's test list is
complete (the run before A1's RED commit is).

## W2-23 Build impact (each a FOLLOWUPS `owed-to-build` line, closed by its GREEN commit)

**Build order.** Phase D first (items 2-4; needs no pin move). Then item 1 when W1 build item 1
is on mr master. Then phase A (items 5-11, then 20), then phase B (items 12-13). Each phase is its own PR. Items 16-18 are
W1 (mnemonic-refugium) work: 16 before phase A's Mint with a grown emergency key, 17 before phase A's
spawn, 18 before phase B.

1. Pin: rw's mr-codec rev (K1) moves to the mr master commit holding `mr_codec::sitting::{plan,
   closing}` and `verify_code`; `Cargo.lock` with it; the miniscript patch stays equal to mr's
   (CLAUDE.md hazard).
2. Phase D: §W2-14's deletions, row `w2_sitting_deleted`.
3. Phase D: the CI steps of §W2-14 (`.github/workflows/ci.yml`), said in the PR description.
4. Phase D: the FOLLOWUPS closures of §W2-14 and S4R's superseded note (E-W2-6).
5. Phase A: step 4's page (§W2-1 … §W2-4), the seed model's `make` and the letter rules,
   rows `w2_page_*`, `w2_make_defaults`, `w2_cosigner_grown_warns`, `w2_grown_letter_a_disabled`,
   `w2_letter_defaults_from_b`, `w2_brought_no_pills`, `w2_root_section`,
   `w2_no_root_when_none_grown`, `w2_plate_count`.
6. Phase A: I1 export (§W2-5), rows `w2_plan_bytes`, `w2_plan_person_tokens`,
   `w2_export_refusals`.
7. Phase A: the spawn (§W2-6) in mr-gui (process spawning lives in mr-gui, not the pure model;
   the model holds the command text), rows `w2_spawn_argv`, `w2_spawn_holds`,
   `w2_spawn_early_exit`, `w2_spawn_fallback`, `w2_not_linux_text`.
8. Phase A: I2 read (§W2-7, §W2-8), rows `w2_handback_*`, `w2_brought_letter_read`,
   `w2_networked_warns`.
9. Phase A: Mint (§W2-9), rows `w2_stale_on_change`, `w2_mint_request`, `w2_mint_real`,
   `w2_mint_records_only`.
10. Phase A: `verified no` (§W2-10), rows `w2_verified_no_warning`, `w2_verify_code`,
    `w2_holder_word`, `w2_check_plate_spawns`, `w2_receive_warns`; label (§W2-11), row
    `w2_label_offer`.
11. Phase A: the draft schema 2 (§W2-15, E-W2-5), row `w2_draft_schema2`; texts module, row
    `w2_texts_unique`; the tests of §W2-26.
12. Phase B: phone wallet (§W2-12), rows `w2_hot_*`, `w2_closing_files`.
13. Phase B: spend or watch (§W2-13), row `w2_spend_or_watch`.
14. FOLLOWUPS `w2-hot-watch-balance` (open, phase "hot wallet"): watching the phone wallet's
    balance from the node; and `w2-hot-wallet-spend` (open): STOP-4's spend branch.
15. `design/TRACE_w2_mr_gui_sitting.md` with §W2-21's rows (rw has no TRACE file per spec today;
    this one is the build's index of its rows).
16. Prerequisite W1 small-fix (mnemonic-refugium, ST-PP-05 plus one test row; STOP-5, §W2-25 E-W2-9): W1
    ST-PP-05 asks a grown key its own passphrase also when the key is the root holder's grown emergency key
    (person `creator-emergency`), as it does the Creator's own grown key. B51's condition covers that key too.
    §W2-2's and §W2-5's behaviour is written as if this change exists.
17. W1 note erratum, §2.2 "Spawn environment (I6)" (STOP-8, B45), replacing that bullet: mr-gui starts
    `mr-sitting` under `env -i` with exactly `PATH` (its own, empty and relative entries removed), `TERM` (the
    terminal's), and `LANG` and `XDG_RUNTIME_DIR` when it has them, passed as arguments, so no `LD_PRELOAD` or
    similar is inherited; argv carries only public paths. The terminal is spawned with an emptied environment plus
    `PATH`, `HOME`, `LANG`, `XDG_RUNTIME_DIR` and, when set, `DISPLAY`, `WAYLAND_DISPLAY`, `XAUTHORITY`. A
    terminal that hands off to a running server runs in that server's environment, which mr-gui cannot empty
    (W3's terminal is one process). Why: the literal four cannot start any terminal (STOP-8 probes).
18. W1 (mnemonic-refugium; spec errata plus the unbuilt `mr-sitting` and I1 parser; one FOLLOWUPS
    `owed-to-build` line each): a brought parent's phone wallet seed is brought (§W2-12; B42 superseded).
    1. SPEC_mr_sitting §4.2 grammar: L240 becomes `hot <L> <12|24> | hot ?`; L245 (`hot-floor-by-letter`) is
       deleted; L244 becomes "(exactly when `hot <L>`)"; L242 is unchanged.
    2. SPEC_mr_sitting §4.3 item 5: unchanged.
    3. SPEC_mr_sitting §8.5, the `hot ?` path (replaces the ST-HOT-01 bullet and the `hot-floor-by-letter` and
       floor-15 bullets): ST-NAME-05, then ST-HOT-09 (`y`: ST-HOT-03, no `hot` block, no words asked; `n`: on;
       any other answer: ST-HOT-09 again), then ST-HOT-06 (words only, §8.2's rules; ms1: ST-BR-02); search
       `bip85_child(len, i)` of the parent with its passphrase from RAM, for i = 0 to 15 at the typed length,
       comparing entropy; no match: ST-HOT-07, then ST-HOT-06 again; a match whose letter is the parent's or
       taken: ST-HOT-08, then ST-HOT-06 again; found: ST-HOT-04, with I2 as today; an empty line at ST-HOT-06:
       ST-HOT-03, no `hot` block; no passphrase (B51).
    4. SPEC_mr_sitting §5, `hot` bullet: "the index chosen" becomes "the index chosen or, for `hot ?`, found".
    5. SPEC_mr_sitting §15 texts: delete ST-HOT-01, and
       - ST-HOT-06: `type <person>'s phone wallet seed: the 12 or 24 words of a BIP-85 child of seed <L> (index 0 to 15), on one line or several, then an empty line; an empty line alone makes no phone wallet. The card records it with no passphrase of its own:`
       - ST-HOT-07: `these words are not a BIP-85 child of seed <L> at index 0 to 15, with seed <L>'s passphrase as typed in this sitting: type them again, or an empty line for no phone wallet`
       - ST-HOT-08: `this is child <i> of seed <L> at <12 or 24> words, letter <C>, which seed <L> or another seed of this card has: it cannot be this card's phone wallet. Type another child, or an empty line for no phone wallet`
       - ST-HOT-03 (replacing the shipped text, Q17; STOP-9, §W2-25 E-W2-10): `no phone wallet in this sitting: the cold keys finish`
       - ST-HOT-09: `has seed <L> made a phone wallet for another card before? (y/n) n: this card records, as <person>'s word, that it never has; y: no phone wallet in this sitting`
    6. SPEC_mr_sitting §18 fixtures and rows: `plan-hotq.txt` is `hot ?` with no length or floor line; drop
       `plan-hotq15.txt` and rows `ms_sit_hot_brought_parent_warns` and `ms_sit_hot_floor15_by_letter`; new rows
       (vectors: rw `design/fixtures/w2-hot-vectors.txt`, signet test seeds, copied into mr's own fixtures: parent =
       its SEED B, fp 863fd901; child 24/5 = C5WORDS, child 24/1 = C1WORDS, seed Z = SEED Z): `ms_sit_hot_brought_child` (child
       24/5 `crash …` gives ST-HOT-04 `child 5 … letter D` and I2 `hot B 24 5 crash`),
       `ms_sit_hot_brought_not_child` (seed Z gives ST-HOT-07), `ms_sit_hot_brought_letter_taken` (child 24/1,
       letter B, gives ST-HOT-08), `ms_sit_hot_brought_none` (an empty line gives ST-HOT-03 and no `hot` block),
       each after `n` at ST-HOT-09; `ms_sit_hot_brought_made_before` (`y` at ST-HOT-09 gives ST-HOT-03, no
       ST-HOT-06, and no `hot` block).
    7. Note errata: B42 is superseded (Brian 2026-11-17); §2.4 Hot child row: "… or, for a brought parent, the
       child its holder brings, its index found in the sitting"; §2.11: no floor for a brought parent.
    8. mr `create`: none.
19. FOLLOWUPS `w2-real-terminal-e` (open, owed to W3): on the stick's image, a real `x-terminal-emulator -e
    /bin/sh -c '<script of §W2-6>' sh …` runs the script with its arguments as `execvp` would (Debian Policy
    §11.8.3); rows `w2_spawn_argv` and `w2_spawn_holds` stub the terminal.
20. Phase A: the brought seed's letter question (§W2-2 item 4, Brian 2026-11-18), rows
    `w2_brought_letter_table`, `w2_brought_letter_moves`, `w2_brought_letter_refused`; the draft's
    `known` (§W2-15).

## W2-24 STOPs (undecided; written to the recommendation, B45)

- **STOP-1 (B3, B5, B17 × shipped S5-6/S5-7; a seed made elsewhere).** Every ruling assumes the
  holders come to the sitting (the walk: Bob draws C, Dave brings his words). The shipped step 4
  lets a holder make a seed on their own signer and bring a key record (S5-6, S5-7). Options:
  (a) keep it as a fourth choice for a seed ("Made elsewhere"), I1 lists only sitting seeds;
  (b) every seed goes through the sitting, S5-6/S5-7 removed. Recommend (a): a co-signer who
  cannot travel keeps the shipped route (s5-direction pt 7, independence), and nothing shipped
  is removed without a ruling. Written to (a).
  **RULED (Brian 2026-11-17):** (a), as written.
- **STOP-2 (roots: how many, whose).** I1 allows several roots held by anyone; mr's root mode
  puts the root plate in the Creator's kit (mr spec L27973-27976). Options: (a) at most one root,
  root 1, the Creator's; (b) several roots, any holder. Recommend (a). Written to (a).
  **RULED (Brian 2026-11-17):** (a), as written.
- **STOP-3 (defaults of "How it is made").** W-walk-7 rules only the Co-signer's (drawn).
  Options: (a) Creator, emergency key, Heir grown from root 1 (one root plate stands in for the
  Creator's seeds; heirs get the second backup s5-direction pt 7 names; the fewest draws); (b)
  every seed drawn (no root unless chosen). Recommend (a). Written to (a).
  **RULED (Brian 2026-11-17):** (a), as written.
- **STOP-4 (W-walk-22 × no hot wallet in mr-gui).** "Spend from this computer" needs mr-gui's
  hot wallet (UI D13, §4.6.4's hot-seed field, signing), which is not built. Options: (a) show
  both choices, the spend one disabled with W2-W-02, and file the hot wallet as its own item;
  (b) W2 builds the hot wallet; (c) offer watch-only only. Recommend (a). Written to (a).
  **RULED (Brian 2026-11-17):** (a), as written.
- **STOP-5 (names in the public plan; the emergency key).** W-walk-8 wants "Root 1 (Alice,
  creator)" on mr-sitting's screens, but step-2 names are "kept only in the encrypted file"
  (Q5) and I1 and I2 are public files on a USB drive; step-2 names may also hold spaces, which
  I1 refuses. And the Creator's emergency key is a second seed of the same (person, role), which
  W1 ST-PLAN-19 refuses (Q6). Options: (a) I1 `person` = create's role token (`creator`,
  `heir1`), the emergency key `<token>-emergency`; (b) step-2 names in I1 (privacy cost; a name
  rule at export); (c) (a) for persons and a W1 change for the emergency key. Recommend (a).
  Written to (a). Consequence of (a): W1 ST-PP-05 asks a grown key its own passphrase only when
  its person is its root's; B51 allows only "a grown key whose role is `creator` and whose person
  is its root's holder". So the grown emergency key (`creator-emergency`) would get none; the
  ruling below adds it.
  **RULED (Brian 2026-11-17):** (a) stands, plus the grown emergency key (person `creator-emergency`) is asked its own passphrase like the Creator's own grown key, by a W1 change (§W2-23 item 16; §W2-25 E-W2-9).
- **STOP-6 (W-walk-19 public plate count).** The ruling asks the planning screen to count the
  public plates too, which mr computes only at Mint (S6-1 item 2). Options: (a) seed plates
  exact, public plates "listed at step 6", label "one more, optional" (W2-PC-01/02); (b) a
  count derived from S6's kit rules before Mint. Recommend (a). Written to (a).
  **RULED (Brian 2026-11-17):** (a), as written.
- **STOP-7 (phone wallet plate default).** I1 `hot-plate` has no ruled default. B43 P7 names
  its plate title. Recommend on (a plate, as every other seed). Written to on.
  **RULED (Brian 2026-11-17):** `hot-plate` default ON, with the hint W2-H-06 beside the tick.
- **STOP-8 (note §2.2 × a terminal needs a display; B45).** The note says the terminal is
  spawned with "an emptied environment plus `PATH`, `TERM`, `LANG`, `XDG_RUNTIME_DIR`" (Q7); a
  windowed terminal cannot open without `DISPLAY` or `WAYLAND_DISPLAY` (and `XAUTHORITY` on
  X11). Proposal: the terminal also gets those three; `mr-sitting` runs under `env -i` with
  exactly the note's four (§W2-6). No loader variable reaches either. Written to the proposal,
  because the literal text cannot start a terminal.
  **RULED (architect, Claude Opus 5.5 and Fable consult, merged by Claude Opus 5.5, 2026-11-17; Brian Q-A, Q-B):** the terminal also gets `HOME` and the window-system variables; `mr-sitting` runs under `env -i` with exactly the note's four, their values handed over by mr-gui as arguments; the window holds after `verify` or a failure (W2-SI-06); a 2-second exit watch; W2-SI-02 also shows the command and the "Copy the command" button (§W2-6). No loader variable reaches `mr-sitting`.
- **STOP-9 (B44 × a card without its phone wallet).** B44 says mr-gui "asks for another parent
  and a hot-only session". Options were (a) also offer "Make the card without a phone wallet";
  (b) only the hot-only sitting. **RULED (Brian 2026-11-17), replacing (a):** on hot-child
  exhaustion mr-gui offers only "Make the card without a phone wallet" (W2-H-03, W2-H-05);
  there is no phone-wallet-only sitting (§W2-25 E-W2-10).
- **STOP-10 (RS C3, taproot in Build my own).** S4 Q7 (not offered, PROVISIONAL) is unchanged;
  W2 needs no answer (the sitting's paths are the same for `wsh` and `tr`). Recommend: stays
  not offered until GUI Send spends taproot.
  **RULED (Brian 2026-11-17):** as recommended: taproot stays not offered.
- **STOP-11 (who may have a phone wallet; the emergency key as parent).** W-walk-4 limits the
  parent to the holder's own seeds; mr refuses a parent an heir lists (Q9). Options: (a)
  holders: the Creator and each Co-signer; parents: their Creator seed, emergency key or
  Co-signer seed; (b) as (a) without the emergency key. Recommend (a). Written to (a).
  **RULED (Brian 2026-11-17):** (a), as written.
- **STOP-12 (drafted wording).** Every W2 text of §W2-17 is drafted by this author, none
  approved by Brian; those a holder reads as a decision: W2-S-04 (W-walk-7's warning),
  W2-V-04 (W-walk-20's sentence, from Brian's example "Carol told me plate D matched at her
  kit"), W2-H-02 (W-walk-3), W2-H-03, W2-W-02, W2-HB-W1, W2-PC-01/02. Recommend as drafted, for
  the wording review. **RULED (Brian 2026-11-17):** W2-S-04, W2-PC-01, W2-PC-02, W2-HB-W1, W2-V-04 (and its
  hint), W2-H-02 and W2-W-02 approved verbatim; W2-H-03 is replaced by his text (STOP-9); W2-H-06, W2-H-07,
  W2-H-08, W2-SI-06 and W2-SI-07 are new approved texts.

## W2-25 Errata (rulings against shipped spec text; each with its justification)

- **E-W2-1 (UI D15, Q13; W1's E-UI-1, carried here).** After "Cold seeds are 24 words" add: "A
  seed a holder brings to a `mr-sitting` session may be 12 or 24 English words (or an ms1
  string); a 12-word one is asked create's one-time consent; `mr-sitting` creates only 24-word
  seeds." Justification: M8 amended (Brian: existing seeds may be 12 or 24 words), B44.
- **E-W2-2 (UI §4.6.3 item 3, Q14; W1's E-UI-2, its UI half).** "one seed may fill several
  seats" reads "one seed per (person, role); it fills every seat of that role". Justification:
  B13 ("ONE SEED PER ROLE"). The S4 half (Q20) is already S5's erratum S5-E4.
- **E-W2-3 (UI §8.3, Q15).** "Every seed is **made by its holder**, the creator's own included,
  outside Refugium" reads "Every seed is made by its holder, the creator's own included, in a
  `mr-sitting` session from the plan of step 4, or outside Refugium and brought as a key record
  (design/SPEC_w2_mr_gui_sitting.md)". Justification: B3 ("mr-gui builds the key-set PLAN …
  spawns the helper"), B5.
- **E-W2-4 (S5-0, Q16; S5-2's closing paragraph, Q1).** "Every seed is independent: grown seeds
  come in a later stage" reads "A seed is independent unless step 4 grows it from root 1 (W2)";
  S5-2's closing paragraph is W2-P-02. Justification: note §1.5 W2 ("which keys grow from which
  root"), B3.
- **E-W2-5 (SPEC_gui_save_load_v0, D-5 class table).** Gains the `sitting` rows of §W2-15
  (schema 2). Justification: B21/S2 hold (the rows are public), B3 (mr-gui keeps the plan).
- **E-W2-6 (S4R).** Gains at its top: "Superseded by B5: the Sitting build's secret screens are
  replaced by `mr-sitting` (W1); Part B was removed by W2 phase D." Justification: B5 ("REPLACE
  the Sitting build's secret screens with the separate helper").
- **E-W2-7 (S5-4 "Defaults", Q4).** "starts on the first letter, from A" reads "from B" for
  Build my own (the stage with roots has come). Justification: S5-4's own deferral (Q4) and the
  W-14 note's rule it cites; W1 ST-PLAN-W1 (A is a root's letter).
- **E-W2-8 (UI §4.6.4 "Making it", Q22).** Before "On the parent's signer" add "In Build my own,
  in the `mr-sitting` session, whose screen shows the words (W2); otherwise". Justification: M12
  ("the hot seed is shown on mr-sitting's screen").
- **E-W2-9 (B51; W1 ST-PP-05; STOP-5).** B51 allows a grown key its own passphrase only for "a grown key whose
  role is `creator` and whose person is its root's holder". Erratum: the root holder's grown emergency key
  (person `creator-emergency`) is asked its own passphrase too, like the Creator's own grown key (W1 change,
  §W2-23 item 16). Justification: the Creator's own key; B51's reason, that the Creator can always load heirs'
  seeds, does not apply.
- **E-W2-10 (B44, W1 ST-HOT-03 and its quote Q17).** B44 says mr-gui "asks for another parent and a hot-only
  session". Erratum: when the sitting makes no phone wallet, mr-gui offers only "Make the card without a phone
  wallet"; there is no phone-wallet-only sitting, and W1's ST-HOT-03 loses its clause about asking for another
  of the person's seeds (§W2-23 item 18). Justification: on a first card all 16 indexes are open, exhaustion odds
  are (t/16)^16 (about 1 in 7 million at 6 seeds); the cold keys are complete; minimize-user-work and build cost
  (B45 permits).
- **E-W2-11 (B42, Q2 ruling; §W2-12).** B42 (a brought parent warns, a floor derived in the sitting) is
  superseded: a brought parent's phone wallet seed is brought and its index found in the sitting; W1's ST-HOT-01
  and `hot-floor-by-letter` go (§W2-23 item 18). Justification: Brian 2026-11-17 (the Q2 ruling of the architect
  consult: the record is true by construction, and `create` takes no change).

## W2-26 Existing tests and goldens that change

- Deleted with phase D: `crates/mr-gui/tests/sitting_build.rs`, `sitting_root.rs`,
  `sitting_screen.rs` (their rows go with the Sitting build).
- `crates/refugium-view/tests/create_menu.rs`: `s5_page_parts_order` (headings of §W2-1 with
  defaults), `s5_order_explanation` (W2-P-02), `s5_make_commands` and `s5_record_command`
  (record seeds only: their setup sets every seed to W2-S-00), `s5_letter_help`,
  `s5_role_values`, `s5_shared_letter_refused`, `s5p_too_many_seeds` (letters from B);
  `crates/mr-gui/tests/create_menu_behaviour.rs`: `s5_seeds_page_on_screen`,
  `s5p_seed_block_on_screen` (the new sections).
- **Class rule** for every other Build my own test in `crates/refugium-view/tests/` and
  `crates/mr-gui/tests/`: a test that types key records keeps doing so after its setup sets
  every seed to W2-S-00 with one new support helper (`records_everywhere`, in
  `tests/support/`); a test whose expected letters, seat map or role values come from S5-4's
  defaults reads them shifted by E-W2-7 (A -> B, B -> C, …, the first free from B). The plan
  lists each such test by name from one run of both suites with A1's model in place, made before A1's RED commit (a RED stub fails none); a test that changes outside
  these classes is a miss of this list (STOP and report, never edit the test to pass).
- `crates/refugium-view/tests/save_file.rs`: a written Create draft carries `"schema": 2`.
- Preset entry tests: unchanged (W2 changes Build my own only).
- Screenshot goldens: unchanged (they draw no Create round screen, S4-12).

## W2-27 Rulings and walk rows against shipped spec text (one line each)

B1 v1 product: no spec text affected. B2 network refusal: W1's texts; no rw text. B3 plan flow:
UI §8.3 (E-W2-3), S5-0 (E-W2-4). B4 clipboard: none. B5 replace Sitting: S4R (E-W2-6), phase D.
B6 distro idea: none. B7 USB to SeedHammer: none. B8 engrave and node on the distro: none. B9
satellite: none. B10 BOOTSEL: none. B11 pruned node: none. B12 order: none. B13 one seed per role:
UI §4.6.3 item 3 (E-W2-2); S4 already S5-E4. B14 separate binary: none. B15 remove `mr root`: none
in rw (mr-gui runs neither). B16 `mr child` moves: none in rw. B17 hand-back drives create: none
(§W2-9 composes it). B18 hand-checkable dice: none (W1's screens). B19 both dice methods: none.
B20 passphrases with stored check: none (I2 fingerprints, W1). B21 screen and RAM file: none.
B22 verification required: none (W2 shows `verified no`, §W2-10). B23 gift excised: none in rw
(DN is W1's E-DN-1). B24 name `mr-sitting`: none. B25 umbrella note: none. B26 name
refugium-os: none. B27 mr workspace: none. B28 order of asking: none. B29 grown passphrase: none
in rw (narrowed by B51). B30 `--root-record`: none (§W2-9 uses it). B31 engrave in session: none.
B32 separate images: none. B33 two images: none. B34 stick detection: none. B35 TUI form: none.
B36 stick markers: none. B37 `hot-parent-passphrase`: none (§W2-12 uses it). B38 `verify`
subcommand: none (§W2-10 spawns it). B39 label after create: none in rw (§W2-11). B40 identify
by content: none. B41 holders check their kits: none (W2-V-04). B42 brought parent warns: superseded
(E-W2-11; W1's ST-HOT-01 goes). B43 plate titles, P9 code: none (§W2-10 uses P9). B44 kit passphrase wording,
12-word consent, hot-floor, closing check: UI D15 (E-W2-1); §W2-12; E-W2-10. B45 raise as STOP: STOP-8.
B46-B50 W1 phase 0: none in rw. B51 narrowed B29: E-W2-9 (the emergency key; mr-gui asks no passphrase, §W2-16). B52
`root` split: none.
M1 subcommands: none. M2 file names: none (W2 names its files, §W2-6). M3 test networks warn:
none. M4 re-test: none. M5 mainnet override: none. M6 skip with acknowledgement, mint with
warning: none (§W2-10). M7 see B29. M8 brought 12/24: UI D15 (E-W2-1). M9 signer check at
registration: none (not reached in this round: UI §8.3 steps 6-9 are disabled). M10 see B30.
M11 see B31. M12 hot seed on mr-sitting's screen: UI §4.6.4 (E-W2-8). M13 Linux only: none
(§W2-6 text). M14 logging terminals: none. M15 ship beside `mr`: none. M16 see B32. M17 pills:
none.
W-walk-1 floor is the holder's word: none (W1's text). W-walk-2 one phone wallet: none.
W-walk-3 0 or 1 now: none (§W2-12, W2-H-01, W2-H-02). W-walk-4 own seeds only: none (§W2-12).
W-walk-5 no length for brought: none. W-walk-6 role refused at export: none (§W2-5 refusal 2).
W-walk-7 grown co-signer warns: none (§W2-2 item 3). W-walk-8 names on screens: none in rw
(STOP-5). W-walk-9 method asked: none. W-walk-10, 11 dice keys: none. W-walk-12 passphrase
prompts: none. W-walk-13 brought first: none. W-walk-14 engrave then check: none. W-walk-15 wrong
plate: none. W-walk-16 Receive warns: none (§W2-10 Receive). W-walk-17 label text: none in rw.
W-walk-18 label any time: none (§W2-11). W-walk-19 plate count: none (§W2-4, STOP-6). W-walk-20
holder's word: none (§W2-10). W-walk-21 failed check wording: none (W2-V-04's hint). W-walk-22
spend or watch, W2 half: none (§W2-13, STOP-4).
Brian 2026-11-18, the brought seed's letter table (mr-sitting walk divergence 4): §W2-2 item 4 (W2-S-08 to
W2-S-16), §W2-7, §W2-9, §W2-15; W1 unchanged (`key ?` stays; ST-BR-07 is the backstop).

## W2-28 The offline approval: chain reference, retained approval, creator photo, edits (Brian 2026-12-06; rw#257 review s1 C1, I1-I4)

The desktop Mint warns about catalog deadlines less than 144 blocks ahead.
On the offline route the sitting gives the deadline warning. The approval screen
does not promise that the deadline is far enough away.

This section covers the offline-sitting approval (`refugium-offline-sitting-1`), which no earlier
section of this spec describes. Where it differs from W2-10 or W2-9, this section rules.

1. **Chain reference at approval.** When this computer's own node is synced on the wallet's
   network, the guide fills the approval's block height and median time past from it, and the
   approval records `"tip_source": "node"`. Otherwise the creator types both and the approval records
   `"tip_source": "typed"`, with the synced node's `node_height` and `node_median_time` beside
   them when a node was synced. The review shows the height and the median time past as a UTC
   date and time, with their source ("taken from this computer's synced node", "typed by you"),
   never as raw seconds. With no synced node the review says that no node checked the values.
2. **Typing doubt.** A typed pair that differs from a synced node's tip is not believed
   silently. The desktop asks "Is this a typing mistake?" and shows both pairs as dates, when (a) the
   typed height is below the node's, (b) the typed date is before the node's, or (c) the height and
   the date disagree by more than max(144 blocks, 20%), counting about one block per 10 minutes
   (expected blocks = (typed time - node time) / 600; tolerance = max(144, expected / 5)). The
   creator corrects the values, or presses "These values are right"; the approval then records
   `"typing_confirmed": true`. A pair that fits the node is taken without asking. A forged
   `tip_source`, or a doubtful pair without `typing_confirmed`, is refused offline, because the
   offline side rebuilds the approval byte for byte.
3. **A retained approval keeps its tip and locks.** A re-approval pre-fills the approved height
   and median time, never the node's newer tip. `preview_offline_sitting` and `approve` refuse any
   other tip, naming the approved one. The only way to another tip is the explicit action
   "Set this approval aside", which keeps the approval in the draft (`offline_superseded`) and
   shows a LOUD notice. When a new approval is previewed, the notice names each absolute lock
   (old becomes new), the two chain references, and that backups already made from the earlier
   approval cannot be imported into the new wallet. "Keep the earlier approval" takes the action
   back while no new approval is accepted and the plan was not exported again. Nothing prompts
   the creator to take the action.
4. **Edits at steps 1 to 4 keep a launched approval that is not imported.** `changed` no
   longer deletes it. The import refuses with "The local wallet settings changed after approval."
   until the edit is undone; a preview or approval refuses with "The wallet settings changed
   after the approval was made. Undo the change to use that approval again, or set the approval
   aside first; backups already made from it could then not be imported." Export of a changed plan
   is refused with the same advice while the approval is pending; an unchanged plan exports as
   before. While the settings differ from the approval by the import's test (its configuration
   and consents, with the other-cards tick and the id counters taken from the approval, so an
   added and removed person, refuge or path is undone), step 5 does not open and the seat step's
   "Continue to Sitting" is disabled with the preview's text above as its reason, before the
   other-cards reason (architect 2026-12-11). A new approval needs the explicit action of item 3.
5. **The creator photo is its own status.** A verified creator recovery photo (the receipt of
   W2-10's creator check) shows "Creator recovery photo verified" and marks no plate: W2-V-01 and
   Receive's W2-V-07 stay for every plate not read back by a verify code or the holder's word.
   After a verified photo the desktop asks once "do you also want to verify another backup, such as
   the engraved plate set?"; the answer is kept in the draft (`photo_offer`: `yes` or `no`) and a no
   is not asked again for that card. The photo and its answer go when the card goes. A drafted
   plate state `sheet` of an earlier build is dropped on load.
6. **A preset heir's deadline** (the editable "Earliest spending block at Origin") is checked like
   the custom path's Not before: refused when it is not at least 1 block past the tip (65,535
   blocks for a secondary heir), at Mint and at the offline approval, with "Spending path <n> of
   <refuge>: its earliest spending block <h> must be after the current block <tip>. Pick a later
   block." A deadline from that floor up to 143 blocks past the tip is allowed with a LOUD
   `warning: ` line on the Mint (about a day). The custom path's upper bound does not apply: a
   preset's deadline is a block height, not a count.

Rows: `retained_offline_approval_keeps_its_tip_and_locks`, `retained_offline_approval_changes_only_by_the_explicit_action`,
`set_aside_offline_approval_can_be_kept`, `nothing_to_set_aside_without_a_pending_approval`,
`typed_height_below_the_node_asks_if_it_is_a_typing_mistake`, `typed_date_before_the_node_asks_if_it_is_a_typing_mistake`,
`typed_height_and_date_that_disagree_ask_if_it_is_a_typing_mistake`, `typed_values_that_fit_the_node_do_not_ask`,
`approval_records_where_the_chain_reference_came_from`, `edit_after_offline_approval_does_not_silently_drop_it`,
`edit_after_offline_approval_refuses_the_import_until_it_is_undone`, `edit_after_offline_approval_needs_the_explicit_action_for_a_new_one`,
`edit_after_offline_approval_closes_step_5_with_the_reason`, `other_cards_tick_after_offline_approval_keeps_step_5`,
`held_offline_approval_untick_names_the_other_cards_question`, `add_and_remove_a_person_after_offline_approval_is_undone`,
`creator_photo_status_asks_once_for_another_backup_check`, `creator_photo_receipt_clears_only_the_matching_wallet_recovery_prompts`
(all `crates/refugium-view/tests/w2_sitting.rs`); `catalog_heir_deadline_at_or_below_the_tip_is_refused`,
`catalog_heir_deadline_within_144_blocks_of_the_tip_warns`, `catalog_heir_deadline_at_the_tip_is_refused_at_the_offline_approval`,
`walkthrough_catalog_edit_keeps_the_offline_approval_and_refuses_a_new_one` (`crates/refugium-view/tests/create_menu.rs`); `brought_after_approval_closes_step_5_until_undone` (`crates/mr-gui/tests/w2_sitting_wiring.rs`).
