architect saveload-whole-diff-r1b: 2 answered; 0 prior rulings changed

# Architect: rw#86 whole-diff r1 fold STOP (F6 surviving plants; SL-E20 anchors)

Inputs read: briefs/architect-saveload-whole-diff-r1b.md, briefs/architect-standing.md, design/agent-reports/architect-saveload-whole-diff-r1.md (F6 L212-306, F9 L98/L160), design/agent-reports/fold-saveload-whole-diff-r1.md, /scratch/cache/wdr1/plants-draft.log. Copy: `git archive 0daf732` into /scratch/cache/wdr1b/ plus the fold's two uncommitted test files (save_file.rs byte-equal to /scratch/cache/wdr1/save_file.rs.keep, `diff` empty). Nothing in /scratch/cache/build-saveload-p1 was edited but this report.

## Q1. Seven surviving F6 plants: none is equivalent; one fixture addition kills all seven

**Answer.** Every one of the seven is a real fault and is killed by a single addition to `bmo_every_field` (text in the addendum). No change to `inputs`, `after_edits` or the row body.

**Why (cited lines, draft.rs and mod.rs at 0daf732).**
- 154/214/285/215 (`next_id` x3, `next_path`): not equivalent. The reader takes `max(stored, highest id + 1)` (draft.rs:420-436), so it recomputes the counter only when no id was removed from the top. After a remove of the highest id the stored counter is the larger one and is the only record of it; dropping it makes the next add reuse a removed id. No fixture removed a highest id, which is why they survived. The addition adds then removes a participant row (mod.rs:2124-2145), a person (mod.rs:1128-1136), and a Middle refuge holding one new path (mod.rs:1752-1763, which removes the refuge and its paths), each being the highest id of its kind. `after_edits` then adds one of each and compares the ids it got.
- 279 (`step`): not equivalent. The reader keeps a stored step from 1 to 6 and then calls `fall_back` (draft.rs:437-443, mod.rs:835-839). For Build my own, steps 1 and 2 are always open (mod.rs:2948-2950). All four fixtures were at step 1. The addition ends with `open_step(2)` (mod.rs:2967-2978), which `inputs` shows through `current_step()`.
- 202 (`classic`): not equivalent. `set_refuge_classic` refuses unless the refuge has a lock (a Decaying path, a wait or a not-before; mod.rs:1994-2015). bmo_full calls it on the vault before any path exists (save_file.rs:1463), so the call does nothing. The Everyday refuge in bmo_every_field holds the Decaying `dec`, so `set_refuge_classic(day, true)` takes, and `inputs` shows it through `refuge_classic`.
- 145 (person `numbers`): not equivalent. A person's number shows in the title only when the name is empty (menu/people.rs:140-155, `title`). It also feeds the token and role values (menu/derive.rs:231-238) and the next tick's lowest free number (people.rs:101-121). Every fixture person was named. The addition adds a nameless person who ticks Co-signer: Dan holds 1, so the title is "Co-signer 2". `inputs` already shows `person_title`.

**Measured in the copy** (row `slp1_draft_inputs_survive`; the fold's plant script retargeted to the copy, /scratch/cache/wdr1b/plants-r1b.py; logs /scratch/cache/wdr1b/plants-all2.log, plant-L<n>.out):
- Unmodified draft.rs with the addition: `Summary [   0.005s] 1 test run: 1 passed, 80 skipped` (green3.log). `cargo fmt -p refugium-view --check`: clean. `cargo clippy --locked -p refugium-view --tests -- -D warnings`: rc 0.
- All 40 F6 plants, one at a time: 40 of 40 `1 test run: 0 passed, 1 failed, 80 skipped`; 0 `1 passed`. draft.rs was restored afterwards (`diff` against `git show 0daf732:` is empty).
- The seven, each failing at the intended assertion, on `bmo_every_field`:
  - L154 people `next_id`: `kept keys or next ids differ after the load`, left `"person RowId(5)"` right `"person RowId(6)"`.
  - L214 plane `next_id`: same message, left `"refuge Some(RefugeId(2))"` right `"refuge Some(RefugeId(3))"`.
  - L285 top `next_id`: same message, left `"row RowId(1)"` right `"row RowId(2)"`.
  - L215 `next_path`: same message, left `"path Some(PathId(4))"` right `"path Some(PathId(5))"`.
  - L279 `step`: `an input read back changed`, left `(Advanced, BuildMyOwn, None, Classic, 1, false)` right `(…, Classic, 2, false)`.
  - L202 `classic`: `an input read back changed`, left `refuge (RefugeId(1), Some(Everyday), "Everyday", false)` right `(…, true)`.
  - L145 `numbers`: `an input read back changed`, left `Co-signer 0` right `Co-signer 2`.

**Changes.** Test-only: save_file.rs `bmo_every_field` gains the block below, after its "every setter took" assert and before `m`. Fold needed: yes (F6 addendum). The predecessor's claim "every field takes at least two values" was false only for these inputs, and the addition makes it true. Its F6 plant list and expected output stand.

**Minor (recorded, not folded).** bmo_full's `m.set_refuge_classic(vault, true)` (save_file.rs:1463) is a no-op (mod.rs:1995, the vault has no lock yet), although bmo_full's doc says "every input group set". The addendum covers classic, so leave bmo_full alone: 11 call sites use it and the byte-identical rows depend on it. File as a `saveload-` FOLLOWUPS minor: "bmo_full's vault classic call is made before the vault has a lock and does nothing".

## Q2. SL-E20 spec anchors: confirmed, "at the end of the paragraph"

**Answer.** Both edits go at the end of their paragraph, as new lines with no blank line in between:
- "Writing": directly after head L128 (`A save never writes bytes outside [32, 1,048,608) differently from the bytes it read.`), so before the blank L129.
- "The lock": directly after head L140 (`file (architect §7).`), so before the blank L141.

**Why.** At 0daf732, design/SPEC_gui_save_load_v0.md has "Writing" at L122-L128 and "The lock" at L134-L140 (printed with awk). L129 and L141 are the blank lines after them. My predecessor's own words are "at the end of the "Writing" paragraph" (r1 L98) and "at the end of "The lock"" (r1 L160), and its L57 ranges "head L122-129" and "L134-141" include the trailing blank. So the numbers are off by one, and the prose is what it meant. The erratum entry's base-rev cites (r1 L308: base 9565dc06 L129, L140-L141) are a different revision; I checked them against `git show 9565dc06:…` and they match the quoted text, so they stay unchanged. The fold's other head anchors also check out at 0daf732: SL-16 L587 is the last SL-16 table row, SL-18 item 2 is L612 and holds the three quoted phrases, and plan L806 is `ERRATA SL-E19 P5`. Fold needed: no new text, only the placement above.

## Fold list addendum

**F6a (replaces nothing; adds to F6).** In crates/refugium-view/tests/save_file.rs, inside `fn bmo_every_field`, insert after the `"every setter took"` `assert_eq!` and before the final `m`, exactly (already `cargo fmt` clean):
```rust
    // The inputs no other fixture moves off one value: a Classic refuge, a person titled by their
    // number, a removed highest id under each next id, and a step after 1 (architect r1b).
    m.set_refuge_classic(day, true);
    let nameless = m.add_person();
    m.tick_role(nameless, Role::Cosigner, true);
    let row = m.add_participant();
    m.remove_participant(row);
    let gone = m.add_person();
    m.remove_person(gone);
    let mid = m.add_refuge(Band::Middle).expect("the refuge is added");
    m.open_picker(mid);
    m.picker_tick(alice, true);
    m.picker_choose(PathKind::Multisig);
    let path = m.picker_add().expect("the path is added");
    m.remove_refuge(mid);
    assert!(m.open_step(2), "step 2 opens");
    assert_eq!(
        (
            m.refuge_classic(day),
            m.person_title(nameless),
            m.participants().contains(&row),
            m.people().contains(&gone),
            m.refuges().contains(&mid),
            m.refuges().into_iter().any(|r| m.paths(r).contains(&path)),
            m.current_step()
        ),
        (
            true,
            "Co-signer 2".to_owned(),
            false,
            false,
            false,
            false,
            2
        ),
        "classic, numbered title, the gaps and the step took"
    );
```
(The last line, `    m`, is the existing line. Also saved as /scratch/cache/wdr1b/addendum-block.rs, whose final `    m` line is that same existing line.) No new imports: `Role`, `Band` and `PathKind` are already in scope.

- 154/214/285/215 `next_id`/`next_path`: killed by the remove-highest lines (not equivalent: draft.rs:420-436 keeps the stored counter when it is above max+1).
- 279 `step`: killed by `assert!(m.open_step(2), …)` (not equivalent: draft.rs:437-443).
- 202 `classic`: killed by `m.set_refuge_classic(day, true)` (not equivalent).
- 145 person `numbers`: killed by the nameless Co-signer (not equivalent).

**GREEN** (unplanted draft.rs): `cargo nextest run --locked --no-fail-fast -p refugium-view --test save_file -E 'test(=slp1_draft_inputs_survive)'`. Expected: `1 test run: 1 passed, 80 skipped`. If the new `"classic, numbered title, the gaps and the step took"` assert or `"step 2 opens"` fails on GREEN, STOP.

**RED**: the same command under each of the 40 F6 plants, one at a time (/scratch/cache/wdr1b/plants-r1b.py does this; it is the fold's plants.py with only its chdir and CARGO_TARGET_DIR changed, so retarget it to the worktree before use). Expected for each: `1 test run: 0 passed, 1 failed, 80 skipped`. The seven fail with the messages and left/right values in Q1. Any `1 passed` is a STOP.

**F9 placement**: the SL-E20 "Writing" line goes directly after head L128 and "The lock" line directly after head L140, both inside the paragraph (Q2).

Counts: 2 questions answered; 7 plants ruled (0 equivalent, 7 killed by one fixture addition, measured 40/40 F6 plants failing and unplanted passing); 0 prior rulings changed; 0 Critical, 0 Important, 1 Minor (bmo_full vault classic no-op, file as FOLLOWUPS).
