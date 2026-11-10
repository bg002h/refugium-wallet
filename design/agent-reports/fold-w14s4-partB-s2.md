Resolved: the fmt red (STOP 1) and the Owed-format STOPs were ruled and cleared; the fold is finished (see Continuation 3). No open STOP.

# Fold w14s4 Part B s2 I1-I3 (folder, Haiku)

Worktree /scratch/cache/w14s4-build-fold, branch b7/w14s4-sitting. Start head 7518f86.
Brief: /scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/fold-w14s4-partB-s2.md.

## Step 1: test fixes (done, committed 123999f)

Texts taken from design/agent-reports/whole-diff-w14s4-partB-s2.md by script (I1 block into
`w14s4_write_failure_drops_later` before its closing brace, sitting_root.rs; I2 block into
`w14s4_s3_change_drops_results` before its closing brace, sitting_screen.rs; I3 `[Kind; 7]` -> `[Kind; 8]`
and the `none-box` line after the `box` line in `w14s4_close_asks`, sitting_screen.rs). All anchors matched
exactly once. The M1/M2 texts in the reference diff fix-root.diff were NOT applied (not in this brief).
RED not re-planted (brief: reviewer observed each assertion RED).

Command (once, to a file):
`cargo nextest run --locked -p mr-gui --features sitting -E 'binary(sitting_root) + binary(sitting_screen) + binary(sitting_build)'`
Log: /tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/0e291cf2-5dba-4774-90f4-6405b97f7a82/scratchpad/step1-nextest.log
Summary: `Summary [   1.055s] 25 tests run: 25 passed, 0 skipped` (EXIT 0). Summary pasted in the commit message.

## STOP 1: fmt red on the I1 text (sitting_root.rs)

`cargo fmt --check -p mr-gui` on 123999f: rc 1, two hunks, both in the I1 block, as written in the report:
- sitting_root.rs:471 `assert!(got.line.starts_with(&format!("could not write {}: ", Part::Draws.path(&dir).display())));` (rustfmt wants it wrapped over 4 lines).
- sitting_root.rs:480 `let got = root::passphrase_next(&dir, r.pass.0, r.pass.1).err().expect("refused");` and the matching `starts_with` line (rustfmt wants 3 and 4 lines).
The reference diff /scratch/cache/whole-diff-w14s4-partB/s2/h/fix-root.diff has the rustfmt-wrapped form of these lines.
Brief: "report's texts win" and "never reflow". Applying the wrapped form would be a choice beyond the text, so I did not do it.
Decision needed: (a) accept the wrapped form from fix-root.diff for these two statements (text otherwise identical), or (b) keep the report text and accept a red fmt gate. Commit 123999f is local and unpushed; it can be amended once you choose.
Log: /tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/0e291cf2-5dba-4774-90f4-6405b97f7a82/scratchpad/fmt-diag.log (diagnostic, not the gate).

## STOP 2: FOLLOWUPS Owed format (step 2 not done)

The brief's Owed rule is "the finding's heading text verbatim, plus its file:line from the first line of the finding body".
This does not apply to many findings as written:
- s1 (whole-diff-w14s4-partB-s1.md L25-29): findings are bullets with a bold label (M1, M2, M3, N1, N2), not headings. No heading text to copy verbatim.
- s2 I1: the first body line's location is the spec (`design/SPEC_w14s4_root.md` l.409-413), not the code (sitting_root.rs l.449-468).
- s2 I2 and M1/M2/M3, I3: heading text exists, but the first body line has no file:line (I3 and M1 name files only; M2 `root.rs` with no line; M3 none).
- s2 N1: a list heading; the first body line `files.rs ... SURVIVES` has no line number; the secret-handling item is the last sub-bullet.
Needed: the exact Owed text for each of the 12 entries (or a rule for label-only and no-line cases), and where the "secret-handling (never gates)" tag goes in s2-n1.
Not guessed; no FOLLOWUPS commit made.

## Not run (blocked by the stops above)

- Step 2 FOLLOWUPS commit.
- Step 3 gates: plan gate `green` (command per briefs/w14s4-partB-b7b.md step 3 and briefs/w14s4-partB-b7.md step 2; needs MR, MR_BUILD_REV, PLAN/FOLLOWUPS exports and a new CARGO_TARGET_DIR under /scratch/cache), cargo fmt --check, clippy native and windows-gnu. fmt is already red (STOP 1).
- Step 4 push HEAD:build/w14s4-sitting, `gh workflow run ci.yml`, `gh run watch`. Not pushed. No CI run.

## Counts

Head: 123999f (local, unpushed). Tests: 25/25 pass. Gates: fmt red, others not run. STOPs: 2.
0 C / 2 STOP / 0 M / 0 N

## Continuation (controller ruling, 2026-11-09; second folder)

Head now ff13d6d (step 1 amended twice: 123999f -> cf83963 -> ff13d6d). Worktree /scratch/cache/w14s4-build-fold.

**STOP 1 (fmt) resolved by ruling (a); wording conflict flagged.**
- `cargo fmt -p mr-gui` reflowed exactly two statements in `sitting_root.rs` (the two `got.line.starts_with(&format!(...))` asserts, and the `passphrase_next(...).err().expect("refused")` line split over three lines). `git diff` before the amend: 11 insertions, 3 deletions, all in those statements. `sitting_screen.rs` unchanged. `cargo fmt -p mr-gui -- --check` after: exit 0.
- The ruling asked that the reflowed statements match `fix-root.diff`'s form exactly. They cannot: rustfmt keeps those statements multi-line, so the single-line text from the report is not the file's form after fmt. They match token for token (whitespace-stripped, the I1 block is a substring of the file). Flagged for the controller; I did not choose between the forms beyond the ruling.
- Amended message: Summary line replaced with this run's `Summary [   1.056s] 25 tests run: 25 passed, 0 skipped` (was 1.055s).
- Step-1 command re-run (`cargo nextest run --locked -p mr-gui --features sitting -E 'binary(sitting_root) + binary(sitting_screen) + binary(sitting_build)'`): exit 0, 25 passed, 0 skipped.

**STOP 2 (step 2 not done): the ruling's STOP condition is met for s2 Nits.**
- The ruling says STOP if a report has more or fewer Minors/Nits than the slug list. Step 2 lists `-s2-n1` (one Nit). `whole-diff-w14s4-partB-s2.md` tallies `0 C / 3 I / 3 M / 7 N`, and its Nit group is one heading, `### N1: equivalent / redundant survivors (one line each)`, with seven bullets: `files.rs` `options.mode(0o600)`; `dir.rs` `private_dir` `mode(0o700)`; `same_dir` dev half; `dir.rs:` `try_place` non-dir guard; `files.rs` `letters_mask`; `screen.rs` busy-guard; `screen.rs` `on_words_back` (the secret-handling item).
- Question 1: is s2 N a single entry (`-s2-n1`, as step 2 says) or seven entries? The ruling's own count says seven.
- Question 2: if one entry, what is its Owed? The group heading has no first sentence, only the bullet list.
- s1 counts match the slugs (M1-M3, N1-N2). s2 Minors match (M1-M3). Owed text for the s1 and s2 Minors was not drafted, so it is not verified.
- No FOLLOWUPS commit was made. Steps 3 (plan gate and fmt/clippy) and 4 (push, CI) were not run: they gate and push the head that includes step 2, and the brief stops here.

**Not run:** step 2 commit, step 3 gates, step 4 push and CI. Nothing pushed. No `gh` calls made.

## Counts

Head: ff13d6d (local, unpushed). Tests: step 1 25/25 pass. Gates: fmt clean after ruling (a); plan gate, clippy not run. STOPs: 2 (STOP 1 resolved, flagged; STOP 2 open).
0 C / 2 STOP / 0 M / 0 N

## Continuation 2 (second continuation folder, 2026-11-09)

**⚠ STOP at step 2 (Owed format for s2 M1-M3); nothing committed in step 2; steps 3-4 not run.**

Start head ff13d6d (step 1 done, fmt clean; `git status` shows only this report untracked). No FOLLOWUPS change made, no gate run, no push, no `gh` call.

### STOP: s2 Minor Owed text (Continuation 1 rule, "the finding's first sentence")

The rule is applied without question to the s1 bullets (bold label M1..N2, plus the first sentence) and to s2 N1 (exact text in Continuation 2). It is not settled for the three s2 Minors, because their findings are `### M1 (Minor): ...` headings followed by a body. Three readings:
- (A) the body's first sentence (candidate drafted below, end marker `rather than failing.` / `SURVIVES.` / `(delete also fails).`).
- (B) the heading text as the sentence. It has no terminal period, so reading (B) needs one added, e.g. `M1 (Minor): the 5 timeout mutants hide a gap a bounded test catches.`. That is a character not in the source.
- (C) the heading label plus the body's first sentence.

Continuation 1 replaced the original "heading text verbatim" with "first sentence verbatim", which points to (A), but it does not say so. I did not choose. Step 2 is one commit of nine entries, so I did not commit six and hold three. Ruling needed: the Owed text for `w14s4-partB-wd-s2-m1`, `-m2`, `-m3`.

### Candidate Owed lines (cut verbatim from the reports by script, not retyped)

Script: `S/owed.py` in the scratchpad (`S` = `/tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/0e291cf2-5dba-4774-90f4-6405b97f7a82/scratchpad/s2fold`); output `S/owed.out`, appended below. The s1 five and s2 N1 are unambiguous under the rules. The s2 M1-M3 lines use reading (A) and are NOT approved.

w14s4-partB-wd-s1-m1 :: M1 screen.rs:384-392 (draws done, `Err` arm) and screen.rs:476 (root done, `Refused` arm): a second Next with no edit after a part was accepted, followed by a core refusal, leaves the earlier acceptance shown. See design/agent-reports/whole-diff-w14s4-partB-s1.md M1.
w14s4-partB-wd-s1-m2 :: M2 screen.rs:235/194 vs :372/:455: letters Next and draws Next stay enabled while a *later* part's core runs (only "that part's Next" is disabled, as S4-4 says). See design/agent-reports/whole-diff-w14s4-partB-s1.md M2.
w14s4-partB-wd-s1-m3 :: M3 dir.rs:107-118 and files.rs:68-75 print T31, T32, T25 and T27 from `format!` literals. See design/agent-reports/whole-diff-w14s4-partB-s1.md M3.
w14s4-partB-wd-s1-n1 :: N1 screen.rs:397-403/482-488: a worker spawn failure only goes to `diag!`; the holder sees Next re-enabled and no line. See design/agent-reports/whole-diff-w14s4-partB-s1.md N1.
w14s4-partB-wd-s1-n2 :: N2 SPEC S4-4 says sitting.slint's "first line is `export * from "app.slint";`", but it is line 5, after four `import` lines (ui/sitting.slint:1-5). See design/agent-reports/whole-diff-w14s4-partB-s1.md N2.
w14s4-partB-wd-s2-m1 [reading A] :: `CoreGuard::drop` (count never lowered) and `CoreCount::wait_idle` (`while *n > 0` -> `>= 0`) hang `w14s4_core_wait_on_exit` (unbounded `remover.join()` / `cores.wait_idle()`); with no nextest `slow-timeout`/`terminate-after` and no `timeout-minutes` in `.github/workflows/ci.yml`, a regression stalls CI for the runner default (6 h) rather than failing. See design/agent-reports/whole-diff-w14s4-partB-s2.md M1.
w14s4-partB-wd-s2-m2 [reading A] :: `root.rs` `passphrase_next` mismatch arm `delete_from(dir, Part::Passphrase)` -> `Part::Words`: SURVIVES. See design/agent-reports/whole-diff-w14s4-partB-s2.md M2.
w14s4-partB-wd-s2-m3 [reading A] :: `root_core`'s `files::delete_from(dir, Part::Words)` on a words write failure cannot be observed with a directory in place (`remove_file` on a directory fails silently), nor a read-only `out/` (delete also fails). See design/agent-reports/whole-diff-w14s4-partB-s2.md M3.
w14s4-partB-wd-s2-n1 [Continuation 2 exact] :: N1 groups seven Nits: equivalent or redundant mutation survivors, listed one per line, and one secret-handling item (words not cleared on Back). See design/agent-reports/whole-diff-w14s4-partB-s2.md N1.

### Entry shape (for the commit, after the ruling)

Per the reference entry `w14s4-plan-r3-m3`: `## <slug>`, blank line, then `- Tier: W-14 s4 Part B whole-diff (Minor, unfixed)` (or `(Nit, unfixed)`; s2 N1 Tier ends ` [secret-handling: never gates]`), `- Status: deferred-minor`, `- Owning phase: W-14 s4 (ownerless; batch at end)`, `- Source: design/agent-reports/<report> (<id>)`, `- Owed: <line above>`. Nine entries, one per slug (s2 N1 is one entry).

### Not run

Step 2 commit; step 3 (`green` plan gate, fmt --check, clippy native and windows-gnu); step 4 (push HEAD:build/w14s4-sitting, `gh workflow run ci.yml`, `gh run watch`). Each acts on the head that includes step 2, so none ran. Head stays ff13d6d, local only.

## Counts

Head: ff13d6d (local, unpushed, unchanged). Tests: step 1 25/25 pass (previous folder). Gates: none run in this folder. STOPs: 1 (s2 M1-M3 Owed reading).
0 C / 1 STOP / 0 M / 0 N

## Continuation 3 (Sonnet implementer, 2026-11-09)

Owed wording (my call per the brief): s1 bullets = bold label + first sentence; s2 M1-M3 = heading label (`M1`) + the body's first sentence (reading C); s2 N1 = Continuation 2's exact text. Each followed by ` See <report> <id>.`. Entries generated by script (scratchpad `s2fold/gen.py`, cut verbatim from the reports; asserts 9 entries), appended to design/FOLLOWUPS.md in the `w14s4-plan-r3-m3` shape. s2 N1 Tier ends ` [secret-handling: never gates]`.

Step 2: commit a3c8ab8 `followups: file Part B whole-diff s1 M1-M3 N1-N2, s2 M1-M3 N1 (deferred-minor)`, 9 entries, FOLLOWUPS.md only.

Step 3 (head a3c8ab8; new CARGO_TARGET_DIR /scratch/cache/fold-s2-rw-target, OUT /scratch/cache/fold-s2-out; MR=/scratch/cache/b7-mr-target/debug/mr, MR_BUILD_REV=5d283357, as the b7b run):
- Plan gate `green` inside `nix develop .# -c env ...` once: `RESULT PASS (green)`, 61 PASS lines, 0 FAIL, "plan check ... 48 follow-ups, 0 failure(s)". Log: /tmp/claude-1000/-scratch-code-shibboleth-refugium-coordinator-coordinator/0e291cf2-5dba-4774-90f4-6405b97f7a82/scratchpad/green.txt
- `cargo fmt --check -p mr-gui`: rc 0.
- `cargo clippy --locked -p mr-gui --all-targets --features sitting -- -D warnings`: rc 0 (native), no warnings.
- same with `--target x86_64-pc-windows-gnu`: rc 0, no warnings.

Step 4: pushed 59ec464..a3c8ab8 to build/w14s4-sitting. Dispatch run 42698320064 (PR-event run 42698324229 also started). Results below.

CI, head a3c8ab8. Dispatch run 42698320064: completed success. Jobs: run decision success; deny/codec check/unwrap deny success; linux (nextest, clippy, clippy windows-gnu, fmt) success; real windows (Xvfb) success; windows (nextest, clippy; x86_64-pc-windows-gnu) success; regtest (Core 31.1 and 26.0) success.
PR-event run 42698324229: completed success; same jobs success, windows (nextest, clippy) skipped (as in earlier PR runs). Policy job not in either job list (as in b7b).
PR rw#94 left DRAFT; nothing merged.

## Counts

Head: a3c8ab8 (pushed). 0 STOPs open.
0 C / 0 I / 0 M / 0 N
