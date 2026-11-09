# Whole-diff review rw#88 W14S2 S6, slice 2 (Sonnet 5.5, medium): tests-can-fail and survivor grading

**⚠ 0 Critical, 1 Important (the advisory survivor is a real, spec-required gap; below)**

Scratch clone of 470f5ab at /scratch/cache/whole-diff-s6/s2/src, own CARGO_TARGET_DIR; nothing in the target edited.

## Important

**I1. create_round.rs:463 `||`->`&&` survives and is killable (not equivalent).**
The guard `kit_save_text(card).is_none() || !kit_save_gate().enabled` in `on_open_kit_save` is the only thing
that stops the callback opening the dialog while a consent waits (spec S6-6: "disabled with the whole-file
reason ... ignores clicks"; S6-11 row s6_kit_page_on_screen (e)). The test's leg (e) only presses the buttons
through `invoke_accessible_default_action()`, which does not reach the callback on a disabled button, so
it passes with the guard broken (planted, run: `s6_kit_page_on_screen` PASS under `&&`). The model-level
`save_kit` also refuses (Waits), so a dialog could open but a Save would write nothing; still, an open
dialog while the gate waits is the unmet "ignores clicks" guarantee. Only the gate half is killable: with a
missing card and an enabled gate, `&&` falls through to `kit_save_dialog_path`, which is None, so the
`is_none()` half is equivalent.
Fix: in crates/mr-gui/tests/create_menu_behaviour.rs, `s6_kit_page_on_screen`, after
`assert_eq!(sc.made_jobs().len(), jobs);` and before `remove_dir_all`, add:
```rust
    // The callback itself refuses while a consent waits (the screen's disabled button may not reach it).
    for card in 0..cards.len() as i32 {
        b.invoke_open_kit_save(card);
    }
    settle(&app);
    assert!(
        !b.get_save_open(),
        "open-kit-save opened the dialog while a consent waits"
    );
```
RED row, run as printed (`cargo nextest run --locked -p mr-gui --test create_menu_behaviour s6_kit_page`, PATH with
$HOME/.cargo/bin first), with line 463 `||` changed to `&&`: `FAIL ... s6_kit_page_on_screen`, panic message
"open-kit-save opened the dialog while a consent waits", `1 test run: 0 passed, 1 failed`. With the `||`
restored: `PASS ... 1 passed`. Logs: /scratch/cache/whole-diff-s6/s2/{red,green,mut1}.log.

## Tests-can-fail (plants run, each reverted)
refugium-view `--test create_menu`, one plant at a time in create/mod.rs (all FAIL, none passed):
- kit_saved key without role (both insert and lookup): s6_kit_save_writes_notes
- kit notes text without `\n`: s6_kit_save_writes_notes
- dialog name ignores `multi`: s6_kit_save_writes_notes
- kit_saved not kept across a same-card Mint: s6_kit_save_writes_notes
- save_label without the BuildMyOwn test: s6_whole_save_saved_state
- kit_save_gate always on: s6_kit_save_writes_notes
- replace test inverted (`!replace`->`replace`): s6_kit_save_writes_notes
- per-kit save also sets `saved` (spec: it does not save the card): s6_kit_save_writes_notes
Log summary: /scratch/cache/whole-diff-s6/s2/muts.out. I did not re-plant the five hardening mutants (harden report
logs them) nor the sealing/title/closing rows beyond the above.

## check-unwrap-deny plant-target test
`bash scripts/check-unwrap-deny-plant-target-test.sh` prints `plant-target-test: passed`, rc 0. Planting the
fault (dropping `CARGO_TARGET_DIR="$plant_target"` from the plant clippy call) makes it exit 1 with
"3 planted call(s) not in <shared>/unwrap-plant-target". It can fail. The "3 planted calls" literal matches the
three `plant` lines (170-172). The CI step runs it in the deny job (ci.yml, in the diff).

## Minors / Nits
- M1. The test's leg (e) comment/spec row (e) says "ignores clicks" but its accessible-action clicks never exercise the Rust guard; the I1 leg fixes that.
- N1. `s6_kit_page_on_screen` uses `cards.len() as i32`; harmless cast.

C / I / M / N: 0 / 1 / 1 / 1
