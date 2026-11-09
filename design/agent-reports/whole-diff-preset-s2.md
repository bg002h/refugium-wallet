**⚠ 3 Important: tests that cannot fail (I-1, I-2, I-3); fixes with RED rows below.**
# Whole-diff review rw#87 Preset, slice 2 (tests-can-fail), Sonnet medium
Target head 5d76114. Scratch: /scratch/cache/whole-diff-preset/s2/ (git archive copy, own CARGO_TARGET_DIR). Baseline create_round+create_menu 217/217 pass.
Method: python plant tool (tools/plant.py) replaces one source string in the scratch copy, runs the whole test binary, lists FAILs, restores.

## Coverage TSV
All 38 distinct test names in design/PLAN_preset_multi_role-coverage.tsv column 4 resolve to exactly one `fn` in crates (checked by grep). 78 lines, all 4 columns.

## Plants caught (fault -> failing tests include the named one)
owner-heir-tr dropped from role_disabled (pm_cosigner_disabled_on_owner_heir); untick keeps set (pm_untick_role_clears_its_set); untick skips letter_loss; letter-in-other-set ignores Heir; set_label threshold 2->3; creator token removed; letter disabled check skipped on toggle; heir union Heir-only; heir text applies to Creator rows; ticked>=2 -> >=3 in letter and seeds items; later_creators skip 2; row title number fixed 1; role_disabled check removed from tick; item 4 count from rows not roles; helper role value; heir_card for cosigner rows; kit title multi flag; kit notes key without role. All caught by their named test.

## Findings

### I-1 `pm_preset_change_unticks_cosigner` cannot fail if step1_changed stops calling letter_loss (stale seat letter)
crates/refugium-view/src/create/mod.rs:880-886 (`step1_changed`): deleting `self.letter_loss();` after the Co-signer untick loop (plant F19) leaves the whole create_round binary green (122 tests). Effect of the fault: after `choose_preset("owner-heir")` in the Example, seat 1 still holds 'M' though no kit holds M now, so the seat-map/mint would use a seed no kit carries and no gate item fires. The test (create_round.rs:5774-) checks roles, letters, gate and keys but never a seat letter.
Fix text: in `pm_preset_change_unticks_cosigner`, after `assert!(m.kit_letters(bob, Role::Cosigner).is_empty());` add
```
    // No seat keeps a letter that no kit holds now.
    assert_eq!(m.seat_letter(1), None);
```
RED row run as printed in a scratch copy: with the line added and the fault planted, `cargo nextest run --locked -p refugium-view --test create_round` -> `FAIL pm_preset_change_unticks_cosigner ... assertion left == right failed  left: Some('M') right: None` (create_round.rs:5787). Without the fault: `PASS ... pm_preset_change_unticks_cosigner`.

### I-2 `pm_letter_one_set_per_row` cannot fail if the hint loop loses the range ends (A or P)
crates/refugium-view/src/create/mod.rs:2694 (`row_notices`, `for l in 'A'..='P'`): plants `'A'..='O'` and `'B'..='P'` both leave create_round green; the test ticks only C, M, G. A missing hint for A or P under the other set is the PT-2 text the spec requires per letter.
Fix text: in `pm_letter_one_set_per_row` replace `m.toggle_kit_letter(bob, Role::Cosigner, 'C');` with
```
    for l in ['A', 'C', 'P'] {
        m.toggle_kit_letter(bob, Role::Cosigner, l);
    }
```
and make the expected Heir `hints` list the four lines for A, C, M, P in that order (same sentence as the existing C and M lines).
RED rows run as printed (scratch): plant `'A'..='O'` -> `FAIL pm_letter_one_set_per_row`; plant `'B'..='P'` -> `FAIL pm_letter_one_set_per_row`; unplanted -> PASS.

### Equivalent (not findings)
- create/mod.rs:2194 `r.id != except` in lowest_free_number: the ticking row does not hold the role yet, so the guard is redundant.
- create/mod.rs:883 `numbers[Cosigner] = 0`: `has()` reads ticks only, tick_row_role re-assigns the number; the stale number is never read. (Minor M-1: dead write; fine to keep.)

### I-3 Gate item 8 letter order, item 9 "first set" rule, and the in-set notice order can all be broken with every test green
Three plants in crates/refugium-view/src/create/mod.rs, each leaves the whole create_round binary green (and create_menu not involved):
- G5 delete `out.sort_by_key(|(l, _, _)| *l);` in `unused_letter_texts` (mod.rs:~2573): spec PM-3 item 8 says "the first letter ticked in a set that fills no seat, by row, then letter"; with the sort gone a Co-signer P beats a Heir C in the same row.
- G2 swap `let under = [Role::Cosigner, Role::Heir]` (mod.rs:2520) to Heir-first: spec PM-3 Notices says item 9 stands "under the row's first set, in the order Co-signer, Heir, that holds a seed of a seat it names"; pm_heir_union only has the refused seats in the Co-signer set, so the swap is invisible.
- G14 put the heir notice before the letter notices in `row_notices` (mod.rs:2701-2709): spec says "Under one set they stand in the order seeds, letter, heir"; no test has a letter and an heir notice under one set.
Fix text: append this test to crates/refugium-view/tests/create_round.rs (it uses the existing `pm_model` helper):
```rust
#[test]
fn pm_s2_review_ordering() {
    use Role::{Cosigner, Creator, Heir};
    // Item 8 runs by letter across a row's sets: Heir C before Co-signer P.
    let (m, _) = pm_model(
        "2of3-heir",
        &[
            ("Alice", &[(Creator, "B")]),
            ("Bob", &[(Cosigner, "P"), (Heir, "CG")]),
            ("Carol", &[(Cosigner, "MF")]),
        ],
        &[Some('B'), Some('M'), Some('F'), Some('G')],
    );
    assert_eq!(
        m.step2_gate().reason.as_deref(),
        Some("Seed C in Bob's kit (Heir) fills no seat: choose it for a seat, or untick it.")
    );
    // Item 9 stands under the first set, Co-signer before Heir, that holds a
    // refused seat, even when the Heir set holds one too.
    let (m, ids) = pm_model(
        "3of5-2heirs",
        &[
            ("Alice", &[(Creator, "B")]),
            ("Bob", &[(Cosigner, "MFP"), (Heir, "GN")]),
            ("Carol", &[(Cosigner, "O")]),
            ("Dan", &[(Heir, "H")]),
        ],
        &[
            Some('B'),
            Some('M'),
            Some('F'),
            Some('N'),
            Some('O'),
            Some('G'),
            Some('H'),
        ],
    );
    assert!(!m.step2_gate().enabled);
    let n = m.row_notices(ids[1]);
    assert_eq!(n.sets[0].role, Cosigner);
    // Under one set: seeds, letter, heir.
    assert_eq!(n.sets[0].notices.len(), 2);
    assert!(n.sets[0].notices[0].starts_with("Seed P in Bob's kit (Co-signer) fills no seat"));
    assert!(n.sets[0].notices[1].starts_with("An heir cannot keep seeds that spend at any time"));
    assert!(n.sets[1].notices.is_empty());
}
```
RED rows run as printed (scratch, `cargo nextest run --locked -p refugium-view --test create_round`): unplanted -> `PASS pm_s2_review_ordering`; plant G5 -> `FAIL pm_s2_review_ordering`; plant G2 -> `FAIL pm_s2_review_ordering`; plant G14 -> `FAIL pm_s2_review_ordering` (the other 121 tests unchanged green in each). Plants are the exact replacements named above.
(Name the test per plan conventions and add a coverage TSV row mapping spec lines 183-187 and 199-203 to it; the plan-preset-gate row index requires every `pm_` test be in the index.)

### Further plants caught (view create_menu and mr-gui)
create_menu: NB hint threshold `<4_800` moved to `<=` and to `<4_799` (s4_editor_field_refusals); item 10 emergency suffix `n == 17` dropped or widened (s4_refuges_gate_order). Also caught: G1 holders joiner, G3 heir seat-by-set, G6 notice set, G7 seeds notice, G9 executor pills include self, G10 heir card reset on untick, G11 tick clears keys.
mr-gui (4 binaries, 132 tests baseline green): role box enabled flag, letter enabled flag, Helper set filter, executor pill list, toggle_kit_notes callback, picker reason_lines, role box ticked state, set label, notes_open, toggle_row_letter role, tick_row_role value: each failed one or more named tests (pm_step2_multi_role_on_screen, create_step2_rows_on_screen, s4_editor_on_screen, create_step5_disclosures_on_screen, s6_kit_page_on_screen).

### Minor
- M-1 crates/mr-gui/src/create_round.rs (sync `w.hints = keep(&o.hints, &w.hints)`) and `if o.role == w.role` : deleting/forcing either leaves all 132 gui tests green. Hints are non-focusable Muted text and `keep` cannot reuse another role's content, so likely behaviourally equivalent; not worth a test.
- M-2 crates/mr-gui/tests/create_round_behaviour.rs:3108 `if b.invoke_open_step(2) && sc.made_jobs().is_empty() { ...heir_m check }`: the disabled-M click check is skipped silently if the guard is false. The plant that enables the letter (S2) still failed through the earlier `described` check, so no gap today; make it an `assert!` of the guard.
- M-3 crates/refugium-view/src/create/mod.rs:883 dead write `numbers[Cosigner] = 0` and :2194 `r.id != except` (equivalent, see above).
- M-4 Source-text pin (create_round_behaviour.rs ~3150): the not-allowed cursor is checked by reading create.slint for a string; documented in the test as a backend limitation; a reformat of that line fails it falsely.

### Nit
- N-1 create_menu.rs A4 row expects "About less than 1 hour after Mint." (reads awkwardly; pre-existing phrase builder, wording is s1's lens).
- N-2 coverage TSV maps spec rows to tests by name only; the plan gate checks existence (all 38 names resolve, verified), not that a mapped test asserts the row's content. Content was checked by plants above for the pm_ rows.

### Not covered
RED rows were not re-run per group (settled: plan gate G0-G8 green; `plan-preset-gate.sh green` needs `nix develop`). w38_xvfb is name-checked only (per the gate header). Spec rows mapped to `existing:` tests were not individually planted except those in the plants above.

Scratch edits (tests only, in /scratch/cache/whole-diff-preset/s2/src): I-1, I-2, I-3 fixes applied there; create_round 123/123 pass with them.

Provenance: none of these came from a fix commit; the previous round (8a5e83d, tests-only hardening) killed its two survivors but left these gaps. Author model/effort of that commit not recorded in the repo.

⚠ Important findings present (I-1, I-2, I-3).
0 C / 3 I / 4 M / 2 N
