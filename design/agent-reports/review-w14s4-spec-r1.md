**⚠ r1: 0C/5I/6M/2N**

# W-14 s4 spec review r1 (reviewer, Opus 5.5)

Artifact: rw `spec/w14s4-root` head 58bd332 vs a7fbb7ed (SPEC_w14s4_root.md, scripts/w14s4-spec-gate.sh,
FOLLOWUPS entries). mr 08b6ccb7, mr-gui at a7fbb7e. Fold accounting: [author] = ff2d46d, [fold 58bd332] =
the architect's E1-E24 (Opus, applied by script). Round 1: no previous fix commit.

## Measured
- Gate on 58bd332 rerun here: `w14s4-spec-gate: 195 passed, 0 failed` (mr 0.1.0-alpha.1 (08b6ccb7)).
- Every fix text below (10 old -> new pairs, each old matching once) applied by
  /scratch/cache/rv-w14s4-r1/fix/apply.py to a `git archive` copy: `applied 10 pairs`; gate on the copy:
  `w14s4-spec-gate: 195 passed, 0 failed`.
- Printed commands run: `mr child --network signet --letters B` with input WA -> exit 0,
  "root fingerprint with this passphrase: 3c69d3d5; network signet" (S4-0's command form); `mr --help`
  holds "The first sitting" (6 lines; S4-T24's pointer); empty draws give S4-R3 with 0 for dice and
  S4-R1 with 0 for whitespace-only coins (S4-13 L582-584 holds).
- The §S4-16 check on a scratch copy of the real workspace (a7fbb7e + `sitting = []`), with
  CARGO_TERM_COLOR=always as CI sets it: off exit 0 / 0 needle lines; `--features sitting` exit 0 / 1;
  `-i mr-gui-no-such-package` exit 101 / 0 bytes. Colour codes do not split the needle.
- Slint 1.18.1 `export * from` (I-2): own CARGO_TARGET_DIR, `cargo check --locked --offline -p mr-gui
  --features sitting --all-targets` with `ui/sitting.slint` = `export * from "app.slint";` + a
  SittingWindow: exit 0, 0 warnings. Same with a root file that imports only `theme.slint`: exit 101,
  178 errors (E0433 `Route` in `ui`, E0432 `crate::ui::RoundBridge`, ...).
- Slint single-line paste turns `\n` into a space (i-slint-core 1.18.1 items/text.rs:1962): §S4-8 holds.
- mr `ask`/`ask_secret` strip only `\n`/`\r`; the GUI passing the field text as is matches mr child.

## Findings

### I-1 [author] G-15 expects row A-5 for letters B and C
§S4-15 L999-1000. From letters B,D, "then untick D, tick C" leaves B and C ticked (mask 0x6000), but the
row expects "after Next three times, the result of row A-5", which is `--letters C` (0x2000, fp
564ba2c9, words "advice above ..."). No mr row has B,C; the gate checks only G-15's `fp`/`words`
against A-1, never its `then` line. Sonnet writes w14s4_s3_change_drops_results to A-5's words and it
fails, or bends code to pass. Fix (gated):
old `then untick D, tick C` -> new `then untick B and D, tick C`.

### I-2 [author] The Sitting .slint root file's exports are undecided; the obvious reading does not compile
§S4-4 L169-171 "compiles a Sitting root file that imports what it needs from the online UI and adds the
Sitting window, in place of `ui/app.slint`". `slint::include_modules!()` (crates/mr-gui/src/ui.rs:6)
generates only what the root file exports; mr-gui's library and its existing tests name every export of
ui/app.slint (AppWindow, Route, RoundBridge, CreateBridge, ...), and the Linux job runs
`--features sitting --all-targets`. A root file that imports only what the Sitting needs fails with 178
errors (measured above); Sonnet must then choose between re-exporting the online UI and cfg-ing out
the online library. Fix (gated, compile measured):
old
```
  compiles a Sitting root file that imports what it needs from the online UI and adds the
  Sitting window, in place of `ui/app.slint`
```
new
```
  compiles `ui/sitting.slint` in place of `ui/app.slint`: its first line is `export * from
  "app.slint";` (so every type the library and its existing tests name is still generated;
  Slint allows one such line per file), and it then exports the Sitting window
```

### I-3 [author] Which process runs the Sitting start is undecided
§S4-4 L179-180 "with `sitting`, `main` runs today's launcher steps (`--version`, the library check) and
then opens the Sitting window instead of the online window", and §S4-12 L343 "`main` passes two". The
online window is not opened by `main`: the launcher (launcher.rs:175 `run`) supervises a UI child
process (`child::run_ui_child`, child.rs:140, which creates `AppWindow` at L161) with a renderer
fallback, a first-frame timeout and the crash/start-failure texts. Read literally ("main ... opens"),
the Sitting window opens in the launcher process: no fallback, no crash text, and the existing
launcher.rs tests, which run under the Linux job's `--features sitting --all-targets` and provoke
faults inside the UI child (`ui-crash-after-first-frame`, launcher.rs:115-150), fail, against §S4-17
"Existing tests that change: none". Which process holds the directory lock and removes the directory
also follows from this choice. Fix (gated; an architecture choice, recommended (a): keeps every
launcher path and test; (b) would open the window in the launcher process and must then say which
launcher tests change):
old
```
- **The start:** with `sitting`, `main` runs today's launcher steps (`--version`, the
  library check) and then opens the Sitting window instead of the online window.
```
new
```
- **The start:** with `sitting`, the launcher is unchanged (`--version`, the library check,
  the renderer fallback, the crash and start-failure texts); the UI child
  (`child::run_ui_child`), after its test hooks and backend selection, runs the directory
  step of §S4-12 and then creates the Sitting window in place of `AppWindow`. The UI child
  holds the directory's lock and removes the directory on its normal exit; a child the
  launcher ends (a hang before the first frame) leaves a leftover that the next child's
  directory step removes.
```
and old `  \`main\` passes two, in order:` -> new `  the UI child passes two, in order:`.

### I-4 [author] A root core's read failure: §S4-7 is silent, §S4-8 prints "could not write" for a read
§S4-7 (draws Next: "the root core reads the letters and draws files") says nothing on a file it cannot
read; §S4-8 L287-289 shows "S4-T25's form for a file" for "a file it cannot read or write", so a read
failure prints "could not write <path>: ..." (S4-T25), while S4-T27 "could not read" exists. Fix (gated):
(1) old `- **Accepted:** the draws are accepted and the passphrase part shows.` -> new
```
- **A file the core cannot read** (`in/root-1.letters` or `in/root-1.draws`): S4-T27's form
  for that file is the part's refusal line; the field is kept as typed and nothing is
  accepted.
- **Accepted:** the draws are accepted and the passphrase part shows.
```
(2) old `(S4-T25's form for a file, else the \`Failure\` message)` -> new
`(S4-T25's form for a file it cannot write, S4-T27's for one it cannot read, else the \`Failure\` message)`.

### I-5 [author] When S4-R9 goes away is undecided; the screen's own clearing can erase it at once
§S4-8 L277-279: on a mismatch the screen shows S4-R9 and clears both fields. The passphrase part has no
rule for when its refusal line clears (the letters and draws parts do: L232, L263, "when the field is
edited"). If Sonnet applies the draws rule by analogy with a `changed text` handler (fires on the
screen's own clearing, unlike `edited`), S4-R9 disappears the instant it is shown: the holder sees
both fields go blank with no reason. The same holds for the draws field cleared after S4-R7/S4-R8.
Fix (gated):
(1) old `- A refusal line clears when the field is edited or another source is picked,` -> new
```
- A refusal line clears when the holder edits the field (the screen's own clearing after
  S4-R7 or S4-R8 is not an edit) or picks another source,
```
(2) old `mistyped is unknown, so both are typed again; the draws are not).` -> new
```
mistyped is unknown, so both are typed again; the draws are not). The screen's own
  clearing is not an edit: S4-R9 stays until the holder edits either field, and is replaced
  by the next Next's result.
```

### Minor
- M-1 [fold 58bd332] §S4-12 step 2 makes the directory, then opens and locks it; a second start in that window takes the lock on the first's new directory, judges it a leftover and removes it (conditions: double launch within milliseconds, then use of both windows or a third launch for any mixing; first-place failure otherwise fails closed). Fix: after the lock, compare the open handle's device and inode with `symlink_metadata` of the path; if they differ, this place fails.
- M-2 [author] §S4-8 L273: mr-codec's `Io` has seven required methods (app/io.rs:11-30); the spec names two. Say the other five return `Failure::fail` (never called by `ask_root_passphrase`), or use `mr_codec::app::io::ScriptedIo::new("<first>\n<second>\n")` and its `stderr()`.
- M-3 [author] §S4-12 L380 "waits for any running core to return": `worker::spawn_blocking` returns no handle (worker.rs:25-41); name the mechanism (a running-core count the done path lowers, or a variant returning the `JoinHandle`).
- M-4 [fold 58bd332] FOLLOWUPS drift from the fold: `w14s4-bi-4` lacks S4-E9 (spec §S4-20 item 4 has it) and `w14s4-bi-12` says T25 to T27 (spec item 12: T25 to T32). Fix (gated): old `pointing at S4-E1 to S4-E4 (the W-14 note` -> new `pointing at S4-E1 to S4-E4 and S4-E9 (the W-14 note`; old `T17 to T20, T25 to T27 go to` -> new `T17 to T20, T25 to T32 go to`.
- M-5 [author] §S4-11 L332 keeps "what the holder typed in every field" but does not say the picked source is kept after a letters edit; G-15 ("after Next three times") assumes it is. Say "and the picked source".
- M-6 (secret-handling follow-up, never gating) the Sitting UI child runs with core dumps on while it holds draws, passphrase and words (child.rs:155 `TODO(plan A5)`), and a killed run leaves `in/root-1.draws` and `in/root-1.passphrase` on the RAM disk until the next start. File with the file-layer hardening item.

### Nit
- N-1 [author] §S4-3 RED row "error E0432 (unresolved imports)" holds only if the test `use`s the items; inline paths give E0425. Say "imports them with `use`".
- N-2 [author] §S4-8 L271 `ask_root_passphrase(io, 1, …, …)`: name the two prompt arguments (S4-X3's lines), though the GUI `Io` ignores them.

## Holder walk (no further findings)
Coins, dice, pills, empty and lowercase draws, a mistyped repeat, an edit to each earlier part, Back from
the words view, close mid-entry, a second launch, a kill and a restart: each reaches a decided output
once I-1 to I-5 are folded. The entropy comes only from the holder's draws; the words view's file is
written only by a current-generation core with Next disabled while that part's core runs; no printed
command fails as printed.

Design concern (ungraded): the Sitting binary carries the whole online UI under I-2's fix; a later
hardening phase may want the online screens out of the offline binary.

r1 counts: 0 C / 5 I / 6 M / 2 N
