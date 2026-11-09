architect w14s4-spec-stops: 6 answered; 1 prior rulings changed
**⚠ Two Importants, both closed by the edits below: (I-1) STOP 4's recommended leftover removal, unguarded, lets a second Sitting app (a double launch) delete and overwrite the first one's files, so a root core reads the other window's draws (wrong words); ruled with a lock. (I-2) the spec gate skips every cite written "At mr:" (errata S4-E1, E2, E3, E5), while §S4-22 says errata old text is checked; gate fixed (E23, E24).**

Sources: rw spec/w14s4-root 66dbf2a (design/SPEC_w14s4_root.md, scripts/w14s4-spec-gate.sh,
author report); coord agent-reports/architect-w14-stage4-mustdecides.md; mr 08b6ccb7 (note
§3.6 L816-L819, crates/mr-cli/src/root.rs L125-L146); memory minimize-user-work,
offline-secret-conflicts-warn-proceed, passphrase-needs-stored-check, entropy-rule,
disabled-action-cursor, ruling-needs-erratum, w14-staged. Brian unreachable: these are
rulings, he gets an FYI.

## Measured
- Baseline gate on 66dbf2a: `w14s4-spec-gate: 184 passed, 0 failed` (mr 0.1.0-alpha.1 (08b6ccb7)).
- `pending STOP` occurs 15 times in the spec (L6, 185, 278, 311, 314, 319, 340, 362, 490,
  942, 952, 1015, 1016, 1017, 1188); the edits remove all 15.
- `mr root` prints the words, then the G14 line, ENGRAVE, `destroy_line()` (root.rs@08b6ccb7
  L136-L144). Architect Q2 (d) gives that order; Q1's sentence only lists texts.
- `ls -ld /run`: `drwxr-xr-x root root`; here `XDG_RUNTIME_DIR=/run/user/1000`.
- Rust 1.92.0 (rust-toolchain.toml) `std::fs::File::try_lock` on a directory, probed with a
  scratch binary under /scratch/cache (since removed): a second open in the same process gets
  WouldBlock; a second process gets `Err(WouldBlock)` while the first holds it; after
  `pkill -KILL` of the holder the next process gets `Ok(())`.
- Gate regexes (gate L134-L135) match `\bat (rw|mr|coord):` only; the spec has 4 cites
  starting `At mr:` (S4-E1 L2338-L2339, S4-E2 L2330, S4-E3 L819, S4-E5 FOLLOWUPS L1201). None
  was checked; after E23 all four PASS.
- Scratch run with every edit applied: `w14s4-spec-gate: 195 passed, 0 failed` (+5 At-cites
  incl. S4-E9's, +1 open-STOP check, +5 gui blocks T28-T32; text IDs 53 used, 45 blocks);
  `--self-test`: `all 15 plants fail the gate` (new plants open-stop and erratum-cite fail
  as meant). Worktree restored: `git status --short` empty. Diff kept at
  /tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/2b418825-8d06-48e9-aee6-014369523840/scratchpad/scratch.diff.

## Rulings
STOP 1. G14 line: (a), in the words view after the words; S3 does not show it. Why: Q2 (d)
is the explicit order and matches `mr root` (root.rs L136-L141); the plate line belongs with
the words and ENGRAVE it qualifies. Edit E4. Erratum: none (no frozen text says S3).

STOP 2. Passphrase mismatch: (a), clear both fields, keep letters and draws accepted. Why:
the fields are masked, so the holder cannot see which one is wrong; keeping either makes
them clear it by hand; the draws are the costly part and stay (minimize-user-work). Not a
passphrase-needs-stored-check case: this is creation (M5); the fingerprint shown is the
value stored ahead of later checks. Edits E3, E10, E12. Erratum: none.

STOP 3. Editing after acceptance: (a), every part editable; an edit drops later acceptance,
files and the result, and keeps all typed text. Why: no stale result (wallet invalidation
rule, §S4-11's last sentence), and a stray click costs only Next presses, never retyping
(minimize-user-work: "block and let them undo"). Locks (c) add a button and clicks; (b)
retypes for nothing, since the passphrase is compared again at its Next. Edits E5, E11,
E12. Erratum: none.

STOP 4. Directory: (c) and (d), plus a lock. Places in order: `/run/refugium-sitting/`, then
`$XDG_RUNTIME_DIR/refugium-sitting/` (absolute only); a leftover directory whose lock the
start can take is removed whole; a directory whose lock is held (another running Sitting
app) is refused with S4-T32, no fallback; a symlink, file or unopenable directory fails that
place; all places failing shows S4-T31 per place. Why: (a) makes the first testable build
unrunnable by a user (/run is root's, measured); (b) alone drops the note's path; (d) saves
the holder a manual `rm` after a crash, but unguarded it is I-1 (double launch: the second
start removes the first's live directory, both write `in/root-1.draws`, and a root core
shows words for draws not on its screen). `flock` via std `File::try_lock` (measured above)
needs no new dependency and is released on SIGKILL, so a killed run's leftover is still
removed. Places come in as `&[PathBuf]` so tests use temp dirs (M8 holds). Changes prior
ruling M8 in one point: the start names a fallback as well as `/run/refugium-sitting/`.
Edits E2, E6, E7, E8, E9 (T31, T32), E12, E13 (erratum S4-E9 for note §3.6 L818-L819, with
justification), E14 (secret-hardening note: `XDG_RUNTIME_DIR` is trusted to be a RAM disk;
logged per offline-secret-conflicts-warn-proceed, not gating), E15.

STOP 5. Leaving and closing: (b), widened. Words view has one control, S4-T26 Back; no
"make another root". Closing the window while S3 holds any input (a tick, a picked source,
text in a field) asks S4-T28 with S4-T30 Cancel (focused, default for Enter and Escape) and
S4-T29 Close; with no input it closes at once. Why: the author's (b) asked only once words
exist, but 237 typed coin flips or 92 dice rolls are lost by a stray close before that too;
"survives a stray click" covers both, and one rule is smaller than two. (c) breaks one root
per sitting. Edits E4, E8, E9 (T28-T30), E12, E16. Erratum: none (S4-E3 already says exit
removes the directory).

STOP 6. Selectable words: (a), plain unselectable text. Why (holder benefit, not secrecy):
stage 4 has nowhere to paste them (the words leave on paper, walk 7; no other screen takes
words), and Slint's plain `Text` is unselectable by default, so (a) is also the smaller
build. Tie on holder benefit broken by size. Edits E4, E12, E18. Erratum: none.

Gate: new check 9 (no `pending STOP <n>` left) with plant open-stop (E19-E22); I-2 fix (E23,
E24) with plant erratum-cite. Both are spec-gate script changes in the same fold commit; the
script's catalog row (FOLLOWUPS w14s4-m-catalog-row) should name check 9.

## Fold
Needed: one fold commit applying E1-E24 exactly (appendix A), then
`scripts/w14s4-spec-gate.sh design/SPEC_w14s4_root.md` (expect 195 passed, 0 failed) and
`--self-test` (expect all 15 plants fail), outputs in the commit message. Appendix B is the
applier used for the scratch run (each old text must occur exactly once; run from anywhere:
`python3 -I apply.py <worktree> edits.txt`).

## Open
- Wording of S4-T28 to S4-T32 is gui PROVISIONAL and goes to WORDING_REVIEW (E16).
- Not Brian's-alone items: none.

## Essential files
- design/SPEC_w14s4_root.md:1-7, 181-187, 266-290, 302-336, 337-364, 483-495, 935-957, 1008-1020, 1024-1100, 1100-1145, 1146-1225
- scripts/w14s4-spec-gate.sh:14-37, 130-150, 434-482
- mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:816-819
- mr:crates/mr-cli/src/root.rs@08b6ccb7:125-146

## Appendix A: exact edits (old between `<<<` and `>>>`, new after `>>>`; files relative to the worktree; copy between the ~~~~ fences verbatim, it is the applier's input `edits.txt`)

~~~~
@@@ E1 design/SPEC_w14s4_root.md (header, L5-L7)
<<<
(Q1 to Q6, M1 to M12) bind and override anything older. Six points neither decides are
STOPs (§S4-21); the rows they touch say "pending STOP-n" and carry the recommended
behaviour, to be confirmed or replaced by the ruling.
>>>
(Q1 to Q6, M1 to M12) bind and override anything older. Six points neither decides were
STOPs; the architect ruled them (§S4-21, design/agent-reports/architect-w14s4-spec-stops.md),
and those rulings bind as the ones above do.
@@@ E2 design/SPEC_w14s4_root.md (S4-4, L185)
<<<
  binary's start names `/run/refugium-sitting/` (§S4-12, pending STOP-4); tests pass a
>>>
  binary's start names `/run/refugium-sitting/` and its fallback (§S4-12); tests pass a
@@@ E3 design/SPEC_w14s4_root.md (S4-8, L278)
<<<
  letters and draws stay accepted, and no file is written (pending STOP-2).
>>>
  letters and draws stay accepted, and no file is written (STOP 2: which field was
  mistyped is unknown, so both are typed again; the draws are not).
@@@ E4 design/SPEC_w14s4_root.md (S4-10, L309-L315)
<<<
   Words are plain text.
3. The G14 line: `plate_letters_line(mask)` (S4-T21 for B and D, S4-T22 for No letter)
   (pending STOP-1).
4. S4-T23 (ENGRAVE).
5. S4-T24 (`destroy_line()`).
6. The words view's controls (pending STOP-5): a button S4-T26 that returns to S3 with
   every field and result as it was.
>>>
   Words are plain text the holder cannot select or copy (STOP 6): they leave the
   computer on paper only.
3. The G14 line: `plate_letters_line(mask)` (S4-T21 for B and D, S4-T22 for No letter),
   after the words, as `mr root` prints it (STOP 1); S3 does not show it.
4. S4-T23 (ENGRAVE).
5. S4-T24 (`destroy_line()`).
6. The words view's one control (STOP 5): a button S4-T26 that returns to S3 with every
   field and result as it was. There is no "make another root" (one root per sitting).
@@@ E5 design/SPEC_w14s4_root.md (S4-11 heading, L319)
<<<
## S4-11 Changing an input (pending STOP-3)
>>>
## S4-11 Changing an input (STOP 3)
@@@ E6 design/SPEC_w14s4_root.md (S4-12 Where, L338)
<<<
- **Where:** the Sitting binary's start makes `/run/refugium-sitting/` (mode 0700) with
>>>
- **Where** (STOP 4): the Sitting binary's start makes `/run/refugium-sitting/` (mode 0700) with
@@@ E7 design/SPEC_w14s4_root.md (S4-12 Where, end of L340)
<<<
); what it does when that fails, or when the directory is already there, is pending STOP-4 (recommendation there).
>>>
; erratum S4-E9). The start's directory step takes its places as a list (`&[PathBuf]`);
  `main` passes two, in order: `/run/refugium-sitting/`, then
  `$XDG_RUNTIME_DIR/refugium-sitting/` when `XDG_RUNTIME_DIR` is set to an absolute path.
  On an ordinary Linux desktop `/run` is root's, so a Sitting build run by a user gets the
  second, a per-user RAM disk on systemd systems. For each place, in order:
  1. If something is at the path already: a directory (not a symlink) on which the start
     takes the lock of step 2 is a leftover of a killed run, and the start removes it whole
     and goes on to step 2; a directory whose lock is held belongs to another running
     Sitting app, and the window shows S4-T32 for that path and nothing else (no next
     place); anything else there (a symlink, a file, a directory it cannot open or remove)
     fails this place.
  2. It makes the directory, sets its mode to 0700, opens it and takes an exclusive lock on
     it (`std::fs::File::try_lock`, a `flock`; the kernel drops it when the process ends,
     even on a kill), holds the lock until the app exits, and makes `in/` and `out/`
     (0700). Any failure here fails this place.

  The first place that does not fail is the sitting directory. When every place fails,
  the window shows S4-T31 once per place, with its path and reason, and nothing else;
  closing it exits. The lock keeps a second Sitting app (a double launch) from removing
  or writing the first one's files, whose root core would otherwise read the other's draws.
@@@ E8 design/SPEC_w14s4_root.md (S4-12 Removal, L361-L362; adds the close bullet)
<<<
  A killed process cannot remove it; it lives on the RAM disk until power-off, and the next
  start handles it (pending STOP-4).
>>>
  A killed process cannot remove it; it lives on the RAM disk until power-off, and the next
  start removes it (**Where**, step 1).
- **Closing asks first** (STOP 5): closing the window while S3 holds any input (a ticked
  box, a picked source, or text in any field) keeps the window open and shows S4-T28 with
  two buttons, S4-T30 then S4-T29; S4-T30 has the focus and is the default (Enter and
  Escape choose it). S4-T29 exits the app (the removal above); S4-T30 closes only the
  question. With no input, closing exits at once. A stray close then costs one click, not
  the draws.
@@@ E9 design/SPEC_w14s4_root.md (S4-13, S4-T26 and after S4-T27, L486-L495)
<<<
Back to Make a root
```
(pending STOP-5)

```text S4-T27 gui
could not read <path>: <the system's reason>
```
>>>
Back to Make a root
```

```text S4-T27 gui
could not read <path>: <the system's reason>
```

```text S4-T28 gui
Close Make a root? What you entered here, and the root's words if they were made, are removed from this computer: write the words down first.
```

```text S4-T29 gui
Close
```

```text S4-T30 gui
Cancel
```

```text S4-T31 gui
could not make <path>: <the system's reason>
```

```text S4-T32 gui
another Sitting app is using <path>: close it first
```
(`<path>` is the place's full path; `<the system's reason>` is the operating system's
error text.)
@@@ E10 design/SPEC_w14s4_root.md (gui-row G-14, L942)
<<<
clears both passphrase fields; keeps letters and draws accepted; no in/root-1.passphrase; no result (pending STOP-2)
>>>
clears both passphrase fields; keeps letters and draws accepted; no in/root-1.passphrase; no result
@@@ E11 design/SPEC_w14s4_root.md (gui-row G-15, L952)
<<<
every field's text kept (pending STOP-3); after Next three times
>>>
every field's text kept; after Next three times
@@@ E12 design/SPEC_w14s4_root.md (S4-17 table, L1015-L1017; adds two rows)
<<<
| w14s4_s3_passphrase_mismatch | sitting_screen.rs | row G-14 on screen (pending STOP-2) |
| w14s4_s3_change_drops_results | sitting_screen.rs | row G-15, and a late core result for an older generation is dropped (pending STOP-3) |
| w14s4_words_view_rows | sitting_screen.rs | rows G-1 and G-2's words views: the 24 numbered words in order, then the lines of §S4-10 (pending STOP-1, STOP-5) |
>>>
| w14s4_s3_passphrase_mismatch | sitting_screen.rs | row G-14 on screen |
| w14s4_s3_change_drops_results | sitting_screen.rs | row G-15, and a late core result for an older generation is dropped |
| w14s4_words_view_rows | sitting_screen.rs | rows G-1 and G-2's words views: the 24 numbered words in order, then the lines of §S4-10 (the G14 line after the words; the words not selectable; S4-T26 the only button) |
| w14s4_sitting_dir_start | sitting_root.rs | §S4-12 **Where**, with two temp-dir places: a leftover directory holding files is removed and made again empty, 0700, locked; a directory locked through another open handle gives S4-T32 and is left as it was; a symlink at the first place falls to the second; both places failing give S4-T31 twice |
| w14s4_close_asks | sitting_screen.rs | §S4-12 **Closing asks first**: a close with no input exits; with a box ticked it shows S4-T28, S4-T30, S4-T29; S4-T30 keeps every field and the window; S4-T29 exits |
@@@ E13 design/SPEC_w14s4_root.md (S4-18, a new erratum after S4-E8; insert directly before the line "## S4-19 Deferred")
<<<

## S4-19 Deferred
>>>
- **S4-E9** (note §3.6, mr). At mr:design/DESIGN_w14_refugium_roles_seeds.md@08b6ccb7:L818-L819 "`/run/refugium-sitting/` on the live image's RAM disk, mode 0700, created when the Sitting build starts"
  read: "`/run/refugium-sitting/` on the live image's RAM disk, or, when that cannot be
  made (a Sitting build run by a user, not root), `$XDG_RUNTIME_DIR/refugium-sitting/`,
  mode 0700 and locked while the app runs, created when the Sitting build starts (a
  leftover of a killed run is removed first; one another running Sitting app holds is
  refused)" (S4-E3 still applies to the rest of L819). Justification: on an ordinary Linux
  desktop `/run` is root's, so the first testable build could not start as a user; the
  fallback is a per-user RAM disk, and only the start names either path (STOP 4).

## S4-19 Deferred
@@@ E14 design/SPEC_w14s4_root.md (S4-19, L1110)
<<<
| the hardening of the file layer (secret handling) | the note's existing deferred FOLLOWUPS item |
>>>
| the hardening of the file layer (secret handling), with a check that the fallback place of §S4-12 is a RAM disk (`XDG_RUNTIME_DIR` is trusted to be one) | the note's existing deferred FOLLOWUPS item |
@@@ E15 design/SPEC_w14s4_root.md (S4-20 item 4, L1125)
<<<
pointing at S4-E1 to S4-E4 (the note is
>>>
pointing at S4-E1 to S4-E4 and S4-E9 (the note is
@@@ E16 design/SPEC_w14s4_root.md (S4-20 item 12, L1141)
<<<
    T20, T25 to T27 go to mr
>>>
    T20, T25 to T32 go to mr
@@@ E17 design/SPEC_w14s4_root.md (S4-21 heading, L1146)
<<<
## S4-21 STOPs (open; not chosen)
>>>
## S4-21 STOPs (ruled)

Ruled by the architect on 2026-11-08 (design/agent-reports/architect-w14s4-spec-stops.md):
STOP 1 (a); STOP 2 (a); STOP 3 (a); STOP 4 (c) and (d), with a lock that refuses a
directory another running Sitting app holds (§S4-12); STOP 5 (b), asking on any input,
not only when words exist (§S4-12); STOP 6 (a). The options below are the record.
@@@ E18 design/SPEC_w14s4_root.md (S4-21 STOP-6, L1187-L1188)
<<<
§S4-10 is written as (a),
  pending STOP-6.
>>>
§S4-10 is written as (a).
@@@ E19 design/SPEC_w14s4_root.md (S4-22 list, item 8)
<<<
8. it lists the `not-run` commands as NOT RUN (build-owed).
>>>
8. it lists the `not-run` commands as NOT RUN (build-owed);
9. no marker `pending STOP` followed by a number is left (every STOP is ruled).
@@@ E20 scripts/w14s4-spec-gate.sh (header comment, check 8 line)
<<<
#  8 no ```sh or ```bash block; not-run commands are listed NOT RUN.
>>>
#  8 no ```sh or ```bash block; not-run commands are listed NOT RUN;
#  9 no "pending STOP" marker followed by a number is left (every STOP ruled).
@@@ E21 scripts/w14s4-spec-gate.sh (the check, before check 8's NOT RUN listing)
<<<
# ---- 8: not-run ----
>>>
# ---- 9: no open STOP ----
left = re.findall(r"pending STOP[- ]?\d", spec)
(ok if not left else bad)(f"no open STOP marker ({len(left)} 'pending STOP' left)")

# ---- 8: not-run ----
@@@ E22 scripts/w14s4-spec-gate.sh (self-test plant list, after the loose-cite plant)
<<<
 ("loose-cite", "## S4-22 ", "at mr:nowhere\n\n## S4-22 "),
>>>
 ("loose-cite", "## S4-22 ", "at mr:nowhere\n\n## S4-22 "),
 ("open-stop", "## S4-22 ", "(pending STOP 7)\n\n## S4-22 "),
@@@ E23 scripts/w14s4-spec-gate.sh (cite regexes, L134-L135: also read errata cites that start "At")
<<<
CITE = re.compile(r'\bat (rw|mr|coord):([\w./-]+)@([0-9a-f]{7,40}):L(\d+)(?:-L(\d+))?\s+"((?:[^"\\]|\\.)+)"')
loose = len(re.findall(r"\bat (?:rw|mr|coord):", spec))
>>>
CITE = re.compile(r'\b[Aa]t (rw|mr|coord):([\w./-]+)@([0-9a-f]{7,40}):L(\d+)(?:-L(\d+))?\s+"((?:[^"\\]|\\.)+)"')
loose = len(re.findall(r"\b[Aa]t (?:rw|mr|coord):", spec))
@@@ E24 scripts/w14s4-spec-gate.sh (self-test plant list, after E22's open-stop plant)
<<<
 ("open-stop", "## S4-22 ", "(pending STOP 7)\n\n## S4-22 "),
>>>
 ("open-stop", "## S4-22 ", "(pending STOP 7)\n\n## S4-22 "),
 ("erratum-cite", 'L819 "removed by the sitting\'s wipe"', 'L819 "removed by the sitting\'s wipX"'),
@@@ END
~~~~

## Appendix B: applier (`apply.py`)

~~~~python
import re, sys
root, edits = sys.argv[1], sys.argv[2]
txt = open(edits, encoding="utf-8").read()
parts = re.split(r"^@@@ ", txt, flags=re.M)[1:]
for part in parts:
    head, _, body = part.partition("\n")
    if head.startswith("END"): break
    eid, path = head.split(" ")[:2]
    old = body.split("<<<\n",1)[1].split("\n>>>\n",1)[0]
    new = body.split("\n>>>\n",1)[1].rstrip("\n")
    f = root + "/" + path
    s = open(f, encoding="utf-8").read()
    n = s.count(old)
    if n != 1: print(f"{eid}: old occurs {n} times"); sys.exit(1)
    s = s.replace(old, new, 1); open(f, "w", encoding="utf-8").write(s)
    print(f"{eid}: applied")
~~~~

Counts: 0 Critical, 2 Important (both closed by the edits), 1 Minor (XDG_RUNTIME_DIR trusted as RAM disk, secret-hardening, filed by E14), 0 Nit; 6 STOPs ruled.
