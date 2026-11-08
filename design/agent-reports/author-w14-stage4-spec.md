# Author report: W-14 stage 4 spec (Make a root)

Spec: design/SPEC_w14s4_root.md; gate: scripts/w14s4-spec-gate.sh; commit ff2d46d on
spec/w14s4-root (base a7fbb7e). Sources: architect report coord 808eba11, walk coord
71e4b52c, mr 08b6ccb7, rw a7fbb7e (all 2026-11-08).

## Per spec section, what it decides

- S4-0: two PRs, mr step 1 first (M12); the first testable build end to end (Q1); scope
  out (S1, S2, S4-S6, seed backup, section 3.7, network choice; English only; one root
  per sitting, every file root-1).
- S4-1: NONE_WARNING, TOSS_RULE, ENGRAVE, mask_of_letters, mask_letters become pub in
  mr_codec::app::root; new plate_letters_line(mask) and screen_fingerprint_line(entropy,
  passphrase); mr root calls them; nothing else in mr root changes.
- S4-2: what mr-cli keeps; byte-identity proven by 23 named existing mr tests (gate-checked
  to exist) and gate rows A-1..A-7, A-H rerun with MR_BUILD_REV.
- S4-3: no existing test changes; new w14s4_app_root_texts_public, RED E0432 (NOT RUN).
- S4-4: mr-codec no feature; rev bump; mr-gui `sitting = []` not default; build.rs compiles
  the Sitting root .slint only with CARGO_FEATURE_SITTING; Sitting widgets are not
  GuardedFields (M9); online build unchanged; start opens the Sitting window; cores take
  the dir as &Path; worker threads with generation numbers; Linux-only CI.
- S4-5: S3 top-to-bottom order (Q2 (d)); progressive parts; accessible labels; what is
  never shown (HISTORY_OFF_LINE, "then an empty line to end", mr's usage refusal).
- S4-6: 15 boxes B..P plus No letter; NONE_WARNING while No letter ticked; Next refusals
  T6/T7 keep ticks; letters file and mask.
- S4-7: three sources, no default; toss rule with Pills; draws text passed unchanged
  (lowercase refused as mr); refusal text = Failure message; NotMixed/Published clear the
  field, others keep it; draws file deleted on refusal.
- S4-8: two masked fields through ask_root_passphrase with a GUI Io; mismatch (pending
  STOP-2); match writes the passphrase file and runs the root core (fingerprint, words).
- S4-9: T22 only if non-empty, fingerprint line screen-only, note (a) on the next line,
  Show the words.
- S4-10: words view: numbered 3x8 columns, G14 (pending STOP-1), ENGRAVE, destroy line,
  Back (pending STOP-5); read failure text.
- S4-11: edits drop later acceptance, files and the result; typed text kept (pending
  STOP-3); stale results dropped.
- S4-12: the four files, modes and exact contents; write failure; removal on exit;
  location and leftovers pending STOP-4.
- S4-13: every holder text with source (gui/arch/mr-const/mr-sub/mr-line), refusals
  S4-R1..R9, not-shown S4-X1..X3.
- S4-14: 26 mr rows (7 roots, help, 15 refusals, 2 cross-checks) with exact streams.
- S4-15: 15 GUI rows cross-checked against mr rows.
- S4-16: sitting-feature-check.sh (fails on cargo error and on the needle), its
  self-test (control via `-i mr-gui-no-such-package`), Linux nextest/clippy with
  --features sitting.
- S4-17: 15 new tests in three files; no existing test changes.
- S4-18: errata S4-E1..E8. S4-19: deferred items and destinations. S4-20: 13 build-impact
  items. S4-21: 6 STOPs. S4-22: what the gate checks and not.

## Gate output

RED (first run, scratchpad gate-red.txt): 141 passed, 4 failed:
- cite mr root.rs L69-L70 anchor not there (doc line has `///`; fixed to L55 + L70);
- cite rw plan L1437 (the sentence is at L1438);
- row A-H stdout 25 lines, spec said 20;
- cargo-gate cargo error: `-p mr-gui-no-such-package` exits 0 and prints the tree (control
  moved to `-i`; spec S4-16 corrected).
A second run, after widening the cite regex to cites without "(" (the first form missed
40 cites), failed once more: note L844-L845 -> L848-L849.

GREEN: `w14s4-spec-gate: 184 passed, 0 failed` (71 cites, 26 rows, 15 gui-rows,
5 cargo-gate legs:
off exit 0/0 needle lines; --features sitting 1; default=[sitting] 1; old command 0 (F1);
cargo error exit 101 with empty stdout). NOT RUN (build-owed): the 5 not-run commands.
--self-test: all 13 plants fail the gate. ci/code-docs-check.sh: ok.

## Errata

S4-E1..E4 (frozen note: section 7.1 gate, the sitting feature's dependency, removal on
exit, stage-map row 4); S4-E5 (mr FOLLOWUPS M0d); S4-E6 (wallet Cargo.toml comment);
S4-E7 (wallet plan M0d, A0d, L1423, L1430, L1438, L2331); S4-E8 (SPEC_ui section 10.3).
Each carries a one-line justification in the spec and is a Build impact item
(w14s4-bi-3..7).

## STOPs

1. G14 line placement: Q1 puts it on S3, Q2 (d) after the words. Recommend the words view.
2. Passphrase mismatch: what the GUI keeps. Recommend clearing both fields, keeping
   letters and draws.
3. Editing an earlier part after acceptance. Recommend all editable; edits drop later
   acceptance, files and the result; typed text kept.
4. Sitting directory: /run is not user-writable on a desktop; leftovers after a kill.
   Recommend /run then $XDG_RUNTIME_DIR fallback (needs a note erratum), and removing a
   leftover.
5. Leaving the words view and closing. Recommend Back only plus a close confirmation.
6. Selectable words. Recommend unselectable plain text.

## Not covered

Layout, spoken form, gui wording (PROVISIONAL), STOP answers, GUI screen behaviour beyond
mr cross-checks, errata replacement texts against later files, FOLLOWUPS by hand only,
the build's new tests. The catalog row for the gate script lives in the coordinator repo
(FOLLOWUPS w14s4-m-catalog-row).

Findings in wallet main or mr master: none Critical or Important. Minors filed:
w14s4-bi-12, w14s4-bi-13, w14s4-m-cli-in-gui, w14s4-m-slint-secrets,
w14s4-m-catalog-row.

Counts: 0 Critical, 0 Important, 5 Minor, 0 Nit; 6 STOPs.
