**⚠ r1: 0C/7I/5M/2N**

# Review: Preset multi-role plan r1 (Opus, medium)

Artifact: refugium-wallet PR #82, `design/PLAN_preset_multi_role.md`, coverage tsv, `scripts/plan-preset-{gate.sh,check.py}`, head c288a59.
Fold authorship: plan r0 author (report plan-preset-author.md) and architect STOP fold c288a59 (Opus). All findings are against the whole artifact (round 1); [fold] = introduced by c288a59.

## Findings (appended as found)

### I-1 [pre-existing in plan r0, kept by fold] G7 names a Slint callback that already exists: `tick-role`
- Where: PLAN_preset_multi_role.md:173-175 (G7 GREEN: "callbacks `tick-role(row, role-index, on)` replaces `set-role`").
- Fact: `crates/mr-gui/ui/round/create.slint:283` already declares `callback tick-role(int, int, bool);` on the same `CreateBridge` global (Build my own's MenuPersonCard, :1109; handler `create_round.rs:268` `b.on_tick_role`), and the S5 branch keeps it (`origin/build/w14s2-s5` create.slint:308). The plan also says "Build my own's `CrPerson` and its callbacks are untouched".
- Failure: as printed, G7 declares a second `tick-role` on one global (Slint compile error) or reuses Build my own's one, whose single Rust handler routes to `person`/`tick_role`, so a Preset role tick lands on Build my own's model. The implementer must choose a name or a dispatch: a STOP the plan does not list.
- Fix text (PLAN:173-175, replace the sentence): "callbacks `tick-row-role(row, role-index, on)` replaces `set-role` (role-index 0 Creator, 1 Co-signer, 2 Heir, 3 Executor, the order of `roles`), and `toggle-row-letter(row, role-index, letter)` replaces `toggle-letter(row, letter)`; Build my own's `tick-role` and its handler are untouched." (Verified: `grep -n 'tick-row-role\|toggle-row-letter' crates/mr-gui/ui/round/create.slint crates/mr-gui/src/*.rs` prints nothing at c288a59 and on origin/build/w14s2-s5.)

### Owed (settled, not counted): FOLLOWUPS default fails `ci/code-docs-check.sh` — exact fix text, run
Note: code-docs-check also fails on the bare file name, so no comment or usage line in either script may contain the file's name.
- `scripts/plan-preset-gate.sh:31` old `export FOLLOWUPS=${FOLLOWUPS:-design/FOLLOWUPS.md}` new (two lines):
  `[ -n "${FOLLOWUPS:-}" ] || { echo "usage: FOLLOWUPS=<the follow-ups file> $0 static|build|red <group>|green-group <group>|green"; exit 2; }`
  `export FOLLOWUPS`
- `scripts/plan-preset-gate.sh:11` old `# Environment (defaults: this repository's files): PLAN SPEC COV FOLLOWUPS.` new `# Environment: PLAN SPEC COV (defaults: this repository's files); FOLLOWUPS is required (exit 2 when unset).`
- `scripts/plan-preset-check.py:50` old `fu = open(env("FOLLOWUPS", "design/FOLLOWUPS.md"), encoding="utf-8").read()` new (four lines):
  `if not os.environ.get("FOLLOWUPS"):` / `    print("usage: FOLLOWUPS=<the follow-ups file> plan-preset-check.py [--want-post-edits]")` / `    sys.exit(2)` / `fu = open(os.environ["FOLLOWUPS"], encoding="utf-8").read()`
- `scripts/plan-preset-check.py:4-5` docstring: "Reads (paths from environment; PLAN, SPEC, COV default to this repository's files; FOLLOWUPS is required, exit 2 when unset):" and "... the coverage TSV, the follow-ups file."
- PLAN:189-191 (protocol step 2) the two commands become `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh red <G>` and `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green-group <G>`; PLAN:196 `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green`; PLAN:454 "(environment: PLAN, SPEC, COV default to this repo's files; FOLLOWUPS must be set, so every command prints `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh <mode>`)". Catalog usage the same prefix. (The plan's step 2 today prints the gate with no `nix develop`, though the script's header says it needs the devShell; one fix closes both.)
- Run on a git-archive copy of c288a59 (/scratch/cache/rv-preset-r1-copy) with the four script edits: `bash ci/code-docs-check.sh` rc 0 ("code-docs check: ok (245 code files, 418 docs files, 28 listed as code)"); `scripts/plan-preset-gate.sh static` unset rc 2 with the usage line; `python3 -I scripts/plan-preset-check.py` unset rc 2; `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh static` rc 0, "RESULT: 0 failure(s)", 0 FAIL lines.

### I-2 [pre-existing] S5's new test `s5p_too_many_seeds` asserts gate item 10's old text; G2 changes it; no CHANGE line
- Where: PLAN:265-303 (Tests that change), PLAN:113-124 (G2), PLAN:50 (STOP "A test other than those named in the CHANGE lines fails at a GREEN").
- Fact: `git show origin/build/w14s2-s5:crates/refugium-view/tests/create_menu.rs` has `fn s5p_too_many_seeds` (absent at c288a59), which asserts `"This card needs 17 seeds, and one card tells at most 16 seeds apart by letter: remove a person at step 2."`. G2 (A12) changes item 10 to "remove people who hold a key at step 2 until it needs 16 or fewer." So at GREEN G2 on the S5-landed main this test fails, and the plan's STOP rule halts the build on a case the plan could have listed (the plan names S5's create_menu.rs changes at PLAN:29-31 but no S5 test). I grepped the S5 branch's create_menu.rs and create_menu_behaviour.rs for every other old PM-13 text ("455 days after the current", "Add everyone who will hold a key", "remove a person at step 2", "1 days", "1 blocks", classic on a lock-less refuge): only this test is new and hit.
- The checker cannot carry the line before S5 lands (§2 fails "CHANGE test is no fn" on this tree), so the line belongs to G0.
- Fix text: append to G0 (after PLAN:102 "Re-run the spec gate. No rows."): "(3) Add the line `CHANGE+ view create_menu s5p_too_many_seeds G2` under the CHANGE+ lines: S5's test asserts gate item 10's old text, which A12 changes (it exists only once S5 has landed, so the plan cannot carry the line earlier). Then run `grep -n -e 'remove a person at step 2' -e '455 days after the current' -e 'Add everyone who will hold a key' crates/refugium-view/tests/create_menu.rs crates/mr-gui/tests/create_menu_behaviour.rs`: every function it hits must be a CHANGE or CHANGE+ name (or a helper on a VIA line); any other is a STOP."
- Run: on a copy of c288a59 with S5's two test files (`origin/build/w14s2-s5` 7ddea61) and the line added, `FOLLOWUPS=design/FOLLOWUPS.md python3 -I scripts/plan-preset-check.py` rc 0 "RESULT: 0 failure(s)"; the grep hits exactly gate_limit_legs, s4p_page_intros_and_statuses, s4_secondary_date_mint_refusal, s5p_too_many_seeds (all then CHANGE/CHANGE+/VIA).

### I-3 [fold c288a59, Opus] Ten DISP lines park to "Preset plan r1 fold" (this round) and nothing makes the fold convert them; at c288a59 they are open product points the build meets
- Where: PLAN:387-388, 389-390, 398-399, 402-405, 407 (DISP lines `s4-picker-reason-lines`, `s4-close-wd-m1`, `s4-close-wd-m2`, `preset-spec-r1-m1-creator-item4-advice`, `preset-spec-r1-m2-item6-one-set-text`, `preset-spec-r1-n1-pm01-kit-count-cite`, `preset-spec-r2-m1-s4-type-change-unreachable`, `preset-spec-r2-n1-last-lock-wording`, `preset-spec-r3-m1-pm3-notice-seat-set`, `preset-spec-r3-m3-untick-executor-mr-text`); PLAN:377-378 ("A parked line keeps its status; its owning-phase text is changed in G8 to the owner named here").
- Failure: (a) followed literally, G8 writes "Owning phase: Preset plan r1 fold" into ten FOLLOWUPS entries, an owner that has already run: ten orphans, and the checker passes (`park` accepts any owner). (b) Until the fold rules them, r1-m1 (item 4's advice), r1-m2 (item 6's one-set text on Co-signer+Executor rows), r3-m1 (item 9 notice placement, which the architect's new two-row leg in `pm_gate_items` also places "under its Heir set") and r3-m3 (a step 2 gate item or a lead) are texts and placements in G4's rows that the build must choose; Q-3 (picker lines, already owed) is one of the ten. The brief names only Q-3 as owed; the other nine are equally owed to this fold.
- Fix text: (1) the r1 fold's one architect pass rules each of the ten lines' text (Q-4 already names it the owner) and the fold rewrites each as `DISP <name> apply <group> <what>` with its row or leg in that group. (2) Add to `scripts/plan-preset-check.py` §5, just before `if not fails:` / `ok("FOLLOWUPS: ...`:
  `for n, (k, w) in disp.items():` / `    if k == "park" and w.startswith("Preset plan r1 fold"):` / `        fail("DISP %s is parked to the plan's own r1 fold: the fold writes it as apply <group>" % n)`
  so the static gate is red until every line is written. Run on the c288a59 copy with the FOLLOWUPS fix: `FOLLOWUPS=design/FOLLOWUPS.md python3 -I scripts/plan-preset-check.py` gives exactly these ten FAIL lines and "RESULT: 10 failure(s)", rc 1 (expected until the fold; 0 after).

### I-4 [pre-existing] G3 does not say what step 2's gate, the request and the seat pills read for a multi-set row before G4/G5, so G4/G5 RED rows may pass at RED; `pm_row_title_lists` passes at G5 RED under any natural G3
- Where: PLAN:135-136 ("`inputs` and `mint_summary` compile against the new API (their values change in G5)"), PLAN:226-228 (RED reason default "panics `not implemented` at the stub of the group's first new item"), PLAN:247-248, 260.
- Facts: G4 and G5 add no new item to "Names" (all of `roles`, `kit_letters(id, role)`, `RowNotices.sets` … are G3's), so their rows have no stub and fail only if G3's interim code is "old". G3 must port `step2_gate` item 9, `inputs` and the seat pills off the deleted single-set `kit_letters(id)` and chooses which set(s) to read. If G3 reads the union for item 9 (the spec answer), `pm_heir_union` passes at G4's RED; if `inputs` emits one value per ticked role, `pm_request_values` passes at G5's RED. Seat pills must already see every set at G3 (G3's own `pm_untick_role_clears_its_set` needs the Heir seat to choose G from Bob's Heir set), and a letter is in at most one set per row (PT-2), so "M · Bob", "G · Bob" with no role suffix is what G3 already shows: `pm_row_title_lists` passes at G5 RED and `plan-preset-gate.sh red G5` prints "FAIL RED G5: expected '3 tests run: 0 passed, 3 failed'" → STOP.
- Fix text: (1) move `pm_row_title_lists` to G3: index row `| \`pm_row_title_lists\` | view | create_round | G3 | red |`, append ` pm_row_title_lists` to `FILTER G3 ...`, and `FILTER G5 view create_round pm_request_values pm_item4_role_count`; in G5's text (PLAN:154, 158-159) drop "`pm_row_title_lists`" and "the row-title lists name each row once with no role", and in G3's GREEN (PLAN:135) add "the row-title lists name each row once with no role". (2) PLAN:135-136 becomes: "`step2_gate`, `inputs` and `mint_summary` compile against the new API as a port of today's single-role code: item 9 reads the row's Heir set only, and `inputs` sends one `role` value per row, for its first ticked role with that role's set (the multi-role values are G4's and G5's, whose RED rows fail on this port)."
- Run: on a copy with (1) applied, `FOLLOWUPS=design/FOLLOWUPS.md python3 -I scripts/plan-preset-check.py` prints "ok   FILTER and KILL lines cover the 19 rows" and no new FAIL (the only FAILs are I-3's ten).

### I-5 [pre-existing] `preset-spec-r1-m3-k2-nocard-kit-title` is parked to "S6 build", which excludes the Preset entry; the defect ships with this build's G6
- Where: PLAN:400 `DISP preset-spec-r1-m3-k2-nocard-kit-title park S6 build (the kit step owns NO_CARD_LINE)`.
- Facts: PLAN_w14s2_s6.md (origin/plan/w14s2-s6 9ae30a7, L45-46) "**Not touched:** ... the Preset entry's code and texts (S6-13 STOP-1; presets are frozen, W71)"; S6 adds `NO_CARD_LINE_EXECUTOR_KIT` for Build my own only (S6 spec S6-E7 "on Build my own"). This build's G6 gives a Preset Executor row two kit titles ("Carol's kit (Heir)", "Carol's kit (Executor)"), after which the Preset no-card line `texts.rs:618-619` "The card and this heir's key plates are in <the Executor row's title>'s kit." names a title no card has: it tells the heir's holder where the card is by a kit name that does not exist. The parked owner refuses the work by its own plan, and G6 (which needs S6 merged) runs after S6, so the line is orphaned.
- Fix text: PLAN:400 becomes `DISP preset-spec-r1-m3-k2-nocard-kit-title park Preset plan r1 fold (S6 does not touch the Preset entry; its architect pass rules whether the Preset no-card line takes S6's NO_CARD_LINE_EXECUTOR_KIT when the Executor row has two or more kits; G6 carries it)` (I-3's check then holds it to the fold).

### I-6 [pre-existing] S6 lands two FOLLOWUPS entries owned by this phase with status `deferred`; the plan disposes of one in prose and not the other, and the checker skips status `deferred`
- Where: PLAN:411, 429; `scripts/plan-preset-check.py:254` (statuses `deferred-minor`, `owed-to-build`, `open` only).
- Facts (origin/plan/w14s2-s6 FOLLOWUPS): `s6-preset-kit-save` "Status: deferred / Owning phase: Preset multi-role phase / Owed: ... That phase's spec decides whether its step 5 takes them" (per-kit save and the closing line; K5's reason: "an heir handed the whole file holds every kit's notes ... more so once a preset person can hold two kits"). The closed Preset spec never names it (`grep -c s6-preset-kit-save design/SPEC_preset_multi_role.md` = 0). `s6-emergency-key-own-kit` "Status: deferred / Owning phase: Preset multi-role phase (its walk Q1 decides creator second role)"; the plan says only "not this plan's", so its owner stays a closed phase.
- Failure: G6 merges S6 (or the build starts on it); the product question "does Preset step 5 take per-kit save?" is this phase's and is undecided, and neither entry gets a live owner. The checker cannot see either.
- Fix text: (1) checker line 254: `st in ("deferred-minor", "deferred", "owed-to-build", "open")`. (2) After PLAN:411 add: "`s6-preset-kit-save` and `s6-emergency-key-own-kit` land with S6 (status deferred, owner this phase). The Preset plan r1 fold's architect pass rules each (build it in G6, or name the phase that owns it); the commit that brings S6 in (G0 when S6 is on main at start, else the merge before G6's RED) adds their two DISP lines as ruled." Run: with (1) on the copy, the checker over the current FOLLOWUPS gives no new FAIL; over origin/plan/w14s2-s6's FOLLOWUPS it prints "FAIL deferred-minor with no disposition: s6-emergency-key-own-kit" and "... s6-preset-kit-save" (without (1) it prints neither).

### I-7 [fold c288a59, Opus; architect S6-timing transcription] The G6-last merge step names no proof and no cite re-point; S6 moves SPEC_ui lines the Preset spec cites
- Where: PLAN:87-90 ("merge main (with S6) into the build branch before G6's RED commit"), PLAN:94-97 (re-pointing is G0's, "the first commit").
- Facts: S6's G2 GREEN inserts `NO_CARD_LINE_EXECUTOR_KIT`'s bullet "directly under the existing no-card bullet" in SPEC_ui §8.3 (PLAN_w14s2_s6.md L335; that bullet is at SPEC_ui:5067 today), above the Preset spec's cites at SPEC_ui:5141 and :5142, and it re-points only the S4 and S5 specs' cites. So after the merge `scripts/preset-spec-gate.sh` fails, and `plan-preset-gate.sh green` (part_static) is red with no step saying to re-point; S6 also edits `create/mod.rs`, `create_round.rs` and `create.slint`, all of which G3-G7 rewrote, and nothing proves the merge before G6's RED is stacked on it.
- Fix text: PLAN:89-90 "When G6 runs last, merge main (with S6) into the build branch before G6's RED commit" becomes "When G6 runs last, merge main (with S6) into the build branch as its own commit before G6's RED: resolve conflicts keeping both sides (S6's kit step, this build's rows), re-point the Preset spec's cites as G0 (1) does until `scripts/preset-spec-gate.sh` and its `--self-test` pass, add the DISP lines of I-6, then run `nix develop .# -c env FOLLOWUPS=design/FOLLOWUPS.md scripts/plan-preset-gate.sh green-group G7` and `cargo nextest run --locked --workspace --all-targets -j 8` (in the devShell); any failure other than a G6 CHANGE or CHANGE+ test is a STOP."


### Owed (settled, not counted): `s4-picker-reason-lines` (architect Q-3) — exact fix text, run

The plan's line 387 parks it to this fold. The fold should replace the park with the following eight edits. The gate format allows one FILTER line per group, so the mr-gui draw is gated by the CHANGE of `s4_editor_on_screen`, not by a new G7 row. (A second G7 FILTER line in `create_menu_behaviour` would be ignored: `run_group` reads the first match only.)

1. **S4 erratum, design/SPEC_w14s2_s4_create.md L290-291.** Keep the line count; the Preset spec cites S4 lines past 290, and a third line breaks 13 of them. I ran it: `preset-spec-gate.sh` gave 14 FAILs with a 3-line form and 0 with this one. Old two lines:
   `the people ticked, and a disabled pill shows its reason under the pills, spoken as its` / `description.`
   New two lines:
   `the people ticked, and the disabled pills' reasons stand under the pills, one line per distinct reason, in pill order: "<the names of the pills it disables, joined by ', ' with ' and ' before the last>: <reason>".` / `Each pill's spoken description stays its reason alone.`
   At L295, old `"For one heir: tick one person."` becomes new `"Tick one person, an heir." (PROVISIONAL)`.
2. **Preset spec PM-13.** After the A14 bullet, add:
   ```
     - A15 (`s4-picker-reason-lines`, architect walk-2of3 Q3 and Q4): the disabled type pills' reasons
       stand under the pills one line per distinct reason, in pill order, each led by the names of the
       pills it disables (erratum (at design/SPEC_w14s2_s4_create.md:290 "one line per distinct")); a pill's spoken description
       stays its reason alone; the heir pills' none-or-several reason reads "Tick one person, an heir."
       (PROVISIONAL, §PM-11). The model gives the lines as `CreateModel::picker_reason_lines() -> Vec<String>`.
   ```
3. **Preset spec PM-10 "Existing tests that change".** After the `gate_limit_legs` row, add:
   `| refugium-view create_menu::s4_picker_type_gating | §PM-13 A15: the heir pills' none-or-several reason reads "Tick one person, an heir." |`
   `| mr-gui create_menu_behaviour::s4_editor_on_screen | §PM-13 A15: the reason line under the pills reads "Decaying multisig: Tick at least two people." |`
4. **Preset spec PM-10 "New tests".** After the `create_menu pm_s4_classic_needs_lock` row, add:
   `| create_menu pm_s4_picker_reason_lines | §PM-13 A15: with one heir ticked `picker_reason_lines()` is exactly ["Decaying multisig: Tick at least two people.", "Emergency key: For you alone: tick only Alice."]; with none ticked it is exactly ["Primary heir and Secondary heir: Tick one person, an heir.", "Multisig: Tick at least one person.", "Decaying multisig: Tick at least two people.", "Emergency key: For you alone: tick only Alice."]; `picker_pill_reason(PrimaryHeir)` stays "Tick one person, an heir." |`
   Before the fold, check the none-ticked list against the code's per-pill reasons; the one-heir list is the FOLLOWUPS row verbatim.
5. **The plan.**
   - Row index: after `pm_s4_classic_needs_lock`, add `` | `pm_s4_picker_reason_lines` | view | create_menu | G2 | red | ``.
   - Filters: `FILTER G2 view create_menu pm_s4_classic_needs_lock pm_s4_picker_reason_lines`.
   - CHANGE lines: add `CHANGE view create_menu s4_picker_type_gating G2` and `CHANGE gui create_menu_behaviour s4_editor_on_screen G7`.
   - The DISP line becomes `DISP s4-picker-reason-lines apply G2 reason lines (§PM-13 A15); G7 draws them`.
   - G2 prose: add "`CreateModel::picker_reason_lines()` groups the disabled pills by equal `picker_pill_reason` text, in `PathKind::ALL` order, each line `<labels joined>: <reason>`; mod.rs:1247's text becomes "Tick one person, an heir."".
   - G7 prose: add "CrPicker gains `reason-lines: [string]`, filled from `picker_reason_lines()` in create_round.rs `picker()`. create.slint's `for k in root.picker.kinds: VerticalLayout { if !k.enabled: Muted { text: k.reason; } }` (L1386-1388) becomes `for line in root.picker.reason-lines: Muted { text: line; }`. `CrPickKind.reason` stays for the accessible description. `s4_editor_on_screen`'s `top(&app, "Tick at least two people.")` becomes `top(&app, "Decaying multisig: Tick at least two people.")`."
6. **Coverage tsv.** Add +3 to both line fields of every row whose start is ≥ 520 (the three table rows land above PM-13), then append one row:
   `643<TAB>647<TAB>  - A15 (`s4-picker-reason-lines`, archit<TAB>pm_s4_picker_reason_lines,existing:s4_picker_type_gating`
   The renumber command, run: `awk -F'\t' 'BEGIN{OFS="\t"} $1>=520{$1+=3;$2+=3} {print}' cov.bak > design/PLAN_preset_multi_role-coverage.tsv`
7. **scripts/plan-preset-gate.sh, both loops (L106, L141).** Make it `for k in view:create_round view:create_menu gui:create_round_behaviour gui:create_menu_behaviour; do`. Without this, `s4_editor_on_screen` is never listed or run.
8. **FOLLOWUPS.** At G8, close `s4-picker-reason-lines` with "closed by G2/G7 (§PM-13 A15)".

Run on the scratch copy (c288a59, plus I-2, I-3, I-4 and I-6, plus these edits):
- `python3 -I scripts/plan-preset-check.py` printed:
  - `ok index: 20 rows, 15 spec rows`
  - `ok CHANGE lines equal PM-10's existing table (19) plus 19 CHANGE+`
  - `ok FILTER and KILL lines cover the 20 rows`
  - `ok coverage: 77 units, every one mapped`
  - The only FAILs left are I-3's nine (it was ten; this item is no longer parked).
- `scripts/preset-spec-gate.sh` printed `cites 68, walk texts 4, tests 19, mr rows 12, texts 6, failures 0`, rc 0.
- `bash -n scripts/plan-preset-gate.sh` passed.
- Not run: build mode's `listed` count for `gui create_menu_behaviour`. It needs nix on a git-tracked tree, and the copy is untracked.

## Minors (one line each)

- M-1 [pre-existing] G1 says SUMMARY_KITS's WALK2_SPEC table entry is lost with the old item 4 text, and G5 deletes the same entry again. Name one group (G1) and drop the other sentence.
- M-2 [pre-existing] `create_texts_are_the_specs` has CHANGE group G1, but G5's prose edits it again (item 4's AT-ITEM4 row). Either add a CHANGE+ second-group note or move the edit into G1.
- M-3 [fold c288a59] `green-group <G>` runs the CHANGE lines whose group number is at most G's, not the groups already built. Under G6-last, G7's and G8's green-group therefore run G6's `create_disclosures_state` and `step5_kit_cards_executor` in their old form. That is sound only if G3 to G5 break neither test, and the plan does not state it. Add one sentence saying so, or filter on built groups.
- M-4 [pre-existing] DISP `preset-architect-walk-cites` reads "park none … close at Preset close". It is this plan's own close: write it as `apply G8`.
- M-5 [pre-existing] The "apply" DISP lines do not say what status text G8 writes into each FOLLOWUPS entry (closed by which commit). Name the text once in G8, e.g. "Status: closed (GREEN <G> <sha>)".

## Nits (one line each)

- N-1 Protocol step 1, "Worktree off `/tmp`", reads as "a worktree based on /tmp". Write "a worktree under /scratch/cache (never /tmp)".
- N-2 plan-preset-check.py: the trailing `ok(...) if not fails else None` expression form is cosmetic. Use a plain `if`.

## Build-mode note (not a finding)

- `red G1` as printed, on the unbuilt copy, FAILs correctly: nextest says "0 tests run … error: no tests to run", and the gate prints `FAIL RED G1: expected '1 test run: 0 passed, 1 failed'`, rc 1.
- `green-group G7` was started on the unbuilt copy to time the mr-gui compile. Its result is recorded below if it finished before this report closed.
- green-group G7: stopped by this reviewer while mr-gui was still compiling, after more than 10 minutes. On an unbuilt tree its result says nothing (no row exists). Not a finding.

No finding comes from a previous fix commit except where marked [fold c288a59]: I-3, I-7 and M-3. The fold was authored by the plan author (model unknown), on the architect rulings (Opus). The other findings are pre-existing.

0 / 7 / 5 / 2
