architect w14s4-spec-r1-fold: 4 answered; 1 prior rulings changed
**⚠ One Important found in the reviewer's I-3 fix text, corrected in F3: it did not make the Sitting window send the first-frame signal. Without it the launcher kills the Sitting child after 20 s (launcher.rs L29-L30, L330-L337), and since both renderers fail that way, the holder sees the start-failure text. All 5 reviewer Importants are closed by the edits below.**

Sources: rw spec/w14s4-root a28584b (design/SPEC_w14s4_root.md, design/FOLLOWUPS.md,
scripts/w14s4-spec-gate.sh, design/agent-reports/review-w14s4-spec-r1.md); mr-gui at the base
a7fbb7e (crates/mr-gui/src/{main,args,launcher,child}.rs, tests/launcher.rs, tests/xvfb.rs);
the reviewer's fix pairs /scratch/cache/rv-w14s4-r1/fix/apply.py; i-slint-compiler 1.18.1;
mr 08b6ccb7 crates/mr-codec/src/app/io.rs. Brian is unreachable, so these are rulings; he gets an FYI.

## Measured
- Fold applied to the worktree as a scratch change (`F1` to `F18: applied`), then:
  `bash scripts/w14s4-spec-gate.sh design/SPEC_w14s4_root.md` -> `w14s4-spec-gate: 195 passed, 0 failed`;
  `bash scripts/w14s4-spec-gate.sh --self-test design/SPEC_w14s4_root.md` -> `w14s4-spec-gate self-test: all 15 plants fail the gate`.
  `grep -c "STOP-[0-9]"` on the folded spec: 0. Worktree then restored (`git checkout -- .`;
  `git status --short` empty before this report was written). Diff kept at
  /tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/2b418825-8d06-48e9-aee6-014369523840/scratchpad/fold/scratch.diff.
  (`--self-test` with no SPEC argument exits 1 with the usage line at gate L444, so it needs the SPEC argument.)
- launcher.rs L1-L2: "the parent never opens a window; the UI runs in a child of the same
  binary". args.rs L120-L124: `Mode::Launch` -> `launcher::run`, `Mode::UiChild` ->
  `child::run_ui_child`. child.rs L150-L196: `provoked(renderer)` (test hooks, returning early),
  then `select_backend`, then `AppWindow::new()`, the online set-up, `arm_first_frame_signal(&app, true)`, `app.run()`.
- launcher.rs L330-L337: on timeout it calls `kill_now()` then `wait_exit()` "before anything else
  starts". L29-L30: `FIRST_FRAME_TIMEOUT` = 20 s.
- tests/launcher.rs: each test sets `HOME`, the XDG dirs (including `XDG_RUNTIME_DIR`) and `TMPDIR`
  inside a watched sandbox and calls `assert_nothing_written` (L88-L93). Every UI-child hook it uses
  (`ui-crash-after-first-frame`, `ui-fail-before-first-frame`, `ui-femtovg-fails`, `ui-hang`,
  `ui-exit-cleanly`) panics, loops or returns inside `provoked` (child.rs L199-L226), before any
  directory step that comes after the hooks. The xvfb tests are `#[ignore]` (xvfb.rs L529 ff.), so the
  Linux job's `--features sitting` nextest does not run them.
- Slint: i-slint-compiler-1.18.1 typeloader.rs:1254 "re-exporting modules is only allowed once per file" (I-2's parenthesis holds).
- mr-codec `Io` at 08b6ccb7: seven required methods (ask, ask_until_empty, ask_secret, stderr_line,
  stdout_is_terminal, heir_file_check, heir_file_write); `record_minted` has a default. `ScriptedIo` exists (io.rs L92).
- G-15 vs A-5: A-5 is `--letters C --from pills`, fp 564ba2c9 (spec L688-L694). From B,D, "untick D, tick C"
  gives B,C, not C. I-1 holds.

## Answers

1. **I-3: the UI child, option (a).** The launcher process never opens a window
(launcher.rs L1-L2), and every exit text and the renderer fallback depend on the UI child
being a supervised child process (launcher.rs L175-L219). Under (b) the Sitting would lose the
fallback and the crash texts. It would also break §S4-17's "Existing tests that change: none":
a directory step in the launcher would create the directory under the sandbox's
`XDG_RUNTIME_DIR` (`/run` is not writable), and `assert_nothing_written` would fail in each
launcher test. Under (a), placing the step after `provoked` and `select_backend` keeps all those
tests unchanged. **Correction to the reviewer's text:** the Sitting window must arm the
first-frame signal (`arm_first_frame_signal`), or the launcher kills it at 20 s. I also stated
three more points. First, the online set-up after `AppWindow::new` does not run. Second, the
directory is removed on every return after the step, which covers a window-creation failure
before the software fallback. Third, a launcher-killed or panicked child leaves a leftover; this
is safe because the launcher waits for the kill before it starts the next child, so the fallback
never sees a held lock and wrongly shows S4-T32. Edits F3, F4. Fold: yes.

2. **I-1, I-2, I-4, I-5 fix texts: right in substance; two corrected.**
- I-1 (F1): exact, as given. A-5 is letters C (spec L688-L689).
- I-2 (F2): right; Slint's once-per-file rule is confirmed above. I changed the layout only: the
  build.rs cite now sits after "in place of `ui/app.slint`", the text it supports. Before, it
  would have trailed "the Sitting window".
- I-4 (F5, F6): exact, as given.
- I-5: (1) F7 is exact, as given. (2) Corrected: the reviewer's sentence covered S4-R9 only, but
  the passphrase part's other refusal (a root core error, S4-8's last bullet) has the same gap. F8
  adds one bullet after that last bullet, covering both: the line stays until the holder edits
  either passphrase field, and the screen's own clearing is not an edit.

3. **M-1 and M-4: folded (exact text).**
- M-1 (F9): this race came from my STOP 4 fold, so it changes that prior ruling. After each lock
  (step 1's and step 2's), the start compares the locked handle's device and inode with
  `symlink_metadata` of the path, and fails the place if they differ. Why step 1 too: without
  it, a start that locked an old directory, which a third start had already replaced, would
  remove the third start's new directory. With the check after every lock, no directory is
  removed or used by a start that does not hold its lock. A start that loses the race falls to
  the next place, so two apps never share files. Removal needs the lock, and a new directory
  needs a free path, so the check-then-act gap cannot be exploited.
- M-4 (F10, F11): exact, as given.

4. **Other Minors and Nits: filed (F12)** as `deferred-minor`, owning phase "W-14 stage 4
build", one entry each: M-2 `w14s4-r1-m2-gui-io-methods`, M-3 `w14s4-r1-m3-core-wait`, M-5
`w14s4-r1-m5-source-kept`, M-6 `w14s4-r1-m6-sitting-core-dumps` (secret handling: logged, never
gating), N-1 `w14s4-r1-n1-red-row-use`, N-2 `w14s4-r1-n2-prompt-args`. Correction to M-2: the
reviewer's "return `Failure::fail`" cannot apply to `stdout_is_terminal`, which returns `bool`,
so the entry gives that method `false`.
- Also folded (F13 to F18): the six §S4-21 headings "**STOP-n.**" become "**STOP n.**", as the
  brief requires. The gate's check 9 regex `pending STOP[- ]?\d` is unaffected.

## Open
- M-5 is filed, not folded, as the brief directs. G-15's "after Next three times" relies on the
  source staying picked, so the build must keep it (the entry says so).
- The reviewer's ungraded design concern: the Sitting binary carries the whole online UI. It is
  not ruled here; it belongs to a later hardening phase.
- Brian's-alone items: none.

## Essential files
- design/SPEC_w14s4_root.md:156-205 (S4-4 after fold), 235-300 (S4-7, S4-8), 339-380 (S4-12 Where), 995-1003 (G-15), 1236-1280 (S4-21)
- crates/mr-gui/src/launcher.rs:1-10, 175-219, 320-338
- crates/mr-gui/src/child.rs:77-100, 146-226
- crates/mr-gui/tests/launcher.rs:18-93
- design/FOLLOWUPS.md:4220-4330

## Appendix A: exact edits (old between `<<<` and `>>>`, new after `>>>`; files relative to the worktree; copy between the ~~~~ fences verbatim, it is the applier's input `edits.txt`)

~~~~
@@@ F1 design/SPEC_w14s4_root.md (I-1: S4-15 G-15)
<<<
then untick D, tick C
>>>
then untick B and D, tick C

@@@ F2 design/SPEC_w14s4_root.md (I-2: S4-4 Code)
<<<
  compiles a Sitting root file that imports what it needs from the online UI and adds the
  Sitting window, in place of `ui/app.slint` (at rw:crates/mr-gui/build.rs@a7fbb7e:L28 "slint_build::compile_with_config(\"ui/app.slint\", config)");
>>>
  compiles `ui/sitting.slint` in place of `ui/app.slint` (at rw:crates/mr-gui/build.rs@a7fbb7e:L28 "slint_build::compile_with_config(\"ui/app.slint\", config)"):
  its first line is `export * from "app.slint";`, so every type the library and its
  existing tests name is still generated (Slint 1.18.1 allows one such line per file), and
  it then exports the Sitting window;

@@@ F3 design/SPEC_w14s4_root.md (I-3: S4-4 The start)
<<<
- **The start:** with `sitting`, `main` runs today's launcher steps (`--version`, the
  library check) and then opens the Sitting window instead of the online window.
>>>
- **The start:** with `sitting`, the launcher is unchanged (`--version`, the library check,
  the renderer fallback, the first-frame timeout, the crash and start-failure texts), and
  so are `--check-libs`, `--screenshot` and the message child. Only the UI child
  (`child::run_ui_child`) changes: after its test hooks and backend selection it runs the
  directory step of §S4-12, then creates the Sitting window in place of `AppWindow` (the
  window shows S3, or the step's S4-T31 or S4-T32 lines) and arms the first-frame signal on
  it as today (`arm_first_frame_signal`); none of the online set-up after `AppWindow::new`
  runs. The UI child holds the directory's lock, and removes the directory (§S4-12
  **Removal**) whenever `run_ui_child` returns after making it; a child that ends any other
  way (a panic, or the launcher's kill after a hang before the first frame) may leave a
  leftover, which the next child's directory step removes. The launcher waits for a killed
  child to end before it starts the next, so the fallback child never meets the first
  child's lock.

@@@ F4 design/SPEC_w14s4_root.md (I-3: S4-12 Where)
<<<
  `main` passes two, in order:
>>>
  the UI child passes two, in order:

@@@ F5 design/SPEC_w14s4_root.md (I-4: S4-7 read failure)
<<<
- **Accepted:** the draws are accepted and the passphrase part shows.
>>>
- **A file the core cannot read** (`in/root-1.letters` or `in/root-1.draws`): S4-T27's form
  for that file is the part's refusal line; the field is kept as typed and nothing is
  accepted.
- **Accepted:** the draws are accepted and the passphrase part shows.

@@@ F6 design/SPEC_w14s4_root.md (I-4: S4-8 root core error)
<<<
(S4-T25's form for a file, else the `Failure` message)
>>>
(S4-T25's form for a file it cannot write, S4-T27's for one it cannot read, else the `Failure` message)

@@@ F7 design/SPEC_w14s4_root.md (I-5: S4-7 refusal line)
<<<
- A refusal line clears when the field is edited or another source is picked,
>>>
- A refusal line clears when the holder edits the field (the screen's own clearing after
  S4-R7 or S4-R8 is not an edit) or picks another source,

@@@ F8 design/SPEC_w14s4_root.md (I-5: S4-8 refusal line)
<<<
  fields, and shows no result.
>>>
  fields, and shows no result.
- The passphrase part's refusal line (S4-R9, or a root core error) stays until the holder
  edits either passphrase field (the screen's own clearing after S4-R9 is not an edit),
  and is replaced by the next Next's result.

@@@ F9 design/SPEC_w14s4_root.md (M-1: S4-12 Where step 2)
<<<
     (0700). Any failure here fails this place.
>>>
     (0700). Any failure here fails this place.
  After each lock it takes (step 1's and step 2's), the start checks that the path still
  names the directory it locked (the locked handle's device and inode equal those of
  `std::fs::symlink_metadata` of the path) and otherwise fails this place: between one
  start's making and its locking, a second start could take the new directory for a
  leftover and replace it.

@@@ F10 design/FOLLOWUPS.md (M-4: w14s4-bi-4)
<<<
pointing at S4-E1 to S4-E4 (the W-14 note
>>>
pointing at S4-E1 to S4-E4 and S4-E9 (the W-14 note

@@@ F11 design/FOLLOWUPS.md (M-4: w14s4-bi-12)
<<<
T17 to T20, T25 to T27 go to
>>>
T17 to T20, T25 to T32 go to

@@@ F12 design/FOLLOWUPS.md (M-2, M-3, M-5, M-6, N-1, N-2: filed after the last w14s4 entry)
<<<
- Owed: scripts/w14s4-spec-gate.sh needs its row in the coordinator's scripts/catalog/refugium-wallet.tsv (another repo; the coordinator adds it).
>>>
- Owed: scripts/w14s4-spec-gate.sh needs its row in the coordinator's scripts/catalog/refugium-wallet.tsv (another repo; the coordinator adds it).

## w14s4-r1-m2-gui-io-methods

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md M-2
- Owed: S4-8 names two of mr-codec `Io`'s seven required methods (mr crates/mr-codec/src/app/io.rs L11-L30). The build either gives the other five trivial bodies (a refusing `Failure` where the method returns a `Result`, `false` for `stdout_is_terminal`; none is called by `ask_root_passphrase`) or uses `mr_codec::app::io::ScriptedIo::new("<first>\n<second>\n")` and its `stderr()`, and says which in the plan.

## w14s4-r1-m3-core-wait

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md M-3
- Owed: S4-12 Removal "waits for any running core to return": `worker::spawn_blocking` returns no handle (crates/mr-gui/src/worker.rs L25-L41). The plan names the mechanism (a running-core count the done path lowers, or a variant returning the `JoinHandle`).

## w14s4-r1-m5-source-kept

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md M-5
- Owed: S4-11 keeps "what the holder typed in every field" but does not say the picked source is kept after a letters edit; row G-15 ("after Next three times") assumes it is. The build keeps the picked source; the next spec fold adds "and the picked source".

## w14s4-r1-m6-sitting-core-dumps

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor (secret handling: logged, never gating)
- Owning phase: W-14 stage 4 build (with the note's file-layer hardening item)
- Source: design/agent-reports/review-w14s4-spec-r1.md M-6
- Owed: the Sitting UI child runs with core dumps on while it holds the draws, passphrase and words (crates/mr-gui/src/child.rs L155 `TODO(plan A5)`), and a killed run leaves `in/root-1.draws` and `in/root-1.passphrase` on the RAM disk until the next start. File with the file-layer hardening item.

## w14s4-r1-n1-red-row-use

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md N-1
- Owed: S4-3's RED row "error E0432 (unresolved imports)" holds only if the test imports the items with `use`; inline paths give E0425. The test imports them with `use`.

## w14s4-r1-n2-prompt-args

- Tier: W-14 stage 4 (mr root texts, mr-gui Sitting build)
- Status: deferred-minor
- Owning phase: W-14 stage 4 build
- Source: design/agent-reports/review-w14s4-spec-r1.md N-2
- Owed: S4-8 `ask_root_passphrase(io, 1, …, …)` leaves the two prompt arguments unnamed; the build passes S4-X3's two lines (the GUI `Io` ignores them).

@@@ F13 design/SPEC_w14s4_root.md (S4-21 heading: STOP 1, not STOP-1)
<<<
**STOP-1.
>>>
**STOP 1.

@@@ F14 design/SPEC_w14s4_root.md (S4-21 heading: STOP 2, not STOP-2)
<<<
**STOP-2.
>>>
**STOP 2.

@@@ F15 design/SPEC_w14s4_root.md (S4-21 heading: STOP 3, not STOP-3)
<<<
**STOP-3.
>>>
**STOP 3.

@@@ F16 design/SPEC_w14s4_root.md (S4-21 heading: STOP 4, not STOP-4)
<<<
**STOP-4.
>>>
**STOP 4.

@@@ F17 design/SPEC_w14s4_root.md (S4-21 heading: STOP 5, not STOP-5)
<<<
**STOP-5.
>>>
**STOP 5.

@@@ F18 design/SPEC_w14s4_root.md (S4-21 heading: STOP 6, not STOP-6)
<<<
**STOP-6.
>>>
**STOP 6.

@@@ END
~~~~

Apply: `python3 -I apply.py <worktree> edits.txt` (each old must occur exactly once; edits apply in order). Then run the gate and `--self-test design/SPEC_w14s4_root.md` (expect the two lines under Measured) and put their outputs in the fold commit message.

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

Counts: 0 Critical, 1 Important (I-3 fix text lacked the first-frame signal; corrected in F3), 0 Minor, 0 Nit of my own; reviewer r1 0C/5I/6M/2N dispositioned: 5 I folded (I-2, I-5 corrected), M-1 and M-4 folded, M-2, M-3, M-5, M-6, N-1, N-2 filed.
