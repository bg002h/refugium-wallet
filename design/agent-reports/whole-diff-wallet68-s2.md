# Whole-diff review wallet#68, slice 2 (Sonnet, medium): tests-can-fail

Target: branch `deps/mr-codec-d954848b`, head 0d69e8a5. Scratch copy `/scratch/cache/whole-diff-wallet68/s2/w` (own target dir `.../s2/tgt`); baseline `-p refugium-view` 388/388 green (`../base.out`). Each plant was one fault in the scratch copy, run with `cargo nextest run --locked`, output kept in `/scratch/cache/whole-diff-wallet68/s2/p*.out`. The target tree was not edited.

## Plants (every RED row seen to fail, for the named reason)
| Row | Plant (as run) | Result |
|---|---|---|
| Set-end filter | `minted.rs`: suffix `", estimated after the year 9999)"` back to `", ≈ after the year 9999)"` | FAIL `create_round::minted_warnings_set_end`, `warning_lines_rules`, `create_step3_warnings_above_details`, `create_tip_note_under_last_tip_warning` (4 of 388). Fails for the named reason. |
| Δ text | `fixtures/wizard.rs`: `Line::new(epoch_step_line())` replaced by the old literal "…by 65,536 blocks, about 409 days" | FAIL `wizard_texts::epoch_step_line_is_built_from_mrs_delta`, plus the three `mr-gui::screenshots` golden tests (4 of 619). |
| TIP_100 (refugium-view) | `TIP_100_TIME` set back to 1_790_985_704 | FAIL `create_round::create_refused_warnings_above_details` (text mismatch, shows 2,222 days) and `create_tip_note_under_last_tip_warning` ("Minted at 100": no card, the mint refuses). |
| TIP_100 (mr-gui) | same plant in `round_screens.rs` | FAIL `create_step3_warnings_on_screen`, `create_refused_warnings_on_screen`, `create_remint_refused_warnings_on_screen`. |
| Band pass-through | `format::height_when` reworded to "about <late date>" | 15 of 388 fail (dashboard_format `dates_are_mrs_band_verbatim`, `every_date_comes_with_its_height_from_the_library`, `the_d2_example_is_reproduced_verbatim`, `paths_are_listed_in_words…`, `without_a_node_dates…`, dashboard_model x3, create_round x6). The pass-through is pinned well. (This run also had the TIP_100 plant on; the TIP_100 plant alone fails only the two create_round rows above, so the other 13 are the band's.) |
| Layout | `dashboard.slint` `HorizonStrip` height 360px back to 300px | FAIL `mr-gui::screenshots` at scale 1, 1.5 and 2 (3 of 231). Only a golden pixel diff catches it. |

No Critical or Important. The mutation gate's 0 missed is consistent with the above: the string words that cargo-mutants cannot edit are held by the planted rows.

## Findings
- M-1 (Minor) `crates/refugium-view/tests/create_round.rs:1535` `SET_END`, `minted_warnings_set_end`, and `crates/mr-gui/tests/round_screens.rs:7515`: the set-end warning text is a hand-copied literal, tied to mr's `guard::set_end_verdict` (`guard.rs` ~L2592) by nothing but the author. The same drift (I-1) would recur silently: change the filter and the literals together and every test stays green. Only the mr-cli binary prints that line, so a derived check is not cheap; file it, or add a one-line comment naming `guard.rs` `set_end_verdict` as the source to re-read on each mr bump.
- M-2 (Minor) The "tags stay inside the card" property of the 360px strip has no geometry assertion; the three golden tests are the only guard, and they fail on any pixel change. Acceptable; a golden is the project's existing guard for layout.
- N-1 (Nit) `dashboard_format.rs` `dates_are_mrs_band_verbatim`: `far.starts_with("estimated")` is weak beside the equality on the line before it; harmless.
- N-2 (Nit) `format.rs` doc comment of `when`/block line (the `922,345,` sentence) is now one very long line after the sed-style rewrap (`dashboard/format.rs` ~L109); rustfmt does not reflow comments.
- Judged deviations: `mr_api_smoke.rs`-only card swap and the `TIP_100` const split are both sound: each plant above fails at the split constants, and nothing was found that the split hides.
- Not mine (for s1): `is_set_end` only recognises the 9999 tail; mr's `set_end_verdict` also prints "(height H, estimated between X and Y)" and "(≈ date)" forms, which stay in the warning list; the spec's §8.3 pattern is the design source.

Previous-round fix commit counts: not a re-review; 0 of the above come from a prior review's fix commit (head built by Sonnet 5.5).

0 C / 0 I / 2 M / 2 N
