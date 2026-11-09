architect preset-g2: 2 answered; 0 prior rulings changed

# Architect: Preset build G2 STOP (rw#87)

Inputs read at head 2a805e0 (worktree /scratch/cache/build-preset, untouched): the STOP
(design/agent-reports/build-preset.md:1-4), PLAN_preset_multi_role.md (STOP rules 49-54, G2 127-142,
Names 238-256, protocol 220-235, row 368-370, QUOTE 512-520, DISP 479), SPEC_preset_multi_role.md
(PM-10 cell 556, PM-12 item 7 591-594, PM-13 A2 614-617), SPEC_w14s2_s4_create.md:284, 352, 622-623,
create/mod.rs:1262-1335, 1581-1583, 1896-1906, create/menu/plane.rs:1-110, create/menu/mod.rs:174-193,
tests/create_menu.rs:1579-1597, mr-gui create_round.rs:1066-1084, create.slint:272-282, FOLLOWUPS
4053-4058. Scratch copy: /scratch/cache/arch-preset-g2/wt (gates run there).

## Q1. The classic pill's disabled state and reason

**Answer.**
- Accessor: `CreateModel::refuge_classic_reason(&self, r: menu::RefugeId) -> Option<&'static str>`;
  `Some(menu::CLASSIC_NEEDS_LOCK)` when none of the refuge's paths is a Decaying multisig or has its
  "Wait after each deposit" or "Not before" box ticked (a Secondary heir's drawn-ticked Not before
  counts), else `None`. `None` for an unknown id. It does not read the level (Guided simply does not
  draw the pill).
- Constant: `pub const CLASSIC_NEEDS_LOCK: &str` in `crates/refugium-view/src/create/menu/mod.rs`,
  directly after `CAP_REASON` (menu/mod.rs:193), with the doc line `/// S4-8 (§PM-13 A2): why a
  refuge's classic Slot table pill is disabled.` Text, verbatim from design/SPEC_w14s2_s4_create.md:623:
  "Classic needs a lock: give one of this refuge's spending paths a wait or a Not before."
  (grep -cF of that text: 1 in the S4 spec, 1 in SPEC_preset_multi_role.md:615.)
- `set_refuge_classic(r, true)` while `refuge_classic_reason(r)` is Some: a silent no-op (no plane
  change, no `plane_changed()`, no step 3 change). `set_refuge_classic(r, false)` is always obeyed.
- mr-gui: model only in this build. File `s4-gui-refuge-slot-table-pill` at G8.

**Why.** `Option<&'static str>` over the proposal's `Option<String>`: the text has no placeholder, and
the nearest sibling, a plane-level constant reason, is `refuge_cap_reason(&self) -> Option<&'static str>`
returning `menu::CAP_REASON` (mod.rs:1581-1583), tested as `assert_eq!(m.refuge_cap_reason(),
Some(CAP_REASON))` plus the literal (create_menu.rs:1586-1587); the same test shape fits here. Place:
S4 (Build my own) texts live in `create/menu/` (CAP_REASON, W22_WARNING, NAME_* in menu/mod.rs:174-193;
picker/editor texts in menu/path.rs:18-31), while `texts.rs` holds UI §8.3 round texts (texts.rs:1-3),
so texts.rs is rejected. The pill is a refuge-card (plane) control, not a path control, so menu/mod.rs
beside CAP_REASON, not menu/path.rs. S6 also edits menu/mod.rs, but only the step titles and a new
`BMO_INTRO_6` after `BMO_INTRO_5` (`git diff origin/main...origin/build/w14s2-s6 -- .../menu/mod.rs`),
far from line 193, so no merge overlap. Ignored click: the spec disables classic "as a disabled type
pill is (S4-5)" (S4 spec 623), disabled controls "ignore clicks" (S4 spec 352), and the model's own
precedent is `picker_choose`, "ignored while it is disabled" (mod.rs:1302-1309). Model only: the
mr-gui has no per-refuge Slot table pill at all (`CrRefuge`, create.slint:272-282, has no slot field;
`set_refuge_classic` has no caller in crates/mr-gui), so Build my own in the GUI can never write
`slots classic` and no wrong card results; G7's scope (plan 83, PM-12 item 7 asks only for the model
code "with §PM-10's create_menu rows", spec 591-594) does not include drawing a new control. Drawing the
whole pill (S4 spec 622 "each refuge card adds 'Slot table'") is a pre-existing S4 GUI gap, not this
build's; G8 files it: `s4-gui-refuge-slot-table-pill`, deferred-minor, "mr-gui draws no Advanced Slot
table pill on a Build my own refuge card (S4 spec 622-623); draw none/classic with
`refuge_classic_reason` as its disabled reason". Its owning phase (which GUI build draws it) is the
coordinator's to assign; not decided here.

**Changes.** Plan edits E1-E3 below (Names, G2 file list, row). Code by the implementer at G2. No spec
fold: the text and rule are already in both specs.

## Q2. Is r3-m2's "no new items to stub" wrong, and the plan edit

**Answer.** No. The words "no new items to stub" in FOLLOWUPS `preset-plan-r3-m2` (FOLLOWUPS:4058) are
said of G4 and G5 only: "untrue for G4, G5 (no new items to stub; rows fail on the G3 port's
assertions) and G2's `pm_s4_classic_needs_lock`". G2 is named there only because its row's RED reason
was "first assertion", not a stub panic (plan 368-369). The plan's r3-m2 disposition (DISP line 479:
"G4 and G5 RED rows fail on the G3 port's assertions, not on a stub panic; any failure satisfies the
gate") does not mention G2 and stays true. With Q1's accessor in Names, G2 now has a stub, so the row's
RED reason changes (E3); the r3-m2 sentence and DISP 479 need no edit, and the FOLLOWUPS entry stays
as the review's own words (its G2 clause is now historical; the gate only needs failure, as it says).

**The plan edit** (anchored script; each old text must occur exactly once, else it exits non-zero):
`/scratch/cache/arch-preset-g2/bin/apply-g2-names.py design/PLAN_preset_multi_role.md`, output
"applied 4 edits". Resulting diff (45 lines, /scratch/cache/arch-preset-g2/plan.diff):

- E1 (line 39) old: "- G2: `create/run.rs`, `create/menu/checks.rs`, `create/mod.rs`, `tests/create_menu.rs`."
  new: "- G2: `create/run.rs`, `create/menu/checks.rs`, `create/menu/mod.rs`, `create/mod.rs`, `tests/create_menu.rs`."
- E2 (Names, before "In `texts.rs`: `ROW_COSIGNER_DISABLED` (PT-1),") insert the paragraph:
  "For G2 (§PM-13 A2), on `CreateModel`: `refuge_classic_reason(r: RefugeId) -> Option<&'static str>`:
  `Some(CLASSIC_NEEDS_LOCK)` for a refuge none of whose paths is a Decaying multisig or has its wait or Not
  before box ticked, else None (None for an unknown id; the level is not read). `set_refuge_classic(r, true)`
  while it is Some changes nothing (no step 3 change), as `picker_choose` ignores a disabled pill. In
  `create/menu/mod.rs`, after `CAP_REASON`: `CLASSIC_NEEDS_LOCK`, QUOTE A2. Model only: mr-gui draws no
  refuge Slot table pill yet (filed at G8, `s4-gui-refuge-slot-table-pill`)."
- E3 (row, 368-369) old: "Legs as the spec cell. RED: first assertion (classic enabled on a\n  lock-less refuge)."
  new: "Legs as the spec cell, the reason equal to QUOTE A2, and\n  `set_refuge_classic(r, true)` on the
  disabled pill leaving it none. RED: panics `not implemented` at the\n  `refuge_classic_reason` stub
  (first assertion: a lock-less refuge's reason)."
- E4 (QUOTE block) append after "QUOTE WT-K2 Bob's kit (Co-signer)":
  "QUOTE A2 Classic needs a lock: give one of this refuge's spending paths a wait or a Not before."
  (machine-checks the constant's text against the spec, check 7 of plan-preset-check.py).

Stub at RED G2 per protocol 223-224: `refuge_classic_reason` body `unimplemented!()`,
`CLASSIC_NEEDS_LOCK = ""` (as G1 stubbed its constants, plan 120).

**Gate dry-run** on the scratch copy, `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md
scripts/plan-preset-gate.sh static` (edited plan; full output /scratch/cache/arch-preset-g2/static-new.txt):

    ok   index: 22 rows, 15 spec rows, crates and binaries agree
    ok   CHANGE lines equal PM-10's existing table (21) plus 20 CHANGE+
    ok   FILTER and KILL lines cover the 22 rows
    ok   coverage: 78 units, every one mapped
    FAIL deferred-minor with no disposition: s6-preset-kit-save
    ok   E1: old or new text present
    ok   spec gate: 112 ok lines
    ok   spec gate self-test
    (12 "ok red proof" lines)
    RESULT: 1 failure(s)

The same run with `PLAN=` the unedited plan gives identical output (diff: only the temp dir name), so
the only failure is the expected S6 one. The checker prints its QUOTE "ok" only when nothing failed, so
QUOTE A2 was checked directly: `python3 -I scripts/plan-preset-check.py` on the edited plan gives
"RESULT: 1 failure(s)" (the S6 line only); with A2 planted as "Classic needs a lock now: ..." it gives
"FAIL QUOTE A2 not in the spec: ..." and "RESULT: 2 failure(s)".
`plan-preset-gate.sh build` (/scratch/cache/arch-preset-g2/build-new.txt): S5 landed ok, mr-codec pin ok,
FILTER G1 1/1, every CHANGE list ok (25/25, 10/10, 5/5, 1/1), list red proof ok; "FAIL FILTER G2 lists
0 of 2" ... G7 and KILL G7: the rows of G2-G7 are not written yet at this head; E1-E4 touch no
FILTER/KILL/CHANGE line, so this mode is unchanged by the edit and goes green as the groups land.

**Fold:** yes, a plan fold (E1-E4 via the script) before RED G2; no spec fold.

## Open items

- `s4-gui-refuge-slot-table-pill`: which phase draws the Build my own Slot table pill in mr-gui
  (coordinator to assign; not a G2 blocker).

Essential files:
- /scratch/cache/build-preset/design/PLAN_preset_multi_role.md:39, 238-256, 368-370, 512-520
- /scratch/cache/build-preset/design/SPEC_w14s2_s4_create.md:622-623
- /scratch/cache/build-preset/crates/refugium-view/src/create/mod.rs:1296-1309, 1576-1583, 1896-1906
- /scratch/cache/build-preset/crates/refugium-view/src/create/menu/mod.rs:186-193
- /scratch/cache/build-preset/crates/refugium-view/src/create/menu/plane.rs:10-20, 76-100
- /scratch/cache/build-preset/crates/refugium-view/tests/create_menu.rs:1579-1597
- /scratch/cache/arch-preset-g2/bin/apply-g2-names.py

Counts: questions 2 answered; prior rulings changed 0; plan edits 4 (fold needed); spec edits 0;
open items 1 (coordinator); Critical 0, Important 0.
