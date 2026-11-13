# Fold of the whole-diff review into rw#109 (tests only)

Base head fddf026628788a4de6bcd9d344ecc797fb56553c. Changed: `crates/mr-gui/tests/create_menu_behaviour.rs`, `design/FOLLOWUPS.md`, this report.

## Items
- I-1: row `unit_switch_empties_typed_decay_wait` appended (reviewer's setup and assertion). After the Days pill the wait is empty, so the row types "12" again (a Decaying path needs a wait to leave step 3), fills a key per seat (`m.seat_count()`, `menu_records::record`, as `s6_minted` does), ticks the sibling, presses Mint and holds it, goes back to step 3 and asserts the "Wait before fewer keys are needed" field `accessible_enabled() == Some(false)`. One row did both; no second row `stop_8_bmo_decay_wait_field_during_mint`.
- I-2: row `stop_8_bmo_sweep` appended, setup of `stop_8_bmo_editor_field_during_mint`, the review's tail as printed (the unused `input` closure of the copied setup dropped, rustfmt layout). Existing row untouched.
- N-1: doc comment above `stop_8_bmo_editor_field_during_mint` reworded ("once carried no enabled binding (before the fix that added it)", past tense).
- N-2: `path.rs:364-372` replaced by `set_unit`.
- M-1: `design/FOLLOWUPS.md` entry `xr-create-fields-wd-m1`, deferred-minor, in the form of the last entries.
Doc comments added on the two new rows.

## Can fail (scratch worktree /scratch/cache/wt-rw-fold-scratch, own target; plants never on the branch)
- kind 3 `changed model-text` line deleted: `FAIL unit_switch_empties_typed_decay_wait`, `assertion left == right failed: DecayWait field vs model after the Days pill`.
- kind 3 `enabled:` line deleted: same row `FAIL`, `STOP 8: the DecayWait field was editable while the Mint ran`.
- every `inputs-enabled` conjunct removed from `MenuPicker` to before `MenuPlane` (MenuPicker, MenuRefuge, MenuBand): `FAIL stop_8_bmo_sweep`, `enabled during the Mint: step 3 ["IceButton:Done", "IceButton:Add a spending path", ..., "QuietButton:Remove Everyday", "TextInput:Refuge name"], step 2 []`.
Logs: /scratch/cache/rwfold-logs/pA.log, pB.log, pC.log.

## 20 runs on the head
`--stress-count 20` over both rows: `20/20 stress run iterations: 20 passed`.

## Gate (final head, before this report commit)
- `nix develop .# -c cargo nextest run --locked -p mr-gui --features sitting -j 6 --no-fail-fast`: `341 tests run: 341 passed (1 slow), 15 skipped`.
- `cargo fmt --check`: clean.
- clippy `--workspace --all-targets`, `-p mr-gui --features sitting --all-targets`, `--workspace --all-targets --target x86_64-pc-windows-gnu`, all `-D warnings`: finished, no warnings.
- `nix develop .#xvfb -c scripts/xvfb-tests.sh`: `9 tests run: 9 passed`.
Not rerun: the other CI jobs (regtest, cross builds, mutation gate, docs); a tests-only fold changes none of their inputs.

## Departures
- The decay row retypes "12" and adds key entry, which the brief's "hold a Mint the way ..." did not spell out; needed because the Days pill empties the wait and Mint needs a key per seat.
- Missing newline joined my comment to a `);` line once; fixed before commit.

STOPs: none

0 C / 0 I / 0 M / 0 N
