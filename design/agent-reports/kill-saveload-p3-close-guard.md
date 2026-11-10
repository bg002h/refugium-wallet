# Kill: close_without_saving guard (model.rs:880 `||` -> `&&`)

Added `slp3_close_without_saving_does_nothing_when_no_close_failed` in
crates/refugium-view/tests/save_file.rs: after a first save and an unsaved edit,
with no failed Close, `close_without_saving` leaves the item open and Create
unchanged.

Half (b) (failed Close then a save running) is unreachable through the public
API: `begin_save` sets `running` together with `close_failed = false`, and
`finish_close` sets `close_failed` only after `finish_save` cleared `running`.
So `close_failed && running` never holds; only (a) is pinned. (Mutant `&&`
differs from `||` exactly on (cf=false, running=false), which (a) covers.)

RED (mutant hand-applied, reverted): `FAIL ... slp3_close_without_saving_does_nothing_when_no_close_failed`,
`Summary 12 tests run: 11 passed, 1 failed, 97 skipped` (panic at save_file.rs:4863).
GREEN: `Summary 109 tests run: 109 passed, 0 skipped`. `cargo fmt --check` ok;
clippy -D warnings clean. `Clock::utc_offset_secs` miss left as equivalent.

Critical 0, Important 0, Minor 0
