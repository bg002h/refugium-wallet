**⚠ Important: `plan-saveload-gate.sh static` is RED on head f675022 (1 failure, a stale red proof); fix ruled in Q2.**
architect saveload-p3-mint: 2 answered; 0 prior rulings changed

# architect-saveload-p3-mint (Opus): MINT_PAGE and Close at P3

Worktree /scratch/cache/build-saveload-p3/wt, head f675022. Rulings applied and gated in a scratch
`git worktree` at f675022 (/scratch/cache/architect-saveload-p3-mint/wt, now removed); the applied
diff is saved at /scratch/cache/architect-saveload-p3-mint/ruling.diff.

## Q1. Which text binds, and what MINT_PAGE holds at P3

**Answer: the spec binds. MINT_PAGE stays as it is at f675022 (5 stops: "Save", "Back to start",
Steps 1-3). No code change. The plan's "P3 adds Close" is a plan defect, fixed by the plan edits below.**

Why. The plan says so itself, PLAN L5-6: "Where plan and spec disagree the spec wins and the plan is the
defect." The spec, §SL-9 L360: "While a file is open the header shows "Close" right of Save." The
build matches the spec: shell.slint L386 `close-shown: SaveLoadBridge.file-open;` and L289
`if root.close-shown: header-close := IceButton` (an `if`, so with no file there is no element and no
focus stop). The test's walk opens no file: w38_xvfb.rs `wired()` L322-362 goes from Start via
`walk_to_minted` and never opens or saves a file. So on that page the header shows Save and Back to start
and no Close, which is what MINT_PAGE already lists. The CONST row could not catch this. check.py
L191-196 only tests that `^const MINT_PAGE` exists. Close with a file open is already covered by the
spec's own rows (sl3_t8c_with_open_item "with Close beside Save", sl3_close_*). No spec erratum is
needed (the spec is consistent), so SL-E24b is not used.

**Fold (Haiku, verbatim; each old text occurs once at f675022, which was checked by script):**
1. design/PLAN_gui_save_load_v0.md L430, replace
   `` constants of `w38_xvfb.rs` (`START` gains Open saved work; `MINT_PAGE` gains Save; P3 adds Close).``
   with the two lines
   `` constants of `w38_xvfb.rs` (`START` gains Open saved work; `MINT_PAGE` gains Save, and no Close at P3:``
   `` its walk opens no file).``
   (keep the 3-space indent on both lines).
2. Same file L860: delete the line `CONST w38_xvfb MINT_PAGE P3`.
3. Same file L864, replace `` `MINT_PAGE` gains the header Save at P1c and Close at P3.`` with
   `` `MINT_PAGE` gains the header Save at P1c and nothing at P3: the header shows Close only while a file``
   followed by a new line beginning
   `is open (spec §SL-9) and the Mint-page walk opens none.`, and then the rest of the old line
   (` In `w38_xvfb.rs` two buttons are labelled "Save"`) on the same line.
4. design/FOLLOWUPS.md `## saveload-spec-r3-m7` (L3723): `- Status: deferred-minor` becomes
   `- Status: closed (P1c; P3 part void, architect saveload-p3-mint)`.
5. Same entry L3727, replace `MINT_PAGE gaining Close (CONST w38_xvfb MINT_PAGE P3) closes in P3's GREEN.`
   with `the P3 part (MINT_PAGE gaining Close) is void: the header shows Close only while a file is open (spec §SL-9) and the Mint-page walk opens none (architect saveload-p3-mint).`
   The plan's `DISP saveload-spec-r3-m7 apply P1c ...` line stays (check.py §5 accepts a DISP for a closed entry).

## Q2. Static gate red on the head (found while running Q1's gate; Important, blocks)

**Answer: fold a one-line fix to scripts/plan-saveload-gate.sh L62 in the same fold.**

Why. On unmodified f675022, `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-saveload-gate.sh static`
gives `FAIL red proof: removed disposition did not fail as expected (rc=0)` and `RESULT: 1 failure(s)`
(/scratch/cache/architect-saveload-p3-mint/base.txt). Gate L62 takes the first `^DISP ` line
(`DISP saveload-spec-r1-m4 ...`) whatever its status. GREEN P3 (6ed544e) set that entry to
`- Status: closed (GREEN P3)` (FOLLOWUPS L3529). check.py L307 only needs a DISP for entries that are
deferred-minor, deferred, owed-to-build or open, so removing that line cannot fail and the proof reports a
broken checker. The builder ran the static gate at c384704, before GREEN. The fix picks the first DISP
whose entry still needs one, the same way `c` already does for CLOSE.

**Fold:** scripts/plan-saveload-gate.sh L62, replace the prefix
`  d=$(grep -m1 '^DISP ' "$PLAN" | cut -d' ' -f2); c=`
with
`  d=$(awk -v FU="$FOLLOWUPS_FILE" 'BEGIN{while((getline l<FU)>0){if(l~/^## saveload-/){n=substr(l,4)}else if(l~/^- Status: (deferred-minor|deferred|open)( |$)/&&n!=""){o[n]=1}}} /^DISP /&&($2 in o){print $2; exit}' "$PLAN"); c=`
(the rest of the line is unchanged). The script's purpose is unchanged, so its catalog row needs no edit.

## Run what I ruled
- RED (unmodified f675022): static `RESULT: 1 failure(s)`; the failing row is
  `FAIL red proof: removed disposition did not fail as expected (rc=0)`.
- GREEN (Q1 edits 1-5 plus the Q2 fix, scratch worktree at f675022, own CARGO_TARGET_DIR
  /scratch/cache/architect-saveload-p3-mint/target), rc=0, 23 ok rows
  (/scratch/cache/architect-saveload-p3-mint/fixed.txt):
  `ok   FOLLOWUPS: 30 entries dispositioned, 12 closing lines` (31 before: r3-m7 is now closed),
  part 1 `RESULT: 0 failure(s)`, `ok   red proof: removed disposition fails (no disposition)`,
  final `RESULT: 0 failure(s)`.
- No Rust code changes, so there are no test RED/GREEN rows. w38_xvfb is `#[ignore]` (Xvfb) and is untouched.
- Scratch worktree removed (`git worktree list` has no architect-saveload-p3-mint entry).

## Product questions for Brian
None. The spec decides when Close is visible (§SL-9 L360). Whether the W-38 real-X11 Tab test should also
walk a header with Close showing (a file open) is a test-coverage choice, not a holder-visible one.
It is recorded here only. I recommend not adding it: the sl3 rows already cover Close beside Save.

## Essential files
- design/PLAN_gui_save_load_v0.md:4-6, 427-431, 856-865
- design/SPEC_gui_save_load_v0.md:360-368
- crates/mr-gui/ui/shell.slint:285-292, 380-390
- crates/mr-gui/tests/w38_xvfb.rs:322-362, 460-472
- design/FOLLOWUPS.md:3526-3530, 3720-3727
- scripts/plan-saveload-gate.sh:59-70
- scripts/plan-saveload-check.py:191-196, 293-326

Counts: 0 Critical, 1 Important (static gate red on head, Q2), 0 Minor, 0 Nit
