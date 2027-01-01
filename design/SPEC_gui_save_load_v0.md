# SPEC mr-gui save/load v0: Create and Restore work in one encrypted save file

Status: draft 1 for review (spec round 1). Branch `spec/gui-save-load-v0`, base origin/main
9edc220. Binding sources: Brian's live walk of 2026-11-07 (coordinator
`journeys/walk-save-load-2026-11-07.md`, steps 1 to 7 and its SCOPE section) and the
architect's ruling (coordinator `agent-reports/architect-gui-save-load-v0.md`), binding
except where the walk overrides it. Citations come from the recon (coordinator
`agent-reports/recon-gui-save-load.md`). Points neither source decides were ruled by the
architect (`design/agent-reports/architect-saveload-spec-stops.md`); texts neither source
gives stand as written and are on the wording-review list (§SL-19). The gate is
`scripts/spec-saveload-gate.sh` (§SL-20).

## SL-0 Form, scope and terms

**Form.** A new spec file, not an edit of SPEC_ui. SPEC_ui §10.3 describes the profile
file plan A5 would build; this file specifies its first version, v0, and the errata
(§SL-15) say which SPEC_ui and plan lines it changes. When phase 1's build lands, SPEC_ui
§10.3 gets one pointer line (§SL-18 item 1).

**What v0 does.** The holder can save the work typed into Create (and, from phase 4,
Restore) to a file they name, encrypted under a password they choose, and open it again in
a later session. The file is the container of the deniable-file idea with only tier 1 used
(architect §2: one format serving both). Slot 1 is kept for tier 2 (SL-E42, SL-E46), so a
later version adds it without another change of the layout.

**What v0 does not do.** No hidden tiers, no second password, no seed or other secret in
the file (the hot seed is out, architect §4), no auto-lock, no locked memory arena and no
dump controls (those are plan A5b, due when a secret first enters the file, §SL-15
SL-E3). The scan record and the remembered cookie files stay where they are (architect §4).

**Terms.**
- **Save file**: a file this spec's format writes. **The open file**: the save file this
  window opened or created, whose key it holds.
- **Item**: one piece of saved work in a save file. Kinds: **Create draft** (Create's
  inputs before Mint), **Restore draft** (Restore's inputs, phase 4) and **finished
  setup** (what a Mint or a finished Restore leaves, phases 4 and 5).
- **The open item**: the item whose work this window shows and saves.
- **Create has input**: step 1 of Create has a card chosen (a preset, or Build my own).
  Every other Create input follows that choice. **Restore has input**: any of Restore's
  card, digest, plate or seat-check fields is not empty.
- **The draft's steps**: the steps before "Check and mint": steps 1 to 3 of the preset
  entry ("Setup", "People and roles", "Seeds and keys") and steps 1 to 4 of Build my own.
  The walk's "wizard inputs, steps 1-3" (at coordinator/journeys/walk-save-load-2026-11-07.md:L8 "wizard inputs, steps 1-3")
  names the preset entry's numbering; Build my own's step 3 (the plane) is one more step
  before Check and mint. Brian's reason, "like input public key" (at coordinator/journeys/walk-save-load-2026-11-07.md:L18 "input public key"),
  is a "Seeds and keys" field, so that step's key fields are draft inputs.

**Citation form** (the gate resolves each): `(at <path>:L<n> "<quote>")` or with a range
`L<n>-L<m>`; `<path>@<rev>` reads the path at that git revision of this repository; a
path starting `coordinator/` is a file of the coordinator directory.

## SL-1 Phases

Brian's scope: "implement basic functionality first" (at coordinator/journeys/walk-save-load-2026-11-07.md:L75 "implement basic functionality first").
Each phase is one build step, with its own acceptance rows (the TRACE rows of that phase,
§SL-14). A phase builds only on the phases before it.

| Phase | Name | Adds |
|---|---|---|
| 1 | Core | The v0 file format; Save and "Open saved work" for one Create draft; the password typed twice; every refusal of §SL-4 to §SL-7; autosave after the first save; the unsaved notes and the close question; atomic writes; the file lock |
| 2 | Last file | The Open dialog starts at the last file used (gone: SL-E48) |
| 3 | Item list | The list after unlock of a file an earlier version saved with several items (read only; §SL-9); Close, which closes the file; New, Save as and the file line (SL-E38); Delete on draft rows |
| 4 | Restore draft | Save on Restore's screens; the Restore draft; a finished Restore becomes a finished setup |
| 5 | Mint replaces draft | The warning before a Mint with no open file; the question after it; the Create draft becomes a finished setup |
| 6 | Synced folder | The warning when the Save dialog's folder looks synced |
| 7 | Weak password | The weak-password warning in the Save dialog |

## SL-2 The file format, version 0 (phase 1)

The layout, keys and seals are the architect's (at coordinator/agent-reports/architect-gui-save-load-v0.md:L33 "No magic, no visible version, no length field").
Every byte of a save file is CSPRNG output or ciphertext.

**Layout.** A save file is exactly 4,194,336 bytes, the same for every v0 file:

| Offset | Size | Content |
|---|---|---|
| 0 | 32 | salt, from the OS CSPRNG at creation, never rewritten |
| 32 | 1,048,576 | slot 0 (tier 1) |
| 1,048,608 | 3 × 1,048,576 | slots 1 to 3, slot n at 32 + n × 1,048,576: CSPRNG fill, written only at creation (SL-E42, SL-E43) |

Each slot is a wrap block of 168 bytes (nonce 24, ciphertext 128, tag 16) and then a body
(nonce 24, ciphertext, tag 16). The body plaintext of every slot is
1,048,368 bytes, so all slots have one size (SL-E42).

**Key derivation.** Argon2id (version 0x13) of the password's UTF-8 bytes after Unicode NFKD normalization
(as BIP-39 does for its passphrase), with the salt,
associated data `refugium-wallet-file` (20 ASCII bytes) followed by the version byte 0x00,
memory 262,144 KiB (256 MiB), 3 passes, 1 lane, output 40 bytes. P is the first 32 bytes;
the last 8 bytes are not used (SL-E44). The
parameters are fixed per format version and stored nowhere in the file (architect §1):
phase 1's build keeps the memory and raises the passes until one unlock of the release build takes at least 1 s on the reference machine (an Intel Core i7-13700K under Linux x86_64, otherwise idle; plan A5a's benchmark), so at least 1 s on the slowest supported machine too, and the values are frozen when v0 ships. A later version with new parameters is a new format version.

**Seals.** XChaCha20-Poly1305, with a fresh 24-byte nonce from the OS CSPRNG at every seal.
The associated data of every seal is `refugium-wallet-file`, the version byte 0x00, the slot
index as a little-endian u16, the part byte (0x00 wrap, 0x01 body) and the 32-byte salt, so
a slot cannot be moved to another place or another file.

**Keys.** At creation, K1 is 32 bytes from the OS CSPRNG. Slot 0's wrap plaintext (128
bytes) is K1, then 64 zero bytes, then two little-endian u16 zeros, then 28 zero bytes. The
wrap is sealed under P; the body is sealed under K1. The password is never the body key.

**Opening.** Opening runs the key derivation once for each format version this build
supports (v0 only), then always tries both slot 0's wrap and slot 1's wrap (SL-E44), so
the work is the same for any password. The open succeeds only when slot 0's wrap and then
slot 0's body authenticate. Any other result (a wrong password, a damaged file, a file of
the wrong size, a file this format did not write) is one failure, shown with one text
(§SL-5).

**Body.** The body plaintext is a little-endian u32 length L, then L bytes of records,
then zero bytes to the fixed size. A record is kind (u16 LE), home tier (u8), length (u32
LE) and that many bytes. Records after an item record belong to that item, up to the next
item record. A record of a kind this build does not know is kept byte for byte, in its
place, on every save. Any new form of a known record gets a new kind number, and every reader refuses a
form that it does not know: it never reads a part of it or guesses. Phase 1's kinds:

| Kind | Name | Home tier | Bytes |
|---|---|---|---|
| 0x0001 | item | 1 | item id (16 bytes from the OS CSPRNG at the item's first save), item kind (u8: 1 Create draft, 2 Restore draft, 3 finished setup), saved at (u64 LE, Unix seconds) |
| 0x0002 | Create draft | 2 | the draft (§SL-4 "What a Create draft holds"), UTF-8 JSON whose schema the plan fixes, with a schema number |

The Create draft's home tier is 2 because a draft reveals the setup's policy (at coordinator/journeys/walk-save-load-2026-11-07.md:L8 "home tier 2, reveals policy"). A record's home tier is that number and nothing else: a record of every kind of this spec stands in slot 0, home tier 2 included, and has nothing to do with the tier 2 of SL-E46.

**Writing.** A save reads the whole open file, refuses unless it is 4,194,336 bytes long and
its salt is the salt it was opened with (§SL-7 "Changed"), seals slot 0's body again with a
fresh nonce, leaves every other byte as it read it, writes the result to `<file name>.tmp`
beside it, flushes it, renames it over the file, and flushes the folder (Unix), in the order the scan
record does (at crates/refugium-view/src/restore/scan_record.rs:L526-L545 "File::create(&tmp)").
The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension), once the name's trailing dots and spaces are dropped (Windows drops them itself, so `w.dat.` and `w.dat` are one file there); the `.lock` name below is made the same way.
A save never writes bytes outside [32, 1,048,608) differently from the bytes it read.
The `.tmp` is created new, so an entry already at its name is never written through and never removed: any entry there (a regular file, which may be the holder's own, a symbolic link, a folder) fails the save with T17b (§SL-7 "In the way") and is left as it is. Only `last-save-path` (§SL-8), in the app-data folder, removes a regular file left at its `.tmp` and creates the `.tmp` once more.
On Unix the `.tmp` is created with mode 0600 (the umask can only narrow it), so a save file is 0600 after every save, and a wider mode the holder gave it is not kept; on Windows the `.tmp` takes the folder's default permissions.

**Creating.** A new save file's 4,194,336 bytes come from the OS CSPRNG; then the salt is
kept, K1 is made, slot 0's wrap and body are sealed, and the file is written as above
(`.tmp`, flush, rename). Creation never replaces an existing file (§SL-4, T6); another window cannot race it, since a first save holds `<name>.lock` from before its last check to after its rename (§SL-4).

**The lock.** While a window has a save file open it holds an exclusive OS advisory lock on
`<file name>.lock` beside it (created when missing, with mode 0600 on Unix, empty, never deleted), taken with the
lock call the scan record uses (at crates/refugium-view/src/restore/lock_diag.rs:L307 "std's `try_lock`").
The OS releases it when the window closes or the process ends, a crash included, so a lock
is never stale. The lock is on a separate file because each save renames a new file into
place. No log line, recent-files entry or OS recent-document registration names a save
file (architect §7).
A path that is itself a symbolic link is resolved once, when the file is opened: the lock, every read, the `.tmp` and the rename are beside the file it names, and every text that names the open file names that file.

**Secrets in memory (warned, proceeding).** The password is dropped (zeroized) when its
key derivation ends; P is zeroized after the wraps are tried; K1 is zeroized when the open
file is closed. The password fields are masked stock text fields: SPEC_ui §10.1's secret
widget does not exist yet (§SL-15 SL-E15). By Brian's standing rule (2026-11-07) a conflict
with a secret rule is warned and v0 proceeds, assuming an offline computer (§SL-18 item 8).

**A private key in a file.** A file that holds a whole private key with a right checksum (a WIF key or an extended private key, rule (2) of `SPEC_ui_refugium_wallet.md` 4.6.1), in any item, record or name, is not opened. It is closed as it was, and the Open dialog shows: "This file holds a private key. Refugium Wallet never takes one, so it does not open this file, and nothing in it has changed. Whoever has the file and its password can read the key. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual)." Opening never writes. The writer asks the same question: a first save, or a later change of any kind, that would put such a key in a file is not written, and shows: "Not saved: your work holds a private key, and Refugium Wallet never writes one to a file. Take the key out and save again. If it comes from one of your seeds, treat that seed as exposed: before any deposit, make a new seed for its seat; if the Refugium holds coins, plan a move (Recovery manual)." A key that is cut short or mistyped, which a field refuses (rule (1)), does not by itself refuse a file; in such a file a Restore item with one in a field does not load (T14), and a Create key field with one opens empty with RS-04.

## SL-3 The dialogs and where files live (phase 1)

**One dialog form.** Save and Open use the in-app dialog of PMD-4 (at design/IMPLEMENTATION_PLAN_mr_gui_v1.md:L4386 "a path field with the default name in the home directory")
with no file-dialog crate, so no OS recent-documents list is ever touched (walk step 2,
at coordinator/journeys/walk-save-load-2026-11-07.md:L30-L31 "mr-gui never registers the file in OS recent documents").

**The starting folder.** Both dialogs' path fields start with the app-data folder, the
scan record's `config_dir()` (at crates/refugium-view/src/restore/scan_record.rs:L616 "pub fn config_dir"),
followed by the path separator and no file name. Where `config_dir()` gives none, they
start with the home directory and the separator.

**The name.** The holder names the file: there is no default name (walk step 2, at coordinator/journeys/walk-save-load-2026-11-07.md:L29 "holder names the file").
Any name is accepted; no extension is added. The path is used as typed (a relative path
is relative to the home directory).

**Folders.** Save creates the app-data folder when the path's folder is the app-data
folder and it does not exist; it creates no other folder.

## SL-4 Save (phase 1)

**The control.** Every Create screen shows a **Save** button in the header, left of "Back to
start", with a line under it (the save line). Its accessible name is "Save".
Save is allowed on any step, complete or not, and with any refusal showing (walk step 1
(iii), at coordinator/journeys/walk-save-load-2026-11-07.md:L16 "Save while a step is incomplete or shows a refusal: DEFAULT = allowed").

**What a Create draft holds.** Every value the holder entered or picked on the draft's
steps (§SL-0): the entry and step 1's choices (preset, slot table and its rows, Manual
template), the detail level, the people and roles, the plane's refuges and paths, the
seed letters, every key field's text, the first-word ticks and the other-cards tick; and
the step shown. It holds no Mint result, no consent tick, no mr call's result, and no open
editor, picker or "Show details" state ("inputs, not full GUI state", at coordinator/journeys/walk-save-load-2026-11-07.md:L7 "save **inputs, not full GUI state**").
It records the network (Signet this round).

**The save line**, in the hint role, not a selectable block:
- No open file and Create has input: T1 "Not saved yet. Save once to turn on autosave." (walk
  step 4, at coordinator/journeys/walk-save-load-2026-11-07.md:L57-L58 "Not saved yet. Save once to turn on autosave."). It is a warning and
  blocks nothing.
- No open file and Create has no input: nothing.
- An open file whose last save wrote: T2 "Autosave is on: <file name>." (the file name
  only, not its folder).
- An open file whose last save failed: that failure's text (§SL-7).
- No open file because a save ended in T20 (§SL-7), until a save succeeds or Create has no
  input: T20, in place of T1.

**The first Save** (no open file). Pressing Save opens the Save dialog, a modal over the
screen:
1. The field "Save to" (the path, §SL-3), then the fields "Password" and "Password again",
   masked, each exposed to assistive technology as its label and ", hidden" without its
   value (SPEC_ui §10.1).
2. Under the password fields, T3 "Forgetting this password loses the work saved in this file, never funds: your plates restore every Refugium." (SPEC_ui §10.3's
   passphrase text without its spending-wallet sentence; this round has no spending
   wallet).
3. Buttons "Save" (primary) and "Go back". "Save" is disabled while "Save to" names no file
   (it is empty or ends with a separator); its reason line then reads T4 "Name the file."
   An empty password is allowed: it is the shortest weak password, warned in phase 7 and
   never refused (walk step 2 (a), at coordinator/journeys/walk-save-load-2026-11-07.md:L22 "Weak or short password: WARNING everywhere").

Pressing the dialog's "Save" checks, in this order, and stops at the first that fails:
1. The two password fields differ: T5 "The two passwords differ. Type the password again in
   both fields." in the dialog's message line; both password fields are cleared (walk step
   2 (b)); the path stays.
2. The name ends with `.tmp` or `.lock`, or the path is in the app-data folder and its name
   is `last-save-path` or `cookie-paths` or `scan-records` or begins `scan-records.` (names compared without case; the path's folder and the app-data folder compared after resolving `.`, `..` and symbolic links where they exist; on Windows a name's trailing dots and spaces are dropped first): T6b "Refugium Wallet uses that name for its own files. Choose another name." Nothing is written.
3. A file exists at the path: T6 "That file exists: open it, or choose another name" (walk
   step 2, at coordinator/journeys/walk-save-load-2026-11-07.md:L30 "That file exists: open it, or choose another name"); nothing is written, and both
   password fields keep their text.
4. Otherwise the dialog shows T7 "Saving…" with its buttons disabled, takes the lock (held by another window: T11 in the dialog's message line, nothing written), runs the key derivation, checks again that no file exists at the path (one does: T6, the lock released, nothing written) and creates the file (§SL-2). On success the dialog closes, the file
   is the open file, the Create draft is its one item, and the save line reads T2. On a
   write or lock failure the dialog stays open with §SL-7's text in its message line and
   nothing is the open file; a partly written `.tmp` is removed.

A save file is never written over: choosing an existing file's name is refused, never
replaced, and the holder who forgot a file's password saves under a new name (walk step 2,
at coordinator/journeys/walk-save-load-2026-11-07.md:L32-L33 "forgotten password -> save under a new name").

**Save as (SL-E38).** While a file is open the header shows "Save as…" between Save and Close, on Create and Restore. It opens this dialog with the same fields and checks (T4 to T7, T6b, T25 to T27), with T38 "Save your work as a new file, with its own password. <file name> closes and stays as it is." as its first line. The new file's one item is the open item as the next save would leave it, kind and every record byte for byte (unknown kinds and the name record included), computed in memory; or, when the work cannot go into the open file (§SL-10, §SL-11, §SL-9 "A file that holds several items"), what a first save of the work writes. On success the old file is closed first (its lock released, K1 zeroized) and never written, and the new file is the open file; a failure leaves the dialog up with its text and the old file open and unchanged; an existing name is T6. While a save runs, "Save as…" waits for it. The header "Save" opens this dialog whenever the work cannot go into the open file, and in a read-only file always.

"Go back" closes the dialog and writes nothing; the save line keeps T1 and the close
question stays armed (walk step 2 (d), at coordinator/journeys/walk-save-load-2026-11-07.md:L25 "Cancel the password prompt: nothing saved, unsaved warning stays armed").

**Later saves and autosave.** After the first save in a session the window holds K1, and no
save asks anything again (at coordinator/journeys/walk-save-load-2026-11-07.md:L34 "Autosave after the first save in a session, no further prompt").
While a file is open, every change to the Create draft's contents (§SL-4 "What a Create
draft holds", the step shown included) is in the file no later than 2 seconds after it is
made, however often changes follow it (a change made while a save runs is written by the
next save; a change whose write failed stays due until a save writes it), and pressing Save
saves at once. Where one save takes more than 1 second (a slow USB stick, a network folder), a change is instead in the file when the first save that starts after it ends. A save runs off the UI event loop and never
blocks typing. Closing with an open file first finishes any running save and writes any
due save, then asks the close question; if that save fails (§SL-7, T20 included), the close
question asks T15 (T16 with a Minted card not saved) with the failure's text in its message
line, and the window closes only on its "Close without saving" (or on its "Save", once that writes, SL-E36).

## SL-5 Open saved work (phase 1)

**The button.** The start screen gains "Open saved work", after "Open a setup from its
plates" and before "Connect to your node" (walk step 3, beside Create and Restore, at
coordinator/journeys/walk-save-load-2026-11-07.md:L37 "beside Create, Restore"). The start screen then has four buttons.

**The close-and-open question** (SL-E35). Pressing "Open saved work" while this window has an open file with an item open, or while Create or Restore has input, first ends any running save and writes any due save (§SL-4), then asks in a modal over the start screen, in the form the close question's cases pick (§SL-6):
- Everything saved in the open file: T32 "Close <file name> and open another file? All your work is saved in it: there is no unsaved work." with "Close and open" (primary, *default*) and "Go back".
- T15's case: T33 "Close your work and open another file? Your work in Create is not saved." and, in its Restore form, T33's Restore form "Close your work and open another file? Your work in Restore is not saved."
- T16's case: T34 "Close your work and open another file? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both." and T34's Restore form "Close your work and open another file? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both."
- A Minted Refugium not saved and nothing else: T35 "Close your work and open another file? The Refugium you minted is not saved anywhere: Close without saving loses it."

While a Mint runs for Create's work, the question begins with T32M "A Mint is running for <name>. Opening another wallet stops it.", `<name>` the open file's name, or with no file open the name the work would have in one; the case's own text follows. The New question (FIX D4) begins with T42M "A Mint is running for <name>. Starting a new one stops it." in the same way. The header Close (§SL-9) of Create's item asks first while a Mint runs: T28M "A Mint is running for <name>. Closing it stops it.", then the text it would ask with, or T28S "Close <file name>? Your work is saved in it first." with the buttons "Close" (primary and *default*) and "Go back" when nothing else would be lost. A close of a Restore item leaves the Mint running and says nothing of it. When a Mint ends while one of these questions or the close question stands and its card would be lost by the button pressed, the question is asked again with the text of that case, and nothing ends. "Go back" lets the Mint run. When another wallet opens, or Create's work ends, the Mint stops: the node is free at once, and what the Mint gives afterwards is dropped. This holds for every job: what it gives belongs to the wallet it was started for, and shows in no other one and goes into no other one's file.

T33 to T35 have the buttons "Save" (primary and *default*: it has the focus when the question shows), "Close without saving" (amber) and "Go back", in that order; "Close without saving" is never the default. "Close and open" (T32) and "Close without saving" (T33 to T35) end Create's and Restore's work, close the open file (its lock released, K1 zeroized, nothing more written) and show the Open dialog; the old work stays closed if the Open dialog is cancelled. "Go back" ends nothing. "Save" saves everything the question counts and then goes on as "Close without saving" does: with no file open it opens §SL-4's Save dialog (Create's work, else Restore's), and when the other screen still has input, and with a file open, it writes the open item's due save (a failed one is tried again), ends the open item (the window holds one work, §SL-6). When the Save dialog is cancelled the question shows again, nothing written; when a save fails nothing closes, the question stays and the failure's text shows in its message line (after T20 the file is no longer open, so the next Save opens the Save dialog). Closing the window while the question shows removes it and asks the close question (§SL-6).

**The Open dialog**, a modal: the field "Open from" (the path, starting as §SL-3
says), the field "Password" (masked, as in the Save dialog), and buttons "Open" (primary)
and "Go back". "Open" is disabled while "Open from" names no file, with the reason T9
"Name the file." An empty password is tried like any other (§SL-4). There is one password
entry (at coordinator/journeys/walk-save-load-2026-11-07.md:L38 "one password entry").

Pressing "Open" checks, in this order:
1. No file at the path: T10 "There is no file at <path>." Nothing else changes.
2. The lock is held by another window: T11 "This file is already open in another Refugium Wallet window. Close it there first." (walk step 7, at coordinator/journeys/walk-save-load-2026-11-07.md:L71-L72 "This file is already open in another mr-gui window. Close it there").
   The lock is checked before the key derivation, so this costs no wait.
3. Otherwise the dialog shows T12 "Opening…" with its buttons disabled and opens the file
   (§SL-2). On the one failure of §SL-2 "Opening": T13 "Wrong password, or this is not a readable Refugium Wallet save file. A damaged file and a file from a newer version give the same message." (walk step 3 (b), at coordinator/journeys/walk-save-load-2026-11-07.md:L47 "Wrong password, or this is not a readable mr-gui save file."),
   the password field is cleared, the lock is released, and the holder may try again
   without limit (at coordinator/journeys/walk-save-load-2026-11-07.md:L43-L44 "field cleared; unlimited").
   A read error that is not that failure (permission denied, say) shows §SL-7's read text.

**What opens (SL-E38).** A file this version writes holds exactly one item, for its whole life, and one item opens directly. A file that holds several items (saved by an earlier version) shows its list with T41 above the rows, "<file name> was saved by an earlier version and holds more than one Refugium. This version keeps one Refugium in each file: open one, then Save puts it in a file of its own. Only Delete changes <file name>."; the file is read only in this window (§SL-9), so no autosave, Save or Continue writes it.

**What opens.** On success the file is the open file. Phase 1 opens the file's first Create
draft item directly: Create is set to the draft's inputs and the start screen gives way to
Create. Reopening returns to the saved step, with every refusal and warning its inputs give
shown again (at coordinator/journeys/walk-save-load-2026-11-07.md:L18 "Reopen returns to that step with its refusals shown again").
Create runs again the mr calls its inputs need, as after any input change. When the saved
step cannot be opened with those inputs, Create shows the highest step below it that can.
A file whose items hold no Create draft opens nothing: T14 "This file holds nothing this
version of Refugium Wallet can open.", and the lock is released: no file is open. Otherwise the
save line reads T2.

## SL-6 One file per window, closing (phase 1)

**One open file.** A window has at most one open file, one item in it and one piece of work, Create's or Restore's (SL-E38). "Create a Refugium" and "Open a Refugium from its plates" on the start screen start new work: when the window holds work (a file is open, Create or Restore has input, or a minted card is not saved) they first end any running save and write any due save, then ask the New question, the close-and-open question's twin (§SL-5): T42 "Close <file name> and start a new Refugium? All your work is saved in it: there is no unsaved work." with "Close and start" (primary, *default*) and "Go back"; T43 "Close your work and start a new Refugium? Your work in Create is not saved." (T43's Restore form "Close your work and start a new Refugium? Your work in Restore is not saved."); T44 "Close your work and start a new Refugium? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both." (T44's Restore form "Close your work and start a new Refugium? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both."); T45 "Close your work and start a new Refugium? The Refugium you minted is not saved anywhere: Close without saving loses it." T43 to T45 have "Save" (primary, *default*), "Close without saving" (amber) and "Go back". "Close and start", "Close without saving" and the end of "Save" end the work, close the file and show step 1 of Create (or Restore). With nothing held they start at once, with no question. While the window holds work the start screen shows "Return to your work" as its first button; it goes to Create when the work is Create's, else to Restore.

**The title and the file line (SL-E38).** The window's title is T47b "Not saved - Refugium Wallet" whenever the close question would ask, else T47a "<file name> - Refugium Wallet" with a file open, else T47c "Refugium Wallet". The file line is T48a "Open file: <file name>." (T48b "Open file: <file name>, which this version does not write." for a read-only file), then, when the close question would ask, T48c "Your work in Create is not saved.", T48d "Your work in Restore is not saved.", T48e "Your work in Create and the Refugium you minted are not saved.", T48f "Your work in Restore and the Refugium you minted are not saved." or T48g "The Refugium you minted is not saved anywhere.", joined by one space. It shows on the start screen and under every header that has no save line; Create and Restore keep their save line.

**The close question.** Closing Refugium asks the close question when work would be lost:
- Create has input and no file is open, or the open file's last save failed: T15 "Close Refugium Wallet? Your work in Create is not saved." (walk step 1 (i), at
  coordinator/journeys/walk-save-load-2026-11-07.md:L12-L13 "please help me to not").
- A Minted card is not saved as a text file (SPEC_ui §8.3's existing case): today's text,
  "Close Refugium? The card is not saved anywhere." (at crates/refugium-view/src/create/texts.rs:L222 "Close Refugium? The card is not saved anywhere.").
- Both: T16 "Close Refugium Wallet? Your work in Create is not saved, and the Refugium is not saved anywhere."

The buttons are "Save" (primary and *default*: it has the focus when the question shows), "Close without saving" (amber, the old "Close") and "Go back", in that order (SL-E36). "Save" runs the Save flow of §SL-5's question (with no file open the Save dialog; with a file open the due save, or the Save as dialog when the file cannot take the work), then the window closes; when the Save dialog is cancelled or a save fails, the question stays, a failure's text in its message line. "Close without saving" closes the window and writes nothing. The question's message texts are as they were. Every modal holds the keyboard (SL-E36): its default button has the focus when it shows, Tab and Shift+Tab stay inside it, Esc is its "Go back" (or "Not now"), and Return presses the focused button. When a failed header Close (§SL-9) asked the question, its "Save" (once that writes) and its "Close without saving" end the open item exactly as a successful header Close does and do not close the window; the window's own close (title-bar X, quit) keeps closing the window, "Close without saving" and "Save" there closing it as above. With an open file whose saves
succeed, closing writes any due save and asks nothing about the draft; from phase 4, input on
the screen that is not the open item still asks (§SL-10).

**Exports and the open file.** Every export (Create's "Save as text file…" and kit-notes Save, Send's PSBT Save, Refresh the wait and Move forward's PSBT Save) checks its path before the Replace question, on Save and again on Replace: when the path names a save file a window has open, this window or another, the export writes nothing, asks no Replace question, and its dialog stays open with the path and shows its refusal in its message line. A path names a window's open save file when its `.lock` is there and held (Open's test for T11), or when it is the same file as a save file this window has open, under any name and whether or not its `.lock` is there: either shows T29 "This is the open save file. Choose another name." The same file is the same device and inode on Linux and macOS, and the same volume serial number and file index on Windows, read each time the export checks. Every window also holds a shared lock on its open save file itself, from Open or Create until it closes, moved to the new file at each save; Open, Create and a save that cannot take this lock fail as when the `.lock` cannot be taken for a reason other than another window (T19), a save with T17 and nothing written. An export whose path, under any name, is a file another window holds this way (or another program has locked) shows T50 "This file is open in another Refugium Wallet window or in another program. Choose another name." When the identity of the path or of this window's open file cannot be read, or the lock on the path cannot be tested, the export is refused the same way with T49 "Refugium Wallet could not check whether <path> is the open save file: <error>. Choose another name." With no save file open in this window, the export reads no file identity.

**Lock and key at close.** Closing the window releases the lock and zeroizes K1.

## SL-7 Failures (phase 1)

Each text is shown where the action was taken: in the dialog's message line while a
dialog is open, else as the save line (hint role, amber).
- **Write failed** (no space, permission, a folder that does not exist): today's text, T17
  "Refugium Wallet could not write <path>: <error>." (at crates/refugium-view/src/create/texts.rs:L254 "Refugium could not write {path}: {error}.").
  With an open file, autosave tries again at the next change and at the next Save; the
  close question counts the work as not saved until a save succeeds.
- **In the way.** An entry is already at the save's `.tmp` name (§SL-2 "Writing"): T17b "Not saved: something is in the way at <path>. Move or rename it, then save again." whose `<path>` is the `.tmp`. Nothing is written or removed; with an open file, autosave tries again as after a write failure.
- **Read failed** (Open, or a save's read): T18 "Refugium Wallet could not read <path>: <error>."
- **Lock failed** for a reason other than another window (a folder that refuses locks):
  T19 "Refugium Wallet could not lock <path>: <error>." Nothing is opened or created.
- **Changed.** A save finds the open file missing, of another size, with another salt, with a slot 0 body nonce other than the one this window last read or wrote, or with a slot 0 wrap other than the one this window last read or wrote
  (architect §5, at coordinator/agent-reports/architect-gui-save-load-v0.md:L69-L70 "file changed since it was opened"):
  T20 "Not saved: <file name> changed or moved since it was opened. Save again to save your
  work in a new file." Nothing is written; the file stops being the open file (lock
  released, K1 zeroized); the next Save is a first save (§SL-4).
- **Full.** A Create draft too large for slot 0's body (over 1,048,364 bytes of records):
  T21 "Not saved: this work is too large for a save file."

## SL-8 Phase 2: the last file

The Open dialog's "Open from" starts with the path of the last save file this computer
opened or created, when that file still exists, else as §SL-3 says (walk step 3 (a), at
coordinator/journeys/walk-save-load-2026-11-07.md:L39 "Dialog pre-selects the last file used").
The path is kept in Refugium's own settings, the file `last-save-path` in the app-data
folder, holding the path as one UTF-8 line, written as §SL-2 writes (`.tmp`,
flush, rename) after each successful first save or open. It is never an OS
recent-documents entry. The Save dialog does not use it (a first save needs a new name).
That this settings file shows a save file exists is a secret-rule conflict, warned and
accepted (§SL-18 item 8). All of this section is gone: the field starts as §SL-3 says (SL-E48).

## SL-9 Phase 3: several items, the list, Close and Delete

**The list.** After a successful open of a file holding two or more items, the dialog gives
way to the list, one row per item in file order (walk step 3 (c), at
coordinator/journeys/walk-save-load-2026-11-07.md:L48-L49 "a list (name, draft or finished setup, step reached for drafts"):
its name, its kind ("Create draft", "Restore draft" or "Finished setup"), for a draft the
saved step ("Step <n>: <title>", the rail's number and title), and "Last saved <date>
<time>" in the computer's local time, `YYYY-MM-DD HH:MM`. A finished setup that can continue (§SL-11 "Continuing a minted setup") shows the kind "Minted Refugium, can continue" and, as its step, the step its Continue opens: "Step 5: Plate plan" for a preset's setup, "Step 6: Backup kits" for Build my own's; its row has Open only. Each row has "Open"; a
draft row also has "Delete". The list's other buttons are "Open another file" and "Go back", in that order after the rows (Brian walk item 19). "Open another file" closes the file as "Go back" does (nothing is open, so nothing is lost: the file's lock is released and K1 zeroized) and shows the Open dialog (§SL-5); "Go back" closes the file. When the list shows, the focus is on the first row's "Open" (Enter opens the most recent item); Tab goes through each row's buttons, then "Open another file", then "Go back", then back to the first row's "Open".
A file holding exactly one item opens it directly, with no list (at coordinator/journeys/walk-save-load-2026-11-07.md:L49-L50 "a file holding exactly one item opens it directly").
**A file that holds several items** is one an earlier version saved: this version writes exactly one item in a file, for its whole life (SL-E38). Its list shows T41 (§SL-5) above the rows, and the file is read only in this window: no autosave, no Save and no Continue writes it, and "Delete" (T22, asked) is the one write. The opened item's save line reads T46 "<file name> holds more than one Refugium, so this version does not write it. Save to put this one in a file of its own." while it is unchanged, and T40 "Not saved: <file name> holds more than one Refugium, so this version does not write it. Save to put your work in a new file." once a change is due, which the close question counts as unsaved; Save and "Save as…" put the opened item, with the change, in a new one-item file (§SL-4 "Save as"), and each row of the file is split this way, one at a time.
Here an item is one whose item kind this build opens (a Create draft from phase 1; a Restore draft and a finished setup from phase 4); any other item is kept byte for byte (§SL-2), never listed or counted, and a file holding none this build opens gives T14 (§SL-5).

**Names.** An item's name is made, never asked: a Create draft is named by its
entry ("Build my own", or the preset's name) and ", started <YYYY-MM-DD>"; a Restore draft
"Restore, started <YYYY-MM-DD>"; a finished setup "Setup <the first 8 characters of its set
id>". A name record (kind 0x0003, home tier 1, UTF-8) holds it. An item saved before phase 3 has none; its name is made when the list is shown and written at its next save.

**Delete.** "Delete" asks T22 "Delete draft '<name>'? This cannot be undone." (at
coordinator/journeys/walk-save-load-2026-11-07.md:L51-L52 "This cannot") with "Delete" (amber) and "Go back" (*default*).
"Delete" removes the item's records and saves at once; the list stays. If that save fails,
the row stays and the failure's text (§SL-7) shows above the list's rows; if the failure is T20 (the
file changed underneath), the list closes (SL-E24a). A failed Delete's texts ask for a Delete, not a
save (SL-E28): in place of T17b it shows T17c "Not deleted: something is in the way at <path>. Move or
rename it, then delete again." (its `<path>` the `.tmp`, as T17b's), and in place of T20 it shows T20b
"Not deleted: <file name> changed or moved since it was opened. Open it again, then delete."
Finished setups have no Delete (they record cards and plates that exist).

**Close and new items.** While a file is open the header shows "Close" right of Save.
"Close" writes any due save, ends the open item (Create, or in phase 4 Restore, returns to
a fresh start), closes the file (its lock released, K1 zeroized) and returns to the start screen, where "Open saved work" shows the Open dialog (SL-E38).
Work the open file cannot take (§SL-10 "A different Refugium", and a change in a read-only file, below) is asked about, never dropped: Close ends nothing and asks the close question in its header form (T36 to T37 as below), with T39, T39R or T40 in its message line; its "Save" opens the Save as dialog.
If that save fails, "Close" ends nothing: the screen stays, with the failure's text in the
save line (§SL-7), and the close question (§SL-6) asks, with the failure's text in its message line (SL-E36), in its header form, which names the work and not the app: T36 "Close this work? Your work in Create is not saved." (T36's Restore form "Close this work? Your work in Restore is not saved."), T37 "Close this work? Your work in Create is not saved, and the Refugium is not saved anywhere." (T37's Restore form "Close this work? Your work in Restore is not saved, and the Refugium is not saved anywhere."), and T28's text for a Minted Refugium alone; there is no button beside the save line. When the failure is T20 the file is no longer open: Close ends nothing and asks nothing, and the save line's T20 says what to do. Its "Save" tries the save again and, once that writes, ends the item as Close does; its "Close without saving" ends the item as Close does, writing nothing; its "Go back" ends nothing. Neither "Save" nor "Close without saving" here closes the window: a Close of the item never quits the app.
In phases 3 and 4, when Close would end Create while Create shows a Minted card that is not saved as a text
file and whose kit notes the open file does not hold (§SL-11), Close first asks T28 "Close this work? The Refugium is not saved anywhere." with "Close" and "Go back" (*default*), as the
window's close question does (walk step 1 (i), at
coordinator/journeys/walk-save-load-2026-11-07.md:L12-L13 "please help me to not"); its
"Close" goes on as Close does, and "Go back" ends nothing. From phase 5 the open file holds a Minted card's kit notes (§SL-11), so Close never asks T28.
"Create a Refugium" (or "Open a Refugium from its plates") then starts new work with the New question (§SL-6), and the work is saved only by a first Save into a new file, never into a file that was closed (SL-E38).
"Open saved work" with a file open, no open item and no input shows that file's list without asking
the password (the list of a several-item file after a question's "Go back", SL-E38). From phase 3, while a file is open and an item is open, or Create has input, "Open saved work" asks §SL-5's close-and-open question. On a Create or Restore screen,
where Close is beside Save, the save line's form is T8b "Close the work open in this window
first (Close, beside Save)." (§SL-10).

## SL-10 Phase 4: the Restore draft

Restore's screens get the same header Save and save line (walk step 1, at
coordinator/journeys/walk-save-load-2026-11-07.md:L9 "Save control on every Create and Restore screen, same place").
A Restore draft holds Restore's card strings, card digest, plates and seat checks as typed
and the step shown, public data only (walk step 6, at coordinator/journeys/walk-save-load-2026-11-07.md:L66 "public only, no seeds"),
never Check's results. Kinds: 0x0004 card text (home tier 2), 0x0005 card digest (home
tier 2), 0x0006 plate (home tier 1, one per plate), 0x0007 seat check (home tier 1, one
per seat check), 0x0008 step (u8, home tier 1) (architect §4's kinds).
From phase 4, "Restore has input" joins "Create has input" in the close-and-open question's condition (§SL-5), in T15's
first case (§SL-6, in its Restore form) and in T1 on Restore's save line.

Only one item is open at a time. Save on Restore while the open item is a Create draft
(or on Create while it is a Restore draft) saves nothing and shows T8b in the save line
(while a failed Close's text shows, it tries the open item's save again, SL-E32).
While a file is open, input in Create or Restore that is not the open item is unsaved work:
that screen's save line reads T8b (while a failed Close's text shows, that text, SL-E32), the
close question asks T15 in that screen's form (T16
with a Minted card not saved). The window holds one work (SL-E38), so the other screen's
input is ended with the open item and the file is closed; it is never added to the file.
Reopening a Restore draft returns to its step, as for Create. The close question also
counts Restore: T15 and T16 name "Restore" in place of "Create" when the unsaved work is
Restore's.

**Finishing.** When Restore's step 6 reaches "Watching" with a Restore draft open, the
draft becomes a finished setup holding the same records (walk step 6, at
coordinator/journeys/walk-save-load-2026-11-07.md:L67 "on finishing, replaced by the restored setup"). Opening a finished setup fills
Restore's steps 2 to 4 with its card, digest, plates and seat checks; the holder still
runs Check (architect §5). An opened finished setup is the open item but is never written.
Restore opens on step 5 (Check); a finished setup with no plate record (a Create-made one,
§SL-11) opens on step 3 (Plates) with its card and digest filled, and its kit notes are not
parsed. **The same Refugium's plates stay in its item (SL-E38).** With a finished setup open, plates and seat checks typed while Restore's card strings and digest equal the item's are written into that item: its plate (0x0006) and seat check (0x0007) records are replaced by Restore's, appended after the item's other records, and every other record stays byte for byte, the kind stays a finished setup and no step record is written; Restore never trusts these records, so Watching still needs a Check in this session. **A different Refugium** (SL-E38): a change to the card strings or the digest is a different Refugium: nothing is written, the save line reads T39R "Not saved: <file name> keeps its Refugium, so a changed Refugium plate or Refugium digest is a new Refugium. Save to put it in a new file.", the close question counts it as unsaved (T15's Restore form), and Save opens the Save as dialog; typing the item's own card and digest back makes nothing due and T2 returns. When an item becomes a
finished setup its name record is rewritten to §SL-9's finished-setup name, from the set id
that Check (Restore) or the Minted card (Create) shows. A finished setup that can continue asks §SL-11's question T30 first, and its "Open in Restore" opens it as this paragraph says.

## SL-11 Phase 5: Mint replaces the draft

**Before Mint, no open file.** On Check and mint, while no file is open, a warning (amber,
not a refusal) above Mint: T23 "Not saved yet: after Mint, Refugium Wallet offers to save this Refugium." (walk step 5, at coordinator/journeys/walk-save-load-2026-11-07.md:L61 "Mint with no file (never saved): WARNING, not refusal").

**After a Mint, no open file.** The question T24 "Save this Refugium? It records your plates. Losing it never loses funds." with [Save] and [Not now] (at
coordinator/journeys/walk-save-load-2026-11-07.md:L62 "Save this setup? It records your cards and plates. Losing it never loses funds.").
"Save" is the first-save flow (§SL-4), saving a finished setup that holds what the next
paragraph lists. "Not now" closes the
question; the close question stays armed (at coordinator/journeys/walk-save-load-2026-11-07.md:L63 "close warning stays armed").

**After a Mint, an open Create draft.** The draft item becomes a finished setup (walk step
1, at coordinator/journeys/walk-save-load-2026-11-07.md:L11 "After Mint, the draft is replaced by the finished setup") holding the Minted card's
strings (kind 0x0004), its digest (0x0005) and its kit notes (kind 0x0009, home tier 2:
exactly the text "Save as text file…" writes, the panel's lines, at coordinator/journeys/walk-save-load-2026-11-07.md:L11 "(card, plates, seat checks)"),
saved at once, with no question; the item keeps its Create draft record (kind 0x0002), holding the draft as it was when the Mint's save wrote it, and gains a Mint replay record (kind 0x000A, home tier 2, 25 bytes: the tip of the Mint's call, its blocks and then its median time, then the clock the Mint's request was built with (Unix seconds), each a u64 LE, then one byte of the consents the card was minted under, bit 0 same_seed, bit 1 reorder_slot, bit 2 lockup_slot, bit 3 lockup_no_window and bit 4 hot_cold_seed, bits 5 to 7 zero). A card minted under the sixth consent, accept_set_end, is kept in a form of its own, kind 0x0014, the same 25 bytes with that consent in bit 5 (bits 6 and 7 zero), and no record of kind 0x000A: wherever this section says a finished setup holds a Mint replay record, it is one record of one of these two kinds. Every finished setup a Mint makes, through T24's Save, from an open Create draft or as a second finished setup, holds these two records. It also holds one step record (kind 0x000D, home tier 2, one of the kinds a save replaces: design/SPEC_create_6_9.md C9-20 item 6, E-C8).
A change after Mint that clears the card, on any of the
draft's steps (§SL-0; Build my own's step 4 included, at crates/refugium-view/src/create/mod.rs:L662 "Any change after Minted"), is a different Refugium (SL-E38): nothing is written into the file, which keeps the finished setup as the Mint left it. The save line reads T39 "Not saved: <file name> keeps the Refugium you minted, so this change makes a new Refugium. Save to put it in a new file.", the close question counts the work as unsaved (T15, or T16 with a card minted since), and Save opens the Save as dialog (§SL-4 "Save as"); a Mint that gives another card is the same. Moving between steps alone, a change that leaves the
card (a first-word tick), or a Mint again that gives the same card (SL-E31) writes nothing, and when the inputs return to the item's the work is the file's again and the save line reads T2. The
finished setup keeps its card, digest and kit notes (those of the Mint that wrote it, SL-E31). Otherwise the save line reads T2. Create's finish (SPEC_screens_plan SP-4 item 3) writes no record. A finished setup it watched opens as this section says (T30), and its 'Open in Restore' still opens Restore on step 3.

**Continuing a minted setup.** A finished setup can continue when it holds exactly one Create draft record, which loads as §SL-5's Create draft does, and exactly one Mint replay record (of kind 0x000A or 0x0014, never one of each), of 25 bytes with the bits of its last byte that its kind has no consent for zero; any other finished setup opens as §SL-10 says, with no question. Opening one that can continue, from the list or directly, opens no item and asks, in a modal, T30 "<name> is minted. Continue at <step>, or open it in Restore to watch its wallet?" (its `<name>` the item's name, §SL-9, and its `<step>` the title of the step Continue opens: "Plate plan" for a preset's setup, "Backup kits" for Build my own's) with "Continue at <step>" (primary, *default*), "Open in Restore" and "Go back", in that order. This version records no engraving (Engrave is not built), so every such setup asks at every open, however many plates were engraved, and the answer is never written. "Continue at <step>" shows T12 "Opening…" in the question's message line with its three buttons disabled, loads the Create draft, and makes the Mint's mr call again off the event loop, with no node call, at the replay record's tip, clock and consents, with those consents ticked in Create as the card was minted under them. If that call cannot start, the question's three buttons are enabled again, its message line is empty, and a press of "Continue at <step>" tries again. When that call gives a Minted card whose strings, digest and kit notes equal the item's card text, digest and kit notes records, the question closes and Create shows that card on step 5 (Plate plan), step 6 (Backup kits) for Build my own, as after that Mint; the finished setup is the open item, the open writes nothing, the save line reads T2, and the card counts as saved. Any other result shows T31 "This version of Refugium Wallet cannot rebuild this Refugium from the inputs saved in this file, so it cannot be continued in Create. Nothing in the file has changed: open it in Restore to watch its wallet." in the message line, disables "Continue at <step>" while this question shows, enables the other two buttons, and leaves Create and Restore as they were. "Open in Restore" opens the item as §SL-10 says. "Go back" opens no item: from the list, the list shows again; from a direct open, the file closes as the list's "Go back" closes it. Closing the window while the question shows asks no close question and writes nothing. After Continue, this section's rules after a Mint hold: a change that clears the card is a different Refugium (SL-E38), nothing is written into the file, and the finished setup keeps its records.

**The card's close question.** A Minted card whose kit notes are held in the open file
counts as saved for SPEC_ui §8.3's close question, as a text-file save does: the file
holds the same text.

## SL-12 Phase 6: the synced-folder warning

While the Save dialog's "Save to" path has a folder component that names a sync service,
the dialog shows under the field (amber, a warning that blocks nothing) T25 "This
folder looks synced (<component>): a copy of the file may leave this computer."
(walk step 2, at coordinator/journeys/walk-save-load-2026-11-07.md:L31 "warns when the chosen folder looks synced").
A component names a sync service when, compared without case, it is `Dropbox`, `OneDrive`,
begins `OneDrive - ` or `OneDrive-` (SL-E29), or is `Google Drive`, `My Drive`, `iCloud Drive`,
`Mobile Documents`, `Nextcloud`, `ownCloud`, `pCloud Drive`, `MEGA` or `Sync`. The check reads the path only,
never the file system.

## SL-13 Phase 7: the weak-password warning

While the Save dialog's "Password" is shorter than 12 characters (Unicode scalar values) or
zxcvbn 3.1.1's score (its first 100 characters) is below 3 (SL-E30), the dialog shows under the
password fields (amber, a warning that blocks nothing), not a meter, on Signet T26 "This password is weak. That is fine for
testing on Signet; on mainnet, choose a stronger one." and on mainnet T27 "This
password is weak: anyone with a copy of this file can guess passwords on their own computer,
offline and without limit." (walk step 2 (a), at coordinator/journeys/walk-save-load-2026-11-07.md:L22-L23 "Weak or short password: WARNING everywhere").
A weak password is a warning on every network, never a refusal.

## SL-14 TRACE

Each row: the rule's id (also its test's name, §SL-17), a sentence quoted verbatim from this
spec, the behaviour its test asserts, and the phase whose acceptance it belongs to.

| Rule | Spec sentence | Expected behaviour | Phase |
|---|---|---|---|
| sl1_file_size_fixed | A save file is exactly 4,194,336 bytes, the same for every v0 file: | A new file and the same file after 3 saves are each 4,194,336 bytes | 1 |
| sl1_kdf_params | memory 262,144 KiB (256 MiB), 3 passes, 1 lane, output 40 bytes. | The KDF call takes these values (or the benchmark's raised ones), and the file holds none of them | 1 |
| sl1_wrap_k1 | The password is never the body key. | Slot 0's body opens with K1 from the wrap and not with P | 1 |
| sl1_open_constant_work | then always tries both slot 0's wrap and slot 1's wrap (SL-E44), so the work is the same for any password. | Both wrap trials run for a right and a wrong password (counted by a test seam) | 1 |
| sl1_unknown_kinds_kept | A record of a kind this build does not know is kept byte for byte, in its place, on every save. | A planted kind 0x7fff record is byte-identical after a save | 1 |
| sl1_save_keeps_other_bytes | A save never writes bytes outside [32, 1,048,608) differently from the bytes it read. | Bytes outside [32, 1,048,608) identical before and after a save | 1 |
| sl1_atomic_write | writes the result to `<file name>.tmp` beside it, flushes it, renames it over the file | A save of `work.dat` writes `work.dat.tmp` then renames; a failed rename leaves the old file whole | 1 |
| sl1_lock_second_window | The lock is checked before the key derivation, so this costs no wait. | A second window's Open shows T11 and runs no key derivation | 1 |
| sl1_lock_released_on_exit | The OS releases it when the window closes or the process ends, a crash included, so a lock is never stale. | After a killed child process that held the lock, Open succeeds | 1 |
| sl1_save_any_step | Save is allowed on any step, complete or not, and with any refusal showing | Save on a step-3 key field showing a refusal writes the draft | 1 |
| sl1_first_save_dialog | Pressing Save opens the Save dialog, a modal over the screen | "Save to" holds the app-data folder and a separator, no name | 1 |
| sl1_password_mismatch | both password fields are cleared (walk step 2 (b)); the path stays. | T5 shown, both fields empty, path kept, no file | 1 |
| sl1_existing_name_refused | A save file is never written over: choosing an existing file's name is refused, never replaced | T6 shown, the existing file's bytes unchanged | 1 |
| sl1_cancel_keeps_warning | "Go back" closes the dialog and writes nothing; the save line keeps T1 and the close question stays armed | No file; T1 shown; closing asks T15 | 1 |
| sl1_not_saved_note | No open file and Create has input: T1 | T1 under Save after a card is chosen, none before | 1 |
| sl1_autosave | is in the file no later than 2 seconds after it is made, however often changes follow it | A change after the first save is in the file 2 s later with no prompt; with a change every 0.5 s for 10 s, no change is out of the file for more than 2 s | 1 |
| sl1_empty_password | An empty password is allowed: it is the shortest weak password | Save with both password fields empty writes a file; Open with an empty password opens it | 1 |
| sl1_open_button | The start screen then has four buttons. | Start screen buttons in order: Create a setup, Open a setup from its plates, Open saved work, Connect to your node | 1 |
| sl1_close_and_open | Pressing "Open saved work" while this window has an open file with an item open, or while Create or Restore has input, first ends any running save | Nothing open and no input: the Open dialog. Create input and no file: T33 with Save (the focus), Close without saving and Go back; Go back keeps the work, Close without saving shows the Open dialog and the work is gone. A file and an open item: T32 with Close and open (the focus) and Go back; Close and open releases the file's lock | 1 |
| sl1_wrong_password | the password field is cleared, the lock is released, and the holder may try again without limit | T13 for a wrong password, a truncated file and a random file; 5 tries then the right one opens | 1 |
| sl1_reopen_step | Reopening returns to the saved step, with every refusal and warning its inputs give shown again | A draft saved on step 3 with a refusal reopens on step 3 showing it | 1 |
| sl1_close_question | Closing Refugium asks the close question when work would be lost: | T15, today's text and T16 in their three cases (today's text: a Mint with a file open, phases 1 to 4; from phase 5 that closes with no question, sl5_card_saved_in_file); none with an open file whose saves succeed | 1 |
| sl1_file_changed | Nothing is written; the file stops being the open file | A swapped salt gives T20, and the save line then keeps T20, not T1, until a save succeeds; the next Save opens the Save dialog | 1 |
| sl1_write_failed | With an open file, autosave tries again at the next change and at the next Save | T17 in the save line; close question armed; a later save succeeds and clears it | 1 |
| sl1_close_due_save | Closing with an open file first finishes any running save and writes any due save | A change made 0.5 s before close is in the file after close; with the write made to fail, closing asks T15 and the window stays open until Close; after a failed autosave and no further change, with the write fixed, closing writes the change and asks nothing | 1 |
| sl1_reserved_name_refused | Refugium Wallet uses that name for its own files. | x.tmp, x.lock, and last-save-path, cookie-paths and scan-records in the app-data folder each show T6b and write nothing | 1 |
| sl1_password_nfkd | the password's UTF-8 bytes after Unicode NFKD normalization | A file saved with the password café typed as U+00E9 opens with e and U+0301, and the reverse; cafe without the accent gives T13 | 1 |
| sl1_export_refuses_hard_link | or when it is the same file as a save file this window has open, under any name | Create's "Save as text file…" at a hard link to the open save file (and, on Unix, at a symbolic link to that hard link) shows T29 on Save and on Replace, asks no Replace question, and leaves the open file's bytes as they were; a different file in the same folder still asks Replace and is written | 1 |
| sl1_export_refuses_open_file_lock_gone | whether or not its `.lock` is there | With the open save file's `.lock` deleted, Create's "Save as text file…" at the open file's own path shows T29 on Save and on Replace and leaves its bytes as they were | 1 |
| sl1_export_refuses_stream_name_windows | under any name | (Windows) Create's "Save as text file…" at `work.dat::$DATA` and at a hard link to the open `work.dat` shows T29 on Save and on Replace and leaves its bytes as they were | 1 |
| sl1_export_same_file_by_identity | The same file is the same device and inode on Linux and macOS, and the same volume serial number and file index on Windows, read each time the export checks. | `export_refusal` gives T29 for a path whose `file_id` equals the open file's (a test `FileOps`) and none for another identity; two held files are each refused through a hard link, a closed one is not, and a hard link made before a save is not refused after it | 1 |
| sl1_export_identity_unreadable_refuses | When the identity of the path or of this window's open file cannot be read, or the lock on the path cannot be tested, the export is refused the same way with T49 | With a file open, a `file_id` failure on the export's path, or on the open file's path, gives T49 filled with the export's path and the error; `NotFound` on the path gives no refusal; with no file open, a failing `file_id` is never called | 1 |
| sl1_export_refuses_other_process_alias | An export whose path, under any name, is a file another window holds this way (or another program has locked) shows T50 | With another process holding `work.dat` open: its own name gives T29; a hard link to it, and (Unix) its own name with its `.lock` deleted, give T50; after that process saves, a link made before the save gives no refusal and one made after gives T50; after it is killed, no refusal; a different file never | 1 |
| sl1_hold_failures_fail_closed | Open, Create and a save that cannot take this lock fail as when the `.lock` cannot be taken | A failing hold fails Create (nothing at the path or the `.tmp`), Open (T19's error, also when held; the name lock let go) and a save (T17's error, bytes unchanged, `.tmp` removed, still open and held); a failed rename leaves the file held; the probe's error gives T49 naming the export's path, and nothing there or a folder gives none; close lets the hold go | 1 |
| sl2_last_file | starts with the path of the last save file this computer opened or created, when that file still exists | Open's field holds the last path; with it deleted, the folder | 2 |
| sl3_list | the dialog gives way to the list, one row per item in file order | Two items give two rows with name, kind, step and last saved | 3 |
| sl3_one_item_direct | A file holding exactly one item opens it directly, with no list | One item opens Create directly | 3 |
| sl3_delete_draft | "Delete" removes the item's records and saves at once; the list stays. | T22 then Delete removes the row and the records | 3 |
| sl3_h9_new_work_after_close_keeps_the_old_item | this version writes exactly one item in a file, for its whole life | A file whose one item is a finished setup, opened, Close, new work in Create: the old item is byte for byte as it was (guard row, passes before and after) | 3 |
| sl3_close_closes_the_file | closes the file (its lock released, K1 zeroized) and returns to the start screen | Open a one-item file, Close: no file is open and its lock is free | 3 |
| sl3_new_work_after_close_adds_no_item | and the work is saved only by a first Save into a new file, never into a file that was closed | Close, then new work in Create: no save starts and the file holds one item | 3 |
| sl3_several_item_file_is_never_written | no autosave, no Save and no Continue writes it | A two-item file: open a row, change it: nothing is due to write and the file is as it was | 3 |
| sl3_save_as_copies_setup_closes_old | On success the old file is closed first (its lock released, K1 zeroized) and never written | A finished setup in a file, Save as: the new file's one item has the same kind and records, the old file's bytes are equal and its lock is free | 3 |
| sl3_save_as_draft_takes_the_due_change | The new file's one item is the open item as the next save would leave it | A Create draft with an unsaved change, Save as: the new file holds the change and keeps the name, the old file is as it was | 3 |
| sl3_save_as_existing_name_t6 | an existing name is T6 | Save as to the open file's own name: T6, nothing changes | 3 |
| sl3_save_as_while_running_waits | While a save runs, "Save as…" waits for it. | Save as while a save runs gives no job; after the save ends it does | 3 |
| sl3_detached_texts | the close question counts it as unsaved (T15's Restore form) | After Mint a name change gives T39; a changed digest on an opened setup gives T39R; the close question is T15 or its Restore form and Close asks | 3 |
| sl3_detach_undone_by_same_card | typing the item's own card and digest back makes nothing due and T2 returns | A changed digest, then the item's digest again: nothing due, the save line reads T2 | 3 |
| sl3_several_t41_t46_t40 | once a change is due, which the close question counts as unsaved | A two-item file: T41 above the list; an opened item reads T46; after a change T40; a one-item file has no T41 | 3 |
| sl3_several_delete_still_writes | "Delete" (T22, asked) is the one write | A two-item file: Delete removes one item and the file holds one | 3 |
| sl3_window_title_forms | The window's title is T47b | No file: T47c; a file open: T47a; unsaved work, a detached change or a changed item of a read-only file: T47b | 3 |
| sl3_file_line_forms | The file line is T48a | The file line reads T48a, T48b and T48c, alone when no file is open, and is empty with nothing open or unsaved | 3 |
| sl3_new_question_forms | T43 to T45 have "Save" (primary, *default*), "Close without saving" (amber) and "Go back" | Create a Refugium with a file open: T42; with Create's work unsaved: T43 (T43R for Restore); with a minted card: T44; nothing held: no question | 3 |
| sl3_close_and_start | "Close and start", "Close without saving" and the end of "Save" end the work, close the file and show step 1 of Create | Close and start: Create and Restore are fresh, the file is closed and its lock free, and the answer names what starts | 3 |
| sl3_h9_walk | While the window holds work the start screen shows "Return to your work" as its first button | Brian's H-9 walk: a minted setup in a file, Close, Open in Restore, Back to start, Create a Refugium asks T42; Close and start shows Create step 1, the title reads "Refugium Wallet" and the file's bytes are unchanged | 3 |
| sl3_return_to_your_work | While the window holds work the start screen shows "Return to your work" as its first button | With Create's work held the start screen's first button is Return to your work and it opens Create at the step it was | 3 |
| sl3_header_close_closes_file | closes the file (its lock released, K1 zeroized) and returns to the start screen | Close in the window: the lock is free, no file is open and Open saved work shows the Open dialog | 3 |
| sl3_save_as_button | While a file is open the header shows "Save as…" between Save and Close | No Save as with no file; with a file it sits between Save and Close, its dialog starts with T38 and Save as a new name opens the new file and closes the old | 3 |
| sl3_file_line_off_create | It shows on the start screen and under every header that has no save line | The file line T48a shows on the start screen and on the Node screen | 3 |
| sl3_several_read_only | The opened item's save line reads T46 | A two-item file in the window: T41 over the list, T46 on the opened item, T40 after a change, the file as it was 2.5 s later and the title "Not saved - Refugium Wallet" | 3 |
| sl3_new_question_keyboard | T43 to T45 have "Save" (primary, *default*), "Close without saving" (amber) and "Go back" | Create a Refugium with Create's work held asks T43 on the start screen, Save has the focus, Esc is Go back and the work is still there | 3 |
| sl3_close_save_fails | If that save fails, "Close" ends nothing | With the write made to fail, Close leaves Create on its step with its inputs and T17 in the save line; then with no further change, Close again retries the write and leaves Create in place | 3 |
| sl3_close_and_open_open_item | while a file is open and an item is open, or Create has input, "Open saved work" asks §SL-5's close-and-open question | A file and an open Create draft: T32, then Go back and Create a setup show that draft with Close beside Save; a file and no open item: the list, no question | 3 |
| sl3_close_card_question | file and whose kit notes the open file does not hold | Phases 3 and 4: with a file open, Mint then Close: T28 with Go back the default; Go back leaves Create on its step with the card. From phase 5: with a file open, Mint then Close asks nothing and returns to the start screen, the file holding the card's kit notes. Always: after Save as text file…, Close asks nothing and returns to the start screen | 3 |
| sl4_restore_draft | A Restore draft holds Restore's card strings, card digest, plates and seat checks as typed | A Restore draft round-trips its four inputs and step | 4 |
| sl4_one_open_item | Only one item is open at a time. | Save on Restore with a Create draft open shows T8b; with a Create draft open and Restore's input unsaved, Open saved work shows T33's Restore form; with a Restore draft open and saved, T32 | 4 |
| sl4_restore_finished | the draft becomes a finished setup holding the same records | At Watching the item's kind is finished setup | 4 |
| sl4_other_screen_unsaved | input in Create or Restore that is not the open item is unsaved work | Create draft open, Restore card typed: Restore's save line T8b, closing asks T15 in its Restore form; after Close the file holds a Restore draft within 2 s | 4 |
| sl4_open_refused_restore_input | "Restore has input" joins "Create has input" in the close-and-open question's condition | Restore card typed, no file open: Open saved work shows T33's Restore form and no dialog; closing asks T15 in its Restore form | 4 |
| sl4_finished_setup_read_only | An opened finished setup is the open item but is never written. | A Restore-made finished setup opens on step 5; editing a plate leaves its records unchanged and the file gains a Restore draft holding the edit | 4 |
| sl4_finished_setup_name | When an item becomes a finished setup its name record is rewritten | At Watching the item's name record reads Setup and the first 8 characters of Check's set id | 4 |
| sl4_no_delete_finished | Finished setups have no Delete (they record cards and plates that exist). | A finished setup row has Open only | 4 |
| sl5_mint_warning | a warning (amber, not a refusal) above Mint | T23 shown; Mint enabled | 5 |
| sl5_after_mint_question | The question T24 | T24 with Save and Not now; Not now keeps the close question | 5 |
| sl5_draft_replaced | The draft item becomes a finished setup | After Mint the item holds the card, the digest, kit notes equal to the text-file save's text, the kept draft and the replay record, kind finished setup | 5 |
| sl5_card_saved_in_file | counts as saved for SPEC_ui §8.3's close question, as a text-file save does | After a Mint with an open file, closing asks no card question and Close asks no T28 | 5 |
| sl5_change_after_mint_adds_no_item | nothing is written into the file, which keeps the finished setup as the Mint left it | After Mint a step-2 change is not due and begin_save writes nothing; the file is as Mint left it | 5 |
| sl5_change_after_mint_detaches | the close question counts the work as unsaved (T15, or T16 with a card minted since), and Save opens the Save as dialog | Mint, change a step-2 input: T39, nothing written; Mint again: not written either; Mint, then open step 2 and change nothing, or tick a first-word box: the file's items unchanged; Build my own: Mint, change a step-4 key field: nothing written | 5 |
| sl4_plate_on_opened_setup_stays_in_its_item | are written into that item: its plate (0x0006) and seat check (0x0007) records are replaced by Restore's | A finished setup opened, a plate typed: the file holds one item, kind 3, every record but 0x0006 and 0x0007 as it was | 4 |
| sl5_create_made_opens_plates | opens on step 3 (Plates) with its card and digest filled | A finished setup made by Mint, answered Open in Restore, opens Restore on step 3 with the card and digest filled and no plates | 5 |
| sl5_create_finished_setup_name | When an item becomes a finished setup its name record is rewritten | After a Mint with an open file, the item's name record reads Setup and the first 8 characters of the Minted card's set id | 5 |
| sl5_mint_keeps_inputs | the item keeps its Create draft record (kind 0x0002), holding the draft as it was when the Mint's save wrote it | Preset and BMO, Mint in an open file: the item (kind 3) holds one 0x0002, tier 2, equal to `to_draft()` right after the Mint, and one 0x000A, tier 2, equal to TIP_HEIGHT u64 LE, TIP_TIME u64 LE, NOW u64 LE, 0x00 | 5 |
| sl5_t24_save_keeps_inputs | Every finished setup a Mint makes, through T24's Save, from an open Create draft or as a second finished setup, holds these two records. | T24's Save (`first_save_create`): the same two records. Leg: Mint, clear the card (step-2 name change), Mint again: the second finished setup holds its own pair, and the first keeps its own | 5 |
| sl5_reopen_asks_first | Opening one that can continue, from the list or directly, opens no item and asks | Preset, one-item file, `open_both`: ok, `is_open()` true, `item_open()` false, Restore's and Create's drafts equal those of new models (T30's text is pinned by `sl5_gui_reopen_question`) | 5 |
| sl5_reopen_list_row | shows the kind "Minted Refugium, can continue" | Preset setup and a Create draft: row 0 is ("Minted Refugium, can continue", Some("Step 5: Plate plan"), deletable false). The list's Open on it leaves `item_open()` false and Restore's draft fresh. Leg, BMO: Some("Step 6: Backup kits"). In both legs the question's T30 reads with `<step>` filled ("Plate plan"; "Backup kits" for BMO) and `reopen_continue_label()` is "Continue at <step>" so filled | 5 |
| sl5_damaged_setup_opens_plates | any other finished setup opens as §SL-10 says, with no question. | A damaged file: the setup with its 0x0002 and 0x000A removed (`file_of`): opens in Restore on step 3, card filled, no question. Legs, each opens the same way: 0x000A of 24 and of 26 bytes; last byte 0x20, 0x40, 0x80; two 0x000A; 0x0002 with no 0x000A; 0x000A with no 0x0002; 0x0002 that does not load (`{"schema":999}`) | 5 |
| sl5_continue_opens_plate_plan | the question closes and Create shows that card on step 5 (Plate plan) | Preset, Continue: `current_step()` 5, Minted strings and digest equal the file's 0x0004/0x0005, `item_open()` and not `item_on_restore()`, `begin_save_with` None, no close question (`close_question_with` None), file bytes unchanged. `save_text()` equals the 0x0009 text. Leg, BMO: step 6. Leg, BMO with a Multisig path whose Not before is the date the day after NOW (Date mode), minted at NOW; Continue with the session's CreateModel clock at NOW + 2 days: step 6, the card and digest equal 0x0004/0x0005, `save_text()` equals 0x0009 | 5 |
| sl5_continue_change_detaches | After Continue, this section's rules after a Mint hold | Preset, Continue, change a step-2 input: the card clears, nothing is due for autosave or Save, `new_file_needed` is T39, the file is unchanged | 5 |
| sl5_continue_consented | at the replay record's tip, clock and consents | `same_seed_fixture("2of3-heir")` (ported from create_round.rs:393) minted in an open file: the Mint is refused, then same_seed is ticked and the card is Minted. Untick same_seed, then Close: the file's 0x000A last byte is 0x01. Reopen, Continue: step 5, card and digest equal the file's, `consent_ticked(SameSeed)` true, `save_gate().enabled` true. Leg (no file): Mint, tick same_seed, answer T24 "Not now", untick same_seed, then the first save (`first_save_create`): the last byte is still 0x01 | 5 |
| sl5_continue_busy | shows T12 "Opening…" in the question's message line with its three buttons disabled | Between the Continue press and the job's finish, the message is T12 and all three buttons are disabled. A second press starts no job | 5 |
| sl5_continue_other_card_refused | Any other result shows T31 | The 0x0005 record's text has its last character changed (`file_of`): Continue gives T31, Continue disabled, the other two enabled, no item open, Create's draft fresh. Then "Open in Restore" opens Restore on step 3. Legs, each giving T31, `item_open()` false, Create's draft fresh and the file unchanged: the 0x000A tip blocks + 1000; its tip time + 86400; its consents byte set to 0x01; its consents bits 1, 2 and 3 each set; the 0x0004 text edited; the 0x0009 text edited (the replayed kit notes differ from the 0x0009 record). Leg: an API that refuses (code 2) gives T31 | 5 |
| sl5_replay_bytes_each_consent | bit 0 same_seed, bit 1 reorder_slot, bit 2 lockup_slot, bit 3 lockup_no_window and bit 4 hot_cold_seed, bits 5 to 7 zero | A replay record with one consent set at a time (consents 1 to 4 and 0), tip 7/9, clock 11: byte 24 of `to_bytes` is `1 << i` for consent i, and `from_bytes` gives the record back | 5 |
| sl5_abandon_continue_restores_buttons | If that call cannot start, the question's three buttons are enabled again, its message line is empty, and a press of "Continue at <step>" tries again. | Continue pressed and its worker cannot start (job dropped), then `abandon_continue`: all three buttons enabled again, "Opening…" cleared (no message), and Continue runs again and opens the item | 5 |
| sl5_question_open_in_restore | "Open in Restore" opens the item as §SL-10 says. | Restore on step 3, card and digest filled, no plates, `item_on_restore()`, Create fresh, nothing due to save | 5 |
| sl5_question_go_back | "Go back" opens no item: from the list, the list shows again; from a direct open, the file closes | One-item file: Go back leaves `is_open()` false and the lock is free (a second open succeeds). Two-item file, from the list: the list shows again with the same rows, `is_open()` true | 5 |
| sl5_question_every_open | the answer is never written. | One-item file: open, answer Open in Restore, Close; Open saved work (the one-row list), Open: the question shows again; answer Continue, Close, open again: it shows again. The file's bytes are identical to those after the Mint throughout (no answer and no Close writes) | 5 |
| sl5_question_close_window | Closing the window while the question shows asks no close question and writes nothing. | With the question showing: `close_question_with` gives None, and the file is byte-identical | 5 |
| sl5_gui_reopen_question | with "Continue at <step>" (primary, *default*), "Open in Restore" and "Go back", in that order. | GUI: after T24's Save, the window is closed and the file is opened in a new window. T30 is shown, the three buttons are present in that order (Tab order), the focus is on "Continue at Plate plan" (a preset's setup), and the route is still Start. Then each answer is tried in a fresh window. Continue: `Route::CreateSetup`, `CreateBridge.get_step()` 5, step 6's rail item disabled. Open in Restore: `Route::Restore`, step 3. Go back: `Route::Start`, and the lock is released (`lock_held` false) | 5 |
| sl6_synced_warning | the dialog shows under the field (amber, a warning that blocks nothing) T25 | A path under `Dropbox` shows T25; Save still writes | 6 |
| sl7_weak_password | A weak password is a warning on every network, never a refusal. | An 8-character password shows T26 and saves | 7 |

## SL-15 Errata (walk and architect rulings against existing text)

One line each: the old text (as at origin/main), what it becomes, and why.

- **SL-E1 (architect §1).** Plan §3a (at design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L330 "The parameters are stored in the file's header, so they can be raised later") becomes "The parameters are fixed per format version; a new version raises them". Why: a stored field is a visible per-file field the deniable design forbids (architect §1, "fixed per format version").
- **SL-E2 (walk step 2 (a)).** Plan §3a's floor (at design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L330 "floor: zxcvbn score 3 or more and 12 characters or more") becomes a warning, never a refusal, shown below that score or length on every network (§SL-13). Why: Brian, "warn on signet and everywhere else so testing goes faster".
- **SL-E3 (architect §2, §3).** Plan A5 (at design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L1585 "Encrypted profile file (Argon2id + ChaCha20-Poly1305,") splits: A5a is this container, its KDF, XChaCha20-Poly1305, the weak-password warning, atomic writes, the lock and the parser fuzz target (this spec); A5b is the secret arena, dump controls, auto-lock, backup-location checks and the hot seed, due when a secret first enters the file. Why: architect §2 "Split A5", and §3 "XChaCha20-Poly1305 (plan A5 says ChaCha20-Poly1305)".
- **SL-E4 (architect §2).** Plan's dependency row (at design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L4533 "| A5 | A0, M0d |") becomes two rows, "A5a: A0" and "A5b: A0, M0d, A5a". Why: only the hot seed needs M0d (`hot_public_record`), and it is A5b's.
- **SL-E5 (walk step 2, filenames).** SPEC_ui §10.3 (at design/SPEC_ui_refugium_wallet.md@origin/main:L5321 "is one file per profile, encrypted under a") becomes "is kept in save files the holder names, each encrypted under a password the holder types". Why: Brian, "Can't we have a filename?", then "I agree with your recommendation" (holder-named files, superseding architect §6).
- **SL-E6 (walk step 2, filenames).** SPEC_ui §10.3 (at design/SPEC_ui_refugium_wallet.md@origin/main:L5322-L5324 "It lives in a non-synced application-data folder, marked for exclusion from Time Machine and File History, with the exclusion checked at each start.") becomes "The save dialog starts in the application-data folder and the holder may choose another; a folder that looks synced is warned (§SL-12)"; v0 marks no save file for backup exclusion (A5b, §SL-18 item 8). Why: the holder picks the folder (walk step 2), so the app cannot keep the file in one excluded folder.
- **SL-E7 (architect §1, walk step 2 (a)).** SPEC_ui §10.3 (at design/SPEC_ui_refugium_wallet.md@origin/main:L5324-L5325 "The plan sets the KDF parameters, the passphrase strength floor and the auto-lock timeout.") becomes "Each format version fixes its KDF parameters; a weak password is warned, never refused; the plan sets the auto-lock timeout (A5b)." Why: as SL-E1 and SL-E2.
- **SL-E8 (walk step 2).** SPEC_ui §10.3's screen text (at design/SPEC_ui_refugium_wallet.md@origin/main:L5326 "The passphrase screen says") says "password", and v0's dialog shows T3 (§SL-4). Why: the walk's word is "password" throughout ("asks a new password twice").
- **SL-E9 (architect §2).** SPEC_ui §10.3 "This round" (at design/SPEC_ui_refugium_wallet.md@origin/main:L5375-L5377 "No profile file exists (plan A5 is not this round's), so Refugium stores nothing between sessions (*pending* MD23-5) but the scan record [D24-E6] and the remembered cookie files [D24-E17]. It writes exactly four kinds of") gains a fifth kind: save files at the paths the holder names, with `<name>.lock` and, while one is replaced, `<name>.tmp` beside each, and from phase 2 `last-save-path` (and its `.tmp`) in the config folder. Why: architect §2 "gain the fifth file".
- **SL-E10 (architect §2).** SPEC_ui MD23-5 (at design/SPEC_ui_refugium_wallet.md@origin/main:L6272 "MD23-5 Storage without plan A5.") is superseded by this spec: (c) "wait for A5" is what happened, with A5a's v0 file. Why: architect §2.
- **SL-E11 (walk step 1 (i)).** SPEC_ui §8.3's close question (at design/SPEC_ui_refugium_wallet.md@origin/main:L4915 "The close question counts only a save") also asks for unsaved Create work (T15, T16), and from phase 5 counts a card whose kit notes are held in the open file as saved (§SL-11). Why: Brian, "please help me to not lose my work".
- **SL-E12 (walk step 3).** SPEC_ui §6 (at design/SPEC_ui_refugium_wallet.md@origin/main:L4014 "The start screen offers three buttons") offers four: "Open saved work" after "Open a setup from its plates". Why: walk step 3, "Home gains Open saved work".
- **SL-E13 (architect §2).** SPEC_ui §8.3 (at design/SPEC_ui_refugium_wallet.md@origin/main:L4295 "This round has no SeedHammer fork, Sitting image, signer transport or profile file,") drops "or profile file": the save file is v0 of it. Why: architect §2, "v0 IS plan A5's profile file".
- **SL-E14 (walk step 6).** SPEC_ui §12.1 (at design/SPEC_ui_refugium_wallet.md@origin/main:L5475 "and stores nothing but the scan record") from phase 4 also stores a Restore draft in the open file when the holder saves. Why: Brian "Agree" to walk step 6.
- **SL-E15 (standing rule, 2026-11-07).** SPEC_ui §10.1 (at design/SPEC_ui_refugium_wallet.md@origin/main:L5243-L5244 "The profile passphrase and the RPC password (§4.2, §10.3) use the same widget") holds from A5b; until then v0's password fields are masked stock fields (§SL-2). Why: Brian's standing rule, secret-rule conflicts are warned and the work proceeds, assuming offline.
- **SL-E16 (architect, plan STOP 1).** Plan §3a (at design/IMPLEMENTATION_PLAN_mr_gui_v1.md@origin/main:L330 "A5 names the slowest supported machine and an upper bound for one unlock there") becomes "A5a raises the passes until one unlock of the release build takes at least 1 s on the reference machine"; this spec's §SL-2 and §SL-18 item 4 (at design/SPEC_gui_save_load_v0.md@origin/main:L604 "phase 1 names the slowest supported machine") change to match. Why: no list of supported hardware names a slowest machine, and an unlock on it is never shorter than on any supported machine, so 1 s on one supported machine proves the floor.
- **SL-E17 (architect, plan STOP 2).** §SL-9 (at design/SPEC_gui_save_load_v0.md@origin/main:L337 "one row per item in file order") lists, and counts for "exactly one item", only items whose kind this build opens; others are kept and not shown, and a file with none is T14. Why: the format already keeps such records (§SL-2) and T14 already says the file holds nothing this version can open; a row the holder cannot act on adds text and no step. So no list shows a finished setup before phase 4, and its TRACE row is sl4_no_delete_finished (architect saveload-p3-names).
- **SL-E18 (architect, plan r1 I-5).** §SL-2 "Creating", §SL-4's check 2, step 4 and autosave bound, and §SL-7 "Changed" (at design/SPEC_gui_save_load_v0.md@origin/main:L213 "begins `scan-records.`") gain: the lock held across the first save's re-check and rename, with T11 in the Save dialog; reserved names compared without case and after resolving the folder; the 2 s bound stated for saves under 1 s; and the slot 0 nonce in "Changed". Why: each closes a case where a file is overwritten or work lost, using texts the spec already has (FOLLOWUPS saveload-spec-r1-m1, r1-m8, r2-m3, r3-m1).
- **SL-E19 (architect, plan r1 I-6).** §SL-9's T28 (at design/SPEC_gui_save_load_v0.md@origin/main:L360 "When Close would end Create while") and §SL-6's card-only close question apply with a file open in phases 1 to 4 only; from phase 5 the Mint-time save holds the card in the file, so neither can be asked, and phase 5 removes Close's T28 branch. Why: §SL-11 "The card's close question" makes the card saved; a question no route reaches cannot be tested.
- **SL-E20 (architect, whole-diff r1 Q1, Q2).** §SL-2 "Writing" (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension).") and "The lock" (at design/SPEC_gui_save_load_v0.md@origin/main:L140-L141 "The lock is on a separate file because each save renames a new file into place.") gain: the `.tmp` created new, a regular file left at its name removed first, any other entry a T17 naming the `.tmp`; and a save file opened through a symbolic link resolved once, its lock, `.tmp`, rename and texts beside and naming the file it names. Why: each closes a case where a save wrote through a file or link the holder never named, or two windows held one file under two locks (whole-diff s1 I-1, I-3), using texts the spec already has.
- **SL-E21 (architect, whole-diff P2 O-1).** §SL-4's check 2 (at design/SPEC_gui_save_load_v0.md@origin/main:L213 "begins `scan-records.`") gains `cookie-paths`, the remembered cookie files' list (SPEC_ui §4.2.1 "Remembered cookie files"), which Refugium writes in the app-data folder by renaming `cookie-paths.tmp` over that name. Why: a save file named `cookie-paths` there was accepted and later replaced, without a word, when a Connect remembered a cookie file (whole-diff-saveload-p2 O-1, FOLLOWUPS saveload-whole-diff-p2-o1); `cookie-paths.tmp` is already refused by the `.tmp` rule, and T6b's text is unchanged.
- **SL-E22 (architect, cross-feature I-1; Brian 2026-11-09).** §SL-2 "Writing" (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension)."), as SL-E20 amended it, is partly reversed: a save never removes an entry at its `.tmp` name, a regular file included, and fails with the new T17b (§SL-7 "In the way") naming the `.tmp`; only app-data's `last-save-path` still removes a `.tmp` it left. Why: the holder's own file (a card text, a file opened through Open) at `<save>.tmp` was removed without a word by the next autosave (review-saveload-cross-feature I-1); T17's OS error gave the holder no step, and the step it suggests (delete) can lose that same file.
- **SL-E23 (architect, cross-feature I-2; Brian 2026-11-09).** §SL-6 (at design/SPEC_gui_save_load_v0.md@origin/main:L288 "Closing Refugium asks the close question when work would be lost") gains "Exports and the open file": every export refuses, with the new T29, a path whose `.lock` is held by any window, before the Replace question; and §SL-2's `.tmp` and `.lock` names drop the file name's trailing dots and spaces (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "The `.tmp` name is the whole file name with `.tmp` appended (never a replaced extension)."). Why: an export with Replace wrote a text file over the open save file, which the next save then refused with T20 and the close question did not count, so the work was lost (review-saveload-cross-feature I-2); on Windows `w.dat.` named the same file under another lock.
- **SL-E24 (Brian 2026-11-09, FOLLOWUPS saveload-spec-r2-m6).** §SL-9 (at design/SPEC_gui_save_load_v0.md@origin/main:L358 "ends nothing: the screen stays, with the failure's text in the") gains "Close without saving": after a Close whose save fails, the save line also shows this button, which ends the open item without the save (changes since the last save dropped, the file not written, nothing more asked) and goes away at the next save, the end of the item or Go back. Why: Brian 2026-11-09, r2-m6: with a write that fails every time (T17 on a read-only folder, T21), Close never ended the item, so the holder reached no other item of the file without closing the window.
- **SL-E24a (Brian 2026-11-09, architect saveload-p3-names Q1 and Q2).** §SL-9 (at design/SPEC_gui_save_load_v0.md@origin/main:L369 "shows that file's list without asking") gains two rulings. (1) "Open saved work" with a file open and no open item shows that file's list as a one-row list when the file holds one item; only the Open dialog's own open of a one-item file opens it directly. (2) §SL-9 "Delete" (at design/SPEC_gui_save_load_v0.md@origin/main:L352 "saves at once; the list stays."): when the save that removes the item fails, the row stays and the failure's text (§SL-7) shows above the list's rows; when that failure is T20 (the file changed underneath), the list closes, with T20 on the start screen (this placement is the architect's recommendation in Q2; Brian's words are "the list closes"). Why: Brian 2026-11-09 on the P3 builder's STOP: the list is the only way to Delete a sole draft (Q1), and a failed Delete needed a place for its text, which also shows why the row stayed (Q2).
- **SL-E25 (architect, P6 names).** §SL-12 (at design/SPEC_gui_save_load_v0.md@origin/main:L443 "has a folder component that names a sync service") gains: the path is the field's text as typed, split at every `/` and `\` on every platform; the last piece is the file name and is never checked (a path ending in a separator has every piece checked); pieces are compared as they are, no `~`, `.` or `..` resolved, no home folder joined, nothing trimmed, each listed name and the `OneDrive - ` prefix without ASCII case; `<component>` is the first matching piece from the left, as the path spells it; an empty path gives no T25; T25 shows whatever else the dialog shows (busy, a message). Why: one rule a test runs on every platform; the holder reads the folder as they typed it; the leftmost match is the service's own folder (`Google Drive` before `My Drive`, `Dropbox` before a `Sync` inside it); a wrong T25 costs one line, never a refusal.
- **SL-E26 (architect, P7 names).** §SL-13 (at design/SPEC_gui_save_load_v0.md@origin/main:L454 "is shorter than 12 characters (Unicode scalar values)") gains: the length and the zxcvbn score are both of the field's text as typed (never its NFKD form), scored with no user inputs; an empty "Password" is weak, so the warning shows from the dialog's opening; "Password again" is not checked; T26 is Signet's, and every other network (mainnet, testnet, regtest) shows T27. Why: §SL-13 states the rule on the field, which holds the typed text, and NFKD is only §SL-2's key step; T26 names Signet, so it would be wrong on any other network, while T27 is true on all of them.
- **SL-E27 (Brian 2026-11-10, whole-diff P6+P7 s1 M2).** §SL-12's list (at design/SPEC_gui_save_load_v0.md@origin/main:L447-L449 "`pCloud Drive`, `MEGA` or `Sync`") gains `CloudStorage`, macOS's File Provider folder `~/Library/CloudStorage` (OneDrive-*, Google Drive, Dropbox, Box): a piece that is `CloudStorage`, without ASCII case, names a sync service as SL-E25 rules for every listed name: on its own, with no `Library` piece before it and no home folder joined, on every platform, as the path is typed; the leftmost-match rule is unchanged, so a path under it shows `CloudStorage` (before `OneDrive-Personal` or `My Drive`); T25's text is unchanged. Why: Brian, 2026-11-10: "Add CloudStorage"; macOS OneDrive's folder `OneDrive-<Org>` (no spaces around the dash) matched no listed name, so a holder saving there saw no T25; one listed name, like `Mobile Documents` (iCloud's folder under `~/Library`), keeps SL-E25's one piece-by-piece rule, and a wrong T25 costs one line.
- **SL-E28 (Brian 2026-11-10, whole-diff P3 s2 M6).** §SL-9 "Delete" (at design/SPEC_gui_save_load_v0.md@origin/main:L352 "saves at once; the list stays.") gains: when the save that removes the item fails, T17b's and T20's save advice is not shown; T17c "Not deleted: something is in the way at <path>. Move or rename it, then delete again." (its `<path>` the `.tmp`, as T17b's) shows in place of T17b, above the list's rows, and T20b "Not deleted: <file name> changed or moved since it was opened. Open it again, then delete." shows in place of T20, on the start screen once the list closes (SL-E24a); T17, T18 and the rest of SL-E24a are unchanged. Why: Brian, 2026-11-10: "Delete wordings"; neither the list nor the start screen has a Save control, so "save again" could not be done there.
- **SL-E29 (Brian 2026-11-10, whole-diff P6+P7 s1 M2).** §SL-12 (at design/SPEC_gui_save_load_v0.md@origin/main:L448 "begins `OneDrive - `") gains `OneDrive-`: a piece that begins `OneDrive-`, without ASCII case (macOS OneDrive's folder `OneDrive-<Org>`, `OneDrive-` alone included), names a sync service as SL-E25 rules for every listed name, outside `CloudStorage` too; `OneDrive -Work` (no space after the dash) still names none, the leftmost-match rule is unchanged (a path under `CloudStorage` still shows `CloudStorage`), and T25's text is unchanged; SL-E27's Why (`OneDrive-<Org>` matched no listed name) describes the list before this erratum. Why: Brian, 2026-11-10: "Yes, warn"; a holder saving in a stand-alone `OneDrive-<Org>` folder saw no T25.
- **SL-E30 (Brian 2026-11-10, whole-diff P6+P7 s1 N1).** §SL-13 (at design/SPEC_gui_save_load_v0.md@origin/main:L455 "scores below 3 in zxcvbn") becomes "zxcvbn 3.1.1's score (its first 100 characters) is below 3": the score is that of the zxcvbn release the build locks, which reads only a password's first 100 characters, so a weak 100-character start shows T26 or T27 whatever follows; the length rule and SL-E26 are unchanged, and the behaviour is unchanged. Why: Brian, 2026-11-10: "Document it"; the text said nothing of the 100-character limit.
- **SL-E31 (architect, whole-diff P4+P5 s1 I-2).** §SL-11 (at design/SPEC_gui_save_load_v0.md@origin/main:L432-L433 "moving between steps alone, or a change that leaves the card (a first-word tick), writes nothing") gains: a Mint again that gives the same card (SPEC_ui §8.3's Mint pressed again on the Minted page with no change that cleared the card) writes nothing: no second finished setup is written, the finished setup stays the open item, and the card's close question is unchanged. A Mint after a change that cleared the card still makes the new draft a second finished setup. After a failed Mint save, a Mint again of the same card starts no save, and the next Save tries it again (§SL-7). The kit notes are not part of the card: a Mint again that gives the same card writes nothing when its kit notes name a later tip too, the finished setup keeps the kit notes of the Mint that wrote it, and the card's close question counts the card as held, as SPEC_ui §8.3 keeps a same-card Mint's saved state (at design/SPEC_ui_refugium_wallet.md@origin/main:L4907 "Mint that gives the same card keeps it, as it keeps the card's saved state"). Why: finished setups have no Delete (§SL-9), so each further press would add a byte-identical setup the holder can never remove; the text named only a change that clears the card as new work, so the builder chose this edge (build report P5 decision 4). mr's kit notes print the tip of the Mint (fold-1 re-review I-1), so a key that held them made every Mint after a new block new work; the first Mint's notes name the earlier tip, from which a rescan misses nothing.
- **SL-E32 (architect, whole-diff P4+P5 s1 I-4).** §SL-10 (at design/SPEC_gui_save_load_v0.md@origin/main:L391-L392 "input in Create or Restore that is not the open item is unsaved work: that screen's save line reads T8b") gains: while the save line shows a failed Close's text (§SL-9, SL-E24), Create's and Restore's screens both show that text in place of T8b, so a Close pressed on the screen that is not the open item's shows its failure, beside "Close without saving". While that text shows, Save on either screen tries the open item's save again (§SL-7), in place of §SL-10's (at design/SPEC_gui_save_load_v0.md@origin/main:L390 "saves nothing and shows T8b in the save line"); once that save starts, the screen that is not the open item's reads T8b again (whose Close is beside Save), as after any save. Why: §SL-9 says the screen stays "with the failure's text in the save line"; with T8b in its place, the holder saw no failure and no reason for the button; T17b's "then save again" then named a Save that saved nothing on that screen (fold-1 re-review I-2).
- **SL-E33 (Brian 2026-11-16, reopen walk).** §SL-11 (at design/SPEC_gui_save_load_v0.md@origin/main:L428 "the item's Create draft record (kind 0x0002) is removed") becomes "the item keeps its Create draft record (kind 0x0002) … and gains a Mint replay record (kind 0x000A …)". Why: Brian ruled that a minted setup with no engraving recorded can be continued in Create, and only the kept inputs and the Mint's tip and consents can rebuild its Minted card.
- **SL-E34 (Brian 2026-11-16, reopen walk).** §SL-10 (at design/SPEC_gui_save_load_v0.md@origin/main:L403-L405 "Restore opens on step 5 (Check); a finished setup with no plate record (a Create-made one,") gains: a finished setup that can continue asks T30 first, and only its "Open in Restore" opens it so (§SL-11 "Continuing a minted setup"). Why: Brian's ruling, "ask on open".

- **SL-E35 (Brian 2026-11-16, walk item 14; architect-close-and-open).** §SL-5 (at design/SPEC_gui_save_load_v0.md@origin/main:L249 "Refused while work is open.") and §SL-9's T8c sentence (at design/SPEC_gui_save_load_v0.md@origin/main:L370 "the password. From phase 3, while a file is open and an item is open, T8 reads T8c") become the close-and-open question, T32 to T35, and T8, T8c and T8c's Restore form are removed. Why: Brian ruled the dead end ("close first, in a new window") out: ask, and when the work is saved ask anyway. The architect called it SL-E34; SL-E34 was taken by the reopen fix, so it is SL-E35.
- **SL-E36 (Brian 2026-11-16, walk items 15 to 17; architect-word-gap-audit G1, G2, G3, G8).** §SL-6 (at design/SPEC_gui_save_load_v0.md@origin/main:L297 "With an open file whose saves") becomes the buttons "Save" (primary, default), "Close without saving" (amber) and "Go back"; every modal takes the focus on its default button, keeps Tab inside, and Esc is its Go back; §SL-9's failed Close (at design/SPEC_gui_save_load_v0.md@origin/main:L358 "ends nothing: the screen stays, with the failure's text in the") asks the close question instead of showing a button beside the save line, which supersedes SL-E24's button; G8 corrected (coordinator ruling, 2026-11-16): that question's "Save" and "Close without saving" end the item as a successful header Close does and never close the window. §SL-9's failed header Close's question is in its header form, which names the work and not the app: T36, T37, their Restore forms, and T28 for a Minted Refugium alone. When the failure is T20 the file is no longer open: Close ends nothing and asks nothing, and the save line's T20 says what to do. Why: Brian's rulings after the Word comparison: one close question for every close, with Save, and keyboard focus that stays in a question.
- **SL-E38 (Brian 2026-11-16 item 10, walk 2026-11-20 H-9).** One Refugium per file: Close closes the file (at design/SPEC_gui_save_load_v0.md@origin/main:L357 "the file stays open and its key held"); "Create a Refugium" while a file is open is New, never a return to that Create (at design/SPEC_gui_save_load_v0.md@origin/main:L286 "returns to that Create, as today"); fresh work is never "a new item of the open file" (at design/SPEC_gui_save_load_v0.md@origin/main:L367 "is a new item of the open file"). A file this version writes holds exactly one item, for its whole life; a change that makes another Refugium is saved only into a new file (Save as); a file an earlier version saved with several items is read only; the title and the file line name the file. Why: Brian's walk H-9, "we need to revamp file handling workflow. It is not clear why one file holds multiple work sessions. And which file one is in is not displayed to user." Design: design/FIX_file_workflow.md.
- **SL-E37 (Brian 2026-11-16, GUI holder words).** The T-texts of §SL-2 to §SL-12 (at design/SPEC_gui_save_load_v0.md@origin/main:L199 "Under the password fields, T3") follow Brian 2026-11-16 items 11-13: the text blocks that `slp1_texts_match_spec` and `mut_p5_texts_match_spec` read now say Refugium, Refugium Wallet and plate where they said setup, card and Refugium (the app) or mr-gui; prose quoting the old words (a walk's quoted text, the T-text names in tables) is updated in the docs pass. Why: GUI holder texts follow Brian's vocabulary ruling and the spec stays the authority, with no silent disagreement between a text and its spec block.
- **SL-E39 (Brian 2026-11-23, product point P11; FIX_saveload_export_same_file).** §SL-6 "Exports and the open file" (at design/SPEC_gui_save_load_v0.md@origin/main:L136 "While a window has a save file open it holds an exclusive OS advisory lock on") also refuses any name of this window's open save file by file identity (Unix device and inode, Windows volume serial number and file index), whether or not its `.lock` is there, and refuses with the new T49 when the identity cannot be read; the export list names Refresh the wait and Move forward's PSBT Save, which already checked (balance_round.rs:557). Why: a hard link, stream name, short name or bind mount of the open file has no `.lock` under its name, so Replace wrote the export over the open save file (security sweep row `rw-saveload-hardlink-export-overwrite`, graded I); Brian: "i will forget if we don't fix it now."
- **SL-E40 (architect ruling 2026-11-23 under Brian's P11; FIX_saveload_export_same_file).** §SL-6 "Exports and the open file" (at design/SPEC_gui_save_load_v0.md@origin/main:L136 "While a window has a save file open it holds an exclusive OS advisory lock on") also refuses, with the new T50, a path that is any name of a file another window holds open: every window holds a shared lock on its open save file itself (flock on Unix; on Windows one byte at 2^62), moved to the new file at each save, and the export tries an exclusive lock on its path; a failure to take or test that lock fails closed (T19, T17, T49). Why: SL-E39's identity check sees only this process's open files, and each window is its own process, so a hard link, stream name, short name or bind mount of another window's open file, or that file with its `.lock` deleted, was still written over by Replace; Brian: "i will forget if we don't fix it now."
- **SL-E41 (Codex audit 2026-12-05 item rwa-2, graded I; FIX_cx1205_rw_saveload).** §SL-7 "Changed" (at design/SPEC_gui_save_load_v0.md@origin/main:L318 "A save finds the open file missing, of another size, with another salt, or with a slot 0 body nonce other than the one this window last read or wrote") also refuses a slot 0 wrap other than the one this window last read or wrote. Why: a save into a file whose wrap had changed on disk re-sealed the body under the key this window holds and reported success, and the password then no longer opened the file (row rwa2_save_refuses_a_damaged_wrap).
- **SL-E42 (Brian 2026-12-27; SPEC_save_file_tiers_v0_2 §2.1).** §SL-2 "Layout" (at design/SPEC_gui_save_load_v0.md@origin/main:L79 "48 × 65,536 | hidden slots 1 to 48: CSPRNG fill in v0, written only at creation") becomes three slots of slot 0's size: slots 1, 2 and 3, each 1,048,576 bytes, at 1,048,608, 2,097,184 and 3,145,760, each with a body plaintext of 1,048,368 bytes, where a hidden slot had (at design/SPEC_gui_save_load_v0.md@origin/main:L83 "is 65,328 bytes."). Slot 1 is kept for tier 2; slots 2 and 3 are spare. The salt, slot 0, the file's size and the version byte 0x00 do not change, so every older file opens. Why: Brian, "Reserve space for private keys. Remember we want plausible deniability so file size in total and in each section must be the same for all wallets."; the 48 small slots were never used.
- **SL-E43 (SPEC_save_file_tiers_v0_2 §2.2).** §SL-2 "Writing" (at design/SPEC_gui_save_load_v0.md@origin/main:L129 "A save never writes bytes outside [32, 1,048,608) differently from the bytes it read.") gains: slots 1 to 3 are written when a file is created and never again, by any version of the program; a later version that adds, changes or removes keys, or changes a password, writes a new file with a new salt, a new K1 and new fill. Why: two copies of one file, from different days, then never differ outside slot 0, so a backup or a synced folder cannot show that keys were added.
- **SL-E44 (SPEC_save_file_tiers_v0_2 §2.4, §4.2).** No slot index is derived: §SL-2 "Key derivation" (at design/SPEC_gui_save_load_v0.md@origin/main:L89 "the derived slot index is 1 + (the next 8 bytes read as a little-endian u64, mod 48).") leaves the last 8 bytes unused, and §SL-2 "Opening" (at design/SPEC_gui_save_load_v0.md@origin/main:L103 "then always tries both slot 0's wrap and the derived slot's wrap, so") tries slot 1's wrap second, for every password. The output stays 40 bytes, because Argon2's output depends on its length. Why: tier 2 has one fixed place, and a version that builds tier 2 does the same work as this one.
- **SL-E45 (SPEC_save_file_tiers_v0_2 §4.3).** T13 in §SL-5 (at design/SPEC_gui_save_load_v0.md@origin/main:L273 "Wrong password, or this is not a readable Refugium Wallet save file, or a newer version of the program made it.") becomes, in place: "Wrong password, or this is not a readable Refugium Wallet save file. A damaged file and a file from a newer version give the same message." Why: a file carries no version, so the program cannot say which of the three it is, and the holder should know that the password may be right.
- **SL-E46 (SPEC_save_file_tiers_v0_2 §2.3).** §SL-0 (at design/SPEC_gui_save_load_v0.md@origin/main:L26 "No hidden tiers, no second password") gains what is kept for tier 2, private key material under a second password, which no version writes yet: it lives in slot 1, always; the second password goes through the same key derivation with the same salt and cost, and its wrap key is the first 32 bytes; slot 1's wrap plaintext is K2, then K1, then 64 zero bytes (K2 is 32 bytes from the OS CSPRNG; with K1 there, the second password alone opens both tiers), and K2 seals slot 1's body; record kinds 0x0100 to 0x01FF are for private key material and stand in slot 1's body only; nothing in slot 0 and no text says whether a tier 2 exists. Until it is built, a private key is refused in every slot, as today; then the rule is lifted for slot 1 only, and a private key in slot 0 stays refused for good. Why: the format then need not change when tier 2 is built.
- **SL-E47 (Brian 2026-12-27; SPEC_no_trace_v0_2 §4.7).** The record kinds (at design/SPEC_gui_save_load_v0.md@origin/main:L394 "Kinds: 0x0004 card text (home tier 2), 0x0005 card digest (home") gain two, both of home tier 1, one of each in an item at most. 0x0015, what was read from the chain: UTF-8 JSON with the version `"v":1`, the watched wallet's name, the chain, the first and the last block read, a block at least 100 below it, and each payment found (transaction id, output, amount, address chain and index, height, time, and what spent it). It holds no address and no descriptor in clear, only the first 8 bytes of the SHA-256 of each descriptor. 0x0016, the grid's row order, Your order and the dismissed notices of this Refugium. Both are written by themselves, and only when something changed: 0x0015 at the same moments as a draft (a change arms the same timer) and every 20,000 blocks of a long reading, 0x0016 when the page is next left or a save is due, both at the latest when the item or the window closes. Above 2,000 payments 0x0015 is not written, but for one without payments when the one in the file lacks a payment it should have. When a body is too large for section 0, 0x0015 is left out before T21 shows. A failed save of the two shows no text. A record that does not read is treated as absent. Why: nothing about a Refugium stays on the computer outside the save file, and the next opening reads only the blocks that came since.
- **SL-E48 (Brian 2026-12-27; SPEC_no_trace_v0_2 §4.8).** §SL-8 (at design/SPEC_gui_save_load_v0.md@origin/main:L336 "The path is kept in Refugium's own settings, the file `last-save-path` in the app-data") is gone: the path of the last save file is not kept, no file `last-save-path` is written, and the Open dialog's "Open from" always starts as §SL-3 says. The name stays reserved (§SL-3, T6b), so an older file of that name is not written over. Rows `sl2_last_file` and `slp2_last_file_written_atomic` go; `nt_last_file_not_kept` stands in their place. Why: the path tells that a save file exists, and where.

No spec text affected by: walk step 4 (the T1 note is new text; no spec line says unsaved input survives a crash), walk step 7 (no spec line on windows or locks of a profile file), architect §4 (no spec line lists the file's record kinds), architect §5 (the write rule matches §10.3's "atomic writes" in plan A5) and architect §7 (hazards, all honoured above).

## SL-16 Rulings record

One line per ruling: does it contradict existing spec or plan text?

| Ruling | Contradicts existing text? |
|---|---|
| Walk step 1, Create draft of inputs | No spec text affected (§10.3 already lists draft setups) |
| Walk step 1, Save on every Create and Restore screen | No spec text affected (new control) |
| Walk step 1, Mint replaces the draft | No spec text affected (new behaviour, phase 5) |
| Walk step 1 (i), close warning | Yes: SL-E11 |
| Walk step 1 (ii), close first | Superseded: SL-E35 |
| Walk step 1 (iii), save on any step | No spec text affected |
| Walk step 2 (a), weak password warned | Yes: SL-E2, SL-E7 |
| Walk step 2 (b), mismatch refused | No spec text affected |
| Walk step 2 (d), cancel | No spec text affected |
| Walk step 2, holder-named files, existing name refused | Yes: SL-E5, SL-E6 (and architect §6 superseded) |
| Walk step 2, autosave | No spec text affected |
| Walk step 3, "Open saved work" | Yes: SL-E12 |
| Walk step 3 (a), last file | Yes: SL-E9 (the settings file is a written file) |
| Walk step 3 (b), wrong password text, unlimited retries | No spec text affected |
| Walk step 3 (c), list, one item opens directly | No spec text affected |
| Walk step 3 (d), Delete on drafts | No spec text affected |
| Walk step 4, no crash copy before the first save | No spec text affected |
| Walk step 5, Mint warning and question | Yes: SL-E11 (the card's close question, phase 5) |
| Walk step 6, Restore draft | Yes: SL-E14 |
| Walk step 7, second window refused, OS lock | No spec text affected |
| Walk SCOPE, phases | No spec text affected (this file's §SL-1) |
| Architect §1, KDF fixed per version | Yes: SL-E1, SL-E7 |
| Architect §2, one format, A5 split | Yes: SL-E3, SL-E4, SL-E9, SL-E10, SL-E13 |
| Architect §3, layout and XChaCha20-Poly1305 | Yes: SL-E3 |
| Architect §4, contents and home tiers | No spec text affected |
| Architect §5, write rule | No spec text affected |
| Architect §6, fixed name, no dialog | Superseded by the walk (holder-named files); its spec effect is SL-E5, SL-E6 |
| Architect §7, hazards | No spec text affected |
| Architect N1, forgotten password | Dissolved by the walk: save under a new name; no spec text affected |
| Standing rule, secret conflicts warned | Yes: SL-E15 |
| Architect plan STOP 1, reference machine | Yes: SL-E16 |
| Architect plan STOP 2, items this build cannot open | Yes: SL-E17 |
| Architect plan STOP 2 and STOP 3, D-15 to D-18 | No spec text affected |
| Architect plan r1 I-5, four parked minors | Yes: SL-E18 |
| Architect plan r1 I-5, r1-m2, r1-m3, r2-m4, r2-m5 | No spec text affected |
| Architect plan r1 I-6, close question from phase 5 | Yes: SL-E19 |
| Architect whole-diff r1 Q1 and Q2, .tmp and linked files | Yes: SL-E20 |
| Architect whole-diff r1 Q3, s1 I-2 and s2 I-1 to I-4 | No spec text affected |
| Architect whole-diff P2 O-1, cookie-paths reserved | Yes: SL-E21 |
| Architect cross-feature I-1, a save never removes its `.tmp` | Yes: SL-E22 |
| Architect cross-feature I-2, exports refuse the open save file | Yes: SL-E23 |
| Brian 2026-11-09, r2-m6, Close without saving | Yes: SL-E24 |
| Brian 2026-11-09, architect saveload-p3-names Q1 and Q2, the one-row list and a failed Delete | Yes: SL-E24a |
| Architect P6 and P7 names, synced and weak edge cases | Yes: SL-E25, SL-E26 |
| Brian's CloudStorage ruling, whole-diff P6+P7 s1 M2 | Yes: SL-E27 |
| Brian's Delete wordings, whole-diff P3 s2 M6 | Yes: SL-E28 |
| Brian's `OneDrive-` ruling, whole-diff P6+P7 s1 M2 | Yes: SL-E29 |
| Brian's zxcvbn wording, whole-diff P6+P7 s1 N1 | Yes: SL-E30 |
| Architect, whole-diff P4+P5 s1 I-2 (a Mint again of the same card) and I-4 (a failed Close on the other screen) | Yes: SL-E31, SL-E32 |
| Brian 2026-11-16, reopen walk: ask on open for a minted, unengraved setup | Yes: SL-E33, SL-E34 |
| Architect rw#163 I-1, the save file and `.lock` created 0600 on Unix | No spec text affected (new sentences in §SL-2 "Writing" and "The lock") |
| Brian 2026-11-23 P11, exports refuse the open save file by file identity, this window's or another's | Yes: SL-E39, SL-E40 |
| Codex audit grading 2026-12-05 rwa-2, a save also checks slot 0's wrap | Yes: SL-E41 |
| Brian 2026-12-27, two tiers, sections of one size, tier 2 only reserved (SPEC_save_file_tiers_v0_2) | Yes: SL-E42 to SL-E46 |
| Brian 2026-12-27, no trace between runs, in the app or in Bitcoin Core (SPEC_no_trace_v0_2) | Yes: SL-E47, SL-E48 |

## SL-17 Tests

**Existing tests that change** (the gate checks each name exists):

| Test | Why |
|---|---|
| mr-gui behaviour::start_screen_lists_every_profile | §SL-5: four start buttons |
| mr-gui keyboard::keyboard_only_from_start_to_a_screen | §SL-5: the start screen's traversal has four buttons |
| mr-gui round_screens::round_entry_points | §SL-5: the start screen's controls gain "Open saved work" |
| mr-gui create_round_behaviour::create_close_question_unsaved | §SL-6: the Minted fixture has unsaved Create input, so the question is T16 |
| mr-gui create_round_behaviour::create_print_button | §SL-6: after the text-file save, closing still asks T15 (the draft is not saved) |
| mr-gui create_round_behaviour::fold_r1_i2_close_question_on_every_route | §SL-6: the question's text is T16 |
| mr-gui round_screens::create_minted_save_on_screen | §SL-4: the header Save is a second button labelled "Save"; the kit-notes Save is pressed by its id |
| mr-gui round_screens::walk1_i1_save_by_tab_from_copy_all | §SL-4: the header Save is a Tab stop in the header, always in view like "Back to start" |
| mr-gui send_behaviour::send_screen_builds_and_saves | §SL-6 "Exports and the open file": the PSBT Save refuses an open save file's path with T29, and a hard link to a save file this process holds (SL-E39) |
| refugium-view save_file::sl5_draft_replaced | Its line `assert!(recs_of(&items[0], 2).is_empty(), "no Create draft record")` goes. `sl5_mint_keeps_inputs` asserts the kept pair |
| refugium-view save_file::sl5_create_made_opens_plates | After `open_both`, answer "Open in Restore", then its asserts as they are |
| refugium-view save_file::mut_p5_two_string_card_opens_in_restore | After `open_both`, answer "Open in Restore", then its asserts as they are |
| refugium-view save_file::mut_p5_texts_match_spec | Its list gains T30 and T31 |
| mr-gui save_load_behaviour::sl5_card_saved_in_file | It uses `assert_finished_setup`, whose "a Create draft record is left" check becomes: exactly one 0x0002 record and exactly one 0x000A record of 25 bytes. The callers `slp5_gui_t24_save`, `slp5_gui_mint_with_restore_open`, `slp5_gui_header_save_after_not_now` and `slp5_gui_t24_save_on_any_screen` change through it, with no line of their own |
| refugium-view save_file::slp1_open_refusal_rules | §SL-5: Open saved work asks T33 or T32 instead of refusing with T8 or T8c |
| refugium-view save_file::slp1_texts_match_spec | §SL-5: T8 and T8c go; T32 to T35 and the Restore forms of T33 and T34 join; T36, T37 and their Restore forms join (SL-E36); T49 and T50 join (SL-E39, SL-E40) |
| refugium-view save_file::sl3_one_item_direct | §SL-5: the refusal is gone; its "and no refusal" line asks for no question |
| refugium-view save_file::s2_open_saved_work_with_input_and_no_item_is_t8c | §SL-5: Create's input with a file open and no item gives T33, still no list |
| refugium-view save_file::slp4_view_one_open_item | §SL-5: a Create draft open with Restore's input unsaved gives T33's Restore form; a saved Restore draft gives T32 |
| refugium-view save_file::slp4_view_open_refused_restore_input | §SL-5: Restore input with no file open gives T33's Restore form |
| mr-gui save_load_behaviour::sl4_one_open_item | §SL-5: a saved Restore draft gives T32 where T8c's Restore form was |
| mr-gui save_load_behaviour::sl4_open_refused_restore_input | §SL-5: Restore input gives T33's Restore form where T8 was |
| mr-gui save_load_behaviour::slp4_gui_failed_close_other_screen_save_again | §SL-9 (SL-E36): the failed Close asks the close question; Go back first, then the save line's "save again" |

**Existing tests that change for SL-E38** (one Refugium per file; each asserted a rule SL-E38 replaces; the gate checks each name exists):

| Test | Why |
|---|---|
| refugium-view save_file::sl3_one_item_direct | Close closes the file: Open saved work shows the Open dialog, no list |
| refugium-view save_file::sl3_close_save_fails | "Close without saving" closes the file; a Close that writes closes it |
| refugium-view save_file::slp3_begin_save_gates | After Close, new work adds no item |
| refugium-view save_file::slp3_save_keeps_other_items | A several-item file is read only: a save writes nothing |
| refugium-view save_file::slp3_name_made_at_list | The next save of a nameless item is tested in a one-item file |
| refugium-view save_file::slp3_empty_list_after_last_delete | A two-item file lists; Delete still writes |
| refugium-view save_file::sl4_finished_setup_read_only | A plate on the same card goes into the item; another digest is not written |
| refugium-view save_file::slp4_view_other_screen_unsaved | Close ends the item and closes the file; the other screen's input is never added |
| refugium-view save_file::sl5_change_after_mint_detaches | Replaces sl5_change_after_mint_new_item: a change after Mint is not written (T39) |
| refugium-view save_file::sl5_t24_save_keeps_inputs | A second Mint is not written into the file |
| refugium-view save_file::sl5_reopen_list_row | The two-item file is made with an earlier version's second item |
| refugium-view save_file::sl5_question_go_back | The two-item file is made with an earlier version's second item |
| refugium-view save_file::sl5_question_every_open | Close closes the file, so each open asks again from the Open dialog's path |
| refugium-view save_file::mut_p5_restore_item_waits_for_close | Close closes the file; the card is in no file |
| refugium-view save_file::mut_p5_close_question_for_the_card | A different Mint is unsaved work: T16 |
| refugium-view save_file::mut_p5_close_question_restore_work_and_card | A different Mint is unsaved work: the Create form |
| refugium-view save_file::s2_header_close_question_all_arms | A different Mint is unsaved work: T16 and T37 |

**Removed tests** (SL-E38): `sl3_close_new_item` and `s2_new_item_after_close_is_a_create_draft_item` tested new work as a new item of the open file; `sl3_h9_new_work_after_close_keeps_the_old_item` and `sl3_new_work_after_close_adds_no_item` replace them.

**Removed tests** (SL-E36): `slp3_close_without_saving`, `s1_red_cws_not_during_autosave` and `s1_red_cws_button_stays_without_change` tested the button beside the save line, which is gone; the failed Close's question is tested by `g8_close_failure_asks_the_close_question`.

**New tests, not TRACE rows** (SL-E35, SL-E36; their names are their own, as TRACE ids name a phase): refugium-view `co_no_dead_end_refusal`, `co_saved_work_asks_close_and_open`, `co_unsaved_work_no_file_asks_three_ways`, `co_unsaved_restore_form`, `co_texts_pinned`; mr-gui `co_save_then_open`, `co_minted_card_asks_t34`, `co_save_fails`, `co_cancel_open_dialog`, `g1_close_question_save`, `g1_close_question_save_fails`, `g8_close_failure_asks_the_close_question`, `g8_header_close_without_saving_ends_the_item`, `g8_header_close_save_retries_and_ends_the_item`, `g8_header_close_without_saving_after_a_failed_retry`, `g8_window_close_still_closes_the_window`, `s1_header_close_question_names_the_work`, `s1_t20_in_the_open_question`, `s1_t20_in_the_window_close_question`, `s1_t20_header_close_asks_nothing`, `fold_a_open_another_file_from_list`, `fold_d_list_default_and_tab_order`, `g2_probe_close_request_modal_keyboard` and the modal rows `g2_modal_keyboard_save_open_dialogs`, `g2_modal_keyboard_question_t33_and_t32`, `g2_modal_keyboard_list_and_delete`, `g2_modal_keyboard_t24_and_export`, `g2_modal_keyboard_t30`.

**New tests**: one per TRACE row (§SL-14), named by its rule id. Rows of phase 1 that test
the format live in a new refugium-view `tests/save_file.rs`; the screen rows in a new mr-gui
`tests/save_load_behaviour.rs`. Each is RED before its build step. The plan adds the parser
fuzz target (plan A5a) and the KDF benchmark, which are not TRACE rows.

## SL-18 Build impact (each a FOLLOWUPS entry, `owed-to-build` unless marked deferred)

1. `saveload-spec-ui-pointer`: SPEC_ui §10.3 gets "Save files (v0) are specified in design/SPEC_gui_save_load_v0.md." when phase 1 lands.
2. `saveload-errata-fold`: the errata SL-E1 to SL-E37 are folded into the plan and SPEC_ui in the phase that makes each true (SL-E1 to SL-E13, SL-E15, SL-E16, SL-E18, SL-E20, SL-E22 and SL-E23 with phase 1, SL-E21 with phase 2, SL-E17, SL-E24, SL-E24a and SL-E28 with phase 3, SL-E14 and SL-E32 with phase 4, SL-E19 and SL-E31 with phase 5, SL-E25, SL-E27 and SL-E29 with phase 6, SL-E26 and SL-E30 with phase 7; SL-E17 to SL-E32 edit only this spec). SL-E25, SL-E27 and SL-E29 are folded with phase 6 and SL-E26 and SL-E30 with phase 7; all five edit only this spec. SL-E28, SL-E29 and SL-E30 land with the fold on the P4+P5 branch, after phases 3, 6 and 7 landed. SL-E31 and SL-E32 land with the whole-diff fold on the P4+P5 branch, with phases 5 and 4. SL-E33 and SL-E34 land with FIX_gui_reopen_unengraved (phase 5) and edit only this spec. SL-E35 and SL-E36 land with the close-and-open fix (phase 3), which edits this spec and the GUI.
3. `saveload-crates`: phase 1 adds `argon2`, `chacha20poly1305` (XChaCha20-Poly1305), a CSPRNG source and `unicode-normalization` (already in Cargo.lock through `bip39` and `mr-codec`) to the workspace, each passing `cargo deny`; phase 7 adds `zxcvbn`.
4. `saveload-kdf-benchmark`: phase 1 measures one unlock of the release build on the reference machine (§SL-2), raises the passes until it takes at least 1 s there, and freezes v0's values.
5. `saveload-fuzz-target`: a fuzz target for the body parser (records, lengths, unknown kinds).
6. `saveload-draft-schema`: the plan fixes the Create draft's JSON schema (and its schema number) and, in phase 4, the Restore draft's.
7. `saveload-residual-writes`: the residual-writes list and G-4's no-write test learn the save file, `.lock`, `.tmp` and `last-save-path`.
8. `saveload-secret-hardening` (deferred, A5b): the password fields move to the secret widget, K1 into the locked arena, and `last-save-path`'s disclosure that a save file exists is reconsidered; until then, warned and accepted (Brian's standing rule). Until then, the Save and Open dialogs' models hold a typed password in a buffer that is wiped when it is emptied or dropped, and the save session wipes the draft copies it keeps between saves; the Slint fields, the strength check's copies, the T30 question's copy of a finished setup's records and the Create and Restore models are not wiped (FIX_sec-rw-sl-dialog-pw). On macOS each save marks the save file excluded from Time Machine (Apple's `kCFURLIsExcludedFromBackupKey`, set on every save; a failure is ignored). Windows and Linux have no per-file mark: a backup tool there may keep old copies of the save file, which hold only what the password protects.
9. `saveload-wording-review` (deferred-minor, wording review): §SL-19's texts and words go on mnemonic-refugium `design/WORDING_REVIEW.md` (auto-approved, Brian 2026-10-14).

## SL-19 Wording review

Every point neither source decided is ruled (`design/agent-reports/architect-saveload-spec-stops.md`).
The texts and words below are in neither source: they stand as written, auto-approved by
Brian's ruling of 2026-10-14 (wordings deferred), and go on the wording-review master list
(§SL-18 item 9):
- the texts T2, T3, T4, T5, T6b, T7, T8b, T9, T10, T12, T14, T15, T16, T17b, T18, T19, T20, T21,
  T23, T25, T26, T27, T28, T29, T49 (SL-E39), T50 (SL-E40), T13's second sentence (SL-E45), T30 and T31, T15's and T16's "Restore" forms (§SL-10), T32 to T35 and T33's and T34's Restore forms (§SL-5), T38 to T46 with T39R, T43R and T44R, T47a to T47c and T48a to T48g (SL-E38; the texts are the Brian-less wording of design/FIX_file_workflow.md §2, logged for the wording review);
- the field labels "Save to", "Password", "Password again" and "Open from", the spoken
  ", hidden", "Saving…" and "Opening…", the header button "Close", the header button "Save as…", the start screen's "Return to your work", the buttons "Close and open", "Close and start" and "Close without saving" (§SL-5, §SL-6), the question's buttons "Continue at <step>" and "Open in Restore" (§SL-11), and the order
  of the Save and Open checks;
- the list's kind words ("Minted Refugium, can continue" included), its "Step <n>: <title>" and "Last saved <date> <time>" forms, and
  §SL-9's made names;
- the settings file's name `last-save-path` and §SL-12's sync-service folder names.

## SL-20 What the gate checks and does not

`FOLLOWUPS_FILE=design/FOLLOWUPS.md bash scripts/spec-saveload-gate.sh` (and with
`--self-test`, which first requires the unplanted spec to pass) checks:
- every `(at <path>:L<n>[-L<m>] "<quote>")` cite: the file (at the revision, for
  `@<rev>`; in the coordinator directory, for `coordinator/`) has those lines and the quote
  occurs in them, whitespace joined;
- every TRACE row: its id is unique, is a test name (`sl<phase>_…`), its phase is 1 to 7
  and matches the id, and its sentence occurs verbatim in this spec outside §SL-14; every
  phase has at least one row;
- every erratum (§SL-15) cites its old text at `@origin/main`, and that text is there;
- every test in §SL-17's "Existing tests that change" exists as `fn <name>(` in that
  crate's `tests/<file>.rs`;
- no `STOP-<n>` mark remains (every STOP is ruled; §SL-19);
- every §SL-18 slug has a FOLLOWUPS entry `## <slug>`.

It does **not** check: whether a text or rule is wise or well worded; the format's
arithmetic beyond these sentences (sizes were computed by the architect with python and
are re-derived in §SL-2's prose, not by the gate); that the crates named exist or pass
`cargo deny`; the new tests (they do not exist yet); the layout of any screen; the
walk's or the architect's own claims; Brian's words quoted outside a cite.
